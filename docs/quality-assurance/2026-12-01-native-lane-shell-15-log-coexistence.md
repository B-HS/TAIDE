# native lane shell-15 — log-coexistence 묶음(shell-15 2/2)

> 작성일: 2026-12-01 · lane shell-15(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/shell-15`, 브랜치 `lane/shell-15`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/shell-15`)
> 근거: 사용자 결정 `docs/acknowledge/2026-12-01-native-user-decisions.md` 3번("Tauri와 같은 경로로 구현만"), 이 lane의 메인 채택 결정 4(파일 로그)·5(동시 실행 방지), `docs/handoff/native-completion/10-remaining-shell.md` 3.4절 (d) 3·4, `20-gates-31-33.md` 32-1 결정 4·5, 32-3 절차 1.
> 시작 시 `git status`: 앞 묶음(data-path)의 미커밋 변경 11개 파일과 새 파일 3개(`application-data-path-tests.rs`, `bootstrap-launch-tests.rs`, data-path QA)가 있었고, 유지한 채 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| shell-15 | partial | complete | 결정 4·5 구현. 파일 로그를 원본 `tauri-plugin-log` 기본값(위치 `~/Library/Logs/net.gumyo.taide`, 파일 `TAIDE.log`, 40,000바이트 KeepOne 회전, Append, UTC `[날짜][시각][대상][수준] 문구`)대로 쓰고 `--data-dir` 실행은 `<data-dir>/logs/TAIDE.log`에 씁니다. 제품 경로 실행은 원본 `tauri-plugin-single-instance` macOS 소켓 `/tmp/net_gumyo_taide_si.sock`과 같은 프로토콜로 (가) 살아 있는 Tauri 앱에 인자를 넘기고 창 없이 끝나거나 (나) 그 소켓을 listen해 나중 Tauri 실행의 인자를 받습니다. native끼리는 기존 데이터 경로 해시 소켓을 유지합니다. 결정 1·2·3·6은 앞 묶음(data-path)에서 끝났습니다. 실제 데이터 왕복·Tauri 공존 확인은 사용자 실기(10절) |
| shell-90, terminal-agent-57 | complete | complete | 비고에 Tauri 공존(제품 경로 실행의 Tauri 소켓 중계) 한 문장 추가. "shell-15 허락 뒤" 문구는 앞 묶음에서 이미 현재 상태로 바꿨습니다 |

## 2. 원본 동작 근거

### 2.1 파일 로그(결정 4)

| 항목 | 원본 | 위치 |
| --- | --- | --- |
| 설정 | `tauri_plugin_log::Builder::new().level_for("tungstenite", Warn).level_for("tokio_tungstenite", Warn).build()`, single-instance 플러그인 뒤에 등록 | `src-tauri/src/lib.rs` 821·834-839 |
| 버전 | `tauri-plugin-log` 2.9.0, `fern` 0.7.1 | `Cargo.lock` 5080-5081·1179-1180 |
| 대상 | 기본 `[Stdout, LogDir { file_name: None }]` | registry `tauri-plugin-log-2.9.0/src/lib.rs` 50-53 |
| 위치 | `LogDir` = `app_handle.path().app_log_dir()`, macOS = `home_dir()/Library/Logs/<identifier>` | 같은 파일 772-786, `tauri-2.11.5/src/path/desktop.rs` 278-282 |
| 파일명 | `file_name.unwrap_or(package_info().name)` + `.log`, 이름은 `productName` = `TAIDE` | 같은 파일 719·780·184, `tauri-codegen-2.6.3/src/context.rs` 268, `src-tauri/tauri.conf.json` 3 |
| 회전 | `DEFAULT_MAX_FILE_SIZE = 40_000`, `KeepOne`, `FileOpenStrategy::Append`. 열 때 크기가 한도 이상이면 지우고 새로 열고, 쓰기 전 `size != 0 && size + 기록 > 한도`면 지우고 새로 엶 | 같은 파일 46-49·174-244·304-331 |
| 형식 | `[YYYY-MM-DD][HH:MM:SS][대상][수준] 문구`, UTC(`DEFAULT_TIMEZONE_STRATEGY = UseUtc`), 줄 끝 `\n`, 기록마다 flush | 같은 파일 421-438·786, `fern-0.7.1/src/log_impl.rs` 603-615 |
| 수준 | fern 기본 `Trace`, `level_for`는 모듈과 그 하위(`::`) 경로에 적용 | `fern-0.7.1/src/builders.rs` 137·594 |
| 시작 실패 | 플러그인 setup 오류는 `build(..).expect(..)`에서 앱 시작 실패 | `src-tauri/src/lib.rs` 1121-1122 |

### 2.2 동시 실행 방지(결정 5)

| 항목 | 원본 | 위치 |
| --- | --- | --- |
| 버전·feature | `tauri-plugin-single-instance` 2.4.3, `semver` feature 꺼짐(의존성 목록에 `semver` 없음, `src-tauri/Cargo.toml` 92행 feature 없음) | `Cargo.lock` 5141-5155 |
| 소켓 경로 | `/tmp/{identifier의 '.'·'-'를 '_'로}_si.sock` → `/tmp/net_gumyo_taide_si.sock` | registry `tauri-plugin-single-instance-2.4.3/src/platform_impl/macos.rs` 61-72 |
| 시작 판정 | 연결 성공이면 알리고 `exit(0)`, `NotFound`·`ConnectionRefused`면 파일을 지우고 listen, 그 밖의 오류는 listen 없이 정상 실행 | 같은 파일 20-47 |
| 두 번째 실행이 보내는 것 | `cwd` + `\0\0` + `std::env::args()`(argv[0] 포함)를 `\0`로 이은 문자열, 응답 없이 닫음 | 같은 파일 78-93 |
| 주 인스턴스가 받는 것 | 연결마다 EOF까지 `read_to_string`, `split_once("\0\0")`, `split('\0')` → 콜백(args, cwd) | 같은 파일 95-132 |
| 종료 | `RunEvent::Exit`에서 소켓 파일 삭제 | 같은 파일 48-59 |
| TAIDE 콜백 | 메인 창 show·set_focus, `parse_cli_payload(&argv)`(argv[0] 건너뜀)가 있으면 `queue_external_open` + `AgentExternalOpen` | `src-tauri/src/lib.rs` 821-831, `crates/taide-agent/src/service.rs` 256-270 |

## 3. 구현

- `native/taide-native-app/src/file-log.rs`(새 모듈 `file_log`, `lib.rs` 알파벳 위치에 한 줄, 검사는 04 문서 1.8절대로 `file-log-tests.rs`에 두고 파일 끝에서 선언)
    - `RotatingFile`: 원본 `RotatingFile`의 KeepOne·Append 경로만(디렉터리 `create_dir_all`, `<디렉터리>/TAIDE.log` append 열기, 열 때·쓰기 전 회전, 기록마다 flush).
    - `MODULE_LEVELS`(19행): 원본 `level_for` 2개(`tungstenite`, `tokio_tungstenite` → Warn)와 native 프레임 루프·GPU 묶음 7개(`eframe`, `egui_wgpu`, `wgpu`, `wgpu_core`, `wgpu_hal`, `naga`, `winit` → Warn). 그 밖은 Trace. 모듈 일치는 fern처럼 같은 이름이나 `이름::` 하위.
    - `line`(107행): `[%Y-%m-%d][%H:%M:%S][대상][수준] 문구`, `chrono::Utc`(이미 있는 의존성).
    - `attach(directory)`(119행): 파일을 열고 전역 sink를 한 번 설정한 뒤 `log::set_max_level(Trace)`. `enabled`·`log`는 sink가 있을 때만 동작하고 쓰기 실패는 stderr에 오류 종류만 남깁니다.
- `native/taide-native-app/src/stderr-log.rs`: 전역 `Logger`는 그대로 첫 줄에서 설치하고, Warn 이상은 stderr, 모든 기록은 `file_log::log`로 넘깁니다(`enabled`는 둘 중 하나라도 받으면 true). 첫 줄 설치를 유지해 `Launch::parse` 실패 같은 시작 오류가 계속 stderr에 보입니다.
- `native/taide-native-app/src/bootstrap.rs`: `PRODUCT_IDENTIFIER`를 공개, 공통 `product_home`, `product_log_dir(home)`(`home/Library/Logs/net.gumyo.taide`), `DataScope::log_dir(data_dir, 제품 공급자)`(Product → 공급자, Isolated → `<data_dir>/logs`, 공급자를 부르지 않음).
- `native/taide-native-app/src/single-instance.rs`
    - `tauri_socket_path(identifier)`(71행), `tauri_relay_socket(scope)`(80행: Product만 `/tmp/net_gumyo_taide_si.sock`).
    - `start(native, tauri, arguments)`(123행): native 소켓 `acquire` 먼저(다른 native가 있으면 기존 ack 프로토콜로 중계하고 끝), 그다음 `tauri`가 있으면 `acquire_tauri`. 둘 중 하나라도 `Relayed`면 `None`(이미 잡은 native 소켓 파일은 drop으로 지움), 아니면 잡은 listener들(`Relays`)과 소켓 파일 목록.
    - `acquire_tauri`(170행): 원본 `init`과 같은 판정. 연결되면 `notify_tauri`(197행, 원본 `notify_singleton`과 같은 바이트) 후 `Relayed`, `ConnectionRefused`면 남은 소켓 파일을 지우고 bind, `NotFound`면 bind, 그 밖은 경고 후 `Unavailable`(listen 없이 실행).
    - 기존 `acquire`의 남은 소켓 제거·bind를 `remove_stale`·`claim`으로 꺼내 두 경로가 함께 씁니다(동작 같음).
    - `serve(.., Protocol)`(273행)와 `serve_relays`(256행). `Protocol::Tauri`는 `receive_tauri`(332행): EOF까지 읽고 `\0\0`·`\0`로 나눠 `parse_cli_payload`(원본 콜백과 같은 함수). 요청 처리와 창 올리기는 native 경로와 같은 `deliver`(358행)로 묶었습니다.
- `native/taide-native-app/src/domains/shell.rs`: `with_relay(relays: Relays)` → `serve_relays`.
- `native/taide-native-app/src/main.rs`: `home`을 한 번 읽고, `Launch::parse` → `single_instance::start(socket_path(data_dir), tauri_relay_socket(scope)로 만든 TauriRelay{cwd, argv[0]}, relay_arguments)`(`None`이면 창 없이 종료) → `file_log::attach(scope.log_dir(data_dir, || product_log_dir(home)))` → `restore` → 창 생성 `NativeApplication::for_launch` → `with_relay(relays)`. 원본처럼 두 번째 실행은 로그를 열기 전에 끝나고, 로그는 복원 전에 열려 복원 경고도 파일에 남습니다.

### 원본과 다르게 둔 점(근거)

1. 콘솔 대상: 원본은 Stdout에 Trace까지 씁니다. native는 shell 사양 4.1 결정 3 A(stderr, Warn 이상)를 유지했습니다. 파일 대상만 원본과 같게 했습니다.
2. 프레임 루프·GPU 묶음 Warn: 원본 렌더러(WKWebView)는 Rust 로그를 내지 않지만 native 프레임 루프는 이벤트·프레임마다 trace를 냅니다(확인: `experiments/native-shell-spike/vendor/eframe/src/native/run.rs` 108·115·129·135·212행 `log::trace!`). Trace 그대로면 40,000바이트 KeepOne 파일이 1초 안에 여러 번 지워져 원본 파일이 담던 앱·공유 crate 기록이 남지 않습니다. 원본이 시끄러운 의존성(tungstenite)을 Warn으로 낮춘 방식을 native 전용 렌더 묶음에 같이 적용했습니다. `winit`은 `tracing`을 쓰고(native lockfile 의존 목록) native의 `tracing`은 `log`로 넘어오므로 같은 묶음에 넣었습니다. `wgpu*`·`naga`·`winit` 소스는 이 환경의 registry에 풀려 있지 않아 줄 단위로 확인하지 못했습니다(eframe만 확인). 실기에서 로그 파일이 여전히 빨리 회전하면 대상을 다시 봅니다(10절 8번).
3. Tauri 소켓 권한: native가 잡은 Tauri 소켓은 기존 native 소켓과 같은 `0600`입니다(원본은 umask 기본값). 같은 사용자의 Tauri 실행은 그대로 연결됩니다.
4. Tauri 프로토콜 수신 상한: 원본은 크기·시간 제한 없이 `read_to_string`합니다. native는 기존 native 소켓과 같은 `MAX_RELAY_BYTES`(64KiB)·`RELAY_READ_TIMEOUT`(2초) 안에서 읽고, 넘거나 UTF-8이 아니면 무시합니다(원본도 UTF-8이 아니면 콜백을 부르지 않음).
5. 남은 소켓 정리: 원본은 경로의 파일을 종류와 관계없이 지웁니다. native는 소켓 파일일 때만 지웁니다(기존 native 소켓과 같음).
6. 로그 디렉터리를 열지 못하면 native는 `main`이 오류를 돌려 실행을 끝냅니다. 원본도 플러그인 setup 오류로 `build(..).expect`에서 시작에 실패합니다.

### 로그에 비밀 값이 들어가는지(결정 4 확인)

- native 앱·UI·편집기·터미널 crate와 공유 `crates/`에서 `log::`/`tracing::` 기록 호출의 인자에 `token`·`secret`·`password`·`credential`·`authorization`·`bearer`·`api_key`가 들어간 곳을 여러 줄 검색(`rg -U`)했습니다. 걸린 것은 편집기 구문 토큰 경고 2건(`editor-syntax.rs` 149·688행)뿐입니다. 원격·IDE·agent hook 서버 crate(`taide-agent`, `taide-remote`, `taide-ide`, `taide-infra`)에는 URL·query·request·header를 기록하는 호출이 없습니다. agent hook URL의 `?token=`은 기록되지 않습니다.
- 터미널 fork의 title·hyperlink·PTY·clipboard payload 로그는 이미 redaction되어 있습니다(`native/taide-native-terminal/vendor/alacritty-terminal/UPSTREAM.md` 7행).
- 원본과 다른 점: native lockfile의 `tracing`은 `log` feature가 켜져 있어(`native/taide-native-app/Cargo.lock` 6889-6898) `tracing` 이벤트가 `log`로 넘어와 Trace 파일에 남을 수 있습니다. Tauri lockfile의 `tracing`에는 `log` feature가 없습니다(`Cargo.lock` 5673-5681). native lockfile에서 `tracing`을 쓰는 패키지는 `winit`(Warn 목록에 있음), `hyper-util`, `quinn`·`quinn-proto`·`quinn-udp`, `calloop`, `zbus`(Linux 전용)입니다(`rg -U`로 의존 목록 확인, `h2`는 native lockfile에 없음). `hyper-util`·`quinn` 소스는 이 환경의 registry에 풀려 있지 않아 기록 인자를 줄 단위로 확인하지 못했습니다. 그래서 실기 항목(10절 8번)으로 로그 파일에서 토큰 문자열을 검색해 확인합니다.
- 메인 결정 4의 "`--data-dir` 실행은 실제 로그 폴더에 쓰지 않음"은 `DataScope::log_dir` 검사로 확인합니다(Isolated는 제품 공급자를 부르지 않고 `<data-dir>/logs`).

## 4. 자동 검사

모두 임시 디렉터리·임시 소켓 경로(`std::env::temp_dir()` 아래 `taide-native-<해시>.sock`)·합성 home 문자열만 씁니다. 실제 `/tmp/net_gumyo_taide_si.sock`, 실제 `~/Library/Logs`, 실제 Keychain은 열지 않습니다(`tauri_socket_path`·`tauri_relay_socket` 검사는 경로 문자열만 비교).

| 검사 | 확인하는 것 |
| --- | --- |
| `file_log::tests::원본_플러그인처럼_utc_날짜와_시각_대상_수준_문구를_한_줄로_쓴다` | 고정 UTC 시각으로 `[2026-12-01][03:04:05][taide_native_app::bootstrap][WARN] restore warning` |
| `file_log::tests::원본_level_for의_웹소켓과_native_프레임_루프는_warn부터이고_나머지는_trace까지_기록한다` | `tungstenite`·`tokio_tungstenite`·프레임 루프 묶음은 Warn부터, 하위 모듈 포함, `tungstenite_extension` 같은 접두 일치는 제외, 앱·`hyper`는 Trace, sink가 없으면 `enabled` false |
| `file_log::tests::로그_파일은_append로_이어_쓰고_한도를_넘을_기록_전에_지우고_새로_시작하며_한도_이상인_기존_파일은_열_때_비운다` | 임시 `.../Logs/net.gumyo.taide/TAIDE.log` 생성, 다시 열어 append, 한도 초과 직전 회전, 한도 이상 기존 파일은 열 때 비움, 빈 파일에는 한도보다 긴 기록도 씀 |
| `stderr_log::tests::경고_이상만_기록하고_수준과_대상과_문구를_한_줄로_쓴다` | 파일 sink가 없으면 기존 stderr 동작 그대로 |
| `bootstrap::launch_tests::파일_로그는_제품_실행이면_tauri_app_log_dir이고_data_dir_실행이면_그_디렉터리_아래이며_제품_경로를_묻지_않는다` | 제품 실행 → `/synthetic-home/Library/Logs/net.gumyo.taide`, home 없음 → 오류, `--data-dir` 실행 → `<data-dir>/logs`이고 제품 공급자 미호출 |
| `bootstrap::launch_tests::제품_data_dir는_..._실행을_거부한다`(앞 묶음 검사에 `product_log_dir` 거부 추가) | 상대·빈·없는 home 거부 |
| `single_instance::tests::tauri_소켓은_원본_플러그인의_macos_경로이고_data_dir_실행은_tauri_소켓을_쓰지_않는다` | `/tmp/net_gumyo_taide_si.sock`, `.`·`-` 치환, Product만 Tauri 소켓, 격리 `start`는 Tauri listener 없음, drop 뒤 소켓 파일 삭제 |
| `single_instance::tests::제품_실행은_살아있는_tauri_앱에_원본_두번째_실행_형식으로_인자를_넘기고_창_없이_끝나며_자기_소켓을_지운다` | 원본 listener(macos.rs 105-110을 그대로 옮긴 oracle)가 받은 `cwd`와 `[program, 파일, --wait-marker, m]`, 원본 `parse_cli_payload` 결과, `start`가 `None`, native 소켓 파일 삭제 |
| `single_instance::tests::주_인스턴스인_제품_실행은_tauri_소켓을_원본_프로토콜로_받아_나중_tauri_실행의_인자를_열고_native끼리는_native_소켓으로_중계한다` | 두 소켓 claim·Tauri 소켓 `0600`, 원본 두 번째 실행 형식(macos.rs 78-93 oracle) → 실제 `AppServices` 큐에 파일·marker, `AgentExternalOpen` 알림, 창 올리기, 파일 없는 Tauri 실행은 창만 올림, 다음 native 실행은 native 소켓(ack)으로 중계, 종료 시 두 소켓 파일 삭제 |
| `single_instance::tests::tauri_소켓의_남은_파일은_바꾸고_utf8이_아니거나_상한을_넘는_내용은_열지_않는다` | 남은 Tauri 소켓 교체, 잘못된 UTF-8·64KiB 초과 연결은 큐에 넣지 않고 다음 정상 연결만 처리, drop 뒤 삭제 |
| 기존 `single_instance::tests` 3개, `external_open::tests` 4개, `data_path_tests` 2개, `bootstrap::launch_tests` 2개, `tests/host.rs` 1개 | 프로토콜 인자 추가·`deliver` 분리 뒤에도 기존 중계·외부 열기·제품 경로 복원 그대로 |

실제 앱 경로: `main.rs`가 위 함수들(`tauri_relay_socket` → `start` → `DataScope::log_dir` → `file_log::attach`, 창 생성의 `with_relay` → `serve_relays`)만 부르므로 검사한 함수가 제품 경로와 같습니다. `main.rs` 자체는 실제 홈·실제 소켓을 쓰므로 실행하지 않았습니다(금지, 10절 실기).

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path .../native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir .../targets/shell-15` | 성공. 첫 실행에서 새 경고 1건(`single-instance.rs`의 `Sockets` 감싼 구조체 필드 미사용) → 감싼 구조체를 없애고 `start`가 `Vec<SocketFile>`를 돌려주게 고침. 재실행(`--message-format short`)에서 바꾼 파일의 경고 없음(남은 경고는 모두 기존 파일) |
| `cargo test --quiet ... --lib ... -- single_instance::tests file_log::tests stderr_log::tests bootstrap::launch_tests external_open::tests data_path_tests --test-threads=2` | 21 통과, 0 실패 |
| `cargo fmt --manifest-path .../native/taide-native-app/Cargo.toml -- --check` | 첫 실행 실패(이번에 고친 4개 파일의 줄바꿈만) → `cargo fmt` 적용(바뀐 파일은 그 4개뿐, `git status`로 확인) → 재실행 통과 |
| 포맷 뒤 `cargo test ... --lib ... -- (위 6개 필터) string_audit --test-threads=2` | 23 통과, 0 실패(string_audit 2 포함, 사용자에게 보이는 문구 추가 없음) |
| `cargo test --quiet ... --test host ... -- 실행_설정의_data_dir_인자는 --test-threads=2` | 1 통과 |
| `file_log` 검사를 모듈 안 `mod tests`에서 `file-log-tests.rs`로 옮긴 뒤(04 문서 1.8절) `cargo fmt ... -- --check` | 통과 |
| 같은 뒤 `cargo test ... --lib ... -- (위 6개 필터) string_audit --test-threads=2` | 23 통과, 0 실패(최종 코드). 이 이동은 lib 검사 모듈만 바꿔 `--all-targets` check는 다시 돌리지 않았고, lib 본문은 이 test 빌드가 컴파일했습니다 |

실패 테스트 먼저: 새 검사와 구현을 같은 단계에서 썼습니다. 새 API가 없으면 컴파일되지 않으므로 "검사만 있고 실패" 상태는 관찰하지 않았습니다. 대신 원본 동작은 원본 소스를 그대로 옮긴 oracle(Tauri listener·두 번째 실행)과 원본 함수(`parse_cli_payload`)로 대조했습니다.

실행하지 않은 것: 앱 전체 테스트(메인 병합 게이트), UI crate·remote-web 검사(이번 변경은 앱 crate만), `main.rs` 실제 실행과 실제 Tauri 앱과의 공존·실제 로그 폴더(금지, 10절 실기).

## 6. 데이터·파일 공존과 Tauri 복귀

앞 묶음 4절(데이터 형식 호환)에 더해 이번 묶음이 만든 파일·소켓:

1. 로그 파일: 제품 실행은 Tauri와 같은 `~/Library/Logs/net.gumyo.taide/TAIDE.log`에 같은 형식·같은 회전으로 씁니다. Tauri로 돌아가면 원본이 Append로 이어 쓰고 40,000바이트 규칙도 같아 충돌하지 않습니다. 두 앱이 동시에 쓰는 일은 아래 소켓 규칙이 막습니다. `--data-dir` 실행의 `<data-dir>/logs/`는 격리 디렉터리 안이라 Tauri가 보지 않습니다(제품 data dir에는 `logs/`를 만들지 않음).
2. Tauri 소켓 `/tmp/net_gumyo_taide_si.sock`: native가 정상 종료하면 지웁니다(`SocketFile` drop). native가 비정상 종료해 파일이 남아도 다음 Tauri 실행은 `ConnectionRefused`로 원본 `socket_cleanup` 후 listen합니다(macos.rs 32-35). native 다음 실행도 같은 판정으로 교체합니다.
3. native 소켓 `temp_dir()/taide-native-<해시>.sock`: Tauri는 모르고 쓰지 않습니다.

남는 틈(Tauri 쪽이 native를 감지하지 못하는 경우):

1. native가 Tauri 소켓을 잡지 못한 경우: 연결 오류가 `NotFound`·`ConnectionRefused` 밖(예: 다른 macOS 사용자가 같은 `/tmp` 경로를 잡아 `PermissionDenied`)이거나 bind가 실패하면 원본처럼 경고만 남기고 소켓 없이 실행합니다. 그 뒤 Tauri를 실행하면 Tauri도 주 인스턴스가 되어 같은 데이터 디렉터리를 동시에 엽니다. `/tmp` 경로를 사용자끼리 공유하는 것은 원본 플러그인의 한계와 같습니다.
2. 동시 시작 경쟁: 두 앱이 거의 같은 순간에 시작해 둘 다 소켓이 없다고 판정하면 늦게 bind한 쪽이 실패하고(native는 `Unavailable`, Tauri는 "launching normally") 둘 다 실행됩니다. 원본 두 Tauri 실행 사이에도 있는 틈입니다.
3. 다른 소켓 이름을 쓰는 Tauri: `tauri dev`(`net.gumyo.taide.dev`)는 소켓·데이터 경로가 모두 달라 공존 문제가 없습니다. 앞으로 Tauri 쪽이 identifier를 바꾸거나 플러그인 `semver` feature를 켜면 소켓 이름이 바뀌어 서로 감지하지 못합니다. `v0.3.0`은 이 구현과 맞습니다.
4. `--data-dir` 실행은 Tauri 소켓을 보지 않습니다(격리 데이터라 공존 대상이 아님).

## 7. Tauri로 되돌리는 절차(32-3 절차 1, 앞 묶음 6절을 이 묶음 기준으로 다시 씀)

1. native 앱을 종료합니다(메뉴 Quit 또는 ⌘Q). 종료 때 layout·session 저장, wait marker 정리, Tauri·native 소켓 파일 삭제가 끝납니다.
2. `v0.3.0` dmg(GitHub Release, `SHA256SUMS.txt`로 확인)를 `/Applications/TAIDE.app`에 설치합니다. native 번들이 그 위치를 차지했다면 먼저 옮겨 둡니다.
3. Tauri 앱을 실행합니다. 같은 `~/Library/Application Support/net.gumyo.taide`를 읽고 같은 `~/Library/Logs/net.gumyo.taide/TAIDE.log`에 이어 씁니다. native가 비정상 종료해 `/tmp/net_gumyo_taide_si.sock`이 남아 있어도 Tauri가 지우고 시작합니다.
4. 확인: 프로젝트 목록·활성 프로젝트, 탭, 설정(테마·언어), hot-exit 초안, 사용자 테마·언어팩·snippet·plugin, LSP 서버 경로.
5. Keychain: 제품 경로 native는 Tauri와 같은 서비스명 `net.gumyo.taide`를 쓰므로 토큰 재입력이 필요 없습니다. `--data-dir`로만 쓴 토큰은 `net.gumyo.taide.native-isolated`에 있어 Tauri가 읽지 않습니다(필요 없으면 키체인 접근에서 그 항목을 지움).
6. native만 쓴 파일: `native-window-state.json`은 Tauri가 읽지 않으므로 그대로 둬도 됩니다. hot-exit mirror의 `write_id` 키는 Tauri가 무시합니다. 로그 파일은 같은 파일이라 처리할 것이 없습니다.
7. agent hooks: native 실행 중 `agentHooksEnabled`가 true였다면 홈 hook 파일과 프로젝트 `.claude/settings.local.json`이 native hook 서버 주소로 바뀌어 있습니다. Tauri는 부팅 때(`src-tauri/src/lib.rs` 1038)와 프로젝트 capability 연결 때 같은 reconcile로 자기 주소를 다시 씁니다.
8. 미래 layout 주의(앞 묶음 4절 남는 틈): 더 새 버전이 쓴 layout은 이전 버전이 기본 layout으로 바꿉니다.
9. 되돌린 뒤 native를 다시 쓰려면 Tauri를 종료한 뒤 실행합니다. Tauri가 실행 중이면 native는 인자를 Tauri에 넘기고 창 없이 끝납니다.

## 8. 범위 밖 수정

- `docs/handoff/native-completion/02-stack-and-environment.md` 302행 아래에 한 줄: `--data-dir` 없는 실행이 실제 로그 파일에 쓰고 실제 Tauri 소켓에 연결한다는 운영 주의. 다른 작업자가 `--data-dir` 없이 native를 띄우면 사용자 TAIDE 앱에 파일 열기 요청이 가므로 앞 묶음의 같은 위치 갱신 줄 옆에 덧붙였습니다.
- `docs/quality-assurance/2026-12-01-native-lane-shell-15-data-path.md` 8절 끝에 이 묶음으로 1·2번이 끝났다는 갱신 한 줄.

## 9. 남은 범위

1. 실제 데이터 왕복과 Tauri 공존 확인은 사용자 실기(10절).
2. CLI가 native 번들을 찾는 경로(`/Applications/TAIDE.app/Contents/MacOS/TAIDE`)는 31-B6 패키징·32 cutover 범위입니다. 그 전 실기는 `TAIDE_APP_PATH`로 native 실행 파일을 가리킵니다.
3. 프레임 루프 묶음의 Warn 목록은 실기 로그를 보고 조정할 수 있습니다(3절 원본과 다른 점 2).

## 10. 사용자 실기 항목

1. 데이터 백업: Tauri 앱을 종료하고 `~/Library/Application Support/net.gumyo.taide`를 다른 위치로 복사합니다. 필요하면 `~/Library/Logs/net.gumyo.taide`도 복사합니다.
2. agent hooks 확인: 백업한 `settings.json`의 `agentHooksEnabled`가 true이면 native가 프로젝트를 열 때 홈 hook 파일과 각 프로젝트 `.claude/settings.local.json`을 native hook 서버 주소로 다시 씁니다. 원하지 않으면 먼저 Tauri에서 끄거나 해당 파일을 백업합니다. `ideIntegrationEnabled`가 true이면 IDE lockfile을 `~/.claude/ide`에 씁니다.
3. `--data-dir` 없이 native 실행: 프로젝트 목록·활성 프로젝트·탭·설정·hot-exit 초안·테마·언어팩·snippet·plugin·LSP 경로가 Tauri와 같은지 확인합니다.
4. Keychain 접근 허용 대화상자: AI·GitHub·원격 토큰 상태를 여는 순간 macOS가 다른 서명의 실행 파일에 기존 `net.gumyo.taide` 항목 접근을 허용할지 물을 수 있습니다. 허용 뒤 토큰이 재입력 없이 쓰이는지 확인합니다.
5. CLI: `TAIDE_APP_PATH=<native 실행 파일> taide <파일>`과 `taide --wait <파일>`(탭을 닫으면 CLI 반환), 실행 중 두 번째 실행의 중계를 확인합니다.
6. Tauri 공존(결정 5):
    1. Tauri `v0.3.0` 실행 중 native를 `--data-dir` 없이 실행 → native 창이 뜨지 않고 끝나며 Tauri 창이 앞으로 옵니다. 파일 인자를 줬으면 Tauri에 그 파일이 열립니다.
    2. native 실행 중 Tauri를 Dock·Finder로 실행 → Tauri 창이 뜨지 않고 native 창이 앞으로 옵니다. `TAIDE_APP_PATH=/Applications/TAIDE.app/Contents/MacOS/TAIDE taide <파일>`이면 native에 그 파일이 열리고, `--wait`이면 native에서 탭을 닫을 때 CLI가 돌아옵니다.
    3. native 종료 뒤 `/tmp/net_gumyo_taide_si.sock`이 남지 않는지 확인합니다.
7. Tauri `v0.3.0` 왕복: native 종료 → 7절 절차로 Tauri 실행 → 같은 데이터 확인 → Tauri 종료 → 다시 native 실행.
8. 파일 로그(결정 4): native 사용 뒤 `~/Library/Logs/net.gumyo.taide/TAIDE.log`에 `[날짜][시각][대상][수준]` 형식의 native 기록이 Tauri 기록 뒤에 이어지는지, 창을 움직이고 입력하는 동안 파일이 1초 안에 계속 비워지지 않는지(프레임 루프 기록이 넘치지 않는지) 확인합니다. AI·GitHub·원격 접속·agent hook·IDE 연동을 쓴 뒤 그 파일에서 토큰 문자열(Keychain의 실제 값 앞부분, `token=`, `Bearer`)을 검색해 없음을 확인합니다.
9. 결과를 이 문서 또는 실기 체크시트에 기록합니다.

## 11. 수정(2026-12-01, shell-15 lane 리뷰 반영)

차단 항목은 없었습니다. 과대 판정 2건은 근거를 보강했고, 그 과정에서 찾은 결함 1건과 비차단 3건(첫 인자 방어, 파일 sink 주입 검사, Warn 목록)을 고쳤습니다. 판정은 lane 기준(구현 + 실제 앱 경로 + 자동 검사)으로 complete를 유지합니다.

### 11.1 과대 판정 1: 로그 토큰 확인과 Tauri 공존 검증 방식

- 3절 정정: "native lockfile의 `tracing`은 `log` feature가 켜져 있어 `tracing` 이벤트가 `log`로 넘어온다"와 3절 '원본과 다르게 둔 점' 2의 "native의 `tracing`은 `log`로 넘어오므로"는 실제 빌드와 다릅니다. lockfile은 모든 플랫폼·feature의 합집합입니다. 이 lane target에서 컴파일된 `tracing` 단위 4개의 fingerprint(`targets/shell-15/debug/build/tracing/<hash>/fingerprint/lib-tracing.json`)는 features가 `["std"]` 3개와 `["attributes", "default", "std", "tracing-attributes"]` 1개이고 `log`·`log-always`가 없습니다. `tracing` 0.1.44는 `log` feature가 없으면 `__tracing_log!`를 빈 매크로로 둡니다(`tracing-0.1.44/src/macros.rs` 3256-3261). 그래서 macOS 빌드에서 `hyper-util`·`winit`의 tracing 이벤트는 `log`로 넘어오지 않고 파일 로그에 들어가지 않습니다. `quinn`·`quinn-proto`·`quinn-udp`·`calloop`는 이 target에 빌드 산출물이 없습니다(`debug/build/quinn*`·`calloop` 없음, reqwest `http3` feature 꺼짐이라 `h3`가 lockfile에 없고 `quinn` 항목은 weak feature `quinn?/ring` 기재).
- 앞 묶음이 registry 소스를 찾지 못한 이유: native 빌드의 CARGO_HOME registry는 `/Users/hyunseokbyun/development/rust/cargo/registry/src/index.crates.io-1949cf8c6b5b557f`입니다(target dep-info `debug/build/winit/<hash>/out/winit-<hash>.d`의 소스 경로로 확인). 앞 묶음은 `~/.cargo/registry`만 봤습니다. 참고로 `hyper-util` 0.1.20의 tracing 호출(client/legacy `pool.rs`·`client.rs`·`connect/http.rs`)이 남기는 값은 pool key(scheme + authority), 소켓 주소, 오류 값뿐이고 연결 대상 URI는 `domain_as_uri`(client.rs 957-964)가 path·query를 `/`로 바꿉니다.
- 원본과 같은 범위: `log`를 직접 쓰는 공유 의존성 `reqwest` 0.12.28·`notify` 8.2.0은 Tauri lockfile에도 같은 버전이 있고 원본 fern Trace 파일도 같은 기록을 받았습니다. reqwest의 `starting new connection: {dst:?}`(connect.rs 929)의 `dst`는 위 authority 전용 URI이고, 원시 송수신 바이트를 남기는 `connection_verbose`는 `crates`·`native`·`src-tauri/src` 어디서도 쓰지 않습니다(rg 0건).
- 근거 보강 중 찾은 결함: native 전용 `egui-winit` 0.36.2가 모든 키 입력을 Trace로 기록합니다(`src/lib.rs` 1007-1013, `logical Character("…") -> …`). 원본은 WebView가 입력을 받아 Rust 로그에 키가 없습니다. 파일 로그는 Trace라 설정의 토큰 입력란 등에 친 문자가 한 글자씩 남습니다. `MODULE_LEVELS`에 `egui_winit`(Warn)을 넣었습니다. 같은 근거(원본 터미널은 WebView의 xterm.js라 Rust 로그 없음)로 native 터미널 에뮬레이터 `alacritty_terminal`(fork, 출력마다 `Linefeed`·`Carriage return`·커서 이동 trace, `term/mod.rs` 912-2567)과 `vte`(fork `ansi.rs` 1390-1879의 `[unhandled …]` debug, Tauri lockfile의 `vte` 0.14.1은 `log` 의존 없음)도 Warn으로 두었습니다. 이 둘은 fork에서 내용이 이미 redaction돼 비밀 노출은 아니고, 터미널 출력이 많을 때 40,000바이트 파일이 계속 회전해 원본 파일이 담던 기록이 사라지는 것을 막습니다.
- 그 밖에 확인한 native 전용 crate: vendored `egui`(`vendor/egui-input`)의 trace·debug는 글꼴 적재·discard 요청·텍스처 forget·viewport 제거뿐이고 입력 내용이 없어 Trace로 둡니다. `epaint`·`emath`·`ecolor`·`accesskit_winit`·`accesskit_macos`는 info 이하 호출 0건, `arboard` 3.6.1은 linux/x11에만 있습니다. native 자체 crate(`taide-native-ui`·`-app`·`-editor`·`-syntax`·`-retained`·`-terminal`의 `src`)의 info 이하 호출은 3건(`ide-server.rs` 98, `lsp-process.rs` 104, `editor-rename-controller.rs` 352)이고 입력·토큰이 없습니다.
- 남는 미확인: Tauri 공존과 rollback은 실제 Tauri 프로세스가 아니라 원본 소스(macos.rs 78-93·105-110)를 옮긴 oracle과 원본 함수로 검증했습니다. 실기(10절 6·7번) 전까지는 미확인으로 읽습니다. 10절 8번의 토큰 검색도 최종 확인으로 남기고, 설정의 토큰 입력란에 친 문자열이 파일에 없는지 함께 봅니다.

### 11.2 과대 판정 2: all-targets 재실행

file-log 검사를 별도 파일로 옮긴 뒤와 이번 수정 뒤의 `--all-targets` check를 다시 실행했고 성공했습니다(11.4). 이번에는 실패 검사를 먼저 관찰했습니다(11.4 첫 줄).

### 11.3 비차단 처리

| 리뷰 항목 | 처리 |
| --- | --- |
| `Launch::parse` 첫 인자가 `--data-dir=…`·오타일 때 제품 경로로 실행 | 반영. 첫 인자가 `--data-dir`로 시작하지만 같지 않으면 제품 경로 공급자를 부르기 전에 거부합니다(`bootstrap.rs` `Launch::parse`). CLI는 파일을 절대 경로로만 넘겨(`crates/taide-cli/src/main.rs` `normalize_absolute` 80, 258-261) 정상 중계 인자에는 영향이 없습니다. 검사: `data_dir_실행은_…` 거부 목록에 `--data-dir=/tmp/native-test-data`, `--data-directory` 추가(제품 공급자 미호출도 확인) |
| attach 뒤 실제 파일 기록 경로 자동 검사 없음 | 반영. 기록 경로를 `FileLog`(open·write) 인스턴스로 꺼내고 전역 `attach`·`log`는 그 인스턴스에 위임합니다. 새 검사 `열린_파일_로그는_받는_기록만_원본_형식으로_쓰고_native_키_입력과_터미널_에뮬레이터의_낮은_수준_기록은_남기지_않는다`가 임시 디렉터리의 실제 `TAIDE.log` 내용을 확인합니다. 남는 것: 전역 `OnceLock` 설정, `log::set_max_level(Trace)`, `stderr_log::Logger::log` → `file_log::log` 한 줄 위임은 전역 상태라 다른 검사(`enabled` false 단정)와 충돌해 자동 검사 밖이고 10절 8번 실기로 확인합니다 |
| `start`가 native 소켓 bind 뒤 Tauri 소켓 확인 | 변경 없음. 리뷰 판단대로 결과가 맞고 시간 창이 좁습니다 |
| `RotatingFile::rotate`의 `remove_file` 실패 반복 | 변경 없음. 원본 플러그인과 같은 구조입니다 |
| `MODULE_LEVELS`에 egui_winit 등 없음 | 반영(11.1). `egui_extras`는 native lockfile에 없고, `notify`는 원본과 같은 버전·같은 범위라 Trace로 둡니다 |
| hyper-util·quinn tracing → log 미확인 | 닫음(11.1). macOS 빌드의 `tracing`에 `log` feature가 없습니다 |
| 문서 잔재(10 문서 74행, 01 문서 221행, 20 문서 449행, data-path QA 7절) | 변경 없음. 뒤의 갱신 줄이 현재 상태이고 병합 때 메인이 정리합니다 |

이번 수정이 바꾼 파일은 `file-log.rs`·`file-log-tests.rs`·`bootstrap.rs`·`bootstrap-launch-tests.rs`와 이 문서·기능표 shell-15 행뿐입니다. 공유 파일(`lib.rs`·`domains/shell.rs`·`main.rs`)과 Cargo 파일은 이번에 바꾸지 않았습니다.

### 11.4 검증

| 명령 | 결과 |
| --- | --- |
| 수정 전 `cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir .../targets/shell-15 -- file_log::tests bootstrap::launch_tests --test-threads=2` | 6 통과, 2 실패(새 파일 로그 검사: `egui_winit` TRACE·`alacritty_terminal` TRACE·`vte` DEBUG 줄이 파일에 남음, `data_dir_실행은_…`: `--data-dir=…`가 Ok). `FileLog` 분리만 한 상태에서 실행 |
| `cargo fmt --manifest-path .../native/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo test --quiet ... --lib ... -- single_instance::tests file_log::tests stderr_log::tests bootstrap::launch_tests external_open::tests data_path_tests string_audit --test-threads=2` | 24 통과, 0 실패(앞 묶음 23 + 새 파일 로그 검사 1) |
| `cargo check --quiet --manifest-path .../native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir .../targets/shell-15 --message-format short` | 성공. 경고는 모두 이 lane이 바꾸지 않은 파일(`editor-schema-transport.rs`, `preview_svg.rs`, `preview_web_published.rs`, `editor-code-actions.rs`, `zen.rs`, `application-inlay-hints-tests.rs`, vendor) |
| `cargo test --quiet ... --test host ... -- 실행_설정의_data_dir_인자는 --test-threads=2` | 1 통과 |
| 빌드 뒤 `rg -o "\"features\":…" .../targets/shell-15/debug/build/tracing --glob lib-tracing.json` | 4개 단위 모두 `log` 없음(11.1) |

실행하지 않은 것: 앱 전체 테스트(메인 병합 게이트), UI crate·remote-web 검사(이번 수정은 앱 crate만), `main.rs` 실제 실행과 실제 로그 폴더·실제 Tauri 앱(금지, 10절 실기).
