# 프로젝트 닫힘이 shell 스냅샷보다 먼저 처리되면 닫힌 프로젝트의 문서·탐색기·tree를 다시 만든다

- 날짜: 2026-12-14
- 대상 검사: `application::domains::shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다`
- 처음 관찰: CI run 49094642719(커밋 a6f3c010), `src/application-ipc-sync-tests.rs:244` `assertion failed: explorer.explorers.of_project(&project).next().is_none()`
- 분류: 제품 결함(느린 기기에서 사용자도 겪는 경합)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md`

## 증상

앱 밖(IPC·CLI)이나 rail에서 프로젝트를 닫은 직후, 실패한 검사는 닫힌 프로젝트의 문서가 풀린 프레임에서 그 프로젝트의 탐색기 상태가 남아 있는 것을 봤습니다. 부하가 없는 로컬 실행에서는 통과했습니다.

## 원인

닫힘은 서로 다른 두 경로로 UI에 도착합니다.

1. `project_close`(`crates/taide-runtime/src/project_actions.rs` 462~500행)가 `ProjectClosed`를 publish하면 paint sink가 그 자리에서 provider inbox에 기록합니다(`native/taide-native-app/src/application.rs` 61~71행, `provider-events.rs` 108행). 다음 프레임의 `consume_provider_events`(`domains/shell.rs`)가 `forget_closed_project`를 불러 문서를 놓고 탐색기 캐시를 지웁니다. rail 닫기는 host 응답 `Reply::ProjectClosed`로도 같은 함수를 부릅니다.
2. 화면을 그리는 shell 스냅샷은 `ShellController` 작업 task가 refresh 알림을 받은 뒤 mutation guard를 잡고 다시 읽습니다(`native/taide-native-ui/src/controller.rs` 69~92행, `snapshot.rs` 22~35행).

2번이 1번보다 늦으면, 닫힘을 처리한 바로 그 프레임이 아직 닫힌 프로젝트의 slot과 layout을 가진 스냅샷으로 그립니다. 그 프레임은 비워 둔 상태를 다시 만듭니다.

- 탐색기: `explorer.get_or_insert_with(Default::default)`(`domains/explorer_search.rs`)로 닫힌 프로젝트의 mount 상태를 새로 넣습니다.
- tree: tree가 없으므로 `load_trees`로 `TreeRows`를 보내고 `tree_loading`에 넣습니다.
- 문서: 닫힌 프로젝트의 파일 탭을 그리며 `load_files`로 `OpenDocument`를 다시 보냅니다. 응답이 오면 닫힌 프로젝트의 문서가 소유 프로젝트 없이 다시 열려 남습니다.

부하가 없으면 작업 task가 테스트 스레드의 다음 프레임보다 먼저 스냅샷을 바꾸므로 드러나지 않았습니다.

## 재현(결정적)

새 검사 `실제_app은_shell_스냅샷이_닫힘을_늦게_따라와도_닫힌_프로젝트의_문서와_탐색기를_되살리지_않는다`는 순서를 강제합니다. `project_close`의 이벤트를 붙잡아 둔 채 mutation guard를 잡고(스냅샷 재읽기가 guard를 기다림), 그 다음에 이벤트를 실제 `services.events`로 publish하고 한 프레임을 그립니다. 고치기 전 5회 반복에서 5회 모두 `닫힌 프로젝트의 파일을 다시 열지 않습니다`(`editor_state.loading`에 닫힌 파일)로 실패했습니다.

## 해결

`forget_closed_project`는 스냅샷이 아직 그 프로젝트를 보여 주면(`snapshot.project(id)` 또는 `snapshot.layouts`에 남음) 정리하지 않고 `ProjectClosed`를 provider inbox에 다시 넣어 다음 tick으로 미룹니다. 스냅샷 작업 task는 새 스냅샷을 보낸 뒤 repaint를 요청하므로 다음 프레임이 옵니다. 스냅샷이 닫힘을 반영한 첫 tick에서 정리하므로 그 뒤의 프레임은 닫힌 프로젝트를 그리지 않습니다. 기다리는 동안 다시 연 프로젝트는 기존 조건(`state.projects`에 있으면 정리하지 않음)대로 남깁니다.

## 검증

- 결정적 재현 검사: 고친 뒤 통과(QA 문서 표).
- 원래 검사와 `ipc_sync_tests` 6개, `project_rail_tests`·`explorer_search_tests` 22개 통과.
- 단독 30회 반복과 앱 전체 저우선순위 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- 스냅샷 작업 task가 멈추면(소유자 종료) 닫힘 정리가 계속 미뤄집니다. 이때 앱은 종료 중이므로 영향이 없다고 보고 따로 처리하지 않았습니다.
- 같은 모양의 경합(입력 경로가 스냅샷보다 먼저 상태를 지우고, 그 프레임이 낡은 스냅샷으로 다시 만드는 것)이 다른 domain에 있는지는 전수 조사하지 않았습니다. QA 문서 테스트 부채에 적었습니다.
- 갱신(2026-12-14, fix-desktop-4 exit): 미룬 정리가 종료 대기(`closing`) 중의 `consume_provider_events`에서 버려지고, 종료가 실패하면 닫힌 프로젝트 문서가 남는 경로를 재현해 고쳤습니다(`docs/bug/2026-12-14-native-project-close-lost-during-pending-exit.md`). 재현 검사의 전제 단언(스냅샷이 아직 프로젝트를 보여 줌)은 mutation guard를 잡기 전에 무관한 이벤트가 스냅샷을 새로 읽게 하면 반대로 실패했으므로, shell 작업자를 `set_before_mutation` 문에 붙잡는 방식으로 바꿨습니다. QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 3절.
