# 2026-12-16 native 우클릭 메뉴가 메뉴 밖 누름이 아니라 클릭(놓기)에 닫히던 결함

- lane: fix-desktop-16 menus 묶음(m16-press-outside)
- QA: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md`

## 증상

우클릭 메뉴가 열린 채 메뉴 밖을 누르고 있으면 메뉴가 남아 있다가, 버튼을 놓을 때 닫혔습니다. 메뉴 안의 빈 여백(테두리 안쪽 4px, 구분선)이나 비활성 항목을 클릭해도 공용 메뉴가 닫혔습니다.

## 원인

- 공용 `ui_menu::context_menu`(탭, 탭 막대, rail 프로젝트·그룹, 탐색기 행·빈 영역)와 Git 패널 행·Git 그래프 행 메뉴는 egui `Popup` 의 기본 닫기(`PopupCloseBehavior::CloseOnClick`, 메뉴 안팎의 **클릭**)를 그대로 썼습니다. egui 는 `pointer.any_click()`(놓기에서 생기는 클릭)으로만 닫습니다(`vendor/egui-input/src/containers/popup.rs` 617-626, 하위 메뉴는 `containers/menu.rs` 540-569).
- 편집기·터미널 메뉴는 `OpeningPress`(fix-desktop-12)로 여는 누름의 놓기만 무시하고 그 밖에는 `CloseOnClickOutside`(메뉴 밖 클릭)로 닫았습니다.

## 원본

- Radix `DismissableLayer` `usePointerDownOutside`: 문서의 `pointerdown`(버튼 무관)이 메뉴 밖이면 바로 닫습니다(`node_modules/@radix-ui/react-dismissable-layer/dist/index.mjs` 240-279, 메뉴는 `deferPointerDownOutside` 를 넘기지 않아 기본값 false). 메뉴 안 누름은 닫지 않습니다.
- Monaco `contextMenuHandler.js` 75-92: 창의 `mousedown` 이 메뉴 밖이면 닫습니다(오른쪽 버튼은 새 메뉴를 열 것이라 그 경로에서는 넘기지만, 49-59 의 `blockMouse` 막과 blur 로 결국 닫히고 새 자리에 다시 엽니다).

## 해결

`ui-menu.rs` 에 `show_context` 를 두고 모든 우클릭 메뉴(공용 `context_menu`, Git 두 메뉴, 편집기, 터미널)가 그것으로 그립니다. 클릭으로는 닫지 않고(`IgnoreClicks`), 이번 pass 의 누름(`raw.events` 의 `PointerButton { pressed: true }`) 위치가 메뉴와 열린 하위 메뉴 층(`layer_id_at`, `MenuState.open_item` 사슬) 밖이면 연 pass 를 빼고 닫습니다. 여는 누름의 놓기는 클릭이라 닫힘 조건이 아니므로 fix-desktop-12 의 결함(제자리 우클릭에 닫힘)은 다시 생기지 않습니다.

## 검사

- UI `ui_menu::tests::우클릭_메뉴는_메뉴_밖을_누르면_놓기_전에_닫고_메뉴와_열린_하위_메뉴_안을_누르면_닫지_않는다`(수정 전 FAILED, 수정 뒤 통과)
- 실제 App `domains::git::context_menu_tests::실제_app_우클릭_메뉴는_…`(탭·탭 막대·rail·탐색기 행·빈 영역·편집기·Git 행·그래프 행)
- 앱 통합 `terminal-host` `terminal_menu는_메뉴_밖_누름에_놓기_전에_닫고_…`(수정 전 FAILED)
