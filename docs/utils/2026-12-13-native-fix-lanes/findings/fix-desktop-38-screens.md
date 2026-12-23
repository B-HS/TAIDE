# fix-desktop-38 screens: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### search-1. 검색을 새로 실행해도 결과 목록이 이전 스크롤 위치에 머물러 첫 결과가 보이지 않음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/scenarios/s6.json
- 순서: 1) ⌘⇧F 로 결과가 많은 단어(manyword)를 검색 2) 결과 목록을 아래로 스크롤 3) 검색어를 다른 단어(export)로 바꾸거나 Enter 로 다시 실행. s5.json 과 s6.json 에서 각각 재현함.
- 원본 동작: 새 결과는 맨 위부터 보여야 함. 원본은 실행을 시작할 때 결과를 비우고(/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/entities/search/use-search-run.ts:136), 결과가 없으면 SearchResultsList 를 그리지 않으므로(old-taide/src/features/search/search-panel.tsx:236) 목록이 새로 만들어져 스크롤이 0 에서 시작함. 검색 편집기도 같음(widgets/search-editor/search-editor-pane.tsx:178).
- native 결과: 새 검색의 목록이 중간부터 보임. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/shots/s6-b.png 는 "export" 검색의 첫 줄이 어떤 파일의 19번째 줄이고 그 파일의 머리 행이 화면에 없음. Enter 로 다시 실행한 s6-d.png 도 19번째 줄부터, s5-value.png 는 26번째 줄부터 보임.
- 원인(점검자): /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/search-panel.rs:1221 이 목록의 스크롤 id 를 항상 id.with("results") 로 쓰고, search-results.rs:275 의 ScrollArea 상태가 egui 메모리에 남음. start_run(search-panel.rs:455 부근)은 결과와 접힘만 비우고 스크롤은 되돌리지 않음.
- 고치는 방법(점검자 제안): start_run 뒤 첫 그리기에서 vertical_scroll_offset(0.0) 을 주거나 스크롤 id 에 실행 generation 을 섞음. 바꾸기 뒤의 자동 재검색도 원본처럼 맨 위에서 시작함.
- 재현 확인자의 근거: 재현했습니다. manyword 검색 뒤 아래로 스크롤하고 export로 바꾸면 목록이 어떤 파일의 11번째 줄부터 보이고 파일 머리 행이 화면에 없습니다(audit-search/shots/verify-s1-c.png). Enter로 다시 실행해도 같고(verify-s1-d.png), 결과 0건 검색을 거친 뒤 manyword를 다시 검색해도 16~17번째 줄부터 보입니다(verify-s1-f.png). 원본은 use-search-run.ts:136에서 결과를 비우고, search-panel.tsx:236에서 SearchResultsList가 내려갔다가 새로 만들어지며 스크롤을 자체 div가 가지므로 0에서 시작합니다. native는 search-panel.rs:1221이 고정 id를 쓰고 start_run(447-469)은 스크롤을 되돌리지 않습니다. 2차 lane finding과 앞선 점검 기록에서 같은 증상을 찾지 못했습니다. 검색 편집기 쪽 native는 확인하지 않았습니다.

### language3-3. 창이 좁으면 설정 화면의 아래쪽 카드가 모두 창 밖으로 넘쳐 스위치와 단추가 잘리고 누를 수 없음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/scenarios/small-en.json
- 순서: 1) 창 860x600(앱의 최소 폭은 720), 사이드바를 연 상태에서 ⌘, 2) 영어는 Notifications, 이어서 AI 를 누름 3) 오른쪽 끝을 봄. 전체를 한 장으로 본 것은 tall-ko/en/ja.json. 폭 960 에서도 LSP·AI·동기화 카드의 오른쪽 테두리가 잘림(w960-ko/en/ja.json)
- 원본 동작: 원본의 section 열은 "flex min-w-0 flex-1 flex-col"(old-taide/src/widgets/settings-view/settings-view.tsx:199)이라 창 폭을 넘지 않습니다. 너비가 모자란 줄이 있어도 그 줄만 넘치고 다음 카드의 폭은 그대로입니다. 원본은 코드로만 확인했습니다.
- native 결과: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/shots/ 의 sm05-ai-en.png, sm05-ai-ko.png, sm06-plug-ja.png, sm03-notif-en.png. AI 카드의 "Not set" 과 "Save Token" 이 창 밖으로 나갑니다. 가로 스크롤은 없습니다. 860 폭에서 잰 스위치의 오른쪽 끝은 위쪽 카드에서 823 이고, 자동완성 스위치에서 ko 924, en 951, ja 917 입니다(tall-ko/en/ja.json). 언어마다 글 길이가 달라 넘치기 시작하는 카드가 다릅니다.
- 원인(점검자): native/taide-native-ui/src/settings-view.rs:994-1024. 모든 카드가 "sections" Ui 하나를 함께 씁니다. 한 줄이 폭보다 넓으면 egui 가 그 Ui 의 영역을 넓히고, 카드에는 최소 폭(set_min_width)만 있어 뒤의 모든 카드가 넓어진 폭을 씁니다.
- 고치는 방법(점검자 제안): 카드마다 content_rect 폭으로 고정한 자식 Ui 를 만들고 최대 폭도 겁니다. 단추 줄(알림 설정 두 개, taide 명령 단추 등)은 좁으면 줄을 바꾸게 합니다. 세 언어에서 720 과 860 폭으로 모든 카드의 오른쪽 끝이 같은지 단언하는 검사를 둡니다.
- 재현 확인자의 근거: 860x600에서 재현했습니다(verify-small-notif-en.png, verify-small-ai-en.png). 알림 카드의 "Send a test notification" 단추부터 창 밖으로 나가고, AI 카드는 토큰 저장 단추 줄이 잘립니다. 7900 높이로 잰 스위치 오른쪽 끝은 위쪽 카드가 823이고, en은 편집기 카드부터 914, 자동완성 스위치에서 951, ko는 자동완성에서 924입니다(창 폭 860). 가로 스크롤은 없습니다. 원본 settings-view.tsx:199는 flex min-w-0 flex-1이고, 원본은 코드로만 확인했습니다. 최소 창 폭 720은 tauri.conf.json:20에서 확인했습니다. native settings-view.rs:994-1024는 모든 카드가 sections Ui 하나를 함께 씁니다. 2차 lane finding에는 없습니다.

### settings-7. 영어 UI의 좁은 편집 영역에서 설정 카드가 왼쪽으로 넓어져 목차를 덮음

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/scenarios/nw2.json
- 순서: 언어를 English로 두고 창 폭을 800px로 줄인 뒤(최소 폭은 720px) 사이드바를 연 채 설정을 엽니다. 760px에서도 같습니다(scenarios/nw1.json).
- 원본 동작: 원본은 목차(192px)와 32px 간격 뒤에 min-w-0 flex-1 열이 와서 카드가 목차를 침범하지 않습니다(old-taide/src/widgets/settings-view/settings-view.tsx의 'flex w-full items-start gap-8').
- native 결과: 카드 왼쪽 테두리가 목차 영역 안쪽에서 시작해 목차의 선택 배경을 자르고, 760px에서는 'Keyboard Shortcuts' 글자 끝까지 덮습니다. 'Appearance' 카드는 왼쪽에 빈 띠가 생깁니다(shots/nw2-a.png, nw2-c.png, nw1-a.png). 한국어 800px(shots/nw3-ko.png)과 1400px 창을 둘로 나눈 화면(shots/nw4-split.png)은 정상입니다.
- 원인(점검자): native/taide-native-ui/src/settings-view.rs:1427-1455로 추정합니다. 'Custom themes' 줄의 두 단추를 right_to_left로 놓아, 폭이 모자라면 왼쪽으로 넘치고 egui가 카드와 열 전체의 폭을 그만큼 왼쪽으로 넓힙니다. 이 줄이 원인인지 따로 떼어 확인하지는 않았습니다.
- 고치는 방법(점검자 제안): 단추 묶음이 남은 폭보다 넓으면 다음 줄로 내리거나 오른쪽으로 넘치게 하고, 본문 열의 왼쪽 경계를 content_left(settings-view.rs:993)로 고정합니다.
- 재현 확인자의 근거: 영어 800px과 760px에서 카드가 목차 배경을 덮는 것을 재현했고 1000px은 정상입니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/shots/verify-s7a-800.png, verify-s7b-760.png, verify-s7c-1000.png). 점검자가 추정이라던 원인도 확인됩니다. 800px에서 아래로 내리면 'Custom themes' 글이 'Open Themes Folder' 단추에 가려 보이지 않고, 단추 묶음이 왼쪽으로 넘친 만큼 카드가 넓어집니다(verify-s7d-scroll2.png, settings-view.rs의 right_to_left 줄). 원본 settings-appearance-section.tsx:57-75의 flex 줄은 넘쳐도 오른쪽으로 넘치고 카드나 열을 목차 쪽으로 넓히지 않습니다(원본 화면은 코드 기준입니다). 좁은 창에서만 생기므로 minor가 맞습니다.

### migration-2. v0.3.0에서 명령·편집기 동작에 직접 지정한 단축키가 새 기본 키와 겹치면 새 기본 동작이 대신 실행됨

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-migration/scenarios/m02-keys.json
- 순서: keymapOverrides에 v0.3.0 형식으로 view.welcome=⌘J, monaco.editor.action.deleteLines=⇧⌘M, app.openSettingsFile=⌥⌘S를 두고 열어 README.md 편집기에서 세 키를 누릅니다. 세 키 모두 1회, ⇧⌘M과 ⌘J는 m02b-repeat.json으로 1회 더 재현했습니다. 대조 m03-control.json은 같은 명령을 겹치지 않는 키에 둔 것입니다.
- 원본 동작: v0.3.0의 APP_KEYMAP에는 이 키들이 없어 사용자가 지정한 명령이 실행됩니다(/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/shared/lib/keymap/command-binding-dispatch.ts:31-35, src/shared/lib/monaco/monaco-keybinding-runtime.ts). 이어 쓰는 데이터에서는 사용자가 정한 키가 새 기본값보다 먼저여야 합니다.
- native 결과: ⇧⌘M은 줄 삭제 대신 문제 패널을 열고(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-migration/shots/m02-b-shiftcmdM.png, m02b-a.png), ⌘J는 Welcome 대신 문제 패널을 닫으며(m02-c-cmdJ.png, m02b-b.png), ⌥⌘S는 settings.json을 열지 않습니다(m02-d-optcmdS.png, 1회 확인). 대조에서는 줄 삭제, Welcome, settings.json 열기가 모두 됩니다(m03-a-delete.png, m03-b-welcome.json, m03-c-settingsfile.json). 앱 키맵 항목을 바꾼 것(toggle-terminal=⌥⌘J)은 정상입니다.
- 원인(점검자): /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/keymap.rs의 decide(951행부터)가 self.entries(원본 항목 뒤에 NATIVE_ADDITIONS 14개)를 먼저 찾고, 없을 때만 command_bindings를 봅니다(1043행). monaco.* 재지정은 그 뒤 route_editor 단계라 앱 항목이 이미 처리하면 닿지 않습니다. 새 기본 키를 더할 때 저장된 override와의 우선순위를 정하지 않았습니다.
- 고치는 방법(점검자 제안): 사용자가 바꾸지 않은 NATIVE_ADDITIONS 항목은, 저장된 override(명령 또는 monaco.*) 가운데 같은 키가 있으면 양보하게 합니다(편집기 동작은 편집기 포커스일 때만). 키 바인딩 편집기의 충돌 표시는 그대로 둡니다.
- 재현 확인자의 근거: verify-m02.json, verify-m03.json 을 1회씩 돌려 PNG 로 확인했습니다. ⇧⌘M 은 줄 삭제 대신 문제 패널을 열었고, ⌘J 는 Welcome 대신 문제 패널을 여닫았으며, ⌥⌘S 는 settings.json 을 열지 않았습니다. 겹치지 않는 키를 쓴 대조에서는 줄 삭제, Welcome, settings.json 열기가 모두 됐습니다. native keymap.rs 의 decide 는 NATIVE_ADDITIONS 가 든 entries 를 command_bindings 보다 먼저 찾습니다. 원본 keymap.ts 의 APP_KEYMAP 에는 세 키가 없어 사용자 지정이 실행됩니다. 2026-12-16-native-shortcut-new-commands.md 에도 저장된 override 와의 우선순위를 정한 내용이 없습니다. 영향은 새 기본 키에 직접 지정해 둔 사용자에 한정되고, 키 바인딩 편집기에서 다시 지정할 수 있습니다.

### preview-1. 마크다운 미리보기가 HTML의 align 속성을 무시해 README의 가운데·오른쪽 정렬이 모두 왼쪽으로 나옴

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/scenarios/md5.json
- 순서: play/fx/md/readme-like.md(또는 full.md)를 열고 오른쪽 위 미리보기 단추를 누름. <h1 align="center">, <p align="center">, <div align="center">, <p align="right">의 자리를 봄
- 원본 동작: 원본은 marked 결과를 DOMPurify로만 거른 뒤 그대로 DOM에 넣음(old-taide/src/shared/lib/markdown.ts, old-taide/src/features/editor/markdown-preview.tsx:33). align은 DOMPurify 기본 허용 속성이고 이를 덮는 스타일이 없어 글이 가운데·오른쪽에 놓임. 그림은 preflight의 img{display:block} 때문에 원본에서도 왼쪽에 남을 수 있음(브라우저로 확인하지 못함)
- native 결과: 제목, 한 줄 설명, div 안 문단, 오른쪽 문단이 모두 왼쪽 끝(x=873)에서 시작함. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/md5-readme.png, 다른 문서인 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/md1-preview3.png의 '가운데 ⌘ 아래 위 형광' 줄도 같음
- 원인(점검자): native/taide-native-app/src/editor-markdown-html.rs의 anchored_blocks(467~475행의 h1~h6·p와 기본 분기의 div)가 align을 읽지 않고, Block::Heading과 Block::Paragraph에 정렬을 담을 자리도 없음. align을 읽는 곳은 표 칸뿐임(native/taide-native-app/src/editor-markdown-table.rs:136)
- 고치는 방법(점검자 제안): h1~h6·p·div와 center 태그의 align을 상속되는 값으로 모아 블록에 싣고, native/taide-native-ui/src/editor-markup-preview.rs에서 문단과 제목을 그 정렬로 배치함. 표 칸이 이미 쓰는 editor-markup-aligned.rs의 경로를 이용할 수 있음
- 재현 확인자의 근거: 새 표본(play/fx/verify/v-align.md)으로 재현했습니다. h1·h2·p·div·center의 align이 모두 무시되어 왼쪽에 놓이고, 표 칸의 가운데·오른쪽 정렬만 적용됩니다(shots/verify-v-align.png). 원본은 marked, DOMPurify, 빌드된 CSS를 창 밖 WKWebView에 그려 확인했습니다. 같은 문서의 제목, 문단, div, center가 모두 가운데·오른쪽에 놓입니다(verify-webkit/o-align.png). 원본 근거는 old-taide/src/shared/lib/markdown.ts와 markdown-preview.tsx:33입니다. 2차 lane finding에는 없습니다. 경로는 audit-preview lane 폴더 기준입니다.

### preview-4. BOM 없는 UTF-8 CSV를 미리보기로 열면 한글·일본어가 깨짐(원본도 같아 결정이 필요함)

- 심각도: noticeable, 판정: refuted
- 주의: 판정이 refuted 인 이유는 원본도 같은 동작이기 때문입니다. 결함 자체는 재현됐고, 메인이 고치기로 정했습니다.
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/scenarios/csv1.json
- 순서: 한글이 든 UTF-8 CSV(BOM 없음)를 열고 탭 우클릭 > 다른 편집기로 다시 열기… > 미리보기
- 원본 동작: 원본도 깨짐. old-taide/src/shared/lib/spreadsheet.ts의 read(data, {type:'array'})를 같은 xlsx 0.18.5로 직접 돌리면 한글이 Latin-1 글자로 나옴(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/compare/sheets.json). 원본과의 차이는 아니지만 '원본 결함은 억지로 재현하지 않는다'는 규칙(docs/handoff/native-completion/04-rules-and-conventions.md)에 해당함
- native 결과: 한글 칸이 모두 Latin-1 글자로 깨지고, 제어 문자 자리는 네모로 보임. BOM이 있는 UTF-8과 UTF-16은 정상. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/csv1-quoted.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/csv2-big.png, 앱에서 한글을 입력해 저장한 직후인 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-preview/shots/tog1-prevsaved.png
- 원인(점검자): native/taide-native-ui/src/preview_spreadsheet_csv.rs:258이 BOM이 없으면 바이트를 하나씩 Latin-1 글자로 바꿈(SheetJS 동작을 따른 것)
- 고치는 방법(점검자 제안): BOM이 없을 때 std::str::from_utf8이 성공하면 UTF-8로 읽고, 실패할 때만 지금처럼 처리함. 원본과 달라지므로 결정 문서에 적고 SheetJS 대조 검사의 기대값을 바꿈
- 재현 확인자의 근거: 깨짐 자체는 재현됩니다(shots/verify-utf8.png). 다만 old-taide의 spreadsheet.ts와 같은 호출(xlsx 0.18.5, read type array)을 직접 돌리면 같은 Latin-1 깨짐 문자열이 나옵니다. 원본과 같은 동작이라 판정 규칙에 따라 refuted입니다. 버려도 되는 항목은 아니며 별도 결정이 필요합니다. docs/quality-assurance/2026-10-02-m8-native-xlsx-stream-parser.md:31은 당시 원본 동작을 개선하지 않기로 적었습니다. 이후 2026-10-09 사용자 결정(docs/handoff/native-completion/04-rules-and-conventions.md)은 원본 결함을 재현하지 않는다고 합니다. 한글 CSV를 쓰는 사용자에게 바로 보이므로 고치는 쪽을 권합니다.
