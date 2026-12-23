# fix-desktop-33 widgets: 문제 hover, 제안·코드 동작·서명·이름 바꾸기·peek의 모양, 줄 이동

> 작성일: 2026-12-23 · lane `fix-desktop-33` 3/4 · 기준 커밋 `edb2c057`(앞 묶음 core·find의 미커밋 변경 위에서 작업)
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`. Monaco는 `node_modules/monaco-editor/esm/vs` 아래의 파일입니다.
> 캡처와 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-33/{shots,compare,scenarios}`(저장소 밖). `w1`~`w11`이 이 묶음이 찍은 것이고, 고치기 전은 앞 묶음의 `a2`·`a4`·`a5`입니다. 원본 캡처는 없어서 원본 값은 CSS와 코드에서 계산했습니다.

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| editorWidgets-3 | fixed | `UI/editor-documentation.rs` `editor-documentation-rows.rs`(새 파일) `editor-diagnostics.rs` `editor-problems.rs` `editor_surface.rs` `keybinding-catalog.rs`, `APP/editor-code-actions.rs` `editor-code-actions-controller.rs` `editor-documentation.rs` `editor-problems.rs` `lsp-editor-code-actions.rs` `lsp.rs` | UI `문제_위의_호버는_…` `문제_호버의_두_단추는_…` `문제_호버는_원본처럼_200ms_…` `형식_정보가_없는_문서에서도_…`, 실제 App `실제_app의_문제_호버에서_빠른_수정을_…` `…_문제_보기를_…`. 분할 칸과 다시 hover할 때의 결함은 13절에서 고침 |
| editorMarks-8 | fixed(여러 줄 힌트는 결함 아님) | `UI/editor-diagnostics.rs` | UI `진단_힌트는_점으로_표시하고_…` |
| editorWidgets-4 | deferred | 없음 | 5절 |
| editorWidgets-8 | fixed | `UI/editor-completion.rs` | UI `제안_목록의_상자는_…` |
| editorWidgets-9 | fixed | `UI/editor-completion.rs` `presentation.rs` | UI `포인터를_올린_제안_행은_…` |
| editorWidgets-10 | fixed | `UI/editor-completion.rs` | UI `제안_행은_…` `긴_제안_설명은_…` |
| editorWidgets-24 | fixed | `UI/editor-completion.rs` | UI `제안_설명_칸의_종류_줄은_…` |
| editorWidgets-11 | fixed | `UI/editor-code-actions.rs` | UI `코드_동작_메뉴의_상자와_…` `아이콘이_없는_묶음의_행은_…` `코드_동작_메뉴의_행은_…` |
| editorWidgets-12 | fixed | `UI/editor-documentation.rs` | UI `호버의_상자는_…` |
| editorWidgets-13 | fixed | `UI/editor-documentation-rows.rs`, `ED/documentation.rs` `plain_text` | UI `호버의_구역에_포인터를_올리면_…`, editor crate `복사한_설명의_글은_…` |
| editorWidgets-14 | fixed | `UI/editor-documentation-rows.rs` | UI `서명_도움말은_…` `하나뿐인_서명은_…` |
| editorWidgets-15 | fixed | `UI/editor-rename.rs` | UI `이름_입력은_원본처럼_…` |
| editorWidgets-16 | fixed | `UI/editor-locations.rs` | UI `참조_peek의_파란_선은_…` |
| editorWidgets-17 | fixed | `UI/editor-locations.rs` | UI `참조_peek의_제목은_…` `참조_peek_제목의_작은_폴더_글자는_…` |
| editorWidgets-18 | fixed | `UI/editor-locations.rs` | UI `파일_묶음_행은_…` |
| editorWidgets-19 | fixed | `UI/editor-locations.rs` | UI `참조_행은_…` |
| editorWidgets-22 | deferred(넣지 않음) | 없음 | 5절 |
| editorWidgets-23 | fixed | `UI/command-palette.rs` `editor_surface.rs`, `APP/line-preview.rs`(새 파일) `domains/commands.rs` `domains/editor.rs`, `ED/store.rs` `view.rs` | 실제 App `실제_app_go_to_line은_…` 2개, UI `줄_이동_명령으로_연_팔레트는_…` |
| m33-multiline-reference-row | fixed | `UI/editor-locations.rs` `collapse_white_space` | UI `참조_행은_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/editor.rs`의 `show_document` → `NativeEditor::show_request_bounded` → 각 위젯. 줄 이동은 `domains/commands.rs`의 `show_palette` → `preview_line`입니다. 4절의 캡처는 실제 앱의 `eframe::App`에 실제 vtsls와 rust-analyzer를 붙여 찍었습니다.

## 2. 원본 근거와 정한 규칙

모서리와 그림자가 없는 것은 앞 묶음에서 원본 캡처로 확인한 것과 같은 이유입니다. `--vscode-cornerRadius-*`와 `--vscode-shadow-lg`를 정의하는 곳이 없습니다. Tailwind `preflight`의 `border-box`도 계산에 넣었습니다. `global.css`가 Monaco를 덮는 규칙은 `.monaco-tl-twistie`의 `content-box` 하나입니다.

### 문제 hover

| 규칙 | Monaco `hover/browser` |
| --- | --- |
| 문제가 먼저, 형식 정보가 다음, 단추 줄이 마지막 | `hoverOrdinal`(문제 1, 문서 3), `contentHoverRendered.js` `_renderParts` |
| 구역 사이에 테두리 색 절반 농도의 1px 선 | `hoverContribution.js` 55 |
| 출처와 코드는 문구 뒤 같은 줄에 6px 띄워 농도 0.6 | `markerHoverParticipant.js` 137-141 |
| 단추 줄은 가장 심한 문제 하나의 것 | 같은 파일 100 |
| View Problem은 힌트에는 없음 | 같은 파일 176 |
| 수정은 그 문제의 범위로 `quickfix`만 물음. 200ms 뒤 "Checking for quick fixes...", 없으면 "No quick fixes available" | 같은 파일 50-54, 213-245 |
| Quick Fix...는 단추 바로 아래에 메뉴를 엶 | 같은 파일 258-270 |
| 읽기 전용 문서에는 문제 hover가 없음 | `editorOptions.js` 1889(`renderValidationDecorations`의 기본값) |

- 문구는 모두 Monaco의 영어입니다. 원본 앱은 Monaco의 언어 파일을 넣지 않습니다. 단축키는 단축키 편집기에서 바꾸면 따라 바뀝니다.
- 형식 정보보다 문제가 먼저 뜹니다. 300ms에 문제를 보이고, 서버의 답이 오면 같은 창에 더합니다.
- 커서의 전구와 문제 hover의 수정 요청은 서로 지우지 않습니다. 메뉴를 닫으면 커서의 전구를 다시 찾습니다.

### 그 밖의 치수

| 부분 | 값 | 근거 |
| --- | --- | --- |
| 제안 행 | 아이콘 중심 10, 이름 22, 오른쪽 여백 10, 설명 앞 간격은 작은 글자의 1.1em | `suggest.css` 105-129, 210-216, 329 |
| 색 후보의 견본 | 테두리까지 0.7em, 이름은 `4 + 줄 높이` | `suggest.css` 315-346, `preflight` |
| 제안 설명 칸 | 여백 위아래 4·좌우 5, 종류 줄 농도 0.7, 문서까지 12 + 4, 닫기 14px | `suggest.css` 163-175, 391-430 |
| 코드 동작 행 | 왼쪽 6, 아이콘 12, 간격 6, 오른쪽 12. 두 번째부터의 머리글은 2px 아래 | `actionWidget.css` 57-80, 128-136 |
| hover 구역 | 위아래 4, 좌우 8, 복사 단추 자리 20 | `hoverWidget.css` 29, `hover.css` 44-101 |
| 서명 | 글 위아래 4·좌우 5, 문서 위아래 8. 화살표 16, 개수 12 | `parameterHints.css` 58-147 |
| 이름 바꾸기 | 바깥 최소 200, 입력 칸은 왼쪽 위에 붙고 오른쪽 8을 비움 | `renameWidget.css` 17-26, `renameWidget.js` 120-136, 652-658 |
| peek 목록 | 글 30(묶음 안 38), 화살표 중심 19, 배지 오른쪽 12 | `tree.css` 40-55, `global.css` 465, `countBadge.css` |

- 참조 행의 글은 목록의 `white-space: nowrap`처럼 연속한 공백과 줄바꿈을 빈칸 하나로 줄이고, 강조 범위도 옮깁니다. 앞 묶음에서 목록이 이름 범위를 쓰게 되어 rust-analyzer의 impl 블록은 이미 이름만 강조합니다. 범위 자체가 여러 줄인 경우는 검사로 확인했습니다.
- 줄 이동은 원본에서 정말 Monaco의 입력창입니다. `monaco-actions.ts` 226이 `editor.action.gotoLine`을 그대로 실행합니다. 파일 이름을 찾는 팔레트에 `:`를 쳐서 들어온 줄 모드는 원본에서도 앱의 것이라, 안내와 미리 보기를 넣지 않았습니다.

## 3. 새로 찾아 함께 고친 것

| id | 내용 |
| --- | --- |
| seen-1 | 코드 동작 메뉴의 Show Disabled가 메뉴 행처럼 보임. 원본은 위에 선이 있는 12px 강조색 글. 비활성 행에 마우스를 올리면 칠해지던 것도 없앰 |
| seen-2 | hover 창이 포인터 자리에서 시작함. 원본은 단어(또는 문제)의 시작 |
| seen-3 | hover가 떠 있는 동안 그 단어의 옅은 배경(`editor.hoverHighlightBackground`)이 없음. 포인터가 떠나 늦게 닫힐 때 배경이 남던 것은 13절에서 고침 |
| seen-4 | hover 문서의 가로줄이 창을 최대 폭(750)까지 넓히고 위아래 간격이 큼. 원본은 내용의 폭만큼 |
| seen-5 | peek: 선택한 행의 초점 테두리, 초점이 없을 때의 선택 색, 닫기 단추의 자리와 hover 배경, 제목 줄 개수의 색, "No results"의 자리가 원본과 다름 |
| seen-6 | 제안·서명·이름 바꾸기·코드 동작 창이 서서히 나타남. 원본은 바로 나타남(hover만 100ms) |
| seen-7 | 읽기 전용 문서에서 밑줄은 없는데 문제 hover가 뜸 |
| seen-8 | 색 후보의 견본이 0.9em(원본 0.7em) |
| seen-9 | 제안 설명 칸에 초점이 가도 테두리가 바뀌지 않음 |
| seen-10 | 저장하지 않은 새 문서에서 줄 이동이 "파일을 먼저 여세요"만 보임. 원본은 됨 |

seen-2·4는 캡처를 보고, 나머지는 코드를 읽고 찾았습니다.

## 4. 캡처 측정(배율 1, 실제 서버)

자리는 글자의 `[x, y, 폭, 높이]`입니다. 원본 칸은 계산한 값입니다.

| 장면 | 고치기 전 | 고친 뒤 | 원본(계산) |
| --- | --- | --- | --- |
| `formatDate` hover의 글(단어는 x 455.6에서 시작) | x 493(포인터 자리) | [464, 95, 297, 40] | x = 455 + 1 + 8 |
| `text.` 제안의 아이콘과 이름(목록 왼쪽 385) | 상자에서 아이콘 +15, 이름 +26 | 아이콘 중심 396, 이름 408 | 386 + 10, 386 + 22 |
| 하나뿐인 서명의 글, 매개변수 문서, 설명 | y 133, 169, 194 | y 131, 163, 191 | 글과 문서 사이 4 + 8, 문서 사이 8 |
| 서명 네 개 | "1"만 보임 | "1/4" [450, 189.5, 24, 15], 화살표 [454, 174.5]와 [454, 202.5] | 화살표 사이 12 |
| ⌥F12 peek의 제목 | x 306, 한 크기 | x 317, 이름 13·폴더 11.7 | 297 + 20 |
| 같은 peek의 목록 행 | x 984, 고정폭 579 | x 1005, 화면 글꼴 449 | 975 + 30 |
| peek 닫기 | [1246, 164] | [1251, 164.5] | 중심이 오른쪽에서 7 |
| `i32` 오류 hover | 창 두 개, 단추 없음(코드로 확인) | 문제 y 498, 문서 y 547·580, 단추 줄 y 605, 창 폭 356 | 구역마다 4 + 1 + 4 |
| 코드 동작 메뉴 | 아이콘 빈칸(코드로 확인) | 전구 [419, 170.5, 12], 글 437 | 6 + 12 + 6 |
| `Shape`의 이름 바꾸기(단어는 x 393에서 시작) | 캡처 없음(값은 7절의 실패 검사) | 입력 칸 columns [393,584], rows [137,165], 글 [398, 141, 39, 20], 바깥 상자의 오른쪽 끝 593 | 글 = 393 + 테두리 1 + 1 + 여백 3, 입력 칸 폭 = 198 - 8, 바깥 폭 200 |

그림: `compare/w3-rename`(이름 바꾸기), `compare/w2eh`(문제 hover), `w5rh`(여러 파일의 참조), `w3pi`(구현 목록), `w4h`(제안 행의 hover), `shots/w7-copy`·`w7-actions`(배율 2), `shots/w9-details`(제안 설명 칸), `shots/w2-view-problem`, `shots/w5-goto`.

그 밖에 본 것:

- View Problem을 누르면 문제 상자가 열리고 커서가 문제의 시작으로 갑니다.
- 힌트의 점은 `i32` 아래에 셋으로 나뉘어 보입니다.
- rust-analyzer는 표본의 오류에 수정을 주지 않아 "No quick fixes available"만 캡처했습니다. 수정이 있는 경우는 실제 App 검사(가짜 서버)로 확인했습니다.

## 5. 원본과 다르게 둔 점

- **editorWidgets-4**: 편집기 우클릭 메뉴는 고치지 않았습니다. 모든 메뉴의 모양을 하나로 두는 사용자 결정(`docs/acknowledge/2026-12-15-native-menu-icons-removed.md`)을 따릅니다.
- **editorWidgets-22**: 우클릭 메뉴에 Command Palette를 넣지 않았습니다. 2026-08-13 계약이 이 명령을 노출 목록에서 뺐습니다.
- 줄 이동은 별도 입력창이 아니라 앱 팔레트입니다(메인 결정). 음수 줄 번호, `::문자 위치`, `,`와 `#` 구분자는 받지 않습니다.
- 코드 동작 메뉴의 폭은 원본보다 10px 넓습니다. 원본은 안쪽 여백을 빼먹어 가장 긴 제목의 끝이 잘립니다.
- 읽을 수 없는 파일의 참조 행은 `이름:줄:열`이고 1부터 셉니다. 원본은 1을 한 번 더 더합니다.
- 문제 hover의 단추와 복사 단추는 Tab으로 갈 수 없고, 단추에 같은 글의 툴팁을 띄우지 않습니다.
- peek 안의 편집기에는 View Problem이 없습니다. native의 peek에는 문제 상자가 없기 때문입니다.
- 관련 정보 줄은 없습니다. 원본도 언어 서버의 진단에서는 버립니다(`lsp/adapters/diagnostics.ts` 39-45). 내장 TypeScript의 진단만 다르고, native의 문제 자료에 그 칸이 없습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| UI `진단_hover는_메시지와_…` `진단_hover_글자는_…` | 문구와 출처가 두 글 | 한 글 | `markerHoverParticipant.js` 113-141 |
| UI `색_후보는_원본_크기의_…` | 안쪽 0.7em | 테두리까지 0.7em | `preflight`의 `border-box` |
| UI `editor-locations.rs`의 `peek_body` 도우미 | 좌우 1px 안쪽 | 전체 폭 | `referencesWidget.css` 7-10 |
| 앱 `actual_app의_json_peek는_…` | 지운 툴팁의 id로 자리를 찾음, 읽기 전용에도 뜸 | 밑줄로 찾음, 읽기 전용에는 밑줄도 hover도 없음 | `editorOptions.js` 1889 |
| 앱 json 새 문서 검사 | 지운 툴팁의 id | 그려진 밑줄 | 같은 뜻 |
| 앱 `string_audit`의 고정 영어 목록 | 3개 | "Copy" 추가 | `hoverCopyButton.js` 34, 원본도 고정 영어 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI 17개(힌트 점, 제안 4, 코드 동작 3, 이름 바꾸기, hover·서명 4, peek 4), 앱의 줄 이동 1개.
- 그 가운데 코드 동작 상자·제안 상자·이름 바꾸기 검사는 처음에 그림자와 묶인 도형을 펼치지 않아 값을 비교하기 전에 멈췄습니다. 펼치도록 고친 뒤에는 구현이 이미 바뀌어 있었습니다. 고치기 전 값은 코드의 상수로 확인했습니다.
- **구현한 뒤에 쓴 검사**: 문제 hover 5개와 실제 App 2개, 새 문서의 줄 이동, 복사 단추, 제안 행의 hover, 가로줄, 배경, baseline, 팔레트, `plain_text`. 새 함수가 있어야 컴파일되거나 구현 뒤에 찾은 것입니다. 고치기 전의 실패는 확인하지 않았습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-33`, 모두 `--locked --offline`입니다. 앱 검사는 `--test-threads=2`에 휴지통 검사 3개를 `--skip`했습니다.

| 명령 | 결과 |
| --- | --- |
| editor `cargo test` | 497개 통과 |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1,379개 통과 |
| 앱 lib `definition locations peek completion suggest hover documentation signature rename emmet symbol_location diagnostic keymap string_audit language_feature markup code_action snippet sash trigger_글자 cursor problems colors palette goto go_to_line find replace code_lens minimap view_state context_menu drag_drop shortcut presentation line_preview editor lsp json css html typescript` | 863개 통과 |
| 그 뒤에 더한 새 문서 검사와 함께 앱 lib `go_to_line` | 3개 통과 |
| 앱 `cargo check --all-targets --features inspection` | 종료 0 |
| editor·UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사와 `tests/` 통합 검사(메인의 병합 게이트). 통합 검사는 컴파일만 확인했습니다. `taide-remote-web`은 지워진 crate라 wasm check가 없습니다.

## 9. 묶음의 파일 밖을 고친 이유

- `UI/editor_surface.rs`(`fix-desktop-32`의 파일): 네 곳입니다. 설명 창에 문제를 넘기고 단추의 동작을 실행하는 곳, 문서 공급자가 없는 편집기의 대체, hover 배경 층, 이미 보이는 줄도 가운데로 옮기는 조건. `SurfaceExtras`는 바꾸지 않았습니다.
- `UI/editor-geometry.rs`: 화면 행의 범위를 돌려주는 함수 하나.
- `UI/editor-markup.rs`: 가로줄. Markdown 미리보기는 다른 함수를 써서 그대로입니다.
- `UI/keybinding-catalog.rs` `presentation.rs`: 단축키 글과 테마 색.
- `ED/store.rs` `view.rs`: 가운데로 보이기.

## 10. 메인에 넘기는 것

- **결정 필요**: 설명 창과 제안 설명 칸의 Markdown 제목과 목록. Tailwind `preflight`가 제목의 크기와 굵기를 본문과 같게 하고 목록의 점을 없애므로, 원본은 제목이 작고 점이 없는 것으로 계산됩니다. native는 제목을 크고 굵게, 목록에 점을 그립니다. 원본 캡처가 없고 의도한 모양인지 알 수 없어 고치지 않았습니다.
- 병합 때 `UI/editor_surface.rs`에서 `fix-desktop-32`의 변경과 겹치는지 봅니다. 9절의 네 곳입니다.

## 11. 사용자 실기

- [ ] 오류 위에 마우스를 올려 문제·형식 정보·단추가 한 창에 나오는지, View Problem과 Quick Fix...가 되는지
- [ ] hover의 구역에 마우스를 올려 복사 단추로 복사되는지
- [ ] ⌃G 뒤에 숫자를 치면 그 줄이 가운데로 오고 Esc로 원래 자리에 돌아오는지
- [ ] 여러 파일의 참조를 ⇧F12로 열어 폴더와 개수가 보이고 화살표 키로 접히는지
- [ ] F2의 입력 칸에 파란 테두리가 보이는지

## 12. 테스트 부채

- 밝은 테마의 참조 목록과 hover 배경은 캡처로 보지 않았습니다. 폴더 글의 농도(0.95)와 배경 색은 Monaco의 기본값입니다.
- 내장 TypeScript의 문제 hover에서 수정 요청은 실제 App으로 검사하지 않았습니다. 요청 함수는 커서의 전구와 같습니다.

## 13. 수정(리뷰 반영, 2026-12-24)

### 차단 항목

| 항목 | 원인 | 고친 것 | 검사 |
| --- | --- | --- | --- |
| editorWidgets-3: 분할한 두 칸과 peek에서 다른 칸의 답을 씀 | 찾은 수정을 다시 쓸 때 문제와 문서만 보고 요청한 칸을 보지 않음 | `APP/editor-code-actions-controller.rs` `Hovered::answers`가 요청한 칸과 소유 칸까지 비교 | 실제 App `실제_app의_분할한_두_칸의_같은_문제에_…`, controller `한_칸에서_찾은_수정은_…` |
| editorWidgets-3: 닫고 다시 hover해도 예전의 답 | hover가 닫혀도 답을 버리지 않음 | 설명 창의 `Provider::close`와 칸을 다시 여는 `close_pane_widgets`가 그 칸의 답을 버림 | 실제 App `실제_app의_문제_호버를_닫고_다시_열면_…`, controller `호버를_닫으면_…` |
| editorWidgets-3: 실패하면 요청과 오류 알림이 반복됨 | 실패가 요청까지 취소해서 다음 프레임에 다시 물음 | 실패를 빈 목록으로 받아 그 hover 동안 "No quick fixes available"로 둠 | controller `수정_요청이_실패한_문제는_…`(오류, 취소, 연결 끊김) |
| seen-3: 늦게 닫힌 hover의 단어 배경이 남음 | 배경은 설명 창보다 먼저 그리므로, 창을 닫은 프레임에는 이미 칠해져 있고 다음 프레임을 요청하지 않음 | `UI/editor-documentation.rs` `paint`가 배경의 범위가 바뀌었으면 다시 그리기를 요청 | UI `포인터가_떠나_늦게_닫힌_호버는_…` |

- 네 검사와 UI 검사 하나는 고치기 전에 실행해 실패를 봤습니다. 화면에는 리뷰가 적은 대로 두 번째 칸에 "No quick fixes available"이 떴고, 닫힌 프레임의 다음 그리기 예약은 무한대였습니다. `호버를_닫으면_…`만 고친 뒤에 썼습니다(새 함수가 필요).
- 실패의 알림은 없앴습니다. Monaco `codeAction.js` 115-121은 공급자의 오류를 기록하고 빈 목록으로 답하며, 원본 앱은 그런 오류를 파일 로그로만 보냅니다(`error-log-forwarding.ts` 90-91). native도 `log::warn`으로 남깁니다.
- 수정이 없던 같은 문제에 다시 hover하면 다시 묻는 동안에도 바로 "No quick fixes available"을 보입니다(`markerHoverParticipant.js` 215-237의 `recentMarkerCodeActionsInfo`).
- 단추로 메뉴를 열 때는 설명 창을 메뉴를 연 뒤에 닫습니다. 먼저 닫으면 찾은 수정이 버려집니다. 그래서 `UI/editor_surface.rs`에 한 줄이 늘었습니다.
- 가짜 서버에 `--native-code-actions-late`(첫 답만 빈 목록)를 더했습니다.

### 과대 판정

- 이름 바꾸기의 캡처 값을 4절에 적었습니다. 원본 캡처는 없어 원본 값은 계산입니다.
- 대응표 editor-28에 입력 커서의 예외를 적었습니다.

### 비차단

| 항목 | 처리 |
| --- | --- |
| hover가 떠 있는 동안 복사할 글을 매 프레임 만듦 | 고침. 단추를 누를 때 만듦 |
| 복사 단추의 접근성 이름 | 고침("Copy") |
| 서명 화살표의 접근성 이름 | 두었음. 원본의 화살표에도 이름이 없고 쓸 문구가 카탈로그에 없음 |
| 긴 참조 행의 말줄임표 | 고침. 캡처 `r1-refs`에서 `= (date: Date) ...` |
| commands 영역이 editor 상태를 직접 바꿈 | 고침. `domains/editor.rs` `preview_editor_line`을 부름 |
| 줄 이동 미리 보기의 overview ruler 표시 | 고침. 전체 폭, 원본 기본색 `rgba(0, 122, 204, 0.6)`. 캡처 `r1-goto-3` |
| 찾기 단추 툴팁의 단축키를 매 프레임 찾음 | 고침. 사용자 단축키가 바뀔 때만 다시 찾음 |
| 설명 창의 100ms 전환과 동작 줄이기 | 고침. 동작 줄이기에서는 바로 나타남 |
| 진단이 낡은 동안 marker를 두 번 복제 | 두었음. 본문 그리기 단계의 반환값을 바꿔야 하는데 `editor_surface.rs`의 그 부분은 `fix-desktop-32`가 고치는 중. 편집 직후에만 생기고 결과는 같음 |
| 코드 동작 메뉴의 머리글 아래 행도 2px 내려감 | **리뷰 반박**. 원본의 행은 `position: absolute`에 `top`을 줄 높이로 계산합니다(`list.css` 34-39, `listView.js` 628). `margin-top`은 그 행만 내리고 다음 행은 그대로라 지금 모양이 맞습니다 |

말줄임표, 접근성 이름, ruler 표시, 동작 줄이기는 검사를 먼저 고쳐 실패를 본 뒤 고쳤습니다. 툴팁의 단축키는 기존 검사로만 확인했습니다.

### 검증

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1,382개 통과 |
| 앱 lib, 8절과 같은 필터와 `--skip` | 876개 통과 |
| UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| 앱 `cargo check --all-targets --features inspection` | 종료 0 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |
| 캡처 `r1`(vtsls) | hover를 떠난 뒤 배경 없음, 말줄임표, ruler 표시 확인 |

peek 안의 문제 hover는 따로 실제 App으로 검사하지 않았습니다. 분할 칸과 같은 비교를 쓰고, 칸과 소유 칸이 다른 경우는 controller 검사로 확인했습니다.
