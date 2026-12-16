# 2026-12-16 터미널 메뉴가 열린 채 다른 자리를 우클릭하면 그 자리에 다시 열리지 않던 결함

- lane: fix-desktop-16 menus 묶음(m16-reopen)
- QA: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md`

## 증상

터미널 메뉴가 열린 채 터미널의 다른 자리를 우클릭하면 메뉴가 닫히기만 하고 그 자리에 다시 열리지 않았습니다(fix-desktop-12 context-menu QA 5절).

## 원인

`terminal_surface.rs` 가 여는 누름(`menu_open`)을 `!menu_was_open` 일 때만 찾았고, `terminal_context_menu` 가 메뉴 상태(`MenuSnapshot`, 자리 포함)를 `view.menu.is_none()` 일 때만 만들었습니다. 열린 메뉴에서의 보조 누름은 새 메뉴가 되지 못하고, 놓기가 `CloseOnClickOutside` 의 메뉴 밖 클릭이 되어 닫혔습니다.

## 원본

Radix `ContextMenu`(`terminal-context-menu.tsx`)는 바깥 `pointerdown` 에 닫고 같은 우클릭의 `contextmenu` 로 그 자리에 다시 엽니다.

## 해결

여는 누름을 메뉴가 열려 있어도 찾고, 그 pass 에 메뉴 상태를 새 자리로 다시 만듭니다. 메뉴가 열려 있던 pass 의 입력은 이전처럼 터미널에 보내지 않습니다(`!menu_was_open` 조건을 입력 처리 쪽으로 옮김).

## 검사

앱 통합 `terminal-host` `terminal_menu는_메뉴_밖_누름에_놓기_전에_닫고_다른_자리_보조_누름에_그_자리로_다시_열고_누른_채_항목에서_놓으면_그_항목을_고른다`.
