# fix-desktop-36 documents: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### editorFiles-1. diff·Welcome·열 수 없는 파일 탭에 갔다가 같은 파일 탭으로 돌아오면 편집기에 초점이 없어 입력이 사라짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s30-focus-return2.json
- 순서: 1) a.txt 를 열고 입력. 2) Git 패널에서 c.txt 를 눌러 diff 탭을 엶(c.txt 는 미리 고쳐 둠). 3) ⌘W 로 diff 탭을 닫거나 a.txt 탭을 누름. 4) 바로 글자를 입력. 같은 결과가 나온 경로: Welcome 탭 갔다 오기(탭 누르기, ⌃Tab 과 ⌃⇧Tab), binary.bin 탭을 ⌘W 로 닫기. 다른 재현 시나리오: s26-tab-focus-single, s27-tab-focus-saved, s29-focus-return, s24-bgreload-focus. 설정이나 터미널 탭을 거친 경우와 다른 파일 탭으로 옮긴 경우는 정상.
- 원본 동작: 탭을 활성화하면 편집기가 키보드 초점을 가져 바로 입력됨. /Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/features/editor/code-editor.tsx 의 model attach effect: 다른 종류의 탭에서 돌아오면 EditorPane 이 새로 mount 되어 activePathRef 가 비어 있으므로 isPathChange 가 참이고 editor.focus() 를 부름
- native 결과: 커서가 보이지 않고 입력한 글자가 문서에 들어가지 않음. 본문을 눌러야 입력됨. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w1/shots/s30-diffclose.png(D 없음), s30-binaryclose.png(B 없음), s30-ctrltabback.png(T 없음), s26-1.png(Q 없음), s29-afterdiff.png(D 없음). 모두 같은 폴더
- 원인(점검자): native/taide-native-app/src/domains/editor.rs:7024 가 마지막으로 초점을 준 (pane, tab) 인 self.focused 와 다를 때만 초점을 요청함. 설정(domains/settings.rs:1686)과 미리보기(domains/preview.rs:891)는 그릴 때 self.focused 를 None 으로 되돌리고 터미널과 검색 편집기는 자기 값으로 바꾸지만, Welcome, diff, 열 수 없는 파일 화면은 그대로 둠. 그래서 같은 탭으로 돌아오면 이미 초점을 준 것으로 봄. Claude diff, 열기 실패, 삭제된 원본의 초안 화면도 되돌리는 코드가 보이지 않으나 실행해 보지는 않음
- 고치는 방법(점검자 제안): 편집기가 아닌 내용을 그리는 모든 tab_content 분기에서 target pane 이면 self.focused 를 None 으로 되돌림. 또는 pane 의 활성 탭이 바뀐 때를 한곳에서 감지해 초점을 다시 요청함. 검사는 앱 하네스에서 파일 → diff → ⌘W → Text 이벤트 순서로 문서 내용을 확인
- 재현 확인자의 근거: 재현됐습니다(verify-f1-focus.json, verify-f1-binary.json). diff 탭을 ⌘W 로 닫은 뒤, diff 에서 a.txt 탭을 누른 뒤, Welcome 에서 돌아온 뒤, binary.bin 탭을 ⌘W 로 닫은 뒤에 친 글자(2, 4, 6, 8)는 모두 사라졌습니다. 대조군인 설정 탭 왕복(S)과 다른 파일 탭 왕복(F)은 들어갔고 저장한 a.txt 는 '1alpha/beta/gamma/9SF' 입니다. ⌃Tab 경로와 터미널 대조군은 다시 돌리지 않았습니다. 원본은 pane-node-view.tsx 178-208행에서 EditorPane 이 diff, Welcome 과 다른 자리라 다시 mount 되고 code-editor.tsx 364-371행이 focus() 를 부릅니다. native 는 editor.rs 의 self.focused 비교로만 초점을 요청하며, 이 값을 None 으로 되돌리는 곳은 settings.rs:1686, preview.rs:891, editor.rs:1299 뿐입니다.

### terminal-4. 이미 열린 터미널로 돌아오거나 다시 시작했을 때 터미널이 키보드 초점을 받지 못해 입력한 글자가 사라지거나 사이드바에서 실행됨

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/scenarios/t27.json
- 순서: 다섯 경로에서 재현했습니다. (가) 터미널에서 ⌃`로 Welcome 탭에 갔다가 다시 ⌃`로 돌아와 `echo AFTER-TOGGLE`을 입력(t10). (나) Welcome 탭을 눌렀다가 Terminal 탭을 누르고 입력(t23). (다) Git 패널에서 README.md를 눌러 diff 탭을 연 뒤 ⌃`로 터미널에 와서 `echo FROM-DIFF`와 Enter 입력(t27, t24). (라) `exit` 뒤 "다시 시작"을 누르고 입력(t05b, h8). (마) ⌘W로 닫은 터미널을 ⌘⇧T로 다시 열고 입력(t26).
- 원본 동작: 원본은 터미널 탭이 화면에 나올 때마다 TerminalView가 새로 mount 되고, 그 칸이 초점 칸이면 `if (initialAutoFocusRef.current) term.focus()`로 바로 입력을 받습니다(old-taide/src/features/terminal/terminal-view.tsx의 autoFocus 설명과 open 직후 코드). 다시 시작도 종료 화면 대신 TerminalPane이 새로 mount 되어 같습니다(old-taide/src/widgets/terminal-pane/terminal-session.tsx `handleRestart`).
- native 결과: 터미널은 보이지만 커서가 속이 빈 사각형으로 남고, 입력한 글자가 나타나지 않습니다. (다)에서는 초점이 Git 패널의 README.md 행에 남아 있어, 터미널에 치려던 Enter 뒤에 화면이 diff 탭으로 바뀝니다. 근거: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t27-toggle1.png(터미널이 보이고 커서가 비어 있음), /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t24-b.png(입력 뒤 diff로 바뀜), /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t10-toggle2.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t23-tabclick.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t05b-typed.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/t26-typed.png. 사이에 편집기, 설정, 이미지 미리보기 탭을 지난 경우와 프로젝트를 바꿨다 온 경우, 팔레트를 닫은 경우는 정상입니다.
- 원인(점검자): native/taide-native-app/src/domains/terminal_agent.rs:714 `show_terminal_tab`의 `request_focus`가 마지막으로 초점을 가진 (칸, 탭)인 `self.focused`가 이 탭과 다를 때만 참입니다. Welcome 탭과 Git diff 탭은 `self.focused`를 바꾸지도 비우지도 않으므로(표시 경로에서 비우는 곳은 domains/settings.rs:1686과 domains/preview.rs:891) 돌아온 터미널은 이미 초점이 있던 탭으로 보고 초점을 요청하지 않습니다. 그 사이 egui 초점은 그려지지 않은 위젯이라 풀립니다. 종료 화면과 다시 연 탭도 같은 (칸, 탭) 값이라 같습니다.
- 고치는 방법(점검자 제안): `self.focused`가 가리키는 탭이 그 프레임에 활성 탭이 아니면 비우거나, 활성 탭이 바뀐 프레임과 종료 화면에서 셸로 돌아온 프레임에 `request_focus`를 참으로 줍니다. Welcome과 diff를 포함한 모든 탭 종류를 도는 검사를 더합니다. 편집기 탭도 같은 `self.focused` 조건을 쓰면 함께 확인해야 합니다.
- 재현 확인자의 근거: 다섯 경로를 모두 다시 돌려 재현했습니다. Ctrl+백틱 왕복, Welcome 탭에서 Terminal 탭 누르기, diff 탭에서 복귀, exit 뒤 다시 시작, Cmd+W 뒤 Cmd+Shift+T에서 커서가 빈 사각형이고 입력한 글자가 나타나지 않았습니다. diff 경로에서는 Enter 뒤 화면이 README.md (diff) 탭으로 바뀌었습니다. 처음 탭을 연 직후의 입력은 정상입니다. 코드: domains/terminal_agent.rs:714-719의 request_focus 조건과 747행, self.focused를 비우는 곳은 settings.rs:1686과 preview.rs:891입니다. 원본은 terminal-view.tsx:331에서 mount 때 term.focus()를 부르고, pane-node-view.tsx가 활성 탭만 그린다는 설명이 같은 파일 주석에 있습니다. 2차 lane finding에는 없습니다. 스크린샷: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-terminal/shots/verify-t27-toggle1.png, verify-t27-typed.png, verify-t10-toggle2.png, verify-t23-tabclick.png, verify-t05b-typed.png, verify-t26-typed.png

### settings-4. Welcome 탭에서 터미널·편집기 탭으로 돌아오면 키보드 포커스가 가지 않아 입력이 버려짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/scenarios/sg5.json
- 순서: 터미널(또는 파일) 탭을 쓰다가 Welcome 탭을 누르고, 다시 터미널(또는 파일) 탭을 누른 뒤 바로 입력합니다.
- 원본 동작: 원본은 활성 탭의 화면을 새로 붙일 때 포커스를 줍니다. 터미널: old-taide/src/features/terminal/terminal-view.tsx:331의 term.focus(). 편집기: old-taide/src/features/editor/code-editor.tsx:371의 editor.focus(). 둘 다 pane-node-view.tsx가 autoFocus={node.id === focusedPaneId}로 넘깁니다.
- native 결과: 터미널 커서가 빈 상자(포커스 없음)로 남고 입력한 echo 명령이 들어가지 않습니다(shots/sg5-term.png, sg3-2.png, sg2-term.png). 편집기도 글자가 들어가지 않습니다(shots/sg5-ed.png). 설정 탭이나 다른 파일 탭에서 돌아오면 정상입니다(shots/sg4-term.png, sg4-ed.png, sg3-4.png).
- 원인(점검자): 편집기는 self.focused(마지막으로 포커스한 pane과 탭)가 지금 탭과 다를 때만 포커스를 요청합니다(native/taide-native-app/src/domains/editor.rs:7024-7028). 터미널은 포커스를 얻으면 같은 값을 적습니다(domains/terminal_agent.rs:746-747). 설정과 미리보기는 그려질 때 이 값을 비우지만(domains/settings.rs:1686, domains/preview.rs:891), Welcome 탭을 그리는 경로에는 비우는 곳이 없습니다. 그래서 같은 탭으로 돌아오면 이미 포커스한 것으로 봅니다. 터미널의 포커스 요청 조건문 자체는 읽지 않았습니다.
- 고치는 방법(점검자 제안): 편집 영역의 활성 탭이 Welcome이거나 빈 pane일 때도 self.focused를 None으로 비웁니다. 탭 종류마다 따로 비우지 않고, 활성 탭이 바뀔 때 한곳에서 비우면 diff·검색 편집기 탭도 함께 막을 수 있습니다. 제 영역 밖(탭·터미널)에서 나온 결함이라 다른 점검의 결과와 겹칠 수 있습니다.
- 재현 확인자의 근거: 재현했습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/shots/verify-s4a-after.png, verify-s4b-after.png, verify-s4b-viaset.png). Terminal에서 Welcome을 거쳐 돌아오면 커서가 빈 상자이고 echo가 들어가지 않습니다. 파일 탭에서도 DD가 들어가지 않으며, 설정 탭을 거치면 EE가 들어갑니다. 원본 pane-node-view.tsx는 활성 탭만 그려 다시 마운트하며 autoFocus를 넘기고, terminal-view.tsx:331과 code-editor.tsx:371에서 focus합니다. native는 editor.rs 7024 부근과 terminal_agent.rs:714-718(점검자가 읽지 않았던 조건문을 확인함)이 self.focused가 지금 pane/탭과 같으면 요청하지 않고, settings.rs:1686과 preview.rs:891과 달리 Welcome 경로는 비우지 않습니다. 2차 lane finding과 앞선 점검 기록에는 없습니다.

### editorFiles-2. 바깥에서 바뀐 파일을 다시 읽으면 커서가 관계없는 줄·열로 옮겨짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s42-reload-cursor.json
- 순서: 1) 300줄 파일 n.txt 를 열고 200행 3열에 커서를 둠(저장하지 않은 변경 없음). 2) 캡처 s42-0 직후 셸에서 파일 맨 앞에 20줄을 넣어 저장. 3) 다시 읽힌 뒤 @ 를 입력. 시나리오 파일만 돌리면 2단계가 일어나지 않으므로 캡처가 생긴 뒤 셸로 파일을 바꿔야 함. 다른 재현: s43-reload-cursor-bg(앞 40줄 삭제), s25-fgreload-focus.
- 원본 동작: 줄과 열을 유지(200행 3열). /Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/entities/editor/model-registry.ts 의 applyExternalContent 가 editor.saveViewState() → setValue → restoreViewState 로 줄·열 기준 위치를 되돌림
- native 결과: 200행 3열 → 185행 7열, 150행 2열 → 144행 7열, 3행 2열 → 2행 1열. 이어서 친 글자가 line 1@65 처럼 단어 가운데로 들어감. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w1/shots/s42-0.png, s42-1.png, s42-2.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/shots/s43-2.png, s25-typed.png
- 원인(점검자): native/taide-native-editor/src/store.rs 의 refresh_clean_file(1064행)이 선택을 view.rs:124 clamped 로 옮김. clamped 는 byte 위치를 새 본문 길이로 자르기만 하므로 앞쪽 길이가 달라지면 다른 줄을 가리킴. choose_disk 의 ViewDisk(1203행)도 같은 함수를 씀
- 고치는 방법(점검자 제안): 새 rope 로 바꾸기 전에 anchor 와 head 를 (줄, UTF-16 열)로 바꿔 두고, 새 rope 에서 줄 수와 줄 길이로 자른 byte 로 되돌림. 디스크 내용을 다시 읽는 두 경로에 모두 적용
- 재현 확인자의 근거: 재현됐습니다(verify-f2-reload.json, 실행 중 파일 앞에 20줄 삽입). 상태바가 200행 3열에서 205행 7열(삽입 전 185행의 내용)로 옮겨졌고, 이어 친 @ 가 'line 1@85' 로 들어갔습니다. 도착 위치는 삽입한 byte 길이에 따라 달라집니다. 원본 model-registry.ts 202-213행은 saveViewState, setValue, restoreViewState 로 줄·열을 유지하며 editor-pane.tsx:250 이 이 함수를 씁니다. native 는 store.rs:1064 가 view.rs:124 의 byte 기준 clamped 를 씁니다. store.rs:1203 의 디스크 보기 경로는 코드로만 확인했습니다.

### editorFiles-3. BOM 이 있는 파일의 맨 앞에 입력하고 저장하면 BOM 이 파일 중간에 남음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s50-appfile.json
- 순서: 1) EF BB BF 로 시작하는 bom.txt 를 엶(커서는 1행 1열). 2) A 를 입력하고 ⌘S(시나리오의 마지막 부분). 다른 재현: s01-basic(X 입력), s35-bom(⌘← 뒤 #! 입력. → 를 한 번 눌러도 화면의 커서가 움직이지 않는 것도 보임).
- 원본 동작: BOM 은 본문 밖에 두고 입력은 첫 글자 앞에 들어감. 원본은 /Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/common/model/pieceTreeTextBuffer/pieceTreeTextBufferBuilder.js:71 에서 BOM 을 떼고, textModel.js:546 getValue(preserveBOM=false)로 저장해 BOM 없는 파일이 됨
- native 결과: 디스크가 41 EF BB BF 66 69 72 73 74 … 가 됨(보이지 않는 U+FEFF 가 A 와 first 사이에 남음). 상태바 열 번호도 1 큼. 파일 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/files/bom.txt, 화면 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/shots/s50-2.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w1/shots/s35-saved.png
- 원인(점검자): crates/taide-file/src/service.rs 의 decode_utf8_lossy 가 BOM 을 남긴 문자열을 주고, native/taide-native-editor/src/store.rs 가 문서를 다시 읽을 때 Rope::from_str(&file.content) 로 그대로 본문에 넣음. native 와 crates 에서 FEFF 를 검색해 보니 편집 본문의 BOM 을 떼는 코드가 없음
- 고치는 방법(점검자 제안): 문서를 등록하고 디스크를 다시 읽을 때 맨 앞 U+FEFF 를 떼어 metadata 에 표시하고 저장할 때 다시 붙임. 붙이지 않으면 원본과 같지만 BOM 이 없어지므로 보존을 권함. 디스크 내용과의 비교, 충돌 판정, LSP 로 보내는 본문도 뗀 내용 기준으로 맞춤
- 재현 확인자의 근거: 재현됐습니다(verify-f3-bom.json). A 를 입력하고 저장한 bom.txt 의 바이트가 41 ef bb bf 66 69 72 73 74 … 입니다. 원본 Monaco 는 pieceTreeTextBufferBuilder.js:71-72 에서 BOM 을 떼어 본문에 두지 않습니다. native 는 taide-file service.rs:139 의 decode_utf8_lossy 가 BOM 을 남기고 store.rs(1057, 1144, 1193행 등)가 Rope::from_str(&file.content) 로 그대로 본문에 넣습니다. native 와 crates 에서 편집 본문의 BOM 을 떼는 코드는 찾지 못했습니다. 2차 lane finding 에도 BOM 항목은 없습니다.

### preview-6. BOM으로 시작하는 파일의 첫 줄에 보이지 않는 글자가 남아 제목 색이 빠지고 열 번호가 하나 밀림

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/scenarios/bom1.json
- 순서: BOM이 있는 UTF-8 .md(play/fx/md/bom.md)를 열고 Home을 누른 뒤 오른쪽 화살표를 두 번 누름
- 원본 동작: Monaco는 모델을 만들 때 BOM을 떼어 냄(node_modules/monaco-editor/esm/vs/editor/common/model/pieceTreeTextBuffer/pieceTreeTextBufferBuilder.js:70~74). 첫 줄에 제목 색이 있고 오른쪽 화살표 한 번이면 # 뒤로 감
- native 결과: 첫 줄 앞에 노란 세로 표시가 뜨고 제목 색이 없음. 오른쪽 화살표를 한 번 누르면 커서는 제자리인데 상태바만 2열이 됨. 미리보기에서도 제목이 아닌 '# BOM 제목' 글로 나오는데, 이 부분은 원본도 문서를 고치기 전까지 같음(marked에 같은 파일을 넣어 확인). /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/compare/c-bom1.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/md2-bom.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/sel1-bomjson.png
- 원인(점검자): crates/taide-file/src/service.rs:97(decode_utf8_lossy)이 BOM을 그대로 돌려주고, native 문서를 만드는 쪽에서 BOM을 떼는 코드를 찾지 못함(native/taide-native-app·editor·ui의 src를 feff로 검색). 원본은 같은 crate를 쓰지만 Monaco가 떼어 냄
- 고치는 방법(점검자 제안): 편집기 문서를 만들 때 맨 앞 U+FEFF를 떼고, 저장할 때 다시 붙일지 정함(원본은 저장하면 BOM이 없어짐). 공용 crate는 두 앱이 함께 쓰므로 native 쪽에서 처리함
- 재현 확인자의 근거: 재현했습니다(shots/verify-bom0~3.png, verify-bom-prev.png). BOM 파일은 첫 줄 앞에 노란 표시가 뜨고 제목 색이 없습니다. 오른쪽 화살표를 누르면 상태바가 2열, 3열로 늘어 한 칸 밀립니다. 미리보기는 '# BOM 제목' 글로 나옵니다. BOM이 없는 같은 내용(verify-nobom-prev.png)은 정상입니다. crates/taide-file/src/service.rs:97, 139~144가 BOM을 남깁니다. Monaco pieceTreeTextBufferBuilder.js의 acceptChunk는 BOM을 떼어 냅니다. 2차 lane finding에는 없습니다.

### editorFiles-4. 새 파일(Untitled) 탭과 settings.json 탭의 본문 위에 '활성 파일 없음' 줄이 보임

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s12-untitled.json
- 순서: 1) ⌘N 으로 새 파일을 열고 입력. 2) 설정에서 settings.json 열기를 누름(s50-appfile). 다른 재현: s19-saveall, s34-auto-conflict.
- 원본 동작: 경로 줄 없이 편집기만 보임. /Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/editor-pane/untitled-pane.tsx 는 CodeEditor 만 돌려주고, BreadcrumbsBar 를 쓰는 곳은 editor-pane.tsx:534(file 탭)뿐. app-file-pane 에도 없음
- native 결과: 편집 중인 문서 위 32px 줄에 '활성 파일 없음' 이 계속 보임. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w3/shots/s12-typed.png, s12-close.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/shots/s50-0.png
- 원인(점검자): native/taide-native-app/src/domains/editor.rs:7016 이 탭 종류와 관계없이 paint_breadcrumbs 를 부르고, domains/explorer_search.rs:2526 이 File 이 아니면 source 를 None 으로 넘겨 breadcrumbs.rs:275 가 breadcrumbs.noActiveFile 을 그림
- 고치는 방법(점검자 제안): TabKind::File 일 때만 breadcrumb 을 그리고 그 밖에는 자리도 잡지 않음. fix-desktop-32-body 의 editorBody-4 가 같은 자리의 간격을 고치므로 그 lane 과 함께 처리하면 충돌이 적음
- 재현 확인자의 근거: 재현됐습니다(verify-f4-untitled.json). Untitled-1 탭과 settings.json 탭 모두 본문 위에 '활성 파일 없음' 줄이 화면에 보입니다. 원본은 BreadcrumbsBar 를 editor-pane.tsx:534 에서만 쓰고 untitled-pane.tsx 와 app-file-pane.tsx 에는 없습니다. fix-desktop-32-body 의 editorBody-4 는 breadcrumb 과 본문 사이 간격 문제라 중복이 아닙니다.

### settings-6. settings.json·AI 프롬프트·새 파일 탭 위에 "활성 파일 없음" 줄이 나옴

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/scenarios/sj1.json
- 순서: 설정 > 'settings.json 열기', 설정 > AI > 프롬프트 연필 단추(scenarios/ai3.json), 탭 줄의 + > '새 파일'(scenarios/un1.json)을 각각 엽니다.
- 원본 동작: 원본에서 경로 줄(BreadcrumbsBar)은 파일 탭의 EditorPane에만 있습니다(old-taide/src/widgets/editor-pane/editor-pane.tsx:534). app-file-pane.tsx와 untitled-pane.tsx에는 없어 편집기가 탭 바로 아래에서 시작합니다.
- native 결과: 세 탭 모두 본문 위에 높이 약 32px의 줄이 생기고, 파일을 편집하고 있는데 '활성 파일 없음'이라고 나옵니다(shots/sj1-open.png, ai3-prompt.png, un1.png).
- 원인(점검자): 텍스트 편집기 공통 그리기가 탭 종류와 상관없이 paint_breadcrumbs를 부릅니다(native/taide-native-app/src/domains/editor.rs:7016). domains/explorer_search.rs:2526-2538은 File이 아니면 source를 None으로 두고, breadcrumbs.rs:271-283이 None일 때 이 문구를 그립니다.
- 고치는 방법(점검자 제안): File 탭이 아니면 경로 줄을 그리지 않고 높이도 차지하지 않게 합니다.
- 재현 확인자의 근거: 새 파일, 커밋 메시지 프롬프트, settings.json 탭 세 곳에서 본문 위에 '활성 파일 없음' 줄을 재현했습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/shots/verify-s6-untitled.png, verify-s6-prompt.png, verify-s5-app.png). 원본 BreadcrumbsBar는 editor-pane.tsx:534 한 곳에서만 그리고, app-file-pane.tsx와 untitled-pane.tsx는 CodeEditor만 반환합니다. native breadcrumbs.rs는 source가 None이면 이 문구를 그리고, explorer_search.rs는 File이 아니면 None입니다. 2차 lane finding에는 없습니다(sidebarPanels-21은 outline 문구로 다른 건입니다). 새 파일 탭을 열 때마다 보이는 잘못된 문구이므로 minor에서 noticeable로 올립니다.

### language3-5. 새 파일(Untitled), settings.json, AI 프롬프트 탭 위에 "활성 파일 없음" 띠가 나옴

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/scenarios/toure-ko.json
- 순서: 1) 탭 줄의 + → 새 파일, 글자를 입력 2) 또는 명령 팔레트에서 "settings.json 열기"(np-ko.json), 설정 → AI → 프롬프트 템플릿 편집(hk-ja.json). toure 를 다시 돌릴 때는 play/err/conf.txt 를 one, two, three 세 줄로 되돌림
- 원본 동작: 원본은 이 탭들에 breadcrumb 띠를 그리지 않습니다. BreadcrumbsBar 는 old-taide/src/widgets/editor-pane/editor-pane.tsx:534 에만 있고, untitled-pane.tsx:193-212 는 CodeEditor 만 돌려주며 app-file-pane 에도 없습니다.
- native 결과: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/shots/ 의 te09-untitled-ko.png("활성 파일 없음"), te09-untitled-en.png("No active file"), np03-settingsjson-ko.png, hk08-prompt-ja.png("アクティブなファイルがありません"). 열어서 편집하는 중인데도 파일이 없다고 나오고, 띠 높이만큼 본문이 내려갑니다.
- 원인(점검자): native/taide-native-app/src/domains/editor.rs:7016 이 탭 종류와 관계없이 paint_breadcrumbs 를 부르고, native/taide-native-app/src/breadcrumbs.rs:271-283 이 source 가 없으면 breadcrumbs.noActiveFile 을 그립니다.
- 고치는 방법(점검자 제안): 프로젝트 파일 탭이 아니면(Untitled, AppFile) breadcrumb 을 그리지 않고 높이도 잡지 않습니다.
- 재현 확인자의 근거: 새 파일 탭과 settings.json 탭에서 "활성 파일 없음" 띠를 재현했습니다(verify-crumb-untitled.png, verify-crumb-settingsjson.png). 원본에서 BreadcrumbsBar를 그리는 곳은 editor-pane.tsx:534 한 곳뿐이고, untitled-pane.tsx:193-212와 app-file-pane은 CodeEditor만 돌려줍니다. native domains/editor.rs:7016은 탭 종류와 관계없이 paint_breadcrumbs를 부르고, breadcrumbs.rs:271-281이 noActiveFile을 그립니다. AI 프롬프트 탭은 이번에 다시 돌리지 않았습니다. 2차 lane finding(editorBody-4/5/9, sidebarPanels-21)은 다른 증상입니다.

### editorFiles-8. 저장하지 않은 파일을 다른 칸에 하나 더 열면 새 탭에 저장 안 됨 표시가 없음

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s32-twopanes.json
- 순서: 1) a.txt 를 고침(저장 안 함). 2) ⌘\ 로 오른쪽 칸으로 옮기고 왼쪽 칸에서 탐색기로 a.txt 를 다시 엶. 다른 재현: s31b.
- 원본 동작: 두 탭 모두 저장 안 됨 점이 보임. /Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/editor-pane/use-editor-file-persistence.ts 의 adoptLiveModelEdit 가 이미 고친 본문을 이어받으며 setTabDirty(true) 를 부름
- native 결과: 왼쪽 a.txt 탭은 닫기(✕) 표시이고 오른쪽만 노란 점. 닫을 때의 저장 질문은 정상으로 나옴. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w1/shots/s32-two.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/shots/s31b-typed.png
- 원인(점검자): native/taide-native-app/src/domains/editor.rs 의 report_document_change(7883행)가 내용이 바뀐 때에만 그 순간 붙어 있는 view 의 탭에 SetDirty 를 보냄. 나중에 attach_view 로 붙은 탭에는 보내지 않음
- 고치는 방법(점검자 제안): 새 view 를 붙일 때 문서가 dirty 이고 tab.dirty 가 false 이면 그 탭의 dirty 도 보냄
- 재현 확인자의 근거: 재현됐습니다(verify-f7-panes.json 의 q2 캡처). 고친 a.txt 의 새 왼쪽 탭은 닫기 표시이고 오른쪽 탭만 노란 점입니다. 원본 use-editor-file-persistence.ts 320-324, 593-603행은 이미 고친 본문을 이어받으며 setTabDirty(true) 를 부릅니다. native 는 editor.rs 7883-7912행의 report_document_change 가 내용이 바뀔 때만 SetDirty 를 보냅니다. 재현 경로는 editorFiles-7 을 거친 것만 확인했고, 옆에 열기 경로는 실행하지 않았습니다.

### editorFiles-9. 닫기 질문에서 저장이 실패하면 질문 창이 그대로 남아 있음

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/scenarios/s16-fail.json
- 순서: 1) sealed/inner.txt 를 고침. 2) 캡처 s16-typed 직후 셸에서 chmod 555 sealed. 3) ⌘W → 저장. 다른 재현: s48-autosave-fail.
- 원본 동작: 질문 창은 닫히고 탭과 변경은 남으며 오류 알림이 뜸. /Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/editor-area/use-request-close-tab.tsx 의 handleSave 가 setPendingClose(null) 을 먼저 부름
- native 결과: 알림이 뜬 뒤에도 질문 창이 5초 넘게 그대로이고, 취소를 눌러야 편집기로 돌아감. 변경은 보존됨. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w2/shots/s16-close-failed.png, s16-unsealed.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-editorFiles/w3/shots/s48-5.png
- 원인(점검자): native/taide-native-app/src/domains/editor.rs:1640 부근의 저장 오류 처리가 phase 를 TabClosePhase::Confirm 으로 되돌림. 여러 탭 닫기에는 cancel_failed_batch_prepare(4961행)가 있지만 탭 하나를 닫을 때는 해당하지 않음
- 고치는 방법(점검자 제안): 탭 하나의 저장 실패도 pending_tab_close 를 비워 질문 창을 닫음. 형식 맞추기를 거친 저장의 실패 경로(4407행)도 함께 맞춤
- 재현 확인자의 근거: 재현됐습니다(verify-f9-closefail.json, 실행 중 chmod 555 sealed 후 원복). 저장을 누르면 'Permission denied (os error 13)' 알림이 뜨고 질문 창은 7초 넘게 남으며, 취소를 눌러야 편집기로 돌아갑니다. 변경은 보존되고 디스크는 그대로입니다. 원본 use-request-close-tab.tsx 150-158행은 setPendingClose(null) 을 먼저 부릅니다. native 는 editor.rs:1640-1642 가 오류 때 phase 를 Confirm 으로 되돌립니다.
