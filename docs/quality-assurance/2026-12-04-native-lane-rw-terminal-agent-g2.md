# rw-terminal-agent G2: 원격 터미널 탭과 PTY 배선

- 날짜: 2026-12-04
- lane: rw-terminal-agent (worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-terminal-agent`)
- 대상 ID: `remote-web-G2`
- 사양: `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 G2 행
- 선행: G1(`df089bdc`), B2 채널(`89913200`), G2A 화면 이동(`8b17fd20`)
- QA 묶음키: `g2`

## 1. 범위와 판정

G2의 완료 조건은 `pty_spawn`·`pty_attach`·`pty_write`·`pty_resize`·`pty_kill`·`pty_set_paused`·`pty_detach`, 재연결 재부착, 링크 해석입니다. 이번 실행은 그중 **동작하는 최소 경로**를 먼저 만들었습니다.

- 완료: spawn·attach·write·resize·kill·detach, 재연결 재부착, 탭 닫기/프로젝트 닫기 정리, 새 터미널 탭 열기, 화면 렌더·포커스 입력.
    - 갱신(2026-12-13, base-protocol-11): 3b5fdeef 시점에는 새 터미널의 출력이 그려지지 않았습니다. 서버는 `pty_spawn`의 onData를 버리고 그 채널에 End만 보내는데, 원격은 spawn 채널만 읽고 `pty_attach`를 보내지 않았습니다(base-protocol-3). rw-fix-protocol channels가 spawn 응답 뒤 `layout_set_terminal_session` → 새 채널 `pty_attach` 순서로 고쳤고, 근거 검사는 `remote_terminal_agent::tests::spawn_응답_뒤_새_채널로_pty_attach를_보내고_attach_채널_바이트를_그린다`입니다(QA `2026-12-13-native-lane-rw-fix-protocol-channels.md`).
    - 갱신(2026-12-13, rw-fix-terminal agent, terminal-agent-13): 위 "포커스 입력"도 3b5fdeef 시점에는 완료가 아니었습니다. 입력 검사는 `egui::Event::Text("a")` 한 건뿐이었고, 실제로는 Ctrl 조합이 모두 버려지고 Escape·Tab·방향키가 포커스를 옮겼습니다(3.3절 갱신). 지금의 근거는 input 묶음 검사 `원격_터미널은_브라우저_ctrl_c와_ime_확정을_pty로_보내고_포커스_중에만_ime_위치를_요청한다`·`포커스된_원격_터미널은_escape_방향키_tab을_pty로_보내고_포커스를_잃지_않는다`이고, 이 목록의 "완료"는 host 검사 기준입니다. 6절 브라우저 실기는 실행하지 않았습니다. QA `2026-12-13-native-lane-rw-fix-terminal-input.md`, `2026-12-13-native-lane-rw-fix-terminal-agent.md`.
- 남음: `pty_set_paused`, 링크 해석, 선택·스크롤·마우스 보고, 에이전트 배지. 사양의 G3와 후속 묶음입니다.
- 따라서 이 행은 **partial**입니다.

## 2. 원본 근거

- 원본은 xterm.js가 PTY 바이트를 직접 해석하고, 탭마다 persisted session이 살아 있으면 `pty_attach`, 없으면 `pty_default_options` → `pty_spawn`을 부릅니다(`src/widgets/terminal-pane/terminal-session.tsx` `handleReady`·`spawnWithMeasuredSize`·`handleResize`).
- 재연결 때 `useRemoteConnectionRevision`이 터미널을 다시 부착합니다(같은 파일과 사양 1.5절 7번).
- 서버 인자: `native/taide-native-app/src/remote-terminal.rs` 101~165행. `pty_spawn`은 `{"opts": PtySpawnOptions, "onData": "<channel>"}`, `pty_attach`는 `{"sessionId", "onData"}`, `pty_write`는 `{"sessionId", "data"}`, `pty_resize`는 `{"sessionId", "cols", "rows"}`, `pty_detach`는 `{"sessionId", "subscriptionId"}`입니다.
- 서버 응답: `pty_spawn`은 session id 문자열, `pty_attach`는 `PtyAttachResult { subscriptionId, replayBytes }`(`crates/taide-model/src/terminal.rs` 73~78행).

## 3. 구현

### 3.1 remote-terminal-agent `State`

`native/taide-remote-web/src/remote-domains/terminal_agent.rs`의 빈 `State`를 탭별 세션 관리자로 채웠습니다.

- `Ports` trait: `invoke`, `open_channel`, `drain_channel`, `close_channel`. `BrowserWorkbench`가 이 trait을 구현하고, host 검사는 `FakePorts`로 호출·채널을 기록합니다.
- `State { sessions: HashMap<tab id, Session>, pending: HashMap<seq, Pending> }`.
- `Session { session_id, core: TerminalCore, channel, subscription, size, failure }`.
- `ensure`가 탭의 persisted session id가 비어 있으면 `pty_spawn`, 있으면 `pty_attach`를 보냅니다. `pty_spawn` 응답의 session id를 탭에 기록하고 `layout_set_terminal_session`도 보냅니다.
- `poll`이 채널의 `Binary` 프레임을 `core.advance`로 넣고, `End`에서 구독을 지웁니다.
- `write`가 `pty_write`, `resize`(렌더 크기 변화)가 `pty_resize`를 보냅니다.
- `disconnected`가 채널·구독을 지우고 session id는 남깁니다. `reconnect`가 살아 있는 세션마다 새 채널로 `pty_attach`를 다시 보냅니다.
- `retain`이 현재 layout에 없는 탭의 세션을 `pty_detach`(구독이 있을 때)와 `pty_kill`로 정리합니다.
- `apply_intent`의 `Intent::NewTerminal`이 `layout_open_tab`에 `{"kind":"terminal","sessionId":"","cwd":null}`을 보냅니다. 제목은 원본 키 `terminal.title`입니다.

### 3.2 BrowserEditor 지속 상태와 렌더

- `BrowserEditor`에 `terminals: remote_terminal_agent::State`를 두어 프레임 사이에 세션을 유지합니다.
- `show_tab`의 `TabKind::Terminal` arm이 테마와 `settings.terminal_font_size`로 `taide_native_ui::terminal_surface::Appearance`를 만들고, `show_grid`로 그립니다. 클릭하면 포커스를 받고, 포커스 중 `encode_event`로 만든 바이트를 `pty_write`로 보냅니다.
- `poll`이 `terminals.poll`로 채널을 비우고, 연결 중일 때만 현재 layout의 탭 id와 대조해 `terminals.retain`을 부릅니다. `Connected`에서 `reconnect`, `Disconnected`에서 `disconnected`, `Response`에서 `terminals.response`를 먼저 처리합니다.
- 새 터미널 탭이 layout에 들어오면 첫 렌더에서 spawn합니다. 탭/프로젝트가 닫히면 retain이 detach/kill합니다.

### 3.3 키 입력

`taide_native_ui::terminal_surface::encode_event`(G2A에서 UI로 이동)를 씁니다. 문자·`Enter`·`Backspace`·`Tab`·`Escape`·방향키·`Home`/`End`/`PageUp`/`PageDown`/`Insert`/`Delete`/F1~F12와 Ctrl·Alt+문자를 `NativeInput`으로 바꿉니다. `Command` 조합은 브라우저 단축키를 위해 무시합니다.

갱신(2026-12-13, rw-fix-terminal input): 위 문단은 3b5fdeef 시점 코드와 달랐습니다. eframe web은 Ctrl에도 `command`를 세우므로 Ctrl 조합이 모두 버려졌고, 포커스 잠금이 없어 Escape·Tab·방향키가 포커스를 옮겼으며, IME 조합 입력은 받지 않았습니다. 지금은 `encode_events`·`InputState`(UI)와 `set_focus_lock_filter`(remote)로 데스크톱과 같은 조건을 씁니다. QA `2026-12-13-native-lane-rw-fix-terminal-input.md`.

## 4. 검증

| 검사 | 명령(요약) | 결과 |
| --- | --- | --- |
| remote-web host 전체 | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> -- --test-threads=1` | exit 0, 68 passed / 0 failed(새 검사 6건 포함) |
| remote-web wasm32 | `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| browser-probe wasm32 | `cargo check --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| UI lib | `cargo test --manifest-path native/taide-native-ui/Cargo.toml --lib --features native-host,inspection --locked --offline --target-dir <T> -- --test-threads=2` | exit 0, 390 passed |
| 앱 터미널 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <T> -- terminal --test-threads=2 --skip <휴지통 3건>` | exit 0, 82 passed / 1418 filtered |
| remote-web fmt | `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |
| UI fmt | `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | exit 0 |

새 host 검사 6건(`remote_terminal_agent::tests`): spawn 인자·onData 채널·sessionId 기록, 채널 바이트→코어 화면→pty_write, attach 구독·resize 인자, 재연결 재attach, NewTerminal intent, 탭 제거 시 detach/kill.

갱신(2026-12-13, rw-fix-terminal session): 위 "resize 인자" 검사는 검사가 직접 `pty_resize`를 보내고 자기 값을 확인해 `State::show`의 resize 분기를 지나지 않았습니다. `show`를 두 화면 크기로 부르고 서버 DTO로 단언하는 `show는_영역_크기가_바뀔_때만_바뀐_격자_크기로_pty_resize를_보내고_attach는_subscription을_기록한다`로 바꿨습니다. QA `2026-12-13-native-lane-rw-fix-terminal-session.md`.

UI 전체 test 바이너리 실행은 838 passed / 1 failed였고, 실패는 `tests/snippet-parser.rs`가 `node_modules`의 Monaco oracle을 찾지 못한 환경 실패입니다(이 lane 규칙이 제외하라고 명시한 검사). UI lib 390건은 별도로 통과했습니다.

lock 변화는 없습니다. G2A 커밋이 UI의 emulator 경로 의존을 이미 lock에 반영했고, 이번 실행은 `Cargo.toml`을 바꾸지 않았습니다.

### 4.1 G2 리뷰 수정 검증(2026-12-04)

리뷰 결함 2건을 고친 뒤 remote host 검사를 다시 실행했습니다.

| 검사 | 결과 |
| --- | --- |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> -- --test-threads=1` | exit 0, 75 passed / 0 failed |
| `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| `cargo check --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>` | exit 0 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |

새 검사 4건: `attach_실패는_한_번만_시도하고_채널을_닫는다`, `채널_end_뒤에는_명시적_reconnect_전까지_재attach하지_않는다`, `spawn_응답_전에_탭을_닫으면_응답에서_kill만_보낸다`, `pty_write는_utf8이_아닌_입력을_보내지_않는다`.

## 5. 원본과 다르게 둔 점

1. `pty_default_options`를 부르지 않고 `PtySpawnOptions`를 직접 만듭니다. `cwd`는 탭 `cwd`, 없으면 프로젝트 root, `shell`은 null입니다. 원본은 shell override와 scrollback 설정을 이 명령에서 받습니다. 최소 경로를 위해 줄였고, 후속에서 `pty_default_options`로 바꿀 수 있습니다.
2. `pty_spawn`의 초기 채널은 subscription id를 돌려주지 않으므로, 그 세션은 닫을 때 `pty_detach` 없이 `pty_kill`만 합니다. attach로 얻은 구독은 detach합니다. spawn 응답 전에 탭이 닫히면 pending spawn을 `closed`로 표시해 두고, 늦은 응답에서 받은 session id로 `pty_kill`만 보내며 `layout_set_terminal_session`은 보내지 않습니다.
3. persisted session id가 죽어 있어 `pty_attach`가 실패하면 세션별 `AttachState::Failed`로 한 번만 기록하고 채널을 닫습니다. 같은 탭을 다시 그려도 재attach하지 않으며, 명시적 reconnect가 상태를 `NotAttempted`로 되돌려 한 번 재시도합니다. spawn으로 자동 전환하지는 않습니다. `ChannelEvent::End`는 `AttachState::Ended`로 두어 명시적 reconnect나 재spawn 전까지 재attach하지 않습니다.
4. `pty_write`는 서버 계약이 문자열이므로 입력이 유효한 UTF-8일 때만 그대로 보냅니다. `String::from_utf8_lossy`처럼 바이트를 변형하지 않고, UTF-8이 아니면 보내지 않고 실패 상태로 남깁니다.
5. G3 항목(링크 해석, 선택, 스크롤, 마우스 보고, 에이전트 배지, `pty_set_paused`)은 구현하지 않았습니다.

갱신(2026-12-13, rw-fix-terminal session): 3번과 4번이 바뀌었습니다. attach·spawn 실패는 이제 원본·데스크톱처럼 실패 화면과 재시작(새 spawn)을 보이고, 실패 화면인 세션은 reconnect로 재시도하지 않습니다. UTF-8이 아닌 입력은 보내지 않되 실패 상태로 남기지 않습니다. 그 밖에 64KiB 넘는 조각 나누기, attach 전 `pty_resize`, 재연결 때 코어 재생성, `terminal:exited` 종료 화면, 끊김 중 spawn 실패 표시, 탭 sessionId 변경 추적, DEC 2026 timeout flush를 넣었습니다. QA `2026-12-13-native-lane-rw-fix-terminal-session.md`.

## 6. 사용자 실기 항목

브라우저 실행은 하지 않았습니다. 다음은 실기로 확인해야 합니다.

1. 원격에서 새 터미널 탭을 열면 `pty_spawn` 뒤 셸 프롬프트가 보이고, 입력·`Ctrl+C`·`Tab`·방향키가 동작한다.
2. 창 크기를 바꾸면 `pty_resize`가 서버에 닿고 다음 출력의 줄바꿈이 맞는다.
3. 네트워크를 끊었다 켜면 같은 탭이 `pty_attach`로 다시 붙고 이전 scrollback replay가 보인다.
4. 탭을 닫으면 셸 프로세스가 종료되고 `terminal_sessions`에서 사라진다.

## 7. 테스트 부채와 남은 위험

1. host 검사는 `FakePorts`로 명령·채널만 검증합니다. 실제 서버·PTY와의 왕복은 브라우저 실기 항목입니다.
2. `pty_spawn` opts의 shell/scrollback 기본값이 원본과 다릅니다(5절 1번).
3. 링크 해석·선택·스크롤·마우스·에이전트 배지는 G3/후속입니다.
4. UI 전체 test 바이너리의 `snippet-parser` oracle 실패는 `node_modules`가 없는 worktree 환경 때문이며, lane 규칙대로 제외했습니다.
5. `BrowserEditor::poll`이 연결 중일 때만 retain하므로, 연결이 끊긴 동안 탭이 닫히면 재연결 뒤 retain에서 정리됩니다.
6. `pty_attach` 실패 뒤 자동 spawn 전환이 없으므로, 죽은 persisted 세션은 명시적 reconnect 한 번 뒤에도 실패하면 사용자가 탭을 다시 열어야 합니다. attach 실패는 더 이상 매 프레임 반복하지 않습니다.
7. UTF-8이 아닌 `pty_write` 입력은 서버 문자열 계약 때문에 보내지 않고 실패로 남깁니다. 마우스·바이너리 입력은 G3/후속입니다.
8. spawn 응답 전 close의 `pty_kill`은 응답에서 한 번 보내는 fire-and-forget입니다. kill 자체가 실패하면 고아 셸이 남을 수 있습니다.
