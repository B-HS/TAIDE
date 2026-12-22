# fix-desktop-32-body 가 고칠 화면 차이 전문

2026-12-22 편집기 재대조(`docs/utils/2026-12-22-native-editor-parity-audit.js`, 요약 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 10건입니다. 이 대조에는 반증 검증 단계가 없었으므로, 고치기 전에 인용한 원본 값과 native 값을 직접 열어 확인합니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/` 를 뜻합니다. 줄 번호는 `aae96cd8` 기준입니다.

## editorBody-1: 편집기 본문(모든 파일 탭) — 여러 줄 선택에서 줄 끝을 넘는 부분의 폭

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/viewLines/viewLines.js:358): 다음 줄로 이어지는 선택은 줄의 글 끝에서 typicalHalfwidthCharacterWidth(13px 글꼴에서 약 7.8px) 한 칸만 더 칠함. 빈 줄은 약 7.8px 조각만 보임
- native(native/taide-native-ui/src/editor-paint.rs:176): end > bytes.end 이고 감긴 줄이 아니면 right_x = text_rect.right(). 글 끝부터 본문 오른쪽 끝(minimap 앞)까지 전부 칠함
- 보이는 차이: 두 줄 이상 끌어서 선택하거나 ⌘A 를 누르면 원본은 글자 길이를 따라 들쭉날쭉한 모양인데 native 는 마지막 줄을 뺀 모든 줄이 화면 오른쪽 끝까지 띠로 칠해집니다. 1400px 창에서 짧은 줄은 수백 px 이 더 칠해집니다.
- 수정 제안: native/taide-native-ui/src/editor-paint.rs selection() 의 right_x 를 text_rect.right() 대신 right.left() + 반각 글자 폭('n' 의 advance, 13px 에서 약 7.8)으로 바꿉니다. 감긴 줄의 이어지는 행은 지금처럼 글 끝까지만 칠합니다. editorBody-8 의 모서리 규칙과 함께 고치는 편이 좋습니다.

## editorBody-2: 편집기 본문(모든 파일 탭) — 현재 줄 강조의 범위와 선택 중 표시

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 state
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/currentLineHighlight/currentLineHighlight.js:150): renderLineHighlight 기본값 'line': 본문 영역에만 칠하고 줄 번호 칸은 제외(캡처에서 x 347 부터), 모든 선택이 비어 있을 때만 칠함, 커서가 여러 개면 모든 커서 줄
- native(native/taide-native-ui/src/editor-paint.rs:155): self.rect.left()(캡처에서 x 297)부터 전체 폭을 칠함. 109행은 primary 커서 줄인지만 보고 선택 여부를 보지 않음
- 보이는 차이: 커서 줄의 띠가 줄 번호 칸 약 50px 까지 이어집니다. 글자를 선택해도 띠가 남아 반투명 선택 색과 겹쳐 그 줄만 더 밝아집니다. 여러 커서에서는 첫 커서 줄만 강조됩니다.
- 수정 제안: native/taide-native-ui/src/editor-paint.rs: 모든 선택이 비어 있을 때만, text_rect.left() 부터 text_rect 폭으로, 커서가 있는 모든 줄(감긴 줄은 그 줄의 모든 행)에 칠합니다. 현재 줄 번호 색은 지금처럼 primary 줄만 바꿉니다.

## editorMarks-4: 모든 편집기 — 현재 줄 강조의 오른쪽 끝

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/currentLineHighlight/currentLineHighlight.js:162): 폭 = max(scrollWidth, contentWidth). contentWidth는 minimap 폭을 뺀 값이라 긴 줄이 없으면 minimap 아래에서 끝나고 스크롤 막대 자리(x 1386~1400)에는 칠해지지 않음
- native(native/taide-native-ui/src/editor-paint.rs:156): self.rect.width() 전체. minimap 오른쪽의 스크롤 막대 자리 14px에도 강조색이 칠해짐
- 보이는 차이: minimap 오른쪽 스크롤 막대 자리에 현재 줄 높이만 한 색 조각이 따로 떨어져 보입니다. 밝은 테마에서 더 뚜렷합니다.
- 수정 제안: editor-paint.rs current_line의 오른쪽 끝을 min(rect.right, max(rect.right - minimap 폭, text_rect.left - scroll.x + content_width))로 둡니다. minimap이 꺼져 있으면 지금처럼 오른쪽 끝까지 칠합니다. 왼쪽 끝을 고치는 editorBody-2와 같은 함수이므로 함께 고칩니다.

## editorBody-8: 편집기 본문 — 선택 영역의 모서리와 여러 선택의 위아래 1px

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/selections/selections.css:22): roundedSelection 기본값으로 바깥 모서리 3px 둥글림, 이웃 줄과 만나는 안쪽 모서리는 반대로 둥글림(selections.js). 선택이 둘 이상이면 첫 줄 위와 마지막 줄 아래를 1px 줄임
- native(native/taide-native-ui/src/editor-paint.rs:180): selection() 의 rect_filled 모서리 0.0. 줄마다 각진 사각형이고 1px 줄임도 없음
- 보이는 차이: 선택의 모서리가 원본과 달리 각져 보입니다. editorBody-1 을 고치면 줄마다 끝이 달라져 모서리가 지금보다 더 잘 보입니다.
- 수정 제안: native/taide-native-ui/src/editor-paint.rs: 줄별 사각형의 바깥 모서리를 3px 로 둥글리고, 이웃 줄과 끝이 (반각 글자 폭/4) 안에서 같으면 평평하게, 안쪽이면 3px 반대 모서리를 그리는 selections.js 규칙을 옮깁니다.

## editorBody-3: 편집기 본문에 한글을 입력하는 동안 — 조합 중인 글자의 표시와 캐럿

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/controller/editContext/textArea/textAreaEditContext.js:232): onType 이 조합 중에도 글자를 바로 문서에 넣음(compositionType 또는 type). 뒤 글자가 오른쪽으로 밀리고 토큰 색이 칠해짐. WKWebView 는 조합 이벤트를 주지 않아(old-taide src/shared/lib/ime-composition.ts 6행) 조합 중 숨김 상태로 들어가지 않으므로 캐럿도 보이는 것으로 판단
- native(native/taide-native-ui/src/editor-paint.rs:360): composition(): 문서에 넣지 않고 캐럿 자리에 editor.background 로 채운 상자를 덮은 뒤 본문색 글자와 캐럿 색 1px 밑줄을 그림. 뒤 글자는 밀리지 않음. editor-caret.rs 261행에서 조합 중에는 캐럿을 그리지 않음
- 보이는 차이: 줄 가운데에 한글을 치면 조합이 끝날 때까지 뒤 글자가 상자에 가려집니다(한글 한 글자 약 11px, 영문 1.4자). 현재 줄 강조 위에서는 배경색 상자가 어둡게 뜨고, 글자마다 밑줄이 나타났다 사라지며 캐럿이 없어집니다.
- 수정 제안: native/taide-native-ui/src/editor_surface.rs 4281-4291행과 editor-geometry.rs 의 행 배치: preedit 을 그 행의 글에 끼워 넣어 배치하고(인라인 제안에 쓰는 injection 경로 활용) 뒤 글자를 밀어냅니다. 배경 상자와 밑줄은 없애고, 캐럿은 preedit 끝에 계속 그립니다. 원본 WKWebView 에서 시스템 밑줄이 보이는지는 실제 화면으로 확인하지 못했습니다.

## editorBody-4: 편집기 본문의 첫 줄(모든 파일 탭) — breadcrumb 과 본문 사이의 간격

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/editor-pane/editor-pane.tsx:513): flex-col 에 gap 없음. breadcrumb(h-8, 아래 테두리 y 96) 바로 아래 y 97 에서 첫 줄 상자가 시작. 글자 y 99.3
- native(native/taide-native-app/src/domains/editor.rs:7019): 같은 ui 에 breadcrumb, 도구 줄, 본문을 차례로 놓으면서 egui 기본 item_spacing.y 3 이 끼는 것으로 보임(이 경로에서 y 간격을 0 으로 정하는 곳이 없음). 첫 줄 상자가 y 100, 글자 y 102 에서 시작. 마크다운은 도구 줄이 있어 두 번 끼어 6px
- 보이는 차이: breadcrumb 아래 선과 첫 줄 사이에 배경색 틈 3px(마크다운 파일은 6px)이 보이고 본문 전체가 그만큼 내려갑니다. 첫 줄이 현재 줄일 때 띠가 선에서 떨어져 보여 눈에 띕니다.
- 수정 제안: native/taide-native-app/src/domains/editor.rs 에서 breadcrumb 을 그리기 전에 ui.spacing_mut().item_spacing.y = 0.0 을 넣습니다. 읽기 전용 띠와 충돌 띠도 원본은 간격 0 이라 함께 맞습니다. 고친 뒤 줄 안에서 남는 글자 차이는 약 0.3px 입니다.

## editorBody-5: 편집기 breadcrumb — 마지막(강조) 구간의 굵기

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/editor/breadcrumb-segment.tsx:24): text-editor-foreground font-medium. 캡처의 index.ts 는 12px, 굵기 500, 폭 45.6
- native(native/taide-native-app/src/breadcrumb-menu.rs:68): emphasized 여도 FontId::proportional(12) 라 굵기 400, 폭 44.1. 색만 바뀜
- 보이는 차이: 경로 끝의 현재 파일이나 심볼 이름이 원본처럼 조금 굵게 강조되지 않습니다.
- 수정 제안: native/taide-native-app/src/breadcrumb-menu.rs 68행: emphasized 일 때 앱의 medium(500) 글꼴 family 로 galley 를 만듭니다.

## editorBody-9: 편집기 breadcrumb — 구간 hover 배경의 모서리와 색

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 color
- 원본(old-taide/src/features/editor/breadcrumb-segment.tsx:27): hover:bg-app-sidebar-item-hover, rounded-sm 4px(--radius 6px 에서 2px 뺌)
- native(native/taide-native-app/src/breadcrumb-menu.rs:10): RADIUS 2. 88행의 hover 색은 presentation-refresh.rs 338·347행의 explorer.itemHover 로 보임
- 보이는 차이: hover 배경이 덜 둥급니다. 앞선 대조 기록에 따르면 번들 테마 47개 중 11개는 배경색도 원본과 다릅니다(이번에 다시 세지 않음).
- 수정 제안: native/taide-native-app/src/breadcrumb-menu.rs: RADIUS 를 ui_tokens::RADIUS_SM(4)으로, breadcrumb 의 hover 색을 appSidebar.itemHover 로 바꿉니다. 같은 Appearance 를 쓰는 심볼 목록의 색은 그대로 둡니다.

## editorBody-7: 편집기 줄 번호 옆 여백 칸(hover, 접힌 줄) — 접기 단추 아이콘의 모양과 굵기

- 판정: 대조만 함(반증 검증 없음), 대조자도 확신하지 못함, 두드러짐 medium, 종류 icon
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/folding/browser/foldingDecorations.js:26): codicon chevron-down / chevron-right 글리프, 글꼴 크기 140%(18.2px). 획 약 1.1px, 긴 쪽 약 11px 로 추정(글꼴 파일을 재지 않음)
- native(native/taide-native-app/src/domains/editor.rs:7497): Lucide chevron-right(24 격자, 선 2, 둥근 끝)를 18.2px 상자에 그려 회전. 획 약 1.5px, 긴 쪽 약 9.1px(선 끝 포함 약 10.6px)
- 보이는 차이: 여백 칸에 마우스를 올렸을 때 나오는 화살표가 원본보다 굵고 끝이 둥글며 조금 작습니다. 자리와 색은 같습니다.
- 수정 제안: native/taide-native-app/src/domains/editor.rs 의 paint_fold_control 에서 이미 등록된 codicon 글꼴(taide_native_ui::font_families::codicons)로 접힘 U+EAB6, 펼침 U+EAB4 를 글꼴 크기의 1.4배로 rect 가운데에 그립니다. 고정 줄(sticky scroll)의 접기 단추도 같은 아이콘인지 함께 확인합니다.

## editorBody-6: JSON 파일 — 키·숫자·true/null·따옴표·쉼표의 구문 색

- 판정: 대조만 함(반증 검증 없음), 대조자도 확신하지 못함, 두드러짐 medium, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/languages/features/json/jsonMode.js:85): JSON 파일을 처음 열면 Monaco 내장 JSON 토크나이저가 앱이 등록한 shiki 토크나이저를 덮는 것으로 판단. 캡처에서 키와 문자열 #a6e3a1, 숫자와 쉼표·콜론 #cdd6f4, true/null #cba6f7. 처음 여는 다른 언어의 파일을 열거나 테마를 바꾸면 shiki 가 다시 등록됨(old-taide shiki-monaco.ts attachShikiTokensProvider)
- native(native/taide-native-app/src/editor-syntax.rs:1): 늘 TextMate 문법 색(그림 기준): 키 연보라, 따옴표 회색, 숫자와 true/null 주황, 쉼표·콜론 하늘색. 파일 첫 줄은 자리 표시이고 정확한 줄은 확인하지 않음
- 보이는 차이: package.json 같은 파일의 키가 원본 캡처에서는 초록, native 에서는 연보라입니다. 원본도 세션 중 다른 언어 파일을 열면 native 와 같은 색으로 바뀔 수 있습니다.
- 수정 제안: 고치지 않는 쪽을 권합니다. 원본은 의도한 shiki 색이 등록 순서 때문에 덮이는 결함으로 보이고, native 는 의도한 색입니다. '원본과 다름'으로 결정 문서에 적어 두면 됩니다. 원본에서 다른 파일을 연 뒤 JSON 색이 바뀌는지는 실행해 보지 못했습니다.
