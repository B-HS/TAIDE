# fix-desktop-30-sidebar 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 22건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## sidebarPanels-2: 탐색기 머리 줄 — 새 파일·새 폴더·새로 고침·모두 접기 버튼의 색과 모서리

- 판정: 확인, 두드러짐 high, 종류 color
- 원본(old-taide/src/features/explorer/file-tree-toolbar.tsx:14): 아이콘 appSidebar.iconDefault(기본 테마 #a6adc8), hover 때 아이콘 app.foreground와 바탕 explorer.itemHover(#313244), rounded-sm = 4px
- native(native/taide-native-ui/src/explorer-toolbar.rs:29): egui 기본 위젯 색을 그대로 씀(29·31·36행): 아이콘 button.foreground(#cdd6f4), hover 바탕 button.hoverBackground(#45475a), 모서리 6px(presentation.rs 27행)
- 보이는 차이: 사이드바에 포인터를 올리면 나타나는 버튼 네 개가 원본보다 밝고, 버튼 hover 바탕도 더 밝고 둥급니다. button.foreground가 바탕과 같은 테마에서는 버튼이 보이지 않습니다: vitesse-dark(#121212 위 #121212), vitesse-light(#ffffff 위 #ffffff). tokyo-night-light는 대비가 1.42입니다.
- 수정 제안: explorer_toolbar::button에 explorer::Appearance의 muted, foreground, item_hover를 넘겨 쓰고 모서리를 4px로 고정합니다. 앞선 button-sweep 검사는 위치만 쟀으므로 색 단언을 더합니다.
- 검증 근거: explorer-toolbar.rs 29-36이 ui.style().interact의 weak_bg_fill, corner_radius, fg_stroke를 그대로 씁니다. presentation.rs visuals()에서 이 값은 button.hoverBackground, 6px, button.foreground입니다. 호출부(explorer.rs 1281-1306)에 덮어쓰기가 없고, shell.rs 512의 override_text_color는 선 색에 영향이 없습니다. 테마 JSON에서 vitesse-dark(#121212/#121212), vitesse-light(#ffffff/#ffffff), tokyo-night-light 대비 1.42를 확인했습니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer-toolbar.rs, native/taide-native-ui/src/explorer.rs

## sidebarPanels-3: 탐색기 새 파일·새 폴더·이름 변경 입력 행 — 인라인 입력 상자

- 판정: 확인, 두드러짐 high, 종류 layout
- 원본(old-taide/src/features/explorer/file-tree-draft-row.tsx:66): h-full = 22px, 글꼴 12px, rounded-sm 4px, 테두리 1px, px-1 py-0(글 시작 5px), 초점 테두리 app.focusBorder(#89b4fa), 행 pr-2로 오른쪽 8px 여백
- native(native/taide-native-ui/src/explorer.rs:538): egui 기본 TextEdit 틀: 글꼴 13px(Body), 안쪽 여백 4x2, 높이 약 19px(같은 기본 틀을 fix-desktop-20 QA가 19px로 잼), 모서리 6px, 초점 테두리 list.foreground(#cdd6f4, vendor builder.rs 746행), 폭은 행 오른쪽 끝까지(여백 0)
- 보이는 차이: 새 파일이나 이름 변경을 시작하면 글자가 옆 행(12px)보다 커지고, 상자가 행보다 낮고 더 둥글며, 초점 테두리가 파란색이 아니라 글자색에 가까운 밝은 색입니다. 상자 오른쪽이 사이드바 끝에 붙습니다.
- 수정 제안: fix-desktop-20이 만든 ui_dialog::input처럼 틀을 직접 지정합니다: 높이 22, 글꼴 12, 모서리 4, 안쪽 여백 4x0, 초점 테두리 app.focusBorder, 폭에서 8px 뺌.
- 검증 근거: explorer.rs 538-546은 틀, 글꼴, 여백 지정이 없는 egui 기본 TextEdit입니다. 기본값은 Body 13px, 여백 4x2(builder.rs 136), 모서리 6, 초점 테두리 selection.stroke=list.foreground(builder.rs 742-746, presentation.rs visuals)입니다. 원본 file-tree-draft-row.tsx 66은 h-full, 행 text-xs, rounded-sm, px-1, focus 테두리 app.focusBorder, 행 pr-2입니다. 이름 변경도 같은 원본 부품(file-tree.tsx 386)입니다.
- 검증자의 정정(수정 제안보다 우선): 오류 때의 빨간 테두리는 추가하지 않습니다. 원본은 focus: 변형이 border-status-error보다 뒤에 오고 입력은 blur 때 취소되므로 빨간 테두리가 화면에 나오지 않습니다. 높이 19px은 추정값입니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer.rs

## sidebarPanels-4: 검색 패널, 검색 편집기, 탐색기 입력 행 — 빈 입력란의 안내 글 색

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/features/search/search-panel.tsx:160): placeholder class가 없어 Tailwind preflight(node_modules/tailwindcss/preflight.css의 ::placeholder)의 글자색 50%가 적용됨. 기본 테마 입력 바탕 위에서 약 #767a91. 바꾸기(180행)·제외(search-exclude-glob-input.tsx 16행)·탐색기 이름 입력도 같음
- native(native/taide-native-ui/src/search-panel.rs:580): hint_text가 weak_text_color = appSidebar.iconDefault(#a6adc8, 불투명)로 그려짐(vendor text_edit/builder.rs 632행, presentation.rs 241행)
- 보이는 차이: 기본 테마에서 검색·바꾸기·제외 칸의 안내 글이 원본보다 밝아 이미 입력한 글처럼 보입니다. 테마에 따라 반대로 더 어두워지기도 합니다(catppuccin-mocha).
- 수정 제안: 이 입력들을 그리는 자식 Ui에서만 weak_text_color를 app.foreground의 50%로 둡니다. ui-command-list.rs 140행이 같은 방식을 씁니다. 원본에 placeholder:text-muted-foreground가 있는 입력은 그대로 둡니다.
- 검증 근거: 원본 입력들에는 placeholder class가 없고 preflight.css 287-301이 currentcolor 50%를 줍니다. global.css에 ::placeholder 덮어쓰기는 없습니다. native는 builder.rs 632가 힌트 색을 weak_text_color(appSidebar.iconDefault, #a6adc8)로 강제합니다(search-panel.rs 580, explorer.rs 541).
- 검증자의 정정(수정 제안보다 우선): RichText에 색을 주어도 egui가 weak_text_color로 덮으므로(widget_text.rs 637-639) 반드시 해당 자식 Ui의 visuals.weak_text_color를 바꿔야 합니다. git-3과 같은 원인이라 함께 고치는 것이 좋습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs, native/taide-native-ui/src/explorer.rs

## sidebarPanels-5: 검색 패널, 검색 편집기 — 제외할 파일 입력 상자의 바탕

- 판정: 확인, 두드러짐 low, 종류 color
- 원본(old-taide/src/features/search/search-exclude-glob-input.tsx:17): bg-panel-input-background와 bg-transparent가 함께 있고 cn을 거치지 않음. Tailwind 4.3.3은 같은 속성을 이름순으로 내보내므로(dist/lib.mjs의 정렬) 뒤의 bg-transparent가 이김. 결과는 투명
- native(native/taide-native-ui/src/search-panel.rs:1045): paint_box가 panel.inputBackground로 채움
- 보이는 차이: 원본은 제외 칸이 테두리만 있고 패널 바탕이 비칩니다. native는 질의 칸과 같은 색으로 채워집니다. 기본 테마는 #181825 자리에 #1e1e2e이고, 내장 테마 파일 47개 중 39개에서 두 색이 다릅니다.
- 수정 제안: 제외 상자는 바탕을 채우지 않고 테두리만 그립니다. 원본의 class 충돌에서 나온 모양이므로, 채운 모양을 유지하려면 '원본과 다름'으로 기록합니다.
- 검증 근거: search-exclude-glob-input.tsx 17에 bg-panel-input-background와 bg-transparent가 cn 없이 함께 있고, Tailwind 4의 정렬 규칙상 같은 속성은 이름순이라 bg-transparent가 이깁니다(빌드 CSS는 확인하지 못했습니다). native search-panel.rs 1045는 paint_box로 panel.inputBackground를 채웁니다.
- 검증자의 정정(수정 제안보다 우선): 원본의 class 충돌에서 나온 모양이라 원본 결함으로 볼 수 있습니다(원본 결함은 재현하지 않는다는 원칙, docs/handoff/native-completion/16-remaining-commands-ui.md 54행). 코드 수정보다 '원본과 다름' 기록을 권합니다. 이 상자만을 정한 결정 기록은 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-6: 검색 패널, 검색 편집기 — 결과가 10,000건에서 잘렸다는 안내 줄

- 판정: 확인, 두드러짐 medium, 종류 text
- 원본(old-taide/src/features/search/search-panel.tsx:232): text-xs, 줄임 없음. 폭을 넘으면 16px 줄로 줄바꿈. 건수 줄(227행)과 검색 중 줄(221행)도 같음
- native(native/taide-native-ui/src/search-panel.rs:1139): status_line이 max_rows 1, 높이 16 고정이라 넘치는 글을 줄임표로 자름
- 보이는 차이: 기본 폭 240px(글 폭 224px)에서는 '결과가 10000건에서 잘렸습니다. 검색 범위를 좁혀 주세요'의 뒷부분이 줄임표로 사라집니다. 짧은 단어를 입력하면 바로 검색되므로 큰 프로젝트에서 자주 나올 수 있습니다.
- 수정 제안: status_line을 줄바꿈하는 글(줄 높이 16)로 바꾸고 실제 높이만큼 아래 위치를 옮깁니다.
- 검증 근거: search-panel.rs 1132-1149의 status_line은 max_rows 1, 높이 16이고 잘림 안내(1186-1195)가 이것을 씁니다. 원본 232행은 줄바꿈하는 div입니다. 기본 폭 240(shell.rs 47)에서 글 폭 224px이고 ko.json 641 문구는 12px에서 이를 넘습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-7: 검색 편집기 — 컨텍스트 줄 수 숫자 입력

- 판정: 확인, 두드러짐 low, 종류 missing
- 원본(old-taide/src/widgets/search-editor/search-editor-pane.tsx:153): type='number' min 0 max 10. 위·아래 화살표 키로 1씩 바뀌고 WebKit의 증감 버튼이 나옴(숨기는 CSS 없음). label로 감싸 글을 눌러도 입력에 초점이 감
- native(native/taide-native-ui/src/search-panel.rs:1021): 일반 한 줄 TextEdit. 증감 버튼과 화살표 키 처리가 없고 라벨 글은 그리기만 함
- 보이는 차이: 줄 수를 버튼이나 화살표 키로 바꿀 수 없고 숫자를 지우고 다시 써야 합니다. 입력 오른쪽의 작은 증감 버튼도 보이지 않습니다.
- 수정 제안: 초점이 있을 때 위·아래 키를 받아 clamp_context_lines로 1씩 바꾸고, 오른쪽에 증감 버튼을 그립니다. 라벨 글을 누르면 입력에 초점을 줍니다.
- 검증 근거: 원본 search-editor-pane.tsx 153-160은 type=number이고 증감 버튼을 숨기는 CSS가 없습니다. native search-panel.rs 1013-1037은 일반 TextEdit이며 화살표 키와 증감 버튼 처리가 없습니다.
- 검증자의 정정(수정 제안보다 우선): WebKit 증감 버튼의 실제 모양은 실행해 보지 못했습니다. 검색 편집기에서만 보이므로 두드러짐은 낮습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-8: outline — 선택한 행에 포인터를 올렸을 때의 바탕

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/features/outline/outline-symbol-row.tsx:65): hover:bg-explorer-item-hover가 선택 바탕보다 뒤에 나와 hover 색(#313244)이 이김
- native(native/taide-native-ui/src/symbol-outline.rs:341): 선택이면 항상 itemSelected(#585b70) 또는 itemFocused(#45475a), hover는 선택되지 않은 행에만 적용
- 보이는 차이: 고른 심볼 위에 포인터를 올려도 색이 바뀌지 않습니다. 같은 사이드바의 탐색기는 원본처럼 hover 색으로 바뀌어 두 패널이 다르게 반응합니다.
- 수정 제안: 탐색기(explorer.rs 1537행)처럼 hover를 먼저 판정합니다. 결정 문서 6.3절 D7이 outline 쪽 차이를 후속으로 남겨 둔 항목입니다.
- 검증 근거: outline-symbol-row.tsx 65-66은 hover: 변형이 선택 바탕보다 뒤에 나와 hover 색이 이깁니다. symbol-outline.rs 341-352는 selected를 먼저 판정합니다. 06-decisions.md D7은 원본대로 hover 우선을 정했고 아웃라인은 후속으로 남겼으므로 충돌이 아니라 미반영 항목입니다.
- 고칠 파일 후보: native/taide-native-ui/src/symbol-outline.rs

## sidebarPanels-9: 검색 패널 바꾸기 줄 — 비활성 모두 바꾸기 버튼의 툴팁

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/shared/ui/icon-button.tsx:33): 비활성 버튼도 바깥 span이 포인터를 받아 툴팁 '모두 바꾸기'(search.replaceAll)가 나옴
- native(native/taide-native-ui/src/search-panel.rs:975): can_replace일 때만 툴팁을 등록
- 보이는 차이: 바꾸기 칸을 막 열어 버튼이 흐린 동안에는 포인터를 올려도 무슨 버튼인지 나오지 않습니다.
- 수정 제안: 조건을 없애고 항상 툴팁을 등록합니다. 최근 검색 버튼은 원본도 비활성일 때 툴팁이 없으므로 그대로 둡니다.
- 검증 근거: icon-button.tsx 33-50은 span이 트리거라 비활성 버튼도 툴팁이 나옵니다. search-panel.rs 973-975는 can_replace일 때만 툴팁을 등록합니다. git 패널의 icon_button(git-scm.rs 588-589)은 비활성에도 등록하므로 같은 문제가 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-10: 검색 결과, Problems 목록 — 파일 머리 행의 긴 경로와 개수

- 판정: 미정, 두드러짐 low, 종류 layout
- 원본(old-taide/src/shared/ui/file-group-header.tsx:28): 안쪽 줄이 flex-1이고 min-w-0이 없어, 줄바꿈 없는 글의 전체 폭보다 줄지 않음. 계산상 경로가 줄임표 없이 목록 오른쪽 끝에서 잘리고 개수도 밖으로 밀림(목록은 overflow-x-hidden)
- native(native/taide-native-ui/src/file-group-header.rs:163): 개수를 오른쪽 8px 안에 항상 그리고, 이름과 경로를 남은 폭에서 줄임표로 줄임
- 보이는 차이: 기본 폭 240px의 검색 결과에서 native는 줄임표와 일치 개수가 보이고, 원본은 계산상 개수가 보이지 않습니다. WebKit에서 직접 띄워 확인하지는 못했습니다.
- 수정 제안: native 쪽이 truncate와 ml-auto의 의도에 맞으므로 그대로 두고 '원본과 다름'으로 기록하는 것을 권합니다.
- 검증 근거: file-group-header.tsx 22-33의 flex-1 div에 min-w-0이 없어 CSS 규칙상 긴 경로가 잘리지 않고 개수가 밀리는 것이 맞아 보이고, native file-group-header.rs 150-185는 개수를 항상 남깁니다. WebKit에서 그려 확인하지는 못했습니다.
- 검증자의 정정(수정 제안보다 우선): native가 낫고 원본 결함에 해당하므로 코드는 고치지 않습니다. 필요하면 '원본과 다름'으로 기록합니다.

## sidebarPanels-11: 탐색기 파일 트리(좁은 폭) — 잘린 파일 이름의 자동 툴팁

- 판정: 확인, 두드러짐 medium, 종류 extra
- 원본(old-taide/src/features/explorer/file-tree-row.tsx:76): span truncate만 있고 title이나 Tooltip이 없음
- native(native/taide-native-ui/src/explorer.rs:1617): Label::truncate의 기본값 show_tooltip_when_elided = true(vendor widgets/label.rs 42·285-293행). 1609행의 Git 장식 행도 같음. 앱 툴팁이 아니라 egui 기본 팝업으로 나옴
- 보이는 차이: 이름이 잘린 행에 포인터를 두면 원본에 없는 전체 이름 팝업이 뜨고, 모양도 앱의 다른 툴팁과 다릅니다. 탐색기 머리의 긴 프로젝트 이름도 같습니다(theme-editor.rs 704행).
- 수정 제안: 두 행의 Label과 leading_label에 show_tooltip_when_elided(false)를 붙입니다. 전체 이름 표시를 남기려면 앱 툴팁(tooltips::Provider)으로 바꿉니다.
- 검증 근거: egui Label은 show_tooltip_when_elided 기본 true(label.rs 45, 285-293)이고 explorer.rs 1609, 1617의 행 Label과 1272의 leading_label(theme-editor.rs 701-707)이 truncate를 씁니다. 원본 file-tree-row.tsx 76은 title과 Tooltip이 없습니다.
- 검증자의 정정(수정 제안보다 우선): leading_label은 theme-editor.rs와 settings-view.rs도 씁니다. 함수 자체를 바꾸지 말고 탐색기에서만 끄도록 인자나 별도 호출을 두어야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer.rs, native/taide-native-ui/src/theme-editor.rs

## sidebarPanels-12: F8 문제 이동 위젯 — 제목 줄의 아이콘 위치와 글꼴

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/peekView/browser/media/peekViewWidget.css:21): 제목 margin-left 20px, 13px 시스템 글꼴(standalone-tokens.css 9행). 개수 글은 dirname이라 0.9em = 11.7px, 왼쪽 0.5em. 아이콘이 아래 메시지(padding-left 20px)와 같은 세로선에서 시작
- native(native/taide-native-ui/src/editor-problems.rs:346): 아이콘 왼쪽이 위젯 왼쪽에서 5px(테두리 1 + 여백 4). 파일 이름과 개수 글이 모두 편집기 고정폭 글꼴과 편집기 글꼴 크기(376-392행), 사이 간격 4px
- 보이는 차이: 아이콘과 파일 이름이 메시지보다 15px 왼쪽에 있어 세로선이 맞지 않고, 제목이 코드 글꼴로 보입니다.
- 수정 제안: 제목 시작을 20px로 옮기고 파일 이름은 비례 글꼴 13px, 개수 글은 11.7px에 왼쪽 약 6px로 그립니다.
- 검증 근거: peekViewWidget.css의 제목은 margin-left 20px, 13px, dirname 0.9em이고 gotoErrorWidget.css의 메시지 padding-left도 20px입니다. native editor-problems.rs 346-357은 아이콘 왼쪽이 5px이고, 376-392의 frame.font는 editor_surface.rs 4097에서 편집기 고정폭 글꼴(appearance.font)입니다.
- 고칠 파일 후보: native/taide-native-ui/src/editor-problems.rs

## sidebarPanels-13: F8 문제 이동 위젯 — 테두리와 제목 아래 선

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/zoneWidget/browser/zoneWidget.js:296): 위와 아래에만 1px 테두리(296-297행). 제목과 메시지 사이에 상태 색 1px 선(peekViewWidget.css의 .body border-top, 색은 peekView.js 134행)
- native(native/taide-native-ui/src/editor-problems.rs:317): 네 변 모두 1px 테두리. 제목 아래 선은 없음(328행은 10% 바탕만 칠함)
- 보이는 차이: 위젯이 상자처럼 양옆까지 색 테두리로 둘러싸이고, 제목과 메시지를 나누는 선이 없습니다.
- 수정 제안: rect_stroke를 위·아래 가로선 두 개로 바꾸고, 제목 아래에 같은 색 1px 선을 더한 뒤 메시지 시작을 1px 내립니다.
- 검증 근거: zoneWidget.js 293-298은 위아래 테두리 폭만 주고 peekViewWidget.css의 .body가 border-top 1px입니다(peekView.js 133-134가 색 지정). native editor-problems.rs 317-328은 네 변 rect_stroke와 제목 바탕만 있고 구분선이 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/editor-problems.rs

## sidebarPanels-14: Problems 패널 — 머리 줄 아래 빈틈

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/problems/problems-panel.tsx:61): py-1.5 6 + 내용 20 + 6 + 테두리 1 = 33px. 구분선이 32~33px 자리
- native(native/taide-native-app/src/problems.rs:521): 틀 32px 뒤에 egui 기본 item_spacing.y 3px이 더해져 구분선 중심과 목록 시작이 35px 자리(보기 전환 줄에서 이미 고친 3px과 같은 원인)
- 보이는 차이: 제목·필터·닫기 버튼 위는 6px, 아래는 약 9px이라 머리 내용이 위로 치우쳐 보이고 목록이 2px 아래에서 시작합니다.
- 수정 제안: paint_panel 시작에서 item_spacing.y를 0으로 두고, 구분선을 32.5에 그린 뒤 목록을 33에서 시작합니다.
- 검증 근거: problems.rs 388-529는 Frame(6+20+6=32) 뒤 cursor().top()에 선을 긋습니다. egui 기본 item_spacing.y 3(style.rs 1455)이 전역에서 덮이지 않고 0으로 두는 것은 558행 이후라 선이 35에 옵니다. 원본은 32-33입니다. 기존 검사(problems-tests.rs 2860 이후)는 버튼 중심만 보고 선 위치는 보지 않습니다.
- 고칠 파일 후보: native/taide-native-app/src/problems.rs

## sidebarPanels-15: Problems 패널 — 문제 행의 심각도 아이콘

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/problems/problem-row.tsx:37): items-start에 mt-0.5: 위 2 + 2 + 14/2 = 행 위에서 11px이 아이콘 중심
- native(native/taide-native-app/src/problems.rs:649): 행 세로 가운데 10px
- 보이는 차이: 심각도 아이콘이 원본보다 1px 위에 있습니다.
- 수정 제안: 아이콘 중심을 1px 내립니다.
- 검증 근거: problem-row.tsx 34-38은 items-start, py-0.5, mt-0.5라 아이콘 중심이 11px입니다. problems.rs 649-652는 20px 행의 가운데 10px입니다.
- 고칠 파일 후보: native/taide-native-app/src/problems.rs

## sidebarPanels-16: 검색 패널, 검색 편집기 — 입력 글의 시작 위치

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/search/search-panel.tsx:154): 테두리 1 + px-2 8 = 상자 왼쪽에서 9px. 컨텍스트 줄 수 입력은 1 + 6 = 7px
- native(native/taide-native-ui/src/search-panel.rs:567): 상자에서 8px만 들어감(테두리를 세지 않음). 컨텍스트 줄 수 입력은 6px(1015행)
- 보이는 차이: 질의·바꾸기·제외·줄 수 입력의 글이 모두 원본보다 1px 왼쪽에서 시작합니다.
- 수정 제안: 가로 안쪽 여백에 BORDER_WIDTH를 더합니다.
- 검증 근거: search-panel.rs 567은 rect.shrink2(8, 1), 1015는 (6, 1)이고 TextEdit 여백이 0이라 글이 상자에서 8px과 6px에서 시작합니다. 원본은 테두리 1px을 더해 9px과 7px입니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-17: 탐색기 파일 트리(좁은 폭) — 긴 이름의 오른쪽 여백

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/explorer/file-tree-row.tsx:62): 행 pr-2 = 8px. Git 배지가 있으면 이름과 배지 사이 gap 4 + pl-1 4 = 8px(78행)
- native(native/taide-native-ui/src/explorer.rs:1617): 장식 없는 행은 여백 0으로 행 끝까지 씀. 배지가 있으면 간격 4px(161·1603행)
- 보이는 차이: 사이드바가 좁을 때 긴 이름의 줄임표가 분할선에 붙고, 배지가 있으면 배지와 4px 더 가깝습니다.
- 수정 제안: 장식 없는 행도 오른쪽 8px을 뺀 폭에서 줄이고 GIT_BADGE_GAP을 8로 바꿉니다.
- 검증 근거: file-tree-row.tsx 62-82는 행 pr-2, gap-1과 배지 pl-1입니다. explorer.rs 1616-1618의 장식 없는 행은 오른쪽 여백 없이 Label을 놓고, GIT_BADGE_GAP은 4입니다(161).
- 고칠 파일 후보: native/taide-native-ui/src/explorer.rs

## sidebarPanels-18: 탐색기 트리 행, 검색 바꾸기 화살표 — hover 색과 화살표 회전의 전환

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/explorer/file-tree-row.tsx:62): transition-colors 150ms. 바꾸기 화살표는 transition-transform 150ms(search-panel.tsx 146행)
- native(native/taide-native-ui/src/explorer.rs:1537): 즉시 바뀜. 화살표도 0도에서 90도로 바로 바뀜(search-panel.rs 727행)
- 보이는 차이: 트리 위로 포인터를 움직일 때 원본은 바탕이 부드럽게 나타나고 사라지지만 native는 바로 켜지고 꺼집니다.
- 수정 제안: 행 바탕과 화살표 각도에 150ms 전환을 넣습니다(button-color-motion.rs, css-motion.rs 재사용). 다른 목록도 전환 없이 두었으므로 함께 정합니다.
- 검증 근거: 원본 file-tree-row.tsx 62의 transition-colors와 search-panel.tsx 146의 transition-transform이 있고, explorer.rs 1537-1559와 search-panel.rs 727은 즉시 바꿉니다.
- 검증자의 정정(수정 제안보다 우선): 설정 목차에서는 전환을 일부러 넣지 않은 QA 기록이 있습니다(2026-12-13-native-lane-fix-desktop-2-visual.md 2.6). 사용자 결정은 아니며 트리 행을 다룬 것도 아닙니다. 고친다면 목록 전체에 같은 방침을 정해야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer.rs, native/taide-native-ui/src/search-panel.rs

## sidebarPanels-19: 검색 패널, 검색 편집기 — 검색 중 회전 표시

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/search/search-panel.tsx:222): animate-spin 1초에 한 바퀴, 화면 주사율로 그림
- native(native/taide-native-ui/src/search-panel.rs:427): 다시 그리기 요청이 0.05초 간격(19·1323행)이라 다른 입력이 없으면 초당 20번, 한 번에 18도씩 돎
- 보이는 차이: 포인터를 움직이지 않는 동안 회전 표시가 끊겨 보입니다.
- 수정 제안: Running 상태에서 회전 표시를 그릴 때 매 프레임 다시 그리기를 요청합니다.
- 검증 근거: search-panel.rs의 다시 그리기 예약은 0.05초(19, 424, 1323-1324)뿐이고 회전 각은 now에서 계산합니다(1158). git-scm.rs 711-715의 spinner는 매 프레임 request_repaint를 부릅니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs

## sidebarPanels-20: 탐색기 머리 줄 — 새 파일 버튼의 아이콘 모양

- 판정: 확인, 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/explorer/file-tree-toolbar.tsx:24): lucide 1.28.0 FilePlus: 접힌 모서리 양 끝이 반지름 2.4로 둥글고 선 끝과 이음이 둥긂(node_modules/lucide-react/dist/esm/icons/file-plus.mjs)
- native(native/taide-native-ui/src/explorer-toolbar.rs:55): 선을 직접 그림. (20,8)-(14,2)-(6,2)를 각진 직선으로 잇고 선 끝이 잘린 모양. 다른 세 버튼도 선 끝이 둥글지 않음
- 보이는 차이: 새 파일 아이콘의 오른쪽 위가 각지고, 네 아이콘의 선 끝이 다른 화면의 아이콘보다 뭉툭합니다.
- 수정 제안: 네 아이콘을 다른 화면처럼 lucide SVG로 그립니다. refresh-cw.svg는 이미 있고 file-plus, folder-plus, chevrons-down-up을 더합니다.
- 검증 근거: lucide-react 1.28.0 file-plus.mjs는 접힌 모서리에 반지름 2.4 호가 있고, explorer-toolbar.rs 55는 (20,20)-(20,8)-(14,2)-(6,2)를 직선으로 잇습니다. egui 선은 둥근 끝이 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/explorer-toolbar.rs

## sidebarPanels-21: outline(저장하지 않은 새 파일 탭) — 빈 안내 문구

- 판정: 확인, 두드러짐 low, 종류 text
- 원본(old-taide/src/features/outline/outline-panel.tsx:109): 활성 탭이 file이 아니면 outline.noActiveFile(판정은 src/shared/lib/pane-tree.ts 104행)
- native(native/taide-native-ui/src/symbol-outline.rs:187): 새 파일 탭도 문서 key가 있어(explorer_search.rs 1845행) 심볼이 없으면 outline.empty
- 보이는 차이: 새 파일 탭에서 outline을 열면 '활성 파일이 없음' 대신 '심볼 없음' 쪽 문구가 나옵니다.
- 수정 제안: native는 새 파일의 심볼도 보여 주므로 지금 문구가 더 맞습니다. 그대로 두고 '원본과 다름'으로 기록하는 것을 권합니다.
- 검증 근거: outline-panel-container.tsx 34-89와 pane-tree.ts 101-104는 file 탭만 활성 파일로 봅니다. native explorer_search.rs 1844-1851은 Untitled에도 key를 주어 symbol-outline.rs 187-191이 outline.empty를 냅니다.
- 검증자의 정정(수정 제안보다 우선): 새 파일 탭에서만 다른 작은 차이이고 native 문구가 어색하지 않으므로 코드는 고치지 않는 것을 권합니다. 새 파일의 심볼이 실제로 나오는지는 확인하지 않았습니다.

## sidebarPanels-22: 검색 결과, Problems 행, 탐색기 도구 버튼 — 키보드 초점 표시

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/features/search/search-match-row.tsx:33): tabIndex 0이고 outline을 끄지 않아 브라우저 기본 초점 고리가 나오고 바탕은 그대로
- native(native/taide-native-ui/src/search-results.rs:358): 초점이 있으면 hover 바탕을 칠하고 고리는 없음. problems.rs 644행, file-group-header.rs 91행, explorer-toolbar.rs 30행도 같음
- 보이는 차이: Tab 키로 행을 옮길 때 고리 대신 hover와 같은 바탕이 칠해져 포인터가 올라간 행과 구분되지 않습니다. WebKit의 실제 고리 모양은 확인하지 못했습니다.
- 수정 제안: 초점 때의 바탕을 없애고 ui_focus::is_visible로 키보드 초점일 때만 고리를 그립니다.
- 검증 근거: search-results.rs 358, problems.rs 644, file-group-header.rs 91, explorer-toolbar.rs 30이 초점에 hover 바탕을 칠하고 고리를 그리지 않습니다. 원본 행은 tabIndex 0이며 outline을 끄지 않고, preflight와 global.css도 focus-visible 기본 고리를 없애지 않습니다.
- 검증자의 정정(수정 제안보다 우선): WebKit 고리의 실제 모양은 확인하지 못했습니다. 키보드 사용 때만 보입니다. git-13과 같은 원인이므로 공용 도우미 하나로 고치는 것이 좋습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-results.rs, native/taide-native-ui/src/file-group-header.rs, native/taide-native-ui/src/explorer-toolbar.rs, native/taide-native-app/src/problems.rs

## sidebarPanels-23: 검색 패널, 검색 편집기 — 입력 상자에서 누를 수 있는 범위

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/search/search-panel.tsx:161): input이 px-2 py-1.5 여백까지 포함해 상자 안쪽 28px 높이 전체가 눌리고 I자 커서가 나옴
- native(native/taide-native-ui/src/search-panel.rs:573): 여백 0인 TextEdit가 글 한 줄 높이(약 15px)만 차지. 상자 자체는 누름을 받지 않고 egui의 5px 근접 판정만 더해짐
- 보이는 차이: 상자의 위·아래 약 2~3px과 왼쪽 약 3px을 누르면 입력에 초점이 가지 않습니다. 글 줄 높이는 계산값이고 실제로 재지는 못했습니다.
- 수정 제안: TextEdit의 안쪽 여백을 원본처럼 8x6으로 주어 위젯 사각형이 상자 안쪽을 채우게 합니다.
- 검증 근거: search-panel.rs 573-580의 TextEdit는 여백 0이고 높이가 글 한 줄(builder.rs 489-521, 715)입니다. 상자(paint_box)는 누름을 받지 않고 다른 클릭 처리도 없습니다. interact_radius 5(style.rs 1483)를 더해도 28px 안쪽의 위아래와 왼쪽에 약 2-3px이 남습니다.
- 검증자의 정정(수정 제안보다 우선): px 값은 계산값이며 실측하지 않았습니다.
- 고칠 파일 후보: native/taide-native-ui/src/search-panel.rs
