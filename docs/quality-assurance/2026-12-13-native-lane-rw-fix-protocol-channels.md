# 2026-12-13 native lane rw-fix-protocol 1/2: channels

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-protocol-channels.md`의 finding 13건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-protocol`(브랜치 `lane/rw-fix-protocol`)이고, 시작 시 미커밋 변경은 없었습니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| base-protocol-1 | fixed | `src/explorer-ui.rs`, `src/remote-surfaces.rs`, `src/browser-editor.rs`, `src/browser-shell.rs`, `src/channels.rs` | `search_run_onmatch는_셸_채널_레지스트리_id이고_서버_batch는_검색_스트림에_쌓인다` |
| base-protocol-2 | fixed | `src/remote-domains/editor.rs`, `src/browser-editor.rs` | `서버_문자열_frame의_initialize_응답은_initialized를_보낸다` |
| base-protocol-3 | fixed | `src/remote-domains/terminal_agent.rs` | `spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다` |
| base-protocol-4 | fixed | base-protocol-1과 같은 수정 | `두_번째_검색의_채널_end는_먼저_연_다른_구독을_끝내지_않는다` |
| base-protocol-8 | fixed | `tests/lsp-d4.rs`, `src/remote-domains/terminal_agent.rs`(검사 모듈) | lsp-d4 전체 15건(모든 응답을 서버 frame 경로로 주입), 위 터미널 검사 |
| base-protocol-14 | fixed | `src/remote-domains/editor.rs`(`close_session`), `src/browser-editor.rs`(`close_lsp_tab`), `src/explorer-ui.rs`(`disconnected`) | `세션_정지는_채널_구독을_해제해_늦은_frame을_남기지_않는다`, `서버_채널_end는_세션을_멈추고_lsp_stop을_보낸다`, `연결이_끊기면_대기_중_검색을_원격_끊김_오류로_끝내고_검색_채널을_잊는다` |
| editor-lsp-ai-1 | fixed | base-protocol-2와 같은 수정 | base-protocol-2와 같음 |
| terminal-agent-1 | fixed | base-protocol-3과 같은 수정 | base-protocol-3과 같음 |
| explorer-search-2 | fixed | base-protocol-1과 같은 수정 | base-protocol-1·4의 검사 |
| explorer-search-5 | fixed | `src/explorer-ui.rs`(`Pending::Search`·`finish_search`·`take_search_failures`), `src/browser-editor.rs`(실패 toast) | `search_run_응답은_먼저_온_batch를_반영하고_패널을_완료한다`, `search_run_실패_응답은_패널을_실패로_두고_오류를_보고한다`, `채널을_열_수_없으면_search_run을_보내지_않고_검색을_실패로_끝낸다` |
| explorer-search-20 | fixed | `src/explorer-ui.rs`(`finish`·`discard`), `src/remote-surfaces.rs`(`discard_explorer`, 전송 실패는 9절) | `search_view를_떠나면_실행_중_검색을_search_cancel로_멈춘다`, `slot_폐기는_실행_중_검색을_search_cancel로_멈춘다`, `보낼_수_없는_search_cancel은_원본처럼_알리지_않는다`(9절) |
| test-quality-1 | fixed | base-protocol-1과 같은 수정, 기능표 `remote-explorer-3`, E3 QA 갱신 줄 | base-protocol-1의 검사 |
| test-quality-15 | fixed | `src/channels.rs`(`MAX_PENDING_FRAMES`·`overflow`) | `앞선_index_대기가_상한을_넘으면_구독을_끝내고_대기_frame을_버린다` |

경로는 모두 `native/taide-remote-web/` 기준입니다.

### 1.1 fixed의 근거 범위(2026-12-13 리뷰 반영)

위 표의 fixed는 "host 검사가 영역 상태의 동작을 확인했다"는 뜻이고, wasm 전용 접착 줄의 실행 확인까지 뜻하지 않습니다. `BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라(`src/lib.rs` 49-75) host 검사는 그 접착 줄이 부르는 host 함수를 같은 순서로 부릅니다. 접착 줄은 wasm `cargo check`와 코드 읽기로만 확인했고, 실행 확인은 아래 7절 행의 브라우저 실기로 남아 있습니다.

| id | host 검사가 지나는 경로 | 실행하지 않은 wasm 접착 줄 | 7절 실기 행 |
| --- | --- | --- | --- |
| base-protocol-1, base-protocol-4, explorer-search-2, test-quality-1 | 서버 인코더 frame → `Client::text` → `Channels::dispatch` → `ExplorerUi::flush_search_channels` → `Streams`, 요청은 `RemoteSurfaces::finish_explorer`·`run_search` | `BrowserEditor`의 `RemoteActions::open_channel`·`close_channel`(→ `BrowserShell`), `BrowserEditor::poll`에서 `workbench.poll()` 직후 flush를 부르는 위치 | 1, 4 |
| base-protocol-2, editor-lsp-ai-1 | 서버 frame → `Channels::dispatch` → `LspState::flush_channels`·`channel_message` → initialized 호출 | `BrowserEditor::flush_lsp_channels` 호출과 그 호출이 `send`로 내보내는 줄 | 6 |
| base-protocol-3, terminal-agent-1 | spawn 응답 frame → 터미널 `State::response` → `layout_set_terminal_session`·`pty_attach` → attach 채널 frame → `State::poll` | `BrowserEditor::poll`의 `terminals.response`·`terminals.poll` 호출 | 5 |
| base-protocol-14 | `LspState::close_session`, 채널 End → `flush_channels`의 `stop_session`, `ExplorerUi::disconnected` | `BrowserEditor::close_lsp_tab`, `poll` 끊김 분기의 `explorer.disconnected()` 호출 | 7, 8 |
| explorer-search-5 | 응답 frame → `ExplorerUi::response`(`Pending::Search`) → `Panel::finish`, `take_search_failures` | `poll` 끝의 `take_search_failures` → `Feedback::Ipc` → toast 렌더 | 1, 2, 8 |
| explorer-search-20 | `RemoteSurfaces::finish_explorer`·`discard_explorer` → `search_cancel` | UI crate `NativeShell`이 이 두 surface를 부르는 시점(host 코드지만 이 검사들은 surface를 직접 부름) | 3 |
| base-protocol-8, test-quality-15 | 검사 fixture 자체, `Subscription::push`(host) | 없음(`BrowserShell::poll`의 `Channels::dispatch` 호출은 이번 변경 전부터 있던 줄) | 해당 없음 |

## 2. 원본·서버 근거

- 채널 id 공간: 원본 원격 shim은 모든 채널 frame을 하나의 callback registry로 넘깁니다(`src/shared/lib/remote/tauri-internals-shim.ts` 42-56, `transformCallback` 하나). remote-web도 채널 id를 `Channels::open` 한 곳에서만 발급하도록 했습니다(메인 채택 결정 1).
- 서버 frame 형태: 채널 id는 `__CHANNEL__:` 뒤 숫자를 `parse::<u32>()`로 읽고(`native/taide-native-app/src/remote-search.rs` 54-68, `remote-ws.rs` 123-131), JSON 채널 body는 `serde_json::from_str(&text)` 결과를 `channel_json_frame`에 넣습니다(`remote-ws.rs` 136-139). 검색 batch는 `serde_json::to_string(&batch)`(`remote-search.rs` 80-84)이라 frame `message`는 객체이고, LSP는 `serde_json::to_string(message: &str)`(`remote-lsp.rs` 121-125)이라 frame `message`는 JSON 문자열입니다(메인 채택 결정 2). 원본은 그 문자열을 `JSON.parse(raw)`로 풀고 실패하면 버립니다(`src/entities/lsp/lsp-session-registry.ts` 294-303).
- 새 터미널: 서버는 `pty_spawn`의 onData sink를 바로 버리고(`remote-terminal.rs` 101-118, `crates/taide-runtime/src/terminal_actions.rs` 54), 버려진 sink의 `ChannelEnd` Drop이 index 0 End를 보냅니다(`remote-ws.rs` 108-121). 원본은 spawn에 `() => undefined`를 넘기고(`src/widgets/terminal-pane/terminal-session.tsx` 145-150), `setSpawnedSessionId` 뒤 `persistTerminalSession`(`layout_set_terminal_session`)을 먼저 보내고(123-126, 151-170) 살아난 sessionId로 `attachPty`를 겁니다(304-339, 438). 그래서 spawn 응답 → `layout_set_terminal_session` → `pty_attach` 순서로 맞췄습니다(메인 채택 결정 3).
- 검색 완료·실패·취소: 원본 `runSearch(...).then(total)`은 남은 batch를 flush하고 total을 반영한 뒤 completed, `.catch`는 live가 아니면 `toast.error(describeIpcError(error))` 뒤 failed, 언마운트는 running이면 `cancelSearch`를 보냅니다(`src/entities/search/use-search-run.ts` 131-175). 사이드바 Search 패널은 `view === 'search'`일 때만 마운트됩니다(`src/widgets/explorer/explorer-panel.tsx` 246-257). 데스크톱 native도 같은 시점입니다: 응답에서 `panel.finish`와 실패 보고(`native/taide-native-app/src/domains/explorer_search.rs` 788-806), Search view를 떠나면 패널을 버리고 running이면 `forget`+`CancelSearch`(1746-1750, 2072-2076), slot 폐기에서 취소(2320-2329)(메인 채택 결정 4).
- 응답과 채널 순서: 서버는 batch를 `on_match` 안에서 동기로 큐에 넣고, `on_match`(sink 보유)는 `service::search`가 끝날 때 drop되어 End가 먼저 큐에 들어간 뒤 `respond`가 응답을 넣습니다(`crates/taide-runtime/src/search_actions.rs` 81-103, `remote-search.rs` 69-87). 큐는 하나의 FIFO입니다(`remote-ws.rs` 239-249). 그래서 `BrowserEditor::poll`이 `workbench.poll()` 직후, 응답을 처리하기 전에 검색 채널을 `Streams`로 옮기면 원본처럼 응답 시점에 모든 batch가 패널에 들어갑니다.
- 연결 끊김: 원본은 끊길 때 대기 중 invoke를 `{code:'Localized', message:{kind:'Internal', key:'error.remote.disconnected', args:{}, fallback:'The remote connection was lost'}}`로 reject합니다(`src/shared/lib/remote/remote-ws-client.ts` 55-64, 134-137). 대기 중 `search_run`도 그 오류로 실패 처리하고 toast를 냅니다.
- 대기 맵 상한(메인 채택 결정 5): 서버는 채널 index를 `fetch_add`로 받은 바로 그 호출에서 큐에 넣고(`remote-ws.rs` 133-144, sink는 `FnMut`라 한 채널의 호출은 직렬), 큐는 용량 256의 단일 FIFO이며(`remote-ws.rs` 23, 86-105), 하나라도 넣지 못하면 연결을 닫습니다(93-105, 312, 315-323). 따라서 연결이 살아 있는 동안 한 채널에 빠진 index는 생기지 않고, 대기 맵은 정상 서버 출력에서는 비어 있습니다. 상한은 서버가 한 번에 붙들 수 있는 frame 수인 `OUTBOUND_QUEUE_CAPACITY` 256과 같게 `MAX_PENDING_FRAMES = 256`으로 두었습니다. 원본 Tauri `Channel`은 상한이 없으므로(`node_modules/@tauri-apps/api/core.js` 74-114) 넘을 때의 원본 동작은 없습니다(6절 1번).

## 3. 구현

- `channels.rs`: `ChannelRegistry` trait(`drain_channel`·`close_channel`)을 두고 `Channels`와 `BrowserShell`이 구현합니다. 영역 상태의 flush 함수는 이 trait만 받으므로 host 검사는 `BrowserShell`이 안에 들고 있는 것과 같은 `Channels`를 넘깁니다. `Subscription::push`는 앞선 index 대기가 `MAX_PENDING_FRAMES`에 차면 대기 frame을 버리고 구독을 끝낸 뒤 `End { index: next_index }`를 한 번 전달합니다.
- 검색: `RemoteActions`에 `open_channel`·`close_channel`(기본 `None`/무동작)을 더하고 `BrowserEditor`가 `BrowserShell::open_channel`·`close_channel`로 구현합니다. `RemoteSurfaces::run_search`가 그 구독의 `argument()`를 `onMatch`로 보내고, 성공 seq는 `ExplorerUi::search_sent`(채널 id→session·generation, `Pending::Search`)에 기록합니다. 채널을 못 열거나 invoke가 실패하면 패널을 실패로 끝냅니다(invoke 실패 때는 연 구독을 닫음). `ExplorerUi`의 자체 id 공간(`next_channel`·`open_search_channel`·`channel_json`·`channel_end`)은 지웠고, `BrowserEditor::poll`의 도달 불가 `ChannelJson`·`ChannelEnd` 분기도 지웠습니다.
- `ExplorerUi::flush_search_channels`가 검색 채널의 JSON batch를 `SearchFileMatches`로 읽어 `Streams::push`(generation 일치만)하고 End에서 매핑을 지웁니다. `BrowserEditor::poll`이 `workbench.poll()` 직후 응답 처리 전에 부릅니다.
- `ExplorerUi::response`의 `Pending::Search`는 `Ok(Json)`을 `u32` total로, `Err`를 서버 `AppError`로 읽어, 그 session이 running인 패널의 `finish`를 부릅니다. 반환된 오류(live가 아닌 실행의 실패)는 `take_search_failures`로 모여 `BrowserEditor::poll`에서 `Feedback::Ipc` → `toasts.ipc_error`(원본 `describeIpcError` toast 대응)로 나갑니다.
- `ExplorerUi::finish`는 slot의 view가 Search가 아니면 패널을 버리고, 실행 중이었으면 `Streams::forget`과 `Request::SearchCancel`(`search_cancel` `{owner, sessionId}`)을 보냅니다. `discard`는 실행 중 세션을 돌려주고 `RemoteSurfaces::discard_explorer`가 `search_cancel`을 보냅니다.
- `ExplorerUi::disconnected`는 검색 채널 매핑을 비우고 대기 중 `search_run`을 `error.remote.disconnected` 오류로 끝냅니다.
- LSP: `LspState::channel_message`가 `ChannelMessage::Json(Value::String)`만 `serde_json::from_str`로 풀어 `message`에 넘기고(파싱 실패·문자열 아닌 payload는 버림), `flush_channels`가 모든 세션 채널을 drain해 호출과 End로 끝난 세션(`stop_session`)을 돌려줍니다. `close_session`은 구독을 닫고 세션을 멈춥니다. `BrowserEditor::flush_lsp_channels`·`close_lsp_tab`이 이 둘을 씁니다.
- 터미널: spawn 채널을 `session.channel`에 두지 않고 `Pending::Spawn { channel }`에 둡니다. spawn 응답(어떤 결과든)에서 그 구독을 닫고, 성공이면 session id 기록 → `layout_set_terminal_session` → `attach()`(새 채널, `pty_attach`) 순서로 보냅니다.

## 4. 실패 검사 → 통과 기록

실패 확인(구현 전, 2026-12-13): `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --locked --offline --target-dir <lane target>` exit 101, 새 검사 8건이 아래처럼 실패했습니다(실패한 target: `--lib`, `--test explorer-ui`, `--test lsp-d4`).

| 검사 | 실패 출력 |
| --- | --- |
| `channels::tests::앞선_index_대기가_상한을_넘으면_구독을_끝내고_대기_frame을_버린다` | `assertion failed: !channels.is_open(channel.id())` (src/channels.rs:366) |
| `remote_terminal_agent::tests::spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다` | `assertion left == right failed, left: 0, right: 1` (`pty_attach` 횟수) |
| `search_run_onmatch는_셸_채널_레지스트리_id이고_서버_batch는_검색_스트림에_쌓인다` | `assertion failed: self.channels.dispatch(delivery)` (id 0 미등록) |
| `두_번째_검색의_채널_end는_먼저_연_다른_구독을_끝내지_않는다` | `assertion left != right failed, left: 1, right: 1` (검색 id가 터미널 구독 id와 같음) |
| `search_run_응답은_먼저_온_batch를_반영하고_패널을_완료한다` | `assertion failed: recorder.server_response(seq, true, json!(1))` (응답 미추적) |
| `search_view를_떠나면_실행_중_검색을_search_cancel로_멈춘다` | `left: 0, right: 1` (`search_cancel` 횟수) |
| `slot_폐기는_실행_중_검색을_search_cancel로_멈춘다` | `left: 0, right: 1` |
| `서버_문자열_frame의_initialize_응답은_initialized를_보낸다` | `left: 0, right: 1` (구현 전 `flush_lsp_channels`와 같은 처리로 initialized 0건) |

검사 구성(이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위해):

- 서버가 보내는 frame은 서버가 쓰는 인코더(`taide_remote_wire::protocol::channel_json_frame`·`channel_end_frame`·`channel_binary_frame`·`response_frame`, 서버는 `taide_remote::protocol` 재수출로 같은 함수를 씀)로 만들고, 브라우저 클라이언트가 쓰는 디코더(`taide_remote_wire::client::Client::text`·`binary`, `src/browser.rs` 91·206·209)로 `Delivery`를 얻습니다. 검색 body는 `serde_json::to_string(&SearchFileMatches)`, LSP body는 `serde_json::to_string(&stdout_message)`로 서버 코드와 같은 단계를 거칩니다. 오류 응답은 `serde_json::to_value(AppError)`(`remote-gateway.rs` 44-47과 같음), attach 응답은 `PtyAttachResult`를 직렬화합니다.
- 클라이언트가 보내는 인자는 서버 `argument()`(`remote-gateway.rs` 55-58)처럼 필드별 `serde_json::from_value`로 `ProjectId`·`String`·`SearchQuery`로 읽고, `onMatch`·`onData`는 서버처럼 접두사를 떼고 `u32`로 읽습니다.
- explorer 검사의 `Recorder::invoke`는 실제 `Client::invoke`로 seq를 받으므로 응답 frame이 클라이언트 pending 검사를 지납니다.
- 진입 경로: `BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라(`src/lib.rs` 49-75) host 검사가 만들 수 없습니다. 검사는 그 경로가 부르는 host 함수를 같은 순서로 지납니다: frame → `Channels::dispatch`(`BrowserShell::poll` 90-94와 같은 호출) → `ExplorerUi::flush_search_channels`·`LspState::flush_channels`·터미널 `State::poll`(`BrowserEditor::poll`의 호출) → 영역 상태, 응답은 `ExplorerUi::response`·`State::response`(`BrowserEditor::poll`의 응답 분기). 탐색기 요청은 `RemoteSurfaces::begin_explorer`/`finish_explorer`/`discard_explorer`(제품 `NativeShell`이 부르는 surface)로 냅니다. wasm 접착 줄(`BrowserEditor::poll`의 flush 호출 위치, `RemoteActions` 구현, `close_lsp_tab`)은 wasm `cargo check`와 코드 읽기로만 확인했고 실행 확인은 7절 실기 항목입니다.

통과(구현 뒤): 같은 명령 exit 0, 23개 target 합계 170 통과(구현 전 158 + 새 12: lib 69→70, `explorer-ui` 7→15, `lsp-d4` 12→15). 기존 터미널 검사 `채널_바이트는_코어_화면으로_들어가고_키입력은_pty_write로_나간다`는 서버가 쓰지 않는 spawn 채널에 바이트를 넣고 있어(base-protocol-8) 같은 단언(`pty_write` 인자 포함)을 유지한 채 서버 형태 검사 `spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다`로 바꿨습니다.

## 5. 검증 명령과 결과

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-protocol`.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast` (구현 전 기준) | exit 0, 158 통과 |
| 같은 명령(새 검사 추가, 구현 전) | exit 101, 새 8건 실패(4절) |
| 같은 명령(구현 뒤) | exit 0, 170 통과 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry` | exit 0. 경고는 기존 것(UI crate dead code, `remote-domains/preview.rs`)뿐이고 이번에 바꾼 파일의 경고는 없음 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib` | exit 0 |
| `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` | 첫 실행 exit 1(이번에 바꾼 줄 7곳, `Pending` enum의 다른 변형 4개는 `Spawn`이 여러 줄이 되면서 rustfmt가 함께 펼침) → Edit로 맞춘 뒤 exit 0 |
| host 검사 재실행(fmt 반영 뒤 최종 코드) | exit 0, 23 target 170 통과 |

최종 코드(fmt 반영 뒤)에서 host 검사와 wasm web-entry check를 다시 실행해 둘 다 exit 0이었습니다. probe check만 fmt 줄바꿈 수정 전 코드에서 실행했습니다(그 뒤 바뀐 것은 줄바꿈뿐입니다).

UI crate·앱 crate·`taide-model`·Cargo.toml·Cargo.lock은 바꾸지 않았으므로 UI·앱 검사는 이 묶음의 검증 대상이 아닙니다.

## 6. 원본과 다르게 둔 점

1. 채널 대기 맵 상한: 원본 Tauri `Channel`에는 상한이 없습니다. 상한을 넘으면 구독을 끝내고 End를 한 번 전달하며(터미널은 Ended, LSP는 세션 정지, 검색은 매핑 정리), 사용자 오류 표시는 하지 않습니다. 원본에 대응 동작과 카탈로그 키가 없어서 새 문구를 만들지 않았습니다. 정상 서버 출력에서는 일어나지 않습니다(2절).
2. 검색 채널을 열 수 없을 때(u32 id 소진): 원본에서는 일어나지 않는 경우입니다. 기존 터미널의 `"terminal channel capacity is exhausted"`처럼 `AppError::Internal("search channel capacity is exhausted")`로 실행을 실패 처리하고 오류 toast를 냅니다. invoke 자체가 실패하면 `AppError::Internal("search_run: <InvokeError>")`입니다(`RemoteSurfaces::send`의 기존 형식).
3. 서버 오류 payload가 `AppError`로 읽히지 않으면 `AppError::Internal("search_run was rejected")`, 성공 payload가 `u32`가 아니면 `AppError::Internal("search_run: <serde 오류>")`로 실패 처리합니다(`remote-domains/preview.rs` 597-599의 기존 형식). 원본은 받은 값을 그대로 썼습니다.
4. LSP 채널에서 문자열이 아닌 JSON payload는 버립니다. 원본 `JSON.parse(객체)`는 문자열 변환 뒤 파싱 실패로 버리므로 결과가 같습니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 원격 브라우저에서 Search 사이드바에 검색어 입력 후 Enter | 결과가 파일별로 나타나고 스피너가 멈추며 매치 수가 보임 | host 검사가 frame→Streams→finish를 확인. 실제 WebSocket·`BrowserEditor::poll` 호출 위치는 실행하지 않음 |
| 잘못된 정규식(`(`)으로 검색 | 오류 toast, 결과 없음 상태 | 실패 응답 검사. toast 렌더는 미확인 |
| 큰 저장소에서 검색 중 Files view로 전환 | 서버 검색이 멈춤(서버 로그·CPU), 다시 Search로 오면 빈 패널 | `search_cancel` 검사 |
| 터미널 하나를 연 채 검색 두 번, 그 뒤 터미널 출력 | 터미널 출력이 끊기지 않음 | id 공간 검사 |
| 새 터미널 탭 열기 | 셸 프롬프트가 바로 보이고 입력 결과가 그려짐 | spawn→attach 검사 |
| `.ts`/`.rs` 파일 열기 | 진단 표시, 완성·정의 이동 동작 | LSP 문자열 frame 검사 |
| LSP 파일 탭을 여러 번 열고 닫기 | 메모리 증가 없음(개발자 도구) | `close_session` 검사 |
| 검색 중 서버 중지(연결 끊김) | `error.remote.disconnected` 문구의 오류 toast | 끊김 검사 |

## 8. 테스트 부채와 남은 것

- `BrowserShell`·`BrowserEditor`의 wasm 접착 줄은 host에서 실행할 수 없어 실기로만 확인됩니다(7절). 이 crate에는 wasm 검사 실행기가 없고 의존 추가는 이 lane에서 하지 않습니다.
- 검색의 `search_replace` 응답 처리(explorer-search-6), 결과 열기 위치(explorer-search-7), search-on-type·최근 검색(explorer-search-21)은 rw-fix-explorer lane의 몫입니다.
- 서버 오류 응답 일반 처리(base-protocol-6 등)와 C1·E3·G2 QA 문서 전반의 과장 정리(base-protocol-11)는 다음 묶음(rw-fix-protocol 2/2 errors)의 몫입니다. 이번 묶음은 E3 QA의 채널 주장에 근거 줄만 덧붙였습니다.
- 터미널 64KiB 분할(terminal-agent-4), 재연결 때 화면 초기화(terminal-agent-7), spawn 대기 중 끊김(terminal-agent-10)은 rw-fix-terminal lane의 몫입니다.
- LSP 채널 End 뒤 재스폰 제한(editor-lsp-ai-19)과 lsp-d4의 UTF-16·진단 구동(editor-lsp-ai-14)은 rw-fix-editor lane의 몫입니다.

## 9. 리뷰 반영 수정(2026-12-13)

lane 리뷰의 차단 항목은 없었습니다. 이 묶음에 해당하는 과대 판정 1건과 비차단 항목을 아래처럼 처리했습니다. 검증 명령 전체와 errors 묶음 쪽 처리(git-2 partial, base-protocol-10 근거 보강, `send` doc 주석)는 errors QA 9절에 있습니다.

### 9.1 과대 판정: base-protocol-1·2·3, explorer-search-5

리뷰 지적: 이 판정들은 `BrowserShell::poll`·`BrowserEditor::poll`과 같은 순서로 host 함수를 부르는 검사에 기대고, wasm 접착 줄(`BrowserEditor::poll`의 flush 호출 위치, `RemoteActions::open_channel`, toast 렌더)은 실행하지 않았으므로 7절과 함께 읽어야만 정직합니다. 맞습니다. host에서 그 줄을 실행할 방법은 이 lane 범위에 없습니다(wasm 검사 실행기 의존 추가 금지). 그래서 판정 표 바로 아래에 1.1 근거 범위 표를 두어, 각 id의 fixed가 어디까지 확인됐고 어떤 접착 줄이 어떤 실기 행으로 남았는지 판정과 같은 자리에서 읽히게 했습니다. 같은 성격의 중복·인접 id(base-protocol-4·14, editor-lsp-ai-1, terminal-agent-1, explorer-search-2·20, test-quality-1)도 같은 표에 넣었습니다. 판정은 fixed로 두고 범위를 명시했습니다.

### 9.2 비차단 항목

1. `discard_explorer`의 `search_cancel` 전송 실패(explorer-search-20 후속): `notify_error` 오류 toast를 냈습니다. 원본은 언마운트 취소 실패를 삼킵니다(`src/entities/search/use-search-run.ts` 166-173 `void cancelSearch(sessionId).catch(() => undefined)`). errors 묶음 처리 표도 `search_cancel`을 Ignore로 두고, view 이탈 경로(`finish_explorer`)는 이미 `unsent`로 조용했습니다. `discard_explorer`도 `unsent(call.command, &error)` → `report_rejection`으로 바꿔 두 경로를 맞췄습니다(`src/remote-surfaces.rs`). 검사 `tests/explorer-ui.rs` `보낼_수_없는_search_cancel은_원본처럼_알리지_않는다`는 검색을 시작한 뒤 클라이언트를 `dispose`하고 Files view 이탈과 slot 폐기 두 경로에서 `search_cancel`이 나가지 않고 `notify_error`·`report_rejection`이 0건인지 단언합니다. 검사 Recorder의 `notify_error`는 지금까지 오류를 버렸으므로 `notified`에 기록하도록 바꿨습니다. 수정 전 실패: `[Internal("search_cancel: Closed")]`(tests/explorer-ui.rs:884 `notified` 단언. 패닉 메시지에 반복 번호는 없지만 Files 이탈 경로는 이미 `unsent`를 쓰므로 slot 폐기 경로의 실패입니다) → 수정 뒤 통과.
2. `search_view를_떠나면_실행_중_검색을_search_cancel로_멈춘다`의 `!streams.has(..)`가 batch 없이 참이던 단언: 떠나기 전에 서버 batch를 넣고 flush해 `has`가 참인지 먼저 확인하고, 떠난 뒤 `!has`(forget), 떠난 뒤 도착한 batch(index 1)를 flush해도 `!has`(forget 뒤 `Streams::push`가 버림)를 단언하게 했습니다. 구현 변경 없이 통과했습니다(결함이 아니라 검사 보강). 리뷰가 확인한 "End 전까지 매핑이 남아도 batch는 버려진다"를 이 단언이 고정합니다.
3. 반영하지 않은 것: `MAX_PENDING_FRAMES`의 바이트 상한. 정상 서버는 한 채널에 index 공백을 만들지 않으므로(2절) 대기 맵은 비어 있고, 원본 Tauri `Channel`에도 상한이 없습니다. 바이트 상한을 두려면 frame 크기 기준을 새로 정해야 하므로(원본 근거 없음) 테스트 부채로 둡니다. 재현 조건: 서버가 앞선 index를 빠뜨린 채 큰 frame을 255개까지 보내는 경우, 남은 위험: 이상 서버에서 최대 255 frame 크기만큼 메모리 보유, 실행 시점: 채널 frame 크기 상한이 서버 계약에 생길 때.

### 9.3 검증

host 검사 23 target 184 → 187 통과(새 3건 중 이 묶음 몫은 `explorer-ui` 17→18, 강화한 검사 1건은 이름 유지). wasm web-entry check·probe check·`--all-targets` check·fmt `--check`·`git diff --check` 모두 exit 0. 명령과 출력은 errors QA 9.4·9.5에 있습니다.
