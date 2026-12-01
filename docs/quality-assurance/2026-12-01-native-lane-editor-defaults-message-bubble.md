# native lane editor-defaults 1/4 (message-bubble) — Monaco MessageController 말풍선과 두 소비처

## 1. 대상과 결과 요약

| ID | 이전 판정 | 이번 판정 | 요지 |
| --- | --- | --- | --- |
| editor-95 | missing | partial | UI `editor_message` 위젯(위치·모양·수명·닫힘) + 탭 본문 편집기의 읽기 전용 편집 시도·Go to 결과 없음 연결, 실제 App 검사 2개(수정 회차 7절에서 3개). 남은 것: diff 보기·peek 미리보기 편집기 연결(4절 1번) |
| settings-78 | partial | partial | 남은 원본 표면 차이 2개 중 "Go to 결과 없음 = 기록만" 해소(`FailureLog` 줄을 말풍선으로 대체). 남은 것: 외부 변경 관찰 실패 인라인, 15 문서 (d) 5번, 병합 게이트 앱 lib 필터 없는 실행 |

근거 결정: 2026-12-01 메인 채택 결정 1(11 문서 3.16 E표 "읽기 전용 편집 시도 안내", status-strings QA `2026-12-01-native-lane-status-strings-editor-field.md` 6절 1번). needsUserDecision 대상 아님.

## 2. 원본 동작 근거 (Monaco 0.56, `node_modules/monaco-editor/esm/vs`)

### 2.1 MessageController (`editor/contrib/message/browser/messageController.js`, `.css`)

- `showMessage(message, position)`: 기존 위젯을 즉시 폐기(`_messageWidget.clear()`)하고 새 위젯을 만든다. `MessageWidget` 생성자에서 `revealLinesInCenterIfOutsideViewport(line)`.
- 닫힘(`closeMessage`): `onDidBlurEditorText`(0ms debounce, 포인터가 말풍선 위거나 focus가 말풍선 안이면 닫지 않음), `onDidChangeCursorPosition`, `onDidDispose`, `onDidChangeModel`, 편집기 위 `onMouseMove`(처음 움직인 위치로 `Range(position.line - 3, 1, mouse.line + 3, 1)`을 정하고 그 밖으로 나가면 닫음, 위치 없는 대상(말풍선 등)은 무시), `leaveEditorMessage` 명령(Escape, weight `EditorContrib + 30`, `messageVisible`일 때).
- 시간 경과로 닫히는 타이머는 없습니다(지시의 "시간 경과" 조건은 원본에 없음을 소스로 확인). 닫을 때 `fadeOut`(100ms ease-out, 1→0) 뒤 `animationend` 또는 110ms 타이머로 폐기. 나타날 때 `fadeIn`(150ms ease-out, 0→1).
- 커서 위치 변경 판정: `cursor.js` 321-339 `_emitStateChangedIfNecessary`는 선택(anchor·head) 상태가 달라질 때만 `CursorStateChangedEvent`를 냄 → 내용만 바뀌고 커서 위치(줄·열)가 그대로면 닫지 않음.
- 위치: content widget, preference `[ABOVE, BELOW]`, `allowEditorOverflow: true` → `contentWidgets.js` 257-282 `_layoutBoxInPage`(위 여백 22px, 아래 22px, 좌우 15px, 편집기 밖 폭만큼 허용). TAIDE는 `fixedOverflowWidgets`를 켜지 않음. 위젯 노드 `margin-left: -6px`.
- 모양(css): 노드 `padding-bottom: 8px`(아래 배치 `.below`면 `padding-top: 8px`), `.message` `padding: 2px 4px`, `border: 1px solid inputValidation.infoBorder`, `border-radius: 3px`, 배경 `editorHoverWidget.background`, 글자 `editorHoverWidget.foreground`. 화살표는 `left: 2px`의 8px border 삼각형(위 배치면 메시지 아래에서 아래로, 아래 배치면 `top: -8px`에서 위로, 색 `inputValidation.infoBorder`) → 꼭짓점 x = 노드 왼쪽 + 10 = 커서 x + 4, y = 커서 줄 위 끝(위 배치) / 아래 끝(아래 배치).
- 글꼴: `.monaco-editor` 상속(`standalone/browser/standalone-tokens.css` 9 시스템 글꼴), 크기는 원본 TAIDE `body { font-size: 13px }`(`src/shared/styles/global.css` 316, 편집기 컨테이너 `code-editor.tsx` 466은 크기 클래스 없음).

### 2.2 소비처

- 읽기 전용 편집 시도(`editor/contrib/readOnlyMessage/browser/contribution.js` 18-31): `onDidAttemptReadOnlyEdit` → `readOnlyMessage` 옵션이 없으면 "Cannot edit in read-only editor"(code editor)를 `editor.getPosition()`에 표시. TAIDE `code-editor.tsx` 180-201은 `readOnlyMessage`를 넘기지 않음.
  - 시도 이벤트 원천(`viewModelImpl.js` 949-983 `_executeCursorEdit`): `type`(Enter 포함), `paste`, `cut`(복사는 그대로 됨), `startComposition`/`compositionType`/`endComposition`, `executeCommand(s)`. 핵심 편집 명령 중 `deleteLeft`·`deleteRight`는 precondition 없음(`coreCommands.js` 1611-1655, 시도 발생), `tab`·`outdent`·`lineBreakInsert`(1557-1610)·`deleteWordLeft/Right`(`wordOperations.js` 342-390)·`deleteAllLeft`(`linesOperations.js` 618)는 `EditorContextKeys.writable` precondition이라 실행되지 않음(시도 아님). `undo`/`redo`(1656-1683)는 readOnly면 조용히 반환.
- Go to 결과 없음(`editor/contrib/gotoSymbol/browser/goToCommands.js` 109-115): 결과 0개면 `muteMessage`가 아닐 때 `model.getWordAtPosition(position)`으로 `_getNoResultFoundMessage(info)`를 요청 위치에 표시. 정의·선언·타입 정의·구현·참조의 이동/측면/peek 액션 모두 `muteMessage: false`(221-575). 문구는 `info && info.word`면 "No definition found for '{0}'" 등, 아니면 "No definition found" 등(209-212, 314-317, 352-355, 382-385, 451-454, 522-525). peek 모드도 결과 0개면 peek를 열지 않고 말풍선(110-116이 `_onResult`보다 먼저). `editor.action.goToLocations`(626-650)는 `noResultsMessage`가 없으면 `muteMessage: true`.
- 지역화: 원본 TAIDE `src`에 Monaco nls 설정이 없음(`grep -rln "nls|NLS_MESSAGES|_VSCODE_NLS" src` → `shared/lib/keymap/keymap-when.ts` 주석 1건뿐) → 영어 그대로. native는 같은 영어 문구를 위젯 호출이 아닌 상수·함수(`editor_message::READ_ONLY_EDITOR`, `symbol_locations::Kind::no_result_message`)에 두고 painter로 그려 `string_audit` 규칙(위젯 텍스트 호출의 리터럴 금지)과 맞춤. 기존 선례: `Kind::title`, `editor_code_actions::Command::unavailable_message`.

## 3. 구현

### 3.1 변경 파일

| 파일 | 변경 |
| --- | --- |
| `native/taide-native-ui/src/editor-message.rs`(새) | `Messages`(view별 말풍선 상태, 호출자 소유): `open`(주 커서 head에 열고 중앙 reveal 요청, 같은 view의 이전 말풍선 즉시 교체, 사라진 view 항목 정리), `remove`, `visible_text`, `painted`, `close_on_escape`, `show`(닫힘 판정 → fade 계산 → painter로 그리기). 닫힘: 커서 상태(문서·주 커서 index·각 선택의 줄/줄 안 바이트) 변화, 본문 focus가 있다가 없어짐(창 focus 포함, 포인터가 말풍선 노드 위면 제외), 편집기 위 포인터 이동의 ±3줄 범위 이탈(끝 줄은 줄 시작만 안쪽), 이전 프레임에 그려지지 않음(탭 전환·숨김 = 원본 blur/model change). 배치는 기존 `editor_overlay::place_overlay`의 `Page` 경계(22/15px)와 `[Above, Below]`. 그리기는 `Order::Tooltip` 레이어 painter + `set_opacity`로 fade(150ms/100ms ease-out) |
| `native/taide-native-ui/src/lib.rs` | `editor_message` 모듈 선언(native-host) |
| `native/taide-native-ui/src/editor_surface.rs` | `EditorOutput.read_only_attempt`(885)·`InputOutput.read_only_attempt`(918). 입력 단계 `input()`에서 읽기 전용 문서의 Text(조합 중 아님)·Paste·IME Preedit/Commit(비어 있지 않음)·DeleteSurrounding(4880-4890), Cut(복사는 하고 4907), Backspace·Delete·Enter 키 동작(5020-5028)을 편집 없이 시도로만 알림(이전에는 `Err(ReadOnly)`가 `errors`로 가서 앱이 "native editor failed: ReadOnly" 기록). Tab·Outdent·단어/줄 시작 삭제·undo/redo는 원본처럼 시도가 아님(기존 동작 그대로) |
| `native/taide-native-editor/src/symbol-locations.rs` | `Kind::no_result_message(word)`(43): Monaco 5종 문구 |
| `native/taide-native-app/src/domains/editor.rs` | `State.message`(240). `show_document`: 편집기 전에 `close_on_escape`(6305, 색 선택기 Escape 처리 옆), 편집기 뒤 `read_only_attempt`면 `open(READ_ONLY_EDITOR)` 후 `show`(6450-6461, 색은 기존 `editor_code_action_colors.message_*` = `editorHoverWidget.*`·`inputValidation.infoBorder`). `consume_location_model`(3064-3080): hover가 아니고 결과 0개이며 요청 view가 본문(`source == owner`)이면 위치 세션을 닫고 `word_at`으로 단어를 구해 말풍선(peek 모드 포함, 이전에는 peek면 빈 peek, 이동이면 `FailureLog` "native symbol location not found"). `discard_editor_region`(5813): 그리기 panic 뒤 새 mount 때 말풍선도 제거 |
| `native/taide-native-app/src/editor-completion.rs`, `editor-completion-supply.rs` | Monaco `getWordAtPosition`과 같은 기존 `supply::word_at`를 `pub(crate)`로(가시성만, 2번째 사용처) |

단계 규칙: 문서 편집은 입력 단계(`input()`)에서만 거절 판정하고, 말풍선 상태는 앱 `editor_state` 소유(view별)이며 `show`는 `&EditorStore`만 읽습니다. `open`의 reveal 요청은 편집기 뒤 앱 적용 위치(read-only 시도) 또는 LSP 응답 처리(`consume_location_model`)에서만 합니다. 기존 단계 구조·`tab_content` 흐름은 바꾸지 않았습니다(좁은 추가).

### 3.2 작은 결정(원본에 가장 가까운 안)

- 시도 판정 위치: UI 입력 단계가 원본 `_executeCursorEdit`처럼 "편집 시도"를 알리고, 표시는 앱이 맡음(Go to와 같은 상태를 쓰기 위해). `EditorRequest`에 새 provider를 넣지 않아 24개 생성 지점을 건드리지 않음.
- 커서 변화 비교는 바이트가 아니라 (줄, 줄 안 바이트) — 위 줄 편집으로 바이트만 밀린 경우 원본처럼 닫지 않음.
- blur는 "focus가 있다가 없어지는" 전이로 판정(원본은 blur 이벤트). 열 때 focus가 없던 경우(팔레트 등) 원본처럼 닫지 않음.
- 그려지지 않은 프레임 뒤 닫기: 원본은 탭 전환 시 편집기 blur/model change로 닫힘.
- 요청 view가 peek 미리보기(`source != owner`)인 Go to 결과 없음은 그 편집기를 그리는 앱 경로가 없어 이전 기록을 유지(4절 1번).

### 3.3 범위 밖 최소 수정

- `native/taide-native-ui/tests/editor_surface.rs` `큰_document의_화면은_보이는_줄만_렌더하고_readonly_입력을_거절한다`: 읽기 전용 Paste의 기대 `errors == [ReadOnly]` → `errors.is_empty()`(거절은 그대로, 이제 오류가 아니라 시도로 알림. 시도 플래그는 새 `editor-message` 검사가 단언).
- `native/taide-native-ui/tests/editor-documentation.rs` 읽기 전용 입력 단계: `frame_expect_errors(.., &[ReadOnly])` → `frame` + `blocked.read_only_attempt` 단언(같은 이유).

## 4. 원본과 남은 차이·범위 밖

1. (editor-95 남은 것) 탭 본문 편집기 밖의 편집기 호스트는 말풍선을 띄우지 않습니다. git diff 보기(`domains/git.rs` 1209의 읽기 전용 가상 문서, 원본 `src/features/git/diff-view.tsx` 48 `readOnly: true`)에서의 입력 시도, peek 미리보기 편집기(`editor-locations.rs` 1934)의 입력 시도와 그 안의 Go to 결과 없음(앱은 이전처럼 기록). `EditorOutput.read_only_attempt`와 `Messages` API는 준비됐고, diff는 UI `diff-view.rs` 출력 전달과 git 영역 호출부 수정이 필요합니다.
2. 기존 코드 액션 "No code actions available" 말풍선(`UI/editor-code-actions.rs` 341-459)은 이번 위젯을 쓰지 않는 별도 구현입니다(fade 없음, 꼭짓점이 커서 x(원본 +4), 위 배치 판정이 화면 위 0px(원본 22px), 커서 3줄 판정이 앵커 기준). 같은 MessageController의 다른 소비처(rename `rejectReason`, paste edits 없음, symbol navigation)도 이번 범위 밖입니다. 통합은 별도 결정 대상으로 남깁니다.
3. Escape 우선순위: 말풍선 닫기는 본문 편집기보다 먼저(원본 weight 130)지만, 원본에서 더 높은 suggest(190)·rename 입력(199)·parameter hints(175)가 동시에 보일 때도 native는 말풍선을 먼저 닫습니다. 같은 프레임 색 선택기 Escape(앞서 처리)는 원본과 반대 순서. 둘 다 동시에 보이는 경우가 드물어 테스트 부채로 둡니다(재현: 쓰기 가능 문서에서 suggest를 연 채 F12 결과 없음 → Escape).
4. 접근성: 원본 `alert(message)`(aria live) 대응이 없습니다.
5. 포인터 대상 위치: 거터 위 포인터는 그 행 시작으로, 마지막 행 아래 빈 영역은 마지막 행으로 근사(원본 mouse target 규칙 일부만).

## 5. 검증

### 5.1 새 검사

UI egui 하네스(`native/taide-native-ui/tests/editor-message.rs`, 7개):
- `읽기전용_입력_입력은_편집없이_시도로만_알리고_tab_undo_이동은_시도가_아니다`: Text·Paste·Cut·Backspace·Delete·Enter·IME Preedit·Commit → 시도·오류 없음·문서 그대로, Tab·⌘Z·→·Copy → 시도 아님, 쓰기 가능 문서 입력은 시도 아님.
- `말풍선은_커서_줄_위에_화살표로_붙고_위에_자리가_없으면_아래에_붙는다`: 꼭짓점 (커서 x - 6 + 10, 줄 위) / 첫 줄은 아래 배치(줄 아래 + 8).
- `말풍선은_150ms에_나타나고_커서가_움직이면_100ms에_사라진_뒤_없어진다`: 불투명도 0 → 중간 → 1(150ms), 문구 Text shape, → 키로 닫힘 → 100ms 뒤 제거.
- `말풍선은_본문_blur에_닫히되_포인터가_위에_있으면_남고_escape는_편집기보다_먼저_닫는다`: blur 닫힘, 포인터가 위면 유지, Escape가 선택을 지우지 않고 말풍선만 닫음(두 번째 Escape는 편집기가 선택 해제).
- `말풍선은_포인터가_처음_움직인_줄_기준_3줄_범위를_벗어나면_닫힌다`: 첫 이동 줄 +3의 끝 줄은 줄 시작만 안쪽, 앵커 -3 아래로 나가면 닫힘.
- `말풍선은_그려지지_않은_프레임_뒤에_닫히고_새_말풍선이_바로_바꾸며_제거는_즉시_없앤다`.
- `이동_결과없음_문구는_monaco처럼_단어가_있으면_이름을_넣는다`: 5종 × 단어 있음/빈 단어/없음.

실제 App(`native/taide-native-app/src/application-editor-message-tests.rs`, 모듈 `application::domains::editor::editor_message_tests`, 경로 `eframe::App::ui` → `show_window` → `tab_content` → `show_document`, main.rs가 실행하는 것과 같은 `NativeApplication`):
- `실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다`: 읽기 전용으로 관찰된 CSS 파일에 입력 → 문서 그대로, `visible_text == "Cannot edit in read-only editor"`, 화면 Text shape, 불투명도 1, `FailureLog`에 ReadOnly 없음 → → 키로 닫힘·제거 → 선택 상태에서 Backspace로 다시 열고 Escape → 닫히고 선택 유지.
- `실제_app의_결과없는_정의_이동과_peek는_단어를_넣은_말풍선을_띄우고_기록하지_않는다`: 내장 CSS 공급자, `margin` 안에서 정의로 이동 → "No definition found for 'margin'"(화면 Text shape), 위치 세션 없음, "symbol location not found" 기록 없음 → `{` 뒤에서 정의 peek → "No definition found", peek 열리지 않음.
- 실패 먼저 확인: 두 연결 조건을 잠시 끈 빌드에서 두 검사 모두 실패(읽기 전용: `left: None`, 정의: "definition message" 대기 시간 초과)를 확인한 뒤 복구, `git diff --stat`로 되돌린 코드가 남지 않음을 확인.

### 5.2 실행한 명령과 결과 (target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor-defaults`, 모두 `--locked --offline`)

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 통과(기존 경고만: vendor egui, editor `fetch_update`, `tests/workbench.rs` unused mut) |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test editor-message --test editor_surface --test editor-documentation` | 7 + 88 + 14 passed |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_` | lib 297 passed, 통합 검사 바이너리 모두 통과, `snippet-parser`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다` 1건만 실패(worktree에 node_modules 없음 — bun oracle, 이 변경과 무관, 메인 병합 게이트 몫). 실패로 멈춘 뒤 남은 `snippet-session`(5 filtered)·`theme-portable` 3·`workbench` 52 passed(`--no-fail-fast -- --skip snippet_ --skip 설치된_monaco`) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(동결 remote-web 기존 경고만) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(기존 경고만: `is_applying`, `zen.rs`, `fixture_with_emmet_peek`) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- editor_message_tests --test-threads=2` | 2 passed(연결 끈 빌드에서는 2 failed) |
| `cargo test ... --lib -- string_audit editor_message_tests css_tests locations failure_log_tests selection_ranges_tests context_menu_tests editor_boundary_tests --test-threads=2` + 휴지통 검사 3개 `--skip` | 69 passed |
| `cargo test ... --lib -- startup_tests ide_selection_tests inlay_hints_tests code_lenses_tests code_actions_tests html_tests json_tests typescript_tests semantic_tokens_tests symbol_location_host ai_edit_tests --test-threads=2` + 휴지통 검사 3개 `--skip` | 94 passed |
| `cargo fmt --manifest-path native/taide-native-{app,ui,editor}/Cargo.toml -- --check` | 차이 없음(app·UI는 새 파일 형식 적용 뒤) |

실행하지 않은 것: 앱 lib 필터 없는 전체 실행과 통합 검사(메인 병합 게이트 몫), UI `snippet-parser`·`snippet-session` bun oracle(node_modules 없음).

## 6. 테스트 부채

- 4절 3번 Escape 우선순위(suggest·rename·parameter hints·색 선택기와 동시 표시): 재현 조건은 4절, 생략 이유는 동시 표시가 드묾, 남은 위험은 Escape 한 번에 다른 위젯 대신 말풍선이 닫힘, 실행 시점은 코드 액션 말풍선 통합(4절 2번) 때.
- 긴 문구 줄바꿈(창 폭 - 2×15px 넘는 문구)과 화면 오른쪽 끝 커서의 좌우 경계: 두 소비처 문구가 짧아 생략, `place_overlay`의 Page 경계 검사(`tests/editor_surface.rs`)가 덮음.

## 7. 수정(2026-12-01, 리뷰 반영)

리뷰 판정: 차단 0건, editor-95 partial은 적절. 과대 표현 1건(읽기 전용 거절 문구의 범위)과 비차단 항목(Go to 요청 실패, 코드 액션 말풍선 겹침 등)을 아래처럼 처리했습니다.

### 7.1 읽기 전용 거절 문구의 범위 정정

"읽기 전용 입력 거절이 `native editor failed: ReadOnly` 기록 대신 말풍선"은 Text(조합 중 아님)·Paste·Cut·IME Preedit/Commit/DeleteSurrounding·Backspace·Delete·Enter에만 맞습니다. Tab·Shift+Tab은 `UI/editor_surface.rs` 5265-5268 `KeyAction::Tab`/`Outdent`가 `tab_with_language`·`OutdentLines`의 `Err(ReadOnly)`를 그대로 `errors`에 넣고 앱이 `APP/domains/editor.rs` 6614에서 `native editor failed: ReadOnly`를 파일 로그로 남깁니다(이번 변경 전과 같음). 원본은 두 명령이 `EditorContextKeys.writable` precondition이라 실행되지 않아(시도 아님, 2.2절) 화면 표시가 없으므로 사용자에게 보이는 결과는 같습니다. 3.1절 표의 "Tab·Outdent … 기존 동작 그대로"가 이 기록 유지를 뜻합니다. 기능표 settings-78 비고와 15 문서의 같은 문장도 이 범위로 고쳤습니다.

### 7.2 리뷰 반박: Go to 요청이 LSP 오류로 끝나는 경우

리뷰 주장: "LSP 오류 응답이면 원본은 결과 없음 말풍선, native는 `accept`의 `Err` 분기에서 기록만". 실제 코드로 확인한 결과 LSP 오류 응답은 `Err` 분기에 오지 않고 이미 말풍선이 뜹니다.

- 원본: `goToSymbol.js` 23-33 `getLocationLinks`가 provider별 오류를 `onUnexpectedExternalError` 후 `undefined`로 삼켜 빈 결과 → `goToCommands.js` 109-115 말풍선. 원본 provider(`src/shared/lib/lsp/adapters/definition.ts` 28-41)는 `client.request` 오류를 그대로 throw.
- native: `APP/lsp-symbol-locations.rs` 71(references)·128(정의 계열)의 `.ok()?`가 provider별 오류를 그 group 없음으로 삼키고(`wait_for_phase` 실패 43도 같음), 응답은 `Ok(Response { groups: [] })` → `editor_locations.accept`가 빈 모델 → `consume_location_model`의 결과 0개 분기 → 말풍선. 기존 bridge 검사 `lsp::symbol_location_tests::실제_child의_빈_null_오류_형식오류_미지원은_요청별로_격리된다`가 `--native-locations-error`에서 group 0개·빈 모델을 단언합니다.
- `accept`의 `Err` 분기에 오는 것은 `Failure::Cancelled`(새 요청·편집으로 취소, 원본도 `goToCommands.js` 97-99 `cts.token.isCancellationRequested`면 말풍선 없이 끝), `TransportClosed`(작업 감독자가 spawn을 거절 = 종료 중), 결과 뒤 URI 변환의 native 가드(`MalformedRequest`·`DocumentNotOpen`)뿐이라 원본 결과 없음 표면에 대응하지 않습니다.
- 새 실제 App 검사 `editor_message_tests::실제_app의_lsp_정의_요청이_서버_오류로_끝나도_원본처럼_단어를_넣은_결과없음_말풍선을_띄운다`: rust-analyzer mock `--native-locations-error`(정의 요청에 -32603)로 연 `.rs` 탭에서 `helper` 안 정의 이동 → "No definition found for 'helper'" 말풍선, 위치 세션 없음, `symbol locations failed` 기록 없음. 코드 변경 없이 처음부터 통과(반박 근거).

### 7.3 끌기와 말풍선

- editor-94 수정(selection-dnd QA 7.1 2b)으로 이 말풍선의 직전 프레임 노드가 편집기 `overlay_widgets`로 넘어가, 원본 content widget처럼 텍스트 끌기가 그 위를 무시하고 놓기도 무효입니다(실제 App `editor_drag_drop_tests::실제_app의_말풍선_위로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다`).
- 새로 찾은 차이(테스트 부채): 원본은 편집기에서 시작한 마우스 누름 동작 중 `onMouseMove`를 내지 않아(`mouseHandler.js` 184-187) 끌기 중에는 ±3줄 이탈로 닫히지 않습니다. native `Message::leaves_mouse_lines`(`UI/editor-message.rs` 128-164)는 누름 중에도 포인터 이동을 봅니다. 재현: 말풍선이 열린 채 선택 안을 눌러 4줄 이상 떨어진 곳으로 끌기 → native만 닫힘. 생략 이유: 말풍선이 열린 채 선택 안에서 끌기를 시작하는 경우가 드묾. 남은 위험: 끌기 중 말풍선이 먼저 사라짐(놓기 결과는 같음). 실행 시점: 코드 액션 말풍선 통합(4절 2번) 때 함께.
- 기존 코드 액션 말풍선과 새 말풍선이 같은 커서에서 동시에 열려 겹칠 수 있는 점(원본은 MessageController 하나가 교체)은 4절 2번 통합 결정에 포함되며 메인 결정 항목으로 남깁니다.

### 7.4 실행한 명령(target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor-defaults`, 모두 `--locked --offline`)

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet ... native/taide-native-app ... --lib -- editor_message_tests editor_drag_drop_tests 실제_외부_삭제로 실제_옮기기_전 --test-threads=2` | 8 passed |
| `cargo test --quiet ... --lib -- application::file_loading_tests application::preview_tests application::explorer_search_tests application::missing_draft_tests failure_log_tests string_audit editor_message_tests editor_drag_drop_tests editor_boundary_tests --test-threads=2` + 휴지통 검사 3개 `--skip` | 48 passed |
| `cargo test --quiet ... --lib -- rename retarget find locations context_menu_tests sticky_definition_tests view_state_tests observ --test-threads=2` + 휴지통 검사 3개 `--skip` | 66 passed |
| `cargo test --quiet ... native/taide-native-app ... --test disk -- --test-threads=2` | 2 passed(`Reply::ObservedFile` 필드 추가의 통합 검사 영향 확인) |
| UI·remote-web·fmt·check | selection-dnd QA 7.4절 |

실행하지 않은 것: 앱 lib 필터 없는 전체 실행과 나머지 통합 검사(메인 병합 게이트 몫), UI `snippet-parser`·`snippet-session` bun oracle(worktree에 node_modules 없음, 이번 변경과 무관).
