# fix-desktop-37 widgets: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### language-1. Import 정리가 성공해도 "편집 내용을 적용하지 못했습니다" 오류 알림이 뜸

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/scenarios/f2.json
- 순서: 1) 정리할 import가 있는 messy.ts를 엶 2) Option+Shift+O. 정리할 것이 없는 파일에서 다시 눌러도 같음
- 원본 동작: 정리만 되고 알림이 없음. 등록되지 않은 명령의 실행 실패는 콘솔에만 남음(monaco-editor/esm/vs/editor/contrib/codeAction/browser/codeAction.js:248-256, monaco-editor/esm/vs/editor/standalone/browser/standaloneServices.js:203-209). 원본의 알림은 편집 적용이 실패했을 때만 나옴(old-taide/src/shared/lib/lsp/adapters/code-action.ts의 resolveMonacoCodeAction)
- native 결과: import는 정리되는데 매번 빨간 오류 알림이 뜸(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/f1-organized.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/f2-org.png, 할 일이 없을 때 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/f2-org-again.png). 저장할 때의 자동 정리(s1.json)에서는 뜨지 않음
- 원인(점검자): vtsls의 resolve 응답에 edit와 함께 command "_typescript.didOrganizeImports"가 있는데, 이 명령은 executeCommandProvider 목록에 없음(vtsls 0.3.0에 직접 물어 확인). native/taide-native-app/src/lsp-editor-code-actions.rs의 apply가 edit를 적용한 뒤 execute의 UnsupportedCapability를 client_navigation으로 넘기고(157행), 그곳의 111행이 다시 UnsupportedCapability를 돌려줘 전체를 실패로 처리함. editor-code-actions-controller.rs가 editor.workspaceEditApplyFailed로 알림
- 고치는 방법(점검자 제안): edit가 적용된 뒤의 command 실패는 log::warn만 남기고 Ok(None)으로 끝냄. 적어도 서버가 선언하지 않았고 client_navigation도 모르는 명령은 무시함. 검사에는 선언되지 않은 command가 딸린 응답을 넣음
- 재현 확인자의 근거: 재현했습니다. messy.ts에서 Option+Shift+O를 누르면 import는 정리되는데 '편집 내용을 적용하지 못했습니다' 알림이 뜨고, 다시 눌러도, 정리할 것이 없는 app.ts에서도 뜹니다. vtsls를 직접 조회하니 resolve 응답에 edit와 command _typescript.didOrganizeImports가 함께 오고, executeCommandProvider의 24개 명령에는 이 명령이 없습니다. 원본은 codeAction.js가 명령 실패를 notificationService.error로 보내고 standalone 구현은 console.error만 합니다. 원본 src에 이 명령을 따로 등록한 곳도 없습니다. native lsp-editor-code-actions.rs의 apply는 UnsupportedCapability를 client_navigation으로 넘겨 다시 실패시킵니다. 참고로 정리할 것이 없는 app.ts에도 저장 안 됨 점이 생겼습니다(서버가 같은 글자를 다시 쓰는 edit를 보냄, 원본 동작은 대조하지 않음).

### language-2. 제안이 1~3건일 때 목록에 빈칸이 붙어 65px 높이로 뜨고, 화면 아래쪽에서는 입력 중인 줄에 겹침

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/scenarios/c2.json
- 순서: 1) long.ts 37행(화면 맨 아래)에서 greetU 입력 2) 17행에서 ite 입력 후 PageDown
- 원본 동작: 목록 높이 = 항목 수 x 행 높이. monaco-editor/esm/vs/editor/contrib/suggest/browser/suggestWidget.js:731-746. 원본 목록에는 가장자리 흐림 효과가 없음
- native 결과: 한 건뿐인데 빈칸 두 줄이 붙음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/c1-list.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/w1-emmet.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/p1-kocomp.png). 화면 아래쪽에서는 위로 밀려 올라와 입력 줄의 아랫부분에 겹침(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/c2-above.png). 목록이 넘치면 마지막 행이 흐리게 나와 PageDown으로 고른 항목도 흐림(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/c2-pagedown.png)
- 원인(점검자): native/taide-native-ui/src/editor-completion.rs:1484의 ScrollArea에 min_scrolled_height(0.0)이 없어 egui 기본값 64가 적용됨(native/vendor/egui-input/src/containers/scroll_area.rs:399, 778). 위치는 22px로 계산했는데 실제로는 65px로 그려짐. 흐림은 같은 ScrollArea의 기본 fade(scroll_area.rs:1570). 같은 파일의 설명 칸(1779행)에는 min_scrolled_height(0.0)이 있음
- 고치는 방법(점검자 제안): .min_scrolled_height(0.0)을 넣고, 이 목록을 그리는 동안 스크롤 가장자리 흐림의 강도를 0으로 함. 항목이 1개일 때 실제로 그려진 상자의 높이를 검사
- 재현 확인자의 근거: 재현했습니다. long.ts 37행에서 greetU를 치면 항목 1개인데 상자가 y 835~899(약 65px)이고 입력 줄(y 820~840) 아랫부분 약 5px에 겹칩니다. ite 입력 뒤 PageDown으로 고른 마지막 행은 흐리게 나옵니다. 항목이 많을 때의 높이는 정상입니다. 2~3건은 직접 보지 않았고, 행 높이 20px이면 3건도 64 미만이라 같은 경로입니다. 원본 suggestWidget.js:731-746은 내용 높이에 맞춥니다. native editor-completion.rs:1484의 ScrollArea에는 min_scrolled_height(0.0)이 없고(1779행에는 있음) egui scroll_area.rs:399의 기본값은 64입니다. 2차 lane의 editorWidgets-8~11은 모서리, hover, 아이콘 자리, 설명 칸이라 중복이 아닙니다. 캡처: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/verify-2-above.png

### language-3. 서명이 둘 이상인 함수의 서명 도움말이 260px 높이의 큰 상자로 뜨고 완성 목록에 가려짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/scenarios/g1.json
- 순서: 1) sig.ts에서 formatValue( 입력(오버로드 2개) 2) 이어서 "a", 와 공백 입력. 내장 함수는 g2.json의 [1].filter(
- 원본 동작: 상자 높이는 내용만큼이고 줄 위에 먼저 놓임. monaco-editor/esm/vs/editor/contrib/parameterHints/browser/parameterHintsWidget.js:146(ABOVE, BELOW 순서)
- native 결과: 한 줄짜리 서명인데 상자가 y 180~441까지 비어 있고 줄 아래에 놓여 코드를 덮음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/g1-over1.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/g2-filter.png). 두 번째 인자를 칠 때 완성 목록이 서명을 가림(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/g1-param2.png). 서명이 하나인 addNumbers는 정상(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/g2-single.png)
- 원인(점검자): native/taide-native-ui/src/editor-documentation.rs:985의 ui.separator()가 ui.horizontal_top 안에서 세로선이 되면서 남은 높이(최대 250) 전체를 차지함. 그 높이가 저장돼 above 판단(anchor.top - size.y >= bounds.top)도 아래쪽으로 바뀜
- 고치는 방법(점검자 제안): separator 대신 오른쪽 내용의 높이를 잰 뒤 그 높이만큼만 세로선을 그림. 서명 2개 이상에 문서가 없을 때 상자 높이가 내용 높이와 같은지 검사. 개수 문구를 고치는 editorWidgets-14(fix-desktop-33)와 같은 자리라 함께 고치는 편이 좋음
- 재현 확인자의 근거: 재현했습니다. formatValue( 를 치면 서명 한 줄짜리 상자가 y 180~441로 비어 있고 줄 아래에 놓입니다. [1].filter( 도 y 220~481로 문서 아래가 비어 있습니다. 서명이 하나인 addNumbers는 내용 높이로 줄 위에 놓입니다. 원본 parameterHintsWidget.js의 getPosition 선호 순서는 ABOVE, BELOW입니다. native editor-documentation.rs는 서명이 2개 이상일 때만 horizontal_top 안에서 ui.separator()를 씁니다. editorWidgets-14는 개수 문구, 모서리, 그림자만 다뤄 중복이 아닙니다. 두 번째 인자에서 완성 목록이 서명을 가리는 것은 이미 기록된 S3(trigger character 처리)가 겹쳤을 수 있습니다. 캡처: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/verify-3-over1.png

### language-5. CSS·SCSS의 색 견본이 색 값의 첫 글자를 덮음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/scenarios/cs2.json
- 순서: color: red; 또는 #333이 있는 CSS·SCSS 파일을 엶(SCSS는 lang2.json)
- 원본 동작: 견본은 글자 앞의 빈자리에 놓이고 오른쪽에 0.2em 여백이 있음. monaco-editor/esm/vs/editor/contrib/colorPicker/browser/colorPicker.css:14-24
- native 결과: 견본 왼쪽에 빈자리가 남고 견본이 약 8px 오른쪽으로 밀려 red의 r, blue의 b, #333의 #을 가림(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/compare/cs2-crop.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/cs1-renamed.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/lang2-u_scss.png)
- 원인(점검자): epaint 0.36.2는 extra_letter_spacing을 글자 앞에 더함(text_layout.rs:297, 문단의 첫 글자가 아닐 때). native/taide-native-ui/src/editor-row-text.rs:339의 style_swatches가 견본 글자에 1.2em - 글자 폭을 주고, native/taide-native-ui/src/editor-geometry.rs:371-385가 그만큼 밀린 위치를 견본의 왼쪽으로 씀. 코드 대조로 확인했고 고쳐서 돌려 보지는 않음
- 고치는 방법(점검자 제안): 견본 상자의 왼쪽을 견본 글자의 위치에서 spacing을 뺀 자리(앞 글자의 오른쪽 끝)로 계산함. 줄의 첫 글자일 때는 spacing이 앞에 더해지지 않는 점도 처리. 견본 상자의 오른쪽이 다음 글자의 왼쪽보다 작은지 검사. 같은 spacing을 쓰는 타입 힌트 여백도 확인
- 재현 확인자의 근거: 배율 2 캡처로 재현했습니다. CSS의 red, blue, #ff0000과 SCSS의 #333에서 견본 왼쪽에 빈자리가 남고 견본이 첫 글자를 덮습니다. 원본 colorPicker.css:14-24는 0.8em inline-block에 좌우 0.2em 여백이라 글자와 겹치지 않고, 원본 src에는 color decorator를 끄는 설정이 없습니다. epaint 0.36.2 text_layout.rs:296-297은 문단의 첫 글자가 아니면 글자 앞에 extra_letter_spacing을 더하는데, native는 견본 글자의 위치(spacing 뒤)를 견본 왼쪽으로 씁니다. 2차 lane finding과 이전 화면 대조 기록에는 같은 항목이 없습니다. 캡처: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language/shots/verify-5-css.png

### search-6. (영역 밖) 색 견본이 색 값의 첫 글자를 가리고 앞에는 빈칸이 하나 더 생김

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/scenarios/z2.json
- 순서: CSS 파일(proj/src/colors.css)에서 color: #ff0000; background: rgb(0, 128, 255); 를 엶. TypeScript 문자열의 "#ff0000" 도 같음(z1.json).
- 원본 동작: 견본이 색 값 바로 앞에 그려지고 # 이 온전히 보임. Monaco 의 견본은 폭 0.8em, 좌우 여백 0.2em 의 inline-block 이라 뒤 글자를 밀어냄(/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/contrib/colorPicker/browser/colorPicker.css:14-24).
- native 결과: 견본 앞에 빈칸이 남고 견본이 '#' 과 'rgb' 의 'r' 을 덮음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/shots/z2-0.png, z1-0.png, 배율 2). 배율 1 의 c7-13-color.png 에서도 같음.
- 원인(점검자): /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/editor-geometry.rs:322 가 견본 글자의 폭을 extra_letter_spacing(editor-row-text.rs:602)으로 늘리는데, epaint 0.36.2 는 줄의 첫 글자가 아니면 이 간격을 글자 앞에 더함(text_layout.rs:296, 466). 견본은 밀려난 글자의 왼쪽을 기준으로 그려져(editor-geometry.rs:377) 간격만큼 오른쪽으로 감.
- 고치는 방법(점검자 제안): swatch_box 의 left 에서 더해진 간격을 빼거나(줄 첫 글자는 제외) 간격을 뒤 구간의 leading_space 로 줌. 줄 처음과 가운데의 견본을 모두 단언하는 검사를 둠.
- 재현 확인자의 근거: 재현했습니다. colors.css에서 견본 앞에 빈칸이 생기고 견본이 #ff0000과 #0f0의 '#', rgb의 'r'을 덮습니다(audit-search/shots/verify-z2.png). 원본 colorPicker.css:14-24는 폭 0.8em, 좌우 여백 0.2em의 inline-block이라 뒤 글자를 밀어냅니다. native는 editor-row-text.rs:339-356이 견본 글자에 extra_letter_spacing을 주는데, epaint 0.36.2 text_layout.rs:296, 466은 줄 첫 글자가 아니면 이 간격을 글자 앞에 더합니다. editor-geometry.rs:377-381은 그 글자의 왼쪽을 기준으로 견본을 그려 간격만큼 오른쪽으로 갑니다. 2차 lane finding에는 테마 편집기 견본 모서리(settings-33)만 있어 중복이 아닙니다.

### search-4. 편집하는 동안 아웃라인이 "이 파일에 심볼이 없습니다"로 비고 경로 표시줄의 심볼도 사라짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/scenarios/o2.json
- 순서: 1) 사이드바의 아웃라인을 열고 symbols.ts 를 엶 2) 편집기에 글자를 한 자 입력하거나 0.15초 간격으로 계속 입력. o1.json 과 o2.json 에서 재현함.
- 원본 동작: 이전 심볼 목록을 유지하다가 새 응답이 오면 바꿈. 원본은 onLoaded 에서만 상태를 바꾸고 경로가 같으면 이전 심볼을 계속 보여 줌(/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/src/widgets/outline-panel/outline-panel-container.tsx:41, 57. 경로 표시줄은 old-taide/src/widgets/editor-pane/breadcrumbs-bar.tsx:76, 175).
- native 결과: 한 글자를 치는 순간 아웃라인 전체가 빈 안내로 바뀌고 경로 표시줄에서 "Shape > area" 가 사라짐(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-search/shots/o2-10.png 와 .json). 입력을 멈추면 다시 채워지고, 계속 치는 동안에는 내내 비어 있음(o2-23, o2-27, o2-211). 비어 있는 동안 아웃라인을 누르면 아무 일도 없음(o1-02b-typed.png, o1-03-chevron.png).
- 원인(점검자): /Users/hyunseokbyun/development/TAIDE/native/taide-native-app/src/editor-symbols.rs:167 의 observe 가 revision 이 바뀌면 entry.model = None 으로 지우고 400ms 뒤에야 다시 요청함. model()(308행)도 현재 revision 을 설명하는 모델만 돌려주므로 이전 목록을 쓸 길이 없음.
- 고치는 방법(점검자 제안): 같은 문서와 언어에서 revision 만 바뀐 경우 이전 모델을 보관하고, 아웃라인과 경로 표시줄에는 새 응답이 올 때까지 그 모델을 줌. 이동할 위치는 편집분을 반영하거나 현재 문서 길이로 자름.
- 재현 확인자의 근거: 재현했습니다. symbols.ts에서 공백 한 자를 치면 바로 아웃라인이 "이 파일에 심볼이 없습니다"가 되고 경로 표시줄의 Circle > scale > next가 사라집니다(audit-search/shots/verify-o1-t0.png). 잠시 뒤에는 다시 채워지고, 135ms 간격으로 8자를 친 직후에도 비어 있습니다(verify-o1-typing.png). 원본 document-symbol-session-waiters.ts의 loadDocumentSymbolsForPath는 400ms debounce 뒤 새 응답이 올 때만 onLoaded를 불러 그동안 이전 목록이 남습니다(outline-panel-container.tsx:41, 57, breadcrumbs-bar.tsx:76, 175). native는 editor-symbols.rs:163-176에서 revision이 바뀌면 model을 None으로 지웁니다. 중복 기록은 없습니다.

## 메인이 더한 항목

앞 lane 이 "다른 묶음"으로 넘긴 것입니다. 위 항목과 같은 방법으로 고치고 idStatus 에 적습니다.

### m37-minimap-scrollbar-drag. minimap 이 켜진 편집기(기본값)에서 세로 스크롤 막대를 끌 수 없음

- 어디서 나왔나: `docs/quality-assurance/2026-12-23-native-lane-fix-desktop-30-git.md` 12절 "다른 묶음에 넘기는 것". 편집기의 입력 범위(`ui.interact`, editor_surface.rs 의 `uncovered_right`)가 minimap 왼쪽에서 끝나, 맨 오른쪽 14px 의 스크롤 막대 띠는 누를 수도 끌 수도 없고 포인터를 올려도 막대가 나타나지 않습니다. minimap 을 끄면 끌립니다. 원본은 minimap 이 있어도 끌 수 있습니다.
- 할 일: 스크롤 막대 띠를 minimap 과 따로 입력으로 받습니다. minimap 위의 누름과 끌기(슬라이더)는 그대로이고, 띠를 누르는 것이 본문의 커서를 옮기면 안 됩니다. hover 때 나타남, 빈 자리 누르면 그 위치로 이동, 끄는 중 창 밖으로 나감을 Monaco(verticalScrollbar.js, abstractScrollbar.js)와 같게 합니다. minimap 을 끈 편집기와 diff 의 동작은 바뀌지 않아야 합니다.
- 확인: 드라이버로 기본 설정에서 띠를 끌어 스크롤되는 것을 찍습니다.

### m37-reveal-width. 긴 줄의 오른쪽 결과로 이동하면 minimap 밑에 놓일 수 있음

- 어디서 나왔나: 같은 문서. `NativeEditor::reveal`(찾기, 줄로 이동)이 가로 스크롤을 정할 때 minimap 과 overview ruler 의 폭을 빼지 않습니다. 코드로만 확인했습니다.
- 할 일: 재현해 보고 맞으면 입력 때의 가로 따라가기(`horizontal_view`)와 같은 폭을 씁니다. 재현되지 않으면 refuted 로 적습니다.
