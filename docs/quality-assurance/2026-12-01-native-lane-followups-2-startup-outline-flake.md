# followups-2 lane: 아웃라인 시작 검사 부하 흔들림 원인 수정 (2026-12-01, 묶음키 startup-outline-flake)

## 1. 대상

- 대상 ID: 없음. 기능 대응표 행 판정은 바꾸지 않습니다.
- 대상 1: `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다` (`native/taide-native-app/src/application-startup-tests.rs`). 메인 관측: 다른 cargo 빌드가 코어를 쓰는 부하에서만 `readonly_after.metadata.read_only` 단언(병합본 4524행, boundary lane 4531행)에서 실패, 단독은 통과.
- 대상 2(여유가 있으면): `taide-infra` `pty::tests::부분_시작_오류는_child_회수_뒤에도_held_output_callback의_실제_join을_기다린다`.
- 근거 문서: `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 5절(남은 위험), 6절 2026-12-01 항목.

## 2. 대상 1 원인 (코드와 진단 실행으로 확정)

### 2.1 실패 지점 앞의 대기

- 실패 단언 앞의 대기(`readonly-textual-without-lsp`, `root-highlights-before-exit`)는 모두 상태 기반(강조 요청·표시 결과)입니다. 대기 자체의 틈이 원인이 아닙니다.

### 2.2 검사 결함: 디스크와 어긋난 합성 readonly 상태

- 검사는 (수정 전 기준) 4124행 부근에서 peek 문서를 디스크에 쓴 뒤 `open_file`로 읽은 `OpenedFile`의 `read_only`를 손으로 `true`로 바꿔 `refresh_clean_file`에 넣었습니다. 실제 파일은 UTF-8이고 크기도 Normal이라 제품 규칙(`crates/taide-file/src/service.rs` 115행: `read_only = tier == ReadOnly || encoding_lossy`)으로는 쓰기 가능한 파일입니다. 즉 문서 metadata만 readonly이고 디스크는 아닙니다.
- 제품은 디스크 관찰마다 metadata를 디스크에서 다시 읽습니다. `domains/editor.rs` `Reply::ObservedFile` → `document_admission.rs` `commit_observation` → `taide-native-editor/src/store.rs` `observe_file`의 깨끗한 문서·같은 본문 분기(1124-1138행)가 `owner.metadata = DocumentMetadata::from_opened(&file)`로 바꾸므로 revision과 본문은 그대로이고 `read_only`만 `false`가 됩니다. 디스크 관찰은 감시기 사건(`tick_explorer_search_trees` → `queue_project_observations` → `flush_observations`)이 프로젝트의 모든 파일 문서에 대해 일으키며, 감시기 사건은 debounce(`WATCH_DEBOUNCE_MS` 300ms)와 OS 지연 뒤 비동기로 옵니다.
- 이 관찰이 합성 readonly 설정(4131행)과 `z` 입력(4518행) 사이의 `logic`(두 `wait_for`) 안에서 끝나면 문서가 쓰기 가능해져 `z`가 들어가고 `read_only` 단언이 실패합니다. 단독 실행에서는 이 구간이 짧아 관찰이 그 뒤에 끝났습니다.
- 제품 동작은 맞습니다. 디스크가 바뀌면 metadata를 디스크 기준으로 다시 정하는 것이 이 앱의 readonly 규칙이며(손실 디코딩·ReadOnly 티어만 readonly), 같은 파일의 다른 검사(`actual_app의_문서_선택_peek와_저장_포맷은…`, 1487-1497행)는 이미 디스크에 잘못된 UTF-8 바이트를 붙여 실제 손실 디코딩 파일로 readonly를 만듭니다.

### 2.3 진단 실행 (임시 계측, 되돌림)

- 부하 명령: 아래 4절의 4모듈 필터 `--test-threads=8`(31건).
- 쓰기(4126행)부터 `z` 단언까지의 경과와 관찰 상태를 출력했습니다.
    - 단독: `readonly=true`, 경과 172ms.
    - 부하 실패 2회: `readonly=false`, 경과 244ms·181ms. 둘째 실패는 `same_revision=false same_rope=false observing=1`로, 관찰이 readonly를 푼 뒤 `z`가 실제로 입력됐습니다.
    - 부하 통과 2회: 경과 164ms·161ms, 한 번은 끝 시점에 `observing=2`(관찰 2건이 아직 진행 중)였습니다.
    - 합성 readonly를 넣은 시점에는 출력한 3회(실패 1·통과 2) 모두 `pending=0 observing=0`이었고, 감시기 등록 여부를 함께 출력한 2회는 모두 등록 완료(`watchers.contains_key == true`)였습니다. 즉 시작 감시 복원·재스캔이 아니라 그 뒤의 감시기 사건이 일으킨 관찰입니다. 경과가 300ms debounce보다 짧으므로 4126행 쓰기 자체의 사건이 아니라 그 앞의 사건이며, 어느 사건이든 이 검사의 합성 상태를 푸는 것은 같습니다.

## 3. 구현

- 재현 검사(실패 먼저): 합성 readonly 설정 직후 `queue_project_observations(&project)`로 디스크 관찰을 직접 일으키고, `pending_file_observations`와 `observing_files`가 모두 빌 때까지 상태 기반으로 기다린 뒤 `read_only`가 유지되고 revision·dirty가 그대로인지 단언합니다. `queue_project_observations`는 대기열에 바로 넣고 `flush_observations`가 제출하면서 `observing_files`로 옮기므로 이 대기는 관찰 응답이 처리된 뒤에만 끝납니다. 원래 fixture에서는 단독 2회 모두 이 단언("a disk observation keeps the readonly document")에서 실패했습니다.
- 수정: 합성 플래그 대신 디스크를 실제 손실 디코딩 파일로 만듭니다. 저장 snapshot 본문 뒤에 `INVALID_UTF8_SUFFIX`(`b"\xff"`, 같은 파일의 다른 검사와 같은 값)를 붙여 쓰고, `open_file` 결과가 `read_only && encoding_lossy`인지 단언한 뒤 그대로 `refresh_clean_file`에 넣습니다. 이후 어느 관찰도 같은 본문(끝의 U+FFFD 포함)과 readonly metadata를 다시 읽으므로 상태가 바뀌지 않습니다.
- 제품 코드 변경 없음. sleep·제한 시간·재시도 변경 없음.

## 4. 대상 1 검증

모든 cargo 명령은 `--manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-2`로 한 번에 하나씩 실행했습니다. 반복 실행은 `--config "build.warnings='allow'"`를 붙였습니다(경고 확인은 아래 `cargo check`에서 따로 함). 부하 명령은 `-- application::startup_tests application::view_state_tests application::ide_selection_tests application::code_actions_tests --test-threads=8`(31건)이며 다른 lane 2개가 동시에 빌드하던 시간대입니다.

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| 수정 전 단독 | `-- application::startup_tests::actual_app의_아웃라인_… --test-threads=2` | 1 passed (2.53초) |
| 수정 전 부하 | 부하 명령 5회(1회는 원래 코드, 4회는 2.3절 `println` 계측만 붙임) | 3회 실패(모두 `readonly_after.metadata.read_only`, 4524행), 2회 통과 |
| 재현 검사 추가, 원래 fixture | 단독 2회 | 2회 모두 새 단언("a disk observation keeps the readonly document")에서 실패 |
| 수정 뒤 단독 | 같은 단독 명령 | 1 passed (2.46초) |
| 수정 뒤 부하 | 부하 명령 10회 | 10회 모두 31 passed |
| 형식 | `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | exit 0 |
| 컴파일 | `cargo check --quiet --all-targets --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir …` | exit 0. 경고는 기존 것만(vendor, `fetch_update` deprecated, `zen.rs` `mut`, `fixture_with_emmet_peek`·`is_applying` 미사용) |

- 실제 앱 경로: 검사는 `NativeApplication::new` → `eframe::App::logic`(`background_tick` → `poll` → `apply_editor_reply` → `Reply::ObservedFile`)과 `eframe::App::ui`를 그대로 씁니다. 바꾼 것은 검사의 fixture와 단언뿐입니다.
- 사용자 문구 추가 없음(`string_audit` 대상 아님).

## 5. 근거 문서 5절 남은 항목과의 관계

- 결론: 같은 원인이 아니어서 이번에 닫지 않았습니다. 5절 둘째(`settle_startup_observations` 셋째 대기의 틈)와 넷째(같은 fixture인데 settle을 부르지 않는 검사)는 `application-inlay-hints-tests.rs`의 `fixture_with_view_state` 계열 fixture와 시작 감시 복원 재스캔에 관한 것이고, 이 검사는 그 fixture를 쓰지 않으며 2.3절 진단에서 합성 readonly를 넣을 때 이미 감시기가 등록돼 있고 관찰 대기열이 비어 있었습니다.
- 셋째 대기의 틈은 코드로 위치를 확인했습니다. `projects.rs` `attach`가 감시기를 등록한 mutation guard를 176행에서 놓고, 그 뒤 `restore_watchers`(78-82행)가 `FsRescanRequired`를 발행합니다. settle의 둘째 대기(mutation 획득)는 guard 해제 직후 끝날 수 있으므로 셋째 대기가 재스캔 기록 전에 빈 대기열을 보고 통과할 수 있습니다. 검사가 볼 수 있는 "복원 작업이 재스캔을 발행했다" 상태가 지금은 없어(TaskSupervisor는 이름별 조회가 없고 `TreeChanges`는 비공개, `observed_disk`는 열 때도 채워짐) 상태 기반으로 닫으려면 제품 쪽 관측 지점이 필요합니다. 이 lane 범위(원인 지점의 좁은 수정) 밖이라 바꾸지 않았습니다.
- 같은 실패 모양이 생길 수 있는 곳: 이 검사와 같이 쓰기 가능한 디스크 파일의 `OpenedFile.read_only`를 손으로 `true`로 넣는 검사들입니다(`application-startup-tests.rs` 509행, `application-ide-selection-tests.rs` 119행(settle 뒤), `application-code-actions-tests.rs` 711·946행, `application-selection-ranges-tests.rs` 197행, `application-context-menu-tests.rs` 776·1222행, `application-sticky-definition-tests.rs` 119행, `lsp-editor-highlights-tests.rs` 349행). 각 검사가 감시기가 살아 있는 실제 App인지와 그 뒤에 디스크 관찰이 끼어들 수 있는지는 하나씩 확인하지 않았습니다. 관찰된 실패가 없어 바꾸지 않았고, 실패가 보이면 이번과 같이 디스크를 실제 손실 디코딩 파일로 만드는 방식(또는 관찰 뒤에도 readonly가 유지되는지 단언)으로 고칩니다.

## 6. 대상 2: `pty::tests::부분_시작_오류는_child_회수_뒤에도_held_output_callback의_실제_join을_기다린다`

### 6.1 구조

- 부분 시작 실패 정리 `PtySpawnOwner::drop`(`crates/taide-infra/src/pty.rs` 140행~)은 pause·flush 중지 → writer 해제 → master 해제 → child를 꺼내 `PtyChildWaitOwner::drop`(SIGHUP 뒤 `wait`) → 시작한 worker join 순서였습니다.
- portable-pty 0.9 `UnixMasterWriter`의 `Drop`(`portable-pty-0.9.0/src/unix.rs` 393-405행)은 master에 `"\n"`과 VEOF를 씁니다. slave 기본 termios는 ECHO가 켜져 있어 이 입력이 slave 출력 대기열로 되돌아옵니다.
- 검사는 출력 callback을 잡아 둡니다. callback은 batch lock을 쥔 채 불리므로(`run_flusher` 492행, `OutputBatch::push`/`flush` 511-525행) reader는 callback 안에 있거나 lock에서 멈춰 PTY를 더 읽지 못합니다.

### 6.2 원인 (진단 실행으로 확정, 임시 계측은 되돌림)

- 부하 명령 `cargo test --manifest-path crates/taide-infra/Cargo.toml --lib … -- pty:: --test-threads=8`(39건) 첫 실행에서 게이트와 같은 `partial-start cleanup did not reap its child: Elapsed(())`(1005행)로 실패했습니다. 이어서 계측을 붙인 5회는 외부 부하가 줄어 모두 통과했습니다.
- 계측: callback을 부른 thread(worker 위치)와, 회수 대기가 시간 초과되면 callback을 놓은 뒤 회수가 끝나는지를 출력했습니다.
    - child를 정리 시점까지 살려 둔 실행(`printf startup; exec sleep 5`): callback 위치 2(reader), 3초 동안 회수되지 않았고 callback을 놓은 뒤 0ms 안에 회수됐습니다. 회수가 PTY 출력 소비(reader)에 묶여 있다는 뜻입니다.
    - 같은 조건에서 reader가 callback을 쥐도록 고정(reader 시작 전 20ms 지연, 계측 전용)하고 ECHO를 끈 실행: 통과. ECHO를 켠 실행: 실패, callback을 놓은 뒤 0ms 안에 회수.
- 결론: 제품 결함입니다. 정리가 child를 죽이기 전에 writer를 놓아 살아 있는 child의 tty에 `"\n"`+EOF를 넣고, 그 echo가 slave 출력 대기열에 남습니다. 죽는 child가 slave를 닫을 때 출력 대기열이 비기를 기다리는데(macOS tty close의 drain, 위 실험으로 관측한 동작이며 커널 소스는 확인하지 않음), 그 대기열을 비울 reader는 잡힌 callback 때문에 읽지 못하므로 `waitpid`가 callback이 돌아올 때까지 끝나지 않습니다. 부하가 없으면 child가 정리 전에 이미 종료해 echo가 생기지 않으므로 통과했습니다. 제한 시간(3초)이 짧은 것이 아니라 callback이 풀릴 때까지 영원히 기다리는 구조였습니다.

### 6.3 구현

- 제품: `PtySpawnOwner::drop`에서 writer·master 해제를 child 회수 뒤로 옮겼습니다(두 줄 이동). 정리가 살아 있는 child에 입력을 넣지 않고 먼저 SIGHUP·`wait`로 회수한 뒤 writer(EOF 쓰기)·master를 놓습니다. slave가 닫힌 뒤의 EOF 쓰기는 기존에도 부하 없는 실행마다 일어나던 경로(child가 먼저 종료)라 막히지 않음을 확인한 셈입니다.
- 검사(재현 먼저): 같은 검사의 child를 `LIVE_CHILD_COMMAND`(`printf startup; exec sleep 30`)로 바꿔 정리 시점에 항상 살아 있게 하고, `clone_reader` 시험 seam에 `HeldDrainReader`를 넣어 첫 출력 뒤의 읽기를 callback을 놓을 때까지 막습니다(상태 기반 gate, 시간 대기 없음). 원래 callback 하나만 잡던 검사는 flusher가 callback을 쥔 실행에서 reader가 한 번 더 읽어 echo를 비우므로 결함이 일정에 따라 숨었습니다. 처음 만든 gate(callback 시작 뒤의 읽기만 막음)는 reader가 이미 커널 read 안에 있으면 echo를 읽어 버려 수정 전 3회 중 1회만 실패했고, "첫 출력 뒤의 읽기"로 바꿔 결정적으로 만들었습니다.
- 제한 시간·sleep·재시도 변경 없음.

### 6.4 검증

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| 수정 전, 새 검사 | `-- pty::tests::부분_시작_오류는_child_회수_뒤에도 --test-threads=1` 3회 | 3회 모두 `did not reap its child: Elapsed(())` 실패 |
| 수정 뒤, 새 검사 | 같은 명령 3회 | 3회 모두 1 passed |
| 수정 뒤 부하 | `-- pty:: --test-threads=8` 5회 | 5회 모두 39 passed |
| 형식 | `cargo fmt --manifest-path crates/taide-infra/Cargo.toml -- --check` | exit 0 |
| 컴파일 | `cargo check --quiet --all-targets --manifest-path crates/taide-infra/Cargo.toml --locked --offline --target-dir …` | exit 0, 경고 없음 |
| 사용처 컴파일 | 위 앱 `cargo check --all-targets` | exit 0 |

- `taide-infra`는 Tauri 앱과 공용입니다. 바뀐 것은 부분 시작 실패 정리의 순서뿐이며 정상 commit 경로(`PtySession`)는 그대로입니다. Tauri 쪽 검사와 공용 crate 전체 검사는 실행하지 않았습니다(메인 병합 게이트).

### 6.5 남은 범위

- child가 정리 전에 출력해 둔 바이트를 reader가 아직 읽지 못한 상태에서 callback이 막혀 있으면, child의 tty close가 그 출력의 drain을 기다리므로 회수는 여전히 callback에 묶입니다. 이는 정리 순서가 아니라 OS tty 동작이며 reader가 같은 fd를 dup으로 쥐고 있어 master 해제로도 풀리지 않습니다. 실행이 필요해지는 시점: 출력 소비자가 막힌 채 터미널 시작 실패 정리가 늦는다는 보고가 있을 때.
- Windows(ConPTY)에서 master 해제를 child 종료 뒤로 옮긴 영향은 실행 환경이 없어 확인하지 않았습니다.
- 위 "macOS tty close drain"은 실험(ECHO 켬/끔, callback 해제 직후 회수)으로 관측한 동작이며 커널 소스로 확인하지 않았습니다.
- `docs/quality-assurance/2026-09-29-pty-join-ci-timeout.md` 17행의 정리 순서 설명("writer/master 해제, child 회수 뒤 …")은 이번 수정 전 순서입니다. 과거 기록이라 고치지 않고 여기 적습니다.

### 6.6 수정 (followups-2 lane 리뷰 반영, 2026-12-01): SIGHUP을 무시하는 child

- 리뷰 지적(비차단, 낮은 위험): 회수 때의 종료 요청은 `PtyChildWaitOwner::drop`(`pty.rs` 72-85행)의 `clone_killer()`, 즉 portable-pty 0.9.0 unix `ProcessSignaller::kill`(`lib.rs` 323-333행)이고 SIGHUP만 보내며 SIGKILL로 올리지 않습니다(유예 뒤 SIGKILL이 있는 것은 `std::process::Child`용 `kill`, 340-373행). 새 순서는 writer·master를 쥔 채 `wait`하므로 SIGHUP을 무시하는 child의 부분 시작 정리가 끝나지 않을 수 있습니다.
- 코드로 확인한 범위: 지적은 맞지만 이전 순서의 보호 수단은 master 해제가 아니라 writer 해제였습니다. reader worker가 시작된 뒤에는 `clone_pty_reader`가 dup한 master fd를 reader가 쥐고 있어 `self.master.take()`로 tty가 hangup되지 않고(6.5 첫 항목과 같은 이유), 이전 순서에서 SIGHUP을 무시하는 child를 끝낼 수 있던 것은 `UnixMasterWriter::drop`이 쓰는 `"\n"`+VEOF 입력뿐입니다. 따라서 차이가 나는 child는 "SIGHUP을 무시하면서 stdin EOF에는 종료하는" 경우로 좁혀집니다. 대화형 셸(bash·zsh·fish)은 SIGHUP에 종료하므로 해당하지 않고, 이 경로는 child를 띄운 뒤 세션 commit 전에 실패한 경우에만 지납니다. commit된 세션의 정리(`PtySession::drop`의 `kill` 뒤 필드 해제로 writer EOF)는 바꾸지 않았습니다.
- 결정: 코드는 바꾸지 않았습니다. writer 해제(EOF 입력)를 회수 앞으로 되돌리면 6.2에서 결정적으로 재현한 회수 막힘이 돌아오고, SIGHUP 뒤 일정 시간 안에 끝나지 않으면 SIGKILL로 올리는 안은 시간 기반 유예와 새 종료 정책(원본 Tauri 앱도 같은 `taide-infra`를 쓰며 SIGHUP만 보냄)이라 이 lane에서 정하지 않습니다. needsUserDecision으로 넘깁니다.
- 남은 위험: SIGHUP을 무시하고 stdin EOF로만 끝나는 child가 부분 시작 실패를 만나면 정리가 그 child의 자연 종료까지 기다립니다. 실행이 필요해지는 시점: 셸 설정(`trap '' HUP` 등)이나 터미널 실행 명령에서 시작 실패 뒤 정리 지연이 보고될 때, 또는 위 종료 정책을 정할 때. `taide-infra`는 Tauri와 공용이라 메인 병합 게이트에서 공용 crate 전체 검사가 필요합니다(이 lane은 `pty::` 필터만 실행). Windows ConPTY 영향은 6.5와 같이 확인하지 않았습니다.
