# 2026-12-13 native lane rw-fix-terminal 2/3: session

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-terminal-session.md`의 finding 8건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-terminal`(브랜치 `lane/rw-fix-terminal`)이고, 시작 시 앞 묶음(input)의 미커밋 변경(UI `terminal_surface.rs`, remote `terminal_agent.rs`, 문서 5개)이 있어 유지하고 이어서 작업했습니다. 경로는 저장소 루트 기준입니다. 이번 묶음은 `native/taide-remote-web/src/remote-domains/terminal_agent.rs` 한 파일만 고쳤습니다(UI crate·앱 crate·`browser-editor.rs`·Cargo 파일 변경 없음).

## 1. finding별 판정

| id | 판정 | 고친 곳(`terminal_agent.rs`) | 검사 이름(`remote_terminal_agent::tests::`) |
| --- | --- | --- | --- |
| terminal-agent-4 | fixed | `Session::feed`(215행): `bytes.chunks(core.feed_limit())`로 나눠 `advance` | `attach_replay와_대량_출력은_feed_한도로_나눠_넣어_마지막_줄까지_그린다` |
| terminal-agent-5 | fixed | `ready`(491행: `pty_resize` 뒤 `pty_attach`), spawn 응답의 `latest != size` 분기(576행), `Pending::Spawn.size` | `저장된_세션에_붙을_때와_재연결할_때_원본처럼_현재_크기로_pty_resize를_먼저_보낸다`, `spawn_대기_중_크기가_바뀌면_spawn_응답_뒤_바뀐_크기로_pty_resize를_보낸다` |
| terminal-agent-7 | fixed | `reconnect`(949행): 세션 id가 있고 상태 화면이 아닌 세션의 코어를 `reset_core`로 새로 만든 뒤 재attach | `재연결은_코어를_새로_만들어_replay가_기존_출력에_겹치지_않는다` |
| terminal-agent-9 | fixed | `Status { Failed(AppError), Exited(Option<i32>) }`, `show`의 상태 분기(296행)·`show_status`(1095행)·`status_message`(1076행), `restart`(420행), `event`의 `terminal:exited`(692행), `fail`/`fail_attach`(997·1005행), `Ports::locale` | `attach가_실패하면_원본처럼_오류_문구와_재시작_버튼을_그리고_재시작은_새_셸을_spawn한다`, `pty_spawn이_실패하면_원본처럼_실패_화면을_그리고_재시작으로_다시_spawn한다`, `terminal_exited_이벤트는_원본처럼_종료_코드와_재시작을_그리고_재시작은_새_셸을_spawn한다` |
| terminal-agent-10 | partial | `disconnected`(925행): 응답 전 spawn이 있던 탭을 `remote_disconnected()` 실패로 표시 | `spawn_응답_전에_연결이_끊기면_원본처럼_연결_끊김_실패와_재시작을_보이고_재시작은_다시_spawn한다` |
| terminal-agent-11 | fixed | 검사 교체(구현 변경 없음) | `show는_영역_크기가_바뀔_때만_바뀐_격자_크기로_pty_resize를_보내고_attach는_subscription을_기록한다` |
| terminal-agent-15 | fixed | `follow_persisted`(376행), `abandon_pending`(404행), `Session.persisted` | `탭의_session_id가_바뀌면_옛_구독을_detach하고_새_코어로_새_id에_attach한다` |
| terminal-agent-17 | partial | `Session::flush_sync_if_due`(224행), `poll` → `poll_with_clock`(875·879행) | `동기화_출력_끝_표시가_오지_않아도_deadline이_지나면_poll이_화면에_반영한다` |

partial의 남은 것:

- terminal-agent-10: 탭이 빈 세션으로 멈추는 문제는 원본처럼 실패 화면과 재시작으로 고쳤습니다. 서버가 응답을 보내기 전에 이미 셸을 만든 경우 그 셸이 어느 탭에도 기록되지 않는 고아 문제는 남습니다. 응답이 오지 않으므로 클라이언트는 그 session id를 알 수 없고, 원본도 같습니다(`remote-ws-client.ts` 55-64가 pending을 reject하면 `terminal-session.tsx` 177-182가 실패로 처리할 뿐 서버 셸은 정리하지 않음). 서버 쪽 정리(응답을 보내지 못한 spawn의 kill 등)가 필요해 이 lane 범위 밖입니다.
- terminal-agent-17: host에서는 deadline이 지나면 `poll`이 `flush_sync`를 부릅니다. 그러나 브라우저(wasm32-unknown-unknown)에서는 그보다 앞서 vte가 `ESC[?2026h`를 받을 때 `std::time::Instant::now()`를 부릅니다(`native/vendor/vte/src/ansi.rs` 1706-1712 → 514-516 `StdSyncHandler::set_timeout`). 이 호출은 wasm32-unknown-unknown에서 panic하는 것으로 알려져 있고(`docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 205행, UI가 같은 이유로 `web_time::Instant`를 씀: `native/taide-native-ui/src/toast.rs` 4행), 브라우저 실행 확인은 하지 않았습니다. 이것이 맞다면 Claude Code처럼 DEC 2026을 쓰는 TUI를 원격 터미널에서 띄우면 원격 앱 전체가 멈춥니다. 고치려면 emulator 또는 vendor vte의 동기화 타이머를 바꿔야 하고(8절 1번), 이 lane이 고치는 파일 밖이며 Cargo 변경이 필요할 수 있어 9절 결정으로 올립니다.

### 1.1 진입 경로와 검사 범위

`BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라 host 검사는 그 아래의 `remote_terminal_agent::State`를 직접 부릅니다. `BrowserEditor`가 부르는 지점은 이번에 바꾸지 않았고 소스로 확인했습니다: `Connected` → `terminals.reconnect`(`src/browser-editor.rs` 2087), `Disconnected` → `terminals.disconnected`(2149), 응답 → `terminals.response`(2165), 이벤트 → `terminals.event`(2261, `terminal:exited` 포함), 매 프레임 `terminals.poll`(2285), `TabKind::Terminal` arm → `terminals.show`(2828-2839). `BrowserWorkbench`의 `Ports::locale`(`presentation().locale()`)은 wasm `cargo check`로만 확인했습니다.

| id | host 검사가 지나는 경로 | 실행하지 않은 부분 |
| --- | --- | --- |
| 4 | `State::show`(attach) → 서버 인코더 frame(`channel_binary_frame`)으로 `FakePorts.push` → `State::poll` → `Session::feed` → `screen_text` | 실제 서버 replay 크기 |
| 5 | `State::show`(egui `Context::run_ui`) → `ensure` → `ready`, 화면 크기 변경 프레임 → spawn 응답 | 브라우저 창 크기 이벤트 |
| 7 | `show` → attach 응답 → `poll` → `disconnected` → `reconnect` → 새 채널 replay → `poll` | 실제 WS 끊김 |
| 9 | `show` → 서버 오류 응답(`AppError` 직렬화)·`event("terminal:exited")` → 다음 프레임의 그려진 글자(`Shape::Text`)·재시작 버튼 클릭(포인터 이벤트) → `pty_spawn`·`pty_detach` 인자 | 실제 렌더 픽셀 |
| 10 | `show`(spawn) → `disconnected` → `reconnect` → 프레임의 실패 문구(영어 카탈로그) → 재시작 클릭 → 두 번째 `pty_spawn` | 실제 WS close의 reject 목록 |
| 11 | `show`를 서로 다른 화면 크기로 호출 → `State`가 보낸 `pty_resize`를 서버 DTO로 역직렬화 | 없음 |
| 15 | `show`(탭 `sessionId` 변경) → `ensure` → `follow_persisted` → `pty_detach`·`pty_attach` 인자 | 데스크톱의 실제 재시작 |
| 17 | `poll_with_clock`(시계 주입) → `Session::flush_sync_if_due` | wasm에서의 vte 타이머(위 partial) |

검사 원칙 대응: 서버가 보내는 값은 서버 타입을 직렬화했습니다(`PtyAttachResult`, spawn 응답 문자열, `AppError::NotFound`/`InvalidArgument`는 서버 `error_value`와 같은 `serde_json::to_value`, 채널 바이트는 `channel_binary_frame`). `terminal:exited` payload는 서버가 `json!`으로 만들므로(`native/taide-native-app/src/event-relay.rs` 123-126) 같은 키 `{"sessionId","code"}`로 만들었습니다. 클라이언트가 보내는 `pty_resize`·`pty_detach`·`pty_attach`·`pty_write`·`pty_spawn.opts`는 서버 DTO 모양(`deny_unknown_fields` 구조체, `taide_model::terminal::PtySpawnOptions`)으로 역직렬화해 단언합니다. 화면 문구는 실제 카탈로그 `crates/taide-locale/resources/locales/en.json`을 `include_str!`로 읽어 비교합니다. sync 검사는 sleep 없이 시계를 주입합니다(데스크톱 `flush_sync_if_due(now)`와 같은 방식).

## 2. 원본·기준 근거

- 원본 터미널 수명(메인 채택 결정 1): `src/widgets/terminal-pane/terminal-session.tsx`
  - attach 시 resize: `handleReady` 184-188(sessionId가 있으면 `resizePty`). `TerminalView`의 `onReady`(`src/features/terminal/terminal-view.tsx` 401)가 `TerminalPane`의 attach effect(`src/widgets/terminal-pane/terminal-pane.tsx` 199-209)보다 먼저 돌므로 resize → attach 순서입니다.
  - spawn 뒤 크기 재확인: 172-173(spawn 크기와 최신 크기가 다르면 `resizePty`), 크기 변경은 sessionId가 없으면 크기만 기록(`handleResize` 195-199).
  - 재연결: 414 `<TerminalPane key={remoteConnectionRevision}>`이 재연결마다 새 xterm을 만들어 replay가 빈 화면에 들어갑니다.
  - 실패·종료 화면: 388-397(실패 문구 + `terminal.restart`), 399-408(`terminal.processExited` + ` (code)` + `terminal.restart`), 382-385(`terminal:exited`의 sessionId가 같을 때만 종료 표시), `handleRestart` 285-292(상태를 지우고 마지막 측정 크기로 다시 spawn, 이전 세션은 kill하지 않음), `handleSpawnFailure` 177-182(대기 입력 비움).
  - 연결 끊김 중 spawn: `src/shared/lib/remote/remote-ws-client.ts` 55-64(close 때 pending을 `error.remote.disconnected` 오류로 reject) → spawn 실패 화면.
- 원본 동기화 출력: `node_modules/@xterm/xterm/src/browser/services/RenderService.ts` 22(`SYNCHRONIZED_OUTPUT_TIMEOUT_MS = 1000`), 336-353(끝 표시가 없으면 timeout에 강제로 그림). 원격은 데스크톱과 같은 emulator deadline(vte 150ms)을 씁니다.
- 데스크톱(원본에 없는 부분의 기준): 조각 나누기 `native/taide-native-terminal/src/session.rs` 374-375, sync flush 384-418(`flush_sync_if_due(now)`), 실패·종료 화면 `native/taide-native-app/src/terminal_surface.rs` 3099-3135·3238-3264, `ended_message`·`status` 4288-4346(파서 실패 `Phase::Failed`도 `terminal.processExited`로 표시).
- emulator 한도(메인 채택 결정 2): `native/taide-native-terminal/emulator/src/lib.rs` 36(`DEFAULT_FEED_BYTES = 64 * 1024`), 366-373(`feed_limit()`, 넘으면 Err). 원격은 `core.feed_limit()`을 그대로 씁니다.
- 서버 계약: replay는 preamble `\x1b[0m` 한 조각 + scrollback 반쪽마다 한 조각(`crates/taide-terminal/src/session.rs` 35-47), attach 실패는 `AppError::NotFound("terminal session not found: …")`(`crates/taide-terminal/src/store.rs` 315-316), 오류 직렬화 `native/taide-native-app/src/remote-gateway.rs` 44-47, `pty_resize`는 `sessionId: String`·`cols`·`rows`(`native/taide-native-app/src/remote-terminal.rs` 139-150), `pty_detach`는 `sessionId`·`subscriptionId`(160-163). 원격 wire client는 끊긴 동안의 invoke를 outbox에 쌓았다가 재연결 때 보냅니다(`crates/taide-remote-wire/src/client.rs` 126-149, close 때 reject 163-177·247-250).

## 3. 구현

- `Session`
  - `failure: Option<String>`(쓰기만 하고 읽지 않던 필드)을 `status: Option<Status>`로 바꿨습니다. `Status::Failed(AppError)`는 spawn·attach 실패, `Status::Exited(Option<i32>)`는 `terminal:exited`와 코어 실패(데스크톱 `Phase::Failed`와 같게 코드 없는 종료 문구)입니다.
  - `persisted`(탭이 마지막으로 알려 준 sessionId)와 `history`를 두었습니다. `reset_core`는 같은 크기·history로 코어를 새로 만들고 IME 조합을 비웁니다.
  - `feed`는 `core.feed_limit()` 단위로 나눠 `advance`하고, 실패하면 `retire`(Exited(None))합니다. `flush_sync_if_due(now)`는 deadline이 지났을 때만 `flush_sync`를 부르고, `now`는 deadline이 있을 때만 호출합니다.
- `State::show`: 크기 변화는 상태와 무관하게 코어·`session.size`에 반영하고, 상태가 있으면 그리드 대신 상태 화면(배경, 문구, Outline·Sm `ui_button` 재시작, 데스크톱 `status`와 같은 상수 64/14/8)을 그립니다. 재시작을 누르면 `restart`, 상태 화면에서는 `pty_resize`를 보내지 않습니다(원본은 그 동안 `TerminalPane`이 없음). 문구는 `Ports::locale()`의 카탈로그로 `terminal.restart`·`terminal.processExited`, 실패는 UI `toast::describe_error`.
- `ensure`: 새 세션은 sessionId가 있으면 `ready`(현재 크기로 `pty_resize` → `pty_attach`), 없으면 `spawn`. 기존 세션은 먼저 `follow_persisted`로 탭의 sessionId 변화를 따르고, 상태 화면이 아니며 attach 전이면 `ready`.
- `follow_persisted`: 탭 sessionId가 바뀌었고 비어 있지 않으며 현재 세션과 다르면, 옛 구독을 `pty_detach`, 채널을 닫고(kill은 하지 않음), 상태·대기 입력을 지우고 코어를 새로 만든 뒤 진행 중 spawn은 `closed`로 표시합니다(응답에서 kill). 같은 탭의 이전 값과 같으면 아무것도 하지 않으므로, 이 클라이언트가 재시작한 뒤 옛 id가 아직 탭에 남아 있는 동안 옛 세션으로 되돌아가지 않습니다.
- `restart`: 원본 `handleRestart`처럼 이전 sessionId를 비우고, 구독이 있으면 `pty_detach`, 채널을 닫고, 상태·대기 입력을 지우고 코어를 새로 만든 뒤 현재 크기로 `spawn`합니다. 이전 세션을 kill하지 않습니다.
- spawn 응답: `layout_set_terminal_session` → spawn 크기와 현재 크기가 다르면 `pty_resize` → `pty_attach` → 대기 입력 `pty_write`.
- `disconnected`: 닫히지 않은 `Pending::Spawn`의 탭을 `remote_disconnected()`(`error.remote.disconnected`) 실패로 표시하고 대기 입력을 비웁니다. 그 밖에는 이전과 같습니다.
- `reconnect`: 세션 id가 있고 상태 화면이 아닌 모든 세션의 코어를 새로 만듭니다(원본 remount). 채널이 없는 세션은 `ready`로 resize → attach합니다. 끊긴 동안 `ensure`가 보낸 attach는 wire outbox에서 재연결 뒤 나가고, 그 replay는 `Connected` 처리 뒤 `poll`에서 들어가므로 새 코어에 쌓입니다.
- `fail`은 attach 상태를 `Failed`로, 대기 입력을 비우고, `Status::Failed(AppError)`를 둡니다. 서버 오류는 `remote_surfaces::rejected_error`로 `AppError`를 읽고, invoke 실패는 `AppError::Internal("{command}: {error:?}")`입니다. `close`의 pending 정리는 `abandon_pending`으로 옮겨 `follow_persisted`와 같이 씁니다.
- `write`: UTF-8이 아니면 보내지 않습니다. 이전처럼 failure 문자열을 남기지 않습니다(그 필드가 이제 실패 화면을 띄우므로, 입력 하나로 실패 화면이 뜨지 않게). 원본 `onData`는 항상 문자열이라 이 경로가 없습니다.
- `Ports`에 `locale()`을 더했습니다. `BrowserWorkbench` 구현은 `presentation().locale()`입니다.

## 4. 실패 검사 → 통과 기록

수정 전(검사를 먼저 쓰고 `Ports::locale`·`poll_with_clock` 뼈대만 둔 상태, 동작 변경 없음):

```
cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib ... -- remote_terminal_agent::tests
저장된_세션에_붙을_때와_재연결할_때_원본처럼_현재_크기로_pty_resize를_먼저_보낸다 --- FAILED
  left: []  right: [ServerPtyResize { session_id: "term-7", cols: 110, rows: 41 }]
동기화_출력_끝_표시가_오지_않아도_deadline이_지나면_poll이_화면에_반영한다 --- FAILED
  assertion failed: harness.state.screen_text("tab-1").contains("synced-frame")
attach_replay와_대량_출력은_feed_한도로_나눠_넣어_마지막_줄까지_그린다 --- FAILED
  assertion failed: screen.contains("replay-end")
spawn_대기_중_크기가_바뀌면_spawn_응답_뒤_바뀐_크기로_pty_resize를_보낸다 --- FAILED
  left: []  right: [ServerPtyResize { session_id: "term-9", cols: 69, rows: 21 }]
재연결은_코어를_새로_만들어_replay가_기존_출력에_겹치지_않는다 --- FAILED
  left: 2  right: 1
attach가_실패하면_원본처럼_오류_문구와_재시작_버튼을_그리고_재시작은_새_셸을_spawn한다 --- FAILED
  assertion failed: harness.painted().iter().any(|(text, _)| text == message)
pty_spawn이_실패하면_원본처럼_실패_화면을_그리고_재시작으로_다시_spawn한다 --- FAILED
  assertion failed: harness.painted().iter().any(|(text, _)| text == message)
spawn_응답_전에_연결이_끊기면_원본처럼_연결_끊김_실패와_재시작을_보이고_재시작은_다시_spawn한다 --- FAILED
  assertion failed: harness.painted().iter().any(|(text, _)| *text == disconnected)
탭의_session_id가_바뀌면_옛_구독을_detach하고_새_코어로_새_id에_attach한다 --- FAILED
  left: []  right: [ServerPtyDetach { session_id: "term-1", subscription_id: 3 }]
terminal_exited_이벤트는_원본처럼_종료_코드와_재시작을_그리고_재시작은_새_셸을_spawn한다 --- FAILED
  assertion failed: harness.painted().iter().any(|(text, _)| *text == message)
test result: FAILED. 20 passed; 10 failed
```

terminal-agent-11의 새 검사는 수정 전에도 통과합니다. 이 finding은 검사가 `show` 경로를 지나지 않은 것이 결함이었고, 새 검사는 `show`를 두 크기로 불러 `State`가 보낸 인자를 서버 DTO로 단언합니다. 이전 검사(검사가 직접 `pty_resize`를 보내고 자기 값을 확인)는 지웠습니다.

수정 뒤 첫 실행에서 terminal-agent-4 검사 하나가 실패했는데, 원인은 검사였습니다. 64KiB가 넘는 live 줄이 화면을 수백 줄 밀어 `replay-end`가 보이는 화면 밖으로 나갔습니다. replay를 넣은 `poll` 뒤에 `replay-end`를, live를 넣은 `poll` 뒤에 `live-end`를 따로 단언하도록 순서를 바꿨습니다. 수정 전 실패 지점(`replay-end`가 없음)은 바뀐 검사에서도 같은 단언입니다(64KiB 넘는 replay 조각이 통째로 버려짐).

수정 뒤:

```
remote remote_terminal_agent::tests  test result: ok. 30 passed; 0 failed
```

기존 검사 조정(동작 의도는 같고 새 호출 순서·서버 모양에 맞춤):

- `재연결은_살아있는_세션에_새_채널로_다시_attach한다`, `탭이_사라지면_detach와_kill을_보낸다`, `채널_end_뒤에는_명시적_reconnect_전까지_재attach하지_않는다`: attach 응답 seq를 숫자 `1`로 넣던 것을 `ports.seq("pty_attach")`로 바꿨습니다(이제 `pty_resize`가 먼저 나감).
- `attach_실패는_한_번만_시도하고_채널을_닫는다`: 손으로 만든 `{"code":"NotFound"}`를 서버가 실제로 보내는 `AppError::NotFound(..)` 직렬화로 바꿨습니다.
- `pty_write는_utf8이_아닌_입력을_보내지_않는다`: 보내지 않는다는 단언은 그대로 두고, failure 문자열 단언을 "상태 화면이 생기지 않는다"로 바꿨습니다(3절 `write`).

## 5. 검증

| 명령(공통 꼬리 `--locked --offline --target-dir TAIDE-lanes/targets/rw-fix-terminal`) | 결과 |
| --- | --- |
| remote-web `cargo test --quiet --features inspection --no-fail-fast` 수정 전 | 191 통과(lib 86). 지시문의 158은 앞 lane 병합 전 수치 |
| 같은 명령 수정 후 | 201 통과(lib 96, 새 검사 10건, resize 검사는 교체), 다른 대상 수 변화 없음 |
| remote-web `cargo test --quiet --features inspection --lib -- remote_terminal_agent::tests` | 수정 전 20 통과 10 실패, 수정 후 30 통과 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib --features web-entry` | exit 0(경고는 기존 preview·UI dead code) |
| browser-probe `cargo check --quiet --target wasm32-unknown-unknown --lib` | exit 0 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0(`cargo fmt`로 이 파일만 정렬한 뒤) |

UI crate와 앱 crate는 이번 묶음에서 바꾸지 않아 UI 전체·앱 검사는 다시 돌리지 않았습니다(앞 묶음 input QA 5절의 수치 그대로). 사용자 문구는 카탈로그 키만 썼고 `string_audit` 대상(UI·앱 src)을 바꾸지 않았습니다.

## 6. 원본과 다르게 둔 점·작은 결정

1. attach 실패 화면: 원본은 `terminal_sessions` 목록으로 죽은 persisted 세션을 걸러 바로 새로 spawn하고, attach 실패는 조용히 무시합니다(`terminal-session.tsx` 90, 318-335). 원격 클라이언트는 그 목록을 조회하지 않아(서버는 `terminal_sessions`를 원격에 허용합니다: `crates/taide-remote/src/command-policy.rs` 305. 10절 갱신), attach 실패를 데스크톱처럼 실패 화면 + 재시작으로 보입니다(`native/taide-native-app/src/terminal_surface.rs` 3110-3135). 재시작은 새 셸을 spawn합니다. G2 QA 5절 3번의 "명시적 reconnect가 한 번 재시도"는 이제 없습니다. 원본도 실패 화면은 재연결로 바뀌지 않습니다(실패 분기가 `TerminalPane` 밖이라 key remount 대상이 아님).
2. 재시작은 원본처럼 이전 세션을 kill하지 않습니다. 종료·NotFound 세션은 이미 죽었으므로 차이가 없고, 원격만의 코어 실패나 프로토콜 오류(Binary 응답 등)로 재시작하면 이전 셸이 살아 남습니다(7절 3번). 데스크톱 `terminal_tabs.rs` 336-366은 실행 중이 아닐 때 이전 세션을 닫지만, 원격은 데스크톱이 같은 셸을 쓰고 있을 수 있어 원본을 따랐습니다.
3. 코어 실패(조각 나누기 뒤에도 effect·retained 한도 초과로 코어가 retire된 경우)는 데스크톱처럼 `terminal.processExited`(코드 없음) 화면으로 둡니다. 원본 xterm에는 이 상태가 없습니다.
4. 원본 spawn 실패는 화면과 함께 `toast.error`도 띄웁니다(`terminal-session.tsx` 181). 원격 `pty_spawn`은 `remote-surfaces.rs`의 `DESCRIBED_COMMANDS`에 없어 토스트가 없습니다. 이 묶음 finding 밖이고 shell 영역 파일이라 그대로 두었습니다(8절 4번).
5. 동기화 출력 timeout은 원본 xterm 1000ms가 아니라 데스크톱과 같은 emulator deadline(vte 150ms)입니다.
6. `pty_attach` 앞의 `pty_resize`는 원본 effect 순서를 따랐습니다. 이 때문에 attach 응답 seq를 숫자로 가정하던 기존 검사를 seq 조회로 바꿨습니다(4절).

## 7. 사용자 실기 항목(브라우저, 원격 연결)

| # | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| 1 | 데스크톱에서 `seq 1 100000` 등으로 수백 KiB를 출력한 터미널 탭을 원격에서 열기, 원격에서 `cat` 큰 파일 | 이전 출력과 큰 출력이 끝까지 보이고 화면이 비지 않음 | terminal-agent-4 |
| 2 | 데스크톱(넓은 창)에서 만든 터미널을 좁은 브라우저 창에서 열고 `tput cols`, `vim` | 열 수가 브라우저 격자와 같음 | terminal-agent-5 |
| 3 | 새 터미널 탭을 연 직후(프롬프트 전) 브라우저 창 크기 변경 → `tput cols` | 바뀐 크기 | terminal-agent-5 |
| 4 | 출력이 있는 원격 터미널에서 네트워크를 잠깐 끊었다 연결 | 이전 출력이 한 번만 보임 | terminal-agent-7 |
| 5 | 원격 터미널에서 `exit` | "Process exited (0)"와 Restart 버튼, Restart로 새 프롬프트 | terminal-agent-9 |
| 6 | 데스크톱이 꺼진 동안 사라진 세션을 가진 탭을 원격에서 열기(앱 재시작 뒤 등) | 오류 문구와 Restart, Restart로 새 셸 | terminal-agent-9 |
| 7 | 새 터미널 탭을 연 직후 네트워크 끊기 → 재연결 | "The remote connection was lost"와 Restart, Restart로 새 셸 | terminal-agent-10 |
| 8 | 같은 탭을 데스크톱과 원격에 띄우고, 데스크톱에서 셸 종료 뒤 Restart | 원격 탭이 새 셸 출력으로 바뀜(옛 화면이 남지 않음) | terminal-agent-15 |
| 9 | 원격 터미널에서 Claude Code 실행 | 앱이 멈추지 않고 화면이 그려짐. 현재 코드에서는 1절 terminal-agent-17 남은 것 때문에 멈출 수 있어, 9절 결정 전에는 실패가 예상됨 | terminal-agent-17 |

## 8. 테스트 부채·남은 위험·추가 발견

1. wasm32에서 DEC 2026 시작 시 panic 가능성(1절 terminal-agent-17). 재현 조건: 브라우저 원격 터미널에서 `printf '\e[?2026h'` 또는 DEC 2026을 쓰는 TUI 실행. host 검사로는 재현되지 않습니다(host의 `Instant::now`는 정상). 실행이 필요해지는 시점: 9절 1번 결정 직후 또는 다음 브라우저 실기.
2. terminal-agent-10의 서버 고아 셸(1절). 서버 쪽 정리가 생기기 전까지 남습니다.
3. 원격만의 코어 실패나 프로토콜 오류로 재시작하면 이전 셸이 살아 남습니다(6절 2번). 탭의 sessionId는 새 셸로 덮이므로 그 셸은 `terminal_sessions` 목록과 앱 종료 때만 정리됩니다. 조각 나누기 뒤 코어 실패는 정상 출력으로는 거의 생기지 않아 검사하지 않았습니다.
4. spawn 실패 토스트 없음(6절 4번). 실행이 필요해지는 시점: shell 영역 묶음에서 `pty_spawn` rejection 정책을 다룰 때.
5. 추가 발견(이 묶음 finding 밖, 고치지 않음, 확인 미실행): 원격은 `advance`가 돌려주는 effect를 버립니다. DA·DSR 같은 질의 응답(`Event::PtyWrite`)을 PTY로 돌려보내지 않으므로, 서버 쪽 세션이 응답하지 않는다면 그 질의를 기다리는 프로그램이 멈출 수 있습니다. 서버 Hub 세션도 같은 출력을 파싱하므로 서버가 응답하는지 먼저 확인해야 합니다.
6. host 검사는 `State`까지만 지납니다. `BrowserEditor` 접착 줄(바꾸지 않음)과 `BrowserWorkbench`의 `Ports::locale`은 wasm `cargo check`로만 확인했습니다.

## 9. 사용자 결정이 필요한 것

1. wasm 동기화 타이머: vte `StdSyncHandler`가 `std::time::Instant::now()`를 부르는 문제(1절). 선택지:
   - 추천 A: emulator의 `Processor` 타이머를 wasm32에서만 `web_time::Instant` 기반으로 바꿉니다(`native/taide-native-terminal/emulator`에 `web-time` 의존 추가, 데스크톱은 cfg로 그대로). 데스크톱과 같은 150ms 동기화 의미를 유지합니다. emulator `Cargo.toml`과 lock(terminal·앱·remote-web·probe)이 바뀌어 P22와 04 문서 4절 4번(이미 lock에 있는 crate의 직접 의존) 결정이 필요합니다.
   - B: Cargo 변경 없이 emulator가 wasm32에서 DEC 2026 버퍼링을 하지 않는 타이머(`pending_timeout`이 항상 false)를 씁니다. panic은 사라지지만 원격은 동기화 없이 egui 프레임마다 그려 큰 TUI 프레임이 잠깐 찢어져 보일 수 있습니다.
2. 앞 묶음(input) 9절의 두 결정(브라우저 기본 동작 차단, 원격 keymap 키의 PTY 전달)은 그대로 열려 있습니다.

## 10. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 항목은 없었습니다. 이 묶음에 걸린 과대 판정 1건과 비차단 항목을 실제 코드로 확인해 반영했습니다. 코드 변경은 remote `terminal_agent.rs`뿐입니다.

| 리뷰 항목 | 판정 | 처리 | 검사 |
| --- | --- | --- | --- |
| 과대 판정: `20-gates-31-33.md` 세션 갱신문의 "DEC 2026 timeout flush" | 맞음 | 갱신문에 "host에서"를 붙이고, 브라우저(wasm32)에서는 flush 전에 vte 타이머가 panic할 수 있어 host 통과를 브라우저 근거로 읽으면 안 된다고 적었습니다. 기능표 `remote-terminal-agent-2` 행의 같은 문장에도 "host 검사로만 확인"을 붙였습니다. terminal-agent-17은 계속 partial입니다(1절, 9절 1번) | 없음(문서) |
| 비차단 7(b): `fail()`이 이미 `Exited`인 세션을 `Failed`로 덮음 | 결함 확인 | `fail()`이 상태가 이미 있으면 덮지 않습니다(`status.get_or_insert`). 원본은 `terminal:exited`로 `exited`를 세우고 attach 실패는 무시하므로(`terminal-session.tsx` 90·335) 종료 화면이 남습니다 | `종료_이벤트_뒤에_attach가_늦게_실패해도_원본처럼_종료_화면을_유지한다`: 수정 전 `assertion failed: painted.iter().any(\|(text, _)\| *text == exited)` → 통과 |
| 비차단 7(c): `restart`가 `abandon_pending`을 부르지 않아 옛 `Pending::Attach` 응답이 새 셸 상태를 덮음 | 결함 확인 | `restart`가 시작할 때 그 탭의 대기 attach를 버리고 대기 spawn은 `closed`로 표시합니다(`close`·`follow_persisted`와 같은 경로). 원본 `handleAttachData`는 cleanup 뒤(`active = false`) 온 attach 결과를 쓰지 않고 detach만 합니다(`terminal-session.tsx` 304·327-329) | `재시작_전에_보낸_attach의_늦은_응답은_재시작한_새_셸의_상태를_덮지_않는다`: 수정 전 실행 때는 "옛 응답을 처리하지 않는다(`response`가 false)" 단언에서 실패했습니다(옛 NotFound 응답이 `fail_attach`로 새 셸에 실패 화면을 띄움). 다음 행의 늦은 성공 detach를 넣으면서 버린 attach도 `response`가 처리하게 되어 그 단언을 빼고 "실패 화면이 없다"·새 셸 상태 단언만 남겼습니다. 바꾼 단언을 수정 전 코드로 실행한 기록은 없습니다 → 통과(새 셸은 `term-8`·subscription 9·상태 없음) |
| 위 행의 이어짐: 버린 attach가 늦게 성공하면 구독이 남음(수정 전에는 대기 attach를 지워 응답을 아무도 처리하지 않음) | 원본과 다름 확인 | 버린 `Pending::Attach`를 지우지 않고 `closed`로 표시해, 늦은 성공 응답이 오면 그 세션·구독으로 `pty_detach`만 보내고 탭 상태는 건드리지 않습니다. 원본의 `if (!active) detachPty(...)`와 같습니다. `close`·`follow_persisted`도 같은 `abandon_pending`을 쓰므로 함께 맞춰졌습니다 | `재시작으로_버린_attach가_늦게_성공하면_원본처럼_그_구독만_detach하고_새_셸에_쓰지_않는다`: 수정 전 `left: [] right: [ServerPtyDetach { session_id: "term-7", subscription_id: 4 }]` → 통과 |
| 비차단 7(d): invoke 실패 문구가 `format!("{command}: {error:?}")`, `CHANNEL_EXHAUSTED` 등 영어 상수가 실패 화면에 보임 | 맞음, 고치지 않음 | crate의 기존 방식과 같습니다(`remote-surfaces.rs` `unsent` 142행이 같은 형식). `InvokeError`에는 `Display`가 없고(`crates/taide-remote-wire/src/client.rs` 20-26) 채널 고갈·Binary 응답은 원본에 없는 원격 전용 상태라 대응 카탈로그 키가 없습니다. 서버가 보낸 오류는 `describe_error`로 카탈로그를 거칩니다. 사용자 문구 정책이 필요하면 shell 영역의 `unsent`와 함께 정할 일이라 테스트 부채로 남깁니다(10.2절 1번) | 없음 |
| 비차단: 죽은 persisted 세션을 원본은 `terminal_sessions` 확인 뒤 조용히 새 셸로 spawn | 맞음(알려진 차이, 6절 1번) | 6절 1번의 "원격에는 그 목록 조회가 없어"를 "원격 클라이언트는 그 목록을 조회하지 않아(서버는 허용)"로 고쳤습니다. 원본 방식은 세션 목록 조회와 `terminal:spawned`·`exited`로 갱신되는 생존 목록(`ipc-sync-provider.tsx` 446-478)이 필요해 이 리뷰 반영 범위를 넘습니다. 앱 재시작 뒤 원격에서 여러 터미널 탭을 열면 탭마다 Restart를 눌러야 합니다. 후속 lane 배정을 needsUserDecision에 올렸습니다 | 없음 |

### 10.1 검증

input 묶음 10.1절과 같은 실행입니다: terminal 필터 수정 전 `31 passed; 5 failed`(이 절 2건 포함), 늦은 attach detach 검사 추가 뒤 `37 passed; 1 failed` → 수정 후 38 passed, remote 전체 209 passed(lib 104), wasm32 web-entry·lib·browser-probe 오류 0, all-targets 오류·바꾼 파일 경고 0, fmt exit 0.

### 10.2 테스트 부채

1. invoke 실패·채널 고갈 문구의 카탈로그화(10절 7(d) 행). 재현 조건: 연결이 dispose된 뒤의 `pty_spawn`, 채널 id 고갈. 남은 위험: 실패 화면에 Rust Debug 형식 문구가 보임. 실행이 필요해지는 시점: shell 영역에서 `unsent` 문구 정책을 정할 때.
2. 버린 대기 attach의 늦은 응답은 위 표의 처리로 detach합니다. 응답이 오기 전에 연결이 끊기면 `disconnected`가 대기 목록을 비우므로 그 구독은 서버가 연결 종료로 정리합니다(서버 쪽 동작, 이 lane에서 확인하지 않음).
