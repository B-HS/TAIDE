# boundary lane 3/3 root-boundary: 루트 `errorBoundary.app` 경계 (shell-12, commands-ui-82)

> 작성일: 2026-11-30 · lane `lane/boundary`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary`) · 근거: `docs/handoff/native-completion/10-remaining-shell.md` 3.3절 (d) 5·(e)·(f), `docs/handoff/native-completion/20-gates-31-33.md` 31-A2 "루트 경계"와 절차(A안 기준), `docs/handoff/native-completion/16-remaining-commands-ui.md` commands-ui-1·82, 메인 채택 결정(31-A2 A안 입력 선처리, 루트 재시도 = commands-ui 결정 1 A), 앞 묶음 QA `2026-11-30-native-lane-boundary-survey-split.md`·`2026-11-30-native-lane-boundary-editor-boundary.md`

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능).
- 이 묶음: 남은 경계 없는 영역(제목줄·rail 틀·slot 헤더·탭 바·pane tree·drag 피드백, 터미널·미리보기·설정·diff 탭 내용, 셸 밖 앱 코드)의 공유 상태 변경 지점 조사(3절 표), 창 전체 fallback인 루트 `Region::App` 경계와 재시도 = 창 다시 적재(결정 1 A), 감쌀 수 없는 영역 목록과 이유(6절), 판정.

## 2. 원본 동작 근거

- `src/main.tsx` 37~49: `<ErrorBoundary labelKey='errorBoundary.app' labelFallback='Application' onCaught={revealWindowOnRootCrash}>`가 `<App />` 전체를 감쌉니다. `revealWindowOnRootCrash`는 `data-theme-ready`·`data-locale-ready`를 세우고 `getCurrentWindow().show()`로 창을 보입니다.
- `src/shared/ui/error-boundary.tsx` 32-126: fallback(`role='alert'`, 영역 라벨, `errorBoundary.description`, 개발 빌드 stack, `common.retry`), 재시도는 새 mount. 정리는 `10-remaining-shell.md` 3.3절 (b).
- locale 키 `errorBoundary.app`은 카탈로그에 이미 있습니다(`crates/taide-locale/resources/locales/en.json` 227행 "Application"). 새 키를 만들지 않았습니다.
- 재시도 의미: 메인 채택 결정에 따라 commands-ui 결정 1 A(`window.reload` = 실행한 창의 UI만 다시 적재: 일시 UI 닫기, 장애 경계 초기화, 그 창 toaster 비우기, 표시·데이터 재조회, 문서·undo·터미널·LSP·레이아웃 유지, `16-remaining-commands-ui.md` commands-ui-1 (b)·(d) 9)와 같게 둡니다.
- 결정 A(`docs/acknowledge/2026-10-26-native-autonomous-continuation.md` 32행): 경계는 render를 "snapshot 읽기 + 영역 소유 상태 + intent 출력"으로 바꾼 영역에만 둡니다.

## 3. 조사 표: 남은 경계 없는 영역의 공유 상태 변경 지점

### 3.1 셸 자체 렌더(`UI/shell.rs`, 루트 경계가 잡음)

| 영역 | 렌더 중 바꾸는 것 | 분류 | 루트 처리 |
| --- | --- | --- | --- |
| 제목줄(`title_bar`) | egui 위젯·창 drag 영역, `GitSurfaces::branch`(읽기) | egui per-viewport 상태 | 경계 안 |
| rail 틀(`register_rail`)·Activity Bar 경계 밖 적용 | `project_drag` temp data, Activity Bar 출력 intent | egui 상태, intent | 경계 안(intent는 `Shown`일 때만) |
| slot tree·slot 헤더·분할 경계 | slot close·분할 resize는 `ShellMutation` intent, 문제 패널 분할 비율 `ProblemsSplit`(egui data) | intent, egui 상태 | 경계 안 |
| pane tree·탭 바 | `tab_drag::register_pane`·drag 상태(egui temp), 탭 클릭·메뉴·분할은 intent, `ui_menu` popup | intent, egui 상태 | 경계 안 |
| drag 피드백(`project_drag_feedback`, `tab_drag_feedback`) | drop 요청 intent, 유령 그림 | intent | 경계 안 |
| pane 안 Welcome·빈 pane 안내 | `welcome_content`(읽기), intent | 읽기, intent | 경계 안 |
| 읽기 전용 host 조회(`text`, `text_with_args`, `branch`, `project_agents`, `welcome_content`, `rail_recent_projects`, `can_reopen_with`, `problems_open`, `is_auxiliary_explorer_open`) | 없음(`&self`, 앱 구현은 locale·snapshot·캐시 읽기) | 읽기 | 경계 안 |

### 3.2 셸이 부르는 `&mut` host 작업(모두 `error_boundary::uncaught`로 실행)

| 호출(`UI/shell.rs`) | 앱 구현 | 바꾸는 상태 | 분류 |
| --- | --- | --- | --- |
| `rail_icon`(`DeferredIcon::paint`, slot 헤더 root 누락), `tab_icon`(탭 바, drag 유령), `title_branch_icon` | `APP/application.rs` 2712, `domains/editor.rs` 5624, `domains/git.rs` 2838 | `explorer_icons`·`navigation_icons` 텍스처 캐시(모든 창 공유), `status` | 공유 캐시, pass 출력 |
| `tooltip`(rail 지연 tooltip, slot 헤더, 탭 바 `+`, 에이전트 아이콘, 탭 닫기) | `APP/application.rs` 2735 | `tooltips` Provider(`Arc<Mutex<HashMap<ViewportId, Viewport>>>`, std `Mutex`라 panic 중 잡고 있으면 poison되고 모든 창의 `lock().expect`가 실패), 아이콘 캐시 | 공유 상태 |
| `prepare_status_bar` / `apply_status_bar` / `discard_status_bar` | `APP/application.rs` 2778~2811 | 문제·IDE·사용량 아이콘 준비, slot 문제 패널 토글, `commands`, `system_usage.detail_open`, `status` | 공유 상태, pass 출력 |
| `begin_explorer` / `finish_explorer` / `discard_explorer` | `domains/explorer_search.rs` 1617·1966·2256 | 탐색기 상태, clipboard owner, outline reveal의 `EditorStore` 선택, 트리 조회 요청 | 공유 상태 |
| `problems_panel` | `domains/editor.rs` 5477 | 문제 패널 view 상태, `problem_opens`, `commands`(`OpenProblem`), `status` | 공유 상태, pass 출력 |
| `begin_editor_region` / `finish_editor_region` / `discard_editor_region` | `domains/editor.rs` 5642~5668 | `editor_state.editor_area`, discard는 그 pane view의 찾기·완성·peek·hover 세션 닫기 | 공유 상태 |
| `tab_content` | `domains/editor.rs` 5513, 아래 3.3 | 탭 종류별 | 공유 상태 |

### 3.3 `tab_content`의 탭 종류별 렌더 중 변경

| 탭 | 진입 | 렌더 중 바꾸는 것 | 분류 |
| --- | --- | --- | --- |
| File·Untitled 텍스트 편집기 | `show_document` → `show_request_bounded` | 입력 단계: `EditorStore` 문서·undo·선택·IME(경계 밖), 그리기 단계: 읽기만(`EditorArea` 경계 안), 적용 단계: 뷰 상태·표시 cache·peek·popup, 그 뒤 `changed_documents`·`SetDirty`·keymap 대상·focus | 문서(공유), 뷰 상태, pass 출력 |
| File 로딩·거절·실패·삭제된 원본 | `tab_content` 5563~5621 | `load_files`, `commands`(거절 화면 명령), `save_missing_drafts` | pass 출력 |
| Untitled 로딩 | 5533~5544 | `load_untitled` | pass 출력 |
| AppFile | `domains/settings.rs` 1809 | `app_file_views.begin(&owner, store)`(EditorStore 문서 부착), `settings_output.load_app_files`, 이후 편집기 | 공유 상태, pass 출력 |
| Settings | `domains/settings.rs` 1712 | `settings_views.show_with_host`(owner별 view·초안), `tooltips.show_triggers`(공유 Mutex), `settings_output`, `commands`(`UpdateSettings`·테마 편집), `focused` | 공유 상태, pass 출력 |
| Terminal | `domains/terminal_agent.rs` 688 | `terminal_views.show_with_keymap`(view 상태, `hub`로 PTY 입력을 즉시 씀, 되돌릴 수 없음), `keymap_actions`, `focused`, `commands` | 외부 프로세스, 공유 상태 |
| 미리보기(PDF·HWP·발표·스프레드시트·웹 등) | `domains/preview.rs` 822 | 미리보기 캐시(`pdf_previews`, `hwp_previews` 등), `tooltips.show_triggers`, `commands`(`OpenPath`), `preview_output` 적재 요청, `web_placements`(WKWebView 배치) | 캐시, 공유 상태, pass 출력 |
| Diff·ClaudeDiff | `domains/git.rs` 2854·3007 | diff 편집기가 `store: self.store`(가변)로 문서를 바꿈(`apply_separate` 등), `git_editors`, tooltip | 문서(공유), pass 출력 |
| SearchEditor | `domains/explorer_search.rs` 2314 | 검색 편집기 상태(`search_editors`) | 공유 상태 |

### 3.4 셸 밖 앱 코드(루트 경계 밖)

| 위치(`APP/application.rs`) | 렌더 중 바꾸는 것 |
| --- | --- |
| `frame_ui` 앞부분 1411~1438 | 미리보기 media tick, IDE 선택·view state·Markdown reconcile, 탐색기 clipboard tick, zen fullscreen, 터미널 view tick, `reconcile_editor_features`, `settings_views.begin_frame` |
| `show_window` 셸 앞 1726~1858 | 브레드크럼 tick, 터미널 command context, `editor_keymap_targets.retain`, 창 keymap capture(터미널 chord 상태·`keymap_actions`), `tooltips.begin_frame`, Welcome 단축키 |
| `show_window` 셸 뒤 2016~2294 | 삭제 확인 닫기, zen hint, 파일 drop overlay와 `submit(OpenDroppedPaths)`, 상태 오류 배너(`presentation_refresh.retry`), toast 추가, 설정 요청, 창 키 라우팅, `persistence.changed`, 적재·host 명령 `submit`, intent 적용, 배너 동작, git 파일 이력, 오버레이(사용량 상세, 팔레트·키바인딩 편집기, 삭제·탭 닫기·셸 대화상자), zen Escape(`controller.submit`), 터미널 frame 마무리 |
| `finish_frame` 2313~2346 | 영속(hot-exit) flush, WKWebView 배치, toast 그리기·동작, view state 응답 |
| `background_tick`(eframe `logic`) | host 응답, LSP, 파일 감시 |

## 4. 구현

### 4.1 UI crate

- `native/taide-native-ui/src/error-boundary.rs`
    - `Region::App`(`label_key` = `errorBoundary.app`). `is_unmounted_while_hidden`은 기존 규칙대로 참입니다(셸은 매 frame 그려지므로 창이 다시 열릴 때만 새 mount).
    - `Region::fallback_keys`(crate 내부): fallback이 쓰는 세 키(`label_key`, `errorBoundary.description`, `common.retry`). 루트 경계는 `&mut surfaces`를 경계 안에 빌려주므로 10 문서 (d) 2.5대로 경계 앞에서 문구를 만들어 둡니다.
    - `pub fn uncaught(run)`: 경계 밖 공유 상태를 바꾸는 host 작업을 실행합니다. 그 안의 panic은 표식(`Uncaught`)을 달고 다시 던지고, `capture`(모든 경계의 `catch_unwind`)는 표식이 있으면 잡지 않고 다시 던집니다. 그래서 바깥 경계(루트)는 그 panic을 fallback으로 바꾸지 않고 앱이 지금처럼 끝납니다(`stop_app_on_panic` → hot-exit·세션 복원). `uncaught` 안에 다시 놓인 경계(편집기 그리기 단계의 `EditorArea`)는 자기 `catch_unwind`가 먼저 잡으므로 그대로 동작합니다. 원래 panic 메시지는 panic hook이 이미 출력합니다.
- `native/taide-native-ui/src/shell.rs`
    - `NativeShell::show`: 배경 칠하기 뒤 루트 경계 `show_instance(ui, rect, (Region::App, root_instance), 셸 fallback 색, 미리 만든 문구, |ui| self.window(..))`. `window`는 원래 `show` 본문(탭 drag 시작 → 메인/보조 창 → 탭 drag 피드백)입니다. `Shown`이면 intent를 돌려주고, `Caught`·`Fallback`이면 빈 목록입니다. `Fallback` pass에서 재시도를 눌러 경계가 풀렸으면 `ShellIntent::Commands(commands::Intent::ReloadWindow)` 하나를 돌려줍니다(`native-host`, 이 intent가 그 cfg에만 있음). `ui.allocate_rect(rect, hover)`는 경계 뒤로 옮겼습니다.
    - `root_instance`: 메인 창 `Id::NULL`, 보조 창 `Id::new((project, slot))`(사이드바 패널 보조 창 instance와 같은 이름). 상태 id에 viewport가 들어가므로 창마다 독립이고, 검사 주입이 창을 고를 수 있습니다.
    - 3.2 표의 `&mut` host 호출 전부를 `crate::error_boundary::uncaught`로 감쌌습니다(`DeferredIcon::paint`, 상태 표시줄 준비·적용, rail 지연 tooltip, 탐색기 begin과 finish/discard, drag 유령 `tab_icon`, `title_branch_icon`, slot 헤더 아이콘·tooltip, `problems_panel`, 탭 바 tooltip·`tab_icon`, pane의 `begin_editor_region` → `tab_content` → `finish`/`discard`). `egui_tooltip`의 `rail_icon`은 `tooltip` 호출 안이라 함께 덮입니다.

### 4.2 앱

- 앱 소스 변경 없음. 재시도 intent는 기존 intent 루프(`ShellIntent::Commands` → `apply_commands_intent` → `Intent::ReloadWindow` → `reload_window(context)`, `domains/commands.rs` 296)가 그 창 context로 처리합니다. 재시도 버튼은 셸이 활성일 때만 눌리고 그때 intent 루프가 돌아가므로(`is_enabled`) 누른 pass에 창 다시 적재가 실행됩니다.
- 검사: `native/taide-native-app/src/application-editor-boundary-tests.rs`(이 lane 파일, `domains/editor.rs`가 선언)에 실제 App 2건과 보조 창 고정물 helper(`auxiliary_shell`, 기존 보조 창 검사도 이 helper로 바꿈).

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2 루트` | 새 검사 2건 통과 |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary --test editor_surface -- --test-threads=2` | lib 292, `workbench` 51, `editor-boundary` 4, `editor_surface` 88 통과 |
| UI `cargo test --features native-host,inspection --no-fail-fast -- --test-threads=2 --skip snippet_` | lib 289(`snippet_` 3건 제외)와 통합 대상 458건 통과. `snippet-parser`의 bun oracle 1건만 worktree에 `node_modules`가 없어 실패(모듈을 찾지 못함, 이 변경과 무관, 메인 병합 게이트에서 실행) |
| 앱 lib `-- --test-threads=2 editor_boundary_tests error_boundary_tests string_audit` | 12 통과(새 App 2건, 앞 묶음 편집기 경계 3건, 기존 경계 5건, `string_audit` 2건) |
| 앱 lib, seams 문서 352행 editor·preview 필터 + `error_boundary auxiliary_window domains::commands application::tab_drag_tests application::shell_dialogs_tests application::explorer_views_tests application::terminal_agent_tests`, 휴지통 검사 3개 `--skip`, `--test-threads=2` | 686건 중 685 통과. `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다` 1건이 4531행 `readonly_after.metadata.read_only`에서 실패했고 단독 재실행(`--exact --test-threads=1`) 1 통과. panic이 없는 경로에서 이 변경은 `catch_unwind` 감싸기와 셸 scope 하나뿐이라 부하 흔들림으로 기록합니다 |
| `cargo check --all-targets --features native-host,inspection`(UI) | 통과, 경고는 기존 것(편집기 crate deprecated, vendored egui, `tests/workbench.rs` 2189 `mut`) |
| `cargo check --all-targets`(앱) | 통과, 경고는 기존 것(`editor-code-actions.rs` 454, `editor-colors.rs` 564, `zen.rs` 543, `application-inlay-hints-tests.rs` 271, deprecated `fetch_update`, vendor) |
| remote-web `--target wasm32-unknown-unknown --lib`, remote-web `--tests --features inspection` | 둘 다 통과(경고는 remote-web 소스의 기존 것, UI crate 진단 없음). 공개 시그니처는 `NativeEditor`·`EditorOutput`·`EditorAppearance`·`NativeShell::show` 모두 그대로이고 `Region::App`·`uncaught` 추가뿐입니다 |
| `cargo fmt -- --check`(UI, 앱) | 둘 다 통과(새 검사 코드 두 곳을 rustfmt 결과대로 Edit로 고친 뒤) |

새 검사:

1. workbench `루트_panic은_창_전체를_fallback으로_바꾸고_그_pass_intent를_버리며_재시도는_창을_다시_적재한다`: 대조군(`discarded_frame_click`: 두 pass frame에도 rail 클릭이 활성화 intent를 냄) 뒤 `inject_panic(App)`과 같은 frame에 rail 프로젝트 클릭 → 두 pass, intent 없음, fallback(`errorBoundary.app`·설명·재시도, `Alert` focus)이 창 전체(1280x800)와 같고 alert는 하나, 프로젝트·상태 표시줄·탐색기 문구 없음, 개발 빌드 stack. 다음 frame은 `tab_content`·탐색기 begin·상태 표시줄 적용·탭 아이콘·tooltip 호출이 하나도 없음. 재시도 클릭 frame의 intent는 정확히 `[Commands(ReloadWindow)]`, 다음 frame에 셸 복귀.
2. workbench `루트는_탭바_렌더의_panic을_창_fallback으로_잡고_경계_밖_호스트_작업의_panic은_그대로_전파한다`: 탭 바 `+` 문구(`tab.newTabMenu`) 조회 중 실제 panic → 창 전체 fallback·intent 없음·그 앞 탐색기 적용은 실행됨·stack에 원래 메시지. `tab_content` panic → `NativeShell::show` 밖으로 전파(`catch_unwind` Err). 상태 표시줄 내용 panic → 그 영역 경계가 잡아 전파되지 않고 루트 fallback 없음.
3. App `실제_app은_루트_panic을_창_전체_fallback으로_바꾸고_그_frame_입력_편집을_hot_exit_mirror로_저장하며_재시도로_창을_다시_적재한다`: 좌우 pane. 오른쪽에 `y` 입력 → 그 frame 그림에 바뀐 줄(루트 경계 아래 같은 frame 반영). error toast 하나, 왼쪽 focus, 같은 frame에 `x` + `inject_panic(App)` → 세 문구, alert가 창 왼쪽 위부터 오른쪽 편집기 끝까지 덮음, 탭 제목 노드 없음, 왼쪽 문서 `x` + 원문(입력 단계 편집 유지), 오른쪽 그대로. fallback이 남은 채 왼쪽 탭 dirty와 편집 본문 hot-exit mirror. 재시도 → fallback 사라지고 편집기 다시 mount, toaster 비움(창 다시 적재), 두 문서·dirty 유지, 이어 `z` 입력이 같은 frame 그림에 나타남.
4. App `실제_app은_보조_창_루트_panic을_그_창_전체_fallback으로_바꾸고_메인_창을_유지하며_재시도로_그_창만_다시_적재한다`: `install_viewports`, 메인 toast 하나, `inject_instance_panic(App, Id::new((project, slot)))` → 메인 창 alert·루트 문구 없음, 보조 창은 두 frame 동안 루트 문구·설명만 있고 본문·탭 제목 없음, alert가 제목줄·탭 바·탐색기 자리를 덮음. 보조 창 재시도 → 본문·탭 복귀, alert 없음, 메인 toast 유지(그 창만 다시 적재).

실제 앱 경로: `main.rs` → `NativeApplication` → `frame_ui` → `show_window`(메인)·`show_auxiliary_windows`(보조 창) → `self.shell.show(..)` → `NativeShell::show`의 루트 경계 → 재시도 intent는 같은 `show_window`의 intent 루프 → `apply_commands_intent` → `reload_window`. App 검사 3·4가 `eframe::App::ui`로 이 경로를 실행하고, 앱 lib 686건이 모든 창 그리기에서 바뀐 `NativeShell::show`를 지납니다.

성능: 키 입력은 경계 밖 입력 단계에서 적용되어 같은 frame에 그려집니다(App 검사 3의 `y`·`z`). 포인터 결과는 앞 묶음 UI `editor-boundary` 4번(같은 진입점 `show_request_bounded`)이 같은 frame 반영을 단언하고 이번에 다시 통과했습니다(한 frame 늦지 않음). 루트 경계가 더한 것은 frame당 `catch_unwind`와 scope 하나, host 호출마다 `catch_unwind` 하나이고 panic이 없으면 unwinding 비용이 없습니다. release keypress→paint 측정(31-B4)은 실기 항목이라 하지 않았습니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 하지 않았습니다. 구현 전 코드에서는 `Region::App`이 없어 workbench·App 검사가 컴파일되지 않고, 루트 경계가 없으면 주입 panic이 일어나지 않아 fallback 단언에서, 탭 바 panic은 `NativeShell::show` 밖으로 전파되어 검사 2의 첫 frame에서 실패합니다(코드로 확인, 실행하지 않음).

## 6. 원본과 다르게 둔 점과 감쌀 수 없는 영역

1. 감싸는 범위: 원본 루트는 `<App />` 전체(팔레트·대화상자·toaster·단축키·파일 drop 포함)를 감쌉니다. native 루트 경계는 창 내용 전체 rect를 그리는 `NativeShell::show`입니다(메인: 제목줄·rail·slot·사이드바·pane tree·문제 패널·상태 표시줄, 보조 창: 제목줄·탐색기·pane tree). 3.4 표의 셸 밖 앱 코드는 render 중 `self.submit`으로 host 명령을 바로 보내고 루트 상태를 바로 바꾸므로(결정 A의 조건 불충족, 10 문서 (d) 5.1·5.5) 경계 밖이고, 그 안 panic은 지금처럼 앱 종료와 hot-exit·세션 복원(shell-25)입니다. 그래서 루트 fallback 위에서도 오버레이(팔레트·키바인딩 편집기·대화상자·사용량 상세)·toast·상태 오류 배너·zen hint·파일 drop overlay가 그려지고 창 단축키·파일 drop이 동작합니다(원본은 App이 unmount되어 모두 사라짐). 이 앱 코드를 경계 안 읽기 + intent로 바꾸려면 앱 frame 흐름 전체를 다시 짜야 해 이 묶음 범위 밖입니다.
2. 셸 안의 경계 밖 영역: 3.2 표의 `&mut` host 작업 전부(탭 내용 전체: 텍스트 편집기의 입력·적용 단계, 터미널, 설정, AppFile, 미리보기, diff·ClaudeDiff, 검색 편집기, 로딩·거절 화면, 문제 패널, 탐색기 begin/finish, 상태 표시줄 준비/적용, 편집기 영역 begin/finish/discard, 아이콘 캐시, tooltip Provider)는 `uncaught`라 그 안 panic도 앱 종료입니다. 이유: 문서·undo(입력 단계), PTY 입력(되돌릴 수 없음), 설정·테마 명령, 모든 창이 공유하는 아이콘 캐시와 tooltip `Mutex`(panic 중 poison되면 다른 창도 실패)를 바꾸므로 잡으면 반쯤 바뀐 상태가 남습니다(기각된 C안의 위험). 그 안에 둔 영역 경계(편집기 그리기 단계 `EditorArea`)는 자기 `catch_unwind`가 먼저 잡으므로 그대로 동작합니다.
3. panic pass 처리: 루트가 잡은 pass의 셸 intent(탭 내용이 넣은 intent 포함)는 모두 버리고, 그 pass에 이미 끝난 `uncaught` host 작업(입력 단계 편집, 탐색기·상태 표시줄 적용, 탭 내용의 host 명령·변경 보고)은 유지합니다. 경계 밖에서 끝난 트랜잭션이라 결정 A와 앞 묶음 편집기 경계의 규칙과 같고, 변경 보고가 남아 hot-exit mirror가 저장됩니다(App 검사 3).
4. 재시도: 원본은 React 트리를 새로 mount(모듈 store 유지)하고, native는 메인 채택 결정대로 commands-ui 결정 1 A의 그 창 다시 적재(`reload_window`: 그 창 overlay이면 팔레트·키바인딩 편집기·대기 대화상자 닫기, popup·tooltip 초기화, `error_boundary::reset_viewport`로 그 창 모든 경계 새 mount, 그 창 toaster 비우기, 표시 재적재, 설정 카탈로그·자원 재조회, git 상태 새 mount, 그 창 프로젝트의 파일 색인·git cache·트리 재조회)입니다. 문서·undo·view 상태·터미널·LSP·레이아웃은 유지합니다(결정 1 A와 원본 reload의 차이는 16 문서 commands-ui-1 (b)).
5. `onCaught`(창 보이기): native 창은 생성 때부터 보이고(앱 소스에 `with_visible(false)`가 미리보기 WKWebView 하나뿐), 원본처럼 theme·locale 준비까지 숨기지 않으므로 할 일이 없습니다.
6. instance: 메인 `Id::NULL`, 보조 창 `Id::new((project, slot))`(사이드바 패널 보조 창과 같은 이름). 상태 id에 viewport가 들어가 창마다 독립이며, 보조 창 instance는 검사 주입이 그 창을 고르는 데 씁니다. `is_unmounted_while_hidden`은 참이지만 셸은 매 frame 그려지므로 창이 닫혔다 열릴 때만 새 mount입니다.
7. 셸 fallback이 덮는 rect는 셸에 주어진 `ui.available_rect_before_wrap()`입니다(메인 창 전체). 경계 뒤의 `allocate_rect(rect, hover)`는 원래 셸 끝에 있던 그대로입니다.

## 7. 판정과 남은 범위

- shell-12, commands-ui-82: partial(리뷰 반영으로 complete에서 정정, 8절). 원본 경계 8곳(루트, Welcome, Activity Bar, 상태 표시줄, 사이드바 패널 메인·보조, 편집기 영역 메인·보조)은 모두 배치했고 실제 App 경로·자동 검사가 있습니다. 그러나 편집기 영역·루트 경계는 부분 범위입니다: 편집기 영역 경계 안은 텍스트 편집기(File·Untitled·AppFile)의 그리기 단계뿐이고, 루트가 잡는 것은 셸 chrome의 직접 렌더 panic뿐입니다(6절 1·2).
- 남은 것: (1) 6절 1·2의 경계 밖 영역(터미널·설정·미리보기·diff·claudeDiff·검색 편집기 탭 내용, 편집기 입력·적용 단계와 peek·popup, 문제 패널, 탐색기 begin/finish, tooltip·아이콘 캐시, 셸 밖 앱 코드)을 읽기 전용 render + intent로 바꿔 경계 안에 넣는 일, (2) 20 문서 31-A2 완료 기준의 fallback 픽셀 대조(31-B3)와 절차 6의 release keypress→paint 측정(31-B4), (3) 판정 기준의 메인 결정(8.1).
- 범위 밖으로 남긴 것: 셸 밖 앱 코드와 `uncaught` host 작업(탭 내용, peek·popup 적용 단계 포함)을 읽기 전용 render + intent로 바꿔 경계 안으로 넣는 일. 지금은 그 안 panic이 앱 종료와 hot-exit 복구입니다.
- 실행하지 않은 검사: UI `snippet-parser`·`snippet-session` bun oracle(worktree에 `node_modules` 없음), 앱 전체 테스트(메인 병합 게이트). 새 사용자 문구는 없습니다(`errorBoundary.app`은 기존 카탈로그 키, `string_audit` 2건 통과).
- 운영 기록: 앱 lib 넓은 필터를 background로 실행할 때 출력 길이를 줄이려 명령 끝에 `| tail -40` 파이프를 한 번 붙였습니다(lane 셸 규칙 위반, 결과에는 영향 없음). 이후 명령은 규칙대로 단일 명령으로 실행했습니다.

## 8. 리뷰 반영 수정(2026-11-30)

리뷰의 차단 항목은 없었고, 과대 판정 3건과 비차단 10건을 실제 코드로 확인했습니다.

### 8.1 판정 정정(과대 판정 1·2)

- shell-12·commands-ui-82를 complete에서 partial로 낮췄습니다(기능표 두 행, 7절, 10·16·20 문서 갱신 줄).
- 근거 1(기준 충돌): 10 문서 3.3 (f)와 기능표 머리말은 "실기만 남으면 complete"이지만, 이 행의 설계 문서인 20 문서 31-A2 완료 기준은 "fallback 픽셀은 31-B3 실기로 확인합니다. 그 전까지 shell-12는 partial"이고 절차 6(31-B4 keypress→paint 지연 증가 없음)도 실행하지 않았습니다. 같은 frame 반영은 UI `editor-boundary` 4번과 App 검사(글자가 그 frame 그림에 나타남)로만 확인했습니다. 어느 기준을 따를지는 메인 결정이라 보수적인 쪽(20 문서)을 택했습니다.
- 근거 2(범위): 10 문서 3.3 (f)의 의도된 차이 목록은 "안별 panic pass 처리, 셸 밖 panic 종료, instance 규칙"입니다. 그러나 이 구현은 (d) 5.2의 "셸이 쓰는 `ShellSurfaces` 메서드를 지연 요청으로 바꾼 뒤 감쌈" 대신 `uncaught`를 써서, 셸 안의 탭 내용(터미널·설정·미리보기·diff·claudeDiff·검색 편집기)과 편집기 입력·적용 단계, peek·popup, 문제 패널, 탐색기 begin/finish, tooltip·아이콘 캐시의 panic도 앱 종료로 둡니다. 편집기 영역 경계 안은 텍스트 편집기(File·Untitled·AppFile)의 그리기 단계뿐이고 루트가 잡는 것은 셸 chrome의 직접 렌더 panic뿐입니다. 따라서 "원본 경계 8곳은 모두 배치, 편집기 영역·루트는 부분 범위"로 적었습니다. 이 영역들이 render 중 공유 상태를 바꾸는 지점은 3절 표 그대로입니다.

### 8.2 그리기 단계의 앱 provider 상태(과대 판정 3, 비차단 2)

- 정정: survey-split QA 3절 머리와 3.2 표를 "`EditorStore`는 읽기만, 앱 provider는 `&mut self`로 view 소유 위젯 상태를 바꿈"으로 고쳤습니다.
- 수정: `discard_editor_region`이 그 pane view의 문제 위젯 세션(`APP/editor-problems.rs` `State::close`, 새 3줄 메서드)과 AI 편집 세션(`editor_completion.inline_edit.close`, 기존)도 닫습니다. 두 상태는 그리기 단계의 problems `current`, completion `inline_edit`(poll)이 바꿉니다. 10 문서 3.3 (d) 2.7 (나)의 "panic이면 그 영역에 보이던 view 항목만 제거(새 mount)"와 같습니다.
- 리뷰 반박(일부): "locations `current`가 넣은 `ReadPeekModels`가 panic 뒤에도 남는다"는 실제와 다릅니다. provider의 `commands`는 `show_document`의 지역 `location_commands`(`domains/editor.rs` 5853, provider 5938)이고, `self.commands.append(&mut location_commands)`는 `let Some(output) = shown else { .. return }` 뒤에 있어 panic pass에는 append되지 않습니다. `preload`가 기록한 `attempted`는 discard의 `editor_locations.close(view)`가 세션째 지우므로 재시도 뒤 다시 선로드합니다. 코드 동작 `current`는 `&self`(그리기 3539는 `code_actions.as_ref()`)라 그리기에서 바뀌지 않습니다.
- 닫지 않은 것: 이름 바꾸기·코드 동작 controller(그리기에서 바뀌지 않음, view별 닫기 API 없음)와 AI 인라인 제안. editor-boundary QA 5.4 보강.

### 8.3 루트 fallback 동안 남는 drag 상태(비차단 5, 결함으로 확인)

- 증상(재현): 탭(또는 rail 프로젝트)을 끄는 중에 루트가 panic하면 fallback 동안 `window()`가 불리지 않아 `tab_drag`·`project_drag`의 press가 남습니다. 놓기·재시도 뒤 첫 frame의 `end_frame`이 남은 Active press를 그 pointer 위치의 떨구기로 해석해 `SplitTab`(탭)·`ReorderProjects`(rail)를 요청했습니다. 새 workbench 검사가 수정 전 코드에서 두 경우 모두 그 intent로 실패했습니다(rail 쪽은 `project_drag::discard` 줄만 빼고 다시 실행해 확인).
- 원본: 루트 경계가 잡으면 `<App />`이 unmount되어 dnd-kit `DndContext`의 drag 상태도 사라지고 재시도는 새 mount입니다.
- 수정: `NativeShell::show`가 `Outcome::Caught | Fallback`인 pass에 그 viewport의 `tab_drag::discard`와 메인 창이면 `project_drag::discard`(둘 다 `Memory::default()`로 되돌리는 새 `pub(crate)` 함수, `UI/tab-drag.rs`·`UI/project-drag.rs`)를 부릅니다. project drag memory는 viewport 구분이 없고 rail은 메인 창에만 있어 보조 창 fallback은 건드리지 않습니다.
- 검사: workbench `루트_fallback은_진행_중인_탭과_프로젝트_drag를_버려_재시도_뒤에_떨구지_않는다`(두 pane 탭 drag를 오른쪽 pane 가장자리로, rail 첫 프로젝트를 둘째 위로 끄는 중 `inject_panic(App)` → fallback 중 놓기 → 재시도 `ReloadWindow` → 다음 frame에 같은 위치로 pointer를 옮겨도 떨구기·재정렬 intent 없음, drag 아님).

### 8.4 기타 반영

- 1회성 요청의 panic 경로(비차단 3): survey-split QA 6.4에 `take_scroll_restore`·`take_selection_reveal`·`take_formatting_scroll`·`take_display`가 panic pass에도 소비되고 되살리지 않는 이유를 더했습니다.
- 경계 앞 출력 잘라내지 않음(비차단 4): editor-boundary QA 5.6에 의도된 차이와 근거를 더했습니다.
- 성능(비차단 6): `show_document`의 panic 판정용 revision을 `documents().snapshot(document)`(`DocumentKey`·metadata 복제와 dirty 계산의 rope 비교) 대신 `documents().versions()`에서 찾습니다(`document_revision` 지역 closure, 진입 전·후 두 곳).
- 병합 충돌 위험(비차단 7): `application-editor-boundary-tests.rs` mod 선언 위치(colors와 minimap 사이)는 rustfmt `reorder_modules`의 알파벳 정렬 결과입니다. 이번 수정이 더한 공용 파일 변경은 `APP/editor-problems.rs` `impl State` 끝의 `close` 3줄, `UI/tab-drag.rs`·`UI/project-drag.rs`의 `discard` 3줄씩, `UI/shell.rs` `show`의 `Caught | Fallback` 분기, `domains/editor.rs` `discard_editor_region` 2줄과 `show_document` revision 2곳입니다. 기능표 상단 합계(shell·commands-ui complete 수)는 규칙대로 건드리지 않았고, 이번 정정으로 두 행이 partial이 되었으니 메인 병합 때 합계를 함께 맞춰야 합니다.
- 흔들림(비차단 8): 7절에서 1회 실패한 `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`는 이번 넓은 필터 실행(8.6)에서 통과했습니다. 메인 병합 게이트에서 baseline과 한 번 더 비교하길 권합니다.

### 8.5 테스트 부채

- 그리기 중간 panic(비차단 9): UI `editor-boundary` 5번 `그리기_단계_중간의_실제_panic은_그때까지_기록한_포인터_쓰기를_버리고_입력_편집만_남긴다`를 더했습니다. 들여쓰기 접기 header가 있는 문서에서 gutter hover로 접기 control을 띄운 뒤, 같은 frame에 글자 입력 + 둘째 줄 누름을 보내고 그리기 단계의 fold control 칠하기(포인터 쓰기 `ViewWrite::Pointer` 기록 뒤, `editor_surface.rs` 3656 → 3905)에서 실제 panic을 냅니다. 대조군(panic 없음)은 그 frame에 칠하기가 불리고 선택이 둘째 줄 끝으로 가며, panic 쪽은 두 pass 모두 fallback, 입력 편집과 revision +1만 남고 선택은 입력 단계 결과(글자 뒤), 위젯 상태 없음, stack에 원래 메시지입니다. 이미 구현된 동작의 특성 검사라 실패 단계는 없습니다.
- 남은 부채: (1) 이름 바꾸기 입력·코드 동작 메뉴·AI 인라인 제안이 재시도 뒤 다시 보일 수 있는 차이(editor-boundary QA 5.4)를 닫는 검사와 구현, 조건: 그 위젯을 연 채 그리기 panic, 위험: 원본과 달리 재시도 뒤 popup이 남음, 시점: 편집기 popup의 경계 안 이동 때. (2) 실제 App에서 그리기 중간 panic(앱 provider 안 panic)을 만드는 주입 지점이 없어 App 검사는 `inject_instance_panic`(contents 끝)만 씁니다. 조건: 앱 provider가 그리기 중 panic, 위험: discard가 닫지 않는 provider 상태가 남음, 시점: 경계 범위 확대 때.

### 8.6 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary`를 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2 루트_fallback은`(수정 전) | 1 실패: `[Mutate(SplitTab { .. edge: Right .. })]`. `project_drag::discard` 줄만 뺀 상태: `[ReorderProjects([..])]`로 실패 |
| 같은 명령 `루트`(수정 뒤) | 3 통과 |
| 앱 lib `-- --test-threads=2 editor_boundary_tests::실제_app은_편집기_그리기_panic에서`(수정 전) | 1 실패: `!has_problem_widget(.., left)` 단언 |
| 앱 lib `-- --test-threads=2 editor_boundary_tests error_boundary_tests string_audit`(수정 뒤) | 13 통과(새 App 1건 포함) |
| UI `--test editor-boundary -- --test-threads=2` | 5 통과(새 그리기 중간 panic 1건 포함) |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary --test editor_surface -- --test-threads=2` | lib 292, `editor-boundary` 5, `editor_surface` 88, `workbench` 52 통과 |
| UI `cargo test --features native-host,inspection --no-fail-fast -- --test-threads=2 --skip snippet_` | lib 289, 통합 460 통과. `snippet-parser` bun oracle 1건만 worktree에 `node_modules`가 없어 실패(무관, 메인 게이트) |
| 앱 lib, 5절과 같은 넓은 필터(seams editor·preview 필터 + `error_boundary auxiliary_window domains::commands application::tab_drag_tests application::shell_dialogs_tests application::explorer_views_tests application::terminal_agent_tests`, 휴지통 검사 3개 `--skip`, `--test-threads=2`) | 687 통과, 실패 0 |
| `cargo check --all-targets --features native-host,inspection`(UI), `cargo check --all-targets`(앱) | 통과, 경고는 5절과 같은 기존 것 |
| remote-web `--target wasm32-unknown-unknown --lib`, `--tests --features inspection` | 둘 다 통과(remote-web·editor crate 기존 경고만). 공개 시그니처 변경 없음(새 함수는 모두 `pub(crate)`) |
| `cargo fmt -- --check`(UI, 앱) | 통과(새 검사 코드 5곳을 rustfmt 결과대로 Edit로 고친 뒤) |
