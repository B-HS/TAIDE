# HANDOFF — 2026-12-25 11:00 (v0.5.0 정식 출시 완료. 사용자 실사용 확인과 다음 버전 대기)

> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"는 `docs/GUIDE.md`, 날짜별 기록은 `docs/PROCESS.md`("새 기기에서 이어감" 줄 아래)입니다.
> 이전 HANDOFF 는 git 에 있습니다: `git show 14f35cd2:docs/HANDOFF.md`(2026-12-17 스냅샷에 갱신을 더한 것. 완료 표와 결정 표 전문).
> 갱신(2026-12-26 12:40): 사용자 지시로 `to_rust_native` 를 `dev` 와 `main` 에 fast-forward 로 병합했습니다. 이제 기본 브랜치가 Rust 앱의 코드이고, 작업은 `dev` 에서 이어 갑니다(`docs/acknowledge/2026-08-06-git-workflow.md` 4절). 그 앞의 상태(2026-12-25 11:00): `v0.5.0` 을 정식으로 공개했습니다(태그 `dffb1825`). 진행 중인 lane 과 worktree 는 없습니다. 빌드 캐시를 모두 지웠으므로 화면 드라이버는 다시 빌드해야 합니다. 다음 일은 사용자가 앱을 쓰며 찾은 것과 다음 버전 후보(`docs/quality-assurance/2026-12-23-native-function-audit.md` 3절, `2026-12-25-native-release-verify.md` 3절)입니다. 그 앞의 상태(10:00): `fix-desktop-40`·`41`·`42` 를 모두 병합했습니다(`ea379649`). 수정 lane 은 더 없습니다. 남은 것은 CI 확인, 버전과 노트의 사용자 확인, 출시입니다. 그 앞의 상태(07:35): 전체 재확인이 끝났습니다(`docs/quality-assurance/2026-12-25-native-release-verify.md`). 고친 결함 68건 중 65건 확인, 새 결함 가운데 출시 전에 고칠 것은 `fix-desktop-40`(실행 중)·`41`(실행 중)·`42`(지시문 준비, 사용자의 auto 모드 해제 뒤 실행)로 나눴습니다. 세 lane 을 병합하면 버전 확정과 출시입니다. 그 앞의 상태(07:00): `63ccd04b` 의 CI 가 모두 통과했습니다. 메인이 직접 눌러 찾기 창의 결함 두 건을 새로 찾아 `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-40-final.md` 에 적었으므로 `fix-desktop-40` 은 꼭 필요합니다. 재확인 실행은 auto 모드에서 거절됐고 사용자의 모드 전환을 기다립니다. 재확인에서 더 나오는 것은 `fix-desktop-41` 이 받습니다. 그 앞의 상태(12-25 01:50): PR 6개를 모두 병합했습니다(`dbadfb2c`, 게이트 `gate-1224d` 통과). 남은 것은 고친 결함 68건의 재확인(`docs/utils/2026-12-24-native-release-verify.js`), 필요하면 `fix-desktop-40`, 버전 확정과 출시입니다. 재확인은 사용자가 auto 모드를 벗어나야 띄울 수 있습니다. 그 앞의 상태(12-24 밤): `fix-desktop-39` 의 결함 7건은 맥 대신 PR 다섯 개로 고쳤습니다(`docs/quality-assurance/2026-12-24-native-fix-39.md`). 맥에 준비해 둔 39 는 띄우지 않습니다. 남은 것은 고친 결함 65건의 재확인, `fix-desktop-40`, 버전 확정과 출시입니다. 그 앞의 상태(12-24 02:10): 2·3차 lane 11개를 모두 병합하고 푸시했습니다(`9fff3844`). 남은 것은 `fix-desktop-39`, 출시 직전 재확인, `fix-desktop-40` 이고, 사용자가 auto 모드를 벗어나면 띄웁니다. 자세한 것은 `docs/PROCESS.md` 의 "마지막 실행" 줄입니다. 그 앞의 상태(12-23 23:30): 2차 lane 가운데 27·28·30·31·32 를 병합했고 33 이 남았습니다. 출시 전 기능 점검(`docs/quality-assurance/2026-12-23-native-function-audit.md`)에서 찾은 결함을 3차 lane 34~38 이 고치고 있습니다. 상태와 실행 번호는 `docs/PROCESS.md`의 "2차 실행", "3차 실행" 줄입니다. 그 앞의 상태(20:45): 원래 기기(`/Users/hyunseokbyun/development/TAIDE`, 18코어, 메모리 128GiB)에서 1차 lane `fix-desktop-25`·`26`·`29` 를 병합했습니다(마지막 게이트 `gate-1223b`, `edb2c057`). 2차 lane 여섯 개는 20:41에 네 갈래로 시작해 돌고 있습니다(실행 번호는 `docs/PROCESS.md`의 "2차 실행" 줄). 밤사이 메인이 실제 언어 서버와 셸로 눌러 보고 출시를 막는 결함을 더 찾았습니다(`docs/quality-assurance/2026-12-23-native-driver-smoke.md`). 아래 0.1절의 lane worktree 되살리기와 3.2절은 끝난 일입니다.

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`, 이 문서, `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 17~18절을 읽습니다.
2. 실제 상태를 확인하고, 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`, `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - `bun docs/utils/2026-11-30-native-matrix-count.ts --areas`
    - `gh run list --branch dev --limit 3`
3. 8절의 할 일을 위에서부터 진행합니다.

### 0.1 다른 기기에서 시작할 때

`<저장소>` 는 그 기기의 저장소 절대 경로이고, lane 작업 공간은 `<저장소>-lanes` 입니다(script 가 이 이름을 씁니다).

1. 저장소를 받습니다: 새로 clone 하거나 `git fetch origin`, `git switch dev`, `git pull --ff-only`.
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
| `fix-desktop-22`(2026-12-22 저녁, 원래 기기) | 병합 `66d8d968`. 2초 주기 배치 저장과 저장 실패 재시도, 종료 저장이 한 단계의 실패 뒤에도 남은 초안·위치·배치를 저장. 게이트 `gate-1222f` 21단계 0(앱 1790·UI 1275·공용 579), 루트 workspace 2217 통과. 기능표 631행 |
| `14f35cd2` 의 CI | run 50985974795 전체 통과(`rust`, `native` 묶음 4개) |
| release 용 빌드 확인 | run 50985973799(`workflow_dispatch`, `14f35cd2`) 통과. 서명 확인, 공증 `Accepted`, staple 까지 로그로 확인. `TAIDE-native.zip` 약 29MB. 태그와 release 는 만들지 않음 |
| 기능표 | 630행: 완료 592, partial 12, 해당 없음 26 |

`to_rust_native` 의 제품 코드는 게이트를 통과한 `3f6b2323` 과 같습니다. 그 뒤의 커밋은 문서뿐입니다.

### 3.2 멈춘 lane 두 개

둘 다 기준은 `3f6b2323` 이고 병합하지 않았습니다. 상세한 재개 정보는 각 지시문(`docs/utils/2026-12-13-native-fix-lanes/<lane>.json`)의 "다시 시작할 때" 절에 있습니다.

| lane | 원격 브랜치 | 상태 | 남은 것 |
| --- | --- | --- | --- |
| `fix-desktop-22`(2초 주기 배치 저장, 원본과 생명 주기 동작 대조) | 원격 `lane/fix-desktop-22` `066e9772`(끊긴 시점의 것) | 2026-12-22 21:27 병합 완료(`66d8d968`, 게이트 `gate-1222f`). 이 표에서 빠질 항목 | 원격 브랜치 삭제(사용자에게 물은 뒤) |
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
- lane 실행 script(`TAIDE_LANE_MACHINE_NOTE=<기기 메모 절대 경로>` 는 cargo 가 PATH 에 없는 기기에서만 앞에 붙임. 이 맥에서는 붙이지 않음): `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <저장소>/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts <저장소>/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.prompts.md`. 결과 확인은 `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`.
- CI(`ci.yml`): `changes` → `rust`, `native` 묶음 4개. 문서만 바꾼 push 는 둘 다 건너뜁니다. `frontend` job 은 없습니다. 새 push 는 실행 중인 CI 를 취소합니다.
- 빌드할 기기가 없을 때 GitHub 의 macOS runner 로 lane 을 검사하는 길(시도하지 않음): lane 브랜치에서 `dev` 로 draft PR 을 열면 `ci.yml` 이 `pull_request` 로 돕니다. `lane/*` 브랜치에 push 하는 것만으로는 돌지 않습니다.
- release(`release.yml`): `v*` 태그나 `workflow_dispatch` 로 실행. 태그 규칙은 숫자 4 금지, `native/taide-native-app/Cargo.toml` 의 version 과 일치, `docs/release-notes/<태그>.md` 존재. 산출물은 서명·공증된 `TAIDE-native.zip` 이고 draft release 로 만들어집니다.
- `node_modules/` 는 git 이 무시하는 남은 폴더입니다. Monaco 원본을 읽을 때만 씁니다(`docs/utils/2026-12-22-native-snippet-oracles/`). 화면 비교가 끝나면 지워도 됩니다(사용자에게 알리고 지움).

## 8. 다음 할 일

1. (완료, 2026-12-22 20:15) 원래 기기에서 0.1절의 준비를 마쳤습니다.
2. (완료, 2026-12-22 21:36) `fix-desktop-22` 병합, 게이트, 루트 workspace 검사.
3. (완료, 2026-12-22 22:25) `fix-desktop-24`(Finder·Dock 실행 때의 PATH 보정) 병합 `4e557d6c`, 게이트 `gate-1222g`, 루트 workspace 2234 통과.
4. 원격의 `lane/fix-desktop-22`·`lane/fix-desktop-23` 을 지워도 되는지 사용자에게 묻고 지웁니다(두 lane 모두 병합됨).
5. (진행 중) 주요 화면을 원본(`old-taide`)과 비교하고 고칩니다. 결과와 lane 배정은 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`, 비교 도구는 `docs/utils/2026-12-22-native-screen-driver/README.md`, 진행은 `docs/PROCESS.md` 의 "주요 화면 원본 대조" 줄입니다.
    - (완료) 1차: `fix-desktop-25`(LSP 능력), `fix-desktop-26`(공통 부품), `fix-desktop-29`(큰 이미지·HWP), 편집기 재대조
    - (실행 중, 2026-12-23 20:41 시작) 2차: 27 셸, 28 설정, 30 사이드바·Git, 31 터미널·미리보기 화면, 32 편집기 본문, 33 언어 기능 결함과 편집기 위젯. 사용자가 auto 모드를 벗어난 상태에서 `Workflow({scriptPath})` 로 `docs/utils/2026-12-13-native-fix-lanes/target/wave2-{a,b,c,d}.js` 네 개를 함께 띄움(a 32, b 33, c 28 → 27, d 31 → 30). `target/` 이 없으면 `2026-12-03-native-lane-script.ts` 로 lane script 를 만든 뒤 `2026-12-23-native-lane-chain.ts` 로 합침. 기준 브랜치 `wave2-base`(`edb2c057`, 로컬), worktree 는 `TAIDE-lanes/fix-desktop-<번호>`, 결과 확인은 `2026-12-04-native-lane-acceptance.sh <lane> wave2-base`
    - 고친 뒤 같은 화면을 다시 찍어 비교하고, 끝나면 비교에 쓴 것(원본 실행용 worktree `old-taide-run` 과 target, `~/Library/Application Support/net.gumyo.taide.parity`, Vite 개발 서버)을 정리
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
