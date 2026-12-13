# 2026-12-13 저가 모델 구간 검토 세션의 사용자 지시와 답

## 1. 지시 원문

> "현재 구현은 해놨는데 싼모델로해서 정확히 구현되었는지는 모르겠네 모든 기능들과 구현된 것들을 다 검토하고 테스트또한 너가 자동으로 다 해봐 workflow는 fable, opus, sonnet을 사용하여 적절하게 분배해서 사용하고 subagent는 사용하지않도록해"

적용(메인 해석):

- 검토 범위는 2026-12-04 모델 전환(`docs/acknowledge/2026-12-04-native-model-selection.md`) 뒤의 구간 `62694902..3b5fdeef`입니다. clippy-native, followups-5, gate-b4, 원격 클라이언트 lane 9개와 gap 배치, CI·release 변경이 들어갑니다. 그 앞 구간은 opus 구현·sonnet 리뷰와 31-B1 재감사를 거쳤으므로 다시 보지 않습니다.
- 병렬 분업은 Workflow 도구로만 하고 Agent 도구(서브에이전트)는 쓰지 않습니다.
- 이 세션의 workflow 모델 배분: 가장 어려운 판단(클라이언트-서버 명령 계약, LSP·AI 상태 기계, 진입점 보안)은 fable·high, 영역별 깊은 검토와 구현·수정은 opus·xhigh, 기계적인 전수 대조(이동 코드, clippy 동등성, 검사 품질, CI)와 구현 리뷰는 sonnet·xhigh. 반증 검증은 탐색과 다른 모델이 합니다. 2026-11-30 정책의 "작업자에 Fable을 쓰지 않음"은 이 지시로 이번 세션에서 바뀝니다. 동시 작업자 4개 상한은 유지합니다.

## 2. 선택형 질문의 답 (2026-12-13)

| 질문 | 답 |
| --- | --- |
| 검토에서 다른 모델의 반증 검증까지 통과한 결함이 나오면 이어서 고칠까 | "확인된 결함 모두 수정": confirmed 결함을 opus·xhigh 구현 → sonnet·xhigh 리뷰 workflow로 고치고, 병합 게이트 통과 뒤 커밋·푸시. 설계 결정이 필요한 것만 따로 묻습니다 |
| 원격 브라우저 클라이언트와 native 앱을 에이전트가 직접 띄워 자동 실기까지 할까 | "격리 데이터로 자동 실기": `start.sh`의 격리 데이터 폴더(`/private/tmp/taide-checksheet`)로 native 앱을 띄우고 원격 접속을 켠 뒤 Chrome 자동화로 체크리스트(`docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md`)를 가능한 만큼 실행. 실제 사용자 데이터와 Keychain은 쓰지 않습니다 |

| (같은 날 뒤) 컴퓨터 사용(화면 조작) 켜기 | 거절. 이 세션에서 에이전트는 native 앱 창을 조작하지 않습니다. 원격 접속 켜기와 링크 발급 같은 화면 조작은 사용자가 합니다 |
| "TAIDE 창만 `screencapture`로 찍어서 보는 것(입력 조작 없음, 다른 창은 찍지 않음)을 허용하시겠습니까?" | "ㅇㅇ": 에이전트가 띄운 TAIDE 창을 창 ID로만 캡처(`screencapture -x -o -l <CGWindowID>`)해 화면 버그를 확인합니다. 전체 화면이나 다른 앱 창은 찍지 않고, 캡처 파일은 세션 임시 폴더에만 둡니다 |

| "성능 게이트의 스크롤 기준(p95 16.7ms): … 프레임 작업 시간으로 바꾸는 안을 추천합니다. 다른 안은 측정 화면을 120Hz로 고정하거나, 놓친 프레임 비율로 판정하는 것입니다." | "1 추천방향으로": scroll frame 지표를 프레임 작업 시간으로 바꾸고 기준 16.7ms는 유지(`docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 2번 갱신 줄) |
| "`release.yml`의 native 서명·공증 job: … 지금처럼 태그 release에 포함해 둘지, 실기 뒤로 미룰지" | "2. release 포함해서 돌아": native job을 태그 release에 그대로 둠(`docs/acknowledge/2026-12-03-native-release-bundle.md` 갱신 줄) |

## 3. 중단 지시 (2026-12-13 19:50경)

> "이번회차 돌아가는거만 끝나면 멈추고 clear후 다음세션용으로 쓸 프롬프트 적어놔"

적용: 그 시점에 실행 중이던 lane 4개(`rw-fix-editor`, `rw-fix-explorer`, `rw-fix-terminal`, `fix-desktop-2`)까지만 끝내고(검수, 병합, 게이트, 푸시, 회수) 3차·4차 lane은 시작하지 않습니다. 멈추기 전에 `docs/HANDOFF.md`를 지금 상태로 다시 쓰고, 새 세션에 그대로 붙여 넣을 프롬프트를 `docs/handoff/native-completion/90-new-session-prompt.md`에 적습니다.

자동 실기에 대한 답(표의 둘째 행)은 2026-12-01 결정 "실기는 사용자가 직접, 에이전트는 GUI를 띄우지 않음"(`docs/acknowledge/2026-12-01-native-user-decisions.md`)을 이번 세션의 자동 실기 범위에서 바꿉니다. `--data-dir` 없이 실행하지 않는 규칙은 그대로입니다.
