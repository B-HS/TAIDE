# native lane misc-decisions — trash-port 묶음(explorer-search-16, preview-5)

> 작성일: 2026-11-30 · lane misc-decisions(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc-decisions`, 브랜치 `lane/misc-decisions`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`)
> 근거: 메인 채택 결정 (1) "휴지통 이동을 주입 포트로 분리(확장 설계): 기본 구현은 지금과 같은 시스템 휴지통, 검사는 임시 디렉터리로 옮기는 가짜 포트", `docs/handoff/native-completion/00-README.md` 1절 2번, `12-remaining-explorer-search.md` 3.5절, `11-remaining-editor-preview.md` 3.13절, `30-pending-permissions.md` P10·9절 "휴지통 검사의 장기 처리"(이 결정으로 닫힘), `04-rules-and-conventions.md` 2절 휴지통 행.
> 시작 시 `git status`는 깨끗했습니다(앞 묶음의 미커밋 변경 없음).

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| explorer-search-16 | partial | complete | 휴지통 이동을 `taide_infra::trash::Trash` 포트로 분리하고, 실제 App에서 행 메뉴 삭제 → 확인 대화상자 → 확정 → 가짜 포트로 이동 → 부모 갱신으로 행이 사라짐을 `[A]`로 확인했습니다. 통합 `tests/explorer-delete.rs` 4건도 가짜 포트로 바꾼 뒤 실행했습니다. 실제 macOS 휴지통 이동 성공은 OS 동작이라 complete 정의에서 빠지며 실기 항목으로 남깁니다 |
| preview-5 | partial | complete | 마지막 잔여였던 앱 안 삭제 `[A]`: 같은 이미지를 연 두 pane의 탭이 모두 닫히고 이미지 texture·읽기 실패 상태가 해제되며 다른 이미지 탭은 남고 그려짐을 가짜 포트로 확인했습니다. 코드 결함 없음 |

## 2. 원본 동작 근거

- 삭제 확인: `src/features/explorer/entry-delete-dialog.tsx`(AlertDialog, 제목 `explorer.deleteConfirmTitle`, 설명 `explorer.deleteConfirmDescription`, 파괴 버튼 `explorer.delete`, 취소 `common.cancel`). 실행 `src/widgets/explorer/use-explorer-entry-crud.ts` 180-190 `confirmDelete`: `deleteEntryAsync(path)` 뒤 `refreshTreeDir({ projectId, dir: parentDir })`, 실패는 `notifyError`.
- 백엔드: Tauri `file_delete`(`src-tauri/src/domain/file/commands.rs` 51-52) → `taide_runtime::file_actions::file_delete` → `taide_file::service::delete_entry`(macOS `trash` 5.2.6 `DeleteMethod::NsFileManager`, 그 밖은 `trash::delete`). Git 미추적 discard는 `taide_git::service::discard`의 같은 휴지통 호출이었습니다.
- 앱 안 삭제의 미리보기: `src/entities/layout/tab-path-change.ts` `releaseClosedFileTabPath` 145-165(경로가 다른 탭에 없으면 open-with override·모델·`FILE.CONTENT`·`FILE.RAW` 제거), `followDeletedPathInTabs` 332줄 이후(삭제 경로 아래 파일 탭을 모든 pane에서 닫음). 외부 삭제와 달리 읽기 실패 화면이 남지 않습니다.

## 3. 구현

### 3.1 포트(메인 채택 결정 1)

| 위치 | 내용 |
| --- | --- |
| `crates/taide-infra/src/trash.rs`(새 파일, `lib.rs`에 `pub mod trash`) | `pub trait Trash: Send + Sync { fn move_to_trash(&self, paths: &[PathBuf]) -> AppResult<()>; }`. 가짜 포트 `DirectoryTrash::new(dir)`: 항목마다 `dir/<이동 순번>/<이름>`으로 `rename`(symlink는 링크 자체를 옮김, 없는 경로는 자리를 만들기 전에 오류), `moved()`가 이동 순서대로 보관 경로를 돌려줍니다. 순번 자리는 `create_dir`로 원자적으로 잡아 같은 이름·동시 이동이 서로 덮어쓰지 않습니다 |
| `crates/taide-file/src/service.rs` | 옛 `delete_entry` 두 cfg 본문을 `SystemTrash`(`impl Trash`)로 옮겼습니다. macOS는 그대로 `TrashContext` + `NsFileManager` + `delete_all`, 그 밖은 `trash::delete_all`(옛 `trash::delete(path)`는 crate 안에서 `delete_all(&[path])`라 같은 호출). 오류는 같은 `error.file.trashFailed` + `detail`. `delete_entry(trash: &dyn Trash, path)`는 포트에 한 항목을 넘깁니다 |
| `crates/taide-git/src/service.rs` | 중복이던 `trash_untracked_files` 두 cfg 구현을 지우고 `discard(repo_path, paths, trash: &dyn Trash)`가 미추적 행의 절대 경로를 포트로 넘깁니다(추적 행 checkout은 그대로) |
| `crates/taide-runtime/src/state.rs` | `AppStateInner.trash: Arc<dyn Trash>`. `AppState::new(paths)`는 `with_trash(paths, Arc::new(SystemTrash))`, 새 `AppState::with_trash(paths, trash)`가 검사용 주입 진입점입니다 |
| `crates/taide-runtime/src/file_actions.rs` `file_delete`, `git_actions.rs` `git_discard` | `state.trash`를 넘깁니다(discard는 worker closure로 `Arc` 복제) |
| `native/taide-native-app/src/explorer_delete.rs`, `workspace_delete.rs` | `work_services.state.trash`를 넘깁니다 |

원본과 다르게 둔 점(근거): 제품 동작은 원본과 같습니다. `DirectoryTrash`는 검사용 구현이라 실패 오류가 `error.file.trashFailed` 대신 io 오류 그대로이고, 보관 위치가 `dir/<순번>/<이름>`입니다. 시스템 휴지통 대신 쓰는 포트라 원본에 대응 동작이 없습니다(메인 채택 결정 1의 "임시 디렉터리로 옮기는 가짜 포트"). 공용 crate에 둔 이유: `taide-git`·`taide-file`·`src-tauri`·native 앱 검사가 함께 쓰는데 native 앱은 `taide-infra/test-support` feature를 켜지 않고 Cargo.toml을 바꿀 수 없어 `cfg(feature)` 뒤에 둘 수 없습니다.

호출 경로 전수(`rg -n "delete_entry\b|service::discard\(" crates native src-tauri`): 탐색기 삭제(`explorer_delete::apply`), LSP workspace edit 삭제(`workspace_delete::apply`), 원격 `file_delete`(native `remote-files.rs` 88 → runtime `file_delete`), 원격·SCM `git_discard`(native `remote-git.rs` 162, `domains/git.rs` 649 → runtime `git_discard`), Tauri 명령 `file_delete`·`git_discard`(`src-tauri/src/domain/{file,git}/commands.rs`, `remote_gateway.rs` 466·663 → runtime). 모두 `AppState`를 거치므로 `AppState::new`를 쓰는 제품 진입점(`native/taide-native-app/src/bootstrap.rs` 82, `src-tauri/src/lib.rs` 915)은 지금과 같은 시스템 휴지통을 씁니다. 원본 Tauri 앱 동작은 바뀌지 않습니다.

### 3.2 휴지통을 쓰던 검사 7개 → 가짜 포트

| 검사 | 바꾼 것 | 더한 단언 |
| --- | --- | --- |
| `remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다`(`src/remote-files-tests.rs`) | Fixture가 `AppState::with_trash(.., DirectoryTrash(<임시>/trash))` | 보관 1건, 이름 `moved.synremote`, 내용 그대로 |
| `실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다`(`tests/explorer-delete.rs`) | 같은 방식 | 보관 1건 `delete-synthetic.txt` 내용 `disk`, root·밖 경로 거절 뒤에도 1건 |
| `실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다`(`tests/lsp-workspace-worker.rs`) | 같은 방식 | 거절 단계까지 0건, workspace edit 삭제 뒤 1건이고 내용은 저장한 본문 |
| `untracked_파일_discard는_휴지통으로_이동해_워킹트리에서_사라진다`, `tracked와_untracked를_함께_discard해도_각각_처리된다`, `미추적_디렉토리_행은_절대경로로_discard해도_워킹트리에서_사라진다`(`crates/taide-git/src/service.rs`) | `TestRepo::trash()` = `.git/taide-test-trash`의 `DirectoryTrash`(작업 트리 밖이라 status에 안 나오고 저장소와 함께 지워짐) | 각각 보관 1건과 원래 내용(디렉터리는 안의 `a.txt`). 추적만 discard하는 `discard는_워킹트리_변경을_되돌린다`는 보관 0건 |
| `링크_개명과_삭제는_원본을_보존한다`(`src-tauri/tests/user-bug-regressions.rs`) | 별도 임시 디렉터리의 `DirectoryTrash` | 보관 1건이 symlink 자체 |

추가: `crates/taide-file`의 `존재하지_않는_경로를_삭제하면_오류를_반환한다`도 시스템 휴지통 API를 부르던 검사라 가짜 포트로 바꿨습니다(이동은 없었지만 "어떤 검사도 시스템 휴지통을 부르지 않음"을 지키려는 것). 그래서 지금 저장소의 자동 검사 중 `SystemTrash`를 실행하는 것은 없습니다. 실기 확인 대상은 `SystemTrash` 한 곳입니다.

앱 lib 실제 App 검사의 공용 상태 `isolated_state`(`src/application-project-rail-tests.rs`)는 이제 `data/synthetic-trash`의 `DirectoryTrash`로 상태를 만듭니다. 그래서 이 도우미를 쓰는 실제 App 검사는 앞으로 삭제 경로를 타도 사용자 휴지통에 닿지 않습니다. `isolated_trash(state)`가 같은 보관 위치를 돌려줍니다.

### 3.3 `[A]` 검사

- explorer-search-16 `실제_app_행_메뉴_삭제는_확인한_뒤에만_항목을_휴지통으로_옮기고_부모를_다시_읽는다`(`src/application-explorer-search-tests.rs`): 사이드바 행 우클릭 → `explorer.delete` 메뉴 → 대화상자(제목 `explorer.deleteConfirmTitle{name}`, 첫 focus 취소)가 크기 측정 단계를 지난 뒤 파일·보관 0건 확인 → 파괴 버튼 클릭 → `deleting_entry` 해제, 파일 없음, 대화상자 닫힘, 트리에서 행 사라짐·형제 행 유지, 보관 1건(이름·내용), 형제 파일 내용 유지, 오류 toast 없음.
- preview-5 `실제_app_앱_안_삭제는_모든_뷰의_미리보기_탭을_닫고_캐시를_놓으며_다른_이미지는_남긴다`(`src/application-preview-tests.rs`): 왼쪽 pane [pixels.png, kept.png], 오른쪽 pane [pixels.png]에서 두 뷰가 같은 texture를 그린 뒤 `queue_explorer_search_delete`(탐색기 `Action::RequestDelete`가 `FrameOutput.delete_entries`로 넘기는 같은 진입점) → 대화상자 확정 → 남은 파일 탭이 kept.png 하나, pixels.png texture·읽기 실패 상태 없음, kept.png texture가 그려짐, `preview.notSupported` 화면 0, 보관 1건이 원래 PNG 바이트.
- 실제 앱 경로: `main.rs` → `NativeApplication` → 탐색기 행 메뉴(`explorer.rs` `Action::RequestDelete`) → `queue_explorer_search_delete` → `show_explorer_search_delete_dialog` → `LspBridge::delete_entry` → `explorer_delete::apply` → `taide_file::service::delete_entry(state.trash)` → `Reply::ExplorerDeleted`(`domains/editor.rs` 3461 commit + `apply_layouts`) → `ExplorerDeleteFinished` → `RefreshTree{origin: Delete}` → `reconcile_previews`. 두 검사가 이 경로를 그대로 실행하고 제품 진입점은 `AppState::new`(시스템 휴지통)만 다릅니다.

### 3.4 검사 fixture를 제품 조건에 맞춘 것(범위 밖 최소 수정)

첫 실행에서 두 `[A]`가 "explorer deletion is outside the selected project entries" toast로 실패했습니다. `explorer_delete::scoped_path`는 `resolve_entry_owning_project`의 정규화 경로가 `root_guard::project_root`(저장된 root 문자열 그대로)로 시작하는지 봅니다. 제품은 프로젝트를 열 때 root를 정규화해 저장하므로(`crates/taide-project/src/service.rs` 416) 문제가 없지만, 검사 fixture는 `/var/folders/...`(macOS에서 `/private/var/...`의 symlink)를 그대로 root로 넣었습니다. 제품 코드는 바꾸지 않고 fixture를 제품과 같게 했습니다.

- explorer 검사: `search_panel_tests::project_state`로 상태를 만든 뒤 root를 정규화해 `projects`·`session`에 넣고 launch합니다.
- preview 검사 파일의 `open()`: 임시 디렉터리를 정규화한 경로 아래에 만듭니다. 이 파일의 기존 검사도 모두 같은 디렉터리에서 경로를 만들므로 함께 실행해 통과를 확인했습니다(4절).

관찰(결함 보고 아님): 저장된 root가 정규화되지 않은 상태라면(제품 경로에서는 생기지 않음) 탐색기 삭제가 항상 거절됩니다. 원본 Tauri `file_delete`는 `resolve_entry_owning_project`만 보고 root 문자열 비교가 없습니다.

## 4. 검증(실제 실행)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`, 앱 lib는 `--test-threads=2`입니다. 휴지통 검사 7개와 `tests/explorer-delete.rs`는 가짜 포트로 바꾼 뒤에만 실행했습니다. 실행 전에 `rg -n "delete_entry\(|service::discard\(|\"file_delete\"|git_discard|AppState::new" crates native/taide-native-app src-tauri`로 삭제를 끝까지 수행하는 검사가 모두 `with_trash`·`DirectoryTrash`를 쓰는지 확인했습니다. 남은 `AppState::new` 검사는 삭제 경로를 타지 않거나 root 경계에서 거절됩니다(`src-tauri/tests/file_actions_runtime.rs` 80, `src/remote-files-tests.rs` 329의 밖 경로 `file_delete`).

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path <lane>/Cargo.toml -p taide-infra -p taide-file -p taide-git -p taide-runtime --all-targets` | 통과. 새 경고 1건: `unused dependency 'trash'`(`crates/taide-git/Cargo.toml` 14, 6절) |
| `cargo check --quiet --manifest-path <lane>/Cargo.toml -p taide --all-targets` | 통과(출력 없음). 원본 Tauri 앱과 그 검사 컴파일 |
| `cargo check --quiet --manifest-path <lane>/native/taide-native-app/Cargo.toml --all-targets` | 통과. 경고는 기존 것(vendor deprecated, `is_applying`, `zen.rs` mut, `fixture_with_emmet_peek`)뿐 |
| `cargo fmt --manifest-path <lane>/Cargo.toml -p taide-infra -p taide-file -p taide-git -p taide-runtime -p taide -- --check` | 첫 실행 `trash.rs` 2곳 차이 → 고친 뒤 통과 |
| `cargo fmt --manifest-path <lane>/native/taide-native-app/Cargo.toml -- --check` | 새 검사 3곳 차이 → 고친 뒤 통과(다른 파일 차이 없음) |
| `cargo test -p taide-infra --lib -- trash::` | 3 통과(같은 이름 보관, 없는 경로 오류·자리 미생성, symlink 자체 이동) |
| `cargo test -p taide-file` | 63 통과(가짜 포트로 바꾼 없는 경로 검사, 새 `삭제는_주입한_휴지통으로_항목을_옮긴다` 포함) |
| `cargo test -p taide-git --lib -- discard` | 8 통과(휴지통 검사 3개 포함) |
| `cargo test -p taide --test user-bug-regressions` | 8 통과(`링크_개명과_삭제는_원본을_보존한다` 포함) |
| `cargo test -p taide --test git_actions_runtime --test platform_event_sink --test file_actions_runtime` | 4·6·29 통과(runtime `git_actions.rs` 원문 검사가 `run_git_worker(tasks, &operation,` 형태 유지를 확인) |
| `cargo test -p taide-runtime --lib -- file_actions git_actions state` | 37 통과 |
| `cargo test --manifest-path <lane>/native/taide-native-app/Cargo.toml --test explorer-delete` | 4 통과 |
| `cargo test ... --test lsp-workspace-worker -- 실제_workspace_delete` | 1 통과 |
| `cargo test ... --lib -- 실제_app_행_메뉴_삭제는 실제_app_앱_안_삭제는` | 1회차 2 실패(대화상자 크기 측정 단계의 노드 위치를 눌러 선택이 안 됨 → 취소 버튼 첫 focus까지 기다리는 `delete_dialog_confirm`으로 고침), 2회차 2 실패(3.4절 fixture root 비정규화. 임시 진단 panic으로 toast 문구를 확인한 뒤 진단 코드는 지움), 3회차 2 통과 |
| `cargo test ... --lib -- application::preview_tests application::explorer_search_tests remote_files::tests 실제_app_탐색기_삭제_확인은` | 21 통과(정규화한 `open()` 아래 기존 preview 검사 전부, 가짜 포트로 바꾼 원격 14명령 검사, 삭제 확인 취소·Escape 검사 포함) |
| `cargo test ... --lib -- application::project_rail_tests application::git_changes_tests` | 4 통과(`isolated_state` 변경 확인) |

실행하지 않은 것과 이유

- 동결 remote-web Wasm check: UI crate·`taide-model`을 바꾸지 않았고 remote-web은 바꾼 crate(`taide-infra`·`taide-file`·`taide-git`·`taide-runtime`)에 의존하지 않습니다.
- `string_audit`: 사용자에게 보이는 문구를 추가하지 않았습니다(검사는 locale 키 `explorer.delete`·`explorer.deleteConfirmTitle`·`common.cancel`만 씀).
- 필터 없는 앱 전체·루트 workspace 전체 검사: 메인 병합 게이트 몫입니다.
- 실제 macOS 휴지통 이동: 금지(실기 항목, 5절 3번).

## 5. 병합 게이트 갱신안(메인이 고침)

`docs/utils/2026-11-03-native-merge-gate.sh` 11-15줄의 `TRASH_TESTS` 3개 `--skip`은 이 lane에서 고치지 않았습니다. 세 검사가 이제 가짜 포트(`AppState::with_trash` + `DirectoryTrash`)로 임시 디렉터리에만 옮기므로 다음을 제안합니다.

1. `TRASH_TESTS` 배열과 app `cargo test` 줄의 `"${TRASH_TESTS[@]}"`를 지웁니다. 세 검사가 게이트에서 다시 실행됩니다.
2. `00-README.md` 1절 2번, `04-rules-and-conventions.md` 2절 휴지통 행, `30-pending-permissions.md` P10·R2·9절, lane workflow `RULES`의 "휴지통 검사 --skip"·"`tests/explorer-delete.rs` 실행 금지" 문구를 "가짜 포트로 바뀜(2026-11-30), 실제 휴지통 이동은 `SystemTrash` 실기 항목"으로 고칩니다. 루트 workspace 4개의 `--skip`도 필요 없어집니다.
3. 실기 항목(P10 잔여): 격리 data dir로 native를 실행해 탐색기 삭제 1회 → macOS 휴지통에 항목이 들어가고 "되돌려 놓기"가 되는지, Tauri 앱도 같은지 사용자와 함께 확인합니다.

## 6. 남은 범위

- 실제 macOS 휴지통 이동(`SystemTrash`)은 자동 검사가 없습니다. OS 동작이라 complete 정의에서 빠지며 실기 항목입니다(5절 3번).
- 테스트 부채: `AppState::new`는 여전히 `SystemTrash`이므로, 앞으로 `isolated_state`·`with_trash`를 쓰지 않고 `AppState::new`로 만든 상태에서 삭제를 끝까지 수행하는 검사를 새로 쓰면 사용자 휴지통에 닿습니다. 재현 조건: 새 검사가 `AppState::new` + 탐색기·workspace·원격 `file_delete`·미추적 `git_discard`. 지금 그런 검사는 없습니다(4절 `rg`). 새 삭제 검사를 추가할 때마다 이 조건을 확인합니다.
- `crates/taide-git/Cargo.toml`의 `trash = "5"`가 이제 쓰이지 않아 cargo 1.100이 `unused dependency 'trash'`(`cargo::unused_dependencies`) 경고를 냅니다. 지우면 루트 `Cargo.lock`과 `native/taide-native-app/Cargo.lock`의 taide-git 의존 목록이 바뀌므로 Cargo 변경 금지 규칙에 따라 그대로 두고 결정으로 올립니다.

## 7. 수정(리뷰 반영, 2026-11-30)

리뷰 차단 항목은 없었습니다. 과대 판정 1건(explorer-search-16·preview-5: 제품 `SystemTrash`는 자동 검사가 실행하지 않음)에 근거를 보강했고 두 행은 complete를 유지합니다. 코드 변경은 없습니다.

### 7.1 `SystemTrash`가 옛 호출과 같다는 근거(diff + registry 원문)

`git diff -- crates/taide-file/src/service.rs crates/taide-git/src/service.rs`로 옛 본문과 새 본문을 대조했습니다.

| 경로 | 옛 호출 | 새 `SystemTrash::move_to_trash` | 같음의 근거 |
| --- | --- | --- | --- |
| macOS 탐색기·workspace·원격 삭제 | `delete_entry(path)`: `TrashContext::default()` + `set_delete_method(DeleteMethod::NsFileManager)` + `delete_all([path])` | 같은 세 호출, 인자 `&[path.to_path_buf()]` | 같은 API, 같은 한 항목 |
| macOS 미추적 discard | `trash_untracked_files`: 같은 context 설정 + `delete_all(&absolute_paths)`(`workdir.join(relative)`) | `discard`가 같은 `absolute_paths`를 만들어 `move_to_trash(&absolute_paths)` | 같은 API, 같은 경로 목록 |
| macOS 밖 삭제 | `trash::delete(path)` | `trash::delete_all(paths)` | registry `trash-5.2.6/src/lib.rs` 119-121 `delete` = `DEFAULT_TRASH_CTX.delete(path)`, 84-85 `TrashContext::delete` = `self.delete_all(&[path])`, 126-131 `delete_all` = `DEFAULT_TRASH_CTX.delete_all(paths)` |
| macOS 밖 discard | `trash::delete_all(&absolute_paths)` | `trash::delete_all(paths)` | 같은 호출 |
| 오류 | `AppError::localized(Internal, "error.file.trashFailed", "failed to move to trash: {error}").with_arg("detail", &error)` 4곳 중복 | `trash_failed` 한 곳 | 같은 kind·키·문구·인자 |

제품 진입점은 `AppState::new(paths)` → `Self::with_trash(paths, Arc::new(SystemTrash))`(`crates/taide-runtime/src/state.rs` 112-113) 하나이고, native `bootstrap.rs`와 `src-tauri/src/lib.rs`가 이것을 씁니다(3.1절). 그래서 제품 동작의 변화는 호출 위치뿐이며, 실제 macOS 휴지통 이동 자체는 이 변경 전에도 자동 검사로 허락 없이 볼 수 없던 OS 동작입니다(P10 잔여 실기, 5절 3번). 리뷰의 판단(과장 아님, 결정 1의 의도와 일치)과 같습니다.

### 7.2 비차단 항목 처리

- `[trash-port]` `unused dependency 'trash'`와 병합 게이트 `TRASH_TESTS`: 6절·5절 그대로 메인 몫입니다(Cargo 변경 금지, 게이트 스크립트는 메인 소유).
- `[trash-port]` `DirectoryTrash`가 제품 crate에 무조건 컴파일됨: 사실입니다. `taide-infra`의 `test-support` feature 뒤로 옮기려면 그것을 쓰는 native 앱 lib 검사(`isolated_state`)·통합 검사와 `taide-git`·`src-tauri` 검사가 dev-dependency에서 그 feature를 켜야 하고 이는 Cargo.toml·lock 변경입니다. 결정으로 올립니다(needsUserDecision). 크기는 `rename`·`create_dir` 몇 줄이라 릴리스 바이너리 영향은 작습니다.
- `[trash-port]` 호출 경로 전수 확인: 리뷰 결과가 3.1절·4절과 같습니다. 남은 위험(앞으로 `AppState::new`로 삭제 검사를 새로 쓰는 경우)은 6절 테스트 부채 그대로입니다.

### 7.3 검증

코드 변경이 없어 새로 실행한 검사는 없습니다. 근거는 위 `git diff` 대조와 registry 원문 읽기(`sed -n 100,135p .../trash-5.2.6/src/lib.rs`, `grep -n "pub fn delete" ...`)입니다. 4절 검사 결과(입력·환경 동일)를 그대로 씁니다.
