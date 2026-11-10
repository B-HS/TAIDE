# editor-langsvc lane 2/4 — css-services (editor-57 C4·C5·C6, editor-91, editor-16)

> 작성일: 2026-11-09 · lane `editor-langsvc`(worktree `TAIDE-lanes/editor-langsvc`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.3절(editor-16), 3.7절 C4·C5·C6·J2, 3.16 D(editor-91), 앞 묶음 QA `2026-11-09-native-lane-editor-langsvc-json-css-parse.md`

요약: C4(하이라이트·정의·참조·rename)와 C5(파서 오류+lint 진단)는 core·앱 공급·실제 App 검사까지 끝났고, C6은 core(`findDocumentColors`·`getColorPresentations`)와 oracle까지 끝났습니다. 3.16 D(색 장식·색 선택기 UI, editor-91)와 J2(JSON 색)는 이번 묶음에서 착수하지 못했습니다(아래 "남은 범위").

## 대상 ID

editor-57(하위 C4 탐색, C5 진단, C6 색 공급, J2 JSON 색), editor-91(색 장식·색 선택기), editor-16(CSS 부분 판정).

## C4 CSS 탐색(하이라이트·정의·참조·rename)

### 원본 근거

- 등록: `MON/languages/features/css/cssMode.js` 14~113줄. 하이라이트(`DocumentHighlightAdapter`), 정의(`DefinitionAdapter`), 참조(`ReferenceAdapter`), rename(`RenameAdapter`)을 등록하고 **링크(`DocumentLinkAdapter`)는 import만 다시 내보내고 등록하지 않습니다**(3줄 `export { DocumentLinkAdapter … }`). 그래서 CSS/SCSS 편집기에는 내장 링크 공급자가 없고, native도 CSS 링크 공급을 만들지 않았습니다(작업 지시의 "링크"는 원본에 없는 동작이라 범위 밖).
- `MEXT/vscode-css-languageservice/lib/esm/services/cssNavigation.js` 24~89줄(`findDefinition`·`findReferences`=하이라이트를 위치로·`getHighlightNode`·`findDocumentHighlights`), 306~318줄(`prepareRename`·`doRename`=하이라이트마다 같은 이름), 439~461줄(`getHighlightKind`). SCSS는 `scssNavigation.js`가 링크 관련 메서드만 바꾸므로 탐색은 같습니다.
- `RenameAdapter`(`lspLanguageFeatures.js` 368~402줄)는 `resolveRenameLocation`이 없어 Monaco rename은 단어 위치로 시작합니다.
- 하이라이트 공급자 순서(`MON/editor/contrib/wordHighlighter/browser/wordHighlighter.js` 41~58줄): 점수 순으로 첫 non-null 결과를 쓰고 빈 배열도 유효한 결과입니다(텍스트 공급자로 넘어가지 않음). CSS 어댑터는 항상 배열을 돌려줍니다.
- 정의·참조는 등록된 모든 공급자 결과를 합칩니다(LSP가 나중에 등록되어 앞).

### 구현

- ED `native/taide-native-editor/src/css-navigation.rs`: `cssSymbolScope.js`의 scope·symbol 표와 `cssNavigation.js`의 `getNodeAtOffset`(UTF-16 길이 기준 가장 짧은 노드)·`findSymbolFromNode`·`findDocumentHighlights`·`findDefinition`. 결과는 byte 범위, 상한 `max_results`, 문자 경계 아닌 위치는 `InvalidBoundary`.
- ED `css-nodes.rs` `Stylesheet::{get_parent, property_name, full_property_name, non_prefixed_property_name}`: 탐색과 lint가 함께 쓰므로 탐색 안의 비공개 함수에서 옮겼습니다(2회 사용).
- 앱 `editor-css.rs`: `provider()`(CSS 내장 공급자 고정 identity), `highlights`, `rename_edits`(하이라이트마다 같은 이름), `provides_locations`(정의·참조, 파일 문서), `location_group`.
- 하이라이트 `editor-highlights.rs`: LSP 공급자가 없고 CSS/SCSS면 단어 텍스트 공급 대신 내장 worker(`native-css-highlights`)로 계산, 빈 결과도 그대로(텍스트로 넘어가지 않음). 본문 consumer에 `tasks` 연결(`domains/editor.rs` 1줄).
- 정의·참조 `lsp.rs` `location_providers`에 CSS 내장 identity를 더하고 `lsp-symbol-locations.rs` `request`가 LSP 그룹 뒤에 내장 그룹(`spawn_blocking`)을 붙입니다. 모든 위치 공급자 판정 지점(F12·peek·참조·문맥 메뉴·Ctrl+hover)이 같은 함수를 쓰므로 한 곳만 바꿨습니다.
- rename `editor-rename-controller.rs` `providers`(LSP ∪ CSS 내장): LSP 세션이 없으면 prepare를 단어 위치(fallback)로 즉시 완료하고, 내장 공급자 rename은 `rename_edits`를 `apply_text_edits`로 한 번에 적용(undo 1단위). 문맥 메뉴·팔레트 활성 판정(`editor-context-menu.rs`, `application.rs` 1줄)도 같은 집합을 봅니다.

### 원본과 다르게 둔 점(근거)

- 정의·참조 내장 공급은 파일 문서만 합니다. native 위치 모델(`editor_locations::accept`)이 파일 URI만 받기 때문이며, untitled CSS의 정의·참조는 없습니다(원본은 모델 URI로 동작). 하이라이트·rename은 untitled에도 동작합니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-navigation-oracle.mjs` → `css-navigation-oracle.rs`: 원본 `findDefinition`·`findDocumentHighlights`를 파서 입력 93사례 + 탐색 전용 CSS 7·SCSS 9사례의 모든 문자 경계 위치에서 실행. crate 검사 `css_정의와_문서_하이라이트는_원본_language_service의_모든_위치_결과와_같다` 일치, `css_탐색은_문자_경계가_아닌_위치와_결과_상한을_거절한다`.
- 실제 App(`application-css-tests.rs`): `actual_app의_scss는_외부서버없이_스코프를_구분한_변수_하이라이트와_쓰기_종류를_공급한다`, `actual_app의_scss는_외부서버없이_정의로_이동하고_참조를_peek에_모은다`(F12 → 선언 시작, 참조 peek 3곳), `actual_app의_scss는_외부서버없이_f2로_같은_스코프_변수만_바꾸고_undo_한번에_되돌린다`.

## C5 CSS 진단(파서 오류 + lint)

### 원본 근거

- `cssValidation.js` 18~41줄: 파서 오류(`ParseErrorCollector`) 뒤에 lint 항목, `Ignore` 수준 제외, code=규칙 id, source=언어 id, Warning 외는 Error.
- `lint.js`(1~568줄)·`lintRules.js`(규칙 id·메시지·기본값). Monaco 기본 설정 `MON/languages/features/css/register.js` 37~59줄: `duplicateProperties`를 warning으로 올리고 나머지는 규칙 기본값. 화면에 나오는 규칙은 vendorPrefix·duplicateProperties·emptyRules·fontFaceProperties·hexColorLength·argumentsInColorFunction·unknownProperties·unknownAtRules·propertyIgnoredDueToDisplay입니다(나머지는 ignore라 계산돼도 버려짐).
- `DiagnosticsAdapter`(`lspLanguageFeatures.js` 4~76줄): 모델 추가 즉시, 내용 변경 500ms 뒤 검증, owner=언어 id.
- 자료: `languageFacts/dataManager.js`(`isKnownProperty`=소문자 이름, `isStandardProperty`=status 없음 또는 standard, `getAtDirective`=정확한 이름), `data/webCustomData.js`.

### 구현

- 자료 표 생성 `docs/utils/2026-11-09-css-web-data.mjs` → `native/taide-native-editor/src/web-data/css-data.rs`(`PROPERTIES` 813개 이름·standard 여부, `AT_DIRECTIVES` 18개, 이름순). 원본 `CSSDataManager`를 직접 실행해 만듭니다. C7(완성·hover)이 쓸 설명·값·browsers 열은 아직 없고 C7에서 같은 생성기에 더합니다.
- ED `native/taide-native-editor/src/css-validation.rs` `diagnostics(input, dialect, source, limits)`: 파서 오류(전위 순회, issue id·메시지), lint 방문(`visitNode`의 반환값으로 하위 방문 여부 결정, UnknownAtRule·Keyframe·FontFace·Ruleset), keyframes 마무리 검사. 결과는 `diagnostics::Marker`(code·source·severity). 진단 수 상한 `max_diagnostics`(넘으면 `Capacity`), 중복 검사는 이름별 묶음으로 O(묶음²)만 봅니다.
- 앱: `editor-css.rs` `diagnostics`(상한 10,240개), `editor-json-validation.rs`가 css/scss 문서도 같은 일정(열 때 즉시, 변경 500ms 뒤, 1개씩)으로 검증하고 `build`에서 CSS 분기. `domains/editor.rs`의 `retain_builtin`·`publish_builtin` 경로는 그대로 씁니다(검증 문서 집합에 CSS가 들어감).

### 원본과 다르게 둔 점(근거)

- `argumentsInColorFunction`: 원본 `visitFunction`은 `getName()`(괄호 없는 이름)을 `'rgb('` 등과 비교해 절대 일치하지 않습니다. 화면에 나오지 않으므로 native는 이 규칙을 만들지 않았습니다(oracle `rgb(1, 2)` 사례가 진단 없음으로 확인).
- `hexColorLength`: 원본 파서는 길이 3·4·6·8 hex만 `HexColorValue`로 만들어(`_parseHexColor` 정규식) 이 규칙이 나올 수 없습니다(`#ff`는 파서 오류). native도 만들지 않았습니다.
- 원본 `isKnownProperty`는 JS `in` 연산자라 `constructor`·`__proto__` 같은 Object.prototype 이름을 알려진 속성으로 봅니다. 원본 결함이므로 재현하지 않았습니다.
- 원본의 ignore 규칙(compatibleVendorPrefixes·importStatement·boxModel·universalSelector·zeroUnits·ieHack·unknownVendorSpecificProperties·important·float·idSelector)은 계산 뒤 버려지므로 계산하지 않습니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-validation-oracle.mjs` → `css-validation-oracle.rs`: 원본 `getCSSLanguageService()`/`getSCSSLanguageService()`에 Monaco 기본 lint 설정으로 `doValidation`. 파서 입력 93사례 + lint 전용 CSS 33·SCSS 9사례 = 135사례(CSS 91·SCSS 44). crate 검사 `css_검증은_원본_language_service의_파서오류와_monaco_기본_lint_진단과_같다` 135사례 일치(code·심각도·byte 범위·메시지·순서), `css_자료표는_이진_탐색을_위해_이름순으로_정렬되어_있다`, `css_검증은_진단_상한과_파서_상한을_넘으면_capacity로_거절한다`.
- 실제 App `actual_app의_css는_파서오류와_기본_lint를_문제와_밑줄로_게시하고_편집뒤_재검사한다`: 빈 규칙·알 수 없는 속성·@font-face 필수 속성 경고와 `semi-colon expected` 오류가 Problems(`problems`)와 밑줄(`display`)에 4개, `colr`→`color` 입력 뒤 재검증으로 알 수 없는 속성 경고만 사라짐.
- 영역 문서 C5의 `[A]` "`#ff` 길이 오류"는 위 이유로 원본에서 나오지 않으므로 파서 오류로 대체했습니다.

## C6 CSS 색과 색 표현(core)

### 원본 근거

- `cssNavigation.js` 259~305줄: `findDocumentColors`(모든 노드를 방문해 `getColorValue`가 색을 주는 노드 범위), `getColorPresentations`(rgb/rgba → hex(알파 있으면 8자리) → hsl/hsla → hwb, `Math.round`, 알파는 JS 숫자 문자열).
- `languageFacts/colors.js` 288~556줄: `getNumericValue`(`^([-+]?[0-9]*\.?[0-9]+)(%?)$`, 0~1 밖이면 실패), `getAngle`(deg·rad·grad·turn, `% 360`), `colorFromHex`, `colorFromHSL`, `colorFromHWB`, `hslFromColor`, `getColorValue`(HexColorValue, `rgb`/`rgba`/`hsl`/`hsla`/`hwb` 함수 — 이름은 소문자 정확 일치, 공백 구문과 `/ 알파`, 이름 색 — 부모가 Term이고 map 키가 아닐 때, `none` 제외), 이름 색 표 `colors`.

### 구현

- ED `native/taide-native-editor/src/css-colors.rs`: `document_colors(input, dialect, limits)`(전위 순회, 상한 `max_colors`), `color_presentations(color) -> [String; 4]`, `color_from_hex`, `color_from_hsl`. 결과 타입은 기본 색 공급자와 같은 `default_colors::ColorInformation`과 `color::DocumentColor`를 씁니다. 알파 등 숫자 문자열은 JSON 심볼이 쓰는 JS 숫자 형식(`json_symbols::number_string`)을 재사용합니다.
- 이름 색 표는 같은 생성기(`docs/utils/2026-11-09-css-web-data.mjs`)가 `NAMED_COLORS`(148개)로 만듭니다.
- 앱 연결은 없습니다. 색 견본 표시와 선택기(3.16 D)가 이 함수의 소비자이며, 소비자 없이 앱 함수를 두면 쓰이지 않는 코드가 되므로 D와 함께 연결합니다.

### 검증

- oracle `native/taide-native-editor/tests/fixtures/css-colors-oracle.mjs` → `css-colors-oracle.rs`: 원본 `findDocumentColors`와 각 색의 `getColorPresentations`를 파서 입력 93사례 + 색 전용 CSS 10·SCSS 2사례(=105사례)에서, 그리고 합성 색 9개의 표현을 직접 비교. crate 검사 `css_색_목록과_색_표현은_원본_language_service의_결과와_같다`(범위·채널 4개 JS 숫자 문자열·표현 4개 일치), `css_색_목록은_색_상한과_파서_상한을_넘으면_capacity로_거절한다`.

## 3.16 D 색 장식·색 선택기(editor-91), J2 JSON 색 — 착수하지 못함

- 이번 묶음은 C4·C5·C6 core까지 진행했고 D와 J2는 손대지 않았습니다(코드 변경 없음). 행 판정은 missing 그대로입니다.
- 다음 묶음에서 할 일(영역 문서 3.16 D (d) 순서 그대로, 이번 확인으로 정해진 재료):
    1. 앱 문서별 색 계산 상태: CSS/SCSS는 `css_colors::document_colors`(이번 묶음), JSON은 J2(`jsonDocumentSymbols.js` `findDocumentColors`, schema `format: color` 일치 문자열), 그 밖의 언어는 기본 공급자 `default_colors::document_colors`. 다른 색 공급자가 있으면 기본 공급자 제외(`MON/editor/contrib/colorPicker/browser/color.js` 13~60줄). Normal 등급, 견본 최대 500개(`colorDecoratorsLimit`).
    2. ED 표시 맵 주입(견본 폭)과 UI 그리기: inlay hint 주입 경로(`ED/display-map.rs` `set_inlay_hints`, `UI/editor_surface.rs` `show_request_with_inlay_hints`)를 참고.
    3. 견본 클릭/hover → 선택기(`UI/theme-color-picker.rs` 재사용), 표현 순환은 CSS면 `css_colors::color_presentations`, 기본 공급자면 `color::default_presentations`. 적용은 undo 1단위, readonly는 표시만.
    4. editor-34 `showOrFocusStandaloneColorPicker` 연결.

## editor-16 sticky scroll(CSS 부분 판정)

- CSS/SCSS 고정 줄의 원본 1순위 재료인 내장 문서 심볼은 앞 묶음(json-css-parse) C2에서 연결됐고 실제 App 검사 `actual_app의_css는_외부서버없이_규칙과_media_심볼로_고정줄을_공급한다`(60줄 규칙 안 스크롤 시 선택자 고정 줄)가 이번 묶음의 `css_tests` 실행에서도 통과했습니다. CSS 부분은 완료입니다.
- 행은 partial로 둡니다. 남은 것은 TS/JS 내장 심볼(E6, 허락 P16)과 전체 App 준비/OS·성능/출시 게이트이며 TS 부분은 editor lane·허락 대기 범위입니다.

## 실제 앱 경로

`main.rs` → `NativeApplication` → `domains/editor.rs`:
- 본문 표시의 `editor_highlights::Consumer`(`tasks` 연결) → CSS 내장 하이라이트 worker.
- 위치 명령(F12·Shift+F12·peek·문맥 메뉴) → `editor_locations::Provider::request` → `lsp.location_providers`(CSS 내장 포함) → `lsp.symbol_locations` → `lsp-symbol-locations.rs` `request`(내장 그룹) → `Reply::SymbolLocations` → `editor_locations.accept`.
- F2 → `editor_rename_controller`(`providers`·내장 prepare·`rename_edits`).
- `reconcile_builtin_json` → `editor_json_validation.tick`(CSS 포함) → `lsp_diagnostics.publish_builtin` → Problems·밑줄.
실제 App 검사는 모두 kittest 프레임으로 `NativeApplication`을 돌립니다.

## 범위 밖 최소 수정(사유)

- `lsp.rs` `location_providers`(CSS 내장 identity 추가)와 `lsp-symbol-locations.rs` `request`(내장 그룹 추가): 위치 공급자 집합을 쓰는 지점이 8곳(`domains/editor.rs` 4, `editor-locations.rs` 2, 문맥 메뉴, `application.rs`)이라 각 지점을 바꾸는 대신 집합을 만드는 한 함수만 바꿨습니다.
- `editor-json-validation.rs`: CSS 검증을 같은 일정·게시 경로에 넣어 `domains/editor.rs`의 `retain_builtin` 집합 함정(영역 문서 4절 함정 5)을 피했습니다.
- `THIRD_PARTY_LICENSES.md`: 생성 자료 표 출처 1항목 추가.

## 검증 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `bun …/docs/utils/2026-11-09-css-web-data.mjs` | 속성 813·at-rule 18·이름 색 148 생성 |
| `bun …/fixtures/css-validation-oracle.mjs`, `bun …/fixtures/css-colors-oracle.mjs` | 검증 135사례(CSS 91·SCSS 44), 색 105사례(CSS 68·SCSS 37)+표현 9 생성 |
| editor `cargo test --test css-parser --test css-navigation --test css-validation --test css-colors --test css-services` | 15 통과(대상 5개, 실패 0) |
| editor `cargo check --quiet --all-targets` | 성공, 기존 경고만(`tests/document-symbols.rs` deprecated) |
| editor `cargo check --quiet --lib --target wasm32-unknown-unknown` | 성공 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 성공, 기존 경고만, remote-web 소스·Cargo 무변경 |
| app `cargo check --quiet --all-targets` | 성공, 기존 경고만(vendor wry·`is_applying`·`zen.rs` mut·`fixture_with_emmet_peek`) |
| app `cargo test --lib -- css_tests --test-threads=2` | 9 통과(새 실제 App 2건: 정의·참조, 진단) |
| app `cargo test --lib -- json_tests editor_json editor_highlights editor_rename editor_locations lsp_symbol_locations --test-threads=2` | 72 통과 |
| app `cargo test --lib -- context_menu editor_documentation editor_selection_ranges selection_ranges_tests rename --test-threads=2` | 66 통과 |
| editor·app `cargo fmt -- --check` | 통과(`cargo fmt`은 이 lane 변경 파일만 바꿈, `git status`로 확인) |

실행하지 않은 것: 필터 없는 앱 전체 테스트(메인 병합 때), UI crate 검사(UI 무변경), GUI 실기, 새 `.mjs` 3개의 루트 `prettier --check`(작업자 셸 규칙상 실행 불가, 메인 병합 때 확인 필요), remote-web `--features canvas`·`--tests --features inspection`(작업 지시의 lib wasm 명령만 실행).

## 남은 범위

- editor-57: J2(JSON 색), C7(완성·hover — 자료 표 생성기는 이번에 만들었으므로 설명·값·browsers 열을 더하면 됨), C8(`<style>` 120열), H1~H4, J3 잔여(peek JSON 완성·JSON 소유 LSP 공존 실제 App), E6(허락 P16), 전체 게이트.
- editor-91: 전체(위 D 절의 1~4).
- editor-16: TS/JS 내장 심볼(E6)과 전체 게이트.
