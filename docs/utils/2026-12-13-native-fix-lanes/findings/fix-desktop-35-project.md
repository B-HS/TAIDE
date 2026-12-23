# fix-desktop-35 project: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### workspace-1. ⌘B로 사이드바를 접고 앱을 다시 켜면 프로젝트 레일이 사라지고 되살릴 방법이 없음

- 심각도: blocker, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-workspace/scenarios/w8.json
- 순서: 1. 프로젝트를 열고 ⌘B로 사이드바를 접습니다. 2. 앱을 정상 종료합니다. 3. 다시 켭니다(scenarios/w8r1.run.json). 4. ⌘B를 두 번 누르고 한 번 더 껐다 켭니다(w8r2.run.json). 여러 프로젝트를 나란히 놓은 상태(w7.json, w7-restart.run.json)에서도 한 칸만 접혀 있으면 똑같이 재현됩니다.
- 원본 동작: 사이드바는 접힌 채로, 레일은 보이는 채로 복원돼야 합니다. old-taide/src/widgets/app-shell/project-shell.tsx의 persistSidebarCollapsed 설명은 사이드바 접힘을 칸마다 저장하는 값이라고 하고, docs/data-model.md 568~576행은 창 상태로 옮기는 일을 옛 데이터의 1회성 이행이라고 적습니다. 다만 원본 v0.3.0의 crates/taide-project/src/service.rs:334에도 같은 코드가 있어 원본에도 같은 결함이 있을 가능성이 높습니다(원본을 실행해 보지는 않았습니다).
- native 결과: 종료 직후에는 session.json의 windowChrome.sidebarRailCollapsed=false, layout.json의 shellView.sidebarCollapsed=true입니다. 재시작하면 true와 false로 뒤바뀝니다. 레일(프로젝트 전환, + 메뉴, 설정 단추)이 통째로 없어지고 접어 둔 사이드바는 펼쳐집니다(shots/w8-2restart.png, w7r-restored.png). 두 번째 재시작 뒤에도 레일이 없습니다(w8-5restart2.png). 명령 팔레트에서 '사이드바'로 찾으면 ⌘B 명령만 나오고(w8-4palette.png), native 코드에 레일을 다시 켜는 곳이 없어 session.json을 직접 고쳐야 합니다.
- 원인(점검자): crates/taide-project/src/service.rs:334~376의 promote_legacy_window_chrome가 세션의 창 상태가 기본값이면 언제나 실행됩니다. 지금도 쓰이는 shell_view.sidebar_collapsed를 옛 데이터로 보고 sidebar_rail_collapsed로 옮긴 뒤 지웁니다. 호출은 crates/taide-runtime/src/project_actions.rs의 restore_state입니다. crates/taide-runtime/tests/project_boot_restore_runtime.rs:92~95는 이 동작을 정상으로 단언합니다.
- 고치는 방법(점검자 제안): session.json에 windowChrome 필드가 아예 없을 때만 옮기고, sidebar_collapsed는 옮기지도 지우지도 않게 합니다. 이미 레일이 사라진 사용자를 위해, 켜고 끌 화면이 없는 sidebar_rail_collapsed=true는 부팅 때 false로 되돌리거나 레일 토글 명령을 둡니다. ⌘B로 접고 재시작하는 검사를 추가하고 기존 단언을 고칩니다.
- 재현 확인자의 근거: 판정 사유는 '원본도 같은 동작'이라는 기준뿐입니다. 결함 자체는 실재하므로 메인이 출시 전에 고칠지 따로 정해야 합니다. native 에서는 재현됐습니다(verify-w8.json, verify-w8r1·r2.run.json). ⌘B 직후 windowChrome.sidebarRailCollapsed=false, shellView.sidebarCollapsed=true 이고, 재시작하면 true/false 로 뒤바뀌어 레일이 사라지고 탐색기가 펼쳐집니다(shots/verify-w8-2restart.png). 다시 켜도 true 로 남고, 팔레트에서 '레일'은 결과가 없습니다(verify-w8-4palette.png). 원본 v0.3.0 은 crates/taide-project/src/service.rs:334~377 의 승격 함수가 diff 상 동일하고, taide-runtime/src/project_actions.rs 에서 부팅 때 호출합니다. 원본 ⌘B 도 src/widgets/app-shell/project-shell.tsx:110~117 에서 shellView.sidebarCollapsed 를 저장하고, app-shell.tsx:194 는 sidebarRailCollapsed 면 레일을 숨기며, 프론트에서 이 값을 되돌리는 호출은 없습니다. docs/acknowledge/2026-09-15-d62-project-split-groups-contract.md 도 레일을 접는 UI 를 만들지 않았다고 적습니다. 원본은 코드로만 확인했고 실행하지 않았습니다.

### workspace-3. 폴더가 없어진 프로젝트에서 파일 탭을 닫을 수 없고, 저장하지 않은 초안도 볼 수 없음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-workspace/scenarios/w11.json
- 순서: 1. gone 프로젝트에서 x.txt를 열고 종료합니다. 2. 폴더 이름을 바꾸고 다시 켭니다(w11r.run.json). 3. ⌘W와 탭의 X를 누릅니다. 저장하지 않은 편집이 있는 경우는 w10.json 뒤 w10r, w10u, w10v, w10w.run.json입니다.
- 원본 동작: 탭은 닫혀야 합니다. 원본의 탭 닫기는 배치만 바꾸고 초안 정리 실패는 무시합니다. 초안이 있으면 old-taide/src/widgets/editor-pane/editor-pane.tsx 365~398행처럼 원본 파일이 없다는 안내, 초안 내용, 다른 이름으로 저장 단추가 나와야 합니다. 원본의 file_list_mirrors(old-taide/crates/taide-runtime/src/file_actions.rs:150)는 폴더가 없어도 초안 목록을 줍니다.
- native 결과: 편집하지 않은 탭도 ⌘W와 X로 닫히지 않고 '열린 프로젝트 루트 밖의 경로입니다' 알림만 뜹니다(shots/w11r-1cmdW.png, w11r-2x.png). 초안이 있는 탭은 본문에 같은 빨간 글만 나오고(w10r-1missing.png) '저장 안 함'을 골라도 닫히지 않습니다(w10v-2.png, w10w-1discard.png). 초안 파일은 디스크에 남아 있어 폴더를 되돌리고 다시 켜면 복원됩니다(w10s-0.png).
- 원인(점검자): native/taide-native-app/src/tabs.rs:88의 close와 missing_draft.rs:59의 prepare가 root_guard::resolve_owning_project_or_cli_opened를 부릅니다. 이 함수는 프로젝트 폴더의 실제 경로를 구하지 못하면 그 프로젝트를 건너뛰고 오류를 돌려주므로, 닫기 전체가 취소되고 초안 찾기도 실패합니다.
- 고치는 방법(점검자 제안): tabs::close는 경로 확인에 실패해도 배치에서 탭을 지우고 초안 정리만 건너뜁니다. missing_draft::prepare는 탭이 속한 프로젝트 id와 저장된 경로 문자열로 초안을 찾습니다. 폴더가 없는 프로젝트로 두 경우를 검사합니다.
- 재현 확인자의 근거: 두 경우 모두 재현했습니다(verify-w11·w11r, verify-w10·w10r). 폴더 이름을 바꾸고 다시 켜면 편집하지 않은 x.txt 는 ⌘W 와 탭 X 모두 닫히지 않고 '열린 프로젝트 루트 밖의 경로입니다' 알림만 뜹니다(shots/verify-w11r-2x.png). 초안이 있는 y.txt 는 본문에 같은 오류만 나오고 '저장 안 함'으로도 닫히지 않습니다(verify-w10r-2discard.png). native tabs.rs 의 close 는 resolve_owning_project_or_cli_opened 실패를 ? 로 전파해 닫기 전체가 취소되고, missing_draft.rs 의 prepare 도 같습니다. 원본 layout_actions.rs:111~133 의 close_tab_and_finish 는 경로 확인 없이 배치만 바꾸고, editor-pane.tsx 355~400 은 초안 내용과 다른 이름으로 저장 단추를 보입니다(file_list_mirrors 는 프로젝트가 열려 있기만 하면 됩니다). 원본은 코드로만 확인했습니다. 초안 파일은 지워지지 않으므로 noticeable 이 맞습니다.

### workspace-4. 프로젝트를 열거나 닫아도 최근 항목이 갱신되지 않을 때가 많음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-workspace/scenarios/w20.json
- 순서: 1. alpha, beta, 한글 폴더를 차례로 엽니다. 2. 환영 화면의 최근 항목을 봅니다(w3b.json). 3. 한글 폴더와 beta를 차례로 닫고 레일의 + 메뉴를 엽니다(w20.json).
- 원본 동작: 열거나 닫을 때마다 목록이 새로 읽혀, 자기 자신을 뺀 모든 프로젝트가 나와야 합니다. old-taide/src/entities/project/project.query.ts의 useOpenProject와 useActivateProject는 성공할 때 PROJECT.ALL을 무효화하고, 환영 화면은 자기 프로젝트만 뺍니다(welcome-container.tsx의 recentProjectsExcludingSelf).
- native 결과: 세 프로젝트를 연 직후 beta가 목록에 없었습니다(3회 중 3회, shots/w3b-00.json, w3b-01.json, w3b-02.json). 나란히 놓은 뒤 3초를 더 기다려도 3회 중 2회는 그대로였습니다(w3b-20.json, w3b-22.json). 닫은 뒤에는 3회 중 1회 + 메뉴의 최근 항목이 통째로 비어 방금 닫은 두 프로젝트가 나오지 않았습니다(w20-12.json, w20-22.json). ⌘B처럼 다른 상태가 바뀌면 그때 갱신됩니다(w3-cmdB.png).
- 원인(점검자): native/taide-native-app/src/welcome.rs:62가 스냅샷의 메모리 주소(Arc::as_ptr)를 세대 번호로 씁니다. 옛 스냅샷이 해제된 자리에 새 스냅샷이 놓이면 주소가 같아 이미 읽은 것으로 판단하는 것으로 보입니다. 코드로 판단했고 주소를 직접 찍어 보지는 않았습니다.
- 고치는 방법(점검자 제안): 주소 대신 단조 증가하는 번호를 쓰거나, 마지막으로 읽은 Arc를 State에 들고 Arc::ptr_eq로 비교합니다. 프로젝트 목록이 바뀐 사건에서 invalidate를 부르는 방법도 있습니다.
- 재현 확인자의 근거: verify-w3b-0~3 네 번 중 두 번(1, 3)은 alpha, beta, 한글 폴더를 연 뒤 한글 폴더 환영 화면의 최근 항목에 beta 가 없었고 4초를 더 기다려도 같았습니다(shots/verify-w3b-1-b.png, 레일에는 네 프로젝트가 있음). verify-w20 세 번 중 한 번(세 번째)은 한글 폴더를 닫은 직후 목록이 갱신되지 않아 환영 화면에 alpha, sample 만 있고 + 메뉴의 최근 항목이 비었습니다. native welcome.rs 의 tick 은 Arc::as_ptr(snapshot) 을 세대 번호로 쓰며 옛 Arc 를 붙들지 않습니다. 주소 재사용이라는 원인은 코드 판단이고 주소를 직접 찍지는 않았습니다. 원본 project.query.ts 의 useOpenProject, useCloseProject, useActivateProject 는 PROJECT.ALL 을 무효화해 최근 항목을 다시 읽습니다. 기존 finding 에는 없습니다.

### gitChanges-1. 프로젝트를 바꾸면 사이드바가 Git 보기에서 파일 보기로 돌아감

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/v1-view.json
- 순서: 프로젝트 두 개를 연 상태에서 사이드바의 Git 단추를 누름 → 왼쪽 rail에서 다른 프로젝트를 누름 → 원래 프로젝트를 다시 누름
- 원본 동작: 보기가 Git으로 유지됨. 원본의 보기 상태는 ExplorerContainer의 useState(old-taide/src/widgets/explorer/explorer-container.tsx:58)이고, 그 위의 ProjectShell은 key 없이 projectId만 바뀜(old-taide/src/widgets/app-shell/shell-slot-tree-view.tsx:93, project-shell.tsx:151). explorer-panel.tsx:74의 주석도 프로젝트가 바뀔 때 위쪽이 다시 만들어지지 않는다고 적음
- native 결과: 다른 프로젝트로 가면 파일 보기가 나오고, 돌아와도 파일 보기임. PNG: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/v1-a-git.png, v1-b.png, v1-a-again.png. p1-persist.json에서도 돌아왔을 때 같음(p1-back.png). 커밋 메시지 초안은 남아 있음(v1-a-git-again.png)
- 원인(점검자): native/taide-native-ui/src/symbol-sidebar.rs의 Views::entry(119~129줄)가 slot의 프로젝트가 바뀌면 Sidebar::new로 통째로 새로 만들고, reconcile(106~115줄)도 프로젝트가 다른 항목을 지움. view가 이 구조체 안에 있어 기본값 Files로 돌아감
- 고치는 방법(점검자 제안): 프로젝트가 바뀔 때 view는 새 Sidebar로 넘기고 search, search_request, outline만 새로 만듦. reconcile은 slot이 없어졌을 때만 항목을 지우고 진행 중 검색 취소는 유지함. Git → 다른 프로젝트 → Git 유지 검사를 더함
- 재현 확인자의 근거: 새 저장소 두 개(alpha-proj, beta-proj)로 재현했습니다(scenarios/verify-f1-run1.json, verify-f1-run2.json). alpha에서 Git 보기 → beta는 Files → alpha로 돌아와도 Files입니다. beta를 Search로 두고 다녀와도 Files로 돌아갑니다(shots/verify-f1-a-git.png, verify-f1-b.png, verify-f1-a-again.png, verify-f1-b-again.png). native 원인은 symbol-sidebar.rs의 reconcile(106~117줄)과 entry(119~130줄)가 프로젝트가 바뀐 항목을 버리는 것입니다. 원본은 view가 explorer-container.tsx:58의 useState이고, shell-slot-tree-view.tsx와 project-shell.tsx:151에 key가 없어 보기가 유지됩니다(코드 확인, 원본 실행은 하지 않음). docs/quality-assurance/2026-10-02-m8-native-explorer-clipboard.md:53에도 원본은 상태를 유지한다고 적혀 있습니다. 정정: reconcile과 entry를 둘 다 고쳐야 합니다. symbol-sidebar-tests.rs의 'outline_진입은_..._교체와_닫힘에서_폐기한다'가 지금 동작을 단언하므로 함께 바꿔야 합니다. 원본은 search만 projectId로 다시 만들고 view는 남깁니다.
