# remove-tauri-code 1/3 — 공용 검사 이동과 검사 장부 (shared-tests)

> 작성: 2026-12-22 · lane `lane/remove-tauri-code` · 기준 커밋 `4e1b6c59`
> 대상: rt-moved-tests, rt-test-ledger
> 근거: `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/handoff/native-completion/20-gates-31-33.md` 33-1~33-5

## 1. 결과 요약

| 항목 | 값 |
| --- | --- |
| 원래 `src-tauri/tests` | 118개 파일, 검사 481건 |
| 메인이 `crates/*/tests` 로 옮긴 것 | 97개 파일, 403건 |
| 옮긴 403건 중 남긴 것 / 지운 것 | 344건 / 59건 |
| 옮기지 않고 지운 파일 | 21개 파일, 78건. 그중 2건을 공용 검사로 옮겨 씀 |
| `src-tauri/src` 단위 검사 | 20개 파일, 188건. 그중 27건의 내용을 공용·native 검사 19건(파일 5개)으로 옮겨 씀 |

- 루트 workspace 는 `crates/` 쪽 소스 대조 검사 23곳(원래부터 `crates/` 에 있던 것)이 지워진 TS·Tauri 파일을 읽어 아직 전체가 컴파일되지 않습니다. 이 묶음의 완료 조건 중 "workspace 전체 clippy·test 종료 코드 0" 은 다음 묶음에서 채워집니다(6절).
- 제품 코드는 바꾸지 않았습니다. 바뀐 것은 검사, fixture, `Cargo.toml` 의 dev-dependencies, 루트 `Cargo.lock`, 문서입니다.

## 2. 남기고 지운 기준

1. 공용 crate 의 동작을 단언하는 줄은 남기고 `taide_lib::…` 를 재수출이 가리키던 crate 로 바꿨습니다. 재수출 대상은 메인 작업 트리 `src-tauri/src` 의 `pub use taide_*` 줄로 확인했습니다.
2. `std::ptr::fn_addr_eq`, `TypeId` 비교, `let _: 재수출 타입 = 원본 타입`, "두 경로의 결과가 같다" 단언은 비교 대상이 없어져 지웠습니다. 검사 이름이 재수출 비교를 뜻하면 남은 단언에 맞게 바꿨습니다.
3. 한 검사 안에 Tauri 소스 대조와 공용 crate 소스 대조가 섞여 있으면 공용 쪽만 남겼습니다. `taide-lsp`·`taide-terminal` 검사 안에 있던 `taide-runtime` 소스 대조는 `crates/taide-runtime/tests` 로 옮겼습니다.
4. `taide_settings_extraction` 과 `taide_search_extraction` 은 재수출끼리 비교하던 값을 실제 기대값(`Settings::default()`, `[(0, 6)]`)으로 바꿔 동작 검사로 남겼습니다.

## 3. 옮긴 파일별 표

"남긴 수" 는 이름을 바꾼 것을 포함하고, "더한 수" 는 다른 곳에서 옮겨 쓴 검사입니다. 남은 단언이 없는 파일은 빈 파일로 만들었고 메인이 `git rm` 합니다(7절).

| 원래 파일(`src-tauri/tests/`) | 검사 수 | 남긴 수 | 더한 수 | 새 위치 | 지운 수 | 이유 | 대신하는 검사·비고 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `taide_agent_service_extraction.rs` | 1 | 1 |  | `crates/taide-agent/tests/` | 0 | 재수출 동일성 단언만 제거 | `detect_agent_name("codex", …)` 단언은 이름을 바꿔 남김 |
| `taide_ai_extraction.rs` | 1 | 0 |  | `crates/taide-ai/tests/` | 1 | 재수출 동일성(전부) | crate 단위 검사(`crates/taide-ai/src/prompt.rs`, `service.rs`) |
| `taide_app_extraction.rs` | 1 | 0 |  | `crates/taide-app/tests/` | 1 | 재수출 동일성, Tauri 어댑터(`app_info`) | `crates/taide-app/src` 단위 검사. `app_info` 는 `src-tauri` 자체 함수 |
| `taide_file_extraction.rs` | 2 | 1 |  | `crates/taide-runtime/tests/guarded_file_save.rs` | 1 | 재수출 동일성 1 | `guarded_save는_루트_가드와_미러_정리를_함께_수행한다` 는 `AppState` 를 쓰므로 `crates/taide-runtime/tests/guarded_file_save.rs` 로 옮김 |
| `taide_git_service_extraction.rs` | 1 | 0 |  | `crates/taide-git/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-git/src/service.rs` 단위 검사 |
| `taide_ide_lockfile_extraction.rs` | 2 | 2 |  | `crates/taide-ide/tests/` | 0 | 재수출 타입 대입 3줄만 제거 |  |
| `taide_ide_protocol_extraction.rs` | 2 | 2 |  | `crates/taide-ide/tests/` | 0 | 없음 |  |
| `taide_ide_service_extraction.rs` | 1 | 0 |  | `crates/taide-ide/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-ide/src/service.rs` 단위 검사 |
| `taide_infra_extraction.rs` | 16 | 11 |  | `crates/taide-infra/tests/` | 5 | 재수출 동일성 5 | 나머지 11건은 공용 쪽 단언만 남기고 이름을 바꿈. 지운 5건의 대신: `shell_quote.rs`·`home.rs`·`language.rs`·`redact.rs`·`archive.rs`·`terminal_scan`·`secret.rs`(`계정_열거값은_서로_다른_키_문자열로_매핑된다`, `저장하지_않은_계정은_none_을_반환한다`) 단위 검사 |
| `taide_layout_service_extraction.rs` | 1 | 0 |  | `crates/taide-layout/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-layout/src/service.rs` 단위 검사 |
| `taide_locale_extraction.rs` | 1 | 0 |  | `crates/taide-locale/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-locale/src/service.rs` 단위 검사 |
| `taide_lsp_install_store_extraction.rs` | 2 | 1 |  | `crates/taide-lsp/tests/` | 1 | Tauri 소스 대조 1 | 같은 검사의 공용 쪽 단언은 `lsp_actions_runtime.rs::설치_action은_종료_확인과_감독_lease를_거쳐_두_설치_방식을_부른다`, `task_supervisor.rs::종료_drain은_작업_설치_프로세스_터미널_순서로_기다린_뒤_완료를_알린다` |
| `taide_lsp_message_subscribers_extraction.rs` | 2 | 2 |  | `crates/taide-lsp/tests/` | 0 | 없음 |  |
| `taide_lsp_process_extraction.rs` | 5 | 5 |  | `crates/taide-lsp/tests/` | 0 | 없음 |  |
| `taide_lsp_protocol_extraction.rs` | 1 | 1 |  | `crates/taide-lsp/tests/` | 0 | 없음 |  |
| `taide_lsp_service_extraction.rs` | 1 | 0 |  | `crates/taide-lsp/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-lsp/src/service.rs`·`manifest.rs` 단위 검사 |
| `taide_lsp_session_lifecycle_extraction.rs` | 4 | 4 |  | `crates/taide-lsp/tests/` | 0 | 없음 |  |
| `taide_lsp_session_roots_extraction.rs` | 2 | 2 |  | `crates/taide-lsp/tests/` | 0 | 없음 |  |
| `taide_lsp_store_extraction.rs` | 2 | 1 |  | `crates/taide-lsp/tests/` | 1 | Tauri 소스 대조 1 | `lsp_lifecycle_actions_runtime.rs::프로세스_시작은_공유_store의_소유_gate와_감독_lease를_거친다` |
| `taide_model_agent.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_ai.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_app.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 동일성 단언만 제거 | 두 검사 이름만 바꿈. `AppInfo`·`PerfSnapshot` 의 타입 대입(실행 단언 없음)은 지움 |
| `taide_model_external_wire.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_extraction.rs` | 6 | 5 | 1 | `crates/taide-model/tests/` | 1 | 재수출 동일성, Tauri 소스 대조 1 | IPC manifest 원천 검사 삭제. `metadata_수집은…` 은 `taide` 패키지가 없어져 `taide-theme` 의 일반·dev 의존으로 바꿈. specta 버전 핀 단언은 tauri-specta 수출용이라 제거 |
| `taide_model_file_tree_font.rs` | 3 | 3 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_flush_scope.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 동일성 단언만 제거 | 집합 동작 단언은 남김 |
| `taide_model_git.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_ide.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_layout.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_lsp.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_notification.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_paths.rs` | 2 | 1 |  | `crates/taide-model/tests/` | 1 | 재수출 동일성 1 | `모든_데이터_경로가_기존_하위_위치를_유지한다` 가 `data_dir` 를 단언 |
| `taide_model_persistence.rs` | 3 | 3 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 | `LocaleSummary`·`ResolvedTheme` 등의 타입 대입(실행 단언 없음)은 지움 |
| `taide_model_plugin.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_project.rs` | 3 | 3 |  | `crates/taide-model/tests/` | 0 | 재수출 동일성 단언만 제거 | 두 검사 이름만 바꿈 |
| `taide_model_search.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_service_results.rs` | 2 | 1 |  | `crates/taide-model/tests/` | 1 | 재수출 동일성 1 |  |
| `taide_model_settings.rs` | 3 | 3 | 1 | `crates/taide-model/tests/` | 0 | 재수출 타입 대입만 제거 | `src-tauri/src/domain/settings/types.rs` 의 TS 필드 대조를 fixture 로 옮겨 1건 추가(3.1절) |
| `taide_model_sync.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_task_system.rs` | 3 | 3 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_terminal.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_model_vsix_window.rs` | 2 | 2 |  | `crates/taide-model/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 | 보조 창 라벨 접두사 단언은 `taide_window_service_extraction.rs` 로 옮김 |
| `taide_notification_extraction.rs` | 1 | 1 |  | `crates/taide-notification/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_plugin_extraction.rs` | 1 | 1 |  | `crates/taide-plugin/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_project_policies_extraction.rs` | 1 | 1 |  | `crates/taide-project/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_project_service_extraction.rs` | 1 | 1 |  | `crates/taide-project/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `agent_actions_runtime.rs` | 15 | 14 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `agent_hook_actions_runtime.rs` | 10 | 10 |  | `crates/taide-runtime/tests/` | 0 | Tauri 소스 대조 단언만 제거 | 공용 쪽 단언은 `훅_재조정은_공용_훅_파일_helper만_쓴다` |
| `ai_actions_runtime.rs` | 9 | 8 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `ai_request_runtime_boundary.rs` | 1 | 1 |  | `crates/taide-runtime/tests/` | 0 | 재수출 동일성 단언만 제거 |  |
| `app_actions_runtime.rs` | 7 | 6 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `app_services_runtime.rs` | 2 | 1 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `app_state_runtime.rs` | 2 | 2 |  | `crates/taide-runtime/tests/` | 0 | 재수출 동일성 단언만 제거 | `Cargo.toml` 단언은 남김 |
| `appearance_actions_runtime.rs` | 9 | 7 |  | `crates/taide-runtime/tests/` | 2 | Tauri 소스 대조 |  |
| `file_actions_runtime.rs` | 4 | 3 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `git_actions_runtime.rs` | 6 | 6 |  | `crates/taide-runtime/tests/` | 0 | Tauri 소스 대조 단언만 제거 | 공용 쪽 단언은 `모든_git_action은_감독되는_worker에서_같은_작업_범위를_쓴다`(이름 목록을 runtime 소스에서 읽음) |
| `ide_actions_runtime.rs` | 10 | 9 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `layout_commands_runtime.rs` | 4 | 3 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `layout_service_runtime.rs` | 5 | 4 | 1 | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 | `platform_event_sink.rs` 의 `finish_mutation` 검사를 `변경_완료는_현재_revision을_발행하고_저장_대상으로_표시한다` 로 옮김 |
| `lsp_actions_runtime.rs` | 13 | 12 | 1 | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 | `설치_action은…` 추가(위 `taide_lsp_install_store` 에서 옮김) |
| `lsp_lifecycle_actions_runtime.rs` | 13 | 13 |  | `crates/taide-runtime/tests/` | 0 | Tauri 소스 대조 단언만 제거 | 공용 쪽 단언은 `프로세스_시작은…` |
| `plugin_actions_runtime.rs` | 10 | 9 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `project_actions_runtime.rs` | 9 | 8 | 1 | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 | `src-tauri` 단위 검사 2건을 `그룹_멤버를_지운_recent_정리는…` 으로 옮김 |
| `project_boot_restore_runtime.rs` | 6 | 5 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `project_lifecycle_actions_runtime.rs` | 15 | 13 |  | `crates/taide-runtime/tests/` | 2 | Tauri 소스 대조 |  |
| `rust_native_phase0_ide_fixture.rs` | 3 | 3 |  | `crates/taide-runtime/tests/` | 0 | 없음 |  |
| `rust_native_phase0_persistence_fixture.rs` | 3 | 3 |  | `crates/taide-runtime/tests/` | 0 | 없음 |  |
| `search_actions_runtime.rs` | 5 | 4 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `search_runtime_boundary.rs` | 1 | 1 |  | `crates/taide-runtime/tests/` | 0 | 재수출 동일성 단언만 제거 |  |
| `session_restore.rs` | 8 | 8 |  | `crates/taide-runtime/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `settings_actions_runtime.rs` | 6 | 6 |  | `crates/taide-runtime/tests/` | 0 | 없음 |  |
| `snippet_actions_runtime.rs` | 4 | 3 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `sync_actions_runtime.rs` | 21 | 20 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 | 공용 쪽 단언은 `gist_http_포트는_공용_client와_api_프로필을_쓴다` |
| `system_notification_actions_runtime.rs` | 10 | 9 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `task_actions_runtime.rs` | 4 | 3 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `task_supervisor.rs` | 22 | 10 |  | `crates/taide-runtime/tests/` | 12 | Tauri 소스 대조 11, 원격 1(`원격_서버_중복_시작은_기존_핸들을_유지한다`) | `앱_조립은…` 은 공용 쪽 단언만 `종료_drain은_작업_설치_프로세스_터미널_순서로_기다린_뒤_완료를_알린다` 로 남김 |
| `terminal_actions_runtime.rs` | 10 | 8 |  | `crates/taide-runtime/tests/` | 2 | Tauri 소스 대조 |  |
| `terminal_spawn_application_runtime.rs` | 7 | 6 | 1 | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 | `taide_terminal_store` 의 공용 쪽 순서 단언을 `pty_spawn은_환경_수집_뒤_guard를_등록과_이벤트까지_유지한다` 로 옮김 |
| `tree_actions_runtime.rs` | 5 | 4 |  | `crates/taide-runtime/tests/` | 1 | Tauri 소스 대조 |  |
| `tree_store_runtime_boundary.rs` | 1 | 1 |  | `crates/taide-runtime/tests/` | 0 | 재수출 동일성 단언만 제거 |  |
| `user-bug-regressions.rs` | 8 | 8 |  | `crates/taide-runtime/tests/` | 0 | 재수출 경로·타입 대입만 바꿈 |  |
| `taide_search_extraction.rs` | 1 | 1 |  | `crates/taide-search/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_settings_extraction.rs` | 1 | 1 |  | `crates/taide-settings/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_snippet_extraction.rs` | 1 | 1 |  | `crates/taide-snippet/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_sync_extraction.rs` | 1 | 1 |  | `crates/taide-sync/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_system_extraction.rs` | 1 | 1 |  | `crates/taide-system/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_task_extraction.rs` | 1 | 1 |  | `crates/taide-task/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_terminal_command_clock_extraction.rs` | 5 | 5 |  | `crates/taide-terminal/tests/` | 0 | 없음 |  |
| `taide_terminal_runtime_extraction.rs` | 1 | 1 |  | `crates/taide-terminal/tests/` | 0 | 없음 |  |
| `taide_terminal_service_extraction.rs` | 1 | 0 |  | `crates/taide-terminal/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-terminal/src/service.rs` 단위 검사 |
| `taide_terminal_session_metadata_extraction.rs` | 2 | 2 |  | `crates/taide-terminal/tests/` | 0 | 없음 |  |
| `taide_terminal_session_output_extraction.rs` | 6 | 6 |  | `crates/taide-terminal/tests/` | 0 | 없음 |  |
| `taide_terminal_store_extraction.rs` | 3 | 2 |  | `crates/taide-terminal/tests/` | 1 | Tauri 소스 대조 1 | 공용 쪽 순서 단언은 `terminal_spawn_application_runtime.rs::pty_spawn은_환경_수집_뒤_guard를_등록과_이벤트까지_유지한다` |
| `taide_theme_extraction.rs` | 1 | 0 |  | `crates/taide-theme/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-theme/src/service.rs` 단위 검사 |
| `taide_tree_extraction.rs` | 1 | 1 |  | `crates/taide-tree/tests/` | 0 | 재수출 동일성 단언만 제거 | 동작 단언은 이름을 바꿔 남김 |
| `taide_vsix_extraction.rs` | 1 | 0 |  | `crates/taide-vsix/tests/` | 1 | 재수출 동일성(전부) | `crates/taide-vsix/src/service.rs` 단위 검사, 상한 값은 `taide_model_vsix_window.rs` |
| `taide_window_service_extraction.rs` | 1 | 1 |  | `crates/taide-window/tests/` | 0 | 재수출 동일성 단언만 제거 | 남긴 단언은 `taide_model_vsix_window.rs` 에 있던 보조 창 라벨 접두사(상수가 `taide-window` 에 있어 옮김) |
| 합계 | 403 | 344 | 6 | | 59 | | |

### 3.1 fixture

- `fixtures/rust-native/persistence-v1.json`, `ide-mcp-wire-v1.json` 과 그 검사 6건은 v0.3.0 데이터 호환을 지키는 것이라 그대로 남겼습니다(`crates/taide-runtime/tests/fixtures/rust-native/`). README 는 남은 두 fixture 만 설명하도록 고쳤습니다.
- `ipc-contract-manifest.json`(Tauri IPC 목록), `remote-wire-session-v1.json`(원격), `ts-view-components-v1.json`(TS 화면 목록)은 읽는 검사가 없어져 빈 파일로 만들고 삭제를 요청합니다. `crates/`·`native/`·`scripts/`·`.github/` 에 참조가 없습니다.
- 새 fixture `crates/taide-model/tests/fixtures/settings-fields-v0.3.0.json`: 원본 `src/shared/api/bindings.ts` 의 `Settings` 타입 필드 81개입니다. `git show 326d5a35:src/shared/api/bindings.ts` 에서 원래 검사와 같은 규칙(`export type Settings = {` 부터 첫 `};` 까지의 필드 이름)으로 뽑았고, 기준 커밋 `4e1b6c59` 의 같은 파일에서 뽑은 81개와 차이가 0 입니다. `remoteAccessEnabled`·`remotePasswordOnlyLogin`·`remoteAllowedHosts` 가 들어 있어, 설정 형식에서 빠지면 이 검사가 실패합니다.

## 4. 옮기지 않고 지운 검사 파일

| 원래 파일(`src-tauri/tests/`) | 검사 수 | 옮겨 쓴 수 | 지운 수 | 이유 | 대신하는 검사 |
| --- | --- | --- | --- | --- | --- |
| `blocking_adapter_ownership.rs` | 1 | 0 | 1 | Tauri 소스 대조, 글꼴 | |
| `capability_symmetry.rs` | 4 | 0 | 4 | Tauri 어댑터(`src-tauri/src/domain/*/capability.rs` 등록 구조) | native 는 등록표 없이 `native/taide-native-app/src/projects.rs` 가 직접 조립합니다 |
| `domain_boundaries.rs` | 3 | 0 | 3 | Tauri 소스 대조(`src-tauri/src/domain` 참조 규칙) | crate 의존 방향은 Cargo 가 막습니다 |
| `platform_asset_protocol.rs` | 2 | 0 | 2 | Tauri 어댑터 | `web_resource는_source_root_cli_range_큰_media와_owner_종료를_검사한다` |
| `platform_event_sink.rs` | 29 | 1 | 28 | Tauri 소스 대조 14, 검사 안의 기록용 sink 만 확인하던 것 14(원격 1 포함) | `finish_mutation` 1건을 `layout_service_runtime.rs::변경_완료는_현재_revision을_발행하고_저장_대상으로_표시한다` 로 옮김. 발행 순서는 `crates/taide-runtime/tests` 의 settings·sync·project·terminal·lsp·ide·git 동작 검사가 덮습니다 |
| `platform_navigation_guard.rs` | 2 | 0 | 2 | Tauri 어댑터(웹뷰 이동 정책) | |
| `platform_services_runtime.rs` | 4 | 0 | 4 | Tauri 어댑터, 소스 대조 | `알림은_설정_snapshot_뒤_focus를_확인하고_마스킹한_문자열만_전달한다`, `외부_url은_기존_gate_검증과_트림_뒤에만_포트에_전달된다`, `앱_서비스와_기존_상태_복제본은_같은_인스턴스를_공유한다` |
| `platform_window_registry.rs` | 2 | 0 | 2 | 재수출 동일성, Tauri 소스 대조 | `crates/taide-runtime/src/window_registry.rs` 단위 검사 |
| `rust_native_phase0_contract.rs` | 7 | 1 | 6 | Tauri 소스 대조 5(manifest 경로, IPC 등록 목록 2, 이벤트 목록, 바인딩 해시), 원격 1 | `apperror_wire_code_집합이_manifest와_양방향_일치한다` 는 공용 crate `taide-model` 의 검사라 `taide_model_extraction.rs::에러_code는_여섯_변형의_이름으로_직렬화되고_같은_변형으로_다시_읽힌다` 로 옮김(9절) |
| `rust_native_phase0_ts_view_census.rs` | 1 | 0 | 1 | TS 소스 목록 대조 | |
| `taide_font_extraction.rs` | 1 | 0 | 1 | 글꼴(`taide-font` 는 이 제거로 쓰는 곳이 없어짐) | |
| `remote_actions_runtime.rs` | 8 | 0 | 8 | 원격 | |
| `remote_dispatch_limiter_runtime.rs` | 1 | 0 | 1 | 원격 | |
| `remote_product_router_ttl.rs` | 0(`harness = false`) | 0 | 0 | 원격 | |
| `rust_native_phase0_remote_fixture.rs` | 3 | 0 | 3 | 원격 | |
| `taide_model_remote.rs` | 2 | 0 | 2 | 원격 | 저장 필드는 3.1절 fixture |
| `taide_remote_login_page_extraction.rs` | 1 | 0 | 1 | 원격 | |
| `taide_remote_owner_policy_extraction.rs` | 2 | 0 | 2 | 원격 | |
| `taide_remote_protocol_extraction.rs` | 2 | 0 | 2 | 원격 | |
| `taide_remote_service_extraction.rs` | 1 | 0 | 1 | 원격 | |
| `taide_remote_settings_policy_extraction.rs` | 2 | 0 | 2 | 원격 | 동기화 쪽 보호 필드는 `동기화_패치는_기기별_설정을_빼고_깨진_payload를_거절한다` |
| 합계 | 78 | 2 | 76 | | |

## 5. `src-tauri/src` 단위 검사 188건

| 원래 파일(`src-tauri/src/`) | 검사 수 | 옮겨 쓴 수 | 지운 수 | 이유 | 새 위치·대신하는 검사 |
| --- | --- | --- | --- | --- | --- |
| `events.rs` | 11 | 0 | 11 | Tauri 어댑터(이벤트 wire) | native 는 `AppEvent` 를 프로세스 안에서 넘깁니다. `FlushScope` wire 는 `flush_scope는_기존_외부_태그_wire를_변경하지_않는다` |
| `lib.rs` | 22 | 0 | 22 | Tauri 소스 대조(조립·바인딩 생성·이벤트 목록) | 종료 drain `직접_종료는_감독_작업_설치_ai_owner의_완료를_모두_기다린다`, 주기 저장 `crates/taide-runtime/tests/periodic_layout_flush.rs`, 탭 닫기 뒤처리 `production_layout_actions는_파일_preview_diff_pending과_같은_hub의_pty_close를_연결한다`, 보조 창 닫힘 `실제_app_보조_창_닫힘은_debounce_전에_그_창_문서만_mirror하고_메인_창_문서는_기다린다`·`실제_app_보조_창_닫기의_탭_복귀는_host_제출이_실패하면_다시_보낸다`, 프로젝트 기능 검출 `실제_project_open_restore_file_tab_전체_tree와_exit가_같은_소유권을_쓴다` |
| `domain/agent/commands.rs` | 6 | 3 | 3 | 이미 공용 검사 있음 | hook 파일 3건을 `crates/taide-agent/tests/hook_files.rs` 로 옮김. pid 조회 3건은 `자기_pid_batch조회_빈probe와_비agent_cache는_원본동작을_유지한다`, `미해결_pid만_정렬_중복제거하고_없음도_캐시한다` |
| `domain/git/commands.rs` | 2 | 0 | 2 | Tauri·TS 소스 대조 | `status는_루트_오류보다_먼저_구독_port를_호출한다` |
| `domain/git/watch.rs` | 9 | 9건의 경우를 2건으로 | 0 | | `native/taide-native-app/tests/projects.rs` 의 `git_변경은_index와_head와_refs만_무효화하고_가장_안쪽_git_폴더를_기준으로_나눈다`(경로 하나씩 분류하는 8건)와 `한_틱의_git_변경_목록에서_status와_refs_무효화가_함께_모인다`(변경 목록을 합치는 1건). native 는 같은 규칙을 `projects::git_invalidation` 에 따로 구현했고, 이전에는 합쳐진 한 경우만 검사했습니다. 원본 경로와의 대응은 9절 |
| `domain/ide/server.rs` | 4 | 0 | 4 | 이미 native 검사 있음 | `native_ide_server는_실제_인증_mcp_rpc_notify와_pending_종료_lockfile을_보존한다`, 없는 파일은 `사라진_파일_탭은_로케일_not_found_로_거절된다` |
| `domain/lsp/commands.rs` | 12 | 0 | 12 | 이미 공용·native 검사 있음 | `재시작상한_정지epoch_없는session과_stderr_masking은_원본정책을_유지한다`, `lsp_워크스페이스_알림은_기존_uri와_json_형식을_유지한다`, `같은_프로젝트_서버_owner만_세션을_재사용하고_종료_중이면_제외한다`, `부분_root_해제와_중복_참조는_구독을_유지하고_최종_해제만_정지한다`, `rootless_stop은_전체_해제하며_closed_tasks의_기존_session은_변경하지_않는다`, `lsp_구독자는_owner별_교체와_명시_제거를_유지한다`, `lsp_전송_실패는_해당_owner만_제거한다` |
| `domain/project/capability.rs` | 6 | 0 | 6 | Tauri 어댑터(등록표) | `hooks_enabled_프로젝트는_거절없이_열리고_guard밖_reconcile을_기다리지_않는다` |
| `domain/project/commands.rs` | 11 | 2건을 1건으로 | 9 | Tauri 소스 대조, 이미 공용 검사 있음 | 최근 기록 정리 이벤트 2건을 `project_actions_runtime.rs::그룹_멤버를_지운_recent_정리는_그룹_이벤트와_초안_때문에_남긴_수를_발행한다` 로 옮김(소스 대조를 동작 검사로 바꿈). 나머지는 `project_lifecycle_actions_runtime.rs` 와 `선택은_active_session_drift_순서와_missing_제외를_유지한다` |
| `domain/settings/types.rs` | 1 | 1 | 0 | | `taide_model_settings.rs::설정_필드_집합은_v0_3_0이_저장한_필드와_같다`(3.1절) |
| `domain/sync/commands.rs` | 12 | 12 | 0 | | `crates/taide-runtime/tests/sync_decisions.rs` |
| `domain/terminal/commands.rs` | 8 | 0 | 8 | 이미 공용 검사 6, Tauri `Channel` 2 | `crates/taide-terminal/tests/path_policy.rs`, `link는_열린_root_안의_canonical_path만_반환하고_거절_사유를_노출하지_않는다` |
| `domain/window/menu.rs` | 7 | 0 | 7 | 이미 native 검사 있음 | `메뉴_id는_각자의_행동으로_해석된다`, `최근_항목은_상한까지_원래_순서로_남고_표시_라벨과_폴더_누락을_따른다` |
| `platform/asset_protocol.rs` | 10 | 0 | 10 | Tauri 어댑터 | `web_http는_실제_status_header_range_ticket_owner와_server_종료를_검사한다`, `web_range는_closed_open_suffix_unsatisfiable와_overflow를_구분한다`, `crates/taide-infra/src/range_file.rs` 단위 검사 |
| `platform/navigation_guard.rs` | 5 | 0 | 5 | Tauri 어댑터(웹뷰 이동 정책) | |
| `domain/remote/commands.rs` | 2 | 0 | 2 | 원격 | |
| `domain/remote/server.rs` | 14 | 0 | 14 | 원격 | |
| `domain/remote/serving.rs` | 3 | 0 | 3 | 원격 | |
| `domain/remote/ws.rs` | 6 | 0 | 6 | 원격 | |
| `remote_gateway.rs` | 37 | 0 | 37 | 원격 | |
| 합계 | 188 | 27건의 내용을 19건으로 | 161 | | |

옮겨 쓴 19건은 `hook_files.rs` 3, `sync_decisions.rs` 12, `taide_model_settings.rs` 1, `project_actions_runtime.rs` 1, native `tests/projects.rs` 2 입니다.

## 6. 검증

cargo 는 모두 `--locked --offline --target-dir /Users/woka/personal-repo/TAIDE-lanes/targets/remove-tauri-code` 로 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --all --manifest-path Cargo.toml -- --check` | 통과 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo clippy --workspace --exclude taide-runtime --exclude taide-theme --all-targets -- -D warnings` | 통과 |
| `cargo clippy -p taide-runtime --lib --test …(40개) -- -D warnings` | 통과 |
| `cargo clippy -p taide-theme --lib -- -D warnings` | 통과 |
| `cargo test --workspace --exclude taide-runtime --exclude taide-theme --no-fail-fast -- --skip …` | 1718 통과, 실패 0 |
| `cargo test -p taide-runtime --lib --test …(40개) --no-fail-fast -- --skip …` | 443 통과, 실패 0 |
| `cargo test --manifest-path native/taide-native-app/Cargo.toml --test projects -- git_변경은 --test-threads=2` | 1 통과 |
| `cargo check --workspace --all-targets --keep-going` | 종료 코드 101. 아래 11개 target 만 실패 |

- 컴파일되지 않는 target 은 `taide-theme` 의 lib test 와 `taide-runtime` 의 `agent_hook_reconcile`·`agent_hook_server`·`agent_hook_payload`·`agent_hook_action_owner`·`agent_probe`·`agent_poll`·`layout_window_actions`·`periodic_layout_flush`·`project_build`·`task_supervisor_blocking` 입니다. 모두 지워진 `src/`·`src-tauri/` 를 `include_str!` 로 읽는 것이고 다음 묶음의 대상입니다. 이 target 의 검사와 `taide-theme` 단위 검사는 실행하지 못했습니다.
- 휴지통 검사 4개는 지시대로 `--skip` 했습니다. 지금 코드에서는 넷 다 `DirectoryTrash`(임시 디렉터리)를 쓰므로 사용자 휴지통을 건드리지 않지만, 실행하지 않았습니다. 옮긴 파일의 `user-bug-regressions.rs::링크_개명과_삭제는_원본을_보존한다` 는 컴파일까지만 확인했습니다.
- 앱 lib 검사와 UI crate 검사는 이 묶음에서 바꾼 것이 없어 실행하지 않았습니다.

### 6.1 manifest 와 lockfile

- 더한 dev-dependencies: `taide-agent`(`uuid`), `taide-search`(`serde_json`), `taide-runtime`(`futures-util`, `git2`, `taide-infra` 의 `test-support`, `zip`). 버전과 feature 는 `src-tauri/Cargo.toml` 의 것과 같습니다.
- 루트 `Cargo.lock`: 패키지 649개에서 321개로 줄었습니다. 이름과 버전을 짝지어 비교해 추가된 패키지 0, 버전 변경 0 입니다. native lock 은 바뀌지 않았습니다(`--locked` 로 빌드 통과).

## 7. 남은 범위

- 다음 묶음: 6절의 11개 target(`include_str!` 23곳 중 `crates/` 20곳)과 `native/taide-native-ui` 의 3곳.
- `taide_model_extraction.rs` 의 허용 의존 목록에 `specta` 와 `taide-remote-wire` 가 남아 있습니다. 두 의존을 없앨 때 목록에서도 빼야 합니다.
- `taide_model_file_tree_font.rs` 의 `FontFamily` 검사는 타입이 남아 있어 남겼습니다. 타입을 없애면 함께 지웁니다.
- 삭제 요청(빈 파일, 메인이 `git rm`):
    - `crates/taide-ai/tests/taide_ai_extraction.rs`
    - `crates/taide-app/tests/taide_app_extraction.rs`
    - `crates/taide-file/tests/taide_file_extraction.rs`
    - `crates/taide-git/tests/taide_git_service_extraction.rs`
    - `crates/taide-ide/tests/taide_ide_service_extraction.rs`
    - `crates/taide-layout/tests/taide_layout_service_extraction.rs`
    - `crates/taide-locale/tests/taide_locale_extraction.rs`
    - `crates/taide-lsp/tests/taide_lsp_service_extraction.rs`
    - `crates/taide-terminal/tests/taide_terminal_service_extraction.rs`
    - `crates/taide-theme/tests/taide_theme_extraction.rs`
    - `crates/taide-vsix/tests/taide_vsix_extraction.rs`
    - `crates/taide-runtime/tests/fixtures/rust-native/ipc-contract-manifest.json`
    - `crates/taide-runtime/tests/fixtures/rust-native/remote-wire-session-v1.json`
    - `crates/taide-runtime/tests/fixtures/rust-native/ts-view-components-v1.json`

## 8. 기능표

`2026-10-09-native-function-matrix.md` 의 근거 칸에는 `src-tauri/tests` 나 `crates/*/tests` 의 검사 파일 경로가 없어 고치지 않았습니다.

## 9. 수정(리뷰 반영, 2026-12-22)

리뷰에서 과대 판정으로 지적한 두 행은 실제 코드와 대조한 결과 모두 지적이 맞았습니다. 빠진 검사를 채우고 4절·5절의 표와 합계를 고쳤습니다. 제품 코드는 바꾸지 않았습니다.

### 9.1 `rust_native_phase0_contract.rs` 의 오류 code 검사

- 원본 `apperror_wire_code_집합이_manifest와_양방향_일치한다` 는 `crates/taide-model/src/error.rs` 의 `AppError` 변형 이름을 manifest 의 `errorWireCodes`(`Io`, `NotFound`, `InvalidArgument`, `Forbidden`, `Internal`, `Localized`)와 비교했습니다. Tauri 소스는 읽지 않으므로 끝난 검사가 아니었습니다.
- 대신한다고 적었던 `아이디와_에러_wire_형태가_유지된다` 는 `Forbidden` 과 `Localized` 만 단언합니다.
- `taide_model_extraction.rs` 에 `에러_code는_여섯_변형의_이름으로_직렬화되고_같은_변형으로_다시_읽힌다` 를 더했습니다. 여섯 변형을 실제로 직렬화해 `code` 를 단언하고, 다시 읽은 값이 같은 변형이고 같은 JSON 인지 봅니다. 기대 code 를 정하는 `match` 에 `_` 가지가 없어, 변형을 더하거나 이름을 바꾸면 컴파일이 실패합니다.

### 9.2 `domain/git/watch.rs` 의 경로 대응

| 원본 검사의 경로 | 기대 | native 검사의 경로 | 이번에 더함 |
| --- | --- | --- | --- |
| `.git/index` | status | `.git/index` | |
| `.git/HEAD` | refs | `.git/HEAD` | |
| `.git/refs/heads/main` | refs | `.git/refs/heads/main` | |
| `.git/refs/remotes/origin/main` | refs | `.git/refs/remotes/origin/main` | O |
| `.git/objects/ab/cd1234` | 무시 | `.git/objects/ab/index` | |
| `.git/objects/pack/pack-abc.idx` | 무시 | `.git/objects/pack/pack-abc.idx` | O |
| `.git/logs/HEAD` | 무시 | `.git/logs/HEAD` | O |
| `.git/COMMIT_EDITMSG` | 무시 | `.git/COMMIT_EDITMSG` | |
| `src/main.rs` | 무시 | `src/index` | |
| `.git` | 무시 | `.git` | |
| `.git/nested-repo/.git/refs/heads/main` | refs | `.git/nested-repo/.git/refs/heads/main` | O |
| 변경 두 개를 한 틱에 합침(`index`+`objects`, `refs`) | 앞의 하나만이면 status, 둘 다면 status 와 refs | `한_틱의_git_변경_목록에서_status와_refs_무효화가_함께_모인다` | O |

변경 목록이 비면 둘 다 무효화하지 않는다는 원본 단언은 기존 `파일_이벤트는_중복과_self_echo를_합치고_포화는_rescan으로_보존한다` 에 있습니다.

### 9.3 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --manifest-path Cargo.toml -p taide-model --test taide_model_extraction`, `Io` 의 이름을 `IoError` 로 잠시 바꾼 상태 | 새 검사만 실패(5 통과, 1 실패) |
| 같은 명령, 되돌린 뒤 | 6 통과 |
| `cargo test --manifest-path native/taide-native-app/Cargo.toml --test projects -- git_ --test-threads=2`, `git_invalidation` 의 `["HEAD"]` 를 `[.., "HEAD"]` 로 잠시 바꾼 상태 | `.git/logs/HEAD` 에서 실패(2 통과, 1 실패) |
| `cargo test --manifest-path native/taide-native-app/Cargo.toml --test projects -- --test-threads=2`, 되돌린 뒤 | 6 통과 |
| `cargo clippy -p taide-model --all-targets -- -D warnings` | 통과 |
| 앱 `cargo clippy --test projects -- -D warnings` | 통과 |
| `cargo fmt --all --manifest-path Cargo.toml -- --check`, 앱 `cargo fmt -- --check` | 통과 |

- 잠시 바꾼 `error.rs` 와 `projects.rs` 는 바꾸기 전 내용과 같음을 확인했습니다.
- workspace 전체 검사와 앱 lib 검사는 다시 실행하지 않았습니다. 이번 수정은 검사 파일 두 개에 한정됩니다. 공용 crate 검사는 1건, 앱 통합 검사는 1건 늘었습니다.
- manifest 와 lockfile 은 바꾸지 않았습니다.
