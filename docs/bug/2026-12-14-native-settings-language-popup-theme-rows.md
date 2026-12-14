# 설정: 언어 팝업 틀·선택 표시와 사용자 테마 목록 간격이 원본과 다름

> 작성일: 2026-12-14 · lane `fix-desktop-3` visual 묶음(vis-language-popup, vis-theme-rows) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-visual.md`

## 대상 파일

- `native/taide-native-ui/src/settings-view.rs` `View::language`의 팝업, `View::appearance`의 사용자 테마 머리와 목록
- 검사 `native/taide-native-ui/src/settings-sections-view-tests.rs`

## 증상

언어 팝업(원본 `language-picker.tsx` 51-63, `popover.tsx` 37-40, `command.tsx` 99-109):

- egui 기본 popup 틀(창 배경·창 테두리·menu 여백)이고 트리거에 붙어 있었습니다(원본 `bg-popover border-popover-border rounded-md shadow-overlay`, `sideOffset` 4, `p-0` + `CommandGroup p-1`).
- 커서 항목이 `appSidebar.itemHover` 배경뿐(원본 `list.activeBackground` + 1px 안쪽 `app.accent` ring, 4px, 글자 `list.foreground`), 마우스를 올려도 커서가 옮겨지지 않았습니다(원본 cmdk는 포인터 이동으로 선택).
- 체크 가운데가 항목 오른쪽 − 12(원본 `px-2` + `size-4` → − 16).
- 틀을 바꾸는 중에 목록(4항목, 122px)이 82px 틀 안에서 스크롤되는 것도 측정했습니다.

사용자 테마(원본 `custom-theme-list.tsx` 19-37, `settings-appearance-section.tsx` 56-58):

- 행 모서리 6px(원본 `rounded-sm` 4px), 복제·편집 버튼 사이 8(원본 `gap-1` 4), 행 사이 12(원본 `gap-1` 4), 머리 줄과 목록 사이 12(원본 `gap-2` 8), 머리 글자가 버튼보다 3px 위(원본 `items-center`).

## 원인

- 언어 팝업은 `Popup::from_response(..).width(..)`만 쓰고 틀·간격·선택 표시를 원본 토큰으로 바꾸지 않았습니다. 같은 crate의 글꼴 picker(`settings-code-view.rs` 773-1035)는 이미 `ui_popover::frame`·`ui_command_list::paint_selected`를 씁니다.
- 목록 잘림: `ScrollArea`가 popup Area의 첫 측정 단계 가용 높이에 묶인 것으로 보이며 egui 안쪽 원인은 끝까지 추적하지 않았습니다.
- 사용자 테마: 행이 설정 공용 `ROW_RADIUS`(6, 목차용 `rounded-md`)와 카드 간격 `CONTROL_GAP`(12)·`PICKER_GAP`(8)을 그대로 썼고, 머리 줄은 `ui.horizontal`의 18px 줄에 글자를 먼저 놓아 뒤의 24px 버튼과 가운데가 어긋났습니다.

## 해결

- 언어 팝업: `gap(ui_popover::SIDE_OFFSET)`, `frame(Frame::NONE)` 안에 `ui_popover::frame(tokens).inner_margin(0)`, 최소 폭 트리거 − 2, `ScrollArea`(`max_height` 192, `min_scrolled_height` = min(행 × 28 + 8, 192)) 안에 4px 여백, 커서 행 `paint_selected`와 글자색, 포인터 이동 시 커서 이동, 체크 가운데 = 오른쪽 − 8 − 8.
- 사용자 테마: 머리 줄 앞 세로 간격 8·머리 줄 최소 높이 24(`Size::Xs.height()`), 목록 앞 세로 간격 4, 행 모서리 `RADIUS_SM`, 버튼 사이 4(이름 뒤 8은 그대로).

## 검사

- `언어_팝업은_원본_popover_p_0_command_group_p_1처럼_트리거_폭_4px_아래의_popover_틀과_list_active_ring_선택과_px_2_체크를_그린다`: 수정 전 popover 틀 없음으로 실패, 중간 단계 목록 잘림으로 실패 → 통과.
- `사용자_테마_목록은_원본_rounded_sm_gap_1_gap_2처럼_4px_모서리와_행_4px_버튼_4px_머리_8px_간격이고_머리_글자는_버튼과_가운데를_맞춘다`: 수정 전 6px·8·12·12(머리 정렬은 진단 출력 268.4 대 271.4)로 실패 → 통과.

## 남은 것(QA 7절)

- 설정 스위치 행마다 12px가 더 붙는 `switch_lines`의 빈 scope 배치, 사용자 테마 머리 위 `pt-2`(스위치 결함과 같이 고쳐야 함), 사용자 테마 버튼 hover 글자색.
