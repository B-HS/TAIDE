# 2026-12-13 native lane rw-fix-editor 1/3: lsp

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-editor-lsp.md`의 finding 11건과, rw-fix-protocol이 넘긴 test-quality-13의 남은 부분(메인 채택 결정 3). 작업 위치는 worktree `TAIDE-lanes/rw-fix-editor`(브랜치 `lane/rw-fix-editor`)이고 시작할 때 미커밋 변경은 없었습니다. 경로는 따로 적지 않으면 `native/taide-remote-web/` 기준입니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름(`tests/lsp-d4.rs`, 따로 적은 것 제외) |
| --- | --- | --- | --- |
| editor-lsp-ai-3 | fixed | `src/remote-domains/editor.rs`(`LspState::ensure`·`servers_for`·`response`, `lsp_server_for_language` 삭제), `src/browser-editor.rs`(`lsp_spawn failed` toast 삭제) | `서버_목록의_설치된_서버만_붙이고_없는_언어와_미설치_서버는_spawn하지_않는다`, `spawn_실패는_탭이_열린_동안_다시_띄우지_않고_연결이_끊겼다_다시_붙으면_새로_띄운다` |
| editor-lsp-ai-4 | fixed | `editor.rs`(`LspState::send_queued`), `browser-editor.rs`(`show_file`) | `점_입력_프레임의_completion은_그_문자를_담은_didchange_뒤에_나간다` |
| editor-lsp-ai-5 | fixed | `editor.rs`(`RemoteLocations::request_at`, `take_definition_opens`) | `cmd_클릭_정의_이동은_클릭한_위치로_커서를_옮겨_응답을_연다` |
| editor-lsp-ai-8 | fixed | `editor.rs`(`completion_word`, `completion_model`) | `textedit_없는_완성_후보는_언어_단어_범위만_바꾸고_구분자와_들여쓰기를_지우지_않는다` |
| editor-lsp-ai-12 | fixed | `editor.rs`(`file_uri`·`normalized_uri`·`document_uri`·`spawned` rootUri·`notification`·`file_label`, `definition_path`·`percent_decode`를 `browser-editor.rs`에서 옮김) | `한글_공백_대괄호_경로는_인코딩한_uri로_열고_서버가_인코딩한_진단_uri도_찾는다` |
| editor-lsp-ai-14 | fixed | `tests/lsp-d4.rs`(진입 경로 host, 서버 형태 frame·응답, UTF-16, 진단, 수락, 호출 순서) | 이 표의 새 검사 9건과 바뀐 검사 1건 |
| editor-lsp-ai-17 | fixed | `editor.rs`(`desired`·`DesiredSession`·`desired_sessions`·`reset_runtime`·`detach_connections`·`complete_call`·`inline_edit_call`·`request_cancel_call` 삭제), `browser-editor.rs`(Connected 재스폰 루프·End 분기 `any` 삭제), `tests/ai-d5.rs` | `spawn_실패는_...`(실패 표시 해제 경로), `ai-d5` `ai_명령_호출은_제품_경로가_만든_인자가_서버_dto로_읽힌다` |
| editor-lsp-ai-18 | fixed | `editor.rs`(`markers`·`diagnostic_marker`) | `형식이_틀린_진단_하나는_그것만_건너뛰고_숫자_code는_문자열로_보인다` |
| editor-lsp-ai-19 | fixed | `editor.rs`(`flush_channels`·`end_session`·`release`·`response`) | `채널_end_뒤에는_탭이_열려_있는_동안_다시_띄우지_않는다`, `spawn_응답_전에_탭을_닫으면_늦게_온_세션을_lsp_stop으로_정리한다`, `서버_채널_end는_세션을_멈추고_lsp_stop을_보낸다`(기대 변경, 4절) |
| editor-lsp-ai-20 | fixed | `editor.rs`(`message`·`server_request`·`server_request_result`·`notification`) | `같은_id의_서버_요청은_정의_응답으로_쓰지_않고_원본처럼_응답한다` |
| test-quality-9 | fixed | `tests/lsp-d4.rs`, `tests/untitled-d2.rs` | 위 완성·정의·진단 검사(한글·이모지 줄, 0이 아닌 커서), `untitled-d2` `view_state의_column은_한글과_이모지_줄에서_utf16_1_기반으로_왕복한다` |
| test-quality-13(남은 부분) | fixed | `editor.rs`(`CompletionHandle::accept`의 `let _ = cursor;` 삭제, `submit_inline_edit` 실패 처리) | 동작 변화 없음(5절) |

판정의 근거 범위: `BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라 host 검사가 만들 수 없습니다(`src/lib.rs` 49-75). 그래서 이번에 LSP 조정 로직(탭↔세션 대응, 서버 감지, spawn 대기, 채널 flush, 응답 처리, 정의·완성 결과 반영)을 host에서 컴파일되는 `LspState`로 옮기고 `BrowserEditor`에는 접착 줄만 남겼습니다. 검사는 `BrowserEditor`가 부르는 같은 `LspState` 함수를 같은 순서로 지나고, `LspHost` 구현은 실제 `Client::invoke`로 seq를 받고 실제 `Channels`로 frame을 받습니다. 남은 wasm 접착 줄은 아래이며 wasm `cargo check`와 코드 읽기로만 확인했습니다(실행 확인은 7절 실기).

| 접착 줄(`src/browser-editor.rs`) | 하는 일 |
| --- | --- |
| `LspTransport`(`LspHost`·`ChannelRegistry` 구현), `lsp_parts` | `workbench.invoke` + `RemoteRequests::sent`, 실패는 `unsent` → `rejection_feedback`, 채널은 `BrowserShell` |
| `ensure_lsp`·`reconcile_lsp_tabs`·`flush_lsp_channels`·`flush_definition_completions` | 각각 `LspState::ensure`·`reconcile`(layout 탭 id 집합)·`flush`(연결된 동안)·`take_definition_opens` → `open_definition` |
| `show_file` | `tab_key`로 완성·정의 handle을 만들고, 프레임 뒤 `send_queued(현재 view snapshot)` |
| `poll` | 응답 분기 `LspState::response`, 끊김 분기 `LspState::disconnected`, 끝에 `show_completion_results` |

## 2. 원본 근거와 메인 채택 결정

기준은 데스크톱 native `lsp.rs`와 원본 TS(`src/entities/lsp`, `src/shared/lib/lsp`, `src/widgets/editor-pane/use-lsp-session.ts`)입니다.

| 항목 | 원본/데스크톱 | 원격(이번) |
| --- | --- | --- |
| 서버 선택 | `use-lsp-session.ts` 176 `filterAvailableLspServers(servers, languageId)`(`lsp.constant.ts` 9-10: `languageIds.includes && available`), 데스크톱 `lsp.rs` 1664-1673(manifest `language_ids` + `detect_servers` `available`) | `lsp_detect_servers`(서버 `remote-lsp.rs` 174, 반환형 `Vec<LspServerDetection>`)를 한 번 묻고 같은 조건으로 모든 서버를 붙임. 응답 전에는 붙이지 않고, 실패하면 끊길 때까지 붙이지 않음(원본 query `retry: 0`, 재연결 때 재조회) |
| spawn 실패 | `lsp-session-registry.ts` 488-491 `console.warn` + 레코드 삭제, toast 없음 | toast 삭제, 세션을 failed로 두고 그 키를 쓰는 탭이 모두 닫히거나 끊기면 다시 띄움 |
| initializationOptions | `use-lsp-session.ts` 183, 데스크톱 `lsp.rs` 1625-1627 | 감지 결과의 `initializationOptions`를 `initialize`에 넣음 |
| didChange와 완성 순서 | monaco `onDidChangeContent`가 편집 즉시 `didChange`를 보낸 뒤 완성 provider가 요청 | `send_queued`가 프레임에 쌓인 요청보다 먼저 그 탭 문서의 `didOpen`/`didChange`를 보냄 |
| ⌘/Ctrl+클릭 | 데스크톱 `editor-locations.rs` 1325-1353: Hover가 아니면 선택을 클릭 byte로 옮긴 뒤 요청 | 같게 |
| 완성 기본 범위 | 데스크톱 `editor-completion-supply.rs` 44-56 `word_at`(언어 word pattern, 없으면 `byte..byte`) | `completion_word`가 같은 계산(`taide_native_syntax::monaco_language(..).word_range`, 없으면 `plaintext`, 단어 없으면 커서) |
| URI | 서버 `taide_lsp::service::workspace_folder_uri`(`service.rs` 323-387: unreserved와 `/` 밖 바이트를 대문자 `%XX`), 진단은 `diagnostics.ts` 92 `monaco.Uri.parse(uri).toString()`로 정규화 | `file_uri`가 같은 인코딩, 받은 진단 URI는 디코딩 뒤 다시 인코딩한 키로 보관(`normalized_uri`) |
| 진단 변환 | `diagnostics.ts` 39-45, 100 진단마다 `toMonacoMarker`, `code: String(code)` | 진단마다 변환해 틀린 항목만 건너뜀, 숫자 code는 문자열 |
| 서버 요청 | `client.ts` 148-182(`method`+`id`는 요청, 핸들러 없으면 `-32601 method not found: <method>`), `server-request-handler-registry.ts` 32-47(`workspace/configuration` → items 길이만큼 null, `client/registerCapability`·`unregisterCapability`·`window/workDoneProgress/create` → null), 세션별 `workspace/semanticTokens/refresh`·`workspace/codeLens/refresh` → null(`lsp-session-registry.ts` 355-373) | `method`가 있으면 응답 대기와 맞추지 않고 위 표대로 답함 |
| 채널 End | 원본은 채널 종료로 세션을 다시 만들지 않음(다시 만드는 것은 effect 재실행: 다시 마운트·재연결) | End는 `lsp_stop`을 보내고 세션을 failed로 남겨 탭이 열린 동안 다시 띄우지 않음 |
| spawn 중 해제 | `lsp-session-registry.ts` 387-416 `disposeSession`이 `ready`를 기다린 뒤 `stopLspSession`(대기 중이면 `pendingSessionId`) | 세션이 없어진 뒤 온 spawn 응답의 세션 id로 `lsp_stop` |

## 3. 구현

- `LspHost`(공개 trait): `ChannelRegistry` + `send(Call) -> Option<u32>` + `open_channel()`. `BrowserEditor`는 `LspTransport`로, 검사는 `Host`(실제 `Client`·`Channels`)로 구현합니다.
- `LspState`가 `tabs: HashMap<TabId, LspTab { keys, document }>`, `spawns: BTreeMap<seq, PendingSpawn { key, channel, root }>`, `servers: Servers { Unknown, Pending(seq), Loaded, Failed }`를 가집니다. `ensure`는 서버 목록이 없으면 감지를 요청하고, 탭의 키·문서가 바뀌면 새 항목을 먼저 넣은 뒤 이전 항목을 `release`(다른 탭이 쓰는 세션은 유지, 마지막이면 `didClose`·`close_session`)하고, 없는 세션을 띄우고(`start_session`, spawn 전송 실패면 세션과 구독을 지워 다음 프레임에 다시 시도), 각 세션에 `didOpen`/`didChange`를 보냅니다(되감기는 rw-fix-protocol의 `unsent` 그대로).
- 여러 서버가 붙은 탭은 진단을 모두 합쳐 보이고(`diagnostics(tab, ..)`), 완성·정의는 초기화된 첫 서버(없으면 첫 서버)로 보냅니다(`tab_key`).
- 응답(`response`): 감지 응답은 `Vec<LspServerDetection>`로 읽고, spawn 응답은 그 세션이 아직 같은 채널로 기다리는 중이면 `spawned`, 아니면(탭이 닫혔거나 End로 끝남) `lsp_stop`. spawn 실패 응답은 기다리는 세션만 failed로 둡니다.
- 채널 End(`end_session`): `lsp_stop`, `session_id` 비움, failed. 구독은 End를 다 비우면 `Channels::take`가 지우고, 탭을 닫을 때는 `close_session`이 `close_channel`을 부릅니다.
- `take_definition_opens(store)`·`show_completion_results(store)`: 전에 `BrowserEditor::flush_definition_completions`·`flush_completion_completions`에 있던 현재 view·revision·접힌 커서 검사를 `is_current_cursor` 하나로 옮겼습니다.
- `disconnected`(=`stop_calls`): 모든 세션 `lsp_stop`, 탭·spawn 대기·서버 목록을 비웁니다. 재연결 뒤 보이는 탭의 `ensure`가 감지부터 다시 합니다(원본은 마운트된 편집기의 effect가 `remoteConnectionRevision`으로 재실행).
- 지시의 "이 lane이 고치는 파일" 밖 수정은 없습니다. `tests/ai-d5.rs`는 지운 빌더 검사를 제품 경로 검사로 바꿨습니다.

## 4. 실패 검사 → 통과 기록

순서: 먼저 LSP 조정 로직을 `LspState`로 옮기면서 결함 동작(고정 매핑, End 뒤 탭 매핑 삭제·재스폰, 닫을 때 spawn 대기 삭제, 프레임 요청 바로 전송, 인코딩 없는 URI, 진단 전체 `?`, `mouse_word_range` 기본 범위, 커서를 옮기지 않는 `request_at`, `method` 확인 없는 응답 매칭)을 그대로 두고, 새 검사를 써서 실행했습니다.

실패(구현 전): `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --test lsp-d4 <공통 꼬리>` exit 101, 25건 중 11건 실패(처음 실행에서 하네스가 감지 호출을 찾으며 다른 호출까지 비우고 테마 색이 빠져 있던 것을 고친 뒤 다시 실행한 결과).

| 검사 | 실패 출력 |
| --- | --- |
| `서버_목록의_설치된_서버만_붙이고_없는_언어와_미설치_서버는_spawn하지_않는다` | `left: ["lsp_spawn"]`, `right: ["lsp_detect_servers"]` |
| `spawn_실패는_탭이_열린_동안_다시_띄우지_않고_연결이_끊겼다_다시_붙으면_새로_띄운다` | 재연결 뒤 `left: ["lsp_spawn"]`, `right: ["lsp_detect_servers"]` |
| `점_입력_프레임의_completion은_그_문자를_담은_didchange_뒤에_나간다` | `left: ["textDocument/completion"]`, `right: ["textDocument/didChange", "textDocument/completion"]` |
| `cmd_클릭_정의_이동은_클릭한_위치로_커서를_옮겨_응답을_연다` | `left: [Selection { anchor: 0, head: 0 }]`, `right: [Selection { anchor: 17, head: 17 }]` |
| `textedit_없는_완성_후보는_언어_단어_범위만_바꾸고_구분자와_들여쓰기를_지우지_않는다` | `left: "log(foobar\n    \nx = co\n"`, `right: "log(foo.bar)\n    \nx = co\n"` |
| `한글_공백_대괄호_경로는_인코딩한_uri로_열고_서버가_인코딩한_진단_uri도_찾는다` | `left: "file:///synthetic/내 폴더"`, `right: "file:///synthetic/%EB%82%B4%20%ED%8F%B4%EB%8D%94"` |
| `형식이_틀린_진단_하나는_그것만_건너뛰고_숫자_code는_문자열로_보인다` | `diagnostics(..)`가 `None`(`unwrap` on `None`) |
| `같은_id의_서버_요청은_정의_응답으로_쓰지_않고_원본처럼_응답한다` | 응답 `left: []`, right: `[null, null]`·`null`·`-32601` 세 응답 |
| `채널_end_뒤에는_탭이_열려_있는_동안_다시_띄우지_않는다` | `assertion failed: spawn_requests(&host.take()).is_empty()` |
| `spawn_응답_전에_탭을_닫으면_늦게_온_세션을_lsp_stop으로_정리한다` | `assertion failed: lsp.response(&mut host, *seq, &result)`(대기 기록이 지워져 응답을 모름) |
| `서버_채널_end는_세션을_멈추고_lsp_stop을_보낸다` | `assertion failed: lsp.failed(&key)` |

`서버_채널_end는_...`는 기존 검사의 기대를 바꾼 것입니다. 전에는 End 뒤 `channel(&key).is_none()`(세션 삭제 → 다음 렌더에 즉시 재스폰)을 단언했고, 원본은 채널 종료로 세션을 다시 만들지 않으므로(2절) 지금은 `lsp_stop` 인자 전체와 failed를 단언합니다. `spawn_실패는_failed로_두고_reset에서_푼다`는 제품에서 부르지 않는 `reset_runtime`을 확인하던 검사라 실제 해제 경로(끊김 → 재연결 → 감지 → spawn)를 지나는 위 검사로 바꿨습니다. `ai-d5` `ai_명령_호출은_원본_인자_모양을_보존한다`는 지운 빌더를 확인하던 검사라, `AiState`가 실제로 만든 `ai_inline_complete`·`ai_request_cancel`·`ai_inline_edit` 인자를 서버 DTO(`AiInlineCompleteRequest`·`String`·`AiInlineEditRequest`, 서버 `remote-ai.rs` 48-58 `arg!`)로 읽는 검사로 바꿨습니다.

`untitled-d2` `view_state의_column은_한글과_이모지_줄에서_utf16_1_기반으로_왕복한다`는 구현 전에도 통과했습니다(변환은 공용 `byte_to_position`이 맞게 함). test-quality-9가 말한 약한 검사를 보강하는 회귀 검사로 남깁니다.

통과(구현 뒤): 같은 명령 exit 0, `lsp-d4` 25 통과. 전체 remote-web 검사는 6절.

검사 구성:

- 서버가 보내는 값: 감지 응답은 `Vec<LspServerDetection>`을 `serde_json::to_value`로, spawn 응답은 세션 id 문자열(`remote-ws.rs` 168-172가 `respond`의 JSON을 `Value`로 되읽어 응답 frame에 넣음), spawn 실패는 `serde_json::to_value(AppError::InvalidArgument(..))`(`remote-gateway.rs` `error_value`)입니다. 응답은 `taide_remote_wire::protocol::response_frame`을 검사 host의 `Client::text`로 읽습니다. LSP 메시지는 서버처럼 JSON 문자열로 감싼 채널 frame(`remote-lsp.rs` 121-125)을 `Channels::dispatch`로 넣습니다.
- 클라이언트가 보내는 인자: `lsp_spawn`의 `request`는 서버 `LspSpawnRequest`로, `onMessage`·`lsp_stop`의 `sessionId`·`root`·`owner`·`lsp_send`의 `sessionId`는 `String`으로 역직렬화해 단언합니다.
- UTF-16: `const 한😀 = foo` 줄에서 완성 위치 character 16(커서 byte 20), 정의 위치 character 13(byte 17), 진단 character 6..9 → byte 6..13, 서로게이트 가운데(character 8) 진단은 건너뜀.
- 완성 순서 검사는 실제 UI 편집기(`FileViews::show_surface`, `AiState`를 completion provider로)에 `Event::Text(".")`를 넣어 UI의 트리거 문자 경로(`editor-completion.rs` 1312-1318)가 요청을 쌓게 하고, `BrowserEditor::show_file`처럼 프레임 뒤 `send_queued`를 부릅니다.

## 5. test-quality-13 남은 부분(메인 채택 결정 3)

- 완성·정의 요청의 대기 상태: 원본은 요청 전송 실패를 `sendLspMessage(..).catch(() => undefined)`로 버리고(`lsp-session-registry.ts` 269·341) 대기 promise는 정리하지 않습니다. 원격도 같게 되감지 않습니다. 응답이 오지 않는 대기 항목은 화면에 영향이 없고, 다음 요청은 새 id를 씁니다.
- `initialized` 알림: 원본 `client.ts` 184-189는 `initialize` 응답 뒤 `notify('initialized')`를 보내고 실패를 같은 `.catch`로 버립니다. 원격도 세션을 초기화된 것으로 둡니다. `initialize` 전송 실패는 rw-fix-protocol대로 failed입니다.
- `CompletionHandle::accept`의 `let _ = cursor;`: 쓰지 않는 값을 버리던 줄이라 구조 분해에서 `cursor`를 뺐습니다.
- `Provider::submit_inline_edit`의 `let _ = AiState::submit_inline_edit(..)`: 이 함수의 오류는 세션 문서를 찾을 수 없을 때(문서가 닫힘)뿐입니다. 원본은 모델이 사라지면 인라인 편집 위젯도 함께 사라지므로, 오류면 세션을 닫습니다. `AiState::inline_edit`도 문서가 없으면 세션을 지우므로 화면에서 보이는 결과는 같고, 그래서 실패하는 검사를 만들 수 없었습니다.

## 6. 검증 명령과 결과

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-editor`.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast`(시작 시) | exit 0, 187 통과 |
| `... --test lsp-d4`(새 검사, 구현 전) | exit 101, 11건 실패(4절) |
| `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast`(구현·fmt 뒤) | exit 0, 197 통과(lib 82, `lsp-d4` 16→25, `untitled-d2` 8→9, `ai-d5` 7, 나머지 같음) |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry` | exit 0, 경고는 기존 것(UI crate dead code, `remote-domains/preview.rs`)뿐 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib` | exit 0, 경고는 기존 것(UI dead code, preview, canvas 없는 빌드의 `Feedback` 필드 6건·`show_feedback` 등) |
| `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` | 첫 실행 exit 1(이번에 바꾼 4개 파일만) → `cargo fmt` 적용 뒤 exit 0, 다른 파일 변화 없음 |

UI crate·앱 crate·`taide-model`·Cargo.toml·Cargo.lock은 바꾸지 않았으므로 UI·앱 검사는 이 묶음의 검증 대상이 아닙니다. 새 사용자 문구는 없습니다(지운 `"lsp_spawn failed"`는 하드코딩 toast였음).

## 7. 원본과 다르게 둔 점

- 완성·정의는 탭에 붙은 서버 중 하나(초기화된 첫 서버)로만 보냅니다. 원본 monaco와 데스크톱은 서버별 provider 결과를 합칩니다. 진단은 모든 서버 것을 합칩니다. 원격 `AiState`가 completion handle 하나만 받는 구조라 이번 finding 범위에서 바꾸지 않았습니다.
- 서버 root: 원본은 `lsp_resolve_root`, 데스크톱은 `find_root`(서버별 root strategy)를 쓰지만 원격은 프로젝트 root를 그대로 씁니다(D4 QA 1.3의 남은 것).
- 크기 등급: 원본 `isLspAttachableTier`(large·readOnly 제외)·데스크톱(Normal만)과 달리 원격은 등급을 보지 않습니다. 이번 finding 범위 밖이라 남겼습니다.
- `initialize`의 `capabilities`는 빈 객체입니다. `workspace.applyEdit`를 알리지 않으므로 `workspace/applyEdit` 요청은 원본의 세션별 처리기 대신 일반 규칙(`-32601`)으로 답합니다.
- `file_uri`는 POSIX 경로 기준입니다. monaco의 Windows 드라이브 문자 소문자화·역슬래시 처리는 하지 않습니다(원격 host 경로는 macOS 기준).
- spawn 실패 세션은 그 키를 쓰는 탭이 모두 닫히거나 연결이 끊길 때 다시 띄웁니다. 원본은 실패 레코드를 바로 지워 다음 마운트에서 재시도합니다. 탭이 열린 동안 매 프레임 재시도하지 않도록 둔 것입니다.

## 8. 사용자 실기 항목(브라우저)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 원격 브라우저에서 `package.json`·`.css`·`.html`·설치하지 않은 서버의 언어 파일을 연다 | 오류 toast가 뜨지 않고 LSP가 붙지 않음 | 1절 editor-lsp-ai-3, 접착 줄은 wasm check만 |
| TS 파일에서 `foo` 뒤에 `.`을 친다 | 멤버 후보가 뜸(점이 빠진 본문 기준 후보가 아님) | editor-lsp-ai-4 |
| 다른 줄의 식별자를 ⌘(Ctrl)+클릭 | 정의 위치로 이동 | editor-lsp-ai-5 |
| `log(foo.|)`에서 textEdit 없는 후보 수락, 들여쓰기만 있는 줄에서 수동 완성 수락 | `)`·들여쓰기가 남음 | editor-lsp-ai-8 |
| 한글·공백·`[id]`가 든 경로의 TS 파일에 오류를 만든다 | 진단 밑줄이 보임 | editor-lsp-ai-12 |
| host에서 LSP 세션을 끝낸다(예: 다른 창에서 같은 서버 정지) | spawn이 반복되지 않음, 탭을 모두 닫았다 다시 열면 다시 붙음 | editor-lsp-ai-19 |

## 9. 테스트 부채

- `BrowserEditor` 접착 줄(1절 표)은 wasm 전용이라 실행 검사가 없습니다. 실행이 필요해지는 시점: remote-web에 wasm 실행 검사(browser-probe의 편집기 시나리오)를 붙일 때. 남은 위험: `show_file`이 snapshot을 못 구하면 대기 요청을 `didChange` 없이 보냄(요청은 view가 있을 때만 쌓이므로 현재 경로에서는 생기지 않음).
- ⌘/Ctrl+클릭 검사는 UI의 픽셀 클릭 대신 UI가 부르는 `Provider::request_at`부터 지납니다. UI가 링크 누름에서 커서 이동을 건너뛰는 것은 `editor-definition-link.rs` 143-173(누름을 소비하고 뗄 때 `request_at`)·`editor_surface.rs` 3698-3700·3751-3753(`link_pointer`면 커서 이동을 건너뜀)을 읽어 확인했습니다. 재현 조건: 편집기 geometry로 바이트 좌표를 계산하는 검사 helper가 생기면 픽셀 클릭으로 바꿀 수 있습니다.
- 여러 서버 탭에서 완성·정의 결과 병합(7절)은 검사하지 않습니다.
