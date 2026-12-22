# 앱 crate 실제 App 검사의 대기 반복이 쉬지 않고 돌아(yield_now) 코어 하나씩을 계속 씀

> 작성일: 2026-12-17 묶음(작업 2026-12-21~22) · lane `fix-desktop-21` idle-step·apply-rest 묶음 · QA `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-idle-step.md`, `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md` · 출발점 `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-11-typescript.md` 11절 결정 항목 1번, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 12절

## 대상 파일

- 도우미: `native/taide-native-app/tests/support/idle-step.rs`(`idle`, `idle_async`, 상한 `IDLE_STEP_LIMIT = 10 ms`), 단위 검사 `tests/support/idle-step-tests.rs`, `src/lib.rs`의 `#[cfg(test)]` 모듈 선언
- 대기 반복: 앱 crate `src/*tests.rs`, `src/editor-view-state-sync.rs`의 `#[cfg(test)]` 모듈, `tests/*.rs`(도우미 호출 174곳 = `yield_now` 줄 173곳 + `Scene::until`의 `sleep(POLL)` 1곳, 파일별 목록은 apply-rest QA 3.2절과 idle-step QA 5절)
- 함께 고친 검사 결함: `native/taide-native-app/src/application-explorer-search-tests.rs` `active_terminal_cwd`

## 증상

- 실제 App 검사의 대기 도우미와 검사 본문의 대기 반복이 "프레임 한 번 → 조건 확인 → 제한 시간 단언 → `std::thread::yield_now()`(tokio 는 `tokio::task::yield_now().await`)"를 쉬지 않고 돌았습니다(`047344cc` 기준 69개 파일 179곳, 예: `application-auxiliary-window-tests.rs` 110-123 `step_until`). 기다리는 검사 하나가 코어 하나를 계속 써, 4-thread 게이트를 3코어 CI runner 에서 돌리면 실제로 일하는 작업(터미널 프로세스, 내장 TS 엔진, LSP mock, 파일 감시)과 CPU 를 다툰다는 가설이 `fix-desktop-11` 4·10·11절에서 나왔습니다.
- CI 실패 기록: run 49806129843(내장 TS 2건 `application-inlay-hints-tests.rs:106` 시간 초과), run 49814905849(context menu peek 닫힘 단언, explorer `phase=folder terminal`), run 49820915145(explorer `phase=file terminal`).

## 재현

- 도우미 단위 검사(`idle_step::tests`): 도우미 몸통을 원래 줄(`yield_now`)만 하게 둔 채 실행하면 "다시 그리기 요청이 없으면 상한만큼 쉰다", "다른 스레드의 요청이 쉬는 대기를 깨운다", "마지막 프레임이 요청한 지연에서 돌아온다", "egui context 가 없는 대기도 상한만큼 쉰다"가 `rested=416ns, at_least=10ms` 같은 값으로 실패합니다(1/2 QA 7절 `1 passed; 5 failed`, 2/2 QA 3.1절 `6 passed; 2 failed`).
- 앱 lib 전체에서의 크기: 최종 도우미와 같은 시간대에 도우미 몸통만 `yield_now`로 바꾼 빌드를 맞비교(2/2 QA 4.3절).

## 원인

대기 반복이 다음 프레임을 돌리기 전에 쉬지 않았습니다. `yield_now`는 다른 스레드가 기다리지 않으면 바로 돌아오므로, 조건을 만드는 일이 다른 스레드·프로세스에서 끝날 때까지 검사 스레드가 프레임을 연달아 돌리며 코어를 씁니다.

## 해결

- 메인 채택 결정 1~5대로 쉬는 도우미를 한 곳에 두었습니다. 쉼은 (가) 앱의 다시 그리기 요청(검사가 가진 `egui::Context`에 `set_request_repaint_callback`을 설치해 받음), (나) 마지막 프레임이 요청한 지연, (다) `IDLE_STEP_LIMIT = 10 ms` 가운데 가장 이른 것에서 끝납니다. egui context 가 없는 대기는 (다)만 씁니다. macOS 타이머 여유 때문에 쉼을 100 µs 조각으로 기다리고, tokio 도우미는 blocking pool 에서 같은 쉼을 기다립니다(1/2 QA 4.2절).
- `yield_now` 대기 반복 173곳과 `Scene::until`의 `sleep(POLL)` 1곳(도우미 호출 174곳)의 쉬는 줄만 도우미 호출로 바꿨고 대기 조건·제한 시간·단언·실패 메시지는 그대로입니다. 정해진 횟수 반복 1곳, 한 번 양보로 순서·탐침을 보는 곳 5곳은 뜻이 달라져 남겼습니다(2/2 QA 3.4절).
- 제품 코드는 바꾸지 않았습니다.

## 측정

| 측정 | 고치기 전 | 최종 | 같은 시간대 맞비교(쉬지 않음 → 최종) |
| --- | --- | --- | --- |
| 앱 lib 보통 4-thread, CPU 평균 | 522.75초 | 476.06초(-8.9%) | 509.72 → 476.06초(-6.6%) |
| 앱 lib 보통 4-thread, finished in 평균 | 164.83초 | 160.41초 | 159.44 → 160.41초 |
| 앱 lib 보통 4-thread, 실패 | 0 / 3회 | 0 / 3회 | 0 → 0 |
| 앱 lib 저우선순위 16-thread, CPU 평균 | 1465.17초(끝난 2회) | 1739.05초 | 1754.93 → 1739.05초(-0.9%) |
| 앱 lib 저우선순위 16-thread, 실패 | 1건 + 끝나지 않은 검사 1개 / 3회 | 1건(minimap 과부하 흔들림) / 3회 | 0 → 0~1 |
| 내장 TS 30회, CPU | 1559.6초 | 1319.68초(-15.4%) | - |

- 저우선순위 실패는 고치기 전(startup_tests 1, 끝나지 않은 검사 1, minimap 0)과 최종(minimap 1)의 실패한 검사가 달라 수로 비교할 수 없고, minimap 실패 빈도가 바꾼 뒤 늘었는지도 표본이 작아 확정하지 못했습니다(apply-rest QA 10.4절).
- 고치기 전과 최종의 저우선순위 CPU 차이는 측정 시간대의 기계 상태이고(같은 시간대 맞비교로 확인), 저우선순위에서는 쉼의 효과가 흔들림 수준입니다.
- 계측(2/2 QA 4.3절): 앱 lib 전체의 대기 반복은 합쳐 1만~1.5만 번만 돌고 쉰 시간 합계가 33.5초입니다. 바쁜 대기가 앱 lib CPU 에서 차지하던 몫이 약 7~9%(맞비교 33.7초, 고치기 전 평균 대비 46.7초)였고, 그만큼 줄었습니다. 호출의 약 60%는 앱이 이미 즉시 다시 그리기를 요청해 쉬지 않았습니다.

## 함께 찾은 검사 결함(CI explorer 시간 초과)

- `explorer_search_tests::실제_app_터미널에서_열기는_…`의 'folder terminal'·'file terminal' 대기 조건이 쓰는 `active_terminal_cwd`가 `session_id.is_empty()`인 터미널 탭만 인정했습니다. PTY spawn 이 끝나면 비동기 task 가 탭에 session 을 붙이므로(`terminal_tabs.rs` `attach_inner`) 조건은 "탭 생성 뒤 spawn 완료 전"의 짧은 구간에서만 참이고, 검사 스레드가 그 구간을 놓치면 다시 참이 되지 않아 10초 뒤 시간 초과합니다. 셸 시작 속도와는 무관합니다.
- 재현: spawn 완료(session 이 붙음)를 기다린 뒤 같은 판정 함수로 단언하는 단계를 더하면 2회 모두 `left: None`으로 실패. 수정: 조건을 `TabKind::Terminal { cwd, .. } => cwd.clone()`로(새 탭 여부는 앞의 탭 수 조건이 가림). 수정 뒤 통과(2/2 QA 5.2절).

## 남은 위험

- 3코어 CI 에서의 효과는 로컬에서 직접 재지 못했습니다. 계측상 대기 반복의 몫이 작아, 남은 CI 시간 초과는 검사마다 원인(짧은 구간에서만 참인 조건 등)을 가려야 합니다.
- context menu peek 닫힘 단언(CI run 49814905849)은 로컬 15회에서 재현하지 못해 고치지 않았습니다.
- 쉬는 줄이 없는 대기 반복 11곳(2/2 QA 3.5절)은 바꾸지 않았습니다.
- 도우미 단위 검사 `마지막_프레임이_요청한_지연이_상한보다_짧으면_그_지연에서_돌아온다`는 측정 시작을 요청 뒤에 잡아 하한 단언에 여유가 없었습니다(결정적 재현 `margin=283.317541ms, at_least=283.333332ms`). 측정 시작을 요청 앞으로 옮겨 고쳤습니다(apply-rest QA 10.2·10.3절).
- 앱이 매 프레임 즉시 다시 그리기를 요청하는 동안은 결정 1의 (가)대로 쉬지 않고 돕니다.
- `taskpolicy -b` 저우선순위는 타이머 여유가 커서(10 ms 쉼이 조각 대기로도 13~16 ms) 쉬는 검사에 불리합니다. CI 는 보통 우선순위입니다.
- 갱신(2026-12-22, `fix-desktop-23`): 쉬는 줄이 없는 대기 반복 11곳에 같은 도우미를 넣었고, context menu peek 닫힘 단언은 주입으로 재현해 검사 대기를 고쳤습니다(`docs/quality-assurance/2026-12-22-native-lane-fix-desktop-23-flaky-tests.md` 3·5절, `docs/bug/2026-12-22-native-app-test-flake-peek-close-stale-window-layout.md`).
