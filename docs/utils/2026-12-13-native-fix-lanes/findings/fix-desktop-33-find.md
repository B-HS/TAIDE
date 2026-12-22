# fix-desktop-33-find 가 고칠 화면 차이 전문

2026-12-22 편집기 재대조(`docs/utils/2026-12-22-native-editor-parity-audit.js`, 요약 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 13건입니다. 이 대조에는 반증 검증 단계가 없었으므로, 고치기 전에 인용한 원본 값과 native 값을 직접 열어 확인합니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/` 를 뜻합니다. 줄 번호는 `aae96cd8` 기준입니다.

## editorWidgets-1: 찾기·바꾸기 창 — 창의 가로 위치와 폭 단계

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/overlayWidgets/overlayWidgets.js:122): 오른쪽 여백 = 2 x 14 + minimap 폭. 캡처에서 창은 x 833~1252, minimap 폭 120 이라 오른쪽 여백 148px. 최대 폭과 좁은 폭 단계(findWidget.js 591~610)도 minimap 폭을 뺌
- native(native/taide-native-ui/src/editor-find-widget.rs:750): bounds.right() - 28 - width. 캡처에서 창은 x 953~1372, 오른쪽 여백 28px. 723~726줄의 max_width·narrow·reduced 와 is_collapsed 도 minimap 폭을 빼지 않음
- 보이는 차이: 찾기 창이 원본보다 120px 오른쪽에 있어 minimap 을 덮습니다. 좁은 분할에서는 개수 문구와 단추가 줄어드는 시점도 다릅니다.
- 수정 제안: editor-find-widget.rs 의 paint 에 minimap 폭을 넘깁니다. x 는 bounds.right() - 28 - minimap - width, max_width 는 bounds.width() - 28 - minimap - 15 로 하고, narrow·reduced·collapsed 기준에도 minimap 폭을 더합니다. minimap 이 꺼져 있으면 0 입니다.

## editorWidgets-2: 찾기·바꾸기 창 — Find·Replace 입력 글자의 자리

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/inputbox/inputBox.css:21): 왼쪽 여백 6px + 테두리 1px = 입력 칸에서 7px(캡처: 칸 x 860, 글자 x 867). 위아래 여백은 findWidget.css 에서 2px, 줄 높이 19px 이라 25px 칸의 세로 가운데
- native(native/taide-native-ui/src/editor-find-widget.rs:1302): .frame(Frame::NONE) 뒤의 .margin(4, 1) 이 적용되지 않음. native/vendor/egui-input/src/widgets/text_edit/builder.rs 713줄이 frame 이 있으면 margin 을 버림. 캡처 JSON: 칸 왼쪽 위와 글자 왼쪽 위가 모두 (975, 108), 글자 높이 15px
- 보이는 차이: 입력 글자와 커서가 입력 칸 왼쪽 위 모서리에 붙어 테두리와 겹쳐 보입니다.
- 수정 제안: text_input 에서 .margin 을 지우고 .frame(Frame::NONE.inner_margin(Margin { left: 7, right: 6, top: 3, bottom: 3 })) 를 씁니다. 글자 줄 높이를 19px 로 맞추고 한 줄일 때 vertical_align(Center) 로 둡니다. ui·app 소스에서 frame(NONE) 과 margin 을 함께 쓰는 다른 곳은 모두 margin 이 0 이라 고칠 것이 없습니다.

## editorMarks-1: 찾기 창을 열었을 때의 편집기 — 본문의 세로 위치

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.js:546): 첫 줄 위에 찾기 창 높이만큼 빈 구역을 넣고 scrollTop도 같은 만큼 더함. 본문은 화면에서 움직이지 않고 찾기 창이 본문 위에 겹침. 캡처에서 1행 y 107 그대로
- native(native/taide-native-app/src/domains/editor.rs:7442): ui.allocate_space로 찾기 창 높이 + 4px를 편집기 위에 떼어 둠. 캡처에서 1행이 y 109에서 178로 내려가고 편집기 높이도 그만큼 줄어듦
- 보이는 차이: ⌘F를 누르면 본문 전체가 약 70px 아래로 내려가고 닫으면 다시 올라옵니다. 원본은 보고 있던 줄이 제자리에 있습니다. 바꾸기 줄을 펼칠 때도 같습니다.
- 수정 제안: domains/editor.rs 7441-7443의 allocate_space를 없애고 찾기 창을 편집기 위에 겹쳐 그립니다. 편집기에는 SurfaceExtras.zones에 after_line None, height = reserved_height인 구역을 넣고, 구역이 생기거나 높이가 바뀐 만큼 scroll.y를 더하고 닫을 때 뺍니다. 선택이 찾기 창 뒤에 가려지거나 여러 줄이면 원본(findWidget.js 444-468)처럼 더하지 않습니다. editor-locations.rs 1815-1819도 같은 방식입니다. 찾기 창 위치를 고치는 editorWidgets 항목과 함께 고쳐야 합니다.

## editorWidgets-5: 찾기·바꾸기 창 — 창 모서리와 그림자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.css:21): 모서리와 그림자가 --vscode-cornerRadius-large, --vscode-shadow-lg 인데 monaco 패키지와 앱 CSS 어디에도 정의가 없어 모서리 0, 그림자 없음. 캡처에서도 네 모서리가 직각
- native(native/taide-native-ui/src/editor-find-widget.rs:773): window_corner_radius = 8, 그림자 0 2 8 (760~768줄). 왼쪽 파란 막대도 1242줄 paint_resize_bar 에서 둥글게 잘림
- 보이는 차이: 찾기 창의 네 모서리가 둥글고 둘레에 그림자가 보입니다. 왼쪽 파란 막대의 위아래 끝도 휘어 보입니다.
- 수정 제안: editor-find-widget.rs 의 rect, paint_resize_bar 모서리를 0 으로 하고 그림자를 지웁니다.

## editorWidgets-6: 찾기·바꾸기 창 — 단추 크기와 간격, 개수 문구 정렬, 닫기·펼치기 단추 자리

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.css:127): 단추 16x16(Tailwind 의 border-box 로 padding 포함), 왼쪽 여백 3 이라 간격 19px. 캡처의 중심: 이전 1171, 다음 1190, 선택 영역 1212(22x22). 개수 문구는 69px 칸의 왼쪽 정렬(입력 칸 끝 + 5). 닫기 중심은 창 오른쪽에서 13px, 창 위에서 14px 이고 다른 단추보다 2.5px 위. 펼치기 단추는 왼쪽 5·위아래 4 여백, 중심이 창 왼쪽에서 15px. 토글 20x20, 간격 22. 입력 칸 폭 228, 두 줄 사이 3px
- native(native/taide-native-ui/src/editor-find-widget.rs:797): 단추 모두 22x22, 간격 25px(중심 1282, 1307, 1332). 개수 문구는 69px 칸의 가운데 정렬(입력 칸 끝 + 9). 닫기 중심은 오른쪽에서 15px, 다른 단추와 같은 높이. 펼치기 중심은 왼쪽에서 9px. 토글 22x22, 간격 23. 입력 칸 폭 224, 두 줄 사이 4px
- 보이는 차이: 단추 사이가 넓게 벌어지고, 펼치기 화살표가 파란 막대에 붙으며, 1 of 5 같은 짧은 문구가 칸 가운데로 밀립니다. hover 배경도 6px 큽니다.
- 수정 제안: editor-find-widget.rs 에서 이전·다음·바꾸기·모두 바꾸기·닫기를 16x16, 간격 3 으로 하고 선택 영역 단추만 앞 간격 2 의 22x22 로 둡니다. 개수 문구는 입력 칸 끝 + 5 에서 왼쪽 정렬, 닫기는 오른쪽 안쪽 4·위 안쪽 5, 펼치기는 왼쪽 안쪽 5·위아래 4 여백의 폭 18, 토글은 20x20·간격 2·오른쪽 안쪽 2, 둘째 줄은 첫 줄 아래 3px 로 바꿉니다. 단추 모서리는 5, 토글 모서리는 3 입니다.

## editorWidgets-7: 찾기·바꾸기 창 — 입력 칸 테두리와 초점 테두리의 모서리

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/inputbox/inputBox.css:11): 모서리 4px, 테두리 1px input.border, 초점일 때 1px app.focusBorder 가 같은 모서리 4px 를 따라감
- native(native/taide-native-ui/src/editor-find-widget.rs:1271): 모서리에 BORDER_WIDTH = 1 을 넘김. 초점 테두리와 오류 테두리도 1
- 보이는 차이: 입력 칸과 파란 초점 테두리가 직각으로 보입니다. 원본은 모서리가 둥급니다.
- 수정 제안: editor-find-widget.rs 에 INPUT_RADIUS = 4 를 두고 text_input 의 배경·테두리·초점 테두리와 오류 테두리에 씁니다.

## editorWidgets-20: 찾기·바꾸기 창 — 선택 영역에서 찾기 단추의 비활성 상태

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 state
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.js:386): 편집기에 선택이 없고 켜져 있지도 않으면 비활성: 농도 0.4, 누를 수 없음(toggle.css). 캡처에서도 흐리게 보임
- native(native/taide-native-ui/src/editor-find-widget.rs:1049): enabled 인자가 항상 true. 캡처 JSON 의 색 #cdd6f4ff
- 보이는 차이: 선택이 없는데도 단추가 밝게 보이고 눌리는 것처럼 보입니다. 찾기 창을 열면 바로 보입니다.
- 수정 제안: editor-find-widget.rs 의 scope 단추 enabled 에 (primary.anchor != primary.head || !find.scopes().is_empty()) 를 넘기고, 비활성 농도는 0.4 로 합니다.

## editorWidgets-21: 찾기·바꾸기 창 — 단추 툴팁의 단축키

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 text
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.js:857): 이름 뒤에 지정된 단축키를 괄호로 붙임(Previous Match, Next Match, Find in Selection, Close, Replace, Replace All, 토글 3개)
- native(native/taide-native-ui/src/editor-find-widget.rs:1379): on_hover_text(label) 로 이름만 표시
- 보이는 차이: 찾기 창 단추에 마우스를 올려도 단축키를 볼 수 없습니다.
- 수정 제안: editor-find-widget.rs 의 paint 에 FindCommand 별 단축키 표기를 받는 함수를 넘기고, 있으면 툴팁을 '이름 (단축키)' 로 만듭니다. 접근성 이름은 지금처럼 이름만 둡니다.

## editorWidgets-25: 찾기·바꾸기 창 — 비활성 단추의 색

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.css:175): disabledForeground. 앱 테마가 바꾸지 않아 Monaco 기본값인 어두운 테마 #cccccc80, 밝은 테마 #61616180. 캡처에서도 회색
- native(native/taide-native-ui/src/editor-find-widget.rs:39): editor.foreground 의 농도 0.5. 캡처 JSON #cdd5f380 으로 푸른빛
- 보이는 차이: 비활성 화살표와 바꾸기 단추가 회색이 아니라 푸른빛을 띱니다.
- 수정 제안: editor-find-widget.rs 의 FindAppearance 에 disabled 를 더해 editor-code-actions.rs 의 DISABLED_DARK·DISABLED_LIGHT 와 같은 값을 넣고 비활성 단추에 씁니다.

## editorWidgets-26: 찾기 옵션 작은 창 — 찾기 창을 닫은 채 옵션을 바꿀 때 나오는 세 단추

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findOptionsWidget.css:6): 직각 상자, 안쪽 여백 없음, 그림자 없음, 20x20 단추에 왼쪽 여백 2. 오른쪽 여백 28 + minimap 폭
- native(native/taide-native-ui/src/editor-find-widget.rs:620): 모서리 8, 안쪽 여백 4, 그림자, 22x22 단추. 오른쪽 여백 28 이라 minimap 을 덮음
- 보이는 차이: 단축키로 옵션을 바꿀 때 잠깐 뜨는 작은 창이 120px 오른쪽에, 더 크고 둥글게 나옵니다.
- 수정 제안: editor-find-widget.rs 612~640줄에서 minimap 폭을 빼고, 크기를 66x20(단추 20, 왼쪽 여백 2), 모서리 0, 그림자 없음으로 바꿉니다.

## editorWidgets-27: 찾기·바꾸기 창 — 여닫을 때의 움직임

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findWidget.css:13): 200ms 동안 위에서 내려오고 위로 올라감(transform 200ms linear). 동작 줄이기에서는 0ms
- native(native/taide-native-ui/src/editor-find-widget.rs:607): 보임 여부에 따라 바로 그리거나 그리지 않음
- 보이는 차이: 찾기 창이 미끄러져 내려오지 않고 한 번에 나타났다가 사라집니다.
- 수정 제안: editor-find-widget.rs 에서 visible 값을 200ms 선형으로 움직여 세로 위치를 -(높이 + 10) 에서 0 으로 옮기고 편집기 영역으로 자릅니다. 동작 줄이기 설정이면 바로 그립니다.

## editorMarks-7: 찾기에서 일치 항목으로 옮겼을 때 — 현재 일치가 있는 줄 전체의 강조

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findDecorations.js:298): 현재 일치의 줄 전체에 rangeHighlight 바탕. editor.rangeHighlightBackground 어두움 #ffffff0b, 밝음 #fdff0033. TAIDE 테마가 이 키를 덮어쓰지 않아 기본값이 쓰임
- native(native/taide-native-ui/src/editor-find.rs:655): 현재 일치 글자 범위의 바탕(current)만 만들고 줄 전체 강조는 없음
- 보이는 차이: Enter나 F3으로 다음 일치로 갈 때 원본은 그 줄 전체에 옅은 띠가 생깁니다. 밝은 테마에서는 노란 띠라 눈에 띕니다. native는 글자 자리만 칠해져 줄을 찾기 어렵습니다.
- 수정 제안: editor-find.rs decorations에서 현재 일치가 있으면 그 범위에 DecorationKind::LineBackground를 하나 더 만들어 MATCH_LAYER보다 아래에 둡니다. 색은 FindAppearance에 range 항목을 더해 어두움 [255,255,255,11], 밝음 [253,255,0,51]로 둡니다. 일치가 다음 줄 1열에서 끝나면 앞줄까지만 칠합니다.

## editorMarks-17: 찾기에서 일치 항목으로 옮겼을 때(반투명 색 테마) — 현재 일치의 바탕색

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/find/browser/findDecorations.js:113): 현재 일치는 장식을 바꿔 끼우므로 editor.findMatch 한 겹만 칠함
- native(native/taide-native-ui/src/editor-find.rs:643): 모든 일치에 findMatchHighlight를 칠하고 현재 일치에는 findMatch를 그 위에 한 번 더 칠함
- 보이는 차이: 두 색이 반투명한 테마에서 현재 일치가 원본보다 진합니다. 예: github-dark는 #ffd33d의 농도가 27% 대신 약 36%입니다. 기본 테마는 불투명한 색이라 차이가 없습니다.
- 수정 제안: editor-find.rs decorations에서 matches를 만들 때 현재 일치와 범위가 같은 항목을 뺍니다.
