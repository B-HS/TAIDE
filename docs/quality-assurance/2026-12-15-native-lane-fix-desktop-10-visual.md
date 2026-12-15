# fix-desktop-10 lane 2/2 (visual): 설정 남은 경계·입력 행, 토스트 닫기, rail 최근 행, 비동기 위젯 id 후보, Welcome 스크롤 막대

lane `fix-desktop-10`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-10`(브랜치 `lane/fix-desktop-10`). 시작 때 앞 묶음(cursor)의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다. GUI는 실행하지 않았습니다. 입력: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-5-visual.md` 7절, `…-fix-desktop-5-settings.md` 2.2·8절, `…-fix-desktop-6-welcome.md` 6·8·9절, `docs/bug/2026-12-14-native-settings-async-widget-ids.md`, `docs/bug/2026-12-14-native-app-test-flake-plugin-list-widget-id.md`. 검토 finding 전문 파일은 없고 묶음 지시의 후보를 입력으로 썼습니다. 버그 문서: `docs/bug/2026-12-15-native-settings-border-top-groups-and-input-rows.md`, `docs/bug/2026-12-15-native-toast-close-glyph-position.md`, `docs/bug/2026-12-15-native-rail-recent-row-menu-item.md`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| v10-settings-leftovers | fixed(검색 묶음 경계·제목·설명 간격, AI 프롬프트 목록·VSIX 문법 묶음 경계, 숫자 행 7개·글자 입력 행 3개의 26px 칸, 연필·플러그인 제거 버튼 14px, 리뷰 반영에서 VSIX 테마·문법 묶음 제목 줄 높이 16, 10절). fix-desktop-5가 측정에서 뺀 두 키와 "다음 줄이 Switch·Button이 아니면 넘어가던" 단언을 실제 측정으로 넓혔습니다 | UI `src/settings-view.rs`(`interface` 검색 묶음, `numeric`, 새 `input_row`·`panel_input`, 상수), `src/settings-code-view.rs`(`labeled_text`, 담당 밖 최소 변경 9절), `src/settings-sections-view.rs`(`BORDER_TOP_INSET`, 프롬프트 목록·VSIX 문법 묶음 선, `tooltip_icon_button` `.small()`, 리뷰 반영 `section_heading` 줄 높이) | UI `--lib` `settings_view::sections_view::tests::interface_검색_묶음은_원본_border_t_pt_3처럼_위끝_1px_app_border_선과_13px_아래_text_xs_font_medium_제목이고_숫자_설명은_gap_1_아래다`, `…::ai_프롬프트_목록과_vsix_문법_묶음은_원본_border_t_pt_3처럼_위끝_1px_선_아래_12px에서_내용이_시작한다`, `…::숫자_행은_원본_numeric_field처럼_80x26_panel_input_칸이_행_높이이고_이름은_세로_가운데이며_값은_오른쪽_9px_안쪽이다`, `…::플러그인_행의_제거_아이콘_버튼은_원본_icon_button처럼_14px이라_text_xs_행보다_높지_않다`(구현 뒤 작성), 넓힌 기존 검사 `…::설정_section마다_스위치_행_다음_줄은_원본_card_content_gap_3_위치이고_마지막_스위치_아래는_카드_py_5와_테두리다`, 리뷰 반영 `…::vsix_대화상자의_테마와_문법_묶음_제목은_원본_h3_text_xs처럼_줄_16이고_내용은_gap_2_아래다`(수정 전 실패 → 통과), `…::글자_입력_행은_원본_text_field처럼_224x26_panel_input_칸이_행_높이이고_이름은_세로_가운데다`(고친 뒤 작성, 통과) |
| v10-toast-close | fixed(위치 1px, 글리프를 원본 sonner `CloseIcon` 래스터로). 크기 6×6·선 0.75·hover 색은 원래 원본과 같음 | UI `src/toast.rs`(`CLOSE_SHIFT`·`CLOSE_TRANSLATE`·`CLOSE_ICON_SIZE`·`CLOSE_ICON`, `Assets::new`·`prepare`, 닫기 그리기), 새 자산 `native/taide-native-app/resources/toasts/close.svg` | UI `--lib` `toast::tests::native_toast_닫기는_원본_sonner처럼_padding_box에서_35퍼센트_밖의_20px_원과_가운데_12px_close_icon_raster이고_직접_그린_선이_없다` |
| v10-rail-recent-font | fixed(경로 12/16, 이름 14/20, 항목 여백 8·6, hover·focus `menu.itemHover` 4px). 색·말줄임은 원래 원본과 같음 | UI `src/shell.rs` `welcome_recent_row`(RailMenu 갈래) | UI `--test workbench` `rail_추가메뉴의_최근_행은_원본_dropdown_menu_item처럼_px_2_py_1_5에_text_sm_이름과_text_xs_경로를_한줄로_말줄임하고_hover에만_menu_item_hover를_깐다` |
| v10-widget-id-candidates | refuted(여섯 파일 모두 "상태에 따라 앞쪽 자동 id 수가 바뀌고 그 뒤에 원본에서 DOM·자리가 그대로인 누를 수 있는 자동 id 위젯"이 없음, 2.4절 표) | 없음 | 없음(코드 판정, 2.4절) |
| v10-welcome-scrollbar | deferred(공용 규칙이 없고 Welcome만의 문제가 아님. 범위 2.5절, unresolved) | 없음 | 없음 |

## 2. 원본 근거와 판정

### 2.1 v10-settings-leftovers

원본: `src/widgets/settings-view/settings-interface-section.tsx` 112-136(검색 묶음 `border-app-border flex flex-col gap-3 border-t pt-3`, 제목 `text-app-foreground text-xs font-medium`, 숫자·설명 `flex flex-col gap-1`), `settings-ai-section.tsx` 114-130(프롬프트 `ul border-app-border flex flex-col gap-1.5 border-t pt-3`, `li flex items-center justify-between gap-3 text-xs`, 연필 `IconButton` + `Pencil size-3.5`), `src/widgets/plugin-manager/vsix-import-dialog.tsx` 178-180(`section border-modal-separator … border-t pt-3`), `src/features/settings/numeric-field.tsx` 17-33(`label flex items-center justify-between gap-3 text-xs`, 입력 `bg-panel-input-background border-panel-input-border … w-20 shrink-0 rounded-sm border px-2 py-1 text-right`), `src/features/settings/text-field.tsx` 23-40(같은 클래스에 `w-56`), `src/features/plugin/plugin-list-body.tsx` 43-55(제거 `IconButton` + `Trash2 size-3.5`), `src/shared/ui/icon-button.tsx`(틀 없는 `<button>`). 수치: `text-xs` 12/16, `border` 1, `pt-3` 12, `px-2 py-1` 8·4, 입력칸 높이 16 + 4×2 + 1×2 = 26, `rounded-sm` = `--radius`(6, `global.css` 156) − 2 = 4, 아이콘 버튼 14×14(preflight `button` padding 0, `svg` block).

| 요소 | 원본 | native 수정 전(측정) | 판정 |
| --- | --- | --- | --- |
| 검색 묶음 경계(`settings-view.rs` `interface`) | Zen 스위치 아래 12에 1px `app.border` 선, 선 아래 12에 제목(줄 16, medium), 제목 아래 12에 검색 스위치, 숫자 행 아래 4에 설명 | `ui.separator()`(6px 칸 가운데, egui 비대화 테두리색이라 `app.border` 선 없음), 제목 Zen 아래 +30·보통 굵기·줄 14, 검색 스위치 +56(원본 +53), 설명 숫자 칸 아래 12 | 결함 |
| AI 프롬프트 목록 경계(`settings-sections-view.rs` `ai`) | auto-tab 아래 12에 1px 선, 선 아래 12에 첫 행(16) | 선 중심이 목록 위끝(0.5px 위), 첫 행 1px 위 | 결함 |
| VSIX 문법 묶음 경계 | 같은 `border-t pt-3` | 같은 0.5px 차이(제목이 선 아래 11.5) | 결함(같은 원인, 같은 파일) |
| 숫자 행(`numeric`, 7개) | 80×26 칸이 행 높이, 이름 세로 가운데, 값 오른쪽 안쪽 9, 모서리 4, `panel.inputBackground`·`panel.inputBorder` | 80×18 칸이 18px 줄 가운데(+1), 이름 칸 위끝, 값 안쪽 4, 모서리 2. 색은 `taide-dark`에서 같은 값(Interface는 `input.background`·`app.border`를 씀) | 결함 |
| 글자 입력 행(`code_view::labeled_text`: Rulers·Shell·oMLX base URL) | 숫자 행과 같은 26px 칸(`w-56`) | 숫자 행과 같은 원인으로 내용이 행 위끝보다 1px 아래(넓힌 검사의 Bracket Pair Guides → Rulers +13) | 결함(같은 원인, 형제 모듈) |
| 연필·플러그인 제거 버튼(`tooltip_icon_button`) | 14×14, 행 16 | egui `Button` 최소 높이 18(벤더 `widgets/button.rs` 315-318)이라 행 18, 첫 행 글자 가운데가 원본보다 1px 아래(경계 수정 뒤 측정) | 결함 |

넓힌 전체 화면 검사(수정 전 실행, 6건 실패): `Hide status bar in Zen Mode … next line at 1136.03 instead of 1118.03`(경계 선 없음), `Search as you type … 1205.03 instead of 1204.03`·`Code Lens … 2117.88 instead of 2116.88`·`Line Numbers … 2227.69 instead of 2226.69`(숫자 행 +13), `Bracket Pair Guides … 2447.5 instead of 2446.5`(글자 행 +13), `Enable Auto-Tab Completion … 4234.22 instead of 4234.72`(선 0.5px 위). 그 밖의 "다음 줄이 Switch·Button이 아니던" 행은 수정 전에도 12px로 통과했습니다.

### 2.2 v10-toast-close

- 원본: `src/widgets/app-toaster/app-toaster.tsx` 14-20(`richColors closeButton`), sonner 주입 CSS(`node_modules/sonner/dist/index.mjs` 404: `[data-close-button]{position:absolute;left:var(--toast-close-button-start);top:0;height:20px;width:20px;… border:1px solid …;transform:var(--toast-close-button-transform);border-radius:50%}`, LTR `start 0`, `translate(-35%, -35%)`), `CloseIcon`(`index.mjs` 87-107: 12px, viewBox 24, `strokeWidth 1.5`, `strokeLinecap round`, 선 `(18,6)-(6,18)`·`(6,6)-(18,18)`).
- 위치: 토스트가 `position:absolute`·`border:1px`·`box-sizing:border-box`라 버튼의 `left:0; top:0`은 padding box(테두리 안쪽) 기준이고, preflight `box-sizing: border-box`로 버튼 20에 테두리가 들어갑니다. 버튼 왼쪽 위 = 테두리 바깥 + 1 − 0.35 × 20 = −6. native는 −7(`CLOSE_SHIFT` 7)이었습니다.
- 글리프: native는 `close_rect.shrink(7)` 6×6에 0.75px 선 2개(각진 끝). 크기·굵기는 원본과 같고 끝 모양만 달랐습니다. lucide `X`(굵기 2 → 12px에서 1px)는 원본이 아니라 쓰지 않았습니다.
- hover: 원본 밝은 테마 `gray2`(hsl 0 0% 97.3%)·`gray5`(90.9%), 어두운 테마 `normal-bg-hover`(12%)·`normal-border-hover`(25%)가 rich colors 규칙보다 우선(특정도 0,5,0 대 0,4,0)이고, native `LIGHT_CLOSE_HOVER`·`DARK_CLOSE_HOVER`와 200ms 전환이 이미 같습니다(기존 검사 `native_toast_hover는_두theme의_닫기색을_200ms에_전환한다`). 판정: 위치·끝 모양 결함.

### 2.3 v10-rail-recent-font

- 원본: `src/features/project/sidebar-add-project-menu.tsx` 58-78, `src/shared/ui/dropdown-menu.tsx` 55-57(`DropdownMenuItem … rounded-sm px-2 py-1.5 text-sm … focus:bg-menu-item-hover data-[disabled]:pointer-events-none data-[disabled]:opacity-50`, `[&_svg:not([class*='text-'])]:text-muted-foreground`), 내용 `text-app-foreground`(28). 행 `max-w-72 flex-col items-start gap-0`, 이름 `w-full truncate`(14/20), 경로 줄 `text-app-sidebar-icon-default … gap-1 text-xs`(12/16) + root 누락 `TriangleAlert size-3`, 경로 `truncate`. `--muted-foreground`는 `--taide-app-sidebar-icon-default`(`global.css` 149)라 경고 아이콘 색도 `appSidebar.iconDefault`입니다.
- native 수정 전(검사 출력): 이름 13/15, 경로 9/10(egui `TextStyle::Small`, 앱은 `Body`만 13으로 바꿈), 이름이 행 왼쪽·위 0, hover 배경 없음. 색(이름 `app.foreground`, 경로·아이콘 `appSidebar.iconDefault`)·말줄임(한 줄 truncate)·최대 폭 288·비활성 반투명은 이미 원본과 같았습니다.
- 판정: 결함(글꼴·여백·hover).

### 2.4 v10-widget-id-candidates

판단 질문(`2026-12-14-native-lane-fix-desktop-5-settings.md` 2.1절): "비동기로 도착하는 상태에 따라 앞쪽 위젯의 자동 id 소비가 바뀌고, 그 뒤에 원본에서 DOM이 그대로이고 자리도 그대로인 누를 수 있는 위젯이 자동 id로 있는가". 줄 번호는 지금 코드 기준입니다.

| 곳 | 비동기 상태와 앞쪽 위젯 | 뒤쪽 누를 수 있는 위젯 | 판정 |
| --- | --- | --- | --- |
| `git-commit-detail.rs` `show`(90-283), 조회중 문구 225-239 | 변경 파일 목록(조회중·실패·목록). 문구는 `painter().text`(자동 id 안 씀), 앞의 `allocate_exact_size`(108-109)는 상태와 무관하게 1개 | 닫기 `ui.interact(close, id.with("close"))`(159), 파일 행 `id.with(("file", path))`(242): 모두 명시 id | 해당 없음. 목록 도착 때 상세 칸 높이가 바뀌어 닫기 자리가 움직이지만(`git-graph.rs` 248-258) id는 그대로라 직전 사각형의 누름도 닫기에 갑니다(자리 이동이지 id 이동이 아님) |
| `git-history.rs` `list`(232-328), 조회중 문구 236 | 기록 목록. 문구 줄(249-259, 자동 id 1)은 조회중·실패·빈 목록일 때만 | 기록 행(260-262, 자동 id)은 문구가 없을 때(목록 있음)만 존재. 머리 버튼은 `ui.id().with(("taide-file-history", id))`(157-161) 명시 id | 해당 없음. 문구와 행이 동시에 있지 않아 살아남은 채 id가 바뀌는 행이 없음 |
| Welcome(`welcome.rs` 22-26 `Recent::Loading`, 64-80 `content`) → `shell.rs` `welcome_column`(2519-2660) | 최근 목록: 조회중 = 빈 목록(아무것도 안 그림), 실패 = 문구 label, 목록 = 머리 + 행(2619-2643) | 앞쪽 버튼 3개(2542-2617)는 최근 블록보다 앞이라 영향 없음. 뒤쪽은 단축키 카드(2644-2659, `welcome_card_title`·`welcome_shortcut_grid` 3218-3292)인데 label뿐이라 누를 위젯이 없음. 최근 행은 도착 때 새로 생김 | 해당 없음. 세로 가운데 재배치로 버튼 자리가 움직이지만 id는 그대로(위와 같은 자리 이동) |
| Welcome 데이터의 rail `+` 메뉴(`welcome.rs` 87-103 `rail`) → `shell.rs` `add_project_menu`(1448-1488) | 최근 목록이 비어 있지 않을 때만 구분선·머리·행 | 앞쪽 "경로로 열기"·"Finder로 열기" 두 항목은 최근 블록보다 앞, 뒤쪽은 최근 행 자신뿐 | 해당 없음 |
| `command-palette.rs` `list`(1234-1301). 지시의 824·953·976·1028은 `listing`의 빈 목록 문구(조회중이면 `common.loading`) | 항목이 비면 `ui_command_list::empty`(1250-1257) | 항목 행(`row` 1491 자동 id)은 항목이 있을 때만 존재(그때는 빈 문구 없음). 머리의 새로고침 회전 아이콘(`heading` 1303-1335)은 `paint_at`이라 id를 안 씀. 입력칸은 명시 id(`input_id` 1681) | 해당 없음 |
| `editor-documentation.rs` `popup`(765-998) | `widget.pending`이면 `ui.label("Loading...")`(970-972) | 그 label은 스크롤 내용의 마지막이라 뒤에 위젯 없음. 서명 이전·다음 버튼(914-931)과 크기 조절 손잡이(1037)는 명시 id | 해당 없음 |
| `editor-completion.rs` 목록(1491-1509) | pending이거나 후보가 없으면 문구 칸 하나 그리고 `return` | 후보 행은 문구가 없을 때만 `show_rows`(1527-1541) 안에서 존재(egui `show_rows`가 행 번호만큼 자동 id를 건너뜀). 상세 패널은 명시 id(1776-1884) | 해당 없음 |

여섯 곳 모두 결함이 아니라 고치지 않았고 검사도 더하지 않았습니다(코드 판정). fix-desktop-5가 수정 전 실패를 보지 못한 테마 grid 검사는 건드리지 않았습니다.

### 2.5 v10-welcome-scrollbar

- 원본: `src/shared/styles/global.css` 325-345 `::-webkit-scrollbar { width: 10px; height: 10px }`, 막대 `--taide-scrollbar-thumb`·hover `--taide-scrollbar-thumb-hover`, 둥근 막대. 사용자 지정 `::-webkit-scrollbar`는 겹침형이 아니라 레이아웃 폭을 차지하는 막대입니다. 이 규칙은 `scrollbar-hidden`(360-369)이 없는 모든 `overflow-*-auto` 요소에 적용됩니다.
- 원본에서 이 막대가 보이는 곳(`rg "overflow-y-auto|overflow-auto" src`에서 `scrollbar-hidden`·`ScrollContainer` 제외): Welcome(`welcome-screen.tsx` 47), 오류 경계 stack(`error-boundary.tsx` 76), 설정 Performance의 `pre` 3개(`settings-performance-section.tsx` 81·87·93), 원본 파일이 지워진 초안 보기(`editor-pane.tsx` 391), VSIX 후보 목록(`vsix-import-dialog.tsx` 127).
- native: 대응하는 곳이 모두 `egui::ScrollArea` 기본 막대입니다(`shell.rs` `welcome`, `error-boundary.rs` 467, `settings-sections-view.rs` 1003·2063 등). egui 기본 `ScrollStyle`은 `floating()`(벤더 `style.rs` 585-588, 643-653: `floating_allocated_width 0`)이고 저장소 어디서도 `spacing.scroll`을 바꾸지 않습니다. 공용 `ui_scroll`(`ui-scroll.rs`)은 원본 `ScrollContainer`·`OverlayScrollbar`(겹침형, 폭 차지 없음)의 대응이라 이 규칙이 아닙니다.
- 판정: 공용 규칙이 없고 Welcome만의 문제가 아니므로 지시대로 고치지 않았습니다(deferred). 맞추려면 "원본 기본 `::-webkit-scrollbar` 막대"를 재현하는 공용 스크롤 규칙(폭 10을 차지하는 막대, 색 토큰, 둥근 막대)을 정해 위 여섯 곳에 함께 적용해야 합니다.

## 3. 실패 검사 → 통과 기록

모든 명령 공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-10`, UI는 `--features native-host,inspection`. 제품 코드를 되돌리지 않고 검사를 먼저 쓴 뒤 실행했습니다.

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| 토스트(수정 전) | UI `--lib -- native_toast_닫기는_원본_sonner` | 실패: `close circle centers [[623.0 725.0]], expected [624.0 726.0] (card [[620.0 722.0] - [976.0 776.0]])`, `close glyph rasters [], expected one 12px tinted #F3_CF_58_FF`, `hand-drawn close lines [[[620.0 722.0], [626.0 728.0]], [[626.0 722.0], [620.0 728.0]]]` |
| 토스트(수정 뒤) | UI `--lib -- toast` | 33 통과(새 1 포함) |
| rail(수정 전) | UI `--test workbench -- rail_추가메뉴의_최근_행은` | 실패: 세 행 모두 `(name size, line, color, path size, line, color) (13.0, 15.0, …, 9.0, 10.0, …), expected (14.0, 20.0, …, 12.0, 16.0, …)`, `row [[57.0 229.0] - [345.0 254.0]], name [[57.0 229.0] …]`(여백 0), `row 0 hovered: highlights []` |
| rail(1차 수정 뒤) | 같은 명령 | 글꼴·여백 통과, hover 2건 실패. 진단을 실패 문구에 더해 보니 배경 `#23_23_23_7F`(메뉴 `#46_46_46` × 0.5)가 있었고 원인은 검사 조건(메뉴 popup이 열린 직후 페이드 중인 프레임에서 잼)이었습니다. hover 프레임을 열고 1초 뒤로 옮김(`FADED_IN_SECONDS`) |
| rail(최종) | UI `--test workbench -- rail_ welcome` | 21 통과 |
| 설정(수정 전) | UI `--lib -- interface_검색_묶음은 ai_프롬프트_목록과_vsix 숫자_행은_원본 설정_section마다_스위치_행_다음_줄은` | 4 실패. 검색 묶음: `border-t rules [], expected [[261.0 1082.0] - [1243.0 1083.0]]`, `title [[261.0 1100.0] - [296.7 1114.0]] (12.0, Proportional, …), expected top 1095.03 height 16 (12.0, Name("taide-ui-medium"), …)`, `search on type … expected top 1123.03`(실제 1126), 설명 1199(기대 1191). 프롬프트: `rules [[[261.0 4198.2] - [1243.0 4199.2]]], expected [[261.0 4198.7] - [1243.0 4199.7]]`, VSIX `Some([[409.0 4033.5] - [871.0 4034.5]]), heading [[409.0 4046.0] …]`. 숫자 7개: `input … expected [80.0 26.0]`(실제 80×18), 모서리 2, 이름이 칸 위끝(가운데 아님), 값 오른쪽 안쪽 4(기대 9). 전체 화면: 2.1절 6건 |
| 설정(1차 수정 뒤) | 같은 명령 | 3 통과, 1 실패: `first prompt label [[261.0 4257.7] - [351.6 4271.7]], expected row center 4263.72`(경계를 고치자 연필 18px 행 때문에 글자 가운데가 1px 아래로 드러남. 수정 전에는 두 차이가 서로 상쇄되어 이 단언이 통과했습니다) |
| 설정(최종) | `tooltip_icon_button` `.small()`과 연필 14px·행 간격(16 + `gap-1.5` 6) 단언을 더한 뒤 UI `--lib -- settings_view` | 54 통과 |

- 단서: 연필 크기·행 간격 단언과 `플러그인_행의_제거_아이콘_버튼은_…`은 `.small()` 수정과 함께 또는 뒤에 써서 수정 전 실패를 보지 않았습니다. 수정 전 18px 행은 1차 수정 뒤 실패(글자 가운데 1px 아래)와 벤더 코드로 확인했습니다.
- 숫자 검사의 이름 찾기 조건을 한 번 고쳤습니다(Editor·Terminal의 "Font Size" 글자가 같아 첫 글자를 집던 것을 입력칸과 가장 가까운 글자로). 구현과 무관한 검사 조건입니다.

## 4. 구현

- 설정(`settings-view.rs`): `input_row`(행 = `PANEL_INPUT_HEIGHT` 26, `left_to_right(Align::Center)`)와 `panel_input`(폭 × 26, `PANEL_INPUT_INSET` = `INPUT_PADDING_X/Y` + 테두리 = 9·5, `vertical_align(Center)`, `background_color(panel.inputBackground)`, inactive·hovered·active 테두리 `panel.inputBorder`·모서리 `RADIUS_SM`·커짐 0, `min_size`)을 두고 `numeric`(이름은 `code_view::left_label`)과 `code_view::labeled_text`가 씁니다. 검색 묶음은 Frame(위 여백 `BORDER_WIDTH` + `GROUP_BORDER_TOP_PADDING` 12) 안에 제목(`text-xs` 줄 16, `font_families::medium`)·검색 스위치·숫자와 설명(간격 `NUMERIC_DESCRIPTION_GAP` 4)을 두고 Frame 위끝 안쪽 1px에 `app.border` 선을 그립니다.
- 설정(`settings-sections-view.rs`): `BORDER_TOP_INSET` = 1 + `PROMPT_LIST_TOP`(12)을 프롬프트 목록·VSIX 문법 묶음의 위 여백으로 쓰고 선을 `top + BORDER_WIDTH / 2`에 그립니다. `tooltip_icon_button`의 `egui::Button`에 `.small()`.
- 토스트(`toast.rs`): `CLOSE_SHIFT = CLOSE_SIZE * CLOSE_TRANSLATE - BORDER`(6). `Assets`의 SVG 목록 끝(`CLOSE_ICON` 4)에 `close.svg`를 더하고 `prepare`가 항목마다 크기(아이콘 20, 닫기 12) × 배율로 래스터합니다. 닫기는 `Image::new(..).tint(foreground).paint_at(controls_ui, 버튼 가운데 12×12)`. 기존 검사 `snippet_toast는_…`의 텍스처 수 단언 4를 `CLOSE_ICON + 1`로 바꿨습니다(새 닫기 래스터가 같은 목록에 들어가서이고, 원본 근거는 2.2절 `CloseIcon`).
- rail(`shell.rs` `welcome_recent_row`): 자리별 `(padding, name_font, name_line_height)` = Welcome `(8·4, Body, 19.5)`, RailMenu `(ui_menu::ITEM_PADDING 8·6, 14, ui_menu::LINE_HEIGHT 20)`. 경로는 두 자리 모두 12/16. 강조는 Welcome `contains_pointer` → `appSidebar.itemHover` 6px(그대로), RailMenu 활성 행의 `hovered || has_focus` → `Tokens::menu_item_hover` 4px.

### 4.1 같은 원인으로 함께 본 곳

| 위치 | 원인 | 처리 |
| --- | --- | --- |
| 숫자 행 7개(Interface 2, Editor 3, Terminal 2) | `numeric` 한 함수 | 함께 고침, 검사가 7개를 모두 단언 |
| 글자 입력 행(Rulers·Shell·oMLX base URL) | `labeled_text`의 같은 `ui.horizontal` + `add_sized(16)` | 함께 고침(원본 3곳 모두 `TextField`). Rulers는 넓힌 전체 화면 검사로 단언, Shell·oMLX는 같은 함수라 별도 단언 없음(8절) |
| oMLX API key 입력·sync 토큰 입력 등 다른 설정 입력칸 | 다른 함수(`input_visuals` 등) | 이번 대상 밖, 확인하지 않음 |
| VSIX 문법 묶음 | 프롬프트 목록과 같은 `PROMPT_LIST_TOP` + 경계 가운데 선 | 함께 고침, 검사 |
| 플러그인 행 제거 버튼 | 연필과 같은 `tooltip_icon_button` | 함께 고침, 검사(구현 뒤 작성) |

## 5. 검증 명령과 결과

| 명령(공통 꼬리 3절) | 결과 |
| --- | --- |
| 기준(고치기 전) UI `cargo test --quiet --no-fail-fast … -- --skip snippet_ --skip 설치된_monaco` | lib 512 + 통합 556 = 1068 통과, 0 실패(앞 묶음 cursor의 최종 수와 같음) |
| 고친 뒤 UI 같은 명령(최종) | lib 517 + 통합 557(workbench 88) = 1074 통과, 0 실패(새 검사 6개만큼 증가: 설정 4, 토스트 1, workbench 1) |
| UI `cargo check --quiet … --all-targets` | 종료 0(벤더 `egui-input` `f32::EPSILON` 경고만) |
| UI `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(같은 벤더 경고만) |
| UI `cargo fmt … -- --check` | 처음 새 검사 줄바꿈 차이 → `cargo fmt`(바뀐 파일은 이 묶음이 고친 `settings-sections-view-tests.rs`뿐, `git status`로 확인) → 종료 0 |
| 앱 `cargo check --quiet … --all-targets` | 종료 0(벤더 eframe·egui·wry 경고, 기존 `unused dependency taide-font` 경고) |
| 앱 `cargo test --quiet … --lib -- settings git palette welcome toast rail string_audit --skip <휴지통 3> --test-threads=2` | 278 통과, 0 실패, 1108 filtered out(52.38초) |
| 앱 `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(오류 0, 벤더 경고만) |
| 앱 `cargo fmt … -- --check` | 종료 0 |
| UI `cargo fmt … -- --check`(최종) | 종료 0 |

- 앱 필터의 고치기 전 기준 수는 UI 코드를 고친 뒤에야 실행해 얻지 못했습니다(지시 위반, 8절 부채). 앱 crate 제품 코드는 바꾸지 않았고(자산 `close.svg` 하나 추가), 앱 필터 278개가 모두 통과했습니다.
- 실제 App 경로: 바뀐 함수는 앱이 그대로 부릅니다. 설정 탭 `AppSurfaces::show_settings_tab` → `Views::show_with_host`(UI 검사 진입과 같음), 토스트 `ToastLayers` → `Toasts::show`, rail 메뉴 `NativeShell::show` → `add_project_menu` → `welcome_recent_row`. 위 앱 필터 안의 기존 실제 App 검사가 바뀐 코드를 지납니다: `실제_app_rail_추가메뉴는_최근_프로젝트를_root로_열고_finder_폴더를_열며_설정_버튼은_설정_탭을_연다`(rail 최근 행 누름), `실제_편집기_자동저장_지연은_힌트와_함께_입력해_저장되고_그_지연으로_편집한_파일을_자동_저장한다`(숫자 칸 입력), `실제_편집기_표시_입력_옵션은_원본_순서로_그려지고_선택_rulers_스위치가_settings_json에_반영된다`(글자 칸 입력). 이 검사들은 새 기하를 단언하지 않으므로 기하의 근거는 UI 하네스 검사입니다(8절).
- 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree에 `node_modules` 없음, 메인 병합 게이트), 필터 없는 앱 전체(메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), 앱 `tests/explorer-delete.rs`(지시대로 실행 안 함), GUI.

## 6. 원본과 다르게 둔 점

- 토스트 닫기의 누름·hover 판정은 20×20 사각형입니다. 원본 버튼은 `border-radius:50%`라 WebKit이 모서리 바깥(사각형의 약 21%)을 버튼으로 보지 않습니다. 이번 지시 범위(크기·위치·hover 색)가 아니고 스와이프 판정과 엮여 있어 두었습니다.
- 숫자·글자 입력칸의 focus 테두리는 기존대로 `selection.stroke`(설정 화면 `app.accent` 1px)입니다. 원본은 테두리 색을 바꾸지 않고 브라우저 기본 focus ring을 그립니다.
- VSIX 묶음 제목 줄 높이: 처음에는 egui 기본(약 14)이라 원본 `text-xs`(16)보다 2px 낮게 남겼으나, 리뷰 반영(2026-12-15)에서 테마·문법 두 묶음 제목을 16으로 고쳤습니다(10절). 같은 대화상자의 `small` 글자(빈 테마 문구, 문법 성공·오류 문구, 원본 `p text-xs` 16)는 여러 설정 화면이 함께 쓰는 함수라 egui 기본 줄 높이 그대로 두었습니다(10절 남은 것).
- rail 최근 행은 원본처럼 포인터·focus 강조를 그리지만, 키보드 화살표 이동(Radix 메뉴 항목 순회)에는 들지 않습니다(기존 그대로, 이번 범위 밖).

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 설정 → Interface 끝의 검색 묶음 | Zen 스위치 아래 12px에 가로선 1px, 선 아래 12px에 굵은(medium) "Search" 제목, 숫자 칸 바로 아래 4px에 설명 | 2.1절 |
| 설정 Interface·Editor·Terminal의 숫자 칸, Editor Rulers·Terminal Shell·AI oMLX base URL 글자 칸 | 칸 높이 26, 이름이 칸 세로 가운데, 숫자는 오른쪽 테두리 안 9px에서 끝, 모서리 4px | 2.1절 |
| 설정 AI 끝 프롬프트 목록, Plugins 목록 행 | auto-tab 아래 12px에 선, 선 아래 12px에서 첫 행, 연필·휴지통 아이콘 버튼이 행보다 크지 않음 | 2.1절 |
| 오류·경고 토스트 하나를 띄우고 왼쪽 위 닫기 버튼을 봄(Retina) | 둥근 버튼 가운데에 끝이 둥근 가는 X, 버튼이 토스트 모서리에서 원본처럼 걸침, hover에 배경·테두리 색 전환 | 2.2절 |
| rail `+` 메뉴를 열고 최근 프로젝트 행을 봄 | 이름 14px·경로 12px, "경로로 열기" 항목과 같은 왼쪽 8px 여백, 포인터를 올리면 항목 배경, root 누락 행은 반투명이고 배경이 바뀌지 않음 | 2.3절 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 앱 필터의 고치기 전 통과 수 | UI 수정 전 앱 `--lib` 같은 필터 | 순서 실수로 UI를 먼저 고침, 제품 코드 되돌림 금지 | 낮음(고친 뒤 278 전부 통과, 앱 제품 코드 무변경) | 다음 묶음부터 수정 전에 실행 |
| 새 기하의 실제 App 단언 | 실제 App 설정 탭·토스트·rail 메뉴에서 위치·크기 | 기존 실제 App 검사가 같은 함수를 지나는 것으로 경로 도달만 확인, 기하는 UI 하네스가 단언 | 낮음(앱은 UI 함수를 그대로 부름) | 배치 31 창 캡처 실기 또는 이 화면 배치를 다시 바꿀 때 |
| Shell·oMLX 글자 칸의 개별 단언(리뷰 반영에서 해소) | 두 칸의 26px 칸 | UI `글자_입력_행은_원본_text_field처럼_224x26_…`가 Rulers·Shell·oMLX base URL 세 칸을 단언(10절) | 없음 | — |
| 연필·제거 버튼 14px의 수정 전 실패 | `.small()` 없는 코드에서 새 단언 실행 | 단언을 수정과 함께 씀, 되돌림 금지 | 낮음(벤더 315-318과 1차 수정 뒤 실패로 확인) | — |
| 토스트 닫기 래스터 픽셀 | 배율 2에서 둥근 끝 | 하네스는 텍스처 자리·크기·색만 봄 | 낮음 | 배치 31 실기 |
| Welcome 등 기본 스크롤 막대 폭(2.5절) | 내용이 넘치는 낮은 창 | 공용 규칙 결정 필요(deferred) | 넘칠 때 내용 가운데가 5px 다름, 막대 색·모양 다름 | 스크롤 막대 공용 규칙을 정할 때. 갱신(2026-12-15 fix-desktop-12 scrollbar): 공용 `ui_scroll::show_default` 로 여섯 곳(native 다섯 곳)에 적용, 검사 추가. 같은 막대가 나오는 곳이 더 있어(코드 블록·시트 탭 줄·breadcrumbs·textarea) 그 QA 7절에 남김 |

## 9. 담당 파일 밖 변경

- `native/taide-native-ui/src/settings-code-view.rs` `labeled_text`: 숫자 행과 같은 원인(같은 `ui.horizontal` + `add_sized(16)`)이고 넓힌 전체 화면 검사(Bracket Pair Guides → Rulers)가 걸려서 `input_row`·`panel_input`을 쓰게 바꿨습니다. `settings_view`의 하위 모듈이고 원본 세 곳(`TextField`)이 모두 같은 클래스입니다.
- `native/taide-native-app/resources/toasts/close.svg`: 새 자산(원본 sonner `CloseIcon`을 SVG로 옮긴 것). 같은 폴더의 `LICENSE.md`(sonner MIT)가 덮습니다. 루트 `THIRD_PARTY_LICENSES.md`에는 기존 토스트 아이콘 4개(같은 출처)도 없어 폴더 `LICENSE.md` 관례를 따랐고 루트 문서는 고치지 않았습니다(04 문서 4절 7번과의 차이, 메인 확인 필요). 앱 코드 변경은 없습니다. 갱신(2026-12-15 리뷰 반영): 04 문서 4절 7번("새 자산·문법을 넣으면 `THIRD_PARTY_LICENSES.md`를 갱신")대로 루트 문서에 토스트 SVG 폴더 항목을 더했습니다(10절).
- 문서: 기능표 shell-40·settings-13·19·24·26·27·30·36·39·40·75(행 끝 갱신 문장만, 상단 합계 표 그대로), 버그 문서 3개, 입력 QA의 남은 후보·부채 칸에 갱신 한 줄씩(`2026-12-14-native-lane-fix-desktop-5-visual.md` 7절, `…-fix-desktop-5-settings.md` 8절, `…-fix-desktop-6-welcome.md` 8절). 영역 문서 `10-remaining-shell.md`·`15-remaining-settings.md`에는 이 행들의 남은 절이 없어 고치지 않았습니다(settings-30 절은 scrollback App 검사 내용이라 이번 변경과 무관).
- fix-desktop-9 경계 파일(`projects.rs`, `application-*-tests.rs`, `application-open-and-go-tests.rs`)은 건드리지 않았습니다. Cargo.toml·Cargo.lock·벤더 변경 없음.

## 10. 리뷰 반영(2026-12-15)

차단 항목은 없었습니다. 과대 판정 1건(이 묶음)과 비차단 항목 중 코드로 닫을 수 있는 2건을 고쳤고, 나머지는 판정만 적습니다. cursor 묶음 쪽 항목은 그 문서 10절에 있습니다.

### 10.1 항목별 처리

| 리뷰 항목 | 판정 | 처리 | 검사 |
| --- | --- | --- | --- |
| `v10-settings-leftovers` fixed인데 VSIX 문법 묶음 제목 줄 높이 14(원본 16)가 남음 | 맞음(남은 차이) | 근거 보강 대신 고쳤습니다. 원본 두 묶음 제목은 같은 클래스 `h3 text-app-sidebar-icon-default text-xs font-medium`(`vsix-import-dialog.tsx` 122·179)이고 native는 두 곳 모두 `section_heading` 한 함수를 씁니다. `RichText`에 `.line_height(Some(LINE_HEIGHT))`(16)를 더해 검색 묶음 제목(`settings-view.rs` 1905-1912)과 같은 방식으로 맞췄습니다. 판정은 fixed 유지 | UI `vsix_대화상자의_테마와_문법_묶음_제목은_원본_h3_text_xs처럼_줄_16이고_내용은_gap_2_아래다` |
| Shell·oMLX base URL 글자 칸 26px 단언 없음(비차단) | 맞음(검사 공백) | 세 글자 칸(Rulers·Shell·oMLX base URL)의 224×26 칸, `panel.inputBackground`·`panel.inputBorder` 1px·모서리 4, 이름 세로 가운데를 단언하는 검사를 더했습니다. 숫자 행 검사와 같은 단언은 검사 파일 안 도움 함수 `panel_input_row_failures`로 묶어 두 검사가 함께 씁니다(숫자 검사의 단언 내용은 그대로) | UI `글자_입력_행은_원본_text_field처럼_224x26_panel_input_칸이_행_높이이고_이름은_세로_가운데다` |
| `close.svg`가 폴더 `LICENSE.md`로만 덮이고 루트 `THIRD_PARTY_LICENSES.md`에 없음(비차단, 메인 확인 항목) | 맞음(04 문서 4절 7번 위반) | 규칙이 분명해 메인 결정 없이 처리했습니다. 루트 문서의 `native/taide-native-app/resources` 아이콘 항목들(project-icons 항목) 뒤에 토스트 SVG 5개(`success`·`info`·`warning`·`error`·`close`) 항목을 더했습니다. 출처 sonner 2.0.7(`/Users/hyunseokbyun/development/TAIDE/node_modules/sonner/package.json` 3행), MIT, Copyright (c) 2023 Emil Kowalski(폴더 `LICENSE.md` 3행). 기존 4개가 sonner 것임은 `success.svg` 경로가 `node_modules/sonner/dist/index.mjs`에 그대로 있는 것으로 확인했습니다(`grep -c` 1) | 없음(문서) |
| visual 묶음의 앱 필터 고치기 전 통과 수를 재지 못함(비차단, 8절 부채) | 맞음(기록된 부채) | 이번 리뷰 반영은 순서를 지켰습니다: 고치기 전 UI 전체 1074, 앱 필터 278을 먼저 실행해 기록한 뒤 고쳤습니다(10.3절) | — |
| 설정·토스트·rail 새 기하의 실제 App 단언 없음(비차단) | 맞음(기록된 부채) | 그대로 둡니다(8절). 리뷰 반영의 VSIX 제목은 기존 실제 App `실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다`(앱 필터 안, 통과)가 같은 `section_heading` 경로를 지나지만 기하는 단언하지 않습니다 | — |
| `v10-widget-id-candidates` refuted가 코드 판정뿐(비차단) | 리뷰도 근거 표가 맞다고 확인 | 바꾸지 않았습니다. 검사를 더하지 않은 이유는 2.4절과 같습니다(여섯 곳 모두 결함 조건이 성립하지 않아 실패할 수 있는 재현이 없음) | — |
| 토스트 닫기 누름·hover 판정 20px 사각형(비차단) | 기록된 차이 | 6절 그대로. 이번 지시 범위 밖이고 스와이프 판정과 엮여 있어 두었습니다 | — |

### 10.2 수정 전 실패 → 통과

| 단계 | 명령(공통 꼬리 3절) | 결과 |
| --- | --- | --- |
| 수정 전 | UI `--lib -- 숫자_행은_원본 글자_입력_행은_원본 vsix_대화상자의_테마와_문법` | 2 통과(숫자 행 검사는 도움 함수로 바꾼 뒤에도 통과, 새 글자 칸 검사는 처음부터 통과), 1 실패: `themes heading [[409.0 3950.0] - [451.1 3964.0]], no themes text [[409.0 3972.0] - [565.7 3986.0]], expected a 16px heading and the text top at 3974`, `grammars heading [[409.0 4015.0] - [466.4 4029.0]], import button [[748.7 4037.0] - [871.0 4061.0]], expected a 16px heading at 4015 and the button top at 4039` |
| 수정 뒤 | UI `--lib -- settings_view` | 57 통과, 0 실패 |

새 글자 칸 검사는 지난 묶음의 `labeled_text` 수정 뒤에 써서 수정 전 실패를 보지 않았습니다(제품 코드 되돌림 금지). 수정 전 상태는 2.1절 표와 넓힌 전체 화면 검사의 수정 전 실패(`Bracket Pair Guides … 2447.5 instead of 2446.5`)가 근거입니다.

### 10.3 검증

| 명령(공통 꼬리 3절) | 결과 |
| --- | --- |
| 고치기 전 UI `cargo test --quiet --no-fail-fast … -- --skip snippet_ --skip 설치된_monaco` | lib 517 + 통합 557 = 1074 통과, 0 실패(5절 최종 수와 같음) |
| 고치기 전 앱 `cargo test --quiet … --lib -- settings git palette welcome toast rail string_audit --skip <휴지통 3> --test-threads=2` | 278 통과, 0 실패, 1108 filtered out(54.07초) |
| 고친 뒤 UI 같은 명령 | lib 519 + 통합 557 = 1076 통과, 0 실패(새 검사 2개만큼 증가) |
| 고친 뒤 앱 같은 필터 | 278 통과, 0 실패, 1108 filtered out(55.33초). 실제 App VSIX 검사 포함 |
| 고친 뒤 앱 cursor 묶음 필터(cursor 문서 9절과 같은 명령) | 84 통과, 0 실패(18.00초) |
| UI `cargo check --quiet … --all-targets` | 종료 0(벤더 `f32::EPSILON` 경고만) |
| UI `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(같은 벤더 경고만) |
| UI `cargo fmt … -- --check` | 처음 새 도움 함수 한 줄 차이 → 그 줄을 Edit로 고침 → 종료 0 |

- 앱 crate는 바뀌지 않아 앱 check·clippy·fmt는 다시 실행하지 않았습니다(5절 결과 재사용). `THIRD_PARTY_LICENSES.md`의 prettier 검사는 지시상 npm·bun 실행 범위 밖이라 하지 않았고, 기존 항목과 같은 `- ` 목록·두 칸 들여쓰기·80자 안쪽 줄바꿈으로 썼습니다.
- 사용자 문구 추가 없음(카탈로그 키 기존 것만), 새 코드 주석 없음, Cargo.toml·Cargo.lock·벤더 변경 없음.

### 10.4 남은 것

- 같은 VSIX 대화상자의 `small` 글자(빈 테마 문구 `p text-xs`, 문법 성공·오류 문구 `p text-xs`)는 egui 기본 줄 높이(14)라 원본 16보다 2px 낮습니다. `small`은 `settings-sections-view.rs` 여러 section이 함께 쓰는 함수라 바꾸면 이번 리뷰 항목 밖의 여러 화면 배치가 움직입니다. 후보로 남깁니다(필요해지는 시점: 설정 section 글자 줄 높이를 함께 맞출 때). 갱신(2026-12-15 fix-desktop-12 cursor): `small`의 모든 호출이 원본 `text-xs`(16)임을 대조한 뒤 줄 높이 16으로 고쳤고, 6절의 토스트 닫기 사각형 판정도 둥근 단추 안으로 고쳤습니다. `2026-12-15-native-lane-fix-desktop-12-cursor.md` 2.4·2.5절.
- 사용자 실기 항목 추가: 설정 → Plugins → VSIX 가져오기 대화상자에서 "Themes"·"Grammars" 제목 아래 내용이 원본처럼 8px 아래에서 시작하는지(2px 차이라 창 캡처 대조).
