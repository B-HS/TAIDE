# rw-removal lane 2/3 (server): 앱 원격 서버·설정 원격 접속 항목·서버 의존·사용자 데이터 보존

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/rw-removal` (브랜치 `lane/rw-removal`), cargo target `TAIDE-lanes/targets/rw-removal`
- 대상 ID: `removal-server-modules`, `removal-settings-remote`, `removal-server-deps`, `removal-user-data`
- 근거: `docs/acknowledge/2026-12-14-native-remote-removal.md` 3절(지우는 것 2·3번, 지우지 않는 것의 사용자 데이터). 원격 접속 기능은 사용자 결정으로 "원본 재현" 기준의 예외입니다. 앞 묶음 QA `docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md`.

## 1. 시작 상태

- `git status`: 앞 묶음(client)의 미커밋 변경 10개 파일과 미추적 `docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md`, `native/taide-native-app/tests/fixtures/fonts/`. 모두 유지하고 이어서 작업했습니다.
- 검사 개수(시작): 앱 lib `cargo test --quiet … --lib … -- --list` 1429개, UI lib(`--features native-host,inspection --lib`) 504개(`: test$` 줄 수, `--quiet`라 요약 줄이 없어 줄 수로 셈).
- `native/taide-native-app/src/remote-*.rs`는 39개 파일 15,249줄입니다(`wc -l`의 마지막 줄이 합계라 결정 문서의 "40개"는 합계 줄을 포함한 수로 보입니다). 모두 2026-10-06 `40057316`(M8 체크포인트)에서 처음 생겼습니다.

## 2. 무엇이 데스크톱에도 쓰이는가 (지우기 전 분류)

`rg "remote_(agents|ai|…|ws)\b"`로 `remote-*.rs` 밖의 참조를 모두 찾아 분류했습니다. "데스크톱 사용"은 원격 서버를 끈 상태에서도 데스크톱 경로(main.rs → `NativeApplication`)가 부르는 것입니다.

| 원격 파일 | 데스크톱이 쓰는 항목 | 데스크톱 호출처 | 처리 |
| --- | --- | --- | --- |
| `remote-preferences.rs` | `Reconcile` 타입(설정 변경 뒤 IDE 연동·agent hook·원격 서버 토글을 맞추는 함수 타입) | `settings-integrations.rs`, `application-ports.rs`, `host.rs`, `domains/settings.rs` | 타입을 `settings_integrations::Reconcile`로 옮김. 원격 명령 dispatch(`COMMANDS`·`extend_backend`·`dispatch`)는 지움 |
| `remote-agents.rs` | `Ports`의 `cli_status`·`resolve_home`·`project_emitter`·`cli_target` | `settings-ports.rs` `Ports::agents` → `domains/settings.rs`(CLI 상태, agent hook 설치·해제) | 네 필드만 `settings_ports::AgentPorts`로 옮김. `foreground_pids`·`probe`(원격 `agent_list`만 씀)와 dispatch는 지움 |
| `remote-utilities.rs` | `UsageLabels`·`LabelProvider`·`UsageProvider`(+`SystemUsageStore` 구현)·`Ports`·`domain_label_providers`·`collect_usage`·`collect_breakdown` | `system-usage.rs` `Sampler`(상태바 시스템 사용량), `application.rs`, `lsp.rs` `usage_labels` | `system-usage.rs`로 옮김(본문 그대로). `Ports::fonts`(원격 `font_list`만 씀)와 dispatch는 지움 |
| `remote-lsp.rs` | `Ports::new().create_process` = `crate::lsp_process::create_process` | 검사 `lsp-process-tests.rs`만(데스크톱 LSP는 `lsp.rs`가 씀) | 검사가 `crate::lsp_process::create_process`를 직접 부르게 고침 |
| `remote-git.rs` | `Ports::new(git_events).install_status_invalidation`(= `GitEvents::activate`) | 검사 `event-relay-tests.rs`만(데스크톱은 `bootstrap::connect_shell`이 `activate`를 직접 부름) | 검사가 `assembly.git_events.activate()`를 직접 부르게 고침 |
| `remote-terminal.rs` | `Ports::terminals`(터미널 Hub) | `application-ports.rs`가 `ide_tools::LayoutActions::new(terminal.terminals)`에 넘김 | `application_ports::Ports::new`가 Hub를 직접 받게 함. `Effects`·`History`·dispatch와 `terminal_surface::Views::remote_effects`는 지움 |
| `remote-http.rs` | 없음(`stop`은 종료·설정 토글에서 원격 서버를 멈추는 데만 씀) | `application-ports.rs` `stop_services`, `settings-integrations.rs` | 지움. 서버를 시작하는 경로가 없어지므로 멈출 것도 없음 |
| `remote-assets.rs`, `remote-serving.rs` | 없음(원격 브라우저 자산 Catalog·응답) | `application.rs`(`Catalog::packaged`), `application-ports.rs` | 지움 |
| `remote-ws.rs`, `remote-dispatch.rs`, `remote-gateway.rs` | 없음(WebSocket·명령 라우팅·권한 정책) | `application-ports.rs`(`dispatch` 필드) | 지움 |
| `remote-ai.rs`, `remote-files.rs`, `remote-ide.rs`, `remote-layout.rs`, `remote-plugins.rs`, `remote-projects.rs`, `remote-search.rs`, `remote-sync.rs` | 없음(원격 명령 영역별 dispatch) | `remote-dispatch.rs`만 | 지움 |
| `remote-content-tests.rs`와 모든 `remote-*-tests.rs` | 없음(원격 dispatch 검사) | - | 지움 |
| `event-relay.rs` `Relay`의 원격 WebSocket 방송(`frame`) | `GitEvents`(git 상태 무효화를 forward 전에 기록)는 데스크톱 | `bootstrap::assemble` | `Relay`에서 `RemoteStore`·`frame`만 지우고 `GitEvents` 기록과 forward는 그대로 둠 |

## 3. 구현

### 3.1 removal-server-modules

| 파일 | 바꾼 것 |
| --- | --- |
| `src/lib.rs` | `remote_*` 모듈 선언 21개(`remote_content_tests` 포함)와 `#[path]` 삭제 |
| `src/application-ports.rs` | `Ports`에서 `remote`·`dispatch` 필드와 `with_loading_assets`·`build`·`Arc::new_cyclic` 삭제. `Ports::new(terminals: Arc<terminal_host::Hub>, version: String)`이 view state·IDE 포트·`Integrations::new(ide).reconcile()`·wait marker만 만듭니다. `start`의 `remote_access_enabled = false` 비교와 `stop_services`의 `remote_http::stop` 삭제 |
| `src/application.rs` | `remote_terminal::Ports`·`remote_assets::Catalog::packaged`·`AppInfo` 대신 `Ports::new(terminals.hub().clone(), CARGO_PKG_VERSION)`. 시스템 사용량은 `system_usage::{domain_label_providers, Ports}` |
| `src/settings-integrations.rs` | `Reconcile` 타입을 여기로 옮김. `Integrations`에서 `remote` 토글·`with_assets` 삭제, `new(ide)`가 IDE·hook 두 토글만 맞춤 |
| `src/settings-ports.rs` | `AgentPorts`(네 필드, `new`·`Default`) 추가. `Ports::agents: Arc<AgentPorts>` |
| `src/system-usage.rs` | `remote-utilities.rs`의 데스크톱 부분(사용량 provider·포트·라벨·수집 두 함수, 상수 2개)을 옮기고 `fonts` 필드만 뺌 |
| `src/lsp.rs` | `usage_labels`의 반환 타입 경로를 `system_usage`로 |
| `src/host.rs`, `src/domains/settings.rs` | `Reconcile` 경로를 `settings_integrations`로. `host.rs` `HostIntegrations::projects`의 doc comment에서 원격 `project_close` 언급 삭제 |
| `src/event-relay.rs`, `src/bootstrap.rs` | `Relay::new(forward, git)`. `RemoteStore` 필드, 원격 방송, `frame` 함수(이벤트 28종 wire 이름) 삭제 |
| `src/terminal_surface.rs` | `Views::remote_effects`와 거기서만 쓰던 `ObservePorts` import 삭제 |
| `src/application-git-fixture.rs` | doc comment에서 지울 파일 `remote-git-tests.rs` 언급 삭제 |

실제 앱 경로: `main.rs` → `NativeApplication::new_with_overrides` → `application_ports::Ports::new` → `HostBridge::connect_with_application_ports`(reconcile·view state)와 `Ports::start`(IDE·hook reconcile만) → 종료 때 `Ports::stop_services`(hook·IDE). 원격 서버를 시작·중계하는 경로가 없습니다(`rg "remote_http|remote_ws|remote_dispatch" native/taide-native-app/src` 0건, 지울 파일 제외).

### 3.2 removal-settings-remote

원본 근거: `src/widgets/settings-view/settings-view.tsx` 78~92행 `SETTINGS_TOC_ITEMS`의 13번째 항목 `{ id: SETTINGS_SECTION_ID.REMOTE, labelKey: 'remote.title' }`(Sync 다음, Performance 앞), 252~261행 `<SettingsRemoteSection>`(`src/widgets/settings-view/settings-remote-section.tsx`가 `remote.title`·`remote.description`과 `src/features/settings/remote-section.tsx`·`remote-password-row.tsx`·`remote-allowed-hosts-row.tsx`를 그림). 기능표 settings-49~53이 이 section의 다섯 행입니다.

| 파일 | 바꾼 것 |
| --- | --- |
| UI `settings-controls.rs` | `Section::Remote`(제목·설명 키), `HOSTED` 5 → 4(`Lsp, Ai, Plugins, Sync`), `HostedChange::{RemoteAccess, RemotePasswordOnly, RemoteAllowedHosts}`와 patch 삭제 |
| UI `settings-sections-data.rs` | `Query::RemoteStatus`, `Busy::{RemoteIssueLink, RemoteRevoke, RemotePassword}`, `OwnerEvent::RemoteLinkIssued`, `Action::{RemoteIssueLink, RemoteRevoke, RemoteSetPassword, RemoteClearPassword}`, `Reply` 원격 6종, `Data`의 `remote`·`remote_access` 슬롯, `remote_status`·`remote_refetch_in`·`record_remote_status`, 5초 재조회 상수, 원격 전용 `Slot::refetch_due`, checkpoint·restore·slots의 원격 항목, `observe_settings`의 원격 토글 무효화 삭제 |
| UI `settings-sections-view.rs` | `remote`·`remote_password`·`remote_hosts` 그리기 함수, `OwnerState`의 비밀번호·호스트 입력과 IME 조합 상태, 컨테이너의 발급 URL, 원격 전용 상수 7개와 `taide_model::remote` import 삭제 |
| UI `settings-view.rs` | `Section::Remote` 분기만 삭제(이 파일의 다른 그리기는 fix-desktop-3 lane 영역이라 건드리지 않음) |
| 앱 `domains/settings.rs` | `RemoteStatus` 조회, 링크 발급·클립보드 복사, 세션 폐기, 비밀번호 설정·해제 요청 처리와 `RemoteStateChanged` 기록·반영 삭제. `remote_actions` import 삭제 |

목차와 순서: 호스트 목차는 원본 13항목에서 Remote만 뺀 12항목 + Performance(게이트가 켜질 때)입니다. 나머지 순서·모양 검사(UI 목차 검사, 앱 목차 검사, Performance 위치 검사)는 그대로 통과합니다.

상태바·팔레트·메뉴·단축키·시작 인자: native에 원격 접속 항목이 없습니다. `rg -i remote`로 UI `commands.rs`·`command-registry.rs`·`keybinding-*`, 앱 `app-menu.rs`·`main.rs`·`status-*.rs`·`command-*.rs`를 확인했고, 남은 "remote"는 Git 원격(`NotifyGitRemote`, 브랜치 원격)과 Sync(`syncConflictPullRemote`, `remote_newer`)뿐입니다.

### 3.3 removal-server-deps

앱 `Cargo.toml`:

| 의존 | 처리 | 근거 |
| --- | --- | --- |
| `taide-remote` | 삭제 | 지운 파일과 `event-relay.rs` `RemoteStore`만 썼음(삭제 뒤 `rg taide_remote native/taide-native-app` 0건) |
| `axum` | `[dependencies]` → `[dev-dependencies]`, feature에서 `ws` 삭제(`http1`·`tokio` 유지, 버전 그대로) | 제품 코드는 원격 서버만 썼고, 남은 사용은 검사 `application-settings-sections-tests.rs`의 가짜 HTTP 서버(Router·`serve`)뿐 |
| `taide-settings` | `[dependencies]` → `[dev-dependencies]`(버전·경로 그대로) | 제품 코드는 `remote-gateway.rs`만 썼고, 남은 사용은 검사 2곳 |
| `tokio-tungstenite`, `hyper`, `hyper-util`, `http`, `http-body-util`, `bytes`, `base64`, `futures-util` | 유지 | `ide-server.rs`(WebSocket), `preview_web_http.rs`(HTTP), 문서 이미지·HWP 등 데스크톱이 씀 |

`Cargo.lock`(lane 예외 2번 `cargo check --quiet --offline`로 다시 씀) 변화: 삭제 3개 `[[package]]`(`sha1 0.10.7`, `tokio-tungstenite 0.29.0`, `tungstenite 0.29.0`, axum `ws`가 끌어오던 것), `axum` 의존에서 `base64 0.22.1`·`sha1 0.10.7`·`tokio-tungstenite 0.29.0` 삭제, 앱 의존 목록에서 `taide-remote` 삭제, 한 버전만 남은 패키지의 참조가 `"tokio-tungstenite 0.30.0"` → `"tokio-tungstenite"`처럼 버전 접미사를 잃음. 새로 추가된 `[[package]]`와 버전 변경은 없습니다(`git diff -- native/taide-native-app/Cargo.lock`: 3줄 추가는 모두 접미사 제거, 46줄 삭제). UI·editor 등 다른 crate의 `Cargo.toml`은 이 묶음에서 바꾸지 않았습니다.

### 3.4 removal-user-data

- 저장 형식: 원격 필드는 공용 `taide_model::settings::Settings`(`remote_access_enabled`·`remote_password_only_login`·`remote_allowed_hosts`)에 있고 native는 공용 `settings_actions::settings_update`·`app_file_write`로 전체 `Settings`를 다시 씁니다. 이 타입과 공용 crate는 바꾸지 않았습니다. 그래서 native가 필드를 읽고 그대로 다시 저장하는 구조입니다(보존되지 않는 구조가 아니어서 고칠 코드 없음).
- Keychain: native에서 `remote_actions::remote_clear_password`·`remote_set_password`를 부르는 곳을 지웠고, 원격 비밀번호 항목(`SecretAccount::RemoteAccess`)을 지우는 코드는 없습니다.
- 서버를 켜지 않음: `Integrations::reconcile`이 `remote_access_enabled`를 보지 않으므로 `remoteAccessEnabled: true`인 설정으로 시작·저장해도 `services.remote.is_running()`이 false입니다.
- 보존 단언 검사(이전에는 없었음):
  - 더함: `application::domains::settings::settings_sync_remote_tests::실제_설정_저장은_원격_필드와_keychain_원격_항목을_보존하고_원격_서버를_켜지_않는다` — 원격 세 필드가 든 settings.json과 가짜 Keychain의 원격 항목으로 실제 App을 띄우고, 설정 화면이 보내는 host 명령(`Command::UpdateSettings(Change::Numeric(TerminalFontSize, 17))`)으로 저장한 뒤 파일의 `terminalFontSize`=17과 원격 세 필드 값, Keychain 원격 항목, 원격 서버 꺼짐을 단언합니다.
  - 고침: `application::startup_tests::actual_app_constructor는_startup_settings_file_save와_정상_exit_owner를_연결하고_원격_설정은_켜지_않고_보존한다`(이전 이름 `…bundle_startup…`) — settings.json 탭 저장 경로에서 원격 세 필드 보존과 서버 꺼짐을 단언합니다(4절).

## 4. 검사 변경

### 4.1 지운 검사

앱 lib(83개):

| 묶음 | 개수 | 이유 |
| --- | --- | --- |
| `remote_*` 모듈 21개(`remote_agents` 5, `remote_ai` 5, `remote_assets` 4, `remote_content_tests` 4, `remote_dispatch` 3, `remote_files` 5, `remote_gateway` 2, `remote_git` 4, `remote_http` 4, `remote_ide` 3, `remote_layout` 5, `remote_lsp` 4, `remote_preferences` 4, `remote_projects` 5, `remote_sync` 6, `remote_terminal` 6, `remote_utilities` 4, `remote_ws` 5) | 78 | 원격 서버 자체의 검사. 파일과 함께 없어짐(시작 목록에서 `rg -c "^remote_"` 78) |
| `settings_integrations::tests::production_remote_dispatch_reconcile_역참조는_cycle없이_drop되고_소유자_종료후_bind하지_않는다` | 1 | 원격 dispatch·HTTP 포트의 순환 참조 검사 |
| `application::domains::settings::settings_sync_remote_tests::실제_remote_상태_링크_복사_폐기와_토글은_loopback_서버와_가짜_클립보드와_토글로_원본대로_동작한다`, `…실제_remote_비밀번호와_password_only와_허용_호스트는_가짜_keychain과_settings_json에_반영된다` | 2 | 지운 설정 Remote section(settings-50~53) |
| `application::view_state_tests::실제_remote_탭_명령과_프로젝트_종료는_최신_본문_위치를_보존한다`, `application::view_state_tests::실제_프로젝트_닫힘은_위치_디스크_저장_오류에서_본문을_보존하고_재시도한다` | 2 | 원격 `layout_open_tab`·`layout_close_tab`·`project_close` 명령만으로 동작을 일으키던 검사(7절 테스트 부채) |

UI lib(4개): `settings_sections_data::tests::원격_상태는_관찰_중_5초마다_다시_조회하고_비밀번호와_토글이_무효화한다`, `settings_view::sections_view::tests::remote_토글_상태줄_경고_발급_url_폐기는_실행상태와_원본_순서를_따른다`, `…remote_비밀번호_행은_길이_경계_비활성과_해제와_password_only_노출을_원본대로_따른다`, `…remote_허용_호스트는_검증_중복_enter_조합중_enter_삭제와_저장중_비활성을_원본대로_따른다`.

### 4.2 기대값을 "원격 없음"에 맞게 고친 검사

| 검사(이후 이름) | 이전 이름(바뀐 경우) | 바꾼 값 |
| --- | --- | --- |
| 앱 `settings_integrations::tests::실제_persist_live뒤_ide_hooks가_순서대로_끝나야_settings_changed를_보낸다` | `…ide_hooks_remote가…` | 순서 `["ide","hooks","remote","event"]` → `["ide","hooks","event"]`, patch와 관찰자에서 `remote_access_enabled` 삭제 |
| 앱 `application_ports::tests::production_graph는_실제_host_persist_event와_ports_소유권을_연결한다` | `production_graph는_실제_dispatch_persist_event와_lazy_ports_소유권을_연결한다` | 원격 dispatch(`app_get_info`·`settings_update`·`app_exit`)·원격 event frame·자산 조회 단언 삭제. host `SetTerminalFontSize` 뒤 settings.json 일치와 `SettingsChanged` 1개를 단언. 소유권: 이전 "ports를 놓아도 dispatch가 IDE 포트를 잡음 → dispatch를 놓으면 해제"가 "ports를 놓으면 IDE 포트 해제"로 |
| 앱 `application_ports::tests::agent_poll은_…` | - | `Ports::new(hub, version)` 생성만 바뀜 |
| 앱 `event_relay::tests::실제_bootstrap_relay는_git_before_forward와_소유권을_보존한다` | `…원본28_wire_제외2와_git_before_forward_소유권을_보존한다` | wire 이름·payload 키 표(28종)와 원격 수신기 단언 삭제. 이벤트 29개(원격 상태 이벤트를 뺀 27개 + 이전 wire 제외 2개)가 순서대로 한 번씩 forward되고 git 관련 3종만 forward 전에 무효화되는지 단언 |
| 앱 `application::view_state_tests::실제_host_프로젝트_열기는_최신_위치를_저장한다` | `실제_remote_슬롯_전환_닫힘과_host_프로젝트_열기는_최신_위치를_저장한다` | 원격 명령 3종(`session_focus_shell_slot`·`shell_slot_close`·`project_activate`) 반복 삭제. host `OpenProject` 부분은 그대로 |
| 앱 `application::startup_tests::actual_app_constructor는_startup_settings_file_save와_정상_exit_owner를_연결하고_원격_설정은_켜지_않고_보존한다` | `…bundle_startup_settings_file_save와_정상_exit_owner를_연결한다` | `bin/remote-public` 자산·manifest 삭제, "자산 준비 뒤 원격 서버 실행" → "원격 설정이 켜져 있어도 서버 꺼짐", 저장 뒤 원격 세 필드 보존 단언 추가 |
| 앱 `application::domains::settings::settings_consumers_tests::실제_목차는_원본에서_원격을_뺀_13항목_순서이고_클릭한_카드를_목차_첫_항목과_같은_높이로_옮긴다` | `실제_목차는_원본_14항목_…` | `ORIGINAL_TOC` 14 → 13(Remote 삭제), `remote.title`이 그려지지 않음 단언 추가 |
| 앱 `application::domains::settings::settings_interface_tests::실제_performance는_…`(이름 그대로) | - | Performance 바로 앞 section 기준을 `remote.title` → `settings.syncSectionTitle` |
| 앱 `application::exit_tests::실제_app_exit는_서버_세션_pending_lockfile과_감독_소유권을_종료한다`(이름 그대로) | - | 원격 서버 시작·세션 발급과 그 종료 단언, 포트 목록의 원격 포트 삭제(IDE·hook 서버는 그대로) |
| 앱 `application::terminal_agent_tests::실제_app_ide_close_tab은_…`(이름 그대로) | - | 원격 event frame으로 `ide:close-tab-requested`를 세던 단언 4곳 삭제(탭 닫힘·세션 회수·diff 응답 단언은 그대로) |
| 앱 `bootstrap::shell_tests::실제_app_shell과_services_두_발행자는_relay_paint_snapshot을_한번씩_거친다`(이름 그대로) | - | 원격 수신기 frame 단언 삭제(paint 한 번씩 단언은 그대로) |
| 앱 `application::file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`(이름 그대로) | - | 프로젝트 닫기 방아쇠를 원격 `project_close` → 데스크톱 `HostCommand::Shell(Command::CloseProject)`로. 기대값(거절 캐시 비움, 파일 보존)은 그대로 |
| 앱 `lsp_process::tests::production_port는_…`(이름 그대로) | - | `remote_lsp::Ports::new().create_process` → 같은 함수 `crate::lsp_process::create_process` |
| 앱 `system_usage::tests::` 2개, `application::domains::settings::settings_panel_tests::실제_시스템_사용량_스위치는_…` | - | `Ports`의 `fonts` 필드 삭제와 타입 경로 `system_usage`로 |
| 앱 `settings_sections_tests`·`settings_interface_tests`의 `AgentPorts` 사용 3곳 | - | 타입 경로만 |
| 앱 startup 검사 3개·json 검사 1개 | - | `settings.remote_access_enabled = false` 준비 줄과 `bin/remote-public` 자산 준비 삭제(`bin` 디렉터리는 그대로 만듦), `wait_for` 실패 메시지의 원격 상태 삭제 |
| UI `settings_sections_data::tests::소유자_사건_한도와_설정저장과_제출_실패는_원본_알림과_진행상태를_따른다` | `원격_링크와_세션폐기와_설정저장은_원본_알림과_진행상태를_따른다` | 원격 링크·폐기 단언 삭제. 소유자 사건 한도(16)는 `SyncDownloaded` 충돌 사건으로, 설정 저장 진행·실패 알림은 `HostedChange::AgentHooks(true)`로, 제출 실패 응답 대응은 SyncDownload·UpdateSettings·SyncStatus만 |
| UI `settings_sections_data::tests::ai_토큰_…`, `omlx_base_url_…` | - | `unreachable!` 분기의 `Query::RemoteStatus` 삭제 |
| UI `settings_view::sections_view::tests::미러는_기본_8개_section만_그리고_호스트는_lsp_ai_plugins를_목차와_카드_끝에_붙인다` | - | Remote 위치 단언 삭제, 호스트 그리기에 `remote.title`·`remote.description` 없음 단언, 조회 목록 6 → 5(`RemoteStatus` 삭제) |
| UI `settings_view::sections_view::tests::performance는_…` | - | Performance 앞 section 기준을 Remote → Sync(목차 trace와 카드 제목) |
| UI `settings_view::sections_view::tests::목차는_호스트에서_원본에서_원격을_뺀_13항목_순서이고_미러는_8항목이며_클릭한_카드를_viewport_위_32px로_옮긴다` | `목차는_호스트에서_원본_14항목_순서이고_…` | `ORIGINAL_TOC` 14 → 13, `remote.title` trace 없음 단언 추가 |
| UI sync 검사 3개와 `설정_대화상자_5종은_…` | - | 헬퍼 `Scene::statuses(sync, remote)` → `statuses(sync)`(호출 4곳, 모두 원격 인자가 `None`이었음) |

### 4.3 더한 검사

앱 lib 1개: 3.4절 `실제_설정_저장은_원격_필드와_keychain_원격_항목을_보존하고_원격_서버를_켜지_않는다`.

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …` | exit 0, 앱 경고 0(출력 경고는 모두 `native/vendor`) |
| `cargo check --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --locked --offline …` | exit 0, vendor 경고 1건만 |
| `cargo check --quiet --offline --manifest-path …/taide-native-app/Cargo.toml --target-dir …`(lane 예외 2, lock 재작성) | exit 0 |
| `cargo clippy --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline … -- -D warnings` | exit 0(새 검사를 더한 뒤 다시 실행) |
| `cargo clippy --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --no-deps --locked --offline … -- -D warnings` | exit 0 |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check`, UI 같은 명령 | 둘 다 exit 0 |
| 앱 lib 전체(lane 예외 1): `cargo test --quiet … --lib --locked --offline … --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>` | exit 0, `1347 passed; 0 failed; 0 filtered out; finished in 98.33s`. `string_audit` 포함. 흔들림 일곱 검사 실패 없음(단독 재실행 불필요). 휴지통 `--skip` 셋 가운데 lib에 있던 `remote_files::tests::…`는 지워져 거를 것이 없음 |
| UI 전체: `cargo test --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline … --no-fail-fast -- --skip snippet_` | lib `497 passed; 3 filtered out`, 통합 검사 target 모두 ok. 실패 1개 `tests/snippet-parser.rs` `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`(이름이 `snippet_`로 시작하지 않아 걸러지지 않음): worktree에 node_modules가 없어 bun oracle이 `monaco-editor/esm/.../snippetParser.js`를 찾지 못함. 이 lane 변경과 무관, 메인이 병합 게이트에서 실행 |
| 앱 통합 검사: `cargo test --quiet …/taide-native-app/Cargo.toml --locked --offline … --no-fail-fast --test host --test persistence --test projects --test settings-controls --test app-file --test tabs --test save --test untitled --test terminal-host --test terminal-dispatch --test lsp --test missing_draft --test disk --test preview-web-host -- --test-threads=2` | exit 0, 14개 target 모두 ok(103 passed). 범위: 원격을 참조하던 통합 검사는 없었고(`rg -i remote tests/`는 SVG entity·URI 문자열뿐), 바뀐 공개 API(`bootstrap::services`·`assemble`의 `Relay`, `HostBridge`, settings)를 쓰는 target을 골랐습니다. explorer-delete·explorer-system·explorer-clipboard·lsp-workspace-worker(휴지통·OS 경계)와 나머지 미리보기 target은 실행하지 않았습니다(메인 병합 게이트) |
| `bun …/docs/utils/2026-11-30-native-matrix-count.ts --remote` | exit 0, 데스크톱 표 `not-applicable` 25(settings-49~53 포함), rows 613 |
| `rg`(지울 경로를 가리키는 살아 있는 참조): `native/`·`scripts/`·`tools/`·`.github/`·`package.json`에서 `remote_(agents|…|ws)\b|remote-(…)(-tests|-prepare-tests)?\.rs|remote-public` | 지울 파일 자신과 `native/taide-remote-web`·`scripts/build-remote-web.ts`(앞 묶음에서 지울 파일로 올림)만 남음 |

실행하지 않은 것: remote-web wasm check(이 lane에서 적용하지 않는 규칙이고, 그 crate의 `remote-domains/settings.rs`가 지운 `Query::RemoteStatus` 등을 써서 컴파일되지 않습니다. crate는 메인이 지웁니다), GUI 실행, 실제 Keychain·서버.

## 6. 개수 대조

| crate | 시작 | 지운 검사 | 더한 검사 | 기대 | 끝(`--list`) | 일치 |
| --- | --- | --- | --- | --- | --- | --- |
| 앱 lib | 1429 | 83(4.1절) | 1(4.3절) | 1347 | 1347 | 예 |
| UI lib(`--features native-host,inspection`) | 504 | 4(4.1절) | 0 | 500 | 500 | 예 |

이름이 바뀐 검사(4.2절 표의 "이전 이름"이 있는 8개: 앱 6, UI 2)는 개수에 영향이 없습니다.

## 7. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 데스크톱 `CloseProject`의 위치 디스크 저장 실패 보존·재시도 | 레이아웃 파일 자리에 디렉터리를 둔 채 `HostCommand::Shell(Command::CloseProject)` → 실패, 디렉터리 제거 뒤 재시도 | 같은 동작을 원격 `project_close`로만 단언하던 검사를 지움. 데스크톱 경로는 실패를 `HostReply::Failed` toast로 보내 대기 조건을 새로 설계해야 해서 이 묶음(삭제) 범위를 넘음 | 데스크톱 닫기가 `flush_view_states` → `flush_layouts` → `project_close` 순서를 잃으면 잡지 못함(같은 순서를 쓰는 `shell.rs` 280~299행) | 프로젝트 닫기 흐름을 고칠 때 |
| 시스템 사용량 상세(`collect_breakdown`)의 pid 실패·취소된 대기 뒤 worker 회수 | 원격 `system_usage_breakdown`으로 단언하던 `remote_utilities::tests` 3개 | 원격 wire 검사라 모듈과 함께 지움. 데스크톱 `Sampler` 검사 2개가 요약·상세 주기·숨김·종료 수명은 단언함 | 상세 수집의 오류 전파·worker 회수 회귀를 잡지 못함 | 시스템 사용량 상세를 고칠 때 |

## 8. 기능표·영역 문서

- 기능표 `2026-10-09-native-function-matrix.md`: settings-49, settings-50, settings-51, settings-52, settings-53을 `not-applicable`로 바꾸고 범위 열에 "2026-12-14 사용자 결정으로 삭제(docs/acknowledge/2026-12-14-native-remote-removal.md)"와 이 QA를 적었습니다. 상단 합계 표와 원격 30행은 건드리지 않았습니다.
- `03-architecture.md`: 1.1절 끝(앱 원격 서버 삭제와 옮긴 타입, 의존 변경)과 7절 inbox 표 뒤(`RemoteStateChanged`를 버림, `Relay` 방송 삭제)에 "갱신(2026-12-14, rw-removal server)" 한 줄씩.
- `20-gates-31-33.md`: 31-B7 끝에 원격 설정 필드·Keychain 보존과 단언 검사 한 줄.

## 9. 메인이 지울 파일

저장소 상대 경로입니다. 이 파일들을 지워도 3절의 변경으로 빌드·검사가 쓰지 않습니다(`lib.rs`에 선언 없음, `#[path]`·`include_*!`·script·yml·toml 참조 없음).

- `native/taide-native-app/src/remote-agents-tests.rs`
- `native/taide-native-app/src/remote-agents.rs`
- `native/taide-native-app/src/remote-ai-tests.rs`
- `native/taide-native-app/src/remote-ai.rs`
- `native/taide-native-app/src/remote-assets-prepare-tests.rs`
- `native/taide-native-app/src/remote-assets-tests.rs`
- `native/taide-native-app/src/remote-assets.rs`
- `native/taide-native-app/src/remote-content-tests.rs`
- `native/taide-native-app/src/remote-dispatch-tests.rs`
- `native/taide-native-app/src/remote-dispatch.rs`
- `native/taide-native-app/src/remote-files-tests.rs`
- `native/taide-native-app/src/remote-files.rs`
- `native/taide-native-app/src/remote-gateway-tests.rs`
- `native/taide-native-app/src/remote-gateway.rs`
- `native/taide-native-app/src/remote-git-tests.rs`
- `native/taide-native-app/src/remote-git.rs`
- `native/taide-native-app/src/remote-http-tests.rs`
- `native/taide-native-app/src/remote-http.rs`
- `native/taide-native-app/src/remote-ide-tests.rs`
- `native/taide-native-app/src/remote-ide.rs`
- `native/taide-native-app/src/remote-layout-tests.rs`
- `native/taide-native-app/src/remote-layout.rs`
- `native/taide-native-app/src/remote-lsp-tests.rs`
- `native/taide-native-app/src/remote-lsp.rs`
- `native/taide-native-app/src/remote-plugins.rs`
- `native/taide-native-app/src/remote-preferences-tests.rs`
- `native/taide-native-app/src/remote-preferences.rs`
- `native/taide-native-app/src/remote-projects-tests.rs`
- `native/taide-native-app/src/remote-projects.rs`
- `native/taide-native-app/src/remote-search.rs`
- `native/taide-native-app/src/remote-serving.rs`
- `native/taide-native-app/src/remote-sync-tests.rs`
- `native/taide-native-app/src/remote-sync.rs`
- `native/taide-native-app/src/remote-terminal-tests.rs`
- `native/taide-native-app/src/remote-terminal.rs`
- `native/taide-native-app/src/remote-utilities-tests.rs`
- `native/taide-native-app/src/remote-utilities.rs`
- `native/taide-native-app/src/remote-ws-tests.rs`
- `native/taide-native-app/src/remote-ws.rs`

앞 묶음이 올린 지울 파일(`native/taide-remote-web` 등)은 그 QA 6절에 있습니다.

## 10. 남긴 것

| 대상 | 이유 |
| --- | --- |
| 앱 `terminal_host::Hub::spawn_observed_with_initial_sink`, `terminal_dispatch::{ObservePorts, SessionPorts::Renderer, Dispatcher::consume_observed}` | 제품 호출처는 지운 `remote-terminal.rs`뿐이지만 M8 체크포인트(`40057316`)부터 있던 터미널 core API이고, 통합 검사 `tests/terminal-dispatch.rs`가 `ObservePorts`·`consume_observed`를 단언합니다. 원격 lane 커밋이 더했다는 근거가 없어 남김(lane 지시 공용 코드 조건) |
| 앱 `terminal_host::Session::write_raw`(작업 이름 `native-terminal-remote-write`) | 데스크톱 `domains/editor.rs` 터미널 실행이 씀. 작업 이름 문자열은 동작과 무관해 바꾸지 않음 |
| 앱 `bootstrap.rs` `REMOTE_CONCURRENT`·`RemoteDispatchLimiter`, 검사 fixture의 같은 상수 | 공용 `taide_runtime::AppServices::new`가 인자로 요구함(공용 crate는 바꾸지 않음) |
| 공용 `AppServices::remote`(`RemoteStore`), `AppEvent::RemoteStateChanged`, `taide_model::remote`, `SecretAccount::RemoteAccess`, `taide-locale`의 `remote.*` 키 | 공용 crate·카탈로그는 지우지 않음. 검사의 가짜 Keychain `account_key`는 공용 enum을 모두 다뤄야 해 `RemoteAccess` 분기가 남음 |
| `application-settings-sync-remote-tests.rs`(모듈 `settings_sync_remote_tests`) 파일 이름 | 남은 검사는 Sync 3개와 이번에 더한 원격 필드 보존 1개. 이름 변경은 요청 밖 리네임 |
| 검사 이름 `실제_app_exit는_서버_세션_pending_lockfile과_감독_소유권을_종료한다` | IDE·hook 서버와 pending 수명을 계속 단언하므로 이름을 그대로 둠 |
| UI `keybinding-editor.rs` 543행 doc comment(원격 클라이언트 언급), `snippet-catalog.rs` 198행 원격 연결 오류 문자열, `presentation-tests.rs` `REMOTE_REQUIRED_SHELL_TOKENS`, `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_…`, `settings-view.rs`·`font-preview.rs`의 `cfg(target_arch = "wasm32")` | UI crate의 원격 클라이언트 전용 코드는 lane 지시 '지우는 것' 6번으로 다음 묶음(3/3) 대상 |
| 앱 `file-log.rs`의 `tokio_tungstenite` 로그 수준 | `ide-server.rs`가 계속 씀 |
| 기능표 integrations 묶음 행(51행)의 `remote-*.rs` 근거 링크, `docs/` 현재 상태 문서의 원격 서버 설명 | 문서 정리는 이 lane의 문서 묶음 대상 |

## 11. 범위 밖 변경

없음. 바꾼 파일은 3절 표, 4절 검사 파일, `Cargo.toml`·`Cargo.lock`, 기능표 5행, 영역 문서 2개, 이 QA 문서입니다. fix-desktop-flaky 경계 파일(`application-startup-tests.rs`)에서는 원격 관련 줄만, fix-desktop-3 경계 파일(`settings-view.rs`)에서는 `Section::Remote` 분기만 고쳤습니다.
