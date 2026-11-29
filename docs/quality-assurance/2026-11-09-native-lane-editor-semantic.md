# editor lane 묶음 semantic — editor-7 semantic token 강조

> 작성일: 2026-11-09 · lane: editor(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/editor`, 브랜치 `lane/editor`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.1절, `docs/handoff/native-completion/04-rules-and-conventions.md`

## 1. 대상 ID

| ID | 기능 | 이전 판정 | 이번 판정 |
| --- | --- | --- | --- |
| editor-7 | semantic token 강조 | missing | complete |

## 2. 원본 동작 근거

- 공급자·legend·delta·캐시: `src/shared/lib/lsp/adapters/semantic-tokens.ts` 20-247 (`decodeSemanticTokensData` 20-32, `reencodeSemanticTokens` 46-70, `applySemanticTokensDeltaEdits` 85-86, `buildSemanticTokensLegendMapping` 108-122, `registerSemanticTokens` 184-247: legend는 정적 capability, null·취소는 빈 토큰, 오류는 throw).
- 서버 type 대응표: `src/shared/lib/theme-convert/semantic-token-map.ts` 32-96, 정확 일치 조회 122-123(`constructor` 같은 prototype 이름은 버림).
- initialize: `src/shared/lib/lsp/initialize-params.ts` 86(`workspace.semanticTokens.refreshSupport`), 130-139(`textDocument.semanticTokens`), type·modifier 목록 `src/shared/lib/lsp/protocol.ts` 218-256.
- 설정: `src/widgets/editor-pane/use-lsp-session.ts` 47·175(`editorSemanticHighlighting ?? true`), 끄면 빈 토큰(`semantic-tokens.ts` 208-211), 켜면 refresh.
- 일정: `node_modules/monaco-editor/esm/vs/editor/contrib/semanticTokens/browser/documentSemanticTokens.js` 119-266. 최소 지연 300ms(119), 생성·언어 변경 0ms(156·163), 내용·부착 변경은 예약이 없을 때만 지연 예약(134-143), 테마 변경은 토큰을 지운 뒤 지연 예약(158-162), refresh는 진행 중이면 응답 뒤 재예약 아니면 0ms(169-179), 진행 중 요청 1개(196-200), 편집기에 붙은 모델만(209), 응답 사이 변경이 있으면 지연 재예약(245-266).
- 여러 공급자: `.../semanticTokens/common/getSemanticTokens.js` 35-68(순서상 첫 결과, 앞 공급자 오류는 전체 실패).
- 버리는 토큰: `node_modules/monaco-editor/esm/vs/editor/common/services/semanticTokensProviderStyling.js` 145-180(길이 0 이하, 같은 줄 앞에 남긴 토큰 끝보다 앞에서 시작).
- 글꼴·색: `.../standalone/browser/standaloneThemeService.js` 149-161, `semanticTokensProviderStyling.js` 52-70.
- 편집 중 이동: `node_modules/monaco-editor/esm/vs/editor/common/tokens/sparseMultilineTokens.js` 285-507.

### 2.1 사양 정정(11 문서 3.1 (b)의 정정을 실제 코드로 다시 확인)

1. 전경색과 글꼴 네 속성(italic·bold·underline·strikethrough)은 항상 TextMate 값을 덮습니다(`standaloneThemeService.js` 155-161이 네 값을 모두 boolean으로 돌려주고 `semanticTokensProviderStyling.js` 54-73이 `undefined`가 아닌 값마다 `SEMANTIC_USE_*`를 켬). `SPEC` 2.2의 "fontStyle 없으면 TextMate 글꼴 유지"는 설치본과 다릅니다.
2. 테마 변경은 즉시 재요청이 아니라 토큰을 지운 뒤 지연 예약입니다(`documentSemanticTokens.js` 158-162).

## 3. 구현

| 층 | 파일 | 내용 |
| --- | --- | --- |
| SDK(공용 `crates/taide-lsp`) | `src/native.rs` `semantic_token_options`, `src/native/session.rs` `SessionSnapshot.document_semantic_token_options` | 정적 `semanticTokensProvider`(registration 형태 포함)와 동적 등록 옵션을 문서별로 공개. 동적 entry의 method가 base 이름이라 `"textDocument/semanticTokens"`로 조회합니다. 앱 helper literal 2곳(`lsp-status.rs`, `lsp-recovery.rs`)에 필드 추가 |
| ED | `native/taide-native-editor/src/semantic-tokens.rs`(새 파일) | `Target` 21개(테마 표적과 같은 순서), `target()`(대응표 `match`), `apply_delta`(역순, 범위 밖은 `InvalidEdit`), `decode`(UTF-16→byte, 대응 없는 type·길이 0·겹침 버림, 줄 끝 자름, `Limits`), `Layer`(`apply`/`tracking`: sparseMultilineTokens 경우 분류의 byte 이식, 끝에 단어 문자 1개 입력은 늘림, 시작에 단어 문자 1개 입력은 그대로), `Overlay`(층+스타일 표+세대, 세대 비교 `PartialEq`) |
| SYN | `src/token-theme.rs` `semantic_style_table` | `taideSemantic.<표적>`을 Monaco trie로 매칭해 전경색과 네 글꼴 비트를 채움 |
| UI | `editor-row-text.rs` `restyle`, `editor-geometry.rs` `RowLayout.semantic`, `editor_surface.rs` `EditorDisplayOptions.semantic`·추적, `editor-minimap.rs` | TextMate 강조 직후·괄호 색과 장식 앞에 적용. 표시 직전 `store.changes_since`로 편집을 따라감(revision 불일치·저널 뒤처짐이면 미사용). 고정 줄은 `..*frame.rows`로 함께 받음. 미니맵은 semantic 전경색을 우선하고 `ImageKey`에 (층 세대, revision, 스타일 세대)를 넣음 |
| APP LSP | `lsp.rs`, `lsp-editor-semantic-tokens.rs`(새 파일) | initialize 두 capability, `workspace/semanticTokens/refresh` 승인→`Reply::SemanticTokensRefresh`, `Command::SemanticTokens` worker(세션 order 내림차순, 문서 key·revision·언어 일치, 이전 resultId가 같은 공급자이고 delta 광고 시 `full/delta`, 아니면 `full`, 세대 변경·취소 시 결과 버림) |
| APP 상태 | `editor-semantic-tokens.rs`(새 파일), `domains/editor.rs` `State`·`tick_editor_semantic_tokens`·`poll_lsp`·`show_document`, `application.rs` `editor_state`, `editor-syntax.rs` `semantic_styles` | 문서별 Entry(공급자 집합, 층, resultId+서버 data 캐시, 진행 중 요청, refresh 표시, 예약). 대상은 그 프레임에 `show_document`가 그린 File·Normal 문서(peek 문서 포함). 설정 끔·종료(`closing`·`is_exit_ready`·`is_shutting_down`)는 모든 Entry 제거(진행 요청 취소). 테마 스타일 세대가 바뀌면 층·캐시를 지우고 300ms 뒤 재요청 |
| mock | `experiments/lsp-coordinator-spike/src/bin/mock-server.rs` | `--native-semantic-tokens`(full+delta+resultId), `-null`, `-error`, `-refresh`(첫 응답 뒤 refresh 송신), `-unsupported`, `-full-only`. initialize에서 두 capability 수신 확인. 단어 `main`→function, `value`→variable, `Self`→constructor(앱 대응표에 없음) |

공용 파일 추가(seams 1.4, 자기 블록 끝에 추가만): `application.rs`(`editor_state` 필드·생성자·`AppSurfaces` 필드), `lib.rs`(모듈 1줄), `domains/editor.rs`(`State` 정의 — 11 문서 2.2절 8번 절차, 파일 끝 `[A]` 검사 선언).

범위 밖 최소 수정(사유): `native/taide-native-app/tests/lsp.rs`의 `Reply` 전체 match에 새 변형 2개 추가(컴파일 유지), `lsp-document-symbols-tests.rs` fixture 허용 모드 목록에 semantic 모드 5개 추가(기존 fixture 재사용), mock의 `has_valid_root` 목록과 client 응답 수신 조건에 semantic 모드 추가(실제 rootUri를 보내는 앱 initialize 수용, refresh 승인 수신).

## 4. 원본과 다르게 둔 점(근거)

1. 지연: 원본 적응형 300~2000ms(요청 시간 측정) 대신 최소값 300ms 고정(11 문서 3.1 (d)5-2).
2. 진행 중 예약: 원본처럼 진행 중에 만기된 예약은 버리고, 응답 뒤 그 사이 변경·refresh가 있으면 300ms 재예약. refresh는 진행 중이 아니면 즉시.
3. 응답 목록이 비는 경우(세대 변경·세션 정지로 worker가 모든 공급자를 버림): 원본은 공급자가 없을 때만 지우므로 기존 층을 유지하고 재예약. 공급자 집합 자체가 비면 만기 시 층을 지움(원본 201-207).
4. delta 범위 밖 edit: JS `toSpliced`는 잘라 적용하지만 native는 `InvalidEdit`로 캐시를 지우고 다음 요청을 full로 보냄(원본 결함 성격, 재현하지 않음).
5. 토큰 수 상한 `MAX` 1,000,000(원본 없음, JSON 서비스 `Limits` 선례). 초과 시 기존 층 유지.
6. 편집 추적의 "단어 문자 1개" 판정은 한 번에 따라가는 변경 묶음 중 마지막 change set만 실제 글자를 봅니다(앞선 set은 늘리지 않음). 한 프레임에 여러 편집이 몰린 경우에만 차이가 납니다.
7. 서로게이트 중간을 가리키는 위치: 시작은 그 글자 시작, 끝은 그 글자 끝으로 맞춤.
8. legend: 원본은 정적 capability만, native는 정적이 있으면 정적(첫 옵션), 없으면 동적 등록 옵션을 씀.

## 5. 검증(실제 명령과 결과)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/editor`를 붙였습니다.

| 구분 | 명령 | 결과 |
| --- | --- | --- |
| `[C]` SDK | `cargo test --manifest-path <ROOT>/Cargo.toml -p taide-lsp --no-fail-fast` | 92 passed(새 검사 `semantic_token_옵션은_정적_registration형과_동적_등록의_legend와_delta를_문서별로_공급한다` 포함). fmt 정리 뒤 `--lib -- semantic_token` 2 passed |
| 루트 workspace | `cargo check --manifest-path <ROOT>/Cargo.toml --workspace` | 통과(Tauri 앱 포함) |
| `[C]` ED | `cargo test --manifest-path native/taide-native-editor/Cargo.toml --test semantic-tokens --test decoration --test change-journal` | 3개 바이너리 모두 통과, semantic-tokens 12 passed |
| ED wasm | `cargo check --manifest-path native/taide-native-editor/Cargo.toml --lib --target wasm32-unknown-unknown` | 통과 |
| `[C]` SYN | `cargo test --manifest-path native/taide-native-syntax/Cargo.toml --lib -- semantic_style_table` | 1 passed |
| `[U]` UI | `cargo check --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 통과(기존 `tests/workbench.rs` unused_mut 경고만) |
| `[U]` UI | `cargo test ... --features native-host,inspection --test editor-display --test editor-minimap` | 45 passed, 18 passed(새 검사 `semantic_강조는_글자색과_글꼴을_덮고_괄호색은_그_위에_오며_편집을_따라간다`, `semantic_층은_축소문자_전경색을_덮고_층이_바뀔_때만_텍스처를_다시_올린다`) |
| `[U]` 회귀 | `cargo test ... --test editor-sticky-scroll`, `--test editor_surface` | 18 passed, 87 passed |
| mock | `cargo build --manifest-path native/taide-native-app/Cargo.toml --example native-lsp-mock` | 통과 |
| `[L]`·`[A]` | `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- semantic --test-threads=2` | 6 passed: `[L]` 3(`실제_child는_첫_요청을_full로_다음_요청을_resultid_delta로_보내고_미광고면_full만_보낸다`, `실제_child의_null은_색을_비우고_오류는_기존_층을_지키며_끄면_진행_요청을_취소한다`, `실제_child의_refresh_요청은_승인되고_그_공급자의_문서를_즉시_다시_요청한다`), `[A]` 3(`실제_app_semantic_응답은_본문_글자색을_바꾸고_입력을_따라가며_설정을_끄면_textmate로_돌아간다`, `실제_app_peek_미리보기는_같은_문서의_semantic_색을_본문과_함께_쓴다`, `실제_app_테마가_바뀌면_semantic_색을_지운_뒤_새_테마_색으로_다시_요청한다`) |
| 회귀 | `cargo test ... --lib -- code_lens --test-threads=2` | 8 passed(refresh 분기 공유) |
| 앱 전체 컴파일 | `cargo check --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(기존 경고만: `is_applying`, `zen.rs` unused_mut, `fixture_with_emmet_peek`, vendor wry) |
| 동결 미러 | `cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib`, `--tests --features inspection` | 둘 다 통과(동결 crate 기존 dead_code 경고만) |
| 형식 | `cargo fmt --manifest-path <crate>/Cargo.toml -- --check` | taide-lsp·ED·SYN·APP 통과. UI는 이번 변경이 아닌 기존 `src/diff-view.rs` 156줄·`tests/diff-view.rs` 654·679줄 차이만 남음(git-diff lane 영역, 손대지 않음) |

`[A]` 단언 근거: 실제 `NativeApplication`을 kittest 프레임으로 돌려 `FullOutput.shapes`의 글자 section 색을 `editor_syntax.semantic_styles()` 표 색과 비교합니다. 주석 안 `value`는 TextMate로는 주석 색이고 semantic으로는 variable 색이라 "variable 색 `value` section 2개"가 semantic 적용의 판별 기준입니다. 입력 프레임(새 응답 전)에서도 2개, 설정 끔 프레임에서 2개 미만과 요청 없음, 다시 켜면 즉시 재요청, peek 미리보기가 같은 문서를 보이면 4개, 테마 변경 시 층이 지워졌다가 새 색으로 돌아옴을 확인합니다. 실제 경로: `main.rs` → `NativeApplication` → `frame_ui` → `reconcile_editor_features` → `tick_editor_semantic_tokens` → `LspBridge::semantic_tokens` → `poll_lsp` → `State::accept` → `show_document` overlay → `RowLayout::row`.

## 6. 남은 범위·테스트 부채

1. (7절에서 해소) 다른 문서를 보이는 peek(교차 파일 정의)의 semantic 색은 자동 검사가 없었습니다. 남은 위험: peek 문서가 첫 프레임에 `attach`된 뒤 첫 응답까지 TextMate 색(원본도 첫 응답 전에는 TextMate 색).
2. 실제 서버(rust-analyzer 등) 색 확인은 실기 항목이며 complete 조건이 아닙니다.
3. (정정) settings-28 비고의 semantic 문장은 unicode-links-actions 묶음에서 이미 고쳐졌습니다(기능표 settings-28 비고 "semantic 소비자는 editor-7 complete …"). 메인 요청은 필요 없습니다.
4. 진행 중 semantic 요청이 종료 때 취소되는 것 자체는 `[L]`(`실제_child의_null은_색을_비우고_오류는_기존_층을_지키며_끄면_진행_요청을_취소한다`)로만 확인합니다. `[A]`는 (e) 5-(6) 문구대로 종료 뒤 요청 없음과 활성 작업 0을 확인합니다(7절). 응답을 붙잡는 mock 모드로 "진행 중 요청 + 종료"를 `[A]`로 재현하는 것은 테스트 부채입니다(재현: semantic 응답을 보류하는 mock 모드 추가 → 요청 중 `on_exit` → 요청 취소 단언, 실행 시점: 종료 경로를 바꿀 때).

5. 성능(리뷰 비차단 지적, 기록만): `RowText::restyle`은 semantic 토큰마다 `split_section`(선형 탐색 + `Vec::insert`)과 section 전체 탐색을 하므로, Normal 등급 안의 아주 긴 한 줄에 토큰이 수만 개면 프레임마다 제곱 비용이 됩니다. 재현: 1.5MiB 한 줄 Rust 파일 + 토큰 3만 개 응답 → 프레임 시간 측정. 해결 후보: 행 범위의 span을 한 번에 병합하는 restyle. 실행 시점: 메인 병합 뒤 성능 게이트.

## 7. 수정(리뷰 반영, 2026-11-10)

- 리뷰 지적(과대 판정, 경미): 11 문서 3.1 (e) 5 `[A]` (4) "peek와 본문이 같은 색"이 같은 문서 peek로만 확인됐고, (6) 종료 항목은 `[A]`가 없었습니다. 맞는 지적이라 근거를 보강했습니다.
- mock: `experiments/lsp-coordinator-spike/src/bin/mock-server.rs`에 `--native-semantic-tokens-cross-file` 모드를 추가했습니다(semantic `normal` + 위치 `cross-file`: 정의가 `peek.rs` 1:4~1:10을 가리킴). 다른 모드 동작은 그대로입니다.
- 새 `[A]` `실제_app_다른_파일_peek_미리보기도_그_파일의_semantic_색을_본문과_같은_규칙으로_쓴다`(`APP/application-semantic-tokens-tests.rs`): 프로젝트의 `peek.rs`를 `fn peek() {}\n    // value\n`로 쓰고, 본문 `value`에서 실제 팔레트 `peekDefinition`을 실행합니다. 미리보기 문서가 본문과 다른 문서이고 그 문서의 semantic 층(토큰 1개)이 생길 때까지 기다린 뒤, 화면 글자 section 중 variable 색 `value`가 3개(본문 2 + 다른 파일 미리보기의 주석 안 1; TextMate로는 주석 색)임을 확인합니다. 이어서 `on_exit` 뒤 본문 문서 요청 없음과 `services.tasks.tracked_count() == 0`을 확인합니다. 경로: `show_document` → `editor_locations.prepare_preview`(다른 파일 모델) → `editor_state.semantic.attach(preview, project)` → `tick_editor_semantic_tokens`(미리보기 문서도 LSP 동기 문서라 `ready_semantic_token_providers`에 잡힘) → `preview_presentation.options.semantic`.
- 제품 코드 변경 없음(다른 파일 peek도 이미 원본처럼 동작했고 검사만 없었습니다).

| 명령 | 결과 |
| --- | --- |
| `cargo build --quiet --manifest-path …/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir …/targets/editor` | 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/editor -- --test-threads=2 실제_app_다른_파일_peek` | 1 통과(on_exit 단언 추가 전) |
| `… --lib -- --test-threads=2 unicode_links_tests semantic selection_highlight editor_links editor_unicode_highlight` | 25 통과(on_exit 단언 포함, `[L]` semantic 3건 포함) |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | 통과(새 검사 파일을 `cargo fmt`로 정리한 뒤). mock 파일은 app crate 형식 기준 통과, 실험 crate 자체 `cargo fmt --check`의 차이(`serde_json` import 순서·긴 index 줄·`tests/native-session.rs`)는 이번 변경 밖의 기존 상태 |
