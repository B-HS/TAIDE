# rw-removal lane 3/3 (prune-docs): 공용 native crate 정리·기능표 원격 행·현재 상태 문서

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/rw-removal` (브랜치 `lane/rw-removal`), cargo target `TAIDE-lanes/targets/rw-removal`
- 대상 ID: `removal-shared-prune`, `removal-matrix`, `removal-docs`
- 근거: `docs/acknowledge/2026-12-14-native-remote-removal.md` 3절(지우는 것 6·7번, 지우지 않는 것). 원격 접속 기능은 사용자 결정으로 "원본 재현" 기준의 예외입니다. 앞 묶음 QA `2026-12-14-native-lane-rw-removal-client.md`(1/3), `2026-12-14-native-lane-rw-removal-server.md`(2/3).

## 1. 시작 상태

- `git status`: 앞 두 묶음의 미커밋 변경 49개 파일과 미추적 QA 2개, `native/taide-native-app/tests/fixtures/fonts/`. 모두 유지하고 이어서 작업했습니다.
- 검사 개수(시작): 앞 묶음 끝의 `--list` 값과 같은 상태에서 시작했습니다(그 뒤 바뀐 파일 없음). 앱 lib 1347, UI lib(`--features native-host,inspection`) 500. UI 통합 검사 `tests/editor_surface.rs`는 이 묶음에서 1개를 지워 끝 89(시작 90, 아래 6절).
- 완료 조건 rg의 시작 결과(`rg -n 'target_arch = "wasm32"' native -g '!**/vendor/**' -g '!**/taide-remote-web/**'`): 11줄. editor `find.rs` 178·259·341·589, `find-replacement.rs` 235(모두 `cfg(not(...))`), UI `settings-view.rs` 300·305, `font-preview.rs` 24·26·113·118. 참고로 지시문의 `-g "!native/vendor/**"` 꼴은 절대 경로 검색에서 제외가 걸리지 않아 `-g "!**/vendor/**"`로 셌습니다.
- native crate `Cargo.toml`(vendor·remote-web 제외)에 wasm32 target 절과 wasm 전용 의존은 처음부터 없었습니다(`rg -n -i "wasm|web-sys|js-sys|getrandom" native -g '!**/vendor/**' -g '!**/taide-remote-web/**' -g '!Cargo.lock'`의 toml 결과 0). 그래서 이 묶음은 `Cargo.toml`·`Cargo.lock`을 바꾸지 않았습니다.

## 2. removal-shared-prune

### 2.1 판단 방법

1. (a) 조건: 위 rg의 11줄을 모두 처리했습니다.
2. (b) 조건: `git log --no-merges -i --grep="rw-" --grep="remote-web" --grep="원격" --since=2026-10-07`로 원격 lane 커밋을 찾고, 그 가운데 UI·editor·terminal·syntax·retained와 앱(원격 서버 파일 제외)을 바꾼 커밋의 `-U0` diff에서 새 `pub` 항목을 뽑았습니다. UI·editor를 바꾼 커밋 13개, 앱을 바꾼 커밋 10개입니다. terminal·syntax·retained를 바꾼 키워드 커밋은 없고, editor를 바꾼 키워드 커밋은 `2c70f958`의 cfg 두 파일뿐입니다.
3. 뽑은 항목마다 `rg`로 `native/taide-remote-web` 밖의 호출처·검사를 찾았습니다. 원격 lane이 UI crate로 옮긴 모듈(탐색기, 검색 패널·결과·stream, 심볼 사이드바·내비게이션·아웃라인, Git 표시, 환영·경로 열기·닫기 대화상자·탭 닫기 묶음, 시스템 사용량, 미리보기 파서, view state 접기 codec)은 앱이 모두 씁니다(`taide_native_ui::<모듈>` 앱 참조 확인). 원격 전용으로 남은 것은 아래 2.2·2.4절입니다.

### 2.2 지운 항목

| 항목 | 파일 | 근거 |
| --- | --- | --- |
| `#[cfg(not(target_arch = "wasm32"))]` 속성 4개(`FindQuery::find_matches`·`find_next`·`find_previous`, `default_clock`). 코드는 남김 | `native/taide-native-editor/src/find.rs` | (a) 조건. wasm32 짝(`default_clock`의 `Duration::ZERO` 판)은 `2c70f958`에서 이미 지워져 속성만 남아 있었음 |
| `#[cfg(not(target_arch = "wasm32"))]` 속성 1개(`replacement_edits`). 코드는 남김 | `native/taide-native-editor/src/find-replacement.rs` | (a) 조건 |
| `#[cfg(target_arch = "wasm32")] type PlatformPainter = dyn Painter`와 `Previews::set_painter`의 wasm32 판, 짝 cfg 속성 2개 | `native/taide-native-ui/src/font-preview.rs` | (a) 조건. 남은 것은 데스크톱 판(`dyn Painter + Send`) |
| `#[cfg(target_arch = "wasm32")] Views::set_font_painter`(`'static`만 요구하는 판)와 짝 cfg 속성 | `native/taide-native-ui/src/settings-view.rs` | (a) 조건. 남은 것은 데스크톱 판(`Send + 'static`, 앱 `application.rs` 440행이 부름). 이 파일에서 바꾼 것은 이 두 함수뿐(fix-desktop-3 경계) |
| `NativeEditor::show_tokenized_with_save_and_completion`과 인자 타입 `TokenizedView`·`TokenizedProviders`·`TokenizedKeymap` | `native/taide-native-ui/src/editor_surface.rs` | (b) 조건. 호출처는 remote-web뿐(`rg -n "TokenizedView|TokenizedProviders|TokenizedKeymap|show_tokenized_with_save_and_completion" native -g '!**/vendor/**' -g '!**/taide-remote-web/**'`가 정의만 찾음). 함수는 `4f9e6913`(원격 파일 탭 구문 강조)이 더하고 `d9a33fc6`·`2faad43a`(원격)와 `5f1c81df`(인자 묶음 정리)·`2c70f958`(원격)이 고침. 세 타입은 이 함수의 인자로만 쓰임 |
| `presentation::apply_document_tier` | `native/taide-native-ui/src/presentation.rs` | (b) 조건. `2c70f958`(원격 편집기 core 수정)이 더했고, 호출처는 remote-web뿐. 데스크톱은 앱이 크기 등급별 접기·괄호 색을 따로 정함 |
| 검사 `문서_크기_등급은_원격_편집기의_접기와_괄호_색을_데스크톱처럼_켜고_끈다` | `native/taide-native-ui/tests/editor_surface.rs` | 위 함수만 단언하던 검사(이름대로 원격 편집기 동작). 같은 파일의 데스크톱 검사 `접기_옵션은_대형과_읽기_전용_크기의_파일에서_꺼지고_설정만으로는_켜지지_않는다`(`editor_folding`)는 그대로 |
| doc comment 한 문장("The remote client leaves this off…") | `native/taide-native-ui/src/keybinding-editor.rs` `Editor::with_unavailable_rows_disabled` | 없어진 원격 클라이언트를 설명하던 문장. 함수와 동작은 그대로(데스크톱이 부름) |

삭제 뒤 완료 조건 rg 결과는 0줄입니다.

### 2.3 실제 앱 경로

바꾼 항목은 모두 데스크톱이 부르지 않던 원격 전용 경로이거나 cfg 속성입니다. 데스크톱 경로는 그대로입니다: `main.rs` → `NativeApplication::new_with_overrides` → `application.rs` 440행 `settings_views.set_font_painter(font_preview::Renderer::new(..))`(남긴 `Send` 판), 편집기 찾기·바꾸기는 UI `editor-find.rs`의 `find_matches_with`·`replacement_edits_with`(시계 주입 판, 바꾸지 않음). 앱 `--all-targets` check와 앱 lib 전체 검사(5절)가 이를 확인합니다.

### 2.4 남긴 것

| 대상 | 파일 | 이유 |
| --- | --- | --- |
| `terminal_surface::{INPUT_BYTES, InputState, terminal_size, show_grid, encode_events, encode_event}`, `Appearance::cell_size`, 비공개 `native_modifiers`·`native_key`, 조합 상수와 그 UI 단위 검사(브라우저 ctrl·IME·paste 검사 등) | `native/taide-native-ui/src/terminal_surface.rs` | 원격 클라이언트만 씁니다(앱은 `Appearance`·`MIN_FONT_SIZE`·`StatusKind`·`StatusColors`·`color32`만, `native/taide-native-app/src/terminal_surface.rs` 23~24행. 데스크톱 입력 인코딩은 앱 `terminal_surface.rs`의 `taide_native_terminal::input::encode_input`). 그러나 `show_grid`·`encode_event`·`terminal_size`는 `8b17fd20`("터미널 화면을 UI crate로 이동", 메시지에 rw-·remote-web·원격 없음)이 더해 (b)의 커밋 조건을 채우지 않고, `cf94d7a5`(원격)가 더한 `InputState`·`encode_events`는 그 함수들의 인자라 따로 지울 수 없습니다. lane 지시의 보존 목록에 "2026-12-13 수정 lane이 넣은 터미널 입력 수정"이 있어 판단이 서지 않으므로 남깁니다. `8b17fd20`은 rw-terminal-agent G2A 커밋이고(`2026-12-04-native-lane-rw-terminal-agent-g2.md` 46·52행), `cf94d7a5` QA(`2026-12-13-native-lane-rw-fix-terminal-input.md` 60행)도 "원격만 씁니다"라고 적습니다. 메인이 지우기로 하면 위 항목과 그 검사를 함께 지우면 됩니다 |
| `web-time` 의존과 `web_time::Instant`(UI `lib.rs`·`toast.rs`·`git-scm.rs`·`settings-*.rs`·`snippet-catalog.rs`) | `native/taide-native-ui/Cargo.toml` 19행 외 | wasm에서 `std::time::Instant`를 피하려는 시계 추상화지만 데스크톱 코드가 모두 이 타입을 씁니다(native에서는 `std::time::Instant`의 재수출). 지우려면 UI 전체의 타입 경로를 바꿔야 해 "데스크톱도 쓰는 추상화" 조건으로 남김 |
| editor `FindQuery::find_*_with`·`replacement_edits_with`와 시계 인자 | `native/taide-native-editor/src/find.rs`, `find-replacement.rs` | 원격(D1) 때문에 생긴 시계 주입이지만 데스크톱 UI `editor-find.rs` 220·468·599행과 editor 검사 `tests/find.rs`가 씀 |
| `font_preview::PlatformPainter` 별칭 | `native/taide-native-ui/src/font-preview.rs` | cfg를 지운 뒤 한 판만 남은 별칭. 코드는 남긴다는 (a) 조건대로 이름을 그대로 둠 |
| UI `native-host` feature와 `default = ["native-host"]` | `native/taide-native-ui/Cargo.toml` | lane 지시 '지우지 않는 것'(구조) |
| `settings_view::Views::reconnect_snippets`·`disconnect_snippets`, `snippet_catalog::Catalog::disconnected`·`reconnect`(오류 문구 "remote snippet catalog connection is closed")와 그 UI 검사 | `native/taide-native-ui/src/settings-view.rs`, `snippet-catalog.rs` | 호출처는 remote-web뿐이지만 M8 체크포인트(`40057316`)부터 있던 항목(원격 lane 이전) |
| UI `presentation-tests.rs`의 `REMOTE_REQUIRED_SHELL_TOKENS`, `explorer-tests.rs`의 `전역_label_선택을_끄지_않은_원격_context에서도_…`, `keybinding-editor-tests.rs`의 `remote` 변수 | UI 검사 | 검사 대상은 데스크톱도 쓰는 공용 함수(테마 토큰 해석, 탐색기 행 클릭, 키바인딩 편집기 비활성 행 끄기)입니다. 이름의 "원격"은 동작과 무관해 바꾸지 않음(요청 밖 리네임) |
| 앱 `terminal_host::Hub::spawn_observed_with_initial_sink`, `terminal_dispatch::{ObservePorts, ..}`, `bootstrap.rs` `REMOTE_CONCURRENT` 등 | 앱 | 앞 묶음 QA(server) 10절과 같은 이유(원격 lane 이전부터 있음, 공용 `AppServices::new` 인자) |
| 공용 `crates/`의 원격 구현, `taide-model::remote`, `taide-locale`의 `remote.*` 키, `crates/taide-model/Cargo.toml`의 wasm32 target 절 | `crates/` | lane 지시 '지우지 않는 것' |
| `native/vendor/README.md` 9·10행의 "remote-web 선택 의존", "remote-web `tests/browser-probe`의 `[patch.crates-io]`" | `native/vendor/README.md` | 고칠 문서 목록(저장소 루트 README 류) 밖이고 vendor 폴더 문서라 건드리지 않음. 메인이 crate 삭제 뒤 표 열을 고칠 것을 권합니다 |
| 기능표 근거 묶음 표 36·42·43·46·51·55행의 `remote-*.rs`·`native/taide-remote-web` 링크 | `docs/quality-assurance/2026-10-09-native-function-matrix.md` | "이번 묶음 ID 행만 갱신" 규칙(근거 묶음 표는 ID 행이 아님). 파일 삭제 뒤 끊긴 링크가 되므로 메인이 기능표 정리 때 지우거나 옮긴 파일(`system-usage.rs`·`settings-ports.rs`)로 바꿀 것을 권합니다 |
| 저장소 루트 `README.md` 27행 "Remote control" | `README.md` | 이 README는 출시 중인 Tauri 앱(React·Monaco·xterm)을 설명하고 native 앱을 말하지 않습니다(`rg -n -i native README.md`는 7행 "agent-native"뿐). Tauri 원격은 배치 33까지 남으므로 바꾸지 않음 |

## 3. removal-matrix

- 원격 30행(`remote-entry-1~4`, `remote-base-1~4`, `remote-shell-1~4`, `remote-editor-1~5`, `remote-explorer-1~3`, `remote-git-1~2`, `remote-terminal-agent-1~3`, `remote-settings-1`, `remote-preview-1~4`)과 원격 클라이언트 동결 행 `preview-39`(frozen)를 `not-applicable`로 바꿨습니다. 이전 판정은 partial 28, missing 1(`remote-entry-4`), complete 1(`remote-terminal-agent-1`), frozen 1(`preview-39`)입니다.
- 범위 열 맨 앞에 같은 비고를 넣었습니다: "2026-12-14 사용자 결정으로 삭제(docs/acknowledge/2026-12-14-native-remote-removal.md). native 원격 접속 기능과 `native/taide-remote-web`을 지웠습니다. QA `2026-12-14-native-lane-rw-removal-prune-docs.md`. 이전 판정 X, 삭제 전 기록: …". 기존 본문은 삭제 전 기록으로 그대로 둡니다. `remote-terminal-agent-1`에는 데스크톱이 쓰는 emulator crate가 그대로라는 한 문장을 더했습니다.
- 원격 절 머리 목록 끝에 "갱신(2026-12-14)" 한 줄(30행·preview-39 not-applicable, 행 추가 중단)을 더했습니다.
- 원격 접속을 다루는 데스크톱 행: settings-49~53은 앞 묶음(server)에서 이미 not-applicable입니다. 요구사항 열에 원격이 들어간 나머지 데스크톱 행(git-4·git-6 Git 원격, settings-46·47 Sync 원격, explorer-search-19·preview-4 "브라우저에서 열기", commands-ui-91 TS hook 이미 not-applicable)은 원격 접속 기능이 아니어서 바꾸지 않았습니다.
- 상단 합계 표는 건드리지 않았습니다(메인 몫).
- 집계: `bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils/2026-11-30-native-matrix-count.ts --remote` exit 0, 출력:

```text
{"complete":582,"not-applicable":26,"partial":5,"rows":613,"denominator":587,"percent":"99.1"}
5 shell-100(partial) terminal-agent-19(partial) terminal-agent-79(partial) preview-14(partial) preview-15(partial)
{"scope":"remote","not-applicable":30,"rows":30}
0
```

데스크톱 not-applicable은 앞 묶음 끝 25에서 26(preview-39)입니다. 상단 합계 표의 preview 행(frozen 1)은 메인이 맞춥니다.

## 4. removal-docs

| 문서 | 바꾼 것 |
| --- | --- |
| `docs/handoff/native-completion/03-architecture.md` | 1.1절 crate 표에서 `native/taide-remote-web` 행을 지우고 앱 행의 "원격 HTTP/WS·IDE 서버" → "IDE 서버". 1.1절 끝·1.2절 끝·11.1절(터미널 Hub의 원격 포트 줄)·11.2절(원격 미리보기 줄) 끝에 "갱신(2026-12-14, rw-removal prune-docs)" 한 줄씩 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 0.2절 5번(remote-web 동결·lane 기록)과 6번(휴지통 표 첫 행 `remote_files` 검사 없어짐), 1.0절 표 뒤(P21·Wasm check), 31-A3(절차 6 Wasm check), 31-A4(절차 4·7, 완료 기준 예외), 31-A5(사실·절차 1·2의 remote-web), 31-B4(원격 경로 span 위치), 31-B5(remote 보안 항목), 33-1 표 뒤(Specta P21, probe 도구) 끝에 "갱신(2026-12-14)" 줄. 31-B2·B6·B7은 앞 묶음 줄로 충분해 더하지 않음 |
| `docs/handoff/native-completion/04-rules-and-conventions.md` | 3절 머리 줄, 3절 4번(기능표 frozen), 4절 3번(remote-web lock) 줄 끝에 "갱신(2026-12-14)" |
| `docs/handoff/native-completion/30-pending-permissions.md` | 머리 인용의 P21·P22 항목 아래 "갱신(2026-12-14)" 하위 줄, 표 P21 행의 마지막 열 끝에 "갱신(2026-12-14)" |
| `docs/deployment.md` | CI `native` job 표의 toolchain에서 `wasm32-unknown-unknown` 삭제, 게이트 단계 설명에서 remote-web 3단계 삭제(21단계), release `native` job에서 `wasm-bindgen-cli 0.2.129` 설치 삭제(앞 묶음의 yml 변경과 맞춤). 7절(도메인 원격 서빙) 머리에 "Tauri 앱 기준, native에는 원격 없음" 인용 두 줄 |
| `docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md` | 제목 아래 "2026-12-14 사용자 결정으로 폐기" 인용 한 줄. 본문 그대로 |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | M절(원격 접속 서버) 머리에 "2026-12-14 사용자 결정으로 폐기" 인용 한 줄(M-1~M-8과 에이전트 명령 표 9번). 본문 그대로 |
| `THIRD_PARTY_LICENSES.md` | 4.1절 참고 |

### 4.1 THIRD_PARTY_LICENSES.md와 entry-security-5

- 지운 원격 웹 번들 전용 고지: Codicons 절의 `native/taide-remote-web/web/fonts/codicon.ttf` 문단(데스크톱 `native/taide-native-app/assets/codicons/codicon.ttf` 고지는 그대로), 머리말의 "bundled fonts served to the remote browser client", regress·iana-time-zone 절의 "frozen browser Wasm client" 언급.
- Noto Sans KR·JP 절: 원격 런타임 글꼴 설명을 지우고, 같은 파일(바이트 동일: `diff -rq native/taide-native-app/tests/fixtures/fonts native/taide-remote-web/web/fonts`가 ttf 차이 없음, OFL 두 파일 `diff -q` 동일)이 있는 앱 검사 fixture 경로로 바꿨습니다. 번들에 들어가지 않고 글꼴 검사만 읽는다는 문장을 넣었습니다. OFL 전문은 그대로 둡니다(fixture도 저장소로 배포되므로 고지를 지우지 않음).
- entry-security-5의 egui 기본 글꼴: 데스크톱 번들에도 해당합니다. 근거: 앱 `Cargo.toml` 54행 eframe `features = [.., "default_fonts", ..]` → `native/vendor/eframe/Cargo.toml` 71행 `default_fonts = ["egui/default_fonts"]` → 앱 `Cargo.lock` 1643행 `epaint_default_fonts`. 그 crate(0.36.2, registry 소스)의 `src/lib.rs`가 `Hack-Regular.ttf`·`NotoEmoji-Regular.ttf`·`Ubuntu-Light.ttf`·`emoji-icon-font.ttf`를 `include_bytes!`로 싣고, crate license는 `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`입니다. 그래서 "egui default fonts (compiled into the Rust-native app)" 절을 더했습니다: 네 글꼴의 라이선스와 crate `fonts/`의 저작권 표기(Hack `Hack-Regular.txt`: Source Foundry MIT·Bitstream Vera License·DejaVu public domain, emoji-icon-font: John Slegers MIT), Noto Emoji는 OFL 1.1(같은 파일의 OFL 전문 참조, crate의 `OFL.txt`에 저작권 줄이 없어 저작권자를 지어 쓰지 않음), Ubuntu Font Licence 1.0 전문(crate `UFL.txt` 그대로). Bitstream Vera License 전문은 넣지 않았습니다(아래 7절 테스트 부채).
- 원격 쪽 지적(remote-public에 고지 파일이 없음)은 대상이 없어졌습니다. 데스크톱 번들에 고지 파일을 넣는 일(`scripts/package-native.ts`가 LICENSE·THIRD_PARTY를 번들에 복사하지 않음)은 이 lane 범위 밖입니다(31-B6 패키징 몫, 7절).

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --locked --offline --target-dir …` | exit 0, vendor 기존 경고 1건만 |
| `cargo check --quiet …/taide-native-editor/Cargo.toml --all-targets --locked --offline …` | exit 0 |
| `cargo check --quiet …/taide-native-app/Cargo.toml --all-targets --locked --offline …` | exit 0, 출력 경고는 모두 `native/vendor`(eframe·egui-input·wry-preview) |
| `cargo check --quiet …/{taide-native-terminal,taide-native-syntax,taide-native-retained}/Cargo.toml --all-targets --locked --offline …` | 셋 다 exit 0 |
| `cargo clippy --quiet …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --no-deps --locked --offline … -- -D warnings` | exit 0 |
| `cargo clippy --quiet … --all-targets --no-deps --locked --offline … -- -D warnings`(앱·editor·terminal·syntax·retained 각각) | 다섯 다 exit 0 |
| `cargo fmt --manifest-path …/<crate>/Cargo.toml -- --check`(앱·UI·editor·terminal·syntax·retained) | 여섯 다 exit 0 |
| UI 전체: `cargo test --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline … --no-fail-fast -- --skip snippet_` | lib `497 passed; 3 filtered out`, 통합 target 모두 ok(`tests/editor_surface.rs` 89 passed). 실패 1개는 앞 묶음과 같은 `tests/snippet-parser.rs` `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`(worktree에 node_modules가 없어 bun oracle이 Monaco 원본을 찾지 못함, 이 lane 변경과 무관, 메인이 병합 게이트에서 실행) |
| editor 전체: `cargo test --quiet …/taide-native-editor/Cargo.toml --locked --offline … --no-fail-fast` | exit 0, 91개 target 모두 `test result: ok`(실패 0, 기존 `#[ignore]` 1). `tests/find.rs`의 `replacement_edits`·`find_*_with` 검사 포함 |
| 앱 lib 전체(lane 예외 1): `cargo test --quiet …/taide-native-app/Cargo.toml --lib --locked --offline … --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>` | exit 0, `1347 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 99.93s`. `string_audit` 포함. 흔들림 일곱 검사 실패 없음(단독 재실행 불필요). 이 묶음은 사용자 문구를 더하지 않음 |
| LSP mock | `…/targets/rw-removal/debug/examples/native-lsp-mock` 있음(앞 묶음 빌드 재사용) |
| 완료 조건 rg `rg -n 'target_arch = "wasm32"' native -g '!**/vendor/**' -g '!**/taide-remote-web/**'` | 0줄 |
| 지울 경로를 가리키는 살아 있는 참조: `rg -n --hidden "taide-remote-web|taide_remote_web|remote-public|build-remote-web|m8-remote-rust|wasm-bindgen|wasm32" native scripts tools .github package.json <살아 있는 docs/utils script 3개>`(vendor·remote-web·Cargo.lock·지울 파일·md 제외) | 0줄 |
| `rg -n "crate::remote_|mod remote_|remote-[a-z]+(-tests)?\.rs"` 앱 `src`·`tests`·UI(지울 `remote-*.rs` 제외) | 1줄: `domains/settings.rs` 1855행 `#[path = "../application-settings-sync-remote-tests.rs"]`(Sync 검사 파일, 지우지 않음) |
| `bun …/docs/utils/2026-11-30-native-matrix-count.ts --remote` | exit 0, 3절 출력 |

실행하지 않은 것: remote-web wasm check(lane 지시가 이 lane에서 적용하지 않는다고 했고, 앞 묶음이 지운 `Query::RemoteStatus` 등 때문에 그 crate는 이미 컴파일되지 않으며 메인이 지웁니다), 앱 통합 검사(이 묶음은 앱 코드를 바꾸지 않음. 앞 묶음이 바뀐 API를 쓰는 14개 target을 실행했습니다), prettier(worktree에 node_modules가 없음. `docs/`와 `native/`는 `.prettierignore` 대상이고, 루트 `THIRD_PARTY_LICENSES.md`는 기존 문단 모양·목록 들여쓰기 4칸을 따랐습니다. 메인이 `bun run format:check`로 확인), GUI 실행.

## 6. 개수 대조

| 대상 | 시작 | 지운 검사 | 더한 검사 | 기대 | 끝 | 일치 |
| --- | --- | --- | --- | --- | --- | --- |
| 앱 lib | 1347 | 0 | 0 | 1347 | 1347(전체 실행 passed, filtered 0) | 예 |
| UI lib(`--features native-host,inspection`) | 500 | 0 | 0 | 500 | 500(497 passed + `snippet_` 3 filtered) | 예 |
| UI 통합 `tests/editor_surface.rs` | 90 | 1(2.2절) | 0 | 89 | 89(`--test editor_surface -- --list`) | 예 |

editor crate 검사는 지우거나 더하지 않았습니다(cfg 속성만 지움, 5절 editor 전체 결과).

## 7. 테스트 부채·남은 범위

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 데스크톱 번들 안 고지 파일 | 서명 번들 `TAIDE.app/Contents/Resources`에 LICENSE·THIRD_PARTY_LICENSES·글꼴 라이선스가 있는지 | `scripts/package-native.ts`가 복사하지 않음. 패키징 변경은 이 lane 범위 밖 | Ubuntu Font Licence 1)·OFL 2)의 "각 사본에 고지" 조건을 번들만으로는 채우지 못할 수 있음 | 31-B6 패키징·출시 전 |
| Bitstream Vera License 전문 | `THIRD_PARTY_LICENSES.md`의 egui 기본 글꼴 절 | 저작권·라이선스 이름만 적고 전문은 crate `Hack-Regular.txt`를 가리킴 | 고지 완결성 | 출시 고지 검토 때 |
| UI terminal 원격 전용 함수 | 2.4절 첫 행 | (b) 커밋 조건 불충족과 보존 목록의 "터미널 입력"으로 판단 보류 | 쓰이지 않는 공개 함수와 그 검사가 남음 | 메인이 지울지 정할 때 |

## 8. 메인이 지울 파일 (세 묶음 합계)

저장소 상대 경로입니다. 지운 뒤에도 세 묶음의 변경으로 빌드·검사·script·workflow·toml이 이 경로를 쓰지 않습니다(5절 rg 0줄). 이 묶음(3/3)은 파일 단위 삭제가 없어 새로 더한 경로가 없습니다.

1/3 client:

- `native/taide-remote-web`
- `scripts/build-remote-web.ts`
- `tools/m8-remote-rust-browser-probe.ts`
- `tools/m8-remote-rust-file-probe.ts`
- `tools/m8-remote-rust-presentation-probe.ts`
- `tools/m8-remote-rust-shell-probe.ts`

2/3 server:

- `native/taide-native-app/src/remote-agents-tests.rs`
- `native/taide-native-app/src/remote-agents.rs`
- `native/taide-native-app/src/remote-ai-tests.rs`
- `native/taide-native-app/src/remote-ai.rs`
- `native/taide-native-app/src/remote-assets-prepare-tests.rs`
- `native/taide-native-app/src/remote-assets-tests.rs`
- `native/taide-native-app/src/remote-assets.rs`
- `native/taide-native-app/src/remote-content-tests.rs`
- `native/taide-native-app/src/remote-dispatch-tests.rs`
- `native/taide-native-app/src/remote-dispatch.rs`
- `native/taide-native-app/src/remote-files-tests.rs`
- `native/taide-native-app/src/remote-files.rs`
- `native/taide-native-app/src/remote-gateway-tests.rs`
- `native/taide-native-app/src/remote-gateway.rs`
- `native/taide-native-app/src/remote-git-tests.rs`
- `native/taide-native-app/src/remote-git.rs`
- `native/taide-native-app/src/remote-http-tests.rs`
- `native/taide-native-app/src/remote-http.rs`
- `native/taide-native-app/src/remote-ide-tests.rs`
- `native/taide-native-app/src/remote-ide.rs`
- `native/taide-native-app/src/remote-layout-tests.rs`
- `native/taide-native-app/src/remote-layout.rs`
- `native/taide-native-app/src/remote-lsp-tests.rs`
- `native/taide-native-app/src/remote-lsp.rs`
- `native/taide-native-app/src/remote-plugins.rs`
- `native/taide-native-app/src/remote-preferences-tests.rs`
- `native/taide-native-app/src/remote-preferences.rs`
- `native/taide-native-app/src/remote-projects-tests.rs`
- `native/taide-native-app/src/remote-projects.rs`
- `native/taide-native-app/src/remote-search.rs`
- `native/taide-native-app/src/remote-serving.rs`
- `native/taide-native-app/src/remote-sync-tests.rs`
- `native/taide-native-app/src/remote-sync.rs`
- `native/taide-native-app/src/remote-terminal-tests.rs`
- `native/taide-native-app/src/remote-terminal.rs`
- `native/taide-native-app/src/remote-utilities-tests.rs`
- `native/taide-native-app/src/remote-utilities.rs`
- `native/taide-native-app/src/remote-ws-tests.rs`
- `native/taide-native-app/src/remote-ws.rs`

함께 추적에 넣을 파일(1/3에서 넘어옴): 미추적 `native/taide-native-app/tests/fixtures/fonts/`(ttf 2개, `OFL-*.txt` 2개). 앱 글꼴 검사가 읽고, 이번에 `THIRD_PARTY_LICENSES.md`가 이 경로를 고지합니다.

## 9. 범위 밖 변경

없음. 바꾼 파일: UI `editor_surface.rs`·`presentation.rs`·`font-preview.rs`·`settings-view.rs`(wasm32 판 `set_font_painter`만)·`keybinding-editor.rs`(doc comment 한 문장)·`tests/editor_surface.rs`, editor `find.rs`·`find-replacement.rs`, 기능표, 영역 문서 4개(03·20·04·30), `docs/deployment.md`, 체크리스트 2개, `THIRD_PARTY_LICENSES.md`, 이 QA. `Cargo.toml`·`Cargo.lock`은 바꾸지 않았습니다. fix-desktop-flaky 경계 파일은 건드리지 않았고, fix-desktop-3 경계 파일 가운데 `settings-view.rs`는 wasm32 cfg 두 함수만 고쳤습니다.
