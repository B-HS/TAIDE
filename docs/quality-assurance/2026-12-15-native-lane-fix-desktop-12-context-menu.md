# 2026-12-15 native lane fix-desktop-12 1/3: context-menu (user-12, user-13)

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-12` (브랜치 `lane/fix-desktop-12`, 시작 HEAD `59b4f4c8`)
- 대상: user-12(편집기 빈 부분 제자리 우클릭에 메뉴가 바로 닫힘), user-13(사용자 결정: 우클릭·드롭다운 메뉴 항목 아이콘 모두 제거)
- 버그 기록: `docs/bug/2026-12-15-native-editor-context-menu-closes-on-release.md`
- 결정 문서: `docs/acknowledge/2026-12-15-native-menu-icons-removed.md`

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-12 | fixed(자동 검사 범위: 수정 전 실패 → 통과는 UI 하네스 90경우 중 28경우와 `terminal-host` 30경우 중 14경우. 실제 App 검사는 수정 뒤 작성한 통과 검사이고 수정 전 실패는 실행하지 못함(3.4절). 진짜 창·Retina 포인터에서의 확인은 7절 실기 몫) | `native/taide-native-ui/src/ui-menu.rs`(공용 `OpeningPress`), `native/taide-native-ui/src/editor-context-menu-widget.rs`, `native/taide-native-app/src/terminal_surface.rs`(3번에서 같은 결함으로 판정) | UI `editor-context-menu-widget`: `제자리_우클릭의_놓기는_빈_부분과_줄_끝_오른쪽과_글자_위의_메뉴를_닫지_않는다`, `제자리_우클릭_뒤_다른_자리_우클릭은_그_자리에_다시_열고_메뉴_밖_누름과_escape는_닫는다`, `제자리_우클릭으로_연_메뉴의_항목_클릭은_그_명령을_한_번_실행하고_닫는다`; UI `ui_menu::tests`: `누름에_연_메뉴는_그_누름의_놓기를_메뉴_밖_클릭으로_보지_않고_그_뒤의_메뉴_밖_클릭에는_닫힌다`, `누름_대기_없이_연_메뉴는_같은_누름의_놓기를_메뉴_밖_클릭으로_닫는다`, `놓을_때_여는_공용_우클릭_메뉴와_행_메뉴는_제자리_우클릭_뒤에도_열려_있다`; 실제 App `domains::editor::editor_context_menu_release_tests::실제_app_편집기_빈_부분의_제자리_우클릭은_메뉴를_열어_두고_고른_항목을_실행한다`; 앱 통합 `terminal-host`: `terminal_menu는_제자리_우클릭의_놓기로_닫히지_않고_escape로_닫히며_항목은_아이콘_없이_같은_왼쪽에서_시작한다` |
| user-13 | partial(구현 완료, Git 두 메뉴의 메뉴별 하네스만 남음) | `native/taide-native-ui/src/ui-menu.rs`(아이콘 필드·`icon`·`icon_if`·아이콘 그리기 삭제), `shell.rs`, `explorer.rs`, `git-graph.rs`, `native/taide-native-app/src/terminal_surface.rs` | UI `ui_menu::tests::메뉴_항목은_원본_크기와_destructive_focus_배경_10퍼센트와_오른쪽_shortcut과_비활성_50퍼센트로_그린다`(기대값 변경), `explorer::tests::행과_빈_영역_우클릭_메뉴_항목은_아이콘_없이_항목_왼쪽_여백에서_글자를_시작한다`, `editor-context-menu-widget`: `편집기_메뉴_항목은_아이콘_없이_같은_왼쪽에서_글자를_시작한다`, workbench 5건에 `assert_menu_items_without_icons` 추가(4.3절), 위 `terminal-host` 검사 |

Git 패널 행 메뉴와 Git 그래프 행 메뉴는 메뉴별 하네스 검사를 두지 못했습니다(테스트 부채 9절). 두 메뉴의 항목은 `ui_menu::Item`이고 아이콘 필드가 타입에서 사라져 아이콘을 넣을 수 없습니다.

## 2. 고치기 전후 통과 수

| 범위 | 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 앱 lib 필터 | `cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir .../targets/fix-desktop-12 -- context_menu explorer tab_menu terminal --test-threads=2 --skip <휴지통 3건>` | 147 통과, 1242 제외 | 148 통과(새 실제 App 검사 1건 포함), 1242 제외 |
| UI 전체 | `cargo test --quiet --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir ... -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1076 통과 | 38 바이너리 1084 통과(새 검사 8건: lib 519→523, `editor-context-menu-widget` 13→17) |
| 앱 통합 `terminal-host` `terminal_menu` 필터 | `cargo test --quiet ... --test terminal-host -- terminal_menu --test-threads=2` | 필터 전체는 고치기 전에 실행하지 않음. 새 검사만 단독 실행해 FAILED(3.4절) | 17 통과 |

앱 필터는 UI 를 고치기 전에 먼저 실행했습니다(지시 순서).

## 3. user-12 원인과 원본 근거

### 3.1 원인(결정적 재현)

UI 하네스(`tests/editor-context-menu-widget.rs`, 화면 700x450, 줄 높이 20)에서 위치 3곳 × 표시 배율 2개(`set_zoom_factor` 1, 2) × 서브픽셀 오프셋 5개(0, 0.2, 0.4, 0.6, 0.8) × 놓는 시점 3가지(같은 프레임, 다음 프레임, 3프레임 뒤)를 넣고, 놓은 뒤 4프레임 동안 메뉴가 열려 있는지 봤습니다.

코드 경로:

1. `editor-context-menu-widget.rs` `open`: 보조 버튼 누름(`button_pressed(Secondary)`)과 `context_menu_byte_at`(빈 부분은 문서 끝·줄 끝)으로 메뉴를 엽니다. 글자 위와 빈 부분은 같은 경로입니다(후보 3 기각).
2. `paint`: popup 을 `at_position(anchor)`(누른 자리)에 `PopupCloseBehavior::CloseOnClickOutside` 로 그렸습니다.
3. egui `Popup::show`(`vendor/egui-input/src/containers/popup.rs` 617-626): `was_open_last_frame && any_click() && clicked_elsewhere()` 이면 닫습니다. 제자리 놓기는 움직임이 없어 클릭입니다.
4. `clicked_elsewhere`(`response.rs` 275-299)는 포인터가 메뉴 영역 밖이면 참입니다. 메뉴는 포인터를 꼭짓점으로 놓이고 egui 가 영역 위치를 픽셀로 반올림합니다(`area.rs` 560-596 `round_area_position`). 화면 아래·오른쪽에서 메뉴가 위·왼쪽으로 뒤집히면 경계가 포인터보다 반 픽셀까지 앞에 놓여 포인터가 밖이 됩니다(후보 1·2 의 결합). 같은 프레임 누름·놓기는 `was_open_last_frame` 이 거짓이라 닫히지 않습니다.
5. 포커스 이동은 닫힘 조건이 아닙니다(`invalid` 는 활성·세션 일치만 봄, 후보 4 기각).

수정 전 실패 출력(발췌, 90경우 중 28경우):

```
the release of the opening right click closed the menu:
below the last line, scale 1, offset 0.2, NextFrame: open 1 frames
right of the first line end, scale 1, offset 0.2, NextFrame: open 1 frames
below the last line, scale 1, offset 0.4, NextFrame: open 1 frames
right of the first line end, scale 1, offset 0.6, NextFrame: open 1 frames
on text, scale 1, offset 0.8, NextFrame: open 1 frames
below the last line, scale 2, offset 0.2, NextFrame: open 1 frames
...
test result: FAILED. 2 passed; 1 failed; ... 13 filtered out
```

사용자 관찰(빈 부분에서만, 움직이면 안 닫힘)과 맞습니다. 실제 포인터 좌표가 물리 픽셀에 맞춰 오는 Retina 에서는 메뉴가 아래·오른쪽으로 놓이는 글자 위(편집기 위쪽)는 반올림이 포인터와 같아 닫히지 않고, 메뉴가 뒤집히는 빈 부분(편집기 아래쪽)만 메뉴 크기의 소수부 때문에 닫힙니다. 움직이면 놓기가 끌기가 되어 `any_click` 이 거짓입니다.

### 3.2 원본 동작

| 동작 | 원본 근거 |
| --- | --- |
| 글자·빈 부분 모두 우클릭으로 메뉴를 열고, 선택 밖이면 캐럿을 그 자리로 옮기고, 마우스 자리에 놓음 | `node_modules/monaco-editor/esm/vs/editor/contrib/contextmenu/browser/contextmenu.js` 71-118 (`CONTENT_TEXT`·`CONTENT_EMPTY`, `setPosition`, `anchor = e.event`). `src/features/editor/code-editor.tsx` 는 `contextmenu` 옵션을 끄지 않음(249-250 은 메뉴 항목 등록만) |
| 메뉴 밖 **누름**(오른쪽 버튼 제외)에 닫고, 놓기에는 닫지 않음, blur·Escape 에 닫음 | `node_modules/monaco-editor/esm/vs/platform/contextview/browser/contextMenuHandler.js` 71-92 |
| 열린 채 다른 자리를 우클릭하면 그 자리에 다시 엶 | 같은 파일 49-59(`blockMouse` 막이 누름을 받아 메뉴가 blur 로 닫힌 뒤 편집기 `contextmenu` 가 새 자리에서 엶). native 는 `open` 이 메뉴가 열려 있어도 본문 우클릭이면 새 세션을 열어 같음(검사 `제자리_우클릭_뒤_다른_자리_우클릭은_그_자리에_다시_열고_…`) |
| 빈 부분 우클릭의 캐럿 | 마지막 줄 아래는 문서 끝, 줄 끝 오른쪽은 그 줄 끝(기존 `context_menu_byte_at`, 검사에서 선택을 단언) |

### 3.3 구현

- `ui-menu.rs` `OpeningPress`: `pressed()` 로 만들면 `close_behavior()` 가 `IgnoreClicks` 이고, `finish_pass(ctx)` 가 보조 버튼이 올라간 패스 뒤에 기본값(`CloseOnClickOutside`)으로 돌립니다. 두 메뉴(편집기·터미널)가 같이 써서 공용 모듈에 두었습니다.
- `editor-context-menu-widget.rs`: `State.opening_press` 를 포인터로 열 때(`head.is_some()`) `pressed()`, 키보드로 열 때 기본값으로 둡니다. `paint` 가 그 값으로 close behavior 를 정하고 popup 을 그린 뒤 `finish_pass` 를 부릅니다.
- `terminal_surface.rs`: `MenuSnapshot.opening_press` 를 같은 방식으로 둡니다(포인터 누름으로 열 때만 `pressed()`).

### 3.4 실패 → 통과 기록

| 검사 | 수정 전 | 수정 후 |
| --- | --- | --- |
| UI `제자리_우클릭의_놓기는_빈_부분과_줄_끝_오른쪽과_글자_위의_메뉴를_닫지_않는다` | FAILED(28/90 경우 닫힘, 3.1절 출력) | `--test editor-context-menu-widget` 16 통과(그때 파일 전체) |
| 앱 통합 `terminal_menu는_제자리_우클릭의_놓기로_닫히지_않고_…` | FAILED(30경우 중 14경우 `open 0 frames`, 예: `center, scale 1, offset 0.6`, `near the bottom right, scale 1, offset 0`, `near the top left, scale 2, offset 0.4`) | `--test terminal-host -- terminal_menu` 17 통과 |
| UI `누름_대기_없이_연_메뉴는_같은_누름의_놓기를_메뉴_밖_클릭으로_닫는다` | 원인 대조 검사(egui 기본 동작이 닫음을 단언). 수정 뒤 작성, 통과 | 통과 |
| 실제 App `실제_app_편집기_빈_부분의_제자리_우클릭은_메뉴를_열어_두고_고른_항목을_실행한다` | 수정 뒤 작성해 수정 전 실패를 실행하지 못함(제품 코드 임시 되돌림 금지). 같은 원인은 위 UI 검사가 수정 전 실패로 확인 | 1 통과(앱 필터 148 안에 포함) |

실제 App 검사는 `main.rs` 와 같은 `NativeApplication` 경로(`eframe::App::ui`)로 `.txt` 파일을 연 편집기의 마지막 줄 아래를 오프셋 5개 × 놓는 시점 2개로 제자리 우클릭해 8프레임 동안 메뉴가 열려 있는지, 선택이 문서 끝인지, Escape 로 닫히는지 보고, 마지막에 "Change All Occurrences" 를 눌러 그 명령(`editor.action.changeAll`)이 실행돼 "delta" 두 곳이 선택되는지 단언합니다.

### 3.5 다른 컨텍스트 메뉴 판정(같은 입력 순서)

| 메뉴 | 여는 시점 | 닫힘 판정 | 하네스 | 판정 |
| --- | --- | --- | --- | --- |
| 편집기 본문, peek 안 편집기(`editor-locations.rs` 가 같은 위젯 사용) | 보조 버튼 누름 | `CloseOnClickOutside` | UI `제자리_우클릭의_…` | 결함 → 고침 |
| 터미널 | 보조 버튼 누름(`terminal_surface.rs` `menu_open`) | `CloseOnClickOutside` | `terminal-host` 새 검사 | 결함 → 고침 |
| 탐색기 행·빈 영역, 탭, 탭 막대 빈 곳, rail 프로젝트·그룹(공용 `ui_menu::context_menu` = egui `Popup::context_menu`) | 보조 버튼 놓기(`secondary_clicked`) | 여는 프레임이 그 놓기 프레임이라 egui 의 `was_open_last_frame` 이 거짓 | UI `놓을_때_여는_공용_우클릭_메뉴와_행_메뉴는_제자리_우클릭_뒤에도_열려_있다`(SharedContextMenu, 위치 3 × 배율 2 × 오프셋 5 × 시점 3) | 결함 없음 |
| Git 패널 행(`git-scm.rs`), Git 그래프 행(`git-graph.rs`) | 보조 버튼 놓기 | 같음 | 같은 검사(RowMenu) | 결함 없음 |
| 검색 결과 | native·원본 모두 우클릭 메뉴 없음(`search-panel.rs` 는 기록 드롭다운만) | - | - | 해당 없음 |
| diff 보기 | native 에 우클릭 메뉴 없음(`diff-view.rs` 의 전구 메뉴는 주 버튼으로 엶) | - | - | 해당 없음 |

공용 `ui-menu.rs` 자체(놓기에 여는 메뉴)는 원인이 아니었고, 누름에 여는 두 메뉴가 공유할 수 있게 `OpeningPress` 를 `ui-menu.rs` 에 두었습니다.

## 4. user-13 메뉴 항목 아이콘 제거

### 4.1 아이콘을 넣던 곳(모두 `ui_menu::Item::icon`/`icon_if`)

| 메뉴 | 파일 | 아이콘이 있던 항목 | 처리 |
| --- | --- | --- | --- |
| 탭 메뉴 | `UI/shell.rs` `tab_menu`·`split_menu` | 닫기(X), Pin/Unpin(Pin/PinOff), Finder reveal(FolderOpen), Explorer 보기 reveal(FolderTree), 이름 바꾸기(Pencil), 파일 이력(History), 분할 trigger(GitCompare)와 하위 4방향(PanelLeft/Right/Top/Bottom), 새 창(AppWindow), 메인 창(ArrowLeftToLine) | 제거 |
| 탭 막대 빈 곳 메뉴 | `shell.rs` `tab_bar_menu` | 새 파일(FilePlus), 새 터미널(Terminal), 닫은 탭 다시 열기(RotateCcw), Welcome(Sparkles), 분할 | 제거 |
| 탭 막대 + 메뉴 | `shell.rs` tab-add-menu | FilePlus, Terminal | 제거 |
| rail + 메뉴 | `shell.rs` `add_project_menu` | 경로로 열기(FolderInput), Finder 로 열기(FolderOpen) | 제거. 최근 프로젝트 행의 root 누락 경고는 메뉴 항목 아이콘이 아니라 유지 |
| rail 프로젝트·그룹 메뉴 | `shell.rs` `project_menu`·`group_menu` | 없음(`None`) | helper 의 아이콘 인자만 삭제 |
| 탐색기 행 메뉴 | `UI/explorer.rs` | 새 파일(FilePlus), 새 폴더(FolderPlus), 옆에 열기(Columns2), 브라우저(Globe), 비교 선택(FileDiff), 선택과 비교(GitCompare), 파일 이력(History), Finder(FolderOpen), 터미널(SquareTerminal), 폴더에서 찾기(Search), 잘라내기(Scissors), 복사(Copy), 붙여넣기(ClipboardPaste), 이름 바꾸기(Pencil), 삭제(Trash2) | 제거 |
| 탐색기 빈 영역 메뉴 | `explorer.rs` | FilePlus, FolderPlus, ClipboardPaste | 제거 |
| 터미널 메뉴 | `APP/terminal_surface.rs` | Copy, ClipboardPaste, SquareDashedMousePointer, Eraser, 분할(GitCompare, 하위 Panel×4), SquareTerminal, Trash2 | 제거 |
| Git 그래프 행 메뉴 | `UI/git-graph.rs` | Revert(RotateCcw), Create Tag(Tag), Delete Tag(Tags) | 제거 |
| Git 패널 행 메뉴, 검색 기록 드롭다운, breadcrumb 메뉴(`APP/breadcrumb-menu.rs`), 편집기 컨텍스트 메뉴(egui `Button`) | 각 파일 | 없음 | 변경 없음 |
| 상태바·제목줄 메뉴 | - | native 에 `ui_menu` 메뉴 없음(제목줄 설정 톱니는 버튼) | 해당 없음 |

남긴 것: 하위 메뉴 화살표(`Item` 의 `is_trigger` 오른쪽 ChevronRight), 단축키 표기, 구분선, 항목 높이(`HEIGHT` 32)와 hover 배경, `inset`(pl-8). 체크·라디오 항목은 native 메뉴에 없습니다. 파일 종류 아이콘 목록, 명령 팔레트, 빠른 열기, root 누락 경고는 건드리지 않았습니다.

### 4.2 글자 위치와 폭

원본 항목(`src/shared/ui/context-menu.tsx` 97, `px-2 py-1.5 gap-2`)에서 아이콘이 없는 항목은 글자가 `px-2`(8px)에서 시작합니다. `Item::layout` 은 이제 `left = ITEM_PADDING.x`(inset 이면 `INSET`)이고 아이콘 폭(`ICON_SIZE + ITEM_GAP` = 24)을 더하지 않습니다. 메뉴 폭은 `ui_menu::content` 의 `set_min_width(MIN_WIDTH)`(128, 원본 `min-w-[8rem]`)와 가장 넓은 항목 중 큰 값이므로, 아이콘이 있던 항목이 가장 넓었던 메뉴는 최대 24px 줄고 128 아래로는 줄지 않습니다.

### 4.3 아이콘 검사 기대값을 바꾸거나 단언을 더한 검사

| 검사 | 파일 | 이전 기대 | 이번 기대 |
| --- | --- | --- | --- |
| `메뉴_항목은_원본_크기와_destructive_focus_배경_10퍼센트와_오른쪽_shortcut과_비활성_50퍼센트로_그린다` | `UI/src/ui-menu-tests.rs` | Open 글자 x = 행 왼쪽 + 8 + 16 + 8, MUTED·DESTRUCTIVE 아이콘 mesh 존재 | Open·Delete·Paste 글자 x = 행 왼쪽 + 8, mesh 없음(그 밖의 기대값 유지) |
| `탭바_더하기_버튼은_원본_순서의_새_파일과_새_터미널_두_항목만_열고_그_pane에_만들기를_요청한다` | `UI/tests/workbench.rs` | FilePlus·Terminal 16px 아이콘이 글자 왼쪽에 있음 | 그 아이콘이 없음 + `assert_menu_items_without_icons` |
| `탭_메뉴와_빈공간_메뉴는_원본_항목과_고정탭_제외_닫기와_분할을_요청한다` | workbench | (아이콘 단언 없음) | 탭 메뉴 8항목·빈 곳 메뉴 5항목의 글자가 같은 x, 글자 앞 아이콘 없음 |
| `rail_추가메뉴는_경로_finder_최근프로젝트와_root누락_비활성을_보인다` | workbench | (없음) | 두 항목 같은 x, 아이콘 없음 |
| `프로젝트_rail_메뉴는_원본_순서의_…` | workbench | (없음) | 4항목 같은 x, 아이콘 없음 |
| `프로젝트_그룹_헤더는_그룹색_tint와_…` | workbench | (없음) | 그룹 메뉴 3항목 같은 x, 아이콘 없음 |

새 검사: `explorer::tests::행과_빈_영역_우클릭_메뉴_항목은_아이콘_없이_항목_왼쪽_여백에서_글자를_시작한다`(행·빈 영역 메뉴의 화면 안 항목마다 글자 x = 항목 왼쪽 + 8, 글자 앞 strip 안 mesh 없음), `편집기_메뉴_항목은_아이콘_없이_같은_왼쪽에서_글자를_시작한다`, 터미널 새 검사(7항목 같은 x, 글자 앞 mesh 없음). "아이콘"은 글자 앞 strip(항목 왼쪽 또는 글자 x - 32 부터 글자 x 까지, 행 높이) 안에 완전히 들어가는 mesh 로 판정합니다. 탐색기 비활성 항목처럼 항목 전체 폭에 걸친 mesh 는 아이콘이 아니므로 세지 않습니다.

### 4.4 메인이 지울 파일(판단 필요)

`Lucide` variant 가운데 이제 제품 코드(검사 제외)에서 쓰지 않는 것: AppWindow, ArrowLeftToLine, ClipboardPaste, Columns2, Copy, Eraser, FileDiff, FilePlus(검사 `탭바_더하기_…` 만 참조), FolderInput, FolderPlus, FolderTree, GitCompare, Globe, History, PanelBottom, PanelLeft, PanelRight, PanelTop, Pencil, PinOff, RotateCcw, Scissors, Sparkles, SquareDashedMousePointer, Tag, Tags, Trash2. `lucide-icons.rs` 와 `lucide_icons::tests`(45종 전체 raster)는 이 lane 의 파일이 아니라 그대로 두었습니다.

위 variant 만 쓰는 SVG(다른 `include_bytes!` 없음, `rg` 확인): `native/taide-native-app/resources/icons/` 의 `arrow-left-to-line.svg`, `clipboard-paste.svg`, `columns-2.svg`, `eraser.svg`, `file-plus.svg`, `folder-plus.svg`, `git-compare.svg`, `panel-bottom.svg`, `panel-left.svg`, `panel-right.svg`, `panel-top.svg`, `pin-off.svg`, `rotate-ccw.svg`, `scissors.svg`, `square-dashed-mouse-pointer.svg`, `tag.svg`, `tags.svg`. 다른 모듈도 쓰는 파일은 남깁니다: `icons/folder-tree.svg`·`folder-input.svg`·`trash-2.svg`·`sparkles.svg`·`history.svg`(navigation-icons.rs), `icons/file-diff.svg`·`problems/globe.svg`·`project-icons/app-window.svg`(glyph-icons.rs), `themes/copy.svg`·`themes/pencil.svg`(icons.rs). variant 와 SVG 를 지우면 `lucide_icons::tests` 의 종 수 기대를 함께 바꿔야 합니다. 생성 스크립트는 `docs/utils/2026-11-30-lucide-menu-icons.mjs` 입니다.

## 5. 원본과 다르게 둔 점

- user-13 은 사용자 결정으로 원본(일부 항목에만 아이콘, `src/features/tab/tab-context-menu.tsx`)과 다릅니다.
- 메뉴 밖 클릭 닫기: 원본은 메뉴 밖 **누름**에서 닫고, native 는 egui `CloseOnClickOutside`(메뉴 밖 **클릭**, 놓기)에서 닫습니다. 이번 결함(여는 우클릭의 놓기)만 고쳤고, 메뉴 밖을 눌러 끈 채 놓으면 native 는 열어 두는 기존 차이는 그대로입니다. 편집기 본문 누름은 캐럿 이동(선택 변경)으로 세션이 무효가 되어 누름에서 닫힙니다.
- 놓기에 여는 메뉴(탐색기·탭·rail·Git)는 원본(Radix, macOS 에서 누름의 `contextmenu`)보다 한 박자 늦게 엽니다. 기존 차이이고 이번 결함과 무관합니다.
- 터미널 메뉴가 열린 채 터미널의 다른 자리를 우클릭하면 native 는 닫기만 하고 그 자리에 다시 열지 않습니다(원본 Radix 는 다시 엶). 이번 결함 밖이라 고치지 않았습니다.

## 6. 범위 밖 최소 변경

| 파일 | 사유 |
| --- | --- |
| `native/taide-native-app/src/terminal_surface.rs` | 3번 판정에서 같은 결함이 있는 메뉴, user-13 아이콘 제거 |
| `native/taide-native-ui/src/shell.rs` | 메뉴 helper(`menu_item`, `enabled_menu_item`, `SPLIT_EDGES`)와 메뉴 함수의 아이콘 인자만. Welcome·분할선·slot 헤더 구간은 건드리지 않음 |
| `native/taide-native-ui/src/explorer.rs`, `git-graph.rs` | 메뉴 항목 아이콘 제거, 쓰지 않게 된 `Lucide` import 삭제 |
| `native/taide-native-app/src/domains/editor.rs` | 새 실제 App 검사 파일 `application-editor-context-menu-release-tests.rs` 선언 3줄(`#[cfg]`·`#[path]`·`mod`, 영역 파일 끝 검사 목록, 알파벳 순) |
| `native/taide-native-app/tests/terminal-host.rs` | 터미널 메뉴 판정 검사 추가(실제 PTY 대신 저장소 안 `native-terminal-queue-fixture` 셸) |
| `native/taide-native-ui/src/explorer-tests.rs`, `tests/workbench.rs` | user-13 메뉴별 하네스 단언 |

`application-context-menu-tests.rs` 에는 새 검사를 더하지 않았습니다.

## 7. 사용자 실기 항목(메인이 병합 뒤 확인)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 짧은 파일을 연 편집기의 빈 부분(마지막 줄 아래, 편집기 아래쪽)에서 마우스를 움직이지 않고 우클릭 | 메뉴가 열린 채 남고 캐럿이 문서 끝으로 감 | Monaco `contextmenu.js` 71-118, `contextMenuHandler.js` 75-92 |
| 줄 끝 오른쪽 빈 곳, 편집기 오른쪽 끝 근처에서 제자리 우클릭 | 메뉴가 왼쪽으로 뒤집혀 열리고 남음, 캐럿은 그 줄 끝 | 같음 |
| 글자 위에서 제자리 우클릭 | 메뉴가 열린 채 남고 선택 밖이면 캐럿이 그 글자 자리로 감 | 같음 |
| 메뉴가 열린 채 메뉴 밖을 클릭, Escape, 항목 클릭 | 각각 닫힘, 항목은 그 명령 실행 | 같음 |
| 메뉴가 열린 채 편집기의 다른 자리를 우클릭 | 그 자리에 다시 열림 | `contextMenuHandler.js` 49-59 |
| 터미널에서 제자리 우클릭(가운데, 오른쪽 아래 구석) | 메뉴가 열린 채 남음 | `terminal-context-menu.tsx`(Radix) |
| 탭 우클릭 메뉴, 탭 막대 빈 곳·+ 메뉴, rail + 메뉴, 탐색기 행·빈 영역 메뉴, 터미널 메뉴, Git 그래프 행 메뉴 | 항목 앞 아이콘이 없고 모든 글자가 같은 왼쪽 여백에서 시작, 하위 메뉴 화살표와 단축키는 남음 | 결정 문서 3절 |

## 8. 검증 명령과 결과

10절에 최종 실행 결과를 적습니다.

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| Git 패널 행·Git 그래프 행 메뉴의 메뉴별 아이콘 하네스 | 실제 App 에서 Git 그래프 행·변경 행 우클릭 | 기존 검사가 `application-git-graph-tests.rs`·`application-git-changes-tests.rs`(fix-desktop-11 이 다음 차수에 고치는 실제 App 검사 묶음)에 있고 UI 단독 하네스가 없음 | 낮음: `ui_menu::Item` 에 아이콘 필드가 없어 넣을 방법이 없음 | 그 파일을 다음에 고칠 때 `assert`(글자 같은 x, mesh 없음) 추가 |
| 실제 App 검사의 수정 전 실패 | 위 3.4절 | 수정 뒤 작성, 제품 코드 임시 되돌림 금지 | 낮음: 같은 원인을 UI 검사가 수정 전 실패로 확인 | - |
| 보조 버튼 놓기가 오지 않는 경우 | 창 밖에서 보조 버튼을 놓아 OS 가 놓기를 전달하지 않을 때 | GUI 실기 필요 | 그 메뉴는 다음 보조 버튼 놓기까지 메뉴 밖 클릭으로 닫히지 않음(본문 클릭·Escape·포커스 잃음은 닫음) | 실기에서 발견될 때 |

## 10. 최종 검증 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-12` 를 붙였습니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| `cargo check --quiet --manifest-path .../taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 0 | 경고는 vendored egui 의 기존 deprecated 1건뿐 |
| `cargo test --quiet --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1084 통과, 실패 0. snippet_·설치된_monaco 는 worktree 에 node_modules 가 없어 제외(메인 병합 게이트에서 실행) |
| 위 실행 뒤 `tests/workbench.rs` 의 clippy 지적(`.last()` → `.next_back()`) 한 줄을 고치고 `--test workbench` 재실행 | 0 | 88 통과 |
| `cargo check --quiet --manifest-path .../taide-native-app/Cargo.toml --all-targets` | 0 | 경고는 vendored eframe·wry 의 기존 경고뿐 |
| `cargo test --quiet --manifest-path .../taide-native-app/Cargo.toml --lib -- context_menu explorer tab_menu terminal --test-threads=2 --skip <휴지통 3건>` | 0 | 148 통과, 1242 제외 |
| `cargo test --quiet --manifest-path .../taide-native-app/Cargo.toml --test terminal-host -- terminal_menu --test-threads=2` | 0 | 17 통과, 41 제외 |
| `cargo clippy --quiet --manifest-path .../taide-native-ui/Cargo.toml --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과(첫 실행의 `double_ended_iterator_last` 1건을 고친 뒤) |
| `cargo clippy --quiet --manifest-path .../taide-native-app/Cargo.toml --all-targets -- -D warnings` | 0 | 통과(error 0) |
| `cargo fmt --manifest-path .../taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 0, 0 | 통과(`cargo fmt` 는 이 lane 이 바꾼 파일만 고침, 실행 전 `--check` 로 대상 파일 확인) |

remote-web wasm check 는 원격 삭제(2026-12-14 결정)로 적용하지 않았습니다. 새 사용자 문구가 없어 `string_audit` 는 따로 실행하지 않았습니다(필터 `context_menu explorer tab_menu terminal` 실행에는 포함되지 않음).

## 11. 리뷰 반영 수정(2026-12-15)

차단 항목은 없었습니다. 과대 판정과 비차단 지적을 실제 코드·문서로 확인해 아래처럼 처리했습니다.

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| 과대 판정: 기능표 editor-33 행이 UI 하네스와 실제 App 검사를 나란히 적어, 둘 다 수정 전 실패로 확인된 것처럼 읽힘 | 맞음. 실제 App 검사는 수정 뒤 작성했고 수정 전 실패를 실행하지 못했습니다(3.4절) | 기능표 editor-33 행의 user-12 문장을 "수정 전 실패 → 통과는 UI 하네스(90경우 중 28경우)와 `terminal-host`(30경우 중 14경우), 실제 App 검사는 수정 뒤 작성한 통과 검사, 진짜 창 확인은 실기"로 나눠 적었습니다 |
| 과대 판정: user-12 "fixed" 의 근거 범위 | 맞음. 근거는 UI 하네스·`terminal-host` 의 수정 전 실패와 수정 뒤 통과이고, 진짜 창(Retina 실제 포인터 좌표)은 7절 실기 몫입니다 | 1절 판정 칸에 그 범위를 적었습니다. 판정은 fixed 로 두되 자동 검사 범위로 한정합니다 |
| 비차단: Git 그래프 행 메뉴 실제 App 검사(`application-git-graph-tests.rs`)를 이 lane 에서 한 번도 실행하지 않음 | 맞음. 앞선 앱 필터(`context_menu explorer tab_menu terminal`)에 들지 않았습니다 | 실행: `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/fix-desktop-12 -- domains::git::graph_tests --test-threads=2 --skip <휴지통 3건>` → 종료 0, 6 통과, 0 실패, 1385 filtered out(2.18초). 아이콘 제거 뒤에도 그래프 행 메뉴 항목을 글자로 찾는 검사가 그대로 통과합니다. 9절 첫 행의 메뉴별 아이콘 하네스 부채는 그대로입니다 |
| 비차단: 실기 우선순위 | 7절 첫 행 | 메인 병합 뒤 꼭 확인할 항목: 짧은 파일을 연 편집기 아래쪽 빈 부분(마지막 줄 아래)에서 마우스를 움직이지 않고 우클릭해 메뉴가 열린 채 남는지. 같은 원인이 진짜 Retina 포인터 좌표에서 닫히는지는 자동 검사로 대신할 수 없습니다 |
| 비차단: 메뉴 밖 닫기(원본 누름, native 놓기), 터미널 메뉴 다시 열기 없음, 창 밖 놓기 | 5절·9절에 이미 기록 | 변경 없음 |
| 비차단: Lucide variant 27종·SVG 17개 미사용 | 4.4절에 이미 기록(메인 판단) | 변경 없음. lane 파일 밖 |
| 6절 `domains/editor.rs` "선언 한 줄" | 실제는 `#[cfg]`·`#[path]`·`mod` 3줄(`git diff`) | 6절을 "선언 3줄"로 정정 |

코드 변경은 이 묶음에 없습니다. cursor 묶음의 컨벤션 지적 처리(`keep_default_cursor` 의 `///` 삭제)는 `2026-12-15-native-lane-fix-desktop-12-cursor.md` 11절에 적었습니다.
