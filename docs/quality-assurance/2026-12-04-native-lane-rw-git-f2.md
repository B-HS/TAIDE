# rw-git F2 Git 그래프·기록·diff: UI 이동과 원격 배선

작성일 2026-12-04 · lane rw-git(브랜치 `lane/rw-git`) · 대상 ID `remote-web-F2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 F2 행.

## 1. 대상과 커밋

사양 6.1절 F2는 diff·그래프·기록·충돌·blame과 나머지 Git 명령을 데스크톱과 같은 UI로 옮기고 원격에 연결하는 묶음입니다. 이번 실행은 그래프·기록·diff 표시 이동(F2A)과 원격 명령·상태 배선(F2B)까지입니다.

| 커밋 | 내용 |
| --- | --- |
| `441a145c` | F2A. 앱 `git-graph.rs`(610줄)·`git-history.rs`(342줄)·`git-diff.rs`(193줄)·`git-commit-detail.rs`(283줄)를 `taide-native-ui`로 이동. 앱은 re-export shim, `git-diff`는 `SyntaxTokens`만 남김. `editor-code-actions`의 `colors(theme)`를 UI로 옮기고 앱은 re-export. UI `git-scm`의 `GraphPane` trait을 제거하고 UI `git_graph`를 직접 호출 |
| 이번 작업(F2B, 미커밋) | `native/taide-remote-web/src/remote-domains/git.rs`에 그래프·기록·diff·hunk·revert·tag 상태와 intent 배선, `remote-surfaces-tests.rs`에 host 검사 7개 추가 |

## 2. 원본 동작 근거

- 그래프: `src/widgets/git-panel/commit-graph.tsx`가 `git_log`(skip 0, take `LOG_PAGE_SIZE` = 100)를 읽고 커밋 행·ref 배지·태그 메뉴를 그립니다. 선택한 커밋의 파일 목록은 `git_commit_files`(`commit-detail-panel.tsx`)입니다.
- 기록: `src/widgets/git-panel`의 파일 이력 패널이 `git_file_log`(projectId, path, skip 0, take 100)를 읽고, 선택한 커밋의 diff는 `git_show_file` 두 번(원본·수정)으로 만듭니다(`git.query.ts` 351~357행).
- diff: `src/widgets/diff-pane/diff-pane.tsx` 39행이 `git_diff_file`에 `mode: staged ? 'indexVsHead' : 'workdirVsIndex'`와 `beforePath`를 넘깁니다. staged diff 텍스트는 `git_diff_staged_text`입니다. hunk 스테이징은 `git_stage_hunk`/`git_unstage_hunk`(path, hunkStart, hunkEnd)이고, 줄 단위는 `git_stage_lines`/`git_unstage_lines`(path, lineStart, lineEnd)입니다.
- 되돌리기·태그: `git_revert_commit`(rev), `git_undo_last_commit`, `git_tags`, `git_tag_create`(name, target, opts `{annotated: true, message}`), `git_tag_delete`(name). 태그 생성은 `commit-graph.tsx` 105~115행이 대상 커밋과 메시지를 그대로 보냅니다.
- 이벤트: `git:status-changed`·`git:refs-changed`는 계속 `git_status`/`git_branches` 재조회로 처리합니다(F1).

## 3. 구현

### 3.1 F2A: UI crate로 옮긴 표시

- `native/taide-native-ui/src/git-graph.rs`: 커밋 그래프 행·레인·ref 배지·태그 메뉴·태그 생성 대화상자, `relative_time`/`short_hash`. 앱 `git-graph.rs`는 `pub use` shim입니다.
- `native/taide-native-ui/src/git-commit-detail.rs`: 선택 커밋의 요약·해시·변경 파일 목록. 앱 shim.
- `native/taide-native-ui/src/git-history.rs`: 파일 이력 패널(`Panel`/`Panels`/`View`/`header`/`list`/`Appearance`). 앱 shim. `Panel::diff_key`는 UI가 app `git_cache::Key`를 알지 않도록 제거하고, 앱 `domains/git.rs`가 `panel.selected`·`panel.path`로 `Key::CommitDiff`를 만듭니다.
- `native/taide-native-ui/src/git-diff.rs`: `Appearance`(테마 색), `is_stageable`, `take_side_by_side_toggle`, `Tabs`, `release_hidden`, `window`. `SyntaxTokens`(앱 `EditorSyntax` 래퍼)는 앱 shim에 남습니다.
- `native/taide-native-ui/src/editor-code-actions.rs`: `colors(theme)`를 UI로 옮기고 앱 `editor-code-actions-controller.rs`는 re-export합니다. `git-diff`가 host 전용 `diff_view`·`editor_code_actions`를 쓰므로 `git_diff` 모듈은 `native-host` feature로 게이트합니다.
- `native/taide-native-ui/src/git-scm.rs`: `GraphPane` trait·`graph_pane` 필드를 제거하고 `crate::git_graph::tag_dialog`/`show_pane`을 직접 호출합니다. 앱 도메인·테스트의 `graph_pane` 초기화도 제거했습니다.

### 3.2 F2B: 원격 상태·명령

`native/taide-remote-web/src/remote-domains/git.rs`의 `State`에 추가한 것:

- `log: HashMap<ProjectId, Vec<LogEntry>>`, `file_logs: HashMap<(ProjectId, String), Vec<LogEntry>>`, `commit_files: HashMap<(ProjectId, String), Vec<CommitFile>>`, `tags: HashMap<ProjectId, Vec<TagInfo>>`.
- `diff_sides: HashMap<TabId, DiffSides>`, `diff_parts: HashMap<TabId, (Option<String>, Option<String>)>`, `diff_staged_text: HashMap<TabId, String>`, `diff_side_by_side: HashMap<TabId, bool>`.
- `selected_commit: HashMap<(ProjectId, ShellSlotId), Option<String>>`, `graph_menu: HashMap<(ProjectId, ShellSlotId), String>`, `graph_height: HashMap<(ProjectId, ShellSlotId), Option<f32>>`, `tag_target: HashMap<(ProjectId, ShellSlotId), String>`.
- `pending`를 `Pending::Log`·`FileLog(path)`·`CommitFiles(rev)`·`Tags`·`DiffFile(tab)`·`DiffStagedText(tab)`·`ShowOriginal(tab)`·`ShowModified(tab)`로 확장했습니다.

연결한 intent:

- `Shown`/`Init`은 기존 status·branches에 더해 `git_log`(skip 0, take 100)·`git_tags`를 읽습니다.
- `SelectCommit`은 선택을 저장하고 커밋이 있으면 `git_commit_files`를 읽습니다. `GraphMenu`는 메뉴 대상을 저장하고 `git_tags`를 읽습니다. `ResizeGraph`는 높이를 저장합니다.
- `OpenFileHistory`는 `git_file_log`를 읽고 경로별로 저장합니다.
- `DiffShown`은 탭 상태를 만들고, `rev`가 있으면 `git_show_file` 두 번(원본은 `parent_rev`/`before_path`, 수정은 `rev`/`path`)으로 `DiffSides`를 조립합니다. 일반 diff는 `git_diff_file`(mode `indexVsHead`/`workdirVsIndex`, `beforePath`)을 읽고, staged면 `git_diff_staged_text`도 읽습니다. `compare_with`(파일 대 파일)는 서버 Git 읽기가 없어 저장만 합니다.
- `ToggleDiffSideBySide`는 탭별 bool을 뒤집습니다.
- `StageHunk`는 `staged`에 따라 `git_stage_hunk`/`git_unstage_hunk`에 `{projectId, path, hunkStart, hunkEnd}`를 보냅니다.
- `Revert`→`git_revert_commit`, `RevertHead`→`git_undo_last_commit`, `CreateTag`→`git_tag_create`(target은 `RequestCreateTag`/`CreateTagOnHead`가 저장, opts `{annotated: true, message}`), `DeleteTag`→`git_tag_delete`.
- 응답은 seq별 `Pending`으로 `git_log`/`git_file_log`/`git_commit_files`/`git_tags`/`git_diff_file`/`git_diff_staged_text`/`git_show_file` 결과를 캐시에 채웁니다. `git_show_file` 두 응답이 모두 오면 `DiffSides`로 합칩니다.

## 4. 검사

실행한 명령과 결과입니다. 모두 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-git` target-dir을 썼습니다.

| 검사 | 명령 | 결과 |
| --- | --- | --- |
| UI 전체 | `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib --locked --offline -- --test-threads=2` | 400 passed, 0 failed, exit 0 |
| 앱 Git 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --features inspection --lib --locked --offline -- git --test-threads=2` | 133 passed, 0 failed(1365 filtered), exit 0 |
| remote host | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline` | 70 passed, 0 failed(기존 63 + 신규 7), exit 0 |
| remote wasm 진입점 | `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline` | exit 0 |
| browser-probe | `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline` | exit 0 |
| fmt | remote-web·UI·앱 각각 `cargo fmt --manifest-path <Cargo.toml> -- --check` | 모두 exit 0 |

UI 400은 F1의 389에 F2A가 옮긴 그래프·기록·diff·commit detail 검사 11개가 더해진 수이고, 앱 Git 133은 그 검사들이 앱에서 빠진 수입니다. remote host 70은 F1의 63에 F2B 신규 7개를 더한 수입니다.

## 5. 원본과 다르게 둔 점

- **Git 패널 사이드바는 아직 마운트하지 않았습니다.** 그래프·기록·diff도 symbol sidebar/패널 표시(E3 후속)가 붙기 전에는 화면에 나오지 않습니다. 이번 범위는 domain 상태·명령과 UI 위젯 컴파일까지입니다.
- `StageSelection`은 `(pane, tab)`만 받아 줄 범위를 알 수 없어 no-op입니다. 편집기 선택 상태가 원격 편집기에 연결되는 D1 이후에 `git_stage_lines`로 배선해야 합니다.
- `ResolveConflict`·`EditorLanePress`·`ResolveHunkDiscard`·`ToggleBlame`은 편집기 문서/선택 상태가 필요해 no-op입니다. conflict sides(`git_conflict_sides`)와 blame(`git_blame_range`)의 서버 명령은 허용 목록에 있지만 원격 편집기 연결 뒤에 붙입니다.
- `ClaudeDiffShown`·`ResolveClaudeDiff`·`RevertClaudeDiff`·`OpenCommitFile`·`OpenTabChanges`·`GenerateCommitMessage`(AI 커밋 메시지)는 F2 잔여입니다.
- `compare_with` diff(파일 대 파일)는 `git_diff_file`이 아니라 두 파일 읽기(`file_read_raw`/`file_read`)가 필요해 이번에는 상태만 저장합니다.
- `git_show_file`로 조립한 `DiffSides.language_id`는 빈 문자열입니다(언어 판별은 diff 표시가 붙을 때 경로에서 채웁니다).
- `diff_staged_text`는 저장만 하고 AI 커밋 메시지에 아직 쓰지 않습니다.

## 6. 남은 F2 항목

- 태그 대화상자·그래프 메뉴의 화면 표시(E3/symbol sidebar 후속), `git_tags` 캐시의 그래프 ref 배지 연결.
- conflict 해결(`git_conflict_sides`·`git_resolve_conflict`), blame(`git_blame_range`·`git_current_user`), hunk discard(`git_discard_hunk`), 줄 단위 스테이징(`git_stage_lines`/`git_unstage_lines`), `StageSelection`.
- Claude diff 3종, 커밋 상세의 파일 diff·탭 열기(`OpenCommitFile`), AI 커밋 메시지.
- push·fetch 트리거(현재 `Sync`는 pull만), 재연결 뒤 log/diff 재조회, 커밋 성공 뒤 draft 비우기(F1에서 이월).
- 브라우저 실기: 실제 원격 페이지에서 그래프·diff·기록이 그려지고 조작되는지.

## 7. 테스트 부채·위험

- 원격 `State`는 `log`·`diff` 캐시를 메모리에만 두고 상한·만료가 없습니다. 프로젝트를 닫거나 재연결해도 남습니다.
- `git_show_file` 두 응답을 탭 단위로 합치므로 한쪽이 실패하면 `diff_parts`에 반쪽만 남습니다. 표시가 붙을 때 실패 표면을 정해야 합니다.
- `git_log`·`git_tags`를 `Shown`마다 다시 읽어 이벤트·재표시가 겹치면 중복 요청이 생깁니다.
- `diff_side_by_side`·`selected_commit`·`graph_height`는 표시가 없어 자동 검사는 상태 전이까지만 확인합니다.
- 원격 편집기 선택·문서 상태가 없어 StageSelection·conflict·blame은 컴파일만 확인했습니다.
