# QA: lane fix-desktop-13 empty-states 묶음 (user-11, e13-centered-state-audit)

> 작성일: 2026-12-15 · worktree `TAIDE-lanes/fix-desktop-13`(브랜치 `lane/fix-desktop-13`) · 버그 문서 `docs/bug/2026-12-15-native-centered-states-top-aligned.md` · 앞 묶음 QA `2026-12-15-native-lane-fix-desktop-13-buttons.md`

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| user-11 | fixed | `native/taide-native-app/src/file-loading.rs` `show_refused`, 새 공용 helper `native/taide-native-ui/src/centered-stack.rs` | 앱 `file_loading::tests::열_수_없는_파일_안내는_원본_editor_pane처럼_영역_가로세로_가운데에_text_sm_text_xs_outline_xs를_8px_간격으로_쌓는다`(수정 전 실패 확인), 실제 App `file_loading_layout_tests::실제_app_바이너리_파일_탭은_원본_editor_pane처럼_안내_두_줄과_외부_열기_버튼을_탭_줄_아래_pane_가로세로_가운데에_8px_간격으로_그린다`, 기존 `file_loading::tests::실제_외부_열기_버튼은_한번의_typed_host_명령만_만든다`(누름 → `OpenPath` 한 번) |
| e13-centered-state-audit | partial | `file-loading.rs` `show_failed`(새, `domains/editor.rs` 열기 실패가 호출), `terminal_surface.rs` `status`, `problems.rs` 빈 목록, UI `explorer.rs` `show_missing`, UI `symbol-outline.rs` 빈 상태, UI `error-boundary.rs` 줄 fallback 폭, (리뷰 수정) UI `search-panel.rs` 안내·결과 없음·실패 글 | 2절 표의 검사 열. 남은 것(10절에서 갱신): 파일 적재 중 spinner 위치, 좁은 rail fallback의 가로 넘침, 앱 파일 열기 실패 글꼴·git 저장소 아님 글 줄 높이, 화면별 측정이 아닌 pattern 검사로 둔 화면(6절) |

## 2. 원본 대 native 표

원본 목록은 `rg`로 `src/`에서 `justify-center`(전체 목록)와 `my-auto|m-auto|place-items-center|place-content-center`를 찾아 영역 전체를 차지하는 것만 골랐습니다. 측정은 `button_audit::content_block`(영역 안에 중심이 있는 글 줄·texture 아이콘·버튼 상자의 합)과 `empty_state_findings`(묶음 중심 = 영역 중심 허용 0.5, 버튼 훑기 `findings`)로 넓은 영역과 좁은 영역 두 가지에서 했습니다. 값은 (묶음 중심 − 영역 중심).

| # | 화면 | 원본 클래스 | native 위치 | 수정 전 측정 | 판정 / 수정 뒤 |
| --- | --- | --- | --- | --- | --- |
| 1 | 열 수 없는 파일(user-11) | `editor-pane.tsx` 400-410 `flex h-full w-full flex-col items-center justify-center gap-2 text-sm`, 둘째 줄 `text-xs opacity-70`, Button outline xs, 색 `text-app-sidebar-icon-default` | `APP/file-loading.rs` `show_refused` | 넓음 900×560: y −250(영역 맨 위), 좁음 260×160: y −50, 간격 3(egui 기본), 글꼴 13·13, 색 placeholder | 결함 → 고침. 0, 간격 8, 14/20·12/16, `muted_foreground`(= `appSidebar.iconDefault`)·×0.7 |
| 2 | 파일 열기 실패 | `editor-pane.tsx` 368 `text-status-error flex h-full w-full items-center justify-center text-sm` | `APP/domains/editor.rs` 열기 실패 분기 → 새 `file_loading::show_failed` | 넓음 y −272.5, 좁음 y −72.5, 글꼴 13 | 결함(같은 원인) → 고침. 0, 14/20 |
| 3 | 터미널 실패·종료 | `terminal-session.tsx` 390·401 `flex h-full w-full flex-col items-center justify-center gap-2 text-sm`, Button sm outline | `APP/terminal_surface.rs` `status` | 넓음·좁음 y −4(고정 `STATUS_HEIGHT` 64 가정, 실제 16+8+32=56), 줄 높이 16 | 결함 → 고침. 0, 20 줄, 간격 8, sm 32 |
| 4 | root 누락 탐색기 | `explorer-panel.tsx` 213 `flex h-full flex-col items-center justify-center gap-2 px-4 text-center text-xs`, 아이콘 `size-5` | `UI/explorer.rs` `show_missing` | 넓음 320×488·좁음 220×168: y +2(마지막 줄 뒤 간격까지 더한 합, 재열기 `Button` 최소 높이) | 결함 → 고침. 0, 16 줄, 재열기 버튼 = 글 줄 |
| 5 | outline 빈 상태 | `outline-panel.tsx` 107 `flex min-h-0 flex-1 flex-col items-center justify-center gap-2 px-4 text-center text-xs`, 아이콘 `size-5 opacity-60` | `UI/symbol-outline.rs` `Panel::show` | 360×520·240×120 × 열린 파일 있음/없음: y −3 | 결함 → 고침. 0, 16 줄, `px-4` 줄바꿈 |
| 6 | problems 빈 목록 | `problems-panel.tsx` 76 `… flex-1 flex-col items-center justify-center gap-2 px-4 text-center text-xs`, 아이콘 `size-5 opacity-60` | `APP/problems.rs` `paint_panel` | 800×420·320×160: 중심 0(허용 안), 아이콘-글 간격 9.5, 글 줄 14 | 간격 결함 → 고침. 간격 8, 16 줄 |
| 7 | 오류 경계 fallback(줄 영역: 상태표시줄) | `error-boundary.tsx` 68 `flex flex-col items-center justify-center gap-2 p-4 text-center text-sm` | `UI/error-boundary.rs` `fallback` | 1280×24 상태표시줄: x +1.1(재시도 outline 테두리 2px를 폭에서 뺌) | 결함 → 고침. 0 |
| 8 | 오류 경계 fallback(열 영역: welcome·사이드바 패널·편집기 영역·창 전체·보조창) | 같음 | 같음 | 0(workbench fallback 검사 17건) | 이상 없음 |
| 9 | 오류 경계 fallback(rail 56px) | 같음, 원본은 글이 `p-4` 안 24px 폭으로 줄바꿈 | 같음 | 글이 rail보다 넓어 넘침(검사 key 문자열은 띄어쓰기 없음), x +4 | 후보(6절). 넘치는 경우 workbench 검사에서 가운데 단언을 하지 않음 |
| 10 | 미리보기 실패·지원 안 함 | `preview-status.tsx` 12 `flex h-full w-full flex-col items-center justify-center gap-3 text-sm`, `unsupported-preview.tsx` 15 `… gap-3 p-4` | `APP/preview_status.rs` `show` | read·decode × 1000×700 안 900×600·320×220: 0 | 이상 없음(검사 `preview_status::tests::preview_상태와_…`) |
| 11 | 미리보기 빈 화면 | `PreviewStatusMessage` | `APP/preview_status.rs` `show_empty` | 0 | 이상 없음(같은 검사) |
| 12 | spreadsheet 빈 시트 | `PreviewStatusMessage` | `APP/preview_spreadsheet_surface.rs` `empty` | 900×600·320×100: 0 | 이상 없음(검사 `preview_spreadsheet_surface::tests::spreadsheet_빈_화면은_…`) |
| 13 | 미리보기 적재 중 | `preview-status.tsx` + spinner | `APP/preview_status.rs` `show`(spinner) | spinner는 path라 측정 도구가 못 잡음 | 11·10과 같은 계산 경로(`add_space` = (영역 − 합)/2). 측정 못 함(6절) |
| 14 | 비디오·오디오 | `video-preview.tsx` 8·`audio-preview.tsx` 10 `flex h-full w-full (flex-col) items-center justify-center (gap-4) p-4` | `APP/preview_web_media.rs` `STYLES`의 `body{display:flex;align-items:center;justify-content:center;padding:16px}`, `.audio{flex-direction:column;gap:16px}` | WKWebView CSS라 egui 측정 대상 아님 | 이상 없음(CSS 문자열 대조). 사용자 실기 항목 |
| 15 | 파일 없음(pane) | `pane-node-view.tsx` 273 `flex h-full w-full items-center justify-center text-sm opacity-40` | `UI/shell.rs` 2260 `centered_and_justified` + `Label` | pattern 검사 0 | 이상 없음(pattern, 6절) |
| 16 | 프로젝트 선택 | `app-shell.tsx` 219 `m-auto` | `UI/shell.rs` 808 `centered_and_justified` + `Label` | pattern 검사 0 | 이상 없음(pattern) |
| 17 | 편집기 아닌 탭 자리 | `pane-node-view.tsx` 265 `flex h-full w-full items-center justify-center text-sm opacity-60` | `APP/application.rs` `show_unavailable_tab` `centered_and_justified` | pattern 검사 0 | 이상 없음(pattern) |
| 18 | 앱 파일 열기 실패 | `app-file-pane.tsx` 143 `text-status-error flex h-full w-full items-center justify-center text-sm` | `APP/domains/settings.rs` 1831 `centered_and_justified` + `colored_label` | pattern 검사 0 | 위치 이상 없음(pattern). 글꼴 13(원본 14)은 후보(6절) |
| 19 | diff·커밋 diff 실패 | `diff-pane.tsx` 121, `commit-file-diff.tsx` 37 `… items-center justify-center text-sm` | `APP/domains/git.rs` `loaded_diff`, `UI/git-commit-detail.rs` 226-252, `UI/git-history.rs` 235: painter `Align2::CENTER_CENTER`를 `rect.center()`에 | 계산상 0 | 이상 없음(계산) |
| 20 | git 저장소 아님 | `git-panel-container.tsx` 249 `flex h-full w-full flex-col items-center justify-center gap-3 p-4 text-center text-sm`, Button outline sm | `UI/git-scm.rs` `not_a_repository` | 계산: 위끝 = 중심 − (글 높이 + 12 + 32)/2, 버튼 `BUTTON_HEIGHT` 32 = `Size::Sm` | 이상 없음(계산, 기존 실제 App 검사가 가운데 x 단언). 글 줄 높이(원본 20)는 후보 |
| 21 | 검색 안내(사이드바·검색 편집기) | `search-panel.tsx` 250, `search-editor-pane.tsx` 183 `… flex-col items-center justify-center gap-2 px-4 text-center text-xs`, `Search size-5 opacity-60` | `UI/search-panel.rs` `ResultsView::Hint` | 측정(리뷰 수정): 묶음 중심 0, 글 줄 14(원본 16) | 글 줄 결함 → 고침(10절). 16 줄, 아이콘-글 8 |
| 22 | 검색 결과 없음·실패 | `search-panel.tsx` 256·261 `flex h-full w-full items-center justify-center px-4 text-center text-xs` | `UI/search-panel.rs` `ResultsView::Empty·Failed` | 측정(리뷰 수정): 사이드바 결과 없음·실패, 편집기 결과 없음 모두 y −1, 글 줄 14 | 결함 → 고침(10절). 0, 16 줄 |
| 23 | 이미지 미리보기·해독 실패 | `image-preview.tsx` 10 viewport `flex items-center justify-center p-4` | `APP/preview.rs` `show_image`, `APP/domains/preview.rs` 981 `centered_and_justified` | pattern 검사 0 | 이상 없음(pattern) |
| 24 | 끌어 놓기 덮개 | `drag-drop-overlay.tsx` 11 `absolute inset-0 flex flex-col items-center justify-center gap-3` | `APP/file-drop.rs` 덮개 | 계산: 위끝 = 중심 − (아이콘 + 간격 + 글)/2 | 이상 없음(계산) |
| 25 | Welcome | `welcome-screen.tsx` 47-48 `my-auto` | `UI/shell.rs` `welcome` | fix-desktop-6에서 고침, 이번 범위 아님 | 기존 검사 유지 |
| 26 | 파일 적재 중 | `editor-pane.tsx` 363 `bg-editor-background h-full w-full`(빈 배경, spinner 없음) | `APP/domains/editor.rs` 적재 분기 `ui.spinner()` | 영역 왼쪽 위 spinner | 후보(6절): 원본은 아무것도 그리지 않음 |
| 27 | 제목 막대 가운데 글, alert 머리 `place-items-center` | `title-bar.tsx` 21, `alert-dialog.tsx` 60 | — | — | 영역 빈 상태가 아님(줄·대화상자 머리). 범위 밖 |

원본이 일부러 위·왼쪽에 둔 빈 화면은 이번 목록에서 찾지 못했습니다(위 27개 모두 원본이 가운데이거나 영역 빈 상태가 아님). 그래서 refuted 행은 없습니다.

## 3. 공용 helper

`UI/centered-stack.rs`(`pub mod centered_stack`):

- `rows(area, [높이; N], gap) -> [Rect; N]`: `flex-col items-center justify-center gap-*`처럼 묶음 중심을 영역 중심에 두고 줄마다 영역 폭의 사각형을 줍니다. 영역보다 크면 원본 flex처럼 위아래로 같이 넘칩니다.
- `top(area, &[높이], gap)`: 줄 수가 실행 중에 정해질 때(탐색기 root 경로 줄) 첫 줄 위끝.
- `galley(ui, RichText, width)`: `text-center` 줄바꿈 galley(줄 높이는 호출자가 `line_height`로 원본 값을 줌).
- `place(ui, row, …)`: 줄 안에서 위젯을 가로 가운데(`items-center`)에 둡니다.

원인은 egui `Layout::top_down(Align::Center).with_main_align(Align::Center)`가 세로 main 방향 정렬을 하지 않고 위에서부터 쌓는 것입니다(`vendor/egui-input/src/layout.rs` 616-621, `TopDown => Align2([horizontal_align, Align::TOP])`). 검사 `centered_stack::tests::egui_top_down_가운데_main_align은_세로로_가운데가_아니라_위에_붙이고_centered_and_justified_글은_가운데에_둔다`가 이 동작과 `centered_and_justified` 한 줄 글의 가운데를 함께 단언합니다(15-18·23번 pattern 판정의 근거).

## 4. 실패 → 통과 기록

제품 코드를 되돌리지 않고 검사를 먼저 쓰고 실행했습니다.

- user-11 `열_수_없는_파일_안내는_…`(수정 전): `wide: block [[385.0 72.0] - [610.9 132.0]] center [497.9 102.0] is not the area [[48.0 72.0] - [948.0 632.0]] center [498.0 352.0]`, `wide: gap-2 between [[385.0 72.0] - [610.9 87.0]], [[433.0 90.0] - [562.1 105.0]] and [[446.2 108.0] - [549.8 132.0]]`, `text-sm title … FontId { size: 13.0 … } color: #40_FE_00_80`, 좁음도 같은 종류 8건 → 고친 뒤 통과.
- 파일 열기 실패 `파일_열기_실패_글은_…`(현재 코드를 `show_failed`로 그대로 옮긴 뒤 실행): `wide: content [[379.0 72.0] - [616.6 87.0]] is [-0.2 -272.5] off the center`, `narrow: … [-0.2 -72.5]`, 글꼴 13 → 고친 뒤 통과.
- 터미널 `terminal_실패와_종료_화면은_…`: 실패·종료 × 넓음·좁음 모두 `is [-0.3 -4.0] off the center`, 글 줄 `[[435.0 328.0] - [544.4 344.0]]`(16) → 고친 뒤 통과.
- 탐색기 `root_누락_안내는_…`: `[320.0 520.0]: content [[16.0 233.0] - [304.0 323.0]] is [0.0 2.0] off`, `[220.0 200.0]: … [0.0 2.0]` → 첫 수정(재열기를 미리 만든 가운데 galley로 `Button`에 넣음)에서 `[-3.7 1.0]`(Button이 가운데 galley를 왼쪽 기준으로 그리고 최소 높이 18) → 재열기를 `RichText` Button, `button_padding` 0, 최소 높이 16으로 고친 뒤 통과.
- outline `빈_outline_안내는_…`: 네 경우 모두 `is [0.0 -3.0] off the center` → 고친 뒤 통과.
- problems `problems_빈_목록_안내는_…`: 중심은 통과, `gap-2 text-xs (Some([[311.1 235.5] - [488.9 249.5]]), Some([[390.0 206.0] - [410.0 226.0]]))`(간격 9.5, 줄 14) → 고친 뒤 통과.
- 오류 경계 workbench fallback(공용 `assert_fallback`에 `empty_state_findings` 추가): `errorBoundary.statusBar: content [[438.5 776.0] - [843.6 800.0]] is [1.1 0.0] off` → 재시도 폭에 outline 테두리 2px를 더한 뒤 통과. rail 두 검사는 `content [[-15.1 252.5] - [79.1 552.5]] is [4.0 0.0] off`(글 넘침)로, 넘치는 경우는 가운데 단언을 하지 않게 했습니다(9번 행, 6절).
- 이상 없음으로 판정한 측정 검사(preview_status, spreadsheet, centered_stack pattern)는 처음 실행부터 통과했습니다.

## 5. 원본과 다르게 둔 점

- 탐색기 재열기 버튼의 누를 수 있는 넓이가 줄 전체 폭에서 글 폭으로 줄었습니다. 원본 `<button>`도 글 폭이라 원본에 가까워진 변화입니다.
- outline·problems 빈 안내가 `px-4` 폭에서 줄바꿈합니다(이전 native는 줄바꿈 없이 넘침). 원본 `px-4 text-center`를 따랐습니다.
- 열 수 없는 파일 안내 글자 색이 egui 기본 글자색에서 `appSidebar.iconDefault`로 바뀌고 둘째 줄이 70% 투명도가 됩니다(원본 `text-app-sidebar-icon-default`, `opacity-70`).

## 6. 후보와 테스트 부채

| 후보 | 내용 | 남긴 이유 / 실행이 필요해지는 때 |
| --- | --- | --- |
| ~~검색 빈·실패 글(22번)~~ | 리뷰 수정에서 닫음(10절) | 하네스가 지연 아이콘을 채우도록 하고, `finish(Ok(0))`·`finish(Err)`로 빈·실패 상태를 만들어 검사를 먼저 씀 |
| 파일 적재 중 spinner(26번) | 원본은 빈 배경, native는 영역 왼쪽 위 spinner | spinner가 repaint를 요청해 적재 완료 화면 갱신에 기대고 있을 수 있어, 지우면 동작이 바뀔 위험. repaint 경로 확인 뒤 원본처럼 빈 배경으로 바꿀지 결정 |
| untitled 탭 실패·적재 | `ui.label(error)`·`ui.spinner()`가 왼쪽 위 | 원본 `untitled-pane.tsx`에 해당 화면이 없음(항상 편집기). native 전용 화면이라 원본 기준이 없음 |
| 좁은 rail 오류 경계(9번) | 원본은 24px 폭에서 줄바꿈, native 글이 넘쳐 x +4 | 실제 문구는 띄어쓰기가 있어 줄바꿈되지만 검사 문자열은 key라 줄바꿈되지 않음. 실제 문구로 rail fallback을 재는 검사를 만들 때 함께 확인. 리뷰 수정: workbench `assert_fallback`이 넘치는 경우를 통째로 건너뛰던 것을 좁혀, 넘침은 rail(`errorBoundary.sidebar`)에서만 허용하고 그때도 세로 가운데와 버튼 훑기는 단언합니다(10절) |
| 앱 파일 열기 실패 글꼴(18번)·git 저장소 아님 글 줄(20번) | 위치는 가운데, 글꼴 13(원본 14)·줄 높이 egui 기본(원본 20) | 위치 결함이 아니라 글자 크기 차이. `file_loading::show_failed`를 쓰면 함께 맞춰짐 |
| pattern으로 판정한 화면(15-18, 23) | `centered_and_justified` 한 줄 글은 pattern 검사로 가운데를 확인했고 화면별 하네스 측정은 하지 않음 | 화면별 하네스가 각기 달라 이번 묶음에서 만들지 않음. 해당 화면을 고칠 때 측정 |
| 미리보기 적재 중(13번) | spinner(path)는 측정 도구가 잡지 않음 | 실패·빈 화면과 같은 계산 경로라 위치는 같다고 봄 |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트에서 바이너리 파일(예: `.png`가 아닌 NUL 포함 파일)이나 너무 큰 파일 열기 | "This file cannot be opened in the editor", "It is binary or too large", [Open Externally]가 탭 줄 아래 영역의 가로·세로 가운데에 8px 간격으로, 둘째 줄은 작고 흐리게 | `editor-pane.tsx` 398-411 |
| 위 화면에서 Open Externally 누르기 | 기본 앱으로 열림(전과 같음) | 같음 |
| 읽을 권한이 없는 파일 열기 | 오류 글이 영역 가운데 | `editor-pane.tsx` 368 |
| 터미널 셸 실패(설정의 셸 경로를 없는 파일로) / 셸 종료(`exit`) | 문구와 Restart가 터미널 영역 가운데 | `terminal-session.tsx` 390-408 |
| 프로젝트 폴더를 지운 뒤 탐색기 | 경고 아이콘·문구·경로·Reopen project가 머리 아래 가운데 | `explorer-panel.tsx` 213-221 |
| 파일을 닫은 뒤 Outline 패널, 진단 없는 Problems 패널 | 아이콘과 문구가 패널 가운데, 아이콘-문구 8px | `outline-panel.tsx` 107, `problems-panel.tsx` 76 |
| 상태표시줄 영역 오류(개발 빌드 주입) | fallback 줄이 가로 가운데 | `error-boundary.tsx` 68 |
| 비디오·오디오 미리보기 | 영상·플레이어가 가운데 | `video-preview.tsx`, `audio-preview.tsx` |

## 8. 검증 명령과 결과

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13`, manifest는 각 crate의 `Cargo.toml`. 휴지통 3개 skip은 지시문 이름 그대로.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| 앱 `cargo test --quiet --lib -- file_loading preview terminal git search problems outline --test-threads=2 --skip <휴지통 3개>` | 고치기 전(앞 묶음 변경 위) | 345 passed, 0 failed (1045 filtered out) |
| UI `cargo test --quiet --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 고치기 전 | 38개 결과 줄 합계 1090 passed, 0 failed (lib 531, workbench 90) |
| UI 같은 명령 | 고친 뒤 | 1095 passed, 0 failed (lib 536 = +5 새 검사: `centered_stack` 3, explorer 1, outline 1; workbench 90 = 같은 수, `assert_fallback`에 가운데 단언 추가; 나머지 바이너리 수 같음) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고친 뒤 | 종료 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0 (`cargo fmt`가 이 lane이 쓴 파일 6개만 다시 맞춤) |
| 앱 같은 필터 | 고친 뒤 | 352 passed, 0 failed (345 + 새 7: `file_loading::tests` 2, `file_loading_layout_tests` 1, terminal 1, `preview_status` 1, spreadsheet 1, problems 1) |
| 앱 `cargo test --quiet --lib -- string_audit --test-threads=2` | 고친 뒤 | 2 passed |
| 앱 `cargo test --quiet --lib -- explorer error_boundary missing_draft --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 55 passed, 0 failed. UI 탐색기 재열기·오류 경계·`show_failed` 이웃 소비자 확인용, 고치기 전 수는 따로 재지 않음 |
| 앱 `cargo check --quiet --all-targets` | 고친 뒤 | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 종료 0 (`cargo fmt`가 이 lane이 쓴 파일 7개만 다시 맞춤) |

snippet_(worktree에 없는 node_modules를 bun으로 읽음)과 `설치된_monaco` 검사는 이 lane 변경과 무관하고 실행하지 못했습니다(메인 병합 게이트). remote-web wasm check는 원격 삭제(2026-12-14 결정)로 적용하지 않았습니다. GUI 실행은 하지 않았고 7절 실기 항목은 메인이 병합 뒤 확인합니다.

## 9. 범위 밖 수정과 사유

- `UI/button-audit.rs`(앞 묶음이 만든 검사 전용 모듈): `content_block`·`empty_state_findings` 추가. 버튼 밖 빈 상태 묶음을 재기 위함.
- `UI/tests/workbench.rs` `assert_fallback`: 오류 경계 fallback 가운데 단언 추가(기존 단언 유지). 공용 파일 규칙대로 helper 안 추가만.
- ~~`APP/application.rs`: 새 검사 모듈 `file_loading_layout_tests` 등록 3줄(`file_loading_tests` 바로 뒤).~~ 정정(리뷰 수정): 처음 diff는 `file_loading_tests` 바로 **앞**에 3줄을 넣었습니다. 04 문서 1.8절(lane이 새로 만든 실제 App 검사는 공용 `application.rs`가 아니라 자기 영역 파일 끝에 선언)에 맞춰 선언을 `APP/domains/editor.rs`의 검사 모듈 목록으로 옮겼고(`cargo fmt`가 목록을 이름순으로 맞춰 `editor_message_tests` 뒤에 놓임), `application.rs`는 이제 이 lane의 변경이 없습니다(10절).
- `APP/domains/editor.rs`: 열기 실패 분기 본문을 `file_loading::show_failed` 호출로 교체(동작은 위치·글꼴만 바뀜).
- 흔들리는 실제 App 검사 파일(fix-desktop-11 대상)에는 새 검사를 더하지 않았고, 새 실제 App 검사는 새 파일 `APP/application-file-loading-layout-tests.rs`에 두었습니다.

## 10. 리뷰 수정(2026-12-15)

버튼 묶음 QA 11절과 같은 리뷰입니다. 이 묶음에 해당하는 항목만 적습니다.

| 리뷰 항목 | 처리 | 검사 |
| --- | --- | --- |
| 9절 등록 위치 문장이 실제 diff와 다름(과대 판정) | 문장 정정. 선언을 04 문서 1.8절대로 `APP/domains/editor.rs`의 실제 App 검사 모듈 목록(`#[cfg(all(test, unix))] #[path = "../application-file-loading-layout-tests.rs"] mod file_loading_layout_tests;`)으로 옮겨 공용 `application.rs`는 변경 없음. 검사 파일의 `use super::…`를 `crate::application::…` 경로로 바꿈(모듈이 `application::domains::editor` 아래로 옮겨졌기 때문) | 앱 lib 필터 510 통과에 포함(`file_loading` 필터, 검사 경로 `application::domains::editor::file_loading_layout_tests::실제_app_바이너리_파일_탭은_…`) |
| 검색 빈·실패 글 1px, 안내 글 줄 14(2절 21·22번) | 고침. `UI/search-panel.rs`의 `paint_centered`를 `centered_message`(원본 `text-xs` 16px 줄의 galley)로 바꾸고, 결과 없음·실패는 실제 글 높이로 위끝을 계산(`px-4` 폭에서 여러 줄로 감겨도 가운데). 사이드바와 검색 편집기가 같은 코드 | `search_panel::tests::검색_안내와_결과_없음과_실패_글은_원본_search_panel처럼_본문_가로세로_가운데에_text_xs_16px_줄로_그리고_안내_아이콘과_8px_띄운다`: 수정 전 `sidebar search.noResults: … is [0.1 -1.0] off the center`, `sidebar search.failed: … [0.0 -1.0]`, `editor searchEditor.noResults: … [0.1 -1.0]`, 안내·결과 없음·실패 `text-xs lines … are not 16` 등 10건 → 통과 |
| workbench `assert_fallback`이 넘치면 가운데 단언을 통째로 건너뜀 | 넘침은 rail(`errorBoundary.sidebar`)에서만 허용(다른 영역이 넘치면 `assert_eq!`로 실패)하고, 넘칠 때도 묶음 세로 중심 = 영역 세로 중심과 `button_audit::findings`를 단언. 가로 넘침(x +4)은 6절 후보 그대로 | workbench 90 통과(rail 두 경우 세로 0 확인) |
| 파일 적재 중 spinner, 앱 파일 열기 실패 글꼴, git 저장소 아님 글 줄 | 남김(6절). 앱 파일 열기 실패와 git 패널은 실제 진입 경로를 지나는 실패 검사를 이번에 먼저 쓸 수 없었음(버튼 QA 11.2) | — |

검증 명령과 결과는 버튼 QA 11.6절(UI 1102 통과, 앱 lib 필터 510 통과, 두 crate check·clippy·fmt 종료 0)에 함께 적었습니다.
