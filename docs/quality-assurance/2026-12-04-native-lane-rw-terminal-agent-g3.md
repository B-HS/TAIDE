# rw-terminal-agent G3: 에이전트·IDE·작업

- 날짜: 2026-12-04
- lane: rw-terminal-agent
- 대상 ID: `remote-web-G3`
- 사양: `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 G3 행
- 선행: G1 `df089bdc`, B2 `89913200`, G2A `8b17fd20`, G2 `12f55a74`
- QA 묶음키: `g3`

## 1. 범위와 판정

G3의 요구는 에이전트 배지, 프로젝트 범위 hook, `detect_tasks`, `ide_*` 7종과 `ide:*` 이벤트입니다.

- 완료: `agent:state-changed`와 터미널 4종·`ide:*` 이벤트를 domain `State`에 반영, `agent_list`로 초기 배지 상태 조회, `agent_hooks_status`(프로젝트 범위) 연결, `detect_tasks` 호출, `ide_*` 7종 명령 메서드와 `ide_get_status` 초기 조회. 셸의 기존 에이전트 배지 경로(`TerminalAgentSurfaces::project_agents`)와 상태바 라벨을 remote 상태에 연결했습니다.
- 남음: hook 설치/해제·task runner·IDE selection/diagnostics를 실제 UI 조작에서 호출하는 연결, `ide_resolve_diff`/`ide_resolve_save`의 화면 흐름, 브라우저 실기. 따라서 이 행은 **partial**입니다.

## 2. 원본 근거

- 에이전트 배지: 원본은 `agent:state-changed`의 `DetectedAgent[]`를 프로젝트·터미널 탭 아이콘과 상태바에 그립니다. native 셸은 `TerminalAgentSurfaces::project_agents`로 같은 배지를 그립니다(`native/taide-native-ui/src/shell.rs` 1468·2339행).
- hook: `agent_hooks_status`·`agent_hooks_install`·`agent_hooks_uninstall`은 `{projectId, agentName}`을 받습니다(`native/taide-native-app/src/remote-agents.rs` 135~170행). CLI 설치·해제, 사용자 범위 hook, `agent_pending_external_opens`는 원본도 원격에서 막습니다(사양 1.4·1.6절).
- 작업 감지: `detect_tasks`는 `{projectId}`를 받아 `Vec<Task>`를 돌려줍니다(`native/taide-native-app/src/remote-utilities.rs` 139~146행).
- IDE: `ide_get_status`, `ide_set_selection {input}`, `ide_clear_selection {owner}`, `ide_publish_diagnostics {projectId, items}`, `ide_resolve_diff {requestId, outcome, content}`, `ide_resolve_save {requestId, saved}`, `ide_notify_at_mention {path, lineStart, lineEnd}`입니다(`native/taide-native-app/src/remote-ide.rs` 40~75행).
- 이벤트: `agent:state-changed`, `terminal:spawned`·`exited`·`cwd-changed`·`command-finished`, `ide:status-changed`·`diff-requested`·`save-requested`·`close-tab-requested`(`native/taide-native-app/src/event-relay.rs` 120~195행).

## 3. 구현

### 3.1 domain State

`native/taide-remote-web/src/remote-domains/terminal_agent.rs`에 추가했습니다.

- `agents: HashMap<ProjectId, Vec<DetectedAgent>>`: `agent:state-changed`와 `agent_list` 응답을 저장합니다.
- `tasks: HashMap<ProjectId, Vec<Task>>`: `detect_tasks` 응답을 저장합니다.
- `hooks: HashMap<(ProjectId, String), AgentHooksStatus>`: 프로젝트 범위 hook 상태입니다.
- `ide_status: Option<IdeStatus>`, `ide_events`, `terminal_events`: `ide:*`·`terminal:*` 이벤트를 최근 16개까지 보관합니다.
- `Pending`에 `Agents`·`Tasks`·`Hooks`·`IdeStatus`를 더해 응답 seq를 추적합니다.
- `agent_list` 응답 뒤 감지된 에이전트마다 `agent_hooks_status`를 보냅니다(프로젝트 범위).
- `refresh_agents`, `detect_tasks`, `hooks_status`, `install_hooks`, `uninstall_hooks`, `ide_get_status`, `set_selection`, `clear_selection`, `publish_diagnostics`, `resolve_diff`, `resolve_save`, `notify_at_mention` 메서드를 추가했습니다. 인자는 서버 라우터와 같습니다.
- `event`가 `agent:state-changed`와 `ide:*`·`terminal:*` 이벤트를 반영합니다.

### 3.2 배지와 상태바

- `RemoteActions`에 `project_agents` 기본 메서드를 더하고 `BrowserEditor`가 `terminals.agents(project)`를 돌려줍니다.
- `TerminalAgentSurfaces for RemoteSurfaces`가 그 값을 위임하므로 셸의 프로젝트 레일 배지와 터미널 탭 에이전트 아이콘이 remote 상태로 그려집니다(`shell.rs` 2339~2359행 경로).
- `ShellSurfaces::status_bar`가 focused project의 `top_priority_agent` 라벨을 그립니다. 색 배지가 아니라 텍스트 라벨인 것은 최소 경로이며, 원본 배지 색은 후속입니다.

### 3.3 연결 시 초기 조회

`BrowserEditor::poll`의 `Connected`에서 현재 프로젝트마다 `agent_list`와 `detect_tasks`를 보내고 `ide_get_status`를 한 번 보냅니다. `Event` 프레임은 `terminals.event`로 전달합니다.

### 3.4 원본이 막는 항목

CLI 설치·해제, 사용자 범위 hook, `agent_pending_external_opens`는 호출하지 않습니다. `agent_hooks_install`/`uninstall`은 프로젝트 범위 인자만 가진 메서드로 두고, 실제 호출 UI는 설정 lane(H1)에 맡깁니다.

## 4. 검증

| 검사 | 명령(요약) | 결과 |
| --- | --- | --- |
| remote-web host 전체 | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> -- --test-threads=1` | exit 0, 71 passed / 0 failed(G2 68 + 새 3) |
| remote-web wasm32 | `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| browser-probe | `cargo check --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| UI lib | `cargo test --manifest-path native/taide-native-ui/Cargo.toml --lib --features native-host,inspection --locked --offline --target-dir <T> -- --test-threads=2` | exit 0, 390 passed |
| 앱 터미널 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <T> -- terminal --test-threads=2 --skip <휴지통 3건>` | exit 0, 82 passed |
| fmt | `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |

새 host 검사 3건: `ide_명령은_원본_인자_모양으로_보낸다`(7종 인자), `agent_state_changed_이벤트는_프로젝트_배지로_반영된다`, `detect_tasks와_hook은_project_id와_agent_name으로_호출한다`.

lock 변화는 없습니다. 이번 실행은 `Cargo.toml`을 바꾸지 않았습니다.

## 5. 원본과 다르게 둔 점

1. 상태바 에이전트 표시는 색 배지가 아니라 `agent.status.*` 로케일 라벨입니다. 탭 아이콘·프로젝트 레일 배지는 셸의 기존 색 배지 경로를 그대로 씁니다.
2. `ide_set_selection`·`ide_clear_selection`은 서버가 remote owner를 무시하므로(desktop 전용 정책) 실제 호출 UI를 아직 연결하지 않았습니다.
3. `ide_resolve_diff`/`ide_resolve_save`는 메서드만 있고, `ide:diff-requested`·`ide:save-requested`를 화면 diff/save로 잇는 흐름은 후속입니다.
4. hook 설치/해제와 `detect_tasks` 결과를 쓰는 task runner 화면은 설정/commands-ui lane과 후속입니다.

## 6. 사용자 실기 항목

1. 실제 에이전트가 작업을 시작하면 탭 아이콘·프로젝트 레일·상태바 라벨이 바뀐다.
2. 원격에서 프로젝트 범위 hook 상태가 보이고, 설치/해제가 설정 화면에서 동작한다.
3. `detect_tasks` 결과가 task runner에 보인다.
4. 에이전트의 diff/save 요청이 원격 편집기에서 열리고 resolve된다.

## 7. 테스트 부채와 남은 위험

1. 이벤트는 typed 구조가 아니라 `(name, Value)` 링버퍼로 보관합니다. 화면 소비가 생기면 typed로 좁혀야 합니다.
2. `agent_hooks_status`는 `agent_list` 응답마다 에이전트 수만큼 호출합니다. 에이전트가 많은 프로젝트의 호출량은 후속에서 조정합니다.
3. 상태바 라벨은 색·아이콘 배지가 아닙니다.
4. 브라우저 실기(에이전트 이벤트, IDE 요청, hook)는 실행하지 않았습니다.
