# 2026-12-22 rail의 간격이 3px이고 그룹 머리 아래만 6px 벌어짐

## 증상

| 곳 | 원본 | 고치기 전 |
| --- | --- | --- |
| 그룹, 프로젝트, 더하기 버튼 사이의 간격 | 4px | 3px |
| 그룹 머리와 첫 프로젝트 사이의 간격 | 4px | 6px |
| 그룹 머리, 프로젝트, 더하기, 설정의 가로 가운데 | 27.5px | 28px |
| 미분류 위 구분선의 위끝 | 테두리 1px의 위끝 | 0.5px 위 |
| 더하기 그림 | 20px lucide `Plus`(칠해진 십자 약 13.3px) | 20px 상자를 끝까지 채운 1.5px 선 두 개 |

## 원인

- rail이 세로 간격을 정하지 않아 egui 기본 `item_spacing.y`(3)를 따랐습니다. 원본 `app-sidebar.tsx` 153, 156, 171은 모두 `gap-1`입니다.
- 그룹 머리는 줄을 할당한 뒤 누름 영역을 만들려고 빈 `ui.scope`를 한 번 더 열었습니다. 크기가 0인 영역도 할당되므로 간격이 한 번 더 들어가 3 + 3이 되었습니다.
- 원본 `nav`는 `w-14 border-r`이라 내용이 테두리를 뺀 55px의 가운데에 놓이는데, native는 56px의 가운데를 썼습니다.
- 구분선은 선의 중심을 테두리 상자의 위끝에 두었습니다.

## 해결

`UI/shell.rs` `project_rail`이 테두리를 뺀 폭으로 가운데를 정하고 `RAIL_GAP`(4)을 한곳에서 줍니다. `group_header`는 자리를 할당하지 않는 `new_child`로 누름 영역을 만듭니다. 구분선은 1px 상자 안에 그리고, 더하기 그림은 탭 줄과 같은 `Lucide::Plus`를 씁니다.

## 검사

UI `rail은_원본_w_14_border_r_items_center_gap_1_py_2처럼_…`(`tests/workbench/shell-tabs-rail.rs`), 실제 App `실제_app_탭과_rail은_…`. 기록은 QA `2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md` 4절에 있습니다.
