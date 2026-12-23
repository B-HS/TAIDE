# fix-desktop-33 core: 정의로 이동, 완성 trigger, 설명 창의 수명과 여백

> 작성일: 2026-12-23 · lane `fix-desktop-33` 1/4 · 기준 커밋 `edb2c057`
> 증상의 출처: `docs/quality-assurance/2026-12-23-native-driver-smoke.md`의 S1, S3, S4, S5(메인 저장소에 있음).
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`. Monaco는 `node_modules/monaco-editor/esm/vs/editor/contrib` 아래의 파일입니다.
> 캡처와 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-33/{shots,compare,scenarios}`(저장소 밖). `b1`·`b2`가 고치기 전, `a1`~`a6`이 고친 뒤입니다.

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| s1-definition-link | fixed | `ED/symbol-locations.rs`, `APP/lsp-symbol-locations.rs` `symbol-location-host.rs` `lsp-editor-code-actions.rs` | editor crate `뒤집힌_범위는_…` `이름이_본문_밖에_있는_link는_…` `첫_결과의_origin은_…`, 실제 App `실제_app의_정의_계열_이동은_…` `실제_app의_정의_peek은_…` `실제_app의_command_포인터는_…` |
| s3-completion-trigger | fixed | `APP/editor-completion.rs` `editor-completion-provider.rs` `-supply.rs` `-cache.rs` `-emmet.rs` `lsp-editor-completion.rs`, `UI/editor-completion.rs` | 앱 `trigger_글자로_시작한_제안은_…` `trigger_글자마다_선언한_…` `trigger_글자의_요청은_…` `trigger_글자의_응답_전에_…` `단어를_잇는_trigger_글자는_…` `불완전한_내장_목록은_…`, 실제 App `실제_app의_주석_띄어쓰기는_…` `실제_app의_완성_요청은_…` `실제_app의_팔레트에서_실행한_…` |
| s4-hover-lifetime | fixed | `UI/editor-documentation.rs` `editor-diagnostics.rs` `keymap.rs` `editor-definition-link.rs` | UI `키_입력과_누름과_스크롤로_…` `포인터가_머문_자리에서_…` `수정_키만_누르면_…` `단축키가_남겨_둔_키는_…` `호버를_벗어난_포인터는_…` `포인터가_편집기를_벗어나면_…` `누른_호버는_초점을_받아_…` `본문을_끌어_선택하는_동안에는_…` `진단_hover는_키와_누름과_…`, 실제 App `실제_app의_호버는_입력으로_닫히면_…` |
| s5-hover-trailing-space | fixed | `APP/editor-markup.rs`, `UI/editor-markup.rs` `editor-documentation.rs` | 앱 `코드_블록의_글은_원본_marked처럼_…`, UI `호버의_코드_블록은_원본_css처럼_…` `문서의_문단과_코드_블록은_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/editor.rs`의 `show_document` → `NativeEditor::show_request_bounded` → 각 위젯. 4절의 캡처는 실제 앱의 `eframe::App`에 실제 vtsls를 붙여 찍었습니다.

버그 문서: `docs/bug/2026-12-23-native-definition-link-dropped.md`, `2026-12-23-native-completion-word-fallback-on-trigger.md`, `2026-12-23-native-hover-without-mouse-move.md`.

## 2. 원본 근거와 정한 규칙

### 정의로 이동

| 쓰는 곳 | Monaco | 범위 |
| --- | --- | --- |
| 결과를 받을지 | `languages.js` 300 `isLocationLink` | 모양만 봄. 두 범위의 관계는 보지 않음 |
| 정렬·중복 제거 | `referencesModel.js` `_compareReferences`(`link.range`) | 본문(`targetRange`) |
| 이동과 강조 | `goToCommands.js` 160-190 | 이름(`targetSelectionRange`), 커서는 시작 |
| peek 목록·강조·가까운 것 고르기 | `referencesModel.js` `OneReference.range` | 이름 |
| ⌘ 밑줄 | `goToDefinitionAtPosition.js` 143-153 | 첫 결과의 `originSelectionRange`, 없으면 단어. 결과가 여럿이면 나머지의 origin을 더함 |
| ⌘ 미리보기 | 같은 파일 168-190 | 본문 |
| 뒤집힌 범위 | `core/range.js` 11-24 | 시작과 끝을 맞바꿈 |

native에서 ⌘ 밑줄은 포인터 아래 단어를 늘 더하고 있어 origin이 단어보다 짧으면 원본과 달랐습니다. 이번에 맞췄습니다.

### 완성

- 부르는 공급자: trigger character로 시작하면 그 글자를 선언한 공급자만(`suggestModel.js` `checkTriggerCharacter`의 `providerFilter`, `suggest.js`의 `provideSuggestionItems`). 단어 공급자와 사용자 스니펫 공급자는 trigger character를 선언하지 않습니다.
- 빈 목록이면 닫힘(`_onNewContext`의 `auto` 분기). 직접 부른 제안은 "No suggestions."를 보입니다.
- 커서가 숫자가 아닌 단어 끝이면 trigger character로 시작하지 않습니다(`LineContext.shouldAutoTrigger`). CSS는 `:`도 단어이므로 `display:` 뒤의 제안은 빠른 제안이고 스니펫도 나옵니다. 원본과 같습니다.
- 선언한 글자 목록은 바꾸지 않았습니다. JSON 3자, CSS 3자, HTML 6자, Emmet HTML 19자·CSS 13자, 내장 TypeScript 1자와 서버가 선언한 글자입니다.
- `context`: 직접 호출과 글자 입력 1, trigger character 2와 그 글자, 불완전한 목록의 재요청 3. trigger character의 응답이 오기 전에 글자를 이어 치면 새 위치로 다시 묻는데, 그 위치 앞의 글자는 trigger character가 아니므로 1로 묻고 부르는 공급자만 유지합니다.

### 설명 창

| 규칙 | Monaco `hover/browser` |
| --- | --- |
| 마우스가 움직일 때만 시작 | `contentHoverController.js` `_onEditorMouseMove` |
| 키로 닫힘. 수정 키만, 두 단계 단축키의 첫 키, 설명 창 단축키는 예외 | `_onKeyDown` `_isPotentialKeyboardShortcut` |
| 누름과 스크롤로 닫힘 | `_onEditorMouseDown` `_onEditorScrollChanged` |
| 떠 있을 때 벗어나면 300ms 뒤 판단, 창 안이면 취소 | `_shouldRescheduleHoverComputation` `_shouldKeepCurrentHover` |
| 창 쪽으로 가까워지면(여유 4px) 남음 | `contentHoverWidget.js` `isMouseGettingCloser` |
| 편집기를 벗어나면 바로 닫힘 | `_onEditorMouseLeave`, `contentHoverWidgetWrapper.js` `_onMouseLeave` |
| 초점이 있거나 키보드로 연 창은 움직임으로 닫히지 않음 | `_shouldKeepCurrentHover` |
| 누르면 창이 초점을 받음 | `hoverWidget.js`의 `tabIndex = 0` |

여백은 `hoverWidget.css` 41-88입니다. 문단과 코드 블록 사이 8px, 처음과 끝의 여백 0, 코드 블록에 안쪽 여백과 배경 없음(배경은 문장 속 `<code>`에만). `global.css`에 이 값을 덮는 규칙은 없습니다.

## 3. 원본과 다르게 둔 점

- `context`를 싣습니다. 원본은 싣지 않아 `const x = ` 뒤에 전체 목록이 뜹니다(메인 결정).
- 결과가 여럿일 때 ⌘ 미리보기의 "Click to show N definitions."의 N은 중복을 없앤 수입니다. 원본은 없애기 전의 수입니다.
- 창 쪽으로 가까워지다가 다른 단어 위에 멈추면 원본은 옛 창을 둔 채 새 내용으로 바꿉니다. native는 300ms 더 기다렸다가 옛 창을 닫고 새로 엽니다.
- ⌘를 누르고 마우스를 움직이면 설명 창을 닫고 정의 미리보기를 보입니다. 원본은 한 창에 함께 보입니다. ⌘만 누르고 움직이지 않으면 설명 창이 남고, 그동안 미리보기는 겹치지 않게 띄우지 않습니다.
- 버튼을 누른 채 편집기를 벗어나도 닫지 않습니다. 창 안의 글자를 끌어 선택하는 중에 창이 사라지지 않게 하기 위해서입니다.
- 창 안의 링크를 누르면 초점을 옮기지 않습니다(기존 검사가 정한 동작).

## 4. 캡처 측정(배율 1, 실제 vtsls)

원본 캡처는 script로 찍어 hover가 없습니다. 원본 칸은 CSS에서 계산한 값입니다. 자리는 `[x, y, 폭, 높이]`입니다.

| 장면 | 고치기 전 | 고친 뒤 | 원본(계산) |
| --- | --- | --- | --- |
| `formatDate` 설명의 코드 글 | [498, 69, 297, 60](끝에 빈 줄) | [493, 94, 297, 40] | 높이 40 |
| `text.length` 설명의 코드 글 | [513, 104, 251, 40] | [508, 126, 251, 20] | 높이 20 |
| 같은 창의 문단 | [508, 154, 226, 20] | [508, 154, 226, 20] | 높이 20 |
| 코드 글 끝에서 문단까지 | 10(빈 줄을 빼면 30) | 8 | 8 |
| 코드와 문단의 왼쪽 차이 | 5 | 0 | 0 |
| 설명 창이 뜬 뒤 `↓` | 창이 남음 | 창 없음 | 창 없음 |
| 단어를 누른 뒤 1.5초 | 창이 뜸 | 창 없음 | 창 없음 |
| `formatDate`에서 F12 | "No definition found for 'formatDate'" | `format.ts` 1행 14열 | 이름의 시작 |
| 주석 `// hello ` | `Date` `console` `const` … | 목록 없음 | 목록 없음 |
| 이어서 Enter | `// hello Date` | 8행 1열로 줄바꿈 | 줄바꿈 |

`compare.py --spans`의 rows(위쪽 테두리가 바뀌는 자리)는 `formatDate` 창(480,50,820,145)이 [61,62] → [91,92], `length` 창(495,88,780,185)이 [96,97] → [123,124]입니다.

그 밖에 본 것:

- `const x = `: 목록 없음. `text.`: 메서드 목록(at, charAt, …). `text.len`: length, lastIndexOf.
- `import {} from "`: 목록 없음(표본에 패키지가 없음). `"./`: `format`.
- 포인터를 `length`에 둔 채 `text.`과 `slice(`를 쳤을 때 완성 목록과 서명 도움말을 가리는 창이 없음(`a5`).
- ⌥F12 peek: 목록과 미리보기 모두 이름 `formatDate`에 강조(`a4-peek`).
- 팔레트의 "제안 표시": 목록이 열림(`a6`).

⌘를 누른 채 가리키는 장면은 드라이버가 수정 키를 누른 채 움직이지 못해 실제 App 검사로만 확인했습니다.

## 5. 새로 찾아 함께 고친 것

| id | 내용 |
| --- | --- |
| seen-1 | 설명 창에 준 초점이 다음 프레임에 사라짐. `egui::Area`와 초점 영역의 id가 같아 생김. 초점이 필요한 화살표 스크롤도 같은 영향을 받음(코드로 판단) |
| seen-2 | 불완전한 목록을 다시 요청하는 동안 옛 후보가 하나도 맞지 않으면 세션이 닫힘 |
| seen-3 | 내장 서비스의 불완전한 목록(CSS `width:` 뒤의 숫자)이 다시 요청되지 않음 |
| seen-4 | 팔레트에서 실행한 Trigger Suggest가 아무 일도 하지 않음. 본문에 초점이 오기 전에 명령을 버림 |
| seen-5 | 설명 문서의 글이 줄 상자의 위쪽에 붙음. `line_text::Label`로 그림(`fix-desktop-26`의 도우미) |
| seen-6 | 구두점처럼 단어가 없는 자리에서는 매 프레임 시작 시각이 새로 잡혀 설명 창이 뜨지 않음 |

seen-2와 seen-4는 실제 App 검사가 실패해서 찾았고, seen-1은 UI 검사가 실패해서 찾았습니다. seen-3·5·6은 코드를 읽고 찾았습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| editor crate `반전_선택탈출_origin반전은_거절하고_…` | 어긋난 범위를 버림 | 맞바꾸거나 그대로 둠(검사 3개로 나눔) | `core/range.js` 11-24, `languages.js` 300 |
| UI `포인터_호버는_원본_지연과_sticky_숨김을_…` | `PointerGone` 뒤 300ms에 닫힘 | 바로 닫힘 | `contentHoverController.js` `_onEditorMouseLeave` |
| UI `크기를_바꾼_호버에서_다른_심볼로_…` | 다른 단어로 옮기면 0.2초 안에 새 요청 | 300ms 뒤에 바뀜(기다리는 프레임을 늘림) | 같은 파일 `_shouldRescheduleHoverComputation` |
| 앱 `editor_markup` `제목…코드` 검사의 코드 글 | `fn x() {}\n` | `fn x() {}` | marked의 `code` 토큰 |
| 가짜 서버의 완성 요청 | `context`가 있으면 거절 | 없거나 어긋나면 거절 | 3절의 메인 결정 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: editor crate 3개, UI 설명 창 8개 가운데 7개(`호버를_벗어난_포인터는_…`은 고치기 전에도 통과)와 `호버의_코드_블록은_…`, 진단 툴팁 1개.
- **구현한 뒤에 쓴 검사**: 앱의 S1·S3·S4 검사 전부, `코드_블록의_글은_…`, `문서의_문단과_…`. 고치기 전의 실패 근거는 검사가 아니라 캡처 `b1`·`b2`입니다. 제품 코드를 되돌리지 않는 규칙 때문에 나중에 확인하지도 않았습니다.
- 구현 중에 만든 결함: 끌어서 줄인 창 밖에 포인터가 남으면 움직이지 않아도 창이 닫혔습니다. 실제 App `sash_tests`가 찾았고, 벗어남을 마우스가 움직인 프레임에서만 판단하도록 고쳤습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-33`, 모두 `--locked --offline`입니다. 앱 검사는 `--test-threads=2`입니다.

| 명령 | 결과 |
| --- | --- |
| editor `cargo test` | 495개 통과 |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1,340개 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| 앱 lib `definition locations peek completion suggest hover documentation lsp emmet symbol_location diagnostic keymap string_audit language_feature markup code_action snippet sash trigger_글자 cursor problems colors` | 423개 통과 |
| 앱 lib `json_tests css_tests html_tests typescript_tests startup_tests context_menu unicode_links selection_ranges minimap drag_drop auxiliary tab_boundary editor_locations code_lens inlay ai_completion ai_edit navigation_history open_and_go editor_message` | 272개 통과(팔레트 수정 seen-4 전에 실행) |
| editor·UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사와 `tests/` 통합 검사(메인의 병합 게이트). 통합 검사는 컴파일만 확인했습니다.

## 9. 묶음의 파일 밖을 고친 이유

- `UI/keymap.rs`: 단축키의 첫 키와 설명 창 단축키는 키 배정을 아는 곳만 가릴 수 있어 표시 한 줄을 더했습니다.
- `UI/editor-definition-link.rs`: 설명 창이 떠 있을 때 정의 미리보기가 겹치지 않게 조건 하나를 더했습니다.
- `UI/editor-markup.rs`, `APP/editor-markup.rs`: 코드 블록의 여백과 끝 줄바꿈이 생기는 곳입니다. 서명 도움말과 완성 상세창도 같은 함수를 쓰며, 두 곳 모두 원본에 코드 블록의 배경과 안쪽 여백이 없습니다.
- `APP/domains/editor.rs`: 새 검사 파일의 선언만 더했습니다.
- `editor_surface.rs`는 고치지 않았습니다.

## 10. 다음 묶음에 넘기는 것

- `widgets`: 상자의 안쪽 여백(지금 5px, 원본 위아래 4 좌우 8)과 모서리·그림자는 `editorWidgets-12`입니다. 문제 툴팁을 합칠 때(`editorWidgets-3`) `editor-diagnostics.rs`의 `Gate`를 지웁니다.
- `widgets`(새로 봄, 캡처 없음): 원본은 Tailwind `preflight.css` 78-96·203-206이 적용돼 설명 문서의 제목이 본문과 같은 크기와 굵기이고, 목록에 점이 없고, 링크에 밑줄이 없을 것으로 보입니다. native는 제목을 크고 굵게, 목록에 점을, 링크에 밑줄을 그립니다. 원본 앱에서 확인한 뒤 정합니다.

## 11. 사용자 실기

- [ ] 마우스를 글자 위에 둔 채 코드를 쳐서 완성 목록이 가려지지 않는지
- [ ] 설명 창으로 마우스를 천천히 옮겨 글자를 끌어 선택하고 ⌘C로 복사되는지
- [ ] ⌘를 누른 채 화살표 함수 이름을 가리켜 밑줄과 미리보기가 보이고 클릭하면 이동하는지
- [ ] 한글을 입력하는 중에 설명 창이 뜨지 않는지

## 12. 테스트 부채

- 설명 창 쪽으로 가까워지는 동안의 유지(`is_getting_closer`)는 따로 검사하지 않았습니다. 창이 다른 단어 위를 지날 때 사라진다는 지적이 있으면 검사를 더합니다.
- 구두점 위의 설명 창(seen-6)은 검사가 없습니다.
- 서버가 둘 이상이고 trigger character가 서로 다른 파일은 단위 검사로만 확인했습니다. 실제 서버 둘을 붙이는 설정이 생기면 확인합니다.
