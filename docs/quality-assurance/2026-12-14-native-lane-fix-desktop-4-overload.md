# fix-desktop-4 lane 3/3 (overload): 부하에서만 실패한 앱 검사

- 날짜: 2026-12-14(작업 2026-12-15)
- worktree: `TAIDE-lanes/fix-desktop-4`(브랜치 `lane/fix-desktop-4`), cargo target `TAIDE-lanes/targets/fix-desktop-4`. 앞 두 묶음(exit, navigation)의 미커밋 변경을 유지한 채 이어서 작업했습니다. 이 묶음을 처음 맡은 실행이 남긴 미완성 변경(markdown 도우미, 팔레트 검사의 Alt+T, shell·claude 검사의 진단 메시지)을 이어받아 아래 근거로 판정하고, claude 진단은 원인을 찾은 뒤 지웠습니다.
- 대상 ID: d4-shell-layout, d4-overload-typescript, d4-overload-minimap, d4-overload-palette-panic, d4-overload-markdown, d4-overload-claude-history, d4-overload-reject-cache
- 출발점: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md` 4·5절, `…-flaky-editor.md` 5.1절, 앞 묶음 `…-fix-desktop-4-exit.md` 5절·8절, `…-fix-desktop-4-navigation.md` 6절.
- 원인 기록: `docs/bug/2026-12-14-native-app-test-flake-overload.md`(검사 결함 넷, 결정이 필요한 제품 지연 둘).
- 기능표 행 대상이 아니므로 판정은 아래 표로 적습니다. 기능표는 근거가 바뀐 행이 없어 고치지 않았습니다.

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 검사 |
| --- | --- | --- | --- | --- |
| d4-overload-markdown | fixed | 검사 결함(검사 도우미의 전제 단언이 프레임 사이 시간에 달림). 제품 단언 아님 | `application-markdown-tests.rs`(`render_later_pane_edit`) | `markdown_tests::실제_markdown_두_뷰는_토글과_본문_미리보기_scroll을_분리하고_mirror_undo를_공유한다` |
| d4-overload-palette-panic | fixed | 검사 결함(toast 수명 4초 안에 fallback까지 간다고 가정) | `application-editor-boundary-tests.rs`(Alt+T로 toaster 펼침) | `editor_boundary_tests::실제_app은_팔레트_그리기_panic을_창_전체_fallback으로_바꾸고_그_pass_명령을_버리며_fallback_동안_toast와_단축키를_멈추고_재시도로_복귀한다` |
| d4-overload-reject-cache | partial(리뷰 반영, 10절) | 검사 결함(실제 파일 감시자 이벤트가 늦게 와 거절 캐시를 정상 무효화) | `application-file-loading-tests.rs` | `file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`. 남은 것: 시작 복원 rescan의 늦은 publish 경합(9절 마지막에서 둘째 항목) |
| d4-overload-claude-history | fixed | 검사 결함(같은 자리 두 누름이 egui 프레임 시각으로 두 번 누름이 되어 단어 선택) | `application-git-claude-history-tests.rs` | `claude_history_tests::실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다`. 닫는 단계는 `phase=cursor hunk button`이고 exit 묶음의 `phase=reverted`는 닫지 않음(10절) |
| d4-overload-minimap | deferred | 제품이 원본과 같은 TextMate 줄당 시간 제한(500 ms)을 과부하에서 넘김. 원인 확인, 수정은 결정 필요 | 없음 | 4.1절 |
| d4-overload-typescript | deferred | 내장 TS 서비스(JavaScriptCore)가 과부하에서 약 20배 느려 응답이 대기 시간(10초) 뒤 도착. 끝내 오지 않는 경로 아님 | 없음 | 4.2절 |
| d4-shell-layout | deferred | 로컬 재현 안 됨. 후보 주입 다섯 중 "끌기 이동 프레임의 입력 차단"만 같은 메시지를 냄. 이 검사에서 그 차단이 켜질 경로는 찾지 못함 | `application-shell-layout-tests.rs`(실패 메시지 진단만) | 5절 |

## 2. 결정적 재현(임시 지연·주입, 모두 지움)

명령: `cargo test --quiet --manifest-path <앱> --lib --locked --offline --target-dir <lane target> -- --test-threads=2 <검사 이름 일부>`

| 검사 | 주입 | 고치기 전 코드 | 고친 코드 |
| --- | --- | --- | --- |
| markdown 두 뷰 | 붙여넣기·undo 프레임 뒤 `UPDATE_DELAY`(200 ms)보다 긴 250 ms 대기 | `panicked at src/editor-markdown.rs:193:9: assertion failed: source.pending.is_some()`(부하 실패와 같은 메시지) | 통과 |
| 팔레트 그리기 panic | toast가 보인 뒤 toast `LIFETIME`(4,000 ms)보다 긴 4,300 ms 대기 | `panicked at src/domains/../application-editor-boundary-tests.rs:935:5: assertion failed: !application.toasts.inspection().is_empty()`(같은 메시지) | 통과 |
| 거절 캐시 | 첫 탭 닫기 요청 직후 그 프로젝트의 `FsRescanRequired` publish(늦게 온 감시자 rescan 대신) | `panicked at src/application-file-loading-tests.rs:182:5`(주입 6줄로 176→182행) `assertion failed: application.editor_state.refused.contains(&fixture.peek_path)`(같은 메시지) | 고친 검사는 실제 감시자를 떼므로 이 합성 publish와 무관합니다. 고친 검사 통과 |
| claude revert | 같은 `GAMMA` 자리를 한 번 더 누름(앞 누름이 두 번 누름 간격 안에 있던 상황). 고치기 전 코드에서는 두 번 연달아, 고친 코드에서는 간격 대기 앞에 한 번 | `phase=cursor hunk button; frames=14164; …; modified_cursor_lines=[(13, 18, 2, 1, …)]`(anchor 13·head 18 = `GAMMA` 단어 선택, 부하 실패의 진단과 같은 선택) | 주입을 둔 채 통과 |

16-thread 진단 실행(임시 진단 메시지 포함)의 claude 실패: `phase=cursor hunk button; frames=453; clicked=[809.0 146.5]; modified_revision=2; modified_cursor_lines=[(13, 18, 2, 1, …)]; hunks=[Hunk { old_start: 3, … }]; focused=…taide-diff-modified…; modal=None; toasts=0`. 그 전 실행에서는 커서 줄만 찍어 `[2]`로 보였고, anchor를 더해 단어 선택임을 확인했습니다.

## 3. 원인과 수정(검사 결함)

### 3.1 d4-overload-markdown

- 실패 지점 `editor-markdown.rs:193`은 `#[cfg(test)] State::expire_update`의 전제 단언입니다(제품 경로 아님). 제품 `prepare`(같은 파일 360~413행)는 revision이 바뀌면 `pending`을 걸고 `UPDATE_DELAY` 뒤 그립니다.
- 붙여넣기 프레임에서 왼쪽(main) pane은 편집 전에 `prepare`를 지나고, 편집이 적용되는 오른쪽(mirror) pane은 그 프레임 안(`domains/editor.rs` 7415~7417행, 편집기 그리기 뒤 `prepare`)에서 대기를 겁니다. 옛 검사는 한 프레임을 더 그린 뒤 두 pane의 대기를 앞당겼는데, 두 프레임 사이가 200 ms를 넘으면 mirror는 그 프레임에서 이미 정상 갱신해 대기가 비어 단언이 실패했습니다.
- 수정: 편집 프레임 직후 편집한 pane을 먼저 앞당겨 그리고(그 프레임에서 main이 대기를 검), main을 이어서 앞당깁니다. 두 단언(`expire_update`)은 그대로이고 프레임 사이 시간과 무관합니다. 붙여넣기·undo 두 곳에 같은 도우미를 씁니다.

### 3.2 d4-overload-palette-panic

- toast는 `LIFETIME` 4,000 ms 뒤 닫힙니다(`taide-native-ui/src/toast.rs` 20·627~660행, 수명은 `paused = hidden || expanded || interacting`일 때만 멈춤). fallback 동안에도 `background_tick`의 `tick`은 돕니다(`application.rs` 1034~1044행). 검사는 935행에서 "재시도 전까지 toast가 남아 있음"을 보고 938행에서 재시도가 비웠음을 봅니다. toast 표시부터 935행까지 부하에서 4초를 넘기면 toast가 먼저 닫혀 935행이 실패합니다.
- 수정: toast를 띄운 직후 sonner 단축키 Alt+T(`toast.rs` 767~775행)를 눌러 toaster를 펼칩니다. 펼친 동안 수명이 멈추므로 935·938행이 시간과 무관하게 재시도의 효과를 봅니다. 그 뒤 팔레트 열기·fallback·재시도 흐름은 바뀌지 않았습니다(4,300 ms 주입으로 통과 확인).

### 3.3 d4-overload-reject-cache

- 거절 캐시는 `reconcile_previews`(`domains/preview.rs` 441~514행)가 감시자 무효화(`FsChanged` 경로, `FsRescanRequired` 프로젝트)에서 지웁니다. 지운 뒤 화면에 남은 탭이 다시 읽혀 다시 거절되므로 제품 결함은 아닙니다.
- 검사는 앱이 뜬 뒤 `peek.rs`를 바이너리로 덮어씁니다. 실제 감시자의 그 쓰기 이벤트는 debounce `WATCH_DEBOUNCE_MS` 300 ms 뒤에 오고(`crates/taide-infra/src/watch_policy.rs` 17행), 시작 감시자 복원도 attach 뒤 `FsRescanRequired`를 publish합니다(`projects.rs` 67~90행, 복원은 `NativeApplication::new`가 비동기로 시작). 어느 쪽이든 첫 탭 닫기와 176행 단언 사이에 처리되면 단언이 실패합니다.
- 수정: 검사는 파일 변경을 직접 `FsChanged`로 publish하는 설계이므로, 시작 관찰이 끝나기를 기다리고(`settle_startup_observations`), 그 프로젝트의 실제 감시자를 떼어 `watcher_stops.wait_for_idle()`로 정지가 끝난 뒤 바이너리를 씁니다. 이후 단언은 그대로입니다.

### 3.4 d4-overload-claude-history

- 편집기 포인터(`taide-native-ui/src/editor-pointer.rs` 382~389행)는 같은 편집기에서 egui 입력 시각 `max_double_click_delay`(0.3초)·`max_click_dist` 안의 두 번째 누름을 두 번 누름(단어 선택)으로 셉니다. 검사 프레임은 `RawInput.time`이 없어 egui 시각이 프레임마다 `predicted_dt`(1/60초)만 흐릅니다(`vendor/egui-input/src/input_state/mod.rs` 374행).
- 검사는 되돌리기를 두 번 하며 두 번 모두 같은 `GAMMA` 자리를 누릅니다. 그 사이의 대기(되돌림, 다시 계산, undo 뒤 `RECOMPUTE_DELAY` 200 ms 뒤 hunk)가 부하에서 적은 프레임 수로 끝나면 egui 시각 차이가 0.3초보다 작아 두 번째 누름이 단어 선택이 되고, gutter는 "Revert Block" 대신 선택 되돌리기(`diff-view.rs` 2355~2376행)를 보였습니다.
- 수정: 누르기 전에 egui 시각으로 마지막 누름부터 `max_double_click_delay`가 지날 때까지 프레임을 그리고, 그 마지막 프레임에서 `GAMMA` 위치를 다시 읽어 누릅니다. 대기 조건은 누름 해석을 정하는 상태(egui `time_since_last_click`) 자체입니다. 처음 맡은 실행이 넣은 진단 메시지(`until_described`)는 원인을 찾은 뒤 지워 `application-git-base-tests.rs`는 HEAD와 같습니다.

## 4. 제품이 부하에서 그만큼 걸림(deferred, 결정 필요)

### 4.1 d4-overload-minimap

- 진단 실행(16-thread, 임시 출력)에서 TextMate 줄 토큰화가 첫 줄들에서 줄당 시간 제한을 넘겨 멈췄습니다: `stopped early … line=0 elapsed=801~919 ms`, `line=1 elapsed=560~824 ms` 등 30건(같은 진단을 둔 무부하 단독 실행 `typescript_tests` 1개에서는 0건). 멈춘 줄의 span은 `[0, 176]`, `[0, 16]`처럼 앞부분만 있습니다.
- 임시 단위 검사(지움, `taide-native-syntax` engine-gate): 시간 제한 1 ms 토크나이저로 `// MARK: - Foo`를 토큰화하면 `is_stopped_early=true`이고, 그 끝 상태로 `const a = "MARK: X";`를 토큰화하면 줄 전체가 `Comment` 하나가 됩니다(제한 없음이면 `Other`부터 시작). 그래서 문자열 안 `MARK: X`가 주석 안 header(`X";`)로 잡힙니다. 첫 줄이 주석 토큰을 내기 전에 멈추면(진단 실행의 `spans=[0, 16]`처럼) `Foo`도 주석으로 보이지 않아 빠집니다(이 부분은 추론). 부하 실패 `["X\";", "Bar"]`와 맞습니다.
- 원본: `@shikijs/monaco`는 `tokenizeTimeLimit = 500`이고 멈춘 줄도 `endState: new TokenizerState(result.ruleStack)`로 멈춘 지점 상태를 다음 줄에 넘깁니다(`node_modules/.vite/deps/@shikijs_monaco.js` 89·103~121행). native(`textmate-tokenizer.rs` 319~353행, 기본 `DEFAULT_LINE_TIME_LIMIT_MILLIS` 500)와 같은 동작이므로 원본 결함을 그대로 가진 것이고 고치지 않았습니다.
- 같은 원인으로 보이는 다른 실패: `unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`(`unicode hover 문구`). 확인하지 않았습니다(내장 TS hover 지연일 수도 있음).

### 4.2 d4-overload-typescript

- 측정(임시 출력, 지움): `typescript_tests::실제_app_ts_파일은_외부서버없이_syntax_진단을_…` 단독 `--test-threads=1`에서 엔진 시작 98.6 ms, 첫 응답 104.7 ms, 진단 응답 904.4 ms, 검사 1.83초 통과. 16-thread 전체 실행에서 엔진 시작 1.55~2.48초(13건), 같은 검사의 진단 응답 19.79초(`ok=true`, 검사가 10초 대기에서 실패한 뒤 도착).
- 판단: 응답은 결국 오며 끝내 오지 않는 경로가 아닙니다. CPU를 쓰는 JavaScriptCore 해석 작업이 과부하에서 약 20배 느려진 것입니다. deadline을 늘리지 않았습니다.
- 그 밖에 같은 실행의 `editor_typescript::tests::작업_스레드는_보이는_ts_js_문서에만_…`(`editor-typescript-tests.rs:744:6: Elapsed`)도 같은 작업자 지연입니다.

## 5. d4-shell-layout

- 이 묶음의 16-thread 실행 세 번(6.1절 A·B·C)과 4-thread 전체 실행 두 번(6.3절)에서 이 검사는 모두 통과했습니다. 로컬 재현이 없습니다.
- 후보 주입(임시 검사, 지움, 같은 fixture에서 pane 분할선 끌기 4프레임: hover, 누름, 이동, 놓음):

| 후보 | 주입 | pass 수(프레임별) | 저장된 pane 크기 |
| --- | --- | --- | --- |
| 0 | 없음 | 1,1,1,1 | `[57.28, 42.72]`(넓어짐) |
| 1 | 이동 프레임 동안 `is_enabled` 거짓(`system_usage.detail_open`) | 1,1,1,1 | `[50.0, 50.0]`(같은 실패) |
| 2 | 놓음 프레임 2 pass(`request_discard`) | 1,1,1,2 | 넓어짐 |
| 3 | 이동 프레임 2 pass | 1,1,2,1 | 넓어짐 |
| 4 | 누름 프레임 2 pass | 1,2,1,1 | 넓어짐 |
| 5 | 이동 프레임 직전 오류 toast | 1,1,1,1 | 넓어짐 |

- 후보 1만 같은 메시지를 냅니다(이동 프레임에서 분할선이 끌기를 받지 못하고 놓음에서 옛 크기를 커밋). 그러나 이 검사 경로에서 `is_enabled`를 끄는 조건(`application.rs` 1710~1719행: 종료, 사용량 상세, 탐색기 삭제, workspace 작업, 탭 닫기 확인, 초안 저장, 디스크 선택)은 켜질 일이 없어 CI 원인으로 확정하지 못했습니다. 앞 lane 후보 2(toast·2 pass 프레임)는 재현되지 않았고, 후보 3(문서 적재와 분할선 hit 순서)은 주입하지 않았습니다(분할선 중심은 두 pane 사이 1 px 틈이라 편집기 rect 밖이고, 수정 전후 세 번의 16-thread 실행에서 이 검사가 통과해 관찰 근거가 없음).
- 남긴 것: 실패 메시지에 진단 값을 넣었습니다(대기 조건·deadline 그대로). `paint_until_described`가 `frames=` 수와, 끌기 4프레임마다 `dragged_id`, 분할선 rect·hovered·dragged·drag_stopped, 입력 차단 조건 10개(`input_blockers`), toast 수, pass 수를 찍습니다. CI에서 다시 실패하면 어느 프레임에서 끌기가 끊겼는지와 그때 켜진 차단 조건이 메시지에 남습니다.

## 6. 실행 기록

공통 명령: `taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<N>`(앱 lib에는 휴지통 검사가 남아 있지 않아 `--skip`은 효과 없음, `tests/explorer-delete.rs`는 실행하지 않음). 다른 lane 빌드·검사가 함께 돌아 load average 10~20이었습니다.

### 6.1 16-thread

| 실행 | 코드 상태 | 결과 | 실패 |
| --- | --- | --- | --- |
| A | 묶음 시작(처음 실행이 넣은 markdown·팔레트 수정 포함, 거절 캐시·claude 수정 전) | `1351 passed; 20 failed`(311.27초) | `typescript_tests` 13, `editor_typescript::tests::작업_스레드는_…`(`Elapsed`), `claude_history_tests::실제_app_claude_diff_revert_block은_…`(`phase=cursor hunk button; frames=337; … modified_cursor_lines=[2]`), `file_loading_tests::실제_거절_캐시는_…`(176행), `commands::tests::실제_app_보조_창_window_reload는_…`(866행), `open_and_go_tests::실제_정의_이동은_열기_앞뒤에_…`(`mutation lock after open: Elapsed(())`), `unicode_links_tests::실제_app_보이지_않는_문자는_…`(`unicode hover 문구`), `terminal_agent_tests::실제_app_보조창_task_runner는_…`(`phase=auxiliary palette`) |
| B | A와 같은 코드 + 임시 진단 출력 | `1357 passed; 14 failed`(218.53초) | `typescript_tests` 13, claude revert(anchor 13·head 18, 2절) |
| C | 수정 뒤(임시 출력 없음) | `1355 passed; 16 failed`(270.07초) | `typescript_tests` 13(4.2절), `minimap_tests::실제_app_ts_파일의_mark와_region은_…`(`left: ["X\";", "Bar"] right: ["Foo", "Bar"]`, 4.1절), `commands::tests::실제_app_보조_창_window_reload는_…`(866행, 9절), `json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다`(`application-json-tests.rs:1897:5: actual peek hover must display the current JSON diagnostic`) |

- 실행 C에서 이 묶음이 고친 네 검사와 `shell_layout_tests::실제_app_슬롯과_pane_분할선_끌기는_…`, `open_and_go_tests` 7개는 모두 `ok`였습니다. 앞 묶음 기록의 16-thread 실행(exit QA 5절)에서 실패하던 markdown·팔레트 panic은 A·B·C 모두 통과했습니다.
- `json_tests::actual_app의_json_peek는_…`는 exit QA 5.2절에도 있던 과부하 실패이고 이 묶음 대상이 아니라 원인을 보지 않았습니다(9절).

### 6.2 단독 반복

- `docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> 실제_markdown_두_뷰는 30 4 실제_app은_팔레트_그리기_panic을 실제_거절_캐시는_보조_mirror의 실제_app_claude_diff_revert_block은`: `summary: 30 ok, 0 failed`(매회 `4 passed`, 1.18~1.21초). 이 반복 뒤 claude 검사에서 쓰지 않게 된 `let output =` 바인딩 하나를 지웠습니다(clippy `unused_variables`, 동작 같음).

### 6.3 4-thread 전체

- 실행 1(최종 코드): `test result: FAILED. 1368 passed; 3 failed; … finished in 394.75s`. 실패 셋은 이 묶음 대상이 아닙니다.
    - `code_actions_tests::실제_app의_다른_uri_참조_명령은_원본_파일과_utf16_위치에_peek를_옮긴다`: `src/application-code-actions-tests.rs:78:5: phase=navigation-file; tasks=7; request=None; …`
    - `context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다`: `src/application-context-menu-tests.rs:1061:13: assertion failed: application.editor_state.editor_locations.current(owner).is_none()`
    - `search_panel_tests::실제_app_보조_창_검색_보기의_일치는_그_창의_pane에_preview로_열린다`: `src/application-auxiliary-window-tests.rs:122:9: phase=auxiliary results`(앞 묶음들의 알려진 부하 흔들림)
    - 앞 둘을 `--test-threads=1`로 단독 재실행: `2 passed; 0 failed`(3.25초). 이 묶음이 고친 네 검사, shell 분할선 검사, `open_and_go_tests` 7개는 모두 `ok`였습니다.
- 실행 2(같은 코드, 다른 lane 검사와 겹쳐 620초): `test result: FAILED. 1362 passed; 9 failed; … finished in 619.97s`. 실패는 `typescript_tests` 8개(모두 `application-inlay-hints-tests.rs:106:5`의 내장 TS 대기 단계, 4.2절과 같은 원인)와 `search_panel_tests::실제_app_보조_창_검색_보기의_일치는_…`(`phase=auxiliary results`)입니다. 고친 네 검사, shell 분할선 검사, minimap, `open_and_go_tests` 7개는 모두 `ok`였습니다.
- 정리: 완료 조건 "저우선순위 4-thread 두 번 실패 0"은 채우지 못했습니다. 실패는 모두 이 묶음이 고치지 않은 검사(결정 대기인 내장 TS 서비스 지연, 앞 묶음부터 알려진 보조 창 검색, 단독 통과한 peek 두 개)이고, 실행 2는 외부 부하로 실행 1보다 1.6배 오래 걸렸습니다. 메인 병합 게이트에서 다시 확인해야 합니다.

### 6.4 정적 검사

- `cargo clippy --quiet --manifest-path <앱> --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0(출력은 vendor crate 빌드 경고뿐). 첫 실행은 claude 검사의 쓰지 않는 `output` 변수로 실패해 고친 뒤 다시 돌렸습니다.
- `cargo fmt --manifest-path <앱> -- --check`: 종료 0. `taide-native-syntax`도 `--check` 종료 0(임시 진단을 지워 diff 없음).
- 임시 출력: `git diff -G "eprintln|DIAG|diag_|thread::sleep" --stat` 결과 없음. 임시로 고친 `domains/preview.rs`, `editor-section-headers.rs`, `editor-typescript.rs`, `taide-native-syntax/src/token-worker.rs`, `taide-native-syntax/tests/engine-gate/limits.rs`, `application-git-base-tests.rs`는 `git status`에 없습니다.
- UI crate·taide-model·공용 crate는 바꾸지 않았습니다(UI 검사·wasm check 대상 아님). 사용자 문구를 더하지 않았습니다(`string_audit`는 전체 실행에 포함).

## 7. 원본과 다르게 둔 점

- 없음. 네 수정은 모두 검사 파일만 바꿨습니다. minimap·TS는 원본과 같은 제품 동작이라 그대로 두었습니다.

## 8. 사용자 실기 항목

- 없음(검사 결함 수정). 참고: 느린 기기에서 큰 TS 파일을 처음 열 때 첫 줄 색이 잘리고 다음 줄이 주석 색으로 보일 수 있는 것은 원본도 같습니다(4.1절).

## 9. 테스트 부채

- d4-overload-minimap(결정 필요): 과부하에서 TextMate 줄당 시간 제한에 걸린 줄 다음 줄이 주석으로 분류되어 `minimap_tests`가 실패합니다. 원본과 같은 동작이라 고치지 않았습니다. 선택지는 needsUserDecision에 적었습니다. 실행이 필요해지는 때: 결정 뒤.
- d4-overload-typescript(결정 필요): 내장 TS 서비스 응답이 과부하에서 10초 대기를 넘깁니다(4.2절 측정). 16-thread 실행마다 `typescript_tests` 13개(실행 A는 `editor_typescript::tests` 1개 더)가, 외부 부하가 큰 4-thread 실행 2에서도 8개가 실패했습니다. CI(3코어, 4-thread)에서도 날 수 있습니다. 실행이 필요해지는 때: 결정 뒤.
- d4-shell-layout(deferred): 5절. 다음 CI 실패 메시지의 `drag=[…]` 진단에서 이동 프레임의 `dragged`·`blockers`를 보고 이어 갑니다.
- 같은 모양(toast 수명 4초): `commands::tests::실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고_메인_창_fallback과_toast는_남긴다`가 이 묶음의 16-thread 실행 세 번 가운데 두 번(A·C)에서 `application-commands-tests.rs:866:5: the main window toaster is another window's`(`left: []`)로 실패했습니다. 메인 창 toast가 4초 수명으로 닫힌 것으로 보입니다(같은 검사의 보조 창 toaster도 같은 시간 의존). 이 묶음 대상 ID가 아니고 두 창의 toaster를 각각 멈춰야 해 고치지 않았습니다. 실행이 필요해지는 때: 다음 흔들림 묶음.
- 이 lane navigation 묶음의 새 검사 `open_and_go_tests::실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다`가 수정 전 16-thread 실행에서 `application-open-and-go-tests.rs:209:10: mutation lock after open: Elapsed(())`로 실패했습니다(열기 뒤 반복, 프레임을 돌리지 않고 mutation 잠금을 10초 기다림). 가설: 프레임을 멈춘 사이 도착한 문서 적재 응답(`PreparedDocument`가 응답 소비까지 잠금을 쥠, navigation QA 7절)이 잠금을 쥐어 교착. 확인하지 않았습니다. 진단 실행과 수정 뒤 실행에서는 통과했습니다. 실행이 필요해지는 때: 다음 묶음(우선). 닫음(리뷰 반영): 쥔 응답은 문서 적재가 아니라 늦은 시작 rescan·실제 감시자 이벤트가 만든 파일 관찰(`ObservedFile`) 응답이었고, 같은 줄·메시지로 결정적으로 재현해 고쳤습니다(navigation QA 11절).
- `json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다`: 16-thread 실행 C와 exit QA 5.2절에서 `actual peek hover must display the current JSON diagnostic`로 실패. 원인 미확인.
- 4-thread 실행 1의 `code_actions_tests::실제_app의_다른_uri_참조_명령은_…`(`phase=navigation-file`)과 `context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_…`(1061행 `editor_locations.current(owner).is_none()`): 단독 재실행 통과, 원인 미확인. 둘 다 다른 파일 위치 열기 경로라 navigation 묶음의 응답 판정 변경과 관계가 있는지 다음 묶음에서 봐야 합니다.
- `search_panel_tests::실제_app_보조_창_검색_보기의_일치는_…`(`phase=auxiliary results`): 4-thread 두 번 모두 실패. 앞 묶음부터 알려진 부하 흔들림, 원인 미확인.
- 그 밖에 16-thread에서 한 번씩 보인 실패(원인 미확인): `unicode_links_tests::실제_app_보이지_않는_문자는_…`(`unicode hover 문구`), `terminal_agent_tests::실제_app_보조창_task_runner는_…`(`application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`).
- 거절 캐시 검사의 남은 이론상 경합: 시작 감시자 복원은 감시자를 넣고 mutation 잠금을 놓은 뒤 `FsRescanRequired`를 publish합니다. `settle_startup_observations`가 잠금 해제를 기다린 뒤 그 publish가 거절 캐시가 생긴 뒤까지 미뤄지면 같은 실패가 날 수 있습니다(작업이 여러 프레임과 host 왕복 동안 멈춰야 함). 복원 task 완료를 기다리는 공개 신호가 없어 닫지 못했습니다. 그래서 d4-overload-reject-cache는 partial입니다(10절). 후속 항목: 복원 task 완료 신호 확보(예: 잠금을 놓기 전에 rescan을 publish하거나 복원 완료를 앱 상태로 남김). 제품 코드 변경이라 이 lane에서 하지 않았습니다.
- claude 같은 모양: 같은 편집기의 같은 자리를 짧은 프레임 간격으로 두 번 누르는 다른 검사는 전수 조사하지 않았습니다.

## 10. 리뷰 반영(2026-12-15)

- d4-overload-reject-cache: fixed → partial. 9절의 남은 경합(시작 복원이 잠금을 놓은 뒤 `FsRescanRequired`를 publish, `projects.rs` 78~84·177행)이 닫히지 않았으므로 "실패가 다시 나지 않음"이라는 완료 기준을 채우지 못했습니다. 고친 부분(실제 감시자 이벤트 근원 제거)은 2절 재현과 6.2절 30회 반복이 근거이고, 남은 것은 복원 완료 신호(제품 쪽) 확보입니다.
- 9절의 `open_and_go_tests` 항목: 원인을 확정해 고쳤습니다. 프레임을 멈춘 사이 잠금을 쥔 것은 문서 적재가 아니라 늦은 시작 rescan·실제 감시자 이벤트가 만든 파일 관찰 응답이었고, 같은 줄·메시지(`application-open-and-go-tests.rs:209:10: mutation lock after open: Elapsed(())`)로 결정적으로 재현한 뒤 검사 파일만 고쳤습니다(navigation QA 11절). 고친 뒤 16-thread 앱 lib 전체 `1356 passed; 15 failed`에서 7개 모두 `ok`, 실패 15는 `typescript_tests` 13(4.2절), 보조 창 검색 1, `startup_tests::actual_app의_아웃라인_…` 1(단독 재실행 통과)입니다.
- d4-overload-claude-history: 판정은 fixed 그대로입니다. 이 수정이 닫는 단계는 `phase=cursor hunk button`이고, exit 묶음의 `phase=reverted`는 두 번 누름으로 설명되지 않는 다른 단계라 닫았다고 보지 않습니다(exit QA 9절).
- 같은 경합의 다른 검사: `settle_startup_observations`를 쓰는 다른 검사(`application-ide-selection-tests.rs`, `application-view-state-tests.rs`)도 같은 복원 경합을 이론상 가집니다. 이번 지적 범위 밖이라 바꾸지 않았습니다.
