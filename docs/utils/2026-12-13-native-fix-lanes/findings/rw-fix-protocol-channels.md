# rw-fix-protocol / channels: 채널 계약: 검색·LSP·터미널이 진입점에서 동작하게

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 13건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## base-protocol-1 (confirmed, critical, unwired)

- 위치: `native/taide-remote-web/src/browser-shell.rs:93`
- 제목: search_run 채널 frame이 BrowserShell에서 소비돼 검색 패널에 결과가 도달하지 않음

### 근거

browser-shell.rs:89-95 `Delivery::ChannelJson { .. } | Delivery::ChannelBinary { .. } | Delivery::ChannelEnd { .. } => { let _ = self.channels.dispatch(delivery); continue; }` 로 모든 채널 frame을 상위 이벤트 목록에서 뺍니다. 검색은 `Channels`가 아닌 자체 id를 씁니다: remote-surfaces.rs:756-770 `ui.open_search_channel(...)` 뒤 `"onMatch": format!("__CHANNEL__:{channel}")`, explorer-ui.rs:619 `let id = self.next_channel;`(Default 0). 결과 수신부는 browser-editor.rs:2298-2306 `BrowserEvent::Frame(Delivery::ChannelJson { channel_id, message, .. }) => { self.explorer.channel_json(*channel_id, message.clone()); }` 뿐인데, 이 이벤트는 위 `continue` 때문에 `workbench.poll()` 결과에 들어오지 않습니다. `channel_json` 호출처는 이 한 곳입니다.

### 실패 시나리오

원격 검색 패널에서 검색어 입력 후 실행 → 서버가 channelId 0으로 `chan` frame 전송 → `Channels`에 구독 0이 없어 `dispatch`가 false를 돌려주고 frame이 버려짐 → `Streams`에 결과가 한 건도 들어가지 않아 검색 결과가 항상 비어 있음. E3 QA 문서 9·47행의 "search_run 채널 결과를 처리합니다"보다 실제가 나쁩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

검색도 `BrowserShell::open_channel()`로 구독하고 `drain_channel`로 꺼내 `Streams`에 넣거나, `BrowserShell::poll`이 구독 없는 채널 frame을 상위로 넘기게 합니다. `ExplorerUi::next_channel` id 공간은 없앱니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline (BrowserShell::poll 경유로 ChannelJson을 넣고 ExplorerUi Streams에 batch가 들어가는지 보는 검사 추가 후)

### 반증 검증 사유

browser-shell.rs:89-95에서 ChannelJson/Binary/End frame은 모두 self.channels.dispatch로 가고 continue되어 events에 들어가지 않습니다. BrowserWorkbench::poll(browser-workbench.rs:503)은 shell.poll() 결과만 받고, BrowserEditor::poll(browser-editor.rs:2093)은 workbench.poll() 결과만 받으므로 browser-editor.rs:2298-2307의 ChannelJson/ChannelEnd 분기에는 도달하지 않습니다. 검색 id는 explorer-ui.rs:619-621에서 0부터 따로 발급되고(remote-surfaces.rs:756-770이 그 id로 __CHANNEL__:{channel}을 보냄) Channels(channels.rs:128 next_id 1)에는 등록되지 않으므로, channels.rs:189-192 push가 false를 돌려주고 frame이 버려집니다. channel_json 호출처는 2303행뿐이라 Streams에 결과가 들어갈 경로가 없습니다.

## base-protocol-2 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1264`
- 제목: LSP 채널 payload는 JSON 문자열인데 클라이언트가 객체로 다뤄 initialize 응답을 인식하지 못함

### 근거

서버 remote-lsp.rs:121-125 `move |message: &str| { let Ok(body) = serde_json::to_string(message) ... channel(ResponseBody::Json(body)) }` 와 remote-ws.rs:138 `serde_json::from_str(&text).unwrap_or(Value::Null)` 때문에 frame의 `message`는 `Value::String("{...jsonrpc...}")`입니다(remote-lsp-tests.rs:218 `panic!("LSP channel must send JSON strings")`, 원본 lsp-session-registry.ts:300 `handleMessage(JSON.parse(raw))`). 클라이언트 browser-editor.rs:1264-1273은 `ChannelMessage::Json(value)`를 파싱 없이 `self.lsp.message(&key, &value)`로 넘기고, editor.rs:912·924는 `message.get("method")`, `message.get("id").and_then(Value::as_i64) == Some(1)`로 객체 필드를 읽습니다. 문자열 Value에서는 `get`이 항상 None입니다.

### 실패 시나리오

원격에서 .ts/.rs 파일 탭을 열기 → lsp_spawn·initialize 전송 → 서버의 initialize 응답이 문자열 payload로 도착 → `session.initialized`가 true가 되지 않음 → `open_document`(editor.rs:941)가 항상 None → didOpen 미전송, 진단·완성·정의 이동이 전부 동작하지 않음.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`flush_lsp_channels`에서 `Value::String`이면 `serde_json::from_str::<Value>`로 풀어 `LspState`에 넘깁니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 (lsp.message에 json!("{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}") 형태 문자열을 넣는 검사 추가 후)

### 반증 검증 사유

서버 remote-lsp.rs:121-125는 &str 메시지를 serde_json::to_string(message)로 JSON 문자열 리터럴로 다시 감싸고, remote-ws.rs:137-139는 그 text를 from_str로 파싱하므로 frame의 message는 Value::String입니다(remote-lsp-tests.rs:217-218도 Json 문자열을 요구). 클라이언트 browser-editor.rs:1264-1273은 ChannelMessage::Json(value)를 그대로 lsp.completion_response/lsp.message에 넘기고, editor.rs:912·923-925는 message.get("method"), message.get("id")로 객체 필드를 읽습니다. editor.rs 안에 Value::String을 풀어 주는 코드가 없습니다(as_str/from_str 검색 결과 무관). 그래서 initialize 응답을 인식하지 못해 session.initialized가 false로 남고 open_document(editor.rs:941)가 항상 None입니다. 클라이언트가 보내는 lsp_send는 문자열로 보내므로(tests/lsp-d4.rs:85-86) 받는 쪽만 어긋납니다.

## base-protocol-3 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:384`
- 제목: pty_spawn 채널은 서버가 즉시 버리는데 클라이언트가 spawn 뒤 pty_attach를 보내지 않아 새 터미널에 출력이 없음

### 근거

서버 remote-terminal.rs:107-115 `spawn_observed_with_initial_sink(opts, history, ..., effects, move || drop(sink))`, terminal_actions.rs:54 `(ports.discard_initial_sink)();` 로 spawn의 onData sink는 데이터 없이 drop되고 remote-ws.rs:114-120 `ChannelEnd`가 index 0으로 나갑니다. 원본은 spawn 뒤 따로 attach합니다(terminal-session.tsx:438 `attachData={handleAttachData}`). 클라이언트 terminal_agent.rs:384-387은 spawn 응답에서 `session.attach = AttachState::Attached;`로 두고 attach를 보내지 않으며, 258-265행 `needs_attach`는 `session.attach == AttachState::NotAttempted`일 때만 참입니다. 694-698행은 End에서 `session.attach = AttachState::Ended`로 둡니다.

### 실패 시나리오

원격에서 새 터미널 탭 열기 → pty_spawn 성공, 서버가 chanEnd(index 0) 전송 → 클라이언트는 Attached/Ended 상태로 남아 pty_attach를 보내지 않음 → 셸 프롬프트와 출력이 전혀 그려지지 않음(재연결이나 페이지 새로고침으로 attach 경로를 타야 보임). G2 QA 14행 "완료: spawn·attach·write…"보다 실제가 나쁩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

spawn 응답에서 session_id를 기록한 뒤 spawn 채널을 닫고 `attach()`를 호출합니다. spawn 채널의 End를 세션 종료로 해석하지 않습니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib remote_terminal_agent (spawn 응답 뒤 pty_attach 호출 수 1을 단언하는 검사 추가 후), 실제 서버로는 cargo test --manifest-path native/taide-native-app/Cargo.toml --features inspection --lib remote_terminal

### 반증 검증 사유

서버 remote-terminal.rs:101-117은 spawn sink를 move || drop(sink)로 넘기고, crates/taide-runtime/src/terminal_actions.rs:54가 세션을 만들기 전에 (ports.discard_initial_sink)()를 부르므로 spawn 채널은 데이터 없이 drop됩니다. 그러면 remote-ws.rs:114-120 ChannelEnd Drop이 index 0의 chanEnd를 보냅니다. 클라이언트 terminal_agent.rs:295-300은 spawn 채널을 session.channel로 두고, 384-387은 spawn 응답에서 attach=Attached로 둘 뿐 pty_attach를 보내지 않습니다. poll(694-698)은 End를 받으면 attach=Ended, channel=None으로 둡니다. 재부착 조건 needs_attach(258-262)는 NotAttempted일 때만 참이고, reconnect(736-748)는 Connected 이벤트에서만 불립니다. End와 응답이 어느 순서로 와도 새 터미널에는 attach가 걸리지 않습니다.

## base-protocol-4 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:619`
- 제목: 검색 채널 id가 Channels id 공간과 겹쳐 PTY·LSP 구독에 검색 frame이 섞임

### 근거

explorer-ui.rs:619-620 `let id = self.next_channel; self.next_channel = self.next_channel.saturating_add(1);`(0부터), channels.rs:128 `next_id: Some(1)`. 서버는 문자열 id를 그대로 씁니다(remote-ws.rs:125 `id.parse::<u32>().unwrap_or(0)`). 수신은 channels.rs:189-197 `self.subscriptions.get_mut(&channel_id)`로 id만 보고 넣고, 81-86행 `end()`는 `index >= next_index`면 `self.end_index = Some(index)`를 기록합니다.

### 실패 시나리오

터미널(구독 id 1)이 열려 있고 출력 frame을 3개 받은 상태에서 두 번째 검색(검색 id 1) 실행, 결과 batch 10개 → index 3인 검색 JSON이 터미널 구독에 끼어들어 실제 PTY index 3 frame이 `index < next_index`로 버려지고, 검색의 chanEnd(index 10)가 `end_index`로 기록되어 터미널 구독이 index 10에서 종료됨 → 터미널 출력 유실과 조기 종료. LSP 채널도 같습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

모든 채널 id를 `Channels::open()` 한 곳에서 발급합니다(base-protocol-1의 수정과 같이).

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib channels (같은 id로 두 스트림을 넣는 재현 검사 추가 후)

### 반증 검증 사유

explorer-ui.rs:619-620은 검색 id를 0부터 발급하고 channels.rs:128 Channels는 1부터 발급하므로 두 번째 검색(id 1)은 첫 PTY/LSP 구독(id 1)과 겹칩니다. 서버는 받은 문자열 id를 그대로 씁니다(remote-ws.rs:125). BrowserShell::poll(browser-shell.rs:90-93)은 모든 채널 frame을 Channels::dispatch로 보내고, dispatch는 channel_id만 보고 구독을 고릅니다(channels.rs:176·190). 그래서 검색 JSON이 터미널 구독의 index 칸을 차지하고(push 68-79: index < next_index이면 실제 PTY frame이 버려짐), 검색 chanEnd는 end()(81-86)로 end_index를 기록해 터미널 구독을 일찍 끝냅니다. terminal_agent poll(699-702)은 JSON 메시지를 무시하지만 index는 이미 소비된 뒤입니다.

## base-protocol-8 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/tests/lsp-d4.rs:79`
- 제목: LSP·터미널 검사가 실제 서버가 보내지 않는 형태의 채널 입력으로 통과

### 근거

tests/lsp-d4.rs:79 `lsp.message(&key, &json!({"jsonrpc":"2.0","id":1,"result":{}}))`는 객체를 직접 넣지만 실제 frame은 JSON 문자열입니다(remote-lsp.rs:122). terminal_agent.rs:1011-1015 `state.response(1, &Ok(...json!("term-9")))` 뒤 `ports.push(channel, b"hello")`는 spawn 채널에 바이트를 넣지만 실제 서버는 spawn sink를 drop합니다(remote-terminal.rs:114 `move || drop(sink)`).

### 실패 시나리오

base-protocol-2·3의 계약 불일치가 있어도 `started()` 기반 LSP 검사 전부와 `채널_바이트는_코어_화면으로_들어가고_키입력은_pty_write로_나간다`가 통과함. QA D4·G2의 통과 수가 실제 왕복을 보장하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

fake를 서버 형태에 맞춥니다(LSP는 문자열 payload, PTY는 spawn 채널 즉시 End 후 attach 채널로 데이터).

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --no-fail-fast

### 반증 검증 사유

tests/lsp-d4.rs:79의 started()는 lsp.message에 json!({...}) 객체를 직접 넣습니다. 실제 frame은 remote-lsp.rs:122 때문에 JSON 문자열이므로 base-protocol-2를 잡지 못합니다. 같은 파일 85-86행은 보내는 쪽 message를 문자열로 파싱하니, 받는 쪽만 형태가 다릅니다. terminal_agent.rs:1011-1015 검사는 spawn 응답 뒤 spawn 채널(state.session().channel)에 ports.push(channel, b"hello")로 바이트를 넣지만, 실제 서버는 spawn sink를 drop합니다(remote-terminal.rs:114, terminal_actions.rs:54). 두 검사 모두 실제 서버 계약과 다른 입력으로 통과합니다.

## base-protocol-14 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1222`
- 제목: LSP 세션 정지와 연결 끊김 때 채널 구독·검색 채널 매핑이 정리되지 않음

### 근거

browser-editor.rs:1220-1224 `calls.extend(self.lsp.stop_session(&closed.key));`는 세션만 지우고 `close_channel`을 부르지 않습니다(`close_channel` 호출처는 terminal_agent.rs뿐). channels.rs:205-207은 `take`가 불릴 때만 끝난 구독을 지우는데, 세션이 지워진 뒤에는 `flush_lsp_channels`(1258행 `self.lsp.keys()`)가 그 채널을 더는 drain하지 않습니다. explorer-ui.rs:544-549 `disconnected()`는 `channels` map을 비우지 않습니다.

### 실패 시나리오

LSP 탭을 열고 닫기를 반복 → 닫을 때마다 End와 잔여 메시지가 든 `Subscription`이 `Channels.subscriptions`에 남아 재연결 전까지 누적.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`stop_session`이 돌려준 채널 id로 `close_channel`을 부르고, `ExplorerUi::disconnected`에서 `channels`를 비웁니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib channels

### 반증 검증 사유

editor.rs:1047-1056 stop_session은 세션을 지우고 lsp_stop 호출만 돌려줍니다. browser-editor.rs:1220-1227도 close_channel을 부르지 않습니다(close_channel 호출처는 terminal_agent.rs뿐). 세션이 지워지면 flush_lsp_channels(1258)가 그 채널을 drain하지 않습니다. 그래서 서버가 sink를 drop하며 보낸 End가 Channels.subscriptions에 남고, channels.rs:205-207의 정리는 take가 불릴 때만 일어납니다. 남은 구독은 Channels::disconnect(155-159)에서만 지워집니다. ExplorerUi::disconnected(explorer-ui.rs:544-549)도 channels map을 비우지 않습니다. 누수 규모가 작아 low가 맞습니다.

## editor-lsp-ai-1 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:902`
- 제목: LSP 채널 메시지는 JSON 문자열로 오는데 LspState::message는 객체로 가정해 initialize 응답을 영영 인식하지 못함

### 근거

서버 native/taide-native-app/src/remote-lsp.rs:121-125 `move |message: &str| { let Ok(body) = serde_json::to_string(message) ...; channel(ResponseBody::Json(body)) }` 는 LSP 본문을 JSON 문자열 리터럴로 한 번 더 감쌉니다. remote-ws.rs:137-139 `let message = serde_json::from_str(&text).unwrap_or(Value::Null); channel_json_frame(id, index, message)` 이므로 프레임의 message는 `Value::String("{\"jsonrpc\":...}")` 입니다. 서버 자체 검사 remote-lsp-tests.rs:217-221 도 `panic!("LSP channel must send JSON strings")`, `serde_json::from_str::<String>(&body)` 로 문자열임을 고정하고, 원본 TS는 lsp-session-registry.ts:300 `activeClient.handleMessage(JSON.parse(raw))` 로 다시 파싱합니다. 클라이언트는 browser-editor.rs:1264-1271 에서 `ChannelMessage::Json(value)` 를 그대로 `self.lsp.completion_response(&key, &value)` / `self.lsp.message(&key, &value)` 에 넘기고, editor.rs:912·924 는 `message.get("method")`, `message.get("id").and_then(Value::as_i64) == Some(1)` 로만 읽습니다. `Value::String` 에 대한 `get` 은 항상 None 입니다. 문자열을 다시 파싱하는 코드는 editor.rs·browser-editor.rs 어디에도 없습니다.

### 실패 시나리오

Rust/TS 파일 탭을 연다 → lsp_spawn 성공, initialize 전송 → 서버 응답이 문자열 값으로 도착 → `session.initialized` 가 false로 남음 → open_document 가 `!session.initialized` 로 None → didOpen·didChange 미전송, publishDiagnostics 무시, CompletionHandle/DefinitionHandle::available() 이 false. 진단·완성·정의 이동 전체가 실제 진입점에서 동작하지 않습니다. tests/lsp-d4.rs:79 는 `lsp.message(&key, &json!({"jsonrpc":"2.0","id":1,"result":{}}))` 처럼 이미 파싱된 객체를 넣어 통과합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

flush_lsp_channels 에서 `Value::String(raw)` 이면 `serde_json::from_str::<Value>(&raw)` 로 파싱한 뒤 넘기고(객체도 허용), 파싱 실패는 버립니다. 검사는 서버가 실제로 보내는 문자열 모양으로 구동합니다.

### 확인 명령 제안

lsp-d4.rs 에 `Channels::dispatch(Delivery::ChannelJson{message: Value::String(json!({"jsonrpc":"2.0","id":1,"result":{}}).to_string())})` 를 drain 해 BrowserEditor 경로와 같은 방식으로 넘긴 뒤 initialized 알림이 나오는지 단언하는 검사를 추가하고 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked` 실행. 실기: 브라우저에서 .rs 탭을 열고 서버 로그에 didOpen 도달 여부 확인.

### 반증 검증 사유

서버 remote-lsp.rs:121-125 는 `serde_json::to_string(message)`(message: &str)로 LSP 본문을 JSON 문자열 리터럴로 한 번 더 감싸고, remote-ws.rs:137-139 는 `serde_json::from_str(&text)` 결과를 그대로 channel_json_frame 에 넣으므로 프레임 message 는 Value::String 입니다. remote-lsp-tests.rs:218-221 도 문자열임을 고정합니다. 클라이언트 channels.rs:169 는 그 값을 ChannelMessage::Json(message) 로 그대로 넘기고, browser-editor.rs:1264-1273 은 다시 파싱하지 않고 completion_response/message 에 넘깁니다. editor.rs:912·923-925 의 `message.get("method")`, `message.get("id")` 는 Value::String 에서 항상 None 이라 initialized 가 true 로 바뀌지 않습니다. 그 결과 open_document(941행 `!session.initialized`)가 None 이 되고, CompletionHandle/DefinitionHandle::available(259·551행)도 false 입니다. src 전체에서 문자열을 다시 파싱하는 코드는 terminal_agent.rs:464 뿐입니다.

## terminal-agent-1 (confirmed, critical, unwired)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:295`
- 제목: 원격에서 새로 spawn한 터미널은 출력을 한 바이트도 받지 못함: 서버가 pty_spawn의 onData 채널을 바로 버리는데 클라이언트는 그 뒤 pty_attach를 보내지 않음

### 근거

terminal_agent.rs:284-307은 pty_spawn에 `"onData": channel.argument()`를 보내고 `session.channel = Some(channel.id())`로 둡니다. 384-392는 응답이 오면 `session.attach = AttachState::Attached`로만 바꾸고 pty_attach는 보내지 않습니다. 서버 쪽 crates/taide-runtime/src/terminal_actions.rs:54는 `(ports.discard_initial_sink)();`이고, native/taide-native-app/src/remote-terminal.rs:114는 `move || drop(sink)`, src-tauri/src/domain/terminal/commands.rs:237은 `discard_initial_sink: move || drop(on_data)`입니다. 싱크가 버려지면 native/taide-native-app/src/remote-ws.rs:114-120의 `impl Drop for ChannelEnd`가 index 0으로 End를 보냅니다. 그러면 poll 694-698이 `session.channel = None; session.attach = AttachState::Ended;`로 바꾸고, ensure 258-262는 `attach == NotAttempted`일 때만 다시 attach합니다. 원본 TS(terminal-session.tsx:147-150)도 spawn 때는 `() => undefined`를 넘기고, 출력은 그 뒤 attachPty(318행)로 받습니다.

### 실패 시나리오

브라우저에서 새 터미널 탭을 엽니다(sessionId "") → pty_spawn 성공 → 서버가 spawn 채널을 End로 닫음 → 클라이언트는 Attached/Ended 상태로 멈추고 pty_attach를 보내지 않음 → 화면은 끝까지 비어 있습니다. 그래도 session_id가 기록돼 있어서 키 입력은 pty_write로 셸에 그대로 실행됩니다. 사용자는 결과를 못 본 채 명령을 실행하게 됩니다. 연결이 끊겼다 다시 붙어서 reconnect가 돌 때에야 화면이 나옵니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

pty_spawn 응답을 받으면 spawn 채널을 닫고, 새 채널로 pty_attach를 보내 subscription을 기록합니다. spawn 응답 처리에서 Attached로 바로 올리지 않습니다.

### 확인 명령 제안

FakePorts가 pty_spawn 직후 그 채널에 End를 넣도록 바꾼 뒤, spawn 응답 뒤에 pty_attach가 1회 나가는지 단언하는 검사를 추가해 실행: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked -- remote_terminal_agent --test-threads=1. 기존 검사 `채널_바이트는_코어_화면으로_들어가고_키입력은_pty_write로_나간다`(1002행)는 실제 서버가 쓰지 않는 spawn 채널에 바이트를 넣고 있어 이 결함을 가립니다.

### 반증 검증 사유

terminal_agent.rs:277-307은 pty_spawn에 onData 채널을 넘기고 session.channel로 저장합니다. 서버는 crates/taide-runtime/src/terminal_actions.rs:54의 discard_initial_sink를 부르고, native/taide-native-app/src/remote-terminal.rs:114가 `move || drop(sink)`로 sink를 버립니다. remote-ws.rs:108-121의 ChannelEnd Drop이 End 프레임을 보내므로 poll(694-698)이 channel=None, attach=Ended로 바꿉니다. spawn 응답 처리(384-388)는 Attached로만 올리고 pty_attach는 보내지 않습니다. ensure(258-262)는 attach==NotAttempted일 때만 attach하며, 이미 세션이 있으면 234행에서 건너뜁니다. 원본 terminal-session.tsx:147-150도 spawn에는 `() => undefined`를 넘기고 출력은 attachPty로 받습니다. spawn 직후 attach하는 경로는 remote-web 어디에도 없습니다. 기존 검사(1002-1026행)가 서버가 쓰지 않는 spawn 채널에 바이트를 넣어 결함을 가립니다. G2 QA 5절 2번은 spawn 채널이 구독 id를 주지 않는다는 점만 적었고 출력이 오지 않는 문제는 적지 않았습니다.

## explorer-search-2 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:614`
- 제목: search_run 채널을 B2 채널 레지스트리에 등록하지 않고 자체 id를 써서 검색 결과가 원격에 오지 않고, 다른 채널과 id가 겹침

### 근거

explorer-ui.rs:614-623 `open_search_channel`은 `let id = self.next_channel;`(0부터 시작)로 자체 id를 만들고, remote-surfaces.rs:770은 `"onMatch": format!("__CHANNEL__:{channel}")`로 이 id를 보냅니다. browser-shell.rs:89-95 `BrowserShell::poll`은 모든 `Delivery::ChannelJson | ChannelBinary | ChannelEnd`를 `self.channels.dispatch(delivery); continue;`로 가로채고 상위로 넘기지 않습니다. channels.rs:189-192 `push`는 등록되지 않은 id면 `return false`로 frame을 버립니다(레지스트리 id는 channels.rs:128에서 1부터 시작). 그래서 browser-editor.rs:2298-2307의 `BrowserEvent::Frame(Delivery::ChannelJson…)` → `self.explorer.channel_json` 분기는 실행될 수 없는 코드입니다. 사양 6절 E3 행은 B2 채널에 의존하라고 적었습니다.

### 실패 시나리오

원격에서 검색어를 입력하고 Enter → 서버가 `__CHANNEL__:0`으로 매치 batch를 보내지만 셸 레지스트리에 0번 구독이 없어 버려짐 → 결과가 하나도 표시되지 않습니다. 두 번째 검색은 id 1을 쓰는데, 레지스트리 1번이 이미 LSP나 터미널 구독이면 검색 frame과 ChannelEnd가 그 구독 큐로 들어갑니다. 그러면 그 구독의 index가 꼬이거나 일찍 끝날 수 있습니다(가능성 판단). ExplorerUi.channels 맵은 ChannelEnd를 받지 못해 검색마다 항목이 쌓입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`workbench.shell_mut().open_channel()`로 구독을 받아 `argument()`를 onMatch에 넣고, 매 poll에 `drain_channel(id)`로 batch를 `Streams`에 옮기세요. End를 받으면 정리하세요. browser-editor의 죽은 ChannelJson 분기는 지우세요.

### 확인 명령 제안

BrowserShell에 ChannelJson frame을 주입하는 host 검사로 Streams에 batch가 쌓이는지 단언: `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --no-fail-fast`

### 반증 검증 사유

explorer-ui.rs:614-623 open_search_channel이 next_channel(0부터)을 자체 id로 쓰고 remote-surfaces.rs:770이 `__CHANNEL__:{id}`로 서버에 보냅니다. browser-shell.rs:89-95 poll은 ChannelJson/Binary/End를 channels.dispatch로 가로채고 continue하며, channels.rs:189-192 push는 미등록 id면 false로 버립니다. 레지스트리 id는 channels.rs:128에서 1부터 시작하므로 0번은 영원히 미등록이고, 1번 이상은 LSP·터미널 구독과 충돌할 수 있습니다. browser-editor.rs:2298-2307의 ChannelJson/ChannelEnd 분기는 도달 불가 코드입니다. 검색 결과가 원격에 표시되지 않습니다.

## explorer-search-5 (confirmed, high, unwired)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:773`
- 제목: search_run 응답을 추적하지 않아 Panel.finish가 불리지 않고 검색이 영원히 Running에 머묾

### 근거

remote-surfaces.rs:773 `if self.actions.invoke(call.command, call.args).is_err() && …`는 성공 seq를 버리고, explorer-ui.rs:390 `sent()`는 SearchRun을 무시합니다. search-panel.rs:380-402 `finish`만 status를 Completed나 Failed로 바꾸고, :1143-1163 Running이면 `search.searching` 스피너를 그립니다. :412-429 flush는 Running인 동안 계속 `Some(RESULT_FLUSH_INTERVAL)`을 돌려줘 재그리기를 예약합니다. 데스크톱은 domains/explorer_search.rs:801 `panel.finish(&state.search_streams, generation, result)`를 부릅니다.

### 실패 시나리오

원격 검색 실행 → 서버 응답(총 매치 수나 정규식 오류)이 와도 패널은 Running에 머묾 → 'Searching…' 스피너가 계속 돌고, 매치 수·결과 없음·잘림 경고·실패 메시지가 나오지 않습니다. 잘못된 정규식 오류도 사용자에게 알려지지 않습니다. 탭이 열려 있는 동안 계속 재그리기를 합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

search_run seq를 (slot, generation)과 함께 pending에 넣고, 응답에서 `panel.finish(streams, generation, result.map(total))`를 부른 뒤 실패를 toast로 알리세요.

### 확인 명령 제안

SearchRun 뒤 Ok 응답을 넣고 `panel.status()==Completed`(native-host 노출 API)를 단언하는 host 검사

### 반증 검증 사유

remote-surfaces.rs:773은 search_run invoke의 seq를 버리고 explorer-ui.rs:390 sent()도 SearchRun을 무시합니다. remote-web에는 `.finish(` 호출이 Panel에 대해 없습니다(rg 확인). search-panel.rs:380-402 finish만 Running을 Completed/Failed로 바꾸고(start_run 457이 Running으로 둠), flush(412-429)는 Running인 동안 계속 재그리기를 예약합니다. 따라서 검색이 완료·실패해도 스피너가 계속 돌고 정규식 오류도 알려지지 않습니다. 2번과 합쳐지면 검색 기능 전체가 무의미해집니다.

## explorer-search-20 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:116`
- 제목: Request::SearchCancel을 만드는 곳이 없어 view 전환·slot 폐기 때 서버 검색을 멈추지 않음

### 근거

explorer-ui.rs:116-118·198-201에 SearchCancel 변형과 call이 있지만 생성 지점이 없습니다. discard()(368-372)는 slot을 통째로 지우고 실행 중인 Panel의 세션을 취소하지 않습니다. 데스크톱은 domains/explorer_search.rs:1746-1750(Search view를 떠날 때 `panel.running_session()`)과 2320-2329(discard)에서 CancelSearch를 보냅니다.

### 실패 시나리오

큰 저장소에서 원격 검색 실행 중 Files view로 전환하거나 slot이 오류 경계로 폐기됨 → 서버 검색이 끝까지 돌며 CPU·채널 frame을 계속 씁니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

view가 Search가 아니게 되거나 discard될 때 `running_session()`이 있으면 SearchCancel을 보내고 Streams::forget을 부르세요.

### 확인 명령 제안

view를 Files로 바꾼 다음 프레임 요청에 search_cancel이 있는지 단언

### 반증 검증 사유

remote-web에서 SearchCancel은 explorer-ui.rs:116·198·391(정의·call·sent의 무시 분기)에만 나오고 생성 지점이 없습니다(rg 확인). discard()(368-372)는 slot만 지우며 running_session() 취소를 보내지 않습니다. 데스크톱은 view 이탈과 discard에서 취소를 보냅니다. 다만 2번 때문에 결과가 어차피 전달되지 않아 실사용 영향은 서버 자원 낭비로 한정되어 low로 둡니다.

## test-quality-1 (confirmed, critical, unwired)

- 위치: `native/taide-remote-web/src/browser-shell.rs:89`
- 제목: 원격 검색 결과 채널 프레임이 소비자에 도달하지 않아 검색 기능 전체가 동작하지 않고 채널 id 도 충돌함

### 근거

browser-shell.rs:89-95 BrowserShell::poll 은 Delivery::ChannelJson|ChannelBinary|ChannelEnd 를 전부 self.channels.dispatch(delivery) 에 넣고 continue 하므로 호출자 이벤트 목록에 돌려주지 않습니다. browser-workbench.rs:503 은 self.shell.poll() 결과만 받고, browser-editor.rs:2093 은 self.workbench.poll() 결과만 받습니다. 그런데 browser-editor.rs:2298-2307 은 Delivery::ChannelJson/ChannelEnd 를 받아 self.explorer.channel_json/channel_end 를 부르므로 이 두 arm 은 도달할 수 없습니다. 검색 채널 id 는 explorer-ui.rs:614-623 open_search_channel 이 자체 카운터 next_channel(기본 0)로 발급하며 Channels 레지스트리(channels.rs:126-142, id 1부터)에 등록되지 않습니다. rg 'channel_json|drain_channel' 으로 확인해도 검색 채널을 drain 하는 곳이 없습니다. E3 QA 문서 51행과 60행은 search_run 채널·스트림의 remote 검사가 없다고 인정하지만, 같은 문서 47-48행과 기능표 remote-explorer-3 은 '채널 결과를 Streams 에 넣습니다'라고 적어 구현된 것처럼 보입니다.

### 실패 시나리오

원격 브라우저에서 Search 패널로 검색하면 search_run 이 __CHANNEL__:0 으로 나가고 서버가 결과 배치를 채널 0 으로 보냅니다. Channels::dispatch 가 미등록 id 라 false 를 돌려 프레임을 버리고 Streams 는 비어 결과 목록이 항상 비어 있습니다. 두 번째 검색부터 id 가 1,2,3 이 되어 터미널·LSP 가 쓰는 채널 1,2,3 과 겹칩니다. 서버가 같은 id 로 보낸 검색 배치와 End 가 터미널·LSP 구독의 index 순서 큐에 섞입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

검색 채널도 workbench.shell_mut().open_channel() 로 단일 id 공간에서 발급하고 poll 에서 drain_channel 로 비워 ExplorerUi::channel_json 에 넘깁니다. 그 경로의 호스트 검사를 추가하고 E3 QA 문서의 판정을 정정합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml 에 BrowserEditor 가 search_run 으로 발급한 채널 id 에 Delivery::ChannelJson 을 주입하고 ExplorerUi 의 Streams 에 배치가 쌓이는지 단언하는 검사를 추가합니다. 현재 구조에서는 실패해야 합니다.

### 반증 검증 사유

browser-shell.rs:89-95 의 poll 은 ChannelJson/ChannelBinary/ChannelEnd 를 self.channels.dispatch 에 넣고 continue 하므로 호출자에게 가지 않습니다. browser-workbench.rs:503 과 browser-editor.rs:2093 은 이 poll 결과만 받으므로 browser-editor.rs:2298-2307 의 explorer.channel_json/channel_end arm 에는 도달하지 않습니다. 검색 채널 id 는 explorer-ui.rs:614-623 open_search_channel 이 next_channel(Default 0)로 발급하고, remote-surfaces.rs:755-777 이 이 값으로 __CHANNEL__:{id} 를 보냅니다. Channels 레지스트리(channels.rs:126-142, id 1부터 open 으로 등록)에는 등록되지 않습니다. 그래서 첫 검색(id 0)은 channels.rs:189-192 에서 false 로 버려지고, 두 번째부터 id 1,2,.. 는 터미널·LSP 가 open_channel 로 받은 id(browser-editor.rs:1179, 2120, terminal_agent.rs:277,330)와 겹쳐 그 구독 큐에 섞입니다. ExplorerUi::channel_json 이 실제로 불리는 경로는 없습니다.

## test-quality-15 (confirmed, low, security)

- 위치: `native/taide-remote-web/src/channels.rs:67`
- 제목: 채널 구독의 대기 맵과 end_index 에 상한이 없어 서버 index 가 크게 앞서면 메모리가 무제한 증가

### 근거

channels.rs:67-73 Subscription::push 는 index > next_index 이면 상한 없이 self.pending.insert(index, message) 합니다. 빠진 앞선 index 가 오지 않으면 영원히 쌓입니다. 검사 263-287, 290-329 는 정상 순서 뒤섞임만 다룹니다. 채널 프레임 크기·개수 제한 검사는 없습니다.

### 실패 시나리오

서버 또는 중간 프록시가 index 0 을 보내지 않고 1..N 을 계속 보내면 브라우저 wasm 메모리가 N 에 비례해 늘다가 탭이 죽습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

pending 개수·바이트 상한을 두고 초과하면 구독을 실패 종료합니다.

### 확인 명령 제안

index 0 없이 10만 개 프레임을 주입했을 때 pending 크기에 상한이 있고 구독이 종료되는지 단언합니다.

### 반증 검증 사유

channels.rs:67-73 Subscription::push 는 index > next_index 이면 상한 없이 pending.insert 합니다. 빠진 index 가 오지 않으면 계속 쌓이고 개수·바이트 상한도 없습니다. 다만 상대는 인증된 사용자 자신의 IDE 서버라, 악의적인 서버나 프록시가 전제된 낮은 위험입니다.
