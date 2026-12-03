# structure-a1 lane: editor 상태를 `domains/editor.rs`로 이동 (31-A1)

> 작성일: 2026-12-03 · 대상 ID: 31-A1 (배치 31 출시 전 게이트, 기능 변화 없음) · 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-A1 절, `docs/research/2026-10-28-native-lane-seams.md` 1·2·4·5.2·5.9절
> 범위: 앱 crate `native/taide-native-app`만. UI crate·`taide-model`·`native/taide-remote-web`·Cargo 파일은 바꾸지 않았다.

## 1. 결과 요약

- 루트 `NativeApplication`의 편집기 소유 필드 72개를 `domains::editor::State`로 옮겼다. 루트 필드는 110개에서 38개가 됐다.
- 루트에 남은 38개는 영역 상태 wrapper 8개(`terminal_agent_state`·`preview_state`·`editor_state`·`shell_state`·`explorer_search_state`·`commands_state`·`settings_state`·`git_state`), 20 문서 공용 목록 19개(`status`는 지금 코드에 없음), 그리고 사용처 집계로 공용 판정한 11개(3절)다.
- 동작 변화 없는 경로 이동이다. 이동 전후 같은 앱 lib 필터 검사의 통과 수가 같다(4절). 새 경고는 없다.
- 기능표 행은 바꾸지 않았다(배치 31 공통 지시).

## 2. 구조

### 2.1 `State`와 `Surface`

이동 전 `domains::editor::State`(`#[derive(Default)]`, 13필드)는 `AppSurfaces`가 `editor_state: &mut State`로 통째 빌렸다. `AppSurfaces`는 옮길 필드(`problems`, `editor_find`, `editor_locations` 등)도 같은 이름 필드로 따로 빌리므로, 그대로 합치면 생성 리터럴에서 `&mut self.editor_state`와 `&mut self.editor_state.problems`가 겹친다.

- 기존 13필드 중 `AppSurfaces`가 쓰는 12필드(`semantic`, `selection_highlight`, `section_headers`, `unicode_highlight`, `links`, `font_zoom`, `value_replacements`, `colors`, `editor_area`, `document_mounts`, `message`, `problems_paint`)를 `pub(crate) struct Surface`(`#[derive(Default)]`)로 묶고 `State.surface`에 둔다.
- `AppSurfaces.editor_state`의 타입만 `&mut domains::editor::Surface`로 바꾸고 생성 리터럴을 `editor_state: &mut self.editor_state.surface`로 바꿨다. 필드 이름은 그대로라 `impl EditorSurfaces for AppSurfaces`·`impl AppSurfaces`(editor.rs, git.rs, git-editor.rs)의 `self.editor_state.<Surface 필드>` 코드는 한 글자도 바뀌지 않았다(메인 채택 결정 4).
- `typescript`(macOS 전용)는 `NativeApplication`만 써서 `State` 최상위에 그대로 둔다(경로 `self.editor_state.typescript` 불변).
- `NativeApplication` 쪽 Surface 필드 접근 9곳은 `self.editor_state.surface.<필드>`로 바꿨다(editor.rs의 `colors.show_or_focus_standalone`, `message.close`, `&mut ...message`, `semantic.accept` 2곳·`semantic.tick`·여러 줄 `semantic.refresh`, `unicode_highlight.disable`, `font_zoom.entry`). 테스트의 `application.editor_state.<Surface 필드>` 접근도 `application.editor_state.surface.<필드>`로 바꿨다.
- `State`는 `SavePicker`·`editor_formatting::State::new(egui)`처럼 `Default`가 아닌 필드를 가져 `derive(Default)`를 뗐다.
- `State`의 필드 타입에 `application.rs` 비공개 타입 `PendingFormatSave`·`PendingTabClose`가 들어가 `private_interfaces` 경고를 피하려고 두 타입을 `pub(crate)`로 올렸다(seams 4절 규칙 4, `Draft` 선례). 두 타입의 필드·메서드 가시성은 그대로다.

### 2.2 옮긴 필드(72개, `State` 선언 순서 = 옛 루트 선언 순서)

| 묶음 | 필드 |
| --- | --- |
| 저장·LSP·작업공간 | `save_picker`, `lsp`, `pending_format_saves`, `workspace_activity`, `workspace_suspended`, `deleted_documents`, `resumed_save_epochs`, `lsp_diagnostics` |
| 언어 기능 상태 | `editor_symbols`, `editor_folding`, `editor_json`, `editor_json_validation`, `problem_opens`, `editor_locations`, `editor_documentation`, `editor_completion`, `editor_highlights`, `editor_inlay_hints`, `editor_code_lenses`, `editor_selection_ranges`, `editor_view_state`, `editor_markdown`, `view_state_flush`, `editor_clipboard`, `editor_menu_changes`, `editor_terminal_writes`, `peek_models`, `problems`, `editor_formatting`, `editor_rename`, `editor_code_actions`, `editor_find`, `editor_problems`, `find_history` |
| 모양 | `find_appearance`, `editor_minimap_colors`, `editor_diagnostic_colors`, `editor_overview_colors`, `editor_problem_colors`, `editor_location_colors`, `editor_documentation_colors`, `editor_markdown_colors`, `editor_completion_colors`, `editor_ai_edit_colors`, `editor_highlight_colors`, `editor_code_action_colors`, `editor_inlay_hint_colors`, `editor_code_lens_colors`, `editor_sticky_scroll`, `banner_appearance` |
| 문서 수명·적재 | `editor_syntax`, `editor_keymap_targets`, `restore_notices`, `loading_file_tabs`, `pending_disk_choice`, `pending_file_observations`, `observing_files`, `untitled_loading`, `untitled_failed`, `saving_untitled`, `missing_drafts`, `saving_missing_draft`, `loading`, `failed`, `refused`, `pending_dirty`, `persistence`, `last_edited_views`, `pending_tab_close`, `focused`, `document_edits`, `fold_commands` |

## 3. 루트에 남긴 필드와 이유

### 3.1 집계 방법(메인 채택 결정 2)

이동 전(HEAD) 코드에서 `self.<필드>`(여러 줄 체인 `self\n.필드` 포함)를 `rg -U -n -o`로 셌다.

- 편집기 = `domains/editor.rs`. `impl NativeApplication`의 루트 필드 접근과, 루트 필드를 그대로 받은 `AppSurfaces` 같은 이름 필드의 사용(같은 데이터)을 모두 센다.
- 편집기 밖 = 다른 `domains/*.rs`·`git-editor.rs`의 같은 두 종류, 그리고 `application.rs`의 `impl ShellSurfaces for AppSurfaces`·`impl AppSurfaces`(셸 상태 표시줄 등).
- 세지 않음: `application.rs`의 `impl NativeApplication`(생성자·프레임 흐름·`AppSurfaces` 생성 리터럴. seams 2.6의 공용 라우터라 어느 영역에도 넣지 않음), 이름만 같고 데이터가 다른 `AppSurfaces` 필드(`focused` = 프레임 지역 `new_focus`, `document_edits`·`fold_commands` = `frame_pass`, `editor_sticky_scroll` = 동기화한 `bool`).
- 동률이면 20 문서 기본 분류(편집기)를 따른다.

### 3.2 루트에 남긴 11개

| 필드 | 편집기 | 편집기 밖 | 비고 |
| --- | --- | --- | --- |
| `indentation_request` | 2 | 4 (commands 4) | 20 문서도 "commands와 공유"로 적음 |
| `lsp_status_appearance` | 0 | 2 (settings 1, ShellSurfaces 상태 표시줄 1) | |
| `status_editor_appearance` | 0 | 4 (settings 1, ShellSurfaces 3) | |
| `status_chord_appearance` | 0 | 2 (settings 1, ShellSurfaces 1) | |
| `problems_appearance` | 1 (EditorSurfaces 문제 패널) | 2 (settings 1, ShellSurfaces 1) | |
| `editor` (`NativeEditor`) | 3 | 7 (settings 2, git 3, git-editor 1, application `impl AppSurfaces` 1) | git diff·settings 편집기도 같은 렌더러 설정을 씀 |
| `editor_display_colors` | 1 | 5 (settings 1, git 3, git-editor 1) | 같은 이유 |
| `editor_bracket_colors` | 1 | 5 | 같은 이유 |
| `editor_sticky_colors` | 1 | 5 | 같은 이유 |
| `reveals` | 2 | 4 (commands 2, explorer_search AppSurfaces 2) | |
| `failure_log` | 55줄 | 29줄 (domains 6개 파일 + git-editor) + application 19줄 | 아래 |

`failure_log`(`FailureLog`, 경고 로그 중복 억제)는 20 문서 후보 정의(공용 목록 밖)에는 들지만 편집기 소유가 아니라 셸·git·탐색기·터미널·미리보기·commands·application이 모두 쓰는 공용 기록 장치이고 `AppSurfaces`로 모든 영역 렌더에 넘어간다. 줄 수만 세면 editor.rs가 더 많지만 `toasts`와 같은 공용 기반으로 보고 루트에 남겼다. 메인이 다르게 판단하면 `State`로 옮기는 별도 작업이다.

### 3.3 근소하게 옮긴 필드(동률·근접)

| 필드 | 편집기 | 편집기 밖 | 판정 |
| --- | --- | --- | --- |
| `editor_code_lenses` | 6 | 6 (commands) | 동률 → 이동 |
| `refused` | 5 | 5 (preview) | 동률 → 이동 (`loading`·`failed`와 같은 묶음) |
| `editor_menu_changes` | 1 | 1 (git-editor) | 동률 → 이동 |
| `editor_minimap/diagnostic/problem/completion/ai_edit/inlay_hint/code_lens_colors` | 각 1 | 각 1 (settings 모양 대입) | 동률 → 이동 |
| `editor_symbols` | 15 | 13 (explorer_search 6, git 3, git-editor 1, commands 3) | 이동 |
| `problems` | 4 | 3 (ShellSurfaces) | 이동 |
| `banner_appearance` | 3 | 2 (settings) | 이동 |

나머지 이동 필드는 편집기 밖 사용이 0~8회이고 editor.rs 사용이 그보다 많다. 필드별 수는 3.4절 표다.

### 3.4 필드별 전체 집계(수정 절에서 추가)

3.1절 방법을 스크립트로 옮겨 후보 83개(이동 72, 루트 유지 11) 모두를 셌다. `docs/utils/2026-12-03-structure-a1-field-usage-table.mjs`(bun, 읽기 전용, 표준 출력)는 지금 트리를 읽고, 열 0의 `impl` 머리줄부터 열 0의 `}`까지를 한 블록으로 나눠 머리줄에 `AppSurfaces`가 있으면 AppSurfaces 블록, `NativeApplication`이 있으면 NativeApplication 블록으로 본다. NativeApplication 블록에서 이동 필드는 `self.editor_state.<필드>`, 루트 유지 필드는 `self.<필드>`를 세고, AppSurfaces 블록에서는 `self.<필드>`를 센다(뒤에 `(`가 오는 메서드 호출 제외, 3.1절의 데이터가 다른 4개 필드 제외). 경로 치환은 1:1이라 지금 트리의 수는 이동 전 수와 같다. 3.2·3.3절 값과 모두 일치하고(`failure_log`는 3.2절이 줄 수, 아래는 출현 수), impl 블록 밖에서 잡힌 출현은 0이다. "집계 반대"는 판정이 집계와 반대인 행이며 `failure_log` 하나다(3.2절 이유).

| 필드 | 편집기 | 편집기 밖 | application.rs impl NativeApplication (세지 않음) | 판정 |
| --- | --- | --- | --- | --- |
| `save_picker` | 2 | 0 | 0 | 이동 |
| `lsp` | 57 | 8 (commands 1, explorer_search 7) | 13 | 이동 |
| `pending_format_saves` | 7 | 0 | 1 | 이동 |
| `workspace_activity` | 4 | 0 | 1 | 이동 |
| `workspace_suspended` | 1 | 0 | 1 | 이동 |
| `deleted_documents` | 4 | 0 | 0 | 이동 |
| `resumed_save_epochs` | 7 | 0 | 0 | 이동 |
| `lsp_diagnostics` | 15 | 2 (shell 2) | 1 | 이동 |
| `editor_symbols` | 15 | 13 (commands 3, explorer_search 6, git 3, git-editor 1) | 2 | 이동 |
| `editor_folding` | 11 | 0 | 2 | 이동 |
| `editor_json` | 4 | 0 | 0 | 이동 |
| `editor_json_validation` | 3 | 0 | 0 | 이동 |
| `problem_opens` | 3 | 0 | 1 | 이동 |
| `editor_locations` | 51 | 0 | 3 | 이동 |
| `editor_documentation` | 9 | 0 | 3 | 이동 |
| `editor_completion` | 31 | 1 (commands 1) | 3 | 이동 |
| `editor_highlights` | 4 | 0 | 4 | 이동 |
| `editor_inlay_hints` | 4 | 0 | 3 | 이동 |
| `editor_code_lenses` | 6 | 6 (commands 6) | 3 | 이동 |
| `editor_selection_ranges` | 3 | 1 (commands 1) | 4 | 이동 |
| `editor_view_state` | 3 | 0 | 2 | 이동 |
| `editor_markdown` | 5 | 0 | 2 | 이동 |
| `view_state_flush` | 2 | 0 | 3 | 이동 |
| `editor_clipboard` | 7 | 0 | 0 | 이동 |
| `editor_menu_changes` | 1 | 1 (git-editor 1) | 1 | 이동 |
| `editor_terminal_writes` | 3 | 1 (terminal_agent 1) | 0 | 이동 |
| `peek_models` | 8 | 1 (shell 1) | 1 | 이동 |
| `problems` | 4 | 3 (application(AppSurfaces) 3) | 2 | 이동 |
| `editor_formatting` | 18 | 0 | 3 | 이동 |
| `editor_rename` | 6 | 0 | 4 | 이동 |
| `editor_code_actions` | 6 | 0 | 6 | 이동 |
| `editor_find` | 4 | 0 | 1 | 이동 |
| `editor_problems` | 8 | 0 | 1 | 이동 |
| `find_history` | 4 | 0 | 1 | 이동 |
| `find_appearance` | 6 | 1 (settings 1) | 1 | 이동 |
| `editor_minimap_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_diagnostic_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_overview_colors` | 2 | 1 (settings 1) | 1 | 이동 |
| `editor_problem_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_location_colors` | 2 | 1 (settings 1) | 1 | 이동 |
| `editor_documentation_colors` | 4 | 1 (settings 1) | 1 | 이동 |
| `editor_markdown_colors` | 2 | 1 (settings 1) | 1 | 이동 |
| `editor_completion_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_ai_edit_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_highlight_colors` | 5 | 1 (settings 1) | 1 | 이동 |
| `editor_code_action_colors` | 3 | 1 (settings 1) | 1 | 이동 |
| `editor_inlay_hint_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_code_lens_colors` | 1 | 1 (settings 1) | 1 | 이동 |
| `editor_sticky_scroll` | 1 | 0 | 1 | 이동 |
| `editor_syntax` | 13 | 4 (git 3, git-editor 1) | 8 | 이동 |
| `editor_keymap_targets` | 7 | 0 | 4 | 이동 |
| `banner_appearance` | 3 | 2 (settings 2) | 1 | 이동 |
| `restore_notices` | 8 | 0 | 1 | 이동 |
| `loading_file_tabs` | 7 | 0 | 3 | 이동 |
| `pending_disk_choice` | 8 | 1 (commands 1) | 3 | 이동 |
| `pending_file_observations` | 9 | 0 | 0 | 이동 |
| `observing_files` | 9 | 0 | 1 | 이동 |
| `untitled_loading` | 4 | 0 | 4 | 이동 |
| `untitled_failed` | 5 | 0 | 1 | 이동 |
| `saving_untitled` | 11 | 1 (commands 1) | 3 | 이동 |
| `missing_drafts` | 19 | 0 | 1 | 이동 |
| `saving_missing_draft` | 9 | 1 (commands 1) | 3 | 이동 |
| `loading` | 12 | 0 | 4 | 이동 |
| `failed` | 17 | 6 (commands 1, preview 5) | 1 | 이동 |
| `refused` | 5 | 5 (preview 5) | 1 | 이동 |
| `pending_dirty` | 17 | 1 (settings 1) | 0 | 이동 |
| `persistence` | 35 | 4 (shell 4) | 5 | 이동 |
| `last_edited_views` | 8 | 0 | 1 | 이동 |
| `pending_tab_close` | 39 | 4 (commands 2, preview 1, shell 1) | 4 | 이동 |
| `focused` | 2 | 0 | 2 | 이동 |
| `document_edits` | 2 | 1 (commands 1) | 0 | 이동 |
| `fold_commands` | 2 | 0 | 0 | 이동 |
| `indentation_request` | 2 | 4 (commands 4) | 0 | 루트 |
| `lsp_status_appearance` | 0 | 2 (settings 1, application(AppSurfaces) 1) | 1 | 루트 |
| `status_editor_appearance` | 0 | 4 (settings 1, application(AppSurfaces) 3) | 1 | 루트 |
| `status_chord_appearance` | 0 | 2 (settings 1, application(AppSurfaces) 1) | 1 | 루트 |
| `problems_appearance` | 1 | 2 (settings 1, application(AppSurfaces) 1) | 1 | 루트 |
| `editor` | 3 | 7 (git 3, settings 2, git-editor 1, application(AppSurfaces) 1) | 2 | 루트 |
| `editor_display_colors` | 1 | 5 (git 3, settings 1, git-editor 1) | 1 | 루트 |
| `editor_bracket_colors` | 1 | 5 (git 3, settings 1, git-editor 1) | 1 | 루트 |
| `editor_sticky_colors` | 1 | 5 (git 3, settings 1, git-editor 1) | 1 | 루트 |
| `reveals` | 2 | 4 (commands 2, explorer_search 2) | 5 | 루트 |
| `failure_log` | 55 | 35 (commands 1, explorer_search 7, git 9, preview 2, shell 5, terminal_agent 4, git-editor 1, application(AppSurfaces) 6) | 13 | 루트 (집계 반대) |

## 4. 순서·drop

- 생성자 리터럴(`new_with_overrides`): `editor_state: domains::editor::State { .. }`를 옛 자리(`preview_state` 다음)에 두고 안쪽 필드를 옛 리터럴 순서대로 적었다. 리터럴 안 `?`는 여전히 `problems`(편집기) → `explorer_icons` → `navigation_icons` 순이고, `problems`의 `tooltips.clone()`은 공용 `tooltips` 이동보다 앞이다. 옛 리터럴에서 `explorer_search_state`보다 뒤에 있다가 앞으로 당겨진 편집기 식은 `Default`·`HashMap::new()`·지역 변수 이동(`editor_sticky_scroll`, `editor_syntax`, `banner_appearance`)·`appearances.<필드>` 이동·`editor_formatting::State::new(egui.clone())`(derive Default + 컨텍스트 저장)·`Persistence::default()`(derive Default)뿐이라 부작용이 없다. 리터럴 앞 `let`으로 올릴 식은 없었다.
- drop 순서: `editor_state`는 옛 `editor_state` 자리라 `surface` → `typescript` → `save_picker` → `lsp` 순서가 옛 선언 순서와 같다. 옛 선언에서 `shell_state`·`explorer_search_state`·`commands_state`·`settings_state`·공용 필드 뒤에 있던 편집기 필드는 이제 그보다 먼저 drop된다. 이동한 타입의 `Drop`(`lsp::LspBridge`, `editor_formatting`·`editor_json`·`editor_json_validation`·`editor_code_actions`·`editor_selection_ranges`·`editor_documentation`·`editor_completion`·`editor_locations`·`editor_rename`·`editor_code_lenses`의 `Entry`/`Slot`, `problems::ScrollState`, `workspace_activity::ActivityOwner`)은 자기 취소 토큰·작업만 다루고 다른 루트 필드를 참조하지 않는다(`rg -n "impl Drop for"`). `runtime`은 맨 앞 필드라 이동 전후 모두 가장 먼저 drop된다.

## 5. 접근 치환 방법

- `application.rs`와 `domains/*.rs`·`git-editor.rs`의 `impl NativeApplication` 구간만 `self.<필드>` → `self.editor_state.<필드>`로 바꿨다. 파일 안 모든 출현이 `impl NativeApplication` 구간인 필드는 `rg`로 범위를 확인한 뒤 그 파일에서 일괄 치환했고, `AppSurfaces` 구간에 같은 이름이 있는 필드는 줄 단위로 바꾸거나(`application.rs` `problems`, `lsp` 등) editor.rs에서 일괄 치환 뒤 `AppSurfaces` 구간 출현을 원문으로 되돌렸다.
- 확인: `git diff -U0`의 hunk 시작 줄이 모두 `impl NativeApplication` 구간과 struct 선언(`NativeApplication` 필드, `AppSurfaces.editor_state` 타입, `PendingTabClose`·`PendingFormatSave` 가시성)이다. editor.rs의 `impl EditorSurfaces for AppSurfaces` 이후 1,480줄은 이동 전과 줄 수·내용이 같다(이동 전 5678~7158행 hunk 없음). settings·git·git-editor·explorer_search·preview·terminal_agent의 `AppSurfaces` 구간도 hunk가 없다.
- 메서드와 이름이 겹치는 `self.workspace_busy()`(`self.workspace_` 접두사), `self.focused_editor_source(`는 치환 대상에서 뺐다.
- 단위 테스트(`application-*-tests.rs` 42개 파일, `application.<필드>`·`scene.application().<필드>`)는 경로만 바꿨다. 기대값은 바꾸지 않았다. 파일별 필드 사용 표는 `docs/utils/2026-12-03-structure-a1-test-field-usage.mjs`(bun, 읽기 전용, 표준 출력)로 만들었고, 일괄 치환 전 각 파일에서 해당 `.필드` 출현이 모두 `application` 수신자인지 확인했다. `application-code-lenses-tests.rs`의 설정 필드 `editor_code_lens_enabled`는 접두사 치환에 걸려 원래대로 되돌렸다.
- 마지막에 `cargo fmt`로 줄바꿈만 정리했다(바뀐 파일은 직접 고친 파일뿐).

## 6. 검증

이동 전 기준(같은 worktree, 변경 전 HEAD `ab4cb524`):

- 앱 lib editor·preview 필터(seams 352행 + `--test-threads=2`, 휴지통 검사 3개 `--skip`): 654 통과, 0 실패, 813 filtered out (100.86s).

이동 후(같은 target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/structure-a1`):

| 검사 | 결과 |
| --- | --- |
| 앱 `cargo check --quiet --all-targets --locked --offline` (lib·bin·examples·단위·통합 테스트 대상 컴파일) | 통과. 앱 경고는 기존 것뿐: `editor-code-actions.rs` `is_applying`, `zen.rs` 543 `mut`, `application-inlay-hints-tests.rs` `fixture_with_emmet_peek`, `fetch_update` 사용 중단 경고 5개(`editor-schema-transport.rs`, `preview_svg.rs` 3, `preview_web_published.rs`. 이동 전 테스트 빌드에도 같은 목록), vendor 경고 |
| 앱 lib editor·preview 필터(이동 전과 같은 명령, `--test-threads=2`, 휴지통 검사 3개 `--skip`) | 654 통과, 0 실패, 813 filtered out (104.57s). 이동 전 654와 같음. 테스트 빌드 경고 목록도 이동 전과 같음(`fixture_with_emmet_peek` 줄 번호만 fmt로 287 → 292) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과. 경고는 기존 `tests/workbench.rs` 2394 `mut`와 vendor·editor crate 사용 중단 경고뿐(UI 코드는 바꾸지 않음) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과. remote-web 기존 dead code 경고뿐 |
| `cargo fmt -- --check` (앱, UI) | 둘 다 통과 |
| `git status --short` | `native/taide-remote-web`, `Cargo.toml`, `Cargo.lock` 변경 없음 |
| 앱 `cargo check --quiet --all-targets --features inspection --locked --offline` | 통과. `inspection` 기능에서만 컴파일되는 경로(`application.rs` `emmet_tests`·`sticky_definition_tests` 모듈, editor·git·commands·explorer_search·git-editor의 `cfg(feature = "inspection")` 구간)도 새 경로로 컴파일된다. 경고는 기능 없는 빌드 목록에서 `fixture_with_emmet_peek`(emmet 검사가 쓰므로)만 빠진다 |

### 6.1 재검증(이어받은 작업자, 같은 worktree·target)

앞 작업자의 미커밋 변경을 그대로 두고 아래를 다시 실행했다.

| 검사 | 결과 |
| --- | --- |
| 앱 `cargo check --quiet --all-targets --locked --offline` | 통과. 앱 경고는 6절 목록과 같음 |
| 앱 `cargo check --quiet --all-targets --features inspection --locked --offline` | 통과(위 표 마지막 행) |
| 앱 lib editor·preview 필터(6절과 같은 인자, `--test-threads=2`, 휴지통 검사 3개 `--skip`) | 654 통과, 0 실패, 813 filtered out (104.90s). 이동 전 654와 같음 |
| 앱 lib `--features inspection` `application::emmet_tests application::sticky_definition_tests`(`--test-threads=2`) | 9 통과, 0 실패, 1467 filtered out (2.45s). 이동 전 수는 기록하지 않았지만(기능 없는 이동 전 필터 밖) 기대값을 바꾸지 않은 경로 치환만 있는 파일이다 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과. 경고는 `tests/workbench.rs` 2394 `mut`와 vendor·editor crate 사용 중단 경고뿐 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과. remote-web 기존 dead code 경고뿐 |
| `cargo fmt -- --check` (앱, UI) | 둘 다 통과 |
| `git diff --stat` | `native/taide-remote-web`, `Cargo.toml`, `Cargo.lock` 없음(54개 파일, 모두 앱 `src`와 문서 2개) |
| `git diff -U0` hunk 위치 | `domains/editor.rs` hunk는 import 1줄, `State`·`Surface` 선언(230~325행), `impl NativeApplication` 두 구간(868~2147, 2149~6115) 안뿐이고 6117행 `impl EditorSurfaces for AppSurfaces` 이후는 없다. `application.rs` hunk는 `PendingTabClose`·`PendingFormatSave` 가시성, `NativeApplication` 선언, `impl NativeApplication` 구간, `AppSurfaces.editor_state` 타입 한 줄뿐이다. shell·settings·terminal_agent·git·git-editor hunk도 모두 `impl NativeApplication` 안의 경로 치환이다 |
| 생성자 평가 순서 | `git grep` 으로 HEAD 리터럴(540~763행)과 대조. `problems`(`?`, `tooltips.clone()`) → `tooltips` 이동 → `explorer_icons`(`?`) → `navigation_icons`(`?`) 순서 유지. 앞으로 당겨진 편집기 식 중 `editor_formatting::State::new`는 `Self { context, ..Default::default() }`, `Persistence`는 `#[derive(Default)]`라 부작용이 없다 |

필터 인자: `application::code_actions_tests application::code_lenses_tests application::inlay_hints_tests application::selection_ranges_tests application::context_menu_tests application::json_tests application::view_state_tests application::file_loading_tests application::missing_draft_tests application::markdown_tests application::ai_completion_tests application::ai_edit_tests application::startup_tests application::ide_selection_tests application::tab_menu_tests application::file_drop_tests application::window_state_tests application::project_rail_tests application::close_all_tests editor_ lsp file_loading preview shell_keymap command_dispatch save tab_close_batch symbol_location`(seams 352행).

실제 앱 경로: `main.rs` → `NativeApplication::new` → `new_with_secret_store` → `new_with_overrides`의 생성 리터럴이 `editor_state` 리터럴을 만들고, 모든 프레임 흐름(`poll`, `background_tick`, `show_window`의 `AppSurfaces` 생성, `finish_frame`)이 `self.editor_state.<필드>`로 같은 상태를 읽고 쓴다. 위 필터의 실제 App 검사(startup·json·markdown·file_loading 등)가 이 경로를 그대로 지난다.

실행하지 않은 검사: 필터 없는 앱 전체 테스트(메인이 병합 때 실행), 앱 통합 테스트 실행(이 절 작성 때는 대상 컴파일만 했다. seams 5.9절 끝 "경로를 고친 통합 테스트 대상"의 19개는 8.2절에서 실행했다), UI 테스트 실행(UI 코드 무변경), `string_audit`(사용자 문구 추가 없음), macOS 밖 플랫폼 빌드(이 기기에서 불가. 바꾼 파일의 `cfg(not(target_os = "macos"))` 구간은 `terminal_agent.rs` 680행 `let _ = window;` 하나이고 이동 필드를 쓰지 않는다).

## 7. 남은 범위

- 20 문서 절차 7(`background_tick`·`frame_ui`·`show_window`·`finish_frame`의 편집기 문장을 `tick_editor_*`/`show_editor_*`로 꺼내기)은 하지 않았다. 완료 기준(루트 필드·통과 수·경고)에 들지 않고, 프레임 흐름 문장이 다른 영역 문장과 섞여 있어 별도 검토가 필요하다. 꺼낼 수 있는 editor 전용 구간과 섞여서 남길 구간은 seams 2.7절 "editor(31-A1 …)" 항목에 적었다(8.3절).
- 3.2절의 공용 판정 11개(특히 `failure_log`와 상태 표시줄 모양 4개, `editor` 렌더러 설정과 색 3개)는 집계 방법에 따라 결론이 달라질 수 있다. 메인이 다르게 정하면 같은 방식(`State` 필드 추가 + `impl NativeApplication` 구간 경로 치환)으로 옮긴다.
- 병합 주의: 같은 시기의 followups-4 lane이 `domains/shell.rs`·`domains/settings.rs`를 고친다. 이 lane은 그 파일의 `impl NativeApplication` 안 경로만 바꿨다(shell 8곳, settings 16곳. 6.1절 hunk 위치 행). 다른 lane이 옮긴 필드(2.2절)를 `self.<필드>`로 새로 쓰면 병합 뒤 컴파일 오류가 나고, `self.editor_state.<필드>`(Surface 12필드는 `self.editor_state.surface.<필드>`)로 바꾸면 된다. 다른 lane이 루트에 편집기 필드를 새로 추가했으면 `State`로 옮긴다(seams 5.9절 갱신 문단).
- `AppSurfaces`의 편집기 렌더 중 요청 Vec(`banner_actions`, `changed_documents`, `load_files`, `load_untitled`, `save_missing_drafts`)과 `AppSurfaces`의 편집기 필드 약 50개의 `FrameOutput` 정리(seams 2.8 "남은 충돌 지점")는 이 작업 범위 밖이다.

## 8. 수정(structure-a1 리뷰 반영, 2026-12-03)

차단 항목은 없었다. 과대 판정 2건과 비차단 항목을 아래처럼 처리했다. 코드(`native/`)는 바꾸지 않았고 문서·`docs/utils` 스크립트만 고쳤다.

### 8.1 과대 판정 1: 20 문서 갱신 줄의 "절차 9를 끝냈습니다"

리뷰가 맞다. 절차 9는 seams 5.9절 끝의 통합 테스트 대상 19개 실행과 앱 lib 필터 `--test-threads=4`를 요구하는데, 처음 보고는 통합 테스트를 컴파일만 했고 필터는 `--test-threads=2`로 돌렸다. 처리:

- 통합 테스트 19개 대상을 실행했다(8.2절). 휴지통을 쓰는 `explorer-delete`는 목록에 없고, 19개 파일에 휴지통·GUI 실행 코드가 없는 것을 `rg -l -i "trash|NSWorkspace|eframe::run|run_native|WKWebView|wry::"`로 확인했다(걸린 파일은 `explorer-delete.rs`·`lsp-workspace-worker.rs`뿐이고 둘 다 19개 밖이다).
- `--test-threads=2`는 lane 규칙(다른 lane 동시 빌드로 CPU 부하가 커서 앱 검사는 2로 실행)을 따른 것이다. 20 문서의 `4`와 다른 점과 필터 없는 앱 전체 테스트는 병합 때 메인이 실행한다는 점을 20 문서 갱신 줄에 적었다.
- 20 문서 갱신 줄을 "절차 2~6·8을 끝냈고 절차 9는 … `--test-threads=2` …, 절차 7은 하지 않았다"로 고쳤다.

### 8.2 통합 테스트 실행

명령: `cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/structure-a1/native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/structure-a1 --no-fail-fast --test host --test projects --test lsp --test missing_draft --test untitled --test terminal-host --test disk --test save --test tabs --test persistence --test preview --test preview-animation --test preview-formats --test preview-hwp-host --test preview-hwp3-boundary --test preview-macos --test preview-pdf --test preview-presentation-host --test preview-spreadsheet-host -- --test-threads=2`

결과: 종료 코드 0. `test result: ok` 19줄(대상 19개), 합계 133 통과, 0 실패, 0 무시. 바이너리별 수(출력 순서): 2, 9, 4, 5, 3, 2, 3, 3, 4, 17, 2, 5, 2, 5, 4, 1, 2, 57, 3. `--quiet`라 바이너리 이름은 출력되지 않았다. 작업 2/4 때 seams 문서에 적힌 122개보다 많다. 이 lane은 `tests/` 파일을 바꾸지 않았으므로(`git status`에 `tests/` 없음) 그 뒤 다른 작업이 더한 검사로 본다. 이 대상의 이동 전 실행 수는 기록하지 않았다. 경고는 기존 목록(vendor 경고, `fetch_update` 사용 중단 5개, `editor-code-actions.rs` `is_applying`)과 기존 링커 정보 메시지 `__eh_frame section too large`(이전 QA 문서 여러 곳에 같은 메시지)뿐이다. `preview-pdf`의 "CoreGraphics PDF has logged an error"는 손상 PDF 검사가 내는 시스템 로그다.

### 8.3 과대 판정 2와 비차단 항목

- idStatus: `31-A1`을 `done (절차 7 제외)`로 낮췄다. 공용 목록 밖 11개는 메인 채택 결정 2의 집계로 남긴 것이고 3.2·3.4절에 근거가 있다.
- 사용처 표(메인 결정 2 "후보 필드마다 표로"): 3.4절에 후보 83개 전체 표를 넣었다. 생성 스크립트 `docs/utils/2026-12-03-structure-a1-field-usage-table.mjs`. 3.3절의 "나머지 이동 필드 … 60여 회·40여 회" 어림 문장은 3.4절을 가리키도록 바꿨다(`lsp` 57 대 8, `persistence` 35 대 4).
- 절차 7 기록: seams 2.7절 끝에 "editor(31-A1 …)" 항목을 추가했다. editor 문장만 연속돼 꺼낼 수 있는 구간 5곳(`background_tick` 언어 기능 tick 묶음·`workspace_suspended` 재등록·`flush_observations`/`flush_persistence`, `frame_ui`의 view state·markdown 준비, `show_window`의 요청 소비 루프)과 다른 영역 문장과 섞여 남긴 구간을 줄 번호와 이유로 적었다. 2.8절 "남은 충돌 지점" 끝에 첫 항목(editor 상태)이 끝났다는 갱신 한 줄, 5.9절 갱신 문단에 2.7절 참조를 더했다.
- seams 2.1절 표의 상충 행: 옛 행 이름 "editor (미이동, 5.9절)"을 "editor (31-A1 이전 후보 목록, 5.9절. 결과는 아래 완료 행)"으로 바꿨다. 새 완료 행이 "위 행에서 … 뺀 것"으로 옛 행을 가리키므로 지우지 않았다. editor 영역 행이라 다른 lane과 겹칠 가능성은 낮다.
- `docs/utils/2026-12-03-structure-a1-test-field-usage.mjs`의 절대 경로 상수를 `join(import.meta.dir, "../../native/taide-native-app/src")`로 바꿨다. 실행해 경로가 풀리는 것을 확인했다(이동 뒤라 출력은 비어 있는 것이 기대값).
- 나머지 비차단 항목(동작 동일성 diff, 생성자 평가 순서, drop 순서, 접근 치환 범위, 루트 38개 수, `failure_log` 경계 판정, 병합 충돌 후보)은 리뷰가 확인만 한 항목이라 바꾼 것이 없다.

### 8.4 수정 절 검증

| 검사 | 결과 |
| --- | --- |
| 통합 테스트 19개 대상(8.2절) | 133 통과, 0 실패 |
| `bun docs/utils/2026-12-03-structure-a1-field-usage-table.mjs` | 85줄 표 출력(머리 2 + 이동 72 + 루트 11). 3.2·3.3절 값과 일치, impl 밖 출현 0, "집계 반대"는 `failure_log` 하나 |
| `bun docs/utils/2026-12-03-structure-a1-test-field-usage.mjs` | 오류 없이 종료, 출력 없음 |
| `git status --short` | 코드 파일 변경 목록은 수정 전과 같고 문서 3개(20 문서, seams, 이 QA)와 `docs/utils` 스크립트 2개만 이번에 바뀜 |

앱 lib 필터와 `cargo check`·`fmt`는 코드가 바뀌지 않아 6.1절 결과를 그대로 쓴다.
