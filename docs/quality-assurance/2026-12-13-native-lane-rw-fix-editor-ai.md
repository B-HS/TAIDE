# rw-fix-editor ai 묶음 QA (원격 AI 인라인 완성·인라인 편집)

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-editor-ai.md`의 finding 11건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-editor`(브랜치 `lane/rw-fix-editor`)이고, 시작할 때 앞 묶음(lsp)의 미커밋 변경이 있어 그대로 두고 이어서 작업했습니다. 경로는 따로 적지 않으면 `native/taide-remote-web/` 기준입니다. 메인 채택 결정(데스크톱 `editor-ai-*` 구현과 원본 TS 기준, view별 상태, 주입 시계)을 따랐습니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름(`tests/ai-d5.rs`) |
| --- | --- | --- | --- |
| editor-lsp-ai-2 | fixed | `src/remote-domains/editor.rs`(`dismiss_inline`은 그 view의 완성만 지움, 인라인 편집 세션을 view별 `inline_edits`로, `after_event`의 Escape 일괄 취소 삭제) | `인라인_편집_입력란이_포커스를_가져가도_세션이_남아_지시를_제출한다`, 기대를 바꾼 `완성_dismiss는_완성_요청만_취소하고_인라인_편집_닫기는_편집_요청만_취소한다` |
| editor-lsp-ai-6 | fixed | `editor.rs`(`after_event`→`observe`: 상태가 바뀌면 진행 중 요청을 `ai_request_cancel`로 취소하고 디바운스를 새로 잡음) | `응답_대기_중_입력하면_이전_요청을_취소하고_디바운스_뒤_새_요청을_보낸다` |
| editor-lsp-ai-7 | fixed | `editor.rs`(`completions: HashMap<ViewId, CompletionEntry>`, `inline_edits: HashMap<ViewId, InlineEditSession>`) | `분할_화면의_포커스_없는_편집기는_다른_편집기의_디바운스와_ghost를_지우지_않는다` |
| editor-lsp-ai-9 | fixed | `editor.rs`(`strip_code_fence`가 역전된 범위면 빈 문자열) | `백틱만_있는_인라인_편집_응답은_panic_없이_빈_응답으로_세션을_닫는다` |
| editor-lsp-ai-10 | fixed | `editor.rs`(`inline_event`는 ghost가 보이고 수정키가 없을 때만 Tab·Escape를 소비) | `ghost가_없으면_escape는_여러_커서와_선택을_편집기_기본_동작으로_푼다`, `입력_뒤_300ms_디바운스로_요청하고_ghost는_escape로_지우고_tab으로_수락한다` |
| editor-lsp-ai-11 | fixed | `editor.rs`(`is_inline_edit_shortcut`, `AiState::editor_keymap`, `Provider::take_commands`→`Command::TriggerEdit`), `src/browser-editor.rs`(keymap closure와 프레임 뒤 `request_inline_edit` 접착 삭제) | `인라인_편집_단축키는_mac에서_cmd_i_그_외에서_ctrl_i만_받아_세션을_열고_제출한다` |
| editor-lsp-ai-13 | fixed | `editor.rs`(`disconnected(rejected)`, `invoke_failed(request_id)`), `browser-editor.rs`(Disconnected 분기와 `flush_ai_calls` 실패 분기에서 호출) | `연결이_끊겨_거절된_요청은_인라인_편집_로딩과_완성_대기를_남기지_않는다`, `연결이_끊겨도_거절되지_않은_요청은_남긴다`, `전송에_실패한_요청은_인라인_편집_로딩과_완성_대기를_남기지_않는다` |
| editor-lsp-ai-15 | fixed | `tests/ai-d5.rs`(실제 UI 프레임 하네스 `Surface`, `RawInput.time` 주입) | `입력_뒤_300ms_디바운스로_요청하고_ghost는_escape로_지우고_tab으로_수락한다`, `응답_대기_중_...`, `부분_수락_명령은_ghost_앞부분만_넣고_남은_ghost를_이어서_보인다`, 바꾼 `ai_응답은_요청_id와_문서_revision이_같을_때만_ghost가_된다` |
| editor-lsp-ai-16 | fixed | `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d5.md`·`-d4.md` 갱신 줄, 기능표 remote-editor-5 | 문서 수정(5절) |
| test-quality-3 | fixed | editor-lsp-ai-6과 같은 결함, 같은 수정 | `응답_대기_중_입력하면_이전_요청을_취소하고_디바운스_뒤_새_요청을_보낸다` |
| test-quality-4 | fixed | `tests/ai-d5.rs` | 바꾼 `ai_응답은_요청_id와_문서_revision이_같을_때만_ghost가_된다`(requestId 불일치와 revision 불일치를 모두 지남), `ai_명령_호출은_제품_경로가_만든_인자가_서버_dto로_읽힌다`(lsp 묶음이 서버 DTO 역직렬화로 바꿈) |

## 2. 원본·데스크톱 근거

| 동작 | 근거 |
| --- | --- |
| 300ms 디바운스, 변경마다 이전 token 취소, 취소 시 `ai_request_cancel` | `src/shared/lib/ai/inline-completion.ts` 4, 88-98, 121-158행 |
| 상태는 view별, 자동 트리거는 상태가 그대로면 유지하고 바뀌면 이전 요청을 버리고 새로 디바운스 | `native/taide-native-app/src/editor-ai-completion.rs` 228-232, 291-327행 |
| 자동 트리거 이벤트(Text·Paste·IME commit·Backspace·Delete·Tab·Enter), 그 밖의 이벤트는 상태가 바뀐 경우만 취소 | `editor-completion-provider.rs` 924-977행, `editor-ai-completion.rs` 591-599행 |
| `dismiss_inline`은 ghost만 닫음 | `editor-completion-provider.rs` 547-549행 |
| Tab·Escape는 ghost가 있고 수정키가 없을 때만 소비 | `editor-ai-completion.rs` 476-515행 |
| 인라인 편집 세션은 view별, Escape는 위젯 안에서만, 문서 변경은 세션 종료와 진행 중 요청 취소 | `src/features/editor/ai-inline-edit.ts` 186-200, 293-318행, 앱 `editor-ai-edit.rs` 130-131·224-235행 |
| `CtrlCmd+I` = mac은 Cmd, 그 외는 Ctrl | `ai-inline-edit.ts` 349행. 웹 백엔드는 `mac_cmd = meta`, `command = ctrl \|\| meta`로 채움(`native/vendor/eframe/src/web/input.rs` 153-166행)이라 플랫폼 판정이 필요 |
| 펜스 제거: 역전 범위는 JS `slice`라 빈 문자열, 빈 결과는 세션 종료 | `src/shared/lib/inline-edit-fence.ts`, `ai-inline-edit.ts` 258-266행 |
| 연결 종료는 대기 seq 전체를 거절하고 `Disconnected { rejected }`를 항상 먼저 보냄 | `crates/taide-remote-wire/src/client.rs` 163-177·247-250행, `src/browser.rs` 284-289행 |
| 서버 응답 형태 | `native/taide-native-app/src/remote-ai.rs` 48-58행(`arg!("request")`, `arg!("owner")`·`arg!("requestId")`, 결과 `AiTextResponse`) |

## 3. 구현

- `AiState`의 완성 상태를 view별 `CompletionEntry { origin, stage }`로 바꿨습니다. `origin`은 문서·revision·커서(접힌 주 선택, 조합 없음, 쓰기 가능)이고, `stage`는 `Waiting { due }` → `Requested { request_id, seq }` → `Suggested { text }`입니다. 어떤 경로든 `origin`이 현재 상태와 다르면 항목을 지우고, `Requested`였으면 `ai_request_cancel`을 쌓습니다(데스크톱 `Entry` drop과 같은 역할).
- `after_event`: 트리거 이벤트면 `observe`(상태가 같으면 유지, 다르면 이전 요청 취소 뒤 `now + 0.3`초 `Waiting`), 아니면 상태가 바뀐 경우만 취소합니다. `request_manual`은 즉시(`due = now`) 다시 요청합니다. `poll`은 그 view의 `Waiting`이 기한을 넘겼을 때만 `ai_inline_complete`를 만듭니다.
- 응답은 seq로 view를 찾고, requestId와 `origin`이 모두 맞을 때만 `Suggested`가 됩니다. 취소된 요청의 늦은 응답은 소비하지 않습니다(`false`).
- 인라인 편집 세션을 `inline_edits: HashMap<ViewId, _>`로 옮겼습니다. 세션을 닫는 경로는 위젯의 `Effect::Close`(`close_inline_edit`), 수락, 문서 revision 변경, 빈·오류 응답, 연결 종료·전송 실패뿐입니다. revision 변경으로 닫을 때 Loading이면 `ai_request_cancel`을 보냅니다(원본 `invalidate`).
- 단축키: `AiState::editor_keymap(definition)`이 `browser-editor.rs`에 있던 closure를 대신합니다. `CtrlCmd+I`면 view를 큐에 넣고 `true`를 돌려주며, UI가 곧바로 `take_commands`를 불러 `Command::TriggerEdit` → `request_inline_edit`로 이어집니다(UI `editor_surface.rs` 5088-5101행, `editor-completion.rs` 1066-1069행). F12 처리는 그대로 옮겼습니다.
- 연결 종료: `BrowserEditor::poll`의 Disconnected 분기가 `ai.disconnected(rejected)`를 부르고, 거절된 seq의 `Requested`와 Loading 세션을 지웁니다(닫힌 연결에 취소를 보내지 않음). `flush_ai_calls`의 invoke 실패는 `ai.invoke_failed(request_id)`로 같은 정리를 합니다.
- `strip_code_fence`는 `trimmed.get(start..close)`가 없으면(역전) 빈 문자열을 돌려주고, 빈 preview는 기존대로 세션을 닫습니다.

## 4. 실패 검사 → 통과 기록

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-editor`. 명령은 `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --test ai-d5 <꼬리>`.

1. 고치기 전(새 검사 5건 추가 직후): `7 passed; 5 failed`.
   - `백틱만_...`: `panicked at src/remote-domains/editor.rs:2810:26: byte range starts at 3 but ends at 1`
   - `ghost가_없으면_escape는_...`: `left: 2, right: 1`(커서 2개가 남음)
   - `분할_화면의_...`: `left: 0, right: 1`(요청이 나가지 않음)
   - `응답_대기_중_...`: `left: [], right: ["remote-1"]`(이전 요청 취소도, 새 요청도 없음)
   - `인라인_편집_입력란이_...`: `inline edit session closed at frame 2`
2. view별 상태로 바꾼 뒤(단축키는 옛 판정식을 그대로 옮긴 상태, `disconnected`·`invoke_failed`는 빈 함수): `15 passed; 3 failed`.
   - `인라인_편집_단축키는_...`: `assertion failed: Windows Modifiers { ctrl: true, command: true } left: false, right: true`
   - `연결이_끊겨_거절된_...`, `전송에_실패한_...`: `assertion failed: ai.inline_edit(&store, view).is_none()`
3. 판정식과 정리 함수를 구현한 뒤: `18 passed; 0 failed`.
4. 변이 확인(editor-lsp-ai-15): `AI_DEBOUNCE_SECONDS`를 잠시 `0.0`으로 바꾸고 `-- 디바운스`로 실행 → `1 passed; 2 failed`(`tests/ai-d5.rs:510`, `:328`). 값을 `0.3`으로 되돌린 뒤 아래 5절 전체 검사를 다시 실행했습니다.

## 5. 검증 명령

| 명령 | 결과 |
| --- | --- |
| remote-web `cargo test --features inspection --no-fail-fast`(최종 코드) | exit 0, **208 통과**(lib 82, `ai-d5` 7→18, `lsp-d4` 25, `untitled-d2` 9, 나머지 같음). lsp 묶음 끝 197 + 11 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib --features web-entry` | exit 0. 경고는 기존 `preview.rs` 2건뿐(`browser-editor.rs`·`editor.rs` 경고 없음) |
| browser-probe `cargo check --target wasm32-unknown-unknown --lib` | exit 0 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |
| UI crate·앱 crate | 바꾸지 않아 실행하지 않음. 사용자 문구를 추가하지 않아 `string_audit`도 해당 없음 |

editor-lsp-ai-16 문서 수정: D5 문서에 갱신 절을 붙여 1.3절(D5B 연결)과 4절("인라인 편집 미배선")의 모순, 2절의 옛 수치(70·3), Escape 설명을 바로잡았습니다. D4 문서의 `desired_sessions`·⌘클릭·재스폰 과장은 lsp 묶음이 이미 갱신 줄을 붙였고, 이번에 "3b5fdeef 시점 initialize가 채널 메시지 형태 때문에 멈췄다"는 사실(rw-fix-protocol channels가 고침)을 한 줄 더 붙였습니다. 기능표 remote-editor-5는 `inline_edit_call`만 있다는 낡은 서술 뒤에 현재 상태와 검사 근거를 붙였습니다.

## 6. 원본·데스크톱과 다르게 둔 점, 범위

- 자동 트리거 이벤트는 데스크톱 목록(Text·Paste·IME commit·Backspace·Delete·Tab·Enter)을 따릅니다. 원본 Monaco는 모델 내용 변경 전체에 반응하지만, 다른 경로의 변경(서버 다시 읽기 등)은 다음 `poll`/`ghost`에서 `origin` 불일치로 취소됩니다.
- ghost 없이 요청만 진행 중일 때 Escape는 소비하지 않고 요청도 취소하지 않습니다(데스크톱 `defers`). 전에는 모든 Escape가 요청과 인라인 편집까지 취소했습니다. Escape로 선택이 바뀌면 `after_event`가 취소합니다.
- Tab·Escape 소비는 수정키가 전혀 없을 때만입니다(데스크톱 `modifiers.is_none()`). 전에는 Alt+Tab도 수락했습니다.
- 수동 트리거(`request`·`request_inline`)는 기존 항목을 버리고 즉시 다시 요청합니다(데스크톱 `request(automatic=false)`). 전에는 ghost가 있으면 요청하지 않았습니다.
- 연결 종료·전송 실패로 인라인 편집이 닫힐 때 toast를 띄우지 않습니다. 원본은 `ai.inlineEditFailed`·`ai.inlineEditEmptyResponse` toast를 띄우지만, 원격은 오류·빈 응답 경로에서도 아직 toast가 없습니다(기능표 remote-editor-5 남은 것 "오류 toast"). 이 묶음 finding 범위 밖입니다.
- 데스크톱의 Cmd+→(다음 단어 수락)·Alt+]/[(순환)는 원격에 연결하지 않았습니다. 원격 부분 수락은 UI 인라인 제안 toolbar(`editor-inline-suggest-toolbar.rs` 386-438행)에서만 닿습니다. 새 배선이라 하지 않았습니다.
- 세션이 열린 채 다시 Cmd/Ctrl+I를 누르면 원격은 세션을 새로 엽니다(기존 Loading이면 취소). 원본·데스크톱은 기존 세션에 포커스만 줍니다. finding 범위 밖이라 그대로 두었습니다.
- 데스크톱 `native/taide-native-app/src/editor-ai-edit.rs` 504-519행 `strip_code_fence`에도 같은 panic(`"````"`)이 있습니다. 데스크톱 동작을 바꾸지 않는다는 규칙과 lane 파일 범위 때문에 고치지 않았고 메인에 보고합니다.
- 지시의 "이 lane이 고치는 파일" 밖 수정은 없습니다(`browser-editor.rs`, `remote-domains/editor.rs`, `tests/ai-d5.rs`).

## 7. 사용자 실기 항목(브라우저, 자동 검사로 대신하지 않음)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| Windows/Linux 브라우저에서 파일 탭 Ctrl+I, macOS에서 Cmd+I | 인라인 편집 입력란이 열리고 포커스가 가며, 지시 입력 뒤 Enter로 Loading이 보임 | editor-lsp-ai-2·11 |
| Loading 중 웹소켓을 끊었다 다시 연결 | 스피너가 사라지고 다시 Cmd/Ctrl+I로 제출할 수 있음 | editor-lsp-ai-13 |
| 응답이 1초 넘게 걸리는 모델로 연속 입력 뒤 멈춤 | 마지막 입력 300ms 뒤 새 요청이 나가고 이전 요청은 서버 로그에서 취소됨 | editor-lsp-ai-6 |
| 편집기를 좌우 분할하고 한쪽에 입력 | 입력한 쪽에 ghost가 보이고 Tab으로 수락됨 | editor-lsp-ai-7 |
| 다중 커서·선택 상태에서 ghost 없이 Escape | 커서가 하나로 줄고 선택이 풀림 | editor-lsp-ai-10 |
| 모델이 백틱 4개짜리 응답을 돌려주는 경우 | 원격 클라이언트가 멈추지 않고 세션이 닫힘 | editor-lsp-ai-9 |

`BrowserEditor`의 접착 줄(`editor_keymap` 생성, `ai.response` 라우팅, `flush_ai_calls`의 `sent`·`invoke_failed`, Disconnected의 `ai.disconnected`)은 wasm 전용이라 wasm check로만 확인했습니다. host 검사는 `BrowserEditor::show_file`이 부르는 `FileViews::show_surface`에 `AiState`와 `AiState::editor_keymap`을 같은 방식으로 넘겨 실제 UI 프레임을 지납니다.

## 8. 테스트 부채

- 인라인 제안 toolbar 클릭으로 부분 수락하는 프레임 검사가 없습니다(현재는 `Provider::inline_command` 직접 호출). 재현: ghost 위에 포인터를 올려 toolbar를 띄우고 단어/줄 수락 클릭. 남은 위험: toolbar 위치·hover 조건. 필요 시점: 원격에 toolbar 색을 넘기는 작업이나 Cmd+→ 배선을 할 때.
- revision 불일치 거절은 응답 처리와 `ghost`/`accept` 두 곳에서 확인되므로, 검사는 사용자에게 보이는 결과(ghost 없음)를 단언합니다. 응답 단계의 비교만 지우는 변이는 이 검사로 드러나지 않습니다(검토 반증 사유와 같은 판단).
- untitled 탭에는 keymap이 없어 Cmd/Ctrl+I 인라인 편집이 열리지 않습니다(기존 그대로, finding 범위 밖).
