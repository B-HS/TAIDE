# fix-desktop-28-editors 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 23건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## settings-4: 키 바인딩 편집기 — 대화상자 제목의 굵기

- 판정: 확인, 두드러짐 medium, 종류 typography
- 원본(old-taide/src/shared/ui/dialog.tsx:119): text-lg leading-none font-semibold: 18px, 줄 높이 18, 굵기 600
- native(native/taide-native-ui/src/keybinding-editor.rs:897): size(18).strong(): 보통 굵기, 줄 높이 지정 없음
- 보이는 차이: 다른 대화상자의 제목은 굵은데 이 화면의 제목만 가늘게 보입니다.
- 수정 제안: semibold 글꼴과 줄 높이 18을 지정합니다.
- 검증 근거: keybinding-editor.rs 894-898은 size(18).strong()이라 보통 굵기이고 줄 높이 지정이 없습니다. 원본 dialog.tsx 119는 text-lg leading-none font-semibold입니다. ui-dialog.rs 629는 semibold family를 씁니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-5: 키 바인딩 편집기 — '커맨드' 열 머리의 가로 위치

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/keybindings-editor/keybindings-editor.tsx:283): span flex-1: 글이 칸 왼쪽(px-3 = 12px)에서 시작
- native(native/taide-native-ui/src/keybinding-editor.rs:1084): add_sized(남은 폭, 15) 안의 Label. add_sized는 내용을 칸 가운데에 놓음(2026-12-13 fix-desktop-2-visual QA가 같은 결함을 두 화면에서 고침)
- 보이는 차이: 편집기를 열면 '커맨드' 글자가 명령 이름 위가 아니라 넓은 칸의 한가운데에 떠 있습니다.
- 수정 제안: theme_editor::leading_label처럼 왼쪽 정렬로 칸을 채웁니다.
- 검증 근거: keybinding-editor.rs 1084-1097은 남은 폭 전체를 add_sized로 잡은 Label입니다. add_sized는 가운데·justify 배치이고 egui Label은 layout의 horizontal_placement를 halign으로 써서(vendor label.rs 251-253) 글이 가운데에 옵니다. 원본 283행은 span flex-1로 왼쪽 시작입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-6: 키 바인딩 편집기(결과 없음) — 빈 안내 글

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/keybindings-editor/keybindings-editor.tsx:290): px-1 py-4 text-center text-xs: 가로 가운데, 위아래 여백 16
- native(native/taide-native-ui/src/keybinding-editor.rs:1145): 여백 없는 ui.label: 왼쪽 위에 붙음
- 보이는 차이: 검색 결과가 없으면 안내 글이 가운데가 아니라 목록 왼쪽 위 구석에 나옵니다.
- 수정 제안: ui_command_list::empty의 Compact 형식(위아래 16, 가운데, 12/16)을 muted 색으로 씁니다.
- 검증 근거: keybinding-editor.rs 1144-1150은 여백과 정렬 없는 ui.label입니다. 원본 keybindings-editor.tsx 290은 px-1 py-4 text-center text-xs입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-7: 키 바인딩 편집기(충돌 행) — 충돌 경고 글과 해제 버튼의 위치

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/settings/keybinding-row.tsx:76): flex items-center gap-1: 아이콘, 글, 버튼이 왼쪽부터 4px 간격으로 이어짐
- native(native/taide-native-ui/src/keybinding-editor.rs:1326): add_sized(남은 폭 전체)의 Label: 글은 칸 가운데, 버튼은 칸 오른쪽 끝
- 보이는 차이: 충돌한 행에서 경고 글이 아이콘과 떨어져 가운데에 뜨고 해제 버튼이 오른쪽 끝으로 밀립니다.
- 수정 제안: 글은 자기 폭만 차지하게 하고 넘칠 때만 남은 폭으로 줄입니다.
- 검증 근거: keybinding-editor.rs 1316-1338은 warning_width(남은 폭에서 아이콘·버튼·간격을 뺀 값)를 add_sized로 잡아 글이 가운데에 놓이고 해제 버튼이 오른쪽 끝으로 갑니다. 원본 keybinding-row.tsx 76-82는 gap-1로 이어 붙입니다. 충돌 행에서만 보입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-8: 키 바인딩 편집기(키로 검색) — 키 입력 상자의 글 위치와 모서리

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/keybindings-editor/keybindings-editor.tsx:229): text-left font-mono px-2 py-1 rounded-sm: 왼쪽 정렬, 높이 약 29.5, 모서리 4
- native(native/taide-native-ui/src/keybinding-editor.rs:924): add_sized(폭, 0)의 Button: 글이 가운데, 모서리와 높이를 지정하지 않음
- 보이는 차이: '키로 검색'을 켜면 안내 글과 입력한 키가 상자 왼쪽이 아니라 가운데에 나옵니다.
- 수정 제안: 왼쪽 정렬, 안쪽 여백 8/4, 모서리 4, 줄 높이 19.5로 그려 검색 입력과 같은 크기로 맞춥니다.
- 검증 근거: keybinding-editor.rs 924-929는 add_sized([width, 0.0]) 안의 Button이라 글이 가운데에 놓입니다. 원본 229행은 text-left px-2 py-1 rounded-sm입니다.
- 검증자의 정정(수정 제안보다 우선): 상자 높이도 크게 다릅니다. 높이를 주지 않아 egui 기본 최소 높이(약 18px)가 되고 원본 약 29.5px보다 낮습니다. 모서리는 평소 2(890행), hover·focus 때 6입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-9: 키 바인딩 편집기 — 검색 입력의 높이와 모서리

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/keybindings-editor/keybindings-editor.tsx:239): px-2 py-1 border rounded-sm, 글 13px 줄 19.5: 높이 약 29.5, 글 왼쪽 9, 모서리 4
- native(native/taide-native-ui/src/keybinding-editor.rs:940): TextEdit 여백 8/4, 13px 자연 줄 15: 높이 약 23, 글 왼쪽 8. 모서리는 평소 2(890행), hover와 초점 때 6
- 보이는 차이: 검색 입력이 원본보다 약 6px 낮아 옆 버튼(24)보다도 작고, 초점 여부에 따라 모서리 둥글기가 바뀝니다.
- 수정 제안: settings-view.rs panel_input처럼 세 상태의 모서리를 4로 맞추고 줄 높이 19.5와 테두리를 더한 높이를 씁니다.
- 검증 근거: TextEdit margin은 stroke를 포함한 크기입니다(vendor builder.rs 763-768). margin 8/4와 13px 줄 15로 높이 약 23, 글 왼쪽 8입니다. 원본 239행은 약 29.5, 왼쪽 9, 모서리 4이고 native 모서리는 평소 2, focus·hover 때 6입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-18: 테마 편집기 — 카드 제목과 토큰 행 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/settings/settings-section.tsx:16): 제목과 내용 사이 gap-4 = 16(card.tsx 9), 행 사이 gap-3 = 12. 행 32라 한 행의 주기는 44
- native(native/taide-native-ui/src/theme-editor.rs:650): item_spacing.y = ROW_GAP 8을 제목과 행에 모두 씀. 한 행의 주기는 40
- 보이는 차이: 토큰 목록이 원본보다 촘촘하고 제목과 첫 행이 8px 가깝습니다. 같은 카드를 쓰는 설정 화면과도 간격이 다릅니다.
- 수정 제안: 제목 뒤 16, 행 사이 12로 나누고 틀은 ui_card::show를 써서 옅은 그림자까지 맞춥니다.
- 검증 근거: theme-editor.rs 650은 item_spacing.y = ROW_GAP 8을 제목과 행에 함께 씁니다. 원본은 card.tsx gap-4 16, settings-section.tsx 16 gap-3 12이고 행은 32입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-19: 테마 편집기 — 카드 제목, 바뀐 토큰, 굵게 지정한 구문 토큰, 미리보기 제목의 굵기

- 판정: 확인, 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/theme/syntax-token-row.tsx:24): 굵게 지정하면 굵기 700, 바뀐 토큰은 500(23행, color-token-row.tsx 21), 카드 제목 600, 미리보기 제목 500(theme-editor.tsx 269)
- native(native/taide-native-ui/src/theme-editor.rs:845): 모두 strong(): 보통 굵기. 531, 651, 752행과 theme-live-preview.rs 133도 같음
- 보이는 차이: B 버튼으로 구문을 굵게 바꿔도 행의 글과 오른쪽 미리보기가 굵어지지 않고, 바뀐 토큰도 구분되지 않습니다.
- 수정 제안: 600, 500, 700에 맞는 글꼴(semibold, medium, bold, 미리보기는 code_bold)을 지정합니다.
- 검증 근거: theme-editor.rs 531, 651, 752, 845, 869와 theme-live-preview.rs 133이 strong()만 써서 굵기가 바뀌지 않습니다. 원본 syntax-token-row.tsx 23-24는 700/500, 제목은 600/500입니다. B 버튼을 눌러도 화면에서 굵어지지 않습니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs, native/taide-native-ui/src/theme-live-preview.rs

## settings-20: 테마 편집기(구문 행) — 굵게(B)·기울임(I) 버튼

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/features/theme/syntax-token-row.tsx:35): 24×24, 배경 없음, 테두리 app.border, rounded-sm 4, B는 굵기 700, hover 변화 없음, 켜지면 appSidebar.itemActive
- native(native/taide-native-ui/src/theme-editor.rs:876): egui Button: 평소 app.background로 채움, hover 때 itemHover, 모서리 6, 켜지면 list.activeBackground, B는 보통 굵기
- 보이는 차이: 카드 위에 배경색이 다른 네모 버튼이 행마다 두 개씩 떠 보이고 hover 때 색이 바뀝니다.
- 수정 제안: 평소와 hover를 투명으로, 켜짐을 itemActive로, 테두리를 app.border, 모서리를 4로 정하고 B에 bold 글꼴을 씁니다.
- 검증 근거: theme-editor.rs 875-879는 egui Button입니다. apply(74-80)와 전역 값 때문에 평소 app.background 채움, hover itemHover, 모서리 6, 선택은 selection.bg_fill(list.activeBackground)입니다. 원본 syntax-token-row.tsx 34-48은 배경 없음, app.border, rounded-sm, appSidebar.itemActive이고 hover 규칙이 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-21: 테마 편집기 — 테마 이름 입력

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/theme-editor/theme-editor.tsx:181): rounded-sm border px-2 py-1 text-sm font-medium: 높이 30, 글 왼쪽 9, 14/20, 굵기 500, 모서리 4
- native(native/taide-native-ui/src/theme-editor.rs:311): egui 기본 틀: 여백 4/2라 높이는 14px 자연 줄 + 4(약 21), 글 왼쪽 4, 굵기 400, 모서리 6, 폭 192
- 보이는 차이: 머리 줄의 이름 입력이 원본보다 약 9px 낮고 글이 테두리에 붙어 옆의 32px 버튼과 균형이 맞지 않습니다.
- 수정 제안: 높이 30, 여백 8/4 + 테두리 1, 모서리 4, medium 글꼴의 입력으로 바꿉니다. 초점 표시는 settings-16과 함께 정합니다.
- 검증 근거: theme-editor.rs 310-316은 margin 기본 4/2, 14px 글이라 높이 약 21, 모서리 6, 굵기 400입니다. 원본 theme-editor.tsx 181은 px-2 py-1 text-sm font-medium rounded-sm으로 높이 30입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-22: 테마 편집기 — 토큰 검색 입력

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/widgets/theme-editor/theme-editor.tsx:208): w-full rounded-sm border px-2 py-1 text-xs: 높이 26, 글 왼쪽 9, 모서리 4
- native(native/taide-native-ui/src/theme-editor.rs:400): egui 기본 틀: 높이 약 18, 글 왼쪽 4, 모서리 6
- 보이는 차이: 목록 맨 위의 검색 입력이 8px 낮아 납작하고 글이 왼쪽 테두리에 붙어 보입니다.
- 수정 제안: panel_input과 같은 26px 틀에 전체 폭을 씁니다.
- 검증 근거: theme-editor.rs 399-409는 margin 기본값이라 12px 글에 높이 약 18, 왼쪽 4, 모서리 6입니다. 원본 208행은 26, 9, 4입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-23: 색 선택기 — 색 값 입력

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/theme/color-picker.tsx:256): rounded-sm border px-2 py-1 font-mono text-xs: 높이 26, 고정폭 12px, 모서리 4. 잘못된 값이면 테두리가 status-error(257행)
- native(native/taide-native-ui/src/theme-color-picker.rs:405): egui 기본 틀: 높이 약 19, 본문 글꼴 13px, 모서리 6, 오류 때 테두리 색 변화 없음
- 보이는 차이: #rrggbb 값이 고정폭이 아닌 글꼴로 나오고 입력이 7px 낮으며, 잘못 입력해도 테두리가 빨갛게 되지 않습니다.
- 수정 제안: 26px 틀, monospace 12, 모서리 4로 바꾸고 hex_error일 때 테두리를 error 색으로 그립니다.
- 검증 근거: theme-color-picker.rs 405-410은 글꼴 지정이 없어 본문 13px 비례 글꼴, margin 4/2로 높이 약 19이고 hex_error 때 테두리 변화가 없습니다. 원본 color-picker.tsx 255-258은 font-mono text-xs px-2 py-1 rounded-sm, 오류 때 border-status-error입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-color-picker.rs

## settings-24: 색 선택기 — 채도·명도 상자와 색상 막대의 모서리, 손잡이 크기

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/theme/color-picker.tsx:210): 상자 rounded-sm 4, 막대 rounded-full(236행). 손잡이는 테두리 포함 지름 12(217행)와 14(242행)이고 그림자가 있음
- native(native/taide-native-ui/src/theme-color-picker.rs:319): 상자와 막대 모두 각진 사각형. 손잡이는 반지름 6과 7에 두께 2 선을 가운데로 그려 지름 14와 16, 그림자 없음(344, 381행)
- 보이는 차이: 색상 막대의 양 끝이 둥글지 않고 각져 있으며, 첫째와 마지막 색에서 손잡이가 막대 밖으로 나옵니다.
- 수정 제안: 그라데이션을 둥근 틀 안에 그리고 손잡이 선의 중심을 반지름 5와 6으로 옮기며 옅은 그림자를 더합니다.
- 검증 근거: theme-color-picker.rs 318-319, 371-378은 모서리 0이고 손잡이는 반지름 6·7에 선 2를 중심으로 그려 지름 14·16, 그림자가 없습니다. 원본 210-244행은 rounded-sm, rounded-full, size-3·3.5 테두리 포함 12·14, shadow입니다.
- 검증자의 정정(수정 제안보다 우선): 좌우 끝에서 손잡이가 막대 밖으로 나오는 것은 원본도 같습니다(-translate-x-1/2). 실제 차이는 각진 상자와 막대, 지름 2px 큼(색상 손잡이가 막대 위아래로 1px씩 넘침), 그림자 없음입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-color-picker.rs

## settings-25: 색 선택기 — 팝오버의 가로 위치

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/shared/ui/popover.tsx:22): align 기본값 center: 폭 208 상자가 색 버튼의 가운데에 맞춰 열림(color-picker.tsx 185는 align을 바꾸지 않음)
- native(native/taide-native-ui/src/theme-color-picker.rs:282): Popup 기본 정렬 BOTTOM_START(vendor popup.rs 202): 색 버튼의 왼쪽 끝에 맞춰 열림
- 보이는 차이: 색 버튼(#rrggbb 약 84px)을 누르면 상자가 원본보다 약 60px 오른쪽에 열려 미리보기 칸을 덮습니다.
- 수정 제안: Popup에 align(RectAlign::BOTTOM)을 지정합니다.
- 검증 근거: theme-color-picker.rs 282-289는 align을 지정하지 않아 BOTTOM_START(vendor popup.rs 202)입니다. 원본 popover.tsx 22는 align center이고 color-picker.tsx 185는 바꾸지 않습니다.
- 검증자의 정정(수정 제안보다 우선): 어긋남은 (208 - 버튼 폭 약 82)/2로 약 63px입니다. RectAlign::BOTTOM이 가운데 정렬입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-color-picker.rs

## settings-26: 색 선택기 — 값 이름 글과 오류 글의 크기, 입력과의 간격

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/theme/color-picker.tsx:247): text-[11px], 입력과 gap-1 = 4(246행). 오류 글도 11px(260행)
- native(native/taide-native-ui/src/theme-color-picker.rs:397): 크기 지정이 없어 본문 13px, 간격은 POPUP_GAP 12. 441행 오류 글도 13px
- 보이는 차이: 값 이름이 크고 입력과 떨어져 있어 서로 다른 묶음처럼 보입니다.
- 수정 제안: 이름과 오류 글을 11px로 하고 이름·입력·오류를 간격 4의 묶음으로 둡니다.
- 검증 근거: theme-color-picker.rs 397-404, 441-444는 크기 지정이 없어 13px이고 item_spacing.y는 POPUP_GAP 12(292)입니다. 원본 246-262행은 11px와 gap-1입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-color-picker.rs

## settings-31: 키 바인딩 편집기 — 목록 오른쪽 여백

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/keybindings-editor/keybindings-editor.tsx:292): pr-2: 행 오른쪽에 8px를 비움
- native(native/taide-native-ui/src/keybinding-editor.rs:1143): 여백 없이 행이 목록 폭 전체를 차지
- 보이는 차이: 스크롤할 때 나타나는 10px 막대가 행의 오른쪽 테두리와 해제 버튼 쪽을 덮습니다.
- 수정 제안: 목록 내용의 오른쪽에 8px 여백을 둡니다.
- 검증 근거: 원본 292행은 pr-2이고 native 1143-1166은 오른쪽 여백이 없습니다. 양쪽 모두 10px overlay 트랙이라 native에서는 행 오른쪽 끝이 전부 덮입니다.
- 검증자의 정정(수정 제안보다 우선): 해제 버튼은 행 안쪽 여백 12px + 테두리 1px 안이라 10px 트랙에 덮이지 않습니다. 트랙이 보일 때 행의 오른쪽 테두리와 여백만 덮입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-32: 키 바인딩 편집기 — 행·배지 모서리와 줄 높이, 필터 단추 높이

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/settings/keybinding-row.tsx:69): rounded-sm = 4(global.css 293), 글 12/16, 문맥 글 10/13.3이라 문맥이 있는 행은 약 45.3. 필터 단추 22(keybindings-editor.tsx 253)
- native(native/taide-native-ui/src/keybinding-editor.rs:36): ROW_RADIUS 2, 줄 높이 비율 1.5(44행)라 12/18과 10/15, 문맥이 있는 행 49. 필터 단추 24(427행)
- 보이는 차이: 행 모서리가 덜 둥글고 문맥이 있는 행이 약 4px, 필터 단추가 2px 높습니다.
- 수정 제안: ROW_RADIUS를 ui_tokens::RADIUS_SM으로, 줄 높이를 12/16과 10/13.33으로, 필터 단추를 22로 바꿉니다.
- 검증 근거: ROW_RADIUS 2(36), LINE_HEIGHT_RATIO 1.5(44, 1284·1294), 필터 단추 min 24(427)를 확인했습니다. 원본 rounded-sm은 4(global.css 293), 줄 16과 13.33, 필터 단추 22입니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs

## settings-33: 테마 편집기 — 색 버튼과 색 견본의 모서리

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/theme/color-picker.tsx:171): 버튼 rounded-sm 4, 견본 rounded-xs 2(174행)
- native(native/taide-native-ui/src/theme-color-picker.rs:24): TRIGGER_RADIUS 2, 견본 1(244행)
- 보이는 차이: 토큰 행마다 있는 색 버튼이 원본보다 각져 보입니다.
- 수정 제안: ui_tokens의 RADIUS_SM과 RADIUS_XS를 씁니다.
- 검증 근거: theme-color-picker.rs 24 TRIGGER_RADIUS 2, 244-248 견본 1입니다. 원본 color-picker.tsx 171·174는 rounded-sm 4, rounded-xs 2입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-color-picker.rs

## settings-34: 테마 편집기 — 머리 줄의 돌아가기·이름·변경 수 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/theme-editor/theme-editor.tsx:172): flex items-center gap-3 = 12
- native(native/taide-native-ui/src/theme-editor.rs:297): ROW_GAP 8
- 보이는 차이: 머리 줄의 세 요소가 4px씩 붙어 있습니다. 스니펫 편집기의 머리 줄은 12입니다.
- 수정 제안: 왼쪽 묶음의 간격을 12로 하고 오른쪽 버튼 묶음만 8로 둡니다.
- 검증 근거: theme-editor.rs 297은 ROW_GAP 8입니다. 원본 theme-editor.tsx 172는 gap-3입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-35: 테마 편집기 미리보기 — 탭 줄, 코드 줄, ANSI 색 칸

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/theme/theme-live-preview.tsx:27): 탭 줄 px-1 pt-1(아래 여백 없음), 탭 위 모서리 4, 코드 줄 주기 18, 색 칸 12에 모서리 4이고 세로 주기 16(71-75행)
- native(native/taide-native-ui/src/theme-live-preview.rs:76): 탭 줄 네 면 여백 4, 각진 탭, 코드 줄 최소 18 + 2 = 20, 색 칸 모서리 2이고 Grid 최소 행 높이 때문에 세로 주기 22
- 보이는 차이: 탭 아래에 4px 띠가 남아 탭이 편집기와 떨어져 보이고, 코드와 색 칸의 줄 사이가 넓습니다.
- 수정 제안: 탭 줄의 아래 여백을 0으로, 탭 위 모서리를 4로, 줄 높이를 16으로 정하고 Grid의 min_row_height를 12로 지정합니다.
- 검증 근거: theme-live-preview.rs 74-76은 네 면 여백 4, 탭은 각짐, 코드 줄은 horizontal 최소 18 + 간격 2, 색 칸은 Grid 최소 행 18 + 4, 모서리 2입니다. 원본 27-34행과 71-75행은 pt-1, rounded-t-sm, 주기 18, 색 칸 주기 16과 모서리 4입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-live-preview.rs

## settings-36: 테마 편집기 미리보기 — 미리보기 제목·안내 글·미리보기 상자 사이 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/theme-editor/theme-editor.tsx:269): 제목 아래 mb-2 = 8, 안내 글 아래 mb-3 = 12(270행)
- native(native/taide-native-ui/src/theme-editor.rs:524): 세로 간격을 정하지 않음. 바깥에서 바꾸지 않았다면 egui 기본 3
- 보이는 차이: 제목과 안내 글, 상자가 원본보다 서로 붙어 보입니다. 바깥 화면이 넘기는 간격 값은 끝까지 추적하지 못했습니다.
- 수정 제안: 제목 뒤 8, 안내 글 뒤 12를 직접 지정합니다.
- 검증 근거: theme-editor.rs 522-546은 세로 간격을 정하지 않습니다. 설정 탭 경로에서 item_spacing.y를 바꾸는 곳을 찾지 못했고(shell.rs의 재정의는 툴팁·rail·welcome 등 다른 화면), egui 기본 3이 적용됩니다. 원본은 mb-2, mb-3입니다.
- 고칠 파일 후보: native/taide-native-ui/src/theme-editor.rs

## settings-37: 스니펫 편집기 — 입력 아래 안내 글의 줄 높이

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/snippet/snippet-entry-editor.tsx:51): text-[11px]이고 줄 높이는 물려받은 1.5라 16.5. 63, 85행도 같음
- native(native/taide-native-ui/src/snippet-editor.rs:1370): size(11)만 지정해 자연 줄 높이로 그림
- 보이는 차이: 안내 글마다 몇 px씩 낮아 카드 높이가 작고, 여러 줄이면 줄 사이가 좁습니다.
- 수정 제안: line_height(Some(16.5))를 지정합니다.
- 검증 근거: snippet-editor.rs 1369-1375는 size만 지정합니다. 원본 snippet-entry-editor.tsx 51·63·85는 text-[11px]에 상속 줄 높이 1.5라 16.5입니다.
- 고칠 파일 후보: native/taide-native-ui/src/snippet-editor.rs

## settings-41: 설정, 키 바인딩 편집기, 테마 편집기 — 줄어든 이름에 뜨는 전체 이름 도움말

- 판정: 확인, 두드러짐 low, 종류 extra
- 원본(old-taide/src/features/settings/keybinding-row.tsx:71): truncate만 있고 도움말이 없음
- native(native/taide-native-ui/src/keybinding-editor.rs:1281): egui Label의 show_tooltip_when_elided 기본값이 참(vendor label.rs 42)이라 전체 글이 egui 기본 도움말로 뜸. left_label과 leading_label을 쓰는 이름도 같음
- 보이는 차이: 이름이 …로 줄어든 행에 포인터를 올리면 원본에 없는 도움말이 앱의 툴팁과 다른 모양으로 나옵니다.
- 수정 제안: 원본에 맞추려면 이 Label들에 show_tooltip_when_elided(false)를 지정합니다.
- 검증 근거: egui Label의 show_tooltip_when_elided 기본값은 참이고(vendor label.rs 42, 285-294) keybinding-editor.rs 1281-1297, left_label, leading_label이 truncate를 씁니다. 원본 keybinding-row.tsx 71-74는 truncate만 있습니다.
- 고칠 파일 후보: native/taide-native-ui/src/keybinding-editor.rs, native/taide-native-ui/src/settings-code-view.rs, native/taide-native-ui/src/theme-editor.rs
