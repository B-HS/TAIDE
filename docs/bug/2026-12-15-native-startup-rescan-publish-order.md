# 시작 감시자 복원이 잠금을 놓은 뒤 재검사를 알려, 잠금으로 복원 완료를 확인한 쪽이 재검사보다 앞설 수 있었다

- 날짜: 2026-12-15
- 분류: 제품 결함(순서). 사용자에게 보이는 동작은 같고, 복원 완료와 재검사 알림 사이의 순서만 확정됩니다.
- lane: fix-desktop-9 1/2(restore), 대상 ID `f9-restore-publish`
- QA: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-restore.md`
- 관련 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 9·10절(거절 캐시 검사 partial), `…-navigation.md` 11.5절, `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md` 10·11절, `docs/bug/2026-12-14-native-app-test-flake-readonly-mark-late-observation.md`

## 증상

시작 때 감시자 복원(`NativeProjects::restore_watchers`, `native/taide-native-app/src/projects.rs`)은 프로젝트마다 감시자를 mutation 잠금 아래에서 넣고, 잠금을 놓은 뒤에 `GitStore::invalidate_status`와 `AppEvent::FsRescanRequired` publish를 했습니다(고치기 전 78~84행, 잠금 해제는 `attach` 177행). 두 동작 사이에 await는 없지만, 복원 스레드가 그 사이에서 OS에 밀리면 다른 쪽이 "감시자가 들어갔고 잠금이 풀렸다"를 모두 확인한 뒤에야 재검사가 도착합니다.

검사 helper `settle_startup_observations`(`application-inlay-hints-tests.rs`)는 바로 그 두 가지(감시자 있음, 잠금 획득·해제)를 본 뒤 파일 관찰이 비기를 기다립니다. 그래서 복원 스레드가 밀리면 helper가 "시작 관찰이 끝났다"고 판단한 뒤에 재검사가 와서 열린 문서 관찰이 다시 시작됐습니다. 그 관찰 응답은 store에만 쓴 metadata(읽기 전용·등급·언어)를 디스크 판정으로 되돌리고(`taide-native-editor/src/store.rs` 1124~1156행), 거절 캐시를 지우며(`domains/preview.rs` `reconcile_previews`), 프레임을 멈춘 동안 mutation 잠금을 쥡니다(`document_admission.rs` `prepare_opened_document`).

## 결정적 재현

`application-file-loading-tests.rs`의 `restore_with_paused_rescan`: 실제 App의 state·task·event sink를 그대로 쓰는 `AppServices`에 "재검사 publish에서 한 번 멈추는 sink"(`RescanPause`, 멈춘 뒤 App의 sink로 그대로 넘김)를 끼우고, 시작 경로의 `Command::RestoreWatchers`(`domains/explorer_search.rs` 270~291행)가 부르는 같은 제품 함수 `NativeProjects::restore_watchers`를 App runtime에서 돌립니다. 복원 스레드가 재검사 publish에서 멈춘 동안의 상태를 봅니다.

- 새 검사 `file_loading_tests::실제_느린_감시자_복원은_재검사를_알린_뒤에만_잠금을_놓아_정착_뒤_재검사_관찰이_없다`(고치기 전): `panicked at src/application-file-loading-tests.rs:338:5: the watcher restore released the mutation lock before publishing its rescan, so settle_startup_observations could finish before that rescan's file observation`
- 임시 검사(지움, 증상 확인): 멈춘 동안 `settle_startup_observations`를 부르면 그대로 끝나고(`DIAG settle finished while the restore rescan was paused`), 멈춤을 풀고 한 프레임 뒤 `DIAG after settle: pending={}; observing={DocumentId(1)}`, `panicked at src/application-file-loading-tests.rs:374:5: DIAG late restore rescan observation after settle`
- 두 검사 실행: `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 0.86s`

## 원본

`src-tauri/src/domain/project/commands.rs` 680~763행 `restore_project_watchers`: 감시자 build는 잠금 밖, 등록은 `begin_mutation` 잠금 안(723~735행), 잠금을 놓은 뒤(736행) 열린 파일 경로의 `FsChanged`(739~756행)와 `GitStatusChanged`(758~762행)를 emit합니다. 원본에서 이 emit은 webview로 가는 비동기 IPC이고 프런트엔드의 query 무효화는 Rust mutation 잠금과 아무 순서 관계가 없으므로, emit이 잠금 해제 앞인지 뒤인지는 사용자에게 보이지 않습니다. native도 같습니다: publish는 UI의 inbox에 기록하고 repaint를 요청할 뿐이며, UI는 다음 프레임에 inbox를 읽습니다. 그래서 순서를 바꿔도 "시작 뒤 탐색기·열린 문서가 디스크와 맞춰지는 것"은 같은 프레임 흐름으로 일어납니다.

## 교착 검토

잠금 안에서 publish해도 구독자가 같은 잠금을 기다리지 않습니다.

- `services.events`는 `event_relay::Relay`(`bootstrap.rs` 233행)입니다. `Relay::publish`(`event-relay.rs` 51~56행)는 `GitEvents::record`(FsRescanRequired에는 아무것도 안 함)와 `PaintSink::publish`(`application.rs` 61~72행)만 부릅니다.
- `PaintSink::publish`의 일곱 `record`는 각자의 std `Mutex` inbox나 atomic만 만집니다(`events.rs` 35~98행, `command-palette.rs` 21~33행, `git-cache.rs` 54행~, `presentation-refresh.rs` 32행~, `app-menu.rs` 288행~, `provider-events.rs` 54행~, `domains/settings.rs` 157행~). 그 뒤 `egui::Context::request_repaint`만 합니다. 어느 것도 `AppState::begin_mutation`을 await하거나 막지 않습니다.
- `GitStore::invalidate_status`(`crates/taide-git/src/store.rs` 205행)는 store 안의 std `Mutex`만 씁니다. 이 함수는 이미 같은 잠금 안에서 불리고 있었습니다(`attach`의 `GitStatusChanged` publish → `GitEvents::record`).
- 같은 sink로 잠금 안에서 publish하는 선례: `attach`의 `GitStatusChanged`(고치기 전 172~176행), `project_actions::project_close`의 `ProjectClosed`·`ProjectActivated`·shell slot·목록 이벤트(`crates/taide-runtime/src/project_actions.rs` 474~497행).
- 재검사를 받아 잠금이 필요한 일(`RefreshTree`, `ObserveFile`의 `begin_owned_mutation`)은 UI가 다음 프레임에 host로 보내는 별도 작업이고, 복원은 publish 직후 await 없이 잠금을 놓으므로 순환 대기가 없습니다.

그래서 "복원 완료를 앱 상태로 남기는 안"은 쓰지 않고 순서를 바꿨습니다.

## 해결

`attach`의 본문을 잠금 guard를 돌려주는 `attach_holding_mutation`으로 옮기고, `attach`(프로젝트 열기 경로 `attach_project_capabilities`가 씀)는 그 guard를 바로 놓습니다(동작 같음). `restore_watchers`는 guard를 쥔 채로 `invalidate_status`와 `FsRescanRequired` publish를 한 뒤 guard를 놓습니다. 이로써 잠금을 얻은 쪽은 복원 재검사가 이미 UI inbox에 들어 있음을 보장받습니다.

- 고친 뒤 같은 검사: `test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1373 filtered out; finished in 3.62s`(새 검사, `projects::tests` 3개, 거절 캐시 검사, `open_and_go_tests` 7개).

## 남은 것

- 이 순서 보장은 "잠금으로 복원 완료를 확인한 뒤"에만 적용됩니다. 복원과 동기화하지 않은 검사(시작 직후 store에 metadata를 쓰는 검사)는 복원 자체가 늦게 끝나면 여전히 늦은 재검사를 받습니다. 그런 검사는 QA 4절에서 `quiesce_file_observations`로 고쳤습니다.
- 실제 감시자의 과부하 `RescanRequired`와 검사 자신의 파일 쓰기에서 오는 감시자 이벤트는 이 수정과 별개의 출처입니다.
