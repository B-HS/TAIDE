# native lane ts-service — navigation 묶음(editor-57)

> 작성일: 2026-11-30 · lane ts-service(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ts-service`, 브랜치 `lane/ts-service`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/ts-service`)
> 근거: 메인 채택 결정(lane 지시 1~4), 앞 묶음 QA `2026-11-30-native-lane-ts-service-engine-symbols.md`, 영역 문서 `11-remaining-editor-preview.md` 3.7 E6.
> 시작 시 `git status`: 앞 묶음(engine-symbols) 작업자의 미커밋 변경이 있어 유지하고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-57 | partial | partial | E6 탐색 공급자(완성·세부 resolve·signature help·hover·문서 하이라이트·정의·참조)를 구현했습니다. 남은 것: rename·범위 포맷·onType·code action·inlay hint(ts-service 3/3), 그 밖 기존 잔여(regex backtracking·전체 App 준비·OS 감시 RPC 지연·실기·성능·출시·전환 게이트) |

editor-16·git-42는 앞 묶음에서 complete, editor-32·49는 포맷 공급자가 3/3 묶음이라 이번에 바꾸지 않았습니다.

## 2. 원본 동작 근거

- 어댑터(`node_modules/monaco-editor/esm/vs/languages/features/typescript/languageFeatures.js`)
    - `SuggestAdapter` 297-413: 트리거 `.`, 단어 범위는 `getWordUntilPosition`, `replacementSpan`이 있으면 그 범위, label·insertText = `entry.name`, sortText, `kindModifiers`에 `deprecated`면 Deprecated tag, 종류 표 `convertKind` 371-401(Kind 문자열 652-681). `resolveCompletionItem`은 같은 offset·label로 `getCompletionEntryDetails`, detail = `displayParts` 문자열, 문서 = `documentation` + 태그마다 `\n\n` + `tagToString`(414-426), 결과 없음이면 원래 항목.
    - `SignatureHelpAdapter` 427-501: 트리거 `(` `,`, triggerReason 표 432-450, label = prefix + 매개변수(구분자) + suffix, 문서는 markdown, activeSignature = `selectedItemIndex`, activeParameter = `argumentIndex`.
    - `QuickInfoAdapter` 502-529: 내용 2개(```` ```typescript ```` 코드 블록, 문서 + 태그는 `"  \n\n"` 연결), 범위 = `textSpan`.
    - `DocumentHighlightAdapter` 530-553: `filesToSearch = [자기 파일]`, `writtenReference`는 Write, 나머지는 Text.
    - `DefinitionAdapter` 554-588 · `ReferenceAdapter` 589-623: 응답 파일 이름으로 열린 모델을 찾고, lib 파일이면 lib 모델을 만들어(`LibFiles.getOrCreateModel`) 위치를 돌려줍니다. 그 밖의 이름은 버립니다.
- worker(`tsWorker.js` 192-238): `getCompletionsAtPosition(file, offset, undefined)`, `getCompletionEntryDetails(file, offset, name, undefined×4)`, `getSignatureHelpItems(file, offset, { triggerReason })`, `getQuickInfoAtPosition`, `getDocumentHighlights(file, offset, [file])`, `getDefinitionAtPosition`, `getReferencesAtPosition`. lib 파일 요청은 응답 없음.
- 소비자 쪽 규칙
    - 완성 resolve 합치기: `editor/contrib/suggest/browser/suggest.js` 89-111(`Object.assign(this.completion, value)`, 초점 항목에서 한 번).
    - 하이라이트 공급자 순서: `wordHighlighter.js` 41-58(`null`/`undefined`면 다음 공급자, 빈 배열은 그대로), 텍스트 공급자 `textualHighlightProvider.js` 73(`'*'` 등록).
    - hover 빈 markdown 건너뛰기: `contrib/hover/browser/markdownHoverParticipant.js` 386-389.

## 3. 메인 채택 결정의 적용

1. 엔진·자원: 앞 묶음 그대로(시스템 JavaScriptCore, Monaco 번들 TypeScript 5.9.3, gzip 자원). Cargo.toml·Cargo.lock 변경 없음.
2. 정책: 대상 언어 `typescript`·`javascript`, Normal 등급, 외부 세션이 TS/JS 계열을 소유하는 동안 그 서비스의 탐색 공급자도 모두 제외(공급자 집합에서 빠지고 요청을 보내지 않음).
3. 스레드: 탐색 요청은 같은 작업 스레드의 큐에 `Job::Query`(닫힌 작업)로 들어갑니다. 요청의 취소 신호가 켜졌거나 응답 쪽이 닫혔으면 실행하지 않고, 실행 뒤에도 취소면 응답을 버립니다(기존 내장 서비스와 같은 거절 규칙). 결과가 오면 작업 스레드가 repaint를 요청합니다.

## 4. 구현

- `resources/typescript/host.js`: `completions`·`completionDetails`·`signatureHelp`·`quickInfo`·`documentHighlights`·`definition`·`references`(tsWorker.js 호출 그대로, lib 파일·응답 없음은 `null`).
- `APP/editor-typescript.rs`
    - 문서 동기화 기준을 상태가 매기던 버전에서 (문서 id, revision)으로 바꿨습니다. 엔진이 동기화한 snapshot을 (언어, 파일 이름)별로 들고 있어, 탐색 요청이 tick보다 먼저 와도 그 revision으로 갱신한 뒤 답합니다. 정의·참조 위치 변환도 이 snapshot으로 합니다(원본이 응답 파일의 현재 모델로 위치를 바꾸는 것과 같음).
    - `Client`(`State::client`): 작업 스레드 큐와 정지 언어 집합. `applies`는 언어·정지·Normal·파일 또는 untitled를 봅니다.
    - 어댑터: 완성(`CompletionItem`: text edit 범위, 종류 표, deprecated tag, sortText, plain text, `data`에 offset), 세부(`CompletionDetail`), signature(`lsp_types::SignatureHelp`), hover(`HoverPart`, 빈 내용 제외), 하이라이트(`Option<Vec<Highlight>>`, 응답 없음은 `None`), 위치(파일 문서 target의 `editor_locations::Group`).
    - 공급자 identity `provider()` 하나(TS·JS 공용), 트리거 상수 `COMPLETION_TRIGGERS`·`SIGNATURE_TRIGGERS`.
- 앱 연결(`domains/editor.rs` `reconcile_builtin_json`이 매 tick 뒤 `client()`를 `editor_completion.typescript`와 `LspBridge::set_typescript`에 넣고, `clear_builtin_json`이 비웁니다)
    - 완성: `APP/editor-completion-typescript.rs`(새 파일). `supply`가 JSON·CSS·HTML 다음으로 TS 내장 그룹(`json::Pending`, ORDINAL은 같은 내장 자리)을 시작합니다. 트리거 `.`는 `Provider::triggers`. resolve는 `Provider::detail`·`documentation`이 초점 후보를 물을 때 한 번 보내고(`(offset, label)` 키), `poll_supply`가 받아 세부 패널에 detail·markdown 문서로 씁니다.
    - hover·signature: `APP/editor-documentation-typescript.rs`(새 파일). `providers()`에 TS identity, `Provider::request`가 `supply_typescript`로 hover(기존 내장 `Pending`)나 signature(새 `SignaturePending`)를 시작, `poll_builtin`이 signature 결과를 `PreparedSignature`로 바꿉니다. 트리거는 TS가 답하는 문서면 `(` `,`.
    - 하이라이트: `APP/editor-highlights.rs` `Builtin::TypeScript`·`accept_typescript`(Write는 `WRITE_KIND`, Text는 0). 응답 없음·오류는 기존 `accept_builtin` 오류 경로 = 텍스트 공급자.
    - 정의·참조: `APP/lsp.rs` `location_providers`에 TS identity(Definition·References), `symbol_locations`가 요청 시점에 TS 작업을 보내고 `Command::SymbolLocations`에 그 receiver를 실어 `lsp-symbol-locations.rs`가 LSP·CSS 그룹 뒤에 합칩니다(target은 기존과 같은 유효성·파일 경로 검사).
- 범위 밖 최소 수정: `LspBridge`에 필드를 더해 테스트의 구조체 리터럴 3곳(`lsp-status.rs` 2, `lsp-diagnostics-tests.rs` 1)에 `typescript: None`(macOS)을 넣었습니다.

## 5. 원본과 다르게 둔 점(근거)

1. lib 파일 정의·참조: 원본은 `file:///lib.*.d.ts` 모델을 만들어 peek에는 보이지만 이동하면 없는 경로 열기 오류가 납니다(`SPEC` 2.9, 영역 문서 E6 8번). native는 "열지 않음"으로 정해 lib 위치를 결과에서 뺍니다. oracle의 `definition lib` 1건이 이 차이이며 검사가 그 수(1)를 확인합니다.
2. untitled 문서 안 위치: native 위치 target이 파일만 받으므로(CSS 내장과 같은 규칙, `lsp-symbol-locations.rs`의 파일 경로 검사) untitled 안 정의·참조는 빠집니다. untitled에서 파일 문서로 가는 정의는 그대로입니다.
3. resolve 합치기: 원본은 결과 전체를 항목에 덮어쓰지만 native는 detail·문서만 씁니다. label·kind는 `getCompletionEntryDetails`가 같은 이름·종류를 돌려주므로 화면 차이가 없고, 이미 계산된 후보 모델(점수·정렬)을 바꾸지 않기 위해서입니다.
4. signature triggerReason: native 요청에는 트리거 문맥이 없어 원본 표를 이렇게 재구성했습니다. 명령(키보드)은 `invoked`, 보이는 동안의 재요청은 `retrigger`(직전 글자가 `(` `,`면 그 글자), 처음 요청은 직전 글자가 `(` `,`면 `characterTyped`, 아니면 `invoked`. TypeScript는 `characterTyped`일 때만 트리거 글자를 쓰므로 결과가 원본과 같습니다(oracle 6사례로 각 이유 확인).
5. 가상 diff 문서: 탐색 공급자는 JSON·CSS·HTML 내장과 같이 파일·untitled만 받습니다(영역 문서 (d) 2번). 심볼은 앞 묶음대로 가상 문서도 받습니다.
6. hover 빈 내용: 원본은 빈 markdown을 그릴 때 건너뛰므로 native는 변환할 때 뺍니다(문서 없는 hover는 코드 블록 1개).

## 6. 검증

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-30-typescript-navigation-oracle.mjs` | 35사례 생성(`tests/fixtures/typescript-navigation-oracle.rs`): 원본 `TypeScriptWorker`와 `languageFeatures.js`의 `SuggestAdapter`·`SignatureHelpAdapter`·`QuickInfoAdapter`·`DocumentHighlightAdapter`·`DefinitionAdapter`·`ReferenceAdapter`·`LibFiles`를 그대로 실행, 단어는 Monaco TypeScript `wordPattern`. 중간에 사례 2번 수정(전역 `origin`이 DOM `origin: string`이라 멤버 완성이 안 되어 `anchor`로, 큰 전역 목록 하나를 숫자 멤버로) |
| `cargo check --quiet ... taide-native-app --lib` / `--all-targets` | 오류 0. 1차 `--all-targets`에서 `LspBridge` 테스트 리터럴 3곳 필드 누락 → 추가 → 오류 0, 새 경고 0(기존 `zen.rs` unused mut, `fixture_with_emmet_peek` 등 그대로) |
| `cargo test ... --lib -- editor_typescript::tests::원본_어댑터 --test-threads=2` | 1/1 통과(2.0초) |
| `cargo test ... --lib -- typescript_tests --test-threads=2` | 1차 5 통과·1 실패: 새 하이라이트 검사의 기대 offset을 `"total ="`로 찾아 선언 줄을 잡은 검사 결함(앱 결과 `[181..186, 192..197, 200..205]`가 맞음) → `"\ntotal ="`로 수정 → 단독 재실행 1/1 통과 |
| 관련 회귀(`typescript javascript_core editor_completion editor_documentation editor_highlights editor_locations symbol_location lsp_symbol lsp_status lsp_diagnostics json_tests css_tests html_tests string_audit snippet_host application_startup_tests diff_tests`, 휴지통 3개 skip) | 231/231 통과(34.9초) |
| `cargo fmt ... -- --check` | 바꾼 파일의 줄바꿈 차이 → `cargo fmt` 적용(`git status`로 이 lane 파일만 바뀐 것 확인) → 다시 `--check` 통과 |
| fmt 뒤 `cargo test ... --lib -- typescript javascript_core ts_diff_탭 string_audit --test-threads=2` | 17/17 통과(13.7초) |

- 검사 목록
    - `[C]` `editor_typescript::tests::원본_어댑터_oracle과_완성_세부_signature_hover_하이라이트_정의_참조가_같다`: TS 3파일(파일 2·untitled 1)·JS 1파일을 한 엔진에 동기화하고 35사례를 원본 어댑터 결과와 비교. 멤버·전역(1,014항목)·문자열 literal(replacementSpan)·untitled 완성, deprecated 멤버·getter·method·`@param`/`@returns`/`@deprecated` 태그 함수·키워드 세부와 없는 이름, signature 6가지 이유(여는 괄호·쉼표·overload retrigger·내용 변경·호출 밖 invoked·묶음 괄호 characterTyped는 없음), hover 5사례(태그·비BMP 상수·getter·키워드 없음·공백 없음), 하이라이트 3사례(Write/Text·속성·없음), 정의 5사례(교차 파일·overload·같은 파일·lib 제외·없음), 참조 2사례, JS 완성·signature·hover.
    - `[A]` `실제_app_ts_파일은_외부서버없이_완성_세부_hover_signature_하이라이트를_공급한다`: 공급자 집합이 TS identity 하나, `total` 하이라이트 3곳(두 쓰기는 같은 색, 읽기는 다른 색), `scale` hover 범위와 그려진 `(method) Point.scale(by: number): Point`·`Scales the point.`, `.` 입력만으로 TS 그룹 후보 3개(`scale` Function, `x`·`y` Field), 초점 후보 resolve 결과와 세부 패널에 그려진 detail·문서, Tab 수락 `anchor.scale`, `(` 입력만으로 signature `scale(by: number): Point`, 디스크 불변, undo로 원문, `on_exit` 뒤 감독 작업 0.
    - `[A]` `실제_app_ts_정의_참조_peek_완성과_untitled_readonly_large_조건을_따르고_peek_닫힘이_완성을_취소한다`: 참조 peek 3곳(선언·두 호출), 정의 peek 1곳(선언), peek 안 `toFix` 완성에 `toFixed`, peek 닫힘이 진행 중 완성 요청을 취소, readonly는 hover 공급자 유지, Large는 hover·정의 공급자 없음, untitled TS hover 범위와 완성, 종료 뒤 감독 작업 0.
    - `[A]` 기존 `실제_app_vtsls_세션이_typescript를_소유하는_동안_내장_서비스를_모두_멈추고_끝나면_다시_공급한다`에 단언 추가: 세션 동안 `LspBridge::typescript`가 없고 hover 공급자에 TS identity가 없음, 세션이 끝나면 둘 다 돌아옴.
- 실제 앱 경로: `main.rs` → `NativeApplication` → `logic` → `reconcile_builtin_json`(tick 뒤 client 설치) → `ui` → `show_editor`의 완성·문서·하이라이트·위치 공급자 → `editor_typescript::Client` → 작업 스레드 → 결과 poll(`poll_supply`·`poll_builtin`·하이라이트 `poll_builtin`·LSP worker의 위치 응답). 실제 App 검사 2건이 이 경로를 프레임으로 지납니다.

## 7. 남은 범위

- editor-57(partial): rename(`RenameAdapter`)·범위 포맷(`FormatAdapter`, `FormatHelper._convertOptions`)·onType(`;` `}` `\n`)·code action(`CodeActionAdaptor`)·inlay hint(`InlayHintsAdapter`) — ts-service 3/3. editor-32·49도 그때 닫습니다.
- 테스트 부채
    1. 교차 파일 정의·참조의 실제 App 검사: crate oracle(`definition cross file`, `references cross file`)로만 확인했습니다. 재현 조건은 두 TS 파일 탭을 함께 연 상태의 F12, 생략 이유는 실제 App 고정 장치가 파일 하나만 여는 구조이고 위치 변환은 같은 경로(엔진의 동기화 snapshot)라서, 남은 위험은 다른 파일 탭이 아직 동기화되기 전(첫 tick 전)이면 그 파일 위치가 빠지는 것, 실행 시점은 3/3의 rename(교차 파일 편집) 검사와 함께.
    2. JavaScript 서비스의 실제 App 탐색 검사: oracle 3사례로만 확인. 같은 코드 경로(언어만 다름)라 생략, 실행 시점은 3/3 공통 `[A]`.
    3. 첫 요청 지연: 프로그램을 처음 만드는 요청(약 0.9초)이 hover·완성이면 그동안 "Loading..." 상태가 길어집니다. 원본 worker도 같으나 체감은 재지 않았습니다(실기 P23·P24와 함께).
    - 갱신(리뷰 반영): 부채 1 중 교차 문서 정의는 3/3 묶음의 rename 검사(untitled에서 파일로 가는 정의 peek)로 실제 App에서 확인했고, 교차 문서 참조는 여전히 crate oracle뿐입니다(같은 위치 변환 경로). 부채 2는 `[A]` `실제_app_js_파일은_javascript_서비스로_hover_완성_정의_참조와_메뉴_포맷을_공급한다`(JS hover·`.` 완성·참조 3곳·정의 1곳)로 닫았습니다(`2026-11-30-native-lane-ts-service-edits.md` 8절).
