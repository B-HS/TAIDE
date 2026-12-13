# rw-fix-git / git: 원격 Git

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 12건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## git-3 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:397`
- 제목: AI 커밋 메시지: sanitize·빈 응답 처리·오래된 응답 차단·취소 토글·실패/성공 toast가 모두 없음

### 근거

git.rs:397-402 `if let Ok(response) = ... && let Some(text) = response.text { self.drafts.insert((project, slot), text); }`: 원문을 그대로 넣고 requestId를 비교하지 않습니다. git.rs:652-669는 누를 때마다 새 체인을 시작하고 ai_request_cancel도 보내지 않으며, id는 `remote-{slot}-{next_request}`(페이지를 다시 열면 0부터)입니다. 데스크톱 domains/git.rs:1798-1807은 생성 중 클릭을 취소로 처리하고, 1834 `commit.finish(request_id)`로 최신 요청만 받고, 1867 `sanitize(&text)`, 1868-1873에서 빈 결과 오류 toast, 1855-1863 실패 toast, 1878-1886 notices toast를 띄웁니다. UI git-commit.rs:209 `pub fn sanitize`는 원격에서 쓰이지 않습니다. 서버(taide-runtime ai_actions)에는 sanitize가 없습니다.

### 실패 시나리오

(1) 모델이 "```\nfeat: x\n```"나 따옴표로 감싼 답을 주면 그 펜스·따옴표가 그대로 draft에 들어가 커밋 메시지가 됩니다. (2) text가 ""이면 사용자가 쓰던 draft가 빈 문자열로 덮입니다. (3) 생성 버튼을 두 번 누르면 요청 두 개가 돌고, 늦게 도착한 응답이 이깁니다. 응답이 오기 전에 사용자가 고친 draft도 덮입니다. (4) 실패해도 아무 표시가 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

slot별 진행 중 요청(id, project)을 두고, 응답의 requestId가 일치할 때만 `git_commit::sanitize` 결과를 쓰고 빈 결과는 오류로 처리합니다. 재클릭은 ai_request_cancel로 처리하고, id는 uuid로 만듭니다.

### 확인 명령 제안

host 테스트: 응답 text를 "```\nfeat: g\n```"로 주고 git_commit message가 "feat: g"인지, requestId가 다른 응답은 무시되는지 단언

### 반증 검증 사유

git.rs:397-402는 response.text를 sanitize 없이 draft에 넣고 requestId를 비교하지 않습니다. 빈 문자열이어도 덮어쓰고 실패·성공 표시도 없습니다. 652-669는 매번 새 체인을 시작하며 ai_request_cancel을 보내지 않고, id는 next_request 카운터로 만듭니다. 데스크톱 domains/git.rs:1798-1807(취소 토글), 1834(finish), 1867-1873(sanitize·빈 결과 toast), 1855-1863(실패 toast)과 차이가 납니다. git-commit.rs:209 sanitize 외에 서버 쪽 sanitize는 grep으로 찾지 못했습니다. 현재 원격 UI에서 GenerateCommitMessage를 내는 경로는 없어 잠복 결함입니다.

## git-4 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:719`
- 제목: 커밋 diff 조립 오류: 부모 없는 커밋은 같은 rev끼리 비교하고, 추가·삭제 파일은 한쪽 NotFound로 영원히 완성되지 않음

### 근거

git.rs:717-721 `let original_rev = parent_rev.unwrap_or_else(|| rev.clone()); state.request_show_file(..., original_rev, original_path, true); state.request_show_file(..., rev, path, false);`. git.rs:261-281 `store_diff_part`는 두 쪽이 모두 Ok일 때만 DiffSides를 만듭니다. 실패 응답은 git.rs:307에서 버립니다. 데스크톱 domains/git.rs:454-470은 `Err(error) if error.kind() == NotFound => Ok(String::new())`로 처리하고 `parent: None => String::new()`입니다. UI git-commit-detail.rs `file_tab`은 루트 커밋에서 parent_rev를 None으로 만듭니다.

### 실패 시나리오

루트 커밋의 파일을 열면 원본과 수정본이 모두 같은 rev 내용이라 diff가 비어 보입니다(원본은 전부 추가로 표시). 커밋에서 새로 추가한 파일은 부모 rev의 git_show_file이 NotFound, 삭제한 파일은 rev 쪽이 NotFound → diff_parts가 반쪽만 남아 diff가 영원히 표시되지 않습니다. QA f2 §7은 '실패 표면을 정해야 한다'고만 적었고, NotFound를 빈 내용으로 보는 원본 규칙과 parent None 처리는 차이로 기록하지 않았습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

parent_rev가 None이면 원본 쪽을 ""로 바로 채우고, ShowOriginal/ShowModified의 NotFound 오류는 빈 문자열로 저장합니다.

### 확인 명령 제안

host 테스트: rev만 있고 parent_rev None인 DiffShown이 git_show_file을 한 번만 보내고 original이 ""인지, ShowOriginal에 NotFound Err를 주면 diff_sides가 채워지는지 단언

### 반증 검증 사유

git.rs:717-721은 parent_rev가 None이면 rev를 original_rev로 써서 같은 rev를 두 번 읽습니다. 데스크톱 domains/git.rs:467-470은 parent None이면 빈 문자열을 씁니다. 서버 show_file(service.rs:280-282)은 경로가 트리에 없으면 NotFound를 돌려주는데, 원격은 git.rs:307에서 Err를 버리고 store_diff_part(261-281)는 양쪽이 모두 Some일 때만 DiffSides를 만듭니다. 그래서 추가·삭제 파일 diff는 완성되지 않습니다. 데스크톱 454-465는 NotFound를 빈 문자열로 처리합니다. git-commit-detail.rs:66의 parent_rev는 commit.parents.first()라 루트 커밋은 None입니다.

## git-5 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:427`
- 제목: Shown/DiffShown이 디스패치될 때마다 네트워크 요청을 보냄: 공유 intent 계약상 매 프레임 발생

### 근거

git.rs:427-437 `Intent::Shown`은 매번 git_status, git_branches, git_log, git_tags 네 개를 보냅니다. git.rs:706-731 `DiffShown`은 매번 git_diff_file(+git_diff_staged_text) 또는 git_show_file 두 개를 보냅니다. 계약: intents/git.rs:121 `/// A diff tab drew this frame (its DiffPane is mounted), keeping its reads observed.` 데스크톱 domains/git.rs:3320은 show_git_view가 그릴 때마다 `Intent::Shown`을 push하고, 1936-1966·2163-2185는 `cache.observe`로 중복을 걸러 냅니다.

### 실패 시나리오

사이드바와 diff 표시를 데스크톱과 같은 방식(그릴 때마다 Shown/DiffShown)으로 붙이면 60fps에서 Git 뷰 하나가 초당 약 240개, diff 탭 하나가 초당 60~120개 요청을 서버로 보냅니다. git_status는 서버 worker를 계속 점유하고, 응답 순서가 뒤바뀌면 상태가 흔들립니다. QA f2 §7은 '이벤트·재표시가 겹치면 중복'이라고만 적어 프레임 단위 계약을 놓쳤습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

프로젝트·키별 in-flight 표시와 신선도 시각을 두고 observe 방식으로 바꿉니다. 이미 요청 중이거나 아직 신선하면 보내지 않습니다.

### 확인 명령 제안

host 테스트: 같은 Shown을 두 번 디스패치해도 recorder.calls가 4개인지 단언

### 반증 검증 사유

git.rs:427-437 Shown은 호출마다 요청 4개를, 706-731 DiffShown은 호출마다 읽기를 보내며 중복 방지가 없습니다. 데스크톱은 domains/git.rs:3320에서 그릴 때마다 Shown을 push하고 1944의 cache.observe로 걸러 냅니다. 다만 Shown·DiffShown을 push하는 곳은 native-app/src/domains/git.rs(2977, 3320)뿐이고 taide-native-ui와 remote-web에는 발생원이 없습니다. 지금 원격에서는 도달하지 않는 잠복 문제라 medium에서 low로 낮춥니다.

## git-6 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:254`
- 제목: Git 이벤트 무효화 범위가 원본보다 좁음: status-changed는 status만, refs-changed는 branches만, fs:changed는 무시

### 근거

git.rs:254-258 `"git:status-changed" => self.request_status(...)`, `"git:refs-changed" => self.request_branches(...)`, 그 밖은 `_ => {}`. 원본 src/app/providers/ipc-sync-provider.tsx:399-411은 두 이벤트 모두 `QUERY_KEY.GIT.PROJECT(projectId)` 전체(log, tags, file log, diff, stash, remotes 등 rev-immutable 제외)를 무효화하고, 약 500행 근처의 fs:changed도 Git 무효화를 대신합니다. QA f1 §2와 f2 §2는 이를 '설계'로만 적고 원본과의 차이로 기록하지 않았습니다.

### 실패 시나리오

원격에서 커밋·revert·태그 생성/삭제 뒤 → status와 branch만 갱신되고 log·tags 캐시는 Shown이 다시 올 때까지 옛 상태입니다(그래프에 새 커밋이 나오지 않고, 삭제한 태그 배지가 남음). hunk 스테이징 뒤 열린 diff_sides와 diff_staged_text도 갱신되지 않습니다. 원격 편집기로 파일을 저장해 worktree만 바뀌면(.git 변화 없음) git:* 이벤트가 오지 않아 status가 계속 낡습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

두 이벤트 모두에서 해당 프로젝트의 status, branches, log, tags, file_logs, 열린 diff를 다시 읽거나 '낡음' 표시를 하고, fs:changed도 status 재조회 트리거로 씁니다.

### 확인 명령 제안

host 테스트: git:refs-changed 이벤트 뒤 git_log와 git_tags 요청이 나가는지 단언

### 반증 검증 사유

git.rs:254-258은 status-changed에서 status만, refs-changed에서 branches만 다시 읽고 나머지는 무시합니다. 원본 ipc-sync-provider.tsx:399-411은 두 이벤트 모두 QUERY_KEY.GIT.PROJECT(projectId) 전체(변경 가능한 범위)를 무효화하고, 531-533은 fs:changed에서도 GIT.STATUS와 GIT.PROJECT를 무효화합니다. 원격은 log·tags·열린 diff를 다시 읽지 않고 fs:changed도 받지 않습니다. 이 차이는 QA 문서에 기록되어 있지 않습니다.

## git-7 (confirmed, medium, unwired)

- 위치: `native/taide-remote-web/src/web-entry.rs:81`
- 제목: 원격 branch 캐시가 화면 어디에도 그려지지 않고, 초기 git_status 요청도 없음

### 근거

web-entry.rs:78-82 `NativeShell { scope: WindowScope::Main, colors, has_title_bar: false }`. shell.rs:1072-1074 `if !self.has_title_bar { return rect; }`. `surfaces.branch(...)`를 쓰는 곳은 shell.rs:554·688의 title_bar 인자뿐입니다. remote-surfaces.rs:813-817 `GitSurfaces::branch`. git_status/git_branches는 git.rs:255-256(이벤트)과 432-433(Shown, 원격 진입점에서는 발생하지 않음)에서만 요청합니다. remote-surfaces.rs:664에서 탐색기 decorations는 None입니다. QA f1 §6은 '실제 원격 페이지에서 Git 제목줄 브랜치가 status/refs 이벤트 뒤 갱신되는지'를 실기 항목으로 남겼고, 기능표 remote-git-1은 'GitSurfaces::branch에 반영'이라고 적었습니다.

### 실패 시나리오

브라우저로 원격 접속 → 제목줄이 그려지지 않으니 브랜치가 보이지 않습니다. 접속 직후에는 git 이벤트가 올 때까지 git_status도 부르지 않습니다. F1에서 원격 화면에 보인다고 가정한 유일한 결과(branch)가 실제 진입점에서는 쓰이지 않고, QA가 남긴 실기 항목은 지금 구조로는 확인할 방법이 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

원격 셸에 branch를 표시할 위치(상태바 등)를 정하거나 has_title_bar 결정을 문서에 기록합니다. 프로젝트 열림/연결 시 git_status를 한 번 부릅니다.

### 확인 명령 제안

grep -n "has_title_bar" native/taide-remote-web/src/web-entry.rs, 그리고 remote host에서 NativeShell 1프레임 렌더 후 accesskit 트리에 branch 텍스트가 있는지 확인하는 테스트

### 반증 검증 사유

web-entry.rs:78-82는 has_title_bar:false이고, shell.rs:1072-1074는 그 경우 title_bar가 바로 return합니다. surfaces.branch(...)의 호출처는 shell.rs:554·688뿐이고 둘 다 title_bar 인자로만 쓰입니다. 원격 branch 캐시는 그려지지 않습니다. git_status/git_branches 요청은 git.rs의 이벤트 핸들러와 Shown에서만 나가는데 Shown 발생원이 원격에 없습니다. f1 QA 89행이 실기 항목으로 남긴 '제목줄 브랜치 갱신'은 현재 구조에서는 확인할 수 없습니다.

## git-8 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-surfaces-tests.rs:932`
- 제목: 선택 스테이징 테스트가 대역 반환값만 확인: 실제 줄 번호·개행 계산(BrowserEditor::git_stage_selection)은 검사 0개

### 근거

remote-surfaces-tests.rs:81-88 Recorder의 `git_stage_selection`은 pane과 tab이 맞으면 고정값 `(project(), "/synthetic/a.txt".into(), 2, 4)`를 돌려줍니다. 932-955 테스트는 그 2와 4가 json에 실리는지만 단언합니다. 957-970 `선택이_없으면_stage_selection은_무동작이다`는 `pane: PaneId("other")`로 대역 조건을 어긋나게 할 뿐 빈 선택을 만들지 않습니다. 실제 로직 browser-editor.rs:2544-2579(byte_to_line, 줄 시작에서 끝나는 선택 제외)를 부르는 테스트는 remote-web에 없습니다(grep 결과 정의와 대역뿐). 1043-1096 AI 테스트도 보낸 requestId를 그대로 돌려줄 뿐이고, 구현은 requestId를 비교하지 않습니다(git.rs:397-402).

### 실패 시나리오

git_stage_selection의 줄 번호가 하나 밀리거나, 다음 줄 첫 칸에서 끝나는 선택에서 그 줄을 빼는 처리가 깨져도 host 테스트 74개는 모두 통과합니다. QA f2의 'StageSelection ... host 검사'는 핵심 계산을 검증하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

BrowserEditor에 문서와 선택(여러 줄, 다음 줄 0열에서 끝남, 마지막 줄, 빈 선택)을 만들어 git_stage_selection의 (start, end)를 단언하는 테스트를 추가합니다. 빈 선택 테스트 이름과 조건을 맞춥니다.

### 확인 명령 제안

grep -rn "git_stage_selection" native/taide-remote-web/src --include=*tests*.rs

### 반증 검증 사유

remote-surfaces-tests.rs:81-88의 대역 git_stage_selection은 pane·tab이 맞으면 고정값 (2, 4)를 돌려줍니다. 932-955는 그 값이 json에 실리는지만 확인하고, 957-970은 pane을 다르게 줘서 None을 만들 뿐 빈 선택을 만들지 않습니다. grep 결과 git_stage_selection은 browser-editor.rs:2544 정의, remote-surfaces.rs:126 선언, 대역, git.rs:692 호출뿐입니다. byte_to_line과 줄 끝 선택 처리(2572-2577)를 직접 검증하는 테스트는 없습니다. 테스트 공백이라 low로 조정합니다.

## git-9 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:691`
- 제목: StageSelection이 충돌 파일 보호를 빠뜨림

### 근거

git.rs:691-705는 `actions.git_stage_selection(&pane, &tab)` 결과로 곧바로 git_stage_lines를 보냅니다. browser-editor.rs:2544-2579에도 충돌 검사가 없습니다. 데스크톱 git-editor.rs:280-289 `/// ... a conflicted file is left alone.` `if self.git_state.is_conflicted(&project, &path) { return; }`. 서버 service.rs:813-829 stage_lines에도 충돌 검사가 없습니다. 원격 State는 status 캐시(is_conflicted)를 이미 들고 있습니다.

### 실패 시나리오

충돌 중인 파일에서 줄을 선택하고 Stage Selection 실행 → 데스크톱은 무동작이지만, 원격은 충돌 stage가 있는 index에 부분 patch를 적용하려 합니다. 실패하면 오류도 조용히 버려지고(git-2), 성공하면 충돌 표시 줄이 스테이징될 수 있습니다. QA f2 §5에는 이 차이가 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

status 캐시에서 abs_path가 같고 is_conflicted인 행이 있으면 보내지 않습니다.

### 확인 명령 제안

host 테스트: status에 is_conflicted 행을 넣고 StageSelection이 무동작인지 단언

### 반증 검증 사유

git.rs:691-705와 browser-editor.rs:2544-2579에는 충돌 파일 검사가 없습니다. 데스크톱 git-editor.rs:287-289는 is_conflicted면 return하고, 서버 stage_lines(service.rs:813-829)에도 충돌 검사가 없습니다. f2 QA 문서에는 이 차이가 없습니다. 문서 85행은 빈 선택의 gutter hunk 스테이징만 미구현으로 적었습니다.

## git-10 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:594`
- 제목: SelectCommit이 선택 토글을 하지 않음

### 근거

git.rs:594-599는 `state.selected_commit.insert((project.clone(), slot), commit.clone()); if let Some(rev) = &commit { state.request_commit_files(...) }`로 항상 덮어씁니다. 계약 intents/git.rs:149-150 '... or clears the selection when that commit is already selected'. UI git-scm.rs:377-378 `commit.filter(|commit| panel.selected_commit.as_ref() != Some(commit))`. git-graph.rs:434-438은 클릭 때마다 `Some(commit.id)`를 보냅니다.

### 실패 시나리오

그래프에서 이미 선택한 커밋을 다시 누르면 데스크톱은 상세 패널을 닫지만, 원격은 선택을 유지하고 git_commit_files를 또 요청합니다. 테스트(752-788)는 토글을 검증하지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

기존 선택과 같으면 None으로 바꾸고 요청하지 않습니다.

### 확인 명령 제안

host 테스트: 같은 SelectCommit을 두 번 보내 selected_commit이 None이 되는지 단언

### 반증 검증 사유

선택 토글은 공유 UI가 아니라 호스트 패널 상태에서 처리됩니다. git-scm.rs:377-378의 select_commit이 이미 선택된 커밋이면 None으로 만들고, git-graph.rs:434와 git-commit-detail.rs:180은 매번 Some(id)를 보냅니다. 원격 git.rs:594-599는 항상 덮어쓰고 git_commit_files를 다시 요청합니다. 계약 문서(intents/git.rs:149-150)와 다릅니다.

## git-11 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:914`
- 제목: 섹션 접힘·그래프 높이 설정을 읽지도 저장하지도 않음

### 근거

git.rs:914-916 `fn empty() -> Collapsed { Collapsed::from_ids(&[]) }`를 ShowView/Shown/ToggleSection(423-446)의 초기값으로 씁니다. ToggleSection은 저장하지 않고, Graph를 토글할 때 높이도 초기화하지 않습니다. ResizeGraph(611-618)는 높이만 저장하고 None일 때 접지 않으며 git_graph_panel_size_px도 저장하지 않습니다. 데스크톱 domains/git.rs:1933-1935·1974-1983·2348-2359는 `git_sections_collapsed` 설정을 읽고 PatchSettings로 저장하고, UI git-scm.rs:310-312·463-482가 높이 초기화와 접힘 전환을 합니다.

### 실패 시나리오

사용자가 데스크톱에서 Staged 섹션을 접어 두었어도 원격은 모두 펼친 채 시작합니다. 원격에서 접거나 그래프를 끌어 접어도 설정에 남지 않고, 접힘 상태도 바뀌지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

snapshot 설정의 git_sections_collapsed로 초기화하고, 토글과 리사이즈 때 settings patch 명령을 보냅니다.

### 확인 명령 제안

host 테스트: ToggleSection 뒤 settings patch 호출이 나가는지 단언

### 반증 검증 사유

git.rs:914-916의 empty()가 Collapsed 초기값이고 ToggleSection(438-446)·ResizeGraph(611-618)는 설정을 patch하지 않습니다. 데스크톱 domains/git.rs:1933-1935는 git_sections_collapsed로 초기화하고 1975-1983은 PatchSettings로 저장합니다. remote-web src 전체에서 git_sections_collapsed와 git_graph_panel_size_px를 grep해도 결과가 없습니다.

## git-12 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:894`
- 제목: 진행 중 상태와 중복 방지가 없음: commit·init·sync·tag 생성·AI를 연속으로 보내고, 태그 대화상자는 응답 전에 닫힘

### 근거

git.rs:894-912 commit, 447-453 Init, 530-532 Sync, 652-669 GenerateCommitMessage 모두 in-flight 집합이 없습니다. git.rs:798-803 CreateTag는 열린 대화상자가 없어도 `unwrap_or_else(|| "HEAD".into())`로 보내고, 보내기 전에 `tag_target.remove`를 합니다. 데스크톱은 domains/git.rs:1784 `committing.insert`, 1987 `initializing.insert`, 2098 `syncing.insert`, 2327 `begin_tag`(is_pending, 대화상자 필수), 1626-1628 `finish_tag`(실패하면 대화상자 유지)로 막습니다. UI View는 is_committing/is_generating/is_syncing/is_initializing을 요구하지만 원격 State에는 그 값이 없습니다.

### 실패 시나리오

Mod+Enter를 빠르게 두 번 누르면 git_commit이 두 번 나가고, 두 번째는 'nothing to commit'으로 조용히 실패합니다. 태그 생성이 실패하면(이미 있는 이름) 대화상자는 이미 닫혔고 오류도 표시되지 않습니다. 진행 표시(spinner)도 줄 수 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

committing, initializing, syncing, tag_pending, generating을 State에 두고 응답(pending 추적)에서 해제합니다. CreateTag는 열린 대화상자가 있을 때만 보냅니다.

### 확인 명령 제안

host 테스트: RequestCommit을 두 번 보내도 git_commit이 한 번인지 단언

### 반증 검증 사유

git.rs:894-912 commit, 447-453 Init, 530-532 Sync, 652-669 GenerateCommitMessage에는 진행 중 집합이 없고 State(35-67행 부근)에도 해당 필드가 없습니다. 792-803 CreateTag는 열린 대화상자가 없어도 HEAD로 보내고, 응답을 보기 전에 tag_target을 제거합니다. 데스크톱은 committing·initializing·syncing으로 중복을 막습니다(domains/git.rs:1784, 1987 등). 실패 시 대화상자 유지 여부와 중복 방지는 코드로 확인했고, 중복 호출의 최종 영향은 서버 응답에 달려 있습니다.

## git-13 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/git.rs:315`
- 제목: 늦게 온 status 응답이 새 상태를 덮고, detached HEAD에서 branch가 지워지지 않으며, 연결이 끊겨도 pending이 남음

### 근거

git.rs:311-319는 응답 순서와 상관없이 `self.status.insert(project, status)`를 하고, `if let Some(branch) = &status.branch { self.branch.insert(...) }`라 branch가 None이면 이전 값이 남습니다. 320-327 Branches도 is_head가 없으면 그대로입니다. web-entry.rs:52-61 consume은 Frame Event/Response만 git에 넘기고 Disconnected는 넘기지 않아, git.rs:67 `pending`이 정리되지 않습니다.

### 실패 시나리오

status 이벤트 두 번으로 git_status A, B가 나가고 B 응답이 먼저 온 뒤 A가 오면 → 옛 A가 최종 status가 됩니다. detached HEAD로 checkout하면 branch 캐시는 이전 브랜치 이름을 계속 돌려줍니다. 끊긴 동안 나간 요청의 pending 항목은 끝까지 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

프로젝트별 최신 요청 seq만 반영하고, status.branch가 None이면 branch를 지웁니다. Disconnected에서 pending과 진행 상태를 비웁니다.

### 확인 명령 제안

host 테스트: seq 2 응답을 먼저 주고 seq 1 응답을 나중에 줘도 status가 seq 2 값인지 단언

### 반증 검증 사유

git.rs:311-319는 응답 순서나 최신 seq를 확인하지 않고 status를 덮어씁니다. status.branch가 None이면 기존 branch를 지우지 않으며, 320-327 Branches도 is_head가 없으면 그대로 둡니다. web-entry.rs:52-61 consume은 Frame Event/Response만 git에 넘기고 BrowserEvent::Disconnected는 넘기지 않아 pending이 정리되지 않습니다(browser-editor.rs:2133-2152는 다른 상태만 정리). 응답이 순서가 바뀌어 도착하는 시나리오는 서버 동시 처리 여부에 달려 있어 확신은 낮고, branch 미삭제와 pending 누수는 코드로 확인했습니다.

## git-14 (confirmed, low, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-git-f2.md:78`
- 제목: QA 문서가 코드에 없는 상태 보관과 오류 처리를 적음

### 근거

f2 §5 78행 'RevertClaudeDiff·ClaudeDiffShown과 compare diff(파일 대 파일)는 ... 상태/캐시만 남깁니다', §3.2 'compare_with(파일 대 파일)는 서버 Git 읽기가 없어 저장만 합니다'. 실제 git.rs:827-834에서 `Intent::ClaudeDiffShown {..} | Intent::RevertClaudeDiff {..} ... => {}`로 아무것도 저장하지 않고, 716-732의 compare_with 경로는 side-by-side 기본값 말고 저장하는 것이 없습니다. f1 §7 '오류 표면은 notify_error에 맡김'도 서버 오류 응답에는 맞지 않습니다(git-2). f2 §2는 git_undo_last_commit을 원본 되돌리기 근거로 적었습니다(git-1).

### 실패 시나리오

다음 lane이 문서를 믿고 'Claude diff·compare 상태는 이미 보관된다'거나 'Git 오류는 toast로 나온다'고 가정하면, 표시만 붙여도 동작하지 않거나 실패가 조용히 사라집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

QA 문서의 해당 문장을 실제 동작(무동작, 오류 미표시)으로 고치고 테스트 부채로 옮깁니다.

### 확인 명령 제안

grep -n "ClaudeDiffShown\|RevertClaudeDiff\|compare_with" native/taide-remote-web/src/remote-domains/git.rs

### 반증 검증 사유

f2 QA 문서 55·78행은 RevertClaudeDiff·ClaudeDiffShown과 compare diff가 상태/캐시를 남긴다고 적었지만, git.rs:827-834는 그 intent들을 아무것도 저장하지 않는 no-op으로 처리합니다. compare_with 경로(722)도 side-by-side 기본값 외에는 저장하지 않습니다. f1 QA 95행의 '오류 표면은 notify_error에 맡김'은 서버 Err 응답에는 맞지 않습니다(git-2). f2 QA 20·51행은 RevertHead의 git_undo_last_commit을 원본 되돌리기로 오기했습니다(git-1). 문서 과장이 맞습니다.
