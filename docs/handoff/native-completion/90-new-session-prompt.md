# 새 세션 프롬프트 (2026-12-13 세션 뒤)

아래 "프롬프트" 절 전체를 새 세션의 첫 메시지로 붙여 넣습니다. 특정 모델·도구에 기대지 않게 썼고, Claude Code에서 쓸 때의 보조 설명만 따로 표시했습니다. 2026-12-01에 쓴 범용 프롬프트는 `git show a6f3c010:docs/handoff/native-completion/90-new-session-prompt.md`로 봅니다.

## 프롬프트

```text
TAIDE 저장소(/Users/hyunseokbyun/development/TAIDE, 브랜치 to_rust_native)의 "저가 모델 구간 검토 결함 수정" 작업을 이어서 진행해 주세요. 2026-12-13 세션이 수정 lane 2차까지 병합하고 멈춘 상태입니다.

# 먼저 읽을 것 (이 순서대로)
1. docs/GUIDE.md 전체: 역할, 규칙, lane 한 번의 절차, 결과를 받아들이는 기준.
2. docs/HANDOFF.md 전체: 지금 상태, 결정, 미해결 질문, 환경, 다음 할 일(8절).
3. docs/PROCESS.md 의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절.
4. docs/acknowledge/2026-12-13-native-review-session-instructions.md: 사용자 문장과 답 원문.

# 상태 확인 (문서와 다르면 실제 파일을 믿고 문서를 고침)
- git status(깨끗해야 함), git log --oneline -8, git worktree list, git branch --list 'lane/*'
- bun docs/utils/2026-12-13-native-fix-lane-plan.ts → "findings 187 in 9 lanes"
- gh run list --branch to_rust_native --limit 3 → 마지막 push 의 CI 결과

# 할 일 (docs/HANDOFF.md 8절의 순서)
1. 재시도를 없앤 게이트에서 CI native job 이 실패한 앱 검사 3건의 원인을 찾아 고칩니다. 로컬 재현 명령과 실패 메시지는 HANDOFF 8절 1번에 있습니다. 재시도, 제한 시간 늘리기, 단언 삭제로 덮지 않습니다.
2. 3차 수정 lane 3개(rw-fix-shell, rw-fix-git, rw-fix-preview-entry)를 동시에 실행합니다. 배정과 결정은 docs/utils/2026-12-13-native-fix-lanes/plan.json 에 있고, 지시문은 HANDOFF 7절의 명령으로 기준 커밋만 넣어 생성합니다.
3. 계획에 없는 나머지 항목(HANDOFF 8절 3번 목록)을 새 lane 지시문으로 써서 실행합니다.
4. 4차 rw-fix-closing(remote-web clippy·fmt 를 게이트에 편입)을 실행합니다.
5. 브라우저 자동 실기: 원격 자산과 앱을 다시 빌드해 격리 데이터로 띄우고, 사용자에게 앱 설정에서 원격 접속을 켜고 접속 링크를 발급해 붙여 달라고 요청한 뒤, 브라우저 자동화로 docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md 와 각 수정 lane QA 문서의 실기 항목을 실행합니다.
6. 데스크톱 화면 점검, release job 실제 실행 확인 등 HANDOFF 8절 6번 이후.
시작할 때 HANDOFF 6절의 미해결 질문 가운데 1~4번과 7번을 한 번에 모아 선택형으로 물어 주세요(추천안을 첫 번째에 둠). 답을 기다리는 동안 답과 무관한 일은 계속 진행합니다.

# 일하는 방식
- 메인 세션은 분해, 지시문 작성, 검수, 병합과 충돌 해결, 게이트, 푸시, 문서만 합니다. 구현·리뷰·수정은 작업자가 lane worktree 에서 합니다.
- 작업자 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 구현과 다른 모델로 합니다. 동시 작업자는 4개까지입니다.
  (Claude Code 보조 설명: 작업자는 Workflow 도구로만 실행하고 Agent 도구(서브에이전트)는 쓰지 않습니다. lane 실행 script 가 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh 를 지정합니다. 읽기 전용 검토를 새로 돌릴 때는 fable·opus·sonnet 을 난도에 맞게 나누고 반증 검증은 탐색과 다른 모델로 합니다.)
- lane 하나의 절차: worktree 생성 → 지시문 생성 → 기록 커밋 → 실행 → 결과 요약과 기계 확인 → lane 브랜치 커밋 → --no-ff 병합 → 병합 게이트 → 푸시 → worktree·브랜치·target 회수 → 문서 갱신. 명령은 HANDOFF 7절과 GUIDE 4절에 있습니다.
- 게이트는 다른 lane 이 여러 개 빌드 중일 때 돌리지 않습니다. 게이트 통과 전에는 코드 변경을 푸시하지 않습니다. 문서만 바꾼 커밋은 게이트 없이 푸시합니다.
- 검사 원칙(이전 검사가 결함을 못 잡은 이유): 서버가 실제로 만드는 형태의 입력을 쓰고, 클라이언트 인자는 서버 DTO 로 역직렬화되는지 확인하고, 진입 경로를 지나는 검사를 씁니다. docs/utils/2026-12-13-native-fix-lanes/fix-common-note.md 가 정본입니다.
- 원본 재현이 기준입니다. 새 기능·새 디자인을 만들지 않고, 판단이 필요하면 원본 TS(src/, src-tauri/)를 확인해 원본과 같은 안을 고르고 docs/acknowledge/ 에 결정 1건당 파일 1개로 적습니다. 원본 기능을 없애거나 범위를 넓히는 일, Cargo.toml·Cargo.lock 변경, vendored fork 수정, 네트워크·도구 설치, 되돌리기 어려운 작업은 사용자에게 묻습니다.

# 하지 않는 것
- --data-dir 없이 native 실행 파일을 켜지 않습니다. .env, secrets/, 키 파일을 읽거나 쓰거나 출력하지 않습니다.
- native 앱 창을 조작(클릭, 키 입력)하지 않습니다. 허용된 것은 격리 데이터로 앱을 띄우는 것과, 에이전트가 띄운 TAIDE 창만 창 ID 로 캡처하는 것입니다(다른 창과 전체 화면은 찍지 않음).
- #[allow]·#[expect]·#[ignore], 검사 기대값 조작, 재시도, 제한 시간 늘리기로 검사기를 끄지 않습니다. 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외).
- force push, 이력 재작성, git add -A 를 쓰지 않습니다. 커밋에 AI 서명이나 트레일러를 넣지 않습니다(Conventional Commits, type 영어, 설명 한국어).
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시할 때만 정지합니다. 소요 시간이나 남은 양을 묻는 것은 정보 요청이므로 표로 답하고 계속 진행합니다.

# 보고
- 한국어 존댓말, 첫 줄에 답이나 다음 행동, 이모지 금지. lane 이나 차수가 끝날 때마다 무엇이 고쳐졌고 어떤 검사로 확인했는지와 남은 것을 짧게 보고합니다.
- 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 브라우저에서 확인하지 못한 것은 "미확인(실기)"로 적습니다.
- 멈출 때는 docs/HANDOFF.md 와 이 프롬프트 파일을 그때 상태로 다시 씁니다.
```
