# fix-desktop-5 lane 2/2 (visual): 사이드바 틈, 설정 스위치 간격, 테마 버튼 hover, 언어 팝업 잘림, slot 닫기 글리프, HTML 병합 색인 상한

lane `fix-desktop-5`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-5`(브랜치 `lane/fix-desktop-5`). 시작 때 앞 묶음(settings)의 미커밋 변경(앱 `settings-ports*.rs`·`ui-fonts.rs`, UI `settings-sections-view*.rs`·`settings-view.rs`·`snippet-catalog.rs`, 문서)이 있었고 그대로 두고 이어서 작업했습니다. GUI는 실행하지 않았습니다. 입력: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-visual.md` 2.2·2.4·7·10.3·10.4절, `…-fix-desktop-3-logic.md` 8·9.3절. 버그 문서: `docs/bug/2026-12-14-native-sidebar-switch-gap.md`(d5-sidebar-gap), `docs/bug/2026-12-14-native-settings-switch-row-spacing.md`(d5-switch-spacing), `docs/bug/2026-12-14-native-settings-popup-sizing-pass.md`(d5-popup-clip), `docs/bug/2026-12-14-native-theme-icon-hover-slot-close-glyph.md`(d5-theme-hover·d5-close-glyph). d5-merge-cap은 결함이 아니라 버그 문서를 쓰지 않았습니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| d5-sidebar-gap | fixed | `native/taide-native-ui/src/symbol-sidebar.rs` 237-239(전환 줄 할당 때만 `item_spacing.y` 0), 251-255(하단선 중심 `bottom − 0.5`) | UI `--lib` `symbol_sidebar::tests::보기_전환_줄은_원본_h_9_border_b처럼_다음_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다`, 앱 `application::explorer_views_tests::실제_app_사이드바_보기_전환_줄은_원본_h_9_border_b처럼_파일_검색_git_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다`(구현 뒤 작성. 수정 전 실패는 같은 단언의 UI 하네스 검사로만 봤고 앱 경로 자체의 수정 전 실패는 보지 않음) |
| d5-switch-spacing | fixed(스위치 행 + 사용자 테마 머리 `pt-2`) | `native/taide-native-ui/src/settings-view.rs` `switch_lines`(2126-2130, 빈 `add_enabled_ui` scope 대신 배치하지 않는 `new_child`로 누름 판정), `appearance`(1419 `add_space(CUSTOM_THEMES_TOP_PADDING)`, 상수 8) | UI `--lib` `settings_view::sections_view::tests::스위치_행은_원본_switch_field처럼_자기_높이만_차지해_다음_줄이_gap_3_아래에서_시작한다`, `…::설정_section마다_스위치_행_다음_줄은_원본_card_content_gap_3_위치이고_마지막_스위치_아래는_카드_py_5와_테두리다`, `…::글꼴_행의_고정폭_필터_스위치는_원본_font_picker_gap_2처럼_자기_높이만_차지해_picker를_8px_아래에_둔다`, 앱 `application::settings_panel_tests::실제_편집기_저장_스위치_행은_원본_card_content_gap_3처럼_서로_12px_간격으로_쌓인다`. 단서: 앱 검사와 `글꼴_행의_고정폭_필터_…`는 구현 뒤 작성. 수정 전 실패는 단위·전체 화면 UI 하네스 검사로만 봤고 앱 경로 자체의 수정 전 실패는 보지 않음 |
| d5-theme-hover | fixed(사용자 테마 행 복제·편집, 테마 picker 복제, 테마 편집기 색·문법 reset 모두) | `native/taide-native-ui/src/theme-editor.rs` `icon_button`(658-, 쉬는 색·hover 색 쌍), 호출처 `settings-view.rs` 3곳·`theme-editor.rs` 2곳 | UI `--lib` `settings_view::sections_view::tests::테마_복제와_편집_아이콘은_원본_icon_button처럼_쉴때_sidebar_icon_default이고_hover한_버튼만_app_foreground다`, `theme_editor::tests::native_theme_editor_reset_아이콘은_원본_icon_button처럼_쉴때_sidebar_icon_default이고_hover에_app_foreground다` |
| d5-popup-clip | fixed(원인 확정 후 우회 제거). 글꼴·선택 picker는 같은 문제 없음(검사로 판정), 창 아래끝에서 밀려나지 않음(검사로 판정) | `settings-view.rs` `leading_row_button`(1995 `set_min_size(size)`), `language`(`min_scrolled_height` 제거) | UI `--lib` `…::행_버튼은_egui_sizing_pass에서도_요청한_28px_높이를_재어_popup_첫_측정이_목록을_줄이지_않는다`, `…::글꼴과_선택_picker는_원본_command_list처럼_목록_전체를_popover_틀_안에_잘림_없이_그린다`, `…::언어_팝업은_창_아래끝_근처에서_원본_radix_flip처럼_트리거_위로_열려_목록이_창_안에_다_보인다`, 기존 `…::언어_팝업은_원본_popover_p_0_command_group_p_1처럼_트리거_폭_4px_아래의_popover_틀과_list_active_ring_선택과_px_2_체크를_그린다`(우회 없이 통과) |
| d5-close-glyph | fixed(slot 헤더). 탭 닫기는 이미 lucide X 12px라 해당 없음 | `native/taide-native-ui/src/shell.rs` `close_button`(3372-, 직접 그린 8×8 선 2개 → `lucide_icons::paint(.., Lucide::X, ..)` 12px), 상수 `ICON_INSET` → `SLOT_CLOSE_ICON_SIZE` | UI `--test workbench` `슬롯_헤더_닫기_글리프는_원본_lucide_x_size_3처럼_16px_버튼_가운데의_12px_lucide_x이고_직접_그린_선이_없다` |
| d5-merge-cap | refuted(색인이 상한 근처에 갈 수 없음. 가능한 최대 입력에서 색인 용량 950,272바이트 ≤ 예산 33,554,432) | 없음(검사만 추가) | UI `--lib` `preview_spreadsheet_html::tests::html_병합_색인은_시작_열마다_진행중_병합을_하나만_두어_가장_많이_쌓인_표에서도_의도한_예산을_넘지_않는다` |

검사 파일: UI `src/symbol-sidebar-tests.rs`(1개), `src/settings-sections-view-tests.rs`(끝에 7개와 보조 함수. 리뷰 반영 때 "8개"를 고침: UI 증가분 11 = 7 + 사이드바 1 + 테마 편집기 1 + 병합 색인 1 + workbench 1), `src/theme-editor-tests.rs`(끝에 1개와 보조 함수), `src/preview-spreadsheet-html-tests.rs`(1개와 보조 함수), `tests/workbench.rs`(slot 헤더 검사 뒤 1개), `src/icon-tooltip-tests.rs`(`icon_button` 인자 모양만), 앱 `src/application-explorer-views-tests.rs`(끝에 1개와 보조 함수), `src/application-settings-panel-tests.rs`(저장 스위치 검사 뒤 1개).

## 2. 원본 근거와 판정

### 2.1 d5-sidebar-gap

- 원본 `src/widgets/explorer/explorer-panel.tsx` 176-261: 패널 `flex h-full flex-col`(gap 없음). 전환 줄 `role='tablist' … flex h-9 shrink-0 items-center gap-1 border-b px-2`, 색 `border-tab-bar-tab-border`. 그 바로 아래 Files면 머리 `h-8`(203), 그 뒤 `min-h-0 flex-1` 본문 안에 Search(`SearchPanelContainer`, 246-258)·Git(`GitPanelContainer`, 259)·Outline(260). 세 보기 모두 전환 줄 아래끝에서 시작합니다. Search 패널 루트는 `bg-panel-background`(`src/features/search/search-panel.tsx` 141), Git 비저장소 화면은 `bg-panel-background … h-full w-full`(`src/widgets/git-panel/git-panel-container.tsx` 249).
- native(수정 전): `Sidebar::switch`가 `allocate_exact_size(vec2(w, 36))` 뒤 egui 기본 `item_spacing.y` 3을 더해(벤더 `egui-input/src/ui.rs` 1243-1250) 본문이 39에서 시작, 하단선은 `hline(.., rect.bottom())`으로 경계 중심(배율 1 36~37, 배율 2 35.5~36.5).
- 판정: 결함. Files 머리, Search·Git·Outline 본문이 모두 같은 원인으로 3px 아래였습니다.

### 2.2 d5-switch-spacing

- 원본: `src/features/settings/settings-section.tsx` `CardContent className='flex flex-col gap-3'`, `src/features/settings/switch-field.tsx` `label flex items-center justify-between gap-3 text-xs`(행 높이 = 글자 묶음과 `Switch` 중 큰 것), `src/shared/ui/card.tsx` 9 `py-5`·`border`, `src/widgets/settings-view/settings-appearance-section.tsx` 50-58(스위치 뒤 `flex flex-col gap-2 pt-2` 묶음의 머리 줄), `src/features/settings/font-picker.tsx` 38-43(`flex flex-col gap-2`, 머리 줄 `items-center`에 고정폭 필터 `Switch`).
- native(수정 전): `switch_lines`(`push_id` 안)가 누름 판정을 `add_enabled_ui(enabled, |ui| ui.interact(..))`로 했고, 이 scope는 아무것도 할당하지 않아도 빈 child를 부모에 배치합니다(벤더 `ui.rs` 1624-1635, 2207-2219 `scope_dyn` → `advance_cursor_after_rect(child_ui.min_rect())`, 빈 child의 `min_rect`는 `layout.rs` 401-411의 다음 위젯 자리 크기 0 사각형). `push_id`의 `min_rect`가 행 아래 + 간격까지 늘어 부모 간격이 한 번 더 붙었습니다.
- 측정(수정 전, UI 하네스 전체 설정 화면, 실패 41건): 카드 안 스위치 → 다음 줄 24(원본 12) 37쌍, 카드 마지막 스위치 → 카드 아래끝 33(원본 21) 2곳(Editor `Show Moved Code Blocks`, Terminal `Cursor Blink`), 시스템 테마 따르기 → 사용자 테마 머리 24(원본 20), hooks 묶음(간격 8) → IDE integration 20(원본 12).
- 판정: 결함(모든 스위치 행 공통).

### 2.3 d5-theme-hover

- 원본: `src/features/theme/custom-theme-list.tsx` 24-37(복제·편집), `src/features/settings/theme-picker.tsx` 57-63(복제), `src/features/theme/color-token-row.tsx` 24-30·`src/features/theme/syntax-token-row.tsx` 50-57(reset) 모두 `text-app-sidebar-icon-default hover:text-app-foreground flex size-6 …`. 호출처마다 같은 색 규칙이라 공용 함수 하나를 바꾸면 됩니다.
- native(수정 전): `theme_editor::icon_button`이 `Button::opt_image_and_text(icons.image(icon, color), None)`로 색을 고정(호출처 모두 `appearance.muted`).
- 판정: 결함(호출처 5곳 모두).

### 2.4 d5-popup-clip

- 원본 `src/features/settings/language-picker.tsx` 51-63: `CommandList max-h-48`(높이 = 내용, 최대 192). popover 위치: Radix popper 기본 `avoidCollisions = true`, `collisionPadding 0`, `sticky "partial"`이고 `shift`·`flip` 미들웨어를 씁니다(`node_modules/@radix-ui/react-popper/dist/index.mjs` 100-104, 141-147). `size` 미들웨어는 CSS 변수만 두고 언어 popover는 그 변수를 쓰지 않습니다(`src/shared/ui/popover.tsx`).
- egui 원인(벤더 소스, 프로브로 확인): 4절 표와 `docs/bug/2026-12-14-native-settings-popup-sizing-pass.md`. 요지는 popup 첫 프레임의 sizing pass가 `cross_justify`를 꺼(`ui.rs` 240-247) `leading_row_button` 행이 18로 재지고, Area가 그 크기를 다음 프레임의 `max_rect`로 써(`area.rs` 611-617, 668) `ScrollArea`가 80에 묶인 것(`scroll_area.rs` 765-767, 1188-1189)입니다.
- 글꼴·선택 picker(`settings-code-view.rs` `Picker::show` 773-1060): 같은 Popup + popover 틀 + `ScrollArea`지만 항목(`allocate_exact_size(vec2(폭, 28))`, 936-942)과 검색 칸(817-823)을 정확한 크기로 할당해 sizing pass에서도 같은 높이입니다. 검사가 처음 실행부터 통과해 같은 문제가 없다고 판정했습니다.
- 창 아래끝: 우회(`min_scrolled_height = min(내용, 192)`)는 내용 높이와 같아 팝업을 내용보다 크게 만들지 않았고, egui `Popup`이 직전 크기로 위로 뒤집고(`popup.rs` 482-510) Area가 창 안으로 밀어 넣어(`area.rs` 140, 560-567) 화면 밖으로 밀리지 않습니다. 우회를 지운 지금 검사로 확인했습니다(트리거 아래 40px만 남긴 창에서 popover가 트리거 위 4px에 뒤집혀 창 안, 모든 항목이 틀 안).

### 2.5 d5-close-glyph

- 원본 `src/features/shell-slot/shell-slot-header.tsx` 47-56: `IconButton … icon={<X className='size-3' />} className='… flex size-4 …'`. lucide 기본값 `strokeWidth 2`·`strokeLinecap round`·`strokeLinejoin round`(`node_modules/lucide-react/dist/esm/defaultAttributes.mjs`), X 경로 `M18 6 6 18`·`m6 6 12 12`(`icons/x.mjs`, lucide-react 1.28.0). 12px에서 선 1px, 아이콘 안 3~9(6×6) 대각선, 끝이 둥급니다.
- native(수정 전): 16px 버튼에서 `ICON_INSET` 4를 뺀 8×8 대각선 2개(`line_segment`, 1px, 각진 끝). 탭 닫기는 이미 `lucide_icons::paint(.., Lucide::X, ..)` 12px(원본 `src/features/tab/tab-item.tsx` 75 `size-3`)였습니다.
- native가 이미 쓰는 방식: `native/taide-native-ui/src/lucide-icons.rs`(`taide-native-app/resources/keybindings/x.svg`를 resvg로 래스터, 원본과 같은 path·stroke 속성). 새 자산·의존 없음.
- 판정: slot 헤더 결함(크기·끝 모양). 탭은 해당 없음.

### 2.6 d5-merge-cap

- 코드: `native/taide-native-ui/src/preview_spreadsheet_html.rs` 185-243(`Merges`), 294-310(`scan`: `column = merges.land(column, row)` 뒤 그 열에만 `insert`).
- `Merges::starts`의 키는 시작 열이고 `land`는 진행 중 병합의 시작 열이 아닌 열을 돌려줍니다(시작 열이면 계속 건너뜀). 그래서 진행 중 병합은 열마다 하나, 동시에 최대 `MAX_EXCEL_COLUMNS`(16,384)입니다. `expiries`는 `insert`마다 1개, `expire`에서 1개씩 빠져 `starts`와 1:1이고, `path`는 한 번의 착지에서 지난 시작 열 수 이하입니다. `MAX_MERGES`(2,097,152) 검사에는 닿지 않습니다.
- 가능한 최대 입력(한 행에 `rowspan=2` 칸 16,384개)에서 실측한 용량: `starts.capacity()` 28,672(버킷 32,768), `expiries.capacity()` 16,384, `path.capacity()` 16,384 → 상한 계산 32,768 × (20 + 1) + 16,384 × 8 + 16,384 × 8 = 950,272바이트. 의도한 예산 `MAX_MERGES × size_of::<Merge>()` = 33,554,432 안입니다(약 2.8%).
- 판정: refuted. logic QA 8절의 "상한 근처 약 105MB"는 만들 수 없는 입력을 가정한 과대 추정이었습니다. 메인 채택 결정(상한 유지, 자료구조 축소)은 필요 없어 코드를 바꾸지 않았고, 검사와 정정 문장만 남겼습니다(logic QA 9.3 정정, 기능표 preview-26).

## 3. 실패 검사 → 통과 기록

모든 명령 공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-5`, UI는 `--features native-host,inspection`.

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| 사이드바(수정 전) | UI `--lib -- 보기_전환_줄은_원본_h_9` | 실패: `"body [[0.0 39.0] - [300.0 71.0]] does not start right below the switch [[0.0 0.0] - [300.0 36.0]]"`, `"ppp=1: line rows Rangef { min: 36.0, max: 37.0 }"`, `"ppp=2: line rows Rangef { min: 35.5, max: 36.5 }"` |
| 사이드바(수정 뒤) | 같은 명령 | 통과 |
| 스위치(수정 전) | UI `--lib -- 스위치_행은_원본_switch_field 설정_section마다_스위치_행` | 2 실패. 단위: 다음 줄이 행 아래 24(`next line [[0.0 42.4] …]`, 설명 있음 `54.0`, 비활성도 같음). 전체 화면: 41건(예 `"Failures: row … 1883.5, next line at 1907.4688 instead of 1895.4688"`, `"Show Moved Code Blocks: last row … card bottom 3630.3125 instead of 3618.3125"`, `"Follow system theme: … next line at 175.40625 instead of 171.40625"`, `"Claude Code hooks: … 883.625 instead of 875.625"`) |
| 스위치(수정 뒤) | 같은 명령 + `사용자_테마_` | 4 통과(새 2, 기존 사용자 테마 2) |
| 테마 hover(수정 전) | UI `--lib -- 테마_복제와_편집_아이콘은 native_theme_editor_reset_아이콘은` | 2 실패: 설정 `hovering [[1187.0 299.0] - [1201.0 313.0]]: … is #A6_AD_C8_FF, not #CD_D6_F4_FF`(3개 모두), 편집기 `reset-Colors-app.accent hovered [#A6_AD_C8_FF], expected #CD_D6_F4_FF`, `reset-Syntax-keyword` 같음 |
| 테마 hover(수정 뒤) | `--lib -- 테마_복제와_편집_아이콘은 native_theme_editor icon_tooltip 사용자_테마_` | 12 통과 |
| 팝업 원인(수정 전) | UI `--lib -- 행_버튼은_egui_sizing_pass에서도` | 실패: `(sizing pass, row height, allocated height): [(false, 28.0, 28.0), (true, 18.0, 18.0)]` |
| 팝업(수정 + 우회 제거 뒤) | `--lib -- 행_버튼은_egui_sizing_pass에서도 글꼴과_선택_picker는 언어_` | 3 통과(행, 기존 언어 팝업 2), 2 실패는 검사 조건(글꼴 picker 기대 행 수가 기본 고정폭 필터를 빠뜨림, 뒤집힘 위치 비교가 Area의 화소 반올림 0.4px를 허용하지 않음). 조건을 고친 뒤 `--lib -- 글꼴과_선택_picker는 언어_팝업은_창_아래끝` 2 통과 |
| slot 닫기(수정 전) | UI `--test workbench -- 슬롯_헤더_닫기_글리프는` | 실패: `"close [[643.5 32.5] - [659.5 48.5]]: lucide X glyphs [], expected …"`, `"… 2 hand-drawn line segments"`(헤더 2개 모두) |
| slot 닫기(수정 뒤) | `--test workbench -- 슬롯_헤더_` | 4 통과 |
| 병합 색인 | UI `--lib -- preview_spreadsheet_html` | 4 통과(새 1 포함, refuted 항목이라 처음부터 통과). 용량 값은 임시 `eprintln!`(1회 `--nocapture` 실행 뒤 지움)으로 읽음: `bytes 950272 starts 28672 heap 16384 path 16384 budget 33554432` |
| 앱 사이드바(구현 뒤 작성) | 앱 `--lib -- 실제_app_사이드바_보기_전환_줄은 --test-threads=2` | 첫 판은 검사 조건 오류(`panel.background` 사각형을 전환 줄 위끝 이상으로 골라 slot 전체 배경 29를 집음)로 실패 → 전환 줄 위끝보다 아래로 고친 뒤 1 통과 |
| 앱 설정 스위치(구현 뒤 작성) | 앱 `--lib -- 실제_편집기_저장_스위치_행은 --test-threads=2` | 1 통과 |

- 실패 출력 안의 검사 조건 수정(구현과 무관): 설정 hover 검사 첫 판은 AI 프롬프트 연필(같은 Pencil 텍스처, `foreground`)까지 세어 6개로 실패해 Appearance 카드 안으로 한정했습니다.
- 앱 두 검사와 `글꼴_행의_고정폭_필터_…`는 구현 뒤에 써서 수정 전 실패를 보지 못했습니다. 같은 단언의 UI 하네스 검사(사이드바, 설정 단위·전체 화면)가 수정 전 실패를 보였습니다. 제품 코드를 되돌려 다시 보지는 않았습니다(04 문서 1.3).

## 4. 구현

- d5-sidebar-gap: `std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0)`로 전환 줄을 할당하고 바로 되돌립니다(보기 안쪽 간격은 그대로). 하단선 `hline(x_range, rect.bottom() - BORDER_WIDTH / 2.0, ..)`.
- d5-switch-spacing: `let mut interaction = ui.new_child(UiBuilder::new()); if !enabled { interaction.disable() }; interaction.interact(row.response.rect, id, Sense::click())`. id·사각형·활성 상태가 같아 누름·포커스·접근성 결과는 같고, 부모 배치만 없어집니다. `appearance`는 스위치 뒤 `add_space(CUSTOM_THEMES_TOP_PADDING)`(원본 `pt-2`).
- d5-theme-hover: `icon_button(ui, icons, icon, (color, hover_color), label, disabled, tooltips)`. 틀 없는 빈 `Button`(24px)을 먼저 놓고 이번 프레임 `hovered()`로 색을 골라 아이콘을 버튼 가운데에 `Image::paint_at`. 비활성이면 `UiBuilder::new().disabled()` child로 칠해 예전 흐림을 유지합니다.
- d5-popup-clip: `leading_row_button`의 행 Ui에 `set_min_size(size)`. 언어 팝업 `ScrollArea`에서 `min_scrolled_height(..)`와 그 계산을 지웠습니다.
- d5-close-glyph: `close_button`이 `lucide_icons::paint(ui.painter(), Rect::from_center_size(버튼 가운데, 12), Lucide::X, color)`. 색은 예전과 같은 `app.foreground`, 버튼·hover 배경은 그대로.

### 4.1 같은 원인으로 함께 본 곳

| 위치 | 원인 | 처리 |
| --- | --- | --- |
| Search·Git·Outline 보기 본문(`symbol-sidebar.rs` 뒤 앱 `domains/explorer_search.rs` 1728-) | d5-sidebar-gap과 같음 | 같은 수정으로 함께 3px 올라감. 앱 검사가 Files·Search·Git을 단언(Outline은 UI 하네스의 "다음 할당" 단언으로 덮음) |
| 모든 설정 스위치 행(Appearance·Interface·Notifications·Editor·Terminal·AI, `switch_control`·`switch_lines` 호출처) | d5-switch-spacing과 같음 | 함수 하나 수정으로 함께 고쳐짐. 전체 화면 검사는 Switch 노드를 모두 순회하지만 `ZenHideStatusBar`·`aiAutoTabToggle` 둘은 측정에서 빼고(7절), 다음 줄이 Switch·Button이 아닌 행(숫자 행 등)은 단언 없이 넘어갑니다. 반드시 측정됨을 단언하는 것은 이름을 지정한 6개 키(`FollowSystemTheme`·`ShowSystemUsage`·`settings.agentHooks`·`NotifyError`·`settings.editorDiffShowMoves`·`settings.terminalCursorBlink`)뿐입니다. 스위치 행이 자기 높이만 차지한다는 근본 단언은 단위 검사 `스위치_행은_원본_switch_field처럼_…`가 맡습니다 |
| 카드 마지막 스위치 아래(Editor·Terminal 카드) | 같음(빈 child가 카드 내용 끝을 늘림) | 함께 고쳐짐(33 → 21) |
| 에이전트 hooks 묶음(`settings-sections-view.rs` 498-527, 간격 `HOOKS_TOGGLE_GAP` 8) | 같음 | 함께 고쳐짐(→ IDE integration 20 → 12) |
| 글꼴 행 고정폭 필터 스위치(`settings-code-view.rs` 1258-1282) | 같음(필터 칸 높이가 8 늘어 picker가 8 아래) | 함께 고쳐짐. 검사 `글꼴_행의_고정폭_필터_…`(편집기·터미널) |
| AI 자동 Tab 스위치(`settings-sections-view.rs` 1570의 `add_enabled_ui` 감쌈) | 감싼 scope 안에 행이 있어 빈 child 문제 없음. 안쪽 `switch_lines`만 해당 | 함께 고쳐짐 |
| `ui-checkbox.rs` 55 `add_enabled_ui` | scope 안에서 실제로 할당하므로 해당 없음 | 바꾸지 않음 |
| 설정 목차 행(`leading_row_button` 다른 호출처) | sizing pass 밖이라 영향 없음 | `set_min_size`는 justify와 같은 크기라 바뀌지 않음(목차 검사 통과) |
| 테마 picker 복제, 테마 편집기 reset | d5-theme-hover와 같은 함수 | 함께 고쳐짐, 검사 둘 |
| `toast.rs` 1253 토스트 닫기 X | 직접 그린 X(다른 파일) | 이번 대상 파일 밖이라 확인·수정하지 않음(7절) |

## 5. 검증 명령과 결과

| 명령(공통 꼬리 3절) | 결과 |
| --- | --- |
| 기준(고치기 전) UI `cargo test --quiet --no-fail-fast … -- --skip snippet_ --skip 설치된_monaco` | lib 502 + 통합 537 = 1039 통과, 0 실패 |
| 기준(고치기 전) 앱 `cargo test --quiet … --lib -- explorer search settings theme git_changes git_header project_rail_tests --skip <휴지통 3> --test-threads=2` | 178 통과, 0 실패, 1185 filtered out |
| 고친 뒤 UI 같은 명령 | lib 512 + 통합 538(workbench 84) = 1050 통과, 0 실패(새 11개만큼 증가) |
| 고친 뒤 앱 같은 필터(1차) | 178 통과, 1 실패(새 사이드바 검사의 조건 오류, 3절) |
| 고친 뒤 앱 같은 필터(최종) | 180 통과, 0 실패, 1185 filtered out(새 2개만큼 증가). 흔들림·시간 초과 없음 |
| `cargo check --quiet … taide-native-ui … --features native-host,inspection --all-targets` | 종료 0(벤더 `egui-input` deprecated 경고 1건만) |
| `cargo clippy --quiet … taide-native-ui … --features native-host,inspection --all-targets --no-deps -- -D warnings` | 종료 0(같은 벤더 경고만) |
| `cargo check --quiet … taide-native-app … --all-targets` | 종료 0(벤더 eframe·egui·wry 경고, 앞 묶음이 남긴 `unused dependency taide-font` 경고) |
| `cargo clippy --quiet … taide-native-app … --all-targets --no-deps -- -D warnings` | 종료 0 |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` | 처음 새 검사 줄바꿈 차이 → `cargo fmt`(바뀐 파일은 이 묶음 검사 파일뿐, `git status`로 확인) → 종료 0 |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 처음 새 검사 2곳 줄바꿈 차이 → `cargo fmt` → 종료 0 |

- 기존 설정 배치 검사 중 이번 수정으로 기대값을 바꿔야 한 것은 없었습니다(UI·앱 모두 기존 검사 실패 0). 지금까지 스위치 다음 줄의 절대 위치를 단언한 검사가 없었습니다.
- 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree에 `node_modules` 없음, 이 묶음과 무관, 메인 병합 게이트), 필터 없는 앱 전체(메인 병합 게이트), `string_audit`(사용자 문구를 더하지 않음), remote-web wasm check(crate 삭제 결정), 앱 `tests/explorer-delete.rs`(지시대로 실행 안 함). 휴지통 검사 3개는 `--skip`.

## 6. 원본과 다르게 둔 점

- 테마 아이콘 버튼 hover 색은 이번 프레임 포인터 위치로 정합니다(CSS `:hover`와 같은 시점). 누르는 동안(`:active`)의 별도 색은 원본에도 없어 두지 않았습니다.
- 언어 팝업은 창 높이가 목록 틀(122px)보다 작으면 egui가 sizing pass의 Area 높이(창 높이 이하) 안에서 목록을 스크롤합니다. 원본 Radix popover는 높이를 줄이지 않아 창 밖으로 넘칩니다. 비정상적으로 작은 창에서만 생기고 내용이 잘리지 않는 쪽이라 두었습니다(검사 없음, 9절).
- slot 닫기 글리프는 원본 SVG를 resvg 래스터로 그립니다(탭 닫기와 같은 방식). 안티에일리어싱 세부는 WebKit 벡터 렌더와 다를 수 있습니다(8절 실기).

## 7. 남은 후보(이번에 고치지 않음)

| 위치 | 차이 | 남긴 이유 |
| --- | --- | --- |
| 설정 Interface의 검색 묶음(`settings-view.rs` 1891 `ui.separator()`) | 원본 `border-app-border … border-t pt-3`(선이 묶음 위끝 1px, 제목은 +13, `font-medium`) 대신 egui separator(6px 칸 가운데 선, 제목 +18, 보통 굵기) | 스위치 간격과 다른 원인. 전체 화면 스위치 검사는 이 경계(`zenHideStatusBar` 다음)를 측정에서 빼고 이유를 이 표에 둠 |
| 설정 AI 프롬프트 목록 경계(`settings-sections-view.rs` 1590-1628) | 원본 `border-t pt-3`(선 1px + 12)인데 native는 위 여백 12에 선을 경계 중심(`hline(.., top)`)에 그려 첫 행이 원본보다 1px 위, 선이 0.5px 위 | 다른 원인. 전체 화면 검사는 `aiAutoTabToggle` 다음을 측정에서 뺌 |
| 토스트 닫기 X(`toast.rs` 1253) | 직접 그린 X | 이번 대상 파일(`shell.rs`) 밖, 원본 크기·모양 확인 안 함 |
| 설정 숫자 행(`numeric`) | 행 안 입력칸·글자가 행 위끝보다 1px 아래에 그려짐(측정 중 관찰) | 원본 `NumericField`와 대조하지 않음. 스위치 검사는 다음 줄이 숫자 행이면 측정에서 뺌(대신 단위 검사가 스위치가 차지하는 높이를 단언) |

갱신(2026-12-15 fix-desktop-10 visual): 위 넷을 모두 고쳤고(검색 묶음·프롬프트 경계, 숫자·글자 입력 행 26px 칸, 토스트 닫기 위치·글리프), 전체 화면 스위치 검사가 `ZenHideStatusBar`·`aiAutoTabToggle`와 다음 줄이 Switch·Button이 아닌 행까지 잽니다. QA `2026-12-15-native-lane-fix-desktop-10-visual.md`.

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트를 열고 탐색기의 Files·Search·Git·Outline 보기를 차례로 엶 | 보기 전환 줄 바로 아래(틈 없음)에 머리·패널이 붙고, 전환 줄 아래 1px 선이 탭 경계색으로 줄 안에 보임 | d5-sidebar-gap |
| 설정을 열고 Interface·Notifications·Editor·Terminal의 스위치 목록을 봄 | 스위치 행 사이가 원본처럼 12px, 카드 마지막 스위치 아래 여백이 다른 카드 아래 여백과 같음 | d5-switch-spacing |
| 설정 Appearance에서 시스템 테마 따르기 아래 "Custom themes" 머리 | 스위치와 머리 사이 20px | d5-switch-spacing |
| 사용자 테마 행의 복제·편집, 테마 카드의 복제, 테마 편집기에서 바꾼 토큰의 reset에 마우스를 올림 | 아이콘이 흐린 색에서 앞 글자색으로 바뀌고 다른 버튼은 그대로 | d5-theme-hover |
| 설정 → Language 목록을 엶(창 가운데, 그리고 창을 줄여 트리거가 아래끝 근처일 때) | 4개 항목이 스크롤 없이 모두 보임. 아래 자리가 모자라면 트리거 위로 열리고 창 밖으로 나가지 않음 | d5-popup-clip |
| 설정 Editor·Terminal 글꼴 picker를 엶 | 목록 전체가 틀 안에 보이고 잘리지 않음, 필터 스위치 줄과 picker 사이 8px | d5-popup-clip, d5-switch-spacing |
| slot 2개로 나눠 slot 헤더 닫기 버튼을 봄(Retina) | 탭 닫기 X와 같은 크기·굵기의 둥근 끝 X(원본보다 크거나 각지지 않음) | d5-close-glyph |

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 앱 사이드바·설정 스위치 검사의 수정 전 실패 | 수정 전 코드에서 새 실제 App 검사 실행 | 구현 뒤 작성, 제품 코드 되돌림 금지 | 낮음(같은 단언의 UI 하네스가 수정 전 실패를 보임) | 같은 배치를 다시 바꿀 때 실제 App 검사를 먼저 실행 |
| Outline 보기 본문 위치의 실제 App 단언 | Outline 보기에서 본문 위끝 | Outline 본문은 활성 탭이 있어야 그려져 준비가 큼. UI 하네스가 전환 줄 다음 할당 위치를 단언 | 낮음 | Outline 배치를 바꿀 때 |
| 매우 작은 창의 언어 팝업 | 창 높이 < 122px(목록 틀) | 비정상 크기, 원본도 넘침 | 목록이 스크롤로 보임(원본과 다른 쪽, 6절) | 창 최소 크기 정책을 정할 때 |
| 픽셀 판정 | 하단선·글리프 래스터 | egui 반올림 규칙(`round_center_to_pixel`, `round_to_pixels`)에 기대고 래스터는 보지 않음 | 낮음 | 배치 31 창 캡처 실기 |

## 10. 담당 파일 밖 변경

- `native/taide-native-ui/src/icon-tooltip-tests.rs`: `icon_button` 인자 모양(색 쌍)만. 시그니처 변경을 따라감.
- `native/taide-native-app/src/application-settings-panel-tests.rs`: 실제 App 설정 스위치 간격 검사 1개(설정 쪽 검사 파일, 지시의 "배치가 바뀌어 함께 봐야 하는 앱의 설정 실제 App 검사").
- 문서: 기능표 shell-54·explorer-search-2·settings-9·settings-10·preview-26(행 끝 갱신·정정 문장만, 상단 합계 표 그대로), `docs/handoff/native-completion/10-remaining-shell.md`·`12-remaining-explorer-search.md`·`15-remaining-settings.md` 갱신 줄, `2026-12-14-native-lane-fix-desktop-3-visual.md` 7절 갱신 줄, `2026-12-14-native-lane-fix-desktop-3-logic.md` 9.3 정정 줄, 버그 문서 4개.
- fix-desktop-4 경계 파일(`task_supervisor.rs`, `domains/shell.rs`, 열고 이동 판정, 흔들리는 앱 검사 파일)은 건드리지 않았습니다. Cargo.toml·Cargo.lock·벤더 fork 변경 없음.

## 11. 수정(fix-desktop-5 lane 리뷰 반영, 2026-12-14)

차단 항목은 없었습니다. 이 문서 몫의 과대 판정 2건과 비차단 1건을 문서로 고쳤고, 이 묶음의 코드·검사는 바꾸지 않았습니다(설정 묶음 쪽 검사 변경은 `2026-12-14-native-lane-fix-desktop-5-settings.md` 10절).

| 리뷰 항목 | 판정 | 처리 |
| --- | --- | --- |
| 과대: 4.1절 "전체 화면 검사가 모든 Switch 노드를 돎" | 맞음 | 문장을 실제 단언 범위로 좁힘: 모든 Switch 노드를 순회하되 `ZenHideStatusBar`·`aiAutoTabToggle`는 빼고, 다음 줄이 Switch·Button이 아니면 단언 없이 넘어가며, 반드시 측정됨을 단언하는 것은 이름을 지정한 6개 키뿐(`settings-sections-view-tests.rs`의 해당 검사 `separated`·`is_row`·마지막 `for key in` 구간). 근본 단언은 단위 검사 `스위치_행은_원본_switch_field처럼_…`가 맡는다고 적음. 수정 전 41건 실패 기록(3절)은 그대로 |
| 과대: d5-sidebar-gap·d5-switch-spacing의 앱 검사 2개는 구현 뒤 작성이라 앱 경로 자체의 수정 전 실패가 없음 | 맞음 | 1절 판정 표 두 행의 검사 칸에 단서를 붙이고, 기능표 explorer-search-2·settings-9 갱신 줄의 "(구현 뒤 작성, 통과)"에 같은 단서를 더함. 판정은 fixed 유지: 두 항목 모두 같은 단언의 UI 하네스 검사가 수정 전 실패를 보였고(3절), 앱 검사는 실제 App 경로 도달 확인용입니다. 3절 마지막 문단과 9절 부채는 그대로 |
| 비차단: 1절 아래 "끝에 8개"는 7개 | 맞음 | 7개로 고침(`git grep -c "^#\[test\]" HEAD -- …settings-sections-view-tests.rs` 41, 지금 파일 51 = 설정 묶음 3 + 이 묶음 7) |

검증: 이 절의 변경은 문서뿐입니다. 함께 바꾼 검사 파일의 실행 결과(UI lib 512 통과, 앱 설정 필터 115 통과, fmt·clippy 종료 0)는 설정 QA 10.3절에 있습니다.
