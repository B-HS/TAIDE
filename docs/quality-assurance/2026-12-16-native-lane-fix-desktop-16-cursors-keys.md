# 2026-12-16 native lane fix-desktop-16 3/3: cursors-keys

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16`(브랜치 `lane/fix-desktop-16`, 기준 `ca8c5f62`). menus·slot-drag 묶음의 미커밋 변경 위에서 이어 했습니다.
- 대상: c16-overlay-resize-cursor, c16-sash-limit-cursor, k16-completion-shortcut-modifiers, k16-aux-window-shortcuts
- 출발점: `2026-12-15-native-lane-fix-desktop-14-dividers.md` 3절 표, `2026-12-15-native-lane-fix-desktop-12-cursor.md` 5절, `2026-12-15-native-lane-fix-desktop-15-audit.md` 8절
- GUI 는 실행하지 않았습니다.

`APP` = `native/taide-native-app`, `UI` = `native/taide-native-ui`, Monaco = `/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs`(읽기 전용).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| c16-overlay-resize-cursor | fixed | `UI/src/editor-completion.rs`(`resize_edges`), `UI/src/editor-documentation.rs`(`resize_hover`) | UI 하네스 `completion_목록과_상세창의_크기조절_가장자리는_monaco_sash처럼_mac에서_col_row_resize_그밖에서_ew_ns_resize이고_모서리는_대각선이며_모서리를_끄는_동안_all_scroll이다`(`tests/editor-completion.rs`), `호버의_크기조절_가장자리는_monaco_sash처럼_mac에서_col_row_resize_그밖에서_ew_ns_resize를_hover와_끄는_동안_낸다`(`tests/editor-documentation.rs`) |
| c16-sash-limit-cursor | fixed(원본에서 한쪽 커서를 내는 손잡이는 참조 peek 분할선 하나뿐, 나머지 손잡이는 원본도 내지 않음) | `UI/src/editor-locations.rs`(`location-sash`) | UI 하네스 `참조_peek_분할선은_원본_splitview_sash처럼_최소에서_e_resize_최대에서_w_resize를_끄는_동안과_놓은_뒤_hover에서_내고_그_사이에서는_양방향이다`(`tests/editor-locations.rs`) |
| k16-completion-shortcut-modifiers | fixed | `UI/src/editor-completion.rs`(`shortcut` 의 `primary`) | UI lib `keymap::audit_tests::편집기_위젯의_고정_단축키는_monaco_기본_키와_수식_키가_정확히_같을_때만_그_명령을_실행한다`, 실제 App `shortcut_audit_tests::실제_app은_자동완성_기본_키_cmd_i에_ctrl이_더해진_키로는_제안을_열지_않는다` |
| k16-aux-window-shortcuts | fixed(검사 추가, 제품 결함 없음) | 검사만: `APP/src/application-shortcut-audit-tests.rs`(보조 창 편집기 포커스 열), `APP/src/application-auxiliary-window-tests.rs`(`Viewports.focus` 를 `pub(super)` 로 한 줄) | 실제 App `shortcut_audit_tests::실제_app의_모든_앱_단축키는_보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다`(43행) |

## 2. 원본 근거

### 2.1 Monaco sash 커서 (c16 두 항목)

| 규칙 | 근거 |
| --- | --- |
| mac 에서 sash 에 `mac` 클래스 | `base/browser/ui/sash/sash.js` 232-233 |
| 세로 sash: mac `col-resize`, 그 밖 `ew-resize`. 가로 sash: mac `row-resize`, 그 밖 `ns-resize` | `sash.css` 21-23·33-35·50-62 |
| 한계 상태: 세로 최소 `e-resize`, 최대 `w-resize`, 가로 최소 `s-resize`, 최대 `n-resize`(mac 규칙과 특정도가 같고 뒤에 있어 이김) | `sash.css` 25-31·37-43 |
| 끄는 동안 문서 전체에 같은 값 `* { cursor: … !important }`, 한계 상태가 바뀌면 다시 계산 | `sash.js` 318-350 |
| 모서리 손잡이: 수직 sash 가 켜져 있을 때만 수평 sash 안에 생김. hover 커서 북쪽 시작·남쪽 끝 `nwse-resize`, 북쪽 끝·남쪽 시작 `nesw-resize` | `sash.js` 157-205, `sash.css` 64-86 |
| 모서리를 끄는 동안: 수평 sash 가 직교 sash 를 먼저 시작시킨 뒤(`isMultisashResize`) 자기 sash 요소 안에 `all-scroll` 규칙을 붙입니다. 두 `<style>` 은 각 sash 요소 안에 붙고(`domStylesheets.js` 36-41 `createStyleSheet(container)`), `ResizableHTMLElement` 는 동·서·북·남 순서로 sash 를 붙이므로(`resizable.js` 21-24) 문서 순서상 뒤인 수평 sash 의 `all-scroll` 이 이깁니다 | `sash.js` 284-296·320-322 |
| 한계 상태를 주는 곳은 `SplitView.updateSashEnablement` 하나 | `base/browser/ui/splitview/splitview.js` 730-773 |
| 완성 목록·세부·hover 문서는 `ResizableHTMLElement` 이고 상태를 켬/끔으로만 둠 | `resizable.js` 99-104, `suggestWidget.js` 718-759, `suggestWidgetDetails.js` 230·396-404, `hover/browser/resizableContentWidget.js` 24·80-83 |
| 참조 peek 미리보기·목록 사이는 `SplitView`(미리보기 최소 200px, 목록 최소 100px) | `gotoSymbol/browser/peek/referencesWidget.js` 284·334-353 |
| 참조 peek 높이 sash·찾기 위젯 sash·diff sash 는 켬/끔뿐 | `zoneWidget/browser/zoneWidget.js` 352-389, `find/browser/findWidget.js`(sash `state` 대입 없음), `diffEditor/components/diffEditorSash.js` 78 |

### 2.2 자동완성 기본 키 (k16-completion-shortcut-modifiers)

- `editor/contrib/suggest/browser/suggestController.js` 659-665: `triggerSuggest` 기본 `CtrlCmd+Space`, 보조 `CtrlCmd+I`, mac 기본 `WinCtrl+Space`, 보조 `Alt+Escape`·`CtrlCmd+I`. Monaco 키 판정은 ctrl·shift·alt·meta 를 모두 비교하므로 ⌃⌘I 는 어떤 기본 키와도 맞지 않습니다.
- 같은 파일 763-817: 목록이 열린 동안의 `selectNextSuggestion` 등 보조 키 `CtrlCmd+↓/↑/PageDown/PageUp`, mac `WinCtrl+N/P`. native 는 같은 `primary` 판정을 씁니다.

### 2.3 보조 창의 앱 단축키 (k16-aux-window-shortcuts)

보조 창은 `AuxiliaryWindowShell`·`CommandPalette`·`KeybindingsRuntimeProvider` 를 띄우고 `AppShell`(zen 의 `use-window-chrome`)은 띄우지 않습니다(`src/app/app.tsx` 25-87).

| 키 | 보조 창의 원본 처리 |
| --- | --- |
| `toggle-sidebar`, `explorer`, `git` | `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 96-100, 그 창의 탐색기 패널만 |
| `close-tab`, `find`, `search`, `search-replace`, `split`, 탭 순환 4개, `save`, `toggle-terminal`, `focus-group-*`, `move-tab-to-group-*`, `close-all-tabs` | `src/widgets/editor-area/editor-area.tsx` 290-321(`whenFocused`), 보조 창에는 slot provider 가 없어 늘 초점(`app.tsx` 46-49 주석) |
| `quick-open`, `command-palette`, `workspace-symbol`, `new-terminal`, `reopen-closed-tab` | `src/widgets/command-palette/command-palette.tsx` 235-241(보조 창에도 mount), 새 터미널은 그 창의 초점 pane(`src/entities/layout/layout.query.ts` 144-164 `currentWindowFocusedPane`) |
| `open-keybindings-editor`, `font-size-up/down` | `src/app/providers/keybindings-runtime-provider.tsx` 58-62 |
| `terminal-jump-*` | `src/widgets/terminal-pane/terminal-pane.tsx` 179-182(터미널 초점일 때만) |
| `toggle-zen-mode` | 보조 창에는 처리기 없음(무동작). 편집기 초점이면 그 전에 Monaco ⌘K chord 로 감 |

편집기 초점에서의 판정은 메인 창 편집기 열과 같고(audit QA 3.1.2), 결과가 그 창(보조 창)의 탐색기·pane 트리·팔레트에 나타나야 합니다. native 경로는 `APP/shell_keymap.rs` 98-101·204-307 의 `WindowScope::Auxiliary` 분기입니다.

## 3. 구현

### 3.1 c16-overlay-resize-cursor

- `editor-completion.rs` `resize_edges`(목록과 세부가 함께 씀): 옆 가장자리 mac `ResizeColumn`·그 밖 `ResizeHorizontal`, 위·아래 가장자리 mac `ResizeRow`·그 밖 `ResizeVertical`. 모서리 hover 는 기존 `ResizeNwSe`/`ResizeNeSw`(원본 규칙과 이미 같음, 2.1 표), 모서리를 끄는 동안은 `AllScroll`.
- `editor-documentation.rs` `resize_hover`: 같은 OS 분기. OS 분기는 fix-desktop-12 가 참조 peek·찾기 위젯 sash 에 쓴 `ui.ctx().os().is_mac()` 를 그대로 씁니다.
- 한계 커서: 이 두 위젯은 원본도 켬/끔 상태뿐이라(2.1 표) 최소·최대에 닿아도 양방향 커서입니다. native 도 그대로 둡니다.

### 3.2 c16-sash-limit-cursor

- `editor-locations.rs` 참조 peek 분할선: 끌기 값으로 `ratio` 를 clamp 한 뒤 커서를 정합니다. `ratio <= MINIMUM_RATIO` 면 `ResizeEast`, `>= MAXIMUM_RATIO` 면 `ResizeWest`, 그 사이는 기존 OS 분기. 이미 계산하던 clamp 결과만 쓰므로 새 상태는 없습니다. hover 에도 같은 값이라 놓은 뒤 한계에 멈춘 분할선 위에서도 한쪽 커서입니다(원본 CSS 와 같음).
- 높이 sash, 찾기 위젯 sash, 완성 목록·hover 문서, diff sash: 원본이 한계 상태를 주지 않아 바꾸지 않았습니다(판정 근거 2.1 표).

### 3.3 k16-completion-shortcut-modifiers

- `editor-completion.rs` `shortcut`: `primary`(⌘ 판정)에 `!(mac && modifiers.ctrl)` 을 더했습니다. 비 mac 은 egui 가 Ctrl 을 `command` 로도 주므로 Ctrl 을 빼면 안 되고, Windows 키는 egui 수식 키에 없습니다. 같은 `primary` 를 쓰는 목록 열림 중 ⌘↓/⌘↑/⌘PageDown/⌘PageUp 도 함께 정확해졌습니다.
- `editor-widget-keymap-defaults.json` 19행 전수: 각 행의 키에 그 행에 없는 수식 키(alt, shift, ctrl, mod)를 하나 이상 더한 모든 조합을 목록 닫힘·열림 두 상태로 넣어, 같은 명령의 다른 기본 키와 같아지는 조합이 아니면 그 명령이 실행되지 않음을 단언합니다(282칸). F8 계열 문제 이동(`editor_problems::shortcut`)과 ⌃Space·⌥Esc 는 이미 정확했고 ⌘I + ctrl 하나만 결함이었습니다.

### 3.4 k16-aux-window-shortcuts

- 기존 전수 검사의 `Focus` 에 `AuxiliaryEditor` 열을 더했습니다. 행마다 실제 `NativeApplication` 을 띄우되 메인 창은 파일 탭 하나, 보조 창(slot 1)에 기존 표와 같은 세 pane 트리(왼쪽 a·b·x, 오른쪽 c, 아래 d, 닫힌 탭 e 는 보조 창 왼쪽 pane 출신)를 둡니다. 보조 창 편집기의 keymap 대상 id 를 찾아 그 viewport 에 초점을 주고, `auxiliary_windows.focused_editor` 가 그 탭이 될 때까지 기다린 뒤 키를 그 viewport 에만 넣습니다.
- 관찰 상태는 그 창 기준입니다: pane 트리·초점 pane 은 보조 창 트리, 사이드바 접힘은 그 창 탐색기 열림, 보기는 그 창 탐색기 mount(`window.explorer`)의 보기, 팔레트·키 바인딩 편집기는 열림과 함께 overlay viewport 가 그 창인지, 설정 탭은 그 창 트리. 모든 행에서 메인 창의 pane 트리·사이드바·보기가 그대로인지도 단언합니다. 기대값은 메인 창 편집기 열과 같습니다(2.3).
- 메인 창 열의 기대값도 팔레트·키 바인딩 편집기가 메인 창(overlay `ROOT`)에 열리는지를 함께 보도록 바뀌었습니다(기존 네 열 재실행 통과, 5절).
- 제품 코드 변경은 없습니다. 첫 실행의 실패 8행은 검사 하네스 결함이었습니다(4절).

## 4. 실패 검사 → 통과 기록

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::audit_tests::편집기_위젯의_고정_단축키는_…` | `2 failures of 282: mac default={"id":"monaco.editor.action.triggerSuggest","key":"I","mods":["mod"],...} widened=["mod", "ctrl"] visible=false: still runs ...`, 같은 조합 `visible=true` | 통과 |
| UI `completion_목록과_상세창의_크기조절_…` | `Mac list side: ResizeHorizontal, expected ResizeColumn`, `Mac list top or bottom: ResizeVertical, expected ResizeRow`, `Mac details side`·`details top or bottom` 같은 실패, `Mac/Windows dragging the list corner by [12.0 12.0]·[72.0 52.0]: ResizeNwSe, expected AllScroll`(8건) | 통과 |
| UI `호버의_크기조절_가장자리는_…` | `Mac right edge: ResizeHorizontal, expected ResizeColumn`, `Mac bottom edge: ResizeVertical, expected ResizeRow`, `Mac dragging the right edge: ResizeHorizontal, expected ResizeColumn` | 통과 |
| UI `참조_peek_분할선은_원본_splitview_sash처럼_…` | `Mac/Windows dragged past the minimum: ResizeColumn/ResizeHorizontal, expected ResizeEast`, `dragged past the maximum: …, expected ResizeWest`. 놓은 뒤 hover 단언은 검사 결함(아래)으로 읽은 위치가 한 프레임 늦었고, 그중 둘째 hover 는 실제로 최대에 멈춘 분할선 위여서 `hover after a release at the minimum: ResizeColumn/ResizeHorizontal` 로 "한계에 멈춘 분할선 hover 도 양방향"인 고치기 전 동작을 보였습니다 | 검사 고친 뒤 통과 |
| 실제 App `실제_app은_자동완성_기본_키_cmd_i에_ctrl이_더해진_키로는_제안을_열지_않는다` | 제품 수정 뒤 작성(lane 규칙상 제품 코드를 되돌리지 않음). 실제 App 경로 도달은 통과로만 입증 | 통과 |
| 실제 App `…보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다` | 첫 실행 `8 of 43 shortcuts failed`: `toggle-zen-mode`(문서에 "z" 입력), `focus-group-left/right/up/down`, `move-tab-to-group-left/right`(무변화), `close-all-tabs`(활성 탭 하나만 닫힘). 모두 ⌘K chord | 하네스 고친 뒤 43행 통과(117.84초) |

검사 결함 기록:

- 참조 peek 검사: `Context::read_response` 는 직전 pass 의 사각형을 줘서, 놓은 프레임 직후 읽은 분할선 위치가 한 프레임 늦었습니다(최대 위치 511.4 대신 447.6, 임시 탐침 출력). 놓은 뒤 빈 프레임을 하나 더 돌리고 읽도록 검사를 고쳤습니다. 제품 결함이 아닙니다.
- 보조 창 열 첫 실행의 ⌘K chord 실패: 임시 탐침(지움)으로 보조 창에서 ⌘K 와 z 를 서로 다른 pass 에 넣으면 "z" 가 입력되고 같은 pass 에 넣으면 입력되지 않음을, UI `keymap.rs` 에 임시로 넣은 출력(지움)으로 ⌘K 뒤 `editor_pending` 이 다음 보조 창 pass 전에 비워짐을 확인했습니다. 원인은 메인 pass 의 `terminal_surface.rs` `release_focus`(2328-2376)가 `raw.viewports` 에 없는 viewport 의 keymap 상태를 버리는데, 검사 하네스의 메인 pass `RawInput` 이 `viewports` 를 비워 두었기 때문입니다. 실제 eframe 은 메인·보조 창 입력 모두에 열린 viewport 전체를 넣습니다(`native/vendor/eframe/src/native/wgpu_integration.rs` 700-703·1190-1193). 그래서 새 열의 메인 pass 는 `ROOT` 와 보조 창 viewport 를 넣습니다. 제품 결함이 아닙니다.

## 5. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1158 통과(slot-drag QA 와 같음) | 38 바이너리 1162 통과, 실패 0(lib 576, editor-completion 41, editor-documentation 16, editor-locations 17. +4 는 새 검사) |
| 앱 lib 이 묶음 필터 | `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- editor keymap commands shortcut_audit auxiliary --test-threads=2 --skip <휴지통 3건>` | 582 통과, 843 제외, 151.20초 | 584 중 583 통과, 843 제외, 270.24초(+2 는 새 실제 App 검사 둘). 1건 시간 초과(아래), 단독 재실행 통과 |

## 6. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16` 를 붙였습니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1162 통과, 실패 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과(vendored egui 기존 deprecated 경고 1건뿐). `--all-targets --features native-host,inspection` 컴파일이라 UI check 를 겸함 |
| 앱 `cargo check --quiet --all-targets` | 0 | vendored eframe·wry 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | vendored eframe·wry 기존 경고뿐 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과 |
| 앱 `cargo test --quiet --lib -- editor keymap commands shortcut_audit auxiliary --test-threads=2 --skip <휴지통 3건>` | 101 | 584 중 583 통과(새 보조 창 열·⌃⌘I 검사와 기존 메인 창 네 열 포함), 843 제외, 270.24초. 실패 1건 `auxiliary_window_tests::실제_app_보조_창_theme_preview는_…` 이 `phase=window preview`(10초 deadline) 시간 초과. 이 묶음은 그 검사와 경로를 바꾸지 않았고(보조 창 검사 파일은 `Viewports.focus` 공개 범위 한 줄), 고치기 전 기준 실행에서는 통과했으며, 다른 lane 빌드로 전체 시간이 기준(151초)의 1.8배였음 |
| 앱 `cargo test --quiet --lib -- auxiliary_window_tests::실제_app_보조_창_theme_preview는_그_창에만_그려지고_메인_preview_중에도_자기_preview나_확정_테마를_쓴다 --test-threads=2`(단독 재실행) | 0 | 1 통과, 4.81초. 부하로 인한 흔들림으로 판정 |
| 앱 `cargo test --quiet --lib -- shortcut_audit_tests::실제_app의_모든_앱_단축키는_보조_창 --test-threads=2` | 0 | 1 통과(43행), 117.84초 |
| UI·앱 `cargo fmt -- --check` | 0, 0 | `cargo fmt` 한 번 뒤 통과, 바뀐 파일은 이 묶음 파일뿐(`git status` 확인) |

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제), `string_audit` 단독(새 사용자 문구 없음, `commands` 필터에 포함), 필터 없는 앱 전체, 휴지통 검사, `tests/terminal-host.rs`(터미널 코드 무변경).

## 7. 원본과 다르게 둔 점

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| hover 문서 모서리 손잡이 | 북쪽 또는 남쪽 sash 와 동쪽 sash 가 함께 켜져 모서리(NE 또는 SE)로 두 축을 함께 조절(`resizableContentWidget.js` 80-83, `sash.js` 186-205) | 모서리 손잡이 없음(오른쪽·위아래 가장자리만) | 새 상호작용 추가라 이 커서 묶음 밖. 후보로 남김. 갱신(2026-12-22): 닫음(`2026-12-22-native-lane-fix-desktop-20-overlays.md`) |
| 참조 peek 분할선 한계 위치 | 미리보기 최소 200px, 목록 최소 100px, 둘 다 못 움직이면(폭 300px 이하) 손잡이 끔 | 비율 0.2·0.8 clamp | 한쪽 커서는 native 자기 한계에 맞춰 냅니다. 한계 위치 차이는 크기 규칙이라 이 묶음 밖. 후보. 갱신(2026-12-22): 닫음(같은 문서). 200px·100px 최소와 꺼짐을 원본대로 넣음 |
| 참조 peek 높이 조절 상한 | 5줄 초과 35줄 미만에서만 바뀜(`zoneWidget.js` 372-391) | 최소 5줄만, 상한 없음 | 크기 규칙, 이 묶음 밖. 후보. 갱신(2026-12-22): 닫음(같은 문서). 6~34줄, 한 줄 단위 |

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 편집기에서 ⌃Space 로 제안 목록을 열고 목록의 오른쪽·아래 가장자리 위에 마우스 | mac 에서 좌우·상하 크기 조절 커서(`col-resize`·`row-resize` 모양, 화살표 사이 막대). 이전의 양방향 화살표(`ew/ns-resize`)가 아님 | 2.1 표 1·2행 |
| 같은 목록의 오른쪽 아래 모서리 위, 이어서 모서리를 눌러 끌기 | hover 는 대각선(↖↘) 커서, 끄는 동안 네 방향 이동 커서(`all-scroll`), 놓은 뒤 모서리 위로 돌아오면 다시 대각선 | 2.1 표 5·6행 |
| 제안 목록에서 항목의 세부 창을 연 뒤 그 가장자리 | 목록과 같은 커서 | 3.1 |
| 심볼 위에 마우스를 두어 hover 문서를 띄우고 오른쪽·아래(또는 위) 가장자리 | mac `col-resize`·`row-resize` | 3.1 |
| ⇧F12 로 참조 peek 을 열고 미리보기·목록 사이 분할선을 왼쪽 끝까지 끌어 계속 누른 채, 이어 오른쪽 끝까지 | 왼쪽 한계에서 오른쪽만 가리키는 커서(`e-resize`), 오른쪽 한계에서 왼쪽만 가리키는 커서(`w-resize`), 그 사이 `col-resize`. 한계에서 놓고 마우스를 분할선 위에 두어도 한쪽 커서 | 2.1 표 3·7·9행, 3.2 |
| 참조 peek 아래 높이 조절을 최소까지 끌기 | 끝까지 `row-resize`(원본도 높이 조절에는 한쪽 커서 없음) | 2.1 표 10행 |
| 편집기에서 ⌃⌘I | 제안 목록이 열리지 않음(⌘I 는 AI 인라인 편집, ⌃Space 는 제안) | 2.2 |
| 제안 목록이 열린 채 ⌃⌘↓ | 선택이 움직이지 않음(⌘↓ 는 움직임) | 2.2, 3.3 |
| 탭을 새 창으로 옮겨 보조 창을 연 뒤 그 창 편집기에서 ⌘K ⌘W, ⌘K ⌘←, ⌘\, ⌘B, ⌘⇧F, ⌘P | 모두 그 보조 창에만 적용(그 창 pane 탭 모두 닫기·왼쪽 그룹 초점·분할·탐색기 접기·검색 보기·팔레트가 그 창에 열림). 메인 창은 그대로 | 2.3 표 |
| 같은 보조 창 편집기에서 ⌘K Z | 아무 일 없음, "z" 도 입력되지 않음 | 2.3 표 마지막 행 |

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 보조 창에서 편집기 밖(탐색기 등)에 초점이 있을 때의 43행 | 보조 창 viewport 의 위젯 초점을 비운 채 순회 | 하네스가 보조 viewport 의 초점을 비우는 방법이 없음(`Viewports.focus` 는 요청만 함). 이 조건에서만 갈리는 zen 무시 분기는 기존 단위 검사 `shell_keymap` 605행(`auxiliary("toggle-zen-mode").is_none()`)이 단언 | 편집기 밖 초점의 ⌘K 앱 chord(⌘K ⌘S 키 바인딩 편집기가 그 창에 열림 등)는 행 단위로 확인되지 않음 | 보조 창 단축키 보고가 들어올 때 |
| 기존 보조 창 검사 하네스의 `main_unfocused_step` | 메인 pass `RawInput.viewports` 가 비어 있어 메인 pass 가 보조 창 keymap 상태와 터미널 view 를 버림(4절) | fix-desktop-11·다른 검사가 함께 쓰는 도우미라 이 묶음은 새 열에서만 eframe 처럼 viewport 를 채움 | 그 도우미를 쓰는 기존 검사가 보조 창 chord 나 보조 창 터미널을 단언하면 실제 앱과 다르게 실패할 수 있음 | 그 도우미를 쓰는 검사를 고칠 때 |
| Windows·Linux 의 새 커서·키 단언 | egui OS 를 바꿔 실제 App 순회 | UI 하네스는 Windows 분기를 단언(완성·hover·peek), 실제 App 은 macOS 만 | 낮음 | 비 mac 배포 검증 때 |
| 실제 App 의 새 커서 단언 | 실제 App 에서 완성·hover·peek 손잡이 위 커서 | 앱은 같은 UI 함수를 그대로 부름(`NativeEditor::show_request` 경로), LSP 응답이 필요한 화면이 많음 | 낮음 | 그 위젯을 다시 바꿀 때 |
| 보조 창 theme preview 검사의 부하 흔들림 | 다른 lane 빌드로 CPU 가 바쁠 때 앱 lib 필터 실행 | 이 묶음과 무관한 기존 검사, 단독 재실행 통과(6절) | 병합 게이트에서 같은 시간 초과가 다시 날 수 있음 | 병합 게이트에서 다시 실패하면 그 검사의 기다림 조건을 볼 때 |

## 10. 바꾼 파일과 사유

| 파일 | 사유 |
| --- | --- |
| `UI/src/editor-completion.rs` | `resize_edges` 커서(c16), `shortcut` 의 `primary`(k16) |
| `UI/src/editor-documentation.rs` | `resize_hover` 커서 |
| `UI/src/editor-locations.rs` | 참조 peek 분할선 한계 커서 |
| `UI/src/keymap-audit-tests.rs` | 새 검사, `editor_widget_command` 에 목록 열림 인자 |
| `UI/tests/editor-completion.rs`, `editor-documentation.rs`, `editor-locations.rs` | 새 하네스 검사 |
| `APP/src/application-shortcut-audit-tests.rs` | 보조 창 편집기 포커스 열, ⌃⌘I 실제 App 검사, 팔레트·키 바인딩 편집기 overlay 창 단언 |
| `APP/src/application-auxiliary-window-tests.rs` | `Viewports.focus` 를 `pub(super)` 로(한 줄). 보조 창 편집기에 초점을 주는 기존 하네스 통로를 새 열이 쓰기 위함 |

임시 탐침(검사 함수 하나와 UI `keymap.rs` 의 출력 한 줄)은 지웠습니다. `toast.rs`, 버튼 정렬, 안내 화면, 스크롤 막대, AI 경로 파일, fix-desktop-11 소관 검사 파일은 건드리지 않았습니다.

## 11. 리뷰 반영(2026-12-16)

이 묶음에 걸린 차단·과대 판정은 없었습니다. 비차단 항목:

- 리뷰가 Monaco 원본(`SashState.AtMinimum`/`AtMaximum` 은 `splitview.js`·`sash.js` 에만, `new SplitView` 는 `referencesWidget.js`·`tableWidget.js` 에만)을 직접 확인해 한쪽 커서를 참조 peek 분할선에만 둔 판단(1절 c16-sash-limit-cursor)이 원본과 맞다고 적었습니다. 바꾼 것 없음.
- 새 실제 App 검사 `…보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다` 는 단독 약 118초이고, 같은 필터의 기존 보조 창 theme preview 검사는 부하에서 10초 deadline 으로 한 번 실패했다가 단독 재실행에서 통과했습니다(6절). 이번 리뷰 반영은 이 두 검사의 경로를 바꾸지 않아 다시 돌리지 않았습니다. 병합 게이트에서 두 검사를 다시 확인해야 합니다(9절 마지막 행과 같은 메인 확인 항목).
- 이 묶음의 UI 통과 수(1162)는 리뷰 반영 작업 시작 때 다시 실행해 38 바이너리 1162 통과로 같음을 확인했습니다(menus QA 12절).
