# rw-fix-terminal / input: 원격 터미널 입력과 표시

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 7건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## terminal-agent-2 (confirmed, high, correctness)

- 위치: `native/taide-native-ui/src/terminal_surface.rs:379`
- 제목: 브라우저에서는 Ctrl 조합이 전부 버려져 Ctrl+C/D/Z/L/R이 PTY에 닿지 않음

### 근거

terminal_surface.rs:379-381은 `if modifiers.command { return None; }`입니다. remote-web이 쓰는 eframe web은 native/vendor/eframe/src/web/input.rs:165·181·197에서 `command: event.ctrl_key() || event.meta_key()`로 Ctrl을 command로 올립니다. 그래서 383행의 Ctrl+문자 경로까지 가지 못합니다. eframe keydown(events.rs:156-157)도 Ctrl이 눌리면 Text 이벤트를 만들지 않습니다.

### 실패 시나리오

원격 터미널에서 실행 중인 명령이나 Claude Code를 Ctrl+C로 멈추려 함 → Key{C, ctrl:true, command:true} → encode_event가 None → pty_write가 나가지 않음 → 프로세스를 멈출 수 없습니다. Ctrl+D(EOF), Ctrl+R(역검색), Ctrl+L, Ctrl+방향키도 Windows·Linux·macOS 브라우저 모두에서 같습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

브라우저 단축키로 남길 것은 mac_cmd(meta)만으로 판정합니다. ctrl이 눌렸으면 command 플래그를 무시하고 Ctrl 인코딩으로 보냅니다.

### 확인 명령 제안

egui::Event::Key{key: C, modifiers: Modifiers{ctrl:true, command:true, ..}}를 encode_event에 넣어 Some(vec![0x03])을 단언하는 UI 검사 추가 후: cargo test --manifest-path native/taide-native-ui/Cargo.toml --lib --features native-host,inspection --locked -- terminal_surface

### 반증 검증 사유

terminal_surface.rs:379-381은 modifiers.command면 None을 반환합니다. 수정된 eframe의 native/vendor/eframe/src/web/input.rs:165에서 command는 `ctrl_key() || meta_key()`라 Ctrl만 눌러도 command=true입니다. 따라서 383행의 Ctrl+문자 경로에 도달하지 못합니다. events.rs:156-157은 ctrl이나 command가 있으면 Text 이벤트를 만들지 않으므로 다른 경로로 들어오지도 않습니다. 원격 터미널에서 Ctrl+C/D/Z/L/R이 모두 버려집니다. G2 QA 50행은 Ctrl+문자를 지원한다고 적었고 Command는 무시한다고만 적었는데, 브라우저에서는 Ctrl이 Command로 올라간다는 점을 놓쳤습니다.

## terminal-agent-3 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:196`
- 제목: 터미널 위젯에 egui 포커스 잠금이 없어 Escape는 PTY로 가지 않고, Tab과 방향키를 누르면 포커스가 터미널에서 빠짐

### 근거

terminal_agent.rs:196-213은 `ui.allocate_exact_size(available.size(), Sense::click())`, `response.request_focus()`, `let focused = response.has_focus();`만 쓰고 `set_focus_lock_filter`를 부르지 않습니다. remote-web 전체에서 set_focus_lock_filter 사용이 0건입니다. native/vendor/egui-input/src/memory/mod.rs:601-615의 begin_pass는 필터가 없으면 Escape에서 `self.focused_widget = None`으로 포커스를 지우고, Tab과 방향키에서 focus_direction을 Next/Up/Down 등으로 둡니다.

### 실패 시나리오

원격 터미널에서 vim의 insert 모드를 빠져나오려고, 또는 Claude Code를 Escape로 멈추려고 Escape를 누름 → 프레임 시작에서 포커스가 사라짐 → focused=false → \x1b가 나가지 않고 이후 입력도 막힙니다. 셸에서 ↑로 history를 보거나 Tab으로 완성하면 첫 키는 전송되지만, 다음 프레임에 egui가 포커스를 옆 위젯으로 옮겨 두 번째 키부터는 터미널로 가지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

포커스를 얻었을 때 `ui.memory_mut(|m| m.set_focus_lock_filter(response.id, EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true }))`를 설정합니다.

### 확인 명령 제안

egui Context로 터미널 show를 두 프레임 돌리면서 Escape/ArrowUp 이벤트를 넣고, pty_write 인자에 \x1b와 \x1b[A가 있는지, 그리고 포커스가 유지되는지 단언하는 검사 추가 후: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked -- remote_terminal_agent --test-threads=1

### 반증 검증 사유

terminal_agent.rs:196-213은 Sense::click, request_focus, has_focus만 쓰고 set_focus_lock_filter를 부르지 않습니다. remote-web 전체와 terminal_surface.rs에서도 set_focus_lock_filter 사용은 0건입니다. native/vendor/egui-input/src/memory/mod.rs:585-621의 begin_pass는 필터가 이벤트와 맞지 않으면 Escape에서 focused_widget=None으로 바꿉니다(button_focus가 없을 때). Tab과 방향키는 focus_direction을 설정하고 end_pass(637-641)가 포커스를 옮깁니다. Escape를 누르면 focused=false로 시작하므로 \x1b가 나가지 않습니다. Tab과 방향키는 첫 키만 전송되고 포커스가 다른 위젯으로 이동할 수 있습니다. 방향키 이동은 방향에 다른 위젯이 있어야 일어나므로 Escape만큼 확실하지는 않습니다.

## terminal-agent-6 (confirmed, high, spec-deviation)

- 위치: `native/taide-native-ui/src/terminal_surface.rs:369`
- 제목: 원격 터미널에서 한글 같은 IME 조합 입력을 쓸 수 없음: IME 출력을 요청하지 않고 Event::Ime도 무시함

### 근거

encode_event(369-392)는 `egui::Event::Text`, `Paste`, `Key`만 처리하고 `egui::Event::Ime(ImeEvent::Commit)`은 `_ => return None`으로 버립니다. remote 터미널 경로(terminal_agent.rs show, terminal_surface.rs)에는 `ime`/IMEOutput 설정이 없습니다. native/vendor/eframe/src/web/app_runner.rs:417-427은 IME 출력이 없으면 `self.text_agent.blur(); focus_without_scroll(self.canvas())`로 텍스트 입력 요소의 포커스를 거둡니다. 조합 결과는 text_agent.rs:393-401에서 `ImeEvent::Commit`으로만 나옵니다. 데스크톱 앱 터미널은 조합 입력을 처리합니다(app terminal_surface.rs의 COMPOSITION_* 상수).

### 실패 시나리오

원격 터미널에서 한국어 입력기로 '안녕'을 치거나 Claude Code에 한국어 프롬프트를 입력 → 텍스트 입력 요소가 blur되어 조합이 일어나지 않거나, 조합 결과가 Ime Commit으로 와서 버려짐 → PTY에 한글이 들어가지 않습니다(또는 자모가 낱자로 들어갑니다).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

터미널에 포커스가 있을 때 커서 위치로 `ctx.output_mut(|o| o.ime = Some(IMEOutput{..}))`를 설정하고, encode_event에서 `ImeEvent::Commit(text)`를 CommittedText로 인코딩합니다.

### 확인 명령 제안

encode_event에 Event::Ime(ImeEvent::Commit("한"))를 넣어 UTF-8 바이트가 나오는지 단언하는 검사 추가 후 UI lib 검사 실행. 브라우저에서 한국어 입력기로 실제 입력해 보는 실기 항목을 QA에 추가합니다.

### 반증 검증 사유

terminal_surface.rs:369-392의 encode_event는 Text, Paste, Key만 처리하고 Event::Ime는 `_ => return None`으로 버립니다. remote-web에는 IMEOutput 설정이 없습니다(grep 결과 0건). native/vendor/eframe/src/web/app_runner.rs:417-427은 ime가 None이면 text_agent.blur()를 하고 캔버스에 포커스를 줍니다. text_agent.rs:400이 Commit을 만드는 경로는 text agent가 포커스를 가질 때만 열립니다. 따라서 터미널에서는 한글 조합이 시작되지 않거나 Commit이 버려집니다. 브라우저·OS별로 정확히 어떤 증상(무입력 또는 낱자 자모)이 나오는지는 실기가 필요하지만, 조합 입력이 지원되지 않는다는 점은 코드로 성립합니다. G2 QA에는 IME 항목이 없습니다.

## terminal-agent-8 (confirmed, high, correctness)

- 위치: `native/taide-native-ui/src/terminal_surface.rs:279`
- 제목: show_grid가 넓은 문자(한글·CJK·이모지)의 오른쪽 절반을 다음 spacer 칸의 배경으로 덮음

### 근거

262-290행은 칸마다 순서대로 `painter.rect_filled(cell_rect, ...)` 뒤에 글자를 그립니다. WIDE_CHAR 칸은 폭 `cell.x * 2.0`으로 글자를 그리지만, 다음 열의 WIDE_CHAR_SPACER 칸은 284-290의 `continue`보다 먼저 279-283에서 자기 배경을 불투명하게 채웁니다. egui painter는 추가한 순서대로 그리므로, 앞서 그린 넓은 글자의 오른쪽 절반을 덮습니다.

### 실패 시나리오

원격 터미널에서 `echo 한글` 출력 → 각 한글의 오른쪽 절반이 배경색으로 가려져 반쪽 글자로 보입니다. 한국어 커밋 메시지, Claude 응답 등이 원격에서 읽히지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

배경을 모든 칸에 먼저 그리고, 글자·밑줄은 그 다음 pass에서 그립니다. 또는 spacer 칸은 배경을 그리지 않고 건너뜁니다.

### 확인 명령 제안

브라우저 실기로 넓은 문자 출력을 확인합니다. 단위 검사로는 show_grid가 내보내는 shape 순서(spacer 배경이 wide 글자 뒤에 오지 않음)를 egui Context로 단언해 UI lib 검사를 실행합니다.

### 반증 검증 사유

terminal_surface.rs:262-290에서 칸마다 배경 rect_filled을 먼저 그린 뒤 글자를 그립니다. WIDE_CHAR 칸은 글자를 cell.x*2 폭 영역에 그립니다. 다음 열의 WIDE_CHAR_SPACER 칸은 279-283에서 불투명 배경을 칠한 뒤 289행 continue로 넘어갑니다. appearance.resolve(167-196)는 불투명 Color32를 돌려주므로 이미 그려진 글자 오른쪽 절반이 덮입니다. 한글·CJK가 반쪽으로 보이는 문제이고, 사용자 환경이 한국어라 medium이 아닌 high로 조정합니다.

## terminal-agent-16 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/terminal_agent.rs:712`
- 제목: spawn 응답 전에 친 입력을 조용히 버림(원본은 pendingInput에 모았다가 spawn 뒤 보냄)

### 근거

write 712-714는 `if session.session_id.is_empty() { return; }`입니다. 원본 terminal-session.tsx:207-211은 spawn 중이면 `appendPendingTerminalInput`으로 모으고, 174행 `flushPendingInput(created)`로 보냅니다. G2 QA 5절에는 이 차이가 없습니다.

### 실패 시나리오

새 터미널 탭을 열자마자 명령을 치면, spawn 응답이 오기 전 키 입력은 사라집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

spawn 대기 중 입력을 Session에 모았다가 spawn 응답 뒤 pty_write로 보냅니다.

### 확인 명령 제안

ensure(sessionId "") 직후 write("ls")를 하고 spawn 응답 뒤 pty_write data가 "ls"인지 단언하는 검사

### 반증 검증 사유

write(708-714)는 session_id가 비어 있으면 return하므로 spawn 응답 전 입력이 버려집니다. 원본 terminal-session.tsx:207-211은 spawn이 진행 중이면 appendPendingTerminalInput으로 모으고, 174행 flushPendingInput으로 spawn 뒤에 보냅니다. G2 QA 5절에 이 차이는 기록되어 있지 않습니다. 단 finding 1이 먼저 해결되어야 새 터미널이 실제로 쓸 수 있는 상태가 되므로 영향 시점은 그 뒤입니다.

## moved-code-1 (confirmed, high, correctness)

- 위치: `native/taide-native-ui/src/terminal_surface.rs:379`
- 제목: 비 mac 브라우저에서 Ctrl+문자가 터미널로 전달되지 않음

### 근거

terminal_surface.rs:373-381 `egui::Event::Key { key, pressed: true, modifiers, .. } => { if modifiers.command { return None; } ...`. 같은 파일 native_modifiers(400-406)는 `command: modifiers.mac_cmd`, `control: modifiers.ctrl`로 둘을 구분하지만, 앞선 가드는 `command`를 씁니다. 데스크톱 앱의 대응 코드 `native/taide-native-app/src/terminal_surface.rs` input_event/key_input(4125-4137, 4368)은 `modifiers.mac_cmd`와 `modifiers.ctrl`만 봅니다. G2 문서(2026-12-04-native-lane-rw-terminal-agent-g2.md:50)는 Ctrl·Alt+문자를 변환하고 `Command` 조합만 무시한다고 적었습니다.

### 실패 시나리오

egui의 `Modifiers::command`는 비 mac에서 ctrl과 같은 값입니다. Windows·Linux 브라우저의 원격 터미널에서 Ctrl+C, Ctrl+D, Ctrl+Z, Ctrl+L을 누르면 Event::Key의 command=true라 encode_event가 None을 반환하고 PTY에는 0x03이 가지 않습니다. 실행 중인 프로세스를 중단할 수 없습니다. mac 브라우저에서는 command가 mac_cmd와 같아 증상이 가려집니다. 현재 검사는 Event::Text 하나만 다룹니다(terminal_agent.rs:1017).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

가드를 `modifiers.mac_cmd`로 바꾸고, Ctrl+문자 인코딩 검사를 비 mac 수정자(ctrl=true, command=true, mac_cmd=false)로 추가합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib -- terminal_agent. 새 검사로 Event::Key{key: C, modifiers: {ctrl: true, command: true, mac_cmd: false}}를 encode_event에 넣어 Some([0x03])을 기대합니다.

### 반증 검증 사유

native/taide-native-ui/src/terminal_surface.rs:379 확인 결과 Event::Key 팔은 `if modifiers.command { return None; }` 로 시작하고, 383행에서 Character 키는 ctrl/alt가 있을 때만 통과합니다. 그래서 Ctrl+문자는 command 가드에서 먼저 끊깁니다. 같은 파일 400-406행 native_modifiers는 command=mac_cmd, control=ctrl로 둘을 구분합니다. 데스크톱 native/taide-native-app/src/terminal_surface.rs:4085-4086,4134-4135,4368은 ctrl과 mac_cmd만 봅니다. 호출부 taide-remote-web/src/remote-domains/terminal_agent.rs:207-211은 포커스된 동안 모든 input.events를 encode_event에 넘기고, None이면 쓰지 않습니다. 원격 검사는 terminal_agent.rs:1017의 Event::Text("a") 하나뿐입니다. 정정할 점이 하나 있습니다. eframe web은 keydown 수정자를 `command: ctrl_key || meta_key` 로 채웁니다(로컬 registry에 eframe 소스가 없어 기억으로 판단했습니다). 그렇다면 mac 브라우저에서도 Ctrl+C의 command가 true라서 증상이 가려지지 않고 모든 플랫폼에서 Ctrl+C/D/Z/L이 PTY에 가지 않습니다. 실행 확인 명령: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib -- terminal_agent. 여기에 Event::Key{key:C, pressed:true, modifiers:{ctrl:true, command:true, mac_cmd:false}} 를 넣고 Some([0x03])을 기대하는 검사를 더합니다.

## moved-code-2 (uncertain, medium, correctness)

- 위치: `native/taide-native-ui/src/terminal_surface.rs:369`
- 제목: encode_event가 IME Commit 이벤트를 버려 한글 입력이 막힘

### 근거

terminal_surface.rs:370-392 match 팔은 `egui::Event::Text`, `egui::Event::Paste`, `egui::Event::Key`만 처리하고 `_ => return None`입니다. 데스크톱 앱 input_event(terminal_surface.rs:4101-4117)는 `Event::Ime(ImeEvent::Commit(text))`를 `NativeInput::CommittedText`로 보내고, remote-web 에디터는 `Event::Text(_) | Event::Ime(egui::ImeEvent::Commit(_))`를 함께 봅니다(remote-domains/editor.rs:1738).

### 실패 시나리오

브라우저 원격 터미널에서 한글 IME로 조합한 글자는 egui에 Ime::Commit으로만 도착하면 encode_event가 None을 반환해 PTY에 쓰이지 않습니다. 영문은 입력되고 한글·일본어·중국어 입력은 조용히 사라집니다. egui web이 조합 확정 때 Text도 함께 내는지는 실행으로 확인하지 못했습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Event::Ime(ImeEvent::Commit(text))를 NativeInput::CommittedText로 인코딩하고, Preedit 중 Text 중복 전송을 막는 상태를 둡니다.

### 확인 명령 제안

brower-probe 또는 host 검사에서 egui::Event::Ime(ImeEvent::Commit("한"))을 encode_event에 넣어 UTF-8 바이트 반환을 확인합니다.

### 반증 검증 사유

코드상 사실은 맞습니다. terminal_surface.rs:370-391 match는 Text, Paste, Key만 처리하고 `_ => return None` 이라 Event::Ime(Commit)은 버려집니다. 데스크톱 쪽과 remote 에디터(remote-domains/editor.rs:1738)는 Commit을 처리합니다. 그런데 rg로 찾아보니 remote 터미널(terminal_agent.rs, ui terminal_surface.rs)은 IMEOutput을 설정하지 않습니다. 편집기는 editor_surface.rs:4473에서 output.ime를 설정합니다. 그래서 eframe web의 텍스트 에이전트가 터미널 포커스 중에 조합 이벤트를 내는지, 그 경우 Commit만 오는지 Text도 함께 오는지는 실행해야 압니다. 어느 경우든 한글 입력은 깨질 가능성이 높습니다. 다만 Commit 처리만 더하는 수정으로는 부족할 수 있고, IME 출력 요청도 함께 필요할 수 있습니다. 확인 방법: wasm 브라우저 실기(D11)에서 한글 IME로 원격 터미널에 입력해 pty_write 인자를 관찰합니다. 단위 검사로는 encode_event에 Event::Ime(ImeEvent::Commit("한"))을 넣었을 때 현재 None인지 확인합니다.
