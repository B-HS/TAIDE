# editor-langsvc lane 3/4 — css-complete-format (editor-57 C7·C8, editor-49, editor-32)

> 작성일: 2026-11-09 · lane `editor-langsvc`(worktree `TAIDE-lanes/editor-langsvc`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.4절(editor-32), 3.6절(editor-49), 3.7절 C7·C8, 앞 묶음 QA `2026-11-09-native-lane-editor-langsvc-css-services.md`

요약: C7(CSS/SCSS 완성·hover)은 core·oracle 전 위치 일치·앱 공급·실제 App까지 끝났습니다. C8은 oracle 4입력 범위에서 원본이 `<style>` 안 CSS를 120열에서 감싸지 않음을 확인해(4입력 × 2옵션, 그 밖의 옵션·토큰 조합은 원본 코드 경로 판독만) "차이 없음"으로 닫았습니다(영역 문서와 기능표의 이전 비고가 틀렸음, 정정 2026-11-30). editor-32의 CSS 부분(onType 공급자 없음)을 실제 App으로 확인했습니다. 세 행 모두 TS(E6, 허락 P16)가 남아 partial입니다.

## 대상 ID와 판정

| ID | 판정 | 이번 묶음 |
| --- | --- | --- |
| editor-57 | partial 유지 | C7 완료, C8은 oracle 4입력 범위에서 원본이 감싸지 않음으로 닫음 |
| editor-49 | partial 유지 | "`<style>` CSS 120열" 차이 비고 정정(원본도 감싸지 않음). 남은 것은 TS(E6) |
| editor-32 | partial 유지 | CSS onType 없음(원본과 같음) 실제 App 확인. 남은 것은 TS(E6) |

## C7 CSS 완성·hover

### 원본 근거

- 등록: `MON/languages/features/css/cssMode.js` 완성(트리거 `/ - :`)·hover. worker `MON/languages/features/css/cssWorker.js` 46~63줄은 `doComplete(document, position, stylesheet)`·`doHover(...)`를 설정 없이 부릅니다(`completion`·`hover` 설정 undefined → 값 완성 재요청·세미콜론 완성 켜짐, 문서·참조 표시). lsOptions에 `fileSystemProvider`가 없어 `doComplete2`(경로 완성)는 쓰이지 않고, `clientCapabilities`가 없어 markdown 문서입니다.
- 완성: `MEXT/vscode-css-languageservice/lib/esm/services/cssCompletion.js` 1~1061줄, SCSS `scssCompletion.js` 1~357줄. hover: `cssHover.js` 1~159줄, 선택자 표시·명시도 `selectorPrinting.js` 1~558줄, 설명 `languageFacts/entry.js` 28~138줄, 심볼 `parser/cssSymbolScope.js` 161~208줄(`findSymbolsAtOffset`, 심볼 값).
- Monaco 변환 `MON/languages/features/common/lspLanguageFeatures.js` 104~164줄(`CompletionAdapter`: textEdit 없는 항목은 커서 앞 단어 범위, `tags`는 버림, triggerSuggest 명령만 전달, snippet 형식 표시), 251~299줄(`HoverAdapter`: `{language}` → 코드 블록, 문자열·markdown → markdown). 내용이 빈 hover는 Monaco가 표시하지 않습니다.

### 구현

- 자료 표: `docs/utils/2026-11-09-css-web-data.mjs`가 원본 `CSSDataManager`·`getEntryDescription`·`builtinData.js`·`colors.js`·`SCSSCompletion` 정적 표를 직접 실행해 `native/taide-native-editor/src/web-data/css-data.rs`에 속성 813개(`getProperties` 순서, markdown 설명·relevance·restrictions·값)·at-rule 18·의사 클래스 96·의사 요소 82·CSS-wide·키워드/함수 표·단위·HTML/SVG 태그·색(선언 순서)·색 키워드/함수·SCSS 함수/지시어/모듈 표를 생성합니다. 기존 `PROPERTIES`·`AT_DIRECTIVES`·`NAMED_COLORS`는 그대로입니다. 생성 뒤 `cargo fmt`로 정렬합니다(생성기 머리말에 표기).
- ED `native/taide-native-editor/src/css-completion.rs` `complete(input, dialect, offset, limits)`: 노드 경로를 안쪽부터 처리하는 원본 순서, 속성(삽입 `name: $0;`·sortText `d_`/`x_`+relevance·재요청 명령)·값(제한별 키워드/함수 표, 값 열거, CSS-wide, 단위·isIncomplete)·색(이름·키워드·문서 안 색 값·색 함수)·변수(`$`/`--` 범위별, 값 설명 140자, 색이면 Color 종류, mixin 인자 detail)·`var()`·Sass 함수(`$인자` 자리표시)·mixin·`@extend`·`@use`/`@forward` 모듈·선택자(의사 클래스/요소, HTML/SVG 태그, 문서의 클래스)·at-rule·`@supports` 조건. JS 객체 키 순서(정수 키 먼저)를 `KeySet`으로 재현합니다. 항목 상한 초과는 `Capacity`, 문자 경계가 아닌 위치는 `InvalidBoundary`.
- ED `native/taide-native-editor/src/css-hover.rs` `hover(...)`: 선택자 요소 트리(중첩 규칙·`&` 결합·형제 결합·속성 선택자 연산자·`@at-root`)와 명시도(`:not/:is/:has/:where/:host/::slotted/:nth-child … of`), 속성·at-rule·의사 선택자 설명, `@media` 머리말. 재귀가 깊어질 수 있는 요소 트리 복제·출력은 명시 스택입니다.
- ED 보강: `css-navigation.rs`에 `node_path`(`getNodePath`)·`symbols_at`(`findSymbolsAtOffset`)·심볼 값(변수 선언 값, 매개변수 기본값, 사용자 정의 속성 값), `css-nodes.rs` `l_paren`/`r_paren`(`SupportsCondition.lParent/rParent`, 파서가 기록), `css-parser.rs` `parse_selector`(`internalParse(_parseSelector)`, `:nth-child(n of …)` 명시도용).
- 앱: `native/taide-native-app/src/editor-completion-css.rs`(worker `native-css-completion`, 공급자 `editor_css::provider()`, 트리거 `/ - :`를 `editor-completion-provider.rs` `triggers`에 추가, snippet/plain 형식과 textEdit 없는 항목 그대로 전달), `editor-documentation-css.rs`(worker `native-css-hover`, html → `Content::Code`, markdown → `Content::Markdown`, 빈 내용은 hover 없음), `editor_documentation::providers`에 CSS 내장 공급자. 대상은 `editor_css::dialect`(css/scss, Normal, AppFile·Virtual 제외)이며 completion은 기존 `available`대로 readonly에서 열리지 않습니다(원본 suggest와 같음).

### 원본과 다르게 둔 점(근거)

- 원본이 예외를 던지는 지점(변수 선언에 `getProperty` 호출: SCSS 규칙 안 `$변수` 선언의 시작 위치, `getIdentifier`가 없는 소유자의 `FunctionArgument`: `@content(…)` 인자, `:nth-child()` 빈 인자의 명시도)은 원본 화면처럼 결과 없음(`Refused` → 앱은 빈 결과)으로 둡니다. oracle 완성 9위치가 이 경우이며 native도 같은 위치에서 `Refused`입니다.
- 원본 결함은 재현하지 않았습니다: `findSymbolsAtOffset`의 이름 표가 일반 객체라 `constructor` 같은 이름의 심볼을 건너뜀, `getProperty`/`getAtDirective`가 `in`·객체 조회라 `constructor` 등에 Object.prototype 값을 돌려줌, `getLimitedString`이 UTF-16 140단위에서 서로게이트 쌍을 자를 수 있음(native는 문자 경계에서 자름). oracle 입력에는 이런 이름이 없습니다.
- 완성 항목의 `tags`(deprecated)는 Monaco 어댑터가 버리므로 만들지 않았습니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-completion-oracle.mjs` → `css-completion-oracle.rs`·`css-hover-oracle.rs`: 원본 `doComplete`를 파서 입력 93사례 + 완성 전용 CSS 19·SCSS 14사례(=126사례)의 모든 문자 경계 6,712위치에서, `doHover`를 93사례 + hover 전용 CSS 11·SCSS 7사례(=111사례)의 5,977위치에서 실행. 완성은 위치마다 항목 수·isIncomplete·항목 전체(라벨·종류·detail·문서 종류와 본문·sortText·삽입 문자열·byte 범위·snippet·명령)의 FNV-1a(UTF-16 단위) 해시, 예외는 `!`. hover는 결과가 바뀌는 위치마다 범위·내용 해시. 불일치 시 `bun …/css-completion-oracle.mjs <사례> <byte>`가 원본 항목 전체를 출력합니다.
- crate `tests/css-completion.rs` 4건: 완성 전 위치 일치, hover 전 위치 일치, 경계·항목 상한 거절, 속성/값 삽입 문자열·재요청 명령. 첫 실행은 126사례 중 사례 109(`@content(1, 2)`)에서만 불일치 → 원인: `getIdentifier`가 없는 소유자에서 원본이 던지는 예외 미재현 → 소유자 종류 판정 추가 뒤 전부 일치.
- 실제 App(`native/taide-native-app/src/application-css-tests.rs`):
    - `actual_app의_css는_외부서버없이_속성_완성을_공급하고_수락뒤_값_완성을_다시연다`: 파일 `.a{colo}`에서 Trigger → CSS 내장 그룹(공급자 `editor_css::provider()`)의 `color`(`color: $0;`, snippet, PROPERTY, 범위 3..7) → Tab 수락 `.a{color: ;}`·커서 `;` 앞 → triggerSuggest 재요청으로 값 후보 `red`(COLOR, plain) → Escape·undo 원문, 디스크 불변, 종료 tasks 0. 처음 `.a{col}`과 `candidates()` 순서로 이동한 시도는 `candidates()`가 표시 순서가 아니라 다른 항목을 수락해 실패 → 입력을 `colo`로 바꿔 Monaco 순위의 첫 후보를 수락.
    - `actual_app의_scss는_외부서버없이_선택자_명시도와_속성_설명_hover를_공급한다`: hover 공급자 집합 = {CSS 내장}, `&:hover` 위 hover 범위=선택자, 화면에 `<element class="a" :hover>`·`Selector Specificity`·`(0, 1, 0)`, `color` 위 hover 범위=선언, 화면에 `Sets the color of an element's text`.

## C8 `<style>` 120열 — oracle 4입력 범위에서 원본이 감싸지 않음

- 원본 근거: `MEXT/vscode-html-languageservice/lib/esm/beautify/beautify-css.js` 1159~1163줄 `print_string`이 모든 토큰 출력 전에 `non_breaking_space = true`를 켜고, 434~441줄 `__add_space_before_token`은 `non_breaking_space`이면 `set_wrap_point`를 부르지 않으며, 158~162줄 `_should_wrap`은 `__wrap_point_index`가 0이면 거짓입니다. 따라서 HTML 포맷이 `wrap_line_length` 120을 넘겨도 `<style>` 안 CSS는 감싸지지 않습니다.
- 검증: oracle `native/taide-native-editor/tests/fixtures/html-style-format-oracle.mjs` → `html-style-format-oracle.rs`(Monaco HTML 기본 포맷 옵션 + tab 4/space 2, 4입력 × 2옵션 = 8사례, 모두 120열 초과 줄 포함)와 native `html_format::format` 출력이 일치(`tests/html-style-format.rs`). 구현 변경 없음.
- 영역 문서 3.6·3.7 C8과 기능표 editor-49 비고의 "원본은 감쌈"은 확인 없이 적힌 내용이었으며 이번에 정정했습니다.

## editor-32 CSS 입력/붙여넣기 포맷

- 원본: CSS/SCSS 내장 공급자는 문서·범위 포맷만 등록하고 onType 공급자는 없습니다(`cssMode.js`). 붙여넣기 포맷은 앞 묶음에서 실제 App으로 확인됨.
- 실제 App `actual_app의_css는_입력_포맷_공급자가_없어_닫는_중괄호_입력을_포맷하지_않는다`: formatOnType을 켠 CSS 파일 `.a{color:red` 끝에서 `}` 입력 → 본문은 `.a{color:red}` 그대로(문서 포맷 결과와 다름을 함께 확인), 상태 오류 없음, 종료 tasks 0.

## 실제 앱 경로

`main.rs` → `NativeApplication` → `domains/editor.rs`:
- 완성: `dispatch_completion` → `editor_completion::State::supply` → `json::spawn` 또는 `css::spawn`(`spawn_worker`) → `poll_supply`(그룹 공급자 = 대기 결과의 공급자) → 완성 위젯 → `provider.accept`(triggerSuggest 재요청). 자동 트리거 문자는 `Provider::triggers`.
- hover: `editor_documentation::providers`(LSP ∪ JSON/CSS 내장) → `supply_builtin`(`css::wanted` → `css::spawn`) → `poll_builtin` → `PreparedHover` → hover 위젯.
- 입력 포맷: `editor_formatting` `native_build` 경로의 내장 onType 거절(기존 코드, 원본과 같음).

## 범위 밖 최소 수정(사유)

- `native/taide-native-app/src/editor-completion-emmet-consumer-tests.rs`: CSS/SCSS 문서의 emmet consumer 검사 2건이 위젯 표시 전에 비동기 내장 CSS 완성 결과를 기다리도록 기존 파일의 deadline+yield 방식 `settle_builtin`을 추가했습니다(원본 Monaco도 모든 공급자 결과를 모은 뒤 목록을 엶). 기대값은 바꾸지 않았습니다. 수정 전 두 검사는 위젯이 열리기 전에 Tab이 들어가 실패했습니다.
- `editor-completion-json.rs`·`editor-documentation-json.rs`: worker 실행부를 `spawn_worker`로 나눠 CSS와 공유하고, 완성 `Pending`에 공급자를 담아 `poll_supply`가 그룹 공급자를 언어별로 기록합니다(2회 사용).
- `editor-css.rs`: `navigation`과 새 완성·hover가 같은 문서 검사·문자열화를 쓰므로 `checked_text`로 묶었습니다.
- `css-parser.rs`: `parse`와 새 `parse_selector`가 같은 파서 초기화를 쓰므로 `Parser::start`로 묶었습니다(파서 oracle 93사례 재통과).
- `THIRD_PARTY_LICENSES.md`: 생성 자료 표 범위와 완성·hover 재구현 출처를 기존 항목에 추가했습니다.

## 검증 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `bun …/docs/utils/2026-11-09-css-web-data.mjs` 뒤 editor `cargo fmt` | 속성 813·at-rule 18·이름 색 148·의사 클래스 96·의사 요소 82 생성 |
| `bun …/tests/fixtures/css-completion-oracle.mjs` | 완성 126사례 6,712위치(예외 9)·hover 111사례 5,977위치 생성 |
| `bun …/tests/fixtures/html-style-format-oracle.mjs` | 8사례 생성 |
| editor `cargo test --test css-parser --test css-navigation --test css-validation --test css-colors --test css-services --test css-completion --test html-style-format --test json-services` | 26 통과(실패 0) |
| editor `cargo check --quiet --all-targets` | 성공, 기존 경고만(`tests/document-symbols.rs` deprecated) |
| editor `cargo check --quiet --lib --target wasm32-unknown-unknown` | 성공 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 성공, 기존 경고만, remote-web 소스·Cargo 무변경 |
| app `cargo check --quiet --all-targets` | 성공, 기존 경고만(vendor wry·`is_applying`·`zen.rs` mut·`fixture_with_emmet_peek`) |
| app `cargo test --lib -- css_tests --test-threads=2` | 12 통과(새 실제 App 3건 포함; 첫 실행은 완성 검사 1건 실패 → 위 C7 검증 설명대로 입력 수정 뒤 단독 재실행 통과) |
| app `cargo test --lib -- emmet --test-threads=2` | 9 통과(첫 넓은 실행에서 emmet consumer 2건 실패 → `settle_builtin` 추가 뒤 통과) |
| app `cargo test --lib -- css_tests json_tests editor_completion editor_documentation lsp_editor_completion editor_formatting --test-threads=2` | 144 통과(실패 0) |
| editor·app `cargo fmt -- --check` | 통과(`cargo fmt`은 이 lane 변경 파일만 바꿈, `git status`로 확인) |

실행하지 않은 것: 필터 없는 앱 전체 테스트(메인 병합 때), UI crate 검사(UI 무변경), GUI 실기, 새 `.mjs` 2개와 바뀐 생성기의 루트 `prettier --check`(작업자 셸 규칙상 실행 불가, 메인 병합 때 확인 필요).

## 남은 범위

- editor-57: J2(JSON 색)·editor-91(색 장식·선택기), J3 잔여(peek 안 JSON 완성·JSON 소유 LSP 공존 실제 App), H1~H4(HTML 하이라이트·링크·rename·완성·hover), E6(TS/JS, 허락 P16), 전체 게이트.
- 발견(다음 묶음 후보): JSON 내장 완성의 트리거 문자(`" "`, `:`, `"`, `jsonMode.js`)가 `Provider::triggers`에 없습니다(앞 묶음 J 범위, 이번 묶음은 CSS 트리거만 추가).
- editor-49·editor-32: TS(E6)와 전체 실기/성능/출시.
- 자료 표의 설명은 원본 패키지(`vscode-css-languageservice`, MIT)가 담은 `@vscode/web-custom-data`(MDN 출처 설명 포함) 그대로이며 원본 앱도 같은 내용을 배포합니다. 라이선스 표기는 기존 항목 형식을 따랐습니다.

## 수정(리뷰 반영, 2026-11-10)

차단 항목은 없었고, 과대 판정 3건 중 이 묶음에 해당하는 2건(editor-32 CSS 근거, C8 범위)과 공통 [A] 1건(C7), 비공개 주석 정리를 반영했습니다.

### editor-32 CSS 입력 포맷 — 부정 단언 보강

- 리뷰: 근거가 "4프레임 뒤 본문 그대로"라는 부정 단언 하나라 늦게 도착하는 비동기 포맷을 배제하지 못함. 타당합니다.
- 보강: 같은 실제 App 검사(`actual_app의_css는_입력_포맷_공급자가_없어_닫는_중괄호_입력을_포맷하지_않는다`)에서 `}` 입력 직후 앱 경로(`domains/editor.rs` `request_editor_input_formatting`)와 같은 인자로 `editor_formatting.begin_automatic(Type '}')`를 호출해 `Ok(None)`을 단언합니다. 이때 문서는 내장 포맷 대상(`editor_formatting::is_native_eligible` 참)이고 자동 포맷 LSP 공급자 집합(`automatic_formatting_providers`)은 비어 있습니다. `begin_with_input`은 내장 공급의 onType을 요청 항목을 넣기 전에 거절하므로(`editor-formatting.rs` 472줄) 나중에 도착할 비동기 포맷 결과 자체가 생기지 않습니다. 기존 4프레임 뒤 본문 불변 단언은 그대로 둡니다.
- 원본 근거는 그대로입니다: `MON/languages/features/css/cssMode.js`의 `registerProviders`는 완성·hover·하이라이트·정의·참조·심볼·rename·색·접기·선택 범위·문서 포맷·범위 포맷만 등록하고 `registerOnTypeFormattingEditProvider`가 없습니다.

### C8 `<style>` 120열 — 결론 범위 정정

- 리뷰: oracle 입력이 4종이므로 "어떤 입력도 감싸지 않는다"가 아니라 "이 4입력과 Monaco 기본 옵션에서 같다"가 정확한 범위. 타당합니다.
- 정정: 일반 근거는 원본 코드 경로(beautify-css `print_string`이 모든 토큰 앞에서 `non_breaking_space`를 켜 `set_wrap_point`가 불리지 않음)이고, oracle이 직접 확인한 범위는 "4입력 × 2옵션(Monaco 기본 HTML 포맷 옵션 + tab 4/space 2)에서 원본과 native 출력이 같다"입니다. 다른 사용자 포맷 옵션이나 4입력 밖 토큰 조합은 oracle로 확인하지 않았습니다. 영역 문서 3.6·3.7 C8 갱신 줄과 기능표 editor-49 비고를 같은 범위로 고쳤습니다.

### C7 공통 `[A]` 보강

- 리뷰: 3.7 하위 묶음의 "완료"가 (e)의 언어별 공통 `[A]` 일부만 실행한 상태. 타당하며 영역 문서 갱신 줄을 "기능 완료(언어별 공통 `[A]`는 (e) 갱신 참조)"로 낮췄습니다.
- 추가 실제 App `actual_app의_css_내장_완성_hover는_readonly_large_untitled_조건을_따른다`(공용 절차 `application-json-tests.rs` `assert_builtin_readonly_large_and_untitled`, HTML과 2회 사용): 파일 문서 hover 범위 → 같은 문서에서 readonly만 바꾼 snapshot은 `applies` 참·hover 공급자 집합={CSS 내장}, Large만 바꾼 snapshot은 `applies` 거짓·hover 공급자 집합 비움 → untitled CSS 탭에서 CSS 내장 완성 그룹과 후보 `margin`·hover 범위 → 종료 tasks 0.
- readonly·Large는 공급자 판정(`applies`·`editor_documentation::providers`) 단계까지만 CSS 전용으로 확인했습니다. readonly에서 완성 요청 거절·Large에서 hover 요청 없음은 언어와 무관한 공용 경로(`editor_completion::State::begin`의 `ReadOnly`, 공급자 집합이 비면 `available` 거짓)이고 실제 App 프레임 흐름은 JSON 검사(`actual_app의_json_hover는_내장_schema_설명을_표시하고_readonly_허용_large_제외`)가 한 번 덮습니다.
- 실패 기록(1): 첫 실행은 완성 대상 `.b{colo}`가 문서 단어 후보 `color`를 먼저 보여 "CSS 내장 그룹 존재" 단언이 실패했습니다. 문서에 없는 단어 `margin`(`.b{marg}`)으로 바꾸고 대기 조건을 "CSS 내장 그룹 존재 ∧ 후보 존재"로 묶었습니다.
- 실패 기록(2): readonly·Large를 JSON 검사처럼 앱 store의 `retarget_file`로 바꾸고 실제 프레임으로 확인하는 판은 CSS·HTML 합계 12회 실행 중 4회 흔들렸습니다(HTML readonly hover 미도착 2회, CSS readonly hover 미도착 1회, CSS readonly 완성 요청이 남음 1회 — 마지막은 `Request::describes`가 `!read_only`를 요구하므로 단언 시점 문서가 readonly가 아니었다는 뜻). 같은 판에 구조 모델 대기를 넣어도 재현되어 원인을 찾지 못했고, 흔들리는 검사를 남기지 않으려고 위처럼 판정 단계 확인으로 바꿨습니다. 원인 가설과 재현 방법은 아래 "남은 범위(수정)"에 적습니다.
- 남은 CSS 공통 `[A]`: peek 안 완성·hover, CSS를 소유하는 외부 LSP mock과의 실제 App 공존, 닫힘 취소, readonly·Large의 CSS 실제 App 프레임 흐름.

### 남은 범위(수정)

- `retarget_file`로 readonly·Large를 흉내 낸 실제 App 흐름의 흔들림: 재현은 공용 절차에서 `snapshot.clone()` 판정 대신 `application.store.retarget_file(&snapshot, canonical, metadata{read_only: true})` 뒤 `show_json_hover`·완성 Trigger를 부르는 판입니다(이전 판 코드는 이 QA의 실패 기록과 같음). 가설: 열린 직후 비동기 작업(구조 모델 재계산, 하이라이트 worker, 감시 경로)과 겹쳐 hover 요청이 `describes` 거절로 버려지거나 문서 metadata가 디스크 값으로 돌아감. 앱 코드에서 `observe_file`을 부르는 곳은 저장 완료(`domains/editor.rs` 1332줄)뿐이라 확정하지 못했습니다. 같은 방식의 JSON 검사는 이번 실행에서 실패하지 않았습니다.

### 비공개 항목의 `///` 주석 제거

comments.md(공개 API만 JSDoc 허용)에 맞춰 `css-hover.rs` 15곳, `css-completion.rs` 13곳, `APP/editor-documentation-css.rs`·`editor-documentation-html.rs` 각 1곳의 비공개 항목 주석을 지웠습니다. 원본 대응은 아래 표로 옮깁니다.

| native 비공개 항목 | 원본 대응 |
| --- | --- |
| `css-hover.rs` `Tree` | `selectorPrinting.js` 요소 트리(`undefined` 속성 값은 `None`, 문자열 결합은 JS 방식) |
| `clone_one` · `clone_with_parent` | `Element.clone(false)` · `cloneWithParent()` |
| `print` | `MarkedStringPrinter.print`(큰따옴표) |
| `remove_quotes` · `unescape` | `quotes.remove` · `unescape`(scanner 문자열 토큰) |
| `Source` | 파싱 결과와 원문 묶음 |
| `nth_selectors` | `:nth-child(… of …)`의 `of` 뒤 선택자를 `internalParse`처럼 하나씩 파싱 |
| `score` · `to_element` · `process_selector` | `calculateScore` · `toElement` · `SelectorElementBuilder.processSelector` |
| `selector_to_element` · `selector` · `simple_selector` | `selectorToElement` · `selectorToMarkedString` · `simpleSelectorToMarkedString` |
| `media_text` | 미디어 규칙 원문의 첫 `@media[^{]+` 일치 |
| `css-completion.rs` `KeySet` | JS 객체 키 순서(정수 키 오름차순 먼저, 나머지 삽입 순) |
| `limited_string` · `sass_snippet` · `range` | `getLimitedString`(UTF-16 140단위) · `createReplaceFunction` · `getCompletionRange` |
| `properties` | `getPropertyProposals`(변수 선언은 원본 예외 → 결과 없음) |
| `variables` · `css_variables` | `getVariableProposals` · `getVariableProposalsForCSSVarFunction` |
| `selector` · `declarations` | `getCompletionsForSelector` · `getCompletionsForDeclarations` |
| `function_argument` | `getCompletionsForFunctionArgument`(`getIdentifier`/`getArguments` 없는 소유자는 원본 예외) |
| `terms` · `term` · `sass_function_items` | `getTermProposals` · `makeTermProposal` · `createFunctionProposals` |
| `APP/editor-documentation-css.rs` `hover` | `HoverAdapter`: html 코드 블록 + markdown, 내용 없으면 hover 없음 |
| `APP/editor-documentation-html.rs` `hover` | `HoverAdapter`: markdown 한 부분, 빈 markdown이면 hover 없음 |

### 수정 검증

검증 명령과 결과는 html 묶음 QA의 "수정 검증" 표에 한 번만 적습니다(같은 실행을 공유).
