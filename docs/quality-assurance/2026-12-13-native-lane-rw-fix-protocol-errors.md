# 2026-12-13 native lane rw-fix-protocol 2/2: errors

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-protocol-errors.md`의 finding 18건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-protocol`(브랜치 `lane/rw-fix-protocol`)이고, 시작 시 미커밋 변경은 앞 묶음(channels) 작업자의 것이어서 유지하고 이어서 작업했습니다. 경로는 따로 적지 않으면 `native/taide-remote-web/` 기준입니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| base-protocol-5 | fixed | `src/remote-domains/shell.rs`(`open_welcome`) | `remote_surfaces_tests::영역_밖_24개_변형은_서버_dto로_읽히는_명령_인자_또는_무동작으로_연결된다` |
| base-protocol-6 | fixed | `src/remote-surfaces.rs`(`Rejection`·`rejection`·`RemoteRequests`·`unsent`·`report_rejection`), `src/browser-editor.rs`(`RemoteActions::invoke`·`send`·응답/끊김 분기·`Feedback::Notice`) | `git_mutation의_서버_거부는_원본처럼_오류_toast로_올라온다`, `그룹_표시_슬롯_명령의_서버_거부는_오류_toast이고_원본이_무시하는_명령은_조용하다`, `연결이_끊겨_거부된_mutation은_원격_끊김_오류로_알리고_무시_명령은_조용하다`, `tests/explorer-ui.rs` 2건 |
| base-protocol-7 | fixed | `src/remote-surfaces-tests.rs`(24개 표를 서버 DTO 역직렬화로) | 위 24개 표 검사 |
| base-protocol-9 | fixed | `src/remote-domains/commands.rs`(`ProjectFiles`·`show_palette`), `src/remote-surfaces.rs`(`observe_project_files`·`project_file_index`), `src/browser-editor.rs` | `quick_open::처음_연_퀵_오픈은_목록_응답이_오면_같은_검색어에서도_파일_행을_보인다` |
| base-protocol-10 | fixed | `src/remote-domains/commands.rs`(`ProjectFiles::disconnected`), `src/remote-domains/shell.rs`(`SystemUsageQueries`, 9절), `src/browser-editor.rs`(끊김 분기에서 `project_files.disconnected()`·`system_usage.disconnected()`) | `quick_open::응답_전에_연결이_끊기면_재연결_뒤_목록을_다시_요청한다`, `system_usage::끊길_때_대기_중_사용량_조회를_버리고_재연결_뒤_다시_읽어_반영한다`(9절) |
| base-protocol-11 | fixed | `docs/quality-assurance/2026-12-04-native-lane-rw-shell-c1.md`·`rw-terminal-agent-g2.md`·`rw-git-f1.md`(+ 같은 오해가 있던 `rw-git-f2.md`·`rw-shell-c4.md`), 기능표 remote 행 | 문서마다 근거 검사 이름을 붙임(4절) |
| base-protocol-12 | fixed | `src/remote-domains/git.rs`(`RevertHead`, `HEAD_REV`) | `revert_head는_원본처럼_head를_되돌리는_git_revert_commit을_보낸다` |
| base-protocol-13 | fixed | `src/remote-domains/commands.rs`(`cycle_tab`·`focused_leaf`) | `분할_레이아웃의_탭_순환은_포커스_pane의_탭_사이를_돈다`, `포커스_pane에_탭이_하나면_탭_순환은_명령을_보내지_않는다` |
| base-protocol-15 | fixed | `src/shell.rs`(`Rc<ShellSnapshot>`·`shared_snapshot`), `src/browser-shell.rs`·`src/browser-workbench.rs`(`shared_snapshot`), `src/web-entry.rs` | `tests/shell.rs` `프레임마다_꺼내는_공유_snapshot은_복제하지_않고_갱신_뒤에만_바뀐다` |
| shell-1 | fixed | base-protocol-5와 같은 수정 | base-protocol-5와 같음 |
| shell-5 | partial | base-protocol-6과 같은 수정, C1 QA 105행 갱신 | `그룹_표시_슬롯_명령의_서버_거부는_오류_toast이고_원본이_무시하는_명령은_조용하다` |
| shell-7 | fixed | base-protocol-9와 같은 수정 | base-protocol-9와 같음 |
| shell-8 | fixed | `ProjectFiles`(실패를 관찰 동안 기억), `browser-editor.rs`(목록 실패 toast 제거) | `quick_open::목록_실패는_같은_퀵_오픈_동안_재요청도_toast도_없고_다시_열면_재시도한다` |
| shell-9 | fixed | base-protocol-13과 같은 수정 | base-protocol-13과 같음 |
| git-1 | partial | base-protocol-12와 같은 수정, F2 QA 갱신 | base-protocol-12와 같음 |
| git-2 | partial(9절) | 공통 거부 경로(mutation), `src/remote-domains/git.rs`(`status_errors`·`status_error`) | `git_mutation의_서버_거부는_원본처럼_오류_toast로_올라온다`, `비저장소_git_status_거부는_status_오류로_남는다` |
| explorer-search-9 | partial | 공통 거부 경로, `src/explorer-ui.rs`(`errors`·`take_errors` 제거, `failed(&Request)`), `src/remote-surfaces.rs`(`finish_explorer` 전송 실패 보고), `src/browser-editor.rs`(`show_explorer_delete`·`send_explorer_request`·Rows 재요청을 `send`로) | `tests/explorer-ui.rs` `파일_만들기_이름_변경_붙여넣기_삭제의_서버_거부는_원본처럼_오류_toast로_올라온다`, `보낼_수_없는_파일_조작은_오류로_알리고_트리_명령_실패는_알리지_않는다` |
| test-quality-13 | partial | `src/browser-editor.rs`(`let _ = self.workbench.invoke` 10곳을 `send`로, prune·didOpen/didChange·initialize 순서/되감기), `src/remote-domains/editor.rs`(`LspState::sent_revision`·`unsent`) | `tests/lsp-d4.rs` `보내지_못한_didopen과_didchange는_되감아_다음_프레임에_다시_보낸다` |

판정의 근거 범위(2026-12-13 리뷰 반영): 위 표의 fixed(그리고 partial의 고친 부분)는 host 검사가 영역 상태·공통 경로의 동작을 확인했다는 뜻이고, wasm 전용 접착 줄의 실행 확인까지 뜻하지 않습니다. 아래 줄은 wasm `cargo check`와 코드 읽기로만 확인했고 실행 확인은 7절 브라우저 실기입니다.

| id | 실행하지 않은 wasm 접착 줄 | 7절 실기 행 |
| --- | --- | --- |
| base-protocol-6, explorer-search-9, git-2 | `BrowserEditor`의 `RemoteActions::invoke`(seq 기록)·`send`, `poll` 응답 분기 맨 앞의 `remote_requests.response`, 끊김 분기의 `remote_requests.disconnected`, `report_rejection` → `Feedback::Ipc`/`Notice` → toast 렌더 | 2, 3, 4, 5, 8 |
| base-protocol-9, base-protocol-10, shell-7, shell-8 | `BrowserEditor::observe_project_files`·`project_file_index`, `poll`의 `project_files.response`·`system_usage.response`와 끊김 분기의 `disconnected()` 호출, `request_system_usage` | 6, 7, 8, 11 |
| base-protocol-15 | web-entry `show`·`raw_input`의 `shared_snapshot()` 호출 | 10 |
| test-quality-13 | `BrowserEditor`의 didOpen/didChange 전송·되감기, prune 기록, initialize 실패 처리 | 해당 행 없음(LSP는 channels 묶음 7절 6행) |
| base-protocol-5, base-protocol-7, base-protocol-12, base-protocol-13, shell-1, shell-9 | 없음. 명령은 제품 surface(`RemoteSurfaces::dispatch`, `commands::State::execute`)가 만들고 검사는 그 인자를 서버 DTO로 되읽음. 서버 왕복은 실기 1·9행 | 1, 9 |

partial의 남은 것:

- shell-5: 원본은 그룹 수정 대화상자를 rename·setColor가 성공할 때까지 열어 두고(`src/widgets/app-sidebar/sortable-project-group-header.tsx` 79-87), 그룹 만들기도 `onSuccess`에서만 닫습니다(`app-sidebar.tsx` 124-128). 원격은 전송 성공 때 닫습니다(`remote-domains/shell.rs` `submit_group`). 대화상자 응답 대기는 셸 영역 상태라 rw-fix-shell 몫입니다(같은 계열 shell-2가 그 lane에 있음). 거부 toast와 C1 문서는 고쳤습니다.
- git-2(2026-12-13 리뷰 반영으로 fixed에서 낮춤): mutation 거부 toast와 `git_status` 오류 보관은 고쳤습니다. finding이 말한 사용자 화면, 곧 비저장소 프로젝트에서 "저장소 아님/초기화" 화면에 닿는 것은 아직 안 됩니다. `git::State::status_error`를 읽어 그 화면(`git-scm.rs`의 `Some(Err)` 분기)을 그리는 원격 SCM 뷰가 없기 때문입니다(git-7, rw-fix-git). AI 커밋 메시지 실패 toast는 git-3, 성공 toast는 rw-fix-git 몫입니다.
- git-1: 원본 `git.commands.ts` 14-21행은 결과의 `conflicted`로 `git.revertSuccess`(success)/`git.revertConflict`(warning) toast를 띄웁니다. 원격 `RemoteActions`에는 success·warning toast가 없고 그래프 메뉴 `Revert`의 성공 toast도 없으므로 rw-fix-git(git-12 계열)에서 함께 다룹니다. 명령과 검사는 고쳤습니다.
- explorer-search-9: 원본은 만들기·이름 변경 실패 때 toast와 함께 draft 입력에 오류를 표시합니다(`use-explorer-entry-crud.ts` 124-127·171-174). 원격은 draft 완료(`create_finished`·`rename_finished`)를 아예 부르지 않아(explorer-search-3, rw-fix-explorer) draft 오류 표시는 그 연결과 함께 해야 합니다. toast와 `errors` 누적은 고쳤습니다.
- test-quality-13: LSP 완성·정의 요청(`calls` 큐)의 대기 상태와 `initialized` 알림은 전송 실패 때 되감지 않습니다(원본도 `sendLspMessage(...).catch(() => undefined)`로 버림, `lsp-session-registry.ts` 269·341). `remote-domains/editor.rs` 395행 `let _ = cursor;`와 2219행 `let _ = AiState::submit_inline_edit(..)`(UI trait이 `()`를 반환)는 AI 인라인 편집 영역이라 rw-fix-editor 몫입니다.

## 2. 원본 근거와 명령군별 처리 표(메인 채택 결정 1)

원본 TS에서 invoke는 Promise이고 거부는 호출부의 `onError`/`catch`가 처리합니다. 원격 클라이언트가 끊길 때 대기 중 invoke는 `{code:'Localized', message:{kind:'Internal', key:'error.remote.disconnected', ...}}`로 거부됩니다(`src/shared/lib/remote/remote-ws-client.ts` 55-64, 134-137). 원본 query client는 `retry: 0`이고 전역 mutation `onError`가 없습니다(`src/app/query-client.ts` 10-16, `MutationCache` 사용처 없음). 그래서 `onError` 없이 부른 `mutate`와 query의 실패는 화면에 나오지 않습니다.

| 명령군 | 원본 처리 | 원본 근거 | 원격 `rejection` |
| --- | --- | --- | --- |
| `project_open` | `toast.error(describeIpcError)` | `app-sidebar.tsx` 96-101·183, `welcome-container.tsx` 82, `project.query.ts` 59 | Describe |
| `project_open_in_slot` | toast | `app-sidebar.tsx` 103-109, `use-project-drag.ts` 127 | Describe |
| `project_group_create`·`_rename`·`_set_color`·`_set_collapsed`·`_set_members`·`_delete`·`_open` | toast | `app-sidebar.tsx` 111-128, `sortable-project-group-header.tsx` 73-87·99·139 | Describe |
| `project_set_display` | toast | `sortable-project-icon.tsx` 119 | Describe |
| `shell_slot_close` | toast | `app-shell.tsx` 88-89 | Describe |
| `project_activate` | 레일 클릭은 무시(`onError` 없음), 환영 최근 목록은 toast | `app-sidebar.tsx` 141, `welcome-container.tsx` 79 | Ignore(6절 3번) |
| `project_close` | 레일 메뉴는 무시, 탐색기 다시 열기는 toast | `sortable-project-icon.tsx` 170, `explorer-container.tsx` 252 | Ignore(6절 3번) |
| `project_reorder`·`project_group_reorder` | 무시 | `use-project-drag.ts` 86-118 | Ignore |
| `layout_open_tab`(환영·설정·파일·diff·터미널·검색) | toast | `pane-tab-bar.tsx` 154, `app-shell.tsx` 93-96, `layout.query.ts` 117-163·248-276, `git-panel-container.tsx` 208-218 | Describe |
| `layout_open_tab_in_split`·`layout_open_untitled`·`layout_reopen_closed`·`layout_move_tab_to_window` | toast | `explorer-container.tsx` 157, `pane-tab-bar.tsx` 120·127·173, `command-palette.tsx` 232, `editor-area.tsx` 143 | Describe |
| `layout_close_tab` | toast(여러 탭 닫기는 NotFound만 건너뜀) | `terminal-session.tsx` 275, `close-tabs-serially.ts` | Describe(6절 4번) |
| `layout_activate_tab`·`_move_tab`·`_split`·`_pin_tab`·`_set_preview`·`_focus_pane`·`_resize`·`_set_shell_view`, `session_set_window_chrome`·`_set_shell_slot_sizes`·`_focus_shell_slot` | 무시 | `editor-area.tsx` 174-203·484-503, `pane-tab-bar.tsx` 198-225, `pane-node-view.tsx` 83, `project-shell.tsx` 70, `use-window-chrome.ts` 41, `app-shell.tsx` 216 | Ignore |
| `system_reveal_path`·`system_open_path` | toast | `explorer-container.tsx` 207-208, `pane-tab-bar.tsx` 208 | Describe |
| `file_create`·`file_rename` | toast(+ draft 오류) | `use-explorer-entry-crud.ts` 124-127·171-174 | Describe |
| `file_delete`·`file_copy` | toast | `use-explorer-entry-crud.ts` 187-188, `use-explorer-clipboard.ts` 72-73 | Describe |
| `tree_rows`·`tree_toggle`·`tree_collapse_all`·`tree_reveal`·`tree_refresh` | 무시(query, `mutate` 단독, `catch {}`) | `explorer-container.tsx` 258·306, `use-explorer-auto-reveal.ts` 85-86 | Ignore |
| `git_stage`·`_unstage`·`_discard`·`_commit`·`_pull`·`_push`·`_branch_checkout`·`_checkout_remote_branch`·`_branch_create`·`_stash_*` | toast | `git-panel-container.tsx` 109-206·273-275 | Describe |
| `git_revert_commit`·`git_tag_create`·`git_tag_delete` | toast | `commit-graph.tsx` 87-124, `git.commands.ts` 14-21 | Describe |
| `git_stage_hunk`·`git_unstage_hunk`·`git_stage_lines` | toast | `diff-pane.tsx` 113, `use-editor-git-gutter-and-conflicts.ts` 127·156·278-289 | Describe |
| `ide_resolve_diff` | toast | `claude-diff-pane.tsx` 110-135 | Describe |
| `git_init` | `toast.error(t('git.initFailed'))` | `git-panel-container.tsx` 142-143(데스크톱 `domains/git.rs` 1483도 같음) | Notice(`git.initFailed`) |
| `git_status` | 오류면 "저장소 아님" 화면 | `git-panel-container.tsx` 247-255 | Ignore + `git::State::status_error` 보관 |
| `git_branches`·`git_log`·`git_file_log`·`git_commit_files`·`git_tags`·`git_diff_*`·`git_show_file` | query, toast 없음 | `git.query.ts` | Ignore |
| `search_list_files` | query, toast·재시도 없음, 다시 켤 때 재요청 | `command-palette.tsx` 125-132, `search.query.ts` 27-32 | Ignore + `ProjectFiles` 실패 상태 |
| `system_usage_get`·`system_usage_breakdown` | query, toast 없음 | `status-bar-content.tsx` 55, `system-usage-modal.tsx` 32 | Ignore(6절 5번) |
| `lsp_send`·`lsp_stop` | `.catch(() => undefined)` | `lsp-session-registry.ts` 269·341·406·415 | Ignore |
| `file_prune_mirrors`·`file_prune_untitled_mirrors` | `.catch(() => undefined)` | `editor-area.tsx` 428-443 | Ignore |
| `search_run` | 검색 패널이 직접 처리(live가 아니면 toast) | `use-search-run.ts` 131-175 | Ignore(탐색기 `Pending::Search`가 처리, channels 묶음) |

표에 없는 명령은 Ignore입니다. 설정 화면·테마·스니펫·앱 파일·선호 설정 쓰기처럼 `BrowserWorkbench`·`BrowserEditor`가 자체 추적기로 보내는 명령은 이 경로를 지나지 않고 기존 추적기의 오류 처리를 유지합니다.

## 3. 구현

- 공통 경로(`src/remote-surfaces.rs`): `rejection(command)`가 2절 표를 담고 `Rejection::{Ignore, Describe, Notice(key)}`를 돌려줍니다. `RemoteRequests::sent(seq, command)`는 Ignore가 아닌 seq만 기록하고, `response(seq, result)`는 기록된 seq의 `Err` payload를 서버 `AppError`로 읽어(`rejected_error`, 읽을 수 없으면 기존과 같은 `"remote command rejected"`) `Rejected`를 돌려주며, `disconnected(rejected)`는 끊김으로 거부된 seq를 `remote_disconnected()` 오류로 돌려줍니다. 보내지 못한 invoke는 `unsent(command, error)`로 같은 표를 따릅니다. `RemoteActions::report_rejection`은 기본으로 `notify_error`/`toast_error`를 부르고, `BrowserEditor`는 `Feedback::Ipc`/`Feedback::Notice`(locale이 준비된 뒤 `presentation::message(locale, key)` toast)로 보냅니다.
- `BrowserEditor`: `RemoteActions::invoke`가 seq를 `RemoteRequests`에 기록합니다. `poll`의 응답 분기 맨 앞에서 `remote_requests.response`, 끊김 분기에서 `remote_requests.disconnected(rejected)`를 부릅니다. `forbidden_responses`·`FORBIDDEN_TOAST_COMMANDS`는 지웠습니다. 직접 `workbench.invoke`를 부르던 탐색기 삭제·follow-up·Rows 재요청과 `let _ = self.workbench.invoke(..)` 10곳은 `BrowserEditor::send`(같은 `RemoteActions::invoke` + `unsent` 보고)로 바꿨습니다.
- 영역 상태: `git::State`는 `git_status` 거부를 `status_errors`에 두고 성공하면 지웁니다(`status_error`). `ExplorerUi`의 아무도 읽지 않던 `errors`·`take_errors`를 지우고 `failed(&Request)`는 Rows 재요청 표시만 되돌립니다. `RemoteSurfaces::finish_explorer`는 전송 실패를 `unsent`로 보고합니다. 끊김 오류 상수는 `remote_surfaces::remote_disconnected` 하나로 모았습니다.
- 퀵 오픈(`remote_commands::ProjectFiles`): 데스크톱 `command-palette.rs` `FileIndexes`의 최소형입니다. 팔레트가 매 프레임 `observe_project_files(Files 모드면 project)`를 부르고, 관찰 대상이 바뀌면 실패 기록을 지웁니다. 목록은 응답마다 revision을 올려 저장하고, 응답 전에는 `paths: None`·`is_pending: true`, 실패는 `paths: None`·`is_pending: false`(→ "결과 없음")입니다. 끊기면 대기 seq를 비웁니다. `RemoteActions::request_project_files`·`project_files`는 `observe_project_files`·`project_file_index`로 바꿨습니다.
- 탭 순환: 포커스 pane id로 leaf를 찾고(`focused_leaf`) 탭이 2개 이상일 때만 `ActivateTab`을 보냅니다(데스크톱 `shell_keymap.rs` 328-331·456-461, 원본 `editor-area.tsx` 180-186).
- 환영 탭: `"kind": TabKind::Welcome`(원본 `pane-tab-bar.tsx` 154 `{kind:'welcome'}`, 제목 `WELCOME_TAB_TITLE = 'Welcome'`).
- RevertHead: `git_revert_commit {projectId, rev: "HEAD"}`(원본 `git.commands.ts` 12-21, 데스크톱 `domains/git.rs` 2271-2276, 서버 `remote-git.rs` 299-301).
- snapshot(메인 채택 결정 5): `ShellState`가 `Rc<ShellSnapshot>`을 보관하고 `shared_snapshot()`이 참조 수만 올립니다. `rebuild_snapshot`은 원래도 매번 새 값을 만들었으므로 동작은 같습니다. web-entry `show`·`raw_input`이 `shared_snapshot()`을 씁니다.
- 지시의 "이 lane이 고치는 파일" 밖의 수정: `src/shell.rs`(`ShellState` snapshot 보관 형태)와 `src/web-entry.rs`(두 줄)는 base-protocol-15가 가리킨 복제 지점이라 최소로 바꿨습니다. `src/remote-domains/commands.rs`의 `palette_inspection`은 `#[cfg(feature = "inspection")]` 검사용 접근자입니다.
- 전송 실패 순서(메인 채택 결정 4): 미러 prune은 두 호출을 모두 보낸 프로젝트만 기록합니다. didOpen/didChange는 보내기 전 `LspState::sent_revision`을 읽고, 실패하면 `unsent`로 되감아(열기는 열림 기록 삭제, 변경은 revision 복원) 다음 프레임에 다시 보냅니다. 정의 위치 대기(`pending_definition`)는 `layout_open_tab`을 보낸 뒤에만 기록합니다. initialize를 보내지 못하면 세션을 `spawn_failed`로 둡니다.

## 4. 실패 검사 → 통과 기록

실패 확인(구현 전, 2026-12-13): `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --locked --offline --target-dir <lane target>` exit 101, 새 검사 16건 실패(`--lib` 10, `--test explorer-ui` 2, `--test lsp-d4` 1, `--test shell` 1; 퀵 오픈 3건은 처음에 하네스가 `TexturesDelta`를 비우지 않아 epaint 단언으로 실패해, 기존 렌더 검사처럼 `output.textures_delta.clear()`를 넣고 다시 실행해 아래 결함 단언으로 실패함을 확인). 공통 경로는 먼저 기존 동작(6개 명령)을 그대로 옮긴 `RemoteRequests`로 검사를 실행했습니다.

| 검사 | 실패 출력 |
| --- | --- |
| `영역_밖_24개_변형은_서버_dto로_읽히는_명령_인자_또는_무동작으로_연결된다` | `kind: invalid type: string "welcome", expected internally tagged enum TabKind` |
| `revert_head는_원본처럼_head를_되돌리는_git_revert_commit을_보낸다` | `left: "git_undo_last_commit"`, `right: "git_revert_commit"` |
| `git_mutation의_서버_거부는_원본처럼_오류_toast로_올라온다` | `left: "[]"`(보고 0건), right: commit·pull·checkout Describe + `Notice("git.initFailed")` |
| `비저장소_git_status_거부는_status_오류로_남는다` | `left: "None"`, right: `error.git.repositoryNotFound` |
| `그룹_표시_슬롯_명령의_서버_거부는_오류_toast이고_원본이_무시하는_명령은_조용하다` | `left`: 환영 탭(`layout_open_tab`) 1건만, right: 슬롯·멤버·표시·그룹 열기·환영 5건 |
| `연결이_끊겨_거부된_mutation은_원격_끊김_오류로_알리고_무시_명령은_조용하다` | `left: "[]"`, right: `error.remote.disconnected` 1건 |
| `분할_레이아웃의_탭_순환은_포커스_pane의_탭_사이를_돈다` | `tab.cycleNext: []`, `left: 0`, `right: 1` |
| `quick_open::처음_연_퀵_오픈은_목록_응답이_오면_같은_검색어에서도_파일_행을_보인다` | 응답 뒤 행 `left: 0`, `right: 2` |
| `quick_open::목록_실패는_같은_퀵_오픈_동안_재요청도_toast도_없고_다시_열면_재시도한다` | `search_list_files` 횟수 `left: 2`, `right: 1` |
| `quick_open::응답_전에_연결이_끊기면_재연결_뒤_목록을_다시_요청한다` | `left: 1`, `right: 2` |
| `파일_만들기_이름_변경_붙여넣기_삭제의_서버_거부는_원본처럼_오류_toast로_올라온다` | `left: "[]"` |
| `보낼_수_없는_파일_조작은_오류로_알리고_트리_명령_실패는_알리지_않는다` | `left: "[]"`, right: `Describe(Internal("file_create: Closed"))` |
| `보내지_못한_didopen과_didchange는_되감아_다음_프레임에_다시_보낸다` | 되감기 뒤 `open_document`가 `None`(`unwrap` on `None`) |
| `프레임마다_꺼내는_공유_snapshot은_복제하지_않고_갱신_뒤에만_바뀐다` | `assertion failed: Rc::ptr_eq(&first, &again)` |

`포커스_pane에_탭이_하나면_탭_순환은_명령을_보내지_않는다`는 구현 전에도 통과했습니다(분할이면 무조건 None이었으므로). 새 구현이 포커스 leaf를 찾은 뒤에도 탭 1개면 보내지 않는지(데스크톱 `tabs.len() > 1`)를 지키는 회귀 검사로 남깁니다. 루트가 Leaf이고 탭이 1개일 때 같은 탭으로 `ActivateTab`을 보내던 구현 전 동작은 이 검사가 덮지 않습니다(8절).

검사 구성:

- 서버가 보내는 값은 서버 타입을 직렬화했습니다. 오류 payload는 `serde_json::to_value(AppError)`(`remote-gateway.rs` 44-47)이고, Git 거부는 서버 `git_command_failed`·`discover`(`crates/taide-git/src/service.rs` 84-92·2139-2150)와 같은 `Localized` 형태, 파일 거부는 `taide-file` `service.rs` 148행 `InvalidArgument("already exists: ..")`·`error.file.copyIntoSelf`·`error.file.trashFailed` 형태입니다. 응답은 서버 인코더 `taide_remote_wire::protocol::response_frame`로 만들고 브라우저가 쓰는 `Client::text`로 읽습니다(검사 Recorder의 `invoke`가 실제 `Client::invoke`로 seq를 받음). 퀵 오픈 목록은 서버 반환형 `Vec<String>`(`search_actions.rs` 182)을 직렬화했습니다.
- 클라이언트가 보내는 인자는 서버 `argument()`(`remote-gateway.rs` 55-58)처럼 필드별 `serde_json::from_value`로 서버 타입(`ProjectId`·`TabKind`·`Option<PaneId>`·`TabWindowTarget`·`OpenProjectInSlotRequest`·`ProjectGroupId`·`ProjectDisplayPatch`·`CommitOptions`·`TagCreateOptions`)으로 읽어 단언합니다. 구현이 만든 JSON을 기대값으로 복사하지 않았습니다.
- 진입 경로: `BrowserShell`·`BrowserWorkbench`·`BrowserEditor`는 wasm32 전용이라 host 검사가 만들 수 없습니다(`src/lib.rs` 49-75). 검사는 그 경로가 부르는 host 함수를 같은 순서로 지납니다. 응답은 `RemoteRequests::response`(=`BrowserEditor::poll` 응답 분기 맨 앞) → 영역 응답(`git::State::response_with`·`ExplorerUi::response`·`ProjectFiles::response`), 끊김은 `Client::closed`의 `rejected` → `RemoteRequests::disconnected` → `ProjectFiles::disconnected`(=`poll` 끊김 분기)입니다. 명령은 제품이 부르는 surface(`RemoteSurfaces::dispatch`·`finish_explorer`·`show_palette`, `commands::State::execute`)로 냅니다. 퀵 오픈 검사는 실제 UI `Palette`를 `RemoteSurfaces::prepare`·`show_palette`로 그리고 `Palette::inspection` 행을 읽으며, 팔레트 닫기는 Escape 키 입력입니다. `BrowserEditor`의 접착 줄(`RemoteActions` 구현, `send`, `poll` 분기, `report_rejection`)은 wasm `cargo check`와 코드 읽기로만 확인했고 실행 확인은 7절 실기입니다.

통과(구현 뒤): 같은 명령 exit 0, 23개 target 합계 184 통과(구현 전 170 + 새 14: lib 70→80, `explorer-ui` 15→17, `lsp-d4` 15→16, `shell` 5→6). 기존 24개 표 검사는 같은 24개 변형을 서버 DTO 단언으로 바꾸며 이름을 `..._서버_dto로_읽히는_...`으로 바꿨고, `revert와_tag는_원본_인자로_보낸다`는 `RevertHead`를 새 검사로 옮기고 나머지 3개 명령을 서버 DTO로 단언합니다.

## 5. 검증 명령과 결과

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-protocol`.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast` (시작 시, 앞 묶음 변경 포함) | exit 0, 170 통과 |
| 같은 명령(새 검사 추가, 구현 전) | exit 101, 새 16건 실패(4절) |
| 같은 명령(구현 뒤, fmt 반영 뒤 최종 코드) | exit 0, 184 통과 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry` | exit 0. 경고는 기존 것(UI crate dead code, `remote-domains/preview.rs`)뿐 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib` | exit 0. probe 빌드는 canvas가 없어 `show_feedback`이 쓰이지 않으므로 `Feedback` 변형 필드 "never read" 경고가 원래 있었고, 새 `Feedback::Notice`가 같은 경고를 1건 더합니다 |
| `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` | 첫 실행 exit 1(이번에 바꾼 3개 파일만) → `cargo fmt` 적용 뒤 exit 0, 다른 파일 변화 없음 |

UI crate·앱 crate·`taide-model`·Cargo.toml·Cargo.lock은 바꾸지 않았으므로 UI·앱 검사는 이 묶음의 검증 대상이 아닙니다. 새 사용자 문구는 없고 `git.initFailed`·`error.remote.disconnected`는 세 카탈로그에 있는 원본 키입니다.

## 6. 원본과 다르게 둔 점

1. 공통 경로는 명령 이름으로 분류합니다. 원본은 호출부마다 `onError`를 정하므로 같은 명령이 호출부에 따라 다르게 처리되는 경우가 있습니다. 원격에서 그 명령이 실제로 나가는 주 경로를 기준으로 정했습니다.
2. `rejected_error`는 오류 payload가 `AppError`로 읽히지 않으면 기존과 같은 `AppError::Internal("remote command rejected")`로 보고합니다. 원본은 받은 값을 그대로 `describeIpcError`에 넘깁니다.
3. `project_activate`·`project_close`: 원격의 주 경로는 레일 클릭·레일 메뉴이고 원본은 이때 오류를 무시합니다. 그래서 환영 최근 목록에서 이미 열린 프로젝트를 고를 때(`SelectRecentProject`→`ActivateProject`)와 탐색기 "다시 열기"(`ReopenProject`)의 거부도 조용합니다. 원본은 이 두 호출부에서 toast를 띄웁니다. 호출부별 정책이 필요하면 `RemoteActions`에 정책을 넘기는 invoke가 있어야 하므로 이번 묶음에서 만들지 않았습니다.
4. `layout_close_tab`은 Describe입니다. 원본 여러 탭 닫기(`close-tabs-serially.ts`)는 NotFound를 조용히 건너뛰지만 원격 셸 영역의 여러 탭 닫기는 이 표 이전부터 모든 거부를 toast로 냈습니다(앞 `FORBIDDEN_TOAST_COMMANDS`). NotFound 구분은 셸 영역의 닫기 batch(rw-fix-shell)와 함께 정해야 합니다.
5. 시스템 사용량(`system_usage_*`)과 퀵 오픈 목록의 실패 toast를 지웠습니다. 원본은 둘 다 query라 toast가 없고, 원격은 3초 폴링·매 프레임 재요청마다 toast를 쌓았습니다.
6. 동기 invoke 실패(`InvokeError`, 원격 클라이언트에서는 Disposed·Expired·seq 소진·인코딩 실패만): 이번에 고친 경로(`BrowserEditor::send`, `finish_explorer`)는 표를 따르지만, 기존 호출부(`remote-domains/shell.rs` `send`, `git::State::send`, `commands::State::mutate`, `RemoteSurfaces::send` 등)는 표와 관계없이 `notify_error`를 그대로 부릅니다. 끊긴 동안의 invoke는 `Client`가 큐에 넣고 재연결 때 보내므로(`crates/taide-remote-wire/src/client.rs` 126-149) 이 차이는 세션 만료·폐기 뒤에만 보입니다.
7. 미러 prune은 두 호출을 모두 보냈을 때만 기록합니다. 원본은 먼저 기록하고 실패를 무시합니다(`editor-area.tsx` 429-442). 전송 자체가 실패하면 다음 프레임에 다시 보내는 점만 다르고, 서버 거부는 원본처럼 무시합니다(메인 채택 결정 4).

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 원격 탭 바 메뉴 → 환영 탭 열기 | 환영 탭이 열림(오류 toast 없음) | 24개 표 검사가 서버 DTO로 되읽음. 실제 서버 왕복은 미실행 |
| 그룹 이름을 서버가 거부할 값으로 바꾸기, 허용되지 않는 슬롯 위치로 프로젝트 끌어 놓기 | 오류 toast(서버 메시지) | 그룹·슬롯 거부 검사. toast 렌더는 미확인 |
| 스테이징 없이 hook이 실패하는 저장소에서 커밋, 인증 실패 pull, dirty tree에서 체크아웃 | 각각 오류 toast | git mutation 거부 검사 |
| 비저장소 프로젝트에서 git 초기화가 실패하는 경우 | `git.initFailed` 문구 toast | 같은 검사의 Notice |
| 탐색기에서 이미 있는 이름으로 만들기·이름 변경, 폴더를 자기 안에 붙여넣기 | 오류 toast | 탐색기 거부 검사(draft 오류 표시는 아직 없음) |
| ⌘P를 처음 열기 | 로딩 뒤 파일 목록이 바로 보임(글자 입력 불필요) | 퀵 오픈 검사 |
| 루트가 사라진 프로젝트에서 ⌘P | "결과 없음", toast 없음, 프레임마다 요청이 늘지 않음(개발자 도구 Network/WS) | 퀵 오픈 실패 검사 |
| ⌘P를 연 직후 서버를 재시작(끊김→재연결) | 재연결 뒤 목록이 채워짐, 끊김 중 대기하던 mutation은 `error.remote.disconnected` toast | 끊김 검사 2건 |
| 편집 영역을 좌우로 분할한 뒤 Ctrl+Tab·Ctrl+Shift+Tab | 포커스 pane 안에서 탭이 순환 | 탭 순환 검사 |
| 프로젝트·탭이 많은 상태에서 터미널 탭 표시 중 Performance 프로파일 | `ShellSnapshot` 깊은 복제(`clone`)가 프레임마다 나타나지 않음 | `Rc` 공유 검사. 체감 프레임 시간은 미측정 |
| 상태바 시스템 사용량이 보이는 상태에서 서버 재시작(끊김→재연결), 이어서 사용량 상세를 연 채 서버가 사용량 조회를 거부하는 경우 | 재연결 뒤 사용량 표시가 다시 갱신됨, 조회 실패 때 오류 toast 없이 마지막 값이 남음 | `system_usage::*` 검사 2건(9절). `poll` 끊김 분기의 호출은 미실행 |

## 8. 테스트 부채와 남은 것

- `BrowserEditor`·`BrowserShell`·`BrowserWorkbench`의 wasm 접착 줄은 host에서 실행할 수 없어 실기로만 확인됩니다(7절). 이 crate에는 wasm 검사 실행기가 없고 의존 추가는 이 lane에서 하지 않습니다. 갱신(2026-12-13 리뷰 반영): 시스템 사용량의 대기 정리와 실패 무시는 처음에 host 검사가 없었으나, 대기·값을 `remote_shell::SystemUsageQueries`로 옮기고 `system_usage::*` 검사 2건을 더했습니다(9절). 남은 것은 `poll` 끊김 분기가 `system_usage.disconnected()`를 부르는 접착 줄 하나이고 실기 11행으로 확인합니다.
- shell-5 대화상자 응답 대기, git-1 되돌림 성공·충돌 toast, explorer-search-9 draft 오류, test-quality-13 LSP 요청 대기 상태와 `editor.rs` 2곳은 1절의 각 lane 몫입니다.
- `git::State::status_error`를 "저장소 아님" 화면으로 그리는 원격 SCM 뷰는 아직 없습니다(git-7, rw-fix-git).
- 탭 순환: 루트가 Leaf이고 탭이 1개인 경우는 검사가 없습니다(재현: 탭 1개 프로젝트에서 Ctrl+Tab 뒤 `layout_activate_tab`이 나가지 않아야 함, 생략 이유: 같은 `tabs.len() < 2` 분기를 분할 검사가 지남, 남은 위험: 낮음, 실행 시점: rw-fix-shell이 탭 순환을 다시 만질 때).
- 퀵 오픈 목록의 `fs:changed` 무효화와 `layout_open_tab` NotFound 때의 목록 무효화(원본 `layout.query.ts` 271행)는 없습니다(C4 QA 59행의 기존 남은 것).
- E3 QA의 검색 채널 주장(base-protocol-11의 E3 부분)은 앞 channels 묶음이 갱신 줄을 이미 붙였으므로 이번에 다시 고치지 않았습니다.

## 9. 리뷰 반영 수정(2026-12-13)

lane 리뷰의 차단 항목은 없었고, 과대 판정 3건과 비차단 항목을 아래처럼 처리했습니다. channels 묶음에 속한 항목(base-protocol-1·2·3, explorer-search-5의 근거 범위, `discard_explorer`, 검색 이탈 검사)은 channels QA 9절에 적었습니다.

### 9.1 과대 판정

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| git-2가 fixed인데 남은 것에 "저장소 아님" 화면을 그릴 수 없다고 적음 | 맞음. `git::State::status_error`를 읽는 제품 경로가 없음(`native/taide-remote-web`에서 `rg status_error`는 `remote-domains/git.rs` 정의와 `remote-surfaces-tests.rs` 검사만 나옴). finding의 실패 시나리오 중 그 화면 도달 부분이 남음 | partial로 낮춤(1절 표와 partial 목록) |
| base-protocol-10의 시스템 사용량 대기 정리는 host 검사가 없음 | 맞음. `pending_system_usage`가 wasm 전용 `BrowserEditor`의 필드였음 | 근거 보강: 대기 seq·요약·breakdown 값을 host 타입 `remote_shell::SystemUsageQueries`(`sent`·`response`·`disconnected`·`usage`·`processes`·`call`)로 옮기고 `BrowserEditor`는 그 타입을 부르기만 함. 검사 2건 추가(9.3). 퀵 오픈 부분과 같은 수준(host 타입 검사 + `poll` 접착 줄은 실기)이 되어 fixed 유지 |
| base-protocol-1·2·3, explorer-search-5는 wasm 접착 줄을 실행하지 않았으므로 7절과 함께 읽어야 정직함 | 맞음 | 판정 표 바로 아래에 근거 범위 표를 두어 판정 자체가 범위를 말하게 함(channels QA 1.1, 이 문서 1절의 같은 표) |

### 9.2 비차단 항목

| 항목 | 처리 |
| --- | --- |
| private `BrowserEditor::send`의 `///` doc 주석 | 지움(lane 규칙은 공개 API의 doc 주석만 허용) |
| `discard_explorer`의 `search_cancel` 전송 실패가 `notify_error` toast | 고침. channels QA 9절 |
| `MAX_PENDING_FRAMES` 바이트 상한 | 하지 않음. channels QA 9절 |
| 퀵 오픈 검사의 `FilesRecorder` 배선은 검사 전용 | 유지. 새 `system_usage` 검사도 같은 방식(`UsageRecorder::request_system_usage`가 `BrowserEditor::request_system_usage`와 같은 두 호출)이며, `BrowserEditor` 쪽은 wasm check와 7절 11행 |
| E3·C1·C4·G2·F1·F2 QA의 옛 문장 | 유지. 각 문서의 갱신 줄이 옛 주장이 사실이 아니었음을 적고 있음 |
| `flush_search_channels`가 End에서만 매핑을 지움 | 유지. 서버는 sink drop 때 End를 보내고, 그 사이 batch는 `Streams::push`가 forget 뒤 버림(channels QA 9절 검사로 확인) |
| `status_error`를 읽는 제품 경로 없음 | git-2 partial로 반영 |

### 9.3 구현

- `src/remote-domains/shell.rs`: `SystemUsageQueries`를 더했습니다. `response`는 대기 seq가 아니면 `false`, 맞으면 성공 JSON을 `SystemUsage` 또는 `Vec<SystemUsageProcess>`로 읽어 저장하고, 오류·읽기 실패는 마지막 값을 그대로 둡니다(원본 `system.query.ts`의 두 query, 전역 `retry: 0`, 실패 때 이전 `data` 유지, toast 없음). `disconnected`는 대기 seq를 비웁니다. `call(breakdown)`은 기존 `Command::SystemUsage`/`SystemUsageBreakdown`의 `call()`을 씁니다.
- `src/browser-editor.rs`: `system_usage`·`system_usage_processes`·`pending_system_usage` 세 필드를 `system_usage: SystemUsageQueries` 하나로 바꾸고, 응답 분기는 `project_files.response(..) || system_usage.response(..)`, 끊김 분기는 `system_usage.disconnected()`, `request_system_usage`는 `send(SystemUsageQueries::call(..))` 뒤 `sent`를 부릅니다. 동작은 바꾸지 않았습니다. `send`의 doc 주석을 지웠습니다.
- 이 lane이 고치는 파일 밖의 수정은 없습니다(`remote-domains/shell.rs`는 errors 묶음이 이미 고친 파일입니다).

### 9.4 실패 검사 → 통과 기록

명령: `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-protocol`.

실패 확인은 `SystemUsageQueries::disconnected`를 빈 본문(옮기기 전 `BrowserEditor`가 끊김 때 대기를 비우지 않던 3b5fdeef 동작)으로 둔 채 실행했습니다. exit 101, 23 target 187건 중 185 통과·2 실패:

| 검사 | 실패 출력 |
| --- | --- |
| `remote_surfaces_tests::system_usage::끊길_때_대기_중_사용량_조회를_버리고_재연결_뒤_다시_읽어_반영한다` | `assertion failed: !recorder.usage.response(rejected[0], &late)` (src/remote-surfaces-tests.rs:2041, 끊김으로 거부된 seq가 대기에 남음) |
| `tests/explorer-ui.rs` `보낼_수_없는_search_cancel은_원본처럼_알리지_않는다` | `[Internal("search_cancel: Closed")]` (tests/explorer-ui.rs:884, channels QA 9절) |

`system_usage::사용량_조회_실패는_toast_없이_이전_값을_유지한다`는 첫 실행부터 통과했습니다. errors 묶음이 이미 옮긴 동작(6절 5번: 실패 toast 제거)을 고정하는 회귀 검사입니다. 검사 구성: 상태바 폴링은 `RemoteSurfaces::prepare_status_bar`(제품 `NativeShell`이 부르는 surface)를 `RawInput.time`을 바꿔 가며 부르고, 상세는 `shell::State::open_usage_detail`로 엽니다. 응답은 서버 인코더 `response_frame` → `Client::text`로 만들고 `RemoteRequests::response`(공통 거부 경로)를 거친 뒤 `SystemUsageQueries::response`에 넣습니다. 값은 서버 반환형 `SystemUsage`·`Vec<SystemUsageProcess>`(`taide_model::system`)를, 오류는 `serde_json::to_value(AppError)`를 직렬화했습니다. 끊김은 `Client::closed`의 `rejected` → `RemoteRequests::disconnected` → `SystemUsageQueries::disconnected` → `Client::reconnect`입니다.

통과(구현 뒤): 같은 명령 exit 0, 23 target 187 통과(184 + 3: lib 80→82, `explorer-ui` 17→18). fmt 줄바꿈을 맞춘 최종 코드에서 다시 실행해 같은 187 통과를 확인했습니다.

### 9.5 검증 명령과 결과

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-protocol`.

| 명령 | 결과 |
| --- | --- |
| host 검사(위 명령, 시작 시) | 실행하지 않고 5절의 184 통과를 재사용(코드 변경 없음) |
| host 검사(새 검사 추가, 수정 전) | exit 101, 185 통과·2 실패(9.4) |
| host 검사(수정 뒤, fmt 반영 최종 코드) | exit 0, 187 통과 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --all-targets --features inspection` | exit 0, 경고는 기존 것(UI crate dead code, `remote-domains/preview.rs`)뿐 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry` | exit 0, 경고는 기존 것뿐 |
| `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib` | exit 0, 경고는 5절과 같은 기존 것 |
| `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` | 첫 실행 exit 1(새 검사의 `assert!` 한 곳 줄바꿈) → Edit로 맞춘 뒤 exit 0 |
| `git -C <worktree> diff --check` | 출력 없음 |

UI crate·앱 crate·`taide-model`·Cargo.toml·Cargo.lock은 바꾸지 않았습니다. 새 사용자 문구는 없습니다.
