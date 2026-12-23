# fix-desktop-38 screens: 검색 목록, 좁은 설정 화면, 저장된 단축키, 미리보기

lane `fix-desktop-38` 2/2 묶음입니다. 대상은 search-1, language3-3, settings-7, migration-2, preview-1, preview-4이고 전문은 `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-38-screens.md`입니다. 앞 묶음(common)의 미커밋 변경 위에서 작업했습니다.

경로 약어: `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`. 드라이버 시나리오와 캡처는 `TAIDE-lanes/parity/lanes/fix-desktop-38/{scenarios,shots}`에 있습니다.

## 1. 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| search-1 | fixed | `UI/search-panel.rs`(`is_new_run`), `UI/search-results.rs` | UI `새로_실행한_검색은_목록_맨_위부터_보이고_결과를_이어_받는_동안에는_옮긴_스크롤을_그대로_둔다`, 앱 `실제_app은_아래로_옮긴_결과에서_검색어를_바꾸거나_enter로_다시_실행하면_첫_결과부터_보인다` |
| language3-3 | fixed | `UI/settings-rows.rs`(새 파일), `UI/settings-view.rs`, `settings-sections-view.rs`, `settings-code-view.rs`, `settings-number-input.rs`, `ui-button.rs` | UI `좁은_창에서도_모든_설정_카드는_원본_min_w_0처럼_…`(세 언어, 폭 8개, 상태 2개), 앱 `실제_app의_설정은_세_언어와_좁은_창에서_모든_카드의_폭이_같고_…`(실제 글꼴, 창 720·800·860·1000) |
| settings-7 | fixed | 위와 같음("Custom themes" 줄은 `rows::text_and_buttons`) | 위 두 검사(카드 왼쪽 끝, 글과 단추의 겹침도 단언) |
| migration-2 | fixed | `UI/keymap.rs` | UI `저장된_사용자_단축키는_native가_더한_기본_키보다_앞서고_…`, `해제하거나_chord로_둔_사용자_항목은_…`, `native가_더한_chord도_사용자가_같은_키에_둔_…`, `편집기에서_사용자가_정한_chord의_첫_키와_둘째_키는_…`, `사용자_단축키에_밀려난_native_명령은_단축키_편집기_목록에서_…`, 앱 `실제_app은_저장된_사용자_단축키가_새_기본_키와_겹치면_…` |
| preview-1 | fixed | `APP/editor-markdown-html.rs`, `native/taide-native-editor/src/documentation.rs`(`Block::Aligned`), `UI/editor-markup-preview.rs`, `editor-markup-aligned.rs`, `editor-markup-code.rs`, `editor-markup-table.rs`, `editor-markup-flow.rs`, `editor-markup.rs`, `APP/editor-markup-autolinks.rs`, `editor-documentation-images.rs` | 앱 `실제_markdown_미리보기는_html_align을_제목_문단_div와_그_안의_그림에_적용하고_안쪽_align이_이긴다`, `html_align은_제목_문단_div_center에서만_…`, UI `정렬된_요소_안의_제목_문단_인용_목록_표는_…`. 리뷰 반영(11절): 앱 `실제_markdown_미리보기는_가운데와_오른쪽_정렬_안의_긴_명령을_…`, UI `정렬된_요소_안의_코드_블록은_…`, `정렬된_문단은_인라인_코드가_있어도_…` |
| preview-4 | fixed(원본과 다르게 둠) | `UI/preview_spreadsheet_csv.rs` `source` | 앱 `bom이_없는_csv는_utf8로_올바르면_utf8로_읽고_…`, `csv_host의_…`(host 경로에 한글 행 추가) |
| seen-1 좁은 창에서 테마 카드의 이름이 "…"로만 보임 | fixed | `UI/settings-view.rs` `THEME_MIN_WIDTH` | UI `좁은_창의_설정에서도_이름_글과_테마_이름은_읽을_수_있고_넓은_창에서는_원본_폭을_지킨다` |

실제 앱 경로: `main.rs` → `NativeApplication` → 검색 패널 / 설정 탭 / `shell_keymap`과 편집기 키 입력 / 마크다운 분할 미리보기 / 표 미리보기. 앱 검사 4개와 5절의 캡처가 이 경로를 지납니다. CSV는 host 통합 검사와 캡처입니다.

## 2. 고친 방법

- **검색**: 실행을 시작할 때 표시를 하나 세우고, 그 실행의 결과를 처음 그리는 프레임에서만 스크롤을 0으로 둡니다. 바꾸기 뒤의 재검색과 검색 편집기 탭도 같은 `start_run`을 지납니다.
- **설정 카드**: 카드 안쪽을 고정 폭의 열(`rows::begin_column`·`end_column`)로 그려, 한 줄이 넘쳐도 카드와 다음 카드의 폭이 변하지 않습니다. 이어서 넘치던 줄을 모두 고쳤습니다.
    - 글과 단추(`justify-between`): 원본처럼 글이 먼저 낱말 단위로 줄을 바꾸고, 가장 긴 낱말도 안 들어가면 단추가 다음 줄로 갑니다.
    - 단추 여러 개: 줄을 바꿉니다(`flex-wrap`). 한 줄보다 넓은 단추는 여백을 줄이고, 그래도 모자라면 말줄임표로 끝납니다.
    - 입력과 단추(토큰, 동기화): 입력이 80px보다 좁아지면 단추가 아래로 갑니다.
    - 이름과 고정 폭 칸(글 입력 224, 고르기 128, 숫자 80): 원본의 줄임(`truncate`)을 따르고, 이름에 48px이 남지 않을 때만 칸을 줄입니다.
- **단축키**: 결정 순서를 원본 항목과 사용자가 바꾼 항목 → 사용자가 정한 명령 키 → (편집기 초점일 때) 사용자가 정한 편집기 키 → native가 더한 기본 키로 바꿨습니다. 해제했거나 chord라서 실행되지 않는 명령, native에 실행 경로가 없는 편집기 동작은 기본 키를 막지 않습니다. 저장 형식과 단축키 편집기의 충돌 계산은 고치지 않았습니다(이미 서로의 충돌로 나옴, 검사로 고정).
- **정렬**: `h1`~`h6`·`p`·`div`의 `align`과 `<center>`를 `Block::Aligned`로 감쌉니다. 블록마다 하나씩 감싸므로 최상위 블록 번호(앵커)와 위아래 여백은 그대로입니다. 안쪽 정렬이 바깥을 이깁니다.
- **CSV**: BOM이 없으면 `std::str::from_utf8`이 성공할 때 UTF-8로, 아니면 지금처럼 바이트마다 한 글자로 읽습니다.

## 3. 검사가 놓쳤던 이유

- 검색: 결과를 한 번만 실행했고 스크롤을 옮긴 뒤 다시 실행하지 않았습니다.
- 설정: 기존 검사는 폭 1280과 620(카드 안쪽 약 320px)이고, 620에서는 스위치 행만 봤습니다.
- 단축키: 재지정 검사가 빈 키로만 옮겨 새 기본 키와 겹치는 경우가 없었습니다.
- 정렬: `align`은 표 칸에서만 봤습니다.
- CSV: SheetJS 결과를 정답으로 써서 깨진 글자가 기대값이었습니다.

## 4. 원본과 다르게 둔 점

- **CSV 인코딩**: 메인 결정입니다. CP949(한국어 Excel)는 이번에도 Latin-1 글자로 보입니다. 드물게 CP949 바이트가 UTF-8로도 올바르면 UTF-8로 읽습니다.
- **좁은 창의 설정**: 원본은 단추 줄이 카드 오른쪽 밖으로 넘칩니다. 줄을 바꾸거나 칸을 줄여 모두 카드 안에 둡니다. 창 폭 1000에서는 고치기 전과 좌표가 모두 같습니다(5절).
- **테마 고르기의 열 수**: 원본은 창 폭만 보고 3열을 씁니다. 카드가 128px보다 좁아지면 이름이 보이지 않아 열을 줄입니다. 창 800(사이드바 240)에서는 1열이라 모양 카드가 길어집니다.
- **`p` 안의 그림 정렬**: 원본의 그림은 `display:block`이라 `<p align="center">` 안에서도 왼쪽에 남을 수 있습니다. 메인 결정대로 그림과 배지도 정렬합니다. 배지는 한 줄에 하나씩 놓입니다(원본의 `display:block`을 따르던 기존 동작).
- `align="justify"`는 왼쪽 정렬로 그립니다. 양쪽 맞춤은 없습니다.
- `<div align="center">` 안의 표는 표 자체와 정렬을 정하지 않은 칸이 함께 가운데로 갑니다(HTML 규칙). 원본 화면으로는 확인하지 않았습니다.

- 중첩 `<code>`(`<code>` 안의 `<code>`)가 든 정렬 문단이 여러 줄이 되면 줄은 왼쪽 정렬로 남습니다. 문단 덩어리의 자리만 정렬됩니다. 원본은 줄마다 정렬합니다.

## 5. 드라이버 확인

| 시나리오(`before-`와 `after-`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `s-search` | "export"로 바꾸면 어떤 파일의 15번째 줄부터 보임 | 바꿀 때(b)와 Enter로 다시 실행할 때(c) 모두 첫 파일 머리부터 보임 |
| `s-keys` | ⇧⌘M이 문제 패널을 엶 | ⇧⌘M 줄 삭제, ⌘J Welcome, ⌥⌘S settings.json |
| `s-conflict`(after만) | - | 단축키 편집기의 "충돌만 보기"에 새 명령 3개와 사용자 명령 3개가 서로의 충돌로 나옴 |
| `s-md` | 모두 왼쪽 | 제목·문단·로고·배지·div 안이 가운데, 오른쪽 정렬 2개, 안쪽 `left`는 왼쪽 |
| `s-csv` | 한글·일본어·é가 깨짐 | 모두 읽힘. `bom`과 `euckr`는 표의 글자와 좌표가 고치기 전과 같음(EUC-KR은 여전히 깨져 보임) |
| `s-set-{en,ko,ja}-800` | 카드 안쪽 오른쪽 끝 763을 넘는 요소: en 859, ko 804, ja 797까지 | 넘는 요소 0개 |
| `s-set-{en,ko,ja}-1000` | 넘는 요소 없음 | 0개. 글과 접근성 노드의 좌표가 고치기 전과 전부 같음(CPU 표시 제외) |
| `s-sec-en-720`, `s-sec-ko-720`, `s-sec-en-800`(after만) | - | AI·플러그인·동기화·LSP 카드의 단추가 모두 카드 안 |

설정 캡처는 창 높이 7,900이라 800 폭에서는 AI 아래가 화면 밖입니다. 그 아래는 `s-sec-*`와 앱 검사(높이 40,000)로 봤습니다.

리뷰 반영 뒤에 `s-md-code`(표본 `play/screens/align-code.md`)를 더했습니다. 고치기 전에는 가운데·오른쪽 정렬 안의 긴 명령이 코드 상자 왼쪽에서 잘리고 스크롤 0에서 앞부분이 없었습니다. 고친 뒤에는 `curl`부터 보이고 끝까지 스크롤하면 `--yes`가 보입니다. 코드가 든 영어·한국어 문단과 `<br>`로 나눈 줄도 줄마다 정렬됩니다. `s-md`는 다시 찍어 첫 화면이 그대로인 것을 봤습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| `csv는_원본_sheetjs_27입력의_…`의 `no-bom` 한 건 | SheetJS의 Latin-1 글자 | "한글", "日本語" | preview-4 메인 결정. fixture 파일(원본 결과)은 그대로 두고 검사에서만 바꿈 |
| `csv_host의_…` | 2행 4칸 | 3행 6칸 | 표본에 한글 행을 더함 |
| 앱 `실제_markdown_표_셀은_…`의 표 제목 코드 셋 | "first caption", "second code", "styled", " plain"이 따로 그려짐 | 글 하나로 그려지고, 코드 요소마다 4px 여백이 있음(여백 값을 단언) | 가운데 정렬이고 여러 줄이라 줄마다 정렬하는 새 경로를 지남. 보이는 글은 같음 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI의 검색 1개, 단축키 2개(`저장된_…`, `native가_더한_chord도_…`), 설정 2개.
- 고치기 전 실행에서 이미 통과한 검사: `해제하거나_chord로_둔_…`, `사용자_단축키에_밀려난_…`. 지켜야 할 동작을 고정한 것입니다.
- **고치기 전에 실행하지 않은 검사**: 앱 검사 4개와 CSV 검사는 먼저 썼지만 앱 crate의 첫 실행이 UI를 고친 뒤였습니다. `편집기에서_사용자가_정한_chord의_…`, `정렬된_요소_안의_…`, `html_align은_…`은 구현과 함께 썼습니다. 이 항목들의 고치기 전 근거는 5절의 `before-` 캡처입니다(편집기 chord 검사는 캡처도 없음).

## 8. 검증

모두 `--locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-38`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 40개 묶음 1,543개 통과, 실패 0 |
| `taide-native-editor` `cargo test` | 92개 묶음 498개 통과 |
| 앱 lib `search settings keymap keybinding markdown spreadsheet preview shortcut view_toggle markup documentation string_audit` `--test-threads=2`(휴지통 3개 제외) | 첫 실행 368개 통과. UI를 조금 더 고친 뒤 두 번째 실행 367개 통과, 1개 실패(아래) |
| 앱 통합 `preview-spreadsheet`·`-csv`·`-host`·`-html`·`-xlml` | 17개 통과 |
| UI·앱 `cargo check --all-targets`(앱은 기본과 `--features inspection`) | 종료 0 |
| UI·앱·editor `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| UI·앱·editor `cargo fmt -- --check` | 종료 0 |

- **두 번째 실행의 실패 1개**: `실제_app_cmd_k_shift_enter는_…`가 앱을 띄우다 `+[NSFont monospacedSystemFontOfSize:weight:]`의 NULL 반환으로 멈췄습니다. 단독으로 다시 돌리면 통과합니다. 호출 자리(`APP/ui-fonts.rs` 332행)는 기준 커밋과 같습니다. 원인은 찾지 않았습니다.
- 실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트).

## 9. 사용자 실기

- [ ] v0.3.0에서 쓰던 단축키 설정으로 켜서, 직접 정해 둔 키가 그대로 동작하는지

## 10. 테스트 부채

- 창 720에서 AI 카드의 oMLX 줄은 이름 "Base ..."와 입력 "ht..."만 남아 읽거나 입력하기 어렵습니다(`shots/after-s-sec-en-720-0.png`). 메인 결정의 확인 폭(800, 1000) 밖이라 고치지 않았습니다.

- 설정 칸이 424px(창 720)보다 좁은 경우는 검사하지 않았습니다. 창을 나눠 더 좁아지면 목차 192px가 줄지 않아 카드에 남는 폭이 거의 없습니다. 원본의 목차도 `w-48 shrink-0`입니다. 지적되면 목차를 접는 방식을 정해야 합니다.
- 사용자 단축키와 새 기본 키가 겹칠 때 명령 팔레트의 배지는 밀려난 명령에도 그 키를 보입니다. 원본도 겹친 키를 그대로 보입니다.
- `<table align>`·`<img align>`·`<section align>`은 읽지 않습니다. 메인 결정의 범위 밖입니다.

## 11. 리뷰 반영(2026-12-24)

- **차단 1건(preview-1): 맞는 지적이라 고쳤습니다.** `Block::Aligned`의 정렬이 안쪽 코드 블록까지 내려가, 칸보다 넓은 줄이 가운데(오른쪽) 기준으로 놓였습니다. UI 검사에서 첫 글자가 12가 아니라 -643(가운데), -1297(오른쪽)에 있었고, 끝까지 스크롤하면 글이 화면에 없었습니다. 실제 App 검사에서는 명령이 문단보다 545px 왼쪽에서 시작했습니다.
    - 고친 방법: 코드 블록은 항상 왼쪽부터 놓고, 줄마다 칸에 들어갈 때만 상속한 쪽으로 옮깁니다(`UI/editor-markup-preview.rs` `code_lines`). CSS의 `text-align`처럼 긴 줄이 있어도 짧은 줄은 칸의 가운데에 있습니다. 리뷰가 제안한 "긴 줄이 있으면 모두 왼쪽"과 다릅니다.
    - 함께 고친 것: 정렬된 코드의 들여쓰기가 사라지던 것(egui는 정렬할 때 줄 앞 공백을 뺍니다).
- **과대 판정(인라인 코드가 든 여러 줄 문단): 고쳤습니다.** 한 줄에 다 들어가지 않거나 `<br>`이 있으면 문단을 글 하나로 놓고 줄마다 정렬하며, 코드 배경은 놓인 글자를 따라 그립니다(`editor-markup-aligned.rs`, `editor-markup-code.rs`). 한 줄이면 지금까지의 경로 그대로입니다. 표의 가운데·오른쪽 정렬 칸도 같은 경로라 함께 바뀝니다.
- **검사가 놓쳤던 이유**: 정렬 검사와 표본에 코드 블록과 인라인 코드가 없었습니다.
- **실패에서 통과까지**: 새 검사 3개(UI 2, 실제 App 1)를 먼저 쓰고 실행해 실패를 본 뒤 고쳤습니다. 앱 검사는 첫 단언(명령의 시작 자리)에서 멈춰, 문단 정렬의 고치기 전 실패는 UI 검사와 `before-s-md-code` 캡처가 근거입니다.
- **주석**: 이 lane이 비공개 항목에 새로 단 doc 주석을 지웠습니다(`settings-rows.rs`, `shell.rs` `Press`, `keymap.rs` 2개, `editor-markdown-html.rs` `alignment`, `editor-markup-preview.rs` `text_align`, `ui-dialog.rs` `small_footer`).

검증(두 묶음 공통, 같은 `--target-dir`):

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 40개 묶음 1,545개 통과, 실패 0 |
| 앱 lib `markdown preview markup documentation dialog tooltip pointer terminal settings string_audit focus explorer shell snippet theme` `--test-threads=2`(휴지통 3개 제외) | 522개 통과, 1개 실패(6절에 더한 기대값) |
| 위 실패를 고친 뒤 앱 lib `markdown preview markup documentation`과 새 검사 4개의 이름 | 176개 통과 |
| UI·앱 `cargo clippy --all-targets -- -D warnings`(UI는 `native-host,inspection`, 앱은 기본과 `--features inspection`) | 종료 0 |
| UI·앱·editor `cargo fmt -- --check` | 종료 0 |

공용 파일의 선언 자리(`lib.rs`, `domains/shell.rs`, `domains/settings.rs`)는 그대로 두었습니다.
