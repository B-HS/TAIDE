# 운영 가이드 — 어떤 실행 환경·모델에서도 같은 품질로 이어가기

> 최종 갱신일: 2026-12-26(`dev`·`main` 통합 반영) · 대상: TAIDE의 Rust-native 앱 작업(`dev` 브랜치)을 이어받는 사람이나 에이전트
> 이 문서는 "어떻게 일하는가"를 고정합니다. "지금 어디까지 됐는가"는 `docs/HANDOFF.md`, 날짜별 기록은 `docs/PROCESS.md`입니다.
> 이 문서의 규칙은 특정 도구(Claude Code의 Workflow 등)나 특정 모델 이름에 기대지 않습니다. 도구 이름이 나오는 곳은 "그 도구가 있으면 이렇게"라는 보조 설명입니다.

## 0. 읽는 순서

1. 이 문서 전체.
2. `docs/HANDOFF.md`: 현재 상태, 진행 중인 lane, 미해결 질문, 다음 할 일.
3. `docs/PROCESS.md` 맨 위 절: 체크리스트.
4. 일을 시작하는 영역의 문서(9절 표).

문서와 실제 파일이 다르면 실제 파일(코드, `git log`, `git worktree list`)을 믿고 문서를 고칩니다.

## 1. 무엇을 만드는가

- TAIDE는 화면까지 Rust-native(egui, `native/` 아래 crate)인 데스크톱 IDE입니다. `v0.3.0`까지는 Tauri + React/TypeScript 앱이었고 그 코드는 원격 브랜치 `old-taide`에 있습니다.
- 기준은 원본 재현입니다. 원본 TS 화면·상태·상호작용을 그대로 옮기고, 새 기능과 새 디자인은 만들지 않습니다. 원본 결함은 재현하지 않고 근거를 기록합니다.
- 판정의 정본은 기능표 `docs/quality-assurance/2026-10-09-native-function-matrix.md`입니다. 행 하나가 complete가 되려면 구현, 실제 앱 경로 연결, 그 동작의 자동 검사가 모두 있어야 합니다.

## 2. 역할

| 역할 | 하는 일 | 하지 않는 일 |
| --- | --- | --- |
| 메인(통합자) | 작업 분해, lane 지시문 작성, 결과 검수, 커밋·병합·충돌 해결, 게이트 실행, 푸시, 문서 갱신, 설계 결정, 사용자에게 질문 | 제품 코드 구현(게이트에서 드러난 결함의 원인 수정은 예외) |
| 구현 작업자 | lane worktree 안에서 묶음 하나를 구현하고 검사하고 QA 문서를 씀 | git 상태 변경, 메인 작업 트리 수정, 범위 밖 수정 |
| 리뷰 작업자 | lane 전체 diff를 읽기 전용으로 검토해 판정을 돌려줌 | 파일 수정 |
| 수정 작업자 | 리뷰의 차단 항목과 과대 판정을 고치거나 근거를 들어 반박 | 리뷰를 무시하고 넘어가기 |
| 사용자 | 실기(앱을 직접 켜서 확인), 허락 항목의 결정 | — |

모델 선택 기준(이름이 아니라 조건):

- 구현·수정: 쓸 수 있는 것 가운데 가장 강한 코딩 모델을 가장 높은 추론 강도로 씁니다.
- 리뷰: 구현과 다른 모델을 씁니다. 다른 모델이 없으면 같은 모델의 새 세션으로 하되, 구현 세션의 대화나 요약을 넘기지 않고 지시문의 리뷰 단계 글만 줍니다.
- 메인: 구현을 직접 하지 않으므로 긴 맥락을 유지하는 데 씁니다.
- 한 번에 도는 작업자는 4개까지입니다(사용 한도 관측 근거).
- Claude Code에서의 합의 값: 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh, 작업자는 Workflow 도구로만 실행하고 Agent 도구(서브에이전트)는 쓰지 않습니다. 이 값을 바꾸려면 사용자에게 묻습니다.

## 3. 바뀌지 않는 규칙

### 3.1 하지 않는 것

- `--data-dir` 없이 native 실행 파일을 켜지 않습니다(실제 사용자 데이터와 Keychain을 씁니다). 에이전트는 GUI를 띄우지 않고 합성 OS 입력을 보내지 않습니다.
- `.env`, `secrets/`, 키 파일을 읽거나 쓰거나 출력하지 않습니다.
- `experiments/native-shell-spike/package-spike.sh`를 실행하지 않습니다.
- 흔들리는 검사를 건너뛰거나 제한 시간을 늘려 덮지 않습니다. 원인을 찾습니다(8.2절).
- `#[allow]`, `#[expect]`, `#[ignore]`, 검사 기대값 조작, lint 설정 완화로 검사기를 끄지 않습니다.
- 장애 경계를 `AssertUnwindSafe`로 전부 감싸거나 체크포인트 복원 방식으로 넓히지 않습니다.
- 셸 변수로 만든 경로를 지우는 삭제 명령을 쓰지 않습니다. lane target 회수는 `cargo clean --target-dir <절대 경로>`만 씁니다.
- force push, 이력 재작성, `git add -A`·`git add .`을 쓰지 않습니다. 커밋에 AI 서명이나 트레일러를 넣지 않습니다.
- 배치 32(기본 앱 전환)와 배치 33(TS·Tauri 제거)은 진입 조건이 채워지기 전에 시작하지 않습니다.

### 3.2 허락이 필요한 것과 지금 허용된 범위

| 종류 | 지금 허용된 범위 | 그 밖은 |
| --- | --- | --- |
| Cargo.toml·Cargo.lock 변경 | 배치 31 구조 정리, 2026-12-03의 lockfile patch 갱신, editor의 `serde_json` 검사용 의존과 UI 검사 대상의 `required-features`, 2026-12-14 원격 삭제에 따르는 의존 제거와 lockfile 축소 | 묻습니다 |
| native 원격 접속 기능 | 2026-12-14 사용자 결정으로 삭제했습니다(`docs/acknowledge/2026-12-14-native-remote-removal.md`). `native/taide-remote-web`과 앱의 원격 서버는 없습니다 | 되살리거나 새로 만들지 않습니다. 필요하면 묻습니다 |
| 네트워크·도구 설치 | 취약점 DB 대조(`cargo-audit`), rhwp 상류 받기, wasm-bindgen CLI 0.2.129 설치, Noto Sans KR·JP 글꼴 받기 | 묻습니다 |
| 실제 OS·사용자 데이터에 닿는 확인 | 사용자가 실기로 합니다 | 에이전트는 하지 않습니다 |

근거와 원문은 `docs/acknowledge/2026-12-03-native-session-instructions.md`(사용자 문장과 답 그대로), `docs/acknowledge/2026-12-01-native-user-decisions.md`, `docs/handoff/native-completion/30-pending-permissions.md`입니다.

### 3.3 코드 규칙

- 코드 주석을 새로 쓰지 않습니다. 공개 API의 영어 doc 주석(`///`)만 예외입니다. 설명은 `docs/`에 씁니다.
- 의미 있는 리터럴은 이름 있는 상수로 둡니다.
- 사용자에게 보이는 문구는 `taide-locale` 카탈로그의 원본과 같은 키를 씁니다.
- 요청 밖 리팩터링·이름 바꾸기·재포맷을 섞지 않습니다.
- 검사는 임시 디렉터리와 주입 포트만 씁니다. 실제 휴지통·Keychain·홈 디렉터리·네트워크에 닿지 않습니다.
- 그 밖의 세부 규칙은 `docs/handoff/native-completion/04-rules-and-conventions.md`입니다.

## 4. lane 한 번의 절차

lane은 "기준 커밋에서 만든 git worktree 하나 + 전용 cargo target 하나 + 지시문 하나"입니다. 묶음을 직렬로 구현하고, lane 전체를 리뷰하고, 수정한 뒤 메인이 병합합니다.

### 4.1 준비 (메인)

1. 지시문 JSON을 `docs/utils/2026-12-03-native-lanes/<lane>.json`에 씁니다(5절). 이미 써 둔 지시문은 `base`만 지금의 HEAD로 채웁니다.
2. worktree를 만듭니다: `git worktree add /Users/hyunseokbyun/development/TAIDE-lanes/<lane> -b lane/<lane> <base>`
3. 실행 script와 작업자 지시문 전문을 만듭니다: `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-03-native-lanes/<lane>.json docs/utils/2026-12-03-native-lanes/target/<lane>.js --prompts docs/utils/2026-12-03-native-lanes/prompts/<lane>.md`
4. `docs/HANDOFF.md` 3.2절과 `docs/PROCESS.md`에 lane 이름, 기준 커밋, 지시문 위치, (있으면) 실행 ID를 적고 커밋·푸시합니다. 실행보다 기록이 먼저입니다.

같은 파일을 넓게 고치는 lane은 동시에 돌리지 않습니다. 동시에 돌릴 lane은 고치는 파일이 겹치지 않아야 합니다.

### 4.2 실행 (작업자)

- `prompts/<lane>.md`에 단계가 순서대로 있습니다(구현 묶음들 → 리뷰 → 수정). 단계마다 새 작업자 세션 하나를 lane worktree에서 열고, 그 단계의 글 전체를 그대로 줍니다. 요약하거나 고쳐서 주지 않습니다.
- 구현 묶음은 적힌 순서대로 하나씩 합니다.
- 리뷰 단계의 "작업자 요약" 자리와 수정 단계의 "차단·과대 판정·비차단" 자리는 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict가 "needs-fix"이거나 statusOverclaims가 비어 있지 않을 때만 실행합니다.
- Claude Code에서는 `Workflow({scriptPath: "<저장소>/docs/utils/2026-12-03-native-lanes/target/<lane>.js"})`가 이 순서를 그대로 실행합니다. 끊기면 `resumeFromRunId`로 다시 실행합니다.

작업자가 돌려주는 형식(모든 환경에서 같음):

| 단계 | 필드 |
| --- | --- |
| 구현·수정 | `bundle`, `summary`, `idStatus`(항목마다 id·status·remaining), `changedFiles`, `verification`(항목마다 command·exitCode·result), `unresolved`, `needsUserDecision`, `qaDocPath` |
| 리뷰 | `verdict`("pass" 또는 "needs-fix"), `blocking`(항목마다 file·line·ids·problem·failureScenario·fix), `nonBlocking`, `statusOverclaims` |

### 4.3 검수 (메인) — 결과를 받아들이는 기준

누가 어떤 모델로 만들었든 아래를 모두 통과해야 병합합니다.

1. 기계 확인: `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`. Cargo 변경, 추가된 `#[allow]`·`#[ignore]`·`todo!`·`dbg!`, 추가된 `//` 주석, script의 lane 절대 경로, QA 문서 유무를 봅니다. `CHECK` 줄이 나오면 지시문이 허용한 변경인지 하나씩 확인합니다.
2. 리뷰 판정: verdict가 pass이거나, needs-fix였다면 수정 단계 결과에서 차단 항목이 모두 "수정됨" 또는 "근거 있는 반박"이어야 합니다. 반박은 메인이 코드로 직접 확인합니다.
3. 과대 판정: statusOverclaims의 항목마다 판정을 낮췄거나 근거를 보강했는지 봅니다. 작업자가 complete라고 한 행은 "구현 + 실제 앱 경로 + 그 동작의 자동 검사"가 QA 문서에 명령과 결과 수로 적혀 있어야 합니다.
4. 검증 기록: `verification`의 명령마다 종료 코드가 있고, 실패한 실행(종료 코드 0이 아닌 것)은 원인과 재실행 결과가 함께 적혀 있어야 합니다. "실행하지 않음"이라고 적힌 검사는 메인이 게이트에서 실행합니다.
5. 실패 검사 먼저: 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인했다는 기록이 QA에 있어야 합니다. 없으면 부채로 기록합니다.
6. `unresolved`와 `needsUserDecision`: 항목마다 메인이 처리 방법을 정합니다(다음 lane 지시문에 넣기, 결정 문서 쓰기, 사용자에게 묻기). 빠뜨리지 않게 `docs/HANDOFF.md`에 옮깁니다.

통과하지 못한 lane은 병합하지 않습니다. 고칠 것을 지시문에 더해 수정 단계를 한 번 더 돌립니다.

### 4.4 통합 (메인)

1. lane worktree에서 변경 파일을 지정해 스테이징하고 커밋합니다(Conventional Commits, type은 영어, 설명은 한국어).
2. 메인 작업 트리에서 `git merge --no-ff lane/<lane> -m "merge(native): <lane> lane 병합"`.
3. 충돌 해결:
    - 기능표: `bun docs/utils/2026-12-03-native-matrix-merge.ts lane/<lane> <base>`가 lane이 바꾼 행만 가져옵니다. lane이 새 행을 더했으면 멈추므로 그 행은 손으로 옮기고 머리말의 집계를 고칩니다.
    - "갱신(날짜)" 줄처럼 양쪽이 같은 문단을 고친 문서: 더 새로운 사실을 남깁니다.
    - 코드: 한쪽이 구조를 바꿨으면(필드 이동 등) 다른 쪽의 새 코드를 그 구조에 맞춥니다.
4. `cargo check --all-targets`를 앱과 UI에서 먼저 돌립니다(UI는 `--features native-host,inspection`). 병합으로 생긴 컴파일 오류가 가장 빨리 보입니다.
5. 게이트(4.5절)를 돌립니다. 게이트가 도는 동안 메인 작업 트리의 소스를 바꾸지 않습니다.
6. 통과하면 푸시합니다. 문서만 바꾼 커밋은 게이트 없이 푸시합니다.
7. 회수: `git worktree remove <worktree>`, `git branch -d lane/<lane>`, `cargo clean --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`.
8. 문서 갱신(7절).

### 4.5 게이트

| 바뀐 것 | 실행할 것 | 통과 기준 |
| --- | --- | --- |
| 항상 | `bash docs/utils/2026-11-03-native-merge-gate.sh /Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-<월일><순번>` | 종료 코드 0, 단계별 줄이 모두 0, 통과 수가 직전 게이트보다 줄지 않음(줄었으면 이유를 설명할 수 있어야 함) |
| `crates/` | 루트 workspace: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --no-fail-fast --locked --offline` | 모두 종료 코드 0 |
| `scripts/` | `bash -n <script>`과 그 script 의 실제 실행(포장 script 는 `bash scripts/package-native.sh --target-dir <절대 경로>`) | 종료 코드 0 |
| UI crate | 게이트의 UI 단계가 덮습니다(원격 클라이언트 검사는 2026-12-14 삭제로 없어졌습니다) | 통과 수 유지 |
| Cargo.lock | 위 전부와 `bash docs/utils/2026-12-03-native-cargo-audit.sh <출력 폴더>`(네트워크 필요), 갱신 뒤 `cargo fetch --locked` | 새 취약점 없음 |
| release 프로필이나 장애 경계 | `cargo test --release --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline -- error_boundary_tests:: editor_boundary_tests:: --test-threads=2` | 16 통과 |

게이트 결과는 통과 수와 함께 `docs/PROCESS.md`와 `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`에 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.

## 5. 지시문 쓰는 법

지시문은 작업자가 이것과 지시된 파일 구간만 읽고 같은 결과를 내게 하는 문서입니다. 모델이 약할수록 지시문의 구체성이 품질을 정합니다.

### 5.1 JSON 형식

```json
{
  "commonNote": "<공통 지시 파일의 절대 경로, 선택>",
  "base": "<기준 커밋>",
  "date": "<QA 문서 이름에 붙을 날짜>",
  "lanes": ["<동시에 도는 lane 이름들>"],
  "lane": {
    "key": "<lane 이름>",
    "root": "/Users/hyunseokbyun/development/TAIDE-lanes/<lane>",
    "target": "/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>",
    "docs": ["<docs/handoff/native-completion 아래 영역 문서>"],
    "specs": [],
    "note": "<이 lane의 배경과 메인 채택 결정>",
    "cargoRule": "<선택: Cargo 규칙 문장을 바꿀 때>",
    "remoteWebRule": "<선택: 실행 script가 넣는 remote-web 규칙 문장을 바꿀 때. 원격 삭제 뒤에는 \"해당 없음\" 문장을 넣습니다>",
    "reviewScopeRule": "<선택: 리뷰가 볼 허락 범위 문장>",
    "exceptions": "<선택: 이 lane에만 적용되는 예외>",
    "bundles": [{ "key": "<묶음 이름>", "ids": ["<기능표 행 ID나 배치 항목>"], "brief": "<할 일>" }]
  }
}
```

공통 규칙(작업 위치, 셸 사용 범위, 금지 목록, 검증과 문서)은 실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 모든 단계의 글에 넣습니다. 지시문에는 lane마다 다른 것만 씁니다.

### 5.2 `note`와 `brief`에 꼭 들어갈 것

- 근거 문서와 절: 어느 QA 문서의 몇 절, 원본 TS의 어느 파일 몇 행.
- 메인 채택 결정: 번호를 붙여, 작업자가 다시 판단하지 않아도 되게 씁니다. 결정마다 이유를 한 줄 답니다.
- 묶음마다: 대상 파일, 할 일, 완료 조건(명령과 기대 종료 코드), 실행할 검사, QA 문서 경로, 기능표에서 고칠 행.
- 범위 밖: 건드리지 않을 파일과 다른 lane과의 경계.
- 허용되는 예외(Cargo, 네트워크 등)는 범위와 근거(사용자 결정 문서)를 함께 씁니다.
- 원본 동작을 모르는 항목은 "먼저 원본에서 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA에 적는다"로 씁니다.

### 5.3 쓰지 않는 것

- "적절히", "필요하면 알아서" 같은 열린 지시. 판단이 필요한 곳은 기준을 적습니다.
- 여러 lane에 "같은 코드를 글자 그대로 넣으라"는 지시. 포맷터 때문에 형태가 갈립니다.
- 확인하지 않은 줄 번호나 행 ID. 추정이면 추정이라고 쓰고 작업자가 확인하게 합니다.

### 5.4 고친 뒤

지시문을 고치면 script와 전문을 다시 만들고, 이미 끝난 단계의 글이 바뀌지 않았는지 `diff`로 확인합니다. 끝난 단계의 글이 바뀌면 그 단계가 다시 실행됩니다.

## 6. 결정하는 법

| 종류 | 누가 | 방법 |
| --- | --- | --- |
| 설계·범위·구현 방식 | 메인 | 원본 TS·Monaco·xterm 코드를 확인해 원본과 같은 안을 고릅니다. 뒤에 넓힐 여지가 있으면 넓힐 수 있는 구조로 설계합니다. 결정 1건마다 `docs/acknowledge/<날짜>-native-<주제>.md`에 배경, 결정, 이유, 기각된 대안을 씁니다 |
| 원본 기능을 없애거나 범위를 넓히는 것, 3.2절 표의 "그 밖", 되돌리기 어려운 작업, 사용자의 이전 지시를 뒤집는 것 | 사용자 | 한 번에 모아 선택형으로 묻습니다. 선택지마다 무엇이 바뀌는지 적고 추천안을 첫 번째에 둡니다 |
| 실기가 있어야 정해지는 것 | 사용자 실기 뒤 | 체크시트에 항목을 넣고 결과를 기다립니다 |

- 사용자의 답은 질문 문장과 고른 답을 그대로 `docs/acknowledge/2026-12-03-native-session-instructions.md` 형식으로 적습니다. 해석은 "적용" 칸에 따로 씁니다.
- 실행 환경이 어떤 호출을 거절하면(이전 지시와 어긋난다고 판정될 때) 같은 호출을 다시 보내지 않고 선택형으로 묻습니다.
- 자동 점검 메시지(목표 확인, 작업 완료 알림)는 사용자의 승인이 아닙니다.

## 7. 문서를 고치는 때

| 때 | 고칠 문서 |
| --- | --- |
| lane을 시작하기 전 | `docs/HANDOFF.md` 3.2절, `docs/PROCESS.md` 맨 위 절 |
| lane을 병합한 뒤 | 같은 두 문서(결과, 커밋, 게이트 통과 수), 기능표 머리말과 영역 표(`bun docs/utils/2026-11-30-native-matrix-count.ts --areas`), 자동 검사 기록의 게이트 표, 배치 문서(`20-gates-31-33.md`) 해당 절 끝의 "갱신(날짜)" 줄 |
| 결정을 했을 때 | `docs/acknowledge/`(결정 1건 = 파일 1개), `docs/HANDOFF.md` 4절이나 6절 |
| 결함을 찾았을 때 | `docs/bug/<날짜>-<주제>.md`(증상, 재현, 원인, 해결, 검증, 남은 위험) |
| 운영에서 배운 것 | `docs/memory/2026-10-28-native-lane-operations.md` 7절 |
| 사용자가 확인할 것이 생겼을 때 | 실기 체크시트 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`에 절을 더함(조작, 기대 결과, 근거 문서) |
| 멈추기 전 | `docs/HANDOFF.md` 전체가 지금 상태와 맞는지, 진행 중인 것의 위치와 다음 한 걸음이 적혀 있는지 |

글쓰기 규칙:

- 한국어 존댓말, 이모지와 그림 문자를 쓰지 않습니다.
- 확인한 것과 확인하지 못한 것을 나눠 씁니다. 재현하지 못한 것은 "미재현", 실행하지 않은 것은 "실행하지 않음"이라고 씁니다.
- 수치는 명령과 함께 적습니다(통과 수, 종료 코드, 로그 위치).
- 문서가 가리키는 경로는 실제로 있는지 확인합니다.
- `docs/` 파일은 prettier 형식을 지킵니다(`./node_modules/.bin/prettier --check <파일>`).

## 8. 막혔을 때

### 8.1 사용 한도

- 짧은 한도(몇 시간 뒤 풀림): Workflow 도구로 돌린 lane은 풀린 뒤 스스로 이어서 돕니다. 멈춘 동안 메인이 병합·게이트를 한다면 그 전에 중단 시점 상태를 문서에 먼저 적습니다.
- 주간 한도: 작업자 호출이 거절되고 workflow가 남은 단계를 실패로 끝냅니다. 끊긴 묶음의 변경은 worktree에 미커밋으로 남습니다. 메인이 그 worktree에서 clippy·검사·컴파일을 직접 돌려 "어디까지 됐는지"를 `docs/HANDOFF.md` 3.2절에 적고, 재설정 뒤 이어서 실행합니다.
- 다른 실행 환경으로 옮길 때: worktree와 문서가 같은 기기에 있으므로 `prompts/<lane>.md`의 끊긴 단계부터 실행합니다. 작업자에게 "worktree에 이전 작업자의 미커밋 변경이 있다. 검토하고 이어서 한다"는 사실을 함께 줍니다.

### 8.2 게이트에서 검사가 실패할 때

1. 실패 메시지와 로그를 읽습니다. 병합한 lane과 무관해 보여도 넘기지 않습니다.
2. 그 검사만 반복 실행해 재현합니다(30회 정도). 필요하면 실패 지점 앞에 값을 찍는 임시 출력을 넣습니다(커밋하지 않음).
3. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면 재현 검사를 더하고 고칩니다. 검사 결함이면 대기 조건을 "단언할 상태 자체"로 바꾸는 식으로 고칩니다. 제한 시간은 그대로 둡니다.
4. 고친 뒤 같은 반복으로 재발이 없음을 확인하고 `docs/bug/`에 기록합니다.

### 8.3 병합 충돌과 컴파일 오류

- 구조를 바꾼 lane 뒤에 병합한 lane에서 나는 컴파일 오류는 대개 옛 경로를 쓴 새 코드입니다. 새 구조에 맞추고 별도 커밋으로 남깁니다.
- 같은 lane에서 같은 가정의 수정이 세 번 실패하면 멈추고, 틀렸을 가정을 적은 뒤 다른 가정으로 진단합니다.

## 9. 문서와 도구 지도

| 문서 | 내용 |
| --- | --- |
| `docs/HANDOFF.md` | 현재 상태의 단일 진입점 |
| `docs/PROCESS.md` | 체크리스트와 날짜별 기록 |
| `docs/memory/2026-10-28-native-lane-operations.md` | lane 운영에서 확인한 것(7절)과 절차의 세부(8절) |
| `docs/handoff/native-completion/00-README.md` | 전환 인수인계 묶음의 입구(1절 0번이 최신 사실) |
| `docs/handoff/native-completion/03-architecture.md`, `04-rules-and-conventions.md` | native 코드 구조, 코드·검사 규칙 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 배치 31~33의 절차와 진입 조건 |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | 사용자 실기 체크시트 |
| `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` | 원격 브라우저 클라이언트 사양(2026-12-14 삭제 결정 전의 기록) |
| `docs/acknowledge/` | 사용자 결정과 메인 채택 결정 |
| `docs/utils/2026-12-03-native-lanes/` | lane 지시문(`<lane>.json`), 공통 지시(`*-common-note.md`), 작업자 지시문 전문(`prompts/<lane>.md`) |

| 도구 | 명령 |
| --- | --- |
| 실행 script와 지시문 전문 생성 | `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <out.js> --prompts <out.md>` |
| 앱 검사 반복 실행 | `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <target-dir> <검사 이름 필터> <횟수> <test-threads>`(흔들림 재현과 수정 확인) |
| lane 결과의 기계 확인 | `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>` |
| 병합 게이트 | `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>` |
| 기능표 집계 | `bun docs/utils/2026-11-30-native-matrix-count.ts [--areas] [--remote]` |
| 기능표 병합 | `bun docs/utils/2026-12-03-native-matrix-merge.ts lane/<lane> <base>` |
| 취약점 DB 대조 | `bash docs/utils/2026-12-03-native-cargo-audit.sh <출력 폴더>` → `bun docs/utils/2026-12-03-native-cargo-audit-summary.ts <출력 폴더>` |
| fork 상류 대조 | `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`, rhwp는 `bun docs/utils/2026-12-03-native-vendor-rhwp-upstream-diff.ts <상류를 푼 폴더>` |
| 번들 조립 | `bash scripts/package-native.sh [--target-dir <절대 경로>]` |

## 10. 체크리스트

세션을 시작할 때:

- [ ] 이 문서, `docs/HANDOFF.md`, `docs/PROCESS.md` 맨 위 절을 읽음
- [ ] `git status`, `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`가 HANDOFF와 같음
- [ ] `bun docs/utils/2026-11-30-native-matrix-count.ts`의 집계가 HANDOFF와 같음
- [ ] 남아 있는 lane worktree가 있으면 HANDOFF 3.2절대로 그것부터 끝냄

lane을 시작할 때:

- [ ] 지시문에 근거, 결정, 완료 조건, 검사, 범위 밖, 허용 예외가 있음
- [ ] 동시에 도는 lane과 고치는 파일이 겹치지 않음
- [ ] HANDOFF 3.2절과 PROCESS에 적고 커밋·푸시한 뒤 실행함

lane을 끝낼 때:

- [ ] 기계 확인 script 통과, 리뷰 판정과 수정 결과 확인, 과대 판정 정리
- [ ] 커밋(파일 지정) → `--no-ff` 병합 → `cargo check --all-targets` → 게이트 → 푸시 → 회수
- [ ] `unresolved`와 `needsUserDecision`을 HANDOFF로 옮김
- [ ] 7절 표의 문서를 갱신하고 커밋·푸시

세션을 멈출 때:

- [ ] 실행 중인 것이 있으면 위치와 재개 방법이 HANDOFF 3.2절에 있음
- [ ] 다음 한 걸음이 HANDOFF 8절 맨 위에 있음
- [ ] 작업 트리가 깨끗하고 원격과 같음
