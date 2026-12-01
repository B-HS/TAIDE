# boundary-2 lane 4/4 root-overlays-verdict: 루트 경계의 셸 밖 UI, 최종 조사 표와 판정 (shell-12, commands-ui-82)

> 작성일: 2026-12-01 · lane `lane/boundary-2`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-2`) · 근거: 메인 채택 결정(2026-12-01 사용자 결정 4번 "원본 범위 전체", `docs/acknowledge/2026-12-01-native-user-decisions.md`) 범위 5와 마무리, 앞 묶음 QA `2026-12-01-native-lane-boundary-2-tab-contents-a.md`·`-tab-contents-b.md`·`-area-panels.md`, `2026-11-30-native-lane-boundary-root-boundary.md`(3.4절, 6절 1, 8.3절)

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 판정은 두 행 모두 partial입니다(7절).
- 이 묶음에서 끝낸 것
    - 범위 5 (가): 창의 루트 경계가 fallback(잡은 pass 포함)인 동안 그 창의 셸 밖 앱 UI(명령 팔레트, 키바인딩 편집기, 사용량 상세, 탐색기 삭제·탭 닫기·경로로 열기·프로젝트 표시·그룹·그룹 삭제 대화상자, toast, 상태 오류 배너, zen hint, 파일 drop overlay, git 파일 이력 drawer)를 그리지 않고, 창 단축키(창 keymap capture, 창 키 라우팅과 키바인딩 편집기 관찰, zen Escape)와 파일 drop을 처리하지 않습니다. 재시도 뒤 다시 그리고 처리합니다. 루트 fallback 동안 셸은 오버레이가 열려 있어도 활성이라 재시도를 누를 수 있습니다.
    - 루트 fallback이 그 창 대화상자·drawer를 가리면 닫힘 전환(exit transition) 없이 바로 사라집니다(`ui_dialog::unmount_undrawn`). 원본은 App unmount로 대화상자가 애니메이션 없이 사라지고, 이전 코드는 전환 동안 마지막 그림을 fallback 위에 다시 칠하고 modal layer를 잡아 재시도 클릭을 막았습니다(5절 검사 5가 찾은 결함).
    - 범위 5 (나): 위 UI의 그리기 panic도 그 창의 루트 fallback이 됩니다. 새 API `error_boundary::catch_outside`가 잡은 panic을 루트 경계 instance(`Region::App`, 창별 instance)의 실패로 기록하고, 그 pass를 버려 같은 frame 다음 pass부터 루트 fallback을 그립니다. 각 UI의 그리기 결과(선택·저장·닫기·명령·toast 동작)는 그리기가 끝났을 때만 반영합니다.
    - 범위 1 일부: 검색 편집기 탭의 지연 아이콘 채우기를 pane 경계 안으로 옮겼습니다(area-panels QA 7절 1의 끝 문장).
    - 실기 유발 수단에 `errorBoundary.app`(열린 명령 팔레트 그리기)을 더했습니다(9절).
    - 최종 조사 표(3절), 남은 `uncaught` 목록과 이유(3.2), 경계 안에 넣지 못한 지점 표(7.1).
- 남긴 것(7절): 범위 1의 Diff·ClaudeDiff 탭 내용과 git 파일 이력의 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 그리기 단계 밖 chrome. 모두 그리기 단계가 섞여 있어 complete를 막습니다.

## 2. 원본 동작 근거

- `src/main.tsx` 37~49: 루트 `errorBoundary.app`이 `<App />` 전체(셸, 팔레트, 대화상자, toaster, 단축키 handler, 파일 drop listener)를 감쌉니다. 루트가 잡으면 `<App />`이 unmount되어 팔레트·대화상자·toast가 사라지고 App의 단축키·drop listener도 떨어집니다. 재시도는 새 mount입니다(`src/shared/ui/error-boundary.tsx` 32-126). 메인 채택 결정에 따라 native 재시도는 창 다시 적재(commands-ui 결정 1 A)입니다(root-boundary QA 6절 4).
- 경계는 render·lifecycle 오류만 잡습니다. 그래서 native가 대응하는 것은 그리기 단계 panic이고, 입력 처리·tick·host 응답 처리 panic은 앱 종료 뒤 hot-exit 복구입니다(메인 결정).

## 3. 최종 조사 표: 현재 코드 기준 경계 안과 밖

root-boundary QA 3절 형식입니다. 이 묶음에서 바뀐 행에 "(이번)"을 붙였습니다.

### 3.1 셸 자체 렌더(`UI/shell.rs`)

| 영역 | 렌더 중 바꾸는 것 | 감싸는 경계 |
| --- | --- | --- |
| 제목줄, slot tree·slot 헤더·slot 분할 경계, drag 피드백(유령 `tab_icon`·rail drag 유령 아이콘 포함), 아이콘(slot 헤더 root 누락·제목줄 branch)·tooltip 호출(slot 헤더) | egui 상태, intent, 아이콘 캐시(완성 항목만), tooltip Provider(poison 회복), `failure_log` | 루트 `errorBoundary.app` |
| Welcome | 읽기 전용 surfaces, intent | Welcome 영역 경계 |
| (수정, 10절) Activity Bar: rail 틀과 render, 지연 아이콘 채우기(`DeferredIcon::paint` → `rail_icon`), rail tooltip 등록 | 읽기 전용 surfaces, intent, 아이콘 캐시(완성 항목만), tooltip Provider(poison 회복), `failure_log` | ActivityBar 영역 경계(`errorBoundary.sidebar`). 이전 판은 지연 아이콘·tooltip이 경계가 돌려준 뒤 루트 경계 안에서 실행되었는데 표가 영역 경계 소속으로 잘못 적었음 |
| 탭 바, pane tree·pane 분할 경계, pane 안 Welcome·빈 pane 안내, 문제 패널과 그 분할 막대 | egui 상태, 영역 지역 intent, 문제 패널 view 상태·지역 출력 | 프로젝트 편집기 영역 `Region::EditorArea`(메인 `Id::new(slot)`, 보조 창 `Id::new((project, slot))`) |
| 탭 내용 그리기 단계 | 3.3 | pane 편집기 영역 `Region::EditorArea`(instance `Id::new(pane)`, 영역 경계 안쪽) |
| 사이드바 패널 render와 지연 아이콘 | 영역 상태(`ExplorerRegion`), 아이콘 캐시, `failure_log` | `errorBoundary.sidebarPanel`(메인 slot·보조 창) |
| 상태 표시줄 준비와 render | 아이콘 텍스처 cache(완성 값만), 그 pass `status_ready`, 지역 출력 | `errorBoundary.statusBar` |

### 3.2 남은 `error_boundary::uncaught`와 이유(모두 그리기 단계가 아닌 host 작업)

| 호출 | 앱 구현 | 바꾸는 상태 | 단계와 이유 |
| --- | --- | --- | --- |
| `UI/shell.rs` `apply_status_bar` / `discard_status_bar` | `APP/application.rs` | slot 문제 패널 열림, `commands`, `system_usage.detail_open`, `failure_log` | 적용 단계(그리기가 끝났을 때만). 원본에서 경계 밖 store(`app-shell.tsx` 62행)를 바꾸는 host 트랜잭션 |
| `begin_explorer` | `domains/explorer_search.rs` | slot별 보기·탐색기 상태를 영역 상태로 꺼냄, clipboard owner 등록 | 입력 단계. 공유 mount 표의 이동·등록이라 반쯤 끝나면 되돌릴 수 없음 |
| `finish_explorer` / `discard_explorer` | 같은 파일 | 상태 되돌려 넣기, 탐색기 Action·검색 명령, outline reveal의 `EditorStore` 선택, clipboard, tree 조회 / 검색 취소·owner 교체·`remounted` | 적용 단계와 panic 뒤 정리 |
| `finish_editor_area` / `discard_editor_area` | `domains/editor.rs` | 문제 패널 지역 출력 반영 / 출력 폐기와 영역 안 view 새 mount | 적용 단계와 panic 뒤 정리 |
| pane의 `begin_editor_region` → `tab_content` → `finish`/`discard_editor_region` | `domains/editor.rs` | 3.3의 입력·적용 단계(문서·undo·PTY 입력·설정 명령·적재 요청, 변경 보고·focus·keymap 대상) | 입력·적용 단계. 그리기 단계는 각 탭 종류가 pane 경계 안에서 실행. 단 3.3의 "밖" 행(Diff·ClaudeDiff, peek·popup, 텍스트 편집기 chrome)은 그리기가 이 호출 안에 섞여 남아 있음(7.1) |
| (이번) `APP/domains/git.rs` 파일 이력 drawer 안의 diff 본문 `show_surface` | 같은 파일 | 두 side 문서를 `&mut EditorStore`로 갱신하고 편집기 입력·그리기·적용을 한 호출에서 실행 | Diff 탭과 같은 diff 편집기 구성이라 같은 이유로 경계 밖(7.1). drawer의 머리·목록 그리기는 루트 경계 안 |

경계 밖이면서 `uncaught`도 아닌 앱 코드(어느 경계도 감싸지 않아 panic이면 앱 종료): 3.4의 "입력·tick·host" 행, `background_tick`(eframe `logic`의 host 응답·LSP·파일 감시), `finish_frame`의 영속 flush·WKWebView 배치·view state 응답.

### 3.3 `tab_content`의 탭 종류별

| 탭 | 입력 단계(경계 밖) | 그리기 단계 | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| File·Untitled·AppFile 텍스트 편집기 본문 | `EditorStore` 문서·undo·선택·IME, 1회성 요청 | `&EditorStore` 읽기, `ViewWrite`, provider view 상태 | 뷰 상태·표시 cache, 변경 보고·focus·keymap 대상 | 경계 안. panic이면 그 pane view의 찾기·완성·peek·hover·문제 위젯·AI 편집·이름 바꾸기·코드 동작·AI 인라인 제안 세션을 닫음 |
| 텍스트 편집기 peek·popup(peek 내장 편집기, AI 편집, 이름 바꾸기, 코드 동작, 완성, inline suggest toolbar, hover·signature, 정의 링크, 돌려준 이벤트 재처리) | 위젯 안에서 섞임 | 위젯 안에서 섞임(`&mut EditorStore`) | 위젯 안에서 섞임 | 밖(7.1) |
| 텍스트 편집기 chrome(브레드크럼, 읽기 전용·충돌·유니코드 배너, Markdown toolbar·영역·미리보기, 찾기 위젯, context menu, 색 선택기, 링크 hover, Git footer) | `show_document` 안에서 섞임 | 경계 밖에서 그림 | 섞임 | 밖(7.1) |
| Terminal, Settings, AppFile 적재 전·실패 | tab-contents-a QA 3.3 | 경계 안 | 지역 출력 | 경계 안 |
| 미리보기 전 종류, File 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패, 내용 없는 탭 | tab-contents-b QA 3.3 | 경계 안 | 지역 출력 | 경계 안 |
| SearchEditor | mount, 자동 실행 준비 | `Panel::show`, (이번) 지연 아이콘 채우기 | tooltip, 실행 요청, 결과 열기 | 경계 안 |
| Diff·ClaudeDiff | diff 편집기 안에서 섞임 | (경계 없음) | `git_editors`, tooltip | 밖(7.1) |

### 3.4 셸 밖 앱 코드(`APP/application.rs` `show_window`·`finish_frame`, `APP/domains/shell.rs` 보조 창)

| 위치 | 하는 일 | 분류 | 처리 |
| --- | --- | --- | --- |
| `frame_ui` 앞부분 | 미리보기 media tick, IDE 선택·view state·Markdown reconcile, 탐색기 clipboard tick, zen fullscreen, 터미널 view tick, `reconcile_editor_features`, `settings_views.begin_frame` | tick | 경계 밖(앱 종료). 원본도 경계와 무관한 store·effect |
| `show_window` 셸 앞 | 브레드크럼 tick, 터미널 command context, `editor_keymap_targets.retain`, `tooltips.begin_frame`, Welcome 단축키 표 | tick | 경계 밖 |
| (이번) `show_window` 셸 앞 창 keymap capture | 창 단축키·app menu 이벤트를 `keymap_actions`로 | 입력 | 루트가 fallback이면 실행하지 않음 |
| (이번) 셸의 활성 조건 | `is_enabled`·팔레트·키바인딩 편집기 | 입력 | 루트가 fallback이면 항상 활성(재시도 버튼만 그려짐) |
| (이번) zen hint, 파일 drop overlay(메인) | hint 시간 상태, 아이콘 캐시, banner sublayer | 그리기 | `catch_outside(루트)`: fallback 동안 그리지 않음, panic이면 루트 fallback |
| (이번) 놓은 파일 `OpenDroppedPaths` | `submit` | 입력 | 놓은 경로는 매 pass 꺼내고(web view drag 포함) 루트가 그 pass에 보일 때만 제출 |
| (이번) 상태 오류 배너 | 배너 그림, 다시 시도 클릭 | 그리기 → 출력 | `catch_outside`, `Some(Ok(true))`일 때만 `presentation_refresh.retry` |
| 설정 오류 toast 추가, 설정 파일 선택·적재 요청, 터미널 frame 마무리 | 셸 지역 출력 반영 | 적용 | 경계 밖(셸이 끝낸 출력) |
| (이번) 창 키 라우팅(`route_window_keys`)과 키바인딩 편집기 `observe_closed` | `keymap_actions` | 입력 | 루트가 그 pass에 보일 때만 |
| intent·명령·적재·변경 보고 반영, 배너 동작, 삭제 queue, `flush_observations` | host 명령 | 적용 | 경계 밖. 루트가 잡은 pass는 셸 intent가 비어 있고, 재시도 `ReloadWindow`는 이 루프가 실행(`is_enabled` 조건 그대로) |
| (이번) git 파일 이력 drawer | cache 관찰, diff 표시 등록, drawer 그림, 동작 | 그리기 → 출력 | fallback 동안 관찰·그리기 모두 하지 않음. drawer는 `catch_outside`, diff 본문은 `uncaught`(3.2) |
| (이번) 오버레이(overlay 창): 사용량 상세, 키바인딩 편집기(+tooltip), 명령 팔레트, 탐색기 삭제·탭 닫기·경로로 열기·프로젝트 표시·그룹·그룹 삭제 대화상자 | 각 위젯 상태, 결과(닫기·저장·명령·선택·제출) | 그리기 → 출력 | 위젯 그리기마다 `catch_outside`, `Some`일 때만 결과 반영. 팔레트 관찰 요청(파일 색인·workspace symbol)은 그리기 앞 입력 |
| (이번) tooltip frame 마무리(`finish_tooltips`) | 보류 trigger 그림, 안 보인 tooltip 닫기 | 그리기 + 정리 | 루트가 보이면 `catch_outside`, fallback이면 정리만(셸이 trigger를 등록하지 않음) |
| (이번) zen Escape | `SetWindowChrome` | 입력 | 루트가 그 pass에 보일 때만 |
| (이번) toast(메인 `finish_frame`, 보조 창 `show_auxiliary_toasts`) | toast 그림, 동작 기록 | 그리기 → 출력 | 그 창 루트로 `catch_outside`. `None`이면 그 toaster가 그 pass에 기록한 동작을 버림 |
| `finish_frame` 영속 flush, WKWebView 배치, `run_toast_actions`, view state 응답 | host | 적용 | 경계 밖 |

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/error-boundary.rs`
    - `pub fn is_fallback_shown(context, (region, instance))`: 현재 viewport의 그 instance가 fallback인지. 기존 `is_failed(ui, ..)`는 이것을 부릅니다. 내부 `mounted_state`가 `&Ui` 대신 `&egui::Context`를 받게 바꿨습니다(동작 같음).
    - `pub fn catch_outside(context, (region, instance), paint) -> Option<T>`: instance가 fallback이면 `paint`를 실행하지 않고 `None`. 아니면 `capture`(모든 경계와 같은 `catch_unwind`·개발 빌드 stack·`Uncaught` 통과)로 실행하고, panic이면 그 instance 상태에 실패를 기록하고 `request_discard` 뒤 `None`. fallback은 그리지 않습니다(같은 frame 다음 pass에 셸의 `show_instance`가 그림). inspection 빌드에서는 실행 중 그 instance를 가장 안쪽 활성 경계로 두어 `paint_point`가 겨눌 수 있습니다.
- `src/shell.rs`: `pub fn NativeShell::root_boundary()`(= `(Region::App, root_instance())`, `show`도 이것을 씀).
- `src/ui-dialog.rs`: `pub fn unmount_undrawn(context)`. 대화상자 presence plugin(`Presences`)에 그 viewport를 이번 pass의 "unmount" 대상으로 표시하고, `on_end_pass`가 그 pass에 그려지지 않은 대화상자·drawer 기록을 exit 그림(`paint_exit`)·덮개(`cover`)·modal layer 유지(`hold`) 없이 `modal::unmount`로 바로 지웁니다(초점 되돌리기도 하지 않음: fallback alert가 초점을 가져감). 표시가 없는 pass의 동작은 그대로입니다.

### 4.2 앱(`native/taide-native-app`)

- `src/application.rs` `show_window`: 셸 앞 `is_root_failed`(루트 fallback이면 창 keymap capture 생략, 셸 활성), 셸 뒤 `is_root_shown`(그 pass에 루트가 보임, 아니면 `ui_dialog::unmount_undrawn`). zen hint·파일 drop overlay 묶음과 상태 오류 배너를 `catch_outside`로, 놓은 파일 제출·창 키 라우팅·zen Escape를 `is_root_shown` 조건으로 바꿨습니다. `finish_tooltips`(새 private 메서드)가 overlay 창이 아닌 창과 `show_overlays`의 tooltip 마무리를 맡습니다. `finish_frame`의 메인 toast를 `catch_outside`로 그리고 `None`이면 메인 toaster 동작을 버립니다.
- `src/domains/shell.rs`: 사용량 상세, 경로로 열기·프로젝트 표시·그룹·그룹 삭제 대화상자를 `catch_outside`로(결과는 `Some`일 때만 제출). `show_auxiliary_toasts`가 그 창 루트 경계를 받아 같은 처리. 보조 창 루프가 scope를 바꾼 뒤 `root_boundary`를 구해 넘깁니다.
- `src/domains/commands.rs`: 키바인딩 편집기 그리기와 그 tooltip 등록, 명령 팔레트 그리기를 `catch_outside`로. 팔레트가 열려 있으면 그리기 끝에 inspection 주입 지점 `root_paint_point`(검사·inspection 빌드 전용, 실기 변수 `errorBoundary.app` 무장 포함).
- `src/domains/explorer_search.rs`: 탐색기 삭제 확인 그리기를 `catch_outside`로. 검색 편집기 탭의 지연 아이콘 채우기를 `AreaStage` closure 안으로 옮김.
- `src/domains/editor.rs`: 탭 닫기 확인 그리기를 `catch_outside`로. `MANUAL_PAINT_PANIC_VARIABLE` 문서에 `errorBoundary.app`.
- `src/domains/git.rs`: 파일 이력이 루트 fallback이면 관찰·그리기를 하지 않고, drawer를 `catch_outside`로, diff 본문 `show_surface`를 `uncaught`로.

editor-defaults lane의 지점(Go to 결과·읽기 전용 거절·외부 변경 관찰)과 followups-2 lane의 지점(블록 안 use, status-editor 아이콘, `finish_explorer` 오류 기록)은 건드리지 않았습니다. `explorer_search.rs`의 변경은 `show_explorer_search_delete_dialog`(1377행 부근)와 `show_search_editor_tab`(2390행 부근)뿐입니다.

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-2`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --lib --features native-host,inspection`, 앱 `cargo check --lib`(구현 중) | 통과, 경고는 기존 것 |
| UI `cargo test --features native-host,inspection --lib -- --test-threads=2 error_boundary` | 3 통과(새 `catch_outside` 검사 포함) |
| 앱 lib `-- --test-threads=2 루트 root_fallback 셸_panic 팔레트_그리기`(첫 실행) | 13건 중 11 통과, 2 실패: 새 팔레트 검사 2건이 "palette command" 단계 시간 초과. 검사가 명령 제목을 locale 키(`view.toggleSidebar`)로 찾았는데 실제 제목 키는 `keymap.toggleSidebar`(검사 코드 결함). 검사가 `command_registry` label을 쓰게 고친 뒤 |
| 같은 두 검사 재실행 | 2 통과 |
| 앱 `cargo check --lib --features inspection` | 통과, 경고는 기존 것 |
| `cargo fmt -- --check`(UI) | 통과 |
| `cargo fmt -- --check -l`(앱) | 이번에 고친 5개 파일만 차이(새 closure 들여쓰기·줄바꿈). 다른 파일 차이가 없음을 `-l`로 확인한 뒤 `cargo fmt`로 맞췄고, 뒤의 `explorer_search.rs` 한 줄은 Edit로 고침. 다시 `--check -l` 통과 |
| 앱 lib `-- --test-threads=2 editor_boundary_tests tab_boundary_tests error_boundary string_audit file_drop shell_dialogs commands_tests auxiliary_window toast zen git_history file_history close_dialog tab_close system_usage status_error explorer_views_tests`, 휴지통 검사 3개 `--skip` | 102 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음) |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2234 `mut`) |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary -- --test-threads=2` | lib 321, `editor-boundary` 5, `workbench` 55 통과 |
| remote-web `--target wasm32-unknown-unknown --lib`, `--tests --features inspection` | 둘 다 통과(remote-web 소스의 기존 경고만, UI crate 진단 없음). 바뀐 공개 API는 추가뿐(`is_fallback_shown`, `catch_outside`, `NativeShell::root_boundary`) |
| 앱 `cargo check --all-targets`(검색 편집기 아이콘 이동 뒤) | 통과, 경고는 기존 것 |
| 앱 lib `-- --test-threads=2 claude_history_tests search_editor search_panel tab_boundary_tests commands_tests context_menu_tests`, 휴지통 검사 3개 `--skip` | 102 통과, 실패 0 |
| 앱 lib `-- --test-threads=2 keybinding diff_tests git::editor_tests usage window_state explorer_delete tab_close_tests close_tests`, 휴지통 검사 3개 `--skip` | 70 통과, 실패 0 |
| 앱 lib `-- --test-threads=2 열린_대화상자를`(새 검사 5, 첫 실행) | 1 실패: fallback frame에 경로로 열기 대화상자 제목이 그려짐. 원인: `ui_dialog`의 presence plugin이 그려지지 않은 대화상자의 exit transition을 `on_end_pass`에서 마지막 그림으로 다시 칠함(구현 결함, 1절). `unmount_undrawn`을 더한 뒤 |
| 같은 검사 재실행 | 1 통과 |
| `cargo fmt -- --check`(UI, 앱) | 둘 다 통과 |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary -- --test-threads=2` | lib 321, `editor-boundary` 5, `workbench` 55 통과 |
| UI `cargo test --features native-host,inspection --no-fail-fast -- --test-threads=2 --skip snippet_` | lib 318(`snippet_` 3건 제외)과 통합 대상 전부 통과. `snippet-parser` bun oracle 1건만 worktree에 `node_modules`가 없어 실패(모듈을 찾지 못함, 이 변경과 무관, 메인 병합 게이트) |
| remote-web `--target wasm32-unknown-unknown --lib`, `--tests --features inspection`(`ui_dialog` 변경 뒤) | 둘 다 통과(remote-web 소스의 기존 경고만). 추가된 공개 API는 `ui_dialog::unmount_undrawn`뿐 |
| UI `cargo check --all-targets --features native-host,inspection`, 앱 `cargo check --all-targets` | 통과, 경고는 기존 것 |
| 앱 lib `-- --test-threads=2 editor_boundary_tests tab_boundary_tests error_boundary string_audit file_drop shell_dialogs commands_tests auxiliary_window toast explorer_views_tests keybinding usage`, 휴지통 검사 3개 `--skip` | 121 통과, 실패 0(새 App 4건 포함) |

출력 길이를 줄이려 cargo 명령에 `--message-format short`를 붙였습니다(진단 형식만 바뀜). 파이프는 쓰지 않았습니다. 알려진 흔들림 2건(`ai_completion_tests`, `startup_tests`)은 이번 필터에 들어가지 않았습니다. 실행하지 않은 검사: UI `snippet-parser`·`snippet-session` bun oracle(worktree에 `node_modules` 없음, 이 변경과 무관), 앱 전체 테스트(메인 병합 게이트).

새 검사:

1. UI lib `catch_outside는_panic을_그_경계의_실패로_기록해_같은_frame_다음_pass부터_fallback을_그리고_fallback_동안_건너뛰며_uncaught는_전파한다`: 루트 경계 `show_instance` 뒤 `catch_outside`. 첫 frame 결과 `Some`, panic frame은 첫 pass `Shown`·`None` 뒤 같은 frame 둘째 pass `Fallback`이고 `paint`를 실행하지 않음, 다음 frame도 `Fallback`·실행 안 함. `uncaught` 안 panic은 표식 그대로 전파되고 그 instance는 실패로 기록되지 않음.
2. App `실제_app은_팔레트_그리기_panic을_창_전체_fallback으로_바꾸고_그_pass_명령을_버리며_fallback_동안_toast와_단축키를_멈추고_재시도로_복귀한다`(`application-editor-boundary-tests.rs`): 좌우 pane, error toast가 그려진 것을 확인(대조군). Cmd+Shift+P로 팔레트를 열고 "Toggle Sidebar" 행 선택 → `inject_paint_panic(App, Id::NULL)`과 같은 frame에 Enter → 루트 fallback 문구 3개와 창 rect를 덮는 alert, 팔레트 문구·toast 문구 없음, `palette_commands` 비어 있음. 4 frame 동안 Cmd+Shift+P를 눌러도 팔레트 열림 상태 그대로(창 단축키 미처리), 사이드바 접힘 그대로(그 pass 명령 폐기), toast 문구 없음, toast는 상태에 남음. 재시도 → toaster 비움, 팔레트 닫힘, 사이드바 그대로. 대조군: 다시 팔레트로 같은 명령을 고르면 사이드바가 접힘.
3. App `실제_app은_셸_panic의_루트_fallback_동안_열린_팔레트를_그리지_않고_그_입력을_처리하지_않으며_재시도로_닫는다`: 팔레트를 열어 둔 채 `inject_panic(App)`(셸 contents 끝) → 루트 fallback, 팔레트는 열린 상태지만 그려지지 않음. 4 frame 동안 Enter → 팔레트 동작·사이드바 변화 없음. 재시도(팔레트가 열려 있어도 눌림) → 창 다시 적재가 팔레트를 닫고 편집기가 다시 mount.
4. App `실제_app은_루트_fallback_동안_drop_안내와_로드_오류_배너를_그리지_않고_놓은_파일을_처리하지_않으며_재시도_뒤에_복귀한다`(`application-file-drop-tests.rs`): 깨진 설정 JSON으로 상태 오류 배너가 그려진 것을 확인(대조군). `inject_panic(App)` → 루트 문구, 배너 없음. 파일 hover에 drop 안내 없음, 파일을 놓아도 4 frame 동안 "먼저 프로젝트를 여세요" toast 없음(toast 상태 비어 있음). 재시도 → 루트 문구 없음, hover에 drop 안내와 배너가 다시 그려지고, 놓은 파일이 안내 toast를 냄.

5. App `실제_app은_루트_fallback_동안_열린_대화상자를_그리지_않고_재시도의_창_다시_적재로_닫는다`: 경로로 열기 대화상자 제목이 그려진 것을 확인(대조군) → `inject_panic(App)` → 4 frame 동안 Enter를 보내도 루트 fallback, 대화상자 제목 없음(닫힘 전환 그림도 없음), 대화상자 열림 상태 유지(제출 없음). 재시도(대화상자 modal layer가 클릭을 막지 않음) → 창 다시 적재가 대화상자를 닫고 다음 frame에도 그리지 않음.

실제 앱 경로: `main.rs` → `NativeApplication` → `frame_ui` → `show_window`(메인)·`show_auxiliary_windows`(보조 창) → 셸 앞 `is_fallback_shown` → `NativeShell::show`(루트 경계) → 셸 밖 UI의 `catch_outside`(zen hint·drop overlay·배너·파일 이력·`show_overlays`의 각 위젯·tooltip 마무리) → `finish_frame`/`show_auxiliary_toasts`의 toast `catch_outside`. App 검사 2~4가 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 `catch_outside`·`is_fallback_shown`이 없어 검사 1이 컴파일되지 않고, 팔레트 그리기에 주입 지점이 없어 검사 2의 주입이 터지지 않아 루트 fallback 단언에서 실패합니다. 검사 3은 셸 활성 조건이 팔레트가 열리면 거짓이라 재시도 클릭이 닿지 않아 "window reload" 단계에서 실패하고, 그 전에 fallback 중 팔레트 문구가 그려져 `!has_text` 단언에서 실패합니다. 검사 4는 fallback 위에 배너가 그려지고 놓은 파일이 처리되어 실패합니다(코드로 확인, 실행하지 않음). 실제로 실행해 본 실패는 5절 표의 2건입니다: 검사 코드 결함 1건(명령 제목 키), 구현 결함 1건(검사 5가 찾은 대화상자 닫힘 전환 그림, `unmount_undrawn` 전 코드에서 실패를 확인).

성능: panic이 없을 때 더한 비용은 창 pass마다 루트 상태 조회 2번(temp data 읽기), 셸 밖 UI 호출마다 `catch_unwind` 하나(창마다 약 10곳, unwinding이 없으면 비용 없음)입니다. 큰 복제는 없습니다. 같은 frame 반영: 셸 밖 UI의 입력은 지금처럼 각 위젯 그리기 안에서 판정되고 결과 반영만 그리기 뒤라 같은 frame 안에 반영됩니다.

## 6. 원본과 다르게 둔 점(근거)

1. 루트가 잡은 pass에서 이미 반영된 셸 밖 결과: 같은 pass에서 앞 위젯의 그리기가 끝나 결과를 반영한 뒤 뒤 위젯이 panic하면 앞 위젯의 결과(예: 키바인딩 저장 제출)는 남습니다. 각 위젯의 그리기 → 결과 반영은 그 위젯 안에서 끝난 트랜잭션이라 area-panels QA 6절 2·root-boundary QA 6절 3과 같은 규칙입니다. 원본도 앞 click handler의 효과는 render 오류와 무관하게 남습니다.
2. 창 keymap capture는 셸 앞 입력 단계라 루트가 잡는 pass(그 pass 안에서 처음 실패)에는 실행되고 그 동작은 intent 루프가 반영합니다. 원본도 keydown handler는 render 전에 실행됩니다. fallback이 보이는 동안의 pass에서는 실행하지 않습니다. 셸 뒤 창 키 라우팅은 셸 위젯이 먼저 키를 가져간 결과에 기대므로 루트가 그 pass에 보일 때만 실행합니다.
3. 루트 fallback 동안 셸 활성: 오버레이를 그리지 않으므로 오버레이가 열린 채로 셸을 끄면 재시도를 누를 수 없습니다(원본은 App unmount로 오버레이도 사라져 재시도가 항상 눌림). 그래서 루트가 fallback이면 셸을 활성으로 둡니다. 재시도의 `ReloadWindow`는 기존 intent 루프 조건(`is_enabled`, 사용량 상세 닫힘)을 그대로 따르므로, host 작업 진행 중(삭제·저장·workspace busy·종료)이나 탭 닫기·디스크 선택·탐색기 삭제 확인·사용량 상세가 열린 동안 누르면 경계만 새로 mount하고 그 대화상자는 재시도 뒤 다시 보입니다(원본 새 mount에서 store에 남은 대화상자 상태가 다시 보이는 것과 같음). 팔레트·키바인딩 편집기만 열린 경우는 창 다시 적재가 닫습니다.
4. 놓은 파일: fallback 동안 놓은 파일은 버립니다(원본은 App의 drop listener가 unmount되어 받지 않음). web view drag로 받은 경로도 같은 pass에 꺼내 버려 재시도 뒤 늦게 열리지 않습니다.
5. toast: fallback 동안 그리지 않고 상태는 남깁니다. 재시도의 창 다시 적재가 그 창 toaster를 비웁니다(결정 1 A). 보조 창 toaster의 시간 진행(`tick_auxiliary_toasts`)은 그리기가 아니라 그대로 둡니다.
6. tooltip 마무리: 루트 fallback 동안에도 안 보인 tooltip을 닫는 정리는 실행합니다. 셸이 trigger를 등록하지 않으므로 그리는 것은 없습니다.
7. git 파일 이력 drawer: 원본의 같은 화면도 App 안이라 루트가 잡으면 사라집니다. diff 본문은 Diff 탭과 같은 이유로 경계 밖에 남겼습니다(7.1).
8. 대화상자 닫힘 전환: 루트 fallback이 가린 대화상자·drawer는 전환 없이 사라집니다(원본 unmount). 재시도 뒤 다시 열린 대화상자는 새로 여는 전환으로 나타납니다. 루트 fallback이 아닌 일반 닫기(취소·확인)의 전환은 그대로입니다.
9. 검색 편집기 지연 아이콘: 그리기 단계(아이콘 래스터화와 예약 shape 채우기)라 pane 경계 안으로 옮겼습니다. 공유 아이콘 cache는 완성 항목만 넣으므로(tab-contents-a QA 4.1) 경계 안 panic 뒤에도 다른 창이 그대로 씁니다. `AreaStage`의 끝 주입 지점은 이제 채우기 뒤입니다.

## 7. 판정과 남은 범위

### 7.1 경계 안에 넣지 못한 그리기 지점

| 지점 | 이유 | 원본과의 차이 |
| --- | --- | --- |
| Diff·ClaudeDiff 탭 내용(`taide_native_ui::diff_view::show`, `domains/git.rs`) | 두 side 편집기의 입력·그리기·적용(`show_request_with_extras`, `&mut EditorStore`로 수정 쪽 문서 편집)과 diff chrome(접힌 구역 막대, overview, 이동 화살표, lightbulb, 스크롤 동기화)을 한 함수가 섞어 실행합니다. 경계 안에 넣으려면 side 편집기의 단계 함수(`show_request_staged`, `PaintStage`)를 crate 안에 열어 그리기 단계만 pane 경계 안에서 돌리고 diff chrome을 지역 출력으로 바꿔야 합니다(tab-contents-b QA 7절 1 (가)(나)) | 원본은 그리기 오류가 편집기 영역 fallback이고, native는 앱 종료 뒤 hot-exit 복구 |
| git 파일 이력 drawer의 diff 본문 | 위와 같은 diff 편집기 구성(`show_surface`) | 같음(원본은 루트 fallback) |
| 텍스트 편집기 peek·popup(peek 내장 편집기, AI 편집, 이름 바꾸기, 코드 동작, 완성, inline suggest toolbar, hover·signature, 정의 링크, 돌려준 이벤트 재처리) | `show_request_staged`의 적용 단계에서 `&mut EditorStore`로 입력과 그리기를 한 위젯 호출에서 실행합니다. 위젯마다 입력(키·클릭 결과)·읽기 전용 그리기·동작 반환을 나누고 적용 단계가 동작을 실행하게 바꿔야 합니다(터미널 메뉴의 `MenuEffect`와 같은 형태, tab-contents-b QA 7절 2). panic 뒤 세션이 남지 않게 하는 discard 쪽은 끝남 | 원본은 그리기 오류가 편집기 영역 fallback, native는 앱 종료 |
| 텍스트 편집기 그리기 단계 밖 chrome(브레드크럼, 읽기 전용·충돌·유니코드 배너, Markdown toolbar·영역·미리보기, 찾기 위젯, context menu, 색 선택기, 링크 hover, Git footer) | `show_document` 안에서 경계 밖에 그리고, 찾기 위젯·context menu·색 선택기 등은 그리기 중 `&mut EditorStore`로 문서·선택을 바꿉니다. 읽기 전용 그리기와 동작 반환으로 나눈 뒤 pane instance로 `catch_outside`(이번 API)나 `AreaStage`에 넣을 수 있습니다 | 같음 |

이 지점들은 그리기 단계를 포함하므로 메인 결정의 "남은 지점이 그리기 단계가 아닌 것뿐이면 complete" 조건을 채우지 못합니다.

### 7.2 판정

- shell-12, commands-ui-82: partial.
- 끝난 범위: 범위 1(Terminal, Settings, AppFile, 미리보기 전 종류, SearchEditor와 그 지연 아이콘, 로딩·거절·실패·삭제된 원본 화면, 내용 없는 탭, 텍스트 편집기 본문 그리기와 panic 뒤 popup 세션 닫기), 범위 2(프로젝트 편집기 영역 경계), 범위 3(탐색기 render·지연 아이콘, 상태 표시줄 준비·render), 범위 4(tooltip Provider poison 회복, 아이콘 캐시 완성 항목, 터미널 세션 snapshot 잠금), 범위 5(루트 fallback 동안 셸 밖 UI 숨김(대화상자는 닫힘 전환 없이)과 창 단축키·파일 drop 차단, 셸 밖 UI 그리기 panic의 루트 처리와 그 pass 결과 폐기).
- 남은 것: 7.1 표의 범위 1 나머지(Diff·ClaudeDiff와 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 chrome). 3.2의 나머지 `uncaught`와 3.4의 tick·입력·host 행은 그리기 단계가 아니라 complete를 막지 않습니다.
- 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트 항목입니다.

## 8. 테스트 부채

1. 대화상자별 숨김: App 검사는 팔레트(셸 panic·팔레트 panic), 경로로 열기 대화상자, 상태 오류 배너·drop overlay·toast, (수정, 10절) 사용량 상세·키바인딩 편집기를 단언합니다. 탐색기 삭제·탭 닫기·프로젝트 표시·그룹·그룹 삭제 대화상자, 파일 이력 drawer, zen hint는 같은 `catch_outside` 경로(fallback이면 실행하지 않음)이지만 각각의 App 검사는 없습니다. 조건: 그 대화상자를 연 채 루트 panic. 위험: 호출 누락이면 fallback 위에 그 대화상자가 그려짐. 시점: 병합 게이트나 대화상자 검사를 다시 다룰 때.
2. 보조 창 toast의 루트 처리: `show_auxiliary_toasts`의 `catch_outside`(보조 창 루트 instance)는 App 검사가 없습니다(기존 보조 창 루트 검사는 메인 toast 유지만 단언). 위험: 낮음(메인과 같은 형태). 시점: 보조 창 toast 검사를 다룰 때.
3. 대화상자 그리기 panic의 결과 폐기: 팔레트 그리기 panic의 명령 폐기만 App 검사가 있습니다. 다른 위젯은 같은 `Some`일 때만 반영 형태입니다. 위험: 낮음. 시점: 1과 같음.
4. zen Escape·창 키 라우팅 차단: App 검사 2가 Cmd+Shift+P(창 keymap capture)를 단언하고, 셸 뒤 `route_window_keys`와 zen Escape 차단은 코드로만 확인했습니다. 조건: zen 모드에서 루트 fallback 중 Escape. 위험: 낮음(`is_root_shown` 조건 한 줄). 시점: zen 검사를 다시 다룰 때.
5. 앞 묶음 부채(tab-contents-a 8절, tab-contents-b 8절, area-panels 8절)는 그대로입니다.

## 9. 실기에서 fallback을 보는 수단(체크시트 "뒤 단계" (나))

- 수단: 앱 `inspection` feature로 만든 개발 빌드를 환경 변수 `TAIDE_NATIVE_PAINT_PANIC=<값>`과 함께 실행하면, 그 프로세스에서 그 값이 가리키는 그리기 단계가 처음 그려질 때 한 번 panic합니다. 다시 보려면 앱을 다시 실행합니다.
    - `errorBoundary.editorArea`: pane 하나의 탭 내용(텍스트 편집기·Diff 말고 모든 종류). 터미널·설정·미리보기·검색 편집기 탭을 엽니다.
    - `errorBoundary.editorArea.project`: 그 프로젝트 편집기 영역 전체(탭 바, pane들, 문제 패널). 상태 표시줄의 문제 토글로 문제 패널을 엽니다.
    - `errorBoundary.sidebarPanel`: 탐색기 첫 그리기(실행 직후).
    - `errorBoundary.statusBar`: 상태 표시줄 첫 그리기(실행 직후).
    - `errorBoundary.app`(이번): 창 전체 루트 fallback. 명령 팔레트(Cmd+Shift+P)를 처음 열 때 panic합니다. toast가 떠 있거나(예: 프로젝트 없이 파일을 끌어 놓아 안내 toast) 상태 오류 배너가 있는 상태에서 열면 fallback 동안 팔레트·toast·배너가 함께 숨고, Cmd+Shift+P 같은 창 단축키와 파일 drop이 동작하지 않으며, "다시 시도"로 창이 다시 적재되어 돌아오는 것을 볼 수 있습니다.
- 실행 예: `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.app cargo run --manifest-path native/taide-native-app/Cargo.toml --features inspection -- --data-dir <절대 경로>`.
- 제품 빌드: 환경 변수 읽기(`arm_manual_paint_panic`)는 `#[cfg(feature = "inspection")]`, 주입 함수·주입 지점(`inject_paint_panic`, `paint_point`, `active_boundary`, 팔레트의 `root_paint_point`)은 `#[cfg(any(test, feature = "inspection"))]`라 기본·release 빌드에는 코드가 없고 제품 기본 동작은 바뀌지 않습니다.
- 체크시트 (나)-1(탭 내용·문제 패널·탐색기·상태 표시줄·탭 바의 fallback 화면)은 앞 네 값으로, (나)-2(창 전체 fallback 중 팔레트·대화상자 숨김)는 `errorBoundary.app`으로 볼 수 있습니다. 체크시트 377행의 "확인 필요"는 이 수단으로 해소됩니다(체크시트 본문 갱신은 병합 때 메인이 합니다).

## 10. 수정(2026-12-01 boundary-2 lane 리뷰 반영)

- 대상 ID: shell-12, commands-ui-82. 판정은 partial 그대로입니다(7.2절, 남은 지점은 7.1절 표).
- 차단 항목은 없었습니다. 과대 판정 1건은 코드를 원본대로 고쳐 해소했고, 비차단 항목은 아래 표대로 처리했습니다.

### 10.1 리뷰 항목별 확인과 조치

| 리뷰 항목 | 실제 코드 확인 | 조치 |
| --- | --- | --- |
| 과대 판정: 3.1 표 Activity Bar 행이 지연 아이콘을 ActivityBar 경계 소속으로 적음 | 맞습니다. 수정 전 `UI/shell.rs`는 ActivityBar `error_boundary::show`가 `RailOutput`을 돌려준 뒤 `DeferredIcon::paint`(→ `rail_icon`)와 rail tooltip 등록 루프를 루트 경계 안에서 실행했습니다. 원본 `src/widgets/app-shell/app-shell.tsx` 195~201행은 `errorBoundary.sidebar`가 `AppSidebar` 전체(프로젝트 아이콘과 tooltip 포함)를 감쌉니다 | 문서를 코드에 맞추지 않고 코드를 원본에 맞췄습니다. 아이콘 채우기와 tooltip 등록을 ActivityBar 경계 closure 안으로 옮기고(`UI/shell.rs` 650행 부근), fallback 문구는 다른 영역처럼 `FallbackTexts`로 미리 풀어 closure가 host를 `&mut`로 빌리게 했습니다. 3.1 표를 고쳤습니다. 이제 원본과 다른 점이 아니므로 6절에는 더하지 않았습니다 |
| 과대 판정 2: complete 과장 없음 | 대응표 두 행과 10·16·20 문서는 partial이고 남은 범위가 적혀 있습니다 | 변경 없음 |
| 범위 1 나머지(Diff·ClaudeDiff, git 파일 이력 diff 본문, 텍스트 편집기 peek·popup, 텍스트 편집기 chrome) | 맞습니다. 보류 사유는 구조상 불가가 아니라 editor-defaults lane과의 동시 수정 회피입니다 | 이번에도 하지 않았습니다(unresolved). editor-defaults 병합 뒤 후속 묶음에서 tab-contents-b QA 7절 1의 (가)/(나)안과 7절 2로 이어 갑니다. 두 행은 partial 유지 |
| 문서 정확성(3.1 표 Activity Bar 행) | 위 과대 판정과 같습니다 | 위와 같습니다 |
| 터미널 context menu 동작 시점 | 사실입니다. `apply_menu_effect`가 그리기 뒤 적용 단계라 SelectAll 강조와 Clear 결과는 다음 frame 그림에 보입니다. 메뉴 동작은 클릭·Enter 입력으로만 생기고, egui는 입력 이벤트가 있는 frame 뒤 바로 다음 frame을 그립니다(`APP/vendor/egui-input/src/input_state/mod.rs` 690~698행 `wants_repaint_after`: 이벤트가 있으면 `Duration::ZERO`). 원본 xterm.js도 `selectAll`·`clear` 뒤 다시 그리기를 `RenderDebouncer`의 `requestAnimationFrame`으로 다음 animation frame에 합니다(`@xterm/xterm/src/browser/RenderDebouncer.ts`) | 코드 변경 없음. 원본과 같은 다음 frame 반영입니다. 요구된 "터미널 타자 같은 frame 반영"은 PTY 입력이 입력 단계라 그대로입니다 |
| Settings 되돌림이 panic pass가 가져간 owner·vsix 사건을 되살리지 않음 | 10.2절 | 리뷰 반박, 변경 없음 |
| problems `Views::show_panel`이 검사 전용으로 남아 운영 닫기 경로와 다름 | 맞습니다. 운영은 `paint_panel` 뒤 `finish_editor_area`가 `is_open`·`toggle`로 닫았고, 검사는 `show_panel`의 `panels.remove`를 썼습니다 | `show_panel`을 지우고 `problems::Views::apply_panel(slot, output)`(닫기 반영 뒤 열 문제 목록 반환)을 더해 운영 `finish_editor_area`와 검사가 같은 적용 코드를 씁니다. `problems-tests.rs`의 검사 helper `show_panel`은 `paint_panel` + `apply_panel`이고, `ui-fonts.rs` 검사 1곳은 `paint_panel`을 부릅니다 |
| 병합 충돌 위험(공용 파일 들여쓰기·인접 지점) | 사실입니다 | 코드 변경 없음(되돌리면 단계 분리가 깨짐). 10.4절에 병합 주의를 모았습니다 |
| 성능(`FallbackTexts` 매 frame) | 맞고 작습니다 | 이번 수정으로 ActivityBar에 하나가 더해졌습니다(창 pass마다 문구 3개 조회와 복제). 지연 계산은 구조상 하지 않았습니다: `show_instance`는 fallback 문구 closure와 contents를 함께 받고, 그 pass에 잡으면 같은 pass에 fallback을 바로 그립니다(`UI/error-boundary.rs` 216~222행). 그래서 contents가 host를 `&mut`로 빌리는 동안 문구를 읽을 수 없습니다 |
| 테스트 부채(셸 밖 UI 숨김 단언 범위) | 맞습니다 | 사용량 상세·키바인딩 편집기 App 검사 1건을 더했습니다(10.3절 검사 2). 나머지는 8절 그대로입니다 |
| 실행하지 않은 검사 | 리뷰는 읽기 전용이었습니다 | 이번 수정의 실행 결과는 10.3절입니다 |

### 10.2 리뷰 반박: Settings 1회성 사건

- 리뷰 주장: plugin 설치 결과나 폴더 선택 결과 같은 1회성 사건은 panic 뒤 사라지고, 원본은 store 상태라 remount 뒤에도 보인다.
- 실제 코드: `Data`의 사건은 owner 사건 `OwnerEvent{SyncConflict, RemoteLinkIssued, PerfRead, PerfReset, PerfFailed}`와 vsix 사건 `VsixEvent{Extracted, Saved, GrammarsImported}`뿐입니다(`UI/settings-sections-data.rs` 94~100행, 297~301행). plugin 설치 진행(`is_installing_plugin`)과 파일·폴더 선택(`pick`)은 사건이 아니라 `Checkpoint`가 되돌리는 상태이고, 설치 결과는 `plugins` 조회 값(store)으로 남습니다. 사건을 받는 곳은 owner view의 컴포넌트 상태입니다(`UI/settings-sections-view.rs` 307~339행: `is_sync_conflict_open`, `issued_remote_url`, `perf_snapshot`). panic 뒤 owner view는 새 mount가 되어 새 owner 번호를 받으므로, 버린 사건을 되살려도 받을 곳 없이 queue에 남을 뿐입니다(`OWNER_EVENT_LIMIT`까지).
- 원본도 같은 결과를 컴포넌트 상태로 둡니다: `src/widgets/settings-view/settings-view.tsx` 113~114행(`issuedRemoteUrl`, `isSyncConflictOpen`은 `useState`), `src/widgets/plugin-manager/plugin-manager.tsx` 28·43~44행(`vsixImportState`는 `useState`, 추출 결과를 `setVsixImportState`), `src/widgets/settings-view/settings-sync-section.tsx` 60행(충돌 열기는 `mutate` 호출별 `onSuccess`). 경계가 render 오류로 subtree를 unmount하면 이 상태도 사라지고, 재시도는 새 mount라 그 결과를 다시 보이지 않습니다. 그래서 panic pass가 가져간 사건을 버리는 지금 동작이 원본과 같습니다.

### 10.3 구현과 검증

구현:

- UI `src/shell.rs`: ActivityBar 경계 closure가 `project_rail`(읽기 전용) 뒤 `DeferredIcon::paint`와 rail tooltip 등록까지 실행하고 intent만 돌려줍니다. `DeferredTooltip` 문서 주석을 실제(같은 경계 안에서 render 뒤 등록)에 맞췄습니다.
- UI `tests/workbench.rs`: 검사 surfaces에 `is_rail_icon_panicking`, `is_rail_tooltip_panicking`(창 본문 안 rail 폭 trigger만), `rail_icon_passes`(아이콘을 칠한 pass 번호)를 더했습니다.
- 앱 `src/problems.rs`(`show_panel` 삭제, `apply_panel` 추가), `src/domains/editor.rs` `finish_editor_area`(이 lane이 더한 함수, 3줄을 `apply_panel` 한 줄로), `src/problems-tests.rs`(검사 helper와 호출 9곳), `src/ui-fonts.rs`(범위 밖 최소 수정: 지운 `show_panel`을 부르던 검사 1곳만 `paint_panel`로).
- 앱 `src/application-editor-boundary-tests.rs`: 새 App 검사.

새 검사:

1. UI workbench `액티비티바의_지연_아이콘과_tooltip_panic은_rail_경계가_잡고_창_전체로_번지지_않는다`: `rail_icon` panic과 rail tooltip panic 각각에서 루트 문구 없음, rail rect를 덮는 `errorBoundary.sidebar` fallback alert 1개, pane과 상태 표시줄 유지. 수정 전 코드에서 실행해 실패를 확인했습니다(`synthetic rail icon panic` 뒤 `!has_text(&output, "errorBoundary.app")` 단언 실패: 루트 fallback이 됨).
2. App `실제_app은_루트_fallback_동안_사용량_상세와_키바인딩_편집기를_그리지_않고_재시도_뒤에_상세는_다시_그리고_편집기는_창_다시_적재로_닫는다`: 사용량 상세 제목이 그려진 것을 확인 → `inject_panic(App)` → 4 frame 동안 루트 fallback, 제목 없음, 열림 상태 유지 → 재시도 뒤 다시 그려짐(6절 3: 사용량 상세가 열린 동안 `ReloadWindow`는 intent 루프 조건으로 실행되지 않고 경계만 새 mount). 키바인딩 편집기 제목이 그려진 것을 확인 → `inject_panic(App)` → 4 frame 동안 제목 없음, 열림 상태 유지 → 재시도의 창 다시 적재가 닫음. 이미 있는 동작의 검사 부채(8절 1)를 갚는 검사라 첫 실행에서 통과했습니다.

기존 검사 기대 갱신 1건(근거): workbench `액티비티바_panic은_rail만_fallback으로_바꾸고_그_pass_출력을_버리며_재시도로_새로_그린다`의 panic frame 단언 `surfaces.rail_icons.is_empty()`를 `rail_icon_passes`가 모두 0(버려진 첫 pass)인지로 바꿨습니다. 아이콘 채우기가 이제 원본처럼 Activity Bar render의 일부라 contents 끝 주입(`inject_panic`) 전에 실행되고, 그 pass는 `request_discard`로 화면에 나가지 않습니다. 단언이 지키려던 것(panic 뒤 fallback pass가 rail 아이콘을 그리지 않음)은 그대로 검사합니다.

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-2 --message-format short`를 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2 액티비티바의_지연_아이콘과`(수정 전) | 1 실패(위 1의 루트 fallback) |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2`(수정 뒤) | 56 통과 |
| 앱 `cargo check --all-targets` | 통과, 경고는 기존 것 |
| 앱 lib `-- --test-threads=2 problems ui_fonts tab_boundary_tests tooltips rail`, 휴지통 검사 3개 `--skip` | 97 통과 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib`, `cargo check --tests --features inspection` | 둘 다 통과(remote-web 소스의 기존 경고만). UI crate 공개 API 변경 없음 |
| `cargo fmt -- --check -l`(UI, 앱) | 처음에 새 검사 두 곳의 줄바꿈 차이, Edit로 고친 뒤 둘 다 통과 |
| 앱 lib `-- --test-threads=2 루트_fallback_동안_사용량_상세와` | 1 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2248 `mut`) |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary -- --test-threads=2` | lib 321, `editor-boundary` 5, `workbench` 56 통과 |
| 앱 lib `-- --test-threads=2 editor_boundary_tests tab_boundary_tests error_boundary string_audit file_drop shell_dialogs commands_tests auxiliary_window toast keybinding usage project_rail explorer_views_tests`, 휴지통 검사 3개 `--skip` | 125 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음) |

실제 앱 경로: `main.rs` → `NativeApplication` → `frame_ui` → `show_window` → `NativeShell::show`(루트 경계) → `window` → ActivityBar 경계 → `project_rail` → 지연 아이콘(`APP/application.rs` `rail_icon`)·rail tooltip(`tooltip`). App 검사 `실제_app은_상태표시줄과_rail_panic을_그_영역만_fallback으로_바꾸고_재시도로_복구한다`(rocket 아이콘 텍스처 확인 포함, 위 125건 필터의 `error_boundary`에 포함)가 이 경로를 실행해 통과합니다. 실행하지 않은 검사: UI `snippet-parser`·`snippet-session` bun oracle(worktree에 `node_modules` 없음, 이 변경과 무관), 앱 전체 테스트(메인 병합 게이트). 알려진 흔들림 2건은 이번 필터에 들어가지 않았습니다.

성능: panic이 없을 때 더한 비용은 ActivityBar의 `FallbackTexts` 하나(창 pass마다 문구 3개)뿐이고, 아이콘·tooltip 호출 수는 그대로입니다.

### 10.4 병합 주의

- 이번 수정이 바꾼 공용 지점: `UI/shell.rs` ActivityBar 블록(650행 부근), `APP/domains/editor.rs` `finish_editor_area`(이 lane이 더한 함수, editor-defaults의 Go to 결과·읽기 전용 거절·외부 변경 관찰 지점과 겹치지 않음), `APP/ui-fonts.rs` 검사 1곳.
- 리뷰가 짚은 앞 묶음의 공용 파일 변경(그대로): `APP/application.rs` `show_window`의 zen hint·drop overlay 블록 들여쓰기(약 40줄), `APP/domains/git.rs` 파일 이력 drawer(약 117줄 diff), `APP/domains/explorer_search.rs` `finish_explorer` 구조 분해(`icons: _`)와 지운 `icons.fill` 5줄(followups-2의 `finish_explorer` 오류 기록과 인접).

### 10.5 남은 범위

7.1절 표 그대로입니다(Diff·ClaudeDiff와 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 chrome). 모두 그리기 단계를 포함해 complete를 막습니다.
