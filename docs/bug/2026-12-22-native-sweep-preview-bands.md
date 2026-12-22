# 2026-12-22 발표·시트 미리보기의 안내 줄 높이와 시트 탭 모서리가 원본과 다름

## 증상

| 위치 | 고치기 전 | 원본 |
| --- | --- | --- |
| 발표 미리보기의 안내 띠 높이 | 30 | 28 |
| 안내 글이 여러 줄로 접힐 때 경고 아이콘 | 첫 줄 옆(띠 가운데보다 23px 위) | 띠의 세로 가운데 |
| 시트 잘림 안내 줄 높이 | 24 | 25 |
| 시트 탭 모서리 반지름 | 2 | 4 |

## 원인

- 발표 안내 띠(`presentation-preview.tsx` 62 `flex items-center gap-2 px-3 py-1.5 text-xs`)는 `ui.horizontal`을 썼습니다. egui의 가로 배치는 줄 높이가 처음부터 18px 이상이고, 아이콘을 놓을 때 뒤에 올 글의 높이를 알지 못합니다.
- 시트 잘림 안내(`spreadsheet-preview.tsx` 75 `border-b px-3 py-1 text-xs`)는 아래 테두리를 여백의 마지막 1px 위에 겹쳐 그렸습니다.
- 시트 탭(`spreadsheet-preview.tsx` 64 `rounded-sm`)의 반지름은 2px로 적혀 있었습니다. 원본의 `rounded-sm`은 `global.css` 156·293의 `calc(0.375rem - 2px)`, 곧 4px입니다.

## 해결

- `APP/preview_presentation_surface.rs` `disclaimer`가 글을 먼저 배치해 높이를 구하고, 그 높이의 줄에 아이콘과 글을 세로 가운데로 놓습니다.
- `APP/preview_spreadsheet_surface.rs`의 잘림 안내 틀이 아래 여백에 테두리 1px을 더합니다. 탭 반지름은 4px로 고쳤습니다.

## 검사

실제 App `실제_app_presentation_안내_띠와_…`, `실제_app_spreadsheet_시트_탭은_…`(`application-preview-toolbars-tests.rs`). 기록은 QA `2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 4절에 있습니다.
