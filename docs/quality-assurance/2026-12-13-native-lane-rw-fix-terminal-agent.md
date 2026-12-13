# 2026-12-13 native lane rw-fix-terminal 3/3: agent

- lane: rw-fix-terminal (worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-fix-terminal`, 브랜치 `lane/rw-fix-terminal`)
- 대상 finding: `terminal-agent-12`, `terminal-agent-13`, `terminal-agent-14`
- finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-terminal-agent.md`
- 선행 묶음: `2026-12-13-native-lane-rw-fix-terminal-input.md`, `2026-12-13-native-lane-rw-fix-terminal-session.md`(같은 worktree의 미커밋 변경을 유지하고 이어서 작업)
- 메인 채택 결정 1: IDE save·diff·close-tab 처리는 원본 TS의 원격 경로와 데스크톱 구현에 맞추고, 저장만 하고 읽지 않는 상태는 화면에 연결하거나 원본이 원격에서 쓰지 않으면 지운다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| terminal-agent-12 | fixed(원본 provider의 요청 처리 기준. 원격에는 `claudeDiff` 화면이 없어 원격 사용자는 diff를 수락·거절할 수 없음: 5절 5번, 9절 1번. save 경로의 host 근거는 10절에서 보강) | `native/taide-remote-web/src/remote-domains/terminal_agent.rs`(`Ports::auto_open_diff`, `State::event`의 diff·save 분기, `diff_requested`, `save_requested`·`wait_for_save`·`settle_saves`, `has_dirty_file_tab`, `disconnected`의 대기 save 비우기, `diff_requests`·`save_requests`·`answer_*`·`*_request_for` 삭제), `native/taide-remote-web/src/browser-editor.rs`(최소 배선: `answer_ide_save`, `collect_file_events`의 `settle_saves`, 배너·`open_ide_request`·`pending_ide_saves`·`locale_text` 삭제) | `remote_terminal_agent::tests::ide_diff_request는_원본처럼_자동_열기가_켜져_있으면_claude_diff_탭을_열고_close_tab에는_응답하지_않는다`, `remote_terminal_agent::tests::ide_diff_request는_원본처럼_자동_열기가_꺼져_있으면_탭_없이_rejected로_응답하고_설정을_모르면_보내지_않는다`, `remote_terminal_agent::tests::ide_save_request는_원본처럼_사용자_조작_없이_탭_dirty와_문서_상태로_바로_응답한다`, `remote_terminal_agent::tests::ide_save는_파일_저장_결과로_응답하고_연결이_끊기면_기다리던_요청을_버린다` |
| terminal-agent-13 | fixed | `docs/quality-assurance/2026-12-04-native-lane-rw-terminal-agent-g2.md` 1절(이번 묶음), 같은 문서 3.3절과 기능표 `remote-terminal-agent-2` 행(input 묶음이 이미 고침) | 근거 검사(input·session 묶음): `remote_terminal_agent::tests::원격_터미널은_브라우저_ctrl_c와_ime_확정을_pty로_보내고_포커스_중에만_ime_위치를_요청한다`, `remote_terminal_agent::tests::포커스된_원격_터미널은_escape_방향키_tab을_pty로_보내고_포커스를_잃지_않는다`, `remote_terminal_agent::tests::spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다` |
| terminal-agent-14 | partial | `native/taide-remote-web/src/remote-domains/terminal_agent.rs`(`hooks`·`Pending::Hooks`·`hooks_status`·`agent_list` 응답의 hook 조회, `ide_events`·`terminal_events`·`push_event`·`EVENT_RING` 삭제), G3 QA·기능표 `remote-terminal-agent-3` 행 | `remote_terminal_agent::tests::agent_list_응답은_원본처럼_배지만_갱신하고_에이전트마다_hook_상태를_조회하지_않는다` |

terminal-agent-14의 남은 것: `ide_status`(`ide_get_status` 응답·`ide:status-changed`)는 남겼고 아직 읽는 곳이 없습니다. 원본은 원격 브라우저에서도 이 값을 상태바 IDE 표시(`src/features/window/status-bar.tsx` 85-143)와 selection·diagnostics 푸시 조건(`use-editor-ide-selection.ts` 25-28, `ide-sync-provider.tsx` 138)에 씁니다. 메인 결정상 원본이 원격에서 쓰는 상태는 지우지 않고 화면에 연결해야 하는데, 원격 상태바에는 IDE 항목이 없고 데스크톱 위젯은 앱 crate `status-ide.rs`(resvg 아이콘·tooltip)에 있어 UI crate로 옮기고 `remote-surfaces.rs`의 `status_bar`와 `RemoteActions`를 바꿔야 합니다. 이 lane의 파일 범위 밖이고 데스크톱 위젯 이동이므로 이번 묶음에서는 하지 않았습니다.

### 1.1 fixed의 근거 범위

| finding | 자동 검사가 지나는 경로 | 자동 검사가 지나지 않는 경로 |
| --- | --- | --- |
| terminal-agent-12 diff | 서버 `event-relay.rs` 169-195와 같은 payload를 `AppEvent`에서 만들어 서버 frame(`{"t":"event",...}`)으로 감싸고 `taide_remote_wire::client::Client::text`로 `Delivery::Event`를 얻은 뒤 `State::event` → `Ports::invoke` 인자를 서버 DTO(`TabKind`, `IdeDiffOutcome`, `Option<PaneId>`)로 역직렬화 | `BrowserEditor::poll`의 `terminals.event` 호출(wasm 전용, `cargo check`만), 브라우저의 `BrowserWorkbench::auto_open_diff`가 읽는 설정 |
| terminal-agent-12 save | 위와 같은 save frame → `State::event`가 돌려준 `SaveRequest` → `has_dirty_file_tab`(model `ProjectLayout`, main·auxiliary tree) → `State::save_requested` → `ide_resolve_save` 서버 DTO, `wait_for_save` → `settle_saves`, `disconnected` | `BrowserEditor::answer_ide_save`의 문서 조회·`prepare_save`·`file_save` 전송과 `collect_file_events`의 `SaveFinished` → `settle_saves`(wasm 전용, `cargo check`만). 갱신(10절): 이 판정과 순서는 `State::answer_save`·`save_finished`로 옮겨 host 검사가 지나고, wasm 전용으로 남은 것은 `BrowserEditor`의 접착 두 줄입니다 |
| terminal-agent-14 | `State::refresh_agents` → `State::response`(서버가 직렬화하는 `Vec<DetectedAgent>`) | 없음 |

`BrowserEditor`는 `cfg(target_arch = "wasm32")` 모듈이라 host 검사로 `BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll` 경로를 지날 수 없습니다. 그 부분은 6절 실기 항목으로 남깁니다.

## 2. 원본·기준 근거

- 원본 원격도 같은 provider를 돌립니다. 원격은 같은 TS 화면을 브라우저에 그대로 내려 줍니다(`docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 1.1절). 브라우저의 `getWindowContext()`는 보조창 인자가 없으니 main이고(`src/shared/lib/window-context.ts` 34), main 트리는 `IdeSyncProvider`를 마운트합니다(`src/app/app.tsx` 91-119). 서버는 `ide_resolve_diff`·`ide_resolve_save`·`layout_open_tab`·`file_save`를 원격에 허용합니다(`crates/taide-remote/src/command-policy.rs` 199·218·332-333).
- 원본 `src/app/providers/ide-sync-provider.tsx`
    - diff(49-68): `ideAutoOpenDiff`가 꺼져 있으면 pending을 지우고 `resolveIdeDiff({outcome:'rejected', content:null})`, 켜져 있으면 `openTabInProject({kind:{kind:'claudeDiff', requestId, path:newPath}, title:tabName, target:null, preview:false})`.
    - save(70-129): 프로젝트의 모든 tree(`collectAllPaneTabs`, `src/shared/lib/pane-tree.ts` 168-171)에서 같은 path의 첫 file 탭을 찾고, 탭이 없거나 `dirty`가 아니면 `saved:true`, 모델이 없으면 `false`, 읽기 전용이면 `false`, 아니면 저장 → `setTabDirty(false)` → `true`, 실패면 `false`. 사용자 조작은 없습니다.
    - close-tab(131-133): `removePendingClaudeDiff(requestId)`만 합니다. 서버에 응답하지 않습니다.
- 데스크톱 native: `native/taide-native-app/src/domains/git.rs` 2491-2523(`accept_claude_diff_event`: 설정 꺼짐이면 Rejected, 켜짐이면 `TabKind::ClaudeDiff` 탭), `native/taide-native-app/src/domains/shell.rs` 1314-1362(`resolve_ide_save`, `finish_ide_saves`), `native/taide-native-app/src/domains/editor.rs` 1515·1598(저장 성공 판정은 `result.is_ok()`).
- 서버 계약: 이벤트 payload `native/taide-native-app/src/event-relay.rs` 169-195, `ide_resolve_diff {requestId, outcome, content}`·`ide_resolve_save {requestId, saved}` `native/taide-native-app/src/remote-ide.rs` 54-67, 먼저 온 응답만 받고 두 번째는 `NotFound` `crates/taide-runtime/src/ide_actions.rs` 52-91, `layout_open_tab {projectId, kind, title, target, preview}` `native/taide-native-app/src/remote-layout.rs` 99-113·`crates/taide-runtime/src/layout_actions.rs` 261-269, 같은 kind 탭은 같은 pane에서 새로 만들지 않고 활성화 `crates/taide-layout/src/service.rs` 404-414, `ClaudeDiff`는 파일 존재 검사를 하지 않음 `layout_actions.rs` 243-245.
- hook 상태: 원본은 `agentHooksStatus`를 설정 화면에서만 읽습니다(`src/widgets/settings-view/agent-hooks-project-row.tsx` 30, `agent-hooks-project-list.tsx` 69). 원격 설정 영역은 자기 경로로 이미 조회합니다(`native/taide-remote-web/src/remote-domains/settings.rs` 280·422·523). `agent_list` 응답마다 hook 상태를 조회하는 원본 코드는 없습니다.
- 터미널 이벤트: `terminal:cwd-changed`는 탭의 `cwd` 상태(`terminal-session.tsx` 371-374), `terminal:spawned`·`exited`는 세션 목록 캐시(`ipc-sync-provider.tsx` 446-478), `terminal:command-finished`는 OS 알림(`native-notification-provider.tsx` 178, 원격은 알림을 보내지 않음: 사양 1.5절 2번)에 쓰입니다. 원격에는 이 소비처가 없어 링버퍼는 읽히지 않았습니다. `terminal:exited`의 종료 화면 반영은 session 묶음 그대로 유지합니다.

## 3. 구현

### 3.1 `remote-domains/terminal_agent.rs`

- `Ports`에 `auto_open_diff() -> Option<bool>`을 더했습니다. `BrowserWorkbench`는 `shell().state().settings()`의 `ide_auto_open_diff`를 돌려줍니다.
- `State::event(ports, name, payload) -> Option<SaveRequest>`:
    - `ide:diff-requested`: `Some(true)`면 `layout_open_tab`에 `TabKind::ClaudeDiff { request_id, path: new_path }`, 제목 `tabName`, `target: null`, `preview: false`를 보냅니다. `Some(false)`면 `ide_resolve_diff {outcome: rejected, content: null}`. `None`(설정 미수신)이면 보내지 않습니다(5절 1번).
    - `ide:save-requested`: 파싱한 `SaveRequest`를 돌려줍니다. 상태에는 저장하지 않습니다.
    - `ide:close-tab-requested`, `terminal:spawned`·`cwd-changed`·`command-finished`: 처리하지 않습니다. 원격은 pending diff를 들고 있지 않으므로 close-tab으로 지울 것이 없습니다.
- `save_requested(ports, request, is_tab_dirty, document)`: 원본 70-129의 분기. 탭 dirty가 아니면 `true`, dirty인데 `IdeDocument::Missing`·`ReadOnly`면 `false`로 바로 `ide_resolve_save`, `Writable`이면 요청을 돌려줘 호출자가 저장합니다.
- `wait_for_save`·`settle_saves`: `file_save` 응답을 기다리는 요청을 path로 모았다가 응답 결과로 답합니다. `disconnected`가 이 목록을 비웁니다.
- `has_dirty_file_tab(layout, path)`: main tree, auxiliary window 순서로 첫 file 탭의 `dirty`.
- 지운 것: `IdeOpen`, `diff_requests`·`save_requests`와 `diff_request_for`·`save_request_for`·`answer_diff`·`answer_save`, `hooks`·`Pending::Hooks`·`hooks_status`와 `agent_list` 응답의 에이전트별 `agent_hooks_status`, `ide_events`·`terminal_events`·`ide_events()`·`terminal_events()`·`push_event`·`EVENT_RING`. `DiffRequest`는 쓰는 필드만 남긴 비공개 타입이 됐습니다.

### 3.2 `browser-editor.rs`(lane 파일 밖, 최소 배선)

이 lane의 파일 목록 밖이지만 원격 IDE 요청의 소비처가 여기뿐이라 고쳤습니다. 바꾼 곳은 아래 다섯 곳입니다.

1. `poll`의 이벤트 분기: `terminals.event(&mut self.workbench, ...)`가 돌려준 save 요청을 `answer_ide_save`로 넘깁니다.
2. `answer_ide_save`(새 함수): snapshot의 프로젝트 layout으로 `has_dirty_file_tab`, `files.view_for_path`로 원격 버퍼와 `metadata.read_only`를 보고 `save_requested`를 부릅니다. 저장이 필요하면 `prepare_save` → `file_save` → `files.save_sent` → `terminals.wait_for_save`, 준비·전송이 안 되면 `resolve_save(false)`. 갱신(10절): 이 본문과 3번의 `settle_saves` 분기는 `State::answer_save`·`State::save_finished`로 옮겼고, `BrowserEditor`에는 layout·`FileViews`를 넘기는 호출만 남았습니다.
3. `collect_file_events`: `SaveFinished` Ok는 `settle_saves(path, true)`, Err는 `settle_saves(path, false)`. 이전에는 Ok에서 `!dirty`를 보냈지만 원본(저장 성공 → `true`)과 데스크톱(`result.is_ok()`)에 맞췄습니다.
4. 지운 것: 파일 탭 위 수락·거절·저장 배너 `ide_banner`와 그 호출, 파일 탭을 여는 `open_ide_request`, `pending_ide_saves` 필드, 배너만 쓰던 `locale_text`.
5. 다른 lane(rw-fix-editor)이 같은 파일을 고칠 수 있어 위 범위 밖은 건드리지 않았습니다.

### 3.3 문서(terminal-agent-13·14)

- G2 QA 1절 "완료" 목록의 "화면 렌더·포커스 입력"에 갱신 줄을 달았습니다. 3b5fdeef 시점에는 Ctrl 조합·Escape·Tab 입력이 동작하지 않았고, 지금 근거는 input 묶음 검사이며, 브라우저 실기(6절)는 실행하지 않았다는 내용입니다. 3.3절과 기능표 `remote-terminal-agent-2` 행은 input 묶음이 이미 고쳤습니다.
- G3 QA 1·3·3.7·7절과 기능표 `remote-terminal-agent-3` 행에 "agent_hooks_status 연결·저장", "ide:*·terminal:* 이벤트 반영", "파일 탭+배너" 표현이 실제 코드와 달랐다는 점과 지금 상태를 덧붙였습니다.

## 4. 실패 검사 → 통과 기록

구현 전 단계: 새 검사를 쓰고 `State::event`에 ports 인자만 더한 상태(diff는 기존처럼 목록에만 넣고, save는 목록에 넣은 뒤 요청을 돌려줌, `save_requested`·`wait_for_save`는 기존처럼 목록에 넣기만 함, `disconnected`는 기존 그대로)에서 실행했습니다.

명령: `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --locked --offline --target-dir <lane target> --lib remote_terminal_agent`

```
test result: FAILED. 28 passed; 5 failed; 0 ignored; 0 measured; 66 filtered out
ide_diff_request는_원본처럼_자동_열기가_꺼져_있으면_..._보내지_않는다
  left: []  right: [ServerResolveDiff { request_id: "diff-2", outcome: Rejected, content: None }]
ide_save는_파일_저장_결과로_응답하고_연결이_끊기면_기다리던_요청을_버린다
  left: 2  right: 1        (끊긴 뒤에도 기다리던 save에 응답을 보냄)
agent_list_응답은_원본처럼_배지만_갱신하고_에이전트마다_hook_상태를_조회하지_않는다
  left: 2  right: 0        (에이전트 2개에 agent_hooks_status 2번)
ide_diff_request는_원본처럼_자동_열기가_켜져_있으면_claude_diff_탭을_열고_close_tab에는_응답하지_않는다
  left: []  right: [ServerOpenTab { ..., kind: ClaudeDiff { request_id: "diff-1", path: "/repo/new.rs" }, title: "new.rs (agent)", target: None, preview: false }]
ide_save_request는_원본처럼_사용자_조작_없이_탭_dirty와_문서_상태로_바로_응답한다
  left: None  right: Some(ServerResolveSave { request_id: "save-none", saved: true })   (사용자 클릭 전까지 응답 없음)
```

구현 뒤 같은 명령: `test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 66 filtered out`.

바꾼 기존 검사:

- `ide_diff_request는_파일을_열고_accept와_reject가_resolve_diff로_응답한다`, `ide_save_request는_resolve_save로_응답한다`: 원격 전용 파일 탭+배너 동작(지운 API `diff_request_for`·`answer_diff`·`save_request_for`·`answer_save`)을 단언하던 검사라 위 새 검사 4건으로 바꿨습니다. 원본과 다른 동작을 고정하던 검사이고, 새 검사는 같은 명령(`ide_resolve_diff`·`ide_resolve_save`)의 인자를 서버 DTO로 단언합니다.
- `detect_tasks와_hook은_project_id와_agent_name으로_호출한다`: 지운 `hooks_status` 호출 단언 3줄만 뺐습니다. `detect_tasks`·`install_hooks`·`uninstall_hooks` 단언은 그대로입니다.
- `terminal_exited_이벤트는_...`, `agent_state_changed_이벤트는_프로젝트_배지로_반영된다`: `event`의 ports 인자만 더했습니다.

## 5. 원본과 다르게 둔 점·작은 결정

1. 설정을 아직 받지 못했으면 diff 요청에 아무것도 보내지 않습니다. 원본은 `getSettings()`를 기다린 뒤 처리합니다. 원격에는 설정 조회를 기다렸다 다시 처리하는 대기열이 없고, 같은 요청은 데스크톱 host가 실제 설정으로 항상 처리하므로(`git.rs` 2491-2523), 틀린 기본값으로 탭을 열거나 거절하는 것보다 원본 결과에 가깝습니다. 설정은 연결 직후 받습니다.
2. 원본은 `resolveIdeDiff`·`openTabInProject` 실패를 오류 toast로 띄웁니다. 원격은 데스크톱과 함께 같은 요청을 받는 두 번째 수신자라, 데스크톱이 먼저 답하면 `ide_resolve_*`가 `NotFound`를 받는 것이 정상입니다(`ide_actions.rs` 60-62·86-88). 원본도 같은 이중 수신으로 이 toast가 날 수 있는데, 이는 원본 결함이라 재현하지 않습니다. `State`는 `Ports::invoke`로 보내고 거부 응답은 버립니다(이전 원격도 같음).
3. 원격의 탭 dirty 판단은 원본처럼 layout 탭의 `dirty`를 봅니다. 데스크톱은 자기 문서의 dirty를 봅니다(`shell.rs` 1326-1331). 원격 문서의 dirty는 `DirtyState`가 `layout_set_dirty`로 layout에 반영하므로, 원본의 `setTabDirty(false)`도 저장 뒤 같은 경로로 일어납니다.
4. `prepare_save`가 `None`을 돌려주면(디스크 선택 대기 중, 같은 문서 저장이 이미 진행 중) `saved: false`로 답합니다. 원본은 그대로 한 번 더 씁니다. 이전 배너 경로와 같은 처리이고 7절 2번에 적었습니다.
5. 원격 전용 파일 탭+배너를 지웠습니다. 원본 원격은 `claudeDiff` 탭을 열고 그 탭의 diff 화면에서 수락·거절합니다. 원격에는 `claudeDiff` 탭 화면이 없어(`browser-editor.rs` `show_tab`의 `_ => false`, `remote-domains/git.rs`의 `ClaudeDiffShown` no-op) 지금은 원격에서 diff를 볼 수 없고 데스크톱에서 처리해야 합니다. 이 화면은 이전에도 없었습니다(데스크톱이 연 `claudeDiff` 탭은 원격에서 빈 탭이었음). 기능표 `remote-git-2` 행이 그 화면의 응답 경로(`ResolveClaudeDiff` → `ide_resolve_diff`)를 연결했고 diff 표시는 E3 후속으로 남겨 두었습니다. 이전 배너는 원본에 없는 디자인이었고, 새 파일(`newPath`가 아직 없음)이면 `layout_open_tab`의 파일 존재 검사(`layout_actions.rs` 247-248)에 막혀 열리지도 않았습니다.
6. `ide_status`는 지우지 않았습니다(1절 terminal-agent-14 남은 것).
7. `install_hooks`·`uninstall_hooks`·`set_selection`·`clear_selection`·`publish_diagnostics`·`notify_at_mention`은 `remote-web` 안에서 부르는 곳이 없는 기존 공개 메서드입니다. 이번 finding 범위 밖의 기존 dead code라 지우지 않고 보고만 합니다(G3 QA 1절은 selection을 의도적으로 부르지 않는다고 적었고, hook 메뉴는 `apply_intent`가 `RemoteActions::invoke`로 직접 보냅니다).

## 6. 사용자 실기 항목(브라우저, 원격 연결)

브라우저와 GUI는 실행하지 않았습니다.

1. 에이전트가 `openDiff`를 요청하고 `ideAutoOpenDiff`가 켜져 있으면, 원격 layout에 `claudeDiff` 탭이 하나만 생기고(데스크톱과 같은 pane이면 중복 없음) 원격이 파일 탭을 따로 열지 않는다. 꺼져 있으면 탭이 생기지 않고 에이전트가 rejected를 받는다. 근거: `State::diff_requested`, 서버 `open_tab` 중복 처리.
2. 원격에서 고치고 저장하지 않은 파일에 에이전트가 `saveDocument`를 보내면 사용자 조작 없이 원격 버퍼 내용이 저장되고 에이전트가 성공을 받는다. 깨끗한 파일이나 열려 있지 않은 파일은 바로 성공을 받는다. 데스크톱이 먼저 답하는 경우도 있다(이중 수신, 5절 2번). 근거: `BrowserEditor::answer_ide_save`.
3. 저장 응답을 기다리는 중 연결이 끊기면, 재연결 뒤 그 요청의 응답이 다시 나가지 않는다. 근거: `State::disconnected`.
4. 에이전트가 diff 탭을 닫으면(`close_tab`) 원격 파일 탭에 남는 수락·거절 배너가 없다.
5. 연결할 때 `agent_hooks_status` 요청이 에이전트 수만큼 나가지 않는다(서버 로그나 네트워크 탭).

## 7. 테스트 부채·남은 위험

1. `BrowserEditor::answer_ide_save`와 `collect_file_events`의 `settle_saves` 배선은 wasm 전용이라 host 검사가 없습니다. `cargo check`(web-entry, browser-probe)만 지납니다. `BrowserEditor`를 host에서 띄우는 하네스가 생기면 save frame → `file_save` 전송 → 응답 → `ide_resolve_save` 순서를 검사해야 합니다. 실행이 필요해지는 시점: 원격 편집기 host 하네스 도입 때 또는 6절 2번 실기에서 문제가 보일 때. 갱신(10절): 접착 두 줄(이벤트 → `answer_save`, 파일 이벤트 → `save_finished`)을 뺀 나머지는 host 검사로 옮겼습니다.
2. 같은 문서의 저장이 이미 진행 중일 때 온 save 요청은 `false`로 답합니다(5절 4번). 재현 조건: 자동 저장 직후 에이전트 `saveDocument`. 남은 위험: 에이전트가 저장 실패로 보고 다시 요청함. 진행 중 저장에 요청을 붙이려면 `FileViews`에 path별 진행 중 저장 조회가 필요합니다.
3. 데스크톱과 원격이 같은 save 요청을 동시에 처리하므로 어느 쪽이 답할지는 정해지지 않습니다. 데스크톱이 먼저 답하면 원격 버퍼의 미저장 편집은 저장되지 않은 채 성공으로 보고될 수 있습니다. 원본도 main 창과 원격 브라우저가 같은 race를 가집니다.
4. 원격 `claudeDiff` 탭 화면이 없어 원격에서는 diff를 수락·거절할 수 없습니다(5절 5번).
5. `ide_status`를 읽는 원격 화면이 없습니다(1절).

## 8. 검증

| 검사 | 명령(공통 꼬리 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-terminal`) | 결과 |
| --- | --- | --- |
| remote host 전체 | `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast` | exit 0, 204 passed / 0 failed(lib 99, 그 밖 105). 이 묶음 전 기준 201(lib 96): 새 검사 5건 더하고 기존 2건 교체 |
| remote 터미널 필터 | 위 명령 `--lib remote_terminal_agent` | 구현 전 28 passed / 5 failed, 구현 뒤 33 passed |
| remote wasm32 web-entry | `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry` | exit 0, 바꾼 파일의 경고 없음 |
| browser-probe wasm32 | `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib` | exit 0(`browser-editor.rs` 114-120·294의 기존 dead_code 경고는 이번 변경과 무관) |
| remote host all-targets | `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --all-targets` | exit 0, `terminal_agent.rs`·`browser-editor.rs` 경고 없음 |
| remote fmt | `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` | exit 0 |
| 소비처 확인 | `rg -n "ide_status\(\)\|terminal_events\(\)\|ide_events\(\)\|diff_request_for\|save_request_for\|hooks_status\|IdeOpen\|EVENT_RING\|push_event" native/taide-remote-web/src` | `terminal_agent.rs`에는 새 검사의 `ports.count("agent_hooks_status")` 단언만 남음. `settings.rs`의 `agent_hooks_status`는 설정 영역의 원본 경로 |

UI crate(`terminal_surface.rs`, `intents/terminal_agent.rs`)와 앱 crate는 이번 묶음에서 바꾸지 않았으므로 UI 전체·앱 검사는 다시 실행하지 않았습니다. Cargo.toml·Cargo.lock은 바꾸지 않았습니다.

## 9. 사용자 결정이 필요한 것

1. 원격 `claudeDiff` 탭 화면(원본 diff 화면의 수락·거절)을 어느 lane에서 구현할지. 이번 묶음이 원본처럼 원격 전용 파일 탭+배너를 지웠으므로, 그 화면이 생길 때까지 원격 사용자는 에이전트 diff를 데스크톱에서 처리해야 합니다.
2. 원격 상태바 IDE 표시(`ide_status`의 소비처)를 위해 데스크톱 `status-ide.rs`를 UI crate로 옮길지. 옮기지 않으면 `ide_status`는 원격에서 계속 읽히지 않습니다.

## 10. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 항목은 없었습니다. 이 묶음에 걸린 과대 판정 2건과 비차단 항목을 실제 코드로 확인해 반영했습니다.

| 리뷰 항목 | 판정 | 처리 | 검사 |
| --- | --- | --- | --- |
| 과대 판정: terminal-agent-12 `fixed`의 save 경로가 wasm 전용(`BrowserEditor::answer_ide_save`)이라 자동 검사가 없음 | 맞음 | 근거를 보강했습니다. `answer_ide_save`의 판정(layout 탭 dirty, `FileViews`의 버퍼 없음·읽기 전용·쓰기 가능)과 `prepare_save` → `file_save` → 응답 대기, `collect_file_events`의 `SaveFinished` → `ide_resolve_save`를 host에서 컴파일되는 `remote_terminal_agent::State::answer_save(ports, files, layout, request)`·`State::save_finished(ports, event)`로 옮겼습니다. `BrowserEditor`에는 `shared_snapshot()`의 프로젝트 layout과 `FileViews`를 넘기는 `answer_ide_save`와 `collect_file_events` 첫 줄의 `save_finished` 호출만 남았습니다. `save_requested`·`has_dirty_file_tab`·`IdeDocument`는 비공개가 됐고 `wait_for_save`·`settle_saves`는 두 함수 안으로 들어갔습니다 | `ide_save_request는_원본처럼_사용자_조작_없이_탭_dirty와_문서_상태로_바로_응답한다`(실제 `FileViews`: 열린 적 없음, 깨끗한 탭, layout 없음, dirty 탭인데 버퍼 없음, dirty 탭인데 읽기 전용 버퍼 → `true·true·true·false·false`, `file_save` 0건), `ide_save는_dirty_원격_버퍼를_file_save로_저장한_뒤_서버_응답으로_답하고_끊기면_기다리던_요청을_버린다`(서버 relay 모양 save frame → `file_save` 인자를 서버 `remote-files.rs` 81-82의 `path`·`content`로 역직렬화, 서버 응답 `serde_json::to_value(())` → `saved: true`, `AppError::Io` 직렬화 → `saved: false`, `FileViews::disconnected` → `State::disconnected` 순서(현재 `browser-editor.rs` 2135·2139와 같음) 뒤에는 응답 없음). 두 검사 모두 stub 상태에서 실패(`left: None right: Some(... "save-none", saved: true)`, `left: [] right: [ServerFileSave { path: "/repo/dirty.rs", content: "typeddisk" }]`) → 구현 뒤 통과 |
| 과대 판정: terminal-agent-12 `fixed` 옆에 원격 diff 화면이 없다는 점 | 맞음 | 1절 표 판정 칸에 "원격 `claudeDiff` 화면이 없어 원격 사용자는 diff를 수락·거절할 수 없음"을 붙였습니다. 20 문서 갱신문과 기능표 `remote-terminal-agent-3` 행에도 같은 문장을 넣었습니다 | 없음(문서) |
| 과대 판정: G3 QA 1절 "완료(마무리)"·"남은 위험"의 파일 탭+배너 문장이 그대로 남음 | 맞음 | G3 QA 1절 두 줄, 3.7절 두 줄, 7절 5번의 해당 문장에 취소선과 "(2026-12-13 삭제됨)"을 붙였고, 3.7절 갱신문에 이번 `State` 이동을 덧붙였습니다 | 없음(문서) |
| 비차단 3: `ideAutoOpenDiff`가 켜져 있으면 원격은 화면 없는 `claudeDiff` 탭만 열고, 설정 미수신(`None`)이면 응답하지 않음 | 맞음(원본 재현의 결과) | 코드는 바꾸지 않았습니다. 원본 원격도 `claudeDiff` 탭을 열고 그 화면에서 답하므로 원격 전용 배너를 되살리는 것은 새 디자인입니다. 데스크톱 host가 같은 요청을 실제 설정으로 처리하므로(`git.rs` 2491-2523) 에이전트는 데스크톱 쪽 응답을 받을 수 있지만, 사용자가 원격 화면만 보고 있으면 응답 대기에 걸립니다. 7절에 위험으로, 9절 1번에 결정으로 남깁니다 | 없음 |
| 비차단 6 끝: `prepare_save`가 `None`(같은 문서 저장 진행 중·디스크 선택 대기)이면 진행 중 저장을 기다리지 않고 `false` | 맞음(5절 4번에 기록된 차이) | 코드는 바꾸지 않았습니다. 진행 중 저장의 snapshot은 지금 버퍼보다 오래됐을 수 있어 그 결과로 `true`를 답하면 새 편집이 저장되지 않은 채 성공으로 보고됩니다. 원본처럼 한 번 더 쓰려면 `FileViews`에 진행 중 저장 뒤 재저장 대기열이 필요하고 `files.rs`는 editor 영역 파일입니다. 7절 2번 그대로 둡니다 | 없음 |
| 비차단 9: `browser-editor.rs` 병합 충돌 위험 | 확인 | 이번 반영으로 `browser-editor.rs`의 바뀐 곳은 이 lane이 이미 고친 두 hunk(`collect_file_events`의 `SaveFinished` 분기, `answer_ide_save` 본문) 안입니다. `collect_file_events`의 `SaveFinished` 분기는 HEAD보다 줄었습니다(Ok 분기는 `settle_mirrors`만, Err 분기는 `_ => {}`로 감). 다른 lane 브랜치는 볼 수 없어 병합 때 메인이 conflict와 `locale_text`·`ide_banner` 잔여 여부를 확인해야 합니다 | 없음 |

### 10.1 원본과 다르게 둔 점(추가 없음)

`answer_save`는 이전 `BrowserEditor::answer_ide_save`와 같은 판정·순서를 그대로 옮긴 것이고 동작은 바뀌지 않았습니다. 한 가지 차이는 layout을 `snapshot()` 대신 `shared_snapshot()`(같은 snapshot의 `Rc`)으로 읽는 것으로, `&mut self.workbench`를 ports로 넘기면서 layout을 빌리기 위한 것입니다.

### 10.2 검증

input 묶음 10.1절과 같은 실행입니다: terminal 필터 38 passed, remote 전체 209 passed(lib 104), remote-web wasm32 `--lib --features web-entry`·`--lib`, browser-probe wasm32 오류 0이고 `browser-editor.rs`·`terminal_agent.rs`의 새 경고 0, host all-targets 오류·바꾼 파일 경고 0, fmt exit 0. `rg "has_dirty_file_tab|IdeDocument|wait_for_save|settle_saves|save_requested\("` 결과는 `terminal_agent.rs` 안뿐입니다.
