# 설정 언어 선택 트리거의 글자와 chevron이 1px 안쪽으로 들어감

> 작성일: 2026-12-16 · lane `fix-desktop-17` button-sweep 묶음(b17-sweep-rest) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md`

## 증상

설정 Language의 언어 선택 트리거에서 선택된 언어 이름이 테두리 안 12px, chevron 가운데가 오른쪽 20px에 있었습니다. 같은 모양의 글꼴·선택 picker 트리거는 11px·19px라 두 트리거의 글자 시작이 1px 다릅니다.

## 재현

UI `settings_view::sections_view::tests::설정의_combobox_트리거는_원본_button_outline_sm_justify_between처럼_…`(수정 전): `Select a language: text left 273 instead of 272 in [[261.0 423.4] - [1243.0 455.4]]`, `Select a language: chevron center x 1223 instead of 1224`. 같은 검사에서 글꼴·선택 picker 트리거는 통과.

## 원인

`UI/settings-view.rs`의 언어 트리거가 행 간격 상수 `CONTROL_GAP`(12)을 안쪽 여백으로 썼습니다. 원본 `src/features/settings/language-picker.tsx` 39-50은 `Button variant='outline' size='sm'` + `ChevronDown`이라 `has-[>svg]:px-2.5`(10) + 테두리 1 = 11입니다(`button.tsx` 25). 같은 원본을 따르는 `UI/settings-code-view.rs` Picker는 이미 `COMBO_INSET_X`(11)와 `COMBO_ICON_GAP`(6, `gap-1.5`)을 씁니다.

## 해결

언어 트리거가 `code_view::COMBO_INSET_X`·`COMBO_ICON_GAP`(두 상수를 `pub(crate)`로)을 써 글자 시작·chevron 위치·글자 폭을 Picker와 같은 식으로 계산합니다.
