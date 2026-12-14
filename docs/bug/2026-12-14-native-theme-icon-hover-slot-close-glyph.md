# 테마 아이콘 버튼 hover 색과 slot 헤더 닫기 글리프

2026-12-14, fix-desktop-5 lane visual 묶음 d5-theme-hover·d5-close-glyph.

## 대상 파일

- `native/taide-native-ui/src/theme-editor.rs` `icon_button`(호출처 `theme-editor.rs` 색·문법 reset, `settings-view.rs` 테마 picker 복제·사용자 테마 복제·편집)
- `native/taide-native-ui/src/shell.rs` `close_button`
- 검사: `native/taide-native-ui/src/settings-sections-view-tests.rs`, `native/taide-native-ui/src/theme-editor-tests.rs`, `native/taide-native-ui/tests/workbench.rs`

## 증상

- 테마 아이콘 버튼(사용자 테마 행 복제·편집, 테마 picker 복제, 테마 편집기 색·문법 reset)이 hover 때도 아이콘 색이 `appSidebar.iconDefault`로 남았습니다.
- slot 헤더(slot 2개 이상) 닫기 버튼의 X가 16px 버튼 안쪽 4px를 뺀 8×8 대각선 두 개(1px, 끝이 각짐)였습니다.

## 원인

- 원본: `src/features/theme/custom-theme-list.tsx` 24-37, `src/features/settings/theme-picker.tsx` 57-63, `src/features/theme/color-token-row.tsx` 24-30, `src/features/theme/syntax-token-row.tsx` 50-57이 모두 `text-app-sidebar-icon-default hover:text-app-foreground`(lucide 아이콘은 `currentColor`)입니다. native `icon_button`은 `egui::Button::opt_image_and_text(icons.image(icon, color), None)`로 아이콘 색을 버튼을 만들기 전에 고정했습니다.
- 원본 `src/features/shell-slot/shell-slot-header.tsx` 47-56: 버튼 `size-4`, 아이콘 lucide `X className='size-3'`. lucide 기본값은 `strokeWidth 2`(24 viewBox, 12px에서 1px), `strokeLinecap round`(`node_modules/lucide-react/dist/esm/defaultAttributes.mjs`), X 경로 `M18 6 6 18`·`m6 6 12 12`(`icons/x.mjs`)라 12px 아이콘 안 3~9(6×6)에 끝이 둥근 선입니다. native는 크기(8×8)와 끝 모양이 달랐습니다. 탭 닫기는 이미 같은 lucide X 12px(`shell.rs` `paint_tab_action`, 원본 `tab-item.tsx` 75 `size-3`)였습니다.

## 해결

- `icon_button`이 쉬는 색·hover 색 쌍을 받습니다. 버튼(틀 없음, 24px)을 먼저 놓고 이번 프레임 `hovered()`로 색을 골라 아이콘(14px)을 버튼 가운데에 그립니다. 비활성 버튼은 예전처럼 비활성 Ui 칠(흐림)로 그립니다. 호출처 5곳 모두 `(muted, foreground)`(`appSidebar.iconDefault`, `app.foreground`).
- `close_button`은 native가 이미 쓰는 lucide 래스터(`lucide_icons::paint`, 탭 닫기와 같은 `x.svg`)로 12px X를 버튼 가운데에 그립니다. 색은 예전과 같은 `app.foreground`. 새 자산·의존은 없습니다.

## 검사

- `테마_복제와_편집_아이콘은_원본_icon_button처럼_쉴때_sidebar_icon_default이고_hover한_버튼만_app_foreground다`(설정 Appearance 카드의 picker 복제·목록 복제·편집 3개): 수정 전 hover한 아이콘도 `#A6ADC8`로 실패 → 통과.
- `native_theme_editor_reset_아이콘은_원본_icon_button처럼_쉴때_sidebar_icon_default이고_hover에_app_foreground다`(색 reset·문법 reset): 수정 전 hover에 `#A6ADC8`로 실패 → 통과.
- workbench `슬롯_헤더_닫기_글리프는_원본_lucide_x_size_3처럼_16px_버튼_가운데의_12px_lucide_x이고_직접_그린_선이_없다`: 수정 전 lucide 글리프 없음·직접 그린 선 2개로 실패 → 통과.
