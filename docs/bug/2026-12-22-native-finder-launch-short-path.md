# Finder·Dock 에서 띄운 native 앱이 launchd 의 짧은 PATH 로 돎 (2026-12-22)

- 영역: shell (기능표 shell-103), lane fix-desktop-24 login-path
- 심각도: 정식 출시를 막는 항목(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 19절)

## 증상

Finder·Dock 에서 띄운 앱의 PATH 는 `/usr/bin:/bin:/usr/sbin:/sbin` 입니다. 그래서 PATH 로 찾는 LSP 서버(rust-analyzer, gopls 등), LSP 설치 도구(npm, cargo, go 등), `claude` CLI, git 이 부르는 외부 도구를 찾지 못할 수 있습니다. 터미널에서 띄우면 터미널의 PATH 를 물려받아 드러나지 않습니다. 이 증상은 코드 대조로 찾았고 Finder 실행으로 재현하지는 않았습니다. 원본도 같은 원인으로 v0.1.0 에서 서버 감지가 모두 실패한 적이 있습니다(`docs/acknowledge/2026-08-28-d47-gui-path-lsp-detect-contract.md`).

## 원인

원본은 시작할 때 외부 crate 의 `fix_path_env::fix()` 로 login shell 의 PATH 를 프로세스에 넣었습니다(v0.3.0 `src-tauri/src/lib.rs` 798행). native 로 옮길 때 이 단계가 빠졌습니다.

## 해결

- `crates/taide-infra/src/login_path.rs`: login shell 을 한 번 실행해 PATH 를 읽어 값으로 돌려줍니다(새 의존성 없음). 새 세션, 전체 10초, 읽는 양 1 MiB 제한이 있고, 제한을 넘기면 셸의 프로세스 그룹을 끝내고 거둡니다. thread 를 만들지 않습니다.
- `native/taide-native-app/src/main.rs` `apply_login_path`: 단일 인스턴스 확인과 로그 연결 뒤, tokio runtime 전에 한 번 불러 PATH 를 바꿉니다. 실패하면 바꾸지 않고 경고만 남긴 채 시작합니다. 떠 있는 앱에 넘기고 끝나는 실행과 HTML helper 실행은 셸을 띄우지 않습니다.
- 로그에는 항목 수나 실패 종류만 남고 PATH 값, 셸 출력, 홈 경로는 남지 않습니다.

## 검증

- `login_path::tests` 16개: 가짜 셸(정상, 실패 종류별, 끝나지 않음, 배경 프로세스, 구분자보다 먼저 끝남, 끝없는 출력), 임시 HOME 의 실제 `/bin/zsh`·`/bin/bash`(stdout 을 `tee` 로 돌리는 설정 포함), 제어 단말이 있는 프로세스에서의 실행.
- `native/taide-native-app/tests/startup-login-path.rs` 4개: 실제 앱 실행 파일로 시작 순서, 실패 때 계속 시작, 셸을 띄우지 않는 두 경로.
- `native/taide-native-app/src/main-tests.rs` 2개: 적용 뒤 LSP 서버 탐색, 설정의 서버 감지, `claude` 실행이 그 폴더의 파일을 찾음.
- 실패 → 통과 기록과 명령은 `docs/quality-assurance/2026-12-22-native-lane-fix-desktop-24-login-path.md` 8절.

## 남은 위험

- Finder 에서 띄운 실제 앱은 사용자 실기로 확인해야 합니다(같은 QA 6절).
- 첫 실행이 셸을 기다리는 동안 두 번째 실행이 와서 5초 안에 답을 받지 못하면, 설치한 앱(제품 실행)에서는 두 번째 실행이 창 없이 끝나고 첫 실행이 같은 열기 요청을 두 번 받습니다. `--data-dir` 격리 실행에서만 두 번째 실행이 같은 data 폴더로 따로 시작합니다(같은 QA 7절 1·9.1절, 메인 판단 필요).
- 셸 설정이 명령마다 제어 문자를 stdout 에 내거나 배경 작업의 글이 PATH 값 사이에 섞이면 PATH 를 바꾸지 않고 경고만 남깁니다.
- 셸을 기다리는 동안 앱이 강제로 끝나면 셸이 남을 수 있습니다(같은 QA 7절 7).
