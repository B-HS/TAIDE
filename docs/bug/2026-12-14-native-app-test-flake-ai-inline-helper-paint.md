# AI 인라인 응답 대기 helper가 상태를 확인한 뒤 그리지 않아 화면 단언이 흔들린다

- 날짜: 2026-12-14
- 대상 검사: `editor_completion::consumer_tests::native_ai_inline은_선택후보만_열려도_공급자를_요청하고_확장해_표시한다`(flaky-ai-inline), 같은 helper를 쓰는 `native_ai_inline은_설정된_문맥과_ghost를_보내고_tab수락과_undo를_연결한다`
- 처음 관찰: 로컬 저우선순위 실행 `ci-repro-1213/slow-full-1.log`의 `src/editor-completion-consumer-tests.rs:431` `assertion failed: fixture.painted.iter().any(|text| text.contains(".extra"))`. 앞 묶음 부하 실행 1(16-thread)에서는 두 검사 모두 실패(869행 `contains("완성")` 포함).
- 분류: 검사 결함(제품 동작은 바뀌지 않음)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md`

## 증상

AI 응답을 보낸 뒤 helper `ai_respond`가 돌아온 시점의 `fixture.painted`(마지막 프레임이 그린 글자)에 AI 제안 글자가 없었습니다. 부하가 없으면 통과했습니다.

## 원인

- 제품 경로: AI 응답은 runtime 작업이 `oneshot`으로 보내고(`editor-ai-completion.rs` `request`의 `spawn_transient`), 다음 프레임의 `State::poll`(`try_recv`)이 꺼내 `entry.text`에 담은 뒤 그 프레임과 이후 프레임이 그립니다. 응답이 도착하면 `request_repaint`를 부르므로 실제 앱은 다음 프레임에 그립니다.
- 검사 helper(`editor-completion-consumer-tests.rs` `ai_respond`)는 "프레임 한 번 → `inline.poll`이 비어 있지 않으면 끝"을 반복했습니다. 응답이 그 프레임의 `poll` 뒤, helper의 `poll` 앞에 도착하면 helper의 `poll`이 응답을 꺼내 상태는 준비됐지만, `painted`는 응답 전에 그린 프레임의 것입니다. 부하가 크면 runtime 작업이 늦게 돌아 이 순서가 됩니다.
- 앞 단계 신호(상태 준비)를 기다리고 그 다음 단계(그려진 결과)를 단언하는 모양입니다(lane 지시의 후보 d).

## 재현(결정적)

임시 검사에서 응답을 보내기 전에 한 프레임을 그리고, 응답을 보낸 뒤 프레임 없이 `poll`만 반복해 상태가 준비될 때까지 기다리면(helper가 부하에서 지나는 순서를 강제) 매번 `assertion failed: fixture.painted.iter().any(|text| text.contains(".extra"))`로 실패했습니다. 같은 순서 뒤에 프레임 하나를 더 그리면 통과했습니다. 임시 검사는 기록 뒤 지웠습니다.

## 해결

`ai_respond`는 매 반복에서 먼저 `poll`로 준비 여부를 보고, 그 다음 프레임을 그린 뒤, 준비됐던 반복이면 끝냅니다. 그래서 helper가 돌아올 때 마지막 프레임은 항상 상태가 준비된 뒤에 그린 프레임입니다. 응답 순서와 무관하게 같은 결과가 됩니다.

## 남은 위험

- 이 helper를 쓰는 검사는 돌아온 뒤 프레임을 하나 더 거친 상태를 봅니다. consumer 검사 61개가 모두 통과해 그 프레임이 다른 단언을 바꾸지 않음을 확인했습니다.
