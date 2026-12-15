# native 분할선 위에서 크기 조절 커서가 나오지 않음 (프로젝트 사이·pane 사이·편집기와 미리보기 사이)

작성일: 2026-12-15 · lane fix-desktop-14 묶음 1/2(dividers) · 대상 user-9, d13-resize-handle-audit · QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-dividers.md`

## 증상

사용자 보고(2026-12-15, user-9): 프로젝트 두 개를 나란히 둔 화면에서 사이의 분할선에 마우스를 올려도 좌우 크기 조절 커서(`<|>`)가 나오지 않습니다. 같은 모양이 편집 영역을 나눈 pane 사이, Markdown 편집기와 미리보기 사이에도 있었습니다. 분할선 hover 색(`app.focusBorder`)도 바뀌지 않았습니다. 또 코드 분석상(원인 3) 누름 영역 8px 중 옆 pane 위에 걸친 3~4px은 그 자리의 탭·편집기처럼 click/drag를 받는 위젯이 hover와 누름을 가져갔습니다(고치기 전 검사의 `grip` 단계는 커서·색이 없는 결함과 겹쳐 이 원인만 따로 가르지는 못합니다).

## 원인

1. `native/taide-native-ui/src/shell.rs` `split_regions`(slot 분할 `shell-split`, pane 분할 `pane-split`)와 `native/taide-native-app/src/editor-markdown.rs` `regions`(`markdown-divider`)가 커서를 내지 않았습니다. shell.rs에서 크기 조절 커서를 내는 곳은 탐색기 분리선(`explorer_resize`, `ResizeColumn`)과 Problems 분리선(`problems_resize`) 두 곳뿐이었습니다.
2. 같은 세 분할선은 선을 늘 `app.border`로 그렸습니다. 원본 `PaneSeparator`는 `bg-app-border hover:bg-ring`입니다.
3. 세 분할선은 누름 영역(8px)을 양옆 내용보다 먼저 등록했습니다. egui의 hit test는 같은 층에서 나중에 등록한 위젯을 위로 보므로, 누름 영역 중 옆 pane 위에 걸친 부분은 탭·편집기 같은 click/drag 위젯이 hover와 누름을 가져갔습니다(`native/vendor/egui-input/src/hit_test.rs` 212-416, 동점이면 마지막 = 위). 원본 react-resizable-panels는 문서 전체의 pointer 이벤트에서 분리선 누름 영역을 먼저 판정하고(`react-resizable-panels.js` 612-627 `we`, 1180-1198 pointerdown capture) hover·끄는 중에는 `*, *:hover { cursor: … !important }`를 문서에 겁니다(367-444).
4. 커서를 위젯 순서대로 덮어쓰는 egui에서, 분할선이 커서를 내더라도 나중에 그리는 편집기(`editor_surface.rs` 3723-3783 I-beam)·터미널(`terminal_surface.rs` 4676-4683, 위치 기준)이 덮어쓸 수 있었습니다.

## 해결

- `native/taide-native-ui/src/split.rs`에 공용 `divider_cursor(dir)`(좌우 `ResizeColumn` = `col-resize`, 상하 `ResizeRow` = `row-resize`)와 `divider_pointer`·`DividerPointer::raise`를 두었습니다. 분할선마다 초점용 손잡이(`Sense::focusable_noninteractive`, 기존 id, 키보드·탭 순서 그대로)와 포인터 대상(`Sense::DRAG`, id에 salt)을 나눕니다. 포인터 대상은 양옆 내용보다 먼저 한 번 등록해 이번 프레임의 끌기 값을 읽고, 내용을 그린 뒤 `InteractOptions { move_to_top: true }`로 다시 등록해 다음 프레임 hit test에서 양옆 내용 위에 놓입니다(egui `Window` 가장자리 크기 조절과 같은 방식, `containers/window.rs` 1064-1091). hover 또는 끄는 중이면 이 마지막 등록 때 커서를 내므로 양옆 내용의 커서를 덮고, 끄는 동안 포인터가 누름 영역을 벗어나도 유지됩니다.
- `split_regions`는 hover·끄는 중 선을 `focus_border`(`app.focusBorder`)로 그립니다. `slot_tree`·`pane_tree`가 자식을 다 그린 뒤 `raise`합니다.
- Markdown 분할선은 `regions`가 같은 방식으로 감지하고(색 인자는 `(app.border, app.focusBorder)`), `domains/editor.rs`가 미리보기를 그린 뒤 `raise_divider`를 부릅니다.
- 손잡이 점검(d13)에서 원본과 달랐던 세 곳: Problems 분리선과 Git 그래프 분리선은 원본 세로 `PaneSeparator`의 `row-resize`인데 `ResizeVertical`(`ns-resize`)이었고, diff 가운데 sash는 원본 monaco sash가 mac에서 `col-resize`(`sash.css` 21-23, `sash.js` 232-233·343)인데 늘 `ResizeHorizontal`(`ew-resize`)이었습니다. 앞 둘은 `divider_cursor(Vertical)`, sash는 `os().is_mac()`이면 `ResizeColumn`으로 고쳤습니다.

## 검사

UI 하네스 4개(`tests/workbench.rs` 3, `tests/diff-view.rs` 1), 실제 App 3개(`application-shell-dividers-tests.rs` 2, `application-git-graph-tests.rs` 1). 고치기 전 실패 출력과 고친 뒤 통과는 QA 문서 5절입니다. 고치기 전 실패로 확인한 것은 커서·선 색이고, 원인 3(누름 우선)은 lane 리뷰 반영(QA 12.2)에서 끌기를 옆 내용 위에서 시작하는 단언으로 보강했습니다(구현 뒤라 고치기 전 실행 기록 없음).

## 부작용(사용자 확인 대기)

오른쪽 slot의 탐색기가 접혀 있으면 그 분리선 누름 영역이 slot 분할선 누름 영역과 7px 겹치고, 이제 slot 분할선이 위에 있어 그 자리를 끌면 탐색기가 펼쳐지지 않고 slot 크기만 바뀝니다(이전 native는 탐색기만, 원본은 둘 다). QA 7·12절.

## 재발 방지

- egui에서 분할선처럼 내용 사이에 걸친 누름 영역은 내용보다 먼저 등록하면 내용에 덮입니다. 내용을 그린 뒤 다시 위로 올리거나(`DividerPointer`), 내용 뒤에 한 번만 등록합니다(탐색기·Problems·Git 분리선처럼).
- `Context::read_response`는 프레임 사이에 부르면 `this_pass`(두 프레임 전)를 먼저 읽습니다(`context.rs` 1549-1557, 2991 swap). 끄는 중 위치처럼 프레임마다 바뀌는 값은 한 프레임 더 그린 뒤 읽습니다.
