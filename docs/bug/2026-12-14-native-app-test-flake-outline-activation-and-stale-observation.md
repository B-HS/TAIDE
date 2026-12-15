# 아웃라인 검사의 두 실패: 이미 활성인 탭의 활성화 변이와 겹친 F4, 직접 쓴 디스크보다 먼저 읽힌 관찰

- 날짜: 2026-12-14
- 대상 검사: `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(flaky-outline)
- 처음 관찰
    - F4: CI run 49094642719(커밋 a6f3c010) `src/application-startup-tests.rs:4260` `F4 source=ViewId(1); destination=ViewId(5); … session=None`(Shift+F4 반복). 앞 묶음 부하 실행 1(16-thread)에서는 `source=ViewId(5); destination=ViewId(1)`(F4 반복).
    - 읽기 전용 관찰: 로컬 저우선순위 실행 `ci-repro-1213/slow-full-1.log`(07da066e)와 앞 묶음 최종 실행 1의 `src/application-startup-tests.rs:4412` `left: (6, false), right: (4, false)`.
- 분류: 두 실패 모두 검사 결함. F4 쪽은 제품의 경쟁 창을 드러냈으므로 사용자 결정 항목으로 따로 적었습니다(아래 "남은 위험").
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md`

## 1. F4: 검사가 보낸 탭 활성화 변이와 F4 열기가 겹친다

### 원인

- 검사는 매 반복에서 `ShellMutation::ActivateTab(navigation_tab)`을 보내고 `snapshot().focused_tab() == navigation_tab`을 기다린 뒤 F4를 누릅니다. 두 반복 모두 그 탭은 이미 포커스된 탭이라(GotoSelected와 첫 F4가 그 탭으로 옮겨 둠) 대기는 변이가 적용되기 전에 곧바로 참이 됩니다. 앞 단계 신호를 기다린 모양입니다(lane 지시의 후보 d).
- 활성화 변이는 shell controller 작업자에서 view state 캡처(`set_before_mutation` → `view_state_flush.flush_state`, UI 프레임의 `fulfill_view_states`가 캡처를 넘겨야 진행)와 `layout_activate_tab`(`activate_tab`이 항상 `layout.revision += 1`)으로 처리됩니다.
- F4 열기(`symbol_location_host::open`)는 요청 때의 `layout.revision`과 같아야 하고, 응답 적용(`domains/editor.rs`의 `Reply::SymbolLocationOpened`)은 `editor_problems::reply_is_current`가 현재 layout과 연 결과 layout이 같아야 합니다. 활성화 변이가 열기 뒤·응답 적용 앞에 끼면 응답을 조용히 버리고(`Ok(_) => {}`), 열기 앞에 끼면 열기가 `native location source pane changed`로 실패합니다. 어느 쪽이든 세션은 원래 뷰에 남아 기다리는 뷰의 세션이 생기지 않습니다.
- 부하가 없으면 작업자가 F4 프레임 전에 끝나 통과했습니다.

### 재현(결정적)

Shift+F4 반복에서 `set_before_mutation`을 검사가 쥔 문으로 바꾸고(활성화 변이 지연 주입) F4를 누른 뒤, 열기의 layout 변경(revision 14→16)을 확인하고 문을 열어 활성화(→17)를 끝낸 다음 대기 루프를 돌리면 매번 CI와 같은 `F4 source=ViewId(1); destination=ViewId(5); … session=None`으로 실패했습니다. 임시 출력: 응답 적용 때 `is_current_open=true describes=true result=Ok(16) current=Some(false)`.

### 해결

활성화를 보내기 전 `services.state.layouts`의 revision을 기억하고, 대기 조건을 "포커스된 탭이 navigation_tab이고 controller 스냅샷의 layout revision이 그보다 큼"으로 바꿨습니다. 대기 안에서 프레임도 그립니다(캡처 요청을 넘기기 위함). 같은 지연 주입(문을 쥔 채 4프레임: 스냅샷 revision 15 그대로, 포커스는 이미 참)에서 고친 대기는 문이 열려 활성화가 끝날 때까지 기다렸고 F4가 통과했습니다.

## 2. 읽기 전용 관찰: 검사가 직접 쓴 디스크보다 먼저 읽힌 관찰이 나중에 적용된다

### 원인

- 검사는 `std::fs::write`로 디스크를 바꾸고 `store.refresh_clean_file`로 문서를 직접 새로 고친 뒤(제품 관찰 경로와 mutation guard를 거치지 않음), 관찰을 줄 세워 "같은 내용의 관찰은 문서를 바꾸지 않는다"(revision 그대로)를 단언합니다.
- 그 전에 이미 진행 중인 관찰(검사 앞 단계의 저장·파일 생성에 대한 감시자 이벤트가 `tick_explorer_search_trees` → `queue_project_observations`로 늦게 들어온 것)이 쓰기 전 디스크를 읽고 검증까지 마쳤다면, 그 응답은 새로 고친 뒤에 적용됩니다. 문서가 깨끗하므로 `observe_file`은 내용이 다르다며 옛 내용으로 `refresh_clean_file`(revision +1), 검사가 줄 세운 관찰이 다시 현재 디스크로 되돌립니다(+1). 결과가 `(refreshed + 2, false)`입니다.
- 제품에서는 디스크 쓰기(저장·초안 저장)가 mutation guard 아래에서 일어나고 관찰은 guard 아래에서 크기·수정 시각을 다시 확인하므로(`document_admission.rs` `prepare_opened_document` 188~201행) 이 순서가 생기지 않습니다. 외부 편집기의 쓰기는 감시자가 다음 관찰을 만들어 최종 상태가 맞습니다.

### 재현(결정적)

쓰기 전에 `file_sync::prepare_document`로 관찰을 준비해 두고(쓰기 전 디스크를 읽고 검증), 쓰기·새로 고침 뒤 그 결과를 실제 응답 처리(`apply_editor_reply(Reply::ObservedFile)`)로 넘기면 매번 로컬 실패와 같은 `left: (6, false), right: (4, false)`로 실패했습니다(임시 출력: 관찰 적용 revision 4→5, 5→6).

### 해결

디스크를 쓰기 전에 줄 선 관찰과 진행 중인 관찰이 모두 끝날 때까지(`pending_file_observations`와 `observing_files`가 빔) 기다립니다. 쓰기 직전에 관찰 두 건(`DocumentId(1)`, `DocumentId(3)`)을 실제로 띄워 둔 상태에서도 고친 검사는 통과했습니다.

## 남은 위험

- 제품 경쟁(사용자 결정 필요): 정의·참조 이동과 같은 "열고 이동" 응답은 그 사이 무관한 layout 변경(탭 활성화, view state 캡처, dirty 표시 등)이 하나라도 끼면 열기를 실패시키거나 응답을 조용히 버립니다. 응답을 버린 경우 layout은 이미 바뀌어(대상 탭 열림·포커스) 이동과 peek 이전만 빠진 반쪽 상태가 됩니다. 사용자는 느린 기기에서 탭을 누르자마자 F4·F12를 누를 때 겪을 수 있습니다. 같은 판정을 문서 링크·breadcrumb 응답(`application.rs` `apply_current_file_link_reply`의 `reply_is_current`), 문서 위치 응답(`document_reply_is_current`), 요청 revision 비교(`workspace-symbol-host.rs`, `symbol-location-host.rs`)가 함께 쓰므로 기준을 바꾸는 것은 이 묶음 범위를 넘는 설계 결정입니다.
- 갱신(2026-12-14, fix-desktop-4 navigation): 위 제품 경쟁은 원본 기준으로 고쳤습니다(요청 revision 비교 삭제, 응답은 연 탭 존재만 판정). `docs/bug/2026-12-14-native-open-and-go-reply-race.md`, QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md`.
