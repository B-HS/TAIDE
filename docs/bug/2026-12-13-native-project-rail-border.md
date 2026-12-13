# 프로젝트 rail 오른쪽 경계선이 보이지 않음 (user-3)

## 증상

사용자 보고(2026-12-13, 데스크톱 native 개발 빌드, macOS 27.2, 격리 데이터): 창 왼쪽 프로젝트 폴더 목록(project rail)의 오른쪽 경계선이 없습니다. 원본은 rail과 옆 탐색기 사이에 1px 선이 있습니다.

## 재현 조건

- 프로젝트가 1개 이상 열려 rail과 slot(탐색기·편집기)이 함께 그려지는 메인 창.
- 결과: rail 오른쪽 선이 rail 밖 x = 56~57(배율 1) 또는 55.5~56.5(배율 2)에 그려지고, 그 뒤에 그려지는 탐색기 패널 배경(x = 56부터)과 slot 헤더 배경이 선을 덮습니다. 배율 1에서는 선 전체가, 배율 2(Retina)에서는 오른쪽 절반이 덮여 물리 1px만 남습니다.
- 검사로 재현: UI 하네스 `프로젝트_rail_오른쪽_경계선은_원본_border_r처럼_rail_안_마지막_1px에_app_border로_그려_옆_탐색기_배경에_덮이지_않는다`(`native/taide-native-ui/tests/workbench.rs`), 실제 App `application::project_rail_tests::실제_app_rail_오른쪽_경계선은_테마_app_border로_rail_안_마지막_1px에_남고_옆_탐색기_배경에_덮이지_않는다`(`native/taide-native-app/src/application-project-rail-tests.rs`). 수정 전 실패 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ui-layout.md` 3.1절.

## 원본

- `src/widgets/app-sidebar/app-sidebar.tsx` 153: rail `nav`의 class `bg-app-sidebar-background border-app-border ... w-14 ... border-r`. Tailwind 기본 `box-sizing: border-box`라 56px(`w-14`) 폭 안의 마지막 1px(x = 55~56)이 `app.border` 색 경계선이고, 자식 내용은 그 안쪽에 있어 선을 덮지 않습니다.
- `src/widgets/app-shell/app-shell.tsx` 192-205: rail 다음 형제 `main`이 rail 오른쪽 끝(56px)에서 시작합니다.

## 원인

- `native/taide-native-ui/src/shell.rs` `project_rail`(수정 전 1197-1202행): rail 배경 뒤 `ui.painter().vline(rect.right(), rect.y_range(), Stroke::new(BORDER_WIDTH, self.colors.border))`로 선 중심을 rail 오른쪽 끝(x = 56)에 둡니다. 1px 선은 중심 양쪽 0.5px씩 걸쳐 절반이 rail 밖입니다.
- egui 테셀레이터는 축에 평행한 선을 픽셀에 맞춥니다(`TessellationOptions::round_line_segments_to_pixels` 기본 `true`, `epaint-0.36.2/src/tessellator.rs` 1656-1667, `Stroke::round_center_to_pixel` `stroke.rs` 41-77). 배율 1에서 홀수 폭 선의 중심 56.0은 픽셀 중심 56.5로 옮겨져 선이 x = 56~57, 즉 rail 밖 전체가 됩니다. 배율 2에서는 짝수 폭이라 중심 56.0이 그대로여서 55.5~56.5입니다.
- 같은 함수를 부르는 `main_window`(수정 전 755-781행)는 rail 뒤 `body.min.x = rail.right()`로 slot을 x = 56부터 그리고, slot의 탐색기 패널은 `egui::Panel::left(..).frame(Frame::NONE.fill(self.colors.sidebar))`(`explorer_panel`, 666-673행)로 x = 56부터 배경을 칠합니다. slot 헤더(여러 slot일 때)도 같은 x에서 배경을 칠합니다. 이 배경들이 rail 선보다 나중에 그려져 rail 밖에 걸친 부분을 덮습니다.
- 색 토큰은 원본과 같습니다(`presentation.rs` `shell_colors`의 `border: color(theme, "app.border")`). 위치만 틀렸습니다.

## 언제부터

- 첫 native 체크포인트 `40057316`(2026-10-06)부터입니다. 그 커밋의 `native/taide-native-ui/src/shell.rs` 277-278행이 `vline(rect.right(), ..)`, 209행이 `body.min.x = rail.right()`, 551행이 탐색기 패널 `Frame::NONE.fill(self.colors.sidebar)`입니다(`git blame` 1197-1202행 = `40057316`).
- 검토 구간(62694902..3b5fdeef)의 회귀가 아닙니다. 그 구간에서 `shell.rs`를 바꾼 커밋(`9a10c051` clippy 정리, `bf881429` 탐색기 패널 함수 추출, `1ec9ad19`, `d0cebbd6`, `d9c41fdb`) 중 `vline(`·`hline(`·`add_sized(`·`PROJECT_RAIL_WIDTH`·`body.min.x = rail`을 더하거나 뺀 커밋은 없습니다(`git log -G`). `9a10c051`의 `shell.rs` 변경은 탭 메뉴 `if let` 합치기 1곳뿐입니다. `bf881429`는 기존 패널 코드를 `explorer_panel`로 옮겼고 배경 칠하기는 그 전부터 있었습니다.
- 기존 검사가 놓친 이유: rail 검사들은 rail 안 아이콘·메뉴·구분선만 보았고, 하네스 색이 모두 같은 `COLOR`라 경계선과 옆 배경을 구분하지 않았습니다. 선 픽셀은 "사용자 실기"로 남아 있었습니다(기능표 shell-43).

## 해결

- `project_rail`의 선 중심을 `rect.right() - BORDER_WIDTH / 2.0`으로 옮깁니다. 배율 1·2 모두 egui 픽셀 맞춤 뒤 선이 x = 55~56(rail 안 마지막 1px)을 칠해 원본 `border-r`과 같은 자리이고, x = 56부터 칠하는 옆 배경과 겹치지 않습니다. 같은 파일의 다른 경계선(탭 사이 1014행, slot 헤더 하단 1722행, 탭바 하단 2174행, 보조 창 분리선 2418행)이 이미 쓰는 `가장자리 - BORDER_WIDTH / 2.0` 방식과 같습니다.

## 검증

- UI 하네스: 위 workbench 검사(경계선 1개, 색 = 주입한 `border`, 폭 1, 세로 = 본문 전체, 배율 1·2에서 칠하는 열 = 55~56, 그 뒤 불투명 사각형이 그 열을 덮지 않음, 테셀레이터 픽셀 맞춤 옵션 켜짐).
- 실제 App: 위 실제 App 검사(`NativeApplication::new` → `eframe::App::logic`/`ui` → `NativeShell::show` → `main_window` → `project_rail`, 테마 `app.border` 색, 실제 탐색기 패널·머리 배경이 그려진 프레임에서 같은 단언).
- 실행 명령과 수는 QA 문서 4절.

## 같은 원인으로 함께 고친 다른 화면

- 없음. 같은 방식(선 중심을 영역 끝에 두고 이웃 영역이 그 뒤에 배경을 칠함)의 후보는 QA 5.1절에 적었습니다: 제목줄 하단선(`title_bar`, 1079-1083행, 원본은 `border-tab-bar-tab-border`로 색 토큰도 다름)과 상태바 상단선(714-718행). 사용자 보고 밖이고 원본 높이·색 대조가 따로 필요해 이번에는 고치지 않았습니다.

## 남은 위험

- 실제 화면의 선 픽셀은 GUI를 띄우지 않아 확인하지 못했습니다. 사용자 실기 항목(QA 6절): 배율 1 외장 모니터와 Retina에서 rail 오른쪽 1px 선이 탐색기 사이에 보이는지.
- 원격 브라우저 클라이언트도 같은 UI crate `NativeShell`을 씁니다(`native/taide-remote-web/src/web-entry.rs` 7·78행). 원격 소스는 바꾸지 않았고, 원격 rail도 같은 수정으로 원본 자리에 선을 그립니다. 원격 화면 확인은 브라우저 실기 항목입니다(QA 6절). UI crate 변경 뒤 원격 wasm check는 QA 4절.
