# 새 세션 프롬프트 (2026-12-16 새벽 세션 뒤)

아래 "프롬프트" 절 전체를 새 세션의 첫 메시지로 붙여 넣습니다. 특정 모델·도구에 기대지 않게 썼고, Claude Code에서 쓸 때의 보조 설명만 따로 표시했습니다. 이전 프롬프트는 git 에 있습니다: 2026-12-13 세션 뒤의 것은 `git show 13141dd0:docs/handoff/native-completion/90-new-session-prompt.md`, 2026-12-01 의 범용 프롬프트는 `git show a6f3c010:docs/handoff/native-completion/90-new-session-prompt.md`.

## 프롬프트

```text
TAIDE 저장소(/Users/hyunseokbyun/development/TAIDE, 브랜치 to_rust_native)의 Rust-native 전환 작업을 이어서 진행해 주세요. 2026-12-16 새벽 세션이 사용자 보고 화면·동작 수정과 AI provider(Anthropic, Gemini) 추가까지 병합하고, 후속 lane 4개를 실행 도중에 사용자 지시로 정지한 상태입니다(취침, 팬 소음).

# 먼저 읽을 것 (이 순서대로)
1. docs/GUIDE.md 전체: 역할, 규칙, lane 한 번의 절차, 결과를 받아들이는 기준.
2. docs/HANDOFF.md 전체: 지금 상태(3절), 정지된 lane 과 다시 시작하는 방법(3.2절), 결정(4절), 미해결 질문(6절), 환경과 명령(7절), 다음 할 일(8절).
3. docs/PROCESS.md 의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절 가운데 2026-12-15~16 줄.
4. docs/acknowledge/2026-12-14-native-fix-session-instructions.md: 사용자 문장과 답 원문, 메인이 정한 후속 결정(7절), 정지 지시(8절).
5. docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md: AI provider 의 범위와 API 선택, 구현 결과.

# 상태 확인 (문서와 다르면 실제 파일을 믿고 문서를 고침)
- git status(깨끗해야 함), git log --oneline -8, git worktree list, git branch --list 'lane/*'
- 남아 있어야 하는 worktree: /Users/hyunseokbyun/development/TAIDE-lanes/ 아래 fix-desktop-11, fix-desktop-16, fix-desktop-17, fix-desktop-18. 각 worktree 에서 git status --short 로 미커밋 변경이 있는지 확인합니다(HANDOFF 3.2절 표의 파일 수와 대조). 정지 전 작업자의 진행분입니다.
- bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote → 619행, complete 584, partial 9, not-applicable 26
- gh run list --branch to_rust_native --limit 3 → 마지막 push 의 CI 결과. fix-desktop-18 이 병합되기 전에는 native job 이 UI workbench 4건으로 실패하는 것이 정상입니다(원인과 재현은 HANDOFF 3.2절).
- pgrep -fl taide-native-app → 사용자 확인용 앱이 떠 있으면 그대로 둡니다.

# 할 일 (docs/HANDOFF.md 8절의 순서)
1. 시작하면서 사용자에게 한 번에 모아 선택형으로 묻습니다(추천안을 첫 번째에 둠). 답을 기다리는 동안 답과 무관한 일은 진행합니다.
   - 정지된 lane 을 동시에 몇 개 돌릴지(4개까지 가능하지만 부하와 팬 소음이 큼. 추천: fix-desktop-18 먼저, 이어서 나머지)
   - HANDOFF 6절 7번: 새 명령이 필요한 단축키 후보 가운데 무엇을 넣을지
   - HANDOFF 6절 8번: 새 빌드에서 직접 확인한 결과(화면 8건, 한글 조합 중 단축키, AI provider 실제 키)
2. 정지된 lane 을 다시 시작합니다. HANDOFF 3.2절의 "다시 시작하는 방법"대로 실행 script 를 다시 만들어 새로 실행합니다. 지시문에 "다시 시작할 때" 절이 들어 있어 작업자가 worktree 의 미커밋 변경과 QA 초안을 읽고 이어서 합니다. 순서는 fix-desktop-18(CI 실패 4건) → 16(메뉴, 헤더 끌기) → 17(버튼, 안내 화면, 스크롤 막대) → 11(흔들리는 검사)을 권합니다.
3. 끝나는 lane 마다 검수 → lane 브랜치 커밋 → --no-ff 병합 → 앱·UI cargo check → 병합 게이트 → TS 검사 → 푸시 → worktree·브랜치·target 회수 → 문서 갱신. 병합할 때마다 앱을 다시 빌드해 사용자 확인용 창을 바꿔 띄웁니다(HANDOFF 7절의 명령). fix-desktop-16 병합 뒤에는 그 lane 이 돌려준 '메인이 지울 파일:' 목록의 SVG 를 git rm 합니다.
4. fix-desktop-18 병합 뒤 push 의 CI native job 결과를 확인하고, 연속 통과하면 31-B2 를 판정합니다.
5. 그 뒤는 HANDOFF 8절 6번 이후(남은 후보, 데스크톱 화면 점검, release 확인, 배치 31-B4·B7, 32, 33).

# 일하는 방식
- 메인 세션은 분해, 지시문 작성, 검수, 병합과 충돌 해결, 게이트, 푸시, 문서만 합니다. 구현·리뷰·수정은 작업자가 lane worktree 에서 합니다. 메인이 직접 하는 것은 병합, 충돌 해소, git rm, 문서, CI 실패의 진단과 재현까지입니다.
- 작업자 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 구현과 다른 모델로 합니다. 동시 작업자는 4개까지입니다.
  (Claude Code 보조 설명: 작업자는 Workflow 도구로만 실행하고 Agent 도구(서브에이전트)는 쓰지 않습니다. lane 실행 script 가 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh 를 지정합니다. 이전 실행을 잇는 resumeFromRunId 는 같은 세션에서만 되므로 정지된 lane 은 script 를 새로 실행합니다.)
- lane 하나의 절차와 명령은 HANDOFF 7절과 GUIDE 4절에 있습니다. lane 지시문은 docs/utils/2026-12-13-native-fix-lanes/<lane>.json 이고 손으로 씁니다(fix-desktop-16.json 이 최근 예).
- 게이트는 다른 lane 이 여러 개 빌드 중일 때 되도록 돌리지 않습니다. 게이트 통과 전에는 코드 변경을 푸시하지 않습니다. 문서만 바꾼 커밋은 게이트 없이 푸시합니다. 새 push 는 실행 중인 CI 를 취소하므로 CI 표본이 필요할 때는 푸시를 미룹니다.
- 공용 crate(crates/)를 고친 lane 을 병합할 때는 게이트 외에 루트 workspace 검사와 TS 검사를 돌립니다(HANDOFF 7절).
- 흔들리는 검사는 부하로 가끔 실패시키는 것만으로 원인을 확정하지 않고 순서·지연 주입으로 결정적으로 재현한 뒤 고칩니다. CI 에서만 실패하면 빌드 설정 차이(CARGO_PROFILE_DEV_DEBUG=0)부터 같은 설정으로 재현해 가릅니다.
- 원본 재현이 기준입니다. 판단이 필요하면 원본 TS(src/, src-tauri/)를 확인해 원본과 같은 안을 고르고 docs/acknowledge/ 에 적습니다. 사용자가 정한 "원본과 다름"(html 기본 열기, slot 헤더 끌기, 메뉴 아이콘 제거, ⌘O·⌘, 단축키, AI provider 추가)은 그대로 둡니다. 원본 기능을 없애거나 범위를 넓히는 일, Cargo.toml·Cargo.lock 변경, vendored fork 수정, 네트워크·도구 설치, 되돌리기 어려운 작업은 사용자에게 묻습니다.
- 사용자는 같은 종류의 어긋남 전체가 맞기를 요구합니다(정렬, 커서, 메뉴 일관성). 한 곳을 고칠 때 같은 종류의 화면을 전수 대조하는 검사로 지시합니다.

# 하지 않는 것
- --data-dir 없이 native 실행 파일을 켜지 않습니다. .env, secrets/, 키 파일을 읽거나 쓰거나 출력하지 않습니다. 실제 API key 로 Anthropic·Gemini 를 호출하지 않습니다(사용자 실기 항목, 과금).
- native 앱 창을 조작(클릭, 키 입력)하지 않습니다. 허용된 것은 격리 데이터로 앱을 띄우는 것과, 에이전트가 띄운 TAIDE 창만 창 ID 로 캡처하는 것입니다(다른 창과 전체 화면은 찍지 않음).
- #[allow]·#[expect]·#[ignore], 검사 기대값 조작, 재시도, 제한 시간 늘리기, 게이트 script·CI yml 을 검사에 맞춰 고치기로 검사기를 끄지 않습니다. 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외).
- force push, 이력 재작성, git add -A 를 쓰지 않습니다. 커밋에 AI 서명이나 트레일러를 넣지 않습니다(Conventional Commits, type 영어, 설명 한국어).
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시하거나 선택형 질문에서 정지를 고를 때만 정지합니다. 소요 시간이나 남은 양을 묻는 것은 정보 요청이므로 표로 답하고 계속 진행합니다. 사용자가 자러 간다거나 소음을 말하면 실행 중인 lane 을 지금 멈출지 선택형으로 바로 묻습니다.

# 보고
- 한국어 존댓말, 첫 줄에 답이나 다음 행동, 이모지 금지. lane 이나 차수가 끝날 때마다 무엇이 고쳐졌고 어떤 검사로 확인했는지와 남은 것을 짧게 보고합니다.
- 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 화면에서 확인하지 못한 것은 "미확인(실기)"로 적습니다.
- 멈출 때는 docs/HANDOFF.md 와 이 프롬프트 파일을 그때 상태로 다시 쓰고, 정지한 lane 의 지시문에 "다시 시작할 때" 절을 넣습니다.
```

## 이 프롬프트가 기대는 문서

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드(역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법) |
| `docs/HANDOFF.md` | 2026-12-16 새벽 스냅샷. 정지된 lane 4개의 상태와 다시 시작하는 방법(3.2절), 환경과 명령(7절), 다음 할 일(8절) |
| `docs/PROCESS.md` | 체크리스트와 진행 기록(2026-12-15~16 줄에 lane 결과, 게이트, CI, 정지 기록) |
| `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` | 2026-12-14~16 의 사용자 문장과 답, 메인이 정한 후속 결정, 정지 지시 |
| `docs/utils/2026-12-13-native-fix-lanes/<lane>.json`, `prompts/<lane>.md` | lane 지시문과 작업자 지시문 전문(정지된 lane 은 "다시 시작할 때" 절 포함) |
