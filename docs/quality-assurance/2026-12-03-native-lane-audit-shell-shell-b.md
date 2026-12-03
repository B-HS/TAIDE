# audit-shell lane 묶음 shell-b (2026-12-03)

배치 31-B1 재감사(`docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`, 원자료 `…-audit.json`)가 내린 shell 행 가운데 묶음 2/2를 닫습니다.

- 대상: shell-50, shell-51, shell-57, shell-62, shell-63, shell-71, shell-72, shell-74, shell-76, shell-77, shell-80, shell-99(모두 감사 판정 weak)
- 작업 위치: worktree `TAIDE-lanes/audit-shell`(브랜치 `lane/audit-shell`), target `TAIDE-lanes/targets/audit-shell`
- 시작 상태: 앞 묶음 shell-a의 미커밋 변경(15개 파일과 shell-a QA)이 있어 그대로 두고 이어서 작업했습니다.

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 판정 |
| --- | --- | --- | --- | --- |
| shell-50 | weak | 검사 추가 | `rail_접힘은_zen이_아니어도_rail만_숨겨_슬롯이_창_왼쪽부터_시작하고_슬롯헤더와_상태바는_남긴다`(`native/taide-native-ui/tests/workbench.rs`) | complete |
| shell-51 | weak | 검사 추가(UI·실제 App) | `슬롯_분할선은_끄는_동안_크기만_바꾸고_놓을때와_화살표키에_그_경로의_퍼센트를_저장_요청한다`(workbench.rs), `실제_app_슬롯과_pane_분할선_끌기는_runtime_크기에_저장되고_다른_pane_누름은_그_pane으로_포커스를_옮긴다`(`native/taide-native-app/src/application-shell-layout-tests.rs`) | complete |
| shell-57 | weak | 검사 추가, 빠진 동작 발견(구현 안 함) | `슬롯_탐색기는_기본_240px이고_끌면_180px과_슬롯의_40퍼센트_사이에서_멈춘다`(workbench.rs) | partial(분리선 끌어 접기·펼치기 없음, 5절) |
| shell-62 | weak | 구현 수정(제목 가운데 8px 여백) + 검사 추가, 기존 검사 확인 | `제목줄_글자는_양쪽_신호등_자리_78px과_가운데_여백_8px_안에서만_그리고_넘치면_자른다`(workbench.rs), 기존 `타이틀바는_mac_전용_drag_region이고_없으면_본문이_창_위에서_시작한다`, shell-a `주_창_기본값은_원본_tauri_창의_크기_최소크기_제목_배경색과_overlay_제목줄을_쓴다`(`window-state-tests.rs`) | complete(Overlay 픽셀은 실기) |
| shell-63 | weak | 검사 추가(Views·실제 App) | `problems_상태_버튼은_오류만_센_숫자를_오류가_있을때만_오류색으로_그리고_누르면_그_slot을_눌림으로_토글한다`(`native/taide-native-app/src/problems-tests.rs`), `실제_app_상태바_problems_버튼은_포커스_slot의_문제_패널만_열고_닫는다`(`application-shell-layout-tests.rs`) | complete |
| shell-71 | weak | 검사 추가(UI·실제 App) | `pane_분할선은_놓을때_그_분할의_퍼센트를_요청하고_포인터는_포커스가_아닌_pane에서만_포커스를_옮긴다`(workbench.rs), 위 실제 App 분할선 검사 | complete |
| shell-72 | weak | 구현 수정(포커스 pane이면 요청 안 함) + 검사 추가 | 위 workbench pane 검사, 위 실제 App 분할선 검사(포커스 이동 양방향) | complete |
| shell-74 | weak | 구현 수정(최대폭·탭 hover·점 크기·lucide 글리프) + 검사 추가 | `탭은_미리보기를_기울이고_긴_제목을_최대폭에서_자르며_dirty_점은_탭_hover에_닫기로_바뀌고_고정탭은_pin을_그린다`(workbench.rs) | complete(색 토큰은 리뷰 반영 6.2에서 고침, 남은 여백 배치 차이는 6.2) |
| shell-76 | weak | 검사 추가, 리뷰 반영 6.1에서 탭 전체 클릭 구현 수정 | `탭_클릭은_활성화하고_가운데_클릭과_닫기_버튼은_고정되지_않은_탭만_닫으며_고정탭의_버튼과_메뉴는_고정을_푼다`(workbench.rs), 기존 `native_mutation은_기존_runtime의_revision_이벤트와_dirty_보호를_사용한다` | complete |
| shell-77 | weak | 검사 추가 | 위 탭 클릭 검사(고정 해제 버튼·메뉴), 기존 `탭_메뉴와_빈공간_메뉴는_원본_항목과_고정탭_제외_닫기와_분할을_요청한다`(Pin 방향) | complete |
| shell-80 | weak | 검사 추가 | `탭바_더하기_버튼은_원본_순서의_새_파일과_새_터미널_두_항목만_열고_그_pane에_만들기를_요청한다`(workbench.rs) | complete(`+` 글리프 픽셀은 실기) |
| shell-99 | weak | 검사 추가(실제 App) | `실제_app_셸_mutation과_프로젝트_슬롯_열기가_실패하면_원본처럼_오류_toast를_띄운다`(`application-shell-layout-tests.rs`) | complete |

## 2. 행별 원본 근거와 구현

### shell-50 rail 접힘

- 원본: `src/widgets/app-shell/app-shell.tsx` 194(`!zen && !sidebarRailCollapsed`일 때만 `AppSidebar`), 값은 `use-window-chrome.ts` 35(`shellState.windowChrome.sidebarRailCollapsed`). 상태바(226)와 slot 헤더는 rail과 무관합니다.
- native: `shell.rs` `main_window`의 같은 조건. 값은 `ShellSnapshot::read`가 `taide_project::service::shell_state(&session)`에서 읽습니다.
- 새 검사: 두 slot fixture에서 보통은 rail 추가·설정 버튼 이름과 rail 안의 프로젝트 이름 노드가 하나씩이고 탐색기가 rail 오른쪽(56px)에서 시작합니다. `sidebar_rail_collapsed = true`에서는 그것들이 없고 rail 아이콘 호출이 0이며, 왼쪽 slot 탐색기가 x=0에서 시작하고 slot 닫기 2개·pane 2개·탐색기 2개·상태바(포커스 프로젝트)는 그대로입니다.

### shell-51 slot 분할선

- 원본: `shell-slot-tree-view.tsx` 113-160. 사용자 조작으로 레이아웃이 바뀐 뒤(`onLayoutChanged`, `isUserInteraction`) 그 그룹 경로(`path`)와 자식별 퍼센트로 `onCommitSizes(path, sizes)` → `session_set_shell_slot_sizes`.
- native: `slot_tree` → `split_regions`(끄는 동안 `egui` 임시 상태로만 크기 반영, 놓을 때·화살표 키에 확정) → `ShellMutation::ResizeSlots { path, sizes }` → `commands::dispatch` → `session_set_shell_slot_sizes`.
- 새 검사(UI): 분할선을 60px 끄는 동안 오른쪽 slot 탐색기가 60px 움직이고 요청이 없으며, 놓으면 `ResizeSlots { path: [], sizes: [50 + 60/extent·100, 나머지] }` 하나(`extent` = 본문 폭 − 분할선 두께)입니다. 분할선에 포커스를 둔 뒤 ←는 `KEYBOARD_RESIZE_STEP`만큼 줄인 같은 경로 요청을 냅니다.
- 새 검사(실제 App): 두 slot을 띄우고 실제 slot 분할선을 끌면 runtime session `shell_slots`의 sizes가 첫 칸이 커진 합 100으로 바뀝니다. 디스크 영속·재시작 복원은 기존 `실제_app_재시작은_프로젝트_slot_트리_zen_보조_창과_메인_창_크기를_디스크에서_복원한다`.

### shell-57 탐색기 폭

- 원본: `project-shell.tsx` 142-149 `defaultSize='240px' minSize='180px' maxSize='40%' collapsible collapsedSize={0}`, 84-90(끌어 접은 결과를 `sidebarCollapsed`로 기록).
- native: `project_shell`의 `egui::Panel::left`(기본 240, 최소 min(180, 40%), 최대 40%).
- 새 검사: 한 slot 창(본문 1224px)에서 탐색기 기본 폭이 240px(분리선 1px 허용)이고, 경계를 왼쪽으로 800px 끌면 180px, 오른쪽으로 800px 끌면 1224×0.4px에서 멈춥니다.
- 빠진 것(구현 안 함): `collapsible`·`collapsedSize={0}`. 원본은 분리선을 최소 미만으로 끌면 탐색기를 접고 그 결과를 `layout_set_shell_view`로 기록하며, 접힌 뒤에도 분리선이 남아(`!zen`이면 `PaneSeparator`) 끌어서 펼 수 있습니다. native는 최소에서 멈추고, 접힘(⌘B, shell-58)일 때는 Panel과 분리선을 그리지 않습니다. 새 드래그 상호작용 구현이 필요해 이 묶음에서는 행을 partial로 둡니다.

### shell-62 제목줄 창 chrome

- 원본: `src/features/window/title-bar.tsx` 19-44(양쪽 `TITLE_BAR_TRAFFIC_LIGHT_INSET_PX` = 78px 칸, 가운데 `flex-1 px-2`, 모든 칸 `data-tauri-drag-region`), `src/shared/constants/window-chrome.ts` 1, `tauri.conf.json` `titleBarStyle: Overlay`·`hiddenTitle`.
- 차이(고침): native 글자 영역은 양쪽 78px만 뺐고 가운데 `px-2` 8px가 없었습니다. `title_bar`의 `text_rect`를 `TRAFFIC_LIGHT_INSET + PADDING`(8px)만큼 줄였습니다. 가운데 정렬 기준은 대칭이라 그대로입니다.
- 새 검사: 1100px 창에서 120자 넘는 제목과 branch를 그리면 제목 글자, branch 아이콘, branch 글자가 모두 [86, 1014] 안에 있고(넘치면 잘림), `TRAFFIC_LIGHT_INSET`이 원본 78과 같습니다(리뷰 반영 6.3에서 이 상수끼리 비교는 지우고 신호등 칸 끌기 단언으로 바꿈).
- 기존 근거: 드래그·더블클릭 최대화는 `타이틀바는_mac_전용_drag_region이고_없으면_본문이_창_위에서_시작한다`, 메인 창 Overlay builder는 shell-a에서 `main.rs` 상수를 `window_state::main_viewport_defaults()`로 옮기며 추가한 검사가 단언합니다(감사가 "바이너리라 검사 불가"로 본 부분).
- 실기로만: 실제 Overlay 제목줄과 신호등 위치 픽셀.

### shell-63 상태바 Problems 버튼

- 원본: `src/features/window/status-bar.tsx` 99-115(`CircleX` + `tabular-nums` 개수, `aria-pressed={isProblemsOpen}`, 오류가 있으면 `text-status-error`, 없으면 `text-app-sidebar-icon-default`), 개수는 `status-bar-content.tsx` 68(오류 심각도만), 토글은 `app-shell.tsx` 79-84(포커스 slot만).
- 새 검사(Views): 오류 3·경고 2가 있는 Store는 `3`을 오류색(`appearance.severities[ERROR]`)으로, 빈 Store는 `0`을 흐린색(`appearance.muted`)으로 그립니다. 누를 때마다 그 slot의 열림과 AccessKit toggled(egui가 `WidgetInfo::selected`를 `aria-pressed`에 해당하는 toggled로 냄)가 바뀝니다.
- 새 검사(실제 App): 두 slot 창의 상태바 버튼을 실제로 누르면 `apply_status_bar` → `problems.toggle(focused_slot)`로 포커스 slot만 열리고 다시 누르면 닫히며 다른 slot은 열리지 않습니다.

### shell-71 pane 분할선

- 원본: `src/widgets/editor-area/pane-node-view.tsx` 78-120(놓은 뒤 `resizePane({ paneId: node.id, sizes })`).
- 새 검사(UI): pane 분할선을 60px 끄는 동안 오른쪽 pane 본문만 움직이고 요청이 없으며, 놓으면 그 분할 id로 `ResizePane` 하나(퍼센트는 slot과 같은 계산)이고 그 누름은 포커스 요청을 내지 않습니다.
- 새 검사(실제 App): 첫 slot의 편집기를 두 파일 pane으로 나눈 layout에서 실제 분할선을 끌면 `layout_resize`를 거쳐 runtime layout의 `Split.sizes` 첫 칸이 커집니다(감사가 지적한 `service::resize` 성공 경로를 실제로 지남).

### shell-72 pane 포커스(포인터)

- 원본: `pane-node-view.tsx` 162-173. leaf 전체(탭바+본문)의 `pointerdown`/`focusin`에서 `requestPaneFocus`, 단 이미 포커스된 pane이면 요청하지 않습니다.
- 차이(고침): native `pane_tree`는 leaf 안을 누를 때마다 `FocusPane`을 내 이미 포커스된 pane에서도 `layout_focus_pane`(revision 증가·layout 저장 표시)을 돌렸습니다. `id != focused_pane`일 때만 내도록 고쳤습니다. 보조 창은 그 창의 `focused_pane`과 비교합니다.
- 새 검사(UI): 포커스 pane 본문 누름은 `FocusPane`이 없고, 다른 pane 본문 누름은 그 pane의 `FocusPane` 하나이며 `ActivateTab`은 없습니다(감사가 지적한 "탭 클릭과 구분되지 않음"을 본문 누름으로 분리).
- 새 검사(실제 App): 오른쪽 pane 본문 누름 → runtime `focused_pane`이 오른쪽, 왼쪽 본문 누름 → 다시 왼쪽.

### shell-74 탭 항목

- 원본: `src/features/tab/tab-item.tsx` 51(`max-w-52 min-w-24`), 66(`truncate`, preview면 `italic`과 `text-tab-bar-preview-foreground`), 71-76(dirty면 `size-2` 점이 `group-hover:hidden`, 고정이면 `Pin` 아니면 `X`를 `size-3`, dirty면 `hidden group-hover:block`), 68(이름 `tab.unpinAriaLabel`/`tab.closeAriaLabel`).
- 차이(고침):
  1. 긴 제목에서 탭이 231px로 208px을 넘었습니다(제목을 남은 폭 전체로 자른 뒤 닫기 버튼과 간격이 더 붙음, 수정 전 검사 실행에서 확인). 제목을 자를 폭에서 닫기 버튼(16px)과 항목 간격을 빼도록 `ui.scope` 안에서 `set_max_width`를 줍니다.
  2. dirty 점이 닫기 버튼 hover에서만 ✕로 바뀌었습니다. 원본 `group-hover`는 탭 전체 hover이므로 지난 pass의 탭 rect에 포인터가 있으면 ✕/Pin을 그립니다(`ui.response().rect`).
  3. 점 반지름 3 → 4px(`size-2`).
  4. 고정 글리프(선 세 개)와 ✕(선 두 개, 8px)를 lucide `Pin`·`X` 12px(`size-3`) 텍스처로 바꿨습니다(이미 쓰는 `lucide_icons::paint`).
- 새 검사: 고정·dirty·preview·긴 제목 탭 네 개에서 preview 제목만 italic, Pin 12px 하나가 고정 탭 버튼 가운데, ✕ 12px 두 개가 preview·긴 제목 버튼 가운데, 반지름 4 점 하나가 dirty 버튼 가운데, 긴 제목은 버튼 앞에서 잘리고 탭(아이콘 왼쪽~버튼 오른쪽)이 208px 이하. dirty 탭 제목에 포인터를 올리면 점이 사라지고 ✕가 세 개가 됩니다.

### shell-76·77 탭 활성화·가운데 클릭·고정

- 원본: `tab-item.tsx` 34-39(가운데 버튼은 고정이면 무시, 아니면 닫기), 48(왼쪽 클릭 활성화), 79-83(고정이면 버튼이 고정 해제), `tab-context-menu.tsx` 109-112(고정이면 `tab.unpin`, 아니면 `tab.pin`).
- 새 검사: 왼쪽 클릭 → `ActivateTab`(닫기 없음), 가운데 클릭 → `RequestCloseTab`(활성화 없음), 고정 탭 가운데 클릭 → 닫기·고정 해제 요청 없음, 닫기 버튼 → `RequestCloseTab`, 고정 탭 버튼 → `PinTab { pinned: false }`(닫기 없음), 고정 탭 우클릭 메뉴는 `tab.unpin`만 있고 고르면 `PinTab { pinned: false }`.

### shell-80 탭바 `+` 메뉴

- 원본: `src/features/tab/tab-bar-add-menu.tsx`(`tab.newTabMenu` 트리거, `align='end'`, 항목 아이콘 `size-4`), `tab-bar-menu-items.ts` 44-45·73(`addMenu`는 create 묶음: `tab.newUntitledFile` FilePlus, `tab.newTerminal` Terminal).
- 새 검사: `+` 클릭으로 드롭다운이 열리고 두 항목만 이 순서로 각 lucide 아이콘(16px, 글자 왼쪽)과 함께 있으며 복원·닫기·분할·Welcome 항목은 없습니다. 고르면 그 project·pane의 `Editor(NewUntitled)`, `TerminalAgent(NewTerminal)`을 요청합니다.
- 실기로만: `+` 글리프 픽셀(원본 lucide `Plus` 14px, native 선 두 개).

### shell-99 셸 mutation 오류 toast

- 원본: `app-shell.tsx` 89(`closeShellSlot` 실패 → `toast.error(describeIpcError(error))`), `use-project-drag.ts` 127(`openProjectInSlot` 실패 → 같은 toast).
- native: `apply_shell_intent`의 `Mutate` → `controller.submit` → 실패가 controller의 오류 채널 → `poll`의 `take_error` → `report` → `toasts.ipc_error`(`describe_error`). `OpenProjectInSlot`은 host 명령 → 실패 시 `HostReply::Failed` → `report`.
- 새 검사(실제 App): UI intent 루프가 부르는 같은 `apply_shell_intent`에 없는 slot의 `CloseSlot`을 넣으면 오류 toast 제목이 `describe_error(NotFound("shell slot not found: <id>"))`와 같고, 없는 slot으로의 `OpenProjectInSlot`도 오류 toast를 하나 더하며 session slot 트리는 그대로입니다.

## 3. 검증 중 고친 것(검사 쪽)

- 탐색기 폭 검사의 첫 실행은 기본 폭이 179px로 나왔습니다. 검사용 `Surfaces::explorer`가 글자 한 줄만 그려 egui `Panel`이 내용 폭으로 줄었기 때문입니다. 제품 탐색기는 `ScrollArea::auto_shrink([false, false])`(`explorer.rs` 1340)로 패널을 채우므로, 검사 Surfaces에 `is_explorer_filling`을 두고(기본 false, 다른 검사 불변) 이 검사만 남은 공간을 채우게 했습니다. 보조 창 탐색기 검사가 이미 같은 방식(`allocate_space`)입니다.
- 실제 App 분할선 검사의 첫 실행은 pane 크기가 [49.77, 50.23]으로 줄었습니다. 검사가 이전 끌기 위치에서 분할선 위로 포인터를 순간 이동하며 같은 frame에 눌러, 그 frame의 포인터 이동량(−수백 px)이 끌기 시작량으로 들어가 최소로 붙은 뒤 +40px만 더해졌기 때문입니다. 실제 사용자는 누르기 전에 분할선 위로 포인터를 옮기므로 검사 helper `drag_by`가 먼저 포인터를 올린 frame을 두게 했습니다(제품 결함 아님). 또 slot 크기 저장 뒤 controller snapshot이 따라오기 전에 분할선 위치를 읽으면 옛 위치를 누르므로 `settle`(snapshot의 slot 트리·layout revision이 runtime과 같아질 때까지 그림)을 넣었습니다.
- pane 포커스 단계는 처음에 탭 제목 이름으로 위치를 찾았는데, 탐색기 트리 행도 같은 파일 이름이라 탐색기를 눌렀습니다. 분할선 가운데에서 좌우로 80px 떨어진 본문을 누르도록 바꿨습니다.
- Problems 상태 버튼의 눌림 상태는 AccessKit `selected`가 아니라 `toggled`로 나옵니다(vendored egui `response.rs` 975, `WidgetInfo::selected` → `set_toggled`). 원본 `aria-pressed`와 같은 뜻이라 검사를 `toggled`로 고쳤습니다.

## 4. 실행한 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-shell`을 붙였습니다.

| 명령(요지) | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2`(첫 실행) | 67 passed, 2 failed(탐색기 폭: 검사 Surfaces 원인, 탭 최대폭: 제품 결함 231px) |
| 같은 명령(Surfaces 보강·탭 최대폭 수정 뒤) | 69 passed |
| 앱 `cargo test --lib -- shell_layout_tests problems_상태_버튼은 --test-threads=2`(첫 실행) | 2 passed, 2 failed(AccessKit toggled, 분할선 검사의 snapshot 대기) |
| 같은 명령(3절 수정 뒤 두 번, 진단 실행 포함) | 마지막 실행 4 passed |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml`, `native/taide-native-app/Cargo.toml` | 바뀐 곳은 이 묶음 코드뿐(`application-shell-layout-tests.rs`, `shell.rs`, `workbench.rs`) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과(경고는 기존 `workbench.rs` 2386 `unused_mut`, vendored·editor deprecated뿐) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `is_applying`, `zen.rs` 543, `fixture_with_emmet_peek` 등) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(경고는 remote-web 기존 미사용 메서드뿐) |
| `cargo build --quiet --example native-lsp-mock` | 통과 |
| 앱 `cargo test --lib -- shell_layout_tests problems::tests project_rail_tests window_state auxiliary_window_tests tab_menu_tests tab_boundary_tests explorer_views_tests string_audit failure_log_tests --test-threads=2`(휴지통 검사 3개 `--skip`) | 114 passed |
| UI `cargo test --no-fail-fast --features native-host,inspection --tests -- --skip snippet_ --test-threads=2`(fmt 뒤 lib 382·통합 검사 전체·workbench 69 포함) | snippet-parser의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다` 1건만 실패(worktree에 node_modules 없음, 이 묶음과 무관), 나머지 전부 통과 |

실행하지 않은 것: 필터 없는 앱 전체(메인 병합 게이트), UI snippet 원본 대조 검사(node_modules 필요, 메인 게이트), 휴지통 검사.

## 4.1 제품 경로 도달

- shell-50·51·57·62·71·72·74·76·77·80: `main.rs` → `NativeApplication::show_window` → `NativeShell::show` → `main_window`/`slot_tree`/`project_shell`/`pane_tree`/`tab_face`/`title_bar`. intent는 `show_window` intent 루프 → `apply_shell_intent` → `controller.submit` → `commands::dispatch`. 51·71·72는 실제 App 검사가 이 사슬 끝의 runtime 상태까지 확인합니다.
- shell-63: `NativeShell::main_window` → `AppSurfaces::status_bar` → `problems::Views::status_button` → `apply_status_bar` → `problems.toggle(focused_slot)`(실제 App 검사).
- shell-99: `apply_shell_intent` → `controller.submit` → `poll`의 `take_error` → `report` → `ToastLayers::ipc_error`, `OpenProjectInSlot`은 host → `HostReply::Failed` → `report`(실제 App 검사).

## 4.2 작은 결정(원본에 가장 가까운 안)

- 탭 hover 판정: 원본 `group-hover`(탭 요소 전체)에 맞춰 지난 pass의 탭 scope rect를 씁니다. 첫 frame은 rect가 없어 hover가 아닙니다.
- 공용 파일 변경 없음: 새 실제 App 검사 파일은 shell 영역 파일 `domains/shell.rs` 끝에 선언했습니다. locale 카탈로그 변경 없음(원본 키 `tab.newTabMenu`, `tab.newUntitledFile`, `tab.newTerminal`, `tab.unpin`, `tab.closeAriaLabel`, `tab.unpinAriaLabel`, `problems.toggleAriaLabel` 재사용), 사용자 문구 추가 없음.
- `problems-tests.rs`는 shell 영역 밖(explorer_search 접두사 파일)이지만 shell-63 행의 원본 단위가 그 Views라 검사 1건만 끝에 추가했습니다(제품 코드 변경 없음).

## 5. 남은 범위와 원본과 다르게 남은 점

- shell-57(partial): 탐색기 분리선 끌어 접기·접힌 분리선 끌어 펼치기와 그 기록(원본 `collapsible`, `collapsedSize={0}`). 구현하려면 egui `Panel` 대신 분리선 상호작용을 직접 그려야 합니다.
- shell-74에서 이번에 바꾸지 않은 원본과의 차이(시각, 기존 동작 유지):
  - 색: 미리보기 제목 `tabBar.previewForeground`, dirty 점 `tabBar.dirtyDot`, 활성/비활성 제목 `tabBar.tabActiveForeground`/`tabInactiveForeground`를 native는 쓰지 않습니다(점·글리프는 `app.foreground`, 제목은 egui visuals). `ShellColors`에 필드를 더하면 동결 remote-web 테마 호환 표(`presentation.rs` `ROOT_DEFAULT_COLORS`)와 그 검사까지 바뀌어 이 묶음에서 하지 않았습니다. → 리뷰 반영에서 고쳤습니다(6.2).
  - 배치: 원본 탭은 좌우 `px-3`(12px)과 닫기 버튼 `ml-auto`(최소 폭 탭에서 오른쪽 끝)입니다. native는 좌우 여백 없이 닫기 버튼을 제목 바로 뒤에 둡니다. 기존 검사 `탭은_제목_앞에_14px_아이콘_칸을_두고_6px_뒤에_제목을_그린다`가 첫 아이콘이 탭바 왼쪽 끝에 붙는 현재 배치를 단언하고 있어, 바꾸려면 원본 근거로 그 기대값도 함께 고쳐야 합니다.
- `+` 글리프(원본 lucide Plus 14px)와 slot 헤더 닫기 글리프는 선으로 그린 채입니다(픽셀, 실기).
- 새 검사의 "구현을 잠시 어긋나게 했을 때 실패" 확인: 규칙 문서 `04-rules-and-conventions.md` 1.3절이 구현을 임시로 끄는 편집을 금지하므로 하지 않았습니다. 탭 최대폭은 수정 전 첫 실행에서 실제로 실패(231px)를 확인했습니다. 제목 8px 여백(수정 전 글자 왼쪽 78 < 86), 포커스 pane 재요청(수정 전 포커스 pane 누름에 `FocusPane`), 점 반지름(3 ≠ 4), lucide 글리프(수정 전 텍스처 없음), 탭 hover(수정 전 제목 hover에 점 유지)는 수정 전 코드에서 새 검사가 실패하는 것이 구조상 분명하지만 실행으로 확인하지는 않았습니다. 나머지 행의 새 검사는 이미 있던 동작을 단언하므로 어긋남 확인을 하지 못했습니다.
- 실기: 실제 Overlay 제목줄·신호등 위치, 탭·`+`·점 픽셀과 색.

## 6. 수정(audit-shell lane 리뷰 반영, 2026-12-03)

리뷰 결과는 차단 0건, 과대 판정 3건(shell-76·74·62), 비차단 9건이었습니다. 각 항목을 실제 코드로 다시 확인했습니다. 이 절의 코드 변경은 `native/taide-native-ui/src/shell.rs`, `presentation.rs`, `presentation-tests.rs`, `project-display-dialog-tests.rs`·`project-group-dialog-tests.rs`(`ShellColors` 검사 fixture 4필드), `tests/workbench.rs`입니다.

### 6.1 shell-76(·77) 탭 전체가 클릭에 반응(실제 결함, 고침)

- 확인: 고치기 전 `tab_face`는 활성화(`ActivateTab`), 가운데 클릭 닫기, 우클릭 메뉴를 제목 글자 버튼(`response`)에서만 받았습니다. 아이콘 칸(14px + 6px 간격), 최소 폭(96px) 탭의 남는 공간, 닫기 버튼 둘레는 탭 끌기용 바깥 scope(`Sense::drag`)만 있어 눌러도 요청이 없었습니다. 원본은 탭 `div` 전체에 `onClick={onActivate}`·`onAuxClick`(`src/features/tab/tab-item.tsx` 44-49, 가운데 버튼 처리 34-39)이고, 우클릭 메뉴도 `TabContextMenu`가 탭 전체를 `ContextMenuTrigger asChild`로 감쌉니다(`sortable-tab.tsx` 99-117, `tab-context-menu.tsx` 98).
- 고침: `tab_face`가 지난 pass의 탭 scope rect(`ui.response().rect`)에 클릭 전용 면(`tab-surface`, `Sense::CLICK`)을 둡니다. 활성화는 제목 버튼 ∪ 면, 가운데 클릭 닫기와 우클릭 메뉴는 제목 ∪ 면 ∪ 닫기 버튼에서 받습니다. 면은 클릭만 감지하므로 끌기는 그대로 바깥 drag scope가 받고(탭 끌기 workbench·실제 App 검사 통과), 닫기 버튼의 왼쪽 클릭은 위에 있는 버튼이 받아 활성화로 번지지 않습니다(원본 `stopPropagation`). 첫 frame은 그 rect가 `Rect::NOTHING`이라 면이 생기지 않습니다(vendored egui `ui.rs` 948-965).
- 검사 보강: `탭_클릭은_활성화하고_가운데_클릭과_닫기_버튼은_고정되지_않은_탭만_닫으며_고정탭의_버튼과_메뉴는_고정을_푼다`(workbench.rs)에 아이콘 칸 왼쪽 클릭 → 그 탭 `ActivateTab`, 짧은 제목(`q`) 탭의 닫기 버튼 오른쪽 남는 공간 클릭 → 그 탭 `ActivateTab`(닫기 없음), 아이콘 칸·닫기 버튼 가운데 클릭 → `RequestCloseTab`(활성화 없음), 고정 탭 아이콘 가운데 클릭 → 닫기·고정 해제 요청 없음, 고정 탭 아이콘 우클릭 → `tab.unpin` 메뉴를 더했습니다.
- 그대로 둔 것(관찰만): 미리보기 탭 제목 더블클릭 → `KeepTab`은 원본 `tab-item.tsx`에 없는 기존 native 동작이고 제목 버튼에서만 받습니다. 이번 범위(클릭·가운데 클릭·메뉴) 밖이라 바꾸지 않았습니다.

### 6.2 shell-74 탭 색 토큰(고침)과 남은 배치 차이

- 고침: `ShellColors`에 `active_tab_foreground`·`inactive_tab_foreground`·`preview_tab_foreground`·`dirty_dot`을 더하고 `shell_colors`가 `tabBar.tabActiveForeground`·`tabBar.tabInactiveForeground`·`tabBar.previewForeground`·`tabBar.dirtyDot`을 `color_or_root_default`로 읽습니다. 동결 remote-web이 보내는 테마에 이 키가 없으면 `ROOT_DEFAULT_COLORS` 끝에 더한 원본 `src/shared/styles/global.css` :root 값(27·28·136·31행: `#cdd6f4`, `#7f849c`, `#7f849c`, `#f9e2af`)을 씁니다. 5절의 우려(remote-web 호환 표가 바뀜)는 동결 뒤 추가된 색의 기존 방식(root 기본값 fallback)으로 풀렸고 remote-web 소스는 바꾸지 않았습니다(wasm check 통과). 기본값은 `crates/taide-theme/src/service.rs` 337-342 기본 dark 테마 값과도 같습니다.
- 적용: 제목과 종류 아이콘은 활성이거나 탭 hover면 `tabActiveForeground`, 아니면 `tabInactiveForeground`(원본 `tab-item.tsx` 53-55, `hover:text-tab-bar-tab-active-foreground`). 미리보기 제목은 `previewForeground`(66), dirty 점은 `dirtyDot`(71), Pin·X 글리프는 IconButton 색 `appSidebar.iconDefault`(`muted`)이고 버튼 hover에 `app.foreground`(`src/shared/constants/ui-class.ts` 1-2). 끌고 있는 탭 overlay도 같은 색을 씁니다.
- 검사: 새 `탭_제목과_dirty_점과_닫기_글리프는_원본_탭바_색을_쓰고_탭과_버튼_hover에_바뀐다`(workbench.rs: 쉬는 상태의 활성·비활성·미리보기 제목색, 점색, Pin·X 글리프 muted, dirty 탭 hover에 그 제목만 활성색·점이 X로, 미리보기 닫기 버튼 hover에 그 X만 foreground), 기존 `shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다`(`presentation-tests.rs`, 새 4색을 root 기본값 목록에 포함).
- 남은 원본과의 차이(배치, 그대로 둠): 탭 좌우 `px-3`(12px), 닫기 버튼 `ml-auto`(최소 폭 탭에서 오른쪽 끝), 항목 간격 `gap-1.5`, 탭 사이 `border-r` 1px(간격 없음). native는 첫 아이콘이 탭 왼쪽 끝에 붙고 닫기 버튼이 제목 바로 뒤에 오며 탭 사이에 egui 항목 간격이 있습니다. 행 이름의 항목(truncate·이탤릭·dirty 점·pin·✕)과 그 색·크기·hover 전환은 원본과 같고 남은 것은 탭 안팎 여백 배치라 기능표 정의(픽셀 제외)대로 complete로 둡니다. 바꾸려면 기존 `탭은_제목_앞에_14px_아이콘_칸을_두고_6px_뒤에_제목을_그린다`의 왼쪽 끝 단언과 끌기 overlay 배치를 원본 근거로 함께 고쳐야 하므로 후속 시각 정리로 넘깁니다(unresolved).

### 6.3 shell-62 근거 보강(검사)

- 고침(검사): 상수끼리 비교하던 `TRAFFIC_LIGHT_INSET == 78` 단언을 지웠습니다. 원본 값을 검사 상수(`ORIGINAL_TRAFFIC_LIGHT_INSET_PX` 78, `ORIGINAL_TITLE_CENTER_PADDING_PX` 8, 원본 `src/shared/constants/window-chrome.ts` 1, `title-bar.tsx` 19-44)로 따로 적고 `제목줄_글자는_양쪽_신호등_자리_78px과_가운데_여백_8px_안에서만_그리고_넘치면_자른다`가 (1) 1100px 창의 긴 제목·branch 아이콘·branch 글자가 [86, 1014] 안에서만 그려지고, (2) 그 묶음 폭이 가운데 칸(1100 − 2×86)을 16px 안쪽까지 채운 뒤 잘리며, (3) 양쪽 신호등 칸 가운데(x = 39, 창 폭 − 39)를 눌러 끌면 `ViewportCommand::StartDrag`가 나옴(원본 양쪽 칸도 `data-tauri-drag-region`)을 단언합니다.
- 다른 근거는 그대로: 메인 창 Overlay builder는 `주_창_기본값은_원본_tauri_창의_크기_최소크기_제목_배경색과_overlay_제목줄을_쓴다`, 드래그·더블클릭 최대화는 `타이틀바는_mac_전용_drag_region이고_없으면_본문이_창_위에서_시작한다`. 실제 Overlay 모양과 OS 신호등 위치는 실기입니다.

### 6.4 비차단 항목 처리

- shell-76·80의 "제목 밖 클릭 무반응": 6.1에서 고쳤습니다.
- shell-57 탐색기 `collapsible`·`collapsedSize={0}`: 리뷰가 원본(`project-shell.tsx` 84-90, 142-149)을 같은 내용으로 확인했습니다. 분리선 상호작용을 새로 그려야 하는 구현이라 이번 수정에서도 하지 않았고 행은 partial입니다. 후속 lane 이월(unresolved).
- `lucide-icons.rs`: `Settings`는 기존 알파벳 순서(…`Search`, `Settings`, `Sparkles`…)에 맞춰 enum·`ALL`·SVG match 중간에 넣었고 `ALL` 길이를 46 → 47로 바꿨습니다. 다른 lane이 아이콘을 더하면 `ALL: [Self; N]` 줄에서 병합 충돌이 납니다. 병합 순서 참고 사항입니다.
- `problems-tests.rs`(explorer_search 영역 파일) 끝의 검사 1건: 4.2에 적은 그대로이며 탐색기 lane이 같은 파일 끝에 추가하면 병합 충돌이 날 수 있습니다.
- 변이 확인: 04 문서 1.3절(구현을 임시로 끄는 편집 금지) 때문에 이번 수정의 새 단언도 구현을 어긋나게 해 실패를 보지는 않았습니다. 고치기 전 코드는 제목 버튼에만 클릭 응답이 있었고 탭 글자색이 egui visuals였으므로 6.1·6.2 새 단언이 그 코드에서 실패하는 것은 diff로 본 구조 근거일 뿐 실행으로 확인한 것은 아닙니다. 6.3의 신호등 칸 끌기 단언은 이미 있던 동작을 단언합니다.
- shell-29 비고: 원본과 다르게 둔 분기(Welcome의 프로젝트가 열린 목록에 없을 때)를 기능표 비고에 한 줄 더했습니다(묶음 shell-a 6절).
- shell-99: 검사는 UI intent 루프가 부르는 같은 `apply_shell_intent`를 직접 부릅니다. 루프에서 이 함수까지 가는 것은 shell-51·71·72 실제 App 검사(실제 frame 입력 → runtime 상태 변화)가 간접으로 보여 줍니다. 바꾸지 않았습니다.
- 마지막 확인 항목(기능표 24행만 바뀜, 검사 이름 실재, 주석·`#[allow]`·하드코딩 문구 없음 등): 이번 수정 뒤에도 같습니다. 이번 수정은 사용자 문구를 더하지 않았습니다.

### 6.5 실행한 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-shell`을 붙였습니다.

| 명령(요지) | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과(경고는 기존 `tests/workbench.rs` 2394 `unused_mut`, vendored·editor deprecated뿐) |
| UI `cargo test --features native-host,inspection --test workbench -- 탭_제목과_dirty 탭_클릭은 탭은_미리보기 제목줄_글자는 탭은_제목_앞에 --test-threads=2` | 5 passed |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2`(전체) | 70 passed |
| UI `cargo test --no-fail-fast --features native-host,inspection --tests -- --skip snippet_ --skip 설치된_monaco의 --test-threads=2` | lib 382 + 통합 검사 512 = 894 passed, 0 failed(snippet 원본 대조 검사는 worktree에 node_modules가 없어 제외, 메인 게이트) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(경고는 remote-web 기존 미사용 필드·메서드뿐) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `zen.rs` 543, `fixture_with_emmet_peek`, vendored deprecated 등) |
| 앱 `cargo test --lib -- tab_drag_tests tab_menu_tests tab_boundary_tests shell_layout_tests project_rail_tests auxiliary_window_tests window_state welcome::tests problems::tests string_audit --test-threads=2`(휴지통 검사 3개 `--skip`) | 106 passed |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 처음 `workbench.rs` 8236 한 곳(줄바꿈) 차이 → Edit로 고친 뒤 통과 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |
