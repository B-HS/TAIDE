# 설정 스위치 행: 행마다 아래에 빈 간격 한 번이 더 붙음

2026-12-14, fix-desktop-5 lane visual 묶음 d5-switch-spacing.

## 대상 파일

- `native/taide-native-ui/src/settings-view.rs` `switch_lines`, `View::appearance`
- 검사: `native/taide-native-ui/src/settings-sections-view-tests.rs`

## 증상

- 설정 화면의 모든 스위치 행 다음 줄이 원본보다 부모 간격 한 번만큼 아래에 놓였습니다. 카드 안(`gap-3`)에서는 12px가 더 붙어 다음 줄이 행 아래 24px, 카드 마지막 스위치 아래는 카드 아래끝까지 33px(원본 21px)였습니다.
- 간격이 8px인 부모 안의 스위치(에이전트 hooks 묶음, 글꼴 행의 고정폭 필터)도 같은 원인으로 8px가 더 붙었습니다(hooks → IDE integration 20px, 글꼴 행 → picker 16px).
- 사용자 테마 머리는 스위치 아래 24px(원본 20px = `gap-3` 12 + `pt-2` 8)였습니다.

## 원인

- 원본 `src/features/settings/settings-section.tsx`의 `CardContent className='flex flex-col gap-3'`, `src/features/settings/switch-field.tsx`의 `label flex items-center justify-between`(행 높이 = 글자 묶음과 스위치 중 큰 것), `src/shared/ui/card.tsx` 9·41(`py-5`, `px-5`).
- native `switch_lines`는 `push_id` 안에서 행(`horizontal_top`)을 그린 뒤 누름 판정을 `ui.add_enabled_ui(enabled, |ui| ui.interact(..))`로 했습니다. `add_enabled_ui`는 `scope`라 안에서 아무것도 할당하지 않아도 빈 child를 부모에 배치합니다(벤더 `egui-input/src/ui.rs` 1624-1635 → 2207-2219 `scope_dyn`의 `advance_cursor_after_rect(child_ui.min_rect())`). 빈 child의 `min_rect`는 다음 위젯 자리(행 아래 + 간격)의 크기 0 사각형이라(`layout.rs` 401-411) `push_id`의 `min_rect`가 그 자리까지 늘고, 부모가 다시 간격을 더해 한 번이 중복됐습니다.

## 해결

- 누름 판정을 배치하지 않는 `ui.new_child(UiBuilder::new())`(비활성이면 `disable()`)에서 같은 id·같은 사각형으로 `interact` 합니다. 응답·접근성·누름 동작은 같고 배치만 사라집니다.
- `appearance`에서 스위치 뒤 `add_space(CUSTOM_THEMES_TOP_PADDING)`(8, 원본 `pt-2`)을 넣어 스위치 → 머리 20을 맞췄습니다.

## 검사

- UI `스위치_행은_원본_switch_field처럼_자기_높이만_차지해_다음_줄이_gap_3_아래에서_시작한다`: 설명 없음·설명 있음·비활성 3경우, 수정 전 다음 줄이 행 아래 24(`42.4`/`54.0`)라 실패 → 통과.
- UI `설정_section마다_스위치_행_다음_줄은_원본_card_content_gap_3_위치이고_마지막_스위치_아래는_카드_py_5와_테두리다`: 실제 설정 `Views` 전체 화면의 모든 Switch 노드에 대해 다음 줄(스위치·버튼)이 12 아래(시스템 테마 따르기는 20), 카드 마지막 스위치면 카드 아래끝이 21 아래인지 단언. 수정 전 41건 실패 → 통과.
- UI `글꼴_행의_고정폭_필터_스위치는_원본_font_picker_gap_2처럼_자기_높이만_차지해_picker를_8px_아래에_둔다`(구현 뒤 작성, 통과).
