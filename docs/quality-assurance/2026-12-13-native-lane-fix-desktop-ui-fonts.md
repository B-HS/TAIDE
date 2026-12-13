# 2026-12-13 native lane fix-desktop-ui 2/3: fonts (user-2)

lane `fix-desktop-ui`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui`(브랜치 `lane/fix-desktop-ui`). 시작 시 1/3(click) 묶음의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다. 버그 문서: `docs/bug/2026-12-13-native-ui-font-hangul-tofu.md`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-2 | fixed (UI 한글 네모 + UI 글꼴 예산 고갈). 자동 검사는 egui 글리프 해석(`has_glyph`)과 예산 분리까지, 실제 픽셀은 사용자 실기(7절). 간체 중국어 전용 글자와 macOS 밖 OS 의 UI 한글은 남음(8절). 예산 분리는 사용자 확인 대기(9절) | `native/taide-native-app/src/system_fonts.rs`(공용 `CJK_FONT_FALLBACKS`), `native/taide-native-app/src/ui-fonts.rs`(CJK 대체 face, face 재사용, `UI_FONT_BYTES`, 시스템 face 주입 seam `prepare_with`), `native/taide-native-app/src/terminal_fonts.rs`(`fallback_names`, UI 예산 분리 3줄), `native/taide-native-app/src/editor-fonts.rs`(`fallback_names` 사용) | 앱 lib `ui_fonts::tests::ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다`, `ui_fonts::tests::ui_fonts는_시스템_글꼴을_적재해도_시스템_face_뒤에_cjk_대체_글꼴을_붙여_한글을_그린다`, `ui_fonts::tests::ui_fonts는_터미널이_적재한_정적_cjk_face를_다시_읽지_않고_가까운_굵기로_ui_family에_공유한다`, `terminal_fonts::tests::terminal_fonts는_터미널_글꼴이_공유_예산을_다_써도_ui_굵기_family를_ui_예산으로_적재한다` |

검사 fixture: 저장소의 OFL 글꼴 `native/taide-remote-web/web/fonts/NotoSansKR-Variable.ttf`(10,414,588 B)를 읽기 전용 `Source::File` 로 주입 DB 에 넣고 family 이름만 공용 목록의 첫 이름으로 바꿉니다. 나머지 face 는 egui 내장 글꼴을 이름·굵기만 바꿔 씁니다. 남긴 검사는 실제 시스템 글꼴 DB 를 읽지 않습니다.

## 2. 원본 근거

- `src/shared/styles/global.css` 315: `font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans KR', sans-serif;`. 이 목록에 없는 글리프는 WKWebView 가 OS 대체 글꼴로 그립니다. macOS 에서 한글은 Apple SD Gothic Neo 입니다.
- `src/shared/lib/font-stack.ts` 1: `MONOSPACE_FONT_FALLBACK_STACK = ['ui-monospace', 'SFMono-Regular', 'Menlo', '"Apple SD Gothic Neo"', 'monospace']`. 원본이 이름으로 적은 CJK 글꼴은 이것 하나이고, 터미널·편집기 native 체인이 이미 같은 이름을 씁니다.
- 공용 목록 `system_fonts::CJK_FONT_FALLBACKS` 는 원본이 이름으로 적은 이 글꼴 하나로 두었습니다. 일본어 가나와 상당수 한자도 이 글꼴에 있습니다(진단: `日本語ひらがなカタカナ中文字繁體這個` 글리프 있음, `简`·`汉` 없음).

## 3. 진단과 실패 검사 → 통과 기록

### 3.1 실제 시스템 글꼴 진단 (이 lane 예외로 허용된 임시 검사, 실행 뒤 지움)

허용 근거: 메인 세션이 이 lane 작업자에게 준 지시문의 "이 lane 에만 적용되는 예외" 줄("user-2 의 원인 진단에 한해, 실제 시스템 글꼴 목록을 읽기 전용으로 읽는 임시 검사를 써서 실행해도 됩니다(글꼴 파일을 읽기만 하고 쓰지 않음). 그 임시 검사는 커밋 대상에 남기지 않고 지웁니다. 남기는 검사는 주입한 글꼴 DB 만 씁니다."). 리뷰 반영 때 이 지시문이 저장소에 저장돼 있는지 찾았지만(`rg "글꼴 목록을 읽기 전용" docs` 결과 없음) 없었습니다. 저장소 문서만으로는 확인되지 않는 근거이며, 지시문 전문을 `docs/` 에 남기는 일은 메인 세션 몫입니다. 읽은 대상은 `/System/Library/Fonts` 등 OS 글꼴 파일(읽기 전용)이고 사용자 데이터가 아닙니다.

`ui-fonts.rs` tests 에 임시 검사 `temp_diagnose_real_system_fonts` 를 넣어 `crate::system_fonts::database()`(face 1009개)를 읽기 전용으로 읽고 `--nocapture` 로 출력했습니다. 글꼴 파일은 읽기만 했습니다. 확인 뒤 검사를 지웠고(`grep -n "DIAG\|temp_diag\|eprintln" ui-fonts.rs` 결과 없음) 커밋 대상에 남지 않습니다.

수정 전(`prepare_requested`, 기본 Families):

- 경고: `native system UI font is unavailable; using font stack` 6회, `native UI font was refused; using fallback fonts` 16회. 사용자 로그와 같은 수입니다.
- 적재 바이트 합계 134,069,668 B / 한도 134,217,728 B. 터미널 121,655,488 B: `taide-terminal/0`·`-bold/0`·`-italic/0`·`-bold-italic/0` = `/System/Library/Fonts/Menlo.ttc` 2,134,132 B × 4(idx 0~3), `taide-terminal/1`·`-bold/1` = `/System/Library/Fonts/AppleSDGothicNeo.ttc` 55,323,000 B × 2(idx 0, 6), Courier New 계열 684,624·691,796·589,900·506,640 B. 이어서 codicon 140,956 B, UI 보통 `SFNS.ttf` 7,872,432 B, `HelveticaNeue.ttc` 4,400,792 B 가 들어가고 남은 예산 148,060 B.
- UI 체인: `Proportional` = `taide-ui/sans/400/0`(SFNS), `/1`(Helvetica Neue), `Ubuntu-Light`, `NotoEmoji-Regular`, `emoji-icon-font`. medium 은 같은 보통 face 들, `Monospace` 는 egui `Hack` 부터.
- 각 face 의 거절 사유: 예산 제한 없이(`usize::MAX`) `face_data` 를 부르면 Menlo, Apple SD Gothic Neo(4 굵기), Helvetica Neue, Arial, Hiragino Sans·Sans GB 모두 성공. 모두 `symlink_metadata` 상 symlink 아님. `PingFang.ttc`(78,222,888 B, `/System/Library/AssetsV2/...`)와 `Apple Color Emoji.ttc`(192,120,460 B)만 face 한도 64MiB 초과로 거절. 시스템 UI 글꼴 경로 `/System/Library/Fonts/SFNS.ttf`(7,872,432 B, symlink 아님), `system_face` 는 예산 `usize::MAX`·64MiB·32MiB·16MiB 모두 성공. 고정폭 시스템 face 는 218,796 B 로 3 굵기 모두 성공.
- 결론: 형식·symlink·head 대조 실패는 없고 모든 거절은 공유 예산 고갈입니다. macOS 27 글꼴 변화의 증거는 없습니다.

수정 뒤(같은 임시 검사, 지우기 전 마지막 실행. 아래 수치와 체인은 이 1회 실행의 기록이며 저장소에 남은 검사로는 재현되지 않습니다. 기기마다 시스템 글꼴 크기가 달라 값도 다를 수 있습니다):

- 경고 0회. 합계 169,198,304 B = 터미널 121,655,488 B(128MiB 안) + UI 47,542,816 B(codicon 140,956 + SFNS 7,872,432 × 4 + Helvetica Neue 4,400,792 × 3 + Arial 773,236 + Arial Bold 750,984 + 고정폭 시스템 face 218,796 × 3 + Monaco 529,148, 64MiB 안).
- `Proportional` = `taide-ui/sans/400/0`(SFNS), `/1`(Helvetica Neue), `/2`(Arial), `taide-terminal/1`(Apple SD Gothic Neo, 터미널 적재분 재사용), egui 기본.
- `Monospace` = 고정폭 시스템 face, `taide-terminal/0`(Menlo 재사용), Monaco, `taide-terminal/2`(Courier New 재사용), `taide-terminal/1`(CJK), egui 기본.
- semibold 의 Helvetica Neue Bold(idx 1)와 Arial Bold 는 bold family 에서 같은 이름으로 재사용됐습니다.

### 3.2 실패 검사 (수정 전 코드)

```
cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui -- ui_fonts::tests::ui_fonts는_시스템_글꼴 terminal_fonts::tests::terminal_fonts는_터미널_글꼴이_공유_예산을 --test-threads=2
ui_fonts::tests::ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다 --- FAILED
terminal_fonts::tests::terminal_fonts는_터미널_글꼴이_공유_예산을_다_써도_ui_굵기_family를_ui_예산으로_적재한다 --- FAILED
panicked at src/ui-fonts.rs:377:9: assertion `left == right` failed
  left: [Proportional, Name("taide-ui-medium"), Name("taide-ui-semibold"), Name("taide-ui-bold")]
 right: []
panicked at src/terminal_fonts.rs:911:13: Proportional
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1414 filtered out
```

이때 첫 검사는 sans 4개 family 만 단언했습니다. 7개 family 로 넓힌 것은 수정 뒤입니다(3.4).

기준(수정 전 코드 + 새 검사 2개): `-- fonts` → `11 passed; 2 failed`(실패는 새 검사 2개). 기존 글꼴 검사 통과 수는 11입니다.

### 3.3 중간 단계 (예산 분리·재사용만, CJK 단계 없음)

예산 분리가 CJK 를 대신하지 않는 것을 확인하려고 CJK 단계를 넣기 전에 실행했습니다. 이 단계에서 3번째 검사와 seam 검사를 더했습니다.

```
cargo test ... --lib ... -- fonts --skip temp_diagnose --test-threads=2
ui_fonts::tests::ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다 --- FAILED   (left: [Proportional, taide-ui-medium, taide-ui-semibold, taide-ui-bold])
ui_fonts::tests::ui_fonts는_시스템_글꼴을_적재해도_시스템_face_뒤에_cjk_대체_글꼴을_붙여_한글을_그린다 --- FAILED   (같은 4개)
ui_fonts::tests::ui_fonts는_터미널이_적재한_정적_cjk_face를_다시_읽지_않고_가까운_굵기로_ui_family에_공유한다 --- FAILED   (panicked: Proportional)
test result: FAILED. 12 passed; 3 failed
```

예산 분리 검사 `terminal_fonts는_터미널_글꼴이_공유_예산을_다_써도_...` 는 이 단계에서 통과했습니다.

### 3.4 통과 (최종 코드)

| 명령(공통: `--manifest-path .../native/taide-native-app/Cargo.toml --locked --offline --target-dir .../targets/fix-desktop-ui`) | 결과 |
| --- | --- |
| `cargo test --quiet ... --lib -- fonts --test-threads=2` | 15 passed, 0 failed (기존 11 + 새 4) |
| `cargo test --quiet ... --lib -- fonts font_preview terminal_surface::tests::글꼴 terminal_surface::tests::셀_그리기 problems:: markdown string_audit --test-threads=2` | 87 passed, 0 failed |
| `cargo test --quiet ... --lib -- terminal_surface:: presentation settings_ui font --test-threads=2` | 77 passed, 0 failed |
| `cargo test --quiet ... --lib -- 실제_app_탐색기_행_이름_글자_위_클릭 실제_app_탐색기는_트리_로딩중에도 --test-threads=2` (실제 `NativeApplication::new` → `terminal_fonts::load` → `set_fonts` 경로를 지나는 App 검사) | 2 passed, 0 failed |
| `cargo check --quiet ... --all-targets` | exit 0, 앱 crate 경고·오류 0(vendor 경고만) |
| `cargo fmt --manifest-path .../native/taide-native-app/Cargo.toml -- --check` | exit 0 |

넓은 필터 87개·77개는 수정 전 통과 수를 따로 기록하지 않았습니다. 수정 뒤 실패 0 입니다. lane 규칙("고치기 전 통과 수를 먼저 기록")에서 벗어난 점입니다. 지금 수정 전 코드로 되돌려 다시 재려면 git 상태 변경(stash·checkout)이 필요해 이 lane 에서는 할 수 없습니다. 대신 리뷰 반영 때 두 필터를 포함하는 더 넓은 필터를 수정 뒤 코드로 실행했고(9.3절, 379 passed, 0 failed), 기준 커밋 `da85431e` 와의 비교는 메인 병합 게이트의 앱 전체 실행으로 확인합니다.

UI crate(`taide-native-ui`)와 `taide-model` 은 바꾸지 않아 remote-web wasm check 와 UI crate 전체 검사는 실행하지 않았습니다. 새 사용자 문구는 없습니다(경고 문자열은 기존 로그 문구 그대로). string_audit 은 위 87개 안에서 통과했습니다.

## 4. 구현

- `system_fonts.rs` 7: `CJK_FONT_FALLBACKS = ["Apple SD Gothic Neo"]`. 목록은 여기 한 곳에만 있습니다.
- `terminal_fonts.rs` 21~27: 옛 `FONT_FALLBACKS` 를 `MONOSPACE_FALLBACKS`(SFMono-Regular, Menlo) + 공용 목록을 잇는 `fallback_names()` 로 바꿨습니다. 터미널(220행)·편집기(`editor-fonts.rs` 124행)가 같은 순서로 씁니다. 동작 변화는 없습니다.
- `terminal_fonts.rs` 290~296: UI 에 자기 예산 `ui_fonts::UI_FONT_BYTES` 와 터미널이 적재한 face 목록 `shared` 를 넘깁니다. 터미널·편집기는 그대로 128MiB 를 나눠 씁니다.
- `ui-fonts.rs`:
  - `prepare`(44~57)는 macOS 에서 `system_face`, 그 밖에서는 없음을 주입해 `prepare_with`(132~)를 부릅니다. seam 은 검사에서 시스템 face 적재 성공 경로를 지나기 위한 것입니다.
  - 1단계(7개 family): 시스템 face → `UI_FONT_STACK`/`CODE_FONT_STACK` 이름 → generic 질의. 같은 face 는 `reused`(59~64)로 이미 적재한 이름을 쓰고(터미널 `shared` 의 정적 face 포함, 가변 face 는 같은 굵기일 때만), 없으면 `load`(103~130, `face_data` + `wght` 좌표 + 예산)로 적재합니다.
  - 2단계(7개 family): `CJK_FONT_FALLBACKS` 를 그 family 굵기로 찾아 정확한 적재 face → `nearest`(66~81, 같은 family 에서 굵기 차이가 가장 작은 적재 face) → 새 적재 순으로 붙입니다.
  - 3단계: 원래 순서대로 family 를 등록하고 기존처럼 Proportional/Monospace 체인을 뒤에 잇습니다. 이미 있는 이름은 건너뜁니다.
- 경고 문구와 이름 규칙(`taide-ui/{sans|mono}/{weight}/{n}`)은 그대로입니다.

## 5. 실제 앱 경로

- 시작: `main.rs` → `NativeApplication::new`(`application.rs` 303~321) → `terminal_fonts::load` → `prepare_requested(system_fonts::database(), …)` → `ui_fonts::prepare(…, UI_FONT_BYTES, &shared)` → `egui.set_fonts`.
- 설정 변경 재적재: `terminal_fonts::Loader::update` → `prepare_requested(&source(), …)` → `context.set_fonts`.
- 새 검사 4개 중 3개는 이 공통 함수 `prepare_requested` 를 주입 DB 로 지나고, 한글 단언은 `set_fonts` 한 egui `Context` 의 `fonts_mut(|f| f.has_glyph(...))`(epaint `Font::has_glyph`, 대체 글리프면 거짓)로 합니다. 시작 경로 자체는 시스템 DB 가 고정이라 주입 DB 로 지날 수 없습니다. 위 App 검사 2개가 시작 경로가 깨지지 않았음을 확인합니다.
- UI 글꼴 체인을 쓰는 다른 곳: Markdown 미리보기와 설정 화면은 같은 7개 family(`font_families` 의 MEDIUM·SEMIBOLD·BOLD·CODE_SEMIBOLD·CODE_BOLD, Proportional, Monospace)를 씁니다. 편집기(`taide-editor`, `-bold`)와 터미널은 `fallback_names()` 로 같은 CJK 이름을 씁니다. 설정 글꼴 선택 목록의 이름 미리보기(`font-preview.rs` 199~ `rasterize`)는 usvg 가 fontdb 전체에서 대체 글꼴을 골라 이 체인과 무관합니다. codicon family 는 아이콘 전용입니다.

## 6. 원본과 다르게 둔 점

- 원본은 OS 대체 글꼴 목록 전체를 쓰지만 native 는 원본이 이름으로 적은 Apple SD Gothic Neo 하나만 붙입니다. 간체 중국어 전용 글자는 보이지 않습니다(8절).
- 원본 WebKit 은 medium·semibold 한글에 AppleSDGothicNeo-Medium·SemiBold 를 쓰지만, native UI 는 이미 적재한 가장 가까운 굵기를 재사용합니다(기본 설정에서 medium → 보통, semibold·bold → 굵게). 이 글꼴은 55,323,000 B 짜리 collection 하나여서 굵기마다 파일 전체를 다시 복사해야 하기 때문입니다.
- UI 글꼴 예산을 터미널·편집기와 나눠 정의 바이트 최대가 128MiB 에서 192MiB 로 늘었습니다. face 당 64MiB 한도와 O_NOFOLLOW·NONBLOCK·CLOEXEC, 파일 종류·크기·성장 검사는 그대로입니다. 근거는 3.1절 실측입니다(터미널 121,655,488 B, UI 47,542,816 B).

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 한국어 UI 로 앱을 열고 탭·사이드바·설정·메뉴·Problems·Markdown 미리보기의 한글을 봄 | 네모 없이 한글이 보임 | 자동 검사는 egui 글리프 해석까지만 확인합니다. 실제 픽셀은 GUI 실행이 금지라 확인하지 않았습니다 |
| 같은 실행 로그 확인 | `native system UI font is unavailable`·`native UI font was refused` 경고가 없음 | 3.1절 진단과 같은 조건입니다 |
| 탭 제목·Problems 제목 등 medium·semibold 글자와 UI 고정폭 글자를 봄 | SF 의 해당 굵기, 고정폭은 SF Mono 로 보임(수정 전에는 보통 굵기·Hack) | 원인 2 의 화면 영향입니다 |
| 간체 중국어 파일명(예: `简体.txt`)을 탐색기에서 봄 | 지금은 네모로 보임(남은 범위) | 8절 테스트 부채 |

## 8. 테스트 부채와 남은 범위

- 간체 중국어 전용 글자: 재현 조건 = 탐색기·탭·편집기·터미널에 `简`·`汉` 같은 글자. 생략 이유 = 원본이 이름으로 적은 CJK 글꼴은 Apple SD Gothic Neo 뿐이고, `Hiragino Sans GB`(23,510,656 B, 굵은 face 도 같은 collection)를 공용 목록에 넣으면 터미널 예산이 굵기마다 늘어나며 `PingFang.ttc` 는 face 한도를 넘습니다. 남은 위험 = 중국어 사용자에게 네모. 실행 시점 = 대체 글꼴 추가를 결정할 때.
- 시작 경로(`terminal_fonts::load`)에 글꼴 DB 주입 seam 이 없어 시작 시 한글 체인을 App 검사로 단언하지 못합니다. 실제 시스템 글꼴에 기대는 검사는 기기마다 달라 만들지 않았습니다. 같은 함수 `prepare_requested` 를 주입 DB 로 검사합니다.
- epaint 0.36.2 `FontsImpl::new` 가 `font_data` 이름마다 바이트를 복제합니다(`fonts.rs` 391~396, 981~994). 상주 메모리는 정의 바이트의 약 2배입니다. `styled_chain` 의 별칭 이름(같은 `Arc` 다른 이름)도 복제되어 기대만큼 줄지 않습니다. 범위 밖이라 고치지 않았습니다.
- 기능표: UI 글꼴 스택(`global.css` 315)을 맡은 행이 없습니다. commands-ui-86 은 `global.css` 6~297, commands-ui-87 은 보조 클래스만 다룹니다. 새 행을 추가하려면 결정이 필요해 이번 묶음은 기능표를 바꾸지 않았습니다.
- 영역 문서(10·12·15·03)에도 UI 글꼴 절이 없어 갱신 줄을 더하지 않았습니다. `16-remaining-commands-ui.md` 898행의 "글꼴 face는 `APP/ui-fonts.rs`"는 지금도 맞습니다.

## 9. 리뷰 반영 수정 (2026-12-13)

리뷰 차단 항목은 없었습니다. 과대 판정 2건(user-2 fixed 범위, 지운 임시 진단의 수치)과 비차단 항목 가운데 이 묶음에 해당하는 것을 다뤘습니다.

### 9.1 판정과 근거 문장

- user-2 판정은 fixed 로 둡니다. 사용자 보고(UI 한글 네모)의 원인 두 가지(UI 체인에 CJK 없음, 터미널이 공유 예산을 먼저 다 씀)를 모두 고쳤고, 새 검사 4개가 주입 DB 로 `prepare_requested`·`prepare_with` 를 지나 egui `Fonts::has_glyph` 로 한글 해석을 단언합니다. 자동 검사가 닿지 않는 실제 픽셀, 간체 전용 글자, macOS 밖 OS 는 1절 판정 칸과 7·8절에 적었습니다.
- 3.1절 수정 뒤 수치(경고 0회, 합계 169,198,304 B)는 지운 임시 진단의 1회 실행 기록이라고 3.1절과 버그 문서 "해결"·"검증"에 밝혔습니다.
- 3.1절 임시 진단의 허용 근거를 3.1절 첫 단락에 적었습니다(저장소에서 지시문을 찾지 못한 사실 포함).

### 9.2 코드 정리

- `ui-fonts.rs`: 이름 형식 `format!("taide-ui/{role}/..")` 3곳과 `role` 계산 2곳을 `face_name(is_monospace, weight, index)` 하나로 모았습니다. 시스템 face 이름의 `/0` 은 그 시점의 `chain.len()`(항상 0)으로 바꿔 세 곳이 같은 식을 씁니다. 이름은 바뀌지 않습니다(`ui_fonts::tests` 의 `taide-ui/sans/400/`·`/0` 단언이 통과).

### 9.3 담당 lane 밖 파일과 병합 위험

- `terminal_fonts.rs` 를 고친 사유: 결함 원인 2(공유 예산)가 이 파일의 `prepare_requested` 에서 UI 에 터미널과 같은 `remaining` 을 넘기는 줄이었고, 원인 1 의 공용 CJK 목록을 터미널·편집기와 한 곳에서 쓰려면 옛 `FONT_FALLBACKS` 를 바꿔야 했습니다. 바꾼 곳은 상단 상수와 `fallback_names`(20~27행), `prepare_requested` 의 대체 목록 한 줄(219행)과 UI 호출부(289~296행), 테스트 모듈 끝 새 검사입니다.
- 메인(`to_rust_native`)은 lane 시작 뒤 `79c8b0ca` 에서 같은 파일의 `styled_data`·`styled_chain`(기준 339~415행)과 테스트 모듈 중간(기준 804행 뒤 새 검사)을 바꿨습니다(`git diff HEAD to_rust_native -- terminal_fonts.rs`). 이 lane 의 hunk 와 줄 범위가 겹치지 않아 텍스트 충돌은 예상하지 않지만, 변경이 미커밋이라 실제 병합은 시험하지 못했습니다.
- 의미 충돌 검토: 메인 변경은 기울임 정적 face 를 `shared` 에 더 넣습니다. UI 는 `shared` 에서 굵기 축이 없는 face 만 받고, UI 가 고르는 face ID(정체 스타일 이름·generic 질의·CJK 이름, fontdb 질의 기본 `Style::Normal`)로만 재사용하므로 기울임 face 가 UI family 에 들어갈 경로는 보이지 않습니다. 예외는 CJK 단계의 `nearest` 로, 같은 family 이름의 적재 face 를 스타일 구분 없이 굵기만 봅니다. 공용 목록의 Apple SD Gothic Neo 에는 기울임 face 가 없어 지금은 해당하지 않고, 기울임 face 가 있는 CJK 글꼴을 목록에 더할 때 다시 봐야 합니다(이 사정은 메인 변경 전 기준 코드에서도 같습니다. 기준 코드도 정적 기울임 face 를 `shared` 에 넣었습니다). 병합 뒤 `-- fonts`(이 lane 기준 15개)와 `-- terminal_fonts`(메인 새 검사 포함)를 다시 돌려야 합니다.
- `application.rs` 는 이 lane 1줄(327행, click 묶음)이고 메인 변경은 1275행 이후 성능 계측 줄이라 겹치지 않습니다.

### 9.4 예산 분리 결정의 기록 위치

- UI 글꼴 예산 분리(정의 바이트 최대 128MiB → 192MiB, epaint 복제까지 치면 상주 약 2배)는 원본에 대응 개념이 없는 자원 한도라 작업자가 정한 것입니다. 사용자 결정이 아니므로 `docs/acknowledge`·`06-decisions.md` 에 결정으로 적지 않고, 옛 QA `2026-10-04-m8-native-ui-fonts.md` 14행("terminal+UI 공유 128MiB")과 18행(CJK cascade)에 갱신 줄을 달았으며 lane 결과의 사용자 결정 항목으로 올렸습니다. 추천: 분리 유지(되돌리면 기본 설정에서 UI medium·semibold·bold·고정폭 face 가 다시 거절됨, 3.1절 진단).

### 9.5 검증

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui`) | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path .../taide-native-app/Cargo.toml --lib -- 실제_app_탐색기_행_이름_글자와_아이콘 fonts --test-threads=2` | 16 passed, 0 failed(fonts 15 + click 묶음 실제 App 1) |
| 앱 lib `-- explorer settings status auxiliary_window problems presentation string_audit project_rail tab_ breadcrumb fonts font_preview terminal_surface markdown font --test-threads=2 --skip <휴지통 검사 3개>` | 379 passed, 0 failed(3.4절 87개·77개 필터를 포함) |
| `cargo check --quiet --all-targets` 앱 | 통과(vendor 기존 경고만) |
| `cargo fmt --manifest-path .../taide-native-app/Cargo.toml -- --check` | 통과 |

- 3.4절 표의 실제 App 필터 `실제_app_탐색기_행_이름_글자_위_클릭` 은 그때의 검사 이름이고, click 묶음 리뷰 반영에서 `실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_..` 으로 바뀌었습니다(click QA 8.2절).
