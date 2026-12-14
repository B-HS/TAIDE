# rw-removal-2 lane 1/1 (followup): 원격 전용 잔재 판정·데스크톱 검사 이전·문서·글꼴 고지

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/rw-removal` (브랜치 `lane/rw-removal`, HEAD `e02a088e`), cargo target `TAIDE-lanes/targets/rw-removal`
- 대상 ID: `removal2-ui-terminal`, `removal2-leftover-api`, `removal2-test-ports`, `removal2-test-cleanup`, `removal2-docs`, `removal2-font-notice`
- 근거: `docs/acknowledge/2026-12-14-native-remote-removal.md`(native 원격 전체 삭제), 앞 단계 QA `2026-12-14-native-lane-rw-removal-client.md`(1/3), `-server.md`(2/3), `-prune-docs.md`(3/3), lane 지시의 "메인 채택 결정" 1~4번. 이 ID들은 기능표 행이 아니므로 기능표의 판정 열은 바꾸지 않았습니다(근거 문장·근거 묶음 표만 고침, 8절).

## 1. 시작 상태

- `git status`: 미커밋 변경 없음. 앞 세 묶음과 메인의 `git rm`이 `e02a088e`에 커밋돼 있어, 앞 QA의 "메인이 지울 파일"(`native/taide-remote-web`, `scripts/build-remote-web.ts`, `tools/m8-remote-rust-*-probe.ts` 4개, 앱 `src/remote-*.rs` 39개)은 이미 없습니다(`ls native scripts tools`로 확인).
- 검사 개수(시작, `cargo test --quiet … -- --list`의 `: test$` 줄 수): 앱 lib 1347, UI lib(`--features native-host,inspection`) 500. 지시의 시작 값과 같습니다.
- 터미널 검사(시작): UI `terminal_surface::tests` 6개. 앱 lib 이름 필터 `terminal` 77개(`terminal_surface::` 50, `application::terminal_agent_tests::` 13, `terminal_fonts::` 6, `terminal_ruler::` 2, `terminal_scrollbar::` 2, `terminal_host::` 1, 이름에 terminal이 든 다른 모듈 3). 통합 검사 `tests/terminal-dispatch.rs` 5, `tests/terminal-host.rs` 57.

## 2. 판정 방법 (메인 채택 결정 1·2)

항목마다 `rg`로 저장소 전체(`native/vendor` 제외)의 호출처를 찾았습니다. 데스크톱 제품 경로(`main.rs` → `NativeApplication`에서 닿는 코드)가 쓰면 남기고, 호출처가 검사뿐이면 그 검사가 데스크톱 제품 코드의 동작을 단언하려고 그 항목을 도구로 쓰는지(남김), 그 항목 자체만 단언하는지(함께 지움) 나눴습니다. 원격 lane 커밋이 더했는지는 이번 판정 기준이 아닙니다(앞 단계의 보존 조건과 다름).

## 3. removal2-ui-terminal

### 3.1 호출처와 판정

`native/taide-native-ui/src/terminal_surface.rs` 밖에서의 참조(`rg -n "terminal_surface::"`와 아래 이름들의 `rg -n "\b(…)\b"`, vendor 제외):

| 항목 | 호출처 | 판정 |
| --- | --- | --- |
| `show_grid` | 없음(이 파일의 검사 2개만) | 지움 |
| `encode_events`, `encode_event`, 비공개 `native_modifiers`·`native_key` | 없음(이 파일의 검사 3개만) | 지움 |
| `InputState`(`preedit`·`clear`) | 없음(위 함수 인자와 검사만). UI `editor_surface.rs`의 `InputState`는 같은 이름의 다른 비공개 타입 | 지움 |
| `terminal_size`, `MIN_COLUMNS`, `MIN_ROWS` | 없음. 앱 `terminal_surface.rs` 50·51행의 `MIN_COLUMNS`·`MIN_ROWS`는 앱 자체 상수 | 지움 |
| `INPUT_BYTES` | 없음. 앱 `terminal_surface.rs` 52행, `application-terminal-agent-tests.rs` 18행, `tests/terminal-host.rs` 1499행은 각자의 상수 | 지움 |
| `Appearance::cell_size` | `show_grid`와 검사만(앱의 `cell_size`는 지역 변수·인자 이름) | 지움 |
| `COMPOSITION_BACKGROUND`·`COMPOSITION_FOREGROUND`, `CURSOR_WIDTH`, `UNDERLINE_WIDTH_DIVISOR`, `STRIKEOUT_WIDTH_DIVISOR` | `show_grid`만. 앱 `terminal_surface.rs` 46·47행은 앱 자체 상수 | 지움 |
| `Appearance`(`new`·`set_font_size`·`command_colors`·`indexed`·`resolve`), `MIN_FONT_SIZE`, `StatusKind`, `StatusColors`, `color32` | 앱 `terminal_surface.rs` 23·24행 재수출, `presentation-refresh.rs` 209·243, `domains/terminal_agent.rs` 103·546·576, 앱 `terminal_surface.rs` 4255(`indexed`)·4837·4981 등(`resolve`), `tests/terminal-host.rs` 175·203 | 남김(데스크톱 사용) |
| 검사 `indexed_색은_ansi_큐브_그레이_순서로_해석한다` | 데스크톱이 쓰는 `Appearance::indexed`를 단언 | 남김 |

지운 UI 검사 5개(모두 지운 항목 자체만 단언):

- `terminal_surface::tests::브라우저_ctrl_조합은_command_플래그가_함께_와도_pty_제어문자로_바꾸고_cmd_조합은_버린다`
- `terminal_surface::tests::ime_commit은_utf8로_보내고_조합중_text와_key는_보내지_않는다`
- `terminal_surface::tests::ctrl_v가_pty에_쓰이면_같은_입력의_브라우저_paste는_버리고_cmd_v_paste는_보낸다`
- `terminal_surface::tests::show_grid는_넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다`
- `terminal_surface::tests::포커스된_터미널은_커서_칸을_ime_위치로_요청하고_조합_글자를_커서에_그린다`

검사 helper(`core`, `appearance`, `browser_modifiers`, `key`, `grid_frame`)와 상수(`COLUMNS`, `ROWS`, `HISTORY`, `FONT_SIZE`, `SCREEN`)는 이 검사들만 써서 함께 지웠습니다. 남은 import는 `egui::{Color32, FontId}`, `taide_native_terminal_emulator::{CellFlags, Color, Colors, NamedColor, Rgb}`입니다. UI `Cargo.toml`은 바꾸지 않았습니다(`taide_native_terminal_emulator`는 남은 코드가 계속 씀).

데스크톱 쪽의 같은 성격 동작은 앱이 자기 코드로 합니다: 입력 인코딩은 앱 `terminal_surface.rs`의 `taide_native_terminal::input::encode_input`(4139·9852행)과 `terminal-input-tests.rs`, 그리기는 앱 `terminal_surface.rs` `paint`(4944행)의 배경·글자 두 단계(4987행 `for background_pass in [true, false]`), IME 조합 표시는 검사 `조합중_preedit는_xterm_composition_view처럼_커서칸에_검은바탕_흰글자로_그리고_ime_커서를_알린다`. 검사 `borrowed_grid의_palette_wide_nfd와_독립_scroll_선택을_그린다`(9017행)는 wide 글자·NFD·선택이 그려지는지만 보고 그리는 순서는 단언하지 않습니다. 넓은 문자 오른쪽 spacer 배경을 글자보다 먼저 그리는 순서는 처음에 데스크톱 검사가 없었고, 15절 수정에서 앱 검사 `terminal_surface::tests::넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다`를 더했습니다(지운 UI 검사와 같은 단언).

### 3.2 결과

- UI `terminal_surface::tests` 6 → 1. UI lib 500 → 495.
- 데스크톱 터미널 검사는 같은 수로 통과: 앱 lib 필터 `terminal` 77 passed(시작 77), `tests/terminal-host.rs` 57 passed(시작 57), `tests/terminal-dispatch.rs` 5 passed(시작 5, 4.2절의 이름 바뀐 1개 포함).

## 4. removal2-leftover-api

### 4.1 (a) UI snippet catalog의 disconnected·reconnect

| 항목 | 호출처 | 판정 | 처리 |
| --- | --- | --- | --- |
| `snippet_catalog::Catalog::disconnected`(오류 문구 "remote snippet catalog connection is closed"), `Catalog::reconnect` | `settings_view::Views::disconnect_snippets`·`reconnect_snippets`와 `snippet-catalog.rs` 검사 352~366행만 | 지움(제품 호출처는 지운 remote-web뿐) | **보류**: 호출하는 `Views::reconnect_snippets`·`disconnect_snippets`가 `native/taide-native-ui/src/settings-view.rs` 409~415행에 있고, 이 파일은 lane 경계(fix-desktop-3 영역, "그 파일들은 건드리지 않습니다")입니다. 한쪽만 지우면 컴파일되지 않아 둘 다 남겼습니다 |
| `settings_view::Views::reconnect_snippets`·`disconnect_snippets` | 없음(`rg -n "reconnect_snippets|disconnect_snippets" native`가 정의만 찾음) | 지움 | 위와 같은 이유로 보류 |

메인이 fix-desktop-3 병합 뒤 할 일(unresolved): `settings-view.rs`의 두 메서드 삭제, `snippet-catalog.rs`의 두 메서드 삭제, 검사 `앱_전체_snippet_catalog는_관찰자_중복_신선도_실패_변경_세대와_단절을_보존한다`의 352~364행(`invalidate` → `disconnected` → 늦은 응답 거절 → `reconnect`)을 지우고 마지막 단언(catalog drop 뒤 요청 비활성)은 `catalog.invalidate(); let pending = catalog.next_read().unwrap(); drop(catalog); assert!(!pending.is_active());`로 유지. 검사 이름의 "단절"도 그때 빼야 합니다. `disconnect_snippets`가 부르는 비공개 `Views::accept_snippet_observers`(`settings-view.rs` 403행)는 `observe_snippet_list`(376행)·`accept_snippet_catalog`(392행)도 부르므로 두 메서드를 지운 뒤에도 쓰이고 dead code 경고가 나지 않습니다(15절 수정에서 `rg -n "accept_snippet_observers"`로 확인).

### 4.2 (b) 앱 터미널 Hub의 원격 관찰(Renderer) 경로

| 항목 | 호출처 | 판정 |
| --- | --- | --- |
| `terminal_host::Hub::spawn_observed_with_initial_sink` | 없음(유일한 호출처였던 `remote-terminal.rs` `pty_spawn`이 `ca93f3c2` 뒤 삭제) | 지움 |
| `terminal_dispatch::ObservePorts` | `spawn_observed_with_initial_sink`, `SessionPorts::Renderer`, 통합 검사 `tests/terminal-dispatch.rs` 1개 | 지움 |
| `terminal_dispatch::SessionPorts`(`Native`·`Renderer`)와 `command_colors()` | `terminal_host.rs`의 spawn·`run_actor`·`consume`만. `Renderer`를 만들던 곳이 없어지면 한 variant만 남는 감싸개라 함께 지우고 `EffectPorts`를 직접 넘김 | 지움 |
| `Dispatcher::consume_observed` | `consume_display`의 `Renderer` 분기, 통합 검사 1개 | 지움 |
| `Dispatcher::consume_display` | `terminal_host::consume`만(분기 감싸개) | 지움, `consume`이 `consume_with_reply_policy`를 직접 부름 |
| `Hub::spawn`, `Hub::spawn_with_initial_sink`, `Dispatcher::consume`·`consume_with_reply_policy`, `ConsumptionPorts`, `EffectPorts` | 데스크톱 터미널 탭 spawn(`terminal_tabs`), `terminal_host.rs` 702·896행 | 남김 |

실제 앱 경로: `main.rs` → `NativeApplication::new_with_overrides` → `terminal_tabs::Tabs` → `Hub::spawn` → `spawn_with_initial_sink`(본문은 이전 `spawn_display_with_initial_sink`를 그대로 옮김) → `run_actor(.., EffectPorts, ..)` → `consume` → `consume_with_reply_policy(.., can_reply)`. `can_reply`는 이전과 같이 `exit_code.is_none()`이고, 종료된 세션은 `queries: None` 경로로 소비합니다(이전 `consume_display`의 `Native` 분기와 같은 호출).

통합 검사 `renderer_관찰은_모든_query를_쓰지_않고_metadata_timer_observer를_보존한다`는 `ObservePorts`·`consume_observed`를 썼지만, 단언하는 동작(query 응답을 쓰지 않음, cwd metadata·명령 timer 사건·agent 분류·stream observer·bell·순서 어긋난 재소비 거절)은 `queries: None`인 `consume_ports`이고 데스크톱도 종료된 세션에서 같은 경로를 씁니다. 그래서 지우지 않고 데스크톱 진입으로 옮겼습니다(5절 표 1행).

### 4.3 (c) 세 QA 문서의 '남긴 것' 표 나머지

| 출처 | 항목 | 호출처·현재 상태 | 판정 |
| --- | --- | --- | --- |
| client 7절 | 앱 `remote-assets.rs`·`remote-assets-tests.rs`, startup·json 검사의 `bin/remote-public` | server 묶음이 지움(`rg -n -i "remote-public" native`는 vendor 제외 0건) | 처리됨 |
| client 7절 | UI·editor `cfg(target_arch = "wasm32")` | prune-docs가 지움(완료 조건 rg 0건) | 처리됨 |
| client 7절 | `crates/taide-model/Cargo.toml` wasm32 target 절 | 공용 crate(Tauri와 공유) | 남김(결정 '지우지 않는 것') |
| client 7절 | native 각 crate `Cargo.lock`의 `wasm-bindgen` | vendor fork·외부 crate의 wasm32 조건부 의존에서 옴. 이 lane은 Cargo 변경 금지 | 남김 |
| client 7절 | `THIRD_PARTY_LICENSES.md` remote-web 글꼴 고지 | prune-docs가 정리(`rg -n -i "remote-web|taide-remote" THIRD_PARTY_LICENSES.md` 0건), 글꼴 고지는 9절 | 처리됨 |
| client 7절 | `release.yml`·`ci.yml`의 bun | 데스크톱 `package-native.ts`와 UI snippet 검사의 oracle이 씀 | 남김(데스크톱 사용) |
| client 7절 | docs/utils 날짜별 script | 과거 기록 | 남김 |
| client 7절 | `docs/utils/2026-11-30-native-matrix-count.ts --remote` | 제품 코드가 아닌 문서 집계 script. 기능표에 원격 30행이 not-applicable로 남아 있어 계속 셈(실행 결과 `{"scope":"remote","not-applicable":30,"rows":30}`) | 남김 |
| client 7절 | `04-rules-and-conventions.md` 3절 | prune-docs가 "갱신(2026-12-14)" 줄을 더함 | 처리됨 |
| server 10절 | `Hub::spawn_observed_with_initial_sink`, `ObservePorts`, `SessionPorts::Renderer`, `consume_observed` | 4.2절 | 지움 |
| server 10절 | `terminal_host::Session::write_raw`(작업 이름 `native-terminal-remote-write`) | 데스크톱 `domains/editor.rs` 379행 | 남김. 작업 이름 문자열은 동작과 무관한 표시라 리네임하지 않음 |
| server 10절 | `bootstrap.rs` `REMOTE_CONCURRENT`·`RemoteDispatchLimiter`, 검사 fixture의 같은 값 | 공용 `taide_runtime::AppServices::new`의 필수 인자(`crates/taide-runtime/src/app_services.rs` 36·47행) | 남김 |
| server 10절 | 공용 `AppServices::remote`, `AppEvent::RemoteStateChanged`, `taide_model::remote`, `SecretAccount::RemoteAccess`, `remote.*` locale 키 | 공용 crate·카탈로그 | 남김(결정) |
| server 10절 | `application-settings-sync-remote-tests.rs` 파일 이름, 검사 이름 `실제_app_exit는_서버_세션_…` | 이름만의 문제 | 남김(요청 밖 리네임) |
| server 10절 | UI `keybinding-editor.rs` doc comment | prune-docs가 지움 | 처리됨 |
| server 10절·prune 2.4절 | `snippet-catalog.rs` 오류 문구, `Catalog::disconnected`·`reconnect`, `Views::reconnect_snippets`·`disconnect_snippets` | 4.1절 | 지움 판정, 경계로 보류 |
| server 10절·prune 2.4절 | UI `presentation-tests.rs` `REMOTE_REQUIRED_SHELL_TOKENS` | 검사 `shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다`가 데스크톱이 쓰는 `presentation::shell_colors`의 필수 토큰 목록으로 씀 | 남김(도구) |
| server 10절·prune 2.4절 | UI `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_…` | 데스크톱 `explorer.rs` 행 이름 label의 `.selectable(false)`(`c6bc2b6a`, 원본 `file-tree-row.tsx` 62 `select-none`)를 전역 설정 없이 따로 단언. 데스크톱은 전역 `disable_label_text_selection`도 켜지만 행 쪽 수정 자체는 데스크톱 제품 코드 | 남김(도구) |
| prune 2.4절 | UI `keybinding-editor-tests.rs` 1113~1143행의 `remote` 변수 | 데스크톱이 부르는 `Editor::with_unavailable_rows_disabled`(앱 `application.rs` 430행)의 효과를 "빼면 편집이 열린다"로 대조. 단언 대상은 데스크톱 builder | 남김(도구). 변수 이름만 원격 |
| server 10절 | 앱 `file-log.rs` `tokio_tungstenite` 로그 수준 | 데스크톱 `ide-server.rs` 16~21·307행 | 남김 |
| server 10절·prune 2.4절 | 기능표 근거 묶음 표의 remote 링크, `native/vendor/README.md` 9·10행 | 8절 | 고침 |
| prune 2.4절 | `web-time`과 `web_time::Instant` | 데스크톱 UI 전체가 씀 | 남김(지시) |
| prune 2.4절 | editor `FindQuery::find_*_with`·`replacement_edits_with` 시계 인자 | 데스크톱 UI `editor-find.rs`가 씀 | 남김(지시) |
| prune 2.4절 | `font_preview::PlatformPainter` 별칭 | UI `font-preview.rs` 24·106행(데스크톱 `Previews`가 씀) | 남김 |
| prune 2.4절 | UI `native-host` feature | 구조 | 남김(지시) |
| prune 2.4절 | 저장소 루트 `README.md` 27행 "Remote control" | Tauri 앱 설명 | 남김 |

## 5. removal2-test-ports

삭제된 검사 본문은 `git -C <worktree> show ca93f3c2:<경로>`로 읽었습니다.

| 원래 검사(삭제·변경 전) | 새 검사(파일) | 옮긴 단언 | 옮기지 않은 것과 이유 |
| --- | --- | --- | --- |
| 통합 `renderer_관찰은_모든_query를_쓰지_않고_metadata_timer_observer를_보존한다`(`tests/terminal-dispatch.rs`, `ObservePorts`·`consume_observed`) | `응답할_수_없는_소비는_모든_query를_쓰지_않고_metadata_timer_observer를_보존한다`(같은 파일, `EffectPorts`·`consume_with_reply_policy(.., false)`) | 첫 frame에 PtyWrite·NativeColorRequest·NativeTextAreaSizeRequest가 있음, 소비 뒤 cwd `/synthetic/two`, agent `Idle`, 두 번째 frame 소비, 같은 frame 재소비 `Err`, writer에 쓴 바이트 없음, `updated` 2회, bell 1회, stream에 `Title("finished")`, 사건 3개와 `TerminalCommandFinished{cwd:"/synthetic/three", exit_code:7, duration_ms:5500}`, 감독 tracked 0. 더한 단언: `color`·`geometry` query 포트가 한 번도 불리지 않음(`queries == 0`) | 없음 |
| `remote_utilities::tests::font와_usage_wire_첫_sample_null_분류_라벨_순서와_shutdown_정책을_보존한다` | `system_usage::tests::사용량_수집은_첫_sample_cpu_null과_라벨_provider_순서와_분류를_보존하고_감독_종료뒤_수집하지_않는다`(`system-usage-tests.rs`) | `begin_shutdown` 뒤에도 수집됨, 요약 `SystemUsage{cpu_percent: None, memory}`, 상세 호출 순서 `root → terminal → agent → lsp → cpu → records`, 행 3개, 첫 행 전체 값(`CHILD_PID`, Lsp, "lsp", cpu 50.0, memory×4), gopls 행 Lsp, 앱 행 `App`·`TAIDE`·cpu None, 무관 pid 제외, `stop_all` 뒤 두 수집 모두 `Forbidden`이고 provider read 수 불변, 사건 발행 없음(발행하면 panic하는 sink), 종료 뒤 tracked 0 | `font_list` 단언(원격 전용 `Ports::fonts`, 앞 단계가 지움), JSON wire 키(원격 wire) |
| `remote_utilities::tests::font와_usage의_취소한_waiter_뒤에도_시작된_blocking_worker를_회수한다` | `system_usage::tests::사용량_수집은_취소된_waiter_뒤에도_시작된_blocking_worker를_회수한다` | `collect_usage`와 `collect_breakdown` 각각 새 서비스로: blocking sample 시작 통지까지 대기(그 전에 끝나면 실패), waiter drop 뒤 tracked 1, `shutdown` 첫 poll pending·tracked 1, gate를 열면 shutdown 완료·tracked 0, provider read 1 | `font_list` 반복(원격 전용) |
| `remote_utilities::tests::pid_실패와_sample_panic_오류를_보존하고_미사용_os_provider를_실행하지_않는다` | `system_usage::tests::상세_수집은_pid_실패를_전파하고_provider를_부르지_않으며_실제_라벨_provider_3개는_빈_결과를_준다` | root pid 실패가 `AppError::Internal("synthetic pid failure")` 그대로 전파, 라벨·cpu·records provider 호출 없음, tracked 0, 실제 `Ports::new(&services, domain_label_providers())`의 provider 3개가 프로젝트 1개 상태에서 모두 빈 결과, provider read 0 | `font_list` panic → `Internal`(원격 전용 fonts 포트). blocking worker panic → `Internal` 변환은 공용 `TaskSupervisor::run_blocking_result`의 성질이고 `crates/taide-runtime/src/task_supervisor.rs` 427행 검사가 단언 |
| `remote_utilities::tests::catalog_정책_remaining과_실제_합성_task_발견은_명령을_실행하지_않는다` | 옮기지 않음 | - | 원격 명령 catalog·allow 정책·wire 라우팅 검사. task 발견 자체는 공용 `crates/taide-task/src/service.rs` 검사(201~394행)와 데스크톱 `실제_app_보조창_task_runner는_…`(`application-terminal-agent-tests.rs` 1846행)가 단언 |
| `application::view_state_tests::실제_프로젝트_닫힘은_위치_디스크_저장_오류에서_본문을_보존하고_재시도한다`(원격 `project_close`) | `application::view_state_tests::실제_host_프로젝트_닫힘은_위치_디스크_저장_오류에서_본문을_보존하고_재시도한다`(`application-view-state-tests.rs`, `HostCommand::Shell(Command::CloseProject)`) | 레이아웃 파일 자리에 디렉터리를 두면 닫기가 실패(데스크톱은 `HostReply::Failed` → 오류 toast가 하나 늘어날 때까지 대기)하고 project·layout이 남으며 `dirty_layouts`에 들어 있음, 본문 선택과 문서 텍스트 보존, 디렉터리를 지우고 다시 닫으면 project·layout이 없어짐, 디스크 layout의 탭 `cursorState[0].position == {2, 5}`, 파일 내용 불변, `on_exit` 뒤 tracked 0 | 원격의 `Err` 결과값 자체(데스크톱은 같은 실패를 toast로 알림) |
| `application::view_state_tests::실제_remote_탭_명령과_프로젝트_종료는_최신_본문_위치를_보존한다`의 프로젝트 닫기 부분 | `application::view_state_tests::실제_host_프로젝트_닫힘은_분리_전에_다른_본문의_최신_위치를_디스크에_저장한다`(같은 파일, host `OpenFileTab`으로 peer 탭을 열고 `CloseProject`) | peer 본문 위치를 바꾼 직후 닫으면 project·layout이 없어지고, 디스크 layout의 peer 탭 view_state가 있으며 `cursorState[0].position == {1, 2}`("project close must flush the latest peer position before detach"), 원래 파일 내용 불변 | 원격 `layout_open_tab`·`layout_close_tab`의 이전 본문 위치 저장 단언은 데스크톱 경로로 이미 단언됨: `실제_ide_파일_열기와_닫힘은_본문의_최신_위치를_저장한다`, `실제_셸_탭_전환과_host_preview_열기는_이전_본문의_최신_위치를_저장한다`, `실제_탭_닫힘은_최신_선택과_scroll을_최근_닫힘에_보존하고_다시_열때_복원한다` |

실제 앱 경로: 프로젝트 닫기는 rail·메뉴의 `ShellIntent::CloseProject` → `domains/shell.rs` 713·1099행 `close_project` → `HostCommand::Shell(Command::CloseProject)` → 280~299행(`flush_view_states` → `flush_layouts` → `project_close`, 실패는 `HostReply::Failed`). 시스템 사용량은 `application.rs` 399행 `system_usage::Sampler::new(system_usage::Ports::new(..))` → `Sampler::tick` → `collect_usage`·`collect_breakdown`(새 검사는 이 두 함수를 직접 부름). 터미널은 4.2절.

server QA 7절 테스트 부채 두 항목(데스크톱 `CloseProject` 저장 실패·재시도, 상세 수집의 pid 실패·worker 회수)은 위 표로 해소됐습니다. 그 밖에 앞 단계가 지운 원격 모듈 검사 78개는 이번 지시가 정한 항목 밖이라 다시 감사하지 않았습니다(10절).

## 6. removal2-test-cleanup

| 파일 | 검사 | 지운 잔재 | 근거 |
| --- | --- | --- | --- |
| `application-view-state-tests.rs` | `실제_host_프로젝트_열기는_최신_위치를_저장한다` | 두 번째 프로젝트(`Project`·layout·`ProjectRef`), `ShellSlotTree::Split`로 넣은 두 번째 slot, 함수 안 `use` 4줄. `fixture_with_view_state_and_setup(.., setup)` → `fixture_with_view_state(..)` | 앞 단계가 지운 원격 `session_focus_shell_slot`·`shell_slot_close`·`project_activate` 반복만 썼고 남은 단언(host `OpenProject` 뒤 위치 저장, 문서 보존)은 쓰지 않음. 단언은 바꾸지 않았고 setup 없이 통과(10절) |
| `application-terminal-agent-tests.rs` | `실제_app_ide_close_tab은_dirty_확인없이_닫고_…` | diff 대기 튜플의 `request_id` 원소(`(request_id, response, owner)` → `(response, owner)`) | 앞 단계가 지운 원격 `ide:close-tab-requested` frame 기대값 비교에만 쓰였음. `owner`는 pending diff 수명이라 남김 |

앞 단계가 고친 다른 검사 파일(`application-exit-tests.rs`, `application-file-loading-tests.rs`, `application-json-tests.rs`, `application-ports-tests.rs`, `application-settings-*-tests.rs`, `bootstrap-shell-tests.rs`, `event-relay-tests.rs`, `lsp-process-tests.rs`, `settings-integrations-tests.rs`, `system-usage-tests.rs`, UI `settings-sections-*-tests.rs`, `tests/editor_surface.rs`)은 `e02a088e` diff와 `rg -n -i "remote|원격"`으로 확인했고 쓰이지 않는 원격 setup은 없었습니다(남은 "remote"는 Sync·Git 원격과 공용 enum 분기). `application-startup-tests.rs`는 fix-desktop-flaky 경계라 보지 않았습니다.

처음에는 보고만 했던 것: `application-code-actions-tests.rs` 155행과 `application-inlay-hints-tests.rs` 370행의 `settings.remote_access_enabled = false;`. 원격 서버가 없어져 효과가 없는 준비 줄이고 기본값도 false(`crates/taide-model/src/settings.rs` 587행)입니다. 두 파일은 경계 파일이 아니고 메인 채택 결정 1에 해당해 15절 수정에서 지웠습니다.

## 7. 원본 동작 근거

이 lane은 기능 추가가 없고 원격 삭제(사용자 결정)와 검사 이전만 합니다. 옮긴 검사의 기대값은 삭제된 검사 본문(`ca93f3c2`)과 같고, 데스크톱 진입점만 바꿨습니다. 원본 TS 근거는 각 원래 검사의 QA(기능표 settings·terminal-agent·editor-state 행)에 있습니다.

## 8. removal2-docs

| 문서 | 바꾼 것 |
| --- | --- |
| 기능표 terminal-agent-11 | "같은 Hub를 쓰는 원격 spawn 세션(`application.rs` 387 `remote_terminal::Ports.terminals`)" → IDE 도구 spawn 세션(`application.rs` 361 `application_ports::Ports::new(terminals.hub().clone(), ..)` → `application-ports.rs` 76 `ide_tools::LayoutActions::new`)과 "갱신 2026-12-14" 표기. 판정 근거(Hub의 모든 세션에 history 적용, crate `tests/history.rs`, `terminal-host`, App 검사)는 그대로 충분 |
| 기능표 settings-17 | "주입 `remote_agents::Ports`" → "주입 `settings_ports::AgentPorts`"(옮긴 타입, `settings-ports.rs`). 판정 근거([U]·[A] 검사)는 그대로 |
| 근거 묶음 36행 `editor-state` | `remote-layout.rs`·`remote-projects.rs`·`remote-dispatch.rs` → `domains/shell.rs`(데스크톱 프로젝트 닫기 flush), 검사 `remote-{layout,projects,dispatch}-tests.rs` 삭제(같은 칸의 `application-view-state-tests.rs`가 5절의 닫기 검사를 가짐) |
| 근거 묶음 42행 `panel-search` | `remote-search.rs` 삭제(대응 없음, 나머지 근거 유지) |
| 근거 묶음 43행 `panel-git` | `remote-git.rs` 삭제(git 무효화는 이미 칸에 있는 `event-relay.rs` `GitEvents`), 검사 `remote-git-tests.rs` → `event-relay-tests.rs`(`실제_bootstrap_relay는_git_before_forward와_소유권을_보존한다`) |
| 근거 묶음 46행 `browser-frozen` | `native/taide-remote-web/src/lib.rs`·`Cargo.toml` → `docs/acknowledge/2026-12-14-native-remote-removal.md`. 이 묶음의 유일한 행 preview-39는 not-applicable이라 근거는 삭제 결정 문서 |
| 근거 묶음 51행 `integrations` | `remote-utilities.rs` → `system-usage.rs`, `remote-agents.rs` → `settings-ports.rs`, 검사 `remote-utilities-tests.rs` → `system-usage-tests.rs`(5절 이전 검사 포함), `remote-agents-tests.rs` 삭제(원격 `agent_list` 등 대응 없음. `AgentPorts`는 같은 칸의 `settings-integrations-tests.rs`와 settings 검사가 씀) |
| 근거 묶음 55행 `shell-projects` | `remote-projects.rs` → `domains/shell.rs`, 검사 `remote-projects-tests.rs` → `application-view-state-tests.rs` |
| `03-architecture.md` 1.1절 server 갱신 줄 | "파일 40개" → "파일 39개" |
| `03-architecture.md` 11.1절 | "갱신(2026-12-14, rw-removal-2 followup)" 한 줄(3·4.2절 요약) |
| `20-gates-31-33.md` 31-B6 | "갱신(2026-12-14, rw-removal-2 followup)" 한 줄(9절 요약) |
| `native/vendor/README.md` | 머리 갱신일 2026-12-14와 remote-web 삭제 한 문장, 표 `eframe` "쓰는 곳"에서 "remote-web 선택 의존" 삭제, `egui-input` "쓰는 곳"을 "앱·UI의 `[patch.crates-io]`"로(앱 `Cargo.toml` 110행, UI `Cargo.toml` 70행, `experiments/native-shell-spike`는 eframe만 path 의존). vendor 코드는 그대로 |

server QA는 고치지 않았습니다: 1절 12행이 이미 "39개 파일"이고 "40개"는 결정 문서(`docs/acknowledge/2026-12-14-native-remote-removal.md` 23행)를 인용한 말입니다. 결정 문서는 사용자 결정 기록이라 고치지 않았습니다(unresolved에 적음).

기능표에서 지시 밖이라 고치지 않은 것: 402행 탐색기 행 근거의 "원격 브라우저 클라이언트의 탐색기 행(`remote-surfaces.rs` 655 `show_with_icons`)도 함께 고칩니다" 문장, 원격 30행(not-applicable, "삭제 전 기록")의 옛 경로. 상단 합계 표는 건드리지 않았습니다. 집계: `bun …/docs/utils/2026-11-30-native-matrix-count.ts --remote` exit 0, `{"complete":582,"not-applicable":26,"partial":5,"rows":613,…}`, 원격 `{"not-applicable":30,"rows":30}`(prune-docs 끝과 같음).

## 9. removal2-font-notice

`epaint_default_fonts` 0.36.2(cargo registry `index.crates.io-1949cf8c6b5b557f/epaint_default_fonts-0.36.2`)의 `src/lib.rs` 16·27·36·47행이 네 글꼴을 `include_bytes!`로 싣고, `Cargo.toml` 46행 license는 `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`입니다.

| 글꼴 | crate 안 라이선스 파일 | `THIRD_PARTY_LICENSES.md` 고지(이전) | 대조 결과와 처리 |
| --- | --- | --- | --- |
| `Ubuntu-Light.ttf` | `fonts/UFL.txt`(96줄) | Ubuntu Font Licence 1.0 전문 | 줄 수·문장 일치(전문 블록 96줄). 저작권자 줄은 crate 텍스트 파일에 없음(ttf 이름 표의 ASCII 문자열에서도 찾지 못함) → 지어 쓰지 않음, unresolved |
| `Hack-Regular.ttf` | `fonts/Hack-Regular.txt`(Hack MIT, DejaVu public domain, Bitstream Vera License 전문) | 저작권 요약만, Bitstream Vera License 전문 없음 | 요약 문장은 일치. 파일 전문(31줄)을 그대로 더함(`sed -n` 출력으로 원문과 줄 단위 확인). prune-docs 7절 테스트 부채 "Bitstream Vera License 전문" 해소 |
| `NotoEmoji-Regular.ttf` | `fonts/OFL.txt`(OFL 1.1, 저작권 줄 없음) | OFL 1.1, Noto Sans 절의 전문 참조 | Noto Sans 절 전문(fixture `OFL-NotoSansKR.txt`)과 `diff`: 머리(저작권 줄·URL `https`)와 줄바꿈 위치만 다르고 조항 문장은 같음. 저작권자 줄은 crate에 없음 → 지어 쓰지 않음, unresolved |
| `emoji-icon-font.ttf` | `fonts/emoji-icon-font-mit-license.txt`(MIT, Copyright (c) 2014 John Slegers) | 저작권 줄과 MIT, "Full MIT License Text" 참조 | 저작권 줄 일치, MIT 조항 문장 일치(줄바꿈만 다름) |

`cargo metadata`는 쓰지 않고 registry 소스를 직접 읽었습니다(지시의 crate 소스 읽기 예외).

## 10. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet …/taide-native-app/Cargo.toml --lib … -- --list`(시작) | 1347 |
| `cargo test --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --lib … -- --list`(시작) | 500 |
| `cargo check --quiet …/taide-native-app/Cargo.toml --all-targets --locked --offline …` | exit 0, 경고는 모두 `native/vendor`(eframe·egui-input·wry-preview 기존 경고) |
| `cargo check --quiet …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --locked --offline …` | exit 0, UI 경고 0 |
| `cargo clippy --quiet …/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline … -- -D warnings` | exit 0(아래 fmt 수정 뒤 다시 실행해도 exit 0) |
| `cargo clippy --quiet …/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --no-deps --locked --offline … -- -D warnings` | exit 0 |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 처음 exit 1(새 검사 2곳의 줄바꿈), rustfmt 모양으로 고친 뒤 exit 0 |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` | exit 0 |
| 앱 lib `-- --test-threads=2 system_usage::tests::` | 5 passed(기존 2 + 새 3) |
| 앱 lib `-- --test-threads=2 view_state_tests::실제_host_프로젝트_` | 3 passed(setup을 지운 열기 검사 + 새 닫기 검사 2) |
| 앱 lib `-- --test-threads=2 terminal_agent_tests::실제_app_ide_close_tab` | 1 passed |
| 앱 lib `-- --test-threads=2 terminal` | 77 passed, 1275 filtered out(시작 77) |
| `cargo test --quiet …/taide-native-app/Cargo.toml --test terminal-dispatch --test terminal-host … --no-fail-fast -- --test-threads=2` | terminal-dispatch 5 passed, terminal-host 57 passed |
| UI 전체 `cargo test --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection … --no-fail-fast -- --skip snippet_` | lib `492 passed; 3 filtered out`(= 495), 통합 target 모두 ok(`tests/editor_surface.rs` 89 등). 실패 1개는 앞 묶음과 같은 `tests/snippet-parser.rs` `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`: worktree에 node_modules가 없어 bun oracle이 Monaco 원본을 찾지 못함. 이 lane 변경과 무관해 "실행하지 않음"으로 둡니다(메인 병합 게이트) |
| 앱 lib 전체(lane 예외 1) | 11절 |
| `bun …/docs/utils/2026-11-30-native-matrix-count.ts --remote` | exit 0, 8절 |

실행하지 않은 것: `native/taide-remote-web` wasm check(crate가 삭제돼 대상 없음), `string_audit` 별도 실행(사용자 문구를 더하지 않음, 앱 lib 전체에 포함), GUI, 앱 통합 검사 중 terminal-dispatch·terminal-host 밖의 target(바꾼 공개 API는 `terminal_dispatch`·`terminal_host`뿐), 휴지통 검사, `prettier`(worktree에 node_modules 없음, `THIRD_PARTY_LICENSES.md`는 기존 문단 모양을 따름).

## 11. 앱 lib 전체 검사와 개수 대조

- LSP mock: `…/targets/rw-removal/debug/examples/native-lsp-mock` 있음(앞 묶음 빌드 재사용).
- 앱 lib 전체(lane 예외 1): `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/rw-removal --no-fail-fast -- --test-threads=4 --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_… --skip 실제_workspace_delete는_…` → exit 0, `test result: ok. 1352 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 96.71s`. `string_audit` 포함. 2026-12-13에 흔들린 일곱 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)를 포함해 실패 없음(단독 재실행 불필요). 휴지통 `--skip` 셋은 모두 lib에 없어(첫째는 앞 단계에서 지워짐, 둘째·셋째는 통합 검사) 거른 것이 없습니다.

| 대상 | 시작 | 지운 검사 | 더한 검사 | 기대 | 끝 | 일치 |
| --- | --- | --- | --- | --- | --- | --- |
| 앱 lib | 1347 | 0 | 5(`system_usage` 3, `view_state_tests` 2) | 1352 | 1352(전체 실행 passed, filtered 0) | 예 |
| UI lib(`--features native-host,inspection`) | 500 | 5(3.1절) | 0 | 495 | 495(492 passed + `snippet_` 3 filtered) | 예 |
| 앱 통합 `tests/terminal-dispatch.rs` | 5 | 0 | 0(1개 이름·진입 변경) | 5 | 5 | 예 |

이름이 바뀐 검사: 통합 `renderer_관찰은_모든_query를_쓰지_않고_metadata_timer_observer를_보존한다` → `응답할_수_없는_소비는_모든_query를_쓰지_않고_metadata_timer_observer를_보존한다`(개수 영향 없음).

## 12. 메인이 지울 파일

없음.

## 13. 남은 범위

- unresolved: 4.1절 snippet catalog 4개 메서드와 검사 일부(경계 파일 `settings-view.rs` 때문에 보류, 메인이 fix-desktop-3 병합 뒤 처리), Ubuntu-Light·NotoEmoji 저작권자 줄(crate 텍스트에 없음), 결정 문서의 "40개" 표기, 8절 기능표 402행 문장. (6절 준비 줄 2개는 15절 수정에서 지워 unresolved에서 뺐습니다.)
- 테스트 부채:

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 앞 단계가 지운 원격 모듈 검사 78개의 데스크톱 단언 재감사 | `git show ca93f3c2:native/taide-native-app/src/remote-*-tests.rs`를 데스크톱 검사와 대조 | 이번 지시가 정한 항목(remote-utilities 3, view state 2, server QA 7절)만 옮김. 원격 LSP·git·preferences·agents·terminal은 앞 QA가 데스크톱 대응 검사(`lsp-process-tests`, `event-relay-tests`, `settings-integrations-tests`, settings 검사, `terminal-host`)를 적어 둠 | 원격 명령 경로로만 단언되던 공용 runtime 동작이 데스크톱 검사에 없을 수 있음 | 공용 runtime action을 고칠 때 |
| 원격 slot 명령(`session_focus_shell_slot`·`shell_slot_close`·`project_activate`) 경로의 위치 저장 | 앞 단계가 지운 반복 | 이번 지시의 이전 대상 밖. 데스크톱 slot 전환·닫기의 위치 저장 검사 여부는 확인하지 않음 | 데스크톱 slot 전환·닫기가 위치 flush를 잃으면 이 파일의 검사가 잡지 못할 수 있음 | slot 흐름을 고칠 때 |
| 데스크톱 번들 안 고지 파일 | 서명 번들 `Contents/Resources`에 라이선스 파일이 있는지 | `package-native.ts` 변경은 31-B6 몫 | 글꼴 라이선스의 "각 사본에 고지" 조건 | 출시 전 |

## 14. 범위 밖 변경

없음. 바꾼 파일: UI `terminal_surface.rs`, 앱 `terminal_dispatch.rs`·`terminal_host.rs`·`system-usage-tests.rs`·`application-view-state-tests.rs`·`application-terminal-agent-tests.rs`, 15절 수정의 앱 `terminal_surface.rs`(검사 1개 추가만)·`application-code-actions-tests.rs`·`application-inlay-hints-tests.rs`(준비 줄 1줄씩 삭제), 앱 `tests/terminal-dispatch.rs`, 기능표(근거 문장 2행·근거 묶음 6행), `03-architecture.md`, `20-gates-31-33.md`, `native/vendor/README.md`, `THIRD_PARTY_LICENSES.md`, 이 QA. 경계 파일(fix-desktop-flaky 7개, fix-desktop-3의 `settings-view.rs` 등)은 건드리지 않았습니다. `Cargo.toml`·`Cargo.lock`은 바꾸지 않았고, 지운 코드 때문에 쓰이지 않게 된 의존은 없습니다(UI의 `taide_native_terminal_emulator`는 남은 `Appearance`가 씀).

## 15. 수정 (rw-removal-2 리뷰 반영, 2026-12-14)

차단 항목은 없었고, 과대 판정 3건과 비차단 항목을 실제 코드로 확인해 아래처럼 처리했습니다.

### 15.1 과대 판정

| ID | 리뷰 지적 | 확인 | 처리 | 판정 |
| --- | --- | --- | --- | --- |
| `removal2-ui-terminal` | 3.1절의 "데스크톱이 자기 검사가 있다"는 wide 글자 spacer 배경 순서에 대해 사실이 아님 | 맞음. 앱 `terminal_surface.rs` 9017행 검사는 그려짐만 보고 shape 순서는 보지 않으며, `rg -n "spacer" native/taide-native-app/src/terminal_surface.rs`도 제품 코드 3곳(4416·5022·5031행)만 찾았음 | 앱 `terminal_surface.rs` 검사 모듈에 `넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다`를 더함. 데스크톱 `paint`(실제 앱 경로 `main.rs` → `NativeApplication` → `domains/terminal_agent.rs` 723행 `terminal_views.show_staged` → `terminal_surface.rs` 3541행 `paint`)로 "한"을 그리고, 오른쪽 spacer 칸 `Rect`(글자 시작 + 셀 폭 1칸, 크기 1셀)의 `Shape::Rect` 위치가 "한" `Shape::Text`보다 앞임을 단언. 지운 UI 검사 `show_grid는_넓은_문자_오른쪽_spacer_배경을_글자보다_먼저_그린다`와 같은 단언(약화 없음). 3.1절 마지막 문단을 사실대로 고침 | complete |
| `removal2-test-cleanup` | 효과 없는 원격 준비 줄 2개(code-actions 155, inlay-hints 370)를 알고도 남김, 두 파일은 경계 밖 | 맞음. `rg -n "remote_access_enabled" native crates`에서 데스크톱 앱 제품 코드는 이 필드를 읽지 않고(공용 `taide-settings`·`taide-sync`만), 기본값 false | 두 줄 삭제. 같은 필드를 `true`로 두는 `application-settings-sync-remote-tests.rs` 314행은 데스크톱 설정 저장이 공용 설정 파일의 원격 필드를 보존하는지 단언하는 도구라 남김, `application-startup-tests.rs` 1712행은 fix-desktop-flaky 경계라 보지 않음. 6절 문단과 13절 unresolved를 고침 | complete |
| `removal2-leftover-api` | 과장 없음 | - | 4.1절에 `accept_snippet_observers` 확인만 더함(15.2) | partial 유지 |

새 검사의 판별력: 제품 코드 `paint`의 `for background_pass in [true, false]`를 잠시 `[false, true]`로 바꿔 돌리면 `assertion failed: spacer_background < glyph`로 실패하고(1 failed), 되돌린 뒤 통과함을 확인했습니다. 되돌린 뒤 `git diff --stat …/terminal_surface.rs`는 `57 insertions(+)`만입니다(제품 코드 변경 없음).

### 15.2 비차단 항목

| 리뷰 항목 | 처리 |
| --- | --- |
| spacer 순서 데스크톱 검사 없음(테스트 부채 권고) | 테스트 부채 대신 15.1의 검사를 더해 해소 |
| `system-usage-tests.rs`의 `rows[2].label == APP_PROCESS_LABEL` | 원본(`git show ca93f3c2:…/remote-utilities-tests.rs`의 `rows[2]["label"] == "TAIDE"`)대로 리터럴 `"TAIDE"`로 되돌림. `APP_PROCESS_LABEL`은 `system-usage.rs` 139행 제품 코드가 계속 씀 |
| code-actions 155·inlay-hints 370 준비 줄 | 15.1대로 삭제 |
| 6절 상호 참조 "9절" 오기 | "10절"로 고침 |
| `03-architecture.md` 24행 | 줄 끝에 "(2026-12-14 삭제됨: … 11.1절 갱신 줄 참고)"를 더함 |
| `native/vendor/README.md` 범위 | 리뷰도 범위 위반으로 보지 않음. 변경 없음 |
| 4.1절 `accept_snippet_observers` dead code 여부 | `rg -n "accept_snippet_observers" native/taide-native-ui/src`: 정의 403행, 호출 376·392·415행. 415행(`disconnect_snippets`)을 지워도 376·392행이 남아 경고 없음. 4.1절에 적음 |
| `THIRD_PARTY_LICENSES.md`, 기능표 행·20-gates 위치 충돌, 링크 대상, 정적 확인 | 리뷰가 확인만 함. 변경 없음 |

### 15.3 검증

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 처음 exit 1(새 검사의 `.position(` 줄바꿈), rustfmt 모양으로 고친 뒤 exit 0 |
| 앱 lib `-- --test-threads=2 terminal_surface::tests::넓은_문자_오른쪽_spacer`(제품 순서를 `[false, true]`로 바꾼 상태) | 1 failed(`spacer_background < glyph`), 기대한 실패 |
| 앱 lib `--no-fail-fast -- --test-threads=2 terminal_surface:: system_usage::tests:: code_actions_tests:: inlay_hints_tests::`(되돌린 뒤) | 74 passed, 1279 filtered out(`terminal_surface` 51 = 기존 50 + 새 1, `system_usage` 5, `application::code_actions_tests` 10, `application::inlay_hints_tests` 2, 이름에 걸린 `lsp::editor_code_actions_tests` 4·`lsp::editor_inlay_hints_tests` 2) |
| `cargo clippy --quiet …/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline … -- -D warnings` | exit 0(경고는 `native/vendor`의 기존 경고뿐) |
| `cargo check --quiet …/taide-native-app/Cargo.toml --all-targets --locked --offline …` | exit 0(같음) |
| 앱 lib 전체(lane 예외 1, 휴지통 `--skip` 3개) | `test result: ok. 1353 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 98.18s`. 11절의 1352 + 새 검사 1 = 1353으로 일치. 흔들린 검사 없음 |

실행하지 않은 것: UI crate는 이번 수정에서 바꾸지 않아 다시 돌리지 않았습니다(10·11절 결과 재사용). 앱 통합 `tests/terminal-dispatch.rs`·`terminal-host.rs`도 바꾸지 않아 10절 결과를 재사용합니다. 사용자 문구를 더하지 않았고 `string_audit`는 앱 lib 전체에 포함됩니다. 앱 lib 이름 필터 `terminal`의 개수는 10절의 77에서 새 검사 1개만큼 늘어 78이 됩니다(따로 실행하지 않고 위 `terminal_surface::` 51로 확인).
