# native lane ts-service — edits 묶음(editor-57, editor-49, editor-32)

> 작성일: 2026-11-30 · lane ts-service(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ts-service`, 브랜치 `lane/ts-service`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/ts-service`)
> 근거: 메인 채택 결정(lane 지시 1~4), 앞 묶음 QA `2026-11-30-native-lane-ts-service-engine-symbols.md`·`2026-11-30-native-lane-ts-service-navigation.md`, 영역 문서 `11-remaining-editor-preview.md` 3.4(editor-32)·3.6(editor-49)·3.7 E6(editor-57).
> 시작 시 `git status`: 앞 묶음(engine-symbols, navigation) 작업자의 미커밋 변경과, 이 묶음의 엔진 단계(host 편집 함수·`Engine` 편집 질의·oracle 생성기·fixture·crate 검사)가 이미 있었습니다. 유지하고 이어서 앱 연결·실제 App 검사·문서를 했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-57 | partial | complete | E6 남은 공급자(범위 포맷·onType·rename·quick fix·inlay hint)를 붙여 TS/JS 내장 서비스의 원본 공급자 목록(`tsMode.js` 30-107)이 모두 연결됐습니다. 남은 것은 배치 31 신뢰성 게이트(regex backtracking·전체 App 준비·OS 감시 RPC 지연, `20-gates-31-33.md` 35-36행)와 실기·성능·출시·전환 게이트(서명 번들 JIT 속도 P23·P24 포함)뿐입니다 |
| editor-49 | partial | complete | TS/JS 문서·선택·저장 포맷(범위 공급자). 남은 것은 실기·성능·출시 게이트 |
| editor-32 | partial | complete | TS/JS 입력 포맷(`;` `}` `\n`)과 붙여넣기 포맷. 남은 것은 실기·성능·출시 게이트 |

## 2. 원본 동작 근거

- 어댑터(`node_modules/monaco-editor/esm/vs/languages/features/typescript/languageFeatures.js`)
    - `FormatHelper._convertOptions` 697-723: `ConvertTabsToSpaces`·`TabSize`·`IndentSize`는 넘겨받은 옵션, `IndentStyle` 2(Smart), `NewLineCharacter` `"\n"`, 나머지 고정 값.
    - `FormatAdapter` 724-754: `canFormatMultipleRanges = false`, 범위의 offset으로 `getFormattingEditsForRange`. 문서 포맷 공급자는 등록하지 않아(`tsMode.js` 79-81 `registerDocumentRangeFormattingEditProvider`만) 문서 포맷·저장 포맷도 전체 범위로 이 공급자를 씁니다.
    - `FormatOnTypeAdapter` 755-777: `autoFormatTriggerCharacters` `;` `}` `\n`, 입력 뒤 위치의 offset으로 `getFormattingEditsAfterKeystroke`.
    - `CodeActionAdaptor` 778-839: 포맷 옵션은 `model.getOptions()`, `errorCodes`는 넘겨받은 marker의 code, `getCodeFixesAtPosition`, 새 파일을 만드는 수정 제외, kind `quickfix`, 편집은 모두 요청 모델. 넘겨받는 marker는 standalone 등록 래퍼가 그 모델 marker 중 `Range.areIntersectingOrTouching`인 것만 고릅니다(`editor/standalone/browser/standaloneLanguages.js` 402-416). 등록에 `providedCodeActionKinds`가 없어 모든 code action 요청에 질의됩니다.
    - `RenameAdapter` 840-896: `getRenameInfo({ allowRenameOfImportPath: false })`가 거절하면 `rejectReason`, 파일 이름 바꾸기는 예외, `findRenameLocations(false, false, false)`의 각 위치를 그 파일 모델의 편집으로(`versionId` 없음).
    - `InlayHintsAdapter` 897-936: `provideInlayHints(file, start, end)`, 종류 `Parameter`/그 밖 `Type`.
- worker(`tsWorker.js` 245-326): lib 파일 요청은 빈 결과·거절 사유, code fix와 inlay hint는 예외를 빈 배열로, inlay hint 선호값은 `inlayHintsOptions`(TAIDE는 설정하지 않으므로 `{}` → 원본도 힌트 0개, oracle 2사례).
- 소비자 쪽 규칙
    - rename: `editor/contrib/rename/browser/rename.js` 50-110(`resolveRenameLocation`이 없는 공급자면 커서 단어가 범위), 241-244(`rejectReason`은 `notificationService.info`, standalone은 `console.log`뿐: `standaloneServices.js` 195-219), 247-266(입력 확정 뒤 bulk edit).
    - quick fix: 명시 호출에서 범위에 수정이 없으면 커서 줄의 marker 끝 위치로 다시 묻는 동작(`codeActionModel.js`), native LSP 경로의 같은 규칙(`APP/lsp-editor-code-actions.rs` `query` 288-379)을 따릅니다.
    - TAIDE 설정: `src/features/editor/code-editor.tsx` 299-300(`formatOnType`·`formatOnPaste`), 진단 syntax만·inlay 선호값 없음(`src/shared/lib/monaco/builtin-typescript.ts`), 외부 세션 정지(`src/shared/lib/monaco/builtin-typescript-mode.ts`).

## 3. 메인 채택 결정의 적용

1. 엔진·자원: 앞 묶음 그대로(시스템 JavaScriptCore, Monaco 번들 TypeScript 5.9.3, gzip 자원). Cargo.toml·Cargo.lock 변경 없음.
2. 정책: 대상 언어 `typescript`·`javascript`, Normal 등급, 외부 세션이 TS/JS 계열을 소유하는 동안 편집 공급자 4종(포맷·rename·code action·inlay hint)도 공급자 집합에서 빠지고 요청을 보내지 않습니다.
3. 스레드: 편집 요청도 같은 작업 스레드 큐의 `Job::Query`입니다. 요청의 취소 신호(포맷 `Request::is_cancelled`, rename·code action·inlay 요청의 `cancelled`)가 켜졌거나 응답 쪽이 닫혔으면 실행하지 않고, 결과가 오면 작업 스레드가 repaint를 요청합니다.

## 4. 구현

- 엔진 단계(이미 있던 것, 확인과 재생성만): `resources/typescript/host.js` `formatRange`·`formatOnType`·`renameInfo`·`renameLocations`·`codeFixes`·`inlayHints`(tsWorker.js 호출 그대로), `APP/editor-typescript.rs` `Engine::format`(범위는 `editor_css::format_ranges`로 합친 범위마다), `rename`, `code_fixes`, `inlay_hints`. oracle 생성기 `docs/utils/2026-11-30-typescript-edits-oracle.mjs`(원본 `TypeScriptWorker`와 `languageFeatures.js`의 `FormatAdapter`·`FormatOnTypeAdapter`·`RenameAdapter`·`CodeActionAdaptor`·`InlayHintsAdapter`·`DiagnosticsAdapter._convertDiagnostics`를 그대로 실행) → `tests/fixtures/typescript-edits-oracle.rs` 25사례.
- 앱 연결(이번)
    - 포맷(`APP/editor-formatting.rs`): `State.typescript`(매 tick `reconcile_builtin_json`이 넣고 `clear_builtin_json`이 비움), `State::is_eligible`(JSON·CSS·HTML 내장 또는 TS 서비스가 답하는 문서). `tick_native`·`tick_native_saves`는 TS 문서면 차단 작업 대신 `Client::format`으로 보내고, `begin_with_input`의 내장 onType 거절은 "TS 서비스가 답하고 글자가 `ON_TYPE_TRIGGERS`일 때"만 통과합니다. 저장 포맷·명령 활성 판단(`domains/editor.rs` 3곳, `application.rs` 1곳)은 `is_eligible`을 씁니다. 비macOS는 `TypeScript = Infallible`로 같은 코드가 컴파일됩니다.
    - rename(`APP/editor-rename-controller.rs`): 내장 공급자에 `LspBridge::typescript_provider`. 준비는 CSS·HTML 내장과 같은 커서 단어(`resolveRenameLocation` 없음과 같음). 확정은 `LspBridge::typescript_rename` → 작업 스레드 → `poll`의 `poll_computing`이 대상 문서(가상 diff 문서 제외)의 revision·읽기 전용을 모두 먼저 확인한 뒤 문서마다 `apply_text_edits`(요청 문서만 보기 선택을 옮김). 거절 사유는 `log::info!`. 결과 타입 `editor_rename::Outcome`은 플랫폼 중립이라 컨트롤러에 cfg가 없습니다.
    - code action(`APP/editor-code-actions-controller.rs`, `lsp.rs`): `code_action_providers`가 세션 공급자(기존 함수, 이름만 `session_code_action_providers`) + TS identity(Normal·쓰기 가능). `query`가 TS 문서면 `LspBridge::typescript_code_actions`(작업 스레드에서 범위 수정, 명시 quick fix이고 없으면 커서 줄 marker 끝에서 재조회·제목 중복 제거)를, 아니면 기존 LSP 요청을 보냅니다. 후보를 고르면 resolve 없이 `begin_apply` 뒤 요청 문서에 한 번 적용합니다. `poll`은 적용을 위해 `&mut EditorStore`를 받습니다(`application.rs` 호출 1줄).
    - inlay hint(`lsp.rs`, `APP/lsp-editor-inlay-hints.rs`): `inlay_hint_providers`에 TS identity, `inlay_hints`가 TS receiver를 `Command::InlayHints(request, builtin)`로 worker에 보내 LSP 그룹 뒤에 `(identity, hints)` 그룹으로 합칩니다(위치 공급의 `Builtin`과 같은 구조).
    - 결함 수정(`APP/editor-locations.rs` `accept`): untitled 문서에서 온 정의·참조 응답을 `DocumentNotOpen`으로 버려 상태줄에 "native symbol locations: DocumentNotOpen"이 뜨던 것을, untitled 모델 URI(`diagnostics::resource`)로 가장 가까운 대상을 고르게 고쳤습니다. 앞 묶음 QA의 "untitled에서 파일 문서로 가는 정의는 그대로" 주장은 crate oracle로만 확인된 것이었고 실제 App에서는 실패했습니다(아래 6절 검증 로그).
- 범위 밖 최소 수정: `application.rs` 2줄(명령 활성의 `is_eligible`, code action `poll(&mut self.store, ..)`), 테스트 전용 `editor_rename_controller::Controller::is_computing_builtin`.

## 5. 원본과 다르게 둔 점(근거)

1. rename 대상 중 가상 diff 문서는 바꾸지 않습니다. 원본은 diff 모델(`inmemory://model/<n>`)도 같은 TS 프로그램에 있어 diff 화면의 내용만 바뀌는 편집이 생길 수 있는데, native diff 문서는 Git 내용의 표시용이라 뺐습니다.
2. rename 적용 전에 모든 대상 문서의 revision과 읽기 전용을 확인하고, 하나라도 맞지 않으면 아무 문서도 바꾸지 않고 `editor.workspaceEditApplyFailed`로 알립니다. 원본 편집은 `versionId`가 없어 확인 없이 적용됩니다. undo는 문서마다 한 번입니다.
3. code fix 중 다른 파일을 고치는 수정은 뺍니다. 원본은 `change.fileName`과 상관없이 모든 편집을 요청 모델에 적용하는 결함이 있습니다(778-839). syntax 진단만 쓰므로 실제로 나오는 수정은 같은 파일입니다(oracle 5사례).
4. code action에 넘기는 marker는 요청 시점의 syntax 진단을 다시 계산한 것입니다. 원본은 게시된 marker(편집 뒤 500ms 지연)를 씁니다. 같은 문서 revision이면 같은 marker입니다.
5. 읽기 전용 문서에는 code action 공급자가 없습니다(기존 native 규칙, Monaco도 읽기 전용 편집기에서 code action을 켜지 않음). 포맷·rename은 공급자는 있고 시작 단계에서 `ReadOnly`로 거절합니다(기존 규칙).
6. inlay hint는 기존 native 규칙대로 파일 문서만 요청합니다. TAIDE 설정에서 원본 결과가 항상 비어 있어 화면 차이는 없습니다.
7. TS 포맷은 내장 포맷의 차단 작업 한도(`MAX_BUILTIN_ACTIVE`)를 쓰지 않습니다. 작업 스레드 하나가 순서대로 처리하기 때문입니다.
8. 엔진 내부 오류는 앞 묶음과 같이 오류 알림(`operation_error`)으로 냅니다. 원본은 콘솔에만 남습니다.

## 6. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet ... --lib -- editor_typescript::tests --test-threads=2` (시작 상태 확인) | 7/7 통과(5.4초). 이때 lib 경고로 `Client::format`·`rename`·`code_fixes`·`inlay_hints`, `ON_TYPE_TRIGGERS`, `MODEL_DEFAULT_INDENT` 미사용이 보여 앱 연결이 남은 것을 확인 |
| `cargo check --quiet ... --all-targets` (앱 연결 뒤) | 오류 0, 새 경고 0. 남은 경고는 모두 기존(`editor-code-actions.rs` `is_applying` 테스트 전용, `editor-colors.rs` `show_or_focus_standalone`, `zen.rs` unused mut, `fixture_with_emmet_peek`) |
| `cargo test ... --lib -- typescript_tests --test-threads=2` 1차 | 9 통과·1 실패: vtsls 검사에 더한 "세션 동안 편집 공급자 제외" 단언을 세션이 끝난 뒤 위치에 둔 검사 배치 결함 → 세션 안으로 옮김 → 단독 재실행 1/1 통과 |
| 관련 회귀 1(`typescript javascript_core formatting rename code_actions inlay_hints css_tests html_tests json_tests startup string_audit lsp_status lsp_diagnostics symbol_location`, 휴지통 3개 skip) | 125/125 통과(36.6초) |
| `cargo fmt ... -- --check` | 이 lane 파일 5개의 줄바꿈 차이 → `cargo fmt` → `git status`로 다른 파일 변경 없음 확인 → `--check` 통과 |
| rename 검사에 교차 문서 정의 peek 추가 뒤 `-- typescript` | 1차 컴파일 오류(`fixture.path`가 `String`) → `Path::new` → 2차 16 통과·1 실패: untitled 정의 요청이 상태줄 "native symbol locations: DocumentNotOpen"(실제 결함) → `editor-locations.rs` 수정 → 단독 재실행 1/1 통과 |
| 관련 회귀 2(1의 필터 + `locations diff_tests`, `startup`·`symbol_location` 대신 `locations`) | 140/140 통과(36.9초) |
| `cargo fmt ... -- --check`, `cargo check --quiet ... --all-targets` (최종) | 통과, 오류 0·새 경고 0 |
| `bun docs/utils/2026-11-30-typescript-edits-oracle.mjs` (재생성) | 25사례, fixture 10,170 bytes로 이전과 같은 크기·같은 결과(crate 검사는 이 내용으로 통과) |

- 검사 목록
    - `[C]` `editor_typescript::tests::원본_어댑터_oracle과_포맷_입력포맷_rename_quick_fix_inlay_hint가_같다`: TS 4문서(파일 3·untitled 1)·JS 1문서, 25사례 — 문서 포맷(공백 4·탭 2 옵션), 범위 포맷 2, onType 4(`;` `}` `\n`, 비BMP 문자열 줄), JS 문서 포맷·onType, untitled 포맷, rename 7(교차 파일, 한글 식별자, untitled 매개변수, 선언 키워드 위치, literal 거절, lib 거절, JS), code action 5(marker 위·시작·끝·밖·marker 없음), inlay hint 2(TS·JS, 모두 빈 결과).
    - `[A]` `실제_app_ts_파일은_외부서버없이_문서_선택_입력_붙여넣기_저장_포맷을_공급한다`: 팔레트 문서 포맷 `let x = 1;\nif (x) { x++ }\nconst spaced = 2;\n`·undo, 선택 포맷(첫 줄만), `}`·`;`·Enter 입력 포맷(각 undo 1회로 입력만 남음), 붙여넣기 포맷·undo, 저장 포맷(디스크 내용), 상태줄 오류 없음, `on_exit` 뒤 감독 작업 0. 기대 문장은 oracle의 같은 문장 사례(`let x=1;`·`if(x){x++}`·`const  spaced  =  2;`) 결과입니다.
    - `[A]` `실제_app_ts_f2_rename은_열린_ts_문서를_함께_바꾸고_lib_이름은_거절한다`: 파일 + untitled TS 문서. untitled의 `add` 정의 peek가 파일의 선언 위치 하나, F2 `plus`로 두 문서가 함께 바뀌고(디스크 불변) 문서마다 undo 1회, `Math` F2는 거절되어 두 문서 불변·상태줄 오류 없음, 종료 뒤 감독 작업 0.
    - `[A]` `실제_app_ts_빠른수정은_syntax_marker의_수정을_적용하고_inlay_hint와_readonly_large_조건을_따른다`: ⌘. 메뉴가 `Change ';' to ','` 하나, Enter로 적용·undo 1회, marker 밖(같은 줄 시작)에서는 근처 재조회에도 수정이 없어 "No code actions available"(oracle 'marker 끝'·'밖' 사례와 같음), inlay 공급자 = TS identity 하나·요청 생성, 공급자 4종 판정: 파일 `[true;4]`, 읽기 전용 `[true, true, false, true]`, Large `[false;4]`.
    - `[A]` `실제_app_js_파일은_javascript_서비스로_문서_포맷과_f2_rename을_공급한다`: `.js` 문서 포맷(oracle 'javascript document format' 결과)·undo, F2 `triple` → `thrice`(oracle 'javascript rename')·undo.
    - `[A]` 기존 `실제_app_vtsls_세션이_typescript를_소유하는_동안_내장_서비스를_모두_멈추고_끝나면_다시_공급한다`에 단언 추가: 세션 동안 편집 공급자 4종이 모두 없고, 끝나면 모두 돌아옴.
- 실제 앱 경로: `main.rs` → `NativeApplication` → `logic` → `reconcile_builtin_json`(TS client를 `editor_formatting`·`LspBridge`에 설치) → `poll_native_formatting`(포맷 결과)·`editor_rename.poll`·`editor_code_actions.dispatch/poll` → `ui` → `show_editor`의 입력 포맷 입력·F2·⌘.·inlay observe → `editor_typescript::Client` → 작업 스레드. 실제 App 검사 5건이 이 경로를 프레임으로 지납니다.
- 실행하지 않은 검사: UI crate·taide-model을 바꾸지 않아 remote-web wasm 확인과 UI 하네스는 대상이 아닙니다. 필터 없는 앱 전체 테스트는 메인 병합 게이트 몫입니다.

## 7. 남은 범위

- editor-57·49·32: 기능은 닫혔고 게이트만 남습니다(1절).
- 관찰(범위 밖, 기존): 편집기 우클릭 메뉴의 "Format Document/Format Selection" 표시 조건(`APP/editor-context-menu.rs` 330-335)이 LSP 포맷 공급자만 봐서, JSON·CSS/SCSS·HTML·TS/JS 내장 포맷만 있는 문서에서는 메뉴 항목이 보이지 않습니다. Monaco는 범위 포맷 공급자만 있어도 표시합니다. 키·팔레트·저장 경로는 동작합니다. 모든 내장 언어에 걸친 기존 동작이라 이번에 바꾸지 않았습니다.
- 테스트 부채
    1. rename 대상 중 다른 문서가 오래됐거나 읽기 전용일 때 전체 거절: 재현 조건은 rename 계산 중 다른 TS 탭을 편집하거나 읽기 전용 TS 문서가 대상에 있는 경우, 생략 이유는 작업 스레드 응답 전 다른 문서를 바꾸는 시점 고정이 어렵고 거절 경로가 `apply_documents`의 앞단 확인 한 곳이라, 남은 위험은 그때 오류 알림이 뜨고 아무것도 바뀌지 않는 것(원본은 적용), 실행 시점은 rename 관련 결함 보고 시.
    2. JavaScript 서비스의 실제 App 탐색(hover·완성) 검사: 편집(포맷·rename)은 이번 JS `[A]`로 같은 `Client` 경로를 확인했고, 탐색은 oracle 3사례뿐입니다. 실행 시점은 실기 점검과 함께.
    3. 섞인 줄바꿈(CRLF·LF 혼합) 문서의 포맷·rename 위치(1/3 묶음 부채 1): 순수 CRLF 파일은 원본 모델도 CRLF 텍스트를 보내 offset이 같고, 차이는 원본이 혼합을 모델 EOL로 정규화하는 경우뿐이라 이번에도 생략했습니다. 남은 위험은 그 파일에서 편집 위치가 줄 끝 문자 수만큼 어긋나는 것, 실행 시점은 혼합 줄바꿈 보고 또는 실기 점검.
    4. 첫 편집 요청 지연(프로그램 생성 약 0.9초)과 서명 번들 JIT 제한 속도: 실기 P23·P24.

## 8. 수정(ts-service lane 리뷰 반영)

리뷰 결과는 차단 0건, 과대 판정 3건, 비차단 11건이었습니다. 각 항목을 실제 코드로 확인했습니다.

### 8.1 과대 판정 처리

1. complete의 의미(editor-57·16·32·49·git-42): 근거를 보강했습니다. 이 lane의 complete는 기능 완료(구현 + 실제 앱 경로 + 해당 동작 자동 검사)만 뜻합니다. editor-57이 이전에 partial로 둔 사유 중 regex backtracking·전체 App 준비·OS 감시 RPC 지연(배치 31 신뢰성 게이트, `20-gates-31-33.md` 35-36행)과 실기·성능·출시·전환 게이트(P23·P24 서명 번들 JIT 속도 포함)는 해소된 것이 아니라 배치 31~33 게이트로 분리해 둔 것입니다. 기능표 다섯 행의 문구를 이 뜻으로 고쳤습니다.
2. 실제 App 검사가 없던 세 근거: 검사를 더해 부채를 닫았습니다.
    - (a) JavaScript 서비스의 hover·완성·정의·참조: `[A]` `실제_app_js_파일은_javascript_서비스로_hover_완성_정의_참조와_메뉴_포맷을_공급한다`. `.js` 파일에서 hover 공급자 집합이 TS identity 하나, `triple` 호출 hover 범위와 그려진 `function triple(a: number): number`(navigation oracle 'javascript hover'와 같은 내용), 참조 peek 3곳(선언·두 호출), 정의 peek 1곳(선언), `[1, 2]` 뒤 `.` 입력만으로 TS 그룹 후보에 `concat`·`filter`(oracle 'javascript completion'의 배열 멤버), 디스크 불변, 종료 뒤 감독 작업 0. 이 검사로 7절 테스트 부채 2와 navigation 묶음 부채 2를 닫습니다.
    - (b) Large 등급 제외의 실제 요청 경로: `[A]` `실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다`. 열린 `.ts` 파일을 `observe_file`로 Large(쓰기 가능)로 바꾸면 TS 상태의 심볼·진단 대상에서 빠지고 내장 심볼·Problems가 사라지며, 그 문서에서 hover 명령은 요청을 만들지 않고, 명시 완성 호출은 끝난 뒤에도 TS 그룹이 없고, F2는 준비·계산 상태를 만들지 않으며, 팔레트의 Format Document 행은 비활성입니다. 같은 문서를 Normal로 되돌리면 심볼·진단이 다시 오고 hover가 `Kept` 범위를 돌려줍니다(양성 대조). engine-symbols 묶음 부채 2를 닫습니다.
    - (c) CRLF·LF 혼합 문서: `[A]` `실제_app_ts_섞인_줄바꿈_문서의_진단_심볼_포맷_rename_위치는_원문_줄바꿈과_맞는다`. 한 파일에 `\r\n`과 `\n`이 섞인 문서에서 syntax marker가 원문 byte의 `;` 한 글자(1109), 문서 심볼 `add`·`again`의 byte 범위가 원문 선언 범위, 팔레트 문서 포맷 결과가 각 줄은 oracle 같은 문장 결과(`let x = 1;`·`if (x) { x++ }`·`const spaced = 2;`)이고 줄 끝은 원문 그대로, F2 rename이 세 `add`를 모두 `plus`로 바꾸고 undo 1회로 원문입니다. 7절 부채 3과 engine-symbols 부채 1을 닫습니다. 원본은 혼합 줄바꿈을 모델 EOL로 정규화하고 native는 원문 줄바꿈을 유지하는 차이(engine-symbols 7절 6번)는 그대로이고, 이 검사는 그 상태에서 위치가 어긋나지 않음을 확인합니다.
3. 우클릭 메뉴 Format Document/Format Selection(editor-49·32): 실제 결함으로 확인해 고쳤습니다.
    - 원본 근거: `editor/browser/widget/codeEditor/codeEditorWidget.js` 1776-1777. `hasDocumentFormattingProvider`는 문서 포맷 공급자 또는 범위 포맷 공급자가 있으면 참, `hasDocumentSelectionFormattingProvider`는 범위 포맷 공급자가 있으면 참입니다. TS 모드는 범위 공급자만 등록하므로(`tsMode.js` 79-81) 두 메뉴 항목이 모두 보입니다. JSON·CSS·HTML 모드도 문서·범위 포맷 공급자를 등록합니다.
    - 재현: 새 `[A]` 2건(`실제_app_ts_본문_메뉴는_내장_포맷의_문서_선택_포맷을_보이고_실행하며_json_내장_포맷도_같다`, JS 검사의 메뉴 단언)이 수정 전 코드에서 "Format Document"가 메뉴에 없어 실패했습니다(아래 8.3 1행).
    - 원인: `APP/editor-context-menu.rs` `conditions`가 `lsp.formatting_providers`(세션 공급자)만 봤습니다.
    - 수정: 같은 함수에서 내장 포맷 조건(`editor_formatting::is_native_eligible(snapshot) || lsp.typescript_provider(snapshot).is_some()`)을 문서·범위 포맷 조건에 더했습니다. 이 조건은 `editor_formatting::State::is_eligible`과 같습니다(`is_eligible` = `is_native_eligible || client.applies`, `typescript_provider` = `client.applies`, 두 client는 `reconcile_builtin_json`이 같은 tick에 같은 값으로 넣음). `editor_formatting` 상태를 직접 넘기려면 공유 파일(`application.rs` `AppSurfaces`, `domains/editor.rs`, `editor-locations.rs`)의 `Environment` 생성 세 곳에 필드를 더해야 해서 이 방법을 골랐습니다. 메뉴 실행은 기존 `run_editor_context_menu` → `Run::FormatEditor` → `request_editor_formatting`이고 내장 분기는 이미 `is_eligible`을 씁니다. 읽기 전용 문서는 UI 메뉴가 수정 묶음 전체를 숨기는 기존 규칙 그대로입니다.
    - 범위: JSON·CSS/SCSS·HTML 내장 포맷 문서도 같은 조건으로 메뉴 항목이 보이게 됩니다(원본과 같아짐). 새 검사가 untitled JSON 문서의 "Format Document" 표시를 함께 확인합니다. 7절 "관찰"은 이것으로 해소됐습니다.

### 8.2 비차단 처리

1. 수명·종료 경로 확인(리뷰 1번): 리뷰와 같은 결론이라 변경 없음.
2. 메뉴 포맷(리뷰 2번): 8.1 3번으로 반영.
3. untitled 안 정의·참조(리뷰 3번): 변경 없음. 위치 target이 파일만 받는 native 규칙(CSS 내장과 같음, navigation 5절 2번)이고 범위를 넓히는 일이라 그대로 둡니다.
4. 비공개 항목의 `///` 3곳(리뷰 4번): 지웠습니다(`editor-typescript.rs` `struct Location`, `editor-documentation-typescript.rs` `fn trigger`, `editor-highlights.rs` `State::accept_typescript`). 이 lane이 더한 나머지 `///`는 모두 `pub(crate)`·`pub(super)` 항목입니다(`pub(super)`는 `editor-completion-json.rs`·`editor-documentation-json.rs`의 기존 선례와 같음).
5. 문서 심볼 디바운스(리뷰 5번): 변경 없음. JSON 내장 구조와 같은 "revision마다 바로" 규칙이고 낡은 요청은 실행 전에 건너뜁니다. 2MiB 근처 TS 파일에서 연속 입력 중 완성·hover 지연은 실기 P23·P24 측정 항목으로 넘깁니다(테스트 부채 5).
6. 엔진 오류 알림 반복(리뷰 6번): 변경 없음. 5절 8번의 의도한 차이(기존 내장 서비스와 같은 `report`)이고 일반 문서에서는 생기지 않습니다. 병적 문서에서 같은 알림이 반복되는 위험은 테스트 부채 6으로 남깁니다.
7. `__eh_frame` 링크 경고(리뷰 7번): 이번 수정 뒤 빌드에서도 같은 경고가 나옵니다. worktree 밖 빌드가 금지라 이전 빌드와 비교하지 못했습니다. 메인 병합 게이트에서 병합 전후를 비교해야 합니다.
8. 측정 검사(리뷰 8번): 변경 없음. 저장소에 `#[ignore]` 선례가 없어 새 관례를 만들지 않았습니다. 시간·메모리 단언은 기계 부하에 따라 흔들려 넣지 않았습니다.
9. `30-pending-permissions.md` P16 행(리뷰 9번): lane 지시대로 이 lane은 11·14 문서와 기능표만 갱신합니다. 메인이 병합 때 P16 행의 해소를 반영해야 합니다.
10. 공유 파일(리뷰 10번): 이번 수정은 공유 파일을 더 바꾸지 않았습니다(`editor-context-menu.rs`는 이 lane 소유 밖 목록에 없음). `application.rs`·`lsp.rs` 병합 충돌 확인은 메인 병합 몫입니다.
11. 허락 항목(리뷰 11번): 이번 검사도 임시 디렉터리·합성 문서·격리 bin만 씁니다.

### 8.3 검증

| 명령 | 결과 |
| --- | --- |
| 수정 전 `cargo test --quiet ... --lib -- 본문_메뉴는_내장_포맷 javascript_서비스로_hover large_등급_문서는 섞인_줄바꿈 --test-threads=2` | 2 통과·2 실패(재현): TS 메뉴 검사의 첫 "Format Document" 단언, JS 검사의 마지막 메뉴 단언(그 앞 hover·참조·정의·완성은 통과). Large·혼합 줄바꿈 검사는 통과 |
| `APP/editor-context-menu.rs` 수정 뒤 같은 명령 | 4/4 통과(3.8초) |
| 관련 회귀(`typescript javascript_core context_menu json_tests css_tests html_tests formatting string_audit`, 휴지통 3개 skip, `--test-threads=2`) | 85/85 통과(34.6초). 메뉴 조건이 바뀐 JSON·CSS·HTML 내장 검사와 기존 본문·peek·보조창 메뉴 검사 포함, 새 사용자 문구 없음(`string_audit` 통과) |
| `cargo fmt ... -- --check` | 새 검사 파일의 줄바꿈 차이 → `cargo fmt` → `git status`로 바뀐 파일이 이 lane 파일뿐임을 확인 → `--check` 통과 |
| `cargo check --quiet ... --all-targets` | 오류 0, 새 경고 0(남은 경고는 6절과 같은 기존 경고) |
| fmt 뒤 `cargo test ... --lib -- typescript ts_diff_탭 context_menu --test-threads=2` | 39 통과·1 실패: `context_menu_tests::실제_추가_경계_보조창_메뉴는_클립보드와_터미널의_소유_pane을_보존한다`가 `application-inlay-hints-tests.rs` 491줄 `body_view`의 `unwrap()`(보조창 본문 view가 아직 없음)에서 멈춤. 앞의 85건 회귀에서는 통과했고 단독 재실행 1/1 통과(1.3초)라 다른 lane 빌드 부하 중의 시점 흔들림으로 판단했습니다. 이번 변경(메뉴의 포맷 항목 조건)은 그 검사의 본문 view 생성 경로와 관계없습니다 |

- 실제 앱 경로: 새 `[A]` 4건은 앞 검사와 같은 `fixture_with_language_and_setup`(실제 `NativeApplication`, 격리 bin)으로 `logic` → `reconcile_builtin_json` → `ui` → `show_editor`를 프레임으로 지납니다. 메뉴는 `show_editor`의 `editor_context_menu::show`(Shift+F10, 글자 검색, Enter) → `Command::EditorContextMenu` → `run_editor_context_menu` → `request_editor_formatting` → `editor_formatting` → `editor_typescript::Client::format` → 작업 스레드입니다. 기다림은 모두 상태 기반 `wait`이고, Large 쪽 "요청 없음" 단언도 `logic`이 한 번 이상 돈 뒤(`wait`)에 확인합니다.

## 9. 남은 범위(수정 뒤)

- editor-57·49·32·16, git-42: 기능 완료. 남은 것은 배치 31 신뢰성 게이트와 실기·성능·출시·전환 게이트뿐입니다(8.1 1번).
- 테스트 부채(남은 것)
    1. 7절 1번(rename 대상 다른 문서의 오래됨·읽기 전용 거절) 그대로.
    2. 7절 4번(첫 요청 지연·서명 번들 JIT 속도) 그대로, 실기 P23·P24.
    3. untitled 문서 안 정의·참조는 원본과 다르게 빠짐(navigation 5절 2번), 결함 보고 시 위치 target 확장과 함께.
    4. 공유 파일 병합 충돌·링크 경고 비교: 메인 병합 게이트.
    5. 큰 TS 파일 연속 입력 중 심볼 계산이 완성·hover 응답을 늦추는지: 재현 조건은 Normal 상한(2MiB) 근처 TS 파일에서 연속 입력, 생략 이유는 기계 부하에 따라 결과가 흔들려 자동 단언이 어려움, 남은 위험은 그 동안 완성·hover "Loading..."이 길어지는 것, 실행 시점은 실기 P23·P24.
    6. 엔진이 `Err`를 내는 병적 문서(serde_json 재귀 한도·JSC 예외)에서 편집마다 같은 오류 알림 반복: 재현 조건은 128단을 넘는 중첩 구조의 TS 문서, 생략 이유는 일반 문서에서 생기지 않고 원본과의 차이가 의도한 것(5절 8번)이라, 남은 위험은 알림 반복, 실행 시점은 해당 결함 보고 시.
    7. 교차 문서 참조의 실제 App 검사(navigation 부채 1의 남은 부분): 교차 문서 정의는 rename 검사의 정의 peek로 확인했고 참조는 crate oracle('references cross file')뿐입니다. 같은 위치 변환 경로라 생략, 남은 위험은 다른 탭이 첫 tick 전이면 그 파일 위치가 빠지는 것, 실행 시점은 위치 공급 결함 보고 시.
