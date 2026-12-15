# 2026-12-14 native lane fix-desktop-6 1/2: welcome (user-5)

lane `fix-desktop-6`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6`(브랜치 `lane/fix-desktop-6`). 시작 때 미커밋 변경은 없었습니다. 입력: 사용자 보고 원문 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 4절("Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아"), 기능표 shell-26~31. 검토 finding 파일은 없고 묶음 지시의 증상을 입력으로 썼습니다. GUI는 실행하지 않았습니다. 버그 문서: `docs/bug/2026-12-14-native-welcome-not-centered.md`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-5 | fixed | UI `native/taide-native-ui/src/shell.rs`(`NativeShell::welcome`·`welcome_column`·`welcome_recent_heading`, `welcome_text_xs`, `welcome_recent_row`와 `RecentRowPlace`, Welcome 상수, `ShellColors::section_header`), `src/presentation.rs`(`section_header` = `panel.sectionHeader`, root 기본색) | UI `--test workbench` `welcome_열은_두_사용처_모두_원본처럼_384px로_영역_가운데에_놓이고_좁으면_줄며_낮으면_위_40px부터_스크롤된다`, `welcome_제목_글꼴과_요소_사이_간격과_보조문구_최근항목_머리와_행은_원본_수치와_색으로_그린다`, `welcome_최근_항목은_hover에_둥근_배경을_깔고_root누락_항목은_반투명_배경과_not_allowed_커서를_보인다`. 실제 App `application::domains::shell::welcome_layout_tests::실제_app_프로젝트가_없으면_welcome_열을_창_본문_가운데_384px로_그리고_폴더_열기는_고른_폴더를_연다`, `…::실제_app_프로젝트_안_welcome_탭은_탭_줄_바로_아래_pane_가운데에_같은_열을_그리고_파일_열기는_그_pane에_연다` |

묶음 지시 1~6번의 세부 판정:

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| (a) 넓은 영역에서 열 가로 가운데·폭 384 | 수정 전에도 같음 | 수정 전 측정(4절) 제목 왼쪽 358 = 550 − 192. 사용자 캡처의 "왼쪽에서 약 83px"는 좁은 pane(약 550px)의 가운데 정렬 결과와 맞습니다 |
| (b) 세로 가운데(`my-auto`) | fixed | 수정 전 제목 위끝 = 영역 위끝(29) |
| (c) 낮은 영역: 위 40px에서 시작, 끝까지 스크롤 | fixed | 수정 전 위 여백 0, 아래 여백 0, 열 폭 안에서만 스크롤 |
| (d) 좁은 영역 | 수정 전에도 같음(줄어듦) | 2.2절 |
| (e) 간격·제목 글꼴 | fixed | 2.1절 표 |
| (f) 버튼 세 개 줄바꿈 | refuted(원본도 New Terminal이 둘째 줄) | 2.3절 |
| (g) 두 사용처 같은 배치 | 수정 전에도 같은 함수, 검사로 고정 | 3절 |
| 4. 탭 줄 아래 빈 띠·가로선 | refuted(원본 탭 막대) | 2.4절 |
| 최근 항목 머리·행, 보조 문구, 조회 실패 안내 | fixed | 2.1절 표 |
| 6. 같은 원인 후보 | 후보 없음(확인한 범위) | 8절 |

검사 파일: UI `tests/workbench.rs`(기존 Welcome 검사들 뒤에 3개와 보조 함수, `shell()` 도우미에 `section_header` 한 줄), UI `src/presentation-tests.rs`(root 기본색 필드 목록에 한 줄), UI `src/project-display-dialog-tests.rs`·`src/project-group-dialog-tests.rs`(`ShellColors` 리터럴에 한 줄), 앱 새 파일 `src/application-welcome-layout-tests.rs`(선언은 `src/domains/shell.rs` 끝 3줄). 앱 `src/welcome.rs`는 바꾸지 않았습니다(데이터 경로는 그대로이고 그리기만 UI crate에 있음).

지시의 "고치는 파일" 밖 최소 변경과 사유:

- UI `src/presentation.rs`: 최근 머리 색 `text-panel-section-header`를 읽으려고 `shell_colors`에 `section_header`를 더했습니다. 동결 뒤 추가된 색 규칙(`presentation-tests.rs` `shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다`)대로 `color_or_root_default`와 `ROOT_DEFAULT_COLORS`에 원본 `:root` 값 `#a6adc8`(`global.css` 47)을 넣었습니다.
- `ShellColors`는 공개 구조체라 필드를 더하면 리터럴을 쓰는 곳(UI `presentation.rs`, 검사 `project-display-dialog-tests.rs`·`project-group-dialog-tests.rs`·`tests/workbench.rs` `shell()`)에 한 줄씩 필요했습니다. 앱 crate에는 리터럴이 없습니다. fix-desktop-5가 같은 구조체에 필드를 더하면 병합 때 같은 리터럴 근처에서 겹칠 수 있습니다.
- 앱 `src/domains/shell.rs`: 새 실제 App 검사 파일 선언 3줄을 영역 파일 끝(알파벳 순 마지막)에 더했습니다. 실제 App 도우미(`project_rail_tests`)가 `application` 모듈 아래에서만 보여 앱 `welcome.rs` 아래에는 둘 수 없었습니다.
- 레일 `+` 메뉴의 최근 행 호출부(`shell.rs` `add_project_menu`): `welcome_recent_row`의 `bool` 인자를 `RecentRowPlace::RailMenu`로 바꾼 것뿐이고 그리기 결과는 같습니다(여백 0, 이름 말줄임, 경로 Small).

## 2. 원본 근거와 판정

### 2.1 요소별 수치 (원본 대 native)

원본은 `src/features/welcome/welcome-screen.tsx`, 공용 `src/shared/ui/button.tsx`·`card.tsx`, Tailwind v4 테마(`node_modules/tailwindcss/theme.css` 325·336·347-358·378-385·399-400행), 본문 `src/shared/styles/global.css` 315-316(13px, `-apple-system`), 줄 높이는 Tailwind preflight `html { line-height: 1.5 }`를 물려받습니다. native 수정 전 값은 수정 전 코드와 4절 실패 출력에서, 수정 후 값은 3절 측정입니다.

| 요소 | 원본(줄, 클래스) | 원본 수치 | native 수정 전 | native 수정 후 |
| --- | --- | --- | --- | --- |
| 바깥 | 47 `bg-app-background flex h-full w-full justify-center overflow-y-auto` | 영역 전체가 스크롤 칸, 배경 `app.background` | 열 폭(384)의 칸 안에서만 `ScrollArea`, 배경은 창 전체 `app.background` 칠(같은 색) | 영역 전체 `ScrollArea`(`auto_shrink(false)`), 배경 그대로 |
| 안쪽 열 | 48 `my-auto flex w-96 flex-col gap-6 py-10` | 폭 384(좁으면 줄어듦), 세로 가운데, 위아래 40, 덩어리 사이 24 | 가로 가운데·폭 `min(384, 영역)`, 세로 위 붙음, 여백 0 | 가로·세로 가운데, 낮으면 위 40에서 시작하고 끝에 40 |
| 제목 `TAIDE` | 50 `text-2xl font-semibold tracking-tight` | 24px, 줄 32, 굵기 600, 자간 −0.025em = −0.6px, 색 `app.foreground` | egui `heading` 18px Proportional, 줄 21, 자간 0 | 24px, 줄 32, `taide-ui-semibold`, −0.6px, `app.foreground` |
| 제목↔힌트 | 49 `flex flex-col gap-1` | 4 | 3(egui 기본 item spacing) | 4 |
| 힌트 `app.openFolderHint` | 51 `text-app-sidebar-icon-default` | 13px, 줄 19.5, 색 `appSidebar.iconDefault` | 13px, 줄 15, 색 `app.foreground` | 13px, 줄 19.5(배율 1에서 20으로 그려짐, 6절), `appSidebar.iconDefault` |
| 힌트↔버튼 | 48 `gap-6` | 24 | 3 | 24 |
| 버튼 줄 | 55 `flex flex-wrap items-center gap-2` | 가로·세로 간격 8, 넘치면 다음 줄 | 가로 8, 줄바꿈 간격 3 | 8, 8 |
| 버튼 | `button.tsx` 8·20, `variant` 12·14 | `h-9`(36), svg 있으면 `px-3`(12), `gap-2`(8), `text-sm`(14/20) `font-medium`, `rounded-md`(6), 아이콘 `size-4`(16). `outline`은 `border`(1)·`shadow-xs`·`bg-background`. 비활성 `opacity-50`·`pointer-events-none` | `ui_button`이 같은 수치(기존 검사 `welcome는_최근_프로젝트_…`가 단언) | 변경 없음 |
| 버튼↔파일 안내 | 54 `flex flex-col gap-2` | 8 | 3 | 8 |
| 파일 안내 `app.openFileHint` | 69 `text-app-sidebar-icon-default text-xs`, `!canOpenFile \|\| !canOpenTerminal`일 때(프로젝트 0개) | 12px, 줄 16, `appSidebar.iconDefault` | 13px 본문, 색 `app.foreground` | 12/16, `appSidebar.iconDefault` |
| 조회 실패 `app.recentProjectsUnavailable` | 73 `text-app-sidebar-icon-default text-xs` | 12/16, 위·아래(카드) 간격 24 | egui Small 9px, 위 24, 아래 0 | 12/16, 위·아래 24 |
| 최근 머리 `app.recentItems` | 77-80 `text-panel-section-header flex items-center gap-1.5 text-xs font-medium`, `Clock size-3.5` | 12px/16, 굵기 500, 색 `panel.sectionHeader`, 아이콘 14, 간격 6 | Small 9px + strong, 색 egui strong text, 아이콘 같은 색 | 12/16, `taide-ui-medium`, `panel.sectionHeader`(없으면 root 기본 `#a6adc8`), 아이콘 같은 색 |
| 머리↔목록 | 76 `flex flex-col gap-2` | 8 | 3 | 8 |
| 최근 행 | 84-100 `flex w-full flex-col items-start rounded-md px-2 py-1 hover:bg-app-sidebar-item-hover aria-disabled:cursor-not-allowed aria-disabled:opacity-50` | 폭 = 열, 여백 가로 8·세로 4, 이름 13/19.5, 경로 `text-xs`(12/16) muted, 높이 43.5, hover 배경 `appSidebar.itemHover` 모서리 6, root 누락은 반투명·금지 커서 | 여백 0, 이름 줄 15, 경로 9px, hover 배경 없음, 커서 기본 | 여백 8·4, 이름 19.5, 경로 12/16, hover 배경(누락 행은 반투명), 누락 행 `NotAllowed` |
| 경고 아이콘 | 91-96 `TriangleAlert size-3`, `gap-1` | 12, 간격 4 | 같음(기존 검사) | 같음 |
| 단축키 카드 | 110-125 `Card py-4`(`card.tsx` 9 `rounded-lg border shadow-sm gap-4`), `CardHeader px-4`, `CardTitle text-xs leading-none font-semibold gap-1.5`, `Keyboard size-3.5`, `CardContent grid grid-cols-2 gap-x-4 gap-y-1.5 px-4 text-xs` | 위아래 16, 테두리 1, 모서리 8, 머리↔내용 16, 열 간격 16, 행 간격 6, 폭 = 열 | 같음(기존 검사 `welcome_단축키_카드는_…`) | 같음, 앞 간격 24는 조회 실패 뒤에도 적용 |

### 2.2 좁은 영역 (d)

원본 안쪽 열은 행 방향 flex 컨테이너(`flex justify-center`)의 항목이고 `w-96`은 `width: 24rem`(Tailwind v4 `--spacing` × 96)입니다. flex 항목 기본 `flex-shrink: 1`, `min-width: auto`(내용 최소 폭)이므로 영역이 384보다 좁으면 열이 영역 폭까지 줄고 왼쪽 끝에 붙습니다. 내용 최소 폭은 `whitespace-nowrap`·`shrink-0` 버튼 중 가장 넓은 것(native가 잰 시스템 글꼴 폭 141.4px, 2.3절)이고 카드 grid는 `minmax(0, 1fr)`이라 0입니다. native는 `min(384, 영역 폭)`이라 같은 결과입니다(수정 전후 동일). 영역이 가장 넓은 버튼보다 좁은 경우(원본은 가운데 기준 양쪽 넘침, native는 오른쪽 잘림)는 6절에 적었습니다. 이 판단은 CSS 규칙을 읽은 것이고 브라우저 실측은 아닙니다.

### 2.3 버튼 줄바꿈 (f)

원본 수치: 기본 버튼 폭 = 12 + 16 + 8 + 글자 폭 + 12, outline은 테두리 2를 더합니다. 실제 App에서 native(egui)가 시스템 UI 글꼴 14px medium으로 잰 버튼 폭은 Open Folder 130.8, Open File 113.7, New Terminal 141.4이고, 한 줄 합은 130.8 + 8 + 113.7 + 8 + 141.4 = 401.9 > 384라 flex-wrap 규칙으로 New Terminal이 둘째 줄입니다. 이 값은 브라우저 측정이 아니라 native 측정 폭으로 계산한 것입니다. 글자 폭(82.8·63.7·91.4)이 브라우저와 ±4% 달라도 합은 391.9~411.9로 384를 넘으므로 원본도 둘째 줄이라는 결론은 바뀌지 않습니다. 사용자 캡처의 둘째 줄 New Terminal은 원본과 같은 동작입니다(refuted). 고친 것은 줄 사이 간격(3 → 8)뿐입니다. 검사는 측정한 폭으로 flex-wrap 규칙(앞 버튼 오른쪽 + 8 + 폭 ≤ 열 오른쪽이면 같은 줄, 아니면 앞 줄 아래 + 8)을 버튼마다 단언합니다.

### 2.4 탭 줄 아래 빈 띠와 가로선 (4)

원본 `src/widgets/editor-area/pane-node-view.tsx` 173-177: pane은 `!zen`이면 항상 `PaneTabBar`를 그리고 그 바로 아래가 내용 칸입니다(breadcrumb·도구 줄 없음, 198-202·267-271의 Welcome도 같은 칸). `PaneTabBar`(`pane-tab-bar.tsx` 257-286)는 `h-9 border-b bg-tab-bar-background`라 탭이 하나뿐이거나 없을 때 빈 띠와 아래 선으로 보입니다. native `shell.rs` `pane_tree`의 leaf도 높이 36 탭 막대와 아래 선을 그리고 `content.min.y = bar.bottom()`에서 Welcome을 그립니다. UI 측정(3절)에서 pane Welcome 영역 위끝 65 = 제목줄 29 + 탭 막대 36입니다. 원본과 같아 결함이 아닙니다(refuted).

## 3. native 측정 (수정 후)

UI 하네스(`tests/workbench.rs`의 `welcome_render`, 글꼴은 egui 기본에 medium·semibold 이름만 연결, 단축키 6개, 최근 없음, 배율 1). 열 왼쪽 = 영역 가운데 − 폭/2, 세로 가운데 = (제목 위 + 카드 아래)/2.

| 사용처 | 창 | 영역 | 제목 | 힌트 | 버튼 1·2·3 | 카드 | 판정 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 프로젝트 0개 | 1100×800 | (0,29)-(1100,776) | (358,236.5)-(419,268.5) | 272.5-292.5 | (358,316.5) (512.9,316.5) (358,360.5) | (358,444.5)-(742,568.5) | 가운데 402.5 = 영역 가운데 |
| 프로젝트 0개 | 320×800 | (0,29)-(320,776) | (0,236.5) | 272.5 | (0,316.5) (154.9,316.5) (0,360.5) | (0,444.5)-(320,568.5) | 열 = 영역 폭 320 |
| 프로젝트 0개 | 1100×380 | (0,29)-(1100,356) | (358,69) = 위 + 40 | 105 | (358,149) … (358,193) | (358,277)-(742,401) | 끝까지 스크롤하면 카드 아래 = 356 − 40 |
| Welcome 탭 | 1100×800 | (297,65)-(1100,776) | (506.5,266.5)-(567.5,298.5) | 302.5 | (506.5,346.5) (661.4,346.5) (506.5,390.5) | (506.5,450.5)-(890.5,574.5) | 가운데 420.5 = 영역 가운데 |
| Welcome 탭 | 600×800 | (274.6,65)-(600,776) | (275,266.5) | 302.5 | (275,346.5) (429.9,346.5) (275,390.5) | (275,450.5)-(600,574.5) | 열 = 영역 폭(픽셀 반올림 0.4) |
| Welcome 탭 | 1100×380 | (297,65)-(1100,356) | (506.5,105) = 위 + 40 | 141 | (506.5,185) … (506.5,229) | (506.5,289)-(890.5,413) | 끝까지 스크롤하면 카드 아래 = 356 − 40 |

빈 pane(`welcomeOnEmptyEditor`)은 같은 함수이고 검사에서 Welcome 탭과 제목 위·카드 아래가 같음을 단언합니다. 하네스 버튼 글자는 locale 키 그대로라 폭(146.9·130.7·182.3)이 실제와 다릅니다. 실제 App(시스템 글꼴, 1100×800): 프로젝트 0개 제목 (358,236.5)-(426,268.5), 버튼 (358,316.5)-(488.8,352.5)·(496.8,316.5)-(610.5,352.5)·(358,360.5)-(499.4,396.5), 카드 (358,444.5)-(742,568.5). Welcome 탭 영역 (297,65)-(1100,776), 제목 (506.5,266.5), 카드 (506.5,450.5)-(890.5,574.5). 두 경우 모두 제목 글꼴 `FontId { size: 24.0, family: Name("taide-ui-semibold") }`, 자간 −0.6.

## 4. 실패 검사 → 통과 기록

수정 전 기준(제품 코드를 되돌리지 않고 검사를 먼저 쓴 뒤 실행): UI 크레이트 전체 1036개 통과(`-- --skip snippet_ --skip 설치된_monaco`), 앱 lib `welcome shell` 필터 40개 통과.

1. 검사 작성 뒤 실행 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/fix-desktop-6 --test workbench -- welcome_` → 5 통과, 3 실패:
    - 열 검사: `NoProjects wide: flex-wrap gap-2 puts button 2 at (358, 115)` — 제목 (358,29)-(405.6,50), 힌트 53-68, 버튼 71·71·110(줄 간격 3), 카드 191-315. 세로 위 붙음, 간격 3.
    - 글꼴·간격 검사: `text-2xl font-semibold` — `FontId { size: 18.0, family: Proportional }`.
    - 최근 행 검사: `hover:bg-app-sidebar-item-hover rounded-md` — 배경 `[]`.
2. 구현 뒤 같은 명령 → 1 실패(최근 행 높이 36, egui `Button::frame(false)`가 안쪽 여백을 0으로 둠, 벤더 `widgets/button.rs` 354-358) → 여백을 내용 atom 안에 넣도록 고친 뒤 8 통과.
3. 실제 App 검사 2개는 UI 수정 뒤에 썼고 처음부터 통과했습니다. 따라서 "실제 App 경로가 고친 UI 코드에 닿는다"는 것은 통과 검사로만 입증됐고 수정 전 실패로는 입증되지 않았습니다. 수정 전 실패는 같은 UI 함수(`NativeShell::welcome`)를 그리는 UI 하네스 검사 3개(1번)로만 확인했습니다. 보강 근거(코드 읽기, 실행 아님): 기준 커밋 fd704272의 `NativeShell::welcome`은 열을 `pos2(left, rect.top())`에 두고 제목을 `ui.heading("TAIDE")`(egui 18px Proportional)로 그렸습니다(`git diff HEAD -- native/taide-native-ui/src/shell.rs`의 삭제 줄). 실제 App 검사의 `assert_original_column`은 열 세로 가운데(허용 1px)와 `FontId { size: 24.0, family: Name("taide-ui-semibold") }`를 단언하므로 그 코드에서는 두 단언 모두 성립할 수 없습니다. 제품 코드를 되돌려 실행하지는 않았습니다(지시).
4. 전체 실행에서 `presentation::tests::shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다` 실패(`panel.sectionHeader`가 없는 테마에서 오류). 동결 뒤 추가된 색은 원본 `:root` 기본색으로 내려가는 규칙이라 `color_or_root_default`와 `ROOT_DEFAULT_COLORS`(`global.css` 47 `--taide-panel-section-header: #a6adc8`)로 고치고 검사의 root 기본색 필드 목록에 한 줄 더했습니다 → 통과.

## 5. 검증 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6`이고 최종 코드에서 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 종료 0(벤더 egui `f32::EPSILON` 경고만) |
| UI `cargo test --quiet … --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1039 통과, 0 실패(수정 전 1036, workbench 83 → 86). `snippet_`·`설치된_monaco`는 worktree에 `node_modules`가 없어 빼었고 메인 병합 게이트가 실행합니다 |
| UI `cargo clippy --quiet … --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| UI `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 종료 0 |
| 앱 `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 종료 0 |
| 앱 `cargo test --quiet … --lib -- welcome shell string_audit --test-threads=2 --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다` | 44 통과, 0 실패(수정 전 `welcome shell` 40 + 새 실제 App 2 + `string_audit` 2) |
| 앱 `cargo clippy --quiet … --all-targets -- -D warnings` | 종료 0 |
| 앱 `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0 |

실행하지 않은 것: 앱 lib 전체(메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), UI 기본 feature(`native-host` 없음) 단독 check(새 모듈 없음, 바꾼 코드는 egui만 씀), 배율 2 측정, GUI.

문서: 기능표는 근거가 바뀐 shell-26·27·29·30·31 행 끝에 "갱신(2026-12-14, fix-desktop-6 welcome)"을 붙였습니다(상태는 모두 complete 그대로, shell-28 단축키 카드는 바뀐 것이 없어 두었습니다). 영역 문서(`docs/handoff/native-completion/10-remaining-shell.md` 등)에는 shell-26~31 절이 없어 고치지 않았습니다.

## 6. 원본과 다르게 둔 점

- 줄 높이 19.5: egui가 배율 1에서 줄 높이를 픽셀로 맞춰 20으로 그립니다(힌트 272.5-292.5). 배율 2에서는 19.5입니다. 검사 허용치 0.5.
- 스크롤 막대: 원본은 `::-webkit-scrollbar { width: 10px }`(`global.css` 325-339)라 내용이 넘칠 때 막대가 10px를 차지해 열 가운데가 5px 왼쪽으로 갑니다. native는 egui 기본 떠 있는 막대라 폭을 차지하지 않습니다. 원본의 브라우저 막대 동작을 따로 재현하지 않았습니다.
- 내용 최소 폭보다 좁은 영역(가장 넓은 버튼 약 141px 미만): 원본은 가운데 기준 양쪽으로 넘쳐 왼쪽이 보이지 않고, native는 열 = 영역 폭이라 버튼이 오른쪽에서 잘립니다. pane이 이만큼 좁아지는 경우만 해당하고 원본 쪽이 더 나은 동작이 아니므로 그대로 두었습니다.
- 세로 가운데는 직전 패스의 열 높이로 계산합니다. 처음 그릴 때와 열 높이가 0.5px 넘게 바뀐 프레임(창 크기 변경, 최근 목록 도착)에는 `request_discard`로 같은 프레임 안에서 한 번 더 그립니다(egui 기본 최대 2패스, 기존 선례 `keybinding-editor.rs` 1171).
- `tracking-tight`는 CSS가 마지막 글자 뒤에도 자간을 더하고 egui는 글자 사이에만 더합니다. 제목 폭이 0.6px 다를 수 있습니다.
- 레일 `+` 메뉴의 최근 행(`welcome_recent_row`의 `RecentRowPlace::RailMenu`)은 바꾸지 않았습니다. 원본 메뉴 행(`sidebar-add-project-menu.tsx` 61-78)도 경로가 `text-xs`인데 native는 egui Small 9px입니다. 이 묶음 범위(Welcome) 밖이라 8절 후보로 남깁니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 0개로 앱을 연다 | Welcome 내용(제목·힌트·버튼·단축키 카드)이 창 본문의 가로·세로 가운데에 있고, 제목이 24px 굵은 글씨, 제목·힌트·버튼 줄 사이에 간격이 보인다 | 2.1절, 3절 |
| 프로젝트를 열고 Welcome 탭(또는 탭이 없는 pane)을 본다 | 같은 열이 탭 줄 아래 편집 영역의 가로·세로 가운데에 있다 | 2.1절, 2.4절 |
| 창 높이를 내용보다 낮게 줄인다 | 제목이 위에서 40px 아래에서 시작하고, 스크롤하면 카드 아래에 40px 여백이 남는다 | `py-10`, `my-auto` |
| 다른 최근 프로젝트가 있을 때 Welcome의 최근 행에 마우스를 올린다 | 둥근 hover 배경이 보이고, 폴더가 없어진 행 위에서는 금지 커서와 반투명 배경 | 84-100행 |

## 8. 같은 원인 후보 (UI crate 빈 상태 화면)

원인은 "가운데 정렬할 열을 위에서부터 그림"입니다. UI crate에서 빈 상태 문구를 그리는 곳을 키로 찾아 원본과 대조했습니다(전수 조사는 아님).

| 화면 | native | 원본 | 판정 |
| --- | --- | --- | --- |
| 편집기 "파일 없음" `editor.noFileOpen` | `shell.rs` `centered_and_justified` | `pane-node-view.tsx` 273 `items-center justify-center` | 같음 |
| 아웃라인 빈 상태 `outline.empty`·`outline.noActiveFile` | `symbol-outline.rs` 196-203 영역 가운데에 아이콘과 글자 | `outline-panel.tsx` 107 `flex-1 items-center justify-center` | 같음 |
| 검색 결과 없음 `search.noResults`·`searchEditor.noResults` | `search-panel.rs` 1281-1292 `paint_centered` | `search-panel.tsx` 255 `items-center justify-center` | 같음 |
| Git 변경 없음 `git.noChanges` | `git-scm.rs` 1246 | `git-panel.tsx` 630 `px-2 py-1.5 text-xs`(위 왼쪽) | 원본도 가운데 아님 |
| 파일 기록 없음 `git.noFileHistory` | `git-history.rs` 237 | `file-history-panel.tsx` 90 `px-2 py-2 text-xs` | 원본도 가운데 아님 |
| 사용자 테마·스니펫·프로젝트 없음 `themeEditor.noCustomThemes`, `snippetEditor.noFiles`·`noSnippets`, `app.noProjectOpen` | 설정·스니펫 화면 목록 자리 | 각 목록 자리의 `span text-xs` | 원본도 가운데 아님 |
| 레일 `+` 메뉴 최근 행 경로 글자 | egui Small 9px | `text-xs` 12px | 다른 원인(글자 크기), 이번 범위 밖 |

갱신(2026-12-15 fix-desktop-10 visual): 레일 메뉴 최근 행(경로 12/16, 이름 14/20, 항목 여백·hover)을 고쳤고, 6절의 스크롤 막대 폭은 공용 규칙이 없고 Welcome만의 문제가 아니라 deferred로 범위를 적었습니다. QA `2026-12-15-native-lane-fix-desktop-10-visual.md` 2.3·2.5절.

## 9. 테스트 부채

- 스크롤 막대 폭(6절): 재현 조건 = 내용이 넘치는 낮은 창. 생략 이유 = 원본 브라우저 막대 동작이고 native 공용 스크롤 정책 결정이 필요. 남은 위험 = 넘칠 때 열 가운데 5px 차이. 실행 시점 = 스크롤 막대 정책을 정할 때. 갱신(2026-12-15 fix-desktop-12 scrollbar): 해소. Welcome 이 원본 기본 막대(폭 10)를 그리고 열이 5px 왼쪽으로 감, UI workbench `welcome이_넘치면_…`·`welcome_열은_…`(낮은 창 기대값 갱신). QA `2026-12-15-native-lane-fix-desktop-12-scrollbar.md`.
- 배율 2(Retina) 측정: 하네스는 배율 1만 씁니다. 줄 높이 19.5의 반올림 차이만 예상되며 실기 항목으로 확인합니다.
- 실제 App 검사의 수정 전 실패는 실행하지 않았습니다(4절 3번).
- 세로 가운데 두 번 그리기(6절, 10절에서 추가): 재현 조건 = 열 높이가 0.5px 넘게 바뀌는 프레임. 처음 그릴 때와 최근 목록 도착 때는 한 번이지만, pane 폭이 384보다 좁은 상태에서 크기 조절을 끌면 버튼·문구 줄바꿈이 바뀌는 프레임마다 `request_discard`로 shell 전체가 같은 프레임에 두 번 그려집니다(줄바꿈이 바뀌지 않는 프레임은 높이가 같아 한 번). 창 높이 조절은 열 높이를 바꾸지 않아 해당하지 않습니다. 생략 이유 = 기능 결함이 아니라 성능이고 egui 최대 패스 수(기본 2)로 상한이 있습니다. 남은 위험 = 그 프레임들의 비용 약 2배. 실행 시점 = 성능 측정 lane이 pane 크기 조절 프레임 시간을 잴 때.

## 10. 수정 (fix-desktop-6 lane 리뷰 반영, 2026-12-14)

차단 항목은 없었습니다. 제품 코드는 바꾸지 않았고 검사 파일의 doc 주석 두 곳과 문서만 고쳤습니다.

### 10.1 과대 판정

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| 기능표 shell-29의 "실제 글꼴 폭으로 확인했습니다(한 줄 합 401.9 > 384)"는 native egui가 잰 시스템 글꼴 폭에 ±4% 여유를 둔 계산이고 브라우저 측정이 아님 | 맞습니다. 버튼 폭은 실제 App 검사 중 egui가 잰 값입니다 | 기능표 shell-29와 이 문서 2.2·2.3절을 "native(egui)가 잰 시스템 글꼴 폭으로 계산, 브라우저 측정 아님"으로 고쳤습니다. 결론(391.9~411.9 모두 384 초과라 New Terminal 둘째 줄)은 그대로입니다 |
| 4절 3번: 실제 App 검사 2개가 UI 수정 뒤 작성돼 "실제 App 경로 도달"은 통과로만 입증, 수정 전 실패로는 입증되지 않음 | 맞습니다. 제품 코드를 되돌려 실행하는 것은 지시로 금지라 실행 근거는 더할 수 없습니다 | 4절 3번에 입증 범위를 명시하고 기준 커밋 fd704272의 코드 근거(열을 `rect.top()`에 두고 `ui.heading`으로 그림 → 세로 가운데·24px semibold 단언이 성립 불가)를 실행 아님으로 표시해 더했습니다. 기능표 shell-26·29·31의 실제 App 검사 이름 뒤에 같은 단서를 붙였습니다. 판정(complete)은 유지합니다: 완료 기준(구현 + 실제 앱 경로 + 해당 동작 자동 검사)은 통과 검사로 충족되고, 빠진 것은 실제 App 검사 자체의 수정 전 실패 기록입니다 |

### 10.2 비차단 항목

| 리뷰 지적 | 처리 |
| --- | --- |
| 비공개 검사 도우미 두 곳의 새 `///` doc 주석(지시는 공개 API만 예외) | 지웠습니다: UI `tests/workbench.rs` `welcome_snapshot` 위, 앱 `src/application-welcome-layout-tests.rs` `assert_original_column` 위. 주석이 담던 설명은 여기 남깁니다. `welcome_snapshot`의 영역 = 프로젝트 0개면 제목 줄과 상태 줄 사이 본문(`app-shell.tsx` 183-190), Welcome 탭·빈 pane이면 탭 막대 아래 pane 칸(`pane-node-view.tsx` 173-202·267-271)이며 같은 pane에 파일 탭을 띄웠을 때 내용 칸으로 잽니다. `assert_original_column` = `welcome-screen.tsx` 47-70의 `w-96`·`justify-center`·`my-auto` 열, `text-2xl font-semibold tracking-tight` 제목, `flex flex-wrap gap-2` 버튼 줄 |
| 앱 lib 전체 미실행, 좌측 pane Welcome을 쓰는 tab boundary·error boundary 검사가 `welcome shell` 필터 밖 | 두 모듈을 실행했습니다: `--lib -- application::error_boundary_tests tab_boundary_tests welcome_layout_tests --test-threads=2` → 39 통과, 0 실패(9.86초). 앱 lib 전체는 메인 병합 게이트에서 실행합니다 |
| `ShellColors.section_header`를 구조체 중간(muted 다음)에 둠 | 그대로 두었습니다. 리뷰가 확인한 대로 지금 다른 lane 변경과 겹치는 hunk가 없고, 끝으로 옮기면 리터럴 5곳의 diff가 다시 생기며 다른 lane이 필드를 더할 자리(끝)와 오히려 겹칠 수 있습니다. 병합 때 `ShellColors` 리터럴 충돌은 필드 한 줄씩 합치면 됩니다 |
| 기능표 합계: editor-97 새 행(partial)이 생겼는데 상단 합계 표와 "613행 중 … 582행(99.1%)" 문장은 그대로 | 지시대로 상단 합계는 건드리지 않았습니다. 메인이 병합 뒤 `bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote`로 다시 세어야 합니다(다른 lane이 행을 더하지 않았다면 editor 96 → 97행, partial 5 → 6, 합계 613 → 614). 다른 lane도 editor 표 끝에 행을 더하면 같은 자리에서 충돌할 수 있습니다 |
| 세로 가운데 두 번 그리기의 성능 | 9절 테스트 부채에 재현 조건·남은 위험·실행 시점을 적었습니다 |

### 10.3 검증 (이번 수정 뒤 실행)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test workbench -- welcome_` | 8 통과, 0 실패 |
| 앱 `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- application::error_boundary_tests tab_boundary_tests welcome_layout_tests --test-threads=2` | 39 통과, 0 실패(9.86초) |
| UI `cargo check --quiet … --all-targets --features native-host,inspection` | 종료 0(벤더 egui `f32::EPSILON` 경고만) |
| 앱 `cargo check --quiet … --all-targets` | 종료 0(벤더 경고만) |
| UI·앱 `cargo fmt --manifest-path … -- --check` | 둘 다 종료 0 |
| `git -C <worktree> log -S"CursorIcon::Text" --oneline --name-status -- native/taide-native-ui native/taide-native-app` | vendored egui 파일 두 개를 더한 40057316과 그 파일을 옮긴 a14819f0뿐(커서 문서 5절 5번 근거) |

실행하지 않은 것: UI 크레이트 전체·앱 lib 전체 재실행(바뀐 것은 doc 주석 삭제뿐이라 위 필터 실행과 check로 확인), clippy 재실행(같은 이유), GUI.
