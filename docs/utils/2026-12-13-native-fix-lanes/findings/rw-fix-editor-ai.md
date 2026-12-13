# rw-fix-editor / ai: 원격 AI 인라인 완성과 인라인 편집

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 11건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## editor-lsp-ai-2 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1875`
- 제목: 인라인 편집 세션이 지시 입력란에 포커스가 가는 순간 dismiss_inline 으로 취소됨

### 근거

editor.rs:2049-2051 `fn dismiss_inline(&mut self, view: ViewId) { self.dismiss(view, true); }`, editor.rs:1875-1887 `pub fn dismiss(&mut self, _view: ViewId, cancel: bool) { if cancel { ... self.cancel_inline_edit(); } else { self.inline_edit = None; }` 로 두 분기 모두 인라인 편집 세션을 지웁니다. UI는 매 프레임 native/taide-native-ui/src/editor-completion.rs:975-983 `let focused = ui.memory(|memory| memory.has_focus(body) || memory.has_focus(body.with("completion-details"))); if !focused || !ui.input(|input| input.focused) { provider.dismiss_inline(view); ...` 를 부릅니다(editor_surface.rs:2251-2255 에서 provider 가 있으면 무조건 begin 호출). 인라인 편집 입력란은 editor-ai-edit.rs:99-101 `editor.with(("ai-edit-control", token))` 이라는 별도 id이고 183-184행에서 `request_focus_with_filter(focus, INPUT_FILTER)` 로 포커스를 가져갑니다. 데스크톱 provider 는 editor-completion-provider.rs:547-549 `self.consumer.state.borrow_mut().inline.close(view)` 로 ghost 만 닫습니다.

### 실패 시나리오

Cmd+I → 다음 프레임에 입력란이 포커스를 가져감 → 그다음 프레임 begin 에서 body 가 포커스가 아니므로 dismiss_inline → cancel_inline_edit → `provider.inline_edit()` 가 None → 입력란이 사라짐. 지시를 입력할 수 없어 D5B 인라인 편집 전체가 실제 화면에서 동작하지 않습니다. Loading·Preview 단계도 같은 경로로 지워집니다. tests/ai-d5.rs 는 egui 프레임 없이 AiState 메서드만 직접 불러 통과하고, 243-262행 검사는 오히려 `dismiss(view, true)` 가 편집 요청까지 취소하는 것을 기대값으로 고정합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

dismiss_inline 은 해당 view 의 완성 pending·suggestion·deadline 만 지우고 inline_edit 는 건드리지 않습니다. 인라인 편집 종료는 close_inline_edit(UI Effect::Close)와 문서 revision 변경에만 맡깁니다.

### 확인 명령 제안

UI inspection 하네스로 NativeEditor 를 3프레임 이상 그리며 request_inline_edit 뒤 `provider.inline_edit(store, view).is_some()` 이 유지되는지 단언하는 검사를 추가하고 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked` 실행. 실기: 브라우저에서 Cmd+I 후 입력란이 유지되는지 확인.

### 반증 검증 사유

editor_surface.rs:2251-2255 는 provider 가 있으면 매 프레임 completion.begin(ui, store, view, id, ...)을 부릅니다. editor-completion.rs:975-979 는 body(=id)나 completion-details 에 포커스가 없으면 provider.dismiss_inline(view)를 부릅니다. 인라인 편집 입력란의 포커스 id 는 editor-ai-edit.rs:99-100 의 `editor.with(("ai-edit-control", token))` 이고 editor_surface.rs:4805 에서 editor 로 같은 id 를 넘기므로 body 와 다른 id 이며, 183-184행에서 이 id 로 포커스를 가져갑니다. 원격 editor.rs:2049-2051 dismiss_inline→dismiss(view,true)→1884행 cancel_inline_edit 가 inline_edit 를 take 하므로, 다음 프레임 2256-2258행 inline_edit()가 None 이 됩니다. 추가로 editor-completion.rs:1196-1198 은 목록 밖 포인터 클릭에도 dismiss_inline 을 부르므로 입력란 클릭만으로도 세션이 지워집니다. 데스크톱 provider(editor-completion-provider.rs:547-549)는 ghost 만 닫습니다.

## editor-lsp-ai-6 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1775`
- 제목: 요청 대기 중에 입력이 이어지면 새 AI 완성 요청이 영영 나가지 않고 이전 요청도 취소되지 않음

### 근거

editor.rs:1767-1777 `if self.now() < deadline { return; } self.deadline = None; if self.pending.is_some() || self.suggestion.is_some() { return; }`. after_event(1735-1746)는 Text 입력에서 deadline 만 다시 잡고 pending 은 건드리지 않습니다. 응답은 1716-1724 `snapshot.revision != pending.revision ... return true` 로 버려지며 그때 새 deadline 을 잡지 않습니다. 원본은 Monaco 가 변경마다 이전 token 을 취소하고(inline-completion.ts:137 `token.onCancellationRequested(() => void client.cancel(requestId)...)`) provideInlineCompletions 를 다시 부르며, 데스크톱은 editor-ai-completion.rs:327 `self.entries.remove(&source)` 뒤 새 요청을 띄웁니다.

### 실패 시나리오

`a` 입력 → 300ms 뒤 요청 R1 전송(모델 지연 1초 이상) → 0.5초 뒤 `b` 입력 → 0.8초 시점 poll 은 deadline 을 None 으로 만든 뒤 pending 때문에 return → R1 응답은 revision 불일치로 폐기 → 입력을 멈춰도 `ab` 에 대한 요청이 없어 ghost 가 뜨지 않음. 사용자가 한 글자를 더 쳐야만 다시 시도됩니다. 그동안 R1 은 서버에서 끝까지 실행됩니다. 응답 지연이 타이핑 간격+300ms 보다 긴 일반적인 경우의 주 경로입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Text 입력(또는 문서 revision 변경) 시 pending 이 있으면 ai_request_cancel 을 보내고 pending 을 비운 뒤 deadline 을 다시 잡습니다. 또는 poll 에서 pending 의 revision/cursor 가 현재와 다르면 취소 후 새 요청을 만듭니다.

### 확인 명령 제안

ai-d5.rs 에 request_manual→poll→sent 뒤 replace_selections 로 문서를 바꾸고 다시 request_manual→poll 했을 때 `ai_request_cancel` 과 새 `ai_inline_complete` 가 나오는지 단언하는 검사 추가. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked`.

### 반증 검증 사유

editor.rs:1735-1746 after_event 는 Text 에서 deadline 만 다시 잡습니다. poll(1767-1777)은 deadline 이 지나면 먼저 `self.deadline = None` 으로 만들고, pending 이 있으면 return 합니다. response(1716-1724)는 revision 이 다르면 pending 을 take 한 뒤 true 만 돌려주고 새 deadline 을 잡지 않습니다. 입력 중에 pending 을 취소하는 경로는 dismiss(cancel)뿐이고, 포커스를 유지한 채 타이핑하는 경로에서는 불리지 않습니다. 그래서 응답 지연이 타이핑 간격보다 길면 마지막 입력에 대한 요청이 나가지 않고 R1 도 취소되지 않습니다.

## editor-lsp-ai-7 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1875`
- 제목: 하나뿐인 AiState 를 모든 편집기 view 가 공유해, 포커스 없는 view 가 매 프레임 완성 상태를 지움

### 근거

BrowserEditor 는 `ai: AiState` 하나를 파일 탭(browser-editor.rs:1887 `completion: Some(&mut self.ai)`)과 untitled 탭(2780)에 모두 넘깁니다. AiState 의 deadline·pending·suggestion·inline_edit 는 view 별이 아닌 단일 Option 이고(editor.rs:1391-1402), `dismiss(&mut self, _view: ViewId, cancel)` 는 view 를 무시하고 1888-1890 `self.pending = None; self.suggestion = None; self.deadline = None;` 을 실행합니다. UI 는 포커스가 없는 편집기마다 editor-completion.rs:978-979 `if !focused || ... { provider.dismiss_inline(view);` 를 매 프레임 부릅니다. ghost()도 1825-1832 `if suggestion.view != view ... { self.suggestion = None; return Vec::new(); }` 로 다른 view 의 제안을 지웁니다. 데스크톱은 `entries: HashMap<ViewId, Entry>` 로 view 별입니다(editor-ai-completion.rs:229).

### 실패 시나리오

편집기를 좌우로 분할해 두 탭이 보이는 상태에서 왼쪽에 입력 → after_event 가 deadline 을 잡음 → 같은 프레임 또는 다음 프레임에 오른쪽(포커스 없음) view 의 begin 이 dismiss_inline 을 불러 deadline=None → 300ms 뒤에도 요청이 나가지 않음. 이미 pending 이면 ai_request_cancel 까지 전송됩니다. 분할 화면에서는 AI ghost 가 전혀 뜨지 않습니다. 보조 창에 편집기가 있어도 같습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

AiState 상태를 ViewId 키로 나누거나, dismiss/ghost 가 자기 view 소유의 pending·suggestion·deadline 만 지우게 합니다(deadline 에도 view 를 기록).

### 확인 명령 제안

ai-d5.rs 에 view 두 개를 만들고 view A 에서 request_manual 뒤 `ai.dismiss_inline(view_b)` 를 부른 다음 `ai.poll(&store, view_a)` 가 ai_inline_complete 를 내는지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked`.

### 반증 검증 사유

AiState(editor.rs:1391-1402)의 deadline·pending·suggestion·inline_edit 는 view 별이 아닌 단일 Option 이고, dismiss(1875-1891)는 `_view` 를 무시하고 모두 지웁니다. browser-editor.rs:1887 은 모든 파일 탭 표면에 `completion: Some(&mut self.ai)` 를 넘기고, editor_surface.rs:2251-2255 begin 은 보이는 편집기마다 매 프레임 호출되며, editor-completion.rs:978-979 에서 포커스 없는 view 가 dismiss_inline 을 부릅니다. 분할 화면에서는 포커스 view 의 after_event 가 잡은 deadline 을 같은 프레임 또는 다음 프레임에 비포커스 view 가 지워, poll(inline_preview 2053-2055)이 요청을 만들지 못합니다. ghost(1825-1832)도 다른 view 제안을 지웁니다.

## editor-lsp-ai-9 (confirmed, medium, panic)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:2224`
- 제목: strip_code_fence 가 백틱 4~5개 한 덩어리뿐인 AI 응답에서 역전된 범위로 슬라이스해 panic

### 근거

editor.rs:2213-2224 `let Some(open) = trimmed.find("```") ...; let Some(close) = trimmed.rfind("```").filter(|close| *close > open) ...; let start = trimmed[open..].find('\n').map(|offset| open + offset).filter(|line| *line < close).map_or(open + 3, |line| line + 1); let content = trimmed[start..close]...`. rfind 는 겹치는 위치를 돌려주므로 `````` ```` ``````(백틱 4개)에서 open=0, close=1, start=3 이 되어 `trimmed[3..1]` 입니다. inline_edit_response(1636-1638)가 서버 응답 text 에 그대로 적용합니다.

### 실패 시나리오

인라인 편집 응답 text 가 "````" 로 시작하고 닫는 펜스가 없거나(토큰 한도로 잘린 중첩 markdown 펜스) "`````" 인 경우 → `trimmed[3..1]` 슬라이스 panic → wasm 에서는 abort 라 원격 클라이언트 전체가 멈추고 저장하지 않은 편집 상태를 잃을 수 있습니다. 입력은 신뢰할 수 없는 모델 출력입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

close 를 `trimmed[open + 3..].rfind("```").map(|offset| open + 3 + offset)` 로 구해 여는 펜스와 겹치지 않게 하고, `start > close` 면 trimmed 를 그대로 돌려줍니다.

### 확인 명령 제안

ai-d5.rs 의 preview 검사에 응답 text "````" 와 "````js\ncode" 를 넣어 panic 없이 처리되는지 확인. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked`.

### 반증 검증 사유

editor.rs:2211-2226: "````" 에서 find=0, rfind 는 겹치는 위치를 허용해 1, `1 > 0` 이라 통과합니다. 개행이 없어 start=open+3=3 이 되고 `trimmed[3..1]` 에서 panic 합니다. "````js\ncode" 도 rfind=1 이고 개행 위치 6 은 `6 < 1` 필터에 걸려 start=3 이므로 같은 panic 입니다. inline_edit_response(1636-1637)가 서버 응답 text 에 그대로 적용합니다.

## editor-lsp-ai-10 (confirmed, medium, regression)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:2073`
- 제목: inline_event 가 ghost 유무와 무관하게 Escape 를 항상 소비해 다중 커서·선택 해제가 막힘

### 근거

editor.rs:2073-2080 `Event::Key { key: Key::Escape, pressed: true, .. } => { self.dismiss(view, true); Ok(true) }`. UI 는 editor-completion.rs:1284 `let handled = provider.inline_event(store, view, event)?;` 의 true 를 editor_surface.rs:5131-5148 에서 `return Ok(true)` 로 처리해 `self.input(...)`(5178)에 도달하지 않습니다. 기본 처리 editor_surface.rs:5428-5441 `KeyAction::Escape => { ... let selection = if current.selection.selections.len() > 1 { primary } else { Selection { anchor: primary.head, head: primary.head } };` 가 실행되지 않습니다. 완성 목록이 안 보일 때 shortcut()은 Escape 에 None 을 돌려주므로(editor-completion.rs:1942-1948) 항상 inline_event 로 옵니다. 데스크톱은 editor-ai-completion.rs:476-486 `defers` 로 ghost 가 있을 때만 Escape 를 가져갑니다.

### 실패 시나리오

원격 파일·untitled 탭에서 다중 커서를 만들거나 텍스트를 선택한 뒤 Escape → AiState 가 이벤트를 소비 → 커서가 하나로 줄지 않고 선택도 풀리지 않음. D5 이전(D1)에는 동작하던 편집기 기본 동작입니다. hover 문서(documentation.event)도 Escape 를 받지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

suggestion 또는 pending 이 있을 때만 dismiss 후 true 를 돌려주고, 없으면 false 를 돌려줍니다.

### 확인 명령 제안

ai-d5.rs 에 ghost·pending 이 없는 상태에서 `ai.inline_event(&mut store, view, &Escape)` 가 `Ok(false)` 인지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked`.

### 반증 검증 사유

editor.rs:2073-2080 inline_event 는 ghost·pending 유무와 관계없이 Escape 에 dismiss 후 Ok(true)를 돌려줍니다. 목록이 안 보이면 editor-completion.rs:1942-1943 shortcut 이 None 이라 1284행 inline_event 까지 옵니다. editor_surface.rs:5131-5148 은 true 이면 return 하므로 5178행 self.input(기본 Escape 처리)에 도달하지 않습니다. 앞단 5088행 keymap 은 원격의 경우 browser-editor.rs:1836-1878 의 I/F12 만 처리합니다.

## editor-lsp-ai-11 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1849`
- 제목: 인라인 편집 단축키가 Windows/Linux 브라우저의 Ctrl+I 에서 동작하지 않음

### 근거

browser-editor.rs:1849-1857 `if *key == Key::I && (modifiers.command || modifiers.mac_cmd) && !modifiers.alt && !modifiers.shift && !modifiers.ctrl { inline_edit_requested.set(true); return true; }`. mac 이 아닌 환경에서 egui 의 `command` 는 ctrl 과 함께 켜지므로 `!modifiers.ctrl` 조건이 항상 거짓입니다. 원본은 ai-inline-edit.ts:349 `keybindings: [monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyI]` 입니다. 이 키는 대신 UI editor-completion.rs:1927·1937 `let primary = modifiers.command && !modifiers.alt && !modifiers.shift; if *key == Key::I && primary ... return Some(Command::Trigger);` 로 넘어가 완성 요청이 됩니다.

### 실패 시나리오

Windows/Linux 브라우저에서 Ctrl+I → 인라인 편집이 열리지 않고 LSP 완성 요청 또는 AI 완성 수동 요청(request_manual)이 나감. QA 문서 D5 1.3절은 "Cmd/Ctrl+I로 열고" 라고 적었습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`ui.ctx().os().is_mac()` 으로 나눠 mac 은 mac_cmd 만, 그 외는 ctrl 만(alt·shift 없음) 받습니다.

### 확인 명령 제안

keymap 클로저를 함수로 분리해 `Modifiers { ctrl: true, command: true, ..Default::default() }` 입력에서 inline_edit_requested 가 켜지는지 단언하는 host 검사 추가 후 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked`.

### 반증 검증 사유

browser-editor.rs:1849-1857 은 `(command || mac_cmd) && !ctrl` 을 요구합니다. egui 는 mac 이 아니면 command 를 ctrl 과 같은 값으로 켜므로 Windows/Linux 의 Ctrl+I 는 조건을 통과하지 못합니다. 그 키는 editor-completion.rs:1927·1937-1940 `Key::I && primary` 에서 Command::Trigger 가 되어 provider.request(LSP 완성 또는 request_manual)로 갑니다.

## editor-lsp-ai-13 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2133`
- 제목: 연결이 끊기거나 전송이 실패하면 AI pending·인라인 편집 Loading 이 풀리지 않아 이후 요청이 막힘

### 근거

Disconnected 처리(browser-editor.rs:2133-2153)는 lsp·files·mirrors 등을 정리하지만 `self.ai` 는 건드리지 않습니다. wire 는 닫힐 때 crates/taide-remote-wire/src/client.rs:247-250 `self.outbox.clear(); std::mem::take(&mut self.pending)` 로 대기 seq 를 버리므로 응답이 오지 않습니다. flush_ai_calls 의 실패 분기(1366-1373)도 toast 만 남기고 pending 을 그대로 둡니다. 그 뒤 editor.rs:1775 `if self.pending.is_some() || self.suggestion.is_some() { return; }` 로 새 요청이 막히고, 인라인 편집은 submit_inline_edit(1484) `!matches!(session.status, InlineEditStatus::Idle)` 로 재제출이 막힙니다. 시간 제한은 없습니다.

### 실패 시나리오

ai_inline_complete 응답을 기다리는 중 웹소켓이 끊겼다 재연결 → pending.seq 에 대한 응답이 영영 오지 않음 → 편집기에 계속 포커스가 있는 한 입력해도 ghost 요청이 나가지 않음(Escape 나 포커스 이동으로 dismiss 될 때까지). 인라인 편집은 Loading 스피너가 계속 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Disconnected/AuthenticationRequired 에서 `self.ai` 의 pending 과 Loading 세션을 정리하고(BrowserEvent::Disconnected 의 rejected seq 활용), invoke 실패 시에도 해당 request_id 의 pending 을 지웁니다.

### 확인 명령 제안

ai-d5.rs 에 sent 뒤 연결 종료를 알리는 정리 메서드를 호출하고 다시 request_manual→poll 했을 때 새 요청이 나오는지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked`.

### 반증 검증 사유

browser-editor.rs:2133-2153 Disconnected 처리는 self.ai 를 건드리지 않고, browser-shell.rs:105-109 도 rejected seq 를 Response 로 바꾸지 않습니다. client.rs:247-250 reject_all 은 pending 을 비우므로 응답이 오지 않습니다. flush_ai_calls 실패 분기(1366-1373)는 toast 만 남기고 pending(seq None)을 그대로 둡니다. 그 뒤 editor.rs:1775 와 1484 가 새 완성 요청과 인라인 편집 재제출을 막습니다. 포커스를 옮기면 dismiss 로 풀리므로 영구 고착은 아닙니다.

## editor-lsp-ai-15 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/tests/ai-d5.rs:78`
- 제목: ai-d5 검사가 300ms 디바운스·revision 거절·Tab/Escape 를 검증하지 않고 쓰이지 않는 빌더를 동어반복으로 단언

### 근거

시간 주입이 없습니다: AiState::now()(editor.rs:1927-1931)는 `context.input(|input| input.time)` 을 읽는데 검사는 `egui::Context::default()`(83행)만 넘겨 시간이 0 에 고정되고, 모든 검사가 `ai.request_manual(view)`(deadline = now)로 디바운스를 건너뜁니다. `after_event` 를 부르는 검사가 없습니다. 78행 검사 이름은 "요청_id와_문서_revision이_같을_때만" 이지만 106-118행은 requestId 불일치만 확인하고 문서를 바꾸지 않습니다. 41-75행은 `complete_call`·`inline_edit_call`·`request_cancel_call` 의 결과가 `json!({"request": complete})` 와 같은지 단언하는데, 이 빌더들은 제품 코드에서 호출되지 않고(AiState 는 1525-1529, 1802-1806행에서 직접 json 을 만듦) 구현이 단언식과 동일합니다. accept(Tab)·inline_event(Escape)·inline_command(부분 수락)을 부르는 검사가 없습니다.

### 실패 시나리오

AI_DEBOUNCE_SECONDS 를 0 으로 바꾸거나 after_event 가 deadline 을 잡지 않게 고쳐도, 완성 응답의 revision 검사를 지워도 7개 검사가 모두 통과합니다. finding 2·6·7·10 도 이 검사로는 드러나지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`Context::run(RawInput { time: Some(t), .. })` 로 시간을 넣어 0.29초에는 요청이 없고 0.3초에 나가는지, 문서 변경 뒤 응답이 ghost 가 되지 않는지, Tab 수락 뒤 본문과 Escape 뒤 취소 호출을 단언합니다.

### 확인 명령 제안

`cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test ai-d5 --locked` 에 위 사례를 추가해 실행.

### 반증 검증 사유

ai-d5.rs:83 은 egui::Context::default()만 넘겨 now()(editor.rs:1927-1931)가 고정값이고, 90·112·134·250행이 모두 request_manual 로 디바운스를 건너뜁니다. after_event·inline_event·accept·inline_command 를 부르는 검사는 grep 결과 없습니다. 78행 검사는 이름과 달리 106-118행에서 requestId 불일치만 확인하고 문서 revision 은 바꾸지 않습니다. 41-75행은 제품 코드에서 호출되지 않는 complete_call·inline_edit_call·request_cancel_call(editor.rs:2190-2209, src 호출 0건)을 구현과 같은 식으로 단언합니다.

## editor-lsp-ai-16 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d4.md:36`
- 제목: QA 문서와 기능표가 진입점에서 동작하지 않는 LSP·인라인 편집을 '연결됨'으로 적었고 D5 문서는 스스로 모순됨

### 근거

D4 문서 36행 "연결됨: `lsp_spawn` 채널 세션, `initialize`/`initialized`, 파일 탭 `didOpen`, ... `publishDiagnostics`와 편집기 marker, ... `textDocument/definition`(F12·⌘/Ctrl+클릭 ...), `textDocument/completion`(...)", 15행 "`desired_sessions`는 재연결 시 다시 열 세션 목록을 남깁니다". 기능표 800행도 같은 서술입니다. 실제로는 채널 메시지 모양 불일치로 initialize 단계에서 멈춥니다(finding 1). D5 문서 25행은 "`ai_inline_edit`는 D5B ... 에서 세션·preview·수락·취소까지 연결했습니다 ... Cmd/Ctrl+I로 열고" 라고 적고, 같은 문서 54행은 "인라인 편집 미배선: ... 호출 빌더만 있고 세션 UI·preview·수락이 없습니다", 기능표 801행도 "공개 호출 빌더(`inline_edit_call`)만 있고 ... 미배선" 이라고 적어 서로 어긋납니다. D5 문서 32행 검사 결과(70 통과, AI 3)는 D5B 이전 수치입니다.

### 실패 시나리오

문서의 '연결됨' 목록과 5절 실기 항목만 보면 브라우저 실기만 남은 상태로 읽히지만, 실기 1번 항목("`initialize`→`initialized`→`didOpen`")부터 통과할 수 없습니다. 재연결 재스폰 근거로 든 desired_sessions 경로는 실행되지 않습니다(finding 17). 인라인 편집은 문서마다 판정이 달라 현재 상태를 알 수 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

두 문서와 기능표 remote-editor-4·5 행을 실제 상태(host 단위 상태 기계만 확인, 실제 채널·UI 프레임에서는 미동작)로 고치고 D5 문서 4절의 낡은 항목을 정리합니다.

### 확인 명령 제안

`grep -n "미배선\|연결했습니다" docs/quality-assurance/2026-12-04-native-lane-rw-editor-d5.md` 로 모순 서술 확인.

### 반증 검증 사유

D4 문서 36행은 initialize/initialized·didOpen·publishDiagnostics·⌘/Ctrl+클릭·재연결 재스폰을 '연결됨'으로 적었고, 15행은 desired_sessions 재연결을 근거로 듭니다. 그러나 finding 1(문자열 메시지)·5(⌘클릭 폐기)·17(desired 비어 있음)로 실제로는 동작하지 않습니다. D5 문서 25행은 'D5B 에서 세션·preview·수락·취소까지 연결', 54행은 '인라인 편집 미배선', 기능표 801행은 '`inline_edit_call` 만 있고 미배선' 이라 서로 모순됩니다. 32-33행 수치(70 통과, ai-d5 3건)도 현재 ai-d5.rs 검사 7건과 맞지 않습니다.

## test-quality-3 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1775`
- 제목: AI 인라인 완성에서 요청이 진행 중일 때 입력하면 마지막 디바운스가 사라져 새 요청이 나가지 않음

### 근거

editor.rs:1767-1776 poll 은 deadline 에 도달하면 self.deadline = None 으로 지운 뒤 self.pending.is_some() 이면 return 합니다. pending 은 응답 수신(1691 take), dismiss, Escape 에서만 비워집니다. 타이핑(after_event 1735-1746)은 deadline 만 다시 세우고 stale pending 을 취소하거나 교체하지 않습니다. 응답 쪽(1716-1724)은 revision 이 달라지면 결과를 버립니다. 데스크톱 native 는 editor-ai-completion.rs:327-328 에서 새 요청 때 기존 entry 를 제거해 취소합니다.

### 실패 시나리오

'foo' 를 치고 300ms 쉬어 요청이 나간 뒤 응답이 오기 전에 'b' 를 입력합니다. 300ms 뒤 poll 이 pending 때문에 deadline 만 지우고 돌아가고, 이전 응답은 revision 불일치로 폐기됩니다. 사용자가 더 입력하지 않으면 제안이 영원히 나오지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

poll 에서 pending 의 revision 이 현재와 다르면 ai_request_cancel 을 쌓고 pending 을 비운 뒤 새 요청을 만듭니다.

### 확인 명령 제안

ai-d5.rs 에 request_manual → poll(요청 전송) → 문서 편집 → after_event 로 deadline 재설정 → poll 을 거친 뒤 take_calls 에 새 ai_inline_complete 가 있는지 단언하는 검사를 추가합니다.

### 반증 검증 사유

remote-domains/editor.rs:1767-1777 poll 은 deadline 이 지나면 먼저 self.deadline=None 으로 지우고, pending 이 있으면 return 합니다. pending 은 응답 수신(1691), dismiss(1875-1890) 에서만 비워집니다. after_event(1735-1746)는 deadline 만 다시 세웁니다. 응답이 오면 1716-1724 의 revision 불일치로 버려지고, 그 시점에는 deadline 이 이미 None 이라 다시 요청하지 않습니다. dismiss 를 부르는 곳은 Escape 경로(1756, 2050, 2078)뿐입니다. 시나리오대로 추가 입력이 없으면 제안이 나오지 않습니다.

## test-quality-4 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/tests/ai-d5.rs:78`
- 제목: AI 검사가 이름이 말하는 revision 불일치와 원본 인자 모양을 실제로 검증하지 않음

### 근거

ai-d5.rs:78 ai_응답은_요청_id와_문서_revision이_같을_때만_ghost가_된다 는 요청 id 가 맞는 응답과 'other' id 응답만 비교하고, 문서를 편집해 revision 이 달라진 완성 응답은 만들지 않습니다(revision 검사는 인라인 편집 검사 265-286 에만 있음). ai-d5.rs:41-75 ai_명령_호출은_원본_인자_모양을_보존한다 는 자기가 만든 요청 구조체를 complete_call 이 json!({"request": 요청}) 로 감싼 값과 비교합니다(editor.rs:2190-2209 가 같은 식). Tauri 의 ai_inline_complete, ai_inline_edit, ai_request_cancel 시그니처나 TS 호출과 대조하지 않으므로 serde 왕복 동어반복입니다. 인라인 편집 응답의 stale seq 경로는 있지만 완성 응답의 늦은 revision 은 단언이 없습니다.

### 실패 시나리오

AiState::response 의 snapshot.revision != pending.revision 비교(editor.rs:1717)가 삭제되거나 틀려도 이 검사 둘은 통과합니다. 오래된 제안이 새 문서에 ghost 로 붙는 회귀를 잡지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

검사 이름을 실제 내용에 맞추거나 revision 불일치 사례를 추가하고 인자 검사는 원본 바인딩 리터럴로 바꿉니다.

### 확인 명령 제안

완성 요청 직후 replace_selections 로 문서를 바꾼 뒤 정상 id 응답을 주고 ghost 가 비어 있는지 단언하는 검사를 추가합니다. 인자 모양은 src/shared/api/bindings.ts 820-837 기준 JSON 리터럴과 비교합니다.

### 반증 검증 사유

tests/ai-d5.rs:78-119 는 id 가 맞는 응답과 'other' id 응답만 비교하고, 문서를 바꿔 revision 이 달라진 완성 응답은 다루지 않습니다. 41-75 는 complete_call 결과를 json!({"request": 같은 구조체}) 와 비교하므로 serde 동어반복입니다. 다만 영향은 과장됐습니다. editor.rs:1717 의 revision 비교가 빠져도 ghost()(1825-1832)와 accept()(1864-1870)가 suggestion.revision != snapshot.revision 을 다시 확인하고 suggestion 을 지웁니다. 그래서 오래된 제안이 새 문서에 ghost 로 붙는 회귀는 실제로 생기지 않습니다. 약한 검사라는 지적만 남으므로 low 로 낮춥니다.
