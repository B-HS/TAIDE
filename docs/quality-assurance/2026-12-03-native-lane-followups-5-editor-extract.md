# followups-5 lane 4/4: editor-extract (31-A1 절차 7)

- 대상 ID: 31-A1 절차 7(`docs/handoff/native-completion/20-gates-31-33.md` 31-A1 절). 기능표 행 변경 없음(구조만 바꾼 묶음).
- worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-5`(브랜치 `lane/followups-5`, 기준 `326d9e91`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5`.
- 앞 묶음(shell-settings, terminal-fonts, completion-tab)의 미커밋 변경은 그대로 두었다. 이 묶음이 고친 소스는 `native/taide-native-app/src/application.rs`와 `native/taide-native-app/src/domains/editor.rs` 두 파일이고, 둘 다 앞 묶음이 고치지 않은 파일이다.

## 1. 근거

대상과 남길 구간은 `docs/research/2026-10-28-native-lane-seams.md` 2.7절 editor(31-A1) 항목이다. 줄 번호는 clippy-native 병합 뒤 달라져 문장으로 다시 찾았다. 이름·서명은 1.1절의 `tick_<영역>_*`/`show_<영역>_*` 형식과 다른 영역 선례(`tick_explorer_search_clipboards(&snapshot)`, `tick_terminal_agent_views(&snapshot)`, `tick_git_title_branches(context, ..)`, `load_preview_requests(context, output)`)를 따랐다. 원본 TS 동작 대조 대상이 아닌 구조 정리이므로 새 실패 검사는 만들지 않았고, 이동 전후 같은 검사의 통과 수로 동작 보존을 확인했다.

## 2. 꺼낸 구간(같은 자리에서 한 줄 호출)

| 원래 위치 | 새 메서드(`domains/editor.rs`, `pub(crate)`) | 비고 |
| --- | --- | --- |
| `background_tick`의 `reconcile_builtin_json`부터 code action `poll` 블록 끝까지 | `tick_editor_language_features(&mut self, context: &egui::Context)` | 오류 보고는 공용 `toasts` 그대로 |
| `background_tick`의 `if !self.workspace_busy() { workspace_activity = None; workspace_suspended 재등록 }` | `tick_editor_suspended_documents(&mut self)` | 조건까지 통째로 옮김 |
| `background_tick` 끝의 `if !self.workspace_busy() { flush_observations; flush_persistence }` | `tick_editor_persistence(&mut self, context)` | 조건까지 통째로 옮김 |
| `frame_ui`의 `editor_view_state.begin_frame`·`editor_markdown.reconcile` | `tick_editor_frame(&mut self, context, snapshot: &ShellSnapshot)` | 바로 앞 terminal_agent `editor_ide_selection.begin_frame`, 바로 뒤 `tick_explorer_search_clipboards` 그대로 |
| `show_window`의 `let now`와 `changed_documents`·`load_untitled`·`save_missing_drafts`·`load_files` 소비 루프 | `show_editor_requests(&mut self, context, frame: &eframe::Frame, changed_documents, load_untitled, save_missing_drafts, load_files)` | 지역 값 4개를 값으로 넘김. 원래 루프도 `for .. in` 으로 값을 소비했으므로 소유·drop 시점이 같다(호출 안에서 모두 소비). `now`는 이 루프에서만 쓰였다 |

실행 순서: 새 호출 줄은 옛 첫 문장 자리에 있고 그 앞뒤 문장(`breadcrumbs.reconcile` → 호출 → `chord_status`, `tick_shell_system_usage` → 호출 → `fulfill_view_states`, `tick_git_title_branches` 블록 → 호출 → 함수 끝, `editor_ide_selection.begin_frame` → 호출 → `tick_explorer_search_clipboards`, `intents.extend(..)` → 호출 → `load_preview_requests`)은 바뀌지 않았다. 빌림: 옛 문장은 모두 `&mut self` 메서드 안 문장이었고 새 메서드도 `&mut self`를 받으며, 호출 시점에 살아 있는 지역 빌림은 `snapshot`(`Arc` 읽기)·`context`(clone한 값)·`frame`(`&mut` → `&` 재대여)뿐이다. `AppSurfaces`의 `&mut changed_documents` 등 빌림은 이 지점 전에 끝난다(컴파일러 확인).

## 3. 남긴 구간과 이유

- seams 2.7절 editor(31-A1) 항목의 "다른 영역 문장과 섞여 남긴 구간" 목록 전체(settings else 분기 안 `editor_syntax`, reconcile 순서, 재연결 블록의 editor 문장, 글꼴 크기의 `editor.appearance`, `show_window`의 `editor_menu_changes` take·`new_focus`·`is_enabled`·`editor_keymap_targets.retain`·terminal keymap의 editor 닫힘 함수·`lsp_summary`·`focused = new_focus`, `close`·`exit_application`의 editor 정리 묶음): 이유는 그 항목 그대로다.
- `background_tick`의 `self.fulfill_view_states()`, `finish_frame`의 `self.flush_persistence(context)`·`self.fulfill_view_states()`, `show_overlays`의 `self.tab_close_dialog(context, frame)`: 이미 editor 메서드 한 줄이다. `finish_frame`에서는 두 호출 사이에 preview `show_preview_web_views`와 toast 표시·`run_toast_actions`가 있어 감쌀 연속 구간이 없다.
- 렌더 중 요청 Vec를 editor `FrameOutput`으로 묶는 정리(seams 2.8절 남은 항목)는 하지 않았다. `AppSurfaces` 필드와 렌더 코드를 바꿔야 해 이 묶음의 "옮긴 문장 외 변경 없음" 범위를 넘는다.
- seams 2.7절에 위 내용을 갱신 줄로 덧붙였다.

## 4. 단어 단위 diff 확인

명령(worktree에서): `git diff --word-diff=plain --word-diff-regex=[^[:space:]]+ -- native/taide-native-app/src/application.rs native/taide-native-app/src/domains/editor.rs`. `--stat`: application.rs 12 추가·121 삭제, editor.rs 144 추가·0 삭제.

- application.rs: 삭제 단어 묶음 5개는 2절의 옛 문장이고, 추가 단어는 호출 5줄(`self.tick_editor_language_features(context);`, `self.tick_editor_suspended_documents();`, `self.tick_editor_persistence(context);`, `self.tick_editor_frame(&context, &snapshot);`, `self.show_editor_requests(&context, frame, changed_documents, load_untitled, save_missing_drafts, load_files);`)뿐이다.
- editor.rs: 추가만 있고 기존 줄 변경은 없다. 추가된 본문 단어는 삭제된 단어와 같고, 다른 점은 (1) 메서드 서명·닫는 괄호, (2) `domains::editor::Command::OpenUntitled`·`domains::editor::Command::OpenDocument` → `Command::OpenUntitled`·`Command::OpenDocument`(seams 2.8절의 영역 파일 경로 규칙, 같은 타입), 경로가 짧아져 rustfmt가 두 `submit(..)` 호출을 한 줄로 합침, (3) `tick_editor_frame` 안 `reconcile(&context, ..)` → `reconcile(context, ..)`(인자가 이미 `&egui::Context`) 세 가지다.
- 문자열 리터럴·검사 파일·기대값 변경 없음. 검사 파일의 `application.<필드>` 접근은 손대지 않았다(`tests/`·`*-tests.rs` 미변경).
- 처음 `git -C <worktree> diff ..` 형태는 실행 환경 권한에서 거절돼, 같은 명령을 worktree 작업 디렉터리에서 `git diff ..`로 실행했다(읽기 전용).

## 5. 검증

모든 cargo 명령은 `--manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5`.

| 검사 | 결과 |
| --- | --- |
| 이동 전 앱 lib editor·preview 필터(structure-a1 QA 6절 필터 인자, `--quiet --lib -- --test-threads=2`, 휴지통 검사 3개 `--skip`) | 658 통과, 0 실패, 826 filtered out (106.04s). structure-a1 때 654보다 많은 것은 그 뒤 병합된 검사 때문이다 |
| 이동 전 통합 테스트 19개 대상(structure-a1 QA 8.2절과 같은 `--test` 목록, `--no-fail-fast -- --test-threads=2`) | 19개 모두 `ok`, 134 통과(2, 9, 4, 5, 3, 2, 3, 3, 4, 17, 2, 5, 2, 5, 4, 2, 2, 57, 3) |
| 1번 구간 이동 직후 `cargo check --quiet --all-targets` | 통과, 앱 경고 0(vendor 경고만) |
| 2~5번 구간 이동 뒤 `cargo check --quiet --all-targets --message-format short` | 통과, 앱 경고 0(vendor 경고만) |
| `cargo fmt -- --check` | 통과 |
| 이동 뒤 앱 lib 필터(같은 명령) | 658 통과, 0 실패, 826 filtered out (101.95s). 경고 20줄이 이동 전 출력과 같음(vendor·linker `__eh_frame` 정보뿐) |
| 이동 뒤 통합 테스트 19개 대상(같은 명령) | 19개 모두 `ok`, 134 통과, 바이너리별 수 같음. 경고는 vendor·linker 정보뿐 |
| `cargo clippy --quiet --all-targets --no-deps -- -D warnings` | 종료 0 |
| `cargo clippy --quiet --all-targets --no-deps --features inspection -- -D warnings` | 종료 0 |

이동 전 기준 측정 방법: 앱 lib 필터는 소스를 고치기 전에 컴파일·실행했다. 통합 테스트 기준은 1번 구간을 옮긴 뒤 측정 전이 빠진 것을 알고 `application.rs`를 원문으로 되돌린 상태에서 실행했다. 그때 `editor.rs`에는 호출되지 않는 `tick_editor_language_features`가 있어 그 빌드에만 `dead_code` 경고 1개가 있었고, 동작 코드(`application.rs`)는 원문과 같았다. 이후 다시 옮겼다.

실행하지 않은 것: 필터 없는 앱 전체 테스트와 `--test-threads=4`(병합 때 메인), UI crate·remote-web 검사(UI·taide-model·remote-web 미변경), 구간마다 따로 한 `cargo check`(1번 뒤 1회, 2~5번은 모아서 1회).

## 6. 남은 범위

- seams 2.7절 editor(31-A1) 항목의 "섞여 남긴 구간"과 editor `FrameOutput` 정리(2.8절). 영역 순서 자체가 뜻을 가지므로 구조 정리 lane이 순서 변경 검토와 함께 다룬다.
- 기능표 변경 없음.
