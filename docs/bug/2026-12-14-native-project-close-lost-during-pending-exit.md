# 종료를 기다리는 동안 들어온 프로젝트 닫힘 정리가 사라져, 종료가 실패하면 닫힌 프로젝트의 문서가 남는다

- 날짜: 2026-12-14
- 발견: fix-desktop-flaky lane 리뷰의 비차단 지적(`docs/bug/2026-12-14-native-app-test-flake-stale-shell-snapshot-close.md`의 지연 정리)
- 분류: 제품 결함
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 2절

## 증상

창 닫기나 Cmd+Q로 종료를 시작한 직후(또는 그 직전 tick)에 프로젝트가 닫히고, 종료 정리가 실패해 앱이 계속 돌면, 닫힌 프로젝트의 문서(`NativeApplication::files`)와 탐색기 상태가 그대로 남습니다. 그 뒤로는 그 프로젝트의 닫힘을 다시 처리하는 경로가 없습니다.

## 원인

- `consume_provider_events`(`native/taide-native-app/src/domains/shell.rs`)는 inbox를 `take()`한 직후 `closing`·`is_exit_ready`·`is_shutting_down` 가운데 하나라도 참이면 꺼낸 이벤트를 모두 버리고 돌아갔습니다.
- `forget_closed_project`는 shell 스냅샷이 아직 그 프로젝트를 보여 주면 `ProjectClosed`를 inbox에 다시 넣어 다음 tick으로 미룹니다(앞 lane의 수정). `background_tick`은 `consume_provider_events`(1067행 부근) 뒤에 창 닫기 요청을 받아 `close()`(1230행 부근)를 부르므로, 미룬 tick과 같은 tick에서 `closing`이 생기면 다음 tick의 `consume_provider_events`가 미룬 닫힘을 버립니다.
- `close()`가 띄운 `shutdown`은 `drain_services`(여기서 `begin_shutdown`) 전에 실패할 수 있습니다(호스트·LSP·웹 작업자 join 실패, 초안 mirror 쓰기 실패, view state 반영 실패, `flush_layouts` 실패). 그러면 `background_tick`의 `closing` 처리(1129행 부근)가 `closing = None`으로 앱을 다시 연결해 계속 돌립니다. 이때 닫힌 프로젝트의 문서를 놓는 것은 `forget_closed_project`뿐이므로(`release_project_documents` 호출처는 이 함수 하나) 문서가 남습니다.
- 미루지 않은 닫힘 이벤트도 `closing` 동안 들어오면 같은 이유로 버려졌습니다(앞 lane 이전부터 있던 같은 모양).

원본(`src/app/providers/ipc-sync-provider.tsx` 313~331행의 `projectClosed`)은 종료 handshake 중에도 이벤트를 받는 대로 정리합니다.

## 재현(결정적)

`application::domains::shell::ipc_sync_tests::실제_app은_종료_대기_중에_미룬_닫힌_프로젝트_정리를_종료가_실패한_뒤_이어간다`

1. shell 스냅샷 작업자를 `set_before_mutation` 문에 붙잡아 스냅샷이 닫힘을 따라오지 못하게 합니다.
2. 실제 `project_close`의 이벤트를 `services.events`로 publish하고 한 프레임: 정리가 미뤄짐(`files`에 남음).
3. `closing`에 종료 대기 receiver를 넣고 한 프레임, 문을 열어 스냅샷이 닫힘을 따라오게 합니다.
4. 종료 결과로 `Err`를 보내 실제 `background_tick`의 실패 복귀 경로를 지납니다.

고치기 전: `panicked at src/domains/../application-notifications-tests.rs:112:9: phase=released after the failed exit`(문서가 끝까지 남음).

## 해결

`consume_provider_events`는 `is_exit_ready`·`is_shutting_down`일 때만 이벤트를 버립니다. `closing`이 있는 동안에는 알림 같은 다른 이벤트는 지금처럼 버리되, `ProjectClosed`만 inbox에 다시 넣어 종료 결과가 나온 뒤의 tick에서 처리합니다. inbox 기록은 repaint를 요청하지 않으므로 종료를 기다리는 동안 프레임을 더 돌리지 않습니다. 종료가 성공하면 `is_exit_ready`가 되어 다음 `take()`에서 버려집니다.

## 검증

- 위 재현 검사 고친 뒤 통과, `ipc_sync_tests` 7개 통과.
- 단독 30회 반복과 앱 lib 전체 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- `closing` 동안 버리는 다른 provider 이벤트(알림, 외부 열기 요청, 메인 창 올리기)는 이번에 바꾸지 않았습니다. 종료가 실패해 앱이 계속 돌 때 그 사이 알림이 빠질 수 있습니다(원본은 계속 받음). QA 테스트 부채에 적었습니다.
