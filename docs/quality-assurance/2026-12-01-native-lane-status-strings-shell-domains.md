# native lane status-strings 1/2 (shell-domains) — 상태 표시줄 문자열 대입의 원본 표면 이전

> 작성일: 2026-12-01 · lane `status-strings`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/status-strings`, 브랜치 `lane/status-strings`) · 기준 `docs/handoff/native-completion/15-remaining-settings.md` settings-78 (d)(e)(f), 결정 3 A(`06-decisions.md` 189·233줄, 채택된 결정의 실행)
> 대상 ID: settings-78(오류 표시 경로). 이 묶음은 편집기 영역 밖(application·explorer_search·git·git-editor·terminal_agent·shell·preview)만 처리합니다. `domains/editor.rs`는 2/2 묶음입니다.

## 1. 대상과 결과 요약

| 항목 | 묶음 전(HEAD `9ec9e4e1`) | 묶음 뒤 |
| --- | ---: | ---: |
| `application.rs` | 21 | 0 |
| `domains/explorer_search.rs` | 8 | 0 |
| `domains/git.rs` | 9 | 0 |
| `git-editor.rs` | 1 | 0 |
| `domains/terminal_agent.rs` | 4 (`cli_status` 1 제외) | 0 |
| `domains/shell.rs` | 4 | 0 |
| `domains/preview.rs` | 2 | 0 |
| 이 묶음 합계 | 49 | 0 |
| `domains/editor.rs`(2/2 묶음) | 56 | 56 |

세는 명령: `grep -c -e "status = Some(" -e "status =$" <파일>`(`self.status`·`*self.status`·`show_window` 지역 `status`·`paint_rail_icon`의 `*status` 대입을 모두 잡음, `terminal_agent.rs` 497의 `cli_status`는 다른 필드라 제외). 2026-11-09 재측정 100곳에서 lane 병합으로 늘어 105곳(이 묶음 49 + editor 56)이었습니다. `git.rs`는 문서의 8이 아니라 9였습니다(`title_branch_icon` 외에 diff·history·Claude diff 그리기 실패가 병합으로 늘어남).

`status` 필드, `show_window`의 take/복원, `AppSurfaces.status`, `status_bar`의 `ui.label(status)`는 `domains/editor.rs` 56곳이 아직 쓰므로 남겼습니다(2/2 묶음에서 0이 되면 제거, 15 문서 (d) 3번).

## 2. 새 표면: `FailureLog`

- 위치: `native/taide-native-app/src/application.rs` `struct FailureLog`(필드 `NativeApplication.failure_log`, `AppSurfaces.failure_log`).
- 동작: `warn(message)`는 처음 보는 문구만 `log::warn!`으로 남기고 기록 집합에 넣습니다. 같은 문구는 다시 남기지 않으므로 매 프레임 도달하는 그리기 실패가 로그를 덮지 않습니다.
- 문구: `"native <단계> failed: {:?}"` + `AppError::kind()`만. 경로·본문·시크릿은 넣지 않습니다(commands lane 선례 `native keybinding editor failed: {:?}`와 같은 형식). 문구가 단계×종류로 유한하므로 집합은 커지지 않습니다.
- settings 선례(`domains/settings.rs` `ReportedFailures` + `unreported_failure`)와 다른 점: 그 선례는 자리마다 칸을 두고 회복(`None`)되면 다시 기록합니다. 이 묶음의 49곳은 대부분 성공 신호가 없는 `if let Err` 자리라 자리마다 칸을 두려면 상태 필드가 26개 넘게 늘어납니다. 작업 지시의 "같은 문구에 대해 한 번만"을 문구 집합 하나로 구현했고, 회복 뒤 같은 실패가 다시 나도 다시 기록하지 않는 것이 차이입니다(남은 위험 6절).
- 모듈 가시성: `domains`는 `application`의 자식 모듈(`application.rs` 34-35 `#[path = "domains/mod.rs"] pub mod domains;`)이라 비공개 구조체와 필드를 그대로 씁니다. `lib.rs` 모듈 목록은 건드리지 않았습니다.

## 3. 지점별 분류표

표기: TOAST-KEEP = 같은 자리에서 이미 `toasts.ipc_error`를 띄우므로 `status` 줄만 삭제, INLINE = 원본 인라인 표면으로 이동, LOG = 원본 화면 표시 없음 → `FailureLog`(같은 문구 한 번). 줄 번호는 HEAD `9ec9e4e1` 기준입니다.

### 3.1 `application.rs` (21곳)

| 파일:함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `background_tick` 1115 | 터미널 입력 flush 실패 | `src/widgets/terminal-pane/terminal-session.tsx` 212 `writePty(..).catch(() => undefined)` | LOG `native terminal input flush failed` |
| `background_tick` 1190 | LSP rename 실패 | 다음 줄 `toasts.ipc_error`(원본 rename 실패 toast, settings-78 (d) 2번 예시) | TOAST-KEEP |
| `background_tick` 1200 | code action 실패 | 다음 줄 `toasts.ipc_error` | TOAST-KEEP |
| `background_tick` 1238 | 종료 절차 실패(`closing` Ok(Err)) | `src-tauri/src/lib.rs` 1138-1175: 종료 drain 실패는 `log::error!`만, 화면 없음 | LOG `native exit failed` |
| `background_tick` 1267 | 종료 취소 뒤 LSP 브리지 재연결 실패 | 원본에 종료 취소 뒤 재연결 단계 없음(native 전용, batch3 QA 3.3 "종료 절차·브리지 재연결") | LOG `native language server reconnect failed` |
| `background_tick` 1275 | 같은 상황의 구문 강조 재연결 실패 | 같은 근거 | LOG `native syntax reconnect failed` |
| `background_tick` 1302 | 같은 상황의 host 브리지 재연결 실패 | 같은 근거 | LOG `native host reconnect failed` |
| `background_tick` 1309 | 종료 주체가 결과 없이 멈춤 | `src-tauri/src/lib.rs` 1174와 같은 종료 실패 | LOG `native exit owner stopped before completion` |
| `show_window` 1837(지역) | 창 키맵 capture 실패 | native 키맵 라우터 내부 단계, 원본은 DOM keydown이라 실패 경로 없음 | LOG `native window keymap capture failed` |
| `show_window` 1855(지역) | Welcome 단축키 목록 계산 실패 | 원본 Welcome은 keymap 문자열만 그림, 실패 표시 없음 | LOG `native welcome shortcuts failed` |
| `show_window` 2040(지역) | 파일 드롭 오버레이 그리기 실패 | 렌더 내부(batch3 QA 3.3 "렌더 단계 내부 오류, TS 대응 없음") | LOG `native file drop overlay failed` |
| `show_window` 2081(지역) | 상태 오류 배너 그리기 실패 | 배너 자체의 렌더 실패, 같은 근거 | LOG `native status error banner failed` |
| `show_window` 2144 | 창 키맵 routing 실패 | 1837과 같은 근거 | LOG `native window keymap routing failed` |
| `finish_frame` 2342 | 주 창 toast 층 그리기 실패 | toast 자체 실패라 toast로 보고 불가(batch3 QA 3.3) | LOG `native toast layer failed` |
| `paint_rail_icon` 2531(`*status`) | 프로젝트 표시 대화상자 rail 아이콘 실패 | 렌더 내부 | LOG `native rail icon failed` |
| `rail_icon` 2729 | rail 아이콘 실패 | 렌더 내부 | LOG `native rail icon failed` |
| `tooltip` 2763 | tooltip 아이콘 실패 | 렌더 내부 | LOG `native tooltip icon failed` |
| `prepare_status_bar` 2782 | Problems 상태 아이콘 준비 실패 | 렌더 내부 | LOG `native problems status failed` |
| `prepare_status_bar` 2786 | IDE 상태 아이콘 준비 실패 | 렌더 내부 | LOG `native IDE status failed` |
| `prepare_status_bar` 2791 | 시스템 사용량 아이콘 준비 실패 | 렌더 내부 | LOG `native system usage status failed` |
| `apply_status_bar` 2806 | 상태 표시줄 그리기 오류(Problems 버튼, IDE 표시) | 렌더 내부. `StatusBarOutput.errors`를 `Vec<AppErrorKind>`로 바꾸고 각 종류를 한 번씩 기록(이전에는 마지막 1건만 라벨) | LOG `native status bar failed` |

### 3.2 `domains/explorer_search.rs` (8곳)

| 파일:함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `apply_explorer_search_reply` 730 | 트리 다음 페이지(offset > 0) 조회 실패 | 원본은 트리를 한 query로 전량 조회(`src/entities/tree/tree.query.ts` 18-23 `offset: 0, limit: null`)하고 실패하면 `isError` → `rootUnavailable` 인라인(`src/widgets/explorer/explorer-container.tsx` 63·88) | INLINE: offset 0 실패와 같이 `tree_failures`에 넣어 누락 화면 |
| `apply_explorer_search_reply` 747 | 트리 펼치기 실패 | `tree.query.ts` 25-31 `useToggleTreeNode`에 onError 없음, `explorer-container.tsx` 256-259 `toggleNode(..)` mutate, `src/app/query-client.ts`에 전역 onError 없음 → 표시 없음 | LOG `native explorer toggle failed` |
| `apply_explorer_search_reply` 768 | 시끄러운 reveal(탭 메뉴 "탐색기에서 보기"·"이름 바꾸기") 실패 | `explorer-container.tsx` 230-234·312-313 `void revealTreePath(path)`에 catch 없음 → `src/shared/lib/error-log-forwarding.ts` 91 unhandledrejection을 파일 로그로만 | LOG `native explorer reveal failed` |
| `finish_explorer` 2053 | 탐색기 영역 그리기 오류(클립보드 mount, 사이드바 전환, 검색·아웃라인·트리 아이콘) | 렌더 내부 | LOG `native explorer view failed`(문구 고정, 아래 4.2) |
| `finish_explorer` 2056 | 탐색기 아이콘 채우기 실패 | 렌더 내부 | LOG `native explorer icons failed` |
| `finish_explorer` 2075 | 아웃라인 클릭의 untitled reveal 실패 | 원본 Monaco reveal은 로컬 연산이라 실패 경로 없음 | LOG `native outline reveal failed` |
| `show_search_editor_tab` 2386 | 검색 편집기 아이콘 실패 | 렌더 내부 | LOG `native search editor icons failed` |
| `show_search_editor_tab` 2391 | 검색 편집기 그리기 실패 | 렌더 내부 | LOG `native search editor failed` |

### 3.3 `domains/git.rs`(9곳)·`git-editor.rs`(1곳)

| 파일:함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `git.rs` `apply_git_intent` 2368 | Claude diff 블록 되돌리기의 편집 실패 | 원본 Monaco diff 편집기 revert는 로컬 모델 편집, `src/widgets/claude-diff-pane/claude-diff-pane.tsx` 110-139의 toast는 수락·거절 IPC에만 있음 | LOG `native Claude diff revert failed` |
| `git.rs` 파일 이력 창 2647 | 파일 이력 그리기 실패 | 렌더 내부 | LOG `native file history failed` |
| `git.rs` `tick_git_cache` 2747 | gutter 색 준비 실패 | 테마 색 해석, 렌더 내부 | LOG `native git gutter appearance failed` |
| `git.rs` `tick_git_cache` 2752 | 숨은 diff 모델 해제 실패 | 편집기 저장소 내부 | LOG `native git diff release failed` |
| `git.rs` `tick_git_cache` 2773 | diff·Claude diff·이력 색 준비 실패 | 렌더 내부 | LOG `native git diff appearance failed` |
| `git.rs` `tick_git_cache` 2808 | Git 패널 색 준비 실패 | 렌더 내부 | LOG `native git panel appearance failed` |
| `git.rs` `title_branch_icon` 2847 | 제목줄 branch 아이콘 실패 | 렌더 내부 | LOG `native title branch icon failed` |
| `git.rs` diff 탭 2930 | diff 그리기 실패 | 렌더 내부 | LOG `native git diff view failed` |
| `git.rs` Claude diff 탭 3095 | Claude diff 그리기 실패 | 렌더 내부 | LOG `native Claude diff view failed` |
| `git-editor.rs` 충돌 CodeLens 389 | 충돌 해결의 편집 적용 실패 | `src/widgets/editor-pane/use-editor-git-gutter-and-conflicts.ts` 113-130: `executeEdits`는 로컬 편집이고 toast는 `resolveConflict` IPC 실패(127)에만 있음 | LOG `native conflict resolution failed` |

### 3.4 `domains/terminal_agent.rs`(4곳)·`shell.rs`(4곳)·`preview.rs`(2곳)

| 파일:함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `terminal_agent.rs` `tick_terminal_agent_fonts` 531 | 터미널 글꼴 적재 실패 | native 전용 글꼴 적재(원본은 CSS font fallback, batch3 QA 3.3 "터미널 글꼴 로드 실패 native 전용") | LOG `native terminal font load failed` |
| `terminal_agent.rs` `tick_terminal_agent_cursors` 556 | 커서 모양 적용 실패 | native 터미널 내부(batch3 QA 3.3 "커서 설정") | LOG `native terminal cursor setup failed` |
| `terminal_agent.rs` `finish_terminal_agent_frame` 634 | 프레임 끝 입력·포인터 flush 실패 | `terminal-session.tsx` 212 쓰기와 187·198 resize가 `.catch(() => undefined)` | LOG `native terminal frame flush failed` |
| `terminal_agent.rs` `show_terminal_tab` 733 | 터미널 탭 그리기 실패 | 렌더 내부 | LOG `native terminal view failed` |
| `shell.rs` `apply_shell_intent` 789 | 폴더 선택 경로가 UTF-8 아님 | native 전용 가드(원본 경로는 JS 문자열) | LOG `native project path is not UTF-8` |
| `shell.rs` `apply_shell_intent` 817 | 파일 선택 경로가 UTF-8 아님 | 같은 근거 | LOG `native file path is not UTF-8` |
| `shell.rs` `show_auxiliary_toasts` 1411 | 보조 창 toast 층 그리기 실패 | toast 자체 실패 | LOG `native auxiliary toast layer failed` |
| `shell.rs` `show_auxiliary_windows` 1527 | 보조 창 toast 층 mount 실패 | 같은 근거 | LOG `native auxiliary toast mount failed` |
| `preview.rs` `reconnect_preview` 408 | 종료 취소 뒤 web 미리보기 host 재연결 실패 | native 전용 host | LOG `native web preview reconnect failed` |
| `preview.rs` `fail_web_renderer` 661 | web 미리보기 renderer 실패 | 같은 함수가 이미 `renderer_failed`로 미리보기 안 실패 표시(인라인)를 남김 | LOG `native web preview renderer failed`(인라인 유지) |

TS 대응이 toast인데 아직 toast가 없던 지점은 이 묶음에 없었습니다. 원본 toast 경로(`HostReply::Failed` → `toasts.ipc_error`, 설정 저장 실패 `settings.saveFailed`)는 이전 배치에서 이미 toast이고 이번에 바꾸지 않았습니다.

## 4. 구현

### 4.1 변경 파일

- `native/taide-native-app/src/application.rs`: `FailureLog` 구조체·필드·`AppSurfaces.failure_log`, 21곳 이전, `StatusBarOutput.errors: Vec<AppErrorKind>`, `paint_rail_icon` 인자 `status` → `failure_log`.
- `native/taide-native-app/src/domains/{explorer_search,git,terminal_agent,shell,preview}.rs`, `native/taide-native-app/src/git-editor.rs`: 분류표대로 이전. `shell.rs` 933은 `paint_rail_icon`에 넘기던 `&mut self.status`를 `&mut self.failure_log`로 바꿈.
- `native/taide-native-app/src/domains/settings.rs`: 새 검사 파일 선언(끝에 추가).
- 검사: `application-failure-log-tests.rs`(새 파일), `application-startup-tests.rs`, `application-explorer-search-tests.rs`, `application-auxiliary-window-tests.rs`.

### 4.2 범위 밖 수정을 줄이려고 둔 점

- `finish_explorer`의 `errors: Vec<String>`은 widgets-3 lane이 함께 고치는 탐색기·검색·아웃라인 그리기 호출부 옆에서 채워지므로 채우는 줄(`errors.push(error.to_string())`)은 그대로 두고, 소비 지점에서 문구를 고정(`native explorer view failed`)해 기록했습니다. 그래서 이 지점만 오류 종류가 로그에 남지 않고 문자열 내용은 쓰이지 않습니다. widgets-3 병합 뒤 메인이 채우는 줄을 `error.kind()`로 바꾸면 종류도 남길 수 있습니다.
- `StatusBarOutput.errors`는 상태 표시줄(이 lane 소유)이라 `error.kind()`로 바꿨습니다.

## 5. 검증

### 5.1 검사 갱신(원본 표면으로 바꾼 단언)

| 검사 | 이전 단언 | 바꾼 단언 |
| --- | --- | --- |
| `startup_tests::actual_app의_rename은_f2와_peek에서_현재_문서만_편집하고_undo와_취소를_보존한다` "rename-error-presented" | `status == 오류 문구` + error toast | 모드마다 toast를 비운 뒤 error toast(`editor.renameUnavailable`·`editor.workspaceEditApplyFailed`)가 뜨기를 기다리고, `status`가 그 문구가 아님을 단언. 두 모드가 같은 문구라 비우지 않으면 앞 모드 toast로 통과할 수 있어 비움 |
| `explorer_search_tests::실제_app_트리_조회_실패는_누락_화면으로_멈추고_watcher_갱신_성공에_복귀하며_툴바_실패는_표시하지_않는다` | 툴바 새로고침 실패 뒤 `status` 없음 | 기록 집합이 바뀌지 않고 toast 수가 같음(원본도 표시 없음) |
| `explorer_search_tests::실제_app_활성_파일_자동_reveal은_설정과_사이드바_보임을_따르고_조용히_실패한다` "loud reveal failure" | 시끄러운 reveal 실패가 `status`에 나타남 | TS 표면 확인 결과 toast·인라인이 아니라 로그(3.2절)라 조용한 reveal은 기록 없음, 시끄러운 reveal은 `native explorer reveal failed:` 기록 + toast 수 불변 |
| `auxiliary_window_tests::실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다` | `status == AUXILIARY_WEB_PARENT_UNAVAILABLE` | 미리보기 인라인 실패(`Failure::Decode`) + `native web preview renderer failed: Internal` 기록 |

`application.status`를 실패 메시지 출력에만 쓰는 검사(`notifications`·`file_drop`·`window_state`·`app_menu`·`colors`·`terminal_agent` 검사 등)와 편집기 영역 단언(`typescript`·`html`·`css`·`json`·`code_actions` 검사의 `status.is_none()`, `startup_tests` 817·866, `explorer_views_tests` 394-401의 설정 배너 관련 단언)은 필드가 남아 있고 편집기 56곳이 아직 쓰므로 그대로 두었습니다. 2/2 묶음이 필드를 지울 때 함께 지우거나 원본 표면으로 바꿉니다.

### 5.2 새 검사 (`application-failure-log-tests.rs`, 모듈 `application::domains::settings::failure_log_tests`)

| 검사 | 확인 내용 | 경로 |
| --- | --- | --- |
| `원본_표면이_없는_native_실패는_같은_문구를_한_번만_기록한다` | 같은 문구 반복은 집합 1개, 다른 문구는 추가 | 단위 |
| `실제_app_종료_주체가_결과없이_멈추면_상태줄과_toast없이_기록하고_종료를_다시_받는다` | 닫힌 종료 채널 → `closing` 해제, `is_exit_ready` 거짓, `native exit owner stopped before completion` 기록, `status` 없음, toast 수 불변 | 실제 App `eframe::App::logic` → `background_tick` |
| `실제_app_탐색기_다음_페이지_실패는_루트_사용불가_인라인이고_펼치기_실패는_기록만_남긴다` | offset 1 실패 → `tree_failures`(누락 화면), 펼치기 실패 2회 → 기록 1건, `status` 없음, toast 수 불변 | 실제 App `apply_explorer_search_reply`(host 응답 반영 경로) |
| `실제_app_터미널_글꼴_적재_실패는_상태줄_없이_한_번만_기록한다` | 작업 감독자를 멈추고 터미널 글꼴 family를 바꾸면 `native terminal font load failed:` 1건, 이후 프레임에도 1건, `status`에 글꼴 문구 없음 | 실제 App `background_tick` → `tick_terminal_agent_fonts` |

실제 앱 경로: `main.rs` → `NativeApplication::new` → `eframe::App::logic`/`ui` → `background_tick`·`show_window`·`finish_frame`과 각 영역 `apply_*_reply`·`tick_*`·`show_*`에서 `self.failure_log.warn`/`AppSurfaces.failure_log.warn`에 닿습니다(검사는 같은 `NativeApplication`을 kittest 문맥으로 구동).

순서: 새 검사는 구현과 같은 단계에서 썼습니다. 구현 전 코드에는 `failure_log`가 없어 새 검사가 컴파일되지 않으므로 "실패 먼저"를 실행 결과로 남기지는 못했습니다. 5.1의 바꾼 단언은 이전 코드에서는 `status`에 문구가 남고 기록이 없어 실패하는 구조입니다.

처음 터미널 글꼴 검사는 감독자만 멈춰 10초 동안 기록이 없어 실패했습니다. 시작 글꼴 적재가 이미 끝나 같은 family로는 다시 시도하지 않는 정상 동작이었고, family를 바꾸는 단계를 넣어 실제 실패 경로를 타게 했습니다(검사 설계 수정, 기대값 변경 아님).

### 5.3 실행한 명령과 결과

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/status-strings`) | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(경고는 기존 것: vendor deprecated, `editor-code-actions.rs` `is_applying`, `zen.rs` mut, `fixture_with_emmet_peek`) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 처음 내 변경 줄만 차이 → `cargo fmt` 적용 뒤 변경 파일은 이 묶음 파일뿐 |
| `cargo test --quiet ... --lib -- failure_log_tests --test-threads=2` | 3 통과 1 실패(터미널 글꼴, 5.2 설명) → 수정 뒤 단독 1 통과 |
| `cargo test --quiet ... --lib -- explorer_search_tests failure_log_tests --test-threads=2 --skip <휴지통 3개>` | 14 통과 |
| `cargo test --quiet ... --lib -- actual_app의_rename은_f2와_peek에서 실제_app_보조_창_html_미리보기는_그_창_pass의_배치로 --test-threads=2` | 2 통과 |
| 넓은 영역 검사(5.4) | 5.4 참고 |

UI crate와 taide-model은 바꾸지 않아 remote-web Wasm 확인은 하지 않았습니다. 화면 문구를 새로 넣지 않았습니다(로그 문구만).

### 5.4 영역 검사

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet ... --lib -- application::domains::git application::domains::shell application::domains::terminal_agent application::domains::preview application::auxiliary_window_tests application::terminal_agent_tests application::project_rail_tests application::window_state_tests application::app_menu_tests application::file_drop_tests application::error_boundary_tests application::shell_dialogs_tests application::explorer_views_tests application::exit_tests application::startup_tests application::preview_tests application::search_panel_tests string_audit --test-threads=2 --skip <휴지통 3개>` | 149 통과, 0 실패(34.5초) |
| `cargo check --quiet ... --all-targets --features inspection` | 통과(기존 경고만) |
| `cargo test --quiet ... --lib -- failure_log_tests string_audit --test-threads=2`(`FailureLog` 설명 주석 삭제 뒤 재실행) | 6 통과 |

편집기 영역 검사(`typescript`·`html`·`css`·`json` 등)는 이 묶음이 그 영역 대입을 바꾸지 않아 실행하지 않았습니다. `AppSurfaces`에 필드가 늘어난 컴파일 영향은 `--all-targets` 검사로 확인했습니다. 필터 없는 앱 전체 검사와 UI crate `snippet_` 검사는 메인 병합 게이트에서 실행합니다(이 묶음은 UI crate를 바꾸지 않음).

## 6. 남은 범위와 위험

1. settings-78 남은 것: `domains/editor.rs` 56곳 분류·이전(2/2 묶음), 그 뒤 `status` 필드·`show_window` take/복원·`AppSurfaces.status`·`status_bar`의 `ui.label(status)` 제거, 출력용 `application.status` 검사 정리, 앱 lib 전체 게이트 실행.
2. commands-ui-96은 settings-78이 0건이 된 뒤 complete(이번 묶음 대상 아님).
3. `FailureLog`는 회복 뒤 같은 실패를 다시 기록하지 않습니다. 문구에 단계와 종류만 있어 같은 단계의 같은 종류 실패가 다시 나도 첫 기록 이후 로그에 남지 않습니다. 진단에 재발 기록이 필요해지면 그때 자리별 회복 신호를 붙입니다.
4. `finish_explorer`의 고정 문구(4.2)는 오류 종류를 남기지 않습니다.
5. 실제 로그 출력(`log::warn!`이 stderr 로거로 나가는지)은 단위 검사로 확인하지 않았습니다. 기록 집합 상태만 단언합니다. 로거는 `main.rs`가 설치하는 기존 `stderr_log`입니다.
