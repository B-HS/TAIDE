# 2026-12-14 native lane fix-desktop-3 3/3: visual (cap-2, vis-slot-close, vis-statusbar, vis-language-popup, vis-theme-rows)

lane `fix-desktop-3`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3`(브랜치 `lane/fix-desktop-3`). 시작 때 앞 묶음(logic·memory)의 미커밋 변경(앱 `system_fonts.rs`·`ui-fonts.rs`·`editor-ai-edit*.rs`·`application-ai-edit-tests.rs`, UI `preview_spreadsheet_html.rs`·`preview-spreadsheet-html-tests.rs`, 문서)이 있었고 그대로 두고 이어서 작업했습니다. 이 묶음은 그 파일들을 건드리지 않았습니다. GUI는 실행하지 않았습니다. 입력: `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-visual.md` 2.2·6·7·10.5절. 버그 문서: `docs/bug/2026-12-14-native-chrome-content-box.md`(vis-slot-close·vis-statusbar), `docs/bug/2026-12-14-native-explorer-header-caption.md`(cap-2), `docs/bug/2026-12-14-native-settings-language-popup-theme-rows.md`(vis-language-popup·vis-theme-rows).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| cap-2 | fixed(머리 행 안쪽: 제목 위치·글꼴·간격, 하단선 위치·색. 머리 행 자체가 원본보다 3px 아래인 것은 다른 원인이라 남음, 7절·10절) | `native/taide-native-ui/src/explorer.rs`(`header`: `leading_label`, medium 글꼴, `tracking-wide`, 하단선 위치·색, `Appearance::header_border`) | UI `--lib` `explorer::tests::탐색기_머리_제목은_원본_px_2_font_medium_tracking_wide처럼_패널_왼쪽_8px에서_시작하고_하단선은_h_8_안_마지막_1px에_tab_border로_그린다`, 실제 App `application::project_rail_tests::실제_app_탐색기_머리_제목은_원본_px_2_font_medium_tracking_wide처럼_탐색기_왼쪽_8px에서_시작하고_하단선은_테마_tab_border로_머리_안_마지막_1px에_남는다` |
| vis-slot-close | fixed(결함 확정, 0.5px) | `native/taide-native-ui/src/shell.rs`(slot 헤더 내용 칸에서 하단선 1px 제외) | UI `--test workbench` `슬롯_헤더_내용은_원본_h_6_border_b_items_center처럼_하단선_위_23px의_가운데에_놓인다` |
| vis-statusbar | fixed(결함 확정, 실제 차이는 0.5px가 아니라 3.5px) | `shell.rs`(상태바 내용 칸에서 상단선 1px 제외, `left_to_right(Align::Center)`로 세로 가운데) | UI `--test workbench` `상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다`, 실제 App `application::project_rail_tests::실제_app_상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다` |
| vis-language-popup | fixed | `native/taide-native-ui/src/settings-view.rs`(`language` 팝업: popover 틀·`gap` 4·`p-0`+`CommandGroup p-1`, cmdk 선택 표시·hover 선택, 체크 위치, 목록 높이) | UI `--lib` `settings_view::sections_view::tests::언어_팝업은_원본_popover_p_0_command_group_p_1처럼_트리거_폭_4px_아래의_popover_틀과_list_active_ring_선택과_px_2_체크를_그린다` |
| vis-theme-rows | fixed(모서리·간격·머리 정렬). 남은 것 2건은 7절 | `settings-view.rs`(`appearance`의 사용자 테마 머리와 목록) | UI `--lib` `settings_view::sections_view::tests::사용자_테마_목록은_원본_rounded_sm_gap_1_gap_2처럼_4px_모서리와_행_4px_버튼_4px_머리_8px_간격이고_머리_글자는_버튼과_가운데를_맞춘다` |

검사 파일: UI `src/explorer-tests.rs`(끝에 1개와 보조 함수), `src/settings-sections-view-tests.rs`(cap-5 검사 뒤 2개와 보조 함수), `tests/workbench.rs`(끝에 2개와 보조 함수), 앱 `src/application-project-rail-tests.rs`(끝에 2개). fix-desktop-flaky lane의 검사 파일은 건드리지 않았습니다. 앱 crate 소스 코드는 바꾸지 않았습니다(검사 파일만).

## 2. 원본 근거와 판정

### 2.1 cap-2 탐색기 머리 제목

- 원본 `src/widgets/explorer/explorer-panel.tsx` 203-206: `border-tab-bar-tab-border flex h-8 shrink-0 items-center justify-between gap-1 border-b px-2`, 제목 `h2`는 `text-app-foreground truncate text-xs font-medium tracking-wide uppercase`. 그래서 글자는 패널 왼쪽 + 8에서 시작하고, 12px·굵기 500·글자 간격 0.025em(= 0.3px), 색 `app.foreground`, 칸을 넘으면 말줄임. 하단선은 border-box라 32px 안 마지막 1px(31~32)이고 색은 `tabBar.tabBorder`.
- native(수정 전) `explorer.rs` `header`: `ui.add_sized(vec2(caption_width, 32), Label…truncate())`로 제목이 칸 가운데에 놓임(fix-desktop-2 2.2절 원인 그대로), 보통 굵기, 글자 간격 0. 하단선은 `line_segment(left_bottom, right_bottom)`으로 선 중심이 머리 아래끝(32)이라 배율 1에서 32~33(머리 밖, 첫 행 안), 배율 2에서 31.5~32.5. 색은 `ui.visuals().widgets.noninteractive.bg_stroke`(앱에서는 `app.border`).
- 판정: 결함(제목 위치·굵기·간격, 하단선 위치·색). 하단선 색은 테마마다 다릅니다(예 `catppuccin-mocha` `app.border` #585b70, `tabBar.tabBorder` #181825).

### 2.2 vis-slot-close slot 헤더 닫기 버튼 세로 위치

- 원본 `src/features/shell-slot/shell-slot-header.tsx` 36: `flex h-6 shrink-0 items-center gap-1 border-b px-2`. border-box라 내용 칸은 위끝 ~ +23이고 `items-center`라 닫기 버튼(`size-4`)·이름(`text-xs`, line-height 16)·경고 아이콘 모두 가운데가 위끝 + 11.5입니다. 닫기 버튼 위끝 = 위끝 + 3.5.
- native(수정 전) `shell.rs` slot 헤더: 내용 칸 = `header.shrink2(vec2(PADDING, 0))`(24px 전체), `left_to_right(Align::Center)`라 가운데가 위끝 + 12. 측정(3.1): 닫기 33~49, 이름 34~48(헤더 위끝 29), 기대 가운데 40.5.
- 픽셀 맞춤: 원본은 macOS WKWebView(WebKit)이고 WebKit은 칠하는 상자를 기기 픽셀로 반올림합니다(`round(x * dpr) / dpr`, .5는 올림). 배율 2에서 3.5px = 기기 7px이라 반올림이 없고 native는 4(기기 8px)라 기기 1px 아래였습니다. 배율 1에서는 원본 3.5 → 4로 맞춰지고, 수정 뒤 native도 egui `round_rects_to_pixels`(`f32::round`, .5 올림)로 3.5 → 4가 되어 두 배율 모두 원본과 같은 쪽입니다.
- 판정: 결함(배율 2에서 1 기기 픽셀). 같은 칸의 이름·경고 아이콘도 같은 원인이라 함께 고쳐집니다.

### 2.3 vis-statusbar 상태바 내용 세로 가운데

- 원본 `src/features/window/status-bar.tsx` 97: `flex h-6 shrink-0 items-center justify-between gap-3 border-t px-2 text-[11px]`. 내용 칸은 위끝 + 1 ~ + 24(23px)이고 가운데가 위끝 + 12.5.
- native(수정 전) `shell.rs` 상태바: 내용 칸 = `status.shrink2(vec2(PADDING, 0))`, `child`가 `top_down(Align::Min)`이고 앱 `application.rs` `status_bar`가 `ui.horizontal`로 그리는데, egui `horizontal`은 높이 `interact_size.y`(18) 줄을 칸 위끝에 잡습니다(벤더 `ui.rs` 2375-2393). 그래서 내용 가운데가 위끝 + 9였습니다. fix-desktop-2 7절의 "24px 전체 가운데(+12), 0.5px"는 측정이 아닌 추정이었고 실제는 3.5px 위였습니다.
- 측정(3.3, 실제 App 수정 전): 창 높이 700, 상태바 위끝 676, Problems 버튼 676.8~693.2(가운데 685), 글자 `0`·`Disconnected`·`13`·`13` 모두 가운데 685, 기대 688.5. UI 하네스도 상태 글자 776~791(가운데 783.5, 기대 788.5).
- 판정: 결함. 고친 곳은 셸 쪽 칸 하나(상단선 아래 23px 칸 + `left_to_right(Align::Center)`)이고 앱 `status_bar`는 바꾸지 않았습니다. 앱의 `ui.horizontal` 줄은 가운데 정렬 부모 안에서 세로 가운데로 놓입니다(벤더 `Layout::next_frame_ignore_wrap`·`justify_and_align`).

### 2.4 vis-language-popup 설정 언어 팝업

- 원본 `src/features/settings/language-picker.tsx` 51-63: `PopoverContent align='start' className='w-(--radix-popover-trigger-width) p-0'` → `Command` → `CommandList max-h-48` → `CommandGroup`(`p-1`) → `CommandItem className='text-xs'`(`px-2 py-1.5 rounded-sm gap-2`), 이름 `flex-1 truncate`, 활성 언어에 `Check size-4 text-app-accent`. `src/shared/ui/popover.tsx` 37-40: `rounded-md border border-popover-border bg-popover shadow-overlay`, `sideOffset = 4`. `src/shared/ui/command.tsx` 99-109: cmdk 선택(`data-[selected=true]`) = `bg-list-active-background text-accent-foreground ring-1 ring-inset ring-app-accent`, 그 밖 글자는 `CommandGroup`의 `text-foreground`. cmdk는 처음 항목을 선택하고 포인터 이동으로 선택을 옮깁니다(`node_modules/cmdk/dist/index.mjs`의 Item `onPointerMove: … select`).
- native(수정 전) `settings-view.rs` `language`: `Popup::from_response(..).width(trigger 폭)`에 기본 틀(`Frame::popup`: 창 배경·창 테두리·menu 여백), 간격 0, 커서 행은 `appSidebar.itemHover` 배경만(ring 없음, 글자색 그대로), 포인터로 커서가 옮겨지지 않음, 체크 가운데가 행 오른쪽 − 12(원본 − 16).
- 판정: 결함(틀·간격·선택 표시·hover 선택·체크 위치). 폭은 이미 트리거 폭(`Popup::width`)이었지만 기본 틀 여백 때문에 행 폭이 원본(트리거 − 2 − 8)과 달랐습니다.
- 수정 중 발견: popover 틀만 바꾸고 나니 목록(내용 122px)이 틀 82px 안에서 스크롤되었습니다(3.4). `ScrollArea`가 popup Area의 첫 측정 단계 가용 높이에 묶여 내용보다 작게 남은 것으로 보이며 egui 안쪽 원인은 끝까지 추적하지 않았습니다. 원본 `max-h-48`의 뜻(높이 = 내용, 최대 192)대로 `min_scrolled_height(min(내용, 192))`를 주어 고쳤고 검사가 모든 항목이 틀 안 28px 간격에 있음을 단언합니다.

### 2.5 vis-theme-rows 설정 사용자 테마 행

- 원본 `src/features/theme/custom-theme-list.tsx` 19-37: 목록 `flex flex-col gap-1`(행 사이 4), 행 `border-app-border flex items-center justify-between gap-2 rounded-sm border px-2 py-1.5`(모서리 4, 이름과 버튼 묶음 사이 ≥ 8), 버튼 묶음 `flex shrink-0 items-center gap-1`(버튼 사이 4), 버튼 `size-6 rounded-sm`(배경 없음, `hover:text-app-foreground`). `src/widgets/settings-view/settings-appearance-section.tsx` 56-58: 묶음 `flex flex-col gap-2 pt-2`(머리 줄과 목록 사이 8), 머리 줄 `flex items-center justify-between gap-3`(글자와 xs 버튼 세로 가운데 맞춤).
- native(수정 전) `settings-view.rs` `appearance`: 행 모서리 `ROW_RADIUS` 6, 버튼 사이 `PICKER_GAP` 8, 행 사이·머리와 목록 사이 카드 간격 12, 머리 글자는 `ui.horizontal`의 18px 줄에 먼저 놓여 24px 버튼보다 3px 위(3.5).
- 판정: 결함(모서리·버튼 간격·행 간격·머리 간격·머리 글자 정렬). 머리 글자 정렬은 후보 문장에 없던 것으로, 같은 묶음(사용자 테마 머리와 목록)의 같은 측정에서 나와 함께 고쳤습니다.

## 3. 실패 검사 → 통과 기록

모든 명령: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`, UI는 `--features native-host,inspection`.

### 3.1 cap-2 (UI 하네스, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml … --lib -- 탐색기_머리_제목은
---- explorer::tests::탐색기_머리_제목은_… ----
panicked at src/explorer-tests.rs:525:5:
    "alpha: caption [[88.7 9.0] - [125.3 23.0]] does not start at px-2",
    "alpha: family Proportional",
    "alpha: letter spacing 0 instead of 0.3",
    "alpha ppp=1: border [(#3C_3C_3C_FF, Rangef { min: 32.0, max: 33.0 })]",
    "alpha ppp=2: border [(#3C_3C_3C_FF, Rangef { min: 31.5, max: 32.5 })]",
    "a synthetic project name …: caption [[9.5 9.0] - [204.5 23.0]] does not start at px-2",
    "… family Proportional", "… letter spacing 0 instead of 0.3", (긴 이름 하단선 2줄 같은 값)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 507 filtered out
```

- 처음 판은 긴 이름 말줄임을 `galley.text()`로 보았는데 egui는 말줄임 뒤에도 원문을 돌려주어 거짓 실패가 났습니다. `galley.elided`로 고쳤습니다(검사 조건 수정, 구현과 무관). 하네스 색 #3C3C3C는 하네스 기본 visuals의 `noninteractive.bg_stroke`이고 기대값은 테마 `tabBar.tabBorder`입니다.
- 수정 뒤 같은 명령: 1 passed. 짧은 이름·긴 이름 모두 글자 왼쪽 8, 세로 가운데 16, medium, 간격 0.3, 긴 이름만 말줄임(도구 막대 왼쪽을 넘지 않음), 하단선 배율 1·2 모두 31~32와 `tabBar.tabBorder`.

### 3.2 vis-slot-close·vis-statusbar (UI 하네스, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml … --test workbench -- 상태바_내용은 슬롯_헤더_내용은
---- 상태바_내용은_… ----
status label [[8.0 776.0] - [96.7 791.0]], expected center y 788.5
---- 슬롯_헤더_내용은_… ----  (헤더 고르기 조건을 상태바 위로 한정한 뒤 다시 실행)
    "close [[643.5 33.0] - [659.5 49.0]] in [[56.0 29.0] - [667.5 53.0]], expected center y 40.5",
    "name [[64.0 34.0] - [305.5 48.0]] in [[56.0 29.0] - [667.5 53.0]], expected center y 40.5",
    "close [[1256.0 33.0] - [1272.0 49.0]] in [[668.5 29.0] - [1280.0 53.0]], expected center y 40.5",
    "name [[676.5 34.0] - [916.2 48.0]] in [[668.5 29.0] - [1280.0 53.0]], expected center y 40.5",
test result: FAILED. 0 passed; 1 failed; …
```

- slot 헤더 검사의 첫 실행은 같은 높이 24·같은 색의 상태바 배경까지 헤더로 세어(3개) 실패했습니다. 헤더를 상태바 위로 한정했습니다(검사 조건 수정).
- 수정 뒤 같은 명령: 2 passed.

### 3.3 vis-statusbar (실제 App, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml … --lib -- 실제_app_상태바_내용은 --test-threads=2
---- application::project_rail_tests::실제_app_상태바_내용은_… ----
    "problems button [[8.0 676.8] - [38.9 693.2]], expected center y 688.5",
    "\"0\" [[28.0 678.5] - [34.9 691.5]], expected center y 688.5",
    "\"Disconnected\" [[66.9 678.5] - [138.4 691.5]], expected center y 688.5",
    "\"13\" [[956.0 678.5] - [968.0 691.5]], expected center y 688.5",
    "\"13\" [[868.0 678.5] - [880.0 691.5]], expected center y 688.5",
```

수정 뒤 같은 실행: 통과(cap-2 실제 App 검사와 함께 실행, 3.6).

### 3.4 vis-language-popup·vis-theme-rows (UI 하네스, 수정 전)

```
cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml … --lib -- 언어_팝업은 사용자_테마_행은
---- …::언어_팝업은_… ----
panicked at src/settings-sections-view-tests.rs:3168:9:
one popover frame: []
---- …::사용자_테마_행은_… ----   (검사 이름은 뒤에 머리 정렬 단언을 더하며 `사용자_테마_목록은_…`으로 바꿈)
    "Short: radius CornerRadius { nw: 6, ne: 6, sw: 6, se: 6 }",
    "Short: copy [[1178.0 302.4] - [1202.0 326.4]], edit [[1210.0 302.4] - [1234.0 326.4]]",
    "A much longer …: radius CornerRadius { nw: 6, … }", "A much longer …: copy … edit …"(간격 8),
    "rows [[[261.0 295.4] - [1243.0 333.4]], [[261.0 345.4] - [1243.0 383.4]]] are 12 apart",
    "header button [[1149.7 259.4] - [1243.0 283.4]] is 12 above the list",
    (진단용 출력) header texts [[[261.0 261.4] - [346.9 275.4]], …] → 머리 글자 가운데 268.4, 버튼 가운데 271.4
test result: FAILED. 0 passed; 2 failed; …
```

- 언어 팝업: 수정 전에는 `popover.background` + `popover.border` 틀이 하나도 없었습니다(egui 기본 popup 틀). 틀을 바꾼 뒤 중간 실행에서 `the 한국어 item among [[[266.0 416.0] - [1238.0 444.0]]] in RectShape { rect: [[261.0 355.0] - [1243.0 437.0]] …}`(틀 82px, 목록 잘림)로 실패했고, 프레임별 측정(임시 진단 출력, 지움)에서 틀이 열린 뒤 계속 82px임을 확인한 뒤 2.4의 목록 높이를 고쳐 통과했습니다. 첫 판은 popup의 fade-in(`animation_time`) 중인 프레임을 보아 틀 색을 못 찾았고, 닫힌 대화상자 검사와 같은 `scene.exited()`(3프레임 뒤)로 바꿨습니다(검사 조건 수정).
- 사용자 테마: 처음 판에는 "스위치 아래 20px(12 + `pt-2`)" 단언도 있었으나 7절 사유로 뺐고, 머리 글자 정렬 단언을 더했습니다.
- 수정 뒤: `--lib -- 언어_ 사용자_테마_` → 언어 2 passed(새 1 + cap-5 1), 사용자 테마 2 passed(새 1 + cap-5 1).

### 3.5 cap-2 실제 App(수정 뒤 작성)

- 첫 판은 머리 위끝을 제목줄 아래(29)로 두어 `caption [[64.0 77.0] - [105.7 91.0]] is not centered in h-8`, 하단선 못 찾음으로 실패했습니다. 원인은 그 위의 보기 전환 줄(`h-9`, 29~65)과 머리 사이에 3px 틈이 있기 때문이었습니다(7절 새 후보). 이 검사는 머리 위끝을 같은 줄의 `explorer.newFile` 도구 버튼 가운데 − 16으로 잡아 제목 세로 가운데·하단선을 머리 기준으로 단언하도록 고쳤습니다.
- 구현 뒤 작성이라 수정 전 실패는 같은 단언의 UI 하네스 검사(3.1)로 확인했습니다. 진입 경로: `NativeApplication::new` → `eframe::App::logic`/`ui` → `NativeShell::show` → 슬롯 → 앱 `domains/explorer_search.rs` `Explorer::show_with_icons`(1994) → `render` → `header`.

### 3.6 실제 App 실행

- 구현 뒤 `--lib -- 실제_app_탐색기_머리_제목은 실제_app_상태바_내용은 --test-threads=2`: 상태바 통과, 탐색기 머리는 3.5의 첫 판 실패.
- 3.5 조정 뒤 `--lib -- 실제_app_탐색기_머리_제목은 --test-threads=2`: 1 passed, 1434 filtered out.
- 두 검사는 5.1의 앱 필터 실행(294 passed)에도 들어 있습니다.

## 4. 구현

- cap-2 `explorer.rs`: `HEADER_TRACKING_EM` 0.025 상수, 제목은 `crate::theme_editor::leading_label(ui, vec2(caption_width, 32), RichText…size(12).family(font_families::medium(ui)).extra_letter_spacing(12 × 0.025))`. 하단선은 `hline(x_range, bottom − 0.5)`, 색은 `Appearance::header_border`(`tabBar.tabBorder`, 새 필드)이고 아이콘이 없는 `Explorer::show`(앱 검사 전용 경로)만 예전처럼 visuals 선 색을 씁니다. `header`에 `border: Option<Color32>` 인자 1개를 더했습니다.
- vis-slot-close `shell.rs`: slot 헤더 내용 칸을 `Rect::from_min_max(pos2(left + 8, top), pos2(right − 8, bottom − 1))`로 바꿨습니다(하단선 제외).
- vis-statusbar `shell.rs`: 상태바 내용 칸을 `top + 1 ~ bottom`, 좌우 8로 잡고 그 안을 `with_layout(left_to_right(Align::Center))`로 감싸 `surfaces.status_bar`를 부릅니다.
- vis-language-popup `settings-view.rs`: `Popup…gap(ui_popover::SIDE_OFFSET).frame(Frame::NONE)` 안에 `ui_popover::frame(tokens).inner_margin(0)`(글꼴 picker와 같은 틀), 최소 폭 = 트리거 − 2, `ScrollArea`(`max_height` 192, `min_scrolled_height` = min(행 수 × 28 + 8, 192)) 안에 `Frame::NONE.inner_margin(LANGUAGE_GROUP_PADDING 4)`. 커서 행은 `ui_command_list::paint_selected`(`list.activeBackground` + 1px 안쪽 `app.accent`, 4px), 글자 = 커서면 `list.foreground`(`Tokens::accent_foreground`), 아니면 `app.foreground`. 포인터가 움직여 행에 올라가면 커서를 옮깁니다(글꼴 picker와 같은 규칙). 체크 가운데 = 행 오른쪽 − 8 − 8.
- vis-theme-rows `settings-view.rs`: 스위치 뒤 머리 줄 앞에서 `item_spacing.y = CUSTOM_HEADER_GAP`(8), 머리 줄 `set_min_height(Size::Xs.height())`(24), 목록 앞에서 `item_spacing.y = CUSTOM_LIST_GAP`(4), 행 모서리 `ui_tokens::RADIUS_SM`, 이름 뒤 간격 8은 그대로 두고 버튼 사이만 `CUSTOM_ACTION_GAP`(4), 이름 칸 폭 = 남은 폭 − 24 × 2 − 8 − 4.

### 4.1 같은 원인으로 함께 본 곳

| 위치 | 원인 | 처리 |
| --- | --- | --- |
| slot 헤더 이름·root 누락 경고 아이콘(`shell.rs`) | vis-slot-close와 같음(내용 칸에 하단선 포함) | 같은 칸 수정으로 함께 고침. 이름과 경고 아이콘 모두 검사가 단언(경고 아이콘 단언은 리뷰 반영으로 더함, 10.1) |
| 상태바 오른쪽 묶음(글꼴 크기·사용량·커서) | vis-statusbar와 같음 | 앱 `status_bar`의 같은 `horizontal` 줄 안이라 함께 고쳐짐. 실제 App 검사가 오른쪽 `13` 두 개를 단언 |
| 제목줄(`title_bar`) | 해당 없음 | cap-3에서 내용 28 + 선 1로 이미 나뉨 |
| 탭바(`tab-bar`) | 확인하지 않음 | 원본 `pane-tab-bar.tsx` 257-272가 `items-stretch`라 같은 가운데 규칙이 아니고 이 묶음 후보가 아님 |
| `explorer.rs`의 다른 `add_sized`·경계 중심 선 | 없음 | `grep` 결과 머리 1곳뿐(이번에 고침) |
| `settings-view.rs`의 다른 `add_sized`(2206행 숫자 입력) | `TextEdit` 크기 지정이라 가운데 정렬 글자 문제가 아님 | 해당 없음 |

## 5. 검증 명령과 결과

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`) | 결과 |
| --- | --- |
| UI 전체 `cargo test --quiet --no-fail-fast --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1045 passed, 0 failed(37 바이너리, lib 507, workbench 83). 새 검사 5개(lib 3, workbench 2)를 빼면 기존 1040 |
| `cargo check --quiet --all-targets` UI(`--features native-host,inspection`) | 통과(벤더 egui 기존 deprecated 경고 1건만) |
| `cargo clippy --quiet --all-targets` UI(`--features native-host,inspection`) `-- -D warnings` | 통과(같은 벤더 경고만) |
| `cargo fmt -- --check` UI·앱 | 처음 새 검사 코드와 `settings-view.rs` 줄바꿈 차이 → `cargo fmt` 적용(바뀐 파일은 이 묶음이 고친 파일뿐, `git diff --stat`로 확인) → 다시 `--check` 둘 다 통과 |
| 앱 clippy·check·관련 필터 | 아래 5.1 |

- 수정 전 수(리뷰 반영으로 고침, 10.2): 이 묶음 시작 때 UI 전체를 다시 재지는 않았지만 기준은 있습니다. logic 묶음 QA 4절의 "고친 뒤 UI 전체"(같은 명령)가 1040 통과·0 실패(lib 504 = 501 + 3)이고, 그 뒤 memory 묶음은 UI crate를 바꾸지 않았으므로(앱 `system_fonts.rs`·`ui-fonts.rs`만) 이 묶음 직전 UI 기준은 1040입니다. 수정 뒤 1045 = 1040 + 새 5(lib 504 → 507, workbench 81 → 83)이고 실패 0입니다. lib 491(fix-desktop-2 끝) → 501(logic 고치기 전)의 차이 10은 그 사이 병합된 lane 검사이며 이 lane과 무관합니다.
- 빠진 것: `snippet_`·`설치된_monaco`(worktree에 `node_modules`가 없어 bun oracle 실패, 이 묶음과 무관, 메인 병합 게이트). `string_audit`: 사용자 문구를 더하지 않아 실행하지 않았습니다. remote-web wasm check는 이 lane 지시대로 적용하지 않았습니다.

### 5.1 앱

| 명령 | 결과 |
| --- | --- |
| `cargo clippy --quiet --all-targets --manifest-path …/taide-native-app/Cargo.toml -- -D warnings` | 통과(exit 0, 벤더 eframe·egui·wry 기존 경고만) |
| `cargo check --quiet --all-targets --manifest-path …/taide-native-app/Cargo.toml` | 통과(exit 0) |
| 앱 lib 관련 필터 `cargo test --quiet … --lib -- project_rail_tests settings_consumers_tests settings_view tab_menu_tests tab_drag_tests auxiliary_window_tests terminal_agent_tests claude_history_tests editor_boundary_tests tab_boundary_tests preview_tests explorer problems status settings theme_editor shell_layout slot --skip <휴지통 3> --test-threads=2` | 294 passed, 0 failed, 1141 filtered out(새 실제 App 검사 2 포함, 기존 292). 흔들림 재실행 없음 |

- 필터 선택: 셸 내용 칸(slot 헤더·상태바)이 바뀌어 상태바 소비자(`problems`·`status`)와 slot·탭·보조 창·rail 배치 검사, 탐색기 머리가 바뀌어 `explorer`(도구 막대 tooltip 포함), 설정 화면이 바뀌어 `settings`·`settings_view`·`theme_editor`를 넣었습니다. fix-desktop-flaky lane의 실제 App 검사 파일 일부(`shell_layout`, `settings_plugins` 등)도 이름 필터에 걸려 함께 실행되었고 모두 통과했습니다.
- 수정 전 앱 필터 수는 재지 않았고 앞 묶음 QA에도 같은 필터 기록이 없어 이 수만은 전후 비교 기준이 없습니다. 이 필터에 든 기존 검사는 292개(294 − 새 2)이고, 이 묶음은 앱 crate 소스를 바꾸지 않았으며(검사 파일만), 수정 뒤 실패 0이 회귀 없음의 근거입니다.
- UI 전체 실행(5절)은 `cargo fmt`와 slot 헤더 칸 식을 인자 자리로 옮긴(같은 값) 직전 판입니다. 그 뒤 최종 코드로 바뀐 검사를 다시 실행했습니다: `--lib --test workbench -- 탐색기_머리_제목은 언어_ 사용자_테마_ 상태바_ 슬롯_헤더_ 목차_ explorer::` → lib 11 passed, workbench 5 passed.

## 6. 원본과 다르게 둔 점

- 언어 팝업의 열림 애니메이션은 egui popup 기본 fade-in 그대로입니다(원본 `fade-in-0 zoom-in-95`, 확대는 없음). 바꾸기 전과 같습니다.
- 언어 팝업 체크 글리프는 같은 파일의 기존 `check`(3점 선, 글꼴 picker와 같음)이고 원본은 lucide `Check`입니다. 위치·크기·색만 맞췄습니다.
- `explorer::Appearance::new`가 `tabBar.tabBorder`를 `presentation::color`로 읽습니다(번들 테마 모두에 있고 runtime이 사용자 테마도 채움). `native/taide-remote-web`도 이 함수를 쓰지만 2026-12-14 결정으로 삭제 중이라 동결 서버 테마의 root 기본값 처리(`shell_colors`의 `color_or_root_default`)는 넣지 않았고 wasm check도 이 lane 지시대로 돌리지 않았습니다(공개 시그니처는 그대로).
- 사용자 테마 머리와 목록의 간격은 `appearance`의 남은 부분 전체에 `item_spacing.y`를 바꿔 맞췄습니다. 이 함수에서 그 뒤에 그리는 것은 대기·빈 문구와 목록뿐이고(원본도 같은 `gap-2`·`gap-1` 묶음 안), 카드 다음 요소 간격은 바깥 `scope`가 정합니다.

## 7. 남은 후보(이번에 고치지 않음)

| 위치 | 차이(측정) | 남긴 이유 |
| --- | --- | --- |
| 탐색기 보기 전환 줄과 머리 사이 | 원본은 전환 줄(`h-9`, 29~65) 바로 아래 머리(65~97). native는 `symbol-sidebar.rs` 237 `allocate_exact_size` 뒤 기본 item spacing 3px가 붙어 머리가 68~100. 전환 줄 하단선도 249-253 `hline(.., rect.bottom(), ..)`로 경계 중심 | 이 묶음 대상(cap-2: 머리 행 안의 배치·글꼴·선)과 다른 원인, 다른 파일(`symbol-sidebar.rs`, 앱 `explorer_search.rs` 배치). 고치면 Search·Git 보기 본문도 3px 올라가 그 검사들을 함께 봐야 함 |
| 설정 스위치 행 아래 간격 | `switch_lines`(`settings-view.rs` 2096-2100)가 `add_enabled_ui(..)` 빈 scope를 부모에 배치해 행마다 `CONTROL_GAP` 12px가 한 번 더 붙음. 측정: 시스템 테마 따르기 스위치 행 217~235.4 뒤 다음 줄이 259.4(원본 gap-3이면 247.4) | 사용자 테마 행이 아니라 모든 스위치 행의 결함. 고치면 설정 화면 세로 배치 전체가 바뀌어 별도 묶음이 맞음 |
| 사용자 테마 머리 위 `pt-2` | 원본 스위치 → 머리 12 + 8 = 20. native 지금 24(위 스위치 결함 12 + 12) | 위 스위치 결함과 같이 고쳐야 원본과 같아짐. `pt-2`만 더하면 32가 되어 더 멀어져 넣지 않음 |
| 사용자 테마 행 버튼 hover 글자색 | 원본 `hover:text-app-foreground`, native는 `theme_editor::icon_button`이 아이콘 색을 고정(`appearance.muted`) | 공용 `theme-editor.rs` 함수(테마 편집기 행도 씀) 변경이 필요해 범위 밖 |
| 언어 팝업 목록 높이 원인 | 2.4: `ScrollArea`가 popup Area 첫 측정의 가용 높이에 묶이는 egui 동작으로 추정 | 같은 구조의 글꼴 picker(`settings-code-view.rs` 773-905)는 행이 많아 드러나지 않았을 수 있음. 확인하지 않음 |

갱신(2026-12-14, fix-desktop-5 visual): 위 다섯 후보를 모두 처리했습니다. 전환 줄 틈·하단선(d5-sidebar-gap), 스위치 행 간격과 `pt-2`(d5-switch-spacing), 버튼 hover 색(d5-theme-hover)은 고쳤고, 언어 팝업은 원인(egui sizing pass가 `cross_justify`를 꺼 `leading_row_button` 행이 18로 재짐)을 확정해 고친 뒤 `min_scrolled_height` 우회를 지웠습니다. 글꼴 picker는 같은 문제가 없음을 검사로 확인했습니다. slot 닫기 글리프(2.2절 남은 차이)도 lucide X로 바꿨습니다. `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-5-visual.md`.

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 데스크톱 native에서 프로젝트를 열고 탐색기 머리를 봄 | 프로젝트 이름(대문자)이 탐색기 왼쪽 8px에서 시작, 원본보다 굵게(medium) 약간 벌어진 글자, 긴 이름은 도구 막대 앞에서 말줄임. 머리 아래 1px 선이 탭 경계선과 같은 색으로 끊김 없이 보임 | cap-2, 검사는 도형만 보고 래스터 픽셀은 보지 않음 |
| slot 2개로 나눠 Retina에서 slot 헤더를 봄 | 닫기 X·이름이 하단선 위 23px의 가운데(원본보다 기기 1px 아래로 내려와 있지 않음) | vis-slot-close |
| 상태바를 봄 | Problems·LSP·IDE·글꼴 크기·커서 글자가 상단선 아래 칸의 세로 가운데(수정 전에는 3.5px 위로 붙어 있었음) | vis-statusbar |
| 설정 → Language에서 언어 목록을 엶 | 트리거 바로 4px 아래, 트리거와 같은 폭의 popover(둥근 6px, popover 테두리·그림자). 첫 항목이 `list.activeBackground`와 accent 1px 테두리로 선택, 마우스를 올리면 선택이 따라옴, 체크는 항목 오른쪽 8px 안쪽. 4개 항목이 스크롤 없이 모두 보임 | vis-language-popup |
| 설정 → Appearance에 사용자 테마 2개 이상 | 행 모서리가 조금 덜 둥글고(4px) 행 사이 4px, 복제·편집 버튼 사이 4px, "Custom themes" 머리와 목록 사이 8px, 머리 글자가 오른쪽 버튼과 같은 높이 가운데 | vis-theme-rows |

## 9. 테스트 부채

- cap-2·vis-statusbar 실제 App 검사는 구현 뒤에 써서(상태바는 구현 전 실패 확인함) cap-2는 수정 전 실패를 UI 하네스로만 확인했습니다. 필요해지는 때: 탐색기 머리를 다시 바꿀 때 실제 App 검사를 먼저 돌려 실패 확인.
- slot 헤더·언어 팝업·사용자 테마는 실제 App 검사를 더하지 않았습니다. slot 헤더는 workbench 하네스가 실제 `NativeShell`을 그리고, 언어·사용자 테마는 `settings_view::Views` 실제 상태 기계를 그립니다. 사용자 테마는 실제 App에서 테마 파일을 써야 해 넣지 않았습니다(fix-desktop-2 9절과 같은 사유). 위험: 낮음.
- root 누락 경고 아이콘의 세로 가운데는 리뷰 반영으로 단언을 더했습니다(10.1). 수정 전 실패는 실행하지 않았습니다(10.1 사유).
- 픽셀 판정은 egui 반올림 규칙(`round_rects_to_pixels`, `round_center_to_pixel`)에 기대고 래스터 결과는 보지 않습니다.

## 10. 수정 (fix-desktop-3 lane 리뷰 반영, 2026-12-14)

리뷰의 차단 항목은 없었고, 이 문서에 해당하는 과대 판정 2건과 비차단 3건을 아래처럼 처리했습니다.

### 10.1 shell-54 경고 아이콘 단언 (과대 판정 1, 비차단 1)

- 지적: 기능표 shell-54 행은 "닫기·이름·경고가 위끝 + 11.5에 가운데"라고 적었지만 검사는 닫기와 이름만 단언했습니다.
- 처리: 근거를 보강했습니다. `tests/workbench.rs`의 `슬롯_헤더_내용은_원본_h_6_border_b_items_center처럼_하단선_위_23px의_가운데에_놓인다`가 이제 `projects[0].root_missing = true`로 그리고, 테스트 `Surfaces`가 기록한 `RailIcon::RootMissing` 사각형(제품 `shell.rs`가 `surfaces.rail_icon`에 넘기는 12×12 칸)을 헤더별로 모아 닫기·이름과 같은 기준(위끝 + (24 − 1) / 2, 허용 오차 `GUI_ROUNDING` 1/32)으로 단언합니다. 경고 아이콘이 정확히 1개이고 헤더 하나 안에 있는 것도 단언합니다.
- 실행: `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection … --test workbench -- 슬롯_헤더_` → 3 passed(이 검사, 기존 `슬롯_헤더는_여러_슬롯에서만_root누락_경고와_…`, `슬롯_헤더_닫기_버튼은_…`). workbench 전체 `--test workbench` → 83 passed, 0 failed.
- 수정 전 실패는 실행하지 않았습니다. `shell.rs`를 임시로 되돌리는 편집은 `04-rules-and-conventions.md` 1.3이 금지합니다. 근거: 수정 전 내용 칸은 24px 전체였고 경고 아이콘은 같은 `left_to_right(Align::Center)` 칸 안의 12×12 `allocate_exact_size`라 가운데가 위끝 + 12였습니다. 같은 칸의 닫기·이름이 수정 전 실행(3.2)에서 정확히 0.5px 아래(가운데 41, 기대 40.5)였으므로 이 단언도 0.5 > 1/32로 실패했을 것입니다. 기존 `슬롯_헤더는_여러_슬롯에서만_…`은 헤더 24px 가운데와 0.5 허용 오차로 비교해 수정 전후 모두 통과하므로 이 차이를 가리지 못했습니다.

### 10.2 수정 전 수 (과대 판정 2, 비차단 4)

- 5절의 "수정 전 수를 재지 못해 비교할 수 없음"을 고쳤습니다. UI crate 기준은 logic 묶음 QA 4절의 1040(같은 명령, memory 묶음은 UI crate를 바꾸지 않음)에서 유도되고, 1037(logic 전) → 1040(logic 뒤) → 1045(visual 뒤, 새 5)입니다. 수정 전 기록이 정말 없는 것은 앱 lib 필터(294 passed)뿐입니다(5.1 고친 문장).

### 10.3 cap-2 판정 범위 (비차단)

- cap-2와 기능표 explorer-search-2의 fixed·complete는 머리 행 안쪽(제목 시작 위치·글꼴·글자 간격·말줄임, 하단선 위치·색) 기준입니다. 머리 행 자체는 보기 전환 줄 아래 기본 item spacing 3px 때문에 원본보다 3px 아래입니다(7절 첫 행, `symbol-sidebar.rs` 237, 다른 파일·다른 원인). 실제 App 검사가 머리 위끝을 도구 막대 버튼에서 잡는 이유도 이것입니다. 판정 표 cap-2 칸과 기능표 explorer-search-2 행에 이 범위를 적었습니다.

### 10.4 언어 팝업 `min_scrolled_height`의 부작용 (비차단)

- 확인: 강제 최소 높이는 `min(행 수 × 28 + 8, 192)`라 지금 4개 언어에서는 내용 높이(120)와 같고, 원본 `max-h-48`(높이 = 내용, 최대 192)과 같은 높이입니다. 내용보다 크게 늘리지 않습니다.
- 창 아래끝 근처: egui `Popup::show`는 지난 프레임 크기로 `RectAlign::find_best_align`을 불러 아래에 자리가 없으면 대칭 정렬(위쪽)로 바꾸고(벤더 `egui-input/src/containers/popup.rs` 482-510), `Area`는 기본 `constrain: true`라 창 안으로 밀어 넣습니다(`area.rs` 140, 479-499). 그래서 화면 밖으로 나가지는 않고, 위아래 모두 자리가 모자라면 트리거를 덮는 쪽으로 밀립니다. 원본 Radix popover도 `avoidCollisions` 기본값으로 뒤집기·밀기를 합니다. 실기 항목에 더했습니다(10.6).
- egui 안쪽 원인(첫 측정 단계 가용 높이)은 여전히 추적하지 않았고, 같은 구조의 글꼴 picker(`settings-code-view.rs` 773-905)가 같은 영향을 받는지도 확인하지 않았습니다(7절 마지막 행 그대로).

### 10.5 rw-removal lane과의 병합 위험 (비차단)

- 이 묶음과 rw-removal lane이 함께 고치는 파일: `settings-view.rs`(이 묶음: `language` 1564행 부근·`appearance` 사용자 테마 부분, rw-removal: 원격 접속 절 1177행 부근), `settings-sections-view-tests.rs`(이 묶음: cap-5 검사 뒤 2개와 보조 함수). 영역이 달라 글자 충돌은 예상하지 않지만 보장하지 못합니다. 병합 뒤 UI `--lib -- 언어_ 사용자_테마_`를 다시 실행해 확인합니다.

### 10.6 사용자 실기 항목 추가

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 설정 창을 Language 트리거가 창 아래끝 근처에 오도록 줄이거나 스크롤한 뒤 언어 목록을 엶 | 목록이 트리거 위쪽으로 뒤집혀 열리거나 창 안으로 밀려 4개 항목이 모두 보이고 창 밖으로 잘리지 않음 | 10.4 |

### 10.7 실행 기록

| 명령(공통 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`) | 결과 |
| --- | --- |
| UI `cargo test --quiet … --features native-host,inspection --test workbench -- 슬롯_헤더_` | 3 passed, 0 failed |
| UI `cargo test --quiet … --features native-host,inspection --test workbench` | 83 passed, 0 failed |
| UI `cargo clippy --quiet … --features native-host,inspection --all-targets --no-deps -- -D warnings` | 종료 0(벤더 `egui-input` deprecated 경고 1건만) |
| UI·앱 `cargo fmt -- --check` | 둘 다 종료 0 |

UI 전체(1045)는 다시 실행하지 않았습니다. 바뀐 것은 workbench 검사 하나의 단언뿐이고 workbench 바이너리 전체(83)를 다시 실행했습니다.
