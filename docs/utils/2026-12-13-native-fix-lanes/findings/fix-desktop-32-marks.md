# fix-desktop-32-marks 가 고칠 화면 차이 전문

2026-12-22 편집기 재대조(`docs/utils/2026-12-22-native-editor-parity-audit.js`, 요약 `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 12건입니다. 이 대조에는 반증 검증 단계가 없었으므로, 고치기 전에 인용한 원본 값과 native 값을 직접 열어 확인합니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/` 를 뜻합니다. 줄 번호는 `aae96cd8` 기준입니다.

## editorMarks-2: 긴 줄이 있는 편집기, 나눈 편집기 — minimap 왼쪽 그림자

- 판정: 대조만 함(반증 검증 없음), 두드러짐 high, 종류 extra
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/minimap/minimap.css:28): box-shadow: var(--vscode-shadow-md). 이 변수는 monaco-editor와 old-taide 어디에도 정의가 없어 그림자가 그려지지 않음. 65-split-right 캡처에도 없음
- native(native/taide-native-ui/src/editor-minimap.rs:457): 본문이 오른쪽으로 넘치면 폭 6px에 투명에서 app.shadow(기본 테마 #00000066)까지의 세로 그림자를 그림
- 보이는 차이: 화면보다 긴 줄이 하나라도 있으면 본문과 minimap 사이에 위아래로 긴 어두운 띠가 생깁니다. 편집기를 나누면 거의 늘 보입니다.
- 수정 제안: editor-minimap.rs 457-469의 그림자 mesh와 SHADOW_WIDTH, MinimapFrame.horizontal_overflow, EditorMinimapColors.shadow를 지웁니다. editor_surface.rs 4257의 전달도 지웁니다.

## editorMarks-13: 긴 줄이 있는 편집기, 나눈 편집기 — minimap에 가려진 본문

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/minimap/minimap.css:66): canvas opacity 0.9라 minimap 아래로 이어지는 글자가 10% 농도로 비침(65-split-right와 70-light-editor의 원본 캡처에서 보임)
- native(native/taide-native-ui/src/editor-minimap.rs:397): minimap 자리를 편집기 바탕색으로 완전히 채운 뒤 그 위에 그려 글자가 경계에서 잘림
- 보이는 차이: 긴 줄이 minimap 경계에서 뚝 끊깁니다. 원본은 아주 옅게 이어져 줄이 더 있다는 것을 알 수 있습니다.
- 수정 제안: 본문 행의 clip을 minimap 오른쪽(rect.right - 14)까지 넓혀 그리고, editor-minimap.rs 397행의 채우기를 없애거나 바탕색에 gamma_multiply(0.9)를 적용합니다. 이때 지금의 image 농도 0.9와 겹쳐 두 번 섞이지 않게 한쪽만 남깁니다.

## editorMarks-3: 모든 편집기 — overview ruler(세로 스크롤 막대 자리)의 테두리 선

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 color
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/overviewRuler/decorationsOverviewRuler.js:407): canvas 가장자리 x=0에 lineWidth 1로 그려 절반이 잘림. #7f7f7f4d가 기기 픽셀 하나에 절반 농도로 나옴(배율 1 캡처에서 바탕과의 차이 14). 위쪽 가장자리에도 같은 선이 있음
- native(native/taide-native-ui/src/editor-overview.rs:183): 폭 1.0pt를 #7f7f7f4d 그대로 채움(캡처에서 바탕과의 차이 27.7). 위쪽 선은 없음
- 보이는 차이: minimap 오른쪽의 세로선이 원본보다 두 배 진합니다. 레티나에서는 폭도 두 배라 더 두드러집니다. 모든 파일에서 늘 보입니다.
- 수정 제안: editor-overview.rs의 BORDER_WIDTH 1.0 대신 기기 픽셀 하나(unit = 1.0 / pixels_per_point)를 쓰고 색에 gamma_multiply(0.5)를 적용합니다. rect 위쪽에도 높이 unit, 왼쪽 unit부터 오른쪽 끝까지 같은 색 선을 그립니다.

## editorMarks-6: 아래로 스크롤한 편집기 — 본문 위쪽 그림자(scroll-decoration)

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/scrollDecoration/scrollDecoration.css:10): scrollTop > 0이면 위쪽 6px에 scrollbar.shadow(= app.shadow, 기본 #00000066) 0 6px 6px -6px inset. 폭은 편집기 폭 - 14px. 46-find-replace 캡처의 y 97~101에서 보임
- native(native/taide-native-ui/src/editor_surface.rs:4306): 그리는 코드가 없음. docs/quality-assurance/2026-11-09-native-lane-git-diff-revert.md 87행에도 native 편집기에 이 그림자가 없다고 적혀 있음
- 보이는 차이: 스크롤해도 breadcrumb 아래에 그림자가 생기지 않아 위에 내용이 더 있다는 표시가 없습니다. 고정 줄이 떠 있는 동안에는 가려져 차이가 없습니다.
- 수정 제안: editor_surface.rs에서 minimap을 그린 뒤 overview ruler를 그리기 전에, state.scroll.y > 0이고 고정 줄이 없으면 rect.top부터 약 4~6px에 app.shadow에서 투명으로 가는 세로 그라데이션을 그립니다. 가로 범위는 rect.left부터 rect.right - 14입니다. 색은 EditorDisplayColors에 app.shadow를 추가해 넘깁니다.

## editorMarks-14: 긴 줄이 있는 편집기 — 가로 스크롤의 범위

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/common/viewLayout/viewLayout.js:225): 내용 폭 = 가장 긴 줄 + 4글자 + 14px, 보이는 폭 = 편집기 폭 - 여백 칸 - minimap 폭(세로 막대 14px 포함)
- native(native/taide-native-ui/src/editor_surface.rs:3240): 내용 폭에는 14px를 더하지만 보이는 폭(text_rect)에서는 이미 14px를 뺐음(2040행). 14px가 두 번 계산됨
- 보이는 차이: 오른쪽 끝까지 스크롤하면 원본보다 14px 더 밀립니다. 줄이 화면에 거의 들어맞을 때 원본에는 없는 가로 막대가 나옵니다.
- 수정 제안: editor_surface.rs 3240행에서 VERTICAL_SCROLLBAR_SIZE를 더하지 않습니다. 또는 보이는 폭에 14px를 더해 비교합니다. 줄바꿈이 켜진 분기는 그대로 둡니다.

## editorMarks-5: snippet이 든 완성 항목을 넣은 뒤 — 자리 표시(tabstop) 강조

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 missing
- 원본(node_modules/monaco-editor/esm/vs/editor/contrib/snippet/browser/snippetSession.css:6): 자리마다 바탕 rgba(124,124,124,0.3)(밝은 테마 rgba(10,50,100,0.2)), 최소 폭 2px. 마지막 자리는 1px 외곽선 #525252(밝은 테마 rgba(10,50,100,0.5))
- native(native/taide-native-editor/src/snippet-session.rs:255): Session::decorations가 범위를 계산하지만 앱과 UI에서 부르는 곳이 없어 아무것도 그리지 않음
- 보이는 차이: 함수 완성을 받아들이면 원본은 채워야 할 인자마다 회색 바탕이 보입니다. native는 지금 선택된 자리만 보이고 Tab으로 갈 다음 자리와 끝 자리를 알 수 없습니다.
- 수정 제안: editor-completion-provider.rs에서 활성 snippet session의 decorations()를 DecorationLayer로 만들어 domains/editor.rs의 find_layers 옆에 넘깁니다. is_final이 아니면 바탕색(어두움 [124,124,124,77], 밝음 [10,50,100,51]), is_final이면 1px 외곽선(어두움 #525252, 밝음 [10,50,100,128])입니다. InlineStyle에 외곽선이 없어 border 항목을 추가해야 합니다.

## editorMarks-9: 인라인 AI 편집(⌘I) — 지시 입력 칸의 틀과 폭

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/editor/ai-inline-edit.ts:83): 입력은 bg-transparent outline-none이라 테두리와 바탕이 없음. 입력 폭 288px에 좌우 여백 8px씩과 테두리를 더해 전체 약 306px
- native(native/taide-native-ui/src/editor-ai-edit.rs:321): TextEdit::singleline을 기본 틀 그대로 써서 input.background 바탕과 초점 테두리가 있는 상자가 칸 안에 하나 더 생김. 전체 폭 288px
- 보이는 차이: ⌘I를 누르면 둥근 칸 안에 네모 입력 상자가 또 들어 있는 모양이 됩니다. 원본은 칸 하나에 글자만 있습니다. 폭도 약 18px 좁습니다.
- 수정 제안: editor-ai-edit.rs 321행의 TextEdit에 틀 없음(frame 없음)과 margin 0을 주고 desired_width를 288로 둡니다. 안내 글 색은 input.placeholder로 지정합니다. MIN_WIDTH는 입력 상태에서 288 + 16 + 2 = 306이 되게 합니다.

## editorMarks-10: 인라인 AI 편집(⌘I) — 편집 칸의 세로 위치

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/editor/ai-inline-edit.ts:133): content widget의 ABOVE 배치. 실제로 그려진 높이를 재서 칸의 바닥이 대상 줄의 위쪽에 맞음
- native(native/taide-native-ui/src/editor-ai-edit.rs:244): 높이를 12 + 12 + 2 = 26px로 가정하고 위로 올림. 실제 내용은 egui 행 높이 18px 이상이라 전체가 최소 32px
- 보이는 차이: 편집 칸의 아래쪽이 고치려는 줄의 윗부분을 6px 이상 덮어 글자가 가려집니다.
- 수정 제안: editor-ai-edit.rs에서 Area의 pivot을 LEFT_BOTTOM으로 두고 위치를 anchor.top으로 줍니다. 위에 자리가 없을 때만 LEFT_TOP과 anchor.bottom을 씁니다. 자리 판단에는 지난 프레임에 잰 높이를 씁니다(editor-inline-suggest-toolbar.rs의 above 계산과 같은 방식).

## editorMarks-11: 인라인 AI 편집(생성 중, 미리보기) — 회전 표시, 취소·거절·적용 단추

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/editor/ai-inline-edit.ts:91): 회전 표시는 14px 고리(테두리 2px, 바탕 30%). 안내 글은 12px, 농도 80%. 취소는 오른쪽 끝의 × 글자(농도 70%, 바탕 없음). 거절은 바탕 없는 12px 글자. 적용은 12px, 여백 8x2, 모서리 4px
- native(native/taide-native-ui/src/editor-ai-edit.rs:307): egui 기본 ui.spinner(), 안내 글은 농도 100%, 취소는 안내 글 바로 옆의 바탕과 테두리가 있는 '취소' 단추(309행), 거절도 바탕과 테두리가 있는 기본 단추(302행), 적용은 기본 글자 크기와 여백(287행)
- 보이는 차이: 생성 중에는 오른쪽 끝의 × 대신 상자 모양 '취소' 단추가 글 옆에 붙습니다. 미리보기에서는 거절과 적용이 둘 다 상자로 보여 원본보다 무겁고 앱의 다른 단추와 모양이 다릅니다.
- 수정 제안: editor-ai-edit.rs 285-318행을 ui_button의 바탕 없는 모양과 기본 강조 모양으로 바꿉니다. 글자 12px, 여백 8x2, 모서리 4px입니다. 취소는 오른쪽 정렬한 ×(여백 6x2, 농도 0.7, hover 바탕 list.hoverBackground)로, 회전 표시는 지름 14px·선 2px의 고정 길이 호로 그립니다. 안내 글 농도는 0.8입니다.

## editorMarks-12: 인라인 AI 제안에 포인터를 올렸을 때 — 제안 도구 줄(Previous, Next, Accept, Accept Word)

- 판정: 대조만 함(반증 검증 없음), 두드러짐 medium, 종류 typography
- 원본(node_modules/monaco-editor/esm/vs/base/browser/ui/actionbar/actionbar.css:48): 글자 11px. 단축키는 8px 글자를 여백 2x3, 1px 테두리, 모서리 3px 상자에 넣고 농도 0.6. 바깥 상자의 모서리는 --vscode-cornerRadius-large가 정의되지 않아 0
- native(native/taide-native-ui/src/editor-inline-suggest-toolbar.rs:33): FONT_SIZE 12.0, CORNER_RADIUS 3(21행), 단축키는 테두리 없는 8px 글자
- 보이는 차이: 도구 줄의 글자가 1px 크고, Tab 같은 단축키가 키 모양 상자 없이 작은 글자로만 나오며, 바깥 모서리가 둥급니다.
- 수정 제안: editor-inline-suggest-toolbar.rs의 FONT_SIZE를 11.0, CORNER_RADIUS를 0으로 바꿉니다. labeled()에서 단축키마다 여백 3x2, 1px 테두리(글자색), 모서리 3px 상자를 그리고 상자 사이는 4px로 둡니다.

## editorMarks-15: 인라인 AI 편집 미리보기 — 제안 코드의 왼쪽 여백

- 판정: 대조만 함(반증 검증 없음), 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/editor/ai-inline-edit.ts:220): px-3이라 본문 왼쪽 끝에서 12px 들어가 시작하고 편집기의 가로 스크롤과 따로 스크롤됨
- native(native/taide-native-ui/src/editor-ai-edit.rs:431): 본문 왼쪽 끝 - 가로 스크롤 값에서 시작(여백 0)
- 보이는 차이: 제안된 코드가 원본보다 12px 왼쪽에서 시작합니다. native는 위아래 코드와 줄이 맞아 더 자연스러워 보이므로 바꿀지는 메인이 정하는 것이 좋습니다.
- 수정 제안: 원본대로 맞추려면 editor-ai-edit.rs 431행의 x에 12.0을 더합니다. 지금대로 두면 원본과 다르게 둔 점으로 기록합니다.

## editorMarks-16: 새 파일 탭 — 내용을 불러오는 동안과 실패했을 때의 화면

- 판정: 대조만 함(반증 검증 없음), 대조자도 확신하지 못함, 두드러짐 low, 종류 state
- 원본(old-taide/src/widgets/editor-pane/untitled-pane.tsx:192): 적재 화면 없이 바로 빈 편집기를 그리고 초안을 나중에 채움. 실패 화면도 없음
- native(native/taide-native-app/src/domains/editor.rs:6616): 왼쪽 위에 egui 기본 회전 표시. 실패하면 가운데 정렬 없이 왼쪽 위에 error.to_string() 원문(6613행 근처)
- 보이는 차이: 새 파일 탭을 열 때 왼쪽 위에 회전 표시가 잠깐 비칠 수 있습니다. 얼마나 오래 보이는지는 실행해 보지 않아 확인하지 못했습니다.
- 수정 제안: domains/editor.rs 6616행의 ui.spinner()를 없애고 파일 탭처럼 빈 바탕만 그립니다. 실패는 file_loading::show_failed에 toast::describe_error 문구와 오류 색을 넘겨 가운데에 표시합니다.
