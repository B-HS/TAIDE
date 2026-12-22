# fix-desktop-31-terminal 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 7건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## terminalPreview-6: 터미널 본문 — 상자 그리기·블록·powerline 글자(─ │ ╭ ╰ █ ▌ 등)

- 판정: 미정, 두드러짐 medium, 종류 icon
- 원본(node_modules/@xterm/addon-webgl/src/TextureAtlas.ts:516): customGlyphs 기본 true(OptionsService.ts 19행). CustomGlyphs.ts 402-435행이 글꼴 대신 셀 크기에 맞춘 도형으로 그려 이웃 칸과 이어집니다.
- native(native/taide-native-app/src/terminal_surface.rs:5040): 모든 글자를 글꼴 글리프로 칸마다 그립니다(paint_cell_text). 상자 그리기 글자의 예외 처리가 없습니다.
- 보이는 차이: Claude Code의 입력 상자, tmux·표 테두리, 진행 막대에서 칸 경계에 옅은 이음새가 생기거나 선 굵기와 모서리 모양이 원본과 다를 수 있습니다. 그리는 경로가 다른 것은 양쪽 코드로 확인했고, 이음새의 크기는 글꼴마다 달라 실제 화면으로 확인하지 못했습니다.
- 수정 제안: U+2500-259F와 powerline 범위(U+E0A0-E0D4)를 paint 단계에서 셀 Rect 기준 도형으로 그립니다. 물리 픽셀에 맞춰 칸 끝까지 채우고, 블록 글자는 8등분 사각형으로 그립니다. 커서 블록 안 글자(5145행)에도 같은 함수를 씁니다.
- 검증 근거: xterm customGlyphs 기본 true이고 native paint_cell_text는 모든 글자를 글꼴로 그리는 것은 확인했습니다. 이음새나 모양 차이가 실제로 보이는지는 글꼴에 달려 있어 코드로 정할 수 없습니다.
- 검증자의 정정(수정 제안보다 우선): 화면 확인이 필요합니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-13: 터미널 본문 — 배경색이 있는 칸이나 반전된 칸을 선택했을 때

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(node_modules/@xterm/addon-webgl/src/CellColorResolver.ts:83): 칸에 배경색이 있거나 반전이면 원래 배경에 선택색을 50%(0x80) 섞습니다(83-117행).
- native(native/taide-native-app/src/terminal_surface.rs:5017): 배경 위에 terminal.selection을 그대로 덮습니다(5017-5025행). 내장 테마는 대부분 불투명 색입니다.
- 보이는 차이: diff 줄이나 상태 줄처럼 배경이 있는 글을 끌어 선택하면 원래 배경색이 사라집니다. 반전된 글은 어두운 글자가 어두운 선택색 위에 놓여 읽기 어렵습니다(catppuccin-mocha: 글자는 배경색, 선택색 #585b70).
- 수정 제안: 선택된 칸의 배경이 기본값이 아니거나 INVERSE면 배경과 선택색(배경에 섞은 불투명 값)을 반씩 섞은 색을 칠합니다. 기본 배경 칸은 지금처럼 둡니다.
- 검증 근거: CellColorResolver는 배경색·반전 칸에 선택색을 50% 섞고, native 5017-5025는 선택색을 그대로 덮습니다. 내장 테마 47개 중 37개(기본 taide-dark 포함)가 불투명 선택색입니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-14: 터미널 본문 — OSC 8 링크 글자의 상시 밑줄

- 판정: 확인, 두드러짐 medium, 종류 missing
- 원본(node_modules/@xterm/xterm/src/common/buffer/AttributeData.ts:152): 링크 id가 있으면 밑줄 종류가 항상 DASHED이고 isUnderline도 참입니다(38-43, 152-156행). 마우스를 올리지 않아도 점선이 보입니다.
- native(native/taide-native-app/src/terminal_surface.rs:5047): 셀 flag의 ALL_UNDERLINES만 봅니다. cell.hyperlink()는 hover 판정(terminal_links.rs 279행)에만 씁니다.
- 보이는 차이: 하이퍼링크를 내보내는 CLI(파일·PR 링크 등)의 글자가 보통 글자처럼 보여, 누를 수 있는지 마우스를 올려야 압니다.
- 수정 제안: paint에서 cell.hyperlink()가 있으면 밑줄 종류를 DASHED_UNDERLINE으로 보고 paint_underline을 부릅니다.
- 검증 근거: AttributeData.underlineStyle은 urlId가 있으면 DASHED이고 isUnderline도 참입니다. native paint는 ALL_UNDERLINES만 봅니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-22: 터미널 본문 — 막대·밑줄 커서와 링크 hover 밑줄의 자리

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(node_modules/@xterm/addon-webgl/src/RectangleRenderer.ts:256): 막대 커서는 칸 왼쪽 끝에서 안쪽으로 1px, 밑줄 커서는 칸 아래 1px 안쪽입니다(256-281행). 링크 밑줄도 칸 안쪽입니다(BaseRenderLayer.ts 131-136행).
- native(native/taide-native-app/src/terminal_surface.rs:5120): 칸 경계 좌표를 중심으로 폭 1 선을 그려 절반이 이웃 칸에 놓입니다(5120-5131행). 링크 밑줄 4821-4838행도 같습니다.
- 보이는 차이: 첫 칸에 있는 기본 막대 커서는 왼쪽 절반이 잘려 0.5px로 가늘게 보입니다. 다른 칸에서는 0.5px 왼쪽으로 치우칩니다.
- 수정 제안: 막대는 [왼쪽, 왼쪽+1], 밑줄은 [아래-1, 아래]의 rect_filled로 그립니다. 링크 밑줄도 칸 안쪽 1px로 옮깁니다.
- 검증 근거: RectangleRenderer는 막대·밑줄 커서를 칸 안쪽에 그리고, native는 경계 좌표를 중심으로 line_segment를 그립니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-23: 터미널 본문 — 아직 한 번도 포커스하지 않은 터미널의 커서

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(node_modules/@xterm/addon-webgl/src/WebglRenderer.ts:406): isCursorInitialized가 참일 때만 커서를 그립니다(406-409행). 처음 포커스하기 전에는 커서가 없습니다.
- native(native/taide-native-app/src/terminal_surface.rs:5111): 포커스가 없으면 항상 속이 빈 사각형 커서를 그립니다(5110-5117행).
- 보이는 차이: 터미널 두 개를 나눠 둔 채 앱을 다시 켜면 포커스하지 않은 쪽에도 빈 사각형 커서가 보입니다.
- 수정 제안: View에 처음 포커스했는지를 두고, 그 전에는 커서를 그리지 않습니다. 프로그램이 커서를 켜는 제어 문자를 보낸 경우는 원본처럼 켭니다.
- 검증 근거: WebglRenderer는 isCursorInitialized일 때만 커서를 그리고, native는 포커스가 없으면 항상 빈 사각형을 그립니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-24: 새 터미널 탭을 연 직후 — 셸이 붙기 전의 배경

- 판정: 확인, 두드러짐 low, 종류 color
- 원본(old-taide/src/widgets/terminal-pane/terminal-session.tsx:410): 준비 전에는 bg-terminal-background이고, 이후에도 같은 색의 빈 터미널이 보입니다.
- native(native/taide-native-app/src/terminal_surface.rs:3132): 연결 전에는 아무것도 칠하지 않고 돌아갑니다(3132, 3167행). 뒤의 app.background(taide-native-ui/src/shell.rs 511행)가 보입니다.
- 보이는 차이: 두 색이 다른 내장 테마 15개(vscode-dark-modern #1f1f1f와 #181818, tokyo-night, github-dark 등)에서 새 터미널을 열 때 배경이 한 번 바뀌며 깜박입니다.
- 수정 제안: 연결을 기다리는 두 분기에서도 rect를 appearance.background로 먼저 칠합니다.
- 검증 근거: session 없음·attaching 분기가 아무것도 칠하지 않고 돌아가며 호출부(show_terminal_tab)도 칠하지 않습니다. terminal.background와 app.background가 다른 테마는 15개입니다.
- 검증자의 정정(수정 제안보다 우선): 기본 테마에서는 두 색이 같습니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs

## terminalPreview-25: 터미널 본문 — 칸 폭과 한 줄에 들어가는 글자 수

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(node_modules/@xterm/addon-webgl/src/WebglRenderer.ts:566): 칸 폭은 floor(글자 폭 × 배율) / 배율, 높이는 ceil(글자 높이 × 배율) / 배율입니다(566-583행).
- native(native/taide-native-app/src/terminal_surface.rs:3015): glyph_width('M')와 row_height를 그대로 씁니다(3015-3020행). 물리 픽셀로 내리는 처리가 이 코드에 없습니다.
- 보이는 차이: 글자 폭이 7.8이면 원본은 7.5로 줄어듭니다. 폭 1000 영역에서 원본 131칸, native 126칸이라 자간이 조금 넓고 줄바꿈 자리가 달라질 수 있습니다. egui가 폭을 미리 반올림하는지는 소스를 열지 못해 확인하지 못했습니다.
- 수정 제안: 실제 cell 값을 확인한 뒤 폭은 물리 픽셀로 내리고 높이는 올려 원본과 같은 칸 수를 만듭니다.
- 검증 근거: epaint 0.36.2 glyph_width는 advance x 배율값을 반올림 없이 돌려주고(font.rs 706-715), xterm WebglRenderer는 floor(폭 x dpr)를 씁니다. native 3015-3020에도 내림이 없습니다.
- 검증자의 정정(수정 제안보다 우선): 불확실이 아니라 코드로 확인됩니다. 높이(row_height)도 올림 처리가 없습니다.
- 고칠 파일 후보: native/taide-native-app/src/terminal_surface.rs
