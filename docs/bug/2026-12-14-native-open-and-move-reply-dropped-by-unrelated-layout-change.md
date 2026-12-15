# '열고 이동' 응답이 그 사이의 무관한 layout 변경 하나로 버려진다(아웃라인 검사 F4 재실패)

- 날짜: 2026-12-15
- 대상 검사: `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(앞 lane `flaky-outline`이 F4 활성화 대기를 고친 뒤에도 실패)
- 관찰: 이 lane 수집 실행 2(저우선순위 `--test-threads=4`) `panicked at src/application-startup-tests.rs:4242:9: F4 source=ViewId(1); destination=ViewId(5); … session=None`(Shift+F4 반복). CI run 49094642719(a6f3c010)의 메시지와 같습니다.
- 분류: 제품 결함(경쟁 창). 사용자도 느린 기기에서 F4·F12·정의 이동을 누른 직후 다른 layout 변경(탭 dirty 표시, view state 캡처, 탭 활성화)이 끼면 겪습니다.
- 담당: 이 lane 범위 밖입니다. lane 지시 경계에 따라 fix-desktop-4 lane이 '열고 이동' 응답 판정을 고칩니다. 이 lane은 제품 코드와 검사를 바꾸지 않았고, 결정적 재현만 남깁니다.
- 앞 기록: `docs/bug/2026-12-14-native-app-test-flake-outline-activation-and-stale-observation.md` 1절과 "남은 위험"
- 관련 기록: fix-desktop-4 lane이 같은 제품 경쟁을 `docs/bug/2026-12-14-native-open-and-go-reply-race.md`(그 lane worktree, 이 lane에서는 읽지 않음)로 다룹니다. 그 lane이 병합되면 이 문서의 "해결"과 "남은 위험"은 낡으므로, 병합 때 그 문서를 가리키는 해결 표기를 더하고 아웃라인 검사를 저우선순위 반복 실행으로 다시 확인해야 합니다(sweep QA 10절).

## 원인

- F4 열기(`symbol_location_host::open`)는 host에서 layout을 바꿔 commit하고(이 검사에서 revision +2), 응답 적용(`domains/editor.rs` `Reply::SymbolLocationOpened`)은 `editor_problems::reply_is_current`로 "연 결과 layout의 revision이 지금 live layout과 같음"을 요구합니다. 다르면 `Ok(_) => {}`로 응답을 조용히 버립니다.
- 그래서 열기 commit 뒤·응답 적용 앞에 무관한 layout 변경이 하나라도 들어오면 이동과 peek 이전이 빠집니다. `layout_set_dirty`(`taide-layout` `service::set_dirty`)는 값이 같아도 항상 `revision += 1`이고, 관찰 응답(`Reply::ObservedFile`)마다 그 문서의 모든 탭에 `SetDirty`를 보냅니다. 검사 앞 단계의 Cmd+S 저장·직접 쓰기에 대한 감시자 이벤트가 늦게 들어오면 이 순서가 생깁니다.
- 앞 lane이 고친 것은 검사가 보낸 `ActivateTab` 변이가 같은 창에 끼는 경우였습니다. 무관한 변경 일반은 남아 있었습니다.

## 재현(결정적, 임시 주입, 지움)

- 진단 출력으로 정상 실행의 revision 흐름을 먼저 봤습니다: 반복 1 활성화 대기 `live=9→12`, F4 뒤 `14`, 응답 `Ok(14) live=14`. 반복 2 활성화 `15`, F4 뒤 `17`, 응답 `Ok(17) live=17`. 반복 시작 때 관찰·dirty 대기열은 비어 있었습니다.
- 반복 2(Shift+F4)에서 F4를 누른 뒤 열기 commit(revision +2)을 기다리고, 응답을 적용하기 전에 `taide_runtime::layout_actions::layout_set_dirty(…, navigation_tab, true)`로 무관한 dirty 표시를 한 번 넣었습니다. 임시 출력 `injected unrelated set_dirty bump=Ok(20)`, `symbol-open reply result=Ok(19) live=Some(20)` → `panicked at src/application-startup-tests.rs:4328:9: F4 source=ViewId(1); destination=ViewId(5); … session=None`(수집 실행 2·CI와 같은 메시지).

## 해결

- 이 lane에서는 고치지 않았습니다(fix-desktop-4 담당, 앞 lane의 사용자 결정 항목). 검사 쪽 대기(관찰·dirty 대기열이 빌 때까지)를 더해도 감시자 이벤트가 그 뒤에 도착할 수 있어 결정적으로 막지 못하므로 검사 수정으로 덮지 않았습니다.
- 제안(담당 lane 참고): 응답 판정을 "연 결과가 바꾼 부분(대상 탭 존재·활성, 대상 pane)이 지금 layout에도 그대로인가"로 보면 무관한 dirty·view state 변경에 버려지지 않습니다. 결정은 담당 lane과 사용자 몫입니다.

## 남은 위험

- 수정 전까지 이 검사는 부하가 큰 실행에서 같은 메시지로 다시 실패할 수 있습니다. 같은 판정을 쓰는 문서 링크·breadcrumb·문서 위치·workspace symbol 응답도 같은 창이 있습니다.
