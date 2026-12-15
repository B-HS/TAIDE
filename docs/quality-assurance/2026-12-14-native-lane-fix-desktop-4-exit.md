# fix-desktop-4 lane 1/3 (exit): 앱 종료 매달림과 종료 중 프로젝트 닫힘 정리

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/fix-desktop-4`(브랜치 `lane/fix-desktop-4`), cargo target `TAIDE-lanes/targets/fix-desktop-4`
- 대상 ID: d4-exit-hang, d4-close-deferral
- 출발점: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md` 5.2절, `docs/bug/2026-12-14-native-app-test-flake-stale-shell-snapshot-close.md`, 종료 매달림 stack 기록 `TAIDE-lanes/logs/hang-sample-1214.txt`(읽기 전용)
- 기능표 행 대상이 아니므로 판정은 아래 표로 적고, 근거가 바뀐 기능표 행(shell-37·shell-93)만 비고를 덧붙였습니다.

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 결정적 재현·검사 |
| --- | --- | --- | --- | --- |
| d4-exit-hang | fixed | 검사 결함(검사 helper가 IDE 도구 호출을 작업 감독자 밖에서 돌림). 제품 종료는 같은 상황에서 기다리지 않음을 확인 | `native/taide-native-app/src/application-git-claude-history-tests.rs`(`ide_tool`·`answered`, 새 검사 1) | `실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다`: 옛 helper로 실패(10.33초, 남은 lease `native-ide-tool`), 고친 뒤 통과, `claude_history_tests` 9개 단독 30회 0 실패. 이 수정이 닫은 것은 종료 매달림이고, 매달림 뒤에 드러난 revert 흐름 실패 `phase=reverted`는 닫지 않았습니다(9절) |
| d4-close-deferral | fixed | 제품 결함(종료 대기 중 닫힘 정리 유실) + 검사 결함(앞 lane 재현 검사의 전제 단언이 무관한 이벤트로 반대로 흔들림) | `native/taide-native-app/src/domains/shell.rs`(`consume_provider_events`), `native/taide-native-app/src/application-ipc-sync-tests.rs` | `실제_app은_종료_대기_중에_미룬_닫힌_프로젝트_정리를_종료가_실패한_뒤_이어간다`: 고치기 전 `phase=released after the failed exit` 실패, 고친 뒤 통과. 전제 흔들림은 임시 검사로 결정적 실패 확인 뒤 재현 검사를 shell 작업자 문 방식으로 바꿈. 두 검사 단독 30회 0 실패 |

원인 문서: `docs/bug/2026-12-14-native-app-test-flake-claude-exit-hang.md`(검사 결함), `docs/bug/2026-12-14-native-project-close-lost-during-pending-exit.md`(제품 결함).

## 2. d4-exit-hang

### 2.1 실패 지점과 기다린 것

- stack 기록: 검사 스레드가 `Fixture::drop`(`application-project-rail-tests.rs` 25행) → `on_exit`(`application.rs` 1308행) → `exit_application` → `shutdown` → `drain_services` → `ExitDrain::wait_for_direct_exit` → `wait_for_owned_resources` → `TaskSupervisor::shutdown`(`crates/taide-runtime/src/task_supervisor.rs` 202~210행)에서 10 ms마다 polling했습니다. 이 loop는 추적 handle이 모두 끝나고 `operations`(operation lease)가 비어야 끝납니다.
- 같은 기록에서 tokio 작업자 18개는 모두 park(17개 condvar, 1개 timer·IO driver의 시간 제한 대기)였고 blocking pool의 작업 스레드는 없었습니다. 그러므로 남은 것은 실행 중인 blocking 작업이 아니라 잠든 future나 데이터가 쥔 operation lease입니다.

### 2.2 진단 과정

1. 임시 출력: `TaskSupervisor::shutdown`이 300번(3초) polling하면 남은 operation 이름·id와 끝나지 않은 추적 handle 이름을 stderr에 직접 쓰게 했습니다(libtest 출력 가로채기를 피함). 묶음 끝에 지웠고 `crates/taide-runtime`에는 diff가 없습니다.
2. 과부하 실행: 앱 lib 전체를 `taskpolicy -b … --test-threads=16`으로 세 번 돌렸습니다. 세 번 모두 claude 검사는 통과했고 종료 매달림은 재현되지 않았습니다(결과 5절). 임시 출력은 TypeScript 검사들의 종료가 `blocking:…:native-typescript-service`를 3초 넘게 기다린 것만 보였고, 그 종료들은 끝났습니다.
3. 좁힌 부하: repeat script로 `claude_history_tests`와 `typescript_tests`를 16-thread로 8번 돌렸습니다. 부하가 가벼워(각 5초) 재현되지 않았습니다.
4. 프로세스 안 경합(임시 검사, 지움): claude revert 흐름을 한 검사 안에서 6번 반복하며 같은 프로세스에 spin 스레드 16개를 돌렸습니다. 첫 반복에서 종료가 멈췄고 임시 출력은 `operations=[(28, "native-ide-tool")] handles=[]`였습니다. 검사 흐름은 `answered`로 diff 응답을 받은 뒤에만 종료하므로, 이 lease가 남았다는 것은 본문이 응답 전에 실패(panic)해 unwinding으로 종료했다는 뜻입니다. 이 실행은 출력 없이 멈춘 것을 확인하고 중단했습니다(다른 프로세스는 남지 않음을 확인).
5. 결정적 확인(임시 검사, 지움): `openDiff`를 보낸 상태에서 검사 본문이 panic하자 종료가 같은 lease를 기다렸고 `finished in 600.27s`에 끝났습니다(임시 검사의 panic 원인은 runtime 밖에서 `tokio::time::timeout`을 만든 것으로, 의도치 않게 "본문 실패 + 응답 없는 diff"를 그대로 재현했습니다).

### 2.3 원인

- 검사 helper `ide_tool`(고치기 전 `application-git-claude-history-tests.rs` 128~171행)은 `ide_tools::dispatch`를 `application.runtime.spawn`으로 돌렸습니다. 감독자에 등록되지 않은 task입니다.
- `dispatch`(`ide-tools.rs` 351행)는 `native-ide-tool` lease를 잡고, `openDiff`(174~227행)는 응답을 `IDE_DIFF_TIMEOUT` 600,000 ms(27행) 동안 기다립니다.
- claude 검사는 `isolated_state`(`application-project-rail-tests.rs` 83~97행, `ide_integration_enabled = false`)로 IDE 서버 없이 돕니다. 종료의 `ide_server::stop`(`ide-server.rs` 182~204행)은 `take_shutdown_state()`(`crates/taide-ide/src/store.rs` 115~138행)가 서버 미실행이면 `None`이라 대기 diff를 풀지 않습니다.
- 그래서 검사 본문이 수락·거절 전에 실패하면 종료가 600초를 기다리고, libtest는 그동안 실패 메시지를 내지 않아 "본문 뒤 종료 매달림"으로 보였습니다. stack의 490행(`}`)은 unwinding 정리 코드가 붙는 줄이기도 합니다.
- 앞 lane 실행에서 숨은 실패 메시지는 남지 않았습니다. 같은 흐름의 경합 재현(2.2절 4번)을 고친 helper로 다시 돌리자 두 번 모두 `panicked at src/domains/../application-git-base-tests.rs:149:9: phase=reverted`(20초 대기 초과)가 20.4초에 보고되고 종료가 바로 끝났습니다. 이 실패는 다음 묶음으로 넘깁니다(8절). 갱신(리뷰 반영): overload 묶음의 같은 자리 두 번 누름 수정은 `phase=cursor hunk button`만 닫았고 `phase=reverted`와 같은 원인이라는 근거가 없습니다(9절).

### 2.4 제품 경로와 원본

- 제품에서 IDE 도구 호출은 실행 중인 IDE 서버의 연결 task에서만 돕니다(`ide-server.rs` 390~425행 `accept_loop`가 `spawn_transient_handle("native-ide-connection", …)`, 요청은 그 안의 `JoinSet` 자식, 361~378행). 종료의 `stop`이 대기 diff·save를 `Rejected`·`false`로 풀고 연결 handle을 abort하며, `stop_all`도 연결 task를 abort해 `JoinSet` drop이 자식을 취소합니다. 서버를 시작한 상태에서 diff를 남긴 채 종료하는 기존 검사(`application-terminal-agent-tests.rs` 1440~1505행 부근)는 이 묶음의 모든 실행에서 끝났습니다.
- 원본 Tauri의 종료도 같은 `ExitDrain`(`src-tauri/src/lib.rs` 1124~1176행)으로 감독자 작업과 lease를 끝없이 기다리고, IDE 정리(`src-tauri/src/domain/ide/commands.rs` 39~65행 `stop_server`)도 서버 미실행이면 대기 diff를 풀지 않습니다. native가 원본보다 더 기다리는 것은 없었으므로 종료 drain과 저장 flush 대기는 바꾸지 않았습니다.
- 배제한 가설: (a) host 응답 채널에 남은 `PreparedDocument` 등: mutation guard를 함께 쥐므로 남았다면 `flush_layouts`에서 먼저 멈췄을 것이고, stack은 그 뒤 단계였습니다. (b) blocking 스레드 생성 실패(EAGAIN)로 큐에 남은 blocking 작업: 앱에는 끝까지 사는 blocking 스레드(syntax 작업자)가 있어 종료 때 그 스레드가 큐를 비우므로 영구 매달림이 되지 않고, 임시 출력도 handle이 아니라 operation을 가리켰습니다. (c) 감독자 밖 제품 task(`run_nonabortable_result`, `close()`의 spawn): claude 검사 경로에서 쓰이지 않습니다.

### 2.5 수정

- `ide_tool`은 도구를 `services.tasks.spawn_transient_handle("native-ide-connection", …)`로 돌리고 값을 oneshot으로 돌려주는 `IdeCall { task, answer }`를 반환합니다. 제품 연결 task처럼 감독자에 등록되므로 종료의 `stop_all`이 abort해 lease가 바로 풀립니다. `answered`는 task 완료를 기다린 뒤 task 결과(도구 오류 panic 전파)와 답을 꺼냅니다. 이름 상수는 `IDE_CONNECTION_TASK`.
- 새 검사 `실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다`: `openDiff` 뒤 claude diff 탭을 기다리고, 답하지 않은 채 실제 `eframe::App::on_exit`을 부릅니다. 감시 스레드가 `EXIT_DEADLINE`(10초) 안에 종료 신호를 못 받으면 대기 diff를 풀어 종료를 끝내고 실패로 기록합니다(실패해도 600초 매달리지 않음). 종료 뒤 도구 task가 취소(`is_cancelled`)됐는지도 단언합니다.
- 구분(리뷰 반영): 이 검사는 IDE 서버 없이(`ide_integration_enabled=false`) 검사 helper가 감독자에 등록한 task를 종료가 abort하는지 보는 helper 계약 회귀 검사입니다. 제품의 `accept_loop`·`JoinSet` 연결 경로는 지나지 않으며, 제품 쪽 근거는 2.4절의 기존 terminal-agent 검사(IDE 서버를 시작한 상태의 diff 대기 종료)입니다.

### 2.6 같은 모양

| helper | 도구 | 판정 |
| --- | --- | --- |
| `application-git-claude-history-tests.rs` `ide_tool`·`open_diff` | `openDiff`, `close_tab` | 고침 |
| `application-terminal-agent-tests.rs` `call_ide_tool` | `openFile`, `close_tab`, `closeAllDiffTabs` | UI 응답을 무기한 기다리지 않음(view state 요청은 종료의 `view_state_flush.finish`가 풂). 변경 없음 |
| 같은 파일 1451행 부근 `open_diff` closure | `openDiff` | IDE 서버를 `mark_started`한 상태라 종료 `stop`이 대기 diff를 풂. 변경 없음 |
| `ide-tools-tests.rs` | `openDiff` | `#[tokio::test]` 안에서 future를 직접 drop. 앱 종료 없음. 변경 없음 |
| `application-ide-sync-tests.rs`, `application-exit-tests.rs` | 대기 save·diff를 store에 직접 넣음 | lease 없음. 변경 없음 |

## 3. d4-close-deferral

### 3.1 경로가 닿는지

- `background_tick`(`application.rs` 1034행~)은 `consume_provider_events`(1067행) 뒤에 창 닫기 요청을 받아 `close()`(1230행)를 부릅니다. 미룬 `ProjectClosed`를 다시 넣은 tick에서 `closing`이 생기면, 다음 tick의 `consume_provider_events`가 `take()` 뒤 `closing.is_some()`으로 모두 버렸습니다(고치기 전 `domains/shell.rs` 1168~1171행).
- `close()`가 띄운 `shutdown`(`application.rs` 2418~2502행)은 `drain_services`(`begin_shutdown`) 전에 호스트·LSP·웹 작업자 join, 초안 mirror, view state 반영, `flush_layouts`에서 실패할 수 있고, 그러면 `closing` 처리(1129~1209행)가 `closing = None`으로 앱을 다시 연결해 계속 돌립니다(`is_shutting_down`이 거짓).
- 닫힌 프로젝트의 문서를 놓는 곳은 `forget_closed_project` 하나입니다(`release_project_documents` 호출처). 그러므로 경로가 닿고 문서가 남습니다. 원본(`src/app/providers/ipc-sync-provider.tsx` 313~331행)은 종료 handshake 중에도 `projectClosed`를 처리합니다.

### 3.2 결정적 재현과 수정

- 새 검사 `실제_app은_종료_대기_중에_미룬_닫힌_프로젝트_정리를_종료가_실패한_뒤_이어간다`(`application-ipc-sync-tests.rs`):
    1. shell 작업자를 `set_before_mutation` 문에 붙잡아(`hold_shell_snapshot`) 스냅샷이 닫힘을 따라오지 못하게 합니다.
    2. 실제 `project_close`의 이벤트를 `services.events`로 publish하고 한 프레임: 스냅샷이 프로젝트를 보여 주고 정리가 미뤄짐(`files`에 남음).
    3. `closing`에 종료 대기 receiver를 넣고 한 프레임, 문을 열어(`release_shell_snapshot`, 앱의 view state capture를 되돌림) 스냅샷이 닫힘을 따라오게 합니다. 종료를 기다리는 동안은 정리하지 않음을 단언합니다.
    4. 종료 결과로 `Err`를 보내 실제 `background_tick`의 실패 복귀 경로를 지나고, 문서가 놓이고 탐색기 상태가 비는지 봅니다.
- 고치기 전: `panicked at src/domains/../application-notifications-tests.rs:112:9: phase=released after the failed exit`.
- 수정(`domains/shell.rs` `consume_provider_events`): `is_exit_ready`·`is_shutting_down`이면 지금처럼 버립니다. `closing` 동안에는 `ProjectClosed`만 inbox에 다시 기록하고 돌아갑니다(inbox 기록은 repaint를 요청하지 않으므로 종료 대기 중 프레임이 늘지 않음). 종료가 성공하면 `is_exit_ready`가 되어 다음 `take()`에서 버려집니다.
- 고친 뒤: 통과, `ipc_sync_tests` 7개 통과.

### 3.3 전제 단언의 반대 방향 흔들림(리뷰 비차단 지적)

- 앞 lane의 `실제_app은_shell_스냅샷이_닫힘을_늦게_따라와도_닫힌_프로젝트의_문서와_탐색기를_되살리지_않는다`는 `project_close`가 끝난 뒤 mutation guard를 잡아 스냅샷 재읽기를 막고, "스냅샷이 아직 프로젝트를 보여 줌"을 전제로 단언했습니다. 그러나 `services.events`는 `NativeShellEvents`라 어떤 이벤트든 publish되면 작업자의 refresh `Notify`를 깨웁니다(`native/taide-native-ui/src/controller.rs` 30~35·87~90행). `project_close`가 guard를 놓은 뒤 검사가 guard를 잡기 전에 무관한 이벤트(파일 감시, git, tree 등)가 오면 작업자가 먼저 guard를 잡아 닫힌 뒤 상태를 읽고, 전제 단언이 실패합니다.
- 임시 검사(지움): `project_close` 직후 무관한 `GitStatusChanged`를 publish하고 스냅샷이 바뀔 때까지 기다린 뒤 guard를 잡고 한 프레임 → `panicked at src/domains/../application-ipc-sync-tests.rs:367:5: assertion failed: application.controller.snapshot().project(&project).is_some()`.
- 수정: 재현 검사를 mutation guard 대신 shell 작업자를 `set_before_mutation` 문에 붙잡는 방식으로 바꿨습니다. 작업자가 문 안에서 기다리는 동안은 새 스냅샷을 보낼 수 없으므로 무관한 이벤트와 관계없이 전제가 성립합니다. 임시 검사(지움)로 같은 문 아래 무관한 이벤트 8번 publish + 프레임 뒤에도 전제가 성립함을 확인했습니다(통과). 문을 연 뒤 붙잡아 둔 `ActivateTab`은 닫힌 프로젝트 탭이라 오류로 끝나고 앱이 보고하며, 뒤의 단언에는 영향이 없습니다.

## 4. 실행 기록

### 4.1 기준(고치기 전)

- 앱 lib 전체 16-thread(임시 출력 포함, 제품 수정 전): `test result: FAILED. 1341 passed; 20 failed; … finished in 300.98s`(실패 목록 5절). 검사 수 1361.
- 앞 lane의 4-thread 기준은 `1429 passed`였으나 그 뒤 원격 삭제로 검사 수가 줄어 지금 기준과 직접 비교하지 않습니다.

### 4.2 실패 → 통과

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `실제_app은_종료_대기_중에_미룬_닫힌_프로젝트_정리를_종료가_실패한_뒤_이어간다` | `phase=released after the failed exit`(`ipc_sync_tests` 8개(3.3절 임시 검사 포함) 실행에서 이 검사와 임시 검사 2개 실패, `6 passed; 2 failed`) | `ipc_sync_tests` `8 passed`(임시 검사를 문 방식으로 바꾼 상태), 임시 검사를 지운 뒤 7개 |
| `실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다` | 옛 helper로 `FAILED … finished in 10.33s`, 임시 출력 `operations=[(28, "native-ide-tool")] handles=[]` | `claude_history_tests` `9 passed` |
| 3.3절 전제 흔들림 임시 검사(지움) | `367:5: assertion failed: …project(&project).is_some()` | 문 방식으로 통과 |

### 4.3 반복

- repeat script `실제_app은_종료_대기_중에_미룬` + 추가 필터 `shell_스냅샷이_닫힘을_늦게`, 30회 `--test-threads=4`: `summary: 30 ok, 0 failed`(각 회 2 passed).
- repeat script `claude_history_tests`(새 검사 포함 9개) 30회 `--test-threads=4`: `summary: 30 ok, 0 failed`(각 회 9 passed, 1.7~2.0초).
- 새·고친 검사 셋(`실제_app_종료는_답하지_않은` + 추가 필터 `실제_app은_종료_대기_중에_미룬`·`shell_스냅샷이_닫힘을_늦게`)을 앱 lib 전체 실행 3과 동시에(load average 25 안팎) 30회 `--test-threads=4`: `summary: 30 ok, 0 failed`(각 회 3 passed).
- 같은 부하에서 `claude_history_tests` + `ipc_sync_tests` 모듈 전체 20회 `--test-threads=4`: `summary: 20 ok, 0 failed`(각 회 16 passed).

### 4.4 앱 lib 전체와 정적 검사

명령: `taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개 이름>`(다른 lane 빌드 중, load average 10~20). 임시 출력과 임시 검사를 모두 지운 최종 코드입니다. 앱 lib에는 휴지통 검사가 남아 있지 않아 `0 filtered out`입니다.

- 전체 실행 1: `test result: FAILED. 1362 passed; 1 failed; … finished in 308.04s`. 실패 1: `application::startup_tests::actual_app의_문서_선택_peek와_저장_포맷은_현재_편집_폭과_소유를_보존한다`(`src/application-startup-tests.rs:1651:5`, 포맷 뒤 소유 문서 `metadata.read_only`가 `true`에서 `false`로 바뀜: `left: (…, 17, true, false)`, `right: (…, 17, true, true)`). 이 묶음이 바꾼 경로(종료 대기 중 provider 이벤트, claude 검사 helper)를 지나지 않는 검사이고, 같은 검사를 단독으로 1회 다시 돌려 `1 passed`였습니다. 흔들림으로 보고 다음 묶음에 넘깁니다(8절).
- 전체 실행 2: `test result: ok. 1363 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 263.44s`.
- 전체 실행 3(실행 1이 깨끗하지 않아 더 돌림, load average 25~31, 4.3절의 반복 실행 두 개가 동시에 돎): `test result: FAILED. 1359 passed; 4 failed; … finished in 436.26s`. 실패: `typescript_tests::실제_app_ts_large_등급…`·`ts_정의_참조_peek…`·`ts_파일은_외부서버없이_syntax_진단…`(5.1절과 같은 `inlay-hints-tests.rs:106:5` 대기 초과), `search_panel_tests::실제_app_보조_창_검색_보기의_일치는…`(`auxiliary-window-tests.rs:122:9: phase=auxiliary results`). 모두 16-thread 기준 실행(5.1절)에서 이미 실패하던 부하 흔들림 목록이고 이 묶음이 바꾼 경로를 지나지 않습니다.
- 정리: 깨끗한 4-thread 전체 실행은 2번 하나입니다. 완료 조건의 "저우선순위 전체 두 번 실패 0"은 다른 lane 빌드로 부하가 높아 채우지 못했고, 실패한 검사는 모두 이 묶음과 무관한 기존 부하 흔들림(다음 묶음 대상)입니다. 메인이 병합 게이트에서 다시 확인해야 합니다.
- 관련 필터 `ipc_sync_tests project_rail_tests explorer_search_tests exit_tests`(`--test-threads=2`): `34 passed; 0 failed`.
- `cargo clippy --quiet --manifest-path <앱> --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0(출력은 vendor crate 빌드 경고뿐).
- `cargo fmt --manifest-path <앱> -- --check`: 종료 0(`cargo fmt`로 이 묶음의 검사 파일 줄바꿈만 맞춤).
- 임시 출력: `crates/taide-runtime/src/task_supervisor.rs`는 원래대로 되돌려 `git status`에 없고, 앱 diff에 `DIAG`·`diag_`가 없습니다.
- UI crate·taide-model·공용 crate는 바꾸지 않았습니다(UI 검사·wasm check 대상 아님). 사용자 문구를 더하지 않았습니다(`string_audit`는 전체 실행에 포함).

## 5. 16-thread 실행

명령은 4.4절과 같고 `--test-threads=16`입니다. 다른 검사의 실패는 다음 묶음 대상이라 이름과 메시지만 적습니다.

### 5.1 진단 실행(임시 출력 포함)

| 실행 | 코드 상태 | 결과 | 종료 매달림 |
| --- | --- | --- | --- |
| 1 | 제품 수정 전, 옛 helper | `1341 passed; 20 failed`(300.98초) | 없음(claude 검사 통과) |
| 2 | 제품 수정 전, 옛 helper | `1345 passed; 16 failed`(233.19초) | 없음 |
| 3 | 제품 수정 뒤, 옛 helper | `1348 passed; 14 failed`(193.13초) | 없음 |

세 실행에 공통으로 나온 실패와 메시지:

- `typescript_tests` 11~12개(`js_파일은_javascript_서비스로_hover…`, `ts_f2_rename은…`, `ts_large_등급…`, `ts_본문_메뉴는…`, `ts_빠른수정은…`, `ts_섞인_줄바꿈…`, `ts_정의_참조_peek…`, `ts_파일은_외부서버없이_syntax_진단…`·`완성_세부_hover…`·`문서_선택_입력…`, `vtsls_세션이…` 등): 대부분 `src/application-inlay-hints-tests.rs:106:5: phase=<단계>; tasks=9; lsp=[None]; documents=[("typescript", Normal, 0)]; … token_kinds=[(…, Some([Token { start_byte: 0, kind: Other }]))]`, `ts_f2_rename은…`은 `src/application-json-tests.rs:70:13: …787:5: deadline has elapsed`. 임시 출력상 이 검사들의 종료는 `blocking:…:native-typescript-service`를 3초 넘게 기다렸다가 끝났습니다.
- `editor_boundary_tests::실제_app은_팔레트_그리기_panic을…`: `src/domains/../application-editor-boundary-tests.rs:934:5: assertion failed: !application.toasts.inspection().is_empty()`.
- `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는…`: `src/application-startup-tests.rs:47:5: phase=active-documentation-before-exit; shutting_down=false; closing=false; host=true; tasks=10`.
- 실행 1·2: `file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`(`src/application-file-loading-tests.rs:176:5: assertion failed: application.editor_state.refused.contains(&fixture.peek_path)`), `search_panel_tests::실제_app_보조_창_검색_보기의_일치는…`(`src/application-auxiliary-window-tests.rs:122:9: phase=auxiliary results`).
- 실행 1: `markdown_tests::실제_markdown_두_뷰는…`(`src/editor-markdown.rs:193:9: assertion failed: source.pending.is_some()`), `search_panel_tests::실제_app_입력_검색은_디바운스…`·`잘못된_정규식_enter는…`(`…auxiliary-window-tests.rs:122:9: phase=tree`).
- 실행 2: `commands::tests::실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고…`(`src/domains/../application-commands-tests.rs:866:5: assertion left == right failed: the main window toaster is another window's`, `left: []`).
- 실행 3: `terminal_agent_tests::실제_app_보조창_task_runner는…`(`src/application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`).

### 5.2 고친 뒤 실행(임시 출력 없음)

- `test result: FAILED. 1345 passed; 18 failed; 0 ignored; 0 measured; 0 filtered out; finished in 243.48s`. 종료 매달림 없음: 실행이 끝까지 갔고, `has been running for over 60 seconds`는 `file_loading_tests::실제_파일_크기_등급은…` 하나였으며 그 검사도 `ok`로 끝났습니다.
- 이번에는 `claude_history_tests::실제_app_claude_diff_revert_block은…`이 본문에서 실패했고(`src/domains/../application-git-base-tests.rs:149:9: phase=cursor hunk button`), 고치기 전과 달리 종료가 매달리지 않고 실패로 보고됐습니다. 같은 검사를 단독으로 1회 다시 돌려 `1 passed`였습니다. 이 과부하 실패는 다음 묶음 대상입니다(8절).
- 새 검사 `실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다`는 이 실행에서도 통과했습니다.
- 그 밖의 실패(이름과 메시지만): `editor_boundary_tests::실제_app은_팔레트_그리기_panic을…`(`…application-editor-boundary-tests.rs:934:5`), `typescript_tests` 13개(5.1절과 같은 `inlay-hints-tests.rs:106:5`·`json-tests.rs:70:13` 메시지), `unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고…`(`src/domains/../application-unicode-links-tests.rs:117:9: unicode hover 문구`), `json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다`(`src/application-json-tests.rs:1897:5: actual peek hover must display the current JSON diagnostic: …`), `markdown_tests::실제_markdown_두_뷰는…`(`src/editor-markdown.rs:193:9: assertion failed: source.pending.is_some()`).

## 6. 원본과 다르게 둔 점

- 없음. 종료 중 `ProjectClosed` 보존은 원본(종료 handshake 중에도 `projectClosed` 처리)에 가까워지는 변경입니다. `closing` 동안 버리는 다른 provider 이벤트(알림, 외부 열기, 메인 창 올리기)는 이번 지적 범위 밖이라 바꾸지 않았습니다(8절).

## 7. 사용자 실기 항목

- 없음(제품 변경은 종료가 실패해 앱이 계속 도는 드문 경로이고 실제 App 검사가 그 경로를 지납니다). 실기로 볼 수 있다면: 프로젝트 둘을 연 상태에서 Cmd+Q 직후 다른 창(CLI `taide`)으로 한 프로젝트를 닫고, 디스크 오류 등으로 종료가 실패하면 닫힌 프로젝트의 탭·탐색기가 남지 않아야 합니다. 디스크 오류를 실기로 만들기 어려워 필수 항목으로 두지 않습니다.

## 8. 테스트 부채

- 과부하에서 claude diff revert 흐름의 대기 초과: 임시 경합 재현 2/2에서 `phase=reverted`, 고친 뒤 16-thread 실행에서 `phase=cursor hunk button`(둘 다 `application-git-base-tests.rs:149:9`, 20초). 단독 재실행은 통과. 원인 미확인. 남은 위험: 재시도 없는 게이트에서 revert 검사 실패(이제 매달리지 않고 실패로 보고됨). 실행이 필요해지는 때: fix-desktop-4 다음 묶음. 갱신(리뷰 반영): `phase=cursor hunk button`은 overload 묶음 3.4절에서 닫았고 `phase=reverted`는 남습니다(9절).
- 4-thread 전체 실행 1의 `startup_tests::actual_app의_문서_선택_peek와_저장_포맷은…`(소유 문서 `read_only`가 포맷 뒤 바뀜, 4.4절): 단독 재실행 통과, 원인 미확인. 실행이 필요해지는 때: 다음 묶음의 흔들림 조사.
- `closing` 동안 버리는 다른 provider 이벤트(알림 등): 종료가 실패해 앱이 계속 돌면 그 사이 알림이 빠질 수 있습니다(원본은 계속 받음). 재현 검사 없음. 실행이 필요해지는 때: 종료 실패 복귀 경로를 손볼 때.
- `exit_application`은 `block_on`으로 주 스레드를 막고 감독자 lease를 끝없이 기다립니다(원본 `RunEvent::Exit`도 같음). 감독자 밖 task가 UI 응답을 기다리며 lease를 쥐는 새 코드가 생기면 같은 매달림이 다시 생길 수 있습니다. 전수 검사는 하지 않았습니다(이번에 본 제품 쪽 감독자 밖 task는 `run_nonabortable_result`, `close()`의 spawn, IDE 서버 `JoinSet`뿐).

## 9. 리뷰 반영(2026-12-15): 매달림 뒤 revert 실패와 overload 묶음의 연결

- 지적: d4-exit-hang을 fixed로 적었지만, 매달림 뒤에 드러난 revert 흐름 실패 `phase=reverted`가 overload 묶음의 같은 자리 두 번 누름 수정(overload QA 3.4절)과 같은 원인인지 이어 주지 않아 이 수정으로 닫혔다고 읽힐 수 있다.
- 판정 범위: d4-exit-hang이 닫은 것은 "본문 실패 뒤 종료가 600초 매달려 실패 메시지가 안 보이던 것"입니다(2절). 매달림 뒤 실패 자체는 이 ID가 고친 것이 아닙니다. d4-exit-hang은 fixed를 유지하고, revert 실패는 아래처럼 나눠 둡니다.
- `phase=cursor hunk button`(5.2절 16-thread 실행): overload 묶음이 원인(egui 시각 0.3초 안의 같은 `GAMMA` 자리 두 번째 누름 → 단어 선택)을 결정적으로 재현하고 고쳤습니다(overload QA 2·3.4절).
- `phase=reverted`(2.2절 4번 경합 재현 2/2): 같은 원인이라는 근거가 없습니다. 코드로 본 이유: 두 번 누름은 선택을 만들고, 선택이 바뀐 줄과 겹치면 gutter는 "Revert Selection" 항목 하나만 보입니다(`native/taide-native-ui/src/diff-view.rs` 2353~2376행 `revert_items`). 검사 helper `revert_block`은 접근성 이름이 정확히 `REVERT_BLOCK_LABEL`("Revert Block")인 버튼만 찾으므로(`application-git-claude-history-tests.rs` `revert_block`, `application-git-base-tests.rs` `nodes`의 `label() == Some(label)`), 두 번 누름이면 `cursor hunk button`에서 멈추고 `reverted`까지 가지 않습니다. `reverted`는 "Revert Block"을 찾아 누른 뒤 수정 쪽 문서가 되돌아가지 않은 단계입니다.
- 확인 시도(임시 검사, 지움): 같은 프로세스에 spin 스레드 16개를 돌리며 revert 검사 본문을 6번 반복했습니다. 두 번 누름 수정이 있는 코드 `1 passed`(5.41초), 수정 전 revert 흐름으로 되돌린 코드도 `1 passed`(5.43초)였습니다. 이 기기·부하에서는 앞 묶음의 재현이 다시 나지 않아(수정 전 코드도 통과) 어느 쪽 근거도 되지 않습니다.
- 그래서 `phase=reverted`는 원인 미확인 부채로 남깁니다(8절 첫 항목 갱신). 다음에 볼 곳: "Revert Block" 버튼 rect를 읽은 프레임과 누르는 프레임 사이의 배치 변화(누름이 버튼을 벗어남), 되돌림 편집이 수정 쪽 문서에 닿는 경로.
- 비차단 지적 반영: 2.5절에 새 종료 검사가 helper 계약 회귀 검사라는 구분을 더했습니다.
