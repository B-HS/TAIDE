# 2026-12-16 native lane fix-desktop-16 1/3: menus

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16` (브랜치 `lane/fix-desktop-16`, 시작 HEAD `13141dd0`, 시작 시 미커밋 변경 없음)
- 대상: m16-press-outside, m16-reopen, m16-open-timing(메인 채택 결정), m16-git-menu-icons, m16-unused-icons
- 출발점: `2026-12-15-native-lane-fix-desktop-12-context-menu.md` 4.4·5·9절, `docs/acknowledge/2026-12-15-native-menu-icons-removed.md`
- 버그 기록: `docs/bug/2026-12-16-native-menu-close-on-press-outside.md`, `docs/bug/2026-12-16-native-menu-open-on-press.md`, `docs/bug/2026-12-16-native-menu-terminal-reopen.md`

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| m16-press-outside | fixed | `UI/src/ui-menu.rs`(`show_context`, `close_on_press_outside`), `editor-context-menu-widget.rs`, `git-graph.rs`, `git-scm.rs`, `APP/src/terminal_surface.rs` | UI `ui_menu::tests::우클릭_메뉴는_메뉴_밖을_누르면_놓기_전에_닫고_메뉴와_열린_하위_메뉴_안을_누르면_닫지_않는다`, 실제 App `domains::git::context_menu_tests::실제_app_우클릭_메뉴는_macos에서_누를_때_그_자리에_열고_다른_대상_누름에_옮겨_열고_메뉴_밖_누름에_놓기_전에_닫는다`, `terminal-host` `terminal_menu는_메뉴_밖_누름에_놓기_전에_닫고_다른_자리_보조_누름에_그_자리로_다시_열고_누른_채_항목에서_놓으면_그_항목을_고른다` |
| m16-reopen | fixed(터미널만 결함, 나머지 6종은 결함 없음을 같은 검사로 확인) | `APP/src/terminal_surface.rs` | 위 실제 App 검사(편집기→탐색기 빈 영역→탐색기 행→rail→탭 막대→탭, Git 그래프 행→다른 그래프 행→Git 행→다른 Git 행), UI `우클릭_메뉴가_열린_채_다른_대상이나_같은_대상의_다른_자리를_보조_누름하면_앞_메뉴를_닫고_그_자리에_새_메뉴를_연다`, 위 `terminal-host` 검사 |
| m16-open-timing | fixed(macOS. 다른 OS 는 기존 시점 유지, 5절. 리뷰 반영으로 빠져 있던 편집기 고정 줄 메뉴까지, 12절) | `ui-menu.rs`(`opens_on_press`, `context_requested`, `context_popup`, `OpeningPress`, `register_choice`), `explorer.rs`, `git-graph.rs`, `git-scm.rs`, `editor-context-menu-widget.rs`, `terminal_surface.rs`, 리뷰 반영 `editor-sticky-scroll.rs`·`editor-geometry.rs`(`sticky_rect`)·`editor_surface.rs` | UI `우클릭_메뉴는_macos에서_보조_버튼을_누를_때_열고_다른_os에서는_놓을_때_연다`, `macos에서_누름으로_연_우클릭_메뉴는_누른_채_항목에서_놓으면_그_항목을_고르고_제자리에서_놓으면_고르지_않는다`, UI `editor-context-menu-widget` `누름으로_연_편집기_메뉴는_누른_채_항목에서_놓으면_그_명령을_고르고_제자리_놓기는_고르지_않는다`, 위 실제 App·`terminal-host` 검사, 리뷰 반영 UI `고정_줄_우클릭은_…`·`고정_줄_메뉴는_…`, 실제 App `editor_context_menu_release_tests::실제_app_고정_줄_우클릭은_…` |
| m16-git-menu-icons | fixed(검사 추가) | 새 검사 파일 `APP/src/application-git-context-menu-tests.rs` | 위 실제 App 검사의 `assert_items_without_icons`(Git 그래프 행 메뉴 2회, Git 패널 행 메뉴 2회) |
| m16-unused-icons | partial(코드 정리 완료, SVG 17개 삭제는 메인 몫) | `UI/src/lucide-icons.rs`, `lucide-icons-tests.rs`, `UI/tests/workbench.rs` | UI `lucide_icons::tests` 3건, `workbench` 89건 통과 |

`APP` = `native/taide-native-app`, `UI` = `native/taide-native-ui`.

## 2. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1142 통과(lib 560) | 38 바이너리 1147 통과(lib 564, `editor-context-menu-widget` 17→18) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 338 통과, 1076 제외 | 10절 |
| `terminal-host` `terminal_menu` | `cargo test --quiet … --test terminal-host -- terminal_menu --test-threads=2` | 17 통과 + 새 검사 1 FAILED | 18 통과 |

## 3. 원본 근거

| 동작 | 원본 |
| --- | --- |
| 메뉴 밖 **누름**(버튼 무관)에 닫고 메뉴 안 누름은 닫지 않음 | Radix `DismissableLayer` `usePointerDownOutside`(`node_modules/@radix-ui/react-dismissable-layer/dist/index.mjs` 240-279, 메뉴는 `deferPointerDownOutside` 를 쓰지 않아 `pointerdown` 에서 바로 닫음), Monaco `contextMenuHandler.js` 75-92(창 `mousedown`) |
| 열린 채 다른 자리 우클릭 → 앞 메뉴를 닫고 그 자리의 메뉴를 그 자리에 엶 | Radix: 바깥 `pointerdown` 으로 닫고 같은 우클릭의 `contextmenu` 로 다시 엶(`react-context-menu/dist/index.mjs` 92-96 `handleOpen` 이 그 점으로 `setPoint`). Monaco `contextMenuHandler.js` 49-59 |
| macOS 는 보조 버튼을 누를 때 엶, Windows 는 놓을 때 | 브라우저 `contextmenu` 이벤트 시점(메인 채택 결정). 원본 메뉴는 모두 `onContextMenu` 로 엶(Radix `ContextMenuTrigger`, Monaco `contextmenu.js`) |
| 누른 채 항목 위로 옮기면 그 항목이 강조되고, 놓으면 그 항목을 고름 | Radix `MenuItem`: `onPointerMove` 로 포커스, `onPointerUp` 에서 그 항목에서 누르지 않은 포인터면 `click()`(`react-menu/dist/index.mjs` 377-404). Monaco `menu.js` 322-360: 렌더 100ms 뒤부터 `mouseup` 으로 실행 |
| 제자리 놓기는 고르지 않음 | Radix `ContextMenuContent` 는 `side: "right", sideOffset: 2`(`react-context-menu` 134-136)라 포인터가 메뉴 밖. native 메뉴는 포인터를 꼭짓점으로 놓이고 항목은 테두리 1px·안쪽 여백 4px 안이라 제자리 놓기가 항목에 닿지 않음 |

## 4. 구현

### 4.1 공용 `ui-menu.rs`

- `opens_on_press(ctx)`: `ctx.os().is_mac()`(코드베이스의 기존 OS 판정 방식, 검사는 `set_os` 로 바꿈).
- `context_requested(response)`: macOS 면 이번 pass 의 보조 버튼 누름이 그 응답에서 시작됐는지(`button_pressed(Secondary)` + `contains_pointer` + `is_pointer_button_down_on() || secondary_clicked()`), 아니면 `secondary_clicked()`. 처음에는 `hovered()` 로 판정했는데 실제 App 탭에서 누름이 즉시 끌기 위젯으로 넘어가 `hovered` 가 거짓이 되어 열리지 않았습니다(실제 App 검사의 첫 실행이 잡음). 누름이 내려간 위젯(`is_pointer_button_down_on`)으로 판정을 바꿨습니다. 탭 끌기는 주 버튼만 시작하므로(`tab-drag.rs` 389-401) 보조 버튼 끌기가 탭을 옮기지 않습니다.
- `context_menu`: `context_requested` 로 열고 `show_context` 로 그립니다(탭, 탭 막대 빈 곳·+ 버튼 우클릭, rail 프로젝트·그룹, 탐색기 행·빈 영역).
- `show_context(popup, is_opening, add)`: 모든 우클릭 메뉴(공용, Git 행·그래프 행, 편집기, 터미널, 리뷰 반영 뒤 편집기 고정 줄. 12절)가 이것으로 그립니다. 처음 작성 때는 고정 줄 메뉴(`editor-sticky-scroll.rs`, egui 기본 `context_menu`)가 빠져 있어 이 문장이 사실이 아니었습니다(리뷰 지적). `IgnoreClicks` 로 egui 의 클릭 닫기를 끄고, 이번 pass 의 누름 위치가 메뉴 층과 `MenuState.open_item` 사슬의 하위 메뉴 층(`layer_id_at`) 밖이면 연 pass 를 빼고 `Popup::close_id` 합니다. 여는 누름(`OpeningPress`, 이제 모듈 안 타입)은 viewport 하나의 열린 메뉴 상태(`OpenContextMenu`, egui 가 viewport 마다 팝업 하나만 열어 둠)에 둡니다. 누르고 있는 동안 포인터가 움직이면 아래 항목에 포커스를 주고(Radix `onPointerMove`), 놓기가 항목 위면 그 항목에 AccessKit `Click` 요청을 이번 pass 입력에 넣어 egui 의 키보드·접근성 클릭과 같은 경로로 `clicked()` 가 참이 되게 하고 그린 뒤 그 요청을 지웁니다. 항목은 `ui_menu::item`(하위 메뉴 트리거 제외)과 편집기 항목이 `register_choice` 로 등록합니다(비활성 제외).
- fix-desktop-12 의 `OpeningPress` 의미(여는 누름의 놓기는 메뉴 밖 클릭이 아님)는 클릭으로 닫지 않으므로 그대로 성립합니다. 기존 검사 `누름에_연_메뉴는_그_누름의_놓기를_메뉴_밖_클릭으로_보지_않고_그_뒤의_메뉴_밖_클릭에는_닫힌다` 는 `close_behavior()` 대신 공용 상태의 `OpeningPress` 를 단언하도록 바꿨고(단언 수는 같음), 원인 대조 검사 `누름_대기_없이_연_메뉴는_…` 는 egui `CloseOnClickOutside` 를 직접 써서 그대로 egui 동작을 기록합니다.

### 4.2 메뉴별

| 메뉴 | 여는 시점(macOS) | 바뀐 점 |
| --- | --- | --- |
| 편집기 본문·peek | 누름(기존) | `show_context` 사용, 항목 `register_choice`, 상태의 `opening_press` 삭제 |
| 터미널 | 누름(기존) | `show_context` 사용, `MenuSnapshot.opening_press` 삭제, 열린 메뉴에서의 보조 누름도 여는 누름으로 찾고 그 자리로 상태를 다시 만듦(m16-reopen). 메뉴가 열려 있던 pass 의 입력은 이전처럼 터미널에 보내지 않음 |
| 탐색기 행·빈 영역 | 놓기 → 누름 | 행 단독 선택·빈 영역 선택 해제도 `context_requested` 로 같은 pass 에 |
| 탭·탭 막대·rail 프로젝트·그룹 | 놓기 → 누름 | 공용 `context_menu` |
| Git 패널 행 | 놓기 → 누름 | `is_menu_requested`(행·이름·동작 버튼) `context_requested`, `show_context` |
| Git 그래프 행 | 놓기 → 누름 | `context_requested`, `show_context` |
| 편집기 고정 줄(설정 토글 한 항목, 리뷰 반영) | 놓기 → 누름 | `context_popup`·`show_context`, 항목 `register_choice`. 고정 줄 위 보조 누름은 편집기 본문 메뉴를 열지 않고 커서도 옮기지 않음(12절) |

macOS 에서 누를 때, 다른 OS 에서 놓을 때 여는 판정은 `context_requested` 한 곳에만 있습니다(탐색기·탭·rail·Git 행·그래프 행·고정 줄. 앞의 `secondary_clicked()` 복사본을 바꿈). 편집기 본문·peek 와 터미널은 이 묶음 전부터 모든 OS 에서 누를 때 여는 자기 판정(`editor-context-menu-widget.rs` `open` 의 `pointer_open`, 터미널 `terminal_surface.rs`)을 그대로 씁니다(5절 첫 항목).

### 4.3 m16-unused-icons

제품 코드(검사 제외)의 `Lucide::` 사용을 `rg -o "Lucide::[A-Za-z0-9]+" … --glob "!*tests*" --glob "!lucide-icons.rs"` 로 다시 셌습니다. 쓰이는 variant 는 19종(ChevronLeft, ChevronRight, Clock, ExternalLink, FileQuestion, FileText, FileWarning, FolderOpen, Pin, Search, Settings, SquareTerminal, TableProperties, Terminal, TriangleAlert, Type, X, ZoomIn, ZoomOut)이고, fix-desktop-12 4.4절의 27종(AppWindow, ArrowLeftToLine, ClipboardPaste, Columns2, Copy, Eraser, FileDiff, FilePlus, FolderInput, FolderPlus, FolderTree, GitCompare, Globe, History, PanelBottom, PanelLeft, PanelRight, PanelTop, Pencil, PinOff, RotateCcw, Scissors, Sparkles, SquareDashedMousePointer, Tag, Tags, Trash2)은 제품 코드에 없어 variant·`include_bytes!`·`ALL` 항목을 지웠습니다(47 → 20). 검사 쪽 참조: `lucide_icons::tests` 의 캐시 검사가 쓰던 `Scissors` 를 `Search` 로, `tests/workbench.rs` 의 `FilePlus` 아이콘 단언을 지우고 `Terminal` 만 남겼습니다(같은 검사의 `assert_menu_items_without_icons` 가 두 항목 글자 앞 mesh 를 이미 단언). `Music` 은 제품 코드에서 쓰이지 않지만 이번 27종(메뉴 아이콘 제거로 쓰이지 않게 된 것) 밖이라 남기고 보고합니다(7절).

지울 SVG(다른 `include_bytes!` 없음, `rg --type rust "icons/<이름>.svg"` 로 확인, `lucide-icons.rs` 에서 참조 삭제 완료): `native/taide-native-app/resources/icons/` 의 `arrow-left-to-line.svg`, `clipboard-paste.svg`, `columns-2.svg`, `eraser.svg`, `file-plus.svg`, `folder-plus.svg`, `git-compare.svg`, `panel-bottom.svg`, `panel-left.svg`, `panel-right.svg`, `panel-top.svg`, `pin-off.svg`, `rotate-ccw.svg`, `scissors.svg`, `square-dashed-mouse-pointer.svg`, `tag.svg`, `tags.svg`. 남길 파일: `keybindings/rotate-ccw.svg`(icons.rs), `themes/copy.svg`·`themes/pencil.svg`(icons.rs), `icons/folder-tree.svg`·`folder-input.svg`·`trash-2.svg`·`sparkles.svg`·`history.svg`(navigation-icons.rs), `icons/file-diff.svg`·`problems/globe.svg`·`project-icons/app-window.svg`(glyph-icons.rs). 생성 기록 스크립트 `docs/utils/2026-11-30-lucide-menu-icons.mjs` 가 지울 이름을 목록으로 갖고 있습니다(실행 코드가 아니라 기록이라 고치지 않음).

## 5. 원본과 다르게 둔 점

- 다른 OS 의 여는 시점: 메인 채택 결정대로 Windows·Linux 는 기존 시점(탐색기·탭·rail·Git·편집기 고정 줄은 놓을 때, 편집기 본문·터미널은 누를 때)을 둡니다. 원본(브라우저)은 Windows 에서 모든 메뉴가 놓을 때(`contextmenu` 가 mouseup), Linux 는 브라우저마다 다릅니다.
- Monaco 편집기 메뉴의 100ms 지연: Monaco 는 렌더 100ms 안의 `mouseup` 을 무시합니다(`menu.js` 322-360). native 는 모든 메뉴에 Radix 규칙(지연 없음)을 씁니다. 제자리 놓기는 항목에 닿지 않으므로(3절 마지막 행) 차이는 100ms 안에 항목까지 끌어 놓는 경우뿐입니다.
- 드롭다운 메뉴(rail `+`, 탭 막대 `+`, 검색 기록 등 `ui_menu::dropdown`)는 이번 묶음 밖이라 egui 의 클릭 닫기와 놓을 때 열기를 그대로 둡니다. 원본 Radix `DropdownMenuTrigger` 는 주 버튼을 누를 때 열고 바깥 누름에 닫습니다.
- 누른 채 메뉴 안의 다른 항목에서 시작한 누름을 다른 항목에서 놓는 경우(Radix 는 놓은 항목을 고름)는 고치지 않았습니다. 이번 결정은 여는 누름의 놓기입니다.
- 사용자 결정(2026-12-15)으로 메뉴 항목 아이콘은 원본과 달리 모두 없습니다.

## 6. 실패 검사 → 통과 기록

| 검사 | 수정 전 | 수정 후 |
| --- | --- | --- |
| UI `우클릭_메뉴는_macos에서_보조_버튼을_누를_때_열고_다른_os에서는_놓을_때_연다` | FAILED `Mac: open after the press, left: false, right: true` | 통과 |
| UI `우클릭_메뉴는_메뉴_밖을_누르면_놓기_전에_닫고_메뉴와_열린_하위_메뉴_안을_누르면_닫지_않는다` | FAILED `Mac, Primary: a press inside the menu frame closed it`(egui `CloseOnClick` 이 메뉴 안 여백 클릭에 닫음) | 통과 |
| UI `우클릭_메뉴가_열린_채_다른_대상이나_같은_대상의_다른_자리를_…` | FAILED `Mac, another target: the previous menu stayed open` | 통과 |
| UI `macos에서_누름으로_연_우클릭_메뉴는_누른_채_항목에서_놓으면_…` | FAILED `missing menu item Second`(누름에 열리지 않음) | 통과 |
| 실제 App `실제_app_우클릭_메뉴는_macos에서_누를_때_…` | FAILED `tab: the press did not open its menu: []`(첫 대상에서 멈춤) | 1 통과(약 1.8초) |
| `terminal-host` `terminal_menu는_메뉴_밖_누름에_놓기_전에_닫고_…` | FAILED `Primary: the press outside the menu did not close it before the release` | 통과(`terminal_menu` 18 통과) |
| UI `editor-context-menu-widget` `누름으로_연_편집기_메뉴는_…` | 수정 뒤 작성(공용 경로의 수정 전 실패는 위 UI 검사가 확인) | 통과 |

실제 App 검사는 수정 전 첫 대상(탭)에서 멈춰 메뉴 7종 각각의 수정 전 실패를 따로 남기지 못했습니다. 메뉴별 수정 전 동작은 코드로 확인했습니다: 탐색기·탭·rail·Git 은 `secondary_clicked()` 로 놓을 때 열고 egui `CloseOnClick` 으로 놓을 때 닫음, 편집기·터미널은 `CloseOnClickOutside` 로 놓을 때 닫음, 터미널은 `!menu_was_open` 조건으로 다시 열지 않음(`terminal-host` 수정 전 FAILED 가 닫힘 시점을 확인). 제품 코드를 임시로 되돌리지 않는 lane 규칙 때문에 메뉴별 수정 전 실행은 하지 않았습니다.

실제 App 검사 작성 중 두 번 고친 점: (1) 대상 순서를 메뉴가 다음 대상을 덮지 않게(메뉴는 누른 점의 오른쪽 아래로 열림) 편집기 → 탐색기 빈 영역 → 탐색기 행 → rail → 탭 막대 → 탭, Git 은 아래 그래프 행부터로 바꿈(첫 순서에서는 탭 메뉴가 탭 막대 빈 곳을 덮어 그 누름이 메뉴 안 누름이 됨). (2) 편집기 문서가 비동기로 열리므로 편집기 글자가 그려질 때까지 기다린 뒤 누름(관찰이 끝나길 기다림).

## 6.1 바꾼 파일과 사유

| 파일 | 사유 |
| --- | --- |
| `UI/src/ui-menu.rs`, `ui-menu-tests.rs` | 공용 판정·닫기·놓아 고르기, 새 검사 4건과 기존 `OpeningPress` 검사 2건의 API 갱신 |
| `UI/src/explorer.rs`, `git-graph.rs`, `git-scm.rs` | 우클릭 메뉴를 여닫는 코드만(`secondary_clicked` → `context_requested`, `show` → `show_context`) |
| `UI/src/editor-context-menu-widget.rs`, `APP/src/terminal_surface.rs` | 같은 공용 경로 사용, 터미널 다시 열기 |
| `UI/src/lucide-icons.rs`, `lucide-icons-tests.rs`, `UI/tests/workbench.rs` | m16-unused-icons |
| `UI/tests/editor-context-menu-widget.rs`, `APP/tests/terminal-host.rs` | 새 검사 각 1건 |
| `APP/src/application-git-context-menu-tests.rs`(새 파일), `APP/src/domains/git.rs` | 새 실제 App 검사와 그 선언 3줄(`#[cfg]`·`#[path]`·`mod`, 알파벳 순). fix-desktop-11 이 고치는 `application-git-graph-tests.rs`·`application-git-changes-tests.rs` 는 건드리지 않음 |

| 리뷰 반영(12절): `UI/src/editor-sticky-scroll.rs`, `UI/src/ui-menu.rs`(`context_popup`) | 고정 줄 메뉴를 공용 경로로 |
| 리뷰 반영(12절): `UI/src/editor-geometry.rs`(`sticky_rect`), `UI/src/editor_surface.rs`(한 줄, 이미 계산한 `sticky_rect` 를 geometry 에 넣음) | 고정 줄 위 보조 누름이 본문 메뉴를 열지 않게. 편집기 surface 는 이 lane 목록 밖의 큰 공용 파일이라 한 줄만 바꿈 |
| 리뷰 반영(12절): `UI/tests/editor-context-menu-widget.rs`(Fixture `presentation` 필드, 새 검사 2), `APP/src/application-editor-context-menu-release-tests.rs`(새 실제 App 검사 1) | 실패 검사와 실제 App 경로 검사 |

`toast.rs`, 버튼 정렬, 안내 화면, 스크롤 막대, AI 경로 파일은 건드리지 않았습니다.

## 7. 보고(범위 밖)

- `Lucide::Music` 은 제품 코드에서 쓰이지 않습니다(이번 27종 밖, 메뉴 아이콘 제거와 무관). 지우려면 `resources/icons/music.svg` 의 다른 참조를 확인해야 합니다.

## 8. 사용자 실기 항목(메인이 병합 뒤 확인)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 탭, 탭 막대 빈 곳, rail 프로젝트, 탐색기 행·빈 영역, Git 변경 행, Git 그래프 행에서 보조 버튼을 누르고 아직 놓지 않음 | 누르는 순간 그 자리에 메뉴가 열림(탐색기 행·Git 행은 그 행이 선택됨) | 3절 3행 |
| 위에서 놓지 않고 메뉴 항목 위로 옮김 | 포인터 아래 항목이 강조됨 | Radix `onPointerMove` |
| 그 항목 위에서 놓음 | 그 항목이 실행되고 메뉴가 닫힘. 제자리에서 놓으면 메뉴가 남음 | Radix `onPointerUp` |
| 메뉴가 열린 채 메뉴 밖(다른 패널, 편집기 본문, 상태바)을 누르고 놓지 않음 | 누르는 순간 닫힘 | 3절 1행 |
| 메뉴 안 빈 여백·구분선·비활성 항목 클릭 | 닫히지 않음 | Radix |
| 메뉴가 열린 채 다른 대상(예: 다른 탭, 탐색기 다른 행, 터미널의 다른 자리)을 우클릭 | 앞 메뉴가 닫히고 그 대상의 메뉴가 누른 자리에 열림 | 3절 2행 |
| Windows·Linux 빌드에서 같은 메뉴 | 기존 시점 유지(5절) | 메인 채택 결정 |
| 메뉴 항목 | 아이콘 없이 모든 글자가 같은 왼쪽에서 시작(Git 두 메뉴 포함) | 결정 문서 3절 |
| 긴 파일을 스크롤해 편집기 위에 고정 줄이 보일 때 고정 줄을 보조 버튼으로 누르고 놓지 않음(리뷰 반영) | 누르는 순간 고정 줄 메뉴(설정 토글 한 항목)만 열림. 편집기 본문 메뉴는 열리지 않고 커서도 그대로. 누른 채 항목에서 놓으면 고정 줄이 꺼짐 | 12절 |

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| rail 그룹 메뉴의 누름 열기·밖 누름·다시 열기 실제 App 검사 | 프로젝트 그룹이 있는 rail | 공용 `context_menu` 를 그대로 쓰는 rail 프로젝트 메뉴가 같은 실제 App 검사에 있음 | 낮음 | 그룹 헤더 우클릭 경로를 바꿀 때 |
| 탭 막대 `+` 버튼 우클릭 메뉴 | `+` 버튼 우클릭 | 탭 막대 빈 곳과 같은 `context_menu`·`tab_bar_menu` | 낮음 | 같음 |
| Windows·Linux 실제 App 의 편집기·터미널·탐색기·탭 시점 | `set_os(Windows)` | 공용 판정은 UI 검사가 3개 OS 로, 실제 App 은 Git 그래프 행 2개로 확인 | 낮음 | 다른 OS 배포 전 |
| 진짜 창에서의 누른 채 끌어 고르기 | 실기 | GUI 실행 금지 | 중간: 합성 입력과 실제 포인터 이벤트 순서가 다를 수 있음 | 8절 실기 |
| 고정 줄 메뉴의 Windows 실제 App 과 peek 편집기 고정 줄(리뷰 반영) | `set_os(Windows)` 실제 App, 참조 peek 안 고정 줄 | UI 검사가 Mac·Windows 를 같은 surface + 본문 메뉴 경로로 보고, 실제 App 은 macOS 본문 편집기 하나로 확인. peek 도 같은 `EditorGeometry`·`context_menu_byte_at` 을 씀 | 낮음 | 다른 OS 배포 전, peek 고정 줄을 바꿀 때 |

## 10. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16` 를 붙였습니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| `cargo check --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 0 | 경고는 vendored egui 의 기존 deprecated 1건뿐 |
| `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1147 통과, 실패 0(고치기 전 1142). snippet_·설치된_monaco 는 worktree 에 node_modules 가 없어 제외(메인 병합 게이트에서 실행) |
| `cargo clippy --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과 |
| `cargo check --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets` | 0 | vendored eframe·wry 기존 경고뿐 |
| `cargo check --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets --features inspection` | 0 | 같음 |
| `cargo clippy --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets -- -D warnings` | 0 | 통과 |
| `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- domains::git::context_menu_tests --test-threads=2` | 0 | 1 통과(새 실제 App 검사) |
| `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 0 | 339 통과, 1076 제외(고치기 전 338, 새 실제 App 검사 1건 추가) |
| `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --test terminal-host -- terminal_menu --test-threads=2` | 0 | 18 통과, 41 제외(고치기 전 17 통과 + 새 검사 FAILED) |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 0, 0 | 통과(`cargo fmt` 전 `--check -l` 로 이 lane 파일만 다름을 확인) |

remote-web wasm check 는 원격 삭제(2026-12-14 결정)로 적용하지 않았습니다. 사용자에게 보이는 새 문구가 없어(검사용 문자열만 추가) `string_audit` 는 따로 실행하지 않았습니다. 중간 실행 몇 번은 출력이 길어 `grep` 파이프로 걸렀는데(lane 규칙 위반), 위 표의 종료 코드는 파이프 없이 다시 실행한 결과입니다.

위 10절 표의 통과 수는 옛 기준(`13141dd0`)의 값입니다. 새 기준의 값은 11절에 있습니다.

## 11. 재시작 확인(2026-12-16 저녁, 새 기준 `ca8c5f62`)

메인이 worktree 를 최신 메인(`ca8c5f62`, ai-providers·fix-desktop-18 병합 포함) 위로 올린 뒤, 이 묶음의 제품 코드는 다시 구현하지 않고 완료 조건의 검증 명령만 다시 실행했습니다. 이때 worktree 에는 둘째 묶음 slot-drag 의 미커밋 변경(`project-drag.rs`, `project-drag-tests.rs`, `tests/workbench.rs` 의 자기 slot 검사)도 함께 있었고, 아래 결과는 그 변경을 포함한 상태의 값입니다. 실패 검사 → 통과 기록(6절)은 앞 작업자가 실행해 적은 것이라 다시 만들지 않았습니다(제품 코드를 되돌리지 않음).

중간에 끊긴 편집 확인: `git diff -G "eprintln|dbg!|println!|todo!|#\[ignore\]|#\[allow"` 결과 없음, 새 파일 `application-git-context-menu-tests.rs` 에도 없음. 고친 것: 버그 문서 `2026-12-16-native-menu-open-on-press.md` 의 해결 절이 `context_requested` 판정을 처음 안(`hovered`)으로 적고 있어 지금 코드(`ui-menu.rs` 112-121, `contains_pointer` + `is_pointer_button_down_on() || secondary_clicked()`)와 4.1절에 맞췄습니다.

m16-unused-icons 다시 확인: 지울 SVG 17개가 `native/taide-native-app/resources/icons/` 에 그대로 있고(`ls`), `rg --type rust "icons/(arrow-left-to-line|…|tags)\.svg" native crates` 결과 없음. 이름 검색(`rg -i` vendor·md 제외)에 걸린 것은 codicon JSON 의 글꼴 이름(`git-compare`, `layout-panel-left/right`)과 남길 `keybindings/rotate-ccw.svg`(`icons.rs` 136)뿐입니다.

| 명령(공통 `--locked --offline --target-dir …/targets/fix-desktop-16`) | 종료 코드 | 새 기준 결과 | 옛 기준과의 차이 |
| --- | --- | --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | vendored egui 기존 deprecated 경고 1건뿐 | 같음 |
| UI `cargo test --quiet --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1158 통과, 실패 0(lib 575) | +11: 기준에 더해진 UI lib 검사 11건(`git diff 13141dd0 ca8c5f62 -- native/taide-native-ui` 의 `+#[test]` 11, `-#[test]` 0: `button-audit-tests`·`error-boundary-tests`·`settings-sections-*-tests`). lib 564 + 11 = 575 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과 | 같음 |
| 앱 `cargo check --quiet --all-targets` | 0 | vendored eframe·egui·wry 기존 경고뿐 | 같음 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | 같음 | 같음 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과 | 같음 |
| UI·앱 `cargo fmt -- --check` | 0, 0 | 통과 | 같음 |
| 앱 `cargo build --quiet --example native-lsp-mock`(새 기준으로 mock 다시 빌드) | 0 | 성공 | - |
| 앱 `cargo test --quiet --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 0 | 340 통과, 1082 제외, 81.26초 | +1 통과: 기준에 더해진 `domains::git::commit_tests::실제_app_ai_커밋_메시지는_…`(이름의 `git` 필터에 걸림). 기준에 더해진 lib 검사는 7건(`application-ai-completion-tests` 2, `application-ai-edit-tests` 1, `application-git-commit-tests` 1, `application-settings-sections-tests` 2, `editor-ai-completion-tests` 1)이라 1415 → 1422, 제외 1076 → 1082 |
| 앱 `cargo test --quiet --test terminal-host -- terminal_menu --test-threads=2` | 0 | 18 통과, 41 제외 | 같음(기준에 `tests/` 변경 없음) |

새 실제 App 검사 `domains::git::context_menu_tests::실제_app_우클릭_메뉴는_…` 는 위 앱 lib 필터 안에서 통과했고 시간 초과·재실행은 없었습니다. slot-drag 묶음을 마친 뒤(분할선 색·초점 변경 포함) 같은 앱 lib 필터를 다시 돌려 341 통과, 1084 제외(78.50초, +1 은 이름에 `rail` 이 든 slot-drag 의 새 검사), UI 전체 1158 통과, UI·앱 clippy·fmt 종료 0 이었습니다(slot-drag QA 9절). 1절 판정은 그대로입니다(m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons partial: SVG 17개 삭제만 메인 몫).

## 12. 리뷰 반영(2026-12-16)

차단 항목은 없었고, 과대 판정 둘을 받았습니다.

### 12.1 과대 판정과 처리

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| "macOS 는 모든 메뉴를 누를 때 엽니다(`ui_menu::context_requested` 한 곳)", 4.1절 "모든 우클릭 메뉴가 `show_context` 로 그립니다"는 과장. 편집기 고정 줄 메뉴(`editor-sticky-scroll.rs` 541행, egui 기본 `context_menu`)가 빠짐 | 맞습니다. `rg "\.context_menu\(\|Popup::context_menu\("` 로 UI·앱 src 를 다시 훑어 egui 기본 경로가 남은 우클릭 메뉴는 고정 줄 하나뿐임을 확인했습니다(`ui-dialog.rs`·`toast.rs` 의 보조 버튼 처리는 메뉴가 아님). 또 편집기 본문·터미널은 `context_requested` 가 아니라 모든 OS 에서 누를 때 여는 자기 판정이라 "한 곳"도 정확하지 않았습니다 | 사용자 요구("같은 종류 전체")에 맞춰 예외로 적지 않고 고정 줄 메뉴를 같은 경로로 옮겼습니다(12.2). 4.1·4.2절 문장을 실제 코드대로 고쳤습니다(편집기·터미널은 자기 판정, 나머지는 `context_requested`) |
| handoff 12 31행 "이 저장소의 우클릭 메뉴는 egui `context_menu` 를 직접 쓰지 않고 …"가 고정 줄 때문에 사실과 다름 | 맞습니다 | 12.2 수정 뒤 사실이 된 범위로 그 줄을 다시 썼습니다(모든 우클릭 메뉴가 `show_context`, 여는 판정은 `context_requested` 쪽과 편집기·터미널 자기 판정으로 나눠 적음) |

### 12.2 고정 줄 메뉴를 공용 경로로

- 원본: Monaco `stickyScrollController.js` 87-88·347-350 이 고정 줄 DOM 의 `contextmenu` 이벤트로 `MenuId.StickyScrollContext`(항목은 `stickyScrollActions.js` 34 의 토글 하나)를 엽니다. 고정 줄 위젯은 overlay widget 이고(같은 파일 398 `addOverlayWidget`), 편집기 본문 메뉴는 대상이 overlay widget 이면 열지 않습니다(`contextmenu/browser/contextmenu.js` 83-85).
- 실패 검사를 먼저 썼습니다. 고정 줄 검사는 본문 메뉴와 함께 그려야 결함이 보여서 `UI/tests/editor-context-menu-widget.rs`(실제 App 과 같은 순서로 surface → 본문 메뉴 `open`·`paint`)의 Fixture 에 `presentation` 필드를 더했습니다(기존 검사는 기본값 그대로).
  - `고정_줄_우클릭은_macos에서_누를_때_다른_os에서_놓을_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로다` 수정 전 FAILED 7건: `Mac: the sticky line menu open after the press is false`, `Mac, press`·`Mac, held`·`Windows, press`·`Windows, held: the editor menu opened over the sticky line`, `Mac`·`Windows: the right click moved the selection to [Selection { anchor: 48, head: 48 }]`
  - `고정_줄_메뉴는_메뉴_밖_누름에_놓기_전에_닫고_누른_채_항목에서_놓으면_토글을_한번_요청한다` 수정 전 FAILED `a press outside the sticky line menu kept it open until the release`
- 검사가 찾은 결함이 하나 더 있었습니다. 고정 줄 위 보조 누름이 본문 메뉴를 열고 커서를 고정 줄에 가려진 본문 줄(byte 48)로 옮겼습니다(Mac·Windows, 이 lane 전부터). egui 의 `contains_pointer` 가 같은 층에서 포인터를 덮는 모든 위젯에 참이고(`vendor/egui-input/src/hit_test.rs` 166-170) `context_menu_byte_at` 이 가려진 줄을 돌려줬기 때문입니다. 고정 줄 메뉴만 누름에 열게 바꾸면 같은 pass 에 뒤에 도는 본문 메뉴가 viewport 하나의 popup 자리를 차지해 고정 줄 메뉴가 아예 안 보이게 되므로 함께 고쳐야 했습니다.
- 구현:
  - `UI/src/ui-menu.rs` `context_popup(response)`: 공용 `context_menu` 의 여는·닫는 판정(`context_requested` 면 열고 `clicked()` 면 닫음)을 떼어 낸 함수. `context_menu` 와 고정 줄 메뉴 두 곳이 씁니다.
  - `UI/src/editor-sticky-scroll.rs`: `response.context_menu` 대신 `context_popup` + `show_context`, 체크 상자 항목 `register_choice`. 모양(egui 기본 메뉴 틀과 체크 상자)은 바꾸지 않았습니다.
  - `UI/src/editor-geometry.rs` `EditorGeometry::sticky_rect`(공개 필드, 영어 doc), `context_menu_byte_at` 이 그 안에서 `None`. `UI/src/editor_surface.rs` 가 이미 계산하던 `sticky_rect`(높이 0 이면 `None`)를 넣습니다. 본문 메뉴는 고정 줄 위 누름을 gutter·`excluded` 영역과 같이 다룹니다(메뉴 없음, 선택 그대로).
- 실제 App 경로: 앱 `domains/editor.rs` 는 `sticky_toggle_label` 을 주고 `show_request` 뒤 같은 `output.geometry` 로 본문 메뉴 `open`·`paint` 를 부릅니다. 앱 코드는 바꾸지 않았고, 새 실제 App 검사 `domains::editor::editor_context_menu_release_tests::실제_app_고정_줄_우클릭은_누를_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로이며_누른_채_항목에서_놓으면_고정_줄을_끈다`(기존 파일 `APP/src/application-editor-context-menu-release-tests.rs` 에 추가, fix-desktop-11 소관 파일 아님)가 txt 파일 80줄을 10줄 스크롤한 실제 App 에서 고정 줄 응답·`EditorGeometry::sticky_rect` 를 찾고, 누름 뒤 고정 줄 메뉴 글자만 있고 본문 메뉴("Change All Occurrences")가 없으며 선택이 그대로이고, 누른 채 항목으로 옮겨 놓으면 고정 줄이 사라지고(설정 토글) 본문·선택이 그대로임을 단언합니다. UI 수정 뒤 작성해 실제 App 경로 도달은 통과로만 입증합니다(제품 코드를 되돌리지 않는 lane 규칙).

### 12.3 비차단 항목

| 리뷰 항목 | 처리 |
| --- | --- |
| QA 통과 수(UI 1162, 앱 lib 필터 341, `terminal_menu` 18)와 clippy·fmt 를 재현하지 않았음 | 이번 작업에서 다시 실행했습니다(12.4). UI 는 고치기 전 1162 로 같았고, 앱 lib 필터는 고친 뒤 342(+1 은 새 실제 App 검사) |
| 고정 줄 메뉴 예외 | 12.2 로 닫음 |
| `git-scm.rs` `graph_separator` `///`, `split_regions` `released`, `git-scm.rs` 경계, fix-desktop-11 도우미 의존, 분리선 색 전용 검사 | slot-drag QA 11절 |
| 보조 창 43행 검사 118초, theme preview 부하 흔들림, Monaco 한쪽 커서 판단 | cursors-keys QA 11절 |

### 12.4 고치기 전후 통과 수와 검증

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16` 를 붙였습니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`(고치기 전) | 0 | 38 바이너리 1162 통과(cursors-keys QA 와 같음) |
| UI `cargo test --quiet --features native-host,inspection --test editor-context-menu-widget -- 고정_줄`(고치기 전) | 101 | 2 FAILED(12.2 메시지) |
| 같은 명령(고친 뒤) | 0 | 2 통과 |
| UI `cargo test --quiet --features native-host,inspection --test editor-sticky-scroll` | 0 | 19 통과(기존 고정 줄 문맥 메뉴 검사 포함) |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`(고친 뒤) | 0 | 38 바이너리 1164 통과, 실패 0(`editor-context-menu-widget` 18 → 20) |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과(vendored egui 기존 deprecated 경고 1건뿐). UI check 를 겸함 |
| 앱 `cargo test --quiet --lib -- editor_context_menu_release_tests --test-threads=2` | 0 | 2 통과, 1426 제외(새 실제 App 검사 포함) |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과, 이 lane crate 경고 없음. 앱 check 를 겸함 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | vendored 기존 경고뿐 |
| 앱 `cargo test --quiet --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 0 | 342 통과, 1086 제외, 58.17초(11절 마지막 341 + 새 실제 App 검사 1. 제외 1084 → 1086 은 cursors-keys 의 새 실제 App 검사 2) |
| 앱 `cargo test --quiet --features inspection --lib -- sticky --test-threads=2` | 0 | 6 통과, 1431 제외(고정 줄 정의 클릭 실제 App 3 포함) |
| 앱 `cargo test --quiet --test terminal-host -- terminal_menu --test-threads=2` | 0 | 18 통과, 41 제외(11절과 같음. 터미널 코드는 이번에 바꾸지 않았고 리뷰가 재현하지 않은 수를 다시 확인) |
| UI·앱 `cargo fmt -- --check` | 0, 0 | 앱은 새 검사 줄바꿈을 `cargo fmt` 한 번으로 맞춘 뒤 통과 |

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제), `string_audit`(새 사용자 문구 없음, 고정 줄 메뉴는 기존 키 `settings.editorStickyScroll`), 필터 없는 앱 전체, 휴지통 검사, 실기(8절 마지막 행).
