# 설정 언어 팝업: 첫 측정(sizing pass)에서 행 높이가 줄어 목록이 틀 안에서 잘림

2026-12-14, fix-desktop-5 lane visual 묶음 d5-popup-clip. fix-desktop-3 lane이 `min_scrolled_height`로 우회해 둔 것의 원인 확정과 근본 수정입니다.

## 대상 파일

- `native/taide-native-ui/src/settings-view.rs` `leading_row_button`, `View::language`
- 검사: `native/taide-native-ui/src/settings-sections-view-tests.rs`

## 증상

- 우회 전: 언어 popover 틀이 82px(내용 4행 × 28 + 8 = 120 + 테두리 2 = 122여야 함)로 고정되고 목록이 그 안에서 스크롤됐습니다(fix-desktop-3 visual QA 2.4·3.4절).

## 원인 (벤더 egui 소스로 확인)

1. `egui::Popup::show`는 직전 프레임에 열려 있지 않았으면 Area를 sizing pass로 그립니다(`native/vendor/egui-input/src/containers/popup.rs` 597 `.sizing_pass(!was_open_last_frame)`).
2. sizing pass의 Ui는 자식 레이아웃의 `cross_justify`를 끕니다(`native/vendor/egui-input/src/ui.rs` 240-247: "During the sizing pass we want widgets to use up as little space as possible").
3. 언어 항목 `leading_row_button`은 `allocate_ui_with_layout(vec2(폭, 28), left_to_right.with_main_justify(true).with_cross_justify(true))` 안에 `Button`을 넣고, 28px 높이를 `cross_justify`에만 기대고 있었습니다. sizing pass에서는 버튼이 자기 높이(`interact_size.y` 18)만 차지해 행이 18, 목록이 4 × 18 + 8 = 80이 됩니다.
4. Area는 그 측정값을 크기로 기억하고(`containers/area.rs` 668 `state.size = Some(content_ui.min_size())`), 다음 프레임부터 그 크기를 내용 Ui의 `max_rect`로 씁니다(같은 파일 611-617). `ScrollArea`의 바깥 높이는 가용 높이에 묶이고(`containers/scroll_area.rs` 765-767) 내용보다 작으면 그 높이로 남으므로(1188-1189) 80에서 다시 커지지 않습니다. 틀 = 80 + 2 = 82.
- 임시 진단(같은 구조를 검사 안에서 직접 그린 프로브, 실행 뒤 지움): 행을 `allocate_exact_size(28)`로 그리면 sizing pass 내용 120·틀 122로 안정, `leading_row_button`으로 그리면 sizing pass 내용 80·틀 118−36 = 82로 고정되고 이후 내용 120이 80 안에서 스크롤됨을 프레임별로 확인했습니다.

## 해결

- `leading_row_button`의 행 Ui에 `set_min_size(size)`를 둬 sizing pass에서도 요청한 28px를 차지하게 했습니다(보통 프레임은 이미 justify로 같은 크기라 바뀌지 않음, 목차 행도 같음).
- 원인이 사라져 언어 팝업의 `min_scrolled_height(min(행 수 × 28 + 8, 192))` 우회를 지웠습니다. 목록 높이는 원본 `CommandList max-h-48`처럼 내용(최대 192)입니다.

## 같은 구조 판정

- 설정 글꼴 picker·선택 picker(`settings-code-view.rs` `Picker::show` 773-1060): 같은 `Popup` + popover 틀 + `ScrollArea` 구조지만 항목을 `allocate_exact_size(vec2(폭, 28))`로 잡고 검색 칸도 `allocate_exact_size`라 sizing pass에서도 크기가 같습니다. 검사 `글꼴과_선택_picker는_원본_command_list처럼_목록_전체를_popover_틀_안에_잘림_없이_그린다`가 처음 실행부터 통과(같은 문제 없음).
- 창 아래끝: egui `Popup`은 직전 크기로 `RectAlign::find_best_align`을 불러 아래 자리가 모자라면 위로 뒤집고(`popup.rs` 482-510), Area는 기본 `constrain`으로 창 안에 밀어 넣습니다(`area.rs` 140, 560-567). 원본 Radix popover도 `avoidCollisions` 기본값으로 `flip`·`shift`를 씁니다(`node_modules/@radix-ui/react-popper/dist/index.mjs` 100-104, 141-147). 검사 `언어_팝업은_창_아래끝_근처에서_원본_radix_flip처럼_트리거_위로_열려_목록이_창_안에_다_보인다`가 통과(트리거 위 4px로 뒤집혀 창 안에 모든 항목).

## 검사

- `행_버튼은_egui_sizing_pass에서도_요청한_28px_높이를_재어_popup_첫_측정이_목록을_줄이지_않는다`: 수정 전 `[(false, 28.0, 28.0), (true, 18.0, 18.0)]`로 실패 → 통과.
- 기존 `언어_팝업은_원본_popover_p_0_command_group_p_1처럼_…`: 우회를 지운 뒤에도 통과(모든 항목이 틀 안 28px 간격).
