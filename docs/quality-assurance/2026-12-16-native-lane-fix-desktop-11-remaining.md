# fix-desktop-11 lane 2/2 (remaining): 원인을 확정하지 못한 흔들리는 앱 검사

- 날짜: 2026-12-16
- worktree: `TAIDE-lanes/fix-desktop-11`(브랜치 `lane/fix-desktop-11`, 기준 `ca8c5f62`), cargo target `TAIDE-lanes/targets/fix-desktop-11`. 앞 묶음(typescript)의 미커밋 변경 9개 파일과 QA·버그 문서를 유지한 채 이어서 작업했습니다(시작 때 `git diff -G "DIAG|diag_|eprintln!|thread::sleep|time::sleep|from_millis" --stat` 출력 없음, 임시 코드 없음).
- 대상 ID: f11-unicode-hover, f11-outline-documentation, f11-plugins, f11-json-peek, f11-aux-task-runner, f11-peek-load, f11-restore-test-debt
- 출발점: `2026-12-15-native-lane-fix-desktop-9-remaining.md` 3·10절, `…-fix-desktop-9-restore.md` 10절, `2026-12-14-native-lane-fix-desktop-8-sweep.md` 4.5~4.8·11절, `…-fix-desktop-4-overload.md` 4절, 앞 묶음 `2026-12-16-native-lane-fix-desktop-11-typescript.md`
- 기능표: 대상이 기능표 행이 아니고 제품 동작을 바꾸지 않아 고치지 않았습니다.
- 제품 동작, UI crate, taide-model, Cargo.toml·Cargo.lock 변경 없음. 제품 파일 변경은 `editor-highlights.rs`의 상수 공개 범위 한 줄(`TRIGGER_DELAY`를 `pub(crate)`, 값·동작 그대로)뿐이고 나머지는 앱 lib 검사 파일입니다(8절).
- 원인 기록: `docs/bug/2026-12-16-native-app-test-flake-highlight-trigger-wall-clock.md`(새로 보인 검사 결함)

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사·근거 |
| --- | --- | --- | --- |
| f11-unicode-hover | deferred | `application-unicode-links-tests.rs`(진단만) | 수집·최종 실행 9회(4-thread 4회 완주, 16-thread 4회, 4-thread 1회 중단) 모두 재발 없음. 실패 때 포인터·hover 대상·layer·툴팁 상태를 찍는 진단을 넣음(6절) |
| f11-outline-documentation | partial | `application-startup-tests.rs` | `active-documentation-before-exit`는 16-thread 실행 5·9에서 재발했고 실패한 실행에서 원인을 실측했습니다(4절): ShowHover를 보낸 순간 그 문서의 LSP 세션이 Degraded(전송 끊김)였고, 요청은 만들어졌지만 응답 때 provider가 바뀌어 버려졌으며, 검사는 logic만 돌며 기다려 다시 요청하지 않습니다. 남은 것: 그 순간 합성 LSP 서버의 전송이 왜 끊겼는지(4.3절). 같은 검사에서 새로 보인 F8 강조 deadline 단언 실패는 원인 확정·고침(3절, 단독 30회 0 실패) |
| f11-plugins | deferred | `application-settings-plugins-tests.rs`, `application-settings-sections-tests.rs`(진단만) | 재발 없음. 위치를 읽은 프레임·누른 프레임의 휴지통 egui id(NodeId)와 행 위치를 실패 메시지에 넣어 유형 (바)·늦은 `Reply::Plugins`를 다음 실패에서 가를 수 있게 함 |
| f11-json-peek | deferred | `application-json-tests.rs`(진단만) | 재발 없음. marker hover·툴팁·popup·layer 진단 |
| f11-aux-task-runner | deferred | `application-terminal-agent-tests.rs`(진단만) | 재발 없음. `overlay_viewport`·보내지 않은 입력·보조 창 상태·`pending_dirty`·host 응답 대기·toast 진단(5.3절의 pass 미진행 경로를 가를 값 포함) |
| f11-peek-load | deferred | `application-code-actions-tests.rs`, `application-context-menu-tests.rs`(진단만) | 재발 없음. code_actions는 host 응답 대기·스냅샷/host 탭·`files`, context_menu는 스냅샷/host의 (revision, owner pane 활성 탭) |
| f11-restore-test-debt | partial | `application-file-loading-tests.rs` | 보강 후 단독 30회 0 실패. 이전 순서를 따라 하는 임시 가짜 복원으로 "다른 보유자가 있으면 기존 단언이 통과"를 재현했고 보강한 단언은 실패함을 확인(5절). 남은 통과 경로는 5절 끝 |

## 2. 수집 표와 최종 실행(앱 lib 전체, 저우선순위)

공통 명령: `taskpolicy -b cargo test --manifest-path <앱> --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<N> --skip <휴지통 검사 3개>`(앱 lib에는 휴지통 검사가 없어 `0 filtered out`, `tests/explorer-delete.rs`는 실행하지 않음). 같은 시간에 fix-desktop-16·17 lane이 빌드·검사했습니다(부하 평균 7~33). 한 실행이 끝난 뒤 다음을 시작했습니다.

코드: 실행 1은 앞 묶음 끝 코드(내장 TS 직렬화 포함). 실행 2는 진단 1차 + restore 보강. 실행 3~5는 최종 코드에서 아웃라인 검사의 documentation 진단 문자열만 덜 들어간 판(4.2절의 LSP 요약·failure log 항목 추가 전, 동작 같음). 실행 6~9는 최종 코드.

| 실행 | threads | 결과 | 실패 |
| --- | --- | --- | --- |
| 1 | 4 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 366.33s` | 없음 |
| 2 | 4 | 중단(556개 끝난 시점, 그때까지 실패 0). 3절 실패를 고쳐 코드가 바뀌므로 최종 코드 실행으로 이어 감 | 중단 전 없음 |
| 3 | 16 | `test result: FAILED. 1417 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 354.60s` | `typescript_tests` 3(`phase=javascript hover`, `phase=mixed line ending syntax marker`, `phase=typescript references peek`, 앞 묶음의 남은 원인, 이 묶음 대상 밖), `shortcut_audit_tests::실제_app의_모든_앱_단축키는_팔레트_입력칸에_포커스가_있어도_원본_동작을_한다`(`application-shortcut-audit-tests.rs:654:5: 2 of 43 shortcuts failed: "quick-open" (Palette): the palette input never took keyboard focus; "explorer" (Palette): …`, 7절) |
| 4 | 16 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 278.94s` | 없음 |
| 5 | 16 | `test result: FAILED. 1420 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 275.47s` | `startup_tests::actual_app의_아웃라인_…`(`application-startup-tests.rs:57:5: phase=active-documentation-before-exit; …`, 값은 4.1절) |
| 6 | 4 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 400.96s` | 없음 |
| 7 | 4 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 417.94s` | 없음 |
| 8 | 4 | `test result: ok. 1421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 391.34s` | 없음 |
| 9 | 16 | `test result: FAILED. 1420 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 304.09s` | `startup_tests::actual_app의_아웃라인_…`(같은 단계, 값은 4.1절) |

- 수집(지시: 4-thread 두 번, 16-thread 세 번): 4-thread 실행 1·6, 16-thread 실행 3·4·5. 최종 코드(지시: 4-thread 세 번, 16-thread 두 번): 4-thread 실행 6·7·8은 모두 통과, 16-thread는 실행 9(최종 코드)와 진단 문자열만 다른 실행 4·5.
- 대상 검사 가운데 재발한 것은 f11-outline-documentation 하나(16-thread 4회 중 2회)였고, 나머지 대상(unicode hover, plugins, JSON peek, 보조 창 task runner, peek 적재 두 검사)은 9회 모두 재발하지 않았습니다. 내장 TS 직렬화 뒤의 부하 구성에서 이 검사들이 다시 실패하지 않았다는 수집 결과이며, 원인이 없어졌다는 뜻은 아닙니다.

## 3. 새로 보인 실패: 아웃라인 시작 검사의 F8 강조 deadline 단언(검사 결함, 고침)

- 관찰: 앞 묶음(typescript) 실행 1(16-thread, 저우선순위)에서 `application-startup-tests.rs:3582:5: assertion failed: peek_trigger_deadline > Instant::now()`. f11-outline-documentation과 같은 검사의 다른 단계입니다.
- 원인·결정적 재현·수정: `docs/bug/2026-12-16-native-app-test-flake-highlight-trigger-wall-clock.md`. 키를 처리한 paint 뒤 실제 시계의 남은 시간(250 ms)을 단언한 검사 결함입니다. 300 ms 주입으로 `panicked at src/application-startup-tests.rs:2712:5: actual F8 must dispatch the delayed explicit trigger`(`0 passed; 1 failed; … finished in 1.23s`)를 만들었고, 키 직전 시각 기준으로 `deadline >= before + TRIGGER_DELAY`를 단언하게 고친 뒤 같은 주입에서 `1 passed`(`finished in 2.83s`)였습니다. 주입은 지웠습니다.
- 같은 모양 찾기: 앱 검사 파일 전체에서 `> Instant::now()` 꼴은 이 검사의 두 곳(본문 F8, peek F8)뿐이었고 둘 다 고쳤습니다.
- 단독 30회: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱> <lane target> actual_app의_아웃라인_workspace_심볼과_구문_접기는 30 1` → `summary: 30 ok, 0 failed`(한 회 2.48~2.71초).

## 4. f11-outline-documentation: `active-documentation-before-exit`(실패한 실행에서 실측, partial)

### 4.1 실패한 실행의 값

검사는 읽기 전용 탭에 `ShowHover` 편집을 넣고 paint 한 번 뒤, logic만 도는 `wait_for`로 hover payload를 10초 기다립니다(paint를 돌지 않으므로 이 사이에 hover를 다시 요청하는 경로가 없음).

- 실행 5(16-thread): ShowHover paint 직후 `request=true; pending=true; hover_providers=Some(0)`, 실패 시점 `request=false; pending=false; hover_providers=Some(1)`. revision(4)·선택·read_only·초점 탭·파일 관찰·적재·host 응답 대기·`pending_dirty`·toast는 두 시점이 같았습니다.
- 실행 9(16-thread, 진단 확장 뒤): ShowHover paint 직후 `hover_providers_and_lsp=Some(({}, Some(Summary { running: 0, total: 1, has_crashed: true })))`, 실패 시점 `Some(({ProviderIdentity { owner: Owner(…), generation: 1, capability_revision: 0 }}, Some(Summary { running: 1, total: 1, has_crashed: false })))`, `failure_log={"native document symbols failed: TransportClosed"}`. 나머지 값은 실행 5와 같습니다.

### 4.2 판정(실측)

- ShowHover paint에서 hover 요청은 그때의 provider 집합으로 만들어졌습니다(`available`이 참이어야 요청이 생김). 바로 뒤 그 문서의 LSP 세션은 `Degraded`(`has_crashed`, `running: 0`)였고 provider 집합이 비었습니다. 세션 snapshot은 전송이 닫히면 `Degraded`·`TransportClosed`로 바뀌고 문서 capability를 비웁니다(`crates/taide-lsp/src/native/session.rs` 221~236행, `native.rs` 160~180행).
- 응답(`Reply::Documentation`)을 받을 때 provider를 다시 계산해(`domains/editor.rs` 3738~3769행) 요청 때 집합과 다르면 entry를 지웁니다(`editor-documentation.rs` 478~495행). 실패 시점에는 서버가 다시 떠 `generation: 1`의 provider가 있지만 요청 entry는 이미 없습니다(`request=false`).
- 따라서 실패의 직접 원인은 "hover 요청과 응답 사이에 LSP 서버 전송이 끊겨 재시작됨 → 요청이 버려짐 → 검사는 다시 요청하지 않고 logic만 돌며 기다림"입니다. 제품은 끊긴 세션을 재시작하고 다음 요청에는 응답하므로, 사용자가 hover를 다시 요청하면 보입니다.

### 4.3 남은 것(원인 미확정)

- 그 순간 합성 LSP 서버(`examples/native-lsp-mock.rs`, `--native-workspace-symbols-folding-highlights`)의 전송이 왜 끊겼는지 확정하지 못했습니다. 이 모드에는 의도한 crash 경로가 없고, mock은 처리한 method가 32개(`MAX_METHODS`)를 넘거나 지원하지 않는 method를 받으면 오류로 종료합니다(603~606, 2407행).
- 임시 진단(지움): mock이 받은 method를 stderr에 찍고 검사의 `rust-analyzer` 스크립트에서 stderr를 fixture 파일로 돌려 통과 실행에서 읽었습니다. 기록된 것은 첫 서버 하나의 12개(`initialize` … `textDocument/didClose`, `shutdown`, `exit`)뿐이었고, 그 뒤 읽기 전용 단계의 강조·hover를 처리한 서버의 method는 그 파일에 남지 않아 예산 초과 여부를 가르지 못했습니다. 이 lane은 여기서 멈추고 진단 메시지에 LSP 요약과 failure log를 남겼습니다(대기 조건·deadline 그대로).
- 다음에 볼 곳: 읽기 전용 단계의 서버가 어떤 실행 경로로 떠서 stderr가 어디로 가는지(`lsp.rs` `plans`·세션 생성), 그 서버의 종료 코드. 예산 초과로 확인되면 fixture 예산이 이 검사의 정상 요청 수를 담도록 근거와 함께 정하거나, 검사가 ShowHover 전에 서버 세션이 Running인지를 확인하게 바꾸는 것이 후보입니다(둘 다 이번에 하지 않음).
- 같은 모양의 다른 자리: 같은 검사의 `main-body-hover-response`·`main-body-signature-response` 단계도 "paint 한 번 뒤 logic만 도는 대기"입니다. 이번 실행들에서는 실패하지 않았습니다.

## 5. f11-restore-test-debt(검사 보강, partial)

- 지적(restore QA 10절): `실제_느린_감시자_복원은_…`의 `!can_settle_before_rescan`은 멈춘 직후 검사 스레드에서 한 번 `now_or_never`로 잠금을 시도했습니다. 이전 순서(잠금을 놓은 뒤 재검사 publish)로 되돌아가도, 그 순간 다른 작업이 잠금을 쥐고 있으면 None이라 통과합니다.
- 결정적 재현(임시 검사 `diag_old_order_restore_checks`, 지움): 제품 함수 대신 이전 순서(잠금 획득 → 놓음 → 재검사 publish)를 그대로 따라 하는 가짜 복원을 같은 실제 App state·event sink에 붙이고 재검사 publish에서 멈췄습니다. (a) 다른 보유자 없음, (b) 놓은 직후 다른 작업이 잠금을 쥐었다가 복원이 재개된 뒤 재검사를 알리기 전에 놓음. 출력:
  - `DIAG old order, other_holder=false: original !can_settle_before_rescan=false (passes=false); new: !is_announced_at_pause=true !is_lock_free_at_rescan=false is_announced_before_settle_lock=false (passes=false)`
  - `DIAG old order, other_holder=true: original !can_settle_before_rescan=true (passes=true); new: !is_announced_at_pause=true !is_lock_free_at_rescan=true is_announced_before_settle_lock=false (passes=false)`
  - (b)에서 기존 단언은 이전 순서인데도 통과했고(지적 재현), 보강한 단언은 실패했습니다. 같은 실행: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1420 filtered out; finished in 0.54s`(임시 검사는 값만 찍고 단언하지 않음, 다른 하나는 보강한 실제 검사가 새 순서에서 통과). 첫 시도는 가짜 보유자에게 놓으라는 신호를 멈춘 tokio worker 스레드에서 보내 그 task가 같은 worker의 LIFO 칸에 갇혀 시간 초과했고(임시 검사의 결함), 신호를 별도 OS 스레드에서 보내게 고쳐 위 결과를 얻었습니다.
- 보강(검사 파일 `application-file-loading-tests.rs`만):
  1. 멈춘 sink(`RescanPause`)가 재검사를 App sink로 넘긴 직후 `announced`를 세웁니다. 멈춘 직후 `!is_announced_at_pause`(재검사가 아직 UI에 알려지지 않음)를 단언해 측정 시점이 알림 앞임을 확정합니다(지시의 보강 항목).
  2. 잠금 시도를 복원 스레드가 재검사를 publish하는 그 순간(멈추기 직전)에 합니다(`is_lock_free_at_rescan`). 새 순서에서는 복원 자신이 쥐고 있어 언제나 false입니다. 이전 순서에서는 다른 작업이 끼어들 틈이 검사 스레드가 깨어나는 시간만큼 줄어듭니다.
  3. 멈춘 동안 `settle_startup_observations`와 같은 잠금 요청을 대기열에 넣고(한 번 poll, 즉시 얻으면 그 자체로 실패), 멈춤을 푼 뒤 그 요청이 잠금을 얻은 순간에 재검사가 이미 알려졌는지(`is_announced_before_settle_lock`)를 단언합니다. 새 순서에서는 복원이 재검사를 알린 뒤에야 잠금을 놓으므로 언제나 true입니다. 이전 순서에서는 다른 보유자가 있어도 그 보유자가 재개된 복원의 알림보다 먼저 잠금을 놓으면 실패합니다((b)).
- 검증: 보강한 검사 단독 30회 `summary: 30 ok, 0 failed, filter=실제_느린_감시자_복원은, test-threads=1`(한 회 0.42~0.51초), 최종 앱 lib 전체 실행 6~9 통과.
- 남은 통과 경로(정확히): 이전 순서에서 다른 작업이 복원이 잠금을 놓은 직후부터 재개된 복원이 재검사를 알릴 때까지 잠금을 계속 쥐고 있으면 셋 모두 통과합니다. tokio `Mutex`는 보유자를 알려 주지 않아 "복원이 쥐고 있음"과 "다른 작업이 쥐고 있음"을 시간 제한 없이 가를 방법이 없고, 시간 제한으로 가르는 것은 lane 규칙(sleep·시간으로 맞추기 금지)에 걸려 하지 않았습니다. 이 검사는 감시자를 뗀 뒤 프레임을 돌리지 않으므로 그런 보유자는 UI가 만드는 작업이 아닌 배경 작업뿐입니다. 그래서 "반드시 실패"는 이 경로를 뺀 범위에서만 성립하고 판정을 partial로 둡니다.

## 6. 진단 메시지(대기 조건·deadline 그대로, 실패 때만 값 출력)

| id | 검사·단계 | 실패 메시지에 더한 값 |
| --- | --- | --- |
| f11-unicode-hover | `unicode_links_tests::실제_app_보이지_않는_문자는_…` `unicode hover 문구`(`frame_until_diagnosed`) | 포인터 위치·멈춤·egui 시간·마지막 이동/누름 뒤 시간, 포인터 아래 layer, 본문 id와 그 응답(hovered, contains_pointer, rect, layer), 본문 툴팁이 직전 프레임에 열렸는지, 열린 egui popup 유무, 배경 밖의 보이는 layer(order, rect), 포인터 아래 byte, 내장 TS hover 요청·응답 유무, 마지막 프레임에 그린 글자 |
| f11-outline-documentation | `startup_tests::actual_app의_아웃라인_…` `active-documentation-before-exit`(`wait_for_diagnosed`) | ShowHover를 보낸 탭이 읽기 전용 탭인지, ShowHover paint 직후와 실패 시점 각각의 hover 요청·pending, hover provider 집합과 LSP 요약(running, total, has_crashed), 셸 스냅샷 초점 탭, workspace busy·디스크 선택·탭 닫기 대기, 문서 revision·read_only·선택, 파일 관찰·적재 수, host 응답 대기 수, `pending_dirty` 수, toast 수, failure log |
| f11-json-peek | `json_tests::actual_app의_json_peek는_현재_문서_…` 진단 툴팁 단언 | 포인터 위치, 대기 끝의 marker rect와 지금의 marker 응답(rect, hovered, contains_pointer, layer), marker·본문 툴팁이 직전 프레임에 열렸는지, 포인터 아래 layer, 열린 popup 유무, 포인터 상태, 보이는 layer |
| f11-aux-task-runner | `terminal_agent_tests`의 `auxiliary_until`(모든 단계) | 돈 프레임 수, 팔레트 열림·입력 포커스·행 수, `overlay_viewport`, 메인 창 focused, 아직 보내지 않은 viewport별 입력 수, 보조 창별(viewport, focused, 초점 편집기, 그린 글자 수), `pending_dirty` 수, host 응답 대기 수, toast 수 |
| f11-plugins | `settings_plugins_tests::실제_plugins_section은_…` `uninstall dialog`·`uninstalled`(`Scene::until_diagnosed`) | 누른 휴지통 rect, 위치를 읽은 프레임·누른 프레임·그다음 프레임 각각의 `Uninstall` 접근성 노드(NodeId=egui id, rect)와 플러그인 행 위치, 실패 시점 노드, modal layer, 키보드 포커스 / 오류·성공 알림과 디스크의 플러그인 폴더 |
| f11-peek-load | `code_actions_tests`의 `wait`(모든 단계) | host 응답 대기 수, 셸 스냅샷과 host의 탭 제목, `files` 경로 |
| f11-peek-load | `context_menu_tests::실제_터미널_실행의_추가_peek와_…` peek 닫힘 단언 | 셸 스냅샷과 host 각각의 (layout revision, owner pane 활성 탭 제목) |

- f11-aux-task-runner의 남은 가설 (2)에 대해 코드로 본 것: 보조 창 pass의 `show_window`는 `flush_dirty()`가 false(host 명령 채널 가득 참 등으로 `SetDirty` 제출 실패)면 그 pass의 intent를 적용하지 않고 false를 돌려줍니다(`application.rs` 2184~2192행, 2205~2225행). 단축키로 생긴 팔레트 열기 intent도 이 경로로 버려질 수 있어, 진단에 `pending_dirty`·host 응답 대기·toast(`report_once`)를 넣었습니다. 실패가 재발하지 않아 확인하지 못했습니다.

## 7. 새로 보인 실패: 단축키 감사 검사의 팔레트 포커스 준비 단계(원인 미확정, 고치지 않음)

- 검사: `application::domains::commands::shortcut_audit_tests::실제_app의_모든_앱_단축키는_팔레트_입력칸에_포커스가_있어도_원본_동작을_한다`. 앞 묶음 typescript 실행 6(8-thread)에서 `6 of 43 shortcuts failed`, 이 묶음 실행 3(16-thread)에서 `2 of 43 shortcuts failed: "quick-open" (Palette): the palette input never took keyboard focus; "explorer" (Palette): the palette input never took keyboard focus`. 실행 4~9에서는 통과.
- 실패 지점: 단축키를 보내기 전 준비(`prepare`, `application-shortcut-audit-tests.rs` 544~584행). 편집기 포커스를 확인한 뒤 `palette.open`을 직접 부르고, 매 프레임 뒤 "팔레트가 열려 있고 키보드 포커스가 있으며 그 포커스가 편집기 포커스와 다름"을 기다립니다. 단축키 동작 자체가 아니라 준비 단계가 실패한 것입니다.
- 가설(확인 안 함): (1) 팔레트를 연 직후 늦게 그려지는 편집기의 포커스 요청이 매 프레임 팔레트 뒤에 와서 팔레트 입력이 포커스를 얻지 못함, (2) 6절의 pass 미진행 경로로 팔레트 입력이 그려지지 않음.
- 고치지 않은 이유: 이 파일은 같은 시간에 fix-desktop-16 lane이 보조 창 열을 고치고 있어(lane 경계) 진단을 넣는 것도 병합 충돌 위험이 있어 하지 않았습니다. 다음에 볼 곳: 실패한 행의 마지막 프레임에서 `memory.focused()`·편집기 포커스 id·팔레트 입력 id·`overlay_viewport`를 실패 메시지에 넣어 수집(fix-desktop-16 병합 뒤).

## 8. 바꾼 파일

| 파일 | 내용 |
| --- | --- |
| `native/taide-native-app/src/editor-highlights.rs` | `TRIGGER_DELAY`를 `pub(crate)`로(값·동작 그대로, 검사가 같은 상수를 참조하기 위함, 범위 밖 최소 변경) |
| `application-startup-tests.rs` | F8 강조 deadline 단언 두 곳을 키 직전 시각 기준으로(3절), `wait_for_diagnosed`와 documentation 단계 진단 |
| `application-file-loading-tests.rs` | restore 검사 보강(5절) |
| `application-unicode-links-tests.rs` | `frame_until_diagnosed`, hover 진단(리뷰 반영 뒤 포인터·응답·보이는 layer 값은 `json_tests`의 공용 helper를 씀, 12절) |
| `application-json-tests.rs` | 진단 툴팁 단언 메시지, 두 파일이 함께 쓰는 진단 helper `pointer_diagnosis`·`response_diagnosis`·`visible_overlays`(12절) |
| `application-terminal-agent-tests.rs` | `auxiliary_until` 진단 |
| `application-settings-sections-tests.rs` | `Scene::until_diagnosed`(기존 `until`은 빈 진단으로 위임. 처음에는 메시지에 `, ` 한 조각이 더해졌고, 리뷰 반영으로 빈 진단이면 원래 메시지 `phase=…, painted=…` 그대로 나오게 고침, 12절) |
| `application-settings-plugins-tests.rs` | 휴지통 누름 프레임 기록과 진단(누름 동작은 `Scene::click`과 같은 두 프레임을 풀어 쓴 것) |
| `application-code-actions-tests.rs` | `wait` 실패 메시지 확장 |
| `application-context-menu-tests.rs` | peek 닫힘 단언 메시지 |

`examples/native-lsp-mock.rs`는 4.3절 임시 진단 때 바꿨다가 되돌렸고, 되돌린 뒤 예제를 다시 빌드했습니다(diff 없음).

## 9. 정적 검사와 임시 코드

- `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check`: 종료 0(출력 없음, 최종 코드).
- `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0, 출력에 `taide-native-app/src` 진단·`error` 줄 0건(vendor crate의 rustc 경고뿐). 같은 명령에 `--features inspection`: 종료 0, 같은 확인 0건. 두 명령 모두 최종 코드(임시 진단을 지운 뒤)에서 다시 실행해 종료 0이었습니다.
- `cargo test --quiet … --lib -- string_audit`: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1419 filtered out`(사용자에게 보이는 문구를 더하지 않음, 진단 문자열은 검사 파일의 단언 메시지뿐).
- 대상 검사 묶음(최종 코드): `cargo test --quiet … --lib -- --test-threads=2 unicode_links_tests actual_app의_아웃라인_workspace_심볼과 actual_app의_json_peek는_현재_문서 실제_app_보조창_task_runner는 settings_plugins_tests code_actions_tests 실제_터미널_실행의_추가_peek와 실제_느린_감시자_복원은 editor_highlights` → `test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 1367 filtered out; finished in 17.95s`.
- 임시 코드: 임시 검사 `diag_old_order_restore_checks`와 그 sink, 두 곳의 300 ms 주입, mock의 method 출력과 검사 스크립트의 stderr 돌림·로그 출력을 모두 지웠습니다. `git diff -G "DIAG|diag_|diag-mock|eprintln!|thread::sleep|time::sleep|from_millis" --stat`는 `editor-highlights.rs` 한 줄만 보입니다(공개 범위를 바꾼 상수 줄에 원래 있던 `Duration::from_millis(250)`이 걸림). 새 코드 주석·`#[allow]`·`#[ignore]`·sleep·deadline 변경·재시도 없음.
- UI crate·taide-model을 바꾸지 않아 UI 전체 검사와 wasm check는 해당 없습니다.

## 10. 원본과 다르게 둔 점·사용자 실기 항목

- 원본과 다르게 둔 점: 없음. 제품 동작을 바꾸지 않았습니다(상수 공개 범위만).
- 사용자 실기 항목: 없음(검사 수정과 진단만).

## 11. 테스트 부채

- f11-outline-documentation(4.3절): 16-thread 저우선순위 4회 중 2회 실패. 재현 조건은 16-thread 과부하. 고치지 않은 이유: 합성 서버 전송이 끊기는 원인을 확정하지 못했고, 검사가 hover를 다시 요청하게 하는 것은 재시도라 금지입니다. 남은 위험: 게이트·CI가 16-thread 과부하에 가까우면 이 단계가 다시 실패합니다. 실행이 필요해지는 때: 다음 실패 메시지의 LSP 요약·failure log로 끊긴 원인을 보고, 4.3절 "다음에 볼 곳"부터.
- f11-restore-test-debt 남은 통과 경로(5절 끝): 실행이 필요해지는 때: `NativeProjects::restore_watchers`의 잠금·publish 순서를 바꿀 때.
- 재발하지 않은 대상 5개(unicode hover, plugins, JSON peek, 보조 창 task runner, peek 적재 둘): 원인 미확정. 다음 실패 메시지의 진단 값(6절)으로 원인을 가릅니다.
- 단축키 감사 검사의 팔레트 준비 단계(7절): fix-desktop-16 병합 뒤 진단을 넣어 수집.
- 내장 TS 검사 3개(실행 3): 앞 묶음 typescript 11절 결정 항목에 따름.

## 12. 수정(fix-desktop-11 lane 리뷰 반영, 2026-12-16)

차단 항목은 없었고, 이 묶음에 걸린 것은 비차단 항목입니다. 판정과 처리:

| 리뷰 항목 | 판정 | 처리 |
| --- | --- | --- |
| json·unicode 검사 파일에 포인터 상태 튜플과 보이는 layer 수집 블록이 거의 같은 모양으로 겹침(2회 이상이면 공통화) | 맞음 | `application-json-tests.rs`에 `pointer_diagnosis`·`response_diagnosis`·`visible_overlays`(`pub(super)`, 기존 `new_untitled`와 같은 공개 범위)를 두고 두 파일이 함께 씀. 응답 튜플(rect, hovered, contains_pointer, layer)도 두 파일에 겹쳐 있어 함께 합침. unicode 쪽 응답 튜플 순서가 (hovered, contains, rect, layer)에서 json 쪽과 같은 (rect, hovered, contains, layer)로 바뀌었고 메시지 이름표도 맞춤. json 쪽 진단 값은 단언 인자 안으로 옮겨 실패 때만 계산됨. 대기 조건·deadline·단언은 그대로 |
| `Scene::until`이 `until_diagnosed`로 위임하면서 진단이 비면 메시지에 쉼표가 두 번(`phase=x, , painted=…`) | 맞음(모양만) | 빈 진단이면 원래 메시지 `phase=…, painted=…` 그대로, 진단이 있으면 `phase=…, <진단>, painted=…`. 메시지에 기대는 검사는 없음(앱 검사 파일에서 `should_panic`·`catch_unwind`을 쓰는 곳은 `file-log-tests.rs`와 이번 차례 확인 검사뿐이고 둘 다 이 메시지와 무관, `rg`로 확인) |
| f11-outline-documentation은 ShowHover 순간 Degraded를 실측했지만 전송이 끊긴 이유는 못 찾음, `main-body-hover-response` 단계도 같은 모양 | 맞음, 기록과 같음 | 변경 없음. 판정 partial 그대로(4.3절, 11절) |
| F8 deadline 단언을 키 직전 시각 기준으로 바꾼 것은 약화가 아님 | 리뷰가 확인 | 변경 없음 |
| `20-gates-31-33.md` 31-B2 절 끝에 묶음마다 한 줄씩 두 줄(지시는 "한 줄") | 지시의 `<묶음>` 자리표시대로 묶음마다 한 줄 | 줄 수는 그대로 둠. 병합 때 fix-desktop-16·17 갱신 줄과 순서만 맞추면 됨 |

검증은 앞 묶음 typescript 12절의 실행(같은 코드)에 함께 적었습니다.
