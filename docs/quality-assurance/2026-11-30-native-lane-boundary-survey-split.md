# boundary lane 1/3 survey-split: 편집기 입력·그리기·적용 단계 분리 (shell-12)

> 작성일: 2026-11-30 · lane `lane/boundary`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary`) · 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-A2, `docs/handoff/native-completion/10-remaining-shell.md` 3.3절, 메인 채택 결정(31-A2 A안 입력 선처리, 루트 재시도 = commands-ui 결정 1 A)

## 1. 대상과 범위

- 대상 ID: shell-12(같은 기능 commands-ui-82). 이 묶음은 31-A2 절차 1(조사 표), 절차 2(실패 검사 먼저), `show_request*`의 입력·그리기·적용 단계 분리입니다.
- 이 묶음에서 하지 않은 것(다음 묶음): `EditorSurfaces`의 `begin_*`/`finish_*`/`discard_*` 짝과 메인 slot·보조 창 경계 배치(절차 4·5), 앱 `tab_content`·`show_document`의 `&mut` 필드 분류 확정과 hot-exit mirror 실제 App 검사, 루트 `errorBoundary.app` 경계.

## 2. 원본 동작 근거

- `src/shared/ui/error-boundary.tsx` 32-126: 자식 render 오류를 그 subtree만 fallback으로 바꾸고, fallback은 `role='alert'`, 영역 라벨, `errorBoundary.description`, 개발 빌드 stack, `common.retry`(새 mount). 근거 정리는 `10-remaining-shell.md` 3.3절 (b).
- 편집기 경계: `src/widgets/app-shell/project-shell.tsx` 155-159(`errorBoundary.editorArea`), 보조 창 `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 137-141.
- 결정: `docs/acknowledge/2026-10-26-native-autonomous-continuation.md` 32행 A(경계 안은 snapshot 읽기 + 영역 소유 상태 + intent 출력, 공유 상태 변경은 render 밖 트랜잭션). 기각된 C안의 위험(편집 중 panic 뒤 깨진 문서 저장)이 이 분리의 이유입니다.

## 3. 절차 1 조사 표: `store` 호출과 editing·language_typing 호출의 분류

줄 번호는 분리 뒤 `native/taide-native-ui/src/editor_surface.rs` 기준입니다. 단계: 입력 = `show_request_staged` 1864~2659(경계 밖, `&mut EditorStore`), 그리기 = 2662~4401의 closure(경계 안, `store: &EditorStore`로 가려 `EditorStore` 쓰기가 컴파일되지 않음), 적용 = 4402~끝(경계 밖, 그리기가 끝났을 때만).

정정(2026-11-30, 리뷰 반영): "그리기 단계는 읽기만"은 `EditorStore`(문서·undo·view 상태)에만 맞습니다. 그리기 closure가 부르는 앱 provider는 `&mut self`라 앱의 view 소유 위젯 상태를 바꿉니다: problems `current`(`APP/editor-problems.rs` 280, 표시 중 marker 좌표·revision 동기화, 문제가 사라지면 `session.shown = None`), locations `current`(`APP/editor-locations.rs` 1484, `preload`가 `attempted`에 경로를 기록하고 `ReadPeekModels`를 provider의 지역 명령 목록에 넣음), completion `inline_edit`(`APP/editor-completion-provider.rs` 369, AI 편집 응답 poll·세션 닫기·`edit_notices`), completion `preview`(같은 파일 624, AI 인라인 제안 `observe`), fold control 칠하기(아이콘 텍스처 cache). code actions `current`는 `&self`(그리기 3539는 `code_actions.as_ref()`)라 바꾸지 않습니다. panic pass 처리는 root-boundary QA 8.2절입니다.

### 3.1 입력 단계(경계 밖)

| 줄 | 호출 | 분류 | 비고 |
| --- | --- | --- | --- |
| 2007 | `store.take_display` | 표시 cache | projection으로 옮겨 그리기가 다시 씀 |
| 2014 | `code_actions.reveal_message(store, ..)` | 뷰 상태 | 메시지 reveal 요청 |
| 2016 | `store.take_formatting_scroll` | 뷰 상태 | 1회성 요청 |
| 2036 | `completion.begin(ui, store, ..)` | 위젯 provider | 완성 세션 시작 |
| 2048~2080 | `documentation.input`, `locations.input`, `definition_link.input`(`ui, store, ..`) | 위젯 provider | 그 위젯이 가진 키·포인터 event 소비 |
| 2041, 2090 | `inline_edit`, problems `current` | 읽기 | |
| 2126 | `auto_closed.follow(store, ..)` | 읽기 | 추적 상태는 `InputState` |
| 2166 | `color_decorators::swatches(.., store, ..)` | 읽기 | |
| 2347, 2621 | `store.set_composition(view, None)` | IME 조합 | focus 잃음·focus 없음 |
| 2394, 2545 | `apply_sticky_action(ui, store, ..)`(451~: `set_composition`, `break_undo_group`, `set_view_state`, `request_selection_reveal`, `click_fold`) | 뷰 상태·IME·undo 경계 | sticky scroll 포인터·키 event |
| 2423, 2507, 2524 | problems `provider.execute`, `execute_problem_shortcut`(247~) | 위젯 provider | 다음 문제로 이동(선택 변경) |
| 2495, 2554 | `editor_keymap(ui, store, ..)` | 입력→문서 변경 | 앱 편집 명령 |
| 2498, 2557 | `follow_indent_options(store, ..)` | 읽기 | |
| 2574 | `body_input` → `input`(4710~, 4861~) | 입력→문서 변경 | 3.3 표 |
| 2630 | `maintain_folds(store, ..)`(537~: `reconcile_folds`, `reveal_carets`, `run_*fold_command`, `set_view_state`) | 뷰 상태 | 접기 명령·접힘 정리 |
| 2644 | `store.bracket_model` | 표시 cache | 그리기 2446에서 옮김(문서별 괄호 모델 cache) |
| 2658 | `store.take_scroll_restore` | 뷰 상태 | 그리기 2707에서 옮김(1회성 요청) |
| 2659 | `store.take_selection_reveal` | 뷰 상태 | 그리기 2748에서 옮김(1회성 요청) |

### 3.2 그리기 단계(경계 안, `EditorStore`는 읽기만)와 적용 단계로 옮긴 쓰기

| 원래 줄(분리 전) | 호출 | 분류 | 분리 뒤 |
| --- | --- | --- | --- |
| 2459, 2467, 2516 | `tracked_layers`, `changes_since` | 읽기 | 그리기 |
| 2481, 2544, 2558, 2563, 3299 | `inline_edit`, `completion.preview`, locations·problems·code actions `current` | `EditorStore` 읽기. 앱 provider는 `&mut self`로 view 소유 위젯 상태(문제 위젯, peek 선로드 표시, AI 편집·인라인 제안 세션)를 바꿈(위 정정), code actions `current`만 `&self` | 그리기 |
| 3916 | `selection_anchor` | 읽기 | 그리기 |
| 3163 | `set_view_state`(스크롤 반영) | 뷰 상태 | `ViewWrite::State` → 적용 4448 |
| 3411~3420 | `set_composition(None)`, `break_undo_group`, `set_view_state`, `set_wrap_affinities`(포인터 선택) | 포인터 intent(IME·undo 경계·뷰 상태) | `ViewWrite::Pointer` → 적용 4456~4459, 같은 순서 |
| 3444 | `click_fold` | 포인터 intent(접기) | `ViewWrite::Fold` → 적용 4462 |
| 3756 | `locations.paint(ui, store, ..)`(peek 미리보기 편집기 `render_preview`, `execute`) | 위젯 provider | 그리기는 zone·anchor·clip만 계산, 적용 4477 |
| 4013~4038 | 스크롤바 slider 칠하기 | 그림 | 그리기는 rect·색만 계산, 적용에서 locations 다음에 칠함(원본 z순서 유지) |
| 4074 | `set_display` | 표시 cache | 적용 4500 |

### 3.3 적용 단계(경계 밖, 그리기가 끝났을 때만)

| 줄 | 호출 | 분류 |
| --- | --- | --- |
| 4442~4466 | 기록한 `ViewWrite` 순서대로 | 뷰 상태·IME·undo 경계·접기 |
| 4477 | `locations.paint(ui, store, ..)` | 위젯 provider |
| 4500 | `set_display` | 표시 cache |
| 4534, 4547, 4554 | `ai_edit.show`, `rename.show`, `code_actions.show`(`ui, store, ..`) | 위젯 provider(수락 → 문서 변경) |
| 4569, 4574, 4593 | `take_display`, popup이 놓아준 키의 `body_input`, `set_display` | 입력→문서 변경 |
| 4611, 4632 | `completion.paint`, `completion.command` | 위젯 provider(클릭·도구 모음 수락 → 문서 변경) |
| 4613, 4647 | completion `current`, `keyboard_link` | 읽기 |
| 4651, 4664 | `documentation.paint`, `definition_link.paint` | 위젯 provider |

### 3.4 `body_input`·`input`(입력 단계, popup이 놓아준 키는 적용 단계)

| 줄 | 호출 | 분류 |
| --- | --- | --- |
| 4737 | `editor_keymap(ui, store, ..)` | 입력→문서 변경 |
| 4744, 4773, 4748, 4776, 4831, 4852 | completion `flush_commands`·`event`·`after_event`, documentation `after_event` | 위젯 provider |
| 4803 | `documentation.event(ui, store, ..)` | 위젯 provider |
| 4787, 5034 | `editor_formatting_input::Input::typed(store, ..)` | 읽기 |
| 4883, 4888 | `clipboard_text` | 읽기 |
| 4892, 4902 | `cut`, `paste` | 입력→문서 변경 |
| 4918, 4968 | `language_typing::type_text` | 입력→문서 변경 |
| 4966 | `language_typing::commit_composition` | 입력→문서 변경 |
| 4987 | `compose_text(.., "")` | 입력→문서 변경 |
| 4936, 4946, 4948, 4961, 4971 | `set_composition` | IME 조합 |
| 5004, 5011 | `move_selection_displayed`, `select_all` | 뷰 상태 |
| 5013, 5016 | `store.undo`, `store.redo` | 입력→문서 변경 |
| 5019, 5031 | `language_typing::delete_backward`, `insert_line_break` | 입력→문서 변경 |
| 5022, 5025, 5028, 5038, 5041 | `delete_forward`, `delete_word`, `delete_to_line_start`, `tab_with_language`, `run_line_command(OutdentLines)` | 입력→문서 변경 |
| 5078~5088 | `break_undo_group`, `set_view_state`, `set_wrap_affinities`(Escape로 주커서만) | 뷰 상태·undo 경계 |

## 4. 구현

- `native/taide-native-ui/src/editor_surface.rs`
    - 기존 진입(`show`·`show_presented`·`show_tokenized`·`show_request*`)의 공통 경로 `show_request_inner`는 시그니처를 유지하고 `show_request_staged(.., Direct)`를 부릅니다. `Direct`의 건너뜀 타입이 `Infallible`이라 `let Ok(output) = ..`가 반박 불가 패턴이고, 동결 remote-web이 쓰는 공개 시그니처(`NativeEditor`·`EditorOutput`·`EditorAppearance`)는 바뀌지 않았습니다.
    - `show_request_staged<Stage: PaintStage>`: 입력 단계 코드는 그대로 두고, 그리기 구간에 있던 `bracket_model`(문서별 cache 갱신, `&mut`)과 1회성 요청 `take_scroll_restore`·`take_selection_reveal`을 입력 단계 끝으로 옮겼습니다. 사이에 이 값들을 쓰는 호출이 없어 순서가 관찰되지 않습니다.
    - 그리기 단계는 `let store: &EditorStore = store;`로 가린 closure이고 `stage.paint(ui, rect, closure)`로 실행합니다. 그리기 안의 store 쓰기는 컴파일되지 않으므로 `ViewWrite`(`State` = 원래 3163, `Pointer` = 원래 3411~3420의 네 호출, `Fold` = 원래 3444)로 기록하고, 적용 단계가 기록 순서대로 같은 store 함수를 부릅니다. 그리기의 줄·캐럿·IME 좌표는 원래부터 지역 `state`를 썼으므로 포인터 결과가 같은 frame에 그려집니다. 쓰기와 그 뒤 읽기 사이에 끼는 store 읽기는 code actions `current`(접힘만 읽음, `bulb_position`)와 `selection_anchor`(`set_view_state`가 바꾸지 않는 cursor memory anchor)뿐이라 값이 같습니다.
    - peek(locations) 위젯은 미리보기 편집기(`render_preview`)와 명령(`execute`)에 `&mut EditorStore`가 필요해 적용 단계에서 실행합니다. 그리기는 zone·anchor·clip만 계산합니다. 원래 peek 뒤에 칠하던 스크롤바 slider는 그리기에서 rect·색만 계산하고 적용 단계에서 peek 바로 다음에 칠해 z순서(스크롤바가 위)를 유지합니다. focus id 모음은 peek가 갱신하므로 peek 뒤로 옮겼습니다. 그 뒤(`set_display`, inlay hint tooltip, AI edit, rename, code actions, popup이 놓아준 키, completion, 도구 모음, documentation, definition link)는 원래 순서 그대로입니다.
    - `PaintStage` trait: `Direct`(경계 없음)와 `pub struct EditorBoundary { instance, colors, text }`(`error_boundary::show_instance`를 `Region::EditorArea`로 호출, `Shown`일 때만 값).
    - `pub fn show_request_bounded`(native-host): `show_request_with_code_lenses`와 같은 인자 + `EditorBoundary`. 경계가 fallback이면 입력 단계 없이 rect를 할당하고 fallback만 그려 `Ok(None)`. 그리기가 panic하면 그 편집기 `InputState`(egui temp data)를 지워 재시도 때 새 mount로 그리고 `Ok(None)`.
- `native/taide-native-ui/src/editor-paint.rs`: `Layers::scrollbar`(칠하기)를 `scrollbar_fill`(색 반환)으로 바꿨습니다. 호출처는 편집기 스크롤바 한 곳입니다.
- `native/taide-native-ui/src/error-boundary.rs`: `Region::EditorArea`(`errorBoundary.editorArea`, 원본 `project-shell.tsx` 157과 같은 키, 카탈로그에 이미 있음), `show_instance` 앞부분을 `mounted_state`로 꺼냄(규칙 동일), `pub(crate) fn is_failed`(native-host).
- 검사 `native/taide-native-ui/tests/editor-boundary.rs` 4건: 화면 위 탭 바 라벨 + 좌우 두 pane에 각각 `show_request_bounded`(instance = pane).

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check` | 통과 |
| `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --locked --offline --target-dir …/targets/boundary` | 통과(경고는 vendored egui·editor crate·`tests/workbench.rs` 2148의 기존 것) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir …` | 통과(경고는 remote-web 소스의 기존 것, UI crate 경고 없음) |
| UI `cargo test --features native-host,inspection -- --skip snippet_` | lib 289, 통합 대상 26개 400건 통과. `snippet-parser`의 bun oracle 1건은 worktree에 `node_modules`가 없어 실패(이름이 `snippet_` 필터에 걸리지 않음, 이 변경과 무관), 그 뒤 대상은 cargo가 멈춰 따로 실행 |
| UI `--test theme-portable --test workbench` | 3, 47 통과(경계 검사 8건 포함) |
| UI `--test editor-boundary` | 4 통과(아래) |
| 앱 `cargo check --all-targets` | 통과(경고는 손대지 않은 앱 파일의 기존 것) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --tests --features inspection …` | 통과(UI crate 진단 0건) |
| 앱 lib, seams 문서 352행의 editor·preview 필터 + `error_boundary`, `--test-threads=2` | 620건 중 619 통과. `application::context_menu_tests::실제_추가_경계_보조창_메뉴는_클립보드와_터미널의_소유_pane을_보존한다` 1건이 `body_view` unwrap(보조 창 tab의 view 부착을 한 frame만 기다림)으로 실패했고 단독 재실행(`--exact --test-threads=1`) 1통과. view 부착은 편집기 호출 전 앱 코드라 이 변경과 무관한 부하 흔들림으로 기록합니다 |
| UI `--test editor-boundary --test editor_surface`(rustfmt 뒤 재실행) | 4, 88 통과 |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/editor.rs` 6119행 `show_request_with_code_lenses` → `show_request_inner` → `show_request_staged(.., Direct)`이므로 앱의 모든 편집기 그리기가 이번 세 단계 경로를 지나고, 위 앱 lib 619건이 그 경로를 실행합니다. 경계 진입 `show_request_bounded`는 아직 앱이 부르지 않습니다(다음 묶음).

`editor-boundary` 4건:

1. `편집기_그리기_panic은_입력_단계의_편집만_남기고_그_pass의_포인터_선택을_버리며_fallback을_보인다`: 같은 frame에 글자 입력 + 둘째 줄 포인터 누름 + `inject_instance_panic(EditorArea, 왼쪽 pane)`. 대조군(panic 없음)은 선택이 둘째 줄 끝, panic 쪽은 입력 단계 선택(글자 뒤)에 남음. 본문은 입력이 한 번만 적용(`x` + 원문, discard pass 2회에도 중복 없음), revision +1·dirty가 대조군과 같음, undo 한 번이면 원문. fallback 문구 3개·개발 빌드 stack(`synthetic native error boundary panic in EditorArea`)·`Alert`가 왼쪽 pane rect와 같고 focus. 두 pass 모두 오른쪽 편집기 표시.
2. `한_pane의_편집기_panic_뒤에도_다른_pane_편집기와_탭_바는_그려지고_입력을_받는다`: 다음 frame에도 탭 바 라벨·오른쪽 본문 표시, 오른쪽 위젯 상태 유지, 오른쪽에 focus를 주면 입력이 오른쪽 문서에만 들어감.
3. `재시도는_편집기_위젯_상태를_새로_mount하고_공유_문서와_선택은_유지한다`: panic 전 위젯 상태 있음 → panic frame과 fallback frame에 없음(`is_body_focus_target` 거짓) → `common.retry` 클릭 다음 frame에 다시 그려지고 위젯 상태가 새로 생김, alert 없음, 문서와 store 선택은 panic 전 입력 단계 결과 유지.
4. `경계_안_편집기의_포인터와_키_입력은_같은_frame의_선택과_캐럿_ime_위치에_반영된다`(성능 확인): 포인터 클릭 frame에 store 선택이 둘째 줄 끝이고 그 frame의 IME 캐럿 rect가 정확히 한 줄 높이만큼 내려감. 다음 frame 글자 입력도 그 frame에 선택·캐럿 x가 바뀜. 포인터 결과가 한 frame 늦게 그려지지 않습니다.

실패 검사 먼저: 위 파일은 분리 전 코드에 `show_request_bounded`·`EditorBoundary`·`Region::EditorArea`가 없어 컴파일되지 않는 상태로 시작했습니다. 구현을 끄는 편집은 규칙상 하지 않았고, 1번의 panic 없는 대조군이 같은 입력에서 포인터 쓰기가 적용되는 쪽을 함께 보여 줍니다.

## 6. 원본과 다르게 둔 점(근거)

1. 경계 위치: 원본은 편집기 영역 전체(`EditorArea`: pane tree·탭 바·탭 내용·문제 패널)를 하나로 감쌉니다. 31-A2 절차 5(instance = pane id)와 절차 2(b)(같은 창 다른 pane과 탭 바가 계속 그려짐)를 따라 진입점은 pane의 편집기 내용만 감쌉니다. 앱에 놓는 최종 위치는 다음 묶음에서 정하며, 10 문서 (d) 2.2의 slot 단위안과 다릅니다.
2. A안이므로 panic frame의 입력 단계 편집은 남습니다(10 문서 (e) "입력이 적용됨(A)"). 원본 Monaco도 오류 전에 적용된 model 편집을 유지합니다.
3. peek·popup(completion, documentation, rename, code actions, AI edit, definition link, inlay hint tooltip)은 적용 단계(경계 밖)에서 실행되므로 그 안의 panic은 지금처럼 앱 종료입니다. 이 위젯들을 읽기 전용 그리기 + intent로 바꾸는 일은 남은 범위입니다.
4. 오류(`EditorError`) 경로: 그리기 단계가 오류를 내면 그 frame의 뷰 상태 쓰기가 하나도 적용되지 않습니다(전에는 오류 지점 앞의 쓰기가 남았음). 1회성 요청(scroll restore, selection reveal)은 그리기 전에 꺼내므로 그리기 오류에도 소비됩니다. 정상 경로에는 차이가 없습니다. 보강(2026-11-30, 리뷰 반영): panic 경로도 같습니다. 입력 단계에서 꺼낸 `take_scroll_restore`·`take_selection_reveal`·`take_formatting_scroll`은 그 pass가 panic이면 소비만 되고 되돌리지 않으므로 재시도 뒤 그 reveal·스크롤 복원은 일어나지 않습니다. `take_display`로 꺼낸 표시 cache도 적용 단계의 `set_display`가 건너뛰어져 다음 그리기에서 다시 계산합니다(cache라 결과 같음). 되살리지 않은 근거: 10 문서 3.3 (d) 2.7 (나)가 편집기 위젯 상태를 "경계가 잡으면 사라지는" 원본 Monaco 상태로 분류했고, 되살리려면 동결 remote-web이 쓰는 editor crate store에 되돌림 API를 더해야 합니다. 원본 TS에서 reveal 요청의 수명은 이번에 대조하지 않았습니다.
5. panic 뒤 재시도는 편집기 위젯 상태(`InputState`: popup·스크롤 애니메이션·포인터 선택 진행 등)만 새로 만들고, 여러 pane이 공유하는 `EditorStore`의 문서·선택·스크롤은 유지합니다. 원본 재mount도 model과 저장된 view 상태를 다시 씁니다.
6. `Region::EditorArea`의 `is_unmounted_while_hidden`은 10 문서 (d) 2.1대로 참입니다(그려지지 않은 frame 뒤 새 mount). pane별 진입에서 탭을 바꿔 편집기가 안 그려지면 fallback이 풀리므로, 앱 배치 때 원본(영역 전체가 fallback이라 탭 전환 불가)과 맞출지 다음 묶음에서 확인합니다.

## 7. 남은 범위

- 31-A2 절차 4의 `EditorSurfaces` `begin_*`/`finish_*`/`discard_*` 짝, 절차 5의 메인 slot·보조 창 배치(앱 `tab_content`가 `show_request_bounded` 사용), 앱 `&mut` 필드 (가)~(마) 분류 확정, 실제 App 검사(hot-exit mirror가 panic 뒤에도 저장, 보조 창).
- 루트 `errorBoundary.app` 경계와 재시도 의미(commands-ui 결정 1 A).
- peek·popup의 경계 안 이동(읽기 전용 그리기 + intent).
- 31-B4 keypress→paint 측정, 31-B3 fallback 픽셀 대조.
- 실행하지 않은 검사: UI `snippet-parser`·`snippet-session`(bun oracle, worktree에 `node_modules` 없음), 앱 전체 테스트(메인 병합 게이트), `string_audit`(새 사용자 문구 없음: 영역 라벨은 기존 카탈로그 키).
