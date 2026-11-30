# followups lane 묶음 1/2: color-command

> 작성일: 2026-11-30 · 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups`(브랜치 `lane/followups`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups`
> 근거: 메인 채택 결정 (1) `showOrFocusStandaloneColorPicker` 명령 연결, (2) 키바인딩 편집기 비활성 행에 `Enablement::WebviewDiagnostics` 명령 2개 포함. W6 lane QA `2026-11-30-native-lane-editor-color-color.md`(수정 절 2·8, 남은 범위), `2026-11-30-native-lane-commands-actions-editor-actions.md`(5절, 7절), `2026-11-30-native-lane-commands-actions-decisions.md`(4절 5, 7절). 영역 문서 `11-remaining-editor-preview.md` 3.5·3.16 D, `16-remaining-commands-ui.md` 3.7, `15-remaining-settings.md` settings-67.
> 시작 상태: 미커밋 변경 없음(`git status` clean). 경로 약어: UI = `native/taide-native-ui`, APP = `native/taide-native-app`, ED = `native/taide-native-editor`, MON = 메인 저장소 `node_modules/monaco-editor/esm/vs`.

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| editor-91 색 장식·색 선택기 | complete | 남은 것이던 `showOrFocusStandaloneColorPicker` 팔레트·command-registry 연결 완료. 연결하며 원본과 다르던 독립 선택기의 "열 때 바로 focus"를 원본대로 고침(처음 실행은 focus 없이 열고 다시 실행하면 focus), 편집기 본문 focus의 Escape 닫기 추가 |
| editor-34 Monaco 액션 팔레트·키바인딩 | complete | 목록 고정 검사의 Unavailable이 4개(결정 2 A 원본 무동작: hover verbosity 2·`goToLocation`·`unicodeHighlight.showExcludeOptions`)만 남음 |
| commands-ui-43 `monaco.*` 액션 실행 | complete | editor-34와 같은 범위. 실행 대상이 남은 `monaco.*` 없음 |
| settings-67 편집한 키의 실제 동작 반영 | complete | 재측정 UI `routed=214/211 unrouted=4`, App `accepted=209 rejected=9`, 거절은 모두 (가)·(나)·(다) |
| 회귀 수정: inline suggest toolbar hover 영역 | 완료 | 색 시작 바이트의 인라인 제안에서 hover 영역이 견본 글자까지 넓어지던 결함 수정(행 없음, editor-color QA 수정 절 8) |
| 메인 채택 결정 (2) 비활성 행 | 완료 | `terminal.copyImeDebug`·`app.showPerfSnapshot` 행을 비활성(흐림·변경/기록 불가)으로 |

## 2. 원본 동작 근거

- 명령: MON `editor/contrib/colorPicker/browser/standaloneColorPicker/standaloneColorPickerActions.js` 11-30(`ShowOrFocusStandaloneColorPicker extends EditorAction2`, precondition 없음, 팔레트 메뉴), TS `src/shared/lib/monaco/monaco-action-commands.ts` 12-34(`MONACO_ACTION2_IDS`에 있어 활성 조건 없음), 41(`run-monaco-action` → `src/widgets/editor-area/editor-area.tsx` 219-226 `getFocusedSaveRoutableEditor()?.trigger(...)`, 포커스 pane의 활성 탭 편집기).
- show or focus: `standaloneColorPickerController.js` 32-41. 보이지 않으면 위젯을 만들고(focus하지 않음), 보이는데 focus가 없으면 `widget.focus()`. `standaloneColorPickerWidget.js` 39-103·129-132: 생성자·`_render`는 focus를 주지 않고 `focus()`에서만 `_body.focus()`, focus tracker blur·커서 변경·내용 변경에서 `hide()`, `hide()`는 편집기에 focus를 돌림(122-128).
- Escape: 같은 actions 파일 31-52 `editor.action.hideColorPicker`(Escape, precondition `standaloneColorPickerVisible`, weight `EditorContrib`, `kbExpr` 없음 → 편집기 문맥 안이면 선택기 focus 여부와 무관). Enter는 53-75 `insertColorWithStandaloneColorPicker`(precondition `standaloneColorPickerFocused`).
- 팔레트 실행 순서: TS `src/widgets/command-palette/command-palette.tsx` 333-337(`runCommandSafely` 뒤 `closeAfterAction`), 89-103·427-430(동작으로 닫히면 Radix 닫힘 focus 복귀를 막음). native `UI/command-palette.rs` 645-648도 명령 실행 시 `close(context, false)`(복귀 없음)입니다.
- inline suggest toolbar hover 영역: 원본 Monaco ghost text의 hover 대상은 ghost text DOM(`MON/editor/contrib/inlineCompletions/browser/view/ghostText/ghostTextView.js`)이고 색 견본은 별도 `colorpicker-color-decoration` 장식입니다. native는 견본도 주입 글자라 `injected_rect`가 함께 잡았습니다.
- 비활성 행: 메인 채택 결정 (2). `UI/command-registry.rs` `Enablement::WebviewDiagnostics`는 `allows`에서 언제나 거짓이라 어떤 문맥에서도 실행되지 않습니다(commands-ui-20·21).

## 3. 구현

### 3.1 명령 연결(editor-91·editor-34·commands-ui-43)

`Run::ToggleTabFocusMode`가 지나는 지점을 그대로 따랐습니다.

- `UI/command-registry.rs`: `Run::ShowOrFocusStandaloneColorPicker`(native-host), `execution`에서 `monaco.editor.action.showOrFocusStandaloneColorPicker` → 그 Run. 활성은 기존 `EDITOR_ACTIONS_WITHOUT_SUPPORT_GATE`대로 `Enablement::Always`. `editor_action_ids`의 활성 분류에서 Action2 묶음(`None`)에 추가. 테스트 `UNAVAILABLE_EDITOR_ACTIONS`에서 id 제거, 편집기 액션 검사에 실행·활성·활성 편집기 액션 집합 불포함 단언, native 목록 검사의 제외 패턴에 추가.
- `UI/intents/editor.rs`: `Intent::ShowOrFocusStandaloneColorPicker { tab }`. Tab focus 모드와 달리 대상 편집기가 필요해 탭을 싣습니다.
- `APP/shell_keymap.rs`: 문서 탭(`File`·`AppFile`·`Untitled`)이 활성일 때만 intent를 냄(원본 `getFocusedSaveRoutableEditor()`가 없으면 무동작).
- `APP/domains/editor.rs` `apply_editor_intent`: `focused_editor_source(context, &tab, keymap_documents)`의 owner 보기로 `editor_state.colors.show_or_focus_standalone(context, &mut store, owner, &services.tasks)`. 오류는 다른 intent처럼 `status`.

### 3.2 독립 선택기 focus를 원본대로(editor-91)

- `APP/editor-colors.rs` `open_standalone`: 열 때 선택기에 focus를 요청하던 줄을 지웠습니다(원본 위젯은 열 때 focus하지 않음). 그 때문에 쓰이지 않게 된 `context` 인자를 `open_standalone`·`resolve_standalone`에서 지웠습니다.
- `show_or_focus_standalone`의 focus 분기: focus 요청과 함께 `session.focus_seen = true`. egui는 focus 요청을 즉시 기억에 반영하므로 "focus를 받은 적 있음"과 같은 상태입니다. 이것이 없으면 intent가 그 프레임의 `show` 뒤에 처리될 때 다음 프레임 Escape(egui `Focus::begin_pass`가 Escape에서 focus를 비움, `APP/vendor/egui-input/src/memory/mod.rs` 609-615)가 blur로 잡히지 않아 선택기가 focus 없이 남았습니다(실제 App 검사에서 재현 후 수정). 리뷰 반영에서 이 분기는 직전 `show`가 선택기를 실제로 그렸을 때만 돌도록 좁혔습니다(7.2).
- 새 `hide_standalone_on_escape(ui, view)`: 독립 선택기가 그 보기에 보이고 편집기 본문이 focus를 가질 때 Escape를 편집기보다 먼저 소비하고 닫습니다(`hideColorPicker`가 `cancelSelection`보다 우선이라 선택은 그대로). `domains/editor.rs`에서 편집기 표면 `show_request_with_code_lenses` 직전에 부릅니다. 선택기에 focus가 있을 때의 Escape는 기존 blur 경로가 닫습니다.

### 3.3 inline suggest toolbar hover 영역(회귀 수정)

- `UI/editor-inline-suggest-toolbar.rs` `injected_rect`: 대상 글자 조건에 `text.swatches[index].is_none()`을 더했습니다(같은 모델 바이트의 색 견본 글자 제외).

### 3.4 키바인딩 편집기 비활성 행(메인 채택 결정 2)

- `UI/keybinding-catalog.rs` `Row.is_unavailable = execution == Unavailable || enablement == WebviewDiagnostics`. 행 검사 이름·조건을 같은 정의로 고치고 두 id를 비활성 목록에 추가. `APP/application-editor-actions-tests.rs`의 실제 App 키바인딩 편집기 검사에 두 id를 "변경 불가" 사례로 추가.

### 3.5 실제 앱 경로 도달

`main.rs` → `NativeApplication` → 팔레트(`UI/command-palette.rs` `Action::RunCommand`) → `command_dispatch` → `shell_keymap::intent` → `apply_editor_intent` → `editor_colors::State::show_or_focus_standalone` → 다음 프레임 `domains/editor.rs`의 `colors.show`(worker 결과로 열기). 사용자 키 override 경로도 같은 `shell_keymap::intent`를 지납니다(settings-67 App 측정이 `accepts`로 수락 확인).

## 4. 원본과 다르게 둔 점·작은 결정(근거)

1. 대상 보기(2026-11-30 수정, 7절 4): TAIDE 실행은 `run-monaco-action` → `getFocusedSaveRoutableEditor()?.trigger(...)`(`src/widgets/editor-area/editor-area.tsx` 218-226)로 포커스 pane 활성 탭의 편집기를 대상으로 합니다. Action2라 `trigger`는 `_triggerCommand`로 가고(MON `editor/browser/widget/codeEditor/codeEditorWidget.js` 816-834), `StandaloneCodeEditor._triggerCommand`가 그 탭 편집기를 active로 세운 채 실행하며(MON `editor/standalone/browser/standaloneCodeEditor.js` 150-158), `EditorAction2.run`은 `getFocusedCodeEditor() || getActiveCodeEditor()`를 씁니다(MON `editor/browser/editorExtensions.js` 274-284). 팔레트 입력에 focus가 있는 동안 텍스트 focus를 가진 편집기가 없으므로 팔레트 실행은 원본도 탭 본문 편집기에 엽니다. native도 `focused_editor_source`의 owner(탭 본문)에 열므로 팔레트 경로는 원본과 같습니다. 다른 점은 사용자 키 override로 실행하는 순간 peek 안 편집기에 텍스트 focus가 있을 때뿐입니다. 원본은 `getFocusedCodeEditor()`가 peek 편집기라 peek 안에 열고, native 색 선택기는 탭 본문 보기에서만 그려지므로(`domains/editor.rs`의 유일한 `colors.show`) 탭 본문에 엽니다.
2. 원본 결함 비재현(코드 읽기 추정, 실행 확인 안 함): TS 팔레트는 명령을 대화상자가 열린 채 동기 실행하므로(`command-palette.tsx` 333-337), 두 번째 실행의 `widget.focus()`는 Radix modal 대화상자의 focus trap에 되돌려져 선택기 blur → `hide()`가 될 수 있습니다. "show or focus"의 의도(다시 실행하면 focus)를 따랐습니다.
3. 팔레트가 열린 동안: native 편집기 영역은 비활성 Ui로 그려지고 `colors.show`가 비활성 Ui에서 바로 돌아가므로 선택기가 잠시 그려지지 않습니다(session은 유지, 팔레트가 닫히면 다시 보임). 원본은 대화상자 뒤에 계속 보입니다. 기존 hover 선택기와 같은 처리라 이번에 바꾸지 않았습니다. 이 동작(팔레트가 열린 동안 그리지 않음, 팔레트를 닫는 Escape가 선택기를 닫지 않음, 닫힌 뒤 focus 없이 다시 그림)은 7절 5의 App 검사가 단언합니다.
4. 팔레트 실행 뒤 focus: native·원본 모두 명령 실행으로 닫히면 focus를 돌리지 않으므로 첫 실행 뒤 키보드 focus는 어디에도 없습니다. 이때 Escape는 원본에서도 편집기 문맥 밖이라 선택기를 닫지 않으므로 같은 결과입니다.
5. Escape 우선순위(2026-11-30 추가, 7절 1): 원본은 키바인딩 weight 순이라 `hideColorPicker`(EditorContrib 100)보다 find 닫기(100+5, `kbExpr` 편집기 focus이고 IME 조합 중이 아님, MON `editor/contrib/find/browser/findController.js` 869-878)와 suggest·inline 제안 닫기처럼 weight가 더 높은 Escape가 먼저입니다. native `hide_standalone_on_escape`는 본문 focus의 Escape를 편집기 표면보다 먼저 소비하므로, 선택기가 보이는 채 find 위젯 등이 열려 있고 본문에 focus가 있으면 원본은 그 위젯을, native는 선택기를 먼저 닫습니다. 고치지 않은 이유: 편집기 표면의 Escape 처리 순서는 `UI/editor_surface.rs` 안(boundary lane 소유, 이 lane은 수정하지 않음)에 있고, 맞추려면 weight가 100보다 높은 Escape 대상 전부(find, suggest, inline 제안, parameter hints, rename, snippet, linked editing, marker navigation, code action 목록 등)의 보임 상태를 앱에서 읽어야 합니다. 선택기는 내용·커서 변경에서 닫히므로 흔한 경로가 아닙니다. 테스트 부채는 6절.
6. focus된 선택기가 스크롤로 화면 밖에 나갈 때(2026-11-30 추가, 7절 2): 원본 content widget은 focus를 가진 채 viewport 밖으로 나가면 `preserveFocus`로 숨기지 않고 위로 옮겨 focus를 지킵니다(MON `editor/browser/viewParts/contentWidgets/contentWidgets.js` 329-335·428-440). native는 그리지 않는 위젯의 focus를 egui가 두 프레임 뒤 버리므로(`APP/vendor/egui-input/src/memory/mod.rs` 643-650) blur로 보고 선택기를 닫습니다. 맞추려면 UI `editor-color-picker.rs`에 화면 밖 focus 보유 경로를 더해야 해 이번에 바꾸지 않았습니다. 테스트 부채는 6절.

## 5. 검증(실제 실행)

cargo는 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups`.

| 명령(요지) | 결과 |
| --- | --- |
| APP `--lib -- --test-threads=2 팔레트의_독립_색_선택기`(첫 판 검사, 열 때 focus 제거 전) | 실패 1: 팔레트 실행 뒤 "편집기 본문 focus" 단언 실패(focus 없음). 진단 출력으로 팔레트가 명령 실행 시 focus를 돌리지 않음(`close(context, false)`, 원본도 같음)을 확인하고 검사를 원본 순서(처음 실행은 focus 없이 열림, 다시 실행하면 focus, Escape로 닫힘)로 다시 씀 |
| 같은 검사(열 때 focus 제거 뒤) | 실패 1: 두 번째 실행으로 focus를 받은 직후 Escape에서 닫히지 않음(`focus_seen` 미설정) → 3.2 수정 |
| 같은 검사(3.2 수정 뒤) | 통과 |
| UI `--test editor-completion -- 견본을_넓혀`(수정 전) | 실패 1(견본 상자 왼쪽 안쪽 hover에서 toolbar 표시) |
| UI `--test editor-completion`(수정 뒤) | 36 통과 |
| APP `--lib -- --test-threads=2 colors_tests` | 10 통과 |
| APP `--lib -- --test-threads=2 editor_actions_tests keybinding_editor colors_tests shell_keymap` | 45 통과 |
| UI `--lib --features native-host,inspection -- --test-threads=2 command_registry keybinding` | 25 통과 |
| UI `--lib --features native-host,inspection -- --nocapture 모든_catalog_행의_override` | `settings-67 platform=mac routed=214 unrouted=4`, `platform=other routed=211 unrouted=4`(미라우팅: hover verbosity 2·`goToLocation`·`unicodeHighlight.showExcludeOptions`) |
| APP `--lib -- --nocapture --test-threads=2 override로_라우팅되는` | `settings-67 accepted=209 rejected=9`: `terminal.copyImeDebug`, `app.showPerfSnapshot`, `tab.moveToMainWindow`, hover verbosity 2, `goToLocation`, `unicodeHighlight.showExcludeOptions`, `terminal-jump-to-previous/next-command` |
| UI `cargo check --all-targets --features native-host,inspection` | 통과(기존 경고만) |
| APP `cargo check --all-targets` | 통과. 앞 묶음의 `show_or_focus_standalone` `dead_code` 경고가 사라짐, 남은 것은 기존 경고(`is_applying`, `fixture_with_emmet_peek` 등) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(기존 dead_code 경고만) |
| UI `cargo test --features native-host,inspection --no-fail-fast -- --skip snippet_ --test-threads=2` | lib 289 통과, 통합 검사 전부 통과(editor-completion 36 포함), `snippet-parser` 원본 대조 1개만 실패(worktree에 `node_modules`가 없어 bun이 모듈을 못 찾음, 이 묶음과 무관, 메인 병합 게이트 몫) |
| APP `--lib -- --test-threads=2 commands_tests settings_consumers keymap palette command_dispatch --skip <휴지통 3개>` | 59 통과 |
| APP `--lib -- --test-threads=2 domains::editor:: --skip <휴지통 3개>` | 24 통과 |
| UI·APP `cargo fmt -- --check` | 통과(첫 실행에서 이 묶음 코드의 줄바꿈 차이 4곳을 Edit로 맞춘 뒤) |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인 병합 게이트), 휴지통 검사(규칙상 제외), `string_audit`(사용자에게 보이는 문구를 더하지 않음), editor crate(변경 없음).

검사 이름: APP `실제_app_팔레트의_독립_색_선택기는_처음에_focus없이_열고_다시_실행하면_같은_선택기로_focus를_옮기며_esc는_선택을_두고_닫는다`(새), `실제_app_독립_색_선택기는_선택을_색으로_맞추고_교체_버튼에서만_편집하며_esc는_편집없이_닫는다`(본문 focus Escape 단언 추가), `실제_app_키바인딩_편집기는_실행_경로_없는_명령행을_보이되_변경_기록을_막는다`(두 id 추가). UI `inline_suggest_toolbar의_hover_영역은_색_시작_바이트의_견본을_넓혀_포함하지_않는다`(새), `편집기_액션_묶음은_원본_조건대로_실행_경로와_활성을_가진다`, `실행_경로가_없는_monaco_액션은_남은_목록과_같다`, `실행_경로가_없는_명령과_어떤_문맥에서도_실행되지_않는_명령의_행만_unavailable로_표시하고_검색_목록에는_남긴다`.

### 5.1 기존 검사 기대를 바꾼 근거

- `실제_app_독립_색_선택기는_…_esc는_편집없이_닫는다`: 한 번 호출 뒤 "선택기 focus"를 기다리던 단계를 "한 번 호출 → focus 없이 열림(본문 focus 유지) → 본문 Escape로 선택 그대로 닫힘 → 두 번 호출 → focus → Escape"로 바꿨습니다. 근거는 2절 `standaloneColorPickerController.js` 32-41(처음은 만들기만, 다음 호출이 focus)과 actions 31-52(Escape는 편집기 문맥에서 닫음).

## 6. 남은 범위

- 테스트 부채(앞 묶음에서 이어짐, 변경 없음): 계산 도중 worker 중단, 그려지는 편집기가 없을 때의 회수 지연(`2026-11-30-native-lane-editor-color-color.md` 수정 절).
- 테스트 부채(이번, 2026-11-30 수정): peek 안 편집기에 텍스트 focus가 있을 때 사용자 키 override로 명령을 실행하는 검사는 없습니다. 재현: peek를 연 뒤 peek 본문에 focus, override한 키 입력 → native는 탭 본문 보기에 열림, 원본은 peek 안에 엶(4절 1). 팔레트 실행은 원본도 탭 본문이라 차이가 아닙니다. 생략 이유: 단언할 원본 동작을 native가 그릴 수 없음. 남은 위험: 키로 실행한 사용자가 peek 대신 탭 본문에서 선택기를 봄. 실행 시점: 색 선택기를 peek 안에 그리게 될 때.
- 테스트 부채(2026-11-30 추가, 4절 5): 선택기가 보이고 find 위젯(또는 suggest·inline 제안 등 weight가 100보다 높은 Escape 대상)이 열린 채 본문 focus에서 Escape를 누르는 검사는 없습니다. 재현: CSS 색에서 독립 선택기 열기 → 내용·커서를 바꾸지 않고 find 위젯을 연 뒤 본문으로 focus를 돌림 → Escape. 원본은 find를 먼저 닫고 native는 선택기를 먼저 닫습니다. 생략 이유: 맞추는 구현이 `UI/editor_surface.rs`(소유 밖)의 Escape 순서와 맞물림. 남은 위험: 드문 조합에서 Escape 한 번에 닫히는 대상이 다름. 실행 시점: 편집기 표면이 "Escape를 먼저 처리할 위젯이 있는가"를 앱에 알려 주게 될 때(boundary lane 이후).
- 테스트 부채(2026-11-30 추가, 4절 6): focus된 독립 선택기를 휠로 화면 밖에 스크롤하는 검사는 없습니다. 재현: 두 번 실행해 선택기에 focus → 커서 줄이 화면 밖에 나가도록 휠 스크롤 → 원본은 focus를 지킨 채 열려 있고 native는 두 프레임 뒤 닫힘. 생략 이유: 화면 밖 focus 보유는 UI 선택기 위젯 변경이 필요한 새 경로. 남은 위험: 선택기에 focus를 둔 채 스크롤하면 선택기가 닫힘. 실행 시점: UI 선택기에 화면 밖 focus 보유를 넣을 때.
- 실기(P23): 실제 창에서 독립 선택기 표시와 focus 이동은 메인 화면 캡처 몫입니다.

## 7. 수정(followups lane 리뷰 반영, 2026-11-30)

차단 항목은 없었습니다. 과대 판정 4건은 모두 "판정이 근거와 맞다"는 확인이라 판정을 바꾸지 않았고, editor-91은 아래 2·4·5로 근거를 보강했습니다. settings-67·editor-34·commands-ui-43은 이번 수정이 명령 목록·라우팅을 바꾸지 않으므로 수치(UI 214/211 미라우팅 4, App 수락 209 거절 9)가 그대로입니다. shell-3·regression:emmet-css는 `2026-11-30-native-lane-followups-emmet-eframe.md` 6절입니다.

### 7.1 Escape 우선순위(비차단 1)

리뷰가 맞습니다. 원본은 weight 순이라 find 닫기(100+5) 등이 `hideColorPicker`(100)보다 먼저입니다. 코드는 바꾸지 않고 4절 5(원본과 다른 점과 이유)와 6절 테스트 부채로 적었습니다.

### 7.2 화면 밖 선택기에 다시 실행하면 닫히던 결함(비차단 2, 수정)

- 재현: 새 실제 App 검사 `실제_app_화면_밖의_독립_색_선택기는_다시_실행해도_focus없이_남고_화면에_돌아오면_다시_그린다`(CSS 첫 줄 색 + 빈 줄 200, 독립 선택기를 연 뒤 100줄 스크롤해 선택기를 그리지 않게 하고 다시 실행). 수정 전 실패: 다시 실행한 뒤 프레임에서 `is_visible` 단언 실패(focus 분기가 `focus_seen = true`와 focus를 요청했지만 선택기를 그리지 않아 egui `Focus::end_pass`가 두 프레임 뒤 focus를 버리고, 다음 `show`가 blur로 보고 닫음, `APP/vendor/egui-input/src/memory/mod.rs` 643-650).
- 원본 근거: viewport 밖 content widget은 focus를 갖고 있지 않으면 `visibility: hidden`으로 숨습니다(MON `editor/browser/viewParts/contentWidgets/contentWidgets.js` 329-335·428-440). 숨은 요소는 focus를 받지 못하므로 `StandaloneColorPickerWidget.focus()`의 `_body.focus()`(`standaloneColorPickerWidget.js` 129-132)는 효과가 없고, focus를 받은 적이 없으니 blur → `hide()`도 없습니다. 선택기는 열린 채 남고 화면에 돌아오면 focus 없이 보입니다. 리뷰의 "원본은 화면 밖이어도 `body.focus()`가 된다"는 focus를 이미 가진 채 나간 경우(`preserveFocus`)에만 맞고, 이 경로(focus 없이 나간 선택기에 다시 실행)에는 맞지 않습니다.
- 수정(`APP/editor-colors.rs`): `show`에서 앵커가 없어 그리지 않은 프레임에 `session.rect = None`, `show_or_focus_standalone`의 focus 분기는 직전 `show`가 실제로 그린 경우(`session.rect.is_some()`)에만 focus를 요청하고 `focus_seen`을 세웁니다. 열린 직후 아직 그리기 전에 다시 실행해도 focus하지 않는데, 원본도 막 추가된 위젯은 첫 render 전까지 `display: none`이라(같은 파일 154-157) 같습니다. 함께 고쳐진 것: 화면 밖에 있는 동안 예전 `rect`가 포인터 판정(`pointer_events`의 선택기 안 클릭 무시, `mouse_hover`의 유지 판정)에 쓰이던 것이 없어졌습니다.
- 수정 뒤: 같은 검사 통과(화면 밖에서 다시 실행해도 열린 채 focus 없음 → 스크롤을 되돌리면 다시 그림 → 다시 실행하면 focus).
- focus를 가진 채 스크롤로 나가는 경우는 원본이 focus를 지키는데 native는 닫습니다. 4절 6과 6절 테스트 부채로 적었습니다.

### 7.3 Paste As 결정 기록(비차단 3)

메인 채택 결정 (3)(picker 없이 현재 동작 유지, 팔레트 실행 뒤 활성 편집기에 붙여 넣음)을 닫았습니다. 근거 보강: 원본 `CopyPasteController.pasteAs`는 `clipboardPasteAction`을 부르기 전에 `this._editor.focus()`를 먼저 합니다(MON `editor/contrib/dropOrPasteInto/browser/copyPasteController.js` 74-80). 코드 변경은 없고 기능표 editor-93 행과 `2026-11-30-native-lane-commands-actions-editor-actions.md` 4절 1·7.5에 닫힘을 한 줄씩 적었습니다(다른 lane QA 문서지만 남아 있던 `needsUserDecision`을 닫는 기록이라 최소로 덧붙임).

### 7.4 4절 1 기록 정정(비차단 4)

리뷰가 맞습니다. 팔레트 실행의 대상은 원본도 탭 본문 편집기라 원본과 다른 점이 아닙니다. 4절 1을 원본 경로(`editor-area.tsx` 218-226 → `codeEditorWidget.js` `trigger` → `standaloneCodeEditor.js` 150-158 → `editorExtensions.js` 274-284)로 고쳐 쓰고, 다른 점은 "사용자 키 override 실행 순간 peek 편집기에 텍스트 focus가 있을 때"로 좁혔습니다. 6절 테스트 부채도 같게 고쳤습니다.

### 7.5 팔레트가 열린 동안의 동작 단언(비차단 5)

`실제_app_팔레트의_독립_색_선택기는_…_닫는다`에 첫 실행 뒤 단계를 더했습니다: 선택기가 그려짐 → 팔레트를 엶 → 열린 동안 세션은 남고 선택기 area는 그려지지 않음(`Areas::visible_last_frame`) → 팔레트 입력 focus에서 Escape → 팔레트만 닫히고 선택기는 남음 → 다음 프레임에 focus 없이 다시 그려지고 선택은 색 범위 그대로. 제품 코드 변경 없이 통과했습니다. 4절 2(두 번째 실행의 Radix focus trap 추정)는 원본 실행 확인이 없는 추정으로 그대로 두며 실기 P23 몫입니다.

### 7.6 그 밖

- 비차단 6(vendored eframe 검사 시그니처 rustfmt 폭): emmet-eframe QA 6절에서 고치고 자동 확인했습니다.
- 비차단 7: 이번 수정의 셸 명령은 절대 경로 한 줄 단순 명령만 썼습니다(파이프·`;` 없음). 30 문서 4절 "휴지통 검사의 장기 처리" 행은 이 lane 지시 밖이라 고치지 않았고 메인 병합 때 정리할 몫입니다.
- 비차단 8(사실 확인): 아래 7.7에서 다시 실행한 결과입니다.

### 7.7 검증(실제 실행)

| 명령(요지) | 결과 |
| --- | --- |
| APP `--lib -- --test-threads=2 독립_색_선택기`(제품 수정 전, 새 검사와 7.5 보강 포함) | 4개 중 3 통과·1 실패(새 화면 밖 검사, 다시 실행 뒤 `is_visible` 단언). 7.5 보강분은 통과 |
| APP `--lib -- --test-threads=2 colors_tests`(수정 뒤) | 11 통과 |
| APP `--lib -- --test-threads=2 domains::editor:: hover --skip <휴지통 3개>` | 40 통과 |
| APP `cargo check --all-targets` | 통과(기존 경고만: `is_applying`, `fixture_with_emmet_peek` 등) |
| `cargo fmt --manifest-path APP/Cargo.toml -- --check EFRAME/src/native/file_storage.rs EFRAME/src/native/run.rs` | 통과(APP 전체 포함). 첫 실행은 이번에 쓴 App 검사 2곳의 줄바꿈 차이를 보여 Edit로 맞춤 |
| `git status --short` | `Cargo.lock`(앱·루트·remote-web) 변경 없음 |

실행하지 않은 것: UI crate·remote-web 검사(이번 수정은 UI crate·taide-model을 바꾸지 않음), `string_audit`(사용자 문구 추가 없음), 필터 없는 앱 전체 검사(메인 병합 게이트).
