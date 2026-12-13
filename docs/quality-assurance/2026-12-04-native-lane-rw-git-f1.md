# rw-git F1 Git 패널: UI 이동과 원격 명령·branch 배선

작성일 2026-12-04 · lane rw-git(브랜치 `lane/rw-git`) · 대상 ID `remote-web-F1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 F1 행.

## 1. 대상과 커밋

사양 6.1절 F1은 Git 패널(변경 목록·스테이징·커밋·브랜치·stash·push/pull/fetch)을 앱에서 UI crate로 옮기고 `src/remote-domains/git.rs`를 실제 명령에 연결하는 묶음입니다. 이번 실행은 다음 네 개의 이동 커밋과 한 개의 원격 배선 커밋으로 나뉘어 있습니다.

| 커밋 | 내용 |
| --- | --- |
| `c4dc8bda` | `git-scm-model.rs`(456줄)를 UI로 이동. 앱은 `pub use taide_native_ui::git_scm_model::*;` shim과 기존 `#[path]` 테스트만 남김 |
| `f8f03de8` | `git-commit.rs`(255줄)를 UI로 이동. host 전용 부분(`State`·`AiPort`·`Request`)은 `#[cfg(feature = "native-host")]`, 앱은 shim |
| `c5fac81a` | `git-branch.rs`(603줄)를 UI로 이동. UI `BranchView`·`Appearance`·`PaintBranchIcon` trait과 앱 `git_scm::View`/`Icons`/`Deferred` impl로 분리 |
| `d8896cfe` | `git-scm.rs`(2,159줄)를 UI로 이동. `View`·`Panel`·`Panels`·`Appearance`·`TagDialog`·`Collapsed` 표시/상태 계산, `PaintGitIcon`·`GraphPane` trait, 앱 shim |
| `1ec9ad19` | 원격 `remote-domains/git.rs`의 `State`·`apply_intent`·이벤트/응답 처리, `GitSurfaces::branch` 캐시, `RemoteState` 영속화, host 검사 6개 |

## 2. 원본 동작 근거

- 명령 인자: `src/entities/git/git.ipc.ts` 22~88행. `git_stage`/`git_unstage`/`git_discard`는 `{projectId, paths}`, `git_commit`은 `{projectId, message, opts:{amend, stageAll}}`, `git_branch_checkout`은 `{projectId, name}`, `git_branch_create`는 `{projectId, name, checkout}`, `git_checkout_remote_branch`는 `{projectId, remoteRef}`, `git_stash_push`는 `{projectId, message}`, `git_stash_apply`/`git_stash_drop`은 `{projectId, index}`, `git_pull`/`git_push`/`git_fetch`는 `{projectId}`입니다.
- 커밋 게이트: `src/widgets/git-panel/commit-gate.ts` 33~37행 `resolveCommitGate`. 충돌 행이 있으면 `blockedByConflicts`, 스테이징된 행이 없고 언스테이징 행이 있으면 `confirmStageAll`, 그 밖에는 `commit`입니다. `src/widgets/git-panel/git-panel-container.tsx` 146~160행 `handleCommit`은 이 게이트로 `opts.stageAll`을 정하고, 확인이 필요한 경우 `git-panel.tsx` 717행의 stage-all 경고 뒤에 호출합니다.
- 브랜치: `git-panel-container.tsx` 120~142행. 체크아웃은 이름, 원격 체크아웃은 `remoteRef`, 생성은 `checkout: true`를 씁니다.
- stash: `src/widgets/git-panel/stash-list.tsx`와 `git-panel-container.tsx`의 stash mutation. message는 `null`로 보냅니다.
- 이벤트: `src/app/providers/ipc-sync-provider.tsx`가 `git:status-changed`·`git:refs-changed`를 받아 Git 쿼리를 무효화합니다. 이벤트 payload는 `projectId`만 있고 브랜치는 `git_status`·`git_branches` 응답에서 읽습니다.
- 원격 분기: 원본 TS도 원격에서 OS 알림을 보내지 않으므로(사양 1.5절 2번) push/pull 성공 알림을 별도로 만들지 않았습니다.

## 3. 구현

### 3.1 UI crate로 옮긴 표시·상태

- `native/taide-native-ui/src/git-scm-model.rs`: 행 그룹·정렬·선택·collapsed·commit gate 계산. 앱 `git-scm-model.rs`는 re-export shim입니다.
- `native/taide-native-ui/src/git-commit.rs`: commit draft 메모리, AI 요청 상태, 최근 커밋·메시지 정리. `taide-runtime`·`AppServices`를 쓰는 부분은 `native-host` feature 뒤에 있습니다.
- `native/taide-native-ui/src/git-branch.rs`: `BranchView`(project·branches·locale·appearance·tooltips·mounted id), `Appearance`, `PaintBranchIcon`, `Icon`, `Listing`/`Choice`/`listing`/`trigger_width`/`show`를 옮겼습니다. 앱 `git-branch.rs`는 shim이며 `git_scm::View`에는 UI 쪽에서 `BranchView`를 구현하고, `Icons`/`Deferred`에는 `PaintBranchIcon`과 `PaintGitIcon`을 앱 쪽에서 구현합니다.
- `native/taide-native-ui/src/git-scm.rs`: `Appearance`(테마 색), `TagDialog`, `Panel`/`Panels`(슬롯별 collapse·선택·메뉴·discard·stage-all·graph/tag 상태), `Commit`/`Graph`/`View`, header·commit box·change list·stash·graph section layout·dialog를 옮겼습니다. 시각 요소는 UI가 그리고, 앱 전용인 그래프 pane과 commit 상세는 `GraphPane` trait(`tag_dialog`, `show_pane`)으로 분리했습니다.
  - 앱 `git-scm.rs`는 `pub use taide_native_ui::git_scm::*;` shim입니다.
  - 앱 `git-graph.rs`가 `Pane`으로 `GraphPane`을 구현하고, `show_pane`은 `git_commit_detail::show`와 함께 UI `PaintGitIcon`/`Icon`을 씁니다. 이 두 파일은 F2에서 완전히 옮길 때까지 앱에 남습니다.
  - `Panels`의 resize 시각은 wasm에서 안전한 UI `Instant`(`web_time`) 타입으로 바꿨고, 앱 호출부와 테스트는 `taide_native_ui::git_scm::Instant`를 씁니다.
- `native/taide-native-ui/src/surfaces/git.rs`: `GitSurfaces::branch`가 `Option<&str>`에서 `Option<String>`으로 바뀌었습니다. 원격은 캐시에서 문자열을 만들고, 데스크톱은 `AppSurfaces`에서 소유 문자열로 변환합니다. `shell.rs`의 title bar 두 곳만 그에 맞춰 `map(str::to_owned)`를 제거했습니다.

### 3.2 원격 데이터 배선

- `native/taide-remote-web/src/remote-domains/git.rs`의 `State`:
  - `drafts: HashMap<(ProjectId, ShellSlotId), String>` — `SetCommitMessage`가 저장하고 `RequestCommit`·`ResolveStageAll`이 읽습니다.
  - `collapsed: HashMap<(ProjectId, ShellSlotId), Collapsed>` — `ToggleSection`이 UI `Collapsed::toggled`로 갱신합니다.
  - `selected`·`menu` — `Select`·`RowMenu`의 표시 상태만 보관합니다(사이드바 렌더는 후속).
  - `discard` — `RequestDiscard`가 경로를 보관하고 `ResolveDiscard`가 확인된 경우에만 `git_discard`를 보냅니다.
  - `stage_all: HashSet<(ProjectId, ShellSlotId)>` — 스테이징이 없고 언스테이징만 있을 때 `RequestCommit`이 확인 대기로 두고, `ResolveStageAll`이 확인되면 `stageAll: true`로 커밋합니다.
  - `branch`·`status` — `git_status`/`git_branches` 응답과 status 이벤트로 갱신합니다.
  - `pending: HashMap<u32, (Pending, ProjectId)>` — `git_status`/`git_branches` 응답 seq를 종류와 프로젝트에 매핑합니다.
- `apply_intent` 연결:
  - `Init` → `git_init`(+status·branches 재조회), `Stage`/`Unstage` → `git_stage`/`git_unstage`, `RequestDiscard`/`ResolveDiscard` → `git_discard`, `CheckoutBranch` → `git_branch_checkout`, `CheckoutRemoteBranch` → `git_checkout_remote_branch`, `CreateBranch` → `git_branch_create`(`checkout: true`), `Sync` → `git_pull`, `StashPush`/`StashApply`/`StashDrop` → `git_stash_push`/`git_stash_apply`/`git_stash_drop`, `RequestCommit`/`ResolveStageAll` → `git_commit`.
  - `Shown`은 `git_status`·`git_branches`를 요청합니다. `ShowView`·`ShowAuxiliaryView`는 collapse 상태만 초기화하고, `OpenFile`/`OpenChanges`는 F2(편집기·diff)로 남깁니다.
  - `GenerateCommitMessage`·diff·graph·history·tag·conflict·blame·hunk 관련 intent는 F2로 남기고 no-op입니다.
- 이벤트와 응답:
  - `State::event`는 `git:status-changed`면 `git_status`, `git:refs-changed`면 `git_branches`를 다시 보냅니다.
  - `State::response`는 `git_status` 응답의 `branch`를 캐시하고 `GitStatus`를 저장하며, `git_branches` 응답에서는 `is_head` 브랜치를 캐시합니다.
  - `RemoteSurfaces`가 `RemoteState`를 소유하지 않고 `&mut RemoteState`를 빌리도록 바꿨습니다. `web-entry.rs`의 `Contents`가 `RemoteState`를 영속 보관하고, `CanvasContents::consume`이 `Delivery::Event`/`Delivery::Response`를 `State::event`/`State::response`로 넘깁니다. 그래서 프레임이 바뀌어도 draft·collapse·branch 캐시가 유지됩니다.
  - `GitSurfaces::branch`는 `RemoteSurfaces.state.git.branch(project)`를 돌려줍니다.
- 검사(`remote-surfaces-tests.rs`, host): Stage/Unstage 인자, draft→`git_commit`, 스테이징 없는 커밋의 stage-all 확인, checkout/create/stash/pull 인자, status 이벤트→`git_status`→branch 갱신, refs 이벤트→`git_branches`→head 브랜치 갱신, `RemoteSurfaces::branch` 반환을 확인합니다.

## 4. 검사

실행한 명령과 결과입니다. 모두 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-git` target-dir을 썼습니다.

| 검사 | 명령 | 결과 |
| --- | --- | --- |
| UI 전체 | `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib --locked --offline -- --test-threads=2` | 389 passed, 0 failed, exit 0 |
| 앱 Git 필터 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --features inspection --lib --locked --offline -- git --test-threads=2` | 144 passed, 0 failed(1365 filtered), exit 0 |
| remote host | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline` | 63 passed, 0 failed(기존 57 + 신규 6), exit 0 |
| remote wasm 진입점 | `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline` | exit 0 |
| browser-probe | `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline` | exit 0 |
| fmt | remote-web·UI·앱 각각 `cargo fmt --manifest-path <Cargo.toml> -- --check` | 모두 exit 0 |

UI 389와 앱 Git 144는 이동 전 기준 수와 같습니다. remote host 63은 B1의 57에 이번 6개를 더한 수입니다.

## 5. 원본과 다르게 둔 점

- **패널 사이드바 표시가 아직 없습니다.** `git-scm` 표시 코드는 UI에 있지만 `NativeShell`/`SymbolSidebar`가 Git view를 마운트하지 않아 사용자가 브라우저에서 변경 목록·커밋 상자를 조작할 경로가 없습니다. 이번 `apply_intent`·`GitSurfaces::branch`는 그 표시가 붙을 때 바로 쓰이는 배선이며, 사이드바 마운트는 symbol sidebar 이동(E 후속)입니다. 따라서 현재 `ShowView`·`ToggleSection`·`Select`·`RowMenu`는 로컬 상태만 바꾸고 화면은 그리지 않습니다.
- `GitSurfaces::branch`가 `String`을 반환하도록 UI API를 바꿨습니다. 데스크톱은 매 프레임 문자열을 복사합니다. 원격의 `RemoteState`가 `RemoteSurfaces` 밖에 있어 참조 반환을 유지할 수 없어서 택한 차이입니다.
- 커밋 성공 뒤 draft를 비우지 않습니다. 원본은 `commit` 성공 콜백에서 `applyCommitMessage('')`를 호출하지만, 원격 `apply_intent`는 invoke 응답 성공을 커밋 종류별로 추적하지 않습니다. 응답/이벤트 기반 정리는 F1 후속으로 남깁니다.
- `Sync`는 `git_pull`만 보냅니다. 원본 데스크톱은 pull 성공 뒤 push를 이어서 보내지만, 원격에는 그 응답을 기다리는 경로가 없습니다. push·fetch는 `git::Intent`에도 없어 트리거가 생기는 F2(그래프 메뉴)에서 붙입니다.
- `Select`의 anchor, `RowMenu`의 메뉴 표시, stage-all/discard 확인 대화상자는 상태만 두고 그리지 않습니다(사이드바 후속).
- `git_branch_delete`·`git_stash_list`·`git_remotes`·`git_current_user`·`git_ahead_behind` 등 F1 완료 조건 밖 명령은 아직 부르지 않습니다.

## 6. 남은 것

- **E 후속(symbol sidebar)**: Git 패널을 symbol sidebar의 Git view로 마운트하고 UI `git_scm::show`에 `git_scm::View`를 넘깁니다. 그래야 사용자 조작 경로가 생깁니다.
- **F2**: diff(`OpenFile`·`OpenChanges`), graph(`SelectCommit`·`GraphMenu`·`ResizeGraph`), history(`OpenFileHistory`·`Revert`·`RevertHead`), tag(`RequestCreateTag`·`CreateTagOnHead`·`CreateTag`·`DeleteTag`), conflict(`ResolveConflict`·`CloseConflictCompare`·`EditorLanePress`·`ToggleBlame`), hunk staging(`StageHunk`·`ResolveHunkDiscard`·`StageSelection`), commit detail(`OpenCommitFile`), Claude diff, `GenerateCommitMessage`(AI 커밋 메시지), push/fetch 트리거.
- 커밋 성공 뒤 draft 비우기, status/refs 이벤트의 재조회 중복 제거, 재연결 뒤 Git 재조회.
- 브라우저 실기: 실제 원격 페이지에서 Git 제목줄 브랜치가 status/refs 이벤트 뒤 갱신되는지, 스테이징·커밋·브랜치·stash·pull이 서버에 도달하는지. 자동 검사는 host의 명령 표와 상태 전이까지입니다.

## 7. 테스트 부채·위험

- `RemoteSurfaces`가 매 프레임 새로 만들어지므로 상태를 `Contents`에 두었습니다. 다른 영역(shell·editor 등)의 `State`는 여전히 프레임마다 초기화되며, 그 영역이 상태를 가져야 할 때 같은 방식으로 옮겨야 합니다.
- `status` 캐시가 비어 있으면 `RequestCommit`은 `commit` 게이트로 판단해 `stageAll: false`로 보냅니다. 사이드바가 붙기 전에는 `Shown`이 실행되지 않아 이 경로가 실제로는 쓰이지 않습니다.
- `git_status`/`git_branches` 응답이 오류거나 순서가 바뀌면 pending 항목이 남을 수 있습니다. seq는 응답마다 한 번 제거하지만 실패 응답도 제거 대상입니다(오류 표면은 `notify_error`에 맡김).
    - 갱신(2026-12-13, base-protocol-11·git-2): 위 괄호는 코드와 달랐습니다. `notify_error`는 invoke가 동기로 실패할 때만 불렸고, 서버 오류 응답은 `apply_response`가 버렸습니다. 지금은 Git mutation의 서버 거부를 `remote_surfaces::RemoteRequests`가 원본 처리 표로 분류해 오류 toast로 올리고(`git_init`은 원본처럼 `git.initFailed`), `git_status` 거부는 `State::status_error`에 남깁니다. 검사: `remote_surfaces_tests::git_mutation의_서버_거부는_원본처럼_오류_toast로_올라온다`, `remote_surfaces_tests::비저장소_git_status_거부는_status_오류로_남는다`. 원격 SCM 뷰가 그 오류를 "저장소 아님" 화면으로 그리는 연결은 rw-fix-git 몫입니다.
- 실제 원격 브라우저에서의 Git 조작은 이번 자동 검사 범위 밖입니다.
