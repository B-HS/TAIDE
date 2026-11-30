# commands-widgets lane 묶음 menus-icons 검증 기록

> 작성일: 2026-11-30 · lane: commands-widgets(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-widgets`, 브랜치 `lane/commands-widgets`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 2.6절(공용 위젯 완료 기준, 메인 채택 결정), 3.5절 72·74, 3.6절 98 / 앞 묶음 `2026-11-30-native-lane-commands-widgets-controls-2.md`, `2026-11-30-native-lane-commands-widgets-dialogs.md`, `2026-11-09-native-lucide-icon-inventory.md`
> 시작 시 worktree에는 앞 두 묶음(controls-2, dialogs)의 미커밋 변경이 있었고 그대로 유지했습니다.

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-72 context-menu | complete | 공용 `UI/ui-menu.rs`(틀·항목·구분선·하위 메뉴·키보드) 신설, 터미널 메뉴의 typeahead·방향키 함수를 이 모듈로 이동, rail·탭·탭 바·탐색기·git 변경·커밋 그래프 메뉴 이전. 리뷰 수정(8.2절): 창보다 긴 Content의 세로 스크롤 |
| commands-ui-74 dropdown-menu | complete | 같은 모듈의 `dropdown`(sideOffset 4)·`label`, 사이드바 프로젝트 추가·탭 바 추가·검색 이력·breadcrumb 이전. 리뷰 수정(8.2절): 72와 같은 스크롤 |
| commands-ui-98 lucide 아이콘 | complete | 23종 SVG 생성 + 공용 레지스트리 `UI/lucide-icons.rs`, 메뉴 아이콘·welcome Clock, 대조표 151/151. 리뷰 수정(8.1절): Welcome 버튼 FolderOpen·FileText·Terminal과 최근 항목 TriangleAlert(45종) |

## 2. 원본 동작 근거

- `src/shared/ui/context-menu.tsx` 31~172, `src/shared/ui/dropdown-menu.tsx` 21~171: Content `min-w-[8rem] p-1 rounded-md border-menu-border bg-menu-background shadow-overlay`(SubContent `shadow-overlay-lg`), Item `gap-2 rounded-sm px-2 py-1.5 text-sm focus:bg-menu-item-hover data-[disabled]:opacity-50 data-[inset]:pl-8`, destructive `text-destructive focus:bg-destructive/10`, 아이콘 `size-4 text-muted-foreground`(destructive면 그 색), SubTrigger `data-[state=open]:bg-menu-item-hover` + `ChevronRightIcon ml-auto`, Separator `-mx-1 my-1 h-px bg-menu-separator`, Shortcut `ml-auto text-xs tracking-widest text-muted-foreground`, dropdown Label `px-2 py-1.5 text-sm font-medium`, DropdownMenuContent `sideOffset = 4`.
- 소비자(16 문서 3.5절 72·74 (b)): `features/terminal/terminal-context-menu.tsx` 67~113(Copy·ClipboardPaste·SquareDashedMousePointer·Eraser·GitCompare 하위 메뉴·SquareTerminal·Trash2), `features/tab/tab-context-menu.tsx` 34~191(X·Pin/PinOff·FolderOpen·FolderTree·Pencil·History·GitCompare·Panel*·AppWindow·ArrowLeftToLine), `features/tab/tab-bar-menu-items.ts` 44~50(FilePlus·Terminal·RotateCcw·GitCompare·Sparkles), `features/explorer/file-tree-context-menu.tsx` 99~213(아이콘 15종, `EXPLORER_SHORTCUT_LABELS` — `features/explorer/explorer-shortcuts.ts` 58~71, 삭제 destructive), `widgets/app-sidebar/sortable-project-icon.tsx` 169~203(하위 메뉴 addTo), `widgets/app-sidebar/sortable-project-group-header.tsx` 111~116(destructive는 AlertDialogAction 쪽이고 메뉴 항목은 default), `widgets/git-panel/git-panel.tsx` 617~624(discard destructive), `widgets/git-panel/commit-graph.tsx` 215~237(RotateCcw·Tag·Tags 하위 메뉴, 태그 항목 destructive), `features/project/sidebar-add-project-menu.tsx` 49~80(`align='start' side='right'`, Label `text-xs font-normal`), `features/tab/tab-bar-add-menu.tsx` 34(`align='end'`), `features/search/search-history-dropdown.tsx` 28(`align='start'`), `features/editor/breadcrumb-segment.tsx` 47(`align='start'`).
- typeahead(Radix `getNextMatch`): 반복 한 글자는 그 글자로, 한 글자면 현재 항목 제외, 결과가 현재 항목이면 이동 없음, UTF-16 길이 기준. 터미널 구현(`APP/terminal_surface.rs` 기존 `navigate_menu`)과 breadcrumb `next_match`가 같은 규칙이었고 이번에 `ui_menu::next_match` 하나로 합쳤습니다.
- 98: lucide-react v1.28.0 `dist/esm/icons/<이름>.mjs` `__iconNode`(메인 저장소 `node_modules`, 읽기 전용).

## 3. 구현

### 3.1 `UI/ui-menu.rs`(새 파일, `lib.rs` 모듈 목록 끝 규칙에 맞춰 `ui_focus` 다음)

- 틀: `frame(tokens, is_sub)`, `style(tokens)`(egui `menu_style` + 항목 간격 0, egui가 하위 메뉴 틀을 만들 때 쓰는 `window_fill`·`window_stroke`·`menu_corner_radius`·`popup_shadow`(-lg)·`menu_margin`), `popup(popup, tokens)`, `context_menu(response, add)`, `dropdown(popup, add)`(gap `SIDE_OFFSET` 4).
- 항목: `Item::new(label).icon(Lucide).shortcut(..).destructive().inset().enabled(..)`, `item(ui, Item)`(accesskit `MenuItem`, egui 메뉴 버튼처럼 Enter/Space 누름에 활성), `paint(ui, rect, response, &Item)`(자체 행을 쓰는 소비자용), `Item::width`, `HEIGHT` 32, `separator`(accesskit `Splitter` 가로), `label(ui, text, font, line_height)`·`label_font`, `submenu(ui, trigger, open_override, content)`(egui `SubMenu` 재사용, 열림 배경·chevron).
- 키보드(터미널에서 옮김, 본문 변경 없음 — typeahead 판정만 `next_match`로 추출): `Search`, `consume_key`, `prepare_search`, `navigate`, `next_match`.
- 상태 없는 메뉴: `content(ui, add)` + `Menu::{item, submenu, separator}`. 상태는 egui 메모리(owner id)에 두고, 처음 상호작용 가능한 pass에서 내용(owner, `Role::Menu`)에 focus, 항목 위 포인터 이동이면 그 항목 focus(Radix pointer focus), →/Enter/Space로 하위 메뉴를 열면 첫 활성 항목 focus, 하위 메뉴 안 ←는 닫고 trigger로, 항목 선택·Escape는 메뉴를 닫고 연 시점에 focus였던 컨트롤로 돌려줍니다.

### 3.2 `UI/lucide-icons.rs`(새 파일)

- `Lucide` 44종(`ALL`), 각 SVG를 `include_bytes!`, `texture(context, icon, size)`가 첫 사용 때 resvg로 raster해 context 데이터(`Arc<Mutex<Cache>>`)에 배율별로 보관(배율이 바뀌면 교체), `paint(painter, rect, icon, color)`(mesh, `currentColor` 대신 tint), `image(..)`.
- SVG 25개(23종 + 메뉴용 file-plus·folder-plus)는 `docs/utils/2026-11-30-lucide-menu-icons.mjs`가 `__iconNode`에서 생성(외곽 속성 `check.svg`와 같음, `currentColor`→`white`). 이미 있던 SVG(x·copy·pencil·globe·app-window·chevron-right 등)는 기존 경로를 그대로 씁니다.

### 3.3 소비 화면 이전

| 화면 | 파일 | 바뀐 것 |
| --- | --- | --- |
| 터미널 메뉴 | `APP/terminal_surface.rs` | `MenuSearch`·`menu_item`·`menu_separator`·`consume_menu_key`·`prepare_menu_search`·`navigate_menu`·`MENU_SEARCH_TIMEOUT` 삭제 → `ui_menu::*`. 항목·하위 메뉴 trigger·구분선·틀을 공용으로, 원본 아이콘 7종 + 분할 4종 |
| rail 프로젝트·그룹 메뉴, 사이드바 프로젝트 추가, 탭·탭 바 메뉴, 탭 바 추가 메뉴 | `UI/shell.rs` | `menu_item`/`enabled_menu_item`이 `ui_menu::Menu`를 거침, `ui.menu_button` → `Menu::submenu`, 구분선, 원본 아이콘, 최근 항목 Label(12px/16px), 추가 메뉴 `align='end'` |
| 탐색기 행·빈 곳 메뉴 | `APP/explorer.rs` | 아이콘 15종, shortcut 10개(`SHORTCUT_*` 상수, 원본 표와 같은 글자), 삭제 destructive, 열기 방식 하위 메뉴 |
| git 변경 행 메뉴 | `APP/git-scm.rs` | 공용 틀·`content`, discard destructive |
| 커밋 그래프 메뉴 | `APP/git-graph.rs` | 공용 틀·`content`, RotateCcw·Tag·Tags, 태그 항목 destructive. 쓰이지 않게 된 `icon_button`·`paint_menu_icon`·`MENU_ICON_SIZE`, `show_rows`의 `icons` 인자, `navigation_icons::Icon::{RotateCcw, Tag, Tags}`(그 SVG 표 항목과 검사 목록 포함) 삭제 |
| 검색 이력 | `APP/search-panel.rs` | `ui_menu::dropdown`, `align='start'` |
| breadcrumb | `APP/breadcrumb-menu.rs` | 가상 행(`show_rows`)과 자체 키보드 모델은 유지, 틀 `ui_menu::frame`, 행 그림 `ui_menu::paint`(행 radius 2→4로 원본 `rounded-sm`), 폭 `Item::width`, typeahead `ui_menu::next_match`. 쓰이지 않게 된 상수 8개와 `symbol_outline::Appearance`의 `menu`·`menu_border`·`menu_hover` 삭제 |
| welcome 최근 항목 머리 | `UI/shell.rs` | lucide Clock 14px + gap 6 |

### 3.4 98 대조

- 대조표 재생성(`bun docs/utils/2026-11-09-lucide-icon-inventory.mjs <메인 node_modules>`): `files=91 names=159 kebabs=151 present=151`.
- 화면이 이미 lucide 좌표를 그리던 것(이번에 SVG도 등록): Type(`APP/status-editor.rs` `paint_icon`, `M12 4v16`·`M4 7V5a1 1 0 0 1 1-1h14…`·`M9 20h6`), ChevronLeft·ZoomIn·ZoomOut(`APP/preview_pdf_surface.rs` `button`), FileWarning·FileQuestion(`APP/preview_status.rs` `file_icon`), TableProperties(`APP/preview_spreadsheet_surface.rs` `empty`), Music(`APP/preview_web_media.rs` `AUDIO_TEMPLATE`의 lucide path).

### 3.5 범위 밖 최소 수정: 시작 배너(commands-ui-83)

- 증상: `explorer_views_tests::실제_app은_시작_때_…_배너를_보인다` 2건이 단독 재실행에서도 실패. 첫 프레임 출력에 배너 글자가 없음.
- 원인: 배너 `egui::Area`는 처음 보이는 pass가 크기 측정(보이지 않음) pass이고 egui는 다시 그리기만 요청합니다. 지금까지는 같은 프레임의 welcome 단축키 `egui::Grid`가 discard를 요청해 두 번째 pass에서 보였는데, 앞 묶음(controls-2, card 이전)이 Grid를 없애 첫 프레임에 배너가 사라졌습니다(진단: 첫 프레임 완료 pass 1, 두 번째 프레임에는 배너 있음).
- 수정: `APP/status-error-banner.rs` `show`가 배너 Area 상태가 없을 때(`AreaState::load` 없음) `request_discard`를 부릅니다(`SIZING_DISCARD_REASON`). 원본도 첫 렌더에 배너를 보입니다.

## 4. 원본과 다르게 둔 점(근거)

1. 열기·닫기 전환: 원본은 방향별 2px slide + fade + zoom 95%(열기·닫기). native는 egui Popup(Area) 기본 fade-in만 있고 zoom·slide·닫힘 fade가 없습니다. popover(75)와 branch switcher popup(dialogs 묶음 4절 3)과 같은 처리입니다.
2. 넘침 스크롤: 원본 Content는 `max-h-(--radix-…-available-height) overflow-y-auto scrollbar-hidden`. 처음 작성 때 "공용 `content`에는 세로 스크롤이 없습니다(앱 메뉴는 화면보다 짧음)"라고 적었으나 틀린 근거였습니다(허용 최소 창 높이 480과 앱 검사 창 700에서도 탐색기 파일 행 메뉴가 넘침). 리뷰 수정에서 스크롤을 넣었고 남은 차이는 8.2절에 있습니다. 항목 수가 많은 breadcrumb는 자체 가상 스크롤을 유지합니다.
3. 포인터가 메뉴 밖으로 나가면 Radix는 항목 focus를 내용으로 되돌리지만 native는 마지막 focus 항목의 강조가 남습니다. hover와 focus가 다른 두 항목이면 둘 다 강조됩니다(터미널 메뉴는 원래 구현대로 포인터 focus를 하지 않음).
4. 열면 내용에 주는 focus와 하위 메뉴 첫 항목 focus는 Area 크기 측정 pass를 지난 다음 pass에 적용됩니다(한 프레임 늦음). 터미널 메뉴는 자체 대기 표시(`split_focus_pending`)로 원래 동작 그대로입니다.
5. 바깥 클릭으로 닫힐 때는 focus를 연 컨트롤로 돌려주지 않습니다(클릭한 곳이 focus를 가짐). 항목 선택·Escape는 돌려줍니다.
6. `inset`은 원본 소비자가 없지만 사양 (d)에 있어 그대로 두었습니다(2.6 (a)상 대상 아님).

## 5. 남은 범위

- 72·74·98 행 자체의 남은 일은 없습니다. 처음 작성 때도 이렇게 적었으나 그때는 Welcome 버튼·최근 항목 아이콘(98)과 메뉴 넘침 스크롤(72·74)이 빠져 있었습니다. 리뷰 수정(8절) 뒤 기준입니다.
- 편집기 우클릭 메뉴(`UI/editor-context-menu-widget.rs`)와 sticky scroll 메뉴(`UI/editor-sticky-scroll.rs`)는 원본도 Monaco 자체 메뉴라 대상이 아닙니다(16 문서 3.5절 72 (b)).

## 6. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`.

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-30-lucide-menu-icons.mjs <메인 node_modules>` | `25 icons` 생성 |
| UI `--features native-host,inspection --lib -- ui_menu lucide_icons`(첫 실행) | 3 passed, 5 failed: 비활성 글자 이중 50%(disabled painter가 이미 흐림 → 직접 곱하기 제거), 크기 측정 pass의 focus 요청이 버려짐(→ 상호작용 가능한 pass까지 대기), 하위 메뉴 첫 focus 한 프레임 늦음(검사에 프레임 추가) |
| 같은 필터(수정 뒤) | 8 passed |
| 앱 `--test terminal-host -- terminal_menu --test-threads=2`(터미널 이전 뒤) | 16 passed |
| UI `--lib --test workbench`(셸 이전 뒤) | 287 / 47 passed |
| 앱 `--lib -- project_rail_tests tab_menu_tests auxiliary_window_tests claude_history_tests --test-threads=2` | 28 passed |
| 앱 `--lib -- explorer 탐색기 …`(탐색기 이전 뒤, 휴지통 3개 `--skip`) | 51 passed, 2 failed(3.5절 배너 2건) → 단독 재실행도 실패(결정적) → 수정 뒤 54 passed |
| 앱 `--lib -- domains::git navigation_icons git_scm git_graph …`(git 이전 뒤) | 74 passed, 2 failed(그래프 검사가 메뉴 항목을 `Role::Button`으로 찾음 → 원본 `menuitem` 역할 `menu_item` 도우미로 교체) → `graph_tests` 6 passed |
| 앱 `--lib -- search_panel` | 60 passed |
| 앱 `--lib -- breadcrumb 이름_키검색 symbol_outline` | 16 passed |
| 앱 `--lib -- 탐색기_메뉴는_공용_메뉴_틀`(새 검사) | 1차 실패(popup fade-in 중 색), 2차 실패(틀이 `Shape::Vec` 안), 3차 1 passed |
| workbench `-- welcome`(Clock 단언 추가) | 1차 실패(Image는 `Shape::Rect` + brush로 그려짐) → 수정 뒤 47 passed |
| UI `cargo fmt -- --check -l`, 앱 `cargo fmt -- --check -l` | `cargo fmt` 뒤 둘 다 차이 없음 |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `editor-code-actions.rs` `is_applying`, `application-inlay-hints-tests.rs`, vendor) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과 |
| UI `--lib --test workbench --test settings-code-controls --test snippet-editor`(마지막) | 287 / 1 / 18 / 47 passed |
| 앱 `--lib -- domains::commands::tests string_audit project_rail tab_menu auxiliary_window explorer 탐색기 domains::git navigation_icons search_panel breadcrumb symbol_outline status_error_banner terminal open_path system_usage error_boundary command_dispatch keybinding --test-threads=2` + 휴지통 3개 `--skip` | 329 passed |
| 앱 `--test terminal-host -- --test-threads=2`(마지막) | 55 passed |
| `git status --short` | `Cargo.toml`·`Cargo.lock` 변경 없음 |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle이 실패하는 환경 원인, 이번 변경과 무관, 메인 병합 게이트), `native/taide-native-app/tests/explorer-delete.rs`(실제 휴지통, 메인 병합 게이트), 앱 lib 필터 없는 전체 실행(메인 병합 게이트). 메인 2026-11-30 `ui_dialog` `focus_first` 수정은 건드리지 않았습니다(대화상자 이전 없음).

새 검사:

- UI `ui_menu::tests::{메뉴_항목은_원본_크기와_destructive_focus_배경_10퍼센트와_오른쪽_shortcut과_비활성_50퍼센트로_그린다, 구분선과_label과_틀은_원본_토큰과_간격을_쓴다, 메뉴_키보드는_열면_내용에_focus를_주고_비활성을_건너뛰며_끝에서_순환하지_않는다, 메뉴_typeahead는_1초_안의_글자를_누적하고_비활성_항목을_건너뛴다, 하위_메뉴는_오른쪽_화살표로_열어_첫_항목에_focus를_주고_왼쪽_화살표로_닫아_trigger로_돌아온다, 메뉴_항목을_고르면_닫고_열기_전_focus로_돌아간다}`
- UI `lucide_icons::tests::{lucide_아이콘은_모두_배율별로_비지_않은_서로_다른_raster를_만든다, lucide_아이콘은_같은_배율에서_다시_그려도_texture를_새로_만들지_않는다}`
- App `explorer_search_tests::실제_app_탐색기_메뉴는_공용_메뉴_틀과_menuitem_역할과_단축키와_destructive_삭제와_화살표_이동을_쓴다`(실제 경로: `NativeApplication` → 탐색기 행 우클릭 → 공용 메뉴, 틀 색·`MenuItem` 역할·삭제 destructive 색·`⌘⌫` muted·높이 32·↓↓로 New Folder focus)
- workbench `welcome는_최근_프로젝트_…`에 Clock 14px·gap 6 단언 추가
- 실패 먼저 확인: `ui_menu` 검사는 구현과 같은 묶음에서 작성해 위 표의 1차 실패가 그 단계입니다. App 탐색기 검사와 welcome Clock 단언은 구현 뒤 작성했습니다(구현 전 코드는 메뉴 항목이 `Role::Button`·글자색 egui `error_fg_color`이고 welcome에 아이콘이 없어 실패하는 것이 코드상 명확).

## 7. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `APP/terminal_surface.rs` | terminal-agent(메뉴 함수는 이 lane) | 메뉴 함수만 | 72 (d) 키보드 이동, lane 지시 |
| `APP/explorer.rs`, `APP/search-panel.rs` | explorer-search | 메뉴 그리기만 | 72·74 소비 화면 |
| `APP/breadcrumb-menu.rs`, `APP/symbol-outline.rs` | editor | breadcrumb 틀·행 그림·typeahead, 쓰이지 않게 된 색 3개 | 74 소비 화면 |
| `APP/git-scm.rs`, `APP/git-graph.rs`, `APP/navigation-icons.rs`(+tests), `APP/application-git-graph-tests.rs` | git | 메뉴 그리기, 쓰이지 않게 된 아이콘 3종, 검사 도우미 역할 | 72 git 소비 화면(lane 지시: git 소비자 함께 이전) |
| `APP/status-error-banner.rs` | commands-ui(83) | 첫 표시 discard 1줄 | 3.5절 회귀 수정 |
| `APP/application-explorer-search-tests.rs` | explorer-search | 검사 1건 추가 | 72 소비 화면 대표 단언 |
| `UI/tests/workbench.rs` | shell | 단언 추가 | 98 Clock |

## 8. 리뷰 수정(2026-11-30)

commands-widgets lane 리뷰의 차단 1건·과대 판정 3건·비차단 9건을 실제 코드로 확인했습니다.

### 8.1 차단: Welcome 아이콘(98, 68)

- 확인: 결함이 맞습니다. 원본 `src/features/welcome/welcome-screen.tsx` 56~66은 버튼마다 `FolderOpen`·`FileText`·`Terminal`(크기 미지정이라 `size-4` 16px, `has-[>svg]:px-3`), 80~100은 root 누락 최근 항목 둘째 줄 앞에 `TriangleAlert size-3`(12px) + `gap-1`(4px)입니다. `UI/shell.rs` Welcome 버튼은 `Spec::new`만 써서 글자만 그렸고, 최근 항목은 경고 글자 접두만 있었습니다. `Lucide::TriangleAlert`는 만들어 두고 쓰지 않았습니다.
- 함께 드러난 기존 결함(HEAD부터 있던 것): `welcome_recent_row`가 이름과 경로를 한 `LayoutJob`에 넣고 `TextWrapping::truncate_at_width`(`max_rows` 1)로 감싸, 둘째 줄(경로와 root 누락 문구)이 epaint `rows_from_paragraphs`에서 잘려 그려지지 않았습니다. 기존 workbench 단언은 `galley.text()`(잘린 행까지 포함한 job 원문)만 비교해 이를 잡지 못했습니다. 같은 함수를 쓰는 사이드바 프로젝트 추가 메뉴 최근 항목(원본 `src/features/project/sidebar-add-project-menu.tsx` 60~78, 같은 두 줄 + `TriangleAlert size-3`)도 같았습니다.
- 구현:
  - `UI/lucide-icons.rs`: `Lucide::FileText`(`RES/problems/file-text.svg` 재사용, lucide-react v1.28.0 `file-text.mjs` `__iconNode` path 5개와 같음) → 45종.
  - `UI/shell.rs` Welcome 버튼 3개: `Spec::icon(lucide_icons::image(.., 16, ..), None)`. `ui_button`이 아이콘이 있으면 좌우 여백 12(`has-[>svg]:px-3`), 아이콘 16, gap 8, 아이콘을 글자색으로 tint합니다.
  - `welcome_recent_row`: 이름과 세부 줄을 따로 배치합니다. 이름은 Welcome에서 줄바꿈(원본 `<span>`에 truncate 없음), 메뉴에서 truncate(원본 `w-full truncate`, 인자 `truncate_name`). 세부 줄은 경고 폭(12 + 4)을 뺀 폭에서 truncate. egui `Button`에 그 크기의 custom atom 하나를 주고, atom rect에 이름 → `TriangleAlert` 12px(세부 줄 세로 가운데, `muted`) → 세부 글자를 그립니다. 비활성 50%는 `add_enabled_ui`의 disabled painter가 아이콘까지 함께 흐립니다(원본 `aria-disabled:opacity-50`은 버튼 전체). accesskit 이름은 이전과 같은 `이름\n세부`입니다.
- 정정: controls-2 QA 4절 2의 "shell에 아이콘 그림 경로가 없다"는 사실이 아니었습니다(같은 `shell.rs`가 이미 `lucide_icons::image(Lucide::Clock)`을 썼음). 그 문서를 고쳤습니다.
- 판정 근거의 한계: 98 complete는 대조표(파일 존재)와 이번에 고친 Welcome·사이드바 최근 항목 화면 단언에 근거합니다. 리뷰가 지적한 화면 밖의 모든 native 화면을 원본 `lucide-react` import와 하나씩 다시 대조하지는 않았습니다. 같은 성격의 누락이 더 발견되면 98을 partial로 내려야 합니다.

### 8.2 과대 판정: 72·74 넘침 스크롤

- 확인: 지적이 맞습니다. 4절 2의 근거 "앱 메뉴는 화면보다 짧음"은 틀렸습니다. 수정 전에는 메뉴가 창보다 길면 Area가 창 위쪽에 붙고 아래 항목이 창 밖으로 잘렸습니다(UI 새 검사의 수정 전 실패: 240px 창에서 메뉴 높이 394).
- 원본 기준 다시 확인: Radix popper는 floating-ui `size` 미들웨어의 available height를 씁니다. context menu(`side='right' align='start'`, 포인터 위치)는 정렬 축(세로)에 `shift`가 켜져 있어 available height가 창 전체 높이이고 메뉴는 창 안으로 밀립니다. dropdown(`side='bottom'`)은 flip 뒤 열린 쪽 공간입니다.
- 구현(`UI/ui-menu.rs`): `content`(최상위 Content)만 항목을 `ScrollArea::vertical()`로 감쌉니다. 높이는 `max_height`와 `min_scrolled_height`를 모두 창 높이 − (p-1 4 + border 1) × 2로 두어, 내용이 그보다 길 때만 그 높이로 스크롤하고 짧으면 내용 높이입니다. 스크롤바는 `AlwaysHidden`(`scrollbar-hidden`)입니다. 원본 SubContent는 `overflow-hidden`이라 하위 메뉴는 감싸지 않습니다(`scope`의 `scrolls` 인자). 키보드로 focus가 바뀐 항목은 `scroll_to_me(None)`(브라우저 `focus()`처럼 보일 만큼만)으로 보이게 합니다. focus 변화는 `Level::drawn_focus`(지난 pass에 그린 focus)로 감지합니다.
- 구현 중 실패 2건: (1) egui `gained_focus()`로 스크롤을 걸었더니 End 뒤에도 마지막 항목이 보이지 않았습니다. `navigate`가 항목을 그린 뒤 같은 pass에서 focus를 옮겨, 다음 pass에는 이미 `gained_focus()`가 false입니다 → `drawn_focus` 비교로 교체. (2) `max_height`만 두었더니 ScrollArea가 Area의 남은 높이(anchor 아래 공간)로 줄어, workbench 탭 메뉴 검사 3건(`탭_메뉴는_…`·`탭_메뉴와_빈공간_메뉴는_…`)과 App `실제_app_탐색기_메뉴는_공용_메뉴_틀과_…`(700px 창, Delete가 접힘 아래)가 실패했습니다. 원본 context menu는 창 전체 높이를 쓰므로 `min_scrolled_height`를 더해 메뉴가 창 높이까지 자라고 Area constrain이 창 안으로 밀게 했고, 세 검사와 기존 App 검사는 바꾸지 않고 통과합니다.
- 원본과 남은 차이: dropdown은 Radix가 flip 뒤 열린 쪽 공간을 쓰지만 native는 창 전체 높이를 쓰고 Area가 메뉴를 창 안으로 밀어 trigger를 덮을 수 있습니다(egui Popup의 정렬 대안 선택은 유지). 터미널 메뉴(`APP/terminal_surface.rs`)는 `content`를 쓰지 않는 자체 그림이라 이번 스크롤 밖이고, 항목 7개 + 구분선이라 최소 창 높이 480에서 넘치지 않습니다. breadcrumb는 자체 가상 스크롤입니다.

### 8.3 비차단 반영

- `UI/project-group-dialog.rs`: 확인 버튼 `enabled`를 TextEdit 뒤(footer 직전)에서 계산합니다(`can_confirm(is_pending, name)`). 검사 `새_그룹_dialog는_…`에 "입력한 그 프레임에 만들기 활성" 단언을 더했고 수정 전 실패를 확인했습니다. 대화상자 묶음 QA에도 적었습니다.

### 8.4 반영하지 않은 비차단(사유)

- 쓰이지 않는 `Lucide` 8종(ChevronLeft·FileQuestion·FileWarning·Music·TableProperties·Type·ZoomIn·ZoomOut)과 그 SVG: SVG 파일 삭제는 이 lane 셸 규칙(rm 금지)으로 할 수 없고, variant만 지우면 대조표가 쓰이지 않는 SVG를 계속 세어 더 나쁩니다. 메인 판단(삭제 + 대조표 스크립트가 path 이식을 인정)으로 넘깁니다. `ui_menu::Item::inset`, `metrics::scroll_percent`, `ui_button::Size::IconXs`, `ui_scroll::Orientation::{Horizontal, Both}`도 그대로 둡니다(사양 항목, 소비자 0).
- 공용 닫힘 전환 중 입력 차단(67·73)과 Presences 수명·복제 비용: 공용 대화상자 검사의 기대 동작 변경을 동반하는 별도 작업입니다. 67·73은 partial 그대로입니다.
- git 소비자 남은 것(파일 이력 drawer, `git-scm.rs`·`git-graph.rs` egui Button): 68·73 partial 그대로입니다.
- `tests/explorer-delete.rs` 첫 검사: 실행하지 않았습니다(실제 휴지통 검사와 같은 파일, 메인 병합 게이트).

### 8.5 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`, UI는 `--features native-host,inspection`.

| 명령 | 결과 |
| --- | --- |
| UI `--test workbench -- welcome는_최근 rail_추가메뉴는`(단언 추가, 구현 전) | 2 failed(`one TriangleAlert for the root-missing row: []`) |
| 같은 필터(구현 1차: 한 galley + leading space) | 2 failed(`galley.rows` 1개 → 둘째 줄이 잘려 그려지지 않던 기존 결함 발견) |
| UI `--test workbench -- welcome rail_추가메뉴는`(이름·세부 줄 분리 뒤) | 5 passed, 1 failed(outline 버튼 왼쪽 여백 13 = border 1 + px-3 12가 CSS border-box와 같음 → 단언을 border 포함으로 고침) |
| UI `--test workbench` | 47 passed |
| 앱 `--lib -- welcome error_boundary --test-threads=2`(새 App welcome 검사) | 1차 컴파일 오류(`Project` import) → 11 passed |
| UI `--lib -- ui_menu`(새 스크롤 검사, 구현 전) | 6 passed, 1 failed(`max-h available height: [[0 0] - [138 394]]`) |
| 같은 필터(구현 1차, `gained_focus`) | 6 passed, 1 failed(`End scrolls the last item into view`) → `drawn_focus` 뒤 7 passed |
| 앱 `--lib -- 탐색기_메뉴 창보다_긴_탐색기_메뉴 --test-threads=2` | 2 failed: 새 검사는 틀 찾기가 다른 rect(같은 색 카드)를 골라 실패 → 항목을 담은 틀로 고침, 함수 이름 대문자 `End` 경고 → `end`로 바꿈. 기존 `실제_app_탐색기_메뉴는_…`은 "faded in" 실패, 단독 재실행(`--test-threads=1`)도 실패(결정적) |
| UI `--lib --test workbench --test settings-code-controls --test snippet-editor` | 288 / 1 / 18 passed, workbench 44 passed 3 failed(탭 메뉴: 뒤쪽 항목이 접힘 아래) → `min_scrolled_height` 추가 |
| UI `--lib --test workbench`(추가 뒤) | 288 / 47 passed |
| 앱 `--lib -- 탐색기_메뉴 --test-threads=2`(기존 검사는 원래 코드 그대로) | 2 passed |
| UI `--lib -- 새_그룹_dialog는`(단언 추가, 수정 전) | 1 failed(`the typed name enables Create in the same frame`) → 수정 뒤 `-- project_group` 5 passed |
| 앱 `--lib -- domains::commands::tests string_audit project_rail tab_menu auxiliary_window explorer 탐색기 domains::git git_scm git_graph navigation_icons search_panel breadcrumb symbol_outline status_error_banner terminal open_path system_usage error_boundary command_dispatch keybinding welcome --test-threads=2` + 휴지통 검사 3개 `--skip` | 358 passed(`string_audit` 포함) |
| 앱 `--test terminal-host -- terminal_menu --test-threads=2` | 16 passed |
| UI `--test settings-code-controls --test snippet-editor`(마지막) | 1 / 18 passed |
| UI `cargo fmt -- --check -l` | `cargo fmt` 뒤 차이 없음(이번에 고친 세 파일만 정렬) |
| 앱 `cargo fmt -- --check -l` | 차이 없음 |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `editor-code-actions.rs` `is_applying`, `application-inlay-hints-tests.rs`, `zen.rs`, vendor) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib`(마지막 UI 수정 뒤 다시) | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| `git status --short`(Cargo·remote-web 경로) | `Cargo.toml`·`Cargo.lock`·`native/taide-remote-web` 변경 없음 |

새 검사와 바꾼 검사:

- UI `ui_menu::tests::창보다_긴_메뉴는_창_높이_안에서_세로로_스크롤하고_키보드로_focus한_항목을_보이게_한다`(240px 창, 12항목 dropdown: 메뉴가 창 안, 마지막 항목은 처음엔 접힘 아래, End 뒤 메뉴 안에 보임, 첫 항목은 가려짐, 휠로 첫 항목 복귀). 검사 harness에 `screen` 필드를 더했습니다(기본 800 정사각형 그대로).
- App `explorer_search_tests::실제_app_창보다_긴_탐색기_메뉴는_창_안에서_세로로_스크롤하고_end_키로_마지막_항목을_보인다`(실제 경로: `NativeApplication` → 탐색기 행 우클릭 → `ui_menu::context_menu` → `content`, 400px 창: 틀이 창 안, End로 focus한 마지막 `MenuItem`이 틀 안).
- App `error_boundary_tests::실제_app_welcome은_버튼_lucide_아이콘과_root누락_최근항목의_경고_아이콘을_그린다`(실제 경로: `NativeApplication` → `NativeShell::show` → `welcome`, 데이터 디렉터리의 프로젝트 파일 root가 없는 최근 항목: FolderOpen·FileText·Terminal 16px texture 각 1개, TriangleAlert 12px 1개). 구현 뒤 작성했고, 구현 전 코드는 Welcome에 이 texture가 없어 실패하는 것이 코드상 명확합니다(UI workbench 단언의 구현 전 실패가 같은 경로).
- workbench `welcome는_최근_프로젝트_…`: 버튼 아이콘 texture·16px·글자와 gap 8·버튼 왼쪽 여백(12 + outline border 1), 최근 항목 두 줄이 잘리지 않고 세부 줄이 이름 바로 아래, TriangleAlert 12px 위치·gap 4·세로 가운데. 이전의 한 galley 원문 비교(`"beta\napp.recentProjectRootMissing /work/beta"`)는 잘린 행도 통과시켜 결함을 가렸으므로 줄별 단언으로 바꿨습니다(기대값은 같은 글자).
- workbench `rail_추가메뉴는_…`: 같은 줄별 단언과 delta 행 TriangleAlert.
- `project_group_dialog::tests::새_그룹_dialog는_…`: 입력한 프레임의 만들기 활성.

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle이 실패하는 환경 원인, 이번 변경과 무관, 메인 병합 게이트), `native/taide-native-app/tests/explorer-delete.rs`(실제 휴지통, 메인 병합 게이트), 앱 lib 필터 없는 전체 실행(메인 병합 게이트), 공용 crate `taide-git` 검사(이번 변경과 무관).

### 8.6 이번 수정에서 건드린 파일

| 파일 | 수정 | 사유 |
| --- | --- | --- |
| `UI/shell.rs` | Welcome 버튼 아이콘, `welcome_recent_row`(인자 `truncate_name` 추가, 두 호출처), 상수 4개 | 98·68 차단, 74 사이드바 최근 항목 |
| `UI/lucide-icons.rs` | `FileText` 추가(45종) | 98 |
| `UI/ui-menu.rs`, `UI/ui-menu-tests.rs` | `content` 스크롤, `Menu::scroll_to`, `Level::drawn_focus`, `scope`의 `scrolls` 인자, 검사 harness `screen` | 72·74 과대 판정 |
| `UI/project-group-dialog.rs`, `UI/project-group-dialog-tests.rs` | `can_confirm` 위치 | 비차단(73 소비 화면) |
| `UI/tests/workbench.rs` | welcome·rail 단언과 도우미 4개 | 98·74 |
| `APP/application-error-boundary-tests.rs` | 끝에 검사 1건 | 98·68 App 경로(이 파일에 실제 App welcome fixture가 있음) |
| `APP/application-explorer-search-tests.rs` | 끝에 검사 1건(기존 검사는 그대로) | 72 App 경로 |
