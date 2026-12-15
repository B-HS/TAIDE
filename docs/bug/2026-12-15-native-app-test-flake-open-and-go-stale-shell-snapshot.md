# 열고 이동 검사: 사용자가 원본 탭으로 돌아간 revision을 셸 스냅샷이 아직 싣지 않은 채 프레임이 돌아 원본 포커스를 놓친다

- 날짜: 2026-12-15
- 대상 검사(`native/taide-native-app/src/application-open-and-go-tests.rs`): `open_and_go_tests::실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_탭과_포커스를_그대로_두고_대상_탭을_다시_열면_정의로_이동한다`(fix-desktop-9 remaining 묶음의 새 검사 (2))
- 처음 관찰: fix-desktop-9 remaining 묶음 16-thread 앱 lib 전체 실행 6(`:796:5`)·7(`:820:5`) `assertion failed: has_focus(context, source)`. 4-thread 전체와 단독 반복에서는 실패하지 않음.
- 분류: 검사 결함(원인 유형 (마) 낡은 스냅샷의 변형: 검사가 host 상태만 기다리고, UI가 그리는 셸 스냅샷이 그 상태를 따라잡기 전에 프레임을 돌림). 제품 동작은 원본과 같습니다.
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-remaining.md` 10절

## 원인

- UI가 그리는 layout은 host 상태(`services.state.layouts`)가 아니라 셸 스냅샷(`ShellController::snapshot`, `native/taide-native-ui/src/controller.rs` 127~150행)입니다. 스냅샷은 controller 작업이 이벤트 알림(`NativeShellEvents::publish` → `refresh.notify_one`, 같은 파일 30~33행)을 받을 때마다 `ShellSnapshot::read`로 다시 읽어 보냅니다(같은 파일 87~90행). `ShellSnapshot::read`는 mutation 잠금을 얻은 뒤 읽습니다(`native/taide-native-ui/src/snapshot.rs` 22~35행).
- 검사 순서: F12 → 열기 제출(프레임 멈춤) → host 열기가 대상 탭을 활성으로 쓴 revision N(대상 탭 활성)을 확인 → 잠금 아래 원본 탭 활성화(revision N+1) → 응답을 소비하며 프레임(logic+paint) → 원본 본문 포커스 단언.
- host 열기가 N을 publish하면 controller 작업이 깨어 잠금을 기다립니다. 작업이 검사보다 먼저 잠금을 얻으면 스냅샷 N(대상 탭 활성)이 나가고, 검사의 N+1 알림을 받아 다시 읽기 전에 검사가 첫 프레임을 그리면 그 프레임은 대상 탭을 그리고 원본 본문을 그리지 않습니다. 작업이 N도 읽기 전이면 응답 소비(`domains/editor.rs` 911~957행)의 `controller.apply_layouts`가 응답의 layout N을 셸 스냅샷(N-1)보다 새것으로 보고 덧씌워 같은 결과가 됩니다(비교 대상이 host 상태가 아니라 셸 스냅샷, `controller.rs` 152~168행).
- egui는 앞 프레임에 포커스를 가진 위젯이 이번 프레임에 그려지지 않으면 포커스를 지웁니다(`native/vendor/egui-input/src/memory/mod.rs` 643~650행). 원본 탭이 다시 그려져도 편집기 첫 포커스 규칙(`domains/editor.rs` 6835~6839행, 이미 포커스한 (pane, tab)이면 다시 요청하지 않음)에서 `editor_state.focused`가 원본 (pane, tab) 그대로라 포커스를 다시 요청하지 않고, 검사의 활성화는 클릭이 아니라 다른 포커스 요청도 없습니다. 그래서 단언 시점에 egui 포커스가 없습니다(실패 실행과 재현 2의 출력 `editor_focused=Some((<pane>, <원본 탭>)) memory_focused=None`).
- 부하에서만 드러난 이유: 부하가 없으면 controller 작업이 N+1 알림 뒤 곧바로 다시 읽어, 검사의 첫 logic(응답 소비)과 paint보다 먼저 스냅샷 N+1이 나갑니다.

## 실패 실행에서 실측(임시 진단, 지움)

검사 (2)의 포커스 단언 메시지에 프레임 직전 셸 스냅샷(revision, 활성 탭), 대기 각 반복 뒤 셸 스냅샷과 포커스, `editor_state.focused`, egui `memory.focused()`를 넣고 16-thread 앱 lib 전체(저우선순위)를 돌렸습니다. 결과 `test result: FAILED. 1370 passed; 16 failed; … finished in 218.27s`에서 이 검사가 실패했고 메시지는 `host_revision=5 before_frames=(Some(4), Some(<대상 탭>)) frames=[((Some(5), Some(<원본 탭>)), false)] editor_focused=Some((<pane>, <원본 탭>)) memory_focused=None`입니다. 프레임을 다시 돌리기 직전 셸 스냅샷은 host보다 한 revision 뒤(대상 탭 활성)였고, 응답을 소비한 첫 반복 뒤에는 스냅샷이 따라잡았지만 원본 포커스는 이미 없었습니다. 첫 프레임의 paint가 revision 4를 읽었다는 것 자체는 프레임 안이라 직접 찍지 못했고, 같은 모양을 아래 재현 2가 결정적으로 만듭니다.

## 원본과 비교

원본 프런트엔드는 layout을 돌려주는 응답을 캐시 revision보다 새것일 때만 쓰고(`applyFreshLayout`, `src/entities/layout/layout.query.ts` 66~71행), 다른 출처의 변경은 `layout:changed` 이벤트 뒤 다시 읽어(`src/app/providers/ipc-sync-provider.tsx` 78~96행) 캐시에 반영하므로, 받는 순서대로 그립니다. host가 대상 탭을 활성으로 만든 revision이 사용자의 되돌림보다 먼저 프런트엔드에 닿으면 그 탭이 잠깐 보이고 원본 Monaco는 숨겨집니다. native가 중간 revision을 한 프레임 그리는 것은 원본과 같은 동작이며, 검사가 단언하려는 경우("대상 탭이 그려지기 전에 사용자가 원본으로 돌아감")는 UI가 중간 revision을 그리지 않았다는 전제가 필요합니다. 그래서 제품을 바꾸지 않고 검사의 전제를 고칩니다.

## 재현(결정적, 임시 검사·주입 지움)

1. 임시 검사 `diag_source_focus_after_stale_ui_snapshot`: 검사 (2)와 같은 흐름에서 프레임 없이 셸 스냅샷이 대상 탭(N)을 싣기를 기다린 뒤, 잠금을 쥔 채 원본 탭을 활성화(N+1)하고 잠금을 놓지 않은 채(controller 작업이 N+1을 읽지 못함) 응답 소비까지 프레임, 잠금을 놓고 스냅샷이 원본을 실을 때까지 프레임 → `DIAG held: host_revision=5 ui=(Some(4), Some(<대상 탭>)) focus=true`, `DIAG after reply: ui=(Some(4), Some(<대상 탭>)) focus=false editor_focused=Some((<pane>, <대상 탭>))`, `DIAG after the source is shown again: focus=false … memory_focused=None`, `panicked at src/domains/../application-open-and-go-tests.rs:867:5: assertion failed: has_focus(context, source)`(`test result: FAILED. 1 passed; 1 failed; … 1385 filtered out; finished in 0.83s`, 통과 1은 같은 실행의 검사 (2)).
2. 실제 검사 (2)에 주입: 원본 탭 활성화를 잠금을 쥔 채 하고 그 잠금을 300 ms 뒤에 놓는 task에 넘김(controller 작업이 그동안 N+1을 읽지 못함). 고치기 전과 고친 뒤 결과는 QA 10절.

## 해결(검사 파일만)

원본 탭 활성화 뒤, 프레임을 돌리기 전에 셸 스냅샷이 host와 같은 revision에서 원본 탭을 활성으로 싣기를 프레임 없이 기다립니다(`settle_without_frames` + `shell_snapshot_shows`). 이 대기 뒤에는 첫 프레임이 원본 탭을 그리고, 응답의 layout은 스냅샷보다 오래되어 `apply_layouts`가 건너뜁니다. 대기 시간·단언은 바꾸지 않았습니다.

## 남은 위험

- 같은 모양("host 상태를 바꾼 뒤 프레임을 돌리기 전에 UI가 그 상태를 그렸다고 전제")은 이 파일의 다른 검사에서 포커스·활성 탭 단언이 없는 곳(대상 탭을 다시 활성화하는 경우)이라 결과가 같습니다. 다른 파일에서 `activate_holding_lock` 같은 host 직접 변이 뒤 바로 UI 단언을 하는 검사가 생기면 같은 대기가 필요합니다.
