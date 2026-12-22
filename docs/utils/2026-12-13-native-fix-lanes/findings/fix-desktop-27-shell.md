# fix-desktop-27-shell 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 20건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## shell-2: 사이드바(파일·검색·Git·Outline) — 사이드바 본문 바탕색

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/widgets/explorer/explorer-panel.tsx:176): 패널 전체 bg-explorer-background(explorer.background)
- native(native/taide-native-ui/src/shell.rs:694): 패널 바탕을 colors.sidebar = appSidebar.background 로 칠함. 보기 전환 줄만 explorer.background(symbol-sidebar.rs 250). 파일 트리(explorer.rs)는 따로 바탕을 칠하지 않음
- 보이는 차이: 두 토큰이 다른 내장 테마 22개(One Dark Pro, Dracula, Catppuccin 4종, GitHub Dark/Light, Darcula, Monokai, Kanagawa Wave 등)에서 파일 트리 바탕이 rail 색으로 나오고 전환 줄과 본문 사이에 색 경계가 보임. 예: One Dark Pro 원본 #21252b, native #282c34. 두 값이 같은 테마에서는 차이 없음
- 수정 제안: ShellColors 에 explorer.background 를 더해 explorer_panel 의 Frame fill 에 사용(메인 slot 과 보조 창이 같은 함수)
- 검증 근거: shell.rs 694가 탐색기 패널을 appSidebar.background로 칠하고 explorer.rs는 패널 바탕을 따로 칠하지 않습니다. 내장 테마 47개 중 22개에서 두 값이 다른 것을 테마 JSON으로 다시 셌습니다.
- 검증자의 정정(수정 제안보다 우선): 두드러짐은 medium으로 낮춥니다. 기본 테마 taide-dark/taide-light는 두 값이 같아(#181825 등) 다른 테마를 고른 경우에만 보입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs, native/taide-native-ui/src/presentation.rs

## sidebarPanels-1: 탐색기 파일 트리 — 트리와 머리 줄의 바탕색

- 판정: 확인, 두드러짐 high, 종류 color
- 원본(old-taide/src/widgets/explorer/explorer-panel.tsx:176): 패널 전체 bg-explorer-background = explorer.background. 트리 스크롤 영역도 같은 색(src/features/explorer/file-tree.tsx 357행)
- native(native/taide-native-ui/src/shell.rs:694): 패널 바탕을 colors.sidebar = appSidebar.background로 칠함. explorer.background는 보기 전환 줄 36px(symbol-sidebar.rs 250행)에만 칠하고, explorer.rs의 머리 줄·트리·폴더 없음 안내는 바탕을 칠하지 않음
- 보이는 차이: 두 색이 다른 테마에서는 파일 트리 전체의 바탕이 원본과 다르고, 위의 보기 전환 줄과 색이 달라 띠처럼 보입니다. 내장 테마 파일 47개 중 22개가 해당합니다. 예: one-dark-pro #21252b 대신 #282c34, dracula #21222C 대신 #343746, catppuccin-mocha #181825 대신 #11111b. 기본 테마 taide-dark는 두 값이 #181825로 같아 보이지 않습니다.
- 수정 제안: shell.rs explorer_panel의 바탕을 explorer.background로 바꿉니다(ShellColors에 토큰 추가). 또는 explorer.rs가 머리 줄과 트리 영역에 그 색을 먼저 칠합니다. 검색·outline은 스스로 panel.background를 칠하므로 영향이 없습니다.
- 검증 근거: shell.rs 694가 패널 전체를 colors.sidebar(=appSidebar.background, presentation.rs 151)로 칠합니다. explorer.rs에는 행 채움(1559) 말고 영역 바탕을 칠하는 곳이 없고, explorer.background는 symbol-sidebar.rs 250의 36px 전환 줄에만 칠합니다. 원본은 explorer-panel.tsx 176과 file-tree.tsx 357이 bg-explorer-background입니다. 내장 테마 47개를 직접 세어 22개에서 두 값이 다름을 확인했습니다. git 패널은 explorer.background를 스스로 칠하므로(git-scm.rs 171, 1156) 해당 없습니다.
- 검증자의 정정(수정 제안보다 우선): shell.rs의 공용 프레임을 바꾸면 ShellColors 토큰 추가와 그 구조체를 만드는 검사 수정이 필요합니다. explorer.rs가 머리 줄, 트리, 폴더 없음 안내 영역을 explorer.background로 먼저 칠하는 편이 범위가 작습니다. 기본 테마에서는 보이지 않습니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer.rs

## shell-3: 탭 줄 — 탭이 없는 빈 곳과 + 칸의 바탕색

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/widgets/editor-area/pane-tab-bar.tsx:263): bg-tab-bar-background(tabBar.background), + 칸은 281행 같은 색
- native(native/taide-native-ui/src/shell.rs:2068): 막대 전체를 tabBar.tabInactiveBackground 로 칠함
- 보이는 차이: 두 색이 다른 내장 테마 14개(Catppuccin 4종, Darcula, Dracula, Kanagawa Wave, Monokai, Night Owl, Solarized Light, VS Code Abyss·Monokai Dimmed·Red·Tomorrow Night Blue)에서 빈 곳이 비활성 탭과 같은 색이 되어 탭 끝이 구분되지 않음. 예: Dracula 원본 #191A21, native #21222C
- 수정 제안: ShellColors 에 tabBar.background 를 더해 막대 바탕에 쓰고, 비활성 탭은 tab_face 가 지금처럼 자기 색을 칠하게 둠
- 검증 근거: shell.rs 2068이 막대 전체를 tabInactiveBackground로 칠하고, 원본 263·281행은 tabBar.background입니다. 14개 테마에서 다릅니다. fix-desktop-20 shell-tabs-rail QA 6절은 '고치지 않은 후보'이지 결정이 아닙니다.
- 검증자의 정정(수정 제안보다 우선): 두드러짐 medium. 기본 테마는 두 값이 같습니다. catppuccin 4종 등에서는 보입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs, native/taide-native-ui/src/presentation.rs

## shell-4: 제목 줄(메인·보조 창) — 탭 제목, 프로젝트 이름, branch 글자 크기

- 판정: 확인, 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/window/title-bar.tsx:19): text-xs = 12px / 줄 높이 16px
- native(native/taide-native-ui/src/shell.rs:1160): 크기 지정이 없어 TextStyle::Body 13px(presentation.rs 19 BODY_FONT_SIZE). 보조 글 1170행, branch 1188행도 13px
- 보이는 차이: 창 맨 위 글자가 원본보다 1px 크고 전체 폭이 약 8% 넓음. 12px 로 맞춘 탭 제목과도 크기가 다름. 항상 보이는 자리
- 수정 제안: 세 글에 .size(12.0)과 line_height 16을 지정. lane 20 의 탭 제목 결함과 같은 원인
- 검증 근거: 원본 title-bar.tsx 19는 text-xs(12/16)이고, shell.rs 1150-1220은 크기 지정 없이 TextStyle::Body 13px(presentation.rs 19, 282)를 씁니다.
- 검증자의 정정(수정 제안보다 우선): 항상 보이지만 차이는 1px이라 medium으로 둡니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-5: 탭 줄 — 탭 위의 마우스 커서

- 판정: 확인, 두드러짐 medium, 종류 behavior
- 원본(old-taide/src/features/tab/tab-item.tsx:51): cursor-pointer(손가락)
- native(native/taide-native-ui/src/shell.rs:2338): tab-surface 가 Sense::CLICK 만 갖고 커서를 정하지 않음. shell.rs·tab-drag.rs 에 PointingHand 가 없고 interact_cursor 도 설정하지 않아 화살표
- 보이는 차이: 탭에 포인터를 올려도 손가락으로 바뀌지 않음. 커서 lane(6·10·12)의 표에 탭 항목이 없음
- 수정 제안: 탭 상자 hover 에 PointingHand 를 냄. 닫기 버튼 위의 커서는 원본 button 요소의 브라우저 기본값이라 함께 확인
- 검증 근거: 원본 tab-item.tsx 51은 cursor-pointer입니다. native의 tab-surface와 제목 Button은 커서를 내지 않고 visuals.interact_cursor도 설정되어 있지 않습니다(설정 지점 없음).
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-6: 탭 줄 — + 버튼 hover

- 판정: 확인, 두드러짐 medium, 종류 state
- 원본(old-taide/src/features/tab/tab-bar-add-menu.tsx:9): hover:bg-app-sidebar-item-hover, hover:text-app-foreground, 24px, rounded-sm 4px
- native(native/taide-native-ui/src/shell.rs:2157): Button::new("").frame(false), 그림은 항상 colors.muted. hover 에 배경도 색 변화도 없음
- 보이는 차이: 포인터를 올려도 반응이 없어 누를 수 있는 자리로 보이지 않음
- 수정 제안: hover 때 24px 상자에 appSidebar.itemHover 를 반지름 4로 칠하고 그림을 app.foreground 로 바꿈
- 검증 근거: shell.rs 2155-2178은 Button::new("").frame(false)에 muted 색 Plus만 그립니다. 원본은 hover 배경과 전경색 변화가 있습니다. QA 6절의 미수정 후보입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-7: rail — 프로젝트 추가(+) 버튼 hover

- 판정: 확인, 두드러짐 medium, 종류 state
- 원본(old-taide/src/features/project/sidebar-add-project-menu.tsx:17): hover:bg-app-sidebar-item-hover, 40px, rounded-md 6px(글자색은 그대로)
- native(native/taide-native-ui/src/shell.rs:1447): Button::new("").frame(false), hover 배경 없음. 같은 rail 의 설정 버튼(1266행)은 배경이 있음
- 보이는 차이: 설정 버튼과 프로젝트 아이콘은 hover 배경이 생기는데 + 만 반응이 없음
- 수정 제안: 설정 버튼과 같은 방식으로 hover 때 itemHover 를 반지름 6으로 칠함
- 검증 근거: add_project_menu는 hover 배경이 없고 같은 rail의 설정 버튼은 item_hover를 칠합니다. 원본 sidebar-add-project-menu.tsx 17은 hover 배경이 있습니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-8: 탭 줄 — + 칸의 우클릭 범위

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/editor-area/pane-tab-bar.tsx:278): + 칸 전체 32x36(px-1 + 24, h-9)이 우클릭 메뉴 대상
- native(native/taide-native-ui/src/shell.rs:2183): 24x24 버튼에만 context_menu
- 보이는 차이: + 주위 좌우 4px, 위아래 약 6px 을 우클릭하면 메뉴가 열리지 않음
- 수정 제안: 32x36 칸에 우클릭용 interact 를 먼저 두고 그 응답에 tab_bar_menu 를 연결
- 검증 근거: context_menu가 24x24 버튼 응답에만 연결되어 있고, 원본은 + 칸 전체를 TabBarContextMenu로 감쌉니다.
- 검증자의 정정(수정 제안보다 우선): 죽은 영역이 좌우 4px, 위아래 약 6px이라 low가 맞습니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-10: 환영 화면(빈 pane, Welcome 탭) — TAIDE 제목, 최근 프로젝트 이름, 테두리 버튼 글자색

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/widgets/editor-area/pane-node-view.tsx:177): pane 이 text-editor-foreground 라 색 지정이 없는 글이 editor.foreground 를 물려받음(프로젝트가 0개인 전체 화면만 app.foreground)
- native(native/taide-native-ui/src/shell.rs:2553): 어디서나 colors.foreground = app.foreground(이름 3300행, 버튼 tokens.foreground)
- 보이는 차이: 두 색이 다른 내장 테마 10개(Ayu 3종, Tokyo Night 3종, GitHub Dark/Light, Everforest Dark, Palenight)에서 제목과 이름이 원본보다 흐리거나 밝음. 예: Ayu Dark 원본 #bfbdb6, native #5a6378
- 수정 제안: target 이 Some 이면 제목·이름·Outline 버튼 글자에 editor_foreground 를 사용. 단축키 카드 안의 글은 app.foreground 유지
- 검증 근거: pane 안의 원본 welcome 글은 editor.foreground를 물려받고(pane-node-view.tsx 177, outline 버튼은 색 지정 없음), native는 colors.foreground(app.foreground)를 씁니다. 두 색이 다른 테마는 10개입니다.
- 검증자의 정정(수정 제안보다 우선): RailMenu 자리의 최근 항목 이름과 단축키 카드 글은 app.foreground를 그대로 둬야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-12: 탭·rail 끌기 — 옆 항목이 밀리는 움직임과 놓을 때의 움직임

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/tab/sortable-tab.tsx:101): useSortable 기본 transition: transform 200ms ease(@dnd-kit/sortable sortable.esm.js 377), DragOverlay 놓기 250ms ease(core.esm.js 3743). rail 은 sortable-project-icon.tsx 128
- native(native/taide-native-ui/src/tab-drag.rs:209): sorting_offset 을 같은 프레임에 그대로 적용, 놓으면 미리보기가 즉시 사라짐(project-drag.rs 447도 같음)
- 보이는 차이: 탭이나 프로젝트를 끌 때 옆 항목이 부드럽게 비키지 않고 순간 이동함. 빈 곳에 놓아도 제자리로 돌아가는 움직임이 없음. 2026-10-26 native-project-drag.md 의 '남은 범위'에 적힌 항목이 그대로 있음
- 수정 제안: 항목별 오프셋을 200ms ease 로 보간하고, 놓은 뒤 미리보기를 250ms ease 로 목적지까지 옮긴 뒤 지움. 동작 줄이기 설정에서는 즉시 적용
- 검증 근거: tab-drag.rs와 project-drag.rs에 보간이 없습니다. 2026-10-26-native-project-drag.md '남은 범위'는 미구현 기록이지 다르게 두는 결정이 아닙니다.
- 검증자의 정정(수정 제안보다 우선): 끄는 동안에만 보이는 움직임이라 low로 낮춥니다.
- 고칠 파일 후보: native/taide-native-ui/src/tab-drag.rs, native/taide-native-ui/src/project-drag.rs, native/taide-native-ui/src/shell.rs

## shell-13: 세 칸 이상 나눈 slot·pane — 분할선을 끌 때 다른 칸이 줄어드는 규칙

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/editor-area/pane-node-view.tsx:112): react-resizable-panels 4.12.2 adjustLayoutByDelta: 바로 옆 칸이 최소 120px 에 닿으면 그 다음 칸을 이어서 줄임. slot 은 shell-slot-tree-view.tsx 152
- native(native/taide-native-ui/src/split.rs:143): resized_pair 가 분할선 양쪽 두 칸만 바꾸고 옆 칸이 120px 이면 멈춤
- 보이는 차이: 가로로 셋 이상 나눈 화면에서 첫 분할선을 오른쪽으로 끌면 원본은 세 번째 칸까지 밀리는데 native 는 두 번째 칸이 최소가 되는 곳에서 멈춤
- 수정 제안: 끌기 시작 배치를 기준으로 이동량을 옆 칸부터 차례로 최소까지 나눠 주는 규칙으로 바꿈
- 검증 근거: split.rs resized_pair는 인접 두 칸만 바꿉니다. react-resizable-panels 4.12.2 dist의 adjustLayoutByDelta는 delta를 다 쓸 때까지 다음 칸으로 반복합니다(코드 확인).
- 검증자의 정정(수정 제안보다 우선): 세 칸 이상 나눈 경우에만 보이므로 low입니다.
- 고칠 파일 후보: native/taide-native-ui/src/split.rs, native/taide-native-ui/src/shell.rs

## shell-14: 사이드바와 편집기 — 창 크기를 바꿀 때의 사이드바 폭

- 판정: 확인, 두드러짐 medium, 종류 behavior
- 원본(old-taide/src/widgets/app-shell/project-shell.tsx:142): Panel defaultSize 240px 이지만 groupResizeBehavior 기본값이 preserve-relative-size 라 처음 비율을 유지(라이브러리 preserveFixedPanelSizes). 최소 180px, 최대 40%
- native(native/taide-native-ui/src/shell.rs:3568): ExplorerSplit.width 를 px 로 들고 있어 창 폭이 바뀌어도 240px 유지
- 보이는 차이: 창을 1400에서 1900으로 넓히면 원본 사이드바는 약 240에서 329px 로 늘지만 native 는 240px 그대로. slot 분할선을 끌 때도 같음
- 수정 제안: 원본대로 하려면 폭 대신 slot 폭 대비 비율을 저장. 고정 폭이 쓰기에는 더 나을 수 있어 메인이 유지 여부를 정하고 기록할 항목
- 검증 근거: project-shell.tsx 142-150의 Panel은 groupResizeBehavior 기본값 preserve-relative-size이고, native ExplorerSplit은 px 폭을 유지합니다. 이 차이를 정한 문서는 찾지 못했습니다.
- 검증자의 정정(수정 제안보다 우선): 유지할지는 메인 판단 항목입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-19: slot 머리 — 긴 프로젝트 이름과 닫기 버튼

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/shell-slot/shell-slot-header.tsx:47): 이름은 min-w-0 flex-1 truncate, 닫기 버튼 16px 은 shrink-0 이라 이름이 버튼 4px 앞에서 줄어듦
- native(native/taide-native-ui/src/shell.rs:1811): Label.truncate() 가 남은 폭 전체를 쓰고 그 뒤에 버튼을 놓음. 이름이 칸 폭 - 20 을 넘으면 버튼이 이름 끝 약 12px 위에 겹치고 최대 4px 이 오른쪽에서 잘림
- 보이는 차이: slot 을 좁히거나 이름이 길면 X 가 글자 위에 겹치고 오른쪽 끝이 잘림(최소 폭 120px 에서는 이름이 약 84px 을 넘을 때)
- 수정 제안: 이름을 그리기 전에 최대 폭을 남은 폭 - 20 으로 제한하거나 버튼을 오른쪽에서 먼저 배치
- 검증 근거: truncate Label이 남은 폭을 다 쓰면 egui layout(layout.rs 446-449)상 right_to_left 자식이 cursor(content.right+4)에서 시작해 버튼이 [right-12, right+4]에 놓입니다. child()의 clip rect가 오른쪽 4px을 자릅니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-20: 제목 줄 — 탭 제목, 구분 기호, 프로젝트 이름 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/window/title-bar.tsx:21): gap-1.5 = 6px(제목과 기호 사이), 28행 기호와 프로젝트 사이도 6px. 좁으면 제목과 프로젝트가 함께 줄어듦
- native(native/taide-native-ui/src/shell.rs:1170): " {} {}" 한 문자열의 공백 한 칸씩(13px 글꼴에서 약 3.6px). 좁으면 끝의 프로젝트 이름부터 잘림
- 보이는 차이: '—' 양옆이 원본보다 각각 약 2.4px 좁음
- 수정 제안: 세 조각을 따로 배치해 6px 간격을 둠(shell-4 와 함께 수정)
- 검증 근거: shell.rs 1170-1180은 " {} {}" 한 문자열이고 원본은 gap-1.5(6px)입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-23: 환영 화면 — 단축키 카드 제목 줄 높이

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/welcome/welcome-screen.tsx:112): CardTitle 의 leading-none 이 뒤의 text-xs 때문에 tailwind-merge 에서 지워져(font-size 가 leading 을 지움) 줄 높이 16px
- native(native/taide-native-ui/src/shell.rs:3166): 제목 줄 높이 14(WELCOME_CARD_ICON_SIZE), 글 줄 높이 12
- 보이는 차이: 카드가 원본보다 2px 낮고 제목 아래 내용이 2px 위에서 시작
- 수정 제안: 제목 줄 높이를 16, 글 줄 높이를 16 으로 하고 14px 아이콘을 세로 가운데에 둠
- 검증 근거: tailwind-merge 3.6.0의 conflictingClassGroups에서 font-size가 leading을 지워 줄 높이가 16입니다. welcome_card_title의 행 높이는 14입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-26: 분할선(slot, pane, 탐색기, Problems) — hover 색이 바뀌는 시간

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/features/split/pane-separator.tsx:18): transition-colors 150ms
- native(native/taide-native-ui/src/shell.rs:3957): is_divider_ring 결과로 색을 같은 프레임에 바꿈(탐색기 3733행, Problems 3891행도 같음)
- 보이는 차이: 선 위를 지날 때 색이 서서히 바뀌지 않고 바로 켜지고 꺼짐
- 수정 제안: button_color_motion::animate 로 border 와 ring 사이를 150ms 보간
- 검증 근거: pane-separator.tsx는 transition-colors(150ms)이고 shell.rs의 slot·pane, 탐색기, Problems 선은 같은 프레임에 색을 바꿉니다.
- 검증자의 정정(수정 제안보다 우선): 마크다운 분할선(editor-markdown.rs)도 같은 상태입니다. 동작 줄이기 설정을 지켜야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs, native/taide-native-app/src/editor-markdown.rs

## shell-27: Problems 패널 분할선 — 더블클릭

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/editor-area/editor-area.tsx:531): defaultSize 220px 이 있어 분할선을 더블클릭하면 220px 로 돌아감(라이브러리 onDocumentDoubleClick)
- native(native/taide-native-ui/src/shell.rs:3788): problems_resize 에 더블클릭 처리 없음. 탐색기 분리선(3655행)에는 있음
- 보이는 차이: Problems 높이를 바꾼 뒤 분할선을 더블클릭해도 기본 높이로 돌아가지 않음
- 수정 제안: explorer_resize 와 같은 조건으로 fraction 을 220 / extent 로 되돌림
- 검증 근거: 라이브러리의 dblclick 처리기가 defaultSize가 있는 패널을 되돌리고(dist 확인), problems_resize에는 더블클릭 분기가 없습니다.
- 검증자의 정정(수정 제안보다 우선): 같은 종류가 마크다운 분할선에도 있습니다(missed-terminalPreview-1).
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-28: rail — 프로젝트가 많아 넘칠 때

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/app-sidebar/app-sidebar.tsx:153): 스크롤 없음. 넘치면 아래로 이어지고 잘려 + 와 설정 버튼에 닿을 수 없음
- native(native/taide-native-ui/src/shell.rs:1297): egui ScrollArea::vertical 기본 막대(떠 있는 형태, hover 때 최대 10px)로 스크롤, 설정 버튼은 아래에 고정
- 보이는 차이: 많이 열면 40px 아이콘 열 위에 egui 기본 모양의 스크롤 막대가 겹쳐 나옴. 스크롤 자체는 원본보다 쓸 만한 동작이라 막대 모양만 다른 곳과 어긋남
- 수정 제안: 스크롤은 유지하고 막대를 숨기거나 ui_scroll 의 공용 막대로 교체
- 검증 근거: rail은 기본 ScrollStyle(floating, bar_width 10)의 ScrollArea를 그대로 씁니다. 막대 모양을 정한 문서는 없습니다.
- 검증자의 정정(수정 제안보다 우선): 스크롤 동작 자체는 fix-desktop-20 shell-tabs-rail QA 5절에 둔 차이로 적혀 있으니 유지합니다. 막대는 hover 때만 나타나고 평소 얇아 겹침은 작습니다. 프로젝트가 아주 많을 때만 해당합니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-31: 제목 줄, slot 머리, 환영 화면 단축키, 표시 편집 — 줄어든 글에 뜨는 도움말

- 판정: 확인, 두드러짐 low, 종류 extra
- 원본(old-taide/src/features/window/title-bar.tsx:23): truncate 만 있고 tooltip 이나 title 속성 없음
- native(native/taide-native-ui/src/shell.rs:1211): egui Label 기본값 show_tooltip_when_elided 가 켜져 있어 줄어든 글에 egui 기본 모양 도움말이 뜸. slot 머리 1812행, 단축키 설명 3228행도 같음
- 보이는 차이: 긴 제목 위에 포인터를 두면 앱의 다른 도움말과 모양이 다른 상자가 나옴
- 수정 제안: 해당 Label 에 show_tooltip_when_elided(false)를 지정하거나, 전체 이름을 보여 주기로 정하면 앱 공용 tooltip 으로 바꿈
- 검증 근거: egui Label은 show_tooltip_when_elided 기본 true(label.rs 42, 285)이고 원본 해당 span에는 title이 없습니다.
- 검증자의 정정(수정 제안보다 우선): 최근 프로젝트 행의 on_hover_text(root)는 원본 title에 해당하므로 남겨야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs

## shell-32: rail 끌기 — 끌리는 프로젝트 타일의 그림자

- 판정: 확인, 두드러짐 low, 종류 color
- 원본(old-taide/src/features/project/project-drag-preview.tsx:19): shadow-lg: 0 10px 15px -3px 과 0 4px 6px -4px, 검정 10%
- native(native/taide-native-ui/src/shell.rs:957): popup_shadow: 0 2px 8px, 테마 app.shadow 색
- 보이는 차이: 그림자가 아래로 덜 떨어지고 테마에 따라 더 진함. 2026-10-26 native-project-drag.md 의 남은 항목
- 수정 제안: zen.rs 의 안내 상자처럼 shadow-lg 값(오프셋 10, 흐림 15, 검정 10%)을 사용
- 검증 근거: 원본은 shadow-lg이고 shell.rs 950-960은 popup_shadow를 씁니다. 2026-10-26-native-project-drag.md '남은 범위'에 적힌 상태입니다.
- 고칠 파일 후보: native/taide-native-ui/src/shell.rs
