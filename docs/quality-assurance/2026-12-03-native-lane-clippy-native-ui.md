# clippy-native lane 2/3: UI clippy 경고 정리 (ui)

> 작성일: 2026-12-03(검증 마무리 2026-12-04) · lane: clippy-native(worktree `TAIDE-lanes/clippy-native`, 브랜치 `lane/clippy-native`) · 대상 ID: 31-B2(배치 항목 "native clippy 편입" 가운데 UI 묶음)
> 근거: `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 7절, `docs/acknowledge/2026-12-03-native-clippy-policy.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2
> 기능 변화가 없는 수정이라 기능표 행과 대응표는 바꾸지 않았습니다(메인 지시). 게이트 script·CI 편입은 이 lane의 마지막 묶음(3/3) 몫입니다.
> 이 묶음은 두 작업자에 걸쳐 진행됐습니다. 앞 작업자가 수정을 끝내고 절반 지점 초안(2·3절 일부)만 남긴 상태에서, 뒤 작업자가 미커밋 변경을 그대로 이어받아 diff를 다시 읽고 검증과 문서를 마쳤습니다.

## 1. 기준과 명령

- 기준(메인 채택 결정 1): 설정 파일 없이 `cargo clippy --all-targets --no-deps -- -D warnings` 종료 코드 0. `#[allow]`·`#![allow]`·`#[expect]`·`clippy.toml`·`[lints]`는 쓰지 않았습니다(`native/taide-native-ui/src`·`tests`에서 `allow(clippy`·`allow(dead_code`·`allow(deprecated`·`#[expect` 검색 0건, 이번 diff에도 0건).
- 명령: `cargo clippy --quiet --message-format short --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/clippy-native/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --no-deps --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/clippy-native --keep-going -- -D warnings`
- `--keep-going`을 붙인 이유는 1/3 묶음 QA 1절과 같습니다(lib가 실패하면 `tests/` 대상이 검사되지 않음).

## 2. 고치기 전 기록

- clippy: lib 80건, lib test에서만 나는 것 14건(lib test 합계 94). `tests/`는 lib가 실패해 검사되지 않아 고치기 전 수가 없습니다. gate-b2 7절의 "약 102(`src` 93, `tests` 9)"도 같은 이유로 `tests/` 쪽이 덜 보인 값입니다. 4.4절의 `tests/` 수는 diff에서 다시 센 값입니다.
- UI 검사 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/clippy-native --no-fail-fast -- --skip snippet_`: 통과 913, 실패 1, 걸러짐 33(결과 줄 37개, 합계 947 = 병합 게이트 `gate-1203m`의 UI 947). 실패 1건은 `tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`로, 이름에 `snippet_`가 없어 걸러지지 않았고 worktree에 `node_modules`가 없어 bun oracle이 `snippetParser.js`를 찾지 못한 것입니다(이 lane 변경과 무관, 메인이 병합 게이트에서 실행).

## 3. 결과 요약

| 대상 | 고치기 전 | 고친 뒤 | 종료 코드 |
| --- | --- | --- | --- |
| UI lib | 80 | 0 | |
| UI lib test(lib에 더해) | 14 | 0 | |
| UI `tests/` | 셀 수 없음(diff 기준 18곳 수정, 4.4절) | 0 | |
| UI 전체(1절 명령) | 101 | 0 | 0 |

- 고친 뒤 출력에 남는 줄은 vendored fork 경고 1줄(`native/vendor/egui-input/src/containers/scene.rs:79` `f32::EPSILON` deprecated)뿐입니다. `--no-deps`라 fork는 clippy·`-D warnings` 대상이 아니고 rustc 경고로만 보입니다(메인 채택 결정 1·4).

## 4. lint 종류별 건수와 고친 방식

고치기 전 lint별 출력은 남아 있지 않아 아래 위치와 건수는 diff(`git diff -w`)에서 다시 센 값입니다. lib 합계(63 + 17 = 80)와 lib test 합계(14)는 2절의 실행 기록과 맞습니다.

### 4.1 lib: `too_many_arguments` 63

공통 방식(메인 채택 결정 3): 인자 묶음 struct를 만들고 함수 인자 자리에서 구조 분해(`Struct { a, b }: Struct<'_>`)해 본문은 바꾸지 않았습니다. 호출부는 같은 값을 struct 필드로 넘깁니다. 넘기는 값은 모두 참조·복사 값·클로저·부수 효과 없는 식이라 필드 순서가 원래 인자 순서와 달라도 평가 결과가 같습니다.

| 파일 | 함수(건수) | 묶음 |
| --- | --- | --- |
| `editor_surface.rs` | `reveal_tokenized`, `show_presented`, `show_tokenized`, `show_request_with_code_actions`·`_with_inlay_hints`·`_with_code_lenses`(3), `show_request_bounded`, `show_request_joined`, `show_request_part`, `show_request_inner`, `show_request_staged`, 본문 입력 처리 함수(12) | 공개 `RevealPosition { line, column }`, 공개 `EditorInput { request_focus, keymap, route }`, 공개 `EditorAdditions { editor_keymap, rename, code_actions, inlay_hints, code_lenses, extras }`(native-host), 비공개 `BodyInput`·`BodyWidgets` |
| `settings-sections-view.rs` | `header`, `interface`, `hooks_list`, `hook_project_row`, `lsp_row`, `ai`, `xs_icon_button`, `plugins`, `token_input`, `option_row`, `sync`, `sync_connected`, `remote`, `remote_password`, `remote_hosts`(15) | `ViewContext { locale, appearance, output }`(settings-view에 정의), `HeaderStatus`, `IconButton`, `SectionOwner { data, state }`, settings-view의 `SwitchState` |
| `settings-code-view.rs` | `State::show`, `labeled_text`, `Picker::show`, `FontPicker::show`(4) | `ViewContext`, `PickerRequest` |
| `settings-view.rs` | `View`의 두 그리기 함수, `switch_lines`(3) | `ViewContext`, `SwitchState { checked, enabled }` |
| `settings-dialogs.rs` | `dialog`(1) | `ViewContext` |
| `editor-find-widget.rs` | `show`, `input`, `text_input`, `icon_button`(4) | 공개 `FindSession { find, history }`, 공개 `FindMatching { compiler, rules }`, 비공개 `Placement { rect, id }` |
| `editor-completion.rs` | `resize`, `event`, `paint`(3) | `ListResize`, `InputEvent`, `WidgetFrame` |
| `editor-definition-link.rs` | `input`, 포인터 처리, `paint`(3) | `InputOptions`, `Pointer`, `PaintOptions` |
| `editor-markup-preview.rs` | `inline_contents`, `table_cells`, `flow_blocks_with_prefix`(3) | `InlineText`, `TableGrid`, `FlowOptions`(같은 스타일 값을 세 번 넘기던 곳은 지역 클로저 `preview_style()`로 같은 `InlineStyle`을 만듦) |
| `editor-documentation.rs` | `paint`, `popup`(2) | `WidgetFrame`, `Popup` |
| `ui-dialog.rs` | `dialog`, `show_dialog`(2) | 공개 `DialogFrame { dialog, tokens, enabled }` |
| `editor-code-actions.rs`, `editor-rename.rs` | `State::show`(각 1) | `WidgetFrame { store, view, editor, geometry }`(editor_surface에 정의, crate 내부) |
| `editor-color-picker.rs` | `show`(1) | 공개 `Anchor { id, position }` |
| `editor-locations.rs` | `input`(1) | `InputOptions` |
| `editor-markup.rs` | `inlines`(1) | `InlineStyle` |
| `editor-markup-aligned.rs` | `show_with_prefix`(1) | `AlignedText` |
| `editor-markup-table.rs` | `contents`(1) | `Cell` |
| `editor-minimap.rs` | 스크롤 계산(1) | `ScrollExtent` |
| `editor-overview.rs` | `paint`(1) | `Frame` |
| `editor-sticky-scroll.rs` | 고정 줄 계산(1) | `Viewport { rect, scroll }` |
| `snippet-editor.rs` | `field`(1) | `FieldSpec` |

`editor_surface.rs`의 세부:

- `show_request_with_code_actions`·`show_request_with_inlay_hints`·`show_request_with_code_lenses`는 나머지 인자를 `None`·`&SurfaceExtras::default()`로 채워 `show_request_inner`를 부르는 얇은 래퍼였습니다. 셋을 `show_request_with_additions(ui, store, view, request, additions)` 하나로 합쳤고, 호출부는 `EditorAdditions { code_actions: .., ..EditorAdditions::new(keymap) }`처럼 쓰던 값만 채웁니다. 호출부는 UI 검사 3곳(`tests/editor-code-actions.rs`, `tests/editor-inlay-hints.rs`, `tests/editor-code-lenses.rs`)뿐이었습니다.
- `EditorAdditions::new`의 `extras`는 비어 있는 `static NO_SURFACE_EXTRAS`입니다. `SurfaceExtras`는 `#[derive(Default)]`이고 필드 5개가 모두 `Vec`이라 원래의 `&SurfaceExtras::default()`와 같은 값입니다.
- `show_request_with_extras`·`show_request_with_rename`의 공개 시그니처는 그대로이고 본문만 `EditorAdditions`로 넘깁니다.
- native-host가 꺼진 빌드(remote-web)는 원래처럼 `editor_keymap`만 받습니다(`#[cfg(not(feature = "native-host"))]` 인자). remote-web Wasm check 2종으로 확인했습니다(6절).

### 4.2 lib: 나머지 17

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `collapsible_if` | 6 | `editor-code-actions.rs` 548, `editor-completion.rs` 1717, `editor-documentation.rs` 525, `settings-code-view.rs` 1075, `settings-sections-view.rs` 1923, `shell.rs` 2791 | let chain·`&&`로 합침. 바깥 `if`에 `else`가 없는 경우만이라 분기 의미가 같고, `&&`의 단락 평가로 뒤 조건(`self.resize(..)`, `vsix_dialog(..)`, `state.vsix.take()`)은 원래처럼 앞 조건이 참일 때만 실행됩니다 |
| `type_complexity` | 2 | `editor-overview.rs` 그룹 목록, `project-group-dialog.rs` `ProjectGroupDeleteDialog`의 문구 함수 인자 | type alias `MarkGroup = (OverviewLane, Color32, Vec<(f32, f32)>)`, 공개 `MessageText<'a> = dyn Fn(&str, &[(&str, &str)]) -> String + 'a`(인자 타입 `&MessageText<'_>`는 원래 `&dyn Fn(..)`과 같은 타입) |
| `double_ended_iterator_last` | 2 | `editor-inline-suggest-toolbar.rs` 133, `editor-message.rs` 131 | `.last()` → `.next_back()`(양방향 반복자, 같은 마지막 원소를 끝에서 바로 꺼냄) |
| `collapsible_str_replace` | 1 | `editor-completion.rs` 1647 | `replace('\r', "").replace('\n', "")` → `replace(['\r', '\n'], "")` |
| `chars_last_cmp` | 1 | `editor-pointer.rs` 321 | `content.chars().last() != Some(quote)` → `!content.ends_with(quote)` |
| `manual_clamp` | 1 | `editor-problems.rs` 52 | `.min(MESSAGE_LINES).max(1)` → `.clamp(1, MESSAGE_LINES)`(`usize`, `MESSAGE_LINES`는 상수 17이라 `min ≤ max`로 panic 조건이 없고 결과 같음) |
| `needless_return` | 1 | `presentation.rs` 313 | 마지막 식의 `return ..;` → 식 |
| `result_large_err` | 1 | `settings-view.rs` `Views::prepare` | 오류 타입 `Output` → `Box<Output>`. 오류 경로 네 곳에서만 `Box::new`, 호출부 두 곳(`Views` 안, 앱 `domains/settings.rs` 1741)은 `*output`으로 꺼내 원래 값을 그대로 씀 |
| `single_component_path_imports` | 1 | `lib.rs` 1 `pub(crate) use egui;` | 재수출 삭제. 이를 쓰던 `super::egui`·`super::super::egui` 경로(`glyph-icons.rs`, `keybinding-capture.rs`, `keybinding-editor.rs`, `tooltips.rs`)는 같은 crate 경로 `egui`로, `keymap.rs`의 `use super::egui;`는 삭제 |
| `unused_enumerate_index` | 1 | `editor_surface.rs` 2648 이벤트 순회 | native-host 빌드는 `enumerate`의 순번을 쓰지 않고(`raw_event_index`를 씀) native-host가 꺼진 빌드만 순번을 경로 순번으로 씀. `#[cfg]`로 두 빌드의 반복자를 나눠 각 빌드의 순회 값이 원래와 같음 |

### 4.3 lib test에서만 14

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `let_unit_value` | 4 | `button-color-motion.rs` 검사 209~212 | `let _ = frame(..);` → `frame(..);`(반환 `()`) |
| `needless_borrow` | 4 | `command-registry.rs` 검사 1442·1443·1463·1464 | `registry`가 이미 참조라 `&registry` → `registry` |
| `iter_kv_map` | 3 | `glyph-icons-tests.rs` 101, `lucide-icons-tests.rs` 36·70 | `.iter().flat_map(|(_, deltas)| ..)` → `.values().flat_map(|deltas| ..)` |
| `unnecessary_to_owned` | 1 | `command-registry.rs` 검사 1806 | `.contains(&"..".to_owned())` → `.contains("..")` |
| `cloned_ref_to_slice_refs` | 1 | `keybinding-editor-tests.rs` 1348 | `[save_conflict.clone()]` → `std::slice::from_ref(&save_conflict)`(비교 값 같음) |
| `items_after_test_module` | 1 | `snippet-catalog.rs` | 인라인 `mod tests`를 파일 끝으로 이동(내용 그대로, `git diff -w --diff-algorithm=histogram`에서 152줄 삭제·152줄 추가가 같은 블록) |

### 4.4 `tests/` 18곳(diff 기준)

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `single_range_in_vec_init` | 10 | `tests/editor-display.rs` 3, `tests/editor-find.rs` 3, `tests/editor-minimap.rs` 2, `tests/editor-code-lenses.rs` 1, `tests/editor_surface.rs` 1 | 범위를 이름 있는 지역 변수(`hidden_lines`, `hidden_line`, `folded_lines`, `second_and_third_lines`, `next_line_fold`, `fold_lines`)나 검사 안 const(`FIRST_TWO_LINES`, `REPLACED_FIRST_TWO_LINES`)로 묶음. 입력·기대값 그대로 |
| `useless_conversion` | 4 | `tests/editor-code-actions.rs` 133, `tests/editor-completion.rs` 458, `tests/editor-documentation.rs` 470, `tests/editor-rename.rs` 68 | `open_untitled(.., TEXT.into(), ..)` → `TEXT`(`EditorStore::open_untitled`의 `content`가 `&str`이라 `&str` → `&str` 변환이었음) |
| `unused_mut`(rustc) | 2 | `tests/workbench.rs` 2600 `let mut choose`, 3910 `let mut snapshot = snapshot;` | `mut` 삭제, 다시 묶기만 하던 줄은 삭제 |
| `cmp_owned` | 1 | `tests/editor-code-actions.rs` 194 | `before.rope.to_string() == expected` → `before.rope == expected` |
| `len_zero` | 1 | `tests/editor-display.rs` 2014 | `filled_guides(..).len() >= 1` → `!filled_guides(..).is_empty()`(같은 단언) |

그 밖의 `tests/` 변경(`editor-boundary-popups.rs`, `editor-boundary.rs`, `editor-context-menu-widget.rs`, `editor-find.rs`, `editor_surface.rs`, `editor-code-actions.rs`, `editor-inlay-hints.rs`, `editor-code-lenses.rs`)과 `src/ui-dialog-tests.rs`는 4.1절 시그니처 변경을 따른 호출부 수정입니다.

## 5. 공개 API 변경과 호출부

| 바뀐 공개 API | 새 형태 | 호출부 |
| --- | --- | --- |
| `editor_surface::NativeEditor::reveal_tokenized` | `RevealPosition { line, column }` | 앱 `domains/editor.rs` 6800, UI `tests/editor_surface.rs` |
| `NativeEditor::show_presented`·`show_tokenized` | `EditorInput { request_focus, keymap, route }` | UI `tests/editor_surface.rs`·`tests/editor-context-menu-widget.rs`(앱은 쓰지 않음) |
| `NativeEditor::show_request_with_code_actions`·`_with_inlay_hints`·`_with_code_lenses` | `show_request_with_additions` 하나 | UI 검사 3곳(앱은 쓰지 않음) |
| `NativeEditor::show_request_bounded`·`show_request_joined`(crate 내부 `show_request_part`도 같음) | `EditorAdditions` | 앱 `domains/editor.rs` 7233(bounded), 앱 `editor-locations.rs` 2036(joined), UI `diff-view.rs` 1228(part), `tests/editor-boundary.rs`·`tests/editor-boundary-popups.rs` |
| `editor_find_widget::show`·`input` | `FindSession`, `FindMatching` | 앱 `domains/editor.rs` 7066, 앱 `editor-locations.rs` 1708, UI `tests/editor-find.rs` |
| `editor_color_picker::show` | `Anchor { id, position }` | 앱 `editor-colors.rs` 1046 |
| `ui_dialog::dialog` | `DialogFrame { dialog, tokens, enabled }` | 앱 `open_path_dialog.rs` 75, UI `project-display-dialog.rs`·`project-group-dialog.rs`·`settings-dialogs.rs`·`snippet-editor.rs`·`ui-dialog-tests.rs` |
| `settings_view::Views::prepare` | `Result<Output, Box<Output>>` | 앱 `domains/settings.rs` 1741 |

- 앱 변경은 위 호출부 적응뿐입니다(5개 파일, `git diff -w` 기준 `editor-locations.rs` +29/−21이고 나머지 줄 변화는 rustfmt 들여쓰기). `editor-locations.rs`의 peek 본문은 원래 키맵 클로저 뒤에 rename·code action 인자를 만들었는데, 지금은 `EditorAdditions { rename, code_actions, .., ..EditorAdditions::new(클로저) }`라 rename·code action 값을 먼저 만들고 클로저를 나중에 만듭니다. 둘 다 `Option::as_mut().zip().map()`과 클로저 생성뿐이라 부수 효과가 없어 결과가 같습니다.
- 동결 remote-web은 바뀐 API를 하나도 쓰지 않습니다(`taide-remote-web/src`에서 위 이름 검색 0건). 소스는 바꾸지 않았고 Wasm check 2종과 `--features inspection` 검사가 통과합니다(6절).

## 6. 검증

| 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI clippy(1절 명령) | 101, lib 80 + lib test 14(`tests/` 미검사) | 종료 0, 경고 0(vendored fork 경고 1줄만 출력) |
| UI 검사(2절 명령) | 통과 913, 실패 1, 걸러짐 33(결과 줄 37) | 통과 913, 실패 1, 걸러짐 33(결과 줄 37). 실패는 같은 `snippet-parser` oracle(`node_modules` 없음) |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check` | | 통과 |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | | 통과 |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …` | | 종료 0. 앱 경고는 1/3 묶음 QA 4절에 적힌 기존 8건(`fetch_update` deprecated 5, dead code 2, `unused_mut` 1)과 같고 새 경고 없음. 나머지는 vendored fork 경고 |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir …` | | 종료 0. 출력의 remote-web 경고 6건(`browser-editor.rs` 60~63행 필드 미사용 4, `show_keybindings`·`show_feedback` 미사용 2)은 동결 소스 자체의 dead code로 이번 변경과 무관 |
| 같은 명령 `--features canvas` | | 종료 0(vendored fork 경고만) |
| `cargo test --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir …` | (gate-b2: 53) | 통과 53, 실패 0(결과 줄 18) |
| 앱 lib 실제 App 검사(아래) | (실행하지 않음) | 통과 78, 실패 0, 걸러짐 1399(시간 초과 재실행 없음) |

- 앱 lib 검사 명령: `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- editor_locations::tests:: editor_colors::tests:: open_path_dialog::tests:: colors_tests:: settings_panel_tests:: editor_boundary_tests:: code_actions_tests:: sticky_definition_tests:: 찾기 --skip <휴지통 검사 3개> --test-threads=2`. 바뀐 앱 호출부(peek의 찾기 입력과 joined 편집기, 색 선택기, 경로 열기 대화상자, 설정 탭 준비 실패, 편집기 영역의 bounded 편집기와 reveal, code action, 정의 링크, 찾기 위젯)가 실제 `App` 경로(main.rs → NativeApplication → `AppSurfaces`)에서 실행되는 검사들입니다. LSP mock(`…/targets/clippy-native/debug/examples/native-lsp-mock`)은 먼저 빌드했습니다.
- 실제 앱 경로: 기능 변화가 없는 구조·관용구 수정이라 새 경로는 없습니다. 바뀐 시그니처를 쓰는 앱 호출부가 위 검사로 실행됩니다.
- 실행하지 않은 검사: 필터 없는 앱 전체 테스트(메인이 병합 때 실행), `tests/snippet-parser.rs`·`tests/snippet-session.rs`의 bun oracle 검사(worktree에 `node_modules` 없음), native-host를 끈 UI의 clippy(1절 기준 명령 밖. 그 빌드의 컴파일은 remote-web Wasm check로 확인).

## 7. 남은 범위

1. UI 묶음 안에서 남은 lint는 없습니다.
2. 앱 묶음(3/3): 앱 clippy 경고(gate-b2 7절 약 127건과 위 기존 경고 8건), 1/3 묶음 QA 5절 2번의 editor `json-schema-document.rs` 기존 `#[allow(clippy::too_many_arguments)]`, 게이트 script의 crate별 clippy 단계와 CI `native` job의 clippy component.
3. 1/3 묶음의 editor `tests/document-symbols.rs` deprecated 2건은 허락 P22 대기 그대로입니다.

## 8. 수정(lane 리뷰 반영, 2026-12-04)

- 상태: 이 묶음의 결과는 "UI lint 0, lane 범위 완료, 병합 게이트 대기"입니다. 앞 반환의 `done`을 31-B2 완료로 읽지 않습니다. 필터 없는 앱 전체 테스트와 `snippet-parser`·`snippet-session` bun oracle 검사는 이 묶음에서 실행하지 않았고 메인 병합 게이트 몫입니다(6절 끝).
- 표의 한계: 4절의 lint별 위치·건수는 고치기 전 실행 출력이 아니라 diff에서 다시 센 값입니다(4절 머리). 합계 lib 80·lib test 14만 2절 실행 기록과 맞춘 값이고, 1/3·3/3 QA의 표와 달리 lint별 건수는 실행 출력으로 확인되지 않았습니다.
- 2절·3절이 `tests/` 표를 4.3절로 가리키던 것을 4.4절로 고쳤습니다.
- 7절 2·3번은 3/3 묶음에서 닫혔습니다(`2026-12-03-native-lane-clippy-native-app-gate.md` 4.5·5절, 상태 판정은 9절).
