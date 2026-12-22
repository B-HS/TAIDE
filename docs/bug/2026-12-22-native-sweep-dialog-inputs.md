# 2026-12-22 대화상자 입력이 egui 기본 틀로 그려져 원본보다 11px 낮음

## 증상

| 대화상자 | 원본 높이 | 고치기 전 | 글 왼쪽 여백(원본 9) |
| --- | --- | --- | --- |
| 태그 만들기(입력 두 줄) | 30(`text-sm`) | 19 | 4 |
| 경로로 열기 | 30(`text-sm`) | 19 | 4 |
| 프로젝트 그룹 만들기·수정 | 26(`text-xs`) | 18 | 4 |
| 프로젝트 표시 편집의 라벨 | 26(`text-xs`) | 18 | 가운데 정렬이라 해당 없음 |

네 화면 모두 글의 줄 높이가 글꼴 행 높이(14~15px)였고, 입력에 초점이 가면 테두리 색이 바뀌었습니다. 태그 만들기 대화상자는 입력 두 줄이 낮아진 만큼 전체 높이도 22px 작았습니다.

## 원인

원본은 네 곳 모두 `bg-panel-input-background border-panel-input-border rounded-sm border px-2 py-1 outline-none`을 씁니다(`create-tag-dialog.tsx` 15, `open-project-by-path-dialog.tsx` 7, `project-group-dialog.tsx` 78, `project-display-dialog.tsx` 149). native는 `egui::TextEdit::singleline`을 틀 지정 없이 써서 여백 4x2와 초점 테두리 색이 egui 기본값을 따랐습니다. 새 스니펫 파일 대화상자의 전역 이름 입력만 틀과 줄 높이를 직접 지정하고 있었습니다.

## 해결

`UI/ui-dialog.rs`에 `input`을 두어 틀(`px-2 py-1`, 테두리 1px, 반지름 4px)과 `LayoutJob`의 줄 높이를 한곳에서 정하고, 네 화면이 이 함수를 씁니다. 색은 창에 적용된 테마 값(`panel.inputBackground`, `panel.inputBorder`)을 그대로 읽습니다. 이름과 입력이 한 줄에 놓이는 두 화면은 `input_row`로 줄 높이를 입력 높이에 맞춰 글과 입력의 세로 가운데가 같습니다.

## 검사

UI `태그_만들기_대화상자는_원본_dialog_content처럼_…`, `대화상자_입력은_원본_px_2_py_1_rounded_sm처럼_…`, `대화상자_입력은_빈칸의_안내_글도_…`. 기록은 QA `2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 4절에 있습니다.
