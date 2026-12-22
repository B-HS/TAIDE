# 2026-12-22 native lane fix-desktop-24 1/1: login-path

- 대상 ID: a24-read-login-path, a24-bounded-shell, a24-startup-order, a24-path-consumers
- 기능표 행: shell-103(Finder·Dock 실행 때의 PATH 보정, 이 묶음에서 새로 등록)
- 버그 문서: `docs/bug/2026-12-22-native-finder-launch-short-path.md`
- 약칭: INFRA = `crates/taide-infra/src`, APP = `native/taide-native-app/src`
- 원본 = `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0, 326d5a35)의 `src-tauri/src/lib.rs` 798·896~905행과 외부 crate `fix-path-env`(c4c45d5)의 `fix_vars`. 코드는 옮기지 않고 새로 구현했습니다.
- GUI는 실행하지 않았습니다. 실제 Finder 실행은 6절 사용자 실기입니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| a24-read-login-path | fixed | INFRA `login_path.rs` `read`·`shell_or_default`·`LoginPathError`, `lib.rs` 모듈 줄(`#[cfg(unix)]`) | INFRA `login_path::tests` 16개 가운데 값 읽기·인자와 환경·나뉘어 온 출력·실패 8종·없는 셸과 홈·기본 셸, 실제 `/bin/zsh`·`/bin/bash` |
| a24-bounded-shell | fixed | 같은 파일 `spawn`(setsid)·`collect`(비차단 읽기와 poll)·`finish`·`reap`, `owned_child.rs`는 `exit_success_unreaped`(거두지 않고 0 종료인지 봄, 9.2절)와 문서 주석 한 줄(세션 leader도 대상) | 같은 모듈의 끝나지 않는 셸·값을 낸 뒤 끝나지 않는 셸·배경 프로세스·먼저 끝난 셸·끝없는 출력·단말(pty) 검사 |
| a24-startup-order | fixed | APP `main.rs` `apply_login_path`(22행)와 호출(81행) | `tests/startup-login-path.rs` 4개(실제 앱 실행 파일) |
| a24-path-consumers | fixed | 제품 코드 변경 없음(모두 적용 뒤에 읽음) | APP `main-tests.rs` 2개(검사 실행 파일을 자식으로 다시 띄움) |

"fixed"는 자동 검사 기준입니다. Finder에서 띄운 실제 앱은 아직 보지 않았습니다.

## 2. 동작

1. `single_instance::start`가 `Some`을 돌려주고 `file_log::attach`를 마친 뒤, tokio runtime을 만들기 전에 `apply_login_path`를 한 번 부릅니다.
2. `SHELL`(없거나 비면 macOS `/bin/zsh`, 그 밖 `/bin/sh`)을 `-ilc`로, 새 세션에서, 홈을 작업 디렉터리로, `DISABLE_AUTO_UPDATE=true`로 실행합니다. stdin은 null, stderr는 버립니다.
3. 명령은 구분자 → `/usr/bin/printenv PATH` → 구분자 → `exit`이고 구분자 사이만 씁니다. 셸이 0으로 끝났어도 두 번째 구분자가 아직 없고 stdout이 열려 있으면 제한 안에서 계속 읽습니다(9.2절).
4. 전체 제한은 `LOGIN_SHELL_LIMIT` 10초, 읽는 양은 1 MiB, 끝낸 뒤 거두기는 1초까지입니다.
5. 성공이면 PATH를 그 값으로 바꾸고 `native login shell PATH applied: N entries`(info), 실패면 바꾸지 않고 `native login shell PATH was not applied: <종류>`(warn)를 남기고 시작을 이어 갑니다.

## 3. 시작 순서와 thread 근거

- 순서: `main.rs` `stderr_log::install` → HTML helper 분기(39행, 여기서 끝남) → `perf::init` → `Launch::parse` → `single_instance::start`(66행, 넘겼으면 끝남) → `file_log::attach`(79행) → `apply_login_path`(81행) → 창 상태 hook → tokio runtime(85행) → `restore` → event loop.
- 코드 확인: `rg "thread::|spawn"`을 `file-log.rs`·`stderr-log.rs`·`single-instance.rs`·`external-open.rs`·`bootstrap.rs`·INFRA `perf.rs`에 돌리면 `single-instance.rs` 284행(`serve`, runtime이 생긴 뒤에만 부름)과 `perf.rs`의 검사 한 줄뿐입니다. `login_path::read`도 thread를 만들지 않습니다.
- 실측: 가짜 셸이 부모(실제 앱 실행 파일)를 `/bin/ps -M`으로 보았을 때 thread는 1개입니다(검사 `시작은_파일_로그를_연_뒤_…`가 고정). 셸이 끝난 뒤 `set_var`까지 thread를 만드는 줄이 없습니다.
- 화면을 띄우지 않는 방법: 실제 앱 실행 파일 검사는 `TOKIO_WORKER_THREADS=0`으로 띄웁니다. tokio 1.53.1은 이 값에서 runtime 생성 때 panic하므로, 시작이 어디까지 갔든 event loop에 닿지 못합니다. 그 panic 문구가 보이고 셸 기록이 있으면 "셸이 runtime보다 먼저"도 함께 증명됩니다.
- `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 19절은 호출 시점을 "main의 맨 처음"으로 적었지만, lane 지시의 메인 채택 결정 2가 위 위치로 정했고 그대로 따랐습니다.

## 4. PATH를 읽는 곳

| 곳 | 읽는 시점 | 확인 |
| --- | --- | --- |
| `crates/taide-lsp/src/service.rs` 48 `find_in_path`(LSP 설치 도구 확인 `lsp_install_toolchain.rs` 257이 씀) | 부를 때마다 | 검사(`main-tests.rs`) |
| APP `settings-ports.rs` 262(설정의 서버 감지) | 부를 때마다 | 검사(`main-tests.rs`, `Ports::default()`) |
| APP `agent-hooks.rs` 120~134 `claude --version` | 처음 부를 때. 결과를 `OnceLock`에 담지만 runtime이 있어야 부를 수 있어 적용 뒤 | 이름으로 실행하는 방식은 검사(`Command::new("claude")`), 이 함수는 코드 확인 |
| `crates/taide-lsp/src/process.rs` 92(서버 실행) | 서버를 띄울 때마다 | 코드 확인 |
| APP `application.rs` 397·1166(`LspBridge::connect`에 넘김) | 화면 생성과 재연결 때 | 코드 확인 |
| `crates/taide-git/src/service.rs` 2103 `git`, 설치 도구 실행(`lsp_install_toolchain.rs` 273) | 실행할 때. 환경을 지우지 않고 물려줌(`env_clear` 없음) | 코드 확인 |
| 터미널(INFRA `pty.rs` 558 `build_command`) | 터미널을 열 때. portable-pty 0.9 `CommandBuilder`가 `std::env::vars_os()`로 시작 환경을 만듦. 원본도 같은 공용 함수를 씀 | 코드 확인 |

`OnceLock`·`LazyLock` static을 모두 훑었고(`rg`), PATH나 그것으로 찾은 결과를 담는 것은 위 `EMITTER` 하나입니다.

## 5. 원본과 다르게 둔 점

| 점 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 읽는 값 | `env` 전체에서 `PATH=` 줄 | `printenv PATH` 하나 | 결정 3. 여러 줄 값 안의 `PATH=` 줄을 잘못 읽지 않음 |
| 위치 | 계측 초기화 바로 다음(단일 인스턴스 확인보다 먼저) | 단일 인스턴스 확인과 로그 연결 다음 | 결정 2. 부작용은 7절 1 |
| 시간·양 제한 | 없음 | 10초, 1 MiB | 결정 5. 끝나지 않는 셸 설정 때문에 창이 뜨지 않는 결함을 재현하지 않음 |
| 세션 | 앱과 같은 세션 | 새 세션 | 결정 4 |
| 셸은 끝났는데 stdout을 쥔 배경 프로세스 | stdout이 닫힐 때까지 기다림(앱이 뜨지 않음) | 구분자를 다 받았거나 종료 코드가 0이 아니면 바로, 아니면 제한에서 그룹을 끝냄 | 지시의 "남는 프로세스가 없음". stdout을 놓은 배경 프로세스는 원본처럼 그대로 둠(검사 있음) |
| 제어 문자(개행 포함)가 섞인 값 | ANSI escape를 지우고, `PATH=`로 시작하는 줄만 씀 | 실패로 보고 바꾸지 않음 | 깨진 PATH를 넣지 않고, NUL이면 `set_var`가 panic하는 것도 막음. 7절 2 |
| 빈 PATH·빈 `SHELL` | 빈 값을 그대로 넣음·실행 실패 | 실패로 봄·기본 셸 | 결정 3·7 |
| 실패 로그 | 셸의 stderr나 stdout을 담음 | 종류만 | 결정 8 |

명령 끝의 `exit`는 원본에 있던 것을 유지했습니다. 없으면 셸이 마지막 명령으로 바뀌어 `.zlogout`이 돌지 않을 수 있습니다(실제 zsh·bash 검사가 logout 파일 실행을 봄). 구분자는 명령 문구 안에서는 이어진 모양으로 나타나지 않게 `printf '_%s_'`로 만듭니다.

## 6. 사용자 실기 항목(메인이 체크시트로 옮김)

- [ ] 설치한 앱을 Finder(또는 Dock)로 띄움 → 설정의 언어 서버 목록에서 터미널로만 찾을 수 있던 서버(예: `~/.cargo/bin`이나 Homebrew의 `rust-analyzer`, `gopls`)가 사용 가능으로 보이고, 해당 언어 파일을 열면 서버가 켜짐.
- [ ] 같은 실행의 `~/Library/Logs/net.gumyo.taide/TAIDE.log`에 `native login shell PATH applied: N entries`가 한 줄 있고 N이 4보다 큼. `was not applied`가 있으면 뒤의 종류를 알려 주십시오.
- [ ] 창이 뜨기까지의 시간이 터미널 새 창을 여는 시간만큼 늘어난 정도인지.

## 7. 남은 위험과 테스트 부채

1. 메인 판단 필요(2026-12-22 정정, 근거 9.1절): 첫 실행은 단일 인스턴스 소켓을 잡은 뒤 셸을 기다리고, 그동안은 넘어온 인자에 답하지 않습니다. 두 번째 실행은 답을 `RELAY_ACK_TIMEOUT` 5초만 기다립니다. 첫 실행의 남은 시작 시간이 5초를 넘을 때의 결과는 실행 종류마다 다릅니다.
    - 제품 실행(`--data-dir` 없음, 설치한 앱과 `taide` 명령): 두 번째 실행은 혼자 시작하지 않습니다. native 중계가 시간을 넘기면 `start`가 Tauri 형식 소켓으로 넘어가는데, 그 소켓도 첫 실행이 잡아 둔 것이라 응답 확인 없이 성공하고 창 없이 끝납니다. 첫 실행은 시작을 마친 뒤 native 요청과 Tauri 형식 요청을 둘 다 받아 같은 열기 요청을 두 번 처리합니다. 코드로 본 영향: 같은 파일 탭을 한 번 더 열기, 같은 대기 표식을 두 번 등록, 안내·오류 toast를 두 번 요청(화면으로 확인하지 않음).
    - `--data-dir` 격리 실행: Tauri 형식 소켓이 없으므로 두 번째 실행이 같은 data 폴더로 혼자 시작합니다. 첫 실행도 대기열에 남은 요청을 나중에 받습니다.
    - 이 변경 전에도 시작이 5초를 넘으면 같은 일이 있을 수 있었지만, 이제 셸 시간만큼 그 구간이 길어졌습니다.
    - 안: (A) 셸 제한을 응답 제한보다 짧게(예: 4초). 느린 셸 설정에서 PATH를 못 읽는 경우가 늘어납니다. (B) 응답 제한을 셸 제한보다 길게. 두 번째 실행이 그만큼 더 기다리지만 요청은 한 번만 들어갑니다. (C) 그대로 둠. 제품 실행에서는 data 폴더를 두 앱이 함께 쓰는 일이 없고 중복 요청만 남습니다. 결정 2·5와 단일 인스턴스 계약을 바꾸는 일이라 고치지 않았습니다. 작업자 추천은 (C), 고친다면 (B)입니다.
2. 구분자 사이에 섞이는 글: bash `DEBUG` trap처럼 명령마다 stdout에 제목 escape를 내거나, 셸 설정이 띄운 배경 작업이 하필 두 구분자 사이에 stdout으로 글을 내면 값에 제어 문자나 개행이 섞여 실패로 처리되고 PATH가 짧은 채로 남습니다(경고는 남음). 원본은 `PATH=` 줄만 골라 뒤의 경우에 영향이 없었습니다. 어느 줄이 PATH인지 가리려면 결정 3의 명령(`printenv PATH` 하나)을 바꿔야 해서 고치지 않았습니다. 실행이 필요해지는 시점: 로그에 `the PATH has control characters`가 보고될 때.
3. fish·nushell·tcsh는 실행해 보지 않았습니다(이 기기의 `/bin/zsh`·`/bin/bash`만). 실행이 필요해지는 시점: 그 셸을 쓰는 사용자의 실패 보고.
4. 스스로 새 세션을 만드는 daemon(ssh-agent 등)은 그룹 종료 대상이 아니며 원본에서도 남습니다.
5. SIGKILL에도 1초 안에 끝나지 않는 셸은 거두지 못한 채 경고만 남기고 시작합니다. 검사하지 않았습니다(재현하려면 응답 없는 네트워크 볼륨 같은 환경이 필요).
6. 4절에서 "코드 확인"인 곳은 자동 검사가 없습니다.
7. 셸을 기다리는 동안 앱이 Ctrl-C·SIGTERM·강제 종료로 끝나면 셸 세션은 그 신호를 받지 않고 남습니다(결정 4의 새 세션 때문). 끝나지 않는 셸 설정이면 제한을 걸 부모가 없어 계속 남습니다. 원본은 앱과 같은 프로세스 그룹이라 터미널의 Ctrl-C가 함께 갔습니다. 재현 조건: 끝나지 않는 셸 설정으로 앱을 띄우고 10초 안에 앱을 끝냄. 생략 이유: 두 조건이 겹쳐야 하고 신호 처리기를 새로 두는 것은 범위 밖입니다. 실행이 필요해지는 시점: 앱 종료 뒤 남은 셸 프로세스가 보고될 때.
8. `tests/startup-login-path.rs`가 창을 띄우지 않는 것은 tokio가 `TOKIO_WORKER_THREADS=0`에서 panic하는 동작 하나에 기댑니다. tokio가 이 동작을 바꾸면 이 검사가 실제 창을 띄우고, `.output()`에 시간 제한이 없어 멈춥니다. 확인이 필요해지는 시점: tokio 버전을 올릴 때(올리기 전에 이 검사 파일을 먼저 봄).
9. 구분자 없이 0으로 끝난 셸이 stdout을 쥔 배경 프로세스를 남기면 시작이 제한(10초)까지 늦어집니다(9.2절). 원본은 이때 끝없이 기다렸습니다.

## 8. 검증 기록

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-24`.

실패 → 통과:

| 단계 | 결과 |
| --- | --- |
| `read`가 항상 실패하는 뼈대로 INFRA 새 검사 실행 | 13개 모두 실패 |
| 구현 뒤 첫 실행 | 12 통과, 1 실패(검사 결함: 가짜 셸이 PATH를 바꾼 뒤 이름으로 `sleep`을 불러 127로 끝남. `/bin/sleep`으로 고침) → 13 통과 |
| 변형: `setsid` 대신 `setpgid` | 단말 검사만 실패(가짜 셸이 `/dev/tty`를 엶, 종료 코드 21) |
| 변형: 셸이 끝났으면 그룹을 끝내지 않음 | 배경 프로세스 검사와 실제 zsh·bash 검사 실패(`background-pid still runs`) |
| `apply_login_path`가 아무 일도 하지 않는 상태로 앱 새 검사 6개 | 3 실패(적용 1, 시작 순서 1, 실패 경고 1), 3 통과(바꾸지 않음·띄우지 않음을 보는 검사라 당연히 통과) |
| 변형: 호출을 main 맨 처음에 둠 | `startup-login-path` 4개 모두 실패(넘기고 끝나는 실행과 HTML helper가 셸을 띄움, 로그가 없음) |
| 결정 2의 위치 | 6 통과 |

변형은 모두 되돌렸습니다. 다만 이 변형 4건(`setpgid`, 그룹 종료 제거, 무동작 `apply_login_path`, 호출 위치 이동)은 구현을 임시로 바꾼 것이라 `04-rules-and-conventions.md` 1.3의 "실패를 재현하려고 구현을 임시로 끄거나 되돌리는 편집을 하지 않습니다"에 어긋난 절차였습니다. 리뷰가 원래 구현이 복원된 것을 diff로 확인했고, 9절 수정에서는 쓰지 않았습니다. 새 검사가 띄우는 셸은 임시 폴더를 HOME(실제 zsh는 ZDOTDIR도)으로 준 것뿐이고, 실제 zsh·bash 검사는 `env -i`로 launchd의 짧은 PATH만 줍니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test -p taide-infra` | 종료 0, lib 273 통과와 통합 17 통과 |
| `cargo test -p taide-lsp` | 종료 0, 108 통과 |
| 앱 `cargo test --bin taide-native-app --test startup-login-path` | 종료 0, 2 + 4 통과 |
| 앱 `cargo test --lib -- --test-threads=2 single_instance bootstrap agent_hooks lsp settings` | 종료 0, 180 통과 |
| 앱 `cargo check --all-targets`(기본, `--features inspection`) | 종료 0 |
| `cargo clippy --all-targets --no-deps -- -D warnings`: taide-infra·taide-lsp, 앱(기본, inspection) | 종료 0 |
| 두 manifest `cargo fmt -- --check`(루트는 `--all`) | 종료 0 |
| 새 검사 19개 10회 반복 | 10회 모두 통과(회당 INFRA 약 1.0초, 앱 약 2.3초) |
| 반복 뒤 `ps` 목록 | 검사가 띄운 셸·`sleep`·`yes` 없음 |

필터 없는 앱 전체 검사는 실행하지 않았습니다(병합 게이트).

## 9. 리뷰 반영(2026-12-22)

차단 항목은 없었습니다. 과대 판정 1건과 비차단 6건을 처리했습니다.

### 9.1 두 번째 실행 설명 정정(과대 판정)

리뷰가 맞습니다. 7절 1은 `--data-dir` 격리 실행만 보고 "두 번째 실행이 혼자 시작한다"고 적었습니다. `single-instance-tests.rs`에 임시 진단을 넣어 `single_instance::start`를 임시 소켓으로 실행했고, 확인한 뒤 지웠습니다(파일이 원래와 같음을 비교로 확인). 첫 실행이 소켓을 잡고 응답하지 않는 동안 두 번째 `start`를 부른 뒤 첫 실행이 응답을 시작하게 한 결과입니다.

| 형태 | 두 번째 `start` | 첫 실행의 대기열 |
| --- | --- | --- |
| 제품(Tauri 형식 소켓 있음) | 5.00초 뒤 `None`(창 없이 끝남) | 같은 요청 2개(경로와 대기 표식이 같음) |
| 격리(`None`) | 5.00초 뒤 `Some`(혼자 시작) | 같은 요청 1개 |

격리 실행에서도 첫 실행이 요청을 함께 받는다는 점은 이번에 새로 확인했습니다. 7절 1, 버그 문서, 기능표 shell-103, `10-remaining-shell.md` 4.3절 9번을 고쳤습니다. 실제 앱 두 개를 띄워 보지는 않았습니다.

### 9.2 먼저 끝난 셸(비차단, 실제 결함)

셸 설정이 `exec > >(tee -a 파일)`처럼 stdout을 다른 프로세스로 돌리면 셸이 끝난 뒤에 구분자가 도착할 수 있는데, `collect`는 셸이 끝나면 바로 돌아와 `MissingDelimiter`로 실패했습니다. 결정 5의 "두 번째 구분자가 나올 때까지"와도 달랐습니다.

- 고친 것: 셸이 0으로 끝났고 stdout이 열려 있으며 두 번째 구분자가 없으면 남은 시간 안에서 계속 읽습니다. 종료 코드가 0이 아니면 결과가 이미 실패로 정해지므로 기다리지 않습니다. 이를 위해 INFRA `owned_child.rs`에 자식을 거두지 않고 0 종료인지 보는 `exit_success_unreaped`를 더했습니다(`has_exited_unreaped`의 뜻과 시그니처는 그대로). 셸이 끝난 뒤 읽는 양의 상한에 걸리면 `OutputTooLarge`로 봅니다.
- 구분자를 다 받으면 남은 `tee`는 다른 배경 프로세스처럼 그룹과 함께 끝나므로, 그 파일의 마지막 기록이 빠질 수 있습니다.

### 9.3 그 밖의 비차단 항목

| 항목 | 처리 |
| --- | --- |
| 배경 작업의 글이 구분자 사이에 섞임 | 5절·7절 2에 기록(결정 3을 바꿔야 해서 고치지 않음) |
| 기다리는 동안 앱이 끝나면 셸이 남음 | 7절 7 테스트 부채 |
| 제한 1초 검사의 흔들림 위험 | `SHORT_LIMIT` 1초 → 5초. 이 값은 검사가 `read`에 넣는 제한이라 기대값과 단언은 그대로이고, 부하가 큰 기기에서도 가짜 셸이 제한 전에 pid 파일을 쓸 여유를 둔 것 |
| `TOKIO_WORKER_THREADS=0` 하나에 기댐 | 7절 8 남은 위험 |
| 구현을 임시로 바꾼 변형 4건 | 8절에 절차 위반으로 기록 |

### 9.4 검증

| 단계 | 결과 |
| --- | --- |
| 고치기 전 `cargo test -p taide-infra --lib -- login_path`(새 검사 3개 포함) | 종료 101, 14 통과·2 실패(`셸이_먼저_끝나도_…`, `실제_zsh와_bash의_설정이_stdout을_tee로_…` 모두 `MissingDelimiter`). 새 검사 `구분자_없이_끝난_셸의_…`는 고치기 전에도 통과(남는 프로세스를 지키는 검사) |
| 고친 뒤 같은 모듈과 `owned_child` | 종료 0, 20 통과. 이어서 10회 반복 모두 20 통과(회당 약 5.0초) |
| `cargo test -p taide-infra` | 종료 0, lib 277 통과와 통합 17 통과 |
| `cargo test -p taide-runtime --lib -- lsp_install`(`has_exited_unreaped`를 쓰는 곳) | 종료 0, 29 통과 |
| 앱 `cargo test --bin taide-native-app --test startup-login-path` | 종료 0, 2 + 4 통과 |
| 앱 `cargo test --lib -- --test-threads=2 single_instance` | 종료 0, 7 통과 |
| 앱 `cargo check --all-targets` | 종료 0 |
| `cargo clippy -p taide-infra --all-targets --no-deps -- -D warnings` | 종료 0(이 뒤로는 줄바꿈 정리만 함) |
| 두 manifest `cargo fmt -- --check`(루트는 `--all`) | 처음에는 루트가 종료 1(새 검사 3곳의 줄바꿈), 고친 뒤 종료 0. 앱은 종료 0 |
| 마지막 `ps` 목록 | 검사가 띄운 셸·`sleep 60`·`yes` 없음 |
