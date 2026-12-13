# rw-editor D3 구문 강조

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D3 행·7.2절 D3 행·D6 결정. 기준 커밋 `331e9243`(D2) 뒤 작업.

## 1. 구현

### 1.1 의존과 lock

- `native/taide-remote-web/Cargo.toml`의 `[dependencies]`에 `taide-native-syntax = { path = "../taide-native-syntax" }`를 비 optional로 추가했습니다. D6(remote-web이 syntax를 직접 의존) 결정을 따릅니다. 새 외부 crate를 추가하지 않았고 버전도 바꾸지 않았습니다.
- 7.2절 절차대로 `--locked` 없이 `--offline`으로 remote-web wasm check와 browser-probe wasm check를 각각 한 번 실행해 두 lock을 갱신했습니다. 이어 `git diff -- '*Cargo.lock'`으로 두 lock만 바뀐 것을 확인했습니다.
- 두 lock diff(각 55줄 추가)는 7.2절 D3 행 범위와 같습니다: `taide-native-syntax` path 항목과 그 의존, `ferriki-textmate 0.12.0`, `ferroni 1.8.1`, `regress 0.12.0`(utf16), 그리고 `aho-corasick 1.1.5`·`memchr`·`smallvec`·기존 `bitflags 2.13.2`입니다. 기존 `[[package]]`의 버전·checksum 변경이나 표 밖 lock 변경은 없습니다.
- `--locked` 재검사(w remote-web wasm, probe wasm)가 통과했습니다.

### 1.2 토큰 생성(`src/remote-domains/editor.rs`)

- `HighlightedDocument`를 추가했습니다. `HighlightedDocument::build(document, theme)`가 다음 순서로 토큰과 스타일을 만듭니다.
  1. `is_too_large_for_tokenization`(20M UTF-16·300k줄)을 넘으면 `None`.
  2. `bundled_grammar_set(&[language_id])`로 해당 언어의 번들 문법을 읽습니다.
  3. `TokenTheme::from_resolved(theme)`로 데스크톱과 같은 Monaco 토큰 테마를 만듭니다.
  4. `TextmateTokenizer::new(&grammars, token_theme.settings(), TokenizerLimits::default())`.
  5. `token_theme.style_table(&tokenizer)`로 `TokenStyleTable`을 만들고, 문서 줄을 `line_content_range`로 잘라 `try_tokenize_line`으로 줄 단위 토큰화한 뒤 `DocumentTokens::accept`에 넣습니다.
- `frame()`은 `EditorTokens { revision, lines, styles }`를 돌려줍니다. `matches(document, theme)`는 문서 ID·revision·language·theme가 모두 같을 때만 캐시를 재사용합니다.
- 데스크톱 앱 `editor-syntax.rs`의 `TokenTheme::from_resolved`·`style_table`·`try_tokenize_line` 경로와 같은 타입·같은 테마 규칙을 씁니다. 색은 `TokenTheme`이 테마의 `tokenColors`/`syntax`를 Monaco 규칙으로 정규화한 결과입니다.

### 1.3 UI 표시 경로

- `native/taide-native-ui/src/editor_surface.rs`에 `NativeEditor::show_tokenized_with_save(ui, store, view, request_focus, presentation, tokens)`를 추가했습니다. 기존 `show_presented_with_save`와 같은 Cmd+S keymap/`save_requested`를 유지하면서 `show_tokenized`로 토큰을 넘깁니다. 기존 호출부 동작은 바뀌지 않습니다.
- `native/taide-remote-web/src/files.rs`의 `FileSurface`에 `tokens: Option<&HighlightedDocument>`를 더하고, `FileViews::show`가 토큰이 있으면 `show_tokenized_with_save`, 없으면 `show_presented_with_save`를 씁니다. 테스트의 `FileSurface` literal과 `show` 호출은 `tokens: None`/`None` 인자를 더하는 기계적 수정만 했습니다.
- `native/taide-remote-web/src/browser-editor.rs`에 탭별 `token_cache`(문서·revision·language·theme 키)를 두었습니다. 파일 탭을 그릴 때 `ensure_tokens`가 문서 스냅샷과 테마로 `HighlightedDocument`를 만들고, `FileSurface.tokens`로 넘깁니다. `unbind_file`은 캐시와 view state 기록을 지웁니다.
  - 정정(2026-12-13, rw-fix-editor core, editor-core-7·8·9): 3b5fdeef까지 `unbind_file`은 제품 경로에서 호출되지 않았고(닫은 탭의 문서·view·토큰 캐시가 남음), 편집한 프레임은 토큰 revision이 맞지 않아 기본색으로 그렸으며 키 입력마다 문법 컴파일과 전체 토큰화를 다시 했습니다. 지금은 poll의 `reconcile_closed_tabs`가 닫힌 탭에 `unbind_file`을 부르고, `HighlightedDocument::follow`가 토크나이저를 재사용해 바뀐 줄만 다시 토큰화하며 파일 탭 토큰 closure가 입력 처리 뒤 따라잡습니다. 검사: `tests/syntax-d3.rs` `편집한_프레임의_토큰은_같은_프레임에서_새_revision을_따라간다`, `편집_추적은_토크나이저를_다시_만들지_않고_바뀐_줄만_다시_토큰화한다`, `tests/untitled-d2.rs` `닫힌_탭의_파일과_untitled_바인딩을_찾아_문서를_놓는다`. QA `2026-12-13-native-lane-rw-fix-editor-core.md`.
- 이번 묶음은 파일 탭만 구문 강조합니다. untitled는 원본처럼 plaintext이고, 앱 파일 탭은 기존 표시 경로 그대로입니다.

## 2. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection --no-fail-fast` | **67 통과**(D2 65 + syntax 2), 실패 0 |
| UI `cargo test --features native-host,inspection` | lib **389 통과** + 통합 테스트 전부 통과, 실패 0. `snippet-parser` 10·`snippet-session` 5는 node_modules 부재로 제외 |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry --locked` | exit 0 |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0 |
| `cargo fmt -- --check` (UI·remote-web) | exit 0 |
| 7.2절 lock 절차 | remote-web·probe lock 갱신 뒤 `git diff`로 두 lock만 확인, `--locked` check 통과 |
| 앱 검사 | 앱 crate를 바꾸지 않아 생략(D2에서 앱 편집기 필터 494 통과) |

새 검사 `tests/syntax-d3.rs` 2건:
- `syntax_highlighter는_데스크톱_테마의_키워드_색으로_토큰을_만든다`: Rust `fn main() {}`을 토큰화해 `TokenStyle.foreground`가 테마의 keyword `#569cd6`인 스타일이 있는지 확인합니다.
- `syntax_highlighter는_모르는_언어를_토큰화하지_않는다`: 알 수 없는 language_id는 `None`입니다.

## 3. 원본 근거

| 동작 | 근거 |
| --- | --- |
| Monaco 토큰 색·스타일 규칙 | `src/widgets/editor-pane/editor-pane.tsx`의 Monaco 편집기와 `src/shared/lib/monaco/theme.ts`(editor-6), 데스크톱 `native/taide-native-app/src/editor-syntax.rs`의 `TokenTheme::from_resolved`·`style_table` |
| 토큰화 경로 | `native/taide-native-syntax/src/token-worker.rs`의 `TextmateTokenizer`·`try_tokenize_line`·`TokenTheme::style_table`, `document-tokens.rs`의 `DocumentTokens` |
| D3 결정·lock 범위 | 사양 6.1절 D3 행, 7.2절 D3 행, 8절 D6(직접 의존) |
| 원격 편집기 표시 경로 | 사양 1.6절 editor 행, D1의 `NativeEditor`·`EditorPresentation` 경로 |

## 4. 원본과 다르게 둔 점

- **동기 전체 문서 토큰화**: 데스크톱은 `TokenPipeline`/worker로 보이는 줄과 준비 구간을 비동기로 토큰화하고 편집 추적(`DocumentTokens::apply`)으로 부분 갱신합니다. remote-web은 탭을 그릴 때 문서 전체를 동기로 토큰화하고 revision·테마가 바뀌면 캐시를 통째로 다시 만듭니다. 큰 문서에서 첫 프레임이 느릴 수 있습니다. `is_too_large_for_tokenization` 초과 문서는 강조하지 않습니다.
- **플러그인 문법 미지원**: 데스크톱은 `TextmateTokenizer::with_plugin_grammars`로 플러그인 문법을 넣습니다. remote-web은 `TextmateTokenizer::new`와 번들 문법만 씁니다. 원격에서 플러그인 문법 파일을 읽는 경로가 아직 없습니다.
- **파일 탭만 강조**: 앱 파일 탭(설정 JSON 등)과 untitled는 이번 경로에 토큰을 넘기지 않습니다. untitled는 원본도 plaintext입니다.
- **semantic token 없음**: D4(LSP) 전이라 semantic token 오버레이는 없습니다. 구문 토큰만 적용됩니다.
- **토큰 캐시**: 문서·revision·language·theme가 같을 때만 재사용합니다. 탭을 닫으면 `unbind_file`에서 지우지만, 보조 창/다른 pane의 같은 문서는 탭별 캐시를 따로 가집니다.
  - 정정(2026-12-13): "탭을 닫으면 `unbind_file`에서 지운다"는 3b5fdeef에서 사실이 아니었습니다(호출 없음). 지금은 닫힌 탭 정리가 부르고, 캐시는 같은 문서·언어·테마면 revision이 바뀌어도 `follow`로 이어 씁니다.
- **테스트 기대값**: D2에서 정정한 Monaco 1-based column 규칙과 같은 원칙을 따릅니다. 새 D3 테스트는 테마 tokenColors의 실제 결과를 단언합니다.

## 5. 브라우저 실기 항목

자동 검사는 토큰 생성과 wasm 컴파일까지만 확인했습니다. 아래는 "미확인(실기)"입니다.

1. 원격 파일 탭에서 Rust/JSON/CSS/HTML/TS 등 번들 언어의 키워드·문자열·주석·숫자 색이 데스크톱과 같은지(테마별).
2. 밝은·어두운 테마를 바꿨을 때 다음 프레임에 토큰 색이 갱신되는지.
3. 큰 파일(수천 줄)에서 첫 표시와 스크롤 시 체감 지연, 토큰화 한계 초과 파일이 강조 없이 열리는지.
4. 알 수 없는 언어·plaintext 파일이 오류 없이 기본 색으로 표시되는지.
5. 한국어 IME 입력 중 토큰 경계가 깨지지 않는지.
6. 브라우저 실기에서 wasm이 `ferroni`/`regress` 토큰화를 예외 없이 실행하는지(CSP·WebAssembly 컴파일 포함).

## 6. 테스트 부채·남은 작업

- remote-web의 실제 `show_file` 경로에서 토큰이 `EditorTokens`로 전달되는지 프레임 단위로 확인하는 검사가 없습니다. 현재 근거는 `HighlightedDocument` 단위 검사와 wasm 컴파일입니다.
- 토큰 캐시 무효화(테마 변경·문서 revision·탭 재바인딩)와 `unbind_file` 정리 검사가 없습니다.
- 플러그인 문법·semantic token은 D4/후속 범위입니다.
- 큰 문서 성능과 동기 토큰화의 프레임 비용은 자동 검사로 측정하지 않았습니다.
- clippy는 실행하지 않았습니다. `taide-native-syntax`의 wasm 빌드는 확인했지만 실제 브라우저 런타임은 실기 항목입니다.
- lock diff는 위 7.2 범위와 일치하지만, 다른 lane과 동시에 lock을 바꾸지 않는 운영 규칙(6.3절)은 메인이 조정합니다.
