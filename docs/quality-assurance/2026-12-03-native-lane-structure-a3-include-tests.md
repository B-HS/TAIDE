# 2026-12-03 native lane structure-a3 — include-tests (31-A3)

## 1. 대상과 근거

- ID: `31-A3` (`include!` 테스트 복제 제거). 기능 변화가 없는 구조 정리라 기능표 행과 대응표는 바꾸지 않았습니다.
- 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-A3 절(사실 표, 절차 1~6, 완료 기준)과 lane 지시의 메인 채택 결정 1~4. 원본 TS 동작은 바뀌지 않으므로 원본 대조 대상이 없습니다.
- 작업 시작 시 worktree(`lane/structure-a3`)는 미커밋 변경이 없었습니다.

## 2. 시작 시점 사실(2026-12-03 재확인)

20 문서의 줄 번호·검사 수는 2026-11-04 기준이라 실제 코드로 다시 뽑았습니다. 완료 기준 rg(`rg -n "(include!\(|#\[path = )\"\.\./\.\./taide-native-(ui|app)/src" native --glob "*.rs"`)는 8건이었습니다.

| 위치 | 형태 | 20 문서와 다른 점 |
| --- | --- | --- |
| 앱 `src/keymap.rs` 17행 | `cfg(test) mod compatibility { include!(UI keymap.rs); include!("keymap-tests.rs"); mod chord_status_tests { include!(..) } }` | 없음 |
| 앱 `src/keybinding-editor.rs` 15행 | 같은 형태, `keybinding-editor-tests.rs`(19건, 20 문서는 17), `keybinding-tooltip-tests.rs`(1) | 검사 수 |
| 앱 `src/keybinding-search.rs` 5행 | `cfg(test) include!(UI keybinding-search.rs)` | 없음 |
| 앱 `src/tooltips.rs` 14행 | 같은 형태, 앱 검사 파일 10개(36건) | 없음 |
| 앱 `src/problems-icons.rs` 13행 | 같은 형태, `problems-icons-tests.rs`(1) | 없음 |
| UI `src/tooltips.rs` 1498행 | `cfg(test) mod tests { include!("../../taide-native-app/src/tooltips-tests.rs") }` | 검사 10건(20 문서는 8) |
| UI `src/theme-color-picker.rs` 596행 | `#[path = "../../taide-native-app/src/theme-color-picker-tests.rs"]`(3) | 줄 번호 |
| UI `src/theme-draft.rs` 368행 | `#[path = "../../taide-native-app/src/theme-draft-tests.rs"]`(2) | 없음 |

2026-11-04 뒤에 새로 생긴 같은 형태는 없었습니다. 앱 `command-dispatch.rs`의 `include_str!("../../taide-native-ui/src/keymap-defaults.json")`, UI의 앱 fixture `include_str!`, UI 배포 코드의 앱 `resources/` SVG `include_bytes!`는 20 문서의 "범위 밖"·"별도 기록" 그대로 두었습니다(메인 채택 결정 3).

앱의 `cfg(test)` 복제는 UI 모듈 전체를 다시 컴파일했으므로 UI 모듈 안의 검사도 앱 lib에서 한 번 더 돌았습니다. 옮기기 전 `--list`에서 확인한 두 crate 중복 실행 19건은 다음과 같습니다: `keybinding_search::tests` 1, `keymap::catalog::capture::tests` 1, `keymap::catalog::tests` 3, `keymap::settings_tests` 3, `tooltips::motion::tests` 1, `tooltips::tests` 10(20 문서가 물은 `tooltips-tests.rs` 검사는 양쪽에 모두 있었습니다).

## 3. 구현

### 3.1 UI → 앱 방향(UI가 앱 위치의 검사 파일을 끌어오던 3곳)

`tooltips-tests.rs`, `theme-color-picker-tests.rs`, `theme-draft-tests.rs`를 내용 그대로 UI `src/`로 옮기고 연결을 같은 크레이트 형태(`#[path = "<파일>-tests.rs"] mod tests;`)로 바꿨습니다. `tooltips.rs`의 `mod tests { include!(..) }`도 `#[cfg(test)] #[path = "tooltips-tests.rs"] mod tests;`로 바꿨으므로 검사 경로(`tooltips::tests::*`)는 그대로입니다. 옮긴 파일은 rustfmt 대상이 되어 `tooltips-tests.rs` 한 곳의 줄바꿈이 rustfmt 결과대로 바뀌었습니다(이전에는 `include!` 안이라 rustfmt가 보지 않았습니다).

### 3.2 앱 → UI 방향(앱 `cfg(test)` 복제 5곳)

앱 파일은 모두 `cfg(test)`/`cfg(not(test))` 분기 없이 원래의 배포 경로 한 가지만 남겼습니다. 배포 빌드(`cfg(not(test))`)가 쓰던 `pub use` 목록과 같으므로 `main.rs → NativeApplication`이 컴파일하는 코드는 바뀌지 않았습니다.

| 앱 파일 | 지금 내용 |
| --- | --- |
| `src/keymap.rs` | `pub use taide_native_ui::keymap::*;` + `#[cfg(test)] #[path = "keymap-tests.rs"] mod tests;`(앱 전용 검사 2건) |
| `src/keybinding-editor.rs` | `pub use taide_native_ui::keybinding_editor::{Appearance, Editor, Output};` + `mod tests`(앱 전용 1건) |
| `src/keybinding-search.rs` | `pub use taide_native_ui::keybinding_search::*;` |
| `src/tooltips.rs` | `pub use taide_native_ui::tooltips::{Appearance, Icon, Line, Provider, Trigger};` + `preview_tests`·`controlled_tests`·`key_tests`(앱 전용 각 1건) |
| `src/problems-icons.rs` | `pub(crate) use taide_native_ui::icons::glyphs::{..};` |

UI로 옮긴 검사(62건)는 UI 모듈 끝에서 같은 크레이트 `#[path]`로 연결했습니다. `taide_runtime`을 쓰는 파일은 기존 관례(`theme-editor.rs`·`theme-draft.rs`)대로 `#[cfg(all(test, feature = "native-host"))]`입니다.

| UI 모듈 | 새 검사 파일(UI `src/`) | 모듈 이름 | 건수 |
| --- | --- | --- | ---: |
| `keymap.rs` | `keymap-tests.rs` | `tests` | 8 |
| `keymap.rs` | `keymap-chord-status-tests.rs` | `chord_status_tests` | 1 |
| `keybinding-editor.rs` | `keybinding-editor-tests.rs`(native-host) | `tests` | 18 |
| `keybinding-editor.rs` | `keybinding-tooltip-tests.rs`(native-host) | `tooltip_tests` | 1 |
| `glyph-icons.rs`(`icons::glyphs`) | `problems-icons-tests.rs` | `tests` | 1 |
| `tooltips.rs` | `theme-tooltip-tests.rs`·`icon-tooltip-tests.rs`·`tooltip-placement-tests.rs`(native-host), `tooltip-motion-tests.rs`·`tooltip-hit-tests.rs`·`tooltip-controlled-tests.rs`·`tooltip-key-tests.rs`·`tooltip-scroll-tests.rs`·`tooltip-modal-tests.rs` | 앱과 같은 `theme_tests`·`icon_tests`·`placement_tests`·`motion_tests`·`hit_tests`·`controlled_tests`·`key_tests`·`scroll_tests`·`modal_tests` | 33 |

검사 본문은 그대로 옮겼고 바꾼 것은 다음뿐입니다.

- `keymap-tests.rs`의 바깥 `#[cfg(test)] mod tests { .. }` 감싸기를 없애 들여쓰기를 한 단계 줄였고(모듈 연결이 `mod tests`를 대신함), `eframe::egui` 경로를 UI 크레이트의 `egui`로, `taide_native_ui::editor_surface`를 `crate::editor_surface`로 바꿨습니다. `keymap-chord-status-tests.rs`도 `eframe::egui`만 `egui`로 바꿨습니다.
- `keybinding-editor-tests.rs`는 감싸기를 없애고, 앱 전용 검사만 쓰던 `use crate::{host::HostCommand, keymap::Decision, terminal_surface::Views};`를 뺐습니다.
- `tooltip-placement-tests.rs`의 임시 디렉터리 이름 `uuid::Uuid::new_v4()`를 같은 파일 묶음(`theme-tooltip-tests.rs` 등)이 쓰는 `taide_model::ids::ProjectId::new()`로 바꿨습니다. UI 크레이트에는 `uuid` 의존이 없고 dev-dependency 추가는 허락 항목이므로, 디렉터리 이름의 고유 토큰만 바꾸고 단언은 그대로 두었습니다.
- 그 밖의 파일(`tooltips-tests.rs`·`theme-color-picker-tests.rs`·`theme-draft-tests.rs`·`problems-icons-tests.rs`·`keybinding-tooltip-tests.rs`·`theme-tooltip-tests.rs`·`icon-tooltip-tests.rs`·`tooltip-motion/hit/scroll/modal-tests.rs`)은 옮긴 직후 `diff -q`로 원본과 같음을 확인했고, 그 뒤 rustfmt만 적용했습니다.
- fixture `include_str!("../../../docs/..")`·`("../../../crates/taide-locale/..")`는 UI `src/`에서도 같은 깊이라 경로를 바꾸지 않았습니다. `#[derive(serde::Deserialize)]`는 UI의 `serde`에 `derive` 기능이 직접 없지만 같은 그래프의 `taide-model`이 켜므로 그대로 컴파일됩니다(Cargo.toml 변경 없음).

### 3.3 앱에 남긴 검사 6건과 UI 공개 범위(메인 채택 결정 2)

앱 전용 의존이 있어 UI로 옮길 수 없는 검사입니다. 복제 대신 UI 공개 API를 쓰게 고쳤고, 비공개 항목이 필요한 곳은 `#[cfg(any(test, feature = "inspection"))]` 안에서만 연 접근자를 씁니다(앱의 dev-dependency가 UI `inspection`을 켭니다). 제품 빌드(`inspection` 없음)의 UI 공개 범위는 그대로입니다.

| 앱 검사 | 앱 전용 의존 | 새로 쓴 UI 접근자 |
| --- | --- | --- |
| `keymap::tests::editor_group은_실제_native_editor_focus에서_기본_chord를_실행한다` | `crate::terminal_surface::Views` | 없음(기존 공개 API만) |
| `keymap::tests::editor_group_override는_후등록우선_단일키소유_ime와_cache를_보존한다` | `crate::shell_keymap::supports` | `keymap::inspection_editor_groups()`(`EDITOR_GROUPS`), `keymap::inspection_editor_key()`(`editor_key`), `Windows::inspection_window_count()`(`windows.len()`) |
| `keybinding_editor::tests::keybinding_editor는_실제modal_버튼_focus_캡처_저장_검색과_창chord를_연결한다` | `HostCommand`·`domains::commands::Command`·`Views`·`shell_keymap::supports` | 기존 `Editor::inspection(context).query`(8.2에서 `inspection_query` 대신), `Editor::inspection_context_keys`·`inspection_capture_focus`·`inspection_has_searched_key`·`inspection_icon_texture`·`inspection_visible_row_ids`, `keybinding_editor::INSPECTION_CONTEXT_POLL` |
| `tooltips::preview_tests::preview_tooltip은_pdf4_hwp2의_actual_button_owner와_disabled_unmount를_보존한다` | `preview_pdf`·`preview_hwp`·`preview::Raster` 등 | `tooltips::INSPECTION_FONT_SIZE`; `appearance.foreground` 필드 대신 기존 공개 `Appearance::foreground()` |
| `tooltips::controlled_tests::controlled_tooltip은_오류없는_input의_focus_열기시도로_기존_tooltip을_닫는다` | `explorer_toolbar::show_tooltips`·`explorer::Output` | `Appearance::inspection_new`, `Provider::inspection_open_trigger` |
| `tooltips::key_tests::tooltip_document_capture는_button_window_escape_취소를_존중하고_target_소비와_구분한다` | `terminal_surface::Views` | `Appearance::inspection_new`, `Provider::inspection_open_trigger` |

접근자가 돌려주는 값은 원래 검사가 직접 읽던 필드·상수와 같습니다. 두 가지는 형태만 다릅니다: `Provider::inspection_open_trigger(viewport)`는 `Option<Option<Id>>`이고 검사가 바깥 `unwrap()`으로 "그 창 기록이 있어야 한다"는 원래 `.get(..).unwrap()` 조건을 유지합니다. `Editor::inspection_visible_row_ids`는 제품 코드처럼 `ConflictIndex::new(&self.rows, self.is_mac)`을 쓰는데, 원래 검사는 `true`를 넘겼고 그 검사의 편집기도 `Editor::new(.., true)`라 결과가 같습니다. 앱 쪽 `frame` 도우미는 비공개 `Output::tooltip_triggers`를 합치던 한 줄을 뺐습니다(남은 앱 검사는 그 값을 읽지 않습니다).

### 3.4 복제가 없어지며 쓰이지 않게 된 앱 `cfg(test)` 모듈

`include!`한 UI 소스가 `crate::modal`·`crate::css_motion`·`crate::ui_icons`를, 옮긴 검사가 `crate::theme_editor_tokens`·`crate::theme_live_preview`·`crate::ui_icons`를 앱 크레이트에서 찾도록 앱 `lib.rs`에 `#[cfg(test)]` 재수출 모듈 5개가 있었습니다. 복제를 없앤 뒤 `cargo check --lib --tests`가 이 5개를 unused import로 경고해 `lib.rs`의 해당 선언 줄만 지웠습니다(`css_motion`, `modal`, `theme_editor_tokens`, `theme_live_preview`, `ui_icons`). 다른 lane과 겹칠 수 있는 공용 파일 변경은 이 삭제 줄뿐입니다.

### 3.5 지우지 못한 파일(작업자 규칙상 `rm`·`git rm` 금지)

아래 앱 `src/` 파일은 어떤 `mod`에서도 참조되지 않아 컴파일되지 않습니다. 내용은 UI로 옮겼거나(검사 파일) 3.4의 모듈입니다. 병합 때 메인이 `git rm`으로 지워야 합니다: `tooltips-tests.rs`, `theme-color-picker-tests.rs`, `theme-draft-tests.rs`, `problems-icons-tests.rs`, `keymap-chord-status-tests.rs`, `keybinding-tooltip-tests.rs`, `theme-tooltip-tests.rs`, `icon-tooltip-tests.rs`, `tooltip-placement-tests.rs`, `tooltip-motion-tests.rs`, `tooltip-hit-tests.rs`, `tooltip-scroll-tests.rs`, `tooltip-modal-tests.rs`, `css-motion.rs`, `modal.rs`, `theme-editor-tokens.rs`, `theme-live-preview.rs`, `keybinding-icons.rs`(모두 `native/taide-native-app/src/`, 18개). `rg`로 저장소의 `.rs`·`.toml`·`.sh`에서 이 앱 경로를 참조하는 곳이 없음을 확인했습니다(같은 이름의 UI 파일 참조만 있음). 지우지 않아도 빌드·검사 결과는 같지만, 남겨 두면 옛 복제본으로 오해될 수 있습니다.

## 4. 검사 이름·수 보존

옮기기 전·후 `cargo test --lib -- --list`(앱: 기본, UI: `--features native-host,inspection`) 결과입니다. 이 표의 수는 모두 `--list`로 센 목록 수이며 실행 통과 수가 아닙니다. 실행으로 확인한 범위는 5절과 8절에 따로 적었습니다(앱 lib 전체 실행은 하지 않았습니다).

| 목록(`--list` 수) | 옮기기 전 | 옮긴 뒤 |
| --- | ---: | ---: |
| 앱 lib 전체 | 1482 | 1401 |
| 앱 lib 대상(`keymap`·`keybinding_editor`·`keybinding_search`·`tooltips`·`problems_icons`) | 87(모두 `::compatibility::` 또는 `keybinding_search::tests`) | 6 |
| UI lib 전체 | 322 | 384 |
| 두 crate 합계(이름 기준 중복 제거) | 1785(1804 − 중복 19) | 1785 |

앱 대상 87건 = 중복 19 + UI로 옮긴 62 + 앱에 남긴 6. 앱의 대상 밖 검사는 전·후 모두 1395건입니다. 모든 검사 함수 이름은 그대로이고 바뀐 것은 모듈 경로(`::compatibility` 제거)뿐입니다. 각 이름은 아래 한 crate의 `--list`에만 한 번 나옵니다(그 crate의 검사 실행에서만 한 번 돕니다. 실제 실행 결과는 5절·8절).

| 옮기기 전 앱 경로 | 옮긴 뒤(실행 crate::경로) | 건수 | 검사 함수 이름 |
| --- | --- | ---: | --- |
| `keybinding_search::tests` | UI `keybinding_search::tests` | 1 | `keybinding_search는_원본_nfc_utf16_토큰과_전체3언어정렬을_보존한다` |
| `keymap::compatibility::catalog::capture::tests` | UI `keymap::catalog::capture::tests` | 1 | `keybinding_capture는_single_chord_검색_blur와_원본_bindable경계를_보존한다` |
| `keymap::compatibility::catalog::tests` | UI `keymap::catalog::tests` | 3 | `keybinding_catalog은_전체원본행_등록순서_override_충돌과_필터를_보존한다`, `keymap의_명령행_dispatch는_catalog의_runnable_command와_같은_행을_앱_keymap_뒤에_고른다`, `실행_경로가_없는_명령과_어떤_문맥에서도_실행되지_않는_명령의_행만_unavailable로_표시하고_검색_목록에는_남긴다` |
| `keymap::compatibility::settings_tests` | UI `keymap::settings_tests` | 3 | `monaco_바인딩_가능_키_집합은_원본_monaco_key_code_표와_같다`, `모든_catalog_행의_override는_새_키로_같은_id를_내고_기본_키는_그_id를_더이상_내지_않는다`, `편집기_액션_기본_키는_원본_monaco_kb_opts대로_플랫폼별_id를_낸다` |
| `tooltips::compatibility::motion::tests` | UI `tooltips::motion::tests` | 1 | `popup은_같은_css_전이에서_위치이동없이_불투명도와_크기만_변경한다` |
| `tooltips::compatibility::tests` | UI `tooltips::tests` | 10 | `reset_viewport는_열린_tooltip을_닫고_다음_tooltip은_skip없이_지연부터_다시_연다`, `tooltip_content의_pointer_down은_유지하고_외부_down은_닫힌다`, `tooltip_keyboard_space는_짝있는_해제만_click으로_닫힌다`, `tooltip_pointer_down_ref는_focus_왕복에도_up까지_유지된다`, `tooltip_provider는_400ms와_300ms_skip을_공유하고_이동마다_deadline을_연장하지_않는다`, `tooltip_provider는_내용으로의_포인터_이동을_유지하고_외부_이동과_unmount에_회수한다`, `tooltip_provider는_잠금을_쥔_panic_뒤에도_poison을_풀고_다음_frame과_다른_창에서_동작한다`, `tooltip_provider는_짝없는_pointer_up을_click으로_오인하지_않고_실제_down에_닫힌다`, `tooltip_touch_hover는_열지_않고_폐기된_지연은_재마운트에_이어지지_않는다`, `tooltip_창별_지연과_skip은_격리되고_창제거와_context_교체에_회수된다` |
| `keymap::compatibility::tests` | UI `keymap::tests` | 8 | `keymap_catalog와_override는_첫_우선순위_scope_chord제거와_legacy를_보존한다`, `keymap_chord는_형제_두단계_삼킴_repeat_ime_editor_유예와_timeout을_보존한다`, `keymap_egui_adapter는_arrow_문자_modifier와_keyup을_구분한다`, `keymap_override는_keymap_id없는_명령행을_앱_keymap_다음_순위와_등록순서로_dispatch한다`, `keymap_physical키와_정확한_mod_ime_명령조합을_보존한다`, `local_editor_입력은_ax_focus_전후_실제_view에_전달된다`, `local_editor는_ax_focus_왕복에서_확정하지_않은_조합을_취소한다`, `window_keymap은_같은_raw_이벤트의_chord_결정을_두_listener에_공유한다` |
| `keymap::compatibility::tests` | 앱 `keymap::tests` | 2 | `editor_group은_실제_native_editor_focus에서_기본_chord를_실행한다`, `editor_group_override는_후등록우선_단일키소유_ime와_cache를_보존한다` |
| `keymap::compatibility::chord_status_tests` | UI `keymap::chord_status_tests` | 1 | `chord_status는_실제viewport_route의_pending_유예_불일치_단일타이머와_경계를_보존한다` |
| `keybinding_editor::compatibility::tests` | UI `keybinding_editor::tests` | 18 | `keybinding_controls는_검색glyph_pill_헤더와_필터입력을_연결한다`, `keybinding_escape로_닫힌_뒤_이어지는_프레임에도_이전_포커스가_유지된다`, `keybinding_modal_frame은_query와_마지막_close_사이에서_tab을_순환한다`, `keybinding_modal_frame은_테마_scrim과_원본_그림자를_사용한다`, `keybinding_modal_input은_popup의_escape를_먼저_소비하지_않는다`, `keybinding_modal_input은_캡처중_tab과_화살표를_focus이동으로_넘기지_않는다`, `keybinding_modal_shift_tab은_화면밖_행을_노출하고_역순으로_순환한다`, `keybinding_modal_tab은_화면밖_행을_표시하고_끝까지_순환한다`, `keybinding_override변경은_남은_unbind_focus와_제거된_reset_회수를_보존한다`, `keybinding_row_grid는_열과_버튼그룹의_원본_간격을_보존한다`, `keybinding_theme는_모든_builtin의_정본색상키로_초기화된다`, `keybinding_버튼은_원본_xs_outline_변경과_ghost_icon_xs_해제와_키검색_토글이다`, `keybinding_새_reset의_tab_배정은_현재_override_모델을_사용한다`, `keybinding_제거된_행_focus는_modal로_회수하고_다음_tab을_보존한다`, `keybinding_필터변경은_남은_행의_focus_id와_현재_tab_대상을_보존한다`, `keybinding_화면밖_capture의_autofocus와_blur는_가시영역과_검색복귀를_보존한다`, `native_presentation_refresh는_열린_keybindings의_입력과_그림을_보존한다`, `실행_경로가_없는_명령행은_검색에_남고_흐리게_그려지며_변경과_tab_이동을_막는다` |
| `keybinding_editor::compatibility::tests` | 앱 `keybinding_editor::tests` | 1 | `keybinding_editor는_실제modal_버튼_focus_캡처_저장_검색과_창chord를_연결한다` |
| `keybinding_editor::compatibility::tooltip_tests` | UI `keybinding_editor::tooltip_tests` | 1 | `keybinding_tooltip은_reset_unbind의_bottom_ax와_modal_escape를_보존한다` |
| `problems_icons::compatibility::tests` | UI `icons::glyphs::tests` | 1 | `problems_원본_파일_분류와_svg는_크기별_재사용과_dpi_해제를_보존한다` |
| `tooltips::compatibility::controlled_tests` | UI `tooltips::controlled_tests` | 2 | `controlled_tooltip은_prop_변경과_닫기_시도를_분리하고_skip_타이머를_보존한다`, `controlled_tooltip은_초기_오류의_닫기시도로_기본_지연을_건너뛰지_않는다` |
| `tooltips::compatibility::controlled_tests` | 앱 `tooltips::controlled_tests` | 1 | `controlled_tooltip은_오류없는_input의_focus_열기시도로_기존_tooltip을_닫는다` |
| `tooltips::compatibility::hit_tests` | UI `tooltips::hit_tests` | 2 | `layer_input_region은_이동후_최신_영역과_프레임_viewport_회수를_보존한다`, `tooltip_hit은_source16위치의_rounded_arrow와_뒤_button_투과를_보존한다` |
| `tooltips::compatibility::icon_tests` | UI `tooltips::icon_tests` | 2 | `disabled_icon_span의_enter_space는_click_없이_tooltip을_닫지_않는다`, `icon_wrapper_tooltip은_theme_버튼자식과_disabled_span_focus를_보존한다` |
| `tooltips::compatibility::key_tests` | UI `tooltips::key_tests` | 7 | `engine_외부_pointer_focus_해제는_뒤에_온_ax_focus와_설정을_보존한다`, `tooltip_actual_button은_실행된_key_click을_후속_event_소비와_구분한다`, `tooltip_key는_source_focus_escape_순서와_같은_pass의_ax_timer_소비를_보존한다`, `tooltip_pointer_down과_ax_focus는_같은_pass의_발생순서로_닫고_연다`, `tooltip_기본_key_close는_후속_ax_focus의_owner와_열림세대를_덮지_않는다`, `tooltip_소비된_enter와_space는_begin_frame_전후에도_click으로_닫지_않는다`, `tooltip_신규_trigger와_같은_pass_space_pair도_소비된_press를_배제한다` |
| `tooltips::compatibility::key_tests` | 앱 `tooltips::key_tests` | 1 | `tooltip_document_capture는_button_window_escape_취소를_존중하고_target_소비와_구분한다` |
| `tooltips::compatibility::modal_tests` | UI `tooltips::modal_tests` | 2 | `dismissal_layer는_그리기순서와_무관한_마운트순서와_viewport_pass_회수를_보존한다`, `tooltip_escape는_나중에_열린_modal보다_먼저_소비하지_않는다` |
| `tooltips::compatibility::motion_tests` | UI `tooltips::motion_tests` | 9 | `tooltip_motion은_controlled_오류_제거시_transform을_회수하고_escape는_소비하지_않는다`, `tooltip_motion은_disabled_및_context_교체에서_이전_transform을_회수한다`, `tooltip_motion은_source의_닫힘_presence_중_focus_재진입을_다시_닫는다`, `tooltip_motion은_같은_widget_id의_두_viewport_transform을_격리한다`, `tooltip_motion은_닫힘_150ms동안_role을_보존하고_trigger_설명은_즉시_해제한다`, `tooltip_motion은_실제_source_32개_시점의_ease_scale_slide_origin을_보존한다`, `tooltip_motion은_이동한_본문의_실제_뒤쪽_button_click을_차단한다`, `tooltip_motion은_제거된_viewport의_layer만_회수하고_살아있는_layer를_유지한다`, `tooltip_motion은_화면_제거시_남은_layer_transform을_회수한다` |
| `tooltips::compatibility::placement_tests` | UI `tooltips::placement_tests` | 5 | `tooltip_arrow는_실제_잉크의_hover_click만_본문과_공유한다`, `tooltip_arrow는_원본_dom_8개_배치와_flip_shift를_보존한다`, `tooltip_arrow는_첫_sizing과_fade에서_본문의_표시상태를_공유한다`, `tooltip_geometry는_라벨_변경후_재배치를_예약한다`, `tooltip_원본_dom은_16px_line과_10px_gap_arrow를_실제_renderer에_보존한다` |
| `tooltips::compatibility::preview_tests` | 앱 `tooltips::preview_tests` | 1 | `preview_tooltip은_pdf4_hwp2의_actual_button_owner와_disabled_unmount를_보존한다` |
| `tooltips::compatibility::scroll_tests` | UI `tooltips::scroll_tests` | 3 | `scroll_조상은_ax_재배치와_무관하며_viewport와_pass_재배치로_회수된다`, `tooltip_scroll은_실제_조상만_닫고_controlled_prop과_무변화를_보존한다`, `tooltip_scroll은_직접_저장된_offset과_실제_wheel_변화를_감지한다` |
| `tooltips::compatibility::theme_tests` | UI `tooltips::theme_tests` | 1 | `theme_tooltip은_picker와_ansi16의_공용_theme_ax와_bottom_top을_보존한다` |

UI 전용이던 `theme_color_picker::tests`(3)·`theme_draft::tests`(2)는 파일 위치만 UI로 옮겼고 경로·이름은 그대로입니다.

## 5. 검증(실제 명령과 결과)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/structure-a3`로 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| `rg -n "(include!\(\|#\[path = )\"\.\./\.\./taide-native-(ui\|app)/src" native --glob "*.rs"` (완료 기준) | 0건(시작 시 8건) |
| UI `cargo test --features native-host,inspection --lib -- --list` 전·후 | 322 → 384 |
| 앱 `cargo test --lib -- --list` 전·후 | 1482 → 1401 |
| UI `cargo test --features native-host,inspection --lib -- keymap:: keybinding_editor:: keybinding_search:: tooltips:: icons::glyphs:: theme_color_picker:: theme_draft::` | 86 passed(옮긴 62 + 원래 UI 24) |
| UI `cargo test --features native-host,inspection --lib`(전체) | 384 passed |
| 앱 `cargo test --lib -- --exact --test-threads=2 <앱에 남긴 6개 전체 이름>` | 6 passed |
| 앱 `cargo test --lib -- string_audit --test-threads=2` | 2 passed |
| 앱 `cargo check --all-targets` | 통과(새 경고 없음. 남은 경고는 vendor·`editor-code-actions.rs` `is_applying`·`zen.rs`·`application-inlay-hints-tests.rs`의 기존 경고) |
| UI `cargo check --features native-host,inspection --all-targets` | 통과(기존 경고만) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(동결 소스의 기존 경고만) |
| 앱·UI `cargo fmt -- --check` | 통과(옮긴 파일이 처음 rustfmt 대상이 되어 `cargo fmt`를 한 번 적용했고, 바뀐 파일은 이 lane이 만든·고친 파일뿐임을 `git status`로 확인) |

실행하지 않은 검사: 앱 lib 전체(병합 게이트에서 메인이 실행), UI `tests/snippet-*.rs`(worktree에 node_modules가 없음, 이번 변경과 무관), UI `--no-default-features` 검사 빌드(지원 구성 확인 안 함).

## 6. 원본과 다르게 둔 점(근거)

기능 변화가 없는 구조 정리라 원본 TS와 다르게 둔 동작은 없습니다. 검사 코드에서 바꾼 점은 3.2·3.3에 적은 것(경로, 감싸기 제거, `uuid` → `ProjectId`, 앱 남김 검사의 접근자)뿐이고 단언 값은 바꾸지 않았습니다.

## 7. 남은 범위

- 3.5의 앱 고아 파일 18개 삭제(메인이 병합 때 `git rm`).
- 31-A4 범위: 앱 `tests/paste-shortcuts.rs`의 vendored eframe `#[path]`, UI 배포 코드가 앱 `resources/` SVG를 `include_bytes!`로 읽는 구조(메인 채택 결정 3).
- 20 문서 "범위 밖"의 자료 공유(`include_str!` fixture·JSON)는 그대로입니다.

## 8. 수정(structure-a3 lane 리뷰 반영, 2026-12-03)

리뷰의 차단 항목은 없었습니다. 과대 판정 2건과 비차단 항목을 실제 코드·명령으로 다시 확인했습니다.

### 8.1 과대 판정

| 리뷰 지적 | 확인 | 조치 |
| --- | --- | --- |
| `31-A3` complete는 완료 기준(rg 0건, 이름·수 보존)으로 맞지만, 앱 `src/`의 옛 복사본 18개가 남아 메인의 `git rm`·`git add`가 있어야 구조 정리가 끝남 | 18개 모두 아직 트리에 있음을 `ls`로 확인했습니다. 어떤 `mod`에서도 참조되지 않아 빌드·검사 결과에는 영향이 없습니다. 작업자 규칙상 `rm`·`git` 상태 변경을 할 수 없습니다 | 반환의 `31-A3` 상태는 complete로 두고, remaining에 아래 8.3의 병합 절차를 그대로 적었습니다. 이 절차가 끝나기 전에는 "완료 기준 충족, 트리 정리는 병합 대기"로 읽어야 합니다 |
| 4절의 앱 lib 전체 1401과 합계 1785는 `--list` 수이지 실행 통과가 아님 | 맞습니다. 앱 lib 전체 실행은 하지 않았습니다(병합 게이트에서 메인이 실행) | 4절 첫 문단과 표 머리를 "`--list` 수"로 고쳤고, 20 문서 갱신 문단도 "`--list` 합계"로 고쳤습니다. 8.4에서 앱 실행 결과 `6 passed; 1395 filtered out`(합 1401)로 목록 수와 실행 대상 수가 맞는 것만 추가로 확인했습니다 |

### 8.2 비차단 반영: 중복 접근자 제거

`Editor::inspection_query`는 기존 `feature = "inspection"` 전용 `Editor::inspection(context)`의 `query` 필드와 같은 값(`self.query`)을 돌려주는 중복이었습니다. 앱 dev-dependency가 UI `inspection`을 켜므로 앱에 남긴 검사(`keybinding_editor::tests::keybinding_editor는_실제modal_버튼_focus_캡처_저장_검색과_창chord를_연결한다`)가 기존 API를 그대로 쓸 수 있어, 접근자를 지우고 검사의 4곳을 `editor.inspection(&context).query`로 바꿨습니다. `inspection()`은 `open`이 거짓이어도 `query`를 채운 뒤 반환하므로 닫힌 뒤의 단언(`!editor.is_open() && .. query.is_empty()`)도 같은 값을 봅니다. 단언 값은 바꾸지 않았습니다. 이로써 이번 lane이 연 UI 접근자는 하나 줄었습니다(남은 것은 3.3 표).

그대로 둔 것과 이유:

- `Editor::inspection_capture_focus`: 기존 `inspection(context).focused == Some("capture")`는 응답이 있고 활성이며 영역이 양수일 때만 채워져, 원래 단언(egui focus id와 `capture_focus`의 직접 비교)보다 조건이 강합니다. 단언 의미를 바꾸지 않으려고 접근자를 유지했습니다.
- `Provider::inspection_open_trigger`의 `Option<Option<Id>>`: 바깥 `Option`이 원래 검사의 `.get(&viewport).unwrap()`(그 창 기록이 있어야 함) 조건을 그대로 옮긴 것이라, 하나로 합치면 그 조건이 사라집니다. 후속 정리 후보로만 남깁니다.
- 앱 `keybinding-editor-tests.rs`의 도우미 약 150줄 중복: 검사 도우미가 crate 비공개라 두 crate에 걸쳐 공통화하려면 UI 공개 API를 더 넓혀야 하므로(결정 2의 최소 공개 원칙과 반대) 유지했습니다. `cargo check --all-targets`에 새 dead-code 경고가 없어 남은 도우미는 모두 쓰입니다.

### 8.3 병합 때 메인이 할 일(작업자 규칙상 하지 못한 git 작업)

1. 앱 고아 파일 18개 `git rm`: 3.5 목록 그대로(`native/taide-native-app/src/` 아래 `tooltips-tests.rs`, `theme-color-picker-tests.rs`, `theme-draft-tests.rs`, `problems-icons-tests.rs`, `keymap-chord-status-tests.rs`, `keybinding-tooltip-tests.rs`, `theme-tooltip-tests.rs`, `icon-tooltip-tests.rs`, `tooltip-placement-tests.rs`, `tooltip-motion-tests.rs`, `tooltip-hit-tests.rs`, `tooltip-scroll-tests.rs`, `tooltip-modal-tests.rs`, `css-motion.rs`, `modal.rs`, `theme-editor-tokens.rs`, `theme-live-preview.rs`, `keybinding-icons.rs`). 이 중 5개(`css-motion`·`modal`·`theme-editor-tokens`·`theme-live-preview`·`keybinding-icons`)는 UI를 `pub use`하는 한 줄 파일이고 13개는 UI로 옮긴 검사 파일의 옛 복사본입니다. string-audit은 `-tests.rs` 파일과 한 줄 재수출 파일에서 문구를 찾지 않으므로 지우기 전후 결과가 같습니다.
2. 새 파일 add(지정 add): UI `native/taide-native-ui/src/` 아래 `icon-tooltip-tests.rs`, `keybinding-editor-tests.rs`, `keybinding-tooltip-tests.rs`, `keymap-chord-status-tests.rs`, `keymap-tests.rs`, `problems-icons-tests.rs`, `theme-color-picker-tests.rs`, `theme-draft-tests.rs`, `theme-tooltip-tests.rs`, `tooltip-controlled-tests.rs`, `tooltip-hit-tests.rs`, `tooltip-key-tests.rs`, `tooltip-modal-tests.rs`, `tooltip-motion-tests.rs`, `tooltip-placement-tests.rs`, `tooltip-scroll-tests.rs`, `tooltips-tests.rs`(17개)와 이 QA 문서.
3. 게이트 로그 확인: 옮긴 62건은 이제 병합 게이트의 UI 단계(`docs/utils/2026-11-03-native-merge-gate.sh` 15행, `--features native-host,inspection --no-fail-fast`, 스레드 제한 없음)에서만 돕니다. UI `ok` 수가 322에서 384로 늘고 앱 lib 목록이 1401인지 보면 됩니다. 옮긴 검사는 고정 egui 시간과 `ProjectId::new()` 고유 임시 디렉터리를 쓰고 실제 휴지통·홈·클립보드·네트워크를 건드리지 않습니다. 5절의 UI lib 전체 실행(384 passed)도 스레드 제한 없이 다른 lane 빌드와 동시에 돌린 결과입니다.

### 8.4 수정 후 검증(실제 명령과 결과)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/structure-a3`로 실행했습니다. 바뀐 파일은 UI `keybinding-editor.rs`(접근자 삭제)와 앱 `keybinding-editor-tests.rs`(4곳)뿐입니다.

| 명령 | 결과 |
| --- | --- |
| 앱·UI `cargo fmt -- --check` | 통과(첫 실행에서 내 편집의 공백 2곳을 잡아 고친 뒤 재실행 통과) |
| UI `cargo check --features native-host,inspection --all-targets` | 통과(기존 경고만: vendor `scene.rs`, `completion-model.rs`, `tests/workbench.rs`) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(동결 소스의 기존 경고만) |
| 앱 `cargo check --all-targets` | 통과(5절과 같은 기존 경고만, 새 경고 없음) |
| 앱 `cargo test --lib -- --exact --test-threads=2 <앱에 남긴 6개 전체 이름>` | `6 passed; 0 failed; 1395 filtered out` |
| UI `cargo check --no-default-features --lib --profile test`(리뷰가 미검증으로 지적한 구성) | 실패. 오류 3건은 모두 이 lane이 건드리지 않은 `settings-sections-view-tests.rs`(`#[cfg(test)]`만 걸린 검사가 `taide_runtime` 사용)에서 나는 기존 결함입니다. 이름 해석 단계 오류라 이 lane의 새 `cfg(test)` 파일에는 해석 오류가 없음까지만 확인되고, 타입 검사는 그 기존 오류 때문에 끝까지 돌지 못했습니다 |

UI lib 검사 실행은 이번 수정에서 다시 돌리지 않았습니다. 지운 접근자는 UI 검사가 쓰지 않았고(`rg`로 앱 검사에서만 쓰였음을 확인), UI 검사 대상 코드는 바뀌지 않아 5절의 `384 passed`를 재사용합니다.

남은 위험: UI `--no-default-features` 검사 빌드는 기존 `settings-sections-view-tests.rs` 결함 때문에 이번 lane 변경과 무관하게 깨져 있습니다. 게이트가 쓰지 않는 구성이고 31-A3 범위 밖이라 고치지 않았습니다. 그 구성을 지원하기로 하면 그 검사 모듈을 `cfg(all(test, feature = "native-host"))`로 바꾸는 별도 작업이 필요합니다.
