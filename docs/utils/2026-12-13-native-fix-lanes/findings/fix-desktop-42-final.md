# fix-desktop-42 final: 출시 직전 재확인에서 나온 결함

점검 실행 wf_4fbb2d04-3ff(2026-12-25, 제품 코드 `dbadfb2c`). 표의 정본은 findings/2026-12-25-release-verify.json, 요약은 docs/quality-assurance/2026-12-25-native-release-verify.md 입니다.

Git 화면, 아웃라인, 마크다운 미리보기의 결함입니다. 적힌 순서대로 고칩니다. 기준 커밋에는 `fix-desktop-40`(찾기 창의 단추와 빈 곳을 누른 뒤의 초점, `editor-find-widget.rs`·`editor_surface.rs`)이 들어 있지 않습니다. 같은 시간에 다른 worktree 에서 고치고 있으니 찾기 창의 단추를 누른 뒤 키가 듣지 않는 것은 이 lane 에서 고치지 않고, diff 에서 다시 보이면 그렇게만 적습니다. `fix-desktop-41`(초안과 초점, 편집기의 커서 드러내기)도 같은 시간에 다른 worktree 에서 `editor_surface.rs`, `editor-geometry.rs`, `tab-focus.rs`, `document_admission.rs` 를 고치므로 그 파일은 꼭 필요한 만큼만 고칩니다.

- 본문에 `verify-git/shots/...` 처럼 줄여 적은 경로는 `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/` 아래입니다. `verify-*/` 폴더의 시나리오, 표본, 캡처는 읽기만 하고, 다시 누를 때는 이 lane 의 폴더에 복사합니다.
- 앱 검사 필터: `git_diff`, `git_changes`, `git_editor`, `git_commit`, `git_context_menu`, `find_tests`, `markdown`, `json_tests`, `explorer_views`, `symbol_follow`, `file_command_shortcut`

### git-1. 파일을 저장해도 blame이 갱신되지 않아, 방금 쓴 줄에 다른 사람의 커밋이 붙은 채 남음

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-git/scenarios/y2-foot.json
- 순서: 1) 커밋이 둘 이상인 파일을 엶(Blame 토글은 필요 없음. 편집기 아래 한 줄 표시는 기본으로 켜져 있음). 2) 3번째 줄 끝에서 Enter를 눌러 새 줄을 씀. 3) 1.5초 쉰 뒤 ⌘S. 4) 5초 넘게 기다리거나 다른 줄에 갔다 돌아옴. 다시 돌릴 때는 repos/bl4를 새 이름으로 다시 만들고 open 경로를 바꿔야 함
- 원본 동작: 저장한 뒤에는 새 줄이 "You, now - Uncommitted changes"로 보여야 함(git blame은 4번째 줄을 Not Committed Yet으로 답함). 원본은 저장이 성공하면 그 프로젝트의 git 조회 전체를 무효화해 blame도 다시 읽음(old-taide/src/entities/file/file.query.ts:131의 GIT.PROJECT 무효화. blame 키는 shared/constants/query-key.ts:79-80에서 그 아래에 있음). 저장된 내용 기준이라는 설계는 docs/features/editor.md:206에 있음. 원본 앱은 실행하지 않고 코드로 판단함
- native 결과: 새 줄 4에 "Other, just now • other commit"이 저장 직후, 약 7초 뒤, 다른 줄에 갔다 온 뒤에도 그대로임(verify-git/p1/shots/y2-saved.png, y2-later.png, y2-back.png). Blame 토글로 켠 전체 표시도 저장 6초 뒤까지 낡은 채임(verify-git/shots/n1-saved-later.png). 줄이 밀린 뒤 앞서 들른 8번째 줄도 옛 답을 보임(verify-git/p1/shots/n2-l8-shift.png의 "row 4"에 second commit). 저장소 네 개(blame, blame2, blame3, bl4)에서 같음. 색인이나 참조가 바뀌면 다시 읽음(verify-git/shots/o1-3.png에서 커밋 뒤 갱신 확인)
- 원인(점검자): native/taide-native-app/src/git-cache.rs:337 CacheKey::follows_worktree가 BlameLine·BlameOverlay에 false를 돌려줘 파일 변경 이벤트로는 무효화되지 않고, 저장 성공 처리(native/taide-native-app/src/domains/editor.rs:1588 Reply::Saved)는 git 캐시를 무효화하지 않음. Invalidation::repository를 부르는 저장 경로는 충돌 해결뿐임(git-editor.rs:471). 원본의 useSaveFile onSuccess에 해당하는 무효화가 빠져 있음. 전에는 blame이 HEAD 줄 번호로만 답해 저장이 결과를 바꾸지 않았으므로, gitChanges-5를 고친 뒤에 드러남
- 고치는 방법(점검자 제안): Reply::Saved가 성공하면 그 파일의 프로젝트에 Invalidation::repository()를 보내거나, follows_worktree에서 BlameLine·BlameOverlay도 자기 경로의 변경을 따르게 함. 뒤의 방법은 바깥 편집도 함께 해결함. 새 줄을 쓰고 저장한 뒤 한 줄 표시와 전체 표시가 미커밋으로 바뀌는 앱 검사를 더함
- 재현 확인자의 근거: 새 저장소(lanes/verify-git/repos/vbl-a)와 scenarios/verify-g1-blame-save.json으로 재현했습니다. git blame --first-parent는 4번째 줄을 Not Committed Yet으로 답하는데, 화면은 저장 직후, 5초 뒤, 다른 줄에 갔다 온 뒤에도 'Other ... other commit'입니다(shots/verify-g1-saved.png, verify-g1-back.png). 정정: 낡은 상태는 무한하지 않습니다. 마지막 조회에서 60초가 지난 뒤 커서를 옮겼다 돌아오면 'You, now - Uncommitted changes'로 바뀝니다(shots/verify-g1-after60.png, git-cache.rs:14 STALE_AFTER 60초). 원인은 확인했습니다. git-cache.rs follows_worktree(337행)가 BlameLine·BlameOverlay에 false이고, domains/editor.rs의 Reply::Saved에 git 캐시 무효화가 없습니다(저장 경로의 Invalidation::repository는 git-editor.rs:471뿐). 원본은 저장 성공 시 GIT.PROJECT를 무효화합니다(old-taide file.query.ts:131). 다만 원본 blame_range는 HEAD 줄 번호로만 답해(old-taide crates/taide-git/src/service.rs:1476) 화면 글자는 원본과 같았을 것입니다. 그래도 결함으로 봅니다. lane 35에서 고친 gitChanges-5의 '저장한 미커밋 줄은 Uncommitted' 동작이 저장 뒤에 적용되지 않고, 남은 것으로 기록돼 있지도 않습니다. 전체 표시(Blame 토글)의 저장 뒤 낡음은 다시 누르지 않았습니다.
- 메인 결정: 저장하면 그 파일의 한 줄 표시와 전체 표시가 곧바로 새로 읽힙니다. 바깥에서 파일이 바뀐 경우도 같습니다. 새 답이 올 때까지는 앞의 표시를 두어 깜빡이지 않게 합니다. 다른 파일이 바뀔 때마다 blame 을 다시 돌리지 않습니다(자기 경로의 변경만).

### git-2. 이름을 바꾼 파일의 diff 탭을 연 채 스테이지하거나 커밋하면 파일 전체가 새로 추가된 것으로 보이고, 남은 묶음을 스테이지할 수 없음

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-git/scenarios/y1-partial.json
- 순서: 1) 커밋된 old.txt를 new.txt로 옮기고 떨어진 두 줄을 고침(git mv 없이). 2) Git 패널에서 new.txt를 눌러 diff 탭을 엶. 3) 오른쪽 여백의 첫 묶음 막대를 눌러 스테이지. 4) 같은 탭에서 다음 묶음의 막대를 누름. 행의 스테이지 메뉴로 전부 스테이지해도 같음(z1-rename-diff.json). 스테이지된 쪽 diff 탭을 연 채 커밋해도 같음. 다시 돌릴 때는 저장소를 새로 만들어야 함
- 원본 동작: 첫 묶음만 양쪽이 같아지고 둘째 묶음은 바뀐 줄로 남아 이어서 스테이지할 수 있어야 함. 전부 스테이지하거나 커밋하면 차이가 없어야 함. 이름을 바꾸지 않은 파일은 그렇게 동작함(verify-git/shots/d1-staged3.png, verify-git/p1/shots/z2-plain.png). 원본은 상태 행에 옛 경로가 항상 없어(docs/features/git.md 4절) 이 경로를 타지 않았으므로 직접 견줄 원본 화면은 없고, 이름 변경을 고친 뒤 native에서 생긴 동작임
- native 결과: 첫 묶음을 스테이지하면 왼쪽이 비고 12줄 전체가 추가로 보임. 막대를 다시 누르면 "new.txt: 지정한 hunk(1-12)를 찾을 수 없습니다"가 뜨고 스테이지되지 않음(verify-git/shots/y1-second.png). 전부 스테이지한 경우는 z1-staged.png이고, 이때 막대를 누르면 "변경 사항이 없습니다"가 뜸(z1-click.png). 커밋한 뒤 스테이지된 쪽 탭도 전체 추가로 보임(z1-committed.png). 색인은 망가지지 않음. 저장소 네 개(ren3, rd1, rd2, rd3)에서 같음. 스테이지된 행을 누르면 새 탭이 열려 맞게 보임(z1-stagedtab.png)
- 원인(점검자): native/taide-native-ui/src/git-scm.rs:643이 연 시점의 옛 경로를 탭의 before_path에 고정하고, crates/taide-git/src/service.rs:404-419 diff_file이 그 경로만 색인(또는 HEAD)에서 읽음. 스테이지하거나 커밋하면 옛 경로가 사라져 unwrap_or_default가 빈 글이 됨
- 고치는 방법(점검자 제안): diff_file에서 새 경로가 색인(IndexVsHead면 HEAD)에 있으면 그것을 왼쪽으로 쓰고, 없을 때만 before_path를 읽음. 또는 조회할 때 현재 상태 행의 옛 경로를 다시 구함. 묶음 하나 스테이지, 전부 스테이지, 커밋, 해제 뒤의 열린 탭을 검사함
- 재현 확인자의 근거: 재현했습니다. repos/vren-a(scenarios/verify-g2-partial.json)에서 첫 묶음을 스테이지하면 왼쪽이 비고 12줄 전체가 추가로 보입니다(shots/verify-g2-first.png). 다음 막대를 누르면 'new.txt: 지정한 hunk(1-12)를 찾을 수 없습니다'가 뜹니다(verify-g2-second.png). 전부 스테이지와 커밋 뒤에도 전체 추가로 보입니다(verify-g2a-staged.png, verify-g2a-committed.png). 원인도 코드와 맞습니다. git-scm.rs:643이 옛 경로를 탭에 고정하고, taide-git service.rs:405·416이 사라진 옛 경로를 읽어 빈 글이 됩니다. 색인은 정상입니다(git diff --cached에 첫 묶음만 있음). 심각도는 낮춥니다. 이름을 바꾼 파일의 diff 탭을 연 채일 때만 나타나고, 변경 행을 다시 누르면 새 탭이 열려 남은 묶음이 바르게 보입니다(verify-g2-reopen.json, shots/verify-g2r-reopen.png).
- 메인 결정: 점검자가 제안한 첫 방법(새 경로가 왼쪽에 있으면 그것을 쓰고, 없을 때만 옛 경로를 읽음)을 씁니다. `crates/taide-git` 의 검사와 실제 App 검사를 함께 둡니다.

### explorer-6. JSON 파일의 아웃라인에서 자식 항목이 부모 아래가 아니라 목록 끝에 몰려 다른 항목의 자식처럼 보임

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/scenarios/js.json
- 순서: 1) 사이드바의 아웃라인을 엶. 2) ⌘P 로 package.json(scripts 에 build, test / dependencies 에 react, zod / files 에 두 항목)을 엶. 3) scripts 의 화살표를 눌러 접음(jt.json). 표본 프로젝트의 data/settings.json(tb.json)과 세 단계 deep.json(dj.json)에서도 같음.
- 원본 동작: 자식은 자기 부모 바로 아래에 나와야 합니다(scripts 아래 build, test / dependencies 아래 react, zod / files 아래 0, 1). 원본의 아웃라인은 심볼마다 children 을 이어서 펼칩니다(old-taide/src/features/outline/outline-rows.ts 30-47). Monaco 의 JSON 서비스도 children 이 든 트리를 돌려줍니다(node_modules/monaco-editor/esm/external/vscode-json-languageservice/lib/esm/services/jsonDocumentSymbols.js 122-168). 참고: 원본 아웃라인은 언어 서버가 있을 때만 채워지고 원본 소스에서 JSON 언어 서버를 찾지 못했으므로, JSON 아웃라인 자체는 native 가 더한 기능으로 보입니다.
- native 결과: name, scripts, dependencies, files 가 먼저 나오고 그 뒤에 build, test, react, zod, 0, 1 이 한 덩어리로 나와 모두 files 의 자식처럼 보입니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w1/shots/js1.png). scripts 를 접으면 files 아래의 build, test 가 사라집니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w1/shots/jt1.png). files 를 접어도 build, test, react, zod 는 그 아래에 남습니다(jt2.png). settings.json 은 tags 의 0, 1 이 nested 아래에 보이고(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w2/shots/tb1.png), deep.json 은 c 와 g 가 모두 f 아래에 보입니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w3/shots/dj1.png). 항목을 누르면 가는 자리와 경로 줄(dependencies > react)은 맞습니다(js3.png).
- 원인(점검자): native/taide-native-editor/src/json-symbols.rs 271-356 이 VecDeque 로 너비 우선 순회하며 심볼을 넣습니다. native/taide-native-ui/src/symbol-navigation.rs 56-74 의 Tree::rows 는 배열 순서 그대로 행을 만들므로 부모 바로 뒤에 자식이 온다고 전제합니다. 언어 서버의 응답은 native/taide-native-editor/src/document-symbols.rs 의 DocumentSymbols::new 가 깊이 우선으로 펼쳐 맞습니다. TypeScript 는 vtsls 로 정상인 것을 봤고, 내장 TypeScript 심볼은 editor-typescript.rs 1783 이 스택을 쓰는 것만 확인했습니다.
- 고치는 방법(점검자 제안): Tree::rows 가 roots 와 children 을 따라 깊이 우선으로 행을 만들게 합니다(node.children 이 이미 있음). 그러면 공급자의 순서와 상관없이 맞습니다. 검사는 중첩 객체가 둘 이상인 JSON 으로 행 순서와 접기를 단언합니다.
- 재현 확인자의 근거: 새 표본(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/fx/verify-r1/package.json, scripts 는 lint·check, dependencies 는 hono·drizzle, keywords 배열)으로 재현했습니다. 시나리오는 verify-ex6a.json, verify-ex6b.json 이고 캡처는 같은 lane 의 shots 에 있습니다. 아웃라인에 name, scripts, dependencies, keywords 가 먼저 나오고 lint, check, hono, drizzle, 0, 1 이 모두 keywords 아래에 보입니다(verify-ex6-1.png). scripts 를 접으면 keywords 아래의 lint, check 가 사라지고(verify-ex6-2-scripts-collapsed.png), keywords 를 접으면 0, 1 만 사라지고 나머지는 남습니다(verify-ex6-3-keywords-collapsed.png). hono 를 눌렀을 때의 이동(8행)과 경로 줄(dependencies > hono)은 맞습니다. 원인은 코드로 확인했습니다. native/taide-native-editor/src/json-symbols.rs 가 VecDeque 로 너비 우선 순회해 넣고, native/taide-native-ui/src/symbol-navigation.rs 의 Tree::rows 는 배열 순서대로 행을 만듭니다. 원본 outline-rows.ts 는 children 을 재귀로 펼칩니다. 원본 아웃라인은 언어 서버 응답만 쓰고(outline-panel-container.tsx 의 loadDocumentSymbolsForPath), 원본 crates/taide-lsp/resources/lsp-servers.json 에는 JSON 서버가 없습니다. 따라서 원본에는 JSON 아웃라인이 없고, '원본도 같은 동작'에 해당하지 않는 native 자체의 표시 결함입니다. 앞선 점검 기록과 findings 에서 같은 항목은 찾지 못했습니다. 참고로 ⇧⌘O 팔레트 목록도 같은 너비 우선 순서지만 항목마다 부모 이름이 붙어 오해는 없습니다(verify-ex6-5-palette.png).
- 메인 결정: `Tree::rows` 가 자식 관계를 따라 깊이 우선으로 행을 만듭니다. 접기와 화살표 이동도 새 순서와 맞는지 봅니다.

### explorer-7. (영역 밖) 찾기 창을 닫은 뒤 ⌘G, ⇧⌘G, F3 이나 팔레트의 Find Next 로 이동하면 찾기 창이 다시 나타나지 않음

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/scenarios/dj.json
- 순서: 1) note.txt 를 열고 ⌘F, alpha 입력, Escape 로 찾기 창을 닫음. 2) ⌘G, ⇧⌘G, F3 을 차례로 누름. cmds.ts 에서는 ⌘F value, Escape, 본문 누르기 뒤 ⌘G 와 팔레트의 Find Next 로 같은 결과(nf.json).
- 원본 동작: 다음 일치로 가면서 찾기 창이 이전 검색어와 일치 개수와 함께 다시 보여야 합니다. Monaco 의 matchFindAction 은 창이 닫혀 모델이 없으면 controller.start 를 부르고(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findController.js 559-599), start 가 isRevealed 를 true 로 바꿉니다(236행). 원본 앱은 실행하지 않았고 코드로 확인했습니다.
- native 결과: 일치 자리로는 이동하지만 찾기 창과 일치 개수가 나오지 않습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w3/shots/dj4.png, dj5.png, dj6.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-explorer/w1/shots/nf3.png, nf4.png, nf7.png). 앞선 점검의 같은 시나리오(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/shots/c5-03-next.png)에는 창이 보였습니다. 그때 창이 다시 열린 것인지 Escape 로 닫히지 않고 남아 있던 것인지는 가리지 못했습니다.
- 원인(점검자): native/taide-native-ui/src/editor-find.rs 390-393. Next 와 Previous 는 검색어가 비었을 때만 visible 을 true 로 바꾸고, 검색어가 남아 있으면 창을 열지 않고 이동만 합니다.
- 고치는 방법(점검자 제안): Next, Previous 에서 창이 닫혀 있으면 visible 을 true 로 바꾸되 초점은 본문에 둡니다. 검색어가 비었을 때만 선택에서 검색어를 가져오는 것은 그대로 둡니다.
- 재현 확인자의 근거: 새 표본 fx/verify-r1/note.txt 로 재현했습니다(scenarios/verify-ex7a.json). ⌘F 에 alpha 를 넣으면 '1 of 3' 이 보이고 Escape 로 닫힙니다. 그 뒤 ⌘G, ⇧⌘G, F3, 본문을 누른 뒤의 ⌘G, 팔레트의 Find Next 는 모두 커서만 다음 일치로 옮기고(상태 표시줄 3행과 1행이 번갈아 나옴) 찾기 창과 일치 개수가 나오지 않습니다(shots/verify-ex7-2-cmdg.png, verify-ex7-7-after-palette.png). 원인은 native/taide-native-ui/src/editor-find.rs 390-393 으로, Next·Previous 는 self.search.is_empty() 일 때만 visible 을 켭니다. 원본은 node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findController.js 를 열어 확인했습니다. 창을 닫으면 모델을 버리고(125-131행), moveToNextMatch 는 모델이 없으면 false 를 돌려주며(287-293행), matchFindAction(559-599행)이 controller.start 를 불러 isRevealed 를 true 로 만듭니다(236행). old-taide/src 에서 이 동작을 바꾸는 설정은 찾지 못했습니다(원본 앱은 실행하지 않음). 앞선 점검은 ⌘G·F3 을 확인 항목에 넣었지만 이 결함은 기록하지 않았습니다. 지금 도는 fix-desktop-40 의 대상(r40-find-button-focus, r40-find-click-through)과도 다르고, 그 worktree 에서 editor-find.rs 는 수정되지 않은 상태였습니다.
- 메인 결정: 원본처럼 닫힌 찾기 창이 검색어, 일치 개수와 함께 다시 보이고 초점은 본문에 남습니다.

### preview-11. 마크다운 미리보기를 켠 채 다른 문서를 열면 새 문서의 미리보기가 앞 문서의 스크롤 자리에서 시작함

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/scenarios/preview-11-scroll-carry.json
- 순서: 긴 .md(fx/v2/a-long.md)를 열고 미리보기를 켠 뒤 미리보기를 아래로 스크롤 → 탐색기나 ⌘P로 아직 열지 않은 다른 .md(b-other.md)를 엶
- 원본 동작: 처음 여는 문서는 미리보기가 맨 위에서 시작함. 원본은 파일을 읽는 동안 EditorPane이 빈 div를 돌려줘(old-taide/src/widgets/editor-pane/editor-pane.tsx의 "if (isPending) return") 미리보기의 스크롤 상자가 사라졌다 새로 만들어지므로 scrollTop이 0임(old-taide/src/features/editor/markdown-preview.tsx). 이미 읽어 둔 문서로 돌아갈 때는 원본도 상자를 다시 써 자리가 남을 수 있음. 코드로 판단했고 원본을 실행하지는 않음
- native 결과: 편집기는 1행인데 미리보기는 문서 중간에서 시작해 제목과 앞부분이 보이지 않음. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/preview-11-a.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/preview-11-b.png. ⌘P로 연 경우는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/a-target-after.png(문서 끝이 보임), 탐색기로 연 다른 실행은 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/i-2.png. 네 번의 실행에서 모두 같음. CSV와 PDF는 처음으로 돌아가 정상임(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/compare/h2.png)
- 원인(점검자): native/taide-native-app/src/editor-markdown.rs:446~459가 문서가 바뀌면 Source를 새로 만들지만 should_reset_scroll을 false로 두고, 555행의 스크롤 저장 키가 창과 칸(("markdown-scroll", (viewport, pane)))뿐이라 앞 문서의 위치를 그대로 씀. 62행의 초기화는 해석 오류일 때만 참임
- 고치는 방법(점검자 제안): 446행의 문서 교체 분기에서 source.render 뒤에 should_reset_scroll을 참으로 둠. 같은 문서의 미리보기를 껐다 켤 때 native는 지금 자리를 유지하는데(원본은 패널이 새로 만들어져 맨 위), 이 동작을 남기려면 앞 문서 id를 기억해 문서가 실제로 바뀐 경우만 초기화함. 문서마다 자리를 기억하려면 스크롤 키에 문서 id를 더함. 두 문서를 오가는 실제 App 검사를 더함
- 재현 확인자의 근거: verify-11.json으로 재현했습니다. a-long.md 미리보기를 내린 뒤 처음 여는 verify-long2.md를 ⌘P로 열면 편집기는 1행인데 미리보기는 40번대 절에서 시작합니다(shots/verify-11-b-first-open-long.png). 탐색기로 처음 연 b-other.md도 문서 중간의 코드 블록부터 보입니다(shots/verify-11-d-explorer-first-open.png). 원본은 pane-node-view.tsx 179행이 EditorPane을 key 없이 다시 쓰고, editor-pane.tsx의 'if (isPending) return <div/>'가 첫 읽기 동안 MarkdownPreview를 없애므로 맨 위에서 시작합니다. file.query.ts는 staleTime Infinity이고 query-client.ts의 gcTime은 10분이며 미리 읽는 코드는 찾지 못했습니다. native editor-markdown.rs의 render()는 should_reset_scroll을 해석 오류일 때만 참으로 두고, 스크롤 키는 (viewport, pane)뿐입니다. 단, 이미 읽어 둔 문서로 돌아갈 때는 원본도 스크롤 자리가 남으므로 차이는 처음 여는 경우(또는 캐시가 비워진 뒤)에 한정됩니다. 원본은 실행하지 않고 코드로 판단했습니다. 앞선 점검 preview-1~10에는 없는 내용입니다.
- 메인 결정: 처음 여는 문서의 미리보기는 맨 위에서 시작합니다. 앞서 본 문서로 돌아가면 그 문서에서 보던 자리로 돌아갑니다(스크롤 자리를 칸과 문서로 나눠 기억). 같은 문서를 껐다 켜는 경우는 지금처럼 자리를 지킵니다.

### preview-12. 마크다운 미리보기에서 글이 없는 목록 항목의 높이가 0이라 번호와 점이 다음 줄에 겹침

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/scenarios/preview-12-empty-item.json
- 순서: "1. 하나 / 2. / 3. 셋", "- 하나 / - / - 셋", "- [ ] / - [x] 완료"가 든 .md의 미리보기를 켬. 또는 미리보기를 켠 채 목록 끝에 "- "까지만 입력함
- 원본 동작: 빈 항목도 한 줄(20px)을 차지함. marked는 빈 li를 만들고, 같은 글꼴 크기와 줄 높이로 WKWebView에 그리면 빈 항목의 높이가 20이고 다음 항목이 그 아래에 놓임(측정 script /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/webkit/m.js, 스타일 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/webkit/base.css)
- native 결과: 2.와 3.이 같은 자리에 겹쳐 찍히고, 점 목록은 셋이 둘로 보이며, 글이 없는 안 한 일의 체크 상자는 다음 항목에 덮여 보이지 않음. 입력하는 동안에는 새 점 바로 아래에 다음 제목이 붙음. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/preview-12-a.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/shots/preview-12-typing.png. 다른 실행 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-preview/r1/shots/d-emptyli.png도 같음
- 원인(점검자): native/taide-native-ui/src/editor-markup-preview.rs의 Block::List 분기(1040행 무렵부터)가 항목의 폭만 정하고(set_width) 최소 높이를 두지 않음. 점과 번호는 painter와 new_child로 그려 자리를 차지하지 않으므로 blocks가 비면 항목 높이가 0이 됨
- 고치는 방법(점검자 제안): 항목의 blocks가 비어 있으면 LINE_HEIGHT(20) 높이를 잡음. 체크 상자만 있는 항목(can_prefix를 타지 않는 쪽)도 같이 봄
- 재현 확인자의 근거: verify-12.json으로 재현했습니다. 빈 '4.'와 '5. 다섯째'가 같은 줄에 겹치고, 빈 점 하나는 뒤의 '끝 문단' 위에 겹치며, 빈 번호 셋은 한 자리에 겹쳐 찍힙니다(shots/verify-12-a.png). '- '만 입력하면 점 바로 아래에 다음 제목이 붙습니다(shots/verify-12-typing.png). 원본 marked(shared/lib/markdown.ts, 옵션 없음)는 빈 <li></li>를 만들고, 직접 만든 webkit/verify-measure.swift로 WKWebView에서 재면 빈 li의 높이가 모두 20px이며 다음 항목이 그 아래에 놓입니다. native editor-markup-preview.rs의 Block::List 분기(1043행부터)는 set_width만 하고 최소 높이가 없습니다. 앞선 점검의 preview-2(코드 블록 아래 빈 줄)와는 다른 결함입니다.
- 메인 결정: 빈 항목도 한 줄(20px)을 차지합니다. 번호, 점, 체크 상자 모두 봅니다.

### git-3. diff 탭 안에서 ⌘F를 누르면 찾기 창 대신 사이드바가 프로젝트 검색으로 바뀜

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-git/scenarios/v1-find.json
- 순서: 1) Git 패널에서 변경 행을 눌러 diff 탭을 엶. 2) diff 본문(왼쪽이나 오른쪽)을 눌러 커서를 둠. 3) ⌘F
- 원본 동작: 누른 쪽 편집기에 찾기 창이 열려 그 diff 안에서 찾음. 원본의 openFind는 monaco.editor.getEditors() 가운데 초점이 있는 편집기에서 actions.find를 실행하고(old-taide/src/widgets/editor-area/editor-area.tsx:154-159), Monaco diff의 양쪽 편집기는 StandaloneCodeEditor임(node_modules/monaco-editor/esm/vs/editor/standalone/browser/standaloneCodeEditor.js:279). 원본 앱은 실행하지 않고 코드로 판단함
- native 결과: 사이드바가 Git 보기에서 검색 보기로 바뀌고 초점도 검색 칸으로 감. diff에는 아무것도 뜨지 않음. 오른쪽(verify-git/shots/v1-find.png), 왼쪽(verify-git/p1/shots/v2-find.png), 커밋의 파일 diff(verify-git/p2/shots/v3-find.png), 변경 없는 줄 접기를 켠 diff(verify-git/shots/u1-find.png)에서 모두 같음
- 원인(점검자): native/taide-native-app/src/command-dispatch.rs:98이 편집기 초점이 없으면 find를 search로 돌리는데, 넘기는 값(application.rs의 keymap_editor_scope.is_some() || is_editor_widget_focused)이 diff 탭의 편집기에서는 거짓으로 나옴. 이 부분은 동작으로 판단했고 keymap_editor_scope를 채우는 곳은 끝까지 따라가지 않음. native/taide-native-ui/src/diff-view.rs에는 찾기 창 자체가 없음
- 고치는 방법(점검자 제안): diff 양쪽 편집기에 찾기 창(editor_find_widget)을 붙이고 diff 초점을 편집기 초점으로 셈. 출시 전에 넣기 어려우면 다음 버전 목록에 올림
- 재현 확인자의 근거: repos/vplain-a(scenarios/verify-g3-find.json)에서 diff 본문에 커서가 있는 상태(shots/verify-g3-focus.png)로 ⌘F를 누르면 사이드바가 프로젝트 검색으로 바뀌고 diff에는 아무것도 뜨지 않습니다(verify-g3-find.png). 같은 파일의 편집기 탭에서는 찾기 창이 뜹니다(verify-g3-control.png). 원본 openFind(old-taide editor-area.tsx:154-159)는 위젯 초점이 있는 Monaco 편집기에서 actions.find를 실행하며, diff 안쪽 편집기도 전체 contribution을 가진 편집기입니다(diffEditorEditors.js:92). 원본 앱은 실행하지 않고 코드로 판단했습니다. native는 command-dispatch.rs:98이 편집기 초점이 없으면 search로 돌리고, keymap_editor_scope를 채우는 곳은 domains/editor.rs:8200(텍스트 편집기)뿐이며 diff-view.rs에는 찾기 창이 없습니다. 앞선 점검 기록, 다음 버전 목록, 결정 문서에서 이 항목은 찾지 못했습니다.
- 메인 결정: editorKeys-20 과 같은 결함입니다(id 는 둘 다 적음). diff 의 양쪽 편집기에 본문과 같은 찾기 창(`editor-find-widget.rs`)을 붙입니다. 읽기 전용이면 바꾸기는 원본처럼 막습니다. ⌘F, ⌘G, ⇧⌘G, F3, Escape, 옵션 단추와 단축키, 팔레트의 찾기 명령이 본문과 같게 듣고, 닫으면 누르던 쪽으로 초점이 돌아갑니다. diff 에 초점이 없을 때의 ⌘F 는 원본 `openFind`(editor-area.tsx)를 따릅니다. 커밋, 스태시, Claude 의 diff 처럼 같은 보기를 쓰는 곳에서도 되는지 봅니다. 본문과 똑같이 찾기 창의 상자를 `overlay_widgets` 에 넣습니다. 그러면 `fix-desktop-40` 이 병합된 뒤 누름과 초점의 규칙이 그대로 적용됩니다. 찾기 창 자체의 코드는 꼭 필요한 만큼만 고칩니다. 이 묶음에서 가장 큰 일이므로 작은 항목을 먼저 끝내고 합니다.

### editorKeys-20. Git diff 안에서 ⌘F를 누르면 diff 안의 찾기 대신 사이드바의 프로젝트 검색이 열림

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n51.json
- 순서: Git 패널에서 바뀐 파일을 눌러 diff를 엶 → 오른쪽(또는 왼쪽) 본문을 누름 → ⌘F → 글자 입력. 다른 파일은 n52.json
- 원본 동작: 초점이 있는 쪽에 찾기 창이 열림. old-taide/src/widgets/editor-area/editor-area.tsx:154-161이 monaco.editor.getEditors() 가운데 초점이 있는 편집기의 actions.find를 실행하고, diff의 양쪽도 여기에 듦(standalone/browser/standaloneCodeEditor.js:279-281이 안쪽을 StandaloneCodeEditor로 만들고 codeEditorWidget.js:282가 등록). 소스로 확정했고 원본 앱에서 눌러 보지는 않음
- native 결과: 검색 패널이 열리고 친 글자가 프로젝트 검색어로 들어감. diff에는 찾기 창이 없음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n51/shots/b-next2.png, f-left-find.png, r/n52/shots/b-cmdf.png). 양쪽 보기와 두 파일에서 재현
- 원인(점검자): native/taide-native-app/src/command-dispatch.rs:98-100이 편집기 초점이 아니면 검색으로 보냄. 초점 판정(application.rs:2267-2274)이 보는 편집기 등록은 domains/editor.rs:8186-8197의 텍스트 문서에서만 이뤄지고, diff 보기(git-diff.rs, UI diff-view.rs)에는 찾기 위젯도 붙어 있지 않음. 다음 버전 목록과 결정 문서에서 찾지 못함. fix-desktop-40-final.md는 Git diff도 같은 찾기 창을 쓴다고 적었으나 지금 동작과 다름
- 고치는 방법(점검자 제안): diff 양쪽 보기에 editor_find_widget의 input·paint·apply를 붙이고(읽기 전용이라 찾기만) 초점이 diff 보기에 있으면 find를 그 보기로 보냄
- 재현 확인자의 근거: verify-20, verify-20b: main.rs diff 의 오른쪽과 왼쪽, shapes.rs diff 에서 본문을 누르고 ⌘F 를 누르면 사이드바 프로젝트 검색이 열리고 친 글자가 검색어로 들어갑니다. diff 에는 찾기 창이 없습니다. 대조로 일반 편집기(format.ts)에서는 찾기 창이 뜹니다. 원본은 diff-view.tsx 의 createDiffEditor, editor-area.tsx:154-161 의 getEditors().find(hasWidgetFocus), standaloneCodeEditor.js:279-281, codeEditorWidget.js:282 로 diff 안쪽 편집기의 actions.find 가 실행됩니다(코드 확인, 원본 앱 실행은 하지 않음). native 는 command-dispatch.rs:98-100 이 편집기 초점이 아니면 검색으로 보내고 diff 는 keymap 편집기 대상에 등록되지 않으며 editor_find_widget 도 붙지 않습니다. 앞선 점검, 다음 버전 목록, 결정 문서에 없습니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-20/shots/c-cmdf-right.png, d-cmdf-left.png 입니다.
- 메인 결정: git-3 과 함께 고칩니다.
