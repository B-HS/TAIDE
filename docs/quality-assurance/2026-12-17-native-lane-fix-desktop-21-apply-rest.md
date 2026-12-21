# fix-desktop-21 lane 2/2 (apply-rest): 남은 대기 반복에 쉬는 도우미 적용과 최종 측정

- 날짜: 2026-12-17 묶음(작업 2026-12-22)
- worktree: `TAIDE-lanes/fix-desktop-21`(브랜치 `lane/fix-desktop-21`), cargo target `TAIDE-lanes/targets/fix-desktop-21`. 시작 때 HEAD 는 `047344cc`(`fix-desktop-19` 병합 `1f8777ad` 포함)이고, 미커밋 변경은 1/2 묶음 작업자의 것(검사 파일 7개·`src/lib.rs`·`tests/support/idle-step*.rs`·1/2 QA·inventory script)이어서 그대로 두고 이어서 작업했습니다.
- 대상 ID: w21-apply-rest, w21-measure-after, w21-ci-failures
- 앞 묶음: `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-idle-step.md`(대기 반복 목록 2절, 고치기 전 측정 3.1절, 도우미 구조 4절). 이 문서의 "고치기 전"은 그 3.1절, "1/2 뒤"는 3.3절 값입니다.
- 제품 코드는 바꾸지 않았습니다. 기능표 행 대상이 아니어서 기능표는 고치지 않았습니다. Cargo.toml·Cargo.lock·게이트 script·CI yml·대기 제한 시간·test-threads·단언은 바꾸지 않았습니다(아래 5.2 의 탐색기 검사는 검사 결함이라 판정 함수 한 줄과 단언을 더했고 기존 단언은 그대로입니다).

## 1. 판정 표

| ID | 판정 | 바꾼 파일 | 검사 |
| --- | --- | --- | --- |
| w21-apply-rest | fixed | `tests/support/idle-step.rs`(egui context 가 없는 대기도 받도록 인자를 `impl Into<Option<&egui::Context>>`로), `tests/support/idle-step-tests.rs`(단위 검사 2개 추가), 검사 파일 66개의 쉬는 줄 165곳(3.2절), 통합 검사 6개 파일의 `#[path = "support/idle-step.rs"] mod idle_step;` 두 줄 | `idle_step::tests` 8개(3.1절 실패 → 통과), 앱 lib 전체 4-thread 3회 `1497 passed; 0 failed`, 통합 검사 63개 실행 파일 `310 passed; 0 failed` |
| w21-measure-after | fixed | 이 문서 4절 | 4절 표(보통 4-thread 3회, 저우선순위 16-thread 3회, 내장 TS 30회, 같은 시간대 맞비교, 계측 1회) |
| w21-ci-failures | partial | `src/application-explorer-search-tests.rs`(판정 함수 `active_terminal_cwd`의 조건 1줄, 결정적 재현 단계와 도우미 `terminal_session_attached`) | 5절. 탐색기 검사는 결함을 결정적으로 재현(2회 모두 같은 단언 실패)한 뒤 고쳐 통과. 내장 TS 2개는 모든 실행에서 통과. context menu 검사는 재현하지 못해 고치지 않음(남은 것) |

- w21-apply-rest 의 fixed 는 지시 목록의 `yield_now` 대기 반복 173곳(고치기 전 179곳 가운데 뜻이 달라 남긴 6곳을 뺀 것)과 1/2 묶음이 함께 바꾼 `Scene::until`의 `sleep(POLL)` 1곳, 합쳐 도우미 호출 174곳을 모두 바꿨다는 뜻입니다. 바쁜 대기가 모두 정리됐다는 뜻은 아닙니다: 쉬는 줄이 전혀 없이 프레임만 도는 대기 반복 11곳(3.5절)은 바꾸지 않고 남았습니다(10절 리뷰 반영에서 목록 보탬).

## 2. 원본 근거와 지킨 결정

- 검사 하네스만 바꾸므로 원본 TS 화면·동작과 무관합니다. 메인 채택 결정 1~5(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 12절, lane 지시)를 그대로 따랐습니다.
- 결정 2(깨움 신호): 1/2 묶음과 같이 검사 쪽에서 `egui::Context::set_request_repaint_callback`으로 (가)·(나)를 받고 (다)는 `IDLE_STEP_LIMIT = 10 ms` 상한입니다. egui context 가 없는 대기(채널·task 수·bridge 응답만 보는 반복 32곳, 아래 3.1)는 받을 신호가 없으므로 결정 2의 "(다)만" 경우로 상한까지 쉽니다(100 µs 조각 대기, 1/2 묶음 4.2절과 같은 구현).
- 결정 3: 도우미는 `tests/support/idle-step.rs` 한 곳의 동기용 `idle`, tokio 용 `idle_async` 둘뿐입니다. 각 반복은 쉬는 줄 하나만 `crate::idle_step::idle(…)`·`crate::idle_step::idle_async(…).await`로 바꿨고 대기 조건·제한 시간·단언·실패 메시지는 그대로입니다(`git diff`의 검사 파일 변경은 그 줄과 통합 검사의 mod 선언뿐, 탐색기 검사 5.2절 제외).
- 결정 4: 3.3절에서 하나씩 판정했습니다.

## 3. 구현(w21-apply-rest)

### 3.1 도우미 확장과 실패 → 통과

남은 반복 가운데 32곳은 쓸 수 있는 egui context 가 없습니다(`tasks.tracked_count()`, `bridge.poll()`, oneshot `is_closed()` 등을 보는 반복과 통합 검사). 도우미 인자를 `impl Into<Option<&'a egui::Context>>`로 넓혀 `&egui::Context`를 넘기던 기존 9곳은 그대로 두고, context 가 없는 곳은 `None`을 넘깁니다. `None`이면 그 호출만의 신호 상태(`Arc<RepaintSignal>::default()`)로 상한까지 쉽니다.

1. 인자만 넓히고 `None`은 쉬지 않게(원래 줄과 같이 양보만) 둔 채 단위 검사 2개를 더해 실행: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> -- idle_step::tests --test-threads=2` → `test result: FAILED. 6 passed; 2 failed`.

```
thread 'idle_step::tests::egui_context가_없는_대기도_상한만큼_쉬고_돌아온다' (30654164) panicked at src/../tests/support/idle-step-tests.rs:42:5:
rested=2.573208ms, at_least=10ms
thread 'idle_step::tests::tokio_대기도_egui_context가_없으면_상한만큼_쉬고_돌아온다' (30654165) panicked at src/../tests/support/idle-step-tests.rs:42:5:
rested=75.833µs, at_least=10ms
```

2. `signal`을 `context.map_or_else(|| Some(Arc::default()), installed)`로 고친 뒤 같은 명령 → `test result: ok. 8 passed; 0 failed`(0.51초). 최종 측정 9회와 맞비교·계측 실행에서도 매번 통과(맞비교는 `--skip idle_step::tests`).

- 통합 검사(`tests/*.rs`)는 lib 의 `#[cfg(test)]` 모듈을 볼 수 없어 `lsp-mock.rs`와 같이 `#[path = "support/idle-step.rs"] mod idle_step;`로 넣었습니다(`lsp-recovery.rs`, `preview-web-http.rs`, `preview-web-lazy-host.rs`, `preview-web-media.rs`, `preview-web-refresh.rs`, `preview-web-served.rs`). 그 실행 파일마다 `idle_step::tests` 8개가 함께 돕니다(1/2 묶음 11절에서 미뤘던 판단). 이렇게 둔 이유: 통합 검사는 `idle_async`만 쓰므로 단위 검사 모듈이 빠지면 `idle`이 dead code 경고가 되고, 경고를 끄는 `#[allow]`는 금지이며 도우미를 두 곳으로 나누는 것도 결정 3에 어긋납니다. 비용은 실행 파일당 약 0.5초(병렬)입니다.

### 3.2 적용한 곳(파일별, 줄 번호는 바꾼 뒤와 같음)

넘긴 값: 반복이 프레임을 돌리는 그 context(`context`, `&context`, `&fixture.context`, `&self.context`, `&scene.context`, `&window.context`), 없으면 `None`. 종류는 1/2 묶음 inventory script 의 어림 분류입니다.

| 파일 | 행 | 종류(바꾼 곳) | 넘긴 값 |
| --- | --- | --- | --- |
| `src/agent-hooks-tests.rs` | 203 | 상태만 보는 반복·tokio 1 | `None` |
| `src/app-menu-tests.rs` | 83, 389, 427, 451 | 상태만 보는 반복·tokio 4 | `self.context`, `&context` |
| `src/application-ai-completion-tests.rs` | 103, 278, 293, 443, 610, 739, 834, 955, 1161 | 프레임 동기 반복·std 9 | `context` |
| `src/application-ai-edit-tests.rs` | 144, 247, 463, 640, 742, 888, 919, 1016, 1034, 1074 | 프레임 동기 반복·std 9, 상태만 보는 반복·std 1 | `context` |
| `src/application-app-menu-tests.rs` | 76 | 프레임 동기 반복·std 1 | `context` |
| `src/application-auxiliary-window-tests.rs` | 1224, 1872, 2114, 2169, 2357, 2588 | 프레임 동기 반복·std 6 | `&context`, `&window.context`, `context` |
| `src/application-code-actions-tests.rs` | 73 | logic만 도는 반복·tokio 1 | `context` |
| `src/application-commands-tests.rs` | 101, 376, 1252 | 프레임 동기 반복·std 3 | `context` |
| `src/application-editor-auto-save-tests.rs` | 100 | 프레임 동기 반복·std 1 | `context` |
| `src/application-editor-boundary-tests.rs` | 148 | 프레임 동기 반복·std 1 | `context` |
| `src/application-error-boundary-tests.rs` | 55, 286 | 프레임 동기 반복·std 2 | `context`, `&context` |
| `src/application-explorer-views-tests.rs` | 69 | 프레임 동기 반복·std 1 | `context` |
| `src/application-failure-log-tests.rs` | 225, 252 | 프레임 동기 반복·std 2 | `&context` |
| `src/application-file-command-shortcut-tests.rs` | 671 | 프레임 동기 반복·std 1 | `&context` |
| `src/application-file-drop-tests.rs` | 72, 368 | 상태만 보는 반복·std 2 | `context`, `&context` |
| `src/application-file-loading-layout-tests.rs` | 165, 451 | 프레임 동기 반복·std 2 | `context`, `&context` |
| `src/application-git-claude-history-tests.rs` | 1167 | 프레임 동기 반복·std 1 | `&context` |
| `src/application-ide-sync-tests.rs` | 46 | 프레임 동기 반복·std 1 | `context` |
| `src/application-json-tests.rs` | 62 | 프레임 동기 반복·tokio 1 | `context` |
| `src/application-open-and-go-tests.rs` | 96, 119, 143, 323 | 프레임 동기 반복·tokio 2, 상태만 보는 반복·tokio 1, logic만 도는 반복·tokio 1 | `context`, `None` |
| `src/application-perf-latency-tests.rs` | 102 | 프레임 동기 반복·std 1 | `&context` |
| `src/application-preview-tests.rs` | 731 | 프레임 동기 반복·std 1 | `&context` |
| `src/application-project-rail-tests.rs` | 68, 251, 615, 645, 654, 686, 866, 900, 945, 1277, 1393, 1429, 1468, 1497 | 프레임 동기 반복·std 14 | `context`, `&context` |
| `src/application-shell-dialogs-tests.rs` | 44, 263 | 프레임 동기 반복·std 1, logic만 도는 반복·std 1 | `context`, `&context` |
| `src/application-shell-dividers-tests.rs` | 411, 442 | 프레임 동기 반복·std 2 | `context` |
| `src/application-shell-layout-tests.rs` | 163 | 프레임 동기 반복·std 1 | `context` |
| `src/application-shortcut-audit-tests.rs` | 590, 1227 | 프레임 동기 반복·std 2 | `&self.context`, `context` |
| `src/application-startup-tests.rs` | 52, 2453, 2484, 2519, 2563, 2729, 2885, 4119, 4283 | logic만 도는 반복·tokio 1, 프레임 동기 반복·tokio 8 | `context`, `&context` |
| `src/application-status-bar-layout-tests.rs` | 82 | 프레임 동기 반복·std 1 | `&context` |
| `src/application-sticky-definition-tests.rs` | 31 | 프레임 동기 반복·tokio 1 | `context` |
| `src/application-tab-boundary-tests.rs` | 177, 1842, 3271 | 프레임 동기 반복·std 1, 시간 구간 프레임·std 2 | `context`, `&context` |
| `src/application-tab-drag-tests.rs` | 45 | 프레임 동기 반복·std 1 | `context` |
| `src/application-tab-menu-tests.rs` | 28 | 프레임 동기 반복·std 1 | `context` |
| `src/application-terminal-agent-tests.rs` | 194, 805, 825, 1499, 1847, 2075, 2384 | 프레임 동기 반복·std 5, 시간 구간 프레임·std 1, logic만 도는 반복·std 1 | `context`, `&context` |
| `src/application-view-toggle-shortcut-tests.rs` | 54 | 프레임 동기 반복·std 1 | `&self.context` |
| `src/application-welcome-layout-tests.rs` | 81 | 프레임 동기 반복·std 1 | `context` |
| `src/application-window-state-tests.rs` | 68 | 프레임 동기 반복·std 1 | `context` |
| `src/application-window-tab-shortcut-tests.rs` | 98, 257 | 프레임 동기 반복·std 2 | `&scene.context` |
| `src/breadcrumb-host-tests.rs` | 321 | 상태만 보는 반복·tokio 1 | `None` |
| `src/editor-ai-edit-tests.rs` | 209, 532, 716 | 상태만 보는 반복·std 3 | `&self.context`, `&fixture.context` |
| `src/editor-colors-tests.rs` | 121, 276 | 상태만 보는 반복·tokio 2 | `&context` |
| `src/editor-completion-consumer-tests.rs` | 114, 143, 194, 403, 507, 659, 815, 851, 906, 979, 1658 | 프레임 동기 반복·std 5, 상태만 보는 반복·std 5, 상태만 보는 반복·tokio 1 | `&fixture.context`, `None` |
| `src/editor-completion-emmet-consumer-tests.rs` | 31 | 상태만 보는 반복·std 1 | `&fixture.context` |
| `src/editor-completion-supply-tests.rs` | 302, 444, 499 | 상태만 보는 반복·tokio 3 | `None` |
| `src/editor-documentation-images-tests.rs` | 101, 111 | 상태만 보는 반복·tokio 2 | `context`, `None` |
| `src/editor-documentation-tests.rs` | 711, 779 | 상태만 보는 반복·std 2 | `None` |
| `src/editor-formatting-tests.rs` | 109, 233 | 상태만 보는 반복·tokio 2 | `None` |
| `src/editor-json-tests.rs` | 50, 60 | 상태만 보는 반복·tokio 2 | `&context`, `None` |
| `src/editor-json-validation-tests.rs` | 106, 129 | 상태만 보는 반복·tokio 2 | `&context` |
| `src/editor-links-tests.rs` | 103, 118 | 상태만 보는 반복·tokio 2 | `&context` |
| `src/editor-schema-transport-tests.rs` | 127, 137, 643 | 상태만 보는 반복·tokio 3 | `None` |
| `src/editor-selection-ranges-tests.rs` | 160 | 상태만 보는 반복·tokio 1 | `&context` |
| `src/editor-view-state-sync.rs` | 137, 159, 164, 172 | 상태만 보는 반복·tokio 4 | `None` |
| `src/ide-server-tests.rs` | 154, 195 | 상태만 보는 반복·tokio 2 | `None` |
| `src/ide-tools-tests.rs` | 274 | 상태만 보는 반복·tokio 1 | `None` |
| `src/snippet-host-tests.rs` | 135, 330 | 상태만 보는 반복·tokio 2 | `&context`, `None` |
| `src/system-usage-tests.rs` | 282, 350, 398 | 상태만 보는 반복·tokio 3 | `context`, `&context` |
| `src/terminal-input-tests.rs` | 276 | 상태만 보는 반복·tokio 1 | `None` |
| `src/welcome-tests.rs` | 88, 109, 193 | 상태만 보는 반복·tokio 3 | `&context` |
| `src/workspace-symbol-host-tests.rs` | 325 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/lsp-recovery.rs` | 338 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/preview-web-http.rs` | 71 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/preview-web-lazy-host.rs` | 45 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/preview-web-media.rs` | 121 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/preview-web-refresh.rs` | 83 | 상태만 보는 반복·tokio 1 | `None` |
| `tests/preview-web-served.rs` | 89 | 상태만 보는 반복·tokio 1 | `None` |

종류별 합계(165곳): 상태만 보는 반복·tokio 50, 프레임 동기 반복·std 81, 상태만 보는 반복·std 14, logic만 도는 반복·tokio 3, 프레임 동기 반복·tokio 12, logic만 도는 반복·std 2, 시간 구간 프레임·std 3. `None` 32곳.

### 3.3 쉬는 구간이 뜻을 바꾸는지(결정 4)

- 프레임 동기·logic·상태 반복(159곳): 모두 "조건이 참이 될 때까지, 제한 시간 안에서" 돌고 프레임 수를 세지 않습니다. 쉼은 프레임 사이의 실제 시간만 늘리고(egui 시간은 `RawInput.time`이 없으면 프레임마다 예측 프레임 시간만큼 늘어 실제 시계와 무관, 1/2 묶음 6.1절), 앱이 다시 그리기를 요청하면 바로 끝납니다.
- 프레임 수를 세지만 뜻이 같은 것: `application-preview-tests.rs`:731(`SETTLE_FRAMES`번 연속 정착 프레임을 기다림. 연속 횟수는 그대로이고 프레임 사이가 길어져 정착 판정이 오히려 엄격해짐), `application-shell-dividers-tests.rs`:411(다시 그리기 지연이 0인 동안 돌며 프레임마다 색을 검사. 지연 0 요청이면 쉬지 않으므로 전과 같이 돌고, `frames`는 메시지에만 씀), `application-shell-layout-tests.rs`:163·`application-terminal-agent-tests.rs`:1847(`frames`는 실패 메시지에만 씀).
- 실제 시계 구간 동안 프레임을 돌리는 것(3곳): `application-tab-boundary-tests.rs`:1842(`STAGE_WAIT` 동안 매 프레임 alert 가 남고 `DIFF_CHANGED`가 없음을 단언), `application-tab-boundary-tests.rs`:3271(`DIALOG_SETTLE` 동안 프레임을 돌려 마지막 출력을 씀), `application-terminal-agent-tests.rs`:1499(`IDE_RECONCILE_INTERVAL * 2` 동안 프레임을 돌린 뒤 `kept_diff`가 끝나지 않았음을 단언). 구간 길이(실제 시간)는 그대로이고, 그 사이 앱이 다시 그리기를 요청하면 바로 프레임이 돌며 아니어도 10 ms마다 돕니다. 단언하는 내용(구간 동안 상태가 유지됨)은 같고 프레임 수만 줄어 바꿨습니다. 1491행 `closed_at.elapsed() <= IDE_RECONCILE_INTERVAL * RECONCILE_DEADLINE_INTERVALS`는 앞 `step_until`의 쉼(응답마다 최대 10 ms)만큼 늘 수 있으나 측정 9회에서 실패하지 않았습니다.
- 다른 future 와 함께 도는 대기: `src/editor-view-state-sync.rs`:137·159·164·172(제품 파일의 `#[cfg(test)] mod tests` 안, `tokio::select!`·`tokio::join!`의 한 갈래). `idle_async`는 blocking pool 에서 쉬는 동안 같은 task 의 다른 갈래를 계속 poll 하게 두므로 순서 뜻이 같습니다. 이 4곳은 제품 파일 안이지만 검사 모듈 안의 대기 줄만 바꿨습니다.
- 정해진 횟수·한 번 양보·탐침은 바꾸지 않았습니다(3.4절).

### 3.4 남은 yield_now

| 파일:행 | 모양 | 남긴 이유 |
| --- | --- | --- |
| `tests/support/idle-step.rs`:86, 98 | 도우미 자신: 쉴 구간이 없을 때(첫 호출, 이미 요청된 다시 그리기) 원래 줄과 같이 한 번 양보 | 도우미 구현(1/2 묶음 4.2절) |
| `src/app-menu-tests.rs`:364 | `for _ in 0..EXTRA_PROJECTS { state.tick(..); tokio::task::yield_now().await; }` | 결정 4: 정해진 횟수(tick 사이마다 같은 runtime 의 task 에 한 차례씩 양보)가 뜻이라 바꾸지 않음 |
| `tests/app-file.rs`:256, 514, 559 | `tokio::select! { biased; _ = &mut pending => panic!(..), _ = tokio::task::yield_now() => {} }` | 대기 반복이 아님: mutation guard 를 쥔 동안 요청 future 가 한 번 poll 안에 끝나지 않음을 보는 탐침. 쉬게 하면 "한 차례 안에 끝나지 않음"이 "최대 10 ms 안에 끝나지 않음"으로 뜻이 바뀜 |
| `tests/settings-controls.rs`:171 | apply 콜백 안에서 `let before = ..len(); yield_now().await; assert_eq!(..len(), before)` | 대기 반복이 아님: 한 차례 양보 동안 이벤트가 더 생기지 않음을 보는 단언 |
| `tests/terminal-frames.rs`:126 | `let failure = async { tokio::task::yield_now().await; assert_eq!(..) }` | 대기 반복이 아님: 함께 도는 다른 future 가 먼저 한 번 돌게 하는 순서 조정 |

세는 명령: `rg -c 'yield_now\(\)' native/taide-native-app/src native/taide-native-app/tests` → 5개 파일 8곳(위 표 전부). 도우미를 부르는 곳: `rg -c 'idle_step::idle' native/taide-native-app/src native/taide-native-app/tests` → 70개 파일 174곳(1/2 묶음 9곳 + 이번 165곳. `yield_now` 줄을 바꾼 173곳과 1/2 묶음의 `Scene::until` `sleep(POLL)` 1곳). `bun docs/utils/2026-12-17-native-idle-step-inventory.mjs --summary` 합계 줄: `yield_now 8, 도우미 174`.

### 3.5 목록 밖에서 본 쉬는 줄이 없는 대기 반복(바꾸지 않음, 테스트 부채)

1/2 묶음 목록은 `yield_now`를 품은 반복만 셌습니다. `rg -n -A 4 'Instant::now\(\) < deadline|Instant::now\(\) >= deadline' native/taide-native-app/src native/taide-native-app/tests`로 쉬는 줄이 전혀 없이 프레임만 도는 대기 반복 8곳을 더 보았습니다: `application-git-base-tests.rs` 780·799행 근처(`while stored() != …`), `application-editor-boundary-tests.rs` 449행, `application-settings-panel-tests.rs` 1228행, `application-explorer-search-tests.rs` 1058행, `application-commands-tests.rs` 1010행, `application-shell-dividers-tests.rs` 127·474행. 리뷰 반영(10절)에서 이 명령으로 못 찾은 3곳을 보탰습니다: `application-editor-actions-tests.rs` 135행(`first_token_color`, `started.elapsed() < SETTLE_DEADLINE` 동안 `logic`+`paint`), 362행(AI ghost 가 그려질 때까지 `logic`+`paint`), `application-minimap-tests.rs` 43행(`settle`, 저우선순위에서 실패하는 minimap 검사가 단언 바로 앞에서 지나는 대기). 모두 11곳입니다. 결정 3은 "쉬는 줄을 도우미로 바꿈"이고 이 반복에는 바꿀 줄이 없어 줄을 새로 넣어야 하므로 이번 목록(지시의 `yield_now` 반복) 밖으로 두었습니다. 변수 이름이 `deadline`이 아닌 반복은 이 명령으로 다 찾지 못합니다. 이미 `std::thread::sleep(POLL)`로 쉬는 반복(`settings-plugins`·`settings-consumers`·`unicode-links`·`colors`·`perf-local`·`single-instance`·`settings-sections` `focus_editor_end`)은 코어를 쥐지 않아 바꾸지 않았습니다.

## 4. 측정(w21-measure-after)

명령은 1/2 묶음 3절과 같습니다(모두 `--locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-21`, 휴지통 검사 3개 `--skip`, 측정 전 `--no-run`으로 빌드). 보통 4-thread: `/usr/bin/time -l cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib … --no-fail-fast -- --test-threads=4 --skip <3개>`. 저우선순위 16-thread: `/usr/bin/time -l taskpolicy -b cargo test … -- --test-threads=16 --skip <3개>`. 내장 TS 30회: `/usr/bin/time -l bash docs/utils/2026-12-14-native-app-test-repeat.sh native/taide-native-app/Cargo.toml <target> typescript_tests 30 4 editor_typescript::tests`. 같은 시간에 도는 다른 lane 은 없었고, 큰 부하 평균은 바로 앞의 내 저우선순위 실행이 남긴 값입니다. 앱 lib 검사 수는 1497(1/2 뒤 1495 + 도우미 단위 검사 2)입니다.

### 4.1 최종 코드(탐색기 검사 수정 포함)

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| final-normal4-1 | 3.60 3.31 4.60 | 1497 통과, 0 실패 | 159.22 | 161.51 | 445.14 + 28.59 = 473.73 | - |
| final-normal4-2 | 3.69 3.51 4.45 | 1497 통과, 0 실패 | 162.31 | 162.57 | 448.58 + 29.5 = 478.08 | - |
| final-normal4-3 | 3.50 3.77 4.41 | 1497 통과, 0 실패 | 159.7 | 159.96 | 448.12 + 28.25 = 476.37 | - |
| final-low16-1 | 3.44 3.71 4.27 | 1497 통과, 0 실패 | 350.2 | 351.23 | 1626.7 + 111.59 = 1738.29 | - |
| final-low16-2 | 8.53 10.30 7.60 | 1496 통과, 1 실패 | 350.93 | 352.02 | 1631.66 + 112.8 = 1744.46 | `minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다` |
| final-low16-3 | 10.22 13.21 10.19 | 1497 통과, 0 실패 | 349.15 | 350.19 | 1623.56 + 110.84 = 1734.4 | - |
| final-ts30 | 8.47 12.95 11.03 | 30회 중 30 통과, 0 실패(회당 22개 검사) | 회당 30.94~31.75 | 949.11 | 1289.69 + 29.99 = 1319.68 | - |

- final-ts30 은 탐색기 검사를 고치기 전 빌드로 돌렸습니다. 두 빌드의 차이는 `application-explorer-search-tests.rs`의 한 검사뿐이고 `typescript_tests`·`editor_typescript::tests` 필터에 들지 않습니다.
- final-low16-2 의 실패는 1/2 묶음 3.5절과 같은 minimap 과부하 흔들림입니다(`application-minimap-tests.rs:62:5`, `left: ["X\";", "Bar"] right: ["Foo", "Bar"]`, d4-overload-minimap). 단독 재실행 통과(`1 passed; 0 failed`, 1.61초).

### 4.2 탐색기 검사 수정 전 같은 도우미 코드(4.1절보다 먼저 실행)

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| after-normal4-1 | 1.53 1.60 2.96 | 1497 통과, 0 실패 | 162.25 | 164.58 | 448.1 + 28.7 = 476.8 | - |
| after-normal4-2 | 2.74 2.37 3.04 | 1497 통과, 0 실패 | 159.79 | 160.04 | 448.07 + 28.18 = 476.25 | - |
| after-normal4-3 | 4.18 3.22 3.28 | 1497 통과, 0 실패 | 162.34 | 162.59 | 449.52 + 28.44 = 477.96 | - |
| after-low16-1 | 3.39 3.42 3.36 | 1497 통과, 0 실패 | 351.85 | 352.86 | 1638.76 + 111.56 = 1750.32 | - |
| after-low16-2 | 8.78 10.52 7.16 | 1496 통과, 1 실패 | 352.43 | 353.47 | 1642.95 + 111.73 = 1754.68 | `minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다` |
| after-low16-3 | 8.21 12.07 9.38 | 1497 통과, 0 실패 | 352.39 | 353.42 | 1633.22 + 111.21 = 1744.43 | - |

after-low16-2 의 실패도 같은 minimap 메시지입니다.

### 4.3 같은 시간대 맞비교(쉬지 않는 도우미 vs 최종) 와 계측

"ab-yield"는 `idle_within`·`idle_async_within`가 쉬지 않고 원래 줄(`yield_now`)만 하도록 도우미 몸통만 임시로 바꾼 빌드입니다(174곳 모두 고치기 전과 같이 바쁘게 돎. 1/2 묶음 전 `Scene::until`의 `sleep(POLL)` 1곳은 이 빌드에서 바쁘게 돌아 고치기 전보다 조금 더 바쁨). `--skip idle_step::tests`, 측정 뒤 최종 코드로 되돌림. "instrumented"는 최종 도우미에 호출 결과 집계(5,000회마다 `eprintln!`)만 더한 빌드이고 `--nocapture`로 돌렸습니다.

| 실행 | 시작 직전 부하 평균(1·5·15분) | 결과 | finished in(초) | real(초) | CPU user + sys(초) | 실패한 검사 |
| --- | --- | --- | ---: | ---: | ---: | --- |
| ab-yield-normal4 | 6.33 12.35 11.25 | 1489 통과, 0 실패 | 159.44 | 161.78 | 481.3 + 28.42 = 509.72 | - |
| ab-yield-low16 | 3.80 8.73 9.94 | 1489 통과, 0 실패 | 352.76 | 353.78 | 1643.18 + 111.75 = 1754.93 | - |
| instrumented-normal4 | 1.78 2.32 4.63 | 1497 통과, 0 실패 | 162.82 | 165.12 | 449.48 + 29.87 = 479.35 | - |

계측(instrumented-normal4, 마지막으로 찍힌 줄 = 호출 10,000회 시점, 전체 호출은 10,000~14,999회): 첫 호출(callback 설치, 쉬지 않음) 520, 이미 요청된 다시 그리기가 있어 쉬지 않음 5,984, 쉼 3,496, 쉰 시간 합계 33.5초, context 없음 7.

### 4.4 요약과 판정

| 측정 | 고치기 전(1/2 3.1절) | 1/2 뒤(1/2 3.3절) | 최종(4.1절) | 같은 시간대 맞비교(쉬지 않음 → 최종) |
| --- | --- | --- | --- | --- |
| 보통 4-thread, finished in 평균 | 164.83초 | 161.71초 | 160.41초 | 159.44 → 160.41초 |
| 보통 4-thread, CPU 평균 | 522.75초 | 492.04초 | 476.06초(고치기 전 대비 -8.9%) | 509.72 → 476.06초(-6.6%) |
| 보통 4-thread, 실패 | 0 / 3회 | 0 / 3회 | 0 / 3회 | 0 → 0 |
| 저우선순위 16-thread, finished in 평균 | 339.19초(끝난 2회) | 356.35초 | 350.09초 | 352.76 → 350.09초 |
| 저우선순위 16-thread, CPU 평균 | 1465.17초(끝난 2회) | 1767.23초 | 1739.05초 | 1754.93 → 1739.05초(-0.9%) |
| 저우선순위 16-thread, 실패 | 1건 + 끝나지 않은 검사 1개 / 3회 | 1건(minimap) / 3회 | 1건(minimap) / 3회 | 0 → 0~1(minimap) |
| 내장 TS 30회(4-thread), 실패 | 0 / 30 | 0 / 30 | 0 / 30 | - |
| 내장 TS 30회, real·CPU | 959.57초 · 1559.6초 | 952.13초 · 1341.34초 | 949.11초 · 1319.68초(고치기 전 대비 -15.4%) | - |

판정(지시의 기준):

- 4-thread 보통 우선순위 3회 실패 0: 충족(최종 3회 모두 `1497 passed; 0 failed`, 수정 전 코드 3회도 0).
- 16-thread 저우선순위 3회의 실패 수가 고치기 전보다 줄거나 같음: 판정하지 못함(리뷰 반영 10.4절에서 바로잡음). 고치기 전 끝난 2회에는 minimap 실패가 없었고 고치기 전의 실패(startup_tests 1건, 끝나지 않은 검사 1개)와 최종의 실패(minimap 1건)는 서로 다른 검사라 수를 맞대어 "줄었다"고 할 수 없습니다. minimap 실패 빈도가 바꾼 뒤 늘었는지도 표본이 작아 확정하지 못했습니다.
- 앱 lib CPU 가 눈에 띄게 줄어듦: 보통 우선순위는 고치기 전 3회 평균 대비 -8.9%, 같은 시간대 맞비교 -6.6%로 줄었습니다. 저우선순위 16-thread 는 맞비교 -0.9%로 측정 흔들림 수준입니다. 원인(계측): 앱 lib 전체의 대기 반복은 합쳐 1만~1.5만 번만 돌고, 그 가운데 쉰 호출의 쉰 시간 합계가 33.5초입니다. 바꾸기 전에는 이 시간 동안 프레임을 쉬지 않고 돌렸으므로 줄일 수 있는 CPU 가 대략 이 크기(보통 우선순위에서 실제로 34~47초 줄어 맞음)이고, 앱 lib CPU 의 나머지(약 476초)는 검사가 일부러 돌리는 프레임(`step`·`paint`), 내장 TS 엔진, LSP mock, 파일 감시 같은 실제 일입니다. 또 호출의 약 60%(5,984/10,000)는 앱이 이미 즉시 다시 그리기를 요청해 쉬지 않았습니다(결정 1의 (가): 요청이 있으면 쉼이 끝남. eframe 은 그 경우 vsync 로 프레임을 늦추지만 결정은 상한이 아닌 요청 시각에서 끝내도록 정했으므로 그대로 둠). 저우선순위(`taskpolicy -b`)에서 CPU 합계가 바뀌지 않는 것은 그 실행이 CPU 상한에 묶여(평균 약 5코어분, real 대비 CPU 가 거의 일정) 쉼이 CPU 합계가 아니라 일의 순서만 바꾸기 때문으로 보이며, 이때 기대되는 효과인 실행 시간 단축도 0.8%(352.76 → 350.09초)로 작아 대기 반복의 몫 자체가 작다는 계측과 맞습니다.
- 실행 시간: 늘지 않았습니다(보통 159.44 → 160.41초, 흔들림 안). libtest 60초 경고는 저우선순위에서 실행마다 13~17개였고 모두 같은 17개(단축키 감사 5, TS 7, unicode_links 2, git diff 2, settings 1) 안에 들며 맞비교도 같은 17개였습니다. 보통 우선순위에서는 0개였습니다. 1/2 묶음 3.1절의 고치기 전 실행(before-low16-2)은 17개(단축키 감사 5, TS 6, unicode_links 2, git diff 2, settings 2)로 구성이 조금 달랐고 수는 같았습니다.

## 5. CI 에서 실패한 네 검사(w21-ci-failures)

| 검사 | CI 실패 | 이번 실행 결과 | 판정 |
| --- | --- | --- | --- |
| `application::domains::editor::typescript_tests::실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다` | run 49806129843(`application-inlay-hints-tests.rs:106` 시간 초과) | 최종 저우선순위 16-thread 3회·보통 3회·TS 30회 모두 통과 | `fix-desktop-11` 엔진 차례 잠금 뒤 CI run 49820915145 에서도 통과. 이번에 바꿀 것 없음 |
| `application::domains::editor::typescript_tests::실제_app_ts_빠른수정은_syntax_marker의_수정을_적용하고_inlay_hint와_readonly_large_조건을_따른다` | 같은 run | 같음 | 같음 |
| `application::context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다` | run 49814905849(당시 `application-context-menu-tests.rs:1063`, `editor_locations.current(owner).is_none()`) | 최종 저우선순위 3회·보통 3회와 수정 전 6회·맞비교 2회 모두 통과 | 재현하지 못해 고치지 않음(남은 것). 지금 코드의 같은 단언(1078행)에는 `fix-desktop-11`이 넣은 진단 값(ui·host 의 layout revision 과 owner pane 활성 탭)이 붙어 있어 다음 실패 때 원인을 가릴 수 있습니다 |
| `application::explorer_search_tests::실제_app_터미널에서_열기는_그_폴더를_cwd로_한_고정_터미널_탭을_열고_폴더에서_찾기_요청은_기본_제외_폴더_안만_검색한다` | run 49814905849 `phase=folder terminal`, run 49820915145 `phase=file terminal`(둘 다 `application-auxiliary-window-tests.rs:122` 10초 시간 초과) | 검사 결함을 결정적으로 재현해 고친 뒤 최종 저우선순위 3회·보통 3회 통과 | fixed(검사 결함, 5.2절). 다만 CI 의 3코어에서 실제로 이 경로로 실패했는지는 로컬에서 재현하지 못했습니다 |

### 5.1 explorer 검사: 셸 시작이 느린가, 대기 반복이 CPU 를 빼앗는가

두 가설 모두 이 대기의 조건과 맞지 않습니다. 대기 조건은 `terminal_cwds(..).len() == before + 1 && active_terminal_cwd(..) == Some(folder)`이고, `active_terminal_cwd`는 활성 탭이 `TabKind::Terminal { session_id, cwd } if session_id.is_empty()`일 때만 cwd 를 돌려줬습니다. 그런데 터미널 탭의 `session_id`는 PTY spawn 이 끝나면 비동기 task 가 채웁니다(`native/taide-native-app/src/terminal_tabs.rs` `attach_inner` 397~479행: `hub.spawn` 뒤 `taide_layout::service::set_terminal_session`으로 `services.state.layouts`에 씀, 프레임 없이). 즉 이 조건은 "탭이 생긴 뒤 spawn 이 끝나기 전"의 짧은 구간에서만 참이고, 그 구간이 지나면 다시 참이 되지 않아 10초 뒤 시간 초과합니다. 셸 시작(셸의 rc 실행)은 이 구간과 무관하고(spawn 은 fork/exec 까지만), 셸이 느릴수록 구간은 오히려 길어집니다. 대기 반복이 CPU 를 빼앗아 검사 스레드가 늦게 확인하면, 그 사이 spawn 이 끝나 구간을 놓칩니다. 로컬 18코어에서는 탭이 보이는 첫 프레임 직후에 확인해 늘 구간 안에 들었습니다.

### 5.2 결정적 재현 → 수정

1. 재현: 'folder terminal' 대기 바로 뒤에 spawn 이 끝나 탭에 session 이 붙을 때까지 기다리는 단계(`step_until(.., "folder terminal session", |application, _| terminal_session_attached(..))`)와, 같은 판정 함수로 활성 탭의 cwd 가 그 폴더인지 단언하는 `assert_eq!`를 더해 실행: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> -- explorer_search_tests::실제_app_터미널에서_열기는_… --test-threads=2` → 2회 모두 같은 단언에서 실패(`test result: FAILED. 0 passed; 1 failed`, 0.47초·0.35초).

```
panicked at src/application-explorer-search-tests.rs:697:5:
  left: None
 right: Some("/var/folders/…/taide-native-explorer-menu-prj-…/alpha/node_modules")
```

   session 이 붙은 뒤에는 활성 탭이 여전히 그 폴더의 터미널인데도 판정 함수가 `None`을 돌려줘, 대기 조건이 spawn 완료 뒤에는 결코 참이 되지 않음을 보입니다(CI 의 `phase=… terminal` 시간 초과와 같은 판정 함수).
2. 수정: `active_terminal_cwd`의 `if session_id.is_empty()`를 지워 `TabKind::Terminal { cwd, .. } => cwd.clone()`(새 탭인지는 앞 조건 `terminal_cwds(..).len() == before + 1`이 이미 가림). 같은 명령 → `1 passed; 0 failed`(0.81초), `explorer_search_tests` 전체 `13 passed; 0 failed`. 더한 재현 단계는 회귀 검사로 남겼습니다(spawn 이 끝난 뒤에도 판정이 유지되는지).
3. 바꾼 줄: `application-explorer-search-tests.rs` 625~637행(새 도우미 `terminal_session_attached`), 649행(판정 조건), 691~700행(재현 단계). 기존 대기 조건·제한 시간·단언은 그대로입니다. 검사 하네스 밖 변경이므로 lane 범위의 예외(검사 결함 수정)로 적습니다.

## 6. 정적 검사와 통합 검사

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <target>` | 종료 0, 이 crate 경고 없음 |
| 같은 명령 `--features inspection` | 종료 0 |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <target> -- -D warnings` | 종료 0 |
| 같은 명령 `--features inspection` | 종료 0 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0 |
| 통합 검사: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir <target> --no-fail-fast --test <tests/*.rs 63개> -- --test-threads=2 --skip <휴지통 3개>` | 종료 0, 실행 파일 63개 `310 passed; 0 failed`(77초) |
| `rg -n 'TEMP_IDLE\|temp_record\|TEMP_CALLS\|temp_started\|temp_has' native` | 0건(종료 1). 계측·맞비교 임시 코드는 지웠고 최종 도우미는 4.1절을 측정한 판과 같음 |

- 통합 검사는 지시의 `cargo test --tests` 대신 `tests/*.rs` 64개 가운데 `explorer-delete.rs`(휴지통, 실행 금지)를 뺀 63개를 `--test`로 모두 지정했습니다. `--tests`는 lib 단위 검사(휴지통 검사 포함)와 `explorer-delete`까지 돌리기 때문입니다.
- UI crate·`taide-model`은 바꾸지 않아 UI 검사와 wasm check 는 해당 없음. 사용자 문구를 더하지 않았고 `string_audit`은 앱 lib 전체 실행에 포함되어 통과.
- 데스크톱 쪽: 앱 lib 통과 수는 고치기 전 1489(1/2 3.1절) → 최종 1497(더한 단위 검사 8)로 같은 수 이상이고 실패 0입니다.
- 측정 로그는 저장소 밖(셸 도구의 task 출력 파일과 `targets/fix-desktop-21/test-repeat-last.log`)에만 있고 저장소에 남긴 임시 파일은 없습니다.

## 7. 원본과 다르게 둔 점·사용자 실기 항목

- 검사 하네스와 검사 한 개의 판정 함수만 바꿨고 제품 코드·원본 TS 동작은 바뀌지 않습니다.
- 사용자 실기 항목: 없음(GUI 동작 변경 없음).

## 8. 테스트 부채와 남은 것

- context menu 검사(5절 셋째 행): 재현 조건 CI 3코어 4-thread. 로컬 앱 lib 전체 실행 15회(4.1·4.2절 12회, 맞비교 2회, 계측 1회)에서 재현하지 못해 고치지 않았습니다. 남은 위험: CI 에서 다시 실패할 수 있음. 실행이 필요해지는 때: 다음 CI 실패 때 그 메시지의 진단 값(ui·host revision, owner pane 활성 탭)으로 원인 갈래를 가립니다.
- 3코어 CI 재현: 로컬에서 CPU 수를 줄여 돌릴 수단이 없어(macOS, 새 도구 금지) 3코어의 효과는 직접 재지 못했습니다. 4.4절 계측상 대기 반복의 몫이 앱 lib CPU 의 약 7~9%라, CI 시간 초과의 주원인이 대기 반복이라는 가설은 이번 측정으로는 뒷받침되지 않습니다. 탐색기 검사처럼 "짧은 구간에서만 참인 조건"이 남아 있는지는 다음 CI 실패 메시지로 검사마다 가려야 합니다.
- 쉬는 줄이 없는 대기 반복 11곳(3.5절, 10절에서 3곳 보탬): 바꾸려면 결정 3의 범위(줄 추가)를 메인이 정해야 합니다.
- 즉시 다시 그리기 요청 중의 바쁜 프레임(4.4절, 호출의 약 60%): eframe 처럼 예측 프레임 시간(1/60초)을 최소 간격으로 두면 더 줄일 수 있으나 결정 1과 다르므로 하지 않았습니다.
- 통합 검사의 단위 검사 중복 실행(3.1절): 6개 실행 파일에서 `idle_step::tests` 8개가 함께 돎(실행 파일당 약 0.5초).
- 1/2 묶음 11절의 끝나지 않은 검사(before-low16-2)는 이번 저우선순위 7회(맞비교 포함)에서 다시 보이지 않았습니다.
- minimap 과부하 흔들림(d4-overload-minimap)은 기존 결정 대기 항목 그대로입니다.

## 9. 바꾼 파일

- `native/taide-native-app/tests/support/idle-step.rs`: 인자 `impl Into<Option<&egui::Context>>`, `signal` 함수(context 없으면 상한만 쉬는 신호), doc 주석 한 문장
- `native/taide-native-app/tests/support/idle-step-tests.rs`: 단위 검사 2개 추가, 내부 함수 호출을 `Some(&context)`로
- 검사 코드가 있는 파일 66개의 쉬는 줄 165곳(3.2절, 그 가운데 `src/editor-view-state-sync.rs`는 제품 파일의 `#[cfg(test)] mod tests` 안 4곳), 통합 검사 6개 파일의 mod 선언 2줄
- `native/taide-native-app/src/application-explorer-search-tests.rs`: 5.2절
- 문서: 이 QA, `docs/bug/2026-12-17-native-app-test-wait-busy-spin.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 절 끝 갱신 문단
- 1/2 묶음의 변경(`src/lib.rs`, 검사 파일 7개, 1/2 QA, inventory script)은 그대로 둠
- `04-rules-and-conventions.md`·`03-architecture.md`·`docs/memory/2026-10-28-native-lane-operations.md`에는 검사의 대기 방식에 관한 절이 없어(`rg -n 'yield_now|대기 도우미|step_until|바쁜 대기'` 0건) 갱신하지 않음. 기능표는 지시대로 고치지 않음

## 10. 리뷰 반영(2026-12-22)

리뷰의 차단 1건, 과대 판정 3건, 비차단 9건을 실제 코드와 문서로 확인해 처리했습니다. 제품 코드는 바꾸지 않았고 대기 조건·제한 시간·게이트 script·CI yml·test-threads 도 그대로입니다.

### 10.1 판정 표

| 항목 | 판정 | 바꾼 파일 | 검사·근거 |
| --- | --- | --- | --- |
| 차단: `idle-step-tests.rs` `마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다` 하한 단언의 여유 없음(w21-idle-helper) | fixed | `tests/support/idle-step-tests.rs`(`let started = Instant::now();`를 `pass(..)` 앞으로 한 줄 옮김) | 10.3절 결정적 재현 실패 → 통과, lib `idle_step::tests` `8 passed; 0 failed`, 통합 검사 6개 실행 파일 각 `8 passed; 0 failed`, 저우선순위 16-thread 앱 lib 전체 1회 `1497 passed; 0 failed` |
| 과대 판정: 20-gates 31-B2 의 저우선순위 실패 "적다" | 문서 고침 | `20-gates-31-33.md` 31-B2 2026-12-17 문단, 이 문서 4.4절, bug 문서 | 10.4절 표 |
| 과대 판정: w21-apply-rest fixed 의 뜻, 3.5절 "8곳" | 문서 고침 | 이 문서 1·3.5·8절, bug 문서 | 3곳(`application-editor-actions-tests.rs` 135·362행, `application-minimap-tests.rs` 43행)을 코드로 확인해 보탬 |
| 과대 판정: "대기 반복 174곳" | 문서 고침 | 20-gates 문단, 이 문서 3.4절, bug 문서 | `rg -c 'idle_step::idle'` 70개 파일 174곳 = `yield_now` 줄 173곳 + `Scene::until` `sleep(POLL)` 1곳(1/2 묶음 5절 표 마지막 행) |
| 비차단: `이미_요청된_다시_그리기가_있으면_쉬지_않고_돌아온다`가 "쉬지 않음"을 거의 단언하지 못함 | fixed | `tests/support/idle-step.rs`(`idle_within`이 `has_rested`를 돌려줌, 한 줄 + 반환 타입), `tests/support/idle-step-tests.rs`(`assert!(!has_rested)`) | 10.3절 대조 임시 검사로 반환값이 요청 유무를 가름을 확인 |
| 비차단: `lib.rs`의 `mod idle_step` 위치 | 리뷰 반박 | - | `docs/research/2026-10-28-native-lane-seams.md` 1.4절 103행과 `04-rules-and-conventions.md` 124행이 `lib.rs` 모듈 목록은 알파벳 순(rustfmt `reorder_modules`)이고 새 모듈은 정렬 위치에 넣는다고 정합니다. `ide_tools`와 `javascript_core` 사이가 그 정렬 위치이고 `cargo fmt -- --check` 종료 0. 04-rules 193행의 "블록 끝에 추가만"은 영역 블록이 있는 공용 파일의 일반 규칙이고 모듈 목록은 위 정렬 규칙이 구체 규칙입니다 |
| 비차단: `Scene::until_diagnosed`(`application-settings-sections-tests.rs` 243행) | 바꾸지 않음, 테스트 부채 | - | 10.5절 |
| 비차단: `editor-completion-supply-tests.rs` 444·499행의 blocking pool 의존 | 바꾸지 않음, 테스트 부채 | - | 10.5절 |
| 비차단: explorer `folder terminal session` 단계의 새 시간 초과 경로 | 바꾸지 않음, 테스트 부채 | - | 10.5절 |
| 비차단: 통합 검사 6개에서 `idle_step::tests` 중복 실행 | 바꾸지 않음(8절 부채 그대로) | - | 하한 단언은 이번 수정으로 7곳 모두 구조적으로 성립(10.2절 끝) |
| 비차단: 1/2 문서 7·11·12절이 최종과 어긋남 | 문서 고침 | 1/2 QA 상단에 2/2 가 최종이라는 안내와 최종 수 | - |
| 비차단: 나머지(바꾼 줄 172곳의 범위, 상한을 넘겨 잠들지 않음) | 확인만 | - | 리뷰 확인과 같음. `rg -c 'yield_now\(\)'` 5개 파일 8곳, `rg -c 'idle_step::idle'` 70개 파일 174곳을 다시 셈 |

### 10.2 차단 항목의 원인(코드로 확인)

- `native/vendor/egui-input/src/context.rs` 132-169행: `request_repaint_after`는 pass 안에서 지연을 `predicted_dt`만큼 줄이고(`300 ms - 1/60 s = 283.333332 ms`) 그 자리에서 다시 그리기 callback 을 부릅니다.
- `tests/support/idle-step.rs` `RepaintSignal::record`는 callback 이 불린 시각 T0 에 그 지연을 더해 `at`으로 적고, `rest_within`은 `at`이 지난 첫 깨움에서 끝납니다.
- 고치기 전 검사는 `pass(..)`가 끝난 뒤(`run_ui`의 end-of-pass 와 `textures_delta.clear()` 뒤) `started`를 잡았으므로 `started > T0`이고, 단언한 하한(283.333332 ms)은 `at - T0`와 같습니다. 그래서 `rested = 283.333332 ms - (started - T0) + 깨움 초과분`이고, 통과는 타이머의 깨움 초과분이 `started - T0`보다 클 때만이었습니다. 선점이나 느린 end-of-pass 로 `started - T0`가 커지면 도우미가 정상이어도 실패합니다.
- 고친 뒤에는 `started < T0`이므로 `at - started >= 283.333332 ms`이고 `rest_within`은 `at` 전에 돌아오지 않아(`remaining`이 `at - now`가 0 이 될 때까지 `Some`) 하한이 구조적으로 성립합니다. 상한 단언(`RETURN_BOUND` 10초)과 `settled()`는 바꾸지 않았습니다.
- 같은 모듈의 다른 하한 단언도 다시 보았습니다: 상한만큼 쉬는 검사 4개는 `rest_within`이 `started` 뒤에 잡은 `limit`까지 기다리고, 다른 스레드 요청 검사 2개는 요청 스레드가 `started` 뒤에 시작해 200 ms 를 잔 뒤 요청하므로 모두 구조적입니다.

### 10.3 실패 → 통과 기록

명령(모두 같음): `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-21 -- idle_step::tests --test-threads=2`

1. 결정적 재현(임시 검사 `temp_margin_요청_뒤에_잰_시작은_하한까지_여유가_없다`): 고치기 전 검사와 같은 순서(`pass` 뒤 `started`)로, 쉬지 않고 도우미가 기록한 `at`만 읽어 `at - started >= 300 ms - predicted_dt`를 단언. 타이머 초과분이 끼지 않으므로 측정 시작의 여유만 봅니다. 결과 `test result: FAILED. 8 passed; 1 failed`(0.52초):

```
thread 'idle_step::tests::temp_margin_요청_뒤에_잰_시작은_하한까지_여유가_없다' (32053737) panicked at src/../tests/support/idle-step-tests.rs:135:5:
margin=283.317541ms, at_least=283.333332ms
```

   측정 시작이 요청보다 약 15.8 µs 늦어, 원래 검사는 깨움 초과분이 이 15.8 µs 보다 커서만 통과했음을 보입니다.

2. 수정: 원래 검사의 `started`를 `pass` 앞으로 옮기고, 같은 임시 검사를 새 순서(`temp_margin_요청_앞에서_잰_시작은_하한까지_여유가_있다`)로 바꾸고, `이미_요청된…` 검사에 `assert!(!has_rested)`를 더하면서 대조 임시 검사 `temp_contrast_요청이_없으면_쉬었다고_돌려준다`(요청이 없으면 `idle_within`이 `true`)를 함께 실행 → `test result: ok. 10 passed; 0 failed`(0.51초).
3. 임시 검사 3개를 지움 → `rg -n "temp_" native/taide-native-app/tests/support` 0건(종료 1). 같은 명령 → `test result: ok. 8 passed; 0 failed; … 1489 filtered out; finished in 0.51s`.
4. 통합 검사: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir … --test lsp-recovery --test preview-web-http --test preview-web-lazy-host --test preview-web-media --test preview-web-refresh --test preview-web-served -- idle_step::tests --test-threads=2` → 종료 0, 실행 파일 6개 모두 `8 passed; 0 failed`.
5. 저우선순위 16-thread 앱 lib 전체 1회(4절과 같은 명령, 휴지통 검사 3개 `--skip`): 시작 직전 부하 평균 1.85 1.60 3.46, `test result: ok. 1497 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 351.58s`, real 352.82초, CPU 1620.93 + 112.23 = 1733.16초, 60초 경고 17개(단축키 감사 5, TS 7, unicode_links 2, git diff 2, settings 1, 4.4절의 같은 17개 안). `idle_step::tests` 8개가 이 실행 안에서 통과했습니다.

### 10.4 저우선순위 실패 비교 바로잡기

4.4절과 20-gates 문단은 고치기 전과 최종의 실패 "수"를 맞댔으나 실패한 검사가 서로 달랐습니다. 지금까지 적은 저우선순위 16-thread 앱 lib 전체 실행을 빌드별로 다시 모으면 다음과 같습니다(출처: 1/2 QA 3.1~3.4절, 이 문서 4.1~4.3절, 10.3절).

| 빌드 | 실행 수 | minimap 실패 | 그 밖의 실패 |
| --- | ---: | ---: | --- |
| 쉬지 않음: 고치기 전 `047344cc`(before-low16-1~3) | 3 | 0 | startup_tests 1, 끝나지 않은 검사 1(둘 다 before-low16-2) |
| 쉬지 않음: 1/2 맞비교 ab-yield-low16 | 1 | 1 | - |
| 쉬지 않음: 2/2 맞비교 ab-yield-low16 | 1 | 0 | - |
| 1/2 첫 도우미(`Notify` + `tokio::time::timeout`, 9곳, shared-low16-1~3) | 3 | 2 | file_command 1, git commit 1 |
| 1/2 최종 도우미(9곳, final-low16-1~3, instrumented-low16) | 4 | 2 | - |
| 174곳 모두 쉼(after-low16-1~3, final-low16-1~3) | 6 | 2 | - |
| 174곳 모두 쉼 + 이번 리뷰 반영(10.3절 5번) | 1 | 0 | - |

- 쉬지 않는 빌드 5회 가운데 minimap 실패 1회, 지금 모양의 도우미로 쉬는 빌드 11회 가운데 4회입니다. 표본이 작아 minimap 실패 빈도가 바꾼 뒤 늘었는지 확정하지 못했습니다. minimap 실패는 쉬지 않는 빌드에서도 났고 단언 바로 앞의 대기(`application-minimap-tests.rs` 43행 `settle`)는 바꾸지 않은 쉬지 않는 반복이며 실패 메시지는 기존 d4-overload-minimap(과부하에서 TextMate 줄당 시간 제한)과 같으므로, 쉼이 원인이라는 근거도 없습니다.
- 고치기 전의 실패(startup_tests 1건, 끝나지 않은 검사 1개)는 쉬는 빌드 11회에서 다시 나지 않았지만 쉬지 않는 빌드 5회 중 1회였던 일이라 이것도 줄었다고 단정하지 않습니다.
- 그래서 4.4절의 "줄거나 같음: 충족"을 "판정하지 못함"으로 고쳤습니다.

### 10.5 테스트 부채 보탬

- `Scene::until_diagnosed`(`application-settings-sections-tests.rs` 243행): 1/2 묶음 지시의 공유 도우미 목록에 따라 고정 5 ms `std::thread::sleep(POLL)`을 `idle(&self.context)`로 바꿨습니다(1/2 QA 5절 표 마지막 행). 앱이 즉시 다시 그리기를 요청하는 동안은 결정 1의 (가)대로 쉬지 않고 돌아오므로(4.3절 계측으로 호출의 약 60%) 이 반복은 전의 고정 5 ms 보다 더 자주 돌 수 있고, 같은 파일 `focus_editor_end`의 `sleep(POLL)`과 기준이 다릅니다. 되돌리지 않은 이유: 1/2 지시 목록에 든 도우미이고 결정 1의 쉼 규칙과 같으며 4절 측정은 이 상태로 했습니다. 남은 위험: 즉시 다시 그리기 상태에서 기다리는 settings 검사가 그동안 코어를 씀. 실행이 필요해지는 때: 8절 넷째 항목(즉시 다시 그리기 중 최소 간격)을 메인이 정할 때 함께 판단합니다.
- `editor-completion-supply-tests.rs` 444·499행: 두 검사의 runtime 은 `max_blocking_threads(1)`(406·460행)이라 `idle_async`의 쉼이 단어 worker 와 같은 blocking 스레드에서 차례로 돕니다. 지금은 두 검사 모두 `finish.send(())`(439·494행)로 blocker 를 먼저 풀고 대기 반복에 들어가 교착이 없습니다. 이 순서가 바뀌면 쉼이 blocker 뒤에서 상한 없이 기다립니다. 검사 안에 이 의존을 알리는 곳이 없습니다(코드 주석은 쓰지 않음). 실행이 필요해지는 때: 이 두 검사의 준비 순서를 바꿀 때.
- explorer `folder terminal session` 단계(`application-explorer-search-tests.rs` 694행, 5.2절에서 더한 재현 단계): PTY 연결(`attach_inner`)이 10초 안에 끝나야 통과합니다. 전에는 폴더 터미널 단계가 연결 완료를 기다리지 않았으므로, 3코어 CI 에서 spawn 이 매우 느리면 `phase=folder terminal session` 시간 초과라는 새 경로가 됩니다. 판정 함수 수정 자체는 탭 수 조건이 새 탭을 가려 주므로 그대로 둡니다. 실행이 필요해지는 때: CI 에서 이 phase 로 실패하면 spawn 시간부터 잽니다.
- 쉬는 줄이 없는 바쁜 대기 반복은 3.5절의 11곳입니다(8절 셋째 항목).

### 10.6 정적 검사

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0 |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …` | 종료 0, 이 crate 경고 없음 |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir … -- -D warnings` | 종료 0 |
| 같은 명령 `--features inspection` | 종료 0 |

- 앱 lib 통과 수: 이번 수정 전 1497(4.1절) → 수정 뒤 1497(10.3절 5번), 실패 0.
- 측정 로그는 저장소 밖(셸 도구의 출력 파일)에만 있고, 임시 검사 3개는 지웠습니다(10.3절 3번).

### 10.7 바꾼 파일(이번 수정)

- `native/taide-native-app/tests/support/idle-step-tests.rs`: `마지막_프레임이…` 검사의 `started` 위치 한 줄, `이미_요청된…` 검사의 `has_rested` 단언 두 줄
- `native/taide-native-app/tests/support/idle-step.rs`: `idle_within`의 반환 타입 `-> bool`과 `has_rested` 반환 한 줄(`idle`은 결과를 쓰지 않음)
- 문서: 이 QA(1·3.4·3.5·4.4·8절 고침, 10절), 1/2 QA 상단 안내, `docs/bug/2026-12-17-native-app-test-wait-busy-spin.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 2026-12-17 문단
