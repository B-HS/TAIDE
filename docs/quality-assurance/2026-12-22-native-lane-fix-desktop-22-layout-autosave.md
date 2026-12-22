# 2026-12-22 native lane fix-desktop-22 1/2: layout-autosave

- 대상 ID: a22-periodic-layout-save, a22-failed-save-retry, a22-save-ordering
- 기능표 행: shell-102(주기 배치 저장, 이 묶음에서 새로 등록)
- 약칭: RT = `crates/taide-runtime`, APP = `native/taide-native-app/src`
- 원본 = `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0, 326d5a35)
- GUI는 실행하지 않았습니다. 앱 검사는 임시 data 폴더로 띄운 실제 `NativeApplication`과 headless egui frame입니다.
- 이 묶음은 2026-12-22 14:53에 시작해 기기 멈춤으로 끊긴 작업자의 변경(원격 lane 커밋 066e9772, worktree에 staged)을 이어받았습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| a22-periodic-layout-save | fixed | APP `application-ports.rs` `start_layout_flush`·`LAYOUT_FLUSH_INTERVAL`, `application.rs` `Overrides.layout_flush_interval`과 시작 호출 | APP `실제_app_정상_종료가_없어도_연_탭과_분할이_주기_저장으로_디스크에_남고_그_파일로_새_app이_복원한다`, `실제_app_기본_실행도_주기_저장을_시작해_저장되지_않은_layout을_디스크에_쓴다`, `실제_app_배치가_바뀌지_않으면_layout_파일을_다시_쓰지_않는다`, RT `바뀐_layout이_없는_주기는_디스크에_쓰지_않고_worker도_만들지_않는다` |
| a22-failed-save-retry | fixed | RT `layout_actions::save_dirty_layouts`(실패한 배치를 dirty로 되돌림, 닫힌 프로젝트는 되살리지 않음), APP `host::flush_layouts`가 같은 함수를 씀 | RT `저장에_실패한_프로젝트만_dirty로_남고_나머지는_저장된다`, `저장에_실패한_layout은_새_변경이_없어도_다음_주기에_저장된다`, `저장에_실패한_뒤_닫힌_프로젝트는_dirty에서_빠지고_다시_만들어지지_않는다`, `저장_실패는_dirty_drain을_되돌려_다음_저장을_기다린다`, APP `실제_app_저장에_실패한_배치는_새_변경이_없어도_다음_주기에_저장된다`, `종료_저장은_한_프로젝트가_실패하거나_이미_닫혔어도_나머지를_저장하고_실패만_다시_저장한다`, `실제_app_프로젝트를_닫으면_마지막_배치가_저장되고_기록을_지운_뒤_주기_저장이_폴더를_되살리지_않는다` |
| a22-save-ordering | fixed | RT `flush_layouts_periodically`가 mutation guard를 잡고 저장, APP `host::flush_layouts`(이미 guard를 잡던 종료 저장)를 같은 `save_dirty_layouts`로 통합 | RT `변경이_확정되기_전의_주기는_이전_layout을_저장하지_않고_확정된_layout을_저장한다`, `닫는_중에_온_주기는_닫힌_프로젝트의_폴더를_만들지_않는다`, APP `실제_app_종료_저장은_진행중인_주기_저장을_기다려_더_새로운_배치를_디스크에_남긴다` |

## 2. 원본 동작 근거

- 원본 `src-tauri/src/lib.rs` 1090~1097행: 감독 task `layout-flush`로 `layout_actions::flush_layouts_periodically(state, tasks, LAYOUT_FLUSH_INTERVAL_MS)`. 같은 함수 앞에 `ide-reconcile`(1068~1075행)·`agent-poll`(1077~1089행).
- 원본 `src-tauri/src/domain/layout/service.rs` 14행: `LAYOUT_FLUSH_INTERVAL_MS = 2_000`.
- 원본 `crates/taide-runtime/src/layout_actions.rs` 22~62행: `flush_dirty_layouts`는 dirty를 `drain`한 뒤 guard 없이 snapshot·저장하고 실패는 `log::warn!`만 합니다. `flush_layouts_periodically`는 tick마다 blocking worker를 만듭니다(바뀐 배치가 없어도).
- native 수정 전(메인 진단, 소스로 확인): 이 함수를 부르는 곳이 없었고, 배치 저장은 `host::flush_layouts`(정상 종료 `application.rs` `shutdown`, 프로젝트 닫기 `domains/shell.rs` `CloseProject`·`projects.rs` `await_project_flush`)뿐이었습니다.

## 3. 구현

| 파일 | 변경 |
| --- | --- |
| RT `src/layout_actions.rs` | `save_dirty_layouts(state) -> AppResult<()>` 추가: dirty를 비우고 snapshot을 떠 모두 저장해 본 뒤 첫 실패를 돌려줌. 실패한 배치는 `state.layouts`에 그 프로젝트가 있을 때만 dirty로 되돌림. `flush_dirty_layouts`는 이 함수의 결과를 버리는 얇은 함수. `flush_layouts_periodically`는 dirty가 비면 그 tick을 건너뛰고, 아니면 `begin_owned_mutation`을 잡아 worker로 넘긴 뒤 저장이 끝날 때 놓음 |
| APP `application-ports.rs` | `LAYOUT_FLUSH_TASK = "layout-flush"`, `LAYOUT_FLUSH_INTERVAL = 2_000 ms`, `start_layout_flush(services, interval)` |
| APP `application.rs` | `Overrides.layout_flush_interval: Option<Duration>`, `new_with_overrides`에서 `start_ide_reconcile` 다음에 `start_layout_flush`(없으면 `LAYOUT_FLUSH_INTERVAL`). `main.rs` → `for_launch` → `new_with_secret_store` → `new_with_overrides`(`Overrides::default()`)라 제품은 2,000 ms |
| APP `host.rs` | `flush_layouts`의 직접 저장 루프(실패하면 남은 프로젝트를 건너뛰고, layout이 없으면 `Internal` 오류)를 `layout_actions::save_dirty_layouts`로 바꿈. guard·operation lease는 그대로 |
| APP `domains/shell.rs` | 새 검사 모듈 `layout_autosave_tests` 한 줄 |
| APP 새 검사 `application-layout-autosave-tests.rs` | 7개(1절) |
| RT 새 검사 `tests/periodic_layout_flush_recovery.rs` | 6개(1절) |
| RT `tests/layout_service_runtime.rs` | `저장_실패도_기존처럼_dirty_drain을_되돌리지_않는다`(원본 결함을 고정하던 검사)를 메인 채택 결정 2의 새 계약 `저장_실패는_dirty_drain을_되돌려_다음_저장을_기다린다`로 바꿈(이름과 단언 1줄) |
| APP `application-commands-tests.rs`, `application-git-commit-tests.rs`, `application-settings-sections-tests.rs` | `Overrides` 리터럴에 `..Default::default()`(새 필드 때문에 컴파일에 필요한 최소 변경, 범위 밖 파일). 병합 때 다른 lane과 같은 줄이 겹칠 수 있습니다 |

작은 결정(원본에 가장 가까운 안):

- 바뀐 배치가 없는 tick은 worker를 만들지 않고 디스크에 쓰지 않습니다(lane 지시 "변경이 없을 때 디스크에 쓰지 않는 것"). 원본은 worker를 만들고 `drain`이 비면 바로 끝났으므로 디스크 결과는 같습니다.
- 종료 저장이 실패하면 남은 프로젝트를 건너뛰던 native 동작을 원본 `flush_dirty_layouts`처럼 모두 시도하도록 바꿨습니다. 오류는 원본 native처럼 `shutdown`에 돌려줍니다(첫 실패).
- dirty인데 layout이 없는(닫힌) 프로젝트는 원본 `flush_dirty_layouts`처럼 경고 후 건너뜁니다. native 종료 저장은 이 경우 `Internal` 오류를 냈습니다.

## 4. 끊긴 실행에서 남은 두 문제의 원인

### 4.1 앱 검사 멈춤('정상 종료가 없어도…', 메인 sample 기록)

메인 sample(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/fix-desktop-22-hang/sample-1.txt`)에서 검사 thread는 `hold_changes` → `Runtime::block_on(AppState::begin_owned_mutation)`에서, tokio worker는 모두 park, blocking thread는 `editor_syntax` connect worker뿐이었습니다. guard를 쥔 실행 중 코드가 없으므로 guard는 어떤 값에 담겨 있었습니다.

guard를 쥔 쪽: 문서 admission입니다. `taide_native_ui::document_admission::prepare_opened_document`(UI crate `document_admission.rs` 162행)가 guard를 잡아 `PreparedDocument`에 넣고 `HostReply::Editor(Reply::Opened)`로 UI에 보내며, UI frame의 `commit_with_notice`가 commit할 때 놓습니다(기존 UI 검사 `실제_파일_admission은_commit까지_root와_작업_소유를_유지하고_drop에서_회수한다`가 이 계약을 고정). 검사 thread가 바로 UI thread이므로, 응답이 대기 중일 때 도우미가 guard를 기다리면 끝나지 않습니다. '분할 저장됨' 조건이 디스크만 보고 `side.txt` 문서 admission을 기다리지 않아, 주기 저장이 빠르면 응답이 아직 대기 중인 순간에 도우미가 불렸습니다(타이밍 의존).

결정적 재현(임시 검사, 실행 뒤 지움): 주기 간격을 1시간으로 두어 주기 저장을 빼고, `OpenFileTab`을 보낸 뒤 "문서가 아직 없고 guard가 바쁨"이 될 때까지 frame을 돌린 다음, frame 없이 2초 동안 guard를 기다리면 얻지 못하고(`blocked_without_frames=true admitted=false`), frame 1번을 돌리면 문서가 들어오고 guard가 바로 비었습니다(`frames_to_admit=1 guard_free_after_admit=true`). 2회 실행 모두 같은 결과, 각 2.5초.

판정: 검사 도우미 결함입니다. 제품 UI thread는 종료 때만 guard를 기다리고(`exit_application` → `shutdown` → `host::flush_layouts`), 그 전에 `HostBridge::disconnect`로 대기 응답을 버립니다. 제품 코드의 다른 `block_on`(`rg block_on APP` 12곳: 시작 때, guard를 이미 쥔 worker 안, 검사 모듈)도 UI thread에서 guard를 기다리지 않습니다. 주기 저장 task는 tokio에서 guard를 기다리므로 UI commit 뒤에 정상으로 진행합니다.

고친 것(검사 파일만):

- `try_hold_changes`: `timeout(Duration::ZERO, begin_owned_mutation())`로 한 번만 시도.
- `hold_changes(application, context, phase, work)`: 얻을 때까지 frame을 돌리며 다시 시도하고, `DEADLINE`(10초) 안에 못 얻으면 `phase=…: the mutation guard stays held`로 실패.
- frame_until 조건 안에서는 `is_clean`(한 번 시도, 바쁘면 거짓)을 씀.
- `open_file`·분할 뒤 `wait_for_document`: 탭과 문서 admission을 모두 기다림.
- 종료 겹침 검사는 시작 전에 `settle`(dirty 없음, 디스크 = 메모리)로 앞선 작업이 끝나기를 기다림. 이 검사는 layouts 쓰기 잠금을 쥔 채 주기 저장이 guard를 잡기를 기다리는 순서 주입이라, guard를 잡고 layouts를 읽는 다른 작업이 남아 있으면 그 작업이 앞을 막습니다(첫 재실행에서 `the periodic flush starts` 실패로 확인, `settle` 뒤 통과).

### 4.2 367행 실패('저장에 실패한 배치는…', left 2, right 1)

원인: 검사가 revision을 읽는 시점입니다. 임시 검사(실행 뒤 지움)로 잰 revision은 프로젝트 열기 0 → 탭 추가 1 → 문서 admission 2 → 200 ms 뒤 2였고, 탭 추가와 200 ms 뒤 layout은 revision만 다르고 같았습니다. admission 뒤 UI가 보내는 `SetDirty`(`domains/editor.rs`)가 `taide_layout::service::set_dirty`(값이 같아도 `revision += 1`, RT 공용 원본과 같음)를 거치기 때문입니다. 다시 저장하는 경로(`save_dirty_layouts`·`save_layout`)는 revision을 바꾸지 않습니다.

고친 것(검사): 저장 실패를 확인하는 순간 guard 안에서 dirty 여부와 layout 전체를 함께 읽고, 막은 폴더를 치운 뒤 디스크의 layout이 그 layout과 같아질 때까지 기다리고, 메모리의 revision이 그대로인지 단언합니다(새 변경 없이 다시 저장됐다는 뜻).

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| RT 공용 검사, 고치기 전(`layout_actions.rs`를 HEAD 내용으로 잠시 되돌려 실행 후 복구): `cargo test --quiet --manifest-path …/Cargo.toml -p taide-runtime --test periodic_layout_flush_recovery --locked --offline --target-dir …/targets/fix-desktop-22 -- --test-threads=1` | 2 통과, 4 실패(`닫는_중에_온_주기는…` 186행, `변경이_확정되기_전의_주기는…` 160행, `저장에_실패한_layout은…` `phase=retry`, `저장에_실패한_프로젝트만…` 107행) |
| 같은 명령, 고친 뒤(`--test layout_service_runtime --test periodic_layout_flush_recovery`) | 5 + 6 통과 |
| `cargo test --quiet --no-fail-fast --manifest-path …/Cargo.toml -p taide-runtime -p taide-layout --locked --offline --target-dir … -- --skip <휴지통 검사 4개>` | 55개 실행 파일, 623 통과, 0 실패(첫 실행에서 `저장_실패도_기존처럼_dirty_drain을_되돌리지_않는다` 1 실패 → 3절대로 바꿈) |
| `cargo fmt --manifest-path …/Cargo.toml -p taide-runtime -p taide-layout -- --check` | 통과(새 검사 파일만 rustfmt를 거침) |
| `cargo clippy --quiet --manifest-path …/Cargo.toml -p taide-runtime -p taide-layout --all-targets --locked --offline --target-dir … -- -D warnings` | 통과(6절의 마지막 실행) |
| APP `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- layout_autosave --test-threads=2` | 도우미 고치기 전 첫 실행: 2 통과·5 실패(4건 `there is no reactor running`, 1건 `the periodic flush starts`) → 고친 뒤 7 통과 1.45초. 반복 8회 모두 7 통과(1.36~1.47초), `--test-threads=7` 3회 모두 7 통과 |
| APP 임시 진단 2개(4.1·4.2, `-- 임시_진단 --test-threads=1 --nocapture`) | 멈춤 재현 2/2, revision 0 → 1 → 2 → 2. 검사는 지움 |
| APP `cargo test … --lib … -- layout_autosave startup_tests project_rail_tests view_state_tests data_path_tests window_state_tests file_loading missing_draft_tests shell_layout_tests --test-threads=2 --skip <휴지통 검사 3개>` | 74 통과, 0 실패, 21.7초(부하 평균 6.99 → 5.88, 18코어) |
| APP `cargo test --quiet --manifest-path … --test host --locked --offline --target-dir … -- --test-threads=2` | 9 통과 |
| APP `cargo check --quiet --manifest-path … --all-targets --locked --offline --target-dir …` | 통과, 바꾼 파일의 경고 0 |
| APP `cargo fmt --manifest-path … -- --check` | 통과 |

실행하지 않은 것: 앱 lib 필터 없는 전체(메인 병합 게이트), UI crate 검사(UI crate를 바꾸지 않음), remote-web wasm check(UI crate·taide-model을 바꾸지 않음), `string_audit`(사용자 문구를 더하지 않음).

## 6. 실제 앱 경로 도달

`main.rs` 84행 `NativeApplication::for_launch` → `new_with_secret_store` → `new_with_overrides`(`Overrides::default()`, `layout_flush_interval: None`) → `application_ports::start_layout_flush(&services, LAYOUT_FLUSH_INTERVAL)` → 감독 task `layout-flush` → `layout_actions::flush_layouts_periodically` → guard 안의 `save_dirty_layouts`. `실제_app_기본_실행도…`가 간격 주입 없이 이 경로로 첫 저장을 확인하고 상수가 2,000 ms인지 단언합니다. 정상 종료가 없는 복원 검사는 디스크 data를 복사해 `bootstrap::restore`로 새 `NativeApplication`을 띄워 탭·분할·활성 프로젝트를 확인합니다.

## 7. 남은 범위

- 이 묶음(1/2)의 대상 3개는 남은 구현이 없습니다. 사용자 확인은 출시 뒤 실기입니다(`docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`).
- 2/2 lifecycle-parity 묶음(원본의 시작·주기·창 닫기·종료 동작 전체 대조)은 이 실행에서 시작하지 않았습니다.
- 관찰(고치지 않음, 범위 밖): `set_dirty`가 값이 같아도 revision을 올려 파일을 열 때마다 배치가 한 번 더 dirty가 됩니다(공용 `taide-layout`, 원본과 같음). 주기 저장이 그만큼 한 번 더 씁니다.
- 검사 도우미 규칙: 앱 검사에서 UI thread(검사 thread)가 mutation guard를 기다릴 때는 frame을 돌려야 합니다. guard를 응답에 담아 UI commit 때 놓는 값이 `PreparedDocument`·`PreparedRead`(app-file)·`PreparedMissingDraft`·`untitled` 준비 값입니다.

## 8. 수정(2026-12-22, fix-desktop-22 lane 리뷰 반영)

리뷰 차단 항목은 0건이었습니다. 과대 판정 1건과 비차단 항목을 아래처럼 처리했습니다. 이 수정 단계에서는 제품 코드를 바꾸지 않았고, 바꾼 것은 이 lane이 만든 검사 파일 두 개(APP `application-layout-autosave-tests.rs`, `application-lifecycle-parity-tests.rs`)와 문서입니다.

### 8.1 과대 판정: a22-periodic-layout-save, a22-failed-save-retry, a22-save-ordering, shell-102 complete

리뷰는 읽기 전용이라 검사를 다시 돌리지 못했고, 근거가 이 문서의 기록 수치뿐이었습니다. 리뷰 뒤의 코드로 다시 돌린 결과입니다(18코어 기기, 같은 시간에 fix-desktop-23 lane이 빌드·검사 중).

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --no-fail-fast --manifest-path …/Cargo.toml -p taide-runtime -p taide-layout --locked --offline --target-dir …/targets/fix-desktop-22 -- --skip <휴지통 검사 4개>` | 55개 실행 파일, 623 통과, 0 실패, 31.7초(부하 평균 6.95 → 7.39) |
| APP `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- layout_autosave lifecycle_parity --test-threads=2` | 12 통과(이 문서 7개 + lifecycle-parity 5개), 0 실패. 같은 명령 3회 더 모두 12 통과(2.64~2.70초), `--test-threads=7` 1회 12 통과(2.16초) |
| APP 같은 명령 `-- file_loading view_state_tests terminal_agent_tests exit_tests window_tab_tests app_menu_tests layout_autosave lifecycle_parity --test-threads=2 --skip <휴지통 검사 3개>` | 71 통과, 0 실패, 23.4초(부하 평균 7.68 → 12.20). 리뷰가 주기 저장과 겹칠 수 있다고 본 세 검사 파일(8.3절)과 닫기·종료 경로 검사를 포함 |
| APP `cargo check --quiet --manifest-path … --all-targets --locked --offline --target-dir …` | 통과. 경고 19개는 모두 `native/vendor`(eframe·egui-input·wry-preview) |
| APP `cargo clippy --quiet --manifest-path … --all-targets --locked --offline --target-dir …` | 통과. 경고는 위와 같은 `native/vendor`뿐이고 앱 crate 경고 0(리뷰가 지적한 미실행 항목) |
| APP `cargo fmt --manifest-path … -- --check` | 첫 실행에서 새로 고친 두 검사 파일의 2곳이 다름 → Edit로 같은 모양으로 고친 뒤 통과 |

판정은 complete를 유지합니다. 앱 lib 필터 없는 전체 실행은 여전히 메인 병합 게이트 몫입니다.

### 8.2 비차단 항목 반영(검사 파일만)

| 리뷰 항목 | 처리 |
| --- | --- |
| 종료 겹침 검사의 `application.runtime.block_on(flush)`에 시간 제한이 없고 frame도 돌리지 않음(4.1절과 같은 멈춤 종류) | 고침. `flush.is_finished()`가 될 때까지 frame을 돌리며 기다리고, `DEADLINE`(10초)을 넘기면 `phase=exit flush: the exit flush never finishes`로 실패합니다. 끝난 뒤에만 `block_on`으로 결과를 꺼냅니다 |
| `실제_app_배치가_바뀌지_않으면_layout_파일을_다시_쓰지_않는다`의 기준이 늦게 처리되는 `SetDirty`(값이 같아도 revision +1) 앞에서 잡힐 수 있음 | 고침. 새 도우미 `quiesce`: `settle`(dirty 없음, 디스크 = 메모리) 뒤 그 layout을 기억하고 `SEVERAL_INTERVALS`(200 ms, 주기 10회) 동안 frame을 돌린 다음, UI의 `pending_dirty`가 비고 dirty가 없으며 메모리와 디스크가 기억한 layout(revision 포함)과 같을 때만 끝납니다. 아니면 처음부터 다시 하고 `DEADLINE` 안에 못 끝나면 `phase=quiesce`로 실패합니다. 기준 mtime·inode·revision은 `quiesce`가 돌려준 layout 뒤에 읽습니다. 남은 위험: host worker의 명령 처리 완료를 알리는 공용 신호가 없어, 200 ms보다 늦게 처리되는 `SetDirty`는 여전히 막지 못합니다(그 경우 검사가 실패로 드러남) |
| 종료 겹침 검사가 layouts 쓰기 잠금을 쥔 채 주기 저장의 guard 획득을 기다림 | 시작 전 대기를 `settle`에서 `quiesce`로 바꿔 앞선 host 작업이 끝났을 가능성을 높였습니다. 순서 주입 자체(쓰기 잠금을 쥔 채 기다림)는 이 검사의 목적이라 그대로이고, 끼어드는 작업이 있으면 멈추지 않고 10초 뒤 `the periodic flush starts`로 실패합니다 |
| `실제_app_기본_실행도_주기_저장을…`이 첫 tick이 즉시라 간격 배선을 보지 못함 | 고침. 첫 저장 뒤 guard 안에서 같은 배치를 dirty로 표시하고 두 번째 저장을 기다린 다음, 두 저장 파일의 mtime 간격이 `PRODUCT_FLUSH_SPACING_LOWER_BOUND`(1,000 ms, 제품 간격의 절반) 이상인지 단언합니다. mtime은 주기 worker가 실제로 쓴 시각이라 검사 thread의 지연과 무관합니다. 간격 상수가 2,000 ms인지의 단언은 그대로 둡니다. 검사 시간은 약 2초 늘었습니다 |
| `실제_app_프로젝트를_닫으면…`은 닫힌 프로젝트를 되살리는지 판별하지 못함 | 고치지 않음. 닫힌 프로젝트는 `state.layouts`에 없어 `save_dirty_layouts`의 snapshot 단계에서 빠지므로 이 검사의 마지막 두 단언은 닫기 저장과 기록 삭제의 순서만 봅니다. 되살림 방지의 실제 판별은 RT `저장에_실패한_뒤_닫힌_프로젝트는_dirty에서_빠지고_다시_만들어지지_않는다`·`닫는_중에_온_주기는_닫힌_프로젝트의_폴더를_만들지_않는다`가 맡습니다 |

### 8.3 주기 저장이 다른 실제 App 검사와 겹치는 지점(리뷰 비차단, 고치지 않음)

모든 실제 App 검사가 이제 기본 2,000 ms 주기 저장을 돌립니다. 리뷰가 든 세 곳을 코드로 읽은 판단입니다. 이 파일들은 이 lane의 파일이 아니라 고치지 않았고, 위 8.1의 71개 실행에서 모두 통과했습니다.

| 위치 | 겹치는 방식 | 판단 |
| --- | --- | --- |
| `application-file-loading-tests.rs` RescanPause(28행 `now_or_never(begin_mutation())`, 89행 `is_rescan_announced_before_settle_lock`) | 28행은 "잠금이 바쁘다"(`!is_lock_free_at_rescan`)를 기대하므로 주기 저장이 잠금을 쥐어도 거짓 실패가 나지 않습니다(회귀를 가릴 수만 있음). 89행은 복원 task가 잠금을 쥔 채 멈춘 동안 부르므로 주기 저장이 같은 잠금을 동시에 쥘 수 없고, 놓은 뒤 공정 대기열에서 주기 저장이 먼저 잡아도 `announced`는 이미 참입니다 | 거짓 실패 경로 없음 |
| `application-view-state-tests.rs` 745~790행(닫기 저장 실패 뒤 `dirty_layouts.contains`) | layout 파일이 막혀 있는 동안 주기 저장이 2초마다 dirty를 비우고 저장에 실패한 뒤 되돌립니다. 단언이 guard 없이 그 사이(저장 시도 하나, 1 ms 안팎)를 읽으면 거짓입니다 | 확률은 낮지만 거짓 실패 경로가 있음. 병합 게이트에서 이 단언이 실패하면 먼저 의심. 제품 코드에서 guard 없이 dirty를 읽는 곳은 주기 저장의 `is_empty` 확인뿐이라(`rg dirty_layouts`) 제품 결함은 아닙니다 |
| `application-terminal-agent-tests.rs` 1502~1504행(`start_ide_reconcile` 앞뒤 `tracked_count` 동일) | 두 읽기 사이(동기 함수 한 번)에 주기 저장의 blocking worker가 생기거나 끝나면 수가 다릅니다 | 확률은 매우 낮지만 거짓 실패 경로가 있음. 병합 게이트에서 실패하면 먼저 의심 |

### 8.4 위험 기록(리뷰 비차단)

- 저장이 계속 실패하는 배치(읽기 전용 data 폴더, 디스크 가득)는 2초마다 dirty로 되돌아가 전역 mutation guard를 잡고 저장을 시도하며 `log::warn!`(`레이아웃 저장 실패 (<project>): <error>`)을 남깁니다. 메인 결정 2(실패한 배치를 다시 저장)의 직접 결과이고, 그동안 파일 로그에 같은 경고가 2초마다 쌓입니다. 경고를 줄이는 동작은 원본에 없어 더하지 않았습니다.
- 주기 저장이 mutation guard를 쓰므로 guard를 오래 쥐는 작업(git pull 같은 guard 안 작업, UI commit을 기다리는 `PreparedDocument`·`PreparedRead`) 동안은 그 전에 생긴 dirty도 저장이 미뤄집니다. 메인 결정 3(오래된 snapshot이 새 내용을 덮지 않음)을 위한 의도된 trade-off입니다. 그 사이에 강제 종료되면 미뤄진 배치를 잃습니다.

### 8.5 절차 기록과 리뷰 반박

- 절차 위반 기록: 5절 첫 행은 고치기 전 실패를 보려고 RT `layout_actions.rs`를 HEAD 내용으로 잠시 되돌려 실행했습니다. 04-rules 1.3절은 실패 재현을 위해 구현을 임시로 끄거나 되돌리는 편집을 금지합니다. 지금 index와 worktree의 `layout_actions.rs`는 모두 수정본이라 잔여 영향은 없습니다. 이 수정 단계의 새 실제 App 검사(lifecycle-parity 9절)는 같은 규칙 때문에 고치기 전 실패를 실행으로 보지 않았습니다.
- 공용 파일 충돌 지점: `application-commands-tests.rs`·`application-git-commit-tests.rs`·`application-settings-sections-tests.rs`의 `Overrides` 리터럴 한 줄(`..Default::default()`)은 새 필드 때문에 컴파일에 필요했습니다. fix-desktop-23이 같은 파일을 고치면 병합 때 이 줄을 다시 확인해야 합니다.
- 리뷰 반박(`domains/shell.rs`의 새 `mod` 두 줄 위치): 04-rules 1.9절의 "자기 영역 블록 끝에 추가만"은 요지이고, 그 절이 정본이라고 밝힌 seams 문서 1.4절은 모듈 목록(`lib.rs`·`domains/mod.rs`·`intents/mod.rs`)을 "알파벳 순, 새 모듈 한 줄을 정렬 위치에 추가"로 정합니다. `domains/shell.rs` 끝의 검사 모듈 목록(1843~1881행)도 `data_path_tests` → `welcome_layout_tests` 알파벳 순이라 `layout_autosave_tests`·`lifecycle_parity_tests`를 `ipc_sync_tests`와 `notifications_tests` 사이에 넣었습니다. 끝에 두면 그 목록의 정렬이 깨집니다. 위치는 바꾸지 않았습니다.
