# 기능 — LSP

> **읽는 법(2026-12-22)**: 이 문서는 동작 명세이고 지금의 native 앱이 같은 동작을 재현합니다. 본문에 나오는 `.ts`·`.tsx`·`.css` 파일,
> `src-tauri`·`domain/` 경로, Monaco·xterm·React·IPC 커맨드·원격 dispatch 이야기는 v0.3.0 까지의 앱이 그 동작을 구현한 방법이며,
> 코드는 원격 브랜치 `old-taide` 에 있습니다(`git show origin/old-taide:<경로>`).
> 지금의 구현: `crates/taide-lsp`, `crates/taide-runtime/src/lsp_install_actions.rs`, `crates/taide-runtime/src/native_lsp_actions.rs`, `native/taide-native-app/src/lsp.rs`, `native/taide-native-app/src/lsp_workspace.rs`, `native/taide-native-app/src/editor-typescript.rs`.
> 동작별 구현 상태와 원본과 다른 점은 `docs/quality-assurance/2026-10-09-native-function-matrix.md` 의 editor·settings 영역에 있습니다.

> FR-E. 서버 수명주기(Rust)·에디터 연결(view)·언어별 설정. 결정 근거: ADR-0007,
> `docs/research/lsp-servers.md`(서버별 capabilities·함정 표가 구현 체크리스트),
> `docs/research/monaco.md` §10(transport 구현 예시).

## 1. Rust — lsp 도메인

- **세션**: `LspSession { spec, folders, child, stdin, readerTask, channel, status }`.
  세션 키 = (서버 id × 폴더 집합) — vtsls·basedpyright·marksman 은 프로젝트 추가 시
  `workspace/didChangeWorkspaceFolders` 로 기존 세션에 폴더를 붙이고,
  rust-analyzer(TS7 옵션 포함)는 워크스페이스 루트당 새 세션(ADR-0007).
- **폴더 URI 표기**(d-50 S5, 감사 §4-A-7): `workspace/didChangeWorkspaceFolders` 의 `uri` 는
  프론트가 `initialize` 에서 쓰는 `monaco.Uri.file(root).toString()` 과 **바이트 단위로 같은 표기**
  여야 한다(`domain::lsp::service::workspace_folder_uri`). 서버는 폴더 집합을 URI 문자열로 식별하므로
  한쪽만 퍼센트 인코딩하면 공백·한글 루트가 서로 다른 폴더로 취급돼 추가는 중복 인덱싱되고 제거는
  먹히지 않는다.
- **프레이밍**: `Content-Length` 헤더 파싱/작성은 Rust 만 담당. view 와는 파싱된 JSON 객체를
  Channel(세션당 1개)로 주고받는다. `Content-Type` 헤더는 필수 파싱하지 않음(research 함정).
  `Content-Length` 가 없는 헤더 블록(서버가 stdout 에 흘린 패닉·로그 등 비프로토콜 잡음)은 **그 블록만
  버리고 다음 프레임을 계속 찾는다**(d-50 S5, 감사 §4-A-11 — 이전에는 버퍼 앞에 남아 세션이 영구
  무응답이 됐다).
- **supervisor**: 프로세스 비정상 종료 시 백오프 재기동(연속 3회 실패 시 중지 + UI 알림).
  vtsls OOM 대비 `typescript.tsserver.maxTsServerMemory` 설정 노출.
- **루트 탐지**:
  - JS/TS: `package.json`/`tsconfig.json` 상향 탐색. `deno.json(c)`/`deno.lock` 이 더 가까우면 미기동
    (Deno 프로젝트 오탑재 방지 — research 함정).
  - Rust: `cargo metadata --no-deps` 의 `workspace_root`(가까운 Cargo.toml 사용 금지 —
    멤버 크레이트마다 서버가 뜨는 사고). 의존성 소스(`~/.cargo/registry` 등)로 점프한 파일은
    기존 세션에 붙인다.
  - Python: `pyproject.toml`/`.venv` 탐지 + 인터프리터(`python.pythonPath`) 자동 감지(venv 우선).
  - Markdown: 프로젝트 루트. `.git`/`.marksman.toml` 부재 시 크로스파일 기능 없음 안내(빈
    `.marksman.toml` 생성 제안).
- **서버 실행 감지**(ADR-0007 배포 전략): 프로젝트 로컬(`node_modules/.bin`, `.venv/bin`) →
  PATH/rustup(`rust-analyzer` 는 인자 없이 stdio — `--stdio` 플래그 없음) → TAIDE 관리 디렉토리 →
  다운로드 제안. 감지 결과·버전은 설정 UI 에 표시.
- **프로세스 실행 소유권**: `taide-lsp::process`가 관리 설치 경로·실행 파일·인자 템플릿을 해석하고
  `taide-infra::lsp_proc`를 통해 자식 프로세스를 기동한다. 같은 crate가 `shutdown` 요청·`exit` 알림의
  유한 대기와 최종 kill도 수행한다. `domain::lsp::commands`는 Tauri 저장소의 세션 epoch 확인,
  메시지 구독 전송과 종료 시 mutation guard·상태 이벤트를 연결한다.
- **관측성 로그**(d-64 R1): 그전까지 Rust LSP 경로의 로그 문은 툴체인 취소 warn 하나뿐이라 앱 로그
  (`~/Library/Logs/net.gumyo.taide/TAIDE.log`)에 `lsp` 줄이 0개였고, "감지 실패 / spawn 실패 /
  크래시" 중 무엇이었는지 사후 확정이 불가능했다(d-64 계약 §0.1). 지금 남기는 것:
  - `lsp_detect_servers`: 서버마다 `lsp detect: {id} available={bool} path={Option<경로>}`(info),
    탐색에 쓴 PATH 는 호출당 1회(debug).
  - `taide-lsp::process`: 실행파일 해석 실패 `lsp {id}: executable not found (bin=…, root=…)`(warn —
    에러 반환은 종전 그대로), 성공 `lsp {id}: spawn {resolved} {args:?} cwd={root} pid={pid}`(info).
  - `handle_process_exit`: `lsp_stop` 이 세운 `stopping` 경로는 `lsp {id}: stopped (code=…)`(info),
    그 외(크래시)는 `lsp {id}: exited code=… restarts=… stderr_tail=…`(warn).
  - `infra::lsp_proc::spawn` 이 stderr 를 `Stdio::piped()` 로 받아 **최신
    `LSP_STDERR_TAIL_BYTES`(4 KiB)만** 링으로 보관하고(`LspProcHandle::stderr_tail()`), 종료 콜백에
    그 tail 을 인자로 실어 보낸다 — 핸들이 세션(`SessionEntry::proc`)에 설치되기 **전에** 죽는
    프로세스도 사유가 남게 하기 위함이다. tail 은 노출 전 마스킹(§2).
  - `lib.rs`: `fix_path_env` 성공 시 `PATH 환경변수 보정 완료: {n} 항목`(info, `n` 은 보정된 PATH 의
    항목 수), 실패 warn 은 종전 유지.
- **initialize 정본** (서버별 — research §1~5 의 JSON 예시를 그대로 사용):
  - 공통: `clientInfo: { name: "TAIDE" }`, `workspaceFolders`, **`general.positionEncoding` 협상**
    (`["utf-16"]` 기본 — Rust 쪽 UTF-8 인덱스와의 변환 유틸을 한 곳에 둔다).
  - vtsls: 설정은 `workspace/didChangeConfiguration` + `workspace/configuration` 응답으로
    (`typescript.*`/`vtsls.*`), inlay hints·fuzzy match 옵션 포함.
  - rust-analyzer: **설정 전부 `initializationOptions`**(prefix 제거 트리). `rust-src` 미설치 감지 안내.
    `experimental.serverStatusNotification` 로 인덱싱 상태 표시.
  - basedpyright: `typeCheckingMode: "standard"` 기본·`diagnosticMode: "openFilesOnly"`,
    프로젝트에 `pyrightconfig.json`/`pyproject.toml` 설정이 있으면 미덮어씀. `ruff server` 병행 세션.
  - marksman: initializationOptions 없음.

## 2. IPC

- mutation: `lsp_spawn(request: { project_id, server_id, root, owner }, on_message: Channel) → sessionId`,
  `lsp_send(sessionId, message)`, `lsp_stop(sessionId)`, `lsp_restart(sessionId)`,
  `lsp_confirm_reinitialize` / `lsp_report_reinitialize_failure`(자동 재핸드셰이크 확정 — §5),
  `lsp_install(serverId)` / `lsp_install_cancel(serverId)`(서버 다운로드·설치)
- query: `lsp_sessions(projectId)` (상태·서버 버전·감지 경로), `lsp_detect_servers`,
  `lsp_resolve_root`
- Channel: 세션당 1개 — 서버→클라 JSON-RPC 메시지 스트림. 세션은 owner(창 라벨) 단위로도
  스코프된다(멀티윈도우 격리).
- event: `lsp:session-status-changed` (starting/running/crashed/stopped — UI 상태 표시용),
  `lsp:install-progress` (설치 진행 — 설정 화면 LSP 섹션이 소비)
- 서버 자동 감지·설치 파이프라인: `lsp_detect_servers` → 설정 UI(`settings-lsp-section.tsx`)에서
  설치 → `infra/lsp_install.rs` 가 다운로드·해제 → `{data_dir}/lsp/<serverId>/<version>/` 에 보관.
- **툴체인 설치 실패 문구는 노출 전에 마스킹된다**(d-57 §1.D): 캡처한 출력 tail 이
  `infra::redact::mask_known_secrets` 를 거친 뒤에야 `lsp:install-progress` 의 message(그대로 OS
  알림 본문이 된다 — `native-notification-provider.tsx`)와 반환 `AppError` 에 같이 실린다. 패키지
  매니저 설치기는 실패 tail 에 레지스트리 자격증명(`_authToken=…`)을 그대로 뱉는 일이 흔하고, 그
  문자열은 디스크 로그에도 남는다. 실패 원인 문구·경로·종료 코드는 보존된다.
- **언어 서버 stderr tail 도 같은 마스킹을 거친다**(d-64 R1): 종료 로그에 싣기 전에
  `domain::lsp::commands::masked_stderr_tail` 이 `infra::redact::mask_known_secrets` 를 적용하고
  줄바꿈을 `STDERR_TAIL_LOG_SEPARATOR`(` / `)로 합친다(한 종료 = 로그 한 줄이라야 grep 이 된다).
  래퍼(`npx`·`node_modules/.bin` shim·venv 활성화)를 거쳐 뜨는 서버는 실패 stderr 에 레지스트리
  자격증명을 그대로 뱉을 수 있고, 그 문자열은 회전 디스크 로그에 남는다.
- **툴체인 프로세스 그룹 종료 가드**(d-57 §1.E): 취소 시 보내는 `kill -TERM -<pgid>` 는 pgid 가 2
  미만(`MIN_SIGNALABLE_PGID`)이면 no-op + `log::warn!` 이고, 호출부는 시그널 직전 `child.try_wait()`
  로 생존을 확인한다 — pid 0/1 이면 TAIDE 자신의 프로세스 그룹까지 향하는 시그널이었다.

## 3. view — 클라이언트 (Wave A 로 갱신 — `docs/acknowledge/2026-08-14-wave-a-lsp-intelligence-contract.md`)

자체 경량 클라이언트(경로 C) 기준 명세:

- `shared/lib/lsp/client.ts`: 요청 id 관리·capabilities 협상·서버 capabilities 보관·
  didOpen/didChange(incremental)/didClose/**didSave**(저장 성공 시 실전송) 동기화(대형 파일 모드
  파일은 제외 — `editor.md` §3). `handleMessage` 는 응답·알림뿐 아니라 **서버→클라 요청**도
  라우팅한다(`isJsonRpcRequest` 분기 → `server-request-handler-registry.ts` 조회 → 결과/에러를
  JSON-RPC 로 응답, 미등록 메서드는 `-32601 MethodNotFound`).
- `shared/lib/lsp/initialize-params.ts` 의
  `buildInitializeParams` 가 initialize SSOT — LSP 3.17 고정, codeAction/codeLens/foldingRange/
  implementation/typeDefinition/declaration/workspace.applyEdit·executeCommand·workspaceEdit
  (documentChanges+resourceOperations)·codeLens.refreshSupport 를 전 선언. 매니페스트의
  `LspServerDetection.initializationOptions` 를 그대로 `initialize` 파라미터에 실어 보낸다.
- 서버→클라 요청 핸들러(`server-request-handler-registry.ts`, 앱 전역·세션 비종속):
  `workspace/configuration`(null 채움 배열 — 서버별 매핑은 backlog), `client/registerCapability`
  (빈 결과), `window/workDoneProgress/create`(빈 결과), `workspace/codeLens/refresh`·
  `workspace/inlayHint/refresh`(구독자 발화 — **앱 전역 리스너**라 한 세션의 refresh 가 동일
  언어의 다른 세션 구독자도 함께 깨움, 과다 재요청만 유발). `workspace/applyEdit` 는
  `workspace-edit-apply-handler.ts` 가 별도 등록(부트스트랩, 아래).
- 어댑터(기능별 1파일, `shared/lib/lsp/adapters/`, Monaco provider 등록):
  completion(+resolve, snippet), hover, signatureHelp, definition, implementation, typeDefinition,
  declaration(4종은 `definition.ts` 의 `createLocationRequestAdapter` 팩토리 공용 — capability
  술어·LSP 메서드·monaco 등록 함수만 주입), references, documentHighlight, documentSymbol,
  rename(+prepare, WorkspaceEdit 적용기로 통일 — 미열린 파일 rename 가능), formatting
  (document/**range**(Wave F 로 실배선 — 이전엔 capability 게이트만 있고 등록 호출자가 없는 dead
  entry 였다)/**onTypeFormatting**(Wave F 신설)), **codeAction**(+resolve, on-save 겸용),
  **codeLens**(+resolve, `editorCodeLensEnabled` 설정 게이트), **semanticTokens**(Wave F 신설,
  full+delta 재인코딩 — `editor.md` §8), inlayHints, foldingRange(0-based↔1-based 변환,
  `FOLDING_RANGE_CLIENT_LIMIT`=5000 클라 측 절삭), selectionRange. documentLink 는 2차 잔존.
  `LANGUAGE_ADAPTER_REGISTRARS` 배열에 표준 3-인자(`monaco, client, languageId`) 어댑터가 모두
  등록되고, `serverId` 가 추가로 필요한 diagnostics·codeAction 과 `isCodeLensEnabled`/
  `isSemanticHighlightingEnabled` 게터가 필요한 codeLens·semanticTokens 는 `ensureLanguageRegistered`
  가 별도로 호출한다.
- **WorkspaceEdit 적용기**(`workspace-edit-applier.ts`): `changes`/`documentChanges`
  (TextDocumentEdit·CreateFile·RenameFile·DeleteFile)를 배열 순서대로 적용. 열린 모델은
  `pushEditOperations`, 미열린 파일은 file IPC 로 읽기→치환→저장. monaco 표준
  `StandaloneBulkEditService` 를 우회한다(텍스트 편집 외·미열린 모델에 throw 하는 한계 회피).
  Code Action 의 `resolveCodeAction` 훅과 rename 어댑터가 이 적용기를 공유한다.
- **Code Actions on Save**(`editor-pane.tsx` `handleSave`): 설정 `fixAllOnSave`/`organizeImportsOnSave`
  (boolean, 기본 false) 가 켜져 있으면 명시적 저장(⌘S, autoSave 제외)에서 `source.fixAll` →
  `source.organizeImports` 순으로 kind 별 요청 후 적용, 이어서 formatOnSave, 저장, `didSave` 전송.
  `CODE_ACTIONS_ON_SAVE_TIMEOUT_MS`(5초) 상한 — 초과 시 대기만 중단하고 `editor.codeActionsOnSaveSkipped`
  토스트.
- **command 중계**(`command-relay.ts`): 세션이 뜰 때 `executeCommandProvider.commands` 를
  `registerSessionExecuteCommands` 로 monaco 전역 커맨드로 일괄 등록(세션 dispose 시 해제) —
  실행 시 `workspace/executeCommand` 로 서버에 중계하며 그 요청 promise 를 그대로 반환한다(fire-and-forget
  금지 — on-save 의 "edit 적용 성공 후에만 command 실행" 순서가 이 await 에 의존한다). 클라이언트 전용
  네비게이션 커맨드(`editor.action.showReferences`/`rust-analyzer.showReferences`/
  `rust-analyzer.gotoLocation`)는 앱 부트스트랩(`app/bootstrap-lsp.ts`)에서 1회
  `registerLspClientNavigationCommands` 로 등록 — CodeLens 클릭이 이 두 계열을 소비한다. rust-analyzer
  는 `experimental.commands.commands` 에 그 2종을 선언하지 않으면 HasImpls/HasReferences/run/debug
  CodeLens 를 아예 생성하지 않으므로(자체 클라 커맨드 광고 여부로 렌즈 생성을 게이트) `initialize` 의
  `capabilities.experimental` 에 이 선언이 필수다. 다인자 커맨드 실행에는 공개 monaco.d.ts API 가 없어
  `ICommandService` 를 딥 임포트한다 — 근거는
  `docs/acknowledge/2026-08-14-monaco-command-service-deep-import.md`.
- **cross-file 오프너**(`shared/lib/bridge/editor-opener-bridge.ts`): `monaco.editor.registerEditorOpener`
  를 부트스트랩에서 1회 등록. 같은 모델 이동은 monaco 기본 처리에 위임(false 반환), untitled 는
  이미 열린 에디터로 직접 reveal, file scheme 은 `requestOpenFileFromEditor` 로 pub/sub emit —
  `widgets/editor-area/editor-area.tsx` 가 구독해 `openFileTab({ preview: true, reveal: { line, column } })` 실행
  (d-66 이전에는 `requestReveal` 선호출 + `openTab` 2단계였다 — `editor.md` §3.1). 이
  오프너 없이는 F12/⌘F12 cross-file·Peek·F8(파일 간) 이동이 무음 실패한다.
- **Peek 미리보기 모델 선생성**(`peek-model-preload.ts`): definition 계열·references 어댑터가
  위치 반환 직전 대상 파일의 monaco 모델을 `PEEK_MODEL_PRELOAD_LIMIT`(8, distinct 상한)까지
  선생성(file IPC 읽기, `normal` tier 만 대상, 미부착 시 지연 dispose). `entities/editor/
  model-registry.ts` 의 `getOrCreateModel` 이 이렇게 선생성된 orphan 모델을 나중에 실제 탭이
  열릴 때 등록소로 흡수한다(중복 생성 예외 방지).
- **CancellationToken**: 전 어댑터가 요청 완료 후 토큰을 확인해 취소된 응답을 폐기한다. 서버로의
  실제 중단 신호(`$/cancelRequest`)는 없음 — 클라이언트 측 "결과 폐기" 수준(client.ts 에 취소
  전달 경로 추가는 backlog).
- 진단: pull 지원 서버는 `textDocument/diagnostic` 폴링(변경 debounce), push 전용은
  `publishDiagnostics` 수신 → `monaco.editor.setModelMarkers`. **이중 소비 금지**(서버별 정책 고정).
  원본(`code`/`data`/`source`)은 `diagnostics.ts` 의 사이드 맵(`${owner}::${uri}` 키)에 별도
  보관되어 codeAction 의 `context.diagnostics` 가 손실 없이 참조한다.
- 서버 capabilities 에 없는 기능은 어댑터 미등록(research 의 capabilities 비교표가 기준 —
  예: marksman 은 inlay hints·formatting 없음, basedpyright 는 folding 없음 등).
- executeCommand: basedpyright `basedpyright.organizeimports` 처럼 **광고되지 않는 private 커맨드**가
  있으므로 화이트리스트 검증으로 차단하지 않는다.

## 4. 에디터 연동 규칙

- **TS/JS: LSP 세션이 붙은 언어는 그 세션 동안 내장 ts 언어 서비스를 정지시킨다**(d-64 F2). 이
  항목은 그전까지 **미구현을 구현된 것처럼** 적고 있었다 — `setModeConfiguration` 호출은 저장소
  어디에도 없었다(d-64 계약 §0.1-6). 실구현:
  - 모듈 `src/shared/lib/monaco/builtin-typescript-mode.ts` 의
    `suspendBuiltinTypeScriptMode(languageId, monaco.typescript)` → `release`. 언어 id → 언어 서비스
    매핑은 `typescript`/`typescriptreact` → `typescriptDefaults`, `javascript`/`javascriptreact` →
    `javascriptDefaults`, 그 외 언어는 no-op(내장 서비스가 없다).
  - refcount 는 **언어 id 가 아니라 defaults 객체 단위**다(`typescript` 와 `typescriptreact` 가 한
    서비스를 공유하므로). 0→1 에서 현재 `modeConfiguration`·`getDiagnosticsOptions()` 를 스냅샷하고
    `setModeConfiguration`(전 기능 `false`)·`setDiagnosticsOptions`(semantic·syntax·suggestion 전부
    off)를 걸며, 1→0 에서만 스냅샷을 되돌린다. 반환된 release 는 멱등이라 이중 `dispose()` 가 다른
    소유자의 카운트를 깎지 않는다.
  - 호출 지점은 `entities/lsp/lsp-session-registry.ts::ensureLanguageRegistered` 의 `disposables`
    배열(`{ dispose: suspendBuiltinTypeScriptMode(languageId, monaco.typescript) }`) —
    `disposeSession` 이 언어별 disposables 를 전부 dispose 하므로 복원은 세션 종료에 자동으로
    따라온다. `serverId` 와 무관한 **언어 기준** 게이팅이다.
  - **실효는 진단 쪽이 낸다**(monaco-editor 0.56 실측 — 모듈 JSDoc 에 근거 경로 기재):
    `setDiagnosticsOptions` 는 `DiagnosticsAdapter` 가 `onDidChange` 로 받아 즉시 마커를 지우지만,
    `setModeConfiguration` 은 이 버전에서 이미 등록된 provider 를 소급 해제하지 않는다. 그래도
    거는 이유는 "내장 기능 off" 의 API 계약이고, 이후 셋업되는 모드가 아무것도 등록하지 않게
    하기 때문이다.
- LSP 실패·미설치 시에는 내장 worker 가 폴백이며, 그 폴백은 **구문 검사 전용**이다(d-64 F1 —
  `editor.md` §12). 프로젝트 컨텍스트(tsconfig·node_modules)가 없는 worker 의 semantic 진단은
  사실상 전부 오탐(TS2792/2307/2580/2304)이라 끈다.
- 파일 열기 → 해당 언어 세션 lazy 기동(프로젝트 capability attach 시점이 아니라 첫 didOpen 시점).
- 파일 rename: marksman 은 didRename 미지원 → didClose(구)+didOpen(신) 전송(research 함정).
- 상태 표시: 상태바(또는 탭 영역)에 서버 상태·인덱싱 진행 표시. 크래시 시 재시작 버튼.
- **documentSymbol 소비처는 편집에 따라 재요청한다**(d-51 F6 · 감사 §4-B B12).
  `loadDocumentSymbolsForPath`(`shared/lib/lsp/document-symbol-session-waiters.ts`)에
  `subscribeContentChange` 를 넘기면 모델 콘텐츠 변경을
  `DOCUMENT_SYMBOL_REFRESH_DEBOUNCE_MS`(400ms, trailing-only)로 합쳐 한 번만 다시 요청한다 —
  심볼 트리는 요청 시점 버퍼의 스냅샷이고 아웃라인/브레드크럼 이펙트는 경로·언어·서버가 바뀔 때만
  다시 도므로, 한 글자만 고쳐도 두 화면이 **탭이 열려 있는 내내** 옛 구조를 가리켰다. 구독은
  `entities/editor/model-registry.ts` 의 `subscribeModelContentChange`(모델 생성 전·재생성까지 추종)
  로 만든다. `use-lsp-session.ts` 가 같은 이벤트에서 `didChange` 를 동기 전송하므로 재요청 시점의
  서버는 이미 새 텍스트를 갖고 있다. 팔레트의 심볼 로더는 열릴 때 1회 조회라 대상이 아니다.

### 4.1 아웃라인 패널 (2026-09-04, 사용성 배치 4 ③ C.2-7)

- 소비 경로: `widgets/outline-panel/outline-panel-container.tsx` 가 위 `loadDocumentSymbolsForPath`
  로 심볼 스냅샷을 받아 `features/outline/outline-panel.tsx` 에 내린다.
- **평탄화 → 가상화**: `features/outline/outline-rows.ts` 의 `buildOutlineRows(symbols, collapsedIds)`
  가 심볼 트리를 깊이 우선 평탄 배열(`{ id, symbol, depth, hasChildren, collapsed }`)로 바꾸고,
  패널이 `@tanstack/react-virtual` 로 뷰포트 안 행만 마운트한다(행 20px 고정 —
  `OUTLINE_ROW_HEIGHT_PX`). 이전에는 `outline-symbol-row.tsx` 가 자식을 재귀 렌더해 **접기 없이
  전체 트리**를 그렸고, 편집 400ms 후 심볼 재요청마다 통째로 다시 그렸다(조사 3a M2).
- **접기**: 행 id 는 이름이 아니라 트리 위치(`/0/2/1`)다 — 같은 이름·같은 kind 의 형제 오버로드가
  정상적으로 존재하므로 이름 기반 id 는 둘을 함께 접는다. 접힘 상태는 패널 컴포넌트 state 이고,
  컨테이너가 `key={activePath}` 로 파일이 바뀔 때 초기화한다(다른 파일의 접힘·선택이 따라오지
  않게).
- **키보드**: 포커스는 행이 아니라 `role='tree'` 컨테이너가 갖는다(파일트리와 같은 로빙 모델).
  ↑↓ 선택 이동(+`scrollToIndex`), →/← 펼치기·접기(접을 것이 없으면 부모로), Enter 는 심볼로
  이동. 가상화로 뷰포트 밖 행이 DOM 에서 사라지므로 행마다 tab stop 을 두는 이전 방식은 성립하지
  않는다. chevron 클릭은 같은 접기를 하는 포인터 보조 수단이라 접근성 트리에서는 감춘다.
- 스크롤 뷰포트는 패널이 직접 소유한다(`ScrollContainer` 중첩 대신 검색 결과 목록과 같은 형태) —
  가상화기가 측정할 스크롤 요소가 필요하고, `ScrollContainer` 의 MutationObserver 가 비가상화
  목록에서 행 수만큼 ResizeObserver 대상을 만들던 비용(조사 3a L3)도 함께 사라진다.

## 5. 수명주기 · 누수 방지

- 세션 소유는 Rust. 프로젝트 close(capability detach) 시: 공유 세션이면
  `didChangeWorkspaceFolders(removed)`, 마지막 폴더면 `shutdown`→`exit`→프로세스 종료 확인(타임아웃
  후 kill). reader task 는 CancellationToken 으로 중단.
- `lsp_stop`/`lsp_restart` 는 전역 뮤테이션 락(`AppState::begin_mutation`)을 동기 북키핑에만 쥐고,
  `taide-lsp::process::shutdown_process`의 종료 시퀀스(`shutdown`→(폴링 대기)→`exit`→(폴링 대기)→kill,
  각 단계 상한 `LSP_SHUTDOWN_TIMEOUT_MS`)는 가드를 놓은 뒤 실행한다 — 그렇지 않으면 종료 대기 동안 `layout_*`·`file_save`·`lsp_spawn` 등
  거의 모든 뮤테이션 커맨드가 같은 락 뒤에 줄을 선다(`docs/bug/2026-08-18-lsp-stop-global-lock.md`).
  `lsp_stop` 은 가드 안에서 `LspStore` 에서 엔트리를 먼저 제거해 비가드 구간의 재사용을 차단하고,
  `lsp_restart` 는 `session_id` 를 재사용해야 해서 엔트리를 남기는 대신 `find_reusable_entry` 가
  `stopping` 플래그를 확인해 재시작 중인 엔트리를 재사용 후보에서 제외한다.
- **view 클라이언트의 세션 dispose 는 즉시가 아니라 유예된다**(`LSP_SESSION_DISPOSE_GRACE_MS`,
  기본 5초 — `lsp-session-registry.ts`). `refCount` 가 0 이 되어도 곧바로 dispose 하지 않고
  타이머를 걸어, 그 안에 같은 프로젝트/언어의 다른 파일로 세션을 재획득하면 타이머를 취소하고
  기존 세션(Channel 콜백·Monaco provider disposable 포함)을 그대로 재사용한다 — 파일 탐색기
  브라우징·⌘P 연속 열기처럼 짧은 간격의 파일 전환에서 재스폰·재인덱싱이 사라진다. 유예 중에도
  프로젝트를 명시적으로 닫거나(`events.projectClosed`) 앱이 종료(`kill_all`·hot-exit)되면 유예를
  기다리지 않고 즉시 dispose 한다 — 프로젝트 닫기 쪽은 그 프로젝트의 세션을 `refCount`/타이머
  상태와 무관하게 강제로 dispose 한다(해당 이벤트가 팬 언마운트보다 먼저 동기 도착하므로).
- view reload: Rust 세션은 유지 — view 는 `lsp_sessions` 재조회 후 새 Channel 로 재연결
  (재연결 시 열린 문서 didOpen 재전송).
- **예기치 못한 프로세스 종료(크래시) 시 자동 재시작**: `domain::lsp::commands::handle_process_exit`
  가 `lsp_stop` 이 걸어둔 `stopping` 플래그가 없는 종료(=크래시)를 감지하면 `RESTART_BACKOFF_LIMIT`
  회까지 백오프하며 재기동을 시도한다. 한도·지연·30초 건강 판정과 현재 프로세스 동일성 확인은
  `taide-lsp::process`가 소유하고 Tauri는 재기동·상태 이벤트를 조립한다. **재기동에 성공해도 `lsp:session-status-changed` 는
  `"crashed"` 를 유지하고 `"running"` 으로 보고하지 않는다**(T0 감사 #24,
  `docs/acknowledge/2026-08-18-audit-t0-fix-contract.md` §2.3) — 이 재시작은 프론트의 어떤 액션도
  기다리지 않는 백그라운드 경로라, `lsp_spawn`/`lsp_restart`(프론트가 그 다음으로 `initialize` 를
  스스로 보내는 흐름)와 달리 새 프로세스에 `initialize` 핸드셰이크를 다시 걸어줄 주체가 없다.
  `Running` 을 보고하면 view 의 기존 LSP client 는 실제로는 미초기화 상태인 서버에 요청을 계속
  보내게 된다 — `Crashed` 를 정직하게 유지해 사용자가 수동 `lsp_restart`(재핸드셰이크 포함)로
  복구하게 한다. **근본 수정(T1-D)은 이후 구현 완료** — 세션 세대(generation) 증가를 프론트
  `lsp-session-registry.ts` 가 감지해 자동으로 `initialize` 를 재실행하고
  `lsp_confirm_reinitialize` 로 확정한다(실패 시 `lsp_report_reinitialize_failure`).
  테스트: `lsp-session-registry.test.ts`.
- **재시도가 소진되면 세션을 실제로 철거한다**(d-67 #3). `lsp_report_reinitialize_failure` 를 보낸 뒤 그냥
  돌아오던 분기가, 이제 `rejectPendingRequests('lsp session reinitialize retries exhausted')` →
  `finalizeSessionDisposal` 순으로 정리한다(이 순서여야 매달린 요청이 "재시작 중" 이 아니라 소진 사유로
  settle 된다). 그전에는 크래시 세션 레코드가 레지스트리에 남아 ① 그 세션에 매달린 요청이 영원히 pending 이고,
  ② `disposeSession` 의 per-language dispose 루프가 돌지 않아 **내장 TS/JS 구문 검사 폴백이 정지된 채**
  남았다(§`editor.md` §12 의 `suspendBuiltinTypeScriptMode` 해제가 그 루프에 있다). 철거는 영구 차단이 아니다 —
  `sessionsByKey` 에서 그룹이 빠지므로 다음 `acquireLspSession` 이 새 세션을 스폰한다.
  (내장 폴백 복원까지 단언하는 테스트는 harness 개조 비용 때문에 남겨 뒀다 — `docs/quality-assurance`.)
- **문서 변경 리스너는 문서당 하나다**(d-67 #1). `onDidChangeContent` → `didChange` 등록이
  `acquireDocument`/`releaseDocument` 의 **uri refcount 아래**로 들어갔다(`ConnectionState.contentSubscriptions`).
  그전에는 `attachLspSession` 이 `EditorPane` 마다 자기 리스너를 걸었는데, 같은 파일을 두 pane 에 띄우면
  monaco 모델도(uri 싱글턴) LSP client 도(세션 키 동일) 공유되므로 **한 글자 입력이 `didChange` 두 번**으로
  나가 서버의 문서 사본이 이중 편집으로 망가졌다(진단·완성·정의 이동이 전부 오염된 사본 기준이 된다).
  이제 첫 `acquireDocument`(`current === 0`)에서만 구독하고 마지막 `releaseDocument` 에서 didClose 와 함께
  dispose 한다. 구독 등록은 `isReinitializing` 게이트 **밖**이다 — 그 게이트는 프로토콜 전송만 막고, 이미 열린
  uri 는 `current > 0` 이라 replay 중 재구독이 없다. 강제 철거(프로젝트 닫기·앱 종료·위 소진)는
  `releaseDocument` 를 거치지 않으므로 `disposeSession` 이 남은 구독을 전부 dispose 한다 — 그러지 않으면 죽은
  client 로 didChange 가 계속 나간다.
  → `docs/bug/2026-09-17-editing-surface-audit-wave2-fixes.md` §3

## 6. 플러그인 확장 (FR-E3)

- 플러그인 매니페스트의 `lsp` 기여(`features/plugins.md`)가 `LanguageServerSpec` 으로 변환되어
  내장 4종과 동일한 경로로 등록된다. 내장/플러그인 차이는 spec 출처뿐.

## 7. 범위

| 1차 | 2차 |
|-----|-----|
| vtsls·rust-analyzer·basedpyright(+ruff)·marksman 기동/감지, 진단·completion·hover·definition/implementation/typeDefinition/declaration·references·rename·formatting(document/range/onType)·signatureHelp·inlayHints·documentSymbol·selectionRange·codeAction(+resolve, on-save 포함)·codeLens·foldingRange·**semanticTokens(full+delta, Wave F)** | documentLink·call hierarchy·workspace symbol(⌘T)·TS7 백엔드 옵션·다운로드 매니저·codeLens runSingle/debugSingle·workspace/configuration 서버별 매핑·semanticTokens range(뷰포트) |
