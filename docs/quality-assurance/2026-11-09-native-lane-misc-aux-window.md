# native lane misc — aux-window 묶음(shell-5, shell-3)

> 작성일: 2026-11-09 · lane misc(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc`, 브랜치 `lane/misc`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc`)
> 근거: `docs/handoff/native-completion/10-remaining-shell.md` 3.1·3.2절, `06-decisions.md` 3절(vendored eframe 수정 결정 6 A)·9절 12번, `30-pending-permissions.md` P18·P20·P23.
> 시작 시 `git status`: 앞 묶음(preview)의 미커밋 변경 12파일과 QA `2026-11-09-native-lane-misc-preview.md`가 있었고 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| shell-3 | partial | partial | 앱 쪽 종료 결과 조합을 `window_state::exit_result`로 옮기고 단위 검사를 더함. 남은 것: vendored eframe 셀 공유 단위 검사(P18), 실기(P23) |
| shell-5 | partial | partial | 보조 창 theme preview, 보조 창 HTML/미디어 WKWebView 배치 구현·검사. 남은 것: 보조 창 터미널 raw input(egui-input 변경 결정 필요), dialog 부모 창(P20), 실기(P23) |

## 2. 원본 동작 근거

- shell-3: `src-tauri/src/lib.rs` 857-868(window-state 플러그인, 메인 창만). 창 생성 뒤 치명 오류는 일반 프로세스처럼 0이 아닌 종료 코드(10 문서 3.1 (b)).
- shell-5 theme preview: `src/entities/theme/theme.query.ts` 65-67 모듈 store(창 realm마다), `src/app/providers/theme-provider.tsx` 30 `previewTheme ?? resolvedTheme`. 보조 창 설정 탭에서 켠 preview는 그 창에만 적용되고, 메인 창 preview는 보조 창에 퍼지지 않습니다(10 문서 3.2 (b)).
- shell-5 WKWebView: 보조 창 `EditorArea`가 메인과 같은 탭 콘텐츠(HTML·오디오·비디오 iframe)를 그 창 안에 그립니다. 보조 창은 OS 파일 drop을 구독하지 않습니다(shell 사양 706행, 10 문서 3.2 (d) 2.5).

## 3. 구현

### 3.1 shell-3 종료 결과 조합

- `native/taide-native-app/src/window-state.rs`: `WINDOW_NOT_CREATED`를 `main.rs`에서 옮기고 공개 함수 `exit_result(startup, eframe_result)`를 추가했습니다. 규칙은 이전 `main.rs`와 같습니다: 생성 실패(`Some(Err)`)를 먼저, 창이 없으면(`None`) `WINDOW_NOT_CREATED`, 그 밖이면 eframe 결과.
- `native/taide-native-app/src/main.rs`: `run_app` 뒤 `window_state::exit_result(outcome, probe.take_result())`를 돌려줍니다. `probe.take_result()`는 셀 값을 꺼내기만 하므로 평가 순서가 바뀌어도 결과는 같습니다.

### 3.2 shell-5 (1) 보조 창 theme preview

- `native/taide-native-app/src/domains/settings.rs`
    - 비공개 `apply_presentation_appearances`를 `swap_presentation_appearances(context, appearances) -> Appearances`로 바꿨습니다. 40개 필드를 `std::mem::replace`로 교환하고 이전 값을 담은 `Appearances`를 돌려줍니다(struct literal이라 필드 누락은 컴파일 오류). visuals는 `context.global_style().visuals`를 이전 값으로 담고 `apply_visuals`로 바꿉니다. 기존 호출 두 곳(테마 재적재 응답, `sync_theme_preview`)은 반환값을 버립니다.
    - `State.window_appearances: WindowAppearances`(viewport별 `(ResolvedTheme, Appearances)` 캐시 + 확정 테마 `Appearances` 캐시), `ReportedFailures.window_preview`.
    - `begin_window_appearances(context, viewport)`: 종료 중이면 `None`. 그 창 preview가 있으면 캐시(같은 테마) 또는 새로 만든 preview `Appearances`, 없고 메인 preview가 켜져 있으면 확정 테마 `Appearances`로 교환합니다. 만들기 실패는 `log::warn` 1회(기존 `unreported_failure`)이고 그 창은 교환 없이 그립니다(메인 `sync_theme_preview`처럼 다음 frame에 다시 시도).
    - `finish_window_appearances(context, swap)`: 메인 값으로 되돌리고 그 창 값을 캐시에 넣습니다. pass 중 그 창 preview가 바뀌었으면 `request_repaint`(메인 `sync_theme_preview`의 repaint와 같은 역할).
    - `forget_window_appearances(viewport)`: 창 닫힘 때 캐시 제거.
    - 테마 재적재 응답 성공 때 캐시 전체를 비웁니다(확정 테마·설정이 바뀌면 같은 응답에서 메인 값도 다시 만들어짐).
- `native/taide-native-app/src/domains/shell.rs` `show_auxiliary_windows`: `show_viewport_immediate` 직전에 `begin_window_appearances`, 직후에 `finish_window_appearances`. 콜백 안이 아니라 밖에서 교환하는 이유는 보조 viewport의 root `Ui`가 `run_ui` 시작 때 `ctx.global_style()`을 복사하기 때문입니다(10 문서 2.1절 3번). `close_auxiliary_window`가 `forget_window_appearances`를 부릅니다.
- `native/taide-native-ui/src/command-palette.rs`, `keybinding-editor.rs`: setter만 있던 appearance에 `swap_appearance(new) -> old`를 추가했습니다(UI crate 변경, remote-web Wasm check 대상).
- `native/taide-native-app/src/application.rs`: settings `State` 초기화에 `window_appearances: Default::default()` 한 줄(settings 블록 끝).

### 3.3 shell-5 (2) 보조 창 WKWebView 배치

- vendored eframe(`experiments/native-shell-spike/vendor/eframe`, 결정 6 A): 새 `src/native/immediate.rs`의 thread-local 창 슬롯, `render_immediate_viewport`가 `run_ui` 동안 그 viewport의 `Arc<Window>`를 넣고 guard `Drop`으로 이전 값을 되돌림, 공개 `eframe::immediate_viewport_window()`. wgpu backend만 기록합니다. 변경 기록 `TAIDE-CHANGES.md` "2026-11-09 immediate viewport의 창 핸들".
- `native/taide-native-app/src/preview_web_view.rs`
    - `Views::sync`의 첫 인자를 `&eframe::Frame`에서 `&impl wry::raw_window_handle::HasWindowHandle`로 일반화(`build_as_child<W: HasWindowHandle>`와 같은 경계). 메인은 `&*frame`, 보조 창은 winit `Window`를 넘깁니다. 비macOS stub은 wry가 macOS 전용 의존이라 경계 없는 제네릭입니다.
    - `Views::ignoring_drops()`와 drag 처리기 `drag_handler(ignores_drops, ..)`: 보조 창 web view의 drag 처리기는 항상 `false`(기본 처리)입니다. 기본 처리로 web view가 drop 파일로 이동하려 해도 기존 `with_navigation_handler(allowed_navigation)`이 막습니다. `allowed_navigation`은 scheme·host·port·path·query가 원래 source와 같은 URL만 허용하고, 기존 단위 검사 `web_view_navigationは_同じ_documentの_fragment以外を拒否する`가 `file:///root/index.html` 거부를 이미 단언합니다(10 문서 (d) 2.5가 요구한 `file:///other.html` 단언과 같은 경계라 새 사례는 넣지 않음).
- `native/taide-native-app/src/application.rs` `WindowPass`: `auxiliary_web_placements: HashMap<ViewportId, (Vec<Placement>, bool)>`(보조 창 pass의 배치와 `is_enabled`)와 `auxiliary_web_placed`. `show_window`의 ROOT가 아닌 분기가 그 viewport 키로 넣습니다. `finish_frame`은 `auxiliary_web_placed`를 메인 `show_preview_web_views`에 넘깁니다. 종료 두 곳의 `web_views.clear()`를 `clear_preview_web_views()`로 바꿨습니다(보조 창 web view 포함).
- `native/taide-native-app/src/domains/preview.rs`
    - `State.auxiliary_web_views: HashMap<ViewportId, Views>`.
    - `show_auxiliary_preview_web_views(context, viewport, placements, is_enabled)`: 보조 창 콜백 안에서 부릅니다. `eframe::immediate_viewport_window()`가 있으면 그 창으로 `sync`, 없고 배치가 있으면 `AUXILIARY_WEB_PARENT_UNAVAILABLE` 오류로 메인 sync 실패와 같은 처리(그 창 web view 해제, 배치 탭 `renderer_failed`, status)를 합니다. web view 활성 조건은 메인과 같은 공통 항목(`is_web_view_unobstructed`: 키바인딩·팔레트·탭 닫기·삭제 확인·popup·egui drag·프로젝트 drag·모든 창 탭 drag)이고, 메인 전용 OS drop hover 두 항목은 넣지 않았습니다. 반환값(배치 탭과 기존 web view 여부)은 frame 끝 `release_restyled`에 메인 배치와 합쳐 한 번에 넘깁니다(창마다 따로 부르면 다른 창의 restyled media를 무효화하기 때문).
    - `tick_preview_media`의 media restyle 스크립트를 메인과 모든 보조 창 web view에 실행합니다.
    - `forget_auxiliary_web_views(viewport)`(창 닫힘), `clear_preview_web_views()`(종료).
    - 공통화: `live_web_sources`, `is_web_view_unobstructed`, `fail_web_renderer`(메인·보조 창 2곳에서 사용).
- `native/taide-native-app/src/domains/shell.rs`: 보조 창 콜백에서 `show_window`가 진행됐을 때(`proceeded`) 그 viewport 배치를 꺼내 `show_auxiliary_preview_web_views`를 부르고, `close_auxiliary_window`가 `forget_auxiliary_web_views`를 부릅니다.

## 4. 원본과 다르게 둔 점(근거)

- 보조 창 preview는 셸·편집기 표면 색(`presentation_refresh::Appearances` 40개)까지입니다. 구문 강조 색(`editor_syntax`는 테마 하나), Git 패널·diff·gutter appearance(`domains/git.rs`가 `preview_theme ?? resolved_theme`로 앱 하나만 만듦), 상태 오류 배너 아이콘 테마는 창별로 나누지 않아 메인 기준입니다(10 문서 3.2 (d) 1.8, 메인 결정 항목).
- 터미널 palette(`terminal_views.set_palette`)는 교환하지 않습니다. PTY OSC 색 질의 응답과 원격 관찰이 다른 스레드에서 읽기 때문입니다. 보조 창 터미널 그리기 색(`terminal_appearance`)은 preview를 따르지만 보조 창 터미널의 OSC 색 질의는 메인 테마로 답합니다(10 문서 3.2 (d) 1.3).
- 부모 창 없는 보조 창 HTML 배치(glow backend·headless)는 renderer 실패 화면으로 둡니다. 10 문서 (d) 2.4는 창이 `Some`일 때만 부른다고 적었지만, 그러면 배치가 조용히 버려져 빈 영역이 남습니다. 비macOS stub이 배치가 있으면 오류를 돌려주는 것과 같은 규칙을 택했습니다. 실제 앱(wgpu)에서는 보조 창 콜백 안에서 창이 항상 있습니다.
- 메인 창 sync가 건너뛰어지는 frame(어느 창 `show_window`가 진행되지 않은 frame)과 같게, 보조 창 sync도 그 창 `show_window`가 진행된 경우만 합니다.

## 5. 검증

검사 작성 순서: shell-3은 실패 검사 먼저(컴파일 실패 `cannot find function exit_result` 6건 확인 뒤 구현). shell-5 theme preview·WKWebView 검사는 구현 뒤에 작성해 처음부터 통과했고 실패 상태를 실행으로 확인하지 못했습니다(구현을 임시로 끄는 편집은 규칙상 하지 않음).

| 명령(요지) | 결과 |
| --- | --- |
| 앱 lib `-- window_state::tests --test-threads=2`(구현 전) | 컴파일 실패(`exit_result`·`WINDOW_NOT_CREATED` 없음) |
| 앱 lib `-- window_state::tests --test-threads=2` | 14 통과 |
| 앱 lib `-- auxiliary_window_tests::실제_app_보조_창_theme_preview --test-threads=2` | 1 통과 |
| 앱 lib `-- auxiliary_window_tests::실제_app_보조_창_html preview_web_view --test-threads=2` | 6 통과 |
| 앱 lib `-- auxiliary_window_tests window_state preview_web_view application::preview_tests application::file_drop_tests settings_view keybinding_editor command_palette application::explorer_views_tests application::git_base_tests application::app_menu_tests --test-threads=2`(휴지통 3건 `--skip`) | 87 통과 |
| 앱 lib `-- 실제_app_보조_창의_git_키는 settings_ theme_ presentation status_error_banner application::terminal_agent_tests --test-threads=2`(휴지통 3건 `--skip`) | 72 통과 |
| UI lib `--features native-host,inspection -- command_palette keybinding_editor --test-threads=2` | 40 통과 |
| 앱 `cargo check --all-targets` | 통과(기존 경고 `is_applying`, `zen.rs` 543 `mut`, `fixture_with_emmet_peek`, vendor `wry-preview`만) |
| UI `cargo check --all-targets --features native-host,inspection` | 통과(기존 경고 `tests/workbench.rs` 1880 `mut`만) |
| remote-web Wasm `--lib` / `--lib --features canvas` | 둘 다 통과(기존 dead code 경고만 / 경고 없음) |
| 앱 `cargo fmt -- --check` | 통과(`cargo fmt`로 내 파일 3개만 정리) |
| UI `cargo fmt -- --check` | 실패: `src/diff-view.rs` 156, `tests/diff-view.rs` 654·679의 기존 차이(이번에 손대지 않은 파일, HEAD 상태). 이번에 바꾼 `command-palette.rs`·`keybinding-editor.rs`는 차이 없음 |

새 검사

- `window-state-tests.rs` `종료_결과는_생성_실패를_먼저_돌려주고_창이_없으면_오류이며_그_뒤_eframe_오류를_돌려준다`: 생성 실패+eframe 오류 → 생성 실패, 생성 실패 → 그 문구, 창 없음 → `WINDOW_NOT_CREATED`, 생성 성공+eframe 오류 → eframe 오류 문구, 둘 다 성공 → `Ok`.
- `application-auxiliary-window-tests.rs` `실제_app_보조_창_theme_preview는_그_창에만_그려지고_메인_preview_중에도_자기_preview나_확정_테마를_쓴다`: 메인·보조 창에 설정 탭, 테마 편집기(`Mode::Create`)를 inspection으로 엽니다. (가) 보조 창만 `solarized-light` preview → 보조 창 출력에 창 절반 이상 크기 배경 사각형이 preview `app.background`, 확정 배경 없음, 테마 편집기 TextEdit 배경(visuals `text_edit_bg_color` = `panel.inputBackground`)이 preview 색이고 확정 색은 없음(root `Ui` 스타일 함정 검출), ROOT 출력은 확정 배경, frame 뒤 `shell.colors`·`global_style().visuals`가 메인 값(교환 누락 검출). (나) 메인도 `dracula` preview → ROOT는 메인 preview, 보조 창은 자기 preview 유지. (다) 보조 창 편집기 닫음 → 보조 창은 확정 테마, ROOT는 메인 preview 유지.
- 같은 파일 `실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다`: 보조 창에 `page.html` 미리보기 탭, helper 없는 읽기가 끝난 뒤 cache에 source를 직접 넣습니다(`approval`·`Owner::admit`·`Prepared`). 다음 frame에 보조 창 pass의 배치가 보조 창 sync로 가서(headless라 부모 창 없음) 그 경로를 renderer 실패로 두고 status가 `AUXILIARY_WEB_PARENT_UNAVAILABLE`입니다. 메인 배치로 잘못 가면 메인 sync의 다른 오류 문구가 되어 구별됩니다. 보조 창 `Views`가 생기고 닫힘 뒤 제거됩니다.
- `preview_web_view.rs` `보조_창_web_view의_drag_처리기는_파일_drag도_앱_drop으로_넘기지_않고_기본_처리에_둔다`: 파일 Enter·Over·Drop 모두 `false`, hover·drop 기록 없음, `ignoring_drops`만 drop 거부.

실제 앱 경로: `main.rs` → `NativeApplication::ui` → `frame_ui` → `show_window`(ROOT) → `show_auxiliary_windows`(교환 → `show_viewport_immediate` → 보조 창 `show_window` → `show_auxiliary_preview_web_views`) → `finish_window_frames` → `finish_frame`(메인 web view와 restyled 해제). 위 실제 App 검사 2건이 같은 경로를 돕니다. eframe 렌더러가 창을 넣는 부분은 headless에서 실행할 수 없어 실기입니다.

## 6. 남은 범위

1. shell-3: vendored eframe 셀 공유 단위 검사(10 문서 3.1 (d) 2, P18 manifest·lock 허락 대기). 실기(P23): 실제 모니터·위치·AppKit zoom, 창 생성 뒤 실제 eframe 오류의 종료 코드.
2. shell-5 (3) 보조 창 터미널 raw input(마우스 보고): 하지 않았습니다. 원인: `terminal_surface.rs` `capture_mouse`(2166행 `context.viewport_id()`, 2182행 `context.layer_id_at`)와 wheel 경로(2425행 `context.layer_id_at`)가 현재 viewport 기준인데, immediate viewport hook 시점의 현재 viewport는 부모(ROOT)입니다. egui 공개 API에는 viewport를 지정한 최상위 layer 조회가 없습니다(`Context::layer_id_at`과 `Memory::areas`는 현재 viewport만, `Memory.areas`는 비공개 viewport map). 근본 해결은 vendored egui-input(`native/taide-native-app/vendor/egui-input`)에 읽기 전용 `Context::layer_id_at_for(viewport, pos)`를 더하는 것인데, 결정 6 A는 vendored eframe만 허용해 결정이 필요합니다. 그 뒤 작업: eframe에 immediate raw input hook(replay 0, `epi_integration.rs` 378-392 확인: pending 입력은 root `EpiIntegration`에만 있음), `capture_mouse`·wheel에 viewport·layer 조회를 인자로 넘기는 분리, `show_auxiliary_windows`에서 hook 등록과 `terminal_views` 소유 이전. 이번 묶음에서 만든 eframe hook 초안은 쓰는 곳이 없어 지웠습니다.
3. shell-5 파일 선택 dialog 부모 창: P20(저장소 밖 `tauri-plugin-dialog` 소스 확인) 전이라 메인 창 부모 유지.
4. 차이(메인 결정 항목): 보조 창 구문 강조 색·Git appearance·상태 배너 아이콘·터미널 OSC 색 질의는 메인 테마.
5. 실기(P23): 보조 창 WKWebView 실제 표시·위치·focus, 보조 창 preview 픽셀, 다중 창 OS focus.
6. 운영 기록: 검사 출력 정리를 위해 셸 파이프(`| grep -v`)를 한 번 썼습니다(lane 규칙 위반, 결과에는 영향 없음). 이후 명령은 파이프 없이 실행했습니다.

## 7. 수정(리뷰 반영, 2026-11-09)

### 7.1 차단: 보조 창 HTML 실제 App 검사의 부하 중 실패

- 지적: `실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다`가 cache에 source를 직접 넣은 뒤 `step` 한 번만 돌리고 곧바로 `Failure::Decode`·status를 단언해, 프레임 사이에 오는 비동기 무효화에 무방비. terminal QA 6절의 관찰(19건 중 1건, 단독 재실행 통과)이 실제 사례이고, 이 검사는 이 lane의 이번 diff가 추가한 것이라 "무관한 흔들림"으로 둘 수 없음.
- 원인 확인(코드): 보조 창 pass는 `web_previews.source(path)`가 있을 때만 배치를 만듭니다(`domains/preview.rs` 929-939). source가 없으면 배치 없이 새 읽기를 요청하므로(956) 부모 창 없는 실패 경로(`show_auxiliary_preview_web_views`, 721-729)에 닿지 않습니다. `step`은 `logic` → `background_tick`의 `reconcile_previews`(`application.rs` 1116) → `poll`(답마다 다시 `reconcile_previews`) 뒤에 창 pass를 그립니다. fixture가 `page.html`을 launch 직전에 쓰므로 그 생성 사건이 감시 스레드에서 늦게 `tree_changes`에 기록되면, 주입 직후 그 프레임의 `reconcile_previews`가 `web_previews.invalidate(path)`(458)로 주입 source를 지웁니다. 리뷰가 든 두 번째 후보(그 프레임에 보조 창 배치가 안 만들어짐)는 source가 남아 있는 한 보조 창 `show_window`가 매 프레임 배치를 넣고(`application.rs` 2076-2082) 검사용 immediate renderer가 매 프레임 그 viewport를 돌리므로 코드상 경로가 없습니다.
- 재현(실패 검사 먼저): 기존 검사의 주입과 `step` 사이에 늦은 감시 사건을 결정적으로 넣었습니다(`record_change(application, &project, FsChangeKind::Modified, &page)`, 기존 preview 검사 helper를 `pub(super)`로 열어 재사용). 결과: 1 실패, 단언 위치는 관찰된 실패와 같은 `Failure::Decode` 기대(`application-auxiliary-window-tests.rs` 2178행, 줄 추가 전 2175행).
- 수정(`application-auxiliary-window-tests.rs`): source 주입(`approval`·`Owner::admit`·`Prepared`·`invalidate/begin/accept`)을 닫힘 `inject_ready_source`로 묶었습니다.
    1. 결정적 늦은 사건 단계: 주입 → `record_change(Modified)` → `step` → source가 지워졌고 status가 `AUXILIARY_WEB_PARENT_UNAVAILABLE`가 아님을 단언합니다(외부 변경 뒤 낡은 source를 보조 창이 배치하지 않음, 재주입 경로가 매 실행 지나감).
    2. 관찰 단계: `DEADLINE`(10초) 안에서 매 반복 source가 없으면 다시 주입하고 `step`한 뒤, `error(&page)`가 `Decode`이면서 status가 `AUXILIARY_WEB_PARENT_UNAVAILABLE`인 상태를 관찰하면 끝냅니다. 그 뒤 기존 단언(source 없음, 보조 창 `Views` 있음, 메인 `web_views` 열린 탭 없음, 창 닫힘 뒤 `Views` 제거)은 그대로입니다.
    - 단언은 약화하지 않았습니다. 같은 프레임 안에서는 창 pass 뒤에 무효화가 오지 않으므로(무효화는 `logic` 단계에서만) 관찰된 `Decode`+status는 그 프레임 보조 창 경로의 결과입니다. 배치가 계속 메인으로 가거나 보조 창 sync가 불리지 않는 결함이면 기한 초과로 실패합니다. 지연된 옛 읽기 답은 `accept`·`source_ready`가 활성 요청 token만 받으므로 주입 결과를 덮지 않습니다(`preview_web_cache.rs` 171-173·205-209).

### 7.2 과대 판정 정리

- 기능표 shell-5 비고: "실제 App 검사 2건과 drag 처리기 단위 1건이 근거"를 고쳤습니다. 자동 검사는 headless라 부모 창 없는 실패 경로·배치 라우팅(메인이 아닌 그 창 sync)·창 닫힘 해제까지이고, 자식 WKWebView가 생성되어 그 창 bounds에 놓이는 성공 경로는 자동 검사가 없어 코드 확인과 실기(P23)에 의존한다고 적었습니다. 위 5절 끝의 "위 실제 App 검사 2건이 같은 경로를 돕니다"도 같은 한계로 읽어야 합니다(theme preview 1건은 교환 경로, HTML 1건은 실패 경로).
- terminal QA 6절·7절의 "이번 변경과 무관" 서술 중 보조 창 HTML 검사 부분은 틀렸습니다(이 lane aux-window 묶음 검사). terminal QA 8절에 정정을 적었습니다.

### 7.3 검증

| 명령(요지) | 결과 |
| --- | --- |
| 앱 lib `-- application::auxiliary_window_tests::실제_app_보조_창_html_미리보기는 --test-threads=2`(재현: 늦은 사건 + 기존 한 번 step 단언) | 1 실패(2178행 `Failure::Decode` 기대) |
| 같은 명령(수정 뒤) | 1 통과 |
| 앱 lib `-- application::auxiliary_window_tests::실제_app_보조_창_html application::preview_tests::실제_app_html_미리보기는_외부_수정_뒤 application::markdown_tests::실제_markdown_같은_문서_앵커 --test-threads=2` | 4 통과 |
| 앱 lib `-- option_as application::auxiliary_window_tests application::preview_tests --test-threads=8`(부하) | 25 통과 |
| 앱 lib `-- option_as application::auxiliary_window_tests application::preview_tests application::markdown_tests --test-threads=8`(부하) | 30 통과 |
| 앱 lib `-- application::terminal_agent_tests application::auxiliary_window_tests application::preview_tests application::markdown_tests --test-threads=8`(부하, PTY 검사 포함) | 36 통과 |
| 앱 lib `-- option_as application::auxiliary_window_tests --test-threads=2`(원래 실패한 필터) | 19 통과 |
| 앱 `cargo fmt -- --check` | 통과 |
| 앱 `cargo check --all-targets` | 통과(기존 경고만) |

- 부하 실행은 다른 lane의 동시 빌드 위에서 `--test-threads=8`로 돌렸습니다. 셸 루프가 금지라 반복은 위 4회(필터를 넓혀 동시 실행 수를 늘림)입니다. 늦은 감시 사건 자체는 결정적 단계로 매 실행 재현되므로 반복 횟수에 기대지 않습니다.
- 비차단 `Views.ignores_drops`의 비macOS dead_code 경고는 고치지 않았습니다(출시 대상 macOS만, cfg 분기를 넓히는 변경이 필요해 범위 대비 이득이 작음).
