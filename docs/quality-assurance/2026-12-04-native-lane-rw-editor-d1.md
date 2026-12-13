# rw-editor D1 편집기 host 게이트 해소

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D1 행·7.2절 D1 기본안 · 커밋 `d0f02fa6`(1단계 `a9a52c87`).

## 1. 구현

### 1.1 UI host 게이트 해소(1단계, `a9a52c87`)

- `native/taide-native-ui/src/lib.rs`: `native-host` 게이트 31곳 중 29곳을 해소했습니다. `controller`와 `document_admission`만 host 전용으로 남기고, `diff_view`·`editor_ai_edit`·`editor_brackets`·`editor_caret`·`editor_code_actions`·`editor_code_lenses`·`editor_color_decorators`·`editor_color_picker`·`editor_completion`·`editor_context_menu`·`editor_definition_link`·`editor_diagnostics`·`editor_display`·`editor_documentation`·`editor_find`·`editor_find_widget`·`editor_formatting_input`·`editor_inlay_hints`·`editor_inline_suggest_toolbar`·`editor_locations`·`editor_markup`·`editor_message`·`editor_minimap`·`editor_minimap_layout`·`editor_overview`·`editor_problems`·`editor_rename`·`editor_scroll`·`editor_sticky_scroll`가 remote-web 빌드에 들어옵니다.
- `native/taide-native-ui/src/editor_surface.rs`: `native-host` 표기 458곳을 정리했습니다. 단일 게이트 408곳(전체 줄 403 + 인라인 5)을 제거해 host 그리기·상태 경로가 양쪽 빌드에서 컴파일되게 했고, 비-host 대체 분기 41곳은 위치를 보존한 채 `#[cfg(any())]`로 컴파일에서 제외했습니다(대체 분기가 host 경로와 같은 이름을 정의해 동시에 컴파일할 수 없고, D1 완료 조건은 비-host에서도 전체 그리기·상태 경로를 쓰는 것입니다). `#[cfg(all(feature = "native-host", ...))]` 7곳은 inspection 전용 도우미라 기존 의미를 유지했습니다.
  - 정정(2026-12-13, rw-fix-editor core, editor-core-13·moved-code-7): `cfg(any())`는 항상 거짓이라 41곳(`editor-geometry.rs` 3곳 포함 44곳)은 어떤 빌드에서도 컴파일·검사되지 않는 죽은 코드였습니다. 모두 지웠고 host 분기만 남았습니다. QA `2026-12-13-native-lane-rw-fix-editor-core.md`.
- 같은 단계에서 `editor_surface`가 참조하는 host-free 도우미를 열었습니다: `editor-gutter.rs` 2곳(`line_numbers_width`·`lane_column`), `editor-geometry.rs` 23곳과 비-host 분기 3곳(`content_byte_at`·`context_menu_byte_at`·`RowLayout` preview/hint/bracket/semantic 필드·`EditorGeometry.minimap_rect` 등), `editor-paint.rs` 3곳, `editor-row-text.rs` 3곳. paint point 상수 `NESTED_PAINT_POINT`·`SCROLLBAR_PAINT_POINT` 2곳은 non-host+inspection에서도 필요해 `all(native-host, any(test, inspection))`에서 `any(test, inspection)`으로 완화했습니다.

### 1.2 `presentation.rs`의 비-host 옵션·색

- `editor_presentation(settings)`의 `#[cfg(feature = "native-host")]`/`#[cfg(not(...))]` 이중 정의를 없애고, non-host에서도 word wrap 외 설정을 모두 매핑합니다: `suggest_preview`, `render_whitespace`, `rulers`, `cursor_style`, `cursor_blinking`, `smooth_caret`, `scroll_beyond_last_line`, `smooth_scrolling`, `bracket_pair_colorization`, `bracket_pair_guides`, `sticky_scroll`, `minimap`.
- 색 도우미 11개(`editor_display_colors`·`editor_bracket_colors`·`editor_sticky_colors`·`editor_minimap_colors`·`editor_diagnostic_colors`·`editor_overview_colors`·`editor_problem_colors`·`editor_location_colors`·`editor_documentation_colors`·`editor_markdown_colors`·`editor_completion_colors`)의 `native-host` 게이트를 제거했습니다. 모두 `ResolvedTheme`와 `taide_model`만 씁니다.
- 공개 API `editor_presentation_with_colors(theme, settings) -> AppResult<EditorPresentation>`를 추가했습니다(346행). 옵션에 display·bracket·sticky·minimap·overview 색을 채워 돌려줍니다. remote-web이 `BrowserEditor::show_file`·`show_app_file`에서 이 함수로 presentation을 만들어 `NativeEditor`에 넘깁니다.

### 1.3 `find.rs` 시간 주입(lock 불변)

- `native/taide-native-editor/src/find.rs`에서 `std::time::Instant`를 제거했습니다. `SearchBudget`은 `started: Duration`과 `now: &dyn Fn() -> Duration`을 보관하고, `expired`·`remaining`이 `(now)()`와 `started`의 차이로 계산합니다.
- 공개 API `find_matches_with`·`find_next_with`·`find_previous_with`를 추가했습니다(190·270·351행). 기존 `find_matches`·`find_next`·`find_previous`는 `default_clock()`으로 위임합니다. `default_clock()`은 non-wasm에서 `std::time::Instant`를 캡처한 clock을, wasm32에서는 `Duration::ZERO`를 돌려줍니다(587·593행). 이로써 wasm 빌드에는 `Instant::now()` 호출 경로가 남지 않습니다.
- `find-replacement.rs`에 `replacement_edits_with(..., now)`를 추가하고 기존 `replacement_edits`는 `default_clock()`으로 위임합니다(243·265행).
- `native/taide-native-ui/src/editor-find.rs`의 `refresh`·`all_matches`·`replace_all` 3곳이 `crate::Instant::now()`(= `web_time::Instant`)를 시작점으로 잡고 `elapsed()` clock을 주입합니다.
- `Cargo.toml`·`Cargo.lock`·의존 그래프는 바뀌지 않았습니다(사양 7.2절 D1 기본안).

### 1.4 `intents/editor.rs`와 remote-web match

- `native/taide-native-ui/src/intents/editor.rs`의 `native-host` 게이트 변형 10개를 non-host에서도 나열되게 했습니다: `ChooseIndentation`, `FormatEditor`, `RenameEditor`, `CodeActions`, `ToggleEditorStickyScroll`, `UnicodeHighlight`, `FontZoom`, `ToggleInlineSuggestToolbar`, `ToggleTabFocusMode`, `ShowOrFocusStandaloneColorPicker`. 이들이 참조하는 `command-registry.rs`의 `IndentationCommand`·`UnicodeHighlightCommand`·`FontZoom`과 각 impl 게이트 6곳도 함께 열었습니다.
- `native/taide-remote-web/src/remote-domains/editor.rs`의 match를 enum 14개 전체를 나열하는 exhaustive match로 확장했습니다. 새 10개는 `{}` no-op arm입니다.

### 1.5 remote-web 편집기 표시 경로

- `native/taide-native-ui/src/editor_surface.rs`에 `NativeEditor::show_presented_with_save(ui, store, view, request_focus, presentation)`를 추가했습니다(1636행). `show_presented`에 기본 Cmd+S keymap을 붙여 `EditorOutput::save_requested`를 보존합니다.
  - 정정(2026-12-13, rw-fix-editor core, editor-core-2·9): 3b5fdeef까지 `save_requested`는 UI 출력까지만 있었고 `BrowserEditor::show_tab`이 버려 원격 파일 탭 Cmd+S가 `file_save`를 보내지 않았습니다. 지금은 `FileViews::show_surface`가 `prepare_save_after_format`으로 요청을 만들고 `BrowserEditor::send_save`가 보냅니다(`tests/untitled-d2.rs` `cmd_s는_서버_dto로_읽히는_file_save를_준비하고_응답으로_dirty를_푼다`). 원격 표시는 모두 `show_tokenized_with_save_and_completion`(접기 painter 포함)으로 옮겨 쓰는 곳이 없어진 `show_presented_with_save`·`show_tokenized_with_save`는 지웠습니다. 같은 묶음에서 접기도 정정했습니다: 3b5fdeef까지 원격 presentation은 `folding`을 켜지 않아 접기가 동작하지 않았고, 지금은 `apply_document_tier`와 chevron painter로 켭니다.
- `native/taide-remote-web/src/files.rs`: `FileSurface`에 `presentation: &'a EditorPresentation`을 더하고 `FileViews::show`가 `show_presented_with_save`로 그립니다(83·626행).
- `native/taide-remote-web/src/browser-editor.rs`: `show_file`·`show_app_file`이 `editor_presentation_with_colors(theme, settings)`로 presentation을 만들어 파일 표면에 넘깁니다(1117·1214행).
- `editor_surface.rs`의 minimap 그리기에서 `minimap_rect.unwrap()`·`minimap_colors.unwrap()`를 제거했습니다(4283행). `measure`가 이미 `minimap_colors.is_some()`을 요구하지만, `(Some(dimensions), Some(rect), Some(colors))` 패턴으로 받아 하나라도 없으면 `input_state.minimap.clear()`로 빠집니다.

## 2. 검사

메인이 병합 전 확인한 결과입니다. UI·editor·remote-web 모두 lane target-dir `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-editor`를 썼습니다.

| 검사 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection` | lib 389 통과, 통합 테스트 전부 통과, 실패 0. `tests/snippet-parser.rs` 10건과 `tests/snippet-session.rs` 5건은 worktree에 `node_modules`가 없어 bun oracle을 읽지 못해 제외했습니다(사용자 지시의 "snippet 5건"보다 실제 제외 대상이 15건입니다). |
| 앱 lib 편집기 필터 `-- --test-threads=2` | 494 통과. LSP mock 선행 빌드 뒤 실행했고, 휴지통 검사 3개는 `--skip`했습니다. |
| remote-web host `cargo test --features inspection --no-fail-fast` | 57 통과(기존 53 + B1 4), 실패 0. |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry` | exit 0. |
| browser-probe `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0. |
| `cargo fmt -- --check` (UI·editor·remote-web) | exit 0. |
| clippy | 실행하지 않았습니다. native clippy 경고 약 300건은 별도 lane 대기 상태입니다. |

경고는 기존 외부 crate(vendored eframe `homepage`, egui-input `f32::EPSILON`)와 non-host `dead_code`(`editor-code-lenses::label_parts`, `editor-completion`·`editor-documentation`의 inspection `geometry`)뿐입니다.

## 3. 원본 근거

| 기능 | 원본 근거 |
| --- | --- |
| 찾기·바꾸기 | `src/shared/lib/monaco/monaco-actions.ts` 66-72·409-461·609(editor-28) |
| minimap | `src/features/editor/code-editor.tsx` 246-252·275(editor-15) |
| sticky scroll | `code-editor.tsx` 279(editor-16) |
| 접기 | `code-editor.tsx` 271, `monaco-actions.ts` 747-826(editor-20) |
| 괄호 색·가이드 | `code-editor.tsx` 271·294(editor-12·editor-13) |
| 편집기 기본 색 | `src/shared/lib/monaco/theme.ts`(editor-6) |
| host 게이트 해소 범위 | 사양 3.3절(게이트 31곳·`editor_surface` 472곳)·6.1절 D1 행·7.2절 D1 행 |
| 원격에서 찾기·바꾸기·미니맵·sticky·접기·괄호가 원본과 같은 화면인지 | 사양 1.6절 editor 행, 4절 editor 행 |

## 4. 원본과 다르게 둔 점

- **`editor::Intent` 10개 no-op**: remote-web `remote-domains/editor.rs`에서 `ChooseIndentation`·`FormatEditor`·`RenameEditor`·`CodeActions`·`ToggleEditorStickyScroll`·`UnicodeHighlight`·`FontZoom`·`ToggleInlineSuggestToolbar`·`ToggleTabFocusMode`·`ShowOrFocusStandaloneColorPicker`는 아무 동작도 하지 않습니다. `EditDocument`·`FoldDocument`·`NewUntitled`·`RequestSaveTab`도 기존처럼 no-op입니다. 데스크톱 실행 경로는 `native/taide-native-app`의 영역 match에 그대로 있습니다.
- **찾기·바꾸기 위젯 미연결**: `editor_find`·`editor_find_widget` 모듈은 remote-web 빌드에 들어오고 시간 주입도 끝났지만, remote-web에는 `EditorFind` 상태·위젯·키 입력 배선이 없습니다. `command-registry.rs`의 `EDITOR_FIND_AVAILABLE`도 `cfg!(feature = "native-host")`라 non-host에서 찾기 명령이 runnable이 아닙니다. 따라서 "찾기·바꾸기가 remote-web에서 동작"은 컴파일·로직·clock 수준까지이고 브라우저 화면 동작은 아직 아닙니다. 이 행을 partial로 두는 주된 이유입니다.
- **bold/medium family 미등록**: 데스크톱은 `presentation_refresh::editor_presentation`에서 `options.bold_family = Some(FontFamily::Name(EDITOR_BOLD_FAMILY))`를 설정합니다. `editor_presentation_with_colors`는 이 값을 채우지 않아 remote-web에서 `bold_family`는 `None`이고, `font_families`의 bold·medium face도 remote-web에 등록되어 있지 않습니다(B3 글꼴 몫). 굵은·중간 굵기 글자는 기본 family로 그려집니다.
- **비-host 최소 대체 분기 비활성**: 1단계에서 41개 `cfg(not(native-host))` 분기를 `cfg(any())`로 컴파일에서 제외해, non-host도 host와 같은 그리기·상태 경로를 씁니다. 기본 옵션(minimap·sticky 등 꺼짐)에서는 차이가 드러나지 않지만, 기존 최소 경로와 동작이 완전히 같지는 않습니다.
  - 정정(2026-12-13): 이 분기들은 2026-12-13 rw-fix-editor core 묶음에서 삭제했습니다.
- **paint point 상수 2곳**: `NESTED_PAINT_POINT`·`SCROLLBAR_PAINT_POINT`의 `all(native-host, ...)` 조건을 `any(test, feature = "inspection")`으로 바꿨습니다. non-host+inspection 빌드가 오류 없이 컴파일되기 위한 최소 변경입니다.
- **minimap None 처리**: 색이 없는 상태에서 minimap을 그리지 않고 상태를 비웁니다. `measure`가 색을 요구하므로 실제로는 기존에도 None이 아니었지만, `unwrap`을 제거해 방어적으로 처리합니다.
- **사용자 문자열**: 새 문구를 만들지 않았습니다. 기존 locale 키만 씁니다.

## 5. 브라우저 실기 항목

자동 검사로 대신하지 않은 항목입니다(D11). 모두 "미확인(실기)"입니다.

1. 원격 페이지가 CSP 아래에서 wasm을 시작하고 splash가 걷히는지(A3·A4 선행).
2. 파일 탭에서 설정의 minimap·sticky scroll·접기·괄호 색/가이드·공백/눈금자·커서 표시가 데스크톱과 같게 그려지는지, 테마 색이 같은지.
3. 설정에서 위 옵션을 바꿨을 때 다음 프레임에 반영되는지.
4. 한국어 IME 조합과 텍스트 입력, 클립보드 복사·붙여넣기.
5. wasm에서 찾기 검색의 1초 시간 초과가 실제로 동작하는지(대형 문서), 찾기·바꾸기 위젯을 연결한 뒤의 검색·이동·치환.
6. 페이지 새로고침·재연결 뒤 편집기 표시 상태와 저장 요청(Cmd+S) 경로.

## 6. 테스트 부채

- UI `tests/snippet-parser.rs` 10건과 `tests/snippet-session.rs` 5건은 worktree에 `node_modules`가 없어 실행하지 못했습니다. 메인 병합 게이트에서 실행해야 합니다.
- non-host `editor_presentation` 옵션 매핑과 `editor_presentation_with_colors`의 색 값를 직접 단언하는 검사가 없습니다. remote-web은 이 함수를 호출하지만 host 테스트는 데이터층 위주입니다.
- find clock 주입은 wasm 컴파일까지만 확인했고, wasm 런타임에서 `web_time` clock으로 시간 초과가 동작하는 검사는 없습니다.
- `editor::Intent` 10개 no-op은 exhaustive match 컴파일로만 확인했습니다. 실제 원격 실행 경로가 생기면 동작 검사가 필요합니다.
- minimap None 가드와 `show_presented_with_save`의 save_requested 경로를 직접 재현하는 검사가 없습니다.
- 앱 편집기 필터는 `native-lsp-mock` 예제 선행 빌드가 필요합니다(빌드 없이 실행하면 20건이 `build the native-lsp-mock example before running this test`로 실패).
- clippy는 실행하지 않았습니다. non-host `dead_code` 경고 3건이 남아 있어 `-D warnings` 게이트에서 문제가 될 수 있습니다.
- `EDITOR_FIND_AVAILABLE`가 여전히 `native-host` 기준이라, remote-web에서 찾기 명령·팔레트 경로가 비활성입니다.

## 7. 남은 범위

- D1 안에서 남은 것: 찾기·바꾸기 위젯의 remote-web 배선(상태·키 입력·위젯 표시)과 `EDITOR_FIND_AVAILABLE`의 non-host 처리, bold/medium family 등록(B3), 브라우저 실기 6항목.
- D1 밖(이 lane의 다음 묶음): D2 untitled·view state, D3 구문 강조, D4 LSP, D5 AI 인라인.
- 기능표 `remote-editor-1`은 partial로 두고, 위 남은 항목이 닫히면 complete로 올립니다.
