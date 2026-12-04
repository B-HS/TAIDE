# Rust-native 전환 lane 운영 방식 (현행)

> 최종 갱신일: 2026-10-28 · 사용자 지시 "문서부터 바꿔 최대한 효율적으로, 정확하게, 완벽하게, 신속하게"
> `docs/memory/2026-10-07-native-transition-operations.md`의 1절(배치 형태)·3절(작업자 지시)·4절(통합 게이트)을 대체합니다. 5절(화면 캡처)·6절(함정)은 계속 유효합니다.

## 1. 왜 바꾸나 (2026-10-26~28 관찰)

| 병목 | 관찰값 | 원인 |
| --- | --- | --- |
| 직렬 실행 | 단계 하나(3~7 ID)에 1.5~7시간, 배치 24 잔여 42행에 약 2일 | 모든 기능이 `native/taide-native-app/src/application.rs`(11,582줄)·`host.rs`(2,477줄)·`taide-native-ui/src/shell.rs`(2,829줄)를 함께 고쳐 병렬 작업이 충돌합니다. crate는 나뉘어 있지만 앱 crate 안의 통합 지점이 하나입니다 |
| 반복 조사 | 작업자마다 원본 TS·native 코드를 처음부터 다시 읽음 | 영역 단위 사양이 없고 지시가 ID 목록뿐이었습니다 |
| 잘게 나눈 리뷰 | 작업마다 리뷰·수정 왕복 | 리뷰 단위가 작업 단위와 같았습니다 |
| 디스크 | 공용 target 489GB, 여유 307GB | dev 프로필 debuginfo 전체, 테스트 대상 수십 개 |
| 부하 흔들림 | 앱 lib 병렬 검사에서 host 큐(64) 포화·종료 대기 시간 초과 | 실제 App 검사가 동시에 많이 돕니다 |

## 2. 새 구조

### 2.1 단계 0: lane 경계 만들기 (1회, 직렬, 동작 변화 없음)

병렬 lane 전에 통합 지점을 영역별 파일로 나눕니다. 동작은 바꾸지 않는 순수 구조 이동이며 기존 테스트가 그대로 통과해야 합니다.

1. `application.rs`의 영역별 처리(호스트 응답 반영, intent 처리, 프레임 tick, 영역 상태)를 `native/taide-native-app/src/domains/<영역>.rs`로 옮깁니다. `application.rs`는 영역 모듈 호출만 남깁니다. 영역: `shell`, `editor`, `explorer_search`, `git`, `terminal_agent`, `settings`, `commands`, `preview`.
2. `HostCommand`·`HostReply`를 영역별 하위 enum(`HostCommand::Git(GitCommand)` 등)으로 나누고 각 영역 파일에 둡니다. worker의 처리도 영역 파일로 옮깁니다.
3. `ShellIntent`와 `ShellSurfaces`도 영역 하위 enum·영역 trait로 나눕니다. 동결된 `taide-remote-web`의 소스·lockfile이 바뀌지 않아야 합니다.
4. 각 native workspace(`taide-native-{app,ui,editor,syntax,terminal}`)의 `Cargo.toml`에 `[profile.dev] debug = "line-tables-only"`와 `[profile.dev.package."*"] debug = false`를 둡니다. 의존 그래프·lockfile은 바뀌지 않습니다.
5. 기존 `cargo fmt --check` 차이(앱 `application.rs`·`lib.rs` 모듈 순서, `experiments/lsp-coordinator-spike` mock-server)를 정리합니다.
6. `cargo clean --profile dev`로 공용 target을 비우고, 앱 테스트 대상 한 벌의 크기를 측정해 lane 동시 수를 정합니다.

### 2.2 lane

- lane = 영역 하나의 남은 기능 묶음입니다. 각 lane은 자기 git worktree(`/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`, 브랜치 `lane/<lane>`)와 자기 target 디렉터리(`<worktree>/target-lane`)를 씁니다. 같은 target을 공유하면 cargo 잠금으로 빌드가 직렬화되므로 나눕니다.
- 동시 lane 수 = min(4, (디스크 여유 − 100GB) / 측정한 한 벌 크기). CPU 18코어·메모리 128GB 기준 4가 상한입니다.
- lane 안의 순서:
    1. **사양**(opus·xhigh, 1회): 영역의 모든 남은 ID에 대해 원본 TS 동작(경로·줄), native 기존 자산, 설계, 작업 묶음 계획을 `docs/research/<날짜>-lane-<영역>-spec.md`에 씁니다. 이후 작업자는 이 문서와 필요한 파일 구간만 읽습니다.
    2. **구현**(opus·xhigh, 묶음마다 직렬): 묶음 하나는 6~10 ID입니다. 실패 테스트 → 구현 → 영역 검사 → 대응표 행 갱신. 묶음이 끝나면 lane 브랜치에 작업자가 아니라 workflow 종료 뒤 메인이 커밋합니다.
    3. **리뷰**(sonnet·xhigh, lane 끝 1회): lane 전체 diff를 원본 대조·정확성·과대 판정 기준으로 봅니다.
    4. **수정**(opus·xhigh, 차단 항목이 있을 때 1회).
- 영역 소유: lane은 자기 영역 파일(`domains/<영역>.rs`, 영역 UI 모듈, 영역 테스트, 영역 QA)만 고칩니다. 공용 파일(`application.rs`, `lib.rs`의 모듈 목록, 공용 enum 루트, locale 카탈로그)은 추가만 하고, 추가 위치는 각 파일의 영역 블록 끝입니다.

### 2.3 통합 (메인)

1. lane workflow가 끝나면 메인이 lane worktree에서 검증 결과를 확인하고 선별 커밋합니다.
2. 메인이 lane 브랜치를 `to_rust_native`에 하나씩 병합합니다(`git merge --no-ff`). 충돌은 메인이 해결합니다.
3. 병합마다 게이트를 1회 실행합니다: 변경 crate 전체 테스트 대상 `--no-fail-fast -- --test-threads=4`(실제 App 검사 동시 수를 제한해 host 큐 포화 흔들림을 없앰), crate별 `cargo fmt --check`, 동결 remote-web Wasm check, lockfile 허용 범위 확인, 디스크 확인.
4. 일반 push 뒤 다음 wave의 lane은 새 HEAD에서 분기합니다. 끝난 worktree는 `git worktree remove`, target은 `cargo clean`으로 회수합니다.

## 3. wave 순서

| wave | lane (동시) | 범위 |
| --- | --- | --- |
| 0 | 없음(직렬) | 2.1 lane 경계, 프로필, fmt, target 정리 |
| 1 | shell · explorer-search · terminal-agent · editor+preview | 배치 24 잔여(단계 G와 F 잔여), 25, 27, 23+30 |
| 2 | git · settings | 배치 26, 28 |
| 3 | commands-ui | 배치 29와 앞 wave에서 진입만 남은 행, shell-89 |
| 4 | 메인 | 배치 31 구조·전체 게이트(편집기 장애 경계 설계 포함), 32·33은 사용자 허락 뒤 |

## 4. 유지하는 기준

- 완료 기준은 그대로입니다: 원본 TS 화면·상태·상호작용 대응 + 실제 앱 경로 + 해당 동작의 자동 검사. 원본 결함·내부 수치는 억지로 재현하지 않습니다.
- 작업자 공통 금지: GUI 실행, 사용자 데이터·OS 설정·클립보드·Keychain·휴지통(`tests/explorer-delete.rs` 실행 금지), 합성 OS 입력, 저장소 밖 탐색, git 상태 변경, 허용 밖 의존성.
- 모델: 사양·구현·수정 opus·xhigh, 리뷰 sonnet·xhigh(사용자 지시).
- 허락이 필요한 것은 보류 목록으로: shell-15(실제 사용자 데이터 경로), 배치 32·33, 사용자 실기.

## 5. 중단·재개

- "implement만 끝내고 멈춰": 진행 중 구현 작업자가 끝나는 즉시 workflow를 정지하고 리뷰 전 변경은 lane worktree에 미커밋으로 둡니다. 재개는 같은 script + `resumeFromRunId`(완료 작업자는 캐시). 재개 전에 script의 프롬프트 문자열을 바꾸면 캐시가 깨지므로, 추가 규칙은 아직 실행되지 않은 단계의 프롬프트에만 넣습니다.
- 소요 시간 질문은 정보 요청이며 중단 지시가 아닙니다.

## 6. 2026-11-30~12-01 운영에서 확인한 것

- lane은 영역 단위가 아니라 "남은 묶음 단위"로 그때그때 만듭니다(예: widgets-3, status-strings, shell-15, editor-defaults, boundary-2, followups-2). script는 `docs/utils/2026-11-09-native-lane-workflow.js` 하나이고 lane별 차이는 args의 `note`(메인 채택 결정, 소유 범위, 동시에 도는 다른 lane이 고치는 지점)와 `bundles`로 줍니다.
- 사용 한도: 2026-12-01에 주간 한도 1회와 5시간 한도 3회에 걸렸습니다. 5시간 창 하나에서 lane 3~4개를 약 1시간 반 돌리면 한도에 닿았습니다. 한도로 끝난 workflow는 한도가 풀린 뒤 같은 `scriptPath`, 글자 하나 다르지 않은 같은 `args`, `resumeFromRunId`로 다시 부르면 끝난 묶음은 캐시에서 오고 실패한 단계부터 실행됩니다. 중단된 작업자의 미커밋 변경은 worktree에 남아 다음 작업자가 이어 씁니다.
- 병합 순서: lane이 끝나는 대로 하나씩 병합하고 게이트를 돌립니다. 같은 `domains/*.rs`를 고치는 lane을 동시에 돌려도, 지시문에 서로의 소유 지점을 적어 두면 병합 충돌이 나지 않았습니다(2026-12-01의 7개 lane 모두 충돌 없음).
- 게이트 판정: 다른 lane이 빌드하는 부하에서 실패한 검사는 `timeout`을 걸어 단독으로 여러 번 다시 실행합니다. 단독에서도 통과와 실패가 섞이면 병합 전 빌드(다른 lane의 target)에서도 같은지 확인해 이번 병합의 탓인지 가릅니다. 흔들리는 검사는 건너뛰지 않고 원인 조사 lane을 따로 둡니다(2026-12-01의 3건은 제품 결함 2건과 검사 결함 1건이었습니다).
- 회수: `git worktree remove <절대 경로>`, `git branch -d lane/<이름>`, `cargo clean --target-dir <절대 경로>`. `cargo clean`이 디렉터리째 지우므로 삭제 명령을 따로 붙이지 않습니다. 셸 변수로 만든 경로를 지우는 명령은 실행 환경의 안전 검사가 막습니다.
- 문서 lane: 코드 없이 문서 하나를 만드는 일(실기 체크시트)도 같은 script로 돌리고 리뷰 단계가 명령·경로·기대 결과를 코드와 대조하게 했습니다. 리뷰가 기대 결과 오류 3건을 찾았습니다.
- 실행 파일 주의: 2026-12-01 shell-15 병합 뒤 `--data-dir` 없이 native 실행 파일을 켜면 실제 사용자 데이터와 실제 Keychain을 씁니다. 검사·캡처·개발 실행은 `--data-dir <절대 격리 경로>`를 첫 인자로 줍니다.

## 7. 2026-12-03 운영에서 확인한 것

- Workflow 도구의 `scriptPath`는 작업 디렉터리 안의 파일만 받습니다. lane 지시문은 `docs/utils/<날짜>-native-lanes/<lane>.json`에 두고, `bun docs/utils/2026-12-03-native-lane-script.ts <지시문> <출력>`으로 lane script에 지시문을 넣은 실행 script를 같은 폴더의 `target/`(git 무시)에 만들어 `scriptPath`로 넘깁니다. args를 따로 넘기지 않으므로 재개는 같은 `scriptPath`와 `resumeFromRunId`만으로 됩니다. 여러 lane에 같은 지시가 필요하면 지시문의 `commonNote`에 공통 문서 경로를 적습니다.
- 사용 한도: lane 4개를 약 4시간 돌려 5시간 한도에 닿았습니다(02:30경). 한도가 풀린 06:10에 workflow 4개가 스스로 중단된 단계부터 다시 실행됐고, 끝난 단계는 그대로였습니다. 재개 호출은 필요 없었습니다. 중단된 작업자의 미커밋 변경은 worktree에 남아 다시 시작한 작업자가 이어 씁니다.
- 같은 파일을 고치는 lane을 동시에 돌릴 때: 소유 지점을 지시문에 적어도 두 lane이 같은 이름의 타입·함수를 각각 만들 수 있습니다(`JoinedBoundary`, `show_request_joined`). 텍스트 충돌 없이 중복 정의로 합쳐지므로 병합 뒤 반드시 컴파일로 확인합니다. 공용으로 필요한 형태가 예상되면 지시문에 이름과 서명을 미리 정해 줍니다.
- "세 lane이 같은 코드를 글자 그대로 넣게" 한 지시는 rustfmt 줄바꿈 때문에 한 lane만 다른 형태가 됐습니다. 지시문에 넣는 코드는 그 crate의 rustfmt를 통과한 형태여야 합니다.
- 여러 lane이 같은 시각에 끝나면 통합용 worktree(`git worktree add <경로> -b integration/<이름> <HEAD>`)에서 차례로 병합·충돌 해결·`cargo check`를 한 뒤 메인에 `--no-ff`로 가져옵니다. 메인 작업 트리는 그동안 게이트를 돌릴 수 있습니다. 통합용 컴파일은 회수할 lane의 target을 씁니다.
- "끝에 추가만" 규칙을 지킨 검사 파일의 충돌은 `git show <ref>:<파일>`로 각 판을 꺼내 기준 파일이 접두사인지 확인한 뒤, 추가분을 이어 붙이고 최상위 이름 중복만 검사하면 됩니다.
- 작업자는 `rm`·`git rm`을 쓸 수 없으므로, 파일을 옮기는 lane은 고아 파일 목록을 QA에 남기고 메인이 참조 없음을 확인한 뒤 lane 브랜치에서 `git rm`합니다. 디렉터리 이동(`git mv`)이 중심인 작업은 lane으로 넘기지 않고 메인이 합니다.
- 게이트 script는 한 단계라도 실패하면 종료 코드 1로 끝납니다(2026-12-03 변경). 배경 실행의 완료 알림만 보지 말고 단계별 줄과 통과 수를 읽습니다.
- 병합 게이트 밖에 있던 검사에서 실패가 여럿 나왔습니다: 루트 workspace의 `cargo fmt`·`clippy`·`test`, remote-web `--features inspection` 테스트, TS `lint`·`format:check`. 공용 crate를 고친 lane 뒤에는 루트 workspace 검사도 함께 돌립니다(`docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`).
- 읽기 전용 감사처럼 lane script와 형태가 다른 일은 전용 workflow script를 씁니다(`docs/utils/2026-12-03-native-matrix-audit-workflow.js`: 묶음 큐와 동시 실행 수 제한, 결과는 schema로 반환해 메인이 문서로 정리).
- 넓게 바꾸는 구조 lane(31-A1, 54파일)을 다른 lane보다 먼저 병합해도 됩니다. 뒤에 병합한 lane(followups-4)에서 텍스트 충돌은 없었고, 옮겨진 필드를 옛 경로로 쓴 새 검사 코드 1곳이 컴파일 오류로 드러나 경로만 고쳤습니다. 병합 뒤 `cargo check --all-targets`를 게이트보다 먼저 돌리면 이런 곳이 1분 안에 보입니다.
- 부하 중 게이트에서 한 건만 실패하면 그 검사만 반복 실행해 재현합니다. 2026-12-03에는 실패 지점 앞에 값을 찍는 임시 출력을 넣고 30회 돌려 1회 재현했고(구분선 굵기 0.99999595), 원인을 고친 뒤 60회 통과를 확인했습니다. 임시 출력은 커밋하지 않습니다(`docs/bug/2026-12-03-font-picker-test-zoom-wait.md`).
- 애니메이션이 끝났는지를 변형된 사각형의 크기로 판단하는 검사는 f32 반올림 때문에 끝나기 직전 프레임을 "끝남"으로 볼 수 있습니다. 대기 조건에는 그 뒤에 단언할 값 자체(굵기, 색)를 넣습니다.
- lane이 만든 보조 script가 lane worktree의 절대 경로를 박아 두는 일이 두 lane에서 나왔습니다. 지시문에 "저장소 루트는 script 위치(`import.meta.dirname`) 기준으로 계산"을 적어 둡니다.
- 리뷰는 허락 범위도 봅니다. followups-4의 UI `Cargo.toml` 변경(검사 대상의 `required-features`)은 지시문에 있었지만 사용자 결정 5번의 범위(fork 경로 이동, workspace 통합) 밖이라 차단으로 판정됐고 되돌렸습니다. Cargo 파일을 고치는 일은 지시문에 넣기 전에 허락 근거를 확인합니다.
- 사용 한도로 멈춘 workflow는 세 번째에도 한도가 풀린 뒤 스스로 다시 돌았습니다(19:07경 멈춤, 21:15경 재개). 멈춘 동안 메인이 할 수 있는 병합·게이트가 있으면 그 전에 문서에 중단 시점 상태를 먼저 적습니다.
- 주간 한도는 5시간 한도와 다르게 끝납니다(2026-12-04). 작업자 호출이 "weekly limit … too far out to wait for"로 거절되면 workflow가 남은 단계를 모두 실패로 표시하고 완료됩니다. 끊긴 묶음의 변경은 worktree에 미커밋으로 남으므로, 메인이 그 worktree에서 clippy·검사·컴파일을 직접 돌려 "어디까지 됐는지"를 문서에 적어 둡니다. 재설정 뒤에는 `resumeFromRunId`로 다시 실행합니다.
- 같은 저장소의 lockfile을 메인이 갱신해도 실행 중인 lane에는 영향이 없습니다. lane worktree는 기준 커밋의 lockfile로 `--locked --offline` 빌드를 하고 옛 버전 소스는 registry 캐시에 남아 있습니다. 갱신 뒤에는 `cargo fetch --locked`로 새 소스를 받아 두어야 메인의 `--offline` 게이트가 돕니다.
- OpenCode에서 `anthropic/claude-opus-5-5#xhigh` subagent를 `pen_subagent`가 만든 준비 프롬프트로 처음 시작하면 "This model does not support assistant message prefill" 오류로 INVALID가 됩니다(2026-12-04 shell-settings·terminal-fonts 두 번). 같은 sessionID에 "이전 계약을 이어서 수행하고 assistant prefill을 쓰지 말라"는 사용자 메시지를 보내면 정상 실행됩니다. 오류 뒤에는 새 세션을 만들지 말고 같은 세션에 재시도 지시를 보냅니다.
- `sub-pen` 계약의 `ownedFiles`가 빈 배열이면 작업자가 쓰기 범위가 없는 것으로 판단해 파일을 만들지 못합니다(2026-12-04 rw-shell C1·rw-git F1·rw-settings H1 1차, 세션은 조사만 하고 종료). 최소 계약에도 대상 디렉터리 `ownedFiles`를 반드시 넣습니다. 반대로 프롬프트가 짧아도 `ownedFiles`·`checks`가 있으면 정상 시작한 예가 있습니다(같은 날 harness-writer-probe).
- DS4.1 작업자는 계약 프롬프트를 길게 쓰면 `pen_subagent`의 준비 입력과 바이트 단위로 달라져 native `subagent`가 "준비된 계약과 다릅니다"로 거절하는 일이 있습니다. 계약은 goal에 작업·worktree·지시문 줄 범위·QA 경로를 넣고 `ownedFiles`만 두는 짧은 형태로 만들고, 세부는 lane의 `prompts/<lane>.md`를 읽게 합니다.
- 2026-12-04 모델 지시: Anthropic 크레딧 소진 뒤 사용자가 "이후 모든 모델은 deepseek-v4.1-flash:1017만"이라고 정했습니다. 구현·수정·리뷰 모두 `ollama-cloud/deepseek-v4.1-flash:1017#max`를 쓰고, 리뷰는 같은 모델의 새 세션으로 합니다. 다른 모델로 자동 전환하지 않습니다.

## 8. 실행 환경(하네스)과 무관한 lane 절차

2026-12-04부터 절차의 정본은 `docs/GUIDE.md` 4절입니다(결과를 받아들이는 기준 4.3절과 게이트 표 4.5절 포함). 이 절은 그 세부와 배경이고, 두 문서가 다르면 GUIDE가 맞습니다.

이 절은 Workflow 도구가 없는 실행 환경에서도 같은 결과가 나오도록 lane 하나의 전 과정을 적은 것입니다. Workflow 도구가 있으면 3번을 `scriptPath` 한 번으로 대신합니다. 역할은 둘입니다: 메인(분해, 병합, 게이트, Git, 문서)과 작업자(lane worktree 안에서 구현·리뷰·수정). 작업자는 git 상태를 바꾸지 않습니다.

### 8.1 준비 (메인)

1. 지시문 원본을 씁니다: `docs/utils/<날짜>-native-lanes/<lane>.json`. 필드는 `base`(기준 커밋), `date`, `lanes`(동시에 도는 lane 이름), `lane.key`, `lane.root`(worktree 절대 경로), `lane.target`(cargo target 절대 경로), `lane.docs`(읽을 `docs/handoff/native-completion/` 문서), `lane.specs`, `lane.note`(배경, 메인 채택 결정, 소유 범위, 다른 lane이 고치는 지점), `lane.bundles[]`(`key`, `ids`, `brief`: 목표, 완료 조건, 검사)입니다. 여러 lane의 공통 지시는 `commonNote`에 문서 경로를 적습니다. 예시는 `docs/utils/2026-12-03-native-lanes/`의 파일들입니다.
2. 실행 script와 작업자 지시문 전문을 만듭니다: `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> docs/utils/2026-12-03-native-lanes/target/<lane>.js --prompts docs/utils/2026-12-03-native-lanes/prompts/<lane>.md`. 앞 파일은 Workflow 도구용, 뒤 파일은 사람이 읽거나 다른 도구의 작업자에게 그대로 줄 지시문입니다(단계 순서, 모델, 전문).
3. worktree를 만듭니다: `git worktree add /Users/hyunseokbyun/development/TAIDE-lanes/<lane> -b lane/<lane> <기준 커밋>`. 지시문의 `base`는 이 커밋과 같아야 합니다.

### 8.2 실행 (작업자)

1. 구현: `prompts/<lane>.md`의 구현 단계를 묶음 순서대로 하나씩 실행합니다. 단계마다 새 작업자 세션에 그 단계의 지시문 전체를 줍니다. 작업 위치는 lane worktree이고 cargo target은 lane 전용입니다. 뒤 묶음의 작업자는 앞 묶음의 미커밋 변경을 그대로 이어받습니다.
2. 리뷰: 구현과 다른 모델의 읽기 전용 작업자 하나가 기준 커밋 대비 전체 변경을 봅니다. 지시문의 "작업자 요약" 자리에 구현 단계가 돌려준 `bundle`·`idStatus`·`unresolved`를 넣습니다.
3. 수정: 리뷰가 `needs-fix`이거나 과대 판정을 지적했을 때만 구현 모델의 작업자 하나가 차단 항목을 고칩니다. 리뷰가 틀렸으면 근거와 함께 반박합니다.
4. 작업자가 중간에 끊기면(사용 한도, 오류) 같은 단계의 지시문을 새 작업자에게 다시 줍니다. 지시문 첫 단계가 "git status로 미커밋 변경을 확인하고 이어서 작업"입니다.

### 8.3 통합 (메인)

1. 결과 확인: 구현·리뷰·수정이 돌려준 JSON에서 판정, `unresolved`, `needsUserDecision`을 읽습니다. 메인이 정해야 하는 것은 원본 TS를 확인해 정하고 `docs/acknowledge/`에 적습니다.
2. lane 브랜치 커밋: worktree에서 `git status --short`로 목록을 보고 파일을 지정해 스테이징한 뒤 커밋합니다. 작업자가 지우지 못한 고아 파일이 QA에 적혀 있으면 참조가 없음을 확인하고 `git rm`합니다.
3. 병합: 메인 작업 트리에서 `git merge --no-ff lane/<lane>`. 기능표가 충돌하면 `bun docs/utils/2026-12-03-native-matrix-merge.ts lane/<lane> <lane 기준 커밋>`으로 lane이 바꾼 행만 가져옵니다. 끝에 추가만 한 검사 파일은 6·7절의 방법으로 이어 붙입니다. 병합 뒤 `cargo check --all-targets`(앱, UI는 `--features native-host,inspection`)로 중복 정의와 서명 불일치를 확인합니다.
4. 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh /Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-<날짜><순번>`. 모든 단계가 `0`이고 종료 코드 0이어야 합니다. 실패한 검사는 단독으로 세 번 다시 실행해 부하 탓인지 가르고, 단독에서도 흔들리면 원인을 찾습니다(건너뛰기·제한 시간 늘리기 금지). `scripts/`나 TS 설정을 바꿨으면 `bun run lint`와 `bun run format:check`도 실행합니다. 공용 crate(`crates/`)를 바꿨으면 루트 workspace의 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`도 실행합니다.
5. 푸시와 회수: 게이트 통과 뒤 `git push origin to_rust_native`. 그 뒤 `git worktree remove <절대 경로>`, `git branch -d lane/<lane>`, `cargo clean --target-dir <target 절대 경로>`.
6. 문서: `docs/PROCESS.md` 체크리스트, 기능표 머리말의 집계(`bun docs/utils/2026-11-30-native-matrix-count.ts --areas`), `docs/HANDOFF.md`의 현재 상태를 맞춥니다.

### 8.4 동시 실행과 모델

- 동시에 도는 작업자는 4개까지입니다. 같은 파일을 넓게 고치는 lane(예: 편집기 상태 이동, clippy 정리)은 단독으로 돌립니다.
- 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 구현과 다른 모델로 합니다. 이 저장소의 합의는 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다(`docs/acknowledge/2026-11-30-native-workflow-policy.md`). 다른 환경에서는 그 역할 구분을 지킵니다.
- 메인은 구현을 직접 하지 않습니다. 예외는 디렉터리 이동 같은 Git 작업, 게이트가 찾은 한두 줄 수정, 문서입니다.
