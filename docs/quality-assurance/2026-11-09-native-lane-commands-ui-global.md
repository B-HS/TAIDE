# commands-ui lane 묶음 7(전역·재적재·감사) — global

> 날짜: 2026-11-09 · lane `lane/commands-ui` worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-ui`
> 대상 ID: commands-ui-1 `window.reload`, 86 Body 13px, 87 scrim 단언, 96 비국제화 문자열, 98 lucide 아이콘, settings-67 편집한 키의 실제 동작, settings-78 오류 표시 경로
> 기준: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.6절, `15-remaining-settings.md` settings-67·78, 결정 `06-decisions.md` 6.7(1 A, 7 A)·6.6(3 A). 82(편집기·루트 경계)와 43은 범위 밖.

## 1. 결과 요약

| ID | 판정 | 근거 요약 |
| --- | --- | --- |
| commands-ui-86 | complete | `presentation::apply_text_styles`(Body = 비례 13px)를 시작에서 적용, UI·App 검사 |
| commands-ui-87 | complete | scrim 단언 추가, 나머지 항목은 기존 근거(영역 문서 87 표) |
| commands-ui-1 | partial | 실행한 창 다시 적재 구현·App 검사. 남은 것: sidebar·탭 안 git/settings 대화상자 닫기, 보조 창 격리·배너 복구 App 검사 |
| commands-ui-96 | partial | 문자열 감사 검사 통과, commands 영역 status 0곳. 남은 것: 다른 영역 status 100곳(settings-78 메인 통합) |
| commands-ui-98 | partial | 대조표 생성(151종 중 128종 보유), 탐색 아이콘 raster 검사. 남은 것: native SVG 없는 23종 |
| settings-67 | partial | 재측정·분류. 남은 것: monaco 22개(editor 영역) |
| settings-78 | partial | commands 5곳 처리, 재측정 100곳. 남은 것: 메인 통합 |

## 2. 원본 동작 근거

- `window.reload`: `src/shared/lib/command-catalog.ts` 20(`window.location.reload()`, 활성 조건 없음, 키 없음). 사라지는 것(React 상태)·남는 것(Rust 상태)은 영역 문서 3.6절 1 (b).
- Body 13px: `src/shared/styles/global.css` 316 `font-size: 13px`, 318 `user-select: none`.
- modal-scrim: `global.css` 356~358 `color-mix(in srgb, var(--taide-app-shadow) 50%, transparent)` = 그림자 RGB 유지, alpha 절반.
- code lens 실행 실패: Monaco `codelensController.js` 234 `executeCommand(..).catch(err => notificationService.error(err))`, standalone `StandaloneNotificationService.notify`(`standaloneServices.js` 206~219)는 `console.error`만 함. TAIDE는 `INotificationService`를 바꾸지 않음(`rg INotificationService src` 결과 없음) → toast 없음.
- `Read More`: Monaco `suggestWidgetRenderer.js` 88 `localize(1545, "Read More")`, 원본은 Monaco NLS를 설정하지 않아 영어(`rg nls.messages src` 결과 없음).
- lucide: `node_modules/lucide-react/dist/esm/lucide-react.mjs` export 별칭표(v1.28.0, `Loader2` → `loader-circle`, `FileJson` → `file-braces`, `History` → `rotate-ccw-clock`).

## 3. 구현

### 3.1 commands-ui-1 `window.reload`(결정 1 A)

- `UI/command-registry.rs`: `Run::ReloadWindow`(native-host), `execution("window.reload")`. `UI/intents/commands.rs` `Intent::ReloadWindow`. `APP/shell_keymap.rs` `Run::ReloadWindow` → `ShellIntent::Commands(Intent::ReloadWindow)`.
- `APP/domains/commands.rs` `reload_window(context)`(실행한 창 = `context.viewport_id()`):
    1. overlay 창이면 팔레트 `dismiss`, 키바인딩 편집기 `dismiss`(새 공개 메서드, `UI/keybinding-editor.rs`), dirty 닫기 대화상자 취소(`pending_tab_close = None`, Cancel과 같음), 삭제 확인 취소(`close_explorer_search_discarded_delete`), 시스템 사용량 상세 닫기, 경로로 열기 대화상자 `close`(7절 수정에서 목록 누락 정정), 프로젝트 표시·그룹·그룹 삭제 대화상자 `close`.
    2. `egui::Popup::close_all`, `tooltips::Provider::reset_viewport`(새, 그 창 tooltip·layer·지연 상태 초기화), `error_boundary::reset_viewport`(새, 창별 epoch), 그 창 toaster `Toasts::clear`(새, 위치·motion·아이콘 유지).
    3. 재조회: `presentation_refresh.retry()`(배너 재시도와 같은 호출), Settings `invalidate_catalog`·`refresh_resources`, 메인 창이면 Welcome `invalidate`(새, `APP/welcome.rs`), 그 창 프로젝트(메인 = 모든 layout, 보조 = 그 창 프로젝트)마다 팔레트 파일 색인 `invalidate`, `git_state.cache.invalidate(.., Invalidation::repository())`(제목 branch·status), `tree_changes.record(FsRescanRequired)`(탐색기 트리와 미리보기를 감시자 rescan 경로로 재조회).
    4. 문서·undo·view 상태, 터미널, LSP, 레이아웃, 창 위치는 손대지 않음.
- 영역 문서와 다르게 한 점: 장애 경계는 상태 id에 epoch를 넣지 않고 `State.epoch`가 창 epoch와 다르면 새 mount(id 고정으로 옛 상태가 memory에 남지 않음). `ToastLayers::clear` 대신 기존 `main()`·`auxiliary(viewport)`를 써 `toast-layers.rs`를 고치지 않음.

### 3.2 commands-ui-86 Body 13px(결정 7 A)

- `UI/presentation.rs` `BODY_FONT_SIZE = 13.0`, `apply_text_styles`(모든 테마 style의 Body만). `APP/application.rs` 시작 `apply_visuals` 옆 1곳에서 호출, `APP/presentation.rs` 재노출.
- 사실 정정: vendored egui 0.36.2 기본 Body가 이미 13.0 비례(`vendor/egui-input/src/style.rs` 1414~1424)라 화면·rect 단언 변화가 없습니다. 함수는 egui 기본값이 아니라 원본 값으로 고정하는 역할입니다(egui 최종 채택 미결 9-9). style 전체를 바꾸는 곳이 `apply_visuals`(visuals만)뿐이라 테마 전환 지점(`domains/settings.rs`)에는 부르지 않았습니다.

### 3.3 commands-ui-87

- 코드 변경 없음. `UI/modal-tests.rs`에 scrim 단언 추가.

### 3.4 commands-ui-96 / settings-78(결정 3 A)

| 위치(`APP/domains/commands.rs`) | 상황 | TS 대응 | 처리 |
| --- | --- | --- | --- |
| `show_commands_overlays` | 키바인딩 편집기 `show` 실패(registry 적재 등) | 없음(native 내부) | `unreported_failure`로 같은 문구 한 번만 `log::warn!` |
| `show_palette` | 팔레트 `show` 실패 | 없음(native 내부) | 같은 방식 |
| `show_palette` code lens | LSP 없음·제출 실패 | Monaco `console.error` | `log::warn!` |
| `show_palette` 들여쓰기 | 편집 적용 실패 | 없음 | `log::warn!`(오류 종류만) |
| `show_palette` smart select | selection range 요청 실패 | 없음 | `log::warn!`(오류 종류만) |

- `domains::settings::unreported_failure`를 `pub(crate)`로 열고(2회 사용), `domains::commands::State.reported_failures` 추가(`APP/application.rs` commands 블록 끝 1줄).
- 문자열 감사 `APP/string-audit-tests.rs`(`APP/domains/commands.rs` 끝에 선언): UI·APP `src`의 비검사 `.rs`에서 열 0 `#[cfg(test)]`/`#[cfg(all(test` + `mod … {` 블록과 `//` 줄을 뺀 뒤 `.label(`·`.button(`·`.heading(`·`.small_button(`·`.selectable_label(`·`.on_hover_text(`·`.hint_text(`·`RichText::new(`·`Label::new(`·`Button::new(` 바로 뒤 영문 리터럴이 허용 목록(`TAIDE`, `Loading...`, `Read More`)뿐인지, 허용 목록이 모두 실제로 쓰이는지 단언. 정규식 crate 없이 문자열 검색.

### 3.5 commands-ui-98

- 대조표 `docs/quality-assurance/2026-11-09-native-lucide-icon-inventory.md`, 생성 `bun /Users/hyunseokbyun/development/TAIDE-lanes/commands-ui/docs/utils/2026-11-09-lucide-icon-inventory.mjs`(출력 `files=91 names=159 kebabs=151 present=128`).
- ChevronDown SVG는 더하지 않음: Picker·셸 그룹 머리가 이미 lucide 좌표(`m6 9 6 6 6-6` = 0.25/0.375, 0.5/0.625, 0.75/0.375)로 그려 쓰이지 않는 `Icon` 변형이 됨.
- `APP/navigation-icons-tests.rs`(새): `navigation_icons::Icon` 39종 모두 `prepare`가 투명·불투명 픽셀이 섞인 raster를 만듦(새 변형을 빠뜨리면 컴파일 실패하는 exhaustive match 포함). UI `Icon`은 기존 `icons::tests::keybinding_icons는_…`가 전체를 이미 단언.

### 3.6 settings-67 분류(재측정)

| 분류 | id | 기능표 행 |
| --- | --- | --- |
| (가) 다른 경로로 실행 | `terminal-jump-to-previous-command`, `terminal-jump-to-next-command` | terminal-agent-28 complete |
| (나) 결정으로 비활성 | `terminal.copyImeDebug`, `app.showPerfSnapshot` | commands-ui-20 complete, commands-ui-21 not-applicable |
| (다) 문맥상 거절 | `tab.moveToMainWindow` | 보조 창 전용(`Enablement::AuxiliaryWindow`) |
| (라) 소유 행 남음 | monaco 22개: `clipboardCopyWithSyntaxHighlightingAction`, `decrease/increaseHoverVerbosityLevel`, `hideHover`, `fontZoomIn/Out/Reset`, `gotoLine`, `goToLocation`, `inlineSuggest.toggleAlwaysShowToolbar`, `inPlaceReplace.up/down`, `openLink`, `pasteAs`, `pasteAsText`, `quickOutline`, `showOrFocusStandaloneColorPicker`, `toggleTabFocusMode`, `unicodeHighlight.*` 4 | commands-ui-43 partial, editor-88~91 missing |

출력 그대로: `settings-67 platform=mac routed=196 unrouted=22`, `settings-67 platform=other routed=193 unrouted=22`(목록은 위 monaco 22개), `settings-67 accepted=191 rejected=27`.

### 3.7 범위 밖 최소 수정

- `APP/welcome.rs` `invalidate`(shell 영역 파일, 3줄), `APP/navigation-icons.rs` 끝 검사 모듈 선언(3줄), `APP/domains/settings.rs` `unreported_failure` 가시성, `APP/application.rs` commands 블록 1줄·시작 1줄.
- 검사 목록 갱신: `APP/command-dispatch.rs`·`APP/shell_keymap.rs`·`UI/command-palette-tests.rs`에서 "실행 경로 없는 명령" 예시를 `window.reload`에서 `app.showPerfSnapshot`·`terminal.copyImeDebug`로 바꿈(단언 의도 유지).

## 4. 원본과 다르게 둔 점

- 결정 1 A: 원본은 Monaco model을 다시 만들어 undo가 사라지지만 native는 문서·undo·view를 유지합니다.
- 데이터 재조회는 다른 창과 공유하는 캐시(Settings 카탈로그·자원)도 무효화합니다. 같은 데이터를 다시 읽을 뿐이라 다른 창 화면은 바뀌지 않습니다.
- sidebar·탭 안에 그려지는 git·settings 대화상자는 이번에 닫지 않았습니다(남은 범위).

## 5. 검증(실제 실행, 2026-11-09)

| 명령(요약) | 결과 |
| --- | --- |
| UI `cargo check --all-targets --features native-host,inspection` | 통과(기존 `tests/workbench.rs` 1880 `unused_mut` 경고만) |
| UI `--lib -- error_boundary command_registry toast::tests tooltips presentation::tests modal command_palette` | 108 중 1 실패(`enter는_선택_항목을_…`이 `window.reload`를 실행 불가 예시로 씀) → 예시를 `terminal.copyImeDebug`로 바꾼 뒤 그 검사 1 통과 |
| UI `--lib` 전체(`--test-threads=2`) | 258 통과 |
| UI `--test workbench` | 46 통과 |
| 앱 `cargo check --all-targets` | 통과(기존 vendor·`zen`·`editor-code-actions`·`inlay-hints-tests` 경고만) |
| 앱 `--lib -- domains::commands::tests::실제_app_window_reload domains::commands::tests::실제_app_첫_프레임 command_dispatch::tests shell_keymap::tests::명령행_override tooltips` | 59 통과 |
| 앱 `--lib -- string_audit_tests navigation_icons` | 3 통과 |
| 앱 `--lib -- 모든…` 재측정: UI `모든_catalog_행의_override는 --nocapture`, 앱 `override로_라우팅되는 --nocapture` | 각 1 통과(출력 3.6절) |
| 앱 fmt 뒤 `--lib -- error_boundary_tests domains::commands::tests command_palette keybinding settings_consumers_tests toast shell_keymap command_dispatch string_audit navigation_icons tooltips presentation selection_ranges code_lenses welcome` | 179 통과 |
| `cargo fmt -- --check` 앱 | 통과(앱은 `cargo fmt`로 이번 파일 3개만 정리) |
| `cargo fmt -- --check -l` UI | `src/diff-view.rs`, `tests/diff-view.rs`만 남음(이 lane 변경 아님, 앞 묶음 기록과 같음) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(remote-web 기존 dead code 경고만) |
| `git diff --stat -- "*Cargo.toml" "*Cargo.lock" native/taide-remote-web` | 변경 없음 |

새 검사:

- UI `error_boundary::tests::reset_viewport는_그_창의_fallback만_지우고_다른_창은_유지한다`
- UI `toast::tests::clear는_항목과_동작을_비우고_위치와_motion_설정을_유지한다`
- UI `tooltips::tests::reset_viewport는_열린_tooltip을_닫고_다음_tooltip은_skip없이_지연부터_다시_연다`(앱 tooltip 호환 컴파일에서도 실행)
- UI `presentation::tests::apply_text_styles는_모든_테마_style의_body를_원본_본문_13px_비례_글꼴로_둔다`
- UI `modal::tests::scrim은_원본_modal_scrim처럼_그림자색을_투명과_50퍼센트로_섞는다`
- 앱 `domains::commands::tests::실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고_문서는_유지하며_데이터를_다시_읽는다`(구현 전에는 팔레트 행이 비활성이라 `run_palette` 단언에서 실패하는 구조, 구현 전 실행은 하지 않음)
- 앱 `string_audit_tests::화면_위젯_문구는_…`, `string_audit_tests::문자열_감사는_검사_모듈과_주석을_빼고_…`
- 앱 `navigation_icons::tests::모든_탐색_아이콘은_등록된_lucide_svg로_비지_않은_raster를_만든다`
- 기존 `실제_app_첫_프레임은_…`에 Body 13 단언(첫 프레임 전, 테마 미리보기 뒤 Dark·Light)

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → 팔레트 `RunCommand("window.reload")` → `palette_commands` → `command_dispatch::intent_with_editor` → `shell_keymap::intent` → `apply_commands_intent` → `reload_window`(위 App 검사). Body 크기는 `NativeApplication::new`의 `apply_text_styles`(App `실제_app_첫_프레임은_…`).

## 6. 남은 범위

- 1: sidebar·탭 안 git 대화상자(태그·hunk discard·충돌)와 settings 대화상자(Alert·VSIX·sync 충돌)·테마 편집 초안을 각 영역 닫기 메서드로 닫기, 보조 창 경로 App 검사(`reload_window`의 `WindowScope::Auxiliary` 분기: 그 창 프로젝트만 팔레트 파일·git cache·탐색기 재조회, 그 창 toaster만 비움, 메인 창 fallback·toast·Welcome 유지, 보조 창이 overlay 창이 아니면 대화상자 닫기 생략), 테마 파일 복구 뒤 reload로 배너가 사라지는 App 검사.

## 7. 수정(commands-ui lane 리뷰 반영, 2026-11-09)

1. commands-ui-1 리뷰 반박(코드)과 서술 정정(문서). 지적: overlay 닫기 목록에 `shell_state.open_path_dialog`(overlay 판정 `has_overlay`에 포함)가 빠져 reload 뒤에도 경로로 열기 대화상자가 남고, 남은 것에 이 항목과 보조 창 reload 검사가 없음. 실제 코드: `APP/domains/commands.rs` `reload_window` 313행이 overlay 창일 때 `self.shell_state.open_path_dialog.close()`를 부르고, App 검사 `실제_app_window_reload는_…`의 끝(`application-commands-tests.rs` 750~757행)이 경로로 열기 대화상자를 연 뒤 `window.reload`를 보내 `!open_path_dialog.is_open()`을 단언합니다. 이번에 재실행해 통과했습니다. 따라서 동작 결함은 없고, 3.1절 목록·기능표 행·16 문서 목록에서 이 대화상자가 빠진 서술 누락이었습니다. 3.1절 1에 더했고 기능표 행에도 넣었습니다.
2. 보조 창 경로: `self.shell.scope`가 `WindowScope::Auxiliary`인 분기는 App 검사가 없습니다. 6절 1의 남은 것을 그 분기의 관찰 항목까지 적도록 바꿨고 기능표 행 비고도 같게 했습니다. 판정 partial 유지.
3. Welcome 재조회 경합(비차단 지적, 실제 결함). `APP/welcome.rs` `invalidate`는 `loaded_for`만 비워, reload 전에 시작한 최근 목록 조회가 reload 뒤 도착하면 그 응답이 같은 snapshot generation을 loaded로 확정해 reload 뒤 재조회가 한 번 빠졌습니다(원본은 reload로 query를 다시 mount). 재현 검사 `welcome::tests::welcome_invalidate는_진행중_조회_결과를_버리고_같은_snapshot에서도_다시_조회한다`(진행 중 조회를 둔 채 `invalidate` → 옛 응답 도착 → `tick`: 옛 응답을 받지 않고 같은 snapshot에서 새 조회 시작)를 먼저 써서 수정 전 실패(옛 응답이 `recent`에 들어감)를 확인했고, `invalidate`가 `pending`도 버리게 고친 뒤 통과했습니다.

| 명령(요지, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`) | 결과 |
| --- | --- |
| 앱 `cargo test --quiet --lib -- 실제_app_팔레트_git_revert_head 실제_app_window_reload 실제_app_첫_프레임은 --test-threads=2` | 3 passed |
| 앱 `cargo test --quiet --lib -- welcome::tests --test-threads=2`(수정 전) | 2 passed, 1 failed(새 재현 검사, "the result requested before reload is dropped") |
| 앱 `cargo test --quiet --lib -- welcome::tests 실제_app_window_reload --test-threads=2`(수정 뒤) | 4 passed |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor `wry-preview`·`editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| 앱 `cargo fmt -- --check` | 통과(새 검사의 assert 줄바꿈만 맞춤) |
- 96: 다른 영역 status 100곳(settings-78 메인 통합), 호스트 큐 가득 참 상태의 팔레트 Files App 검사.
- 98: native SVG 없는 23종(기능표 98 비고). 터미널 메뉴 4종은 terminal-agent 결정 5 A로 이 행 몫이며 72·74 메뉴 모듈과 함께 하는 것이 맞습니다.
- settings-67: monaco 22개(editor 영역).
- settings-78: 100곳 분류·처리, `status` 필드·라벨 제거(메인 통합).
