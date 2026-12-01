# boundary-2 lane 3/4 area-panels: 프로젝트 편집기 영역 경계, 문제 패널·탐색기·상태 표시줄 단계 (shell-12, commands-ui-82)

> 작성일: 2026-12-01 · lane `lane/boundary-2`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-2`) · 근거: 메인 채택 결정(2026-12-01 사용자 결정 4번 "원본 범위 전체", `docs/acknowledge/2026-12-01-native-user-decisions.md`) 범위 2·3, 앞 묶음 QA `2026-12-01-native-lane-boundary-2-tab-contents-a.md`(공용 단계 형태, 3절 조사 표, 9절 실기 수단)·`2026-12-01-native-lane-boundary-2-tab-contents-b.md`, `2026-11-30-native-lane-boundary-root-boundary.md`(3절 조사 표, 6절, 8.3절 drag 폐기)

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 이 묶음 판정은 두 행 모두 partial입니다(7절).
- 이 묶음에서 끝낸 것
    - 범위 2(프로젝트 편집기 영역 경계): 메인 slot과 보조 창마다 pane 단위 경계 바깥에 같은 `Region::EditorArea`의 영역 단위 instance를 두어, 탭 바·pane tree·분할 경계·문제 패널(·pane 안 Welcome과 빈 pane 안내)의 그리기 panic이 창 전체가 아니라 그 프로젝트의 편집기 영역만 fallback으로 바꿉니다. pane 단위 경계는 안쪽의 더 좁은 경계로 그대로 둡니다.
    - 문제 패널: 그리기는 영역 경계 안에서 패널 view 상태(필터, 접힌 묶음, 키보드 활성)만 바꾸고, 문제 열기·패널 닫기는 지역 출력으로 남겨 영역 그리기가 끝났을 때만 반영합니다.
    - 범위 3: 탐색기의 지연 아이콘 채우기(공유 아이콘 캐시)를 `errorBoundary.sidebarPanel` 경계 안으로, 상태 표시줄 준비(문제·IDE·사용량 아이콘 래스터화)를 `errorBoundary.statusBar` 경계 안으로 옮겼습니다.
    - 실기 유발 수단을 영역 단위 편집기 영역·사이드바 패널·상태 표시줄로 넓혔습니다(9절).
- 남긴 것(7절): 범위 1의 Diff·ClaudeDiff와 텍스트 편집기 peek·popup·그리기 단계 밖 chrome(tab-contents-b QA 7절), 범위 5 루트 경계의 셸 밖 UI.

## 2. 원본 동작 근거

- 경계 위치(메인 확인): `src/widgets/app-shell/project-shell.tsx` 156행 `errorBoundary.editorArea`가 `EditorArea` 전체(pane tree, 탭 바, 모든 종류의 탭 내용, 문제 패널)를 감쌉니다. 보조 창은 `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 138행(문제 패널 없음, 139행 `isProblemsOpen={false}`). 사이드바 패널은 `project-shell.tsx` 150행·`auxiliary-window-shell.tsx` 132행, 상태 표시줄은 `src/widgets/app-shell/app-shell.tsx` 227행.
- `EditorArea`의 컴포넌트 지역 상태(`src/widgets/editor-area/editor-area.tsx` 508~535): `DndContext`(탭 drag, 509~515), 문제 패널 분할 `Group`(516, `autoSaveId` 없음, 문제 패널 `defaultSize='220px'` 531). 문제 패널의 심각도 필터는 `src/widgets/problems-panel/problems-panel-container.tsx` 23행 `useState`(처음 값 모두 켬), 접힌 묶음은 `src/features/problems/problems-panel.tsx` 45행 `useState`. 패널이 열려 있는지는 `app-shell.tsx` 62행 `problemsOpenSlotIds`(경계 밖)입니다. 그래서 재시도(새 mount)는 패널을 연 채로 필터·접힘·분할 크기를 처음 값으로 되돌리고, 진행 중 탭 drag를 끝냅니다. pane 분할 크기는 layout store라 남습니다.
- 경계는 render·lifecycle 오류만 잡고 click handler 오류는 잡지 않습니다(`src/shared/ui/error-boundary.tsx` 32-126). native가 대응하는 것은 그리기 단계 panic입니다(메인 결정).

## 3. 조사 표: 현재 코드 기준 경계 안과 밖

root-boundary QA 3절·tab-contents-a QA 3절 형식입니다. 이 묶음에서 바뀐 행에 "(이번)"을 붙였습니다.

### 3.1 셸 자체 렌더(`UI/shell.rs`)

| 영역 | 렌더 중 바꾸는 것 | 감싸는 경계 |
| --- | --- | --- |
| 제목줄, rail 틀, slot tree·slot 헤더·slot 분할 경계, drag 피드백(`project_drag_feedback`, `tab_drag_feedback`의 유령 `tab_icon`) | egui 상태, intent, 아이콘 캐시(완성 항목만), tooltip Provider(poison 회복) | 루트 `errorBoundary.app` |
| (이번) 탭 바(탭, 지연 아이콘 `tab_icon`, tooltip, `+` 메뉴, 탭·빈 공간 메뉴), pane tree·pane 분할 경계, pane 안 Welcome·빈 pane 안내, 문제 패널 분할 막대(`problems_resize`) | egui 상태(영역 scope id 아래), intent(영역 지역 목록), `tab_drag` 등록 | 프로젝트 편집기 영역 `Region::EditorArea`(메인 instance `Id::new(slot)`, 보조 창 `Id::new((project, slot))`) |
| 탭 내용 그리기 단계 | tab-contents-a/b QA 3.3 | pane 편집기 영역 `Region::EditorArea`(instance `Id::new(pane)`, 영역 경계 안쪽) |
| (이번) 사이드바 패널 render(`explorer`, `&self`)와 지연 아이콘 채우기(`paint_deferred_explorer`) | 영역 상태(`ExplorerRegion`), 아이콘 캐시(완성 항목만), `failure_log` | `errorBoundary.sidebarPanel` |
| (이번) 상태 표시줄 준비(`prepare_status_bar`)와 render(`status_bar`, `&self`) | 아이콘 텍스처 cache(완성 값만 대입), 그 pass `status_ready`, 지역 출력 `StatusBarOutput` | `errorBoundary.statusBar` |

### 3.2 셸이 `error_boundary::uncaught`로 남긴 host 작업(그리기 단계가 아님)

| 호출(`UI/shell.rs`) | 앱 구현 | 바꾸는 상태 | 남긴 이유 |
| --- | --- | --- | --- |
| `apply_status_bar` / `discard_status_bar` | `APP/application.rs` | slot 문제 패널 열림(`problems.toggle`, 원본 `app-shell.tsx` 62행 경계 밖 상태), `commands`, `system_usage.detail_open`, `failure_log` | 적용 단계: 그리기가 끝났을 때만(`Shown`) 반영하는 공유 상태 변경과 host 명령 |
| `begin_explorer` | `domains/explorer_search.rs` | slot별 보기·탐색기 상태를 영역 상태로 꺼냄, clipboard owner 등록(`explorer_clipboards.mount`) | 입력 단계: 공유 mount 표의 이동과 등록이라 반쯤 끝나면 되돌릴 수 없음 |
| `finish_explorer` / `discard_explorer` | `domains/explorer_search.rs` | 상태 되돌려 넣기, 탐색기 Action·검색 명령, outline reveal의 `EditorStore` 선택, clipboard, tree 조회 / 검색 취소·owner 교체·`remounted` | 적용 단계(그리기가 끝났을 때만) 또는 panic 뒤 정리. (이번) 지연 아이콘 채우기는 여기서 빠져 경계 안으로 감 |
| (이번) `finish_editor_area` / `discard_editor_area` | `domains/editor.rs` | 문제 패널 지역 출력 반영(`OpenProblem` 명령, `problem_opens`, 패널 닫기) / 출력 폐기와 영역 안 view 상태 새 mount(4.2) | 적용 단계와 panic 뒤 정리 |
| pane의 `begin_editor_region` → `tab_content` → `finish`/`discard_editor_region` | `domains/editor.rs` | tab-contents-a/b QA 3.3의 입력·적용 단계(문서·undo·PTY 입력·설정 명령·적재 요청 등) | 입력·적용 단계. 그리기 단계는 각 탭 종류가 pane 경계 안에서 실행 |

### 3.3 `tab_content`의 탭 종류별

tab-contents-b QA 3.3과 같습니다. 바뀐 것: 그 표의 "적용 단계"가 끝난 탭 내용도 이제 바깥 영역 단위 경계 안에 있어, 같은 pass에서 뒤따르는 탭 바·pane tree 그리기 panic이 나면 영역 전체가 fallback이 되고 영역 안 view 상태가 새 mount됩니다(4.2 `discard_editor_area`).

### 3.4 셸 밖 앱 코드(루트 경계 밖)

root-boundary QA 3.4와 같습니다(범위 5, 다음 묶음).

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/shell.rs`
    - `FallbackTexts`: 경계 contents가 host를 가변으로 빌리므로 fallback 세 문구를 경계 앞에서 만들어 두는 작은 형(루트 경계의 기존 지역 코드를 옮겨 루트·상태 표시줄·사이드바 패널·편집기 영역이 함께 씀).
    - `editor_area`(새 메서드): `child` scope 안에서 `show_instance((Region::EditorArea, instance))`로 contents(문제 패널 + pane tree + 문제 분할 막대, 보조 창은 pane tree)를 그립니다. instance는 메인 `Id::new(slot)`, 보조 창 `root_instance()`(= `Id::new((project, slot))`). 영역 안 intent는 지역 목록에 모아 `Shown`일 때만 셸 intent에 더하고 `uncaught(finish_editor_area)`를 부릅니다. `Caught`면 `tab_drag::discard_area`(그 영역에서 시작한 탭 drag 폐기), 메인 slot의 `ProblemsSplit` 지우기(분할 크기 처음 값), `uncaught(discard_editor_area(context, project, slot, root))`. `Fallback` 동안에도 그 영역의 탭 drag press를 버립니다(root-boundary QA 8.3과 같은 이유). `child` scope는 slot마다 fallback scope id가 겹치지 않게 합니다(두 slot이 동시에 fallback이면 alert 두 개).
    - `project_shell`: 사이드바 뒤 남은 rect 전체를 `editor_area`로 감쌌고, 문제 패널 호출의 `uncaught`를 지웠습니다. 보조 창 분기의 `pane_tree`도 `editor_area`로 감쌌습니다.
    - 상태 표시줄: `prepare_status_bar`를 경계 contents 안 첫 줄로 옮겼습니다(`uncaught` 제거). 적용·폐기는 그대로 `uncaught`.
    - 사이드바 패널: contents가 `explorer` 뒤 `paint_deferred_explorer`를 부릅니다. 둘 사이에 inspection 주입 지점(`paint_point`).
    - 탭 바: 탭을 다 그린 뒤 inspection 주입 지점(`paint_point`, `#[cfg(any(test, feature = "inspection"))]`).
- `src/surfaces/editor.rs`: `finish_editor_area`, `discard_editor_area`(기본 구현 빈 메서드). `problems_panel` 문서 주석.
- `src/surfaces/explorer_search.rs`: `paint_deferred_explorer`(기본 구현 빈 메서드).
- `src/tab-drag.rs`: `discard_area(context, area)`(그 영역에서 시작한 press만 버림, 다른 slot의 drag는 유지).
- `src/error-boundary.rs`: `active_boundary()`(inspection 전용, `paint_point`가 쓰던 가장 안쪽 활성 경계 조회를 공개). 실기 유발 수단이 instance를 몰라도 지금 그리는 경계를 겨누게 합니다.

### 4.2 앱(`native/taide-native-app`)

- `src/problems.rs`: `paint_panel`(기존 `show_panel` 본문, 패널 닫기를 바로 하지 않고 `PanelOutput { opens, is_closed }`로 돌려줌), `show_panel`(검사 전용, `paint_panel` + 닫기, 기존 단위 검사 호환), `remount(slot)`(열린 채 `Panel::default()`), 검사 전용 `active_severities`. 수정(2026-12-01 리뷰 반영): 검사 전용 `show_panel`을 지우고 `apply_panel(slot, output)`을 더해 운영 `finish_editor_area`와 단위 검사가 같은 닫기 적용 코드를 씁니다(root-overlays-verdict QA 10절).
- `src/domains/editor.rs`
    - `problems_panel`: 그리기만 합니다. 결과를 `editor::State.problems_paint`(`ProblemsPaint { slot, viewport, painted }`)에 두고, Untitled 열기가 있으면 다시 그리기 요청, 뒤에 inspection 주입 지점.
    - `finish_editor_area`: `problems_paint`를 꺼내 닫기(`toggle`)·`OpenProblem` 명령·`problem_opens`를 반영(기존 `problems_panel` 뒷부분을 옮김), 실패면 기존과 같은 경고.
    - `discard_editor_area`: `problems_paint` 폐기, `problems.remount(slot)`, 영역 pane tree의 leaf마다 `close_pane_widgets`(기존 `discard_editor_region`의 편집기 위젯 세션 닫기를 옮긴 helper, pane 경계 discard도 이것을 부름)와 보이는 탭의 `remount_tab_content`(터미널 `remount_painted`, 검색 편집기 `Editors::discard(tab, false)`와 진행 중 검색 취소, 미리보기 네 cache `remount`). 설정 view는 그리지 않은 frame의 `finish_frame`이 owner를 지워 스스로 새 mount됩니다.
    - `arm_manual_paint_panic(context, target)`: 환경 변수 값이 `target`이면 `active_boundary()`가 가리키는 경계에 한 번 주입합니다(9절). `AreaStage` closure 첫 줄, 문제 패널, 탐색기 render, 상태 표시줄 render가 부릅니다.
- `src/domains/explorer_search.rs`: `paint_deferred_explorer`가 `ExplorerRegion.icons`를 꺼내 채웁니다(`finish_explorer`에서 옮김). `explorer` 첫 줄에 실기 유발 수단.
- `src/application.rs` `status_bar`: 첫 줄 실기 유발 수단, 끝에 inspection 주입 지점.
- `src/terminal_surface.rs`: `remount_painted`를 `pub(crate)`로(영역 discard가 부름).

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-2`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --lib --features native-host,inspection`(구현 중) | 통과, 경고는 기존 것(editor crate deprecated, vendored egui) |
| 앱 `cargo check --lib`, `cargo check --lib --features inspection`(구현 중) | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, deprecated `fetch_update`, vendor) |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2 편집기_영역 루트 상태표시줄 사이드바 problems`(첫 실행) | 17 통과, 1 실패: 바뀐 루트 검사의 탭 바 단계에서 alert가 2개가 아니라 1개. 두 slot의 영역 fallback scope id가 같은 부모(`slot_tree`의 ui) 아래 `(FALLBACK_KEY, region)`으로 겹쳐 accesskit alert node 하나로 합쳐짐(구현 결함). `editor_area`를 slot별 `child` scope 안에서 그리게 고친 뒤 |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2`(수정 뒤) | 55 통과(새 3건, 기대 갱신 1건 포함) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_boundary_tests` | 17 통과(새 App 4건 포함, `--list`로 이름 확인) |
| `cargo fmt -- --check`(UI, 앱) | rustfmt 차이(새 검사 코드: workbench 1곳, 앱 검사 6곳)를 Edit로 고친 뒤 둘 다 통과. 줄바꿈만 바뀜 |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary --test editor_surface -- --test-threads=2`(fmt 뒤) | lib 320, `editor-boundary` 5, `editor_surface` 88, `workbench` 55 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2234 `mut` 포함) |
| remote-web `--target wasm32-unknown-unknown --lib`, `--tests --features inspection` | 둘 다 통과(remote-web 소스의 기존 경고만, UI crate 진단 없음). remote-web은 셸 surfaces trait를 구현하지 않고, 바뀐 공개 API는 기본 구현이 있는 trait 메서드 3개(`finish_editor_area`, `discard_editor_area`, `paint_deferred_explorer`)와 inspection 전용 `active_boundary` 추가뿐입니다 |
| 앱 `cargo check --all-targets` | 통과, 경고는 기존 것(`editor-code-actions.rs` 467, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_boundary_tests error_boundary string_audit problems explorer status auxiliary_window search_editor tab_drag`, 휴지통 검사 3개 `--skip` | 143 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음: 쓰인 키는 모두 기존 카탈로그 키, `errorBoundary.editorArea.project`는 inspection 환경 변수 값) |
| 앱 lib `-- --test-threads=2 terminal_agent_tests settings_tests preview domains::commands shell_dialogs_tests zen startup_tests`, 휴지통 검사 3개 `--skip` | 109건 중 106 통과, 3 실패: `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는…`(4524행 `read_only`, 알려진 흔들림), `search_panel_tests::실제_app_보조_창_검색_보기의_일치는_그_창의_pane에_preview로_열린다`("phase=auxiliary results" 시간 초과), `window_state_tests::실제_app_재시작은_프로젝트_slot_트리_zen_보조_창과_메인_창_크기를_디스크에서_복원한다`(tokio worker의 `NSFont monospacedSystemFontOfSize` NULL) |
| 위 3건 단독 재실행(`--exact --test-threads=1`, 보조 창 검색 1건 따로, 나머지 2건 함께) | 3건 모두 통과. 다른 lane 동시 빌드 부하의 흔들림으로 기록합니다(보조 창 검색은 이 변경의 탐색기 경로를 지나지만 단독 통과, 시간 초과 단계) |

운영 기록: 마지막 두 검사 단독 재실행 명령 끝에 출력 길이를 줄이려 `2>&1 | tail -5`를 한 번 붙였습니다(lane 셸 규칙 위반, 결과에는 영향 없음). 다른 명령은 규칙대로 단일 명령입니다.

새 검사:

1. workbench `프로젝트_편집기_영역_panic은_탭바와_pane과_문제패널을_그_slot만_fallback으로_바꾸고_사이드바와_상태표시줄과_다른_slot을_유지하며_재시도로_새로_그린다`: 두 slot, 첫 slot 문제 패널 열림. 대조군(`discarded_frame_click`: 두 pass frame에도 첫 slot 탭 클릭이 `ActivateTab`을 냄) 뒤 `inject_paint_panic(EditorArea, Id::new(slot))`(탭 바 주입 지점)과 같은 frame에 그 탭 클릭 → 두 pass, `ActivateTab` 없음, `discard_editor_area` 한 번, fallback rect = 탭 바 위부터 상태 표시줄 위까지의 영역(alert 1개), 그 영역 탭 제목·문제 패널 문구 없음, 다른 slot의 탭 바·탭 내용, 두 slot 탐색기, 상태 표시줄 유지, 개발 빌드 stack. 다음 frame은 첫 slot의 `tab_content`·`problems_panel`·영역 finish 호출 없음. 재시도 뒤 두 pane, 문제 패널, `finish`.
2. workbench `보조창_프로젝트_편집기_영역_panic은_탭바와_pane을_fallback으로_바꾸고_탐색기를_유지하며_재시도로_새로_그린다`: 보조 창 instance `Id::new((project, slot))` 주입 → 탭 바+pane rect fallback, `discard`(slot 없음), 보조 창 탐색기 유지, 다음 frame 탭 내용 없음, 재시도 뒤 `finish`.
3. workbench `상태표시줄_준비와_문제패널과_탐색기_지연_그림의_panic은_각_영역이_잡고_전파하지_않는다`: `prepare_status_bar` panic → 상태 표시줄 fallback과 `discard_status_bar`, 문제 패널 panic → 그 slot 영역 fallback과 `discard_editor_area`, `paint_deferred_explorer` panic → 두 slot 사이드바 fallback과 `discard_explorer`. 셋 다 `NativeShell::show` 밖으로 전파되지 않고 루트 fallback 없음(구현 전에는 세 호출이 `uncaught` 또는 그 호출 자리라 전파).
4. workbench 기대 갱신 `루트는_슬롯_헤더_렌더의_panic을_창_fallback으로_잡고_탭바_panic은_편집기_영역이_잡으며_경계_밖_호스트_작업의_panic은_그대로_전파한다`(이전 이름 `루트는_탭바_렌더의_panic을_창_fallback으로_잡고_…`): 메인 채택 결정 범위 2로 탭 바 panic은 이제 창 전체가 아니라 각 slot 편집기 영역 fallback입니다. 루트가 셸 자체 렌더 panic을 잡는 확인은 편집기 영역 밖인 slot 헤더 문구(`shellSlot.close`) panic으로 옮겼고(탐색기 그리기 전이라 탐색기 finish 없음), 탭 바 문구 panic은 alert 2개(slot마다)·루트 문구 없음·상태 표시줄·탐색기 유지·영역 호출은 모두 discard로 바꿨습니다. `tab_content` 입력 단계 panic 전파와 상태 표시줄 경계 확인은 그대로입니다.
5. App `실제_app은_탭바와_문제패널_그리기_panic을_프로젝트_편집기_영역만_fallback으로_바꾸고_그_pass_요청을_버리며_재시도로_문제패널을_새로_mount한다`: 한 slot 두 pane(왼쪽 Welcome, 오른쪽 파일 편집기). (가) 영역 주입(탭 바 주입 지점)과 같은 frame에 오른쪽 탭 클릭 → 영역 fallback이 탭 위치를 덮고 탭 바의 오른쪽 탭 없음, 탐색기 행과 상태 표시줄 문제 토글은 fallback 밖에 유지, 4 frame 동안 fallback, 그 pass의 `FocusPane` 폐기(focused pane은 왼쪽 그대로). 재시도 뒤 같은 클릭이 오른쪽 pane을 focus(대조군). (나) 문제 패널을 열고 오류 필터를 끔(`[false, true, true, true]`) → 영역 주입(이제 문제 패널 주입 지점이 먼저)과 같은 frame에 패널 닫기 클릭 → fallback이 닫기 버튼과 탭 위치를 덮음, 패널은 열린 채(닫기 폐기), 필터는 처음 값(`[true; 4]`, 새 mount), 탐색기·상태 표시줄 유지. 재시도 뒤 패널 문구와 처음 필터, 닫기 클릭이 패널을 닫음(대조군).
6. App `실제_app은_상태_표시줄_그리기_panic을_그_줄만_fallback으로_바꾸고_그_pass_문제_토글을_버리며_재시도로_새로_그린다`: `inject_paint_panic(StatusBar, Id::NULL)`과 같은 frame에 문제 토글 클릭 → 상태 표시줄 줄 fallback이 토글 위치를 덮고 토글 노드 없음, 문제 패널 열리지 않음(4 frame), 탐색기 행·오른쪽 탭·오른쪽 편집기 본문 유지(fallback과 겹치지 않음). 재시도 뒤 토글 클릭이 패널을 엶.
7. App `실제_app은_탐색기_그리기_중간_panic을_사이드바_패널만_fallback으로_바꾸고_편집기와_상태_표시줄을_유지하며_재시도로_새로_그린다`: `inject_paint_panic(SidebarPanel, Id::new(slot))`(render 뒤·지연 아이콘 앞 주입 지점) → fallback이 탐색기 행을 덮고 행 없음, 오른쪽 탭·편집기 본문·문제 토글 유지, 4 frame 유지, 재시도 뒤 행 복귀.
8. App `실제_app은_보조_창_탭바_그리기_panic을_그_창_편집기_영역만_fallback으로_바꾸고_탐색기와_메인_창을_유지하며_재시도로_새로_mount한다`(`application-editor-boundary-tests.rs`): 보조 창 영역 주입 → 메인 창 alert 없음, 보조 창은 두 frame 동안 fallback이 탭 위치를 덮고 탭 바의 탭 없음·본문 줄 없음·탐색기 행 유지. 보조 창 재시도 뒤 본문과 탭 복귀.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`/`show_auxiliary_windows` → `NativeShell::show`(루트 경계) → `project_shell`/보조 창 분기 → `editor_area`(영역 경계) → 문제 패널 `problems_panel`·`pane_tree`(탭 바 주입 지점, pane 경계) → `finish_editor_area`/`discard_editor_area`. 상태 표시줄은 `main_window` → 상태 표시줄 경계 안 `prepare_status_bar`·`status_bar` → `apply_status_bar`/`discard_status_bar`, 탐색기는 `sidebar_panel` → 경계 안 `explorer`·`paint_deferred_explorer` → `finish_explorer`/`discard_explorer`. App 검사 5~8이 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 영역 단위 경계와 탭 바·문제 패널·상태 표시줄·탐색기의 주입 지점이 없어 workbench 1·2와 App 5~8의 주입이 터지지 않아 fallback 단언에서 실패하고, workbench 3은 세 호출이 `uncaught`(상태 표시줄 준비, 문제 패널) 또는 `finish_explorer` 안(지연 아이콘, 검사 Surfaces에는 그 메서드 자체가 없음)이라 전파되거나 컴파일되지 않으며, workbench 4의 탭 바 단계는 창 전체 루트 fallback 1개라 실패합니다(코드로 확인, 실행하지 않음). 실제로 실행해 실패를 본 것은 위 표의 alert 겹침 결함 1건입니다.

성능: panic이 없을 때 더한 비용은 프로젝트 편집기 영역마다 `show_instance` 하나(`catch_unwind`와 `scope_builder`)와 `child` scope 하나, fallback 문구 세 개를 미리 만드는 문자열 조회(영역·상태 표시줄·사이드바 패널마다, 루트가 이미 쓰던 방식)입니다. 문제 패널 출력은 열기 목록과 닫기 여부뿐이고 큰 복제는 없습니다. 같은 frame 반영: 탭 바·문제 패널 입력은 지금처럼 그리기 안의 클릭 판정이고 적용만 영역 끝이라 같은 frame 안에 반영됩니다(문제 패널 필터 클릭이 그 frame 뒤 `active_severities`에 바로 보임, App 검사 5).

## 6. 원본과 다르게 둔 점(근거)

1. 두 겹 경계: 원본은 편집기 영역 경계 하나이고 native는 영역 단위 바깥 경계 + pane 단위 안쪽 경계입니다(메인 결정 범위 2: 한 pane의 탭 내용 장애가 다른 pane을 가리지 않는 것은 원본보다 나은 점이라 유지).
2. 영역 panic pass에서 이미 끝난 pane 적용 단계: 같은 pass에서 앞 pane의 탭 내용이 적용 단계까지 끝난 뒤 뒤 pane의 탭 바가 panic하면, 앞 pane의 적용 단계 결과(host 명령·변경 보고·focus)는 남고 셸 intent만 버립니다. 이 결과는 pane 경계 안에서 끝난 host 트랜잭션(`uncaught`)이라 루트 경계와 같은 규칙입니다(root-boundary QA 6절 3). 영역 끝까지 미루려면 모든 탭 종류의 적용 단계 출력을 영역 단위로 모아야 해 이번 범위를 넘습니다. 문제 패널은 영역 안 첫 그림이라 출력을 영역 끝으로 미뤘습니다.
3. 영역 panic의 새 mount 범위: 문제 패널(필터·접힘·스크롤·분할 크기), 영역 안 모든 pane의 편집기 위젯 세션, 보이는 탭의 터미널·검색 편집기·미리보기 view 상태, 탭 drag, 영역 scope 아래 egui 상태(재시도 generation으로 id가 바뀜)입니다. 영역 경계가 fallback인 동안 그려지지 않은 pane 경계는 재시도 뒤 `is_unmounted_while_hidden`으로 새 generation이 됩니다. 숨은(보이지 않는) 탭의 view 상태는 원본에서도 별도 처리가 없어 그대로 둡니다.
4. 탭 drag 유령(`tab_drag_feedback`)은 원본 `DragOverlay`(편집기 영역 안)와 달리 창 단위로 그려져 그 panic은 루트 경계가 잡습니다.
5. 탐색기 지연 아이콘: 원본에는 지연 그림이 없습니다. 공유 아이콘 cache는 완성 항목만 넣으므로(tab-contents-a QA 4.1) 경계 안에서 panic해도 다른 창이 그대로 씁니다. 지연 아이콘 경고는 기존처럼 `failure_log`에 남깁니다(탭 아이콘과 같은 선례).
6. 상태 표시줄 준비: 아이콘 텍스처 cache(`problems` 아이콘, `status_ide_icons`, `system_usage_icon`)는 래스터화가 끝난 값만 대입하므로 경계 안 panic 뒤에도 다음 pass가 그대로 씁니다. `status_ready`는 그 pass 값이라 다음 준비가 처음부터 다시 씁니다.

7. 병합 주의: followups-2 lane이 `finish_explorer` 오류 기록을 고칩니다. 이 묶음은 그 줄(`if !errors.is_empty() { .. }`)은 그대로 두고 바로 뒤의 지연 아이콘 채우기 블록(5줄)을 `paint_deferred_explorer`로 옮겼고 구조 분해의 `icons`를 `icons: _`로 바꿨습니다. 인접 줄이라 병합 때 글자 충돌이 날 수 있습니다. editor-defaults lane의 `domains/editor.rs` 지점(Go to 결과·읽기 전용 거절·외부 변경 관찰)은 건드리지 않았습니다.

## 7. 판정과 남은 범위

- shell-12, commands-ui-82: partial(지시대로 유지). 이 묶음으로 범위 2(프로젝트 편집기 영역 경계: 메인 slot·보조 창의 탭 바·pane tree·분할 경계·문제 패널)와 범위 3(탐색기 내용 그리기의 지연 아이콘, 상태 표시줄 준비)이 끝났습니다. 남은 `uncaught`는 3.2 표의 입력·적용 단계 host 작업뿐입니다(그리기 단계 아님).
- 남은 것
    1. 범위 1: Diff·ClaudeDiff 탭 내용, 텍스트 편집기 peek·popup 그리기의 경계 안 이동, 텍스트 편집기 그리기 단계 밖 chrome(tab-contents-b QA 7절 1~3). 검색 편집기 탭의 지연 아이콘 채우기(`explorer_search.rs` `show_search_editor_tab`의 `icons.fill`)도 pane 적용 단계(`uncaught` 안)에 남아 있어 그 안 panic은 앱 종료입니다. 탐색기와 같은 방식(경계 closure 안에서 채우기)으로 옮길 수 있습니다.
    2. 범위 5: 루트 경계의 셸 밖 UI(가)(나)(root-boundary QA 3.4·6절 1).
- 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트 항목입니다.

## 8. 테스트 부채

1. 영역 discard의 탭 종류별 새 mount: App 검사는 문제 패널 필터 새 mount만 단언합니다. 영역 panic 때 다른 pane의 터미널 선택·메뉴(`remount_painted`), 검색 편집기 기억(`Editors::discard(tab, false)`), 미리보기 선택(`remount`), 텍스트 편집기 위젯 세션(`close_pane_widgets`)을 새 mount하는 것은 pane 경계 discard와 같은 함수 호출이라 각 탭 종류의 pane 검사(tab-contents-a/b QA 5절)로만 덮입니다. 조건: 터미널 메뉴를 연 pane이 있는 영역에서 탭 바 panic. 위험: 호출 누락이면 재시도 뒤 메뉴·선택이 남음(원본은 사라짐). 시점: 범위 1 나머지 묶음이나 병합 게이트.
2. 탭 drag 중 영역 panic: `tab_drag::discard_area`는 루트의 `tab_drag::discard`와 같은 형태지만 영역 단위 검사(탭을 끄는 중 그 영역 panic → 재시도 뒤 떨구기 없음, 다른 slot의 drag 유지)는 없습니다. 위험: 낮음(press의 area 비교 한 줄). 시점: 탭 drag를 다시 다룰 때.
3. 문제 패널의 문제 열기 폐기: App 검사는 닫기 폐기만 단언합니다. 문제 행 클릭(`OpenProblem`·`problem_opens`)은 같은 `PanelOutput` 경로지만 진단이 있는 고정물(LSP 대역)이 필요해 두지 않았습니다. 위험: 낮음. 시점: 문제 패널 검사를 확장할 때.
4. 상태 표시줄 준비 panic의 실제 App 경로: workbench 검사만 있습니다(App에서 아이콘 래스터화 panic을 만드는 주입 지점은 두지 않음). 위험: 낮음(같은 경계 contents 첫 줄). 시점: 범위 4를 마무리하는 묶음.
5. 분할 크기 새 mount: 영역 panic 뒤 문제 패널 분할 크기가 처음 값(220px)으로 돌아가는 단언이 없습니다(`ProblemsSplit` 지우기 한 줄). 시점: 문제 패널 분할 검사(`problems_separator…`)를 다시 다룰 때.

## 9. 실기에서 fallback을 보는 수단(체크시트 "뒤 단계" (나))

- 수단: 앱 `inspection` feature로 만든 개발 빌드를 환경 변수 `TAIDE_NATIVE_PAINT_PANIC=<값>`과 함께 실행하면, 그 프로세스에서 그 값이 가리키는 그리기 단계가 처음 그려질 때 한 번 panic합니다. 값은 다음 넷입니다.
    - `errorBoundary.editorArea`: pane 하나의 탭 내용(텍스트 편집기·Diff 말고 모든 종류, tab-contents-a/b QA 9절과 같음).
    - `errorBoundary.editorArea.project`: 프로젝트 편집기 영역 전체(탭 바, pane들, 문제 패널). 문제 패널 그리기가 주입하므로 상태 표시줄의 문제 토글로 패널을 열면 그 frame에 fallback이 됩니다.
    - `errorBoundary.sidebarPanel`: 탐색기(사이드바 패널) 첫 그리기.
    - `errorBoundary.statusBar`: 상태 표시줄 첫 그리기(실행 직후).
- 각 fallback에서 다시 시도로 돌아오고, 다시 보려면 앱을 다시 실행합니다.
- 실행 예: `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.statusBar cargo run --manifest-path native/taide-native-app/Cargo.toml --features inspection -- --data-dir <절대 경로>`.
- 제품 빌드: 환경 변수 읽기(`arm_manual_paint_panic`)는 `#[cfg(feature = "inspection")]`, 주입 함수(`inject_paint_panic`, `paint_point`, `active_boundary`)와 주입 지점은 `#[cfg(any(test, feature = "inspection"))]`라 기본·release 빌드에는 코드가 없습니다.
- 체크시트 (나)-1의 "탭 내용·문제 패널·탐색기·상태 표시줄·탭 바의 fallback 화면"은 위 넷으로 모두 볼 수 있습니다(탭 바와 문제 패널은 같은 프로젝트 편집기 영역 fallback). (나)-2(창 전체 fallback 중 팔레트·대화상자 숨김)는 범위 5 묶음입니다.
