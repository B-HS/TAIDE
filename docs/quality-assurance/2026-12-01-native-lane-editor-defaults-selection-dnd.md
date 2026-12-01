# native lane editor-defaults 3/4 (selection-dnd) — 선택 텍스트 끌어 옮기기

> 작성일: 2026-12-01 · lane `lane/editor-defaults` · 근거: 메인 채택 결정 3(2026-12-01), `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.16 E표 첫 줄, 기능표 editor-94

## 1. 대상과 결과 요약

| ID | 이전 판정 | 이번 판정 | 요지 |
| --- | --- | --- | --- |
| editor-94 | missing | complete | Monaco `dnd` 기여의 누르기·끌기·놓기·취소·blur 분기를 UI 포인터 선택에 옮기고, 놓기 편집은 입력 단계에서 editor crate `drag_and_drop`(undo 단위 1개)으로 적용. editor oracle 28사례, UI 하네스 8개, 실제 App 1개. 남은 원본 차이는 4절(view zone 건너뛰기 등 가장자리) |

근거 결정: 2026-12-01 메인 채택 결정 3. needsUserDecision 대상 아님.

## 2. 원본 동작 근거 (Monaco 0.56, `node_modules/monaco-editor/esm/vs`)

원본 TAIDE `src/features/editor/code-editor.tsx` 180-201·271-320은 `dragAndDrop`·`columnSelection`을 넘기지 않으므로 Monaco 기본값(`dragAndDrop` true, `columnSelection` false)입니다.

### 2.1 분기표

| # | 원본 분기(경로 줄) | native |
| --- | --- | --- |
| P1 | 누르기에서 끌기 모드 시작 조건(`editor/browser/controller/mouseHandler.js` 323-334): readOnly 아님, `dragAndDrop`, `columnSelection` 아님, 누를 때 Alt 없음, 클릭 수 1, 이미 누른 상태 아님, 주 선택(`selections[0]`, 369-371)이 비어 있지 않음, 대상이 `CONTENT_TEXT`(글자 위: 줄 폭 안, 빈 줄·줄 끝 뒤·거터·view zone 아님, `mouseTarget.js` 565-648), 주 선택이 위치를 포함(양 끝 포함). 아니면 보통 선택 | `PointerSelection::update` 누르기 분기 |
| P2 | 끌기 모드 누르기는 선택을 바꾸지 않음(333-349) | 같음 |
| D1 | 끌기 이벤트는 포인터 이동마다(`_onMouseDownThenMove` 277-290). 위치는 `_findMousePosition`(422-439): 편집기 위 → `scrollTop - 거리` 줄의 1열, 아래 → 그 높이 줄의 끝, 내용 왼쪽 경계 이하(거터 포함) → 그 줄 1열, 내용 오른쪽 경계 이상(minimap·세로 스크롤바) → 그 줄 끝(372-421), 안쪽 → hit test. 위치 없는 대상(overlay widget, 예: sticky scroll)은 무시 | 호출부 `drag_target` |
| D2 | 아직 잡은 선택이 없으면 위치를 포함하는 선택이 정확히 하나일 때만 잡고, 아니면 그 이벤트 무시(`dnd.js` 87-96) | 같음 |
| D3 | 잡은 뒤 커서 모양: 트리거 수정키(macOS Alt, 그 외 Ctrl, 15-22)면 copy, 아니면 default(97-106) | 프레임마다 현재 수정키로 `CursorIcon::Copy`/`Default` |
| D4 | 위치가 잡은 선택 안(양 끝 포함)이면 표식 제거, 밖이면 그 위치에 `dnd-target` 표식 + `revealPosition(Immediate)`(107-114, 169-175) | 표식 byte + `ViewWrite::Reveal` |
| K1 | 누른 동안 트리거 키 down → copy, up → default(49-74) | D3의 프레임 판정으로 대신 |
| K2 | 끌기 중 수정키가 아닌 keydown → 취소(`editorDom.js` 194-203 → `mouseHandler.js` 337-339 → `dnd.js` 116-123): 표식 제거, 커서 text, 남은 누름은 아무것도 안 함. 키 자체는 편집기에 그대로 감 | 입력 단계에서 Key·Copy·Cut·Paste 이벤트면 취소, 이벤트는 소비하지 않음 |
| B1 | blur → 표식 제거·잡은 선택 해제(43-48). 누름은 계속돼 다음 이동에서 다시 잡거나 놓으면 X1a | focus가 있다가 없어지는 전이로 같은 처리 |
| X0 | 놓기 대상은 마지막 포인터 이벤트의 `_createMouseTarget`(343-345): 내용(글자·빈 곳) 또는 여백(glyph·줄 번호·줄 장식)이면서 위치가 있을 때만(`dnd.js` 125, 179-187). 여백 위치는 그 행 시작, 줄 아래(after lines)는 문서 끝(`mouseTarget.js` 534-563, 573-578). view zone·minimap·스크롤바·overlay·편집기 밖은 아무것도 안 함 | 호출부 `drop_target`(마지막 그리기 프레임의 포인터 위치 기준) |
| X1a | 잡은 선택 없음(끌지 않고 뗌·잡지 못함·blur 뒤): Shift면 주 선택 anchor → 놓은 위치 한 선택, 아니면 놓은 위치를 포함하는 선택들을 그 위치 커서로 접고 나머지는 유지(127-148) | 같음 |
| X1b | 잡은 선택이 있고 놓은 위치가 그 밖이거나, 복사이면서 위치가 그 시작/끝이면 `pushUndoStop` → `DragAndDropCommand` → `pushUndoStop`(149-156). `executeCommand`는 먼저 보조 커서를 지움(`common/cursor/cursor.js` 498-507) → undo하면 주 선택만 돌아옴 | 입력 단계 `editing::drag_and_drop` |
| X1c | 잡은 선택 안(복사 끝 예외 아님)에 놓으면 아무것도 안 함 | 같음 |
| X2 | 놓기 뒤 항상 커서 text, 표식 제거, 상태 초기화(158-163) | 같음 |
| C1 | `DragAndDropCommand`(`dragAndDropCommand.js` 15-59): 선택 글자를 복사하고 이동이면 원래 자리를 지우고 대상에 삽입, 결과 선택은 삽입한 글자(anchor = 시작, head = 끝) | byte 계산: 복사이거나 대상 ≤ 시작이면 `[대상, 대상+길이]`, 대상 ≥ 끝이면 `[대상-길이, 대상]`. oracle 28사례 일치 |
| M1 | 표식 모양: 폭 0 `cdr` 장식(`viewParts/decorations/decorations.js` 147-183)에 `border-right: 2px dotted`, vs 검정, vs-dark `#AEAFAD`(`dnd.css` 6-14), 줄 높이 전체. TAIDE 테마 base는 vs/vs-dark뿐(`src/shared/lib/monaco/theme.ts` 256-263) | 2px 점선(2px 점, 2px 간격), `visuals.dark_mode`로 색 선택 |

`columnSelection` 비활성 분기: Monaco standalone에는 column selection mode를 켜는 액션이 없고(`grep -rl "toggleColumnSelection" node_modules/monaco-editor/esm/vs/editor` 결과 없음) TAIDE도 옵션을 넘기지 않으므로 원본에서 도달하지 않습니다. native에도 그 모드가 없습니다(Alt+Shift 상자 선택은 누를 때 Alt라 P1에서 이미 제외).

## 3. 구현

### 3.1 변경 파일

| 파일 | 변경 |
| --- | --- |
| `native/taide-native-editor/src/editing.rs` | 새 `pub fn drag_and_drop(store, view, selection, target, copy)`: 읽기 전용·글자 경계 확인 → 주 선택만 남김(원본 `killSecondaryCursors`) → `apply_step(.., SEPARATE_STEP)`(앞뒤 undo stop)로 삭제+삽입 한 transaction, 결과 선택은 C1 byte 계산 |
| `native/taide-native-ui/src/editor-pointer.rs` | `PointerSelection.text_drag`(잡은 선택·표식·reveal 요청·놓기 대상·마지막 포인터 위치·focus) 상태, `PointerInput`의 `on_text`·`drag_target`·`drop_target`·`focused`, 누르기 분기 P1(같은 프레임 누르고 떼면 바로 X1a), 끌기 분기 D2·D4·B1, `finish_text_drag`/`cancel_text_drag`(입력 단계용), `TextDrop`(Move/Select), `is_text_copy`(macOS Alt, 그 외 Ctrl), `paint_text_marker`(M1) |
| `native/taide-native-ui/src/editor_surface.rs` | 입력 단계(이벤트 루프 앞): 끌기 상태가 있으면 Key down·Copy·Cut·Paste 이벤트로 취소(K2, 이벤트는 그대로 편집기로), 왼쪽 버튼을 뗀 프레임이면 `finish_text_drag` → Move는 `drag_and_drop`, Select는 composition 해제·undo 묶음 끊기·`set_view_state`(X1a), 버튼이 이미 올라가 있으면 정리. 그리기 단계 포인터 블록: D1 `drag_target`(위·아래·왼쪽(거터 포함)·오른쪽(minimap·스크롤바)·줄 아래·overlay), X0 `drop_target`, P1 `on_text`, 잡은 동안 커서 모양(D3), 표식 reveal은 `ViewWrite::Reveal`로 적용 단계에서 `request_selection_reveal`. 행을 그린 뒤 표식(`paint_text_marker`, `visuals.dark_mode`로 색) |
| `native/taide-native-app/src/domains/editor.rs` | 실제 App 검사 모듈 선언 1줄(자기 영역 test 목록, rustfmt 정렬 위치) |

단계 규칙: 문서 편집(`drag_and_drop`)과 X1a 선택 변경은 입력 단계에서만 합니다. 그리기 단계는 `&EditorStore`만 읽고 위젯 상태(`InputState.pointer_selection`)와 `ViewWrite`만 만듭니다. 원본 `_lastMouseEvent` 기준 놓기 대상은 직전 그리기 프레임이 계산해 둔 값을 입력 단계가 씁니다. 끌기 상태·표식은 편집기 `InputState`(egui temp, 편집기 id별 view 소유)에 있어 그리기 단계 panic 뒤 경로(`editor_surface.rs` `Err(skipped)` → `remove_temp::<InputState>`)가 함께 지우므로 새 mount에는 남지 않습니다(`discard_editor_region`은 앱 쪽 상태만 정리하며 변경 불필요). `tab_content`·`show_document` 흐름과 단계 구조는 바꾸지 않았습니다.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → `tab_content` → `show_document` → `NativeEditor` 요청 경로(`show_request_staged`). peek 미리보기 편집기도 같은 `NativeEditor`라 같은 동작이고, git diff 보기는 읽기 전용이라 P1에서 시작하지 않습니다(원본 code editor와 같음).

### 3.2 작은 결정(원본에 가장 가까운 안)

- 놓기 편집 위치: 그리기 단계에서 바로 편집하면 단계 규칙("문서 편집은 입력 단계에서만")을 어기므로, 뗀 프레임의 입력 단계가 직전 프레임의 놓기 대상으로 편집합니다. 원본도 마지막 이동 이벤트(`_lastMouseEvent`) 위치로 놓으므로 같은 기준입니다.
- 커서 모양 K1: 원본은 누른 채 트리거 키를 누르면 끌기 모드가 아니어도(보통 선택 끌기 중에도) copy 커서가 되지만, 이는 dnd와 무관한 표시라 재현하지 않고 잡은 동안에만 현재 수정키로 copy/default를 정합니다.
- 복사 판정: 원본 `hasTriggerModifier(lastMouseEvent) || _modifierPressed` → 뗀 프레임의 현재 수정키.

## 4. 원본과 남은 차이(가장자리)

1. view zone(코드 렌즈·문제·peek·AI 편집 zone) 위 끌기 위치: 원본은 선택 시작과 비교해 zone 앞 줄 끝/뒤 줄 시작으로 건너뜀(`mouseHandler.js` 440-455). native는 zone이 붙은 행의 포인터 위치로 근사합니다. zone 위에 놓기는 원본처럼 아무것도 안 합니다.
2. overlay: 다른 egui 층(Area: 완성 목록·hover·toast 등)과 sticky scroll은 원본 overlay widget처럼 끌기 무시·놓기 무효입니다. 같은 층에 그리는 위젯(찾기 위젯 등)과 가로 스크롤바 위는 내용으로 취급되어 그 아래 글자 위치에 놓입니다(원본은 무효).
3. 표식 reveal은 native reveal 경로라 `smoothScrolling` 설정을 따릅니다(원본 `ScrollType.Immediate`).
4. 놓은 뒤 커서는 native 본문 기본(화살표)으로 돌아갑니다. 원본은 `text`(I-beam)인데, native 편집기 본문은 원래 I-beam을 쓰지 않습니다(이번 변경 전부터의 차이, `rg CursorIcon::Text native` 결과 없음).
5. 점선 모양은 2px 점·2px 간격 사각형으로 그립니다(브라우저 `dotted` 렌더링과 픽셀 단위 차이).

## 5. 검증

### 5.1 새 검사

editor crate(`native/taide-native-editor/tests/drag-and-drop.rs`, 3개):
- `끌어_놓기는_monaco_drag_and_drop_command와_같은_본문과_선택을_만든다`: oracle `docs/utils/2026-12-01-monaco-drag-and-drop-oracle.mjs`(원본 `DragAndDropCommand`·`Selection`·`Position`을 bun으로 직접 실행, 결과는 `tests/fixtures/drag-and-drop-oracle.rs`) 28사례 — 같은 줄 앞/뒤, 위/아래 줄, 여러 줄 선택, 역방향 선택, 문서 끝, 복사(시작·끝 옆 포함), 한글(UTF-8 byte).
- `끌어_놓기는_앞뒤_편집과_합치지_않는_undo_단위_하나이고_되돌리면_주_선택만_남는다`: 입력 뒤 끌기·끌기 뒤 입력이 각각 따로 undo, undo 뒤 선택은 주 선택 하나, redo 복원.
- `읽기_전용_문서와_글자_경계가_아닌_대상은_편집하지_않는다`.

UI egui 하네스(`native/taide-native-ui/tests/editor-drag-drop.rs`, 8개, `--features native-host,inspection`):
- 누르기는 선택 유지 → 선택 안 이동은 표식 없음 → 밖 이동은 caret 위치·행 위 끝에 `#AEAFAD` 2px 표식, 커서 default → 트리거 수정키면 copy → 놓으면 이동·선택 → ⌘Z 한 번에 원문·원래 선택.
- 트리거 수정키로 선택 끝 옆에 복사(X1b 예외).
- 끌지 않고 떼면 그 자리 커서(X1a), Shift면 주 선택 anchor부터.
- 선택 안에 놓기(X1c), Escape 취소(K2), 편집기 아래 밖에 놓기(표식은 마지막 행 끝, 본문 불변).
- blur(focus 해제)는 표식·잡은 선택을 풀고 다음 이동이 선택 밖이면 놓아도 불변(B1).
- 다른 층 overlay 위로 끌면 표식이 따라가지 않고 놓아도 불변.
- 거터에 놓으면 그 행 시작.
- 시작하지 않는 조건: 보조 선택 안, 읽기 전용, 누를 때 Alt, 세 번째 클릭(줄 선택), 줄 끝 뒤 빈 곳.
- 구현 전 확인: 같은 검사를 포인터 입력 필드를 비활성 값(`on_text: false`, 대상 없음)으로 둔 연결 전 빌드에서 실행해 6개 모두 실패(선택이 `(5,5)`로 접힘, copy 커서 없음, 표식 없음, 본문 불변)를 확인한 뒤 연결했습니다. blur·overlay 검사는 연결 뒤 추가했습니다.

실제 App(`native/taide-native-app/src/application-editor-drag-drop-tests.rs`, 모듈 `application::domains::editor::editor_drag_drop_tests`):
- `실제_app의_선택_텍스트를_끌어_놓으면_옮기고_트리거_수정키는_복사하며_각각_한_번에_되돌린다`: `fixture_with_language`(main.rs와 같은 `NativeApplication`)로 연 txt 탭 본문에서 `beta`를 `delta` 앞으로 끌어 이동(커서 default, 선택 `(13,17)`) → ⌘Z 원문 → 트리거 수정키로 복사(커서 copy) → ⌘Z 원문, "native editor failed" 기록 없음.

### 5.2 실행한 명령과 결과 (target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor-defaults`, 모두 `--locked --offline`)

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-12-01-monaco-drag-and-drop-oracle.mjs` | `{"cases":28}`, fixture 생성 |
| `cargo test --quiet --manifest-path native/taide-native-editor/Cargo.toml --test drag-and-drop` | 3 passed |
| `cargo test ... native/taide-native-ui ... --features native-host,inspection --test editor-drag-drop` | 연결 전 6 failed → 연결 뒤 8 passed |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | lib 297 + 통합 476 passed(overlay 검사 추가 전 실행). overlay·층 판정 추가 뒤 `--test editor-drag-drop --test editor_surface --test editor-boundary --test editor-message` 8 + 88 + 7 + 7 passed |
| `cargo check --quiet ... native/taide-native-ui ... --features native-host,inspection --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet ... native/taide-native-editor ... --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet ... native/taide-native-app ... --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet ... native/taide-remote-web ... --target wasm32-unknown-unknown --lib` | 통과(층 판정 추가 뒤 재실행 포함, 기존 경고만) |
| `cargo test ... native/taide-native-app --lib -- editor_drag_drop_tests editor_message_tests editor_boundary_tests context_menu_tests string_audit selection_highlight_tests ide_selection_tests minimap_tests unicode_links_tests colors_tests --test-threads=2` + 휴지통 검사 3개 `--skip` | 53 passed |
| `cargo test ... --lib -- pointer fold click sticky locations problems code_lenses_tests drag select --test-threads=2` + 휴지통 검사 3개 `--skip` | 117 passed |
| 층 판정 추가 뒤 `cargo test ... --lib -- editor_drag_drop_tests editor_message_tests editor_boundary_tests context_menu_tests string_audit --test-threads=2` | 28 passed, 1 failed(`editor_boundary_tests::실제_app은_루트_panic을_창_전체_fallback으로..._hot_exit_mirror로_저장하며_재시도로_창을_다시_적재한다`: mirror 파일 읽기 `EOF while parsing`) → 단독 재실행 1 passed(부하 중 흔들림, 앞선 53개 실행에서도 통과) |
| `cargo fmt --manifest-path native/taide-native-{ui,editor,app}/Cargo.toml -- --check` | 차이 없음(새 코드에 `cargo fmt` 적용 뒤, `git status`로 이번 묶음 파일만 바뀜 확인) |

실행하지 않은 것: 앱 lib 필터 없는 전체 실행과 통합 검사(메인 병합 게이트 몫), UI `snippet-parser`·`snippet-session` bun oracle(worktree에 node_modules 없음, 이번 변경과 무관). 실제 App 검사는 연결 전 실패를 따로 확인하지 않았습니다(구현을 임시로 끄는 편집 금지 규칙, 같은 경로의 UI 검사로 연결 전 실패 확인).

## 6. 테스트 부채

- 4절 1번 view zone 건너뛰기: 재현 조건 — 코드 렌즈가 있는 줄 위 zone으로 선택을 끌기. 생략 이유 — zone별 앞/뒤 위치 계산이 레이아웃 여러 곳에 흩어져 있어 이번 범위에서 근사. 남은 위험 — zone 위에서 표식이 원본과 다른 줄에 보임(놓기는 둘 다 무효). 실행 시점 — 코드 렌즈·peek zone을 다시 손볼 때.
- 4절 2번 같은 층 위젯(찾기 위젯)·가로 스크롤바 위 놓기: 재현 조건 — 찾기 위젯을 연 채 그 위로 끌어 놓기. 생략 이유 — 같은 층 위젯의 hit 영역을 편집기가 알 경로가 없음. 남은 위험 — 위젯 아래 글자 위치에 놓임. 실행 시점 — boundary-2 lane이 편집기 단계 구조를 정리한 뒤 위젯 영역을 편집기 입력에 전달할 때.
- 그리기 단계 panic 뒤 끌기 상태 정리: 구조상 `InputState` 제거로 덮이며 기존 `tests/editor-boundary.rs` `재시도는_편집기_위젯_상태를_새로_mount하고...`가 `InputState` 재mount를 검사합니다. 끌기 중 panic을 직접 만드는 검사는 boundary-2 lane이 `tests/editor-boundary.rs`를 바꾸는 중이라 충돌을 피해 두지 않았습니다. 실행 시점 — boundary-2 병합 뒤.
- 한 프레임 안에 이동과 놓기가 함께 온 경우 놓기 위치는 직전 프레임 기준(원본은 그 이동 기준): 포인터 이벤트가 한 프레임에 몰리는 저사양 상황에서만 몇 px 차이.

## 7. 수정(2026-12-01, 리뷰 반영)

리뷰 판정: 차단 0건. 과대 판정 1건("editor-94 complete인데 4·6절에 가장자리 차이 4건이 남음", 판정은 메인 몫)과 비차단 1건(공개 함수 `editing::drag_and_drop`의 선택 안쪽 이동 usize 빼기 overflow). 근거 보강 방향으로 4건을 원본대로 고쳤고, 판정은 complete를 유지합니다(남은 것은 7.3절, 메인이 partial로 낮출 수 있음).

### 7.1 4절 가장자리 차이 처리

| 4절 | 원본 근거 | 수정 | 검사 |
| --- | --- | --- | --- |
| 1. view zone 건너뛰기 | `mouseHandler.js` 372-400(편집기 위·아래 밖도 zone이면 건너뜀)·430-455 `_helpPositionJumpOverViewZone`(앞뒤 위치가 둘 다 있으면 `positionBefore.isBefore(selectionStart)`로 고름), `mouseTarget.js` 194-226 `getZoneAtCoord`(앞뒤 하나만 있으면 그 위치) | `UI/editor-pointer.rs` 191 `zone_positions`·`ZonePositions::jump`, 호출부 `editor_surface.rs` `drag_target`가 위·아래 밖과 안쪽 zone에 적용. peek·문제 위젯 zone(`layout.zone()`)은 원본 ZoneWidget의 overlay처럼 안쪽 끌기 무시(`is_overlay`) | UI lib `끌기_위치가_view_zone이면_앞뒤_줄_위치를_내고_선택_시작_앞이면_앞으로_건너뛴다`, UI 하네스 `view_zone_위로_끌면_선택_시작_기준으로_앞뒤_줄에_표식을_두고_놓아도_본문을_바꾸지_않는다` |
| 2a. 가로 스크롤바 위 | `mouseTarget.js` 670-678 `_hitTestScrollbar`: 그 높이 줄의 끝 위치(끌기 대상), 놓기는 SCROLLBAR라 무효(`dnd.js` 125) | 가로 스크롤바 track 위는 끌기 = 그 행 끝, 놓기 = 없음(`editor_surface.rs` 3706) | UI 하네스 `가로_스크롤바_위로_끌면_그_행_끝에_표식을_두고_놓아도_본문을_바꾸지_않는다` |
| 2b. 같은 층 위젯 | `mouseTarget.js` 442-443 content·overlay widget은 위치 없음 → `_findMousePosition`이 null(끌기 무시), 놓기 무효 | 사실 정정: 찾기 위젯은 편집기 위에 겹치지 않고 `reserved_height`만큼 편집기 위에 예약된 띠에 그려집니다(`UI/editor-find-widget.rs` 988, `APP/domains/editor.rs` 6288). 그래서 그 위 놓기는 원래 무효였고, 차이는 끌기 표식이 "편집기 위 밖"으로 처리돼 윗줄로 옮겨지고 스크롤되던 것뿐이었습니다. 새 `EditorDisplayOptions.overlay_widgets`(`editor_surface.rs` 139, 3714-3720)에 호출자가 같은 층에 그린 위젯 rect를 넘기면 끌기 무시·놓기 무효. 앱은 찾기 위젯과 숨김 상태의 옵션 토글 띠(`FindWidgetOutput.rect`, 새 필드 `editor-find-widget.rs` 153·305·995), editor-95 말풍선의 직전 프레임 노드(`Messages::painted`)를 넘깁니다(`APP/domains/editor.rs` 6287, peek 편집기 `APP/editor-locations.rs` 1771) | UI 하네스 `호출자가_알린_같은_층_위젯_위로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다`(같은 끌기를 위젯 없이 하면 표식이 옮겨지고 본문이 바뀌는 대조 포함). 실제 App `실제_app의_찾기_위젯_위로_끌면_표식을_옮기지_않고_편집기_위_예약_영역이라_놓아도_본문을_바꾸지_않는다`(편집기 안 대조 끌기에서 표식 검출 확인 뒤 찾기 위젯 위 표식 없음), `실제_app의_말풍선_위로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다`. 앱 연결 줄을 넣기 전 두 App 검사가 실패(찾기: `!has_drop_marker` 단언, 말풍선: 놓기가 본문을 옮겨 커서가 바뀌고 말풍선이 닫힘)함을 확인한 뒤 연결 |
| 3. reveal smooth | `dnd.js` 169-175 `revealPosition(position, ScrollType.Immediate)` | `ViewWrite::Reveal`이 `ScrollState.immediate_reveal`에 그 byte를 남기고, 적용된 reveal이 같은 byte일 때만 그 프레임 스크롤을 즉시로(`editor_surface.rs` 2727·3248·3428·3463·4669) | UI 하네스 `부드러운_스크롤이_켜져도_표식_드러내기는_즉시_스크롤한다` |

1·2a·3과 `drag_and_drop` 가드는 이 수정 회차 앞부분(중단 뒤 이어받음)에 들어간 변경이라 구현 전 실패 기록은 남아 있지 않습니다. 이번에 코드를 다시 읽어 원본 분기와 대조했고 검사가 통과함을 확인했습니다.

### 7.2 `editing::drag_and_drop` 가드

이동(`copy == false`)에서 대상이 선택 안쪽(`start < target < end`)이면 `EditorError::InvalidBoundary`(`ED/editing.rs` 1784-1786). 가드가 없으면 대상 < 선택 길이일 때 `target - text.len()`이 debug 빌드에서 overflow panic입니다(코드 대조, 가드 없는 빌드로 실행하지는 않음). 검사: `tests/drag-and-drop.rs` `읽기_전용_문서와_글자_경계가_아닌_대상은_편집하지_않는다`에 선택 `0..7`, 대상 1 사례.

### 7.3 남은 차이(판정 근거)

- 기존 코드 액션 "No code actions available" 말풍선(`UI/editor-code-actions.rs` 390 `interactable(false)` Area)은 `layer_id_at`이 비상호작용 Area를 건너뛰어 끌기 무시 대상에 들지 않습니다. editor-95의 "코드 액션 말풍선을 `Messages`로 통합할지" 메인 결정 항목에 묶여 있고, 통합하면 7.1 2b의 노드 전달로 함께 닫힙니다.
- 4절 4번(본문 I-beam 없음, 이번 변경 전부터의 표시 차이)과 5번(점선 픽셀), 6절의 "끌기 중 그리기 panic 검사"(boundary-2 병합 뒤)와 "한 프레임 안 이동+놓기"는 그대로입니다.
- 판정: 4절 1~3과 리뷰가 든 4건은 원본 분기대로 바뀌었고 남은 것은 위 표시 차이와 다른 행(editor-95)의 결정 항목이라 complete를 유지합니다. 메인이 더 보수적으로 보면 "남은 것: 코드 액션 말풍선 위 끌기(editor-95 통합 결정)"로 partial입니다.

### 7.4 실행한 명령(target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor-defaults`, 모두 `--locked --offline`)

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet ... native/taide-native-editor ... --test drag-and-drop` | 3 passed |
| `cargo test --quiet ... native/taide-native-ui ... --features native-host,inspection --test editor-drag-drop` | 12 passed |
| `cargo test --quiet ... native/taide-native-ui ... --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | lib 298 + 통합 481 passed, 실패 0 |
| `cargo test --quiet ... native/taide-native-app ... --lib -- editor_drag_drop_tests --test-threads=2` | 앱 연결 전 1 passed 2 failed → 연결 뒤 3 passed |
| `cargo check --quiet ... native/taide-native-ui ... --features native-host,inspection --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet ... native/taide-native-app ... --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet ... native/taide-remote-web ... --target wasm32-unknown-unknown --lib` | 통과(동결 remote-web 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-{ui,app,editor}/Cargo.toml -- --check` | 차이 없음(lane 파일에 `cargo fmt` 적용 뒤, `git status`로 lane 파일만 바뀜 확인) |

앱 lib 넓은 실행과 휴지통 제외는 `2026-12-01-native-lane-editor-defaults-message-bubble.md` 7.4절에 함께 적었습니다.
