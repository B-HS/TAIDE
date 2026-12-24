# fix-desktop-40 final: 찾기 창의 누름과 초점

> 작성일: 2026-12-25 · lane `fix-desktop-40` 1/1 · 기준 커밋 `e48eb649`
> 경로 약어 `UI` = `native/taide-native-ui/src`, `UIT` = `native/taide-native-ui/tests`, `APP` = `native/taide-native-app/src`, `MON` = `node_modules/monaco-editor/esm/vs`(0.56).
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-40-final.md`. 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-40/{scenarios,shots}`.

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| r40-find-button-focus | fixed | `UI/editor-find-widget.rs` | 앱 `실제_app의_찾기_창_단추를_마우스로_누른_뒤에도_찾기_키와_escape가_듣는다`(단추 10가지) `…누른_뒤의_enter는_초점을_받은_칸이나_단추의_일을_한다`(같은 10가지) `…닫기_단추를_마우스로_누르면_본문에_초점이_돌아가_…` `실제_app의_peek_안_찾기_창_단추를_마우스로_누른_뒤에도_enter와_찾기_키와_escape가_듣는다`(같은 10가지) `…peek_안_찾기_창_닫기_단추를_…` `…옵션_단추를_마우스로_누르면_입력_칸의_커서_자리에_이어_쓴다` `…동작_단추를_마우스로_누르면_그_단추가_초점을_받아_enter로_다시_실행된다` `…누른_단추가_비활성이_되어도_…` `…크기를_끌어_바꾼_뒤에도_…`, UI `조합_중에_찾기_창_단추를_마우스로_누르면_…` |
| r40-find-click-through | fixed | `UI/editor-find-widget.rs` `editor_surface.rs` `editor-context-menu-widget.rs` | 앱 `실제_app의_찾기_창_빈_곳을_누르면_본문의_커서와_스크롤과_초점이_그대로다` `실제_app의_본문에서_시작한_끌기는_찾기_창_위에서도_선택을_잇는다` `실제_app의_peek_안_찾기_창은_빈_곳을_눌러도_…` `실제_app의_말풍선을_눌러도_…`, UI `호출자가_알린_같은_층_위젯에서_시작한_누름은_…` `접기_칸을_덮은_위젯에서_시작한_누름은_줄을_접지_않는다` |
| seen-1 닫힌 찾기 창의 옵션 상자(⌥⌘R 뒤 잠깐 뜨는 것)를 누르면 본문이 초점을 잃음 | fixed | `UI/editor-find-widget.rs` | 앱 `실제_app에서_찾기_창을_닫은_채_뜬_옵션_상자를_누르면_옵션만_바뀌고_본문에_이어_쓴다` |
| seen-2 찾기 창 위의 ⌘클릭이 뒤에 가린 글자의 정의로 이동함 | fixed | `UI/editor-definition-link.rs` `editor_surface.rs` | UI `정의_클릭은_글자를_덮은_위젯_위에서_누르면_정의로_가지_않는다`, 앱 `실제_app의_찾기_창이_덮은_변수는_보조키로_창을_눌러도_정의로_가지_않고_…` |
| seen-3 찾기 창이나 말풍선을 눌렀는데 뒤에 가린 색 견본의 선택기가 열림 | fixed(13절) | `APP/editor-colors.rs` | 앱 `실제_app의_찾기_창이_덮은_색_견본은_창을_눌러도_선택기를_열지_않고_…` `실제_app의_말풍선이_덮은_색_견본은_눌러도_선택기를_열지_않는다` |
| seen-4 찾기 창의 크기 조절 띠를 두 번 눌러도 폭이 바뀌지 않음 | fixed(13절) | `UI/editor-find-widget.rs` `shell.rs` | UI `찾기_창의_크기_조절_띠를_두_번_누르면_원본처럼_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::show_mounted_document`(본문)과 `editor_locations::Provider`(peek) → `editor_find_widget::{input, paint}` → `NativeEditor::show_request_*`. 앱 검사와 드라이버가 이 경로를 지납니다.

## 2. 원인

1. 단추를 누르면 입력 칸이 초점을 놓는데(egui는 다른 곳을 클릭하면 놓음) 단추가 초점을 받지 않아, 초점을 가진 것이 없었습니다. `input()`은 초점이 창 안에 있을 때만 키를 받습니다.
2. 찾기 창의 바탕은 누름을 받지 않았습니다. egui의 누름 판정은 5px 안쪽까지 덮은 층만 뒤를 막으므로, 창 가장자리 5px 안에서는 뒤에 있는 본문이 누름을 끌기로 받았습니다. 가운데(일치 개수)는 본문까지 가지 않고 초점만 사라졌습니다. finding의 원인(`is_pointer_selection`이 누름의 시작 자리를 보지 않음)은 맞지만, 놓는 프레임에는 시작 자리가 이미 없어 그 조건만으로는 막히지 않습니다.
3. 오른쪽 단추는 다른 길이었습니다. 우클릭 메뉴는 `contains_pointer()`를 보므로 같은 5px 안에서 메뉴를 열지 못해도 본문이 초점을 가져갔습니다. peek에서는 바깥 본문이 가져가 Escape 한 번에 peek까지 닫혔습니다(드라이버로 찾음).

## 3. 고친 내용

- 바탕이 클릭과 끌기를 받고, 누르기 전의 초점을 지킵니다(`register_pointer_preserves_keyboard_focus`). 단추와 크기 조절 띠도 같습니다.
- 마우스 왼쪽 단추로 클릭한 옵션은 해당 입력 칸(대소문자 유지는 바꾸기 칸)에, 나머지 단추는 자기에게 초점을 줍니다. 커서 자리와 선택은 건드리지 않습니다. 키보드로 누른 경우는 그대로입니다.
- 초점이 창 안에 있는지는 탭 순서가 아니라 창의 모든 조작부로 봅니다. 초점을 가진 단추가 비활성이 되어도(일치가 없어진 다음 일치) 초점을 잃지 않습니다. 모두 바꾸기 뒤도 같습니다.
- 한글 조합 중에 단추를 누르면 조합하던 글자를 그대로 남기고 조합을 끝냅니다. 처리하지 않으면 다음 글자가 앞 글자를 지우거나, 단추에 초점이 있는 동안 Escape가 막힙니다.
- `overlay_widgets`에 든 사각형마다 본문 위에 누름을 막는 자리를 둡니다. 읽기 전용 말풍선이 여기에 듭니다. 휠은 지금처럼 본문이 받습니다.
- 우클릭 메뉴는 초점을 지키는 다른 조작부 위의 누름을 자기 것으로 보지 않습니다.

## 4. 검사가 놓쳤던 이유

- `실제_app의_찾기_창은_편집기_위에_떠서_누름과_스크롤을_본문에_넘기지_않는다`는 창의 세로 가운데 한 점만 눌렀습니다. 새는 곳은 가장자리 5px입니다.
- 단추 검사는 명령이 실행됐는지만 보고, 이어서 누른 키가 듣는지 보지 않았습니다. 키 검사는 `request_focus`로 초점을 직접 넣었습니다.

## 5. 원본과 다르게 둔 점

| 항목 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 단추가 초점을 받는 때 | 누르는 순간 | 클릭이 끝난 때 | 결과가 같고, 누른 채 밖으로 끌어도 초점이 사라지지 않음 |
| 닫힌 찾기 창의 옵션 상자 | 단추가 초점을 받음 | 본문이 초점을 지킴 | 상자는 곧 사라지고, 이어서 친 글자가 갈 곳이 없어짐 |
| 빈 곳을 누른 뒤의 초점 | 확인하지 못함 | 누르기 전 그대로 | 메인 결정 |

초점을 받은 단추의 테두리는 원본과 같습니다(`MON/editor/standalone/browser/standalone-tokens.css` 40-54, `[tabindex="0"]:focus`). 원본 근거: `MON/base/browser/ui/findinput/findInput.js` 73·89·102행, `replaceInput.js` 78행, `MON/editor/contrib/find/browser/findWidget.js` `SimpleButton`, `MON/editor/contrib/contextmenu/browser/contextmenu.js` 83행.

## 6. 실패에서 통과로

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `editor-find` `editor-drag-drop` `editor-mouse-cursor` `editor-locations`의 새 검사 4개 | 4개 실패 | 통과 |
| 앱 `find_tests`의 새 검사 8개 | 6개 실패, 2개는 처음부터 통과(본문에서 시작한 끌기, 크기 조절) | 통과 |
| 앱 peek 새 검사(13절에서 셋으로 나눔) | 실패(빈 곳을 두 번 누르면 파일이 열려 미리보기가 사라짐) | 통과 |
| 앱 말풍선 새 검사 | 고친 뒤에 써서 실패를 보지 않음. 같은 동작의 UI 검사는 실패를 확인함 | 통과 |

- 빈 곳 검사와 peek 검사는 첫 판의 누르는 자리가 창보다 4px 위였습니다(닫기 단추에서 창 위쪽까지를 18px로 잡음, 실제 14px). 그래서 고치기 전의 실패에는 창 밖을 누른 몫이 섞여 있습니다. 자리를 바로잡은 뒤에는 오른쪽 단추에서만 실패했고, 2절 3번을 고쳐 통과했습니다. 창 안을 눌렀을 때의 고치기 전 상태는 드라이버(`before-pad`)로 확인했습니다.
- 크기 조절 검사는 고친 뒤에 누르는 자리를 띠 위로 바꿨습니다. 고치기 전에는 그 자리로 돌려 보지 않았습니다.
- 기존 검사의 기대값은 바꾸지 않았습니다.

## 7. 검증

리뷰 반영 전의 결과입니다. 지금 상태의 결과는 13절에 있습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1617개 통과 |
| 앱 `cargo test --lib -- 찾기 peek 말풍선 옵션_상자 context_menu 메뉴 --test-threads=2` | 164개 통과 |
| 앱 `cargo test --lib -- pointer_focus tab_focus editor_cursor editor_drag_drop sash context_menu editor_message code_lens unicode_links editor_boundary shortcut_audit color string_audit minimap --test-threads=2` | 151개 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 코드 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 코드 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings`, 앱 `cargo clippy --all-targets -- -D warnings` | 종료 코드 0 |
| UI·앱 `cargo fmt -- --check` | 종료 코드 0 |

앱 전체 검사는 돌리지 않았습니다(병합 게이트에서 실행).

## 8. 드라이버 확인

표본은 finding의 `lib.ts`와 `main.ts`(`lanes/fix-desktop-40/seen`)입니다.

| 시나리오 | 결과 |
| --- | --- |
| `before-regex` `before-pad`(고치기 전) | 정규식 단추 뒤 글자와 Escape가 듣지 않음. (1000,101)을 누르면 1행 18열이 1행 66열로 바뀌고 ⌥⌘R과 Escape가 듣지 않음 |
| `after-buttons` | 이전·다음 일치, 대소문자, 단어, 정규식, 바꾸기 펼치기, 선택 영역에서 찾기: 누른 뒤 ⌥⌘R과 Escape 한 번이 들음 |
| `after-pads` | 위·아래·오른쪽 여백, 일치 개수, 두 번 누르기, 오른쪽 단추: 커서 그대로, ⌥⌘R과 Escape가 들음. 본문의 우클릭 메뉴는 열림 |
| `after-typing` | `number`에서 커서를 두 칸 옮기고 대소문자 단추를 누른 뒤 `x` → `numbxer`. 대소문자 유지 뒤 글자는 바꾸기 칸. 모두 바꾸기로 일치가 없어진 뒤 Escape로 닫힘. 닫힌 찾기 창의 옵션 상자를 누른 뒤 글자는 본문 |
| `after-peek` | 단추 7가지와 여백·개수·두 번 누르기·오른쪽 단추: ⌥⌘R이 듣고 Escape는 찾기 창만, 다음 Escape가 peek를 닫음. peek 본문의 우클릭 메뉴는 열림 |

Enter로 단추가 다시 실행되는 것은 앱 검사로 봤습니다. 드라이버의 `after-typing`은 일치가 하나뿐이라 차이가 보이지 않습니다.

## 9. 지시문과 다른 점

- **Git diff 탭과 검색 에디터에는 이 찾기 창이 없습니다.** 드라이버에서 두 곳에 초점을 두고 ⌘F를 누르면 왼쪽 프로젝트 검색이 열립니다(`probe-diff` `probe-search2`). 그래서 이 창의 확인은 일반 편집기와 peek에서만 했습니다.
- 원본은 초점이 있는 Monaco 편집기에서 찾기를 엽니다(`old-taide/src/widgets/editor-area/editor-area.tsx` 154-161). diff도 Monaco 편집기이므로 원본에서는 diff 안에서 찾기가 열릴 것으로 보입니다. 원본을 실행해 확인하지는 않았습니다.

## 10. 남은 것

- diff 탭의 ⌘F(9절).

## 11. 사용자 실기

- [ ] 찾기 칸에 한글을 치다가(조합 중) 대소문자 단추를 누르고 이어서 칩니다. 앞 글자가 남고 뒤에 이어집니다. 실제 입력기는 자동 검사로 볼 수 없습니다.
- [ ] 편집기를 둘로 나눠 왼쪽 본문에 커서를 두고, 오른쪽에 열어 둔 찾기 창의 빈 곳을 누른 뒤 글자를 칩니다. 메인 결정("누르기 전의 초점이 그대로")대로면 글자는 왼쪽 문서에 들어갑니다. 코드로 보아 선택된 쪽의 표시는 오른쪽으로 옮겨질 수 있습니다. 의도한 동작인지 봅니다.

## 12. 테스트 부채

- 고정 줄(sticky scroll)이나 코드 렌즈 위에 말풍선이 겹친 자리를 누르면 코드로 보아 말풍선이 아니라 뒤의 줄이나 렌즈가 받습니다. 말풍선은 커서 줄에 잠깐 뜨므로 검사하지 않았습니다. 말풍선에 누를 것이 생기면 필요합니다.
- ⌘를 누른 채 말풍선 위에 머물면 코드로 보아 뒤에 가린 이름에 정의 밑줄이 보일 수 있습니다(`editor-definition-link.rs` `hover`가 `contains_pointer`를 봄). 눌러도 이동하지는 않습니다. 실행해 보지 않았습니다.
- 드라이버의 `click`은 보조키를 싣지 못해 ⌘클릭을 드라이버로 보지 못했습니다. 실제 App 검사로만 봤습니다. 드라이버에 보조키가 생기면 한 번 봅니다.
- 찾기 창에 단추를 더하면 `editor-find-widget.rs`의 `BUTTON_NAMES`에도 이름을 넣어야 합니다. 빠지면 그 단추에 초점이 있을 때 키가 듣지 않습니다. 지금 있는 단추는 13절의 표 검사가 모두 누르지만, 새 단추는 이 검사에도 더해야 잡힙니다.

## 13. 수정(리뷰 반영, 2026-12-25)

차단 항목은 없었습니다. 과대 판정 4건은 모두 맞는 지적이어서 근거를 보태거나 고쳤습니다.

| 지적 | 처리 |
| --- | --- |
| seen-2의 근거가 UI 검사 하나 | 실제 App 검사를 더했습니다. 찾기 창 뒤에 가린 변수를 ⌘클릭하면 요청이 생기지 않고, 창을 닫고 같은 자리를 누르면 정의로 갑니다. 고친 뒤에 쓴 검사라 실패는 보지 않았습니다(실패는 UI 검사로 확인). |
| 색 견본의 누름은 예외인데 적지 않음 | 고쳤습니다(seen-3). 견본은 본문이 누름을 받은 때(`hovered`)만 반응합니다. 원본은 본문 글자를 누른 때만 엽니다(`MON/editor/contrib/colorPicker/browser/hoverColorPicker/hoverColorPicker.js` 7-12행). |
| 단추마다 Escape·⌥⌘R·Enter를 두 편집기에서 보지 않음 | 일반 편집기와 peek에서 단추 10가지를 누른 뒤 Enter의 결과(선택, 바꾸기 줄, 찾을 범위, 글)를 표로 단언하고 이어서 ⌥⌘R과 Escape를 봅니다. 닫기 단추는 창이 사라지므로 본문의 초점과 이어 친 키로 봅니다. 결함은 나오지 않았습니다. |
| 기능표 editor-28에 크기 조절 띠의 두 번 누르기가 없음 | 고쳤습니다(seen-4). 띠는 끌기만 받아 egui의 두 번 누름이 오지 않았습니다. 사이드바 경계가 쓰는 `is_divider_double_clicked`를 씁니다. |

크기 조절 띠의 원본 동작은 10절의 앞 판이 절반만 적었습니다. 조절한 적이 없거나 기본 폭이면 가장 넓게 펴고, 그 밖에는 기본 폭(419)으로 돌리며, 기본 폭보다 좁은 편집기에서는 아무 일도 하지 않습니다(`findWidget.js` 1065-1085행). native도 같게 했습니다. 좁은 편집기의 경우는 검사하지 않았습니다.

실패에서 통과로:

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 크기 조절 띠 두 번 누르기 | 실패(757이어야 할 폭이 419) | 통과 |
| 앱 찾기 창이 덮은 색 견본 | 실패(선택기가 열림). 첫 판은 누른 뒤 21프레임을 돌리고 봐서 통과했음. 포인터가 선택기 밖이면 300ms 뒤 닫히기 때문이라, 누른 프레임에서 보도록 바꾼 뒤 실패를 확인함. 그 뒤 단추 위의 자리를 빼도록 누르는 자리를 좁혔고, 좁힌 판의 실패는 따로 보지 않음 | 통과 |
| 앱 말풍선이 덮은 색 견본 | 실패(선택기가 열림) | 통과 |
| 앱 ⌘클릭, Enter 표, 닫기 단추, peek의 단추 표와 닫기 단추 | 이미 고친 동작에 근거를 더한 것이라 실패를 보지 않음 | 통과 |

앞 판의 peek 검사 하나(빈 곳 2가지와 단추 4가지)는 빈 곳, 단추, 닫기 단추의 셋으로 나눴습니다. 단언은 줄지 않았습니다. 다른 기존 검사의 기대값은 바꾸지 않았습니다.

검증:

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1618개 통과 |
| 앱 `cargo test --lib -- 찾기 peek 말풍선 옵션_상자 context_menu 메뉴 color --test-threads=2` | 191개 통과 |
| 앱 `cargo test --lib -- pointer_focus tab_focus editor_cursor editor_drag_drop sash editor_message code_lens unicode_links editor_boundary shortcut_audit string_audit minimap find_tests sticky_definition divider --test-threads=2` | 142개 통과 |
| UI `cargo check --all-targets --features native-host,inspection`, 앱 `cargo check --all-targets`와 `--features inspection` | 종료 코드 0 |
| UI·앱 `cargo clippy --all-targets -- -D warnings`(UI는 `--features native-host,inspection`) | 종료 코드 0 |
| UI·앱 `cargo fmt -- --check` | 종료 코드 0 |

드라이버(고친 뒤만 봄):

| 시나리오 | 결과 |
| --- | --- |
| `fix-swatch` | 견본이 뒤에 있는 찾기 창의 네 자리(입력 칸 둘, 개수 글자 옆 둘)를 눌러도 선택기가 열리지 않음. 창을 닫고 같은 자리를 누르면 열림 |
| `fix-sash` | 두 번 누르면 가장 넓어지고, 다시 두 번 누르면 419. 끌어 넓힌 뒤 두 번 눌러도 419. 이어서 Escape로 닫힘 |
| `fix-close` | 닫기 단추 뒤 ⌥⌘R이 듣고 이어 친 글자가 본문에 들어감 |
| `fix-peek` | 다음 일치, 대소문자, 바꾸기 펼치기, 대소문자 유지, 바꾸기를 누른 뒤 Enter가 각각 다음 일치, 다음 일치, 접기, 하나 바꾸기, 하나 바꾸기로 이어짐. 모두 바꾸기도 됨. 닫기 단추 뒤 Escape는 peek를 닫음 |
