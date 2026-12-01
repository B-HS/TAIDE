# native lane shell-15 — data-path 묶음(shell-15 1/2)

> 작성일: 2026-12-01 · lane shell-15(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/shell-15`, 브랜치 `lane/shell-15`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/shell-15`)
> 근거: 사용자 결정 `docs/acknowledge/2026-12-01-native-user-decisions.md` 3번("Tauri와 같은 경로로 구현만"), 이 lane의 메인 채택 결정 1·2·3·6, `docs/handoff/native-completion/10-remaining-shell.md` 3.4절, `20-gates-31-33.md` 32-1·32-2·32-3, `30-pending-permissions.md` 머리 2026-12-01 갱신(P05·P06 대체).
> 시작 시 `git status`는 깨끗했습니다(앞 묶음의 미커밋 변경 없음).

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| shell-15 | partial | partial | 결정 1·2·3·6 구현: `--data-dir`가 없으면 Tauri app data 디렉터리와 Keychain 서비스 `net.gumyo.taide`를 쓰고, `--data-dir`는 검사·개발용 격리 실행(격리 서비스명 유지)으로 남깁니다. CLI가 넘기는 `<파일들> [--wait-marker m]`를 그대로 받습니다. 실제 앱 경로(main.rs → `Launch::parse` → `restore` → `NativeApplication::for_launch`)와 Tauri 형식 데이터 복원·미래 schema 거부·Tauri 재복원 검사를 붙였습니다. 남은 것: 파일 로그(결정 4), Tauri 앱과 동시 실행 방지(결정 5)는 다음 묶음(shell-15 2/2), 실제 데이터 왕복은 사용자 실기 |
| shell-90, terminal-agent-57 | complete | complete | 비고의 "실제 `taide` CLI → native 연결은 shell-15 허락 뒤"를 현재 상태로 갱신(인자 형식 수용과 제품 경로 소켓 중계는 자동 검사, 실제 CLI 실행은 사용자 실기) |

## 2. 원본 동작 근거

| 항목 | 원본 | 위치 |
| --- | --- | --- |
| 데이터 경로 | `app.path().app_data_dir()` → `AppState::new(AppPaths::new(data_dir))` | `src-tauri/src/lib.rs` 914-915 |
| app_data_dir 정의 | `dirs::data_dir().join(identifier)`, macOS `data_dir` = `home_dir()/Library/Application Support` | cargo registry `tauri-2.11.5/src/path/desktop.rs` 247-251, `dirs-6.0.0/src/mac.rs` 12, `dirs-sys-0.5.0/src/lib.rs` 33-36(`HOME`이 비어 있지 않으면 그 값, 아니면 passwd) |
| identifier | `net.gumyo.taide` | `src-tauri/tauri.conf.json` 5 |
| Keychain 서비스 | `SecretStoreState::new(app.config().identifier.clone())` | `src-tauri/src/lib.rs` 929 |
| 복원 함수 | Tauri `restore_state` = 공유 `taide_runtime::project_actions::restore_state` | `src-tauri/src/domain/project/commands.rs` 567-568, `src-tauri/src/lib.rs` 917 |
| CLI 인자 | `TAIDE_APP_PATH` → `/Applications/TAIDE.app/Contents/MacOS/TAIDE` → `target/debug/taide`를 `<파일들> [--wait-marker <m>]`로 실행, `--data-dir` 없음 | `crates/taide-cli/src/main.rs` 15-18, 92-117, 119-135 |
| CLI 인자 해석 | 첫 경로 하나와 `--wait-marker` 값 | `crates/taide-agent/src/service.rs` 256-270 `parse_cli_payload` |
| dev identifier | `tauri dev`만 `net.gumyo.taide.dev` overlay를 씀(release와 데이터·로그·keyring 분리) | `scripts/tauri.ts` 15-22, `src-tauri/tauri.dev.conf.json` |

## 3. 구현

- `native/taide-native-app/src/bootstrap.rs`
    - `DataScope { Product, Isolated }`와 `secret_service()`(`net.gumyo.taide` / `net.gumyo.taide.native-isolated`), `secret_store()`.
    - `product_data_dir(home: Option<PathBuf>) -> AppResult<PathBuf>`: macOS에서 `home/Library/Application Support/net.gumyo.taide`. home이 없거나 절대 경로가 아니면 `AppError::Forbidden`. 비 macOS는 오류.
    - `Launch::parse(arguments, product_data_dir: impl FnOnce() -> AppResult<PathBuf>)`: 첫 인자가 `--data-dir`이면 기존 검증(절대 경로·루트 아님·`..` 없음)으로 격리 실행, 아니면 공급자를 한 번 불러 제품 경로를 쓰고 인자 전체를 `relay_arguments`로 둡니다. `Launch.scope` 필드 추가. 공급자는 `--data-dir` 실행에서 불리지 않습니다.
    - `LaunchConfig::parse`도 같은 공급자를 받습니다(`LaunchConfig { data_dir }` 구조는 그대로라 기존 `restore` 호출 검사는 바뀌지 않음).
    - `assemble`의 기본 secret 포트는 `DataScope::Isolated.secret_store()`(이전 `SECRET_SERVICE`와 같은 값).
- `native/taide-native-app/src/domains/shell.rs`: `NativeApplication::for_launch(.., scope)` = `new_with_secret_store(.., Some(scope.secret_store()))`. 공용 `application.rs`를 고치지 않으려고 shell 영역 파일 끝에 두었습니다.
- `native/taide-native-app/src/main.rs`: `Launch::parse(arguments, || product_data_dir(std::env::home_dir()))`, 창 생성에서 `NativeApplication::for_launch(.., scope)`. 실제 홈을 읽는 곳은 이 진입점 한 곳뿐입니다.
- 단일 인스턴스 소켓은 그대로 `socket_path(&config.data_dir)`라 제품 경로 실행끼리는 제품 경로 해시 소켓으로 중계합니다.

### 원본과 다르게 둔 점(근거)

1. `HOME`이 빈 문자열이면 원본(dirs)은 passwd 항목으로 넘어가지만 native는 실행을 거부합니다. std `env::home_dir()`는 `HOME`이 없을 때만 passwd로 넘어가고, 빈 값을 위한 passwd 조회는 libc 직접 의존이 필요합니다(Cargo 변경 금지). 빈 `HOME`은 정상 로그인 세션에서 생기지 않습니다.
2. dev identifier(`net.gumyo.taide.dev`)는 따라 하지 않았습니다. 원본은 `tauri dev` 명령에만 overlay를 붙이고 native에는 그에 해당하는 실행 명령이 없습니다. 메인 채택 결정 1이 `--data-dir` 없는 실행의 경로를 `net.gumyo.taide` 하나로 정했고, 개발·검사 실행의 격리는 `--data-dir`(결정 3)이 맡습니다. 그래서 `--data-dir` 없이 `cargo run`하면 실제 사용자 데이터와 실제 Keychain을 씁니다(아래 7절 운영 주의).
3. 비 macOS는 오류입니다. 원본 출시 대상이 macOS뿐이고 10 문서 3.4(d)의 지시와 같습니다.
4. `--data-dir`가 첫 인자가 아니면 CLI 중계 인자로 취급합니다. 원본 CLI는 `--data-dir`를 넘기지 않으므로 인자 형식은 `[--data-dir <절대경로>] <CLI 중계 인자...>`(결정 3)입니다.

## 4. 데이터 호환과 Tauri 복귀 확인(결정 6)

코드로 확인한 것:

1. schema 상수가 `v0.3.0` 태그와 HEAD에서 같습니다(`git grep "pub const [A-Z_]*SCHEMA_VERSION\|pub const PLUGIN_MANIFEST_VERSION" v0.3.0|HEAD -- crates/taide-model/src`): layout 2, session 1, project 1, settings 1, theme 1, locale 1, plugin manifest 1.
2. `git diff v0.3.0 HEAD`에서 영속 모델의 형식 변화는 hot-exit mirror 파일의 `write_id` 키 하나입니다(`crates/taide-file/src/service.rs` `MirrorFile`, `skip_serializing_if = "Option::is_none"`). `v0.3.0`의 `MirrorFile`은 `deny_unknown_fields`가 없어 이 키를 무시합니다. settings·session·project·layout 모델 파일은 `v0.3.0` 이후 직렬화 형식 변경이 없고(`crates/taide-model/src/layout.rs`는 함수 `find_leaf` 추가뿐), 이 파일들에 `deny_unknown_fields`가 없습니다(`git grep deny_unknown_fields v0.3.0 -- crates/taide-model/src/{settings,project,layout}.rs crates/taide-settings/src/service.rs` 결과 없음).
3. native만 쓰는 것: data dir 루트의 `native-window-state.json`(`native/taide-native-app/src/window-state.rs` 13). 공유 crate에서 data dir 루트를 훑는 코드는 없고, `read_dir`은 `themes/`·`locales/`·`snippets/`·`plugins/`·`lsp/`·`projects/`·`buffers/` 아래만 읽습니다. Tauri 창 상태 플러그인 파일과 이름이 달라 서로 덮지 않습니다. 단일 인스턴스 소켓은 `std::env::temp_dir()` 아래라 data dir에 남지 않습니다. IDE lockfile은 `~/.claude/ide`(설정 `ideIntegrationEnabled`가 true일 때)이고 종료 때 지웁니다.
4. 미래 schema: 공유 코드가 거부하는 것은 layout(`version > 2`면 기본 layout, `crates/taide-layout/src/service.rs` 1301-1318)과 plugin manifest(`manifestVersion != 1`이면 `VersionMismatch`로 비활성, `crates/taide-plugin/src/service.rs` 177-180)입니다. settings·session·project에는 버전 게이트가 없습니다(settings schema는 1로 고정, 새 필드는 serde default로 추가하는 정책, `crates/taide-sync/src/service.rs` 260-270). 원본과 같은 공유 코드이므로 native도 같습니다.

자동 검사(`native/taide-native-app/src/application-data-path-tests.rs`, `domains/shell.rs` 끝에서 선언):

- `실제_app_data_dir_없는_실행은_제품_경로의_tauri_데이터를_복원해_cli_파일을_열고_tauri_복원이_결과를_다시_읽는다`: 임시 home 아래 `product_data_dir`로 만든 제품 경로에 Tauri v0.3.0 형식 파일(settings·session·project·layout v2·`write_id` 없는 hot-exit mirror·사용자 테마·언어팩·snippet·plugin·LSP 버전 디렉터리)을 둡니다. `Launch::parse([cli.md, --wait-marker, m], 주입 공급자)` → `Product` → `bootstrap::restore`에서 경고 없이 설정·세션·프로젝트·layout 탭·초안을 읽고, native가 부르는 공유 함수(`theme_get_for_settings`, `locale_list`, `snippet_list`, `plugin_list`, `latest_installed_version`)가 사용자 테마·언어팩·snippet·plugin·LSP 버전을 찾습니다. 실제 App(`new_with_secret_store`, 가짜 Keychain)이 사용자 언어팩을 적용하고 CLI 파일 탭을 복원 프로젝트에 열며 marker를 유지합니다. 종료 뒤 marker가 지워지고, native 창 상태 파일을 쓴 뒤 Tauri와 같은 `project_actions::restore_state`로 다시 읽으면 경고 없이 활성 프로젝트·두 탭·테마·언어·IDE/hooks 꺼짐이 그대로입니다.
- `제품_경로_복원은_지원하지_않는_미래_layout과_plugin_manifest를_거부하고_원본_파일을_보존한다`: layout `version 3` → 메모리는 기본 layout(Welcome·Terminal), 디스크 파일은 복원 단계에서 바이트 그대로. plugin `manifestVersion 2` → 비활성 `VersionMismatch`.

남는 틈: 미래 layout은 복원 뒤 native(원본 Tauri도 같음)가 layout을 저장하는 순간 기본 layout으로 덮입니다. 새 버전 TAIDE에서 이전 버전으로 돌아가면 그 프로젝트의 탭 배치가 사라집니다. 원본과 같은 동작이라 고치지 않았습니다.

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path .../native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir .../targets/shell-15` | 성공(경고는 모두 기존 파일) |
| `cargo test --quiet ... --lib ... -- bootstrap::launch_tests external_open::tests single_instance::tests data_path_tests --test-threads=2` | 12개 중 10 통과, 2 실패. 실패 2건은 검사 설계 오류였습니다: wait marker를 fixture 디렉터리에 만들어 원본 검증(`validate_wait_marker_path`, OS temp 바로 아래 `taide-wait-*`만 정리)에 맞지 않았고, 공유 `default_layout()`이 빈 탭이 아니라 Welcome·Terminal 탭을 가집니다. marker를 CLI처럼 `temp_dir()/taide-wait-<uuid>`에 만들고 기대값을 `default_layout()`의 탭 종류로 바꿨습니다(앱 코드 변경 없음) |
| `cargo test --quiet ... --lib ... -- data_path_tests --test-threads=2` | 2 통과 |
| 최종 코드로 같은 4개 필터 재실행(`bootstrap::launch_tests external_open::tests single_instance::tests data_path_tests`) | 12 통과, 0 실패 |
| `cargo test --quiet ... --test host ... -- 실행_설정의_data_dir_인자는 --test-threads=2` | 1 통과 |
| `cargo test --quiet ... --lib ... -- string_audit --test-threads=2` | 2 통과(사용자 문자열 추가 없음) |
| `cargo fmt --manifest-path .../native/taide-native-app/Cargo.toml -- --check` | 통과(`cargo fmt`가 바꾼 파일은 이번에 만든·고친 파일뿐) |

통과한 검사 이름: `bootstrap::launch_tests` 3(`data_dir가_없는_실행은_..._그대로_중계한다`, `data_dir_실행은_격리_경로와_격리_keychain_서비스를_유지하고_제품_경로를_묻지_않는다`, `제품_data_dir는_home_아래_tauri_app_data_경로이고_home이_절대경로가_아니면_실행을_거부한다`), `external_open::tests` 4, `single_instance::tests` 3(새 `data_dir_없는_cli_실행은_제품_경로의_소켓으로_cli_인자를_그대로_중계한다` 포함), `data_path_tests` 2, `tests/host.rs` 1.

바꾼 기존 검사(요구 변경, 결정 3 근거): `tests/host.rs`의 `실행_설정은_명시적_절대_data_dir만_허용한다` → `실행_설정의_data_dir_인자는_절대_경로만_허용하고_없으면_주입한_제품_경로를_쓴다`(빈 인자·`--data-dir`가 뒤에 오는 인자는 이제 제품 경로), `src/external-open-tests.rs`의 거부 목록에서 `["/work/notes.md", "--data-dir", "/tmp/data"]`를 뺐습니다(제품 경로 실행으로 `bootstrap::launch_tests`가 확인). `src/single-instance-tests.rs`의 `served()`는 소켓 경로를 받는 `served_at`을 부르도록 나눴습니다.

실행하지 않은 것: 앱 전체 테스트(메인이 병합 게이트에서 실행), UI crate·remote-web 검사(이번 변경은 앱 crate만 바꿈), 실제 데이터·실제 Keychain·실제 홈을 쓰는 실행(금지, 8절 사용자 실기).

## 6. Tauri로 되돌리는 절차(32-3 절차 1)

1. native 앱을 종료합니다(메뉴 Quit 또는 ⌘Q). 종료 때 layout·session 저장과 wait marker 정리가 끝납니다.
2. `v0.3.0` dmg(GitHub Release, `SHA256SUMS.txt`로 확인)를 내려받아 `/Applications/TAIDE.app`에 설치합니다. native 번들이 그 위치를 차지했다면 먼저 옮겨 둡니다.
3. Tauri 앱을 실행합니다. 같은 `~/Library/Application Support/net.gumyo.taide`를 읽습니다.
4. 확인: 프로젝트 목록·활성 프로젝트, 탭, 설정(테마·언어), hot-exit 초안, 사용자 테마·언어팩·snippet·plugin, LSP 서버 경로.
5. Keychain: 제품 경로로 실행한 native는 Tauri와 같은 서비스명 `net.gumyo.taide`를 쓰므로 토큰 재입력이 필요 없습니다. `--data-dir`로만 쓴 토큰은 `net.gumyo.taide.native-isolated`에 있어 Tauri가 읽지 않습니다(재입력 필요, 필요 없으면 키체인 접근에서 그 항목을 지움).
6. native만 쓴 파일: `native-window-state.json`은 Tauri가 읽지 않으므로 그대로 둬도 됩니다. hot-exit mirror의 `write_id` 키는 Tauri가 무시합니다.
7. agent hooks: native 실행 중 설정 `agentHooksEnabled`가 true였다면 홈 hook 파일과 프로젝트 `.claude/settings.local.json`이 native hook 서버 주소로 바뀌어 있습니다. Tauri는 부팅 때(`src-tauri/src/lib.rs` 1038)와 프로젝트 capability 연결 때 같은 reconcile로 자기 주소를 다시 씁니다.
8. 미래 layout 주의(4절 남는 틈): 더 새 버전이 쓴 layout은 이전 버전이 기본 layout으로 바꿉니다.

## 7. 운영 주의

- 이제 `--data-dir` 없이 native 실행 파일을 실행하면 실제 사용자 데이터(`~/Library/Application Support/net.gumyo.taide`)와 실제 Keychain(`net.gumyo.taide`)을 씁니다. 검사·개발·캡처 실행은 반드시 `--data-dir <절대 격리 경로>`를 첫 인자로 줍니다. 이 사실을 `docs/handoff/native-completion/02-stack-and-environment.md` 302행 아래에 한 줄로 덧붙였습니다(범위 밖 문서지만 그 행의 "`--data-dir` 없으면 오류" 설명이 더는 맞지 않아 실제 데이터를 여는 실수를 막으려고 고쳤습니다).
- Tauri 앱이 같은 경로를 연 채 native를 제품 경로로 실행하는 경우는 다음 묶음에서 막았습니다(결정 5, `2026-12-01-native-lane-shell-15-log-coexistence.md`).

## 8. 남은 범위

1. 파일 로그(결정 4): `src-tauri/src/lib.rs` 834의 `tauri_plugin_log` 설정과 registry `tauri-plugin-log-2.9.0` 소스의 대상·위치(`app_log_dir` = `~/Library/Logs/net.gumyo.taide`, `tauri-2.11.5/src/path/desktop.rs` 278-282)·파일명·회전·형식을 같게 구현. `--data-dir` 실행은 그 디렉터리 아래.
2. 동시 실행 방지(결정 5): registry `tauri-plugin-single-instance-2.4.3`의 macOS 소켓 경로·프로토콜 확인 뒤 연결·listen.
3. CLI가 native 번들을 찾는 경로(`/Applications/TAIDE.app/Contents/MacOS/TAIDE`)는 31-B6 패키징·32 cutover 범위입니다. 그 전 실기는 `TAIDE_APP_PATH`로 native 실행 파일을 가리킵니다.
4. 사용자 실기(아래).

갱신(2026-12-01, log-coexistence 묶음): 1·2번과 7절 "Tauri 앱과 동시 실행을 막지 않음"은 끝났습니다. rollback 절차와 사용자 실기 항목의 최신본은 `docs/quality-assurance/2026-12-01-native-lane-shell-15-log-coexistence.md` 7·10절입니다.

## 9. 사용자 실기 항목

1. 데이터 백업: Tauri 앱을 종료하고 `~/Library/Application Support/net.gumyo.taide`를 다른 위치로 복사합니다.
2. agent hooks 확인: 백업한 `settings.json`의 `agentHooksEnabled`가 true이면 native가 프로젝트를 열 때 홈 hook 파일과 각 프로젝트 `.claude/settings.local.json`을 native hook 서버 주소로 다시 씁니다. 원하지 않으면 먼저 Tauri에서 끄거나 해당 파일을 백업합니다. `ideIntegrationEnabled`가 true이면 IDE lockfile을 `~/.claude/ide`에 씁니다.
3. `--data-dir` 없이 native 실행: 프로젝트 목록·활성 프로젝트·탭·설정·hot-exit 초안·테마·언어팩·snippet·plugin·LSP 경로가 Tauri와 같은지 확인합니다.
4. Keychain 접근 허용 대화상자: AI·GitHub·원격 토큰 상태를 여는 순간 macOS가 다른 서명의 실행 파일에 기존 `net.gumyo.taide` 항목 접근을 허용할지 물을 수 있습니다. 허용 뒤 토큰이 재입력 없이 쓰이는지 확인합니다.
5. CLI: `TAIDE_APP_PATH=<native 실행 파일> taide <파일>`과 `taide --wait <파일>`(탭을 닫으면 CLI 반환), 실행 중 두 번째 실행의 중계를 확인합니다.
6. Tauri `v0.3.0` 왕복: native 종료 → 6절 절차로 Tauri 실행 → 같은 데이터 확인 → 다시 native 실행.
7. 결과를 이 문서 또는 실기 체크시트에 기록합니다.
