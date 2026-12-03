# boundary-4 lane 2/2 message-bubble: 커서 위치 안내 말풍선의 남은 연결 (editor-95)

> 작성일: 2026-12-03 · lane `lane/boundary-4`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-4`, 기준 커밋 `3a105747`, 커밋하지 않음) · target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-4` · 근거: 기능표 editor-95 비고의 "남은 것", `2026-12-01-native-lane-editor-defaults-message-bubble.md`(위젯 규칙, 4절 남은 범위), `docs/acknowledge/2026-12-01-native-editor-original-defaults.md`, 이 lane 지시의 메인 채택 결정 1~8, 1/2 묶음 QA `2026-12-03-native-lane-boundary-4-leftovers-verdict.md`

## 1. 대상과 결과

| ID | 이전 판정 | 이번 판정 | 요지 |
| --- | --- | --- | --- |
| editor-95 | partial | complete | 남은 네 연결(diff 읽기 전용 side, peek 내장 편집기, 코드 동작 안내 통합, aria alert)을 구현하고 UI 하네스와 실제 App 검사로 확인 |

이 묶음은 1/2 묶음(leftovers-verdict)의 미커밋 변경 위에서 이어 작업했습니다. 같은 파일(`diff-view.rs`, `editor_surface.rs`, `editor-locations.rs`, `domains/editor.rs`, `application-tab-boundary-tests.rs`)에 두 묶음의 변경이 함께 있고, 아래 4절과 10절은 이 묶음 몫만 적습니다.

## 2. 원본 동작 근거 (Monaco 0.56, `/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs`)

1. diff 보기의 각 side: `browser/widget/diffEditor/components/diffEditorEditors.js` 75-92 `_createLeftHandSideEditor`·`_createRightHandSideEditor` → `_constructInnerEditor` → `_createInnerEditor`(standalone은 `StandaloneCodeEditor`)이고, `browser/widget/codeEditor/codeEditorWidget.js` 229-233은 `codeEditorWidgetOptions.contributions`가 없으면 `EditorExtensionsRegistry.getEditorContributions()` 전체를 씁니다. 그래서 두 side 모두 `MessageController`와 `ReadOnlyMessageController`(`contrib/readOnlyMessage/browser/contribution.js` 11-34)를 가진 code editor이고, 원본 side(`originalEditable` 기본 false, `diffEditorEditors.js` 124)와 TAIDE `src/features/git/diff-view.tsx`의 `readOnly: true` 수정 side는 편집 시도에 "Cannot edit in read-only editor"를 그 side의 커서에 띄웁니다. 이 문구는 `isSimpleWidget`이 아닌 code editor의 것입니다.
2. peek 내장 편집기: 같은 contribution 목록을 가진 내장 code editor이므로 읽기 전용 편집 시도와 Go to 결과 없음(`contrib/gotoSymbol/browser/goToCommands.js` 109-115, 요청한 편집기 `editor`의 `MessageController`)이 그 내장 편집기 위에 뜹니다. peek가 닫히면 내장 편집기가 dispose되어 말풍선도 닫힙니다(`messageController.js` 77 `onDidDispose`).
3. 코드 동작 안내: `contrib/codeAction/browser/codeActionController.js` 186(자동 적용 대상이 비활성이면 그 `disabled` 사유), 195(결과가 없거나 쓸 수 있는 것이 없으면 `notAvailableMessage`, 예: "No code actions available")가 모두 `MessageController.get(this._editor)?.showMessage(.., trigger.context.position)`입니다. 별도 말풍선이 아니라 같은 컨트롤러이므로 위치·fade·닫힘 규칙이 같고 한 편집기에 하나만 보입니다. 그리고 122 `manualTriggerAtCurrentPosition`은 수동 요청을 시작하기 전에 `closeMessage()`(fade out)를 부릅니다.
4. aria alert: `messageController.js` 49-50 `showMessage`가 먼저 `alert(message)`를 부릅니다. `base/browser/ui/aria/aria.js` 15-56: `role="alert"`·`aria-atomic` 컨테이너 둘을 두고, 직전과 같은 문구면 다른 컨테이너에 넣어 다시 읽히게 합니다(#99466). 컨테이너는 standalone 편집기 생성 때 놓입니다(`standalone/browser/standaloneCodeEditor.js`의 `setARIAContainer`).

## 3. 메인 채택 결정과 이 묶음의 단계

- 결정 1(입력 → 그리기 → 적용): 편집 시도는 각 편집기의 입력 단계 출력 `EditorOutput.read_only_attempt`로 알고, 말풍선을 여는 것(view 소유 말풍선 상태와 중앙 reveal 요청)은 그 편집기 그리기가 끝난 뒤 경계 밖에서, 말풍선 그리기는 경계 안 조각에서 합니다. 텍스트 편집기 본문(editor-defaults lane)과 같은 형태입니다.
- 결정 3·4: 말풍선 그리기는 그 pane의 `(Region::EditorArea, pane)` 경계에 합류합니다. diff는 chrome 조각 안, peek는 새 조각 `editor.peekMessage`(`PREVIEW_MESSAGE_PAINT_POINT`). panic pass는 출력을 버리고, diff 말풍선 상태(diff `State`, egui temp)는 그 pass가 저장되지 않아 새 mount가 말풍선 없이 시작하며, peek 말풍선은 peek가 닫힐 때 함께 지워집니다. store는 유지됩니다.
- 결정 5: panic이 없을 때 더한 비용은 diff side마다 `close_on_escape` 1회와 말풍선 맵 조회, peek에서 조각 `catch_unwind` 1회입니다. `Messages`는 diff `State`를 egui temp에 두기 위해 `Clone`이 되었고 그 복제는 열린 말풍선 수(보통 0~2개)만큼입니다. 문서·결과 목록 복제는 없습니다.
- 결정 6·7: 기존 경계 검사의 기대값은 바꾸지 않았고, 경계와 함께 보는 실제 App 검사는 `application-tab-boundary-tests.rs` 끝에 두었습니다.
- 결정 8: 새 사용자 문구 없음. 문구는 원본 Monaco 영어 그대로인 기존 상수·함수(`editor_message::READ_ONLY_EDITOR`, `Kind::no_result_message`, `Command::unavailable_message`, LSP `disabled.reason`)만 씁니다(editor-defaults QA 2.2 지역화 근거). `string_audit` 통과.

## 4. 구현

### 4.1 diff 읽기 전용 side (UI `native/taide-native-ui/src/diff-view.rs`, 앱 `git-diff.rs`)

- `Colors.message`(`editor_message::Colors`)를 더했고 앱 `git_diff::Appearance`가 기존 코드 동작 색(`editorHoverWidget.*`, `inputValidation.infoBorder`)으로 채웁니다. 이 한 곳이 Diff 탭·ClaudeDiff·파일 이력 drawer·충돌 비교 대화상자의 공통 색입니다.
- diff `State.messages: Messages`(diff 기억과 같이 egui temp, 그 diff가 끝까지 그린 pass에만 저장).
- `show_side`: side 편집기 앞에서 `close_on_escape`(입력 단계, 편집기보다 먼저 Escape), side 편집기(입력 → 그리기 조각) 뒤 `read_only_attempt`면 그 side view에 `open(READ_ONLY_EDITOR)`.
- `show_messages`: 좌우·inline 두 branch의 chrome 조각 끝에서 그 side의 geometry와 focus로 `Messages::show`. 그래서 그리기는 chrome 조각(`CHROME_PAINT_POINT`)과 같은 경계 안입니다.
- 앱 호출부(`domains/git.rs`의 `paint_surface`)는 바꿀 것이 없었습니다(UI 출력 전달이 diff 안에서 끝남). 지시문의 "호출부는 domains/git.rs" 와 다른 점입니다.

### 4.2 peek 내장 편집기 (앱 `native/taide-native-app/src/editor-locations.rs`, `domains/editor.rs`)

- `State.messages: Messages`(peek 내장 편집기들의 말풍선). `State::close`가 그 peek의 미리보기 view 말풍선을 지웁니다(원본 dispose).
- `render_preview`: 내장 편집기 앞 `close_on_escape`(미리보기 본문 id), 편집기 뒤 `read_only_attempt`면 `open(READ_ONLY_EDITOR)`, 코드 동작 안내(4.3)도 여기서 `open`. 그리기는 context menu 조각 뒤 새 조각 `JoinedBoundary::join(.. messages.show ..)` + `PREVIEW_MESSAGE_PAINT_POINT`. 말풍선 노드는 내장 편집기 `overlay_widgets`에 넣어(editor-94와 같은 규칙) 끌기가 그 위를 무시합니다.
- `Provider::preview_input_active`: 미리보기 말풍선이 보이면 peek가 Escape를 가져가지 않습니다(이전 `message_visible` 자리, Escape는 말풍선만 닫고 peek는 남음).
- `consume_location_model`의 결과 0개: 요청 view가 peek 미리보기(`source != owner`)여도 이제 `FailureLog` 대신 `editor_locations.messages`에 `no_result_message`를 엽니다(본문 요청은 이전처럼 `editor_state.message`). editor-defaults QA 3.2 마지막 줄의 "미리보기 요청만 기록 유지"를 닫았습니다.

### 4.3 코드 동작 안내 통합 (UI `editor-code-actions.rs`·`editor_surface.rs`, 앱 `editor-code-actions.rs`·`editor-code-actions-controller.rs`·`domains/editor.rs`)

- UI 코드 동작 위젯의 자체 말풍선(공개 `Message`, `Provider::message`, `message_id`, `State::reveal_message`·`show_message`, 상수 6개, `message_token`)과 `editor_surface.rs`의 그 Escape 우선 처리·reveal 호출을 지웠습니다. 위젯은 전구와 메뉴만 그립니다.
- 앱 `State::message`는 문구(`&str`)만 돌려주고, 새 `take_message`가 그 문구를 꺼내 넘깁니다. 꺼낸 뒤의 요청 상태(`menu_open = false`, `message = None`)는 이전 말풍선 닫힘(`close`의 받은 요청 분기)과 같습니다. 텍스트 편집기 본문(`show_document`, 읽기 전용 시도 처리 바로 뒤)과 peek 내장 편집기(`render_preview`)가 각 `Messages::open`으로 넘깁니다. 위치는 `open`이 주 커서 head를 쓰고, 안내가 남아 있는 동안은 `describes`가 요청 때 선택과 같음을 보장하므로 원본 `trigger.context.position`과 같습니다.
- 컨트롤러 keymap의 "안내가 보이면 Escape를 가져감" 분기를 지웠습니다. Escape는 이제 `Messages::close_on_escape`가 편집기보다 먼저 가져갑니다(원본 `leaveEditorMessage`).
- 수동 요청 시작의 닫기(원본 122): 새 `Messages::close(view)`(다음 그리기부터 100ms fade, 바로 `visible_text`가 없음 = 원본 `_visible.reset()`)를 `request_editor_code_actions_from_source`에서 `begin`이 요청을 시작했을 때(`Ok(true)`) 요청 view의 말풍선 저장소(본문 = `editor_state.message`, peek = `editor_locations.messages`)에 부릅니다. 이전 native에서는 새 요청이 entry를 바꿔 옛 안내가 바로 사라졌으므로, 통합 뒤에도 옛 말풍선이 새 요청 동안 남지 않게 하는 데 필요합니다. 읽기 전용 거절(`Err(ReadOnly)`)은 원본 precondition(`writable`)처럼 요청도 닫기도 없습니다.
- `Messages`의 blur 판정에 `ui.is_enabled()`를 더했습니다. 이전 코드 동작 말풍선은 `Ui`가 비활성(모달 등)이면 닫혔고, 원본에서는 그때 편집기 text focus를 잃어 blur로 닫히므로 같은 결과입니다(기존 검사 `커서_안내는_비활성화와_창_본문_포커스_상실로_회수한다`의 의도 유지).
- 결과: 안내와 읽기 전용·Go to 말풍선이 한 편집기에 하나만 보이고(원본 MessageController 하나), 이전 별도 구현의 차이(fade 없음, 꼭짓점 x, 위 배치 판정 0px, ±3줄 기준)는 `Messages`의 원본 규칙으로 바뀌었습니다(editor-defaults QA 4절 2번 닫힘). 말풍선 노드가 편집기 `overlay_widgets`에 들어가므로 editor-94 비고의 "코드 액션 말풍선 위 끌기"도 같은 규칙입니다.

### 4.4 aria alert (UI `native/taide-native-ui/src/editor-message.rs`)

- `Messages::show`가 말풍선이 보이고 닫히는 중이 아닐 때 AccessKit 노드(`Role::Alert`, `Live::Assertive`, label = 문구, bounds = 말풍선 상자)를 냅니다. 닫힘(fade 시작)부터는 내지 않습니다.
- 같은 view의 말풍선을 바꾸는 `open`은 두 노드 id를 번갈아 써서(`ALERT_SALTS`, `Messages::alert_id(view)`) 같은 문구가 연달아 와도 새 노드로 다시 알립니다(원본 두 컨테이너).

### 4.5 검사 쪽 변경(기존 검사의 의도 유지)

- UI `tests/editor-code-actions.rs` 2건: 위젯의 말풍선 API가 없어져 fixture가 `Messages`를 소유하고 같은 단언(화면 안 배치, 메뉴 focus 없음, Escape가 선택 없이 닫고 본문 입력은 다음 frame에 적용, 비활성·창 blur·본문 focus 상실로 닫힘)을 `Messages`로 확인합니다. `actions.closed` 기대가 1 → 0이 된 것은 Escape가 이제 위젯 provider가 아니라 말풍선을 닫기 때문입니다(요청은 이미 넘겨준 상태). "말풍선은 하나만 그림" 단언을 더했습니다.
- 앱 `application-code-actions-tests.rs` 2건, `editor-code-actions-tests.rs` 1건(`message`가 `&str`), `application-typescript-tests.rs` 1건: 안내 확인을 `Messages::visible_text`로 바꿨습니다. 단언 대상(문구, Escape 뒤 닫힘, 입력 보존, peek 유지)은 그대로입니다.
- 비공개 test helper에 붙었던 `///`(`message_alert`) 1곳은 04-rules 1.1에 맞게 지웠습니다.

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-4`를 붙였습니다(표에서는 생략). `…`는 `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-4/native`입니다. 앱 lib 검사는 `--test-threads=2`와 휴지통 검사 3개 `--skip`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection`(최종) | 통과, 경고는 기존 것(vendor `f32::EPSILON`, editor `fetch_update`, `tests/workbench.rs` 2248) |
| 앱 `cargo check --quiet --manifest-path …/taide-native-app/Cargo.toml --all-targets --features inspection`(최종) | 통과, 경고는 기존 것(`is_applying`, `zen.rs` 543, `fetch_update`, vendor) |
| remote-web `cargo check --quiet --manifest-path …/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 소스의 기존 것 |
| UI `cargo test --features native-host,inspection --test editor-message --test editor-code-actions --test diff-view` | 11 + 13 + 43 통과 |
| UI `cargo test --features native-host,inspection --lib --test editor-boundary-popups --test editor-boundary --test editor-locations --test editor-find --test editor-context-menu --test editor-context-menu-widget --test editor_surface --test workbench --test editor-completion --test editor-documentation --test editor-rename --test editor-code-actions --test editor-inlay-hints --test editor-code-lenses --test diff-view --test editor-message --test editor-drag-drop -- --skip snippet_`(최종) | 735 통과, 실패 0(lib 382, diff-view 43, editor-boundary 5, editor-boundary-popups 9, editor-code-actions 13, editor-code-lenses 4, editor-completion 36, editor-context-menu-widget 9, editor-context-menu 13, editor-documentation 14, editor-drag-drop 12, editor-find 16, editor-inlay-hints 3, editor-locations 15, editor-message 11, editor-rename 6, editor_surface 88, workbench 56) |
| `cargo build --example native-lsp-mock` | 통과 |
| 앱 lib `editor_message_tests code_actions_tests 말풍선 읽기전용 typescript_tests::실제_app_ts_빠른수정 editor_drag_drop_tests string_audit`(최종 코드, 그 뒤 바뀐 것은 rustfmt 줄바꿈뿐이고 앱 `cargo check --all-targets`로 확인) | 36 통과, 실패 0(`string_audit` 2건 포함, 새 사용자 문구 없음) |
| 앱 lib `tab_boundary_tests editor_boundary_tests error_boundary locations peek find 찾기 context_menu rename completion hover documentation definition inlay diff git_history domains::git::editor_tests 충돌 claude failure_log_tests selection_ranges code_lenses editor_colors editor_links symbol_location css_tests html_tests`(4.4의 alert id 교대와 rustfmt 줄바꿈 전 코드) | 410 통과, 실패 0(75.21초) |
| 실패 먼저: 4.3 닫기 두 줄을 잠시 `Ok(_) => ()`로 되돌린 빌드에서 앱 lib `실제_app의_수동_수정을_다시_요청하면` | 1 실패(`phase=closed-before-response` 대기 시간 초과: 옛 안내가 새 요청 동안 보임). 되돌린 뒤 위 36건 실행에서 통과 |
| `cargo fmt -- --check`(UI, 앱) | 새 코드 줄바꿈 차이를 rustfmt 출력대로 Edit로 고친 뒤 둘 다 통과 |

실행하지 않은 것: 필터 없는 앱 전체 lib·통합 검사(메인 병합 게이트), UI `snippet_` 검사(worktree에 node_modules 없음, 이 묶음과 무관), `tests/explorer-delete.rs`(지시로 제외). 410건 실행 뒤의 변경은 UI `Messages`의 alert id 선택과 rustfmt 줄바꿈뿐이며, 그 뒤 UI 735건과 앱 말풍선 36건을 다시 실행했습니다. 리뷰 반영 뒤 최종 코드로 410건·36건 필터를 합친 앱 lib 묶음을 다시 실행했습니다(11절, 454 통과).

### 5.1 새 검사와 완료 조건 대응

| 완료 조건 | UI 하네스 | 실제 App(`eframe::App::ui`/`logic` 경로) |
| --- | --- | --- |
| diff 읽기 전용 side 시도 | `tests/diff-view.rs` `읽기전용_side에_입력하면_그_side_커서에_원본_문구_말풍선과_alert를_띄우고_escape와_새_mount에_닫는다`(좌우·inline: 문서 그대로, 말풍선 1개와 alert, 클릭 위치를 덮는 상자, Escape 닫힘, chrome 조각 panic pass에 말풍선·alert 없음, 재시도 새 mount는 말풍선 없음) | `tab_boundary_tests::실제_app의_diff_탭_읽기전용_side에_입력하면_그_side_커서에_원본_문구_말풍선과_alert를_띄우고_escape로_닫는다`(작업트리 Diff 탭, 가상 문서 그대로, `ReadOnly` 기록 없음, Escape 닫힘) |
| peek 내장 편집기 시도·Go to 결과 없음 | (위젯 규칙은 editor-message 검사) | `tab_boundary_tests::실제_app의_peek_내장_편집기에서_읽기전용_편집을_시도하면_그_편집기에_말풍선을_띄우고_escape는_말풍선만_닫으며_그리기_panic은_말풍선과_peek를_함께_내린다`(꼭짓점이 미리보기 본문 안, 본문 말풍선 없음, Escape는 말풍선만, `editor.peekMessage` 주입 → 왼쪽 pane fallback·peek 닫힘·말풍선 제거, 재시도 뒤 없음), `editor_message_tests::실제_app의_peek_내장_편집기_요청이_결과없이_끝나면_그_내장_편집기에_말풍선을_띄우고_peek를_남기며_기록하지_않는다` |
| 코드 동작 안내의 통합 말풍선 | `tests/editor-code-actions.rs` 2건(4.5), `tests/editor-message.rs` `소비처가_닫은_말풍선은_바로_보이지_않고_다음_그리기부터_100ms에_사라지며_새_말풍선이_바로_바꾼다` | `code_actions_tests::실제_app의_빈_미지원_수정은_..`, `..비활성_자동수정_안내는_본문과_peek에서_..`(본문과 peek 각 `Messages`), 새 `실제_app의_수동_수정을_다시_요청하면_이전_안내_말풍선을_바로_닫고_응답의_안내로_다시_연다`, `typescript_tests::실제_app_ts_빠른수정..` |
| alert 노드 | `tests/editor-message.rs` `말풍선은_보이는_동안_문구를_담은_assertive_alert_노드로_알리고_닫히면_내린다`, `같은_문구로_바뀐_말풍선은_다른_alert_노드로_옮겨_다시_알린다`, `말풍선은_편집기_ui가_비활성화되면_본문_blur처럼_닫힌다` | 위 diff·peek App 검사가 `accesskit_update`에서 `Role::Alert` + 문구 노드와 그 상자를 단언 |

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → `NativeShell::show` → `pane_tree` leaf → `tab_content` → (가) `show_diff_tab` → `paint_surface` → `diff_view::show_bounded` → `show_staged` → `show_side`(시도·열기) → chrome 조각 `show_messages`, (나) `show_document` → `show_mounted_document` → `show_request_bounded` 적용 단계 → `editor_locations::State::paint` → `render_preview`(시도·안내 열기, `editor.peekMessage` 조각), (다) 같은 `show_document`의 `take_message` → `editor_state.message.open`, keymap Cmd+. → `HostCommand::Editor(Command::CodeActions)` → `request_editor_code_actions_from_source` → `Messages::close`.

실패 검사 먼저: 4.3 닫기는 위 표처럼 실제로 실패를 확인했습니다. 나머지는 이 묶음 앞 작업자가 검사와 구현을 같이 썼고, 구현 전 코드에서는 (1) diff에 말풍선 상태·그리기가 없고 `Colors.message`가 없어 diff 검사가 컴파일되지 않으며, (2) peek 미리보기 시도는 `read_only_attempt`를 아무도 읽지 않고 Go to 결과 없음은 `source == owner` 조건으로 기록만 해 두 App 검사의 대기가 시간 초과하고, (3) 코드 동작 안내는 `Messages`가 아니라 위젯 `Area`라 `visible_text` 단언이 실패하며, (4) alert 노드와 `Messages::alert_id`·`close`가 없어 UI 검사가 컴파일되지 않습니다(코드로 확인).

## 6. 원본과 다르게 둔 점(근거)

1. alert 노드는 말풍선이 닫히기 시작하면 내립니다. 원본 컨테이너는 다음 알림까지 문구를 남기지만 화면 밖 숨은 노드라 다시 읽지 않으므로 들리는 결과는 같습니다. 원본 컨테이너는 문서 전역 하나(쌍)이고 native는 편집기 view별입니다.
2. 원본 `alert`는 `showMessage` 순간 한 번이고 위젯 위치와 무관합니다. native는 말풍선이 그려진 frame(커서 줄이 보일 때)에만 노드를 냅니다. `open`이 커서 줄을 중앙 reveal하므로 보통 다음 frame에 그려집니다.
3. diff side의 말풍선 열기(중앙 reveal 요청)는 그 side 그리기 직후, chrome 조각 전에 합니다. chrome 조각이 panic하면 그 reveal 요청은 store에 남고 말풍선 상태는 diff `State`와 함께 버려집니다. 텍스트 편집기 본문 연결(읽기 전용 열기 뒤 chrome 조각들)과 같은 형태이고, 같은 frame에 말풍선을 그리기 위한 선택입니다(키 입력의 결과는 같은 frame, 메인 결정 5).
4. 코드 동작 수동 요청의 닫기는 native `begin`이 요청을 시작했을 때만 합니다. 원본 precondition(`writable && hasCodeActionsProvider`)과 달리 native는 공급자가 없어도 빈 응답 안내를 보이는 기존 동작(`공급자가_없어도_수동_수정의_빈_응답을_표시할_수_있다`)이 있어, 그 경우에도 닫고 새 안내로 바꿉니다.
5. 코드 동작 안내 문구의 열기는 응답 처리(`poll`) 때가 아니라 그 편집기의 다음 그리기 pass에서 `take_message`로 합니다. 응답은 `logic`에서 받고 같은 frame의 `ui`에서 열리므로 화면 결과는 같습니다.

## 7. 판정

- editor-95: complete.
- 근거: 기능표 "남은 것" 세 가지(git diff 보기·peek 미리보기 편집기 호스트 연결, 코드 액션 말풍선 통합, aria alert)가 구현되어 실제 App 경로에 있고 자동 검사가 있습니다(5.1). 말풍선 그리기는 각 pane 편집기 영역 경계 안 조각입니다.
- 검사 범위(11절 1): 실제 App 검사는 Diff 탭 읽기 전용 side, peek 내장 편집기(읽기 전용 시도·Go to 결과 없음·코드 동작 안내), 텍스트 편집기 본문의 코드 동작 안내·재요청 닫기에 한정됩니다. ClaudeDiff 원본 쪽·파일 이력 drawer·충돌 비교 대화상자의 읽기 전용 side는 같은 UI `show_side`·chrome 조각 코드를 UI 하네스(좌우·inline)로만 확인했습니다. aria alert는 AccessKit 노드 단언까지이고 실제 낭독은 확인하지 않았습니다. Escape 우선순위 동시 표시와 peek 안 코드 동작 재요청 닫기도 자동 검사가 없습니다. 이 넷은 8절 부채이고, 구현이 빠진 곳이 아니라 호스트별 검사 범위라 판정을 바꾸지 않습니다.
- 남은 범위: 이 행의 구현 범위에는 없습니다. 8절 테스트 부채와 메인 병합 게이트(필터 없는 앱 전체 검사, UI `snippet_` 검사)가 남습니다.

## 8. 테스트 부채

1. ClaudeDiff 원본 쪽·파일 이력 drawer·충돌 비교 대화상자 diff의 읽기 전용 side 시도: 같은 UI `show_side`·chrome 조각 코드이고 UI 검사(좌우·inline)와 Diff 탭 App 검사가 덮습니다. 조건: 각 호스트에서 원본 side에 입력. 위험: 낮음(호스트별 차이는 색과 경계 key뿐). 시점: 해당 호스트를 다시 다룰 때.
2. editor-defaults QA 6절의 Escape 우선순위(suggest·rename·parameter hints·색 선택기와 동시 표시)와 7.3의 누름 중 ±3줄 이탈 닫힘: 그 QA가 "코드 액션 말풍선 통합 때" 실행하기로 적은 항목입니다. 이번 통합으로 코드 동작 안내도 같은 규칙을 따르게 됐지만 동시 표시 조합 검사는 만들지 않았습니다. 재현: 쓰기 가능 문서에서 suggest를 연 채 Cmd+.로 "No code actions available" → Escape. 위험: Escape 한 번에 suggest 대신 말풍선이 닫힘(원본 가중치: `suggestController.js` 684 `hideSuggestWidget` = EditorContrib + 90, `messageController.js` 116 `leaveEditorMessage` = EditorContrib + 30이라 원본은 suggest가 먼저). 코드 동작 안내가 같은 경로를 쓰게 되어 노출이 조금 커졌습니다. peek 찾기 위젯이 보일 때 find 입력이 말풍선 닫기보다 앞서는 것은 바깥 편집기와 같은 순서입니다. 시점: Escape 우선순위를 다시 다룰 때.
3. peek 내장 편집기 안 코드 동작 수동 재요청의 닫기(`editor_locations.messages.close`): 본문 쪽 App 검사만 있고 peek 쪽은 같은 함수의 다른 분기입니다. 위험: 낮음.
4. 실제 스크린 리더 낭독: AccessKit 노드 단언까지만 자동 검사입니다. 시점: 사용자 실기 체크시트.

## 9. 범위 밖 최소 수정

- 없음. 지시문의 "호출부 domains/git.rs"는 바꿀 필요가 없었습니다(4.1).

## 10. 병합 주의

| 파일 | 이 묶음이 바꾼 것 |
| --- | --- |
| UI `src/editor-message.rs` | `Colors`에 `PartialEq`와 `From<editor_code_actions::Colors>`, `Message`·`Messages`에 `Clone`, `Message.alert`·`is_close_requested`, `ALERT_SALTS`, `close`, `alert_id`, blur 판정의 `ui.is_enabled()`, `show`의 alert 노드 |
| UI `src/diff-view.rs` | import, `Colors.message`, `State.messages`, `show_side`의 `close_on_escape`·`open`과 인자, `show_messages`, 두 chrome branch 끝의 `show_messages` 호출 |
| UI `src/editor-code-actions.rs` | 자체 말풍선 삭제(4.3), `Colors` 말풍선 필드 문서 |
| UI `src/editor_surface.rs` | 코드 동작 말풍선의 reveal·Escape 분기 삭제, `show_code_actions` 호출의 `font` 인자 삭제 |
| UI `tests/diff-view.rs`·`editor-message.rs`·`editor-code-actions.rs` | 5.1 검사, 4.5 |
| 앱 `src/git-diff.rs` | `Colors.message` 한 줄 |
| 앱 `src/editor-code-actions.rs`·`editor-code-actions-controller.rs` | `message` 반환형, `take_message`, `message_visible`·`Provider::message`·Escape 분기 삭제 |
| 앱 `src/editor-locations.rs` | 상수 `PREVIEW_MESSAGE_PAINT_POINT`, `State.messages`, `close`의 말풍선 제거, `preview_input_active`, `render_preview`의 `overlay_widgets`·`close_on_escape`·열기·말풍선 조각 |
| 앱 `src/domains/editor.rs` | `request_editor_code_actions_from_source`의 닫기, `consume_location_model`의 미리보기 분기, `show_document`의 `take_message`·`Colors::from` |
| 앱 검사 `application-tab-boundary-tests.rs`(끝, 1/2 묶음 검사 뒤) · `application-editor-message-tests.rs`(끝, 11절의 helper `preview_definition_request`와 검사 1건) · `application-code-actions-tests.rs`(끝과 4.5) · `editor-code-actions-tests.rs` · `application-typescript-tests.rs` | 5.1, 4.5, 11절 |

## 11. 수정(boundary-4 lane 리뷰 반영, 2026-12-03)

리뷰 결과: 차단 0건, 이 묶음 몫 과대 판정 2건과 비차단 3건. 판정(complete)은 유지합니다.

### 11.1 과대 판정

1. 7절의 "실제 App 경로 + 자동 검사로 확인": 리뷰가 맞습니다. 호스트별 App 검사는 Diff 탭과 peek(본문 코드 동작 포함)뿐이고 8절 부채 4건이 남습니다. 7절에 검사 범위 문단을 더해 "App 검사로 확인"의 범위를 적었습니다. 남은 호스트는 같은 `show_side`·chrome 조각 코드를 공유하고 호스트별 차이는 색(`git_diff::Appearance` 한 곳)과 경계 key뿐이라 위험이 낮습니다(8절 1).
2. 5절 410건이 alert id 교대·rustfmt 전 코드였던 점: 최종 코드로 410건·36건 필터와 `auxiliary_window_tests shell_dialogs`를 합친 앱 lib 묶음을 다시 실행해 454 통과, 실패 0(87.81초)입니다(휴지통 검사 3개 `--skip`, `--test-threads=2`). 1/2 묶음 5절 필터 가운데 빠진 `markdown breadcrumb code_actions`도 75 통과입니다(1/2 QA 10.5). 필터 없는 앱 전체 lib·통합 검사와 UI `snippet_`는 여전히 메인 병합 게이트 몫입니다.

### 11.2 비차단 항목

1. [로그] `consume_location_model`의 미리보기 분기가 떨어진 view에 `open`을 불러 `NotFound` 경고를 남길 수 있다: 리뷰 반박입니다. 응답 경로(`domains/editor.rs` 3496-3501, 3047-3054)는 `editor_locations.accept` 뒤에만 `consume_location_model`을 부르고, `accept`는 `is_current`가 거짓이면 `Ok(None)`을 돌려줍니다(`editor-locations.rs` 940). peek가 닫히면 `State::close`가 바깥 view의 세션과 그 view가 owner인 미리보기 요청 세션을 함께 지우고(623-634), 미리보기 view는 세션이 지워져 `retired_previews`에 들어간 뒤에만 `detach_retired`가 떼어냅니다(741-758). 그래서 미리보기 view가 떨어진 뒤 도착한 응답은 `consume_location_model`에 닿지 않습니다. 이를 새 App 검사로 확인했습니다(11.3). 또 이 분기는 이전에도 결과 0개에서 `model.first()`가 없어 `native symbol location not found` 경고를 남겼으므로, 이 변경이 경고를 새로 만든 것도 아닙니다. 코드는 바꾸지 않았습니다.
2. [API] `Messages::alert_id`가 pub이고 호출자가 UI 검사뿐: UI 통합 검사(`tests/editor-message.rs`)는 crate 밖이라 `pub`이 필요합니다. 프로덕션의 `message.alert` 필드 직접 사용은 같은 crate 안입니다. 바꾸지 않았습니다.
3. [테스트 부채] Escape 우선순위(suggest가 열린 채 안내가 보일 때): 원본 가중치를 확인해 8절 2에 적었습니다. 원본과 다른 동작이지만 원인은 editor-defaults lane의 `close_on_escape` 위치이고 suggest·rename·parameter hints·색 선택기 전체의 우선순위 정리가 필요해 이번 수정 범위를 넘습니다. 부채로 유지합니다.
4. [충돌 위험] `domains/editor.rs` 세 곳의 기존 줄 직접 수정: 동시에 도는 코드 lane이 없어 지금은 충돌이 없습니다. 세 곳 모두 같은 함수 안 분기·구조체 리터럴이라 추가 블록으로 바꾸면 같은 동작을 두 번 쓰게 되어 그대로 둡니다. 병합 주의는 10절 표에 있습니다.
5. [원본 대조 확인] `Messages::close`가 비읽기전용 안내까지 닫는 것이 Monaco `manualTriggerAtCurrentPosition`의 `closeMessage()`와 같다는 리뷰 확인: 4.3과 같습니다.

### 11.3 새 검사와 검증

- 앱 `src/application-editor-message-tests.rs`(끝): 기존 peek 검사의 준비를 helper `preview_definition_request`로 옮기고(기대값 그대로) `실제_app의_peek가_닫힌_뒤_도착한_내장_편집기_요청의_응답은_받지_않아_말풍선도_기록도_남기지_않는다`를 더했습니다. 참조 peek의 미리보기 편집기에서 Go to Definition 요청을 시작 → peek 닫기 → 미리보기 view가 store에서 떨어질 때까지 frame → 빈 응답의 `accept`가 `Ok(None)`, 그 view 말풍선 없음, `symbol location message failed` 기록 없음.
- 실행: 앱 lib `tab_boundary_tests::실제_app은_충돌 editor_message_tests::실제_app의_peek` 5 통과(이 묶음 peek 2건 포함), 위 454건·75건 묶음 통과, 앱 `cargo check --all-targets --features inspection`·`cargo fmt -- --check`(UI, 앱) 통과. UI src는 이번 수정에서 바뀌지 않아 UI 735건과 remote-web wasm 검사는 5절 결과를 재사용합니다.
