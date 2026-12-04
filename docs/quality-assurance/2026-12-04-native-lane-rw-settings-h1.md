# native lane rw-settings H1 (remote-web-H1, remote-settings-1)

- lane/worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/rw-settings` (branch `lane/rw-settings`, base `37ee3af4`)
- 대상 커밋: `56157cf5` (H1 구현·검사·포맷. 메인 확인 뒤 lane 커밋)
- 묶음: 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 H rw-settings / H1 HOSTED section
- 대상 ID: `remote-settings-1`
- 선행: B1(`remote-base-1`, `56157cf5` 이전), D9(원격 설정은 Performance만 숨김)

## 1. 완료 조건과 판정

| 항목 | 결과 |
| --- | --- |
| LSP·AI·Plugins·Sync·Remote section이 원격 데이터로 보임 | 구현, host 검사 3건. 브라우저 실기 미확인 |
| Performance는 숨김(D9) | 구현, host 검사 단언. 브라우저 실기 미확인 |
| 거부 동작은 원본처럼 오류 toast | 구현, host 검사 단언(포트→`Data::accept`→toast). 브라우저 실기 미확인 |

판정은 **partial**입니다. 자동 검사는 통과했지만 D11에 따라 브라우저 실기 항목이 남았습니다.

## 2. 원본 근거

- Performance 숨김: `src/widgets/settings-view/settings-view.tsx` 115행 `useState(isPerfEnabled() && !isRemoteMirrorRuntime())`, 143행 `if (isRemoteMirrorRuntime()) return`.
- 원격 설정 section과 명령: 사양 1.3절 settings 24개, 1.6절 settings 행. 원본 화면은 `settings-lsp-section.tsx`, `settings-ai-section.tsx`, `settings-plugins-section.tsx`, `settings-sync-section.tsx`, `settings-remote-section.tsx`입니다.
- 원본 명령 인자: `src/shared/api/bindings.ts` 370(`plugin_list`), 468~471(`lsp_detect_servers`·`lsp_install`·`lsp_install_cancel`), 816~819(`ai_token_status`·`ai_set_token`·`ai_clear_token`·`ai_list_models`), 838~884(`sync_status`·`sync_connect`·`sync_disconnect`·`sync_upload`·`sync_download`), 898~935(`remote_status`·`remote_issue_link`·`remote_revoke_sessions`·`remote_set_password`·`remote_clear_password`), 776(`settings_update`).
- 거부 표시: 원본도 `remote_issue_link` 실패에 `remote.startFailed`, `remote_set_password` 실패에 `remote.passwordSaveFailed`, LSP 설치는 `describeIpcError(error)` toast를 씁니다(`settings-remote-section.tsx` 54행, `settings-lsp-section.tsx` 26~31행). 서버 거부 오류는 `RemoteDenialPolicy`가 `Forbidden`으로 돌려줍니다(사양 1.4절).
- 원격 파일 선택: shim의 `plugin:dialog|open/save`가 `null`을 돌려주므로 플러그인 설치·VSIX 가져오기는 아무 일도 하지 않습니다(사양 1.5절 6번).

## 3. 구현

### 3.1 설정 화면 (`src/remote-domains/settings.rs`)

- `show_settings`가 `Views::show_with_host`를 호출합니다. `Host`의 HOSTED 목록(UI crate `Section::HOSTED` = LSP·AI·Plugins·Sync·Remote)이 원격 화면에도 그려집니다.
- `host()`가 `is_perf_enabled: false`를 넘겨 `Section::Performance`가 목차·본문에 붙지 않습니다(D9). 동시에 `sections_data.observe_perf_gate(false)`를 기록합니다.
- 그리기 전에 `sections_data.observe_settings(settings)`, `observe_window_focus(true)`를 기록합니다.
- `show_notice`가 `settings_sections_data::Notice`를 원본 toast로 바꿉니다. `Success`/`SuccessWith`/`Warning`/`Failure`는 `toasts.success`/`warning`/`error`, `Error`는 `toast::describe_error`(fallback 키), `SettingsFailed`는 `toasts.settings_failed`입니다.

### 3.2 원격 데이터 포트 (`Sections`)

`Sections`가 `settings_sections_data::Request`를 원격 IPC로 보내고 응답을 `Reply`로 되돌립니다.

| 요청 | 원격 명령 |
| --- | --- |
| `Fetch(LspServers)` | `lsp_detect_servers` |
| `Fetch(AiTokens)` | `ai_token_status` |
| `Fetch(AiModels(provider))` | `ai_list_models` (`{provider}`) |
| `Fetch(Plugins)` | `plugin_list` |
| `Fetch(SyncStatus)` | `sync_status` |
| `Fetch(RemoteStatus)` | `remote_status` |
| `Fetch(CliStatus)` / `Fetch(HooksStatus)` | `agent_cli_status` / `agent_hooks_status` |
| `Act(LspInstall/ cancel, AiClearToken, PluginReload/Uninstall/Install, SyncDisconnect/Upload/Download, RemoteIssueLink/Revoke/ClearPassword, UpdateSettings, CliInstall/Uninstall, Hooks, Notification*, Perf*)` | 같은 이름의 원본 명령 |
| `Act(SyncConnect/AiSetToken/RemoteSetPassword)` | 인자에 비밀 값을 넣어 `sync_connect`/`ai_set_token`/`remote_set_password` |
| `Act(CopyInstallHint)`, `Act(Vsix*)` | IPC 없이 원격 불가 오류(아래 4절) |

- 응답은 `settings_catalog::{json_payload, decode}`로 모델 타입을 디코드하고, 실패하면 `Request::failed` 또는 해당 `Reply`의 `Err`로 바꿉니다.
- `disconnected()`는 대기 요청을 `InvokeError::Closed` 오류로 완료시킵니다.

### 3.3 편집기 연결 (`src/browser-editor.rs`)

- `BrowserEditor`가 `settings_sections: Sections`를 소유합니다.
- `show_settings`가 `remote_settings::show_settings`(host 포함)를 호출하고, 그린 뒤 `flush_settings_sections`로 `take_pick()`을 소비합니다(파일 선택은 `picked(purpose, None)` = 원본 shim null과 같은 no-op). 이어서 `take_requests()`를 포트에 제출합니다.
- `poll`의 응답 처리 맨 앞에서 `settings_sections.response(seq, result)`를 확인하고, 완료된 `Reply`를 `settings_views.sections_data_mut().accept(...)`에 넣습니다. 반환된 `Notice`는 `Feedback::Sections`로 쌓여 `show_feedback`에서 toast가 됩니다.
- 연결 끊김·dispose에서 `settings_sections.disconnected()`로 대기 요청을 정리합니다.
- `apply_intent`의 `OpenSettings`/`OpenSettingsFile`은 기존처럼 Settings 탭과 `settings.json` 탭을 엽니다(H1에서 변경 없음).

## 4. 원본과 다르게 둔 점

1. **동기화 시각 표시**: `Host.format_time`이 `None`이라 저장된 RFC 3339 문자열을 그대로 보여 줍니다. 원본은 로케일 형식으로 바꿉니다.
2. **macOS/개발 빌드 행**: `is_macos: false`, `is_dev_build: false`로 Interface의 `taide` 셸 명령 안내와 개발 빌드 알림 힌트를 원격에서 숨깁니다. H1 범위 밖이며 원본의 원격 판정과 대조하지 않았습니다.
3. **클립보드**: `CopyInstallHint`(LSP 설치 명령 복사)와 원격 링크 복사는 `navigator.clipboard` 연동 없이 `Forbidden` 오류로 처리해 원본 LAN 평문 HTTP의 `common.copyFailed`와 같은 실패 toast를 냅니다. HTTPS 원격에서는 원본이 복사에 성공할 수 있습니다.
4. **파일 선택**: 플러그인 설치·VSIX 가져오기는 원본 shim처럼 대화상자를 열지 않습니다. `Vsix*` 요청이 다른 경로로 들어오면 IPC 없이 원격 불가 오류를 돌려줍니다.
5. **재연결 재조회**: 연결이 끊겼다 붙어도 설정 section 쿼리를 강제로 무효화하지 않습니다. 원본은 재연결 뒤 쿼리를 다시 읽습니다(B4 재연결 범위).
6. **LSP 설치 진행 이벤트**: `lsp:install-progress` 구독이 없습니다. 설치 시작·취소 응답으로 상태를 갱신하고, 진행률은 표시하지 않습니다.
7. **거부 toast 문구**: `Data::accept`의 기존 매핑을 그대로 씁니다. 원격 링크·비밀번호는 원본 키(`remote.startFailed`, `remote.passwordSaveFailed`), LSP·AI·Sync는 서버 오류 설명 또는 fallback 키입니다.
8. **HOSTED 밖 host 조회**: Interface의 CLI/에이전트 hook 행도 함께 그려지므로 `agent_cli_status`·`agent_hooks_status`를 매핑했습니다(H1 요구 범위 밖이지만 같은 데이터 경로).

## 5. 검증

### 5.1 새 검사 (구현과 같은 편집에서 작성)

`src/remote-domains/settings.rs`의 `#[cfg(all(test, feature = "inspection"))] mod settings_tests`:

1. `원격_설정은_hosted_다섯_section을_보이고_performance는_숨긴다` — `show_settings` 1프레임의 trace에서 `settings.lspStatus`·`settings.aiSectionTitle`·`settings.plugins`·`settings.syncSectionTitle`·`remote.title`을 확인하고 `settings.performance`가 없음을 단언.
2. `원격_설정의_거부된_동작은_원본_오류_toast를_보인다` — `LspInstall` 요청이 `lsp_install`(`{serverId}`)로 나가고, 서버 `Forbidden` 응답을 `Data::accept`→`show_notice`가 `remote command rejected` 오류 toast로 바꾸는지 단언.
3. `원격_설정의_다섯_section_조회는_원격_명령으로_나간다` — LSP·AI·Plugins·Sync·Remote 조회가 각각 `lsp_detect_servers`·`ai_token_status`·`plugin_list`·`sync_status`·`remote_status`로 나가고 해당 `Reply`로 완료되는지 단언.

### 5.2 실행 기록

기준선: B1 QA `2026-12-04-native-lane-rw-base-b1.md`의 host 57 통과.

| 명령 | 종료 코드 | 결과 |
| --- | ---: | --- |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast` | 0 | 60 통과(기존 57 + 신규 3), 실패 0 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T>` | 0 | 경고는 vendored eframe/egui-input의 기존 경고만 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>` | 0 | wasm web-entry check |
| `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | 0 | probe `--locked` check |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | 0 | 메인 커밋 뒤 재확인, diff 없음 |

`<T>` = `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-settings`.

### 5.3 실패 검사 → 통과 기록

- 새 검사는 구현과 같은 편집에서 작성해 **구현 전 red 실행 기록이 없습니다**. lane 규칙의 "실패 검사 → 구현" 순서를 지키지 못한 점을 테스트 부채로 남깁니다.
- 첫 실행에서 두 가지가 실패했습니다. (a) 화면 1프레임 테스트가 `TexturesDelta`를 비우지 않아 drop 시 panic, (b) 거부 toast 테스트가 `RemoteIssueLink`를 썼는데 `Data::accept`가 이를 `Notice::Failure("remote.startFailed")`로 매핑해 서버 문구가 아니었습니다. (a)는 `drawing.textures_delta.clear()`, (b)는 `LspInstall` 경로로 고쳐 3건 모두 통과했습니다.
- 위 실패는 구현 결함이 아니라 검사 하네스·기대값 오류였고, 구현을 바꾸지 않았습니다.

## 6. 브라우저 실기 항목 (미확인)

| # | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| 1 | 원격 Settings 탭 열기 | LSP·AI·Plugins·Sync·Remote 5개 section이 목차와 본문에 보임 | `Section::HOSTED`, `show_settings` |
| 2 | Settings 목차 훑기 | Performance 항목이 없음 | D9, `is_perf_enabled: false` |
| 3 | LSP 설치 버튼 클릭 | 서버 `Forbidden` 오류 toast | `lsp_install` 거부, `Notice::Error` |
| 4 | 원격 링크 발급 클릭 | `remote.startFailed` 오류 toast | `remote_issue_link` 거부, 원본 54행 |
| 5 | 비밀번호 저장 클릭 | `remote.passwordSaveFailed` 오류 toast | `remote_set_password` 거부 |
| 6 | Plugins 새로고침, Sync 업로드/다운로드 | 원격 허용 명령이 실제 데이터로 완료 | 사양 1.3 settings |
| 7 | 플러그인 설치/VSIX 가져오기 버튼 | 아무 일도 일어나지 않음(대화상자 null) | 사양 1.5절 6번 |
| 8 | LSP 감지·AI 토큰/모델·sync/remote 상태 | 서버 값이 화면에 표시 | 포트→IPC 매핑 |

## 7. 테스트 부채와 남은 위험

- `BrowserEditor` 경유 실제 프레임·toast는 wasm32 전용이라 host 검사로 확인하지 못했습니다. 새 검사는 UI `Views`와 `Sections` 포트 단위입니다.
- 거부 toast 단언은 `lsp_install` 한 경로만 확인했습니다. `remote_issue_link`·`remote_set_password`의 원본 키 toast는 `Data::accept` 기존 검사에 의존합니다.
- 파일 선택 no-op, `CopyInstallHint` 실패, Vsix IPC 없음 경로는 검사하지 않았습니다.
- 재연결 재조회와 LSP 설치 진행 이벤트는 구현하지 않았고 검사도 없습니다(B4·D4 범위).
- `format_time`의 저장 문자열 표시, `is_macos`/`is_dev_build` false는 원본과 대조하지 않은 임의 결정입니다.
- `browser-probe`의 `settings-probe.rs`에는 H1 항목을 추가하지 않았습니다.
- host 60건은 이 lane target에서 실행한 수이며, 메인 병합 게이트의 필터 없는 전체 실행은 메인이 확인합니다.
