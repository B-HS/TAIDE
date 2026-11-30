# native lane misc-decisions — table-a11y-aux-input 묶음(editor-72, shell-5, shell-3)

> 작성일: 2026-11-30 · lane misc-decisions(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc-decisions`, 브랜치 `lane/misc-decisions`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`)
> 근거: 메인 채택 결정 (2) "editor-72 표 접근성은 미리보기 표를 행 단위 Ui로 다시 짜 Table·Row·Cell 노드를 만든다(vendored egui의 비공개 API를 공개로 바꾸지 않음)", (3) "shell-5 보조 창 터미널 raw input은 vendored egui 입력 crate에 읽기 전용 viewport별 최상위 layer 조회를 추가해 구현(vendored 소스 수정 허용, manifest·lock은 그대로)", (4) "shell-5 파일 선택 대화상자의 부모 창은 cargo registry의 tauri-plugin-dialog 소스를 읽어 원본과 같은 부모 창을 쓴다". 영역 문서 `11-remaining-editor-preview.md` 3.8절, `10-remaining-shell.md` 3.1·3.2절, `30-pending-permissions.md` P18·P20.
> 시작 시 `git status`: 앞 묶음(trash-port)의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-72 | partial | complete | 마지막 잔여였던 표 AccessKit 역할을 구현했습니다. HTML 표(미리보기의 모든 표) 렌더를 행 단위 Ui로 다시 짜 Table(행·열 수)·Row(행 번호)·Cell/ColumnHeader(행·열 번호, 병합 수) 노드를 만듭니다. 기존 표 검사(열 폭·행 높이·collapsed border·caption·wrap·병합·링크 id) 33건이 그대로 통과합니다. 남은 것은 실기뿐입니다 |
| shell-5 | partial | complete | 보조 창 터미널 raw input(마우스 누름·놓기·휠 보고)을 egui `Plugin::input_hook`과 vendored egui-input의 읽기 전용 `Context::layer_id_at_for`로 구현하고 실제 App 검사를 두었습니다. 파일 선택 대화상자는 원본(`tauri-plugin-dialog`가 호출 창을 부모로 씀)처럼 그 창 pass에서 열리면 그 창을 부모로 씁니다. 남은 것은 실기(P23)와 기존 차이 기록입니다 |
| shell-3 | partial | partial | vendored eframe 셀 공유 검사를 앱 crate 통합 검사로 옮기는 방법을 확인했으나 manifest·lock 변경 없이는 불가능합니다(3.3절). P18 대기 그대로입니다 |

## 2. 원본 동작 근거

- editor-72 표 접근성: 원본 미리보기는 WKWebView(WebKit)이며 `<table>`·`<tr>`·`<td>`·`<th>`가 table/row/cell, column header 역할로 노출됩니다(`11-remaining-editor-preview.md` 3.8 (c) 9행). 미리보기 HTML은 `marked` → `DOMPurify`이고 GFM 표는 `<thead><tr><th>`·`<tbody><tr><td>`입니다(`src/shared/lib/markdown.ts`). WebKit 원문은 저장소에 없어 직접 대조하지 못했습니다(앞 묶음 preview-2와 같은 제약).
- shell-5 터미널 raw input: 원본 보조 창 `EditorArea`는 메인과 같은 탭 콘텐츠를 그리므로 xterm 터미널의 마우스 보고가 그 창에서 동작합니다(`10-remaining-shell.md` 3.2 (b)). native 메인 창은 `eframe::App::raw_input_hook(_with_replay)`(`native/taide-native-app/src/application.rs` `impl eframe::App`)에서 egui가 입력을 읽기 전에 터미널 마우스·휠을 가로챕니다. 이 hook은 ROOT 입력 준비에서만 불립니다(`experiments/native-shell-spike/vendor/eframe/src/native/epi_integration.rs` 377-392 `prepare_raw_input`). immediate viewport 경로(`wgpu_integration.rs` 1139-1214 `render_immediate_viewport`)는 `take_egui_input` 뒤 곧바로 `run_ui`를 부르고 pending 입력 재처리가 없으므로 replay 인자는 0입니다(10 문서 3.2 (d) 3.1이 요구한 확인).
- shell-5 dialog 부모 창: registry `tauri-plugin-dialog-2.7.2/src/commands.rs` 121-131(`open`: `window: Window<R>` 인자, macOS·Windows에서 `dialog_builder.set_parent(&window)`), 220-231(`save`: desktop에서 `set_parent(&window)`). `window`는 명령을 호출한 webview 창이므로 원본은 대화상자를 호출 창에 붙입니다. 원본 호출처는 `src/entities/project/project.query.ts`, `src/widgets/welcome/welcome-container.tsx`, `src/widgets/editor-pane/untitled-pane.tsx`, `src/widgets/editor-pane/editor-pane.tsx`, `src/widgets/editor-area/use-request-close-tab.tsx`, `src/widgets/plugin-manager/plugin-manager.tsx`, `plugin-install-button.tsx`입니다.
- shell-3: `src-tauri/src/lib.rs` 857-868(window-state 플러그인, 보조 창 제외). 이번 묶음은 검사 경로만 다룹니다.

## 3. 구현

### 3.1 editor-72 표 AccessKit

- `native/taide-native-editor/src/documentation.rs` `TableCell`에 공개 필드 `header: bool`(영어 `///` 문서)을 더했습니다. remote-web은 이 구조체 literal을 만들지 않습니다(`rg -n "TableCell \{" native` 결과에 remote-web 없음).
- `native/taide-native-app/src/editor-markdown-table.rs` `parse`: 셀 이름이 `th`이면 `header: true`(굵게 처리와 같은 판정).
- `native/taide-native-ui/src/editor-markup-table.rs` `show`
    - 표 block Ui 노드에 `Role::Table`, `row_count`, `column_count`(기존 스프레드시트 미리보기 `preview_spreadsheet_surface.rs` 344-368의 선례).
    - 행마다 `owner.with(("row", 행))` id의 자식 Ui를 만들고 행 사각형으로 bounds를 잡아 `Role::Row`, `row_index`.
    - 셀마다 행 Ui의 자식 Ui(`owner.with(("cell", 행, 순번))`)를 셀 사각형으로 만들고 `Role::ColumnHeader`(th) 또는 `Role::Cell`, `row_index`·`column_index`·`row_span`·`column_span`. 셀 내용은 기존 `contents`가 같은 명시 id(`("contents", 행, 순번)`)로 그 안에 그리므로 내용 Ui id·링크 id·clip은 바뀌지 않습니다.
    - vendored egui의 비공개 `register_accesskit_parent`는 쓰지 않았습니다. 공개 `Ui::new_child`가 부모 Ui를 AccessKit 부모로 등록하는 기존 동작만 씁니다(`vendor/egui-input/src/ui.rs` 296-299).
- 기존 표 검사용 literal 12곳(`native/taide-native-ui/tests/editor-markup-preview.rs`)에 `header: false`를 더했습니다(필드 추가에 따른 컴파일 수정, 기대값 변경 없음).

### 3.2 shell-5 보조 창 터미널 raw input

- vendored egui-input(`native/taide-native-app/vendor/egui-input`): `Context::layer_id_at_for(viewport, pos)`(`src/context.rs`)와 내부 `Memory::viewport_layer_id_at_with_input_regions`(`src/memory/mod.rs`). 기존 `layer_id_at`과 같은 규칙(Areas 순서, layer transform, pass별 pointer input region, top modal layer)을 지정한 viewport의 `areas`·`focus`·직전 pass 기록으로 계산하는 읽기 전용 조회입니다. 기존 함수는 바꾸지 않았고 `UPSTREAM.md`에 기록했습니다. manifest·lock 변경 없음.
- `native/taide-native-app/src/terminal_surface.rs`(입력·마우스 경로만)
    - `ImmediateInput`(egui `Plugin`): `input_hook`이 빌린 viewport의 raw input을 그 viewport pass가 읽기 전에 처리합니다. egui `Context::begin_pass`가 모든 viewport pass 시작에 plugin `input_hook`을 부르므로(`vendor/egui-input/src/context.rs` 1156-1163) eframe의 immediate 경로와 headless 검사가 같은 hook을 탑니다.
    - `Views::detach_immediate(context, viewport)`: 그 viewport 소유 view와 `pointer_sequence`를 hook에 빌려줍니다. hook이 등록되지 않았으면 빌리지 않고 되돌립니다. `Views::attach_immediate(context)`: 가로챈 mouse·wheel packet과 raw frame을 함께 되돌립니다(두 번째 호출은 무동작).
    - 기존 `raw_input_with_replay`는 ROOT 확인(`context.viewport_id() != input.viewport_id`)만 하고 본문을 `capture_raw_input`으로 옮겼습니다. `capture_mouse`는 viewport 인자를 받고, 마우스·휠 경로 모두 `context.layer_id_at_for(viewport, pos)`를 씁니다. ROOT hook 시점에는 현재 viewport와 Memory의 viewport가 모두 ROOT이므로 메인 창 결과는 기존 `layer_id_at`과 같습니다(`context.rs` 3083-3085: 마지막 pass 뒤 Memory viewport는 ROOT 유지).
    - `raw_frame: Option<(ViewportId, u64)>` → `raw_frames: HashMap<ViewportId, u64>`. 한 칸이면 보조 창 hook이 ROOT 값을 덮어 같은 frame의 메인 창 multi-pass 둘째 pass에서 `is_wheel_routed`가 거짓이 됩니다. viewport별로 두고 detach 때 그 viewport 칸을 비워 이번 frame에 hook이 돈 경우에만 참입니다. 기존 단위 검사(`wheel_capture는_logic_disabled_hidden_viewport와_budget을_보존한다`)의 필드 접근만 새 타입으로 바꿨습니다(단언 의미 동일).
- `native/taide-native-app/src/domains/shell.rs` `show_auxiliary_windows`: `show_viewport_immediate` 직전에 detach, 그 창 콜백 첫 줄에서 attach, 호출이 돌아온 뒤 한 번 더 attach(eframe이 창 생성 실패로 콜백을 부르지 않는 경우 `wgpu_integration.rs` 1182-1184 대비).
- `native/taide-native-app/src/application.rs` `new_with_overrides`: `terminal_views` 생성 옆에 `egui.add_plugin(ImmediateInput::default())` 한 줄(공용 파일 최소 수정).
- 10 문서 3.2 (d) 3의 설계(eframe thread-local hook + `Rc<RefCell<RawInputState>>`)와 다르게 둔 점: eframe 변경 없이 egui 공개 plugin hook을 썼고, 상시 공유 상태 대신 그 창 pass 동안만 view를 빌려주는 방식입니다. 이유: (1) vendored eframe 수정이 필요 없음, (2) headless 실제 App 검사가 운영과 같은 hook 경로를 실행함, (3) `terminal_surface` `Views` 전체를 `Rc<RefCell>`로 바꾸는 41곳 호출부 변경(다른 lane 소유 파일 포함)을 피함.

### 3.3 shell-5 dialog 부모 창

- `native/taide-native-app/src/file-dialogs.rs` `parented(dialog, frame)`: `eframe::immediate_viewport_window()`가 있으면(보조 창 pass 안, wgpu) 그 창, 없으면 메인 `frame`을 `set_parent`에 넘깁니다. `save`·`open`(편집기 Save As, 설정 plugin/VSIX 선택)과 `domains/shell.rs`의 `OpenFolder`·`OpenFile`이 이 함수를 씁니다. 대화상자 요청은 그 창 pass의 `show_window` 안에서 처리되므로(`application.rs` `show_window`의 intent 처리와 `pick_settings_files`) 호출 창이 부모가 됩니다. picker 포트 시그니처는 그대로라 기존 가짜 picker 검사는 바뀌지 않습니다.
- `immediate_viewport_window`는 wgpu 백엔드에서만 값을 가집니다(vendored eframe `src/native/immediate.rs` 9-15). glow나 창 핸들이 없는 경우는 메인 창 부모입니다.

### 3.4 shell-3 셀 공유 검사를 앱 crate로 옮기는 시도

불가능합니다. 이유(코드 확인):

1. `EframeWinitApplication::new`와 `WinitAppWrapper`·`WinitApp`은 crate 비공개입니다(`experiments/native-shell-spike/vendor/eframe/src/native/run.rs` 80-98, 550-557). 공개 생성 경로는 `eframe::create_native(app_name, options, app_creator, &EventLoop<UserEvent>)`뿐입니다(`src/lib.rs` 378-385).
2. macOS winit 0.30.13은 주 스레드가 아니면 `EventLoop` 생성에서 panic합니다(registry `winit-0.30.13/src/platform_impl/macos/event_loop.rs` 220-221 "on macOS, `EventLoop` must be created on the main thread!"). libtest 하니스는 검사를 검사 이름의 별도 스레드에서 실행합니다(이번 실행의 panic 출력 `thread 'application::terminal_agent_tests::…'`). 주 스레드에서 도는 `harness = false` 통합 검사는 `Cargo.toml`에 `[[test]]` 항목이 필요해 manifest 변경입니다.
3. 주 스레드라도 결과 셀은 event loop가 돌며 창을 만든 뒤 실패할 때 채워집니다(`run.rs` 167). 실제 창 생성은 GUI 실행이라 금지입니다.

그래서 셀 공유 단위 검사는 P18(vendored eframe dev-dependency 또는 lock 변경) 허락 뒤 `run.rs` 안 `#[cfg(test)]`로만 가능합니다(10 문서 3.1 (d) 2). 행은 partial입니다.

## 4. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/misc-decisions --test editor-markup-preview` | 34 통과(기존 33 + 신규 `미리보기_표는_table_row와_머리_셀_데이터_셀_접근성_역할로_행과_병합_셀을_묶는다`) |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- terminal_agent_tests::실제_app_보조창_터미널의_마우스 --test-threads=2`(구현 전) | 실패 1: phase `auxiliary mouse press and release reports`(mouse mode 진입 phase는 통과) |
| 같은 명령(구현 후) | 1 통과 |
| `cargo test --quiet … --lib … -- application::markdown_tests editor_markdown terminal_agent_tests auxiliary_window_tests terminal_surface git_base_tests::실제_app_보조_창의_git_키는 string_audit settings_plugins_tests window_state --test-threads=2` | 123 통과, 0 실패(휴지통 검사는 필터에 없음) |
| `cargo test --quiet … --lib … -- gfm과_html_표의_th는 실제_markdown_표_미리보기는_table_row --test-threads=2` | 2 통과(신규 `[C]`·`[A]` 단독 확인) |
| `cargo check --quiet --all-targets` 앱 / UI(`--features native-host,inspection`) / editor | 세 crate 모두 오류 없음(경고는 기존 것뿐) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir …` | exit 0(UI·editor·vendored egui-input 변경 후 동결 미러 컴파일 유지). vendored eframe은 바꾸지 않아 `--features canvas`는 실행하지 않았습니다 |
| `cargo fmt --manifest-path <app·UI·editor>/Cargo.toml -- --check` | 통과(app·UI는 `cargo fmt`가 이번에 쓴 파일만 바꿈) |

신규 검사:

- `[U]` `native/taide-native-ui/tests/editor-markup-preview.rs` `미리보기_표는_table_row와_머리_셀_데이터_셀_접근성_역할로_행과_병합_셀을_묶는다`: 머리 행 2칸(th)·세로 병합 셀·caption이 있는 3×2 표에서 Table 1개(행 3·열 2), Row 3개(행 번호 0-2), 각 Row의 자식이 ColumnHeader/Cell이고 행·열 번호·병합 수가 모델과 같으며 셀마다 내용 노드가 있음.
- `[C]` `native/taide-native-app/src/editor-markdown-parse-tests.rs` `gfm과_html_표의_th는_머리_셀이고_td는_데이터_셀이다`: GFM 표 머리 행은 header, 본문은 아님. raw HTML의 `td`/`th` 혼합 행도 셀별로 구분.
- `[A]` `native/taide-native-app/src/application-markdown-tests.rs` `실제_markdown_표_미리보기는_table_row_머리_셀_데이터_셀_접근성_노드를_노출한다`: 실제 파일 → 편집기 → 미리보기 토글 → 실제 App AccessKit 출력에 Table(2×2) → Row 2개 → [ColumnHeader, ColumnHeader], [Cell, Cell], 미리보기 글자 표시, 원문 보존, 종료 뒤 작업 0.
- `[A]` `native/taide-native-app/src/application-terminal-agent-tests.rs` `실제_app_보조창_터미널의_마우스_누름_놓기와_휠은_그_창_raw_input에서_pty_마우스_보고로_간다`: 보조 창에 터미널 탭, 셸 스크립트가 `ESC[?1000h ESC[?1006h`를 켜고 `stty echo echoctl` 뒤 `/bin/cat`. 보조 viewport에 누름·놓기를 넣으면 PTY 에코 화면에 SGR 보고 `[<0;…M`·`[<0;…m`, 휠 위는 `[<64;…M`이 나타남.

검사 하니스 주의(이번에 확인): ROOT `RawInput.viewports`에 보조 viewport가 없으면 `Views::release_focus`가 그 창을 닫힌 창으로 보고 보조 창 view를 매 frame 지웁니다(`terminal_surface.rs` `release_focus`의 `live` 집합). eframe은 모든 pass의 `RawInput.viewports`에 살아 있는 viewport를 다 넣으므로(`wgpu_integration.rs` 700, 1190) 운영에서는 일어나지 않습니다. 신규 `[A]`는 eframe처럼 ROOT 입력에 보조 viewport를 넣는 `live_main_step`을 씁니다. 구현 전 실패 실행은 이 보정 전 하니스였으므로, 구현이 필요하다는 근거는 실패 실행과 함께 코드 경로(보조 창 입력은 ROOT 전용 `raw_input_hook`을 지나지 않음, 3.2절)입니다. 구현을 끄는 편집으로 재실패를 만들지 않았습니다(04 문서 1.3).

실행하지 않은 것: 앱 lib 필터 없는 전체 검사(메인 병합 게이트), 휴지통 검사, UI crate의 bun 의존 `snippet_` 검사(이번 변경과 무관), 실기.

## 5. 원본과 다르게 둔 점(근거)

- 표 머리 셀은 `th`를 모두 ColumnHeader로 노출합니다. WebKit은 `scope`·위치에 따라 `th`를 RowHeader로도 노출할 수 있으나 WebKit 원문이 저장소에 없어 규칙을 확인하지 못했습니다. 미리보기 GFM 표의 `th`는 모두 `<thead>`라 ColumnHeader가 맞습니다. 표 caption은 Table 안의 일반 컨테이너입니다.
- 표 geometry 캐시가 비는 첫 frame에는 측정용 invisible 셀 Ui가 Table 노드 아래 일반 컨테이너로 함께 나옵니다(이번 변경 전에도 같은 위치에 있던 기존 동작). 다음 frame부터는 caption과 Row만 남습니다.
- 표 `layout: None` 경로(`editor-markup-preview.rs` `table_cells`, `egui::Grid`)는 미리보기에서 쓰이지 않습니다. 미리보기의 모든 표는 HTML parser가 `layout: Some`으로 만듭니다(`editor-markdown-table.rs` `parse`). Grid 경로(LSP hover markdown 등)는 바꾸지 않았습니다.
- 보조 창 dialog 부모는 그 창 pass에서 요청된 대화상자에만 적용됩니다. 메인 창 pass에서 처리되는 요청은 메인 창 부모입니다.

## 6. 범위 밖 관찰(수정하지 않음)

- `native/taide-native-app/src/domains/editor.rs` `request_tab_save`(4284줄 부근)는 탭을 `tabs_in(&layout.root)`(메인 트리)에서만 찾습니다. 보조 창 탭의 `Intent::RequestSaveTab`(⌘S)은 탭을 찾지 못해 무동작일 수 있습니다(다른 곳은 `taide_layout::service::all_roots`를 씀). 이번 묶음에서 실행으로 확인하지 않았고 편집기 영역 소유라 고치지 않았습니다. 이 경로가 실제로 막혀 있으면 보조 창 untitled Save As 대화상자(3.3절의 save 부모)에도 닿지 않습니다.
- 셸 규칙 위반 보고: 이번 작업 중 출력 줄이기를 위해 읽기 전용 `rg`·`head`·`sort` 파이프와 `echo`를 몇 차례 썼습니다(파일·git 상태 변경 없음). 이후 명령은 파이프 없이 실행했습니다.

## 7. 남은 범위

- editor-72: 실기(P23: 표·▸/▾ 글리프·focus ring 픽셀, VoiceOver의 표 탐색).
- shell-5: 실기(P23): 보조 창 WKWebView 실제 표시, 보조 창 터미널 마우스 보고 실제 입력, 보조 창에서 연 대화상자가 그 창에 붙는지. 차이(메인 결정 항목, 기존 기록 유지): 보조 창 구문 강조·Git appearance·상태 배너 아이콘·터미널 OSC 색 질의는 메인 테마. dialog 부모 자동 검사는 headless에 창 핸들이 없어 없습니다(10 문서 3.2 (e) 4).
- shell-3: 셀 공유 단위 검사(P18 허락 대기), 실기(배치 31).

## 8. 수정(리뷰 반영, 2026-11-30)

리뷰 차단 항목은 없었습니다. 과대 판정 2건(shell-5, editor-72)은 근거를 보강했고 결함 1건을 고쳐 complete를 유지합니다. 비차단 3건을 반영했습니다.

### 8.1 shell-5: 보조 창 ⌘S 무동작 결함 수정(6절 관찰을 실행으로 확인)

- 원인: 보조 창 키맵(`shell_keymap::action`, `WindowScope::Auxiliary`)은 그 창 focused pane의 활성 탭으로 `Intent::RequestSaveTab(tab)`을 내지만, `native/taide-native-app/src/domains/editor.rs` `request_tab_save`가 탭을 `tabs_in(&layout.root)`(메인 트리)에서만 찾아 보조 창 탭이면 아무 일도 하지 않았습니다. 같은 파일의 `request_tab_close`·`save_untitled`·`save_missing_draft` 등은 메인과 보조 창 트리를 모두 봅니다.
- 원본 근거: 보조 창 `EditorArea`는 메인과 같은 탭 콘텐츠와 키맵을 쓰므로(`10-remaining-shell.md` 3.2 (b), 기능표 shell-5 "키맵은 그 창의 focused pane에 적용") ⌘S가 그 창 탭을 저장합니다.
- 수정: `request_tab_save`가 `taide_layout::service::all_roots`(메인 + 보조 창 트리)에서 탭을 찾습니다(같은 파일의 다른 탐색과 같은 식). 범위 밖 파일(편집기 영역) 최소 수정이며 shell-5 행이 주장하는 "보조 창 키맵" 동작을 성립시키기 위한 것입니다.
- 실제 App 검사 `[A]` `native/taide-native-app/src/application-auxiliary-window-tests.rs` `실제_app_보조_창_저장_단축키는_그_창_탭을_저장하고_untitled_save_as는_그_창_pass에서_묻는다`
    1. 메인 창 `main.txt`, 보조 창 `notes.txt`. 보조 창 편집기에 focus를 주고 그 viewport에 글자 입력 → 문서 dirty.
    2. 보조 viewport에 ⌘S(메인 창은 unfocused) → 문서 dirty 해제, 디스크 내용이 문서와 같음, `main.txt`는 원래 내용, save picker 호출 없음.
    3. `Command::NewUntitled`로 보조 창 pane에 untitled 탭을 만든 뒤 보조 viewport에 ⌘S → 주입 save picker가 정확히 한 번, 보조 viewport pass 안에서 불림(`context.viewport_id()` = 보조 viewport).
    - 수정 전 실행: 실패 1(`phase=auxiliary save`, 2단계에서 저장되지 않음). 수정 후 1 통과.
- 3단계는 3.3절 dialog 부모 창의 자동 근거를 보강합니다. headless에는 창 핸들이 없어 `immediate_viewport_window()`가 None이므로 `set_parent` 인자 자체는 단언할 수 없지만, 대화상자 요청이 그 창 pass 안에서 일어남(= eframe이 그 pass 동안 그 창을 `immediate_viewport_window()`로 내놓는 구간, vendored eframe `src/native/immediate.rs`)을 실제 App 경로로 확인합니다.
- 리뷰가 확인하지 못했다고 한 탭 닫기 확인 대화상자의 Save 경로: `tab_close_dialog`는 `show_overlays` 안에서만 그려지고(`application.rs` 2273-2277 `context.viewport_id() == frame_pass.overlay`), `overlay_viewport`(`domains/shell.rs` 1475-1500)는 대화상자가 열린 동안 그 대화상자를 연 focused 창으로 고정됩니다. 그래서 보조 창에서 연 닫기 확인의 Save(untitled `save_untitled`, 잃어버린 초안 `save_missing_draft`)는 그 창 pass에서 picker를 부르고, `parented`가 그 창을 부모로 고릅니다(코드 확인, 자동 검사는 위 3단계와 같은 전제).

### 8.2 shell-5: 남은 범위 재확인

- 실제 eframe immediate 렌더러에서의 hook 실행·마우스 보고, 대화상자가 실제로 그 창에 붙는지는 실기(P23)입니다. 결정 3·4의 구현 범위(입력 경로와 부모 창 선택)는 실제 App 경로 검사 2건(터미널 raw input, 이번 저장·Save As)으로 덮습니다. 행은 complete 유지.

### 8.3 editor-72: `th` 역할 근거 보강(과대 판정에 대한 근거)

- GFM 표: `marked`의 `table`·`tablecell` 렌더러(`/Users/hyunseokbyun/development/TAIDE/node_modules/marked/lib/marked.esm.js` 1764-1800)는 머리 행을 항상 `<thead>` 안에 두고 머리 셀을 `<th>`(속성은 `align`뿐, `scope` 없음)로 냅니다. WAI-ARIA 대응표(`node_modules/aria-query/lib/etc/roles/literal/columnheaderRole.js`·`rowheaderRole.js` 17-30: `th[scope=row|rowgroup]`만 rowheader)로도 GFM 표의 `th`는 columnheader입니다. 미리보기 표의 대부분인 GFM 표에서 native ColumnHeader는 원본과 같습니다.
- 근사가 닿는 곳: 사용자가 쓴 raw HTML의 `<th scope="row|rowgroup">`(규격상 rowheader)와 `thead` 밖 `scope` 없는 `th`(WebKit 암묵 규칙, 원문 미확인). 이 둘은 5절 차이로 남깁니다. `scope`를 읽어 RowHeader를 내려면 공개 구조체 `TableCell.header`의 형을 바꿔야 해(검사 literal 12곳과 동결 remote-web 재확인) 이번 수정에 넣지 않았습니다. 행은 complete 유지(결정 2의 Table·Row·Cell 범위 충족, 차이 기록).
- 비차단 `[table-a11y]` 성능: 셀마다 행·셀 Ui가 더해져 Ui 수가 셀당 약 3배입니다. 표 크기는 parser 예산(`editor-markdown-table.rs` `budget`, `MAX_OUTPUT_BYTES`)으로 상한이 있고 기존 렌더도 화면 밖 셀을 그렸으므로(컬링 없음) 증가는 선형입니다. AccessKit은 화면 밖 행도 노출해야 하므로(WebKit은 모든 행을 노출) 컬링으로 줄이지 않았습니다. 큰 표 프레임 시간 측정은 테스트 부채입니다(재현 조건: 수천 셀 HTML 표 미리보기, 남은 위험: 프레임 시간 증가, 실행 시점: 성능 게이트 또는 실기 P23).

### 8.4 비차단 반영

- `[aux-input]` `Views.raw_frames`: `release_focus`가 view를 지우는 규칙(`*owner == viewport || live.contains(owner)`)과 같은 규칙으로 `raw_frames`도 정리해, 닫힌 보조 창 항목이 남지 않습니다(`terminal_surface.rs` `release_focus`). eframe은 모든 pass의 `RawInput.viewports`에 살아 있는 viewport를 다 넣으므로(vendored eframe `wgpu_integration.rs` 1190-1193) 살아 있는 창의 항목은 지워지지 않습니다.
- `[규칙]` `file-dialogs.rs` `parented`의 `///`를 지웠습니다. `pub(crate)` 함수라 공개 API 문서 예외가 아니고, 외부 crate 줄 번호 인용은 이 QA 2절·3.3절에 있습니다.
- `[dialog-parent]` 8.1절 마지막 항목으로 답했습니다.

### 8.5 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`, 앱 lib는 `--test-threads=2`입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- 실제_app_보조_창_저장_단축키는`(수정 전) | 실패 1: `phase=auxiliary save` |
| 같은 명령(수정 후) | 1 통과 |
| `cargo test ... --lib -- auxiliary_window_tests terminal_agent_tests terminal_surface startup_tests missing_draft_tests save untitled string_audit` | 97 통과, 0 실패(`request_tab_save`를 직접 부르는 startup 검사, 보조 창 검사 전부, 보조 창 터미널 raw input 검사, `raw_frames` 단위 검사 포함. 휴지통 검사는 필터에 없음) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 첫 실행 새 검사 1곳 차이 → 고친 뒤 통과 |
