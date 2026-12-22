# 앱 검사 터미널 실행 peek 닫힘 단언이 창의 shell snapshot 이 host 배치보다 늦을 때 실패함

> 작성일: 2026-12-22 · lane `fix-desktop-23` flaky-tests 묶음 · QA `docs/quality-assurance/2026-12-22-native-lane-fix-desktop-23-flaky-tests.md` 5절 · 앞선 기록 `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md` 5·8절, `docs/bug/2026-12-17-native-app-test-wait-busy-spin.md`

## 대상 파일

- 검사: `native/taide-native-app/src/application-context-menu-tests.rs` `실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다`, 새 도우미 `settle_layout`

## 증상

- CI run 49814905849 에서 `terminal peek closes the owner peek` 단언이 실패했습니다(`editor_locations.current(owner)` 가 아직 있음). 로컬 앱 lib 전체 15회(fix-desktop-21)에서는 재현하지 못했습니다.

## 재현

- 터미널 실행이 만든 host 의 layout 배치(revision 6)가 창의 controller snapshot(revision 5)에 늦게 도착하도록 주입하면(임시, 지움) 같은 단언이 실패합니다.
- 갱신(2026-12-22, 원래 기기): 검사 코드만 임시로 바꿔 다시 재현했습니다. 둘째 반복의 `run_terminal_command` 앞에서 `set_before_mutation` 을 붙잡는 capture 와 `ShellMutation::FocusSlot` 으로 shell controller worker 를 세우면(`application-ipc-sync-tests.rs` `hold_shell_snapshot` 과 같은 방식) `ui(revision, owner pane active)=Some((6, Some("current.rs"))); host(revision, owner pane active)=Some((7, Some("Terminal")))` 로 실패하고, 출력 대기 뒤 놓아주고 `settle_layout` 을 부르면 통과합니다. 첫 반복은 새 터미널 탭의 session 이 창이 그 layout 을 본 뒤에야 붙어 출력 대기 단계에서 멈추므로, 이 경쟁은 기존 터미널 session 을 다시 쓰는 반복에서만 생깁니다(QA 11.1절).

## 원인

- 터미널 실행은 host 가 mutation 잠금 아래에서 터미널 대상 탭을 열어 layout 을 확정한 뒤(`editor-context-menu.rs` `terminal_target`) 창에 대상을 답하고, 창이 그 대상에 본문을 씁니다. 그래서 터미널 출력이 늘었을 때 host 의 layout 은 이미 확정됐지만, 창의 shell snapshot 이 그 배치를 받는 것은 비동기입니다.
- 검사는 터미널 출력이 늘어날 때까지만 기다리고 바로 owner peek 닫힘을 단언했습니다. 창이 아직 앞 revision 의 layout 을 그리는 동안에는 owner peek 를 닫는 프레임이 오지 않았으므로 단언이 늦은 snapshot 에 기댔습니다(검사 결함). 제품은 snapshot 이 도착한 프레임에서 peek 를 닫습니다.

## 해결

- 단언 앞에 `settle_layout` 을 두었습니다: host(`services.state.layouts`)의 확정 revision 을 읽고, 창의 `controller.snapshot()` 이 그 revision 이상을 보여 줄 때까지 기존 `wait` 도우미(같은 제한 시간)로 기다린 뒤 한 프레임을 그립니다.
- 같은 주입에서 통과합니다. 단언과 진단 메시지(ui·host revision, owner pane 활성 탭)는 그대로입니다.

## 남은 위험

- CI 실패 실행이 이 경로였는지는 그 실행에 revision 값이 없어 실측하지 못했습니다. 다시 실패하면 진단 메시지의 ui·host revision 으로 갈래를 가립니다.
