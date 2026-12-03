# audit-misc lane 묶음 2/2: git-editor 재감사 행 보강

> 작성일: 2026-12-03 · lane `audit-misc`(worktree `TAIDE-lanes/audit-misc`, 브랜치 `lane/audit-misc`, 기준 커밋 `70048a0a`, 묶음 1/2 `explorer-preview`의 미커밋 변경 위에서 이어 작업) · 근거: 재감사 `2026-12-03-native-gate-b1-matrix-audit.md`·`.json`(행별 implementation·reach·tests·reason), 영역 문서 `docs/handoff/native-completion/11-remaining-editor-preview.md`·`14-remaining-git.md`, 규칙 `04-rules-and-conventions.md`

## 1. 대상 행과 결과

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 기능표 |
| --- | --- | --- | --- | --- |
| git-39 | weak | 검사 추가 | `실제_app_개명_diff_탭은_before_path의_원래_경로_blob을_원본으로_읽고_그_경로의_파일_변경에_다시_읽는다`(src/application-git-diff-tests.rs) | complete |
| git-40 | note-mismatch | 비고 수정 | 기존 UI `tests/diff-view.rs`, 실제 App `application-git-diff-tests.rs`·`application-git-claude-history-tests.rs`(비고에 적힌 이름 그대로 실재) | complete 유지 |
| git-55 | weak | 검사 추가 | `실제_app_파일_편집기의_monaco_file_history_명령과_우클릭_file_history는_그_창에_그_파일의_이력을_연다`(src/application-git-editor-tests.rs) | complete |
| git-63 | note-mismatch | 비고 수정 | 기존 `실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다`, `실제_app_충돌_비교_대화상자의_숨긴_영역_막대는_가상_문서의_내장_json_심볼로_breadcrumb를_그린다`(src/application-git-editor-tests.rs) | complete 유지 |
| editor-6 | weak | 구현 수정 + 검사 추가 | `편집기_기본_색은_원본_monaco_theme_매핑의_토큰에서_읽는다`(UI src/presentation-tests.rs), `커서가_놓인_문서_줄의_번호는_활성_색이고_선택은_포커스를_잃으면_비활성_선택_색으로_그린다`(UI tests/editor-display.rs), 기존 `native_presentation_refresh는_정본_appearance와_설정시스템경계를_보존한다`(app src/presentation-refresh.rs) | complete |
| editor-25 | weak | 구현 수정 + 검사 추가 | `redo_단축키는_host_os의_monaco_keybinding으로_되돌린_입력을_되살린다`(UI tests/editor_surface.rs), 기존 `연속_입력은_한_번의_undo로_되돌리고_커서_이동은_undo_단위를_나눈다`(같은 파일), `편집_항목은_요청_명령이나_원래_단축키_입력으로_포커스_입력에_전달된다`(app src/app-menu-tests.rs) | complete |
| editor-61 | weak | 검사 추가 | `실제_자동_저장은_지연이_0이면_쓰지_않고_지연을_주면_마지막_편집에서_그_시간이_지난_뒤_디스크에_쓰고_dirty를_지운다`(새 파일 src/application-editor-auto-save-tests.rs), 기존 `문서별_지연은_재편집_저장중_편집_stale_reply와_실패를_결정적으로_구별한다`(tests/persistence.rs) | complete |
| editor-73 | note-mismatch | 비고 수정 | 기존 `실제_app_파일_편집기는_gutter_막대와_blame_footer_overlay를_원본대로_그린다`, `실제_app_gutter_누름은_hunk_discard_대화상자를_열고_편집기_메뉴는_선택_줄과_커서_hunk를_stage한다`(src/application-git-editor-tests.rs) | complete 유지 |

## 2. 행별 원본 근거와 구현·검사

### git-39 Diff 탭(rev 없음)의 rename beforePath

- 원본: `src/widgets/diff-pane/diff-pane.tsx` 34-59행(`gitDiffFileQueryOptions({ projectId, path, mode: staged ? 'indexVsHead' : 'workdirVsIndex', beforePath })`), `src/features/git/git-change-group.tsx` 42행(`beforePath: row.origAbsPath`), 공용 백엔드 `crates/taide-git/src/service.rs` `diff_file`(300-344행, `before_path`는 원본 쪽만, 수정 쪽은 항상 `path`).
- native 경로: Git 패널 행 `git-scm.rs` `row_intent`(601행 `before_path: row.orig_abs_path`) → `Intent::OpenChanges` → `TabKind::Diff { before_path }`(`domains/git.rs` 2035-2061행) → `Key::Diff { path, staged, before_path }` → `git_diff_file(.., before_path)`(405-424행). `Key::follows_worktree`는 `before_path`의 fs 변경에도 다시 읽습니다(`git-cache.rs` 353-360행).
- 새 실제 App 검사: 커밋된 `old.txt`를 디스크에서 `new.txt`로 옮기고 고친 저장소에서 `TabKind::Diff { path: new, staged: false, before_path: Some(old) }`를 열면 캐시의 원본이 원래 경로의 index blob(`kappa\nlambda\nmu\n`), 수정이 작업 트리(`kappa\nLAMBDA\nmu\n`), hunk 1개, 두 편집기·가상 문서 2개. `old.txt` 경로의 `FsChanged`(Removed)를 보내면 그 키의 `fetched_at`이 바뀝니다(다시 읽음). `git add -A` 뒤 staged 탭은 원본이 원래 경로의 HEAD blob, 수정이 index blob입니다. 원경로를 주지 않으면 원본이 비는 것은 crate 검사 `스테이지된_개명의_diff는_원경로를_주면_head_blob을_원본으로_쓴다`가 이미 단언합니다.
- 원본과 같은 한계(재현하지 않고 기록만): 공용 백엔드 `collect_status_rows`는 git2 `StatusEntry::path()`가 old 경로를 돌려줘 rename 행의 `orig_abs_path`가 항상 비어 있습니다(`2026-11-02-native-lane-git-g1-base.md` 4절, git2 0.21 `status.rs` 320-329행). 원본 TS도 같은 백엔드라 Git 패널에서 실제로 `beforePath`가 채워지는 경로는 원본·native 모두 없습니다. 그래서 검사는 패널 행 클릭 대신 그 행이 만드는 것과 같은 탭 종류를 직접 열었습니다.

### git-40 Diff 렌더(비고 수정)

- 비고의 "영역 문서 3.3.8의 원본 차이(전구 메뉴·편집기 사이 그림자·diff 안 sticky scroll)는 … 범위 결정 대기", "사용자가 3.3.8을 범위에 넣으면 이 행은 partial로 돌아갑니다(결정 요청 중)"는 낡았습니다. 세 항목은 2026-11-30에 git-66·67·68 행으로 등록되어 complete입니다(`2026-11-30-native-lane-misc-decisions-diff-extras.md`). 그 문장을 지금 사실로 바꿨습니다. 비고가 인용한 검사 이름(`overview_ruler는_…`, `실제_app_diff_탭은_바뀐_글자만_…` 등)과 `SurfaceExtras`·`editor_overview::paint_zones`는 실재함을 확인했습니다. "전체 29" 같은 당시 검사 수는 기록 시점 값으로 두었습니다(지금 `tests/diff-view.rs`는 43개). 코드 변경 없음.

### git-55 파일 히스토리 진입점(편집기 우클릭·monaco 명령)

- 원본: `src/widgets/editor-pane/use-editor-git-gutter-and-conflicts.ts` 303-313행(`addAction({ id: 'taide.openFileHistory', label: t('git.fileHistory'), contextMenuGroupId: '9_git', contextMenuOrder: 3, run: () => requestOpenFileHistory(path) })`), `src/entities/git/git.commands.ts` 40-45행(`git.openFileHistory` → `run-monaco-action`).
- native 경로: 편집기 메뉴 `Action::Command("taide.openFileHistory")` → `domains/editor.rs` 4108-4120행 → `run_git_editor_command(GitRun::OpenFileHistory, source, viewport)`(`git-editor.rs` 337-359행) → `histories.open(viewport, project, path)`. 명령 `monaco.taide.openFileHistory`(키 재지정·팔레트 공통 `intent_with_editor`)는 `shell_keymap.rs` 261-271행에서 활성 파일 탭의 `Intent::OpenFileHistory`.
- 새 실제 App 검사: 두 커밋이 있는 `a.txt` 편집기에서 `monaco.taide.openFileHistory`를 실행하면 주 창의 이력 dialog가 그 파일 경로로 열리고 두 커밋 요약을 그립니다. Escape로 닫은 뒤(닫기 버튼 자동 focus의 tooltip이 있으면 첫 Escape가 tooltip을 닫는 기존 검사와 같은 절차) 편집기 우클릭 메뉴(Shift+F10)의 `git.fileHistory` 항목을 고르면 같은 dialog가 다시 그 경로로 열립니다. 메뉴 구성·순서는 기존 UI `tests/editor-context-menu.rs`, 탭 메뉴·탐색기 메뉴·`git.openFileHistory` 세 경로는 기존 `실제_app_파일_이력은_명령_탭_메뉴로_열리고_항목을_inline_diff로_보여준다`.
- 검사 작성 중 한 번 실패: 처음에는 Escape 뒤 6프레임씩 두 번 기다렸는데 닫히지 않았습니다. 기존 검사처럼 Escape 뒤 tooltip이 사라질 때까지 기다리고 다시 Escape를 보내도록 바꿔 통과했습니다(구현 변경 없음, 기대값 변경 없음).

### git-63 충돌 비교 대화상자(비고 수정)

- 비고의 "이 표면의 `.json` App 검사는 없습니다"는 틀렸습니다. `실제_app_충돌_비교_대화상자의_숨긴_영역_막대는_가상_문서의_내장_json_심볼로_breadcrumb를_그린다`가 `data.json` 충돌 비교 대화상자를 실제 App에서 검사합니다. owner 설명도 지금 코드(`git-editor.rs` 377-387행: 첫 Compare에 `TabId::new()`, 다시 누르면 이전 owner 재사용, 누를 때마다 `refetch`)에 맞췄습니다. 코드 변경 없음.

### editor-6 편집기 기본 색

- 원본: `src/shared/lib/monaco/theme.ts` 8-17행 `MONACO_COLOR_SOURCE_EDITOR_CORE`: `editor.background`←`editor.background`, `editor.foreground`←`editor.foreground`, `editor.lineHighlightBackground`←`editor.lineHighlight`, `editorCursor.foreground`←`editor.cursor`, `editor.selectionBackground`←`editor.selection`, `editor.inactiveSelectionBackground`←`editor.inactiveSelection`, `editorLineNumber.foreground`←`editor.lineNumber`, `editorLineNumber.activeForeground`←`editor.lineNumberActive`. Monaco 적용: `lineNumbers.css` 27-33행(주 커서의 모델 줄은 `.active-line-number`로 활성 색, `lineNumbers.js` 144-157행), `selections.css` 14-20행(`.focused .selected-text`만 선택 색, 아니면 비활성 선택 색), `focused` 클래스는 편집 입력 focus(`view.js` 337행).
- 검사 중 찾은 native 차이와 수정: native는 모든 줄 번호를 `editor.lineNumber`로, 선택을 포커스와 무관하게 `editor.selection`으로 그렸습니다. 두 토큰은 47개 내장 테마 모두와 테마 필수 토큰 목록(`crates/taide-theme/src/service.rs` 137-156행)에 있습니다.
    - `taide-native-ui/src/editor-display.rs` `EditorDisplayColors`에 `inactive_selection`·`active_line_number`를 추가하고 `presentation::editor_display_colors`가 `editor.inactiveSelection`·`editor.lineNumberActive`를 읽습니다. `EditorAppearance`는 remote-web 검사가 literal로 만드는 구조체라 건드리지 않았습니다(04 문서 3절 구조 규칙).
    - `editor-paint.rs` `Layers`에 `selection`·`active_line_number`를 두고, `editor_surface.rs`가 표시 색이 있을 때 `focused && ui.is_enabled()`(캐럿을 그리는 조건과 같음)면 선택 색, 아니면 비활성 선택 색을 고르며 활성 줄 번호 색을 넘깁니다. `editor-gutter.rs` `paint_row`는 받은 줄 번호 색으로 그리고, 주 커서의 문서 줄(`Carets.primary_line`)이면 활성 색입니다.
    - 표시 색이 없는 표면(UI 하네스 기본, remote-web, 표시 색을 넘기지 않는 보조 편집기)과 sticky scroll 줄은 예전 색 그대로입니다.
    - 실제 앱 경로: 파일 편집기 `domains/editor.rs` 6306행과 diff 편집기 `domains/git.rs` 1280행이 `options.colors = Some(..)`를 넘깁니다.
- 새 검사: UI 단위 검사는 11개 토큰에 서로 다른 색을 준 합성 테마로 `editor_appearance`의 배경·전경·선택·커서·현재 줄·줄 번호와 `editor_display_colors`의 비활성 선택·활성 줄 번호가 원본 매핑의 토큰 색인지 단언합니다(토큰을 바꿔 읽으면 실패). UI 하네스 검사는 `one\ntwo\nthree`에서 2번째 줄을 선택했을 때 줄 번호 2만 활성 색, 포커스가 있으면 선택 사각형이 선택 색 1개, 포커스를 잃으면 비활성 선택 색 1개, 커서를 3번째 줄로 옮기면 3만 활성 색인지 단언합니다. 내장 테마 전체로 `Appearances::new`가 성공하는지는 기존 `native_presentation_refresh는_정본_appearance와_설정시스템경계를_보존한다`.
- 남은 것(검사 대상 밖): 실제 창의 픽셀 색은 사용자 실기입니다. Monaco의 선택 모서리 3px 둥글림, 현재 줄 강조가 선택이 있으면 본문에서 빠지는 규칙(`currentLineHighlight.js` 146-153행)은 이 행의 색 매핑 밖(editor-9 등 다른 행)이라 고치지 않았습니다.

### editor-25 undo/redo

- 원본: Monaco 기본 `editorExtensions.js` 436-444행 `RedoCommand`(`primary: CtrlCmd+Y`, `secondary: CtrlCmd+Shift+Z`, `mac: { primary: CtrlCmd+Shift+Z }` → mac은 Cmd+Shift+Z만), Undo는 `CtrlCmd+Z`. 기능표 '원본' 열의 `monaco-actions.ts:79-80`은 `cursorRedo`·`cursorUndo` 목록 줄이라 이 행의 근거로는 Monaco 기본 명령을 봤습니다.
- 검사 중 찾은 native 차이와 수정: `editor_surface.rs` `command_action`이 OS와 무관하게 Cmd/Ctrl+Y를 redo로 받았습니다. mac에서 Cmd+Y는 원본에서 redo가 아니므로 `command_action(key, modifiers, is_mac)`로 바꿔 mac이 아닐 때만 Y를 redo로 받습니다.
- 새 검사: mac(Cmd)과 Windows(Ctrl)에서 입력 → Z undo → Shift+Z redo → Z undo → Y(mac은 무동작, Windows는 redo) → Shift+Z redo를 단언합니다.

### editor-61 자동 저장

- 원본: `src/widgets/editor-pane/editor-pane.tsx` 140행(`autoSaveDelayMs: settings?.autoSaveDelayMs`), `use-editor-file-persistence.ts` 296-303행(편집마다 타이머를 지우고 `autoSaveDelayMs ?? 0 > 0`이며 저장 중이 아니면 그 지연 뒤 `handleSave('auto')`), 576-578행(0 이하로 바뀌면 대기 타이머 해제). 공용 설정 기본값 `auto_save_delay_ms: 0`(`crates/taide-model/src/settings.rs` 539행).
- native 경로: `application.rs` 2209-2216행 편집 문서마다 `auto_save_delay` → `Persistence::changed`(재편집 때 `save_due`를 다시 잡음) → `flush_persistence`(`domains/editor.rs` 5315-5364행) `persistence.due` → `Command::AutoSave` → 디스크 기록·`save_finished`.
- 새 실제 App 검사(새 파일, `domains/editor.rs` 끝 검사 목록에 선언): 기본 설정(0)에서 입력하면 dirty가 되고 1.5초 지연의 두 배를 기다려도 디스크는 그대로입니다. 설정을 1500ms로 바꾸고 다시 입력하면 디스크가 편집 내용이 되고, 그 시점이 입력 프레임 직전 시각에서 1500ms 이상 지난 뒤이며, 이어서 탭 dirty가 풀립니다. 시각 단언은 타이머가 입력 프레임 안에서 잡히므로 부하와 관계없이 결정적입니다.
- 재편집으로 지연이 다시 잡히는 규칙과 저장 중 편집·실패 구분은 기존 상태 기계 검사 `문서별_지연은_재편집_저장중_편집_stale_reply와_실패를_결정적으로_구별한다`(tests/persistence.rs)가 덮습니다. 실시간 debounce를 App에서 다시 재지는 않았습니다(부하에 따라 흔들릴 수 있는 시간 경쟁).

### editor-73 Git gutter·hunk 되돌리기·선택 stage(비고 수정)

- 비고의 `show_git_editor`는 지금 코드에 없습니다. 실제 이름은 `State::editor_layers`(`git-editor.rs` 71행)와 `AppSurfaces::paint_git_editor`(501행)·`apply_git_editor`(631행)이고, `domains/editor.rs` `show_mounted_document`(6191행)에서 부릅니다. 근거 검사 이름 두 개를 비고에 적었습니다. 코드 변경 없음.

## 3. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-misc`입니다. UI는 `native/taide-native-ui`(`--features native-host,inspection`), 앱은 `native/taide-native-app`입니다. LSP mock 실행 파일은 묶음 1/2에서 만든 것을 그대로 썼습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --quiet ... --test editor_surface --test editor-display -- --test-threads=2 redo_단축키는 커서가_놓인_문서_줄의_번호는` | 처음 검사 도우미 컴파일 오류(`Color32`는 `Ord`가 아님, 정렬 키를 줄 번호 문자열로 바꿈) → 2 통과 |
| UI `cargo test --quiet ... --lib -- --test-threads=2 편집기_기본_색은` | 1 통과 |
| 앱 `cargo test --quiet ... --lib -- --test-threads=2 실제_app_개명_diff_탭은 실제_app_파일_편집기의_monaco_file_history 실제_자동_저장은 native_presentation_refresh는_정본_appearance` | 3 통과·1 실패(git-55 검사의 Escape 절차, 2절) → 검사 절차 수정 뒤 단독 1 통과 |
| UI `cargo test --quiet ... --no-fail-fast -- --test-threads=2 --skip snippet_` | 891 통과, 1 실패: `tests/snippet-parser.rs` `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`(worktree에 `node_modules`가 없어 bun oracle이 원본을 못 찾음, 이 묶음 변경과 무관, 메인 게이트에서 실행) |
| 앱 `cargo test --quiet ... --lib -- --test-threads=2 domains::git:: domains::editor:: git_ presentation persistence save editor_ app_menu --skip <휴지통 검사 3개>` | 631 통과, 0 실패 |
| `cargo fmt --manifest-path <UI·앱>/Cargo.toml -- --check` | 새 코드 두 곳만 차이 → `cargo fmt` 적용 뒤 `git status`로 이 묶음과 묶음 1/2 파일만 바뀐 것 확인 |
| UI `cargo check --quiet ... --all-targets` | 통과(기존 경고만: vendor, `tests/workbench.rs` unused mut) |
| 앱 `cargo check --quiet ... --all-targets` | 통과(기존 경고만: vendor, `zen.rs` unused mut, `is_applying`, `fixture_with_emmet_peek`) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(기존 dead code 경고만) |
| fmt 뒤 앱 `... --lib -- --test-threads=2 실제_app_개명_diff_탭은 실제_app_파일_편집기의_monaco_file_history 실제_자동_저장은 native_presentation_refresh는_정본_appearance 실제_app_파일_이력은_명령_탭_메뉴로 실제_app_충돌_비교_대화상자의 실제_app_gutter_누름은` | 7 통과 |
| fmt 뒤 UI `... --lib --test editor_surface --test editor-display --test editor-sticky-scroll --test diff-view -- --test-threads=2` | 386·89·46·18·43 통과 |

- 사용자 문구를 새로 넣지 않아 `string_audit`는 돌리지 않았습니다. `taide-model`·editor crate는 바꾸지 않았습니다.
- 휴지통 검사 3개와 `tests/explorer-delete.rs`는 실행하지 않았습니다.

## 4. 남은 범위와 원본과 다른 점

1. git-39: 공용 백엔드가 rename 행에 원래 경로를 주지 않는 것은 원본과 같은 한계라 고치지 않았습니다. 백엔드를 고치면 원본 TS 화면도 바뀌므로(공유 crate) 범위 밖입니다.
2. editor-6: sticky scroll 줄 번호는 활성 색을 쓰지 않고 예전처럼 `editor.lineNumber`입니다. 표시 색을 넘기지 않는 보조 편집기(설정 JSON 등)도 예전 색입니다. (5절에서 정정: sticky scroll은 원본과 같고, 표시 색을 넘기지 않는 제품 편집기는 찾지 못했습니다.)
3. 실행하지 못한 실패 먼저 확인: 04 문서 1.3절(구현을 임시로 되돌리는 편집 금지)에 따라 editor-6·editor-25 수정 전 코드로 새 검사를 돌리지 않았습니다. 수정 전 코드는 정적으로 줄 번호를 모두 `muted`, 선택을 항상 `appearance.selection`, mac Cmd+Y를 redo로 처리했으므로 새 검사의 해당 단언이 실패했을 것입니다. git-39·git-55·editor-61 새 검사는 구현을 바꾸지 않은 검사 추가입니다.
4. 사용자 실기로만 볼 수 있는 것: 실제 창의 색·픽셀, 실제 OS 키 입력.
5. 작업 기록: 초기 cargo 실행 두 번은 출력을 줄이려고 파이프(`| tail`, `| grep`)를 붙였습니다(lane 셸 규칙 위반, 읽기 전용 출력 필터라 파일·저장소 변경은 없음). 3절 첫 줄(UI 새 검사 2개)의 결과가 그 실행에서 본 것이고, 같은 검사는 뒤의 파이프 없는 UI 전체 실행과 fmt 뒤 실행에서 다시 통과했습니다. 나머지 명령은 모두 한 줄 단일 명령입니다.
6. 범위 밖 수정 최소화: editor-6 수정은 UI crate 공용 그리기(`editor_surface.rs`·`editor-paint.rs`·`editor-gutter.rs`·`editor-sticky-scroll.rs`·`editor-display.rs`·`presentation.rs`)를 건드립니다. 표시 색이 있을 때만 동작이 바뀌고, 없는 경로(remote-web 포함)는 같은 색을 넘기도록 해 예전과 같습니다.

## 5. 리뷰 수정(2026-12-03, audit-misc lane 리뷰 반영)

리뷰의 이 묶음 지적은 editor-6 과대 판정("편집기 기본 색 전체가 아니라 주 문서·diff 편집기 경로 기준", "sticky scroll 줄 번호와 표시 색을 넘기지 않는 편집기는 예전 색")입니다. 코드 변경 없이 근거를 보강하고 비고를 정정했습니다.

1. sticky scroll 줄 번호(리뷰 반박): 원본 Monaco `node_modules/monaco-editor/esm/vs/editor/contrib/stickyScroll/browser/stickyScroll.css` 42-44행은 `.sticky-line-number`를 항상 `var(--vscode-editorLineNumber-foreground)`로 칠하고 활성 줄 규칙이 없습니다. native sticky scroll 줄 번호가 `editor.lineNumber`인 것은 원본과 같으므로 남은 차이가 아닙니다. sticky 줄에는 선택을 그리지 않으므로 비활성 선택 색도 해당 없습니다.
2. 표시 색을 넘기지 않는 편집기(근거 보강): 제품 앱에서 편집기 표시 설정을 만드는 함수는 `presentation_refresh::editor_presentation`이고 호출은 파일 편집기(`domains/editor.rs` 6305행)와 diff 편집기(`domains/git.rs` 1278행) 두 곳이며 둘 다 `options.colors = Some(..)`를 넘깁니다(`rg -n "editor_presentation\("` 결과). `EditorPresentation::default()`는 UI crate의 `show`·`reveal` 편의 함수(`editor_surface.rs` 1477·1729행)에서만 쓰이고, 앱에서 그 편의 함수(`show_with_keymap`)를 부르는 곳은 `presentation.rs`·`zen.rs`·`save.rs`·`shell_keymap.rs`의 `#[cfg(test)] mod tests` 안 검사 코드입니다. 4절 2번의 "보조 편집기(설정 JSON 등)"는 확인되지 않은 표현이라 정정합니다. 표시 색이 없는 경로는 UI 하네스 기본값과 동결 remote-web입니다.
3. 판정: 제품 경로의 편집기 표면 전체에 원본 매핑이 적용되므로 complete를 유지합니다. 기능표 비고의 "(파일·diff 편집기 경로, sticky scroll 줄 번호와 표시 색이 없는 표면은 예전 색)"을 위 사실로 바꿨습니다.
4. 사용자 실기 확인 항목(리뷰 권고): 실제 창에서 (가) 파일 편집기에서 여러 줄을 선택한 뒤 탐색기를 눌러 포커스를 옮기면 선택 색이 테마의 `editor.inactiveSelection`으로 바뀌는지, (나) 커서가 있는 줄의 줄 번호가 `editor.lineNumberActive` 색인지, (다) 같은 확인을 diff 탭 편집기에서 반복. 픽셀 색은 자동 검사 대상이 아닙니다.
5. 검증: 코드 변경이 없어 이 절의 새 실행은 없습니다. 근거 확인은 위 `rg`·원본 CSS 읽기입니다.
