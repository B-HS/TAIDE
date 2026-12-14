# Welcome: 내용이 영역 위에 붙고 제목·간격·보조 문구가 원본보다 작음

> 작성일: 2026-12-14 · lane `fix-desktop-6` welcome 묶음(user-5) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md` · 사용자 보고 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 4절

## 대상 파일

- `native/taide-native-ui/src/shell.rs` `NativeShell::welcome`·`welcome_column`·`welcome_recent_heading`, `welcome_text_xs`, `welcome_recent_row`(`RecentRowPlace`), `ShellColors::section_header`
- `native/taide-native-ui/src/presentation.rs` `shell_colors`, `ROOT_DEFAULT_COLORS`
- 검사 `native/taide-native-ui/tests/workbench.rs`, `native/taide-native-app/src/application-welcome-layout-tests.rs`

## 증상

사용자 보고: "Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아". 프로젝트 안의 Welcome 탭에서 제목 `TAIDE`, 힌트, 버튼 세 개(New Terminal은 둘째 줄), 단축키 카드가 편집 영역 위끝(탭 줄 바로 아래)부터 그려졌습니다. 제목이 작고 굵지 않았고 제목·힌트·버튼 줄 사이 간격이 거의 없었습니다.

## 재현

UI 하네스, 프로젝트 0개, 창 1100×800(본문 29~776): 제목 (358,29)-(405.6,50) 18px 보통 굵기, 힌트 53~68, 버튼 71·71·110(줄 간격 3), 카드 191~315. 원본은 열 가운데가 본문 가운데(402.5)이고 제목 24px semibold입니다. 가로 위치(358 = 550 − 192)는 원본과 같았습니다.

## 원인

- `welcome`이 열 칸에 `egui::ScrollArea::vertical()`을 바로 열고 위에서부터 그렸습니다. 원본 안쪽 열의 `my-auto`(세로 가운데)와 `py-10`(위아래 40)이 없었습니다.
- 요소 사이를 egui 기본 item spacing(세로 3)으로 두어 원본 `gap-1`(4)·`gap-6`(24)·`gap-2`(8)가 빠졌습니다.
- 제목은 `ui.heading`(egui 18px 보통), 보조 문구는 egui Small(9px)이나 본문 색으로 그렸습니다. 원본은 `text-2xl font-semibold tracking-tight`, `text-xs`, `text-app-sidebar-icon-default`, `text-panel-section-header`입니다.
- 최근 행은 `Button::frame(false)`라 egui가 안쪽 여백을 0으로 두고(벤더 `widgets/button.rs` 354-358) hover 배경도 그리지 않았습니다.

## 해결

- 영역 전체를 `ScrollArea`(`auto_shrink(false)`)로 두고 그 안에 폭 `min(384, 영역)`의 열을 가로 가운데에 놓습니다. 위 여백은 `max(40, (영역 높이 − 열 높이) / 2)`, 열 뒤에 40을 더해 낮은 영역에서는 위 40에서 시작해 끝까지 스크롤됩니다. 열 높이는 직전 패스 값을 egui 임시 메모리에 두고, 바뀐 프레임에는 `request_discard`로 같은 프레임 안에서 다시 그립니다.
- 열 안 item spacing을 0으로 두고 원본 간격(4·24·8)을 명시합니다. 버튼 줄은 `left_to_right(Align::Min).with_main_wrap(true)`에 간격 8.
- 제목 24px/32 `taide-ui-semibold` 자간 −0.6, 힌트 13px/19.5 `appSidebar.iconDefault`, 파일 안내·조회 실패 12/16 muted, 최근 머리 12/16 medium `panel.sectionHeader`(새 `ShellColors::section_header`, 없는 테마는 원본 `:root` 기본 `#a6adc8`).
- Welcome 최근 행: 여백 8·4를 내용 안에 두고, 경로 12/16, pointer가 올라오면 `appSidebar.itemHover` 모서리 6 배경(비활성 행은 반투명), root 누락 행은 `NotAllowed` 커서. 레일 메뉴 행은 그대로입니다.

## 검사

- UI `welcome_열은_두_사용처_모두_원본처럼_384px로_영역_가운데에_놓이고_좁으면_줄며_낮으면_위_40px부터_스크롤된다`(프로젝트 0개·Welcome 탭·빈 pane × 넓음·좁음·낮음): 수정 전 실패(제목 위 29, 줄 간격 3) → 통과.
- UI `welcome_제목_글꼴과_요소_사이_간격과_보조문구_최근항목_머리와_행은_원본_수치와_색으로_그린다`: 수정 전 실패(18px Proportional) → 통과.
- UI `welcome_최근_항목은_hover에_둥근_배경을_깔고_root누락_항목은_반투명_배경과_not_allowed_커서를_보인다`: 수정 전 실패(배경 없음) → 통과.
- 실제 App `실제_app_프로젝트가_없으면_welcome_열을_창_본문_가운데_384px로_그리고_폴더_열기는_고른_폴더를_연다`, `실제_app_프로젝트_안_welcome_탭은_탭_줄_바로_아래_pane_가운데에_같은_열을_그리고_파일_열기는_그_pane에_연다`(구현 뒤 작성, 통과).

## 남은 위험

- 원본은 내용이 넘칠 때 10px 브라우저 스크롤 막대가 폭을 차지해 열이 5px 왼쪽으로 가지만 native는 떠 있는 막대라 그대로입니다.
- 배율 1에서 19.5 줄 높이가 20으로 그려집니다. 배율 2 실기로 확인합니다.
- New Terminal 버튼이 둘째 줄로 가는 것은 원본과 같습니다(한 줄 합 401.9 > 384).
