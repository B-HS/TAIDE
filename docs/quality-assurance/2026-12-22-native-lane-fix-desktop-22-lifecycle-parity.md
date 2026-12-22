# 2026-12-22 native lane fix-desktop-22 2/2: lifecycle-parity

- 대상 ID: a22-startup-parity, a22-window-close-parity, a22-exit-parity, a22-event-parity
- 약칭: OLD = `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0, 326d5a35, 읽기 전용), LIB = OLD `src-tauri/src/lib.rs`, WIN = OLD `src-tauri/src/domain/window/commands.rs`, APP = `native/taide-native-app/src`, RT = `crates/taide-runtime/src`
- 메인 채택 결정 4: 대조에서 찾은 "없음" 가운데 데이터 보존·정리(남는 프로세스·lockfile)·보안은 이 lane에서 고치고, 나머지는 고치지 않고 이 문서 6절로 메인에 돌려줍니다.
- GUI는 실행하지 않았습니다. 판정은 원본과 native의 호출 경로를 읽어 정했고, "검사" 칸이 비어 있지 않은 행만 자동 검사가 있습니다. 검사 이름을 찾지 못한 행은 "호출 위치만 읽음"이라고 적었습니다.
- 1/2 묶음(layout-autosave, shell-102)은 `2026-12-22-native-lane-fix-desktop-22-layout-autosave.md`입니다.

## 1. 판정 요약

| ID | 판정 | 고친 것 | 돌려준 것 |
| --- | --- | --- | --- |
| a22-startup-parity | 대조 완료 | 없음 | PATH 보정 없음(6절 1), 통합 기능 시작을 UI 생성자에서 동기 대기(6절 2) |
| a22-window-close-parity | 대조 완료 | 없음 | 주 창 닫기의 차이 3가지(6절 3) |
| a22-exit-parity | 고침 | 종료 저장이 첫 실패에서 남은 초안·위치·배치 저장을 건너뛰던 결함(4절). 실행 중인 앱의 창 닫기·직접 종료 경로 검사는 9.3절 | 없음 |
| a22-event-parity | 대조 완료, 자동 검사는 일부(9.2절) | 없음 | 없음 |

## 2. 대조 표

판정: 같음 / 다르지만 같은 결과 / 없음 / 해당 없음(이유).

### 2.1 시작(a22-startup-parity)

| # | 원본 | 하는 일 | native | 검사 | 판정 |
| --- | --- | --- | --- | --- | --- |
| S01 | LIB 790 | `perf::init`에 IPC 명령 이름 집합 | `main.rs` `taide_infra::perf::init(std::iter::empty())` | APP `application-perf-local-tests.rs` `메인_창_기록은_hook이_남긴_시작_시각으로_게이트_on에서만_setup_main_window를_1_늘린다` | 다르지만 같은 결과(IPC 명령이 없어 이름 집합이 비고 계측 게이트는 같음) |
| S02 | LIB 798, 896~905 | `fix_path_env::fix()`로 login shell의 PATH를 앱 프로세스에 반영하고 결과를 로그 | 없음(`rg fix_path` 0건, `crates/taide-lsp/src/service.rs` 48·`process.rs` 92가 프로세스 PATH를 그대로 읽음) | 없음 | 없음 → 6절 1로 돌려줌(기능 결함, 데이터·정리·보안 아님) |
| S03 | LIB 802~807 | 개발 실행에서 TS 바인딩 생성 | 없음 | - | 해당 없음(TS 화면 없음) |
| S04 | LIB 821~831 | 두 번째 실행: 주 창 show·focus, `parse_cli_payload` → `queue_external_open` + `AgentExternalOpen` | `main.rs` `single_instance::start`, APP `domains/shell.rs` 1223 `with_relay`(1255~1256 `Visible(true)`·`Focus`), `external-open.rs` 54 `queue` | APP `single-instance-tests.rs` `단일_인스턴스는_두번째_실행의_인자를_중계하고_창을_앞으로_요청한다` 외 6개, 기능표 shell-90 | 같음 |
| S05 | LIB 834~839 | 로그 plugin(tungstenite·tokio_tungstenite Warn) | APP `file-log.rs` 18~31(같은 두 모듈 Warn, 그 밖의 렌더 모듈도 Warn), `stderr-log.rs` | APP `file-log-tests.rs`, 기능표 shell-15 | 같음 |
| S06 | LIB 840 | dialog plugin 등록 | 없음 | - | 해당 없음(등록만 하고 시작 때 하는 일이 없음. 대화상자는 쓰는 기능의 행) |
| S07 | LIB 849 | notification plugin(Rust 쪽 `NotificationExt`만) | APP `bootstrap.rs` `NativePlatform::send_notification`(osascript) | 기능표 shell-91(가짜 platform) | 다르지만 같은 결과(실제 OS 알림은 P01 실기) |
| S08 | LIB 855 | opener plugin, JS 링크 가로채기 끔 | APP `bootstrap.rs` `NativePlatform::open_url`·`open_path` | 기능표 shell-97 | 해당 없음(webview 링크 없음) |
| S09 | LIB 856~870 | window-state plugin: 보조 창 제외, 이동·크기·닫기 요청 때 cache, 디스크 저장은 `RunEvent::Exit`(registry `tauri-plugin-window-state-2.4.1` `src/lib.rs` 447~505, OLD Cargo.lock 2.4.1) | APP `application.rs` 1229~1234 `window_state.observe`(매 frame), 1312 `on_exit`의 `save`, `window-state.rs` 329 주 창 label만 | APP `window-state-tests.rs` 3개(`메인_창_크기를_추적해_data_dir에_저장하고_다음_실행의_viewport에_복원한다` 등) | 같음 |
| S10 | LIB 871 | `asset` URI 프로토콜 | 없음 | - | 해당 없음(webview 전용) |
| S11 | LIB 876, 398~429, WIN 327~331 | 메뉴: Quit → 주 창 close(닫기 handshake), Clear/Open Recent → 감독 task | APP `domains/shell.rs` 1597~1606 `run_app_menu_action`: Quit → ROOT `ViewportCommand::Close` → `background_tick`의 닫기 요청(2.2절 W05), Recent → host 명령 | APP `application-app-menu-tests.rs` `실제_app_메뉴는_최근_목록을_그리고_열기_지우기_편집_종료를_원본_경로로_보낸다` | 같음 |
| S12 | LIB 877~887 | invoke handler의 명령별 계측 | 없음 | - | 해당 없음(IPC 없음) |
| S13 | LIB 891~894, 765~783 | 주 창 생성 + navigation guard | `main.rs` `eframe::create_native`, `window_state::main_window_hook` | - | 다르지만 같은 결과(guard는 webview 전용) |
| S14 | LIB 907~910 | 내장 locale 카탈로그 미리 데우기 | APP `application.rs` `new_with_overrides`의 `status_error_banner::startup`(시작 때 동기 적재) | 기능표 shell-94 | 다르지만 같은 결과 |
| S15 | LIB 911 | specta 이벤트 mount | 없음 | - | 해당 없음 |
| S16 | LIB 913~919 | `AppState::new` + `restore_state` 경고 로그 | APP `bootstrap.rs` 168~181 `restore`, `application.rs` `new_with_overrides`의 `log::warn!` | 기능표 shell-25 | 같음 |
| S17 | LIB 921, 978 | `projects_pending_watcher_restore` → 지연 `restore_project_watchers` | APP `application.rs` 406~408 `RestoreWatchers` → `projects.rs` 67 `restore_watchers`(같은 공용 함수) | APP `application-perf-local-tests.rs` `실제_app_시작의_워처_복원_예약은_setup_deferred_restore를_게이트_on에서만_1_늘린다`, `projects-tests.rs` `hooks_off_생산용_factory는_서버없이_restore하고_종료후_새_attach를_거절한다` | 같음 |
| S18 | LIB 922~932 | `AppServices::new`(platform, 비밀 저장소 서비스명, IDE 저장 포트) | APP `bootstrap.rs` `assemble` + `for_launch`의 scope | 기능표 shell-15 | 같음 |
| S19 | LIB 934~970 | 관찰자·포트 등록(`app.manage`) | 2.4절 각 행 | - | 2.4절 |
| S20 | LIB 973~974, 471~505 | 앱 메뉴 설치, 프로젝트 목록·활성 변경에 최근 목록 다시 읽기, 언어가 바뀐 설정 변경에만 메뉴 재구성 | APP `application.rs` 209 `with_app_menu`, `app-menu.rs` 288~303 `Changes::record`(같은 두 이벤트), 405 `Model::new(locale, ..)`를 그린 모델과 비교해 다를 때만 다시 그림 | APP `app-menu-tests.rs` `최근_목록_변경_이벤트만_다시_읽기를_요청하고_초안_보존_수를_한번씩_넘긴다`, `연결된_메뉴바는_최근_목록을_그리고_변경에_다시_그리며_클릭을_넘긴다` | 같음(최근 목록), 다르지만 같은 결과(언어: 모델 비교) |
| S21 | LIB 977, WIN 340~360 | 보조 창 복원(복원 가능한 프로젝트, 기록 순서) | APP `application.rs` 451 `auxiliary_windows::Windows::restore` → `auxiliary-windows.rs` 230~238(같은 `taide_window::service` 함수) | APP `auxiliary-windows-tests.rs` `복원_계획은_root가_있는_열린_프로젝트의_슬롯만_기록_순서대로_펼친다`, `복원과_닫기는_runtime_창_등록부와_viewport_식별자를_함께_관리한다` | 같음 |
| S22 | LIB 979 | 원격 비밀번호 설정 cache | 없음 | - | 해당 없음(원격 삭제, `docs/acknowledge/2026-12-14-native-remote-removal.md`) |
| S23 | LIB 982 | 첫 실행 인자의 외부 열기 대기열 | `main.rs` `Launch.external_open` → APP `domains/shell.rs` 1209 `with_external_open` → `external-open.rs` 54 `queue` | 기능표 shell-90·terminal-agent-57 | 같음 |
| S24 | LIB 983~1032 | 원격 이벤트 fan-out | 없음 | - | 해당 없음(원격 삭제) |
| S25 | LIB 1034~1040 | `agentHooksEnabled`면 감독 task `agent-hooks-boot`로 `reconcile_installed_hooks` | APP `application.rs` 693~697 `application_ports.start`(block_on) → `application-ports.rs` `Ports::start`(현재값을 꺼짐으로 둔 reconcile) → `settings-integrations.rs` 34~53 → `agent-hooks.rs` `apply_toggle` → RT `agent_hook_reconcile.rs` 33~59 → `reconcile_enabled_hooks`(원본 `reconcile_installed_hooks` 62~76과 같은 본문) | APP `application-ports-tests.rs` `production_graph는_실제_host_persist_event와_ports_소유권을_연결한다`(`Ports::start` 호출) | 다르지만 같은 결과(UI 생성자가 끝날 때까지 기다림 → 6절 2) |
| S26 | LIB 1042~1055 | `ideIntegrationEnabled`면 감독 task `ide-boot`로 `ide_start`, 실패는 경고 | S25와 같은 `Ports::start` → `ide_server::apply_toggle` | S25와 같음 | 다르지만 같은 결과(동기 대기, IDE가 hooks보다 먼저) |
| S27 | LIB 1057~1066 | 원격 서버 자동 시작 | 없음 | - | 해당 없음(원격 삭제) |
| S28 | LIB 1068~1075, OLD `domain/ide/types.rs` 8 | `ide-reconcile` 1,000 ms | APP `application-ports.rs` `start_ide_reconcile`(`IDE_RECONCILE_INTERVAL` 1,000 ms), `application.rs` 699 | APP `application-terminal-agent-tests.rs` `실제_app_닫힌_프로젝트의_대기_diff는_reconcile_주기_안에_tab_closed로_풀리고_열린_프로젝트는_남는다` | 같음 |
| S29 | LIB 1077~1089 | `agent-poll`(unix·windows 간격) | APP `application-ports.rs` `start_agent_poll`, `application.rs` 698 | APP `application-ports-tests.rs` `agent_poll은_foreground_pid와_probe로_상태를_발행하고_재등록없이_종료에서_회수한다` | 같음 |
| S30 | LIB 1090~1098 | `layout-flush` 2,000 ms | APP `application-ports.rs` `start_layout_flush`, `application.rs` 700~705 | 1/2 묶음 검사 13개 | 같음(1/2 묶음에서 고침, shell-102) |

### 2.2 창 닫기(a22-window-close-parity)

| # | 원본 | 하는 일 | native | 검사 | 판정 |
| --- | --- | --- | --- | --- | --- |
| W01 | LIB 1105~1106 | 창이 사라질 때마다 `flush_dirty_layouts` | 직접 호출 없음. 2초 주기 저장(`layout-flush`)과 앱 닫기·종료의 `host::flush_layouts` | 1/2 묶음 검사 | 다르지만 같은 결과(원본도 보조 창 탭 복귀는 Destroyed 뒤의 transient task라 그 결과는 다음 주기 저장이 씀) |
| W02 | LIB 1107~1109 | 사라진 창이 종료 handshake의 마지막 확인이었으면 `exit(0)` | 없음 | - | 해당 없음(창마다 JS realm·확인 handshake가 없음. UI thread가 모든 창의 문서를 `drafts()`로 직접 모음) |
| W03 | LIB 1110~1112, 373~384 | `WindowRegistry::forget` + 보조 창 탭 복귀 | APP `domains/shell.rs` 1753~ `close_auxiliary_window` → `auxiliary_windows.close(label, registry)` + `submit_auxiliary_window_returns` → `Command::ReturnAuxiliaryWindowTabs`(387~395) → RT `layout_actions::return_auxiliary_window_tabs` | APP `auxiliary-windows-tests.rs` `닫힌_창의_탭_복귀는_제출될_때까지_대기하고_같은_슬롯을_다시_열면_취소된다`, `application-window-tab-shortcut-tests.rs` `실제_app_보조_창_포커스의_shift_cmd_w는_그_보조_창에만_닫기_요청을_보내_그_창만_닫고_메인_창은_그대로다` | 같음 |
| W04 | WIN 210~250 | 보조 창 닫기 요청: 그 창 범위의 hot-exit mirror를 확인(최대 2,500 ms)한 뒤 닫음 | APP `domains/shell.rs` 1753~ `close_auxiliary_window`: 그 창 탭의 dirty 문서마다 `MirrorDraft`를 host에 넣고 바로 닫음 | 위 W03 검사 | 다르지만 같은 결과(쓰기는 host worker가 끝냄. 곧이어 앱을 닫으면 `drafts()`가 다시 모음) |
| W05 | WIN 284~319 | 주 창 닫기 요청: `prevent_close`, `begin_shutdown`, 모든 창 mirror handshake, 2,500 ms 뒤 강제 종료 | APP `application.rs` 1235~1243 `CancelClose` + `close`(966~1030): 바쁘거나 대화상자가 남았으면 무시, `flush_dirty`, 위치 캡처, host·LSP·web bridge 끊기, `drafts()`, `shutdown` task. 성공 → `is_exit_ready` + `Close`(1133~1137), 실패 → 재연결하고 창 유지(1139~) | APP `application-window-tab-shortcut-tests.rs` `실제_app_shift_cmd_w는_메인_창에_닫기_요청을_한번_보내_닫기_버튼과_같은_종료_흐름을_타고_cmd_w는_탭만_닫는다`, 4절 새 검사 | 다르지만 같은 결과(차이 3가지는 6절 3) |
| W06 | WIN 327~331 | 메뉴 Quit이 닫기 handshake를 탐 | S11 | S11 | 같음 |

### 2.3 종료(a22-exit-parity)

| # | 원본 | 하는 일 | native | 검사 | 판정 |
| --- | --- | --- | --- | --- | --- |
| E01 | LIB 1124~1125 | `begin_shutdown` | APP `application.rs` `drain_services`, RT `exit_drain.rs` 63~80 | APP `application-exit-tests.rs` `실제_app_exit는_서버_세션_pending_lockfile과_감독_소유권을_종료한다` | 같음 |
| E02 | LIB 1126~1127, 1129~1130, 1134 | AI 요청·LSP 설치·터미널·LSP 정지, 감독 task `stop_all` | RT `ExitDrain::wait_for_direct_exit`(`drain_services`) | RT `exit_drain.rs` 검사 10개, 위 APP 검사 | 같음 |
| E03 | LIB 1128 | `flush_dirty_layouts`(다른 단계와 무관하게 항상) | APP `application.rs` `shutdown` → `host::flush_layouts` | 4절 새 검사 2개, 1/2 묶음 검사 | 없음 → 고침(4절. 고치기 전에는 앞 단계 실패에서 건너뜀) |
| E04 | LIB 1131 | wait marker 모두 정리 | APP `drain_services` `cleanup_all_wait_markers` | E01 검사 | 같음 |
| E05 | LIB 1132~1133 | hook 서버 정지, IDE 서버 정지(lockfile 삭제) | APP `application-ports.rs` `Ports::stop_services` → `agent-hooks.rs` 70 `stop`, `ide-server.rs` 182~205 `stop`(`remove_lockfile`) | E01 검사, APP `ide-server-tests.rs` `native_ide_server는_실제_인증_mcp_rpc_notify와_pending_종료_lockfile을_보존한다` | 같음 |
| E06 | LIB 1133 | 원격 서버 정지 | 없음 | - | 해당 없음(원격 삭제) |
| E07 | LIB 1135 | 검색 모두 취소 | APP `drain_services` `search.cancel_all` | APP `application-lifecycle-parity-tests.rs` `종료_정리는_진행중인_검색_세션을_모두_취소한다`(9절에서 추가), RT `search_store.rs` `전체_종료는_현재_검색_세션을_모두_취소한다` | 같음 |
| E08 | LIB 1138~1159 | `ExitRequested`: 종료를 미루고 `ExitDrain::begin`이 끝나면 `exit` | APP `close`가 runtime에 `shutdown`을 띄우고 event loop는 계속 돌며 결과를 frame마다 확인 | W05 검사 | 다르지만 같은 결과 |
| E09 | LIB 1161~1178 | `Exit`: `block_on(wait_for_direct_exit)` | APP `application.rs` 1311 `on_exit` → 2357 `exit_application` → `block_on(shutdown + finish_direct_exit)` | 4절 새 검사, `application-exit-tests.rs` 3개 | 같음 |
| E10 | OLD `src/app/providers/hot-exit-flush-provider.tsx` 87~97, `src/entities/editor/mirror-flush-registry.ts` 58~70 | 종료 때 모든 pane의 mirror·위치 flush, 한 pane의 실패는 삼켜 나머지를 막지 않음, 종료 창이면 LSP session flush | APP `shutdown`의 초안 mirror(`mirror_drafts`), 위치 적용, `close`·`exit_application`의 `LspBridge::disconnect` | 4절 새 검사, `application-exit-tests.rs` `닫힌_프로젝트의_draft는_건너뛰고_열린_프로젝트의_draft를_mirror한_뒤_종료한다`, `위치_캡처_오류가_있어도_미저장_본문을_mirror에_보존하고_종료_오류를_보고한다` | 없음 → 고침(4절. 고치기 전에는 첫 실패에서 남은 초안을 건너뜀) |
| E11 | S09 | 창 상태 디스크 저장 | APP `on_exit` 1312 | S09 | 같음 |

### 2.4 관찰자·이벤트(a22-event-parity)

| # | 원본 | 하는 일 | native | 검사 | 판정 |
| --- | --- | --- | --- | --- | --- |
| O01 | LIB 66~91 | 프로젝트 열기: layout 적재 → 파일 watcher → Git watcher → IDE lockfile 갱신 → agent hooks 재조정(transient) | APP `projects.rs` 94~135 `attach_holding_mutation`(같은 순서, `agent-hooks-attach` transient) | APP `projects-tests.rs` `hooks_enabled_프로젝트는_거절없이_열리고_guard밖_reconcile을_기다리지_않는다`, `원본처럼_watcher와_lockfile_준비_실패는_프로젝트_commit을_거절하지_않는다` | 같음 |
| O02 | LIB 66~91 | 프로젝트 닫기: dirty layout 저장·제거 → watcher 제거 → 터미널 PTY 회수 → Git·tree cache 제거 → IDE lockfile 갱신 | APP `projects.rs` 200~204 `await_project_flush` + 209~223 `detach_all`(같은 순서, native 터미널 화면 `discard_project` 추가) | 1/2 묶음 `실제_app_프로젝트를_닫으면_마지막_배치가_저장되고_기록을_지운_뒤_주기_저장이_폴더를_되살리지_않는다`. PTY 회수·lockfile 갱신은 호출 위치만 읽음 | 같음 |
| O03 | LIB 93~123 | 설정 토글 관찰자: IDE 서버 → agent hooks → 원격 | APP `settings-integrations.rs` 34~53(IDE → hooks) | APP `settings-integrations-tests.rs` `실제_persist_live뒤_ide_hooks가_순서대로_끝나야_settings_changed를_보낸다` | 같음(원격 해당 없음) |
| O04 | LIB 129~134 | 언어 overlay: 요청 때 plugin 적재 확인 뒤 overlay | APP `application.rs` 1084~1088 `editor_syntax.follow_plugins`(tick마다 plugin 세대를 따라감) | APP `editor-syntax-tests.rs` `플러그인_목록의_문법을_읽어_그_언어의_문서를_토큰화하고_목록이_바뀌면_다시_읽는다`(`follow_plugins` 단위). tick의 호출은 호출 위치만 읽음 | 다르지만 같은 결과 |
| O05 | LIB 153~208 | 사용량 라벨 공급자(터미널 → agent → LSP 순서) | APP `application.rs` `system_usage::domain_label_providers` + `lsp.usage_labels()` | APP `system-usage-tests.rs` `사용량_수집은_첫_sample_cpu_null과_라벨_provider_순서와_분류를_보존하고_감독_종료뒤_수집하지_않는다` | 같음 |
| O06 | LIB 210~235 | PTY 환경(IDE SSE 포트, `EDITOR`, agent protocol) | APP `terminal_environment.rs` 25~34 → RT `terminal_env::resolve` | 호출 위치만 읽음(기능표 terminal-agent 행) | 같음 |
| O07 | LIB 237~244 | PTY 출력 scan·입력 → agent 활동 신호 | APP `terminal_dispatch.rs` 129 `record_scan_parts_at`, `terminal_host.rs` 454 `record_input` | 공용 `crates/taide-agent/src/store.rs` 단위 검사(`record_scan`). native 두 호출은 호출 위치만 읽음(기능표 terminal-agent 행) | 같음 |
| O08 | LIB 326~336 | 탭 닫힘 관찰자: IDE `reconcile_closed_tab`(대기 diff → TabClosed) → 터미널 `kill_session` | APP `tabs.rs` 133~141(터미널 `kill_session`, ClaudeDiff 대기 → TabClosed = `crates/taide-ide/src/store.rs` 210~217과 같은 본문), `ide-tools.rs` 73~75(IDE close_tab) | APP `application-terminal-agent-tests.rs` `실제_app_ide_close_tab은_dirty_확인없이_닫고_터미널_세션과_대기_diff를_화면에서_정리한다`, `application-git-claude-history-tests.rs` `실제_app_claude_diff는_자동_열기_끄기_reject_탭_닫기_ide_close_tab을_원본대로_처리한다` | 같음 |
| O09 | LIB 246~279 | IDE layout 동작, IDE diff 저장 포트 | APP `ide-tools.rs` `LayoutActions`, `bootstrap.rs` `IdeSaveFile(save_file_within_open_projects)` | 기능표 shell-92 | 같음 |
| O10 | LIB 322~324 | agent 감지용 터미널 foreground pid | APP `application-ports.rs` `start_agent_poll`의 `services.terminal.foreground_pids` | S29 검사 | 같음 |
| O11 | LIB 342~384 | 탭을 창으로 옮기기·실패 rollback, 보조 창 탭 복귀 | APP `domains/shell.rs` 387~430 | 기능표 shell 보조 창 행 | 같음 |
| O12 | LIB 281~294 | 원격 dispatch 포트 | 없음 | - | 해당 없음(원격 삭제) |
| O13 | LIB 125~127 | 설정 적용 공용 포트 | - | - | 범위 밖(시작·주기·닫기·종료 동작이 아닌 조립 포트) |

### 2.5 앱 전역 provider(OLD `src/app/app.tsx`)

시작·주기·닫기 때 하는 일이 있는 provider만 적었습니다. 나머지는 이벤트를 받아 화면을 갱신하는 일이라 기능표 행이 기준입니다.

| # | 원본 | 시작·주기·닫기 때 하는 일 | native | 판정 |
| --- | --- | --- | --- | --- |
| P01 | `hot-exit-flush-provider.tsx` | 닫기·종료 handshake에 답해 mirror flush | E10, W04, W05 | E10 고침, 나머지 2.2절 |
| P02 | `agent-external-open-provider.tsx` 113 | 시작 때 대기 중인 외부 열기 drain | S23, 기능표 shell-90(complete) | 같음 |
| P03 | `theme-provider.tsx` 66·76·89, `locale-provider.tsx` | 시스템 테마 변경 구독, 테마·로케일 적용 | APP `domains/settings.rs` 1201 `context.system_theme()`, 기능표 shell-94(complete) | 같음 |
| P04 | `native-notification-provider.tsx` 206 | 첫 알림 전달 안내 구독 | 기능표 shell-91(complete) | 같음 |
| P05 | `ide-sync-provider.tsx` 137~155 | 진단 push 300 ms debounce | 기능표 shell-92(complete) | 같음 |
| P06 | `keybindings-runtime-provider.tsx` 64~65, `emmet-provider.tsx` 17 | 시작 때 override·Emmet 등록 | 기능표 shell-95·shell-96(complete) | 같음 |
| P07 | `external-link-provider.tsx` 28 | 문서 링크 클릭 가로채기 | 기능표 shell-97(not-applicable) | 해당 없음 |
| P08 | `app-providers.tsx` 16, `query-client.ts` | query client 창 바인딩 | 기능표 shell-98 | 해당 없음(query cache 없음) |
| P09 | `bootstrap-commands.ts`, `bootstrap-lsp.ts`, `bootstrap-snippets.ts` | 시작 때 명령·LSP opener·snippet 등록 | 명령 목록·LSP bridge·snippet host(기능표 commands-ui·editor-79) | 같음(기능표 근거, 이번에 다시 읽지 않음) |

## 3. 고치기 전 실패 확인

- 새 검사 파일 APP `application-lifecycle-parity-tests.rs`(`domains/shell.rs` 끝 `lifecycle_parity_tests`) 2개를 먼저 쓰고 실행했습니다.
- `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/fix-desktop-22 -- lifecycle_parity --test-threads=2`: 0 통과, 2 실패(두 검사 모두 `a failed step must not drop the other drafts`, left 0 right 1). 부하 평균 2.28.

## 4. 고친 것: 종료 저장이 첫 실패에서 멈춤

- 증상: `shutdown`(APP `application.rs` 2430~)이 host·LSP·web worker 결과를 `?`로 확인하고, 초안을 하나씩 mirror하며 `?`로 멈췄습니다. worker 하나가 실패하거나(예: panic) 초안 하나의 mirror가 실패하면(예: 루트 밖 경로, 디스크 오류) 남은 초안, 편집기 위치 적용, 배치 저장을 모두 건너뛰었습니다. 직접 종료(`on_exit` → `exit_application` → `finish_direct_exit`)는 그대로 서비스를 정리하고 끝나므로 그 변경을 잃었습니다. 창 닫기(`close`)는 실패하면 창을 유지하므로 메모리에는 남았습니다.
- 원본: 종료 때 `flush_dirty_layouts`는 다른 단계와 무관하게 항상 돌고(LIB 1128), 각 pane의 mirror flush는 실패를 삼켜 나머지를 막지 않습니다(`mirror-flush-registry.ts` 58~70).
- 고친 것(APP `application.rs`만):
    - `shutdown`: worker 결과, 초안 mirror, 위치 적용, 배치 저장을 모두 실행한 뒤 첫 오류를 돌려줍니다. 오류의 우선순위는 전과 같습니다(host → LSP → web → 초안 → 배치 → 위치). 오류가 있으면 전처럼 `drain_services` 전에 돌아가므로, 창 닫기는 서비스를 유지한 채 창을 다시 연결하고 직접 종료는 `finish_direct_exit`가 정리합니다.
    - 새 `mirror_drafts`: 초안마다 `mirror_draft`를 부르고 실패는 `log::warn!`(오류 종류만)으로 남긴 뒤 다음 초안으로 갑니다. 첫 오류를 돌려줍니다.
    - 새 `mirror_draft`: 기존 루프 본문을 그대로 옮긴 함수입니다(닫힌 프로젝트의 초안은 경고 뒤 건너뜀).
- 작은 결정: 원본은 pane 실패를 알리지 않지만, native는 실패를 종료 오류로 돌려주던 기존 동작(창 닫기 실패 시 창 유지)을 그대로 둡니다. 데이터는 모두 시도한 뒤에만 실패를 알립니다.

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| 3절 명령, 고친 뒤 `-- lifecycle_parity exit_tests --test-threads=2` | 5 통과(새 2 + 기존 `exit_tests` 3), 0.07초 |
| 같은 명령 `-- lifecycle_parity exit_tests startup_tests view_state_tests app_menu_tests failure_log_tests shortcut_audit_tests ipc_sync_tests shell_layout_tests layout_autosave window_tab_shortcut --test-threads=2 --skip <휴지통 검사 3개>` | 93 통과, 0 실패, 78.3초(부하 평균 3.11 → 4.08). 닫기·종료 경로를 쓰는 검사 파일(`rg -l "exit_application|close_requested|ViewportCommand::Close|is_exit_ready|\.closing"`)을 모두 포함 |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …` | 통과, 바꾼 파일의 경고 0 |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | 통과(`cargo fmt`가 바꾼 것은 이 묶음의 두 파일뿐, `git diff --stat` 전후 비교) |
| `cargo fmt --manifest-path …/Cargo.toml -p taide-runtime -p taide-layout -- --check` | 통과(1/2 묶음 파일 상태 확인) |

실행하지 않은 것: 앱 lib 필터 없는 전체(메인 병합 게이트), UI crate 검사와 remote-web wasm check(UI crate·taide-model을 바꾸지 않음), `string_audit`(사용자 문구를 더하지 않음), clippy.

## 6. 메인에 돌려주는 것(고치지 않음)

1. PATH 보정 없음(S02). 원본은 시작 첫 단계에서 `fix_path_env::fix()`(OLD `src-tauri/Cargo.toml` 28, git 의존)로 login shell의 PATH를 프로세스에 넣습니다. native는 이 단계가 없어 Finder·Dock에서 띄우면 launchd의 짧은 PATH로 돕니다. 영향 후보: `kind: path` LSP 서버 탐색(`crates/taide-lsp/src/service.rs` 48), `claude --version` hook emitter 확인(APP `agent-hooks.rs` `resolve_claude_hook_emitter`), 그 밖에 이름으로 실행하는 외부 명령. 터미널은 shell이 스스로 PATH를 만들므로 영향이 적습니다. 고치려면 새 의존성(허락 항목) 또는 login shell을 실행해 PATH를 읽는 재구현이 필요해 이 lane에서 하지 않았습니다. 정식 출시 전에 메인 판단이 필요합니다.
2. 통합 기능 시작의 동기 대기(S25·S26). 원본은 `agent-hooks-boot`·`ide-boot`를 감독 task로 띄우고 setup을 바로 끝냅니다. native는 `new_with_overrides`가 `Ports::start`를 `block_on`으로 기다려, hooks가 설치된 프로젝트가 있으면 `claude --version` 확인 시간만큼 첫 frame이 늦을 수 있습니다. 결과(서버 시작, hook 재조정)는 같습니다.
3. 주 창 닫기의 차이(W05). (a) 원본은 2,500 ms 안에 확인이 없으면 강제로 끝나지만 native는 host·LSP·web worker가 끝날 때까지 기다리고 시간 제한이 없습니다. 종료 초안 mirror(`mirror_drafts`)는 그 join 뒤에 돌므로, 기다리는 동안 사용자가 강제 종료하면 마지막으로 끝난 debounce mirror(`persistence.rs` `MIRROR_DEBOUNCE` 500 ms, host worker의 `MirrorDraft` 명령) 뒤의 편집을 잃습니다. 평소에는 마지막 debounce 구간이고, host worker가 긴 명령을 처리하던 중이면 debounce mirror도 그 명령 뒤에 줄을 서므로 그 명령이 끝날 때까지로 늘어납니다(9.1절). (b) native는 작업 중(`workspace_busy`)이거나 저장·선택 대화상자가 남았으면 그 닫기 요청을 무시해 사용자가 다시 눌러야 합니다. (c) native는 종료 저장이 실패하면 창을 유지하고 다시 연결합니다(원본은 실패를 삼키고 끝남). (b)(c)는 데이터를 잃지 않습니다. (a)의 데이터 위험은 위 debounce 구간(긴 host 명령 중이면 그 명령 시간)에 한정되고, 원본도 2,500 ms 강제 종료에서 끝나지 않은 mirror를 잃었으므로 고치지 않았습니다. 메인 판단이 필요하면 9.1절의 두 안을 봅니다.

## 7. 실제 앱 경로 도달

- 창 닫기: `main.rs` 84 `NativeApplication::for_launch` → `new_with_overrides` → `eframe::App::logic` → `background_tick`(1044) → 닫기 요청(1235) → `close`(966) → `runtime.spawn(shutdown(..))`(1022~1029) → `mirror_drafts` → `host::flush_layouts`.
- 직접 종료: `eframe::App::on_exit`(1311) → `exit_application`(2357) → `block_on(shutdown(..))` → `finish_direct_exit` → `drain_services`.
- 두 경로 모두 고친 `shutdown`을 부릅니다. 새 검사는 `bootstrap::services`로 만든 실제 `AppServices`와 실제 mirror·layout 저장 함수로 `shutdown`·`finish_direct_exit`를 직접 부릅니다.

## 8. 남은 범위와 테스트 부채

- 실행 중인 `NativeApplication`에서 초안 하나만 실패시키고 다른 초안이 저장되는지 보는 검사는 두지 않았습니다(같은 프로젝트의 초안은 같은 mirror 폴더를 씀). 9.3절에서 프로젝트 mirror 폴더 전체를 막아 모든 초안 mirror를 실패시키고 배치 저장이 이어지는지를 창 닫기·직접 종료 경로로 확인하는 검사 2개를 더했습니다. 남은 위험: 실행 중인 앱에서 "한 초안 실패 뒤 다음 초안 저장"은 `shutdown` 단위 검사만 봅니다. 실행이 필요해지는 시점: `mirror_drafts`의 순회나 `drafts()` 모음 방식을 바꾸는 변경.
- 2절에서 "호출 위치만 읽음"인 행 가운데 E07은 9절에서 검사를 더했고, O02의 PTY 회수·lockfile 갱신, O04의 tick 호출, O06, O07의 native 호출은 검사가 없습니다(9.2절). 실행이 필요해지는 시점: 프로젝트 닫기(`projects.rs` `detach_all`)·터미널 환경(`terminal_environment.rs`)·터미널 scan/입력 경로를 바꾸는 변경.
- 사용자 확인은 출시 뒤 실기입니다(`docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`).

## 9. 수정(2026-12-22, fix-desktop-22 lane 리뷰 반영)

리뷰 차단 항목은 0건이었습니다. 과대 판정 3건(이 묶음)을 아래처럼 처리했습니다. 제품 코드는 바꾸지 않았고, 바꾼 것은 APP `application-lifecycle-parity-tests.rs`(검사 3개 추가)와 그 검사가 쓰는 `application-layout-autosave-tests.rs` 도우미의 공개 범위(`pub(super)`), 그리고 이 문서입니다. layout-autosave 묶음의 수정은 그 문서 8절입니다.

### 9.1 a22-window-close-parity: 문구를 낮춤(판정 complete 유지)

- 6절 3의 "데이터를 잃는 차이는 아니어서"를 "(a)의 데이터 위험은 debounce 구간(긴 host 명령 중이면 그 명령 시간)에 한정"으로 고쳤습니다. 비교 자체는 끝났으므로 complete는 유지합니다.
- 근거(코드 읽기): `shutdown`은 host·LSP·web worker를 `tokio::join!`으로 기다린 뒤 `mirror_drafts`를 부르고 시간 제한이 없습니다. 평소의 초안 보존은 500 ms debounce `MirrorDraft`이고 이 명령은 직렬 host worker(`host.rs` `connect_with_integrations`의 `while let Some(command)`)를 거칩니다. git 변경 명령은 `domains/git.rs` `change` → `spawn_reply`로 worker 밖 task에서 돌아 worker를 막지 않지만, worker 안에서 기다리는 명령이 있으면 그 뒤 debounce mirror도 기다립니다.
- mirror를 join 앞으로 옮기지 않은 이유: `close`의 `HostBridge::disconnect`는 명령 송신과 응답 수신을 닫을 뿐 처리 중인 명령을 멈추지 않습니다. worker는 처리 중이던 명령과, 줄 서 있던 명령 가운데 응답을 보내려다 실패하는 첫 명령까지 실행합니다(`MirrorDraft`는 mirror를 쓴 뒤 응답을 보내므로 쓰기는 일어남). 종료 mirror를 join 앞에서 쓰면 그 오래된 내용의 debounce mirror가 새 종료 mirror를 덮을 수 있습니다. 지금 순서는 그 덮어쓰기를 막는 순서입니다.
- 메인에 돌려주는 두 안(고치지 않음): (A) 지금대로 둠(강제 종료가 없으면 데이터 손실 없음, 원본의 2,500 ms 강제 종료보다 보존 쪽). (B) 닫기를 시작할 때 host worker가 남은 `MirrorDraft`를 건너뛰게 한 뒤 종료 mirror를 join과 나란히 실행하고 join에 시간 제한을 둠. (B)는 worker 명령 처리 규칙을 바꾸는 새 동작이라 메인 결정이 필요합니다.
- native에만 있는 자원의 종료 정리(리뷰 지적: 2절은 원본 대조만 해서 이 자원이 없었음. 모두 호출 위치만 읽음):

| # | 자원 | 종료 때 정리 | 판정 |
| --- | --- | --- | --- |
| N01 | HTML 미리보기 helper 프로세스(`preview_web_client.rs` 60~93) | 감독자의 비중단 작업(`run_nonabortable_result`)이라 `ExitDrain::wait_for_direct_exit`가 끝을 기다리고, 요청 `timeout`·`kill_on_drop(true)`·실패 때 `start_kill` + `wait` | 남는 프로세스 없음 |
| N02 | 웹 미리보기 host worker(`preview_web_host.rs` 187 `disconnect`) | `close`·`exit_application`이 끊고 `shutdown`이 join | 같은 종료 흐름 |
| N03 | WKWebView 미리보기 view | `close`·`exit_application`의 `invalidate_all`·`clear_preview_web_views` | 같은 종료 흐름 |
| N04 | 편집기 문법 worker(`editor_syntax`) | `close`·`exit_application`의 `disconnect`와 `editor_syntax::finished`를 `shutdown`과 함께 join | 같은 종료 흐름 |

### 9.2 a22-event-parity: partial로 낮춤

- 리뷰 지적대로 E07, O02(PTY 회수·lockfile 갱신), O04, O06, O07의 "같음"은 호출 위치를 읽은 근거였습니다.
- 보강: E07은 새 검사 `종료_정리는_진행중인_검색_세션을_모두_취소한다`(검색 세션 두 개를 연 `AppServices`로 `shutdown` → `drain_services`, 두 취소 표시가 모두 참·shutting down·추적 task 0)를 더했습니다(E07은 2.3절 종료 표의 행이라 a22-exit-parity 근거에도 듭니다). O04는 `follow_plugins` 단위 검사, O07은 공용 `taide-agent` store 단위 검사를 근거로 적었습니다.
- 남은 것(검사 없음): O02의 `projects.rs` `detach_all`이 부르는 `services.terminal.kill_project`(PTY 회수)·`refresh_lockfile`(IDE lockfile 갱신), O04의 `application.rs` tick 호출, O06의 `terminal_environment.rs` → `terminal_env::resolve`, O07의 `terminal_dispatch.rs`·`terminal_host.rs` 호출. 실제 PTY를 띄우는 검사(`application-terminal-agent-tests.rs`)와 임시 lockfile 폴더로 IDE 서버를 띄우는 검사(`ide-server-tests.rs`)가 있어 같은 방식으로 더할 수 있지만 이 수정 단계에서는 더하지 않았습니다. 판정 partial.

### 9.3 a22-exit-parity: 실행 중인 앱의 닫기·종료 연결 검사(판정 complete 유지)

새 검사 두 개(APP `application-lifecycle-parity-tests.rs`)는 실제 `NativeApplication`(임시 data 폴더)으로 프로젝트를 열고 파일을 연 뒤, 그 프로젝트의 mirror 폴더(`AppPaths::buffers_dir`) 자리에 파일을 두어 모든 초안 mirror가 실패하게 하고, 편집기 store에 글자를 넣어 문서를 dirty로 만듭니다. 주기 저장 간격은 1시간(`EXIT_ONLY_FLUSH_INTERVAL`)으로 주입하고, 종료 전에 디스크의 배치에 연 탭이 없음을 먼저 단언해 배치를 쓰는 것이 종료 저장뿐임을 확인합니다.

| 검사 | 경로 | 단언 |
| --- | --- | --- |
| `실제_app_직접_종료는_초안_mirror가_실패해도_배치를_저장하고_서비스를_정리한다` | `eframe::App::on_exit` → `exit_application` → `shutdown` → `finish_direct_exit` | 디스크 배치에 연 탭이 있음(초안 mirror 실패가 배치 저장을 막지 않음), shutting down, 추적 task 0 |
| `실제_app_창_닫기는_초안_mirror가_실패해도_배치를_저장하고_창과_미저장_본문을_유지한다` | ROOT viewport `ViewportEvent::Close` frame → `background_tick`의 닫기 요청 → `close` → `runtime.spawn(shutdown)` → 결과 `Err` → 창 유지·재연결 | `closing`이 시작됐다가 비고 `is_exit_ready` 거짓(닫기 실패를 확인), 서비스는 살아 있음, 디스크 배치에 연 탭이 있음, 문서는 여전히 dirty. 마지막에 `on_exit`로 정리하고 추적 task 0 |

- 판별력: 고치기 전 `shutdown`은 초안 mirror의 `?`에서 돌아가 `host::flush_layouts`를 부르지 않았으므로 두 검사의 배치 단언이 실패합니다(코드 읽기). 04-rules 1.3절이 구현을 되돌린 실행을 금지해, 고치기 전 실패는 실행으로 보지 않았습니다.
- 8절의 테스트 부채 첫 항목을 이 내용으로 고쳤습니다.

### 9.4 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/fix-desktop-22 -- layout_autosave lifecycle_parity --test-threads=2` | 첫 실행은 새 파일의 `egui` import 누락으로 컴파일 실패(9건 E0433) → `use eframe::egui;` 추가 뒤 12 통과(lifecycle-parity 5 = 기존 2 + 새 3, layout-autosave 7), 0 실패, 2.92초(부하 평균 18.72 → 10.99). 같은 명령 3회 더 12 통과, `--test-threads=7` 1회 12 통과 |
| 같은 명령 `-- file_loading view_state_tests terminal_agent_tests exit_tests window_tab_tests app_menu_tests layout_autosave lifecycle_parity --test-threads=2 --skip <휴지통 검사 3개>` | 71 통과, 0 실패, 23.4초 |
| `cargo check --quiet --manifest-path … --all-targets` / `cargo clippy --quiet … --all-targets` | 둘 다 통과, 앱 crate 경고 0(경고는 `native/vendor`뿐) |
| `cargo fmt --manifest-path … -- --check` | 통과(첫 실행의 새 검사 두 곳 차이를 Edit로 고친 뒤) |

실행하지 않은 것: 앱 lib 필터 없는 전체(메인 병합 게이트), UI crate 검사·remote-web wasm check(UI crate·taide-model을 바꾸지 않음), `string_audit`(사용자 문구를 더하지 않음).

### 9.5 판정 갱신

| ID | 판정 | 남은 것 |
| --- | --- | --- |
| a22-startup-parity | complete(변경 없음) | 6절 1·2는 메인 판단 |
| a22-window-close-parity | complete(문구 정정) | 9.1절 (A)/(B) 메인 판단 |
| a22-exit-parity | complete(실행 중인 앱 경로 검사 2개와 E07 검사 추가) | 실행 중인 앱의 "한 초안 실패 뒤 다음 초안 저장"은 단위 검사만(8절) |
| a22-event-parity | partial | O02 PTY 회수·lockfile 갱신, O04 tick 호출, O06, O07 native 호출의 자동 검사 |
