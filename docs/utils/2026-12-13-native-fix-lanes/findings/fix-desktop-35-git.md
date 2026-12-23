# fix-desktop-35 git: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### gitChanges-3. 이름을 바꾼 파일이 옛 경로로 표시되고 '파일 열기'가 실패함(원본 공용 코드와 같은 결함)

- 심각도: noticeable, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/r1-rename.json
- 순서: git mv src/old-name.ts src/new-name.ts 뒤 내용도 조금 고침 → Git 패널을 엶 → 행을 우클릭해 '파일 열기'
- 원본 동작: 새 이름 new-name.ts가 보이고 도움말은 '옛 경로 → 새 경로'이며 파일이 열림. 원본 화면 코드도 이렇게 의도함(old-taide/src/features/git/status-row-item.tsx의 TooltipContent, git-change-group.tsx의 beforePath 설명). 다만 원본도 같은 crates/taide-git을 써서 실제로는 같은 결함이 있었을 것으로 보임(두 저장소의 이 함수가 같음)
- native 결과: 스테이지된 행과 스테이지되지 않은 행 모두 old-name.ts로 나옴. 도움말은 src/old-name.ts뿐이고, 파일 열기는 '파일을 찾을 수 없습니다: …/src/old-name.ts' 오류. 탐색기의 new-name.ts에는 Git 표시가 없음. PNG: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/r1-tooltip.png, r1-openfile.png, r1-explorer.png. git 명령 없이 파일 이름만 바꿔도 같음(c3-dialog.png의 move-me.txt)
- 원인(점검자): crates/taide-git/src/service.rs의 collect_status_rows 1828줄이 entry.path()를 씀. 화면 결과로 보아 이 값이 이름 변경의 옛 경로이고, orig_path는 path와 같아 걸러져 비게 됨. 코드로만 읽은 영향: stage(135줄)는 없는 옛 경로를 색인에서 지우기만 해 새 파일의 수정분이 스테이지되지 않고, unstage·discard·diff_file도 옛 경로를 받음
- 고치는 방법(점검자 제안): index_to_workdir 또는 head_to_index의 new_file 경로를 path로 쓰고 old_file 경로를 orig_path로 둠. 스테이지된 이름 변경 뒤 수정한 파일, 스테이지되지 않은 이름 변경 두 경우에서 표시, 열기, 스테이지, 해제, 버리기, diff를 검사함
- 재현 확인자의 근거: 주의: 재현되는 실제 결함이며, '원본도 같은 동작' 기준 때문에 refuted로 둡니다. 스테이지된 이름 변경과 스테이지하지 않은 이름 변경 모두 옛 이름으로 표시됩니다. 도움말은 src/before-name.ts뿐이고 '파일 열기'는 '파일을 찾을 수 없습니다' 오류입니다(scenarios/verify-f3-rename.json, shots/verify-f3-tooltip.png, verify-f3-openfile.png). 원인도 맞습니다. git2 0.21.0 status.rs의 path_bytes가 old_file 경로를 돌려줍니다. 원본과 동일한 근거: old-taide/crates/taide-git의 collect_status_rows에 차이가 없고, git2와 libgit2 버전이 같고, 원본 git-change-group.tsx도 row.absPath로 파일을 엽니다. 스테이지, 해제, 버리기에 미치는 영향은 실행해 확인하지 않았습니다. 출시 전 수정 여부는 따로 판단하시기를 권합니다.

### gitChanges-4. 고친 묶음 안의 한 줄만 스테이지하면 옛 줄이 남고 새 줄이 엉뚱한 자리에 들어감(원본 공용 코드와 같은 결함)

- 심각도: blocker, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/s2-lines.json
- 순서: 이어진 세 줄(b=2, c=3, d=4)을 20, 30, 40으로 고친 파일을 엶 → 가운데 줄을 세 번 눌러 선택 → 우클릭 → 변경사항 스테이지 → git show :v.txt. 다시 돌리려면 repos/lines2를 지우고 bin/mk-more3.sh를 실행
- 원본 동작: 사용자는 c 줄만 3에서 30으로 바뀐 색인을 기대함(a=1, b=2, c=30, d=4, e=5). 원본은 같은 crates/taide-git의 stage_lines를 쓰므로 원본 앱에서도 native와 같은 결과였을 것으로 보임
- native 결과: 색인이 a=1, b=2, c=3, d=4, c=30, e=5가 됨. 옛 줄이 지워지지 않고 새 줄이 묶음 끝에 붙음. CRLF 파일에서도 같음(s1-lines.json: two, three, four, THREE, five). 이 상태로 커밋하면 작성한 적 없는 내용이 저장됨. 화면에는 오류나 표시가 없음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/s1-staged-line.png)
- 원인(점검자): crates/taide-git/src/service.rs의 select_hunk_lines(1030줄부터)가 지운 줄의 위치를 new_cursor로 재는데, 지운 줄에서는 이 값이 늘지 않아 모두 묶음의 첫 줄 위치가 됨. 그래서 가운데 줄만 고르면 지운 줄은 하나도 선택되지 않고 추가 줄만 들어감. 첫 줄만 고르면 옛 줄 전부가 지워질 것으로 보임(코드로만 확인)
- 고치는 방법(점검자 제안): 묶음의 옛 줄 수와 새 줄 수가 같으면 n번째 지운 줄과 n번째 추가 줄을 짝지어 함께 고름. 줄 수가 다르면 묶음 전체를 스테이지하거나 안내함. unstage_lines도 같은 함수를 쓰므로 함께 검사함
- 재현 확인자의 근거: 주의: 색인 내용이 조용히 망가지는 실제 결함입니다. '원본도 같은 동작' 기준 때문에만 refuted이며, 출시 전 수정이나 사용자 판단을 강하게 권합니다. 재현(scenarios/verify-f4-mid.json, verify-f4-first.json): b, c, d를 20, 30, 40으로 고친 뒤 가운데 c 줄만 스테이지하면 색인이 a=1,b=2,c=3,d=4,c=30,e=5가 됩니다. 첫 줄 b만 스테이지하면 색인이 a=1,b=20,e=5가 되어 c와 d 줄이 색인에서 삭제됩니다. 발견자가 코드로만 추정한 부분을 실행으로 확인했고 더 심각합니다. 화면에는 오류가 없습니다. 원인은 select_hunk_lines(service.rs 1030줄부터)가 '-' 줄의 위치를 늘지 않는 new_cursor로 재는 것입니다. 원본과 동일한 근거: old-taide의 같은 함수에 차이가 없고, 원본 편집기도 resolveSelectedLineRange의 줄 범위로 같은 git_stage_lines를 부릅니다. 같은 원인의 부분 unstage 동작은 docs/quality-assurance/2026-10-04-m8-native-remote-git.md에 언급돼 있습니다(unstage는 이번에 실행하지 않음).

### gitChanges-5. 커밋하지 않은 변경이 있는 파일에서 blame이 다른 줄의 커밋을 보여 줌(원본 공용 코드와 같은 결함)

- 심각도: noticeable, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/b1-blame.json
- 순서: 커밋 두 개가 있는 파일의 맨 위에 새 줄 3개를 더해 저장한 상태로 엶 → 8번째 줄과 2번째 줄에 커서를 둠 → 우클릭 → Blame 토글
- 원본 동작: git blame과 같아야 함. 1~3번째 줄은 커밋하지 않음, 8번째 줄 'row 5 by second'는 Other의 second commit. 원본에도 커밋하지 않은 줄의 문구 'You, now - Uncommitted changes'가 있음(old-taide/src/shared/lib/blame-format.ts의 formatBlameLine). 원본도 같은 blame_range를 써서 실제로는 같은 결함이 있었을 것으로 보임
- native 결과: 새로 더한 1~3번째 줄이 'You • first commit'으로, 8번째 줄도 first commit으로 나오고, 관계없는 5번째 줄 'row 2'에 'Other • second commit'이 붙음. PNG: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/b1-overlay.png, b1-line8.png. 고친 줄에서도 기존 커밋을 보임(e1-blame-uncommitted.png의 3번째 줄)
- 원인(점검자): crates/taide-git/src/service.rs의 blame_range(1496줄부터)가 1508줄에서 blame_file만 불러 HEAD 내용의 줄 번호로 답함. 작업 파일 내용을 넘기는 blame_buffer를 쓰지 않아 줄이 밀리고 is_uncommitted가 참이 되지 않음
- 고치는 방법(점검자 제안): blame_file 결과에 작업 파일(가능하면 편집 중인 내용)을 blame_buffer로 적용한 뒤 줄 범위를 고름. 위에 줄을 더한 파일과 가운데 줄을 고친 파일을 git blame 결과와 비교하는 검사를 더함
- 재현 확인자의 근거: 주의: 재현되는 실제 결함이며, '원본도 같은 동작' 기준 때문에 refuted로 둡니다. 재현(scenarios/verify-f5-blame.json, shots/verify-f5-overlay.png): git blame은 1~3줄이 Not Committed, 8줄이 second commit입니다. 화면은 1~3줄과 8줄이 first commit이고 'row 2'(5줄)에 second commit이 붙습니다. 원본과 동일한 근거: old-taide의 blame_range에 차이가 없고, 원본 use-editor-blame.ts도 줄 범위만 넘기며 보정이 없습니다. 참고로 docs/features/editor.md 5절은 blame이 '디스크 저장분 기준'이라고 적어, 설계 의도와도 어긋난 구현입니다.

### gitChanges-7. 변경이 없을 때 커밋하면 이유가 비어 있는 오류가 나옴(원본 공용 코드와 같은 결함)

- 심각도: minor, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/k4-clean-commit2.json
- 순서: 변경이 없는 저장소에서 커밋 메시지를 입력하고 커밋 단추나 ⌘Enter를 누름
- 원본 동작: 커밋할 변경이 없다는 이유가 보여야 함. 원본도 변경이 없을 때 단추를 막지 않고(old-taide/src/features/git/commit-box.tsx의 canCommit) 같은 run_git을 써서 같은 문구가 나왔을 것으로 보임
- native 결과: 'git commit -m chore: 변경 없음 명령이 실패했습니다:'에서 끝나고 이유가 없음. PNG: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/k4-nothing.png, k1-nothing.png
- 원인(점검자): crates/taide-git/src/service.rs의 run_git(2100줄부터)이 실패 때 stderr만 씀. 'nothing to commit' 안내는 stdout으로 나오므로 버려짐
- 고치는 방법(점검자 제안): stderr가 비어 있으면 stdout을 가림 처리(mask_known_secrets)해서 이유로 씀. 또는 변경이 없으면 커밋 단추를 막음
- 재현 확인자의 근거: 재현은 됩니다(scenarios/verify-f7-clean.json, shots/verify-f7-button.png, verify-f7-shortcut.png). 단추와 Cmd+Enter 모두 'git commit -m ... 명령이 실패했습니다:' 뒤에 이유가 없습니다. 같은 저장소의 git commit은 안내를 stdout으로 내고 stderr는 0바이트여서 원인도 맞습니다. 원본도 같은 동작이라 refuted입니다. commit-box.tsx의 canCommit은 변경 유무를 보지 않고, resolveCommitGate는 행이 없으면 'commit'이며, run_git과 error.git.commandFailed 문구가 같습니다.

### gitBranches-2. 다른 worktree가 쓰는 브랜치로 바꾸면 실패 안내가 뜨지만, 작업 폴더와 인덱스는 이미 그 브랜치 내용으로 바뀌어 있음(원본도 같음)

- 심각도: noticeable, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/t2-inuse.json
- 순서: 1) main을 쓰는 저장소에서 git worktree add ../wt feature/日本語. 2) TAIDE로 worktree 폴더를 엶(변경 없음). 3) Git 패널의 브랜치 목록에서 main을 고름. 저장소 두 개(t1-wt, t2-wt)에서 같은 결과.
- 원본 동작: 아무것도 바꾸지 않고 실패해야 함. 같은 저장소에서 git checkout main은 "fatal: 'main' is already used by worktree"로 끝나고 상태가 그대로임. 원본도 같은 코드라 같은 결함이 있음(old-taide/crates/taide-git/src/service.rs:1686-1711). native에서 새로 생긴 것은 아니지만, 그대로 커밋하면 main의 내용이 다른 브랜치에 들어가므로 적음.
- native 결과: 안내는 "cannot set HEAD to reference 'refs/heads/main' as it is the current HEAD of a linked repository". HEAD는 feature/日本語 그대로인데 스테이지된 변경이 3건 생김: A c.txt, D nihon.txt, M src/one.ts(git status로 확인). /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots/t2-1.png, t1-4.png
- 원인(점검자): crates/taide-git/src/service.rs:1706-1733 checkout_ref가 checkout_tree로 작업 폴더와 인덱스를 먼저 바꾸고, 그다음 set_head가 worktree 검사에서 실패함. 되돌리는 처리가 없음.
- 고치는 방법(점검자 제안): checkout_tree를 부르기 전에 대상 브랜치가 다른 worktree의 HEAD인지 검사해 먼저 실패시킵니다. 안내 문구도 다른 worktree에서 사용 중이라는 내용으로 바꿉니다.
- 재현 확인자의 근거: 재현은 되지만 원본도 같아서 판정 규칙상 refuted입니다. 결함 자체는 실재하고 잘못된 커밋으로 이어질 수 있으니, 원본과 같더라도 고칠지는 따로 정하시기 바랍니다. verify-t2-wt에서 main을 고르면 "cannot set HEAD ... linked repository" 안내가 뜨고, HEAD는 feature/日本語 그대로인데 A c.txt, D nihon.txt, M src/one.ts가 스테이지됩니다(shots/verify-t2-1.png, git status). 반대로 본 저장소(verify-t2)에서 worktree가 쓰는 feature/日本語를 골라도 D c.txt, A nihon.txt, M src/one.ts가 남습니다(verify-t2main-1.png). 영향 범위가 finding에 적힌 것보다 넓습니다. git checkout main은 'already used by worktree'로 끝나고 아무것도 바꾸지 않습니다. 원본 old-taide/crates/taide-git/src/service.rs:1686의 checkout_ref는 native 1706과 diff가 같고, 원본 화면도 짧은 이름을 그대로 넘깁니다(git-panel-container.tsx:119-123).

### gitBranches-3. worktree 폴더나 앱에서 "저장소 초기화"를 한 프로젝트는 밖에서 한 커밋·브랜치 변경이 Git 패널과 제목 줄에 반영되지 않음(원본도 같음)

- 심각도: noticeable, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/t3-wt.json
- 순서: 가) git worktree add로 만든 폴더를 열고 Git 패널을 띄운 채, 밖에서 git commit --allow-empty와 git checkout -b 새-이름을 실행하고 4초 기다림(t3-wt.json, t1-wt.json). 나) 저장소가 아닌 폴더를 열어 "저장소 초기화"를 누르고, 밖에서 git add·commit·checkout -b를 실행함(init3.json, init2.json). 밖의 명령은 첫 캡처 시점에 맞춰 따로 실행했으므로 시나리오 파일만으로는 재현되지 않음.
- 원본 동작: 일반 저장소처럼 몇 초 안에 브랜치 이름·변경 목록·그래프가 갱신되어야 함. 같은 시험을 일반 저장소에서 하면 3초 안에 모두 갱신됨(w1-watch.json). 원본도 .git이 폴더일 때만 감시를 붙이고(old-taide/src-tauri/src/domain/git/watch.rs:91) git_init이 감시를 붙이지 않아(old-taide/src-tauri/src/domain/git/commands.rs:42-44) 같은 한계가 있음.
- native 결과: 가) 브랜치가 "wt3" 그대로이고 새 커밋이 그래프에 없음(t3-1.png). 파일이 바뀌면 상태만 다시 읽어 브랜치 이름은 맞지만 그래프는 6건 그대로임(t1-2.png). 나) 이미 커밋한 q.txt가 계속 U로 남고, 브랜치도 "main"이고, 그래프가 없음. 탐색기로 갔다 와도 그대로임(i3-2.png, i3-3.png, i2-3.png). 폴더는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots
- 원인(점검자): native/taide-native-app/src/projects.rs:114-120이 root/.git이 폴더일 때만 git_watchers를 만듦. worktree는 .git이 파일이라 빠짐. 초기화한 프로젝트는 여는 시점에 .git이 없어 빠지고, crates/taide-runtime/src/git_actions.rs:117-133 git_init이 감시를 붙이지 않음. GitCache는 이벤트가 없으면 60초가 지나 패널을 다시 열 때만 새로 읽음(native/taide-native-app/src/git-cache.rs:14).
- 고치는 방법(점검자 제안): git_init이 성공하면 프로젝트의 attach를 다시 불러 감시를 붙입니다. worktree는 .git 파일이 가리키는 gitdir와 commondir(refs)를 감시합니다. 저장소의 하위 폴더를 프로젝트로 연 경우도 저장소 루트의 .git을 감시하면 함께 해결됩니다.
- 재현 확인자의 근거: 재현은 되지만 원본도 같아서 판정 규칙상 refuted입니다. 첫 캡처 시점에 맞춰 밖에서 git을 실행했습니다. worktree(verify-w-wt)는 밖에서 커밋하고 wt-external로 바꾼 뒤 12초가 지나도 패널이 wtbranch, 그래프 6건입니다(shots/verify-wt2-1.png). 일반 저장소(verify-w)는 같은 시험에서 plain-external로 갱신됩니다(verify-wplain2-1.png). 앱에서 초기화한 폴더(verify-init)는 밖에서 커밋한 q.txt가 계속 U이고 브랜치가 main이며, 탐색기에 갔다 와도 그대로입니다(verify-init-1·2.png). native projects.rs의 .git is_dir 검사와 git_actions.rs의 git_init(감시를 붙이지 않음)을 확인했습니다. 원본 src-tauri/src/domain/git/watch.rs:90-93과 capability.rs도 is_dir일 때만 감시를 붙입니다. 원본 git_init 명령도 감시를 붙이지 않고, query-client.ts는 refetchOnWindowFocus:false라 창으로 돌아와도 갱신되지 않습니다. 원본 앱은 실행하지 않고 코드로 판단했습니다.

### gitBranches-4. 브랜치와 같은 이름의 태그가 있으면 브랜치를 골라도 태그 커밋으로 detached HEAD가 되고 "전환했습니다"라고 안내함(원본도 같음)

- 심각도: minor, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/u1-dup.json
- 순서: 1) 브랜치 release/1.0이 있는 저장소에서 다른 커밋에 git tag release/1.0을 붙임. 2) Git 패널의 브랜치 목록에서 release/1.0을 고름.
- 원본 동작: 브랜치로 바뀌어야 함. 같은 저장소에서 git checkout release/1.0은 "Switched to branch 'release/1.0'"임. 원본도 같은 코드라 같은 결함이 있음(old-taide/crates/taide-git/src/service.rs:1587, 1686-1711).
- native 결과: HEAD가 태그의 커밋 e601871에서 분리됨(git status: ## HEAD (no branch)). 패널은 "HEAD", 알림은 "release/1.0 으로 전환했습니다". 이 상태로 커밋하면 브랜치에 들어가지 않음. 2회 확인. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots/u1-0.png
- 원인(점검자): crates/taide-git/src/service.rs:1607-1610 branch_checkout이 짧은 이름을 그대로 checkout_ref에 넘기고, 1707행의 revparse_ext가 태그를 브랜치보다 먼저 찾음. 원격 체크아웃과 새 브랜치 경로는 refs/heads/를 붙여 문제가 없음.
- 고치는 방법(점검자 제안): branch_checkout이 refs/heads/{name}을 넘기게 합니다.
- 재현 확인자의 근거: 재현은 되지만 원본도 같아서 판정 규칙상 refuted입니다. verify-u에서 브랜치 release/1.0을 고르면 태그 커밋 e601871로 detached HEAD가 됩니다. 패널은 HEAD이고 알림은 "release/1.0 으로 전환했습니다"입니다(shots/verify-u-1.png, git status '## HEAD (no branch)'). 같은 구성의 verify-uc에서 git checkout release/1.0은 ambiguous 경고 뒤 브랜치로 전환합니다. branch_checkout(native service.rs:1607, 원본 1587)과 checkout_ref는 diff가 같고, 원본 화면도 짧은 이름을 넘깁니다(git-panel-container.tsx:119-123).

### gitBranches-5. 메시지를 넣어 만든 태그가 커밋 그래프에 표시되지 않음(원본도 같음)

- 심각도: minor, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/g1-tags.json
- 순서: 1) 그래프의 커밋을 오른쪽 클릭 > 태그 만들기. 2) 이름과 메시지를 넣고 만듦.
- 원본 동작: 메시지 없이 만든 태그처럼 커밋 옆에 이름표가 보여야 함. 원본도 같은 코드라 같은 결함이 있음(old-taide/crates/taide-git/src/service.rs:1899 collect_refs_by_oid).
- native 결과: "태그를 만들었습니다"는 뜨지만 그래프에는 main과 v1.0-한글(메시지 없음)만 보이고 v2-annotated는 없음. 태그 삭제 메뉴에는 나옴. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots/g1t-7.png, g1t-8.png. 밖에서 만든 주석 태그(xm-0.png의 t-ann, u1-0.png의 주석태그)도 같음.
- 원인(점검자): crates/taide-git/src/service.rs:1919 collect_refs_by_oid가 태그 참조의 target()을 그대로 열쇠로 씀. 주석 태그는 이 값이 커밋이 아니라 태그 객체라 어떤 커밋과도 맞지 않음. 같은 파일의 tags()는 tag.target_id()로 풀어 씀.
- 고치는 방법(점검자 제안): 태그 참조를 peel_to_commit()으로 푼 커밋 id를 열쇠로 씁니다.
- 재현 확인자의 근거: 재현은 되지만 원본도 같아서 판정 규칙상 refuted입니다. verify-g에서 화면으로 메시지를 넣어 만든 ui-annot와 git tag -a로 만든 cli-annot는 그래프에 없습니다. 메시지 없는 ui-light와 cli-light는 보입니다(shots/verify-tags-1·2.png). for-each-ref로 앞의 둘이 tag 객체임을 확인했습니다. collect_refs_by_oid(native service.rs:1919, 원본 1899)는 diff가 같습니다. 원본 commit-graph.tsx도 이름표는 commit.refs만 그리고, tags 조회 결과는 태그 삭제 메뉴에만 씁니다. git tag -a로 붙인 릴리스 태그가 모두 안 보이므로 고칠 값어치는 있습니다.

### gitBranches-6. 커밋하지 않은 변경 때문에 원격 브랜치 체크아웃이 실패해도 로컬 브랜치는 만들어진 채 남음(원본도 같음)

- 심각도: minor, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/b5-stray.json
- 순서: 1) a.txt를 고쳐 둔 채, a.txt 내용이 다른 원격 전용 브랜치 origin/원격-전용을 브랜치 목록에서 고름. 저장소 두 개(b3, b5)에서 같은 결과.
- 원본 동작: 체크아웃이 실패하면 새 로컬 브랜치도 남지 않아야 함. 원본도 같은 코드라 같은 결함이 있음(old-taide/crates/taide-git/src/service.rs:1434 checkout_remote_branch).
- native 결과: "커밋되지 않은 변경 사항과 충돌하여 체크아웃할 수 없습니다"가 뜨고 현재 브랜치는 그대로지만, 로컬 브랜치 원격-전용이 새로 생겨 그래프에 나타남(git branch -vv로 확인). /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots/b5-0.png, b3-4.png
- 원인(점검자): crates/taide-git/src/service.rs:1468-1474 checkout_remote_branch가 로컬 브랜치를 먼저 만들고 checkout_ref를 부르며, 실패할 때 지우지 않음.
- 고치는 방법(점검자 제안): 이번 호출에서 만든 브랜치면 checkout_ref가 실패할 때 지우거나, 트리 체크아웃이 성공한 뒤 브랜치를 만듭니다.
- 재현 확인자의 근거: 재현은 되지만 원본도 같아서 판정 규칙상 refuted입니다. a.txt를 고친 verify-b에서 origin/원격-전용을 고르면 충돌 안내가 뜨고 현재 브랜치는 main 그대로입니다. 로컬 브랜치 원격-전용(추적 설정 포함)은 남아 그래프에 나타납니다(shots/verify-b-1.png, git branch -vv). 같은 상태의 verify-bc에서 git checkout -b 원격-전용 --track origin/원격-전용은 Aborting으로 끝나고 브랜치를 남기지 않습니다. checkout_remote_branch(native service.rs:1454, 원본 1434)는 diff가 같습니다.
