# rw-fix-terminal / session: 원격 터미널 세션 수명

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 8건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## terminal-agent-4 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:690`
- 제목: 64KiB를 넘는 채널 조각을 나누지 않고 core.advance에 넣어 attach replay와 대량 출력이 통째로 버려짐

### 근거

terminal_agent.rs:690은 `if let Err(error) = session.core.advance(&bytes)`로 조각을 그대로 넣습니다. emulator/src/lib.rs:371-373은 `if bytes.len() > self.limits.feed_bytes { return Err(invalid("terminal feed exceeds its chunk limit")); }`이고 기본 feed_bytes는 64KiB(36행)입니다. 서버 replay는 crates/taide-terminal/src/session.rs:41-47에서 scrollback ring(기본 2MiB, taide-model terminal.rs:10)을 front/back 반쪽 단위 한 조각씩 sink로 보내고, remote-ws.rs:141-142가 그 조각을 frame 하나로 만듭니다. 실시간 출력도 crates/taide-infra/src/pty.rs:511-515의 batch가 64KiB 이상에서 flush하므로 64KiB를 넘는 조각이 생깁니다. 데스크톱은 native/taide-native-terminal/src/session.rs:374-375에서 `bytes.chunks(feed_limit)`로 나눕니다.

### 실패 시나리오

출력이 64KiB 넘게 쌓인 기존 터미널 탭을 원격에서 엽니다 → pty_attach replay 조각이 수백 KiB → advance가 Err → 이전 history가 전혀 보이지 않고 failure 문자열만 남습니다(화면에는 표시되지 않음). `cat big.log`처럼 출력이 많으면 64KiB를 넘는 조각마다 통째로 사라져, 화면 내용과 escape 상태가 어긋납니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

poll에서 `bytes.chunks(session.core.feed_limit())`로 나눠서 넣습니다.

### 확인 명령 제안

FakePorts.push로 200KiB 바이트(마지막에 표식 문자열)를 넣고 poll한 뒤 screen_text에 표식이 있는지 단언하는 검사 추가 후: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked -- remote_terminal_agent --test-threads=1

### 반증 검증 사유

terminal_agent.rs:690은 채널 조각을 나누지 않고 core.advance에 넣습니다. emulator/src/lib.rs:36의 DEFAULT_FEED_BYTES는 64KiB이고, 370-373행은 길이가 이를 넘으면 Err를 반환합니다. 데스크톱은 native/taide-native-terminal/src/session.rs:374-375에서 feed_limit으로 chunks를 나누지만 remote-web에는 chunks나 feed_limit 사용이 없습니다. 서버 replay는 crates/taide-terminal/src/session.rs:41-47에서 scrollback ring의 front/back 반쪽을 한 조각씩 보내고, remote-terminal.rs:124가 그것을 프레임 하나로 만듭니다. ring이 64KiB를 넘으면 해당 조각 전체가 버려집니다. 실시간 출력도 pty.rs:16·410-411·513의 배치가 최대 약 128KiB까지 커질 수 있습니다.

## terminal-agent-5 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:182`
- 제목: attach와 spawn 대기 중의 크기 변화를 PTY에 알리지 않음(원본은 handleReady에서 resize, spawn 뒤 크기 재확인)

### 근거

pty_resize는 182-195의 `if session.size.columns != columns || session.size.rows != rows` 분기에서만 나갑니다. session.size는 ensure 235·246행에서 현재 크기로 초기화되므로 attach 직후에는 resize가 나가지 않습니다. 185행의 `if !session.session_id.is_empty()`는 spawn 응답 전 크기 변화를 버리고, 응답 처리(384-392)에서도 크기를 다시 맞추지 않습니다. 원본 src/widgets/terminal-pane/terminal-session.tsx:184-188은 sessionId가 있으면 `resizePty({ sessionId, cols, rows })`를 보내고, 172-173은 spawn 뒤 크기가 달라졌으면 resizePty를 보냅니다. G2 QA 5절 '원본과 다르게 둔 점'에 이 차이는 없습니다.

### 실패 시나리오

데스크톱(120x40)에서 만든 터미널 탭을 브라우저(80x24 그리드)에서 엽니다 → pty_attach만 나가고 PTY는 계속 120열 → 셸과 vim/htop이 120열로 그려 원격 화면에서 줄바꿈과 커서 위치가 틀어집니다. 사용자가 창 크기를 한 번 바꿔야 맞춰집니다. spawn 응답을 기다리는 동안 패널 크기가 바뀌어도 PTY는 처음 크기로 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

attach/spawn 응답에서 성공하면 현재 session.size로 pty_resize를 한 번 보냅니다.

### 확인 명령 제안

attach 응답 뒤 pty_resize 호출이 현재 cols/rows로 1회 나가는지 단언하는 검사 추가 후: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked -- remote_terminal_agent --test-threads=1

### 반증 검증 사유

pty_resize는 terminal_agent.rs:182-195에서 session.size와 현재 크기가 다를 때만 나갑니다. ensure(235·246)는 session.size를 현재 크기로 초기화하므로 attach 직후에는 resize가 나가지 않습니다. 서버의 pty_attach(terminal_actions.rs:209-216)도 크기를 바꾸지 않습니다. 원본 terminal-session.tsx:184-188 handleReady는 sessionId가 있으면 resizePty를 보내고, 172-173은 spawn 뒤 크기가 달라졌으면 resizePty를 보냅니다. 원격은 185행에서 session_id가 비어 있을 때 resize를 버리고 size만 갱신하므로 spawn 대기 중 크기 변화가 영구히 사라집니다. G2 QA 5절에 이 차이는 없습니다. 창 크기를 다시 바꾸면 맞춰지므로 high가 아닌 medium으로 조정합니다.

## terminal-agent-7 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:736`
- 제목: 재연결 때 코어를 비우지 않은 채 재attach해서 scrollback replay가 기존 화면 뒤에 한 번 더 쌓임

### 근거

disconnected(725-734)는 channel·subscription만 지우고 `session.core`는 그대로 둡니다. reconnect(736-749)는 같은 Session으로 attach합니다. 서버 attach는 crates/taide-terminal/src/session.rs:39-47에서 preamble `\x1b[0m`과 ring 전체를 replay합니다. 원본 terminal-session.tsx:414는 `<TerminalPane key={remoteConnectionRevision}>`로 재연결 때마다 새 xterm을 만듭니다. 검사 `재연결은_살아있는_세션에_새_채널로_다시_attach한다`(1070-1094)는 pty_attach 호출 수만 세고 화면 내용은 확인하지 않습니다.

### 실패 시나리오

원격 터미널에 'hello' 출력이 있는 상태에서 네트워크가 잠깐 끊겼다 붙음 → reconnect → replay 'hello'가 같은 코어에 다시 들어감 → 화면과 history에 이전 출력이 두 번 보이고, 이후 출력도 그 아래에 이어집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

reconnect로 재attach하기 전에 해당 Session의 TerminalCore를 같은 크기·history로 새로 만듭니다(원본의 remount와 같게).

### 확인 명령 제안

poll로 'hello'를 넣고 disconnected→reconnect 뒤 새 채널에 'hello'를 replay했을 때 screen_text에서 'hello'가 한 번만 나오는지 단언하는 검사 추가 후 remote_terminal_agent 검사 실행

### 반증 검증 사유

disconnected(725-734)는 channel, subscription, pending만 지우고 session.core는 그대로 둡니다. reconnect(736-749)는 같은 Session으로 attach합니다. browser-editor.rs:2096-2097은 Connected마다 terminals.reconnect를 부르고, 2151은 Disconnected에서 disconnected를 부릅니다. State는 BrowserEditor가 계속 들고 있습니다(183행). 서버 attach(crates/taide-terminal/src/session.rs:35-47)는 preamble과 ring 전체를 다시 보내므로 기존 화면 위에 이전 출력이 한 번 더 쌓입니다. 원본은 remoteConnectionRevision key로 xterm을 새로 만듭니다. 검사 1070-1094는 pty_attach 호출 수만 셉니다.

## terminal-agent-9 (confirmed, medium, unwired)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:204`
- 제목: spawn·attach 실패, 코어 오류, 프로세스 종료를 화면에 보이지 않아 사용자는 빈 터미널만 봄(원본은 실패·종료 화면과 재시작 버튼)

### 근거

session.failure는 204·691·716·795·804행에서 쓰기만 하고, remote-web 전체에서 읽는 곳은 테스트(1395행)뿐입니다. AttachState::Ended/Failed도 show에 반영되지 않습니다. `terminal:exited`는 503-508에서 terminal_events 링버퍼에만 넣습니다. 원본 terminal-session.tsx:388-408은 failure와 exited 화면을 그리고 `terminal.restart` 버튼으로 다시 spawn합니다.

### 실패 시나리오

persisted 세션이 죽어 pty_attach가 NotFound로 실패하거나, 셸이 exit으로 끝나거나, 64KiB 초과 조각으로 advance가 실패함 → show는 마지막 그리드만 그리고 오류도 재시작 수단도 없음 → 사용자는 터미널이 멈춘 이유를 알 수 없고 탭을 닫았다 다시 여는 것 말고는 방법이 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

show에서 failure나 Ended/Failed 상태면 원본처럼 메시지와 재시작 버튼을 그립니다. 재시작은 session_id를 비우고 spawn을 다시 보냅니다. terminal:exited의 sessionId로 해당 세션을 Ended로 표시합니다.

### 확인 명령 제안

attach 실패 응답 뒤 show가 failure 메시지와 restart 버튼을 그리는지 egui 검사로 단언합니다.

### 반증 검증 사유

session.failure는 terminal_agent.rs 안에서 쓰기만 하고(204·387·415·691·716·795·804) 읽는 곳은 테스트(1395)뿐입니다. remote-web의 다른 파일에서도 읽지 않습니다. show(152-221)는 그리드만 그리고 failure, Ended, Failed 상태를 반영하지 않습니다. terminal:exited는 503-508에서 terminal_events 링버퍼에만 들어갑니다. 원본 terminal-session.tsx:388-408은 실패와 종료 화면을 그리고 restart 버튼을 줍니다. G2 QA 7절은 죽은 persisted 세션 때문에 탭을 다시 열어야 한다는 점을 일부 적었지만, 오류 표시와 재시작 부재는 기록하지 않았습니다.

## terminal-agent-10 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:725`
- 제목: spawn 응답 전에 연결이 끊기면 pending을 지워 탭이 영구히 빈 세션으로 남고, 서버의 셸은 고아가 됨

### 근거

disconnected(725-734)는 `self.pending.clear()`로 Pending::Spawn까지 지웁니다. 이 Session은 session_id가 ""이고 attach는 Pending에서 NotAttempted로 돌아갑니다. ensure 258-262의 needs_attach는 `!session.session_id.is_empty()`를 요구하고, 이미 Session이 있으면 spawn하지 않습니다(234행). reconnect 740행도 session_id가 빈 세션은 거릅니다.

### 실패 시나리오

새 터미널 탭을 연 직후 pty_spawn 응답 전에 WS가 끊김 → 서버는 셸을 만들었지만 layout_set_terminal_session이 나가지 않음 → 재연결 뒤 이 탭은 spawn도 attach도 하지 않는 빈 화면 → 서버의 셸은 아무도 참조하지 않는 고아로 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

disconnected에서 session_id가 비어 있는 Session은 제거하거나 spawn 재시도 상태로 표시해, 다음 ensure가 다시 spawn하게 합니다.

### 확인 명령 제안

ensure(sessionId "")→disconnected→reconnect→ensure 뒤 pty_spawn이 2회 나가는지 단언하는 검사 추가 후 remote_terminal_agent 검사 실행

### 반증 검증 사유

disconnected(725-734)는 pending.clear()로 Pending::Spawn까지 지웁니다. 해당 Session은 session_id가 ""이고 attach는 NotAttempted로 돌아갑니다. ensure는 세션이 이미 있으면 spawn을 다시 보내지 않고(234행), needs_attach는 session_id가 비어 있지 않아야 합니다(258-262). reconnect 필터(740)도 빈 session_id를 거릅니다. 그래서 탭이 영구히 빈 세션으로 남습니다. 서버가 요청을 이미 처리했다면 셸은 layout에 기록되지 않은 고아가 됩니다. 요청 도달 여부에 따라 달라지는 시점의 경쟁 조건이라 발생 빈도는 낮습니다.

## terminal-agent-11 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:1059`
- 제목: resize 검사가 State의 resize 경로를 거치지 않고, 검사가 직접 보낸 pty_resize 인자를 그대로 단언함

### 근거

`resize는_pty_resize로_인자를_보내고_attach는_subscription을_기록한다`의 1054-1066행은 `state.sessions.get_mut("tab-1").unwrap().size = ...;` 뒤에 `let _ = ports.invoke("pty_resize", json!({"sessionId": session_id, "cols": 100, "rows": 30}));`로 검사가 직접 호출하고, `assert_eq!(resize["cols"], json!(100));`로 자기가 넣은 값을 확인합니다. State::show의 resize 분기(182-195)는 실행되지 않습니다. G2 QA 64행은 이 검사를 'attach 구독·resize 인자' 근거로 셉니다.

### 실패 시나리오

show의 resize 분기를 지우거나 인자 이름을 틀리게 바꿔도(예: "columns") 이 검사는 계속 통과합니다. terminal-agent-5의 attach 뒤 resize 누락도 잡지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

egui Context로 show를 서로 다른 rect 크기로 두 번 호출하고, State가 보낸 pty_resize 인자를 단언합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked -- remote_terminal_agent --test-threads=1 (검사 수정 뒤)

### 반증 검증 사유

terminal_agent.rs:1054-1066에서 검사가 sessions.get_mut(...).size를 직접 바꾸고 ports.invoke("pty_resize", ...)를 직접 호출한 뒤, 자기가 넣은 cols=100과 rows=30을 단언합니다. State::show의 resize 분기(182-195)는 실행되지 않으므로 그 분기를 지우거나 인자 이름을 바꿔도 통과합니다. G2 QA 64행은 이 검사를 attach 구독과 resize 인자의 근거로 셉니다. 1002-1026 검사는 서버가 쓰지 않는 spawn 채널에 바이트를 넣어 finding 1을 가립니다.

## terminal-agent-15 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:234`
- 제목: 탭에 저장된 sessionId가 바뀌어도(데스크톱에서 재시작 등) 기존 Session을 그대로 써서 원격 탭이 옛 세션에 머묾

### 근거

ensure 234-257은 `if !self.sessions.contains_key(tab)`일 때만 request.session_id를 씁니다. 그 뒤로는 OpenRequest.session_id와 session.session_id가 달라도 비교하지 않습니다. reconnect 736-749도 옛 session.session_id로 attach합니다.

### 실패 시나리오

셸이 끝난 탭을 데스크톱에서 '재시작'함 → 탭의 sessionId가 새 값으로 바뀜 → 원격 탭은 옛 세션(Ended)을 계속 붙들어 새 셸 출력이 보이지 않습니다. reconnect해도 죽은 옛 id로 attach하다 실패합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

ensure에서 비어 있지 않은 request.session_id가 session.session_id와 다르면 옛 구독을 detach·close하고, 코어를 새로 만들어 새 id로 attach합니다.

### 확인 명령 제안

ensure("term-1") 뒤 ensure("term-2")를 호출했을 때 sessionId term-2로 pty_attach가 나가는지 단언하는 검사

### 반증 검증 사유

ensure(234-257)는 sessions.contains_key(tab)일 때 OpenRequest.session_id를 session.session_id와 비교하지 않고 바로 반환합니다. reconnect(736-749)도 옛 session.session_id로 attach합니다. 따라서 데스크톱에서 같은 탭을 재시작해 sessionId가 바뀌어도 원격 탭은 옛 세션에 머뭅니다. 데스크톱과 원격을 동시에 쓰고 세션이 교체될 때만 나타나므로 low입니다.

## terminal-agent-17 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:679`
- 제목: 동기화 출력(DEC 2026) 타임아웃 flush를 하지 않아, 끝 표시가 오지 않으면 화면이 갱신되지 않음

### 근거

remote-web에서 `flush_sync`, `flush_sync_outcome`, `sync_deadline` 사용이 0건입니다. emulator/src/lib.rs:395-397의 `sync_deadline()`과 382-393의 `flush_sync_outcome()`은 데스크톱에서 타이머로 부르는 API입니다(native/taide-native-terminal/src/session.rs:384 `flush_sync_if_due`). poll(679-706)은 advance만 부릅니다.

### 실패 시나리오

TUI(Claude Code 등)가 `ESC[?2026h`로 프레임을 시작한 뒤 Ctrl+C·크래시로 `ESC[?2026l` 없이 끝남 → vte가 이후 출력을 sync 버퍼(최대 2MiB)에 계속 쌓음 → 원격 화면이 멈춘 것처럼 보입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

show/poll에서 `session.core.sync_deadline()`이 지났으면 `flush_sync()`를 부릅니다.

### 확인 명령 제안

`\x1b[?2026hX`만 넣고 deadline 뒤 poll했을 때 screen_text에 X가 보이는지 단언하는 검사

### 반증 검증 사유

remote-web에는 flush_sync, flush_sync_outcome, sync_deadline 사용이 0건이고, poll(679-706)은 advance만 부릅니다. 데스크톱 native/taide-native-terminal/src/session.rs:384-403은 flush_sync_if_due에서 sync_deadline으로 타이머 flush를 합니다. emulator/src/lib.rs:382-397에 해당 API가 있습니다. DEC 2026 시작 뒤 종료 표시가 오지 않으면 이후 출력이 sync 버퍼에 쌓이고, 버퍼 한도에 닿기 전까지 화면이 갱신되지 않습니다. 종료 표시 없이 끝나는 경우가 드물어 low입니다.
