# 2026-12-16 native lane fix-desktop-19 4/4: navigation

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19`(브랜치 `lane/fix-desktop-19`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`. 시작 시 앞 세 묶음(registry-view, files, windows-tabs)의 미커밋 변경 29개 파일과 새 파일 6개가 있었고 그대로 두고 이어서 작업했습니다.
- 대상: k19-navigation-history, k19-navigation-back, k19-navigation-forward
- 정본 결정: `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`(뒤로·앞으로 행), 묶음 지시의 k19-navigation-history 사양(메인 채택 결정). 원본 `src/` 에 위치 이력이 없으므로(지시의 조사: `navigationHistory`·`goBack`·`navigateBack` 0건) 이 두 문서가 사양의 전부입니다.
- 출발 구조: registry-view QA 3.2절(`NATIVE_ADDITIONS` 한 곳 선언, 등록부 꼬리, 전수 검사 기대표), windows-tabs QA 4절(`is_mac_only`), fix-desktop-4 navigation QA(열고 이동 경로와 판정 한 곳)
- GUI 는 실행하지 않았습니다.

`APP` = `native/taide-native-app/src`, `UI` = `native/taide-native-ui/src`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| k19-navigation-history | partial(2026-12-17 리뷰 반영으로 고침. 구현과 아래 검사는 그대로이고, 실제 App 검사가 없는 기록 경로와 열기 오류 항목의 동작이 남음, 14절) | 새 상태 모듈 `APP/navigation-history.rs`, 앱 연결 `APP/domains/navigation.rs`, 기록 표시 `APP/domains/editor.rs`·`APP/editor-locations.rs`·`APP/editor-problems.rs`, 창 닫기 `APP/domains/shell.rs`, 상태 필드 `APP/application.rs` | 단위 `navigation_history::tests` 15건, 실제 App `shortcut_audit_tests::navigation_history_tests` 10건(5절) |
| k19-navigation-back | fixed(mac). 다른 OS 는 기본 키 없음(4절) | `UI/keymap.rs`(`NATIVE_ADDITIONS`), `UI/keymap-defaults.json`, `UI/keybinding-commands.json`, `UI/command-registry.rs`(`Run::NavigateHistory`), `UI/intents/editor.rs`, `APP/shell_keymap.rs`, `APP/domains/editor.rs`, locale 3개 | 실제 App `navigation_history_tests` 의 ⌃- 검사들, 전수 검사 5건(55행), UI `keymap::audit_tests::뒤로_앞으로_기본_키는_mac에서만_…`, `추가한_단축키는_…`, `command_registry::tests::뒤로와_앞으로_명령은_…`, 앱 `command_dispatch::tests` 2건 |
| k19-navigation-forward | fixed(mac). 다른 OS 는 기본 키 없음(4절) | 위와 같음(같은 `Run` 의 `forward: true`) | 위와 같음(⌃⇧-) |

명령 id 는 결정 표의 제안 `navigation.back`·`navigation.forward` 를 그대로 확정했습니다. 등록부의 추가 명령은 id 앞부분이 분류 이름과 같습니다(`view.*` = View, `file.*` = File, `window.*` = Window, `tab.*` = Tab). 기존 분류 가운데 `keymap.category.editorNavigation`(en "Navigation") 이 같은 이름이라 그 분류를 쓰고(팔레트 "Navigation: Go Back"), 새 분류는 만들지 않았습니다. 두 명령 모두 `keymapId` 가 없고 같은 id 의 키맵 항목이 기본 키입니다(fix-desktop-15 의 `settings.open` 방식). 활성은 `Enablement::Always`(메인·보조 창, 프로젝트 유무와 상관없이. 갈 항목이 없으면 무동작).

## 2. 사양 표와 구현 위치

| 사양(묶음 지시) | 구현 |
| --- | --- |
| OS 창마다 이력 하나, 창이 닫히면 버림, 재시작 뒤 없음 | `APP/navigation-history.rs` `Windows`(키 = egui `ViewportId`, main 은 ROOT, 보조 창은 그 창 viewport). 보조 창이 닫히면 `APP/domains/shell.rs` `close_auxiliary_window` 가 `navigation.forget(viewport)`. 메모리에만 두고 저장하지 않음 |
| 항목: 프로젝트, 파일 경로, 커서(줄, 열). 코드 편집기로 연 파일 탭만 | `Location { project, path, line, column }`(줄·열은 1부터, 열은 UTF-16 단위로 `reveal_position`·문제 열기와 같은 좌표). 표본은 창의 포커스된 pane 의 활성 탭이 `TabKind::File` 이고, 그 탭의 코드 편집기 view(`ViewKey`)가 있고, 그 문서 키가 `DocumentKey::File(같은 경로)` 일 때만 만듦(`APP/domains/navigation.rs` `navigation_sample`). untitled·터미널·미리보기·설정·diff 는 표본이 없음 |
| 기록 시점 (가)(나)(다), 글자 입력은 현재 항목 위치만, 같은 줄은 한 번 | `History::record(location, cause, now)` 한 곳이 판정. `Cause` 는 `Jump`(위치 이동 요청), `User`(클릭·커서 명령), `Edit`(같은 문서의 revision 변화), `Settle`(입력·이동·편집 없이 보이게 된 위치: 탭 활성화 도착, view 상태 복원). 3절 표 |
| 크기 50, 넘으면 가장 오래된 것부터 | `HISTORY_LIMIT = 50`, `push` 의 `pop_front` |
| 뒤로·앞으로, 열고 이동 경로, 닫힌 탭이면 다시 엶, 그 창의 포커스된 pane 에 | `History::go(direction)` 가 대상 항목을 정하고 이동 중 상태를 둠. 앱은 `HostCommand::Editor(Command::OpenHistoryLocation)` 를 보내고 host(`APP/domains/navigation.rs` `open`)는 그 창의 포커스된 pane(`symbol_sidebar::window_tree`, main 은 `layout.focused_pane`, 보조 창은 그 창의 `focused_pane`)에 Problems 항목 열기와 같은 `domains::editor::open_problem`(→ `layout_open_tab`, 닫힌 파일이면 새 탭, 열린 탭이면 활성화)으로 엶. 응답은 기존 `apply_file_link_reply`(layout 적용 + `Reveals::queue`)로 처리되고 reveal 은 그 탭이 그려질 때 적용(fix-desktop-4 의 열고 이동 경로 그대로) |
| 이력 이동 자체는 새 항목을 만들지 않음 | 이동 중(`Move`)에는 `record` 가 아무것도 기록하지 않고, 대상 파일에서 `Jump` 이거나 대상 줄과 같은 줄이 보이면 이동이 끝나며 현재 항목 위치만 고침. `MOVE_TTL`(= `REVEAL_TTL` 5초) 안에 닿지 않으면 이동 상태를 풀고 다시 기록 |
| 이력 중간에서 새 위치가 기록되면 앞으로 항목을 버림 | `push` 의 `truncate(current + 1)` |
| 없는 대상: 그 항목을 빼고 같은 방향의 다음 항목으로, 오류 toast 없음, 갈 항목이 없으면 무동작 | 앱이 보낼 때 프로젝트가 열려 있지 않으면, host 가 프로젝트·layout·창의 pane·파일(`layout_actions::ensure_file_tab_target_exists`, 열기와 같은 선검증)이 없으면 `Ok(None)` 을 돌려주고 앱은 `History::skip` 으로 그 항목을 빼고 같은 방향으로 다시 보냄. 갈 항목이 없으면 떠난 자리를 현재 항목으로 둠. 그 밖의 열기 오류는 `History::cancel`(떠난 자리로) 뒤 기존 오류 toast(다른 열기 경로와 같음) |
| 구조: 화면과 분리된 작은 상태 모듈, 순수 함수 수준 검사, 이동 요청을 명령과 분리 | 상태 모듈은 egui·store 를 모르는 `History`(record·go·skip·cancel), 창 묶음 `Windows`(표본 → `Cause` 판정 한 곳), 표시 `TabMarks`. 이동 요청은 `NativeApplication::navigate_history(context, Direction)` 하나이고 명령(`Run::NavigateHistory { forward }` → `intents::editor::Intent::NavigateHistory`)은 이 함수를 부를 뿐이라 마우스 버튼·이력 목록은 같은 함수를 부르면 됩니다 |
| 뒤로 ⌃-, 앞으로 ⌃⇧-, `!terminalFocus` | `keymap-defaults.json` `{"id":"navigation.back","key":"-","mods":["ctrl"],"when":"!terminalFocus"}`, `{"id":"navigation.forward","key":"-","mods":["ctrl","shift"],"when":"!terminalFocus"}`. 다른 OS 는 4절 |

## 3. 기록 시점별 호출 위치

판정(새 항목인지, 현재 항목 위치만 고칠지)은 `History::record` 한 곳뿐이고, 아래 호출은 "무엇이 일어났는가"만 남깁니다. 기존 이동 경로마다 한 곳씩입니다.

| 기록 시점 | 호출 위치 | 판정(`History::record`) |
| --- | --- | --- |
| 창마다 표본 | `APP/application.rs` `show_window` 의 `self.shell.show(...)` 바로 뒤 `observe_navigation`(창의 그리기 한 번에 한 번, 명령 intent 적용 전) | 표본의 `Cause` 를 정해 `record` |
| (가) 활성 탭이 다른 코드 파일 탭으로 바뀜 | 표본이 다른 파일 | 새 항목. 입력·이동 표시 없이 도착한 탭(`Settle`)은 임시 항목이고, 입력 없이 이어서 같은 파일에 `Jump` 가 오면 그 항목을 고칩니다(다른 파일 정의 이동처럼 탭이 먼저 보이고 reveal 이 다음 프레임에 오는 경우, 중간의 복원 커서 항목을 남기지 않음). 떠나는 탭의 마지막 커서는 그 탭의 항목이 같은 파일의 이동마다 고쳐져 있어 이미 들어 있음 |
| (나) 열고 이동 응답의 reveal(정의·형식 정의·구현·참조의 다른 파일, peek 에서 열기, workspace symbol, breadcrumb 파일·심볼, outline, 팔레트 줄 이동·`@` 심볼, Problems 항목, 검색 결과, 문서 링크, 터미널 파일 링크, 이력 이동) | `APP/domains/editor.rs` 편집기 그리기의 `self.reveals.consume(...)` 적용 블록 끝(`self.navigation.jumps.note`) | `Jump`: 다른 파일이면 새 항목, 같은 파일이면 다른 줄일 때 새 항목(10줄 이하여도), 같은 줄이면 위치만 |
| (나) 편집기 위치 이동(같은 파일의 정의·참조·peek 에서 열기, 다른 파일 정의의 마지막 적용) | `APP/editor-locations.rs` `State::navigate`(`self.jumps.note`) | 같음 |
| (나) F8 진단 이동(같은 파일, 다른 파일) | `APP/editor-problems.rs` `show` 를 부르는 두 곳(`Provider::execute` 같은 파일, `State::opened` 다른 파일) | 같음 |
| (나) 같은 문서 안 링크 | `APP/domains/editor.rs` `editor_links::reveal_own` 이 `Ok(true)` 일 때 | 같음 |
| (다) 사용자 클릭·커서 명령 | 그 창 프레임의 raw 입력(키 누름, 포인터 버튼 누름. egui 위젯이 소비하기 전의 `input.raw.events`)과, 키맵·팔레트가 보내 다음 프레임에 적용되는 커서 명령(`APP/domains/editor.rs` `apply_document_edits_with_cursor` 의 cursor 클로저, `self.navigation.commands.note`) | `User`: 마지막 위치에서 10줄 넘게(`SAME_FILE_LINE_DISTANCE = 10`, 11줄부터) 떨어지면 새 항목, 아니면 위치만 |
| 글자 입력 | 같은 문서의 revision 이 바뀜 | `Edit`: 줄이 멀리 바뀌어도 위치만 |

표시(`TabMarks`)는 탭 id 로 남기고 그 탭이 창의 표본이 될 때 한 번 읽고 지웁니다. 세 곳(`Windows`, `editor_locations::State`, `editor_problems::State`)에 있는 것은 그 경로의 함수가 닿을 수 있는 상태가 다르기 때문이고(편집기 위치·문제 Provider 는 앱 상태에 닿지 않음), 판정은 하지 않습니다.

## 4. 다른 OS (공통 규칙 5)

- 치환 결과: ⌃- 는 `mods: ["ctrl"]` 라 다른 OS 에서도 Ctrl+- 이고, 이것은 `font-size-down`(mod+- = Ctrl+-)과 같은 키입니다. 앞으로의 Ctrl+Shift+- 는 기존 키와 겹치지 않지만 결정 표가 두 키를 한 항목으로 다루고(VS Code Windows 값은 둘 다 Alt+Left·Alt+Right), 한쪽만 키를 두면 짝이 어긋나므로 둘을 같이 다뤘습니다.
- 키맵 형식(`keymap-defaults.json` 항목은 키 하나)은 OS 별 기본 키를 담지 못합니다(windows-tabs QA 4절과 같은 판정). 형식을 넓히지 않고 `NativeAddition::is_mac_only = true` 로 다른 OS 에서는 기본 키 없이 둡니다. 다른 OS 의 키 바인딩 편집기 행은 미지정으로 보이고 사용자가 지정한 키는 동작합니다(UI `추가한_단축키는_…` 의 비 mac 재지정 단언).
- 겹침 검사(UI `keymap::audit_tests::뒤로_앞으로_기본_키는_mac에서만_ctrl_빼기이고_cmd_빼기와_다른_os의_ctrl_빼기는_글꼴_줄이기로_남으며_터미널에서는_넘긴다`): mac 에서 ⌃- → `navigation.back`, ⌃⇧- → `navigation.forward`, ⌘- → `font-size-down`(수식 키가 달라 겹치지 않음), 터미널 포커스에서 두 키는 `Passes`. 비 mac 에서 Ctrl+- 는 모든 포커스에서 `font-size-down`, Ctrl+Shift+- 는 두 명령이 아님. 표기는 mac "⌃-"·"⌃⇧-", 비 mac 빈 키.
- 소유자 검사(UI `추가한_단축키는_…`, mac·비 mac): 앱 키맵 모든 항목, 편집기 키맵 mac·win·linux 항목과 `decide_editor`, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, macOS 시스템 단축키 8개에서 ⌃-·⌃⇧- 의 소유자가 없음. 편집기 키맵 자료(`editor-keymap-defaults.json`, `editor-widget-keymap-defaults.json`)에는 `-` 키 항목이 하나도 없음(`grep -c "\"-\""` 0건). 비 mac 은 기본 키가 없어 겹칠 키가 없고, 키 바인딩 편집기 fixture 충돌 표(`ADDED_CONFLICTS`)와 `NON_MAC_LABEL_OVERLAPS` 는 바뀌지 않았습니다.
- 코드 대조(고정 키): 터미널은 ⌃- 를 보내지 않고(`native/taide-native-terminal/emulator/src/input.rs` 216-228, `-` 는 control 문자 표에 없음) ⌃⇧- 는 `_` 로 0x1F 를 보냅니다(207-209). `!terminalFocus` 라 두 키 모두 터미널로 갑니다. 탐색기(`UI/explorer.rs`)와 편집기 본문(`UI/editor_surface.rs` `command_action`)에 ⌃- 고정 키는 없습니다.

## 5. 실패 검사 → 통과 기록

순서는 (1) 선언·자료·UI 검사 → 실패 확인 → 실행 경로 연결, (2) 상태 모듈 뼈대(빈 함수)와 단위 검사 → 실패 확인 → 구현, (3) 실제 App 검사(명령 intent 는 아무것도 하지 않는 자리만 둔 상태) → 실패 확인 → 앱 연결입니다. 제품 코드를 되돌려 재현하지 않았습니다(04 문서 1.3).

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 필터 `keymap keybinding command_registry command_palette`(선언·자료·검사만 더하고 `execution()` 연결 전) | 119건 중 4건 실패: 등록부 꼬리 두 명령 `"isUnavailable": Bool(true)`(`command_registry는_원본_전체명령의_…`), `뒤로와_앞으로_명령은_…` `navigation.back left: None right: Some(NavigateHistory { forward: false })`, `키바인딩_편집기의_모든_기본_키는_…`(실행되는 id 집합에 두 명령 없음), `추가한_단축키는_…` `navigation.back`(행이 실행 불가) | `execution()` 두 팔 연결 뒤 119건 통과. 새 UI 검사 `뒤로_앞으로_기본_키는_mac에서만_…` 은 키 판정·표기·소유자 검사라 자료를 넣은 첫 실행부터 통과(실행 경로와 무관한 키맵 판정) |
| 앱 단위 `navigation_history`(뼈대: `record`·`go`·`skip`·`cancel` 이 아무것도 하지 않음) | 15건 중 14건 실패(예: `left: [] right: [("a.rs", 10), ("b.rs", 40)]`, `go` 의 `unwrap()` on `None`, `left: 0 right: 50`). 통과 1건은 `TabMarks` 검사(뼈대에 구현이 있었음) | 구현 뒤 15건 통과 |
| 앱 `navigation_history_tests command_dispatch`(실제 App 9건 + dispatch, intent 처리 자리만 있고 표본·이동 없음) | 19건 중 9건 실패: 실제 App 8건이 `recorded=None; entries=[]`(예: `phase=the first tab is recorded; shown=Some(("a.txt", 1)); recorded=None`), 정의 이동 검사 `phase=the source line is recorded`, 두 프로젝트 검사 `phase=alpha is recorded`, dispatch `명령_실행은_…` `navigation.back`(intent 없음). 통과한 실제 App 1건은 터미널 포커스 검사(키가 터미널로 가고 이력이 움직이지 않는 동작을 지키는 검사) | 앱 연결 뒤 38건 통과·1건 실패(아래 줄) |
| 실제 App `같은_파일의_글자_입력은_…`(앱 연결 뒤 첫 실행) | `left: [("a.txt", 1)] right: [("a.txt", 26), ("a.txt", 1)]`: ⌘↑ 의 25줄 이동이 새 항목 대신 위치 고침이 됨. 임시 진단(`eprintln`, 지움)으로 원인 확인: 표본의 입력 판정이 `input.events` 를 봤는데 편집기가 키 이벤트를 소비해 표본 시점에 비어 있었음(`Edit line=26 … user=false`, `Settle line=1 … user=false`) | 입력 판정을 위젯이 소비하기 전의 `input.raw.events` 로 고친 뒤 통과(진단: `User line=1 … user=true`, `User line=22`, 뒤로 `Jump line=11`) |
| 같은 원인의 두 번째 경로 | 키맵·팔레트가 보낸 커서 명령은 다음 프레임의 `apply_document_edits_with_cursor` 에서 적용되어 그 프레임에는 입력이 없음(코드 대조) | cursor 클로저에 `navigation.commands.note` 를 더함. 이 표시를 단언하는 실제 App 검사 `팔레트로_실행해_다음_프레임에_적용되는_커서_명령도_…` 는 표시를 넣은 뒤에 써서 고치기 전 실패 출력은 없음(표시가 없으면 `Settle` 로 위치만 고쳐 기대 3항목이 2항목이 되는 검사) |
| 앱 `navigation shortcut_audit command_dispatch`(마지막 코드, fmt 전) | — | 71건 통과(72.73초): 단위 15, 실제 App 10, 전수 검사 5(55행), 기존 shortcut 검사, dispatch |

### 5.1 기존 검사를 바꾼 이유

| 검사 | 바꾼 것 | 이유 |
| --- | --- | --- |
| UI `command_registry::tests::실행경로는_…` | 제외 팔에 `Run::NavigateHistory { .. }` | 앞 묶음과 같은 처리(새 명령은 별도 검사가 단언) |
| 앱 `command_dispatch::tests` `PROJECTLESS_KEYMAP_ACTIONS` | 24 → 26 | 두 명령은 활성 `Always` 라 프로젝트 없이도 받음(갈 항목이 없으면 무동작) |
| 앱 `command_dispatch::tests::명령_실행은_…` | 메인·보조 창, 포커스 있음·없음에서 두 id 가 `Intent::NavigateHistory { forward }` 로 해석됨을 더함 | 새 명령의 intent 단언 |
| 앱 전수 검사(`APP/application-shortcut-audit-tests.rs`) | 기대표 두 행(터미널 열 `Unchanged`, 나머지 `Navigates("b.txt")`), `prepare` 끝에서 두 행만 그 창의 이력을 심음(`seed_navigation`: 뒤로는 [b, a], 앞으로는 [a, b] 에서 a 로 돌아온 상태), `Expect::Navigates` 판정(시작 pane 의 활성 탭이 그 파일) | 빈 이력이면 명령이 돌아도 아무것도 바뀌지 않아 키가 명령에 닿았는지 가릴 수 없음. 터미널 열도 같은 이력을 심어, 키가 명령에 닿았다면 b.txt 가 활성이 되어 `Unchanged` 가 실패하게 함 |
| 앱 `view_toggle_tests` 의 `Scene::terminal_screen` | `pub(super)` | 새 검사 모듈이 터미널 화면을 같은 방법으로 읽음(동작 무변경, 이 lane 의 앞 묶음 파일) |

## 6. 실제 App 검사 설계

- 새 검사 파일 `APP/application-navigation-history-tests.rs` 는 전수 검사 모듈의 자식입니다(`window_tab_tests` 와 같은 자리). 진입 경로는 실제 키 입력(`egui::Event::Key` ⌃-·⌃⇧-, F12, ⌘↑, ↓, Enter)과 controller `ShellMutation::ActivateTab`·`FocusPane`·`FocusSlot`(탭 누름·pane 누름이 보내는 것과 같은 변이), 기존 host 명령 `Command::CloseTab`, `NativeApplication::close_project`, 팔레트 실행(`run_palette`)입니다.
- 기다리기는 단언할 상태 자체(그 창의 포커스된 pane 에 보이는 파일·줄 `shown`, 이력의 현재 항목이 이동 중이 아님 `recorded`)를 기다립니다. sleep·재시도 없음, 시간 제한은 기존 `DEADLINE`(10초) 그대로입니다. 프레임을 멈추고 잠금을 쥐는 순서 주입은 쓰지 않아(fix-desktop-9 의 잠금 전제 단언이 필요한 형태가 아님) mutation 잠금 교착 경로가 없습니다. 정의 이동 검사는 fix-desktop-4 와 같이 `quiesce_file_observations` 로 시작 감시자 관찰을 정착시킨 뒤 시작합니다.
- 두 프로젝트 검사는 새 도우미 `launch_two_projects`(두 slot, alpha 에 a.txt·c.txt, beta 에 b.txt)를 씁니다.

가져다 쓴 검사 도우미(서명이 바뀌면 새 검사도 고쳐야 함): 전수 검사 모듈의 `Scene`(`step`·`wait`·`probe`·`window_tree`·`window_viewport`·`start_leaf`)·`launch_scene`·`prepare`·`default_strokes`·`press_default`·`key_events`·`command`·`step_until`·`launch_without_projects`·`tab`·`leaf`, `view_toggle_tests` 의 `Scene::terminal_screen`, `application/project_rail_tests` 의 `Fixture`·`isolated_state`·`insert_project`·`project_ref`·`launch`·`step`, `application/selection_ranges_tests` 의 `run_palette`, fix-desktop-11 목록 파일 `application-inlay-hints-tests.rs` 의 `fixture_with_view_state`·`body_view`·`key`·`paint`·`quiesce_file_observations`·`wait`(읽기만 함. fix-desktop-4 의 open-and-go 검사가 같은 도우미를 씀).

## 7. 원본과 다르게 둔 점

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 위치 이력, ⌃-·⌃⇧- 와 두 명령 | 없음(`src/` 에 이력 없음) | 있음 | 2026-12-16 사용자 지시, 메인 채택 표와 묶음 지시 사양 |
| 같은 파일 사용자 이동의 기준 | (VS Code: 줄 차이 10 미만이면 비슷함으로 보고 고침) | 10줄 넘게(11줄부터) 새 항목 | 묶음 지시("10줄 이하 이동은 기록 없음, 11줄 이동은 기록") |
| 같은 파일 10줄 이하 이동·글자 입력 | (VS Code 도 비슷하면 현재 항목을 고침) | 새 항목 없이 현재 항목 위치를 마지막 커서로 고침. 그래서 다음 10줄 비교도 마지막 커서 기준 | 사양 "(가) 떠나는 탭의 마지막 커서 위치"를 같은 규칙으로 지키고 VS Code 와 같음. 글자 입력은 줄이 멀리 바뀌어도 새 항목 없음(사양) |
| 탭 도착 직후 같은 파일의 위치 이동 | (VS Code 는 편집기를 열 때 선택을 함께 넘겨 중간 상태가 없음) | 입력 없이 도착한 탭 항목(임시)을 이어서 오는 위치 이동이 고침 | native 는 열기 응답과 reveal 이 다른 프레임에 와서 그 사이에 복원 커서가 보임. 그 중간 위치를 이력에 남기지 않기 위한 것(5절 첫 실제 App 검사) |
| 다른 OS 기본 키 | 없음 | 없음(지정 가능) | 4절 |
| 이력 이동의 대상 pane | (VS Code: 항목의 편집기 그룹) | 그 창의 포커스된 pane | 묶음 지시 |
| 메인 창에서 다른 프로젝트 항목으로 이동 | — | 연 뒤 그 프로젝트가 포커스된 slot 이 아니면 `ShellMutation::ActivateProject`(untitled 심볼 reveal 이 메인 창에서 쓰는 것과 같은 변이) | 창의 위치는 포커스된 slot 의 프로젝트로 정해지므로 그 프로젝트를 보여야 이동이 닿음. 실제 App 검사 없음(10절) |
| 이동 중의 다른 위치 | — | 대상에 닿거나 5초(`REVEAL_TTL`)가 지날 때까지 기록하지 않음 | 이동 자체가 새 항목을 만들지 않게 함(사양). 그 사이 사용자가 다른 곳을 눌러도 기록되지 않는 짧은 구간이 있음 |

## 8. 키 소유자 검사 결과

| 키 | mac | 비 mac | 코드 대조(고정 키) |
| --- | --- | --- | --- |
| ⌃- | 소유자 없음(⌘- 는 `font-size-down`, 수식 키가 다름. 편집기 키맵·위젯·키 바인딩 편집기 행·macOS 시스템 단축키에 없음) | 기본 키 없음. Ctrl+- 는 그대로 `font-size-down` | 터미널: `!terminalFocus` 라 터미널로 가고 터미널은 보내는 바이트가 없음. 탐색기·편집기 본문 고정 키 없음 |
| ⌃⇧- | 소유자 없음 | 기본 키 없음. Ctrl+Shift+- 는 두 명령이 아님 | 터미널: 0x1F(`^_`)를 보냄(실제 App 검사가 echo 확인) |

## 9. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 파일 A 의 10행 근처에 커서를 두고 F12 로 다른 파일 B 의 정의로 이동, ⌃-, ⌃⇧- | ⌃- 로 A 10행, ⌃⇧- 로 B 의 정의 위치. 오류 toast 없음 | 2·3절 |
| 탭 A·B·C 를 차례로 눌러 연 뒤 ⌃- 두 번, ⌃⇧- 한 번 | A, 그다음 B | 3절 |
| 뒤로 간 상태에서 다른 탭을 누른 뒤 ⌃⇧- | 아무 일 없음(앞으로 항목이 지워짐) | 2절 |
| 한 파일에서 몇 줄 아래를 누르고 ⌃- | 같은 파일의 앞 위치로 가지 않고 그 전 파일(또는 그 전 항목)로 감. 화면 밖 먼 줄(11줄 넘게)을 누른 뒤 ⌃- 는 누르기 전 위치로 감 | 3절 |
| 빈 줄에서 Enter 를 여러 번 친 뒤 ⌃- | 입력 시작 위치로 가지 않음(입력은 기록 안 함) | 3절 |
| 탭 B 를 닫고 ⌃- | B 가 그 창의 포커스된 pane 에 다시 열리고 그 위치로 감 | 2절 |
| 파일 B 를 Finder 에서 지운 뒤 ⌃- | B 를 건너뛰고 그 앞 항목으로, 오류 toast 없음 | 2절 |
| 프로젝트 두 개를 나란히 열고 오간 뒤 한 프로젝트를 닫고 ⌃- | 닫은 프로젝트 항목을 건너뜀, toast 없음 | 2절 |
| 탭을 새 창으로 옮긴 보조 창에서 탭을 바꾼 뒤 ⌃- | 그 보조 창만 바뀌고 메인 창은 그대로. 보조 창을 닫았다 다시 만들면 이력이 비어 있음 | 2절 |
| 터미널에 초점을 두고 ⌃-, ⌃⇧- (예: `cat` 실행 중) | 이력 이동 없음. ⌃⇧- 는 셸에 `^_` 로 보임 | 4·8절 |
| 이력이 없는 새 창(Welcome)에서 ⌃-·⌃⇧- | 아무 일 없음, 안내 없음 | 2절 |
| 명령 팔레트에서 "Go Back", "Go Forward" 검색 | "Navigation: Go Back"(⌃-), "Navigation: Go Forward"(⌃⇧-) 행, 실행 결과는 키와 같음 | 1절 |
| 키 바인딩 편집기에서 두 행을 다른 키로 바꾸기, 초기화, 해제 | 새 키로만 동작, 초기화하면 ⌃-·⌃⇧-, 해제하면 키 없음 | 1절 |
| 한글 입력기를 켠 상태(조합 없이)에서 ⌃-·⌃⇧- | 영문 입력기와 같은 결과 | audit QA 3.4 물리 키 판정 |
| 마우스의 뒤로·앞으로 버튼 | 아무 일 없음(범위 밖) | 묶음 지시 |

## 10. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| (나) 경로별 실제 App 검사 | 참조·형식 정의·구현, peek 에서 열기, outline, breadcrumb, workspace symbol, 팔레트 줄 이동, Problems 항목, 검색 결과, 문서 링크, F8, 같은 문서 링크로 이동한 뒤 ⌃- | 실제 App 검사는 다른 파일 정의(F12)와 이력 이동이 지나는 reveal 소비 지점·`State::navigate` 까지. 나머지는 같은 표시 지점을 지나는 것을 코드 대조로 확인(3절 표, fix-desktop-4 QA 2·3절의 경로 표) | 어떤 경로가 표시 지점을 거치지 않으면 그 이동이 `Settle`(위치만 고침)로 기록됨 | 그 경로를 바꿀 때 |
| 마우스 클릭으로 같은 파일 커서 이동 | 편집기 본문을 눌러 11줄 넘게 이동 | 클릭 좌표를 줄로 맞추는 대신 키 이동(↓ 10·11번, ⌘↑)으로 같은 입력 판정(`raw.events` 의 누름)을 단언 | 낮음(포인터 버튼 누름도 같은 판정) | 사용자 실기 보고 때 |
| 메인 창의 다른 프로젝트 항목으로 이동할 때 slot 전환 | 두 프로젝트를 나란히 열고 B 프로젝트로 간 뒤 A 를 다시 포커스하지 않은 채 A 항목으로 ⌃- | 닫은 프로젝트 검사는 같은 프로젝트로 돌아가는 경우만 지남 | `ActivateProject` 가 slot 을 바꾸지 않으면 이동이 5초 뒤 풀림 | 다중 프로젝트 이력 보고 때 |
| 열기와 reveal 사이의 사용자 입력 | 다른 파일 정의로 이동이 끝나기 전에 키를 누르거나 누름 | 사람 손으로 드묾 | 도착한 탭의 복원 커서 항목이 하나 더 남을 수 있음 | 보고가 있을 때 |
| 표시가 남는 탭 | 위치 이동이 창의 포커스된 pane 이 아닌 pane 의 탭에 적용된 경우 | 표시는 그 탭이 다음에 표본이 될 때 지워짐 | 그 탭의 다음 도착이 임시가 아닌 항목이 됨. 닫힌 탭 id 가 집합에 남음(탭 하나당 id 하나) | 보고가 있을 때 |
| 51번째 항목 | 이력 50개를 채운 뒤 한 번 더 기록 | 상태 모듈 단위 검사만(앱의 기록도 같은 `record`) | 낮음 | 상한을 바꿀 때 |
| 비 mac 실제 App | Linux·Windows | 이 환경은 mac. UI 검사가 비 mac 키 판정·미지정·글꼴 줄이기 유지를 단언 | 기본 키가 없으므로 키 겹침 위험은 없음 | 비 mac 배포 검증 때 |
| 보조 창의 편집기 밖 초점 열, `main_unfocused_step` | fix-desktop-16 QA 9절 부채 그대로 | 같음 | 같음 | 같음 |
| 터미널의 ⌃- | 터미널 포커스에서 ⌃- | 터미널이 보내는 바이트가 없어 "터미널로 감"을 화면으로 볼 수 없음. ⌃⇧- 의 `^_` echo 와 이력 무변화·sentinel 로 단언 | 낮음 | 터미널 키 인코딩을 바꿀 때 |

## 11. 새 문구 키

| 키 | en | ko | ja | 이유 |
| --- | --- | --- | --- | --- |
| `keymap.navigateBack` | Go Back | 뒤로 이동 | 戻る | 뜻이 맞는 기존 키가 없음(`snippetEditor.backToSettings`·`themeEditor.backToSettings` 는 "Back to Settings", `tab.moveToMainWindow` 는 창 이동) |
| `keymap.navigateForward` | Go Forward | 앞으로 이동 | 進む | 같음 |

세 카탈로그에 같은 키를 알파벳 순서 자리(`keymap.moveTabToGroupRight` 뒤)에 넣고, 카탈로그 검사가 요구하는 `crates/taide-locale/src/service.rs` `MESSAGE_NAMESPACES` 의 `keymap` 이름공간에 두 이름을 더했습니다(앞 묶음과 같은 방식). 분류는 기존 `keymap.category.editorNavigation`.

## 12. 바꾼 파일과 사유

| 파일 | 사유 |
| --- | --- |
| `APP/navigation-history.rs`(새 파일), `APP/navigation-history-tests.rs`(새 파일) | 상태 모듈과 단위 검사 15건 |
| `APP/domains/navigation.rs`(새 파일), `APP/domains/mod.rs`(한 줄) | 창마다 표본, 이동 요청, host 열기, 응답 처리 |
| `APP/lib.rs`(두 줄) | 모듈 선언 |
| `APP/application.rs` | `navigation` 상태 필드와 초기화, `AppSurfaces.navigation`, `show_window` 의 표본 호출 한 줄 |
| `APP/domains/editor.rs` | `Command::OpenHistoryLocation`·`Reply::HistoryLocationOpened` 와 host·응답 팔, `open_problem` `pub(super)`, `Intent::NavigateHistory` 처리, 표시 세 곳(reveal 소비, 같은 문서 링크, 커서 명령) |
| `APP/editor-locations.rs`, `APP/editor-problems.rs` | `jumps` 필드와 표시 한 곳·두 곳 |
| `APP/domains/shell.rs`(한 줄) | 보조 창 닫힐 때 이력 버림 |
| `APP/shell_keymap.rs` | `Run::NavigateHistory` → intent |
| `APP/command-dispatch.rs` | 검사(5.1절) |
| `APP/application-shortcut-audit-tests.rs` | 기대표 두 행, `Expect::Navigates`, 이력 심기, 새 검사 모듈 선언 |
| `APP/application-navigation-history-tests.rs`(새 파일) | 실제 App 검사 10건 |
| `APP/application-view-toggle-shortcut-tests.rs` | `terminal_screen` `pub(super)` |
| `UI/keymap.rs` | `NATIVE_ADDITIONS` 두 항목(14개, 둘 다 `is_mac_only`) |
| `UI/keymap-defaults.json`, `UI/keybinding-commands.json` | 두 키맵 항목(55개), 두 명령(223개) |
| `UI/command-registry.rs` | `Run::NavigateHistory { forward }`, `execution` 두 팔, 검사(새 1건, 제외 팔) |
| `UI/intents/editor.rs` | `Intent::NavigateHistory { forward }` |
| `UI/keymap-audit-tests.rs` | 새 검사 1건 |
| `crates/taide-locale/resources/locales/{en,ko,ja}.json`, `crates/taide-locale/src/service.rs` | 새 키 2개(11절) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | commands-ui-115 추가 |
| `docs/handoff/native-completion/16-remaining-commands-ui.md` | 갱신 한 줄 |

fix-desktop-11 목록 파일은 읽기만 했고(`application-inlay-hints-tests.rs` 도우미를 가져다 씀) 고치지 않았습니다. `src/shared/api/bindings.ts` 는 바뀌지 않았습니다(`git status`). 문서가 지시와 달랐던 점: 없음(원본에 이력이 없다는 조사는 지시와 같음).

## 13. 고치기 전후 통과 수와 검증 명령

모든 cargo 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19` 를 붙였습니다. `…` 는 worktree 입니다.

| 범위 | 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1192 통과, 실패 0(lib 600) | 38 바이너리 1194 통과, 실패 0(lib 602, +2 새 검사) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- keymap commands shortcut_audit navigation open_and_go auxiliary tab --test-threads=2 --skip <휴지통 3건>` | 178 통과, 실패 0, 1285 제외, 104.97초 | 203 통과, 실패 0, 1285 제외, 114.07초(+25 = 단위 15 + 실제 App 10, 전수 검사 5건은 55행). 흔들려 재실행한 검사 없음(보조 창 theme preview 시간 초과·시스템 글꼴 panic 도 나오지 않음) |

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI 위 전체(고치기 전) | 0 | 1192 통과 |
| 앱 위 필터(고치기 전) | 0 | 178 통과 |
| UI `cargo test --quiet --features native-host,inspection --lib -- keymap keybinding command_registry command_palette`(선언·자료·검사만) | 101 | 119 중 4 실패(5절) |
| 같은 명령(`execution()` 연결 뒤) | 0 | 119 통과 |
| 앱 `cargo test --quiet --lib -- navigation_history --test-threads=2`(뼈대) | 101 | 15 중 14 실패. 이 실행 하나는 규칙과 달리 경고를 거르려고 셸 파이프(`2>&1 \| grep -v …`)를 썼고, 그 종료 코드는 grep 의 것이라 판정에 쓰지 않았습니다(출력의 `test result: FAILED. 1 passed; 14 failed` 로 판정) |
| 같은 명령(구현 뒤, 파이프 없음) | 0 | 15 통과 |
| 앱 `cargo test --quiet --lib -- navigation_history_tests command_dispatch --test-threads=2`(앱 연결 전) | 101 | 19 중 9 실패(5절) |
| 앱 `cargo test --quiet --lib -- navigation command_dispatch --test-threads=2`(연결 뒤 두 번) | 101, 101 | 39 중 38 통과·1 실패(⌘↑ 이동이 위치 고침이 됨, 5절) |
| 앱 `cargo test --quiet --lib -- 실제_app_같은_파일의_글자_입력은 --test-threads=1 --nocapture`(임시 진단 출력, 두 번) | 101, 0 | 원인 확인 → `raw.events` 로 고친 뒤 통과. 임시 진단은 지움 |
| 앱 `cargo test --quiet --lib -- navigation shortcut_audit command_dispatch --test-threads=2` | 0 | 71 통과(72.73초) |
| UI·앱 `cargo fmt` | 0, 0 | 바꾼 파일은 이 묶음 파일뿐(`git status`, fix-desktop-11 목록 파일 없음, `src/`·`src-tauri`·Cargo 파일 무변경) |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | vendored eframe·egui·wry 기존 경고뿐(앱 소스 진단 없음) |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets` | 0 | 같은 기존 경고뿐 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | vendored egui 기존 deprecated 경고 1건뿐 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 같은 기존 경고뿐 |
| UI 위 전체(고친 뒤) | 0 | 1194 통과 |
| 루트 `cargo test --quiet --manifest-path …/Cargo.toml -p taide-locale` | 0 | 20 통과(새 키 2개 등록 포함) |
| 앱 위 필터(고친 뒤, fmt·clippy 뒤 마지막 코드) | 0 | 203 통과 |
| 앱·UI·`-p taide-locale` `cargo fmt -- --check` | 0, 0, 0 | 통과 |

`string_audit` 는 `commands` 필터(`domains::commands::string_audit_tests`)에 들어 있어 위 앱 필터 실행에 포함됩니다(새 사용자 문구는 카탈로그 키뿐). `command_dispatch` 검사는 앱 필터 이름에 걸리지 않아 71건 실행에서 돌았고, 그 뒤 바뀐 것은 `cargo fmt` 의 줄바꿈뿐입니다.

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), 필터 없는 앱 전체, 휴지통 검사, `tests/explorer-delete.rs`, 비 mac 실행, GUI.

## 14. 리뷰 반영 (2026-12-17)

리뷰의 과대 판정·비차단 항목 가운데 이 묶음에 해당하는 것입니다. 코드는 바꾸지 않았습니다(차단 항목과 검사 변경은 registry-view QA 13절).

| 리뷰 항목 | 판정 | 반영 |
| --- | --- | --- |
| 기능표 commands-ui-115 `complete` 가 모든 기록 경로를 검사한 것처럼 읽힘 | 맞음 | 기능표 행을 partial 로 낮추고 "남은 것" 에 실제 App 검사가 지나는 경로(F12 다른 파일 정의, 탭 활성화, 커서 키, 팔레트 커서 명령, 이력 이동)와 코드 대조만 한 경로(10절 첫 행 + 터미널 파일 링크, 마우스 클릭, 메인 창 다른 프로젝트 `ActivateProject`)를 나눠 적음. 1절 판정도 partial |
| 열기 오류 항목에 갇힘(`apply_history_location_reply` 의 `Err` → `History::cancel` + 오류 toast) | 맞음(동작 설명). 결함 판정은 하지 않음 | 아래 14.1 |
| 루트 필드 규칙(03 14절, 04 1.9)과 다름: `NativeApplication.navigation`, `AppSurfaces.navigation`, `editor_locations::State.jumps`, `editor_problems::State.jumps` | 맞음 | 아래 14.2 |
| `TabMarks` 가 가져가지 않는 탭 id 를 남김 | 이미 10절 "표시가 남는 탭" 에 있음 | 변경 없음 |

### 14.1 열기 오류 항목

- 코드: `APP/domains/navigation.rs` `apply_history_location_reply` 는 host 가 `Ok(None)`(프로젝트·layout·pane·파일이 없음, `layout_actions::ensure_file_tab_target_exists` 선검증)을 돌려주면 `History::skip` 으로 그 항목을 빼고 같은 방향으로 다시 보내고, `Err`(그 밖의 열기 오류, 예: 읽기 권한 없음)이면 `History::cancel` 로 떠난 자리를 현재 항목으로 두고 다른 열기 경로와 같은 `report`(오류 toast)를 냅니다.
- 결과: 늘 열기에 실패하는 항목이 있으면 그 방향으로 누를 때마다 같은 toast 가 나오고 그 항목을 지나 더 갈 수 없습니다. 자동으로 되풀이하지는 않습니다(누를 때 한 번).
- 판정: 묶음 지시 사양은 "없는 대상"(없어진 파일·닫힌 프로젝트)만 "빼고 다음 항목으로, 오류 toast 없음" 으로 정했고 다른 열기 오류는 정하지 않았습니다. 원본에는 이력이 없어 대조할 동작이 없습니다. 사양 밖의 판단이라 바꾸지 않고 사용자 결정 항목으로 둡니다. 선택지(추천 순): (1) 그대로 둠 — 오류를 알리고 그 자리에 멈춤, 다른 열기 경로와 같은 toast. (2) 오류 toast 를 한 번 낸 뒤 그 항목을 빼고 다음으로 — 없는 대상과 같은 건너뛰기.
- 검사: 없음(권한 오류를 내는 열기를 하네스에서 만들지 않음). 테스트 부채 아래 표.

### 14.2 루트 필드 규칙과 다른 점

- 규칙: 04 문서 1.9 "영역 상태는 `domains/<영역>.rs` 의 `State`, 루트 struct 에 필드를 추가하지 않음", 03 문서 14절 표(`NativeApplication` 행 "새 상태는 영역 `State` 에. 루트에 추가하지 않음(편집기 예외, 3.2절)", `AppSurfaces` 행 "`<영역>_output`·영역 입력 묶음 한 줄"). 03 문서 3.2절은 "편집기 상태는 아직 `editor_state` 로 묶이지 않아 편집기 필드는 루트 struct 를 직접 고친다" 는 편집기 예외를 적었습니다.
- 실제: 지금 코드에는 `editor_state: domains::editor::State` 가 있지만(3.2절 기술은 낡음) 열고 이동의 reveal 상태 `reveals` 는 여전히 루트 필드이고 `AppSurfaces.reveals` 로 편집기 그리기에 빌려 줍니다. 이 lane 은 같은 자리에서 같은 방식으로 쓰이는 `navigation`(이력 창 묶음)을 `reveals` 바로 뒤 한 줄로 루트와 `AppSurfaces` 에 더했고, 표시 `jumps` 는 그 표시를 남기는 함수가 닿는 상태(`editor_locations::State`, `editor_problems::State`)에 `messages`·`pending` 옆 한 줄로 더했습니다(3절 끝).
- 판단: 3.2절의 편집기 예외(루트의 편집기 필드 옆에 둠)를 따른 것이고 규칙 1.9 와는 다릅니다. 각각 한 줄 추가라 병합 충돌 위험은 작습니다. `editor_state` 안으로 옮기는 것은 `reveals` 와 함께 옮기는 정리이므로 이 lane 범위 밖으로 두었습니다.

### 14.3 테스트 부채 추가

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 열기 오류 항목 | 이력 항목의 파일을 읽기 권한 없게 만든 뒤 ⌃- | 하네스가 권한 오류 열기를 만들지 않음, 동작이 사용자 결정 대상(14.1) | 그 항목에서 뒤로가 멈추고 누를 때마다 toast | 14.1 결정 뒤 |
| 메인 창 다른 프로젝트 항목 이동 | 10절 셋째 행과 같음 | 같음 | 같음 | 같음 |
