# rw-terminal-agent G1: 터미널 에뮬레이터 분리

- 날짜: 2026-12-04
- lane: rw-terminal-agent (worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-terminal-agent`, 브랜치 `lane/rw-terminal-agent`)
- 대상 ID: `remote-web-G1`
- 사양: `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 G1 행, 7.2절 G1 행, 8절 D7
- QA 묶음키: `g1`

## 1. 완료 조건과 판정

사양 6.1절 G1의 완료 조건은 세 가지입니다.

1. 에뮬레이터 부분이 wasm32에서 컴파일됩니다. remote-web의 wasm32 `--lib --locked` 검사가 통과합니다.
2. 데스크톱 터미널 검사가 변하지 않습니다. root 터미널 검사 38건(이동한 2건은 emulator crate), workspace 전체 172건, 앱 lib 터미널 필터 82건이 통과합니다. 병합 게이트의 terminal 단계는 새 workspace 멤버를 포함하도록 `--workspace`로 실행해야 합니다.
3. lock diff가 7.2절 G1 행 범위입니다. terminal·앱·remote-web·browser-probe lock 네 개만 바뀌고, 기존 `[[package]]`의 version·checksum은 바뀌지 않았습니다.

세 조건을 모두 충족해 이 묶음을 complete로 판정합니다. 원격 화면·PTY 연결은 후속 묶음 G2입니다.

## 2. 원본 근거

- 원본 터미널은 브라우저와 데스크톱이 같은 xterm.js 에뮬레이터로 PTY 바이트를 직접 해석합니다(`src/widgets/terminal-pane/terminal-session.tsx`, 사양 8절 D7).
- native 서버는 `pty_spawn`·`pty_attach` 채널로 바이트를 중계하고(`crates/taide-remote/src/remote-terminal.rs`), 클라이언트가 그 바이트를 해석해야 합니다.
- 사양 7.5절 3번은 vendored `alacritty_terminal`의 wasm32 호환을 미확인으로 두고, 안 되면 결정을 다시 받으라고 적었습니다. 이번 묶음에서 그 미확인 항목을 실제 컴파일로 닫았습니다.

## 3. 구현

### 3.1 host-free 에뮬레이터 crate

- 신규 `native/taide-native-terminal/emulator`(package `taide-native-terminal-emulator`).
  - 옮긴 파일: `lib.rs`(`TerminalCore`·`Size`·`Limits`·`Effect`·`Outcome`·`Pending`·`Listener`·`Observer`), `input.rs`, `selection_bounds.rs`, `selection_text.rs`, `stream.rs`.
  - 의존: `alacritty_terminal`(vendored 소스의 wasm-safe subset, 아래 3.2), `taide-model`, `taide-native-retained`. `taide-infra`·`tokio`·PTY/OS 의존은 없습니다.
- 기존 `native/taide-native-terminal`은 host crate로 남깁니다.
  - `src/session.rs`(PTY spawn·delivery·finish)만 유지합니다.
  - `src/lib.rs`는 `pub use taide_native_terminal_emulator::*;`와 `pub mod session;` 두 줄입니다. 기존 공개 경로(`taide_native_terminal::{Effect, TerminalCore, input, session, ...}`)는 그대로 유지됩니다.
- 앱은 import 경로를 바꾸지 않았습니다. `native/taide-native-terminal/tests/`의 기존 검사 파일도 그대로입니다.

### 3.2 wasm-safe `alacritty_terminal` 경계

vendored `native/vendor/alacritty-terminal`은 `pub mod tty;`와 `event_loop`·`thread`가 `std::os::unix`·`libc`·`polling`을 사용해 wasm32-unknown-unknown에서 컴파일되지 않습니다. `native/vendor`는 이 lane의 소유 범위가 아니므로 소스를 고치지 않고, 소유 범위 안에 얇은 path crate를 두었습니다.

- 신규 `native/taide-native-terminal/alacritty-term`(package 이름·version은 `alacritty_terminal 0.26.0` 유지).
- `src/lib.rs`가 vendored 소스의 wasm-safe 모듈만 `#[path]`로 가져옵니다: `event`, `grid`, `index`, `selection`, `sync`, `term`, `vi_mode`, feature `native-retained`일 때 `retained`.
- host 전용 `tty`·`event_loop`·`thread`와 그 의존(`home`, `polling`, `miow` 계열, `rustix-openpty`, `signal-hook`, `windows-sys` 등)은 이 crate의 의존에 넣지 않습니다.
- 각 `#[path]` 모듈에 `#[rustfmt::skip]`을 붙여 `cargo fmt`이 `native/vendor`를 재포맷하지 않게 했습니다. 이 조치 전에 외부에서 실행된 `cargo fmt`이 vendor 16개 파일을 재포맷한 것을 발견해 `git show HEAD:<path>`로 전부 되돌렸고, 최종 상태에서 `git status --short -- native/vendor`가 비어 있음을 확인했습니다.
- 데스크톱 host도 같은 소스를 쓰므로 동작은 바뀌지 않습니다.

### 3.3 스캐너를 wasm-safe crate로 이동

- `crates/taide-infra/src/terminal_scan.rs`(924줄, 검사 42건)를 `crates/taide-model/src/terminal_scan.rs`로 옮겼습니다.
- `CommandMarker`(OSC 133 `C`/`D`)를 같은 파일로 옮기고, `taide_infra::shell_integration`은 `pub use taide_model::terminal_scan::CommandMarker;`로 재수출합니다.
- `crates/taide-infra/src/lib.rs`는 `pub mod terminal_scan;` 대신 `pub use taide_model::terminal_scan;`을 둡니다. 기존 `taide_infra::terminal_scan::*` 경로는 그대로 동작합니다(`taide-terminal`, `taide-agent`, `taide-runtime`, 앱이 수정 없이 컴파일).
- `taide-model`은 이미 remote-web이 wasm에서 쓰는 crate라 새 lock 항목이 생기지 않습니다.
- 옮긴 파일의 `log::warn!` 한 줄(OSC 이월 버퍼 초과 진단)은 `taide-model`에 `log` 의존이 없어 제거했습니다. 초과 시 버퍼를 버리는 동작 자체는 그대로입니다. `log`를 더하면 `taide-model` 항목이 모든 lock에서 바뀌어 G1의 lock 범위를 넘으므로 선택하지 않았습니다.

### 3.4 remote-web 연결

- `native/taide-remote-web/Cargo.toml`에 `taide-native-terminal-emulator = { path = "../taide-native-terminal/emulator" }`를 비 optional로 더했습니다.
- G1은 컴파일 경로만 만듭니다. 터미널 화면과 `pty_spawn`/`pty_attach` 연결은 G2입니다. 사양 6.2절이 `src/lib.rs` 모듈 목록을 공용 파일로 두므로 G1은 `src/lib.rs`를 고치지 않았습니다.

## 4. 검증

기준선은 변경 전에 먼저 기록했습니다: 터미널 crate 검사 40건 통과, 앱 lib 터미널 필터 82건 통과. 분리 뒤 root 38건(2건은 emulator crate로 이동), workspace 전체 172건(emulator·vendored 테스트 포함)입니다.

| 검사 | 명령(요약) | 결과 |
| --- | --- | --- |
| 터미널 root 검사 | `cargo test --manifest-path native/taide-native-terminal/Cargo.toml --locked --offline --target-dir <T>` | exit 0, 38 passed / 0 failed(2건은 emulator crate로 이동) |
| 터미널 workspace 검사 | 같은 명령에 `--workspace` | exit 0, 172 passed / 0 failed(emulator·vendored 포함) |
| 터미널 all-targets | `cargo check --manifest-path native/taide-native-terminal/Cargo.toml --all-targets --locked --offline --target-dir <T>` | exit 0 |
| 앱 all-targets | `cargo check --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <T>` | exit 0 |
| 앱 터미널 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <T> -- terminal --test-threads=2 --skip <휴지통 3건>` | exit 0, 82 passed / 0 failed, 1418 filtered out(기준선과 같음) |
| remote-web wasm32 | `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| browser-probe wasm32 | `cargo check --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| 스캐너 이동 검사 | `cargo test --manifest-path Cargo.toml -p taide-model --lib --locked --offline --target-dir <T> -- terminal_scan` | exit 0, 42 passed / 0 failed, 31 filtered out |
| 공용 crate | `cargo check --manifest-path Cargo.toml -p taide-infra -p taide-terminal -p taide-agent -p taide-runtime --all-targets --locked --offline --target-dir <T>` | exit 0 |
| 터미널 fmt | `cargo fmt --manifest-path native/taide-native-terminal/Cargo.toml -- --check` | exit 0 |
| 공용 crate fmt | `cargo fmt --manifest-path Cargo.toml -p taide-model -p taide-infra -- --check` | exit 0 |

G1은 새 동작을 만드는 묶음이 아니라 구조를 나누는 묶음이라 새 실패 검사를 먼저 만들지 않았습니다. 대신 기존 터미널 검사 40건(분리 뒤 root 38+emulator 2)과 앱 터미널 검사 82건을 불변 기준으로 사용했습니다. 검사 기대값은 바꾸지 않았습니다.

## 5. lock 갱신과 diff

사양 7.2절 절차대로 영향 lock마다 `--locked` 없이 `--offline`으로 한 번 실행한 뒤, 같은 명령을 `--locked`로 다시 실행해 통과를 확인했습니다.

| lock | diff | 내용 |
| --- | --- | --- |
| `native/taide-native-terminal/Cargo.lock` | 15 insertions / 103 deletions | `taide-native-terminal-emulator` 항목 추가, `alacritty_terminal` 항목에서 host 전용 의존(`home`, `miow`, `piper`, `polling`, `rustix-openpty`, `signal-hook`, `windows-sys 0.59`) 제거. 이들만 쓰던 `concurrent-queue`·`fastrand`·`hermit-abi` 항목 제거. `libc`·`rustix`는 `taide-infra`가 계속 써서 남습니다. |
| `native/taide-native-app/Cargo.lock` | 58줄 변경 | 위와 같은 의존 이동 + 앱의 `taide-native-terminal` 항목에 `taide-native-terminal-emulator` 추가. |
| `native/taide-remote-web/Cargo.lock` | +84줄 | `taide-native-terminal-emulator`, `alacritty_terminal 0.26.0`(wasm-safe subset), `base64`, `regex-automata`, `regex-syntax`, `aho-corasick`, `taide-native-retained`·`-derive`, `vte 0.15.0`(vendored path) 추가. |
| `native/taide-remote-web/tests/browser-probe/Cargo.lock` | +84줄 | remote-web와 같음(비 optional 의존이라 probe lock에도 기록, 사양 7.2절 원칙 3). |

기존 `[[package]]`의 version·checksum 변경은 없습니다. 바뀐 lock은 위 네 개뿐이고 루트 workspace lock은 바뀌지 않았습니다(`taide-infra`·`taide-model`의 `Cargo.toml` 의존 변화가 없음).

## 6. 원본과 다르게 둔 점

1. vendored `alacritty_terminal` 소스를 고치지 않고, 소유 범위 안의 얇은 `alacritty-term` path crate로 wasm-safe 부분만 가져왔습니다. `native/vendor`의 upstream 대조 기준(`UPSTREAM.md`)은 그대로입니다. 대신 이 crate의 모듈 목록은 vendored 소스 구조가 바뀌면 함께 갱신해야 합니다.
2. 스캐너를 `taide-infra`에서 `taide-model`로 옮겼습니다. 기존 공개 경로는 재수출로 유지했습니다.
3. 스캐너의 OSC 이월 버퍼 초과 `log::warn!`을 제거했습니다(3.3절). 사용자 화면에는 원래 보이지 않던 진단입니다.
4. remote-web은 G1에서 의존만 더하고 아직 코드에서 호출하지 않습니다. G2가 화면과 PTY를 연결합니다.

## 7. 사용자 실기 항목

G1은 구조·컴파일 묶음이라 브라우저 실기 항목이 없습니다. 실제 터미널 화면·PTY 연결·재연결 재부착은 G2의 실기 항목으로 넘깁니다(사양 7.4절 4·6번).

## 8. 테스트 부채와 남은 위험

1. 에뮬레이터 단위 검사 일부는 host crate의 `tests/`에, 일부는 emulator crate에 있습니다. 병합 게이트 terminal 단계는 `--workspace`로 root+emulator를 함께 실행해야 합니다.
2. `alacritty-term`은 vendored 소스의 모듈 subset입니다. vendor를 상류 갱신할 때 이 crate의 모듈 목록과 `#[path]`가 맞는지 확인해야 합니다.
3. remote-web의 emulator 의존은 아직 미사용이라 wasm 그래프에만 들어갑니다. G2에서 실제 사용 경로가 생기면 이 G1의 wasm 검사가 회귀를 잡습니다.
4. 앱 lib 전체 검사와 병합 게이트는 이 lane이 실행하지 않았습니다. G1 검사는 터미널 필터와 all-targets check까지입니다.
