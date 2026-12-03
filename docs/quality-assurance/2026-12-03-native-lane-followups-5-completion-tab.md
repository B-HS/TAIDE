# followups-5 completion-tab: suggest 위젯이 보이고 focus 항목이 없을 때의 Tab

> 작성일: 2026-12-03 · 대상 ID: editor-41(자동완성 UI), AI 인라인 제안 행은 비고만 · 결정: `docs/acknowledge/2026-12-03-native-completion-tab-original.md`

## 1. 원본 근거 (monaco-editor 0.56.0, `/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor`)

- `contrib/suggest/browser/suggestController.js` 684-702행: `acceptSelectedSuggestion` precondition `Visible && HasFocusedSuggestion`, Tab kbExpr `Visible && textInputFocus`, weight 190.
- `browser/editorExtensions.js` 42-55행: precondition을 kbExpr에 합쳐 키 조건으로 씁니다. focus 항목이 없으면 이 Tab 바인딩은 맞지 않습니다.
- `contrib/inlineCompletions/browser/controller/commands.js` 167-189행: 인라인 수락 Tab weight 200, 조건에 `SuggestContext.Visible` 부정(`inlineSuggestionVisible && !tabMovesFocus && !Visible && ...`).
- `contrib/snippet/browser/snippetController2.js` 264-270행: `jumpToNextSnippetPlaceholder` Tab weight 130, `InSnippetMode && HasNextTabstop`.
- `browser/coreCommands.js` 1595-1601행: 기본 `tab` 명령(CORE_WEIGHT, `editorTextFocus && tabDoesNotMoveFocus`).
- `contrib/suggest/browser/suggestWidget.js` 367-447행: Loading·Empty 상태는 `_show()`로 `Visible`을 켜고 `_focusedItem`을 비웁니다. `showTriggered`는 수동 요청에서만 50ms(`suggestController.js` 185행) 뒤 Loading으로 바꾸고, 자동 요청은 Hidden으로 둡니다. 결과가 비면 자동은 Hidden, 수동은 Empty(`showSuggestions` 463-466행).
- 기본값(`common/config/editorOptions.js`): `suggest.selectionMode: 'always'`(2509행)라 Open 상태는 항상 focus 항목이 있고, `tabCompletion: 'off'`(3394행)라 `insertNextSuggestion` Tab은 꺼져 있으며, `inlineSuggest.suppressInSnippetMode: true`(2216행)라 snippet 모드에서는 인라인 제안이 보이지 않습니다. TAIDE 원본(`src/features/editor/code-editor.tsx` 297·327행)은 `suggest.preview`와 `inlineSuggest.enabled`만 바꿉니다.

## 2. Tab 우선순위표 (원본 = 바꾼 뒤 native)

| suggest 위젯(원본 상태) | focus 항목 | 인라인 제안 | 원본 Tab 결과 | 고치기 전 native |
| --- | --- | --- | --- | --- |
| Hidden(세션 없음, 자동 요청 대기, 수동 요청 50ms 전, 자동 빈 결과) | 없음 | 있음 | 인라인 수락 | 같음 |
| Hidden | 없음 | 없음 | snippet 다음 칸, 아니면 기본 Tab | 세션이 있으면 snippet을 건너뜀(다름) |
| Loading(수동, 50ms 뒤) | 없음 | 있음 | snippet 다음 칸, 아니면 기본 Tab | 인라인 수락(다름) |
| Loading | 없음 | 없음 | snippet 다음 칸, 아니면 기본 Tab | snippet을 건너뜀(다름) |
| Empty "No suggestions"(수동) | 없음 | 있음 | snippet 다음 칸, 아니면 기본 Tab | 인라인 수락(다름) |
| Empty | 없음 | 없음 | snippet 다음 칸, 아니면 기본 Tab | snippet을 건너뜀(다름) |
| Open·Frozen | 있음 | 있음·없음 | focus 항목 수락 | 같음 |

## 3. 구현

- `native/taide-native-ui/src/editor-completion.rs` `State::event`: Tab·Enter의 `Command::Accept`가 선택 항목 없이 처리되지 않으면 먼저 `snippet_event`를 거치고, 위젯이 원본 기준으로 보이는 상태(수동 요청이고, 대기가 끝났거나 `loading_since + LOADING_DELAY`가 지남)이면 `Ok(false)`로 편집기 기본 Tab에 넘깁니다. 그 밖(원본 Hidden)은 전과 같이 `inline_event`로 갑니다. 판정은 `paint`의 Loading·Empty 표시 조건과 같습니다.
- 실제 앱 경로: `main.rs` → `NativeApplication` → 편집기 본문 `completion.event` → `editor-completion-provider.rs`의 `snippet_event`·`inline_event`.

## 4. 검사 (실패 → 통과)

- UI 하네스 `tests/editor-completion.rs` `tab은_원본_suggest_위젯상태_focus항목_인라인제안_우선순위표를_따른다`: 2절의 상태 5개 × 인라인 유무 10칸. 가짜 provider에 Tab만 받는 `inline_event`를 더했습니다.
  - 구현 전: `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test editor-completion ... -- tab은_원본` exit 101, `[(Loading, true, DefaultTab, AcceptInline), (Empty, true, DefaultTab, AcceptInline)]`.
  - 구현 뒤 첫 실행에서 검사 자체의 시각 오류(50ms 전 칸의 Tab을 0.2초에 눌러 원본 기준 Loading이 됨)를 찾아 그 칸의 Tab 시각만 0.13초로 고쳤습니다. 기대값은 바꾸지 않았습니다.
  - 구현 뒤: 같은 파일 전체 exit 0, 37 passed(기존 completion 검사 36개 기대값 변경 없음).
- 실제 App `application-ai-completion-tests.rs` `실제_ai_inline은_수동완성의_loading_위젯이_보이면_tab을_편집기_기본_tab으로_보낸다`(`--native-completion-wait`): AI ghost가 있고 Loading...이 그려진 뒤 Tab이 공백만 넣고 디스크를 보존하는지 확인합니다.
  - 구현 전: exit 101, 본문 `"let value = ;native_generated\nnext_line"`(인라인 수락).
  - 구현 뒤: `cargo test ... --lib -- ai_completion_tests --test-threads=2` exit 0, 11 passed. 2026-12-01 흔들림 수정분 두 검사(`실제_ai_inline의_후보확장은_...`)도 기대값 변경 없이 통과했습니다.
- 실제 App No suggestions 검사(`--native-completion-empty`, 빈 문서): 6.1에 원인·실패·통과를 적었습니다. 추가 뒤 `ai_completion_tests` 12 passed.

## 5. 원본과 다르게 둔 점

- 위젯 위치가 화면 밖이라 그리지 않는 경우에도 native는 상태로 "보임"을 판정합니다. 원본 context key도 content widget 위치와 무관하게 켜지므로 같게 봅니다.

## 6. 남은 범위

### 6.1 No suggestions 실제 App 검사 (2026-12-04 후속, 완료)

- 원인: 검사 fixture 문제입니다. 제품 결함이 아닙니다. Loading 검사와 같은 문서 `let value = ;`를 쓰면 `--native-completion-empty`의 LSP 빈 응답 뒤 단어 fallback(`editor-completion-supply.rs` `candidates`: LSP·snippet·Emmet 후보가 모두 비면 `entry.words` 사용, `words`는 현재 단어·숫자만 제외)이 `let`·`value`를 후보로 냅니다. 위젯은 Empty가 아니라 focus 항목이 있는 목록이 됩니다. 이 fallback 규칙은 `2026-10-10-native-batch22-completion-snippets.md`(wildcard 단어 provider는 LSP·snippet 그룹이 비었을 때만 소비)에 기록된 설계입니다.
- 재현(수정 전): 새 검사에 임시 진단을 붙여 `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/followups-5 -- application::ai_completion_tests::실제_ai_inline은_수동완성의 --test-threads=2` exit 101. `No suggestions. was not painted; DIAG candidates=Some(["let", "value"]) pending=false`. 진단은 확인 뒤 지웠습니다.
- 수정: `application-ai-completion-tests.rs`의 `ai_inline_tab_under_suggest_message`가 문서 원문을 인자로 받게 하고, 새 검사 `실제_ai_inline은_수동완성의_no_suggestions_위젯이_보이면_tab을_편집기_기본_tab으로_보낸다`는 단어 후보가 없는 빈 문서(`WORDLESS`)로 `--native-completion-empty`를 씁니다. Loading 검사는 기존 원문과 기대값 그대로입니다. 제품 코드는 바꾸지 않았습니다.
- 검사 내용: 실제 앱 경로(`NativeApplication` → 편집기 본문 `completion.event`)에서 `;` 입력으로 AI ghost를 그리고, Ctrl+Space 뒤 "No suggestions."가 그려지고 후보가 비어 있으며 AI ghost가 남은 상태에서 Tab을 누르면 인라인을 수락하지 않고 편집기 기본 Tab(공백·탭만)이 들어가며 디스크 원문이 보존되는지 확인합니다. snippet 세션이 없으므로 snippet 다음 칸 분기는 UI 하네스 표 검사가 맡습니다.
- 수정 뒤: 같은 필터 exit 0, 2 passed.
- 판별력 확인: UI `editor-completion.rs` `State::event`의 completion-tab 분기(`snippet_event`·`is_message_visible`)를 임시로 빼고 같은 필터를 돌리면 exit 101, 두 검사 모두 실패했습니다(Loading `"let value = ;native_generated\nnext_line"`, No suggestions `";native_generated\nnext_line"` — 인라인 수락). 파일은 백업에서 되돌려 shasum이 작업 전과 같음(`6b855f39…`)을 확인했습니다.
- 검증: 앱 `-- application::ai_completion_tests --test-threads=2` exit 0, 12 passed. UI `--features native-host,inspection --test editor-completion` exit 0, 37 passed. 앱 `cargo fmt -- --check` exit 0, 앱 `cargo clippy --all-targets --no-deps -- -D warnings` exit 0. UI crate는 내용이 바뀌지 않아 fmt·clippy를 다시 돌리지 않았습니다. 앱 전체 검사는 메인 몫입니다.
- 남은 위험: `2026-10-10-native-batch22-completion-snippets.md` 38행은 "inline 공급이 있고 활성인 경우 기본 wordBasedSuggestions를 억제"한다고 적었지만 native에는 그 억제가 없고(AI ghost가 있어도 `let`·`value`가 후보로 나옴), 이번 작업에서는 원본 소스를 다시 대조하지 못했습니다. 그 규칙이 원본에 있다면 단어가 있는 문서에서도 원본은 Empty를 보일 수 있습니다. 이번 검사는 단어 없는 문서를 써서 이 차이와 무관하게 Empty 상태의 Tab을 확인합니다.

### 6.2 그 밖

- Hidden×snippet 칸(세션이 있을 때 snippet 우선)과 Shift+Tab은 구현으로 원본과 맞췄지만 전용 검사가 없습니다.
- 실행하지 않음: UI·앱 `cargo fmt -- --check`, `cargo clippy --all-targets --no-deps -- -D warnings`, UI `cargo check --all-targets`, remote-web Wasm check(`--lib`, `--lib --features canvas`)와 `--features inspection` 53개. 위임 단계 상한 때문에 실행하지 못했습니다.
- 메인 확인(2026-12-04): UI `cargo fmt`로 worker가 넣은 서식만 되돌린 뒤 UI·앱 `fmt --check`, UI·앱 `clippy -D warnings`, UI `cargo check --all-targets`, remote-web Wasm check 2종, remote-web `--features inspection` 53개가 통과했습니다. No suggestions 실제 App 검사는 6.1에서 완료했습니다.
