# 새 세션 프롬프트 (2026-12-22 아침 세션 뒤)

아래 "프롬프트" 절 전체를 새 세션의 첫 메시지로 붙여 넣습니다. 특정 모델·도구에 기대지 않게 썼고, Claude Code에서 쓸 때의 보조 설명만 따로 표시했습니다. 이전 프롬프트는 git 에 있습니다: 2026-12-17 새벽 세션 뒤의 것은 `git show bca1eabf:docs/handoff/native-completion/90-new-session-prompt.md`, 2026-12-16 새벽 세션 뒤의 것은 `git show 77440f98:docs/handoff/native-completion/90-new-session-prompt.md`, 2026-12-13 세션 뒤의 것은 `git show 13141dd0:docs/handoff/native-completion/90-new-session-prompt.md`, 2026-12-01 의 범용 프롬프트는 `git show a6f3c010:docs/handoff/native-completion/90-new-session-prompt.md`.

## 프롬프트

```text
TAIDE 저장소(/Users/hyunseokbyun/development/TAIDE, 브랜치 to_rust_native)의 Rust-native 전환 작업을 이어서 진행해 주세요. 2026-12-21 저녁~22 아침 세션이 fix-desktop-21(앱 검사의 대기 방식)을 병합했고(병합 b18ad1af, 게이트 gate-1222a, CI native 통과 1회), lane 두 개(fix-frontend-1, fix-desktop-20)를 실행 직전까지 준비한 상태에서 사용자의 인터넷이 끊길 예정이라 멈췄습니다. 실행 중이던 작업은 없습니다.

# 먼저 읽을 것 (이 순서대로)
1. docs/GUIDE.md 전체: 역할, 규칙, lane 한 번의 절차, 결과를 받아들이는 기준.
2. docs/HANDOFF.md 전체: 맨 위 갱신 줄(2026-12-22), 준비된 lane 두 개와 실행 방법(3.2절), 미착수 항목(3.3절), 환경과 명령·CI 구조(7절), 다음 할 일(8절).
3. docs/PROCESS.md 의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절 가운데 "새 세션(2026-12-21 20:50" 줄 아래.
4. docs/acknowledge/2026-12-14-native-fix-session-instructions.md 15~16절: 사용자 답 원문과 fix-desktop-21 결과에서 메인이 정한 것.

# 상태 확인 (문서와 다르면 실제 파일을 믿고 문서를 고침)
- git status(깨끗해야 함), git log --oneline -8, git worktree list, git branch --list 'lane/*'
- 남아 있어야 하는 worktree 두 개: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20(기준 5cf6e5ff), /Users/hyunseokbyun/development/TAIDE-lanes/fix-frontend-1(기준 b18ad1af, node_modules 는 메인 작업 트리의 node_modules 를 가리키는 링크이고 git 이 무시). 둘 다 미커밋 변경이 없어야 합니다.
- bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote → 630행, complete 588, partial 16, not-applicable 26
- gh run list --branch to_rust_native --limit 3 → frontend job 이 TS 단위 검사 1건(search-panel-container.test.tsx 의 'Enter 실행의 실패는 토스트로 알린다')으로 실패하는 것이 알려진 상태입니다. 다른 실패가 있으면 먼저 진단합니다.
- pgrep -fl taide-native-app → 사용자 확인용 앱(047344cc 빌드, 새 단축키 포함)이 떠 있으면 그대로 둡니다.

# 할 일 (docs/HANDOFF.md 8절의 순서)
1. lane 두 개를 함께 실행합니다(고치는 파일이 겹치지 않음): fix-frontend-1(CI frontend 를 깨는 TS 검사 파일 사이의 간섭 수정)과 fix-desktop-20(fix-desktop-16·17 이 남긴 원본 대조 항목). 실행 script 는 docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js 이고 git 이 무시하므로, 없으면 "bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/<lane>.json docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts docs/utils/2026-12-13-native-fix-lanes/prompts/<lane>.md" 로 다시 만듭니다.
2. fix-frontend-1 이 끝나면: 검수 → lane 브랜치 커밋 → --no-ff 병합(사용자 승인 창) → TS 검사(bun run typecheck, lint, format:check, test. Rust 변경이 없어 native 게이트는 돌리지 않음) → 푸시 → CI 확인(frontend 가 통과하는지, native 가 통과하면 31-B2 의 둘째 표본) → 회수(git worktree remove 전에 worktree 안의 node_modules 링크만 지움. 메인 작업 트리의 node_modules 는 건드리지 않음).
3. fix-desktop-20 이 끝나면: 검수 → lane 브랜치 커밋 → --no-ff 병합(사용자 승인 창) → 앱·UI cargo check → 병합 게이트 → CI 빌드 설정 재현(UI crate 변경) → 푸시 → 회수 → 문서 갱신.
4. CI native 가 b18ad1af 뒤로 재시도 없이 연속 2회 통과하면 31-B2 를 complete 로 올립니다(20-gates-31-33.md). 첫 표본은 run 50915099723 입니다.
5. release 확인: release.yml 의 native job 을 workflow_dispatch 로 한 번 실행하고 번들의 LSMinimumSystemVersion 11.0 을 확인합니다(2026-12-21 사용자 답: lane 작업 뒤 실행. 태그와 release 는 만들지 않음).
6. 다음 흔들림 lane(fix-desktop-22)의 지시문을 씁니다. 후보는 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 16절 끝에 있습니다(쉬는 줄이 없는 대기 반복 11곳, minimap 과부하 흔들림, context menu 의 peek 닫힘 단언 등).
7. 그 뒤는 HANDOFF 8절 5번 이후(데스크톱 화면 점검, 배치 31-B4·B7, 32, 33)이고, 사용자 실기(새 단축키 11개, 한글 조합 중 단축키, AI provider 실제 키)는 미확인(실기)로 남아 있습니다.

# 일하는 방식
- 메인 세션은 분해, 지시문 작성, 검수, 병합과 충돌 해결, 게이트, 푸시, 문서만 합니다. 구현·리뷰·수정은 작업자가 lane worktree 에서 합니다. 메인이 직접 하는 것은 병합, 충돌 해소, git rm, 문서, CI 실패의 진단과 재현, 병합된 생성 파일을 따라가는 기계적인 정리(계약 manifest 의 해시 같은 것), 사용자가 지시한 CI workflow·게이트 script 변경까지입니다.
- 작업자 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 구현과 다른 모델로 합니다. 동시 작업자는 4개까지이고, 사용자 답에 따라 lane 은 셋까지만 함께 돌립니다.
  (Claude Code 보조 설명: 작업자는 Workflow 도구로만 실행하고 Agent 도구(서브에이전트)는 쓰지 않습니다. lane 실행 script 가 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh 를 지정합니다. 이전 실행을 잇는 resumeFromRunId 는 같은 세션에서만 되므로 정지된 lane 은 script 를 새로 실행합니다. 작업자별 결과는 실행 기록의 journal.jsonl 에 한 줄씩 있습니다.)
- lane 하나의 절차와 명령은 HANDOFF 7절과 GUIDE 4절에 있습니다. lane 지시문은 docs/utils/2026-12-13-native-fix-lanes/<lane>.json 이고 손으로 씁니다(fix-desktop-19.json, fix-desktop-21.json 이 최근 예).
- 게이트는 다른 lane 이 여러 개 빌드 중일 때 되도록 돌리지 않습니다. 게이트 통과 전에는 코드 변경을 푸시하지 않습니다. 문서만 바꾼 커밋은 게이트 없이 푸시합니다(CI 가 rust·native 를 건너뜀). 새 push 는 실행 중인 CI 를 취소하므로 표본이 필요할 때는 푸시를 미룹니다.
- 공용 crate(crates/)나 src-tauri, 생성 바인딩(src/shared/api/bindings.ts), 공용 문구 파일을 고친 lane 을 병합할 때는 게이트 외에 루트 workspace 검사(cargo fmt --all --check, cargo clippy --workspace, cargo test --workspace 전체)와 TS 검사(bun run test 포함)를 돌립니다(HANDOFF 7절). UI crate 를 고친 lane 은 CI 빌드 설정 재현도 한 번 돌립니다.
- 뒤에 병합될 lane 이 방금 병합된 파일과 겹치면, 그 lane 의 worktree 를 최신 메인으로 올린 뒤(git stash → git merge --ff-only → git stash pop, 먼저 patch 로 백업) 이어서 실행합니다. 작업자가 합친 상태에서 검사를 돌리게 하기 위해서입니다.
- 흔들리는 검사는 부하로 가끔 실패시키는 것만으로 원인을 확정하지 않고 순서·지연 주입으로 결정적으로 재현한 뒤 고칩니다. CI 에서만 실패하면 빌드 설정 차이(CARGO_PROFILE_DEV_DEBUG=0)와 runner 의 코어 수(3코어에서 4-thread)부터 가릅니다.
- CI 의 캐시나 빌드 설정을 바꿀 때는 "바뀐 코드가 반드시 다시 빌드되는가"를 먼저 확인합니다. cargo 는 저장소 안 crate 의 최신 여부를 파일 수정 시각으로 판단합니다(docs/bug/2026-12-16-ci-target-cache-stale-local-crates.md). ci.yml 의 캐시 복원 뒤 touch 단계를 지우지 않습니다. 소요 시간이 예상과 크게 다르면 의심합니다.
- 원본 재현이 기준입니다. 판단이 필요하면 원본 TS(src/, src-tauri/)를 확인해 원본과 같은 안을 고르고 docs/acknowledge/ 에 적습니다. 사용자가 정한 "원본과 다름"(html 기본 열기, slot 헤더 끌기, 메뉴 아이콘 제거, ⌘O·⌘, 단축키, AI provider 추가, 새 단축키 11개)은 그대로 둡니다. 원본 기능을 없애거나 범위를 넓히는 일, Cargo.toml·Cargo.lock 변경, vendored fork 수정, 네트워크·도구 설치, 되돌리기 어려운 작업은 사용자에게 묻습니다.
- 사용자는 같은 종류의 어긋남 전체가 맞기를 요구합니다(정렬, 커서, 메뉴 일관성, 분할선 색). 한 곳을 고칠 때 같은 종류의 화면을 전수 대조하는 검사로 지시합니다.

- push 한 뒤에는 다음 push 전에 그 실행의 CI 결론을 봅니다(gh run list --branch to_rust_native --limit 1). 문서만 바꾼 push 도 frontend job 은 돕니다. 2026-12-21~22 에 이것을 건너뛰어 연속 실패를 10시간 뒤에 발견했습니다. CI 에서만 실패하고 로컬 단독 실행이 통과하면 순서·조합 의존부터 의심합니다.
- 메인 작업 트리의 git merge 는 사용자 전역 설정의 확인 규칙 때문에 승인 창에서 기다립니다(답이 없으면 2시간 뒤 닫히므로 다시 보냄). 다른 모양의 명령으로 비켜 가지 않습니다. 사용자가 자리에 없을 때 lane 이 끝나면 병합과 무관한 준비를 먼저 끝내고, 돌아왔을 때 필요한 일(병합 승인, lane 실행을 위한 모드 전환)을 한 번에 말합니다.
  (Claude Code 보조 설명: auto 모드에서는 Workflow 로 lane 을 띄우는 호출이 거절됩니다. 저장소의 .claude/settings.local.json 에 Allow 규칙 Workflow 가 있고, 사용자가 Shift+Tab 으로 auto 모드를 잠깐 벗어난 상태에서 scriptPath 호출을 보내면 실행됩니다. 실행이 시작되면 auto 로 되돌리라고 바로 알립니다. script 전문을 호출에 적어 보내거나 거절된 호출을 그대로 다시 보내지 않습니다. HANDOFF 3.2절 3번의 갱신.)
- 사용자가 직접 해야 하는 일은 그대로 붙여 넣을 명령 한 줄로 알립니다. 보지 않은 화면의 버튼이나 탭이 있다고 단정하지 않습니다.

# 하지 않는 것
- --data-dir 없이 native 실행 파일을 켜지 않습니다. .env, secrets/, 키 파일을 읽거나 쓰거나 출력하지 않습니다. 실제 API key 로 Anthropic·Gemini 를 호출하지 않습니다(사용자 실기 항목, 과금).
- native 앱 창을 조작(클릭, 키 입력)하지 않습니다. 허용된 것은 격리 데이터로 앱을 띄우는 것과, 에이전트가 띄운 TAIDE 창만 창 ID 로 캡처하는 것입니다(다른 창과 전체 화면은 찍지 않음).
- #[allow]·#[expect]·#[ignore], 검사 기대값 조작, 재시도, 제한 시간 늘리기로 검사기를 끄지 않습니다. 게이트 script·CI yml 을 검사를 통과시키려고 고치지 않습니다(검사 항목과 명령을 그대로 두는 속도 개선은 사용자 지시로 한 것). 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외).
- force push, 이력 재작성, git add -A 를 쓰지 않습니다. 커밋에 AI 서명이나 트레일러를 넣지 않습니다(Conventional Commits, type 영어, 설명 한국어).
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시하거나 선택형 질문에서 정지를 고를 때만 정지합니다. 소요 시간이나 남은 양을 묻는 것은 정보 요청이므로 표로 답하고 계속 진행합니다. 사용자가 자러 간다거나 소음을 말하면 실행 중인 lane 을 지금 멈출지 선택형으로 바로 묻습니다. 사용자가 남길 것과 끌 것을 직접 가려 말하면 그대로 따릅니다.

# 보고
- 한국어 존댓말, 첫 줄에 답이나 다음 행동, 이모지 금지. lane 이나 차수가 끝날 때마다 무엇이 고쳐졌고 어떤 검사로 확인했는지와 남은 것을 짧게 보고합니다.
- 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 화면에서 확인하지 못한 것은 "미확인(실기)"로 적습니다. 메인이 정한 것 가운데 사용자가 놀랄 수 있는 동작(예: 메인 창의 ⇧⌘W)은 문서에만 두지 않고 응답에서 직접 알립니다.
- 멈출 때는 docs/HANDOFF.md 와 이 프롬프트 파일을 그때 상태로 다시 쓰고, 정지한 lane 의 지시문에 "다시 시작할 때" 절을 넣습니다.
```

## 이 프롬프트가 기대는 문서

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드(역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법) |
| `docs/HANDOFF.md` | 2026-12-17 새벽 스냅샷에 2026-12-21~22 의 갱신을 더한 것. 준비된 lane 두 개와 실행 방법(3.2절), 환경과 명령·CI 구조(7절), 다음 할 일(8절) |
| `docs/PROCESS.md` | 체크리스트와 진행 기록("새 세션(2026-12-21 20:50" 줄 아래가 이번 세션: lane 결과, 게이트, CI, 진단) |
| `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` | 사용자 문장과 답, 메인이 정한 결정(15~16절이 이번 세션) |
| `docs/utils/2026-12-13-native-fix-lanes/<lane>.json`, `prompts/<lane>.md` | lane 지시문과 작업자 지시문 전문(`fix-frontend-1`, `fix-desktop-20` 은 실행 전) |
