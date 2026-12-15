# 편집기 컨텍스트 메뉴가 제자리 우클릭의 놓기에서 닫힘 (user-12)

## 증상

2026-12-15 병합 개발 빌드에서 편집기의 빈 부분(글자가 없는 곳)을 마우스를 움직이지 않고 우클릭하면 컨텍스트 메뉴가 열리자마자 닫혔습니다. 우클릭 직후 마우스를 움직이면 닫히지 않았습니다(사용자 보고 user-12).

## 재현 (결정적)

UI 하네스 `native/taide-native-ui/tests/editor-context-menu-widget.rs` 의 `제자리_우클릭의_놓기는_빈_부분과_줄_끝_오른쪽과_글자_위의_메뉴를_닫지_않는다`:

- 위치 3곳(마지막 줄 아래 빈 부분, 첫 줄 끝 오른쪽, 글자 위) × 표시 배율 2개(1, 2) × 서브픽셀 오프셋 5개(0, 0.2, 0.4, 0.6, 0.8) × 놓는 시점 3가지(누름과 같은 프레임, 다음 프레임, 3프레임 뒤)
- 보조 버튼 누름 → 같은 자리에서 놓음 → 4프레임 동안 메뉴가 열려 있는지 봄

수정 전 실행 결과: 90개 경우 중 28개가 놓은 다음 프레임에 닫혔습니다. 빈 부분과 줄 끝 오른쪽(메뉴가 포인터 위·왼쪽으로 뒤집혀 놓이는 곳)이 대부분이고, 글자 위는 포인터가 픽셀 경계 뒤쪽에 있을 때만 닫혔습니다. 같은 프레임에 누름과 놓음이 오는 경우는 닫히지 않았습니다. 터미널 메뉴도 같은 입력(위치 3곳 × 배율 2개 × 오프셋 5개, 다음 프레임 놓기)으로 30개 경우 중 14개가 닫혔습니다(`tests/terminal-host.rs` `terminal_menu는_제자리_우클릭의_놓기로_닫히지_않고_escape로_닫히며_항목은_아이콘_없이_같은_왼쪽에서_시작한다`).

## 원인

- 편집기 메뉴는 보조 버튼 **누름** 프레임에 열립니다(`editor-context-menu-widget.rs` `open`, `button_pressed(Secondary)`). 원본 Monaco 도 macOS 에서 누름에 오는 `contextmenu` 이벤트로 엽니다.
- 메뉴 popup 은 egui `PopupCloseBehavior::CloseOnClickOutside` 였습니다. egui 는 `was_open_last_frame && pointer.any_click() && clicked_elsewhere()` 이면 닫습니다(`vendor/egui-input/src/containers/popup.rs` 617-626).
- 제자리 우클릭의 놓기는 움직임이 없으므로 egui 에서 "클릭"입니다(`any_click`). 이 프레임에는 메뉴가 이미 지난 프레임부터 열려 있으므로 닫힘 판정이 적용됩니다.
- 메뉴는 포인터 자리를 꼭짓점으로 놓이고(`at_position(anchor)`), egui 가 영역 위치를 픽셀로 반올림합니다(`area.rs` `round_area_position`). 메뉴가 화면 아래·오른쪽에 닿아 위·왼쪽으로 뒤집히면 경계가 `포인터 - 메뉴 크기`를 반올림한 값 + 크기가 되어 포인터보다 최대 반 픽셀 앞에 놓입니다. 그러면 포인터가 메뉴 밖이 되어 `clicked_elsewhere` 가 참이 되고 메뉴가 닫힙니다. 빈 부분은 대개 편집기 아래쪽이라 메뉴가 뒤집히므로 사용자가 빈 부분에서만 봤습니다.
- 마우스를 움직이면 놓기가 끌기가 되어 `any_click` 이 거짓이므로 닫히지 않았습니다. 사용자 설명과 일치합니다.

## 원본 근거

- `node_modules/monaco-editor/esm/vs/editor/contrib/contextmenu/browser/contextmenu.js` 71-118: 글자(`CONTENT_TEXT`)와 빈 부분(`CONTENT_EMPTY`) 모두 같은 경로로 열고, 선택 밖이면 캐럿을 그 자리로 옮기고, 마우스 이벤트 자리에 메뉴를 놓습니다.
- `node_modules/monaco-editor/esm/vs/platform/contextview/browser/contextMenuHandler.js` 75-92: 메뉴는 창의 `mousedown`(누름)이 메뉴 밖일 때 닫고, 오른쪽 버튼 누름은 무시합니다. 놓기(`mouseup`)는 닫지 않습니다. blur 와 Escape(메뉴 `onDidCancel`)도 닫습니다.

## 해결

- 공용 `ui-menu.rs` 에 `OpeningPress` 를 두었습니다. 누름으로 연 메뉴는 그 누름이 놓일 때까지 `IgnoreClicks` 로 그리고, 보조 버튼이 올라간 패스가 끝나면 `CloseOnClickOutside` 로 돌아갑니다.
- 편집기 메뉴(`editor-context-menu-widget.rs`)는 포인터로 열 때 `OpeningPress::pressed()` 를 상태에 두고, 터미널 메뉴(`terminal_surface.rs`)도 같은 값을 `MenuSnapshot` 에 둡니다.
- 메뉴 밖 누름·Escape·항목 선택으로 닫히는 동작과, 열린 채 다른 자리를 우클릭하면 그 자리에 다시 여는 동작은 그대로입니다.

## 검증

QA 문서 `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md` 의 실패 → 통과 기록과 명령을 봅니다.

## 남은 위험

- 보조 버튼 놓기 이벤트가 끝내 오지 않으면(창 밖에서 놓아 OS 가 놓기를 전달하지 않는 경우) 그 메뉴는 다음 보조 버튼 놓기까지 메뉴 밖 클릭으로 닫히지 않습니다. 메뉴 밖 누름 가운데 편집기 본문 클릭(선택 변경 또는 주 버튼 클릭), Escape, 창 포커스 잃음은 그대로 닫습니다.
- 원본은 메뉴 밖 **누름**에서 닫고 native 는 egui 의 메뉴 밖 **클릭**(놓기)에서 닫습니다. 메뉴 밖을 눌러 끌고 놓으면 native 는 열린 채로 둡니다. 이번 결함 밖의 기존 차이로 QA 에 적었습니다.
- 실기 확인(편집기 빈 부분과 글자 위의 제자리 우클릭, Retina 화면)은 메인이 병합 뒤 합니다.
