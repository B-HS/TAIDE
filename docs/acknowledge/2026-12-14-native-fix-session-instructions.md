# 2026-12-14 수정 lane 이어가기 세션의 사용자 지시와 답

## 1. 지시 원문

세션 첫 메시지(문서 위치 목록과 함께):

> "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현"

함께 붙인 문서 위치: `docs/HANDOFF.md`(현재 상태와 다음 할 일), `docs/PROCESS.md`(진행 기록), `docs/acknowledge/2026-12-13-native-review-session-instructions.md`(지시와 답 원문), `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(검토 결과), `docs/utils/2026-12-13-native-fix-lanes/plan.json`(수정 계획).

적용(메인 해석):

- `docs/HANDOFF.md` 8절의 TODO를 위에서부터 진행합니다. 2026-12-13의 중단 지시("이번회차 돌아가는거만 끝나면 멈추고")는 이 지시로 풀렸습니다.
- 메인은 분해, 지시문, 검수, 병합, 게이트, 푸시, 문서만 합니다. 구현·수정·리뷰는 Workflow 도구의 작업자가 하고 Agent 도구(서브에이전트)는 쓰지 않습니다.
- 모델 배분: 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh(lane 실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 지정). 이번 지시에는 fable이 없으므로 작업자에 fable을 쓰지 않습니다. 동시 작업자 4개 상한은 유지합니다.
- CI에서 흔들리는 앱 검사의 원인 진단과 수정(8절 1번)도 메인이 직접 하지 않고 lane(`fix-desktop-flaky`)으로 돌립니다.

## 2. 선택형 질문의 답

답을 받으면 질문 문장과 고른 답을 이 절에 그대로 적습니다.
