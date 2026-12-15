# 열고 이동 검사: 열기 제출 뒤 한 번 더 그린 paint가 대상 문서 적재를 제출해 그 응답이 mutation 잠금을 쥔다

- 날짜: 2026-12-15
- 대상 검사(`application-open-and-go-tests.rs`): `실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다`, `실제_정의_이동은_응답_적용_전에_대상_탭이_닫히면_이동을_버리고_원본_탭을_보존한다`, `실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_탭과_포커스를_그대로_두고_대상_탭을_다시_열면_정의로_이동한다`(이 lane의 새 검사), 같은 대기를 쓰는 `실제_정의_이동의_열기가_잠금을_기다리는_동안_…`
- 처음 관찰: fix-desktop-9 remaining 묶음 16-thread 앱 lib 전체 실행 4·5(`application-open-and-go-tests.rs:233:13: mutation lock after open: Elapsed(()); pending_replies=Some(2)`), 실행 6(`:796:5: assertion failed: has_focus(context, source)`), 4-thread 반복(`:101:5: phase=destination closed`)
- 분류: 검사 결함(원인 유형 (다)·(아)의 결합: 열기 제출 뒤 응답 전에 그린 프레임이 비동기 적재를 시작하고, 프레임을 멈춘 동안 그 응답이 잠금을 쥠). 제품 동작은 원본과 같습니다.
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-remaining.md` 2.1절

## 원인

- F12의 '열고 이동'은 logic의 `consume_location_model`(`domains/editor.rs` 3347행 부근, `begin_open` 3452행)이 host 열기를 제출합니다. 검사는 그 제출을 `wait`(logic → paint → 조건 확인)로 기다린 뒤 프레임을 멈추고(`settle_without_frames`) host 열기 완료를 기다립니다.
- UI 스냅샷은 host가 layout을 쓰고 publish한 직후 controller 작업이 잠금 아래 다시 읽어 곧 싣습니다(임시 검사: 응답 소비 없이 paint 한 번만 해도 `snapshot_has_destination=true`). 바로 보는 것이 아니라 비동기로 따라잡는다는 점은 뒤에 찾은 새 검사 포커스 실패의 원인입니다(`docs/bug/2026-12-15-native-app-test-flake-open-and-go-stale-shell-snapshot.md`, 2026-12-15 리뷰 반영에서 정정). 그래서 제출한 logic 뒤의 같은 반복 paint 전에 host 열기가 끝나면, 그 paint가 대상 탭을 그리고 `load_files`로 대상 문서 적재(`OpenDocument`)를 제출합니다(`application.rs` 1694·1975·2166행, `domains/editor.rs` 5923~5934행). 조건(`session.model.is_some()`)은 응답 소비 전이라 여전히 참이므로 대기가 끝납니다.
- 적재 응답 `PreparedDocument`는 logic이 소비할 때까지 mutation 잠금 guard를 쥡니다(`native/taide-native-ui/src/document_admission.rs` 11~17행). 검사가 프레임을 멈춘 채 잠금을 기다리면(`activate_after_open`) 10초 뒤 `Elapsed`, paint만 도는 대기(`paint_until("destination closed")`)는 host 탭 닫기가 잠금을 못 얻어 시간 초과입니다. 잠금 순서가 반대로 풀리면 대상 탭이 그려진 프레임에 원본 본문이 그려지지 않아 egui가 원본 본문 포커스를 놓고, 원본이 다시 그려져도 포커스를 다시 요청하지 않아 새 검사의 포커스 단언이 실패할 수 있습니다. 다만 이 수정 뒤에도(16-thread 실행 7) 포커스 단언 실패가 남았고, 그 원인은 이 경로가 아니라 셸 스냅샷 지연이었습니다(`docs/bug/2026-12-15-native-app-test-flake-open-and-go-stale-shell-snapshot.md`).
- 부하에서만 드러난 이유: host 열기가 제출 직후의 한 paint 안에 끝나야 합니다.

## 재현(결정적, 임시 검사 지움)

열기 뒤·응답 앞 흐름에서 프레임 없이 host 열기 완료를 기다린 뒤 logic 없이 paint 한 번(부하에서 그 paint가 열기 뒤에 온 순서)을 넣고 `activate_after_open`: `DIAG after one paint without logic: loading=1 snapshot_has_destination=true`, `panicked at src/domains/../application-open-and-go-tests.rs:233:13: mutation lock after open: Elapsed(()); pending_replies=Some(3); loading=1; pending_observations={}; observing={}; tasks=11`(`0 passed; 1 failed; … finished in 10.77s`). 실행 4·5와 같은 줄·메시지입니다.

## 해결(검사 파일만)

- 새 helper `wait_before_paint`: 매 반복 logic 뒤에 조건을 보고 참이면 그 뒤 paint 없이 돌아옵니다. 열기 제출은 logic에서 일어나므로, 제출한 logic 다음 paint가 생기지 않아 대상 탭이 그려질 틈이 없습니다. "definition open submitted" 대기 네 곳을 이 helper로 바꿨습니다(처음 시도한 logic만 도는 대기는 F12 뒤 정의 요청에 paint가 필요해 `phase=definition open submitted`로 실패해 버림).
- `settle_without_frames`의 전제 단언에 "문서 적재 없음"(`editor_state.loading.is_empty()`)을 더했습니다. 같은 순서가 다시 생기면 10초 잠금 대기나 포커스 단언 대신 원인을 적은 메시지로 바로 실패합니다.
- `activate_after_open`의 실패 메시지에 `loading`, 파일 관찰, task 수를 더했습니다(대기 시간·조건 그대로).
- 새 검사의 두 번째 활성화(응답 소비 뒤 사용자가 대상 탭을 다시 엶)는 순서 주입이 아니라서 프레임을 돌리며 잠금을 얻습니다(`acquire_mutation`).

## 남은 위험

- 같은 모양(제출 → 응답 앞에 프레임을 멈춤)의 다른 흐름은 제출이 paint 안에서 일어나 해당 없습니다(peek F4, `#` 심볼 Enter, 문서 링크·breadcrumb host 명령 직접 제출, F8).
