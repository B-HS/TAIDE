# rw-fix-explorer 1/2 (tree): 원격 탐색기 트리와 파일 조작 결함 수정

> 2026-12-13, lane `rw-fix-explorer`, 묶음키 `tree`. 대상 finding 13건의 전문은 `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-explorer-tree.md`입니다. 기준은 데스크톱 native 탐색기 배선(`native/taide-native-app/src/domains/explorer_search.rs`)과 원본 TS(`src/widgets/explorer/*`, `src/app/providers/ipc-sync-provider.tsx`)입니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사(`native/taide-remote-web/tests/explorer-ui.rs`) |
| --- | --- | --- | --- |
| explorer-search-1 | fixed | `src/explorer-ui.rs`(`Pending::Rows/Toggle/Collapse/Reveal/Refresh`, `accept_page`), `src/remote-surfaces.rs`(`explorer`가 실제 mount로 `MountKey`를 만들고 툴바 새로고침이 루트와 펼친 폴더를 읽음) | `폴더_클릭의_tree_toggle_응답_page가_화면에_반영된다`, `툴바_새로고침은_루트와_펼친_폴더를_읽고_모두_접기와_함께_응답_page를_반영한다`, (리뷰 반영) `툴바_새로고침은_앞_폴더_응답이_온_뒤에_다음_폴더를_읽어_마지막_응답_page를_남긴다` |
| test-quality-2 | fixed | 위와 같은 수정 | 위 두 검사(응답 page가 slot과 화면 행에 반영되는지 단언) |
| explorer-search-3 | fixed | `src/explorer-ui.rs`(`Settle::Created/Renamed`, `toggle_finished`, `EntryFailure`, `SlotState::show_entry_failures`, `failed`·`disconnected` 정리), `src/remote-surfaces.rs`(`show_entry_failures` 호출) | `만들기_성공_뒤_draft가_닫히고_새_파일을_선택하며_다음_만들기가_열린다`, `접힌_폴더의_새_파일은_toggle_응답_뒤_draft를_연다`, `서버가_거부한_만들기는_draft_입력에_원본_오류_문구를_보이고_다시_보낼_수_있다`, `이름_변경_성공과_실패는_rename_draft를_닫거나_오류를_남긴다` |
| explorer-search-4 | fixed | `src/remote-surfaces.rs`(snapshot `ProjectRef`로 `explorer.root`·`title`을 매 pass 설정) | `선택이_없을_때_툴바_새_파일은_프로젝트_루트에_만들고_헤더는_프로젝트_이름이다` |
| explorer-search-8 | fixed | `src/explorer-ui.rs`(`SlotState::new` 하나로 모든 slot 생성, 아이콘 포함) | `사이드바를_그리기_전에_온_탐색기_보기와_검색_intent도_아이콘이_있는_slot을_만든다` |
| explorer-search-10 | fixed | `src/explorer-ui.rs`(`Request::Paste.attempt`, `retries`, `paste_finished`, 잘라내기는 `file_rename`), `src/browser-editor.rs`(응답 분기 1줄) | `붙여넣기_대상이_이미_있으면_오류_없이_다음_고유_이름으로_다시_보내고_붙인_항목을_선택한다`, `붙여넣기_고유_이름_시도가_한도를_넘으면_마지막_오류만_알린다`, `잘라내기_붙여넣기는_file_rename과_경로_변경으로_옮기고_클립보드를_비운다` |
| explorer-search-11 | fixed | `src/explorer-ui.rs`(`is_tree_failed`, `begin`이 실패 뒤 재요청하지 않음), `src/remote-surfaces.rs`(`show_missing`과 다시 열기) | `tree_rows_실패는_다시_요청하지_않고_루트_없음_화면에서_다시_열기를_보인다`, `루트가_없는_프로젝트는_페이지가_있어도_루트_없음_화면을_보인다` |
| explorer-search-12 | fixed(host 검증) | `src/explorer-ui.rs`(`disconnected`가 page를 두고 `is_stale` 표시, `begin`이 다음 pass에 다시 읽음) | `연결이_끊긴_뒤_다시_그리면_페이지를_유지한_채_tree_rows를_다시_읽는다`. 실행 중 검색 패널은 rw-fix-protocol이 이미 고쳤고 기존 검사 `연결이_끊기면_대기_중_검색을_원격_끊김_오류로_끝내고_검색_채널을_잊는다`가 확인합니다 |
| explorer-search-13 | fixed(host 검증) | `src/explorer-ui.rs`(`event`가 page를 지우지 않고 바뀐 폴더를 `tree_refresh`, from_app `modified` 건너뜀, 실패 시 `tree_rows`, rescan은 루트+펼친 폴더. 리뷰 반영: 여러 폴더는 차례로 읽고 끝에 `tree_rows`), `src/browser-editor.rs`(이벤트 루프를 `send_explorer_request`로) | `fs_changed는_이전_페이지를_유지한_채_바뀐_폴더를_tree_refresh로_다시_읽어_교체한다`, `앱_자신의_내용_저장_fs_changed는_트리를_다시_읽지_않는다`, `감시_새로고침이_실패하면_tree_rows로_다시_읽는다`, `rescan_required는_루트와_펼친_폴더를_다시_읽는다`, (리뷰 반영) `여러_폴더_fs_changed는_한_폴더씩_차례로_읽고_끝에_tree_rows를_읽는다` |
| test-quality-10 | fixed | 위와 같은 수정. 옛 검사 `fs_changed는_해당_프로젝트_페이지를_무효화하고_rows를_다시_요청한다`(page 지움을 정상으로 고정)를 지우고 위 첫 검사로 바꿈 | 위 네 검사 |
| explorer-search-14 | fixed | `src/explorer-ui.rs`(`Request::Reveal.rename`, 응답에서 `select_path`·rename이면 `start_rename`), `src/remote-domains/explorer_search.rs`(rename 플래그 전달) | `탐색기에서_보기_응답은_대상을_선택하고_rename이면_이름_변경을_연다` |
| explorer-search-15 | fixed(host 검증) | `src/remote-surfaces.rs`(`RemoteActions::explorer_tooltips`, `show_explorer_tooltips`), `src/remote-domains/explorer_search.rs`(tooltip `Appearance`), `src/browser-editor.rs`(`explorer_tooltips` 구현 3줄) | `이름_검증_오류와_툴바_설명은_tooltip으로_보인다` |
| explorer-search-17 | fixed | `src/remote-surfaces.rs`(행 메뉴 Action 전부 연결, `system_open_in_browser`를 원본 오류 toast 표에 추가), `src/explorer-ui.rs`(`Request::OpenWith/OpenTab/OpenTabInSplit/OpenInBrowser`) | `행_메뉴의_경로_복사와_finder_터미널_분할_비교_기록_브라우저는_원본_동작으로_이어진다` |

판정의 "fixed(host 검증)"은 remote-web host 검사와 wasm `cargo check`, 코드 읽기까지만 확인했다는 뜻입니다. 그 finding은 wasm 전용 `BrowserEditor` 접착(1.1절)을 지나야 동작하므로, 화면 확인은 5절 실기로 남았습니다(리뷰 반영으로 표기를 나눔).

rw-fix-protocol이 넘긴 explorer-search-9의 남은 부분(서버가 거부한 만들기·이름 변경의 draft 오류 표시)도 explorer-search-3과 함께 닫았습니다(검사 `서버가_거부한_만들기는_…`, `이름_변경_성공과_실패는_…`).

### 1.1 근거 범위

| 경로 | 무엇으로 확인했나 |
| --- | --- |
| 제품 셸 → 탐색기 | 검사 하네스가 web-entry `Contents::show`와 같은 순서로 `RemoteSurfaces::prepare` → `NativeShell::show`(사이드바 패널의 `begin_explorer`/`explorer`/`finish_explorer`) → `RemoteSurfaces::dispatch`를 egui 프레임 안에서 돌립니다. 행·툴바·메뉴는 AccessKit 노드 위치를 읽어 실제 포인터 이벤트로 누릅니다 |
| 응답 → 영역 상태 | 검사의 `Recorder::server_response`가 `BrowserEditor::poll` 응답 분기와 같은 순서(`RemoteRequests::response` → `ExplorerUi::retries` → `ExplorerUi::response` → follow-up을 `send_explorer_request`와 같은 규칙으로 전송)를 지납니다 |
| `BrowserEditor` 접착 줄(wasm 전용) | 응답 분기의 `&& !self.explorer.retries(..)`, 이벤트 루프의 `send_explorer_request`, `explorer_tooltips` 구현은 wasm `cargo check`와 코드 읽기로만 확인했습니다. 실행 확인은 5절 실기입니다 |

## 2. 원본 근거

- 응답 page 반영: 서버 `crates/taide-runtime/src/tree_actions.rs` 105-180의 `tree_toggle`·`tree_collapse_all`·`tree_reveal`·`tree_refresh`는 이벤트 없이 `TreeRowPage`만 돌려줍니다. 데스크톱은 `Reply::TreeToggled`에서 `toggle_finished` 뒤 `accept_explorer_tree`(프로젝트 단위 page)를 부릅니다(`domains/explorer_search.rs` 735-753). 원격도 프로젝트의 모든 slot page를 바꿉니다.
- 만들기·이름 변경: 원본 `use-explorer-entry-crud.ts` 113-180은 성공이면 `refreshTreeDir` 뒤 draft를 닫고 새 경로를 선택하며, 실패면 `setDraftError(describeIpcError(error))`와 toast입니다. 데스크톱은 page를 받은 뒤 `create_finished`/`rename_finished(Ok)`, 실패는 `describe_error`로 `Err(message)`입니다(같은 파일 1103-1136, 1484-1526).
- 루트·제목: 데스크톱 `domains/explorer_search.rs` 1917-1919가 `explorer.root`·`title`을 매 pass 설정합니다.
- 붙여넣기: 원본 `paste-plan.ts` 44-68 `pasteWithUniqueEntryName`은 `error.file.destinationExists`면 이름을 taken에 넣고 최대 8번 다시 시도하고 그 사이 오류는 삼킵니다. 잘라내기는 `renameEntryAsync`(`use-explorer-clipboard.ts` 57-62), 뒤에 원 폴더·대상 폴더 새로고침과 `revealTreeNode`(65-71)입니다. `useRenameEntry`의 onSuccess가 탭 경로를 따라가므로 원격은 renamed `layout_apply_path_change`를 보냅니다. 데스크톱 `explorer_clipboard.rs` 12-13·99-177도 같습니다.
- 루트 없음: 원본 `explorer-container.tsx` 88 `rootUnavailable = project?.rootMissing === true || isTreeRowsError`, 데스크톱 `domains/explorer_search.rs` 1899-1953 `show_missing`과 `Intent::ReopenProject`.
- 재연결: 사양 1.5절 7번(`use-remote-connection-revision.ts` → `ipc-sync-provider.tsx` 297-301 `invalidateQueries()`).
- fs 이벤트: 원본 `ipc-sync-provider.tsx` 148 `isSelfEchoWithoutTreeImpact`(fromApp && modified 건너뜀), 188-205 `syncTreeRowsForChangedDirs`(폴더 하나면 `refreshTreeDir` page를 바로 쓰고 실패면 rows 무효화), 285-288 `rescanTreeRefreshDirs`(루트+펼친 폴더). 데스크톱 `events.rs` 40도 from_app modified를 건너뜁니다.
- Reveal: 원본 `explorer-container.tsx` 230-241(`revealTreePath` 뒤 `setSelectPathRequest`, rename이면 `startRename`), 데스크톱 `domains/explorer_search.rs` 754-776.
- tooltip: 데스크톱 `explorer_toolbar.rs` 14-28이 UI `explorer_toolbar::show_tooltips`(툴바 4버튼 + 입력 controlled 오류 tooltip + AX invalid)를 부릅니다.
- 행 메뉴: 원본 `explorer-container.tsx` 197-222는 원격에서도 메뉴를 숨기지 않습니다. 경로 복사는 `copyTextToClipboard`(사양 1.5절 9번, 실패 시 `common.copyFailed`), Finder·브라우저는 `systemRevealPath`·`systemOpenInBrowser(..).catch(notifyError)`(서버 `UnreachableDesktopWindow`로 Forbidden → 오류 toast, 사양 1.4·1.5절), 터미널은 `layout_open_tab` terminal kind(`sessionId: ''`, `cwd`), 분할은 `planOpenToTheSide` → `layout_open_tab_in_split`, 비교는 diff kind `compareWith` + 제목 `a vs b` + preview, 기록은 `requestOpenFileHistory`(원격은 git 영역 `OpenFileHistory` → `git_file_log`), Open With는 `setOpenWithOverride` 뒤 파일 탭(원격 `preview_reopen_with`)입니다.

## 3. 실패 검사 → 통과 기록

명령(공통 꼬리 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-explorer`):

- 구현 전 기준: `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast <꼬리>` exit 0, 23 target 187 통과(`explorer-ui` 18).
- 실패 확인(구현 전, `--test explorer-ui`): 새 검사 20건과 다시 쓴 fs 검사 1건을 넣고 exit 101, 17 passed / 21 failed. 처음 두 번은 하네스 문제(편집기 탭 제목 `main.rs`와 행 이름 충돌, press/release 간격 1초가 egui 클릭 시간 초과)로 엉뚱한 곳에서 실패해, 탭을 `notes.txt`로 바꾸고 release 프레임 간격을 0.05초로 둔 뒤 다시 실행해 아래 결함 지점에서 실패함을 확인했습니다.

| 검사 | 구현 전 실패 |
| --- | --- |
| `폴더_클릭의_tree_toggle_…`, `만들기_성공_뒤_…`, `접힌_폴더의_새_파일은_…` | `respond_page`의 `assert!(server_response(..))` 실패(tree_toggle·tree_refresh 응답을 pending에 두지 않아 `response`가 false) |
| `툴바_새로고침은_…` | `left: ["/synthetic"]`, `right: ["/synthetic", "/synthetic/src"]` |
| `선택이_없을_때_툴바_새_파일은_…` | `left: None`, `right: Some("Synthetic")` |
| `서버가_거부한_만들기는_…` | draft 오류 `left: None`, `right: Some("already exists: /synthetic/src/taken.rs")` |
| `이름_변경_성공과_실패는_…` | rename 오류 `left: None`, `right: Some("already exists: /synthetic/src/lib.rs")` |
| `사이드바를_그리기_전에_…` | `assertion failed: harness.find(Role::Button, &text("explorer.newFile")).is_some()` |
| `붙여넣기_대상이_이미_있으면_…` | `assertion failed: harness.recorder.reported.is_empty()`(destinationExists가 toast로 나가고 재시도 없음) |
| `붙여넣기_고유_이름_시도가_한도를_…` | `index out of bounds: the len is 1 but the index is 1` |
| `잘라내기_붙여넣기는_…` | `assertion failed: harness.recorder.sent("file_copy").is_empty()` |
| `tree_rows_실패는_다시_요청하지_않고_…` | `left: 2`, `right: 1` |
| `루트가_없는_프로젝트는_…` | `assertion failed: harness.find(Role::Button, "README.md").is_none()` |
| `연결이_끊긴_뒤_다시_그리면_…` | `left: 1`, `right: 2` |
| `fs_changed는_이전_페이지를_유지한_채_…` | page `left: None`, `right: Some(TreeRowPage { .. })` |
| `앱_자신의_내용_저장_fs_changed는_…` | `left: 2`, `right: 1` |
| `감시_새로고침이_실패하면_…` | `index out of bounds: the len is 0 but the index is 0`(tree_refresh 없음) |
| `rescan_required는_…` | `left: []`, `right: ["/synthetic", "/synthetic/src"]` |
| `탐색기에서_보기_응답은_…` | `left: None`, `right: Some("/synthetic/src/main.rs")` |
| `이름_검증_오류와_툴바_설명은_…` | tooltip `left: None`, `right: Some("A file or folder main.rs already exists at this location.")` |
| `행_메뉴의_경로_복사와_…` | `left: []`, `right: ["/synthetic/src/main.rs", "src/main.rs"]` |

통과(구현 뒤):

- `cargo test --quiet ... --features inspection --no-fail-fast <꼬리>` exit 0, 23 target 207 통과(187 + 20, `explorer-ui` 18 → 38).
- `cargo check --quiet ... --target wasm32-unknown-unknown --lib --features web-entry <꼬리>` exit 0(경고는 기존 preview·vendor 경고뿐).
- `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib <꼬리>` exit 0.
- `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check` exit 0.
- UI crate·앱 crate·taide-model은 바꾸지 않았으므로 UI 전체 검사와 앱 check는 이 묶음의 검사 대상이 아닙니다(실행하지 않음).

## 4. 원본·데스크톱과 다르게 둔 점

1. 만들기·이름 변경 성공 뒤 draft 완료는 follow-up `tree_refresh` 응답에서 부릅니다(데스크톱이 새 page와 함께 `create_finished`를 부르는 것과 같은 순서). 원본의 `revealTreeNode`는 만들기·이름 변경에서는 대상 부모가 이미 펼쳐져 있으므로 생략했고, 붙여넣기(접힌 폴더가 대상일 수 있음)에는 원본·데스크톱처럼 `tree_reveal`을 보냅니다.
2. 만들기·이름 변경은 성공했는데 뒤이은 `tree_refresh`가 실패하면 draft를 닫습니다. 원본은 같은 try 블록이라 새로고침 오류를 draft 오류와 toast로 보이지만, 이미 만들어진 항목에 오류를 붙이는 원본 결함으로 보고 재현하지 않았습니다.
3. 보낼 수 없는 만들기·이름 변경(invoke 실패, 원격에서는 세션 폐기·만료·seq 소진뿐)은 toast는 기존처럼 `unsent` 문구, draft 오류는 `error.remote.disconnected` 문구입니다(`ExplorerUi::failed`가 `InvokeError`를 받지 않음).
4. (정정, 리뷰 반영) 처음 이 항목은 "여러 폴더의 `tree_refresh`를 한꺼번에 보내고 마지막 응답 page를 쓴다, 각 `tree_refresh`는 guard 안에서 전체 page를 돌려주므로 마지막 응답이 최신"이라고 적었습니다. 이 근거는 틀렸습니다. 서버는 요청마다 task를 따로 띄우고(`native/taide-native-app/src/remote-ws.rs` 291), page는 guard 안에서 만들지만 직렬화·전송은 guard 밖이라(`crates/taide-runtime/src/tree_actions.rs` 175-179) 응답 도착 순서가 실행 순서와 같다는 보장이 없습니다. 먼저 끝난 새로고침의 응답이 늦게 오면 더 오래된 page가 남습니다. 지금은 원본처럼 폴더를 차례로 읽습니다. 툴바 새로고침은 앞 폴더 응답이 온 뒤 다음 폴더를 보내고(원본 `refreshVisibleTree`의 `await` 직렬), 여러 폴더의 fs 이벤트·rescan은 같은 방식으로 다 읽은 뒤 `tree_rows`를 한 번 보냅니다(원본 `syncTreeRowsForChangedDirs`의 "모두 끝난 뒤 rows 무효화", 데스크톱 `RefreshTree`도 직렬 새로고침 뒤 `tree_rows`). 폴더 하나면 원본 단일 폴더 경로대로 응답 page를 쓰고 실패면 `tree_rows`로 다시 읽습니다. 자세한 것은 7절입니다.
5. 재연결: 원본은 재연결 때 모든 쿼리를 무효화합니다. 원격은 끊길 때 page를 두고 `is_stale`로 표시해 다음 pass의 `begin`이 `tree_rows`를 보냅니다. 끊긴 동안 보낸 invoke는 `Client` outbox에 있다가 연결이 열릴 때 나가므로(`crates/taide-remote-wire/src/client.rs` invoke·opened) 재연결 뒤 값을 읽고, 보이지 않는 탐색기는 다시 보일 때 읽습니다(원본도 마운트되지 않은 쿼리는 마운트 때 다시 읽음). 그래서 `browser-editor.rs`의 Connected 분기는 바꾸지 않았습니다.
6. 탐색기 page는 프로젝트의 모든 slot에 같이 반영합니다(서버 트리 상태가 프로젝트 단위, 데스크톱 `trees`도 프로젝트 단위).
7. 행 메뉴의 Find in Folder와 검색 패널 `output.tooltips`·`clear_scope`는 다음 묶음(search, explorer-search-16)의 범위라 이번에는 연결하지 않았습니다. Find in Folder 항목은 그 묶음까지 무동작입니다.
8. 삭제 성공 뒤 원본은 부모 폴더를 `refreshTreeDir`로 다시 읽습니다. 원격은 이번 묶음 finding이 아니어서 그대로 두었고, 서버의 from_app `removed` fs 이벤트가 이제 화면을 비우지 않고 부모 폴더를 다시 읽습니다.
9. `ExplorerUi::sent(Rows)`가 `requested_rows`에 기록해 ShowExplorer intent의 `ensure_rows`와 다음 pass `begin`이 같은 `tree_rows`를 두 번 보내지 않게 했습니다(동작 변화 없음, 중복 요청 제거).

이 lane 파일 목록 밖 변경: `src/browser-editor.rs` 세 곳(응답 분기의 `&& !self.explorer.retries(..)` 1줄, fs 이벤트 루프 7줄을 `send_explorer_request` 3줄로, `RemoteActions::explorer_tooltips` 구현 3줄). 첫째는 붙여넣기 재시도 중의 destinationExists toast를 원본처럼 삼키는 데, 둘째는 `ExplorerUi::event`가 `tree_refresh`를 내도록 바뀐 타입을 보내는 데, 셋째는 프레임의 tooltip owner를 탐색기에 넘기는 데 필요합니다. `remote-surfaces.rs`의 공용 거부 표에는 `system_open_in_browser` 한 항목만 더했습니다.

## 5. 사용자 실기 항목(브라우저)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 접힌 폴더 클릭, ArrowRight/Left, 툴바 새로고침·모두 접기 | 응답 즉시 펼침·접힘·새로고침이 보임 | explorer-search-1 |
| 선택 없이 툴바 New File, 빈 영역 우클릭 New File, 접힌 폴더 우클릭 New File | 루트 또는 폴더 아래 입력 행이 열리고 Enter 뒤 입력 행이 닫히며 새 파일이 선택·열림, 다시 New File 가능 | explorer-search-3·4 |
| 이미 있는 이름(서버 거부)으로 만들기·이름 변경 | 입력 행 아래 오류 문구와 오류 toast, 고쳐서 Enter로 다시 보냄 | explorer-search-3·9 |
| `a?b`·중복 이름 입력 | 입력 아래 오류 tooltip, 툴바 버튼 hover tooltip | explorer-search-15 |
| 파일 복사 → 접힌 폴더에 붙여넣기, 잘라내기 → 다른 폴더에 붙여넣기 | `x copy.ext`가 생기고 대상 폴더가 펼쳐져 선택됨, 잘라내기는 이동되고 열린 탭 경로가 따라감 | explorer-search-10 |
| 루트 폴더를 지운 프로젝트에 접속 | "project root missing"과 다시 열기 버튼, tree_rows 반복 요청 없음 | explorer-search-11 |
| 원격 연결을 끊은 동안 데스크톱에서 파일 추가 → 재연결 | 트리가 비지 않고 새 파일이 보임 | explorer-search-12 |
| 원격 편집기에서 저장, 빌드로 파일 대량 변경 | 트리가 깜빡이지 않고 입력 중인 이름 입력 행이 유지됨 | explorer-search-13 |
| 탭 우클릭 Reveal in Explorer / Rename | 대상이 선택·스크롤되고 Rename이면 이름 입력 행이 열림 | explorer-search-14 |
| 행 메뉴 Copy Path·Copy Relative Path(LAN HTTP와 localhost 각각) | localhost는 클립보드에 경로, LAN 평문 HTTP는 `common.copyFailed` 오류 toast | explorer-search-17, 사양 1.5절 9번 |
| 행 메뉴 Reveal in Finder·Open in Browser | Forbidden 오류 toast | 사양 1.4·1.5절 |
| 행 메뉴 Open in Terminal·Open to the Side·Select for Compare → Compare with Selected·File History·Open With | 터미널 탭(폴더 cwd)·오른쪽 분할·diff 탭(`a vs b`)·파일 기록·지정 모드로 열기 | explorer-search-17 |

## 6. 테스트 부채

- (리뷰 반영) `search_reveals`의 만료 항목은 꺼낼 때만 지웁니다. 재현 조건: 검색 결과를 연 뒤 그 탭이 편집기로 보이지 않은 채 5초가 지남. 생략 이유: `Instant::now()`를 주입할 수 없어 sleep 없이 검사할 수 없음. 남은 위험: 열리지 않은 탭 id 항목이 세션 동안 남는 작은 메모리 누수(동작 영향 없음, 꺼낼 때 만료로 버림). 실행 시점: 원격 reveal 큐에 시계 주입을 더할 때 넣을 때마다 만료 항목을 지우는 수정과 함께.
- `BrowserEditor` 접착 줄 3곳은 wasm 전용이라 host 검사가 지나지 못합니다(1.1절). 재현 조건: 브라우저에서 위 실기 항목. 남은 위험: 줄 하나가 빠져도 host 검사는 통과합니다. 실행 시점: 원격 실기(31-B3 계열) 때.
- 같은 프로젝트를 두 slot에 띄운 경우의 page 공유와 보조 탐색기 mount(`WindowScope::Auxiliary`)의 Open to the Side는 검사하지 않았습니다. 원격에는 보조 창이 없고 검사 snapshot은 slot 하나입니다. 실행 시점: 원격이 분할 slot 탐색기를 실기할 때.

## 7. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 항목은 없었습니다. 과대 판정 1건(4절 4번)과 비차단 권고 3건(여러 폴더 새로고침의 응답 순서, 닫힌 프로젝트 slot 수명, 잘라내기 붙여넣기의 실제 메뉴 경로 검사)을 고쳤습니다.

### 7.1 여러 폴더 새로고침을 차례로 읽기

- 결함: 툴바 새로고침(`remote-surfaces.rs` `ExplorerAction::Refresh`)과 여러 폴더의 `fs:changed`·rescan(`ExplorerUi::event`)이 모든 `tree_refresh`를 한꺼번에 보내고 도착한 응답 page를 차례로 썼습니다. 서버는 요청마다 task를 띄우고 직렬화·전송이 guard 밖이므로(4절 4번 정정), 먼저 끝난 새로고침의 응답이 늦게 오면 오래된 page가 최종 page로 남아 뒤 폴더의 변경이 빠집니다. 같은 구조가 잘라내기 붙여넣기의 원 폴더·대상 폴더 새로고침에도 있었습니다(리뷰가 짚지 않은 같은 결함).
- 원본: `explorer-container.tsx` 261-267 `refreshVisibleTree`는 폴더마다 `await`로 직렬, `use-explorer-clipboard.ts` 65-70은 원 폴더 → 대상 폴더 → `revealTreeNode`를 `await`로 직렬, `ipc-sync-provider.tsx` 188-205 `syncTreeRowsForChangedDirs`는 폴더가 여럿이면 모두 끝난 뒤 rows 쿼리를 무효화(다시 읽기)합니다. 데스크톱 `domains/explorer_search.rs` 202-268 `Command::RefreshTree`도 폴더를 직렬로 새로고침한 뒤 `tree_rows`를 한 번 읽습니다.
- 수정(`src/explorer-ui.rs`): `Settle::Next { dir, settle }`(응답이 오면 다음 폴더의 `tree_refresh`를 follow-up으로 보냄)과 `Settle::ReadRows`(마지막 폴더 응답 뒤 `tree_rows`)를 더하고, `refresh_in_turn(key, dirs, last)`가 폴더 목록을 이 사슬로 만듭니다. 툴바는 `last = Quiet`, fs 이벤트·rescan은 폴더 하나면 기존 `Rows`(실패 시에만 `tree_rows`), 여럿이면 `ReadRows`, 잘라내기는 `[원 폴더, 대상 폴더]`에 `last = Pasted`입니다. 사슬 중간의 응답 page는 받는 대로 쓰고(원본 onSuccess `setQueryData`와 같음, 직렬이므로 단조 증가), 실패해도 다음 폴더로 넘어갑니다. 전송 실패·연결 끊김은 사슬을 멈추고 마지막 `settle`(draft·붙여넣기 완료)만 처리합니다(`ExplorerUi::settle`이 `Next`를 풀어 끝의 settle을 적용).
- 원본과 다르게 둔 점: 원본 툴바 `refreshVisibleTree`는 중간 폴더가 실패하면 `void`로 버린 promise 거부로 나머지 폴더를 읽지 않습니다. 처리되지 않은 거부에 의한 원본 결함으로 보고, 데스크톱처럼 다음 폴더로 넘어갑니다. 원본 fs 다중 폴더는 새로고침을 동시에(`Promise.allSettled`) 보내지만, 원격은 직렬로 보냅니다(최종 `tree_rows`는 같음). 응답 대기 횟수만 늘고 결과는 같습니다.

### 7.2 닫힌 프로젝트의 slot 정리

- 결함: `ExplorerUi`가 닫힌 프로젝트의 slot을 지우지 않아, 같은 `(project, slot)` 키가 돌아오면(재열기는 history의 `ProjectId`를 재사용, `crates/taide-project/src/service.rs` 495) `is_tree_failed`의 루트 없음 화면과 옛 page가 남고 `begin`이 `tree_rows`를 다시 보내지 않았습니다. 그 slot의 실행 중 검색도 남았습니다.
- 원본: `ipc-sync-provider.tsx` 313-331 `projectClosed`가 프로젝트 범위 쿼리(트리 rows 포함)를 지우고, 검색 패널이 사라지면 `use-search-run.ts` 166-172가 실행 중 검색을 `cancelSearch`합니다. 데스크톱 `domains/shell.rs` 1105-1107 → `domains/explorer_search.rs` 900-907 `forget_explorer_search_project`가 explorer 상태·trees·tree_failures를 지웁니다.
- 수정: `ExplorerUi::event`가 `project:closed`(서버 형태 `{"projectId"}`, `native/taide-native-app/src/event-relay.rs` 73-74)를 받으면 그 프로젝트의 slot과 `requested_rows`를 지우고, 지운 slot의 실행 중 검색은 stream을 잊고 `search_cancel`을 돌려줍니다(`BrowserEditor`의 이벤트 루프가 이미 `event()` 결과를 `send_explorer_request`로 보내므로 `browser-editor.rs`는 바꾸지 않음).
- 하지 않은 것: `search_reveals`의 TTL은 여전히 꺼낼 때만 확인합니다(열리지 않는 탭의 항목이 남는 작은 누수). 시계를 주입할 수 없어 sleep 없이 검사할 방법이 없어 6절 테스트 부채로 둡니다. 닫힌 프로젝트의 삭제 확인 대화상자 정리(데스크톱 `forget_closed_project`)는 리뷰 범위 밖이라 두었습니다.

### 7.3 잘라내기 붙여넣기의 실제 메뉴 경로 검사

손으로 만든 `Request::Paste`를 넣던 잘라내기 검사와 별도로, 행 메뉴 Cut → 다른 행 Paste의 실제 포인터 경로에서 `file_rename` 인자, renamed `TabPathChange` 역직렬화, 두 폴더의 차례 읽기, `tree_reveal`, 클립보드 비움·선택을 확인하는 검사를 더했습니다. 이 검사는 수정 뒤에 썼으므로 통과만 확인했고, 직렬 단언은 수정 전 실패를 확인한 손 요청 검사와 같은 helper(`answer_refreshes_in_turn`)입니다. 이름 변경의 `commit_rename` 산출물은 search 묶음의 `행_메뉴_이름_변경은_실제_입력에서_file_rename과_renamed_경로_변경을_서버_형태로_보낸다`가 실제 입력 경로로 확인하고, 실패 분기 검사(`이름_변경_성공과_실패는_…`)는 같은 `Request::Rename`을 손으로 넣습니다. 붙여넣기 재시도·한도 검사도 손 요청 그대로입니다(실제 메뉴 경로는 복사·잘라내기 검사가 지남).

### 7.4 실패 검사 → 통과 기록

명령(공통 꼬리 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-explorer`):

- 구현 전(`cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --test explorer-ui --no-fail-fast <꼬리>`): 새 검사 4건과 직렬 순서로 다시 쓴 기존 검사 3건을 넣고 exit 101, 45 passed / 7 failed.

| 검사 | 구현 전 실패 |
| --- | --- |
| (새) `툴바_새로고침은_앞_폴더_응답이_온_뒤에_다음_폴더를_읽어_마지막_응답_page를_남긴다` | `left: 2`, `right: 1`(클릭 직후 두 폴더를 한꺼번에 보냄) |
| (새) `여러_폴더_fs_changed는_한_폴더씩_차례로_읽고_끝에_tree_rows를_읽는다` | `left: 2`, `right: 1` |
| (새) `닫힌_프로젝트를_같은_id로_다시_열면_루트_없음_화면_없이_tree_rows를_다시_읽는다` | `assertion failed: harness.recorder.explorer.slot(&main_key()).is_none()` |
| (새) `프로젝트가_닫히면_그_slot의_실행_중_검색을_search_cancel로_멈춘다` | `left: 0`, `right: 1`(`search_cancel` 없음) |
| (다시 씀) `툴바_새로고침은_루트와_펼친_폴더를_읽고_…`, `rescan_required는_루트와_펼친_폴더를_다시_읽는다`, `잘라내기_붙여넣기는_file_rename과_경로_변경으로_옮기고_클립보드를_비운다` | `answer_refreshes_in_turn`의 `left: 2`, `right: 1` |

다시 쓴 세 검사는 "한꺼번에 보낸 요청 목록"을 단언하던 것을 "앞 응답 뒤에 다음 요청" 단언으로 바꾼 것입니다(단언을 지우지 않음, rescan은 끝의 `tree_rows`도 단언).

- 구현 뒤: 같은 명령 exit 0, `explorer-ui` 53 통과(새 실제 메뉴 잘라내기 검사 포함). remote-web host 전체(`--features inspection --no-fail-fast`) exit 0, 23 target 222 통과(217 + 5). wasm `--features web-entry` check exit 0, probe check exit 0, fmt `--check` exit 0(처음 실행에서 긴 검사 이름 두 개의 줄바꿈 차이가 나 이름을 줄이고 `Settle::Next`를 rustfmt 형태로 맞춤). 경고는 기존 preview·vendor·UI 경고뿐이고 바꾼 파일에서 새 경고는 없습니다.
- UI crate·앱 crate·taide-model은 이번 수정에서 바꾸지 않았습니다.

### 7.5 사용자 실기 항목 추가

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 폴더 여러 개를 펼친 채 툴바 새로고침, 빌드로 여러 폴더의 파일을 한꺼번에 바꿈 | 모든 폴더의 변경이 트리에 남음(어느 폴더 변경도 빠지지 않음) | 7.1 |
| 루트 폴더가 없는 프로젝트를 닫고 같은 프로젝트를 다시 엶(루트 복구 뒤) | 루트 없음 화면이 남지 않고 트리가 다시 읽힘 | 7.2 |
