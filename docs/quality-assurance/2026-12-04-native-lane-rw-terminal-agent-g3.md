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
- 완료(마무리): 터미널 탭 우클릭 메뉴에 에이전트 hook 설치/해제를 추가해 `agent_hooks_install`/`agent_hooks_uninstall`을 프로젝트 범위 인자로 보냅니다. `detect_tasks` 결과를 상태바 `task.runTask (N)` 메뉴의 작업 목록으로 표시합니다. ~~`ide:diff-requested`/`ide:save-requested`는 해당 파일 탭을 열고 배너에서 수락/거절·저장/취소를 받아 `ide_resolve_diff`/`ide_resolve_save`로 응답합니다. 저장은 열린 문서를 `file_save`로 실제 저장한 뒤 결과를 resolve합니다.~~ (2026-12-13 삭제됨: 파일 탭+배너 흐름은 원본에 없어 지웠습니다. 현재 동작은 아래 갱신 줄)
- 남은 위험: ~~나란히 보는 diff 뷰가 아니라 파일 탭+수락 배너이고,~~ (2026-12-13 삭제됨: 배너는 없고 원격 `claudeDiff` 화면도 없음, 아래 갱신 줄) `ide_publish_diagnostics`/`ide_notify_at_mention`의 원격 UI 트리거와 브라우저 실기는 남아 있습니다. `ide_set_selection`/`ide_clear_selection`은 서버가 remote owner를 무시하므로 호출하지 않습니다.
- 갱신(2026-12-13, rw-fix-terminal agent, terminal-agent-12·14): 위 "터미널 4종·`ide:*` 이벤트를 반영"과 "`agent_hooks_status` 연결"은 3b5fdeef 시점에 저장만 하고 아무도 읽지 않았습니다(`hooks`, `ide_events`·`terminal_events` 링버퍼, `agent_list` 응답마다 에이전트 수만큼 보내는 `agent_hooks_status`). 원본은 hook 상태를 설정 화면에서만 읽고, 원격 설정 영역이 그 조회를 따로 합니다. 이 상태와 조회는 지웠습니다. `terminal:exited`의 종료 화면 반영은 남았습니다. "완료(마무리)"의 diff/save 흐름도 원본과 달랐습니다. save는 배너 클릭을 기다렸고, diff는 `ideAutoOpenDiff`를 보지 않았으며, close-tab·연결 끊김 뒤에도 배너가 남았습니다. 지금은 원본 `ide-sync-provider.tsx`처럼 diff는 설정이 꺼져 있으면 rejected로 답하고 켜져 있으면 `claudeDiff` 탭을 열며, save는 사용자 조작 없이 탭 dirty·원격 버퍼 상태로 답하거나 `file_save` 뒤에 답합니다. 원격 전용 파일 탭+배너는 지웠습니다. 남은 것: 원격 `claudeDiff` 탭 화면, `ide_status`를 읽는 원격 상태바 IDE 표시. QA `2026-12-13-native-lane-rw-fix-terminal-agent.md`.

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

갱신(2026-12-13, rw-fix-terminal agent): `hooks`·`ide_events`·`terminal_events`·`Pending::Hooks`·`hooks_status`와 `agent_list` 응답 뒤 hook 조회는 지웠습니다. `ide_status`는 남았지만 읽는 원격 화면이 아직 없습니다. `event`는 `agent:state-changed`, `ide:status-changed`, `ide:diff-requested`(설정에 따라 `claudeDiff` 탭 또는 rejected), `ide:save-requested`(요청을 돌려줌), `terminal:exited`만 처리합니다.

### 3.2 배지와 상태바

- `RemoteActions`에 `project_agents` 기본 메서드를 더하고 `BrowserEditor`가 `terminals.agents(project)`를 돌려줍니다.
- `TerminalAgentSurfaces for RemoteSurfaces`가 그 값을 위임하므로 셸의 프로젝트 레일 배지와 터미널 탭 에이전트 아이콘이 remote 상태로 그려집니다(`shell.rs` 2339~2359행 경로).
- `ShellSurfaces::status_bar`가 focused project의 `top_priority_agent` 라벨을 그립니다. 색 배지가 아니라 텍스트 라벨인 것은 최소 경로이며, 원본 배지 색은 후속입니다.

### 3.3 연결 시 초기 조회

`BrowserEditor::poll`의 `Connected`에서 현재 프로젝트마다 `agent_list`와 `detect_tasks`를 보내고 `ide_get_status`를 한 번 보냅니다. `Event` 프레임은 `terminals.event`로 전달합니다.

### 3.4 원본이 막는 항목

CLI 설치·해제, 사용자 범위 hook, `agent_pending_external_opens`는 호출하지 않습니다. `agent_hooks_install`/`uninstall`은 프로젝트 범위 인자만 씁니다.

### 3.5 hook 메뉴

`ShellSurfaces::can_manage_agent_hooks`(기본 false, remote true)를 더하고, 터미널 탭 우클릭 메뉴에 감지된 에이전트가 있으면 `agent.hooksInstall`·`agent.hooksUninstall` 항목을 표시합니다. 선택하면 `ShellIntent::TerminalAgent(Intent::AgentHooks)`가 remote domain에서 `agent_hooks_install`/`agent_hooks_uninstall {projectId, agentName}`로 나갑니다. 데스크톱 셸은 이 메뉴를 표시하지 않으며(설정 HOSTED section이 담당), app의 intent arm은 no-op입니다.

### 3.6 작업 목록

`RemoteActions::project_tasks`로 remote 상태의 `detect_tasks` 결과를 셸 상태바에 전달합니다. 상태바의 `task.runTask (N)` 메뉴가 각 작업의 `label — command`를 나열합니다. 실행 명령은 원격 허용 목록에 없으므로 목록 표시만 합니다.

### 3.7 IDE diff/save

- ~~`ide:diff-requested`는 요청을 `DiffRequest`로 저장하고 `newPath` 파일 탭을 `layout_open_tab`으로 엽니다. 그 탭 위 배너의 확인/취소가 `ide_resolve_diff {requestId, outcome: saved|rejected, content}`를 보냅니다.~~ (2026-12-13 삭제됨, 아래 갱신)
- ~~`ide:save-requested`는 요청을 `SaveRequest`로 저장하고 해당 파일 탭을 엽니다. 저장 버튼은 열린 문서를 `file_save`로 저장하고 `FileEvent::SaveFinished`의 dirty 결과로 `ide_resolve_save {requestId, saved}`를 보냅니다. 취소는 `saved: false`입니다.~~ (2026-12-13 삭제됨, 아래 갱신)
- `ide_set_selection`/`ide_clear_selection`은 서버가 remote owner를 no-op 처리하므로 호출하지 않습니다.

갱신(2026-12-13, rw-fix-terminal agent): 위 두 항목의 파일 탭+배너 흐름은 원본에 없는 디자인이라 지웠습니다. `ide:diff-requested`는 `ideAutoOpenDiff`가 켜져 있으면 `layout_open_tab`에 `TabKind::ClaudeDiff { requestId, path: newPath }`(제목 `tabName`)를, 꺼져 있으면 `ide_resolve_diff {outcome: rejected, content: null}`을 보냅니다. `ide:save-requested`는 `BrowserEditor::answer_ide_save`가 layout 탭 dirty와 원격 버퍼(없음·읽기 전용·쓰기 가능)로 바로 답하거나, 버퍼를 `file_save`로 저장한 뒤 성공 여부(`dirty`가 아니라 성공 자체)로 답합니다. 연결이 끊기면 기다리던 save는 버립니다. 같은 날 리뷰 반영으로 이 판정과 저장 순서는 `remote_terminal_agent::State::answer_save`·`save_finished`로 옮겨 host 검사가 지나고, `BrowserEditor`에는 layout과 `FileViews`를 넘기는 접착 줄만 남았습니다(QA `2026-12-13-native-lane-rw-fix-terminal-agent.md` 10절).

## 4. 검증

| 검사 | 명령(요약) | 결과 |
| --- | --- | --- |
| remote-web host 전체 | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> -- --test-threads=1` | exit 0, 78 passed / 0 failed(G3 71 + 새 3) |
| remote-web wasm32 | `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| browser-probe | `cargo check --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| UI lib | `cargo test --manifest-path native/taide-native-ui/Cargo.toml --lib --features native-host,inspection --locked --offline --target-dir <T> -- --test-threads=2` | exit 0, 390 passed |
| 앱 터미널 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <T> -- terminal --test-threads=2 --skip <휴지통 3건>` | exit 0, 82 passed |
| fmt | `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |

새 host 검사 6건: `ide_명령은_원본_인자_모양으로_보낸다`(7종 인자), `agent_state_changed_이벤트는_프로젝트_배지로_반영된다`, `detect_tasks와_hook은_project_id와_agent_name으로_호출한다`, `agent_hooks_intent는_프로젝트_범위_install과_uninstall을_보낸다`, `ide_diff_request는_파일을_열고_accept와_reject가_resolve_diff로_응답한다`, `ide_save_request는_resolve_save로_응답한다`.

이 lane worktree의 remote host는 78건, UI lib은 390건입니다. 메인 병합 트리의 147+/486+와의 차이는 다른 lane 테스트가 이 worktree에 없기 때문입니다.

lock 변화는 없습니다. 이번 실행은 `Cargo.toml`을 바꾸지 않았습니다.

## 5. 원본과 다르게 둔 점

1. 상태바 에이전트 표시는 색 배지가 아니라 `agent.status.*` 로케일 라벨입니다. 탭 아이콘·프로젝트 레일 배지는 셸의 기존 색 배지 경로를 그대로 씁니다.
2. `ide_set_selection`·`ide_clear_selection`은 서버가 remote owner를 무시하므로(desktop 전용 정책) 호출하지 않습니다. `ide_publish_diagnostics`·`ide_notify_at_mention`은 메서드만 있고 원격 UI 트리거가 아직 없습니다.
3. `ide:diff-requested`는 나란히 보는 diff 뷰가 아니라 `newPath` 파일 탭과 수락/거절 배너로 보여 줍니다. `ide:save-requested`는 열린 문서를 `file_save`로 실제 저장한 뒤 결과를 resolve합니다.
4. hook 설치/해제는 터미널 탭 우클릭 메뉴에서 바로 실행하며 설정 화면의 동의 대화상자를 거치지 않습니다. `detect_tasks` 결과는 상태바 메뉴의 읽기 전용 목록입니다(원격 허용 목록에 `run_task`가 없음).

## 6. 사용자 실기 항목

1. 실제 에이전트가 작업을 시작하면 탭 아이콘·프로젝트 레일·상태바 라벨이 바뀐다.
2. 원격에서 프로젝트 범위 hook 상태가 보이고, 설치/해제가 설정 화면에서 동작한다.
3. `detect_tasks` 결과가 task runner에 보인다.
4. 에이전트의 diff/save 요청이 원격 편집기에서 열리고 resolve된다.

## 7. 테스트 부채와 남은 위험

1. `ide:diff-requested`/`ide:save-requested`는 typed 요청으로 저장하지만, `terminal:*`과 `ide:close-tab-requested`는 아직 `(name, Value)` 링버퍼입니다.
2. `agent_hooks_status`는 `agent_list` 응답마다 에이전트 수만큼 호출합니다. 에이전트가 많은 프로젝트의 호출량은 후속에서 조정합니다.
3. 상태바 라벨은 색·아이콘 배지가 아닙니다.
4. 브라우저 실기(에이전트 이벤트, IDE 요청, hook)는 실행하지 않았습니다.
5. ~~diff 화면은 파일 탭+배너이며 나란히 보는 변경 비교가 아닙니다.~~ (2026-12-13 삭제됨, 아래 갱신) 원본의 Monaco diff 화면과 같은 표시는 후속입니다.
6. hook 메뉴는 설정 화면의 동의 절차를 거치지 않습니다. 원본의 consent 흐름을 재현하려면 설정 lane과 맞춰야 합니다.
7. 이 lane worktree의 remote host 78건·UI 390건은 메인 병합 트리의 147+·486+와 다릅니다. 병합 뒤 전체 검사는 메인 몫입니다.

갱신(2026-12-13, rw-fix-terminal agent): 1·2번은 해소됐습니다(링버퍼와 에이전트별 hook 조회를 지움). 5번의 파일 탭+배너는 지웠고, 원격 `claudeDiff` 탭 화면이 없어 지금은 원격에서 diff를 볼 수 없습니다. 검사 `ide_diff_request는_파일을_열고_accept와_reject가_resolve_diff로_응답한다`·`ide_save_request는_resolve_save로_응답한다`는 새 검사 4건으로 바뀌었습니다. QA `2026-12-13-native-lane-rw-fix-terminal-agent.md`.
