# rw-fix-protocol / errors: 서버 오류 응답 처리와 잘못된 명령 인자

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 18건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## base-protocol-5 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:174`
- 제목: OpenWelcome이 kind를 문자열 "welcome"으로 보내 서버 TabKind 역직렬화가 항상 실패

### 근거

shell.rs:172-178 `json!({"projectId": project, "kind": "welcome", "title": "Welcome", "target": pane, "preview": false})`. 서버 remote-layout.rs:101 `let kind = arg!("kind");`의 타입은 crates/taide-model/src/layout.rs:41-43 `#[serde(tag = "kind", rename_all = "camelCase")] pub enum TabKind`이고 80행 `Welcome`은 `{"kind":"welcome"}` 객체여야 합니다. 같은 crate의 다른 호출은 객체로 보냅니다(commands.rs:160 `"kind": TabKind::Settings`, terminal_agent.rs:857 `{"kind": "terminal", ...}`).

### 실패 시나리오

`ShellIntent::OpenWelcome` 발생(환영 탭 열기) → layout_open_tab 요청 → 서버가 `InvalidArgument("kind: invalid type: string ...")` 응답 → 환영 탭이 열리지 않고 오류 toast만 뜸.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`"kind": TabKind::Welcome`으로 직렬화합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib remote_surfaces_tests (기록된 args["kind"]를 serde_json::from_value::<TabKind>로 되읽는 단언 추가 후)

### 반증 검증 사유

remote-domains/shell.rs:172-178은 "kind": "welcome" 문자열을 보냅니다. 서버 remote-layout.rs:99-110은 kind를 layout_actions::ensure_file_tab_target_exists(&kind)에 넘기는데, 그 인자 타입이 &TabKind입니다(crates/taide-runtime/src/layout_actions.rs:238-242). TabKind는 #[serde(tag = "kind")] 내부 태그 enum이라(crates/taide-model/src/layout.rs:41-43, 80행 Welcome) 문자열에서는 역직렬화되지 않습니다. 따라서 InvalidArgument가 돌아옵니다. layout_open_tab은 FORBIDDEN_TOAST_COMMANDS에 있어 오류 toast는 뜹니다. 실패하는 기능이 환영 탭 열기 하나뿐이라 심각도는 medium으로 낮춥니다.

## base-protocol-6 (confirmed, high, rule-bypass)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2455`
- 제목: 6개 명령 외 모든 명령의 서버 오류 응답이 버려짐(Git 커밋·pull·체크아웃, 그룹·표시, 레이아웃 변경 포함)

### 근거

browser-editor.rs:45-52 `FORBIDDEN_TOAST_COMMANDS`는 6개뿐이고 2455행 `if FORBIDDEN_TOAST_COMMANDS.contains(&command) { self.forbidden_responses.insert(seq); }`. 그 밖의 응답은 poll의 추적기를 모두 지나 web-entry.rs:57-59 `self.state.git.response_with(seq, &result, editor)`로만 가고, git.rs:304-309는 `let Some((kind, project)) = self.pending.remove(&seq) else { return; }; let Ok(ResponsePayload::Json(value)) = result else { return; };`로 오류를 무시합니다. git 실행 명령은 아예 추적하지 않습니다(git.rs:902-911 `state.send(actions, "git_commit", ..., None)`, 531행 git_pull, 509-514행 checkout). shell.rs:129-138 `send`도 invoke 반환값만 봅니다.

### 실패 시나리오

스테이징 없이 또는 hook 실패 상태에서 커밋, 인증 실패한 pull, dirty tree에서 브랜치 체크아웃, 중복 이름으로 그룹 생성 → 서버가 오류 응답 → 화면에 아무 표시 없이 조용히 실패. 연결이 끊긴 동안의 invoke는 `Ok(seq)`로 큐에 들어갔다가 `Disconnected{rejected}`로 사라지며 이것도 알리지 않습니다. 원본은 mutation 실패 때 `notifyError`/toast를 띄웁니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`RemoteActions::invoke`로 보낸 모든 seq를 기본 추적해 `Err(value)`면 `Feedback::Ipc`로 올리고, 영역이 직접 처리한 seq만 제외합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib remote_surfaces_tests (git_commit 오류 응답 뒤 notify_error 1회를 단언하는 검사 추가 후)

### 반증 검증 사유

browser-editor.rs:45-52 FORBIDDEN_TOAST_COMMANDS는 6개이고, 오류 toast는 2202-2211의 forbidden_responses 경로에서만 뜹니다. 그 밖의 응답은 web-entry.rs:57-59에서 git.response_with로만 가는데, git.rs:304-309는 pending에 없는 seq와 Err 결과를 그냥 return합니다. git_commit(git.rs:902-911), git_pull(531), git_branch_checkout·git_checkout_remote_branch(509-523)은 모두 pending None으로 보내므로 오류 응답이 화면에 나오지 않습니다. git.rs의 notify_error는 134행 invoke 실패 경로뿐입니다. 연결이 끊길 때는 BrowserEvent::Disconnected{rejected}(browser.rs:28·140)만 나오고 rejected seq를 알리는 코드가 없습니다.

## base-protocol-7 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/src/remote-surfaces-tests.rs:237`
- 제목: 24개 변형 표 검사가 잘못된 OpenWelcome 인자를 기대값으로 고정

### 근거

remote-surfaces-tests.rs:233-242 `Some(("layout_open_tab", json!({"projectId": PROJECT, "kind": "welcome", "title": "Welcome", "target": PANE, "preview": false})))`. 구현(shell.rs:174)이 만든 값을 그대로 단언하며 서버 타입 `TabKind`로 되읽지 않습니다. 같은 파일 256행 `TabWindowTarget`은 `{"kind": "newAuxiliary"}` 객체로 맞게 고정돼 있습니다.

### 실패 시나리오

서버가 거부하는 인자(base-protocol-5)가 검사를 통과해 "명령과 인자 연결" 검사가 계약 위반을 잡지 못함.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

표의 기대 인자를 서버 DTO(`TabKind`, `OpenProjectInSlotRequest` 등)로 역직렬화해 검증합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib 영역_밖_24개

### 반증 검증 사유

remote-surfaces-tests.rs:228-243은 OpenWelcome의 기대 인자로 "kind": "welcome" 문자열을 그대로 고정하고 TabKind로 되읽지 않습니다. 같은 표의 256행 MoveTabToWindow는 {"kind": "newAuxiliary"} 객체로 고정돼 있습니다. 그래서 base-protocol-5의 계약 위반이 이 검사를 통과합니다.

## base-protocol-9 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:91`
- 제목: 팔레트 FileIndex revision이 0으로 고정돼 파일 목록 도착 뒤에도 빈 순위 캐시를 재사용

### 근거

commands.rs:88-94 `FileIndex { root, paths: Some(paths), revision: 0, is_pending: paths.is_empty(), is_refreshing: false }`. command-palette.rs:1132-1139는 `ranking.revision == files.revision && ranking.root == root && ranking.search_term == search_term`이면 이전 `FileRanking`을 그대로 씁니다. 목록 요청은 Files 모드가 열린 뒤에야 나갑니다(commands.rs:80-84 `if palette.observes_files() ... request_project_files`).

### 실패 시나리오

퀵 오픈을 처음 열기 → 첫 프레임에 paths가 비어 빈 순위가 캐시됨 → search_list_files 응답 도착, revision·root·검색어가 같아 캐시 적중 → 목록이 비고 "결과 없음"으로 보임. 글자를 하나 입력해야 목록이 나타납니다. C4 QA 59행은 재조회 없음만 적었습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

응답을 저장할 때마다 프로젝트별 revision을 올려 `FileIndex.revision`에 넘깁니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib command_palette (revision 고정 상태에서 paths만 바뀌는 재현 검사 추가 후)

### 반증 검증 사유

remote commands.rs:88-94는 revision: 0을 고정하고 is_pending: paths.is_empty()로 둡니다. command-palette.rs:1132-1139 file_items는 revision·root·search_term이 같으면 캐시된 FileRanking을 재사용합니다. file_ranking은 clear_listing(544-551)에서만 비워지고, clear_listing은 닫힐 때(533, 568)만 불립니다. listing은 매 프레임 계산됩니다(683). 그래서 첫 프레임의 빈 순위가 응답 뒤에도 쓰이고, is_pending이 false로 바뀌어 noResults가 보입니다(952-956). 데스크톱은 entry.revision을 넘깁니다(native-app/src/command-palette.rs:165).

## base-protocol-10 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2137`
- 제목: 연결 끊김 때 pending_project_files·pending_system_usage를 비우지 않아 퀵 오픈이 영구 로딩

### 근거

browser-editor.rs:2133-2153 Disconnected 분기는 `self.forbidden_responses.clear(); self.preview.disconnected(); self.untitled_writes.clear(); ...`만 하고 두 map은 그대로 둡니다. 2904-2910행 `if self.project_files.contains_key(project) || self.pending_project_files.values().any(|pending| pending == project) { return; }`로 대기 항목이 있으면 다시 요청하지 않습니다.

### 실패 시나리오

퀵 오픈을 연 직후 search_list_files 응답 전에 WebSocket이 끊김 → 재연결 뒤에도 대기 항목이 남아 재요청이 없음 → 그 프로젝트의 퀵 오픈이 새로고침 전까지 "로딩"으로 남음. pending_system_usage 항목도 끊길 때마다 누적됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Disconnected 분기에서 두 map을 비웁니다.

### 확인 명령 제안

cargo check --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline (수정 뒤), 재현은 브라우저 실기

### 반증 검증 사유

browser-editor.rs:2133-2153 Disconnected 분기는 forbidden_responses 등은 비우지만 pending_project_files와 pending_system_usage는 비우지 않습니다. 두 map을 지우는 곳은 응답 처리(2155, 2173)뿐입니다. seq는 재연결 뒤에도 계속 증가하므로(crates/taide-remote-wire/src/client.rs:132-139) 끊길 때 거부된 seq의 응답은 다시 오지 않습니다. 그래서 request_project_files(2903-2911)는 대기 항목 때문에 영구히 재요청하지 않습니다. 이 프로젝트는 project_files에도 없으므로 is_pending이 계속 참이고 '로딩'으로 남습니다.

## base-protocol-11 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-shell-c1.md:105`
- 제목: C1·E3·G2 QA 문서가 코드에 없는 오류 toast와 채널 동작을 있는 것으로 기록

### 근거

rw-shell-c1.md:105 "서버가 나중에 거부한 응답은 대화상자를 되돌리지 못하고 오류 toast만 남깁니다" — 그룹·표시 명령은 `FORBIDDEN_TOAST_COMMANDS`(browser-editor.rs:45-52)에 없어 toast 경로가 없습니다. rw-explorer-search-e3.md:9 "`search_run` 채널 결과를 처리합니다" — base-protocol-1. rw-terminal-agent-g2.md:14 "완료: spawn·attach·write·resize·kill·detach" — base-protocol-3. rw-git-f1.md:95 "오류 표면은 `notify_error`에 맡김" — 응답 오류에서 `notify_error`를 부르는 코드가 git.rs에 없습니다(134행은 invoke 실패만).

### 실패 시나리오

문서를 근거로 실기 항목을 줄이면 그룹 명령 거부, 검색 결과, 새 터미널 출력, Git 실패 알림이 동작하지 않는 채로 넘어갑니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

네 문서의 해당 문장을 실제 코드 상태로 고치고 기능표 remote-* 행의 남은 것에 추가합니다.

### 확인 명령 제안

rg -n "FORBIDDEN_TOAST_COMMANDS|notify_error" native/taide-remote-web/src

### 반증 검증 사유

rw-shell-c1.md:105는 서버가 거부하면 '오류 toast만 남깁니다'라고 적었지만, 그룹·표시 명령은 FORBIDDEN_TOAST_COMMANDS(browser-editor.rs:45-52)에 없고 다른 오류 경로도 없습니다. rw-explorer-search-e3.md:9·47은 search_run 결과를 Streams에 넣는다고 적었지만 base-protocol-1대로 도달하지 않습니다. 60행에 자동 검사가 없다는 말은 있지만 동작 서술 자체는 틀립니다. rw-terminal-agent-g2.md:14 '완료: spawn·attach…'는 base-protocol-3과 어긋납니다. rw-git-f1.md:95 '오류 표면은 notify_error에 맡김'도 틀립니다. git.rs에서 notify_error를 부르는 곳은 134행 invoke 실패뿐이고, 응답 오류는 apply_response(304-309)가 버립니다.

## base-protocol-12 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:772`
- 제목: RevertHead가 git_revert_commit(HEAD) 대신 git_undo_last_commit을 보냄

### 근거

git.rs:770-775 `Intent::RevertHead(project) => state.send(actions, "git_undo_last_commit", json!({"projectId": project}), None)`. 원본 git.commands.ts:17 `revertGitCommit({ projectId, rev: HEAD_REV })`, 데스크톱 native/taide-native-app/src/domains/git.rs:2271-2276 `Command::Revert { project, rev: HEAD.to_owned(), opens_conflict: false }`. 검사 remote-surfaces-tests.rs:1135가 이 매핑을 "원본 인자"로 고정하고 rw-git-f2.md:51도 차이로 적지 않았습니다.

### 실패 시나리오

`git.revertHead`가 원격에서 실행되면 되돌림 커밋을 만드는 대신 마지막 커밋을 취소함(이미 push한 커밋이면 이력이 어긋남). 지금은 commands.rs:334-347 `is_supported`에 `Run::Git`이 없어 팔레트·키맵으로는 도달하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`git_revert_commit`에 `{"projectId", "rev": "HEAD"}`를 보내고 검사 기대값을 고칩니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib revert와_tag

### 반증 검증 사유

git.rs:770-775 RevertHead는 git_undo_last_commit을 보내지만, 원본 git.commands.ts:12·17은 revertGitCommit({rev: 'HEAD'})입니다. 다만 RevertHead를 내는 곳은 command-registry(604행)와 데스크톱 shell_keymap(145-147)뿐이고 git 패널 UI는 이 intent를 내지 않습니다. remote commands.rs:334-347 is_supported에도 Run::Git이 없어 지금 원격에서는 도달하지 않습니다. 그래서 low가 맞습니다.

## base-protocol-13 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:374`
- 제목: 탭 순환이 분할된 레이아웃에서 아무 일도 하지 않음

### 근거

commands.rs:372-375 `let tabs = match &layout.root { PaneNode::Leaf { tabs, .. } => tabs, PaneNode::Split { .. } => return None, };`. 바로 아래 376행은 `active_tab(&layout.root, &layout.focused_pane)`로 포커스 pane을 찾으면서도 탭 목록은 root가 Leaf일 때만 얻습니다. C4 QA 4절에 이 제한이 없습니다.

### 실패 시나리오

편집 영역을 좌우로 분할한 상태에서 다음/이전 탭 단축키 → `cycle_tab`이 None → 탭이 바뀌지 않음.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

root에서 `focused_pane` id의 Leaf를 찾아 그 탭 목록으로 순환합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib remote_commands (Split 레이아웃 재현 검사 추가 후)

### 반증 검증 사유

commands.rs:372-375는 layout.root가 PaneNode::Split이면 바로 None을 돌려줍니다. 376행 active_tab은 focused_pane으로 찾을 수 있는데도 그렇습니다. CycleTab은 is_supported(345)에 들어 있어 원격에서 실행되는 명령입니다. 따라서 분할 레이아웃에서는 탭 순환이 아무 일도 하지 않습니다.

## base-protocol-15 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/web-entry.rs:73`
- 제목: 매 프레임 ShellSnapshot 전체를 두 번 복제

### 근거

web-entry.rs:73 `editor.workbench().snapshot().cloned()`(show)와 101행 같은 호출(raw_input). `ShellSnapshot`은 projects·groups·`layouts: HashMap<ProjectId, ProjectLayout>`(탭별 `view_state` 문자열 포함)를 담습니다(shell.rs:319-327). 터미널 탭은 terminal_agent.rs:219 `ui.ctx().request_repaint()`로 매 프레임 다시 그립니다.

### 실패 시나리오

프로젝트와 탭이 많은 상태에서 터미널 탭을 띄워 둠 → 초당 60회 × 2회의 전체 레이아웃 깊은 복제가 계속 일어나 wasm 단일 스레드에서 프레임 시간이 늘어남.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`ShellState`가 `Rc<ShellSnapshot>`을 보관해 참조 카운트만 올리게 합니다.

### 확인 명령 제안

브라우저 실기에서 터미널 탭 표시 중 performance 프로파일로 `ShellSnapshot::clone` 비중 확인

### 반증 검증 사유

web-entry.rs:73(show)과 101(raw_input)이 매 프레임 editor.workbench().snapshot().cloned()를 부릅니다. 그 대상은 projects·groups·layouts HashMap 전체를 담은 일반 struct입니다(shell.rs:319-327, Rc 아님). 터미널 탭은 terminal_agent.rs:219에서 매 프레임 repaint를 요청합니다. 복제가 일어난다는 사실은 코드로 확인했습니다. 체감 프레임 저하는 측정하지 않았으므로 low로 둡니다. 브라우저 performance 프로파일로 확인해야 합니다.

## shell-1 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:174`
- 제목: 환영 탭 열기가 kind를 문자열 "welcome"으로 보내 서버에서 항상 거부됨

### 근거

shell.rs:172-178 `json!({"projectId": project, "kind": "welcome", "title": "Welcome", ...})`. TabKind는 crates/taide-model/src/layout.rs:41-43 `#[serde(tag = "kind", rename_all = "camelCase")] pub enum TabKind`, 80행 `Welcome` 이므로 올바른 값은 객체 `{"kind":"welcome"}`입니다. 서버는 native/taide-native-app/src/remote-layout.rs:101 `let kind = arg!("kind");`에서 remote-gateway.rs:55-57 `serde_json::from_value(...)`로 TabKind를 역직렬화합니다. 내부 태그 enum은 문자열을 받지 못합니다. 같은 파일 commands.rs:125·160은 `TabKind::File {..}`·`TabKind::Settings`를 serde로 넣어 올바릅니다. 검사 remote-surfaces-tests.rs:228-243은 `"kind": "welcome"` 문자열을 기대값으로 고정해 이 결함을 통과시킵니다.

### 실패 시나리오

원격 브라우저에서 탭 바 메뉴의 '환영 탭 열기'(UI shell.rs:3067-3077 → ShellIntent::OpenWelcome)를 누르면 → layout_open_tab이 `InvalidArgument("kind: invalid type: string ...")`로 거부되고 forbidden_responses 경로로 오류 toast만 뜨며, 환영 탭은 한 번도 열리지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`"kind": TabKind::Welcome`으로 바꾸고, remote-surfaces-tests 기대값을 `json!({"kind":"welcome"})`로 고치거나 기대 인자를 서버 타입으로 역직렬화해 검증합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- remote_layout (args `{"kind":"welcome"}` 문자열로 layout_open_tab을 부르는 사례 추가), 또는 단위 검사 `serde_json::from_value::<TabKind>(json!("welcome")).is_err()`

### 반증 검증 사유

remote-domains/shell.rs:172-178이 kind를 문자열 "welcome"으로 보냅니다. TabKind는 layout.rs:42 #[serde(tag="kind")] 내부 태그 enum이고 Welcome은 80행 단위 변형이라 객체 {"kind":"welcome"}만 받습니다. 서버 remote-layout.rs:101 arg!("kind")는 remote-gateway.rs:55-56 serde_json::from_value로 역직렬화하므로 문자열은 거부됩니다. remote-web의 다른 호출(commands.rs:125/160/176, browser-editor.rs:1963)은 객체 형태입니다. remote-surfaces-tests.rs:237이 문자열을 기대값으로 고정해 결함을 통과시킵니다. 환영 탭 열기는 항상 실패합니다.

## shell-5 (confirmed, medium, overclaim)

- 위치: `native/taide-remote-web/src/browser-editor.rs:45`
- 제목: 그룹·표시·슬롯·닫기·순서 명령의 서버 거부가 아무 표시 없이 버려짐(C1 문서는 toast가 남는다고 기록)

### 근거

browser-editor.rs:45-52 `FORBIDDEN_TOAST_COMMANDS`는 system_reveal_path·system_open_path·layout_move_tab_to_window·project_open·layout_open_tab·layout_close_tab 6개뿐이고, 2448-2458 `invoke`는 이 목록만 seq를 추적합니다. 2154-2296 응답 처리에는 추적되지 않은 seq의 Err를 알리는 경로가 없습니다(browser-workbench.rs:517-550, browser-shell.rs:110-114도 동일). 따라서 project_group_create/rename/set_color/delete/set_members/reorder/open, project_set_display, project_close, project_reorder, project_open_in_slot, ShellMutation 계열의 거부는 무시됩니다. C1 QA 4절 105행은 "서버가 나중에 거부한 응답은 ... 오류 toast만 남깁니다"라고 적었습니다.

### 실패 시나리오

프로젝트를 허용되지 않는 슬롯 위치로 끌어 놓음(서버 remote-projects.rs:169 ensure_slot_placement_allowed 거부) 또는 그룹 이름 변경이 서버에서 거부됨 → 대화상자는 이미 닫혔고(shell.rs:481·506 finish(true)) toast도 없어, 사용자는 아무 일도 일어나지 않은 이유를 알 수 없습니다. 원본은 notifyError toast를 띄웁니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

shell 영역 명령을 FORBIDDEN_TOAST_COMMANDS 같은 추적 집합에 넣거나, 처리되지 않은 Err 응답을 공통으로 Feedback::Ipc로 보내고, 대화상자는 응답을 기다려 finish합니다.

### 확인 명령 제안

remote-web 통합 검사에서 project_group_rename 응답을 Err로 주입하고 feedback/toast가 생기는지 확인

### 반증 검증 사유

browser-editor.rs:45-52 FORBIDDEN_TOAST_COMMANDS는 6개뿐이고 invoke(2448-2458)는 이 집합만 forbidden_responses에 등록합니다. 응답 처리 2154-2296은 추적되지 않은 seq의 Err를 알리는 곳이 없고, browser-workbench.rs:517-550도 마찬가지이며 shell.rs:201-219 response는 pending 읽기만 처리합니다. project_group_*, project_set_display, project_close, project_reorder, project_open_in_slot 등의 서버 거부는 조용히 버려집니다. C1 QA 105행의 '오류 toast만 남깁니다'는 코드와 다릅니다.

## shell-7 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:91`
- 제목: 팔레트 Files 모드가 파일 목록 도착 후에도 빈 결과를 유지함(revision 0 고정으로 ranking 캐시 미무효화)

### 근거

commands.rs:85-94 `FileIndex { root, paths: Some(paths), revision: 0, is_pending: paths.is_empty(), ... }`. command-palette.rs:1132-1139는 `ranking.revision == files.revision && ranking.root == root && ranking.search_term == search_term`이면 캐시를 재사용합니다. 첫 프레임에는 `actions.project_files(project)`가 `&[]`(browser-editor.rs:2925-2930)라 빈 ranking이 revision 0으로 캐시되고, 응답이 와도 revision·root·검색어가 같아 빈 ranking이 그대로 쓰입니다.

### 실패 시나리오

페이지 로드 뒤 처음 ⌘P(빠른 열기)를 열면 → search_list_files 응답이 도착해도 목록은 비어 있고 'palette.noResults'가 보입니다. 글자를 입력해 검색어가 바뀌어야 비로소 결과가 나옵니다. 이미 입력한 상태에서 응답이 와도 다음 키 입력 전까지 비어 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

BrowserEditor가 project_files 갱신마다 증가하는 revision을 노출하고 FileIndex.revision에 넘깁니다.

### 확인 명령 제안

UI 팔레트 검사: 같은 query로 paths=[] 프레임 후 paths=[a,b] 프레임을 revision 0으로 show해 항목 수가 0으로 남는지 확인 (cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib -- command_palette)

### 반증 검증 사유

commands.rs:88-94는 revision을 0으로 고정하고 paths를 Some(&[])로 넘길 수 있습니다. command-palette.rs:949가 Files 모드에서 매 프레임 file_items를 부르고, 1132-1139는 revision, root, search_term이 같으면 캐시를 재사용합니다. file_ranking은 550행에서만 초기화됩니다. 첫 프레임의 빈 ranking이 revision 0으로 캐시되면 search_list_files 응답 뒤에도 같은 키라 빈 결과가 유지되고, 검색어가 바뀌어야 풀립니다. project_files가 이미 채워진 두 번째 열기부터는 정상입니다.

## shell-8 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2903`
- 제목: search_list_files 실패 시 재요청 루프와 오류 toast 반복

### 근거

commands.rs:80-84는 팔레트가 Files 모드인 동안 매 프레임 `actions.request_project_files(project)`를 부릅니다. browser-editor.rs:2903-2922는 `project_files`에 있거나 pending일 때만 건너뛰고, invoke 실패 시 2919-2921에서 매번 `Feedback::Ipc`를 쌓습니다. 응답이 Err이거나 파싱 실패이면 2155-2171에서 pending만 지우고 project_files에 아무것도 넣지 않습니다.

### 실패 시나리오

연결이 끊긴 상태에서 ⌘P를 열어 두면 → 매 프레임 invoke가 실패해 프레임마다 오류 toast가 쌓입니다. 서버가 search_list_files를 거부하는 프로젝트(루트 누락 등)에서는 응답마다 재요청과 toast가 끝없이 반복되고 목록은 계속 'loading'입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

실패를 프로젝트별로 기록해 같은 팔레트 세션에서는 재요청하지 않고, 실패 상태를 FileIndex의 빈 메시지로 표시합니다.

### 확인 명령 제안

remote-web 검사: 닫힌 연결에서 commands::State::show를 여러 프레임 호출해 feedback 개수가 프레임 수만큼 늘어나는지 확인

### 반증 검증 사유

commands.rs:80-84가 Files 모드 동안 매 프레임 request_project_files를 부릅니다. browser-editor.rs:2903-2922는 project_files에 있거나 pending일 때만 건너뛰고, invoke 실패 시 매번 Feedback::Ipc를 쌓습니다(2919-2921). 응답 Err는 2155-2171에서 pending만 제거하고 오류 toast를 쌓되 project_files에는 넣지 않으므로 다음 프레임에 다시 요청합니다. 닫힌 연결이나 서버 거부 상황에서 요청과 toast가 반복됩니다.

## shell-9 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:374`
- 제목: CycleTab이 분할 레이아웃에서 항상 무동작

### 근거

commands.rs:372-375 `let tabs = match &layout.root { PaneNode::Leaf { tabs, .. } => tabs, PaneNode::Split { .. } => return None };`. 데스크톱 shell_keymap.rs:328-331은 `taide_layout::service::find_leaf(root, focused)`로 포커스된 leaf의 탭을 쓰고, 456-461은 `tabs.len() > 1`일 때만 전환합니다. 원격은 탭 1개일 때도 같은 탭으로 ActivateTab을 보냅니다.

### 실패 시나리오

원격에서 분할(⌘\)을 한 번이라도 하면 → 이후 Ctrl+Tab·Ctrl+Shift+Tab과 팔레트의 탭 순환 명령이 아무 일도 하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

focused_pane의 leaf를 찾아 그 탭 목록으로 순환하고, 탭이 2개 이상일 때만 mutation을 보냅니다.

### 확인 명령 제안

remote-web 검사: Split 루트 snapshot으로 commands::State::execute("tab-cycle-next")가 layout_activate_tab을 보내는지 확인

### 반증 검증 사유

commands.rs:372-375에서 cycle_tab은 layout.root가 PaneNode::Split이면 None을 반환해 ActivateTab을 보내지 않습니다. 포커스된 leaf를 찾는 처리가 없어 분할 뒤에는 Ctrl+Tab과 팔레트의 탭 순환이 모두 무동작입니다.

## git-1 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:770`
- 제목: RevertHead가 revert 커밋 대신 git_undo_last_commit(reset --soft HEAD~1)을 보내고, 테스트가 이를 '원본 인자'로 고정함

### 근거

원격 git.rs:770-775 `Intent::RevertHead(project) => state.send(actions, "git_undo_last_commit", ...)`. 원본 TS src/entities/git/git.commands.ts:14-17 `revertGitCommit({ projectId, rev: HEAD_REV })`. 데스크톱 domains/git.rs:2271-2276 `Command::Revert { rev: HEAD.to_owned(), opens_conflict: false }`. 서버 crates/taide-git/src/service.rs:248-249 `undo_last_commit` = `run_git(..., ["reset", "--soft", "HEAD~1"])`. 테스트 remote-surfaces-tests.rs:1099,1110,1135 `fn revert와_tag는_원본_인자로_보낸다` 안에서 `("git_undo_last_commit".into(), ...)`를 단언함. QA f2 §2도 '되돌리기' 근거로 git_undo_last_commit을 적음.

### 실패 시나리오

원격에서 git.revertHead(명령 팔레트·키맵에 연결된 뒤)를 실행 → 데스크톱/TS는 HEAD를 되돌리는 새 커밋을 만들지만, 원격은 HEAD 커밋을 지우고 변경을 index에 남깁니다(이력 재작성). 이미 push한 커밋이면 로컬 브랜치가 원격과 갈라지고, merge 커밋이면 첫 부모로 돌아가 merge 자체가 사라집니다. 성공/충돌 toast도 없습니다. 테스트가 이 동작을 '원본 인자'로 고정해서 회귀로 잡히지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

RevertHead를 `git_revert_commit`(`{projectId, rev:"HEAD"}`)로 보내고, 응답의 conflicted로 revertSuccess/revertConflict toast를 띄웁니다. 테스트 기대값도 고칩니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- revert와_tag

### 반증 검증 사유

remote-domains/git.rs:770-775가 RevertHead를 git_undo_last_commit으로 보내는 것을 직접 확인했습니다. 원본 src/entities/git/git.commands.ts:12-17은 revertGitCommit({rev:'HEAD'}), 데스크톱 native-app/src/domains/git.rs:2271-2276도 Command::Revert{rev:HEAD}입니다. 서버 undo_last_commit은 reset --soft HEAD~1이라 의미가 다릅니다. remote-surfaces-tests.rs:1135가 이를 원본 인자로 고정하고 f2 QA 문서 20·51행도 같은 오해를 적었습니다. 다만 remote-domains/commands.rs는 Run::Git을 처리하지 않아 지금은 사용자가 RevertHead를 발생시킬 경로가 없습니다. 연결 전 잠복 결함이라 high에서 medium으로 낮춥니다.

## git-2 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:307`
- 제목: 모든 Git 서버 오류 응답을 조용히 버림: mutation 실패 toast 없음, status 오류(비저장소)를 기록하지 않음

### 근거

git.rs:304-309 `let Some((kind, project)) = self.pending.remove(&seq) else { return; }; let Ok(ResponsePayload::Json(value)) = result else { return; };`. git_commit·git_stage·git_discard·git_branch_checkout·git_pull·git_stash_*·git_tag_create·git_revert_commit·git_stage_lines는 `send(..., None)`이라 응답을 아예 보지 않습니다(454-465, 509-550, 691-705, 764-826, 894-912). git.rs:128-135의 `notify_error`는 invoke가 동기로 실패할 때만 부릅니다. browser-editor.rs:45-52 `FORBIDDEN_TOAST_COMMANDS`에는 Git 명령이 없습니다. 데스크톱 domains/git.rs:1612·1639·1659·1727은 실패마다 `toasts.ipc_error`를 띄웁니다. QA f1 §7은 '오류 표면은 notify_error에 맡김'이라고 적었습니다.

### 실패 시나리오

원격에서 커밋할 때 서버가 pre-commit hook 실패나 ident 미설정으로 Err 응답 → 사용자에게 아무 표시가 없고 draft만 남습니다. 비저장소 프로젝트에서 git_status가 Err → status가 기록되지 않아 View.status가 영원히 None(로딩)으로 남고, '저장소 아님/초기화' 화면에 도달할 수 없습니다. 지금 닿는 경로인 탭 메뉴 File History의 git_file_log 실패도 무표시입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

응답이 Err면 AppError로 역직렬화해 notify_error를 부릅니다. mutation도 pending 종류로 추적해 실패를 표시합니다. Status는 Result로 저장합니다.

### 확인 명령 제안

host 테스트 추가: git_commit 뒤 `response(seq, Err(json!(...)))`에 Recorder.errors가 늘어나는지 단언. cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline

### 반증 검증 사유

git.rs:304-309는 pending이 없거나 Err 응답이면 조용히 return합니다. mutation 대부분은 pending=None으로 보냅니다(454-465, 509-550, 691-705, 764-826, 894-912). browser-editor.rs:45-52 FORBIDDEN_TOAST_COMMANDS에 Git 명령이 없고 2202-2211의 오류 toast는 그 집합에만 적용됩니다. notify_error는 git.rs:134의 invoke 동기 실패에서만 호출됩니다. f1 QA 95행의 '오류 표면은 notify_error에 맡김'은 서버 Err 응답에는 해당하지 않습니다. status Err를 저장하지 않으므로 git-scm.rs:684-686의 Some(Err)(비저장소 화면)에도 도달할 수 없습니다. 지금 원격에는 SCM 뷰 렌더가 없어 사용자 영향은 연결 후에 나타납니다.

## explorer-search-9 (confirmed, medium, rule-bypass)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:433`
- 제목: 파일 조작·트리 명령 실패를 삼킴: 서버 거부를 무시하고 invoke 오류는 아무도 읽지 않는 errors에만 쌓음

### 근거

explorer-ui.rs:497-500 `Pending::Delete { .. } | Pending::Create { .. } | Pending::Rename { .. } | Pending::Paste { .. } => {}`는 Err 응답을 그냥 버립니다. :433-438 `failed()`는 `self.errors.push(format!("{error:?}"))`만 하고, :551 `take_errors`를 부르는 곳은 remote-web 어디에도 없습니다(rg 결과 정의만). 원본 use-explorer-entry-crud는 `notifyError`로 알리고, 데스크톱은 create_finished/rename_finished에 Err(message)를 넘겨 draft에 오류를 보여 줍니다(domains/explorer_search.rs:1483·1505).

### 실패 시나리오

원격에서 이미 있는 이름으로 이름 변경, 권한 없는 폴더에 만들기, 삭제 실패 → 서버가 Localized 오류로 거부 → toast도 draft 오류 표시도 없습니다(draft는 3번 결함 때문에 pending으로 굳음). 연결이 끊긴 동안에는 매 프레임 실패한 tree_rows 오류가 errors Vec에 쌓여 끝없이 커집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Err 응답을 `RemoteActions::notify_error`/feedback으로 올리고 draft에 되돌리세요. take_errors를 browser-editor feedback 수집에 연결하세요.

### 확인 명령 제안

Create pending에 Err 응답을 넣고 feedback/toast 하나와 draft error 설정을 단언하는 검사

### 반증 검증 사유

explorer-ui.rs:497-500은 Delete/Create/Rename/Paste의 Err 응답을 아무 처리 없이 버립니다. failed()(433-438)는 errors에만 push하고, take_errors(551)는 정의뿐 호출처가 없습니다(rg 확인). 따라서 서버 거부는 toast도 draft 오류도 나오지 않습니다. 데스크톱은 create_finished/rename_finished에 Err를 넘깁니다. 연결 끊김 중 begin()의 Rows 재요청이 실패해 errors가 계속 쌓이는 것도 코드상 가능합니다.

## test-quality-13 (confirmed, low, rule-bypass)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1394`
- 제목: workbench.invoke 결과를 let _ 로 삼키는 곳이 12곳이며 상태는 이미 진행한 뒤라 전송 실패가 복구되지 않음

### 근거

browser-editor.rs 1168, 1226, 1272, 1281, 1432, 1911, 1940, 1968, 2141, 2251 등에서 `let _ = self.workbench.invoke(..)` 를 씁니다. 1163-1169 는 lsp.open_document/change_document 가 상태(문서 version, 열림 표시)를 먼저 올린 뒤 invoke 오류를 버립니다. 1394-1433 prune_mirrors_once 는 pruned_mirror_projects.extend(newly_pruned) 로 '한 번 실행'을 먼저 기록하고 invoke 결과를 버립니다. 이 집합은 재연결 때 비워지지 않습니다(reconnect 2067-2075). editor.rs 2174 도 `let _ = AiState::submit_inline_edit(..)` 로 EditorError 를 버리고 395행에 `let _ = cursor;` 군더더기가 있습니다.

### 실패 시나리오

연결이 끊긴 순간 prune 호출이 실패하면 이번 세션에서 해당 프로젝트의 미러 정리가 다시 시도되지 않아 닫은 탭의 미러가 서버에 남습니다. didChange 전송이 실패해도 같은 revision 에서는 재전송되지 않고 다음 편집에서야 전체 본문이 갱신됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

성공했을 때만 pruned 에 기록하고 실패는 Feedback 으로 알리며 LSP 상태 전이는 전송 성공 뒤에 확정합니다.

### 확인 명령 제안

invoke 가 Err 를 돌려주는 가짜 workbench 로 prune_mirrors_once 를 부른 뒤 재연결 후 다시 호출되는지 단언합니다.

### 반증 검증 사유

browser-editor.rs 1168, 1226, 1272, 1281, 1432, 1911, 1940, 1968, 2141, 2251, 2960 에서 `let _ = self.workbench.invoke(..)` 를 확인했습니다. prune_mirrors_once(1394-1434)는 1430 에서 pruned_mirror_projects 에 먼저 기록한 뒤 invoke 결과를 버립니다. reconnect(2067-2075)는 이 집합을 비우지 않아, 전송이 실패하면 세션 안에서 다시 시도하지 않습니다. editor.rs:395 `let _ = cursor;` 와 2174 `let _ = AiState::submit_inline_edit(..)` 도 있습니다.
