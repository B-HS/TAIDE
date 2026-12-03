# 원격 브라우저 클라이언트(remote-web) 동결 해제 사양

> 작성일: 2026-12-03 · remote-web-survey lane(조사 전용, 코드 변경 없음) · 기준: worktree `lane/remote-web-survey` HEAD `62694902`
> 읽는 사람: 이 사양을 받아 구현하는 lane 작업자. 이 문서와 각 묶음이 가리킨 파일 구간만 읽고 일할 수 있게 썼습니다. 줄 번호는 위 HEAD 기준이고, 확인하지 못한 것은 "미확인"으로 적었습니다.
> 근거 문서: `docs/acknowledge/2026-12-03-native-remote-web-plan.md`(동결 해제 계획), `docs/acknowledge/2026-10-06-native-transition-decisions.md`(동결 결정), `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md` 6절(자산 미포함), `docs/quality-assurance/2026-10-04-m8-native-remote-assets.md`(자산 계약).
> 본문이 짧은 이름으로 부르는 문서의 전체 경로: "04 문서" = `docs/handoff/native-completion/04-rules-and-conventions.md`, "06 문서" = `docs/handoff/native-completion/06-decisions.md`, "20 문서" = `docs/handoff/native-completion/20-gates-31-33.md`, "30 문서"(허락 항목 P01~P26) = `docs/handoff/native-completion/30-pending-permissions.md`, "seams" = `docs/research/2026-10-28-native-lane-seams.md`. 모두 저장소 루트 기준입니다.
> 명령 수와 영역 분포는 `bun docs/utils/2026-12-03-remote-web-command-areas.mjs`로 다시 만들 수 있습니다(1·3절).
> 수정: 2026-12-03 리뷰 반영(lock 범위, CSP 기본 가정, `ShellIntent` 범위, 클립보드 분기 등). 바뀐 곳과 근거는 10절에 있습니다.

## 0. 요약

1. 원본은 같은 TS 화면을 브라우저에 그대로 내려 주고 Tauri invoke만 WebSocket으로 바꿉니다. 서버가 허용하는 명령은 177개, 명시적으로 거부하는 명령은 29개이고, 나머지는 모두 "미분류 거부"입니다. 원격에서 UI를 숨기거나 다른 경로를 타는 TS 분기는 8곳입니다(1.5절).
2. native 서버는 177개 명령의 라우팅·정책·이벤트 중계·로그인·세션·정적 자산 catalog까지 코드와 합성 자산 기준의 자동 검사가 끝났습니다. 남은 것은 서버가 내려 줄 실제 자산(`remote-public/`)과, 그 자산·실제 브라우저로 하는 검증(생성 자산으로 `Catalog::packaged`를 읽는 검사, CSP 아래 wasm 컴파일, WebGL2, 재연결 실기, 2.3절·7.4절)입니다. 자산이 없으면 원격 접속을 켜도 서버가 listen하지 않고 경고 로그만 남습니다(2.2절).
3. `native/taide-remote-web`(24개 파일, 7,179줄)에는 전송·재연결·상태 조회, 단일 파일 편집(열기·저장·dirty·hot-exit mirror), 설정·키바인딩·스니펫·테마 편집기 연결, 닫기 drain이 있습니다. 셸 프레임(`NativeShell`), 탐색기, 검색, Git, 터미널, 미리보기, 명령 팔레트는 연결돼 있지 않습니다. 허용 명령 177개 가운데 remote-web이 부르는 것은 43개입니다(3절).
4. 정해야 할 것은 8절의 11개(D1~D11)입니다. 구현 방향을 가르는 것은 D2~D8의 7개이고(위젯 공유 방식 D4, 제품 진입점 위치 D3, wasm-bindgen CLI 도입 D2, 글꼴(CJK) D5, 구문 강조 D6, 터미널 에뮬레이터 D7, PDF 미리보기 D8), 나머지 4개는 일정·범위·기록 방식입니다(beta 시작 D1, 원격 설정 section D9, 기능표 기록 D10, 배치 33 뒤 검사 도구 D11). 가장 큰 것은 D4입니다. 추천은 앱 crate에 있는 순수 UI 위젯을 `taide-native-ui`(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 쓰는 것입니다.
5. 규모는 lane 9개입니다(선행 2개 + 영역 7개, 6절). 동결 해제 계획의 기준(lane 4개 이하면 beta 전에 완료)을 넘으므로, beta는 "원격 접속 제외"를 알린 뒤 먼저 시작하는 것을 추천합니다(8절 D1).

## 1. 원본의 원격 범위

### 1.1 구조

| 구성 | 위치(파일·함수) | 원격 동작 |
| --- | --- | --- |
| 브라우저 진입 | `src/main.tsx` 11·15행 `installRemoteInternalsShim()` | 같은 TS 번들이 브라우저에서도 실행됩니다 |
| IPC 대체 | `src/shared/lib/remote/tauri-internals-shim.ts` `installRemoteInternalsShim`(26~105행) | `window.__TAURI_INTERNALS__.invoke`가 WS client로 갑니다(80행). `plugin:event\|listen/unlisten`은 로컬에서 처리하고(75~76행), `plugin:dialog\|open/save`(78행)와 그 밖의 `plugin:*`(79행)는 `null`을 돌려줍니다. `convertFileSrc`는 `/__taide/file?path=`가 됩니다(95행). 창 이름은 `remote`입니다(21·86~87행) |
| 원격 판별 | `src/shared/lib/remote/runtime-environment.ts` `isRemoteMirrorRuntime`(23행) | 창 이름이 `remote`인지로 판별합니다 |
| 전송 | `src/shared/lib/remote/remote-ws-client.ts` `createRemoteWsClient`(46행) | 재연결 때 `publishRemoteReconnect`를 냅니다 |
| 서버 정책 | `crates/taide-remote/src/command-policy.rs` `admit`(353~364행) | 거부 표(`REMOTE_DENIED_COMMANDS`, 72~171행)를 먼저 보고, 허용 표(`REMOTE_ALLOWED_COMMANDS`, 173~351행)에 없으면 `Unclassified`로 거부합니다 |
| 서버 dispatch(원본) | `src-tauri/src/remote_gateway.rs` `dispatch`(299행), `dispatch_raw`(966행, `file_read_raw`만 975행) | 명령 이름별 match입니다 |
| 원격 인자 가공 | `crates/taide-remote/src/policy.rs` `enforce_remote_owner_label`(7행), `strip_remote_gated_settings_patch`(31~37행), `strip_remote_gated_settings`(40~46행) | `owner` 인자를 모두 `"remote"`로 바꾸고, `remote_password_only_login`·`remote_allowed_hosts`·`shell_override`·`ai_omlx_base_url`은 원격에서 바꾸지 못하게 합니다 |

### 1.2 허용 명령 수와 영역 분포

허용 177개(중복 없음), 거부 29개입니다. native 서버 모듈이 177개를 모두 받습니다(2.1절). 영역은 아래 규칙으로 나눴습니다(`docs/utils/2026-12-03-remote-web-command-areas.mjs`의 `AREA_RULES`, 위에서부터 처음 맞는 규칙). 이 분류는 이 문서가 정한 것이며 근거는 기능표 행입니다.

| 영역 | 허용 | remote-web이 부름 | 채널 명령 | native 서버 모듈 | 분류 근거 |
| --- | ---: | ---: | --- | --- | --- |
| shell | 40 | 21 | - | `remote-projects.rs`, `remote-layout.rs`, `remote-utilities.rs`, `remote-preferences.rs` | 프로젝트·그룹·슬롯·레이아웃·탭, 상태바 시스템 사용량(shell-68), 테마 적용(shell-94의 `theme_get_current`) |
| editor | 26 | 6 | `lsp_spawn` | `remote-files.rs`, `remote-layout.rs`, `remote-lsp.rs`, `remote-ai.rs`, `remote-plugins.rs` | 파일 열기·저장, mirror, untitled, view state, LSP 세션, AI 인라인, 문법(`plugin_read_grammar`) |
| explorer-search | 14 | 0 | `search_run` | `remote-files.rs`, `remote-layout.rs`, `remote-search.rs` | 트리·파일 조작·경로 변경·검색 |
| git | 42 | 0 | - | `remote-git.rs`, `remote-ai.rs` | `git_*` 41개 + AI 커밋 메시지 |
| terminal-agent | 27 | 1 | `pty_spawn`, `pty_attach` | `remote-terminal.rs`, `remote-agents.rs`, `remote-ide.rs`, `remote-layout.rs`, `remote-utilities.rs` | PTY·터미널·작업 감지·에이전트·IDE 연동 |
| settings | 24 | 13 | - | `remote-preferences.rs`, `remote-lsp.rs`, `remote-plugins.rs`, `remote-ai.rs`, `remote-sync.rs`, `remote-utilities.rs` | 설정·테마·스니펫·글꼴·LSP 서버 목록·AI 토큰 상태·sync·원격 상태(settings-49~53)·앱 파일 |
| commands-ui | 3 | 2 | - | `remote-preferences.rs` | 로케일 카탈로그(commands-ui-92·94·95) |
| preview | 1 | 0 | - | `remote-files.rs`(raw) | `file_read_raw`(원본 `preview-pane.tsx` 53행 `needsRawBytes`) |
| 합계 | 177 | 43 | 4 | 14개 모듈 + raw | |

remote-web은 이 밖에 거부 명령 `system_open_app_data_path` 하나를 부릅니다(`src/settings-folders.rs` 19~24행). 원본 TS도 이 버튼을 원격에서 숨기지 않으므로 서버 거부(`Forbidden`) 오류가 나는 것이 원본과 같은 동작입니다.

### 1.3 영역별 허용 명령

표시: (R) remote-web이 이미 부름, (C) 채널 인자(`"__CHANNEL__:<id>"`, `crates/taide-remote-wire/src/lib.rs` 5행 `REMOTE_CHANNEL_PREFIX`)가 필요함.

- shell (40): `app_get_info`, `project_list`(R), `project_get`, `project_get_active`, `project_open`, `project_close`, `project_activate`(R), `project_reorder`, `project_set_display`, `project_group_list`(R), `project_group_create`, `project_group_rename`, `project_group_set_color`, `project_group_set_collapsed`(R), `project_group_set_members`, `project_group_delete`, `project_group_reorder`, `project_group_open`, `project_open_in_slot`, `shell_slot_close`(R), `session_get_shell_state`(R), `session_focus_shell_slot`(R), `session_set_shell_slot_sizes`(R), `session_set_window_chrome`(R), `layout_get`(R), `layout_open_tab`(R), `layout_close_tab`, `layout_activate_tab`(R), `layout_move_tab`(R), `layout_split`(R), `layout_open_tab_in_split`, `layout_resize`(R), `layout_focus_pane`(R), `layout_pin_tab`(R), `layout_set_preview`(R), `layout_reopen_closed`(R), `layout_set_shell_view`(R), `theme_get_current`(R), `system_usage_get`, `system_usage_breakdown`
- editor (26): `layout_set_view_state`, `layout_set_dirty`(R), `layout_open_untitled`, `layout_convert_untitled`, `file_open`(R), `file_save`(R), `file_mirror_dirty`(R), `file_list_mirrors`(R), `file_clear_mirror`(R), `file_prune_mirrors`, `file_mirror_untitled`, `file_list_untitled_mirrors`, `file_clear_untitled_mirror`, `file_prune_untitled_mirrors`, `plugin_read_grammar`, `lsp_spawn`(C), `lsp_send`, `lsp_stop`, `lsp_restart`, `lsp_confirm_reinitialize`, `lsp_report_reinitialize_failure`, `lsp_sessions`, `lsp_resolve_root`, `ai_inline_complete`, `ai_inline_edit`, `ai_request_cancel`
- explorer-search (14): `layout_apply_path_change`, `file_create`, `file_rename`, `file_delete`, `file_copy`, `tree_rows`, `tree_toggle`, `tree_collapse_all`, `tree_reveal`, `tree_refresh`, `search_run`(C), `search_replace`, `search_cancel`, `search_list_files`
- git (42): `git_init`, `git_status`, `git_diff_file`, `git_diff_staged_text`, `git_show_file`, `git_log`, `git_ahead_behind`, `git_remotes`, `git_gutter`, `git_blame_range`, `git_stage`, `git_unstage`, `git_discard`, `git_commit`, `git_push`, `git_pull`, `git_fetch`, `git_current_user`, `git_branches`, `git_branch_create`, `git_branch_checkout`, `git_branch_delete`, `git_stash_list`, `git_stash_push`, `git_stash_apply`, `git_stash_drop`, `git_discard_hunk`, `git_undo_last_commit`, `git_conflict_sides`, `git_resolve_conflict`, `git_stage_hunk`, `git_unstage_hunk`, `git_stage_lines`, `git_unstage_lines`, `git_commit_files`, `git_file_log`, `git_revert_commit`, `git_tags`, `git_tag_create`, `git_tag_delete`, `git_checkout_remote_branch`, `ai_commit_message`
- terminal-agent (27): `layout_set_terminal_session`, `agent_list`, `agent_release_marker`, `agent_cli_status`, `agent_hooks_status`, `agent_hooks_install`, `agent_hooks_uninstall`, `pty_write`, `pty_resize`, `pty_kill`, `pty_set_paused`, `pty_detach`, `terminal_sessions`, `shell_profiles`(R), `resolve_terminal_path`, `terminal_resolve_link_candidates`, `pty_default_options`, `detect_tasks`, `ide_get_status`, `ide_set_selection`, `ide_clear_selection`, `ide_publish_diagnostics`, `ide_resolve_diff`, `ide_resolve_save`, `ide_notify_at_mention`, `pty_spawn`(C), `pty_attach`(C)
- settings (24): `plugin_list`, `plugin_reload`, `lsp_detect_servers`, `lsp_install_cancel`, `font_list`(R), `theme_list`(R), `theme_get`(R), `theme_save`(R), `theme_delete`(R), `snippet_list`(R), `snippet_save`(R), `snippet_delete`(R), `settings_get`(R), `settings_update`(R), `settings_set_theme`(R), `ai_token_status`, `ai_list_models`, `sync_status`, `sync_upload`, `sync_download`, `remote_status`, `remote_revoke_sessions`, `app_file_read`(R), `app_file_write`(R)
- commands-ui (3): `locale_list`(R), `locale_get`, `locale_get_current`(R)
- preview (1): `file_read_raw`

`shell_profiles`와 `font_list`는 remote-web이 직접 문자열로 쓰지 않고 UI crate `native/taide-native-ui/src/settings-resources.rs` `Kind::command`(23~26행)를 거쳐 부릅니다.

### 1.4 거부 명령 29개(`RemoteDenialPolicy`별)

| 정책 | 수 | 명령 |
| --- | ---: | --- |
| `UnreachableDesktopWindow` | 9 | `layout_move_tab_to_window`, `system_open_path`, `system_reveal_path`, `system_open_in_browser`, `system_open_app_data_path`, `system_open_external_url`, `notification_notify`, `notification_open_system_settings`, `window_set_fullscreen` |
| `LocalFilesystemEscape` | 4 | `plugin_install`, `plugin_uninstall`, `vsix_extract_themes`, `vsix_import_plugin` |
| `CredentialStoreTampering` | 4 | `ai_set_token`, `ai_clear_token`, `sync_connect`, `sync_disconnect` |
| `SelfAccessExpansion` | 3 | `remote_issue_link`, `remote_set_password`, `remote_clear_password` |
| `DesktopCliInterception` | 2 | `agent_cli_install`, `agent_cli_uninstall`(+ 사용자 범위 hook 설치는 native `remote-gateway.rs` `prepare_json` 79~88행에서 거부) |
| `LocalProjectHistoryExposure` | 2 | `project_list_recent`, `project_forget_recent` |
| `DesktopProcessDiagnostics` | 2 | `perf_snapshot`, `perf_reset` |
| `DesktopExitControl` | 1 | `file_flush_complete` |
| `SharedSingletonStateRace` | 1 | `agent_pending_external_opens` |
| `InstallOrProcessExecution` | 1 | `lsp_install` |

### 1.5 원본 TS의 원격 분기(숨기거나 다른 경로를 타는 UI)

`isRemoteMirrorRuntime`를 부르는 곳은 테스트와 정의 파일을 빼면 4개 파일이고(`rg -l isRemoteMirrorRuntime src`, 아래 1~4번), 브라우저 능력에 따라 갈리는 곳이 2개(5·9번), shim·전송 쪽에서 갈리는 동작이 3가지(6~8번)입니다.

| # | 위치 | 원격 동작 | 영역 |
| --- | --- | --- | --- |
| 1 | `src/entities/system/external-url.ts` 14행, `src/shared/lib/external-url-opener.ts` 21행 | 외부 URL을 IPC(`system_open_external_url`, 거부) 대신 `window.open`으로 엽니다 | commands-ui(공용) |
| 2 | `src/entities/notification/notify.ts` 38행, `src/shared/lib/native-notification-gate.ts` 18~19행 | OS 알림을 보내지 않습니다 | shell |
| 3 | `src/entities/app/perf.ipc.ts` 29행 | 성능 기록을 하지 않습니다 | settings |
| 4 | `src/widgets/settings-view/settings-view.tsx` 115·143행 | Performance section을 숨깁니다 | settings |
| 5 | `src/widgets/terminal-pane/terminal-clipboard-availability.ts` 18~28행 | `navigator.clipboard`가 없으면(LAN 평문 HTTP는 secure context가 아님, `docs/features/remote-control.md` 4절 68행) 터미널 복사·붙여넣기 메뉴를 비활성으로 둡니다 | terminal-agent |
| 6 | shim 78~79행 `plugin:dialog\|open/save` → `null` | 폴더 열기(Finder), 다른 이름으로 저장, 플러그인 파일 선택이 아무 일도 하지 않습니다. 사용처: `src/entities/project/project.query.ts`, `src/widgets/welcome/welcome-container.tsx`, `src/widgets/editor-pane/untitled-pane.tsx`, `src/widgets/editor-pane/editor-pane.tsx`, `src/widgets/editor-area/use-request-close-tab.tsx`, `src/widgets/plugin-manager/plugin-manager.tsx`, `src/widgets/plugin-manager/plugin-install-button.tsx`. `plugin:log`도 `null`입니다(`src/shared/lib/error-log-forwarding.ts`) | shell·editor·settings |
| 7 | 재연결: `remote-ws-client.ts` → `src/shared/hooks/use-remote-connection-revision.ts` | 재연결 뒤 쿼리 재조회(`src/app/providers/ipc-sync-provider.tsx`), 터미널 재부착(`src/widgets/terminal-pane/terminal-session.tsx`), LSP 세션 재시작(`src/widgets/editor-pane/use-lsp-session.ts`, `src/entities/lsp/lsp-session-registry.ts`) | shell·terminal-agent·editor |
| 8 | 미리보기: `src/widgets/preview-pane/preview-pane.tsx` 51~81행 | image·pdf·spreadsheet·hwp·presentation·html은 `file_read_raw` 바이트로, video·audio(61~62행)와 html 하위 자원(68행)은 `convertFileSrc` → `/__taide/file` 경로로 읽습니다 | preview |
| 9 | 경로 복사: `src/shared/lib/copy-text-to-clipboard.ts` `copyTextToClipboard`(22~30행). 사용처: `src/shared/lib/command-catalog.ts`, `src/widgets/app-sidebar/sortable-project-icon.tsx`, `src/widgets/editor-area/pane-tab-bar.tsx`, `src/widgets/explorer/explorer-container.tsx`, `src/widgets/git-panel/git-panel-container.tsx` | LAN 평문 HTTP에서는 `navigator.clipboard`가 없어 `writeText`가 동기 예외를 내고, `catch`에서 오류 toast `common.copyFailed`를 띄웁니다(27행, 파일 머리 주석 12~13행이 remote mirror를 직접 언급). 메뉴는 숨기지 않습니다. native 데스크톱 대응은 `ShellIntent::CopyText` → `HostCommand::Shell(Command::CopyText)`(`native/taide-native-app/src/domains/shell.rs` 692~694행), 실패 toast는 `toast::copy_failed`(`native/taide-native-app/src/toast.rs` 51~53행) | shell·explorer-search·git·commands-ui |

거부 명령을 부르는 나머지 UI는 원본도 숨기지 않습니다. 예를 들어 탭의 "새 창으로 이동"(`layout_move_tab_to_window`), 환영 화면의 최근 프로젝트(`project_list_recent`), 설정의 폴더 열기(`system_open_app_data_path`), 비밀번호·링크 발급, 토큰 저장은 서버가 `Forbidden`으로 거부하고 오류 toast가 뜹니다. native 원격 클라이언트도 같은 UI를 두고 같은 오류를 보이면 원본과 같습니다.

### 1.6 영역별 원격 범위 요약

| 영역 | 원격에서 되는 것(원본) | 원본도 막는 것 |
| --- | --- | --- |
| shell | 프로젝트 레일·그룹(만들기·이름·색·멤버·삭제·순서·열기)·슬롯 분할·탭(열기·닫기·이동·분할·고정·미리보기 유지·다시 열기)·사이드바·zen·상태바(시스템 사용량)·경로로 프로젝트 열기(`src/features/project/open-project-by-path-dialog.tsx` → `project_open`) | Finder 폴더 열기(대화상자 `null`), 최근 프로젝트, 새 창 이동, 전체 화면, OS 알림 |
| editor | 파일 편집·저장·dirty·hot-exit mirror·untitled·view state·LSP(세션 공유, 채널)·AI 인라인 완성·편집·문법 | 다른 이름으로 저장 대화상자, 종료 flush 제어 |
| explorer-search | 트리 탐색·만들기·이름 변경·삭제(서버 휴지통)·복사·검색·바꾸기·파일 목록(퀵 오픈) | Finder에서 보기, 외부 앱으로 열기 |
| git | 41개 Git 명령 전부와 AI 커밋 메시지 | 없음(허용 목록에 Git 거부 없음) |
| terminal-agent | PTY 생성·부착·입력·크기·일시정지·분리·종료, 링크 해석, 작업 감지, 에이전트 상태, 프로젝트 범위 hook 설치·해제, IDE 연동 | CLI 설치·해제, 사용자 범위 hook, 외부 열기 요청 조회, 보안 맥락이 아닐 때 터미널 클립보드 |
| settings | 일반 설정·테마·스니펫·키맵·설정 파일 편집·LSP 서버 목록·플러그인 목록·새로고침·AI 토큰 상태·모델 목록·sync 상태·업로드·다운로드·원격 상태·세션 폐기 | Performance section(숨김), LSP 설치, 플러그인·VSIX 설치, 토큰 저장·삭제, sync 연결·해제, 원격 비밀번호·링크, 보호 설정 4개 |
| commands-ui | 팔레트·키맵·toast·툴팁·로케일, 외부 URL은 `window.open` | 성능 스냅샷 명령 |
| preview | 이미지·PDF·시트·HWP·발표·HTML(바이트), video·audio·HTML 자원(`/__taide/file`) | 외부로 열기 |

## 2. native 서버 쪽 현황

### 2.1 구현과 검사

| 기능 | 파일·함수 | 검사(테스트 이름) |
| --- | --- | --- |
| 서버 수명 | `native/taide-native-app/src/remote-http.rs` `start`(74행), `stop`(185행), `apply_toggle`(211행) | `remote-http-tests.rs`: `native_remote_http는_변경없는_toggle과_shutdown_등록거절을_서버기동으로_오인하지않는다`, `native_remote_http는_미완성_header_body의_연결도_stop에서_감독하여_회수한다` |
| 라우터·로그인·세션 | 같은 파일 `build_router`(56행: `/__taide/ws` 59행, `/__taide/file` 60행, `/__taide/file/{*path}` 61행), `auth_middleware`(292행), `login_get_route`(374행), `login_post_route`(399행), cookie 이름 33~34행 | `native_remote_http는_실제_host_origin_단일링크_cookie_파일과_서버수명을_보존한다`, `native_remote_http는_실제_password_nonce_검증_failclosed와_독립_lockout을_보존한다` |
| WebSocket | `remote-ws.rs` `socket_action`(55행), `channel_factory`(123행), `handle_request`(152행, `file_read_raw`는 160행에서 raw로), `session_expiration_close`(175행, 4001), `handle_socket`(220행) | `remote-ws-tests.rs`: `실제_ws_인증과_json_raw_channel_event_왕복_후_정리된다`, `실제_7일_시계_경과는_http_401과_ws_4001을_보낸다`, `permit_대기_요청은_폐기_뒤_실행하며_옛_connection은_새_count를_변경하지_않는다`, `채널_wire_순서와_닫힌_수신자_포화_거부가_보존된다`, `실제_활성_ws의_감독자_직접_종료는_upgrade_owner까지_회수한다` |
| 정책 | `remote-gateway.rs` `with_policy`(18행), `prepare_json`(72~108행) | `remote-gateway-tests.rs`: `단일_정책_목록은_거부_시_backend를_실행하지_않고_owner와_hook_scope를_지킨다`, `원격_patch와_전체_settings_쓰기의_보호값은_실제_파일과_이벤트에서도_유지된다` |
| 명령 dispatch | `remote-dispatch.rs` `create_dispatch`(27~76행, 14개 모듈 연쇄 + 마지막 `Unclassified` 거부) | `remote-dispatch-tests.rs`: `catalog177과_전체_chain의_입력_routing_default_deny_모드를_검증한다`(376행: 14개 `COMMANDS` + `file_read_raw` = `REMOTE_ALLOWED_COMMANDS`, 거부 29개·미분류 `Forbidden`), `실제_project_file_raw_search_channel과_설정_sync는_동일_services와_reconcile을_사용한다`, `실제_pty_spawn_attach와_layout_close는_공유_hub_core_child를_회수한다` |
| 영역 모듈(`COMMANDS` 수) | `remote-projects.rs` 23, `remote-layout.rs` 19, `remote-files.rs` 19(+raw 1), `remote-preferences.rs` 19, `remote-git.rs` 41, `remote-terminal.rs` 12, `remote-lsp.rs` 10, `remote-ide.rs` 7, `remote-agents.rs` 6, `remote-ai.rs` 6, `remote-search.rs` 4, `remote-utilities.rs` 4, `remote-plugins.rs` 3, `remote-sync.rs` 3 | 모듈마다 `*-tests.rs`가 있습니다(모두 앱 lib): projects 5, layout 5, files 5, preferences 4, git 4, terminal 6, lsp 4, ide 3, agents 5, ai 5, utilities 4, sync 6, content(search·plugins) 4개 |
| 이벤트 중계 | `event-relay.rs` `Relay::publish`(59~67행) → `frame`(70~205행) | 28개 이벤트 이름을 보냅니다(`AgentExternalOpen`·`HotExitFlushRequested`는 보내지 않음, 203행) |
| 정적 자산 | `remote-assets.rs` `Catalog::packaged`(71~99행: `.app`이면 `Contents/Resources/remote-public`, 아니면 실행 파일 옆 `remote-public`), `load_bundle`(252~294행), `validate_manifest`(173~191행, `index.html` 필수), `mime`(314~329행), 상한 상수(18~20행: manifest 64 KiB, payload 64 MiB, 파일 1024개), wasm 머리 검사(281행) | `remote-assets-tests.rs`: `생산용_bundle은_경로_manifest_entry_상한을_검증하고_메타데이터를_제공하지_않는다`, `공개_manifest는_상한과_anchor를_검사하고_고정된_자산만_http에_제공한다` |
| 정적 응답 | `remote-serving.rs` `serve_static`(29행), `BROWSER_CSP`(16행) | 위 자산 검사와 `remote-http-tests.rs` 292행이 `script-src 'self'` 포함을 확인합니다 |
| 앱 연결 | `application.rs` 370행 `Catalog::packaged(&helper_executable)` → `application-ports.rs` `with_loading_assets`(90~105행) → `settings-integrations.rs` `Integrations::with_assets`의 remote 토글(41~67행) | `remote-assets-prepare-tests.rs`: `준비_waiter를_취소해도_worker가_직렬_완료하고_frozen_cache를_재사용한다`, `production_startup과_settings는_자산_준비_실패시_listen하지_않고_성공후에만_시작한다` |

`bundle-manifest.json` 형식(`remote-assets.rs` 42~48행 `BundleManifest`, `deny_unknown_fields`): `{"format":"taide-rust-remote-v1","entryWasm":"<이름>.wasm","files":[...]}`. `files`에 `index.html`과 `entryWasm`이 있어야 하고 `bundle-manifest.json` 자신은 없어야 합니다. 허용 MIME은 html·htm·js·mjs·json·wasm과 `taide_infra::range_file::extension_mime`가 아는 확장자입니다(모르는 확장자는 거부).

### 2.2 자산이 없을 때의 동작

- 앱 시작 때(`application-ports.rs` `start` 168~175행)와 설정 토글 때 같은 경로를 탑니다. `settings-integrations.rs` 56~64행에서 `assets.prepare`가 실패하면 `log::warn!("native remote assets preparation failed: {:?}", ...)`를 남기고 돌아가므로 `remote_http::apply_toggle`이 불리지 않고 서버가 listen하지 않습니다. 검사 `production_startup과_settings는_자산_준비_실패시_listen하지_않고_성공후에만_시작한다`가 이 동작을 고정합니다.
- 사용자에게는 설정의 원격 상태가 "실행 중 아님"으로 보입니다(settings-50, `remote_status`). 자산 실패를 알리는 별도 문구는 없습니다. 원본 Tauri에는 자산이 없는 경우가 없으므로(TS 번들이 앱에 들어 있음) 대응 문구도 없습니다.
- 지금 native 번들(`scripts/package-native.ts`)은 `remote-public/`을 넣지 않고 경고만 냅니다(45~46행 `REMOTE_PUBLIC_PENDING`, 187행 `console.warn`).

### 2.3 서버 쪽에 남은 일(remote-web 연결 때)

1. CSP: `BROWSER_CSP`(remote-serving.rs 16행)는 원본 Tauri(`src-tauri/src/domain/remote/serving.rs` 14행)와 같고 `script-src 'self'`에 `'wasm-unsafe-eval'`도 `'unsafe-eval'`도 없습니다. CSP Level 3와 Chromium·Firefox의 알려진 동작으로는 이 경우 WebAssembly 컴파일이 막힙니다. 다만 이 저장소에서 실행 확인은 없습니다(미확인). 2026-10-05 브라우저 검사는 native 서버가 아닌 검사용 bun 서버(`tools/m8-remote-rust-browser-probe.ts`)로 했고, 이 서버는 CSP 헤더를 보내지 않았습니다(`tools/`에서 `Content-Security-Policy` 검색 0건). 원본 TS 번들에는 wasm이 없어 원본 CSP가 이 경우를 다룬 적이 없습니다. 그래서 이 사양은 `script-src 'self' 'wasm-unsafe-eval'`을 기본 가정으로 두고 묶음 A3에서 바꿉니다(`'unsafe-eval'`과 인라인 스크립트는 허용하지 않음). A4 실기는 그 가정의 확인입니다.
2. 이벤트: remote-web은 `locale:changed`를 기다리지만(`browser-workbench.rs` 519행, `browser-editor.rs` 1380행) 어느 backend도 보내지 않습니다(`event-relay.rs`, `crates/` 검색 0건). 원본에도 없는 이벤트라 구현 대상이 아닙니다. 로케일 변화는 `settings:changed`로 옵니다.
3. 실제로 생성한 자산으로 `Catalog::packaged`를 읽는 검사가 없습니다(지금 검사는 합성 자산). 묶음 A3에서 번들 조립 뒤 확인합니다.

## 3. remote-web crate 현황

### 3.1 빌드 구성

- `native/taide-remote-web/Cargo.toml`: feature `canvas`(eframe WebRunner, 12행), `inspection`(13행). wasm32 전용 의존은 vendored eframe 0.36.2(`default_fonts`·`wgpu`·`preserve_empty_paste_shortcuts`), `js-sys =0.3.106`, `wasm-bindgen =0.2.129`, `web-sys =0.3.106`(32~36행). egui는 `native/vendor/egui-input`으로 patch합니다(38~39행).
- `[lib] crate-type`이 없어 wasm 빌드 결과는 rlib입니다. `#[wasm_bindgen(start)]`와 `index.html`이 없습니다(`rg "wasm_bindgen\(start\)" native/taide-remote-web/src` 0건).
- 브라우저 전용 모듈은 `#[cfg(target_arch = "wasm32")]`로 묶여 있습니다(`src/lib.rs` 1~2, 28~65행). `canvas`는 wasm32 + feature `canvas`입니다(67~68행).
- 검사 전용 crate `tests/browser-probe`(별도 workspace·lock, `crate-type = ["cdylib"]`)가 Rust 파일 7개(probe 6개 application·canvas·file·presentation·settings·shell + `lib.rs`)와 HTML 7쪽(같은 이름 6쪽 + `index.html`)을 가집니다. HTML은 인라인 `<script type="module">`을 써서(예: `canvas.html` 31~48행) native 서버 CSP에서는 그대로 쓸 수 없습니다. 제품 `remote-public`에 넣지 않는 검사 자산입니다.
- 브라우저 검사 도구 `tools/m8-remote-rust-*-probe.ts` 4개는 `@playwright/test`(package.json 74행)와 시스템 Chrome headless로 돕니다(`m8-remote-rust-browser-probe.ts` 1·108행). 배치 33에서 TS 도구를 지우면 이 검사 경로도 사라집니다(7.5절).

### 3.2 파일별 현황(24개, 7,179줄)

| 파일 | 줄 | 하는 일(주요 타입·함수) | 원본 영역 | 비어 있는 것 |
| --- | ---: | --- | --- | --- |
| `lib.rs` | 70 | 모듈 등록, wasm 전용 공개(`BrowserClient`·`BrowserShell`·`BrowserWorkbench`·`BrowserEditor`·`BrowserApplication`) | - | 제품 진입점 모듈 |
| `browser.rs` | 323 | WS 연결(`SOCKET_PATH` `/__taide/ws` 13행), `BrowserClient::invoke`(104행), 재연결 예약(`schedule_reconnect` 298행), 4001이면 `/__taide/login`으로 이동(272행) | shell(전송) | 채널 구독 API(채널 frame을 `BrowserEvent::Frame`으로 넘기기만 함) |
| `browser-shell.rs` | 108 | `BrowserShell::poll`(62~101행): 연결 이벤트 처리, `ShellState` 응답·이벤트 적용, 필요한 조회 발송, `mutate`(53행) | shell | 채널 라우팅 |
| `shell.rs` | 329 | `mutation_call`(18~65행, `ShellMutation` 15종 → 명령), `Read::call`(76~87행, 조회 5종), `ShellState::event`(222~252행, 이벤트 9종), `rebuild_snapshot`(306~328행) → `ShellSnapshot` | shell | `ShellIntent` 처리 전체(remote-web은 `ShellIntent`를 쓰지 않고 `ShellMutation` 15종만 명령으로 바꿈, 3.3절) |
| `browser-workbench.rs` | 560 | 셸 + 표시 상태 + 설정·테마·스니펫·폴더·앱 파일 열기 요청 묶음, 미디어 쿼리(다크·reduced motion, 17~19행), `poll`(462행) | shell·settings | 다른 영역 상태 |
| `presentation.rs` | 232 | `PresentationState`: `theme_get_current`·`locale_get_current`(29~38행), 셸 색·편집기·배너 모양 계산 | shell(shell-94)·commands-ui | 없음 |
| `browser-editor.rs` | 1,467 | `BrowserEditor`(35~57행): 파일 뷰·dirty·mirror·설정 뷰·toast·툴팁·키바인딩 편집기 보유. `show_file`(1182행), `show_settings`(321행), `open_keybindings`(146행), `show_app_file`(1079행), `poll`(1314행) | editor·settings·commands-ui | 셸 프레임, 영역 패널 |
| `browser-application.rs` | 353 | `BrowserApplication::new`(105~194행): `setTimeout(0)` pump, 닫기 drain(144~162행) | shell | 없음 |
| `canvas.rs` | 204 | `CanvasContents` trait(19~24행), `BrowserCanvas::start`(91~154행, eframe `WebRunner`) | shell | 제품 `CanvasContents` 구현(지금은 probe만 구현) |
| `files.rs` | 883 | `FileViews`: `file_open`(315행)·`file_save`(100행), 디스크 충돌 선택, `fs:changed`·`fs:rescan-required`(402·409행), 충돌 배너(`conflict_banner::show` 724행) | editor | untitled, view state, 구문 강조, LSP, 찾기 |
| `dirty.rs` | 165 | `layout_set_dirty`(18행) 동기화, `FlushState` | editor | 없음 |
| `mirrors.rs` | 260 | `file_list_mirrors`(160행)로 hot-exit 초안 복원, `is_within_root`(226행) | editor | untitled mirror |
| `mirror-writes.rs` | 502 | `file_mirror_dirty`(54행)·`file_clear_mirror`(81행), `MIRROR_DEBOUNCE` 500ms(13행) | editor | `file_prune_mirrors`, untitled 4종 |
| `mirror-runtime.rs` | 121 | mirror debounce 타이머(`setTimeout`) | editor | 없음 |
| `close.rs` | 44 | `CloseState`·`drain_state`(26~44행): 페이지 닫기 전 저장·mirror drain | shell | 없음 |
| `app-files.rs` | 360 | `app_file_read`(72행)·`app_file_write`(68행): settings.json 등 앱 파일 탭 | settings | 없음 |
| `app-file-opens.rs` | 75 | `layout_open_tab`(36~37행)으로 settings.json 탭 열기 | settings | 없음 |
| `preferences.rs` | 125 | `settings_update`·`settings_set_theme`(11~19행) | settings | 없음 |
| `settings-catalog.rs` | 185 | `theme_list`·`locale_list`(24~25행), 응답 해석 함수 `json_payload`·`decode`·`invocation_error` | settings·commands-ui | 없음 |
| `settings-folders.rs` | 55 | `system_open_app_data_path`(21행, 서버 거부) | settings | 없음(원본과 같이 거부됨) |
| `settings-resources.rs` | 65 | 글꼴·셸 목록(`font_list`·`shell_profiles`) | settings | 없음 |
| `snippet-operations.rs` | 139 | `snippet_list`·`snippet_save`·`snippet_delete`(26~36행) | settings | 없음 |
| `theme-operations.rs` | 363 | `theme_list`·`theme_get`·`theme_save`·`theme_delete`(142~180행) | settings | 없음 |
| `font-preview.rs` | 191 | Canvas 2D로 글꼴 미리보기를 래스터화하는 `Renderer`(30행, `impl Painter` 139행) | settings | UI 글꼴 등록(CJK·codicon) |

정리: 데이터층(전송·셸 상태·파일·mirror·설정 계열)은 거의 다 있고, 화면은 "단일 파일 편집기 + 설정 계열 편집기"만 연결돼 있습니다. `ShellSnapshot`을 만들지만 그리는 셸 프레임은 없습니다.

### 3.3 UI crate(`native/taide-native-ui`) 사용 현황

- 이미 쓰는 모듈 19개(`rg -o "taide_native_ui::[a-z_]+" native/taide-remote-web/src`): `commands`(`ShellMutation`), `conflict_banner`, `editor_surface`(`NativeEditor`, `EditorOutput`), `font_preview`(`Painter` trait 구현), `keybinding_editor`, `keymap`, `presentation`, `settings_controls`, `settings_owner`, `settings_resources`, `settings_view`(`Views`), `shell`(`ShellColors`만), `snapshot`(`ShellSnapshot`), `snippet_catalog`, `snippet_edit`, `snippet_editor`, `theme_edit`, `toast`, `tooltips`.
- 쓰지 않는 surface trait: `ShellSurfaces`(`shell.rs` 292~337행)와 하위 5개(`surfaces/editor.rs` `EditorSurfaces` 17~64행, `surfaces/explorer_search.rs` `ExplorerSearchSurfaces` 7~43행, `surfaces/git.rs` `GitSurfaces` 4~8행, `surfaces/preview.rs` `PreviewSurfaces` 1~6행, `surfaces/terminal_agent.rs` `TerminalAgentSurfaces` 4~11행), `NativeShell::show`(`shell.rs` 477~514행), `ShellIntent`(`commands.rs` 53~108행). remote-web 소스에는 `ShellIntent`·`ShellSurfaces`·`NativeShell`이 한 번도 나오지 않고(`rg -n "ShellIntent|ShellSurfaces|NativeShell" native/taide-remote-web/src` 0건, 04 문서 3절 3번과 같음), `ShellMutation`(`commands.rs` 11~50행, 15종)만 `shell.rs` `mutation_call`로 명령에 바꿉니다.
- `ShellIntent` 규모: 최상위 변형 32개 = 영역 밖 24개(`Mutate`부터 `RequestCloseTabs`까지) + 영역 변형 8개(`Shell`·`Commands`·`Editor`·`ExplorerSearch`·`Git`·`TerminalAgent`·`Settings`·`Preview`). 영역 변형이 담는 `native/taide-native-ui/src/intents/*.rs`의 중첩 `Intent` 변형은 모두 85개이고, 그중 16개는 `#[cfg(feature = "native-host")]`라 remote-web 빌드(`default-features = false`)에는 없습니다. 영역별(전체/remote-web 빌드에 있는 것): shell 0/0(빈 enum), commands 6/2(`OpenPalette`·`OpenKeybindings`), editor 14/4(`NewUntitled`·`RequestSaveTab`·`EditDocument`·`FoldDocument`), explorer_search 8/8, git 50/50, terminal_agent 2/1(`NewTerminal`), settings 4/3(`OpenSettings`·`OpenSettingsFile`·`ChangeEditorFontSize`), preview 1/1(`ReopenWith`). 합계 85/69. host 게이트를 걷는 묶음(C4·D1)이 끝나면 게이트 변형 16개도 remote-web 빌드에 들어옵니다. 데스크톱 구현은 `native/taide-native-app/src/application.rs` 2784행 `impl ShellSurfaces for AppSurfaces`와 `domains/*.rs`의 영역 impl입니다. host 없이 쓰는 참고 구현은 UI `tests/workbench.rs` 171~425행 `Surfaces`(단, `required-features = ["native-host"]`)입니다.
- host 없이 컴파일되지 않는 것(remote-web은 `default-features = false`): `src/lib.rs`의 `native-host` 게이트 31곳(편집기 모듈 `editor_find`·`editor_find_widget`·`editor_completion`·`editor_diagnostics`·`editor_minimap`·`editor_sticky_scroll`·`editor_inlay_hints`·`editor_code_lenses`·`editor_code_actions`·`editor_rename`·`editor_documentation`·`editor_markup`·`editor_problems`·`editor_locations`·`editor_message`·`editor_overview`·`editor_display`·`editor_brackets`·`diff_view`·`controller`·`document_admission` 등), `editor_surface.rs`(게이트 472곳), `command-registry.rs`(180곳), `command-palette.rs`(64곳). 편집기 기능 대부분과 명령 팔레트가 원격에서 빠져 있는 이유입니다.
- 이 게이트 모듈의 다수는 host crate를 직접 쓰지 않습니다. 예: `editor-find.rs`·`editor-minimap.rs`·`editor-completion.rs`·`editor-display.rs`의 import는 `taide_native_editor`·`taide_model`·UI 내부뿐입니다. host crate(`taide_runtime` 등)를 직접 쓰는 UI 파일은 `controller.rs`, `document_admission.rs`, `commands.rs`, `settings-view.rs`, `settings-owner.rs`, `settings-resources.rs`, `snippet-catalog.rs`, `snippet-edit.rs`, `theme-edit.rs`, `theme-draft.rs`, `snapshot.rs`입니다(테스트 제외). 게이트를 걷어 낼 수 있는지는 모듈마다 컴파일로 확인해야 합니다(미확인).
- 설정 section: `settings-view.rs` 850~865행은 host 값(`sections_view::Host`)이 있으면 `Section::HOSTED` 5개(LSP·AI·Plugins·Sync·Remote, `settings-controls.rs` 48행)와 Performance를 더합니다. remote-web은 host 값을 넘기지 않아 `Section::BASIC` 8개만 보입니다. 이것은 동결 중 결정(`06-decisions.md` 6.6절 1번 A)과 같습니다.

### 3.4 현재 검사 결과(2026-12-03, 이 lane target)

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/remote-web-survey` | exit 0. remote-web 자체 경고 7건(rustc 경고 메시지로는 6개: `browser-editor.rs` 60~63행 `Feedback` 필드 4건, 170·266행 `show_keybindings`·`show_feedback` 미사용 1개 메시지, `browser-application.rs` 246행 `show_feedback` 미사용: 모두 `canvas` feature에서만 쓰여서 생김. 10절 수정 때 다시 실행해 같은 결과 확인), 외부 crate 경고 3건(vendored eframe `homepage`, `taide-native-editor/src/completion-model.rs` 127행 `fetch_update` deprecated, vendored egui `f32::EPSILON`) |
| 같은 명령 + `--features canvas` | exit 0, 외부 crate 경고 3건만 |
| `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir ... --no-fail-fast` | exit 0. 결과 묶음 18개(lib 0, 통합 테스트 파일 16개, doc 0) 합계 53 통과, 실패 0 |

통합 테스트 파일과 수: `files` 12, `settings-resources` 8, `mirrors` 5, `shell` 5, `preferences` 4, `dirty` 3, `mirror-writes` 3, `presentation` 3, `settings-catalog` 2, `theme-operations` 2, `app-file-opens` 1, `app-files` 1, `close` 1, `settings-folders` 1, `snippet-catalog` 1, `snippet-operations` 1. 모두 host target에서 도는 데이터층 검사이고, wasm 전용 모듈(`browser*.rs`, `canvas.rs`, `font-preview.rs`, `mirror-runtime.rs`)은 브라우저 probe로만 검사됐습니다(2026-10-05).

### 3.5 이미 보이는 결함과 제약

1. 글꼴: remote-web에 글꼴 등록 코드가 없습니다(`rg "set_fonts|FontDefinitions"` 0건). egui 기본 글꼴은 `Ubuntu-Light`·`Hack-Regular`·`NotoEmoji-Regular`·`emoji-icon-font`뿐이라(`epaint_default_fonts-0.36.2/fonts`) 한국어·일본어 UI가 네모로 나옵니다. 데스크톱은 시스템 글꼴과 codicon을 직접 넣습니다(`native/taide-native-app/src/ui-fonts.rs` 13행 `CODICON_FONT`, 22행 `UI_FONT_STACK`, 167행 `system_face`).
2. 시간 API: `native/taide-native-editor/src/find.rs` 4·528행이 `std::time::Instant::now()`를 씁니다. wasm32-unknown-unknown에서 이 호출은 실패(panic)하는 것으로 알려져 있으나 이 저장소에서 실행 확인은 하지 않았습니다(미확인). 지금은 remote-web이 편집기 찾기를 쓰지 않아 드러나지 않습니다. UI crate는 `web_time::Instant`를 씁니다(`native/taide-native-ui/src/lib.rs` 2행).
3. 채널: remote-web에 채널 처리가 없습니다(`rg -c "channel|Channel" native/taide-remote-web/src` 0건). `search_run`·`pty_spawn`·`pty_attach`·`lsp_spawn`을 쓸 수 없습니다.
4. 아이콘: UI `icons.rs`는 앱 crate의 SVG를 `include_bytes!`로 읽고(136~185행) resvg로 그립니다. 경로만 맞으면 wasm에서도 같은 자산을 씁니다.

## 4. 빠진 것 목록

"연결만": 서버 명령과 UI crate 위젯이 이미 있어 remote-web에서 호출·배선만 하면 되는 것. "전송 구현": remote-web에 새 전송·상태 코드(채널, 재연결, 브라우저 API, 앱 crate 위젯 이동 포함)가 필요한 것. "원본도 막음": 구현 대상이 아닌 것(같은 UI를 두고 서버 거부 오류를 그대로 보이거나 원본처럼 숨김).

| 영역 | 연결만 | 전송 구현 | 원본도 막음(구현 대상 아님) |
| --- | --- | --- | --- |
| shell | `NativeShell::show` + `RemoteSurfaces`(`ShellSurfaces`) 배선, `ShellIntent::Mutate` → `BrowserShell::mutate`(이미 있음), 프로젝트 그룹·표시 대화상자(UI `project_group_dialog`·`project_display_dialog`는 host 없이 컴파일됨), 프로젝트·그룹 명령 15개(`project_open/close/reorder/set_display`, `project_group_create/rename/set_color/set_members/delete/reorder/open`, `project_open_in_slot`, `layout_close_tab`, `layout_open_tab_in_split`, `app_get_info`) | 경로로 열기 대화상자(앱 `open_path_dialog.rs` 135줄을 UI로), 환영 화면(앱 `welcome.rs` 174줄), 탭 닫기 확인(앱 `close_dialog.rs` 70줄, `tab_close_batch.rs` 322줄), 상태바·시스템 사용량(앱 `system-usage-view.rs` 412줄, `system_usage_get` 폴링), 재연결 뒤 재조회(1.5절 7번), 글꼴 등록 | Finder 폴더 열기(`ShellIntent::OpenFolder` 무동작), 최근 프로젝트, `MoveTabToWindow`, `RevealPath`·`OpenPath`, 전체 화면, OS 알림 |
| editor | `editor_surface`의 host 게이트 기능(찾기·미니맵·sticky·접기 등)을 host 없이 컴파일되게 옮김(UI crate 변경), `layout_set_view_state`, untitled 6종(`layout_open_untitled`, `layout_convert_untitled`, `file_mirror_untitled`, `file_list_untitled_mirrors`, `file_clear_untitled_mirror`, `file_prune_untitled_mirrors`), `file_prune_mirrors` | 구문 강조(`taide-native-syntax`는 앱만 의존, 8절 D6), LSP 클라이언트(`lsp_spawn` 채널 + `lsp_send`, 앱 `lsp*.rs`의 host 결합 분리), AI 인라인(`ai_inline_complete/edit/request_cancel`, 앱 `editor-ai-completion.rs`·`editor-ai-edit.rs`), `find.rs`의 시간 API 교체 | 다른 이름으로 저장 대화상자(원본 `null`), `file_flush_complete` |
| explorer-search | 트리 명령 5종·파일 조작 4종·`layout_apply_path_change`·검색 보조 3종(`search_replace`, `search_cancel`, `search_list_files`)은 서버에 있음 | 탐색기 위젯 이동(앱 `explorer.rs` 2,247줄, `explorer_toolbar.rs` 131줄, `explorer-git-decorations.rs` 203줄, `navigation-icons.rs` 438줄. `problems-icons.rs`는 `taide_native_ui::icons::glyphs`를 다시 내보내는 3줄이라 옮길 대상이 아니고, 옮긴 위젯은 UI 경로를 직접 씀), 삭제 확인(`delete_dialog.rs` 56줄), 검색 패널(`search-panel.rs` 1,459줄, `search-results.rs` 450줄, `search-stream.rs` 84줄) + `search_run` 채널, 퀵 오픈 파일 목록, 문제 패널(`problems.rs` 892줄, LSP 진단 필요) | Finder에서 보기, 외부 앱으로 열기 |
| git | 41개 명령과 `ai_commit_message`는 서버에 있음, 이벤트 `git:status-changed`·`git:refs-changed` 중계됨 | Git 패널·모델 이동(`git-scm.rs` 2,086줄, `git-scm-model.rs` 464줄, `git-graph.rs` 611줄, `git-branch.rs` 555줄, `git-history.rs` 357줄, `git-commit.rs` 230줄, `git-diff.rs` 207줄, `git-commit-detail.rs`, `git-conflict.rs`, `git-blame.rs`, `git-gutter.rs`, `git-claude-diff.rs`), diff 보기(UI `diff_view`는 host 게이트) | 없음 |
| terminal-agent | 에이전트 목록·hook 상태·작업 감지·IDE 명령은 서버에 있음, 이벤트 `terminal:*` 4종·`agent:state-changed`·`ide:*` 4종 중계됨 | 브라우저 안 터미널 에뮬레이터(`native/taide-native-terminal`은 `taide-infra`·`tokio rt`에 의존해 wasm 불가, 8절 D7), 터미널 화면(앱 `terminal_surface.rs` 9,966줄, `terminal_tabs.rs` 487줄 등), PTY 채널(`pty_spawn`·`pty_attach`) + 재연결 재부착, 링크 해석, IDE diff·save 요청 처리 | CLI 설치·해제, 사용자 범위 hook, `agent_pending_external_opens`, 보안 맥락이 아닐 때 터미널 클립보드(원본처럼 비활성) |
| settings | HOSTED section 5개를 `sections_view::Host`로 켜기(데이터는 `lsp_detect_servers`, `plugin_list/reload`, `ai_token_status`, `ai_list_models`, `sync_status/upload/download`, `remote_status`, `remote_revoke_sessions`), Performance는 원본처럼 숨김 | HOSTED section 데이터 조회 상태(앱 `domains/settings.rs`의 조회 코드 대응), `sync:state-changed`·`remote:state-changed`·`lsp:install-progress` 이벤트 반영 | Performance, LSP 설치, 플러그인·VSIX 설치, 토큰 저장·삭제, sync 연결·해제, 원격 비밀번호·링크, 보호 설정 4개(서버가 제거) |
| commands-ui | `locale_get`, 키바인딩 편집기(이미 연결), toast·툴팁(이미 연결) | 명령 팔레트와 명령 레지스트리의 host 게이트(244곳) 해소와 원격 실행 경로, 외부 URL `window.open`(web-sys `Window`), 브라우저 클립보드 능력 판정(터미널 메뉴 비활성, 1.5절 5번), 경로 복사 `ShellIntent::CopyText`의 브라우저 클립보드 쓰기와 실패 때 `common.copyFailed` 오류 toast(1.5절 9번) | `perf_snapshot`·`perf_reset`(성능 스냅샷 명령) |
| preview | `file_read_raw`는 서버에 있음(raw 응답 `ResponsePayload::Binary`) | 이미지·SVG(디코드), video·audio·HTML(DOM 요소 또는 iframe + `/__taide/file`), 시트·발표·HWP(앱 파서를 `AppServices` 결합에서 분리), PDF(브라우저에 Rust 렌더러 없음, 8절 D8) | 외부로 열기 |

## 5. 제품 진입점과 자산 생성

### 5.1 진입점 위치

| 안 | 내용 | 판단 |
| --- | --- | --- |
| A(추천) | 동결 해제 뒤 `native/taide-remote-web` 안에 둡니다. `Cargo.toml`에 `[lib] crate-type = ["cdylib", "rlib"]`, feature `web-entry = ["canvas", "dep:wasm-bindgen-futures"]`, wasm 의존 `wasm-bindgen-futures = { version = "=0.4.79", optional = true }`를 더합니다. 새 `src/web-entry.rs`(wasm32 + `web-entry`)에 `#[wasm_bindgen(start)]` 함수가 `<canvas>`를 찾아 `BrowserCanvas::start`(`canvas.rs` 91행)에 제품 `CanvasContents`를 넘깁니다. 정적 파일은 새 `native/taide-remote-web/web/index.html`과 `web/main.js`(`import init from './taide_remote_web.js'; init()`)입니다 | 원본은 같은 패키지 안의 `src/main.tsx`·`index.html`이 진입점이므로 가장 가깝습니다. lock 변화 예상(새 버전 없음, 구현 때 7.2절 절차로 확인): remote-web `Cargo.lock`의 `taide-remote-web` 항목(2498~2512행) 의존 목록에 이미 lock에 있는 `wasm-bindgen-futures 0.4.79`(같은 lock 2810행) 한 줄. browser-probe `Cargo.lock`은 바뀌지 않을 것으로 예상합니다(근거와 확인 방법은 7.2절). `web-entry`를 feature로 묶는 이유: browser-probe가 remote-web을 rlib으로 쓰므로 feature 없이 start를 두면 probe wasm에도 start가 들어가 probe 페이지가 제품 앱을 띄웁니다 |
| B | 별도 wrapper crate(예: `native/taide-remote-web-entry`, cdylib)가 remote-web을 의존 | browser-probe와 같은 구조라 동작은 검증됐지만, lock과 `[patch.crates-io]`를 하나 더 유지해야 하고 새 lock이 remote-web lock과 버전이 어긋날 수 있습니다(browser-probe도 별도 lock을 만들었음, `docs/quality-assurance/2026-10-05-m8-rust-remote-browser-transport.md` 35행). 동결을 어차피 푸는 시점이라 이점이 작습니다 |

`index.html`에 인라인 스크립트를 두면 안 됩니다. native CSP가 `script-src 'self'`이기 때문입니다(remote-serving.rs 16행). 스타일은 `style-src 'self' 'unsafe-inline'`이라 인라인 `<style>`은 됩니다.

`web/index.html`·`web/main.js` 내용(A1):
- 원본 루트 `index.html`에서 옮길 것: `<meta charset="UTF-8">`, `<meta name="viewport" content="width=device-width, initial-scale=1.0">`(5행), `<title>TAIDE</title>`, 검은 배경과 boot splash(인라인 `<style>` 7~49행, `#boot-splash` 요소의 SVG·`TAIDE` 글자 52~77행). splash는 원본처럼 `html`에 `data-theme-ready`와 `data-locale-ready`가 모두 붙으면 사라집니다. 원본은 테마 조회가 끝날 때(`src/app/providers/theme-provider.tsx` 61~64행, `isFetched`)와 로케일 조회가 끝날 때(`src/app/providers/locale-provider.tsx` 20~23행) 붙이므로, 제품 `CanvasContents`가 `PresentationState`(`presentation.rs` 29~38행)의 테마·로케일 응답을 처음 적용한 뒤 web-sys `Element::set_attribute`로 붙입니다. 원본 `#root` 자리에는 canvas 하나를 둡니다.
- canvas 크기: `native/taide-remote-web/tests/browser-probe/canvas.html` 6~23행의 CSS(`html, body` 100%, `canvas` `width: 100%`·`flex: 1`·`min-height: 0`·`display: block`)를 시작점으로 하고 버튼·`<pre>`는 넣지 않습니다.
- `main.js`: `import init from './taide_remote_web.js'` 뒤 `init()`을 부르고, 실패하면 `console.error`만 남깁니다. 원본에는 번들 로드 실패 전용 화면이 없으므로(원본 `src/main.tsx` 37~41행은 React 루트 오류 때 splash를 걷고 오류 경계를 보이는 경로) 새 문구를 만들지 않습니다. wasm 시작 뒤 패닉·루트 오류에서 splash를 걷는 처리는 원본 37~41행에 맞춰 B1에서 정합니다.

### 5.2 wasm-bindgen CLI 도입

lock의 `wasm-bindgen = "=0.2.129"`(Cargo.toml 35행, lock 2797행)와 CLI 버전이 정확히 같아야 합니다. 지금 CLI는 저장소·cargo bin·registry 캐시 어디에도 없습니다(`/Users/hyunseokbyun/development/rust/cargo/bin`에 없음, registry에 `wasm-bindgen-cli-0.2.129`·`wasm-bindgen-cli-support-0.2.129` 없음). 어느 안이든 처음 한 번은 네트워크가 필요합니다.

| 안 | 내용 | 판단 |
| --- | --- | --- |
| A(추천) | `cargo install wasm-bindgen-cli --version =0.2.129 --locked --root <cargo target-dir>/tools/wasm-bindgen-0.2.129`. 생성 script가 `native/taide-remote-web/Cargo.lock`의 `name = "wasm-bindgen"` 버전을 읽어 `<root>/bin/wasm-bindgen --version` 출력과 비교하고, 다르거나 없으면 설치 명령을 안내하며 실패합니다 | wasm-bindgen 공식 안내 방식이고, `--locked`로 CLI 쪽 의존 버전도 고정됩니다. target-dir 아래라 git에 들어가지 않습니다(`.gitignore` 8행 `target`). 처음 설치에 네트워크가 필요하고 그 뒤로는 오프라인입니다 |
| B | 저장소에 도구 crate(예: `native/tools/wasm-bindgen-runner`, `wasm-bindgen-cli-support =0.2.129` 의존, lock 커밋)를 두고 `--locked --offline`으로 빌드 | lock을 저장소에 둔다는 점은 원본의 devDependency 고정과 비슷하지만, CLI가 아닌 라이브러리 API(`Bindgen`)를 직접 써야 하고 새 외부 crate 묶음이 저장소 lock에 들어옵니다 |
| C | 공식 release의 미리 빌드한 실행 파일을 SHA256 고정으로 내려받기(2026-10-05 검사 방식, 같은 문서 24행) | 플랫폼마다 URL·digest를 관리해야 하고 새 기계마다 네트워크가 필요합니다 |
| D | `trunk` 같은 번들 도구 | 새 도구가 더 크고 HTML 템플릿 처리가 필요 없습니다 |

### 5.3 자산 생성 절차(새 `scripts/build-remote-web.ts`, bun)

1. 인자: `--target-dir <절대 경로>`(기본은 `package-native.ts`와 같은 `experiments/native-shell-spike/target`), `--out <절대 경로>`(기본 `<target-dir>/remote-public`).
2. CLI 확인: 5.2절 A의 버전 비교. 실패하면 종료 코드를 단계별로 둡니다(`package-native.ts`의 `STEP_EXIT_CODE` 방식, 50~61행).
3. 빌드: `cargo build --release --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <target-dir>` → `<target-dir>/wasm32-unknown-unknown/release/taide_remote_web.wasm`.
4. 접착 코드: `wasm-bindgen --target web --no-typescript --out-name taide_remote_web --out-dir <stage> <wasm>` → `taide_remote_web.js`, `taide_remote_web_bg.wasm`(2026-10-05 검사의 `--target web --no-typescript` 사용 기록과 같은 형식).
5. 정적 파일 복사: `native/taide-remote-web/web/index.html`, `web/main.js`, 글꼴 자산(8절 D5 결정 뒤).
6. manifest 쓰기: `bundle-manifest.json` = `{"format":"taide-rust-remote-v1","entryWasm":"taide_remote_web_bg.wasm","files":[정렬된 파일 목록]}`. `files`에 manifest 자신은 넣지 않습니다.
7. 자체 검증: `remote-assets.rs`와 같은 규칙(`index.html` 포함, entry 포함, `.wasm`, 머리 `\0asm\x01\0\0\0`, 파일 수 ≤ 1024, 합계 ≤ 64 MiB, 확장자 html·js·json·wasm과 글꼴 확장자)을 script에서 다시 확인합니다. 글꼴 확장자 `woff`·`woff2`·`ttf`·`otf`는 `taide_infra::range_file::extension_mime`(`crates/taide-infra/src/range_file.rs` 50~53행)이 MIME을 주므로 서버가 받습니다. `ttc`는 목록에 없어 거부됩니다.
8. 크기 기록: 생성한 `taide_remote_web_bg.wasm`과 자산 합계의 바이트 수를 script 출력과 QA 문서에 남깁니다. 지금 remote-web `Cargo.toml`에는 `[profile.*]`가 없어 cargo 기본 release 설정(opt-level 3, LTO 없음)으로 빌드됩니다. 크기를 줄이려고 `[profile.release]`(`opt-level`·`lto`·`codegen-units`)를 더하는 것은 lock을 바꾸지 않지만 30 문서 P22("native release 프로필")에 해당하고, `wasm-opt`(binaryen)는 저장소에 없는 새 외부 도구라 D2와 같은 도입 결정(네트워크 P11)이 필요합니다. 그래서 A2는 측정만 하고, 합계가 payload 상한 64 MiB(`remote-assets.rs` 19행)를 넘으면 실패로 끝냅니다(7번 규칙). 상한 안이라도 줄일지는 측정값과 7.4절 8번 실기 결과를 붙여 사용자에게 묻습니다(P22·도구 도입).

### 5.4 `scripts/package-native.ts` 변경 지점

- 45~46행 `REMOTE_PUBLIC_PENDING` 상수와 187행 `console.warn(...)`을 지웁니다.
- `STEP_EXIT_CODE`(50~61행)에 `'remote-assets': 19`를 더하고, `assemble` 뒤 서명 전에 5.3절 script(또는 같은 함수)를 실행해 결과를 `join(RESOURCES_DIR, 'remote-public')`에 복사합니다. 실패하면 `fail('remote-assets', ...)`로 끝납니다. 이것이 "경고를 실패 단계로 바꾸는" 지점입니다.
- `verify-contents`(206~210행)에 `Contents/Resources/remote-public/bundle-manifest.json` 존재와 manifest의 모든 파일 존재 확인을 더합니다.
- 서명은 지금처럼 번들 전체에 한 번 하면 Resources도 봉인됩니다(`codesign --verify --deep --strict`, 192행).

## 6. 작업 분해

### 6.1 lane과 묶음

크기 기준: 작음(파일 3개 이하, 새 코드 약 300줄 이하), 중간(새 코드 또는 옮기는 코드 약 300~1,500줄), 큼(그 이상이거나 새 의존·구조 분리 포함). 근거 줄 수는 위 4절의 `wc -l` 값입니다. 검사 명령의 `<T>`는 lane 전용 target-dir입니다.

공통 검사(모든 묶음):
- `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features <canvas 또는 web-entry> --locked --offline --target-dir <T>`
- `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`(지금 53 통과, 줄어들면 안 됨)
- `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>`(2026-12-03 이 lane에서 exit 0, 10절). probe는 별도 workspace·lock이고 병합 게이트(`docs/utils/2026-11-03-native-merge-gate.sh`)가 검사하지 않으므로 묶음마다 직접 돌립니다.
- 어느 Cargo.toml이든 의존을 바꾼 묶음은 7.2절의 lock 갱신 절차를 먼저 끝낸 뒤 위 `--locked` 검사를 돌립니다.
- UI crate를 바꾸면 `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection ...`, 앱 crate를 바꾸면 해당 앱 lib 필터 `-- --test-threads=2`
- 바꾼 crate마다 `cargo fmt --manifest-path <Cargo.toml> -- --check`

| lane | 묶음 | 대상 파일 | 완료 조건 | 검사 | 선행 | 크기(근거) |
| --- | --- | --- | --- | --- | --- | --- |
| A rw-entry | A1 진입점 | `native/taide-remote-web/Cargo.toml`, `native/taide-remote-web/Cargo.lock`(한 줄 추가 예상), `native/taide-remote-web/tests/browser-probe/Cargo.lock`(불변 예상, 확인 대상), `src/lib.rs`, 신규 `src/web-entry.rs`, 신규 `web/index.html`, 신규 `web/main.js`(내용은 5.1절 끝) | `--features web-entry` release wasm 빌드가 cdylib `.wasm`을 만듦, 두 lock의 diff가 7.2절 A1 행과 같음, probe `--locked` check 통과, host 검사 53 통과 | 순서대로: (1) 7.2절 lock 갱신 절차(`--locked` 없이 `--offline`으로 remote-web·probe 각 한 번 → `git diff`로 두 lock 확인) (2) 공통 검사(probe `--locked` check 포함) (3) `cargo build --release --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>` | 8절 D3, 30 문서 P21(동결 remote-web 변경)·P22(Cargo 변경) 해제, 04 문서 4절 4번(이미 lock에 있는 crate의 직접 의존 승격은 사용자 결정 선례) | 작음~중간(새 코드 100줄 안팎이지만 파일 5개 + lock 2개라 파일 수 기준으로는 작음을 넘음) |
| A | A2 자산 script | 신규 `scripts/build-remote-web.ts` | 5.3절 1~8 동작, CLI 버전 불일치·빌드 실패·검증 실패마다 다른 종료 코드, wasm·자산 크기 기록 | `bun scripts/build-remote-web.ts --target-dir <T>` 성공과 일부러 만든 실패 2가지(CLI 없음, manifest 규칙 위반) | A1, D2(첫 설치 네트워크는 30 문서 P11) | 중간(새 script 약 200줄, 네트워크 1회) |
| A | A3 CSP와 번들 편입 | `scripts/package-native.ts`, `native/taide-native-app/src/remote-serving.rs` 16행 `BROWSER_CSP`, `native/taide-native-app/src/remote-http-tests.rs`(292행 근처 CSP 단언), `native/taide-native-app/src/remote-assets-tests.rs`(284행 근처 CSP 단언) | 5.4절 반영, 번들에 `remote-public/` 포함, 서명 검증 통과. `BROWSER_CSP`의 `script-src`가 `'self' 'wasm-unsafe-eval'`이 됨(2.3절 1번 기본 가정). 두 검사가 `'wasm-unsafe-eval'` 포함과 `'unsafe-eval'`·script `'unsafe-inline'` 없음을 단언(지금 단언 `contains("script-src 'self'")`는 바뀐 문자열에서도 참이라 그대로는 변화를 잡지 못함) | CSP: 먼저 두 단언을 더해 실패 확인 → 상수 수정 → 앱 lib 필터 `remote_http`·`remote_assets` `-- --test-threads=2`. 번들: `bun scripts/package-native.ts --target-dir <T>`(release 빌드 포함), 번들 안 manifest 확인 | A2 | 작음~중간(변경 약 60줄: script 약 40줄 + 상수 한 줄 + 단언 2곳, 파일 4개) |
| A | A4 서버 실기 확인 | 없음(실기에서 문제가 나오면 해당 묶음으로 돌아감) | 격리 데이터(`--data-dir`)로 켜고 loopback 브라우저에서 CSP 위반 없이 wasm이 시작되고 splash가 걷힘(사용자 실기 체크시트 항목, 7.4절 1·2·6·8번). A3 번들 전에 확인하려면 개발 빌드 실행 파일 옆에 A2 출력 `remote-public/`을 두면 됩니다(`Catalog::packaged`가 `.app`이 아니면 실행 파일 옆을 읽음, `remote-assets.rs` 71~99행). 이 경우에도 A3의 CSP 변경은 먼저 들어가야 합니다 | 체크시트 실기(30 문서 P15·P23) | A3의 CSP 변경 + A2(개발 빌드), 또는 A3 전체(번들) | 작음(실기가 본체) |
| B rw-base | B1 셸 프레임과 surfaces 골격 | 신규 `src/remote-surfaces.rs`(`RemoteSurfaces`: `ShellSurfaces`·하위 5개 trait, 영역 필드 블록), 신규 `src/remote-domains/{shell,editor,explorer_search,git,terminal_agent,settings,preview,commands}.rs`(영역별 `State`·`apply_intent` 틀), `src/web-entry.rs`(제품 `CanvasContents`), `src/lib.rs`(영역 모듈과 B2~B4가 채울 `channels`·`web_fonts`·`browser_platform` 모듈을 미리 등록, 6.2절) | (1) `NativeShell::show`가 `BrowserShell` snapshot으로 레일·슬롯·탭 바를 그림. (2) `ShellIntent` 최상위 32개를 exhaustive match로 처리: 영역 밖 24개는 B1이 직접 연결(`Mutate` → `BrowserShell::mutate`, 원본이 서버 거부 명령을 부르는 `RevealPath`·`OpenPath`·`MoveTabToWindow`는 원본처럼 같은 명령을 보내 `Forbidden` 오류 toast를 보임(원본: `src/widgets/explorer/explorer-container.tsx` 208행 `systemRevealPath(...).catch(notifyError)`, `src/widgets/editor-pane/editor-pane.tsx` 407행 `systemOpenPath(...).catch(...toast.error...)`, `src/widgets/editor-area/pane-tab-bar.tsx` 120행 `moveTabToWindow(..., { onError: notifyError })`), 원본 대화상자가 `null`인 `OpenFolder`만 아무 일도 하지 않음, 화면이 필요한 `OpenProjectByPath`·`OpenWelcome`·`RequestCloseTab(s)`·그룹·표시 대화상자 변형은 C1·C2가 채울 shell 영역 함수로 넘김), 영역 변형 8개는 `remote-domains/<영역>.rs`의 `apply_intent`로 넘김. 각 `apply_intent`는 중첩 `Intent`의 remote-web 빌드 변형(3.3절: 69개)을 빠짐없이 나열한 match이고, 아직 연결하지 않은 arm은 그 영역 lane이 채웁니다. B1이 바로 연결하는 중첩 변형은 이미 remote-web에 화면이 있는 `commands::Intent::OpenKeybindings`(`browser-editor.rs` `open_keybindings` 146행)와 `settings::Intent::OpenSettings`·`OpenSettingsFile`(`show_settings` 321행, `app-file-opens.rs`)입니다. (3) 기존 파일 편집·설정 화면이 탭 내용으로 연결됨 | 공통 + host target 검사: snapshot 고정값으로 `NativeShell::show` 1프레임 렌더, 영역 밖 24개 변형 → 명령 이름·인자 표 검사 | A1, D4 | 큼(새 코드 약 1,500줄 이상, 데스크톱 `AppSurfaces` 대응) |
| B | B2 채널 | `src/browser.rs`, `src/browser-shell.rs`, `src/channels.rs`(B1이 등록한 빈 모듈) | 채널 id 할당과 `__CHANNEL__:<id>` 인자, `ChannelJson`·`ChannelBinary`·`ChannelEnd`를 구독자에게 index 순서로 전달, 연결 끊김 때 구독 종료 | 공통 + host target 단위 검사(순서·종료·끊김) | B1 | 중간(약 300줄) |
| B | B3 글꼴 | `src/web-fonts.rs`(B1이 등록한 빈 모듈), `web/` 글꼴 자산, `THIRD_PARTY_LICENSES.md`, `.prettierignore`(필요 시) | 한국어·일본어·codicon이 그려짐(브라우저 실기), 데스크톱과 같은 family 이름 | 공통 + 체크시트 실기 | B1, D5 | 중간(코드 약 200줄 + 자산·라이선스) |
| B | B4 브라우저 경로 | `src/browser-platform.rs`(B1이 등록한 빈 모듈), `src/remote-domains/shell.rs`(`CopyText` arm), `Cargo.toml` web-sys feature | 외부 URL `window.open`, 클립보드 능력 판정(없으면 원본처럼 터미널 메뉴 비활성, 1.5절 5번), `ShellIntent::CopyText`를 `navigator.clipboard.writeText`로 쓰고 클립보드가 없거나 실패하면 `common.copyFailed` 오류 toast(1.5절 9번, 메뉴는 숨기지 않음), 재연결 뒤 영역별 `reconnect()` 호출, OS 알림·성능 기록 없음 | 공통 | B1 | 작음~중간(약 200줄, web-sys feature 추가는 lock 불변, 7.2절) |
| C rw-shell | C1 프로젝트·그룹·슬롯 | `src/remote-domains/shell.rs` | 1.3절 shell 명령 중 미호출 19개 연결, 그룹·표시 대화상자 | 공통 + 명령 인자 검사 | B1 | 중간(명령 19개, 대화상자는 UI에 있음) |
| C | C2 환영·경로로 열기·닫기 확인 | 앱 `welcome.rs`·`open_path_dialog.rs`·`close_dialog.rs`·`tab_close_batch.rs`를 UI crate로 이동, `src/remote-domains/shell.rs` | 원본 흐름과 같은 화면, 앱 쪽은 옮긴 경로를 씀(동작 불변) | 공통 + UI 검사 + 앱 lib 필터 `welcome`·`close` | B1 | 중간(옮기는 코드 701줄 = `welcome.rs` 174 + `open_path_dialog.rs` 135 + `close_dialog.rs` 70 + `tab_close_batch.rs` 322) |
| C | C3 상태바·시스템 사용량·zen | 앱 `system-usage-view.rs` → UI, `src/remote-domains/shell.rs` | `system_usage_get` 3초 폴링·상세 dialog, zen 상태바 숨김 | 공통 + UI 검사 | B1 | 중간(약 450줄) |
| C | C4 명령 팔레트·키맵(commands-ui) | UI `command-registry.rs`·`command-palette.rs`의 host 게이트 해소, `src/remote-domains/commands.rs` | 팔레트 4모드와 키맵 dispatch가 원격 실행 경로로 감, 실행 경로 없는 명령은 데스크톱 결정(`06-decisions.md` 9절 6번 갱신)과 같은 비활성 표시 | 공통 + UI `--features native-host,inspection` 전체 + remote-web wasm check | B1, C1 | 큼(게이트 244곳) |
| D rw-editor | D1 편집기 host 게이트 해소 | UI `src/lib.rs`, `editor_surface.rs`와 게이트 모듈들, `native/taide-native-editor/src/find.rs`(시간 주입) | 찾기·바꾸기·미니맵·sticky·접기·괄호 등 host가 필요 없는 기능이 remote-web에서 컴파일·동작, 데스크톱 동작 불변, 게이트가 풀려 remote-web 빌드에 들어온 `editor::Intent` 변형을 `remote-domains/editor.rs`에서 처리, lock 불변(시간 주입을 택한 경우, 7.2절) | UI 전체 검사, 앱 lib 편집기 필터, remote-web wasm check, probe `--locked` check | B1 | 큼(게이트 472곳 + 모듈 20여 개) |
| D | D2 untitled·view state | `src/files.rs`, `src/mirrors.rs`, `src/mirror-writes.rs`, `src/remote-domains/editor.rs` | untitled 6종·`layout_set_view_state`·`file_prune_mirrors` 연결 | 공통 + host 검사 추가 | B1 | 중간 |
| D | D3 구문 강조 | remote-web `Cargo.toml`, remote-web `Cargo.lock`, browser-probe `Cargo.lock`(7.2절: 비 optional 의존이면 둘 다 바뀜), `src/remote-domains/editor.rs` | 데스크톱과 같은 토큰 색, 두 lock diff가 7.2절 D3 행 범위 | 7.2절 lock 갱신 절차 → 공통 + wasm 빌드 + 두 lock diff 기록 | D1, D6 | 큼(새 의존 그래프, wasm 호환 미확인) |
| D | D4 LSP | 앱 `lsp*.rs`에서 host 결합 분리(공용 부분을 UI 또는 새 crate로), `src/remote-domains/editor.rs` | `lsp_spawn` 채널 세션으로 진단·완성·정의 이동 등 데스크톱과 같은 범위, 재연결 뒤 재시작 | 공통 + 앱 LSP 필터(LSP mock 필요) | B2, D1 | 큼(앱 LSP 파일 20여 개) |
| D | D5 AI 인라인 | `src/remote-domains/editor.rs`, 앱 `editor-ai-completion.rs`·`editor-ai-edit.rs`의 공용 부분 | `ai_inline_complete/edit/request_cancel` | 공통 | D1 | 중간 |
| E rw-explorer-search | E1 탐색기 | 앱 `explorer.rs`·`explorer_toolbar.rs`·`explorer-git-decorations.rs`·`navigation-icons.rs` → UI(`problems-icons.rs`는 UI `icons::glyphs` 재수출 3줄이라 옮기지 않고, 옮긴 위젯이 UI 경로를 직접 import), `src/remote-domains/explorer_search.rs` | 트리 5명령, `fs:*` 이벤트 반영, Git 장식(`git_status`), `explorer_search::Intent` 8개 중 탐색기 변형(`RevealInExplorer`·`RevealInAuxiliaryExplorer`·`ToggleAuxiliaryExplorer`·`ShowExplorer`·`ShowAuxiliaryExplorer`·`ReopenProject`) | 공통 + 앱 lib 탐색기 필터 | B1 | 큼(옮기는 코드 3,019줄 = 2,247 + 131 + 203 + 438) |
| E | E2 파일 조작 | `delete_dialog.rs` → UI, `src/remote-domains/explorer_search.rs` | 만들기·이름 변경·삭제·복사·`layout_apply_path_change` | 공통 | E1 | 중간 |
| E | E3 검색 패널·퀵 오픈 | 앱 `search-panel.rs`·`search-results.rs`·`search-stream.rs` → UI, `src/remote-domains/explorer_search.rs` | `search_run` 채널 결과·바꾸기·취소, `search_list_files` 퀵 오픈, `explorer_search::Intent::OpenSearch`·`OpenAuxiliarySearch` | 공통 + 앱 검색 필터 | B2, E1 | 큼(약 2,000줄) |
| F rw-git | F1 Git 패널 | 앱 `git-scm.rs`·`git-scm-model.rs`·`git-branch.rs`·`git-commit.rs` → UI, `src/remote-domains/git.rs` | 변경 목록·스테이징·커밋·브랜치·stash·push/pull/fetch | 공통 + 앱 Git 필터 | B1 | 큼(약 3,300줄) |
| F | F2 diff·그래프·기록·충돌·blame | `diff_view` 게이트 해소, 앱 `git-diff.rs`·`git-graph.rs`·`git-history.rs`·`git-commit-detail.rs`·`git-conflict.rs`·`git-blame.rs`·`git-gutter.rs`·`git-claude-diff.rs` | 나머지 Git 명령 전부, F1과 합쳐 `git::Intent` 50개 전부(`native/taide-native-ui/src/intents/git.rs` 23~265행) | 공통 | F1, D1 | 큼 |
| G rw-terminal-agent | G1 에뮬레이터 분리 | `native/taide-native-terminal`(emulator와 host 분리), remote-web `Cargo.toml`, lock 4개(remote-web·browser-probe·terminal·앱, 7.2절 G1 행) | 에뮬레이터 부분이 wasm32에서 컴파일, 데스크톱 터미널 검사 불변, lock diff가 7.2절 G1 행 범위 | 7.2절 lock 갱신 절차 → terminal crate 검사, 앱 터미널 필터, remote-web wasm check, probe `--locked` check, lock diff 기록 | B1, D7 | 큼(구조 분리 + 새 의존 그래프) |
| G | G2 터미널 화면·PTY | 앱 `terminal_surface.rs` 등의 화면 부분 → 공용, `src/remote-domains/terminal_agent.rs` | `pty_spawn/attach/write/resize/kill/set_paused/detach`, 재연결 재부착, 링크 해석 | 공통 + 앱 터미널 필터 | G1, B2 | 큼(9,966줄 파일 분할) |
| G | G3 에이전트·IDE·작업 | `src/remote-domains/terminal_agent.rs` | 에이전트 배지, 프로젝트 범위 hook, `detect_tasks`, `ide_*` 7종과 `ide:*` 이벤트 | 공통 | B1 | 중간 |
| H rw-settings | H1 HOSTED section | `src/browser-editor.rs`(`show_settings`), `src/remote-domains/settings.rs` | LSP·AI·Plugins·Sync·Remote section이 원격 데이터로 보이고 Performance는 숨김(D9 결정 시), 거부 동작은 원본처럼 오류 toast | 공통 + host 검사 | B1, D9 | 중간 |
| I rw-preview | I1 이미지·SVG | `src/remote-domains/preview.rs` | `file_read_raw` 바이트 → 디코드 → egui 텍스처 | 공통 | B1 | 중간(디코더 기능 범위 미확인) |
| I | I2 video·audio·HTML | `src/remote-domains/preview.rs`, web-sys feature | DOM 요소 또는 iframe을 canvas 위에 겹치고 `/__taide/file`을 씀 | 공통 + 실기 | B1 | 중간~큼(DOM 겹치기 좌표 동기화) |
| I | I3 시트·발표·HWP | 앱 `preview_spreadsheet*.rs`·`preview_presentation*.rs`·`preview_hwp*.rs`에서 `AppServices` 분리, remote-web `Cargo.toml`, remote-web·browser-probe `Cargo.lock`(공용 부분을 새 crate로 두면 앱 lock도, 7.2절 I3 행) | 데스크톱과 같은 모델로 그림, lock diff가 7.2절 I3 행 범위 | 7.2절 lock 갱신 절차 → 앱 미리보기 필터, remote-web wasm check, probe `--locked` check, lock diff 기록 | B1 | 큼(`calamine`·`zip`·`quick_xml`·`rhwp`의 wasm 호환 미확인) |
| I | I4 PDF | D8 결정에 따름 | D8 | D8 | B1, D8 | 미정 |

### 6.2 동시에 돌 수 없는 묶음(같은 파일)

| 공용 파일 | 고치는 묶음 | 운영 |
| --- | --- | --- |
| `native/taide-remote-web/src/lib.rs` 모듈 목록 | A1, B1~B4와 영역 묶음 대부분 | 알파벳 정렬 위치에 한 줄 추가만(seams 1.4절 규칙과 같음). B1이 영역 모듈 8개와 B2~B4가 채울 `channels`(모든 target, host 검사용)·`web_fonts`·`browser_platform`(둘 다 wasm32 전용)을 빈 파일로 미리 등록하므로, B2~B4와 영역 lane은 이 파일을 고치지 않습니다 |
| `native/taide-remote-web/Cargo.toml`, remote-web `Cargo.lock`, browser-probe `Cargo.lock`(그리고 7.2절 표의 다른 lock) | A1, B4, D3, G1, I2, I3(Cargo.toml). lock은 A1, D3, G1, I3(그리고 D1이 `web-time`을 택할 때) | lock을 바꾸는 묶음은 서로 동시에 돌리지 않습니다. 한 lane이 끝나 병합된 뒤 다음 lane이 7.2절 절차로 lock을 갱신합니다 |
| `src/remote-surfaces.rs` | B1(생성), 영역 묶음 | B1이 영역 블록(필드 한 줄씩)을 만들고 영역 lane은 `src/remote-domains/<영역>.rs`만 고칩니다(seams 1.4절과 같은 방식) |
| `src/browser-editor.rs` | D2, H1 | 같은 시간에 돌리지 않거나, B1에서 `BrowserEditor`의 설정 부분을 `remote-domains/settings.rs`로 떼어 둡니다 |
| `native/taide-native-ui/src/lib.rs`·`editor_surface.rs` | C2·C3·C4, D1, E1·E3, F1·F2 | `lib.rs`는 정렬 위치 한 줄 추가. `editor_surface.rs`는 D1만 고칩니다 |
| 앱 crate `lib.rs`와 옮기는 위젯 파일 | C2·C3, E1~E3, F1·F2, G2, I3 | 데스크톱 lane과 같은 파일을 고치므로 데스크톱 lane이 그 영역을 고치는 동안에는 돌리지 않습니다 |
| `native/taide-native-editor/src/find.rs` | D1 | 데스크톱 편집기 lane과 겹치지 않게 |
| `scripts/package-native.ts` | A3 | 패키징 lane과 겹치지 않게 |
| locale 카탈로그 `crates/taide-locale/resources/locales/{en,ko,ja}.json` | 새 문구가 생기는 묶음 | 원본 키만 씁니다. 새 키는 원칙상 없어야 합니다 |

### 6.3 순서

1. A1 → (A2 → A3 → A4)와 (B1 → B2·B3·B4)를 나란히. B1이 `lib.rs` 모듈 등록을 모두 끝내므로 B2·B3·B4는 서로 나란히 돌 수 있습니다.
2. B1이 끝나면 영역 lane C·D·E·F·G·H·I를 최대 4개씩(운영 규칙) 나란히. B2가 필요한 묶음(D4, E3, G2)은 B2 뒤.
3. lock을 바꾸는 A1·D3·G1·I3(그리고 `web-time`을 택한 D1)은 서로 직렬.
4. 영역 lane마다 기능표 행 갱신 방식은 8절 D10을 따릅니다.

## 7. 동결 해제 조건과 위험

### 7.1 해제 조건

1. 동결 해제 계획 결정 2·3(`docs/acknowledge/2026-12-03-native-remote-web-plan.md` 15~16행): 이 사양이 나왔고, 구현 lane 시작이 곧 해제입니다.
2. 8절 D2·D3·D4는 lane A·B 시작 전에 정해야 합니다. D5~D8은 해당 묶음 전에 정하면 됩니다.
3. 허락 항목과의 연결(30 문서): remote-web 소스·Cargo 파일을 바꾸는 모든 묶음(A1부터)은 P21(동결 remote-web 변경)이 풀려야 시작합니다. 동결 해제 계획 결정 3은 메인 채택이므로, lane A 시작 때 P21 행에 해결 기록을 남기는 것으로 해제를 확정합니다. Cargo 파일을 바꾸는 A1·B4·D3·G1·I2·I3은 P22(Cargo 허용 범위 밖 변경)에도 해당하고, 그중 새 외부 crate가 lock에 들어오는 D3·G1·I3(그리고 앱 lock에도 없는 crate가 필요하면)은 04 문서 4절 2번의 새 외부 의존 허락이 따로 필요합니다. 이미 lock에 있는 crate를 직접 의존으로 올리는 A1의 `wasm-bindgen-futures`와 D1의 `web-time`은 04 문서 4절 4번 선례처럼 사용자 결정으로 처리합니다. D2의 `cargo install`은 네트워크라 P11입니다. release 프로필 변경은 P22, 실기는 P15·P23입니다.
4. 해제와 함께 바꿀 문서: 04 문서 3절(동결 규칙 전체, 특히 1번 "remote-web 소스·`Cargo.toml`·`Cargo.lock`을 바꾸지 않음")과 4절 3번("remote-web lockfile은 바뀌면 안 됩니다"), 06 문서 75행(`remote-web 동결` 행), 30 문서 P21 행, `docs/handoff/native-completion/03-architecture.md` 1.2절, `docs/architecture.md` 923행, 병합 게이트 `docs/utils/2026-11-03-native-merge-gate.sh`의 remote-web 단계(지금 Wasm `--lib` check만, 42행, 20 문서 292행)에 `--features web-entry` check, host 검사, browser-probe `--locked` check 추가. 이 lane은 이 문서들을 고치지 않았습니다.

### 7.2 Cargo.lock 변화

원칙(근거는 지금 lock 내용):
1. remote-web 쪽 lock은 둘입니다. `native/taide-remote-web/Cargo.lock`(remote-web이 workspace 자신)과 `native/taide-remote-web/tests/browser-probe/Cargo.lock`(별도 workspace, remote-web을 path 의존으로 씀). 두 lock 모두 `taide-remote-web`·`taide-native-ui`·`taide-native-editor`·`taide-model`·`taide-remote-wire` 항목을 가집니다(remote-web lock 2460·2472·2482·2498·2515행, probe lock 2460·2472·2482·2513·2530행).
2. path crate의 비 optional 의존은 target과 무관하게 그 crate를 담은 모든 lock의 해당 항목에 기록됩니다. 예: remote-web의 wasm 전용 의존 `js-sys`·`web-sys`가 두 lock의 `taide-remote-web` 항목에 모두 있습니다.
3. optional 의존은 그 lock의 workspace 구성원이면 모든 feature를 켠 것처럼 기록되고(remote-web lock의 `taide-remote-web` 항목에 `canvas` 전용 `eframe`이 있음), 구성원이 아니면 실제로 켜진 feature의 의존만 기록됩니다(remote-web lock의 `taide-native-ui` 항목 2482~2495행에 `native-host` 전용 `taide-runtime` 등이 없음. probe lock의 `taide-remote-web` 항목에 `eframe`이 있는 것은 probe feature `canvas`가 `taide-remote-web/canvas`를 켜기 때문, probe `Cargo.toml` `[features]`).
4. 그래서 remote-web·UI·editor·model·wire의 `Cargo.toml` 의존 변경은 아래 첫 표에서 그 crate 행에 적힌 lock 모두에 반영될 수 있습니다. 병합 게이트가 `--locked`로 검사하는 lock은 앱·UI·editor·syntax·terminal·루트·remote-web이고(`docs/utils/2026-11-03-native-merge-gate.sh` 5·28~42행), probe lock은 검사하지 않으므로 6.1절 공통 검사로 따로 확인합니다.

path crate별 그 항목을 가진 lock(2026-12-03 `grep -rl '^name = "<crate>"' --include=Cargo.lock`):

| crate | 항목을 가진 lock |
| --- | --- |
| `taide-remote-web` | remote-web, browser-probe |
| `taide-native-ui` | UI, 앱, remote-web, browser-probe |
| `taide-native-editor` | editor, UI, syntax, 앱, remote-web, browser-probe |
| `taide-model`·`taide-remote-wire` | 위 6개 + 루트, terminal(그리고 `taide-model`은 `experiments/` 아래 3개) |

묶음별 예상:

| 묶음 | remote-web lock | browser-probe lock | 다른 lock |
| --- | --- | --- | --- |
| A1 | `taide-remote-web` 항목(2498~2512행)에 `"wasm-bindgen-futures",` 한 줄. 새 버전·새 `[[package]]` 없음(0.4.79가 2810행에 이미 있음) | 불변 예상: `wasm-bindgen-futures`가 `web-entry` 전용 optional이고 probe는 `web-entry`를 켜지 않음(원칙 3). 만약 `web-entry` 밖에서 비 optional로 넣으면 `taide-remote-web` 항목(2513~2527행)에 같은 한 줄(0.4.79가 2825행에 이미 있음) | 없음 |
| B4, I2 | web-sys feature 추가는 lock을 바꾸지 않습니다(feature는 lock에 기록되지 않음) | 같음 | 없음 |
| B3 | 없음(자산만) | 없음 | 없음 |
| C·E·F의 위젯 이동 | UI crate의 의존이 그대로면 없음. UI `Cargo.toml` 비 optional 의존이 바뀌면 `taide-native-ui` 항목 | 같음 | UI·앱 lock의 `taide-native-ui` 항목 |
| D1 | 기본은 `find.rs` 시간 주입으로 고쳐 모든 lock 불변. `web-time`을 `taide-native-editor` 직접 의존으로 올리면 `taide-native-editor` 항목(2472행)에 한 줄(`web-time 1.1.0`은 2985행에 이미 있음) | 같은 항목(2472행)에 한 줄(`web-time`은 3000행에 이미 있음) | UI·앱 lock: 같은 항목에 한 줄. editor·syntax lock: 한 줄 + `web-time 1.1.0` `[[package]]` 새 항목(두 lock에 `web-time`이 없고, 그 의존 `js-sys 0.3.106`·`wasm-bindgen 0.2.129`는 이미 있음) |
| D3 | `taide-native-syntax` path 항목과, 앱 lock에 있는 `ferriki-textmate 0.12.0`·`ferroni 1.8.1`·`regress 0.12.0`과 그 의존이 들어옵니다(버전은 앱과 같게) | 비 optional이거나 probe가 켜는 feature 아래면 같은 묶음이 들어옴. `web-entry` 전용 optional이면 불변 | 없음(`taide-native-syntax`를 remote-web만 의존할 때) |
| G1 | vendored `alacritty_terminal 0.26.0`(`native/vendor/alacritty-terminal`)과 `vte`, 그 의존 | D3과 같은 규칙 | terminal·앱 lock(emulator를 새 path crate로 나누면 그 항목과 의존 이동) |
| I3 | `calamine`·`zip`·`rhwp` 등 미리보기 파서 의존(`quick-xml 0.41.0`은 1952행에 이미 있음, 파서가 요구하는 버전과 같은지 미확인) | D3과 같은 규칙 | 앱 lock(공용 부분을 새 path crate로 두면) |

갱신 절차(04 문서 4절 5번과 같은 방식, lock을 바꾸는 모든 묶음):
1. `Cargo.toml`을 바꾼 뒤, 영향 lock마다 해당 manifest로 `--locked` 없이 `--offline`만 붙여 한 번 실행합니다. remote-web 쪽은 `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features <해당 feature> --offline --target-dir <T>`와 `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --offline --target-dir <T>`입니다. `cargo update`·`cargo generate-lockfile`은 다른 버전까지 바꿀 수 있으므로 쓰지 않습니다.
2. `git diff -- '*Cargo.lock'`이 위 표의 예상 범위(해당 항목의 의존 줄, 허락받은 새 `[[package]]`)뿐인지 확인합니다. 기존 `[[package]]`의 version·checksum이 바뀌었거나 예상 밖 lock이 바뀌었으면 멈추고 보고합니다.
3. 같은 명령을 `--locked --offline`으로 다시 실행해 통과를 확인하고, diff 요약을 QA 문서에 남깁니다.

새 외부 crate(앱 lock에도 없는 것)가 필요하면 허락 항목입니다(04 문서 4절 2번, 30 문서 P22).

### 7.3 UI crate 공개 API 변경이 데스크톱에 주는 영향

1. 위젯 이동(C2·C3·E·F·G2·I3): 앱 crate의 import 경로가 바뀌고, 그 위젯을 검사하던 앱 lib 검사가 UI crate로 옮겨 갑니다(선례: 31-A3, `20-gates-31-33.md` 173~204행). 동작은 바뀌지 않아야 하며, 옮기기 전후 같은 이름·같은 수의 검사가 통과해야 합니다. 옮기는 위젯은 host를 직접 부르지 않고 요청을 `ShellIntent`나 영역 출력으로 돌려줘야 합니다(seams 1.4절 98행과 2.8절 229행의 `FrameOutput` 방식). 앱 자원 `include_bytes!` 경로는 UI `icons.rs`처럼 상대 경로로 둡니다.
2. host 게이트 해소(C4·D1·F2): 데스크톱은 `native-host`를 켜므로 같은 코드가 그대로 컴파일됩니다. 게이트를 걷으면 그 모듈이 remote-web wasm 그래프에도 들어가므로, wasm에서 안 되는 API(`std::time::Instant`, 스레드, 파일 시스템)를 쓰는지 모듈마다 확인해야 합니다.
3. `ShellIntent` 결합: remote-web이 최상위 32개 변형과 영역별 중첩 `Intent`(remote-web 빌드에서 69개, 3.3절)를 exhaustive match로 처리하면, 앞으로 데스크톱 lane이 변형을 더할 때 remote-web 컴파일이 깨집니다. 원본은 같은 화면을 공유하므로 이 결합이 의도한 것입니다. 병합 게이트의 remote-web wasm check가 이를 잡습니다.
4. 공용 경로 유지: `taide_native_ui::commands::ShellMutation`과 remote-web이 쓰는 모듈 경로는 지금처럼 유지합니다(`04-rules-and-conventions.md` 3절 3번).

### 7.4 브라우저 실기가 필요한 항목

| # | 항목 | 근거·이유 |
| --- | --- | --- |
| 1 | CSP 아래 wasm 컴파일 | 지금 `script-src 'self'`로는 막힌다는 것이 기본 가정이고(2.3절 1번), A3에서 `'wasm-unsafe-eval'`을 더한 뒤 A4에서 콘솔에 CSP 위반이 없는지 확인합니다. Safari를 포함한 대상 브라우저마다 확인합니다(지원 범위 미확인) |
| 2 | LAN 평문 HTTP에서 그래픽 백엔드 | WebGPU는 secure context에서만 됩니다. egui-wgpu는 non-secure에서 WebGPU를 빼려는 코드와 `PRIMARY \| GL` 기본값을 가집니다(`egui-wgpu-0.36.2/src/setup.rs` 103~131·246행, 기본 feature에 `wgpu/webgl`). 실제 WebGL2 대체 동작은 미확인 |
| 3 | 한국어 IME 조합 | eframe web의 텍스트 입력 경로와 vendored egui 입력 patch(`native/vendor/egui-input`) |
| 4 | 클립보드 | 평문 HTTP에서는 `navigator.clipboard`가 없습니다(원본 `terminal-clipboard-availability.ts`). egui 복사·붙여넣기 동작 미확인 |
| 5 | CJK 글꼴과 codicon | 3.5절 1번 |
| 6 | 재연결·4001 로그인 이동 | 2026-10-05 검사용 서버에서만 확인됨(`docs/quality-assurance/2026-10-05-m8-rust-remote-browser-transport.md` 26행) |
| 7 | 휴대폰 브라우저(터치·화면 키보드·성능) | 원본 설계가 폰 브라우저를 전제(`docs/features/remote-control.md` 4절) |
| 8 | wasm 크기와 첫 로드 시간 | payload 상한 64 MiB(remote-assets.rs 19행), 실제 크기 미측정. A2가 크기를 기록하고(5.3절 8번), 줄일지는 이 실기 결과와 함께 묻습니다 |
| 9 | 미리보기 DOM 겹치기(video·audio·HTML·PDF) | 4절 preview |
| 10 | 페이지 닫기 drain | `close.rs`·`browser-application.rs` 144~162행의 저장·mirror drain이 브라우저 닫기에서 끝나는지 |

### 7.5 그 밖의 위험

1. 검사 도구: 기존 브라우저 검사(`tools/m8-remote-rust-*-probe.ts`)는 Playwright(`node_modules`)에 기대므로 배치 33의 TS 도구 제거와 함께 사라질 수 있습니다. 원격 클라이언트 검사를 어디서 돌릴지 정해야 합니다(8절 D11).
2. 이중 유지: 데스크톱 기능이 늘 때마다 원격 쪽 연결도 필요합니다. 위젯 공유(D4 추천안)가 이 비용을 줄이는 이유입니다.
3. wasm 호환 미확인 의존: D3·G1·I3의 crate가 wasm32-unknown-unknown에서 컴파일되는지 확인하지 않았습니다. 안 되면 해당 기능은 결정을 다시 받아야 합니다.
4. 규모: 영역 lane만 7개이고 그중 D·E·F·G·I는 큼입니다. 배치 33(TS 제거)의 선행 조건이므로 출시 일정에 직접 영향을 줍니다.

## 8. 결정이 필요한 것

| # | 질문 | 선택지 | 추천 |
| --- | --- | --- | --- |
| D1 | beta(배치 32-4)를 원격 클라이언트 없이 시작할지 | (가) 원격 접속을 beta에서 제외한다고 알리고 먼저 시작, (나) 원격 클라이언트를 끝낸 뒤 시작 | (가). 계획 문서의 기준(lane 4개 이하면 끝낸 뒤 시작)을 넘는 9개 lane이고 그중 5개가 큼입니다 |
| D2 | wasm-bindgen CLI 0.2.129 도입 방식과 첫 설치의 네트워크 | 5.2절 A·B·C·D | A(`cargo install --locked --version =0.2.129 --root <target-dir>/tools/...`, 네트워크 1회 허락 필요: 30 문서 P11. B는 새 외부 crate가 저장소 lock에 들어와 04 문서 4절 2번·P22) |
| D3 | 제품 진입점 위치 | 5.1절 A·B | A(동결 해제 뒤 crate 안, feature `web-entry`). remote-web `Cargo.toml`·lock을 바꾸므로 30 문서 P21·P22 해제와 `wasm-bindgen-futures` 직접 의존 승격(04 문서 4절 4번) 결정이 함께 필요합니다(7.1절 3번) |
| D4 | 위젯 공유 방식 | (가) 앱 crate의 순수 UI 위젯을 UI crate(host 없이 컴파일)로 옮겨 데스크톱과 공유, (나) remote-web 전용으로 다시 구현, (다) 화면 픽셀 스트리밍 | (가). 원본은 같은 화면을 그대로 내려 줍니다. (나)는 화면이 두 벌이 되어 어긋나고, (다)는 원본 설계가 상태 미러링으로 정했습니다(`docs/features/remote-control.md` 1.2절) |
| D5 | CJK 글꼴 공급 | (가) OFL 등 재배포 가능한 한글·일본어 글꼴 파일을 `remote-public`에 넣고 시작 때 내려받아 egui에 등록(라이선스 표기), (나) 브라우저 Canvas 2D로 글자를 래스터화(egui 글꼴 경로를 바꾸려면 epaint patch가 필요한데 `04-rules-and-conventions.md` 4절 8번이 금지), (다) 서버가 macOS 시스템 글꼴 파일을 내려줌(재배포 라이선스 불명) | (가). 어떤 글꼴을 쓸지는 사용자 결정입니다 |
| D6 | 구문 강조 | (가) remote-web이 `taide-native-syntax`를 직접 의존(UI·editor에는 넣지 않으므로 기존 정규식 위치 결정과 충돌 없음, remote lock 변화, wasm 호환 미확인), (나) 서버가 토큰을 계산해 보내는 새 명령(허용 목록 변경, 원본에 없음) | (가) |
| D7 | 터미널 에뮬레이터 | (가) `taide-native-terminal`을 emulator(wasm 가능)와 host로 나눠 브라우저가 PTY 바이트를 직접 해석(원본 xterm.js 구조와 같음), (나) 서버가 화면 격자를 보내는 새 프로토콜 | (가) |
| D8 | PDF 미리보기 | 데스크톱은 macOS PDF 렌더러(`preview_pdf_macos.rs`)라 브라우저에 쓸 Rust 렌더러가 저장소에 없습니다. (가) 브라우저 내장 PDF 보기를 iframe으로(원본 pdf.js 화면과 다름, `/__taide/file` 응답의 sandbox CSP에서 동작하는지 미확인), (나) 새 PDF 렌더 crate 도입(허락 항목), (다) 원격에서는 PDF 미리보기 미지원 표시 | 실기로 (가)가 되는지 먼저 확인하고, 안 되면 (나)와 (다) 중에서 고릅니다 |
| D9 | 원격 설정 section | (가) 원본처럼 Performance만 숨기고 HOSTED 5개를 보임, (나) 동결 중 결정(`06-decisions.md` 6.6절 1번 A: 8개만)을 유지 | (가). 6.6-1 A는 동결을 전제로 한 결정이고 원본은 Performance만 숨깁니다(`settings-view.tsx` 115행) |
| D10 | 기능표 기록 방식 | (가) 기능표에 원격 영역 표를 새로 두고 묶음마다 행 추가, preview-39(frozen)는 I lane이 처리, (나) 기존 영역 행 비고에 원격 상태 병기 | (가). 데스크톱 행 판정과 섞이지 않습니다 |
| D11 | 배치 33 뒤 원격 브라우저 검사 도구 | (가) Playwright 대신 Rust 쪽 headless 검사 도구 도입(새 의존, 허락), (나) 사용자 실기 체크시트만, (다) TS 검사 도구만 따로 남김 | (나)를 기본으로 하고 자동 검사가 필요해지면 (가)를 다시 묻습니다 |

## 9. 이 문서의 검증 기록

| 명령 | 결과 |
| --- | --- |
| `git -C /Users/hyunseokbyun/development/TAIDE-lanes/remote-web-survey status` | 시작 때 미커밋 변경 없음 |
| `bun docs/utils/2026-12-03-remote-web-command-areas.mjs` | `allowed=177 unique=177 denied=29 serverCovered=177`, 1.2·1.3·1.4절 표와 remote-web 사용 43개 + 거부 1개 |
| remote-web Wasm `--lib` check | exit 0, 3.4절 |
| remote-web Wasm `--lib --features canvas` check | exit 0, 3.4절 |
| remote-web host `--features inspection` test | exit 0, 53 통과 |
| 이름 재확인(rg) | 첫 작성 때 인용한 파일·함수·검사 이름을 다시 검색해 확인했습니다. 그때의 명령 목록은 이 문서에 남기지 않았습니다. 리뷰(2026-12-03)가 서버 테스트 이름 18개, 서버·자산·정책·CSP·`package-native.ts`·TS 쪽 줄 번호, 이벤트 28개, UI 게이트 수(31·472·180·64), 앱 위젯 줄 수, wasm-bindgen CLI 부재, egui-wgpu 설정을 독립 확인해 모두 일치했습니다 |
| 수정 때 실행(2026-12-03, 10절) | `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/remote-web-survey`: exit 0(경고만, 오류 없음), lock 불변(`git status`에 lock 변경 없음) |
| 수정 때 실행 | 3.4절 첫 명령(remote-web Wasm `--lib` `--locked` check) 재실행: exit 0, 자체 경고 7건(메시지 6개)·외부 경고 3건으로 3.4절과 같음 |
| 수정 때 검색 | `find <저장소> -name Cargo.lock`(17개), `grep -rl --include=Cargo.lock '^name = "<crate>"'`(`taide-remote-web`·`taide-native-ui`·`taide-native-editor`·`taide-model`·`taide-remote-wire`·`web-time`·`taide-native-terminal`), 두 remote-web lock의 `taide-remote-web`·`taide-native-ui`·`wasm-bindgen-futures`·`web-time` 항목(`grep -n -A`), `grep -rn -E "ShellIntent\|ShellSurfaces\|NativeShell" native/taide-remote-web/src`(0건, 표 안이라 `\|`로 적음), `native/taide-native-ui/src/intents/*.rs` 변형 수(`grep -c -E "^    [A-Z]"`와 파일 읽기), `wc -l`(C2·E1 대상 앱 파일), `grep -rln copyTextToClipboard src`, CSP 단언(`grep -n "script-src"`), 병합 게이트 manifest(`grep -n manifest-path docs/utils/2026-11-03-native-merge-gate.sh`) |

이 lane은 코드·기능표·다른 문서를 바꾸지 않았습니다. 바꾼 파일은 이 문서와 표 생성 script `docs/utils/2026-12-03-remote-web-command-areas.mjs`뿐입니다. script는 1·3절 표를 다시 만드는 재현 수단으로 `docs/utils` 규약(작업에 쓴 보조 script)에 따라 둔 것이고, 메인 채택 결정 1("산출물은 문서 하나")의 예외로 남길지는 병합 때 메인이 정합니다.

## 10. 리뷰 반영 수정(2026-12-03)

리뷰 1회(차단 1건, 과대 판정 3건, 비차단 10건)를 실제 파일로 확인해 반영했습니다. 코드는 바꾸지 않았습니다.

| 리뷰 항목 | 확인 결과 | 반영 위치 |
| --- | --- | --- |
| 차단: lock 범위를 remote-web lock 하나로만 적음 | 맞음. browser-probe lock에도 `taide-remote-web`·UI·editor·model·wire 항목이 있고(7.2절 원칙 1), editor 의존 변경은 lock 6개에 반영됨. 다만 리뷰의 실패 예시(A1 뒤 probe `--locked` 실패)는 A1 사양(`wasm-bindgen-futures`를 `web-entry` 전용 optional로 둠)에서는 일어나지 않을 것으로 봅니다. 구성원이 아닌 path 패키지의 optional 의존은 켜진 feature만 lock에 기록되기 때문입니다(remote-web lock의 `taide-native-ui` 항목에 `native-host` 전용 의존이 없음). 실제 갱신으로 확인하지는 않았으므로(동결 파일이라 이 lane은 바꿀 수 없음) "불변 예상"으로 적고 확인 절차를 넣었습니다 | 6.1절 공통 검사·A1·D1·D3·G1·I3 행, 6.2절, 6.3절 3번, 7.2절 전체 |
| 과대: 0절 2번 서버 완료 범위 | 맞음. 합성 자산 기준 자동 검사까지로 좁히고 남은 실제 자산·브라우저 검증을 적음 | 0절 2번 |
| 과대: 3.4절 경고 수 미확인 | 재실행해 같은 결과 확인. 7건은 rustc 메시지로 6개라는 점을 덧붙임 | 3.4절, 9절 |
| 과대: 9절에 명령 없음 | 맞음. 첫 작성 때 명령은 남기지 않았다고 고치고, 이번 수정의 명령을 적음 | 9절 |
| 0절 4번 결정 수 7개 vs 11개 | 맞음. 11개로 고치고 방향을 가르는 7개(D2~D8)와 나머지 4개를 나눠 적음 | 0절 4번 |
| C2·E1 줄 수 | 맞음(701줄, 3,019줄). `problems-icons.rs`는 3줄 재수출이라 E1 이동 대상에서 뺌 | 4절 shell·explorer 행, C2·E1 행 |
| `ShellIntent` 범위 | 맞음. remote-web은 `ShellIntent`를 쓰지 않고 `ShellMutation` 15종만 씀. 중첩 `Intent`는 리뷰의 "약 100개(git 약 60개)"가 아니라 85개(git 50개, `Section`·`ConflictAction` enum 변형 10개를 빼면)이고 remote-web 빌드에는 69개 | 3.2절 `shell.rs` 행, 3.3절, B1·E1·E3·F2 행, 7.3절 3번 |
| 1.5절에 경로 복사 분기 누락 | 맞음. 9번 행 추가, B4와 4절 commands-ui 행에 반영 | 1.5절 9번, 4절, B4 |
| CSP | 반영. `'wasm-unsafe-eval'` 추가를 기본 가정으로 바꾸고 A3에서 상수와 단언(지금 단언은 바뀐 문자열에서도 참이라 변화를 잡지 못함)을 고치게 함. A4는 개발 빌드로 A3 번들 전에 확인 가능 | 2.3절 1번, A3·A4 행, 7.4절 1번 |
| 허락 항목 번호 연결 | 반영(P21·P22·P11·P15·P23, 04 문서 4절 2·4번). 갱신할 문서 목록에 04 문서 3절·4절 3번, 06 문서 75행, 30 문서 P21 행 추가 | 7.1절 3·4번, A1·A2 행, D2·D3 |
| 근거 문서 경로 | 반영 | 머리말 |
| 보조 script | 의도한 추가. 병합 때 메인 확인 필요라고 적음 | 9절 끝 |
| index.html·release 프로필 | 반영. 원본 `index.html`의 viewport·splash와 해제 조건, probe `canvas.html` CSS를 시작점으로 지정, 로드 실패는 원본에 전용 화면이 없어 새 문구 없음. release 프로필은 P22, `wasm-opt`는 새 도구라 A2는 측정만 함 | 5.1절 끝, 5.3절 8번, A2 행, 7.4절 8번 |
| B1의 모듈 미리 등록 | 반영. B1이 `channels`·`web_fonts`·`browser_platform`도 등록하고 B2·B3 선행을 B1로 바꿈 | B1~B4 행, 6.2절, 6.3절 1번 |
| (자체 발견) B1의 "원본도 막는 변형은 아무 일도 하지 않음" | 원본과 다름. 원본은 `RevealPath`·`OpenPath`·`MoveTabToWindow`에서 거부 명령을 보내 오류 toast를 보임(1.5절 끝 문단과도 어긋났음). 대화상자 `null`인 `OpenFolder`만 무동작으로 고침 | B1 행 |
