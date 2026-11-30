# native lane ts-service — engine-symbols 묶음(editor-57, editor-16, git-42)

> 작성일: 2026-11-30 · lane ts-service(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ts-service`, 브랜치 `lane/ts-service`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/ts-service`)
> 근거: 메인 채택 결정(lane 지시 1~4: 시스템 JavaScriptCore FFI, Monaco 번들 TypeScript 5.9.3 그대로 실행, 원본 정책, 전용 작업 스레드), spike `docs/research/2026-11-30-native-typescript-service-jsc-spike.md`, 영역 문서 `11-remaining-editor-preview.md` 3.3·3.7 E6, `14-remaining-git.md` 3.4.4 7번, `2026-11-30-native-lane-misc-decisions-diff-extras.md` 7절.
> 시작 시 `git status`: 변경 없음(이 lane의 첫 묶음).

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-57 | partial | partial | E6 엔진·문서 동기화·외부 세션 정지·syntax 진단·문서 심볼을 구현했습니다. 남은 것: E6의 나머지 공급자(완성·signature·hover·하이라이트·정의·참조·rename·범위 포맷·onType·code action·inlay hint), 다음 두 묶음 |
| editor-16 | partial | complete | TS/JS 내장 문서 심볼(navigation tree)이 `editor_symbols.install_builtin`으로 들어가 고정 줄이 심볼 모델을 씁니다. 실제 App에서 클래스·메서드 두 줄만 고정되고 심볼이 아닌 `if` 블록은 고정되지 않음을 확인했습니다(들여쓰기 모델이면 세 줄) |
| git-42 | partial | complete | 같은 공급이 가상 diff 문서(원본·수정 쪽)에도 들어가 TS/JS diff의 숨김 막대 breadcrumb가 채워집니다. 실제 App으로 `data.ts` diff 양쪽 막대에 `Outer`가 그려지고 숨긴 줄 안에서 끝나는 `a01`은 없음을 확인했습니다. native 차이(문서 첫 줄은 숨기지 못함)는 유지 |

## 2. 원본 동작 근거

- 공급자 등록: `node_modules/monaco-editor/esm/vs/languages/features/typescript/tsMode.js` 30-133. `typescript`·`javascript` 언어 ID마다 별도 `WorkerManager`(worker 하나)와 공급자 묶음을 둡니다. 이번 묶음은 문서 심볼(`OutlineAdapter`, 85-92)과 진단(`DiagnosticsAdapter`, 127-129)입니다.
- 기본값: `register.js` 201-212. TypeScript `{ allowNonTsExtensions: true, target: 99 }`, JavaScript는 `allowJs: true` 추가. TAIDE가 진단을 syntax만으로 바꿉니다(`src/shared/lib/monaco/builtin-typescript.ts` 38-57, `noSemanticValidation: true`, `noSyntaxValidation: false`, `noSuggestionDiagnostics: true`).
- worker host: `tsWorker.js` 17-142(`getScriptFileNames`는 동기화된 모델 중 lib가 아닌 것, `getScriptVersion`은 모델 version, lib 조회 `libFileMap`·`lib.<name>.d.ts`, `getScriptKind`는 확장자 ts/tsx/js/jsx 아니면 `allowJs`로 JS/TS, `getDefaultLibFileName`은 target 99에서 `lib.esnext.full.d.ts`), `clearFiles` 147-163, `getSyntacticDiagnostics` 164-170, `getNavigationTree` 239-244(lib 파일이면 없음).
- 진단 어댑터: `languageFeatures.js` 106-296. 모델 추가 때 바로 검사(150), 내용 변경은 500ms 뒤(129-132), 언어 변경은 제거 후 다시 추가(165-169), 모델 제거 때 marker 비움(152-159). 변환 `_convertDiagnostics` 227-252(`start || 0`, `length || 1`, `getPositionAt`, message는 `flattenDiagnosticMessageText(.., "\n")` 5-26, code는 문자열, source 없음), 심각도 283-295(1 Error, 0 Warning, 2 Hint, 3과 그 밖 Info).
- 문서 심볼 어댑터: `languageFeatures.js` 624-651(`root.childItems`를 재귀 변환, range = selectionRange = `spans[0]`, `outlineTypeTable[kind] || Variable` 682-696, detail "", tags []).
- worker 수명: `workerManager.js` 4-73. 첫 요청 때 worker를 만들고(`_getClient`), defaults가 바뀌면 worker를 멈춥니다(10, `_stopWorker`). 요청한 모델만 동기화합니다(`withSyncedResources` 66-72).
- 외부 세션 정지: `src/shared/lib/monaco/builtin-typescript-mode.ts` 83-163(`typescript`·`typescriptreact`는 TypeScript 서비스, `javascript`·`javascriptreact`는 JavaScript 서비스, 참조 계수, 정지 동안 진단 옵션을 모두 끔), 호출은 세션 준비 뒤 `ensureLanguageRegistered`(`src/entities/lsp/lsp-session-registry.ts` 664-685, `src/widgets/editor-pane/use-lsp-session.ts` 106-116)이고 세션 폐기 때 해제됩니다.
- 모델 URI: 파일은 `monaco.Uri.file(path)`, untitled는 `untitled:<id>`(`src/entities/editor/model-registry.ts` 18), diff는 `monaco.editor.createModel(text, languageId)`의 `inmemory://model/<n>`(`src/features/git/diff-view.tsx` 65-66).
- sticky·breadcrumb 출처: sticky는 outline 모델이 먼저(`stickyScrollModelProvider.js` 47-56), diff 숨김 막대 breadcrumb는 그 언어의 document symbol provider(`contrib/diffEditorBreadcrumbs/browser/contribution.js`). 근거 정리는 `2026-11-30-native-lane-misc-decisions-diff-extras.md` 2절.

## 3. 메인 채택 결정의 적용

1. 엔진: 시스템 `JavaScriptCore.framework`를 외부 crate 없이 FFI로 연결했습니다(`#[link(name = "JavaScriptCore", kind = "framework")]`, 모듈 전체 `cfg(target_os = "macos")`). Cargo.toml·Cargo.lock 변경 없음.
2. 실행 코드: Monaco 번들의 `typescriptServices.js`(TypeScript 5.9.3)·`lib.js`를 생성 스크립트로 옮겼습니다. 두 파일에서 마지막 `export { … };` 한 줄만 떼었고, `const libFileMap`은 그대로 둡니다(전역 lexical binding은 같은 context의 다음 script에서 보입니다, `javascript-core-tests.rs` 첫 검사).
3. 정책: 대상 언어 ID `typescript`·`javascript`뿐, 진단은 syntax만, 외부 세션이 TS/JS 계열을 소유하는 동안 그 서비스 전체 정지(원본의 등록 해제 불가 한계는 재현하지 않음), Normal 등급만.
4. 스레드: context 하나를 전용 스레드에 둡니다. `services.tasks.spawn_blocking_transient_handle("native-typescript-service")`가 감독하고, 그 안에서 스택 16MiB 스레드를 만들어 join합니다(JavaScriptCore는 스레드 스택 크기로 재귀 한계를 정하므로 tokio blocking 기본 2MiB보다 크게). 요청 큐는 `std::sync::mpsc`입니다.

## 4. 구현

- `docs/utils/2026-11-30-typescript-resources.mjs`(bun): Monaco 0.56.0·TypeScript 5.9.3인지 확인하고 export 줄을 떼어 `native/taide-native-app/resources/typescript/{typescriptServices,lib}.js.gz`(gzip 9)로 씁니다. NUL 문자가 없음을 확인합니다(`JSStringCreateWithUTF8CString` 전제).
- `native/taide-native-app/resources/typescript/host.js`: `tsWorker.js`의 host를 옮긴 전역 `taideTypeScript`(언어별 worker = 모델 표 + `ts.createLanguageService`, `update`·`remove`·`reset`·`syntacticDiagnostics`·`navigationTree`). 결과는 `JSON.stringify` 문자열입니다.
- `native/taide-native-app/src/javascript-core.rs`: 안전 래퍼 `Context`(생성, script 평가, 결과·예외 문자열 변환, drop에서 해제). `NonNull` 포인터라 `Send`가 아니어서 만든 스레드를 벗어나지 않습니다.
- `native/taide-native-app/src/editor-typescript.rs`:
    - `State`(`domains::editor::State.typescript`): 보이는 view가 있는 `typescript`·`javascript` 문서(Normal, AppFile 제외, 가상 문서 포함)를 따라가며, 첫 대상 문서가 생길 때 작업 스레드를 시작합니다. 문서마다 버전(동기화 계수)을 매기고, revision이 바뀌면 이전 작업을 취소 표시하고 응답을 버립니다(받는 쪽 drop). 진단은 처음·언어나 key 변경 때 바로, 같은 문서의 편집 뒤에는 500ms 뒤에 요청합니다. 심볼은 revision마다 바로 요청합니다(JSON 내장 구조와 같은 규칙). 문서가 빠지면 `remove`, 언어나 이름이 바뀌면 이전 이름을 `remove`합니다. 세션 언어에 TS 계열이 생기면 그 서비스 entry를 모두 빼고 `reset`(원본 `_stopWorker`에 해당, 서비스 dispose)합니다. `clear`는 큐를 닫아 스레드가 끝나고 context가 해제됩니다.
    - 작업 스레드: 첫 요청 때 엔진을 만들고(압축 풀기 → services → lib → host 평가), 요청마다 버전이 다르면 `update` 뒤 질의합니다. 시작 실패는 한 번 기록(`log::warn!`)하고 이후 요청을 거절합니다.
    - 어댑터: `syntacticDiagnostics` → marker(UTF-16 offset → byte, `start || 0`, `length || 1`, 메시지 사슬 펼침, code 문자열, source 없음, 심각도 표), `navigationTree` → `DocumentSymbols`(전위 순회, 부모 index, 컨테이너 이름은 기존 LSP·JSON 구조 모델과 같은 `a > b` 사슬, kind 표).
- `native/taide-native-app/src/domains/editor.rs` `reconcile_builtin_json`: TS 진단을 JSON·CSS 내장 진단과 같은 `publish_builtin`으로, 심볼을 같은 `install_builtin`으로 넣고, `retain_builtin` 집합에 TS 문서를 합칩니다. `clear_builtin_json`이 TS 상태도 비웁니다. 세션 언어는 `lsp.session_language_ids()`(`lsp.rs`, phase Replaying·Running·Degraded 세션의 열린 문서 언어 ID)입니다.
- 접기: 원본 TS 모드에 접기 공급자가 없어 내장 접기를 넣지 않았습니다(기존 구문·들여쓰기 접기 그대로).
- `THIRD_PARTY_LICENSES.md`: TypeScript(Apache-2.0)와 Monaco host·어댑터 이식(MIT) 고지 추가.

## 5. 측정 (평가 시간·메모리·크기)

`cargo test ... --lib -- 측정_엔진 --nocapture --test-threads=1` 1회, 개발 빌드(JavaScriptCore는 시스템 최적화 코드, 압축 풀기만 Rust 개발 빌드), 다른 lane 빌드가 함께 돌던 중.

| 항목 | 값 |
| --- | --- |
| 자원 크기 | 원문 9,075,565 + 3,213,575 = 12,289,140 bytes, gzip 1,573,071 + 434,223 = 2,007,294 bytes |
| 압축 풀기 | 34.6ms |
| `typescriptServices.js` 평가 | 56.8ms |
| `lib.js` 평가 | 5.1ms |
| 엔진 시작 전체(풀기+평가 3개) | 94.5ms |
| 첫 문서 심볼(프로그램 생성 없음) | 26.5ms |
| 첫 syntax 진단(프로그램 생성·`lib.esnext.full.d.ts` 계열 파싱) | 908ms |
| 다음 syntax 진단 | 0.18ms |
| RSS 증가(엔진 시작 + 첫 프로그램) | resident +141.4MiB, phys footprint +72.9MiB |

- 압축 결정: gzip으로 넣습니다. 바이너리 증가가 12.3MB 대신 2.0MB이고 풀기 35ms는 첫 진단 0.9초의 4% 안쪽입니다. `flate2 =1.1.9`는 이미 앱의 직접 의존(`Cargo.toml` 28줄, `preview_hwp_preflight.rs` 사용)이라 Cargo.toml·Cargo.lock 변경이 없습니다.
- TypeScript·JavaScript 문서가 함께 열리면 원본처럼 서비스(=worker)가 둘이고 lib 파싱도 각각입니다.
- 서명된 hardened runtime 번들에서 JIT가 꺼질 경우의 속도는 재지 않았습니다(실기 P23·P24와 함께).

## 6. 검증

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-30-typescript-resources.mjs` | Monaco 0.56.0, TypeScript 5.9.3, 위 크기 |
| `bun docs/utils/2026-11-30-typescript-service-oracle.mjs` | 12사례(TS 8, JS 4) 생성: 원본 `TypeScriptWorker`(tsWorker.js)와 `languageFeatures.js`의 `OutlineAdapter`·`DiagnosticsAdapter._convertDiagnostics`·`flattenDiagnosticMessageText`를 그대로 실행, 위치는 `MirrorModel.positionAt` |
| `cargo check --quiet ... taide-native-app --all-targets` | 오류 0, 바꾼 파일의 경고 0(기존 경고는 그대로: `zen.rs` unused mut, `fixture_with_emmet_peek` 등) |
| `cargo test ... --lib -- javascript_core editor_typescript --test-threads=2` | 1차 6 통과·1 실패: oracle 검사 fixture store 문서 한도 8이 사례 12보다 작아 `Capacity`(검사 설정 결함) → 한도 16 → 5/5 통과 |
| `cargo test ... --lib -- typescript ts_diff_탭 --test-threads=2` | 10/10 통과(단위 5 + 실제 App 4 + git diff 1) |
| 관련 묶음 회귀 1차(`json_tests diff_tests exit_tests editor_json editor_symbols minimap_tests unicode_links_tests colors_tests settings_editor_display_tests sticky_definition_tests javascript_core`) | 85 통과·1 실패: 새 TS diff 검사가 breadcrumb 프레임 직후 양쪽 내장 모델을 즉시 단언해, 한쪽 심볼 응답이 아직 오기 전이었음 → 상태 기반 `until` 대기로 바꿈 → 단독 재실행 2/2 통과 |
| `cargo fmt ... -- --check` | 바꾼 파일의 줄바꿈 차이 → `cargo fmt` 적용(바뀐 파일은 이 묶음 파일뿐, `git status`로 확인) → 다시 `--check` 통과 |
| 관련 묶음 회귀 2차(1차 필터 + `typescript string_audit lsp_diagnostics diagnostics`) | 113/113 통과(39.2초) |
| 큐 닫힘 처리 수정 뒤 `cargo test ... --lib -- typescript ts_diff_탭 javascript_core --test-threads=2` | 12/12 통과. 수정: 보낸 작업이 닫힌 큐로 실패하면 큐를 버려 다음 tick에 스레드를 다시 만들게 함(처음 코드는 시작 실패만 처리) |

- 검사 목록
    - `[C]` `editor_typescript::tests::원본_서비스와_어댑터_oracle과_문서_심볼_syntax_진단이_같다`: 12사례의 심볼 78개(이름·kind·range·selection·부모)와 marker 22개(심각도·range·message·code·source 없음, tags 비어 있음) 일치. 비BMP 식별자·문자열, 줄 끝을 넘는 범위, 길이 0 → 1, untitled 이름의 기본 script kind, JS 전용 문법 진단(8010·8006), CommonJS 할당 심볼 포함.
    - `[C]` `진단_메시지_사슬은_원본처럼_줄과_들여쓰기로_펼친다`(3사례), `가상_문서는_diff_양쪽을_구분한_inmemory_이름을_쓴다`.
    - `[C]` `작업_스레드는_보이는_ts_js_문서에만_심볼과_진단을_주고_편집과_세션_소유와_종료를_따른다`: 실제 스레드·JavaScriptCore로 view 없는 문서와 `typescriptreact` 제외, 편집 뒤 진단이 500ms 뒤에 다시 옴, `typescriptreact` 세션이 TS 서비스를 멈추고 JS는 유지, 세션이 끝나면 재공급, `clear` 뒤 감독 작업 0.
    - `[A]` `실제_app_ts_파일은_외부서버없이_syntax_진단을_문제와_밑줄로_게시하고_고치면_지운다`: Problems 1건(`Expression expected.`, code 1109, source 없음, `;` 범위)과 밑줄 1개, 입력으로 고치면 사라짐, `on_exit` 뒤 감독 작업 0·TS 상태 비움.
    - `[A]` `실제_app_ts_파일은_외부서버없이_navigation_tree_심볼로_outline과_고정줄을_공급한다`(editor-16): `Service`(class)·`run`(method, 컨테이너 `Service`) 모델이 outline(`editor_symbols.model`)·`@` 팔레트·sticky 모델의 출처이고, 60줄 `if` 블록 안으로 스크롤하면 고정 줄 0·1번만 있고 2번이 없음.
    - `[A]` `실제_app_js_파일은_javascript_서비스의_문법으로_진단하고_tsx는_내장_공급을_받지_않는다`: `.js`의 타입 표기가 8010 오류(`number` 범위), `.tsx`(`typescriptreact`)는 reconcile 한 번 뒤에도 내장 entry·심볼·문제 없음.
    - `[A]` `실제_app_vtsls_세션이_typescript를_소유하는_동안_내장_서비스를_모두_멈추고_끝나면_다시_공급한다`: 격리 bin의 `vtsls` 이름 LSP mock 세션이 TS 문서를 열면 내장 심볼·진단이 모두 빠지고, 세션이 끝나면 다시 공급(1109).
    - `[A]` `실제_app_ts_diff_탭의_숨긴_영역_막대는_가상_문서의_내장_ts_심볼로_breadcrumb를_그린다`(git-42): "30 hidden lines" 양쪽 막대에 `Outer`, `a01` 없음, 두 가상 문서가 TS 심볼 대상이고 진단 대상은 없음.
- 실제 앱 경로: `main.rs` → `NativeApplication` → `logic` → `reconcile_builtin_json` → `editor_state.typescript.tick` → 작업 스레드 → `lsp_diagnostics.publish_builtin`·`editor_symbols.install_builtin` → `show_editor`의 `sticky_model = editor_symbols.sticky(..)`(`domains/editor.rs`)·diff 탭 `show_diff` → `diff_view::show` breadcrumb. 실제 App 검사 5개가 이 경로를 프레임으로 지납니다.
- 모든 앱 검사는 LSP를 격리 bin으로 다시 연결한 뒤(fixture setup, 첫 프레임 전) 문서를 엽니다. 실제 `PATH`의 `vtsls`가 있어도 시작되지 않게 하기 위해서입니다(`application-inlay-hints-tests.rs`에 setup을 받는 `fixture_with_language_and_setup` 추가, 범위 밖 최소 수정).

## 7. 원본과 다르게 둔 점(근거)

1. 원본은 정지 중에도 이미 등록된 공급자가 남지만(0.56 한계, `builtin-typescript-mode.ts` 130-146) native는 세션 동안 심볼·진단을 모두 뺍니다(메인 채택 결정 3).
2. 정지 해제 시점: 원본은 세션 폐기 때까지 정지가 유지되고, native는 세션이 그 언어의 문서를 열고 있는 동안(phase Replaying·Running·Degraded)입니다. native 세션 목록에서 "그 언어를 등록한 세션"을 가장 가깝게 나타내는 값이 열린 문서의 언어 ID라서입니다.
3. 진단 대상: 원본 `DiagnosticsAdapter`는 그 언어의 모든 모델(diff의 inmemory 모델 포함)을 검사하지만, native는 JSON·CSS 내장 진단과 같은 규칙으로 view가 있는 파일·untitled 문서만 검사하고 가상 diff 문서는 심볼만 받습니다(메인 채택 결정 6의 "내장 검증은 Virtual 제외 유지"와 같음).
4. 관련 정보(`relatedInformation`, 예: `'}' expected.`의 여는 괄호 위치)와 marker tags는 native marker 모델에 자리가 없어 넣지 않았습니다. LSP 진단도 같은 상태라 TS만의 차이가 아닙니다. syntax 진단에는 tags가 나오지 않음을 oracle로 확인했습니다.
5. 문서 이름: 가상 diff 문서는 양쪽이 같은 TypeScript 프로그램에 들어가므로 `inmemory://model/<owner>/{original|modified}`로 구분합니다(원본은 모델마다 다른 번호). 확장자가 없어 script kind는 원본 inmemory 모델과 같이 기본값입니다.
6. 줄바꿈: 원본 모델 텍스트는 모델 EOL로 정규화되고, native는 rope 텍스트를 그대로 보냅니다. 섞인 줄바꿈 파일에서만 offset 차이가 생길 수 있습니다(테스트 부채 1).
7. 엔진 내부 오류는 원본에서 콘솔에만 남고, native는 기존 내장 서비스처럼 오류 toast(`report`)로 알립니다. 엔진 시작 실패는 한 번만 일어나도록 이후 요청을 막습니다.

## 8. 남은 범위

- editor-57(partial): E6 나머지 공급자 — 완성(트리거 `.`)·signature(`(` `,`)·hover·하이라이트·정의·참조·rename·범위 포맷·onType(`;` `}` `\n`)·code action·inlay hint. 다음 묶음(ts-service 2/3, 3/3)에서 같은 작업 스레드·host에 질의를 더합니다. editor-32·49도 그때 닫습니다.
- 테스트 부채
    1. 섞인 줄바꿈(CRLF와 LF 혼합) 문서의 진단 위치: 재현 조건은 한 파일에 `\r\n`과 `\n`이 섞인 TS 문서, 생략 이유는 원본도 모델 EOL 정규화가 따로 있고 이번 범위(syntax 진단·심볼) 대상 파일에서 드묾, 남은 위험은 그 파일에서 marker·심볼 위치가 줄 끝 문자 수만큼 어긋남, 실행 시점은 편집 공급자(포맷·rename) 묶음.
    2. Large 등급 제외는 실제 App 검사가 없습니다(대상 판정이 `tier == Normal` 한 곳이고 JSON 내장과 같은 조건). 실행 시점은 E6 마지막 묶음의 공통 `[A]`.
    3. 서명된 번들(JIT 제한) 속도: 실기 P23·P24.
    - 갱신(리뷰 반영): 부채 1은 `[A]` `실제_app_ts_섞인_줄바꿈_문서의_진단_심볼_포맷_rename_위치는_원문_줄바꿈과_맞는다`(marker·심볼·포맷·rename 위치), 부채 2는 `[A]` `실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다`로 닫았습니다. editor-16·git-42의 complete는 기능 완료 뜻이고 실기·성능·출시 게이트는 배치 31~33 별도입니다(`2026-11-30-native-lane-ts-service-edits.md` 8절).
- 관찰: 이번 lib 검사 링크에서 `ld: __eh_frame section too large (max 16MB)` 경고가 보였습니다. 코드 크기에서 나오는 unwind 표 경고이며 이번에 넣은 자원은 데이터(`include_bytes!`)라 원인이 아닐 가능성이 크지만, 이전 빌드와 비교하지 않아 확인하지 못했습니다.
