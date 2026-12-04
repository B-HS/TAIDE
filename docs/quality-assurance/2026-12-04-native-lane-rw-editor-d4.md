# rw-editor D4 LSP 채널 세션

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D4 행. 기준 커밋 `1c0a326c`. 이번 슬라이스는 `textDocument/didChange`·`didClose` 문서 동기화와 탭·연결 종료 시 `lsp_stop`입니다. 완성·정의 이동은 아직 범위 밖입니다.

## 1. 구현

### 1.1 세션·채널(`src/remote-domains/editor.rs`)

- `LspState`의 세션 키는 `<project>/<server>`이고 `project`·`server`·`root`·채널·`sessionId`·초기화 여부·연 문서·진단을 보관합니다.
- `lsp_server_for_language`가 언어 ID를 서버 ID로 매핑합니다: rust→`rustAnalyzer`, TS/TSX/JS/JSX→`vtsls`, python→`basedPyright`, markdown→`marksman`, json/jsonc→`vscodeJsonLanguageServer`, css/scss/less→`vscodeCssLanguageServer`, html→`vscodeHtmlLanguageServer`.
- `spawn_call`은 원본 `lspSpawn` 인자와 같은 `{ request: { projectId, serverId, root, owner }, onMessage }`를 만듭니다(`owner`는 `remote`). `onMessage`는 B2 `BrowserShell::open_channel`이 발급한 `__CHANNEL__:<id>` 인자입니다.
- `spawned`는 `lsp_spawn` 응답의 세션 ID 문자열을 저장하고 `initialize`(id 1, `processId: null`, `rootUri: file://<root>`, 빈 `capabilities`)를 보냅니다. `message`는 `initialize` 응답 뒤 `initialized` 알림을 보냅니다.
- `open_document`는 초기화가 끝난 뒤 `textDocument/didOpen`을 문서당 한 번 보내고 `OpenDocument { uri, version: 1, revision }`을 저장합니다. 본문은 전체 텍스트, 언어 ID는 문서 metadata입니다. 대상은 `DocumentKey::File` 경로가 있는 문서뿐입니다.
- `change_document`는 같은 문서의 `revision`이 달라졌을 때 version을 1 올리고 `textDocument/didChange`를 보냅니다. `contentChanges`는 `[{ text: 전체 본문 }]` 한 건이며 range를 쓰지 않습니다. 원본 TS는 incremental change를 보내지만 전체 본문도 LSP 3.17에서 유효합니다(4절).
- `close_document`는 `opened`에서 문서를 제거하고 `textDocument/didClose`(`{ textDocument: { uri } }`, version 없음)를 반환합니다. 닫은 문서는 이후 `change_document` 대상이 아닙니다.
- `message`는 `textDocument/publishDiagnostics`를 URI별로 보관합니다. `diagnostics`는 LSP의 UTF-16 line/character를 `taide_native_editor::lsp::position_to_byte`로 바이트 범위로 바꾸고 severity 1~4를 `Severity`로 매핑해 `MarkerSet`을 만듭니다.
- `desired_sessions`는 재연결 시 다시 열 세션 목록을 남깁니다. `stop_session`은 세션과 desired 항목을 지우고 `lsp_stop`(`sessionId`·`root`·`owner`)을 반환합니다. `stop_calls`는 모든 세션의 `stop_session` 결과를 모읍니다.
- `detach_connections`는 남아 있지만 remote-web의 연결 종료 경로는 이제 `stop_calls`를 사용합니다.

### 1.2 편집기 배선(`src/browser-editor.rs`)

- `BrowserEditor`에 `lsp`, `lsp_tabs`(탭→`{ 키, 문서 ID }`), `lsp_spawns`(호출 seq→세션 키)를 둡니다.
- 파일 탭을 그릴 때 파일 바인딩 뒤 `ensure_lsp`를 호출합니다. 언어에 맞는 서버가 없으면 아무 것도 하지 않고, 세션이 없으면 `open_channel`→`begin`→`lsp_spawn` 호출→응답 seq 등록을 합니다. 같은 탭·키·문서면 `didOpen` 또는 `didChange`를 보냅니다.
- `show_file`이 `output.changed`를 반환한 직후 현재 snapshot으로 `ensure_lsp`를 다시 호출해 같은 프레임에 `didChange`를 보냅니다. 다음 프레임의 `ensure_lsp`는 revision이 같아 중복 전송하지 않습니다.
- `reconcile_lsp_tabs`가 매 poll마다 layout의 root·보조 창 전체 탭 ID와 `lsp_tabs`를 비교합니다. 사라진 탭은 `close_lsp_tab`으로 정리합니다.
- `close_lsp_tab`은 마지막으로 그 문서를 보던 탭이면 `didClose`를, 마지막으로 그 세션을 쓰던 탭이면 `lsp_stop`을 보냅니다. 같은 파일을 두 탭이 공유하면 마지막 탭이 닫힐 때만 `didClose`합니다.
- `flush_lsp_channels`가 매 poll마다 채널을 drain해 JSON 메시지를 `LspState::message`로 넘기고 반환된 `initialized`/`lsp_send` 호출을 보냅니다. 채널 `End`는 탭 매핑을 지우고 해당 세션에 `lsp_stop`을 보내며, 다음 렌더의 `ensure_lsp`가 새 세션을 만듭니다.
- `Disconnected`/`AuthenticationRequired`에서는 `stop_calls` 결과를 `invoke`합니다. remote-wire는 연결이 닫힌 동안 호출을 outbox에 넣고 재연결 시 새 `Connected` 처리보다 먼저 보냅니다. 이어서 `lsp_tabs`·`lsp_spawns`를 비우고, 재연결 뒤 보이는 파일 탭이 `ensure_lsp`로 세션을 다시 만듭니다.
- 파일 탭 presentation에 `editor_presentation.options.diagnostics`와 `editor_diagnostic_colors`를 넣어 기존 UI 편집기 진단 표시 경로를 사용합니다.

### 1.3 실제로 연결된 범위와 아닌 범위

연결됨: `lsp_spawn` 채널 세션, `initialize`/`initialized`, 파일 탭 `didOpen`, 편집 시 `didChange`, 탭을 닫을 때 `didClose`, `publishDiagnostics` 수신과 편집기 marker 표시, 마지막 탭·LSP 채널 종료·브라우저 연결 종료 시 `lsp_stop`, 연결 끊김 정리와 재연결 시 재스폰.

연결되지 않음:

- **완성**: `textDocument/completion` 요청·응답·UI 없음.
- **정의 이동**: `textDocument/definition` 요청·응답·이동/peek UI 없음.
- **저장 동기화**: `textDocument/didSave` 없음.
- **기타 데스크톱 LSP 범위**: hover, signature help, code action, formatting, rename, semantic token, inlay hint, folding, document/workspace symbol, code lens, selection range 모두 없음.
- **capability 협상**: 빈 `capabilities`와 `initializationOptions` 없음. 서버별 root strategy·manifest 옵션·설치 감지도 사용하지 않고 프로젝트 root를 그대로 씁니다.

### 1.4 앱 `lsp*.rs` host 결합 분리

D4 사양의 "앱 `lsp*.rs`에서 host 결합 분리"는 **하지 못했습니다**. 앱 crate의 LSP 파일 약 40개(`lsp-process.rs`, `lsp-recovery.rs`, `lsp-diagnostics.rs`, `lsp-editor-*.rs`, `lsp_workspace*.rs`, `lsp-status.rs` 등)는 `AppServices`·tokio·프로세스·worker에 그대로 결합되어 있습니다. 이번 구현은 앱을 바꾸지 않고, 기존 `remote-lsp.rs` 허용 목록의 `lsp_spawn`·`lsp_send`·`lsp_stop` 명령 위에 remote-web 쪽 최소 LSP 클라이언트(`LspState`)를 둔 것입니다. 따라서 진단·문서 동기화 외 기능은 앱과 공유되지 않으며, 데스크톱과 같은 위젯·상태를 쓰는 구조가 아닙니다.

## 2. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection --locked` | **80 통과**, exit 0(이번 sub-pen 실행. D4 기준 75 + `tests/lsp-d4.rs` 5) |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry --locked` | exit 0(이번 sub-pen 실행) |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0(이번 sub-pen 실행) |
| `cargo fmt -- --check`(remote-web, browser-probe) | exit 0(이번 sub-pen 실행) |
| 앱 LSP 필터(LSP mock) | 앱 crate를 바꾸지 않아 실행하지 않음 |

`tests/lsp-d4.rs`가 고정하는 것:

1. `didOpen` version 1과 전체 본문, 같은 snapshot 재호출 시 무전송.
2. 편집 두 번에 `didChange` version 2·3, `contentChanges`가 range 없는 전체 본문.
3. `didClose`가 `{ textDocument: { uri } }`만 담고, 닫은 뒤 `change_document`가 무전송, 재열기 version 1.
4. `stop_session`이 `lsp_stop`을 `{ sessionId, root, owner: "remote" }`로 만들고 세션·desired를 지움.
5. `stop_calls`가 두 세션의 `lsp_stop`을 모으고 모두 지움.

브라우저 실기 항목은 5절입니다.

## 3. 원본 근거

| 동작 | 근거 |
| --- | --- |
| `lsp_spawn`·`lsp_send`·`lsp_stop` 명령과 채널 인자 | `src/shared/api/bindings.ts:406,419,445`, `native/taide-native-app/src/remote-lsp.rs:94-149` |
| 세션 스폰·초기화·재초기화 | `src/entities/lsp/lsp.ipc.ts:11-36`, `src/entities/lsp/lsp-session-registry.ts:30,269,341` |
| 문서별 `didChange` 구독 | `src/widgets/editor-pane/use-lsp-session.ts:138`, `src/entities/lsp/lsp-session-registry.ts:688-711` |
| `didOpen`·`didChange`·`didClose`·version | `src/shared/lib/lsp/client.ts:190-219`, `src/shared/lib/lsp/client.test.ts:380-424` |
| `publishDiagnostics` 처리 | `src/shared/lib/lsp/client.ts:126` |
| 앱 LSP 액션·프로세스 | `crates/taide-runtime/src/lsp_actions.rs:131-209`, `native/taide-native-app/src/lsp-process.rs`, `lsp-recovery.rs`, `lsp-diagnostics.rs` |

## 4. 원본과 다르게 둔 점

- `didChange`는 원본의 incremental range 대신 range 없는 전체 본문 한 건을 보냅니다. LSP 3.17 `contentChanges`는 range 생략 시 전체 교체로 정의되므로 유효하지만, 큰 파일에서는 원본보다 전송량이 큽니다.
- `didOpen` version을 문서 revision이 아니라 1로 시작합니다. 이후 `didChange`는 세션 안에서 1씩 증가합니다. 문서를 닫았다 다시 열면 version은 다시 1입니다.
- `lsp_stop`은 그 세션을 쓰는 마지막 탭이 닫힐 때만 보냅니다. 같은 서버 세션을 공유하는 다른 탭이 남아 있으면 보내지 않습니다.
- 브라우저 연결이 끊길 때 보내는 `lsp_stop`은 remote-wire outbox에 들어가 재연결 직후 전송됩니다. 그 뒤 `ensure_lsp`가 보이는 탭의 세션을 새로 만듭니다. 연결이 영구히 돌아오지 않으면 `lsp_stop`은 앱에 도달하지 않습니다.
- LSP 채널 `End`에서도 `lsp_stop`을 보냅니다. 이미 프로세스가 죽은 경우 앱은 `NotFound`를 반환할 수 있고 remote-web은 그 응답을 무시합니다.
- `didSave`와 완성·정의·hover 등 나머지 요청은 보내지 않습니다. 원본은 capability를 확인해 provider가 있을 때만 요청합니다.
- `lsp_spawn`은 앱에서 기존 세션을 재사용할 수 있습니다(`find_reusable_entry`). remote-web은 재사용 여부와 무관하게 매번 `initialize` id 1을 보냅니다. 이미 초기화된 세션을 재사용하면 두 번째 initialize가 서버에서 거절될 수 있습니다.
- root는 프로젝트 root 하나이며, 서버별 `rootStrategy`·`initializationOptions`·workspace folders를 쓰지 않습니다.
- 진단 URI가 `file://`인 파일 탭만 표시합니다. untitled·앱 파일·가상 문서는 `document_uri`가 `None`이라 진단·동기화가 없습니다.
- `MarkerSet`을 매 프레임 진단 목록에서 새로 만듭니다. 진단이 많은 파일에서 프레임마다 문자열 복제·정렬이 반복됩니다.

## 5. 브라우저 실기 항목

자동 검사는 컴파일과 host 스위트까지 확인했습니다. 아래는 "미확인(실기)"입니다.

1. Rust/TS 파일 탭을 열면 `lsp_spawn`→`initialize`→`initialized`→`didOpen`이 순서대로 서버에 도달하고 진단 marker가 표시되는지.
2. 편집하면 `didChange`가 version 2, 3…으로 도달하고 서버 진단이 새 내용 기준으로 갱신되는지.
3. 같은 파일을 두 탭에서 열고 편집할 때 `didChange`가 중복되지 않고, 한 탭만 닫으면 `didClose`가 나가지 않으며 마지막 탭을 닫을 때 `didClose`→`lsp_stop`이 나가는지.
4. 마지막 파일 탭을 닫으면 서버 프로세스가 정리되는지.
5. 연결이 끊겼다가 다시 붙으면 이전 세션 `lsp_stop`이 먼저 전달되고 새 채널·세션이 만들어져 진단이 다시 오는지.
6. 완성·정의 이동은 이번 범위에 없으므로 실기 대상이 아닙니다.

## 6. 테스트 부채·남은 작업

- D4 전용 자동 검사 중 남은 것: 스폰 인자 모양, initialize/initialized 순서, 채널 End/재연결 정리, 재사용 세션의 initialize 처리, 브라우저 탭 닫기→`lsp_stop` 배선. 이번 `tests/lsp-d4.rs`는 `LspState` 수준만 고정합니다.
- `didSave` 동기화와 저장 뒤 진단 갱신.
- 완성·정의 이동·hover 등 데스크톱 LSP UI 연결(사양 D4의 "데스크톱과 같은 범위").
- 앱 `lsp*.rs`의 host 결합 분리와 공용 LSP 클라이언트 crate/UI 모듈화. 현재는 remote-web 전용 최소 구현입니다.
- `lsp_restart`·재초기화·서버 감지/설치/root 해석 연결.
- 진단 `MarkerSet` 캐시(프레임마다 재생성 방지).
- 앱 LSP 필터(LSP mock) 검증은 앱 crate 변경이 생길 때 실행해야 합니다.
- clippy는 실행하지 않았습니다.
