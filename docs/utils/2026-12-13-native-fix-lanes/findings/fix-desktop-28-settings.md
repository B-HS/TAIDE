# fix-desktop-28-settings 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 15건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## settings-1: 설정 전체 — 화면 제목과 모든 section 제목의 굵기

- 판정: 확인, 두드러짐 high, 종류 typography
- 원본(old-taide/src/widgets/settings-view/settings-view.tsx:180): 화면 제목 text-lg font-semibold: 18px, 굵기 600. section 제목은 card.tsx 29 font-semibold와 settings-section.tsx 13 text-sm이 합쳐져 14px, 굵기 600
- native(native/taide-native-ui/src/settings-view.rs:916): RichText.size(18).strong()과 1028행 size(14).strong(). egui의 strong은 글자색만 바꾸고(vendor widget_text.rs 484), 색도 따로 지정해 보통 굵기로 그려짐
- 보이는 차이: 설정을 열면 화면 제목과 12개 section 제목이 모두 가는 글씨라 본문과 구분이 약합니다.
- 수정 제안: 두 곳에 font_families::semibold(ui)를 지정하고 줄 높이를 28과 20으로 정합니다. ui-dialog.rs 627-629가 같은 방식입니다.
- 검증 근거: egui의 strong은 글자색만 바꿉니다(vendor widget_text.rs 484-485). settings-view.rs 913-917, 1022-1029는 색을 따로 지정해 보통 굵기 18px·14px로 그립니다. 원본은 settings-view.tsx 180의 font-semibold, card.tsx 29 + settings-section.tsx 13이 합쳐진 14/20 600입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-2: 설정 전체(스위치가 있는 모든 행) — 스위치와 이름 글의 세로 정렬

- 판정: 확인, 두드러짐 high, 종류 layout
- 원본(old-taide/src/features/settings/switch-field.tsx:12): flex items-center justify-between. 설명이 한 줄이면 행 34, 스위치(18.4) 위끝은 7.8. 설명이 없으면 행 18.4에 글 가운데가 9.2
- native(native/taide-native-ui/src/settings-view.rs:2155): horizontal_top으로 놓아 스위치 위끝 0. 설명이 없는 행의 글 가운데는 약 7
- 보이는 차이: 설명이 있는 행은 스위치가 가운데가 아니라 위쪽에 붙습니다(설명 한 줄이면 약 8px, 두 줄이면 약 16px). 설명이 없는 행은 글이 스위치보다 약 2px 위에 있습니다.
- 수정 제안: 글 묶음과 스위치 가운데 큰 높이를 행 높이로 잡고 둘 다 행의 세로 가운데에 놓습니다. switch_lines 한 곳을 고치면 모든 스위치에 적용됩니다.
- 검증 근거: switch_lines(2155-2174)가 horizontal_top으로 놓아 스위치 위끝이 행 위끝에 붙습니다. 원본 switch-field.tsx 12는 items-center이고 switch.tsx 높이는 18.4입니다. 설명 한 줄 행은 위에서 7.8px 내려와야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-3: 설정, 스니펫 편집기, 색 선택기 — 이름 글을 눌렀을 때의 반응

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/settings/option-picker.tsx:42): label이 이름과 버튼을 감싸 이름을 누르면 목록이 열림. numeric-field.tsx 18, text-field.tsx 23, snippet-entry-editor.tsx 25·43·54·66·77, color-picker.tsx 246도 label
- native(native/taide-native-ui/src/settings-code-view.rs:328): left_label은 누름을 받지 않는 Label. snippet-editor.rs 1291과 theme-color-picker.rs 397의 이름도 같음
- 보이는 차이: 글꼴 크기, 공백 표시, 커서 모양 같은 이름을 눌러도 입력에 초점이 가지 않고 목록도 열리지 않습니다.
- 수정 제안: left_label이 누름 응답을 돌려주게 하고, 입력 행은 초점 요청, 고르기 행은 트리거를 누른 것으로 처리합니다. 스니펫의 다섯 입력과 색 값 입력에도 적용합니다.
- 검증 근거: 원본 option-picker.tsx 42, numeric-field.tsx 18, color-picker.tsx 246, snippet-entry-editor.tsx 25·43·54·66·77은 label이 입력이나 버튼을 감쌉니다. native left_label(settings-code-view.rs 328)과 snippet-editor.rs 1291의 이름은 누름을 받지 않고, labelled_by는 접근성 연결일 뿐입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-code-view.rs, native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/settings-sections-view.rs, native/taide-native-ui/src/snippet-editor.rs, native/taide-native-ui/src/theme-color-picker.rs

## settings-10: 설정 > AI, 동기화 — 토큰·API 키 입력의 크기

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/settings/ai-provider-token-row.tsx:48): rounded-sm border px-2 py-1, 12/16: 높이 26, 모서리 4, 글 왼쪽 9. ai-omlx-row.tsx 40과 sync-section.tsx 59도 같음
- native(native/taide-native-ui/src/settings-sections-view.rs:2470): TextEdit 여백 8/4, 12px 자연 줄 14: 높이 약 22, 모서리 6, 글 왼쪽 8. 2742행 동기화 입력도 같음
- 보이는 차이: 토큰 입력이 옆의 저장 버튼(24)보다 낮고, 바로 아래 oMLX 주소 입력(26)과 높이와 모서리가 다릅니다.
- 수정 제안: 두 곳을 panel_input(26px, 모서리 4)으로 바꾸고 행 높이를 26으로 잡습니다.
- 검증 근거: settings-sections-view.rs 2470-2482와 2550-2564(password_edit)는 margin 8/4, 12px라 높이 약 22, 모서리 6(설정 화면이 corner_radius를 바꾸지 않음)입니다. 원본 ai-provider-token-row.tsx 48, sync-section.tsx 59, ai-omlx-row.tsx 40은 rounded-sm px-2 py-1 12/16으로 26, 4입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-sections-view.rs

## settings-11: 설정 > AI(토큰이 없을 때) — 자동완성 행의 이름과 안내 글 색

- 판정: 확인, 두드러짐 medium, 종류 state
- 원본(old-taide/src/features/settings/ai-auto-tab-toggle.tsx:22): disabled는 Switch에만 걸려 스위치만 opacity 50%, 글은 본래 색
- native(native/taide-native-ui/src/settings-sections-view.rs:1601): add_enabled_ui(false)가 행 전체를 감싸 글까지 disabled_alpha 0.5로 흐려짐
- 보이는 차이: 토큰을 넣지 않은 기본 상태에서 '자동완성 사용' 이름과 '토큰을 설정하세요' 안내가 반쯤 투명해 읽기 어렵습니다.
- 수정 제안: add_enabled_ui를 빼고 훅 행처럼 switch_lines에 enabled: false를 넘깁니다.
- 검증 근거: settings-sections-view.rs 1601의 add_enabled_ui(false)가 switch_control 전체를 감싸 painter 투명도가 글에도 적용됩니다. 원본 ai-auto-tab-toggle.tsx 22는 disabled를 Switch에만 겁니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-sections-view.rs

## settings-12: 설정 > AI, 언어 서버 — provider와 서버 이름의 굵기

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/settings/ai-provider-token-row.tsx:36): truncate font-medium: 굵기 500. lsp-server-status-list.tsx 130도 같음
- native(native/taide-native-ui/src/settings-sections-view.rs:450): RichText.size(12)만 지정: 굵기 400
- 보이는 차이: 목록의 모든 행에서 이름이 상태 글과 같은 굵기라 덜 눈에 띕니다. 플러그인 목록의 이름은 이미 500입니다.
- 수정 제안: header의 이름에 font_families::medium과 줄 높이 16을 지정합니다.
- 검증 근거: header(settings-sections-view.rs 448-455)의 이름은 size(12)만 지정합니다. 원본 ai-provider-token-row.tsx 36과 lsp-server-status-list.tsx 130은 font-medium입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-sections-view.rs

## settings-13: 설정 전체 — 글의 줄 높이(제목, 스위치 이름·설명, 안내 글)

- 판정: 확인, 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/settings/switch-field.tsx:14): text-xs는 12/16, section 제목은 14/20(tailwind-merge가 leading-none을 지움), 화면 제목은 18/28. 설명이 한 줄인 스위치 행은 34
- native(native/taide-native-ui/src/settings-view.rs:2162): 줄 높이를 정하지 않아 12px 글이 14로 쌓임(행 30). 914, 1022, 1036, 1934행과 settings-code-view.rs 321 hint도 같음
- 보이는 차이: 설명이 있는 행마다 약 4px씩 낮아 설정 화면이 촘촘하고, 여러 줄 설명은 줄 사이가 줄마다 2px 좁습니다.
- 수정 제안: 설정 화면의 text-xs 글을 줄 높이 16의 공용 함수(small과 같은 방식)로 그리고 두 제목에 20과 28을 지정합니다.
- 검증 근거: settings-view.rs 913-917, 1022-1043, 1934-1942, 2162-2169와 settings-code-view.rs 320-325는 줄 높이를 정하지 않습니다. 원본은 12/16, 14/20, 18/28이라 설명 있는 스위치 행이 34, native는 30입니다.
- 검증자의 정정(수정 제안보다 우선): settings-sections-view.rs의 small()(373-383)은 이미 줄 높이 16입니다(fix-desktop-12). 남은 곳은 위의 settings-view.rs와 settings-code-view.rs입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/settings-code-view.rs

## settings-14: 설정 > 편집기·터미널 — '고정폭 폰트만' 글의 색과 스위치 사이 간격

- 판정: 확인, 두드러짐 low, 종류 color
- 원본(old-taide/src/features/settings/font-picker.tsx:42): text-app-sidebar-icon-default(흐린 색), 스위치와 gap-2 = 8
- native(native/taide-native-ui/src/settings-code-view.rs:1262): switch_control이 이름을 app.foreground로 그림. 간격은 CONTROL_GAP 12
- 보이는 차이: 보조 글이어야 할 '고정폭 폰트만'이 왼쪽 항목 이름과 같은 밝기로 보입니다.
- 수정 제안: 이름 색과 간격을 받는 인자를 두고 이 자리에서 muted 색과 8을 넘깁니다.
- 검증 근거: settings-code-view.rs 1262가 switch_control을 쓰고 switch_lines는 이름을 app.foreground(2165)로 그립니다. 간격은 상속된 CONTROL_GAP 12입니다. 원본 font-picker.tsx 41-43은 흐린 색과 gap-2입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/settings-code-view.rs

## settings-17: 설정(숫자 입력 7개) — 증감 버튼과 위아래 화살표 키

- 판정: 확인, 두드러짐 low, 종류 missing
- 원본(old-taide/src/features/settings/numeric-field.tsx:22): type='number'이고 증감 버튼을 숨기는 CSS가 없음. 브라우저가 증감 버튼과 화살표 키 증감을 제공
- native(native/taide-native-ui/src/settings-view.rs:2225): 일반 TextEdit. 증감 버튼과 화살표 키 처리가 없음
- 보이는 차이: 글꼴 크기나 탭 크기 입력에서 위아래 화살표 키로 값을 바꿀 수 없고 작은 증감 버튼이 없습니다. macOS WKWebView에서 버튼이 늘 보이는지는 확인하지 못했습니다.
- 수정 제안: 초점이 있을 때 화살표 키로 1씩 바꾸고 범위 안으로 맞춥니다. 버튼은 원본 앱에서 보이는 것을 확인한 뒤 그립니다.
- 검증 근거: 원본 numeric-field.tsx 22는 type=number라 위아래 화살표로 증감합니다. native numeric(settings-view.rs 2222-2229)은 일반 singleline TextEdit이고 설정 파일들에 숫자 입력의 화살표 처리가 없습니다.
- 검증자의 정정(수정 제안보다 우선): 확정되는 것은 화살표 키 증감 누락입니다. 증감 버튼이 WKWebView에서 늘 보이는지는 코드로 정할 수 없어 버튼은 원본 앱 확인 뒤로 둡니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-27: 설정 > 모양, 터미널, 인터페이스 — 선택된 테마 카드·셸·알림 위치의 hover 색

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/features/settings/theme-picker.tsx:42): hover:bg-app-sidebar-item-hover가 선택 배경보다 우선. shell-profile-list.tsx 23과 toast-position-picker.tsx 40도 같음
- native(native/taide-native-ui/src/settings-view.rs:1316): 선택이면 hover를 보지 않고 active 색. 1837행과 settings-code-view.rs 491도 같음
- 보이는 차이: 선택된 항목에 포인터를 올려도 색이 바뀌지 않습니다. 목차와 스니펫 파일 목록은 원본처럼 바뀝니다.
- 수정 제안: 세 곳 모두 hover를 먼저 보고 그다음 선택을 보도록 순서를 바꿉니다.
- 검증 근거: settings-view.rs 1316-1322, 1837-1843과 settings-code-view.rs 491-497은 선택을 먼저 봅니다. 원본은 hover: 변형이 같은 요소의 선택 배경보다 명시도가 높아 hover가 이깁니다(toast는 bg-app-accent/20 대신 itemHover).
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/settings-code-view.rs

## settings-28: 설정 > 모양 — 테마 묶음 제목의 굵기와 묶음 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/settings/theme-picker.tsx:82): 묶음 사이 gap-4 = 16, 제목 text-xs font-medium(34행)
- native(native/taide-native-ui/src/settings-view.rs:1260): 묶음 사이 CONTROL_GAP 12, 제목은 보통 굵기(1262행)
- 보이는 차이: 기본·번들·사용자 테마 묶음이 4px 가깝고 묶음 제목이 가늘게 보입니다.
- 수정 제안: 묶음 사이 간격을 16으로 하고 제목에 medium 글꼴을 지정합니다.
- 검증 근거: 묶음은 section 간격 CONTROL_GAP 12(1049-1050)로 쌓이고 제목(1262-1266)은 보통 굵기입니다. 원본 theme-picker.tsx 82는 gap-4, 34행은 font-medium입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-29: 설정 > 인터페이스 — '알림 위치' 이름과 격자 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/settings-view/settings-interface-section.tsx:37): flex-col gap-2 = 8
- native(native/taide-native-ui/src/settings-view.rs:1807): section 간격 CONTROL_GAP 12가 그대로 적용됨
- 보이는 차이: 이름과 격자가 4px 더 떨어져 있습니다.
- 수정 제안: 이름과 격자를 간격 8의 scope로 묶습니다.
- 검증 근거: settings-view.rs 1807-1812는 이름 label 뒤에 격자 scope를 놓아 section 간격 12가 적용됩니다. 원본 settings-interface-section.tsx 37은 gap-2입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-30: 설정 > 모양 — '폴더 열기'와 '새로 만들기' 버튼 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/settings-view/settings-appearance-section.tsx:59): flex items-center gap-2 = 8
- native(native/taide-native-ui/src/settings-view.rs:1434): item_spacing.x가 CONTROL_GAP 12로 남아 있음(1426행은 y만 바꿈)
- 보이는 차이: 두 버튼 사이가 다른 section의 버튼 쌍(8)보다 4px 넓습니다.
- 수정 제안: 버튼 묶음 안에서 item_spacing.x를 8로 정합니다.
- 검증 근거: 1426행은 item_spacing.y만 바꾸므로 1427-1460의 두 버튼 간격은 x 12입니다. 원본 settings-appearance-section.tsx 59는 gap-2입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs

## settings-38: 설정 > 언어, 색 선택기 — 목록과 상자가 여닫히는 전환

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/shared/ui/popover.tsx:41): 열 때 fade-in과 zoom-in-95, 닫을 때 fade-out과 zoom-out-95
- native(native/taide-native-ui/src/settings-view.rs:1672): egui Popup의 기본 나타남만 있고 확대와 닫힘 전환이 없음. theme-color-picker.rs 282도 같음
- 보이는 차이: 다른 고르기 목록은 부드럽게 커지며 열리는데 언어 목록과 색 선택기는 다르게 열리고 바로 사라집니다.
- 수정 제안: 언어 고르기를 공용 code_view::Picker로 바꾸고 색 선택기에도 같은 Motion을 적용합니다.
- 검증 근거: settings-view.rs 1672-1678과 theme-color-picker.rs 282는 egui Popup 기본만 쓰고, 공용 Picker(settings-code-view.rs 753-777, 1128-1134)는 Motion을 씁니다. 원본 popover.tsx 41은 fade와 zoom입니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/theme-color-picker.rs

## settings-39: 설정 > 언어 — 목록 끝에서의 화살표 키

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/settings/language-picker.tsx:53): Command에 loop를 주지 않아 마지막 항목에서 멈춤
- native(native/taide-native-ui/src/settings-view.rs:1656): 나머지 연산으로 처음 항목으로 돌아가고 위쪽도 마지막으로 감(1661행)
- 보이는 차이: 언어 목록에서만 화살표가 처음과 끝을 돌아갑니다. 다른 고르기 목록은 멈춥니다.
- 수정 제안: ui_command_list::target을 씁니다. settings-38처럼 공용 Picker로 바꾸면 함께 해결됩니다.
- 검증 근거: settings-view.rs 1656-1664는 순환합니다. 원본 language-picker.tsx와 command.tsx에 loop 지정이 없고, ui-command-list.rs target(336-347)은 끝에서 멈춥니다.
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs
