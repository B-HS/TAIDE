# HANDOFF — 2026-12-22 15:45 (TS·Tauri 제거 뒤, 정식 출시 전. lane 두 개가 중단된 상태)

> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"는 `docs/GUIDE.md`, 날짜별 기록은 `docs/PROCESS.md`("새 기기에서 이어감" 줄 아래)입니다.
> 이전 HANDOFF 는 git 에 있습니다: `git show 14f35cd2:docs/HANDOFF.md`(2026-12-17 스냅샷에 갱신을 더한 것. 완료 표와 결정 표 전문).
> 갱신(2026-12-22 21:25): 원래 기기(`/Users/hyunseokbyun/development/TAIDE`, 18코어, 메모리 128GiB)에서 이어받아 두 lane 을 끝냈습니다. `fix-desktop-23` 은 병합·게이트(`gate-1222e`)·푸시(`fb30fb50`)·회수까지 끝났습니다. `fix-desktop-22` 는 실행과 검수가 끝나 lane 커밋 `dd4ffc50`(이 기기의 로컬 브랜치 `lane/fix-desktop-22`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-22`)까지 됐고 **병합 전**입니다. 21:23 에 사용자가 모델을 바꾸려고 잠시 멈추라고 해서 여기서 멈췄습니다. 실행 중인 작업은 없습니다. 다음 한 걸음은 8절 2번(병합)입니다.

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`, 이 문서, `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 17~18절을 읽습니다.
2. 실제 상태를 확인하고, 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`, `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - `bun docs/utils/2026-11-30-native-matrix-count.ts --areas`
    - `gh run list --branch to_rust_native --limit 3`
3. 8절의 할 일을 위에서부터 진행합니다.

### 0.1 다른 기기에서 시작할 때

`<저장소>` 는 그 기기의 저장소 절대 경로이고, lane 작업 공간은 `<저장소>-lanes` 입니다(script 가 이 이름을 씁니다).

1. 저장소를 받습니다: 새로 clone 하거나 `git fetch origin`, `git switch to_rust_native`, `git pull --ff-only`.
2. 도구: Rust stable(이 기기에서는 1.100.1)과 rustfmt·clippy, bun, `gh` 로그인. 검사가 `--offline` 이므로 루트와 `native/` crate 6개의 manifest 마다 `cargo fetch --locked` 를 한 번 실행합니다.
3. 원본 참조 worktree: `git worktree add --detach <저장소>-lanes/old-taide origin/old-taide`
4. lane worktree: 아래 두 줄이 끊긴 작업자의 변경을 미커밋 상태로 되살립니다(2026-12-22 에 `fix-desktop-23` 으로 시험해 같은 트리를 확인). `fix-desktop-23` 도 이름만 바꿔 같습니다.
    - `git worktree add -b lane/fix-desktop-22 <저장소>-lanes/fix-desktop-22 3f6b2323`
    - `git -C <저장소>-lanes/fix-desktop-22 cherry-pick -n origin/lane/fix-desktop-22`
5. 실행 script 를 만듭니다(`target/` 은 git 이 무시). 명령은 7절에 있습니다. `TAIDE_LANE_MACHINE_NOTE` 는 cargo 가 PATH 에 없는 기기에서만 그 기기용 메모를 새로 써서 줍니다. 저장소에 있는 `2026-12-22-native-lane-machine-note.md` 는 `/Users/woka` 기기 전용입니다.
6. Claude Code 에서는 사용자가 그 기기의 `.claude/settings.local.json` 에 `Workflow` 허용을 넣고, auto 모드를 잠깐 벗어난 상태에서 `Workflow({scriptPath: "<저장소>/docs/utils/2026-12-13-native-fix-lanes/target/fix-desktop-22.js"})` 를 실행합니다. 이전 실행의 `resumeFromRunId` 는 쓸 수 없습니다.

이전 기기(`/Users/hyunseokbyun/development/TAIDE`)로 돌아간다면 그곳의 `fix-desktop-20`·`fix-frontend-1` worktree 는 이미 병합된 lane 의 빈 준비물이라 버려도 됩니다. 지우기 전에 미커밋 변경이 없는지 봅니다.

## 1. 프로젝트

TAIDE 는 Rust(egui)로 만든 macOS 데스크톱 IDE 입니다. 2026-12-22 에 이전 앱(Tauri + React/TypeScript)의 코드를 저장소에서 모두 지웠습니다. 저장소에는 `native/`(화면과 앱)와 `crates/`(공용 코드)만 있습니다. 원본은 원격 브랜치 `old-taide`(= `v0.3.0`, `326d5a35`)에 있고, 이 기기에서는 worktree `/Users/woka/personal-repo/TAIDE-lanes/old-taide` 로 봅니다(읽기 전용).

## 2. 목표와 순서

사용자가 정한 순서입니다(2026-12-22). beta 와 출시 전 직접 확인은 없습니다.

1. (완료) 남은 원본 대조 항목 `fix-desktop-20`
2. (완료) TS·Tauri 코드 제거
3. (완료) release 용 빌드 확인
4. (중단됨) 흔들리는 검사 정리, 그리고 제거 중에 찾은 주기 배치 저장 누락 수정
5. 주요 화면을 원본과 비교하고 수정
6. 출시 준비와 정식 release(공개 직전에 버전과 release 노트를 사용자에게 한 번 확인받음)
7. 사용자가 출시된 앱을 실사용하며 한 번에 직접 확인하고, 피드백은 다음 버전에서 고침

## 3. 상태

1~3단계가 끝났고 4단계의 lane 두 개를 돌리던 중 멈췄습니다. 2026-12-22 15:35 에 작업 기기(`/Users/woka/personal-repo/TAIDE`, 메모리 18GiB)가 강제로 다시 시작됐고, 사용자는 메모리 부족 때문으로 보고 이 기기에서는 빌드를 이어 가지 않기로 했습니다. 실행 중인 작업은 없습니다. 작업자의 미커밋 변경은 lane 브랜치에 커밋해 모두 푸시했습니다.

### 3.1 끝난 것

| 항목 | 결과 |
| --- | --- |
| `fix-desktop-20`, `fix-frontend-1` | 병합 `4e1b6c59`, `ec0f0336` |
| TS·Tauri 코드 제거 | 병합 `1988093b`, `da1a7e30`. 게이트 `gate-1222d`(`3f6b2323`) 21단계 0, 앱 1826·UI 1275·공용 579 통과, 루트 workspace 2211 통과 |
| `fix-desktop-23`(2026-12-22 저녁, 원래 기기) | 병합 `fb30fb50`. 쉬지 않던 대기 반복 11곳, minimap·peek 닫힘 검사의 흔들림 수정(제품 코드 변경 없음). 게이트 `gate-1222e` 21단계 0, 앱 1778·UI 1275·공용 579 통과 |
| `14f35cd2` 의 CI | run 50985974795 전체 통과(`rust`, `native` 묶음 4개) |
| release 용 빌드 확인 | run 50985973799(`workflow_dispatch`, `14f35cd2`) 통과. 서명 확인, 공증 `Accepted`, staple 까지 로그로 확인. `TAIDE-native.zip` 약 29MB. 태그와 release 는 만들지 않음 |
| 기능표 | 630행: 완료 592, partial 12, 해당 없음 26 |

`to_rust_native` 의 제품 코드는 게이트를 통과한 `3f6b2323` 과 같습니다. 그 뒤의 커밋은 문서뿐입니다.

### 3.2 멈춘 lane 두 개

둘 다 기준은 `3f6b2323` 이고 병합하지 않았습니다. 상세한 재개 정보는 각 지시문(`docs/utils/2026-12-13-native-fix-lanes/<lane>.json`)의 "다시 시작할 때" 절에 있습니다.

| lane | 원격 브랜치 | 상태 | 남은 것 |
| --- | --- | --- | --- |
| `fix-desktop-22`(2초 주기 배치 저장, 원본과 생명 주기 동작 대조) | 원격 `lane/fix-desktop-22` `066e9772` 는 끊긴 시점의 것. 끝난 결과는 이 기기의 로컬 브랜치 `lane/fix-desktop-22` `dd4ffc50`(원격에 올리지 않음: 원격 브랜치와 갈라져 있어 덮어써야 하므로) | 2026-12-22 21:22 실행 완료. 리뷰 pass(차단 0), 기계 확인 통과, lane 커밋 `dd4ffc50`(18개 파일). 주기 저장·저장 실패 재시도·저장 순서, 종료 저장이 첫 실패 뒤에도 남은 저장을 실행. 메인이 찾은 멈춤은 검사 도우미 결함으로 확정되어 고쳐짐 | 메인 작업 트리에서 `git merge --no-ff lane/fix-desktop-22 -m "merge(native): fix-desktop-22 lane 병합"`(사용자 승인 창) → 앱 `cargo check --all-targets`(기본과 `--features inspection`) → 게이트 `gate-1222f` → 루트 workspace 검사(7절, 공용 crate 변경) → 푸시 → CI 확인 → 회수. `fix-desktop-23` 과 같은 검사 파일(`application-commands-tests.rs` 등)을 한 줄씩 고쳐 충돌이 날 수 있음 |
| `fix-desktop-23`(흔들리는 앱 검사) | `lane/fix-desktop-23` `cf0eda89`(원격에 남아 있음) | 2026-12-22 21:18 병합 완료(`fb30fb50`, 게이트 `gate-1222e`). 이 표에서 빠질 항목 | 원격 브랜치 삭제(사용자에게 물은 뒤) |

`fix-desktop-22` 가 출시를 막는 항목입니다. 지금 `to_rust_native` 의 앱은 정상 종료나 프로젝트 닫기 때만 탭과 분할 배치를 저장하므로, 강제 종료되면 마지막 저장 뒤의 배치 변경을 잃습니다.

이 lane 의 앱 검사 2건이 주기 저장만 연결한 상태에서 60초를 넘겨 끝나지 않았고, 마지막 수정 뒤의 공용 검사도 504초 동안 끝나지 않은 채 기록이 끊겼습니다. 교착인지 기기 부하인지 가려지지 않았습니다. 다른 빌드가 없는 상태에서 공용 검사부터 돌려 가립니다.

갱신(2026-12-22 20:07, 원래 기기에서 다른 빌드 없이 확인): 공용 검사 `periodic_layout_flush_recovery` 는 6개 모두 통과합니다(5회 연속, 0.14초). 504초 미종료는 재현되지 않았습니다. 앱 검사 `layout_autosave` 7개는 5 통과, 1 실패, 1 멈춤입니다. 실패(`실제_app_저장에_실패한_배치는_…`)는 단독으로도 `application-layout-autosave-tests.rs:367` 에서 `left: 2, right: 1` 입니다. 멈춤(`실제_app_정상_종료가_없어도_…`)은 40분이 지나도 끝나지 않았고, 스택에서 검사 thread 가 `hold_changes` → `block_on(begin_owned_mutation)` 에서 기다립니다(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/fix-desktop-22-hang/sample-1.txt`). mutation guard 를 쥔 쪽이 놓지 않는 실제 멈춤입니다. 지시문 note 끝의 "2026-12-22 20:10 원래 기기에서 메인이 확인한 것" 절에 할 일의 순서가 있습니다.

## 4. 사용자 결정 (이번 세션)

| 결정 | 기록 |
| --- | --- |
| beta 없음, 출시 전 직접 확인 없음, 바로 정식 출시 | `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md` |
| TS·Tauri 코드 전부 제거, 기존 코드는 `old-taide` 브랜치에 보존, `main` 은 지우지 않음 | 같은 문서 |
| Windows·Linux 단축키 겹침은 고치지 않고 키 설정 화면의 충돌 표시로 둠 | 같은 문서 |
| 서명·공증은 GitHub Actions 에 있는 것을 그대로 씀 | `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 17절 |
| 그 세션에서는 opencode 를 쓰지 않음(세션 한정) | 같은 절 |

그 전의 결정(원격 삭제, 텍스트 형식의 기본 열기, slot 헤더 끌기, 메뉴 아이콘 제거, AI provider 추가, 새 단축키 11개)은 `docs/acknowledge/` 에 있고 그대로 유효합니다.

## 5. 일하는 규칙

`docs/GUIDE.md` 2~4절이 정본입니다. 이번 세션에서 확인한 것만 적습니다.

- 작업자는 Workflow 도구로만 실행합니다(구현·수정 opus·xhigh, 리뷰 sonnet·xhigh). auto 모드에서는 실행이 거절되므로 사용자가 `Shift+Tab` 으로 잠깐 벗어난 뒤 실행하고 바로 되돌립니다. 모드 전환 횟수를 줄이려고 함께 돌릴 수 있는 lane 은 묶어서 한 번에 띄웁니다.
- 메인 작업 트리의 `git merge` 는 승인 창에서 기다릴 때가 있습니다(2026-12-22 에 64분, 30분). 병합 시각을 사용자에게 미리 알립니다.
- 원본은 이제 `old-taide` worktree 에서 읽습니다. lane 지시문의 예외 문장에 그 경로를 넣습니다(`fix-desktop-22.json` 이 최근 예).
- lane 두 개가 함께 빌드하고 앱 검사를 돌리던 중 기기가 멈췄습니다(부하 평균 최고 55). 메모리 18GiB 기기에서 게이트 하나만 돌리는 것은 같은 날 세 번 통과했습니다. 빌드하는 작업을 겹치기 전에 메모리 여유를 봅니다.

## 6. 사용자 확인이 남은 것

정식 release 뒤에 한 번에 합니다. 그 전에 나눠 묻지 않습니다. 항목은 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(U~X절이 최근 것)에 있고, 넘길 때 실사용 순서의 목록 하나로 모읍니다.

- 새 단축키 11개(W절), 한글 조합 중 단축키, 비디오·오디오 재생, 터미널 Option 키, Anthropic·Gemini 실제 키, 이전 데이터 왕복
- 이 기기에는 이전 TAIDE 도 그 데이터도 없습니다(2026-12-22 확인).

## 7. 환경과 명령

- 아래 경로와 시간은 `/Users/woka` 기기의 것입니다. 다른 기기에서는 경로를 바꿔 읽습니다(0.1절). 이 기기의 worktree 와 `targets/`(약 19GB), `logs/` 는 남아 있고, 이어받는 데 필요하지 않습니다.
- 원래 기기(2026-12-22 저녁부터 여기서 작업): macOS 27.2, 18코어, 메모리 128GiB. 저장소 `/Users/hyunseokbyun/development/TAIDE`, lane 작업 공간 `/Users/hyunseokbyun/development/TAIDE-lanes/`(`old-taide`, `fix-desktop-22`, `fix-desktop-23`, `logs/`, `targets/`). cargo 는 PATH 에 있습니다(1.100.0, `env PATH=…` 불필요, 기기 메모도 불필요). 게이트는 이 기기에서 6~8분입니다. `.claude/settings.local.json` 에 `Workflow` 허용이 있습니다.
- 기기: macOS 27.2.1, Apple M3 Pro 11코어, 메모리 18GiB. 저장소 `/Users/woka/personal-repo/TAIDE`, 브랜치 `to_rust_native`, lane 작업 공간 `/Users/woka/personal-repo/TAIDE-lanes/`(`logs/`, `targets/`).
- cargo 는 셸 PATH 에 없습니다. 앞에 `env PATH=/opt/homebrew/opt/rustup/bin:/Users/woka/.bun/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin` 를 붙입니다(Homebrew `rustup`, Rust 1.100.1).
- 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`(21단계, 이 기기에서 13~20분. 다음 로그 이름은 `gate-<월일><순번>`).
- 공용 crate 를 고친 병합: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --no-fail-fast --locked --offline`(2026-12-22 기준 2211 통과).
- UI crate 를 고친 병합: 위 게이트 외에 `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir /Users/woka/personal-repo/TAIDE-lanes/targets/nodebug --no-fail-fast`(CI 와 같은 설정).
- 포장: `bash scripts/package-native.sh [--target-dir <절대 경로>]`. 앱 실행: `./start.sh`(격리 데이터).
- lane 실행 script: `TAIDE_LANE_MACHINE_NOTE=<기기 메모 절대 경로> bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <저장소>/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts <저장소>/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.prompts.md`. 결과 확인은 `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`.
- CI(`ci.yml`): `changes` → `rust`, `native` 묶음 4개. 문서만 바꾼 push 는 둘 다 건너뜁니다. `frontend` job 은 없습니다. 새 push 는 실행 중인 CI 를 취소합니다.
- 빌드할 기기가 없을 때 GitHub 의 macOS runner 로 lane 을 검사하는 길(시도하지 않음): lane 브랜치에서 `to_rust_native` 로 draft PR 을 열면 `ci.yml` 이 `pull_request` 로 돕니다. `lane/*` 브랜치에 push 하는 것만으로는 돌지 않습니다.
- release(`release.yml`): `v*` 태그나 `workflow_dispatch` 로 실행. 태그 규칙은 숫자 4 금지, `native/taide-native-app/Cargo.toml` 의 version 과 일치, `docs/release-notes/<태그>.md` 존재. 산출물은 서명·공증된 `TAIDE-native.zip` 이고 draft release 로 만들어집니다.
- `node_modules/` 는 git 이 무시하는 남은 폴더입니다. Monaco 원본을 읽을 때만 씁니다(`docs/utils/2026-12-22-native-snippet-oracles/`). 화면 비교가 끝나면 지워도 됩니다(사용자에게 알리고 지움).

## 8. 다음 할 일

1. (완료, 2026-12-22 20:15) 원래 기기에서 0.1절의 준비를 마쳤습니다.
2. (다음 한 걸음) `fix-desktop-22` 를 병합합니다(3.2절의 순서). 병합 명령은 사용자 승인 창에서 기다립니다. 게이트에서 실패가 나오면 `docs/PROCESS.md` 의 "병합 게이트에서 먼저 의심할 곳" 줄을 봅니다.
3. `fix-desktop-24`(Finder·Dock 실행 때의 PATH 보정을 새 의존성 없이 재구현)의 지시문을 쓰고 실행합니다. 결정과 근거는 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 19절입니다. 기준은 `fix-desktop-22` 병합 뒤의 HEAD 입니다. 출시를 막는 항목으로 봅니다(출시된 앱은 Finder 에서 띄우므로 PATH 로 찾는 LSP 서버와 `claude` CLI 를 찾지 못할 수 있음).
4. 병합이 끝나면 원격의 `lane/fix-desktop-22`·`lane/fix-desktop-23` 을 지워도 되는지 사용자에게 묻고 지웁니다. `fb30fb50`(`fix-desktop-23` 병합분)의 CI run 51055484374 는 멈춘 시점에 실행 중이었고(`rust`·`native (ui)` 통과, 나머지 진행 중), 이 문서 push 가 그 실행을 취소하므로 다음 실행의 결과로 확인합니다.
5. 주요 화면을 원본(`old-taide`)과 비교하고 고칩니다. 먼저 볼 후보는 `docs/PROCESS.md` 의 "고치지 않고 남긴 후보(주요 화면 원본 비교 때 다룸)" 줄입니다. 원본 앱을 빌드해 함께 띄워야 합니다.
6. 출시 준비: `native/taide-native-app/Cargo.toml` 의 version(지금 0.1.0)과 lockfile 을 출시 버전으로 올리고, 노트 초안 `docs/release-notes/v0.5.0.md` 를 확정합니다. 버전 0.5.0 은 메인의 제안이고 사용자 확인 전입니다.
7. 버전과 노트를 사용자에게 보여 주고 확인받은 뒤 태그를 올려 정식 release 를 공개합니다. 이어서 6절의 직접 확인 목록을 하나로 모아 넘깁니다.

## 9. 문서 지도

`docs/README.md` 가 전체 지도입니다. 자주 쓰는 것만 적습니다.

| 문서 | 내용 |
| --- | --- |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본. 604개 중 592개 완료) |
| `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` | 게이트 기록 |
| `docs/quality-assurance/2026-12-22-native-lane-*.md` | 이번 세션 lane 의 결과와 테스트 부채(`fix-desktop-22`·`23` 의 것은 아직 없음) |
| `docs/handoff/native-completion/90-new-session-prompt.md` | 새 세션의 첫 메시지로 붙여 넣는 프롬프트 |
| `docs/bug/2026-12-22-*.md` | 이번 세션에 찾은 결함 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 배치 31~33 의 절차와 상태 |
| `docs/deployment.md` | release 절차 |
| `docs/release-notes/v0.5.0.md` | 다음 release 노트 초안 |
