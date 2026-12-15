# 과부하(16-thread) 실행에서만 실패한 앱 검사의 원인

- 날짜: 2026-12-14(작업 2026-12-15)
- 대상 검사: `markdown_tests::실제_markdown_두_뷰는_…`, `editor_boundary_tests::실제_app은_팔레트_그리기_panic을_…`, `file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`, `claude_history_tests::실제_app_claude_diff_revert_block은_…`, `minimap_tests::실제_app_ts_파일의_mark와_region은_…`, `typescript_tests` 13개
- 처음 관찰: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md` 5절, `…-flaky-editor.md` 5.1절, `…-fix-desktop-4-exit.md` 5절
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md`

## 검사 결함(고침)

### markdown 미리보기 갱신 대기

- 증상: `src/editor-markdown.rs:193:9: assertion failed: source.pending.is_some()`. 실패 지점은 제품 파일이지만 `#[cfg(test)]` 검사 도우미 `State::expire_update`의 전제 단언입니다. 제품의 미리보기 갱신 단언이 깨진 것이 아닙니다.
- 원인: 편집 프레임에서 왼쪽(먼저 그리는) pane은 편집 전 문서로 `prepare`하고, 편집이 들어간 오른쪽 pane은 같은 프레임에서 새 revision을 보고 대기(`pending`)를 겁니다. 검사는 다음 프레임을 그린 뒤 두 pane의 대기를 앞당겼는데, 두 프레임 사이가 `UPDATE_DELAY`(200 ms)를 넘으면 오른쪽 pane은 그 프레임에서 이미 정상 갱신을 마쳐 대기가 비어 있습니다.
- 수정: 편집 프레임 직후 편집한 pane의 대기를 먼저 앞당겨 그리고, 그 프레임에서 대기를 건 나머지 pane을 이어서 앞당깁니다(`render_later_pane_edit`). 프레임 사이 시간과 무관합니다.

### 팔레트 그리기 panic 검사의 toast 수명

- 증상: `application-editor-boundary-tests.rs:935:5: assertion failed: !application.toasts.inspection().is_empty()`.
- 원인: 검사가 띄운 오류 toast는 `LIFETIME`(4,000 ms) 뒤 닫힙니다(`taide-native-ui/src/toast.rs`). toast가 보인 뒤 팔레트 열기와 fallback 프레임이 부하에서 4초를 넘기면 재시도 전에 toast가 이미 닫혀, "재시도가 toast를 비운다"를 확인할 수 없게 됩니다.
- 수정: toast를 띄운 직후 sonner 단축키 Alt+T(`toast.rs` 767행, 원본 sonner `hotkey` 기본값)로 toaster를 펼쳐 수명 타이머를 멈춥니다(`paused = expanded || …`). 펼친 상태는 fallback 동안 유지됩니다.

### 거절 캐시 검사와 파일 감시자

- 증상: `application-file-loading-tests.rs:176:5: assertion failed: application.editor_state.refused.contains(&fixture.peek_path)`.
- 원인: 검사는 앱이 뜬 뒤 `peek.rs`를 바이너리로 덮어쓰고, 시작 때 감시자 복원도 비동기로 진행됩니다. 감시자 이벤트(쓰기의 `FsChanged`는 debounce 300 ms 뒤, 복원 직후의 `FsRescanRequired`)가 거절 캐시가 생긴 뒤에 도착하면 `reconcile_previews`(`domains/preview.rs`)가 정상 동작으로 그 경로(또는 프로젝트 전체)의 거절 캐시를 지웁니다. 그 프레임이 첫 탭 닫기와 단언 사이에 오면 단언이 실패합니다. 제품은 지운 뒤 탭을 다시 그리며 다시 읽어 거절하므로 제품 결함이 아닙니다.
- 수정: 검사는 파일 변경을 직접 `FsChanged`로 publish하므로, 시작 관찰이 끝나기를 기다리고(`settle_startup_observations`) 그 프로젝트의 감시자를 떼어 정지가 끝날 때까지(`watcher_stops.wait_for_idle`) 기다린 뒤에 바이너리를 씁니다.
- 남은 위험(2026-12-15 리뷰 반영, 판정 partial): 복원은 감시자를 넣고 잠금을 놓은 뒤 `FsRescanRequired`를 publish합니다(`projects.rs` 78~84·177행). 그 사이 복원 스레드가 밀려나 있으면 `settle_startup_observations`가 지나간 뒤 rescan이 늦게 와 같은 실패가 날 수 있습니다. 복원 완료 신호가 없어 검사만으로 닫지 못했고, 제품 쪽 신호 확보가 후속 항목입니다. 같은 경합이 `open_and_go_tests`에도 있습니다(`docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md` 11.5절).

### claude diff 되돌리기 검사의 두 번 누름

- 증상: `application-git-base-tests.rs: phase=cursor hunk button`(대기 초과).
- 원인: 편집기 포인터(`taide-native-ui/src/editor-pointer.rs` 382~389행)는 같은 편집기에서 egui 입력 시각 기준 `max_double_click_delay`(0.3초) 안, `max_click_dist` 안의 두 번째 누름을 두 번 누름으로 셉니다. 검사 프레임은 `RawInput.time`이 없어 egui 시각이 프레임마다 1/60초씩만 흐릅니다. 두 번째 되돌리기는 첫 번째와 같은 `GAMMA` 위치를 누르는데, 부하에서는 그 사이 대기들이 적은 프레임 수로 끝나 egui 시각 차이가 0.3초보다 작아지고, 누름이 단어 선택(`anchor=13, head=18`)이 되어 gutter가 "Revert Block" 대신 "Revert Selection"을 보였습니다.
- 수정: 누르기 전에 egui 시각으로 마지막 누름부터 두 번 누름 간격이 지날 때까지 프레임을 그립니다.
- 범위(2026-12-15 리뷰 반영): 이 수정이 닫는 것은 `phase=cursor hunk button`입니다. 앞 묶음(exit)의 경합 재현에서 본 `phase=reverted`는 "Revert Block"을 찾아 누른 뒤의 단계라 두 번 누름(선택이 생기면 gutter는 "Revert Selection"만 보임)으로 설명되지 않고, 원인 미확인 부채로 남습니다(`docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 9절).

## 제품이 부하에서 그만큼 걸림(결정 필요, 고치지 않음)

- minimap: TextMate 줄 토큰화의 줄당 시간 제한(500 ms)이 과부하에서 걸려(16-thread 진단 실행에서 첫 줄들이 520~920 ms 뒤 멈춤 기록), 멈춘 지점의 rule stack이 다음 줄로 넘어가 `const a = "MARK: X";` 줄 전체가 주석으로 분류됩니다. 원본(`@shikijs/monaco` `tokenizeTimeLimit = 500`, 멈춰도 `endState: result.ruleStack`)과 같은 동작입니다.
- TypeScript 내장 서비스: JavaScriptCore 엔진 시작이 과부하에서 1.5~2.5초, 그 뒤 첫 진단 응답이 약 19.8초 걸렸습니다(응답은 검사 실패 뒤 `ok=true`로 도착). 끝내 오지 않는 경로는 아닙니다.
