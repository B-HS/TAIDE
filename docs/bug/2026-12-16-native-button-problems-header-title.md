# problems 패널 머리의 제목 글이 필터·닫기 버튼보다 1px 위에 있음

> 작성일: 2026-12-16 · lane `fix-desktop-17` button-sweep 묶음(b17-sweep-rest) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md`

## 증상

problems 패널 머리 줄에서 "Problems" 제목 글의 세로 가운데가 15, 심각도 필터 4개·닫기 버튼과 그 안 아이콘·숫자는 16이었습니다. 원본은 한 줄(`items-center`)이라 모두 같은 높이입니다.

## 재현

앱 `problems::tests::problems_머리의_심각도_필터와_닫기_버튼은_원본_items_center처럼_…`(첫 실행): 제목 `Text [[8.0 8.0] - [58.7 22.0]]`(가운데 15), 버튼 `[[66.7 6.0] - [101.5 26.0]]` 등(가운데 16). 첫 실행은 머리 기준선을 구분선(35)에서 잡았고 원본 색인 필터 아이콘의 색 차이도 결함으로 셌습니다. 원본 수치(`py-1.5` 6 + 내용 20의 가운데 16)로 바로잡은 뒤에도 수정 전 코드에서 제목만 −1입니다.

## 원인

`APP/problems.rs` `paint_panel`의 머리 줄이 `ui.horizontal`이라, 처음 놓인 제목 글이 처음 줄 높이(`interact_size.y`) 기준 가운데에 놓이고, 뒤에 오는 20px 버튼으로 줄이 커져도 제목은 옮겨지지 않았습니다(VSIX 후보 행과 같은 egui 가로 layout 동작). 원본 `src/features/problems/problems-panel.tsx` 61-73: `flex items-center justify-between gap-2 border-b px-2 py-1.5`, 버튼 `px-1.5 py-0.5 text-xs`(20)·닫기 `size-5`(20).

## 해결

머리 줄을 높이 `ROW_HEIGHT`(20)의 `left_to_right(Align::Center)` 칸으로 잡아 제목·필터·닫기를 같은 줄 가운데(16)에 둡니다. 심각도 아이콘이 글자와 다른 색인 것은 원본 `PROBLEM_SEVERITY_COLOR_CLASS`(`problem-severity-filter.tsx` 28)라 결함이 아닙니다.

## 남은 차이(이번 범위 밖)

머리 아래 구분선이 y 35(원본 `border-b`는 32-33)입니다. `Frame` 뒤 `item_spacing.y`(3)만큼 커서가 내려간 위치에 선과 본문이 놓여, 목록·빈 안내가 원본보다 2.5px 아래에서 시작합니다. 버튼 안 정렬이 아니라 패널 머리 높이 차이라 후보로 남깁니다(QA 7절).
