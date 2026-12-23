# 2026-12-22 native lane fix-desktop-25 1/1: client-capabilities

- 대상 ID: a25-publish-diagnostics, a25-capability-table, a25-resource-operations, a25-code-lens-commands, a25-server-requests, a25-real-server-check
- 기능표 행: editor-39, editor-49, editor-53, editor-55(근거 갱신)
- 버그 문서: `docs/bug/2026-12-22-native-lsp-missing-client-capabilities.md`
- 약칭: APP = `native/taide-native-app/src`, CR = `crates`, MOCK = `native/taide-native-app/examples/native-lsp-mock.rs`
- 원본 = `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0, 326d5a35)의 `src/`
- GUI는 실행하지 않았습니다. 화면은 창 없는 드라이버로 찍었습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| a25-publish-diagnostics | fixed | APP `lsp.rs` `client_capabilities`·`notice`·`options`, APP `domains/editor.rs`(`Reply::Diagnostics`), CR `taide-lsp/src/native/protocol.rs` `decode_diagnostics` | 실제 App `실제_app의_서버_진단은_…`, `실제_app은_프로젝트_전체_진단이_…`, crate `protocol::tests` 3개 |
| a25-capability-table | fixed | APP `lsp.rs` `client_capabilities` | APP `lsp-capabilities-tests.rs` 2개 |
| a25-resource-operations | fixed(선언만 추가, 적용 코드는 변경 없음) | 같은 함수 | 실제 App `실제_app의_심볼_이름변경은_…`, 기존 `tests/lsp-workspace-worker.rs` 3개, 기존 실제 App `실제_app의_코드_수정은_닫힌_파일과_생성_이름변경을_…` |
| a25-code-lens-commands | fixed(가짜 서버 기준) | 같은 함수, APP `lsp-editor-code-actions.rs` 명령 이름 상수 | 실제 App `실제_app의_rust_analyzer_렌즈는_…` |
| a25-server-requests | fixed | CR `taide-lsp/src/native/registration.rs`, `protocol.rs`, `session.rs` | 실제 App `실제_app은_서버_요청에_…`, crate `registration::tests` 1개, `protocol::tests` 1개 |
| a25-real-server-check | vtsls 확인, rust-analyzer 미확인 | 없음 | 5절 |

## 2. 능력 대조 표

원본 값은 `docs/utils/2026-12-22-lsp-client-capabilities.mjs`가 원본 `buildInitializeParams`를 실행해 `native/taide-native-app/tests/fixtures/lsp-client-capabilities.json`에 쓴 것입니다. 손으로 옮긴 값이 없습니다. 검사는 원본의 모든 경로와 값이 native에 있는지, native에만 있는 경로가 이유를 적은 목록(`NATIVE_ONLY`)과 같은지 봅니다. 원본과 다르게 뺀 능력은 없습니다.

### 2.1 새로 선언한 능력과 처리 근거

| 능력 | 서버가 보내게 되는 것 | native의 처리 |
| --- | --- | --- |
| `textDocument.publishDiagnostics.relatedInformation` | `textDocument/publishDiagnostics` | `notice` → `Reply::Diagnostics` → `Store::publish`. 관련 위치는 원문 저장소에 남아 code action 요청에만 다시 실리고 화면에는 쓰지 않습니다. 원본도 선언만 하고 `toMonacoMarker`에서 쓰지 않습니다 |
| `experimental.commands.commands` | rust-analyzer의 참조·구현 렌즈와 이동 명령 | `client_navigation`이 `rust-analyzer.showReferences`를 peek으로, `rust-analyzer.gotoLocation`을 이동으로 처리. `runSingle`·`debugSingle`은 원본처럼 선언하지 않음 |
| `workspace.executeCommand` | 없음(클라이언트가 보내는 요청) | 기존 `execute` |
| `workspace.workspaceEdit.resourceOperations` | create·rename·delete가 섞인 `documentChanges` | 3절 |
| `workspace.workspaceEdit.failureHandling: abort` | 없음(선언) | `lsp_workspace_worker::apply`가 첫 실패에서 멈추고 앞의 작업을 남김 |
| `textDocument.rangeFormatting`·`onTypeFormatting` | 서버의 정적 공급자 | 기존 `lsp-editor-formatting.rs`(editor-49·32) |

### 2.2 native에만 있는 선언

| 경로 | 이유 |
| --- | --- |
| `workspace.symbol.dynamicRegistration: false` | 실행 중 등록을 쓰지 않는다는 표시. 원본은 생략(기본값도 false) |
| `textDocument.foldingRange.dynamicRegistration: false` | 위와 같음 |
| `textDocument.selectionRange.dynamicRegistration: false` | native가 요청하는 기능 이름을 밝힘. 원본은 요청은 하지만 선언이 없음 |
| `textDocument.completion.dynamicRegistration: true` | native는 등록 목록(`registration.rs`)으로 처리함. 원본은 등록을 null로 받고 무시 |
| `textDocument.rename.dynamicRegistration: true` | 위와 같음 |

## 3. 파일 작업(create·rename·delete)

코드와 검사로 확인한 결과입니다. 적용 코드는 고치지 않았습니다.

| 항목 | native | 원본과의 관계 | 근거 |
| --- | --- | --- | --- |
| 텍스트 편집과 섞인 순서 | 배열 순서대로 하나씩 적용 | 같음 | 새 App 검사, `tests/lsp-workspace-worker.rs` |
| create `overwrite`·`ignoreIfExists` | `overwrite`가 우선, 그다음 `ignoreIfExists` | 같음 | worker create 검사 |
| rename `overwrite` | 대상이 있으면 `rename_entry`가 거절 | 같음(원본 backend도 거절) | worker rename 검사 |
| rename `ignoreIfExists` | 아무것도 하지 않고 성공 | 같음 | 위와 같음 |
| delete `recursive` | 보지 않고 휴지통으로 옮김 | 같음(원본도 보지 않음) | 코드 |
| delete `ignoreIfNotExists` | 없으면 성공 | 같음 | 코드(휴지통 검사는 이 lane에서 실행하지 않음) |
| 열린 문서의 저장하지 않은 편집 | rename은 본문·dirty·mirror를 따라 옮기고, delete는 거절 | 같음 | 새 App 검사(rename), 코드(delete) |
| 중간 실패 | 멈추고 앞의 작업은 남김 | 같음 | worker create 검사의 순차 실패 |

새 App 검사는 F2 이름 변경에서 서버가 `resourceOperations`를 보고 현재 파일의 이름까지 바꾸는 경우를 재현합니다. 저장하지 않은 편집이 있는 열린 파일을 대상으로 하며, 능력이 없으면 가짜 서버가 파일 이름 변경을 보내지 않습니다.

## 4. 서버 요청에 대한 응답

| 요청 | 원본 | 고치기 전 native | 지금 native |
| --- | --- | --- | --- |
| `workspace/configuration` | 항목마다 null | 항목에 null 필드나 읽을 수 없는 `scopeUri`가 있으면 오류 | 항목마다 null |
| `client/registerCapability` | 항상 null, 모두 무시 | 선언하지 않은 능력이 하나라도 있으면 묶음 전체 오류 | null. 선언하지 않은 것은 무시, completion·rename은 반영 |
| `client/unregisterCapability` | 항상 null | 모르는 ID면 오류 | null. 모르는 ID는 무시 |
| `window/workDoneProgress/create` | null | null | null |
| `window/showMessageRequest` | 처리기 없음, 오류(-32601) | 오류(-32803) | 변경 없음. 둘 다 오류 응답 |
| `workspace/applyEdit` | `applied`와 고정 실패 문구 | 같음 | 변경 없음 |
| 모르는 요청 | 오류(-32601) | 같음 | 변경 없음 |

- 오류 응답이 native 쪽 세션을 끊는 경로는 없습니다(`session.rs` `handle_message`는 응답을 보내고 계속함).
- 기능이 꺼지는 경로는 있었습니다. 묶음 등록이 통째로 거절돼 함께 온 completion 등록이 사라졌습니다.
- 세션이 끊기는 경로도 있었습니다. 요청이 아니라 알림 쪽으로, 읽을 수 없는 알림 하나와 256개를 넘는 알림이 해당합니다. 둘 다 고쳤습니다.
- 서버가 오류 응답으로 종료되는지는 서버 소스를 볼 수 없어 확인하지 못했습니다. 가짜 서버는 원본과 다른 답을 받으면 종료하게 만들어 검사했습니다.
- completion·rename처럼 선언한 능력의 등록 옵션이 잘못된 경우는 기존처럼 거절합니다(기존 검사가 고정).

## 5. 실제 서버 확인

명령은 lane 지시의 드라이버 빌드와 `shot.sh`이고, 시나리오는 `parity/lanes/fix-desktop-25/scenarios/diagnostics.json`·`edit-clears.json`입니다.

| 확인 | 원본 캡처 | 고치기 전 | 고친 뒤(JSON의 글자) |
| --- | --- | --- | --- |
| 상태바 문제 수 | 1 | 0 | `1`(#f38ba8) |
| Problems 개수 단추 | 1·0·0·1 | 0·0·0·0 | `1`·`0`·`0`·`1` |
| 오류 줄 | `Type 'string' is not assignable to type 'number'.` ts 27:7 | 없음 | 같은 글자 |
| 힌트 줄 | `'broken' is declared but its value is never read.` ts 27:7 | 없음 | 같은 글자 |
| 밑줄·미니맵·눈금자 표시 | 있음 | 없음 | 있음(PNG를 눈으로 비교) |
| 탐색기의 파일 이름 색 | 기본색 | 기본색 | 기본색(#cdd6f4). 원본도 문제가 있는 파일을 물들이지 않음 |

- 본문에 두 번째 오류를 입력하면 상태바가 2로 바뀌고 새 밑줄이 생깁니다. 저장하지 않았고 표본 파일은 그대로입니다.
- rust-analyzer는 감지되지만 켜자마자 종료돼 `LSP 0/1`이 되고 재시작도 소진됩니다. 고치기 전 실행에서도 같았고, 원본 캡처의 LSP 표시도 빨간색(`1/2`)입니다. 이 기기의 실행 파일이 원인으로 보이지만 확인하지는 않았습니다. 렌즈는 가짜 서버로만 확인했습니다.

## 6. 실패 → 통과 기록

| 단계 | 결과 |
| --- | --- |
| 가짜 서버만 능력을 보게 바꿈 | 골라 돌린 기존 검사 5개 중 4개 실패: `실제_child의_미바인딩_raw와_…`, `실제_child는_비활성_모델_marker와_…`, `실제_저장은_fix_all_…`, `실제_editor_bridge는_child_crash후_…` |
| 새 검사 추가(제품 코드 그대로) | App·표 검사 7개 중 6개 실패, crate 새 검사 5개 중 4개 실패. 표 검사가 낸 누락은 메인이 찾은 7개와 같음 |
| 능력만 선언 | 3개가 계속 실패: 진단(`late` 단계), 한꺼번에 온 진단(세션 끊김), 서버 요청(서버 종료) |
| 처리까지 고침 | 모두 통과 |

통과 결과(모두 종료 코드 0):

| 검사 | 결과 |
| --- | --- |
| `cargo test` taide-lsp 전체 | 113 통과 |
| 앱 lib `lsp problems diagnostic code_lens workspace_edit rename` | 146 통과 |
| 앱 lib `code_actions startup_tests inlay_hints typescript ai_completion auxiliary_window string_audit` | 103 통과 |
| 앱 통합 `lsp`·`lsp-recovery`·`lsp-workspace`·`lsp-workspace-worker` | 4·1·1·3 통과(휴지통 검사 1개 제외) |
| 앱 `cargo check --all-targets` | 기본, `--features inspection` |
| clippy `-D warnings` `--all-targets` | taide-lsp, 앱 기본, 앱 inspection |
| `cargo fmt -- --check` | taide-lsp, 앱 |

앱 전체 검사는 실행하지 않았습니다. 병합 게이트에서 실행합니다. UI crate와 taide-model은 바꾸지 않아 wasm check 대상이 아닙니다.

## 7. 원본과 다르게 둔 점과 정한 것

- 진단의 버전 검사를 없앴습니다. 원본은 버전을 보지 않고 현재 모델에 붙입니다. 이전 lane의 editor-39 근거에 있던 "version 폐기"를 바꾼 것입니다. `Reply::Diagnostics`의 `revision`은 쓰는 곳이 없어져 지웠고, 기존 검사의 해당 단언은 "늦은 진단도 현재 본문에 붙는다"로 바꿨습니다.
- `code: null`을 원본은 글자 `null`로 보여 줍니다. 원본 결함이라 재현하지 않고 코드가 없는 것으로 다룹니다.
- 받는 메시지 대기 수 65,536개는 이 lane이 정한 값입니다. 원본은 상한이 없습니다. 가짜 서버는 2,000개를 한 번에 보냅니다.
- 서버가 정적 능력으로 답하면 되는 기능의 동적 등록(hover 등)은 원본처럼 무시합니다.

## 8. 찾았지만 고치지 않은 차이

F2 이름 변경과 code action의 편집이 세션 root 밖 파일을 만나면 native는 그 자리에서 멈춥니다(`lsp.rs` `ApplyEditorRename`, `lsp-editor-code-actions.rs` `apply`가 `Some(roots)`를 넘김). 원본은 이 두 경로에 root 제한을 두지 않고(`adapters/rename.ts` 34, `adapters/code-action.ts` 107·176) 열린 프로젝트 안이면 적용합니다. 한 프로젝트 안에 `package.json`이 여럿이면 다른 패키지를 고치는 이름 변경이 중간까지만 적용될 수 있습니다. 이전 lane이 root 제한을 의도해서 넣었고(`2026-10-10-native-batch23-editor.md` 540행) 이 묶음의 확인 목록에 없어 남겼습니다. 재현 검사는 만들지 않았습니다. 갱신(2026-12-23): fix-desktop-33 lsp-followup이 고쳤습니다.

## 9. 사용자 실기 항목

- [ ] 설치한 앱에서 오류가 있는 `.ts` 파일을 열어 밑줄, Problems, 상태바 수가 나오는지, 고치면 사라지는지
- [ ] 동작하는 rust-analyzer가 있는 환경에서 trait·struct 위에 `N implementations` 렌즈가 나오고, 누르면 peek이 열리는지. 실행·디버그 렌즈는 나오지 않아야 함
- [ ] 같은 환경에서 `mod` 이름을 F2로 바꾸면 파일 이름도 바뀌는지
- [ ] 파일이 많은 Rust 프로젝트에서 clippy 진단이 한꺼번에 올 때 LSP가 끊기지 않는지

## 10. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| delete가 섞인 workspace edit | `실제_workspace_delete는_…` | lane 규칙이 휴지통 검사를 제외함 | 이 묶음은 delete 코드를 바꾸지 않음 | 메인 병합 게이트 |
| 인코딩하지 않은 `[`·`]` URI의 진단 | `url` crate를 쓰는 서버(rust-analyzer, ruff)와 대괄호가 든 경로 | 확인할 서버가 없음 | 그 파일의 진단이 표시되지 않음. 세션은 유지 | rust-analyzer 실기 때 |
| 대기 바이트 64 MiB 초과 | 서버가 처리보다 빠르게 64 MiB 넘게 보냄 | 실제 사례가 없음 | 세션이 끊기고 자동 재시작 | 대형 프로젝트 실기에서 끊김이 보이면 |
