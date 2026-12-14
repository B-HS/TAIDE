# 2026-12-14 native lane fix-desktop-3 2/3: memory (d3-startup-memory)

lane `fix-desktop-3`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3`(브랜치 `lane/fix-desktop-3`). 시작 시 미커밋 변경은 앞 묶음(1/3 logic)의 것이라 그대로 두고 이어서 작업했습니다. 출발점은 `2026-12-13-native-lane-fix-desktop-2-fonts.md`(글꼴 파일 읽기와 공유 버퍼 구조)입니다.

증상(메인 실측, 2026-12-13): 앱 시작 직후 순간 최대 1.2~1.3G, 30초 뒤 physical footprint 211.2M·malloc 174MB·RSS 346MB. 해제된 큰 블록(`Malloc Large (empty)`)이 수백 MB 잡혔다가 풀림. fix-desktop-2 병합 전후 같음.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| d3-startup-memory | partial(리뷰 반영으로 fixed에서 낮춤, 13.1). 코드 원인은 고쳤고 남긴 검사는 fixture 디렉터리·글꼴 2개에서 그 원인(파일 통째 읽기)이 사라진 것만 고정합니다. 아래 실제 시스템 수치는 지운 임시 진단 1회라 저장소 검사로 재현되지 않고, 증상(앱 순간 최대 1.2~1.3G)이 사라졌는지는 메인 실측 전까지 확인되지 않았습니다. 시작 때 시스템 글꼴 DB를 만들면서 글꼴 파일 522개 2,199,854,972 B를 파일마다 통째로 읽고 버리던 것을, face 디렉터리와 `name`·`OS/2`·`post` 표만 읽도록 바꿨습니다(할당 합 2,200,838,173 B → 5,385,341 B, Rust 할당기 기준 동시 최대 192,434,744 B → 361,119 B, face 목록 동일). 실제 앱의 순간 최대 확인은 메인이 병합 뒤에 합니다(이 lane은 실행하지 않음) | `native/taide-native-app/src/system_fonts.rs`(`database`·`system_database`·`scan` 모듈), `native/taide-native-app/src/ui-fonts.rs`(검사와 검사 전용 할당 계수기) | 앱 lib `ui_fonts::tests::ui_fonts는_시작_글꼴_db를_만들_때_글꼴_파일_전체를_읽지_않고_시작_경로는_선택한_ui_글꼴_파일만_한_번_읽어_순간_보유량이_그_크기_안이다`, `system_fonts::tests::system_fonts는_시작_글꼴_스캔이_fontdb_디렉터리_적재와_같은_face를_같은_순서와_경로_index로_db에_넣는다` |

## 2. 원인 표 (시작 경로의 후보별 "언제 잡고 언제 놓는지")

시작 경로: `main.rs` → `eframe::create_native` → `NativeApplication::for_launch` → `new`(`application.rs` 303~313, blocking task `native-presentation-load`) → `terminal_fonts::load` → `system_fonts::database()`(첫 호출에서 DB 생성) → `prepare_requested` → `egui.set_fonts` → 첫 frame. 수치는 3절의 임시 검사 1회(이 기기, macOS)이고 Rust 전역 할당기를 지나는 바이트만 셉니다(Objective-C·Metal 할당은 세지 않음).

| 후보 | 언제 잡음 | 크기 | 언제 놓음 | 판정 |
| --- | --- | --- | --- | --- |
| 1. 시스템 글꼴 DB 생성(`database()` → fontdb 0.24 `load_system_fonts`) | DB 첫 호출(시작 경로 위 blocking task) | 글꼴 파일 522개를 파일마다 `std::fs::read`로 통째로 읽음(fontdb에 `memmap` feature가 꺼져 있음, `fontdb-0.24.0/src/lib.rs` 289~295). 할당 합 2,200,838,173 B(파일 크기 합 2,199,854,972 B), 동시 최대 192,434,744 B(`Apple Color Emoji.ttc` 192,120,460 B). 큰 파일: `Kaiti.ttc` 106,248,876, `Xingkai.ttc` 88,760,528, `Hannotate.ttc` 85,395,896, `Yuanti.ttc` 79,221,092, `PingFang.ttc`(AssetsV2) 78,222,888, `Hanzipen.ttc` 71,910,476, `Songti.ttc` 66,902,744, `STHeiti Light/Medium.ttc` 약 55.7M씩, `AppleSDGothicNeo.ttc` 55,323,000 | 파일마다 face 정보만 뽑고 바로 해제(DB에 남는 것은 메타데이터 약 357KB). 약 0.17초 동안 2.2GB가 큰 블록 할당·해제를 지남 | 원인 확인 → 수정 |
| 2. 글꼴 정의 적재(`prepare_requested`) | DB 직후 같은 task | 할당 109,682,737 B, 동시 최대 109,629,507 B, `font_data` 이름 52개·서로 다른 버퍼 21개 | 앱이 끝날 때까지 유지(fix-desktop-2의 공유 `'static` 버퍼, 의도된 상주) | 임시 할당 아님. 같은 파일을 여러 번 읽거나 복사하는 곳 없음(버퍼 21개 = 파일 21개) |
| 3. `egui.set_fonts` + 첫 frame(epaint `FontsImpl`·atlas) | 첫 frame | 동시 최대 1,069,306 B, 할당 1,498,245 B(남는 것 800,866 B). 두 번째 frame 6,952 B | 상주 | 작음, 원인 아님 |
| 4. 설정 글꼴 목록(`taide_font::service::list_families`, `settings-ports.rs` 224) | 설정에서 글꼴 목록을 처음 요청할 때(시작 경로 아님) | 별도 `Database`로 같은 전체 스캔: 할당 2,200,952,600 B, 동시 최대 192,434,744 B | 파일마다 해제, 목록만 프로세스 수명 캐시 | 같은 원인이지만 시작 경로 밖이고 담당 파일 밖(`crates/taide-font`, Tauri와 공유) → 고치지 않음, 11절 |
| 5. `ui_fonts::system_face`에서 CoreText가 글꼴 URL을 주지 않는 경우 | 시작 | URL이 없으면 같은 monospace 여부의 DB face를 차례로 `face_data`로 읽어 표를 비교하고, 읽은 파일은 공유 저장소(상한 384MiB)에 남음 | 앱 끝 | 이 기기에서는 URL이 있어 생기지 않음(후보 2의 할당 = 상주 크기). 잠재 위험으로 기록만 |
| 6. 세션 복원(`bootstrap::restore` → `project_actions::restore_state`) | `main.rs` 70, 창 생성 전 | session·layout·settings JSON 읽기(작음). 열린 탭의 문서·미리보기 적재는 세션에 따라 다르고 이 lane에서 재지 않음 | — | 이 lane에서 원인으로 확인되지 않음 |
| 7. wgpu·Metal 초기화 | `eframe::create_native` | Rust 할당기 밖(IOAccelerator·IOSurface). GUI 실행 금지라 재지 않음 | — | 9절 방법으로 메인이 구분 |

후보 1의 Rust 기준 동시 최대는 192MB이지만, macOS 할당기는 큰 블록을 해제한 뒤에도 한동안 잡아 두므로(vmmap의 `MALLOC_LARGE (empty)`) 0.17초 동안 서로 크기가 다른 2.2GB가 지나가면 프로세스 RSS의 순간 최대는 그 몇 배가 될 수 있습니다. 메인 관찰(`Malloc Large (empty)` 수백 MB가 잡혔다 풀림, fix-desktop-2 전후 같음 — fix-desktop-2는 후보 2만 줄였음)과 맞습니다. 다만 "2.2GB 할당 흐름 → 1.2~1.3G 순간 최대"의 연결은 이 lane이 앱을 띄워 잰 것이 아니라 추론입니다(9절에서 메인이 확인).

## 3. 실측 (이 lane 예외로 허용된 임시 검사, 실행 뒤 지움)

허용 근거: 작업자 지시문의 "이 lane 에만 적용되는 예외" 줄(memory 묶음의 원인 진단과 실측에 한해 실제 시스템 글꼴 목록과 파일을 읽기 전용으로 읽는 임시 검사). 임시 검사 `temp_diagnose_startup_memory`(system_fonts tests, 전역 원자 계수 할당기), `temp_diagnose_startup_scan`·`temp_diagnose_final_scan`(ui-fonts tests, 남긴 검사와 같은 스레드별 계수 할당기)을 넣어 `--nocapture`로 출력했고 모두 지웠습니다(`grep -rn "TEMP_DIAG\|temp_diag\|eprintln"` 두 파일 결과 없음). 글꼴 파일은 읽기만 했습니다. 아래는 이 기기의 1회 기록이며 저장소에 남은 검사로는 재현되지 않습니다.

| 항목 | 수정 전 | 수정 뒤 |
| --- | ---: | ---: |
| 시스템 DB 생성 할당 합 | 2,200,838,173 B | 5,385,341 B |
| 시스템 DB 생성 동시 최대(Rust 할당기) | 192,434,744 B | 361,119 B |
| face 수 | 1,009 | 1,009 |
| face 목록(경로·index·families·PostScript 이름·style·weight·stretch·monospaced, 순서) | 기준 | 같음(최종 코드로 다시 확인) |
| DB 생성 시간(각 1회, 참고값) | 167~175ms | 56~62ms |
| 남긴 검사 fixture 2파일(20,004,488 B) 스캔 할당 합 / 동시 최대 | 20,007,017 / 10,416,189 B | 10,857 / 5,113 B |

- 선택 결과 동일성: 새 스캔으로 만든 DB와 fontdb `load_system_fonts` DB(둘 다 전역 정적 DB가 아닌 것, `is_system` 분기를 같게 둠)에 `prepare_requested`를 돌리면 모든 family 체인(이름, 버퍼 길이, face index)이 같았습니다. 전역 정적 DB와 비정적 DB를 비교하면 CJK 대체가 CoreText 분기와 이름 목록 분기로 갈려 다르게 나오며, 이는 이번 변경과 무관합니다.
- 후보 2~4 수치는 2절 표에 있습니다. 후보 2는 수정 전 할당 109,682,737 B·동시 최대 109,629,507 B(전역 원자 계수기), 수정 뒤 109,682,743 B·109,629,513 B(스레드별 계수기)로 계수 방식 차이 몇 바이트 안에서 같습니다. 후보 3·4는 수정 전 1회입니다.

## 4. 원본 근거

- 원본(Tauri·WebKit)은 글꼴을 CoreText가 필요할 때 지연 적재하고 시작 때 글꼴 파일 전체를 읽지 않습니다. native는 egui에 글꼴 바이트를 넘겨야 해서 fontdb DB로 face를 고르고(fix-desktop-2 QA 5절), 고르는 규칙은 바꾸지 않았습니다.
- 바꾼 것은 DB를 만드는 방법뿐이고, 결과는 fontdb `load_system_fonts`(macOS)와 같아야 합니다. 대조한 fontdb 0.24.0 구간: 디렉터리 순서 `src/lib.rs` 426~453(`/Library/Fonts`, `/System/Library/Fonts`, `/System/Library/AssetsV2/com_apple_MobileAsset_Font*`, `/Network/Library/Fonts`, `$HOME/Library/Fonts`, 하나의 `seen`), 디렉터리 순회·확장자·파일 먼저 `358~389`, symlink 처리 `311~354`, 파일 적재 `235~254`·`289~295`, face 정보 `1036~1186`(`name`·`OS/2`·`post`만 읽고 `post`는 4..8·12..16 바이트만 봄), `src/ttf_parser/mod.rs` 127~211(TTC 머리·face 머리·표 기록 경계 검사, `table`의 범위 검사).
- 게이트: `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 4번(RSS 비악화, 두 앱 7회).

## 5. 구현 (`system_fonts.rs`)

- `database()`는 macOS에서 `scanned(&scan::roots())`, 그 밖에서는 예전 그대로 fontdb `load_system_fonts()`입니다.
- `scan::roots()`: fontdb와 같은 순서의 macOS 글꼴 디렉터리. `scan::scanned(roots)`: fontdb와 같은 규칙으로 순회합니다(같은 확장자 8개, 파일이면 적재·디렉터리면 재귀, symlink는 `metadata`·`canonicalize` 뒤 `seen`으로 한 번만, symlink가 아닌 항목은 `seen`이 비어 있지 않을 때만 중복 검사 — fontdb의 그대로입니다. fontdb의 `seen.is_empty() && file_type.is_dir()` 분기는 symlink 항목에서 `is_dir`가 항상 거짓이라 실행되지 않으므로 옮기지 않았습니다).
- 파일 하나: 길이를 보고 TTC 머리(`ttcf`, face 수, offset 배열)를 fontdb `RawFace::parse`와 같은 조건으로 검사합니다(offset 배열이 파일 안, face offset ≥ 배열 끝). face마다 magic·표 수 6바이트와 표 기록을 읽고 경계를 검사한 뒤, `name`·`OS/2`·`post` 기록이 가리키는 범위만 읽어 face 하나짜리 작은 sfnt를 만듭니다. 범위가 파일 밖인 기록은 offset을 `u32::MAX`로 두어 fontdb와 같이 표 없음이 되고, `post`는 fontdb가 보는 앞 16바이트만 길이를 그만큼으로 줄여 옮깁니다(16바이트보다 짧은 표는 그대로). 표 기록 배열은 순서·tag를 그대로 두어 fontdb의 이진 탐색이 같은 기록을 고릅니다.
- 작은 sfnt는 fontdb 자신의 `load_font_source(Source::Binary)`로 해석하고, 결과 `FaceInfo`의 `source`를 `Source::File(경로)`, `index`를 원래 face index로 바꿔 넣습니다. 파일의 모든 face를 다 읽은 뒤에만 DB에 넣어 fontdb의 "파일 통째 읽기 성공/실패" 단위를 지킵니다.
- 상한: 한 face의 메타데이터 표 합이 파일 길이를 넘는 비정상 글꼴(겹치는 표 기록)이면 그 파일만 예전처럼 통째로 읽어 fontdb로 해석합니다(`whole`). 최악의 경우도 예전 방식과 같은 크기입니다.
- 바꾸지 않은 것: `face_data`의 보안 검사(`O_RDONLY|O_NONBLOCK|O_NOFOLLOW|O_CLOEXEC`, face 한도 64MiB, 읽는 중 성장 감지, 할당 크기 검사), 공유 버퍼 저장소·`Ledger`·예산, CJK 대체 순서와 CoreText 분기, 선택 규칙.
- 새 의존·feature 없음(`std::os::unix::fs::FileExt`와 이미 있는 fontdb API만 씀). Cargo.toml·Cargo.lock 변경 없음.

## 6. 실패 검사 → 통과 기록

### 6.1 수정 전 (`scanned`를 예전 동작 — root마다 fontdb `load_fonts_dir` — 으로 먼저 만들고 새 검사 2개 실행)

```
cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 -- 시작_글꼴 --test-threads=2
ui_fonts::tests::ui_fonts는_시작_글꼴_db를_만들_때_글꼴_파일_전체를_읽지_않고_시작_경로는_선택한_ui_글꼴_파일만_한_번_읽어_순간_보유량이_그_크기_안이다 --- FAILED
  panicked at src/ui-fonts.rs:1126:9: font scan allocated 20007017 bytes and held 10416189 bytes at once
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 1431 filtered out
```

동등성 검사는 이 단계에서 fontdb 자신과 비교하므로 통과가 맞습니다(구현을 바꾼 뒤의 회귀를 막는 검사).

### 6.2 통과 (최종 코드)

| 명령(공통: `--manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`) | 결과 |
| --- | --- |
| `cargo test --quiet ... --lib -- 시작_글꼴 --test-threads=2` | 2 passed, 0 failed |
| `cargo test --quiet ... --lib -- system_fonts ui_fonts terminal_fonts editor_fonts --test-threads=2` | 24 passed, 0 failed (기존 22 + 새 2) |
| 같은 필터, macOS `system_database()`만 임시로 예전 fontdb `load_system_fonts`로 되돌린 기준 실행(확인 뒤 원복) | 24 passed, 0 failed |
| `cargo test --quiet ... --lib -- system_fonts ui_fonts terminal_fonts editor_fonts font_preview preview_svg terminal_surface::tests::글꼴 terminal_surface::tests::셀_그리기 application_settings_consumers string_audit 실제_app_탐색기_행_이름_글자와_아이콘 실제_app_탐색기는_트리_로딩중에도 --test-threads=2` | 35 passed, 0 failed |
| `cargo check --quiet ... --all-targets` | 종료 0(앱 crate 경고·오류 0, vendor 경고만) |
| `cargo clippy --quiet ... --all-targets -- -D warnings` | 종료 0. 첫 실행은 `clippy::chunks_exact_to_as_chunks` 1건으로 실패 → `as_chunks::<4>()`로 고친 뒤 통과 |
| `cargo fmt --manifest-path .../taide-native-app/Cargo.toml -- --check` | 종료 0 |

- 수정 전 기준 통과 수는 편집을 시작하기 전에 따로 재지 않았습니다. 대신 위 표처럼 시작 경로(`system_database`)만 예전 방식으로 되돌린 같은 필터가 24로 같음을 확인했습니다. fix-desktop-2 QA 4.3의 33개 필터에 `preview_svg`와 새 2개를 더한 결과가 35입니다.
- 절차 위반(리뷰 반영, 13.2): 위 표의 "기준 실행" 행은 새 코드를 넣은 뒤 제품 코드 `system_database()`를 임시로 예전 fontdb `load_system_fonts`로 되돌렸다가 원복한 편집으로 만들었습니다. `docs/handoff/native-completion/04-rules-and-conventions.md` 1.3(66행)이 금지하는 임시 되돌림 편집입니다. 6.1의 수정 전 실행은 새 함수 `scanned`를 먼저 예전 동작으로 만들고 검사를 쓴 순서라 되돌림이 아닙니다. 최종 트리에는 새 코드만 있고 임시 진단 흔적이 없음을 다시 확인했습니다(13.2).
- 최종 코드(fmt·clippy 수정 뒤)로 실제 시스템 face 목록 동일성을 임시 검사로 다시 확인했습니다(3절 표 "최종 코드로 다시 확인").
- 실행하지 않음: UI crate 검사(UI crate·`taide-model` 변경 없음), remote-web wasm check(이 lane에 해당 없음), 필터 없는 앱 전체(메인 병합 게이트), 실제 앱의 순간 최대(메인, 9절). string_audit는 위 35개 필터에 들어 있고 통과했습니다(새 사용자 문구 없음, 로그 문장만).

## 7. 실제 앱 경로

- 시작: `main.rs` 80~93 → `NativeApplication::for_launch` → `new`(`application.rs` 303~313) → `terminal_fonts::load` → `system_fonts::database()` → `system_database()` → `scanned(&scan::roots())` → `prepare_requested` → `egui.set_fonts`(320). 같은 정적 DB를 `terminal_fonts::Loader`(설정 변경), `font-preview.rs` 144, `preview_svg.rs` 79가 씁니다(다시 스캔하지 않음).
- 남긴 검사는 시작 경로가 부르는 두 함수(`scanned`, `prepare_requested`)를 주입한 글꼴 디렉터리로 지납니다. `database()`는 실제 시스템 디렉터리가 고정이라 주입할 수 없어, 실제 시스템과의 동일성은 임시 검사로만 확인했습니다. 실제 App 검사 2개(`실제_app_탐색기_*`)는 `NativeApplication::new`를 거쳐 이 스캔을 지나지만 스캔 결과를 단언하지는 않습니다.

## 8. 원본과 다르게 둔 점·작은 결정

- 검사 전용 전역 할당기: `ui-fonts.rs` tests의 `allocation` 모듈(macOS)에 `#[global_allocator]`로 `System`을 감싸 스레드별 보유·최대·합을 세는 계수기를 두었습니다. 앱 lib 검사 바이너리 전체의 할당기가 이 계수기를 지나며(동작은 `System` 그대로, 스레드 지역 `Cell` 증감만 더함), 제품 빌드에는 없습니다. 상태 함수에 통계 seam을 넣지 않고 실제 코드 경로의 할당을 그대로 재기 위해서입니다.
- 상한 상수(검사): `SCAN_BYTES` 1MiB — fixture 각 파일(10,414,588 B·9,589,900 B)의 1/9 이하이고 수정 전 스캔은 합 20,007,017 B·동시 10,416,189 B, 수정 뒤는 10,857 B·5,113 B라 두 값 사이에서 넉넉히 가릅니다. `STARTUP_OVERHEAD_BYTES` 1MiB — 선택된 UI 글꼴 파일 크기에 더하는 여유(정의 표·이름·FaceInfo·CoreText 결과의 Rust 쪽 복사). 이 값이 넘으면 선택 파일을 두 번 읽거나 복사한 것입니다.
- `scanned`는 macOS 전용입니다. 다른 OS의 `database()`는 바꾸지 않았습니다(fontdb의 Windows·Linux 경로는 fontconfig 해석 등이 달라 이번 범위 밖이고, 측정된 문제는 macOS).
- 로그: 파일 읽기 실패 `Failed to load '<경로>' cause <오류>.`, face 구조 오류 `Failed to load a font face <i> from '<경로>' cause malformed font.`는 fontdb와 같은 문장입니다. 이름 표가 없는 face는 fontdb 자신이 작은 sfnt를 해석하며 남기는 경고라 경로 대신 `from source`로 찍힙니다.
- AssetsV2 목록을 첫 두 디렉터리 스캔 전에 읽습니다(fontdb는 그 뒤에 읽음). 스캔 도중 디렉터리가 바뀌지 않으면 결과는 같습니다.

## 9. 메인 실측 방법 (병합 뒤, 이 lane은 실행하지 않음)

같은 커밋 기준 수정 전·후 release 빌드를 같은 격리 데이터·같은 세션 상태로 띄웁니다.

1. 전체 수명의 최대: `/usr/bin/time -l <앱 실행 파일>`로 띄우고 30초 뒤 종료하면 `maximum resident set size`와 `peak memory footprint`가 나옵니다. 수정 전 1.2~1.3G가 정상 상태(30초 뒤 footprint 약 211M·RSS 약 346M) 근처로 내려오는지 봅니다.
2. 시점별 구분: 창이 뜬 직후(약 1초)와 30초에 `vmmap --summary <pid>`를 찍어 `Physical footprint (peak)`와 `MALLOC_LARGE (empty)`를 비교합니다. 글꼴 스캔이 원인이었다면 1초 시점의 `MALLOC_LARGE (empty)` 수백 MB가 사라집니다.
3. 여전히 순간 최대가 크면 같은 1초 시점 vmmap에서 `IOAccelerator`·`IOSurface`(wgpu·Metal, 후보 7)와 `MALLOC_*`(세션 복원 문서·미리보기, 후보 6)를 나눠 봅니다. 앞쪽이 크면 GPU 초기화, 뒤쪽이 크면 세션 복원 쪽입니다. 설정 글꼴 목록을 연 직후에도 같은 vmmap을 찍으면 후보 4(미수정)의 일시 증가가 보일 수 있습니다.

## 10. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 9절 1·2번(시작 직후·30초 vmmap, `time -l`) | 순간 최대가 1.2~1.3G에서 정상 상태 근처로 내려감 | 3절(Rust 할당 2.2GB → 5.4MB). 앱 실측 없음 |
| UI·편집기·터미널의 글꼴과 한글·일본어·간체 글자 | 변경 전과 같은 글꼴로 보임 | face 목록·family 체인 동일(3절) |
| 설정 > 글꼴 목록을 처음 열 때 메모리 | 일시 증가가 남아 있을 수 있음 | 후보 4 미수정(11절) |

## 11. 테스트 부채와 남은 범위

- 설정 글꼴 목록 스캔(`crates/taide-font/src/service.rs` 20~28 `cached_families`): 같은 전체 읽기(할당 2.2GB, 동시 최대 192MB)가 설정에서 글꼴 목록을 처음 요청할 때 한 번 일어납니다. 시작 경로가 아니고 담당 파일 밖이라 고치지 않았습니다. 고치는 안: (가) `settings-ports.rs` 224의 `font_families`를 `system_fonts::database()`의 face로 family 목록을 만드는 함수로 바꿈(앱만 바뀜, macOS에서 face 목록이 같아 결과 같음), (나) `crates/taide-font`도 같은 스캔으로 바꿈(Tauri와 공유 crate라 루트 workspace 검사 필요).
- 후보 5(CoreText가 시스템 UI 글꼴 URL을 주지 않을 때의 연속 읽기): 이 기기에서 재현되지 않음. 실행 시점 = macOS 판 올림 때 임시 진단 재실행.
- 실제 시스템과의 face 목록 동일성은 임시 검사로만 확인했습니다(실제 시스템 글꼴을 읽는 검사는 남기지 않는 규칙). 남은 동등성 검사는 egui 내장 글꼴로 만든 파일·TTC·비정상 파일·symlink·하위 디렉터리를 fontdb 자신의 `load_fonts_dir` 결과와 비교하므로, fontdb가 바뀌어 다른 표를 읽게 되면 이 검사가 실패합니다(fontdb 0.24.0은 `resvg =0.48.1`로 고정).
- 메모리 검사의 `prepare_requested` 단언은 앱 lib 검사 프로세스의 공유 버퍼 상한 384MiB가 차지 않았다는 전제에 기댑니다(상한을 넘으면 UI 굵기마다 다시 읽음). fix-desktop-2의 버퍼 공유 검사와 같은 전제입니다. 재현 조건 = 같은 프로세스의 다른 검사가 384MiB 넘게 글꼴 파일을 공유 저장소에 남김. 실행 시점 = 글꼴 검사를 더할 때 합계 확인.
- 다른 OS의 시작 스캔은 예전 fontdb 통째 읽기 그대로입니다.

## 12. 담당 파일 밖 변경과 병합 위험

- 코드 변경은 `system_fonts.rs`와 `ui-fonts.rs` 둘뿐입니다. `system_fonts.rs`·`ui-fonts.rs`의 검사 글꼴 경로 상수(rw-removal lane 담당)는 건드리지 않았고, 새 메모리 검사는 `ui-fonts.rs` tests의 기존 상수 `CJK_FIXTURE`·`JAPANESE_FIXTURE`를 그대로 씁니다. 새 동등성 검사는 저장소 글꼴 파일을 쓰지 않고 egui 내장 글꼴로 임시 파일을 만듭니다.
- 문서: 기능표 shell-100 행 비고, `20-gates-31-33.md` 31-B4 절 갱신 줄, 버그 기록 `docs/bug/2026-12-14-native-startup-font-scan-memory.md`.

## 13. 수정 (fix-desktop-3 lane 리뷰 반영, 2026-12-14)

리뷰의 차단 항목은 없었습니다. 이 문서에 해당하는 과대 판정 1건과 비차단 3건을 아래처럼 처리했습니다.

### 13.1 d3-startup-memory 판정을 partial로 낮춤 (과대 판정)

- 지적: "fixed(코드 원인)"인데, 실제 시스템 수치(할당 2,200,838,173 B → 5,385,341 B, 동시 최대 192,434,744 B → 361,119 B, face 1,009개 동일)는 지운 임시 진단에서 나왔고 남긴 검사는 fixture 디렉터리와 글꼴 2개만 덮습니다.
- 처리: 근거를 남는 검사로 보강할 수 없습니다. 실제 시스템 글꼴을 읽는 검사는 이 lane 예외에서도 "임시 검사, 커밋 대상에 남기지 않음"이고, `database()`는 고정된 시스템 디렉터리를 써서 주입할 수 없습니다(7절). 그래서 판정을 partial로 낮췄습니다. 남은 것: (1) 증상(앱 순간 최대 1.2~1.3G)이 사라졌는지 메인 실측(9절), (2) 실제 시스템 face 목록 동일성의 반복 가능한 근거(지금은 임시 진단 1회). 남긴 검사가 보장하는 것은 "스캔이 fixture 글꼴 파일을 통째로 읽지 않고(1MiB 상한) fontdb `load_fonts_dir`와 같은 face를 같은 순서·경로·index로 넣는다"입니다.
- 판정 표(1절), 기능표 shell-100 행(이미 partial), `20-gates-31-33.md` 31-B4 갱신 줄(이미 partial)에 같은 범위를 적었습니다.

### 13.2 절차 위반 기록 (비차단)

- 6.2 기준 실행의 임시 되돌림 편집은 규칙 위반이었습니다(6.2에 적음). 최종 트리 확인: `grep -n "temp_diag\|TEMP_DIAG\|eprintln\|dbg!" native/taide-native-app/src/system_fonts.rs native/taide-native-app/src/ui-fonts.rs` → 결과 없음. `system_database()`는 macOS에서 `scanned(&scan::roots())`입니다.

### 13.3 검사 전용 전역 할당기와 공유 글꼴 저장소 (비차단)

- `ui-fonts.rs` tests의 `#[global_allocator]`(macOS, 1081행)는 앱 lib 검사 바이너리 전체에 들어가므로 시간에 민감한 `perf_latency` p95 검사도 이 계수기를 지납니다. 확인 실행: `cargo test --quiet … --lib -- perf_latency --test-threads=2` → 18 passed, 0 failed(실제 App 휠 경로 포함). 필터 없는 앱 전체 실행은 하지 않았습니다(메인 병합 게이트).
- 새 메모리 검사 `ui_fonts는_시작_글꼴_db를_만들_때_…`는 프로세스 전역 공유 글꼴 저장소(`SHARED_FONT_BYTES` 384MiB, `system_fonts.rs` 20)에 기댑니다. 필터 없는 앱 전체 실행에서 다른 검사가 저장소를 채우면 `prepare_requested`가 굵기마다 다시 읽어 1MiB 여유(`STARTUP_OVERHEAD_BYTES`)를 넘을 수 있습니다(11절 셋째 항목). 메인 병합 게이트에서 이 검사가 실패하면 결함으로 보기 전에 단독으로 한 번 다시 실행해 구분합니다(`… --lib -- ui_fonts는_시작_글꼴_db를 --test-threads=2`).

### 13.4 rw-removal lane과의 병합 위험 (비차단)

- 새 메모리 검사는 `ui-fonts.rs` tests의 기존 상수 `CJK_FIXTURE`·`JAPANESE_FIXTURE`(444-451행)를 쓰고 각 파일이 1MiB보다 큰지 단언합니다. rw-removal lane이 이 글꼴 경로 상수를 고치므로, 병합 뒤 두 상수가 가리키는 파일이 여전히 1MiB보다 큰지와 이 검사를 다시 확인합니다(`… --lib -- 시작_글꼴 --test-threads=2`). 두 lane이 함께 고치는 파일(`system_fonts.rs`·`ui-fonts.rs`)의 영역은 다릅니다(이 lane: 스캔 모듈·새 검사와 할당 계수기, rw-removal: 검사 글꼴 경로 상수). 글자 충돌은 예상하지 않지만 보장하지 못합니다.
