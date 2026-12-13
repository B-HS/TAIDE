# `add_sized` 때문에 왼쪽 정렬이어야 할 글자가 칸 가운데에 놓임 (cap-2, cap-5)

## 증상

- 사이드바 제목(프로젝트 이름)이 원본(rail 56 + 8 = x 64)보다 오른쪽(캡처 x 81)에서 시작합니다(cap-2).
- 설정 언어 선택 목록 항목, Appearance의 사용자 테마 이름, 테마 편집기 색·syntax 행 라벨이 원본처럼 왼쪽에서 시작하지 않고 칸 가운데에 놓입니다(cap-5). user-4(설정 목차, `docs/bug/2026-12-13-native-settings-sidebar-alignment.md`)와 같은 원인입니다.

## 원본

- 탐색기 머리: `src/widgets/explorer/explorer-panel.tsx` 203-206 `px-2`, 제목 `truncate`.
- 언어 목록: `src/features/settings/language-picker.tsx` 57-60, `src/shared/ui/command.tsx` 107-118 `px-2`, 이름 `flex-1 truncate`.
- 사용자 테마: `src/features/theme/custom-theme-list.tsx` 21-22 `justify-between … border px-2`, 이름 `truncate`.
- 테마 편집기: `src/features/theme/color-token-row.tsx` 20-21, `syntax-token-row.tsx` 21-23 `justify-between`, 라벨 `truncate`.

## 원인

- `ui.add_sized(size, widget)`는 `Layout::centered_and_justified`(`native/vendor/egui-input/src/ui.rs` 1542-1551)로 위젯을 넣습니다. `Label`은 `allocate_exact_size` 뒤 `align_size_within_rect`로 칸 가운데에 놓이고, `Button`은 정렬 지정이 없으면 layout 정렬(가운데)로 글자를 둡니다.
- 위치: `explorer.rs` `header` 1267-1273(탐색기 제목), `settings-view.rs` 언어 팝업 항목(수정 전 1696-1705)·사용자 테마 이름(수정 전 1518-1522), `theme-editor.rs` 725·821.

## 언제부터

- 설정·테마 편집기 세 곳은 `40057316`(2026-10-06)부터. 탐색기 제목 줄은 `598f4ce9`(2026-12-04, 탐색기 트리 위젯을 UI crate로 이동)로 옮겨 온 코드입니다.

## 해결

- `theme-editor.rs`에 공개 함수 `leading_label(ui, size, text)`을 두었습니다(`allocate_ui_with_layout(size, left_to_right(Align::Center))` 안에서 `set_min_size(size)` 뒤 `Label::truncate`). 칸 크기는 그대로이고 글자는 왼쪽에서 시작합니다. 테마 편집기 두 곳과 사용자 테마 이름이 씁니다.
- 언어 목록 항목은 `settings-view.rs` `leading_row_button`(왼쪽 정렬·채움 배치, 좌우 여백 8px)으로 바꿨습니다.
- 탐색기 제목(cap-2)은 이 lane이 `explorer.rs`를 고치지 않기로 정해져 있어 고치지 않았습니다. 같은 `leading_label`로 바꾸면 됩니다(QA 2.2).

## 검증

- UI 하네스 `언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다`, `사용자_테마_이름은_원본_justify_between_truncate처럼_행_테두리_안_왼쪽_8px에서_시작한다`, `native_theme_editor_token_라벨은_원본_justify_between_truncate처럼_카드_내용_왼쪽에서_시작한다`, 실제 App `실제_언어_목록_항목은_원본_command_item_px_2처럼_행_왼쪽_8px에서_글자를_시작한다`. 수정 전 출력은 QA 3.4절.

## 남은 위험

- cap-2 미수정. 언어 팝업 폭·틀·선택 표시와 사용자 테마 행 모서리·간격의 원본 차이는 QA 7절 후보.
