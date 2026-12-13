# 제목줄 하단선과 상태바 상단선이 이웃 배경에 덮이고 제목선 색이 다름 (cap-3, cap-4)

## 증상

- 제목줄 하단선: 원본은 제목줄(28px) 아래 1px `tabBar.tabBorder` 선 뒤에 본문이 시작합니다. native는 선 중심을 y = 28에 두고 본문을 y = 28부터 그려, 배율 1에서는 선 전체가, Retina(배율 2)에서는 아래 절반이 rail·탐색기·탭바 배경에 덮였습니다. 색도 `app.border`였습니다.
- 상태바 상단선: Retina에서 위 절반이 상태바 영역 clip에 잘리고 본문 배경에 덮여 물리 1px만 남았습니다.

## 재현 조건

- macOS 메인 창(제목줄 있음), 프로젝트 1개 이상. 상태바는 zen 숨김이 아닐 때.
- 검사로 재현: UI 하네스 `제목줄_하단선은_원본_border_b처럼_28px_제목_아래_1px에_tab_bar_tab_border로_그리고_본문은_그_아래에서_시작해_선을_덮지_않는다`, `상태바_상단선은_원본_h_6_border_t처럼_상태바_안_첫_1px에_app_border로_그려_배율_2에서도_본문_배경에_덮이지_않는다`(`native/taide-native-ui/tests/workbench.rs`). 수정 전 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-visual.md` 3.1절.

## 원본

- `src/widgets/app-shell/app-shell.tsx` 178-181: `{IS_MAC && (<div className='border-tab-bar-tab-border shrink-0 border-b'><TitleBarContent/></div>)}`, `src/features/window/title-bar.tsx` 19 `h-7`. 제목 영역 = 28 + 1px 선, 본문은 y = 29부터. zen에서도 그립니다.
- `src/features/window/status-bar.tsx` 97: `bg-app-sidebar-background border-app-border … h-6 … border-t`. border-box라 24px 안 첫 1px이 `app.border` 선.

## 원인

- `native/taide-native-ui/src/shell.rs` `title_bar`(수정 전 1075-1083행): 제목 영역 `TITLE_HEIGHT` 28, `hline(title.x_range(), title.bottom(), Stroke::new(BORDER_WIDTH, self.colors.border))`, 본문 = `title.bottom()`부터.
- 상태바(수정 전 714-718행): `hline(status.x_range(), status.top(), …)`.
- egui 테셀레이터는 축 평행선을 픽셀에 맞춥니다(`TessellationOptions::round_line_segments_to_pixels`, `Stroke::round_center_to_pixel`). 선 중심이 영역 경계라 배율에 따라 절반 또는 전체가 영역 밖이 되고, 나중에 칠하는 이웃 배경이 덮습니다. user-3(rail 경계선, `docs/bug/2026-12-13-native-project-rail-border.md`)과 같은 배치 방식입니다.

## 언제부터

- `40057316`(2026-10-06)부터(`git log -S "title.bottom(),"`, `-S "status.top(),"`). 검토 구간 회귀 아님.

## 해결

- 제목: `TITLE_BAR_CONTENT_HEIGHT` 28, `TITLE_HEIGHT` = 28 + `BORDER_WIDTH`(본문 시작 29), 선 중심 `title.bottom() + BORDER_WIDTH / 2.0`, 색 `self.colors.tab_border`. 제목 글자·드래그 영역은 28px 안 그대로입니다.
- 상태바: 선 중심 `status.top() + BORDER_WIDTH / 2.0`.
- 기존 검사 `탭바_하단선은_layout의_포커스_pane만_focus_border로_그린다`의 zen 단언을 본문 가로선으로 한정하고 제목선이 zen에서도 남는다는 단언을 더했습니다(QA 4.2).

## 검증

- UI 하네스 위 두 검사(배율 1·2에서 칠하는 행 = 28~29 / 776~777, clip 반영, 뒤에 칠하는 불투명 사각형이 그 행을 덮지 않음, 색·폭, 제목 글자 세로 가운데 14).
- 실제 App `application::project_rail_tests::실제_app_제목줄_하단선은_테마_tab_border로_28px_아래_1px에_남고_상태바_상단선은_상태바_안_첫_1px에_남아_덮이지_않는다`.
- 앱 검사 중 `TITLE_HEIGHT`를 쓰는 파일 전부를 묶은 필터(QA 5절)로 본문 1px 감소 영향을 확인했습니다.

## 남은 위험

- 실제 픽셀은 사용자 실기(QA 8절). 원격은 제목줄이 없어(`has_title_bar: false`) 제목선 변경이 해당 없습니다. 상태바 선은 원격도 같은 코드입니다.
