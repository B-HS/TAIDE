# fix-desktop-30-git 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 18건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## git-1: diff 보기(변경 파일 클릭, 커밋 파일, 파일 이력, 충돌 비교) — 본문 글꼴·글자 크기·줄 높이와 편집기 설정 적용

- 판정: 확인, 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/git/diff-view.tsx:46): createDiffEditor에 automaticLayout·readOnly·ignoreTrimWhitespace만 넘기고 글꼴 설정은 넘기지 않습니다. 그래서 Monaco 기본값인 Menlo 12px, 줄 높이 18px(node_modules/monaco-editor/esm/vs/editor/common/config/fontInfo.js 12·156·164-170)이고 줄바꿈·공백 표시·눈금선·커서 설정도 기본값입니다
- native(native/taide-native-app/src/domains/git.rs:1278): 사용자 편집기 설정(editor_presentation(&settings))과 파일 편집기의 appearance를 그대로 씁니다. 기본 설정이면 편집기 글꼴 13px, 줄 높이 round(13×1.5)=20px입니다(taide-native-ui/src/presentation.rs 72-76·293-300, diff-view.rs 2883)
- 보이는 차이: diff 글자가 원본보다 1px 크고 줄마다 2px 높습니다. 40줄이면 80px 차이가 나서 한 화면에 보이는 줄이 약 10% 적습니다. 편집기 글꼴이나 크기, 줄바꿈 설정을 바꾸면 원본 diff는 그대로인데 native diff는 함께 바뀝니다.
- 수정 제안: diff용 EditorAppearance와 EditorPresentation을 따로 만들어 Menlo 12px·줄 높이 18, 줄바꿈 끔, 공백 표시 selection, 눈금선 없음 등 Monaco 기본값을 넣습니다. 설정을 따르는 쪽이 낫다고 판단하면 '원본과 다름' 결정으로 문서에 남겨야 합니다. 현재는 그런 결정 기록을 찾지 못했습니다.
- 검증 근거: diff-view.tsx 46-50은 글꼴 옵션이 없어 fontInfo.js의 Menlo 12px, 비율 1.5(18px)가 적용됩니다. git.rs 1277-1279는 사용자 설정의 editor_presentation을 씁니다. 이를 다르게 두기로 한 결정 문서는 찾지 못했습니다.
- 검증자의 정정(수정 제안보다 우선): 원본 diff가 사용자 글꼴 설정을 무시하는 것은 결함으로 볼 여지가 있습니다. 코드를 고치기 전에 '편집기 설정을 따름'을 유지할지 정하는 것이 좋습니다. native는 파일 편집기와 일관되므로 두드러짐은 medium입니다.
- 고칠 파일 후보: native/taide-native-app/src/domains/git.rs

## git-2: diff 보기 inline(diff 폭 900px 이하, 파일 이력의 diff) — 삭제된 줄의 글자 시작 위치

- 판정: 확인, 두드러짐 high, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/common/config/editorOptions.js:1238): 본문 글자는 contentLeft에서 시작하고, inline의 삭제 줄도 같은 편집기 본문 칸의 view zone이라 위아래 줄과 같은 x에서 시작합니다(차이 0px)
- native(native/taide-native-ui/src/diff-view.rs:1951): 삭제 줄은 content_rect.left() + horizontal_padding(8px, presentation.rs 22·301)에서 시작합니다. 보통 줄은 text_rect.left()에 여백 없이 그립니다(editor_surface.rs 3207-3212)
- 보이는 차이: inline diff에서 빨간 삭제 줄의 글자와 문자 강조 배경만 위아래 줄보다 8px 오른쪽으로 밀려 들여쓰기가 다른 것처럼 보입니다.
- 수정 제안: diff-view.rs 1951에서 horizontal_padding을 빼고 content_rect.left() - scroll.x로 둡니다. 기존 검사(tests/diff-view.rs 195)는 horizontal_padding 0.0이라 잡지 못했으므로 8.0으로 삭제 줄과 보통 줄의 x가 같은지 단언을 더합니다.
- 검증 근거: diff-view.rs 1949-1954가 content_rect.left()에 horizontal_padding(8)을 더합니다. content_rect는 editor_surface.rs 4459의 text_rect이고 보통 줄은 여백 없이 text_rect.left()에서 그립니다(3203-3211). horizontal_padding을 글 위치에 더하는 곳은 이 한 곳뿐입니다. 기존 검사 tests/diff-view.rs 195는 0.0이라 잡지 못합니다.
- 고칠 파일 후보: native/taide-native-ui/src/diff-view.rs, native/taide-native-ui/tests/diff-view.rs

## git-3: 커밋 입력, 태그 만들기 대화상자 — 입력 안내 문구(커밋 메시지 입력, 태그 이름, 태그 메시지)의 색

- 판정: 확인, 두드러짐 medium, 종류 color
- 원본(old-taide/src/features/git/commit-box.tsx:65): placeholder 색 class가 없어 Tailwind preflight.css 296-300의 currentcolor 50%가 적용됩니다. 기본 테마에서 #cdd6f4 50%를 #1e1e2e 위에 놓아 약 #767a91입니다. create-tag-dialog.tsx 15도 같습니다
- native(native/taide-native-ui/src/git-scm.rs:847): appearance.muted(appSidebar.iconDefault, #a6adc8)입니다. 태그 입력은 ui-dialog.rs 817-821이 색을 주지 않아 presentation.rs 241의 weak_text_color(같은 #a6adc8)를 씁니다
- 보이는 차이: 빈 커밋 입력칸의 안내 문구가 원본보다 뚜렷하게 밝아 이미 입력된 글처럼 보입니다. 태그 대화상자의 두 입력도 같습니다.
- 수정 제안: 원본에 placeholder: class가 없는 입력은 글자색 50%(foreground.gamma_multiply(0.5))로 칠합니다. git-scm.rs 847과 ui-dialog.rs의 input을 고치고, 다른 화면의 hint_text 사용처도 원본 class 유무로 나눠 함께 확인합니다. 브랜치 필터는 원본이 text-muted-foreground라 지금 값이 맞습니다.
- 검증 근거: commit-box.tsx 58-66과 create-tag-dialog.tsx 15는 placeholder class가 없어 preflight의 글자색 50%입니다. native는 egui가 힌트 색을 weak_text_color(#a6adc8)로 강제합니다(builder.rs 632).
- 검증자의 정정(수정 제안보다 우선): git-scm.rs 847의 .color(appearance.muted)는 실제로는 무시되므로 그 색만 바꾸면 고쳐지지 않습니다. 커밋 입력과 태그 입력을 그리는 Ui의 visuals.weak_text_color를 바꿔야 합니다. ui_dialog::input은 다른 대화상자도 쓰므로 호출별로 원본 class를 확인해 적용합니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-scm.rs, native/taide-native-ui/src/ui-dialog.rs

## git-4: diff 보기 전체 — 왼쪽 여백 칸(glyph margin)과 줄 번호 칸 폭

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/common/config/editorOptions.js:3233): glyphMargin 기본 true(폭 = 줄 높이 18px), lineNumbersMinChars 기본 5(3244줄, 7.22×5=36px), 장식 칸 10px이라 본문이 64px에서 시작합니다. 좌우 보기는 양쪽 모두, inline은 수정 쪽에 여백 칸이 있습니다(diffEditorEditors.js 119)
- native(native/taide-native-ui/src/editor-gutter.rs:10): 파일 편집기용 값인 최소 3자리와 장식 칸 10px만 쓰고 여백 칸이 없습니다(75-100줄). 13px 글꼴에서 약 24+10=34px에서 본문이 시작합니다
- 보이는 차이: diff의 줄 번호가 왼쪽 끝에 바로 붙고 본문이 원본보다 약 30px 왼쪽에서 시작합니다. 좌우 보기에서는 양쪽에 모두 보이고, inline의 원본 번호 칸도 36px 대신 약 24px입니다.
- 수정 제안: Gutter::measure에 최소 자릿수와 여백 칸 폭을 넘길 수 있게 하고, diff에서는 5자리와 줄 높이만큼의 여백 칸을 씁니다. inline 원본 번호 칸은 여백 칸 없이 5자리로 둡니다. 다시 접기 그림도 원본처럼 여백 칸으로 옮길 수 있습니다.
- 검증 근거: Monaco는 glyphMargin true(editorOptions.js 3233), lineNumbersMinChars 5(3244), 장식 10px이고 diffEditorEditors.js 119는 좌우 보기의 원본 쪽에도 여백 칸을 둡니다. native editor-gutter.rs 10-11, 75-100은 최소 3자리와 10px뿐이며 여백 칸이 없습니다. inline 원본 번호 열(diff-view.rs 3155-3162)도 3자리 폭입니다(ORIGINAL_GUTTER_MIN 5는 px 하한).
- 고칠 파일 후보: native/taide-native-ui/src/editor-gutter.rs, native/taide-native-ui/src/diff-view.rs, native/taide-native-ui/src/editor_surface.rs

## git-5: diff 보기 좌우 — 가운데 분할선의 최소 폭

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/widget/diffEditor/components/diffEditorSash.js:34): 양쪽 최소 100px, 전체가 200px 이하면 가운데로 고정합니다(34-43줄)
- native(native/taide-native-ui/src/diff-view.rs:35): MIN_SPLIT 0.1·MAX_SPLIT 0.9 비율로 자릅니다(3871-3872줄). 분할 폭 900px이면 90px, 1400px이면 140px에서 멈춥니다
- 보이는 차이: 분할선을 끝까지 끌면 멈추는 자리가 다릅니다. 넓은 창에서는 원본보다 일찍 멈춰 한쪽을 100px까지 줄일 수 없습니다.
- 수정 제안: drag_split에서 비율 상수 대신 폭 기준으로 100px과 (폭−100px) 사이로 자르고, 폭이 200px 이하면 가운데로 둡니다. 창 크기가 바뀔 때도 그릴 때 같은 식을 다시 적용합니다.
- 검증 근거: diffEditorSash.js 30-45는 최소 100px, 200px 이하 가운데 고정입니다. diff-view.rs 3871-3872는 0.1-0.9 비율로 자릅니다.
- 검증자의 정정(수정 제안보다 우선): 분할선을 끝까지 끌 때만 드러나므로 두드러짐은 낮습니다.
- 고칠 파일 후보: native/taide-native-ui/src/diff-view.rs

## git-6: diff 보기 좌우 — 가운데 분할선 두 번 클릭

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/widget/diffEditor/components/diffEditorSash.js:68): onDidReset에서 resetSash()를 불러 분할 비율을 기본값(가운데)으로 되돌립니다
- native(native/taide-native-ui/src/diff-view.rs:3861): Sense::drag()만 받고 두 번 클릭 처리가 없어 아무 일도 일어나지 않습니다
- 보이는 차이: 끌어서 치우친 분할선을 두 번 클릭해도 가운데로 돌아가지 않습니다.
- 수정 제안: 분할선을 Sense::click_and_drag()로 바꾸고 double_clicked()면 split을 DEFAULT_SPLIT(0.5)로 되돌립니다. 되돌리기 칸의 분할선도 같은 함수라 함께 고쳐집니다.
- 검증 근거: diffEditorSash.js의 onDidReset이 resetSash를 부릅니다. diff-view.rs 3860-3873의 drag_split은 Sense::drag만 받고 두 번 클릭 처리가 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/diff-view.rs

## git-7: 충돌·복원 띠(디스크에서 변경됨, 지난 세션 편집 복원) — 왼쪽 아이콘 모양

- 판정: 확인, 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/editor/conflict-banner.tsx:47): lucide AlertTriangle·Info size-3.5(14px, 획 약 1.17px). 경고는 둥근 모서리 삼각형과 짧은 막대·점이고, 안내는 반지름 약 5.8px 원과 위쪽 점·아래쪽 막대입니다
- native(native/taide-native-ui/src/conflict_banner.rs:65): 선으로 직접 그립니다(65-87줄). 경고는 14px 상자에 꽉 찬 뾰족한 삼각형, 안내는 반지름 7px 원이고, 둘 다 가운데 4.7px 막대만 있고 점이 없습니다. 획은 1px입니다
- 보이는 차이: 느낌표와 i 표시의 점이 없어 삼각형이나 동그라미 안에 세로줄만 보입니다. 같은 앱의 지워진 원본 초안 띠는 제대로 된 lucide 아이콘을 씁니다.
- 수정 제안: file-loading.rs 111처럼 lucide_icons::paint와 Lucide::TriangleAlert를 쓰고, Info 아이콘을 lucide-icons.rs에 추가해 복원 안내에 씁니다.
- 검증 근거: conflict-banner.tsx는 lucide AlertTriangle과 Info입니다. conflict_banner.rs 62-87은 직접 그리며 점이 없고 막대 하나(14/3 안쪽)만 있습니다.
- 검증자의 정정(수정 제안보다 우선): 띠는 디스크 충돌이나 초안 복원 때만 나오므로 두드러짐은 낮습니다.
- 고칠 파일 후보: native/taide-native-ui/src/conflict_banner.rs, native/taide-native-ui/src/lucide-icons.rs

## git-8: 충돌·복원 띠 — 아이콘과 글·버튼의 세로 정렬

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/editor/conflict-banner.tsx:46): flex items-center라 아이콘·글·24px 버튼의 가운데가 모두 띠 위끝에서 18px입니다
- native(native/taide-native-ui/src/conflict_banner.rs:62): ui.horizontal의 처음 줄 높이가 18px이라 먼저 놓인 아이콘 가운데는 15px이고, 뒤에 놓인 24px 버튼과 글은 18px입니다(egui layout.rs 623-630·742-744)
- 보이는 차이: 아이콘이 같은 줄의 글과 버튼보다 3px 위로 떠 보입니다.
- 수정 제안: file-loading.rs의 show_missing_draft처럼 allocate_ui_with_layout으로 높이 24(Size::Xs.height())인 줄을 먼저 잡고 left_to_right(Center)로 그립니다. 검사에 아이콘과 버튼의 가운데가 같다는 단언을 더합니다.
- 검증 근거: ui.horizontal의 처음 줄 높이는 interact_size.y 18이고 덮어쓰는 곳이 없습니다. 먼저 놓은 14px 아이콘 중심은 9, 뒤의 24px 버튼은 layout.rs의 아래로 확장 규칙 때문에 중심 12라 3px 어긋납니다.
- 고칠 파일 후보: native/taide-native-ui/src/conflict_banner.rs

## git-9: 충돌·복원 띠(좁은 편집기 칸) — 안내 글의 넘침 처리

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/editor/conflict-banner.tsx:48): span flex-1이라 남은 폭에서 줄바꿈하고 띠가 높아집니다
- native(native/taide-native-ui/src/conflict_banner.rs:119): 가로 배치 안의 ui.label이라 egui 기본이 Extend(줄바꿈·줄임 없음, vendor ui.rs 592-608)입니다. 글이 버튼 자리까지 이어집니다
- 보이는 차이: 편집기를 나눠 칸이 좁으면(문구에 따라 약 350~510px 아래) 안내 글이 오른쪽 버튼 위로 겹쳐 그려집니다.
- 수정 제안: 버튼 폭을 먼저 재고 남은 폭으로 글을 줄바꿈해 띠 높이를 정합니다. 어렵다면 초안 띠처럼 truncate로 줄여 겹치지 않게 합니다. fix-desktop-17 button-sweep QA 7절에 남아 있던 항목입니다.
- 검증 근거: conflict_banner.rs 118-127의 ui.label은 가로 layout이라 줄바꿈과 줄임이 없고, 버튼이 먼저 놓인 남은 영역에서 오른쪽으로 넘칩니다. 2026-12-16 button-sweep QA 129행도 남은 항목으로 적었습니다. 원본 48행은 flex-1 span이라 줄바꿈합니다.
- 고칠 파일 후보: native/taide-native-ui/src/conflict_banner.rs

## git-10: 변경 목록, 구역 머리(변경·stash·그래프) — 포인터가 올라간 채 초점을 가진 행과 머리의 배경색

- 판정: 확인, 두드러짐 medium, 종류 state
- 원본(old-taide/src/features/git/status-row-item.tsx:56): hover:bg-explorer-item-hover와 focus-within:bg-explorer-item-focused가 함께 있고, Tailwind 4.3.3은 hover 규칙을 focus-within 뒤에 내보내므로 hover 색(#313244)이 이깁니다. git-section-header.tsx 98도 같습니다
- native(native/taide-native-ui/src/git-scm.rs:1949): 초점이 있으면 hover보다 먼저 focused 색(#45475a)을 씁니다. 구역 머리(1795줄)도 같은 순서입니다
- 보이는 차이: 파일 행이나 구역 머리를 클릭하면 포인터가 그 위에 있는 동안 원본은 hover 색을 유지하지만 native는 더 밝은 초점 색으로 바뀝니다.
- 수정 제안: 두 곳 모두 hover, 초점, 선택 순서로 바꿉니다. 탐색기 행은 이미 hover가 먼저입니다.
- 검증 근거: status-row-item.tsx 56과 git-section-header.tsx 98은 Tailwind 4 변형 순서상 hover가 focus-within 뒤라 hover 색이 이깁니다. git-scm.rs 1795-1801과 1949-1955는 초점을 먼저 판정합니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-scm.rs

## git-11: Git 패널, 브랜치 버튼, 그래프, 커밋 상세, 파일 이력 — 아이콘 버튼 hover 배경, 브랜치 버튼 hover 배경, 그래프 ref 배지의 모서리

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/shared/styles/global.css:293): rounded-sm = 0.375rem − 2px = 4px입니다(git-panel.tsx 524·533, git-section-header.tsx 111, stash-list.tsx 36·45, branch-switcher.tsx 54, commit-graph.tsx 201, commit-detail-panel.tsx 87, file-history-panel.tsx 61·71)
- native(native/taide-native-ui/src/git-scm.rs:43): ACTION_RADIUS 2입니다. git-branch.rs 22 TRIGGER_RADIUS 2, git-graph.rs 28 REF_RADIUS 2, git-commit-detail.rs 19 CLOSE_RADIUS 2, git-history.rs 19 BUTTON_RADIUS 2도 같습니다
- 보이는 차이: 버튼에 마우스를 올렸을 때의 배경과 그래프의 브랜치 배지 모서리가 원본보다 각져 보입니다. 배지는 hover 없이 늘 보입니다.
- 수정 제안: 다섯 상수를 ui_tokens::RADIUS_SM(4)으로 바꿉니다. 같은 2px이 keybinding-editor.rs 36, system-usage-view.rs 38, theme-color-picker.rs 24, status-editor.rs 25에도 있어 원본 class와 함께 대조할 필요가 있습니다.
- 검증 근거: global.css 156, 293에서 rounded-sm은 4px이고 인용한 원본 class가 모두 rounded-sm입니다. native의 ACTION_RADIUS, TRIGGER_RADIUS, REF_RADIUS, CLOSE_RADIUS, BUTTON_RADIUS는 2이고 ui_tokens::RADIUS_SM은 4입니다.
- 검증자의 정정(수정 제안보다 우선): 2px 모서리 차이라 두드러짐은 낮습니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-scm.rs, native/taide-native-ui/src/git-branch.rs, native/taide-native-ui/src/git-graph.rs, native/taide-native-ui/src/git-commit-detail.rs, native/taide-native-ui/src/git-history.rs

## git-12: 커밋 입력 — 글자칸과 커밋 버튼 사이의 간격

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/git/commit-box.tsx:58): textarea가 display를 바꾸지 않은 inline-block이라 div 줄 상자의 기준선 아래로 약 5px(본문 13px·줄 높이 19.5px의 descent 3 + 반줄 여백 2.25)이 더 생깁니다. gap 6과 합쳐 약 11px입니다
- native(native/taide-native-ui/src/git-scm.rs:897): 글자칸 아래끝 + COMMIT_GAP 6px에 바로 버튼(또는 충돌 안내)을 놓습니다. 커밋 상자 전체 높이는 113px입니다
- 보이는 차이: 원본보다 커밋 버튼과 그 아래 변경 목록 전체가 약 5px 위에 놓이고, 글자칸과 버튼이 더 붙어 보입니다.
- 수정 제안: 원본 앱 화면에서 글자칸 아래끝과 버튼 위끝의 거리를 잰 뒤, 약 11px이면 글자칸 뒤에 5px을 더합니다. WebKit이 textarea의 기준선을 아래 가장자리로 잡는지는 실행해 확인하지 못했습니다.
- 검증 근거: preflight.css는 textarea를 block으로 바꾸지 않고(208-223 목록에 없음) html line-height 1.5입니다(30행). commit-box.tsx 58-68의 textarea는 div.relative 안의 inline-block이라 기준선 아래 글 내림 공간이 생깁니다. native git-scm.rs 897은 6px만 둡니다.
- 검증자의 정정(수정 제안보다 우선): 추가 높이는 글꼴 metrics에 따라 약 4-5px이며 실측은 하지 않았습니다. 브라우저의 부수 효과라 재현할지는 선택 사항입니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-scm.rs

## git-13: 커밋 그래프, 커밋 상세, 파일 이력, 패널 아이콘 버튼 — 키보드 초점 표시

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/widgets/git-panel/commit-graph.tsx:146): 행에 tabIndex 0이 있고 outline-none이 없어 키보드로 초점을 받으면 브라우저 기본 초점 테두리가 보입니다. commit-detail-panel.tsx 104, file-history-panel.tsx 101과 IconButton도 outline을 없애지 않습니다
- native(native/taide-native-ui/src/git-graph.rs:427): 초점이 있으면 화살표 키 필터만 걸고 아무것도 그리지 않습니다. git-scm.rs 601·1875·2022·2178도 같고, git-commit-detail.rs와 git-history.rs에는 초점 처리가 없습니다
- 보이는 차이: Tab으로 그래프 행, 변경된 파일 행, 이력 행, 아이콘 버튼을 옮겨 다닐 때 지금 어디에 있는지 보이지 않습니다.
- 수정 제안: 키보드로 온 초점일 때만 행과 버튼 둘레에 app.focusBorder 테두리를 그리는 공용 함수를 두고 이 네 화면에서 부릅니다. ui_button의 paint_focus가 이미 키보드 초점만 구분합니다.
- 검증 근거: git-graph.rs 427-429는 초점에 키 필터만 걸고 그리지 않으며 git-commit-detail.rs와 git-history.rs에는 초점 처리가 없습니다. commit-graph.tsx 143-151은 tabIndex 0이고 outline을 끄지 않습니다.
- 검증자의 정정(수정 제안보다 우선): 키보드 사용 때만 보이므로 두드러짐은 낮습니다. sidebarPanels-22와 같은 원인입니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-graph.rs, native/taide-native-ui/src/git-scm.rs, native/taide-native-ui/src/git-commit-detail.rs, native/taide-native-ui/src/git-history.rs

## git-15: diff 보기(바뀌지 않은 줄 접기 설정을 켰을 때) — 접힌 줄 막대의 'N hidden lines' 글 위치

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/widget/diffEditor/features/hideUnchangedRegionsFeature.js:281): 막대는 flex이고 글 칸(others)은 늘어나지 않으므로, 폭이 contentLeft인 아이콘 칸 바로 뒤에 왼쪽으로 붙습니다
- native(native/taide-native-ui/src/diff-view.rs:1501): 본문 칸의 가로 가운데에 놓습니다(cell.center().x − 폭/2)
- 보이는 차이: 접힌 줄 막대의 글이 원본은 본문 왼쪽 끝에, native는 막대 가운데에 있습니다. 본문 폭 600px이면 약 240px 차이가 납니다. 이 설정은 기본으로 꺼져 있습니다.
- 수정 제안: x를 cell.left()로 바꿉니다. 뒤에 이어지는 심볼 이름도 같은 줄이라 함께 왼쪽으로 옮겨집니다.
- 검증 근거: hideUnchangedRegionsFeature.js 273-286은 폭 contentLeft인 첫 칸 뒤에 글 칸을 늘리지 않고 붙입니다. diff-view.rs 1371-1374의 label_cell은 본문 왼쪽부터이고 1501은 그 가운데에 놓습니다. 이 설정은 기본 false입니다(settings.rs 557).
- 고칠 파일 후보: native/taide-native-ui/src/diff-view.rs

## git-16: Git 패널 아래쪽 그래프 칸 — 창 높이가 바뀔 때 그래프 칸의 높이

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/git-panel/git-panel.tsx:652): groupResizeBehavior를 주지 않아 기본값 preserve-relative-size입니다. 칸 높이가 700에서 1000이 되면 240px 그래프가 약 343px이 됩니다
- native(native/taide-native-ui/src/git-scm.rs:1377): 저장된 높이나 끌어 놓은 높이를 px 그대로 씁니다. 같은 경우 240px에 머뭅니다
- 보이는 차이: Git 패널을 연 채 창 높이를 바꾸면 원본은 변경 목록과 그래프가 같은 비율로 늘고 줄지만, native는 변경 목록만 바뀝니다. 다시 열면 둘 다 저장된 높이로 돌아갑니다.
- 수정 제안: 패널이 살아 있는 동안 그래프 비율을 기억해 영역 높이가 바뀌면 비율로 다시 계산합니다. 원본 설계 문서(d-58)도 px과 어긋날 수 있음을 적어 두었으므로 px 고정을 유지하려면 '원본과 다름'으로 기록합니다.
- 검증 근거: git-panel.tsx의 Panel에 groupResizeBehavior가 없어 기본 preserve-relative-size이고, git-scm.rs 1375-1385는 px 높이를 씁니다. d-58 계약 285행은 원본 구현의 주석일 뿐 native를 다르게 두기로 한 결정은 아닙니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-scm.rs

## git-17: 브랜치 팝오버 — 열고 닫을 때의 움직임

- 판정: 확인, 두드러짐 low, 종류 behavior
- 원본(old-taide/src/shared/ui/popover.tsx:41): 열 때 투명도와 95%→100% 확대, 닫을 때 사라짐과 100%→95% 축소가 있습니다(animate-in/out, fade, zoom-95)
- native(native/taide-native-ui/src/git-branch.rs:310): egui Popup 기본의 나타나는 투명도만 있고 확대와 닫힘 움직임은 없습니다
- 보이는 차이: 팝오버가 확대 없이 나타나고 닫을 때 바로 사라집니다.
- 수정 제안: 대화상자에 이미 있는 열림·닫힘 전환을 팝오버와 메뉴 공용 함수로 옮겨 씁니다. commands-widgets-menus-icons QA 4절에 남아 있던 차이이고 다른 메뉴도 같은 원인입니다.
- 검증 근거: popover.tsx 41은 fade와 zoom 95%를 열고 닫을 때 적용합니다. git-branch.rs 310-323은 egui Popup 기본입니다. commands-widgets-menus-icons QA 62행에 남은 차이로 적혀 있으나 일부러 다르게 둔 결정은 아닙니다.
- 검증자의 정정(수정 제안보다 우선): 메뉴와 같은 원인이라 공용 전환으로 한 번에 처리하는 항목입니다.
- 고칠 파일 후보: native/taide-native-ui/src/git-branch.rs

## git-18: 편집기 아래 blame 줄 — 위 테두리와 글의 세로 위치

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/editor/blame-footer-bar.tsx:8): h-6 border-t라 테두리 1px이 상자 안 첫 줄에 온전히 그려지고 글은 그 아래 23px의 가운데(위끝 + 12.5)입니다
- native(native/taide-native-app/src/git-blame.rs:189): 선의 중심을 상자 위끝에 두고 상자로 잘라(187줄) 배율 2에서 0.5px만 남습니다. 글 가운데는 위끝 + 12입니다
- 보이는 차이: blame 줄 위의 구분선이 다른 구분선보다 가늘거나 흐리게 보입니다.
- 수정 제안: 선을 rect.top() + 0.5에 그리고 글 가운데를 (24+1)/2로 맞춥니다. fix-desktop-20이 구역 머리에서 고친 것과 같은 방식입니다. 배율 1에서 egui가 선을 어느 픽셀로 맞추는지는 확인하지 못했습니다.
- 검증 근거: git-blame.rs 186-192는 painter_at(rect)로 자른 채 선 중심을 rect 위끝에 두어 절반이 잘립니다. 원본 blame-footer-bar.tsx 8의 border-t는 상자 안 1px 전부입니다.
- 검증자의 정정(수정 제안보다 우선): 배율 2에서 0.5pt(물리 1px)가 남습니다. 글 위치의 0.5px 차이는 무시 대상입니다.
- 고칠 파일 후보: native/taide-native-app/src/git-blame.rs

## missed-git-1: diff 보기 inline의 삭제 줄 전구 메뉴(Copy deleted line, Revert this change) — 메뉴 항목의 글자색, hover 색, 여백과 모서리

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 low, 종류 color
- 원본(old-taide/src/shared/lib/monaco/theme.ts:149): Monaco 문맥 메뉴(inlineDiffDeletedCodeMargin.js 51)의 menu.foreground = app.foreground, 배경 menu.background, 선택 menu.itemHover
- native(native/taide-native-ui/src/diff-view.rs:2111): egui::Popup에 menu_style만 적용하고 ui.button을 써서 글자색이 button.foreground, hover 바탕이 button.hoverBackground입니다. 앱의 다른 메뉴가 쓰는 ui_menu의 틀, 여백, 색을 쓰지 않습니다.
- 보이는 차이: vitesse-dark와 vitesse-light는 button.foreground와 menu.background의 대비가 1.00이라 메뉴 글자가 보이지 않고, tokyo-night-light는 1.42입니다. 다른 테마에서도 앱의 다른 메뉴와 색, 여백, 모서리가 다릅니다.
- 수정 제안: git-graph.rs 466-477처럼 ui_menu::popup과 ui_menu::content, ui_menu::Item으로 바꿉니다. 첫 항목 초점과 Escape 닫기 동작을 유지하는 기존 검사를 함께 확인합니다.
