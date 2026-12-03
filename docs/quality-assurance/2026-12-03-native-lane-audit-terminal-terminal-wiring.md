# 2026-12-03 native lane audit-terminal 1/2: terminal-wiring

- lane: `audit-terminal`(worktree `TAIDE-lanes/audit-terminal`, 브랜치 `lane/audit-terminal`)
- 대상 ID: `terminal-agent-10`(재감사 판정 missing), `terminal-agent-74`(재감사 판정 unwired)
- 재감사 근거: `2026-12-03-native-gate-b1-matrix-audit.md` 4절, 원자료 `2026-12-03-native-gate-b1-matrix-audit.json`의 두 행 항목(implementation, reach, tests, reason)을 작업 전에 읽었습니다.

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사 |
| --- | --- | --- | --- |
| terminal-agent-10 | missing | 구현·연결 + 검사 추가 | `terminal_scrollbar::tests::state는_xterm_scrollbar_state의_needed_크기_위치_트랙_클릭_끌기_값을_보존한다`, `terminal_scrollbar::tests::paint는_scroll_후_500ms와_hover_drag동안_보이고_100ms_800ms로_나타나고_사라진다`(`src/terminal_scrollbar.rs`), `terminal_surface::tests::scrollbar_pointer는_thumb_끌기와_트랙_클릭을_스크롤_위치로_적용하고_선택_mouse_alt_scrollback0을_보존한다`, `terminal_surface::tests::mouse_capture는_scrollbar_primary_press와_그_release를_pty로_보내지_않고_secondary와_본문은_보낸다`, `terminal_surface::tests::scrollbar_slider는_보이는_동안_ruler_위에_사라지는_동안_ruler_아래에_그린다`(`src/terminal_surface.rs`, 7절 수정에서 추가), `scrollbar는_실제_views에서_hover로_보이고_thumb_끌기와_트랙_클릭으로_보이는_행을_옮긴다`(`tests/terminal-host.rs`) |
| terminal-agent-74 | unwired | 제품 경로 연결 + 실제 App 검사 추가 | `application::terminal_agent_tests::실제_app_닫힌_프로젝트의_대기_diff는_reconcile_주기_안에_tab_closed로_풀리고_열린_프로젝트는_남는다`(`src/application-terminal-agent-tests.rs`) |

## 2. terminal-agent-74 닫힌 프로젝트의 대기 요청 정리 루프

### 2.1 원본 동작 근거

- `src-tauri/src/lib.rs` 1068~1075: setup 이 `TaskSupervisor`에 이름 `ide-reconcile` 작업을 띄우고, `tokio::time::interval(IDE_RECONCILE_INTERVAL_MS)` 매 tick 마다 `domain::ide::commands::reconcile_stale_pending`을 부릅니다. 같은 setup 의 `agent-poll`(1077~)과 같은 형태입니다.
- `src-tauri/src/domain/ide/types.rs` 8: `IDE_RECONCILE_INTERVAL_MS = 1_000`.
- `src-tauri/src/domain/ide/commands.rs` 81~88: IDE 서버가 실행 중이 아니면 바로 반환하고, 열린 프로젝트 id 집합으로 `IdeStore::resolve_pending_for_missing_projects`를 부릅니다.
- `crates/taide-ide/src/store.rs` 233~243: 열린 프로젝트에 없는 대기 diff 를 꺼내 `IdeDiffOutcome::TabClosed`로 응답합니다.

### 2.2 구현

- `native/taide-native-app/src/application-ports.rs`: `IDE_RECONCILE_TASK = "ide-reconcile"`, `IDE_RECONCILE_INTERVAL = 1_000ms`, `start_ide_reconcile(services)`. 기존 `start_agent_poll`과 같은 형태(이름 있는 supervisor 작업 + `tokio::time::interval` 루프)로 매 tick `crate::ide_server::reconcile_stale_pending(&services)`를 부릅니다. 상수는 원본도 src-tauri 안(`types.rs`)에 있어 공유 crate 가 아니라 앱 파일에 두었습니다.
- `native/taide-native-app/src/application.rs`(공용 파일, 한 줄 추가): `NativeApplication::new` 끝의 `start_agent_poll` 다음에 `start_ide_reconcile`.
- 실제 앱 경로: `main.rs` → `NativeApplication::new` → `application_ports::start_ide_reconcile` → supervisor 작업 `ide-reconcile` → `ide_server::reconcile_stale_pending` → `IdeStore::resolve_pending_for_missing_projects`. 종료는 기존 `on_exit`의 supervisor 종료가 회수합니다(agent poll 과 같음).

### 2.3 검사

`application::terminal_agent_tests::실제_app_닫힌_프로젝트의_대기_diff는_reconcile_주기_안에_tab_closed로_풀리고_열린_프로젝트는_남는다`(macOS 실제 App):

1. 프로젝트 둘(kept, closed)로 실제 App 을 띄우고 IDE store 를 실행 상태로 둡니다(`mark_started`, 임시 디렉터리, 사용자 홈 lockfile 없음).
2. 실제 IDE `openDiff` 도구(`ide_tools::dispatch`, App 의 `application_ports.ide.actions`)로 두 프로젝트에 diff 를 요청하고 두 ClaudeDiff 탭이 열릴 때까지 프레임을 돌립니다.
3. 실제 닫기 경로 `close_project(closed)`로 프로젝트를 닫고, 상태에서 사라진 시점부터 closed 쪽 `openDiff` 응답이 올 때까지의 시간이 `IDE_RECONCILE_INTERVAL * 5`(7절 수정 전에는 `* 2`) 이하이고 응답이 `TabClosed` 문구인지 단언합니다.
4. 그 뒤 두 주기 동안 kept 쪽 요청은 응답되지 않음을 단언하고, `start_ide_reconcile`를 다시 불러도 supervisor 등록 수가 늘지 않음(이름 있는 작업 1개)을 단언합니다.

실패 먼저 확인: `application.rs`의 호출을 넣기 전에 같은 검사를 실행해 `phase=closed diff answered`(10초)에서 실패했고(프로젝트 닫기만으로는 대기 diff 가 풀리지 않음을 확인), 호출을 넣은 뒤 통과했습니다.

## 3. terminal-agent-10 터미널 스크롤바(끌 수 있는 thumb)

### 3.1 원본 동작 근거

- TS `src/features/terminal/terminal-view.tsx` 263~277: `overviewRuler: { width: OVERVIEW_RULER_WIDTH_PX }`(14), `smoothScrollDuration: 0`. `src/shared/lib/xterm-theme.ts`는 scrollbar slider 색을 지정하지 않습니다.
- xterm 6.0.0(`node_modules/@xterm/xterm/src`)
    - `browser/Viewport.ts`: `SmoothScrollableElement`(vertical `Auto`, horizontal `Hidden`, `useShadows: false`), `verticalScrollbarSize = overviewRuler.width`(14). `_sync`: `height = canvas css 높이`, `scrollHeight = cell 높이 × buffer.lines.length`, `scrollTop = ydisp × cell 높이`. `_handleScroll`: `newRow = Math.round(scrollTop / cell 높이)`, 차이만큼 `scrollLines`.
    - `vs/base/browser/ui/scrollbar/scrollbarState.ts`: `MINIMUM_SLIDER_SIZE = 20`, needed = `scrollSize > 0 && scrollSize > visibleSize`, slider 크기 `round(max(20, floor(visible × visible / scroll)))`, ratio `(visible - slider) / (scroll - visible)`, 위치 `round(scrollTop × ratio)`, 트랙 클릭 `getDesiredScrollPositionFromOffset`(thumb 중심을 포인터로), 끌기 `getDesiredScrollPositionFromDelta`, 세 setter 는 `Math.round`.
    - `abstractScrollbar.ts`: 트랙 pointerdown 은 (`scrollByPage` 기본 false) offset 으로 바로 이동하고, 왼쪽 버튼이면 이동한 뒤의 상태로 slider 끌기를 시작합니다. slider pointerdown 은 왼쪽 버튼만 끌기를 시작합니다. 끌기는 시작 상태 복제 + 포인터 y 차이로 계산하고, Windows 에서만 가로로 140px 이상 벗어나면 시작 위치로 되돌립니다. 왼쪽 버튼 pointerdown 에서 `preventDefault` 하므로 그 누름은 xterm 의 mousedown(선택·mouse report)으로 가지 않습니다(`CoreBrowserTerminal.ts` 779~803 의 mousedown 처리).
    - `verticalScrollbar.ts`: slider left `floor((14 - 14) / 2) = 0`, 폭 14, 막대 dom 은 right 0 top 0, 높이 = visible.
    - `scrollableElement.ts`: `HIDE_TIMEOUT = 500`. 스크롤 상태(높이·scrollHeight·scrollTop) 변화마다 reveal 후 포인터가 밖이고 끌기 중이 아니면 500ms 뒤 hide. mouseover 는 reveal, mouseleave 는 끌기 중이 아니면 hide, 끌기 시작은 reveal, 끌기 끝은 포인터가 밖이면 hide.
    - `scrollbarVisibilityController.ts`: needed 가 아니면 fade 없이 숨김, 보일 조건이 꺼지면 fade 로 숨김.
    - `css/xterm.css` 237~253: `.visible` opacity 1 `transition 100ms linear` + `z-index: 11`, `.invisible` opacity 0 `pointer-events: none`(z-index 없음), `.invisible.fade` `800ms linear`. 209~215: overview ruler canvas 는 `z-index: 8`, `pointer-events: none`, top·right 0. 겹침 순서는 7절(수정)에서 바로잡았습니다: 보이는 동안 slider 가 ruler 위, 사라지는 fade 동안 ruler 가 위이고, 입력은 어느 때나 scrollbar 가 받습니다.
    - `browser/services/ThemeService.ts` 108~110 + `common/Color.ts` `opacity`: slider 색은 테마 foreground 에 opacity 0.2/0.4(hover)/0.5(active) → alpha `round(op × 255)` = 51/102/128.
- 원본 대조 oracle: `docs/utils/2026-12-03-xterm-scrollbar-state-oracle.mjs`가 node_modules 의 원본 `scrollbarState.ts`를 bun 으로 읽어 `native/taide-native-app/tests/fixtures/xterm-scrollbar-oracle.rs`(geometry 16건, 트랙 클릭 8건, 끌기 8건)를 만듭니다.

### 3.2 구현

- 새 모듈 `native/taide-native-app/src/terminal_scrollbar.rs`(`lib.rs` 모듈 목록에 정렬 위치 한 줄 추가)
    - `State`: `ScrollbarState` 계산(반올림 포함)을 옮긴 것. `Bar`: 오른쪽 14px 트랙과 slider 사각형. `track()`: needed 일 때의 트랙.
    - `pointer()`: 트랙·slider 누름과 진행 중인 끌기. 왼쪽 버튼 slider 누름은 끌기 시작, 트랙 누름은 모든 버튼에서 offset 이동 후 왼쪽 버튼이면 이동한 상태로 끌기 시작. 끌기는 포인터 이동이 있는 frame 에만 적용하고, 버튼을 떼면 끝납니다.
    - `paint()`: 보일 조건(needed 이고 포인터가 터미널 위·끌기 중·스크롤 상태 변화 뒤 500ms), fade(100ms 나타남, 800ms 사라짐, needed 가 아니면 즉시), slider 색(foreground alpha 51, slider hover 102, 끌기 중 128). 숨김 예정 시각까지 repaint 를 예약합니다.
- `native/taide-native-app/src/terminal_surface.rs`
    - `Wheel::scroll_top`·`Wheel::scroll_to`: 기존 `Wheel::apply`의 위치 계산(유효한 wheel 위치가 있으면 그 pixel, 없으면 행 위치, clamp 와 `round` 행 변환)을 꺼내 wheel 과 scrollbar 가 같은 scrollTop 상태를 씁니다(xterm 의 단일 `Scrollable`). 끌기 결과는 이 기존 스크롤 입력 경로(`view.offset` + wheel 위치)로 적용됩니다.
    - 그리기: (7절 수정 뒤) `paint()`에서 커서 다음에 shape 자리 하나를 예약하고 ruler 를 그린 뒤 `terminal_scrollbar::paint`를 부릅니다. 보이는 slider 는 ruler 위에 더하고, 사라지는 fade 중의 slider 는 예약한 자리(ruler 아래)에 넣습니다. 입력: `show_staged`의 그리기 단계(`stage.paint` 안, 장애 경계)에서 `select_pointer` 앞에 `scroll_pointer`를 같은 snapshot 으로 부릅니다.
    - `select_pointer`: scrollbar 가 그 frame 의 포인터를 소유하면 선택·클릭 계수를 하지 않습니다.
    - mouse report: `WheelTarget.scrollbar`(전역 좌표 트랙)와 `View::register_scrollbar`, `capture_mouse`에서 트랙 위 왼쪽 버튼 누름을 PTY 보고 후보에서 뺍니다(그 release 도 기존 규칙상 보고되지 않음). 오른쪽·가운데 버튼은 원본처럼 보고합니다.
    - `remount_painted`: scrollbar 상태도 초기화합니다(끌기·스크롤 위치 초기화와 같은 범위).
- 작은 결정(원본에 가장 가까운 안)
    - 포커스: 누름은 기존 터미널 response 위에서 처리되므로 scrollbar 누름도 터미널 포커스를 얻습니다. 원본(WKWebView)에서 왼쪽 버튼 pointerdown `preventDefault` 뒤 포커스가 옮겨지는지는 브라우저 기본 동작이라 코드로 확정하지 못했습니다(실기 항목).
    - 오른쪽 버튼 트랙 누름: 원본은 이동 후 Radix context menu trigger 가 contextmenu 를 받습니다. native 도 이동 뒤 기존 메뉴 경로가 그대로 열립니다.
    - ratio 가 0 이 되는 경우(`visible == slider`, 0/0)의 원본 NaN 은 재현하지 않고 `scroll_to`가 NaN 을 무시합니다.
    - fade 는 CSS transition 을 선형 보간으로 옮겼고, 반대 방향 전환 때 CSS 의 reversing shortening 은 재현하지 않았습니다(현재 불투명도에서 전체 시간).
    - Windows 140px 되돌림은 `cfg!(windows)` 분기로 넣었으나 macOS 검사에서는 실행되지 않습니다.

### 3.3 검사

- `terminal_scrollbar::tests::state는_…`: oracle 32건과 같은 needed·slider 크기·위치·트랙 높이·트랙 클릭·끌기 값.
- `terminal_scrollbar::tests::paint는_…`: 첫 상태 변화 뒤 0ms 0, 50ms 절반, 100ms 전부, 500ms 에서 사라지기 시작해 400ms 뒤 절반, 800ms 뒤 없음. history 0 은 hover 여도 없음. hover 동안 계속 보임, slider hover alpha 102, 끌기 중 포인터가 떠나도 alpha 128, 끌기가 끝나면 사라지기 시작.
- `terminal_surface::tests::scrollbar_pointer는_…`: 실제 `View`·`select_pointer`·`paint` 경로에서 rows 4·history 8·cell 16 일 때 bottom slider top 43·높이 21, thumb 를 20px 올리면 offset 4·slider top 23(원본 식: `round((43-20)/0.3359375)=68`, `round(68/16)=4`), 선택 없음, core display offset 0 유지. 트랙 y 60 누름은 바닥으로 이동 후 끌기로 맨 위(offset 8, slider top 0). 오른쪽 버튼 트랙 누름은 이동만 하고 끌기를 시작하지 않음. 본문 누름은 여전히 선택을 만듦. mouse mode(1000)에서도 끌기 동작. alt screen 과 scrollback 0 에서는 slider 가 없고 그 자리 누름은 터미널로 감.
- `terminal_surface::tests::mouse_capture는_…`: mouse mode 에서 트랙 위 왼쪽 버튼 누름·뗌은 보고 0건, 오른쪽 버튼 누름·뗌과 본문 왼쪽 누름은 보고됨.
- `terminal-host` `scrollbar는_실제_views에서_…`: 실제 PTY(LINES fixture, history 128)와 `Views::raw_input`/`Views::show`로 hover 시 slider 1개가 바닥에 그려지고, thumb 를 트랙 위로 끌면 첫 행이 가장 오래된 history 행이 되고 slider top 이 화면 top, 트랙 아래쪽 누름은 바닥으로 돌아가 첫 행이 최신 화면 행이 됩니다.
- 변형 확인: (1) `select_pointer`의 소유 검사 제거 → `scrollbar_pointer는_…`이 선택 단언에서 실패, (2) `capture_mouse` 제외 조건 무력화 → `mouse_capture는_…` 실패, (3) `MINIMUM_SLIDER_SIZE`를 10 으로 → oracle 검사 실패. 세 변형 모두 되돌렸습니다.

## 4. 검증 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-terminal`, manifest 는 `native/taide-native-app/Cargo.toml`입니다.

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-12-03-xterm-scrollbar-state-oracle.mjs` | 종료 0, `tests/fixtures/xterm-scrollbar-oracle.rs` 생성(32건) |
| `cargo test --quiet --lib -- 실제_app_닫힌_프로젝트의_대기_diff는 --test-threads=2` (연결 전) | 1 failed(`phase=closed diff answered`, 10초) |
| 같은 명령 (`application.rs` 연결 뒤) | 1 passed(3.32s) |
| `cargo test --quiet --lib -- terminal_scrollbar:: --test-threads=2` | 2 passed |
| `cargo test --quiet --lib -- terminal_surface:: terminal_scrollbar:: terminal_ruler:: terminal_input --test-threads=2` | 47 passed |
| 변형 3건을 넣은 `cargo test --quiet --lib -- scrollbar_pointer는 mouse_capture는_scrollbar terminal_scrollbar::tests::state는 --test-threads=2` | 3 failed(의도), 변형은 되돌림 |
| `cargo test --quiet --test terminal-host -- scrollbar는_실제_views에서 --test-threads=2` | 첫 실행은 검사 작성 오류로 실패(살아 있는 LINES fixture 에 `wait_dispatch`를 기다림, 시간 초과) → core 행 polling 으로 고친 뒤 1 passed |
| `cargo fmt -- --check` | 바꾼 4개 파일만 차이 → `cargo fmt` 적용 → 다시 `--check` 통과 |
| `cargo check --quiet --all-targets` | 종료 0, 바꾼 파일의 경고 없음(남은 경고는 기존 vendor·`zen.rs`·`preview_*` 등) |
| `cargo build --quiet --example native-lsp-mock` | 종료 0 |
| `cargo test --quiet --lib -- application::ide_selection_tests terminal_ agent_hooks ide_server ide_tools remote_agents status_ide application_ports claude_history ide_sync string_audit --test-threads=2` + 휴지통 검사 3개 `--skip` | 104 passed |
| `cargo test --quiet --test terminal-host -- --test-threads=2` | 56 passed |

- UI crate·`taide-model`·공유 crate 는 바꾸지 않아 remote-web wasm 확인과 UI 검사는 실행하지 않았습니다.
- 사용자 문구를 추가하지 않았습니다(`string_audit`도 위 104건에 포함되어 통과).
- 필터 없는 앱 전체 검사는 실행하지 않았습니다(메인 병합 게이트).

## 5. 남은 범위

- 사용자 실기로만 확인할 수 있는 것: 실제 OS 창에서의 slider 픽셀·fade 체감, WKWebView 원본과의 scrollbar 누름 포커스 차이, 보조 창에서의 실제 끌기.
- Windows 140px 되돌림 경로는 macOS 에서 실행되지 않아 자동 검사가 없습니다.

## 6. 바꾼 파일과 문서 차이

- 코드: `native/taide-native-app/src/application-ports.rs`, `src/application.rs`(공용, 한 줄), `src/lib.rs`(공용, 모듈 한 줄), `src/terminal_scrollbar.rs`(새 파일), `src/terminal_surface.rs`, `src/application-terminal-agent-tests.rs`, `tests/terminal-host.rs`, `tests/fixtures/xterm-scrollbar-oracle.rs`(생성물).
- 문서: 이 QA, `docs/utils/2026-12-03-xterm-scrollbar-state-oracle.mjs`, 기능표 두 행, 영역 문서 `13-remaining-terminal-agent.md` 1.2 절 아래 갱신 한 줄.
- 문서와 코드 차이: 영역 문서 13 에는 10·74 행 절이 없어(2026-11-04 기준 둘 다 complete) 1.2 표 아래에 갱신 한 줄을 붙였습니다. 기능표 두 행 비고의 앞 문장(배치 13 일반 문구)은 지시대로 그대로 두고 끝의 재감사 문장만 바꿨습니다.
- 재감사 사유 확인: 74 는 원자료 reason 대로 프로젝트 닫기(`close_project` → `Command::CloseProject` → `project_actions::project_close`)만으로는 대기 diff 가 풀리지 않음을 연결 전 실패로 확인했습니다.

## 7. 수정(audit-terminal lane 리뷰 반영, 2026-12-03)

### 7.1 차단: terminal-agent-10 slider 와 overview ruler 의 겹침 순서

리뷰 지적이 맞았습니다. 처음 작업은 `xterm.css` 209~215 의 ruler `z-index: 8`만 보고 237~245 의 `.visible { z-index: 11 }`을 놓쳐 반대 결론(ruler 가 위)을 3.1 절과 기능표 비고에 적었고, 이 순서를 단언하는 검사도 없었습니다.

원본 확인(메인 저장소 `node_modules/@xterm/xterm`, 읽기만):

- DOM: `CoreBrowserTerminal.ts` 416~438 이 `.xterm` 아래에 `.xterm-viewport`와 `.xterm-screen`을 두고, `OverviewRulerRenderer.ts` 63~65 가 ruler canvas 를 `.xterm-viewport` 앞(같은 부모 `.xterm`)에 넣습니다. `Viewport.ts` 52~76 은 `SmoothScrollableElement`(`.xterm-scrollable-element`, `scrollableElement.ts` 229~231 에서 `position: relative`, z-index 없음)를 같은 `.xterm`에 붙이고, scrollbar 막대(`abstractScrollbar.ts` 66·75, `position: absolute`)는 그 안의 자식입니다.
- `.xterm`(xterm.css 38~44)은 `position: relative`이고 z-index 가 없어 stacking context 를 만들지 않습니다. `.xterm-scrollable-element`도 마찬가지입니다. 따라서 ruler(z 8)와 scrollbar 막대는 같은 stacking context 에서 z-index 로 비교됩니다. TAIDE `src/shared/styles/global.css`의 xterm 규칙은 448(`textarea.xterm-helper-textarea`)·455(`.xterm-viewport`)뿐이라 이 순서를 바꾸지 않습니다.
- `scrollbarVisibilityController.ts` 98~117: 보일 때 class `visible scrollbar vertical`(z 11, opacity 0→1 100ms), 숨길 때 `invisible scrollbar vertical fade`(z-index 없음, opacity 1→0 800ms). needed 가 아니면 `fade` 없이 즉시 숨김.
- 결론: 보이는 동안(나타나는 fade 포함) slider 가 ruler 위, 사라지는 fade 동안 ruler 가 slider 위.

수정(`native/taide-native-app`):

- `src/terminal_surface.rs` `paint()`: 커서 다음에 `ui.painter().add(Shape::Noop)`로 ruler 아래 자리를 예약하고, `terminal_ruler::paint`를 먼저 부른 뒤 `terminal_scrollbar::paint`를 부릅니다. ruler 결과는 scrollbar 상태 갱신 뒤에 돌려줘 이전처럼 ruler 오류가 있어도 scrollbar 상태는 갱신됩니다. 예약 자리 + `Painter::set` 방식은 기존 `navigation-icons.rs`·UI `shell.rs`·`ui-button.rs`와 같은 패턴입니다.
- `src/terminal_scrollbar.rs` `paint()`: 인자 `below_ruler: ShapeIdx` 추가. `Fade.is_shown`(원본 `_isVisible`, class `visible` 여부)이면 `painter.add`로 ruler 위에, 아니면(사라지는 fade) `painter.set(below_ruler, …)`로 ruler 아래에 넣습니다. 색·clip·크기 계산은 그대로입니다. 단위 검사 `paint는_…`는 새 인자에 맞춰 예약 자리를 만들어 부르도록만 바꿨습니다(단언 불변).
- 작은 차이(원본에 가장 가까운 안): 원본 `_reveal`은 class 교체를 0ms timer 뒤에 하므로 나타나는 첫 순간 한 frame 정도 z-index 가 늦게 바뀔 수 있으나, native 는 보이기 시작한 frame 부터 위에 그립니다(그 frame 의 opacity 는 0 이라 그려지지 않음).

검사 `terminal_surface::tests::scrollbar_slider는_보이는_동안_ruler_위에_사라지는_동안_ruler_아래에_그린다`:

- COLUMNS 12 × ROWS 4, history 8 core 에 command 색(success)을 설정하고 OSC 133 A/C/D;0 뒤 6줄을 넣어 history 가 있고 ruler 에 흰 border 와 success zone 이 그려지는 상태를 만듭니다.
- 실제 `paint`를 0.2 초 간격 frame 으로 부르고, 오른쪽 14px 띠의 rect shape 를 그려진 순서대로 ruler(흰색·success 색)와 slider(폭 14)로 분류합니다.
- 포인터를 터미널 위로 → `[ruler, ruler, slider]`. `PointerGone` 뒤(egui 는 `interact_pos`를 다음 frame 에 지우므로 그 다음 frame 부터) fade 중 두 frame 은 `[slider, ruler, ruler]`. 다시 포인터를 올리면 나타나는 fade 중에도 `[ruler, ruler, slider]`.
- 실패 먼저: 수정 전 코드에서 첫 단언 `["slider", "ruler", "ruler"] != ["ruler", "ruler", "slider"]`로 실패했습니다. 변형(사라지는 slider 도 `painter.add`로 위에 더함 = 리뷰가 제안한 "ruler 뒤에 항상 slider" 최소안)에서 fade 단언 `["ruler", "ruler", "slider"] != ["slider", "ruler", "ruler"]`로 실패하는 것을 확인하고 되돌렸습니다.
- 첫 작성 때 `PointerGone` frame 에서 바로 fade 를 기대해 실패했습니다. 원인은 egui `input_state/mod.rs` 1238~1244(`PointerGone`은 `latest_pos`만 지우고 `interact_pos`는 다음 frame 에 지움)와 `Context::rect_contains_pointer`(3796~, `interact_pos` 사용)이고, 검사 frame 순서를 egui 동작에 맞췄습니다(구현 변경 없음).

### 7.2 비차단: terminal-agent-74 시간 상한

`실제_app_닫힌_프로젝트의_대기_diff는_…`의 벽시계 상한을 `IDE_RECONCILE_INTERVAL * 2`(2초)에서 `IDE_RECONCILE_INTERVAL * RECONCILE_DEADLINE_INTERVALS`(5, 5초)로 늘렸습니다. 병합 게이트처럼 다른 App 검사가 tokio 런타임·CPU 를 나눠 쓸 때의 간헐 실패를 줄이기 위함입니다. 단언의 뜻(주기 루프가 풀어 줌)은 그대로입니다: 연결 전에는 `step_until`의 10초 `DEADLINE`에서 실패했고, 5초는 여전히 그보다 짧아 일반 시간 초과와 구분됩니다. 원본 주기(1000ms)와 구현은 바꾸지 않았습니다.

### 7.3 리뷰의 나머지 지적 확인

- "변형 확인을 읽어서만 확인, 통과 수치 재확인 못함": 이번 수정에서 관련 검사를 다시 실행했습니다(7.4). 처음 작업의 변형 3건 가운데 `MINIMUM_SLIDER_SIZE`·`select_pointer` 소유 검사·`capture_mouse` 제외는 현재 코드에 원래 값으로 있고, 아래 실행에서 해당 검사가 통과했습니다.
- scrollbar 누름 포커스 차이·Windows 140px 분기를 자동 검사 밖으로 둔 것은 리뷰도 과장이 아니라고 보았고 그대로 둡니다.

### 7.4 검증(이번 수정)

모든 cargo 명령은 `--manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-terminal`입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --lib -- scrollbar_slider는 --test-threads=2` (수정 전) | 1 failed(의도: 보이는 slider 가 ruler 아래) |
| `cargo test --quiet --lib -- scrollbar terminal_ruler:: --test-threads=2` (수정 뒤, 검사 frame 순서 고치기 전) | 6 passed, 1 failed(`PointerGone` frame 가정 오류, 7.1 마지막 항목) |
| 같은 명령(검사 frame 순서 고친 뒤) | 7 passed |
| 변형(사라지는 slider 도 위에)으로 `-- scrollbar_slider는` | 1 failed(의도), 되돌림 |
| `cargo fmt -- --check` | 한 곳 차이(내 검사 줄바꿈) → 고친 뒤 통과 |
| `cargo test --quiet --lib -- terminal_surface:: terminal_scrollbar:: terminal_ruler:: terminal_input 실제_app_닫힌_프로젝트의_대기_diff는 --test-threads=2` | 53 passed(3.28s) |
| `cargo check --quiet --all-targets` | 종료 0, 기존 경고만(vendor·`editor-code-actions` `is_applying`·`zen`·`inlay-hints`) |
| `cargo test --quiet --test terminal-host -- --test-threads=2` | 57 passed |
| `cargo test --quiet --lib -- string_audit --test-threads=2` | 2 passed |
| `cargo test --quiet --lib -- key_encoding은 scrollbar terminal_ruler:: --test-threads=2`(마지막 상태 재확인) | 8 passed |

- UI crate·`taide-model`은 바꾸지 않아 remote-web wasm 확인은 실행하지 않았습니다. 사용자 문구는 추가하지 않았습니다.
- 바꾼 파일(이번 수정): `src/terminal_surface.rs`(`paint` 호출 순서, 검사 1개 추가, keyboard oracle 검사 확장 — tests QA 7절), `src/terminal_scrollbar.rs`(`paint` 인자·배치, 단위 검사 호출부), `src/application-terminal-agent-tests.rs`(시간 상한), 기능표 terminal-agent-10 비고.
