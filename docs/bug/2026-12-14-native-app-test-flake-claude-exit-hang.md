# claude diff 검사가 실패하면 앱 종료가 IDE diff 응답을 600초 기다려 검사가 끝나지 않는다

- 날짜: 2026-12-14
- 대상 검사: `application::domains::git::claude_history_tests::*`(처음 관찰: `실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다`)
- 처음 관찰: fix-desktop-flaky lane의 16-thread 진단 실행(`docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md` 5.2절, stack 기록 `TAIDE-lanes/logs/hang-sample-1214.txt`)
- 분류: 검사 결함(검사 helper가 IDE 도구 호출을 작업 감독자 밖에서 돌림). 제품 종료 경로는 같은 상황에서 기다리지 않음을 확인했습니다.
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 2절

## 증상

16-thread 과부하 실행에서 검사가 60초를 넘겨 끝나지 않았습니다. stack은 `Fixture::drop` → `on_exit` → `exit_application` → `shutdown` → `drain_services` → `ExitDrain::wait_for_owned_resources` → `TaskSupervisor::shutdown`(10 ms마다 polling)이었고, tokio 작업자는 모두 park(하나는 timer driver에서 시간 제한 대기), blocking 스레드는 없었습니다.

## 원인

1. `application-git-claude-history-tests.rs`의 `ide_tool` helper는 IDE 도구(`ide_tools::dispatch`)를 `application.runtime.spawn`으로 돌렸습니다. 이 task는 작업 감독자(`TaskSupervisor`)에 등록되지 않습니다.
2. `dispatch`는 `native-ide-tool` operation lease를 잡고, `openDiff`는 사용자가 수락·거절할 때까지 응답 채널을 `IDE_DIFF_TIMEOUT`(600,000 ms, `ide-tools.rs` 27행) 동안 기다립니다.
3. claude diff 검사는 `isolated_state`(`ide_integration_enabled = false`)로 띄우므로 IDE 서버가 돌지 않습니다. 종료의 `ide_server::stop`은 `take_shutdown_state()`가 `None`이면 바로 돌아가 대기 중인 diff를 풀지 않습니다(원본 `src-tauri/src/domain/ide/commands.rs` 39~65행과 같음).
4. 검사 본문이 수락·거절 전에 실패하면(과부하에서 `until`의 20초 대기 초과 등) unwinding이 `Workspace`를 놓고 `Fixture::drop`이 실제 종료를 부릅니다. 종료의 `TaskSupervisor::shutdown`은 남은 lease를 600초 기다리고, libtest는 그동안 원래 실패 메시지를 보여 주지 않습니다. stack의 검사 함수 줄(490행 `}`)은 unwinding 정리 코드가 붙는 줄이기도 해서 앞 lane은 본문이 끝까지 지났다고 읽었습니다.

제품에서는 IDE 도구 호출이 실행 중인 IDE 서버의 연결 task(`native-ide-connection`, 감독자에 등록)와 그 `JoinSet` 안에서만 돕니다. 종료 때 `stop`이 대기 중인 diff·save를 풀고 연결 task를 abort하므로 같은 lease가 남지 않습니다(`application-terminal-agent-tests.rs`의 IDE 시작 상태 검사가 대기 중인 diff를 남긴 채 종료해도 매번 끝남).

## 재현(결정적)

- 새 검사 `실제_app_종료는_답하지_않은_claude_diff_도구_요청을_취소하고_끝난다`: `openDiff`를 보내 claude diff 탭이 열린 뒤 답하지 않고 실제 `eframe::App::on_exit`을 부릅니다. 종료가 10초 안에 끝나지 않으면 감시 스레드가 대기 diff를 풀고 실패로 기록합니다. 옛 helper(감독자 밖 `runtime.spawn`)로 돌리면 `panicked at …application-git-claude-history-tests.rs:532:5: 앱 종료는 답하지 않은 IDE diff 요청을 기다리지 않습니다`(`finished in 10.33s`, 임시 진단 출력 `operations=[(28, "native-ide-tool")] handles=[]`).
- 임시 진단(지움): 같은 상태에서 검사 본문이 panic하면 종료가 `finished in 600.27s`에 끝났습니다(같은 lease 이름).

## 해결

`ide_tool` helper는 도구를 `services.tasks.spawn_transient_handle("native-ide-connection", …)`로 돌리고 결과를 oneshot으로 돌려줍니다. 제품의 연결 task처럼 감독자에 등록되므로 종료의 `stop_all`이 abort하고 lease가 바로 풀립니다. 검사가 실패하면 원래 실패 메시지가 바로 보고됩니다.

## 검증

- 새 검사와 `claude_history_tests` 9개: 단독 30회 반복 0 실패.
- 같은 과부하 재현(프로세스 안 16개 spin 스레드, 임시 진단)에서 고치기 전에는 종료가 `native-ide-tool` lease에 걸려 멈췄고(실행을 멈춤), 고친 뒤에는 두 번 모두 20.4초에 검사 본문의 실패(`phase=reverted`)가 보고되고 종료가 매달리지 않았습니다.

## 남은 위험

- 앞 lane 실행에서 매달림 뒤에 숨은 원래 실패 메시지는 남지 않았습니다. 같은 revert 흐름을 프로세스 안 과부하로 돌린 임시 진단에서는 `phase=reverted`(20초 대기 초과)가 두 번 모두 드러났습니다. 원인은 이 묶음 범위 밖이라 QA 테스트 부채에 넘겼습니다. 갱신(2026-12-15 리뷰 반영): overload 묶음의 같은 자리 두 번 누름 수정은 `phase=cursor hunk button`을 닫았고, `phase=reverted`는 "Revert Block"을 누른 뒤의 다른 단계라 그 수정으로 닫혔다는 근거가 없습니다. 원인 미확인 부채로 남깁니다(QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 9절).
- 다른 검사 파일에서 `runtime.spawn`으로 IDE 도구를 부르는 helper(`application-terminal-agent-tests.rs`의 `call_ide_tool`, `open_diff` closure)는 UI 응답을 무기한 기다리지 않는 도구(`openFile`·`close_tab`·`closeAllDiffTabs`, view state 요청은 종료가 `finish`로 풂)이거나 IDE 서버를 시작한 상태(종료 `stop`이 대기 diff를 풂)라 같은 매달림이 생기지 않습니다(QA 2.6절).
