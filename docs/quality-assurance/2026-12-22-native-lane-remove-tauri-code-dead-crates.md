# remove-tauri-code 3/3 — 쓰는 곳이 없어진 crate 와 specta 제거 (dead-crates)

> 작성: 2026-12-22 · lane `lane/remove-tauri-code` · 기준 커밋 `4e1b6c59`(앞 묶음 shared-tests·pinned-originals 의 미커밋 변경 위에서 작업)
> 대상: rd-specta, rd-font, rd-remote, rd-reference-scan
> 근거: `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/acknowledge/2026-12-14-native-remote-removal.md`, `docs/handoff/native-completion/20-gates-31-33.md` 33-1·33-4·33-5, lane 지시의 메인 채택 결정 5~7번

## 1. 결과 요약

| 대상 | 결과 |
| --- | --- |
| rd-specta | `taide-model` 의 파생과 의존을 지웠습니다. `crates`·`native` 의 소스와 manifest 에 specta 가 없습니다. serde 파생과 속성은 그대로입니다 |
| rd-font | `crates/taide-font` 를 workspace 멤버에서 뺐습니다. 의존하던 crate 는 없었습니다 |
| rd-remote | `taide-remote`·`taide-remote-wire` 를 멤버와 의존에서 빼고, `taide-runtime` 의 원격 동작과 `taide-model::remote` 의 쓰이지 않는 타입을 지웠습니다. 설정 필드 3개와 Keychain 계정 `remote-access` 는 남겼습니다 |
| rd-reference-scan | A-1·A-3 과 33-2 의 경로 검색은 0건입니다. A-2 는 `experiments/` 의 lockfile 3개에 남아 있고, B-1 의 21건은 검사 데이터와 출처 설명입니다(5절) |

native 앱의 화면과 동작은 바뀌지 않습니다.

## 2. rd-specta

- 파생 목록에서 `Type` 을, 파일마다 `use specta::Type;` 을 지웠습니다(28개 파일). 지우기 전후의 `#[serde(…)]`·`#[derive(…)]` 줄을 `Type` 만 뺀 상태로 비교했고, 차이는 아래에 적은 타입 삭제와 문서 주석 한 줄뿐입니다.
- `LspInitializationOptionsValue` 는 `#[specta(type = …)]` 의 수출 대상으로만 있던 타입이라 함께 지웠습니다. 실제 필드 `LspServerDetection::initialization_options` 는 원래부터 `serde_json::Value` 입니다.
- specta 의 제약을 이유로 든 주석을 고쳤습니다: `taide-model` 의 `app.rs`·`settings.rs`·`terminal.rs`, `crates/taide-settings/src/service.rs` 3곳. `migrate_legacy_ai_provider_keys` 가 serde alias 를 쓰지 않는 이유는 지금도 유효한 것(두 이름이 함께 있으면 alias 는 중복 필드 오류가 됨)으로 바꿨습니다.
- 먼저 `taide_model_extraction.rs` 의 허용 의존 목록에서 `specta`·`taide-remote-wire` 를 빼 `모델_crate는_tauri_의존을_가지지_않는다` 가 실패하는 것을 확인했고, 제거한 뒤 통과했습니다. 이 검사가 두 의존이 다시 들어오는 것을 막습니다.

## 3. rd-font

- native 앱은 `settings-ports.rs` 의 `font_families` 가 시작 때 만든 시스템 글꼴 DB 를 읽습니다. `taide_model::font::FontFamily` 는 그 함수와 설정 화면이 쓰므로 남겼습니다.
- `taide_font::service::list_families` 를 가리키던 `font_families` 의 문서 주석을 규칙 자체를 설명하도록 고쳤습니다.
- crate 폴더는 그대로 두었습니다. 삭제는 메인이 합니다(8절).

## 4. rd-remote

### 4.1 지운 것과 남긴 것

| 위치 | 지운 것 | 남긴 것과 이유 |
| --- | --- | --- |
| `crates/taide-remote`, `crates/taide-remote-wire` | 멤버와 의존 | 없음 |
| `crates/taide-runtime` | `remote_actions`, `RemoteDispatchLimiter`, `AppServices` 의 `remote`·`remote_dispatch_limiter` 필드와 `new` 의 인자 | |
| `crates/taide-model/src/remote.rs` | `RemoteStatus`, `RemoteLinkInfo`, `RemoteRequest`, `REMOTE_OWNER_LABEL`, `REMOTE_PASSWORD_MIN_LEN` | `is_valid_allowed_host` 와 그 상수. `taide-settings` 가 `remoteAllowedHosts` 를 읽고 쓸 때 거릅니다 |
| `crates/taide-model/src/app_event.rs` | `AppEvent::RemoteStateChanged` | |
| `crates/taide-ide`, `ide_actions` | 원격 owner 판정(4.2절) | |
| `crates/taide-model/src/settings.rs`, `crates/taide-infra/src/secret.rs` | 없음 | `remoteAccessEnabled`·`remotePasswordOnlyLogin`·`remoteAllowedHosts`, `SecretAccount::RemoteAccess`(`remote-access`). v0.3.0 으로 되돌아갈 때 쓰는 값입니다 |
| `crates/taide-sync` | 없음(없어진 함수를 가리키는 주석만 고침) | 동기화에서 위 세 필드를 빼는 `strip_non_syncable` |

native 앱의 제품 코드에서 바뀐 것은 `bootstrap.rs` 의 `AppServices::new` 인자와 `REMOTE_CONCURRENT`, `editor-ide-selection.rs` 의 owner 전달 두 줄입니다.

### 4.2 owner 판정은 제품 동작이 아님

`IdeStore::is_desktop_owner` 는 선택 영역을 보낸 쪽이 `"remote"` 인지만 봤습니다. 다른 창이나 다른 문서를 구분하는 규칙이 아닙니다.

- native 에서 이 값을 만드는 곳은 `editor-ide-selection.rs` 한 곳이고 항상 창 라벨(`main`, `editor-<n>`)을 넣었습니다. `"remote"` 를 넣는 코드는 원격 서버와 함께 없어졌으므로 판정은 항상 참이었습니다.
- 창과 탭의 소유는 같은 파일의 `Published::source` 가 따로 확인합니다. 이 코드는 바꾸지 않았습니다.
- 그래서 판정과 `REMOTE_OWNER_LABEL`, 판정에만 쓰이던 `IdeSelectionInput::owner` 와 `ide_clear_selection` 의 `owner` 인자를 지웠습니다. `IdeSelectionInput` 은 저장되지 않는 타입입니다.
- AI 요청의 `owner` 는 창마다 요청을 구분하는 데 쓰이므로 남겼고, 원격을 언급한 주석만 고쳤습니다.

### 4.3 검사

| 검사 | 바꾼 것 |
| --- | --- |
| `ide_actions_runtime.rs::selection은_state를_갱신하고_notification을_발행하며_clear는_latest를_남긴다` | 이전 이름 `desktop_selection만_state를_갱신하고_notification을_발행하며_remote는_무시한다`. 원격 단언만 제거 |
| `crates/taide-ide/src/store.rs::is_desktop_owner는_원격_고정_라벨만_거부한다` | 삭제(대상이 없어짐) |
| `crates/taide-model/src/remote.rs::원격_비밀번호_최소_길이는_8자다` | 삭제(대상이 없어짐) |
| `app_services_runtime.rs::앱_서비스와_기존_상태_복제본은_같은_인스턴스를_공유한다` | 원격 store 단언만 제거 |
| 앱 `ide-tools-tests.rs` 의 선택 영역 단언 | 원격 owner 를 넣어 보던 부분을 지우고, `getCurrentSelection` 이 보낸 글을 돌려주는지 직접 단언 |
| 앱 `실제_설정_저장은_원격_필드와_keychain_원격_항목을_보존한다` | 이전 이름 끝의 `…보존하고_원격_서버를_켜지_않는다` 에서 서버 부분을 뺌. `RemoteStore` 가 없어 켤 서버가 없습니다. 필드와 Keychain 단언은 그대로 |
| 앱 `application-startup-tests.rs` | `services.remote.is_running()` 단언 2줄 제거. 원격 필드 보존 단언은 그대로 |

지워진 crate 안의 단위 검사는 86건입니다(`taide-font` 3, `taide-remote` 79, `taide-remote-wire` 4).

## 5. rd-reference-scan

20 문서 33-4 의 명령을 이 worktree 에서 다시 실행한 결과입니다.

| 명령 | 결과 | 남은 것과 이유 |
| --- | --- | --- |
| A-1 (`Cargo.toml` 의 tauri·specta) | 0건 | 루트 `Cargo.toml` 의 프로필 주석이 `tauri build` 를 언급해 고쳤습니다 |
| A-2 (`Cargo.lock` 의 tauri·specta 패키지) | `native`·루트 0건, `experiments` 6줄 | `lsp-coordinator-spike`·`terminal-core-spike`·`editor-core-spike` 의 lockfile. 끝난 실험의 기록이고 CI 와 게이트가 쓰지 않습니다. 세 파일 모두 `taide-remote-wire` 가 없어 이번 변경 전부터 `--locked` 로 빌드할 수 없던 상태라 건드리지 않았습니다 |
| A-3 (JS 빌드 파일과 `src-tauri`) | 네 경로 모두 없음 | |
| 33-2 1번 (상대 경로로 원본을 읽는 검사) | 0건 | |
| B-1 (`src-tauri`·`node_modules/`·`/e2e/` 문자열) | 21건 | 모두 파일을 읽지 않습니다. 아래 표 |
| B-2 (`.github/workflows` 의 bun·tauri) | 남아 있음 | remove-tauri-build lane 의 몫이라 고치지 않았습니다 |

B-1 의 21건:

| 종류 | 위치 | 건수 |
| --- | --- | --- |
| 무시 규칙·검색 범위·경로 가림의 검사 데이터 | `taide-search/src/service.rs` 1, `taide-infra` 의 `redact.rs` 1·`watcher.rs` 2, UI `search-panel-tests.rs` 6, 앱 `application-explorer-search-tests.rs` 1 | 11 |
| CLI 설치 위치와 agent 판별의 검사 데이터 | `taide-agent/src/service.rs` | 3 |
| `node_modules` 를 설명하는 주석 | `taide-model/src/search.rs` 2, `taide-search/src/service.rs` 1, `taide-lsp/src/service.rs` 1 | 4 |
| 데이터 경로·Keychain 서비스·로그 이름이 v0.3.0 과 같은 이유를 적은 주석 | 앱 `bootstrap.rs` 2, `file-log.rs` 1 | 3 |

C(이름과 고지)와 wry 는 메인 채택 결정 7번대로 남겼습니다.

### 5.1 이 제거로 후보가 된 것 (지우지 않음)

- `crates/taide-infra/src/range_file.rs`: 쓰던 곳이 Tauri 의 `asset://` 처리와 원격 `/__taide/file` 뿐이었습니다. 지금은 이 모듈의 검사만 씁니다. 메인 채택 결정 6번의 목록에 없어 남겼습니다.
- `flush_layouts_periodically`: 검사만 쓰지만 pinned-originals QA 3.2절의 문제를 고칠 때 필요하므로 남겼습니다.
- 문구 카탈로그: 코드에서 문자열로 찾을 수 없는 키 가운데 원격 것은 `remote.*` 37개와 `error.remote.*` 15개입니다. `remote.title`·`remote.description` 은 원격 절이 화면에 없음을 단언하는 검사가 씁니다. 실행 중에 이름을 조립하는 키(`keymap.*`, `themeEditor.*` 등)는 이 방법으로 판정할 수 없어 세지 않았습니다.
- 원격 세션을 일반적으로 언급하는 주석: `taide-runtime/src/state.rs` 94·156행, `taide-infra` 의 `trash.rs`·`root_guard.rs`·`range_file.rs`, `taide-project/src/service.rs` 176행, `taide-settings/src/service.rs` 449행. 없어진 이름을 직접 가리키는 주석만 고쳤습니다.
- `experiments/native-tooltip-reference`·`experiments/native-terminal-reference` 의 `tsconfig.json` 은 지워진 루트 `tsconfig.json` 과 `tools/m8-*.ts` 를 가리킵니다. 이전 측정의 기록이라 더 실행할 수 없습니다. 남길지는 메인이 정합니다.

## 6. lockfile

기준 커밋 `4e1b6c59` 와 비교했습니다. `--locked` 없는 실행은 lockfile 마다 한 번입니다.

| lockfile | 기준 패키지 수 | 지금 | 추가된 패키지 | 버전 변경 |
| --- | --- | --- | --- | --- |
| 루트 | 649 | 309 | 0 | 0 |
| 앱 | 823 | 818 | 0 | 0 |
| UI | 396 | 389 | 0 | 0 |
| editor | 48 | 41 | 0 | 0 |
| syntax | 54 | 47 | 0 | 0 |
| terminal | 265 | 259 | 0 | 0 |

- 루트는 앞 묶음에서 321개였고 이 묶음에서 12개가 더 빠졌습니다(`specta`, `specta-macros`, `Inflector`, `rustc_version`, `semver`, `fontdb`, `fontconfig-parser`, `roxmltree`, `slotmap`, 지운 crate 3개).
- 루트에서 새로 생긴 의존 연결 5개(`taide-agent → uuid`, `taide-runtime → futures-util·git2·zip`, `taide-search → serde_json`)는 1/3 묶음이 옮긴 검사의 dev-dependencies 입니다. 모두 기준 lockfile 에 있던 패키지와 버전입니다.
- `taide-native-retained` 의 lockfile 은 바뀌지 않았습니다.

## 7. 검증

cargo 는 모두 `--offline --target-dir /Users/woka/personal-repo/TAIDE-lanes/targets/remove-tauri-code` 로, lockfile 을 맞춘 뒤에는 `--locked` 로 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --all --manifest-path Cargo.toml -- --check` | 통과 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 통과 |
| `cargo test --workspace --no-fail-fast -- --skip …`(휴지통 이름 4개) | 2206 통과, 실패 0. 앞 묶음의 2294 에서 88 줄었고, 지운 crate 의 86건과 4.3절에서 지운 2건을 더한 수와 같습니다 |
| 앱·UI·editor·syntax·terminal·retained `cargo fmt -- --check` | 여섯 모두 통과 |
| 같은 여섯 crate `cargo check --all-targets`(UI 는 `--features native-host,inspection`, 앱은 기본과 `--features inspection`) | 일곱 번 모두 통과 |
| 앱(기본, `inspection`)·UI `cargo clippy --all-targets --no-deps -- -D warnings` | 세 번 모두 통과 |
| 앱 `cargo test --lib -- --test-threads=2 settings compat ide_tools startup` | 96 통과, 실패 0 |
| 앱 `cargo test --lib -- --test-threads=2 ide_selection file_loading projects:: bootstrap font_families` | 30 통과, 실패 0 |
| UI `cargo test --lib --features native-host,inspection -- theme_editor` | 10 통과, 실패 0 |

- 앱 lib 에는 이름에 `compat` 이 든 검사가 없습니다(`--list` 1509건 가운데 0건). v0.3.0 데이터 호환은 `taide-runtime` 의 `rust_native_phase0_persistence_fixture.rs` 와 `taide_model_settings.rs` 의 필드 fixture, 앱의 startup·settings 검사가 확인합니다. `font_families` 도 이름이 맞는 검사가 없어 0건이며, 그 함수는 설명 주석만 바뀌었습니다.
- 위 workspace 검사 뒤에는 `taide_model_extraction.rs` 의 실패 문구 한 줄과 루트 `Cargo.toml` 의 주석만 고쳤고, `taide-model`·`taide-runtime`·`taide-ide` 를 다시 실행해 695 통과, 실패 0 을 확인했습니다.
- 휴지통 이름은 지시대로 제외했습니다. 필터 없는 앱 전체 검사는 실행하지 않았습니다.

## 8. 남은 범위

- 삭제 요청(메인이 `git rm`):
    - 폴더 `crates/taide-font`, `crates/taide-remote`, `crates/taide-remote-wire`
    - 빈 파일 `crates/taide-runtime/src/remote_actions.rs`, `crates/taide-runtime/src/remote_dispatch_limiter.rs`
    - 앞 두 묶음의 삭제 요청은 각 QA 에 있습니다.
- `docs/architecture.md`·`docs/deployment.md`·`README.md` 의 specta·원격·`taide-font` 서술은 remove-tauri-build lane 의 몫입니다.
- 기능표는 고치지 않았습니다. 근거 칸이 가리키는 검사 파일의 경로가 바뀐 것이 없습니다.
