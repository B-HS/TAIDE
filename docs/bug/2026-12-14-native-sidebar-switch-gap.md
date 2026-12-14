# 사이드바 보기 전환 줄: 다음 본문이 3px 아래에서 시작하고 하단선이 경계 중심에 그려짐

2026-12-14, fix-desktop-5 lane visual 묶음 d5-sidebar-gap.

## 대상 파일

- `native/taide-native-ui/src/symbol-sidebar.rs` `Sidebar::switch`
- 검사: `native/taide-native-ui/src/symbol-sidebar-tests.rs`, `native/taide-native-app/src/application-explorer-views-tests.rs`

## 증상

- 탐색기 사이드바의 보기 전환 줄(Files·Search·Git·Outline, 36px) 아래에서 Files 머리(프로젝트 이름 행)·Search 패널·Git 패널·Outline이 모두 3px 아래에서 시작했습니다(전환 줄 0~36, 본문 39~).
- 전환 줄 하단선이 줄 아래끝을 중심으로 그려져 배율 1에서 36~37(줄 밖, 3px 틈 안), 배율 2에서 35.5~36.5였습니다.

## 원인

- 원본 `src/widgets/explorer/explorer-panel.tsx` 176-261: 패널은 `flex flex-col`(gap 없음)이고 전환 줄은 `h-9 border-b border-tab-bar-tab-border`(border-box라 선은 36px 안 마지막 1px), 그 바로 아래가 Files 머리(`h-8`) 또는 `min-h-0 flex-1` 본문(Search·Git·Outline)입니다.
- native는 `ui.allocate_exact_size(.., 36)`로 줄을 잡는데, egui는 할당 뒤 커서를 `item_spacing.y`(기본 3)만큼 더 내립니다(벤더 `egui-input/src/ui.rs` 1243-1250 `allocate_space_impl` → `advance_after_rects(.., item_spacing)`). 그래서 다음 위젯이 39에서 시작했습니다.
- 하단선은 `hline(x, rect.bottom(), 1px)`이라 선 중심이 경계에 놓였습니다.

## 해결

- 전환 줄을 할당하는 순간만 `item_spacing.y`를 0으로 두고 곧바로 되돌립니다. 그 뒤 보기들의 안쪽 간격은 바뀌지 않습니다.
- 하단선 중심을 `rect.bottom() - 0.5`로 옮겨 줄 안 마지막 1px(35~36)에 그립니다. 색은 원래대로 `tabBar.tabBorder`.

## 검사

- UI `symbol_sidebar::tests::보기_전환_줄은_원본_h_9_border_b처럼_다음_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다`: 수정 전 `body [[0.0 39.0] - [300.0 71.0]]`, 선 배율 1 `36~37`·배율 2 `35.5~36.5`로 실패 → 수정 뒤 통과.
- 앱 `application::explorer_views_tests::실제_app_사이드바_보기_전환_줄은_원본_h_9_border_b처럼_파일_검색_git_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다`: 실제 App에서 Files 머리 위끝(`explorer.newFile` 도구 버튼 가운데 − 16), Search·Git 보기의 `panel.background` 본문 위끝이 전환 줄 아래끝과 같고, 하단선이 배율 1·2 모두 줄 안 마지막 1px인지 단언(구현 뒤 작성, 통과).
