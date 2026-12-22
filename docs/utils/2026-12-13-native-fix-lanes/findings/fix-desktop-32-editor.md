# fix-desktop-32-editor 가 고칠 화면 차이 전문

2026-12-22 화면 원본 대조(요약: `docs/quality-assurance/2026-12-22-native-screen-parity-audit.md`)의 finding 가운데 이 묶음의 몫 4건입니다. `old-taide/` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide/`(원본 v0.3.0, 읽기 전용)를 뜻합니다. 줄 번호는 대조 시점(`8b929918` 부근) 기준이라 밀렸을 수 있습니다.

## missed-editor-1: 편집기 본문(모든 파일 탭) — 현재 줄 강조의 범위와 선택 중 표시

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 high, 종류 state
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/currentLineHighlight/currentLineHighlight.js:150): renderLineHighlight 기본값 'line'(원본 code-editor.tsx가 바꾸지 않음): 본문 영역에만 칠하고 줄 번호 여백은 제외, 모든 선택이 비어 있을 때만 칠함, 커서가 여러 개면 모든 커서 줄
- native(native/taide-native-ui/src/editor-paint.rs:152): self.rect.left()부터 전체 폭(줄 번호 여백 포함)을 primary 커서 줄에만 칠하고 선택 여부를 보지 않음(109-110행)
- 보이는 차이: 커서 줄의 띠가 줄 번호 칸까지 이어지고, 글자를 선택해도 띠가 남아 선택 색과 겹칩니다. 편집기를 쓰는 내내 보입니다.
- 수정 제안: 모든 선택이 비어 있을 때만 text_rect.left()부터 칠하고 커서가 있는 줄 전부에 적용합니다. QA 2026-10-06 batch6-decorations-anchors 8절 281행과 2026-12-03 audit-misc-git-editor 51행이 뒤로 미룬 항목이며, 일부러 다르게 둔 결정은 찾지 못했습니다.

## missed-editor-2: 편집기 본문 — 선택 영역의 모서리

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 low, 종류 layout
- 원본(node_modules/monaco-editor/esm/vs/editor/browser/viewParts/selections/selections.css:22): roundedSelection 기본 true: 선택의 바깥 모서리 3px 둥글림
- native(native/taide-native-ui/src/editor-paint.rs:180): rect_filled의 모서리 0.0: 줄마다 각진 사각형
- 보이는 차이: 드래그 선택의 모서리가 원본과 달리 각져 보입니다.
- 수정 제안: 줄별 선택 사각형의 바깥 모서리를 3px로 둥글리고 이웃 줄과 맞닿는 모서리는 Monaco selections.js 규칙을 따릅니다. QA 2026-12-03 audit-misc-git-editor 51행이 뒤로 미룬 항목입니다.

## missed-editor-3: 편집기 breadcrumb — 마지막(강조) 구간의 굵기

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 medium, 종류 typography
- 원본(old-taide/src/features/editor/breadcrumb-segment.tsx:24): text-editor-foreground font-medium(굵기 500)
- native(native/taide-native-app/src/breadcrumb-menu.rs:66): emphasized여도 FontId::proportional(12)라 굵기 400, 색만 바뀜
- 보이는 차이: 경로 끝의 현재 파일이나 심볼 이름이 원본처럼 굵게 강조되지 않습니다.
- 수정 제안: emphasized일 때 medium family로 galley를 만듭니다.

## missed-editor-4: 편집기 breadcrumb — 구간 hover 배경의 모서리와 색

- 판정: 검증자가 새로 찾음(반증 검증은 하지 않음), 두드러짐 low, 종류 color
- 원본(old-taide/src/features/editor/breadcrumb-segment.tsx:27): hover:bg-app-sidebar-item-hover, rounded-sm 4px
- native(native/taide-native-app/src/breadcrumb-menu.rs:10): RADIUS 2. 88행의 hover 색은 symbol-outline.rs 54행의 explorer.itemHover
- 보이는 차이: hover 배경이 덜 둥글고, 번들 테마 47개 중 11개(vscode dark 계열, darcula, night-owl 등)는 배경색도 원본과 다릅니다.
- 수정 제안: 모서리를 ui_tokens::RADIUS_SM으로, breadcrumb hover 색을 appSidebar.itemHover로 바꿉니다. 같은 값 2를 쓰는 git·상태 표시줄 파일들은 이 영역 밖이라 원본과 대조하지 않았습니다.
