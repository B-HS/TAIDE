# fix-desktop-37 keys: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### editorKeys-1. 찾기 창을 연 채 본문을 누르면 Escape가 듣지 않고, 본문에서 누르는 찾기 단축키가 모두 무시됨

- 심각도: blocker, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/scenarios/b14.json
- 순서: ⌘F → "foo" 입력 → 본문의 글자를 눌러 초점을 옮김 → Escape. 같은 상태에서 ⌥⌘C, ⌥⌘R, ⌥Enter, ⇧⌘1 도 누름(같은 폴더의 b15.json e6~e9). 시나리오가 표본 파일을 고치므로 다시 돌리기 전에 cd /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/oracle && bun gen.ts b14.json ../work/b14 로 되돌림(다른 시나리오도 이름만 바꿔 같은 방법)
- 원본 동작: Escape 한 번에 찾기 창이 닫힘. node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findController.js:870-878 의 CloseFindWidgetCommand 는 편집기 초점(EditorContextKeys.focus)이면 우선순위 105로 먼저 잡음. ⌥⌘C/W/R/L/P, ⌥Enter, ⇧⌘1 도 같은 파일 880-1000 에 등록돼 있음
- native 결과: Escape를 몇 번 눌러도 창이 그대로이고, 키를 삼키기 때문에 다중 커서나 선택도 풀리지 않음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/shots/b14-e1-b.png, b14-e2-b.png, b14-e2-c.png, b14-e3-b.png, b14-e3-c.png). 옵션 토글, ⌥Enter, ⇧⌘1 도 아무 일이 없음(b15-e6-regex.png, b15-e7.png, b15-e9.png). 입력칸에 초점이 있을 때는 정상. e1, e2, e3, e6, e7, e9 와 b13 의 b7 에서 재현
- 원인(점검자): native/taide-native-app/src/domains/editor.rs:7554-7557 이 본문의 키를 DocumentEdit::Find(command) 로 document_edits 에 넣고 true 를 돌려줌. 이 목록을 소비하는 자리(7408)는 같은 프레임에서 이미 지났고, 목록은 프레임마다 새로 만드는 WindowPass.document_edits 라 native/taide-native-app/src/application.rs:2319-2325 의 finish_frame 에서 버려짐. 다음 프레임의 목록은 editor_state.document_edits 에서 옴(editor.rs:6206)
- 고치는 방법(점검자 제안): 본문에서 만든 찾기 명령을 프레임을 넘어 남는 editor_state.document_edits 로 보내거나, 편집기를 그린 바로 뒤에 find.execute 로 실행함. 실제 App 에서 본문 초점의 Escape 를 누르는 검사를 추가
- 재현 확인자의 근거: 재현됨(scenarios/verify-find-body.json). ⌘F, foo 입력, 본문 클릭 뒤 Escape 두 번에도 찾기 창이 남고 ⌥⌘C/W/R, ⌥Enter도 무반응(shots/verify-1b-esc2.png, verify-1f-altenter.png). 코드에서 domains/editor.rs:6206에서 목록을 꺼내고 7408에서 소비한 뒤 7554-7557에서 같은 프레임의 목록에 넣는 것을 확인. 원본 findController.js의 CloseFindWidgetCommand는 EditorContextKeys.focus, 우선순위 105. 범위 정정: 본문에서 누른 ⌘F, ⌘G, F3는 정상 동작함(verify-1g, 1h, 1i). 무시되는 것은 editor_shortcut이 맡는 키(Escape, ⌥Enter, ⌘⌥Enter, ⇧⌘1, ⌥⌘C/W/R/L/P)이며, '찾기 단축키가 모두 무시됨'은 과장. ⌘F로 입력칸에 돌아가 Escape를 누르면 닫힘.

### editorKeys-2. 여러 줄을 선택하고 ⌥⌘F를 누르면 초점이 찾기 칸이 아니라 바꾸기 칸에 감

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/scenarios/f24b.json
- 순서: 두 줄을 선택(키보드나 끌기) → ⌥⌘F → "foo" 입력
- 원본 동작: 찾기 칸에 초점. node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findController.js:823-855 의 StartFindReplaceAction 은 한 줄 안의 선택일 때만 바꾸기 칸으로 보냄
- native 결과: 찾기 칸은 빈 채 "foo"가 바꾸기 칸에 들어가고 No results 로 남음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/shots/f24b-s2-scope.png, b13-b10.png). f24b 의 s1·s2, b5 의 f24, b13 의 b10 에서 재현. 선택 영역 안에서 바꾸기를 하려는 흐름이 바로 막힘
- 원인(점검자): native/taide-native-ui/src/editor-find.rs:301-313 이 selection.anchor != selection.head 만 보고 FindFocus::Replace 를 고름. 시작 줄과 끝 줄이 같은지 보지 않음
- 고치는 방법(점검자 제안): 선택이 비어 있지 않고 한 줄 안일 때만 Replace, 그 밖에는 Find 로 함(찾기 칸에 이미 초점이 있던 경우는 지금대로)
- 재현 확인자의 근거: 재현됨(scenarios/verify-replace-focus.json). 끌기와 ⇧↓로 만든 여러 줄 선택 모두 ⌥⌘F 뒤 입력이 바꾸기 칸에 들어가고 No results(shots/verify-2b-drag.png, 2c-kb.png). 한 줄 선택은 원본과 같음(2d). editor-find.rs:301-313은 anchor != head만 보고, findController.js의 StartFindReplaceAction은 startLineNumber == endLineNumber일 때만 바꾸기 칸으로 보냄.

### editorKeys-3. 들여쓴 줄에서 Enter를 두 번 누르면 빈 줄에 자동 들여쓰기 공백이 남음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/scenarios/b8.json
- 순서: "    abc" 끝에서 Enter 를 두 번 이상 누르고 글자 입력(x5, x6). ⌘Enter 두 번(x7), TypeScript(b13.json b11), Java(b7.json t20·t29)도 같음
- 원본 동작: 빈 줄의 자동 들여쓰기는 다음 편집 때 지워짐("    abc\n\n\n    1"). node_modules/monaco-editor/esm/vs/editor/common/model/textModel.js:988-1053 의 trimAutoWhitespace(기본값 true). 원본은 이 옵션을 바꾸지 않음. 실제 Monaco 0.56 을 같은 키로 돌려 확인
- native 결과: 저장한 파일이 "    abc\n    \n    \n    1" 이 되어 줄 끝 공백이 남음. 함수 사이에 빈 줄을 넣을 때마다 git diff 에 공백 줄이 생김. 6개 사례에서 재현
- 원인(점검자): native/taide-native-editor/src/language-typing.rs:262 의 insert_line_break 에 자동 공백 정리에 해당하는 처리가 없음. native 전체에 trimAutoWhitespace 대응 코드가 없고, docs/quality-assurance/2026-10-06-native-batch1-integration.md:48 에 남은 일로만 적혀 있음
- 고치는 방법(점검자 제안): Enter 나 줄 넣기로 만든 들여쓰기만 있는 줄을 문서에 기억해 두고, 다음 편집에서 그 줄이 여전히 공백뿐이고 편집 대상이 아니면 함께 지움(같은 실행 취소 묶음)
- 재현 확인자의 근거: 재현됨(scenarios/verify-typing.json). 저장 결과가 native는 "    abc\n    \n    \n    1", 실제 Monaco(oracle/verify-o1.json)는 "    abc\n\n\n    1". Enter 뒤 다른 줄로 이동해 입력해도 native는 빈 줄 공백이 남음. TypeScript 함수 안에서도 같음. textModel.js:988의 trimAutoWhitespace 확인. QA 문서(2026-10-06-native-batch1-integration.md:48)에 남은 일로만 있고 결정 문서와 2차 lane finding에는 없음.

### editorKeys-4. ⌃A ⌃E ⌃B ⌃F ⌃N ⌃P ⌃D ⌃H ⌃O 등 macOS 커서 키가 편집기에서 아무 일도 하지 않음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/scenarios/b1.json
- 순서: 본문에서 ⌃A, ⌃E, ⌃F, ⌃B, ⌃N, ⌃P, ⌃D, ⌃H, ⌃O, ⇧⌃E 를 각각 누르고 글자를 입력(e1~e8, e10, e13). ⌘PageDown, ⌃PageDown 도 누름(b11.json i1, i2)
- 원본 동작: 줄 처음·끝, 한 글자·한 줄 이동, 앞뒤 삭제, 커서 뒤 줄 나누기. node_modules/monaco-editor/esm/vs/editor/browser/coreCommands.js:519,550,581,645,820,831,930,941,1566,1621,1643 의 mac 키. ⌃PageUp/Down, ⌘PageUp/Down 은 커서를 두고 화면만 스크롤(같은 파일 1120,1143,1191,1214)
- native 결과: 10개 키 모두 커서와 글이 그대로임. ⌃K, ⌃T, ⌃J 는 됨. ⌘PageDown, ⌃PageDown 도 스크롤이 없음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorKeys/shots/b11-i1-a.png, 첫 줄이 row 1 그대로)
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:5309-5355 의 key_action 이 수식키가 있으면 "_ if !is_plain => return None" 으로 버리고, editor-keymap-defaults.json 에도 이 키가 없음. docs/quality-assurance/2026-10-06-native-batch1-editor-input.md:151 에 "범위 밖"으로 적힌 기록만 찾았고 acknowledge 결정은 찾지 못함
- 고치는 방법(점검자 제안): key_action 에 mac 의 ⌃ 키 분기(⌃A/E 는 줄 처음·끝과 Shift 선택, ⌃B/F/N/P 이동, ⌃D/H 삭제, ⌃O 줄 나누기)와 화면 스크롤 키를 추가
- 재현 확인자의 근거: 재현됨(scenarios/verify-keys.json). ⌃A/E/F/B/N/P/D/H/O, ⇧⌃E 10개 모두 실제 Monaco와 결과가 다르고 native는 아무 일도 없음. 대조로 ⌃K는 동작해 드라이버의 ⌃ 전달 문제는 아님. ⌘PageDown, ⌃PageDown도 스크롤 없음(shots/verify-4p-cmdpgdn.png, 4p-ctrlpgdn.png). editor_surface.rs key_action의 '_ if !is_plain => return None' 확인. batch1-editor-input.md:151의 '범위 밖' 기록만 있고 acknowledge 결정은 없음.
