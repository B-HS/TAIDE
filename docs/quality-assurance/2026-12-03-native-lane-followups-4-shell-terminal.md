# followups-4 lane 묶음 shell-terminal (2026-12-03)

> 근거: lane 지시 followups-4 1/2(메인 채택 결정 1~3), `docs/handoff/native-completion/10-remaining-shell.md`, `13-remaining-terminal-agent.md`, 재감사 QA `2026-12-03-native-lane-audit-shell-shell-b.md` 6.1·6.2·6.4, `2026-12-03-native-lane-audit-terminal-terminal-tests.md` 7절.
> worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-4`(브랜치 `lane/followups-4`), cargo target `TAIDE-lanes/targets/followups-4`. `application.rs`는 건드리지 않았고 `domains/*.rs`도 바꾸지 않았습니다(새 실제 App 검사는 이미 `domains/shell.rs`가 선언한 `application-shell-layout-tests.rs`에 추가).

## 1. 결과 표

| ID | 이전 | 결과 | 요지 |
| --- | --- | --- | --- |
| shell-57 | partial | complete | 탐색기 분리선을 최소 폭 절반 아래로 끌면 접히고 놓을 때 `SetSidebarCollapsed`로 기록, 접힌 분리선을 절반 넘게 끌면 최소 폭으로 펼쳐 기록. 6절 수정: 분리선 키보드 조작(초점, ←/→ 5%, Home 접기, End 최대, Enter 접기·펼치기, ↑/↓·F6 소비)·더블클릭 기본 폭 복귀·accesskit controls를 더함 |
| shell-74 | complete(배치 차이 남음) | complete | 탭 좌우 12px, 항목 간격 6px, 닫기 버튼 오른쪽 끝(ml-auto), 탭 오른쪽 1px 경계선, 탭 사이 간격 0. 6절 수정: 활성 표시선 2px(`h-0.5`) |
| (관찰 3번) 미리보기 탭 제목 더블클릭 | native 전용 `KeepTab` | 제거 | 원본 `tab-item.tsx`에 더블클릭 처리가 없음. 열어두기는 탭 메뉴 `tab.keepOpen`만 |
| terminal-agent-3 | complete | complete(비고만 갱신) | 굵은·기울임 글꼴 사실을 새 행 79로 옮김 |
| terminal-agent-79(새 행) | 없음 | partial(6절 수정에서 complete → partial) | 터미널 bold·italic 셀을 첫 face의 굵은·기울임 face로 그림(기울임 face가 없으면 기울임만 합성). 남은 것: 굵은 face 없는 글꼴의 굵기 합성, fallback 글자별 기울임 합성, 글꼴 로더 → `set_fonts` → 터미널 그리기 연쇄 자동 검사 |

## 2. 원본 동작 근거

### 2.1 shell-57 탐색기 접기

- `src/widgets/app-shell/project-shell.tsx` 142-149: `Panel defaultSize='240px' minSize='180px' maxSize='40%' collapsible collapsedSize={0}`, 154: `!zen`이면 `PaneSeparator`(접혀도 남음, 두께 `settings.resizerThickness`, `bg-app-border hover:bg-ring`, `src/features/split/pane-separator.tsx`. `--ring`은 `global.css` 155의 `app.focusBorder`).
- 84-90 `handleShellLayoutChanged`: `isUserInteraction`일 때만, 접힘 여부가 기록값(`sidebarCollapsed`)과 다를 때만 `layout_set_shell_view({ sidebarCollapsed })`.
- 126-134: 기록값(또는 Zen)이 바뀌면 패널을 그 값으로 맞춤(⌘B 등 밖에서 바뀐 경우).
- 접힘 규칙(node_modules `react-resizable-panels` 4.12.2 `dist/react-resizable-panels.js`):
  - 642-664 `Z`(크기 검증): 크기가 `minSize`보다 작고 `collapsible`이면 `(collapsedSize + minSize) / 2`보다 작을 때 `collapsedSize`(0), 아니면 `minSize`. 그 뒤 `maxSize`로 자름.
  - 726-741(포인터 끌기): 커지는 쪽 패널이 접혀 있으면 끌기 거리가 `(minSize - collapsedSize) / 2` 이하일 때 0(그대로 접힘), 넘으면 `minSize`로 펼침. 끌기는 시작 layout + 누적 거리로 계산하므로 한 번 끌기 안에서 접혔다 다시 펼쳐질 수 있습니다.
  - 1753-1754: `onLayoutChanged`는 끌기가 끝난 뒤(`state !== "active"`)에만 불리므로 기록은 놓을 때 한 번입니다.
  - 1749: 접히기 직전 크기를 기억해 `expand()`가 그 크기로 되돌림.

### 2.2 shell-74 탭 배치

- `src/features/tab/tab-item.tsx` 51: `h-9 max-w-52 min-w-24 gap-1.5 border-r px-3`(Tailwind preflight `box-sizing: border-box`라 96/208px에 여백·경계 포함), 70-90 IconButton `ml-auto size-4`.
- `src/widgets/editor-area/pane-tab-bar.tsx` 266-273: 고정·일반 탭 묶음이 간격 없이 `flex` 안에 붙음.

### 2.3 미리보기 탭 열어두기 입력(관찰 3번)

- `tab-item.tsx` 전체에 `onDoubleClick`이 없습니다(`onClick`·`onAuxClick`만). `sortable-tab.tsx`에도 없습니다. `rg "onDoubleClick" src`의 결과는 파일 트리 행·컨테이너와 탭바 빈 공간(`pane-tab-bar.tsx` 275, 새 무제 파일)뿐입니다.
- 미리보기 → 일반 전환은 탭 메뉴 `tab.keepOpen`(`tab-context-menu.tsx` 113, `pane-tab-bar.tsx` 225 `setTabPreview(false)`)뿐입니다. 그래서 native의 제목 더블클릭 `KeepTab`을 제거했습니다.

### 2.4 터미널 굵은·기울임 글꼴(terminal-agent-79)

- `src/features/terminal/terminal-view.tsx` 263-285: `new Terminal`에 `fontWeight`·`fontWeightBold`를 주지 않으므로 xterm 기본값 `normal`·`bold`(node_modules `@xterm/xterm/lib/xterm.mjs` 49행 기본 옵션).
- WebGL 렌더러(`@xterm/addon-webgl/lib/addon-webgl.mjs` 43행): 글자 atlas canvas 글꼴이 `${italic ? "italic" : ""} ${bold ? fontWeightBold : fontWeight} ${fontSize}px ${fontFamily}`. 브라우저는 그 family의 굵은·기울임 face를 고르고, 없으면 굵기·기울임을 합성합니다.
- 행 등록: 메인 채택 결정 2(원본 xterm의 굵은·기울임 렌더는 눈에 보이는 기본 기능)대로 terminal-agent 표 끝에 79로 등록했고 상단 합계 표는 건드리지 않았습니다.

## 3. 구현

### 3.1 shell-57 (`native/taide-native-ui/src/shell.rs`)

- `project_shell`: egui `Panel`의 내장 resize 대신 `explorer_regions`가 폭·접힘 상태(`ExplorerSplit`, egui temp data, id `("explorer-separator", slot)`)로 탐색기·분리선·편집기 rect를 나누고, 탐색기는 `Panel::left(..).exact_size(폭).resizable(false).show_separator_line(false)`로 그립니다. 분리선 상호작용·그리기 `explorer_resize`는 편집기 영역 뒤에 등록해(egui `Panel`과 같은 순서) 겹치는 편집기 위젯보다 위에서 받고, 위치 계산은 그 frame의 `read_response`로 해 끌기 지연이 없습니다.
- 끌기: 시작 시 크기(접힘이면 0)와 누른 x를 기억하고 `dragged_explorer_size`(원본 `Z`와 726-741 규칙)로 크기를 냅니다. 0이면 접힘. 놓을 때(`drag_stopped`) 접힘 여부가 snapshot 기록값과 다르면 `ShellMutation::SetSidebarCollapsed { project, collapsed }`를 한 번 냅니다(기존 dispatch → `layout_set_shell_view`).
- 기록값이 바뀌면(⌘B, 다른 경로, 자기 기록의 반영) 그 값으로 맞춥니다. 펼칠 때는 마지막 펼친 폭을 씁니다.
- 분리선: 두께 `snapshot.resizer_thickness`, 색 `app.border`, hover·끌기 `app.focusBorder`, hit 폭 8px(`RESIZE_HIT_SIZE`, 원본 `RESIZE_HIT_TARGET_SIZE.fine`), 커서 `ResizeColumn`(`cursor-col-resize`). 접힌 동안에도 slot 왼쪽에 남습니다(Zen이면 그리지 않음, 원본 154).
- 배치: 탐색기 W px, 분리선 T px, 편집기 나머지(원본 flex와 같음). 이전 native는 egui 1px 선을 탐색기 W 안에 그려 편집기가 W에서 시작했습니다.

### 3.2 shell-74 (`shell.rs` `tab_face`·`tab_drag_feedback`)

- 탭 Frame `inner_margin` 왼쪽 12, 오른쪽 12+1(`TAB_PADDING_X`, `TAB_BORDER_RIGHT`), 내용 최소·최대 폭은 96/208에서 25를 뺀 값(`TAB_HORIZONTAL_INSET`), 항목 간격 6(`TAB_ICON_GAP`), 제목 뒤 닫기 버튼은 최소 폭에 못 미치면 오른쪽 끝까지 밀어 둡니다. 탭 오른쪽 끝에 `tabBar.tabBorder` 1px 선, 활성 표시선은 탭 왼쪽 끝~경계선 앞까지(`inset-x-0`). 탭바 `horizontal`의 항목 간격 0.
- 끌기 overlay도 같은 배치(아이콘 12px 안쪽, 닫기 오른쪽 끝, 경계선)로 그립니다.
- 제목 더블클릭 `KeepTab` 분기를 지웠습니다(`ShellMutation::KeepTab`은 탭 메뉴 `tab.keepOpen`에서 계속 씀).

### 3.3 terminal-agent-79 (`native/taide-native-app/src/terminal_fonts.rs`, `terminal_surface.rs`)

- `prepare_requested`: 보통 묶음(`taide-terminal/N`)을 만든 뒤 `STYLES`(굵은, 기울임, 굵은기울임)마다 `styled_chain`이 각 face의 같은 family에서 그 스타일 face를 fontdb로 찾습니다(`styled_data`). 기울임은 찾은 face가 Normal이면 없음, 굵은은 찾은 face 굵기 600 이상이면 그 face, 아니면 `wght` 축이 있는 가변 글꼴이면 700 instance(`editor_fonts::has_weight_axis`·`WEIGHT_AXIS`를 `pub(crate)`로 열어 재사용), 둘 다 아니면 없음. 첫 face에 그 스타일이 없으면 패밀리를 등록하지 않고, 뒤 face는 없으면 보통 face 이름을 씁니다. 바이트 예산은 같은 `remaining`을 씁니다.
- `paint`: 그리는 글꼴 패밀리가 `terminal_fonts::family()`일 때만 등록된 스타일 패밀리를 한 번 확인하고, 셀마다 `cell_font`로 패밀리를 고릅니다(굵은기울임 → 굵은 → 기울임 순 대체). 기울임 face 없이 ITALIC이면 `TextFormat.italics`(egui 기울임 합성)로 그립니다(`paint_cell_text`). 커서 블록 안 글자도 같은 규칙.

## 4. 검증

### 4.1 실패 검사 → 구현 순서

- 새 검사를 먼저 쓰고 구현 후 통과를 확인한 순서가 아니라, 같은 턴에서 구현과 검사를 함께 썼습니다. 대신 구현 전 동작으로는 통과할 수 없는 단언임을 코드로 확인했습니다: 탐색기 검사는 끌기 중 탐색기가 사라지고 `SetSidebarCollapsed`가 나와야 하는데 이전 egui `Panel`은 180px에서 멈추고 그 intent를 내지 않았습니다. 탭 배치 검사는 첫 아이콘 12px·탭 사이 간격 0을 요구하는데 이전은 0px·8px였고, 이는 기존 검사 수정 전 실행에서 `탭_drag는_...` 검사가 실제로 실패(탭 간격 probe가 다음 탭에 떨어져 index 3)한 것으로 확인했습니다. 더블클릭 검사는 이전 코드의 `response.double_clicked() && tab.preview` 분기가 `KeepTab`을 냈습니다. 터미널 검사는 이전 `paint`가 모든 셀을 `appearance.font`로 그렸습니다.

### 4.2 실행한 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `cargo build --quiet --manifest-path native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir …/targets/followups-4` | 성공 |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection …` | 성공(기존 경고만) |
| `cargo test … taide-native-ui … --test workbench -- --test-threads=4` (1차) | 72개 중 71 통과, 1 실패 `탭_drag는_4px을_넘어야_…`(탭 간격 probe, 4.3에서 원본 근거로 수정) |
| 같은 명령(수정·fmt 뒤) | 73 통과 |
| `cargo test --no-fail-fast … taide-native-ui --features native-host,inspection -- --test-threads=4 --skip snippet_ --skip 설치된_monaco` | 모든 대상 통과(lib 386 포함). 1차 실행에서 `snippet-parser`의 `설치된_monaco의_실제_raw문법_…`이 worktree에 node_modules가 없어 실패해(지시 문서의 알려진 환경 실패) 이름으로 제외 |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets …` | 성공(기존 경고만) |
| `cargo test … taide-native-app --lib -- shell_layout_tests terminal_fonts editor_fonts terminal_surface::tests --test-threads=2` | 56 통과(새 3개 포함, `--list`로 확인) |
| `cargo test … taide-native-app --lib -- tab_menu_tests tab_drag_tests auxiliary_window_tests error_boundary_tests shell_dialogs_tests terminal_agent_tests explorer_search_tests search_panel_tests editor_boundary_tests tab_boundary_tests project_rail_tests domains::commands::tests domains::shell:: shell_keymap --test-threads=2 --skip remote_files::…` | 161 통과 |
| `cargo test … taide-native-app --lib -- shell_layout_tests terminal_fonts editor_fonts terminal_surface::tests string_audit --test-threads=2`(fmt 뒤) | 58 통과 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib …` | 성공(remote-web 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 둘 다 차이 없음(내 검사 코드만 fmt 적용) |

실행하지 않은 것: 필터 없는 앱 전체 검사, 앱 `tests/` 통합 검사, UI snippet oracle 검사(메인 병합 게이트), 휴지통 검사 전부.

### 4.3 기존 검사 기대값을 원본 근거로 고친 것(결정 3의 예외)

- `슬롯_탐색기는_기본_240px이고_끌면_180px과_슬롯의_40퍼센트_사이에서_멈춘다`(workbench.rs): 왼쪽 800px 끌기가 180px에서 멈춘다는 단언은 원본과 다릅니다(원본은 90px 미만이면 접힘, 2.1). 같은 최소 폭 단언을 원본에서 180px에 멈추는 끌기(놓는 폭 100px = 최소 절반 + 10)로 바꿨습니다. 최대 40% 단언은 그대로입니다.
- `탭은_제목_앞에_14px_아이콘_칸을_두고_6px_뒤에_제목을_그린다`: 첫 아이콘이 탭바 왼쪽 끝에 붙는다는 단언을 원본 `px-3`대로 12px 안쪽으로 바꿨습니다.
- `탭_drag는_4px을_넘어야_…`: 탭 사이 egui 간격(8px)의 가운데를 겨누던 probe(`TAB_ROW_GAP_PROBE`)는 원본처럼 탭이 붙으면서 다음 탭 안쪽을 가리키게 됐습니다. 단언의 뜻("앞 탭의 뒤쪽 가장자리에 떨구면 그 탭 자리")을 유지해 probe를 앞 탭의 오른쪽 경계선 픽셀(`TAB_TRAILING_EDGE_PROBE` = 아이콘 14 + 간격 6 + 여백 12 + 경계 0.5)로 바꿨고 기대 index(2)는 그대로입니다. 쓰지 않게 된 `EGUI_ITEM_SPACING` 상수는 지웠습니다. 끌기 overlay 배치 단언("유령이 포인터를 따라감", "원래 자리")은 수정 없이 통과합니다(overlay도 같은 원본 배치로 바꿈).
- `editor_fonts는_터미널이_적재한_정적_face를_공유하고_가변_face는_공유하지_않는다`(editor-fonts.rs): 가변 글꼴 하나뿐인 경우 적재 face 수 단언에 터미널 bold instance 1개를 더했고, 그 face가 `wght` 700임을 새로 단언합니다(원본 `fontWeightBold: bold`, 2.4).

### 4.4 새 검사

- UI(workbench.rs): `탐색기_분리선을_최소폭_절반_아래로_끌면_접혀_놓을때_기록을_요청하고_접힌_분리선을_절반_넘게_끌면_최소폭으로_펼친다`(끌기 중 접힘·편집기가 slot 왼쪽+분리선 두께에서 시작, 같은 끌기에서 절반 위로 돌아오면 180px, 놓을 때 `[true]` 한 번, 기록 반영 전 접힘 유지, 접힌 분리선 80px 끌기는 그대로 접힘·기록 없음, 100px 끌기는 180px로 펼침·`[false]`, 밖에서 기록값이 바뀌면 따라가고 마지막 폭 복원), `탭은_원본처럼_좌우_12px_여백과_6px_간격을_두고_닫기_버튼을_오른쪽_끝에_붙이며_탭_사이에는_1px_경계선만_둔다`(짧은 제목 탭 96px·닫기 오른쪽 끝, 긴 제목 탭은 넓어지고 제목과 닫기 사이 6px, 탭마다 오른쪽 경계선 하나, 다음 탭은 경계선 바로 뒤, 첫 탭은 탭바 왼쪽 끝), `미리보기_탭은_제목_더블클릭으로_고정되지_않고_원본처럼_탭_메뉴의_열어두기로만_고정된다`.
- 실제 App(`application-shell-layout-tests.rs`): `실제_app_탐색기_분리선을_끌거나_enter와_더블클릭으로_접고_펼치면_그_slot_프로젝트의_접힘이_저장된다`(6절 수정에서 이름을 바꾸고 Enter·더블클릭 단계를 더함. 두 slot 중 첫 slot 분리선을 240px 왼쪽으로 끌면 `state.layouts[첫 프로젝트].shell_view.sidebar_collapsed`가 true, 둘째 프로젝트는 false 유지, 다시 180px 오른쪽으로 끌면 false). 경로: `NativeApplication` frame → `NativeShell::show` → `project_shell` → `ShellIntent::Mutate` → controller → host `dispatch` → `layout_set_shell_view`.
- app lib: `terminal_fonts::tests::terminal_fonts는_첫_face의_굵은_기울임_굵은기울임_face를_…`(합성 fontdb의 4 face가 각 패밀리 첫 face로 등록되고 그 정의를 `set_fonts`한 context에서 보통 패밀리 글자 mesh가 그려짐, 보통 face만 있으면 세 패밀리 모두 미등록), `terminal_surface::tests::셀_그리기는_xterm처럼_bold와_italic을_…`(모든 스타일 등록/없음/굵은만/기울임만, 터미널 패밀리가 아닌 표면).

## 5. 남은 범위와 원본과 다르게 남은 점

- 보조 창 탐색기(`src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 131)도 원본은 `collapsible collapsedSize={0}`이고 분리선이 접혀도 남습니다. native 보조 창은 egui `Panel`(최소에서 멈춤, 닫힘 상태 `is_auxiliary_explorer_open`)이고 기존 검사 `보조창_셸은_…_접으면_편집기가_왼쪽부터_시작한다`가 접힘 시 편집기 x=0을 단언합니다. shell-57 행(`project-shell.tsx`) 밖이라 바꾸지 않았습니다(후속 후보).
- (6절 수정에서 닫음) 탐색기 분리선 키보드 조작(원본 separator `tabIndex`·화살표 5%·Home/End·Enter 접기/펼치기·F6, 라이브러리 1114-1176)과 더블클릭 기본 폭 복귀(1015-1033).
- 원본은 접힘 기록을 `schedulePaneResizeCommit`의 trailing debounce로 늦춥니다. native는 놓을 때 한 번만 내므로 결과(기록 1회)는 같습니다.
- (6절 수정에서 닫음) 활성 탭 표시선은 원본 `h-0.5`(2px)이고 native는 1px이었습니다.
- 굵은 face가 없을 때 브라우저의 굵기 합성은 재현하지 않습니다(보통 굵기로 그림). 기울임 합성 여부는 묶음의 첫 face 기준이라, 첫 face에 기울임 face가 있으면 기울임 face가 없는 fallback 글자(예: 한글)는 똑바로 그립니다(브라우저는 글자별 합성). egui 기울임 합성의 기울기는 브라우저 합성 oblique와 픽셀이 다를 수 있습니다. 실제 macOS 글꼴(SF Mono 가변, Menlo, Apple SD Gothic Neo)의 픽셀 확인은 사용자 실기입니다.
- 터미널 스타일 face는 별도 바이트를 더 적재합니다(같은 TTC·가변 파일을 스타일마다 다시 읽음, 기존 편집기 bold와 같은 방식). 총 예산 128MiB 안이며, 예산이 모자라면 경고 "native terminal styled font was refused; using regular weight"를 내고 그 스타일 패밀리를 등록하지 않습니다.

## 6. 수정(followups-4 lane 리뷰 반영, 2026-12-03)

### 6.1 과대 판정: shell-57 — 분리선 키보드 조작·더블클릭을 구현해 complete 유지

원본 근거(node_modules `react-resizable-panels` 4.12.2 `dist/react-resizable-panels.js`, `src/features/split/pane-separator.tsx`는 `disableDoubleClick`을 주지 않음):

- 1114-1176 `$e`(separator keydown): 가로 group에서 ←/→는 group의 5%(`U(t, ±5)`), ↑/↓는 기본 동작만 막고 크기 변화 없음, Home `U(t, -100)`, End `U(t, 100)`, Enter는 접힘이면 접기 전 크기(`expandedPanelSizes`, 없으면 `minSize`)로, 아니면 `collapsedSize`로, F6은 같은 group의 separator 사이 초점 순환(이 group에는 separator가 하나라 자기 자신).
- 665-722 `le`의 `keyboard` 분기: 커지는 쪽 패널이 접혀 있으면 최소 `minSize`만큼 펼치고, 줄어드는 패널이 정확히 `minSize`면 `collapsedSize`까지 접습니다. 그 뒤 642-664 `Z`(최소 절반 아래 → 0, 아니면 `minSize`, `maxSize`로 자름). 그래서 Home은 접기, End는 최대 40%, 최소 폭에서 ←는 접기, 접힘에서 →는 최소 폭입니다.
- 1108-1111·474-481: 키보드 변경은 `isUserInteraction: true`라 `project-shell.tsx` 84-90이 접힘이 기록값과 다르면 기록합니다.
- 1015-1033 `_e`(dblclick): `defaultSize`가 있는 패널(탐색기 240px)을 `resize(defaultSize)`. 이 경로는 imperative API(947-980의 `a`)라 `j`에 `isUserInteraction`이 없어 원본은 접힌 탐색기를 더블클릭으로 펼쳐도 `sidebarCollapsed`를 기록하지 않습니다(패널은 펼쳐졌는데 기록은 접힘으로 남는 원본 결함). native는 이 결함을 재현하지 않고 펼침을 기록합니다.
- 2094-2131·2205-2225: separator `role="separator"`, `aria-controls`=탐색기 패널, `aria-orientation="vertical"`, `aria-valuenow`=탐색기 %, `aria-valuemin`=`collapsedSize`(0), `aria-valuemax`=40. 누르면 separator에 초점(1182-1185).

구현(`native/taide-native-ui/src/shell.rs`):

- `explorer_resize`: `Sense::drag` 분리선이 끌기 시작에 초점을 받고(문제 패널 분리선과 같은 방식), 초점이 있으면 화살표 초점 이동을 잠그고 ←/→(`EXPLORER_KEYBOARD_STEP` 5%), Home(−slot 폭), End(+slot 폭)를 `keyboard_explorer_size`(위 `keyboard` 분기 + `Z`)로, Enter를 접기·마지막 폭 펼치기로 처리하며 ↑/↓를 소비하고 F6 눌림을 지웁니다. 분리선 위 더블클릭은 `EXPLORER_DEFAULT_WIDTH`(최소·최대로 자름)로 펼칩니다. 크기가 바뀌고 접힘이 기록값과 다르면 `Some(접힘)`을 돌려 `project_shell`이 `ShellMutation::SetSidebarCollapsed`를 냅니다.
- accesskit: 분리선 노드에 `controls`(탐색기 패널 Ui의 Group 노드, bounds = 패널 rect, 접힘이면 없음), `Orientation::Vertical`, 값 = 탐색기 폭 / slot 폭 × 100, 최소 0, 최대 40.
- `ExplorerSplit::size`·`resize`로 크기 계산을 한곳에 모았고, `dragged_explorer_size`와 새 `keyboard_explorer_size`가 `validated_explorer_size`(원본 `Z`)를 함께 씁니다.
- 비차단 지적 반영: 끌기 시작점은 `drag_started()`(또는 시작점이 없는데 끌리는 중)일 때마다 새로 잡고, 응답이 없거나 끌리지 않는 frame에는 지웁니다. `drag_stopped`가 이 코드에 닿지 않아도 다음 끌기가 옛 시작점을 쓰지 않습니다. 회귀 검사는 더하지 않았습니다: 크기를 "포인터 x − 시작 x + 시작 크기"로 계산해 slot 왼쪽이 같으면 옛 시작점으로도 결과가 거의 같고(잡은 위치 차이 ±4px 이내), 차이를 만들려면 끌기 중 분리선이 사라지고 slot이 움직이는 상황을 만들어야 해 비용 대비 이득이 작다고 판단했습니다(코드 근거).

검사(실패 → 구현 확인: 키보드 처리를 잠시 끈 상태로 실행해 → 단계에서 실패, 되살려 통과):

- UI `탐색기_분리선은_초점에서_화살표_5퍼센트와_home_접기_end_최대_enter_토글을_하고_더블클릭은_기본폭이며_접힘이_바뀔때만_기록한다`(workbench.rs): 초점 → accesskit(Splitter, Vertical, 값 240/slot%, 최소 0, 최대 40, controls bounds = 탐색기) → → 240+5% → ← 240 → ← 최소 180(기록 없음) → ← 접힘 `[true]` → → 최소 `[false]` → End 최대 → Home 접힘 `[true]` → Enter 최대로 펼침 `[false]` → ↑/↓ 변화 없음 → F6·Shift+F6 소비·초점 유지 → 더블클릭 240(기록 없음) → Enter 접힘 `[true]` → 접힌 분리선 더블클릭 240 `[false]`. 더블클릭 사이에는 egui 삼중 클릭 판정(`max_double_click_delay × 2`)을 피하려고 40 frame을 쉽니다(`CLICK_COUNT_RESET_FRAMES`).
- 실제 App `실제_app_탐색기_분리선을_끌거나_enter와_더블클릭으로_접고_펼치면_그_slot_프로젝트의_접힘이_저장된다`(이름 변경): 기존 끌기 접기·펼치기 뒤, 끌기로 초점을 받은 분리선에 Enter → 첫 slot 프로젝트 `sidebar_collapsed` 저장 true, 분리선 더블클릭 → false 저장, 둘째 프로젝트는 계속 false. 경로: `NativeApplication` frame → `NativeShell::show` → `project_shell` → `explorer_resize` → `ShellIntent::Mutate(SetSidebarCollapsed)` → controller → host `layout_set_shell_view`.

shell-57 행 밖으로 남는 것: 보조 창 탐색기(`auxiliary-window-shell.tsx` 131)의 끌어 접기·펼치기는 원본이 `collapsible collapsedSize={0}`이지만 native는 최소에서 멈춥니다. 이 화면은 shell-5·explorer-search-30 행 소관이라 shell-57 판정에 넣지 않았고 메인 후속 후보로 남깁니다.

### 6.2 과대 판정: shell-74 — 활성 표시선 2px

- 원본 `tab-item.tsx` 57 `absolute inset-x-0 top-0 h-0.5`(2px, padding box 기준이라 `border-r` 앞까지), 끌기 overlay(`editor-area.tsx` 536-552)도 `active` TabItem입니다.
- `tab_active_indicator`가 탭 왼쪽 위에서 경계선 앞까지 높이 `TAB_ACTIVE_INDICATOR_HEIGHT`(2px)의 채운 사각형을 내고, 탭 면과 끌기 overlay 둘 다 씁니다(이전: 1px 선, 위쪽 절반이 탭 밖, overlay는 경계선 위까지).
- 검사: `탭은_원본처럼_좌우_12px_…_1px_경계선만_둔다`(workbench.rs)에 "활성 탭에 2px 표시선 하나, 왼쪽 = 탭 시작, 오른쪽 = 다음 탭 시작 − 1px" 단언을 더함. 높이를 잠시 1px로 되돌리면 이 단언에서 실패함을 확인했습니다.

### 6.3 과대 판정: terminal-agent-79 — partial로 낮춤

- 리뷰가 맞습니다. complete는 첫 face에 실제 굵은·기울임 face가 있을 때만 성립합니다. 남은 것: (1) 굵은 face가 없는 글꼴(정적 글꼴, `wght` 축 없는 글꼴)의 브라우저식 굵기 합성, (2) 기울임 합성을 글자별로 정하지 않아 기울임 face가 있는 묶음의 fallback 글자(예: 한글)가 똑바로 그려지는 것, (3) 실제 글꼴 로더(`terminal_fonts::Loader`/`load`) → `set_fonts` → 터미널 그리기 연쇄의 자동 검사(지금은 등록 검사와 그리기 검사가 각각 합성 `FontDefinitions`를 씀. 로더가 시스템 글꼴 DB를 직접 읽어 주입 seam이 없음).
- 기능표 terminal-agent-79를 partial과 "남은 것"으로 고쳤습니다. 상단 합계 표는 건드리지 않았습니다.
- 비차단 반영: `pub(crate) styled_family`의 `///`(TS 경로 포함, 공개 API 아님)를 지웠습니다.

### 6.4 그 밖의 비차단 사항

- 실패 검사 순서(결정 1): 위 6.1·6.2의 새·바뀐 단언은 구현을 잠시 되돌려 실패를 확인했습니다. 4.1절의 원래 검사들은 여전히 코드 근거로만 확인했습니다.
- 메인 병합 때 맞출 것: 상단 합계 표를 바꾸지 않았으므로 shell complete 77 → 78·partial 19 → 18(shell-57), terminal-agent는 행 79가 새로 생겨 partial이 하나 늘어납니다(complete 수는 그대로).

### 6.5 수정 뒤 실행한 명령

공통 실행 결과는 `2026-12-03-native-lane-followups-4-settings-release.md` 6.5절 표와 같은 실행입니다(UI 913 통과, 앱 lib 190 통과, remote-web Wasm check·53 통과, fmt 차이 없음). 이 묶음만의 실행:

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test workbench -- 탐색기 탭 --test-threads=2` | 1차 33 통과·1 실패(새 검사의 두 번째 더블클릭이 egui 삼중 클릭으로 판정됨, 검사 입력에 쉼 frame을 넣어 고침), 2차 34 통과 |
| 같은 명령, 키보드 처리를 끄고 표시선을 1px로 되돌린 상태(`-- 탐색기_분리선은_초점에서 탭은_원본처럼`) | 2 실패(기대한 실패), 되살린 뒤 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- shell_layout_tests error_boundary_tests native_settings_ 실제_테마_선택_뒤 terminal_fonts editor_fonts terminal_surface::tests string_audit --test-threads=2` | 79 통과(이름 바꾼 실제 App 검사 포함) |
