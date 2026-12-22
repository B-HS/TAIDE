# fix-desktop-31-surfaces 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 15건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## terminalPreview-5: 마크다운 편집기의 도구 줄 — 미리보기 전환 버튼과 줄 틀

- 판정: 확인, 두드러짐 high, 종류 layout
- 원본(old-taide/src/widgets/editor-pane/editor-pane.tsx:549): 줄: h-8(32) border-b border-app-border px-2(8). 버튼(58-59행): 24×24, 배경 없음, 아이콘 16 appSidebar.iconDefault, hover 때만 appSidebar.itemHover 배경, 켜도 모양 변화 없음, 도움말은 아래쪽 앱 Tooltip.
- native(native/taide-native-app/src/editor-markdown.rs:260): egui 기본 Button(264-268행)이라 늘 button.background 채움과 panel.inputBorder 테두리가 있고, 켜면 list.activeBackground로 채워집니다. 오른쪽 여백 0, 아래 테두리 없음. 아이콘은 직접 그린 16×16 사각형과 선 1.5(277-288행), 도움말은 egui on_hover_text(296행).
- 보이는 차이: 마크다운 파일을 열 때마다 오른쪽 위에 상자 모양 버튼이 창 끝에 붙어 보이고, 편집기와 나누는 선이 없습니다. 켜면 버튼 색이 바뀌고 아이콘도 다른 아이콘보다 큽니다. 도움말 모양과 뜨는 시점도 다른 버튼과 다릅니다.
- 수정 제안: 줄을 높이 32 Rect로 잡아 아래 1px을 app.border로 그리고 좌우 8 안에 둡니다. 버튼은 다른 화면이 쓰는 공용 아이콘 버튼(24, 반지름 4, hover 배경만)과 Lucide Columns2 16, crate::tooltips::Trigger(BOTTOM)로 바꾸고 selected 채움을 없앱니다. 접근성의 눌림 상태는 유지합니다.
- 검증 근거: editor-markdown.rs 260-297은 egui 기본 Button(selected), 직접 그린 16px 사각형, on_hover_text이고 아래 선과 px-2 여백이 없습니다. 원본 editor-pane.tsx 549-566과 다릅니다.
- 검증자의 정정(수정 제안보다 우선): lucide_icons에 Columns2가 없어 SVG를 추가해야 합니다.
- 고칠 파일 후보: native/taide-native-app/src/editor-markdown.rs, native/taide-native-ui/src/lucide-icons.rs

## terminalPreview-7: 시트 미리보기 — 칸 사이 테두리

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/preview/spreadsheet-preview.tsx:84): table border-collapse, td border 1px(89행). 이웃 칸이 선 하나를 함께 써 1px입니다.
- native(native/taide-native-app/src/preview_spreadsheet_surface.rs:323): 칸마다 rect_stroke 1px을 StrokeKind::Inside로 네 변에 그립니다(323-328행). 이웃 칸의 선이 나란히 붙어 안쪽 선이 2px입니다.
- 보이는 차이: xlsx를 열면 표 안쪽의 가로·세로 선이 원본의 두 배 굵기이고, 바깥 테두리만 1px이라 굵기가 고르지 않습니다.
- 수정 제안: 칸마다 오른쪽과 아래 1px만 그리고, 첫 행의 위와 첫 열의 왼쪽만 따로 그립니다. 행 높이 25는 그대로 둡니다.
- 검증 근거: preview_spreadsheet_surface.rs 323-328이 칸마다 네 변을 Inside로 그리고, 원본은 border-collapse입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_spreadsheet_surface.rs

## terminalPreview-8: 시트 미리보기 — 표가 영역보다 좁을 때의 열 폭

- 판정: 미정, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/preview/spreadsheet-preview.tsx:84): w-full 자동 배치 표. 브라우저는 남는 폭을 각 열의 내용 폭에 비례해 나눕니다(CSS Tables 규칙, WebKit 소스는 열지 못함).
- native(native/taide-native-app/src/preview_spreadsheet_surface.rs:286): extra = (width - natural_width) / 열 수. 모든 열에 같은 폭을 더합니다(286-290, 314행).
- 보이는 차이: 내용 폭 40과 200인 두 열을 폭 1000에 그리면 원본은 약 167과 833, native는 420과 580입니다. 짧은 번호 열이 지나치게 넓어집니다.
- 수정 제안: 열 폭을 widths[i] × (width / natural_width)로 바꿉니다. natural_width가 영역보다 클 때는 지금처럼 그대로 둡니다.
- 검증 근거: native가 남는 폭을 열마다 같게 더하는 것은 확인했습니다. 원본의 비례 분배는 WebKit 자동 표 배치의 동작이라 저장소 안 코드로 확인할 수 없습니다.
- 검증자의 정정(수정 제안보다 우선): WebKit AutoTableLayout은 auto 열의 최대 내용 폭에 비례해 나누는 것으로 알려져 있습니다. 비례 분배로 바꾸는 위험은 낮습니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_spreadsheet_surface.rs

## terminalPreview-9: 마크다운 미리보기 — 정렬을 적지 않은 표의 머리글 칸

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(node_modules/marked/lib/marked.esm.js:1796): 정렬이 없으면 <th>에 align을 쓰지 않습니다(1796-1798행). markdown-preview.tsx 21행과 preflight에 text-align이 없어 브라우저 기본값인 가운데 정렬이 됩니다.
- native(native/taide-native-app/src/editor-markdown-parse.rs:152): 정렬이 없어도 align="left"를 써넣습니다(149-154행). editor-markdown-table.rs 140행의 th 가운데 규칙은 이 때문에 쓰이지 않습니다.
- 보이는 차이: | --- | 로 쓴 보통 표에서 머리글이 왼쪽으로 붙습니다. 원본은 본문이 머리글보다 넓은 열에서 머리글이 가운데에 옵니다.
- 수정 제안: Alignment::None이면 align 속성을 쓰지 않고 <th> 또는 <td>만 냅니다. 이후 표 해석이 th는 Center, td는 Default로 처리합니다.
- 검증 근거: marked tablecell은 정렬이 없으면 align을 쓰지 않아 th가 UA 기본 가운데이고(preflight에 text-align 초기화 없음), editor-markdown-parse.rs 149-154는 left를 써넣어 editor-markdown-table.rs 140의 th Center 규칙이 쓰이지 않습니다.
- 고칠 파일 후보: native/taide-native-app/src/editor-markdown-parse.rs

## terminalPreview-10: PDF·HWP 미리보기 — 위쪽 도구 줄의 가운데 정렬

- 판정: 확인, 두드러짐 medium, 종류 layout
- 원본(old-taide/src/features/preview/pdf-preview.tsx:141): flex items-center justify-center gap-2 px-3. 버튼 묶음의 중심이 줄의 중심입니다(HWP는 hwp-preview.tsx 130행).
- native(native/taide-native-app/src/preview_pdf_surface.rs:140): add_space((남는 폭 - 묶음 폭) / 2 - GAP). egui add_space는 항목 간격을 더하지 않으므로(vendor/egui-input/src/ui.rs 1679, layout.rs 674) 8을 빼면 그만큼 치우칩니다. preview_hwp_surface.rs 125행도 같습니다.
- 보이는 차이: 쪽 이동·확대 버튼 묶음이 가운데보다 8px 왼쪽에 있습니다. 바로 아래 가운데 정렬된 쪽 그림과 어긋나 보입니다.
- 수정 제안: 두 곳에서 - GAP을 빼고 (남는 폭 - 묶음 폭) / 2만 씁니다. 묶음 중심과 줄 중심을 비교하는 검사를 PDF와 HWP에 더합니다.
- 검증 근거: add_space는 item_spacing을 더하지 않고 첫 위젯 앞에는 간격이 없으므로 -GAP만큼 8px 왼쪽으로 치우칩니다(pdf 140, hwp 125).
- 고칠 파일 후보: native/taide-native-app/src/preview_pdf_surface.rs, native/taide-native-app/src/preview_hwp_surface.rs

## terminalPreview-11: PDF·HWP·프레젠테이션 불러오는 중 — 회전 표시

- 판정: 확인, 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/preview/pdf-preview.tsx:125): lucide Loader2 size-5(20) animate-spin, editor.foreground. HWP 110행, 프레젠테이션 43행도 같습니다.
- native(native/taide-native-app/src/preview_status.rs:120): egui::Spinner 20. 선 굵기 3, 반지름 8, 길이가 계속 늘고 줄며 방향도 바뀌는 호입니다(vendor/egui-input/src/widgets/spinner.rs 41-58행).
- 보이는 차이: 큰 문서를 열 때 굵은 호가 늘었다 줄며 돕니다. 원본과 Git 패널은 얇은 고정 길이 호가 1초에 한 바퀴 돕니다.
- 수정 제안: Git 패널의 spinner(taide-native-ui/src/git-scm.rs 711-716행)가 쓰는 Loader 아이콘과 1초 1회전을 공용으로 빼서 20px, foreground 색으로 그립니다.
- 검증 근거: preview_status.rs 120은 egui Spinner(굵기 3, 길이가 변하는 호)이고 원본은 Loader2입니다. git-scm.rs의 spinner는 원본 방식입니다.
- 검증자의 정정(수정 제안보다 우선): 잠깐 보이는 상태라 low입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_status.rs, native/taide-native-ui/src/git-scm.rs

## terminalPreview-12: HTML·비디오·오디오 미리보기 — 메뉴나 끌기 중의 화면, 겹치는 알림

- 판정: 확인, 두드러짐 medium, 종류 state
- 원본(old-taide/src/features/preview/html-preview.tsx:9): 같은 문서 안의 iframe이라 메뉴·알림이 위에 뜨고 미리보기는 그대로 보입니다.
- native(native/taide-native-app/src/domains/preview.rs:653): is_web_view_unobstructed(653-662행)가 어떤 popup이든 열리거나 탭·프로젝트를 끄는 동안 WKWebView를 숨깁니다. 알림은 이 조건에 없고 egui 층(taide-native-ui/src/toast.rs 1026행)이라 OS 뷰 아래에 놓입니다.
- 보이는 차이: 미리보기를 켠 채 탐색기나 탭을 우클릭하면 미리보기가 빈 배경으로 사라졌다가 메뉴를 닫으면 돌아옵니다. 미리보기가 창 오른쪽 아래를 덮으면 그 자리에 뜨는 알림은 가려집니다. 알림 가림은 층 순서로 판단했고 실제 화면으로는 보지 못했습니다.
- 수정 제안: popup과 알림의 Rect가 미리보기 영역과 실제로 겹칠 때만 숨기도록 좁힙니다. 숨기기 직전 WKWebView 화면을 찍어 텍스처로 그려 두면 빈 화면도 막을 수 있습니다. 알림도 겹침 판정에 넣습니다.
- 검증 근거: is_web_view_unobstructed(653-662)는 모든 popup·drag에서 web view를 숨기고 toast는 조건에 없습니다. 2026-10-06 audit-preview 87행도 toast 가림 위험을 적었습니다.
- 검증자의 정정(수정 제안보다 우선): popup·drag 중 숨김은 NSView가 egui 위에 있어 메뉴가 가려지는 것을 막는 의도된 우회입니다. 실제 결함의 중심은 toast(와 도움말)가 web view 뒤에 가리는 것입니다. 겹침 판정 축소와 캡처 대체는 선택 사항입니다.
- 고칠 파일 후보: native/taide-native-app/src/domains/preview.rs, native/taide-native-ui/src/toast.rs

## terminalPreview-17: 읽기 전용 파일(편집기 영역, 옆 화면에서 함께 확인) — 읽기 전용 안내 띠

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/widgets/editor-pane/editor-pane.tsx:536): bg-status-warning/15 px-3(12) py-1(4) text-xs(12/16). 폭 전체의 옅은 경고색 띠입니다.
- native(native/taide-native-app/src/domains/editor.rs:7047): ui.colored_label(warning, 글). 배경과 안쪽 여백이 없고 글자는 기본 13px입니다.
- 보이는 차이: 큰 파일이나 인코딩이 손상된 파일을 열면 경고 띠 대신 노란 글자만 왼쪽 끝에 붙어 나옵니다.
- 수정 제안: warning 15% 배경 Frame에 여백 12/4, 글 12/16으로 그립니다. 프레젠테이션 안내 띠(preview_presentation_surface.rs 40-47행)의 틀을 참고합니다.
- 검증 근거: domains/editor.rs 7046은 ui.colored_label뿐이고 원본 536행은 bg-status-warning/15 px-3 py-1 text-xs 띠입니다.
- 검증자의 정정(수정 제안보다 우선): 큰 파일·손상 인코딩에서만 보여 low입니다.
- 고칠 파일 후보: native/taide-native-app/src/domains/editor.rs

## terminalPreview-18: 지원하지 않는 파일 안내 — 긴 파일 이름의 최대 폭

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/preview/unsupported-preview.tsx:19): max-w-md(448) truncate, 바깥 p-4(16).
- native(native/taide-native-app/src/preview_status.rs:134): Label.truncate()만 써서 영역 전체 폭까지 늘어납니다(134-141행). 바깥 여백 16이 없습니다.
- 보이는 차이: 파일 이름이 길면 448px에서 줄지 않고 창 양 끝까지 늘어납니다.
- 수정 제안: 이름의 최대 폭을 min(영역 폭 - 32, 448)로 두고 가운데에 놓습니다.
- 검증 근거: preview_status.rs의 파일 이름은 영역 폭까지 truncate하고 원본은 max-w-md와 p-4입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_status.rs

## terminalPreview-19: 미리보기 상태 안내와 빈 시트 — 글 줄 높이와 묶음 높이

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/preview/preview-status.tsx:12): text-sm은 줄 높이 20, 파일 이름 text-xs는 16입니다.
- native(native/taide-native-app/src/preview_status.rs:124): line_height를 주지 않아 글꼴 기본 행 높이를 씁니다(75-83, 124-132, 171-175행). preview_spreadsheet_surface.rs 61-77행도 같습니다.
- 보이는 차이: 아이콘·글·버튼 사이가 원본보다 몇 px 좁고 묶음이 조금 작습니다. 다른 빈 화면은 앞 lane이 20으로 맞춰 두어 서로도 다릅니다.
- 수정 제안: 14px 글에 line_height 20, 12px 글에 16을 주고 높이 계산에도 같은 값을 씁니다.
- 검증 근거: preview_status.rs는 line_height를 주지 않고 높이도 글꼴 행 높이로 계산합니다. 원본은 20과 16입니다.
- 검증자의 정정(수정 제안보다 우선): egui는 line_height를 주면 글자를 줄 상자 위에 붙이므로(terminalPreview-26) 글자 위치 보정을 함께 해야 합니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_status.rs, native/taide-native-app/src/preview_spreadsheet_surface.rs

## terminalPreview-20: PDF·HWP 미리보기 — 도구 줄 높이와 아래 선

- 판정: 확인, 두드러짐 low, 종류 layout
- 원본(old-taide/src/features/preview/pdf-preview.tsx:141): py-1.5(6+6) + 버튼 24 + border-b 1 = 37.
- native(native/taide-native-app/src/preview_pdf_surface.rs:194): 여백 6+6과 24로 36이고, 선은 아래 끝 좌표를 중심으로 그려 절반이 본문 쪽에 걸칩니다(133-198행). preview_hwp_surface.rs 149-153행도 같습니다.
- 보이는 차이: 도구 줄이 1px 낮고 아래 선이 반 픽셀 걸쳐 시트 탭 줄의 선보다 흐릴 수 있습니다.
- 수정 제안: 시트 탭 줄처럼 아래 여백에 1을 더하고 선은 bottom - 0.5에 그립니다.
- 검증 근거: 6+24+6 = 36이고 원본은 border-b를 포함해 37입니다. 선은 frame 아래 좌표를 중심으로 그립니다.
- 검증자의 정정(수정 제안보다 우선): 배율 2에서는 1pt 선이 물리 픽셀에 맞아 흐려지지 않습니다. 남는 차이는 높이 1px과 본문 쪽 0.5pt 겹침뿐입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_pdf_surface.rs, native/taide-native-app/src/preview_hwp_surface.rs

## terminalPreview-21: 프레젠테이션 미리보기 — 선택한 슬라이드에 마우스를 올렸을 때

- 판정: 확인, 두드러짐 low, 종류 state
- 원본(old-taide/src/features/preview/presentation-preview.tsx:74): hover:bg-explorer-item-hover가 bg-explorer-item-selected보다 뒤에 놓여, 선택한 행도 hover 색으로 바뀝니다.
- native(native/taide-native-app/src/preview_presentation_surface.rs:185): 선택이면 항상 selected 색이고 hover는 선택하지 않은 행에만 씁니다(185-194행).
- 보이는 차이: 선택한 슬라이드에 마우스를 올려도 색이 바뀌지 않습니다.
- 수정 제안: hovered를 먼저 판정해 hover 색을 쓰고, 아니면 선택 색을 씁니다.
- 검증 근거: 원본은 hover: 유틸리티가 선택 바탕보다 우선하고, native 185-194는 선택이 우선입니다. 탐색기 D7 결정(hover 우선)과도 같은 방향입니다.
- 고칠 파일 후보: native/taide-native-app/src/preview_presentation_surface.rs

## terminalPreview-26: 마크다운 미리보기 — 줄 상자 안 글자의 세로 위치

- 판정: 확인, 두드러짐 low, 종류 typography
- 원본(old-taide/src/features/editor/markdown-preview.tsx:17): 문단 leading-relaxed(14 × 1.625 = 22.75). 브라우저는 남는 높이를 글자 위아래에 반씩 둡니다.
- native(native/taide-native-ui/src/editor-markup-preview.rs:17): 줄 높이 22.75와 20은 같지만 글자가 줄 상자 위쪽에 붙습니다. QA 2026-11-09-misc-preview-2 5절과 fix-desktop-17 centered-states 6절에 남은 차이로 적혀 있습니다.
- 보이는 차이: 문단 글자가 약 3px, 표 칸과 코드 블록 글자가 약 2px 위로 치우쳐 표 칸 안에서 위아래 여백이 다르게 보입니다. epaint 소스는 열지 못해 QA 기록을 근거로 적었습니다.
- 수정 제안: 줄 높이를 주는 공용 글 함수에서 (줄 높이 - 글꼴 행 높이) / 2만큼 내려 그리거나 TextFormat valign을 Center로 둡니다. line_height를 쓰는 다른 화면에도 함께 적용합니다.
- 검증 근거: epaint 0.36.2 text_layout.rs 964-986에서 확인했습니다. 남는 줄 높이가 글자 아래에 붙습니다. QA 2026-11-09 misc-preview-2 80행과 centered-states 114행은 남은 차이 기록이며 결정이 아닙니다.
- 검증자의 정정(수정 제안보다 우선): 제안한 'valign Center'는 효과가 없습니다. 한 줄의 글자가 모두 같은 line_height면 max_row_height - glyph.line_height가 0입니다. 그릴 때 (줄 높이 - 글꼴 행 높이)/2만큼 내려야 합니다.
- 고칠 파일 후보: native/taide-native-ui/src/editor-markup-preview.rs, native/taide-native-ui/src/editor-markup-aligned.rs

## terminalPreview-27: 마크다운 미리보기 — 할 일 목록의 체크 상자

- 판정: 미정, 두드러짐 low, 종류 icon
- 원본(old-taide/src/features/editor/markdown-preview.tsx:33): marked가 만든 비활성 input checkbox를 WebKit 기본 모양으로 그립니다. 이 파일에 따로 준 스타일이 없습니다.
- native(native/taide-native-ui/src/editor-markup-aligned.rs:171): 13px egui 기본 Checkbox를 비활성으로 그립니다. 앱 입력 색 바탕에 꺾은선 표시입니다.
- 보이는 차이: 완료 항목이 원본은 macOS 모양의 채워진 체크 상자이고 native는 테두리 상자 안의 가는 표시라 완료와 미완료의 구분이 약할 수 있습니다. WebKit이 그리는 실제 모양은 보지 못했습니다.
- 수정 제안: 원본 화면을 한 번 찍어 비교한 뒤, 13px 둥근 상자에 채움과 흰 체크를 직접 그리는 작은 함수로 바꿉니다.
- 검증 근거: marked의 disabled checkbox는 DOMPurify 기본 설정에서 남고 native는 egui 비활성 Checkbox인 것은 확인했습니다. WebKit의 실제 모양은 코드로 정할 수 없습니다.
- 고칠 파일 후보: native/taide-native-ui/src/editor-markup-aligned.rs, native/taide-native-ui/src/editor-markup-preview.rs

## missed-terminalPreview-1: 마크다운 편집기의 분할 미리보기 — 분할선 더블클릭

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 low, 종류 behavior
- 원본(old-taide/src/widgets/editor-pane/editor-pane.tsx:504): 미리보기 Panel defaultSize='50%'. react-resizable-panels의 분할선 dblclick 처리기가 defaultSize로 되돌림
- native(native/taide-native-app/src/editor-markdown.rs:336): 끌기와 좌우 화살표만 처리하고 더블클릭 처리가 없음
- 보이는 차이: 분할 비율을 바꾼 뒤 분할선을 두 번 눌러도 반반으로 돌아가지 않습니다.
- 수정 제안: divider 응답이 두 번 눌리면 entry.fraction을 INITIAL_FRACTION(0.5)으로 되돌립니다. shell-27의 Problems 분할선과 함께 고칩니다.
