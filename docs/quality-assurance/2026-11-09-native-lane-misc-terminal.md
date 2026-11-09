# native lane misc — terminal 묶음(terminal-agent-19, 55, 64)

> 작성일: 2026-11-09 · lane misc(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc`, 브랜치 `lane/misc`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc`)
> 근거: `docs/handoff/native-completion/13-remaining-terminal-agent.md` 3.1·3.2·3.4절, `06-decisions.md`, `30-pending-permissions.md` P02·P07·P23.
> 시작 시 `git status`: 앞 묶음(preview, aux-window)의 미커밋 변경 29파일과 QA `2026-11-09-native-lane-misc-preview.md`·`2026-11-09-native-lane-misc-aux-window.md`, 새 파일 `vendor/eframe/src/native/immediate.rs`가 있었고 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| terminal-agent-19 | partial | partial | 1단계(메인 창)와 2단계(보조 창) 구현·자동 검사 완료. 터미널 키보드 포커스 동안 그 창에 winit `OptionAsAlt::Both`, 그 밖에서는 `None`. 남은 것: dead key 실기(P23). complete 조건은 이 행만의 예외로 실기 포함(13 문서 3.1 (f)) |
| terminal-agent-55 | unwired | complete | settings-17과 같은 구현. 코드 변경 없음, 근거 검사 재실행 통과 |
| terminal-agent-64 | missing | complete | settings-21·22·82와 같은 구현. settings-22가 이미 complete(2026-11-04)라 13 문서 3.4 (d) "순서 판단"대로 검사 추가 없이 근거 재실행 후 행만 갱신 |

## 2. 원본 동작 근거

- 19: `src/features/terminal/terminal-view.tsx` 271 `macOptionIsMeta: true`(상수). xterm `Keyboard.ts` 325(`ev.altKey`, 좌우 구분 없음), 340-351(dead key도 `ESC + 글자`), `CoreBrowserTerminal.ts` 1030(`isMac && macOptionIsMeta && altKey`면 조합 무시). xterm 밖(Monaco·팔레트·검색창)에서는 Option 조합 문자를 그대로 입력합니다. 보조 창도 같은 `TerminalView`를 마운트합니다(13 문서 3.1 (b)).
- 55: `settings-interface-section.tsx` 67-76, `agent-hooks-project-list.tsx`, `agent-hooks-project-row.tsx`, `agent.query.ts` 37-54(13 문서 3.2 (b)).
- 64: `settings-notification-section.tsx` 46·48-63·115-125, `notification.ipc.ts` 14-15(시험 알림은 첫 전달 안내 없음)(13 문서 3.4 (b)).

## 3. 구현 (19)

- `native/taide-native-app/src/domains/terminal_agent.rs`
    - `State` 끝에 `option_as_alt: HashMap<egui::ViewportId, OptionAsAltState>`, 새 타입 `OptionAsAltState { is_wanted: bool, applied: Option<bool> }`.
    - `apply_terminal_option_as_alt(context, window: Option<&winit::window::Window>)`: `terminal_views.has_keyboard_focus(context)`(그 viewport의 그 프레임에 그린 터미널이 egui 키보드 포커스)를 그 viewport 항목의 `is_wanted`에 기록합니다. 창이 있고 값이 마지막 적용값과 다를 때만 macOS에서 `WindowExtMacOS::set_option_as_alt(Both | None)`를 부르고 `applied`를 갱신합니다. 창이 없으면(headless) 적용하지 않습니다. 비 macOS는 기록만 합니다.
    - `Both`인 이유는 xterm이 `ev.altKey`로 좌우를 구분하지 않기 때문이고, 포커스일 때만 켜는 이유는 `OptionAsAlt`가 NSView 전체에 걸려 항상 켜면 편집기·팔레트의 Option+E → `é` 입력이 사라지기 때문입니다(원본도 xterm 밖에서는 조합).
- `native/taide-native-app/src/application.rs`
    - 생성자 리터럴의 terminal_agent 블록 끝 `option_as_alt: HashMap::new()`.
    - `frame_ui`에서 `show_auxiliary_windows` 바로 다음 줄 `self.apply_terminal_option_as_alt(&context, frame.winit_window().map(Arc::as_ref))`. 이 시점의 `context.viewport_id()`와 memory 포커스는 ROOT입니다(egui `end_pass`가 immediate viewport 뒤 `memory.set_viewport_id`로 복원, `vendor/egui-input/src/context.rs` 3083-3084). seams 공용 파일 규칙(1.4 (d))의 "자기 기존 호출 줄 바로 뒤" 대신 이 위치를 쓴 이유: 창 pass가 모두 끝난 뒤에만 `has_keyboard_focus`가 의미가 있고 `frame`이 필요한데 `finish_window_frames`는 `frame`을 받지 않습니다. 위치는 13 문서 3.1 (d) 3번이 지정했습니다.
- `native/taide-native-app/src/domains/shell.rs`
    - `show_auxiliary_windows`의 viewport 콜백에서 `show_auxiliary_toasts` 다음: `eframe::immediate_viewport_window()`(앞 묶음 aux-window가 만든 vendored eframe 함수, wgpu 보조 창 pass 동안만 `Some`)로 그 창을 얻어 같은 메서드를 부릅니다. 콜백 안이라 `ui.ctx().viewport_id()`가 그 보조 창입니다.
    - `close_auxiliary_window`에서 `toasts.retain` 다음 `option_as_alt.remove(&window.viewport)`(창이 닫히면 NSView도 사라지므로 적용 기록을 남기지 않음).
- `input_event`·`meta_character`는 바꾸지 않았습니다. OptionAsAlt가 켜진 키 사건은 winit `replace_event`가 `charactersIgnoringModifiers`로 바꾼 `KeyboardInput{ text: "e" }` → egui `[Key{E, alt}, Text("e")]`이고, 기존 meta 분기가 `ESC e`를 보내고 `Text`를 버립니다.
- 검사 helper: `terminal_surface.rs` `mod tests`에 `option_key(key, shift)`를 두고 기존 `option_as_meta…` 검사의 같은 지역 클로저를 이것으로 바꿨습니다(새 검사와 2회 사용, common.md 3.3).

## 4. 실제 앱 경로

- 19 메인: `main.rs` 69-75 `eframe::create_native`(wgpu) → `NativeApplication::new` → `eframe::App::ui`(`application.rs` 1378) → `frame_ui` → `apply_terminal_option_as_alt`. 실제 창에서는 `EpiIntegration`이 `Frame.window = Some(root)`를 채웁니다(`vendor/eframe/src/native/epi_integration.rs` 202).
- 19 보조 창: `frame_ui` → `show_auxiliary_windows` → `show_viewport_immediate` 콜백 → `apply_terminal_option_as_alt(ui.ctx(), immediate_viewport_window())`. 실제 창에서는 wgpu 통합이 immediate viewport pass를 `immediate::with_window`로 감쌉니다(`wgpu_integration.rs` 1210).
- 검사의 kittest `Frame`과 검사용 immediate renderer는 창이 없어 `applied == None`입니다. 실제 `set_option_as_alt` 호출과 AppKit 결과는 실기입니다.
- 55·64: 코드 변경 없음. 경로는 settings-17·21·22의 기존 근거(설정 Interface·Notifications 섹션 → `execute_sections` → `agent_hook_actions`·`settings_ports`·`notification_notify`)입니다.

## 5. 자동 검사

새 검사(19):

- [A] `application::terminal_agent_tests::실제_app_메인창_터미널_키보드_포커스만_option_as_alt를_원하고_팔레트와_편집기_포커스에서는_원하지_않는다`: 터미널 탭(+파일 탭) 프로젝트, 셸 `/bin/cat`. 세션이 생기고 자동 포커스가 서면 ROOT `is_wanted == true`, `applied == None` → 팔레트 열기 2프레임 뒤 `is_wanted == false` → Escape로 닫고 터미널 클릭 → `true` → 파일 탭 활성 → `false`, 편집기 클릭으로 `application.focused`가 파일 탭이 된 뒤에도 `false` → 터미널 탭 복귀·클릭 → `true`, `applied == None`.
- [A] `application::terminal_agent_tests::실제_app_보조창_터미널_키보드_포커스는_그_창_option_as_alt만_원하고_창을_닫으면_기록을_지운다`: 메인은 파일 탭, 보조 창 slot 1에 터미널 탭. `route_viewports`·`unfocused_main_step`으로 보조 창 세션이 생긴 뒤 그 viewport에 클릭 → 보조 viewport `is_wanted == true`, `applied == None`, ROOT `is_wanted == false` → `close_auxiliary_window` 직후와 다음 프레임에 보조 viewport 항목 없음.
- [U] `terminal_surface::tests::option_as_alt_사건_모양은_dead_key_자리에서도_esc_접두를_보내고_기본_글자를_버린다`: OptionAsAlt 아래 사건 모양 `[Key{E,alt}, Text("e"), Key{U,alt+shift}, Text("U"), I, N, Backtick]` → `ESC e ESC U ESC i ESC n ESC \``, `meta_text_pending == false`, preedit 비어 있음(회귀 고정용, 지금 코드로 통과가 정상).
- 실패 확인: 구현 전 같은 필터 실행이 `OptionAsAltState`·`option_as_alt` 필드 없음(E0425·E0609)으로 컴파일 실패.

기존 근거 재실행(55·64): 아래 6절.

## 6. 검증 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/misc/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/misc -- option_as --test-threads=2` (구현 전) | 컴파일 실패 2건(E0425 `OptionAsAltState`, E0609 `option_as_alt`) |
| 같은 명령(구현 뒤) | 4 통과(새 [A] 2, 새 [U] 1, 기존 [U] `option_as_meta…` 1) |
| `… --lib … -- application::terminal_agent_tests application::auxiliary_window_tests terminal_surface::tests:: --test-threads=2` | 63 중 62 통과, 1 실패 `실제_app_ide_close_tab은_dirty_확인없이_닫고_터미널_세션과_대기_diff를_화면에서_정리한다`(1256행, `before` 탭 목록의 `dirty` false/true 차이) |
| `… --lib … -- application::terminal_agent_tests::실제_app_ide_close_tab은 --test-threads=2` (단독 재실행) | 1 통과 → 부하 중 흔들림. `before`를 dirty 반영 전에 찍는 기존 검사 시점 문제이며 이번 변경과 무관(이 검사는 창 핸들·`option_as_alt`를 읽지 않음) |
| `cargo test --quiet … --test terminal-host … -- option_as_meta` | 1 통과(통합 `option_as_meta는_실제_views에서_esc_접두를_보내고_조합문자를_억제한다`, fixture `META_INPUT` 변경 없음) |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 1회차 새 검사 2곳 형식 차이 → 수정 → 통과 |
| `cargo check --quiet … --all-targets …` | 통과. 경고는 기존 것만(vendor `wry-preview`, `editor-code-actions.rs` 454 `is_applying`, `zen.rs` 543 `mut`, `application-inlay-hints-tests.rs` 235 `fixture_with_emmet_peek`, 모두 이번에 바꾸지 않은 파일) |
| `… --lib … -- option_as application::auxiliary_window_tests --test-threads=2` (형식 수정 뒤) | 19 중 18 통과, 1 실패 `auxiliary_window_tests::실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다`(2175행 `Failure::Decode` 기대) |
| `… --lib … -- application::auxiliary_window_tests::실제_app_보조_창_html_미리보기는 --test-threads=2` (단독 재실행) | 1 통과 → 부하 중 흔들림. 같은 검사는 바로 앞 63건 실행에서도 통과했습니다. 앞 묶음(aux-window) 검사이며 이번 변경은 그 경로(`show_auxiliary_preview_web_views`)를 바꾸지 않았습니다(정정: 같은 lane 이번 diff의 검사라 8절에서 원인 수정) |
| `… --lib … -- application::domains::settings:: settings_ports::tests:: --test-threads=2` | 30 통과(55 [A] `실제_hooks는_토글_뒤_임시_프로젝트와_가짜_home에_설치_해제하고_원본_오류를_알린다`, 64 [A] `실제_알림_버튼은_가짜_설정열기와_시험알림_억제_사유를_원본_문구로_알린다`·`실제_시험_알림은_창_포커스가_없으면_가짜_플랫폼에_한번_보내고_첫전달_안내없이_성공을_알리며_플랫폼_오류를_알린다`, [C] `settings_ports::tests::알림_설정_열기는_macos에서만_원본_url을_열고_그밖은_지역화_오류로_거절한다` 포함) |
| `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection --lib … -- hooks_ 알림_` | 7 통과(hooks view 5·data 1, `알림_버튼은…` 1) |
| 같은 UI 명령 `-- 시험_알림은` | 1 통과(`settings_sections_data::tests::시험_알림은_포커스를_싣고_사유별_스위치_라벨과_전달_문구로_알린다`) |

- UI crate·taide-model·vendored eframe은 이번 묶음에서 바꾸지 않아 remote-web Wasm 검사는 실행하지 않았습니다.
- 앱 전체 lib 검사와 병합 게이트는 메인이 병합 때 실행합니다.

### 6.1 이어받은 작업자의 재검증 (2026-11-09)

위 표까지 쓴 뒤 기능표·영역 문서가 갱신되지 않은 상태로 작업이 끊겨, 이어받은 작업자가 코드 변경 없이 같은 작업 트리에서 아래를 다시 실행하고 기능표 3행과 13 문서 3.1·3.2·3.4 (a)절을 갱신했습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet … --lib … -- option_as --test-threads=2` | 4 통과 |
| `cargo test --quiet … --lib … -- application::terminal_agent_tests application::auxiliary_window_tests terminal_surface::tests:: --test-threads=2` | 63 통과(이번에는 흔들림 없음) |
| `cargo test --quiet … --lib … -- application::domains::settings:: settings_ports::tests:: --test-threads=2` | 30 통과. `--list`로 55 [A] `settings_interface_tests::실제_hooks는…`, 64 [A] `실제_알림_버튼은…`·`실제_시험_알림은…`, [C] `settings_ports::tests::알림_설정_열기는…` 포함 확인 |
| `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection --lib … -- hooks_ 알림_ 시험_알림은 --test-threads=2` | 8 통과 |
| `cargo test --quiet … --test terminal-host … -- option_as_meta --test-threads=2` | 1 통과 |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo check --quiet … --all-targets …` | 통과, 경고는 위와 같은 기존 것만 |

## 7. 남은 범위

- 19 실기(P23, 배치 31): 포커스된 터미널 `cat -v`로 Option+B → `^[b`, US 배열 Option+E/U/I/N/\` → `^[e` 등, Option+Shift+E → `^[E`, 편집기·팔레트에서 Option+E는 `é` 조합 유지, 한글 입력 소스에서 Option+키, 오른쪽 Option, 포커스 전환 직후 첫 키, 보조 창 터미널. 13 문서 3.1 (c) 미검증 위험(AppKit이 `keyCode`+`modifierFlags`로 dead key 조합을 시작하면 OptionAsAlt를 켜도 `Ime::Preedit`이 계속 옴)은 실기로만 확인됩니다. 실기에서 dead key가 여전히 조합되면 13 문서 3.1 (g)의 A안(winit vendor, P22)/B안을 메인이 묻습니다.
- 55: 실제 사용자 홈·실제 프로젝트 `.claude/settings.local.json` 쓰기(P07)는 complete 조건이 아닙니다(settings-17 비고와 같은 정의).
- 64: 실제 OS 알림 표시(P01)와 시스템 설정 앱 열기(P02)는 complete 조건이 아닙니다(settings-21 비고 선례).
- 관찰한 흔들림 2건(6절)은 이번 변경과 무관하며 단독 재실행에서 통과했습니다. 원인 후보: `ide_close_tab` 검사는 dirty 반영 전 `before` 스냅샷, 보조 창 HTML 검사는 accept 뒤 한 프레임 안에 실패 처리가 끝난다고 가정. 수정은 각 소유 영역(terminal-agent IDE, shell-5 aux-window) 범위입니다. (정정: 8절)

## 8. 정정(리뷰 반영, 2026-11-09)

- 6절 표의 보조 창 HTML 실패 행과 7절 마지막 항목의 "이번 변경과 무관" 서술은 보조 창 HTML 검사에 대해서는 틀렸습니다. 그 검사(`실제_app_보조_창_html_미리보기는…`)는 같은 lane의 aux-window 묶음이 이번 diff에서 추가한 검사라 "범위 밖으로 기록만"(04 문서 1.3)을 적용할 수 없습니다. 원인(launch 직전에 쓴 `page.html`의 늦은 감시 사건이 주입 source를 지움)과 재현·수정·부하 검증은 `2026-11-09-native-lane-misc-aux-window.md` 7절에 있습니다. 수정 뒤 이 묶음의 원래 실패 필터 `-- option_as application::auxiliary_window_tests --test-threads=2`는 19 통과입니다.
- `ide_close_tab` 검사는 이번 diff에 없는 기존 검사라 "무관" 서술이 맞습니다(terminal-agent IDE 영역, 수정하지 않음).
- 기능표 terminal-agent-19 비고의 "근본 수정했습니다"를 "수정을 적용했고 효과는 실기 대기입니다"로 낮췄습니다. dead key가 실제로 ESC 접두로 나가는지는 AppKit이 `OptionAsAlt` 아래에서도 `keyCode`로 조합을 시작하는지에 달려 실기(P23) 전에는 확정할 수 없습니다(13 문서 3.1 (c)). 판정 partial은 그대로입니다.
