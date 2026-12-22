# native 앱에 주기 배치 저장이 없음 (2026-12-22)

- 영역: shell (기능표 shell-102), lane fix-desktop-22 layout-autosave
- 심각도: 데이터 보존. 강제 종료·충돌·전원 차단 때 마지막 정상 저장 뒤의 탭·분할·보조 창 변경을 잃습니다.

## 증상

native 앱은 배치(layout)를 정상 종료(`application.rs` `shutdown` → `host::flush_layouts`)와 프로젝트 닫기(`domains/shell.rs` `CloseProject`, `projects.rs` `await_project_flush`) 때만 디스크에 썼습니다. 탭을 열거나 화면을 나눈 뒤 앱이 정상 종료를 거치지 않고 끝나면 다음 실행은 그 전의 배치를 복원했습니다.

## 원본 동작

v0.3.0(`old-taide`, 326d5a35)의 `src-tauri/src/lib.rs` 1090~1097행이 감독 task `layout-flush`로 `taide_runtime::layout_actions::flush_layouts_periodically`를 `LAYOUT_FLUSH_INTERVAL_MS`(2,000 ms, `src-tauri/src/domain/layout/service.rs` 14행)마다 돌렸습니다. 같은 자리에 `agent-poll`·`ide-reconcile`가 있고, native는 이 둘만 `application-ports.rs`로 옮겼습니다.

## 원인

TS·Tauri에서 native로 옮길 때 `layout-flush` 감독 task를 시작하는 줄이 빠졌습니다. 공용 함수는 `crates/taide-runtime`에 그대로 있었지만 부르는 곳이 없었습니다.

같은 경로에 원본 결함 두 가지가 있었습니다(메인 채택 결정 2·3에 따라 재현하지 않음).

1. `flush_dirty_layouts`는 dirty 표시를 먼저 비우고 저장하므로, 저장에 실패한 배치는 다음 변경 전까지 다시 저장되지 않았습니다.
2. 주기 저장이 mutation guard 없이 snapshot을 떠서, 확정 전의 배치를 저장하거나 종료 저장과 겹칠 때 더 오래된 snapshot이 나중에 써질 수 있었습니다.

## 해결

- `application-ports.rs` `start_layout_flush`(task 이름 `layout-flush`, `LAYOUT_FLUSH_INTERVAL` 2,000 ms)를 `NativeApplication::new_with_overrides`에서 `start_agent_poll`·`start_ide_reconcile` 다음에 부릅니다. 검사는 `Overrides.layout_flush_interval`로 간격을 줄입니다.
- 공용 `layout_actions::save_dirty_layouts`: 모든 dirty 배치를 저장해 보고 첫 실패를 돌려주며, 실패한 배치는 그 프로젝트가 아직 열려 있을 때만 dirty로 되돌립니다(닫힌 프로젝트의 폴더를 되살리지 않음). `flush_dirty_layouts`는 이 함수를 부르고 결과를 버립니다.
- `flush_layouts_periodically`는 바뀐 배치가 없으면 worker를 만들지 않고, 있으면 mutation guard를 잡은 채 blocking worker에서 저장합니다. 종료·프로젝트 닫기 저장(`host::flush_layouts`)도 guard를 잡고 같은 `save_dirty_layouts`를 부릅니다. 배치 변경은 모두 guard 안에서 일어나므로 두 저장은 직렬이고, 뒤에 도는 쪽이 항상 더 새로운 snapshot을 씁니다.

## 검사

- 공용: `crates/taide-runtime/tests/periodic_layout_flush_recovery.rs` 6개(고치기 전 2 통과·4 실패, 고친 뒤 6 통과), `layout_service_runtime.rs`의 옛 결함 고정 검사 1개를 새 계약으로 바꿈.
- 앱: `native/taide-native-app/src/application-layout-autosave-tests.rs` 7개(실제 `NativeApplication`. 고치기 전 0 통과·7 실패는 끊긴 앞 작업자가 주기 저장을 연결하기 전에 잰 기록이고, 그 뒤 이 lane에서 검사 도우미를 고쳤습니다. 고친 뒤 7 통과).
- 상세: `docs/quality-assurance/2026-12-22-native-lane-fix-desktop-22-layout-autosave.md`.

## 함께 찾은 검사 도우미 결함

앱 검사 도우미 `hold_changes`가 검사 thread(= UI thread)에서 `block_on(begin_owned_mutation())`으로 guard를 기다렸습니다. 문서 admission(`taide_native_ui::document_admission::PreparedDocument`)은 guard를 응답에 담아 UI frame이 commit할 때 놓으므로, 그 응답이 대기 중일 때 도우미가 영원히 기다렸습니다(제품 결함 아님. 제품 UI thread는 종료 때만 guard를 기다리고, 그 전에 host bridge를 끊어 대기 응답을 버립니다). 도우미가 frame을 돌리며 guard를 다시 시도하고 `DEADLINE` 안에 못 얻으면 단계 이름을 적어 실패하게 고쳤습니다.
