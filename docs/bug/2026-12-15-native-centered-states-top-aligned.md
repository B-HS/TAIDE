# 가운데여야 할 안내·빈 상태·오류 화면이 영역 위쪽에 붙음(user-11)

> 2026-12-15 · lane fix-desktop-13 empty-states · QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-empty-states.md`

## 증상

- 편집기로 열 수 없는 파일(바이너리이거나 너무 큼)을 열면 "This file cannot be opened in the editor", "It is binary or too large", [Open Externally]가 가로로는 가운데지만 탭 줄 바로 아래에 붙어 그려졌습니다(사용자 캡처, "이런게 계쏙나오네 align 제대로 안맞춰 ?").
- 같은 종류: 파일 열기 실패 글도 영역 맨 위, 터미널 실패·종료 화면은 4px 위, outline 빈 안내 3px 위, 탐색기 root 누락 안내 2px 아래, problems 빈 안내의 아이콘-글 간격 9.5(원본 8), 상태표시줄 오류 경계 fallback 1.1px 오른쪽.

## 재현

- 앱 `file_loading::tests::열_수_없는_파일_안내는_…`(수정 전 넓은 영역 900×560에서 묶음 중심이 영역 중심보다 250px 위, 간격 3, 글꼴 13).
- 실제 앱: 프로젝트에 NUL 바이트가 든 파일을 만들고 연다.

## 원인

1. `file-loading.rs` `show_refused`와 `domains/editor.rs` 열기 실패 분기가 `Layout::top_down(Align::Center).with_main_align(Align::Center)`로 세로 가운데를 기대했지만, egui는 세로 main 방향 정렬을 하지 않고 위에서부터 쌓습니다(`vendor/egui-input/src/layout.rs` 616-621 `TopDown => Align2([horizontal_align, Align::TOP])`). 그래서 묶음이 영역 맨 위에 놓였습니다.
2. 나머지 화면은 화면마다 높이를 손으로 계산하다 어긋났습니다: 터미널은 고정 `STATUS_HEIGHT` 64(실제 16+8+32=56), outline은 아이콘을 `중심 − (10 + 4)`에 두고 글을 `중심 + 4`부터 그려 글 높이를 빼먹음, 탐색기는 마지막 줄 뒤 간격까지 합에 넣고 재열기 `Button`의 최소 높이 18을 무시, problems는 아이콘을 `중심 − 12`에 글을 `중심 + 8`에 둠, 오류 경계 줄 fallback은 재시도 outline 테두리 2px를 폭에서 뺌.
3. 글 줄 높이를 egui 글꼴 기본값(12px → 14, 14px → 16)으로 두어 원본 `text-xs`(16)·`text-sm`(20) 줄 상자와 높이가 달랐습니다.

## 언제부터

각 화면을 native로 옮길 때부터. 2026-12-14 fix-desktop-6은 Welcome만 고쳤고 "같은 원인의 다른 빈 상태 화면 후보는 없었다"고 적었지만 위 화면들을 훑지 않았습니다.

## 해결

- 공용 `UI/centered-stack.rs`(`rows`·`top`·`galley`·`place`)를 만들어 원본 `flex-col items-center justify-center gap-*`처럼 줄 높이 합과 간격으로 묶음 위끝을 계산하고 줄마다 가로 가운데에 둡니다.
- 열 수 없는 파일(`show_refused`), 파일 열기 실패(새 `file_loading::show_failed`), 터미널 상태, outline·problems 빈 안내, 탐색기 root 누락을 이 helper로 바꾸고 원본 줄 높이(16·20)와 색(`appSidebar.iconDefault`, `opacity-70`)을 줍니다.
- 오류 경계 줄 fallback의 재시도 폭에 outline 테두리를 더합니다.
- 검사 도구 `button_audit::content_block`·`empty_state_findings`(묶음 중심 = 영역 중심 + 버튼 훑기)를 더해 화면마다 넓은·좁은 영역에서 잽니다. workbench의 공용 `assert_fallback`도 이 검사를 돌립니다.

## 검증

QA 4절(실패 → 통과)과 8절(명령·수). 실제 App 경로는 `file_loading_layout_tests::실제_app_바이너리_파일_탭은_…`가 `main.rs → NativeApplication → show_tab_content → file_loading::show_refused`를 지나 탭 줄 아래 pane 가운데를 단언합니다.

## 남은 위험

- 검색 빈·실패 글은 계산상 1px 위(검사 미작성), 파일 적재 중 spinner는 원본(빈 배경)과 달리 왼쪽 위, 좁은 rail 오류 경계는 글이 넘칩니다. QA 6절.
- `centered_and_justified` 한 줄 글 화면(파일 없음, 프로젝트 선택, 앱 파일 실패 등)은 pattern 검사로만 확인했습니다.
