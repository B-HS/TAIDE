# VSIX 가져오기 대화상자의 후보 행 체크박스가 두 줄 글보다 7px 위에 있음

> 작성일: 2026-12-16 · lane `fix-desktop-17` button-sweep 묶음(b17-sweep-rest) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md`

## 증상

설정 Plugins → Import VSIX 대화상자의 테마 후보 행에서 체크박스가 행 세로 가운데가 아니라 위쪽(이름 줄 높이)에 있었습니다. 원본은 체크박스가 이름·종류 두 줄 묶음과 세로 가운데가 같습니다.

## 재현

UI `settings_view::sections_view::tests::vsix_대화상자_본문의_버튼은_…_후보_행_체크박스는_items_center로_두_줄_글과_세로_가운데가_같다`(수정 전): `row [[409.0 3914.0] - [871.0 3960.0]]: checkbox center Some(3930.0) is off the items-center row center`(행 가운데 3937, −7), 두 번째 행도 같음. 첫 수정(행 높이를 두 줄로 고정) 뒤에는 종류 줄이 `ui.horizontal` 최소 높이 18로 그려져 행이 48이 되고 −1이 남았습니다.

## 원인

후보 행이 `ui.horizontal` 안에 체크박스를 먼저 넣었습니다. egui 가로 layout의 세로 가운데는 처음 줄 높이(`interact_size.y`) 기준이라, 뒤에 오는 두 줄 글(32)로 행이 커져도 이미 놓인 체크박스는 처음 줄 가운데에 남습니다. 종류 줄도 `ui.horizontal`이라 원본 `text-xs` 줄 16 대신 18을 차지했고, 이름 글은 줄 높이를 주지 않아 15였습니다. 원본 `src/widgets/plugin-manager/vsix-import-dialog.tsx` 128-158: `li flex items-center gap-2 px-2 py-1.5 text-xs`, 이름·종류가 `flex-col`.

## 해결

`UI/settings-sections-view.rs`: 행 내용을 높이 `LINE_HEIGHT × 2`의 `left_to_right(Align::Center)` 칸으로 잡고(`VSIX_ROW_CONTENT_HEIGHT`), 종류 줄을 높이 `LINE_HEIGHT`의 가로 칸으로, 이름 글에 줄 높이 16을 줍니다. 행 높이는 원본과 같은 46(테두리 1 + 6 + 32 + 6 + 1)입니다.
