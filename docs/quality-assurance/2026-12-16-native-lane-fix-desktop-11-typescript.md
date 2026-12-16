# fix-desktop-11 lane 1/2 (typescript): 내장 TS 서비스 검사의 대기 초과

- 날짜: 2026-12-16(작업 2026-12-15~16)
- worktree: `TAIDE-lanes/fix-desktop-11`(브랜치 `lane/fix-desktop-11`), cargo target `TAIDE-lanes/targets/fix-desktop-11`. 시작 때 미커밋 변경 없음.
- 대상 ID: f11-ts-tests(`application::domains::editor::typescript_tests` 14개), f11-ts-worker-test(`editor_typescript::tests::작업_스레드는_보이는_ts_js_문서에만_심볼과_진단을_주고_편집과_세션_소유와_종료를_따른다`)
- 출발점: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 4.2절, `…-fix-desktop-8-sweep.md` 4.9절, `…-2026-12-15-native-lane-fix-desktop-9-remaining.md` 2절, `…-fix-desktop-9-restore.md` 10절, `docs/bug/2026-12-14-native-app-test-flake-overload.md`.
- 기능표 행 대상이 아니므로 판정은 아래 표로 적습니다. 제품 동작을 바꾸지 않아 기능표는 고치지 않았습니다.
- 원인 기록: `docs/bug/2026-12-16-native-app-test-flake-typescript-engine-contention.md`
- 재개 기록(2026-12-16 저녁): 이 묶음은 2026-12-16 00:25 사용자 지시로 6.1절 16-thread 실행 1회 뒤 정지됐습니다. 메인이 worktree를 최신 메인 `ca8c5f62`(ai-providers, fix-desktop-18 병합 포함) 위로 올렸고 미커밋 변경 8개 파일과 이 문서·버그 문서 초안은 그대로였습니다. 이어 받은 작업자는 앞 작업자의 2·3·4·5절(실측, 차례 잠금 수정, panic 확인, large 검사 수정, 시작 비용)을 다시 만들지 않았고, 완료 조건의 검증(6·7절)만 새 기준에서 다시 실행했습니다. 2·3·4절의 수와 6.1절 첫 행·`1413 passed` 행은 옛 기준(`2ddd9314` 무렵)의 값입니다. 재개 때 고친 것은 `application-git-diff-tests.rs`의 macOS 전용 검사 안에 겹쳐 붙은 `#[cfg(target_os = "macos")]` 한 줄을 지운 것뿐입니다.
- 새 기준에서 더해진 실제 App 검사(`application-ai-completion-tests.rs`·`application-ai-edit-tests.rs` 등)는 `.rs` 문서만 열어 내장 TS 엔진을 띄우지 않습니다(`rg`로 `fixture_with_language*`의 `ts`·`js`·`tsx` 인자와 `.ts`·`.js` 파일 이름을 쓰는 검사 파일을 다시 찾아 3절 목록과 같음을 확인).
- CI 로그: 로컬에 있는 `logs/ci-artifacts-1214/run-49518460060/app.log`는 2026-12-15 CI의 첫 표본이고, 거기서는 `typescript_tests` 14개와 `editor_typescript::tests` 7개가 모두 `ok`였습니다(실패 2는 열고 이동 검사, fix-desktop-9가 고침). 내장 TS 3개가 실패한 두 번째 표본의 로그는 로컬에 없어 CI 실패 메시지는 직접 보지 못했습니다. 로컬 16-thread 실패 메시지(2.3절)와 같은 대기 초과로 추정합니다.

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 검사 |
| --- | --- | --- | --- | --- |
| f11-ts-tests | partial | 주원인 검사 결함(검사 배치): 같은 프로세스에서 함께 시작한 엔진·대기 루프가 CPU를 나눠 첫 진단이 10초를 넘김(2절, 결정적 재현 3.1절) → 고침. 덧붙여 large 등급 검사의 늦은 관찰 노출(4절) → 고침. 남은 것: 엔진이 하나여도 저우선순위 과부하에서 첫 진단 작업이 9.2~59.8초(실패한 실행에서 실측, 6.2절)라 10초 대기를 넘김. 제품 쪽 줄일 시작 비용 없음(5절), 구조 변경·대기 helper 변경·대기 시간은 결정 항목(11절) | `editor-typescript-tests.rs`(차례 잠금), `editor-typescript.rs`(검사 모듈 `pub(crate)`, 리뷰 반영 뒤 `State::jobs`의 `cfg(test)` 차례 확인 한 줄, 12절), `application-typescript-tests.rs`(14개 차례, large 검사 `quiesce_file_observations`), 엔진을 띄우는 다른 실제 App 검사 5개 파일(차례 한 줄씩) | `typescript_tests` 14개: 단독 30회(4-thread) 0 실패, 저우선순위 전체 6회(실행 1~6)의 `typescript_tests` 실패 0·1·0·4·0·11(6.1·6.3절) |
| f11-ts-worker-test | partial | 같은 주원인(엔진 검사 동시 실행, 자기 실패 실행의 값은 고치기 전에 없어 typescript_tests의 결정적 재현과 고치기 전 16-thread 실측(2.3절 끝)으로 추정) → 차례로 고침. 남은 것: 엔진이 하나여도 과부하(부하 평균 약 25)에서 두 언어 서비스의 첫 진단 합이 37초를 넘어 30초 `settle`을 넘김(실행 6에서 실측, 6.2절) | `editor-typescript-tests.rs` | `editor_typescript::tests` 7개: 단독 30회(4-thread) 0 실패, 저우선순위 전체 6회 가운데 실행 6에서만 실패 |

## 2. 실측(지연의 원인)

### 2.1 실패 지점

- `typescript_tests`는 모두 공용 `inlay_hints_tests::wait`(`application-inlay-hints-tests.rs` 62~133행)로 내장 서비스 결과를 기다립니다. 대기는 `logic + paint + yield_now`를 쉬지 않고 도는 루프이고 한 번의 대기가 `DEADLINE` 10초입니다. 실패 메시지 `phase=…; tasks=9; lsp=[None]`(106행)은 그 대기가 끝난 것이고, f2 rename 검사의 `application-json-tests.rs:70:13`은 같은 모양의 JSON helper 대기입니다. 첫 대기는 거의 모두 "첫 진단" 또는 "내장 심볼"이라 엔진 시작과 첫 진단이 10초 안에 와야 합니다.
- 작업 스레드 검사(`editor-typescript-tests.rs` 723~745행 `settle`)는 `DEADLINE` 30초 안에 `State::tick`이 모든 문서의 심볼·진단을 받기를 기다립니다(744행 `Elapsed`).

### 2.2 같은 프로세스의 동시 엔진 수와 다른 부하(임시 검사, 지움)

임시 검사 두 개(`editor-typescript-tests.rs`에 두었다가 지움): 각 스레드가 `Engine::start` → 심볼 → 진단 → `quickInfo`(`Math.max`)를 차례로 부르고 시작부터의 누적 시간을 잽니다. (A) 같은 프로세스에서 K개 스레드가 barrier 뒤 동시에 엔진을 띄움, (B) 엔진 하나를 띄우는 동안 같은 프로세스에서 S개 스레드가 정수 덧셈만 하며 CPU를 씀. 각 값을 두 번 돌렸습니다. 명령: `cargo test --quiet … --lib -- --test-threads=1 --nocapture editor_typescript::tests::diag_`, 그리고 같은 명령 앞에 `taskpolicy -b`(앞 lane들의 과부하 실행과 같은 저우선순위, macOS background QoS). `available_parallelism`은 18입니다. 표의 값은 엔진 시작 / 첫 진단까지(ms, 범위는 스레드·반복의 최소~최대).

| 조건 | 보통 우선순위 | `taskpolicy -b` |
| --- | --- | --- |
| 엔진 1 | 104~115 / 1,062~1,101 | 248~282 / 3,576~3,773 |
| 엔진 2 | 104~116 / 1,120~1,151 | 295~346 / 3,786~3,985 |
| 엔진 4 | 127~133 / 1,234~1,323 | 306~355 / 3,895~4,324 |
| 엔진 8 | 209~239 / 1,480~1,650 | 495~569 / 5,863~6,912 |
| 엔진 1 + 바쁜 스레드 0 | 105~115 / 1,132~1,309 | 261~338 / 3,206~4,078 |
| 엔진 1 + 바쁜 스레드 1 | 106~138 / 1,127~1,298 | 141~322 / 2,467~4,271 |
| 엔진 1 + 바쁜 스레드 3 | 115~122 / 1,223~1,272 | 176~347 / 3,142~4,704 |
| 엔진 1 + 바쁜 스레드 7 | 118~129 / 1,323~1,338 | 476~528 / 5,801~6,696 |
| 엔진 1 + 바쁜 스레드 15 | 114~126 / 1,443~1,470 | 1,000~1,137 / 11,300~11,522 |

- 첫 진단 뒤 `quickInfo`는 10~100 ms만 더 걸렸습니다(첫 진단이 프로그램을 만들며 lib 선언을 이미 파싱함).
- 판정: 보통 우선순위(18코어)에서는 엔진 8개나 바쁜 스레드 15개에서도 첫 진단이 1.7초를 넘지 않습니다. 저우선순위에서는 시간이 CPU를 쓰는 스레드의 총수에 비례해 늘고, 엔진 8개(5.9~6.9초)와 엔진 1개 + 바쁜 스레드 7개(5.8~6.7초)가 같은 수준입니다. 즉 엔진이 다른 CPU 부하보다 특별히 더 해로운 것(JavaScriptCore 공용 자원 경합)은 아니고, 엔진도 다른 검사도 같은 CPU 몫을 나눠 씁니다. 엔진 하나에 바쁜 스레드 15개면 첫 진단만으로 10초를 넘습니다.

### 2.3 실패한 실행 자체의 값(16-thread 전체, 고치기 전)

임시 계측(지움): 엔진 스레드를 띄우는 `State::jobs`에서 부른 검사 스레드 이름(libtest는 검사 이름을 스레드 이름으로 씀)과 그때 살아 있는 엔진 수, 작업 스레드의 엔진 시작 시간, 각 엔진의 첫 진단 작업 시간과 500 ms를 넘은 작업을 stderr에 찍었습니다. 살아 있는 엔진 수는 `Engine::start` 성공에서 늘리고 `Engine` drop에서 줄인 전역 계수입니다.

명령: `taskpolicy -b cargo test --manifest-path <앱> --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=16 --nocapture --skip diag_ --skip <휴지통 검사 3개>` → `test result: FAILED. 1397 passed; 17 failed; 0 ignored; 0 measured; 2 filtered out; finished in 362.64s`.

- 실패 17: `typescript_tests` 13(14개 가운데 navigation tree 검사만 통과), 그 밖 4(`auxiliary_window_tests::실제_app_보조_창_theme_preview는_…`, `shortcut_audit_tests::실제_app의_모든_앱_단축키는_팔레트_입력칸에_…`, `settings_panel_tests::실제_keymap_버튼은_…`, `settings_plugins_tests::실제_plugins_section은_…`, 모두 이 묶음 대상 밖이고 내장 TS와 무관).
- `typescript_tests` 14개는 libtest 순서상 이어져 있어 3초 안에 모두 시작했고 살아 있는 엔진이 1 → 12개가 되었습니다. 엔진 시작은 1.7~2.4초, 첫 진단 작업은 26.1~29.9초(그때 살아 있는 엔진 9~12개)였습니다. 실패 13개는 모두 첫 대기(`typescript syntax diagnostics`, `javascript syntax diagnostics` 등)나 f2 rename의 JSON helper 대기에서 10초를 넘겼고, 응답은 실패 뒤 정상 결과로 도착했습니다.
- 같은 실행에서 이 묶음 밖의 엔진(색 견본 검사)은 살아 있는 엔진이 자기 하나일 때도 첫 진단이 16.3초, 미니맵 검사의 엔진 작업 하나가 14.6초였습니다(그 시각 단축키 감사 검사 4개 등 무거운 검사가 함께 돎). 이 둘은 내장 TS 결과를 기다리지 않아 통과했습니다.
- 끝 무렵 `editor_typescript::tests` 4개가 함께 돌 때 첫 진단 4.3~7.7초(살아 있는 엔진 1~5개)였습니다.
- 엔진을 띄운 검사(스레드 이름으로 확인): `typescript_tests` 14, `colors_tests::실제_app_ts는_기본_공급자로_…`, `minimap_tests::실제_app_ts_파일의_mark와_region은_…`, `unicode_links_tests::실제_app_링크는_밑줄을_긋고_…`·`…보이지_않는_문자는_…`, `git::diff_tests::실제_app_ts_diff_탭의_숨긴_영역_막대는_…`·`…이동_표시_설정은_열린_diff_탭에_…`, `settings_editor_display_tests::실제_diff_이동_표시는_settings_경로로_…`, `editor_typescript::tests` 작업 스레드 검사. `Engine::start`를 직접 부르는 `editor_typescript::tests`의 oracle 검사 3개와 측정 검사 1개는 이 목록에 찍히지 않지만 엔진을 띄웁니다.

### 2.4 제품의 엔진 수와 원본

- native: 엔진은 `NativeApplication` 하나의 `editor_state.typescript`(`domains/editor.rs` 236행)에 하나입니다. 첫 대상 문서에서 전용 스레드 하나(`editor-typescript.rs` `State::jobs`)가 JavaScriptCore 컨텍스트 하나를 만들고, 그 안의 `host.js`가 TypeScript·JavaScript 언어 서비스 둘을 언어마다 처음 쓸 때 만듭니다. `main.rs` 84행은 프로세스마다 `NativeApplication`을 하나 만들고 보조 창은 같은 앱의 viewport이므로, 제품에서는 프로세스마다 엔진이 많아야 하나이고 창마다 늘지 않습니다. `State::clear`(종료·닫기)에서 멈춥니다.
- 원본: Monaco TypeScript 모드는 언어마다 `WorkerManager`를 두고(`node_modules/monaco-editor/esm/vs/languages/features/typescript/tsMode.js` 8~13·30~35행) 첫 요청 때 web worker를 하나 만듭니다(`workerManager.js` 39~65행, 설정 변경·dispose에서만 멈춤). 창(webview)마다 Monaco가 따로 뜨므로 원본은 창마다 언어별 worker 최대 둘입니다.
- 차이: native는 원본보다 엔진이 적습니다(프로세스당 하나, 두 언어 서비스를 한 컨텍스트에 둠). 검사 프로세스에서는 검사마다 `NativeApplication`을 만들어 검사 수만큼 엔진이 뜨는 것이고, 제품의 엔진 수명이 지연의 원인은 아닙니다.

### 2.5 원인 판정

- 주원인(검사 결함, 검사 배치): 엔진을 띄우는 검사들이 같은 프로세스에서 동시에 돌며 CPU를 나눠 씁니다. 엔진이 다른 부하보다 특별히 해로운 것은 아니지만(2.2절), `typescript_tests`는 이어져 있어 함께 시작하므로 TS 검사 블록 동안의 부하는 대부분 TS 검사 자신(엔진 스레드 + 쉬지 않는 대기 루프)입니다. 결정적 재현: TS 검사만 16-thread로 돌리면(다른 검사 없음) 3.1절처럼 12/13이 같은 메시지로 실패합니다.
- 보조 원인(차례로 풀리지 않음): 다른 검사의 CPU 사용. 엔진 하나여도 저우선순위에서 바쁜 스레드 15개와 함께면 첫 진단이 11.3초(2.2절), 고치기 전 전체 실행에서는 16.3초였습니다(2.3절). 5절에서 제품 쪽 시작 비용을 봤고 줄일 것을 찾지 못했습니다.
- 작업 스레드 검사(f11-ts-worker-test)는 같은 엔진 시작·첫 진단을 `settle` 30초 안에 기다리는 검사라 같은 원인입니다. 고치기 전 전체 실행에서는 `editor_typescript::tests`의 엔진 검사 4개가 끝 무렵 함께 돌며 살아 있는 엔진 1~5개, 첫 진단 4.3~7.7초였습니다(이번 실행에서는 30초 안에 끝나 통과).

## 3. 수정: 엔진을 띄우는 검사끼리의 차례(검사 모듈만)

- `editor-typescript-tests.rs`에 `static ENGINE_TESTS: tokio::sync::Mutex<()>`와 `pub(crate) fn exclusive_engine_test()`(`blocking_lock`)를 두었습니다. 엔진을 띄우는 검사는 첫 문장에서 `let _turn = exclusive_engine_test();`로 차례를 받고, 비동기 작업 스레드 검사는 `ENGINE_TESTS.lock().await`를 씁니다(std `Mutex` guard를 await 너머로 들면 clippy `await_holding_lock`에 걸리고, tokio guard는 poison이 없어 panic unwind의 drop으로 바로 넘어감).
- 다른 검사 모듈이 쓰도록 `editor-typescript.rs`의 `#[cfg(test)] mod tests;`를 `pub(crate) mod tests;`로 바꿨습니다(제품 코드는 그대로, 검사 모듈 공개 범위만).
- 차례를 받는 검사(26개): `typescript_tests` 14, `editor_typescript::tests`의 oracle 3·작업 스레드·측정 검사, 2.3절 실행에서 엔진을 띄운 것이 확인된 다른 실제 App 검사 7(`application-colors-tests.rs` 1, `application-minimap-tests.rs` 1, `application-unicode-links-tests.rs` 2, `application-git-diff-tests.rs` 2, `application-settings-editor-display-tests.rs` 1). 다른 7개는 `cfg(all(test, unix))` 모듈이고 엔진 모듈은 macOS 전용이라 그 줄에만 `#[cfg(target_os = "macos")]`를 붙였습니다. `javascript-core-tests.rs`는 TypeScript 엔진이 아니라 빈 컨텍스트만 만들어 넣지 않았습니다.
- 수명: `_turn`을 fixture보다 먼저 선언해, 검사가 끝나면 fixture가 먼저 drop되고(`on_exit`가 TS 작업 스레드까지 끝냄, 1번 검사의 `tracked_count() == 0` 단언이 근거) 그 뒤 차례가 넘어갑니다. 잠금은 한 검사에서 한 번만 받습니다(중첩 없음).
- 검사 대기 시간, 게이트 script, test-threads는 바꾸지 않았습니다. 제품 코드에는 처음에 검사용 분기를 넣지 않았고, 리뷰 반영으로 `State::jobs`에 `cfg(test)` 차례 확인 한 줄을 더했습니다(12절, 제품 빌드에는 없음).
- 다른 검사에 주는 영향: 잠금을 받지 않는 검사는 순서·결과가 바뀌지 않습니다. 차례를 기다리는 검사는 libtest 슬롯을 쥔 채 잠들어 CPU를 쓰지 않으므로 그동안 병렬도가 줄고, libtest가 기다리는 시간까지 세어 "has been running for over 60 seconds"를 찍을 수 있습니다(실패 아님). 차례를 받은 뒤의 대기(10초)는 차례를 기다린 시간을 세지 않습니다.

### 3.1 실패 → 통과 기록

| 실행 | 코드 | 명령 | 결과 |
| --- | --- | --- | --- |
| 고치기 전 재현 | 차례를 임시로 끔(`exclusive_engine_test`가 매번 새 `Mutex`를 leak해 돌려줌, 검사 helper만 바꾼 임시 변경), 임시 계측 | `taskpolicy -b cargo test … --lib --no-fail-fast -- --test-threads=16 typescript_tests --skip large_등급` | `test result: FAILED. 1 passed; 12 failed; 0 ignored; 0 measured; 1404 filtered out; finished in 23.89s`. 12개가 `application-inlay-hints-tests.rs:106:5`(예: `phase=typescript syntax diagnostics; tasks=9; lsp=[None]; documents=[("typescript", Normal, 0)]`, `phase=typescript references peek; tasks=10; …`)와 f2 rename의 `application-json-tests.rs:70:13`. 첫 진단 18.5~18.8초(살아 있는 엔진 12~13개). TS 검사만 돌았으므로 다른 검사의 부하 없이 TS 검사끼리로 재현됨 |
| 고친 뒤 | 차례 켬, 임시 계측, 차례를 쥔 채 panic하는 임시 검사 1개(`diag_차례를_쥔_검사가_panic해도_다음_검사가_차례를_받는다`) | `taskpolicy -b cargo test … --lib --no-fail-fast -- --test-threads=16 --nocapture typescript_tests diag_차례를` | `test result: FAILED. 14 passed; 1 failed; 0 ignored; 0 measured; 1403 filtered out; finished in 76.65s`. 실패 1은 의도한 임시 panic 검사뿐. 그 검사는 TS 검사 4개 뒤에 차례를 받아 panic했고 남은 TS 검사 10개가 이어서 차례를 받아 통과(막힘 없음). 각 검사의 첫 진단 2.9~5.3초, 살아 있는 엔진은 매번 1개 |

- 두 행은 명령이 다릅니다(리뷰 지적). 고치기 전은 `--skip large_등급`으로 13개, 고친 뒤는 14개와 의도한 panic 임시 검사 1개입니다. 그래서 "12/13 → 0/14"는 같은 14개의 비교가 아닙니다. 두 실행에 모두 있는 13개끼리 보면 12/13 실패 → 0/13 실패이고, 고친 뒤 실행에는 large 등급 검사와 panic 임시 검사가 더해져 있었습니다(둘 다 차례를 받아 한 번에 하나씩 돌았으므로 동시 엔진 수는 늘리지 않음).

## 4. large 등급 검사의 늦은 관찰 노출(같은 묶음에서 확인)

- fix-desktop-9 restore QA 10절이 남긴 "목록 밖 같은 모양": `실제_app_ts_large_등급_문서는_…`은 `observe_tier`(`application-typescript-tests.rs` `observe_tier`)로 `Large` 등급을 store에만 씁니다. 늦게 온 재검사 관찰이 디스크 판정(`Normal`)으로 되돌리면 실패할 수 있습니다.
- 주입 I1(임시, 지움, restore QA 4.1절과 같은 방법): `Large` 표시 직후 `services.events.publish(AppEvent::FsRescanRequired { project_id })`를 넣고 관찰이 줄 섰다 끝날 때까지 logic+paint를 돌린 뒤 원래 검사를 이어 감. 명령 `cargo test --quiet … --lib --no-fail-fast -- --test-threads=1 --nocapture 실제_app_ts_large_등급` → `panicked at src/application-inlay-hints-tests.rs:106:5: phase=large document leaves the built-in service; tasks=8; lsp=[None]; documents=[("typescript", Normal, 0)]`(등급이 `Normal`로 되돌아가 내장 서비스에서 빠지지 않음). 노출 확인.
- 수정: fixture 직후(검사 자신의 단계 앞)에 공용 `quiesce_file_observations`를 부릅니다(restore 묶음이 11곳에 쓴 것과 같음: 시작 복원 정착 → 감시자 떼기와 정지 대기 → 관찰 비움). 이 검사의 뒤 단계는 감시자 이벤트에 기대지 않습니다(파일 쓰기 없음, `Normal` 복귀도 `observe_tier`로 직접 씀). restore QA 4.1절처럼 I1은 늦은 관찰 자체를 만들어 넣는 주입이라 고친 뒤 다시 돌리지 않았고, 근거는 출처 제거와 6절의 단독 30회입니다.

## 5. 제품 쪽 시작 비용(메인 채택 결정 3)

- 엔진 시작(무부하 약 100 ms)의 구성(기존 측정 검사 `측정_엔진_시작과_첫_요청의_시간과_메모리`): gzip 풀기 38 ms(`typescriptServices.js.gz` 1,573,071 + `lib.js.gz` 434,223 바이트), 서비스 스크립트 평가 58 ms, lib 문자열 스크립트 평가 5 ms. 첫 심볼 29 ms, 첫 진단 917 ms, 다음 진단 0.2 ms, 상주 메모리 +142 MiB.
- 첫 진단의 구성(임시 검사, 지움, 무부하 단독): `libFileMap`의 lib 100개(3,141,711자)를 `ts.createSourceFile`로 파싱 1,038 ms, 같은 컨텍스트에서 다시 파싱 1,032 ms, `lib.esnext.full.d.ts`로 만든 프로그램은 파일 87개(2,495,916자) 825 ms. 즉 첫 진단의 약 0.9초는 TypeScript가 프로그램을 만들며 lib 선언 87개를 파싱하는 비용이고, 같은 컨텍스트에서 두 번째도 같은 시간이라 JIT 예열이 아니라 파싱 자체입니다. 원본 Monaco worker도 같은 `lib.esnext.full.d.ts` 프로그램을 만듭니다(`node_modules/monaco-editor/esm/vs/languages/features/typescript/tsWorker.js` 111~135행 `getDefaultLibFileName`, native `resources/typescript/host.js` 42~54행이 같은 판정).
- 판단: 동작을 바꾸지 않고 줄일 수 있는 것은 gzip 풀기(엔진마다 38 ms, 첫 진단의 4% 남짓)를 프로세스에 한 번으로 줄이는 정도인데, 그러려면 풀린 스크립트 약 수 MB를 프로세스 수명 동안 들고 있어야 하고 제품의 엔진은 프로세스당 하나라 얻는 것이 없어 하지 않았습니다. 바이트코드 캐시는 시스템 JavaScriptCore C API에 공개 함수가 없습니다(`javascript-core.rs`가 쓰는 `JSEvaluateScript` 계열뿐). lib 파싱을 엔진끼리 나누려면 엔진(VM)을 프로세스에서 공유해야 하는데 이는 제품 구조 변경이라 구현하지 않고 결정 항목으로 넘깁니다(needsUserDecision).

## 6. 고친 뒤 실행(최종 코드. 실행 3~6만 6.2절의 출력 전용 임시 계측을 둠, 표에 표시)

공통 명령: `taskpolicy -b cargo test --manifest-path <앱> --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<N> --skip <휴지통 검사 3개>`(앱 lib에는 휴지통 검사가 없어 `--skip`은 효과 없음, `tests/explorer-delete.rs`는 실행하지 않음). 빌드는 먼저 보통 우선순위 `cargo test --no-run`으로 했습니다. 다른 lane이 함께 빌드·검사해 실행 시간이 깁니다.

### 6.0 내장 TS 검사 단독 30회(새 기준 `ca8c5f62` + 이 lane 변경)

- 명령: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> typescript_tests 30 4 editor_typescript::tests`(필터 두 개: `typescript_tests` 14개와 `editor_typescript::tests` 7개, 그 가운데 엔진을 띄우는 것 19개).
- 결과: `summary: 30 ok, 0 failed, filter=typescript_tests, test-threads=4`. 30회 모두 `test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 1400 filtered out`, 한 회 45.8~60.6초.
- 차례 잠금으로 엔진 검사 19개가 한 번에 하나씩 돌므로 4-thread여도 이 묶음의 실행 시간은 엔진 검사 시간의 합에 가깝습니다(고치기 전 4-thread 단독 실행 시간은 기록이 없어 비교하지 않음).

### 6.1 앱 lib 전체(저우선순위)

| 실행 | threads | 결과 | 내장 TS 검사 실패(고치기 전 → 뒤) | 그 밖 실패 |
| --- | --- | --- | --- | --- |
| 고치기 전(2.3절, 임시 계측) | 16 | `1397 passed; 17 failed`(362.64초) | `typescript_tests` 13 | 4(2.3절) |
| 1 | 16 | `test result: FAILED. 1413 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 305.77s` | 0(`typescript_tests` 14, `editor_typescript::tests` 7, 차례를 받는 다른 7개 모두 ok) | `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(`application-startup-tests.rs:3582:5: assertion failed: peek_trigger_deadline > Instant::now()`, F8 뒤 강조 그리기 deadline을 실제 시계로 단언. 내장 TS·엔진과 무관, 10절) |

아래부터 새 기준(`ca8c5f62` + 이 lane 변경)입니다. "계측"은 6.2절의 임시 출력(검사 출력에 갇혀 실패한 검사에서만 보임, 동작 변경 없음)을 둔 실행입니다. 한 실행이 끝난 뒤 다음 실행을 시작했고, 같은 시간에 fix-desktop-16·17 lane이 빌드·검사했습니다.

| 실행 | threads | 결과 | 내장 TS 검사 실패 | 그 밖 실패 |
| --- | --- | --- | --- | --- |
| 2(최종 코드) | 4 | `test result: FAILED. 1420 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 461.37s` | 1: `typescript_tests::실제_app_vtsls_세션이_…`(`phase=built-in typescript service after the session; tasks=9; lsp=[None]; documents=[("typescript", Normal, 0)]`, 계측 전이라 값 없음) | 0 |
| 3(계측) | 8 | `test result: FAILED. 1420 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 333.22s` | 0 | `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_…`(`application-startup-tests.rs:47:5: phase=active-documentation-before-exit; shutting_down=false; closing=false; host=true; tasks=10`, 엔진을 띄우지 않는 검사, 앞 lane들부터 알려진 흔들림) |
| 4(계측) | 16 | `test result: FAILED. 1416 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 389.40s` | 4: 빠른수정(`phase=typescript syntax markers`), 섞인 줄바꿈(`phase=mixed line ending syntax marker`), 완성·hover(`phase=typescript highlights`), vtsls 세션(`phase=built-in typescript service before the session`). 모두 첫 진단 대기, 값은 6.2절 | `terminal_agent_tests::실제_app_보조창_task_runner는_…`(`application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`, 엔진 무관, fix-desktop-9 remaining에서 deferred) |

| 5(계측) | 4 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 551.51s` | 0(차례를 기다린 `editor_typescript::tests` 2개에 libtest의 "has been running for over 60 seconds" 경고, 실패 아님) | 0 |
| 6(계측) | 8 | `test result: FAILED. 1407 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 810.49s`(실행 중 부하 평균 25.5 / 26.19 / 21.37, 18코어. 다른 lane 부하) | 12: `typescript_tests` 11(JS hover·JS 포맷·JS 진단·f2 rename·large 등급·본문 메뉴·섞인 줄바꿈·peek·문서 포맷·완성 hover·vtsls 세션 전, 모두 첫 진단 대기)과 작업 스레드 검사(`editor-typescript-tests.rs:755:6: Elapsed(())`). 값은 6.2절 | 2: `startup_tests::actual_app의_아웃라인_…`(실행 3과 같은 줄·메시지), `shortcut_audit_tests::실제_app의_모든_앱_단축키는_팔레트_입력칸에_…`(`application-shortcut-audit-tests.rs:654:5: 6 of 43 shortcuts failed: … the palette input never took keyboard focus`, 엔진 무관) |

- 최종 코드(계측을 지운 뒤) 확인: `cargo test --quiet … --lib -- --test-threads=4 typescript_tests editor_typescript::tests`(보통 우선순위) → `test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 1400 filtered out; finished in 37.98s`. 계측을 지운 코드는 6.0절 30회와 실행 2의 코드와 같습니다(`git diff --stat`가 재개 시점과 같고 `rg "diag_|diag-|eprintln"` 0건).

### 6.3 고치기 전후 비교(내장 TS 검사 실패 수, 저우선순위 앱 lib 전체)

| threads | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| 4 | 0(overload QA 6.3절 실행 1), 8(같은 절 실행 2, 외부 부하 큼) | 1(실행 2), 0(실행 5) |
| 8 | 10(이 lane 지시의 로컬 기록) | 0(실행 3), 12(실행 6, 부하 평균 약 25) |
| 16 | 13(2.3절), 13(overload QA 6.1절 실행마다) | 0(실행 1, 옛 기준), 4(실행 4) |

- 외부 부하 없는 결정적 재현(3.1절): TS 검사만 16-thread에서 차례를 끄면 12/13 실패, 켜면 0/14 실패. 두 명령은 대상 수가 달라(3.1절 표 아래) 같은 13개끼리는 12/13 → 0/13입니다. `typescript_tests`의 동시 엔진 원인은 이것으로 닫았고, 작업 스레드 검사(f11-ts-worker-test)의 동시 엔진 원인은 자기 실패 실행의 값이 없어 추정입니다(1절 표, 10절).
- 앱 lib 전체 실행의 수는 외부 부하(다른 lane의 빌드·검사)에 크게 흔들립니다. 실행 6처럼 부하 평균이 코어 수를 넘으면 엔진이 하나여도 첫 진단 작업이 9.2~59.8초가 되어 고치기 전과 비슷한 수가 실패합니다. 차례 잠금은 이 부분을 줄이지 못합니다(2.5절 보조 원인, 6.2절 실측).

### 6.2 차례를 둔 뒤에도 남은 실패의 실측(실패한 실행 자체의 값)

- 임시 계측(지움): 엔진 스레드 `run`이 진단·심볼·reset 작업마다 처리 시간을, vtsls 세션 검사가 세션 전 대기 시간, 세션 소유 대기 시간, 세션 해제 뒤 `reconnect` 시각부터 세션 해제·내장 심볼·문제 목록이 처음 참이 된 시각을 stderr에 찍었습니다. 엔진 스레드도 검사의 출력 캡처를 물려받아 실패한 검사의 출력에만 나옵니다(실행 3에서 `diag-engine` 0줄 확인).
- 무부하 기준(같은 계측, vtsls 검사 단독 `--test-threads=1`): 엔진 시작을 포함한 첫 심볼 155.7 ms, 첫 진단 1.353초, 세션 전 대기 1.49초. 세션 소유 대기 236 ms(`reset` 0.4 ms). 해제 뒤: 세션 해제 8.7 ms, 내장 심볼 16.7 ms(심볼 작업 1.0 ms), 문제 목록 1.350초(진단 작업 1.334초). 즉 `reset`으로 언어 서비스를 버린 뒤 첫 진단은 TypeScript 프로그램을 다시 만들며 lib 선언을 다시 파싱해 처음과 같은 비용이 듭니다.
- 실행 4(16-thread, 저우선순위) 실패 4건, 그때 살아 있던 엔진은 차례 잠금으로 하나뿐: 엔진 시작을 포함한 첫 심볼 818.5~1,052.9 ms, 첫 진단 작업 9.237 / 12.495 / 10.248 / 10.501초. 대기는 fixture 뒤 시작하므로 심볼과 진단을 합치면 10초를 넘습니다. 무부하 대비 약 7~9배입니다. 같은 실행의 다른 내장 TS 검사 10개는 통과했습니다.
- 실행 6(8-thread, 저우선순위, 부하 평균 약 25) 실패 12건, 엔진은 역시 하나뿐: 엔진 시작을 포함한 첫 심볼 0.83~3.84초, 첫 진단 작업 9.22 / 20.86 / 59.80 / 31.14 / 15.38 / 10.51 / 11.62 / 17.30 / 16.14 / 14.38 / 11.28초(`typescript_tests` 11개). 작업 스레드 검사(f11-ts-worker-test)는 첫 심볼 5.22초, TypeScript 첫 진단 20.27초, JavaScript 첫 진단 17.09초로 `settle`의 30초를 넘겨 `Elapsed`(755행, 고치기 전 기록의 744행과 같은 `settle` 대기)로 실패했습니다. 이 검사는 TypeScript·JavaScript 두 언어 서비스가 각각 프로그램을 만들어 lib 파싱을 두 번 합니다.
- 판정: 동시 엔진 수 원인(2.5절 주원인)은 차례로 없앴고(고치기 전 16-thread 13개 → 실행 1(옛 기준) 0개, 실행 4 4개), 남은 실패는 엔진 하나가 다른 검사와 다른 lane의 CPU 부하 아래 저우선순위로 돌며 첫 진단이 10초를 넘는 것입니다(2.5절 보조 원인, 이번에 실패한 실행에서 값을 실측). 실행 2의 vtsls 실패도 세션 뒤 첫 진단(무부하 1.33초)이 10초를 넘은 같은 모양으로 보지만 그 실행에는 계측이 없어 값으로 확인하지 못했습니다.
- 세션 해제 뒤 비용과 원본: native는 세션이 언어를 소유하면 엔진은 두고 그 언어의 언어 서비스만 `reset`(host.js `reset`: `service.dispose()`)하고, 해제 뒤 첫 요청에서 서비스를 다시 만듭니다. 원본은 세션 소유와 해제 모두 `setDiagnosticsOptions`·`setModeConfiguration`으로 설정을 바꾸고(`src/shared/lib/monaco/builtin-typescript-mode.ts` 103~104·113~114행), Monaco `WorkerManager`가 설정 변경에서 worker 자체를 멈춰 다음 요청에서 새 worker를 만듭니다(`node_modules/monaco-editor/esm/vs/languages/features/typescript/workerManager.js` 10·21~23·42행). 따라서 세션 뒤 다시 공급하는 비용은 native가 원본보다 크지 않고, 제품 결함이 아닙니다.

## 7. 정적 검사와 임시 코드

- `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0(출력은 vendor crate의 rustc 경고뿐).
- 같은 명령에 `--features inspection`: 종료 0(같음).
- `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check`: 종료 0(출력 없음). 계측을 넣기 전과 지운 뒤 두 번 실행.
- 임시 코드: 앞 작업자의 임시 검사(`diag_`로 시작하는 검사들, 2.2·3.1·5절)와 계측, 이 작업자의 6.2절 계측(`editor-typescript.rs` `run`, vtsls 검사)을 모두 지웠습니다. `rg "diag_|diag-|eprintln"`을 바뀐 세 파일에 돌려 0건입니다.
- UI crate와 taide-model은 바꾸지 않아 UI 검사와 wasm check는 해당 없습니다. 사용자에게 보이는 문구를 더하지 않아 `string_audit`도 해당 없습니다.

## 8. 원본과 다르게 둔 점

- 없음. 제품 코드는 바꾸지 않았고(검사 모듈 공개 범위 한 줄), 검사의 대기 조건·deadline·단언도 바꾸지 않았습니다. 차례 잠금은 검사 프로세스 안에서만 작동합니다.

## 9. 사용자 실기 항목

- 없음(검사 배치 수정). 참고: 제품에서는 엔진이 프로세스에 하나이고, 느린 기기에서 TS·JS 파일을 처음 열 때 첫 진단이 늦게 보일 수 있는 것은 lib 선언 파싱 비용으로 원본 worker와 같습니다(5절).

## 10. 테스트 부채

- 다른 검사의 CPU 사용(2.5절 보조 원인, 6.2절에서 실패한 실행으로 확인): 차례로 엔진은 하나가 되었지만, 그 엔진은 다른 실제 App 검사들과 CPU를 나눕니다. 실제 App 검사의 대기 helper(`inlay_hints_tests::wait` 등 파일마다 있는 `wait`·`paint_until`)는 조건이 참이 될 때까지 `logic + paint + yield_now`를 쉬지 않고 돌아 검사 하나가 코어 하나를 씁니다. 저우선순위 과부하에서 엔진 하나 + 바쁜 스레드 15개면 첫 진단이 11초를 넘습니다(2.2절). 대기 helper가 repaint 요청이나 응답 도착까지 잠드는 방식으로 바꾸면 이 부하가 줄지만, 모든 실제 App 검사 파일의 helper를 바꾸는 범위라 이 묶음에서 하지 않았습니다(11절 결정 항목). 실행이 필요해지는 때: 이미 필요합니다. 차례를 둔 뒤 16-thread 실행 4에서 4개, 외부 부하가 큰 8-thread 실행 6에서 12개, 4-thread 실행 2에서 1개가 이 원인 모양으로 실패했습니다. 게이트(보통 우선순위 4-thread)와 CI에서 다시 보이면 11절 결정이 먼저입니다.
- (리뷰 반영으로 해소, 12절) 엔진을 띄우는 검사 목록은 기본 feature 16-thread 실행의 기록(2.3절)에서 모았고, 처음에는 차례가 opt-in이라 새 TS·JS 실제 App 검사가 `exclusive_engine_test`를 빠뜨려도 실패하지 않았습니다. 지금은 엔진 작업 스레드를 띄우는 순간 차례를 확인해, 빠뜨린 검사는 그 자리에서 실패합니다.
- 차례를 기다리는 검사는 libtest 슬롯을 쥔 채 잠들어, `typescript_tests` 블록 동안 병렬도가 줄어듭니다(게이트 4-thread에서 엔진 검사 26개가 한 번에 하나씩). 이번 4-thread 실행 2·5의 전체 시간은 461초·551초였고 고치기 전 같은 조건의 시간은 외부 부하가 달라 비교하지 않았습니다.
- f11-ts-worker-test의 고치기 전 실패 실행 값은 없습니다(2.5절). 차례를 끄고 이 검사를 엔진 검사 여럿과 함께 돌려 같은 `Elapsed`를 내는 결정적 재현은 하지 않았습니다(외부 부하가 큰 시간대여서 동시 엔진 효과를 가르기 어려웠음). 실행이 필요해지는 때: 11절 결정 뒤 이 검사를 다시 다룰 때.

## 11. 결정 항목(needsUserDecision)

차례 잠금 뒤에도 남은 실패는 엔진 하나의 첫 진단(무부하 약 1.3초, lib 선언 87개 파싱)이 저우선순위 과부하에서 7~45배 느려져 검사 대기(10초, 작업 스레드 검사 30초)를 넘는 것입니다. 이 lane 규칙(대기 시간·게이트 script·test-threads 변경 금지, 제품 구조 변경 금지) 안에서 더 할 수 있는 것이 없어 다음 중 결정이 필요합니다. 추천 순서대로 적습니다.

1. (추천) 실제 App 검사의 대기 helper가 조건이 참이 될 때까지 쉬지 않고 프레임을 돌리는 대신, egui repaint 요청이나 응답 도착까지 잠들게 바꿉니다. 모든 실제 App 검사의 CPU 사용이 줄어 엔진 몫이 늘어납니다. 범위: `application-*-tests.rs`의 `wait`·`paint_until` 계열 helper 전부, 시간에 기대는 검사(원인 유형 사)와의 상호작용 확인이 필요합니다.
2. 내장 TS 검사의 첫 진단 대기만 따로 늘립니다(지금 10초). 과부하 실측 최대값은 59.8초라 늘려도 외부 부하에 따라 다시 넘을 수 있습니다. lane 규칙상 사용자 결정 항목입니다.
3. 제품 구조 변경: 프로세스 안에서 lib 선언 파싱 결과를 엔진·언어 서비스끼리 나누거나(공유 DocumentRegistry, 엔진 공유), 문법 진단·navigation tree처럼 프로그램이 필요 없는 기능을 프로그램 없이 계산합니다. 원본 Monaco worker는 매번 프로그램을 만들므로 원본보다 빨라지는 구조 변경이고, 측정값(5절, 6.2절)만 남깁니다.
4. 저우선순위·외부 부하 실행은 게이트 조건(보통 우선순위 4-thread)이 아니라고 보고 지금 상태를 받아들입니다. 이번 실행 가운데 보통 우선순위는 6.0절 30회와 최종 확인 1회뿐이며 모두 0 실패입니다.

## 12. 수정(fix-desktop-11 lane 리뷰 반영, 2026-12-16)

차단 항목은 없었습니다. 과대 판정 2건과 이 묶음에 걸린 비차단 항목을 아래처럼 처리했습니다.

### 12.1 과대 판정

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| 게이트 줄이 "내장 TS 서비스 검사의 대기 초과 원인을 실측했습니다"라고만 해, 작업 스레드 검사(f11-ts-worker-test)의 동시 엔진 원인이 추정이라는 구분이 없음 | 맞음. 1절 표와 10절에는 추정으로 적혀 있고, 게이트 줄과 6.3절 문장에는 그 구분이 없었음 | 게이트 줄을 "`typescript_tests`의 원인은 실측, 작업 스레드 검사의 동시 엔진 원인은 고치기 전 자기 실패 실행의 값이 없어 추정"으로 고침. 6.3절 문장도 같게 고침 |
| "12/13 → 0/14"는 명령이 달라(고치기 전 `--skip large_등급` 13개, 고친 뒤 14개와 의도한 panic 검사 1개) 같은 14개 비교가 아님 | 맞음 | 3.1절 표 아래에 명령 차이와 같은 13개끼리의 비교(12/13 → 0/13)를 적고, 6.3절과 게이트 줄에도 같은 주를 붙임 |

### 12.2 비차단 항목

| 리뷰 항목 | 판정 | 처리 |
| --- | --- | --- |
| 차례 잠금이 opt-in이라 새 TS·JS 실제 App 검사가 `exclusive_engine_test`를 빠뜨리면 동시 엔진이 조용히 되살아남 | 맞음 | 강제로 바꿈(12.3절). 엔진 작업 스레드를 띄우는 `State::jobs`에서 `cfg(test)`로 "이 검사 스레드가 차례를 쥐고 있는지"를 확인하고, 아니면 엔진을 띄우기 전에 그 검사를 실패시킴 |
| `exclusive_engine_test`의 `///` 두 줄은 `pub(crate)` 검사 helper라 "공개 API의 영어 doc 주석만 예외" 규칙의 대상이 아님 | 리뷰 반박 | 프로젝트 규칙 `docs/handoff/native-completion/04-rules-and-conventions.md` 1.1절은 "의미가 자명하지 않은 공개(또는 `pub(crate)`) 항목의 영어 `///` doc comment"를 예외로 둡니다. 이 함수는 panic에도 차례가 풀린다는 것과(이번에 더한) 차례 없이 엔진을 띄우면 실패한다는 것이 이름으로 드러나지 않아 doc 주석을 두고 한 줄을 더했습니다. 새 `//` 주석은 없음 |
| 차례 잠금은 엔진 검사에 한해 test-threads=1을 거는 것과 같은 효과(4-thread 게이트에서 `typescript_tests` 블록 동안 slot 3개가 놀고 60초 경고) | 사실 확인 | 코드 변경 없음. 게이트의 test-threads·script는 바꾸지 않았고, 차례는 2.3절에서 실측한 원인(같은 프로세스의 동시 엔진)만 막습니다. "게이트 test-threads 변경 금지"와 같은 부류로 볼지는 메인 판단 항목으로 넘깁니다(needsUserDecision). 같은 부류로 보면 대안은 동시 엔진 수를 작은 수(예: 2)로 묶는 세마포어입니다. 2.2절 표의 저우선순위 첫 진단은 엔진 1개 3.6~3.8초, 엔진 2개 3.8~4.0초, 엔진 4개 3.9~4.3초였고, 이 값은 외부 부하가 없을 때라 과부하 실행에서의 차이는 재지 않았습니다 |
| large 등급 검사의 `quiesce_file_observations` 수정은 주입 I1으로 노출만 확인했고 고친 뒤 같은 주입을 다시 돌리지 않음 | 맞음, 기록과 같음 | 변경 없음(4절의 이유: I1은 늦은 관찰 자체를 만들어 넣는 주입이라 quiesce와 모순). 근거는 출처 제거와 6.0절 단독 30회이며 "실패 → 통과" 한 쌍이 아님을 그대로 둡니다 |

### 12.3 차례 강제(`editor-typescript-tests.rs`, `editor-typescript.rs`)

- 차례를 쥔 검사 스레드를 기록합니다: `exclusive_engine_test()`는 tokio 잠금을 받은 뒤 `ENGINE_TURN_HOLDER`에 지금 스레드 id를 넣은 `EngineTurn`을 돌려주고, `EngineTurn`이 drop될 때(panic unwind 포함) 기록을 지운 뒤 잠금을 놓습니다(구조체 `Drop`이 필드보다 먼저 돎). 비동기 작업 스레드 검사도 같은 `EngineTurn`을 씁니다(`tokio::test` 본문은 `block_on`으로 검사 스레드에서 돌아 같은 스레드 id).
- 확인: `State::jobs`가 엔진 작업 스레드를 새로 띄우기 직전에 `#[cfg(test)] tests::assert_engine_turn();`. 기록된 차례 보유 스레드가 지금 스레드가 아니면 `ENGINE_TURN_MISSING` 메시지와 검사 이름(스레드 이름)으로 panic합니다. 다른 검사가 차례를 쥐고 있어도 지금 스레드가 아니면 실패하므로, 빠뜨린 검사는 실행 순서와 무관하게 결정적으로 실패합니다. 이미 panic 중이면(fixture drop이 다시 프레임을 돌릴 때) 확인하지 않아 이중 panic으로 검사 프로세스가 abort되지 않습니다.
- `State::jobs`는 `tick`에서 심볼·진단 작업이 있을 때만 엔진 작업 스레드를 띄우고, 그 첫 작업이 엔진을 시작합니다(`run` → `answer` → `started`). `Remove`·`Reset`은 엔진을 시작하지 않고 기존 작업 스레드에만 보냅니다. 따라서 확인 지점은 "이 앱이 엔진을 띄우는 순간"과 같습니다. `Engine::start`를 직접 부르는 oracle·측정 검사 4개는 이 경로를 지나지 않고 차례를 직접 받습니다.
- 제품 빌드(`cfg(test)` 아님)에는 확인 줄이 없어 데스크톱 동작은 같습니다. 같은 모양의 선례: `domains/editor.rs`의 `#[cfg(test)]` 문장(1811·1814·4363행 부근).

### 12.4 실패 → 통과 기록과 확인

| 실행 | 코드 | 명령 | 결과 |
| --- | --- | --- | --- |
| 새 검사, 확인 없이 | `EngineTurn`과 새 검사만 넣고 `State::jobs`의 확인 줄은 아직 없음 | `cargo test --quiet … --lib -- --test-threads=2 차례_없이_내장_엔진을` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.13s`(`src/editor-typescript-tests.rs:940:10: called Option::unwrap() on a None value`, 차례 없이 `tick`이 작업 스레드를 띄우고 panic하지 않음) |
| 새 검사, 확인 뒤 | 확인 줄 추가 | 같은 명령 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1421 filtered out; finished in 0.03s`. 새 검사는 panic 메시지가 `ENGINE_TURN_MISSING`으로 시작하고 `tasks.tracked_count() == 0`(작업 스레드를 띄우기 전에 멈춤)을 단언 |
| inspection 게이트 묶음 | 최종 코드 | `cargo test --quiet … --features inspection --lib -- --test-threads=2 emmet_tests sticky_definition_tests` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 1413 filtered out; finished in 1.98s`. emmet의 jsx·tsx 검사는 `typescriptreact`·`javascriptreact` 문서라 내장 서비스 대상이 아니어서(`editor-typescript.rs` `Language::of`는 `typescript`·`javascript`만, 작업 스레드 검사의 `react` 문서 단언과 같음) 엔진을 띄우지 않음을 확인 |
| 앱 lib 전체(저우선순위) | 최종 코드(차례 확인, json·unicode 진단 helper, `Scene::until` 메시지 포함) | `taskpolicy -b cargo test … --lib --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>` | `test result: ok. 1422 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 383.82s`. 고치기 전 같은 명령의 최근 기록은 remaining 묶음 실행 6~8의 `1421 passed`이고, 하나 늘어난 것은 새 차례 확인 검사입니다. 엔진을 띄우는 기존 검사 가운데 차례 확인에 걸린 것이 없어, 3절의 차례를 받는 검사 목록(26개)이 기본 feature에서 빠짐없음을 확인(inspection 게이트 묶음은 위 행). 60초 경고는 단축키 감사 검사 한 건뿐 |
| 정적 검사 | 최종 코드 | `cargo check --quiet … --all-targets`, `cargo clippy --quiet … --all-targets --no-deps -- -D warnings`(기본, `--features inspection`), `cargo fmt … -- --check`, `cargo test --quiet … --lib -- string_audit` | 모두 종료 0(출력은 vendor crate의 rustc 경고뿐), `string_audit` `2 passed; 0 failed`. 임시 코드 없음(`git diff -G "DIAG\|diag_\|eprintln!\|thread::sleep\|from_millis\|#\[allow\|#\[ignore" --stat`는 앞 묶음의 `editor-highlights.rs` 상수 줄만) |

- 데스크톱 쪽: 바꾼 제품 파일은 `editor-typescript.rs`의 `cfg(test)` 한 줄뿐이고 UI crate·taide-model은 바꾸지 않아 UI 검사와 wasm check는 해당 없습니다.
- 사용자 실기 항목: 없음(검사 인프라만).
