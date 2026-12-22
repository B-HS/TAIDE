# fix-desktop-33-widgets 가 고칠 화면 차이 전문

2026-12-22 편집기 재대조(`docs/utils/2026-12-22-native-editor-parity-audit.js`, 요약 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 18건입니다. 이 대조에는 반증 검증 단계가 없었으므로, 고치기 전에 인용한 원본 값과 native 값을 직접 열어 확인합니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/` 를 뜻합니다. 줄 번호는 `aae96cd8` 기준입니다.

## editorWidgets-3: 문제 hover — 오류·경고 위에 마우스를 올렸을 때의 창

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/hover/browser/markerHoverParticipant.js:180): 문제 문구와 형식 정보가 hover 한 개에 함께 나옴. 아래에 View Problem 과 Quick Fix... 단추 줄(12px, 줄 높이 22). 출처(코드)는 문구 바로 뒤에 농도 0.6, 왼쪽 6px. 관련 정보 줄도 있음
- native(native/taide-native-ui/src/editor-diagnostics.rs:121): 문서 hover 와 별개인 egui Tooltip. 문구와 출처만 두 줄로 나누어 그리고 단추 줄이 없음(View Problem, Quick Fix... 문자열이 native 소스에 없음). 여백 8px 네 방향, 최대 폭 500
- 보이는 차이: 오류에 마우스를 올려도 빠른 수정과 문제 보기를 누를 수 없습니다. 형식 정보가 있으면 창이 두 개로 따로 뜹니다.
- 수정 제안: editor-diagnostics.rs 의 툴팁을 없애고 editor-documentation.rs 의 hover 에 문제 구역을 넣습니다. 문구 뒤에 6px 띄워 출처를 농도 0.6 으로 같은 줄에 그리고, 아래에 배경 editor.widgetBackground 인 단추 줄(View Problem, Quick Fix..., 글자 12px, 줄 높이 22, 좌우 8, 간격 16, 색 terminal.linkForeground)을 둡니다. 기존 문제 이동과 빠른 수정 명령에 연결합니다. 읽기 전용이면 Quick Fix 를 빼고, 고칠 것이 없으면 No quick fixes available 을 보입니다.

## editorMarks-8: 힌트 문제가 있는 편집기 — 힌트 표시 점 세 개

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/widget/codeEditor/codeEditorWidget.js:1870): 반지름 1px 점의 중심 x 1, 5, 9, 줄 바닥에서 2px 위. 여러 줄에 걸친 힌트도 첫 줄의 두 글자에만 그림(markerDecorationsService.js _createDecorationRange)
- native(native/taide-native-ui/src/editor-diagnostics.rs:10): HINT_DOT_SPACING 2.0이라 중심 x 1, 3, 5, 줄 바닥에서 1.5px 위. 힌트가 걸친 모든 줄에 그림
- 보이는 차이: 쓰지 않는 변수 같은 힌트의 점 세 개가 서로 붙어 약 6px짜리 짧은 밑줄처럼 보입니다. 여러 줄 힌트는 줄마다 표시됩니다.
- 수정 제안: editor-diagnostics.rs의 HINT_DOT_SPACING을 4.0, HINT_BOTTOM_OFFSET을 2.0으로 바꿉니다. 힌트는 marker 시작이 있는 행에서만 그립니다.

## editorWidgets-4: 편집기 우클릭 메뉴 — 메뉴의 행 높이, 글자, 여백, 모서리, 그림자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/menu/menu.js:1022): 행 24px, 글자 13px, 글자 좌우 여백 26px(2em) + 행 바깥 여백 4px, 최소 폭 160, 단축키 13px 농도 0.7, 구분선 위아래 5px, 모서리 0(변수가 정의되지 않음), 그림자 0 0 12px app.shadow
- native(native/taide-native-ui/src/ui-menu.rs:23): 공용 메뉴 값: 행 32px, 글자 14px, 좌우 여백 8px + 4px, 최소 폭 128, 단축키 12px, 구분선 위아래 4px, 모서리 6, 그림자 0 2 8
- 보이는 차이: 편집기 우클릭 메뉴가 원본보다 행마다 8px 높고 글자가 큽니다. 14개 항목이면 약 110px 더 길고, 왼쪽 들여쓰기는 18px 좁으며 모서리가 둥급니다.
- 수정 제안: editor-context-menu-widget.rs 에 편집기 메뉴 전용 모양을 둡니다. 행 24, 글자 13, 행 바깥 여백 4, 글자 좌우 26, 최소 폭 160, 단축키 13 농도 0.7, 구분선 위아래 5, 모서리 0, 그림자 offset 0 blur 12. 탭·탐색기 메뉴의 ui-menu.rs 값은 그대로 둡니다. 원본도 두 메뉴의 모양이 다릅니다.

## editorWidgets-8: 제안 목록 — 목록 상자의 모서리와 그림자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/suggest/browser/media/suggest.css:13): 모서리 0, 그림자 없음(정의되지 않은 변수), 테두리 1px editor.widgetBorder
- native(native/taide-native-ui/src/editor-completion.rs:1444): 모서리 6, popup_shadow 그림자. 선택 행은 직각으로 채워 첫 행과 끝 행에서 둥근 모서리와 어긋남
- 보이는 차이: 제안 목록이 둥근 상자에 그림자가 진 모양입니다. 원본은 직각이고 그림자가 없습니다.
- 수정 제안: editor-completion.rs 의 CORNER_RADIUS 를 0 으로 하고 .shadow 를 지웁니다.

## editorWidgets-9: 제안 목록 — 마우스를 올린 행의 배경

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 state
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/list/listWidget.js:757): 선택되지 않은 행에 마우스를 올리면 list.hoverBackground 로 칠함
- native(native/taide-native-ui/src/editor-completion.rs:1504): selected 인 행만 칠하고 hover 배경이 없음
- 보이는 차이: 제안 목록에서 마우스를 움직여도 어느 행 위에 있는지 표시되지 않습니다.
- 수정 제안: editor-completion.rs 의 Colors 에 hover_background(list.hoverBackground)를 더하고, 선택되지 않은 행의 response.hovered() 일 때 칠합니다.

## editorWidgets-10: 제안 목록 — 종류 아이콘과 이름의 왼쪽 자리, 오른쪽 설명 끝

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/suggest/browser/media/suggest.css:129): 왼쪽 여백 2, 아이콘 16, 간격 4. 아이콘 중심 10px, 글자 시작 22px. 행 오른쪽 여백 10px(109줄)
- native(native/taide-native-ui/src/editor-completion.rs:1545): 아이콘 중심 4 + 11 = 15px, 글자 시작 22 + 4 = 26px(1598줄). 오른쪽 여백 4px
- 보이는 차이: 아이콘이 5px, 이름이 4px 오른쪽에서 시작하고 오른쪽 설명은 테두리에 6px 더 붙습니다.
- 수정 제안: editor-completion.rs 에서 아이콘 중심을 rect.left() + 10, 글자 시작을 rect.left() + 22 로 하고 오른쪽 여백을 10 으로 바꿉니다. 이름과 설명의 최대 폭 계산도 같은 값으로 고칩니다.

## editorWidgets-24: 제안 설명 칸 — 종류 줄의 농도와 닫기 아이콘

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/suggest/browser/media/suggest.css:395): 종류 줄 농도 0.7, 문서가 함께 있으면 아래 여백 12px. 닫기 아이콘 14px, 위 6·오른쪽 2
- native(native/taide-native-ui/src/editor-completion.rs:1794): 종류 줄을 농도 1.0 으로 그리고 아래 12px 여백이 없음. 닫기 아이콘 16px, 위 1·오른쪽 1(1826줄)
- 보이는 차이: 설명 칸 첫 줄이 문서 글자와 같은 밝기로 붙어 보이고 닫기 아이콘이 조금 큽니다.
- 수정 제안: editor-completion.rs 의 detail 글자를 foreground.gamma_multiply(0.7) 로 하고 문서가 있으면 아래에 12px 을 띄웁니다. 닫기 아이콘은 14px, 위 6·오른쪽 2 로 옮깁니다.

## editorWidgets-11: 코드 동작 메뉴 — 상자, 행 아이콘, 머리글, 글자 굵기, 색

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 icon
- 원본(node_modules/monaco-editor/esm/vs/platform/actionWidget/browser/actionList.js:131): 아이콘이 없는 묶음(Quick Fix, More Actions...)의 행에 노란 전구를 그림. 아이콘 12px(actionWidget.css 135). 행 글자는 보통 굵기 13px. 머리글 11px 굵기 500, 색 panel.sectionHeader. 테두리 editor.widgetBorder, 선택 배경 list.hoverBackground, 모서리와 행 모서리 0, 그림자 없음
- native(native/taide-native-ui/src/editor-code-actions.rs:207): QuickFix 와 Other 는 아이콘이 None 이라 빈칸. 아이콘 16px. 행 글자 medium(581줄). 머리글 semibold, 색 app.foreground. 테두리 menu.border(863줄), 선택 배경 menu.itemHover(860줄). 모서리 8, 행 모서리 4, 그림자 0 4 8
- 보이는 차이: 빠른 수정 메뉴의 각 행 앞에 있어야 할 노란 전구가 없고 빈칸만 보입니다. 상자가 둥글고 글자가 굵으며, catppuccin-mocha 에서는 선택 행이 원본(#31324480)보다 밝은 회색(#585b70)입니다.
- 수정 제안: editor-code-actions.rs 에서 QuickFix·Other 에 U+EA61 을 colors.lightbulb 색으로 그리고 ICON_SIZE 를 메뉴 행에서 12 로 합니다(본문 전구는 16 유지). 행 글자는 보통 굵기, 머리글은 medium 에 panel.sectionHeader, border 는 editor.widgetBorder, selected_background 와 hover_background 는 list.hoverBackground, CORNER_RADIUS 와 ROW_RADIUS 는 0, 그림자는 지웁니다.

## editorWidgets-12: hover 문서 — 상자의 모서리, 그림자, 안쪽 여백

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/hover/hoverWidget.css:30): 안쪽 여백 위아래 4px, 좌우 8px. 모서리 0, 그림자 없음(contrib/hover/browser/hover.css 25, 28 의 정의되지 않은 변수)
- native(native/taide-native-ui/src/editor-documentation.rs:882): 모서리 6, 네 방향 여백 5, popup_shadow 그림자
- 보이는 차이: hover 상자가 둥글고 그림자가 있으며, 글자가 왼쪽 테두리에 3px 더 붙습니다.
- 수정 제안: editor-documentation.rs 의 CORNER_RADIUS 를 0 으로 하고 그림자를 지웁니다. hover 의 inner_margin 은 Margin::symmetric(8, 4), 서명은 symmetric(5, 4) 로 나누고 frame_padding 계산을 축마다 따로 합니다.

## editorWidgets-13: hover 문서 — 구역마다 나오는 복사 단추

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/hover/browser/contentHoverRendered.js:233): 구역에 마우스를 올리면 오른쪽 위 4px 자리에 16px 복사 아이콘이 나오고, 누르면 그 구역 내용을 복사함. 구역 오른쪽 여백 20px(hover.css 46)
- native(native/taide-native-ui/src/editor-documentation.rs:905): 구역을 markup::show 로 그리기만 하고 복사 단추와 오른쪽 20px 여백이 없음
- 보이는 차이: hover 안에서 내용을 한 번에 복사하는 단추가 보이지 않습니다. 글자를 끌어 복사하는 것은 됩니다.
- 수정 제안: editor-documentation.rs 의 구역마다 오른쪽에 20px 을 비우고, 구역 hover 때 오른쪽 위 4px 에 codicon copy 16px 단추(여백 2/4, 모서리 3, hover 배경 list.hoverBackground, 툴팁 Copy)를 그려 구역의 원문을 복사합니다.

## editorWidgets-14: 서명 도움말 — 여러 서명일 때의 개수 문구와 상자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 text
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/parameterHints/browser/parameterHintsWidget.js:199): 1/3 처럼 현재/전체. 전체가 두 자리면 01/12. 고정폭 글꼴, 높이 12px. 화살표는 16x16 codicon. 상자 모서리 0, 그림자 없음
- native(native/taide-native-ui/src/editor-documentation.rs:974): 현재 번호만 1 로 표시. 비례 글꼴, 화살표 칸 22x22 에 선으로 그린 화살표. 상자 모서리 6 과 그림자
- 보이는 차이: 서명이 몇 개인지 알 수 없습니다. 원본의 1/3 자리에 1 만 보입니다.
- 수정 제안: editor-documentation.rs 974줄을 전체 자릿수에 맞춰 0 을 채운 현재/전체 형식으로 바꾸고 고정폭 글꼴, 줄 높이 12 로 그립니다. BUTTON_SIZE 를 16 으로 하고 codicon chevron 을 씁니다. 모서리와 그림자는 editorWidgets-12 와 함께 고칩니다.

## editorWidgets-15: 이름 바꾸기 입력 — 바깥 상자와 초점 테두리

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 state
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/rename/browser/renameWidget.js:657): 바깥 상자(배경 editor.widgetBackground, 1px editor.widgetBorder, 모서리 4, 그림자 0 0 8px 2px) 안에 입력 칸(배경 input.background, 1px input.border, 여백 3, 모서리 4, 폭 100% - 8px). 입력에 초점이 있으면 1px app.focusBorder
- native(native/taide-native-ui/src/editor-rename.rs:222): 상자 하나뿐(배경 input.background, 1px input.border, 모서리 4, 여백 3, 그림자 0 2 8). 초점 테두리 없음
- 보이는 차이: F2 를 누르면 원본은 초점 색 테두리가 있는 입력 칸이 뜨는데, native 는 어두운 테두리뿐이라 입력 상태가 눈에 덜 띕니다.
- 수정 제안: editor-rename.rs 의 Colors 에 widget_background, widget_border, focus 를 더합니다. 바깥 Frame 은 widget 색과 그림자(offset 0, blur 8, spread 2), 안쪽 Frame 은 input.background 에 1px focus 테두리, 여백 3, 모서리 4, 오른쪽 8px 여유로 그립니다.

## editorWidgets-16: 참조·정의 peek — 바깥 테두리, 가운데 분할선, 제목 아래 선

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/gotoSymbol/browser/peek/referencesWidget.css:8): app.accent 1px 선은 위와 아래, 제목과 본문 사이(peekViewWidget.css 75)에만 있음. 좌우 테두리 없음. 미리보기와 목록 사이에는 선이 없음(SplitView 에 separatorBorder 를 주지 않음)
- native(native/taide-native-ui/src/editor-locations.rs:777): 네 변 모두 accent 1px 테두리, 미리보기와 목록 사이에 accent 세로선(970줄). 제목 아래 선은 없음
- 보이는 차이: peek 좌우와 가운데에 원본에 없는 파란 세로선이 보이고, 제목 아래 파란 가로선은 없습니다.
- 수정 제안: editor-locations.rs 의 rect_stroke 를 위·아래 가로선 두 개로 바꾸고 970줄의 세로선을 지웁니다. header.bottom() 에 1px colors.border 가로선을 그리고 body 를 그 아래에서 시작합니다.

## editorWidgets-17: 참조·정의 peek — 제목 줄 글자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 typography
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/peekView/browser/media/peekViewWidget.css:21): 왼쪽 여백 20px, 파일 이름 13px, 폴더 11.7px(0.9em)이고 앞 간격 약 6px, 그 뒤에 '- References (3)' 처럼 붙임표와 좌우 0.3em 여백
- native(native/taide-native-ui/src/editor-locations.rs:860): 왼쪽 여백 8px. 이름·폴더·개수 모두 편집기 글자 크기, 빈칸 두 개와 네 개로 띄우고 붙임표 없음
- 보이는 차이: 제목이 12px 왼쪽에서 시작하고, 폴더 경로가 이름과 같은 크기이며, 개수 앞의 붙임표가 없습니다.
- 수정 제안: editor-locations.rs 의 제목 LayoutJob 을 이름 13px, 폴더 11.7px(앞 간격 5.85), ' - ' 와 개수 13px(좌우 3.9) 세 조각으로 나누고, 875·876·892줄의 왼쪽 시작을 header.left() + 20 으로 바꿉니다.

## editorWidgets-18: 참조·정의 peek — 파일 묶음 행

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/gotoSymbol/browser/peek/referencesTree.js:103): 펼침 화살표, 파일 이름, 흐린 폴더 경로, 오른쪽 끝(여백 12px)의 둥근 개수 배지(11px, 여백 3/5, 모서리 11)
- native(native/taide-native-ui/src/editor-locations.rs:1018): '이름 (개수)' 글자 한 줄. 화살표, 폴더 경로, 배지가 없음
- 보이는 차이: 여러 파일의 참조를 볼 때 접고 펼 수 있다는 표시가 없고, 이름이 같은 파일은 폴더로 구별할 수 없습니다.
- 수정 제안: editor-locations.rs 의 묶음 행에 접힘 상태에 따른 chevron(codicon 16px), 이름, provider.file_description 의 흐린 경로, 오른쪽 12px 안쪽의 개수 배지(배경 appSidebar.badge, 글자 button.primaryForeground)를 그립니다.

## editorWidgets-19: 참조·정의 peek — 참조 행의 글꼴과 hover 배경

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 typography
- 원본(node_modules/monaco-editor/esm/vs/editor/standalone/browser/standalone-tokens.css:9): 목록 글꼴을 따로 정하지 않아 화면 글꼴(system-ui, body 13px)을 물려받음. 글자색 panel.sectionHeader. 마우스를 올린 행은 list.hoverBackground
- native(native/taide-native-ui/src/editor-locations.rs:1138): frame.font = 편집기 고정폭 글꼴과 편집기 글자 크기. 선택 행만 칠하고(1134줄) hover 배경 없음
- 보이는 차이: 참조 목록이 고정폭 글꼴로 크게 보여 한 행에 들어가는 글자가 적고, 마우스를 올려도 행이 표시되지 않습니다.
- 수정 제안: editor-locations.rs 의 행 글꼴을 FontId::proportional(13.0) 으로 바꾸고, 선택되지 않은 행의 response.hovered() 때 list.hoverBackground 를 칠합니다. 참조 행의 글자색은 colors.detail 입니다.

## editorWidgets-22: 편집기 우클릭 메뉴 — Command Palette 항목

- 판정: 대조만 함(반증 검증 없음), 대조자도 확신하지 못함, 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/standalone/browser/quickAccess/standaloneCommandsQuickAccess.js:66): 메뉴 맨 아래 z_commands 묶음에 Command Palette(F1)를 등록. 원본 앱 소스에 이 항목을 빼는 코드가 없음
- native(native/taide-native-ui/src/editor-context-menu.rs:212): 마지막 묶음이 9_terminal(Run Selected Text in Terminal)이고 Command Palette 항목이 없음
- 보이는 차이: 편집기 우클릭 메뉴 맨 아래의 명령 팔레트 항목과 그 위 구분선이 없습니다.
- 수정 제안: 원본 화면 캡처가 없어 등록 코드로만 확인했습니다. 넣는다면 editor-context-menu.rs 끝에 z_commands 묶음을 더해 앱 명령 팔레트를 엽니다. 2026-08-13 계약은 팔레트 중복을 피하려고 이 명령을 노출 목록에서 뺐으므로, 넣지 않으려면 원본과 다른 점으로 기록합니다.

## editorWidgets-23: 줄 이동 — Go to Line/Column 화면과 입력 중 미리 이동

- 판정: 대조만 함(반증 검증 없음), 대조자도 확신하지 못함, 두드러짐 medium, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/quickAccess/browser/gotoLineQuickAccess.js:158): 편집기 위쪽에 Monaco 입력창이 뜨고 'Type a line number to go to (from 1 to N).' 을 보임. 숫자를 입력하는 동안 편집기가 그 줄로 미리 이동함
- native(native/taide-native-ui/src/command-registry.rs:539): 앱 명령 팔레트를 ':' 모드로 엶. 줄 이동은 항목을 실행할 때의 RevealLine 하나뿐이고 입력 중 미리 이동하는 코드를 찾지 못함
- 보이는 차이: 편집기 위의 작은 입력창 대신 화면 가운데의 앱 팔레트가 뜨고, 숫자를 입력하는 동안 편집기가 움직이지 않으며, 줄 수 안내가 없습니다.
- 수정 제안: command-palette.rs 의 줄 모드에서 값이 바뀔 때마다 대상 줄을 화면 가운데로 보이고 취소하면 원래 자리로 되돌립니다. 빈 입력에는 1~N 범위 안내를 둡니다. 별도 입력창까지 되살릴지는 사용자가 정할 일입니다. 미리 이동이 없는지는 rg 로 확인한 범위이며 실행해 보지 않았습니다.
