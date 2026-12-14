# 설정 화면에서 비동기 상태가 도착한 프레임의 누름이 버려진다 (AI 프롬프트 연필, AI 토큰 입력칸, 테마 헤더 버튼)

- 날짜: 2026-12-14
- 분류: 제품 결함(느린 기기나 응답이 늦을 때 사용자도 겪는 경합)
- 같은 원인의 앞 기록: `docs/bug/2026-12-14-native-app-test-flake-plugin-list-widget-id.md`(Plugins section)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-5-settings.md` 2절

## 증상

다음 세 곳에서, 비동기 응답이 도착한 바로 그 프레임에 누른 것이 아무 일도 하지 않습니다.

| 위치 | 도착하는 상태 | 버려지는 누름 |
| --- | --- | --- |
| AI section | 선택 provider의 모델 목록(목록·빈 목록·오류) | 프롬프트 3행의 연필(편집) 버튼 |
| AI section 토큰 행 | 토큰 저장 상태(저장됨이면 해제 버튼이 생김) | 토큰 입력칸 누름과 초점(입력하던 글자도 이후 들어가지 않음) |
| Appearance section | 테마 목록(목록·실패) | 사용자 테마 헤더의 "새로 만들기"·"폴더 열기" |

## 원인

egui는 누름을 직전 프레임의 위젯 사각형으로 hit test하고, 이번 프레임에서 같은 id로 다시 만들어진 위젯에 `clicked`를 줍니다(`native/vendor/egui-input/src/interaction.rs` 158~187행). 자동 id와 자식 `Ui`의 `unique_id`는 부모 카운터에서 나오므로(`ui.rs` 251~262행 `new_child`, 1268~1279행 `advance_cursor_after_rect`), 앞쪽 위젯이 상태마다 다른 개수의 자동 id를 쓰면 뒤쪽 자동 id 위젯의 id가 바뀝니다.

- AI 모델 칸: 조회 중·미설정 0개, 오류·빈 목록 `small` 1개, 목록 `option_row`(`push_id`) 1개. 조회 중 → 도착에서 0 → 1.
- 토큰 행: 오른쪽부터 그리는 줄에서 저장 상태일 때만 해제 버튼을 먼저 그려 저장 버튼과 입력칸의 자동 id가 밀림.
- 테마 grid: 조회 중 `label` 1개, 실패 0개, 목록이면 비어 있지 않은 그룹 수(builtin 목록에서 2개)만큼 `scope`.

원본(React)은 조건부 자식이 제 자리를 지키므로 뒤 형제 DOM이 그대로이고 같은 순간의 누름도 받습니다(`src/widgets/settings-view/settings-ai-section.tsx` 97~130, `src/features/settings/ai-provider-token-row.tsx` 42~57, `src/widgets/settings-view/settings-appearance-section.tsx` 40~75).

## 해결

- AI 모델 칸과 테마 grid는 상태와 무관하게 같은 수의 자동 id를 쓰게 했습니다. 아무것도 그리지 않는 상태는 `ui.skip_ahead_auto_ids`로 자리를 채우고(배치 변화 없음), 테마 grid는 그룹 3칸이 각각 `scope` 1개 또는 건너뛰기 1개입니다.
- 토큰 입력칸은 `TextEdit::id_salt(placeholder)`로 고정 id를 줍니다. 저장·해제 버튼은 원본처럼 자리가 바뀌는 버튼이라 그대로 둡니다(그 자리를 누르면 브라우저도 새로 그 자리에 온 버튼을 누름).

## 재현(결정적)

UI 검사 `ai_프롬프트_연필은_모델_목록이_도착한_프레임의_누름도_받는다`, `ai_토큰_입력은_저장_상태가_도착한_프레임의_누름도_받는다`는 고치기 전에 실패했습니다(`left: None`, `left: ""`). 테마 검사 `테마_만들기_버튼은_테마_목록이_도착한_프레임의_누름도_받는다`는 고치기 전 실행의 단언이 잘못돼 있어(`output.open`은 같은 프레임에 `take`됨) 고치기 전 실패를 올바른 단언으로는 확인하지 못했습니다(QA 2.4절). 리뷰 반영(같은 날): 이 검사에 "만들기 버튼의 egui id가 조회중 프레임과 도착 프레임에서 같다" 단언을 더했습니다(지운 임시 진단을 남는 단언으로 바꾼 것). 이 단언도 고치기 전 실행은 보지 못했으므로 테마 grid의 수정 증거는 코드로 센 소비 수(조회중 1, 목록 2)까지이고, 메인이 병합 전 `505ca224`의 `settings-view.rs`로 이 검사를 1회 실행해 실패를 보면 확정됩니다(QA 8·10절).
