# rw-editor D5 AI 인라인

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D5` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D5 행. 기준 커밋 `4f9e6913`(D3) 뒤 작업.

## 1. 구현

### 1.1 AI 완성 상태(`src/remote-domains/editor.rs`)

- `AiState`를 추가했습니다. 설정이 `ai_auto_tab_enabled`이고 provider/model이 있으면 동작합니다.
- 텍스트/IME commit 이벤트 뒤 300ms 디바운스(`AI_DEBOUNCE_SECONDS`)를 두고, 다음 프레임의 `inline_preview`에서 `ai_inline_complete`를 보냅니다. 요청은 원본 `AiInlineCompleteRequest` 모양입니다: `requestId`(`remote-N`), `owner`(`"remote"`), `provider`, `model`, `prefix`(커서 앞 4,000자), `suffix`(커서 뒤 2,000자), `language`, `filePath`.
- 응답 `AiTextResponse`는 requestId·문서 revision·커서가 모두 요청 시점과 같고 문서가 read-only/조합 중이 아닐 때만 ghost로 채택합니다. 다른 requestId·바뀐 revision·늦은 응답은 버립니다.
- ghost는 `completion_preview::compute(Mode::SubwordSmart)`로 만들고, Tab은 ghost 전체를 `paste`로 수락, Escape는 `ai_request_cancel`(`owner`=`"remote"`, `requestId`)을 보내고 ghost를 지웁니다. `CommitInline`·`AcceptNextWord`/`AcceptNextLine` 일부 수락도 연결했습니다.
- `complete_call`·`inline_edit_call`·`request_cancel_call` 공개 빌더를 두어 세 명령의 인자를 원본과 같은 `{request}` / `{owner, requestId}` 모양으로 만듭니다.
- `editor_completion::Provider`/`editor_markup::Provider`를 `AiState`에 구현해 `inline_preview`·`inline_event`·`inline_command`·`request_inline`·`dismiss_inline`을 UI 편집기 표시 경로가 직접 호출합니다. `available`은 설정·read-only를 확인하고, `current`/`documentation`은 사용하지 않습니다.

### 1.2 표시 경로

- `native/taide-native-ui/src/editor_surface.rs`에 `NativeEditor::show_tokenized_with_save_and_completion`을 추가했습니다. D3의 토큰, 저장 keymap, `editor_completion::Provider`를 한 번에 넘깁니다.
- `native/taide-remote-web/src/files.rs`: `FileSurface.completion`과 `FileViews::show`의 completion 인자를 추가하고, provider가 있으면 위 메서드로 그립니다.
- `native/taide-remote-web/src/browser-editor.rs`: `AiState` 필드, 파일·untitled 표시 전 `set_context`/`configure`(설정·로케일), `flush_ai_calls`로 호출 전송, poll에서 `ai.response` 처리. 파일 탭과 untitled 탭 모두 provider를 넘깁니다.
- 기존 `tests/files.rs`의 `FileSurface`/`show` 호출에는 `completion: None`을 추가하는 기계적 수정만 했습니다.

### 1.3 `ai_inline_edit` 범위

- `ai_inline_edit`는 D5B(`de8f5acc`, 메인 병합 `4dffffbb`)에서 세션·preview·수락·취소까지 연결했습니다. `InlineEditSession`이 view·문서·revision·선택·instruction·requestId를 들고, `request_inline_edit`(빈 선택은 현재 줄, read-only 차단, 기존 세션 취소)→`submit_inline_edit`(selection·instruction·provider·model·language·filePath·prefix/suffix 2,000자)→응답(requestId·revision 일치만 preview, fence 제거, 늦은 응답 종료)→`accept_inline_edit`(선택 교체)로 이어집니다. Cmd/Ctrl+I로 열고 `ai_request_cancel`이 완성·편집 요청을 모두 취소합니다.
- `ai_request_cancel`은 자동 완성 대기 요청 취소(Escape/`dismiss_inline`)에 연결되어 있습니다.

## 2. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection --no-fail-fast` | **70 통과**(D3 67 + AI 3), 실패 0 |
| `cargo test --test ai-d5` | **3 통과**: 세 명령 인자 모양, 일치 requestId만 ghost·다른 requestId 무시, 취소 owner/requestId |
| UI `cargo test --features native-host,inspection` | lib **389 통과** + 통합 테스트 전부 통과. `snippet-parser` 10·`snippet-session` 5는 node_modules 부재로 제외 |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry --locked` | exit 0 |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0 |
| `cargo fmt -- --check` (UI·remote-web) | exit 0 |
| 앱 검사 | 앱 crate를 바꾸지 않아 생략 |

새 테스트는 `native/taide-remote-web/tests/ai-d5.rs`입니다. 실제 UI 프레임에서 ghost가 그려지는지, Tab/partial accept가 편집기에 반영되는지는 단위 상태 검사 범위 밖입니다.

## 3. 원본 근거

| 동작 | 근거 |
| --- | --- |
| auto-tab 디바운스 300ms·prefix 4,000·suffix 2,000·요청 ID·취소 | `src/shared/lib/ai/inline-completion.ts` 4~9·67~160행 |
| 완성 요청·응답·취소 인자 | `src/shared/api/bindings.ts` 820~837행, `crates/taide-model/src/ai.rs` 35~62·134~148행 |
| ghost 표시·수락 | `native/taide-native-editor/src/completion-preview.rs`, UI `editor_completion::Provider::inline_preview`/`inline_event`/`inline_command` |
| 인라인 편집 흐름 | `src/features/editor/ai-inline-edit.ts`, `src/entities/ai/ai-inline-edit.ipc.ts`, 앱 `editor-ai-edit.rs`(세션·preview) |
| 원격 명령 허용 | `native/taide-native-app/src/remote-ai.rs` 9~59행 |

## 4. 원본과 다르게 둔 점

- **인라인 편집**: D5 첫 작성 때는 호출 빌더만 있었고, D5B가 세션·preview·수락을 넣어 1.3절이 그 뒤 상태입니다. 3b5fdeef 시점 실제 UI 프레임에서의 동작은 7절을 봅니다.
- **토큰 상태 미확인**: 원본 TS는 `resolveAiInlineCompletionConfig`에서 토큰 상태를 확인해 없으면 요청하지 않습니다. remote-web은 `ai_auto_tab_enabled`·provider·model만 확인하고, 토큰이 없으면 서버 오류 응답을 조용히 버립니다(오류 toast 없음).
- **캐시 없음**: 원본은 prefix/suffix 캐시 50개를 둡니다. remote-web은 매번 요청합니다.
- **파일 경로**: 파일 탭은 실제 경로, untitled는 `untitled:<tabId>`, 앱 파일·가상 문서는 `Debug` 표기를 씁니다. 원본 Monaco `model.uri.path`와 완전히 같지 않습니다.
- **수동 트리거**: provider의 `request`/`request_inline`은 즉시 요청을 걸지만, remote-web에 Ctrl+Space 같은 수동 트리거 키가 연결되어 있지 않아 자동 완성(텍스트 입력 후 300ms)이 주 경로입니다.
- **부분 수락**: `AcceptNextWord`/`AcceptNextLine`은 ghost의 남은 텍스트 기준으로 잘라 붙입니다. 원본 Monaco의 정확한 단어/줄 경계·여러 커서 규칙과 완전히 같지는 않습니다.
- **앱 공용 코드 이동 없음**: 앱 `editor-ai-completion.rs`는 `AppServices`·tokio·worker에 강하게 결합되어 있어 공용 부분을 새 crate로 옮기지 않았습니다. remote-web은 UI의 `editor_completion`/`editor_ai_edit` 계약과 `completion_preview` 타입을 재사용합니다.

## 5. 브라우저 실기 항목

자동 검사는 상태·호출 인자·wasm 컴파일까지만 확인했습니다. 아래는 "미확인(실기)"입니다.

1. 파일 탭에서 텍스트를 입력하고 300ms 뒤 ghost가 보이고 Tab으로 수락되는지.
2. Escape로 ghost가 사라지고 `ai_request_cancel`이 서버에 도달하는지.
3. 응답이 늦게 와도 다른 위치·다른 문서에 ghost가 붙지 않는지(실제 네트워크 지연).
4. 토큰이 없거나 서버가 오류를 돌려줄 때 조용히 ghost가 뜨지 않는지(원본과 같은지).
5. partial accept(단어/줄)와 여러 커서에서의 동작.
6. 한국어 IME 조합 중 ghost·수락이 입력을 방해하지 않는지.
7. Cmd/Ctrl+I로 인라인 편집을 열고 지시를 제출하면 loading·preview가 보이고 수락/취소가 동작하는지. 늦은 응답이 다른 선택에 적용되지 않는지.

## 6. 테스트 부채·남은 작업

- 실제 egui 프레임에서 ghost가 그려지고 Tab/Escape가 편집기에 반영되는 자동 검사.
- 토큰 상태 조회(`ai_token_status`)와 오류 toast/원본 동작 일치.
- prefix/suffix 캐시, 수동 트리거 키, 정확한 partial accept 경계.
- untitled/앱 파일의 `filePath` 형식 원본 대조.
- clippy는 메인 병합 뒤 `gate-1204j`가 실행합니다.
- D5B 검증: ai-d5 7건, lane host 91, 메인 병합 뒤 remote host 158·UI 486·wasm·probe·fmt. 브라우저 실기와 토큰 상태·오류 toast·캐시·정확한 partial accept는 남아 partial입니다.

## 7. 갱신(2026-12-13, rw-fix-editor ai)

2026-12-13 검토에서 이 문서의 서술 일부가 3b5fdeef 코드와 맞지 않았습니다. 상세와 검사 기록은 `2026-12-13-native-lane-rw-fix-editor-ai.md`입니다.

- 1.3절 "Cmd/Ctrl+I로 열고 ... 세션·preview·수락·취소까지 연결"은 상태 함수 단위로만 맞았습니다. 실제 UI 프레임에서는 입력란이 포커스를 가져간 다음 프레임에 `dismiss_inline`이 세션을 취소해 지시를 입력할 수 없었고, Windows/Linux의 Ctrl+I는 인라인 편집이 아니라 완성 요청이 됐습니다. 지금은 세션이 view별로 남고, 단축키는 mac Cmd+I·그 밖 Ctrl+I이며, 실제 프레임 검사가 입력·제출까지 지납니다.
- 1.1절 상태는 `AiState` 하나를 모든 편집기 view가 나눠 써서, 분할 화면에서는 포커스 없는 편집기가 디바운스와 ghost를 지웠고, 응답 대기 중 입력하면 새 요청이 나가지 않았습니다. 지금은 view별 상태이고, 입력으로 상태가 바뀌면 진행 중 요청을 취소한 뒤 300ms 디바운스로 다시 요청합니다.
- 1.1절 "Escape는 `ai_request_cancel`을 보내고 ghost를 지웁니다"는 모든 Escape를 소비해 다중 커서·선택 해제를 막았습니다. 지금은 ghost가 보일 때만 Escape·Tab을 소비합니다(데스크톱과 같음).
- 1.1절의 공개 빌더 3개는 lsp 묶음에서 지웠습니다. 2절 수치(70 통과, ai-d5 3건)는 D5B 이전 수치이고, 지금은 remote-web 208 통과, ai-d5 18건입니다.
- 연결 종료·전송 실패 뒤 남던 완성 대기와 인라인 편집 Loading을 정리합니다. 인라인 편집 응답이 백틱 4~5개뿐이면 panic하던 펜스 제거를 원본처럼 빈 응답으로 처리합니다.
- 남은 것: 5절 실기 항목, 토큰 상태·오류 toast, 캐시, Cmd+→·Alt+]/[ 배선, untitled 탭의 Cmd/Ctrl+I.
