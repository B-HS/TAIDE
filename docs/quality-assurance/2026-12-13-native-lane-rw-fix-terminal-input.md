# 2026-12-13 native lane rw-fix-terminal 1/3: input

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-terminal-input.md`의 finding 7건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-terminal`(브랜치 `lane/rw-fix-terminal`)이고, 시작 시 미커밋 변경은 없었습니다. 경로는 저장소 루트 기준입니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| terminal-agent-2 | partial | `native/taide-native-ui/src/terminal_surface.rs`(`encode_event`의 `modifiers.command` 가드 제거) | `terminal_surface::tests::브라우저_ctrl_조합은_command_플래그가_함께_와도_pty_제어문자로_바꾸고_cmd_조합은_버린다`, `remote_terminal_agent::tests::원격_터미널은_브라우저_ctrl_c와_ime_확정을_pty로_보내고_포커스_중에만_ime_위치를_요청한다` |
| moved-code-1 | partial | terminal-agent-2와 같은 수정 | terminal-agent-2와 같음 |
| terminal-agent-3 | fixed | `native/taide-remote-web/src/remote-domains/terminal_agent.rs`(`State::show`의 `set_focus_lock_filter`) | `remote_terminal_agent::tests::포커스된_원격_터미널은_escape_방향키_tab을_pty로_보내고_포커스를_잃지_않는다` |
| terminal-agent-6 | fixed(host 검사·eframe web 소스 판독 기준. 브라우저·OS별 compositionend와 input 순서는 실행하지 않음: 1.1절, 7절 4·5행) | UI `terminal_surface.rs`(`InputState`, `encode_event`의 `Ime::Preedit`·`Ime::Commit`, `show_grid`의 IME 출력·조합 글자 표시), remote `terminal_agent.rs`(`Session.input`) | `terminal_surface::tests::ime_commit은_utf8로_보내고_조합중_text와_key는_보내지_않는다`, `terminal_surface::tests::포커스된_터미널은_커서_칸을_ime_위치로_요청하고_조합_글자를_커서에_그린다`, `remote_terminal_agent::tests::원격_터미널은_브라우저_ctrl_c와_ime_확정을_pty로_보내고_포커스_중에만_ime_위치를_요청한다` |
| terminal-agent-8 | fixed | UI `terminal_surface.rs`(`show_grid` 배경 pass → 글자 pass) | `terminal_surface::tests::show_grid는_넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다` |
| terminal-agent-16 | fixed | remote `terminal_agent.rs`(`Session.pending_input`, `write`, spawn 응답 flush·실패 시 비움, `append_pending_input`) | `remote_terminal_agent::tests::spawn_응답_전에_친_입력은_모았다가_spawn_응답_뒤_pty_write로_보낸다`, `remote_terminal_agent::tests::spawn_대기_입력은_원본처럼_utf16_4096단위의_뒤쪽만_남기고_spawn_실패면_버린다` |
| moved-code-2 | fixed(uncertain → 결함으로 판정, terminal-agent-6과 같은 근거 범위: Safari 등 브라우저별 이벤트 순서 실기 미실행) | terminal-agent-6과 같은 수정 | terminal-agent-6과 같음 |

partial 두 건의 남은 것(같은 결함의 중복 finding이라 같은 내용입니다):

1. 브라우저 기본 동작이 같이 일어납니다. 이제 Ctrl+R·Ctrl+L·Ctrl+D의 제어 문자는 PTY로 가지만, eframe web은 keydown에서 `preventDefault`를 고정 목록(Ctrl/Cmd+`,`·O·P·S, Space, Tab, Backspace, 방향키)에만 부릅니다(`native/vendor/eframe/src/web/events.rs` 237-279). 그래서 Ctrl+R은 페이지 새로고침, Ctrl+L은 주소창 포커스, Ctrl+D는 북마크 창이 함께 열립니다. 원본 xterm은 처리한 keydown을 모두 cancel합니다(`node_modules/@xterm/xterm/src/browser/CoreBrowserTerminal.ts` 1092-1100). 막으려면 vendor eframe의 keydown 경로에 앱 훅을 더해야 해서 이 lane이 고칠 파일 밖입니다(9절 1번).
2. 앱 단축키와 겹치는 Ctrl 조합이 PTY로도 갑니다. 원격 `commands.rs`의 `route_keymap`은 처리한 키 이벤트를 위젯 입력에서 빼지 않습니다(`native/taide-remote-web/src/remote-domains/commands.rs` 354-402). 데스크톱 터미널은 keymap이 가져간 키를 PTY로 보내지 않습니다(`native/taide-native-app/src/terminal_surface.rs` 3415-3462). 이번 수정 뒤에는 Ctrl+Tab(`tab-cycle-next`, 원본 `src/shared/lib/keymap/keymap.ts` 109)이 탭 전환과 `\t` 입력을 함께 일으키고, Windows·Linux 브라우저에서는 `mod`가 Ctrl이므로(원본 `keymap.ts` 414-415, 499-501) `mod+문자` 단축키가 해당 제어 문자도 PTY로 보냅니다. shell 영역 파일이라 이 lane에서 고치지 않았습니다(9절 2번).

### 1.1 fixed의 근거 범위

위 표의 fixed는 host 검사가 영역 상태와 UI 위젯 함수의 동작을 확인했다는 뜻입니다. `BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라(`native/taide-remote-web/src/lib.rs` 49-75) host 검사는 `BrowserEditor::show_tab`의 `TabKind::Terminal` arm(`src/browser-editor.rs` 2801-2840, 이번에 바꾸지 않음)이 부르는 `remote_terminal_agent::State::show`를 egui `Context::run_ui`로 직접 돌립니다. 브라우저 키·IME 이벤트가 egui 이벤트로 바뀌는 부분(vendor eframe web)은 실행하지 않았고, 소스를 읽어 그 형태를 검사 입력으로 썼습니다(2절). 실행 확인은 7절 실기 항목으로 남습니다.

| id | host 검사가 지나는 경로 | 실행하지 않은 부분 | 7절 실기 행 |
| --- | --- | --- | --- |
| terminal-agent-2, moved-code-1 | egui `Event::Key{ctrl, command}` → `State::show` → `encode_events` → `State::write` → `pty_write` 인자(서버 DTO로 역직렬화) | eframe web `modifiers_from_kb_event`·`on_keydown` | 1, 2 |
| terminal-agent-3 | 포인터 클릭으로 포커스 → 다음 프레임 `set_focus_lock_filter` → Escape·ArrowUp·Tab 프레임에서 egui `Memory::begin_pass`·`end_pass` | 브라우저 Tab 기본 동작(eframe이 막음) | 3 |
| terminal-agent-6, moved-code-2 | egui `Event::Ime(Preedit/Commit)` → `State::show` → `encode_events` → `pty_write`, `show_grid`의 `platform_output.ime` | eframe web text agent의 focus·composition 이벤트 생성, `AppRunner::handle_platform_output` | 4, 5 |
| terminal-agent-8 | `show_grid`가 내보낸 shape 순서 | 실제 글꼴 래스터와 화면 | 6 |
| terminal-agent-16 | `State::show`(빈 session id → `pty_spawn`) → Text·Enter 프레임 → `State::response`(spawn) → `pty_write` | `BrowserEditor::poll`의 `terminals.response` 호출 | 7 |

## 2. 원본·기준 근거

- 데스크톱 터미널 입력(메인 채택 결정 1): `native/taide-native-app/src/terminal_surface.rs`
  - `input_event` 4069-4151: `Ime::Preedit`는 조합 문자열만 갱신, `Ime::Commit`은 조합을 비우고 `CommittedText`, 조합 중의 `Text`와 `Key`는 보내지 않음, 수정자는 `control: ctrl`, `command: mac_cmd`(4139-4144).
  - `key_input` 4348-4391: `ctrl || mac_cmd`이면 문자 키를 `Key::Character`로 넘기고 Command 판정은 에뮬레이터에 맡김. `modifiers.command`로 막는 경로는 없음.
  - 포커스 잠금 3168-3178(`EventFilter { tab, horizontal_arrows, vertical_arrows, escape }` 모두 true).
  - 조합 글자 표시와 IME 출력 5177-5203(커서 위치에 `COMPOSITION_BACKGROUND` 사각형과 `COMPOSITION_FOREGROUND` 글자, `IMEOutput { purpose: Normal, rect, cursor_rect, should_interrupt_composition: false }`).
  - 넓은 문자 그리기 5007-5096: `for background_pass in [true, false]`로 모든 칸 배경을 먼저 그리고 글자를 나중에 그림(메인 채택 결정 3).
- 에뮬레이터: `native/taide-native-terminal/emulator/src/input.rs` 189-231(`character`: command면 None), 357-362(command+방향키 Ignore), 383-385(Shift/Ctrl+Insert는 `ClipboardShortcut`), 407-411(Cmd+A는 `SelectAll`). 그래서 `command`를 `mac_cmd`로만 넘기면 Cmd 조합은 에뮬레이터가 버리고 Ctrl 조합은 C0로 바뀝니다.
- eframe web(메인 채택 결정 2, 소스 판정): `native/vendor/eframe/src/web/input.rs` 153-166(`mac_cmd = meta`, `command = ctrl || meta`), `events.rs` 146-184(canvas keydown은 ctrl·command가 없고 text agent에 포커스가 없을 때만 `Text`), 187-233(`Key` 이벤트), 338-368(document `paste` → `Event::Paste`), `app_runner.rs` 415-428(IME 출력이 없으면 text agent를 blur하고 canvas에 포커스), `text_agent.rs` 82-118(input·compositionend·keydown 리스너), 284-343(조합 중 `Preedit`, 조합 밖 insertText는 `Text`), 393-406(compositionend에서만 `Commit`), 411-434(조합 중 keydown은 소비해 `Key`를 만들지 않음).
- egui 포커스: `native/vendor/egui-input/src/memory/mod.rs` 578-634(필터와 맞지 않는 Escape는 `focused_widget = None`, Tab·방향키는 `focus_direction`), 636-651(`end_pass`가 방향의 위젯으로 포커스 이동), 971-979(`set_focus_lock_filter`는 이전 프레임에도 포커스가 있었을 때만 적용).
- 원본 xterm: `src/features/terminal/terminal-view.tsx` 263-316(기본 키 처리 사용, custom handler는 Shift+Enter만), `node_modules/@xterm/xterm/src/common/input/Keyboard.ts` 308-312(Ctrl+A~Z → `keyCode - 64`), `CoreBrowserTerminal.ts` 1092-1100(보낸 keydown을 cancel하므로 브라우저 paste 등 기본 동작이 일어나지 않음).
- spawn 전 입력: 원본 `src/widgets/terminal-pane/terminal-session.tsx` 102-107(`flushPendingInput`), 170-174(persist 뒤 flush), 177-182(spawn 실패 시 비움), 207-213(spawn 진행 중에만 모음), `pending-terminal-input.ts` 9-22(상한 4096, 앞쪽부터 버림, JS 문자열 길이 = UTF-16 단위).
- 서버 `pty_write` 인자: `native/taide-native-app/src/remote-terminal.rs` 129-137(`sessionId: String`, `data: String`), `terminal_host.rs` 389-392(`data: String`). 검사의 `ServerPtyWrite`는 이 두 필드를 `deny_unknown_fields`로 역직렬화합니다. spawn 응답은 서버가 session id 문자열을 직렬화한 값이라 `serde_json::to_value("term-9")`로 만들었고, spawn 실패는 서버 `error_value`(`remote-gateway.rs` 44-47)처럼 `AppError`를 직렬화해 넣었습니다.

### 2.1 moved-code-2(uncertain) 판정

결함입니다. 근거는 두 가지입니다. (1) 수정 전 `encode_event`는 `Event::Ime(Commit)`을 `None`으로 버렸습니다(4절의 실패 출력 `left: None`). (2) remote 터미널은 IME 출력을 요청하지 않았으므로 eframe이 매 프레임 text agent를 blur했습니다(`app_runner.rs` 423-427). canvas는 편집 요소가 아니라 브라우저 IME 조합이 시작되지 않고, 조합 결과 `Commit`은 text agent의 compositionend에서만 나옵니다(`text_agent.rs` 393-401). 그래서 Commit 처리와 IME 출력 요청이 둘 다 필요했고 둘 다 넣었습니다. 소스상 확정된 조합 글자는 `Commit`으로만 오고 같은 글자의 `Text`는 함께 오지 않습니다(조합 중 input 이벤트는 `Preedit`, 314-333). 브라우저·OS마다 compositionend와 input 이벤트 순서가 다를 수 있어 7절 4·5행으로 실기 확인을 남깁니다.

## 3. 구현

- UI `terminal_surface.rs`
  - `InputState { preedit }`(공개, `preedit()`·`clear()`)를 두었습니다. 데스크톱 `View.preedit`와 같은 역할입니다.
  - `encode_event(core, state, event)`: `Ime::Preedit`는 조합 문자열을 갱신(INPUT_BYTES 초과면 비움, 데스크톱과 같은 상한)하고 아무것도 보내지 않습니다. `Ime::Commit`은 조합을 비우고 `CommittedText`로 보냅니다. 조합 중 `Text`와 `Key`는 보내지 않습니다. `Key` 팔의 `if modifiers.command { return None; }`를 지워, 브라우저가 Ctrl에도 세우는 `command`가 아니라 `native_modifiers`의 `command: mac_cmd`로 에뮬레이터가 판정하게 했습니다.
  - `encode_events(core, state, events)`: 한 프레임의 이벤트를 차례로 인코딩하고, PTY에 쓴 `Key` 바로 다음의 `Paste`는 버립니다. Windows·Linux 브라우저의 Ctrl+V는 keydown(→ `\x16`) 뒤 같은 task에서 document `paste`(→ `Event::Paste`)가 오는데, 원본 xterm은 처리한 keydown을 cancel해 paste가 일어나지 않습니다. 이 처리가 없으면 `\x16`(readline quoted-insert) 뒤에 bracketed paste 시작 `ESC[200~`가 이어져 붙여넣기가 깨집니다. Cmd+V·Shift+Insert·Ctrl+Shift+V는 PTY에 쓰지 않으므로 그 뒤의 `Paste`는 그대로 보냅니다.
  - `show_grid(..., focused, preedit)`: 칸 루프를 `for background_pass in [true, false]`로 감싸 모든 배경을 먼저 그립니다. 커서 사각형을 커서 모양과 무관하게 계산하고, 포커스가 있으면 조합 글자를 커서 위치에 그리고 `output.ime`를 커서 칸으로 설정합니다(데스크톱 5177-5203과 같은 값).
  - `encode_event`·`show_grid`·`InputState`는 원격만 씁니다. 앱 crate는 `Appearance`·`MIN_FONT_SIZE`·`StatusKind`·`color32`·`StatusColors`만 가져갑니다(`native/taide-native-app/src/terminal_surface.rs` 23-24). 그래서 데스크톱 동작은 바뀌지 않습니다.
- remote `terminal_agent.rs`
  - `Session`에 `input: InputState`, `pending_input: String`을 더했습니다.
  - `State::show`: 포커스가 있으면 매 프레임 `set_focus_lock_filter(response.id, TERMINAL_FOCUS_LOCK)`를 부르고 `encode_events`로 입력을 인코딩합니다. 포커스가 없으면 조합을 비웁니다(데스크톱이 포커스를 잃으면 `preedit.clear()`). 조합이 같은 프레임에 보이도록 입력 처리를 그리기 앞으로 옮겼습니다.
  - `write`: UTF-8 확인 뒤 session id가 비어 있고 spawn이 진행 중(`AttachState::Pending`)이면 `append_pending_input`으로 모읍니다. spawn이 없거나 실패했으면 버립니다(원본 207-211).
  - spawn 성공 응답: session id 기록 → `layout_set_terminal_session` → `pty_attach` → 모인 입력을 한 번의 `pty_write`로 보냅니다. spawn 실패(Err·Binary·문자열 아닌 id)에서는 모인 입력을 비웁니다.
  - `append_pending_input`: 상한 `PENDING_INPUT_UNITS = 4096`(UTF-16 단위)을 넘으면 앞쪽 문자부터 버립니다. 서로게이트 쌍은 쪼개지 않습니다(6절 2번).

## 4. 실패 검사 → 통과 기록

수정 전(현재 API로 검사를 먼저 써서 실행):

```
cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib ... -- terminal_surface::tests
terminal_surface::tests::ime_commit은_utf8로_보내고_조합중_text와_key는_보내지_않는다 --- FAILED
  assertion `left == right` failed  left: None  right: Some([237, 149, 156])
terminal_surface::tests::브라우저_ctrl_조합은_command_플래그가_함께_와도_pty_제어문자로_바꾸고_cmd_조합은_버린다 --- FAILED
  assertion `left == right` failed: C  left: None  right: Some([3])
terminal_surface::tests::show_grid는_넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다 --- FAILED
  assertion failed: spacer_background < glyph
terminal_surface::tests::포커스된_터미널은_커서_칸을_ime_위치로_요청하고_포커스가_없으면_요청하지_않는다 --- FAILED
  ime output (platform_output.ime가 None)
test result: FAILED. 1 passed; 4 failed

cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib ... -- remote_terminal_agent::tests
remote_terminal_agent::tests::포커스된_원격_터미널은_escape_방향키_tab을_pty로_보내고_포커스를_잃지_않는다 --- FAILED
  assertion failed: harness.focused()   (Escape 프레임 뒤 포커스가 사라짐)
remote_terminal_agent::tests::spawn_응답_전에_친_입력은_모았다가_spawn_응답_뒤_pty_write로_보낸다 --- FAILED
  assertion `left == right` failed  left: 0  right: 1
remote_terminal_agent::tests::spawn_대기_입력은_원본처럼_utf16_4096단위의_뒤쪽만_남기고_spawn_실패면_버린다 --- FAILED
  assertion `left == right` failed  left: 0  right: 1
test result: FAILED. 16 passed; 3 failed
```

IME 위치 검사는 수정과 함께 조합 글자 그리기 단언을 더해 `포커스된_터미널은_커서_칸을_ime_위치로_요청하고_조합_글자를_커서에_그린다`로 이름을 바꿨습니다. Ctrl+V 직후 paste 처리(`ctrl_v가_pty에_쓰이면_같은_입력의_브라우저_paste는_버리고_cmd_v_paste는_보낸다`)와 원격 Ctrl+C·IME 경로 검사는 수정 단계에서 더했습니다. 수정 전에는 Ctrl+V가 버려져 `[\x16]`이 나오지 않으므로 수정 전 코드에서는 실패하는 단언입니다(실행 기록은 없음).

수정 후:

```
UI terminal_surface::tests      test result: ok. 6 passed; 0 failed
remote remote_terminal_agent::tests  test result: ok. 20 passed; 0 failed
```

검사 원칙 대응: 원격 검사는 `State::show` 진입 경로를 지나고(포인터 클릭 포커스 포함), `pty_write` 인자는 서버 DTO 모양으로 역직렬화해 단언합니다. 브라우저 이벤트 형태는 eframe web 소스의 수정자 대응(`command = ctrl || meta`, `mac_cmd = meta`)을 그대로 썼습니다.

## 5. 검증

| 명령(공통 꼬리 `--locked --offline --target-dir TAIDE-lanes/targets/rw-fix-terminal`) | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_` 수정 전 | 1013 통과, 1 실패(`tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`: worktree에 node_modules가 없어 bun oracle이 모듈을 못 찾음. 이름에 `snippet_`이 없어 skip에 걸리지 않음), 33 필터 |
| 같은 명령 수정 후 | 1018 통과(lib 483 → 488, 새 검사 5건), 같은 snippet-parser 1 실패, 33 필터. 그 밖의 대상별 수는 수정 전과 같음 |
| remote-web `cargo test --quiet --features inspection --no-fail-fast` 수정 전 | 187 통과(lib 82). 지시문의 158은 2026-12-13 앞 lane 병합 전 수치입니다 |
| 같은 명령 수정 후 | 191 통과(lib 86, 새 검사 4건) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib --features web-entry` | exit 0(경고는 기존 preview·browser-editor·UI dead code) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | exit 0 |
| browser-probe `cargo check --quiet --target wasm32-unknown-unknown --lib` | exit 0 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | exit 0 |
| 앱 `cargo check --quiet --all-targets` | exit 0 |
| 앱 `cargo test --quiet --lib -- terminal_surface:: --test-threads=2` 수정 후 | 50 통과 |
| `cargo fmt -- --check`(remote-web, UI) | exit 0 |

데스크톱 터미널 검사(앱 lib `terminal_surface::`)는 수정 전 수를 기록하지 못했습니다. 바뀐 공개 항목(`encode_event`·`encode_events`·`show_grid`·`InputState`)을 앱 crate가 참조하지 않으므로(위 3절) 앱 터미널 경로의 코드는 바뀌지 않았고, 수정 후 50건이 모두 통과합니다. 앱 전체 검사는 메인 병합 게이트에서 실행합니다. 사용자 문구를 더하지 않아 `string_audit`은 실행하지 않았습니다.

## 6. 원본과 다르게 둔 점·작은 결정

1. Cmd 조합 판정: finding 제안은 가드를 `modifiers.mac_cmd`로 바꾸는 것이었지만, 데스크톱은 가드 없이 에뮬레이터에 `command: mac_cmd`를 넘깁니다. 메인 채택 결정 1(데스크톱과 같게)에 따라 가드를 지웠습니다. 그래서 Cmd+Enter·Cmd+Backspace는 데스크톱처럼 `\r`·`\x7f`를 보내고, Cmd+문자·Cmd+A·Cmd+방향키는 에뮬레이터가 버립니다.
2. spawn 대기 입력 상한: 원본은 JS `slice`로 UTF-16 단위를 자르므로 앞쪽 서로게이트 쌍을 반으로 자를 수 있습니다(외톨이 서로게이트). 원본 결함을 재현하지 않고 문자 경계에서 자릅니다. 그 밖에는 원본과 같은 결과입니다(검사 2번째 블록).
3. spawn 대기 입력 flush 순서: 원본은 persist(`layout_set_terminal_session`) → 필요하면 resize → flush이고 attach는 다음 렌더에서 일어납니다. 원격은 `layout_set_terminal_session` → `pty_attach` → `pty_write` 순서입니다. 서버는 attach 전 출력도 링에 담아 replay하므로 화면 결과는 같습니다. spawn 중 크기 변경의 resize는 이 묶음 finding이 아니라 넣지 않았습니다(8절 3번).
4. Ctrl+V 뒤 paste 처리는 원본 xterm의 keydown cancel과 같은 결과를 내기 위한 것입니다(3절). 새 기능이 아닙니다.

## 7. 사용자 실기 항목(브라우저, 원격 연결)

| # | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| 1 | Windows·Linux·macOS 브라우저의 원격 터미널에서 `sleep 100` 뒤 Ctrl+C, `cat` 뒤 Ctrl+D, Ctrl+Z | 각각 중단·EOF·일시정지. Ctrl+D는 브라우저 북마크 창이 함께 뜰 수 있음(1절 남은 것 1) | terminal-agent-2, moved-code-1 |
| 2 | Windows·Linux 브라우저에서 Ctrl+V, Ctrl+Shift+V, macOS에서 Cmd+V | Ctrl+V는 `^V`만(붙여넣기 없음, 원본 xterm과 같음), Ctrl+Shift+V·Cmd+V는 클립보드 붙여넣기 | 3절 `encode_events` |
| 3 | 터미널 클릭 뒤 vim insert 모드에서 Escape, 셸에서 ↑ 두 번, Tab 두 번 | Escape로 normal 모드, history 두 단계, 완성 두 번. 포커스가 터미널에 남음 | terminal-agent-3 |
| 4 | macOS·Windows 한국어 입력기로 `안녕` 입력 뒤 Enter | 조합 중 글자가 커서에 검은 배경으로 보이고, 확정된 `안녕`이 한 번만 PTY로 가며 Enter가 실행됨 | terminal-agent-6, moved-code-2 |
| 5 | Safari·Firefox에서 4번 반복, 일본어·중국어 입력기 | 글자 누락·중복 없음 | moved-code-2(브라우저별 이벤트 순서) |
| 6 | `echo 한글漢字` 출력 | 넓은 글자가 반쪽으로 잘리지 않음 | terminal-agent-8 |
| 7 | 새 터미널 탭을 연 직후 프롬프트가 뜨기 전에 `ls` Enter | 프롬프트가 뜬 뒤 `ls`가 실행됨 | terminal-agent-16 |

## 8. 테스트 부채·남은 위험·추가 발견

1. 브라우저 기본 동작(Ctrl+R 새로고침 등)과 앱 단축키 겹침은 1절 남은 것 1·2입니다. 재현 조건은 각각 Windows·Linux 브라우저에서 Ctrl+R, 어느 브라우저든 Ctrl+Tab입니다. 실행이 필요해지는 시점은 9절 결정 뒤입니다.
2. 추가 발견(이 묶음 finding 밖, 고치지 않음): Alt+문자 이중 입력. 원격 `encode_event`는 Alt+문자 `Key`를 `ESC 문자`로 보내는데, 브라우저는 같은 키에 `Text`도 냅니다(macOS는 Option 글자 `ƒ` 등, Windows·Linux는 원래 글자). 데스크톱은 `meta_text_pending`으로 뒤따르는 Text를 버립니다(`native/taide-native-app/src/terminal_surface.rs` 4070-4107). 이번 변경 전부터 있던 동작이라 변경 범위에 넣지 않았습니다. 다음 터미널 묶음이나 새 finding으로 다룰 것을 권합니다.
3. spawn 응답 전에 터미널 크기가 바뀌면 원격은 `pty_resize`를 보내지 않습니다(session id가 비어 있어 `show`의 resize 분기가 건너뜀). 원본은 spawn 뒤 크기가 다르면 resize합니다(`terminal-session.tsx` 172-173). 이 묶음 finding이 아니라 기록만 합니다. 갱신(2026-12-13, session 묶음): terminal-agent-5로 고쳤습니다(QA `2026-12-13-native-lane-rw-fix-terminal-session.md`).
4. 브라우저 IME 이벤트 순서(Safari의 compositionend와 insertText 순서 등)는 host에서 재현할 수 없습니다. 7절 4·5행이 확인 경로입니다.
5. host 검사는 `State::show`까지만 지납니다. `BrowserEditor` wasm 접착 줄(이번에 바꾸지 않음)은 wasm `cargo check`로만 확인했습니다.

## 9. 사용자 결정이 필요한 것

1. 브라우저 기본 동작 차단: eframe web keydown의 `preventDefault` 목록은 vendor 코드에 고정돼 있습니다. 원본 xterm처럼 터미널이 처리한 키의 기본 동작을 막으려면 vendor eframe(`native/vendor/eframe/src/web/events.rs` `on_keydown`)에 앱 훅(예: `WebOptions`의 키 판정 콜백)을 더하고 remote가 터미널 포커스를 알려 줘야 합니다. 추천: vendor 변경을 허용해 Key 이벤트에도 `should_prevent_default`를 묻게 하고, 원격 터미널이 포커스일 때 PTY에 쓴 키는 막습니다.
2. 앱 단축키 우선: 원격 `route_keymap`이 처리한 키를 위젯 입력에서 빼는 배선이 없습니다. 추천: shell 영역(`remote-domains/commands.rs`·`web-entry.rs`)에서 dispatch한 이벤트 index를 RawInput에서 빼거나 터미널에 넘겨, 데스크톱처럼 keymap이 가져간 키는 PTY로 보내지 않게 합니다. shell lane과 같은 파일이라 메인이 배정해야 합니다. 갱신(10절): 이 항목은 이 묶음의 가드 제거로 새로 생긴 겹침이라 병합 전에 정해야 합니다.

## 10. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 항목은 없었습니다. 이 묶음에 걸린 과대 판정 1건과 비차단 항목 4건을 실제 코드로 확인해 반영했습니다. 코드 변경은 remote `native/taide-remote-web/src/remote-domains/terminal_agent.rs` 한 파일이고 UI crate는 바꾸지 않았습니다.

| 리뷰 항목 | 판정 | 처리 | 검사 |
| --- | --- | --- | --- |
| 과대 판정: terminal-agent-6·moved-code-2 `fixed` | 맞음(근거 범위 표기 부족) | 1절 표 판정 칸에 "host 검사·eframe web 소스 판독 기준, 브라우저별 compositionend·input 순서 실기 미실행"을 붙였습니다. 브라우저 실행은 lane 규칙상 금지라 근거를 더 보강할 수 없습니다. `fixed`는 코드 결함(수정 전 `Ime::Commit`을 버리고 IME 출력을 요청하지 않음, 4절 실패 출력) 기준으로 유지합니다 | 기존 4절 검사 |
| 비차단 7(a): 빈 `Ime::Commit("")`·빈 `Text`가 빈 `pty_write`를 보냄 | 결함 확인(emulator `write`가 빈 문자열에 `Write(vec![])`를 돌려줌, `emulator/src/input.rs` 165-170) | `State::write`가 빈 바이트를 보내지 않습니다. 원본 xterm도 빈 입력은 onData로 내보내지 않습니다 | `빈_ime_확정과_빈_text는_pty_write를_보내지_않는다`: 수정 전 `left: 2 right: 0` → 통과 |
| 비차단 2: Windows 비US 배열 AltGr(ctrl+alt) 글자가 `ESC`+제어 문자로 함께 감 | 결함 확인(이 묶음의 가드 제거로 새로 생김). eframe web은 `@`·`ą`처럼 egui `Key`가 없는 글자를 물리 키(`KeyQ`·`KeyA`)로 바꿔 `Key{ctrl, alt}`를 만들고(`native/vendor/eframe/src/web/events.rs` 197-203), emulator는 alt+ctrl+글자를 `ESC`+C0로 씁니다(`emulator/src/input.rs` 189-201) | 원본 xterm은 Windows에서 ctrl+alt(또는 AltGraph)이고 keyCode가 47보다 큰 키를 "third level shift"로 보고 keydown에서 PTY에 쓰지 않으며 글자는 뒤따르는 입력으로 보냅니다(`node_modules/@xterm/xterm/src/browser/CoreBrowserTerminal.ts` 1057-1059, 1105-1117). 원격 `State::show`가 `Context::os()`가 Windows일 때(eframe web이 user agent로 설정: `app_runner.rs` 95) ctrl+alt이고 `mac_cmd`가 없으며 keyCode 47 이하 키(Backspace·Tab·Enter·Escape·Space·PageUp/Down·End·Home·방향키·Insert·Delete, `NON_CHARACTER_KEYS`)가 아닌 `Key`를 인코딩 전에 거릅니다. macOS·Linux는 이전과 같습니다 | `windows_브라우저의_ctrl_alt_글자_키는_원본_xterm처럼_altgr_입력으로_보고_글자만_보낸다`: 수정 전 `left: 3 right: 2`(Windows에서 `ESC ^Q`가 함께 감) → 통과. 같은 검사가 Mac에서는 `["\x1b\x11", "@", ...]`, ctrl+alt+방향키는 Windows·Mac이 같은 바이트임을 단언 |
| 비차단 1: 원격 keymap이 처리한 Ctrl 조합이 PTY로도 감 | 맞음(이 묶음의 가드 제거로 새로 생김) | 고칠 곳이 shell 영역(`web-entry.rs` `raw_input` → `remote-surfaces.rs` `route_keymap(&RawInput)` → `commands.rs` 354-402, 처리한 이벤트를 입력에서 빼지 않음)이라 이 lane에서 고치지 않았습니다. 9절 2번을 병합 전 결정 항목으로 올렸습니다(needsUserDecision) | 없음 |
| 비차단 5: 앱 `terminal_surface::` 필터의 수정 전 통과 수 누락 | 맞음(절차 누락) | 수정 전 수치는 복원할 수 없습니다(git 상태 변경 금지). 대신 같은 수 이상이라는 판단의 근거를 남깁니다: 앱 crate가 UI `terminal_surface`에서 가져오는 항목은 `StatusColors`·`Appearance`·`MIN_FONT_SIZE`·`StatusKind`·`color32`뿐이고(`native/taide-native-app/src/terminal_surface.rs` 23-24, 그 밖의 `crate::terminal_surface::*`는 앱 자체 모듈), UI diff(`git diff -U0`)는 `InputState`·`COMPOSITION_*`·`show_grid`·`encode_event(s)`만 바꿉니다. 앱 소스 변경은 없습니다. 수정 후 50건 통과(5절)는 그대로이고, 이번 리뷰 반영은 UI·앱 crate를 바꾸지 않아 다시 실행하지 않았습니다 | 없음(증명이 아니라 정적 근거) |

### 10.1 검증

| 명령(공통 꼬리 `--locked --offline --target-dir TAIDE-lanes/targets/rw-fix-terminal`) | 결과 |
| --- | --- |
| remote-web `cargo test --quiet --features inspection --no-fail-fast --lib remote_terminal_agent` 수정 전(새 검사 추가 뒤) | 첫 실행 `31 passed; 5 failed`(이 절의 빈 입력 1건, session 10절 2건, agent 10절 2건). 그 수정 뒤 AltGr 검사를 더해 `36 passed; 1 failed`, 그 수정 뒤 session 10절의 늦은 attach detach 검사를 더해 `37 passed; 1 failed` |
| 같은 명령 수정 후 | 38 passed(리뷰 반영 전 33건 + 새 5건: 이 절 2건, session 10절 3건. agent 10절의 save 검사 2건은 새 건이 아니라 `answer_save` 경로로 다시 씀) |
| remote-web `cargo test --quiet --features inspection --no-fail-fast` | 209 passed / 0 failed(lib 104). 리뷰 반영 전 204(lib 99) |
| remote-web wasm32 `--lib --features web-entry`, `--lib`, browser-probe wasm32 `--lib` | 오류 0, `terminal_agent.rs`·`browser-editor.rs`의 새 경고 0 |
| remote-web `cargo check --quiet --features inspection --all-targets` | 오류·바꾼 파일 경고 0 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |

### 10.2 사용자 실기 항목 추가

| # | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| 8 | Windows 독일어 배열 브라우저 원격 터미널에서 vim insert 모드로 AltGr+Q(`@`), 폴란드어 배열 AltGr+A(`ą`) | 글자 하나만 입력되고 insert 모드가 유지됨(`ESC`가 가지 않음) | 10절 AltGr 행 |
| 9 | Windows·Linux 브라우저 원격 터미널에 포커스를 두고 Ctrl+B, Ctrl+P | 현재 코드: 앱 명령과 함께 `^B`·`^P`가 셸로 감(9절 2번 결정 전 예상 실패). 결정 뒤: 앱 명령만 | 10절 keymap 행 |

### 10.3 테스트 부채

1. AltGr 판정은 eframe web 소스(`translate_key(event.key())`가 없으면 `event.code()`)와 원본 xterm 소스로 정했습니다. Windows 브라우저가 AltGr를 ctrl+alt로 보내는 동작과 `navigator.userAgent`로 정한 `os()`는 host에서 재현할 수 없어 10.2절 8번 실기가 확인 경로입니다. Windows의 의도적 Ctrl+Alt+글자 조합은 원본처럼 PTY로 가지 않습니다.
2. 원본의 `getModifierState('AltGraph')` 분기(ctrl·alt 없이 AltGraph만 오는 브라우저)는 eframe 이벤트에 그 정보가 없어 따르지 않았습니다. 그 경우 `Key`에 ctrl·alt가 없으므로 글자 키는 원래도 PTY에 쓰지 않습니다(`encode_event`가 수정자 없는 문자 `Key`를 버림).
