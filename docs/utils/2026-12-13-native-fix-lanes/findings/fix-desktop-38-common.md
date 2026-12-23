# fix-desktop-38 common: 기능 점검에서 나온 결함 전문

점검 실행 wf_1d3d4f6a-fc3(2026-12-23). 표의 정본은 findings/2026-12-23-function-audit.json 입니다.

### language3-1. 일본어 화면에서 일본어 글자가 같은 줄의 영문보다 약 3pt 위로 떠 보임(설정, 탭, 제목 줄, 목록 상자, 입력 안내 글, Git 그래프, 검색 결과 수)

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/scenarios/ja2x.json
- 순서: 1) language 를 ja 로 두고 실행 2) ⌘, 로 설정을 열고 "通知" 를 누름 3) "OS 通知", "LSPサーバー", "GitHub 同期" 와 탭·창 제목의 "設定" 을 봄. 다른 화면은 같은 폴더의 git-ja.json("13日前"), sideb-ja.json("14 件の結果、1 ファイル"), pal-ja.json("ファイル名で検索…")
- 원본 동작: 원본은 브라우저가 대체 글꼴도 한 줄의 기준선에 맞춥니다. native 에서도 line_text 를 거치는 곳(단추, 메뉴, 상태 표시줄, 대화상자 제목)은 정상이고, 그 자리에서는 가나의 아래 끝이 영문 기준선보다 조금 아래에 있습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/shots/ja2x-lsp.png 의 "gem インストール").
- native 결과: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-language3/shots/ja2x-settings.png(배율 2). "GitHub 同期" 에서 영문의 아래 끝은 y=890, 한자의 아래 끝은 y=886 이고, "LSPサーバー" 는 710 과 705 입니다. 정상으로 그려진 "gem インストール" 과 견주면 6~7px(약 3pt) 위에 있습니다. 한 문장 안에서 "macOS", "TAIDE" 만 아래로 처져 보이고, 탭·목록 상자·설정 목차의 글도 상자 위쪽으로 치우칩니다. 한국어는 차이가 1px 안팎이라 눈에 띄지 않습니다. 배율 1 은 같은 폴더의 set-ja-03.png.
- 원인(점검자): epaint 0.36.2 text/font.rs:587 이 글꼴 높이를 ascent - descent + line_gap 으로 잡고, text/text_layout.rs:977-984 가 대체 글꼴 글자를 그 높이의 가운데에 맞춥니다. Hiragino Sans 는 줄 간격 값이 커서 글자가 위로 밀리는 것으로 보입니다(글꼴 값은 직접 재지 않음). 이를 바로잡는 native/taide-native-ui/src/line-text.rs 를 ui-menu, ui-button, ui-dialog, toast 등 일부 파일만 쓰고, settings-view.rs, 탭, 제목 줄, 입력 안내 글은 ui.label 이나 TextEdit 을 그대로 씁니다. 검사 native/taide-native-app/src/ui-fonts.rs:562 는 한글 한 글자만 봅니다.
- 고치는 방법(점검자 제안): 글자를 그리는 공통 경로에서 기준선을 맞춥니다. 대체 글꼴의 줄 간격을 배치에서 빼거나(FontTweak 의 y_offset 등), line_text 를 라벨·탭·제목 줄·목록 상자·입력 안내 글에 모두 적용합니다. ui-fonts.rs 의 기준선 검사에 일본어 글자를 더합니다. fix-desktop-28 의 settings-13(줄 높이)과 같은 줄을 고치므로 함께 보는 편이 좋습니다.
- 재현 확인자의 근거: 배율 2로 다시 돌려 재현했습니다(audit-language3/shots/verify-base-settings-ja.png, verify-base-lsp-ja.png, verify-base-git-ja.png). 설정 목차의 "GitHub 同期", "LSPサーバー", 본문의 "OS 通知", 설정 탭, 제목 줄, Git 그래프의 "13日前"에서 가나·한자가 영문보다 눈에 띄게 위에 있습니다. 상태 표시줄과 단추는 정상입니다. 한국어(verify-base-settings-ko.png)는 눈에 띄지 않습니다. native ui-fonts.rs 562-620의 기준선 검사는 "x\u{AC00}" 두 글자만 봅니다. 원본은 브라우저의 기준선 정렬이며 실행해 보지는 않았습니다. 원인 구조(대체 글꼴을 높이 가운데에 놓고, line_text로 그리지 않는 글에는 어긋남이 남음)는 lane 26 QA 문서(2026-12-22-native-lane-fix-desktop-26-foundation.md 52행)에 한글 1px로만 적혀 있습니다. 2차 lane finding과 앞선 점검 기록에는 일본어의 큰 어긋남이 없습니다. 6~7px 수치는 화소로 다시 재지 못했고(PIL 없음) 눈으로 확인했습니다.

### settings-3. 언어를 일본어로 바꾸면 UI의 가나·한자가 같은 줄의 라틴 글자보다 약 3px 위에 그려짐

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/scenarios/l02.json
- 순서: 설정 > 언어 > 日本語를 고르고 설정 화면, 목차, Git 패널을 봅니다. 2배 배율은 scenarios/l03.json입니다.
- 원본 동작: 원본은 WebKit이 한 줄의 여러 글꼴을 기준선에 맞춰 그리므로 'LSPサーバー', 'Claude Code フック'의 아래가 나란합니다(CSS 동작 기준이며, 원본의 일본어 캡처는 없습니다).
- native 결과: 'LSPサーバー', 'GitHub 同期', 'Zen モードで…', 'Claude Code が…', Git 그래프의 '13日前'에서 일본어만 위로 떠 글이 두 단으로 보입니다. 일본어만 있는 단추와 목차 글도 칸 위쪽으로 치우칩니다(shots/l02-ja2.png, l02-ja-git.png, 2배 확대 l03-crop.png, ps2.png). 한국어와 영어 화면은 정상이고, 편집기 본문의 '長い行'도 정상으로 보입니다.
- 원인(점검자): 일본어 로케일에서 대체 글꼴이 히라기노(ヒラギノ角ゴシック W4.ttc)가 됩니다. 이 글꼴은 hhea가 ascent 880, descent -120, lineGap 500(1000 기준)입니다. epaint 0.36.2는 글꼴 높이에 lineGap을 넣고(src/text/font.rs:565, 587) 대체 글꼴을 기준선이 아니라 높이의 가운데로 맞춥니다(src/text/text_layout.rs:977-984). SFNS(ascent 0.967, descent 0.211)와 계산하면 약 0.25em, 12px 글자에서 3px 위로 올라갑니다. native/taide-native-app/src/ui-fonts.rs:105-131의 load는 이 차이를 보정하지 않습니다.
- 고치는 방법(점검자 제안): ui-fonts.rs에서 대체 face를 넣을 때 hhea 값으로 기준선 차이를 계산해 FontData.tweak의 세로 오프셋에 넣습니다. 굵기별 face와 Hiragino Sans GB도 lineGap이 500이라 함께 적용합니다. 검사는 'A'와 'ア'가 한 줄에 있을 때 두 글자의 기준선 y가 같은지 봅니다.
- 재현 확인자의 근거: language=ja, 배율 2로 재현했습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-settings/shots/verify-s3-set.png, verify-s3-git.png). 'LSPサーバー', 'GitHub 同期', Git 그래프 '13日前'에서 일본어가 눈에 띄게 위로 뜹니다. 픽셀 측정에서 LSP 아래끝 y=806, サーバー 아래끝 y=801이며, 가나는 원래 기준선보다 약간 아래로 내려가므로 실제 어긋남은 약 3pt입니다. hhea를 직접 읽었습니다. Hiragino W4와 Sans GB는 880/-120/500(upem 1000), SFNS는 1980/-432/0(upem 2048)입니다. epaint 0.36.2 text_layout.rs는 대체 글꼴을 높이 가운데로 맞추므로 계산값 약 0.25em과 일치합니다. 원본 global.css:315에는 일본어 글꼴 지정이 없어 WebKit이 기준선에 맞춥니다(원본 일본어 캡처는 없어 이 부분은 CSS 동작 기준입니다). 2차 lane finding에는 없습니다.

### migration-3. 언어가 일본어이면 일본어 글자가 영문·숫자보다 약 3pt 위에 떠서 섞인 문장이 어긋남

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-migration/scenarios/m08-ja.json
- 순서: settings.language를 ja로 두고 설정의 AI 절과 Git 패널을 봅니다. m07-settings.json(밝은 테마, 배율 1)과 m08-ja.json(기본 테마, 배율 2)에서 모두 나왔습니다.
- 원본 동작: 원본은 브라우저가 대체 글꼴도 같은 baseline에 놓으므로 "GitHub 同期", "13日前"이 한 줄로 보여야 합니다. 원본의 일본어 캡처는 없어 브라우저의 글자 배치 규칙을 근거로 했습니다.
- native 결과: 제목 줄의 "設定 — play", 목차의 "LSPサーバー"와 "GitHub 同期", AI 절의 Codex 안내문, Git 그래프의 "13日前"에서 일본어만 위로 올라가 있습니다. 입력칸과 버튼 안의 일본어도 위로 치우칩니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-migration/shots/m08-ja.png, m08-ja-git.png, m07-4-ai.png, m07-5-keys.png). 한국어 화면에서는 눈에 띄지 않습니다.
- 원인(점검자): epaint는 대체 글꼴의 글자를 baseline이 아니라 그 글꼴 높이의 가운데에 놓습니다(/Users/hyunseokbyun/development/TAIDE/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-26-foundation.md 52행, 한글 1px로 기록). Hiragino Sans의 ascent와 높이가 시스템 글꼴과 더 많이 달라 차이가 커진 것으로 추정합니다. native/taide-native-ui/src/line-text.rs의 centered를 거치지 않는 글에 남습니다.
- 고치는 방법(점검자 제안): 글꼴을 등록할 때(native/taide-native-app/src/ui-fonts.rs, terminal_fonts.rs) CJK 대체 글꼴마다 기준 글꼴과의 차이로 FontTweak의 세로 위치를 보정하면 모든 글에 한 번에 적용됩니다. line-text.rs의 보정과 겹치지 않는지 함께 확인합니다.
- 재현 확인자의 근거: verify-m08.json 을 돌려 PNG 와 확대 크롭으로 확인했습니다. 'LSPサーバー', 'GitHub 同期', 'Codex' 안내문, Git 그래프의 '13日前' 에서 일본어만 눈에 띄게 위로 떠 있습니다. 배율 2 에서 글자 아래끝은 GitHub 890 대 同期 887, LSP 710 대 サーバー 706 px 입니다. 한자와 가나는 baseline 이 맞으면 라틴 글자보다 조금 아래로 내려가야 하므로 실제 어긋남은 약 2~2.5pt 입니다(보고의 3pt 보다 약간 작음). 1~2px 차이 수준을 넘어 글이 깨져 보입니다. 원본의 일본어 캡처는 없어 브라우저의 baseline 정렬 규칙이 근거입니다. 2026-12-22-native-lane-fix-desktop-26-foundation.md:52 는 한글 1px 만 기록했고, 2차 lane finding 과 앞선 점검 기록에는 없습니다.

### gitBranches-1. Git 단추를 누른 뒤 메뉴·대화상자·명령 팔레트를 닫으면 "Git" 툴팁이 브랜치 이름 위에 떠서, 다른 곳을 누를 때까지 사라지지 않음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/scenarios/g1-tip.json
- 순서: 1) 사이드바의 Git 단추를 누름. 2) 그래프의 커밋을 오른쪽 클릭 > 태그 만들기 > Escape(또는 만들기 완료). 3) 마우스를 편집 영역으로 옮기고 3초 기다림. 커밋 되돌리기 실행 뒤(v1-revert.json), 변경 행이나 그래프 메뉴를 Escape로 닫은 뒤, Git 단추를 누른 직후 cmd+shift+P를 열었다 Escape로 닫은 뒤(tip2.json)에도 같음.
- 원본 동작: 툴팁이 뜨지 않음. 원본 그래프 행은 tabIndex 0이라(old-taide/src/widgets/git-panel/commit-graph.tsx:143-151) 오른쪽 클릭이 행에 초점을 주고, 닫을 때 Radix가 그 행으로 초점을 돌려줌. 명령 팔레트의 경우 macOS WebKit은 마우스로 누른 button에 초점을 주지 않으므로 돌려줄 단추가 없음. 원본 툴팁은 트리거가 초점을 받을 때 열림(node_modules/@radix-ui/react-tooltip/dist/index.mjs:208). 원본 앱을 실행한 것이 아니라 코드와 WebKit 동작으로 판단함.
- native 결과: "Git" 툴팁이 (124,76)에 떠서 "main" 글자를 가리고, 마우스를 옮겨도 3초 넘게 남음. 빈 곳을 눌러야 사라짐. 근거는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitBranches/shots 의 g1p-1.png, g1p-2.png(3초 뒤), g1p-3.png(마우스 이동 뒤), v1-2.png(되돌리기 뒤), tp-1(팔레트), tp-2(변경 행 메뉴), tp-3(그래프 메뉴).
- 원인(점검자): native/taide-native-ui/src/tooltips.rs:1426-1431이 초점을 새로 받은 트리거의 툴팁을 바로 엶. 마우스로 온 초점만 pointer_focus로 빼고, 닫힘 뒤의 초점 복원은 빼지 않음. 초점 복원은 ui-dialog.rs:334-347(return_focus)과 ui-menu.rs:1244-1249(close). 복원 대상이 Git 단추로 남는 이유는 그 단추가 마우스 클릭으로 초점을 갖고, 그래프 행은 주 단추 클릭에서만 초점을 요청하기 때문(git-graph.rs:430-433).
- 고치는 방법(점검자 제안): 대화상자·메뉴·팔레트가 초점을 되돌릴 때는 툴팁을 열지 않게 합니다(키보드로 옮긴 초점에서만 열기). 또는 사이드바 전환 단추가 마우스 클릭으로 초점을 갖지 않게 합니다. 그래프 행과 변경 행은 오른쪽 클릭에서도 초점을 받게 합니다. 브랜치 전환 단추의 툴팁은 원본도 팝오버가 닫힐 때 단추로 초점을 돌려주므로 함께 바꿀지 따로 정합니다.
- 재현 확인자의 근거: 새 저장소 verify-g에서 재현했습니다. Git 단추 클릭, 그래프 우클릭, 태그 만들기, Escape 순서로 하면 "Git" 툴팁이 "main"을 가립니다. 3초 기다리고 마우스를 (800,700)으로 옮겨도 남고, (180,450)을 누르면 사라집니다(shots/verify-tip-a1·a3·a4.png). Git 단추를 누른 뒤 cmd+shift+P를 열고 Escape로 닫아도 같습니다(verify-tip-b1.png). 태그를 만들기 완료한 뒤에도 같습니다(verify-tags-2.png). 빈 곳을 눌러 초점을 뺀 뒤 연 그래프 메뉴에서는 뜨지 않았습니다(verify-tip-b4.png). 따라서 Git 단추가 초점을 쥔 상태에서만 생깁니다. 원본은 old-taide/src/widgets/explorer/explorer-panel.tsx의 전환 단추가 tabIndex 없는 button(IconButton)이라, WKWebView에서는 마우스 클릭으로 초점을 갖지 않습니다. Radix의 onFocus 열기(index.mjs의 onFocus에서 isPointerDownRef 검사)가 걸릴 대상이 없습니다. 원본 앱은 실행하지 않았고 코드와 WebKit 초점 규칙으로 판단했습니다. native 원인 줄 tooltips.rs:1426-1427(pointer_focus만 제외)과 ui-dialog.rs의 return_focus, ui-menu.rs의 close는 확인했습니다. 2차 lane finding과 앞선 점검 기록에는 같은 증상이 없습니다.

### gitChanges-6. 우클릭 메뉴를 닫으면 앞서 누른 사이드바 단추의 툴팁이 저절로 떠서 남아 있음

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/t1-tooltip.json
- 순서: 사이드바의 Git 단추를 마우스로 누름 → 변경 행을 우클릭 → Escape(또는 메뉴 항목을 누름) → 포인터를 다른 곳으로 옮기고 3초 기다림
- 원본 동작: 포인터도 키보드 초점 이동도 없으므로 툴팁이 뜨지 않음. 원본은 WKWebView에서 돌고, WebKit은 마우스로 누른 단추에 초점을 주지 않으므로 메뉴를 닫을 때 돌려줄 단추 초점이 없음. 이 부분은 원본을 실행해 확인하지 못해 확실하지 않음으로 적음
- native 결과: 'Git' 툴팁이 떠서 브랜치 이름을 가리고 포인터를 옮긴 뒤 3초가 지나도 남음(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/t1-escaped.png, t1-escaped-later.png). 메뉴 항목을 눌러 닫아도 같음(r1-openfile.png). 탭 우클릭 메뉴에서는 '탐색기' 툴팁이 프로젝트 이름을 가림(t2-tab-menu.png, t2-tooltip.json)
- 원인(점검자): native/taide-native-ui/src/ui-menu.rs의 content(1332줄부터)가 메뉴를 열기 전 초점을 기억했다가 닫을 때 request_focus로 돌려줌. native에서는 마우스로 누른 단추도 초점을 가지므로 그 단추가 다시 초점을 받고, tooltips.rs 1426~1431줄이 새 초점을 키보드 초점으로 보고 툴팁을 엶
- 고치는 방법(점검자 제안): 메뉴와 대화상자가 돌려준 초점은 툴팁을 여는 원인에서 뺌. 또는 마지막 입력이 키보드였을 때만 초점으로 툴팁을 엶(ui_button의 paint_focus가 이미 키보드 초점을 구분함). 단추 누르기 → 우클릭 → Escape 뒤 툴팁이 없는지 보는 검사를 더함
- 재현 확인자의 근거: 재현했습니다(scenarios/verify-f6-tooltip.json). Git 단추 클릭 → 행 우클릭 → Escape 뒤 포인터를 옮기고 7초가 지나도 'Git' 도움말이 남아 브랜치 이름을 가립니다(shots/verify-f6-after-escape-late.png). '파일 열기'로 닫아도 같습니다(verify-f3-openfile.png). 대조 실행에서는 우클릭 전에 커밋 입력칸으로 초점을 옮기면 도움말이 뜨지 않아 초점 복원이 원인임이 확인됩니다(verify-f6-control-after.png). 코드는 ui-menu.rs content의 restore와 request_focus, tooltips.rs 1427줄입니다. 원본은 Radix 도움말이 onFocus로 열리지만 WKWebView는 마우스로 누른 단추에 초점을 주지 않습니다. 이 부분은 원본을 실행하지 않은 WebKit 동작 추론입니다. 참고: tooltip 시나리오 마지막의 빈 곳 클릭이 최근 항목의 sample 프로젝트를 열었습니다. sample의 index 수정 시각은 그대로이고 새 파일은 없습니다.

### gitChanges-2. 충돌 해결 대화상자가 왼쪽으로 치우치고, 영어에서는 Cancel 단추가 화면 밖으로 나감

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/scenarios/i2-conflict-en.json
- 순서: 병합 충돌이 난 파일을 편집기로 엶 → 줄 번호 옆의 충돌 막대를 누름. 영어는 language: en, 창 폭 1400
- 원본 동작: 단추 다섯 개를 모두 누를 수 있어야 함. 원본은 상자를 창 가운데에 고정하고(old-taide/src/shared/ui/alert-dialog.tsx의 left-50%, max-w-lg) 넘치는 단추 줄도 화면 안에 있음. 원본 위치는 코드와 native의 단추 폭으로 계산한 것이고 실행해 재지는 않음
- native 결과: 영어: 상자가 화면 왼쪽 밖으로 나가 Cancel이 보이지 않고 Compare Changes도 앞이 잘림(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-gitChanges/shots/i2-dialog-en.png). Escape로는 닫을 수 있음. 한국어: 상자가 x 361~928로 놓여 가운데에서 약 55px 왼쪽이고 제목이 단추 줄보다 안쪽에서 시작함(i1-dialog.png). 2026-12-22 화면 대조의 git-14가 같은 자리였는데, 상자가 조금 넓어질 뿐이라며 실행 없이 기각됐음. 실제 결과는 그 판단과 다름
- 원인(점검자): native/taide-native-ui/src/ui-dialog.rs의 alert_footer(896줄부터)가 right_to_left로 단추를 놓아 512px 상자의 왼쪽으로 넘침. 넘친 폭이 상자 크기에 더해지고, modal.rs의 show_placed(243줄)가 그 크기로 가운데를 잡으면서 원래 상자의 왼쪽 끝을 기준점으로 써서 넘친 만큼 더 왼쪽으로 감
- 고치는 방법(점검자 제안): 단추 줄의 폭이 안쪽 폭보다 크면 좁은 창처럼 세로로 쌓거나 두 줄로 나눔. 또는 단추 폭을 먼저 재서 상자 폭을 창 안에서 늘린 뒤 가운데에 둠. 세 언어에서 모든 단추가 화면 안에 있는지 보는 검사를 더함
- 재현 확인자의 근거: 재현했습니다(scenarios/verify-f2-en.json, -ko, -ja, -en-narrow, -en-escape). 영어 1400x900에서 Cancel은 x=-104~-24로 화면 밖이고 Compare Changes는 왼쪽 16px이 잘립니다(shots/verify-f2-en-dialog-later.png). 900x700에서는 Cancel과 Compare Changes가 완전히 밖이고 Accept Both Changes도 대부분 잘립니다. 상자 중심은 한국어가 약 644, 일본어가 약 445로 화면 중심 700에서 벗어납니다. Escape로는 닫힙니다. 원본 alert-dialog.tsx는 상자를 가운데 고정하고 단추 줄이 오른쪽으로 넘칩니다. native 단추 폭으로 계산하면 원본은 1400에서 다섯 개가 모두 보이지만, 900에서는 원본도 오른쪽 단추가 잘립니다(계산값, 원본 실행은 하지 않음). 2026-12-22 화면 대조의 git-14는 '상자만 조금 넓어진다'며 반박됐는데 실제 결과와 다릅니다. 맡은 lane이 없어 중복이 아닙니다.

### workspace-2. 나란히 놓은 화면에서 팔레트나 메뉴를 마우스로 누르면 뒤에 있는 다른 프로젝트로 초점이 넘어감

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-workspace/scenarios/w32.json
- 순서: 1. beta를 왼쪽, alpha를 오른쪽에 놓고 beta에 초점을 둡니다. 2. ⌘⇧P로 '새 터미널'을 찾아 결과 행에서 alpha 위에 걸친 자리(x=860)를 마우스로 누릅니다. 3. ⌘P로 b2.txt를 찾아 눌러도 같습니다(w30.json).
- 원본 동작: 떠 있는 창을 누른 것은 칸을 누른 것이 아니므로 초점이 beta에 남아야 합니다. old-taide/src/shared/lib/shell-slot.ts의 resolveShellSlotIdFromEventTarget은 메뉴·대화상자처럼 칸 밖에 그려진 것을 누르면 null을 주고 마지막 초점 칸을 유지합니다.
- native 결과: 터미널과 b2.txt는 beta에 열리지만 초점은 alpha로 넘어가 제목이 'Welcome — alpha'가 됩니다(shots/w32-3click.png, w30-3click.png). 새 터미널의 커서는 초점이 없는 모양입니다. Enter로 실행하면 정상입니다(w32-4enter.png). 레일 우클릭 메뉴의 '기본값으로 되돌리기'에서도 초점이 바뀌었습니다(w29r-3.png). 이어서 누르는 ⌘W·⌘S와 입력이 다른 프로젝트로 갑니다.
- 원인(점검자): native/taide-native-ui/src/shell.rs:1984~1998의 pointer_in_body가 누른 좌표가 칸 영역 안인지만 보고, 그 위에 메뉴·대화상자·팔레트가 떠 있는지(egui 레이어)는 보지 않습니다.
- 고치는 방법(점검자 제안): 누른 자리의 맨 위 레이어가 칸을 그린 레이어일 때만 FocusSlot을 보냅니다(예: ctx.layer_id_at(position) == ui.layer_id()). 두 칸 위에 뜬 팔레트 행과 메뉴 항목을 눌러 초점이 유지되는 검사를 추가합니다.
- 재현 확인자의 근거: verify-w32.json 으로 재현했습니다. beta(왼쪽)에 초점이 있는 상태에서 ⌘⇧P 의 '새 터미널' 행을 alpha 위 좌표(860,482)에서 누르면 터미널은 beta 에 열리지만 제목이 'Welcome — alpha'가 되고 레일 표시와 alpha 탐색기 도구 버튼이 alpha 초점으로 바뀝니다(shots/verify-w32-3click.png). native/taide-native-ui/src/shell.rs:1984~1998 은 slot_area.contains 만 보고 위에 뜬 레이어를 보지 않습니다. 원본 src/shared/lib/shell-slot.ts 의 resolveShellSlotIdFromEventTarget 은 칸 밖 DOM 에 null 을 주고, 팔레트는 Radix Dialog 포털(shared/ui/dialog.tsx:62)이라 초점이 유지됩니다. lane finding 27~33 과 앞선 점검 기록에는 없습니다. ⌘P 와 레일 우클릭 메뉴 경로는 다시 누르지 않았습니다.

### workspace-5. 두 번 누르기가 0.3초보다 느리거나 다른 곳을 누른 직후이면 무시됨

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-workspace/scenarios/w18.json
- 순서: 1. 탐색기에서 a2.txt를 한 번 누르고 약 0.2초 뒤 탭 줄의 빈 곳을 빠르게 두 번 누릅니다. 2. 탭 줄의 빈 곳을 약 0.3초 간격으로 두 번 누릅니다. 3. 앞의 누름과 충분히 띄운 뒤 빠르게 두 번 누릅니다.
- 원본 동작: 세 경우 모두 무제 탭이 생겨야 합니다. 원본은 브라우저의 dblclick(old-taide/src/widgets/editor-area/pane-tab-bar.tsx의 onDoubleClick)을 쓰므로 macOS의 두 번 누르기 간격을 따르고, 다른 자리를 누르면 횟수를 새로 셉니다. macOS 기본 간격이 0.5초라는 것은 일반 지식이고 이 기기의 설정값은 확인하지 않았습니다.
- native 결과: 1과 2에서는 탭이 생기지 않고 3에서만 생깁니다(2회 반복 같음, shots/w18-1fast0.json, w18-2slow0.json, w18-3plain0.json). 편집기에 글자를 넣고 바로 탭 줄을 두 번 누른 경우도 5회 모두 무시됐습니다(w17.json, w17c.json). 같은 판정(double_clicked)을 쓰는 다른 곳도 영향을 받을 수 있지만 눌러 본 곳은 탭 줄뿐입니다.
- 원인(점검자): native/vendor/egui-input/src/input_state/mod.rs:115의 간격이 0.3초로 고정돼 있습니다. 같은 파일 1204~1214행은 두 번 전 누름이 0.6초 안이기만 하면 위치가 달라도 세 번 누르기로 세어 double_clicked()가 거짓이 됩니다.
- 고치는 방법(점검자 제안): 세 번 누르기 판정에 바로 앞 누름이 두 번 누르기였다는 조건을 더합니다. 간격은 시작할 때 NSEvent.doubleClickInterval 값을 input_options.max_double_click_delay에 넣습니다. 편집기와 터미널은 자체 판정이 같은 값을 읽으므로 함께 확인합니다.
- 재현 확인자의 근거: verify-w18.json 으로 재현했습니다. a2.txt 를 누른 직후 탭 줄 빈 곳을 빠르게 두 번 누르거나 약 0.33초 간격으로 누르면 무제 탭이 생기지 않고, 충분히 띄운 빠른 두 번 누르기(그리고 verify-w18b 의 약 150ms 간격)에서는 생깁니다. vendor/egui-input/src/input_state/mod.rs:115 는 0.3초 고정이고, 1204~1214 의 세 번 누르기 판정은 두 번 전 누름의 시각만 보고 위치는 직전 누름과만 비교합니다. 앱에서 이 값을 덮어쓰는 곳은 없습니다. 원본 pane-tab-bar.tsx:275 는 브라우저 onDoubleClick 입니다. terminal_surface.rs 의 Clicks::count 도 같은 방식이라 다른 곳을 누른 직후의 단어 선택이 줄 선택이 될 수 있고, 편집기(editor-pointer.rs)는 위치가 다르면 새로 세어 0.3초 제한만 해당합니다(이 둘은 코드만 확인). 이 기기의 macOS 두 번 누르기 간격 설정값은 확인하지 않았습니다.

### explorer-1. 새 폴더를 만들거나 이름을 바꾼 뒤 트리가 포커스를 잃어, 이어서 누른 ⇧⌘N 이 새 폴더 대신 활성 탭을 새 창으로 옮기고 ⌘N 은 Untitled 탭을 엶

- 심각도: noticeable, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/scenarios/l2.json
- 순서: 1) 탐색기에서 docs 를 눌러 선택하고 ⇧⌘N, 이름을 입력하고 Enter. 2) 새 폴더가 선택된 상태에서 ArrowDown, 이어서 ⌘N 을 누름. 3) scenarios/u1.json 에서는 폴더를 만든 직후 ⇧⌘N 을 한 번 더 누름. 이름 바꾸기 뒤의 ⌘N 은 scenarios/p3.json.
- 원본 동작: docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 의 표에서 ⌘N 과 ⇧⌘N 은 '탐색기에 포커스가 있으면 지금처럼 탐색기의 새 파일·새 폴더'로 정했습니다. 방금 만든 폴더 안에 이어서 만드는 것이 자연스러운 흐름입니다. 원본도 포커스를 트리로 돌려주지 않지만(old-taide/src/widgets/explorer/use-explorer-entry-crud.ts 의 commitDraft·commitRename, file-tree.tsx 에 focus() 호출 없음), 원본 키맵(old-taide/src/shared/lib/keymap/keymap.ts)에는 두 키가 없어 아무 일도 일어나지 않았습니다.
- native 결과: 폴더를 만든 뒤 ArrowDown 에 선택이 움직이지 않고 ⌘N 은 Untitled-1 탭을 엽니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/s2/shots/l2-arrow.png, l2-cmdn.png). 이름 바꾸기 뒤도 같습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/s3/shots/p3-ren-cmdn.png). 두 번째 ⇧⌘N 은 활성 탭을 보조 창으로 옮깁니다. 드라이버가 보조 창을 그리지 못해 그 순간 멈추므로 옮겨진 화면은 보지 못했고, 호출 경로(show_auxiliary_windows)로 확인했습니다(b2, p3, u1. /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/out/u1.log). 멈춤 자체는 드라이버의 한계입니다.
- 원인(점검자): native/taide-native-ui/src/explorer.rs 1910-1919 는 rename 과 create 가 모두 비었을 때만 트리에 포커스를 줍니다. 요청을 보낸 프레임에는 초안이 아직 남아 있어 건너뛰고, 완료 때 불리는 create_finished(901)와 rename_finished(1014)는 초안만 지웁니다. 취소 경로(1907)는 포커스를 돌려줍니다. 전역 키는 native/taide-native-ui/src/keymap.rs 150 의 tab.moveToNewWindow 와 file.newUntitled 입니다.
- 고치는 방법(점검자 제안): 폴더 만들기와 이름 바꾸기가 성공하면 다음 그리기에서 tree_id 에 포커스를 줍니다. 새 파일은 편집기가 포커스를 받아야 하므로 제외합니다. 검사는 완료 응답까지 지난 뒤 ⇧⌘N 과 ⌘N 을 눌러 입력 칸이 열리는지 봅니다.
- 재현 확인자의 근거: 직접 다시 돌려 재현했습니다(scenarios/verify-x1a, x1b, x1c, x1d.json, 결과는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/shots). 폴더를 만든 뒤 ArrowDown 에 선택이 움직이지 않고 ⌘N 이 Untitled-1 탭을 열었습니다(verify-x1a-arrow.png, verify-x1a-cmdn.png). 이름 바꾸기 뒤도 같았습니다(verify-x1b-cmdn.png). 대조로 행을 다시 누른 뒤의 ⇧⌘N 은 입력 칸이 열렸습니다(verify-x1a-control.png). 폴더 생성 직후의 두 번째 ⇧⌘N 은 show_auxiliary_windows 경로에서 드라이버가 패닉했습니다(x1d 의 backtrace). 탭을 보조 창으로 옮기는 동작이 실행된 것이며 옮겨진 화면 자체는 드라이버 한계로 보지 못했습니다. 코드도 맞습니다. native/taide-native-ui/src/explorer.rs 1917-1919 는 rename 과 create 가 모두 빈 경우에만 트리에 포커스를 주고 create_finished, rename_finished 는 주지 않습니다. 원본 use-explorer-entry-crud.ts 도 focus() 를 부르지 않지만 ⌘N, ⇧⌘N 은 트리의 onKeyDown 전용(explorer-shortcuts.ts)이라 아무 일도 없었습니다. 2차 lane finding 과 앞선 점검 기록에는 없습니다.

### explorer-2. 파일을 연 뒤 탐색기의 빈 곳을 눌러도 트리가 포커스를 받지 않아 화살표·F2·글자 찾기가 듣지 않고 ⌘N 이 Untitled 탭을 엶

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/scenarios/q1.json
- 순서: 1) src/a.ts 를 눌러 엶(포커스는 편집기). 2) 트리 마지막 행 아래의 빈 곳을 한 번 누름. 3) ArrowDown, ⌘N 을 누름. scenarios/q2.json 에서는 README.md 를 연 뒤 ArrowUp, 글자 입력, F2.
- 원본 동작: 원본의 트리 컨테이너는 tabIndex=0 이고 빈 곳도 그 컨테이너입니다(old-taide/src/features/explorer/file-tree.tsx 의 role=tree div). 누르면 브라우저가 포커스를 주므로 handleKeyDown 이 ArrowDown, F2, ⌘N(새 파일)을 처리합니다. 원본 앱을 돌려 보지는 않았고 코드와 HTML 규칙으로 판단했습니다.
- native 결과: 편집기는 포커스를 잃지만 트리는 받지 않습니다. ArrowDown, ArrowUp, F2, 글자 입력에 반응이 없고 ⌘N 은 Untitled 탭을 엽니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/s1/shots/q1-arrow.png, q1-cmdn.png, /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/s2/shots/q2-arrow.png, q2-f2.png).
- 원인(점검자): native/taide-native-ui/src/explorer.rs 1848-1863. 빈 곳의 반응(native-tree-blank)이 우클릭과 두 번 누르기에서만 request_focus(tree_id)를 부르고 한 번 누르기는 처리하지 않습니다.
- 고치는 방법(점검자 제안): 빈 곳을 한 번 눌렀을 때 선택은 그대로 두고 tree_id 에 포커스를 줍니다.
- 재현 확인자의 근거: 재현했습니다(scenarios/verify-x2.json). a.ts 를 연 뒤 빈 곳을 누르면 ArrowDown 에 반응이 없고 ⌘N 이 Untitled-1 을 열었습니다(verify-x2-arrow.png, verify-x2-cmdn.png). 추가로, 트리가 이미 포커스를 가진 상태에서도 빈 곳을 왼쪽 클릭하면 포커스를 잃습니다(verify-x2-ctrl-blank.png). 우클릭 후 Esc 뒤에는 화살표가 듣습니다(verify-x2-ctrl-rightblank.png). explorer.rs 1855-1863 은 우클릭과 두 번 누르기에서만 request_focus 를 부릅니다. 원본 file-tree.tsx 의 role=tree 컨테이너는 tabIndex=0 이라 빈 곳 클릭으로 포커스를 받습니다(원본 앱은 실행하지 않음). 심각도는 낮췄습니다. 행을 누르면 바로 회복되고, 결과가 무반응 또는 닫으면 되는 Untitled 탭이며, 트리가 화면을 채우는 프로젝트에는 빈 곳이 없습니다. 2차 lane finding 에는 없습니다.

### explorer-3. 탐색기 행을 누른 채 포인터가 6pt 넘게 움직이면 같은 행에서 놓아도 눌림으로 치지 않음

- 심각도: minor, 판정: confirmed
- 재현 시나리오: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/scenarios/o2.json
- 순서: 1) docs 행에서 누르고 가로로 약 9pt 옮겨 같은 행에서 놓음. 2) app.log 행에서도 같은 방식으로 함. 비교로 약 3pt 만 옮긴 경우도 함. scenarios/n1.json 은 약 13pt 와 16pt.
- 원본 동작: 원본 행은 끌기가 없는 div 의 onClick 입니다(old-taide/src/features/explorer/file-tree-row.tsx). 브라우저의 click 은 같은 요소에서 누르고 놓으면 거리와 시간에 상관없이 생기므로 폴더가 펼쳐지고 파일이 열립니다.
- native 결과: 약 3pt 는 펼쳐지지만 9pt 에서는 폴더가 여닫히지 않고, 파일도 선택되거나 열리지 않습니다(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-explorer/s1/shots/o2-3pt.png, o2-9pt.png, o2-file-9pt.png, n1-folder.png, n1-file.png).
- 원인(점검자): native/vendor/egui-input/src/input_state/mod.rs 113-114 의 기본값 max_click_dist 6.0, max_click_duration 0.8 을 앱이 바꾸지 않습니다(native/taide-native-app/src/application.rs 255 는 zoom_with_keyboard 만 바꿈). 1523-1537 의 판정에 따라 0.8초 넘게 눌러도 눌림이 아닙니다. 시간 쪽은 코드로만 확인했습니다. clicked() 를 쓰는 다른 단추와 목록도 같은 기본값을 쓰지만 눌러 보지는 않았습니다.
- 고치는 방법(점검자 제안): 끌기가 없는 행은 같은 행에서 누르고 놓았는지로 판정합니다. 전역 값을 키우면 끌기 시작과 두 번 누르기 판정이 함께 바뀌므로 먼저 확인이 필요합니다.
- 재현 확인자의 근거: 재현했습니다(scenarios/verify-x3.json, verify-x3c.json). docs 행은 약 3pt 이동에서 펼쳐지고, 가로 약 9pt 와 세로 8pt(같은 행)에서는 여닫히지 않았습니다. app.log 는 3pt 에서 열리고, 가로 약 10pt 와 세로 8pt 에서는 열리지 않았습니다(verify-x3c-file-10pt.png). 행은 explorer.rs 1534 의 Sense::click 뿐이라 끌기 동작이 없고, max_click_dist 6.0 과 max_click_duration 0.8 은 앱이 바꾸지 않습니다. 원본 file-tree-row.tsx 는 draggable 없는 div 의 onClick 입니다. 누르는 시간 0.8초 쪽은 코드로만 확인했습니다. 2차 lane finding 에는 없습니다.

## 메인이 더한 항목

앞 lane 들이 "다른 묶음"으로 넘긴 것입니다. 위 항목과 같은 방법으로 고치고 idStatus 에 적습니다.

### m38-scroll-fade. 스크롤되는 목록의 위아래(좌우) 끝에서 글자가 흐려짐

- 어디서 나왔나: `docs/quality-assurance/2026-12-23-native-lane-fix-desktop-28-settings.md` 8절. egui 의 기본 `spacing.scroll.fade` 가 스크롤 영역의 끝을 배경색으로 덮습니다. 원본에는 없습니다. `fix-desktop-28` 은 설정 화면과 세 편집기에서만 `scroll.fade.strength = 0.0` 으로 껐습니다.
- 할 일: 앱의 공용 style 을 정하는 한 자리에서 끄고, 화면마다 따로 끈 줄은 지웁니다. 원본이 끝을 흐리게 하는 자리(CSS mask 나 gradient)가 있는지 old-taide 에서 rg 로 찾아, 있으면 그 자리는 원본대로 둡니다. 편집기 본문의 스크롤 그림자는 Monaco 의 것이라 그대로 둡니다.
- 확인: 탐색기, 검색 결과, Git 목록, 명령 팔레트, 메뉴의 스크롤 중간 상태를 드라이버로 찍습니다.

### m38-terminal-ime-rect. 터미널에서 한자·일본어 후보 창이 커서가 아니라 터미널 전체를 기준으로 뜸

- 어디서 나왔나: `docs/quality-assurance/2026-12-23-native-lane-fix-desktop-32-body.md`(편집기의 같은 결함을 고친 기록). `native/taide-native-app/src/terminal_surface.rs` 의 `IMEOutput` 이 `rect` 에 터미널 전체 상자를 넣습니다. 편집기는 `rect` 와 `cursor_rect` 에 모두 캐럿 상자를 넣어 고쳤습니다.
- 할 일: 터미널도 커서 칸(조합 중이면 조합 글자의 끝)을 넣습니다. 이 파일은 `fix-desktop-34` 도 고치므로 이 자리만 고칩니다.
- 확인: 출력된 `IMEOutput` 의 두 상자를 단언하는 검사. 실제 입력기 확인은 사용자 실기로 적습니다.
