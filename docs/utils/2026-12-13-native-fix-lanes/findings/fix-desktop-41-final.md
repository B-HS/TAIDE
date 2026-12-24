# fix-desktop-41 final: 출시 직전 재확인에서 나온 결함

점검 실행 wf_4fbb2d04-3ff(2026-12-25, 제품 코드 `dbadfb2c`). 표의 정본은 findings/2026-12-25-release-verify.json, 요약은 docs/quality-assurance/2026-12-25-native-release-verify.md 입니다.

두 갈래입니다. 앞의 여섯은 저장하지 않은 내용과 키보드 초점, 뒤의 여덟은 편집기가 커서를 화면에 드러내는 계산입니다. 적힌 순서대로 고칩니다. `fix-desktop-40`(찾기 창의 누름과 초점)이 같은 시간에 다른 worktree 에서 돌고 있습니다.

- 본문에 `verify-git/shots/...` 처럼 줄여 적은 경로는 `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/` 아래입니다. `verify-*/` 폴더의 시나리오, 표본, 캡처는 읽기만 하고, 다시 누를 때는 이 lane 의 폴더에 복사합니다.
- 앱 검사 필터: `tab_focus`, `missing_draft`, `document_lifecycle`, `lifecycle_parity`, `tab_boundary`, `tab_menu`, `view_toggle_shortcut`, `editor_cursor`, `editor_keys`, `sticky_definition`, `find_tests`, `project_state`

### documents-1. 다시 켠 뒤, 저장하지 않은 뒤쪽 탭의 파일을 정의 미리보기로 먼저 보면 그 탭의 초안이 사라지고, 이어서 입력하면 초안 파일까지 덮어써짐

- 심각도: 데이터를 잃음(출시를 막음), 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/scenarios/oa.json
- 순서: 1) lib.ts와, lib.ts의 greet를 import하는 main.ts가 있는 TypeScript 프로젝트에서 lib.ts 맨 앞에 '// DRAFT '를 치고 저장하지 않은 채 main.ts로 옮긴 뒤 앱을 끝냄(oa.json). 2) 같은 데이터로 다시 켬(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/oa/run2.json). main.ts가 보이고 lib.ts 탭에는 저장 안 됨 점이 있음. 3) greet에서 ⌥F12(정의 미리보기)를 누르고 Escape로 닫음. 4) 60초 안에 lib.ts 탭을 누름. 5) 글자를 침. 두 번 재현함(ni, oa).
- 원본 동작: 초안이 복원 안내와 함께 보이고 저장 안 됨 점이 남음. 원본은 살아 있는 모델의 내용이 디스크와 같으면 이어받지 않고(/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/editor-pane/editor-draft-sync.ts:110) 초안을 복원함(같은 폴더 use-editor-file-persistence.ts의 applyMirrorRestore를 부르는 effect). 원본은 실행하지 않고 코드로 확인함. 대조: native에서 ⌥F12 대신 F12로 바로 가면 정상으로 복원됨(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/ob/shots/i2-def.png).
- native 결과: lib.ts 탭에 디스크 내용만 보이고 저장 안 됨 점과 복원 안내가 없음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/oa/shots/i4-lib.png, ni/shots/i4-lib.png). 이어서 'NEW '를 치자 초안 파일이 '// DRAFT export const greet…'에서 'export coNEW nst greet…'로 덮어써져 처음 초안을 완전히 잃음(oa/shots/i5-typed.png, oa/data/projects/*/buffers). 미리보기를 닫고 75초 뒤에 탭을 누르면 정상으로 복원됨(qa/shots/i4-lib.png).
- 원인(점검자): /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/src/peek-models.rs:43 admit이 초안을 보지 않고 디스크 내용으로 문서를 만들어 60초(12행 MODEL_TTL) 동안 둠. 그 사이 탭을 열면 native/taide-native-ui/src/document_admission.rs:134-142 commit_with_notice가 문서가 이미 있다고 보고 초안을 적용하지 않고, native/taide-native-app/src/domains/editor.rs:1563-1575 Reply::Opened가 dirty=false를 보내 점도 지움. ⌘를 누른 채 이름에 올릴 때의 미리보기(editor-locations.rs link_preview, Mode::Hover)도 같은 ReadPeekModels를 쓰므로 ⌘+클릭에서도 생길 수 있음(코드로만 봄).
- 고치는 방법(점검자 제안): 문서가 이미 있어도 고치지 않은 상태이고 초안이 있으면 초안을 적용함(native/taide-native-editor/src/store.rs:571 restore_file_draft_if_unchanged를 쓸 수 있어 보임). 또는 peek 문서를 만들 때 초안을 함께 읽어 처음부터 초안 내용으로 엶. 뒤쪽이면 미리보기에도 저장하지 않은 내용이 보임. documents-3과 원인이 같으므로 함께 고침.
- 재현 확인자의 근거: 새로 만든 표본(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/scenarios/verify-d1a.json, verify-d1b.json)으로 재현했습니다. 재시작 뒤 main.ts에서 ⌥F12, Escape, lib.ts 탭 순서로 누르면 디스크 내용만 보이고 저장 안 됨 점과 복원 안내가 없습니다(verify-documents/verify-d1/shots/i4-lib.png). 'NEW '를 치면 초안 파일이 'export coNEW nst greet…'로 덮어써져 '// DRAFT '가 사라집니다(i5-typed.png, data/projects/*/buffers 확인). 미리보기 없이 바로 누른 대조(verify-d1ctl)는 안내와 함께 정상 복원됩니다. 원본은 코드로만 확인했습니다. 미리보기 모델은 디스크 내용이므로 editor-draft-sync.ts:110이 이어받지 않고 use-editor-file-persistence.ts의 applyMirrorRestore가 초안을 복원합니다. native는 peek-models.rs의 admit이 초안 없이 문서를 만들고, store.rs admit_file_document는 새 문서에만 초안을 넣습니다. ⌘를 누른 채 올리는 미리보기(editor-locations.rs link_preview)도 같은 preload(Mode::Hover)를 거쳐 admit하므로 ⌘+클릭에서도 생길 가능성이 큽니다. 이 경로는 드라이버가 ⌘를 누른 채 움직이지 못해 코드로만 봤습니다. 앞선 점검 기록에는 없습니다.
- 메인 결정: 다시 켠 뒤 초안이 있는 파일은 어떤 길로 먼저 읽혔든(정의·참조 미리보기, ⌘를 누른 채 올리기, 다른 프로젝트) 그 탭을 처음 열 때 초안을 복원하고 안내를 보입니다. 이미 있는 문서가 고치지 않은 상태일 때만 초안을 넣습니다. 그 사이 디스크의 파일이 바뀌었으면 보통의 초안 복원과 같은 충돌 안내를 씁니다. 저장 안 됨 점을 지우는 자리(`Reply::Opened`)는 그 프로젝트의 초안이 없을 때만 지웁니다. 복원하지 못한 초안을 새 입력으로 덮어쓰는 길이 남지 않았는지 끝까지 확인합니다. 미리보기에 초안 내용을 보일 필요는 없습니다. 이 항목을 맨 먼저 고칩니다.

### documents-3. 겹치는 두 프로젝트(상위 폴더와 하위 폴더)에서 같은 파일을 열면, 다시 켠 뒤 다른 프로젝트에 있던 초안이 안내 없이 사라져 보임

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/scenarios/ng.json
- 순서: 1) 프로젝트 files에서 src/keep.ts에 '// N1 '을 치고 저장하지 않은 채 끝냄(ng.json). 2) 다시 켜면서 하위 폴더 files/src를 프로젝트로 열고 keep.ts를 엶(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/ng/run2.json). 3) 레일에서 files 프로젝트로 돌아감. 네 번 재현함(nd, ne, nf, ng).
- 원본 동작: files의 keep.ts 탭에 저장하지 않은 '// N1 …'이 복원 안내와 함께 보임. 근거는 documents-1과 같은 원본 코드이고, 원본은 초안을 프로젝트마다 따로 읽음(use-editor-file-persistence.ts의 fileMirrorsQueryOptions(projectId)). 원본은 실행하지 않음.
- native 결과: 디스크 내용만 보이고 저장 안 됨 점과 안내가 없음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/ng/shots/g2-A.png, nf/shots/n2-A.png). ⌘W를 누르면 묻지 않고 닫힘(ng/shots/g3-closed.png). 하위 프로젝트에서 고쳐 저장한 경우에도 충돌 안내가 없음(ne/shots/n4-A.png). 초안 파일은 디스크에 남아 있었음.
- 원인(점검자): documents-1과 같음. /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/document_admission.rs:134-142가 문서가 이미 있으면 그 프로젝트의 초안을 적용하지 않고, native/taide-native-app/src/domains/editor.rs:1563-1575가 모든 프로젝트의 같은 파일 탭에 dirty=false를 보냄.
- 고치는 방법(점검자 제안): documents-1과 함께 고침. 다른 프로젝트의 탭에 dirty=false를 보내기 전에 그 프로젝트의 초안이 있는지 봄.
- 재현 확인자의 근거: verify-d3a.json, verify-d3b.json으로 재현했습니다. 하위 폴더 프로젝트에서 keep.ts를 연 뒤 상위 프로젝트로 돌아가면 '// N1 '과 저장 안 됨 점, 안내가 없고(verify-documents/verify-d3/shots/g2-A.png) ⌘W가 묻지 않고 닫힙니다(g3-closed.png). 같은 실행에서 다시 열어도 디스크 내용입니다(g4-reopened.png). 초안 파일은 디스크에 남아 있어 그 자리에서 고치지 않으면 내용이 바로 지워지지는 않습니다. 원인은 documents-1과 같아(문서가 이미 있으면 초안을 적용하지 않음) 함께 고치면 됩니다. 다만 여는 경로가 달라 별도 항목으로 둡니다. 원본이 프로젝트별 초안을 복원한다는 점은 코드로만 봤습니다. 겹치는 두 프로젝트라는 드문 조건이라 minor가 맞습니다.
- 메인 결정: documents-1 과 함께 고칩니다. 초안은 프로젝트마다 따로이므로 각 프로젝트의 탭은 자기 초안을 복원합니다. 다른 프로젝트에서 같은 문서를 이미 고치고 있는 경우에는 그 내용을 덮지 않고, 이 프로젝트의 초안 파일도 안내 없이 지우거나 덮어쓰지 않습니다. 이 경우를 깔끔하게 보일 방법이 없으면 초안이 디스크에 남는 것까지만 지키고 unresolved 에 적습니다.

### documents-2. 저장하지 않은 탭을 닫기 질문의 '저장'이나 '저장 안 함'으로 닫으면 다음 탭의 편집기·터미널에 초점이 없어 입력이 사라짐

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/scenarios/w1.json
- 순서: 1) a.txt와 b.txt를 열고 b.txt에 글자를 침. 2) ⌘W → '저장 안 함'(또는 '저장'). 3) a.txt가 보이면 바로 글자를 침. 같은 결과: 키보드로 고름(w2.json), 다음 탭이 터미널(w3.json), 탭 메뉴의 '다른 탭 모두 닫기' → 저장(gd2.json), Untitled 닫기(fo.json). 고치지 않은 탭을 ⌘W로 닫으면 정상임(w1의 x5, w3의 z3).
- 원본 동작: 다음 탭이 초점을 받아 바로 입력됨. 원본은 질문을 먼저 닫고 탭을 닫으므로(/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/editor-area/use-request-close-tab.tsx handleSave·handleDiscard) 새 파일이 붙을 때 editor.focus()(src/features/editor/code-editor.tsx:371), 터미널이 붙을 때 term.focus()(src/features/terminal/terminal-view.tsx:331)가 불림.
- native 결과: 친 글자가 들어가지 않고 커서도 없음. 본문을 눌러야 입력됨. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-documents/w1/shots/x2.png(g 없음), x4.png(s 없음), w2/shots/y3.png(g·h 없음), w3/shots/z2.png('echo HI'가 실행되지 않음), gd2/shots/d3.png(Y 없음), fo/shots/o11.png(m 없음)
- 원인(점검자): 코드로 본 원인임. 질문이 닫히면 ui.is_enabled()는 바로 참이 되지만 닫힘 전환이 끝날 때까지 /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/ui-dialog.rs Record::hold가 모달 층을 쥠. 그 사이 native/taide-native-app/src/tab-focus.rs mount가 초점을 요청하고 받은 것으로 기록하지만 native/vendor/egui-input/src/context.rs:1468이 모달 아래 위젯의 초점을 놓게 함. 전환이 끝나면 ui-dialog.rs return_focus가 이미 닫힌 탭의 편집기 id로 초점을 돌려주고, mount는 다시 요청하지 않음.
- 고치는 방법(점검자 제안): TabFocus::mount가 is_enabled와 함께 그 층이 지금 입력을 받을 수 있는지(memory.allows_interaction(ui.layer_id()))를 보고, 막혀 있으면 전환이 끝난 뒤 요청함. return_focus는 돌려줄 위젯이 이번 프레임에 없으면 초점을 옮기지 않음. 검사는 전환을 켠 상태에서 닫기 질문 → 저장 안 함 → 글자 입력 순서로 봄.
- 재현 확인자의 근거: verify-d2.json으로 재현했습니다. '저장 안 함' 뒤에 친 g(verify-documents/verify-d2/shots/x2.png)와 '저장' 뒤에 친 s(x4.png)가 들어가지 않습니다. 본문을 누르면 입력되고(x3.png), 고치지 않은 탭의 ⌘W(x5-clean.png)와 '취소'(x6-cancel.png) 뒤에는 정상입니다. 다음 탭이 터미널인 경우(verify-d2t.json)도 'echo HI'가 들어가지 않고(z2.png), 고치지 않은 탭을 닫으면 'echo CLEAN'이 실행됩니다(z3.png). 원본 use-request-close-tab.tsx의 handleSave·handleDiscard는 질문을 먼저 닫고, code-editor.tsx가 새 파일에 editor.focus()를 부릅니다. Radix dialog의 onCloseAutoFocus는 preventDefault 뒤 없는 trigger에 초점을 주려 해서 초점을 빼앗지 않습니다(코드로만 확인). 원인 설명(ui-dialog.rs의 hold·return_focus)은 코드와 맞지만 계측하지는 않았습니다. fix-desktop-36 documents는 덮인 화면이 닫힌 뒤 초점을 준다고 적었으나 닫기 질문의 이 경우는 빠져 있고, 남은 것에도 없습니다.
- 메인 결정: workspace-1 과 같은 결함입니다(id 는 둘 다 적음). `TabFocus::mount` 는 자기 층이 입력을 받을 수 있을 때까지 요청을 미루고, 대화상자의 초점 돌려주기는 돌려줄 위젯이 이번 프레임에 없으면 아무것도 하지 않습니다. 대화상자의 닫힘 전환은 그대로 둡니다. "경로로 열기"로 프로젝트를 연 경우와, 다음 버전으로 넘겨 둔 search-2(명령 팔레트로 명령을 실행한 뒤 초점이 돌아오지 않음)가 같은 원인이면 함께 고치고, 원인이 다르면 search-2 는 두고 그렇게 적습니다.

### workspace-1. 저장하지 않은 탭을 닫기 질문으로 닫으면 다음 탭의 편집기·터미널이 키보드 초점을 받지 못해 이어서 친 글자가 사라짐

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-workspace/scenarios/n2-discard.json
- 순서: 1. a1.txt 와 a2.txt 를 열고 a2.txt 에 글자를 칩니다. 2. ⌘W(또는 탭의 X)를 누르고 '저장 안 함'이나 '저장'을 고릅니다. 3. a1.txt 가 보이면 본문을 누르지 않고 바로 글자를 칩니다. 다른 시나리오(같은 폴더): 키보드로 고름 n3-kbd.json, X 로 닫음 n4-x.json, 저장을 고름 n7-save.json, 다음 탭이 터미널 n8-term.json, 다른 탭 모두 닫기 p3-closeall.json, 2.5초 기다린 뒤 입력 n9-nav.json.
- 원본 동작: a1.txt 에 바로 입력돼야 합니다. 원본은 질문을 먼저 닫고(old-taide/src/widgets/editor-area/use-request-close-tab.tsx:150~164 의 setPendingClose(null)) 탭을 닫으며, 초점 칸의 편집기에 보이는 파일이 바뀌면 editor.focus() 를 부릅니다(old-taide/src/features/editor/code-editor.tsx:371). native 도 ⌘W 뒤 새 탭에 초점을 주기로 정했습니다(docs/quality-assurance/2026-12-23-native-lane-fix-desktop-36-documents.md 3.1절). 원본은 코드로만 확인했습니다.
- native 결과: 일곱 시나리오 모두 a1.txt 나 터미널이 보이지만 친 글자가 들어가지 않습니다(shots/n2.png, n3.png, n4.png, n7.png, n8.png, n9.png, p3.png). 터미널의 커서는 초점이 없는 빈 네모입니다. 화살표 키를 누른 뒤 쳐도 들어가지 않고, 본문을 한 번 눌러야 입력됩니다(cc1.png). 질문이 뜨지 않는 깨끗한 탭을 닫으면 바로 입력됩니다(n1.png, n6.png). 같은 증상이 '경로로 열기'로 파일 탭이 활성인 프로젝트를 열 때도 나옵니다(o5.png, p1.png, cc2.png). 같은 프로젝트를 최근 항목 메뉴로 열면 정상입니다(o6.png). 이 경로의 원본 동작은 코드로도 확정하지 못했습니다.
- 원인(점검자): 코드로 판단했고 값을 직접 찍어 보지는 않았습니다. 대화상자가 닫히는 전환 동안 native/taide-native-ui/src/ui-dialog.rs:366~371 의 hold 가 대화상자 층을 egui 의 최상위 모달 층으로 유지합니다. 탭 닫기는 전환보다 먼저 끝나고, native/taide-native-app/src/tab-focus.rs:48 의 mount 는 ui.is_enabled() 만 보고 새 편집기에 초점을 한 번 요청한 뒤 끝난 것으로 기록합니다. 모달 층 아래의 위젯은 초점 대상으로 등록되지 않으므로(native/vendor/egui-input/src/memory/mod.rs:1048~1050) 같은 파일 645~650행이 그 초점을 바로 지웁니다. 전환이 끝나면 return_focus(ui-dialog.rs:334~347)가 이미 닫힌 탭의 id 로 초점을 돌려주고, 새 탭은 다시 요청하지 않습니다. application-tab-focus-tests.rs 에는 깨끗한 탭 닫기와 팔레트만 있고 닫기 질문을 거치는 검사가 없습니다.
- 고치는 방법(점검자 제안): TabFocus::mount 가 최상위 모달 층이 자기 층을 막고 있으면(ui.memory 의 allows_interaction(ui.layer_id()) 이 거짓이면) 초점을 받지 않은 것으로 두고 전환이 끝난 뒤 다시 요청하게 합니다. 대화상자가 돌려줄 대상이 이미 사라졌으면 return_focus 가 새 탭의 초점을 덮지 않아야 합니다. 실제 App 검사에 닫기 질문의 저장 안 함·저장, 다음 탭이 편집기·터미널인 경우, 경로로 열기를 더하고, 전환이 끝날 때까지 여러 프레임을 돌린 뒤 글자가 들어가는지 봅니다.
- 재현 확인자의 근거: 새 시나리오를 만들어 다시 돌렸고 재현됐습니다(scenarios/verify-*.json, shots/verify-*.png, 폴더는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-workspace).

[재현] '저장 안 함', '저장', 키보드 선택(Tab, Enter), 탭 X, 8초 대기 뒤 화살표를 누르고 입력, '다른 탭 모두 닫기' 모두 a1.txt 는 보이지만 친 QQ 가 들어가지 않았습니다. verify-discard 에서는 본문을 한 번 누른 뒤 친 ZZ 는 들어갔습니다. 다음 탭이 터미널이면 echo QQ 가 사라지고 커서가 빈 네모였으며, 눌러 준 뒤 echo ZZ 는 실행됐습니다. 대조군인 깨끗한 탭 ⌘W 는 QQfirst 로 바로 입력됐고, Escape 취소도 a2 에 바로 입력됐습니다. '경로로 열기'로 파일 탭이 활성인 열린 프로젝트를 여는 경우도 재현됐습니다(verify-pathopen-1typed/2clicked). 이 경로의 원본 동작은 확인하지 않았습니다.

[원본 근거, 코드로만 확인] old-taide/src/widgets/editor-area/use-request-close-tab.tsx:150~151, 163~164 는 setPendingClose(null) 뒤에 탭을 닫습니다. features/editor/code-editor.tsx:371 은 경로가 바뀌면 editor.focus(), features/terminal/terminal-view.tsx:331 은 term.focus() 를 부릅니다. Radix DialogContentModal(node_modules/@radix-ui/react-dialog/dist/index.mjs)은 trapFocus 가 context.open 이고, 닫힐 때 preventDefault 뒤 trigger 에만 초점을 줍니다. 이 대화상자는 trigger 가 없어 새 편집기의 초점을 빼앗지 않습니다.

[원인, 코드 판단이며 값은 찍지 않음] native/taide-native-ui/src/ui-dialog.rs:366~371 의 hold 가 퇴장 전환 동안 모달 층을 유지합니다. native/taide-native-app/src/tab-focus.rs:48 은 ui.is_enabled() 만 보고, domains/editor.rs:8210 부근이 holder 를 기록해 다시 요청하지 않습니다. 원 보고의 줄 번호 하나는 바로잡아야 합니다. 모달 아래 위젯의 초점을 지우는 곳은 memory/mod.rs:645~650 이 아니라 native/vendor/egui-input/src/context.rs:1450~1470 의 create_widget 이 부르는 surrender_focus 로 보입니다. 결론과 수정 방향은 그대로입니다.

[중복 여부] fix-desktop-36 documents 의 seen-2(팔레트·대화상자에 덮인 동안 초점 요청 소실)는 fixed 로 적혔지만 닫기 질문 경로는 남아 있습니다. '남은 것'이나 '원본과 다르게 둔 점'에는 없고, application-tab-focus-tests.rs 에 닫기 질문을 거치는 검사도 없습니다. 본문을 누르면 회복되고 데이터 손상은 보이지 않아 noticeable 이 적절합니다.
- 메인 결정: documents-2 와 함께 고칩니다.

### language-7. 문제 패널을 ⇧⌘M이나 ⌘J로 열거나 닫으면 편집기·터미널·찾기 입력칸이 키보드 초점을 잃어, 다시 누르기 전까지 친 글자와 단축키가 사라짐

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/scenarios/foc1.json
- 순서: 1) auto.ts를 열고 2행을 눌러 a를 입력 2) ⇧⌘M으로 문제 패널을 열고 b를 입력 3) ⇧⌘M으로 닫고 c를 입력. 같은 파일에서 ⌘B로 사이드바를 여닫고 치는 글자는 정상으로 들어감. 터미널은 foc4.json과 foc5.json(⌘J), 찾기 창은 foc2.json, F8은 f8a.json, ⌃G는 f8b.json(모두 같은 폴더)
- 원본 동작: 패널을 여닫아도 치던 곳에서 계속 입력됩니다. 두 단축키는 native에서 새로 넣은 것이라(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md:37-38) 원본에 똑같은 조작은 없습니다. 원본의 패널은 옆 칸을 더하기만 하고 편집기 칸을 다시 만들지 않으며(old-taide/src/widgets/editor-area/editor-area.tsx:515-534), 여닫는 함수도 초점을 옮기지 않습니다(old-taide/src/widgets/app-shell/app-shell.tsx:81-84). 패널로 초점을 옮기는 설계라면 패널이 초점을 받고 닫을 때 돌아와야 하는데, 지금은 어느 쪽도 아닙니다.
- native 결과: b와 c가 모두 사라지고 커서도 보이지 않습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/shots/foc1-b.png, foc1-c.json). 터미널에서는 'echo aa' 뒤에 친 bb, Enter, 'echo cc'가 들어가지 않습니다(shots/foc4-1.png, foc4-2.png. foc5에서 ⌘J로도 같음). 찾기 입력칸에 초점이 있던 경우 글자도 Escape도 듣지 않습니다(shots/foc2-6find.png, foc2-7.png). F8도 듣지 않습니다(shots/f8a-4panel.png, f8a-7.png). 편집기 5회, 터미널 2회 재현했습니다.
- 원인(점검자): native/taide-native-ui/src/shell.rs:1995-2000. 문제 패널이 열려 있을 때만 칸 전체를 id_salt(("problems-editor", slot))를 가진 새 자식 Ui 안에 그립니다. 편집기(native/taide-native-ui/src/editor_surface.rs:2110)와 터미널(native/taide-native-app/src/terminal_surface.rs:3081)의 id는 ui.make_persistent_id로 부모 id에서 나오므로 패널을 여닫을 때마다 id가 바뀌고, egui의 초점은 없어진 옛 id에 남습니다. native/taide-native-app/src/tab-focus.rs:45-50의 mount는 그 탭이 이미 초점을 가진 것으로 기록돼 있어(is_held) 다시 주지 않습니다. 코드 대조로 확인했고 고쳐서 돌려 보지는 않았습니다.
- 고치는 방법(점검자 제안): 패널이 닫혀 있을 때도 같은 id_salt의 자식 Ui 안에 칸을 그려 id가 바뀌지 않게 합니다. 검사는 실제 App에서 본문, 터미널, 찾기 입력칸에 각각 초점을 두고 ⇧⌘M과 ⌘J를 두 번 누르는 사이마다 글자가 들어가는지 봅니다.
- 재현 확인자의 근거: 새 시나리오 verify-foc1, verify-foc4, verify-foc2 로 재현했습니다. 본문: 'a' 입력 뒤 ⌘B 로 두 번 여닫으면 'e', 'f' 가 들어가지만, ⇧⌘M 으로 연 뒤의 'b' 와 닫은 뒤의 'c' 는 사라집니다. 다시 누르면 'd' 가 들어갑니다. 패널을 연 채 본문을 눌러 'g' 를 넣고 닫은 뒤의 'h' 도 사라지므로 열 때와 닫을 때 모두 해당합니다. 터미널: ⇧⌘M 뒤 'bb' 와 Enter 가 사라지고, 다시 눌러 'cc' 를 친 뒤 ⌘J 를 누르면 'dd' 가 사라집니다. 찾기 입력칸: 'item4' 뒤 ⇧⌘M 을 누르면 '5' 와 Escape 두 번이 모두 듣지 않고 찾기 창이 남습니다. F8 과 ⌃G 는 다시 돌리지 않았습니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/shots/verify-foc1-b.png, verify-foc4-2.png, verify-foc4-4.png, verify-foc2-esc2.png 입니다. 코드: native/taide-native-ui/src/shell.rs:1994-2000 은 패널이 열려 있을 때만 id_salt 를 가진 자식 Ui 를 만들고, editor_surface.rs 의 편집기 id 와 terminal_surface.rs:3081 의 터미널 id 는 ui.make_persistent_id 라 여닫을 때 바뀝니다. 원본 editor-area.tsx:515-534 는 편집기 칸을 그대로 두고 분리선과 패널만 더하며, app-shell.tsx:81-84 는 열림 상태만 바꿉니다. 앞선 기록의 terminal-4, settings-4 는 탭 전환 때의 초점이라 계기와 원인이 다릅니다. 진행 중인 lane/fix-desktop-40 의 변경도 이 문제를 다루지 않습니다.
- 메인 결정: 문제 패널을 여닫아도 본문, 터미널, 찾기 입력의 초점과 스크롤 자리가 그대로입니다. 패널로 초점을 옮기지 않습니다. 칸을 그리는 Ui 의 id 가 패널의 열림 여부로 바뀌지 않게 합니다. 같은 식으로 조건에 따라 부모 id 가 바뀌는 자리(사이드바, 나란히 놓은 화면, 칸 나누기)가 더 있는지 찾아봅니다.

### language-8. 참조 미리보기 목록의 빈 곳을 누르면 초점이 뒤의 본문으로 넘어가, 이어서 친 글자와 Enter가 원본 파일을 고침

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/scenarios/pk1.json
- 순서: 1) user.ts의 6행 UserStore에서 ⇧F12 2) 오른쪽 참조 목록의 마지막 행 아래 빈 곳을 누름 3) zz를 입력하거나 Enter 또는 아래 화살표를 누름(Enter는 tsC.json, 화살표는 pk2.json)
- 원본 동작: 목록이 초점을 받고 본문은 바뀌지 않습니다. monaco-editor/esm/vs/base/browser/ui/list/listWidget.js:585-592(onMouseDown이 목록 전체에서 list.domFocus를 부름), 603-619(빈 곳이면 선택만 지움)
- native 결과: 본문이 'export class UszzerStore {'로 바뀌고 저장 안 됨 점이 생깁니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/shots/pk1-typed.png). Enter를 누르면 고른 참조가 열리지 않고 클래스 이름 가운데에 줄바꿈이 들어갑니다(shots/tsC-refopen.png). 아래 화살표는 목록이 아니라 본문의 커서를 옮깁니다(shots/pk2-emptydown.png). 세 시나리오에서 재현했습니다. 행을 누른 뒤에는 정상입니다(shots/pk2-row.png).
- 원인(점검자): native/taide-native-ui/src/editor-locations.rs:992에서 목록 바탕을 Sense::focusable_noninteractive()로 등록해 누름을 받지 않습니다. 그래서 밑에 깔린 본문의 response가 눌린 것으로 처리되고, native/taide-native-ui/src/editor_surface.rs의 is_body_press(2160행 부근)가 본문에 초점을 줍니다. 이미 아는 r40-find-click-through와 비슷하지만 자리와 코드가 다릅니다.
- 고치는 방법(점검자 제안): 목록 바탕이 누름을 받게 하고(Sense::click), 누르면 TREE_EVENT_FILTER로 목록에 초점을 줍니다. r40-find-click-through를 고칠 때 미리보기 창 전체가 뒤의 본문으로 누름을 넘기지 않는지 함께 봅니다. 검사는 빈 곳을 누르고 글자를 쳤을 때 본문이 그대로이고 초점이 목록에 있는지 봅니다.
- 재현 확인자의 근거: 새 시나리오 verify-pk1, verify-pk2 로 재현했습니다. ⇧F12 직후 누르지 않고 친 글자와, 목록 행을 누른 뒤 친 글자는 본문을 바꾸지 않습니다. 행 아래 빈 곳(1110,500 또는 1110,540)을 누른 뒤에는 'qq' 와 Enter 가 본문을 'export class Usqq' / 'erStore {' 로 나누고 저장 안 됨 점이 생깁니다. 아래 화살표 두 번은 본문 커서를 6행에서 8행으로 옮기고, 이어 친 'cc' 가 8행에 들어갑니다. Escape 로는 미리보기가 닫히지만 바뀐 내용은 남습니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-language/shots/verify-pk1-enter.png, verify-pk2-typed.png 입니다. 코드: native/taide-native-ui/src/editor-locations.rs:992 는 목록 바탕을 Sense::focusable_noninteractive() 로만 등록해, 밑의 본문이 is_body_press(editor_surface.rs:2161 부근)로 초점을 가져갑니다. 원본 monaco listWidget.js:585-592 의 onMouseDown 은 list.domFocus() 를 부릅니다(isMonacoEditor 검사는 201-215행에서 monaco-list 에서 멈춰 걸리지 않습니다). fix-desktop-40-final.md 는 미리보기 빈 곳을 'Escape 로 닫힘' 기준으로만 정상이라 적었고, r40-find-click-through 는 찾기 창 대상입니다. 진행 중인 lane/fix-desktop-40 의 변경은 overlay_widgets(찾기 창, 메시지)만 덮고 참조 목록은 포함하지 않습니다. 저장 전이고 실행 취소가 되며 빈 곳을 눌러야 해 minor 를 유지합니다.
- 메인 결정: 미리보기 목록의 빈 곳을 누르면 목록이 초점을 받고, 본문은 누름과 이어 친 글자를 받지 않습니다. 미리보기 창의 다른 빈 자리(제목 줄, 미리보기 편집기와 목록 사이)도 같은지 봅니다. `fix-desktop-40` 이 같은 시간에 찾기 창 위의 누름을 고치고 있습니다(`editor_surface.rs` 의 `overlay_widgets`, `editor-find-widget.rs`). 그 자리는 고치지 않습니다.

### editorKeys-16. ↑로 화면 위쪽을 넘어가면 커서 줄이 고정 줄(sticky scroll) 뒤에 숨어 보이지 않음

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n30.json
- 순서: nested.ts(클래스 안 긴 메서드)에서 ⌃G 80 → ↑ 21번 → 글자 X 입력. 기본 설정(고정 줄 켬). n29.json은 ⇧⌘↓ 뒤 ←, 화면 밖 커서에서 ⌘/를 누른 경우
- 원본 동작: 커서가 고정 줄에 가리지 않음. node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:571-594가 커서를 드러낼 때 고정 줄 최대 개수(기본 5, common/config/editorOptions.js:1382)만큼 위아래에 여유를 둠. 원본은 old-taide/src/features/editor/code-editor.tsx:279에서 enabled만 넘기므로 5줄
- native 결과: 상태 표시줄은 59행인데 화면의 첫 본문 줄은 61행이고 커서가 보이지 않음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n30/shots/c-up21.png). 이 상태에서 친 X도 보이지 않고 제안 목록만 고정 줄 위에 뜸(r/n30/shots/d-typed.png). 다른 파일에서도 36행의 커서가 34행 고정 줄에 가려짐(r/n29/shots/e-left.png, h-comment-offscreen.png). 아래쪽도 여유가 없어 커서가 마지막 줄에 붙음(r/n30/shots/g-down23.png)
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3179-3187이 줄의 위가 scroll.y보다 작을 때만 scroll.y = top으로 맞추고 고정 줄의 높이나 여유 줄을 더하지 않음. 3168-3178의 가운데 맞춤(찾기 등)도 고정 줄에 가린 줄을 화면 안으로 봄(이쪽은 코드로만 확인)
- 고치는 방법(점검자 제안): 고정 줄이 켜져 있으면 최대 고정 줄 수(화면의 절반까지)만큼 위아래 여유를 두고 드러냄. 마우스로 옮긴 경우는 원본처럼 여유를 두지 않음. 가운데 맞춤의 화면 안 판정에도 같은 여유를 씀
- 재현 확인자의 근거: verify-16: nested.ts 에서 ⌃G 100 뒤 ↑ 30번을 누르면 상태 표시줄은 70행인데 고정 줄(1, 3행) 아래 첫 본문이 72행이라 커서가 보이지 않습니다. 이 상태에서 친 글자도 보이지 않고 제안 목록이 고정 줄 위에 뜹니다. 대조군 verify-16ctl(고정 줄 끔)에서는 70행이 맨 위에 커서와 함께 보입니다. 아래로 30번 누르면 커서가 마지막 줄에 여유 없이 붙습니다. 원본 viewLines.js:571-594(여유 줄 = max(cursorSurroundingLines, 고정 줄 최대 5)), editorOptions.js:1382, code-editor.tsx:279 를 확인했습니다. native editor_surface.rs:3179-3187 은 top < scroll.y 일 때 top 에 맞출 뿐입니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-16/shots 입니다.
- 메인 결정: settings-8 과 함께, 원본 `viewLines.js` 의 `_computeScrollTopToRevealRange`(위아래 여유, 고정 줄 최대 5줄, 마지막 한 줄 더함, `minimalReveal`, 마우스, 가운데 맞춤의 화면 안 판정)를 그대로 옮깁니다. 두 항목의 설명이 다르면 원본 코드를 따릅니다. 드러내기 계산은 `editor-geometry.rs` 한 곳에 모으고, `editor_surface.rs` 의 여러 자리가 그것을 부르게 합니다. 가로 막대가 없는 파일에서도 여유는 원본과 같습니다. 참조 미리보기와 diff 도 같은 편집기를 쓰므로 어색해지지 않는지 봅니다.

### settings-8. 긴 줄이 있는 파일에서 커서가 편집기 맨 아래 줄에 있으면 가로 스크롤 막대가 입력 중인 줄을 덮음

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-settings/scenarios/h2.json
- 순서: 1) 화면 폭보다 긴 줄이 있고 한 화면보다 긴 파일(표본 src/settings-test.ts, 11행이 가장 김)을 엽니다. 2) 본문을 누르고 포인터를 편집기 위에 둔 채 ⌘End를 누릅니다. 3) Enter를 누르고 'const abc = 1'을 입력합니다. 설정 영역 밖(편집기)에서 나온 결함이라 다른 점검과 겹칠 수 있습니다.
- 원본 동작: 원본(Monaco)은 커서를 드러낼 때 아래쪽에 여유 줄을 둡니다. node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:572-595에서 스티키 스크롤이 켜져 있으면 위아래에 최대 5줄 기준의 여유를 주고, 588-591에서 마지막 줄이 스크롤 막대에 가릴 때를 위해 한 줄을 더합니다. 입력과 커서 이동은 모두 minimalReveal=false로 부릅니다(common/cursor/cursor.js:428, common/viewModel/viewModelImpl.js:984). 원본의 스티키 스크롤 기본값은 켜짐입니다(old-taide/src/shared/lib/code-editor-settings.ts:58, 줄 수 기본 5). 따라서 커서 줄은 맨 아래에서 다섯 줄쯤 위에 놓이고 막대에 가리지 않습니다. 원본 앱을 띄워 보지는 않았고 코드 기준입니다.
- native 결과: 커서 줄이 보이는 영역의 맨 아래에 붙고, 가로 스크롤 막대가 그 줄의 아래 절반 이상을 덮어 방금 친 글자를 읽을 수 없습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-settings/shots/h2-end.png, h2-type.png, h1-type.png, h3-long.png). 스니펫을 넣고 Enter로 줄을 바꿀 때도 같습니다(shots/s3-sug.png, s3-ins.png, s3-done.png). 포인터가 편집기를 벗어나 막대가 사라지면 글자가 보입니다(shots/h1-leave.png). 긴 줄이 없는 파일에서는 막대가 없어 가리지 않지만 커서 줄이 맨 아래에 붙는 것은 같습니다(shots/h3-short.png). 네 번 실행해 모두 같았습니다.
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3184-3187. 커서를 드러낼 때 줄의 아래 끝을 rect.height()와만 비교해 딱 맞게 스크롤합니다. 가로 스크롤 막대의 높이도, 원본의 여유 줄(paddingTop·paddingBottom)도 넣지 않습니다. 위쪽(같은 자리의 'if top < state.scroll.y')도 여유가 없습니다.
- 고치는 방법(점검자 제안): 키보드 이동과 입력으로 커서를 드러낼 때 원본의 계산을 옮깁니다. 스티키 스크롤이 켜져 있으면 context=min(보이는 줄 수/2, 5)로 위 context줄, 아래 (context-1)줄을 두고, 거기에 아래 한 줄을 더합니다. 마우스로 누른 경우는 원본처럼 위 한 줄과 아래 한 줄만 둡니다. 원본이 minimalReveal=true로 부르는 명령은 여유를 두지 않습니다. 검사는 긴 줄이 있는 문서에서 맨 아래 줄에 입력한 뒤 커서 줄의 아래 끝이 가로 막대의 위 끝보다 위인지 봅니다.
- 재현 확인자의 근거: 직접 만든 시나리오 두 개로 재현했습니다. (1) /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-settings/scenarios/verify-s8a.json (1200x700): ⌘End, Enter, 'const abc = 1' 입력 뒤 198행이 가로 스크롤 막대에 거의 다 가려 읽을 수 없었고, 2.5초를 기다려도 같았으며 포인터를 편집기 밖으로 빼면 보였습니다(shots/verify-s8a-type.png, verify-s8a-wait.png, verify-s8a-leave.png). (2) verify-s8b.json (1400x900, 배율 2): 문서 중간에서 ArrowDown 40번을 눌러도 커서 줄 41행이 맨 아래에 붙어 아래 절반 이상이 막대에 덮였고, 친 글자도 가려졌습니다(shots/verify-s8b-down.png, verify-s8b-type.png). 창 크기나 문서 끝에 한정된 현상이 아닙니다. 원본 근거도 직접 열어 확인했습니다: viewLines.js 572-594행은 minimalReveal이 아니면 아래에 (context-1)줄과 한 줄을 더하고, editorOptions.js 1382행의 sticky maxLineCount는 5, old-taide/src/shared/lib/code-editor-settings.ts:58의 stickyScroll 기본값은 true이며, cursor.js 428행의 편집 뒤 reveal은 minimalReveal=false입니다. 따라서 원본은 커서 아래에 5줄쯤 남깁니다(원본 앱은 띄우지 않았고 코드 기준). native editor_surface.rs 3184-3188행은 row_bottom을 rect.height()에 딱 맞추기만 합니다. 앞선 QA, bug, acknowledge 문서와 function-audit.json을 검색했으나 같은 기록은 찾지 못했습니다.
- 메인 결정: editorKeys-16 과 함께 고칩니다. 커서 줄이 가로 스크롤 막대에 가리지 않습니다.

### editorKeys-17. 커서가 이미 파일 처음이나 끝에 있으면 스크롤한 뒤 ⌘↑·⌘↓·화살표를 눌러도 화면이 돌아오지 않음

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n4.json
- 순서: 긴 파일을 열고(커서 1행 1열) 휠로 아래로 내려 본 뒤 ⌘↑. 같은 자리에서 ↑, ←, ⌘←, Home, PageUp도 누름. ⌘↓로 끝까지 간 뒤 휠로 올리고 다시 ⌘↓, →. 다른 표본은 n27.json
- 원본 동작: 커서가 움직이지 않아도 커서 자리로 스크롤함. node_modules/monaco-editor/esm/vs/editor/browser/coreCommands.js:434-503(이동), 759-800(Home), 944-985(처음·끝)이 모두 끝에 revealAllCursors를 부름
- native 결과: ⌘↑와 나머지 키 모두 151~188행 그대로(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n4/shots/c-cmdup.png). 끝에서 다시 누른 ⌘↓도 1463~1500행 그대로(r/n4/shots/j-cmddown2.png). n27에서도 같음(r/n27/shots/b-cmdup.png, d-cmddown-again.png). 파일을 열고 훑어본 뒤 ⌘↑로 맨 위에 가려는 흔한 조작이 안 됨
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3135-3139의 moved가 문서 revision이나 선택이 바뀐 때만 참이라, 이동 키가 같은 자리를 돌려주면 드러내기가 실행되지 않음
- 고치는 방법(점검자 제안): 커서 이동·선택 키를 처리한 프레임은 선택이 같아도 주 커서를 드러내도록 표시함(⌘PageUp/Down 같은 스크롤 전용 키는 제외)
- 재현 확인자의 근거: verify-17: 커서 1행 1열에서 휠로 151~188행을 본 뒤 ⌘↑, ↑, ←, ⌘←, Home, PageUp 을 눌러도 151~188행 그대로입니다. 대조로 ↓ 는 커서가 움직여 2~39행으로 돌아옵니다. 끝(591행)에서 휠로 405~441행을 본 뒤 ⌘↓, →, End 도 화면이 그대로입니다. 원본 coreCommands.js 의 cursorMove 계열, Home, Top/Bottom 명령은 위치가 같아도 revealAllCursors 를 부릅니다. native editor_surface.rs:3135-3139 의 moved 는 글이나 선택이 바뀔 때만 참입니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-17/shots 입니다.
- 메인 결정: 커서 이동과 선택 키는 커서 자리가 그대로여도 커서를 드러냅니다. 스크롤만 하는 키(⌃PageUp·PageDown 등, 원본의 `Scroll*` 명령)는 제외합니다.

### editorKeys-18. 긴 줄에서 왼쪽에 있는 찾기 일치로 가면 일치한 글자가 화면 왼쪽 밖에 놓임

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n7.json
- 순서: 한 줄에 targetword가 세 번 있는 긴 줄(줄바꿈 끔)에서 ⌘F targetword → Enter 두 번 → ⇧Enter 두 번. 또는 마지막 일치에서 Enter로 처음으로 돌아감. 두 번째 표본은 n45.json(한글 줄)
- 원본 동작: 일치 범위 전체가 보이고 왼쪽 30px, 오른쪽 15px 여유가 있음. node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:636-684(범위의 시작과 끝을 모두 넣음), 72, common/config/editorOptions.js:3341. 찾기는 contrib/find/browser/findModel.js:212의 revealRangeInCenterIfOutsideViewport
- native 결과: "1 of 3"인데 화면은 일치의 끝에서 시작해 현재 일치가 하나도 보이지 않음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n7/shots/e-prev2.png, f-wrap.png). n45도 "1 of 2"의 일치가 보이지 않음(r/n45/shots/c-wrap-to-1.png)
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3142-3144가 드러낼 범위의 끝(reveal.bytes.end)만 쓰고, 3432-3436이 그 한 점을 editor-geometry.rs:671의 scroll_x_revealing에 넘김. request_selection_reveal을 쓰는 다른 이동도 같을 것으로 보임(실행하지 않음)
- 고치는 방법(점검자 제안): 요청 범위가 한 줄이면 시작과 끝을 모두 넘겨 범위 전체가 들어오게 하고 editorKeys-19의 여유를 함께 둠
- 재현 확인자의 근거: verify-18: 298열 길이 줄에 zebra 를 세 번 두고 ⌘F 뒤 끝까지 갔다가 ⇧Enter 두 번, 또는 Enter 로 처음에 돌아오면 '1 of 3', 2행 6열인데 화면이 일치의 끝에서 시작해 현재 일치가 하나도 보이지 않습니다. 원본은 findModel.js:212 가 범위를 드러내고 viewLines.js:636-684 가 시작과 끝을 모두 넣고 왼쪽 30px 여유를 둡니다. native 는 editor-find.rs:860 이 범위를 요청하지만 editor_surface.rs:3142-3144, 3432-3436 이 끝 한 점만 씁니다. fix-desktop-37 의 m37-reveal-width 는 오른쪽으로 가는 경우만 다뤄 중복이 아닙니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-18/shots/e-back1.png, g-wrap1.png 입니다.
- 메인 결정: 드러낼 범위가 한 줄이면 시작과 끝을 모두 넣습니다(원본 `_computeScrollLeftToReveal`).

### editorKeys-19. 긴 줄을 보다가 줄 앞으로 돌아오면 화면이 몇 글자 밀린 채 남아 모든 줄의 앞부분이 잘림

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n33.json
- 순서: 들여쓴 긴 줄에서 ⌘→로 끝까지 간 뒤 Home으로 5열로 돌아옴. 이어서 ⌘↓로 다른 줄(2열)로 감. n6.json은 가로 휠 뒤 Home, →
- 원본 동작: 커서 왼쪽 30px까지 드러내므로 4칸 들여쓰기에서는 화면이 사실상 처음으로 돌아옴. node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:72, 671-678
- native 결과: Home 뒤 "export function"이 "rt function"으로 보이고 들여쓰기가 모두 잘림(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n33/shots/d-home.png, r/n6/shots/f-home.png). ⌘↓ 뒤에는 "xport function"이 되고 마지막 줄의 닫는 괄호도 보이지 않음(r/n33/shots/e-bottom.png). 줄 끝에서도 커서가 오른쪽 가장자리에 붙음(r/n6/shots/b-eol.png)
- 원인(점검자): native/taide-native-ui/src/editor-geometry.rs:671-682의 scroll_x_revealing이 커서의 왼쪽·오른쪽 좌표에 딱 맞춰 스크롤하고 여유를 두지 않음
- 고치는 방법(점검자 제안): 왼쪽 30px, 오른쪽 15px 여유를 더하고 0 아래로는 자름. 마우스로 옮긴 경우는 원본처럼 여유 없음
- 재현 확인자의 근거: verify-19: 4칸 들여쓴 긴 줄에서 ⌘→ 뒤 Home(5열)을 누르면 모든 줄이 약 31px 밀린 채 남아 'section 001' 이 'ion 001' 로 보입니다(글자 x 315, 정상 346). ⌘← 도 같고 Home 을 한 번 더 눌러 1열이 돼야 돌아옵니다. 원본 viewLines.js:671-678 은 왼쪽 30px, 오른쪽 15px 여유를 두므로 scrollLeft 가 약 1px 이 됩니다. native editor-geometry.rs:671-682 의 scroll_x_revealing 은 여유가 없습니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-19/shots/b-home.png, d-cmdleft.png 입니다.
- 메인 결정: 왼쪽 30px, 오른쪽 15px 여유를 둡니다. 마우스로 옮긴 경우는 원본처럼 여유를 두지 않습니다.

### editorKeys-21. 여러 화면에 걸쳐 커서를 둔 뒤 글자를 치면 보던 자리에서 첫 커서 자리로 화면이 튐

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n48.json
- 순서: 5, 120, 240행에 needle이 있는 파일의 5행에서 ⌘D 세 번(화면은 240행) → X 입력. n47.json은 ⌥⌘↓ 45번 뒤 입력
- 원본 동작: 커서들이 한 화면에 들어가지 않으면 스크롤하지 않음. node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:596-603, common/cursor/cursor.js:409-430(revealAll)
- native 결과: 240행을 보던 화면이 5행으로 튐(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n48/shots/a-d3.png 다음 b-typed.png). ⌥⌘↓ 45번 뒤에도 9~46행에서 1~38행으로 돌아감(r/n47/shots/b-typed.png). 편집 결과는 맞음
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3135-3148이 커서가 여럿이어도 주 커서의 줄만 드러냄
- 고치는 방법(점검자 제안): 커서가 여럿이면 모든 선택의 첫 줄과 마지막 줄을 한 상자로 보고, 화면보다 크면 스크롤하지 않음
- 재현 확인자의 근거: verify-21: 5, 150, 290행의 needle 을 ⌘D 로 잡으면 화면이 272~309행이고, X 를 치면 5~42행으로 튑니다. ⌥⌘↓ 45번(화면 209~245행) 뒤 입력해도 200~237행으로 돌아갑니다. 원본 cursor.js:103-114 는 커서가 여럿이면 선택 전체를 넘기고 viewLines.js:596-603 은 화면에 다 들어가지 않으면 스크롤하지 않습니다. native editor_surface.rs:3140-3187 은 주 커서 한 줄만 드러냅니다. 커서가 한 화면보다 넓게 퍼진 때만 생기고 편집 결과는 맞으며 화면 위치만 바뀌므로 noticeable 에서 minor 로 낮춥니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-21/shots 입니다.
- 메인 결정: 원본처럼 모든 선택을 한 상자로 보고, 화면보다 크면 스크롤하지 않습니다. editorKeys-16 의 함수를 고칠 때 함께 넣습니다.

### editorKeys-22. 오른쪽으로 스크롤한 채 짧은 줄을 누르면 커서가 화면 왼쪽 밖에 놓이고 화면이 따라가지 않음

- 심각도: 작음, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n42.json
- 순서: 긴 줄의 끝(⌘→)에서 아래의 짧은 줄 빈 자리를 누름. n40.json도 같음
- 원본 동작: 누른 줄의 끝에 놓인 커서가 보이도록 왼쪽으로 스크롤함. node_modules/monaco-editor/esm/vs/editor/browser/coreCommands.js:267-284, controller/mouseHandler.js:352(Minimal)
- native 결과: 상태 표시줄은 394행 29열인데 화면이 그대로라 커서가 보이지 않음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n42/shots/a-click-short.png, r/n40/shots/c-click-short-line.png)
- 원인(점검자): editorKeys-15와 같은 자리. native/taide-native-ui/src/editor_surface.rs:3889-3895의 ViewWrite::Pointer가 선택만 저장하고 드러내기를 요청하지 않음
- 고치는 방법(점검자 제안): 누름으로 커서가 바뀌면 여유 없이 커서를 드러냄
- 재현 확인자의 근거: verify-22: 긴 줄에서 ⌘→ 뒤 짧은 26행의 빈 자리를 누르면 상태 표시줄은 26행 38열(줄 끝)인데 화면이 오른쪽에 그대로라 그 줄의 글과 커서가 보이지 않습니다. 글자를 치면 그때 돌아옵니다. 원본 coreCommands.js:267-284 의 MoveTo 는 커서가 바뀌면 revealAllCursors(minimal)를 부릅니다(mouseHandler.js:352). native 는 ViewWrite::Pointer 가 선택만 저장해 다음 프레임의 moved 가 거짓입니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-22/shots/b-click-short.png 입니다.
- 메인 결정: 누름으로 커서가 옮겨지면 여유 없이(minimal) 드러냅니다. 이미 보이는 자리를 눌렀을 때 화면이 움직이면 안 됩니다.

### editorKeys-15. 본문을 끌어 선택하면서 편집기 위·아래·오른쪽 밖으로 나가도 화면이 스크롤되지 않음

- 심각도: 눈에 띔, 판정: 재현됨(확실)
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/scenarios/n14.json
- 순서: 긴 파일을 열고 11행 글자에서 왼쪽 단추를 누른 채 편집기 아래(y 890, 창 밖 y 1050)로 끌고 2초 이상 기다림. 이어서 위(y -60)로 끔. 줄 번호를 끄는 경우는 n16.json, 긴 줄을 오른쪽 밖으로 끄는 경우는 n15.json, 처음 본 실행은 n13.json
- 원본 동작: 포인터가 편집기 밖에 있는 동안 매 프레임 스크롤하며 선택이 계속 늘어남. node_modules/monaco-editor/esm/vs/editor/browser/controller/dragScrolling.js:69-175(TopBottomDragScrolling, LeftRightDragScrolling), mouseHandler.js:267-268. 원본은 이 동작을 바꾸지 않음
- native 결과: 보이는 줄이 1~38행 그대로이고 선택 머리만 화면 밖(48행)으로 감. 기다려도 늘지 않음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n14/shots/e-wait.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/r/n13/shots/a-hold.png). 줄 번호 끌기는 47행(r/n16/shots/b-gutter-out.png), 오른쪽 끌기는 143열에서 멈추고 가로 스크롤이 없음(r/n15/shots/b-right-outside.png). 네 시나리오에서 재현. 한 화면을 넘는 범위를 마우스로 끌어 선택할 수 없음
- 원인(점검자): native/taide-native-ui/src/editor_surface.rs:3717-3895의 포인터 처리는 포인터 자리의 줄로 선택만 바꿔 ViewWrite::Pointer로 저장하고 스크롤을 더하지 않음. 저장된 선택과 화면의 선택이 같아져 3135-3139의 moved도 참이 되지 않음. editor_surface.rs, editor-scroll.rs, editor-pointer.rs, editor-geometry.rs에서 끌기 자동 스크롤 코드를 찾지 못함. docs/quality-assurance/2026-10-06-native-audit-editor.md:89에 없다고 적힌 뒤 처리 기록을 찾지 못함
- 고치는 방법(점검자 제안): 글자·줄 번호를 끄는 동안 포인터가 편집기 밖이면 dragScrolling.js의 속도(밖으로 나간 거리에 따라 초당 줄 수)로 state.scroll을 옮기고, 새 가장자리 줄까지 선택을 늘린 뒤 다시 그리기를 요청함. 가로도 같음
- 재현 확인자의 근거: 직접 만든 표본으로 verify-15a, verify-15b 를 다시 돌려 재현했습니다. 11행에서 끌어 창 안의 아래쪽(상태 표시줄)에서는 선택 머리가 39행, 창 밖에서는 48행까지만 가고 2초를 기다려도 보이는 줄이 1~38행 그대로입니다. 줄 번호 끌기(47행), 오른쪽 끌기(143열에서 멈춤), 휠로 내린 뒤 탭 줄과 창 밖 위쪽으로 끌기도 스크롤이 없습니다. 캡처는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/verify-editorKeys/vr/verify-15a/shots, verify-15b/shots 입니다. 원본 근거는 monaco dragScrolling.js 의 TopBottom/LeftRight 스크롤과 mouseHandler.js:267-268 을 열어 확인했고, native 의 dragging 은 스크롤 막대 끌기뿐이라 글자 끌기 자동 스크롤 코드가 없습니다. 2026-10-06 편집기 감사 89행에 '없음'으로 적힌 뒤 기능 행렬 editor-23 이 complete 가 됐고 출시 전 점검의 다음 버전 목록에도 없어 중복으로 보지 않았습니다. 창 밖 이벤트가 실제 macOS 에서 어떻게 오는지는 드라이버로 확인하지 못했지만, 창 안(상태 표시줄, 탭 줄)만으로도 재현됩니다. Shift+클릭으로 우회할 수 있어 blocker 는 아닙니다.
- 메인 결정: 원본 `dragScrolling.js` 의 속도로 위, 아래, 왼쪽, 오른쪽 자동 스크롤을 넣습니다. 글자 선택, 줄 번호 끌기, 상자 선택에 모두 듣습니다. 포인터가 안으로 돌아오거나 단추를 놓으면 바로 멈추고, 멈춘 뒤에는 다시 그리기를 요청하지 않습니다. 선택한 글을 끌어 옮기는 동작(`editor-drag-drop`)은 지금 그대로 둡니다.
