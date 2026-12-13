# 2026-12-13 native lane fix-desktop-2 3/3: visual (cap-1 ~ cap-6)

lane `fix-desktop-2`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-2`(브랜치 `lane/fix-desktop-2`, 시작 커밋 `35d27959`). 시작 시 앞 묶음(fonts·scroll)의 미커밋 변경(앱 crate 글꼴·perf 파일과 문서)이 있었고 그대로 두고 이어서 작업했습니다. 이 묶음은 그 파일들을 건드리지 않았습니다. GUI는 실행하지 않았습니다. 버그 문서: `docs/bug/2026-12-13-native-icon-button-frame.md`(cap-1), `docs/bug/2026-12-13-native-chrome-border-lines.md`(cap-3·cap-4), `docs/bug/2026-12-13-native-add-sized-centered-text.md`(cap-2·cap-5), `docs/bug/2026-12-13-native-settings-toc-weight-hover.md`(cap-6).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| cap-1 | fixed(리뷰 반영으로 크기 16×16까지, 10절) | `native/taide-native-ui/src/shell.rs`(`icon_button` 추가, `tab_action_button`·`close_button`이 사용), `presentation.rs`(`shell_colors`에 `list_hover`, root 기본색 1개) | UI `--test workbench` `탭_닫기_버튼은_원본_icon_button처럼_평소와_탭_hover에는_배경이_없고_버튼_hover에만_list_hover_4px_둥근_배경을_그린다`, `슬롯_헤더_닫기_버튼은_원본처럼_평소에_배경이_없고_hover에만_app_sidebar_item_hover_4px_둥근_배경을_그린다`, 실제 App `application::project_rail_tests::실제_app_탭_닫기_버튼은_평소에_배경이_없고_hover에만_테마_list_hover_4px_둥근_배경을_그린다` |
| cap-2 | deferred | 없음 | 없음. 결함 확정(아래 2.2), 고칠 파일 `native/taide-native-ui/src/explorer.rs`가 이 lane 금지 파일(rw-fix-explorer lane 동시 수정)이라 고치지 않음 |
| cap-3 | fixed | `shell.rs`(`title_bar`, `TITLE_HEIGHT` = 28 + 1) | UI `제목줄_하단선은_원본_border_b처럼_28px_제목_아래_1px에_tab_bar_tab_border로_그리고_본문은_그_아래에서_시작해_선을_덮지_않는다`, 실제 App `application::project_rail_tests::실제_app_제목줄_하단선은_테마_tab_border로_28px_아래_1px에_남고_상태바_상단선은_상태바_안_첫_1px에_남아_덮이지_않는다` |
| cap-4 | fixed | `shell.rs`(상태바 상단선 1줄) | UI `상태바_상단선은_원본_h_6_border_t처럼_상태바_안_첫_1px에_app_border로_그려_배율_2에서도_본문_배경에_덮이지_않는다`, 실제 App 위 cap-3 검사(같은 검사가 두 선을 봄) |
| cap-5 | fixed | `settings-view.rs`(언어 목록 항목, 사용자 테마 이름), `theme-editor.rs`(`leading_label` 추가, 색·syntax 행 라벨) | UI `--lib` `settings_view::sections_view::tests::언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다`, `…::사용자_테마_이름은_원본_justify_between_truncate처럼_행_테두리_안_왼쪽_8px에서_시작한다`, `theme_editor::tests::native_theme_editor_token_라벨은_원본_justify_between_truncate처럼_카드_내용_왼쪽에서_시작한다`, 실제 App `domains::settings::settings_consumers_tests::실제_언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다` |
| cap-6 | fixed | `settings-view.rs`(목차 버튼: `leading_row_button` 추가, medium 글꼴, hover 배경·글자색) | UI `--lib` `settings_view::sections_view::tests::목차_항목은_원본_font_medium이고_hover에_item_hover_배경과_foreground_글자를_보이며_활성_항목도_hover_배경이_이긴다`, 실제 App `domains::settings::settings_consumers_tests::실제_목차_항목은_원본_font_medium이고_hover에_테마_item_hover_배경과_foreground_글자를_보인다` |

검사 파일: `native/taide-native-ui/tests/workbench.rs`(끝에 4개와 보조 함수), `native/taide-native-ui/src/settings-sections-view-tests.rs`(목차 검사 뒤 3개), `native/taide-native-ui/src/theme-editor-tests.rs`(스크롤 검사 뒤 1개), `native/taide-native-app/src/application-project-rail-tests.rs`(끝에 2개), `native/taide-native-app/src/application-settings-consumers-tests.rs`(user-4 검사 뒤 2개). 앱 crate 소스 코드는 바꾸지 않았습니다(검사 파일만).

## 2. 원본 근거와 원인

### 2.1 cap-1 탭 닫기 버튼의 원형 배경

- 원본: `src/features/tab/tab-item.tsx` 67-86 `IconButton`, `className={cn(ICON_BUTTON_CLASS, 'ml-auto size-4 shrink-0')}`. `src/shared/constants/ui-class.ts` 1-2 `ICON_BUTTON_CLASS = 'text-app-sidebar-icon-default hover:bg-list-hover-background hover:text-app-foreground flex items-center justify-center rounded-sm …'`. `src/shared/ui/icon-button.tsx`는 배경 없는 `<button>`입니다. 그래서 평소와 탭 hover에는 배경이 없고(글자 X 12px만), 버튼 자체 hover에만 16×16 `list.hoverBackground` 배경이 `rounded-sm`(`global.css` 156·293 `--radius-sm` = 0.375rem − 2px = 4px)로 깔립니다. 누름(`:active`) 스타일은 없습니다.
- 같은 원인의 다른 곳: slot 헤더 닫기 `src/features/shell-slot/shell-slot-header.tsx` 49-55 `IconButton … className='hover:bg-app-sidebar-item-hover flex size-4 … rounded-sm'`, 평소 배경 없음, hover `appSidebar.itemHover`.
- native(수정 전): `shell.rs` `tab_action_button`·`close_button`이 `ui.add_sized(Vec2::splat(ICON_SIZE), egui::Button::new(""))`. egui `Button` 기본 frame은 상태가 Inactive여도 `button_style`의 `weak_bg_fill`(`native/vendor/egui-input/src/widget_style.rs` 146-170)을 칠하고, 앱 visuals(`presentation.rs` `visuals` 204-235)가 Inactive `weak_bg_fill` = `button.background`, `bg_stroke` = `panel.inputBorder`, 모서리 6px로 둡니다. 버튼 높이는 18px이었고 16×18 상자에 반지름 6px가 그려져 원형처럼 보였습니다(수정 전 실패 출력 3.1). hover에는 `button.hoverBackground`가 칠해졌습니다.
- 높이 18의 원인(리뷰 반영으로 고친 설명, 10절): egui `Button::atom_ui`가 `small()`이 아니면 `min_size.y`를 `interact_size.y`(기본 18, 벤더 `style.rs` 1460) 이상으로 올립니다(벤더 `widgets/button.rs` 315-318). 처음에는 "`add_sized`가 탭 가로 줄 높이로 늘린다"고 적었으나 틀렸습니다. 24px 높이 slot 헤더에서도 16×18이 나왔고(3.1 `[643.5 32.0] - [659.5 50.0]`), `add_sized`를 뺀 첫 수정 뒤에도 16×18이 남았습니다.
- 언제부터: `40057316`(2026-10-06) 첫 체크포인트. 검토 구간 회귀 아님(`git log -S`).

### 2.2 cap-2 사이드바 제목(프로젝트 이름) 왼쪽 여백

- 원본: `src/widgets/explorer/explorer-panel.tsx` 203-206 `flex h-8 … justify-between gap-1 border-b px-2`, `h2 … truncate text-xs font-medium tracking-wide uppercase`. 패널 왼쪽 + 8px에서 글자가 시작합니다(원본 스크린샷 rail 56 + 8 = x 64).
- native: `native/taide-native-ui/src/explorer.rs` `header` 1255-1273. 왼쪽 `HEADER_PADDING` 8px 뒤 `ui.add_sized(egui::vec2(caption_width, HEADER_HEIGHT), egui::Label::new(caption.to_uppercase()).size(HEADER_FONT_SIZE)).truncate())`. `add_sized`는 `Layout::centered_and_justified`(`native/vendor/egui-input/src/ui.rs` 1542-1551)로 넣고, `Label`은 그 칸에서 `allocate_exact_size` → `align_size_within_rect`로 가운데에 놓입니다. 그래서 제목이 `caption_width`(= 탐색기 폭 − 16 − 도구 막대 102 − 4) 칸의 가운데에 그려져, 이름이 짧을수록 원본보다 오른쪽에서 시작합니다(캡처 x 81). user-4·cap-5와 같은 원인입니다.
- 판정: 결함. 이 lane 지시가 `explorer.rs`를 고치지 말라고 정해 deferred입니다. 고칠 방법: `add_sized` 대신 `crate::theme_editor::leading_label(ui, egui::vec2(caption_width, HEADER_HEIGHT), RichText…)`(이 묶음에서 추가한 공개 함수, 3.5)을 쓰면 됩니다. 검사는 UI 하네스에서 탐색기 머리 제목 글자 왼쪽 = 패널 왼쪽 + 8, 그리고 실제 App에서 같은 단언. 원본 `font-medium`·`tracking-wide`도 아직 없습니다(같은 행의 남은 차이).
- 코드 이력: 현재 줄은 `598f4ce9`(2026-12-04, 탐색기 트리 위젯을 UI crate로 이동)로 옮겨 온 것입니다.

### 2.3 cap-3 제목줄 하단선

- 원본: `src/widgets/app-shell/app-shell.tsx` 178-181 `{IS_MAC && (<div className='border-tab-bar-tab-border shrink-0 border-b'><TitleBarContent …/></div>)}`, `src/features/window/title-bar.tsx` 19 `flex h-7 …`. 제목 내용 28px 아래에 1px `tabBar.tabBorder` 선이 있어 제목 영역이 29px이고, 본문(`flex min-h-0 flex-1`)은 y = 29부터입니다. zen 여부와 상관없이 그립니다(조건은 `IS_MAC`뿐).
- native(수정 전): `shell.rs` `title_bar` 1075-1083. 제목 영역을 `TITLE_HEIGHT` 28로 잡고 `hline(title.x_range(), title.bottom(), Stroke::new(BORDER_WIDTH, self.colors.border))`로 선 중심을 y = 28에 둔 뒤 본문을 y = 28부터 그렸습니다. 색은 `app.border`(원본 `tabBar.tabBorder`와 다른 토큰), 위치는 user-3과 같은 방식이라 픽셀 맞춤 뒤 배율 1에서 y = 28~29, 배율 2에서 27.5~28.5를 칠하고 그 뒤 rail·탐색기·탭바 배경(y = 28부터)이 덮었습니다(실패 출력 3.2).
- 언제부터: `40057316`.

### 2.4 cap-4 상태바 상단선

- 원본: `src/features/window/status-bar.tsx` 97 `bg-app-sidebar-background border-app-border … flex h-6 … border-t px-2`. border-box라 24px 안 첫 1px(상태바 위끝 ~ +1)이 `app.border` 선입니다.
- native(수정 전): `shell.rs` `main_window` 상태바 714-718 `hline(status.x_range(), status.top(), …)`. 색 토큰은 원본과 같습니다. 선 중심이 상태바 위끝이라 배율 2에서 775.5~776.5를 칠하는데, 상태바는 `error_boundary::show`의 상태바 영역으로 잘리고(clip 위끝 776) 본문 배경이 776까지 나중에 칠해져 물리 1px(절반)만 남았습니다. 배율 1은 픽셀 맞춤으로 776~777이라 이미 맞았습니다.
- 언제부터: `40057316`.

### 2.5 cap-5 `add_sized`로 가운데 정렬된 글자

| 위치 | 원본 | native(수정 전) | 판정 |
| --- | --- | --- | --- |
| 설정 언어 선택 목록 항목(`settings-view.rs` `language` 팝업) | `src/features/settings/language-picker.tsx` 57-60 `CommandItem className='text-xs'`, 이름 `flex-1 truncate`. `src/shared/ui/command.tsx` 107-118 `flex … gap-2 rounded-sm px-2 py-1.5` → 행 왼쪽 + 8px에서 글자 시작 | `ui.add_sized([ui.available_width(), TOC_ROW_HEIGHT], Button…)` → 버튼 글자가 행 가운데 | 결함, 고침 |
| 사용자 테마 목록 이름(`settings-view.rs` `appearance`) | `src/features/theme/custom-theme-list.tsx` 21-22 `flex items-center justify-between gap-2 rounded-sm border px-2 py-1.5`, 이름 `truncate text-xs` → 테두리 1 + 8 = 행 바깥 왼쪽 + 9px | `add_sized([name_width, ICON_BUTTON_SIZE], Label.truncate())` → 이름이 982px 칸 가운데(실패 출력 3.4) | 결함, 고침 |
| 테마 편집기 색·syntax 행 라벨(`theme-editor.rs` `color_row`·`syntax_row`) | `src/features/theme/color-token-row.tsx` 20-21, `syntax-token-row.tsx` 21-23 `flex items-center justify-between gap-2 py-1`, 라벨 `truncate text-xs` → 카드 내용 왼쪽에서 시작 | `add_sized([width, ICON_BUTTON_SIZE], Label.truncate())` → 라벨이 칸 가운데 | 결함, 고침 |
| 탐색기 머리 제목(`explorer.rs`) | 2.2 | 2.2 | cap-2로 deferred |

- 언제부터: 세 곳 모두 `40057316`.

### 2.6 cap-6 설정 목차의 남은 차이

- 원본: `src/features/settings/settings-toc.tsx` 26-27 `text-app-sidebar-icon-default hover:bg-app-sidebar-item-hover hover:text-app-foreground rounded-md px-3 py-1.5 text-left text-xs font-medium transition-colors`, 활성 `bg-app-sidebar-item-active text-app-foreground`.
  - `font-medium`(500).
  - hover: 배경 `appSidebar.itemHover`, 글자 `app.foreground`.
  - 활성 항목에 hover: Tailwind v4(`package.json` `tailwindcss` 4.3.3)의 `hover:` 유틸리티는 `:hover` 의사 클래스가 붙어 명시도(0,2,0)가 `bg-app-sidebar-item-active`(0,1,0)보다 높습니다. 그래서 활성 항목도 hover 동안 `itemHover` 배경이 보입니다(글자색은 둘 다 `app.foreground`).
- native(수정 전): `settings-view.rs` 목차 버튼이 보통 굵기 `RichText`이고, `.fill(선택이면 active, 아니면 투명)`과 고정 글자색이 모든 상태를 덮어 hover 때 바뀌지 않았습니다.
- 원본과 다르게 둔 점: `transition-colors`(150ms 색 전환)는 넣지 않았습니다. 같은 crate의 다른 목록·버튼 hover도 전환 없이 즉시 바뀌고(`ui_button` 등), cap-6 지시 범위(굵기, hover 배경, hover 글자색) 밖입니다.

## 3. 실패 검사 → 통과 기록

모든 명령: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-2`.

### 3.1 cap-1, 3.2 cap-3, 3.3 cap-4 (UI 하네스, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection … --test workbench -- 탭_닫기_버튼은_원본_icon_button 슬롯_헤더_닫기_버튼은 제목줄_하단선은 상태바_상단선은
---- 제목줄_하단선은_… ----
panicked at tests/workbench.rs:9445:5:
[
    "ppp=1: [\"stroke Stroke { width: 1.0, color: #A0_A0_A0_FF }\", \"rows Rangef { min: 28.0, max: 29.0 }\", \"covered by [[[0.0 28.0] - [56.0 776.0]], [[56.0 28.0] - [296.0 776.0]], [[297.0 28.0] - [1280.0 64.0]], …]\"]",
    "ppp=2: [\"stroke Stroke { width: 1.0, color: #A0_A0_A0_FF }\", \"rows Rangef { min: 27.5, max: 28.5 }\", \"covered by […]\"]",
]
---- 탭_닫기_버튼은_… ----
hovered=None: [
    "button 0 [[376.6 38.0] - [392.6 56.0]]: [([[376.6 38.0] - [392.6 56.0]], #31_32_44_FF, CornerRadius { nw: 6, ne: 6, sw: 6, se: 6 })]",
    "button 1 …", "button 2 …",
]
---- 상태바_상단선은_… ----
[
    "ppp=2: [\"rows Rangef { min: 775.5, max: 776.5 }\", \"covered by [[[0.0 28.0] - [56.0 776.0]], [[56.0 52.0] - [296.0 776.0]], …]\"]",
]
---- 슬롯_헤더_닫기_버튼은_… ----
hovered=None: [
    "button 0 [[643.5 32.0] - [659.5 50.0]]: [([[643.5 32.0] - [659.5 50.0]], #31_32_44_FF, CornerRadius { nw: 6, … })]",
    "button 1 [[1256.0 32.0] - [1272.0 50.0]]: […]",
]
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 77 filtered out
```

(하네스 색: 제목선 주입색 `TITLE_BORDER`를 `tab_border`에 넣었는데 수정 전 선은 `border`(#A0A0A0)였습니다. 닫기 버튼 검사는 실제 `taide-dark` 테마 visuals를 적용해 앱과 같은 조건에서 봅니다. `#313244`가 그 테마의 `button.background`입니다.)

수정 뒤 같은 명령: 4 passed. 처음 수정 뒤 제목 글자 찾기가 "제목 = 탭 제목"을 가정해 실패했고(창 폭 1280에서 제목은 `탭 — 프로젝트` 결합 문자열), 검사의 찾기 조건을 `starts_with`로 고친 뒤 통과했습니다(구현 변경 없음).

### 3.4 cap-5·cap-6 (UI 하네스, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection … --lib --test workbench -- 목차_항목은_원본_font_medium 언어_목록_항목은 사용자_테마_이름은 token_라벨은 …
---- theme_editor::tests::native_theme_editor_token_라벨은_… ----
    "app/badge: 387.0625 vs title 45", "app/accent: 386.5 vs title 45", … (16항목),
    "keyword/keyword: 352.84375 vs title 45", "keyword/keyword: 28 vs title 45",
---- …::사용자_테마_이름은_… ----
    "Short: row [[261.0 295.4] - [1243.0 333.4]], text [[705.7 307.4] - [734.3 321.4]]",
    "A much longer synthetic custom theme name: row [[261.0 345.4] - [1243.0 383.4]], text [[599.2 357.4] - [840.8 371.4]]",
---- …::목차_항목은_원본_font_medium… ----
    "resting Appearance: (Some(#45_47_5A_FF), Some((#CD_D6_F4_FF, Proportional)))",
    "resting Language: (None, Some((#A6_AD_C8_FF, Proportional)))", … (14항목 모두 Proportional),
    "hovered Lsp: (None, Some((#A6_AD_C8_FF, Proportional)))",
    "hovered Appearance: (Some(#45_47_5A_FF), Some((#CD_D6_F4_FF, Proportional)))",
---- …::언어_목록_항목은_… ----
    "System: row [[268.0 362.0] - [314.0 390.0]], text [[272.0 369.0] - [310.0 383.0]]",
    "English: …", "한국어: …", "日本語: …",
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 490 filtered out
```

- 테마 편집기 검사의 `keyword/keyword: 28`은 검색어 입력칸 글자("keyword")를 라벨로 잘못 센 것이라 검색어를 `keywor`로 바꿨습니다(검사 조건 수정, 구현과 무관).
- 수정 뒤: `--lib --test workbench -- 목차 언어_목록_항목은 사용자_테마_이름은 token_라벨은 탭_닫기_버튼은_원본_icon_button 슬롯_헤더_닫기_버튼은 제목줄_하단선은 상태바_상단선은` → lib 8 passed(새 4 + 기존 목차 4), workbench 4 passed.

### 3.5 실제 App(수정 뒤 작성)

```
cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml … --lib -- 실제_app_탭_닫기_버튼은 실제_app_제목줄_하단선은 실제_목차_항목은_원본_font_medium 실제_언어_목록_항목은 --test-threads=2
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1438 filtered out
```

- 실제 App 검사는 구현 뒤에 써서 통과만 확인했습니다. 수정 전 실패는 같은 단언의 UI 하네스 검사로 확인했습니다(3.1~3.4). 진입 경로: `NativeApplication::new` → `eframe::App::logic`/`ui` → `NativeShell::show` → `main_window` → `title_bar`·상태바·탭(`tab_face` → `tab_action_button`), 설정은 같은 경로의 Settings 탭 → `settings_view::Views` → 목차·언어 팝업.
- 실제 App 색은 테마에서 읽은 값과 비교합니다: 탭 닫기 hover = `application.shell.colors.list_hover`이고 저장된 `Tokens::resolve(..).accent`(`list.hoverBackground`)와 같음을 함께 단언, 제목선 = `shell.colors.tab_border`, 상태선 = `shell.colors.border`, 목차 hover = `rail.item_hover`(`appSidebar.itemHover`), 활성 = `rail.item_active`, 글자 = `Tokens.foreground`/`muted_foreground`, 글꼴 = 앱이 등록한 `taide-ui-medium` family(등록 여부도 단언).

## 4. 구현

- cap-1: `shell.rs`에 `icon_button(ui, label, hover_fill)`을 두고 `Button::new(()).frame(false).small().min_size(16×16)`(atom 없음, 여백 없음)으로 16×16을 잡은 뒤(`small()`은 리뷰 반영 때 더함. 처음 판은 `small()`이 없어 16×18이었고 "정확히 16×16"이라는 처음 문장은 틀렸습니다, 10절) `response.hovered()`일 때만 `RADIUS_SM`(4px)으로 `hover_fill`을 칠합니다. 탭 닫기는 `ShellColors::list_hover`(`list.hoverBackground`), slot 닫기는 `rail.item_hover`(`appSidebar.itemHover`). 글리프 색 규칙(평소 `appSidebar.iconDefault`, 버튼 hover `app.foreground`)과 dirty 점은 그대로입니다.
- `ShellColors`에 `list_hover`를 더했습니다. 원격이 쓰는 `shell_colors`는 동결 뒤 추가 색에 root 기본값을 쓰는 규칙(`presentation-tests.rs` `shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다`)이라 `ROOT_DEFAULT_COLORS`에 `("list.hoverBackground", "#313244")`(원본 `global.css` 132 `--taide-list-hover-background`)를 더하고 그 검사의 목록에도 넣었습니다.
- cap-3: `TITLE_BAR_CONTENT_HEIGHT` 28(원본 `h-7`), `TITLE_HEIGHT` = 28 + `BORDER_WIDTH`(본문 시작 29). 선 중심은 `title.bottom() + BORDER_WIDTH / 2.0`(배율 1·2 모두 28~29), 색 `tab_border`. 제목 글자·드래그 영역은 그대로 28px 안입니다(글자 세로 가운데 14 단언).
- cap-4: 상태바 선 중심 `status.top() + BORDER_WIDTH / 2.0`(배율 1·2 모두 위끝~+1).
- cap-5: `theme-editor.rs`에 공개 함수 `leading_label(ui, size, text)`(왼쪽→오른쪽·세로 가운데 배치, `set_min_size(size)`로 칸 크기 유지, `Label::truncate`)을 두고 색 행·syntax 행·설정 사용자 테마 이름이 씁니다. 언어 목록 항목은 `settings-view.rs`의 `leading_row_button`(목차와 같은 왼쪽 정렬·채움 배치, widget `expansion`·`bg_stroke` 무력화)으로 바꾸고 좌우 여백 `LANGUAGE_ITEM_PADDING_X` 8(원본 `px-2`).
- cap-6: 목차 버튼도 `leading_row_button`으로 옮겨(user-4 배치 그대로) 버튼을 만들기 전에 이번 프레임 hover(`ui.rect_contains_pointer(ui.max_rect())`)를 넘깁니다. 배경 = hover면 `appSidebar.itemHover`, 아니면 활성 `itemActive`/투명. 글자 = hover 또는 활성이면 `app.foreground`, 아니면 `iconDefault`. 글꼴 = `font_families::medium`(앱이 등록한 medium face, 없으면 기본 비례 글꼴).

### 4.1 같은 원인으로 함께 고친 곳과 고치지 않은 곳

| 위치 | 원인 | 처리 |
| --- | --- | --- |
| slot 헤더 닫기 `close_button`(`shell.rs`) | cap-1과 같음(기본 frame 배경, 16×18) | 고침, 검사 `슬롯_헤더_닫기_버튼은_…` |
| 탐색기 머리 제목 `explorer.rs` | cap-5와 같음(`add_sized`) | cap-2로 deferred(금지 파일) |
| rail 미분류 구분선 `shell.rs` 1284행(`hline(.., top, ..)`) | 선 중심을 경계에 둠(cap-3·4와 같은 배치 방식) | 고치지 않음: 뒤에 칠하는 배경이 없어 덮이지 않고, 배율 2에서 0.5pt 위로 치우칠 뿐입니다. 기존 검사 `rail은_그룹마다_…_구분선을_긋는다`가 0.5 허용으로 통과합니다 |
| 슬롯 헤더 하단선·탭바 하단선·탭 사이선·보조 창 분리선 | 이미 `가장자리 − BORDER_WIDTH / 2` | 해당 없음 |
| `shell.rs`의 다른 `add_sized`(탭바 `+` 메뉴 1402·2080행) | `frame(false)` 빈 버튼이라 글자·배경 없음 | 해당 없음 |

### 4.2 기존 검사 조정

- `탭바_하단선은_layout의_포커스_pane만_focus_border로_그린다`(workbench)는 zen에서 "가로선 중 `tab_border` 색이 하나도 없다"를 단언했습니다. 원본 제목줄 하단선은 zen에서도 남고 색이 `tabBar.tabBorder`이므로(2.3, `app-shell.tsx` 178 조건은 `IS_MAC`뿐), 수정 뒤 제목선이 이 단언에 걸려 실패했습니다. 검사 의도(zen에서 탭바·slot 헤더 선이 사라짐)는 본문(y ≥ `TITLE_HEIGHT`) 가로선으로 한정해 그대로 단언하고, 제목선이 zen에서도 `tab_border`로 남는다는 단언을 더했습니다. 단언을 지우지 않았습니다.

### 4.3 묶음 지시의 "고치는 파일" 밖 변경과 사유

| 파일 | 변경 | 사유 |
| --- | --- | --- |
| `native/taide-native-ui/src/theme-editor.rs` | `leading_label` 추가, 라벨 2곳 | cap-5 지시가 "테마 편집기 라벨"을 대상으로 적었고, 다른 동시 lane(편집기·탐색기·터미널)의 파일이 아닙니다 |
| `native/taide-native-ui/src/presentation.rs` | `ROOT_DEFAULT_COLORS` 1줄, `shell_colors`의 `list_hover` 1줄 | 탭 닫기 hover 색(`list.hoverBackground`)을 데스크톱과 원격이 같은 `ShellColors`로 받게 하려면 필요합니다. 지시가 금지한 "편집기 부분"(`editor_appearance` 등)은 건드리지 않았습니다 |
| `presentation-tests.rs`, `project-group-dialog-tests.rs`, `project-display-dialog-tests.rs`(UI crate) | `ShellColors` 새 필드 1줄씩, root 기본색 목록 1줄 | 구조체 필드 추가에 따른 검사 fixture 갱신 |
| `native/taide-native-app/src/application-project-rail-tests.rs`, `application-settings-consumers-tests.rs` | 실제 App 검사 추가 | 실제 앱 경로 검사(앱 crate 소스는 바꾸지 않음) |

## 5. 검증 명령과 결과

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-2`) | 결과 |
| --- | --- |
| 수정 전 UI 전체: `cargo test --quiet --no-fail-fast --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1018 passed, 0 failed(37 바이너리, lib 487, workbench 77) |
| 수정 뒤 UI 전체(같은 명령) | 첫 실행: workbench 80 passed 1 failed(4.2의 기존 검사), 나머지 36 바이너리 945 passed(lib 491). 검사 조정 뒤 `--test workbench` 81 passed. 합계 1026 passed(새 검사 8 증가) |
| 수정 전 앱 lib 필터 A: `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- project_rail_tests settings_consumers_tests settings_view:: tab_menu_tests tab_drag_tests auxiliary_window_tests terminal_agent_tests settings_plugins_tests git::base_tests git::diff_tests claude_history_tests editor_boundary_tests tab_boundary_tests application::preview_tests --skip <휴지통 3> --test-threads=2` | 153 passed, 0 failed, 1285 filtered out |
| 수정 뒤 앱 lib 필터 A(같은 명령) | 157 passed, 0 failed, 1285 filtered out(수정 전 153 + 새 실제 App 검사 4) |
| 수정 전 앱 lib 필터 B: `… --lib -- settings theme_editor --skip <휴지통 3> --test-threads=2` | 86 passed, 0 failed, 1352 filtered out |
| 수정 뒤 앱 lib 필터 B(같은 명령) | 첫 실행 87 passed, 1 failed(`settings_plugins_tests::실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다`, 5.1). 단독 재실행 1 passed. 필터 B 재실행 88 passed, 0 failed, 1354 filtered out(수정 전 86 + 새 실제 App 검사 2) |

- 필터 A는 `TITLE_HEIGHT`를 쓰는 앱 검사 파일 전부(탭 경계·탭 메뉴·탭 끌기·보조 창·터미널 에이전트·git 3종·편집기 경계·미리보기·설정 plugins)와 rail·설정 소비자·설정 view 검사를 묶었습니다. 제목 영역이 1px 늘어 본문이 1px 줄어든 영향을 보기 위해서입니다.
- UI 전체 실행에서 빠진 것: `snippet_`·`설치된_monaco` 검사(worktree에 `node_modules`가 없어 bun oracle 실패, 이 묶음과 무관, 메인 병합 게이트에서 실행).
- `string_audit`: 사용자 문구를 추가하지 않아 실행하지 않았습니다.

### 5.1 흔들림 판정과 정적 검사

- 필터 B 첫 실행의 실패는 `application-settings-plugins-tests.rs` 334행 `assert_eq!(picks.requests.lock().unwrap().len(), picked + 1)`(가져오기 버튼 클릭 뒤 파일 선택 요청 수 0 → 1 기대, 실제 0)입니다. 같은 검사는 같은 빌드의 필터 A 실행에서 통과했고, 단독 재실행과 필터 B 재실행에서도 통과했습니다. 이 묶음은 설정 화면 각 행의 높이와 위치를 바꾸지 않았습니다(`leading_label`·`leading_row_button`은 바꾸기 전과 같은 크기를 `allocate_ui_with_layout`로 잡음). 그래서 다른 lane이 동시에 빌드하는 부하 아래에서 클릭이 프레임 사이 대기와 겹친 흔들림으로 판정했습니다. 원인 확인은 하지 않았습니다(테스트 부채 9절).
- `cargo check --quiet --all-targets --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection`: 통과(벤더 egui 기존 deprecated 경고 1건만).
- `cargo check --quiet --all-targets --manifest-path …/taide-native-app/Cargo.toml`: 통과(벤더 eframe·wry 기존 경고만).
- `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib`: 통과(exit 0, 바꾸지 않은 편집기·원격 파일의 기존 경고만).
- `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령: 처음 새 검사 파일 5개(UI 3, 앱 2)만 차이 → `cargo fmt` 적용(다른 파일 변화 없음) → `--check` 통과. 4.2 검사 조정은 fmt 적용 뒤에 했고 `--check`를 다시 통과했습니다.
- UI 전체 수치: 수정 뒤 전체 실행(위 표)은 fmt 적용 뒤, 4.2 조정 전 판입니다. 4.2 조정은 `tests/workbench.rs`만 바꿨고 그 바이너리를 다시 실행해 81 passed입니다.

## 6. 원본과 다르게 둔 점

- `transition-colors`(목차 hover 150ms 색 전환)는 넣지 않았습니다(2.6).
- 언어 목록 팝업의 폭은 원본 `w-(--radix-popover-trigger-width)`(트리거 폭)인데 native는 내용 폭으로 줄어 있습니다(수정 전 46px 행). 틀(`PopoverContent p-0` + `CommandGroup p-1`)·선택 표시(`list.activeBackground` + `ring-app-accent`)·체크 위치(`size-4`, 오른쪽 `px-2`)도 원본과 다릅니다. cap-5(글자 정렬) 밖이라 고치지 않았고 7절 후보로 남깁니다.
- 사용자 테마 행의 모서리(원본 `rounded-sm` 4px, native `ROW_RADIUS` 6px)와 버튼 사이 간격(원본 이름–버튼 묶음 `gap-2`, 버튼끼리 `gap-1`; native 둘 다 8px)도 다릅니다. cap-5 밖이라 7절 후보로 남깁니다.
- slot 헤더 닫기 글리프는 직접 그린 X(`rect.shrink(ICON_INSET)`, 리뷰 반영 뒤 16×16 버튼에서 8×8. 처음 판은 버튼이 16×18이라 8×10이었습니다)이고 원본은 lucide `X size-3`(획 6px)입니다. 배경 원인(cap-1)과 다른 차이라 고치지 않았습니다(7절).
- slot 헤더 닫기 버튼의 세로 위치: native는 헤더 24px의 가운데(헤더 위끝 + 4), 원본은 `h-6 border-b items-center`라 border 안 23px의 가운데(위끝 + 3.5)입니다. 0.5px 차이이고 cap-1(배경·크기) 밖이라 고치지 않았습니다(7절).

## 7. 남은 후보(이번에 고치지 않음)

| 위치 | 차이 | 남긴 이유 |
| --- | --- | --- |
| `explorer.rs` `header` 제목 | cap-2. 가운데 정렬, `font-medium`·`tracking-wide` 없음, 하단선이 경계 중심(1303-1312행) | 이 lane 금지 파일. rw-fix-explorer 병합 뒤 메인 또는 다음 lane이 2.2의 방법으로 고침 |
| 언어 목록 팝업 폭·틀·선택 표시·체크 위치 | 6절 | cap-5 범위 밖 |
| 사용자 테마 행 모서리·간격 | 6절 | cap-5 범위 밖 |
| slot 헤더 닫기 글리프 크기 | 6절 | cap-1 원인 밖 |
| slot 헤더 닫기 버튼 세로 위치(0.5px) | 6절 | cap-1 원인 밖 |
| 상태바 내용의 세로 가운데 | 원본은 `border-t` 아래 23px의 가운데(위끝 + 12.5), native는 24px 전체의 가운데(+12) | 0.5px, cap-4(선) 밖 |
| rail 미분류 구분선 | 4.1 | 덮이지 않음, 0.5pt |

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 데스크톱 native(격리 데이터)에서 탭 여러 개를 엶 | 닫기 X 뒤에 배경이 없음(원형 배경 사라짐). 탭에 마우스를 올려도 X 뒤 배경 없음. X 위에 올리면 16×16 둥근(4px) 회색 계열 배경(`list.hoverBackground`)과 밝은 X | cap-1, 검사는 도형만 보고 픽셀은 보지 않음 |
| slot을 2개로 나눠 slot 헤더의 X를 봄 | 평소 배경 없음, hover에 `appSidebar.itemHover` 배경 | cap-1 같은 원인 |
| 배율 1 외장 모니터와 Retina에서 제목줄 아래 | 제목줄과 본문 사이 1px 선이 끊김 없이 보이고 색이 탭 경계선과 같음. 본문이 원본처럼 1px 아래에서 시작 | cap-3 |
| Retina에서 상태바 위 | 상태바 위 1px 선이 물리 2px로 온전히 보임 | cap-4 |
| 설정 → Language에서 언어 목록을 엶 | 항목 글자가 행 왼쪽 8px에서 시작 | cap-5 |
| 설정 → Appearance에 사용자 테마가 있을 때 | 이름이 행 테두리 안 왼쪽 8px에서 시작 | cap-5 |
| 테마 편집기 토큰 목록 | 라벨이 카드 제목과 같은 왼쪽에서 시작 | cap-5 |
| 설정 목차에 마우스를 올림 | 글자가 원본처럼 조금 굵음(medium), hover 항목 배경 `appSidebar.itemHover`·글자 밝아짐, 활성 항목도 hover 동안 hover 배경 | cap-6 |
| 원격 브라우저 클라이언트에서 탭·slot 닫기, 설정 목차·언어·사용자 테마 | 위와 같음(같은 UI crate 코드). 원격은 제목줄이 없어(`has_title_bar: false`) cap-3은 해당 없음 | 원격은 브라우저에서만 확인 가능 |

## 9. 테스트 부채

- 실제 App 검사는 구현 뒤에 작성해 통과만 확인했습니다(수정 전 실패는 UI 하네스). 필요해지는 때: 같은 화면의 배치를 다시 바꿀 때 실제 App 검사를 먼저 돌려 실패를 확인.
- 사용자 테마 이름과 테마 편집기 라벨은 UI 하네스(실제 테마·실제 편집기 상태 기계)로만 검사했습니다. 실제 App에서 사용자 테마를 만들려면 `theme_save`로 테마 파일을 써야 해 이번에 넣지 않았습니다. 위험: 낮음(같은 `leading_label` 함수, 실제 App 언어 검사가 같은 설정 view 경로를 지남). 필요해지는 때: 사용자 테마 행 배치를 다시 바꿀 때.
- 선 판정은 egui `Stroke::round_center_to_pixel`·`round_line_segments_to_pixels`(검사가 옵션 켜짐을 단언)에 기대고 실제 래스터 픽셀은 보지 않습니다.
- 목차의 키보드 포커스 상태 모양은 검사하지 않았습니다(원본도 포커스 전용 스타일 없음).
- `실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다`가 부하 아래에서 한 번 클릭을 놓쳤습니다(5.1). 원인을 확인하지 않았습니다. 필요해지는 때: 메인 병합 게이트의 앱 전체 실행에서 다시 실패하면 클릭 직전 버튼 위치 변화를 기록해 원인을 확인.

## 10. 수정 (fix-desktop-2 lane 리뷰 반영, 2026-12-13)

### 10.1 판정

| 리뷰 항목 | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| 차단 cap-1: `icon_button`이 16×16이 아니라 16×18 | 결함 맞음(리뷰가 맞음), fixed | `native/taide-native-ui/src/shell.rs` `icon_button`에 `.small()` 1줄 | UI `--test workbench` `탭_닫기_버튼은_원본_icon_button…`, `슬롯_헤더_닫기_버튼은_원본처럼…`, 실제 App `application::project_rail_tests::실제_app_탭_닫기_버튼은_…`에 크기 16×16 단언 추가 |
| 과대 판정 1: "정확히 16×16"(4절·bug 해결·기능표 shell-54/74) | 맞음. 이제 코드와 검사가 16×16 | 이 문서 4절, bug 문서 해결·검증, 기능표 shell-54·shell-74 | 위 세 검사의 크기 단언 |
| 과대 판정 2: "`add_sized`가 탭 줄 높이 18로 늘린다"(2.1·bug 원인) | 맞음. 원인은 `interact_size.y` 하한 | 이 문서 2.1, bug 문서 원인 | 해당 없음(설명 수정) |
| 과대 판정 3: slot 닫기 "8px X"(6절·기능표 shell-54) | 맞음. 처음 판은 8×10. 지금은 16×16 버튼 − `ICON_INSET` 4×2 = 8×8 | 이 문서 6절, 기능표 shell-54 | 슬롯 닫기 검사의 버튼 크기 단언(글리프는 `rect.shrink(ICON_INSET)`로 버튼 크기에서 나옴) |
| 과대 판정 4: settings-3 "활성 항목도 hover 동안 hover 배경"이 실제 App 근거처럼 읽힘 | 맞음. 실제 App 검사를 보강해 주장을 참으로 만듦 | `native/taide-native-app/src/application-settings-consumers-tests.rs`, 기능표 settings-3 | 실제 App `domains::settings::settings_consumers_tests::실제_목차_항목은_원본_font_medium이고_hover에_테마_item_hover_배경과_foreground_글자를_보인다`(활성 Appearance hover 단계 추가) |

### 10.2 원인 확인(코드)

- 벤더 `native/vendor/egui-input/src/widgets/button.rs` 315-318: `if !small { min_size.y = min_size.y.at_least(ui.spacing().interact_size.y); }`.
- 벤더 `style.rs` 1460: 기본 `interact_size: vec2(40.0, 18.0)`. `presentation.rs`·`application.rs`·`shell.rs`에 `interact_size` 재정의 없음(grep).
- 벤더 `atomics/atom_layout.rs` 409: `outer_size = (inner_size + margin.sum()).at_least(min_size)`.
- `small()`이 바꾸는 것은 이 하한과 위아래 여백 0(같은 파일 360-363)뿐이고, `frame(false)`라 여백은 이미 0입니다. 그래서 `.small()`만 붙이면 16×16이 되고 다른 동작은 바뀌지 않습니다.
- 버튼을 넣는 가로 줄은 둘 다 `Align::Center`(탭 `ui.horizontal`, slot 헤더 `Layout::right_to_left(Align::Center)`)이고 채움(justify)이 없어, 버튼 높이가 18 → 16이 되어도 버튼 가운데(글리프·dirty 점 위치)는 같습니다. 탭 가로 줄 높이는 제목 버튼(18)이 정하므로 그대로입니다.

### 10.3 실패 검사 → 통과

크기 단언(`(rect.size() - 16×16).length() <= GUI_ROUNDING`)을 먼저 넣고 구현을 바꾸기 전에 실행했습니다.

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/fix-desktop-2 --test workbench -- 탭_닫기_버튼은_원본_icon_button 슬롯_헤더_닫기_버튼은
---- 탭_닫기_버튼은_원본_icon_button처럼_… ----
panicked at tests/workbench.rs:9304:5:
size-4 icon buttons: [[[376.6 38.0] - [392.6 56.0]], [[483.8 38.0] - [499.8 56.0]], [[604.6 38.0] - [620.6 56.0]]]
---- 슬롯_헤더_닫기_버튼은_원본처럼_… ----
panicked at tests/workbench.rs:9304:5:
size-4 icon buttons: [[[643.5 32.0] - [659.5 50.0]], [[1256.0 32.0] - [1272.0 50.0]]]
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 79 filtered out

cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-2 --lib -- 실제_app_탭_닫기_버튼은 --test-threads=2
---- application::project_rail_tests::실제_app_탭_닫기_버튼은_… ----
panicked at src/application-project-rail-tests.rs:1473:5:
size-4 icon buttons: [[[391.3 38.0] - [407.3 56.0]], [[510.4 38.0] - [526.4 56.0]]]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1441 filtered out
```

`.small()`을 붙인 뒤 같은 명령: UI 2 passed(79 filtered out). 실제 App은 cap-6 보강 검사와 함께 `--lib -- 실제_app_탭_닫기_버튼은 실제_목차_항목은_원본_font_medium --test-threads=2` → 2 passed, 0 failed, 1440 filtered out.

- cap-6 실제 App 보강은 구현이 이미 있어 처음부터 통과했습니다(수정 전 실패는 3.4의 UI 하네스 검사가 같은 동작으로 보였습니다). 단언이 헛돌지 않도록 테마의 `item_hover`와 `item_active`가 다르다는 전제를 `assert_ne!`로 먼저 확인합니다. 활성 항목 hover에서 배경이 활성색으로 남는 구현이면 이 단언이 실패합니다.

### 10.4 데스크톱 회귀(같은 명령, 고치기 전 수와 비교)

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-2`) | 고치기 전(5절 수정 뒤 수, 그 뒤 입력 변화 없음) | 이번 수정 뒤 |
| --- | --- | --- |
| UI 전체 `cargo test --quiet --no-fail-fast --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1026 passed(lib 491, workbench 81) | 1026 passed, 0 failed(37 바이너리, lib 491, workbench 81). 검사 수는 같고(새 검사 없이 기존 검사에 단언 추가) 실패 없음 |
| 앱 lib 필터 A(5절과 같은 필터, 휴지통 3개 `--skip`, `--test-threads=2`) | 157 passed | 157 passed, 0 failed, 1285 filtered out |
| `cargo check --quiet --all-targets` UI(`--features native-host,inspection`) | 통과 | 통과(벤더 egui 기존 deprecated 경고 1건만) |
| `cargo check --quiet --all-targets` 앱 | 통과 | 통과(벤더 eframe·wry 기존 경고만) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과 | 통과(exit 0, 바꾸지 않은 편집기·원격 파일의 기존 경고만) |
| `cargo fmt -- --check` UI·앱 | 통과 | 앱 새 단언 1곳 줄바꿈 차이 → 손으로 맞춘 뒤 둘 다 통과 |

앱 필터 B(`settings theme_editor`)는 다시 돌리지 않았습니다. 이번 수정의 앱 영향은 탭·slot 닫기 버튼 높이뿐이고 그 검사들은 필터 A(탭 경계·탭 메뉴·탭 끌기·보조 창·rail·설정 소비자 등)에 들어 있습니다. 보강한 목차 검사는 위 2개 실행에서 통과했습니다.

### 10.5 비차단 항목 처리

| 항목 | 처리 |
| --- | --- |
| `terminal_surface.rs` 테스트 Families 리터럴 2곳 | 그대로 둠. fonts 묶음에서 `Families`에 `language`가 생겨 컴파일에 필요합니다(fonts QA 10절). rw-fix-terminal과 병합 충돌 가능성은 메인 확인 항목입니다 |
| font-cjk `os_fallbacks`·`is_system` 분기 자동 검사 없음 | 바꾸지 않음. fonts QA 9절 테스트 부채 그대로입니다 |
| font-memory 48MiB 검사와 공유 저장소 상한 | 바꾸지 않음. 지금 합계 약 180MB / 384MiB. 파일 기반 글꼴 검사가 늘어날 때 다시 볼 부채로 남깁니다 |
| `ui-fonts.rs` CJK 단계 경고 중복 가능성 | 바꾸지 않음. 이미 charged인 face는 `face_data`(`terminal_fonts.rs` 452-503)가 예산 대신 `FONT_BYTES` 상한을 쓰고 공유 버퍼를 빌려 주므로, 실패하려면 그 사이 파일을 열 수 없게 되거나 크기·종류가 바뀌어야 하고, 결과는 같은 경고 문구가 한 번 더 쌓이는 것뿐입니다. 재현 검사를 만들 수단(charged face의 읽기 실패 주입)이 없어 동작을 바꾸지 않았습니다 |
| scroll 실제 App 표본 위치 변이 | scroll QA 8절 공개 그대로 |
| cap-6 목차 hover 판정(`rect_contains_pointer`) | 현재 구조에서 문제 없음(리뷰도 같은 판단). 바꾸지 않음 |
| vsix 가져오기 검사 흔들림 | 이번 실행 범위(필터 A)에 들어 있고 통과했습니다. 9절 부채 그대로 |
| cap-2 deferred | 그대로(`explorer.rs` 금지 파일) |

### 10.6 사용자 실기 항목(갱신)

- 8절 첫 두 줄의 "16×16 둥근(4px) 배경"은 이번 수정으로 코드와 검사가 맞춰졌습니다. 창 캡처에서 hover 배경 높이가 너비와 같은지(16) 확인해 주십시오. slot 닫기 X는 8×8입니다.
