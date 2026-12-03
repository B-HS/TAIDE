# clippy-native lane 3/3: 앱 clippy 경고 정리와 게이트·CI 편입 (app-gate)

> 작성일: 2026-12-04 · lane: clippy-native(worktree `TAIDE-lanes/clippy-native`, 브랜치 `lane/clippy-native`) · 대상 ID: 31-B2(배치 항목 "native clippy 편입" 가운데 앱 묶음, 1/3 묶음이 남긴 editor 2건과 기존 `#[allow]` 1곳, 게이트 script·CI 편입)
> 근거: `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 7·8절, `docs/acknowledge/2026-12-03-native-clippy-policy.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2, 2026-12-04 사용자 결정(`docs/acknowledge/2026-12-03-native-session-instructions.md` 7번: editor `[dev-dependencies] serde_json`, UI `[[test]]` required-features 두 Cargo 변경만 허용. lane 지시문으로 전달받았고 이 worktree의 그 문서 사본에는 아직 7번이 없음)
> 기능 변화가 없는 수정이라 기능표 행과 대응표는 바꾸지 않았습니다(메인 지시). 앞 두 묶음(syntax-editor, ui)의 미커밋 변경 위에서 이어 작업했습니다.

## 1. 기준과 명령

- 기준(메인 채택 결정 1): 설정 파일 없이 `cargo clippy --all-targets --no-deps -- -D warnings` 종료 코드 0. `#[allow]`·`#![allow]`·`#[expect]`·`clippy.toml`·`[lints]`는 쓰지 않았습니다. 여섯 crate(`app`·`ui`·`editor`·`syntax`·`terminal`·`retained`)의 `src`·`tests`·`examples`에서 `allow(clippy`·`allow(dead_code`·`allow(deprecated`·`#[expect`·`#![allow` 검색 0건이고, `[lints]`·임계값 설정은 vendored fork(`native/vendor`)에만 있습니다.
- 앱 명령: `cargo clippy --quiet --message-format short --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline --target-dir …/targets/clippy-native [--keep-going] -- -D warnings`와 `--features inspection`을 붙인 같은 명령.
- `--keep-going` 이유는 1/3 묶음 QA 1절과 같습니다(lib가 실패하면 `tests/`·`examples/`가 검사되지 않음).

## 2. 고치기 전 기록

- 앱 clippy(1절 명령, `--keep-going`): lib 59건, lib test 125건(= lib와 같은 58건 + 검사 모듈에서만 나는 67건. lib의 `is_applying` 미사용은 lib test 빌드에서는 쓰여 나오지 않음). `tests/`·`examples/`는 lib가 실패해 검사되지 않았고, lib를 고친 뒤 `tests/explorer.rs` 1건과 `examples/native-lsp-mock.rs` 1건이 나왔습니다. 합계 128건으로 gate-b2 7절의 "약 127(`src` 125, `tests` 1, `examples` 1)"과 같은 분포입니다.
- 앱 `cargo check --all-targets` 경고: 1/3 묶음 QA 4절의 기존 8건(`fetch_update` deprecated 5, dead code 2, `unused_mut` 1). 모두 위 clippy 목록에 들어 있습니다.
- 앱 lib 넓은 필터 검사(6절 명령): 통과 1016, 실패 0, 걸러짐 461(205초).
- UI 기본 feature `cargo check --all-targets --locked`: 종료 101. `tests/workbench.rs` 16건(`inspection` 전용 `ui_scroll::inspection_tracks`, `error_boundary::inject_*`)과 `tests/settings-shell-profiles.rs` 1건(`inspection` 전용 `Output::traces`)이 컴파일되지 않음.

## 3. 결과 요약

| 대상 | 고치기 전 | 고친 뒤 | 종료 코드 |
| --- | --- | --- | --- |
| app lib | 59 | 0 | |
| app lib test(lib에 더해) | 67 | 0 | |
| app `tests/` | 1(lib 수정 뒤 드러남) | 0 | |
| app `examples/` | 1(lib 수정 뒤 드러남) | 0 | |
| app 전체(1절 명령) | 128(종료 101) | 0 | 0 |
| app 전체 `--features inspection` | 종료 101(건수 기록 없음) | 0 | 0 |
| app `cargo check --all-targets` 경고 | 8 | 0(출력 19줄은 모두 vendored fork) | 0 |
| editor 전체 | 2(1/3 묶음 잔여) | 0 | 0 |
| syntax·ui(`native-host,inspection`과 기본 feature)·terminal·retained | 0 | 0 | 0 |

- 고치는 중 새로 생긴 1건: git `Command::PatchSettings`를 Box로 줄이자 `HostCommand`의 둘째로 큰 variant가 사라져 `HostCommand` 자체가 `large_enum_variant`가 됐습니다(4.3절).

## 4. lint 종류별 건수와 고친 방식

위치는 고치기 전 실행 출력(`--message-format short`)의 줄 번호입니다.

### 4.1 app lib (59)

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `too_many_arguments` | 14 | `breadcrumb-menu.rs` 40, `command-dispatch.rs` 146, `editor-ai-completion.rs` 274·287, `editor-colors.rs` 806·958, `editor-formatting.rs` 475·490·512, `editor-links.rs` 212, `editor-locations.rs` 473, `editor-markdown.rs` 426, `editor-markdown-html.rs` 180, `terminal_surface.rs` 1952 | 인자 묶음 struct를 만들고 함수 인자 자리에서 구조 분해해 본문은 그대로 둠(4.4절 표). 호출부는 같은 값을 같은 순서로 필드에 넘김 |
| `needless_borrow`(바로 역참조되는 참조) | 9 | `application.rs` 1479·1492·1522·1548·1573·1601·1679, `domains/editor.rs` 6088·6101 | 이미 참조인 `context`·`snapshot`에서 `&` 삭제 |
| `collapsible_if` | 8 | `domains/editor.rs` 3392·4664, `editor-code-actions-controller.rs` 479·507, `editor-code-lenses.rs` 702·764, `editor-rename-controller.rs` 221, `editor-schema-transport.rs` 164 | let chain으로 합침. 바깥 `if`에 `else`가 없는 경우만이고, `self.pending.take()`·`self.resolving.take()`처럼 앞 조건의 부수 효과는 원래처럼 먼저 한 번 실행되며, 안쪽 `else`(대기 중이면 다시 넣기)는 그대로 |
| deprecated `AtomicUsize::fetch_update` | 5 | `editor-schema-transport.rs` 172, `preview_svg.rs` 30·52·71, `preview_web_published.rs` 28 | `try_update`. rustc deprecation 안내("renamed to `try_update` for consistency")와 교체 제안 그대로 같은 인자·같은 의미이고 1/3 묶음 editor `completion-model.rs`와 같은 처리 |
| `large_enum_variant` | 3 | `domains/git.rs` 132 `Command`, `host.rs` 29 `HostReply`, `lsp.rs` 294 `Command` | 4.3절 |
| `type_complexity` | 3 | `domains/editor.rs` 5836, `editor-documentation.rs` 412, `editor-view-state-folding.rs` 156 | type alias `PendingEditorCommands`(문서 편집·접기 명령 쌍), `BuiltinRuntime<'a>`(작업 감독자와 repaint), `CollapsedAndManualFolds` |
| `chunks_exact` 상수 크기 | 2 | `editor-completion-colors.rs` 87, `editor-section-headers.rs` 46 | `as_chunks::<N>().0.iter()`(1/3 묶음과 같음, 남는 조각을 버리는 점이 같음) |
| `manual_pattern_char_comparison` | 2 | `editor-markdown-table.rs` 20, `editor-markdown-html.rs` 370 | `trim_start_matches(['\t', '\n', '\u{c}', '\r', ' '])`(같은 문자 집합) |
| `wrong_self_convention` | 2 | `terminal_scrollbar.rs` 69·76 `from_offset`·`from_delta`(`&self`를 받음) | 원본 `scrollbarState.ts`의 `getDesiredScrollPositionFromOffset`·`…FromDelta`에 맞춰 `desired_position_from_offset`·`desired_position_from_delta`로 이름만 바꿈(비공개, 호출부 같은 파일 4곳) |
| dead code | 1 | `editor-code-actions.rs` 457 `is_applying` | 검사에서만 쓰여 같은 파일들의 기존 검사 전용 접근자처럼 `#[cfg(test)]` |
| `redundant_field_names` | 1 | `domains/editor.rs` 3277 | `provider: provider` → `provider` |
| `single_match` | 1 | `domains/commands.rs` 476 | `match { Ok(..) => .., Err(_) => () }` → `if let Ok(..)` |
| `ptr_arg` | 1 | `domains/preview.rs` 844 `path: &String` | `&str`. 본문의 `path.clone()` 7곳은 `path.to_owned()`(같은 `String`) |
| `borrow_deref_ref` | 1 | `domains/preview.rs` 888 | `&*self.web_previews` → `self.web_previews`(이미 공유 참조) |
| `manual_find` | 1 | `breadcrumb-menu.rs` 230 | 키 배열 `.into_iter().find(..)`. 같은 순서로 검사하고 첫 일치에서 멈추므로 `consume_key` 호출 순서·횟수가 같음 |
| `unnecessary_lazy_evaluations` | 1 | `editor-locations.rs` 1460 | `.and_then(|_| x)` → `.and(x)`(`x`는 부수 효과 없는 필드 참조) |
| `unnecessary_mut_passed` | 1 | `editor-locations.rs` 2295 | `editor_context_menu::open(&mut ui, ..)` → `&ui`(함수가 `&Ui`를 받음) |
| `cloned_ref_to_slice_refs` | 1 | `editor-typescript.rs` 1285 | `&[offset.clone()]` → `std::slice::from_ref(&offset)` |
| `needless_borrows_for_generic_args` | 1 | `problems.rs` 544 | id 튜플의 `&` 삭제(`Hash`인 같은 값) |
| `filter_map_bool_then` | 1 | `status-error-banner.rs` 100 | `.filter(..).map(..)`(같은 순서와 값) |

### 4.2 app lib test에서만 67, `tests/` 1, `examples/` 1

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `single_range_in_vec_init` | 22 | `editor-selection-highlight-tests.rs` 9, `application-typescript-tests.rs` 4, `application-html-tests.rs` 3, `application-css-tests.rs` 2, `application-json-tests.rs`·`application-selection-highlight-tests.rs`·`editor-colors-tests.rs`·`editor-problems-tests.rs` 각 1 | 범위를 이름 있는 지역 변수(`foo_b`, `scale_word`, `end_tag_name`, `red_hex`, `fold` 등)로 묶음. 같은 기대 범위를 두 번 쓰는 곳은 `std::slice::from_ref(&이름)`. 입력·기대값 그대로 |
| `cmp_owned` | 16 | `application-startup-tests.rs` 8, `application-json-tests.rs` 3, `application-context-menu-tests.rs` 2, `application-missing-draft-tests.rs` 2, `application-ai-completion-tests.rs` 1 | `rope.to_string() == x` → `rope == x`(ropey `Rope: PartialEq<&str>`·`PartialEq<String>`, 문자열 비교 결과 같음), `PathBuf::from(path) == destination` → `*path == destination`(clippy 제안, std의 `String`·`PathBuf` 비교) |
| `cloned_ref_to_slice_refs` | 7 | `auxiliary-windows-tests.rs` 4, `diagnostics-tests.rs`·`editor-documentation-tests.rs`·`editor-selection-highlight-tests.rs` 각 1 | `std::slice::from_ref(&x)` |
| `manual_contains` | 3 | `application-settings-editor-display-tests.rs` 159, `application-startup-tests.rs` 2379, `keybinding-editor-tests.rs` 261 | `.contains(&x)` |
| `needless_borrows_for_generic_args` | 3 | `application-project-rail-tests.rs` 340·344, `application-search-panel-tests.rs` 1264 | 클로저 인자의 `&` 삭제(복사 가능한 클로저라 뒤의 사용이 그대로 컴파일됨) |
| `type_complexity` | 3 | `tests/fixtures/rich-copy-oracle.rs` 1, `tests/fixtures/xterm-scrollbar-oracle.rs` 1, `editor-typescript-tests.rs` 139 | 표 머리 alias `LineHtmlCase`·`GeometryCase`(1/3 묶음 fixture와 같은 방식, 표 본문 그대로)와 `OracleSymbol`. 생성기 `docs/utils/2026-11-30-monaco-rich-copy-oracle.mjs`·`docs/utils/2026-12-03-xterm-scrollbar-state-oracle.mjs`가 같은 머리를 쓰도록 함께 고침(다시 실행하지 않음: worktree에 `node_modules` 없음, 본문 같음) |
| `too_many_arguments` | 2 | `application-inlay-hints-tests.rs` 332 `fixture_with_ports`, `lsp-symbol-locations-tests.rs` 122 `request` | 검사 전용 묶음 `CurrentFile { text, extension }`, `editor_locations::Lookup` 재사용 |
| `await_holding_lock` | 2 | `breadcrumb-host-tests.rs` 251, `terminal-input-tests.rs` 267 | 두 곳 모두 원래도 `drop(guard)` 뒤에 `.await`했지만 clippy는 명시적 `drop`을 잠금 해제로 보지 않음. 잠금을 블록 안에 두고 블록 값(`revision`, `is_drained`)만 꺼내 같은 순서로 풀리게 함 |
| `unnecessary_unwrap` | 2 | `editor-formatting-tests.rs` 106 | `is_some() && is_some()` 뒤 `unwrap()` 두 번 → `match (saved, editor) { (Some, Some) if tracked_count() == 0 => return .., waiting => (saved, editor) = waiting }`(조건·평가 순서 같음) |
| `collapsible_if` | 2 | `editor-locations-tests.rs` 1217, `lsp-document-symbols-tests.rs` 398 | let chain |
| `unused_mut`(rustc) | 1 | `zen.rs` 543 | `mut` 삭제 |
| dead code(rustc) | 1 | `application-inlay-hints-tests.rs` 292 `fixture_with_emmet_peek` | 유일한 사용처 `application-emmet-tests.rs`가 `#[cfg(all(test, unix, feature = "inspection"))]`라 같은 `#[cfg(feature = "inspection")]` |
| `unnecessary_get_then_check` | 1 | `application-tab-boundary-tests.rs` 2119 | `contains_key` |
| `needless_range_loop` | 1 | `application-git-changes-tests.rs` 802 | `sequence.iter().take(ARROW_STEPS + 1).skip(1)`. 같은 1..=N 원소를 같은 순서로 돌고, 원소가 모자라면 바로 뒤 `&sequence[ARROW_STEPS]`에서 원래처럼 실패 |
| `redundant_closure` | 1 | `editor-colors-tests.rs` 313 | `.map(provider)` |
| `iter_kv_map` | 1 | `tests/explorer.rs` 1843 | `.values().flat_map(..)`(UI 묶음 4.3절과 같음) |
| `double_ended_iterator_last` | 1 | `examples/native-lsp-mock.rs` 259 | `.next_back()` |

### 4.3 `large_enum_variant`와 크기

크기는 `const _: [(); 0] = [(); size_of::<T>()];` 형태의 임시 컴파일 오류로 잰 값입니다(잰 뒤 지웠고 diff에 없음).

| enum | 고치기 전 | 고친 방식 | 고친 뒤 |
| --- | --- | --- | --- |
| git `Command` | 456(`PatchSettings(SettingsPatch)`), 둘째 201 | `PatchSettings(Box<SettingsPatch>)`. 처리부는 `*patch`, 생성 5곳(앱 3, 검사 2)은 `Box::new` | 208 |
| lsp `Command`(비공개) | 1080(`ApplyEditorCodeAction`), 둘째 800(`ResolveEditorCodeAction`) | 두 variant의 `chosen`을 `Box<Chosen>`. 생성 2곳에서 `Box::new`, 처리부는 자동 역참조·역참조 강제로 그대로 | 경고 없음 |
| `HostReply` | 912(editor `Reply`), 둘째 376(settings `Reply`) | clippy 제안안(`Editor(Box<Reply>)`)은 `tests/`의 `let HostReply::Editor(Reply::Opened { .. }) = ..` 패턴 약 45곳을 두 단계로 풀어야 해 고르지 않음. 대신 editor `Reply`에서 큰 variant 4개의 `request`를 Box로: `EditorClipboard`(`ClipboardRequest` 592), `SymbolLocationOpened`(624), `MarkerOpened`(448 + 결과 280), `CompletionClipboard`(552). 처리부는 `&request`가 역참조 강제로 원래 타입 참조가 되어 그대로 | editor `Reply` 440, `HostReply` 440 |
| `HostCommand`(고치는 중 생김) | 624(editor `Command`), 둘째 320(terminal_agent) | clippy 제안안(`Editor(Box<Command>)`)은 `HostCommand::Editor(` 약 200곳을 바꿔야 해 고르지 않음. editor `Command`에서 520(= 320 + 200)을 넘는 variant 5개를 Box로: `OpenSymbolLocation`(624), `EditorClipboard`(592), `EditorRichCopy`의 `request`(480 + 80), `ReadCompletionClipboard`(552), `RunEditorText`(528). 같은 요청을 돌려주는 `Reply` variant(`EditorClipboard`·`SymbolLocationOpened`·`CompletionClipboard`)에는 받은 Box를 그대로 넘겨 다시 할당하지 않음(`MarkerOpened`만 Box 안 한 `OpenMarker`에서 와 `Box::new`). 생성 11곳(앱 `src` 8: `domains/editor.rs` 7, `editor-locations.rs` 1, 검사 3: `editor-completion-consumer-tests.rs`)은 `Box::new`, `terminal_target`·`editor_clipboard.begin`처럼 값을 받는 곳은 `*request` | editor `Command` 480, `HostCommand` 480 |

### 4.4 인자 묶음 struct

| 함수 | 묶음 | 호출부 |
| --- | --- | --- |
| `breadcrumb_menu::Menu::show`(10) | `Trigger { id, label, emphasized, interactive }` | `breadcrumbs.rs` 2 |
| `command_dispatch::apply_document_edits_with_cursor`(9) | `DocumentEditBuffers { pending, errors, replaced_values }` | `apply_document_edits` 안 1, `domains/editor.rs` 1. 많이 쓰는 `apply_document_edits`(7)는 그대로 |
| `editor_ai_completion::State::observe`(8)·`request`(9) | `RequestTarget { project, source, owner, file }` | `editor-completion-provider.rs` 3, `editor-completion-consumer-tests.rs` 4 |
| `editor_colors::State::paint`·`mouse_hover`(각 8) | `PaintedEditor { view, geometry, hovered }` | `domains/editor.rs` 1, `paint` 안 1 |
| `editor_formatting::State::begin`·`begin_automatic`(각 8)·`begin_with_input`(9) | `Target { project, source, owner }` | `domains/editor.rs` 2, `editor-formatting-tests.rs` 10(검사 `Fixture::target()`), `lsp-editor-formatting-tests.rs` 2 |
| `editor_links::State::display`(8) | `Runtime { tasks, context }` | `domains/editor.rs` 1, `editor-links-tests.rs` 2 |
| `editor_locations::State::begin`(8) | `Lookup { kind, mode }` | `editor-locations.rs` 1, `domains/editor.rs` 3, 검사 30(`editor-locations-tests.rs` 19, `lsp-symbol-locations-tests.rs` 4(helper `request` 안 1 포함, helper 호출 6곳은 `Lookup`을 넘김), `symbol-location-host-tests.rs` 3, `application-startup-tests.rs` 3, `application-editor-message-tests.rs` 1) |
| `editor_markdown::State::paint`(8) | `PreviewStyle { appearance, colors, locale }` | `domains/editor.rs` 1 |
| `editor_markdown_html::inlines`(8) | `CodeScope { code_element, code_parent }`(`Default`) | 같은 파일 3 |
| `terminal_surface` `capture_mouse`(8) | `PointerInput { position, modifiers, is_pointer_down }` | 같은 파일 1 |

- `domains/editor.rs`의 편집기 본문 함수(7000행대)는 원래 한 줄이 길어 rustfmt가 건너뛰는 구간이라, 그 안의 호출부 수정도 같은 한 줄 형식을 따랐습니다(`cargo fmt --check` 통과).

### 4.5 editor·syntax (1/3 묶음 잔여, 사용자 결정 7번)

1. `tests/document-symbols.rs`의 deprecated 필드 2건: editor `Cargo.toml`에 `[dev-dependencies] serde_json = "=1.0.151"`을 더하고, `DocumentSymbol`·`SymbolInformation` 입력을 LSP 서버가 보내는 것과 같은 camelCase JSON(`deprecated` 키 없음)에서 `serde_json::from_value`로 만들었습니다. 값은 원래 literal과 같습니다(`detail`, `kind`, `tags`, `range`, `selectionRange`, `children`는 빈 배열도 `Some(vec![])`, flat 쪽 `tags`·`deprecated`는 키 없음 = `None`).
    - lock: `cargo check --all-targets --offline`(`--locked` 없이 한 번)으로 갱신했고 `git diff`는 `native/taide-native-editor/Cargo.lock`의 `taide-native-editor` 항목 `dependencies`에 `"serde_json"` 한 줄 추가뿐입니다(serde_json 1.0.151 패키지 항목은 lsp-types 의존으로 이미 있었음). editor를 path로 쓰는 다른 native lock(syntax·ui·app·remote-web)은 path 의존의 dev-dependencies를 담지 않아 바뀌지 않았고, 그 crate들의 `--locked` 검사가 통과합니다.
2. editor `src/json-schema-document.rs` 60행 `#[allow(clippy::too_many_arguments)]` 삭제: `pub fn diagnostics`(10)를 공개 `ValidatedDocument { input, resource, language }`와 `Compilers { associations, patterns }`로 묶어 7개로. 호출부 3곳: 앱 `editor-json-validation.rs`(필드 평가 순서가 원래 인자 순서와 같아 `resource_uri(..)?`·`contributions()?`의 조기 반환 순서도 같음), syntax `tests/schema-document.rs` 2곳(검사 const `COMPILERS`).

## 5. 게이트 script와 CI (메인 채택 결정 6)

- `docs/utils/2026-11-03-native-merge-gate.sh`: `report` 다음에 `clippy <보고이름> <crate> [추가 인자]` 함수를 두고, remote-web 단계 뒤·fmt 단계 앞에서 `clippy-app`(기본 feature), `clippy-app-inspection`(`--features inspection`), `clippy-ui`(`--features native-host,inspection`), `clippy-editor`, `clippy-syntax`, `clippy-terminal`, `clippy-retained`를 보고합니다. 명령은 `cargo clippy --manifest-path … --all-targets --no-deps "${TARGET[@]}" -- -D warnings`(`TARGET`의 `--locked`·`--target-dir`·`--offline`을 그대로 씀), 제한 시간은 `CRATE_TIMEOUT_SECONDS`입니다.
    - 로그는 `$OUT/clippy/<보고이름>.log`에 둡니다. 마지막 요약 루프가 `$OUT/*.log`만 읽으므로 요약 출력과 다른 단계는 바뀌지 않습니다. CI의 실패 artifact는 `$RUNNER_TEMP/native-gate` 전체라 하위 폴더도 올라갑니다.
    - 앱을 두 번 보는 이유: 기본 feature에서만 나는 경고(예: `inspection` 전용 검사만 쓰는 helper의 dead code)와 `inspection`에서만 컴파일되는 코드의 경고가 서로 다릅니다. 기존 게이트의 `app`·`app-inspection` 보고 이름과 짝을 맞췄습니다.
    - UI를 `native-host,inspection`으로 보는 이유: 기본 feature에서는 `workbench`·`snippet-editor`·`settings-shell-profiles` 검사가 required-features로 빠집니다. 게이트의 UI 테스트 단계와 같은 feature입니다.
    - `bash -n` 통과. 실제 실행은 메인 병합 게이트 몫입니다(이 lane에서는 같은 명령을 crate별로 직접 실행해 7절 결과를 얻음).
- `.github/workflows/ci.yml` `native` job: `dtolnay/rust-toolchain@stable`의 `components: rustfmt` → `rustfmt, clippy`(이 action은 `--profile minimal`로 설치해 clippy를 따로 요청해야 함, 같은 파일 50~51행 설명). 다른 단계는 그대로입니다.

## 6. UI `[[test]]` required-features (사용자 결정 7번 나)

- `native/taide-native-ui/Cargo.toml`: `workbench`의 required-features를 `["native-host", "inspection"]`으로, `settings-shell-profiles`를 같은 required-features로 새로 등록했습니다(`snippet-editor`와 같은 형태).
- 결과: 기본 feature `cargo check --all-targets --locked` 종료 0(고치기 전 101, 2절). lock 변화 없음(`--locked` 통과, `git status`에 UI lock 없음).
- 병합 게이트의 UI 단계는 `--features native-host,inspection`이라 두 검사가 그대로 포함됩니다. 7절의 UI 검사 수로 확인했습니다.

## 7. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/clippy-native`(editor lock 갱신 1회만 `--locked` 없이)입니다.

| 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| app clippy(1절 명령) | 101, 128건 | 종료 0, 앱 경고 0(출력은 vendored fork 19줄) |
| app clippy `--features inspection` | 101 | 종료 0, 앱 경고 0 |
| app `cargo check --all-targets` | 기존 경고 8 | 종료 0, 앱 경고 0(출력 19줄 모두 vendored fork) |
| editor clippy `--all-targets --no-deps -- -D warnings` | 101, 2건 | 종료 0, 경고 0 |
| syntax clippy | 0 | 종료 0 |
| UI clippy `--features native-host,inspection` | 0(2/3 묶음) | 종료 0(vendored fork 1줄) |
| UI clippy 기본 feature | (`--all-targets`가 컴파일되지 않음) | 종료 0(vendored fork 1줄) |
| terminal clippy, retained clippy | 0 | 종료 0 |
| UI 기본 feature `cargo check --all-targets` | 101(2절) | 종료 0 |
| editor 검사 `cargo test --no-fail-fast` | 통과 491, 무시 1(1/3 묶음 4절, 결과 줄 91) | 통과 491, 무시 1, 실패 0(결과 줄 91) |
| syntax 검사 `cargo test --no-fail-fast` | 통과 187, 무시 3(결과 줄 20) | 통과 187, 무시 3, 실패 0(결과 줄 20) |
| `cargo fmt -- --check` app·ui·editor·syntax·terminal | | 모두 통과 |
| remote-web Wasm `cargo check --target wasm32-unknown-unknown --lib` | | 종료 0. 출력의 remote-web 경고 6건은 동결 소스의 기존 dead code(2/3 묶음 6절과 같음) |
| 앱 lib 넓은 필터 검사(아래 명령) | 통과 1016, 실패 0, 걸러짐 461(205초) | 통과 1016, 실패 0, 걸러짐 461(198초). 시간 초과 재실행 없음 |
| 앱 lib `--features inspection -- emmet_tests sticky_definition_tests symbol_location_host:: --test-threads=2` | (병합 게이트 `gate-1203m` app-inspection 18, `symbol_location_host` 8개는 위 넓은 필터 밖) | 통과 26(= 18 + 8), 실패 0 |
| LSP mock 다시 빌드(`examples/native-lsp-mock.rs` 수정 반영) 뒤 앱 lib `-- lsp:: selection_range --test-threads=2` | (넓은 필터 실행은 고치기 전 mock 실행 파일을 씀) | 통과 79, 실패 0 |
| 앱 통합 검사 `--test explorer -- 탐색기_행은_들여쓰기_뒤에_chevron`(고친 `tests/explorer.rs` 검사) | | 통과 1 |
| UI 검사 `cargo test --features native-host,inspection --no-fail-fast -- --skip snippet_`(병합 게이트 UI 단계와 같은 feature) | 통과 913, 실패 1, 걸러짐 33(결과 줄 37, 2/3 묶음 QA 2절) | 통과 913, 실패 1, 걸러짐 33(결과 줄 37). 실패는 같은 `tests/snippet-parser.rs`의 bun oracle 검사(worktree에 `node_modules` 없음). `workbench`·`settings-shell-profiles`를 포함해 수가 줄지 않음 |
| `bash -n docs/utils/2026-11-03-native-merge-gate.sh` | | 통과 |
| 게이트 함수의 빈 추가 인자 확인 | | `/bin/bash` 3.2.57에서 `set -u`와 `shift 2` 뒤 빈 `"$@"`가 오류 없이 펼쳐짐(scratchpad 임시 script로 확인, 저장소에 남기지 않음) |

- 앱 lib 넓은 필터 검사 명령: `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- application:: lsp:: editor_ terminal_ breadcrumb_host:: diagnostics:: auxiliary_windows:: keybinding_editor:: problems:: domains:: zen:: preview_ status_error_banner:: host:: command_dispatch:: --skip <휴지통 검사 3개> --test-threads=2`. 이번에 고친 lib 모듈과 검사 모듈을 덮도록 고른 필터이고(lib 검사 1477개 가운데 1016개), LSP mock(`…/targets/clippy-native/debug/examples/native-lsp-mock`)은 미리 있었습니다. 필터 없는 전체 실행은 메인 병합 게이트 몫입니다.
- 실제 앱 경로: 기능 변화가 없는 구조·관용구 수정이라 새 경로는 없습니다. 바뀐 시그니처와 Box로 바꾼 명령·응답은 모두 실제 `App` 경로(main.rs → NativeApplication → `AppSurfaces`·host worker)에서 쓰이는 것이고, 아래 앱 lib 넓은 필터 검사가 그 경로(편집기 영역, peek·정의 이동, 색 선택기, 링크, 서식, AI 인라인 완성, 클립보드, markdown 미리보기, 터미널 마우스, breadcrumb, 상태 오류 배너 등)를 실행합니다.
- 사용자에게 보이는 문구는 추가하지 않아 `string_audit`는 실행하지 않았습니다.

## 8. 남은 범위

1. 이 lane 범위 안에서 남은 lint는 없습니다. 여섯 crate 모두 `-D warnings` 종료 0입니다.
2. 1/3 묶음 QA 5절 1번과 2/3 묶음 QA 7절 3번의 "허락 P22 대기"는 2026-12-04 사용자 결정 7번(가)로 해소됐습니다(4.5절).
3. 메인 병합 뒤: 게이트 script의 새 clippy 단계 7개를 포함한 병합 게이트 한 번(이 lane은 같은 명령을 직접 실행), 필터 없는 앱 전체 테스트, UI `snippet-parser`·`snippet-session` bun oracle 검사(worktree에 `node_modules` 없음), CI `native` job 첫 실행에서 clippy component 설치 확인.
4. 기존 기록과의 차이: 앱 lib 검사 빌드의 링크 단계에 `ld: __eh_frame section too large` 경고(`linker_messages`)가 고치기 전과 같이 나옵니다. clippy·`cargo check`에는 나오지 않는 링크 경고라 이 lane 기준(컴파일·clippy 경고) 밖이며 바뀐 것이 없습니다.

## 9. 수정(lane 리뷰 반영, 2026-12-04)

차단 항목은 없었고, 과대 판정 3건과 비차단 지적 가운데 문서로 고칠 수 있는 것을 반영했습니다. 이번 수정은 문서만 바꿨고 코드·Cargo 파일은 그대로라 7절의 cargo 결과를 그대로 씁니다(다시 실행하지 않음).

### 9.1 상태 판정 낮춤

- 31-B2 "native clippy 편입" 가운데 이 lane 몫(여섯 crate `-D warnings` 종료 0, 게이트 script clippy 단계, CI clippy component)은 변경과 lane 안 검사를 마쳤습니다. 그러나 배치 항목 31-B2 전체로는 `partial`(병합 게이트 대기)입니다. 앞 반환의 3/3 `complete`, 2/3 `done`은 "lane 범위 완료, 병합 게이트 대기"로 고쳐 읽습니다.
- 완료로 올리려면 남은 확인(모두 메인 병합 뒤, 8절 3번과 같음):
    1. 새 clippy 단계 7개(`clippy-app`, `clippy-app-inspection`, `clippy-ui`, `clippy-editor`, `clippy-syntax`, `clippy-terminal`, `clippy-retained`)가 들어간 병합 게이트 script 실제 실행. 이 lane은 `bash -n`과 빈 추가 인자 확장만 확인했고, 같은 cargo 명령은 crate별로 직접 실행했습니다.
    2. 필터 없는 앱 전체 테스트. 이 lane은 앱 lib 1477개 가운데 넓은 필터 1016개, `inspection` 26개, LSP mock 재빌드 뒤 79개, 통합 검사 1개만 실행했습니다.
    3. UI `tests/snippet-parser.rs`·`tests/snippet-session.rs` bun oracle 검사와 이 lane이 머리를 고친 fixture 생성기 `.mjs` 재실행(worktree에 `node_modules` 없음. 생성기가 내는 type alias 머리와 커밋될 `.rs` 머리는 읽어서만 대조).
    4. CI `native` job 첫 실행에서 clippy component 설치와 clippy 단계 소요 시간 확인.
- 1/3 묶음의 `partial`(editor `tests/document-symbols.rs` 2건, 기존 `#[allow]` 1곳)은 4.5절로 닫혔습니다. 이번에 다시 검색해 `native/` 아래(vendor 제외) `.rs`의 `#[allow(`·`#![allow(`·`#[expect(` 0건, `Cargo.toml`·`clippy.toml`의 `[lints]`·`[workspace.lints]`·임계값 0건입니다(9.4절). 1/3·2/3 QA에도 이 절을 가리키는 수정 절을 더했습니다.

### 9.2 문서 오기 고침

- 3절 표 "app 전체(1절 명령)"의 고치기 전 칸 `101`은 종료 코드였습니다. 7절 표와 같게 `128(종료 101)`로 고쳤고, `--features inspection` 줄은 건수를 세지 않았으므로 `종료 101(건수 기록 없음)`으로 적었습니다.
- 2/3 QA 4절의 lint별 위치·건수는 고치기 전 실행 출력이 아니라 diff에서 다시 센 값입니다(그 문서 4절 머리에 적혀 있고, 합계 lib 80·lib test 14는 실행 기록과 같음). 1/3 QA와 이 문서 4절 표는 고치기 전 실행 출력 기준입니다. 2/3 QA 2절·3절이 `tests/` 표를 4.3절로 가리키던 것은 4.4절로 고쳤습니다.
- `20-gates-31-33.md` 31-B2 절 끝에 이 lane이 붙인 "갱신(2026-12-03)" 줄 3개 가운데 앞 두 줄은 낡았습니다(P22 대기, 남은 묶음). lane 지시(한 줄)에 맞춰 현재 상태와 남은 확인을 담은 한 줄로 합쳤습니다.

### 9.3 병합하는 쪽 참고

- UI 공개 서명 변경(2/3 QA 5절): `NativeEditor::show_presented`·`show_tokenized`(`EditorInput`), `reveal_tokenized`(`RevealPosition`), `show_request_bounded`·`show_request_joined`(`EditorAdditions`), `editor_find_widget::show`·`input`(`FindSession`·`FindMatching`), `editor_color_picker::show`(`Anchor`), `ui_dialog::dialog`(`DialogFrame`), `settings_view::Views::prepare`(`Result<Output, Box<Output>>`). `show_request_with_code_actions`·`_with_inlay_hints`·`_with_code_lenses`는 `show_request_with_additions` 하나로 바뀌어 없어졌습니다. 이 worktree의 remote-web `src`에서 위 이름 검색은 0건입니다(9.4절). 다만 동결 해제 뒤 다른 worktree에서 진행 중인 remote-web lane이 base 시점의 옛 서명으로 새 호출을 쓰면 병합 때 컴파일 오류가 납니다. 이 lane은 다른 worktree를 볼 수 없어 확인하지 않았으므로 병합하는 쪽이 그 lane들의 UI 호출부를 확인해야 합니다.
- 충돌 면적: 추적 파일 204개(docs·CI 포함, `git diff --shortstat` 기준 +3582/−2675)가 바뀌었습니다. 특히 앱 `domains/editor.rs`, 앱 `editor-locations.rs`(2042행대 클로저 재들여쓰기), UI `editor_surface.rs`(`show_request_*` 서명), `settings-sections-view.rs`·`settings-view.rs`, `snippet-catalog.rs`(검사 모듈 이동), `shell.rs`는 같은 파일을 바꾸는 다른 lane이 먼저 병합되면 충돌합니다. 이 lane을 마지막에 병합하거나, rebase 뒤 여섯 crate clippy(1절 명령)를 다시 돌리는 편이 낫습니다. `Cargo.lock`은 editor 하나만 바뀌었습니다.
- 게이트 출력: 마지막 요약 루프가 `$OUT/*.log`만 읽으므로 clippy 실패는 `clippy-<이름> <종료 코드>` 한 줄로만 보이고 상세는 `$OUT/clippy/<이름>.log`(CI 실패 artifact에 포함)에 있습니다. 다른 단계와 출력 형식을 바꾸지 않는다는 메인 채택 결정 6을 따른 결과입니다.
- 운영 위험(이 lane 범위 밖): CI `native` job은 `timeout-minutes: 120`(`ci.yml` 83행)인데 clippy 7회(앱 두 번)가 더해집니다. macOS 콜드 캐시에서 늘어나는 시간은 근거가 없어 첫 실행에서 봐야 합니다. toolchain이 floating `stable`(`dtolnay/rust-toolchain@stable`, 100행)이라 새 clippy lint가 코드 변경 없이 `-D warnings`로 CI를 깰 수 있습니다.

### 9.4 검증

| 명령 | 결과 |
| --- | --- |
| `rg -n --glob '!**/vendor/**' --glob '*.rs' "#\[allow\(\|#!\[allow\(\|#\[expect\(" …/native` | 0건 |
| `rg -n --glob '!**/vendor/**' --glob 'Cargo.toml' --glob 'clippy.toml' --glob '.clippy.toml' "^\[lints\|^\[workspace.lints\|threshold" …/native` | 0건 |
| `rg -n "<9.3절의 바뀐 UI API 이름>" …/native/taide-remote-web/src` | 0건 |
| `git diff --shortstat` | 204 files changed, 3582 insertions(+), 2675 deletions(-) |
| `git diff --check -- docs/handoff/native-completion/20-gates-31-33.md` | 출력 없음(종료 0) |
| `grep -nE "[[:space:]]+$"` 세 QA 문서(미추적이라 `git diff --check` 대상 아님) | 0건 |
| `grep -c "clippy-native lane" …/20-gates-31-33.md` | 1(갱신 줄 하나로 합쳐짐) |

- cargo 검사는 다시 실행하지 않았습니다. 코드·Cargo 파일이 7절 실행 때와 같고 문서만 바뀌었기 때문입니다.

## 10. 메인 병합 뒤 (2026-12-04)

- 병합 게이트 `gate-1204b`: 21단계 모두 0(앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481, clippy 7단계와 fmt 5단계 포함). 필터 없는 앱 전체 1477 통과. `bun run lint` 오류 0, `format:check` 통과.
- 첫 실행 `gate-1204a`는 앱 검사 2건(`search_panel_tests` 보조 창 검색, `startup_tests` F4 아웃라인 이동)이 10초 대기 시간 초과로 `app 101`(나머지 20단계 0). 같은 앱 전체 재실행 1477 통과, 두 검사 단독 각 30회 통과로 재현되지 않았습니다. 테스트 부채로 B2 QA 11절에 적었습니다.
- 남은 것은 CI `native` job 첫 실행 확인뿐입니다.
