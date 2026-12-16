# 2026-12-16 macOS 에서 우클릭 메뉴가 놓을 때 열리고 누른 채 항목에서 놓아도 고르지 않던 결함

- lane: fix-desktop-16 menus 묶음(m16-open-timing, 메인 채택 결정)
- QA: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md`

## 증상

macOS 에서 편집기·터미널 메뉴는 보조 버튼을 누를 때 열리고, 탐색기·탭·탭 막대·rail·Git 패널 행·Git 그래프 행 메뉴는 놓을 때 열려 한 박자 늦었습니다. 누른 채 메뉴 항목으로 옮겨 놓아도 항목이 실행되지 않았고, 누르고 있는 동안 포인터 아래 항목이 강조되지 않았습니다.

## 원인

- 공용 `ui_menu::context_menu` 는 egui `Popup::context_menu`(`response.secondary_clicked()`, 놓기의 클릭)로 열었고, Git 패널 행(`git-scm.rs` `is_menu_requested`)·Git 그래프 행(`git-graph.rs`)·탐색기 행 선택(`explorer.rs`)도 `secondary_clicked()` 로 판정했습니다. 같은 판정이 메뉴마다 따로 있었습니다.
- 메뉴 항목은 egui 클릭(누름과 놓기가 같은 위젯)만 받아, 다른 곳에서 시작한 누름의 놓기로는 고를 수 없었습니다.

## 원본

- 브라우저 `contextmenu` 이벤트는 macOS 에서 mousedown, Windows 에서 mouseup 에 발생합니다. Radix `ContextMenuTrigger` 는 `onContextMenu` 로 엽니다(`node_modules/@radix-ui/react-context-menu/dist/index.mjs` 92-96).
- Radix `MenuItem` `onPointerUp`: 그 항목에서 누르지 않은 포인터의 놓기면 `click()` 으로 고릅니다(`react-menu/dist/index.mjs` 398-404). 포인터가 항목 위로 움직이면 그 항목에 포커스합니다(같은 파일 `onPointerMove`).
- Monaco `menu.js` 322-360: 항목은 렌더 100ms 뒤부터 `mouseup` 으로 실행합니다(Firefox 의 오른쪽 버튼만 제외).

## 해결

- `ui_menu::context_requested(response)`: `ui_menu::opens_on_press`(`ctx.os().is_mac()`)면 이번 pass 의 보조 버튼 누름이 그 응답에서 시작됐는지(`button_pressed(Secondary)` + `contains_pointer` + `is_pointer_button_down_on() || secondary_clicked()`), 아니면 `secondary_clicked()`. 처음에 쓴 `hovered()` 는 실제 App 탭에서 누름이 끌기 위젯으로 넘어가 거짓이 되어 바꿨습니다(QA 4.1절). 공용 `context_menu`, Git 행·그래프 행, 탐색기 행·빈 영역 선택이 이 하나를 씁니다. 편집기·터미널은 모든 OS 에서 누를 때 여는 기존 경로를 둡니다.
- `show_context` 가 여는 누름(`OpeningPress`)을 viewport 하나의 열린 메뉴 상태에 두고, 누르고 있는 동안 포인터가 움직이면 아래 항목에 포커스를 주고, 놓기가 항목 위면 그 항목에 AccessKit `Click` 요청을 넣어 egui 의 키보드·접근성 클릭과 같은 경로(`FAKE_PRIMARY_CLICKED`)로 고르게 합니다. 항목은 `ui_menu::item`·편집기 항목이 `register_choice` 로 등록합니다(하위 메뉴 트리거와 비활성 항목은 제외).

## 검사

- UI `ui_menu::tests::우클릭_메뉴는_macos에서_보조_버튼을_누를_때_열고_다른_os에서는_놓을_때_연다`, `macos에서_누름으로_연_우클릭_메뉴는_누른_채_항목에서_놓으면_그_항목을_고르고_제자리에서_놓으면_고르지_않는다`(둘 다 수정 전 FAILED)
- 실제 App `domains::git::context_menu_tests::실제_app_우클릭_메뉴는_…`(수정 전 FAILED: `tab: the press did not open its menu`)
- 앱 통합 `terminal-host` `terminal_menu는_…_누른_채_항목에서_놓으면_그_항목을_고른다`, UI `editor-context-menu-widget` `누름으로_연_편집기_메뉴는_…`

## 리뷰 반영: 빠져 있던 편집기 고정 줄 메뉴

### 증상

편집기 고정 줄(sticky scroll) 메뉴는 위 해결에서 빠져 egui 기본 `Response::context_menu` 로 남아 있었습니다(`editor-sticky-scroll.rs`). macOS 에서 고정 줄을 보조 버튼으로 누르면 고정 줄 메뉴 대신 편집기 본문 메뉴가 열리고 커서가 고정 줄에 가려진 본문 줄로 옮겨졌으며(Mac·Windows 모두), 놓을 때에야 고정 줄 메뉴가 본문 메뉴를 밀어내고 열렸습니다. 고정 줄 메뉴는 메뉴 밖 누름이 아니라 놓을 때(클릭) 닫혔습니다.

### 원인

- 고정 줄 메뉴가 egui `Popup::context_menu`(놓기의 `secondary_clicked()`, `CloseOnClick`)를 그대로 썼습니다.
- 편집기 본문 메뉴의 여는 판정(`editor-context-menu-widget.rs` `open`)은 본문 응답의 `contains_pointer()` 와 `EditorGeometry::context_menu_byte_at` 을 봅니다. egui 의 `contains_pointer` 는 같은 층에서 포인터를 덮는 모든 위젯에 참이라(`vendor/egui-input/src/hit_test.rs` 166-170) 고정 줄 위에서도 본문이 참이었고, `context_menu_byte_at` 은 고정 줄 아래 가려진 줄의 byte 를 돌려줬습니다.

### 원본

Monaco `contextmenu.js` 83-85: 대상이 overlay widget(고정 줄 위젯은 `addOverlayWidget`)이면 본문 메뉴를 열지 않고 돌아갑니다. 고정 줄 메뉴는 `StickyScrollController` 가 같은 `contextmenu` 이벤트로 `MenuId.StickyScrollContext` 를 엽니다(브라우저 시점: macOS 누름).

### 해결

- `ui_menu::context_popup(response)`: 공용 `context_menu` 의 여는·닫는 판정을 함수로 떼어 고정 줄 메뉴와 함께 씁니다. 고정 줄 메뉴는 이것과 `show_context`, 항목 `register_choice` 로 바뀌었고 모양(egui 기본 메뉴와 체크 상자)은 그대로입니다.
- `EditorGeometry::sticky_rect`(고정 줄이 보일 때 그 영역): `context_menu_byte_at` 이 그 안에서 `None` 을 돌려 본문 메뉴가 열리지 않고 커서도 옮겨지지 않습니다(`excluded` 영역과 같은 처리).

### 검사

- UI `editor-context-menu-widget` `고정_줄_우클릭은_macos에서_누를_때_다른_os에서_놓을_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로다`(수정 전 FAILED 7건: Mac 누름 뒤 고정 줄 메뉴 없음, Mac·Windows 누름·누른 채 두 단계 모두 본문 메뉴 열림, Mac·Windows 선택이 byte 48 로 옮겨짐), `고정_줄_메뉴는_메뉴_밖_누름에_놓기_전에_닫고_누른_채_항목에서_놓으면_토글을_한번_요청한다`(수정 전 FAILED: 메뉴 밖 누름 뒤에도 열림)
- 실제 App `domains::editor::editor_context_menu_release_tests::실제_app_고정_줄_우클릭은_누를_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로이며_누른_채_항목에서_놓으면_고정_줄을_끈다`(수정 뒤 작성, 통과)
