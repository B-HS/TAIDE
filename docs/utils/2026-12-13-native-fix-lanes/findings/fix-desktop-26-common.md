# fix-desktop-26-common 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 14건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## shell-1: 팔레트·확인 대화상자가 열린 동안의 셸 — 뒤쪽 화면 전체의 밝기

- 판정: 확인, 두드러짐 high, 종류 state
- 원본(old-taide/src/shared/ui/dialog.tsx:33): modal-scrim(app.shadow 의 50%)만 덮고 셸은 불투명 그대로
- native(native/taide-native-app/src/application.rs:1995): add_enabled_ui(false)로 셸 전체를 그려 egui disabled_alpha 0.5가 곱해짐. 그 뒤로 창 지움색 #1e1e2e(window-state.rs 23, 테마와 무관)가 비침. 팔레트, 작업 실행, 키바인딩 편집기, 저장 안 된 탭 닫기, 파일 삭제 확인, 시스템 사용량에서 모두 발생하고 workspace_busy·삭제 진행 중(1720-1729)에도 잠깐 발생
- 보이는 차이: ⌘P·⌘⇧P 를 누를 때마다 뒤 화면 글자와 선이 한꺼번에 반쯤 흐려짐. 밝은 테마는 흰 바탕이 회색(#fff 는 약 #8f8f97)으로 어두워짐. 경로로 열기·그룹 대화상자에서는 흐려지지 않아 서로도 다름
- 수정 제안: 입력만 막고 그리기는 불투명하게 유지. status-error-banner.rs 144-146처럼 disable 뒤 set_opacity(1.0)을 셸 진입에 적용하고, 셸 안에서 스스로 비활성인 위젯의 흐림은 유지되는지 확인. 2026-10-06 배치 2부터 '실기 뒤 결정'으로 열려 있던 항목(06-decisions 9절 7번)
- 검증 근거: application.rs 1994-2003의 add_enabled_ui(false)가 egui disable()(vendor/egui-input/src/ui.rs 500-506)을 거쳐 셸 painter에 0.5를 곱하고, shell.rs 511의 app.background도 반투명해져 clear_color #1e1e2e가 비칩니다. 06-decisions 9절 7번은 '미해결'이라 이미 정한 다름이 아닙니다.
- 검증자의 정정(수정 제안보다 우선): 수정안 주의: ui-button.rs 424-441의 add()는 셸이 비활성일 때 parent_opacity를 old_opacity / disabled_alpha로 계산합니다. disable 뒤 set_opacity(1.0)만 하면 그 값이 2.0이 되어, 스스로 비활성인 공용 버튼은 모달 중에 흐림이 사라집니다. 두 곳을 함께 고쳐야 합니다.
- 고칠 파일 후보: native/taide-native-app/src/application.rs, native/taide-native-ui/src/ui-button.rs

## shell-9: 환영 화면(빈 pane, Welcome 탭) — 단축키 카드의 설명 문구

- 판정: 확인, 두드러짐 medium, 종류 text
- 원본(old-taide/src/features/welcome/welcome-screen.tsx:120): t(entry.descriptionKey) 를 매 렌더에서 번역해 언어를 바꾸면 바로 바뀜
- native(native/taide-native-ui/src/welcome.rs:40): 캐시를 keymap 재지정 문자열로만 비교. 언어가 바뀌어도(domains/settings.rs 1048 self.locale 교체) 옛 문구를 돌려주고, 창 다시 읽기의 invalidate 도 이 캐시를 지우지 않음
- 보이는 차이: 설정에서 언어를 바꾸면 환영 화면의 다른 글은 새 언어인데 단축키 설명 6줄은 앱을 다시 켜거나 단축키를 바꿀 때까지 이전 언어로 남음
- 수정 제안: 캐시 키에 locale id(또는 locale revision)를 더함
- 검증 근거: welcome.rs Shortcuts::rows의 캐시 키가 overrides 문자열뿐이고, settings.rs의 self.locale 교체나 window reload의 welcome.invalidate()(app welcome.rs 37)도 shortcuts 캐시를 지우지 않습니다.
- 고칠 파일 후보: native/taide-native-ui/src/welcome.rs

## shell-11: toast — 제목과 동작 버튼 글자 굵기

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(node_modules/sonner/dist/styles.css:142): [data-title] font-weight 500, 192행 [data-button] font-weight 500
- native(native/taide-native-ui/src/toast.rs:1614): 제목과 설명 모두 FontId::proportional(13) 보통 굵기, 동작 글자(878행)도 보통 굵기 12
- 보이는 차이: 알림 제목이 원본보다 가늘고 설명과 굵기 차이가 없음. fix-desktop-17 button-sweep 7절에 남겨 둔 항목이 그대로 있음
- 수정 제안: 제목과 동작 라벨에 font_families::medium 을 사용. 폭이 늘어나므로 줄바꿈 폭 계산도 같은 글꼴로 함
- 검증 근거: sonner styles.css의 title·button은 font-weight 500이고 toast.rs의 layout은 FontId::proportional 보통 굵기입니다. fix-desktop-17 button-sweep 147행은 '다시 고칠 때'로 미룬 항목입니다.
- 검증자의 정정(수정 제안보다 우선): 굵기 차이라 low. font_families::medium은 &Ui를 받으므로 Context 기반 layout용 경로가 필요합니다.
- 고칠 파일 후보: native/taide-native-ui/src/toast.rs, native/taide-native-ui/src/font-families.rs

## shell-15: 그룹 대화상자, 표시 편집 대화상자 — 입력 앞의 이름 글 누름

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/features/project/project-group-dialog.tsx:70): label 이 이름 글과 input 을 감싸 글을 눌러도 입력에 초점. 표시 편집은 project-display-dialog.tsx 142(뒤 안내 글도 포함)
- native(native/taide-native-ui/src/project-group-dialog.rs:181): ui.label 만 그려 누름을 받지 않음. 표시 편집은 project-display-dialog.rs 412와 435
- 보이는 차이: 이름 글이나 안내 글을 눌러도 입력칸에 커서가 들어가지 않음. 표시 방식 라디오는 글을 눌러도 동작함
- 수정 제안: input_row 에서 이름·안내 글의 클릭을 받아 해당 입력에 request_focus. 설정 화면과 같은 도우미로 묶음
- 검증 근거: project-group-dialog.rs 181과 project-display-dialog.rs의 label_field는 ui.label만 그립니다. 원본은 label 요소가 input을 감쌉니다.
- 검증자의 정정(수정 제안보다 우선): fix-desktop-20 dialogs-previews QA 5절에 '기존 차이, 이번에는 배치만 맞춤'으로 적혀 있습니다. 범위 때문에 미룬 것이며 설계 결정은 아닙니다. 이름 글을 누르는 일은 드물어 low입니다.
- 고칠 파일 후보: native/taide-native-ui/src/project-group-dialog.rs, native/taide-native-ui/src/project-display-dialog.rs

## shell-16: 표시 편집 대화상자 — 표시 방식 라디오 단추

- 판정: 미정, 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/project/project-display-dialog.tsx:98): 꾸밈 없는 input type=radio(WebKit 기본 모양), 글과의 간격 gap-1.5 = 6px
- native(native/taide-native-ui/src/project-display-dialog.rs:165): egui ui.radio: 지름 14px, 바탕 button.background, 테두리 panel.inputBorder, 안쪽 점 button.foreground, 간격 icon_spacing 4px
- 보이는 차이: 고른 항목이 시스템 강조색 원이 아니라 버튼색 원 안의 작은 점으로 보이고 글이 2px 더 붙음. 원본 WebKit 라디오의 정확한 크기와 색은 실행하지 못해 확인하지 못함
- 수정 제안: 원본 화면을 한 번 확인한 뒤 라디오를 직접 그리는 공용 부품으로 바꾸고 간격을 6으로 맞춤
- 검증 근거: 글과의 간격(원본 gap-1.5 = 6px, native icon_spacing 4px)과 egui 자체 그리기인 것은 코드로 확인됩니다. 원본 WebKit 라디오의 실제 크기·색은 코드로 정할 수 없습니다.
- 검증자의 정정(수정 제안보다 우선): 확정된 부분은 간격 2px입니다. 모양 교체는 원본 화면을 확인한 뒤 정해야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/project-display-dialog.rs

## shell-17: 시스템 사용량 대화상자 — 묶음 제목(APP, TERMINAL 등)

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/widgets/system-usage-modal/system-usage-modal.tsx:55): px-1(왼쪽 4px), 10px, font-semibold, tracking-wide 0.25px. 열 제목(42행)도 tracking-wide
- native(native/taide-native-ui/src/system-usage-view.rs:385): RichText.strong() 은 색만 바꾸는 속성이라 보통 굵기, 왼쪽 여백 0, 자간 0
- 보이는 차이: 묶음 제목이 굵지 않고 원본보다 4px 왼쪽에서 시작해 행과 구분이 약함
- 수정 제안: font_families::semibold 와 extra_letter_spacing 0.25 를 쓰고 왼쪽 4px 여백을 둠. 열 제목에도 같은 자간
- 검증 근거: system-usage-view.rs 383-387은 .strong()(색만 변경)이고 semibold, 자간, px-1 여백이 없습니다. 원본 55행은 font-semibold tracking-wide px-1입니다.
- 검증자의 정정(수정 제안보다 우선): 자주 열지 않는 대화상자라 low입니다.
- 고칠 파일 후보: native/taide-native-ui/src/system-usage-view.rs

## shell-18: 작업 실행 대화상자 — 검색어와 일치한 글자의 강조

- 판정: 확인, 두드러짐 low, 종류 extra
- 원본(old-taide/src/widgets/task-runner/task-runner-dialog.tsx:64): 작업 이름을 강조 없이 그대로 표시
- native(native/taide-native-ui/src/command-palette.rs:804): indices 에 일치 위치를 넣어 semibold 와 panel.matchHighlight 색으로 칠함
- 보이는 차이: 작업 이름을 검색하면 일치한 글자가 노란색 계열로 굵게 보임. 원본은 변화 없음
- 수정 제안: RunTask 항목의 indices 를 빈 목록으로 둠. 같은 방식의 코드 렌즈·들여쓰기 목록은 Monaco 원본 강조와 따로 대조
- 검증 근거: 원본 task-runner-dialog.tsx는 item.label을 그대로 그리고, command-palette.rs의 RunTask 항목은 ranked.matched.indices를 넣어 강조합니다.
- 검증자의 정정(수정 제안보다 우선): 검색어를 칠 때만 보여 low입니다.
- 고칠 파일 후보: native/taide-native-ui/src/command-palette.rs

## shell-22: 상태바, 시스템 사용량 대화상자 — 글자 크기 조절 -/+ 버튼, 사용량 버튼, 사용량 행의 hover 모서리

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/window/font-size-stepper.tsx:16): rounded-sm = --radius-sm(0.375rem - 2px) = 4px. status-bar.tsx 165, system-usage-modal.tsx 62도 같음
- native(native/taide-native-app/src/status-editor.rs:25): CORNER_RADIUS 2. taide-native-ui/src/system-usage-view.rs 38 SMALL_RADIUS 2. 같은 상태바의 오류 수 버튼은 4
- 보이는 차이: hover 배경의 모서리가 덜 둥글고 바로 옆 오류 수 버튼과도 다름
- 수정 제안: 두 상수를 ui_tokens::RADIUS_SM(4)로 교체
- 검증 근거: global.css의 --radius 0.375rem에서 radius-sm은 4px입니다. status-editor.rs 25와 system-usage-view.rs 38은 2이고 ui_tokens RADIUS_SM은 4입니다.
- 고칠 파일 후보: native/taide-native-app/src/status-editor.rs, native/taide-native-ui/src/system-usage-view.rs

## shell-24: rail +, 탭 줄 + 메뉴 — 메뉴가 열리는 시점

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(node_modules/@radix-ui/react-dropdown-menu/dist/index.mjs:77): 주 버튼을 누르는 순간(pointerdown) 열림
- native(native/taide-native-ui/src/ui-menu.rs:303): egui Popup::menu 라 버튼을 뗄 때 열림(shell.rs 1465, 2204). 바깥도 클릭이 끝나야 닫힘
- 보이는 차이: 길게 누르면 뗄 때까지 메뉴가 나오지 않고, 우클릭 메뉴(누를 때 열림)와 시점이 다름. fix-desktop-16 menus 5절에 남긴 차이가 그대로 있음
- 수정 제안: ui_menu::dropdown 에 누름으로 여닫는 경로를 두고 context_menu 의 바깥 누름 닫기를 함께 사용
- 검증 근거: Radix DropdownMenuTrigger는 pointerdown에 열고(index.mjs 77-81), egui Popup::menu는 클릭(놓을 때)에 엽니다. fix-desktop-16 menus QA 5절은 '이번 묶음 밖'이라 미룬 것입니다.
- 고칠 파일 후보: native/taide-native-ui/src/ui-menu.rs, native/taide-native-ui/src/shell.rs

## shell-25: 모든 메뉴 — 나타나고 사라지는 전환

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/shared/ui/dropdown-menu.tsx:28): 열 때 150ms ease 로 투명도 0에서 1, 크기 95%에서 100%, 8px 미끄러짐. 닫을 때 150ms 흐려짐과 축소
- native(native/taide-native-ui/src/ui-menu.rs:308): egui Popup 기본 fade 만 있음(popup.rs 208, animation_time 0.2). 크기와 이동이 없고 닫을 때는 즉시 사라짐
- 보이는 차이: 메뉴가 커지며 나오는 움직임이 없고 닫힐 때 뚝 사라짐. 대화상자와 tooltip 은 원본 전환을 이미 재현함
- 수정 제안: tooltip-motion 의 Motion 을 메뉴 popup 에 연결해 150ms 열기·닫기 전환을 적용
- 검증 근거: 원본 dropdown·context menu는 fade, zoom 95%, slide와 닫기 전환이 있고 ui-menu는 egui 기본 fade-in만 씁니다.
- 고칠 파일 후보: native/taide-native-ui/src/ui-menu.rs

## shell-29: 그룹 대화상자, 표시 편집 대화상자 — 고른 색 단추의 안쪽 테두리

- 판정: 확인, 두드러짐 low, 종류 color
- 원본(old-taide/src/features/project/project-group-dialog.tsx:95): ring-2 ring-offset-1: 1px 틈을 Tailwind 기본 흰색(#fff)으로 채우고 바깥에 강조색 2px
- native(native/taide-native-ui/src/project-display-dialog.rs:527): 1px 틈을 칠하지 않아 대화상자 바탕이 보임, 바깥 강조색 2px 은 같음
- 보이는 차이: 어두운 테마에서 고른 색 둘레의 흰 1px 선이 없음. 2026-10-26 project-groups 문서의 남은 항목
- 수정 제안: 고른 단추에 반지름 + 0.5 위치의 흰색 1px 원을 먼저 그림
- 검증 근거: Tailwind ring-offset 기본색은 #fff이고 project-display-dialog.rs 525-531은 바깥 고리만 그립니다. 2026-10-26 project-groups의 '남은 범위' 항목입니다.
- 고칠 파일 후보: native/taide-native-ui/src/project-display-dialog.rs

## shell-30: 모든 대화상자, 상태바 — 닫기 X, -/+, LSP 상태, 단축키 그림의 선 끝

- 판정: 확인, 두드러짐 low, 종류 icon
- 원본(old-taide/src/shared/ui/dialog.tsx:83): lucide XIcon 16px, stroke-linecap round. -/+ 는 font-size-stepper.tsx 32, 52
- native(native/taide-native-ui/src/ui-dialog.rs:1072): paint_close 가 line_segment 두 개로 직접 그려 선 끝이 각짐. status-editor.rs 218, lsp-status.rs 85도 직접 그린 선
- 보이는 차이: X 와 + 의 끝이 둥글지 않고 양 끝이 약 0.5px 짧음. 탭·slot·toast 의 X 는 이미 lucide 그림으로 고쳤는데 이 자리만 남음
- 수정 제안: lucide_icons::paint 로 교체(X 와 Plus 는 있고 Minus, CircleCheck, CircleX, Keyboard 는 SVG 추가 필요)
- 검증 근거: ui-dialog.rs paint_close, status-editor.rs의 -/+, lsp-status.rs가 line_segment/Shape::line으로 직접 그려 둥근 끝이 없습니다.
- 검증자의 정정(수정 제안보다 우선): 차이는 1px 안팎이라 아주 작습니다. LSP 성공 아이콘은 끝 모양보다 체크 좌표가 다른 것이 더 큽니다(missed-shell-1).
- 고칠 파일 후보: native/taide-native-ui/src/ui-dialog.rs, native/taide-native-app/src/status-editor.rs, native/taide-native-app/src/lsp-status.rs, native/taide-native-ui/src/lucide-icons.rs

## missed-shell-1: 상태바 — LSP 정상 상태의 체크 원 아이콘

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/window/status-bar.tsx:118): CheckCircle2 size-3 = lucide circle-check: 원 r10과 path 'm9 12 2 2 4-4', 즉 (9,12)-(11,14)-(15,10), 둥근 끝
- native(native/taide-native-app/src/lsp-status.rs:95): 직접 그린 선 (16,9)-(10.5,14.5)-(8,12). viewbox 24 안에서 폭 8, 높이 5.5(원본은 6, 4)
- 보이는 차이: 상태바의 체크 표시가 12px 아이콘에서 약 4.0x2.75px로, 원본 3.0x2.0px보다 크고 위치가 달라 원 안이 빽빽해 보입니다.
- 수정 제안: lucide_icons에 CircleCheck SVG를 더해 paint로 바꾸거나 좌표를 (9,12),(11,14),(15,10)으로 고칩니다.

## settings-15: 설정, 새 스니펫 파일 대화상자 — 체크와 아래 화살표 그림

- 판정: 확인, 두드러짐 medium, 종류 icon
- 원본(old-taide/src/features/settings/option-picker.tsx:58): lucide ChevronDown과 Check, size-4: 24칸에 선 2라 16px에서 선 1.33, 끝이 둥긂. Check는 (4,12)-(9,17)-(20,6)
- native(native/taide-native-ui/src/settings-view.rs:81): CHECK_STROKE 2.0, CHECK_POINTS 0.2/0.5, 0.4/0.7, 0.8/0.3. 1626, 2079행과 settings-code-view.rs 728이 씀
- 보이는 차이: 고르기 버튼의 화살표와 선택된 테마·셸·목록 항목의 체크가 원본보다 1.5배 굵고, 체크는 약간 작습니다.
- 수정 제안: lucide의 두 SVG를 아이콘 레지스트리에 넣어 16px로 그립니다.
- 검증 근거: CHECK_STROKE 2.0(settings-view.rs 81)을 1626-1631, 2079-2086, settings-code-view.rs 728-733이 씁니다. 원본 lucide 16px는 선 약 1.33이고 끝이 둥급니다. lucide-icons.rs에는 ChevronDown과 Check가 없습니다.
- 검증자의 정정(수정 제안보다 우선): 아래 화살표 좌표는 lucide와 같고 다른 것은 선 굵기와 끝 모양입니다. 크기가 작은 것은 check뿐입니다(0.6 대 0.67 폭).
- 고칠 파일 후보: native/taide-native-ui/src/settings-view.rs, native/taide-native-ui/src/settings-code-view.rs, native/taide-native-ui/src/lucide-icons.rs
