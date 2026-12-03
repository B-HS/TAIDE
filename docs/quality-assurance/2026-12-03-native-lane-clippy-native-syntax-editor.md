# clippy-native lane 1/3: syntax·editor clippy 경고 정리 (syntax-editor)

> 작성일: 2026-12-03 · lane: clippy-native(worktree `TAIDE-lanes/clippy-native`, 브랜치 `lane/clippy-native`) · 대상 ID: 31-B2(배치 항목 "native clippy 편입" 가운데 syntax·editor 묶음)
> 근거: `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 7절, `docs/acknowledge/2026-12-03-native-clippy-policy.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2
> 기능 변화가 없는 수정이라 기능표 행과 대응표는 바꾸지 않았습니다(메인 지시). 게이트 script·CI 편입은 이 lane의 마지막 묶음(3/3) 몫입니다.

## 1. 기준과 명령

- 기준(메인 채택 결정 1): 설정 파일 없이 `cargo clippy --all-targets --no-deps -- -D warnings` 종료 코드 0. `#[allow]`·`#![allow]`·`#[expect]`·`clippy.toml`·`[lints]`는 쓰지 않았습니다. vendored fork는 `--no-deps`로 뺐습니다.
- 명령(crate마다 하나씩): `cargo clippy --quiet --message-format short --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/clippy-native/native/<crate>/Cargo.toml --all-targets --no-deps --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/clippy-native [--keep-going] -- -D warnings`
- `--keep-going`을 붙인 이유: cargo는 한 대상이 실패하면 나머지 검사 대상의 컴파일을 시작하지 않아, 첫 실행에서는 lib 오류에 가려 `tests/` 경고가 보이지 않았습니다. 그래서 gate-b2 7절의 "editor 약 60"은 lib 쪽만 보인 값이었고 실제 editor 경고는 90건이었습니다. 3/3 묶음에서 게이트 script에 넣을 때도 `--keep-going` 없이 한 번에 전체 수를 볼 수 없다는 점을 참고합니다.

## 2. 결과 요약

| crate | 고치기 전 | 고친 뒤 | 종료 코드 |
| --- | --- | --- | --- |
| taide-native-syntax | 7(모두 `tests/`) | 0 | 0 |
| taide-native-editor | 90(lib 52, lib test에서만 1, `tests/` 37). 고치는 중 새로 생긴 `collapsible_if` 1건도 고침 | 2(`tests/document-symbols.rs`의 lsp-types deprecated 필드, 5절) | 101 |
| taide-native-retained | 확인만 | 0 | 0 |
| taide-native-terminal | 확인만 | 0 | 0 |

- syntax 검사 실행 중 보이던 editor의 `fetch_update` deprecated 경고(의존 crate 경고)도 editor 수정으로 사라졌습니다.

## 3. lint 종류별 건수와 고친 방식

### 3.1 taide-native-syntax (7)

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `needless_borrow` | 3 | `tests/find-model.rs` 155·173·182 | `rope`가 이미 `&Rope`라 `&rope` → `rope` |
| `single_range_in_vec_init` | 1 | `tests/find-model.rs` 155 | 범위를 이름 있는 지역 변수 `scope`로 묶어 `&[scope]` |
| `useless_vec` | 1 | `tests/schema-evaluation.rs` 275 | `vec![..; N].join` → 배열 `[..; N].join` |
| `manual_strip` | 1 | `tests/language-editing.rs` 317 | `starts_with` + 슬라이스 → `strip_prefix` |
| `type_complexity` | 1 | editor `tests/fixtures/json-schema-associations-oracle.rs` 1(`tests/schema-pattern.rs`가 `include!`) | 튜플 type alias `AssociationCase`(5절 생성기 동기화 참고) |

### 3.2 taide-native-editor `src/` (53 + 고치는 중 생긴 1)

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `collapsible_if` | 17 | `cursor-commands.rs` 547, `json-schema-evaluation.rs` 752·786·1045·1046, `json-schema-scalar.rs` 250·255·431, `json-schema-service.rs` 337·479·515·525, `json-schema-string.rs` 57, `json-schema-structure.rs` 284·314, `line-commands.rs` 625, `json-folding.rs` 131(아래 `manual_pop_if` 수정 뒤 드러남) | let chain(`if let A && let B && cond`)으로 합침. 바깥 `if`에 `else`가 없는 경우만 합쳐지므로 분기 의미가 같고, 앞 조건의 부수 효과(`start.take()`, `plan.edit(..)`, `stack.pop_if(..)`)는 원래처럼 먼저 한 번 실행됩니다 |
| `int_plus_one` | 4 | `diff-moves.rs` 550·551·719·720 | `a - 1 >= b` → `a > b`(모두 `i64`, 값 범위 안에서 같은 식) |
| `too_many_arguments` | 3 | `completion-filter.rs` `match_score`(9개), `json-schema-evaluation.rs` `evaluate`(8개), `json-schema-scalar.rs` `validate_part`(8개) | 인자 묶음 struct(`MatchPosition`, `EvaluationSettings`, `Part`)를 만들고 함수 인자 자리에서 구조 분해해 본문은 그대로 둠. 호출부: `match_score` 1, `evaluate` 2, `validate_part` 3 |
| `single_range_in_vec_init` | 3 | `find.rs` 500, `html-selection.rs` 114, `indent.rs` 133 | 범위를 의미 있는 이름의 지역 변수(`whole_document`, `whole_node`, `all_lines`)로 묶은 뒤 `vec![이름]` |
| `type_complexity` | 3 | `line-commands.rs` 72·678, `snippet-session.rs` 645 | type alias: 공개 `LineCompare<'a> = dyn Fn(&str, &str) -> Ordering + 'a`(필드 타입 `Option<&'a LineCompare<'a>>`로 원래 `Option<&'a dyn Fn(..) -> Ordering>`과 같은 타입), 비공개 `ParentCursors = Vec<Vec<(usize, usize)>>`(반환과 `merge` 인자) |
| `unnecessary_sort_by` | 2 | `completion-model.rs` 258, `diff-moves.rs` 503 | `sort_by(|a, b| b.x.cmp(&a.x))` → `sort_by_key(|v| Reverse(v.x))`(둘 다 안정 정렬, 같은 순서) |
| `large_enum_variant` | 2 | `json-schema-graph.rs` 29 `Start`, 35 `Progress` | `Job`을 `pub struct Job { state: Box<JobState> }`로 바꾸고 기존 필드·비공개 메서드는 `JobState`로 옮김. 공개 메서드 `start`·`abort`·`advance`·`advance_with_access`의 시그니처와 `Start::Job(Job)`·`Progress::Waiting { job: Job, .. }` 형태는 그대로라 호출부(앱 `editor-schema-transport.rs`, syntax 검사, editor 검사)는 바뀌지 않음. variant를 `Box<Job>`으로 바꾸는 clippy 제안안은 앱 호출부 시그니처(`advance(&self, job: Job, ..)`)를 바꾸므로 고르지 않음. `Waiting`으로 돌려줄 때는 같은 Box를 그대로 넘겨 단계마다 새로 할당하지 않음 |
| `arc_with_non_send_sync` | 2 | `json-schema-service.rs` 353·430 | `Arc<Association>`·`Arc<AssociationEntry>` → `Rc`. `Association`은 `Box<dyn Pattern>`을 가져 원래도 `Send`·`Sync`가 아니었고, `Service`는 `&'a dyn PatternCompiler`(Sync 아님)를 가져 원래도 스레드를 넘을 수 없었으므로 동작·스레드 성질이 같음 |
| `manual_is_multiple_of` | 2 | `editing.rs` 1538, `semantic-tokens.rs` 165 | `x % n != 0` → `!x.is_multiple_of(n)`(Rust 1.87 안정, `rust-version = "1.95"` 안). 차이는 `n == 0`일 때 `%`가 panic하던 것이 panic하지 않는 점뿐이고, `SEMANTIC_TOKEN_FIELDS`는 상수 5, `indent_size`는 같은 파일 322행에서 `max(1)`로 쓰는 값이라 0이 오는 경로가 없음 |
| deprecated `AtomicU64::fetch_update` | 1 | `completion-model.rs` 127 | `try_update`(rustc의 deprecation 안내 "renamed to `try_update` for consistency"와 교체 제안 그대로, 같은 시그니처·같은 의미). clippy `incompatible_msrv`가 걸리지 않아 `rust-version = "1.95"` 안의 안정 API임을 확인 |
| `manual_strip` | 1 | `completion-preview.rs` 86 | `strip_prefix(..).unwrap_or_else(|| trim_start_matches(..))` |
| `len_zero` | 1 | `diff-moves.rs` 178 | `range.len() == 0` → 기존 `Span::is_empty()`(`start == end`, 같은 식) |
| `needless_range_loop` | 1 | `diff-moves.rs` 527 | `for index in 0..moves.len()` + `moves[index]` 읽기·쓰기 → `for slot in &mut moves`(본문은 `moves`를 따로 빌리지 않음) |
| `unnecessary_lazy_evaluations` | 1 | `emmet-markup-output.rs` 358 | `.and_then(|_| x)` → `.and(x)`(`x`는 부수 효과 없는 필드 참조) |
| `manual_repeat_n` | 1 | `emmet-stylesheet-parser.rs` 541 | `repeat(v).take(n)` → `repeat_n(v, n)` |
| `unnecessary_first_then_check` | 1 | `emmet-stylesheet-preparation.rs` 157 | `left.first().is_none()` → `left.is_empty()` |
| `map_or(기본값, |x| x)` → `unwrap_or` | 1 | `emmet-stylesheet-output.rs` 147 | `split_once(':').unwrap_or((body, ""))`(clippy 메시지 "expression can be simplified using `Option::unwrap_or()`") |
| `explicit_counter_loop` | 1 | `html-format.rs` 152 | `for (index, expected) in (at..).zip(pattern.chars())` |
| `redundant_pattern_matching` | 1 | `json-completion.rs` 416 | `matches!(documentation, None)` → `documentation.is_none()` |
| `manual_pop_if` | 1 | `json-folding.rs` 131 | `last().is_some_and(..)` + `pop().unwrap()` → `pop_if(..)`(Rust 1.86 안정) |
| `map_entry` | 1 | `json-schema-refs.rs` 358 | `contains_key` + `insert` → `BTreeMap::entry`. 실패 순서(중복이면 오류 기록, 아니면 `account` 후 삽입, `account`가 실패하면 삽입하지 않음)가 같음 |
| `while_let_loop` | 1 | `json-schema-refs.rs` 470 | `loop { let Some(id) = .. else { break }; .. }` → `while let Some(id) = .. { .. }`(본문의 `break`·`continue` 의미 같음) |
| `cloned_ref_to_slice_refs` | 1 | `json-schema-service.rs` 356 | `&[id.clone()]` → `std::slice::from_ref(&id)`(복제 제거) |
| `items_after_test_module` | 1 | `json-value-text.rs` 78 | 인라인 `mod tests`를 파일 끝으로 이동(내용 그대로) |
| `cmp_owned` | 1 | `line-commands.rs` 124 | `byte_slice(..).to_string() == text` → `byte_slice(..) == text`(ropey `RopeSlice: PartialEq<String>`, 문자열 비교 결과 같음) |

### 3.3 taide-native-editor `tests/` (37, 35 해결)

| lint | 건수 | 위치 | 고친 방식 |
| --- | ---: | --- | --- |
| `single_range_in_vec_init` | 21 | `tests/semantic-tokens.rs` 14, `tests/cursor-commands.rs` 3(`vec!`), `tests/find.rs` 2, `tests/completion-preview.rs` 1, `tests/inlay-hints.rs` 1 | semantic-tokens: 기대값 "토큰 하나가 이 범위"를 뜻하는 도우미 `single_token(bytes) -> [Range<usize>; 1]`(14회 사용). 나머지: 이름 있는 지역 변수(`middle_word`, `inside_first_character`, `second_line`, `indented_lines`)나 검사 안 const(`FIRST_WORD`, 2회 사용). 기대값과 입력 값은 그대로 |
| `type_complexity` | 8 | `tests/fixtures/` `link-computer-oracle.rs`, `json-validation-oracle.rs`, `json-format-oracle.rs`, `color-picker-oracle.rs`(`MODEL_CASES`), `drag-and-drop-oracle.rs`, `json-schema-graph-oracle.rs`, `emmet-extraction-oracle.rs`, `json-symbols-oracle.rs` | 표 머리의 튜플 타입을 `type <이름>Case = (..);` alias로 뺌(`&str`은 alias 안에서 `&'static str`로 명시, 원래 const의 생략 lifetime과 같음). 표 본문은 그대로 |
| `chunks_exact` 상수 크기 → `as_chunks` | 5 | `tests/diagnostics.rs` 211, `tests/completion-preview.rs` 88, `tests/completion-model.rs` 181, `tests/completion-filter.rs` 10, `tests/indent.rs` 753 | `.as_chunks::<N>().0.iter()`(Rust 1.88 안정, 남는 조각을 버리는 점이 `chunks_exact`와 같음). clippy 메시지 "using `chunks_exact` with a constant chunk size" |
| `useless_vec` | 1 | `tests/json-schema-scalar.rs` 261 | 배열 `[..; N].join` |
| deprecated 필드 | 2 | `tests/document-symbols.rs` 43 `DocumentSymbol::deprecated`, 118 `SymbolInformation::deprecated` | **미해결**(5절) |

### 3.4 생성기 동기화

표 머리를 바꾼 fixture는 생성 스크립트가 같은 머리를 쓰도록 함께 고쳤습니다. 스크립트는 다시 실행하지 않았습니다(worktree에 `node_modules`가 없고, 표 본문은 바뀌지 않음).

| fixture | 생성기 |
| --- | --- |
| `json-schema-associations-oracle.rs` | `native/taide-native-editor/tests/fixtures/json-schema-associations-oracle.mjs` |
| `json-validation-oracle.rs` | `…/fixtures/json-validation-oracle.mjs` |
| `json-format-oracle.rs` | `…/fixtures/json-format-oracle.mjs` |
| `color-picker-oracle.rs` | `…/fixtures/color-picker-oracle.mjs` |
| `json-schema-graph-oracle.rs` | `…/fixtures/json-schema-graph-oracle.mjs`(원래도 압축 머리를 쓰고 저장본은 rustfmt 형태였음, 같은 차이 유지) |
| `emmet-extraction-oracle.rs` | `…/fixtures/emmet-extraction-oracle.mjs`(생성 뒤 rustfmt 실행, 한 줄 alias가 100열 안) |
| `json-symbols-oracle.rs` | `…/fixtures/json-symbols-oracle.mjs` |
| `link-computer-oracle.rs` | `docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs` |
| `drag-and-drop-oracle.rs` | `docs/utils/2026-12-01-monaco-drag-and-drop-oracle.mjs` |

## 4. 검증

| 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-syntax/Cargo.toml --locked --offline --target-dir …/targets/clippy-native --no-fail-fast` | 통과 187, 무시 3, 실패 0(결과 줄 20개) | 통과 187, 무시 3, 실패 0(결과 줄 20개, 줄별 수 동일) |
| `cargo test --quiet --manifest-path …/native/taide-native-editor/Cargo.toml --locked --offline --target-dir …/targets/clippy-native --no-fail-fast` | 통과 491, 무시 1, 실패 0(결과 줄 91개) | 통과 491, 무시 1, 실패 0(결과 줄 91개, 줄별 수 동일) |
| syntax clippy(1절 명령) | 101, 7건 | 0 |
| editor clippy(1절 명령, `--keep-going`) | 101, 90건 | 101, 2건(`tests/document-symbols.rs` deprecated) |
| retained clippy | (gate-b2 7절: 0건) | 0 |
| terminal clippy | (gate-b2 7절: 0건) | 0 |
| `cargo fmt --manifest-path …/native/taide-native-syntax/Cargo.toml -- --check` | | 통과 |
| `cargo fmt --manifest-path …/native/taide-native-editor/Cargo.toml -- --check` | | 통과(`cargo fmt`가 바꾼 파일은 이번에 고친 파일뿐) |

- clippy는 컴파일을 포함하므로 두 crate의 `--all-targets` 컴파일도 함께 확인했습니다. editor는 위 2건 경고 말고는 경고 없이 컴파일됩니다.
- 실제 앱 경로: 기능 변화가 없는 구조·관용구 수정이라 앱 경로 도달 검사는 해당 없음. editor의 공개 API는 시그니처를 바꾸지 않았고(`LineCompare` alias 추가만), editor를 쓰는 syntax 검사(`Job`·`Start`·`Progress`·`json_schema_document` 사용)가 그대로 컴파일·통과했습니다.
- 의존 crate 컴파일: `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …/targets/clippy-native` 종료 0(앱 lib·검사·examples와 그 의존인 UI lib가 바뀐 editor로 컴파일됨). 출력의 앱 경고(`fetch_update` deprecated 5곳: `editor-schema-transport.rs` 172, `preview_svg.rs` 30·52·71, `preview_web_published.rs` 28, dead code 2, `unused_mut` 1)와 vendored fork 경고는 기존 것이고 앱 묶음(3/3) 몫입니다.
- 실행하지 않은 검사: UI·앱 테스트, remote-web Wasm check(editor 의존 crate). 공개 API가 같아 영향이 없다고 판단했지만 실행하지 않았으므로 병합 게이트의 UI·앱 단계에서 확인이 필요합니다.

## 5. 남은 범위

1. `tests/document-symbols.rs`의 deprecated 필드 2건(43행 `DocumentSymbol { deprecated: None, .. }`, 118행 `SymbolInformation { deprecated: None, .. }`).
    - 원인: lsp-types 0.97.0의 두 구조체는 `Default`나 생성자가 없고(`document_symbols.rs` 74·108행 derive는 `Debug, Eq, PartialEq, Clone, Deserialize, Serialize`), 구조체 literal은 deprecated 필드까지 모두 적어야 합니다. JSON에서 역직렬화하면 필드를 적지 않아도 되지만 editor crate에는 `serde_json`·`serde`가 직접 의존성으로 없습니다(`Cargo.toml` 11~15행). `#[allow(deprecated)]`·`#[expect]`는 정책상 쓰지 않습니다.
    - 추천안: editor `Cargo.toml`에 `[dev-dependencies] serde_json = "=1.0.151"`(lockfile에 이미 있는 lsp-types의 의존 버전)을 더하고 두 입력을 LSP 서버가 보내는 것과 같은 JSON(`deprecated` 키 없음)에서 만듭니다. Cargo.toml·Cargo.lock 변경이라 허락 항목(30 문서 P22)입니다.
    - 대안: 앱의 다른 묶음에서 `DocumentSymbols::new`가 crate 자체 입력 타입을 받게 바꾸는 안(공개 API·앱 변경이 커서 비추천).
2. 기존 `#[allow(clippy::too_many_arguments)]` 1곳(`src/json-schema-document.rs` 60행 `pub fn diagnostics`, 인자 10개). 이번 실행에서 경고로 나오지 않아 남겼습니다. 정책(기준 1)대로 없애려면 인자 묶음 struct로 바꾸고 호출부 3곳(앱 `src/editor-json-validation.rs` 332행, syntax `tests/schema-document.rs` 116·181행)을 함께 고쳐야 합니다. 앱 crate를 바꾸므로 앱 묶음(3/3)에서 함께 처리하기를 권합니다.
3. 게이트 script·CI 편입은 이 lane의 3/3 묶음 몫입니다.

## 6. 수정(lane 리뷰 반영, 2026-12-04)

- 5절 1·2·3번은 3/3 묶음에서 모두 닫혔습니다. 1번은 2026-12-04 사용자 결정 7번에 따라 editor `[dev-dependencies] serde_json`과 JSON 입력으로, 2번은 `ValidatedDocument`·`Compilers` 묶음(인자 7개, 호출부 앱 1·syntax 2)으로, 3번은 게이트 script `clippy-<crate>` 단계와 CI clippy component로 처리했습니다(`2026-12-03-native-lane-clippy-native-app-gate.md` 4.5·5절). 이 묶음의 `partial`은 이제 남은 lint 때문이 아닙니다.
- 4절 끝의 "실행하지 않은 검사"는 3/3에서 UI 검사(통과 913), 앱 lib 넓은 필터 검사(통과 1016), remote-web Wasm check로 실행했습니다. 필터 없는 앱 전체 테스트와 bun oracle 검사는 여전히 메인 병합 게이트 몫이라 31-B2 전체 상태는 병합 게이트 대기입니다(app-gate QA 9.1절).
