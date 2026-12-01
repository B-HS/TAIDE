# boundary-2 lane 1/4 tab-contents-a: 공용 단계 구조, 공유 provider 안전화, 터미널·설정·앱 파일 탭 내용 경계 (shell-12, commands-ui-82)

> 작성일: 2026-12-01 · lane `lane/boundary-2`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-2`) · 근거: 메인 채택 결정(2026-12-01 사용자 결정 4번 "원본 범위 전체", `docs/acknowledge/2026-12-01-native-user-decisions.md`), `docs/handoff/native-completion/20-gates-31-33.md` 31-A2, `docs/handoff/native-completion/10-remaining-shell.md` 3.3절, 앞 묶음 QA `2026-11-30-native-lane-boundary-root-boundary.md`(3절 조사 표, 6절, 7절, 8.5절 부채), `2026-11-30-native-lane-boundary-survey-split.md`·`2026-11-30-native-lane-boundary-editor-boundary.md`(단계 규칙)

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 이 묶음 판정은 두 행 모두 partial입니다(7절).
- 이 묶음: 범위 1~5 중 구조 기반(지역 출력과 적용 단계의 공용 형태 `PaintStage`, inspection 그리기 중간 주입 지점, 실기 유발 수단), 범위 4(공유 provider 안전화: tooltip Provider, 아이콘 텍스처 캐시, 터미널 세션 snapshot 잠금), 범위 1의 일부(Terminal·Settings·AppFile 탭 내용과 텍스트 편집기 그리기 단계 중간 주입 지점).
- 다음 묶음으로 남긴 것: 범위 1의 나머지(미리보기 전 종류, Diff·ClaudeDiff, SearchEditor, File 로딩·거절·실패·삭제된 원본 화면, Untitled 로딩·실패, 텍스트 편집기 peek·popup), 범위 2(프로젝트 편집기 영역 경계: 탭 바·pane tree·분할 경계·문제 패널), 범위 3(탐색기 begin/finish·상태 표시줄 준비/적용의 경계 안 전환), 범위 5(루트 경계의 셸 밖 UI).

## 2. 원본 동작 근거

- `src/widgets/app-shell/project-shell.tsx` 156행, 보조 창 `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 138행: `errorBoundary.editorArea`가 `EditorArea` 전체(pane tree, 탭 바, 모든 종류의 탭 내용, 문제 패널)를 감쌉니다(메인 확인, 메인 채택 결정의 "원본 범위").
- `src/shared/ui/error-boundary.tsx` 32-126: render·lifecycle 오류만 잡아 그 subtree를 fallback(`role='alert'`, 영역 라벨, `errorBoundary.description`, 개발 빌드 stack, `common.retry`)으로 바꾸고 재시도는 새 mount입니다. 이벤트 handler·비동기 오류는 잡지 않습니다. 그래서 native에서 경계가 대응하는 것은 그리기 단계의 panic이고, 입력 처리·tick·host 응답 처리의 panic은 지금처럼 앱 종료 뒤 hot-exit 복구입니다(메인 채택 결정).
- 터미널 탭 내용: 원본은 xterm 인스턴스를 가진 `TerminalView` 컴포넌트가 경계 안에 있고, remount는 새 xterm을 같은 PTY 세션에 다시 붙입니다(세션 store 유지, xterm 선택·스크롤·메뉴는 새로 시작). 설정 탭: `SettingsView`의 대화상자·초안·테마/스니펫 편집기는 컴포넌트 지역 상태라 remount에서 사라지고 설정 값(store)은 남습니다.

## 3. 조사 표: 현재 코드 기준 경계 안과 밖

root-boundary QA 3절 형식입니다. 이 묶음에서 바뀐 행에 "(이번)"을 붙였습니다.

### 3.1 셸 자체 렌더(`UI/shell.rs`, 루트 경계가 잡음)

| 영역 | 렌더 중 바꾸는 것 | 분류 | 루트 처리 |
| --- | --- | --- | --- |
| 제목줄·rail 틀·slot tree·slot 헤더·분할 경계·pane tree·탭 바·drag 피드백·pane 안 Welcome·읽기 전용 host 조회 | root-boundary QA 3.1과 같음 | egui 상태, intent, 읽기 | 경계 안 |
| (이번) 아이콘(`rail_icon`·`DeferredIcon::paint`·slot 헤더 root 누락, `tab_icon`·drag 유령, `title_branch_icon`)과 tooltip(rail 지연 tooltip, slot 헤더 경고·닫기, 탭 바 `+`, 에이전트 아이콘, 탭 닫기) | 아이콘 텍스처 캐시(완성된 항목만 들어감), tooltip Provider(잠금 poison 회복), `failure_log` | 공유 캐시(안전), 공유 상태(안전) | 경계 안(`uncaught` 제거, 4.1) |

### 3.2 셸이 부르는 `&mut` host 작업 중 `error_boundary::uncaught`로 남은 것

| 호출(`UI/shell.rs`) | 앱 구현 | 바꾸는 상태 | 남은 이유 |
| --- | --- | --- | --- |
| `prepare_status_bar` / `apply_status_bar` / `discard_status_bar` | `APP/application.rs` | 문제·IDE·사용량 아이콘 준비, slot 문제 패널 토글, `commands`, `system_usage.detail_open` | 범위 3, 다음 묶음 |
| `begin_explorer` / `finish_explorer` / `discard_explorer` | `domains/explorer_search.rs` | 탐색기 상태, clipboard owner, `EditorStore` 선택, 트리 조회 | 범위 3, 다음 묶음 |
| `problems_panel` | `domains/editor.rs` | 문제 패널 view 상태, `problem_opens`, `commands` | 범위 2, 다음 묶음 |
| `begin_editor_region` → `tab_content` → `finish`/`discard_editor_region` | `domains/editor.rs` | 3.3 표 | 탭 종류별 입력·적용 단계는 경계 밖이 맞고(입력·host 효과), 그리기 단계는 `tab_content` 안에서 각자 pane 경계(`Region::EditorArea`, instance = pane id)로 들어갑니다. 남은 탭 종류는 3.3의 "밖" 행 |

### 3.3 `tab_content`의 탭 종류별

| 탭 | 입력 단계(경계 밖) | 그리기 단계(경계 안) | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| File·Untitled·AppFile 텍스트 편집기 | `EditorStore` 문서·undo·선택·IME, 1회성 요청 | `&EditorStore` 읽기, `ViewWrite` 기록, provider view 상태 | 뷰 상태·표시 cache·peek·popup, `changed_documents`·`SetDirty`·focus·keymap 대상 | 그리기 단계 안(앞 lane). (이번) 그리기 closure 끝에 inspection 주입 지점. peek·popup은 적용 단계(경계 밖, 남음) |
| (이번) Terminal | 팔레트 초기화, 입력 flush, interact·focus 요청, attach·restart 진행 표시(`attaching`), 시작 전 입력 buffer, 세션 색 설정, geometry·resize 명령, view reconcile·마우스 등록, focus 보고, 키 routing·keymap 동작·PTY 입력, focus 잃음 보고, 포인터·휠 보고 | 상태 화면(실패·종료 문구, 재시작 버튼), context menu(그림·선택), `select_pointer`(view 선택), 격자 그리기(`session.snapshot` 읽기), 링크 표시와 링크 명령 기록 | 메뉴 동작(복사·붙여넣기·전체 선택·지우기·분할·새 터미널·종료), 링크·메뉴 명령, 재시작(`failed` 제거·`attaching`·`RestartTerminal`/`AttachTerminal`), 오류 기록 | 경계 안 |
| (이번) Settings | `focused` 해제, `Views::prepare`(view mount, 아이콘 준비, 자원 관찰·요청, 카탈로그 적재 요청), `sections::Data::checkpoint` | `Views::paint_with_host`(owner view 상태, 출력, 공유 section data 쓰기) | tooltip trigger, 설정 변경·테마·스니펫·폴더 명령, 적재 요청, 오류, keybindings·settings.json·앱 파일 열기 | 경계 안. panic이면 `Views::discard`(owner view 제거, section data를 checkpoint로 되돌림), 준비 단계의 적재·자원 요청은 보냄 |
| (이번) AppFile 적재 전·실패 | `app_file_views.begin`(문서 부착, 적재 요청 제출) | 배경, `editor.openFailed` 문구 | 없음 | 경계 안 |
| File 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패 | `tab_content` 안 | (경계 없음) | `load_files`, `commands`, `save_missing_drafts`, `load_untitled` | 밖(다음 묶음) |
| 미리보기(PDF·HWP·발표·스프레드시트·이미지·웹·미디어·markdown) | | (경계 없음) | 캐시, tooltip, `commands`, `preview_output`, `web_placements` | 밖(다음 묶음) |
| Diff·ClaudeDiff | | (경계 없음) | diff 편집기가 `&mut EditorStore`로 문서 편집, `git_editors` | 밖(다음 묶음) |
| SearchEditor | | (경계 없음) | `search_editors` | 밖(다음 묶음) |

### 3.4 셸 밖 앱 코드(루트 경계 밖)

root-boundary QA 3.4 표와 같습니다(범위 5, 다음 묶음).

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/error-boundary.rs`
    - `inject_paint_panic(context, region, instance)`와 `paint_point(context)`(둘 다 `#[cfg(any(test, feature = "inspection"))]`, 제품 빌드에 없음): `show_instance`가 contents를 실행하는 동안 thread-local `ACTIVE` 목록에 `(region, instance)`를 넣고(`Active` guard, unwinding에도 뺌), `paint_point`는 가장 안쪽 경계의 주입만 그 자리에서 panic으로 터뜨립니다. 호스트는 instance를 넘길 필요가 없고, 기존 `inject_instance_panic`(contents 끝)과 달리 그리기가 영역 상태와 출력을 쓴 뒤의 panic을 실제 App에서 만들 수 있습니다(root-boundary QA 8.5 부채 2).
- `src/editor_surface.rs`: 그리기 단계 closure 끝(`Ok(Painted { .. })` 직전, 앱 provider 호출과 `ViewWrite` 기록 뒤)에 `paint_point`.
- `src/tooltips.rs`(범위 4): 12곳의 `lock().expect("native tooltip owner is available")`를 `Provider::viewports()`로 바꿨습니다. 잠금이 poison이면 `clear_poison` 뒤 안쪽 값을 씁니다. 근거: 모든 창이 이 Provider를 공유하므로 panic 하나가 모든 창의 다음 잠금을 실패시키던 지점이고, trigger 기록은 그 창 다음 pass가 갱신하거나(`seen`) 지우므로(begin/finish frame) 반쯤 바뀐 상태의 비용은 tooltip 하나의 열림 상태뿐입니다. Provider는 호출자 코드를 잠금 안에서 부르지 않으므로(잠금은 각 메서드 안 block) 호출자 panic은 poison을 만들지 않습니다.
- `src/glyph-icons.rs`(범위 4, 변경 없음): `Icons::prepare`는 `Entry::Vacant`에 래스터화가 끝난 텍스처만 넣습니다(682~705행). `navigation-icons.rs` `raster`도 같습니다(301~316행). 그래서 경계 안에서 panic해도 캐시에는 완성된 항목만 남고 다른 창이 그대로 씁니다.
- `src/shell.rs`(범위 4): 위 두 provider를 부르는 셸 호출 10곳(`DeferredIcon::paint`의 `rail_icon`, rail tooltip, drag 유령 `tab_icon`, `title_branch_icon`, slot 헤더 아이콘·tooltip 2, 탭 바 `+` tooltip, 탭 `tab_icon`, 에이전트 tooltip, 탭 닫기 tooltip)의 `uncaught`를 지웠습니다. 앱 구현(`APP/application.rs` `rail_icon`·`tooltip`, `domains/editor.rs` `tab_icon`, `domains/git.rs` `title_branch_icon`)이 바꾸는 것은 아이콘 캐시·tooltip Provider·`failure_log`(경고 기록 집합)뿐이라 이제 그 안 panic은 루트 경계(창 fallback)가 잡습니다. 수정(2026-12-01 리뷰 반영): rail 지연 아이콘과 rail tooltip은 원본처럼 ActivityBar 경계(`errorBoundary.sidebar`) 안으로 옮겼습니다(root-overlays-verdict QA 10절).
- `src/settings-view.rs`: `show_sections`를 `Views::prepare`(공개, view mount·아이콘 준비·자원 관찰과 요청·카탈로그 적재 요청, `Err`면 그리지 않음)와 `paint`(push_id 그림과 편집기 전환)로 나눴고, 공개 `paint_with_host`와 `discard(owner, checkpoint)`(owner view 제거 + section data 되돌림)를 더했습니다. 기존 `show`·`show_with_host`는 같은 순서로 두 단계를 바로 이어 결과가 같습니다(동결 remote-web 시그니처 유지).
- `src/settings-sections-data.rs`: `Data::checkpoint`/`restore`와 `Checkpoint`. 그리기가 바꿀 수 있는 것(요청 queue 길이, busy·hooks busy, AI 토큰 저장 순번, omlx·원격 접근 관찰, plugin·vsix 진행 표시, pick, vsix·owner ticket, 모든 query slot의 generation·fetching·invalidated·observed_at, hooks slot 목록)만 기록하고 가져온 값은 복제하지 않습니다(매 frame 큰 복제 없음). 되돌리면 panic pass가 시작한 동작·조회 요청은 보내지지 않고 진행 표시도 남지 않습니다. 그 pass가 가져간 owner·vsix 사건은 그 owner view가 새 mount로 바뀌어 받을 곳이 없으므로 되살리지 않습니다(원본도 그 결과를 컴포넌트 상태로 두어 remount로 사라짐, 근거는 root-overlays-verdict QA 10.2절).

### 4.2 터미널 crate(`native/taide-native-terminal`)

- `src/session.rs` `SharedTerminal::snapshot`(범위 4 연장): 읽기 closure를 잠금 안에서 `catch_unwind`로 실행하고 잠금을 정상적으로 놓은 뒤 같은 payload로 `resume_unwind`합니다. 격자 그리기는 이 잠금 안에서 실행되므로, 이전에는 그리기 panic이 세션 잠금을 poison시켜 PTY 출력 reader와 remount된 view가 모두 "native terminal owner is poisoned"로 실패했습니다(경계가 잡아도 세션 store가 깨짐). reader는 `&` 빌림만 받으므로 상태는 온전합니다.

### 4.3 앱(`native/taide-native-app`)

- `src/domains/editor.rs`(공용 형태): `pub(crate) trait PaintStage { fn paint(ui, rect, paint) -> Option<T> }`, `Direct`(경계 없음), `AreaStage`(지금 그리는 pane의 `editor_area`로 `show_instance(Region::EditorArea, pane)`, `Shown`일 때만 `Some`), `AppSurfaces::area_stage()`. 탭 내용 호스트는 입력을 먼저 적용하고, 그리기는 이 stage 안에서 공유 상태를 읽기만 하며 자기 view 상태와 반환값만 쓰고, 반환값(지역 출력)은 `Some`일 때만 적용하며 `None`이면 버리고 그 view 상태를 새 mount로 만듭니다.
- `src/terminal_surface.rs`: `show_with_keymap`은 `show_staged(.., &mut Direct)`이고(기존 호출·검사 그대로), `show_staged`가 3.3 표대로 나눕니다. context menu는 `MenuEffect`를 돌려주고 `apply_menu_effect`가 적용 단계에서 실행하며(`Clear`의 `clear_current_row` 같은 공유 세션 변경 포함), 링크 명령은 지역 `Painted.commands`에 모읍니다. `remount_painted`는 그 창 view의 메뉴(popup 닫기)·선택·링크 press·클릭 수·drag·스크롤 위치·커서 깜빡임·링크 cache·오류를 지우고 세션·보낼 입력·focus·포인터 보고 상태는 남깁니다. 같은 frame 반영: PTY로 가는 모든 입력은 그리기 전에 쓰입니다.
- `src/domains/terminal_agent.rs` `show_terminal_tab`: `show_staged(.., &mut self.area_stage())`.
- `src/domains/settings.rs` `show_settings_tab`: `prepare` → `checkpoint` → `AreaStage` 안 `paint_with_host`(+ 주입 지점) → `Some`이면 준비 단계의 적재·자원 요청을 합쳐 `apply_settings_tab`(원래 적용 코드를 옮긴 메서드), `None`이면 `discard` 뒤 준비 단계 출력만 적용합니다. 자원 요청은 공유 자원 cache에 대기로 표시되므로 panic pass에도 보내야 멈추지 않습니다.
- `src/domains/settings.rs` `show_app_file_tab`: 문서가 있으면 기존 `show_document`(경계 안 그리기), 없으면 배경·실패 문구를 `AreaStage` 안에서 그립니다(+ 주입 지점).
- `src/domains/editor.rs` `arm_manual_paint_panic`(`#[cfg(feature = "inspection")]`만): 9절.
- 검사 `src/application-tab-boundary-tests.rs`(새 파일, `domains/editor.rs` 끝 선언): 5절.

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-2`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| 터미널 crate `cargo test --lib snapshot_reader` | 1 통과(새 검사) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests`(첫 실행) | 2 통과, 1 실패: 설정 스위치가 기본 검사 화면(800px 높이) 밖 y=1276에 있어 클릭이 닿지 않음(검사 고정물 문제). 새 검사 파일의 화면 높이를 1800으로 바꾼 뒤 |
| 같은 명령(재실행) | 3 통과 |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary --test editor_surface -- --test-threads=2`(첫 실행) | lib 319 통과·1 실패: 새 tooltip 검사의 다른 창 frame에 `RawInput.viewports`가 없어 egui가 "Failed to find current viewport"로 panic(검사 코드 결함). viewport 정보를 넣은 뒤 |
| 같은 명령 `--no-fail-fast`(재실행) | lib 320, `editor-boundary` 5, `editor_surface` 88, `workbench` 52 통과 |
| 앱 lib `-- --test-threads=2 terminal settings tooltip tab_boundary_tests editor_boundary_tests error_boundary string_audit context_menu_tests app_file auxiliary_window`, 휴지통 검사 3개 `--skip` | 252 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음) |
| 앱 `cargo test --test terminal-host -- --test-threads=2`(터미널 메뉴 검사 위치) | 55 통과 |
| 터미널 crate `cargo test --lib -- --test-threads=2` | 5 통과 |
| 터미널 crate `cargo test --tests -- --test-threads=2` | lib 5와 통합 대상 11개 35건 통과 |
| `cargo fmt -- --check`(UI, 앱, 터미널 crate) | rustfmt 차이(새 코드 7곳)를 Edit로 고친 뒤 세 crate 모두 통과. 고친 것은 공백·줄바꿈뿐이라 위 검사 결과는 그대로 유효합니다 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(vendored egui, editor crate deprecated, `tests/workbench.rs` 2203 `mut`) |
| 앱 `cargo check --all-targets` | 통과, 경고는 기존 것(`editor-code-actions.rs` 454, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 `cargo check --lib --features inspection`(실기 유발 수단 코드) | 통과, 경고는 기존 것 |
| remote-web `--target wasm32-unknown-unknown --lib`, `--tests --features inspection` | 둘 다 통과(remote-web 소스의 기존 경고만, UI crate 진단 없음). remote-web이 쓰는 공개 시그니처(`settings_view::Views::show`, `NativeEditor`, `EditorOutput`, `NativeShell::show`)는 그대로이고 새 공개 API(`Views::prepare`·`paint_with_host`·`discard`, `Data::checkpoint`·`restore`, `inject_paint_panic`·`paint_point`)를 더하기만 했습니다 |

새 검사:

1. App `실제_app은_터미널_그리기_panic을_그_pane만_fallback으로_바꾸고_메뉴_동작을_버리며_세션과_그_frame_입력을_유지하고_재시도로_새로_mount한다`: 왼쪽 pane 터미널(`/bin/cat`), 오른쪽 파일 편집기, 탐색기 보임. 터미널 클릭·타자로 PTY 반향 확인 → 오른쪽 클릭으로 context menu(`terminal.copy` 문구) → 같은 frame에 `inject_paint_panic(EditorArea, 왼쪽 pane)` + "새 터미널" typeahead + Enter. 그 frame에 fallback 문구 3개, alert가 터미널 안 점을 덮고 오른쪽 편집기 본문과 겹치지 않음, 탐색기 행과 상태 표시줄 문제 토글 노드 유지. 이후 4 frame 동안 fallback 유지·메뉴 문구 없음, 왼쪽 pane 탭 수 그대로(메뉴 동작 버림). 재시도 뒤 alert 없음·메뉴 다시 안 열림(새 mount), 세션은 같은 `Arc`. 다시 클릭 후 타자 `cd` + 주입 → fallback 중에 PTY 화면에 `cd`(panic frame 입력이 그 frame 입력 단계에서 쓰임, fallback 동안에는 터미널 입력 단계가 돌지 않음), 세션 같은 `Arc`. 두 번째 재시도 뒤 타자 `ef` 반향.
2. App `실제_app은_설정_그리기_panic을_그_pane만_fallback으로_바꾸고_그_frame_변경을_버리며_설정값을_유지하고_재시도로_새로_mount한다`: 왼쪽 Settings, 오른쪽 파일. `settings.followSystemTheme` 스위치 클릭 + 주입 → fallback(스위치 위치를 덮음), 오른쪽 편집기·탐색기·상태 표시줄 유지, owner view 제거(`inspection().get(owner)` 없음), 4 frame 뒤에도 `follow_system_theme` 그대로. 재시도 뒤 새 mount 번호가 이전보다 크고 값은 그대로, 다시 누르면 값이 바뀜.
3. App `실제_app은_앱파일_편집기_그리기_중간_panic을_그_pane만_fallback으로_바꾸고_입력_편집을_유지하며_재시도로_새로_mount한다`: 왼쪽 AppFile(settings.json, 텍스트 편집기), 오른쪽 파일. 같은 frame에 `x` 입력 + 주입 → 그리기 closure 끝의 주입 지점(provider 호출 뒤)에서 panic, fallback·다른 pane 유지, 문서는 입력 단계 편집(`x` + 원문) 유지, 다음 frame 본문 위젯 없음. 재시도 뒤 본문 다시 mount, `z` 입력이 이어짐.
4. UI lib `paint_point는_가장_안쪽_경계의_주입만_그_자리에서_터뜨리고_뒤의_출력과_바깥_경계를_남긴다`: 루트 안 사이드바 경계, 두 경계에 모두 주입 → 안쪽만 Caught 뒤 Fallback, 주입 지점 뒤 코드는 실행되지 않음, 바깥은 계속 Shown이고 바깥 주입은 소비되지 않음.
5. UI lib `restore는_panic난_그리기가_시작한_조회와_동작을_보내지_않고_진행표시를_되돌린다`: checkpoint 뒤 조회 2개·plugin 다시 읽기·hooks 설치·pick·owner ticket → restore 뒤 checkpoint 전 요청만 남고 진행 표시·pick·ticket이 되돌아가며, 다시 관찰하면 같은 generation으로 조회하고 checkpoint 전부터 조회 중인 slot은 다시 요청하지 않음.
6. UI·앱 lib(같은 파일을 두 crate가 포함) `tooltip_provider는_잠금을_쥔_panic_뒤에도_poison을_풀고_다음_frame과_다른_창에서_동작한다`: 잠금을 쥔 panic으로 poison → 다음 frame에 poison이 풀리고 지연 뒤 tooltip이 열리며 다른 창 frame도 동작.
7. 터미널 crate `snapshot_reader의_panic은_잠금을_poison하지_않고_출력과_다음_snapshot을_유지한다`.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`/`show_auxiliary_windows` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_terminal_tab`(`Views::show_staged`) / `show_settings_tab` / `show_app_file_tab` → `AreaStage::paint` → `error_boundary::show_instance(Region::EditorArea, pane)`. App 검사 1~3이 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 `inject_paint_panic`·`paint_point`가 없어 새 검사가 컴파일되지 않고, 주입 지점이 있더라도 터미널·설정·앱 파일 그리기는 경계 밖(`uncaught` 안)이라 panic이 검사 스레드를 끝내 fallback 단언 전에 실패합니다. 세션 snapshot 검사는 이전 코드에서 `is_poisoned()`가 참이라 실패합니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 탭 내용 그리기마다 `show_instance` 하나(`catch_unwind`와 `scope_builder`), 터미널 세션 `snapshot`마다 `catch_unwind` 하나, 설정 그리기마다 `Checkpoint`(요청 수, busy 지도 두 개, 스칼라, slot 상태 9개와 hooks slot 상태, 가져온 값 복제 없음)입니다. inspection 주입 지점·`ACTIVE` 목록은 제품 빌드에 없습니다. 키 입력의 같은 frame 반영: 터미널 PTY 입력은 그리기 전에 쓰이고(App 검사 1), 텍스트 편집기는 앞 lane 단계 그대로입니다(App 검사 3의 입력 편집).

## 6. 원본과 다르게 둔 점(근거)

1. pane 단위 경계: 원본 경계는 편집기 영역 전체이고 native는 지금 pane별입니다. 메인 채택 결정 범위 2대로 바깥 영역 단위 instance는 다음 묶음에서 더하고 pane 단위는 안쪽 경계로 남깁니다(한 pane 탭 내용 장애가 다른 pane을 가리지 않는 것은 원본보다 나은 점이라 유지).
2. 터미널 메뉴 동작의 그림: 메뉴 선택(복사·전체 선택·지우기 등)은 이제 적용 단계에서 실행되므로 전체 선택 강조와 지운 줄은 다음 frame 그림에 나타납니다(이전에는 같은 frame). 원본도 메뉴 click handler 뒤 xterm이 다음 animation frame에 다시 그립니다. 키 입력의 같은 frame 반영은 바뀌지 않았습니다(PTY 입력은 그리기 전).
3. 터미널 keymap 동작과 focus·`FocusPane`: 키 routing에서 나오는 keymap 동작(`keymap_actions`)과 입력 단계 response의 focus·클릭(`focused`, `FocusPane`)은 키 입력처럼 입력 단계 결과로 보고 panic pass에도 남깁니다. 원본에서도 키 handler와 클릭 handler는 render 오류와 무관하게 실행됩니다.
4. 설정 그리기 중 클릭: panic pass의 설정 변경·section 동작(저장, 설치, 시험 알림 등)은 버립니다(메인 결정 "그 pass 출력 버림", 편집기 포인터 선택과 같은 규칙). 원본 React는 click handler가 render 전에 실행되므로 그 동작이 남는다는 점이 다릅니다. immediate mode에서는 클릭 판정이 그리기 안에서 일어나 구분할 수 없어 결정 규칙을 따랐습니다.
5. 설정 준비 단계 요청: panic pass에도 카탈로그 적재·자원 요청은 보냅니다. 자원 cache가 대기로 표시해 두지 않으면 멈추기 때문이고, 카탈로그 응답은 지워진 owner에 맞지 않아 버려집니다(`Views::accept`가 owner를 찾지 못함).
6. tooltip Provider poison 회복: panic 뒤 반쯤 바뀐 trigger 기록을 쓰는 대신 그 창 다음 pass가 기록을 다시 세웁니다. 원본에는 공유 잠금이 없습니다.
7. 셸 아이콘·tooltip 호출의 `uncaught` 제거: 그 안 panic은 이제 앱 종료가 아니라 루트 경계의 창 fallback입니다(원본에서 아이콘·tooltip render 오류는 `errorBoundary.app` 또는 그 안 경계가 잡음). 탭 바 안의 호출은 범위 2의 프로젝트 편집기 영역 경계가 들어오면 그 경계가 잡습니다.
8. 터미널 세션 `snapshot`의 unwind 처리는 경계가 없는 호출자(호스트 작업, 검사)에게도 같습니다: reader panic은 그대로 호출자에게 다시 던져지고 잠금만 poison되지 않습니다. 쓰기 경로(`advance`, `resize` 등)는 바꾸지 않았습니다.

실행하지 않은 검사: UI `snippet-parser`·`snippet-session` bun oracle(worktree에 `node_modules` 없음, 이 변경과 무관), 앱 전체 테스트(메인 병합 게이트). 알려진 흔들림 2건(`ai_completion_tests`, `startup_tests`)은 이번 필터에 들어가지 않았습니다.

## 7. 판정과 남은 범위

- shell-12, commands-ui-82: partial. 이번 묶음으로 그리기 단계 경계 안에 들어온 것: Terminal·Settings·AppFile(적재 전·실패) 탭 내용, 셸 chrome의 아이콘·tooltip 호출(루트 경계). 공유 provider(tooltip Provider, 아이콘 캐시, 터미널 세션 snapshot 잠금)는 경계 안에서 panic해도 다른 창·다음 frame·PTY reader를 깨뜨리지 않습니다.
- 남은 것: (1) 범위 1 나머지(미리보기 전 종류, Diff·ClaudeDiff, SearchEditor, File 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패, 텍스트 편집기 peek·popup 적용 단계), (2) 범위 2 프로젝트 편집기 영역 경계(탭 바·pane tree·분할 경계·문제 패널, 메인 slot·보조 창), (3) 범위 3 탐색기 begin/finish·상태 표시줄 준비/적용의 경계 안 전환, (4) 범위 5 루트 경계의 셸 밖 UI(가)(나). 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트 항목입니다.

## 8. 테스트 부채

1. 터미널 상태 화면(실패·종료)의 재시작 버튼 클릭 pass panic: 경로는 같은 `stage.paint`이고 `None`이면 재시작 효과를 건너뛰지만 실제 App 검사는 없습니다. 조건: 종료된 세션 화면에서 재시작 클릭과 같은 frame에 그리기 panic. 위험: 재시작이 실행되면 원본 remount와 달리 세션이 바뀜(코드상 `restart == Some(true)`일 때만 실행). 시점: 다음 묶음에서 터미널 재시작 버튼 검사(`application-terminal-agent-tests.rs` `status_message` helper)를 재사용할 때.
2. 터미널 링크 명령(`ResolveTerminalFileLinks`·`OpenTerminalUrl`·`OpenTerminalFile`)의 panic pass 폐기: 같은 지역 `Painted.commands`로 모이므로 메뉴 동작 검사와 같은 경로지만 링크 hover·클릭을 만드는 실제 App 검사는 없습니다. 위험: 낮음(같은 반환값 경로). 시점: 링크 관련 묶음이나 병합 게이트 확장 때.
3. 설정 section data 되돌림의 실제 App 경로: UI lib 검사가 `checkpoint`/`restore` 단위로 확인하고, 실제 App 검사는 설정 변경(`output.changes`) 폐기만 단언합니다. section 동작(예: plugin 다시 읽기)을 누른 pass panic 검사는 없습니다. 위험: 낮음(`discard`가 같은 `restore`를 부름). 시점: 설정 section 화면을 다시 다룰 때.
4. 글꼴 미리보기 painter cache(앱 `crate::font_preview::Renderer`, `APP/application.rs` 524행에서 설정): 설정 그리기 중 panic에도 남는 공유 cache로 분류했고 항목 단위 완결성은 이번에 대조하지 않았습니다. 위험: 반쯤 만든 글꼴 미리보기 항목이 남을 수 있음(그림만 영향). 시점: 범위 4를 마무리하는 묶음.

## 9. 실기에서 fallback을 보는 수단(체크시트 "뒤 단계" (나))

- 수단: 앱 `inspection` feature로 만든 개발 빌드를 환경 변수 `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea`와 함께 실행하면, 그 프로세스에서 처음 pane 편집기 영역 경계 안에서 그려지는 탭 내용(터미널, 설정, 적재 전 앱 파일)의 그리기 중간에 한 번 panic합니다. 그 pane에 fallback(영역 이름, 설명, 개발 빌드 stack, 다시 시도)이 보이고 다시 시도로 돌아옵니다. 다시 보려면 앱을 다시 실행합니다.
- 실행 예: `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea cargo run --manifest-path native/taide-native-app/Cargo.toml --features inspection -- --data-dir <절대 경로>` 후 터미널 탭이나 설정 탭을 엽니다.
- 제품 빌드: 주입 함수(`inject_paint_panic`, `paint_point`)와 환경 변수 읽기(`arm_manual_paint_panic`)는 모두 `inspection` feature(검사 빌드는 `test`)에만 컴파일되므로 기본 빌드와 release 빌드에는 코드가 없습니다.
- 다른 영역(사이드바 패널, 상태 표시줄, 루트 등) 이름은 다음 묶음에서 그 영역의 주입 지점과 함께 같은 변수 값으로 넓힙니다.
