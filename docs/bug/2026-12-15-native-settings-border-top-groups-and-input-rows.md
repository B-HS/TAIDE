# 설정의 `border-t pt-3` 묶음 경계와 숫자·글자 입력 행, 아이콘 버튼 행 높이가 원본과 다르다

- 날짜: 2026-12-15
- 분류: 화면 차이(설정 화면 배치)
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-10-visual.md` 2.1절(v10-settings-leftovers)
- 앞 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-5-visual.md` 7절 남은 후보 표

## 증상(고치기 전 UI 하네스 측정)

| 위치 | 원본 | native(고치기 전) |
| --- | --- | --- |
| Interface 검색 묶음(`settings-interface-section.tsx` 118-136) | Zen 상태바 스위치 아래 12에 `border-app-border` 1px 선, 선 아래 12에 `text-xs font-medium` 제목(줄 16), 제목 아래 12에 검색 스위치, 숫자 행 아래 4(`gap-1`)에 설명 | egui `separator()`(6px 칸 가운데, `app.border`가 아닌 egui 비대화 테두리색), 제목 +30·보통 굵기·줄 14, 검색 스위치 +56(원본 +53), 설명은 숫자 행 아래 12 |
| AI 프롬프트 목록(`settings-ai-section.tsx` 119-130) | auto-tab 아래 12에 1px 선(목록 위끝), 선 아래 12에 16px 행, 연필 14px | 선이 목록 위끝 경계 가운데(0.5px 위), 행 시작이 1px 위, 연필 버튼이 egui 최소 높이 18이라 행 18 |
| VSIX 문법 묶음(`vsix-import-dialog.tsx` 178-180) | `border-t pt-3` | 프롬프트 목록과 같은 0.5px 차이(제목이 선 아래 11.5) |
| 숫자 행 7개(`numeric-field.tsx` 17-33: `w-20 … rounded-sm border px-2 py-1 text-right text-xs`) | 행 높이 = 입력칸 80×26, 이름 세로 가운데, 값 오른쪽 안쪽 9(테두리 1 + 8), 모서리 4, `panel.inputBackground`·`panel.inputBorder` | 입력칸 80×18이 `ui.horizontal`의 18px 줄 가운데(+1)에 놓임, 이름은 입력칸 위끝에 붙음, 값 오른쪽 안쪽 4, 모서리 2 |
| 글자 입력 행 3개(Rulers·Shell·oMLX base URL, `text-field.tsx` 23-40: `w-56 … px-2 py-1`) | 숫자 행과 같은 26px 칸 | 숫자 행과 같은 원인으로 내용이 행 위끝보다 1px 아래 |
| 플러그인 행 제거 아이콘(`plugin-list-body.tsx` 43-55, `IconButton` + `Trash2 size-3.5`) | 버튼 14×14, 행 16 | 연필과 같은 원인으로 버튼 18 |

## 원인

- 묶음 경계: 원본은 묶음 상자의 `border-t`(상자 위끝 1px)와 `pt-3`인데, native는 egui separator(Interface)이거나 Frame 위 여백 12에 선을 Frame 위끝 가운데(`hline(.., top)`)에 그렸습니다.
- 입력 행: `ui.horizontal`은 줄 높이를 `interact_size.y`(18)로 시작하고 `Align::Center`로 항목을 그 안에 가운데 둡니다(벤더 `egui-input` `Layout::next_frame_ignore_wrap`). 입력칸을 `add_sized([w, 16])`로 둬 원본 26px 칸 대신 egui `TextEdit` 기본 여백(4·2)의 18px 칸이 되고, 이름은 `top_down(Min)`으로 위에 붙었습니다.
- 아이콘 버튼: egui `Button`은 `small()`이 아니면 높이를 `interact_size.y` 이상으로 올립니다(벤더 `widgets/button.rs` 315-318).

## 해결

- `settings-view.rs`: `input_row`(행 = 26px, `left_to_right(Align::Center)`)와 `panel_input`(80·224 × 26, 여백 `INPUT_PADDING_X/Y + 테두리` = 9·5, 세로 가운데, `panel.inputBackground`, 모든 상태의 테두리 `panel.inputBorder`, 모서리 `RADIUS_SM`, 커짐 0)을 두고 `numeric`과 `code_view::labeled_text`가 함께 씁니다. 숫자 행 이름은 글자 행과 같은 `code_view::left_label`(16px 칸 가운데).
- Interface 검색 묶음: Frame 위 여백 1 + 12, 제목 `text-xs font-medium` 줄 16, 숫자·설명 사이 4, 선은 Frame 위끝 안쪽 1px(`app.border`).
- `settings-sections-view.rs`: 프롬프트 목록과 VSIX 문법 묶음의 위 여백을 1 + 12로, 선을 위끝 안쪽 1px로 옮겼습니다. `tooltip_icon_button`에 `.small()`을 붙여 연필·제거 버튼이 14×14입니다.

## 재현

UI `settings_view::sections_view::tests`의 `interface_검색_묶음은_…`, `ai_프롬프트_목록과_vsix_문법_묶음은_…`, `숫자_행은_원본_numeric_field처럼_…`, 넓힌 `설정_section마다_스위치_행_다음_줄은_…`이 고치기 전에 위 표의 값으로 실패했습니다(실패 출력은 QA 3절).
