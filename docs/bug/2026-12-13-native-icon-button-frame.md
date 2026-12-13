# 탭·slot 헤더 닫기 버튼에 원형 배경이 항상 보임 (cap-1)

## 증상

2026-12-13 메인 창 캡처(데스크톱 native 개발 빌드): 편집기 탭마다 닫기 X 뒤에 원형에 가까운 배경이 항상 보입니다. 원본 스크린샷(`docs/assets/screenshot.png`)은 X 글자만 보입니다. slot을 나눴을 때 slot 헤더의 닫기 X도 같습니다.

## 재현 조건

- 탭이 1개 이상인 pane(원본 탭 컴포넌트를 그리는 모든 탭바), slot 2개 이상의 slot 헤더.
- 결과: 평소에도 16×18 상자에 반지름 6px의 `button.background` 배경과 `panel.inputBorder` 테두리가 그려집니다. hover에는 `button.hoverBackground`로 바뀝니다.
- 검사로 재현: UI 하네스 `탭_닫기_버튼은_원본_icon_button처럼_평소와_탭_hover에는_배경이_없고_버튼_hover에만_list_hover_4px_둥근_배경을_그린다`, `슬롯_헤더_닫기_버튼은_원본처럼_평소에_배경이_없고_hover에만_app_sidebar_item_hover_4px_둥근_배경을_그린다`(`native/taide-native-ui/tests/workbench.rs`). 수정 전 실패 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-visual.md` 3.1절.

## 원본

- `src/features/tab/tab-item.tsx` 67-86: `IconButton`, class `ICON_BUTTON_CLASS` + `ml-auto size-4 shrink-0`.
- `src/shared/constants/ui-class.ts` 1-2: `text-app-sidebar-icon-default hover:bg-list-hover-background hover:text-app-foreground flex items-center justify-center rounded-sm`. 평소 배경 없음, 버튼 hover에만 `list.hoverBackground`, 모서리 `rounded-sm` = 4px(`global.css` 156·293).
- `src/features/shell-slot/shell-slot-header.tsx` 49-55: slot 닫기 `hover:bg-app-sidebar-item-hover flex size-4 … rounded-sm`.

## 원인

- `native/taide-native-ui/src/shell.rs` `tab_action_button`·`close_button`(수정 전 3337-3374행)이 `ui.add_sized(Vec2::splat(ICON_SIZE), egui::Button::new(""))`로 버튼을 만듭니다.
- egui `Button`은 frame 기본값이 켜져 있어 Inactive 상태에도 `Style::button_style`의 `weak_bg_fill`·`bg_stroke`·`corner_radius`로 틀을 그립니다(`native/vendor/egui-input/src/widget_style.rs` 146-170, `widgets/button.rs` 385-389). 앱 visuals(`presentation.rs` `visuals` 204-235)는 Inactive를 `button.background`, 테두리 `panel.inputBorder`, 모서리 6px로 둡니다.
- 버튼 높이 18은 egui `Button::atom_ui`가 `small()`이 아니면 `min_size.y`를 `ui.spacing().interact_size.y` 이상으로 올리기 때문입니다(`native/vendor/egui-input/src/widgets/button.rs` 315-318, 기본 `interact_size.y` = 18, `native/vendor/egui-input/src/style.rs` 1460). `AtomLayout`은 바깥 크기를 `at_least(min_size)`로 정합니다(`atomics/atom_layout.rs` 409). `shell.rs`에는 `interact_size` 재정의가 없습니다. 24px 높이 slot 헤더에서도 16×18이 나와(QA 3.1 수정 전 출력 `[643.5 32.0] - [659.5 50.0]`) 탭 가로 줄 높이 탓이 아닙니다. 처음 이 문서에 적은 "`add_sized`가 탭 가로 줄 높이로 늘린다"는 설명은 틀렸고, 리뷰 반영 때 고쳤습니다. 16×18 상자에 6px 모서리라 원형처럼 보였습니다.

## 언제부터

- 첫 native 체크포인트 `40057316`(2026-10-06)부터(`git log -S "Vec2::splat(ICON_SIZE), egui::Button::new(\"\")"`, `-S "fn tab_action_button"`). 검토 구간 회귀가 아닙니다.
- 기존 검사가 놓친 이유: 탭 닫기 검사들은 글리프·dirty 점의 위치와 색만 보았고, 버튼 뒤 배경 도형을 보지 않았습니다. 하네스는 앱 visuals를 적용하지 않은 기본 context를 썼습니다.

## 해결

- `shell.rs`에 `icon_button(ui, label, hover_fill)`을 둡니다: `Button::new(()).frame(false).small().min_size(16×16)`(atom 없음, 여백 없음). `frame(false)`가 기본 틀(배경·테두리)을 없애고, `small()`이 `interact_size.y` 하한을 꺼서 16×16이 됩니다(`small()`이 바꾸는 다른 것은 위아래 여백 0인데 `frame(false)`라 이미 0입니다). `response.hovered()`일 때만 `ui_tokens::RADIUS_SM`(4px)으로 `hover_fill`을 칠합니다. 탭 닫기는 `ShellColors::list_hover`(`list.hoverBackground`, 원격 동결 규칙대로 root 기본값 `#313244`), slot 닫기는 `rail.item_hover`(`appSidebar.itemHover`).
- 처음 수정은 `small()` 없이 "정확히 16×16"이라고 적었지만 실제로는 16×18이었습니다. 검사가 배경 도형을 버튼 노드 rect와만 비교하고 크기를 보지 않아 놓쳤습니다. 리뷰 반영 때 크기 단언을 먼저 넣어 16×18로 실패하는 것을 확인한 뒤 `small()`을 붙였습니다(QA 10절).
- 버튼 안 글리프는 그대로 버튼 가운데에 그립니다(가로 줄이 `Align::Center`라 버튼 높이가 18 → 16이 돼도 가운데는 같습니다). slot 닫기 X는 `rect.shrink(ICON_INSET)`이라 16×16 버튼에서 8×8입니다.

## 검증

- UI 하네스 위 두 검사(실제 `taide-dark` visuals 적용, 모든 닫기·고정해제 버튼 크기 16×16, 평소·탭 hover·각 버튼 hover에서 버튼 칸 안 배경 도형).
- 실제 App `application::project_rail_tests::실제_app_탭_닫기_버튼은_평소에_배경이_없고_hover에만_테마_list_hover_4px_둥근_배경을_그린다`(닫기 버튼 크기 16×16 포함).
- 명령과 수는 QA 5절.

## 남은 위험

- 실제 픽셀은 GUI를 띄우지 않아 확인하지 못했습니다(QA 8절 사용자 실기). 원격 브라우저 클라이언트도 같은 UI crate 코드를 씁니다(브라우저 실기).
