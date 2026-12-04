# rw-editor D4 LSP 채널 세션

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D4 행. 기준 커밋 `2d1e48cf`(B2 병합) 뒤 D4 커밋 `9b30b6b1`.

## 1. 구현

### 1.1 세션·채널(`src/remote-domains/editor.rs`)

- `LspState`를 추가했습니다. 세션 키는 `<project>/<server>`이고 `project`·`server`·`root`·채널·`sessionId`·초기화 여부·연 문서·진단을 보관합니다.
- `lsp_server_for_language`가 언어 ID를 서버 ID로 매핑합니다: rust→`rustAnalyzer`, TS/TSX/JS/JSX→`vtsls`, python→`basedPyright`, markdown→`marksman`, json/jsonc→`vscodeJsonLanguageServer`, css/scss/less→`vscodeCssLanguageServer`, html→`vscodeHtmlLanguageServer`.
- `spawn_call`은 원본 `lspSpawn` 인자와 같은 `{ request: { projectId, serverId, root, owner }, onMessage }`를 만듭니다(`owner`는 `remote`). `onMessage`는 B2 `BrowserShell::open_channel`이 발급한 `__CHANNEL__:<id>` 인자입니다.
- `spawned`는 `lsp_spawn` 응답의 세션 ID 문자열을 저장하고 `initialize`(id 1, `processId: null`, `rootUri: file://<root>`, 빈 `capabilities`)를 보냅니다. `message`는 `initialize` 응답 뒤 `initialized` 알림을 보냅니다.
- `open_document`는 초기화가 끝난 뒤 `textDocument/didOpen`을 한 문서당 한 번 보냅니다. 본문은 전체 텍스트, `version`은 문서 revision, 언어 ID는 문서 metadata입니다. 대상은 `DocumentKey::File` 경로가 있는 문서뿐입니다.
- `message`는 `textDocument/publishDiagnostics`를 URI별로 보관합니다. `diagnostics`는 LSP의 UTF-16 line/character를 `taide_native_editor::lsp::position_to_byte`로 바이트 범위로 바꾸고 severity 1~4를 `Severity`로 매핑해 `MarkerSet`을 만듭니다.
- `desired_sessions`는 재연결 시 다시 열 세션 목록을 남기고, `detach_connections`는 연결이 끊기면 로컬 세션을 비웁니다. `reset_runtime`·`stop_calls`(`lsp_stop` 인자 생성)는 구현만 있고 remote-web에서 호출하지 않습니다.

### 1.2 편집기 배선(`src/browser-editor.rs`)

- `BrowserEditor`에 `lsp`, `lsp_keys`(탭→세션 키), `lsp_spawns`(호출 seq→세션 키)를 추가했습니다.
- 파일 탭을 그릴 때 파일 바인딩 뒤 `ensure_lsp`를 호출합니다. 언어에 맞는 서버가 없으면 아무 것도 하지 않고, 세션이 없으면 `open_channel`→`begin`→`lsp_spawn` 호출→응답 seq 등록을 합니다. 같은 탭이 다시 그려지면 `open_document`로 `didOpen`을 한 번만 보냅니다.
- `flush_lsp_channels`가 매 poll마다 채널을 drain해 JSON 메시지를 `LspState::message`로 넘기고 반환된 `initialized`/`lsp_send` 호출을 보냅니다. 채널 `End`는 탭→세션 매핑만 지웁니다.
- `lsp_spawn` 응답(세션 ID 문자열)을 받으면 `spawned`로 `initialize`를 보냅니다.
- 파일 탭 presentation에 `editor_presentation.options.diagnostics`와 `editor_diagnostic_colors`를 넣어 기존 UI 편집기 진단 표시 경로를 사용합니다.
- 재연결은 별도 `reconnect` 함수가 아니라 `BrowserEvent::Connected`에서 `desired_sessions`를 순회해 채널·스폰을 다시 만드는 경로입니다. `Disconnected`/`AuthenticationRequired`에서는 `detach_connections`와 탭 매핑을 지웁니다.

### 1.3 실제로 연결된 범위와 아닌 범위

연결됨: `lsp_spawn` 채널 세션, `initialize`/`initialized`, 파일 탭 `didOpen`, `publishDiagnostics` 수신과 편집기 marker 표시, 연결 끊김 정리와 재연결 시 재스폰.

연결되지 않음:

- **완성**: `textDocument/completion` 요청·응답·UI 없음.
- **정의 이동**: `textDocument/definition` 요청·응답·이동/peek UI 없음.
- **편집 동기화**: `textDocument/didChange`·`didSave`·`didClose` 없음. 그래서 진단은 최초 `didOpen` 시점 본문 기준이며, 사용자가 편집한 뒤에는 서버가 이전 내용을 기준으로 진단을 보냅니다.
- **기타 데스크톱 LSP 범위**: hover, signature help, code action, formatting, rename, semantic token, inlay hint, folding, document/workspace symbol, code lens, selection range 모두 없음.
- **서버 수명**: `lsp_stop`/`lsp_restart`/`lsp_confirm_reinitialize`/`lsp_detect_servers`/`lsp_resolve_root` 미사용. 탭을 닫거나 연결이 끊겨도 서버 프로세스는 앱의 기존 정책에 맡깁니다.
- **capability 협상**: 빈 `capabilities`와 `initializationOptions` 없음. 서버별 root strategy·manifest 옵션·설치 감지도 사용하지 않고 프로젝트 root를 그대로 씁니다.

### 1.4 앱 `lsp*.rs` host 결합 분리

D4 사양의 "앱 `lsp*.rs`에서 host 결합 분리"는 **하지 못했습니다**. 앱 crate의 LSP 파일 약 40개(`lsp-process.rs`, `lsp-recovery.rs`, `lsp-diagnostics.rs`, `lsp-editor-*.rs`, `lsp_workspace*.rs`, `lsp-status.rs` 등)는 `AppServices`·tokio·프로세스·worker에 그대로 결합되어 있습니다. 이번 구현은 앱을 바꾸지 않고, 기존 `remote-lsp.rs` 허용 목록의 `lsp_spawn`·`lsp_send` 명령 위에 remote-web 쪽 최소 LSP 클라이언트(`LspState`)를 새로 둔 것입니다. 따라서 진단 외 기능은 앱과 공유되지 않으며, 데스크톱과 같은 위젯·상태를 쓰는 구조가 아닙니다.

## 2. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection` | **75 통과**(메인 pen 확인. D4 직전 70) |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry --locked` | exit 0(메인 pen 확인) |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0(메인 pen 확인) |
| `cargo fmt -- --check` | exit 0(메인 pen 확인) |
| 앱 LSP 필터(LSP mock) | 앱 crate를 바꾸지 않아 실행하지 않음 |

D4 커밋 `9b30b6b1`은 `browser-editor.rs`·`remote-domains/editor.rs` 두 소스만 바꿉니다. 이 worktree에서 D4 전용 테스트 파일이나 LSP 테스트 함수는 확인되지 않았습니다. 위 75는 메인 pen이 실행한 값이며, 5건 증가분의 구성은 이 커밋의 테스트 코드로 확인할 수 없습니다. D4 동작을 직접 고정하는 자동 검사는 없는 상태로 봅니다(6절).

## 3. 원본 근거

| 동작 | 근거 |
| --- | --- |
| `lsp_spawn`·`lsp_send` 명령과 채널 인자 | `src/shared/api/bindings.ts:406,419`, `native/taide-native-app/src/remote-lsp.rs:94-139` |
| 세션 스폰·초기화·재초기화 | `src/entities/lsp/lsp.ipc.ts:11-36`, `src/entities/lsp/lsp-session-registry.ts:30,269,341` |
| 문서별 `didChange` 구독 | `src/widgets/editor-pane/use-lsp-session.ts:138`, `src/entities/lsp/lsp-session-registry.ts:688-711` |
| capability별 완성·정의 사용 | `src/shared/lib/lsp/client.ts:50,52` |
| `publishDiagnostics`·`didChange` 처리 | `src/shared/lib/lsp/client.ts:126,208-213` |
| 앱 LSP 액션·프로세스 | `crates/taide-runtime/src/lsp_actions.rs:131-171`, `native/taide-native-app/src/lsp-process.rs`, `lsp-recovery.rs`, `lsp-diagnostics.rs` |

## 4. 원본과 다르게 둔 점

- 진단만 연결하고 완성·정의·hover 등 나머지 요청은 보내지 않습니다. 원본은 capability를 확인해 completion/definition provider가 있을 때만 요청합니다.
- `didChange`가 없어 원본처럼 편집 내용을 서버에 동기화하지 않습니다. 진단이 편집 뒤 갱신되지 않습니다.
- `lsp_spawn`은 앱에서 기존 세션을 재사용할 수 있습니다(`find_reusable_entry`). remote-web은 재사용 여부와 무관하게 매번 `initialize` id 1을 보냅니다. 이미 초기화된 세션을 재사용하면 두 번째 initialize가 서버에서 거절될 수 있습니다.
- 연결이 끊겨도 `lsp_stop`을 보내지 않습니다. `owner=remote` 구독자와 프로세스 정리는 앱의 기존 세션 수명 정책에 의존합니다.
- root는 프로젝트 root 하나이며, 서버별 `rootStrategy`·`initializationOptions`·workspace folders를 쓰지 않습니다.
- 진단 URI가 `file://`인 파일 탭만 표시합니다. untitled·앱 파일·가상 문서는 `document_uri`가 `None`이라 진단이 없습니다.
- `MarkerSet`을 매 프레임 진단 목록에서 새로 만듭니다. 진단이 많은 파일에서 프레임마다 문자열 복제·정렬이 반복됩니다.

## 5. 브라우저 실기 항목

자동 검사는 컴파일과 기존 스위트까지만 확인했습니다. 아래는 "미확인(실기)"입니다.

1. Rust/TS 파일 탭을 열면 `lsp_spawn`→`initialize`→`initialized`→`didOpen`이 순서대로 서버에 도달하고 진단 marker가 표시되는지.
2. 서버가 진단을 보낸 뒤 편집하면 진단이 갱신되는지(현재 구현은 `didChange`가 없어 갱신되지 않을 것으로 예상).
3. 연결이 끊겼다가 다시 붙으면 채널·세션이 재생성되고 진단이 다시 오는지.
4. 같은 프로젝트에서 두 탭이 같은 서버 세션을 공유할 때 `initialize` 중복·진단 URI 분리가 깨지지 않는지.
5. 탭을 닫거나 프로젝트를 닫은 뒤 서버 프로세스가 남지 않는지(현재 `lsp_stop` 미호출).
6. 완성·정의 이동은 이번 범위에 없으므로 실기 대상이 아닙니다.

## 6. 테스트 부채·남은 작업

- D4 전용 자동 검사: 스폰 인자 모양, initialize/initialized 순서, didOpen 중복 억제, publishDiagnostics→MarkerSet 변환, 채널 End/재연결 정리, 재사용 세션의 initialize 처리.
- `didChange`/`didClose` 동기화와 진단 버전 관리.
- 완성·정의 이동·hover 등 데스크톱 LSP UI 연결(사양 D4의 "데스크톱과 같은 범위").
- 앱 `lsp*.rs`의 host 결합 분리와 공용 LSP 클라이언트 crate/UI 모듈화. 현재는 remote-web 전용 최소 구현입니다.
- `lsp_stop`·`lsp_restart`·재초기화·서버 감지/설치/root 해석 연결.
- 진단 `MarkerSet` 캐시(프레임마다 재생성 방지).
- 앱 LSP 필터(LSP mock) 검증은 앱 crate 변경이 생길 때 실행해야 합니다.
- clippy는 실행하지 않았습니다.
