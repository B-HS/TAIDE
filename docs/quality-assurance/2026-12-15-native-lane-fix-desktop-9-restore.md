# fix-desktop-9 lane 1/2 (restore): 시작 감시자 복원의 재검사 순서와 store에만 쓴 metadata 검사

- 날짜: 2026-12-15
- worktree: `TAIDE-lanes/fix-desktop-9`(브랜치 `lane/fix-desktop-9`, 시작 때 미커밋 변경 없음), cargo target `TAIDE-lanes/targets/fix-desktop-9`
- 대상 ID: f9-restore-publish(제품 코드, 메인 채택 결정), f9-store-metadata(검사)
- 출발점: `2026-12-14-native-lane-fix-desktop-8-sweep.md` 3·4.1·4.10·10·11절, `2026-12-14-native-lane-fix-desktop-4-overload.md` 3.3·9·10절, `…-navigation.md` 10·11절, `…-exit.md` 8·9절, `docs/bug/2026-12-14-native-app-test-flake-readonly-mark-late-observation.md`
- 제품 변경 기록: `docs/bug/2026-12-15-native-startup-rescan-publish-order.md`
- 기능표: 근거가 바뀐 행이 없어 고치지 않았습니다. 시작 감시자 복원 순서는 어느 행의 완료 근거에도 쓰이지 않고(행 목록을 `watcher`·`감시자`·`복원`으로 찾아 확인), 사용자에게 보이는 동작이 같습니다(2절).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| f9-restore-publish | fixed | `native/taide-native-app/src/projects.rs`(제품), `application-file-loading-tests.rs`(새 검사) | `file_loading_tests::실제_느린_감시자_복원은_재검사를_알린_뒤에만_잠금을_놓아_정착_뒤_재검사_관찰이_없다`(고치기 전 실패, 고친 뒤 통과, 단독 30회는 5절) |
| f9-store-metadata | fixed | 검사 파일 8개(`application-code-actions-tests.rs`, `…-context-menu-…`, `…-html-…`, `…-ide-selection-…`, `…-inlay-hints-…`, `…-json-…`, `…-sticky-definition-…`, `…-tab-boundary-…`), 공용 helper는 `application-inlay-hints-tests.rs`로 옮김(`…-open-and-go-…`, `…-file-loading-…`가 가져다 씀) | 16곳 판정은 4절. 늦은 재검사 주입으로 재현한 9개 검사의 9곳(3·4·5·7·10·12·13·15·16)과, 같은 검사(곳 7)에 있어 자리별 주입 없이 코드로 노출을 판정한 2곳(8·9)은 `quiesce_file_observations`로 고쳤고, 재현되지 않은 5곳은 근거와 함께 그대로 두었습니다 |

같은 경로의 앞 lane 판정 갱신:

| 앞 판정 | 지금 | 근거 |
| --- | --- | --- |
| fix-desktop-4 `d4-overload-reject-cache`(partial, 남은 것: 시작 복원 rescan의 늦은 publish 경합) | 시작 복원 출처의 남은 경합 닫힘. 실제 감시자의 과부하 `RescanRequired` 출처는 제품에서 없앤 것이 아니라 검사가 공용 `quiesce_file_observations`로 감시자를 떼어 피합니다 | 3.4·3.5절 |
| fix-desktop-4 navigation 11.5절(감시자를 뗀 뒤 남은 근원: 잠금 해제 뒤 publish) | 시작 복원 출처는 닫힘. 실제 감시자 출처는 검사가 감시자를 떼어 피함(제품에서 없애지 않음) | 3.4·3.5절 |
| fix-desktop-8 sweep 10절 첫 항목(store에만 metadata를 쓰는 16곳) | 4절 표로 판정 | 4절 |

## 2. 원본 근거

- 원본 `src-tauri/src/domain/project/commands.rs` 680~763행 `restore_project_watchers`: 감시자 build는 잠금 밖, 등록은 `begin_mutation` 안(723~735행), 잠금을 놓은 뒤(736행) 열린 파일 경로의 `FsChanged{Modified}`(739~756행)와 `GitStatusChanged`(758~762행)를 emit합니다.
- 원본에서 그 emit은 webview로 가는 비동기 IPC이고, 프런트엔드의 query 무효화(`app/providers/ipc-sync-provider.tsx`)는 Rust의 mutation 잠금과 순서 관계가 없습니다. 잠금 해제 앞에 emit하든 뒤에 하든 사용자에게 보이는 결과(복원 뒤 탐색기와 열린 문서가 디스크와 맞춰짐)는 같습니다.
- native에서 publish는 UI inbox에 기록하고 repaint를 요청할 뿐이며(`application.rs` 61~72행 `PaintSink`), UI는 다음 프레임의 logic에서 inbox를 읽어(`domains/explorer_search.rs` 1290~1314행) tree 갱신과 열린 문서 관찰을 시작합니다. publish를 잠금 해제 몇 줄 앞으로 옮겨도 이 흐름과 결과는 같고, 달라지는 것은 "잠금을 얻은 쪽은 재검사가 이미 inbox에 있음을 안다"는 순서 보장뿐입니다.
- native가 원본의 열린 경로 `FsChanged` 대신 프로젝트 `FsRescanRequired`를 보내는 것은 이번 변경 전부터의 설계이고 이번에 바꾸지 않았습니다.

## 3. f9-restore-publish

### 3.1 원인

`NativeProjects::restore_watchers`(`projects.rs`)는 `attach`가 잠금 안에서 감시자를 넣고 잠금을 놓은 뒤(고치기 전 177행), 돌아와서 `invalidate_status`와 `FsRescanRequired` publish를 했습니다(고치기 전 78~84행). 사이에 await는 없지만 복원 스레드가 그 사이에서 밀리면, 검사 helper `settle_startup_observations`가 기다리는 세 조건(감시자 있음, 잠금 획득·해제, 파일 관찰 없음)이 모두 참이 된 뒤에 재검사가 도착합니다. 그 관찰은 store에만 쓴 metadata를 되돌리고(4절), 거절 캐시를 지우며(fix-desktop-4 overload 3.3절), 프레임을 멈춘 동안 잠금을 쥡니다(fix-desktop-4 navigation 11절). 원인 유형 (마)의 근원입니다.

### 3.2 교착 검토

잠금 안에서 publish해도 교착이 없습니다(코드 근거는 bug 문서 "교착 검토" 절).

- `services.events` = `event_relay::Relay`(`bootstrap.rs` 233행) → `GitEvents::record`(FsRescanRequired는 무시) → `PaintSink::publish`: 일곱 inbox의 std `Mutex`·atomic과 `request_repaint`뿐이고 `begin_mutation`을 기다리는 구독자가 없습니다.
- `GitStore::invalidate_status`는 store 안 std `Mutex`만 씁니다.
- 같은 sink로 잠금 안에서 publish하는 선례가 이미 있습니다: `attach`의 `GitStatusChanged`, `project_actions::project_close`(`crates/taide-runtime/src/project_actions.rs` 474~497행).
- 재검사가 일으키는 잠금 사용(`RefreshTree`, `ObserveFile`)은 UI가 다음 프레임에 host로 보내는 별도 작업이고 복원은 publish 직후 await 없이 잠금을 놓습니다.

그래서 지시의 대안("복원 완료를 앱 상태로 남김")은 쓰지 않고 순서를 바꿨습니다.

### 3.3 수정

- `attach` 본문을 guard를 돌려주는 `attach_holding_mutation`으로 옮겼습니다. `attach`(프로젝트 열기 경로 `attach_project_capabilities`)는 그 guard를 바로 놓으므로 동작이 같습니다.
- `restore_watchers`는 guard를 쥔 채 `invalidate_status`와 `FsRescanRequired` publish를 한 뒤 guard를 놓습니다.
- 실제 앱 경로: `main.rs` → `NativeApplication::new`가 `Command::RestoreWatchers`를 제출(`application.rs` 403~405행) → host `domains/explorer_search.rs` 270~291행이 `NativeProjects::new(services).restore_watchers()`를 transient task로 실행. 새 검사는 이 같은 제품 함수를 실제 App의 state·task·event sink에 붙여 App runtime에서 돌립니다(재검사 publish에서 한 번 멈추는 sink `RescanPause`만 앞에 끼움, 멈춘 뒤 App sink로 그대로 넘김). hook 조정은 사용자 홈을 건드리지 않도록 빈 closure(`with_hook_reconcile`)로 바꿨고 fixture 설정도 hooks off입니다.

### 3.4 검사와 실패 → 통과

새 검사 `실제_느린_감시자_복원은_재검사를_알린_뒤에만_잠금을_놓아_정착_뒤_재검사_관찰이_없다`(`application-file-loading-tests.rs`):

1. `quiesce_file_observations`로 시작 복원·감시자 관찰을 정착시키고 감시자를 뗌
2. `restore_with_paused_rescan`: 복원을 다시 돌려 재검사 publish에서 멈춤(복원 스레드가 밀린 상태)
3. 멈춘 동안 감시자가 다시 들어갔는지, 잠금을 바로 얻을 수 있는지(`begin_mutation().now_or_never()`)를 기록
4. 멈춤을 풀고 복원 task 완료를 기다린 뒤 "멈춘 동안 잠금을 얻을 수 있었다면 실패"를 단언(얻을 수 있었다면 `settle_startup_observations`가 재검사 전에 끝날 수 있음)
5. 실제 `settle_startup_observations`를 부르고 한 프레임 더 그린 뒤 파일 관찰이 없음을 단언(정착 뒤 늦은 재검사 관찰이 없음)

| 실행 | 명령(공통 꼬리 생략) | 결과 |
| --- | --- | --- |
| 고치기 전 | `cargo test … --lib -- 실제_느린_감시자_복원은 diag_restore_late_rescan --test-threads=2 --nocapture` | `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 0.86s`. 새 검사 `panicked at src/application-file-loading-tests.rs:338:5: the watcher restore released the mutation lock before publishing its rescan, so settle_startup_observations could finish before that rescan's file observation`. 임시 증상 검사(지움): 멈춘 동안 `settle_startup_observations`가 끝나고(`DIAG settle finished while the restore rescan was paused`) 멈춤을 푼 한 프레임 뒤 `DIAG after settle: pending={}; observing={DocumentId(1)}`, `panicked at src/application-file-loading-tests.rs:374:5: DIAG late restore rescan observation after settle` |
| 고친 뒤 | `cargo test … --lib -- 실제_느린_감시자_복원은 projects::tests 실제_거절_캐시는 open_and_go_tests --test-threads=2` | `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1373 filtered out; finished in 3.62s`(새 검사, `projects::tests` 3개, 거절 캐시, `open_and_go_tests` 7개) |

검사 수: 이 묶음 전 앱 lib 기본 feature 1383개, 새 검사 하나를 더해 1384개입니다(inspection 1393개).

### 3.5 helper 정리와 앞 lane 판정

- `settle_startup_observations`는 그대로 두었습니다. 세 조건 가운데 "잠금 획득·해제"가 이제 "복원 재검사가 inbox에 있음"을 뜻하고, 이어지는 "파일 관찰 없음" 대기의 첫 logic이 그 재검사를 소비해 관찰을 끝까지 기다립니다. 새 검사 5단계가 이 보장을 실제 helper로 확인합니다. 관찰 없음 판정은 공용 `has_no_file_observation`으로 바꿨습니다(같은 식).
- fix-desktop-4가 open-and-go 검사에 둔 `quiesce_file_observations`(정착 → 프로젝트 감시자 떼기 → 정지 대기 → 관찰 비움)와 `has_no_file_observation`을 공용 harness `application-inlay-hints-tests.rs`로 옮겼습니다. open-and-go·거절 캐시·4절의 검사가 같은 함수를 씁니다(거절 캐시 검사에 있던 같은 단계 인라인 코드를 이 함수 호출로 바꿈, 마지막 관찰 비움 대기가 더해짐).
- 거절 캐시 검사(fix-desktop-4 overload partial): 남은 것은 "settle이 잠금 해제를 본 뒤 publish가 늦게 오는 경합"이었습니다. 고친 순서에서는 잠금을 얻은 시점에 재검사가 이미 inbox에 있고 정착 대기가 그것을 소비하므로 이 경합이 닫혔습니다. 근거: 새 검사(멈춘 복원에서 잠금을 얻을 수 없음, 정착 뒤 관찰 없음), fix-desktop-4가 같은 단언을 늦은 `FsRescanRequired`로 재현한 기록(overload 2절), 거절 캐시 검사 단독 30회(5절). 이 판정은 시작 복원 출처에 한합니다. 실제 감시자의 과부하 `RescanRequired`(와 검사 자신의 파일 쓰기에서 오는 감시자 이벤트)는 제품에서 없앤 것이 아니라 검사가 `quiesce_file_observations`로 감시자를 떼고 정지를 기다려 피한 것이며, 이 출처는 `docs/bug/2026-12-15-native-startup-rescan-publish-order.md` '남은 것'과 같이 남아 있습니다. 이 한정 아래에서 판정을 fixed로 올릴 수 있습니다(병합 때 메인이 overload QA에 반영).
- navigation 11.5절의 남은 근원도 같은 한정(시작 복원 출처는 닫힘, 실제 감시자 출처는 감시자를 떼어 피함)으로 닫혔습니다. `settle_without_frames`의 전제 단언은 그대로 둡니다.

## 4. f9-store-metadata: 16곳 판정

### 4.1 방법

- 주입(I1, 임시, 지움): 표시 직후(또는 그 표시를 비교하는 `before` 스냅샷 직후) `services.events.publish(AppEvent::FsRescanRequired)`를 넣고, 관찰이 줄 섰다(`!has_no_file_observation`) 끝날 때까지(`has_no_file_observation`) logic+paint를 돌린 뒤 원래 검사를 이어 갑니다. 표시 뒤에 검사가 logic을 돌리지 않는 곳(paint만)은 늦은 관찰 응답이 적용될 수 없으므로(응답은 `background_tick` → `poll`에서만 적용, `application.rs` 1066·699~709행), 그곳에는 publish만 넣어 검사 자신의 프레임으로 진행했습니다.
- 실행: `cargo test … --features inspection --lib … --no-fail-fast -- <13개 검사 이름> --test-threads=2 --nocapture` → `test result: FAILED. 4 passed; 9 failed; 0 ignored; 0 measured; 1381 filtered out; finished in 23.73s`
- 수정: 재현된 검사는 fixture 직후(검사 자신의 단계 앞)에 공용 `quiesce_file_observations`를 부릅니다. 이 함수는 시작 복원 정착(3절 순서 보장으로 이후 복원 재검사 없음) → 프로젝트 감시자 떼기와 정지 대기(이후 감시자 이벤트 없음) → 떼기 전에 기록된 이벤트의 관찰까지 비움입니다. 표시 뒤의 늦은 관찰의 출처(시작 복원, 실제 감시자의 변경·과부하 `RescanRequired`)가 모두 사라집니다. 고친 검사 가운데 감시자 이벤트에 기대는 단계는 없습니다(각 검사의 표시 뒤 단계에 프로젝트 안 파일 쓰기·탐색기 갱신 단언이 없음을 확인, JSON 검사의 untitled 저장은 저장 결과만 단언).
- 앞 lane 방법 가운데 "디스크 자체를 그 상태로 만든다"는 이번 곳들에 맞지 않았습니다: 등급(Large·ReadOnly)은 큰 파일, 언어(`plaintext`)는 확장자가 필요하고, Rust·JSON 본문에 손실 바이트를 넣으면 열린 본문과 위치 단언이 바뀝니다. 그래서 "관찰이 끝나길 기다린 뒤 쓴다"를 감시자 떼기까지 넓힌 `quiesce_file_observations`를 썼습니다(fix-desktop-4가 open-and-go에 쓴 방법).
- 수정 뒤 I1은 다시 돌리지 않았습니다. I1은 늦은 관찰 자체를 만들어 넣는 주입이라 고친 검사에서도 정의상 metadata를 되돌립니다. 고친 뒤의 근거는 출처가 남지 않는다는 것(시작 복원: 3절 새 검사, 감시자: 떼고 정지 대기)과 단독 30회입니다.

### 4.2 판정 표

줄은 기준 커밋(fix-desktop-8 sweep QA 10절 표기, 이번 작업 시작 때와 같음).

| # | 곳 | 검사 | 표시 뒤 logic | I1 결과(고치기 전) | 처리 |
| --- | --- | --- | --- | --- | --- |
| 1 | `application-selection-ranges-tests.rs` 199~203 | `selection_ranges_tests::실제_app의_기본_키는_utf16_범위를_단어와_합치고_readonly_확장축소를_재사용한다` | 없음(paint만, 마지막 단언 뒤 `exit`) | publish만 넣어 통과 | 재현 안 됨, 고치지 않음 |
| 2 | `application-code-actions-tests.rs` 758~763 | `code_actions_tests::실제_app의_여섯_수정_명령은_키와_팔레트에서_편집_후_명령과_미리보기_소유를_보존한다` | 있음(`wait_prefix`) | 통과(되돌린 뒤에도 owner revision·본문 같음: 빠른 수정은 peek 문서만 편집하고 owner의 읽기 전용을 단언하지 않음) | 재현 안 됨, 고치지 않음 |
| 3 | `application-code-actions-tests.rs` 1010~1015 | `code_actions_tests::실제_app의_비활성_자동수정_안내는_본문과_peek에서_사유와_입력_소유를_보존한다` | 있음 | `panicked at src/application-code-actions-tests.rs:1105:5: assertion failed: after.metadata.read_only` | 재현, `quiesce_file_observations` |
| 4 | `application-sticky-definition-tests.rs` 115~123 | `sticky_definition_tests::실제_읽기전용_고정줄은_비bmp문자_뒤의_utf16열로_정의를_이동하고_원문을_보존한다`(inspection) | 있음 | `panicked at src/application-sticky-definition-tests.rs:275:5: left: false right: true`(최종 `read_only` 비교) | 재현, helper `sticky_definition`에 `quiesce_file_observations`(같은 helper의 다른 두 검사도 거침) |
| 5 | `application-context-menu-tests.rs` 780~786 | `context_menu_tests::실제_터미널_실행의_추가_문서종류와_readonly는_내용을_보존한다` | 있음(반복마다 `wait`) | 첫 반복 `before` 뒤 주입: `panicked at src/application-context-menu-tests.rs:956:17: left: ("class\n  😀method\nend", 0, false, false) right: (…, 0, false, true)` | 재현, `quiesce_file_observations` |
| 6 | `application-context-menu-tests.rs` 1200~1240 | `context_menu_tests::실제_추가_메뉴는_readonly_tier와_lossy의_공급_조건을_보존한다` | 반복 안은 없음(paint만). 반복 뒤 표시는 `wait`가 있지만 뒤 단언(복사 문구·본문)이 읽기 전용과 무관 | 반복 안에 publish만 넣어 통과 | 재현 안 됨, 고치지 않음 |
| 7 | `application-json-tests.rs` 1130~1135 | `json_tests::actual_app의_json은_외부서버없이_심볼_접기와_변경된_결과를_소비한다` | 있음 | `panicked at src/application-json-tests.rs:70:13: src/application-json-tests.rs:1137:5: deadline has elapsed; … native={DocumentId(1)}`(언어가 json으로 되돌아가 내장 JSON 문서에서 빠지지 않음) | 재현, 앱 적재 대기 직후 `quiesce_file_observations` |
| 8 | `application-json-tests.rs` 1158~1163 | 7과 같은 검사 | 있음(내장 모델 대기 뒤 `assert!(readonly.metadata.read_only)`) | 같은 검사의 7번 주입이 먼저 실패해 따로 돌리지 않음. 코드로 노출 판정 | 7과 같은 수정으로 닫음 |
| 9 | `application-json-tests.rs` 1187~1192 | 7과 같은 검사 | 있음(`editor_json`에서 빠지기를 기다림, `Large` 되돌림 시 대기 초과) | 8과 같음 | 7과 같은 수정으로 닫음 |
| 10 | `application-json-tests.rs` 2484~2489 | `json_tests::actual_app의_json_hover는_내장_schema_설명을_표시하고_readonly_허용_large_제외` | 있음(`show_json_hover`의 `wait`) | `panicked at src/application-json-tests.rs:2512:5: assertion failed: application.editor_state.editor_completion.request(&application.store, view).is_none()` | 재현, fixture 직후 `quiesce_file_observations` |
| 11 | `application-json-tests.rs` 2522~2527 | 10과 같은 검사 | 없음(`Large` 표시 뒤 paint만, 그 뒤 `on_exit`) | 같은 검사의 10번 주입이 먼저 실패. paint만이라 1·6과 같은 이유로 노출 없음 | 고칠 필요 없음(10의 수정이 검사 시작에 있어 함께 보호) |
| 12 | `application-tab-boundary-tests.rs` 3509~3515 | `domains::editor::tab_boundary_tests::실제_app의_peek_내장_편집기에서_읽기전용_편집을_시도하면_그_편집기에_말풍선을_띄우고_escape는_말풍선만_닫으며_그리기_panic은_말풍선과_peek를_함께_내린다` | 있음(`step`이 logic) | `panicked at src/domains/../application-tab-boundary-tests.rs:176:9: phase=escape` | 재현, `scss_editor_ready` 직후 `quiesce_file_observations` |
| 13 | `application-ide-selection-tests.rs` 113~122 | `ide_selection_tests::실제_ide_선택은_초기_reveal을_제외하고_utf16과_readonly_본문_수명을_보존한다` | 있음 | `before` 뒤 주입: `panicked at src/application-ide-selection-tests.rs:246:5: left: (…, 0, false, false) right: (…, 0, false, true)` | 재현. 시작 복원 출처는 근원 수정으로 해소(이 검사는 이미 표시 앞에 `settle_startup_observations`를 부름, 3.4절 새 검사가 그 helper 뒤 복원 재검사가 없음을 확인). 남은 출처(실제 감시자)를 위해 `settle_startup_observations`를 `quiesce_file_observations`로 바꿈 |
| 14 | `application-code-lenses-tests.rs` 439~462 | `code_lenses_tests::실제_app의_현재줄_선택_설정_편집_readonly_tier와_종료는_렌즈_수명을_따른다` | `Normal` 반복만 있음 | `Normal` 반복 표시 뒤 주입: 통과(되돌린 뒤 `blocked` 입력도 본문을 바꾸지 않음, 10절 부채) | 재현 안 됨, 고치지 않음 |
| 15 | `application-inlay-hints-tests.rs` 784~807(지금 줄은 helper 이동으로 밀림) | `inlay_hints_tests::실제_app의_본문과_peek에_서버_힌트를_표시하고_편집_readonly_tier와_종료를_회수한다` | `Normal` 반복만 있음 | `panicked at src/application-inlay-hints-tests.rs:871:13: left: "class\n  😀method\nendxblocked" right: "class\n  😀method\nendx"` | 재현, fixture 직후 `quiesce_file_observations` |
| 16 | `application-html-tests.rs` 798~840 | `json_tests::html_tests::actual_app의_html은_경로_속성_링크를_기본_링크와_합쳐_보이고_cmd_클릭으로_url과_같은_문서_id_위치를_연다` | 있음 | `panicked at src/application-inlay-hints-tests.rs:106:5: phase=large html links; …; documents=[("html", Normal, 2)]`(등급이 Normal로 되돌아감) | 재현, fixture 직후 `quiesce_file_observations` |

정리: 주입으로 재현한 것은 9개 검사의 9곳(3·4·5·7·10·12·13·15·16)입니다. 같은 검사(곳 7)의 8·9는 자리별 주입을 돌리지 않고 코드로 노출을 판정한 2곳이며 7의 수정으로 함께 닫았습니다(재현으로 세지 않음). 재현 안 됨 5곳(1·2·6·11·14). 근원 수정만으로 닫힌 곳은 없습니다: 13번은 시작 복원 출처가 근원 수정으로 닫혔지만 I1이 만드는 늦은 관찰(실제 감시자 출처와 같은 효과)에는 여전히 노출되어 감시자도 뗐습니다. 나머지 재현 검사는 표시 앞에 시작 복원과 동기화하지 않아 복원 자체가 늦으면(순서와 무관) 노출되므로 근원 수정만으로는 닫히지 않습니다.

### 4.3 수정 뒤 실행

- `cargo test … --features inspection --lib … --no-fail-fast -- <고친 9개, 재현 안 된 검사 4개, 새 검사, 거절 캐시, open_and_go_tests, ide_selection_tests, projects::tests, 고정줄 정의클릭 2개> --test-threads=2` → `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 1364 filtered out; finished in 12.24s`

## 5. 단독 30회(이 lane 예외 2번, test-threads=4)

명령: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> 실제_느린_감시자_복원은 30 4 --features=inspection 실제_거절_캐시는 open_and_go_tests 실제_app의_비활성_자동수정_안내는 실제_읽기전용_고정줄은 실제_고정줄_정의클릭 실제_터미널_실행의_추가_문서종류와_readonly는 actual_app의_json은_외부서버없이_심볼_접기와 actual_app의_json_hover는_내장_schema_설명을 실제_app의_peek_내장_편집기에서_읽기전용_편집을 실제_ide_선택은_초기_reveal을 실제_app의_본문과_peek에_서버_힌트를 actual_app의_html은_경로_속성_링크를`

- 결과: `summary: 30 ok, 0 failed, filter=실제_느린_감시자_복원은, test-threads=4`. 매회 `test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 1373 filtered out`(5.96~7.40초).
- 매회 돈 20개: 새 검사 1, 거절 캐시 1, `open_and_go_tests` 7(옮긴 helper를 씀), 4절에서 고친 검사 9(고정줄은 같은 helper를 지나는 정의클릭 2개를 더해 3), 합 20.

## 6. 앱 lib 전체(저우선순위)

명령: `taskpolicy -b cargo test --manifest-path <앱 Cargo.toml> --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<4|8> --skip <휴지통 검사 3개>`(기본 feature, 휴지통 세 이름은 lib에 없어 `0 filtered out`, `tests/explorer-delete.rs`는 실행하지 않음). 다른 lane(fix-desktop-10)이 같은 기기에서 동시에 빌드·검사 중이었습니다. 최종 코드(임시 코드 없음)에서 실행했습니다.

| 실행 | threads | 결과 | 실패 검사와 메시지 |
| --- | --- | --- | --- |
| 1 | 4 | `test result: ok. 1384 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 260.94s` | 없음. 60초 넘게 도는 검사 경고 없음 |
| 2 | 4 | `test result: ok. 1384 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 279.09s` | 없음. 60초 넘게 도는 검사 경고 없음 |
| 3 | 8 | `test result: FAILED. 1374 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 204.07s` | 모두 `typescript_tests`(내장 TS 서비스 과부하 지연, 메인 채택 결정으로 이 lane에서 고치지 않음, 이름만 적음): `실제_app_js_파일은_javascript_서비스로_hover_완성_정의_참조와_메뉴_포맷을_공급한다`, `실제_app_js_파일은_javascript_서비스의_문법으로_진단하고_tsx는_내장_공급을_받지_않는다`, `실제_app_ts_f2_rename은_열린_ts_문서를_함께_바꾸고_lib_이름은_거절한다`(`src/application-json-tests.rs:70:13`, `:787:5: deadline has elapsed`), `실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다`, `실제_app_ts_본문_메뉴는_내장_포맷의_문서_선택_포맷을_보이고_실행하며_json_내장_포맷도_같다`, `실제_app_ts_빠른수정은_syntax_marker의_수정을_적용하고_inlay_hint와_readonly_large_조건을_따른다`, `실제_app_ts_섞인_줄바꿈_문서의_진단_심볼_포맷_rename_위치는_원문_줄바꿈과_맞는다`, `실제_app_ts_정의_참조_peek_완성과_untitled_readonly_large_조건을_따르고_peek_닫힘이_완성을_취소한다`, `실제_app_ts_파일은_외부서버없이_syntax_진단을_문제와_밑줄로_게시하고_고치면_지운다`, `실제_app_vtsls_세션이_typescript를_소유하는_동안_내장_서비스를_모두_멈추고_끝나면_다시_공급한다`. f2 rename 외 9개는 `src/application-inlay-hints-tests.rs:106:5: phase=<각 단계>; tasks=9(peek 10); lsp=[None]; documents=[("typescript"\|"javascript", Normal, 0)]`로 fix-desktop-4 overload 4.2절·sweep 2절과 같은 모양입니다. 단독 재실행 `cargo test … --lib -- typescript_tests --test-threads=2` → `test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 1370 filtered out; finished in 11.94s` |

정리: 이 묶음이 바꾼 검사·helper를 지나는 검사는 세 실행 모두에서 실패하지 않았습니다. 8-thread의 실패 10개는 모두 이 묶음과 무관한 내장 TS 서비스 지연 계열이고 단독으로 통과합니다.

추가 확인: `projects.rs`를 쓰는 통합 검사 `cargo test --quiet … --test projects … -- --test-threads=2` → `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s`(`restore_watchers`를 부르는 `실제_project_open_restore_file_tab_전체_tree와_exit가_같은_소유권을_쓴다` 포함).

## 7. 정적 검사와 임시 코드

- `cargo clippy --quiet --manifest-path <앱 Cargo.toml> --all-targets --no-deps --locked --offline --target-dir <lane target> --features inspection -- -D warnings`: 종료 0. 출력에 `taide-native-app/src` 진단과 `error` 줄 0건(남은 경고는 vendor `eframe`·`egui-input`·`wry-preview` 빌드 경고와 cargo의 `unused dependency taide-font` 안내, 모두 이번 변경 전부터 있음, Cargo.toml은 바꾸지 않음).
- 같은 명령의 기본 feature 실행(`--features` 없음, 최종 코드): 종료 0, 같은 기준 0건(남은 것은 같은 vendor 경고와 `unused dependency taide-font` 안내).
- `cargo fmt --manifest-path <앱 Cargo.toml> -- --check`: 처음에 새 검사의 `wait(…)` 줄바꿈 한 곳이 걸려 고친 뒤 종료 0(최종 코드에서 다시 실행해 출력 없음). `git diff --check` 출력 없음. 새 코드 주석·`#[allow]`·`#[ignore]`·sleep 없음.
- 임시 코드: 재현용 임시 검사 `diag_restore_late_rescan_after_settle`, 임시 helper `diag_late_rescan`, 13곳의 주입 줄(publish·`diag_late_rescan` 호출, context-menu의 한 번만 주입 표시 변수)을 모두 지웠습니다. `rg -n "DIAG|diag_|eprintln!" native/taide-native-app/src` 결과는 이번 변경 전부터 있던 줄(`file-log.rs`·`stderr-log.rs`의 `eprintln!`, `DIAGNOSTIC`이 들어간 상수 이름)뿐입니다.
- UI crate·taide-model·Cargo.toml·Cargo.lock 변경 없음이라 UI 전체 검사와 remote-web wasm check는 해당 없습니다. 사용자 문구를 더하지 않아 `string_audit`도 해당 없습니다.
- 데스크톱 동작: 제품 변경은 `projects.rs`의 publish 순서뿐입니다. 지시의 "앱 crate를 고치면 고치기 전 통과 수를 먼저 기록" 규칙을 지키지 못했습니다: 고치기 전 같은 필터의 통과 수를 기록하지 않았습니다. 04 문서 1.3절은 재현을 위해 구현을 임시로 끄지 않는다는 규칙이라 이 누락의 근거가 되지 않습니다(리뷰 지적, 2026-12-15). 고친 뒤 `projects::tests` 3개를 포함한 필터 실행이 모두 통과했고(3.4절), 앱 lib 전체 결과는 6절입니다.

## 8. 원본과 다르게 둔 점

- 없음. 복원 재검사 publish를 잠금 해제 앞으로 옮긴 것은 원본의 emit 순서(잠금 해제 뒤)와 줄 순서가 다르지만, 원본에서 그 순서는 관찰할 수 없는 순서(비동기 IPC)이고 사용자에게 보이는 결과가 같습니다(2절). native에서는 이 순서가 잠금으로 복원 완료를 확인하는 쪽에 보장을 줍니다.

## 9. 사용자 실기 항목

- 프로젝트를 연 채 앱을 끈 뒤, 그 프로젝트의 열린 파일을 다른 편집기로 고치고 앱을 다시 실행: 시작 직후 탐색기와 열린 문서가 디스크 내용으로 맞춰져야 합니다(복원 재검사). 이번 변경으로 동작이 바뀌지 않아야 합니다. 근거 2절.

## 10. 테스트 부채

- `code_lenses_tests::실제_app의_현재줄_선택_설정_편집_readonly_tier와_종료는_렌즈_수명을_따른다`의 `Normal` 반복: I1로 읽기 전용을 되돌린 뒤에도 `blocked` 입력이 본문을 바꾸지 않아 통과했습니다. CodeLens picker를 Escape로 닫은 같은 흐름에서 입력이 본문에 닿지 않는 것으로 보이며, 그렇다면 이 단언은 읽기 전용 차단을 실제로 확인하지 못합니다. 늦은 관찰로 흔들릴 위험은 없어(되돌려도 통과) 이 묶음 범위(늦은 관찰 노출) 밖이라 고치지 않았습니다. 재현 조건: 같은 검사에 I1 주입. 남은 위험: 읽기 전용 회귀를 이 검사가 놓칠 수 있음. 실행이 필요해지는 때: 이 검사를 손볼 때 Escape 뒤 본문 포커스를 기다린 다음 입력하는지 확인.
- `code_actions_tests::실제_app의_여섯_수정_명령은_…`(곳 2): owner 읽기 전용 표시가 단언에 쓰이지 않아(빠른 수정은 peek 문서만 편집) 늦은 관찰에 흔들리지 않습니다. 표시가 검사 목적에 필요한지는 이 묶음에서 판단하지 않았습니다.
- 새 검사 `실제_느린_감시자_복원은_…`의 `!can_settle_before_rescan`(리뷰 비차단 지적, 2026-12-15): 복원이 멈춘 동안 다른 작업(UI 스냅샷 읽기, 관찰 응답 등)이 우연히 잠금을 쥐고 있으면 `now_or_never`가 None이라 이전 순서에서도 통과할 수 있습니다. 새 순서에서 흔들린다는 뜻이 아니라 이전 순서로의 회귀를 놓칠 수 있다는 뜻입니다. 지금은 검사가 그 사이 프레임을 돌리지 않아 드뭅니다. 고치지 않은 이유: 리뷰 반영 묶음의 차단 항목 밖이고 지금 검사가 이전 순서에서 결정적으로 실패한 기록(3.4절)이 있습니다. 실행이 필요해지는 때: 이 검사를 손볼 때 멈춘 직후 "복원 재검사가 아직 UI inbox에 없음"을 함께 단언합니다.
- 곳 8·9(JSON 1158~1163·1187~1192)는 같은 검사의 곳 7 주입이 먼저 실패해 자리별 주입을 따로 돌리지 않았습니다. 노출은 코드(표시 뒤 logic 대기와 그 metadata에 기대는 조건)로 판정했고 곳 7과 같은 수정(검사 시작의 `quiesce_file_observations`)이 셋 모두를 덮습니다.
- 목록 밖 같은 모양: `application-typescript-tests.rs`의 `observe_tier`(1642~1654행, 1877행에서 `Large`로 store에만 씀)가 sweep 목록에 없습니다. `typescript_tests`는 내장 TS 서비스 지연(메인 채택 결정으로 이 lane에서 다루지 않음)과 같은 묶음이라 이번에 주입하지 않았습니다. 실행이 필요해지는 때: 다음 흔들림 묶음에서 I1으로 먼저 노출 확인. 같은 파일 819·825·1518·1524행과 `application-json-tests.rs` 2338~2348행은 지역 스냅샷 복사본을 순수 함수에 넘길 뿐 store에 쓰지 않아 해당 없습니다. `application-view-state-tests.rs` 1678~1698행은 디스크 자체를 손실 인코딩으로 쓰고 그 판정을 넣으므로 해당 없습니다.
- `quiesce_file_observations`는 harness 프레임(1000×700)을 그립니다. `tab_boundary_tests`는 자기 `step`(1400×1800)을 쓰므로 검사 시작에서 크기가 다른 프레임이 섞입니다. 그 뒤 단계는 매번 자기 크기로 다시 그리고 위치를 다시 읽으며, 고친 뒤 실행과 단독 30회가 통과했습니다. 남은 위험: 크기에 기대는 상태가 생기면 이 자리부터 볼 것.
- 새 검사는 시작 경로의 복원 task 자체가 아니라 같은 제품 함수를 두 번째로 돌린 복원을 멈춥니다(시작 task는 `NativeApplication::new` 안에서 바로 제출되어 검사가 sink를 끼울 수 없음). 잠금·publish 순서는 같은 함수의 같은 줄이므로 같은 경로로 봅니다.
- 앱 lib 전체 실행에서 실패한 검사는 6절에 적습니다.
