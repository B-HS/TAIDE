# rw-editor D4 LSP 채널 세션

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D4 행. 기준 커밋 `74392eb0`. D4는 `lsp_spawn` 채널 세션 위에 문서 동기화(D4A)·정의 이동(D4B)·완성(D4C)을 차례로 얹은 상태입니다. 완성은 LSP 후보 목록을 우선 표시하고 AI ghost는 D5 경로를 유지합니다.

## 1. 구현

### 1.1 세션·채널(`src/remote-domains/editor.rs`)

- `LspState`의 세션 키는 `<project>/<server>`이고 `project`·`server`·`root`·채널·`sessionId`·초기화 여부·연 문서·진단·정의/완성 요청 상태를 보관합니다.
- `lsp_server_for_language`가 언어 ID를 서버 ID로 매핑합니다: rust→`rustAnalyzer`, TS/TSX/JS/JSX→`vtsls`, python→`basedPyright`, markdown→`marksman`, json/jsonc→`vscodeJsonLanguageServer`, css/scss/less→`vscodeCssLanguageServer`, html→`vscodeHtmlLanguageServer`.
- `spawn_call`은 원본 `lspSpawn` 인자와 같은 `{ request: { projectId, serverId, root, owner }, onMessage }`를 만듭니다(`owner`는 `remote`). `onMessage`는 B2 `BrowserShell::open_channel`이 발급한 `__CHANNEL__:<id>` 인자입니다.
- `spawned`는 `lsp_spawn` 응답의 세션 ID 문자열을 저장하고 `initialize`(id 1, `processId: null`, `rootUri: file://<root>`, 빈 `capabilities`)를 보냅니다. `message`는 `initialize` 응답 뒤 `initialized` 알림을 보냅니다.
- `open_document`는 초기화가 끝난 뒤 `textDocument/didOpen`을 문서당 한 번 보내고 `OpenDocument { uri, version: 1, revision }`을 저장합니다. `change_document`는 revision이 달라졌을 때 version을 1 올려 `textDocument/didChange`(`contentChanges: [{ text: 전체 본문 }]`, range 없음)를 보내고, `close_document`는 `textDocument/didClose`(`{ textDocument: { uri } }`)를 반환합니다.
- `message`는 `textDocument/publishDiagnostics`를 URI별로 보관하고 UTF-16 line/character를 `taide_native_editor::lsp::position_to_byte`로 바이트 범위로 바꿔 `MarkerSet`을 만듭니다.
- `desired_sessions`는 재연결 시 다시 열 세션 목록을 남깁니다. `stop_session`은 세션과 desired 항목을 지우고 `lsp_stop`(`sessionId`·`root`·`owner`)을 반환하며, `stop_calls`는 모든 세션의 결과를 모읍니다.
- `Definitions`·`DefinitionHandle`·`RemoteLocations`가 `textDocument/definition`을 담당합니다. 요청은 `{ textDocument: { uri }, position }`을 보내고 `(key, id)`별 pending에 view·문서·revision·cursor를 저장합니다. 응답은 `Location`·`Location[]`·`LocationLink`를 `Target`으로 파싱해 `Locations` 모델로 만들며, 세션에 열린 문서의 현재 revision과 요청 revision이 다르면 응답을 버립니다.
- `Completions`·`CompletionHandle`이 `textDocument/completion`을 담당합니다. 요청은 `{ textDocument: { uri }, position, context: { triggerKind, triggerCharacter? } }`를 보내고 pending에 view·문서·revision·cursor·자동 여부를 저장합니다. 응답은 `CompletionList`/배열을 `Candidates::new`→`Model`로 변환하며, revision 불일치 응답은 `LspState`에서 버립니다.
- `completion_model`은 현재 snapshot·cursor에 맞는 word range를 기본 교체 범위로 삼아 후보를 만들고 `Model`을 반환합니다. 빈 후보는 `None`입니다.
- `detach_connections`는 남아 있지만 remote-web의 연결 종료 경로는 `stop_calls`를 사용합니다.

### 1.2 편집기 배선(`src/browser-editor.rs`, `src/files.rs`)

- `BrowserEditor`에 `lsp`, `lsp_tabs`(탭→`{ 키, 문서 ID }`), `lsp_spawns`(호출 seq→세션 키), `pending_definition`(경로→정의 범위)을 둡니다.
- 파일 탭을 그릴 때 `ensure_lsp`가 언어별 세션을 만들고 `didOpen`/`didChange`를 보냅니다. `show_file`이 `output.changed`를 반환하면 같은 프레임에 `didChange`를 다시 보냅니다.
- `reconcile_lsp_tabs`가 매 poll마다 layout의 root·보조 창 전체 탭과 `lsp_tabs`를 비교해 닫힌 탭을 정리합니다. 마지막으로 그 문서를 보던 탭이면 `didClose`, 마지막으로 그 세션을 쓰던 탭이면 `lsp_stop`을 보냅니다.
- `flush_lsp_channels`가 채널 메시지를 `LspState::message`로 넘깁니다. 채널 `End`에서는 탭 매핑을 지우고 `lsp_stop`을 보내며, 다음 렌더의 `ensure_lsp`가 새 세션을 만듭니다.
- `Disconnected`/`AuthenticationRequired`에서는 `stop_calls` 결과를 `invoke`합니다. remote-wire는 연결이 닫힌 동안 호출을 outbox에 넣고 재연결 시 새 `Connected` 처리보다 먼저 보냅니다.
- 정의 이동은 `RemoteLocations`를 `FileSurface.locations`로 넘기고, F12는 `show_file`이 만든 editor keymap에서 `DefinitionHandle::request_at(Mode::GoTo)`을 호출합니다. ⌘/Ctrl+클릭은 UI `editor_definition_link`가 같은 `request_at`을 호출합니다. 결과가 1개면 같은 파일은 커서를 옮기고, 다른 파일은 열린 view를 활성화하거나 `layout_open_tab`으로 연 뒤 `pending_definition`으로 커서를 복원합니다. 여러 개면 `Locations` 위젯을 표시합니다.
- 완성은 `CompletionHandle`을 `AiState::set_completion`으로 넘깁니다. `AiState`는 LSP 후보 목록을 `current`에서 우선 반환하고, AI ghost는 기존 `request_manual`·`inline_preview`·`inline_event` 경로를 유지합니다. 후보 수락은 `CompletionHandle::accept`가 후보의 `replace` 범위를 선택한 뒤 `replace_selections`로 본문을 바꿉니다.
- `flush_definition_completions`·`flush_completion_completions`가 응답 도착 뒤 현재 view의 문서·revision·커서를 다시 확인해 늦은 응답을 버리고, 정의는 단일 결과 열기/다중 결과 위젯으로, 완성은 `Model` 저장으로 나눕니다.
- `editor_surface`에 `show_tokenized_with_save_completion_and_locations`를 추가해 `EditorRequest.locations`와 기존 completion을 함께 넘깁니다. `files.rs` `FileSurface`는 completion·locations·location keymap을 전달합니다.
- 파일 탭 presentation에 `editor_presentation.options.diagnostics`와 `editor_diagnostic_colors`를 넣어 기존 UI 편집기 진단 표시 경로를 사용합니다.

### 1.3 실제로 연결된 범위와 아닌 범위

연결됨: `lsp_spawn` 채널 세션, `initialize`/`initialized`, 파일 탭 `didOpen`, 편집 시 `didChange`, 탭을 닫을 때 `didClose`, `publishDiagnostics`와 편집기 marker, 마지막 탭·LSP 채널 종료·브라우저 연결 종료 시 `lsp_stop`, 재연결 시 재스폰, `textDocument/definition`(F12·⌘/Ctrl+클릭, 단일 결과 열기·다중 결과 위젯), `textDocument/completion`(수동/문자 트리거 요청, 후보 목록, 수락, revision·cursor 늦은 응답 거절).

연결되지 않음:

- **완성의 원본 세부**: snippet 삽입·추가 편집(additional text edits)·`itemDefaults`·정렬/필터의 `leading`/`delta`·자동 트리거 정책·상세 문서/`detail` 패널·`CompletionItem` resolve.
- **정의 주변 기능**: hover, signature help, declaration/type definition/implementation/references, peek 미리보기.
- **저장 동기화**: `textDocument/didSave`.
- **기타 데스크톱 LSP 범위**: code action, formatting, rename, semantic token, inlay hint, folding, document/workspace symbol, code lens, selection range.
- **capability 협상**: 빈 `capabilities`와 `initializationOptions` 없음. 서버별 root strategy·manifest 옵션·설치 감지도 사용하지 않고 프로젝트 root를 그대로 씁니다.

갱신(2026-12-13, rw-fix-editor lsp): 위 1.1의 고정 매핑(`lsp_server_for_language`, 특히 manifest에 없는 json/css/html ID)·`desired_sessions`·`detach_connections`, 1.2의 `lsp_tabs`·`lsp_spawns`·채널 End 뒤 즉시 재스폰, 1.3의 "재연결 시 재스폰"과 "⌘/Ctrl+클릭 연결됨"은 3b5fdeef 코드와 맞지 않았습니다(⌘/Ctrl+클릭 응답은 커서 검사에서 항상 버려졌고, 재스폰 루프는 비어 있었음). 지금은 `LspState`가 `lsp_detect_servers`의 설치된 서버만 붙이고 탭·spawn 대기·채널 End를 직접 다루며, 클릭 위치로 커서를 옮긴 뒤 정의를 요청합니다. `initializationOptions`는 서버 감지 결과에서 보냅니다. 상세는 `2026-12-13-native-lane-rw-fix-editor-lsp.md`.

갱신(2026-12-13, rw-fix-editor ai, editor-lsp-ai-16): 위 "연결됨" 목록의 `initialize`/`initialized` 이하도 3b5fdeef에서는 실제 채널에서 동작하지 않았습니다. 서버가 LSP 본문을 JSON 문자열로 보내는데 클라이언트가 객체로 읽어 initialize 응답을 인식하지 못했기 때문입니다(rw-fix-protocol channels가 고침, `2026-12-13-native-lane-rw-fix-protocol-channels.md`). 당시 "연결됨"은 host 상태 기계 단위 확인이었고, 지금은 서버 형태 frame을 넣는 `tests/lsp-d4.rs`가 확인하며 브라우저 실기는 남아 있습니다.

### 1.4 앱 `lsp*.rs` host 결합 분리

D4 사양의 "앱 `lsp*.rs`에서 host 결합 분리"는 **하지 못했습니다**. 앱 crate의 LSP 파일 약 40개는 `AppServices`·tokio·프로세스·worker에 그대로 결합되어 있습니다. 이번 구현은 앱을 바꾸지 않고, 기존 `remote-lsp.rs` 허용 목록의 `lsp_spawn`·`lsp_send`·`lsp_stop` 명령 위에 remote-web 쪽 최소 LSP 클라이언트(`LspState`)를 둔 것입니다. 따라서 진단·문서 동기화·정의·완성 외 기능은 앱과 공유되지 않으며, 데스크톱과 같은 위젯·상태를 쓰는 구조가 아닙니다.

## 2. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection --locked` | **86 통과**(메인 pen 확인. D4C 기준. D4A 80→D4B 83→D4C 86) |
| UI `cargo test --features native-host,inspection` | **389 통과**(메인 pen 확인) |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry --locked` | exit 0(메인 pen 확인) |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0(메인 pen 확인) |
| `cargo fmt -- --check`(remote-web, browser-probe, UI) | exit 0(메인 pen 확인) |
| 앱 LSP 필터(LSP mock) | 앱 crate를 바꾸지 않아 실행하지 않음 |

`tests/lsp-d4.rs`(11건)가 고정하는 것:

1. `didOpen` version 1·전체 본문·중복 억제, 편집 시 `didChange` version 2·3과 range 없는 전체 본문, `didClose` 모양과 닫은 뒤 무전송.
2. `stop_session`/`stop_calls`의 `lsp_stop` 인자와 세션·desired 정리.
3. 정의 요청의 `textDocument.uri`·`position`, `Location[]`→`Locations` 변환, 늦은 revision과 이동한 커서 거절.
4. 완성 요청의 `textDocument.uri`·`position`·`context.triggerKind`/`triggerCharacter`, `CompletionList`→후보 `Model` 변환, 늦은 revision과 이동한 커서 거절.

브라우저 실기 항목은 5절입니다.

## 3. 원본 근거

| 동작 | 근거 |
| --- | --- |
| `lsp_spawn`·`lsp_send`·`lsp_stop` 명령과 채널 인자 | `src/shared/api/bindings.ts:406,419,445`, `native/taide-native-app/src/remote-lsp.rs:94-149` |
| 세션 스폰·초기화·재초기화 | `src/entities/lsp/lsp.ipc.ts:11-36`, `src/entities/lsp/lsp-session-registry.ts:30,269,341` |
| 문서별 `didChange` 구독 | `src/widgets/editor-pane/use-lsp-session.ts:138`, `src/entities/lsp/lsp-session-registry.ts:688-711` |
| `didOpen`·`didChange`·`didClose`·version | `src/shared/lib/lsp/client.ts:190-219`, `src/shared/lib/lsp/client.test.ts:380-424` |
| `publishDiagnostics` 처리 | `src/shared/lib/lsp/client.ts:126` |
| 정의 이동·완성 capability·요청 | `src/shared/lib/lsp/client.ts:50,52`, `src/widgets/editor-pane/use-editor-lsp-integration.ts`, `native/taide-native-app/src/editor-locations.rs:1137-1623` |
| 후보 모델·수락 | `native/taide-native-editor/src/completion.rs`의 `Candidate`/`Candidates`, `native/taide-native-editor/src/completion-model.rs` |
| 앱 LSP 액션·프로세스 | `crates/taide-runtime/src/lsp_actions.rs:131-209`, `native/taide-native-app/src/lsp-process.rs`, `lsp-recovery.rs`, `lsp-diagnostics.rs` |

## 4. 원본과 다르게 둔 점

- `didChange`는 원본의 incremental range 대신 range 없는 전체 본문 한 건을 보냅니다. LSP 3.17에서 유효하지만 큰 파일에서는 전송량이 큽니다.
- `didOpen` version을 문서 revision이 아니라 1로 시작합니다. 문서를 닫았다 다시 열면 version은 다시 1입니다.
- `lsp_stop`은 그 세션을 쓰는 마지막 탭이 닫힐 때만 보냅니다. 브라우저 연결 종료 시의 `lsp_stop`은 outbox에 들어가 재연결 직후 전송되므로, 연결이 영구히 돌아오지 않으면 앱에 도달하지 않습니다.
- 정의 응답의 revision은 `LspState`가 열린 문서 revision으로 거절하고, cursor는 `flush_definition_completions`/`RemoteLocations::current`가 현재 선택과 비교해 거절합니다. 원본처럼 서버별 provider capability를 확인하지 않고 언어별 서버가 있으면 요청합니다.
- 정의 결과가 1개일 때 같은 파일은 selection만 옮기며 정확한 스크롤 위치는 보장하지 않습니다. 다른 파일은 `layout_open_tab`으로 열고 다음 렌더에서 selection을 복원합니다.
- 완성은 `CompletionList`/배열만 처리하고 `itemDefaults`, `additionalTextEdits`, snippet 편집, `CompletionItem/resolve`, `detail`/문서 패널을 쓰지 않습니다. 후보 수락은 `text_edit`/`insert_text`/label을 `replace` 범위에 일반 텍스트로 넣습니다.
- 완성 `leading`/`delta`는 비워 두어 입력 중 필터가 원본처럼 동작하지 않을 수 있습니다. 자동 트리거는 켜지 않았고(`should_auto_trigger=false`), 수동 요청과 `.`·`:`·`"`·`'`·`/` 트리거 문자열만 제공합니다.
- `didSave`와 hover 등 나머지 요청은 보내지 않습니다. `lsp_spawn`은 앱에서 기존 세션을 재사용할 수 있지만 remote-web은 재사용 여부와 무관하게 매번 `initialize` id 1을 보냅니다.
- root는 프로젝트 root 하나이며, 서버별 `rootStrategy`·`initializationOptions`·workspace folders를 쓰지 않습니다.
- 진단 URI가 `file://`인 파일 탭만 표시합니다. untitled·앱 파일·가상 문서는 `document_uri`가 `None`이라 진단·동기화·정의·완성이 없습니다.
- `MarkerSet`을 매 프레임 진단 목록에서 새로 만듭니다. 진단이 많은 파일에서 프레임마다 문자열 복제·정렬이 반복됩니다.

## 5. 브라우저 실기 항목

자동 검사는 컴파일과 host 스위트까지 확인했습니다. 아래는 "미확인(실기)"입니다.

1. Rust/TS 파일 탭을 열면 `lsp_spawn`→`initialize`→`initialized`→`didOpen`이 순서대로 서버에 도달하고 진단 marker가 표시되는지.
2. 편집하면 `didChange`가 version 2, 3…으로 도달하고 서버 진단이 새 내용 기준으로 갱신되는지.
3. 같은 파일을 두 탭에서 열고 편집할 때 `didChange`가 중복되지 않고, 한 탭만 닫으면 `didClose`가 나가지 않으며 마지막 탭을 닫을 때 `didClose`→`lsp_stop`이 나가는지.
4. F12와 ⌘/Ctrl+클릭으로 정의 요청이 나가고, 단일 결과는 해당 파일/위치가 열리며 다중 결과는 locations 위젯이 표시되는지.
5. 수동 완성 요청(단축키)과 `.` 등 트리거 문자로 후보 목록이 표시되고, 후보 선택·수락이 본문에 반영되는지. AI ghost가 LSP 목록과 충돌하지 않는지.
6. 정의/완성 응답 전에 문서를 편집하거나 커서를 옮겼을 때 늦은 결과가 표시되지 않는지.
7. 연결이 끊겼다가 다시 붙으면 이전 세션 `lsp_stop`이 먼저 전달되고 새 채널·세션이 만들어져 진단·정의·완성이 다시 동작하는지.

## 6. 테스트 부채·남은 작업

- 완성 원본 세부: snippet 삽입, `additionalTextEdits`, `itemDefaults`, `detail`/문서 패널, `CompletionItem/resolve`, `leading`/`delta` 기반 필터, 자동 트리거와 `isIncomplete` 재요청.
- 정의 원본 세부: declaration/type definition/implementation/references, hover·documentation link, peek 미리보기, 정확한 reveal/scroll.
- `didSave` 동기화와 저장 뒤 진단 갱신.
- 앱 `lsp*.rs`의 host 결합 분리와 공용 LSP 클라이언트 crate/UI 모듈화. 현재는 remote-web 전용 최소 구현입니다.
- `lsp_restart`·재초기화·서버 감지/설치/root 해석 연결과 재사용 세션의 initialize 중복 위험.
- `MarkerSet` 캐시(프레임마다 재생성 방지).
- 브라우저 탭 닫기→`lsp_stop`, F12→정의, 완성 수락의 자동 검사는 `LspState` 수준만 고정되어 있고 브라우저 배선 자체는 실기 대상입니다.
- 앱 LSP 필터(LSP mock) 검증은 앱 crate 변경이 생길 때 실행해야 합니다.
- clippy는 실행하지 않았습니다.
