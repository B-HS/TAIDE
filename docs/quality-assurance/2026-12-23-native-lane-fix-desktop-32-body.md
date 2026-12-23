# fix-desktop-32 body: 편집기 본문의 선택·현재 줄·한글 조합·머리 줄

> 작성일: 2026-12-23 · lane `fix-desktop-32` 1/2 · 기준 커밋 `edb2c057`
> 원본: `old-taide`(v0.3.0)와 `node_modules/monaco-editor`(0.56, 약어 `MON` = `esm/vs/editor`). 약어 `ED` = `native/taide-native-editor/src`, `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-32-body.md`. 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-32/{shots,compare,scenarios}`(저장소 밖).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| editorBody-1 | fixed | `UI/editor-paint.rs` `selection_extents`·`selection_bands` | UI `여러_줄_선택은_원본처럼_줄_글의_끝에서_반각_한_칸만_더_칠하고_빈_줄은_반각_한_칸만_칠한다` |
| editorBody-2 | fixed | `UI/editor-paint.rs` `current_line`, `UI/editor_surface.rs` `highlighted_lines` | UI `현재_줄_강조는_줄_번호_칸을_빼고_모든_커서_줄에_칠하며_선택이_하나라도_있으면_칠하지_않는다` |
| editorMarks-4 | fixed | 위와 같음(`current_line_right`) | UI `현재_줄_강조는_원본처럼_미니맵_왼쪽에서_끝나고_미니맵이_꺼지면_오른쪽_끝까지_칠한다` |
| editorBody-8 | fixed(측정은 12절) | `UI/editor-paint.rs` `Corner`·`fillet` | UI `선택의_바깥_모서리는_3px로_둥글고_…`, `선택이_둘_이상이면_…_1px_줄인다`, `보이는_줄보다_위에서_이어지는_선택은_…` |
| editorBody-3 | fixed(사용자 실기 남음) | `ED/display-injections.rs`·`display-map.rs`·`editing.rs`, `UI/editor-composition.rs`(새 파일)·`editor_surface.rs`·`editor-geometry.rs`·`editor-row-text.rs`·`editor-caret.rs`·`editor-gutter.rs`·`editor-display.rs` | 3절 |
| editorBody-4 | fixed | `APP/domains/editor.rs` `show_mounted_document` | 앱 `실제_app의_본문_첫_줄은_원본처럼_breadcrumb과_마크다운_도구_줄_바로_아래에서_틈_없이_시작한다` |
| editorBody-5 | fixed | `APP/breadcrumb-menu.rs` | 앱 `마지막_구간은_원본_font_medium이고_나머지_구간은_보통_굵기다` |
| editorBody-9 | fixed | `APP/breadcrumb-menu.rs`, `UI/symbol-outline.rs` `Appearance::breadcrumb_hover` | 앱 `구간_hover는_원본_rounded_sm_4px과_사이드바_항목_hover_색이고_글자는_app_foreground로_바뀐다` |
| editorBody-7 | fixed(측정은 12절) | `UI/editor_surface.rs` `FoldControl::paint`, `UI/editor-sticky-scroll.rs`, `APP/domains/editor.rs` | UI `접기_단추는_원본_codicon_chevron을_상자_크기의_글꼴로_상자_가운데에_그린다`, `접기_아이콘은_고정_줄_gutter에서_…`, 앱 `실제_app의_접힌_줄_단추는_…` |
| editorBody-6 | refuted(메인 결정으로 고치지 않음) | 없음 | 4절 |
| seen-1 본문 글자의 세로 자리 | fixed | `UI/editor-geometry.rs` `half_leading` | UI `본문_글자의_baseline은_원본_css처럼_줄_상자_가운데에서_화면_화소로_반올림한_자리다` |
| seen-2 breadcrumb hover 글자색 | fixed | `APP/breadcrumb-menu.rs` | editorBody-9 검사와 같음 |
| seen-3 입력기 후보 창의 자리 | fixed(사용자 실기 남음) | `UI/editor_surface.rs` `IMEOutput` | 앱 `실제_app의_한글_조합은_…`(`ime.rect == ime.cursor_rect`), UI 고정 화면 3개 |
| seen-4 캐럿이 화면 밖일 때 꺼지던 입력기 | fixed | 위와 같음 | UI `조합_중에_스크롤하면_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::show_mounted_document` → `NativeEditor::show_request_bounded`. 앱 검사 3개(`APP/application-editor-chrome-tests.rs`)와 4절의 캡처가 이 경로를 지납니다.

## 2. 원본 근거와 정한 규칙

- **선택의 폭**: `MON/browser/viewParts/viewLines/viewLines.js` 347-361. 다음 문서 줄로 이어지는 행만 `typicalHalfwidthCharacterWidth`('n'의 폭)를 더합니다. 감긴 줄의 이어지는 행은 글 끝에서 멈춥니다.
- **모서리**: `viewParts/selections/selections.js` 98-196(바깥·안쪽·평평), `selections.css` 22-25(3px). 폭이 0인 마지막 줄도 이웃 줄로 셉니다. 안쪽 모서리는 원본이 선택색 위에 배경색 조각을 덮어 만들지만, native는 선택색만 그 모양으로 칠합니다(반투명 색에서도 결과가 같고 아래 그림을 가리지 않음).
- **현재 줄**: `viewParts/currentLineHighlight/currentLineHighlight.js` 30-52·150-156. 오른쪽 끝은 메인 결정대로 minimap 왼쪽입니다.
- **codicon**: `contrib/folding/browser/foldingDecorations.js` 26-29(chevron-down U+EAB4, chevron-right U+EAB6), `folding.css`의 140%. 고정 줄은 `stickyScrollWidget.js` 452-468에 크기 지정이 없어 codicon 기본 16px입니다.
- **breadcrumb**: `breadcrumb-segment.tsx` 24-27. `hover:text-app-foreground`는 native에 값이 있었지만 갤리에 색이 이미 들어 있어 적용되지 않던 것을 함께 고쳤습니다(seen-2).
- **간격**: `editor-pane.tsx` 513의 `flex-col`에 gap 없음. breadcrumb, 안내 띠, 도구 줄까지만 0으로 두고 본문 안의 위젯은 앞과 같은 간격을 씁니다.
- **글자의 세로 자리(seen-1)**: 간격을 고친 뒤 캡처의 글자가 원본보다 1px 위였습니다. `(줄 높이 - 글꼴 높이) / 2`만 반올림하던 것을 fix-desktop-26의 규칙(줄 상자 가운데 + ascent를 화면 화소로 반올림)으로 바꿨습니다.

## 3. 한글 조합

원본은 조합 중인 글자를 문서에 바로 넣습니다. native는 문서를 확정 때만 바꾸고, 보이는 줄에만 조합 글자를 끼워 넣습니다.

- `DisplayMap::set_compositions`가 조합 글자를 줄 안에 넣고 덮어쓰는 선택을 감춥니다. 여러 줄을 덮으면 앞 줄의 앞부분과 뒤 줄의 뒷부분을 한 줄로 잇고, 뒤따르는 줄 번호도 확정한 뒤와 같게 보입니다.
- 그리는 동안의 선택은 조합 글자 뒤의 빈 캐럿입니다. 그래서 현재 줄 강조, 캐럿, 괄호 강조, 고정 줄이 확정한 뒤와 같습니다. 저장된 선택은 그대로입니다. minimap은 문서 글자를 따로 그리므로 처음에는 그렇지 않았고, 12절에서 고친 뒤에 같아졌습니다.
- 캐럿은 조합 글자 뒤에 보이고 글자마다 깜빡임을 다시 시작합니다.
- 글자색은 바로 앞 글자의 토큰 색입니다. 앞 글자가 문자열·주석이 아닌 기호이면 기본색입니다.
- 입력기에 알리는 자리는 조합 글자의 왼쪽입니다. egui-winit 0.36.2(`lib.rs` 1176)는 `IMEOutput::rect`만 macOS에 넘기는데 앞서는 편집기 전체 상자를 넣고 있어, 한자 후보 창이 편집기 아래쪽에 뜰 값이었습니다(seen-3).
- 앞서는 캐럿이 화면 밖으로 스크롤되면 입력기를 껐습니다. 그러면 macOS 쪽 조합 글자는 지워지고 편집기의 조합 상태만 남습니다. 이제 편집기에 초점이 있는 동안 켜 둡니다(seen-4).
- 조합 중에 마우스를 누르면 조합 글자를 확정합니다. 앞서는 글자가 사라졌습니다. 원본은 글자가 이미 문서에 있어 남습니다.

| 상황 | 검사 |
| --- | --- |
| 줄 가운데, 상자·밑줄 없음, 캐럿, 문서·revision 불변 | UI `조합_중인_글자는_줄_안에_끼어들어_…` |
| 조합 중과 확정 뒤의 모든 글자·캐럿·현재 줄 자리가 같음(빈 문서, 탭, 한 줄·여러 줄 선택, 뒤에서 앞으로 한 선택, 같은 줄·다른 줄의 여러 커서, 감긴 줄의 경계, 접기 없는 블록 머리: 12가지) | UI `조합_중과_확정_뒤의_모든_글자와_캐럿은_같은_자리에_그려진다` |
| 접힌 줄 옆 | UI `접힌_줄_끝의_조합은_…`, editor `접힌_줄을_머리로_둔_줄의_조합은_…` |
| 조합 중 스크롤, 가로 스크롤 | UI `조합_중에_스크롤하면_…`, `긴_줄_끝의_조합은_…` |
| 글자 없이 끝냄 | UI `선택을_덮어쓰던_조합을_…` |
| 마우스 누름 | UI `조합_중에_마우스를_누르면_…` |
| 다른 보기, dirty, 실행 취소 한 번 | UI `조합_중인_글자는_같은_문서의_다른_보기와_…` |
| 토큰 색, 괄호 색, 공백 표식, minimap | UI `조합_글자는_앞_글자의_…`, `여러_줄_선택을_덮어쓴_…`, `조합_중에도_남은_괄호는_…`, `조합이_덮은_글자의_…`, `조합_중의_미니맵은_…` 2개(12절) |
| 실제 앱의 글꼴로 줄이 움직이지 않음, 후보 창 자리 | 앱 `실제_app의_한글_조합은_줄_안에서_…` |
| 표시 줄 계산 | editor `tests/display-composition.rs` 6개 |

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 rows입니다. y는 화면 좌표입니다.

| 캡처, 상자 | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| `02` 290,60,700,160 | [75,85] [101,115] [123,132] [142,155] | [75,85] [100,120] [125,134] [143,157] | [75,85] [101,115] [123,132] [141,155] |
| `03` 290,60,700,160 | [97,117] [123,132] [142,155] | [103,117] [123,137] [143,157] | [101,115] [120,134] [141,155] |
| `50` 290,60,900,200 | [133,146] [155,164] [173,186] [195,200] | [135,155] [160,169] [177,191] | [129,149] [155,164] [172,186] [195,200] |
| `65` 290,60,700,200 | [101,115] [123,132] [142,155] [161,174] [181,195] | [103,117] [125,134] [143,157] [163,176] [184,197] | [101,115] [123,132] [141,155] [161,174] [182,195] |

- 첫 줄 글 상자의 y: `02` 원본 99.3, 102 → 100. `50` 원본 131.3, 137 → 132. 상자의 위가 아니라 baseline을 원본에 맞춘 값이라 0.7 차이가 있고, 글자의 행은 위 표처럼 같습니다.
- breadcrumb `index.ts`(350,72,420,88)의 columns: 원본 [353,355] [356,362] [363,383] [384,386] [387,391] [392,397]. 고치기 전 끝이 396, 고친 뒤 [353,355] [356,362] [363,369] [370,376] [377,383] [384,386] [387,391] [392,397]로 같습니다.
- 현재 줄 띠: `02` 오른쪽(1100,60,1400,200)과 `50` 오른쪽을 눈으로 보아 minimap 왼쪽 x 1266에서 끝나고 스크롤 막대 자리에 조각이 없습니다. `03`과 `50`의 남은 행 차이는 캐럿이 보이는지의 차이입니다.
- 배율 2로 전체 선택, 끌어서 만든 선택, 접기 단추, 접힌 줄, breadcrumb hover를 찍어 모서리와 단추 모양을 보았습니다(`compare/sel.png`, `fold.png`, `crumb.png`). 선택과 접기 단추는 원본 캡처에 없는 상태라 원본 코드에서 계산한 값과 비교했습니다(12절). 드라이버에 입력기 이벤트가 없어 조합 중 화면은 찍지 못했습니다.

## 5. 원본과 다르게 둔 점

- **JSON 색(editorBody-6)**: 원본은 Monaco 내장 JSON 토크나이저가 앱이 등록한 shiki 토크나이저를 등록 순서 때문에 덮습니다. native는 의도한 TextMate 색을 씁니다. 메인 결정으로 고치지 않았습니다.
- **현재 줄 띠의 오른쪽 끝**: 원본은 긴 줄이 있으면 띠가 minimap 아래를 지나 스크롤 막대 자리까지 이어집니다(`70-light-editor`). native는 메인 결정대로 늘 minimap 왼쪽에서 끝납니다.
- **화면 가장자리의 선택 모서리**: 원본은 첫 프레임에 보이는 첫 줄·마지막 줄을 둥글립니다. native는 선택이 화면 밖으로 이어지면 둥글리지 않습니다.
- **선택을 덮어쓰던 조합을 글자 없이 끝냄**: 원본은 선택한 글자가 이미 지워져 있습니다. native는 문서를 확정 때만 바꾸므로 선택한 글자와 선택이 되돌아옵니다.
- **조합 글자의 색**: 확정 뒤 다시 계산한 색과 첫 글자가 다를 수 있습니다(예: 빈 따옴표 안의 첫 글자는 따옴표 색).
- **초점을 다른 프로그램 경로로 잃음**: 접근성 초점 이동처럼 마우스를 누르지 않고 초점을 잃으면 조합 글자를 버립니다. 기존 검사 `local_editor는_ax_focus_왕복에서_확정하지_않은_조합을_취소한다`가 정한 동작이라 두었습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| `editor_surface.rs` `PLAIN_FRAME` | 띠 x 0부터, `ime` 0,0..800,200 | 띠 x 35부터, `ime`는 캐럿 | `currentLineHighlight.js` 30-52, seen-3 |
| `SELECTION_FRAME` | 선택이 x 800까지, 현재 줄 띠 있음 | 줄 끝 + 반각 한 칸, 안쪽 모서리, 띠 없음 | `viewLines.js` 358, `currentLineHighlight.js` 152 |
| `SCROLLED_COMPOSITION_TRACE` | 배경 상자·밑줄, 캐럿 자리 고정 | 줄 안의 글자, 가로 스크롤 78.88 → 95.72 | 원본은 조합 글자가 문서에 있어 캐럿을 드러냄 |
| `접힌_상태의_토큰과_…`, `토큰은_본문_글자의_…` | 위와 같은 옛 띠·선택 | 위와 같음 | 위와 같음 |
| `wrap_상태의_reveal과_ime는_…`, `다중_커서의_preedit는_…` | 따로 그린 글자 "한" | 줄 글에 끼어든 "한"과 캐럿 | editorBody-3 |
| `editor-display.rs` 깜빡임 검사(이름도 바꿈) | 조합 중 캐럿 숨김 | 조합 중 캐럿 보임, 글자마다 다시 시작 | WKWebView는 조합 이벤트를 주지 않아 숨김 상태로 가지 않음 |
| `FoldControl`을 쓰는 검사 2곳 | `chevron_rotation` | `is_collapsed` | codicon은 돌리지 않고 다른 글리프를 씀 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 선택 3개(폭, 모서리, 1px)와 현재 줄 2개, 조합 UI 검사 10개 가운데 9개, 앱의 간격(breadcrumb 아래 97, 본문 위 100)과 breadcrumb 2개, baseline(배율 1, 10px에서 12 대 11).
- 실제 앱의 접힌 줄 단추 검사는 고치기 전에도 실패했지만 그때는 검사의 접힘 범위도 틀려 있어 실패 증거로 치지 않습니다. 범위를 바로잡은 뒤 통과했습니다. 고치기 전 코드는 이 자리에 글자가 아니라 Lucide 그림을 그렸습니다.
- 고치기 전에도 통과한 회귀 방지 검사: 화면 밖으로 이어지는 선택, 다른 보기로 새지 않음.
- 실패 기록이 없는 검사: editor crate의 조합 6개와 `FoldControl::paint`, 공백 표식, minimap, 실제 앱 조합 검사는 새 함수와 함께 썼습니다. 공백 표식 검사는 첫 구현의 결함(감춘 공백의 점이 조합 글자 앞에 찍힘)을, 조합·확정 비교 검사는 탭이 있는 줄에서 캐럿이 0.2px 어긋나는 것을 잡아 고쳤습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-32`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection --no-fail-fast`(필터 없음) | 1,351개 통과, 실패 0 |
| editor `cargo test --no-fail-fast` | 498개 통과, 실패 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 lib `editor breadcrumb ime composition selection caret markdown 조합 캐럿 선택 fold sticky peek banner conflict string_audit` `--test-threads=2`(휴지통 3개 제외) | 676개 통과, 실패 0 |
| 앱 `--test paste-shortcuts --test terminal-host` `editor paste ime ax_focus` | 16개 통과 |
| UI·editor·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| UI·editor·앱 `cargo fmt -- --check` | 종료 0 |

큰 문서의 프레임 시간(debug, 5만 줄, 60프레임 평균, 다른 lane이 함께 빌드 중): UI `큰_문서에서_조합과_전체_선택을_그리고_프레임에_걸린_시간을_기록한다`.

| 줄바꿈 | 가만히 | 글자마다 조합이 바뀜 | 조합을 유지 | 전체 선택 | 전체 선택을 덮는 조합 |
| --- | --- | --- | --- | --- | --- |
| 끔 | 1.80ms | 2.77ms | 1.95ms | 0.28ms | 0.18ms |
| 켬 | 2.25ms | 3.32ms | 2.35ms | 0.73ms | 0.65ms |

기존 성능 검사 `큰_문서의_wrap_전체_계산과_편집_뒤_갱신에_걸린_시간을_기록한다`(50,001줄): 전체 계산 69.5ms, 편집 뒤 갱신 0.78ms, 다시 계산 67.8ms. **고치기 전 코드의 시간은 재지 않았습니다**(제품 코드를 되돌리지 않는 규칙이고 기준 커밋을 따로 빌드하지 않음). 조합이 없을 때에도 프레임마다 하는 일이 늘었습니다: 선택 띠 계산, baseline을 재는 글자 하나의 배치(`half_leading`), 보이는 행마다 구간 목록 하나(`shown_bytes`)와 조합이 있는지 보는 이분 탐색. 이 비용만 따로 재지 않았습니다. 12절의 표는 조합 중의 비용입니다.

실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), GUI, 실제 입력기.

## 9. 다른 묶음에 넘기는 것

- 터미널(`APP/terminal_surface.rs` 5175)도 `IMEOutput::rect`에 터미널 전체를 넣어 후보 창 자리가 같은 문제를 가집니다. egui `TextEdit`(벤더 fork)도 같습니다.
- 마크다운 도구 줄의 아래 선과 단추 모양은 `fix-desktop-31`(terminalPreview-5)입니다.

## 10. 사용자 실기

- [ ] 한글로 줄 가운데에 연달아 입력: 뒤 글자가 밀리고 줄이 위아래로 흔들리지 않으며 캐럿이 글자 뒤에 보이는지
- [ ] 여러 줄을 선택하고 한글 입력, 여러 커서에서 한글 입력, 줄바꿈을 켠 긴 줄 끝에서 한글 입력
- [ ] 한글을 조합하던 중 다른 줄·탐색기·다른 탭을 눌렀을 때 마지막 글자가 남고, 이어서 치는 글자에 앞 글자가 다시 섞이지 않는지
- [ ] 한자 변환(⌥↩) 후보 창이 조합 글자 바로 아래에 뜨는지
- [ ] 스크롤로 캐럿이 보이지 않을 때 한글을 치면 첫 글자부터 조합되는지
- [ ] ⌘Tab으로 다른 앱에 갔다 왔을 때 조합하던 글자

## 11. 테스트 부채

- 실제 macOS 입력기의 이벤트 순서: winit 0.30.13은 확정 때 빈 `Preedit` 다음에 `Commit`을 보냅니다(`view.rs` 411-413). 검사는 이 순서를 흉내 냅니다. 마우스로 확정한 뒤 입력기가 앞 글자를 기억하는지는 기기에서만 알 수 있습니다. 10절 셋째 항목이 실패하면 확인합니다.
- 덮어쓰는 선택 안에 코드 렌즈나 AI 편집 칸이 있는 조합: 칸의 자리를 검사하지 않았습니다. 위험은 조합하는 동안 칸이 문서 끝에 보이는 것이고, 지적되면 검사를 더합니다.
- block 캐럿 모양에서 선택을 덮어쓰는 조합의 캐럿 폭은 검사하지 않았습니다.

## 12. 리뷰 반영(2026-12-23)

차단 항목은 없었습니다. 과대 판정 3건과 비차단 항목을 처리했습니다.

### 과대 판정

- **minimap이 확정한 뒤와 같다는 말**: 사실이 아니었습니다. minimap은 문서 글자를 그려 조합 글자가 없고 덮인 글자가 남았으며, 여러 줄 조합에서는 이어진 줄을 접힌 줄로 보고 배경을 칠했습니다. 원본은 조합 글자가 문서에 있으므로 제품을 고쳤습니다(`UI/editor-minimap.rs` `shown_characters`, `ImageKey::compositions`, 접힌 줄 배경의 머리 줄 판정).
    - 조합 글자의 minimap 색은 바로 앞 글자의 색입니다. 본문은 기호 뒤에서 기본색을 쓰므로 그때만 둘이 다릅니다.
- **조합이 없을 때의 비용**: 8절의 문장을 실제로 늘어난 일로 바꿨습니다.
- **editorBody-7·8의 측정값**: 원본 캡처에는 선택과 접기 단추가 보이는 상태가 없습니다. 그래서 판정은 fixed로 두고, 원본 코드에서 계산한 값과 native 캡처에서 잰 값을 적습니다. 원본 화면과 직접 비교한 것은 아닙니다.

| 자리(캡처) | 원본 코드에서 계산한 값 | native 캡처에서 잰 값 |
| --- | --- | --- |
| 전체 선택 첫 줄의 오른쪽 끝(`fix-sel-all`, 배율 1) | 346 + 297.4 + 'n' 폭 7.8 = 651.2 (`viewLines.js` 347-361) | 651 |
| 같은 자리(배율 2, 기기 화소) | 1302.4 | 1302 |
| 빈 줄의 선택 | 346부터 반각 한 칸, 353.8까지 | 346~354 |
| 선택 모서리(배율 2) | 3px = 기기 화소 6 (`selections.css` 22-25) | 둥근 구간 기기 화소 7. egui가 모서리 반지름에 0.4px를 더해 그려 끝 화소가 아주 옅게 남음 |
| 접기 단추의 글리프 크기(`fix-fold-hover`) | 13 x 140% = 18.2 (`folding.css`) | 18.2 |
| 접기 단추의 가운데(3행) | x 320 + 2 + 26 / 2 = 335, y 147 | 335.0, 147.0 |

### 비차단

| 지적 | 처리 | 검사 |
| --- | --- | --- |
| 조합 글자의 개행이 편집기를 막음 | 결함이 맞습니다. 입력 단계에서 개행을 버립니다. 개행만 온 조합은 egui `TextEdit`처럼 무시합니다. macOS에서 실제로 오는지는 모릅니다. | UI `조합_글자에_섞인_개행은_버리고_…` |
| `commit_preedit`의 `?`가 입력을 버림 | 결함이 맞습니다. 오류는 `output.errors`에 모으고 조합은 끝내며 누름을 그대로 처리합니다. | UI `누르는_순간의_확정이_실패하면_…` |
| 커서가 수천 개일 때의 비용 | `Injections`의 줄·행 찾기, `composed_chars`, 행의 캐럿 찾기를 이분 탐색으로, 조합 글자의 색 칠하기를 한 번 훑기로 바꿨습니다. | UI `커서가_수천_개인_조합은_…`, 기존 editor 498개 |
| 비공개 항목의 doc 주석 5곳 | 지웠습니다. | clippy |
| 약한 검사 2개 | minimap 검사는 조합 중의 그림이 확정한 뒤의 그림과 화소까지 같은지 봅니다(한 줄, 여러 줄, 탭과 두 커서, 줄바꿈, 접힌 줄 옆). 큰 문서 검사는 단계마다 보이는 줄을 확인합니다. | `조합_중의_미니맵은_…` 2개, `큰_문서에서_조합과_전체_선택을_그리고_…` |
| 앱 검사의 새 대기 반복 | 기존 `inlay_hints_tests::wait`로 바꿨습니다. | 앱 `application-editor-chrome-tests.rs` |

커서 4,000개의 프레임 시간(debug, 20프레임 평균, 다른 lane이 함께 빌드 중이라 오차가 큼):

| 문서 | 상태 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 커서마다 다른 줄 | 가만히 | 63.0ms | 68.3ms |
| | 글자마다 조합이 바뀜 | 445.7ms | 245.5ms |
| | 조합을 유지 | 298.2ms | 94.7ms |
| 모두 한 줄 | 가만히 | 46.5ms | 47.7ms |
| | 글자마다 조합이 바뀜 | 1,278.8ms | 142.7ms |
| | 조합을 유지 | 1,239.5ms | 86.0ms |

커서가 하나인 5만 줄 문서는 앞뒤가 같은 범위입니다(줄바꿈 끔: 가만히 1.82 → 2.05ms, 조합이 바뀜 2.88 → 3.09ms).

### 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 개행(`InvalidBoundary`), 확정 실패(`Capacity`로 `show`가 끝남), minimap 2개.
- 실패 기록이 없는 검사: 커서 수천 개와 큰 문서 검사는 그림이 맞는지와 시간을 기록하는 검사라 고치기 전에도 통과했습니다. 시간은 단언하지 않습니다.

### 검증

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --no-fail-fast`(필터 없음) | 1,376개 통과, 실패 0 |
| editor `cargo test --no-fail-fast` | 498개 통과, 실패 0 |
| 앱 lib, marks 문서 8절과 같은 필터 `--test-threads=2`(휴지통 3개 제외) | 736개 통과, 실패 0 |
| 앱 lib `snippet ai_edit emmet completion 조합 minimap string_audit editor_chrome 실제_app의 peek`(외곽선을 고친 뒤) | 250개 통과, 실패 0 |
| 앱 lib `--features inspection` `ai_edit snippet minimap inlay code_lens emmet`(외곽선을 고치기 전) | 74개 통과, 실패 0 |
| UI·editor·앱 `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |

### 병합할 때

다른 lane과 겹칠 수 있는 공용 변경입니다. 병합 뒤 세 crate를 다시 컴파일해야 합니다: `UI/ui-button.rs`(`Spec::padding`, `Size::Plain`), `ED/decoration.rs` `InlineStyle::outline`, `EditorDisplayColors::shadow`(추가), `EditorMinimapColors::shadow`(삭제), `ED/display-injections.rs`, `APP/editor-locations.rs`, `APP/domains/editor.rs`의 찾기 층 근처.
