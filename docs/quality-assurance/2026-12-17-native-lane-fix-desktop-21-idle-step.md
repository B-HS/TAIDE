# fix-desktop-21 lane 1/2 (idle-step): 실제 App 검사의 대기 도우미가 쉬지 않고 도는 문제

> 최종 상태는 2/2 문서 `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md`가 대체합니다. 이 문서의 7·11·12절의 수(단위 검사 6개, 도우미 호출 9곳, 남은 반복 171곳)는 1/2 묶음이 끝난 시점의 값이고, 최종은 단위 검사 8개(2/2 3.1절), 도우미 호출 174곳(`yield_now` 반복 173곳 + `Scene::until`의 `sleep(POLL)` 1곳), 남은 `yield_now` 8곳(2/2 3.4절)입니다. 7절 단위 검사 가운데 `마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다`의 시각 측정 순서는 2/2 10절에서 고쳤습니다.

- 날짜: 2026-12-17 묶음(작업 2026-12-16 밤 시작, 정지 뒤 2026-12-21 재개)
- worktree: `TAIDE-lanes/fix-desktop-21`(브랜치 `lane/fix-desktop-21`), cargo target `TAIDE-lanes/targets/fix-desktop-21`. 재개 때 HEAD 는 `047344cc`(`fb1c6450` 의 자손, `fix-desktop-19` 병합 `1f8777ad` 포함)이고 미커밋 변경은 정지 전 작업자의 두 파일(이 QA 초안, `docs/utils/2026-12-17-native-idle-step-inventory.mjs`)뿐이었습니다. 코드 변경은 없었고 초안에 측정값도 없었습니다(4절 조사만 있었음). 측정은 모두 이번에 다시 실행했습니다.
- 대상 ID: w21-measure-before, w21-idle-helper, w21-apply-shared-helpers
- 출발점: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-11-typescript.md` 4·10·11절(결정 항목 1번), `…-fix-desktop-11-remaining.md` 4절, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 12절(메인 채택 결정), CI 로그 `TAIDE-lanes/logs/ci-artifacts-1214/run-49806129843/app.log`·`run-49814905849/app/app.log`·`run-49820915145/app/app.log`(저장소 밖, 읽기만 함).
- 기능표 행 대상이 아니고 제품 동작을 바꾸지 않아 기능표는 고치지 않았습니다. 제품 코드(검사 밖)는 한 줄도 바꾸지 않았습니다.

## 1. 판정 표

| ID | 판정 | 바꾼 파일 | 검사 |
| --- | --- | --- | --- |
| w21-measure-before | fixed | 이 문서(2·3절), `docs/utils/2026-12-17-native-idle-step-inventory.mjs`(정지 전 작업자가 만든 것, 그대로 씀) | 3절 측정 표(고치기 전 보통 4-thread 3회, 저우선순위 16-thread 3회, 내장 TS 30회) |
| w21-idle-helper | fixed | `native/taide-native-app/tests/support/idle-step.rs`(새 파일), `tests/support/idle-step-tests.rs`(새 파일), `src/lib.rs`(`#[cfg(test)]` 모듈 선언 3줄) | `idle_step::tests` 6개(7절 실패 → 통과) |
| w21-apply-shared-helpers | fixed | `application-inlay-hints-tests.rs`·`application-auxiliary-window-tests.rs`·`application-git-base-tests.rs`·`application-preview-tests.rs`·`application-notifications-tests.rs`·`application-json-tests.rs`·`application-settings-sections-tests.rs`(대기 반복 안의 쉬는 줄 9곳만) | 3절 측정 표(공유 도우미 적용 뒤), 앱 lib 전체 4-thread 보통 우선순위 3회 실패 0 |

## 2. 대기 반복 목록(w21-measure-before, 고치기 전 `047344cc`)

세는 명령: `rg -c 'yield_now\(\)' native/taide-native-app/src native/taide-native-app/tests` → 69개 파일, 179곳(지시문의 2026-12-16 `f29a8538` 기준 175곳에 `fix-desktop-19` 병합분이 더해짐). 종류 판정과 아래 표는 `bun docs/utils/2026-12-17-native-idle-step-inventory.mjs --summary`(행별 목록은 인자 없이)로 만들었습니다. script 는 반복을 둘러싼 `loop`·`while`·`for` 머리와 그 안의 호출로 종류를 가립니다(어림 판정이라 경계 사례는 바꾸기 전에 그 반복을 직접 읽어 확인합니다).

- 종류: 프레임 동기 반복(프레임을 돌리고 조건을 보는 반복) 100, 상태만 보는 반복(프레임 없이 값·채널만 보는 반복) 67, logic만 도는 반복 6, 정해진 횟수(`for`) 3, 시간 구간 프레임(`while Instant::now() < …`, 실제 시계의 흐름 동안 프레임을 돌리는 것) 3. 런타임은 std `thread::yield_now` 와 tokio `task::yield_now` 로 나눠 표에 적었습니다.
- 검사 파일이 아닌 곳: `src/editor-view-state-sync.rs` 의 4곳(137·159·164·172행)은 113행 `#[cfg(test)] mod tests` 안의 검사 코드입니다. 제품 코드의 `yield_now` 는 없습니다.
- "도우미 함수" 열은 `yield_now` 를 품은 함수와 (같은 파일의 호출 수/그 모듈을 import 해서 부르는 다른 파일 수)입니다. `pub(super)` 로 공유되는 것은 8행(5절 표)입니다.

| 파일 | yield_now | 도우미 | 종류별(yield_now) | 도우미 함수(같은 파일 호출/쓰는 다른 파일) | 범위 |
| --- | --- | --- | --- | --- | --- |
| src/agent-hooks-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| src/app-menu-tests.rs | 5 | 0 | 상태만 보는 반복·tokio 4, 정해진 횟수·tokio 1 | `until`(3/0) | 검사 파일 |
| src/application-ai-completion-tests.rs | 9 | 0 | 프레임 동기 반복·std 9 | `ai_inline_candidate_extension`(2/0), `ai_inline_tab_under_suggest_message`(2/0), `ai_inline_peek`(2/0) | 검사 파일 |
| src/application-ai-edit-tests.rs | 10 | 0 | 프레임 동기 반복·std 9, 상태만 보는 반복·std 1 | `ai_edit_peek`(2/0), `ai_edit_body`(3/0) | 검사 파일 |
| src/application-app-menu-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `frame_until`(5/0) | 검사 파일 |
| src/application-auxiliary-window-tests.rs | 9 | 0 | 프레임 동기 반복·std 9 | `step_until`(44/6), `choose_tab_menu`(10/1), `unfocused_until`(2/0), `main_unfocused_until`(3/0) | 검사 파일 |
| src/application-code-actions-tests.rs | 1 | 0 | logic만 도는 반복·tokio 1 | `wait`(24/0) | 검사 파일 |
| src/application-commands-tests.rs | 3 | 0 | 프레임 동기 반복·std 3 | `step_until`(29/0), `auxiliary_until`(4/0), `step_until_output`(9/0) | 검사 파일 |
| src/application-editor-auto-save-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `step_until`(5/0) | 검사 파일 |
| src/application-editor-boundary-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `step_until`(30/0) | 검사 파일 |
| src/application-error-boundary-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `step_until`(6/0) | 검사 파일 |
| src/application-explorer-views-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `until`(11/0) | 검사 파일 |
| src/application-failure-log-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | - | 검사 파일 |
| src/application-file-command-shortcut-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `step_until`(10/0) | 검사 파일 |
| src/application-file-drop-tests.rs | 2 | 0 | 상태만 보는 반복·std 2 | `frame_until`(7/0) | 검사 파일 |
| src/application-file-loading-layout-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `frame_until`(4/0) | 검사 파일 |
| src/application-git-base-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `until`(22/9) | 검사 파일 |
| src/application-git-claude-history-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | - | 검사 파일 |
| src/application-ide-sync-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `request_save`(5/0) | 검사 파일 |
| src/application-inlay-hints-tests.rs | 1 | 0 | 프레임 동기 반복·tokio 1 | `wait`(15/28) | 검사 파일 |
| src/application-json-tests.rs | 2 | 0 | 프레임 동기 반복·tokio 1, logic만 도는 반복·tokio 1 | `wait`(42/0), `new_untitled`(2/2) | 검사 파일 |
| src/application-notifications-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `frame_until`(6/4) | 검사 파일 |
| src/application-open-and-go-tests.rs | 4 | 0 | 프레임 동기 반복·tokio 2, 상태만 보는 반복·tokio 1, logic만 도는 반복·tokio 1 | `paint_until`(1/0), `wait_before_paint`(4/0), `settle_without_frames`(9/0), `breadcrumb_reveal`(1/0) | 검사 파일 |
| src/application-perf-latency-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `open_with`(2/0) | 검사 파일 |
| src/application-preview-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `wait`(22/2) | 검사 파일 |
| src/application-project-rail-tests.rs | 14 | 0 | 프레임 동기 반복·std 14 | `paint_until`(31/0), `settle_snapshot`(7/0), `step_until_state`(5/0) | 검사 파일 |
| src/application-shell-dialogs-tests.rs | 2 | 0 | 프레임 동기 반복·std 1, logic만 도는 반복·std 1 | `step_until`(5/0) | 검사 파일 |
| src/application-shell-dividers-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `release_findings`(3/0) | 검사 파일 |
| src/application-shell-layout-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `paint_until_described`(3/0) | 검사 파일 |
| src/application-shortcut-audit-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `wait`(10/0), `step_until`(3/0) | 검사 파일 |
| src/application-startup-tests.rs | 9 | 0 | logic만 도는 반복·tokio 1, 프레임 동기 반복·tokio 8 | `wait_for_diagnosed`(2/0) | 검사 파일 |
| src/application-status-bar-layout-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | - | 검사 파일 |
| src/application-sticky-definition-tests.rs | 1 | 0 | 프레임 동기 반복·tokio 1 | `wait_modifiers`(1/0) | 검사 파일 |
| src/application-tab-boundary-tests.rs | 3 | 0 | 프레임 동기 반복·std 1, 시간 구간 프레임·std 2 | `step_until`(91/0), `open_conflict_resolve`(2/0) | 검사 파일 |
| src/application-tab-drag-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `step_until`(3/0) | 검사 파일 |
| src/application-tab-menu-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `step_until`(5/0) | 검사 파일 |
| src/application-terminal-agent-tests.rs | 7 | 0 | 프레임 동기 반복·std 5, 시간 구간 프레임·std 1, logic만 도는 반복·std 1 | `step_until`(42/0), `step_until_collecting`(4/0), `call_ide_tool`(8/0), `auxiliary_until`(7/0), `live_auxiliary_until`(3/0) | 검사 파일 |
| src/application-view-toggle-shortcut-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `wait_painted`(2/0) | 검사 파일 |
| src/application-welcome-layout-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `paint_until`(5/0) | 검사 파일 |
| src/application-window-state-tests.rs | 1 | 0 | 프레임 동기 반복·std 1 | `frame_until`(3/0) | 검사 파일 |
| src/application-window-tab-shortcut-tests.rs | 2 | 0 | 프레임 동기 반복·std 2 | `until`(5/0) | 검사 파일 |
| src/breadcrumb-host-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| src/editor-ai-edit-tests.rs | 3 | 0 | 상태만 보는 반복·std 3 | `resolve`(2/0) | 검사 파일 |
| src/editor-colors-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | `settled`(5/0) | 검사 파일 |
| src/editor-completion-consumer-tests.rs | 11 | 0 | 프레임 동기 반복·std 5, 상태만 보는 반복·std 5, 상태만 보는 반복·tokio 1 | `ai_respond`(26/0), `receive`(3/0) | 검사 파일 |
| src/editor-completion-emmet-consumer-tests.rs | 1 | 0 | 상태만 보는 반복·std 1 | `settle_builtin`(5/0) | 검사 파일 |
| src/editor-completion-supply-tests.rs | 3 | 0 | 상태만 보는 반복·tokio 3 | `supplied`(3/0) | 검사 파일 |
| src/editor-documentation-images-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | `settle`(4/0), `drained`(2/0) | 검사 파일 |
| src/editor-documentation-tests.rs | 2 | 0 | 상태만 보는 반복·std 2 | - | 검사 파일 |
| src/editor-formatting-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | `native_response`(3/0) | 검사 파일 |
| src/editor-json-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | `settle`(1/0), `drained`(1/0) | 검사 파일 |
| src/editor-json-validation-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | - | 검사 파일 |
| src/editor-links-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | - | 검사 파일 |
| src/editor-schema-transport-tests.rs | 3 | 0 | 상태만 보는 반복·tokio 3 | `publish`(7/0), `drained`(12/0) | 검사 파일 |
| src/editor-selection-ranges-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `await_native`(4/0) | 검사 파일 |
| src/editor-view-state-sync.rs | 4 | 0 | 상태만 보는 반복·tokio 4 | - | #[cfg(test)] (113행) |
| src/ide-server-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | `next_diff`(2/0), `wait_until`(3/0) | 검사 파일 |
| src/ide-tools-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `next_event`(4/0) | 검사 파일 |
| src/snippet-host-tests.rs | 2 | 0 | 상태만 보는 반복·tokio 2 | - | 검사 파일 |
| src/system-usage-tests.rs | 3 | 0 | 상태만 보는 반복·tokio 3 | `settle`(4/0) | 검사 파일 |
| src/terminal-input-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| src/welcome-tests.rs | 3 | 0 | 상태만 보는 반복·tokio 3 | - | 검사 파일 |
| src/workspace-symbol-host-tests.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| tests/app-file.rs | 3 | 0 | 정해진 횟수·tokio 2, 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| tests/lsp-recovery.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| tests/preview-web-http.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `connections`(3/0) | 검사 파일 |
| tests/preview-web-lazy-host.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `reply`(3/0) | 검사 파일 |
| tests/preview-web-media.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `prepared`(4/0) | 검사 파일 |
| tests/preview-web-refresh.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `prepared`(2/0) | 검사 파일 |
| tests/preview-web-served.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | `prepared`(1/0) | 검사 파일 |
| tests/settings-controls.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |
| tests/terminal-frames.rs | 1 | 0 | 상태만 보는 반복·tokio 1 | - | 검사 파일 |

합계(고치기 전): yield_now 179, 도우미 0 / 상태만 보는 반복: yield_now 67, 도우미 0 / 정해진 횟수: yield_now 3, 도우미 0 / 프레임 동기 반복: yield_now 100, 도우미 0 / logic만 도는 반복: yield_now 6, 도우미 0 / 시간 구간 프레임: yield_now 3, 도우미 0

## 3. 측정

명령(모두 `--locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-21`, 휴지통 검사 3개 `--skip`, 측정 전에 `cargo test --no-run`으로 빌드를 끝내 컴파일 시간을 빼고 잼):

- 보통 4-thread: `/usr/bin/time -l cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> --no-fail-fast -- --test-threads=4 --skip <휴지통 3개>`
- 저우선순위 16-thread(`docs/HANDOFF.md` 7절 명령): `/usr/bin/time -l taskpolicy -b cargo test --quiet … --lib … --no-fail-fast -- --test-threads=16 --skip <휴지통 3개>`
- 내장 TS 30회: `/usr/bin/time -l bash docs/utils/2026-12-14-native-app-test-repeat.sh native/taide-native-app/Cargo.toml <target> typescript_tests 30 4 editor_typescript::tests`(두 필터로 22개 검사: `typescript_tests` 14개, `editor_typescript::tests` 8개)
- CPU 시간은 `/usr/bin/time -l`의 user + sys(cargo와 그 자식인 검사 실행 파일 합계). 부하 평균은 실행 직전 `uptime`. 같은 시간에 도는 다른 lane은 없었고, 큰 부하 평균(10~13)은 바로 앞의 내 저우선순위 측정이 남긴 값입니다.
- 기계: Apple Silicon 18코어(성능 6 + 효율 12). 앱 lib 검사 수는 고치기 전 1489, 도우미 단위 검사 6개를 더한 뒤 1495입니다.

### 3.1 고치기 전(`047344cc`, 2026-12-21 21:23~22:32)

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| before-normal4-1 | 3.27 3.00 2.66 | 1489 통과, 0 실패 | 168.64 | 171.07 | 498.38 + 34.03 = 532.41 | - |
| before-normal4-2 | 3.82 3.75 3.06 | 1489 통과, 0 실패 | 162.79 | 163.04 | 488.45 + 29.99 = 518.44 | - |
| before-normal4-3 | 3.44 3.91 3.27 | 1489 통과, 0 실패 | 163.06 | 163.32 | 488.69 + 28.7 = 517.39 | - |
| before-low16-1 | 3.10 3.76 3.33 | 1489 통과, 0 실패 | 328.83 | 329.81 | 1337.07 + 110.52 = 1447.59 | - |
| before-low16-2 | 13.23 13.34 8.32 | 1488/1489 끝남, 1 실패, 1개 끝나지 않음 | - | - | - | 1488/1489 끝남, 1개 33분 넘게 끝나지 않아 중지(TaskStop); 실패: `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다` |
| before-low16-3 | 2.86 2.80 3.92 | 1489 통과, 0 실패 | 349.54 | 350.71 | 1364.07 + 118.68 = 1482.75 | - |
| before-ts30 | 10.87 12.44 8.58 | 30회 중 30 통과, 0 실패(회당 22개 검사) | 회당 31.34~32.95 | 959.57 | 1527.05 + 32.55 = 1559.6 | - |

- before-low16-2: 1488개가 끝난 뒤 남은 1개가 33분 넘게 끝나지 않았고 그동안 부하 평균이 기준(약 2.5)으로 돌아와 그 검사는 돌지 않고 멈춰 있었습니다(바쁜 반복이면 코어 하나를 씀). terse 출력이라 남은 검사의 이름은 알 수 없고, 60초를 넘겼다고 libtest가 알린 17개(단축키 감사 5, TS 6, unicode_links 2, git diff 2, settings 2) 가운데 하나입니다. TaskStop으로 멈췄고 실패 메시지는 끝에 찍히므로 남지 않았습니다. 11절 테스트 부채.

### 3.2 공유 도우미 적용 1차(상한을 한 번에 기다림, `Notify` + `tokio::time::timeout`)

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| shared-normal4-1 | 6.18 4.47 5.08 | 1495 통과, 0 실패 | 162.34 | 164.68 | 464.92 + 29.63 = 494.55 | - |
| shared-normal4-2 | 4.03 4.67 5.08 | 1495 통과, 0 실패 | 159.92 | 160.17 | 461.32 + 29.05 = 490.37 | - |
| shared-normal4-3 | 4.01 4.63 5.00 | 1495 통과, 0 실패 | 163.67 | 163.92 | 468.94 + 30.56 = 499.5 | - |
| shared-low16-1 | 4.64 4.92 5.07 | 1495 통과, 0 실패 | 323.54 | 324.48 | 1335.42 + 113.33 = 1448.75 | - |
| shared-low16-2 | 10.89 11.79 8.53 | 1494 통과, 1 실패 | 336.75 | 337.77 | 1416.54 + 114.42 = 1530.96 | application::domains::editor::minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다 |
| shared-low16-3 | 3.43 10.80 10.00 | 1492 통과, 3 실패 | 356.48 | 357.52 | 1664.08 + 113.44 = 1777.52 | application::domains::commands::shortcut_audit_tests::file_command_tests::실제_app_option_cmd_s는_두_프로젝트_두_pane_보조_창의_변경_파일_탭을_모두_저장하고_untitled와_충돌_탭과_쓰기_실패_탭만_남긴다, application::domains::editor::minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다, application::domains::git::commit_tests::실제_app_ai_커밋_메시지는_설정의_anthropic과_gemini를_runtime_경로로_쓰고_키가_없으면_그_provider_오류를_알린다 |

- 보통 4-thread는 CPU가 평균 522.75 → 494.81초(-5.3%), 실패 0.
- 저우선순위 16-thread는 3회 중 실패 4건(minimap 2, `file_command_tests` 1, `git::commit_tests::실제_app_ai_커밋_메시지는_…` 1)이었습니다. 이 가운데 git 검사는 바꾼 도우미 `git_base_tests::until`의 `phase=provider failure`(10초)에서 시간 초과했습니다(단독 재실행 통과, 4.66초).
- 원인(8.1절 실측): `taskpolicy -b`의 저우선순위에서 macOS가 잠든 스레드 타이머에 큰 여유를 붙여, 10 ms를 요청한 쉼이 실제로 175~210 ms였습니다. 깨움 신호 없이 상한으로 돌아오는 반복은 프레임 하나에 0.2초가 들어 10초 안에 돌 수 있는 프레임이 50개 남짓으로 줄었습니다. 보통 우선순위에서도 10 ms 요청이 15 ms였습니다(결정 1의 "10 ms를 넘기지 않음"에 어긋남). 그래서 쉼을 100 µs 조각으로 나눠 기다리고, tokio 쪽은 blocking pool에서 같은 쉼을 기다리게 바꿨습니다(4.2절). 1차 측정은 원인 기록으로 남기고 판정에는 3.3절 최종 측정을 씁니다.

### 3.3 공유 도우미 적용 뒤(최종 코드, 2026-12-21 23:11~2026-12-22 00:14)

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| final-normal4-1 | 1.86 4.49 7.69 | 1495 통과, 0 실패 | 162.41 | 162.63 | 463.69 + 28.76 = 492.45 | - |
| final-normal4-2 | 3.45 4.31 7.04 | 1495 통과, 0 실패 | 159.91 | 160.16 | 460.84 + 28.13 = 488.97 | - |
| final-normal4-3 | 3.25 4.17 6.50 | 1495 통과, 0 실패 | 162.81 | 163.06 | 466.19 + 28.51 = 494.7 | - |
| final-low16-1 | 3.11 3.93 5.99 | 1495 통과, 0 실패 | 360.75 | 361.79 | 1652.54 + 115.69 = 1768.23 | - |
| final-low16-2 | 5.85 10.04 8.82 | 1495 통과, 0 실패 | 353.68 | 354.71 | 1653.92 + 112.63 = 1766.55 | - |
| final-low16-3 | 6.22 11.60 10.45 | 1494 통과, 1 실패 | 354.63 | 355.65 | 1655.21 + 111.7 = 1766.91 | application::domains::editor::minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다 |
| final-ts30 | 3.16 6.56 9.77 | 30회 중 30 통과, 0 실패(회당 22개 검사) | 회당 31.29~31.94 | 952.13 | 1311.33 + 30.01 = 1341.34 | - |

### 3.4 같은 시간대의 맞비교(고치기 전과 같은 쉬지 않는 도우미 vs 최종 도우미)

3.1과 3.3 사이에 2시간 넘게 흘러 저우선순위 실행의 CPU 시간이 기계 상태에 따라 움직였으므로(3.5절), 같은 시간대에 도우미만 바꿔 다시 쟀습니다. "yield" 줄은 `idle`·`idle_async`의 몸통을 원래 줄(`std::thread::yield_now()`·`tokio::task::yield_now().await`)로 임시로 바꾼 빌드이고(검사 하네스만, 측정 뒤 최종 코드로 되돌림, `idle_step::tests`는 `--skip`), "instrumented-low16"은 최종 도우미에 8.2절 임시 집계만 더한 빌드입니다(`--nocapture`).

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| instrumented-low16 | 5.43 11.56 11.38 | 1494 통과, 1 실패 | 359.31 | 362.41 | 1646.12 + 114.96 = 1761.08 | `minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_heade…` |
| ab-yield-low16 | 6.10 12.11 12.21 | 1488 통과, 1 실패 | 356.41 | 359.54 | 1663.89 + 113.43 = 1777.32 | `minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_heade…` |
| ab-yield-normal4 | 7.07 12.44 12.71 | 1489 통과, 0 실패 | 158.82 | 159.06 | 479.5 + 28.07 = 507.57 | - |
| ab-idle-normal4 | 3.63 8.57 11.03 | 1489 통과, 0 실패 | 161.16 | 163.46 | 461.69 + 28.53 = 490.22 | - |

### 3.5 요약과 판정

| 측정 | 고치기 전 | 공유 도우미 적용 뒤(최종) | 같은 시간대 맞비교(쉬지 않음 → 최종) |
| --- | --- | --- | --- |
| 보통 4-thread, finished in 평균 | 164.83초 | 161.71초 | 158.82 → 161.16초 |
| 보통 4-thread, CPU 평균 | 522.75초 | 492.04초(-5.9%) | 507.57 → 490.22초(-3.4%) |
| 보통 4-thread, 실패 | 0 / 3회 | 0 / 3회 | 0 → 0 |
| 저우선순위 16-thread, finished in 평균 | 339.19초(끝난 2회) | 356.35초 | 356.41 → 359.31초 |
| 저우선순위 16-thread, CPU 평균 | 1465.17초(끝난 2회) | 1767.23초 | 1777.32 → 1761.08초 |
| 저우선순위 16-thread, 실패 | 1건 + 끝나지 않은 검사 1개 / 3회 | 1건(minimap) / 3회 | 1(minimap) → 1(minimap) |
| 내장 TS 30회(4-thread), 실패 | 0 / 30 | 0 / 30 | - |
| 내장 TS 30회, real·CPU | 959.57초 · 1559.6초 | 952.13초 · 1341.34초(-14.0%) | - |

- 보통 우선순위(게이트 조건): 실패 0을 유지하고 CPU가 줄었습니다. 같은 시간대 맞비교로는 -3.4%, 시간대가 다른 3회 평균으로는 -5.9%입니다. 실행 시간은 차이가 측정 흔들림 안입니다(158.82 → 161.16초, 고치기 전 3회의 폭 162.8~168.6초).
- 내장 TS 검사 30회: 실패 0, CPU -14.0%. 이 검사들은 `inlay_hints_tests::wait`(바꾼 도우미)로 엔진 응답을 기다리는 시간이 길어 효과가 가장 큽니다. 회당 시간은 같습니다(엔진 차례 잠금으로 한 번에 하나씩 돌아 엔진 일이 시간을 정함).
- 저우선순위 16-thread: 최종 3회의 CPU(약 1767초)와 시간(354~361초)이 고치기 전 3.1절(1448·1483초, 329·350초)보다 크지만, 같은 시간대에 쉬지 않는 도우미로 돌린 맞비교(23:46)도 1777.32초·356.41초로 같은 수준이어서 이 차이는 도우미가 아니라 측정 시간대의 기계 상태입니다. 맞비교에서 도우미가 저우선순위 CPU를 줄이지 못한 이유는 8.2절 집계입니다: 이번 묶음이 바꾼 공유 도우미는 앱 lib 전체에서 쉼을 1877번, 모두 합쳐 25.7초만 만들었습니다(도우미가 부른 쉼이 3736번뿐이라, 이 도우미들을 지나는 대기는 대부분 몇 프레임 안에 조건을 만족한 것으로 보입니다). 바쁜 반복의 대부분은 아직 바꾸지 않은 파일 안의 반복(2/2 묶음)과 실제 일입니다.
- 실패: 최종 코드에서 저우선순위 실패는 minimap 1건뿐이고, 이것은 `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 4.1절(d4-overload-minimap, 과부하에서 TextMate 줄당 시간 제한에 걸린 줄 다음 줄이 주석으로 분류됨)과 같은 메시지(`left: ["X\";", "Bar"] right: ["Foo", "Bar"]`)의 알려진 과부하 흔들림입니다. 실패한 단언 앞의 대기는 이 검사 자신의 `settle`(쉬지 않음, 바꾸지 않음)이고 바꾼 `inlay_hints_tests::wait`는 fixture 준비에서만 지나며, 쉬지 않는 도우미 맞비교에서도 같이 실패했습니다. 단독 재실행 통과(1.59초).

### 3.6 CI에서 실패한 네 검사

CI run 49806129843·49814905849·49820915145에서 실패한 네 검사는 저우선순위 16-thread 전체 실행 9회(고치기 전 3, 1차 3, 최종 3)와 맞비교 2회에서 한 번도 실패하지 않았습니다(각 실행의 실패 목록에 없음. before-low16-2는 네 검사 모두 60초 안에 끝났고 실패로 찍히지 않음).

- `application::domains::editor::typescript_tests::실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다`
- `application::domains::editor::typescript_tests::실제_app_ts_빠른수정은_syntax_marker의_수정을_적용하고_inlay_hint와_readonly_large_조건을_따른다`
- `application::context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다`
- `application::explorer_search_tests::실제_app_터미널에서_열기는_그_폴더를_cwd로_한_고정_터미널_탭을_열고_폴더에서_찾기_요청은_기본_제외_폴더_안만_검색한다`(`auxiliary_window_tests::step_until` 사용, 이번에 바꾼 도우미)

로컬 18코어에서는 CI의 3코어 과부하를 재현하지 못했으므로, 이 결과로 CI 실패가 고쳐졌다고 판정하지 않습니다. 3코어에서 다른 검사의 대기 반복이 셸 시작을 굶기는지는 2/2 묶음(w21-ci-failures)에서 봅니다.

## 4. 깨움 신호 조사와 고른 구조(w21-idle-helper)

### 4.1 앱이 응답을 UI로 넘길 때 쓰는 신호(코드로 확인)

- 검사의 `egui::Context`와 앱의 `egui::Context`는 같습니다. 검사 fixture는 `egui::Context::default()`를 만들어 `eframe::CreationContext::_new_kittest(context.clone())`로 `NativeApplication`을 만듭니다. 앱은 그 `egui_ctx`를 복제해 다시 그리기 요청 함수 `repaint: Arc<dyn Fn() + Send + Sync>`(`request_repaint()`)를 만들고 host·작업에 넘깁니다(`application.rs` 253-256).
- 응답 경로가 쓰는 신호: 모든 `AppEvent`는 `PaintSink::publish`가 inbox에 적은 뒤 `context.request_repaint()`를 부릅니다(`application.rs` 62-71). 내장 TS 엔진 작업 스레드는 결과를 보낸 뒤 `repaint.request_repaint()`(`editor-typescript.rs` 795, 824), 늦춘 작업은 `request_repaint_after(ready_at - now)`(같은 파일 346)를 씁니다. 구문 토큰 작업자도 `repaint`를 받아 씁니다(`editor-syntax.rs` 358-364). 검사의 LSP mock 연결도 `context.clone()`의 `request_repaint`를 넘깁니다(`application-inlay-hints-tests.rs` 518-523). 앱 src(검사 파일 제외)에서 `request_repaint`는 45개 파일에 있습니다(`rg -l request_repaint native/taide-native-app/src --glob '!*tests*'`).
- egui의 깨움 수단: `Context::set_request_repaint_callback`(`native/vendor/egui-input/src/context.rs` 2199-2205)은 `request_repaint_after`가 그 viewport의 지금 `repaint_delay`보다 짧은 지연을 받을 때마다 `RequestRepaintInfo { delay, .. }`로 불립니다(161-171). 즉시 요청(`outstanding`)이 남은 채 pass가 시작할 때도 지연 0으로 불립니다(112-125, 요청 하나가 프레임 둘을 부르는 egui 규칙, 새 Context는 `outstanding: 1`로 시작 352-362). 지연은 예측 프레임 시간만큼 줄어 전달됩니다(151-154, 기본 1/60초). 이 callback은 제품에서 eframe 통합만 설정하고(`native/vendor/eframe/src/native/wgpu_integration.rs` 291, `glow_integration.rs` 303, `web/app_runner.rs` 146), `_new_kittest`(`epi.rs` 120)와 앱·검사는 설정하지 않습니다(`rg -n set_request_repaint_callback`).
- `FullOutput`의 `viewport_output[..].repaint_delay`로 (나)를 읽을 수도 있지만, 대기 반복 가운데는 출력을 버리거나(`paint(...)` 결과 미사용) `logic`만 도는 것이 있습니다. callback은 pass 안의 요청도 같은 지연으로 알리므로 출력 없이 (가)와 (나)를 함께 받습니다.

### 4.2 고른 구조

메인 채택 결정 1~3을 그대로 따랐고, 결정 2의 선택지 가운데 기존 수단인 egui callback으로 (가)·(나)를 받고 (다)는 상수 상한으로 둡니다. 제품 코드는 바꾸지 않았습니다(callback은 검사가 가진 `egui::Context`에 검사 쪽에서 설치할 수 있어 제품 연결점이 필요 없음).

- 위치: `native/taide-native-app/tests/support/idle-step.rs`, 단위 검사 `tests/support/idle-step-tests.rs`. `src/lib.rs`에 `#[cfg(test)] #[path = "../tests/support/idle-step.rs"] mod idle_step;`(같은 폴더의 `lsp-mock.rs`와 같은 방식, 모듈 목록 정렬 위치 `ide_tools` 다음, seams 1.4절 공용 파일 규칙).
- 도우미는 둘입니다: 동기 반복용 `crate::idle_step::idle(context)`, tokio 반복용 `crate::idle_step::idle_async(context).await`. 상한은 `IDLE_STEP_LIMIT = 10 ms` 한 상수입니다.
- 첫 호출 때 그 `Context`의 egui 임시 데이터(`Id` `"taide-test-idle-step"`)에 신호 상태 `Arc<RepaintSignal>`를 두고 `set_request_repaint_callback`을 설치합니다. callback은 "가장 이른 다시 그리기 시각"(`now + info.delay`)을 앞당길 때만 기록하고 `Condvar`로 쉬는 쪽을 깨웁니다. callback은 egui의 context 잠금 안에서 불리므로 `Context`를 건드리지 않고 자기 상태만 씁니다.
- 쉬는 구간: `min(가장 이른 요청 시각, 지금 + IDLE_STEP_LIMIT)`까지. 그 사이 더 이른 요청이 오면 그 시각에서 끝납니다. 돌아올 때 기록을 비웁니다(다음 프레임이 그 요청을 소비하고, 계속 필요하면 그 pass가 다시 요청함. eframe도 pass가 지나간 요청은 버림). 쉴 구간이 없으면(이미 요청이 있었거나 시각이 지남) 원래 줄과 같이 `std::thread::yield_now()`·`tokio::task::yield_now()`만 하고 돌아옵니다. 따라서 앱이 매 프레임 즉시 다시 그리기를 요청하는 동안(애니메이션, spinner)은 지금처럼 쉬지 않고 돌고, eframe이 실제로 그리는 빈도와 같습니다.
- 시간 조각(`IDLE_STEP_SLICE = 100 µs`): `Condvar::wait_timeout`을 남은 시간 전체로 한 번 부르지 않고 100 µs 조각으로 나눠 기다립니다. macOS가 잠든 스레드의 타이머에 여유(slack)를 붙여 실제 쉼이 상한을 크게 넘기 때문입니다(8.1절 실측: 보통 우선순위에서 10 ms 요청이 15 ms, `taskpolicy -b` 저우선순위에서 175~210 ms). 조각으로 기다리면 실제 쉼이 보통 우선순위 10.0 ms, 저우선순위 13~16 ms로 상한 근처에 머뭅니다. 깨움 신호(`notify_all`)는 조각과 무관하게 바로 깨웁니다. 조각마다 깨는 비용은 쉬는 동안 코어의 약 3%입니다(8.1절).
- tokio 도우미는 같은 쉼을 `tokio::task::spawn_blocking`으로 blocking pool에서 기다리고 그 결과를 await합니다. 그동안 같은 runtime의 다른 task는 돌고, 쉼이 끝나면 JoinHandle의 waker가 기다리던 쪽을 바로 깨웁니다. tokio 타이머(1 ms 단위, 같은 OS 타이머 여유를 받음)로는 저우선순위에서 상한을 지킬 수 없어 이렇게 했습니다. 첫 구현(`tokio::sync::Notify` + `tokio::time::timeout`)은 이 이유로 바꿨습니다(3.2절).
- 첫 호출은 설치 전에 온 요청을 알 수 없으므로 쉬지 않습니다(한 프레임만 지금과 같음).
- 깨움 신호를 놓쳐도 상한 안에 돌아와 프레임을 계속 돌리므로, 대기 조건·제한 시간·단언의 뜻은 그대로입니다.
- 한계(기록): egui는 callback을 "그 viewport의 지금 `repaint_delay`보다 짧은 요청"에만 부릅니다. pass 사이에는 마지막 pass의 값이 남으므로, pass 없이 `logic`만 도는 반복(`json_tests::new_untitled`)에서는 즉시 요청이 한 번 온 뒤 다음 pass까지 다른 스레드의 요청이 callback을 부르지 않습니다. 그동안은 (다) 상한마다 돌아옵니다. 프레임을 돌리는 반복은 pass마다 값이 다시 정해져 이 한계가 없습니다.

## 5. 공유 도우미 적용(w21-apply-shared-helpers)

대기 조건·제한 시간·단언·실패 메시지는 그대로 두고 반복 안의 쉬는 줄만 바꿨습니다(줄 번호는 바꾼 뒤도 같음).

| 파일:행 | 함수(공개) | 쓰는 곳 | 바꾸기 전 → 뒤 |
| --- | --- | --- | --- |
| `application-inlay-hints-tests.rs`:77 | `wait`(`pub(super)`, `settle_startup_observations`·`quiesce_file_observations`도 이것을 부름) | 같은 파일 15곳, import 하는 다른 파일 28개 | `tokio::task::yield_now().await` → `crate::idle_step::idle_async(context).await` |
| `application-auxiliary-window-tests.rs`:123 | `step_until`(`pub(super)`) | 같은 파일 44곳, 다른 파일 6개 | `std::thread::yield_now()` → `crate::idle_step::idle(context)` |
| `application-auxiliary-window-tests.rs`:519, 536 | `choose_tab_menu`(`pub(super)`) | 같은 파일 10곳, 다른 파일 1개 | 같음 |
| `application-git-base-tests.rs`:150 | `until`(`pub(super)`) | 같은 파일 22곳, 다른 파일 9개 | 같음 |
| `application-preview-tests.rs`:170 | `wait`(`pub(super)`) | 같은 파일 22곳, 다른 파일 2개 | 같음 |
| `application-notifications-tests.rs`:113 | `frame_until`(`pub(super)`) | 같은 파일 6곳, 다른 파일 4개 | 같음 |
| `application-json-tests.rs`:777 | `new_untitled`(`pub(super)`, logic만 도는 반복) | 같은 파일 2곳, 다른 파일 2개 | `tokio::task::yield_now().await` → `crate::idle_step::idle_async(context).await` |
| `application-settings-sections-tests.rs`:243 | `Scene::until`(`until_diagnosed`, `pub(super)`) | settings 검사 파일 여러 개 | `std::thread::sleep(POLL)`(고정 5 ms) → `crate::idle_step::idle(&self.context)` |

"쓰는 곳" 수는 2절 script의 어림 값입니다. `POLL`은 같은 파일 `focus_editor_end`(991행)가 계속 써서 남았습니다.

## 6. 바꾸지 않은 반복과 이유(이번 묶음)

- 정해진 횟수만큼 프레임을 돌리는 공유 도우미(결정 4): `application-git-base-tests.rs` `settle`(`SETTLE_FRAMES`), `application-search-panel-tests.rs` `settle_pointer`(`TOOLTIP_CLOSE_FRAMES`, `yield_now` 없음). 프레임 수가 뜻이므로 바꾸지 않았습니다.
- 이미 쉬는 공유 도우미: `application-settings-sections-tests.rs` `focus_editor_end`(`sleep(POLL)`). 지시의 공유 도우미 목록에 없고 이미 코어를 쥐지 않아 바꾸지 않았습니다. 같은 모양(`sleep(POLL)`)이 `unicode-links`·`settings-plugins`·`settings-consumers`·`colors`·`perf-local`·`single-instance` 검사에도 있습니다(2/2 묶음에서 함께 판단).
- 공유되지 않는(파일 안에서만 쓰는) 대기 반복 전부와 검사 본문 안의 반복: 2/2 묶음 범위입니다. 남은 수는 10절.

### 6.1 쉬는 구간이 바꾼 도우미의 뜻을 바꾸는지(결정 4)

- 바꾼 9곳은 모두 "조건이 참이 될 때까지, 제한 시간 안에서" 프레임(또는 logic)을 돌리는 반복이고, 프레임 수를 세거나 실제 시계의 흐름을 단언하지 않습니다.
- egui 시간: `Scene` 밖의 검사는 `RawInput.time`을 주지 않아 egui 시간이 프레임마다 예측 프레임 시간(1/60초)만큼 늘고 실제 시계와 무관합니다(`native/vendor/egui-input/src/input_state/mod.rs` 374). 쉬는 구간은 프레임 사이의 실제 시간만 늘리고 프레임마다의 egui 시간은 바꾸지 않습니다. `Scene`은 `time: Some(started.elapsed())`로 실제 시계를 넣으므로 애니메이션은 지금도 실제 시간으로 끝나고, 5 ms 고정 sleep이 최대 10 ms 쉼으로 바뀌었을 뿐입니다.
- 남는 위험: 다시 그리기 요청 없이 egui 시간(프레임 수)이 흘러야 참이 되는 조건이면 프레임마다 최대 10 ms가 더해집니다. 10초 제한 안에 그런 조건이 필요로 하는 프레임 수는 지금 검사에서 수십 이하라(툴팁 지연 등은 egui가 `request_repaint_after`를 걸어 그 시각에 깨움) 실측(3절)에서 이 모양의 실패는 없었습니다.

## 7. 실패 → 통과 기록(도우미 단위 검사 `idle_step::tests`, 6개)

검사(`tests/support/idle-step-tests.rs`). 실제 시간은 하한과 넉넉한 상한(10초)으로만 단언합니다. 상한보다 먼저 깨는 것은 상한을 30초로 준 내부 함수(`idle_within`·`idle_async_within`)로 재서 10초 안에 돌아오는지로 가립니다.

| 검사 | 보는 것 |
| --- | --- |
| `다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다` | (다): 요청 없음 → `IDLE_STEP_LIMIT` 이상 쉬고 10초 안에 돌아옴 |
| `다른_스레드의_다시_그리기_요청은_쉬는_대기를_상한보다_먼저_깨운다` | (가): 상한 30초, 200 ms 뒤 다른 스레드의 `request_repaint()` → 200 ms 이상, 10초 안 |
| `마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다` | (나): 상한 30초, pass 안에서 `request_repaint_after(300 ms)` → 300 ms − 예측 프레임 시간 이상, 10초 안 |
| `이미_요청된_다시_그리기가_있으면_쉬지_않고_돌아온다` | 즉시 요청이 남아 있으면 쉬지 않음(상한 30초인데 10초 안) |
| `tokio_대기도_다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다` | tokio 도우미의 (다) |
| `tokio_대기도_다른_스레드의_다시_그리기_요청에_상한보다_먼저_깨어난다` | tokio 도우미의 (가) |

1. 도우미 몸통을 원래 줄(`yield_now`)만 하는 형태로 두고 실행: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> -- idle_step::tests --test-threads=2` → `1 passed; 5 failed`.

```
thread 'idle_step::tests::tokio_대기도_다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다' (29174113) panicked at src/../tests/support/idle-step-tests.rs:28:5:
rested=92.25µs, at_least=10ms
thread 'idle_step::tests::tokio_대기도_다른_스레드의_다시_그리기_요청에_상한보다_먼저_깨어난다' (29174112) panicked at src/../tests/support/idle-step-tests.rs:28:5:
rested=233.708µs, at_least=200ms
thread 'idle_step::tests::다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다' (29174125) panicked at src/../tests/support/idle-step-tests.rs:28:5:
rested=416ns, at_least=10ms
thread 'idle_step::tests::마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다' (29174126) panicked at src/../tests/support/idle-step-tests.rs:28:5:
rested=35.25µs, at_least=283.333332ms
thread 'idle_step::tests::다른_스레드의_다시_그리기_요청은_쉬는_대기를_상한보다_먼저_깨운다' (29174123) panicked at src/../tests/support/idle-step-tests.rs:28:5:
rested=14.584µs, at_least=200ms
    idle_step::tests::tokio_대기도_다른_스레드의_다시_그리기_요청에_상한보다_먼저_깨어난다
    idle_step::tests::tokio_대기도_다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다
    idle_step::tests::다른_스레드의_다시_그리기_요청은_쉬는_대기를_상한보다_먼저_깨운다
    idle_step::tests::다시_그리기_요청이_없으면_상한만큼_쉬고_돌아온다
    idle_step::tests::마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다
test result: FAILED. 1 passed; 5 failed; 0 ignored; 0 measured; 1489 filtered out; finished in 0.24s
error: test failed, to rerun pass `--lib`
```

2. 구현(1차) 뒤 같은 명령 → `5 passed; 1 failed`: `마지막_프레임이_…`가 `rested=24.667µs, at_least=283.333332ms`. 새 Context는 `outstanding: 1`로 시작하고 egui가 첫 pass들에서 즉시 다시 그리기를 요청해, 검사가 지연을 요청한 pass의 시작에 지연 0 요청이 남아 있었습니다(그대로면 (나)를 시험하지 못함). 검사에 `settled()`(즉시 요청이 없어질 때까지 빈 pass를 최대 8번 돌리고 `!has_requested_repaint()`를 단언)를 넣었습니다. 단언은 바꾸지 않았습니다. → `6 passed`.
3. 최종 구조(4.2절, 조각 대기와 blocking pool) 뒤 같은 명령 → `test result: ok. 6 passed; 0 failed`(0.50초). 앱 lib 전체 실행 9회(3.3·3.4절)에서도 매번 통과했습니다.

## 8. 임시 실측(코드에서 지움)

### 8.1 쉼의 실제 길이(임시 검사 `temp_idle_measure`, 각 100~200회)

`cargo test … -- idle_step::tests::temp_idle_measure --nocapture --test-threads=1`를 보통 우선순위와 `taskpolicy -b`로 실행. 값은 µs(p50/p90/max).

| 요청한 쉼 | 1차(한 번에 기다림), 보통 | 1차, `taskpolicy -b` | 최종(100 µs 조각), 보통 | 최종, `taskpolicy -b` |
| --- | --- | --- | --- | --- |
| 100 µs | 156 / 160 / 237 | 4654 / 6481 / 6494 | 156 / 159 / 251 | 6466 / 6488 / 6500 |
| 1 ms | 1515 / 1524 / 1534 | 46455 / 64940 / 64980 | 1040 / 1045 / 1054 | 6496 / 6505 / 6918 |
| 5 ms | 7511 / 7517 / 7524 | 176798 / 204164 / 205029 | 5036 / 5046 / 5053 | 6497 / 10120 / 11181 |
| 10 ms(`IDLE_STEP_LIMIT`) | 15012 / 15023 / 15039 | 178424 / 208403 / 210043 | 10021 / 10048 / 10053 | 12982 / 14469 / 16205 |
| `std::thread::sleep(5 ms)`(비교) | 7510 / 7519 / 7525 | 170314 / 204660 / 205022 | (같음) | (같음) |

- OS 타이머 여유는 보통 우선순위에서 요청의 약 50%, 저우선순위에서 약 46배(최대 약 200 ms)입니다. 지금 `sleep(POLL)`로 쉬는 기존 검사(`Scene::until`이 바뀌기 전, `focus_editor_end` 등)도 `taskpolicy -b`에서는 5 ms가 약 170 ms가 됩니다.
- 조각 대기의 비용: 깨움 없이 `idle`을 300번(3.0초) 쉬는 임시 검사의 `/usr/bin/time -l`이 user 0.12 + sys 0.17초, 같은 빌드에서 0.01초짜리 단위 검사 하나만 돌린 실행이 0.11 + 0.09초라 쉬는 3초 동안 약 0.09초(코어의 약 3%)였습니다.

### 8.2 공유 도우미의 쉼 집계(임시 계측, 저우선순위 16-thread 전체 1회 = 3.4절 instrumented-low16)

`RepaintSignal`에 호출·쉼·조각·쉰 시간을 세고 `Drop`에서 찍는 임시 코드를 넣어 `--nocapture`로 1회 실행했습니다(Context가 해제된 검사만 집계, 347개).

| 도우미 호출(설치 첫 호출 제외) | 쉰 호출 | 조각 깨움 | 쉰 시간 합계 | tokio 도우미 호출 |
| ---: | ---: | ---: | ---: | ---: |
| 3736 | 1877 | 4532 | 25.7초 | 2353 |

- 한 검사의 최대는 호출 266·쉼 205·2.8초였습니다. 즉 바꾼 공유 도우미 안에서 쉬지 않고 돌던 시간 자체가 전체 실행에 비해 작습니다. 큰 CPU 절감은 2/2 묶음(파일 안 대기 반복 171곳)에 남아 있습니다.
- 임시 코드(`temp_idle_measure`, `temp_stats`, `temp_wakeups`, `eprintln!`)는 측정 뒤 지웠고 최종 도우미는 측정한 판과 같습니다(`rg -n 'TEMP_IDLE|temp_idle|temp_stats|temp_wakeups' native` 0건, 종료 코드 1).

## 9. 정적 검사와 임시 출력

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <target>` | 종료 0, 경고 없음 |
| 같은 명령 `--features inspection` | 종료 0 |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <target> -- -D warnings` | 종료 0 |
| 같은 명령 `--features inspection` | 종료 0 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0 |
| `rg -n 'TEMP_IDLE\|temp_idle\|temp_stats\|temp_wakeups' native` | 0건 |

- 앱 lib 전체 4-thread 보통 우선순위: 최종 코드 3회 모두 `1495 passed; 0 failed`(3.3절), 맞비교 1회 `1489 passed; 0 failed`(`idle_step::tests` skip).
- UI crate·`taide-model`은 바꾸지 않아 UI 검사와 remote-web wasm check는 해당 없음. 사용자 문구를 더하지 않아 `string_audit`은 해당 없음(앱 lib 전체 실행에 포함되어 통과).
- 측정 로그는 저장소 밖(셸 도구의 task 출력 파일과 `targets/fix-desktop-21/test-repeat-last.log`)에만 있고 저장소에 남긴 임시 파일은 없습니다(`git status --short`는 12절 파일만).

## 10. 원본과 다르게 둔 점·사용자 실기 항목

- 검사 하네스만 바꿨고 원본 TS 동작과 제품 코드는 바뀌지 않았습니다. 기능표는 고치지 않았습니다.
- 사용자 실기 항목: 없음.
- 영역 문서(`20-gates-31-33.md`, `04-rules-and-conventions.md`, `03-architecture.md`)에 이번 변경으로 사실과 달라진 절이 없어 갱신하지 않았습니다.

## 11. 테스트 부채와 남은 것

- 2/2 묶음(남은 대기 반복): `rg -c 'yield_now\(\)' native/taide-native-app/src native/taide-native-app/tests` → 70개 파일 175곳. 이 가운데 4곳은 도우미 자신(`tests/support/idle-step.rs`의 쉬지 않을 때 줄)이므로 남은 대기 반복은 171곳입니다(고치기 전 179 − 이번 8). 도우미를 부르는 곳은 `rg -c 'idle_step::idle'` 9곳(`Scene::until`의 `sleep(POLL)` 1곳 포함). `fix-desktop-19`는 이미 기준(`047344cc`)에 들어 있어 병합 뒤 따로 남는 파일은 없습니다.
- 끝나지 않은 검사(before-low16-2): 고치기 전 코드의 저우선순위 16-thread 1회에서 검사 1개가 33분 넘게 멈춰 있었습니다(3.1절). 이름은 60초 경고 17개 가운데 하나까지만 좁혔습니다. 재현 조건: 저우선순위 16-thread 전체. 생략 이유: 이번 묶음 범위(도우미) 밖이고 이후 실행 8회(최종 포함)에서는 다시 보이지 않음. 남은 위험: 게이트·CI가 영원히 멈출 수 있음(CI는 job 제한 시간으로 끊김). 실행이 필요해지는 때: 다시 보이면 libtest `--format pretty`로 끝난 검사 목록을 남겨 이름을 가립니다.
- `logic`만 도는 반복의 한계(4.2절): 즉시 요청 뒤 다음 pass까지는 상한(10 ms)마다 돌아옵니다. 2/2 묶음의 logic 반복(5곳)에 같은 도우미를 쓰면 응답 하나당 최대 10 ms 늦을 수 있습니다.
- 통합 검사(`tests/*.rs`)가 `#[path = "support/idle-step.rs"]`로 이 도우미를 쓰면 `mod tests`(단위 검사 6개)가 그 검사 실행 파일마다 함께 돕니다. 2/2 묶음에서 통합 검사의 상태만 보는 반복(`egui::Context`가 없음)에 무엇을 쓸지와 함께 정합니다.
- 저우선순위 측정 방법: `taskpolicy -b`는 CPU 경쟁만이 아니라 타이머 여유(8.1절, 약 46배)도 바꿔 "쉬는" 검사에 불리합니다. CI는 보통 우선순위라 이 효과가 없습니다. 이후 과부하 재현에 쓸 때 이 차이를 감안해야 합니다.
- minimap 과부하 흔들림(d4-overload-minimap)은 기존 결정 대기 항목 그대로입니다.

## 12. 바꾼 파일

- 새 파일: `native/taide-native-app/tests/support/idle-step.rs`(도우미), `native/taide-native-app/tests/support/idle-step-tests.rs`(단위 검사)
- `native/taide-native-app/src/lib.rs`: `#[cfg(test)] #[path = "../tests/support/idle-step.rs"] mod idle_step;` 3줄
- 검사 파일 7개의 쉬는 줄 9곳(5절 표): `application-inlay-hints-tests.rs`, `application-auxiliary-window-tests.rs`(3), `application-git-base-tests.rs`, `application-preview-tests.rs`, `application-notifications-tests.rs`, `application-json-tests.rs`, `application-settings-sections-tests.rs`
- 문서: 이 QA 문서. `docs/utils/2026-12-17-native-idle-step-inventory.mjs`는 정지 전 작업자가 만든 것을 그대로 썼습니다(저장소 루트를 `import.meta.dirname` 기준으로 계산).
- 제품 코드, Cargo.toml·Cargo.lock, 게이트 script, CI yml, 대기 제한 시간, test-threads, 단언: 바꾸지 않음.
