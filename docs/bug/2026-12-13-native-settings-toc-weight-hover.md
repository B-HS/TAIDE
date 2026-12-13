# 설정 목차가 보통 굵기이고 hover에 배경·글자색이 바뀌지 않음 (cap-6)

## 증상

설정 목차 항목이 원본보다 가늘고(원본 `font-medium`), 마우스를 올려도 배경과 글자색이 그대로입니다. 활성 항목은 hover 중에도 활성 배경 그대로입니다.

## 원본

- `src/features/settings/settings-toc.tsx` 26-27: `text-app-sidebar-icon-default hover:bg-app-sidebar-item-hover hover:text-app-foreground rounded-md px-3 py-1.5 text-left text-xs font-medium transition-colors`, 활성 `bg-app-sidebar-item-active text-app-foreground`.
- Tailwind v4(4.3.3) `hover:` 유틸리티는 `:hover` 의사 클래스 때문에 명시도가 활성 배경 클래스보다 높아, 활성 항목도 hover 동안 `itemHover` 배경입니다.

## 원인

- `native/taide-native-ui/src/settings-view.rs` 목차 버튼(수정 전 950-963행)이 보통 굵기 `RichText`, `.fill(선택이면 itemActive, 아니면 투명)`과 고정 글자색으로 만들어져 모든 상태가 같았습니다.

## 언제부터

- `40057316`부터. user-4 수정(fix-desktop-ui layout) 때 남은 차이로 기록되어 있었습니다(그 QA 5.3절).

## 해결

- 목차 버튼을 `leading_row_button`(user-4 배치 그대로)으로 만들고, 버튼을 만들기 전에 이번 프레임 hover(`ui.rect_contains_pointer(ui.max_rect())`)를 넘깁니다. 배경 = hover면 `appSidebar.itemHover`, 아니면 활성 `itemActive`/투명. 글자 = hover 또는 활성이면 `app.foreground`, 아니면 `appSidebar.iconDefault`. 글꼴 = `font_families::medium`.
- `transition-colors`는 넣지 않았습니다(QA 2.6·6절).

## 검증

- UI 하네스 `목차_항목은_원본_font_medium이고_hover에_item_hover_배경과_foreground_글자를_보이며_활성_항목도_hover_배경이_이긴다`(14항목 평소, 비활성·활성 hover, medium family 등록 뒤 family 단언), 실제 App `실제_목차_항목은_원본_font_medium이고_hover에_테마_item_hover_배경과_foreground_글자를_보인다`. 수정 전 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-visual.md` 3.4절.

## 남은 위험

- 실제 굵기 픽셀은 사용자 실기(QA 8절). 앱이 medium face를 찾지 못한 환경에서는 `font_families::medium`이 기본 비례 글꼴로 돌아갑니다(기존 동작).
