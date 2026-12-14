# 탐색기 머리: 프로젝트 이름이 칸 가운데에 놓이고 글꼴·하단선이 원본과 다름

> 작성일: 2026-12-14 · lane `fix-desktop-3` visual 묶음(cap-2) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-visual.md` · 앞선 원인 기록 `docs/bug/2026-12-13-native-add-sized-centered-text.md`

## 대상 파일

- `native/taide-native-ui/src/explorer.rs` `Explorer::header`, `Appearance`
- 검사 `native/taide-native-ui/src/explorer-tests.rs`, `native/taide-native-app/src/application-project-rail-tests.rs`

## 증상

원본 `explorer-panel.tsx` 203-206(`flex h-8 … border-b px-2`, 제목 `truncate text-xs font-medium tracking-wide uppercase`, 선 `border-tab-bar-tab-border`)과 달리:

- 이름이 제목 칸(탐색기 폭 − 16 − 도구 막대 − 4)의 가운데에 그려져, 짧은 이름일수록 오른쪽에서 시작했습니다(320px 탐색기에서 `ALPHA` 88.7, 원본 8).
- 굵기 보통, 글자 간격 0(원본 500, 0.025em).
- 하단선 중심이 머리 아래끝이라 배율 1에서 머리 밖 첫 행 안(32~33)에 그려지고, 색이 `app.border`(원본 `tabBar.tabBorder`, 테마에 따라 다름).

## 원인

- `ui.add_sized(vec2(caption_width, 32), Label…truncate())`: `add_sized`가 `Layout::centered_and_justified`로 넣어 라벨이 칸 가운데에 놓입니다(fix-desktop-2 2.2절).
- 하단선은 `line_segment([left_bottom, right_bottom])`과 visuals 선 색.
- 이력: 현재 줄은 `598f4ce9`(2026-12-04, 탐색기 트리 위젯을 UI crate로 이동)로 옮겨 온 것이고, 배치 자체는 그 전부터입니다.

## 해결

- 제목: `crate::theme_editor::leading_label`(왼쪽→오른쪽·세로 가운데·`truncate`)에 `RichText::size(12).family(font_families::medium(ui)).extra_letter_spacing(12 × 0.025)`.
- 하단선: `hline(x_range, bottom − 0.5)`, 색 `Appearance::header_border`(`tabBar.tabBorder`). 아이콘 없는 `Explorer::show`(앱 검사 전용 경로)는 예전처럼 visuals 선 색.

## 검사

- UI `탐색기_머리_제목은_원본_px_2_font_medium_tracking_wide처럼_패널_왼쪽_8px에서_시작하고_하단선은_h_8_안_마지막_1px에_tab_border로_그린다`(짧은·긴 이름, `catppuccin-mocha`로 두 선 색 구분): 수정 전 제목 88.7·9.5 시작, Proportional, 간격 0, 선 32~33/31.5~32.5와 visuals 색으로 실패 → 통과.
- 실제 App `실제_app_탐색기_머리_제목은_…_하단선은_테마_tab_border로_머리_안_마지막_1px에_남는다`: 제목 왼쪽 = rail 56 + 8, medium face 등록·사용, 간격 0.3, 색 `app.foreground`, 하단선 배율 1·2 모두 머리 안 마지막 1px·`tabBar.tabBorder`(구현 뒤 작성).

## 남은 것

- 보기 전환 줄과 머리 사이 3px 틈(`symbol-sidebar.rs` 237 배치 뒤 item spacing)과 전환 줄 하단선 위치는 다른 원인이라 이번에 고치지 않았습니다(QA 7절).
