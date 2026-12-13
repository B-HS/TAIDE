# rw-fix-editor / lsp: 원격 LSP

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 11건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## editor-lsp-ai-3 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:815`
- 제목: json/css/html 서버 ID가 manifest에 없고 설치 여부도 확인하지 않아 흔한 파일을 열 때마다 lsp_spawn 실패 toast

### 근거

editor.rs:815-817 `"json" | "jsonc" => Some("vscodeJsonLanguageServer"), "css" | "scss" | "less" => Some("vscodeCssLanguageServer"), "html" => Some("vscodeHtmlLanguageServer")`. 이 세 ID는 저장소 전체에서 이 파일에만 있습니다(crates/taide-lsp/resources/lsp-servers.json 의 19개 id: vtsls, rustAnalyzer, basedPyright, ruff, marksman, jdtls, clangd, expert, luaLanguageServer, taplo, zls, terraformLs, kotlinLsp, gopls, rubyLsp, metals, haskellLanguageServer, dartls, sourcekitLsp). 서버는 crates/taide-runtime/src/lsp_actions.rs:154-155 `manifest::find_spec(server_id.as_str()).ok_or_else(|| AppError::InvalidArgument(format!("unknown language server: {server_id}")))?` 로 거절하고, 클라이언트는 browser-editor.rs:2253-2256 `self.lsp.spawn_failed(&lsp_key); self.feedback.push(Feedback::Ipc(AppError::Internal("lsp_spawn failed".into())));` 로 오류 toast 를 띄웁니다. 원본은 src/widgets/editor-pane/use-lsp-session.ts:176 `filterAvailableLspServers(servers, languageId)` 로 감지된 서버만 붙이고 실패는 146행 `console.warn` 뿐입니다.

### 실패 시나리오

package.json·tsconfig.json·.css·.html 탭을 연다 → lsp_spawn 이 InvalidArgument 로 실패 → "lsp_spawn failed" 오류 toast. 해당 언어 탭을 모두 닫았다 다시 열거나 재연결하면(stop_calls 가 세션을 지움) 다시 뜹니다. vtsls·rust-analyzer 등이 host 에 설치되지 않은 경우에도 같은 toast 가 뜨고, 서버가 준 실제 오류 문구는 버려집니다. manifest 의 나머지 12개 언어(go, c/cpp, java, python ruff 등)는 매핑이 없어 LSP 가 붙지 않습니다. QA 문서 1.1절은 세 ID를 정상 매핑으로 적었습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

고정 매핑 대신 `lsp_detect_servers` 결과(languageIds, 설치 여부)로 서버를 고르고, 없는 서버는 조용히 건너뜁니다. JSON/CSS/HTML 은 데스크톱처럼 내장 서비스 대상이므로 LSP 매핑에서 뺍니다.

### 확인 명령 제안

`grep -rn vscodeJsonLanguageServer crates native src` 로 manifest 부재 확인. `lsp_server_for_language` 가 돌려주는 모든 id가 `taide_lsp::manifest::find_spec` 에 있는지 단언하는 검사를 추가해 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked` 실행.

### 반증 검증 사유

grep 결과 vscodeJsonLanguageServer·vscodeCssLanguageServer 는 crates·native·src·src-tauri 전체에서 editor.rs 한 파일(815-817행)에만 있습니다. 서버 lsp_actions.rs:154-155 는 manifest::find_spec 에 없는 id 를 InvalidArgument 로 거절하고, 클라이언트 browser-editor.rs:2246-2257 은 응답이 Ok(Json String)이 아니면 spawn_failed 뒤 "lsp_spawn failed" toast 를 띄웁니다. ensure_lsp(1148-1204행)는 lsp_server_for_language 매핑만 보고 감지·설치 여부를 확인하지 않습니다. 탭을 닫으면 close_lsp_tab→stop_session 이 세션(과 failed 표시)을 지우고, Disconnected 2140행 stop_calls 도 지우므로 다시 열면 같은 toast 가 반복됩니다.

## editor-lsp-ai-4 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1910`
- 제목: 트리거 문자 완성 요청이 그 문자를 담은 didChange 보다 먼저 전송됨

### 근거

show_tab 순서: browser-editor.rs:2644 `self.ensure_lsp(...)`(편집 전) → 2666 `self.show_file(ui, project, &key, false)` → show_file 끝 1910-1912 `for call in calls.borrow_mut().drain(..) { let _ = self.workbench.invoke(call.command, call.args); }` → 그 뒤 2668-2678 `if output...changed ... { self.ensure_lsp(...) }` 에서야 didChange. 완성 요청은 같은 프레임의 편집 직후 UI editor-completion.rs:1312-1318 `provider.triggers(...).find(|trigger| text.ends_with(trigger))` → `provider.request(store, view, Trigger::Character(trigger))` 에서 `calls` 에 쌓입니다(editor_surface.rs:5178-5184 에서 input 처리 뒤 after_event 호출).

### 실패 시나리오

`foo` 뒤에 `.` 입력 → 같은 프레임에 textDocument/completion(position = `.` 뒤)이 먼저 나가고 didChange(version+1)가 뒤따름 → 서버는 `.` 이 없는 이전 본문 기준으로 줄 끝을 넘는 위치의 완성을 계산해 빈 목록이나 멤버가 아닌 후보를 돌려줌. 응답 시점에는 opened.revision 이 요청 revision 과 같아져 늦은 응답 검사(editor.rs:1171-1179)도 통과하므로 틀린 후보가 그대로 표시됩니다. QA 문서가 연결됐다고 적은 `.`·`:`·`"`·`'`·`/` 트리거 전부에 해당합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

show_file 에서 `calls` 를 비우기 전에 문서 revision 이 바뀌었으면 ensure_lsp(didChange)를 먼저 보냅니다. 또는 CompletionHandle::request 가 요청 전에 change_document 를 호출하도록 LspState 를 공유합니다.

### 확인 명령 제안

BrowserEditor 수준 검사에서 `.` Text 이벤트 1프레임 뒤 기록된 invoke 순서가 didChange → completion 인지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked`.

### 반증 검증 사유

browser-editor.rs:1819-1824 에서 show_file 지역 `calls` Rc 를 completion_handle 에 넘기고, UI editor-completion.rs:1312-1318 after_event 가 트리거 문자 입력 프레임에 provider.request→CompletionHandle::request(editor.rs:262-310)로 completion 을 `calls` 에 쌓습니다. CompletionHandle::request 는 change_document 를 부르지 않습니다. show_file 끝 1910-1912행이 `calls` 를 먼저 invoke 하고, didChange 는 show_tab 2666-2679행 show_file 반환 뒤 ensure_lsp→change_document(1163-1169행)에서야 나갑니다. 응답 때는 opened.revision 이 이미 새 revision 이라 1171-1179행 검사를 통과합니다.

## editor-lsp-ai-5 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1302`
- 제목: Cmd/Ctrl+클릭 정의 이동 응답이 커서 일치 검사에서 항상 버려짐

### 근거

UI는 정의 링크 클릭 시 포인터를 소비합니다: editor-definition-link.rs:152 `consumed_pointer |= self.pressed.is_some();`, editor_surface.rs:3698 `let is_problem_press = link_pointer || ...` → 3751-3753 `if !scrolling && !is_sticky_press && !is_problem_press ...` 로 커서 이동을 건너뜁니다. 그래서 데스크톱 provider 는 native/taide-native-app/src/editor-locations.rs:1339-1352 `if mode != Mode::Hover { store.set_view_state(view, SelectionSet { ... anchor: byte, head: byte ... }) }` 로 커서를 직접 옮깁니다. 원격 `DefinitionHandle::request_at`(editor.rs:554-594)는 `store: &EditorStore` 로 선택을 바꾸지 않고 `cursor = byte`(클릭 위치)만 pending 에 저장하며, 응답 처리 browser-editor.rs:1302-1307 은 `|| selection.anchor != selection.head || selection.head != completion.cursor { continue; }` 로 버립니다.

### 실패 시나리오

커서가 1행에 있는 상태에서 20행의 식별자를 Cmd+클릭 → 요청은 나가지만 커서는 1행 그대로 → 응답 도착 시 `selection.head != completion.cursor` → 결과 폐기, 아무 일도 일어나지 않음. 커서가 우연히 클릭한 바이트와 정확히 같을 때만 동작합니다. QA 문서 1.2·1.3절과 기능표 remote-editor-4 는 ⌘/Ctrl+클릭을 연결됨으로 적었습니다. lsp-d4.rs 는 request_at 을 커서 위치(0)로만 호출합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

RemoteLocations::request_at(`&mut EditorStore` 를 받음)에서 Hover 가 아니면 데스크톱처럼 선택을 byte 로 옮긴 뒤 요청합니다.

### 확인 명령 제안

lsp-d4.rs 에 커서 0, `provider.request_at(&mut store, view, 6, Mode::GoTo)` 뒤 응답을 넣고 BrowserEditor::flush_definition_completions 와 같은 조건(현재 head == completion.cursor)을 단언하는 검사 추가 후 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked`.

### 반증 검증 사유

editor-definition-link.rs:143-152 는 트리거 누름에서 consumed_pointer 를 켜고, 164-173행에서 클릭 byte 로 provider.request_at 을 부릅니다. editor_surface.rs:3698·3751-3753 은 link_pointer 이면 커서 이동을 건너뜁니다. 데스크톱 editor-locations.rs:1339-1352 는 Hover 가 아니면 선택을 byte 로 옮기지만, 원격 RemoteLocations::request_at(editor.rs:667-675)은 &mut store 를 받고도 DefinitionHandle::request_at(554-594)에 위임할 뿐 선택을 바꾸지 않고 cursor=byte 만 저장합니다. browser-editor.rs:1302-1308 은 `selection.head != completion.cursor` 이면 버리고, 다중 결과 위젯도 editor.rs:690-695 에서 같은 조건으로 지워집니다.

## editor-lsp-ai-8 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:410`
- 제목: 완성 기본 교체 범위에 더블클릭용 mouse_word_range 를 써서 textEdit 없는 후보 수락 시 구분자·공백·들여쓰기를 지움

### 근거

editor.rs:410-413 `let word = mouse_word_range(snapshot, cursor, false); ... let default_range = LspRange { start, end };`. mouse_word_range(native/taide-native-editor/src/editing.rs:516-540)는 구분자 묶음도 단어로 치고(527-530 `word.start <= cursor && (cursor < word.end || ...)`), 단어가 없으면 538-539 `line.byte_of(previous.map_or(0, |word| word.end))..line.byte_of(next.map_or(line.characters.len(), |word| word.start))` 로 주변 공백 전체를 돌려줍니다. Candidate::new(completion.rs:165-169)는 text_edit 이 없으면 `None => (default_range, default_range)` 를 쓰고, CompletionHandle::accept(editor.rs:380-393)는 `candidate.replace` 를 선택한 뒤 replace_selections 합니다. 데스크톱은 editor-completion-supply.rs:44-55 `language.word_range(...)` 이 없으면 `byte..byte` 입니다.

### 실패 시나리오

`log(foo.|)` 에서 `.` 뒤 완성(vtsls 처럼 단어가 없을 때 textEdit 을 주지 않는 서버) → previous_word 가 `.)` 구분자 묶음(3..5)을 돌려주고 cursor(4) < end(5) 라 기본 범위가 `.)` → `bar` 수락 시 `log(foobar` 가 됨. 들여쓰기만 있는 줄 `    |` 에서 수동 완성 → 기본 범위 0..4 → 수락하면 들여쓰기가 사라짐. `x = |` 에서는 앞 공백이 지워집니다. lsp-d4.rs 는 수락을 검사하지 않고 후보 변환도 커서 0(`const` 단어)에서만 확인합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

기본 범위를 언어 단어 정의(taide_native_syntax::monaco_language(...).word_range) 기준으로 구하고, 단어가 없으면 cursor..cursor 를 씁니다.

### 확인 명령 제안

lsp-d4.rs 에 본문 `log(foo.)`, 커서 8, 결과 `[{"label":"bar"}]` 로 completion_model 을 만든 뒤 `candidate(0).replace == 8..8` 을 단언하는 검사 추가. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked`.

### 반증 검증 사유

editor.rs:410-413 은 기본 범위를 mouse_word_range(…, false)로 구합니다. editing.rs:448-470 previous_word 와 527-530 판정에 따르면 `log(foo.)` 커서 8 에서 구분자 묶음 `.)`(7..9)가 후보가 됩니다(검토자가 적은 인덱스 3..5 는 틀렸지만 시나리오는 성립합니다). 공백뿐인 `    |` 는 previous/next 가 None 이라 538-539행에서 0..4 를 돌려줍니다. completion.rs:168 은 textEdit 이 없으면 default_range 를 쓰고, CompletionHandle::accept(editor.rs:375-393)는 candidate.replace 를 선택해 교체합니다. 데스크톱은 editor-completion-supply.rs:52 language.word_range 를 씁니다.

## editor-lsp-ai-12 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1293`
- 제목: 문서 URI 를 percent-encoding 하지 않아 공백·한글·대괄호·괄호가 든 경로의 진단이 표시되지 않음

### 근거

editor.rs:1291-1296 `DocumentKey::File(path) => Some(format!("file://{}", path.display()))`, 895행 `"rootUri": format!("file://{}", session.root)`. 진단은 서버가 보낸 uri 문자열 그대로 저장하고(917-919 `session.diagnostics.insert(uri.to_string(), diagnostics.clone())`) 조회는 인코딩되지 않은 문자열로 합니다(980-981 `let uri = document_uri(document)?; let values = session.diagnostics.get(&uri)?;`). 같은 파일의 definition_path(browser-editor.rs:3070-3072)는 `percent_decode(raw)` 를 하므로 서버가 인코딩된 URI 를 보낸다는 점은 전제돼 있습니다. 데스크톱은 lsp-diagnostics.rs 의 Store 가 wire URI 를 정규화합니다(검사 192-195행 `file:///synthetic/a(b),%20%ED%95%9C.rs` → `file:///synthetic/a%28b%29%2C%20%ED%95%9C.rs`).

### 실패 시나리오

`/Users/me/내 프로젝트/app/[id]/page.tsx` 를 연다 → didOpen 은 원문 경로 URI 로 나감 → vtsls·rust-analyzer 는 `%20`, `%5Bid%5D`, `%EB...` 로 인코딩한 URI 로 publishDiagnostics → HashMap 키 불일치 → marker 없음. Next.js 의 `[slug]`·`(group)` 폴더나 한글·공백 경로에서 진단이 뜨지 않습니다. 공백이 든 원문 URI 는 RFC 3986 상 유효하지 않아 서버가 거절할 수도 있습니다. lsp-d4.rs 는 `/synthetic/root/file.ts` 만 씁니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

보내는 URI 를 vscode-uri 규칙으로 인코딩하고, 받은 진단 URI 는 디코딩한 경로로 정규화해 키로 씁니다.

### 확인 명령 제안

lsp-d4.rs 에 경로 `/synthetic/내 폴더/[id]/a.ts` 문서와 `file:///synthetic/%EB%82%B4%20%ED%8F%B4%EB%8D%94/%5Bid%5D/a.ts` 진단을 넣고 `lsp.diagnostics(&key, &snapshot).is_some()` 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked`.

### 반증 검증 사유

editor.rs:1291-1296 document_uri 와 895행 rootUri 는 `format!("file://{}", path.display())` 로 인코딩하지 않습니다. 917-919행은 서버가 보낸 uri 문자열을 그대로 키로 저장하고, 980-981행은 인코딩하지 않은 문자열로 조회합니다. 같은 crate 의 browser-editor.rs definition_path 는 percent_decode 를 해 서버 URI 가 인코딩돼 온다는 점을 전제합니다. vtsls(vscode-uri)와 rust-analyzer(url crate)는 공백·비ASCII 를 percent-encode 해서 보내므로 키가 어긋납니다. 대괄호 인코딩 여부는 서버마다 다르지만, 한글·공백 경로만으로도 시나리오가 성립합니다.

## editor-lsp-ai-14 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/tests/lsp-d4.rs:79`
- 제목: lsp-d4 검사가 실제 wire 모양·배선·UTF-16·진단·수락을 구동하지 않음

### 근거

모든 서버 메시지를 `lsp.message(&key, &json!({...}))` 로 파싱된 객체로 넣습니다(79, 246-256, 300-307, 384-397행). 실제 채널은 JSON 문자열을 보냅니다(finding 1). 위치 검사는 229·367행 `json!({"line": 0, "character": 0})` 뿐이고 본문은 ASCII `const a = 1\n` 하나라 UTF-16↔byte 변환을 검증하지 않습니다. publishDiagnostics→`LspState::diagnostics`(editor.rs:978-1014), `CompletionHandle::accept`, BrowserEditor 의 ensure_lsp·reconcile_lsp_tabs·flush_lsp_channels(End 처리)·flush_definition_completions 를 부르는 검사가 없습니다. 478-494행 검사는 제품 코드에서 호출되지 않는 `reset_runtime` 을 확인합니다(`grep reset_runtime native/taide-remote-web/src` 결과는 정의 1건).

### 실패 시나리오

finding 1(문자열 메시지), 4(전송 순서), 5(Cmd+클릭), 8(기본 범위), 12(URI)가 모두 12개 검사가 통과한 상태로 남았습니다. 한글·이모지가 든 줄에서 character 가 UTF-16 단위로 나가는지, 진단 범위가 올바른 바이트로 바뀌는지는 어떤 검사도 확인하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Channels→flush 경로를 실제 frame 모양으로 구동하는 검사, `가😀b` 줄에서 위치·진단 범위 검사, accept 뒤 본문 검사, BrowserEditor 수준의 호출 순서 검사를 추가합니다.

### 확인 명령 제안

`cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked -- --list` 로 현재 검사 목록을 확인하고 위 사례를 추가해 실행.

### 반증 검증 사유

lsp-d4.rs:79·246·300·312·384·424·444 는 모두 `lsp.message(&key, &json!({...}))` 로 이미 파싱된 객체를 넣습니다. diagnostics()·CompletionHandle accept·ChannelJson 문자열 경로를 부르는 검사는 grep 결과 없습니다. 478-492행 검사는 reset_runtime 을 확인하는데, src 에서 reset_runtime 은 정의(editor.rs:1027) 한 건뿐입니다. 그래서 finding 1·4·5·8·12 가 검사를 통과한 채로 남았습니다.

## editor-lsp-ai-17 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2114`
- 제목: 재연결 시 desired_sessions 재스폰 루프와 reset_runtime·detach_connections·AI 호출 빌더가 실행되지 않는 코드

### 근거

Connected 처리 browser-editor.rs:2114-2131 `let desired = self.lsp.desired_sessions(); for (project, server, root) in desired { ... }` 는 Disconnected 처리 2140행 `self.lsp.stop_calls()` 가 editor.rs:1043 `self.desired.clear();` 로 목록을 비운 뒤에만 실행되므로 항상 빈 목록입니다. `reset_runtime`(editor.rs:1027), `detach_connections`(1023), `complete_call`·`inline_edit_call`·`request_cancel_call`(2190-2209)은 src 안에 호출이 없고 tests 에서만 쓰입니다. 채널 End 분기 1276-1279 `self.lsp_tabs.retain(|_, entry| entry.key != key); if self.lsp_tabs.values().any(|entry| entry.key == key) { continue; }` 의 조건은 retain 직후라 항상 거짓입니다.

### 실패 시나리오

재연결 뒤 LSP 는 보이는 탭이 다시 그려질 때 ensure_lsp 로만 살아나고, 보이지 않는 탭의 세션은 탭을 볼 때까지 없습니다. spawn 실패의 failed 표시는 reset_runtime 이 호출되지 않아 해당 언어 탭을 모두 닫기 전에는 풀리지 않습니다(커밋 1b728998 제목 'spawn 실패 고착 방지'와 달리 해제 경로가 검사에만 있음).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

재연결 재스폰을 ensure_lsp 하나로 정리하고 죽은 루프·메서드를 지우거나, stop_calls 가 desired 를 남기도록 바꿔 실제로 쓰이게 합니다.

### 확인 명령 제안

`grep -rn "reset_runtime\|detach_connections\|complete_call\|inline_edit_call\|request_cancel_call" native/taide-remote-web/src` 로 호출 부재 확인.

### 반증 검증 사유

Disconnected 처리 browser-editor.rs:2140 stop_calls 가 editor.rs:1043 에서 desired 를 비우고, stop_session(1051)도 desired 항목을 지웁니다. 그래서 Connected 2114-2131행 루프는 항상 빈 목록을 돕니다. grep 결과 reset_runtime·detach_connections·complete_call·inline_edit_call·request_cancel_call 은 src 안에 호출이 없습니다. End 분기 1276-1279행의 any 검사는 바로 앞 retain 으로 항상 거짓입니다. 실제 영향은 보이는 탭의 ensure_lsp 로 재생성되므로 low 가 맞습니다.

## editor-lsp-ai-18 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:984`
- 제목: 진단 하나가 형식에 맞지 않으면 그 파일의 marker 전체가 사라지고 숫자 code 는 버려짐

### 근거

editor.rs:983-1012 의 반복문 안에서 `let range = value.get("range")?;`, `u32::try_from(start.get("line")?.as_u64()?).ok()?`, `position_to_byte(document, start).ok()?`, `text: value.get("message")?.as_str()?.into()` 처럼 `?` 로 함수 전체(Option<Arc<MarkerSet>>)를 빠져나갑니다. 1009행 `code: value.get("code").and_then(Value::as_str).map(Into::into)` 는 숫자 code 를 None 으로 만듭니다. MarkerSet::new(diagnostics.rs:50-52)는 start > end 인 marker 가 하나라도 있으면 Err 이고 1013행 `.ok()` 로 전체가 None 이 됩니다.

### 실패 시나리오

서버가 진단 20개 중 하나의 range.end 를 서로게이트 쌍 가운데로 주거나(position_to_byte 가 InvalidBoundary) message 를 문자열이 아닌 값으로 주면 → 나머지 19개도 표시되지 않음. tsserver 의 숫자 code(예: 2304)는 표시되지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

항목별로 실패한 진단만 건너뛰고(`continue`), code 는 숫자도 문자열로 바꿔 담습니다.

### 확인 명령 제안

lsp-d4.rs 에 정상 진단 1개와 message 가 없는 진단 1개를 publishDiagnostics 로 넣고 `diagnostics()` 가 marker 1개를 돌려주는지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked`.

### 반증 검증 사유

editor.rs:983-1012 반복문 안의 `?`(984-996, 1007행)는 함수 전체에서 None 을 돌려주므로, 진단 하나가 형식에 맞지 않으면 그 파일의 marker 가 모두 사라집니다. 1009행 `and_then(Value::as_str)` 는 숫자 code 를 None 으로 만듭니다. 1013행 `.ok()` 로 MarkerSet::new 실패도 전체를 None 으로 만듭니다(MarkerSet::new 내부 조건은 직접 읽지 않았지만 앞의 `?` 만으로 시나리오가 성립합니다).

## editor-lsp-ai-19 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1275`
- 제목: 채널 End 뒤 제한 없이 즉시 재스폰하고 끝난 채널 구독을 닫지 않음

### 근거

browser-editor.rs:1275-1283 은 End 에서 lsp_tabs 항목을 지우고 `self.lsp.stop_session(&key)` 만 부릅니다. 다음 렌더의 ensure_lsp(1178-1195)가 조건 없이 새 채널과 lsp_spawn 을 만듭니다. 횟수 제한·지연이 없고 failed 표시는 spawn 응답 실패에만 붙습니다(2254행). stop_session·close_lsp_tab 어디에서도 `close_channel` 을 부르지 않습니다(`grep close_channel` 결과는 terminal_agent.rs 뿐).

### 실패 시나리오

host 가 세션을 정리해 End 가 오는 경우(유휴 종료 등)마다 탭이 보이는 한 곧바로 서버를 다시 띄웁니다. 서버가 뜨자마자 세션이 끝나는 상황이면 왕복 시간 간격으로 spawn 이 반복됩니다. 마지막 탭을 닫아 lsp_stop 한 세션의 구독은 Channels 에 남아 이후 프레임을 큐에 쌓습니다. spawn 응답 전에 탭을 닫으면 session_id 가 없어 lsp_stop 이 나가지 않습니다(editor.rs:1052-1054).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

End 재시도에 횟수 제한과 지연을 두고, 세션을 지울 때 채널을 close_channel 로 닫습니다. spawn 응답이 세션 제거 뒤에 오면 그 session_id 로 lsp_stop 을 보냅니다.

### 확인 명령 제안

BrowserEditor host 검사에서 ChannelEnd 를 연속 주입하며 lsp_spawn invoke 횟수가 상한을 넘지 않는지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked`.

### 반증 검증 사유

browser-editor.rs:1275-1283 End 처리는 lsp_tabs 항목과 세션만 지웁니다. 다음 렌더 ensure_lsp 에서 1172행 lsp_tabs 미포함, 1175행 failed 아님(세션 제거), 1178행 channel None 이 되어 즉시 새 채널과 lsp_spawn 을 보내며 횟수·지연 제한이 없습니다. grep 결과 editor 경로에서 close_channel 호출이 없습니다. spawn 응답 전에 탭을 닫으면 1052-1054행에서 session_id 가 없어 lsp_stop 이 나가지 않고, 1223행이 seq 매핑을 지워 늦은 응답의 세션도 정리되지 않습니다. 반복 재스폰 루프는 서버가 곧바로 End 를 보낼 때만 생기므로 low 가 맞습니다.

## editor-lsp-ai-20 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/editor.rs:1102`
- 제목: 서버가 보낸 요청(method 포함)을 id 만 보고 정의·완성 응답으로 처리하고 서버 요청에는 응답하지 않음

### 근거

editor.rs:1102-1128 definition_response 와 1158-1185 completion_response 는 `message.get("id").and_then(Value::as_i64)` 가 pending 키와 같으면 응답으로 간주하며 `method` 유무를 확인하지 않습니다. 정의 요청 id 는 471행 `next_id: 2` 부터 시작합니다. message()(902-937)는 `workspace/configuration`·`client/registerCapability` 같은 서버→클라이언트 요청에 응답을 보내는 분기가 없습니다.

### 실패 시나리오

정의 요청 id 2 가 대기 중일 때 서버가 `{"id":2,"method":"workspace/configuration",...}` 요청을 보냄 → result 가 없어 빈 대상으로 완료 처리되고 pending 이 지워짐 → 진짜 응답은 버려져 F12 가 아무 일도 하지 않음. 응답을 기다리는 서버는 해당 요청에서 멈출 수 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`method` 가 있는 메시지는 응답 매칭에서 제외하고, id 가 있는 서버 요청에는 null result 또는 MethodNotFound 오류로 답합니다. 클라이언트 요청 id 는 문자열 접두사 등으로 서버 id 공간과 분리합니다.

### 확인 명령 제안

lsp-d4.rs 에 정의 요청 뒤 같은 id 의 `method` 포함 메시지를 넣고 `take_definition_completions()` 가 비어 있으며 pending 이 유지되는지 단언. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test lsp-d4 --locked`.

### 반증 검증 사유

editor.rs:1102-1114 definition_response 와 1158-1170 completion_response 는 id 가 pending 키와 같으면 method 유무를 보지 않고 응답으로 처리합니다. 정의 id 는 471행에서 2부터 시작해 서버 요청 id 와 겹칠 수 있습니다. message()(902-937)에는 workspace/configuration·client/registerCapability 같은 서버 요청에 답하는 분기가 없습니다. 서버 요청 id 가 실제로 겹치는 빈도는 서버마다 다르므로 low 가 맞습니다.

## test-quality-9 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/tests/lsp-d4.rs:206`
- 제목: LSP 위치 검사가 모두 커서 0 인 ASCII 문서만 써서 UTF-16 변환과 커서 반영을 검증하지 못함

### 근거

lsp-d4.rs 의 문서는 'const a = 1\n' 하나이고 정의 요청(206-231)과 완성 요청(344-371)은 커서가 기본값 byte 0 이라 기대 position 이 {"line":0,"character":0} 입니다. 이름은 '현재 문서 uri와 커서 position을 보낸다'입니다. 다른 위치로 커서를 옮긴 요청이나 한글·이모지(비BMP)가 있는 줄의 UTF-16 character 를 확인하는 사례가 없습니다. 같은 약점이 untitled-d2.rs 101-153 의 Monaco view state 왕복(ASCII 'a\nbc')에도 있습니다. 기능표 remote-editor-2 는 'lineNumber·column UTF-16 1-based'를 적습니다.

### 실패 시나리오

byte_to_position 이 항상 (0,0) 을 돌려주거나 byte 오프셋을 그대로 character 로 쓰는 회귀가 생겨도 이 검사들은 통과합니다. 한글 문서에서 정의 이동과 완성 위치가 어긋나는 결함을 잡지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

커서를 이동한 비ASCII 사례를 추가합니다.

### 확인 명령 제안

'한a😀b' 같은 문서에서 커서를 b 앞에 둔 뒤 요청의 position.character 가 UTF-16 오프셋(4)인지, view state 왕복에서 column 이 UTF-16 기준인지 단언하는 검사를 추가합니다.

### 반증 검증 사유

tests/lsp-d4.rs:49 문서는 'const a = 1\n' 하나입니다. 정의 요청(206-231)과 완성 요청(344-371)은 커서가 0 이라 기대값이 {line:0, character:0} 이고, 커서를 옮기거나 비ASCII 를 쓰는 사례가 없습니다. 다만 변환 자체는 공용 taide_native_editor::lsp::byte_to_position(remote editor.rs:24, 280, 569 / files.rs:294)이 맡습니다. 이 함수는 native-editor/tests/lsp.rs 등에서 따로 검사됩니다. 그래서 'byte_to_position 회귀' 시나리오는 그쪽에서 잡힙니다. 남는 위험은 remote 가 잘못된 커서를 넘기는 경우뿐이라 low 로 낮춥니다.
