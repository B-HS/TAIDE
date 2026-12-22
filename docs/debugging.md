# 디버깅 가이드 — 정본

> 최종 갱신일: 2026-12-22. 앱을 진단할 때의 진입점과 도구를 모읍니다.
> 원칙: **재현과 계측이 먼저이고, 추측으로 고치지 않습니다.** 가능하면 결함을 드러내는 실패 테스트를 먼저 만듭니다.
> Tauri + React 앱의 진단 방법(WebView, HMR, e2e 하네스)은 `docs/history/2026-12-22-debugging-tauri-react.md` 로 옮겼습니다.

## 1. 로그

| 실행 | 파일 로그 | stderr |
| --- | --- | --- |
| 설치한 앱(인자 없음) | `~/Library/Logs/net.gumyo.taide/TAIDE.log` | 터미널에서 켰을 때만 보임 |
| `--data-dir <폴더>` | `<폴더>/logs/TAIDE.log` | 위와 같음 |
| `./start.sh` | `<작업 폴더>/data/logs/TAIDE.log` | `<작업 폴더>/logs/start.log` 에 덧붙임(`--log <이름>` 으로 바꿈) |

- 파일 로그는 UTC 시각이고 40KB 를 넘으면 지우고 새로 씁니다. 모든 수준을 남기되 화면 라이브러리와 WebSocket 라이브러리는 경고 이상만 남깁니다.
- stderr 에는 경고와 오류만 나옵니다. 시작이 실패하면 그 원인이 여기에 있습니다.
- `./start.sh` 의 작업 폴더는 `/private/tmp/taide-checksheet` 이고 `TAIDE_START_DIR` 로 바꿉니다.

## 2. 실행과 검증

| 할 일 | 명령 |
| --- | --- |
| 격리 데이터로 개발 빌드 실행 | `./start.sh [열 폴더나 파일 ...]` |
| 릴리스 빌드로 실행 | `./start.sh --release` |
| 오류 화면(장애 경계) 보기 | `./start.sh --fallback editorArea` (영역 이름은 `./start.sh --help`) |
| 한 crate 의 검사 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- <이름>` |
| native 전체 검사 | `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 폴더>` |
| 공용 crate 검사 | `cargo test --workspace` |

- **`--data-dir` 없이 켜면 실제 사용자 데이터와 실제 Keychain 을 씁니다.** 개발과 검사에는 `./start.sh` 나 `--data-dir <절대 경로>` 를 씁니다. `./start.sh --real-data` 만 예외입니다.
- 앱 lib 의 언어 서버 검사는 먼저 `cargo build --manifest-path native/taide-native-app/Cargo.toml --example native-lsp-mock` 이 필요합니다. 병합 게이트 script 는 이 단계를 스스로 합니다.
- 검증하지 않고 "통과했다"고 보고하지 않습니다.

## 3. 다시 빌드해야 반영되는 것

| 바꾼 것 | 반영 조건 |
| --- | --- |
| 번들 테마·문자열·문법·언어 서버 정의(`crates/*/resources`, `native/*/resources`, `native/taide-native-syntax/grammars`) | 실행 파일에 넣어 빌드하므로 다시 빌드하고 다시 켭니다 |
| 앱 아이콘, Info.plist, entitlements(`native/taide-native-app/resources/bundle`) | `bash scripts/package-native.sh` 로 다시 포장합니다. `./start.sh` 로 켠 앱에는 번들이 없어 적용되지 않습니다 |

## 4. 계측

일회성 계측 코드는 원인을 확정한 뒤 반드시 되돌립니다. 아래 두 계측만 앱에 상주합니다.

### 4.1 상주 계측 — `TAIDE_PERF`(`taide_infra::perf`)

설계 근거는 `docs/architecture.md` 2.2절입니다.

| `TAIDE_PERF` | 결과 |
| --- | --- |
| 없음 | 개발 빌드는 켬, 릴리스 빌드는 끔 |
| `1` · `true` · `on` (대소문자 무관) | 켬 |
| `0` · `false` · `off` | 끔 |
| 그 밖의 값 | 빌드 기본값 |

```sh
TAIDE_PERF=1 ./start.sh --release
TAIDE_PERF=1 /Applications/TAIDE.app/Contents/MacOS/TAIDE
```

두 번째는 설치한 앱을 실제 데이터로 켭니다. 켤지는 시작할 때 한 번 정하고 실행 중에 바꾸지 않습니다. 켜져 있으면 설정 화면에 Performance 구역이 나타나 수치를 읽고 초기화할 수 있습니다. 값이 0 인데 앱이 일을 했다면 계측이 꺼졌는지부터 봅니다.

**구간 시간**(밀리초). 항목마다 `count`(횟수), `totalMs`(누적), `maxMs`(최대)를 셉니다.

| 이름 | 구간 |
| --- | --- |
| `setup.main_window` | 첫 창을 만들 때까지 |
| `setup.state_restore` | 저장된 상태 복원(`bootstrap::restore`) |
| `setup.deferred_restore` | 창이 뜬 뒤 프로젝트 워처를 다시 붙이는 작업 |
| `project_open` · `project_activate` | 프로젝트 열기와 전환. 상태 변경 잠금을 기다린 시간도 들어갑니다 |
| `file_open` · `tree_toggle` · `tree_reveal` · `git_status` · `search_run` · `search_list_files` | 그 작업 전체 |

**카운터**

| 이름 | 단위 |
| --- | --- |
| `pty.output_bytes` · `pty.output_chunks` | 터미널 출력 바이트와 묶음 수. 처리량은 두 시점의 차이를 벽시계 시간으로 나눕니다 |
| `pty.scan_events` | 출력에서 알아본 escape 묶음 수(작업 폴더, 명령 경계, 알림) |

`setup.locale_warm`, `lsp_send`, `command.*` 는 이름만 남아 있고 지금 앱은 기록하지 않습니다.

**화면 지연**: 계측이 켜져 있으면 키 입력, 스크롤, 언어 서버 응답, 터미널 입력에서 화면에 그려질 때까지의 시간을 모아, 앱을 끌 때 데이터 폴더의 `native-latency.json` 에 p50·p95·p99 로 남깁니다(`native/taide-native-app/src/perf_latency.rs`).

### 4.2 프로파일러용 빌드

릴리스 빌드는 심볼을 지우므로 `sample` 이나 Instruments 에서 함수 이름이 보이지 않습니다.

- 공용 crate: 루트 `Cargo.toml` 의 `[profile.profiling]` 을 씁니다(`cargo build --profile profiling`).
- 앱: 앱의 workspace 에는 이 프로필이 없으므로 cargo 환경 변수로 심볼을 남깁니다.

```sh
CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=1 ./start.sh --release
sample <pid> 10 -f /tmp/taide.sample
```

배포 빌드는 두 가지를 모두 쓰지 않습니다.

### 4.3 외부 의존의 동작 확인

의존 crate 가 의심되면 문서나 기억보다 실제 소스를 봅니다. 내려받은 crate 는 `~/.cargo/registry/src/` 아래에, 고친 사본은 `native/vendor/` 에 있습니다. 고친 사본이 상류와 다른 곳은 각 폴더의 `TAIDE-CHANGES.md` 나 `UPSTREAM.md` 에 있습니다.

### 4.4 파일이 열리지 않을 때(로그만으로 가리기)

| 로그 | 뜻 | 다음에 볼 것 |
| --- | --- | --- |
| `파일 탭 열기 선검증 실패 (path=…, 사유=파일 부재)` | 색인에는 있지만 디스크에 없습니다 | 정상 동작입니다. 반복되면 워처가 그 변경을 놓쳤는지 봅니다 |
| `파일 탭 열기 선검증 실패 (path=…, 사유=프로젝트 경계 밖)` | 열린 프로젝트 어디에도 속하지 않습니다 | 의도한 거부입니다. `taide` 명령으로 연 파일이면 허용 목록 등록을 봅니다 |
| `focused_pane 이 트리에 없어 첫 leaf 로 폴백했습니다` | 포커스된 분할이 사라져 코어가 고쳤습니다. 탭은 열렸습니다 | 반복되면 분할을 없애는 경로가 포커스를 갱신하지 않는 곳을 찾습니다 |

## 5. 앱 전체를 거치는 검사

- 화면 동작은 실제 `NativeApplication` 을 창 없이 만들어 프레임을 돌리고 AccessKit 노드로 확인합니다. 만드는 법은 `docs/handoff/native-completion/02-stack-and-environment.md` 와 `04-rules-and-conventions.md` 2절에 있습니다.
- 검사는 임시 폴더, 가짜 클립보드, 가짜 Keychain, 가짜 휴지통을 씁니다. 실제 사용자 자원을 쓰지 않습니다.
- 사람이 직접 확인할 항목은 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` 에 있습니다.
- 앱의 결함이 드러나면 검사를 앱에 맞추지 않고 앱을 고칩니다.

## 6. 진단 팁

- 상태의 단일 출처는 공용 코어입니다(`docs/adr/0004-rust-owned-state.md`). 화면이 이상하면 먼저 코어의 상태와 `AppEvent` 흐름(`docs/architecture.md` 4절)을 봅니다.
- 요청이 늦게 처리되면 host worker 가 순서대로 처리한다는 점을 떠올립니다. 큐(64개)가 차면 `native host command queue is full` 이 나옵니다.
- 로그, toast, OS 알림의 **`[redacted:<name>]` 은 값이 지워진 자리**입니다(`taide_infra::redact`). `<name>` 은 걸린 규칙(`github`, `bearer`, `url_password`, `key_value` 등)이라 어떤 자격 증명이 섞였는지 알 수 있습니다. 목록에 없는 형식은 걸리지 않으므로 가려졌으니 안전하다고 보지 않습니다.
- `key=value` 규칙은 이름으로 판정합니다. `?page_token=…` 처럼 비밀이 아닌 값도 가려질 수 있고, `STRIPE_API_KEY_LIVE=` 처럼 자격 증명 단어 뒤에 다른 말이 붙은 이름은 걸리지 않습니다.
