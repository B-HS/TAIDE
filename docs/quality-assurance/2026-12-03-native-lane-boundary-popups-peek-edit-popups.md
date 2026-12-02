# boundary-popups lane 1/2 peek-edit-popups: 텍스트 편집기 peek·AI 편집·이름 바꾸기·코드 동작 그리기의 경계 안 이동 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · lane `lane/boundary-popups`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-popups`, 시작 커밋 `d80bf720`, 미커밋 변경으로 반환) · 근거: 메인 채택 결정(2026-12-03 이 lane 지시 1~7번), `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 3.3·7.1절, `docs/quality-assurance/2026-12-01-native-lane-boundary-2-tab-contents-b.md` 3~7절, `docs/quality-assurance/2026-11-30-native-lane-boundary-editor-boundary.md`

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 이 lane 지점 판정은 두 행 모두 partial입니다(8절).
- 이 묶음에서 끝낸 것: `NativeEditor::show_request_staged`의 적용 단계(그리기 closure가 끝난 뒤)에서 그리던 위젯 가운데 peek(바깥 틀과 편집 가능한 내장 편집기), AI 편집(미리보기 영역과 위젯), 이름 바꾸기 입력, 코드 동작(lightbulb·메뉴·메시지)의 그리기를 그 pane의 `(Region::EditorArea, pane)` 경계 안으로 옮겼습니다. 이 위젯들의 그리기는 `&EditorStore`만 받고, 세션 시작·종료·provider 요청·문서 편집은 효과 값으로 돌려 적용 단계가 실행합니다.
- 이 lane의 공용 형태(5절)를 정했습니다. 다음 묶음(2/2)이 같은 형태로 나머지(스크롤바 fill, inlay hint tooltip, 완성 목록·inline suggest toolbar, hover·signature, 정의 링크)를 옮깁니다.
- 기능표 shell-12·commands-ui-82 행과 `docs/handoff` 영역 문서는 지시대로 고치지 않았습니다(세 lane 병합 뒤 메인이 갱신). 판정 제안은 8절입니다.

## 2. 원본 동작 근거

- 경계 범위: `src/widgets/app-shell/project-shell.tsx` 150-160행의 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. Monaco의 peek(zone widget), rename input, code action 메뉴·lightbulb, AI 인라인 편집 위젯은 모두 그 편집기 DOM 안에 그려지므로 같은 경계 안입니다.
- 재시도: `src/shared/ui/error-boundary.tsx` 32-126(재시도 = 새 mount). 새 Monaco 인스턴스에는 이전 인스턴스의 peek·rename input·code action 메뉴·AI 편집 위젯이 없고, store(문서·undo)는 남습니다.
- React 경계는 render 오류만 잡고 이벤트 handler 오류는 잡지 않습니다. 원본에서 Enter로 rename을 수락하거나 메뉴 항목을 고르는 것은 handler라 뒤따른 render 오류가 되돌리지 않지만, 이 lane은 메인 결정 1·3("그리기 중에 알게 되는 입력은 효과 값으로 돌려주고 적용 단계가 실행", "한 조각이 panic 하면 그 pass의 다른 조각 출력도 적용하지 않음")을 따릅니다. native는 egui 즉시 모드라 이 입력이 그리기 호출 안에서 판정되기 때문입니다.

## 3. 조사 표: 적용 단계에서 그려지는 것(현재 코드 기준)

root-overlays-verdict QA 3.3절 형식입니다. "적용 단계"는 `show_request_staged`에서 `stage.paint`가 끝난 뒤입니다. 순서는 코드 순서이고 이번 묶음에서 바꾸지 않았습니다.

### 3.1 바깥 편집기의 적용 단계

| 순서 | 지점 | 입력 단계(경계 밖) | 그리기(경계 안) | 적용(그리기가 끝났을 때만, 경계 밖) | 상태 |
| --- | --- | --- | --- | --- | --- |
| 1 | `ViewWrite` 적용(선택·스크롤·접기·reveal) | | | store 쓰기 | 적용(변경 없음) |
| 2 | (이번) peek 바깥 틀(`editor_locations::State::paint_chrome`: 머리, 닫기, 제목, 목록, sash) | `State::input`(목록·버튼 클릭과 키는 직전 frame scene으로 처리, 변경 없음) | `&EditorStore`·`&dyn Provider`, 위젯 소유 상태(접힘·스크롤·비율·focus) | 없음 | 경계 안(주입 지점 `editor.peek`) |
| 3 | (이번) peek 내장 편집기(`Provider::render_preview`) | 내장 편집기 자신의 입력 단계(키·IME·클립보드·명령 편집), 찾기 위젯 | 내장 편집기 그리기 단계와 그 위젯(같은 instance에 합류) | 내장 편집기 자신의 적용 단계 | 경계 안(주입 지점 `editor.nestedEditor`), 4.2 참고 |
| 4 | (이번) peek 꼬리(`paint_tail`: 높이 조절 handle, scene 기록) | | 위젯 소유 상태 | 없음 | 경계 안 |
| 5 | 스크롤바 fill(`scrollbar_fills`의 `rect_filled`) | | | 바로 그림 | 밖(다음 묶음) |
| 6 | `store.set_display` | | | 표시 cache store 쓰기 | 적용(변경 없음) |
| 7 | inlay hint tooltip(`editor_inlay_hints::show_tooltips`) | | | 바로 그림 | 밖(다음 묶음) |
| 8 | (이번) AI 편집 미리보기 영역(`editor_ai_edit::paint_preview`)과 위젯(`State::show`) | | `&EditorStore`, 위젯 소유 상태(입력 글자·focus), provider 읽기(`inline_edit` poll, `code`) | `State::apply`: 지시문 반영, 닫기, 제출, 수락(문서 편집) | 경계 안(주입 지점 `editor.aiEdit`) |
| 9 | (이번) 이름 바꾸기 입력(`editor_rename::State::show`) | 바깥 편집기는 키를 남겨 둠(`rename_active`) | `&EditorStore`·`&dyn Provider`, 입력 글자 | `Effect::apply`: 수락(`accept`)·취소(`cancel`) | 경계 안(주입 지점 `editor.rename`) |
| 10 | (이번) 코드 동작 lightbulb·메뉴·메시지(`editor_code_actions::State::show`) | 메시지 reveal(`reveal_message`, 변경 없음) | `&EditorStore`·`&dyn Provider`, 선택 행·펼침 | `Effect::apply`: 열기·고르기·닫기(순서대로) | 경계 안(주입 지점 `editor.codeActions`) |
| 11 | 돌려준 이벤트 재처리(`body_input`, 이름 바꾸기·코드 동작이 놓은 키) | | | 문서 편집(입력) | 적용 단계에 둠(입력이므로 경계 밖이 맞음) |
| 12 | 완성 목록(`completion.paint`)·inline suggest toolbar(`editor_inline_suggest_toolbar::show`, `completion.command`) | | | 바로 그림·명령 실행 | 밖(다음 묶음) |
| 13 | hover·signature(`documentation.paint`) | | | 바로 그림 | 밖(다음 묶음) |
| 14 | 정의 링크(`definition_link.paint`) | | | 바로 그림 | 밖(다음 묶음) |

적용 단계 전체를 다시 읽어 위 목록 밖의 그리기 호출이 없음을 확인했습니다(메인이 뽑은 목록과 같고, 6번 `set_display`와 1번 쓰기는 그리기가 아님).

### 3.2 peek 내장 편집기 주변(앱 `editor-locations.rs` `render_preview`)

| 지점 | 상태 |
| --- | --- |
| 미리보기 없음 문구("no preview available") | (이번) 경계 안 |
| 찾기 위젯(`editor_find_widget::show`, `&mut EditorStore`) | 밖(남음). boundary-chrome lane이 바깥 편집기의 찾기 위젯을 나누는 형태를 그대로 따라야 해서 병합 뒤로 미룸 |
| 내장 편집기(`show_request_joined`) | (이번) 입력 밖, 그리기·위젯 안, 적용 밖 |
| context menu(`editor_context_menu::show`, `&mut EditorStore`) | 밖(남음, 찾기 위젯과 같은 이유) |
| document highlight 그림, 참조 위치 테두리 | (이번) 경계 안. (수정 2026-12-03) context menu 바로 뒤, 아래 행의 명령 append·관찰보다 앞에서 그림(11절) |
| 명령 append, selection range·inlay hint·code lens·highlight·code action 관찰, focus·표시 줄 기록, 변경 보고, 더블클릭 열기 | 적용(경계 밖). (수정 2026-12-03) 그 pass의 조각이 실패하면 변경 보고만 하고 나머지는 하지 않음(11절) |

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/error-boundary.rs`: 지시의 `inject_paint_panic_at`·`paint_point_at`를 `paint_point` 바로 뒤(`injected_panic_point` 앞)에 넣었습니다. 내용은 지시와 같고 rustfmt 줄바꿈 2곳만 다릅니다(10절).
- `src/editor_surface.rs`
    - `PaintStage::rejoin(&self) -> Option<(JoinedBoundary, Self::Skipped)>`(기본 `None`)를 더했습니다. 기존 `paint` 서명과 `show_request_staged` 인자는 그대로입니다. `EditorBoundary`는 자기 instance를, `Direct`와 다른 stage는 기본값(`None`, 위젯을 경계 없이 그림)을 돌려줍니다.
    - `pub struct JoinedBoundary { instance }`: 그 pass의 편집기 영역 경계 instance. `JoinedBoundary::join(Option<Self>, ui, paint) -> Option<T>`가 `error_boundary::catch_outside`로 같은 key에 합류하고(fallback 중이면 실행하지 않음, panic이면 그 instance 실패 기록과 pass 폐기), `None`이면 경계 없이 바로 그립니다. `is_failed`는 그 pass에 어느 조각이 실패했는지 봅니다. `JoinedBoundary`는 `PaintStage`도 구현해 중첩 편집기의 그리기 단계를 같은 경계에 합류시키고, 끝에 `NESTED_PAINT_POINT`(`editor.nestedEditor`) 주입 지점을 둡니다.
    - `show_request_joined(.., boundary: Option<JoinedBoundary>) -> Result<Option<EditorOutput>, _>`: `show_request_with_code_lenses`와 같은 인자의 중첩 편집기 진입. `None` 경계면 기존 Direct와 같고, 경계가 이미 실패했으면 입력 단계도 건너뜁니다.
    - `show_request_staged` 적용 단계: `stage.paint` 앞에서 `Rejoin(stage.rejoin())`를 받아 두고, view 쓰기를 적용한 뒤 (가) peek는 `editor_locations::State::paint`에 경계를 넘기고 `false`면 pass 종료, (나) AI 편집·이름 바꾸기·코드 동작은 한 조각(`Rejoin::paint`)에서 그려 출력(focus id, 놓은 키, 효과)만 돌려받고, 끝났을 때만 효과를 AI 편집 → 이름 바꾸기 → 코드 동작 순서로 적용합니다. 어느 조각이든 끝나지 않으면 그 view의 `InputState`를 지우고(재시도 새 mount) `Ok(Err(skipped))`로 pass를 끝냅니다.
- `src/editor-rename.rs`: `show`가 `&dyn Provider`를 받고 `Output.effect: Option<Effect>`(`Accept { token, name }`·`Cancel { token }`)를 돌려줍니다. `Effect::apply`가 provider를 부릅니다. 주입 지점 `PAINT_POINT = "editor.rename"`은 효과를 정한 뒤 반환 직전입니다.
- `src/editor-code-actions.rs`: `show`·`show_message`가 `&dyn Provider`를 받고 `Output.effects: Vec<Effect>`(`Open`·`Select`·`Close`)를 돌려줍니다. 주입 지점 `editor.codeActions`(메뉴 그리기 끝, 효과를 정한 뒤).
- `src/editor-ai-edit.rs`: `show`가 `&EditorStore`를 받고 `Output.effects: Vec<Effect>`(`Instruction`·`Close`·`Submit`·`Accept`)를 돌려줍니다. 새 `State::apply`가 효과를 순서대로 실행하고 수락 성공이면 위젯 상태를 지우고 편집기에 focus를 돌립니다(이전 `show` 끝의 동작). 주입 지점 `editor.aiEdit`.
- `src/editor-locations.rs`: `paint`를 바깥 틀(`paint_chrome`, `&EditorStore`·`&dyn Provider`, 끝에 주입 지점 `editor.peek`) → 내장 편집기(`Provider::render_preview(.., boundary)`) → 꼬리(`paint_tail`)로 나누고 각 조각을 `JoinedBoundary::join`으로 합류시킵니다. 반환은 끝났는지(`bool`)입니다. `Provider::render_preview`에 `boundary: Option<JoinedBoundary>` 인자를 더했습니다.

### 4.2 앱(`native/taide-native-app`)

- `src/editor-locations.rs` `render_preview`: 받은 경계로 내장 편집기를 `show_request_joined`로 그리고, `None`(그 pass 실패)이면 context menu·명령·관찰을 건너뛰고 돌아갑니다(바깥 `locations.paint`가 `is_failed`로 pass를 끝냄). 미리보기 없음 문구, document highlight 그림, 참조 위치 테두리를 `JoinedBoundary::join`으로 감쌌습니다.
- `src/editor-locations-tests.rs`: `render_preview` 직접 호출에 `None` 인자(서명 맞춤).
- `src/domains/editor.rs` `show_document`: 바꾸지 않았습니다(`show_request_bounded` 인자·반환 그대로). panic pass의 discard(`discard_editor_region`)는 이미 그 pane view의 peek(`editor_locations.close`), AI 편집(`inline_edit.close`), 이름 바꾸기(`editor_rename.state.close`), 코드 동작(`dismiss`) 세션을 닫습니다.

## 5. 이 lane의 공용 형태(다음 묶음이 따름)

### 5.1 위젯 하나를 옮기는 절차

1. 위젯 함수의 store 인자를 `&EditorStore`로, provider 인자를 `&dyn Provider`로 바꿉니다. provider의 `&mut self` 메서드 가운데 읽기(poll·cache, 예: 완성 `inline_edit`, `code`)만 남는 경우는 기존 그리기 단계와 같은 "provider view 상태" 예외로 `&mut`를 유지하고 QA에 적습니다.
2. 위젯 안의 provider 요청·세션 시작과 종료·문서 편집 호출을 지우고, 그 자리에서 `Effect` 값을 만들어 `Output`에 담습니다. 위젯 소유 상태(입력 글자, 선택 행, egui focus 요청)는 그리기 안에서 그대로 바꿉니다. 효과 결과에 따라 위젯 상태를 바꾸는 것(예: AI 편집 수락 성공 뒤 초기화)은 `apply`로 옮깁니다.
3. 효과를 정한 뒤, 반환 직전에 `#[cfg(any(test, feature = "inspection"))] crate::error_boundary::paint_point_at(ui.ctx(), PAINT_POINT)`를 둡니다. 모듈 상단에 `#[cfg(any(test, feature = "inspection"))] pub const PAINT_POINT: &str = "editor.<위젯>";`를 둡니다. 이렇게 두면 "그 pass의 효과가 적용되지 않음"을 검사가 확인할 수 있습니다(예전처럼 그리기 안에서 provider를 불렀다면 panic 전에 이미 적용됨).
4. `show_request_staged` 적용 단계에서 그 위젯의 그리기를 `rejoin.paint(ui, |ui| ..)` 조각 안으로 옮기고(같은 조각에 여럿을 넣어도 됨, 그리던 순서는 유지), `Err(skipped)`이면 `InputState`를 지우고 `return Ok(Err(skipped))`. 효과는 모든 조각이 끝난 뒤 원래 순서대로 적용합니다.
5. 그 위젯 세션이 앱 view 상태에 있으면 앱 `discard_editor_region`이 닫는지 확인합니다(이번 4개 위젯은 이미 닫음).

### 5.2 효과 값의 형태

- `pub(crate) enum Effect { .. }`(위젯 모듈 안, 토큰 등 provider 호출에 필요한 값만), `Output { focus_ids, released, effect(s) }`.
- 적용: `Effect::apply(self, store, view, provider)` 또는 위젯 상태가 필요하면 `State::apply(&mut self, ui, store, view, editor, provider, effects) -> Applied { errors, changed }`.

### 5.3 주입 지점 이름

| 이름 | 위치 | 상수 |
| --- | --- | --- |
| `editor.peek` | peek 바깥 틀 끝(내장 편집기 앞) | `editor_locations::PAINT_POINT` |
| `editor.nestedEditor` | 중첩 편집기(peek 미리보기) 그리기 단계 끝 | `editor_surface::NESTED_PAINT_POINT` |
| `editor.aiEdit` | AI 편집 위젯 그리기 끝(효과를 정한 뒤) | `editor_ai_edit::PAINT_POINT` |
| `editor.rename` | 이름 바꾸기 입력 그리기 끝(효과를 정한 뒤) | `editor_rename::PAINT_POINT` |
| `editor.codeActions` | 코드 동작 메뉴 그리기 끝(효과를 정한 뒤) | `editor_code_actions::PAINT_POINT` |
| `editor.peekMatchBorders` | (수정 2026-12-03) 앱 `render_preview`의 참조 위치 테두리 그리기 끝 | 앱 `crate::editor_locations::PREVIEW_MATCH_PAINT_POINT` |

검사는 `error_boundary::inject_paint_panic_at(context, Region::EditorArea, Id::new(pane), <상수>)`로 겨냥합니다. 기존 `inject_paint_panic`(이름 없음)은 그대로 본문 그리기 closure의 첫 `paint_point`에서 터집니다.

## 6. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-popups`를 붙였습니다(아래 표에서는 생략). 경로 `…`는 `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-popups`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과. 경고는 손대지 않은 파일의 기존 것(`tests/workbench.rs` 2248 `unused_mut`, vendor `EPSILON`, editor `fetch_update`) |
| UI `cargo test --features native-host,inspection --lib --test editor-boundary-popups --test editor-boundary --test editor-rename --test editor-code-actions --test editor-locations --test editor-completion --test editor_surface --test diff-view --test workbench --test editor-documentation --test editor-inlay-hints --test editor-code-lenses -- --test-threads=2`(fmt 정리 뒤 재실행) | 603 통과, 실패 0: lib 322, diff-view 36, editor-boundary-popups 5(새), editor-boundary 5, editor-code-actions 13, editor-code-lenses 4, editor-completion 36, editor-documentation 14, editor-inlay-hints 3, editor-locations 15, editor-rename 6, editor_surface 88, workbench 56. `snippet-parser`·`snippet-session`(worktree에 node_modules 없음)은 이 묶음 변경과 무관해 넣지 않음 |
| remote-web `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(경고는 remote-web 소스의 기존 것, UI crate 진단 없음) |
| remote-web `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --tests --features inspection` | 통과(UI crate 진단 없음) |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 처음에는 새 코드의 줄바꿈 차이(지시의 주입 함수 2개 포함)를 rustfmt 출력대로 Edit로 고친 뒤 둘 다 통과 |
| 앱 `cargo check --all-targets`(구현 중) | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 `cargo build --example native-lsp-mock` | 통과(앱 lib 검사 준비) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests`(첫 실행) | 12 중 11 통과, 새 peek 검사 1 실패: panic frame 뒤 `body_rect(preview).is_none()` 단언. `Context::read_response`가 버린 첫 pass의 응답을 읽어 생긴 검사 설계 문제라 단언을 지움(peek 세션 닫힘·fallback·문서 단언은 그대로) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_boundary_tests error_boundary string_audit locations rename code_actions ai_edit css_tests symbol_location completion peek`, 휴지통 검사 3개 `--skip` | 269 통과, 실패 0(새 App 2건, 기존 경계 App 검사, `string_audit`, peek·rename·code action·AI 편집·완성·CSS 내장 서비스 검사 포함). fmt 정리와 위젯 조각 구조 정리 뒤 최종 코드로 다시 실행해도 269 통과(53.47s) |
| 앱 `cargo check --all-targets`(최종 코드) | 통과, 경고는 위와 같은 기존 것 |

새 검사:

1. UI `이름_바꾸기_입력_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_수락을_버리며_재시도_뒤_입력이_없다`: `show_request_bounded`로 그린 편집기에 이름 바꾸기 세션을 열고(focus id 있음) `inject_paint_panic_at(.., editor_rename::PAINT_POINT)` + Enter → 그 frame 마지막 pass가 fallback, `is_fallback_shown`, 원본 문서 revision·본문 그대로, provider `accept`·`cancel` 호출 없음. 하네스가 셸처럼 실패한 경계에서 세션을 닫고(앱 `discard_editor_region`과 같은 자리), 다음 frame에 fallback 문구, 재시도 클릭 뒤 편집기가 다시 그려지고 위젯 focus id가 없으며 undo할 것이 없음.
2. UI `코드_동작_메뉴_그리기_panic은_…_선택을_버리며_재시도_뒤_메뉴가_없다`: 열린 메뉴에서 Enter(첫 항목 고르기) frame에 `editor.codeActions` 주입 → `select`·`close` 호출 없음, 나머지는 1과 같음.
3. UI `ai_편집_그리기_panic은_…_수락_편집을_버리며_재시도_뒤_위젯이_없다`: 미리보기가 있는 AI 편집 세션(가짜 provider의 수락은 문서를 실제로 편집함)에서 Cmd+Enter frame에 `editor.aiEdit` 주입 → 지시문·닫기·제출·수락 효과가 하나도 실행되지 않고 문서 revision 그대로.
4. UI `peek_그리기_panic은_경계를_fallback으로_바꾸고_재시도_뒤_peek가_없다`: peek(대상 문서 2개 위치, 내장 편집기는 가짜 provider가 `show_request_joined`로 그림)를 연 뒤 `editor.peek` 주입 → fallback, 원본·대상 문서 그대로, 재시도 뒤 peek focus id 없음.
5. UI `peek_내장_편집기의_입력은_경계_밖에서_끝나고_그리기_panic은_바깥_편집기_경계를_fallback으로_바꾼다`: 내장 편집기에 focus를 준 뒤 글자 입력 frame에 `editor.nestedEditor` 주입 → 바깥 편집기 경계가 fallback, 대상 문서에는 입력 글자가 남음(내장 편집기 입력 단계는 경계 밖), 원본 문서 그대로.
6. App `실제_app은_이름_바꾸기_입력_그리기_panic에서_그_pass의_수락을_버리고_그_pane만_fallback으로_바꾸며_재시도_뒤_다시_연_입력의_수락은_적용한다`: 왼쪽 `left.scss`에서 F2로 내장 이름 바꾸기 입력을 열고, `$space` 입력 + Enter frame에 `editor.rename` 주입 → 왼쪽 pane만 fallback(오른쪽 편집기·탐색기 행·상태 표시줄 문제 토글 유지), 세션 닫힘, 4 frame 동안 문서 그대로(수락 효과가 실행됐다면 적용 중인 이름 바꾸기는 discard가 닫지 않아 문서가 바뀜). 재시도 뒤 본문 다시 mount, 세션 없음. 대조군: 다시 F2 → 같은 입력 → 문서가 `$space`로 바뀜.
7. App `실제_app은_peek_내장_편집기_그리기_panic을_그_pane만_fallback으로_바꾸고_peek를_닫으며_재시도로_본문을_새로_mount한다`: 같은 고정물에서 내장 CSS 서비스의 참조 peek(2개)를 열어 내장 편집기 본문이 왼쪽 본문 안에 그려진 뒤 `editor.nestedEditor` 주입 → 왼쪽 pane만 fallback(fallback alert가 내장 편집기 자리를 덮음), peek 세션 닫힘, 문서 그대로. 재시도 뒤 본문 다시 mount, 4 frame 동안 peek 없음.

LSP mock 대신 내장 SCSS 서비스의 참조 peek를 썼습니다(지시의 "정의 여러 개 → peek 열림"과 같은 peek widget·내장 편집기 경로이고 외부 서버 기동이 없음).

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`의 `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_document` → `NativeEditor::show_request_bounded` → `show_request_staged`(적용 단계) → `editor_locations::State::paint` → 앱 `Provider::render_preview` → `show_request_joined`, 그리고 위젯 조각 → `error_boundary::catch_outside(EditorArea, pane)`. App 검사 6·7이 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 이 위젯들이 `stage.paint`가 끝난 뒤(어느 경계도 실행 중이 아님) 그려져 `active_boundary()`가 `None`이므로 이름 붙은 주입이 터지지 않아 검사 1~7이 fallback 단언에서 실패하고, 실제 panic이면 앱 종료입니다. 또 provider 호출이 위젯 함수 안(주입 지점보다 앞)에 있었으므로 수락·고르기 효과 단언(1~3, 6)도 실패합니다. 새 API(`inject_paint_panic_at`, `JoinedBoundary`, `show_request_joined`, `PAINT_POINT`)가 없어 컴파일되지도 않습니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 bounded 편집기마다 `catch_outside` 1번(위젯 조각, `catch_unwind`), peek가 열려 있으면 2~4번 더(바깥 틀, 내장 편집기, 꼬리, 내장 편집기 위젯)과 작은 효과 값입니다. 문서 본문·결과 목록 복제는 없습니다. 같은 frame 반영: 키 입력은 지금처럼 입력 단계에서 적용되고, 위젯은 view 쓰기 적용 뒤 같은 frame에 그려집니다(순서 변경 없음).

## 7. 원본과 다르게 둔 점(근거)

1. 효과 적용 순서: 이전에는 AI 편집의 효과(닫기·제출·수락)가 AI 편집 `show` 안에서 바로 실행된 뒤 이름 바꾸기·코드 동작을 그렸습니다. 이제 세 위젯을 모두 그린 뒤 AI 편집 → 이름 바꾸기 → 코드 동작 순서로 효과를 실행합니다. 같은 frame에 둘이 함께 열려 있을 때만 차이가 납니다(그 frame 안의 그리기가 효과 전 상태를 읽음). Direct 호출자도 같은 순서가 되며 기존 UI·앱 검사 결과는 그대로입니다(6절).
2. view 쓰기는 위젯 조각 전에 적용됩니다(메인 결정 4번의 두 번 합류 형태). 그래서 위젯 조각이 panic하면 그 pass의 포인터 선택·스크롤은 남습니다. 원본에서 클릭으로 커서를 옮기는 것은 이벤트 handler라 뒤따른 render 오류가 되돌리지 않는 것과 같습니다. 위젯이 클릭으로 바뀐 커서 위치를 같은 frame에 읽는 순서는 이전과 같습니다(쓰기 적용 → 위젯 그리기).
3. peek 내장 편집기는 별도 편집기의 한 pass라 자기 적용 단계(그 미리보기 view의 선택·스크롤 쓰기와 그 편집기 위젯의 효과)를 바깥 pass의 peek 꼬리 조각보다 먼저 실행합니다. 꼬리 조각은 높이 조절 handle과 scene 기록뿐이고, 꼬리가 panic하면 discard가 peek 세션(미리보기 view)을 닫습니다. 바깥 pass의 효과(AI 편집·이름 바꾸기·코드 동작)는 peek 뒤 조각까지 모두 끝났을 때만 적용됩니다.
4. peek 내장 편집기 주변의 찾기 위젯과 context menu는 경계 밖에 남겼습니다(3.2). 바깥 편집기의 같은 위젯을 boundary-chrome lane이 나누고 있어 병합 충돌을 피하려고 그 형태가 정해진 뒤로 미뤘습니다.

## 8. 판정 제안과 남은 범위

- 이 lane 지점 판정: shell-12, commands-ui-82 모두 partial(그리기 단계가 섞인 지점이 경계 밖에 남음, acknowledge 결정 5번).
- 이번 묶음으로 경계 안에 들어온 것: peek 바깥 틀·내장 편집기 그리기와 그 위젯·document highlight·참조 테두리, AI 편집 미리보기 영역과 위젯, 이름 바꾸기 입력, 코드 동작 lightbulb·메뉴·메시지. 이 위젯들의 provider 요청과 문서 편집은 효과 값으로 적용 단계에서 실행합니다.
- 이 lane에 남은 것(다음 묶음 2/2): 스크롤바 fill, inlay hint tooltip, 완성 목록·inline suggest toolbar(`completion.command` 실행 포함), hover·signature, 정의 링크(3.1표 5·7·12·13·14번). peek 내장 편집기 주변 찾기 위젯·context menu(3.2)는 boundary-chrome lane 병합 뒤 그 형태로 옮깁니다.
- 다른 lane 범위: 텍스트 편집기 주변 chrome(boundary-chrome), Diff·ClaudeDiff·파일 이력 diff 본문(boundary-diff).
- 판정 제안(메인 병합 뒤 갱신용): 세 lane과 이 lane 2/2가 끝나고, peek 내장 편집기 주변 찾기 위젯·context menu(3.2)까지 경계 안으로 옮겨 위 목록이 모두 경계 안이면, 남는 `uncaught`·tick·입력·host 처리와 위 7절 3번(중첩 편집기의 자기 적용 단계)은 그리기 단계가 아니므로 complete 후보입니다. (수정 2026-12-03) 처음에는 peek 안 찾기 위젯·context menu를 조건에 넣지 않았습니다. 메인이 기능표를 고칠 때는 2/2 문서(`2026-12-03-native-lane-boundary-popups-completion-hover-popups.md`) 8절의 판정 제안 표현을 기준으로 삼습니다. 기능표 비고에 넣을 요약: "2026-12-03 boundary-popups 1/2(peek-edit-popups): 텍스트 편집기 peek(바깥 틀·편집 가능한 내장 편집기, 내장 편집기는 입력 밖·그리기와 위젯은 바깥 편집기 경계에 합류 `JoinedBoundary`)·AI 편집·이름 바꾸기·코드 동작 그리기를 pane 편집기 영역 경계 안으로 옮기고 provider 요청·문서 편집을 효과 값으로 적용 단계에서 실행, 그리기 이름 주입 지점 `inject_paint_panic_at`/`paint_point_at`. 검사: UI 5건, 실제 App 2건(이름 바꾸기 입력 그리기 panic의 수락 폐기와 재시도 뒤 같은 수락 적용 대조군, peek 내장 편집기 그리기 panic). partial 유지, 남은 것: 스크롤바 fill·inlay tooltip·완성·toolbar·hover·signature·정의 링크, peek 안 찾기 위젯·context menu. QA `2026-12-03-native-lane-boundary-popups-peek-edit-popups.md`."

## 9. 테스트 부채

1. AI 편집·코드 동작의 실제 App 검사: UI 검사 2·3이 같은 `show_request_staged` 경로를 확인하고, 앱 discard는 두 세션을 이미 닫습니다(tab-contents-b QA 8절 4). AI 응답 대역과 LSP 코드 동작 고정물이 커서 이번에는 두지 않았습니다. 위험: 낮음. 시점: 이 lane 2/2에서 완성 목록 App 검사를 만들 때 함께.
2. peek 바깥 틀(`editor.peek`)과 내장 편집기 입력의 실제 App 검사: 바깥 틀은 UI 검사 4, 내장 편집기 입력이 경계 밖에서 남는 것은 UI 검사 5가 확인합니다. App 검사 7은 내장 편집기 그리기만 겨냥합니다. 위험: 낮음(같은 `editor_locations::State::paint`). 시점: peek 안 찾기 위젯·context menu를 옮길 때.
3. 같은 frame에 AI 편집과 이름 바꾸기(또는 코드 동작)가 함께 열린 경우의 효과 순서(7절 1): 검사 없음. 조건: AI 편집 수락과 rename 입력이 한 frame에 함께 그려짐. 위험: 그 frame의 rename 그리기가 수락 전 문서 상태를 읽음(다음 frame에 맞춰짐). 시점: 사용자 보고가 있거나 두 위젯을 함께 다루는 묶음.
4. peek 꼬리 조각 panic(7절 3): 주입 지점을 두지 않았습니다. 꼬리는 높이 조절 handle과 scene 기록뿐이라 바깥 틀과 같은 join 경로입니다. 위험: 낮음.

## 10. 병합 주의

| 파일 | 함수·항목 | 바뀐 것과 이유 |
| --- | --- | --- |
| `native/taide-native-ui/src/error-boundary.rs` | `inject_paint_panic_at`, `paint_point_at` | 지시의 내용 그대로, 다만 `cargo fmt -- --check`가 두 곳(`insert_temp` 인자, `remove_temp`의 tuple)의 줄바꿈을 요구해 rustfmt 출력대로 고침. 다른 lane이 지시 글자 그대로 두었으면 이 두 줄에서 문자 충돌이 나며, 내용이 같으므로 rustfmt 쪽 하나만 남깁니다 |
| `native/taide-native-ui/src/editor_surface.rs` | `PaintStage` | 메서드 `rejoin`(기본 `None`) 추가만. 기존 `paint` 서명 그대로. boundary-diff가 새 stage를 더하면 기본값으로 위젯을 경계 없이 그립니다. diff side 위젯도 경계에 넣으려면 그 stage에서 `rejoin`을 구현합니다 |
| 같은 파일 | `show_request_staged` | 인자 목록 그대로. 적용 단계의 peek·AI 편집·이름 바꾸기·코드 동작 블록이 바뀜(boundary-diff가 PaintStage 정의부에 더하는 구현과 겹치지 않음) |
| 같은 파일 | 새 공개 항목 `JoinedBoundary`(`join`, `is_failed`, `PaintStage` 구현), `NESTED_PAINT_POINT`, `NativeEditor::show_request_joined` | 중첩 편집기(peek 미리보기)와 위젯 조각의 합류. boundary-chrome이 `show_document` 쪽 chrome을 같은 경계에 넣을 때도 `JoinedBoundary::join`을 쓸 수 있습니다 |
| `native/taide-native-ui/src/editor-locations.rs` | `Provider::render_preview` | 인자 `boundary: Option<JoinedBoundary>` 추가. 구현자: 앱 `src/editor-locations.rs`, UI `tests/editor-locations.rs`(인자 무시), 직접 호출: 앱 `src/editor-locations-tests.rs` |
| 같은 파일 | `State::paint` | 반환 `Result<bool, _>`, 인자 `boundary` 추가, `paint_chrome`·`paint_tail`로 분리 |
| `native/taide-native-ui/src/editor-rename.rs`, `editor-code-actions.rs`, `editor-ai-edit.rs` | `State::show`, `Output` | provider 인자 `&dyn`(AI 편집은 store `&`), 효과 값 반환, AI 편집 `State::apply` 추가 |
| `native/taide-native-app/src/editor-locations.rs` | `render_preview` | `show_request_joined` 사용, 조각 합류. boundary-chrome이 `crate::editor_context_menu::show`나 `editor_find_widget::show` 서명을 바꾸면 이 함수의 두 호출도 맞춰야 합니다 |
| `native/taide-native-app/src/application-tab-boundary-tests.rs` | 파일 끝 | 새 const 3개·helper 6개·검사 2건을 끝에 추가만(다른 lane도 끝에 추가하므로 병합 때 둘 다 남김). 기존 helper는 바꾸지 않음 |
| `native/taide-native-ui/tests/editor-boundary-popups.rs` | 새 파일 | 이 lane 전용 UI 검사 |

## 11. 수정(2026-12-03, lane 리뷰 반영)

리뷰의 차단 항목은 없었습니다. 과대 판정 2건을 고치고, 비차단 항목 가운데 "panic 뒤 남는 출력"과 "주석 규칙"을 반영했습니다. 나머지 비차단 항목(view 쓰기 순서, 효과 적용 순서, 병합 충돌 위험, 테스트 부채, 완성 클릭 frame)은 이미 7절·9절·10절과 2/2 문서에 근거와 함께 적혀 있어 코드를 바꾸지 않았습니다.

### 11.1 과대 판정

1. 8절 판정 제안이 complete 후보 조건에 peek 안 찾기 위젯·context menu를 넣지 않았습니다. 조건에 넣어 고쳤고, 메인은 2/2 문서 8절 표현을 기준으로 삼습니다.
2. 2/2 문서의 "적용 단계 그리기는 모두 경계 안" 표현(1절·3절·8절)은 2/2 문서 11절에서 "위젯 조각으로 옮길 수 있는 그리기는 모두 옮김, peek 안 찾기 위젯·context menu는 제외"로 고쳤습니다. 판정(shell-12·commands-ui-82 partial)은 그대로입니다.

### 11.2 앱 `render_preview`의 실패 pass 출력

확인한 사실(코드 기준):

- 리뷰는 document highlight·참조 테두리 그림이 panic하면 그 앞에서 추가한 host 명령과 관찰 요청이 버려지지 않는다고 적었습니다. host 명령은 실제로는 버려졌습니다. `render_preview`의 `self.commands`는 `show_document`의 지역 `location_commands`이고, 바깥 pass가 실패하면(`show_request_bounded`가 `None`) `show_document`가 `let Some(output) = shown else { .. return Ok(()) }`(`domains/editor.rs` 6664-6670행)에서 돌아가 `self.commands.append(&mut location_commands)`(6686행)에 닿지 않습니다. `preview_focus_targets`·`preview_shown_lines`도 그 뒤에서만 쓰여 함께 버려집니다.
- 실제로 남던 것은 consumer 호출입니다: selection range `after`, inlay hint `observe`, code lens `after`, document highlight·code action `observe`. 닫힌 미리보기 view에 대한 요청 예약이 남는 정도의 영향입니다.
- 반대로, 남아야 하는 변경 보고가 빠지는 결함을 새로 찾았습니다. 내장 편집기의 입력 단계(경계 밖)는 그 pass가 실패해도 대상 문서 편집을 남깁니다(메인 결정 2·4, 문서는 store). 그런데 `render_preview`는 (가) 내장 편집기 그리기가 실패해 `show_request_joined`가 `None`일 때와 (나) document highlight 그림이 실패할 때 `self.changed.insert` 전에 돌아갔습니다. 이 보고는 앱 `changed_documents`를 거쳐 `persistence.changed`(초안 저장·자동 저장 예약)와 `last_edited_views`로 갑니다(`application.rs` 2206-2214행). 대상 문서가 바깥 편집기와 다른 파일이면(다른 파일의 정의 peek) 바깥 `show_document`의 실패 경로 보고도 이 편집을 덮지 못합니다. 그 보고는 바깥 문서 revision만 비교합니다(`domains/editor.rs` 6576-6579, 6664-6668행). 그래서 그 편집의 초안 저장·자동 저장 예약이 다음 편집 전까지 빠졌습니다. 참조 테두리 실패는 보고 뒤에 일어나 영향이 없었습니다.

수정(`native/taide-native-app/src/editor-locations.rs` `render_preview`):

- document highlight 그림과 참조 위치 테두리를 context menu 바로 뒤로 옮겼습니다. 이제 명령 append·consumer 호출·focus 대상·표시 줄 기록보다 먼저 그립니다. 둘 중 하나라도 끝나지 않으면 변경 보고만 하고 `Ok(Vec::new())`로 돌아갑니다.
- 내장 편집기가 `None`을 돌려준 경우에도 변경 보고를 한 뒤 돌아갑니다.
- 변경 보고 조건은 이전과 같습니다(`output.changed`이거나, 대상 문서 revision이 찾기 위젯 입력 전과 다름). 이 조건을 지역 closure `report_change` 하나로 묶어 정상 경로까지 세 곳에서 씁니다. 바깥 `show_document`가 바깥 문서 revision을 closure로 보는 것과 같은 형태입니다.
- 참조 위치 테두리 그리기 끝에 검사용 주입 지점 `editor.peekMatchBorders`(`PREVIEW_MATCH_PAINT_POINT`, `cfg(any(test, feature = "inspection"))`)를 두었습니다(5.3 표).

바뀐 동작:

- 정상 pass는 같은 frame에 같은 그림과 같은 출력을 냅니다. 그리기와 consumer 호출·기록 사이 순서만 바뀌었고, 두 그림은 `output.geometry`와 그리기 전에 만든 표시 값만 읽습니다.
- 실패 pass는 변경 보고만 남기고 consumer 호출·기록은 하지 않습니다.
- 입력 단계 명령 오류(`errors`)가 있는 pass에서 그림까지 실패하면, 그 오류를 `Err`로 올리지 않습니다. 앞 묶음의 내장 편집기 실패 경로와 같습니다. `Err`로 올리면 바깥 `show_document`가 `?`로 먼저 돌아가 바깥 실패 경로의 변경 보고를 건너뜁니다. 두 조건이 한 pass에 겹칠 때만 해당합니다.

검사(새 앱 lib 검사 `editor_locations::tests::실제_preview_그리기_panic은_그_pass의_그리기_출력을_버리고_입력한_대상_문서_변경은_보고한다`):

- 기존 `실제_preview의_직렬_본문_명령과_저장은_대상_문서와_포커스를_사용한다`와 같이 `render_preview`를 직접 부르는 하네스를 씁니다. 다른 파일(`/synthetic/target.rs`)의 참조 peek 미리보기에 focus를 줍니다.
- 경계 instance마다 (1) `editor.nestedEditor`, (2) `editor.peekMatchBorders`를 주입한 frame에 글자를 입력합니다.
- 단언: 그 경계가 fallback, 대상 문서에 글자가 남음, `changed == {대상 문서: 미리보기 view}`, 명령·focus 대상·표시 줄 기록 없음.
- 수정 전 실행: (1)에서 `changed`가 비어 실패했습니다(`left: {}`, `right: {DocumentId(2): ViewId(2)}`). (2)는 (1)에서 멈춰 실행되지 않았습니다. 수정 전 코드에서는 focus 대상·표시 줄 기록이 테두리 그림보다 먼저 추가되므로 (2)도 실패합니다(코드로 확인, 실행하지 않음).
- 수정 뒤 통과했습니다.

### 11.3 주석 규칙

비공개 항목에 붙은 `///`를 지웠습니다(04-rules 1.1, 공개·`pub(crate)` 항목만 허용):

- `editor_surface.rs`: `PaintStage::rejoin`(비공개 trait), `struct Rejoin`
- `application-tab-boundary-tests.rs`: `scss_editor_ready`, `assert_scss_widget_panic`
- UI `tests/editor-boundary-popups.rs`: `Completion::open`, `Shown`, `Drawn`, `panic_and_retry`. 이 4곳은 리뷰가 들지 않았지만 같은 종류입니다.

공개·`pub(crate)` 항목의 영어 `///`는 그대로 두었습니다.

### 11.4 검증

명령에는 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-popups`를 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| 앱 `cargo test --lib -- --test-threads=2 실제_preview_그리기_panic은`(수정 전) | 첫 실행은 하네스가 `TexturesDelta`를 비우지 않아 실패(검사 설계 문제, 기존 하네스처럼 `textures_delta.clear()` 추가). 다시 실행하니 위 (1)에서 실패 1 |
| 같은 명령(수정 뒤) | 1 통과 |
| `cargo fmt -- --check` 앱·UI | 둘 다 통과 |
| 앱 `cargo test --lib -- --test-threads=2 tab_boundary_tests editor_boundary_tests error_boundary string_audit locations rename code_actions ai_edit css_tests symbol_location completion peek hover documentation inline_suggest definition inlay context_menu html_tests`, 휴지통 검사 3개 `--skip` | 335 통과, 실패 0(61.67s). 새 검사, 이 lane의 App 검사 4건, 기존 peek·locations·symbol location·CSS·HTML·context menu 검사 포함 |
| 앱 `cargo check --quiet --all-targets` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2248 등) |
| UI `cargo test --features native-host,inspection --test editor-boundary-popups --test editor-locations -- --test-threads=2` | 9 + 15 통과 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 소스의 기존 것 |

### 11.5 남은 범위와 테스트 부채(추가)

1. 실제 App에서 다른 파일 peek 미리보기에 입력하고 그리기가 panic하는 경우의 변경 보고 검사가 없습니다. 내장 SCSS 서비스는 같은 파일 참조만 돌려주므로, 다른 파일 정의 peek에는 TS 서비스나 LSP mock 고정물이 필요합니다. 위 앱 lib 검사가 같은 `render_preview` 코드를 직접 실행합니다. 위험: 낮음. 시점: peek 안 찾기 위젯·context menu를 옮기는 묶음에서 같은 고정물로 함께.
2. document highlight 그림 전용 주입 지점이 없습니다. 테두리와 같은 실패 분기(`is_painted`)를 쓰며, 검사 (2)가 그 분기를 확인합니다. 위험: 낮음.
3. peek 안 찾기 위젯·context menu는 여전히 경계 밖입니다(3.2, 판정 partial 유지).

### 11.6 병합 주의(추가)

| 파일 | 함수·항목 | 바뀐 것과 이유 |
| --- | --- | --- |
| `native/taide-native-app/src/editor-locations.rs` | `render_preview`, 새 `PREVIEW_MATCH_PAINT_POINT` | highlight·테두리 그리기 블록을 context menu 호출(`crate::editor_context_menu::show`) 바로 뒤로 옮기고, 실패 경로에 변경 보고를 더함. boundary-chrome이 context menu·찾기 위젯 서명을 바꾸면 인접 줄에서 충돌할 수 있음. 병합 때 순서(내장 편집기 → context menu → 그림 → 실패면 변경 보고 뒤 종료 → append·관찰)를 유지 |
| `native/taide-native-app/src/editor-locations-tests.rs` | 파일 끝 | 새 검사 1건을 끝에 추가만 |
| `native/taide-native-ui/src/editor_surface.rs` | `PaintStage::rejoin`, `Rejoin` | 앞의 `///` 두 개만 지움. boundary-diff가 같은 부근을 고치면 인접 충돌이 날 수 있지만 내용은 주석뿐 |
