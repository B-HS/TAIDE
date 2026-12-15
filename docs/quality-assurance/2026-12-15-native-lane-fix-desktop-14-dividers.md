# native lane fix-desktop-14 묶음 1/2 (dividers): 분할선 커서와 크기 조절 손잡이 점검

작성일: 2026-12-15 · lane `fix-desktop-14`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14`, 브랜치 `lane/fix-desktop-14`) · 기준 `59b4f4c8` · 버그 기록 `docs/bug/2026-12-15-native-split-divider-cursor.md`

대상: user-9(프로젝트 두 개를 나란히 둔 화면의 분할선 위에 크기 조절 커서가 나오지 않음, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 82행), d13-resize-handle-audit(크기 조절 손잡이 전체를 원본과 대조).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-9 | fixed | `native/taide-native-ui/src/split.rs`(공용 `divider_cursor`·`divider_pointer`·`DividerPointer::raise`), `native/taide-native-ui/src/shell.rs`(`split_regions`, `slot_tree`·`pane_tree`의 raise) | UI `슬롯_분할선은_좌우면_col_resize_위아래면_row_resize_커서와_ring_색을_hover와_끄는_동안_분할선을_벗어나도_낸다`, UI `pane_분할선은_좌우면_col_resize_위아래면_row_resize_커서와_ring_색을_옆_pane_탭_위_누름영역과_끄는_동안에도_낸다`, 실제 App `실제_app_나란히_연_두_프로젝트_사이_분할선은_hover와_옆_탐색기_위_누름영역과_끄는_동안_col_resize_커서를_낸다` |
| d13-resize-handle-audit | partial(12절 리뷰 반영에서 fixed → partial, 남은 것: 3절 표의 편집기 겹침 위젯 세 곳) | `shell.rs`(Problems 분리선 커서), `native/taide-native-ui/src/git-scm.rs`(그래프 분리선 커서), `native/taide-native-ui/src/diff-view.rs`(diff sash 커서), `native/taide-native-app/src/editor-markdown.rs`·`native/taide-native-app/src/domains/editor.rs`(편집기·미리보기 분할선) | UI `problems_분리선은_원본_세로_분할의_row_resize_커서를_hover와_끄는_동안_분리선을_벗어나도_낸다`, UI `가운데_분할선은_monaco_sash처럼_mac에서_col_resize_그밖에서_ew_resize_커서를_hover와_끄는_동안_낸다`, 실제 App `실제_app_markdown_편집기와_미리보기_사이_분할선은_hover와_양옆_누름영역과_끄는_동안_col_resize_커서와_ring_색을_낸다`, 실제 App `실제_app_그래프_분리선은_원본_세로_분할의_row_resize_커서를_hover와_끄는_동안_분리선을_벗어나도_낸다` |

d13의 점검 범위 중 편집기 겹침 위젯(완성 목록·hover 문서·찾기 위젯, 그리고 점검 중 찾은 참조 peek)의 손잡이는 지시대로 표(3절)에만 적었습니다. 고치지 않은 차이는 7절·9절입니다. 점검(표 작성) 의무는 채웠지만 원본과 다른 손잡이 세 곳(완성 목록 가장자리와 hover 문서 가장자리가 mac에서 `ew/ns-resize`로 원본 `col/row-resize`와 다름, 참조 peek의 `location-sash`·`location-height` 두 sash에 커서가 없음)이 남았으므로 d13의 상태는 partial입니다(12절).

## 2. 원본 근거

- 분할선은 모두 `src/features/split/pane-separator.tsx` 12-21 `PaneSeparator`입니다. 18행 `className={cn('bg-app-border hover:bg-ring shrink-0 transition-colors', isHorizontal ? 'cursor-col-resize' : 'cursor-row-resize')}`, 19행 두께 `thickness`(설정 `resizerThickness`, 기본 1, 범위 0~8, `src/shared/constants/layout.ts` 1-5). `--ring`은 `app.focusBorder`(`src/shared/styles/global.css` 155·291).
- 쓰는 곳: 프로젝트 slot 사이 `src/widgets/app-shell/shell-slot-tree-view.tsx` 133-138(`orientation={node.dir}`), 사이드바 `src/widgets/app-shell/project-shell.tsx` 154(horizontal), pane 사이 `src/widgets/editor-area/pane-node-view.tsx` 88-91, Problems `src/widgets/editor-area/editor-area.tsx` 529(vertical), 편집기·미리보기 `src/widgets/editor-pane/editor-pane.tsx` 503(horizontal), 보조 창 탐색기 `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 136(horizontal), Git 그래프 `src/widgets/git-panel/git-panel.tsx` 649(vertical). 모든 `Group`은 `resizeTargetMinimumSize={RESIZE_HIT_TARGET_SIZE}`(fine 8, coarse 20).
- react-resizable-panels(`/Users/hyunseokbyun/development/TAIDE/node_modules/react-resizable-panels/dist/react-resizable-panels.js`):
    - 누름 영역: 분리선 상자를 `resizeTargetMinimumSize`(fine 8px)까지 가운데 기준으로 넓힌 사각형(240-279). 문서 전체의 `pointermove`(1272-1322)·capture 단계 `pointerdown`(1180-1198, 1511)에서 이 영역을 먼저 판정하므로 그 위에 놓인 panel 내용보다 앞섭니다(`we` 612-627은 그룹보다 위에 쌓인 요소만 제외).
    - 커서: hover와 끄는 중(`state` hover/active)에 문서에 `*, *:hover {cursor: <값> !important; }`를 겁니다(416-444). 값은 WebKit(Tauri macOS WKWebView, `De()`가 Chrome/Firefox만 참, 370-372)에서 가로 그룹 `col-resize`, 세로 그룹 `row-resize`, 둘이 겹치면 `grab`(413). 끄는 중 한계에 닿았을 때의 `e-resize`류(398-410)는 `De()`가 참일 때만이라 Tauri에서는 쓰지 않습니다. 끄는 동안 포인터가 분리선을 벗어나도 문서 전체 규칙이라 커서가 유지됩니다.
    - 색: `hover:bg-ring`은 CSS `:hover`이므로 분리선 상자(두께 px) 위이거나 끄는 중 pointer capture(1293-1297)일 때입니다.
- monaco 손잡이(`/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/base/browser/ui/sash/sash.css` 21-62, `sash.js` 232-233·320-346): mac에서는 sash에 `mac` 클래스가 붙어 세로 sash `col-resize`, 가로 sash `row-resize`, 그 밖에서는 `ew-resize`·`ns-resize`. 한계 상태(minimum/maximum)면 `e-/w-/s-/n-resize`. diff 가운데 sash(`diffEditorSash.js` 55-78)는 상태가 Enabled/Disabled뿐이라 mac에서 늘 `col-resize`. diff 접힌 영역 띠는 `diffEditor/style.css` 34-50(`n-resize`·`s-resize`·`ns-resize`). 참조 peek은 `referencesWidget.js` 284 가로 `SplitView`(세로 sash)와 `zoneWidget.js` 352-388 가로 `_resizeSash`.

## 3. 원본 대 native 손잡이 표

| 손잡이 | 원본 | 원본 커서(macOS) | native 위치 | 고치기 전 native | 판정 |
| --- | --- | --- | --- | --- | --- |
| 프로젝트 slot 사이(좌우/상하) | `shell-slot-tree-view.tsx` 133 | `col-resize`/`row-resize`, hover·끄는 중 `bg-ring` | `shell.rs` `split_regions`(`shell-split`) | 커서 없음, 선 늘 `app.border`, 누름 영역을 양옆 내용보다 먼저 등록 | 결함 → 고침 |
| pane 사이(좌우/상하, 터미널 분할 포함) | `pane-node-view.tsx` 88 | 같음 | `shell.rs` `split_regions`(`pane-split`) | 같음 | 결함 → 고침 |
| 사이드바(탐색기) | `project-shell.tsx` 154 | `col-resize` | `shell.rs` `explorer_resize` | `ResizeColumn`, hover·끄는 중 `focus_border`, 내용 뒤 등록 | 일치 |
| 보조 창 탐색기 | `auxiliary-window-shell.tsx` 136 | `col-resize` | `shell.rs` `explorer_resize`(`auxiliary-explorer-separator`) | 같음 | 일치 |
| Problems | `editor-area.tsx` 529 | `row-resize` | `shell.rs` `problems_resize` | `ResizeVertical`(`ns-resize`), 내용 뒤 등록, 색 일치 | 결함 → `divider_cursor(Vertical)` |
| 편집기·Markdown 미리보기 | `editor-pane.tsx` 503 | `col-resize`, `bg-ring` | 앱 `editor-markdown.rs` `regions`(`markdown-divider`) | 커서 없음, 선 늘 `app.border`, 누름 영역을 편집기·미리보기보다 먼저 등록 | 결함 → 고침 |
| Git 변경 목록·그래프 | `git-panel.tsx` 649 | `row-resize` | `git-scm.rs` `graph_separator` | `ResizeVertical`, 내용 뒤 등록, 색 일치 | 결함 → `divider_cursor(Vertical)` |
| diff 가운데 sash·revert gutter sash | monaco `DiffEditorSash` | `col-resize`(mac), `ew-resize`(그 밖) | `diff-view.rs` `drag_split` | 늘 `ResizeHorizontal`(`ew-resize`), 편집기 뒤 등록 | 결함 → `os().is_mac()`이면 `ResizeColumn` |
| diff 접힌 영역 띠 위·아래 | `diffEditor/style.css` 34-50 | `n-resize`/`s-resize`/`ns-resize` | `diff-view.rs` `edge_cursor` | `ResizeNorth`/`ResizeSouth`/`ResizeVertical` | 일치 |
| 찾기 위젯 왼쪽 크기 조절 띠 | monaco find widget sash | `col-resize`(mac) | `editor-find-widget.rs` 833 | os별 `ResizeColumn`/`ResizeHorizontal` | 일치(표만, fix-desktop-10·12 소관) |
| 완성 목록 가장자리·모서리 | monaco `ResizableHTMLElement`(sash) | 가장자리 `col-resize`/`row-resize`(mac), 모서리 `nwse`/`nesw` | `editor-completion.rs` 365-374 | 가장자리 `ResizeHorizontal`/`ResizeVertical`, 모서리 `ResizeNwSe`/`ResizeNeSw` | 가장자리 차이(표만, fix-desktop-10·12 소관) |
| hover 문서 가장자리 | monaco `ResizableHTMLElement` | `col-resize`/`row-resize`(mac) | `editor-documentation.rs` 1033-1034 | `ResizeHorizontal`/`ResizeVertical` | 차이(표만, fix-desktop-10·12 소관) |
| 참조 peek 미리보기·목록 사이, peek 아래쪽 높이 | `referencesWidget.js` 284, `zoneWidget.js` 352 | `col-resize`, `row-resize`(mac) | `editor-locations.rs` 908 `location-sash`, 1148 `location-height` | 커서 없음 | 차이(표만, 편집기 겹침 위젯 소관) |
| 설정·대화상자 크기 조절, 표 열 너비 | 없음(원본 `src`의 `resize`는 textarea `resize-none`뿐, 열 너비 조절 없음) | - | 없음(대화상자는 `resizable(false)`, `shell.rs` 687) | - | 해당 없음 |

## 4. 구현

- `split.rs`: `divider_cursor(dir)`(좌우 `ResizeColumn`, 상하 `ResizeRow`)와 `divider_pointer(ui, handle, hit, cursor)`·`DividerPointer::raise(ui)`. 분할선 하나를 초점 손잡이(기존 id, `Sense::focusable_noninteractive`, 키보드·탭 순서·`read_response` 위치 그대로)와 포인터 대상(id에 salt, `Sense::DRAG`)으로 나눕니다. 포인터 대상은 양옆 내용 앞에서 한 번 등록해 이번 프레임 끌기 값으로 크기를 계산하고, 내용 뒤 `raise`에서 같은 사각형으로 `InteractOptions { move_to_top: true }` 재등록해 다음 프레임 hit test에서 양옆 내용 위에 놓습니다(egui `Window` 가장자리 크기 조절과 같은 방식, `native/vendor/egui-input/src/containers/window.rs` 1064-1091). hover 또는 끄는 중이면 `raise`가 커서를 내므로 양옆 내용(편집기 I-beam, 터미널 위치 기준 커서, 미리보기 링크 손가락)이 낸 커서를 덮고, 끄는 중 포인터가 누름 영역을 벗어나도 유지됩니다.
    - 초점 손잡이를 drag 감지로 두면 egui hit test의 "큰 drag 위젯 위의 작은 drag 위젯을 고른다" 규칙(`hit_test.rs` 319-339)이 같은 사각형의 손잡이를 골라 포인터 대상을 가립니다. 그래서 손잡이는 초점만 받습니다.
    - 한 id를 두 번 focusable로 등록하면 Tab 이동이 분할 안을 맴돕니다(`memory/mod.rs` 660-702 `interested_in_focus`가 같은 id를 두 번 관심 목록에 넣음). 그래서 id를 나눴습니다.
- `shell.rs` `split_regions`: 포인터 대상의 hover·끌기로 선을 `ring`(`focus_border`)으로 칠하고 끌기 값을 씁니다. `SplitStyle`에 `ring`을 더했고 `slot_tree`·`pane_tree`가 자식을 그린 뒤 `raise`합니다. Problems 분리선 커서는 `divider_cursor(SplitDir::Vertical)`.
- `git-scm.rs` `graph_separator`: 커서를 `divider_cursor(Vertical)`로.
- `diff-view.rs` `drag_split`: `ui.ctx().os().is_mac()`이면 `ResizeColumn`, 아니면 `ResizeHorizontal`(찾기 위젯 `editor-find-widget.rs` 833과 같은 규칙).
- 앱 `editor-markdown.rs` `regions`: 같은 방식으로 손잡이와 포인터 대상을 나누고 색 인자를 `(border, ring)`으로 받습니다. `raise_divider`를 새로 두어 `domains/editor.rs`가 미리보기를 그린 뒤 부릅니다. ring 색은 `editor_problem_colors.focus`(테마 키 `app.focusBorder`, 원본 `--ring`과 같은 키)를 넘깁니다.
- 두께는 기존대로 `resizerThickness`(`snapshot.resizer_thickness`, 앱 `settings.resizer_thickness`), 누름 영역은 `RESIZE_HIT_SIZE` 8px로 원본 fine 8px과 같습니다(두께 상한 8이라 상자가 누름 영역보다 넓어지는 경우 없음).

## 5. 검증

### 5.1 고치기 전 통과 수(제품 코드 변경 전)

- UI crate 전체: `cargo test --quiet --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir .../targets/fix-desktop-14 -- --skip snippet_ --skip 설치된_monaco` → 바이너리별 합 1076 passed, 0 failed(workbench 88, diff-view 44).
- 앱 lib 필터: `cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir .../targets/fix-desktop-14 -- shell_layout project_rail auxiliary --test-threads=2` → `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 1350 filtered out; finished in 7.71s`.

### 5.2 실패 검사 → 통과

새 검사를 먼저 쓰고 제품 코드를 고치기 전에 실행했습니다.

- UI(`--test workbench -- 좌우면 problems_분리선은_원본`): `test result: FAILED. 0 passed; 3 failed`.
    - slot·pane 두 검사 모두 좌우·상하 각각 `"center hover cursor Default"`, `"center hover line [#51_52_53_FF]"`(검사용 border 색), `"grip hover cursor Default"`, `"grip hover line [#51_52_53_FF]"`, `"dragged outside cursor Default"`, `"dragged outside line [#51_52_53_FF]"`.
    - Problems: `left: [ResizeVertical, ResizeVertical]`, `right: [ResizeRow, ResizeRow]`.
- UI(`--test diff-view -- monaco_sash`): `left: (Mac, [ResizeHorizontal, ResizeHorizontal])`, `right: (Mac, [ResizeColumn, ResizeColumn])`, `0 passed; 1 failed`.
- 앱 lib(`-- shell_dividers 그래프_분리선은_원본 --test-threads=2`): `test result: FAILED. 0 passed; 3 failed; … 1389 filtered out; finished in 0.89s`.
    - 두 프로젝트 사이: `"center hover cursor Default"`, `"beta explorer hover cursor Default"`, `"alpha editor hover cursor Default"`, `"dragged outside cursor Default"`.
    - markdown: `"center hover cursor Default"`, `"center hover line [#31_32_44_FF]"`(테마 `app.border`), `"editor side …"`·`"preview side …"` 같은 값, `"dragged outside cursor Default"`.
    - Git 그래프: `left: [ResizeVertical, ResizeVertical]`, `right: [ResizeRow, ResizeRow]`.

고친 뒤:

- UI(`--no-fail-fast --test workbench --test diff-view -- 좌우면 problems_분리선은_원본 monaco_sash`): diff-view `1 passed`, workbench `3 passed`.
- 앱 lib(`-- shell_dividers shell_layout project_rail auxiliary markdown graph_tests editor_cursor --test-threads=2`): `test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 1307 filtered out; finished in 13.27s`(새 App 검사 3개 포함, 끌기 크기 저장의 기존 검사 `실제_app_슬롯과_pane_분할선_끌기는_…`·markdown 분할 module 검사·Git 그래프 기존 검사 포함).

### 5.3 고친 뒤 통과 수와 게이트

- UI crate 전체(같은 명령): 바이너리별 합 1080 passed, 0 failed(workbench 91, diff-view 45, 나머지 바이너리 수 불변). 고치기 전 1076 + 새 검사 4.
- 앱 lib 필터(고치기 전과 같은 명령): 6절.
- 나머지 명령과 결과: 6절.

검사 작성 중 확인한 사실: egui `Context::read_response`는 프레임 사이에 부르면 `this_pass`(두 프레임 전 것)를 먼저 읽습니다(`native/vendor/egui-input/src/context.rs` 1549-1557, end_pass 2991의 swap). 끄는 중 위치처럼 프레임마다 바뀌는 값은 한 프레임 더 그린 뒤 읽도록 검사를 썼습니다.

## 6. 게이트 명령 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14`입니다. 경고는 모두 의존 crate(vendored `egui-input` deprecated 상수, `eframe` manifest, `wry-preview`)의 것이고 이 묶음의 crate에는 없습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI 전체 `cargo test --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 1080 passed, 0 failed(고치기 전 1076). `cargo fmt` 뒤 `--test workbench --test diff-view` 다시 실행: 91·45 passed |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets` | 종료 0 |
| 앱 lib `-- shell_layout project_rail auxiliary --test-threads=2`(고치기 전과 같은 필터, fmt 뒤) | `39 passed; 0 failed; … 1353 filtered out; finished in 7.51s`(고치기 전 39, filtered 1350 → 1353은 이 필터 밖의 새 검사 3개) |
| 앱 lib `-- shell_dividers shell_layout project_rail auxiliary markdown graph_tests editor_cursor --test-threads=2`(fmt 전) | `85 passed; 0 failed; … 1307 filtered out; finished in 13.27s` |
| 앱 lib `-- shell_dividers 그래프_분리선은_원본 editor_markdown --test-threads=2`(fmt 뒤) | `29 passed; 0 failed; … 1363 filtered out; finished in 0.58s` |
| 앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| UI·앱 `cargo fmt -- --check` | 둘 다 종료 0(`cargo fmt`를 한 번 돌렸고 바뀐 파일은 이 묶음이 고친 파일뿐, `git status`로 확인) |

시간 초과로 실패한 검사는 없었습니다. `markdown`·`graph_tests`·`editor_cursor` 필터는 고치기 전 통과 수를 따로 재지 않았습니다(고치기 전 기록은 5.1의 두 명령).

실행하지 않은 것: UI `snippet_` 검사(worktree에 `node_modules`가 없어 bun 원본 읽기가 실패, 이 변경과 무관, 메인 병합 게이트에서 실행), remote-web wasm check(원격 삭제로 적용 안 함), 앱 `string_audit`(새 사용자 문구 없음), 필터 없는 앱 전체 검사(메인 병합 때), 휴지통 검사(규칙상 제외).

## 7. 원본과 다르게 둔 점(근거)

- hover 색 범위: 원본 `hover:bg-ring`은 분리선 상자(두께 px, 기본 1px) 위에서만 바뀌고, 커서는 8px 누름 영역에서 바뀝니다. native는 이미 탐색기·Problems·Git 분리선이 8px 누름 영역 hover와 끄는 중에 `app.focusBorder`로 칠하므로(shell-57·git-30 행) slot·pane·편집기/미리보기 분할선도 같은 규칙으로 맞췄습니다. 1px 상자 위에서만 색을 바꾸면 같은 앱 안의 분리선끼리 규칙이 갈립니다.
- 두 분할선이 겹치는 자리(가로·세로 분할선의 교차점, 접힌 탐색기 분리선과 slot 분할선이 같은 x에 오는 경우): 원본은 두 그룹을 함께 끌고 커서가 `grab`입니다(`react-resizable-panels.js` 413, `we` 612-627이 모든 그룹의 누름 영역을 모음). native는 마지막에 올린 분할선 하나만 끕니다. 사용자 보고 범위 밖의 새 동작이라 넣지 않았습니다(9절 부채). 이 묶음 전과 달라진 점(12절 리뷰 반영에서 보충): 오른쪽 slot의 탐색기를 접으면 그 분리선(`explorer_regions`의 `panel_right = rect.left()`, 누름 영역 8px)이 slot 분할선의 8px 누름 영역과 7px 겹칩니다. 이 묶음 전에는 탐색기 분리선이 나중에 등록되어 겹친 7px을 가져갔고(그 자리를 오른쪽으로 끌면 탐색기가 펼쳐짐, shell-57), 지금은 `DividerPointer::raise`가 slot 분할선을 위로 올려 그 자리를 끌면 slot 크기만 바뀝니다. 탐색기는 토글(⌘B), 분리선 키보드(Enter), 겹치지 않은 오른쪽 1px로는 여전히 펼칠 수 있습니다.
- 초점 손잡이와 포인터 대상을 나눠서, 키보드로 초점을 준 분할선을 끌지 않고 클릭만 하면 egui의 "다른 곳 클릭" 규칙으로 초점이 풀립니다(`context.rs` 1759-1798, 손잡이가 hover로 잡히지 않음). 끌면 초점은 유지됩니다(`SurrenderFocusOn::Clicks`). 고치기 전 native는 클릭에도 초점을 유지했고, 원본은 누를 때 분리선에 초점을 줍니다(`react-resizable-panels.js` 1184-1189). 원본처럼 누를 때 초점을 주는 것은 이 묶음의 범위(커서) 밖의 동작 변경이라 하지 않았습니다.

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 두 개를 좌우로 나란히 열고 사이 분할선 위에 마우스를 올림, 분할선 양옆 3px(왼쪽 편집기·오른쪽 탐색기 위)에도 올림 | 좌우 크기 조절 커서(`col-resize`), 분할선이 포커스 테두리 색으로 바뀜 | user-9, 2절 |
| 그 분할선을 끌다가 마우스를 분할선에서 멀리(창 오른쪽 끝, 상태바 쪽) 움직임 | 끄는 동안 커서 유지, 놓으면 크기 저장 | 2절 라이브러리 416-444 |
| 프로젝트 두 개를 위아래로 나눔(slot 가장자리 drop) | 위아래 크기 조절 커서(`row-resize`) | 2절 |
| 편집 영역을 좌우·상하로 나눈 pane 사이 분할선, 옆 pane 첫 탭 위 3px | `col-resize`/`row-resize`, 탭이 아니라 분할선이 끌림 | 2절 |
| 사이드바(탐색기)와 편집 영역 사이 분리선 | `col-resize`(이번 묶음에서 바꾸지 않음, 확인만) | 3절 |
| Problems 패널 위쪽 분리선, Git 변경 목록과 그래프 사이 분리선 | 위아래 크기 조절 커서 | 3절 |
| Markdown 파일에서 미리보기를 켜고 편집기·미리보기 사이 분할선 | `col-resize`, 포커스 테두리 색, 편집기 글자 위 I-beam이 분할선 근처 3px에서는 크기 조절 커서로 바뀜 | 3절 |
| Git diff 탭 가운데 분할선 | `col-resize` | 3절 |
| (12절 추가) 프로젝트 둘을 좌우로 열고 오른쪽 프로젝트의 탐색기를 접은 뒤 두 프로젝트 사이를 오른쪽으로 끌기 | 지금 native: slot 크기만 바뀌고 탐색기는 접힌 채(이 묶음 전 native는 탐색기만 펼쳐짐, 원본은 둘 다). 사용자가 어느 쪽을 원하는지 확인 | 7절, 12절 |
| (12절 추가) 분할선에 Tab으로 초점을 준 뒤 그 분할선을 끌지 않고 클릭 | 초점이 풀림(이 묶음 전 native는 유지, 원본은 누를 때 분할선에 초점). 끌고 나서 화살표 키로 조절하려면 Tab으로 초점을 줘야 함(이 묶음 전에도 끌기는 초점을 주지 않았음) | 7절 셋째 항목 |
| (12절 추가) 분할선 바로 옆 4px 안의 스크롤 막대 가장자리·첫 탭·헤더 빈 곳을 누르기 | 그 위젯이 아니라 분할선이 끌림(원본 react-resizable-panels의 8px 가로채기와 같음). fix-desktop-12의 스크롤 막대 공용 규칙과 겹쳐 어색하지 않은지 병합 뒤 확인 | 2절, 12절 |

macOS에서 `col-resize`와 `ew-resize`, `row-resize`와 `ns-resize`가 같은 모양으로 보일 수 있습니다(시스템 커서 대응은 winit·WebKit 몫). 자동 검사는 egui `CursorIcon` 값까지만 확인합니다.

## 9. 테스트 부채

- 분할선 교차점·겹침(7절 둘째 항목): 재현 조건은 가로 분할 안에 세로 분할이 있는 slot·pane 트리의 교차점, 또는 오른쪽 slot의 탐색기를 접은 상태의 slot 분할선. 생략 이유는 원본 동작(두 그룹 동시 끌기, `grab` 커서)을 새로 만드는 일이라 범위 밖. 남은 위험은 그 자리에서 한쪽만 끌림이고, 접힌 탐색기 경우는 이 묶음 전(탐색기만 펼침)과 결과가 바뀌었습니다(7절). 지금 동작을 고정하는 자동 검사는 두지 않았습니다(사용자 결정 대기, 12절). 사용자가 교차점 동시 끌기나 탐색기 우선을 고르면 그때 검사와 함께 실행합니다.
- 편집기 겹침 위젯 손잡이(3절 표의 완성 목록·hover 문서 가장자리 `ew/ns` 대 원본 mac `col/row`, 참조 peek 두 sash 커서 없음): 지시대로 표에만 적었습니다. 겹침 위젯 커서를 맡은 lane(fix-desktop-12)이 이 세 곳을 실제로 받는지 메인이 병합 전에 확인해야 하고, 받지 않으면 다음 차수로 넘깁니다. d13이 partial인 이유입니다.
- 실제 OS 커서 모양: headless라 `platform_output.cursor_icon`까지만 확인했습니다. 8절 실기 항목.

## 10. 범위 밖 파일 수정 사유

- `native/taide-native-ui/src/split.rs`: slot·pane·편집기/미리보기 분할선이 함께 쓰는 공용 도우미(두 crate에서 세 곳)라 shell.rs 대신 기존 공용 모듈에 두었습니다.
- `native/taide-native-ui/src/git-scm.rs`, `diff-view.rs`, 앱 `editor-markdown.rs`·`domains/editor.rs`: 3절 표에서 결함으로 판정한 손잡이의 파일입니다. `domains/editor.rs`는 `regions` 인자(색 두 개)와 미리보기를 그린 뒤 `raise_divider` 한 줄입니다.
- 앱 `editor-markdown-tests.rs`: `regions` 인자 모양이 바뀌어 기존 module 검사 다섯 곳의 색 인자를 `DIVIDER_COLORS` 상수(두 색 모두 기존과 같은 GRAY)로 바꿨습니다. 단언은 그대로입니다.
- 새 실제 App 검사 파일 `native/taide-native-app/src/application-shell-dividers-tests.rs`(선언은 `domains/shell.rs` 끝 검사 모듈 목록, rustfmt가 이름 순으로 정렬). `application-shell-layout-tests.rs`(fix-desktop-11 소관)는 건드리지 않았습니다. Git 그래프 검사는 기존 `application-git-graph-tests.rs` 끝에 하나 더했습니다.

## 11. 문서와 다른 점

- `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 82행은 user-9를 "lane `fix-desktop-13`의 dividers 묶음"으로 적었지만 실제 배정은 `fix-desktop-14` 묶음 1/2(dividers)입니다(같은 문서 92행도 "같은 lane 의 dividers 묶음이 user-9"). 사용자 결정 기록이라 고치지 않고 여기에 적습니다.
- 영역 문서(`10-remaining-shell.md`·`16-remaining-commands-ui.md`·`20-gates-31-33.md`·`03-architecture.md`)에는 slot·pane 분할선이나 손잡이 커서를 다루는 절이 없어 갱신 줄을 더하지 않았습니다.

## 12. 수정(fix-desktop-14 lane 리뷰 반영, 2026-12-15)

차단 항목은 없었고, 과대 판정 두 건(d13 상태, shell-51·71의 "고치기 전 실패 확인")과 비차단 항목을 반영했습니다. slot-drag 묶음 몫은 그 QA의 10절입니다.

### 12.1 판정 정정

| 리뷰 항목 | 확인 | 반영 |
| --- | --- | --- |
| 과대 판정: d13을 fixed로 적었지만 3절 표에 편집기 겹침 위젯 세 곳이 남음 | 맞음. 지시가 그 부분을 표에만 적도록 했으므로 점검 의무는 채웠지만 결과 상태는 partial | 1절 표와 반환 idStatus를 partial로, remaining에 세 곳(완성 목록 가장자리 `editor-completion.rs` 365-374, hover 문서 가장자리 `editor-documentation.rs` 1033-1034, 참조 peek `editor-locations.rs` 908 `location-sash`·1148 `location-height`). 그 파일은 fix-desktop-12 경계라 고치지 않음 |
| 과대 판정: 기능표 shell-51·71의 "고치기 전 실패 확인"은 커서·색에만 참, 누름 영역 우선은 hover로만 간접 확인 | 맞음. 5.2의 실패 출력은 모두 hover·끄는 중의 커서·선 색이었고, 끌기는 분할선 가운데에서 시작했음 | 누름 검사를 보강(12.2)하고 기능표 shell-51·71·editor-72의 문장을 "고치기 전 실패 확인은 커서·선 색, 누름 우선은 구현 뒤 보강(고치기 전 실행 기록 없음)"으로 고침 |

### 12.2 누름 영역 우선 검사 보강

분할선 끌기를 가운데가 아니라 양옆 내용 위(누름 영역 안쪽)에서 시작하도록 바꾸고, 그 누름이 옆 위젯의 끌기를 함께 시작하지 않는지 단언했습니다. 구현 뒤에 쓴 단언이라 고치기 전 실행 기록은 없습니다(이 lane은 제품 코드를 임시로 되돌리지 않습니다). 대신 raise가 없을 때 어떻게 실패하는지 egui hit test로 확인했습니다(`native/vendor/egui-input/src/hit_test.rs` 368-412: 위에 있는 위젯이 click만 감지하면 click은 위 위젯, drag는 아래 위젯을 함께 보고하고, 위에 있는 위젯이 drag 전용이면 click을 버림).

| 검사 | 바꾼 것 | raise 없이 실패하는 방식(분석) |
| --- | --- | --- |
| UI `슬롯_분할선은_…`·`pane_분할선은_…`(공용 도우미 `divider_findings`) | 끌기 시작점을 `grip`(slot: 오른쪽 slot 헤더 안 3px, pane: 옆 pane 첫 탭·탭 줄 위 3px)으로 옮기고, 끄는 동안 `project_drag::is_dragging`·`tab_drag::is_dragging`이 참이면 finding | slot: 헤더 grip(click)이 위라 헤더 누름이 project drag가 되어 finding. pane: 탭(`shell.rs` `tab`의 `Sense::drag()` scope와 그 안의 `tab-surface` click 면)이 분할선 포인터보다 나중에 등록되어 위에 있으므로 탭 끌기가 시작되고 분할선이 움직이지 않아 "the divider moves" 단언과 tab drag finding으로 실패 |
| UI `슬롯_헤더의_닫기_버튼과_root누락_경고와_옆_분할선에서_시작한_누름은_헤더_끌기가_되지_않는다` | 분할선 부분의 누름을 두 slot 사이 틈의 가운데(어느 헤더 grip에도 없음)에서 왼쪽 헤더 안 2px·오른쪽 헤더 안 2px 두 곳으로 바꿈(`HEADER_DIVIDER_PROBE`, 분할선 8px 누름 영역 안을 컴파일 시 단언) | 헤더 grip이 click을 받아 4px 넘는 끌기가 헤더 끌기가 되어 `!was_dragging` 실패 |
| 실제 App `실제_app_나란히_연_두_프로젝트_사이_분할선은_hover와_옆_탐색기_위_누름영역과_끄는_동안_col_resize_커서를_낸다` | 끌기 시작점을 가운데에서 오른쪽 프로젝트 탐색기 위 3px로 | 탐색기 내용이 누름을 가져가면 분할선이 움직이지 않아 단언 실패 |
| 실제 App `실제_app_markdown_편집기와_미리보기_사이_분할선은_hover와_양옆_누름영역과_끄는_동안_col_resize_커서와_ring_색을_낸다` | 끌기 시작점을 가운데에서 편집기 위 3px로 | 편집기(click+drag)가 위라 글자 선택이 되고 분할선이 움직이지 않아 단언 실패 |

결과: UI `--test workbench -- 슬롯_ pane_분할선 problems_분리선` → `test result: ok. 18 passed; 0 failed; … 79 filtered out`. 앱 lib `-- shell_dividers 그래프_분리선은_원본 editor_markdown --test-threads=2` → `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 1365 filtered out; finished in 0.70s`(이전 차수와 같은 29개).

### 12.3 비차단 항목

| 리뷰 항목 | 판단 | 반영 |
| --- | --- | --- |
| 접힌 탐색기 분리선이 slot 분할선에 가려짐(회귀 가능성) | 맞음. 오른쪽 slot의 접힌 탐색기 분리선 누름 영역(`shell.rs` `explorer_resize`의 8px)이 slot 분할선 누름 영역과 7px 겹치고, 지금은 slot 분할선이 위에 있음. 원본은 두 가로 그룹을 함께 끌고 커서는 `col-resize`(`react-resizable-panels.js` 413: 가로만 겹치면 `col-resize`, `grab`은 가로·세로가 겹칠 때, `we` 612-627이 겹친 모든 그룹을 누름 대상으로 모음) | 원본은 그 자리를 어느 방향으로 끌든 slot 분할선이 움직이고 탐색기는 오른쪽으로 끌 때만 펼쳐집니다. slot 분할선 우선(지금)은 왼쪽 끌기 전체와 오른쪽 끌기의 slot 쪽이 원본과 같고, 탐색기 우선(이 묶음 전)은 오른쪽 끌기의 탐색기 쪽만 같아 지금 쪽이 원본에 더 가깝습니다. user-9가 바로 이 사이의 크기 조절을 요청한 점도 같은 방향입니다. 다만 shell-57에서 되던 "오른쪽 slot의 접힌 분리선 끌어 펼치기"가 사실상 막혔으므로 7절·8절·9절에 적고 반환 needsUserDecision에 올렸습니다(추천: 지금대로 slot 분할선 우선). 기능표 shell-57 행 끝에도 이 차이를 한 줄 적었습니다(상태는 그대로, 사용자 확인 대기). 코드는 바꾸지 않았습니다 |
| 헤더 안쪽 누름 검사 없음 | 맞음 | 12.2 |
| 비공개 항목의 `///` doc 주석 | 맞음(lane 규칙은 공개 API만 허용) | 지웠습니다: 앱 `editor-markdown.rs` `raise_divider`(`pub(crate)`), UI `tests/workbench.rs` `divider_line_colors`·`divider_findings`, 앱 `application-shell-dividers-tests.rs` `hold_at`·`two_projects_side_by_side`. `split.rs`의 `divider_cursor`·`DividerPointer`·`divider_pointer`·`raise`는 `pub mod split`의 `pub` 항목이라 공개 API로 두었습니다. slot-drag 묶음 몫은 그 QA 10절 |
| d13 겹침 위젯 손잡이 차이 | 맞음 | 12.1, 9절. 메인이 fix-desktop-12의 수용 여부를 병합 전에 확인 |
| 동작 변경 두 가지(초점 전용 손잡이와 포인터 대상 분리, 8px 우선) | 사실 확인: 이 묶음 전 `split_regions`도 끌기 때 `request_focus`가 없어 끌기로 초점이 가지 않았습니다(`git grep` HEAD `shell.rs` 3947-4007). 바뀐 것은 초점을 가진 분할선을 끌지 않고 클릭하면 초점이 풀리는 것 하나입니다 | 코드는 바꾸지 않고 8절 실기 항목 두 줄을 더했습니다. 원본처럼 누를 때 초점을 주는 것은 이 묶음 범위 밖이라 하지 않았습니다(7절) |
| 병합 충돌 위험 | 확인. 이번 수정의 hunk는 이미 이 lane이 건드린 자리(검사 도우미·검사 본문)와 앱 `domains/preview.rs` 한 줄(slot-drag 10절)뿐 | 없음(메인 병합 때 기능표·영역 문서 행 단위 병합) |
| GUI 실기 항목 | 맞음 | 8절에 그대로 두고 세 줄 추가 |

### 12.4 게이트(이번 수정 뒤)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14`입니다.

| 명령 | 결과 |
| --- | --- |
| UI 전체 `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 바이너리별 합 1087 passed, 0 failed(이전 차수 1087과 같음, 이번에는 새 검사 없이 기존 검사 단언을 늘림) |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 종료 0 |
| 앱 lib `-- project_rail shell_layout ipc_sync shell_dividers --test-threads=2` | `test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 1368 filtered out; finished in 3.31s`(slot-drag 10절의 새 실제 App 검사 1개 포함) |
| 앱 lib `-- shell_dividers 그래프_분리선은_원본 editor_markdown --test-threads=2`(App 검사 끌기 시작점 변경 뒤) | `29 passed; 0 failed; … 1365 filtered out; finished in 0.70s` |
| UI·앱 `cargo fmt -- --check` | 둘 다 종료 0(UI는 `cargo fmt` 한 번 뒤) |

시간 초과로 실패한 검사는 없었습니다. 실행하지 않은 것: UI `snippet_`(node_modules 없음), 필터 없는 앱 전체(메인 병합 게이트), 휴지통 검사(규칙상 제외), `string_audit`(새 사용자 문구 없음).
