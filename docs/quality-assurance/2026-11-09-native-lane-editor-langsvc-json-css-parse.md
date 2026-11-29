# editor-langsvc lane 1/4 — json-css-parse (editor-57)

> 작성일: 2026-11-09 · lane `editor-langsvc`(worktree `TAIDE-lanes/editor-langsvc`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.7절 J1·J3·C1·C2·C3, `docs/quality-assurance/2026-11-02-native-lane-editor-json-services.md`·`…-css-services.md`

## 대상 ID

editor-57 Monaco 내장 언어 서비스 중 이번 묶음 하위: J1(JSON hover 앱 소비), J3(JSON 보강·oracle), C1(CSS 파서), C2(CSS 문서 심볼), C3(CSS 선택 확장).

## J1 JSON hover 앱 소비

### 원본 근거

- `MON/languages/features/json/jsonMode.js`가 json 언어에 HoverAdapter를 등록하고, 어댑터(`MON/languages/features/common/lspLanguageFeatures.js` 251-299)는 `doHover` 결과의 `contents`를 markdown 문자열 배열로, `range`를 그대로 넘깁니다. `jsonWorker.js` 48-55 `doHover`.
- 외부 LSP와의 공존: 원본 Monaco hover는 등록된 모든 공급자 결과를 합칩니다(11 문서 3.7 (b), 사양 2.8). 내장 JSON은 외부 세션이 있어도 정지하지 않습니다.
- readonly: Monaco hover 기여에는 writable 전제 조건이 없어 readonly 편집기에서도 hover가 동작합니다. 반면 `editor.action.triggerSuggest`는 `EditorContextKeys.writable`이 전제입니다(`MON/editor/contrib/suggest/browser/suggestController.js` 658줄). 11 문서 J3의 "readonly에서 완성은 되고"는 원본과 다르므로 원본(완성 거절)을 따랐습니다.

### 구현

- `native/taide-native-app/src/editor-documentation-json.rs`(신규): JSON 내장 hover worker(`native-json-hover`). `json_hover::hover`를 진단·완성과 같은 schema 환경(`editor_json_validation::{SCHEMA_LIMITS, contributions, resource_uri}`, `JsonSchemaPatternCompiler`·`JsonSchemaValidationPatternCompiler`)으로 돌리고 결과를 `HoverPart { range, contents: [Markdown] }`로 바꿉니다. 대상 판정과 공급자 identity는 JSON 완성의 `applies`·`provider()`를 재사용합니다(`editor-completion.rs`의 `mod json`을 `pub(crate)`로 올림).
- `editor-documentation.rs`:
  - `providers(lsp, project, snapshot, kind)`: LSP 공급자 집합 ∪ {JSON 내장(hover이고 json·Normal·AppFile/Virtual 아님)}. `Provider::available`·`version`·`request`, `domains/editor.rs`의 응답 반영(`Reply::Documentation`)·`reconcile`이 모두 이 집합을 씁니다.
  - `Entry.builtin`(대기 결과), `supply_builtin`(LSP가 없으면 LSP 쪽은 즉시 완료, 내장 worker 시작), `poll_builtin`(결과를 ordinal `usize::MAX`로 넣어 LSP 그룹 뒤에 둠, 교체·stale 결과 폐기), `pending`은 LSP 미완료 ∨ 내장 대기.
  - `Provider.builtin: Option<(&TaskSupervisor, egui::Context)>`: 본문(`domains/editor.rs`)과 peek(`editor-locations.rs`, 완성 consumer의 services에서 얻음) 두 생성 지점에 추가. LSP 공급자가 없으면 `lsp.documentation`을 보내지 않습니다.
  - `prepare_hover`로 LSP·내장 공통 변환을 묶었습니다.
- `domains/editor.rs`: frame tick에서 `poll_builtin` 후 repaint(완성 `poll_supply` 옆).

### 범위 밖 최소 수정(사유)

- `domains/editor.rs`(editor lane 공용): 문서 공급자 집합 계산 2곳과 poll 1줄, 본문 Provider 생성 1필드. J1 공급 경로가 이 파일의 응답 반영·reconcile을 지나므로 불가피합니다.
- `editor-locations.rs`: peek Provider 생성 1필드(완성 consumer가 있을 때 그 services의 TaskSupervisor와 egui Context를 씀. 없으면 내장 hover는 결과 없음으로 끝남).
- `editor-completion.rs`: `mod json` 가시성만 `pub(crate)`.

### 원본과 다르게 둔 점(근거)

- 없음. 11 문서 J3의 "readonly에서 완성은 되고"는 원본과 달라 따르지 않았습니다(위 원본 근거: `triggerSuggest` writable 전제). native는 원본처럼 readonly 완성을 거절하고 hover는 허용합니다.

## J3 JSON 보강

### 구현·근거

- oracle `native/taide-native-editor/tests/fixtures/json-services-oracle.mjs` → `json-services-oracle.rs`. Monaco가 번들한 `vscode-json-languageservice`(`getLanguageService({ clientCapabilities: LATEST })`, `configure({ validate: true, schemas: [{ uri, schema }] })`)의 `doComplete`·`doHover`를 직접 실행합니다. 사례: 최상위 속성, tuple `items` 0·1번 값, `defaultSnippets`의 `body`(배열·객체 깊이)와 `bodyText`, `propertyNames` enum의 `enumDescriptions`·`markdownEnumDescriptions`, `patternProperties`(일치·불일치), `markdownEnumDescriptions` 값, 배열의 배열 기본값(`New array`). hover: patternProperties 키·값, tuple 값(원본은 hover 없음), markdown 설명+enum, propertyNames 키(원본 hover 없음), 중첩 배열.
- crate 검사 `json_완성과_hover는_원본_language_service의_tuple_패턴속성_기본스니펫_속성이름_결과와_같다`(`tests/json-services.rs`): 완성 11사례(라벨·종류·삽입문·filter·sort·문서·detail·명령·범위·isIncomplete)와 hover 8사례가 원본과 모두 일치했습니다. 정규식은 테스트용 `^접두사` 패턴 compiler로 대체했습니다(앱은 `JsonSchemaValidationPatternCompiler`).
- 실제 App: untitled JSON 탭의 완성(`readOnly` 제안, 이미 있는 `title` 제외)과 hover, 파일 JSON의 readonly hover 허용·완성 거절, Large 등급 공급자 제외.

## C1 CSS/SCSS 파서

### 원본 근거

`MEXT/vscode-css-languageservice/lib/esm/parser/cssParser.js`(1-1794), `scssParser.js`(1-809), `cssNodes.js`(Node·Nodelist·클래스별 setter의 index와 필드), `cssErrors.js`·`scssErrors.js`, `languageFacts/builtinData.js` `pageBoxDirectives`.

### 구현

- `native/taide-native-editor/src/css-nodes.rs`: `NodeType`(원본 번호 순서), `Class`(Plain·Nodelist·Medialist — `instanceof` 대응), `Field`(setter가 기록하는 필드), `ParseError`(id·메시지), `Node`(offset/length는 원본의 `-1`을 그대로 쓰는 `isize`, children 순서·필드·issue·`isCustomProperty`·referenceTypes 비트·colon/semicolon 위치), `Stylesheet::find_child_at_offset`·`is_erroneous`.
- `native/taide-native-editor/src/css-parser.rs`: CSS와 SCSS 파서를 한 구조체로 이식하고 SCSS override는 dialect 분기, `super` 호출은 CSS 함수로 옮겼습니다. `.bind(this)` 선언 파서는 `Body` 열거형, 토큰 identity(`lastErrorToken`)는 scan마다 증가하는 serial, `mark/restore`·`try`·`resync`·`finish`(Nodelist 제외)·`adoptChild`(이전 부모에서 제거, index 삽입)·`addChild`(offset/length 갱신)를 원본 그대로 둡니다. 위치는 byte입니다.
- 상한: 입력 byte, scan 횟수(backtracking 포함), 노드 수, 재귀 깊이(선언 블록·선택자·식·이항식 연쇄·항·media/supports/container/style 조건·보간·@if). 넘으면 이후 scan을 EOF로 바꿔 빠르게 끝내고 `EditorError::Capacity`를 돌려줍니다. 앱 값: scan 4M, 노드 1M, 깊이 128, 입력 `LARGE_FILE_BYTES`.

### 원본과 다르게 둔 점(근거)

- 재귀를 명시 스택으로 바꾸지 않고 깊이 상한으로 막았습니다. 2,600줄 재귀 하강 파서를 상태 기계로 바꾸면 원본 대조가 어려워지고, 깊이 상한으로 스택 넘침을 막는 것으로 충분하다고 판단했습니다(HTML 파서는 명시 스택). 깊이 128을 넘는 문서는 심볼·선택 확장이 없습니다(원본은 JS 스택 한도까지 처리).
- `@-ms-keyframes`의 `UnknownKeyword`: 원본 `_parseKeyframe`은 `atNode.matches('@-ms-keyframes')`로 오류를 붙이려 하지만 파싱 중에는 stylesheet의 text provider가 아직 없어(`internalParse`가 파싱 뒤에 붙임) `getText()`가 `'unknown'`이 되어 오류가 붙지 않습니다. oracle도 오류가 없으며 native도 오류를 붙이지 않습니다(보이는 동작 동일).
- 정규식 `i` 플래그 비교(`/^(and|or)$/i`, keyframes, `url`)는 ASCII 대소문자 무시로 구현했습니다. 원본 비유니코드 정규식의 `i`도 ASCII 밖 문자를 ASCII로 접지 않으므로 같은 결과입니다. `peekIdent`·`peekKeyword`의 `toLowerCase()` 비교는 UTF-16 길이 검사와 `to_lowercase`로 그대로 옮겼습니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-parser-oracle.mjs`(입력 `css-parser-inputs.mjs`) → `css-parser-oracle.rs`: 원본 `Parser`/`SCSSParser.parseStylesheet` 결과를 전위 순회로 직렬화(깊이·종류·클래스·custom 표식·byte 위치·필드→전위 번호·issue id와 위치). 93사례(CSS 58·SCSS 35: 선택자·결합자·의사 클래스 인자·속성 선택자·네임스페이스·중첩 `&`·custom property 블록/raw 값·url·unicode-range·hex·progid·`@import`·`@namespace`·`@media` 범위식·`@supports`·`@layer`·`@property`·`@container style()`·`@page` margin box·`@font-face`·`@keyframes`·`@-moz-document`·알 수 없는 at-rule·각종 오류 복구, SCSS 변수·map·mixin/include/content/using·function/return·if/else if·for/each/while·extend/placeholder·nested properties·use/forward·debug·module member·at-root·보간).
- crate 검사(`tests/css-parser.rs`): `css와_scss_파서는_원본_parsestylesheet의_노드_종류_위치_필드_오류를_재현한다`(93사례 일치), `css_파서는_중첩_깊이와_작업량과_노드와_입력_상한을_넘으면_capacity로_거절한다`.

## C2 CSS 문서 심볼 · C3 CSS 선택 확장

### 원본 근거

- Monaco CSS 워커 `MON/languages/features/css/cssWorker.js` 91-97 `findDocumentSymbols` → `cssLanguageService.js` 47줄 `findDocumentSymbols: navigation.findSymbolInformations` → `cssNavigation.js` 171-258(`collectDocumentSymbols`: RuleSet 선택자마다 Class(선택자 시작~규칙 끝), VariableDeclaration Variable, MixinDeclaration Method, FunctionDeclaration Function, Keyframe `@keyframes {name}` Class, FontFace `@font-face` Class, Media `@media {medialist}` Module, 빈 이름은 `<undefined>`). `lspLanguageFeatures.js` 403-429 `DocumentSymbolAdapter`가 SymbolInformation을 range=selectionRange인 평면 DocumentSymbol로 바꿉니다. 등록: `cssMode.js` 56(심볼)·90(선택 확장).
- `services/cssSelectionRange.js` 9-48: `findChildAtOffset(offset, true)`에서 부모로 올라가며 같은 범위 부모는 건너뛰고, `Declarations`는 안쪽 `{ }` 범위를 먼저 넣습니다.

### 구현

- `native/taide-native-editor/src/css-symbols.rs` `document_symbols`(평면, 상한 `max_symbols`·`max_text_bytes`), `css-selection.rs` `selection_ranges`(HTML과 같은 위치 검증·상한, 빈 결과는 위치의 빈 범위).
- 앱: `editor-css.rs` `models`(심볼+접기, 기존 `folds` 대체)·`selection_ranges`, `editor-json.rs` `provides_symbols`에 css/scss, `build`의 CSS 분기가 `models` 사용, `editor-selection-ranges.rs` `is_builtin`·`builtin_ranges`에 css/scss.
- 기존 CSS 실제 App 검사 2건의 `wait_folds`가 "CSS 내장 심볼 없음"을 단언하던 것은 C2 미구현 상태를 적은 기대값이었고 원본은 CSS 심볼 공급자를 등록하므로(`cssMode.js` 56) "있음"으로 바꿨습니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-services-oracle.mjs` → `css-services-oracle.rs`: 원본 `getCSSLanguageService()`/`getSCSSLanguageService()`의 `findDocumentSymbols`와 모든 문자 경계 위치의 `getSelectionRanges` 사슬. crate 검사 `css_문서_심볼과_선택_확장은_원본_language_service의_평면_심볼과_모든_위치의_범위_사슬과_같다` 93사례 일치.
- 실제 App(`application-css-tests.rs`): `actual_app의_css는_외부서버없이_규칙과_media_심볼로_고정줄을_공급한다`(선택자 2개·media·중첩 규칙 심볼과 범위, 60줄 규칙 안 스크롤 시 고정 줄), `actual_app의_scss는_변수_mixin_function_심볼을_공급한다`, `actual_app의_css는_스마트선택으로_값에서_선언과_규칙까지_확장하고_되돌린다`.

## 실제 앱 경로

`main.rs` → `NativeApplication` → `domains/editor.rs` frame(`reconcile`·`poll_builtin`) → 본문/peek의 `editor_documentation::Provider`(JSON hover worker), `editor_json::State::tick` → `build` → `editor_css::models`(CSS 심볼·접기) → `editor_symbols` 내장 모델(고정 줄·`@` 팔레트), `editor_selection_ranges::State::tick_native` → `builtin_ranges` → `editor_css::selection_ranges`. 실제 App 검사는 모두 kittest 프레임으로 `NativeApplication`을 돌립니다.

## 검증 명령과 결과

| 명령 | 결과 |
| --- | --- |
| editor `cargo test --test css-parser --test json-services --test css-services --test document-symbols` | 17 통과(3·5·3·6) |
| editor `cargo check --quiet --all-targets` | 성공, 기존 경고만(`tests/document-symbols.rs` deprecated 필드) |
| editor `cargo check --quiet --lib --target wasm32-unknown-unknown` | 성공 |
| app `cargo test --lib -- json_tests editor_json editor_selection_ranges selection_ranges_tests editor_documentation editor_completion editor_symbols editor_formatting --test-threads=2` | 163 통과(새 실제 App 5건·consumer 1건 포함, fmt 뒤 재실행) |
| app `cargo test --lib -- css_tests --test-threads=2` | 5 통과(위 실행에 포함, 개별 확인용) |
| app `cargo check --quiet --all-targets` | 성공, 기존 경고만(vendor wry·`is_applying`·`zen.rs` mut·`fixture_with_emmet_peek`) |
| remote-web `cargo check --quiet --lib --features canvas --target wasm32-unknown-unknown`, `--tests --features inspection` | 둘 다 성공, remote-web 소스·Cargo 무변경 |
| editor·app `cargo fmt -- --check` | 통과(`cargo fmt`은 이번 묶음 파일만 바꿈, `git status`로 확인) |
| `bun …/json-services-oracle.mjs`, `bun …/css-parser-oracle.mjs`, `bun …/css-services-oracle.mjs` | 완성11·hover8, CSS58·SCSS35, 93사례 생성 |

흔들림 기록: app `-- startup_tests locations --test-threads=2`에서 `actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`가 1회 실패(4549줄 `closing_highlights` 취소), 단독 재실행(`--test-threads=1`)도 다른 위치(4044줄 F4 이동 10초 시간 초과)에서 실패했습니다. 이 검사는 Rust 문서·LSP mock 경로이고 이번 변경(JSON 내장 hover·CSS 심볼/선택)은 JSON·CSS 문서에서만 동작하며, LSP 문서의 hover 경로는 공급자 집합·완료 판정이 이전과 같습니다(`supply_builtin`은 LSP가 있으면 `complete=false` 유지). 다른 lane 동시 빌드 부하에서의 시간 초과로 보이지만 같은 검사의 2회 실패이므로 메인 병합 게이트에서 다시 확인이 필요합니다. 나머지 17건은 통과했습니다.

실행하지 않은 것: 필터 없는 앱 전체 테스트(메인 병합 때), UI crate 검사(이번 묶음은 UI 무변경), GUI 실기, 새 oracle `.mjs` 4개의 루트 `prettier --check`(작업자 셸 규칙상 prettier 실행 불가. 150열 초과 줄은 import 경로·template literal만 남도록 손으로 정리했고, 메인 병합 때 확인 필요). oracle 스크립트는 worktree에 `node_modules`가 없어 메인 저장소 `node_modules`를 절대 경로로 import합니다(기존 oracle의 상대 경로와 다름).

## 남은 범위(editor-57)

- J3: peek 안 JSON 완성 실제 App 검사, JSON 언어를 소유하는 LSP mock과의 실제 App 공존 검사(현재는 consumer 검사로 병합 순서만 확인).
- J2(JSON 색), C4(하이라이트·정의·참조·rename), C5(lint·파서 오류 진단: `Issue`는 이번 파서에 이미 기록됨), C6(색), C7(완성·hover, web 자료 표), C8(`<style>` 120열), H1~H4, E6(허락 P16).
