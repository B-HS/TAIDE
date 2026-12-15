# fix-desktop-15 lane 1/2 (audit): 정의된 단축키 전수 확인과 고침

- 대상 ID: user-16-audit (사용자 보고 2026-12-15 "keyboard shortcut에 command + o 누르면 open 창이 나와야하는데 그것도없고 shortcut도 다 확인해서 수정 및 고도화해두고" 중 "다 확인해서 수정" 부분). ⌘O 와 표준 키 추가는 2/2(additions) 묶음입니다.
- 범위: native 가 정의한 단축키 전부. 앱 키맵 `native/taide-native-ui/src/keymap-defaults.json` 41개, 편집기 키맵 `editor-*-keymap-defaults.json` 12개 파일, 키 바인딩 편집기 행(`keybinding-catalog.rs` `rows`)의 판정·dispatch·포커스 조건·override.
- 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-15`(브랜치 `lane/fix-desktop-15`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-15`. GUI 는 실행하지 않았습니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| user-16-audit | partial (제품 결함 2건 고침, 리뷰 반영으로 1건의 플랫폼·보조 키 누락을 더 고침, 나머지는 동작 확인. 남은 것은 9.3절: JSON 이 기본 키를 가진 편집기 명령을 재지정한 뒤 편집기 본문 고유 키(⌘⌫ 등)의 원본 동작 미확정, 한글 조합 중 ⌘키의 winit 경로, ⌃Tab 의 macOS 전달, 자동완성 위젯의 ⌃⌘I 관대 판정) | `native/taide-native-ui/src/keymap.rs`, `native/taide-native-ui/src/editor-widget-keymap-defaults.json`(리뷰 반영), `native/taide-native-app/src/terminal_surface.rs`(한 줄), `native/taide-native-app/src/application.rs`(한 줄) | UI `keymap::audit_tests` 3건(리뷰 반영 1건 포함), 앱 `shortcut_audit_tests` 6건 |

고친 제품 결함(원인 단위 기록은 `docs/bug/`):

1. 편집기 동작을 재지정해도 옛 기본 키가 계속 실행됨(⌃Space 자동완성, F8 계열 문제 이동 네 명령) → `docs/bug/2026-12-15-native-shortcut-rebound-editor-default.md`
2. egui 기본 화면 배율 단축키(⌘+·⌘0, 키맵이 쉬는 동안의 ⌘=·⌘-)가 앱 전체 UI 배율을 바꿈 → `docs/bug/2026-12-15-native-shortcut-egui-keyboard-zoom.md`

그 밖에 앱 단축키 41개는 실제 App 에서 네 포커스 조건 모두 원본대로 동작했고, 키 바인딩 편집기 기본 키 124행(additions 묶음 뒤 126행)도 macOS 기준 키맵 판정과 편집기 위젯 단축키까지 원본 우선순위대로 판정됐습니다(3.1절). 편집기 본문 고유 키(⌘⌫ 등)는 이 판정 범위 밖입니다(9.3절). 사용자가 "안 된다"고 본 것 중 headless 검사로 재현되지 않은 후보는 OS·입력기 경계라 실기 항목으로 남깁니다(7절).

## 2. 원본 근거

- 앱 키맵: `src/shared/lib/keymap/keymap.ts` 97-243(`APP_KEYMAP` 41개). native `keymap-defaults.json` 과 id·키·수식키·chord·`when` 이 한 줄씩 같습니다(두 파일을 나란히 읽어 대조. 검사로는 `command_dispatch::tests::키맵_기본값의_모든_id는_실행경로가_있거나_터미널_점프다` 41개와 새 UI 검사의 "카탈로그 앱 행 집합 = 기본 키맵 id 집합" 단언).
- 판정 순서: `src/shared/lib/keymap/keymap-dispatch.ts` 90-138. Cmd/Ctrl 이 없는 IME 조합 키 무시(62, 98), monaco 유예, chord 대기, chord 1단계(편집기 포커스면 묵시적 `!editorTextFocus`), 편집기의 ⌘K 관찰, 단일 키 `when` 판정.
- 포커스 조건: `src/shared/lib/keymap/keymap-context.ts` 27-30(`editorTextFocus` = `.monaco-editor` 안, `terminalFocus` = `.xterm` 안). 입력칸·팔레트·탐색기 포커스는 조건이 없는 상태와 같습니다.
- 수신 위치: `src/shared/hooks/use-keydown-capture.ts` 37-46 이 `window` keydown 을 capture 단계로 받습니다. 그래서 원본 앱 단축키는 입력칸·팔레트·터미널(xterm 보다 먼저) 어디서 눌러도 먼저 판정되고, 처리한 키만 `preventDefault`·`stopPropagation` 합니다(`use-global-keymap.ts` 65-104).
- 편집기 안의 앱 chord: `open-keybindings-editor`(⌘K ⌘S)·`toggle-zen-mode`(⌘K Z)는 편집기 포커스에서 monaco 의 ⌘K chord 로 넘어가 "명령 아님"으로 끝나고(`keymap-dispatch.ts` 120-133), 편집기 그룹 7개만 monaco 액션으로 미러됩니다(`src/shared/lib/monaco/monaco-group-shortcut-actions.ts` 16-27, 59-63).
- 물리 키: `keymap.ts` 537-545 `normalizeKeymapEventKey` 는 `event.key` 가 깨끗한 한 글자면 그것을, 아니면(한글 자모, Option 조합 글자, `Process`) `event.code` 의 물리 키를 씁니다.
- monaco override: `src/shared/lib/monaco/monaco-keybinding.ts` 194, 222-255. 재지정 한 건마다 `-<actionId>` 해제 규칙으로 기본 키를 지우고 새 키를 더합니다.
- 키 바인딩 편집기 충돌: `src/shared/lib/keymap/keybinding-catalog.ts` 126-207, 라벨 파싱 `src/shared/lib/monaco/monaco-binding-label.ts` 6-36.

## 3. 항목별 진단

### 3.1 전수 표와 실제 App 확인

#### 3.1.1 검사 구성

- UI `keymap::audit_tests::키바인딩_편집기의_모든_기본_키는_포커스별로_원본_우선순위대로_실행된다`(`native/taide-native-ui/src/keymap-audit-tests.rs`): 키 바인딩 편집기 행 124개(앱 41, `monaco.*` 83; 실행 경로가 없는 행 중 기본 키가 있는 행은 0개)의 기본 키를 egui 키 이벤트로 바꿔 실제 창 라우터 `Windows::route`(앱 판정 → 편집기 판정 순서 그대로)에 포커스 없음·편집기·터미널 세 조건으로 넣고, 결과가 원본 규칙에서 독립적으로 계산한 기대(앱 행은 `when`·chord 규칙, `monaco.*` 행은 편집기에서만, 같은 키의 앱 단일 키가 있으면 앱 키가 먼저)와 같은지 단언합니다. 키맵이 넘긴 키는 편집기 위젯의 고정 단축키(`editor_problems::shortcut`, `editor_completion::shortcut`)까지 따라가 같은 명령이면 실행으로 셉니다. 이 묶음 시점 372칸 전부 기대와 같았습니다. 갱신(리뷰 반영): additions 묶음 뒤 최종 코드에서 이 검사는 126행(앱 43 = 원본 41 + 추가 2, `monaco.*` 83) × 3 = 378칸을 단언합니다(`audited_app_ids == Keymap::base` 43개). 이벤트는 macOS 기준(`IS_MAC = true`)이고, 편집기 본문 고유 키(`editor_surface.rs` 의 ⌘⌫ → `DeleteToLineStart` 등)는 따라가지 않습니다.
- 앱 `shortcut_audit_tests::실제_app의_모든_앱_단축키는_{포커스가_없을_때,편집기_포커스에서,터미널_포커스에서,팔레트_입력칸에_포커스가_있어도}_원본_동작을_한다`(`native/taide-native-app/src/application-shortcut-audit-tests.rs`): `keymap-defaults.json` 을 자료로 41개를 순회하며 행마다 실제 `NativeApplication` 을 새로 띄웁니다. 배치는 가로 분할(왼쪽 a·b·x 파일 탭, 오른쪽 c) 아래 세로로 d, 닫힌 탭 e 1개, 터미널 조건은 왼쪽 맨 앞에 `/bin/cat` 터미널. 포커스 조건을 만든 뒤(편집기 자동 포커스를 기다림, 포커스 없음은 그 포커스를 놓음, 터미널은 option-as-alt 요청으로 키보드 포커스를 확인, 팔레트는 열고 입력칸 포커스를 기다림) 키를 `egui::Event::Key`(수식키 없는 글자는 egui-winit 처럼 `Text` 도 함께)로 넣고, 관찰 상태가 기대대로 바뀔 때까지 기다립니다. 관찰 상태: 팔레트 질의, 키 바인딩 편집기 열림, pane 별 탭·활성 탭, 포커스 pane, 사이드바 접힘, 사이드바 보기, 찾기 위젯, 편집기 글꼴 크기, zen, 첫 파일 디스크 내용, 첫 파일 문서 내용. "변화 없음"이 기대인 행은 뒤에 ⌘B(사이드바 토글)를 눌러 그 효과가 보일 때까지 기다린 뒤 나머지 상태가 그대로인지 단언합니다(앞 키의 효과가 늦게 와도 같은 worker 순서로 먼저 반영되므로, 기다리지 않고 단정하지 않음).
- 터미널 점프 2개의 실제 이동은 OSC 133 표식이 필요해 기존 PTY 검사 `tests/terminal-host.rs` `terminal_commands는_실제_pty_marker_gutter와_mod_이동을_연결한다`가 근거이고, 이 표에서는 관찰 상태가 바뀌지 않음만 확인합니다.

#### 3.1.2 앱 단축키 41개

열: 원본 id(native id 와 같음) / mac 키 / 원본 포커스 조건 / native dispatch / 실제 App 결과(없음·편집기·터미널·팔레트). "원본대로"는 해당 조건의 기대 상태 변화를 확인했다는 뜻이고, "무동작"은 원본도 그 조건에서 실행하지 않아 상태가 그대로임을 확인했다는 뜻입니다.

| id | mac 키 | 원본 포커스 조건 | native dispatch(`UI/command-registry.rs` `keymap_run` → `APP/shell_keymap.rs` `intent`) | 없음 | 편집기 | 터미널 | 팔레트 | 판정 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| quick-open | ⌘P | 모든 곳 | `OpenPalette(Files)` | 팔레트 "" | 같음 | 같음 | ">"→"" | 동작 |
| command-palette | ⇧⌘P | 모든 곳 | `OpenPalette(Commands)` | ">" | 같음 | 같음 | ""→">" | 동작 |
| workspace-symbol | ⌘T | 모든 곳 | `OpenPalette(WorkspaceSymbols)` | "#" | 같음 | 같음 | ">"→"#" | 동작 |
| close-tab | ⌘W | 모든 곳 | `CloseTab` → `RequestCloseTab` | 활성 탭 닫힘 | 같음 | 터미널 탭 닫힘 | 같음 | 동작 |
| toggle-sidebar | ⌘B | 모든 곳 | `ToggleSidebar` | 접힘 뒤집힘 | 같음 | 같음 | 같음 | 동작 |
| find | ⌘F | 모든 곳(편집기 밖이면 검색) | 편집기 포커스면 `EditDocument(Find(Open))`, 아니면 `search`(`APP/command-dispatch.rs` `intent_with_editor`) | 검색 보기 | 찾기 위젯 | 검색 보기 | 검색 보기 | 동작 |
| search | ⇧⌘F | 모든 곳 | `OpenSearch{replace:false}` | 검색 보기 | 같음 | 같음 | 같음 | 동작 |
| search-replace | ⇧⌘H | 모든 곳 | `OpenSearch{replace:true}` | 검색 보기 | 같음 | 같음 | 같음 | 동작(바꾸기 칸은 기존 `search_panel_tests` 근거) |
| explorer | ⇧⌘E | 모든 곳 | `ShowExplorer` | 파일 보기 | 같음 | 같음 | 같음 | 동작 |
| git | ⌃⇧G | 모든 곳 | `ShowGit` | Git 보기 | 같음 | 같음 | 같음 | 동작 |
| split | ⌘\ | 모든 곳 | `Split` → `SplitTab{Right}` | pane +1 | 같음 | 같음 | 같음 | 동작 |
| tab-cycle-next | ⌃Tab | 모든 곳 | `CycleTab(Next)` | 다음 탭 | 같음 | 같음 | 같음 | 동작 |
| tab-cycle-prev | ⌃⇧Tab | 모든 곳 | `CycleTab(Previous)` | 이전 탭(순환) | 같음 | 같음 | 같음 | 동작 |
| editor-previous | ⌥⌘← | 모든 곳 | `CycleTab(Previous)` | 이전 탭 | 같음 | 같음 | 같음 | 동작 |
| editor-next | ⌥⌘→ | 모든 곳 | `CycleTab(Next)` | 다음 탭 | 같음 | 같음 | 같음 | 동작 |
| reopen-closed-tab | ⇧⌘T | 모든 곳 | `ReopenClosedTab` | 탭 +1 | 같음 | 같음 | 같음 | 동작 |
| save | ⌘S | 모든 곳(활성 탭이 문서일 때) | `SaveActiveTab` → `RequestSaveTab` | 디스크 저장 | 같음 | 무동작(활성 탭이 터미널) | 디스크 저장 | 동작 |
| toggle-terminal | ⌃` | 모든 곳 | `ToggleTerminal` | 새 터미널 활성 | 같음 | 파일 탭으로 | 새 터미널 활성 | 동작 |
| new-terminal | ⌃⇧` | 모든 곳 | `OpenTerminalTab` | 터미널 +1 | 같음 | 같음 | 같음 | 동작 |
| terminal-jump-to-previous-command | ⌘↑ | `terminalFocus` | 터미널 view 처리(`APP/terminal_surface.rs` 3418-3444) | 무동작 | 무동작(편집기 키) | 상태 그대로(이동은 PTY 검사) | 무동작 | 동작 |
| terminal-jump-to-next-command | ⌘↓ | `terminalFocus` | 같음 | 무동작 | 무동작 | 같음 | 무동작 | 동작 |
| font-size-up | ⌘= | 모든 곳 | `ChangeEditorFontSize{increase:true}` | 글꼴 + | 같음 | 같음 | 같음 | 동작 |
| font-size-down | ⌘- | 모든 곳 | `ChangeEditorFontSize{increase:false}` | 글꼴 − | 같음 | 같음 | 같음 | 동작 |
| open-keybindings-editor | ⌘K ⌘S | `!terminalFocus`, 편집기 안은 monaco chord | `OpenKeybindingsEditor` | 편집기 열림 | 무동작(원본 monaco "명령 아님") | 무동작(⌘K 는 터미널) | 편집기 열림 | 동작 |
| toggle-zen-mode | ⌘K Z | 같음 | `ToggleZenMode` | zen 뒤집힘 | 무동작, "z" 입력 안 됨 | 무동작 | zen 뒤집힘 | 동작 |
| focus-group-left | ⌘K ⌘← | `!terminalFocus`, 편집기 안은 monaco 미러 | `FocusGroup(Left)` | 오른쪽→왼쪽 | 같음 | 무동작 | 같음 | 동작 |
| focus-group-right | ⌘K ⌘→ | 같음 | `FocusGroup(Right)` | 왼쪽→오른쪽 | 같음 | 무동작 | 같음 | 동작 |
| focus-group-up | ⌘K ⌘↑ | 같음 | `FocusGroup(Up)` | 아래→위 | 같음 | 무동작 | 같음 | 동작 |
| focus-group-down | ⌘K ⌘↓ | 같음 | `FocusGroup(Down)` | 위→아래 | 같음 | 무동작 | 같음 | 동작 |
| move-tab-to-group-left | ⌘K ⇧⌘← | 같음 | `MoveTabToGroup(Left)` | 탭 이동 | 같음 | 무동작 | 같음 | 동작 |
| move-tab-to-group-right | ⌘K ⇧⌘→ | 같음 | `MoveTabToGroup(Right)` | 탭 이동 | 같음 | 무동작 | 같음 | 동작 |
| close-all-tabs | ⌘K ⌘W | 같음 | `CloseAllTabs` | pane 탭 모두 닫힘 | 같음 | ⌘K 는 터미널, ⌘W 는 `close-tab`(원본과 같음) | 같음 | 동작 |
| focus-group-1 | ⌘1 | `!terminalFocus` | `FocusGroup(Position(1))` | 첫 pane | 같음 | 무동작 | 같음 | 동작 |
| focus-group-2 | ⌘2 | 같음 | `FocusGroup(Position(2))` | 둘째 pane | 같음 | 무동작 | 같음 | 동작 |
| focus-group-3 | ⌘3 | 같음 | `FocusGroup(Position(3))` | 셋째 pane | 같음 | 무동작 | 같음 | 동작 |
| focus-group-4~9 | ⌘4~⌘9 | 같음 | `FocusGroup(Position(n))` | 없는 pane 이라 무동작 | 같음 | 무동작 | 같음 | 동작(6행) |

원본에 있는데 native 정의에 없는 앱 키: 없음. native 에만 있는 앱 키: 없음(41 = 41).

#### 3.1.3 편집기 단축키(`monaco.*` 83행)

키 바인딩 편집기에 기본 키가 보이는 `monaco.*` 83행은 모두 편집기 포커스에서 그 행이 실행되고, 포커스 없음·터미널에서는 그 행이 실행되지 않습니다(위 UI 검사). 예외는 원본 우선순위 그대로입니다: `monaco.actions.find` ⌘F 는 앱 `find` 가 먼저 받습니다(원본도 window capture 의 앱 키가 먼저, 편집기 안에서는 같은 찾기 위젯을 엶). ⌘K 로 시작하는 monaco chord 21행은 포커스 없음에서 앱 ⌘K chord 대기 뒤 "불일치"로 끝납니다(원본도 같은 대기·불일치 표시).

행 목록(mac 키, 편집기 포커스 결과는 전부 "그 행 실행"이고 위젯 처리 행은 표시): `actions.findWithSelection` ⌘E, `cursorUndo` ⌘U, `deleteAllLeft` ⌘⌫, `deleteAllRight` ⌃K, `addCommentLine` ⌘K ⌘C, `addSelectionToNextFindMatch` ⌘D, `autoFix` ⌥⌘., `blockComment` ⌥⇧A, `changeAll` ⌘F2, `commentLine` ⌘/, `copyLinesDownAction` ⌥⇧↓, `copyLinesUpAction` ⌥⇧↑, `deleteLines` ⇧⌘K, `formatDocument` ⌥⇧F, `formatSelection` ⌘K ⌘F, `goToImplementation` ⌘F12, `gotoLine` ⌃G, `goToReferences` ⇧F12, `indentLines` ⌘], `inPlaceReplace.down` ⇧⌘., `inPlaceReplace.up` ⇧⌘,, `insertCursorAbove` ⌥⌘↑, `insertCursorAtEndOfEachLineSelected` ⌥⇧I, `insertCursorBelow` ⌥⌘↓, `insertLineAfter` ⌘⏎, `insertLineBefore` ⇧⌘⏎, `joinLines` ⌃J, `jumpToBracket` ⇧⌘\, `marker.next` ⌥F8(위젯), `marker.nextInFiles` F8(위젯), `marker.prev` ⌥⇧F8(위젯), `marker.prevInFiles` ⇧F8(위젯), `moveLinesDownAction` ⌥↓, `moveLinesUpAction` ⌥↑, `moveSelectionToNextFindMatch` ⌘K ⌘D, `nextMatchFindAction` ⌘G, `nextSelectionMatchFindAction` ⌘F3, `organizeImports` ⌥⇧O, `outdentLines` ⌘[, `peekDefinition` ⌥F12, `peekImplementation` ⇧⌘F12, `previousMatchFindAction` ⇧⌘G, `previousSelectionMatchFindAction` ⇧⌘F3, `quickFix` ⌘., `quickOutline` ⇧⌘O, `refactor` ⌃⇧R, `removeBrackets` ⌥⌘⌫, `removeCommentLine` ⌘K ⌘U, `rename` F2, `revealDefinition` F12, `revealDefinitionAside` ⌘K F12, `selectHighlights` ⇧⌘L, `setSelectionAnchor` ⌘K ⌘B, `showContextMenu` ⇧F10, `showHover` ⌘K ⌘I, `smartSelect.expand` ⌃⇧⌘→, `smartSelect.shrink` ⌃⇧⌘←, `startFindReplaceAction` ⌥⌘F, `toggleTabFocusMode` ⌃⇧M, `transposeLetters` ⌃T, `triggerParameterHints` ⇧⌘Space, `triggerSuggest` ⌃Space(위젯), `trimTrailingWhitespace` ⌘K ⌘X, `wordHighlight.next` F7, `wordHighlight.prev` ⇧F7, 접기 15행(`createFoldingRangeFromSelection` ⌘K ⌘,, `fold` ⌥⌘[, `foldAll` ⌘K ⌘0, `foldAllBlockComments` ⌘K ⌘/, `foldAllExcept` ⌘K ⌘-, `foldAllMarkerRegions` ⌘K ⌘8, `foldRecursively` ⌘K ⌘[, `removeManualFoldingRanges` ⌘K ⌘., `toggleFold` ⌘K ⌘L, `toggleFoldRecursively` ⌘K ⇧⌘L, `unfold` ⌥⌘], `unfoldAll` ⌘K ⌘J, `unfoldAllExcept` ⌘K ⌘=, `unfoldAllMarkerRegions` ⌘K ⌘9, `unfoldRecursively` ⌘K ⌘]), `expandLineSelection` ⌘L, `taide.aiInlineEdit` ⌘I, `actions.find` ⌘F(앱 `find`).

native 편집기 키맵에만 있고 키 바인딩 편집기 라벨에는 없는 mac 키 5개: `deleteAllRight` ⌘⌦, `smartSelect.expand` ⌃⇧→, `smartSelect.shrink` ⌃⇧←, `nextMatchFindAction` F3, `previousMatchFindAction` ⇧F3. 모두 Monaco 의 보조(secondary) 키이고 원본 편집기도 라벨에는 주 키만 보여 줍니다(원본과 같음).

### 3.2 재지정한 편집기 동작의 옛 기본 키 (고침)

- 결함: 위 3.1.3 의 "위젯" 다섯 행은 기본 키를 편집기 키맵 JSON 이 아니라 편집기 위젯의 고정 단축키가 처리합니다. 키 바인딩 편집기에서 그 행을 다른 키로 바꾸면 새 키는 키맵이 처리하지만, 옛 키는 키맵이 `Decision::None` 으로 넘겨 위젯이 그대로 실행했습니다. 원본은 `-command` 해제 규칙으로 옛 기본 키를 지웁니다.
- 수정(`native/taide-native-ui/src/keymap.rs`): `Keymap::update` 가 `monaco.*` override 중 기본 키가 편집기 키맵 JSON 에 없는(위젯이 처리하는) 명령의 카탈로그 기본 키(`default_binding_label`)를 `editor_unbound` 로 두되, 재지정하지 않은 다른 편집기 명령의 기본 키와 같으면 빼고, `decide_editor_for_platform` 은 어떤 바인딩도 맞지 않은 키가 여기에 들면 `Decision::Unbound` 를 냅니다. 앱 `application_keymap_decision`(`native/taide-native-app/src/terminal_surface.rs`)은 `Unbound` 를 소비한 키로 처리합니다(범위 밖 파일의 한 줄 수정, 이유: 앱의 판정 처리기가 이 결정을 소비해야 위젯 단축키까지 가지 않음). 재지정이 없으면 목록이 비어 기존 동작은 그대로입니다.
- 검사: UI `keymap::audit_tests::재지정한_모든_행은_새_키로만_실행되고_옛_기본_키는_편집기_위젯으로도_실행되지_않는다`(macOS 기준으로 124행, 최종 코드 126행을 `F9+⌘⌥⇧` 로 재지정해 새 키는 그 행, 옛 키는 키맵 판정과 편집기 위젯 단축키에서 그 행이 아님을 단언. 옛 키는 카탈로그 라벨의 주 키 하나이고, JSON 이 기본 키를 가진 행은 키맵 판정까지만 보며 편집기 본문 고유 키는 보지 않음), 앱 `shortcut_audit_tests::실제_app은_재지정한_자동완성_키로만_제안을_열고_옛_기본_키는_무시한다`.
- 갱신(리뷰 반영): 위 수정은 macOS 주 키만 해제해 Windows·Linux 의 Ctrl+Space 와 보조 기본 키(mac ⌥Esc, Linux Ctrl+I)가 남았습니다. 9.1절에서 플랫폼별 주·보조 기본 키를 모두 해제하도록 고쳤습니다.

### 3.3 egui 기본 화면 배율 키 (고침)

- 결함: egui `Options::zoom_with_keyboard` 기본값이 켜져 있어 pass 끝에 남은 ⌘+·⌘=·⌘-·⌘0 이 앱 전체 UI 배율(`zoom_factor`)을 바꿨습니다. ⌘=·⌘- 는 앱 키맵이 먼저 소비해 가려졌지만 ⌘+(⌘⇧=)·⌘0 은 항상, ⌘=·⌘- 는 확인 대화상자처럼 키맵이 꺼진 동안 UI 배율을 바꿨습니다. 원본은 이 키들로 페이지 배율을 바꾸지 않습니다.
- 수정: `NativeApplication::new_with_overrides`(`native/taide-native-app/src/application.rs`) 첫 줄에서 `zoom_with_keyboard` 를 끕니다(공용 파일 한 줄, 이유: egui context 옵션을 정하는 곳이 앱 생성자 하나뿐이고 실제 App 검사도 이 경로로 만듦).
- 검사: 앱 `shortcut_audit_tests::실제_app은_원본에_없는_화면_배율_키로_전체_ui를_확대하거나_축소하지_않는다`(포커스 없음·편집기에서 ⌘+, ⌘0, ⌘⇧= 뒤 배율 그대로, ⌘= 는 편집기 글꼴만 키움).

### 3.4 한글 입력기

- 원본은 `event.key` 가 한글 자모처럼 깨끗한 한 글자가 아니면 `event.code` 의 물리 키로 판정하고(2절), Cmd/Ctrl 이 있는 키는 조합 중이어도 판정합니다(`keymap-dispatch.ts` 46-62).
- native 는 같은 방식입니다. egui-winit 0.36.2 `on_keyboard_input`(`egui-winit-0.36.2/src/lib.rs` 1015-1044)은 논리 키가 egui 키로 바뀌지 않으면(한글 자모는 `Key::from_name` 이 없음) 물리 키로 대신 `Event::Key` 를 내고, `physical_key` 도 함께 줍니다. native 판정(`keymap.rs` `Stage::matches`, `capture_key`)은 이 키와 물리 코드(`dom_code`)를 원본 `normalizeKeymapEventKey` 와 같은 순서로 비교하고, 조합 중이어도 Cmd/Ctrl 이 있으면 판정합니다. 기존 검사 `keymap::tests::keymap_physical키와_정확한_mod_ime_명령조합을_보존한다`(조합 글자 `π`+`KeyP` → `quick-open`, 조합 중 ⌘ 키 판정, 수식키 없는 조합 키 무시)가 이를 단언하고 이번 실행에서도 통과했습니다. 그래서 egui 입장에서는 한글 입력기의 ⌘P 가 영문 ⌘P 와 같은 이벤트이고, 새 실제 App 표의 결과가 그대로 적용됩니다.
- 남은 위험(검사로 닫지 못함): winit 0.30.13 macOS `key_down`(`platform_impl/macos/view.rs` 442-497)은 조합 중인 글자가 있을 때(예: "ㅎ" 입력 직후 ⌘P) 입력기가 그 글자를 확정하면 `KeyboardInput` 을 보내지 않습니다(`ImeState::Committed` 에서 `do_command_by_selector` 가 앱으로 넘기지 않음). 그러면 그 한 번의 ⌘P 는 egui 까지 오지 않습니다. 조합 중이 아닐 때(한글 입력기가 켜져 있기만 한 상태)는 해당하지 않습니다. GUI 실기로 확인해야 하고, 실제로 그렇다면 winit 을 고쳐야 하므로(새 vendor patch = Cargo 변경) 사용자 결정 사항입니다. 7절 실기 항목 3.

### 3.5 키 바인딩 편집기 override 와 충돌 표시

- override: 새 UI 검사가 macOS 기준 124행(최종 126행)에서 새 키는 그 행을, 옛 주 키는 키맵 판정·위젯 단축키에서 그 행을 내지 않음을 단언합니다(3.2 의 다섯 행 수정 포함, 편집기 본문 고유 키는 9.3절). 앱 키 override 의 실제 App 경로는 기존 검사(`실제_app_sync_업로드_키_override는_팔레트와_같은_성공_toast를_보인다`, `window.reload` override `RELOAD_KEYMAP` 검사, `keymap::compatibility` 의 chord override)가 근거입니다. chord 앱 행을 다른 첫 단계로 바꾸면 `when` 을 버리는 원본 규칙(`keymap.ts` 398-402)은 `Entry::apply_override` 와 기존 검사 `keymap_catalog와_override는_첫_우선순위_scope_chord제거와_legacy를_보존한다`가 근거입니다.
- 충돌 표시: 원본 fixture 대조 검사 `keybinding_catalog은_전체원본행_등록순서_override_충돌과_필터를_보존한다`(행·충돌·미지정·필터)와 실제 App 검사 `실제_keymap_버튼은_키바인딩_편집기를_열고_충돌_배정은_경고_toast와_함께_settings에_저장되며_행의_충돌_해제와_해제_아이콘도_저장된다`가 근거이고 이번 실행에서도 통과했습니다. 코드 변경 없음.
- 원본과 같은 한계(그대로 둠): monaco 라벨의 화살표 글자(↑↓←→)는 원본 `parseMonacoDefaultBindingLabel` 도 `ArrowUp` 등으로 바꾸지 않아, 화살표 기본 키를 가진 monaco 행과 화살표 키로 재지정한 행 사이 충돌은 원본도 native 도 표시하지 않습니다.

## 4. 원본과 다르게 둔 점(근거)

- 확인 대화상자(저장 안 한 탭 닫기, 삭제 확인 등)·종료 중에는 native 가 앱 키맵을 돌리지 않습니다(`application.rs` `is_enabled`). 원본은 Radix 대화상자 뒤에서도 window keydown 이 단축키를 실행합니다. 대화상자 뒤에서 탭을 닫거나 팔레트를 여는 것은 원본 결함으로 보고 기존 native 설계를 그대로 둡니다(이번 묶음에서 바꾸지 않음).
- egui 화면 배율 키를 끈 것은 원본에 없는 동작을 없앤 것입니다(3.3).

## 5. 실패 검사 → 통과 기록

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::audit_tests::재지정한_모든_행은_새_키로만_실행되고_옛_기본_키는_편집기_위젯으로도_실행되지_않는다` | `1 failures of 124: {"monaco.editor.action.triggerSuggest": (Editor, Runs(..), Runs(..))}` (옛 ⌃Space 가 여전히 실행) | 124행 통과 |
| 앱 `shortcut_audit_tests::실제_app은_원본에_없는_화면_배율_키로_전체_ui를_확대하거나_축소하지_않는다` | `assertion left == right failed: Nothing Plus, left: 1.1, right: 1.0` | 통과 |

고치기 전 실패 기록에 대한 주의:

- 재지정 검사의 첫 실행은 위젯 대조가 `keymap_run` 만 보아 marker 네 행을 놓쳤습니다(검사 결함). 대조를 레지스트리 실행 경로로 고친 실행은 제품 수정 뒤였으므로 marker 네 행의 "고치기 전 실패" 출력은 없습니다. 같은 실행에서 첫 검사(전수 표)가 marker 네 행을 편집기 포커스 `Passes` 로 보고한 출력(위젯 대조 고치기 전)으로 경로를 확인했습니다. 제품 코드를 되돌려 재현하지 않았습니다(이 lane 규칙).
- 앱 `실제_app은_재지정한_자동완성_키로만_제안을_열고_옛_기본_키는_무시한다` 는 수정 뒤에 썼고 수정 전 실행은 없습니다.
- 전수 표 검사들의 첫 실행 실패는 모두 검사 결함이었고 고쳤습니다: UI 검사가 키 놓음 이벤트를 보내지 않아 egui 가 다음 같은 키를 `repeat` 로 표시(⌘K 뒤 ⌘←·⌘→·⌘W 가 `Ignore`), 앱 터미널 조건의 이전 탭 기대 index 가 탭 4개인데 2로 고정(순환 계산으로 바꿈).

## 6. 검증(실제 명령과 결과 수)

고치기 전 기준(같은 worktree, 이 묶음 변경 전):

- UI 전체 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/fix-desktop-15 -- --skip snippet_ --skip 설치된_monaco`: 1076 passed, 0 failed (34 filtered out).
- 앱 lib 필터 `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- commands keymap terminal editor --test-threads=2 --skip <휴지통 검사 3개>`: 619 passed, 0 failed (770 filtered out, 105.38s).

고친 뒤(마지막 코드 기준):

- UI `cargo check --quiet --all-targets --features native-host,inspection`: 종료 코드 0(경고는 vendored egui `scene.rs` 의 기존 `f32::EPSILON` 한 건).
- UI 전체 같은 명령: 1078 passed, 0 failed (34 filtered out). 늘어난 2건은 `keymap::audit_tests` 두 검사. `--skip snippet_ --skip 설치된_monaco` 로 뺀 검사는 worktree 에 `node_modules` 가 없어 실행하지 못했습니다(이 묶음 변경과 무관, 메인 병합 게이트에서 실행).
- UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings`: 종료 코드 0.
- 앱 `cargo check --quiet --all-targets`: 종료 코드 0(경고는 vendored `wry-preview` 의 기존 `unsafe` 경고).
- 앱 `cargo clippy --quiet --all-targets -- -D warnings`, `cargo clippy --quiet --all-targets --features inspection -- -D warnings`: 둘 다 종료 코드 0.
- `cargo fmt -- --check`: UI 종료 코드 0, 앱 종료 코드 0(앱은 `cargo fmt` 로 이 묶음 파일 두 개만 정리됨을 `git status` 로 확인).
- 앱 lib 필터 `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- commands keymap terminal editor string_audit --test-threads=2 --skip <휴지통 검사 3개>`: 625 passed, 0 failed (770 filtered out, 130.16s). 고치기 전 619 에 새 실제 App 검사 6건이 더해졌고(`string_audit` 검사는 `commands` 필터에 이미 들어 있음), 흔들려 재실행한 검사는 없습니다.
- 새 실제 App 검사 단독(`-- shortcut_audit_tests --test-threads=2`, 편집기 재지정 대상을 좁히기 전 코드): 6 passed, 0 failed (42.20s). 좁힌 뒤 코드는 위 필터 실행에 포함돼 통과했습니다. 행 단위로는 41행 × 4 조건 = 164 행과 배율·재지정 검사 2건입니다.

## 7. 사용자 실기 항목

자동 검사로 대신하지 못한 것(앱 창, 실제 macOS 키 입력, 입력기)입니다. 조작 / 기대 결과 / 근거.

1. 키 바인딩 편집기(⌘K ⌘S)에서 "Trigger Suggest"를 ⌘J 로 바꾼 뒤 편집기 본문에서 ⌃Space, 이어서 ⌘J / ⌃Space 는 제안 목록을 열지 않고 ⌘J 는 엶 / 3.2. 진단이 있는 파일에서 "Go to Next Problem"(⌥F8)을 다른 키로 바꾼 뒤 ⌥F8 도 이동하지 않아야 합니다.
2. 포커스 없음(탐색기 빈 곳 클릭 뒤)·편집기·터미널에서 ⌘+, ⌘0, ⌘⇧= / 창 안 UI 배율이 바뀌지 않음. ⌘=·⌘- 는 편집기 글꼴만 바뀜. 저장 안 한 탭을 ⌘W 로 닫아 확인 대화상자가 뜬 동안 ⌘= / UI 배율이 바뀌지 않음 / 3.3.
3. 한글 입력기(두벌식)를 켠 상태로 (가) 조합 없이 ⌘P, ⌘⇧P, ⌘W, ⌘B, ⌘K ⌘S 를 포커스 없음·편집기·터미널에서 / 영문 입력기와 같은 결과. (나) 편집기에서 "ㅎ"만 쳐 조합 중인 상태로 ⌘P / 원본은 글자를 확정하고 팔레트를 엶. native 가 팔레트를 열지 않으면 3.4 의 winit 원인이 맞는 것이니 알려 주세요 / 3.4.
4. 편집기·터미널·포커스 없음에서 ⌃Tab, ⌃⇧Tab / 같은 pane 의 다음·이전 탭으로 순환(macOS 가 ⌃Tab 을 창에 넘기는지는 실제 창에서만 확인 가능) / 3.1.2.
5. 터미널 포커스에서 ⌘K / 터미널 화면 지우기(앱 chord 대기 없음), ⌘1 / 아무 pane 이동 없음, ⌘W / 터미널 탭 닫힘, ⌃` / 같은 pane 의 파일 탭으로 전환, OSC 133 을 쓰는 셸에서 ⌘↑·⌘↓ / 명령 시작 줄 사이 이동 / 3.1.2.
6. 편집기 포커스에서 ⌘K ⌘S / 아무 일도 없음(원본 monaco 와 같음, 상태 줄 chord 표시만), 포커스 없음에서 ⌘K ⌘S / 키 바인딩 편집기 열림. 편집기에서 ⌘K ⌘← / 왼쪽 그룹으로 포커스 이동 / 3.1.2.
7. 명령 팔레트(⌘⇧P)를 연 채 ⌘P, ⌘T, ⌘B, ⌘W / 팔레트 모드 전환("", "#"), 사이드바 토글, 뒤의 활성 탭 닫힘(원본과 같음) / 3.1.2.

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 보조 창 포커스 조건 41행 | 보조 창 viewport 를 띄워 같은 표를 순회 | 보조 창 구동이 행마다 무겁고 기존 검사(`실제_app_보조_창은_viewport로_복원되어_자기_셸과_키맵과_닫힘을_따른다`, `실제_app_보조_창_저장_단축키는_그_창_탭을_저장하고_untitled_save_as는_그_창_pass에서_묻는다`, `git::base_tests::실제_app_보조_창의_git_키는_그_창의_탐색기를_열고_git_보기로_바꾼다`, `search_panel_tests::실제_app_보조_창의_명령_shift_f는_그_창_탐색기의_검색_보기만_연다`)가 대표 키를 덮음 | `WindowScope::Auxiliary` 분기를 타는 키(사이드바·탐색기·검색·git·zen 무시)가 행 단위로는 확인되지 않음 | 보조 창 단축키 보고가 들어올 때 |
| 미리보기 탭·탐색기 행 포커스 조건 | 이미지·PDF 탭을 활성으로 두거나 탐색기 행을 클릭한 뒤 순회 | "포커스 없음" 조건과 같은 라우팅(`route_window_keys`)이고, 미리보기 위젯에 수식키 조합(⌘=·⌘-·⌘+)을 소비하는 곳이 없음을 코드로 확인 | 미리보기 위젯이 새로 키를 소비하면 가려질 수 있음 | 미리보기 위젯에 키 처리가 추가될 때 |
| 확인 대화상자가 열린 동안 | 저장 안 한 탭 닫기 대화상자를 띄운 채 순회 | native 는 이때 앱 키맵을 끄는 기존 설계(4절) | 없음(의도한 차이) | 그 설계를 바꿀 때 |
| 비 mac 수식키 | Linux 에서 같은 표 실행 | 표의 키 이벤트는 mac 기준. 비 mac 은 `stage_events` 가 Ctrl 로 바꾸지만 이 환경에서 실행하지 않음. 갱신(리뷰 반영): 위젯이 처리하는 다섯 명령의 재지정은 9.1 검사가 egui OS 를 Windows·Nix 로 바꿔 확인함(고치기 전에는 Win/Linux 에서 재지정한 triggerSuggest 의 옛 키 Ctrl+Space 가 계속 제안을 열었음). 앱 43행·`monaco.*` 83행의 포커스별 판정 표와 실제 App 표는 여전히 mac 기준만 | 앱 키·JSON 편집기 키의 비 mac 판정 차이를 행 단위로 못 봄 | Linux·Windows 배포를 검증할 때 |
| 자동완성 위젯의 ⌃⌘I | 편집기에서 ⌃⌘I | `editor_completion::shortcut` 의 `primary`(⌘I 판정)가 ctrl 을 보지 않아 Monaco 기본 키가 아닌 ⌃⌘I 도 제안을 엶. 재지정과 무관한 기존 위젯 판정이고 위젯 파일은 이 lane 의 키맵 판정·dispatch 범위 밖이라 고치지 않음(9.1 검사는 Monaco 기본 키 표를 기준으로 하므로 이 키를 요구하지 않음) | 원본에서 아무 일 없는 ⌃⌘I 가 제안을 엶, 재지정 뒤에도 그대로 | 해당 보고가 들어오거나 위젯 단축키를 정리할 때 |
| 한글 조합 중 ⌘키 | 실제 macOS 입력기로 조합 중 ⌘P | winit 내부 경로라 egui 주입 검사로는 재현 불가 | 3.4 | 7절 실기 3 결과가 나올 때 |
| JSON 이 기본 키를 가진 편집기 명령의 재지정과 편집기 본문 고유 키 | `monaco.deleteAllLeft`(⌘⌫)를 다른 키로 바꾼 뒤 편집기 본문에서 ⌘⌫ | 재지정 검사는 키맵·위젯 단축키까지만 따라가고 `editor_surface.rs` 의 본문 고유 키 동작(⌘⌫ → `DeleteToLineStart`, 5321)은 보지 않음. 원본 Monaco 가 해제 뒤 같은 키를 textarea 기본 동작으로 처리하는지 headless 로 확정하지 못해 이번 수정 대상(`editor_unbound`)에서 JSON 소유 명령을 뺌 | 재지정 뒤에도 ⌘⌫ 가 줄 앞까지 지울 수 있음(재지정 전과 같은 동작) | 해당 재지정 보고가 들어오거나 원본 동작을 확인할 때 |

## 9. 수정(리뷰 반영, 2026-12-15)

리뷰 결과: 차단 항목 없음, 과대 판정 3건, 비차단 9건. 과대 판정은 상태를 partial 로 낮추고 문구를 실제 검사 범위로 줄였고, 비차단 1번(비 mac 의 Ctrl+Space)은 실제 결함이라 원인을 고쳤습니다. 고치다가 같은 원인의 보조 키 누락(mac ⌥Esc, Linux Ctrl+I)도 찾아 함께 고쳤습니다.

### 9.1 재지정한 위젯 처리 편집기 동작의 플랫폼별·보조 기본 키 (고침)

- 결함: 3.2 의 수정은 해제할 옛 키를 카탈로그 라벨(macOS 주 키 하나)에서 만들었습니다. 그래서 (가) Windows·Linux 에서 재지정한 `triggerSuggest` 의 옛 키 Ctrl+Space 가 계속 제안을 열었고(비 mac 편집기 판정은 meta·control 을 맞바꾼 이벤트와 비교하므로 mac 라벨의 `ctrl` 행은 Ctrl+Space 가 아니라 Win+Space 와 맞음), (나) Monaco 가 함께 지우는 보조 기본 키 mac ⌥Esc, Linux Ctrl+I 도 위젯까지 가서 제안을 열었습니다. mac·win 의 ⌘I/Ctrl+I 는 `monaco.taide.aiInlineEdit` 이 먼저 받아 영향이 없었습니다.
- 원본 근거: `src/shared/lib/monaco/monaco-keybinding.ts` 194·222-255 의 `-<actionId>` 해제 규칙은 그 명령의 기본 키를 플랫폼별 주 키와 보조 키까지 모두 지웁니다(`KeybindingResolver.handleRemovals`). Monaco 0.56 기본 키: `suggestController.js` 659-665(기본 `CtrlCmd+Space`, 보조 `CtrlCmd+I`, mac `WinCtrl+Space`, 보조 `Alt+Escape`·`CtrlCmd+I`), `gotoError.js` 175-179·198-202·220-224·241-245(⌥F8, ⇧⌥F8, F8, ⇧F8, 모든 플랫폼 같음).
- 자료: `native/taide-native-ui/src/editor-widget-keymap-defaults.json`(19행). 원본 소스에서 생성했고 생성 스크립트는 `docs/utils/2026-12-15-monaco-widget-keybindings.mjs`(실행 `bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-15/docs/utils/2026-12-15-monaco-widget-keybindings.mjs`, 종료 코드 0). 기존 `editor-keymap-defaults.json` 생성(`docs/utils/2026-10-09-monaco-editor-keybindings.js`)과 같은 형식·플랫폼 해석(`binding[platform] ?? binding`, 주 키 + 보조 키)이고, 대상 명령의 `kbOpts` 객체를 원본 파일에서 그대로 읽습니다.
- 수정(`native/taide-native-ui/src/keymap.rs`): `Keymap::new` 가 위 자료를 `editor_widget_defaults` 로 읽습니다(편집기 JSON 해석은 두 곳이 같아 `editor_bindings` 함수로 묶음). `unbound_editor_defaults` 는 재지정한 `monaco.*` 명령의 이 행들을 `platform` 과 함께 `editor_unbound` 로 두고, 재지정하지 않은 다른 편집기 명령(JSON 기본 키·위젯 기본 키)이 겹치는 플랫폼에서 같은 키를 쓰면 뺍니다. `decide_editor_for_platform` 은 현재 플랫폼(`mac`·`win`·`linux`) 행만 비교해 `Decision::Unbound` 를 냅니다. 카탈로그 라벨에서 해제 키를 만들던 코드는 지웠습니다. 앱 쪽 소비(`terminal_surface.rs` `application_keymap_decision` 의 `Unbound` → 소비)는 그대로입니다.
- 검사: UI `keymap::audit_tests::재지정한_위젯_처리_편집기_동작은_모든_플랫폼에서_monaco의_기본_키와_보조_키를_모두_내려놓는다`. (1) 자료의 명령 집합 = 기본 키가 있고 실행 경로가 있으나 편집기 JSON 에 기본 행이 없는 `monaco.*` 명령 집합(위젯 처리 5개), (2) egui OS 를 Mac·Windows·Nix 로 바꾼 context 마다 자료의 각 행을 egui 키 이벤트로 바꿔 편집기 위젯 단축키가 그 명령을 실행함(자료와 위젯이 같은 키를 말함), (3) 다섯 명령을 하나씩 `F9+⌘⌥⇧`(비 mac 은 Ctrl)로 재지정해 실제 창 라우터 `Windows::route` 에 편집기 포커스로 넣었을 때 새 키는 그 명령을 내고, 그 명령의 옛 기본 키는 소비되어 위젯까지 가지 않거나 다른 명령이 받으며(어느 쪽이든 그 명령은 실행 안 됨), 다른 명령의 기본 키 결과는 재지정 전과 같음을 단언합니다. 옛 키 판정 19건(mac 7, win 6, linux 6).

실패 → 통과:

| 검사 | 고치기 전(검사만 추가, 자료 파일은 생성했으나 제품 코드가 아직 읽지 않음) | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::audit_tests::재지정한_위젯_처리_편집기_동작은_모든_플랫폼에서_monaco의_기본_키와_보조_키를_모두_내려놓는다` | `4 failures of 19`: `mac ... "key":"Escape","mods":["alt"] ...: still runs monaco.editor.action.triggerSuggest [None]`, `win ... "key":"Space","mods":["mod"] ... [None]`, `linux ... "key":"Space","mods":["mod"] ... [None]`, `linux ... "key":"I","mods":["mod"] ... [None]` | `keymap::audit_tests` 4 passed, 0 failed |

### 9.2 과대 판정 정정

1. 1절 판정 표의 user-16-audit 을 fixed → partial 로 낮추고, 남은 것을 9.3절에 모았습니다.
2. 1절 끝 문장, 3.1.1, 3.2, 3.5 의 "124행 전부(옛 키가 위젯으로도 실행되지 않음)" 류 문구를 "macOS 기준, 키맵 판정과 편집기 위젯 단축키까지, 옛 키는 카탈로그 주 키, 편집기 본문 고유 키 제외"로 한정했습니다.
3. 수치: 이 묶음 시점 124행 × 3 = 372칸, additions 뒤 최종 코드 126행(앱 43, `monaco.*` 83) × 3 = 378칸으로 둘 다 적었습니다. 기능표 commands-ui-63·66 행도 같은 방식으로 고쳤습니다.
4. additions 묶음의 기능표 commands-ui-103 행 "실기는 QA 7절"을 "QA 8절"로 고쳤습니다(additions QA 의 7절은 검증, 8절이 사용자 실기 항목).

### 9.3 남은 것(partial 사유)

| 항목 | 상태 | 이유 | 확인 방법 |
| --- | --- | --- | --- |
| JSON 이 기본 키를 가진 편집기 명령을 재지정한 뒤 편집기 본문 고유 키 | 결함 여부 미확정 | 예: `monaco.deleteAllLeft`(⌘⌫) 재지정 뒤 native 는 본문 고유 키(`editor_surface.rs` ⌘⌫ → `DeleteToLineStart`)로 여전히 줄 앞까지 지움. 원본은 `-deleteAllLeft` 뒤 ⌘⌫ 가 Monaco 키 바인딩에 걸리지 않고 숨은 입력 영역의 브라우저 기본 편집(macOS 의 줄 앞까지 지우기)으로 가는데, 그 입력 영역에 담긴 범위(전체 줄이 아니라 커서 앞 일부일 수 있음)에 따라 결과가 달라 headless 로 확정하지 못함. 같은 부류(재지정 뒤 옛 키가 동작)라 리뷰 지적대로 이 묶음을 partial 로 둠 | 원본 앱(Tauri)에서 Delete All Left 를 다른 키로 바꾼 뒤 ⌘⌫ 결과를 보고 native 와 비교 |
| 한글 조합 중 ⌘키 | 미확인 | 3.4 의 winit 가설(조합 확정 시 `KeyboardInput` 미발송). 고치려면 winit vendor patch(Cargo 변경)가 필요할 수 있어 사용자 결정 | 7절 실기 3 |
| ⌃Tab·⌃⇧Tab 의 macOS 전달 | 미확인 | headless 검사는 egui 이벤트부터 시작하므로 OS 가 이 키를 창에 넘기는지 못 봄 | 7절 실기 4 |
| 자동완성 위젯의 ⌃⌘I | 기존 위젯 차이, 고치지 않음 | 8절 테스트 부채 행 | 해당 보고 때 |
| 비 mac 의 앱 키·JSON 편집기 키 표 | 미실행 | 8절 테스트 부채 행(위젯 처리 다섯 명령만 9.1 에서 비 mac 확인) | Linux·Windows 배포 검증 때 |

### 9.4 검증(실제 명령과 결과 수)

명령의 `…` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-15` 와 target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-15` 입니다. 모두 `--locked --offline`.

고치기 전 기준:

- UI 전체 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco`(이번 수정 전에 다시 실행): 1079 passed, 0 failed (34 filtered out).
- 앱 lib 필터(`commands keymap terminal editor string_audit`, `--test-threads=2`, 휴지통 검사 3개 skip): 627 passed. additions QA 7절의 마지막 코드 실행 결과를 재사용했습니다(UI 기준 수가 같아 코드 상태가 같음을 확인, 앱 코드는 이번 수정에서 바꾸지 않음).

고친 뒤:

- UI `cargo test --quiet … --features native-host,inspection --lib -- keymap::audit_tests`: 4 passed, 0 failed (522 filtered out).
- UI 전체 같은 명령: 1080 passed, 0 failed (34 filtered out). 늘어난 1건은 9.1 검사입니다. `--skip snippet_ --skip 설치된_monaco` 로 뺀 검사는 worktree 에 `node_modules` 가 없어 실행하지 못했습니다(이번 변경과 무관, 메인 병합 게이트).
- UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings`: 종료 코드 0(경고는 vendored egui `scene.rs` 의 기존 `f32::EPSILON` 한 건).
- UI `cargo check --quiet --lib`(feature 없이): 종료 코드 0. 참고로 feature 없이 `--all-targets` 는 기존 `settings-sections-view-tests.rs` 2898·3001 의 `inspection()` 호출이 `inspection` feature 를 요구해 컴파일되지 않습니다(이번 변경 전부터 있던 것, 게이트 명령은 feature 를 켬).
- UI `cargo fmt -- --check`: 종료 코드 0(`cargo fmt` 는 `keymap-audit-tests.rs` 줄바꿈만 바꿈).
- 앱 lib 필터 `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- commands keymap terminal editor string_audit --test-threads=2 --skip <휴지통 검사 3개>`: 627 passed, 0 failed (770 filtered out, 132.06s). 흔들려 재실행한 검사는 없습니다. 앱 소스는 이번 수정에서 바꾸지 않았고, 이 실행이 바뀐 UI crate 와 함께 앱 lib 검사 대상을 컴파일했습니다.
- remote-web wasm check 는 원격 삭제(2026-12-14 사용자 결정)로 해당 없음입니다.

### 9.5 비차단 리뷰 항목 처리

| 항목 | 처리 |
| --- | --- |
| 1. Win/Linux 의 재지정한 triggerSuggest Ctrl+Space | 9.1 에서 고침(테스트 부채 기록 대신 수정), 보조 키 누락도 함께 고침 |
| 2. commands-ui-103 의 실기 절 번호 | 9.2 의 4 |
| 3. 수치 124/372 → 126/378 | 9.2 의 3 |
| 4. 기능표 상단 합계 표 | 지시대로 건드리지 않음. commands-ui-103·104 두 행이 늘어 어긋나므로 메인이 병합 뒤 `bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote` 로 재집계해야 합니다(616행, commands-ui 104행 중 complete 100행 예상) |
| 5. 03-architecture 14절 "목록 끝에만 추가" 위반 | 기록만 함. 리뷰가 형제 lane 워크트리와 hunk 위치를 대조해 충돌 위험이 낮다고 확인했고, 지금 위치를 옮기면 그것 자체가 요청 밖 재배치라 바꾸지 않음 |
| 6. 새 실제 App 검사의 CI 소요·부하 민감도 | 기록만 함. 이번 앱 필터 실행 132.06s, 흔들림 없음. CI 첫 실행의 시간과 안정성은 메인 병합 게이트에서 확인 필요 |
| 7. `ADDED_SHORTCUTS`(검사 상수)와 `keymap-defaults.json` 의 이중 자료원, `settings.open` 전용 매칭 규칙 | 기록만 함(동작 문제 없음, UI 검사가 두 값이 다르면 실패) |
| 8. 코드 확인으로 통과한 항목(a~d) | 해당 없음(리뷰의 통과 판단) |

### 9.6 사용자 실기 항목(추가)

1. macOS: 키 바인딩 편집기에서 "Trigger Suggest"를 ⌘J 로 바꾼 뒤 편집기 본문에서 ⌥Esc / 제안 목록이 열리지 않음(바꾸기 전에는 열림), ⌘I / 재지정 전과 같은 AI 인라인 편집 동작(원본과 같이 `taide.aiInlineEdit` 이 먼저 받음) / 9.1.
2. (Windows·Linux 배포 때) 같은 재지정 뒤 Ctrl+Space / 제안 목록이 열리지 않음, Linux 에서 Ctrl+I 도 열리지 않음 / 9.1.
3. 키 바인딩 편집기에서 "Delete All Left"를 다른 키로 바꾼 뒤 편집기 본문에서 ⌘⌫, 같은 조작을 원본 앱에서도 / 두 결과를 비교해 알려 주세요(9.3 첫 행의 결함 여부 판정용) / 9.3.
