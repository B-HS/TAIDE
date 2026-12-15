# store에 쓴 읽기 전용 표시를 늦게 적용된 디스크 관찰이 되돌린다(같은 모양 두 검사)

- 날짜: 2026-12-14~15
- 대상 검사
    - `domains::editor::editor_message_tests::실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다`(정적 탐색에서 찾음)
    - `startup_tests::actual_app의_문서_선택_peek와_저장_포맷은_현재_편집_폭과_소유를_보존한다`(앞 묶음 `fix-desktop-8 ci` 4절 실행 1에서 실패)
- 분류: 검사 결함(제품 동작은 원본과 같음)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md`
- 같은 원인 앞 기록: `docs/bug/2026-12-14-native-app-test-flake-colors-readonly-late-observation.md`(색 선택기 검사), `docs/bug/2026-12-14-native-app-test-flake-outline-activation-and-stale-observation.md` 2절(아웃라인 검사)

## 1. 말풍선 검사: 쓰기 가능한 파일에 store만 읽기 전용으로 표시

### 원인

- 검사는 `fixture_with_language(CSS, "css")`로 쓰기 가능한 파일을 연 직후 `store.observe_file`에 `read_only = true`로 고친 `OpenedFile`을 넣어 읽기 전용을 흉내 냈습니다. 디스크는 쓰기 가능합니다.
- 시작 감시자 복원(`projects.rs` 67~90행)의 `FsRescanRequired`가 이 표시 뒤에 처리되면 `tick_explorer_search_trees`(`domains/explorer_search.rs` 1290~1314행)가 열린 문서 관찰을 줄 세우고, 관찰 응답이 `EditorStore::observe_file`(`taide-native-editor/src/store.rs` 1124~1138행)로 metadata를 디스크 판정(`read_only=false`)으로 다시 씁니다. 그 뒤 `x` 입력은 문서를 편집합니다.
- 색 선택기 검사(CI run 49299422210 실패)와 fixture·표시 시점이 같습니다.

### 재현(결정적, 임시 검사, 지움)

`settle_startup_observations` → store만 읽기 전용 표시 → `services.events.publish(FsRescanRequired)` → 관찰이 줄 섰다 끝날 때까지 프레임 → 원래 검사의 커서·포커스·`x` 입력. 임시 출력 `DIAG read_only after late rescan = false`, `panicked at src/domains/../application-editor-message-tests.rs:139:5: left: ".a { xmargin: 0; }\n.b { padding: 0; }\n" right: ".a { margin: 0; }\n.b { padding: 0; }\n"`.

### 해결

색 선택기 검사와 같은 방식으로, fixture setup에서 손실 디코딩되는 바이트(`LOSSY_CSS`, CSS 뒤에 `/* \xff */` 한 줄)를 써서 디스크 자체가 읽기 전용(`encoding_lossy`)인 파일을 엽니다(`read_only_css_fixture`, 리뷰 반영 뒤 색 선택기 검사와 함께 쓰는 공용 `application-inlay-hints-tests.rs`의 `fixture_with_lossy_css`). 검사는 읽기 전용으로 열렸는지와 본문이 디스크 내용과 같은지를 먼저 단언하고, 본문 비교 대상을 `CSS`에서 디스크 내용으로 바꿨습니다(`MARGIN` 위치는 앞부분이라 그대로). 같은 주입을 고친 fixture에 적용하면 `read_only`가 참으로 남고 통과했습니다.

## 2. 저장 포맷 검사: 직접 쓴 디스크보다 먼저 읽힌 관찰

### 원인

- 검사는 앞 단계에서 `peek.rs`를 직접 쓰고(1446행 부근) 저장을 두 번 한 뒤, mutation guard 밖에서 `current.rs`에 손실 바이트를 덧붙여 쓰고(`std::fs::write`) 같은 내용을 `store.observe_file`로 넣어 읽기 전용을 만듭니다.
- 앞 단계의 감시자 이벤트로 시작된 관찰이 이 쓰기 전 디스크(유효 UTF-8)를 읽고 검증을 마친 뒤 응답이 검사의 `observe_file` 뒤에 적용되면, dirty 문서라도 `observe_file`은 metadata를 디스크 판정으로 바꾸므로(`store.rs` 1143~1156행) `read_only`가 거짓이 됩니다. 아웃라인 검사 2절과 같은 순서입니다.

### 재현(결정적, 임시 주입, 지움)

쓰기 전에 `file_sync::prepare_document`로 관찰을 준비해 두고(쓰기 전 디스크를 읽고 검증), 쓰기·`observe_file` 뒤 그 결과를 실제 응답 처리(`apply_editor_reply(Reply::ObservedFile)`)로 넘기면 임시 출력 `DIAG read_only after late observation = false`와 함께 앞 묶음 실행 1과 같은 `panicked at src/application-startup-tests.rs:1674:5: left: (["formatted:2:false:formatted:4:true:input!!"], 17, true, false) right: (…, 17, true, true)`로 실패했습니다.

### 해결

디스크를 쓰기 전에 줄 선 관찰과 진행 중인 관찰이 모두 끝날 때까지(`pending_file_observations`와 `observing_files`가 빔) 기다립니다(아웃라인 검사와 같은 대기). 그 뒤 시작되는 관찰은 쓴 뒤의 디스크(손실 인코딩)를 읽으므로 판정이 같습니다. 쓰기 직전에 관찰을 실제로 띄워 둔 상태(`queue_project_observations` + `flush_observations`)에서도 고친 검사는 통과했습니다.

## 3. rename 검사: 작업 공간 편집이 일으킨 다시 읽기(2026-12-15 추가)

- 대상: `startup_tests::actual_app의_rename은_f2와_peek에서_현재_문서만_편집하고_undo와_취소를_보존한다`(sweep 확인 실행 5, 8-thread: `panicked at src/application-startup-tests.rs:985:5: assertion failed: owner_after.metadata.read_only`). QA 3절의 후보 행(`application-startup-tests.rs` 552~558)이 실제로 실패한 경우입니다.

### 원인

- 검사는 owner `current.rs`(디스크는 쓰기 가능)에 `read_only = true`로 고친 `OpenedFile`을 `store.observe_file`로 넣어 읽기 전용을 흉내 낸 뒤, 그 뒤의 rename 작업 공간 편집이 프로젝트 안 파일을 만들고 옮기고 고칩니다(`rename-closed.rs`·`rename-created.rs`·`rename-moved.rs`).
- 과부하에서 감시자가 다시 읽기를 요구하면(`projects.rs` 238~243행 `WatchNotification::RescanRequired` → `FsRescanRequired`) 열린 문서 관찰이 줄 서고, 관찰 응답이 owner metadata를 디스크 판정(`read_only=false`)으로 다시 씁니다. 1절과 같은 경로입니다.

### 재현(결정적, 임시 주입, 지움)

마지막 단언 직전에 `services.events.publish(AppEvent::FsRescanRequired { project_id })`를 넣고 관찰이 줄 섰다 끝날 때까지 기다리면 임시 출력 `DIAG owner read_only after late rescan = false`와 함께 `panicked at src/application-startup-tests.rs:1009:5: assertion failed: owner_after.metadata.read_only`(확인 실행 5와 같은 단언)로 실패했습니다.

### 해결

2절과 같은 방식입니다. 읽기 전용 표시 전에 줄 선·진행 중 관찰이 끝나길 기다리고, `current.rs`에 손실 바이트(`\xff`)를 덧붙여 써서 디스크 자체를 읽기 전용(`encoding_lossy`)으로 만든 뒤 그 `OpenedFile`을 `observe_file`로 넣습니다. 이후 `current.rs` 디스크 비교 네 곳은 `TEXT` 문자열 대신 쓴 바이트(`readonly_disk`)와 비교합니다. owner 본문은 관찰 뒤에도 `TEXT`로 남아(store가 손실 디코딩 내용으로 바꾸지 않음) 본문 단언은 그대로입니다. 같은 주입을 고친 검사에 적용하면 `DIAG owner read_only after late rescan = true`, `1 passed; 0 failed`.

## 남은 위험

- 같은 "store에만 읽기 전용 표시" 모양의 다른 검사(QA 3절 후보 표)는 표시 전에 긴 대기를 지나거나 여러 등급을 번갈아 넣는 구조라 이번에 고치지 않았습니다. 반복 실행에서 실패하면 같은 방식(디스크 읽기 전용 파일, 또는 쓰기 전 관찰 대기)으로 고칩니다. 3절처럼 표시 뒤에 프로젝트 안 파일을 바꾸는 검사는 감시자 다시 읽기로 실패할 가능성이 더 큽니다.
- 리뷰 반영(2026-12-15): 고치지 않은 곳은 읽기 전용뿐 아니라 등급·언어·내용을 store에만 쓰는 곳까지 16곳입니다(sweep QA 10절 첫 항목, 11.2절). 모두 같은 늦은 관찰 경로(`store.rs` 1124~1156행, `document.rs` 109~121행)에 노출되어 있고, 3절의 처음 판단이 틀렸던 것처럼 실패 기록이 없다는 것은 안전하다는 근거가 아니므로 이 계열 흔들림은 정리되지 않은 상태입니다.
- 제품에서는 디스크 쓰기가 mutation guard 아래에서 일어나고 관찰이 guard 아래에서 크기·수정 시각을 다시 확인하므로(`document_admission.rs` `prepare_opened_document`) 2절의 순서는 생기지 않습니다.
