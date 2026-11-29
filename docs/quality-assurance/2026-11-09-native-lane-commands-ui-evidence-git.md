# native lane commands-ui 묶음 1/4: evidence-git

> 작성일: 2026-11-09 · lane: `commands-ui` (worktree `TAIDE-lanes/commands-ui`, 브랜치 `lane/commands-ui`, 시작 HEAD `8df2a5e2`, 시작 시 미커밋 변경 없음)
> 기준: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.1절(묶음 0)·3.2절(묶음 3), `docs/handoff/native-completion/04-rules-and-conventions.md`, `06-decisions.md`, `30-pending-permissions.md`(P03 CLI 설치, P09 실제 저장소 git 변경). target `TAIDE-lanes/targets/commands-ui`.

## 대상 ID와 판정

묶음 0(근거 정정, 코드 변경 없음)

- [x] commands-ui-32 `cli.connectExternalEditor` → complete
- [x] commands-ui-33 `cli.installShellCommand` → complete
- [x] commands-ui-34 `cli.uninstallShellCommand` → complete
- [x] commands-ui-61 find / search / search-replace 키 → complete
- [x] commands-ui-83 status-error-banner → complete
- [x] commands-ui-82 error-boundary → missing에서 partial로 정정(남은 것: 편집기 영역·루트 경계, wave 4)

묶음 3(git 병합 완료 뒤 실제 팔레트·키 App 검사)

- [x] commands-ui-14 `view.git` → complete (팔레트 경로 App 검사 추가)
- [x] commands-ui-62 explorer / git 키 → complete (git lane 실제 키 검사 재실행)
- [x] commands-ui-36 `git.revertHead` → complete (임시 저장소 팔레트 App 검사 추가)
- [x] commands-ui-37 `git.createTagOnHead` → complete (같은 검사)
- [x] commands-ui-38 `git.toggleBlame` → complete (팔레트 App 검사 추가)
- [x] commands-ui-39 `git.openFileHistory` → complete (같은 검사)
- [x] commands-ui-59 키맵 디스패치 대상 41개 → complete (전수 단언 추가)
- 87의 git 항목 확인: git-56~63 근거 검사(`git::editor_tests`)를 재실행했습니다. 87 행 자체는 이번 대상이 아니라 바꾸지 않았습니다(scrim 단언은 묶음 7).

## 원본 동작 근거

- 32·33·34: `src/entities/agent/agent.commands.ts` 18-66(macOS만 등록, 범주 셸 명령, 활성 조건·키 없음). connect는 설치 상태가 `installed && !dangling`이 아니면 설치 후 `settings.cliInstallFailed`/`settings.cliExternalEditorConnected`, install은 `settings.cliInstallSuccess`/`settings.cliInstallFailed`, uninstall은 `settings.cliUninstallSuccess`/`settings.cliUninstallFailed`.
- 61: `src/widgets/editor-area/editor-area.tsx` 153-167(`openFind`는 위젯 focus 편집기면 찾기, 아니면 검색 패널, `openGlobalSearch`의 한 줄 선택 seed), 292-299(`find`·`search`·`search-replace`는 focused slot만).
- 83: `src/shared/ui/status-error-banner.tsx`(32px 고정 배너, `status-error` 15% 바탕, 재시도 버튼), 소비자는 로케일·테마 공급자.
- 82: `src/shared/ui/error-boundary.tsx` 32-126, 경계 8곳(`docs/quality-assurance/2026-10-27-native-error-isolation-file-drop.md`).
- 14·62: `src/shared/lib/command-catalog.ts` 94 `view.git` → `requestShowExplorerView('git')`, 키 `git`(⌃⇧G), 활성 조건 없음, focused slot만.
- 36: `src/entities/git/git.commands.ts` 14-22·29·32. 활성 = 활성 프로젝트. `revertGitCommit({ rev: 'HEAD' })` → 충돌이면 `git.revertConflict` warning, 아니면 `git.revertSuccess` success, 오류는 `describeIpcError`.
- 37: 같은 파일 24-27·33. 활성 = 활성 프로젝트. `requestShowExplorerView('git')` + `requestOpenCreateTagDialog({ target: 'HEAD' })`.
- 38·39: 같은 파일 34-45. 활성 조건 없음. focused 편집기에서 `taide.toggleBlame`/`taide.openFileHistory` 실행, 편집기가 없으면 무동작.
- 59: `src/shared/lib/keymap/keymap.ts` 97-243의 41개 엔트리.

## 원본과 다르게 둔 점(근거)

- 33: 관리자 대화상자 취소는 성공 문구를 보이지 않습니다(06 문서 6.7 결정 8 예외, terminal-agent 결정 7 A). 설치 성공 판정은 원본(오류 없으면 성공)과 달리 설치 상태 확인 결과를 따릅니다.
- 32~34: Settings CLI 행(settings-16)은 `settings_ports::CliPorts`, 명령은 `agent_cli::Ports`로 설치 구현이 두 갈래입니다. 원본도 명령과 Settings 행이 같은 IPC를 따로 부르고 명령 뒤 query를 무효화하지 않으므로 화면 결과 차이는 없습니다(16 문서 3.1절).
- 38·39: 원본은 편집기가 없을 때 활성 행·무동작이고 native도 같습니다(`Enablement::Always`). 결정 2 A(무동작 명령은 비활성 행)는 40·43에만 걸린 결정이라 git lane 구현대로 원본과 같게 두었습니다.

## 구현

코드 동작 변경은 없습니다. 검사만 더했습니다.

- `native/taide-native-app/src/application-commands-tests.rs`(`domains::commands::tests`)
    - 기존 `실제_app_팔레트_view_explorer는_…` 본문을 helper `assert_palette_view_targets_focused_slot(name, command, expected)`로 옮기고 `view.explorer`/`view.git` 두 검사가 함께 씁니다(같은 본문을 두 번 쓰지 않기 위한 최소 이동, 검사 내용은 같음).
    - 새 검사 4건
        - `실제_app_팔레트_view_git은_포커스_슬롯만_접힘을_풀고_git_보기로_바꾼다`(14): 두 프로젝트·두 slot·둘 다 접힘·Outline 보기에서 실제 팔레트로 `view.git` → focused slot만 접힘 해제·`View::Git`, 다른 slot은 Outline·접힘 유지.
        - `실제_app_프로젝트가_없으면_팔레트_git_revert와_태그는_비활성이고_보기_blame_이력은_무동작이다`(14·36·37·38·39): 프로젝트가 없으면 `git.revertHead`·`git.createTagOnHead` 행은 비활성·비선택, `view.git`·`git.toggleBlame`·`git.openFileHistory`는 활성 행으로 실행되고 팔레트가 닫히며 toast·레이아웃 수·git 편집기·파일 이력 변화가 없습니다.
        - `실제_app_팔레트_git_revert_head는_head를_되돌리고_태그_명령은_포커스_slot_git_보기에_head_태그_대화상자를_하나만_연다`(36·37): 임시 저장소(`domains::git::fixture::repository`, 전역·시스템 git 설정과 hook 차단)에 두 번째 commit을 만든 뒤 실제 팔레트로 `git.revertHead` → `git.revertSuccess` success toast, `git log -1` = `Revert "test(fixture): second"`, `b.txt` 없음. 이어서 사이드바를 Files로 둔 채 `git.createTagOnHead` → focused slot이 `View::Git`, 패널 태그 요청 target `HEAD`, 대화상자 제목과 `HEAD` 텍스트가 그려짐. 같은 명령을 다시 보내도 같은 대화상자(`opened` 같음, 제목 텍스트 수 불변).
        - `실제_app_팔레트_git_blame과_파일_이력은_빈_pane에서_무동작이고_파일_편집기에서_blame_overlay와_이력을_연다`(38·39): 빈 pane에서 두 명령은 toast·git 편집기·이력 없음. 저장소 파일 탭을 연 뒤 실제 팔레트에서 행을 골라 실행하면 그 pane의 blame overlay가 켜지고 ROOT 창 파일 이력 패널이 그 파일 경로로 열립니다.
    - helper: `git_project`(임시 저장소 프로젝트 1개를 focused slot에), `text_count`, `step_until_output`, `palette_command_row`(실제 팔레트를 열어 명령 제목을 입력하고 그 행 inspection 반환), `run_palette_row`(그 행이 선택될 때까지 ArrowDown 뒤 Enter).
- `native/taide-native-app/src/command-dispatch.rs` 검사 모듈(59)
    - `키맵_기본값의_모든_id는_실행경로가_있거나_터미널_점프다`: `native/taide-native-ui/src/keymap-defaults.json`을 `include_str!`로 읽어 41개·중복 없음을 단언하고, 각 id가 `accepts(id, true, 기본 context)`이면서 기존 `KEYMAP_ACTIONS`(39개)에 있거나, 터미널 점프 2개(`terminal-jump-to-previous-command`, `terminal-jump-to-next-command`) 중 하나임을 배타적으로 단언합니다. 터미널 점프 2개는 `terminal_surface.rs` 4377-4398(`Decision::Dispatch`/`ResolveChord`의 명령 시작 줄 이동)이 처리합니다.

검사 작성 중 확인한 사실

- `git.toggleBlame`과 `monaco.taide.toggleBlame`, `git.openFileHistory`와 `monaco.taide.openFileHistory`는 팔레트 표시 문구가 같습니다("Git: Toggle Blame", "Git: File History", `keybinding-commands.json`의 `titleDefaultValue`). 퍼지 정렬은 같은 점수에서 안정 정렬(`fuzzy-match.rs` `compare`)이고 카탈로그에서 `monaco.taide.*`가 앞이므로, 편집기가 활성이라 `monaco.taide.*` 행도 활성이면 그 행이 먼저 선택될 수 있습니다(코드 확인, 별도 단언 없음). 둘 다 `Run::Git(GitRun::…)`으로 같은 동작이라 동작 차이는 없고, 검사는 `git.*` 행이 선택될 때까지 ArrowDown 뒤 Enter로 실행합니다(`run_palette_row`). `monaco.taide.*` 3개의 행 판정은 43(묶음 8) 범위입니다.
- 37의 재실행도 실제 팔레트 경로(`run_palette`)로 보냅니다. 태그 대화상자(egui `Modal`)가 열린 채 팔레트를 열어 `has_input_focus`·행 선택·활성을 단언한 뒤 Enter합니다(수정 절 1 참조, 옛 서술 "명령 채널로 보냄"은 정정).
- 37 검사의 첫 작성은 "대화상자 제목 텍스트 1개"를 단언했다가 2개로 실패했습니다. 원인은 앱이 아니라 검사 기대값입니다: `git-graph.rs` `tag_dialog`가 같은 `git.createTag` 문구를 머리글(574)과 확인 버튼(598)에 그립니다. 그래프 머리의 태그 아이콘 버튼도 같은 라벨이라 16 문서 (e)의 "제목 노드 1개" 단언도 성립하지 않습니다. 그래서 패널 상태(target `HEAD`, `opened`)와 재실행 전후의 제목 텍스트 수 비교로 "같은 대화상자 하나"를 단언하도록 고쳤고, 고친 검사만 1회 재실행해 통과했습니다.
- 16 문서 3.6절 82 (e)의 workbench 필터 `경계`는 경계 검사가 아니라 탭 drag 검사 1건(`…고정경계를_지켜_재정렬한다`)을 고릅니다. 경계 검사 8건은 `panic fallback` 필터로 따로 실행했습니다(16 문서에 갱신 줄로 적음).

## 검증

target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`, 모두 `--locked --offline`. UI crate·`taide-model`은 바꾸지 않아 remote-web Wasm check는 하지 않았습니다.

| 명령(요지) | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --lib -- command_registry::tests::cli` | 1 passed |
| UI `cargo test --features native-host,inspection --test workbench -- 경계` | 1 passed(탭 drag 검사, 경계 검사 아님) |
| UI `cargo test --features native-host,inspection --test workbench -- panic fallback` | 8 passed(경계 검사) |
| 앱 `cargo test --lib -- domains::commands::tests command_dispatch::tests agent_cli::tests terminal_agent_tests::실제_app_cli search_panel_tests::실제_app_명령_shift_f search_panel_tests::실제_app_보조_창의_명령_shift_f explorer_views_tests::실제_app은_테마와_로케일 explorer_views_tests::실제_app은_시작_때 error_boundary_tests base_tests::실제_app_git_키와 base_tests::실제_app_보조_창의_git_키 graph_tests::실제_app_팔레트_git git::editor_tests claude_history_tests::실제_app_파일_이력 --test-threads=2` | 45개 중 44 passed, 1 failed(37 검사 기대값, 위 설명) |
| 앱 `cargo test --lib -- domains::commands::tests::실제_app_팔레트_git_revert_head --test-threads=2`(검사 수정 뒤) | 1 passed |
| 앱 `cargo test --lib -- keymap::compatibility --test-threads=2` | 16 passed(터미널 점프 dispatch·chord 포함) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `zen.rs` 543 `unused_mut`, `application-inlay-hints-tests.rs` 235 dead code뿐, 이번 변경에서 나온 경고 없음) |
| 앱 `cargo fmt -- --check` | 차이 없음 |

45개 내역: `domains::commands::tests` 10(새 4 포함), `command_dispatch::tests` 10(새 1 포함), `agent_cli::tests` 6, `terminal_agent_tests` CLI 1, `search_panel_tests` 2, `explorer_views_tests` 3, `error_boundary_tests` 4, `git::base_tests` 2, `git::graph_tests` 1, `git::editor_tests` 5, `git::claude_history_tests` 1.

실행하지 않은 것

- 터미널 점프 2개의 실제 PTY 검사 `tests/terminal-host.rs` `terminal_commands는_실제_pty_marker_gutter와_mod_이동을_연결한다`는 이 묶음 당시 실행하지 않았고, 리뷰 반영 때 실행해 통과했습니다(수정 절 2).
- 앱 전체·UI 전체 검사는 메인 병합 때 실행합니다. 휴지통 검사는 어떤 필터에도 들어가지 않았습니다.

## 남은 범위

- 32~34: 실제 `/usr/local/bin/taide` 설치·해제와 관리자 암호는 허락 P03(자동 검사는 가짜 `agent_cli::Ports`까지).
- 36: 실제 사용자 저장소에서 revert(새 commit)는 허락 P09(자동 검사는 임시 저장소).
- 82: 편집기 영역(메인·보조) 경계와 루트 `errorBoundary.app` 경계는 wave 4(메인, 31-A2 결정 대기), 픽셀 대조는 배치 31.
- 83: 배너 픽셀은 배치 31 실기.
- 87: scrim 값 단언은 묶음 7.

## 수정(commands-ui lane 리뷰 반영, 2026-11-09)

1. commands-ui-37 리뷰 반박. 지적: "열린 대화상자에서 재실행하면 같은 대화상자" 단언이 팔레트 경로가 아니라 `palette_commands` 직접 주입. 실제 코드: `native/taide-native-app/src/application-commands-tests.rs` 1038행의 재실행은 `run_palette`(`application-selection-ranges-tests.rs` 74~114: 팔레트 열기 → `has_input_focus` 단언 → 명령 제목 입력 → 그 행 선택·활성 단언 → Enter)입니다. 태그 대화상자가 열린 상태에서 팔레트가 입력 focus를 얻고 같은 명령 행을 실행하는 것까지 단언합니다. 이번에 재실행해 통과했습니다. 구현 절의 옛 서술(64행)과 16 문서 37 절의 "재실행은 명령 채널로 보냈습니다"는 낡은 문장이라 정정했습니다. 판정 complete 유지.
2. commands-ui-59 근거 보강. 지적: 터미널 점프 2개의 실제 PTY 검사를 실행하지 않았는데 기능표 행 비고에 그 사실이 없음. 조치: `tests/terminal-host.rs` 327행 `terminal_commands는_실제_pty_marker_gutter와_mod_이동을_연결한다`를 실행해 통과(셸은 저장소 fixture 실행 파일 `native-terminal-queue-fixture`, 사용자 셸·외부 앱 아님). 기능표 59 행 비고에 PTY 검사 결과를 더했습니다. 판정 complete 유지.

| 명령(요지, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`) | 결과 |
| --- | --- |
| 앱 `cargo test --quiet --lib -- 실제_app_팔레트_git_revert_head 실제_app_window_reload 실제_app_첫_프레임은 --test-threads=2` | 3 passed |
| 앱 `cargo test --quiet --test terminal-host -- terminal_commands는_실제_pty_marker_gutter와_mod_이동을_연결한다 --test-threads=2` | 1 passed |
