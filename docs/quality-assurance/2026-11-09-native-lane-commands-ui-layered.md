# commands-ui lane 묶음 6(겹 위젯) — layered

> 날짜: 2026-11-09 · lane `lane/commands-ui` worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-ui`
> 대상 ID: commands-ui-67 alert-dialog, 73 dialog, 75 popover, 71 command(cmdk 목록), 72 context-menu, 74 dropdown-menu
> 기준: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.5절, 2.5·2.6절(결정 6 A)

## 1. 결과 요약

| ID | 판정 | 근거 요약 |
| --- | --- | --- |
| commands-ui-75 popover | partial(7절 수정) | `UI/ui-popover.rs`(`frame`·`SIDE_OFFSET`·`guard_composition_escape`)를 settings Picker(글꼴·언어·옵션)와 테마 색 선택기가 씀. 남은 것: 이미 병합된 git 화면 `APP/git-branch.rs` branch switcher가 이 모듈을 쓰지 않음(2.6 (c) 미충족) |
| commands-ui-67 alert-dialog | partial | `UI/ui-dialog.rs` `alert`·`alert_retained`를 6개 소비 화면이 씀. 남은 것: 열림·닫힘 전환과 AlertDialog accesskit 역할, snippet 편집기 이전, git 소비자 |
| commands-ui-73 dialog | partial | `ui_dialog::dialog`(바깥 클릭·X·IME Escape)는 settings VSIX 대화상자만 씀. 나머지 소비 화면 이전 미착수 |
| commands-ui-71 command | partial | `UI/ui-command-list.rs`(`navigation`·`take`·`target`·`paint_selected`)를 팔레트·settings Picker·프로젝트 표시 아이콘 grid가 씀. 남은 것: 입력 줄·빈 상태·그룹 머리·shortcut 공용화 |
| commands-ui-72 context-menu, 74 dropdown-menu | partial | `UI/ui-menu.rs` 미착수 |

## 2. 원본 동작 근거

- alert-dialog: `src/shared/ui/alert-dialog.tsx`(영역 문서 3.5절 67 (b)). 소비자 variant·size는 각 TS 파일에서 확인:
    - `features/explorer/entry-delete-dialog.tsx`: default size, Action destructive(`explorer.delete`).
    - `features/search/search-panel.tsx` 268~281: `AlertDialogContent size='sm'`, Action default(`common.confirm`).
    - `widgets/app-sidebar/sortable-project-group-header.tsx` 129~144: default size, Action destructive(`projectGroup.delete`).
    - `widgets/theme-editor/theme-editor.tsx` 276(버리기, `size='sm'`)·291(삭제, default), 둘 다 destructive.
- popover: `src/shared/ui/popover.tsx` 18~48(영역 문서 75 (b)).
- command: `src/shared/ui/command.tsx` 10~122. 선택 행 두 단서 주석 95~106. 아이콘 grid는 `features/project/project-display-dialog.tsx` 118~133(선택된 아이콘 = `ring-app-accent bg-app-sidebar-item-active`, 커서 행 = `CommandItem` 기본 두 단서).
- cmdk 키: 방향키, `⌃N/⌃J`·`⌃P/⌃K`(vimBindings 기본), `⌘↓`/`⌘↑` = 끝/처음, Home/End, 끝에서 순환 없음(`loop` 쓰는 소비자 없음).

## 3. 구현

### 3.1 commands-ui-71 cmdk 목록

- `UI/lib.rs`에 `ui_command_list` 모듈 등록(앞 작업자가 파일만 만들고 모듈 목록에 넣지 않아 컴파일·검사되지 않던 상태였음).
- `UI/ui-command-list.rs`에 `take(context, accepts) -> Vec<Navigation>` 추가(입력 이벤트에서 목록 키만 꺼내 검색 입력이 받지 않게 함). 팔레트의 `take_navigation`을 옮긴 것.
- `UI/command-palette.rs`: 지역 `Navigation` enum, `navigation()`, `take_navigation()` 삭제 → `ui_command_list::{Navigation, take, target}`. 선택 행 그림은 `ui_command_list::paint_selected`(Appearance의 `selected_background`·`selection_ring` 대신 `tokens: Tokens`). 동작 불변(기존 `command_palette::tests` 전부 통과).
- `UI/settings-code-view.rs` Picker: `ArrowDown/Up/Home/End`만 `consume_key(NONE, ..)`로 받던 것을 `ui_command_list::take`(Activate·Dismiss 제외)와 `target`으로 바꿈. 원본 cmdk처럼 `⌃N/⌃J/⌃P/⌃K`, `⌘↓/⌘↑`도 이동함(이전에는 무시). 선택 행 그림은 `paint_selected`. `Appearance.list_active`, `LIST_ROW_RADIUS` 삭제.
- `UI/project-display-dialog.rs` 아이콘 grid: `NAVIGATION_KEYS` 배열 소비를 `take`(Dismiss 제외)·`target`으로, 커서 행 그림을 `paint_selected`로 바꿈. 선택된 아이콘(커서 아님)은 원본처럼 sidebar item active + accent 링 그대로.

### 3.2 commands-ui-67 alert-dialog 소비 화면 이전

앞 작업자가 이전한 것: `UI/settings-dialogs.rs`(settings의 Alert 4종과 VSIX Dialog), `APP/close_dialog.rs`(dirty 탭 닫기). 이번에 이전한 것(모두 `ui_dialog::alert_retained`, 바깥 클릭 무시·Escape 취소·Cancel 첫 focus·Tab 가둠·버튼 variant 원본대로):

- `APP/delete_dialog.rs`(탐색기 삭제 확인): egui `Modal` → 공용 알림. `Output { choice, cancel, confirm }` 공개 형태는 유지(통합 검사 `tests/explorer-delete.rs`가 씀, 실행 금지라 컴파일만 확인). `focus_cancel` 필드 삭제.
- `APP/search-panel.rs` 모두 바꾸기 확인: `confirm: Option<bool>`(첫 focus 대기)을 `bool`로, `CONFIRM_MAX_WIDTH` 384 삭제(원본 `size='sm'` 320).
- `UI/project-group-dialog.rs` `ProjectGroupDeleteDialog`: `focus_cancel` 삭제, 공용 알림.
- `UI/theme-editor.rs` 버리기(sm)·삭제(default) 확인: `focus_cancel`·`MODAL_WIDTH`·`Appearance.error` 삭제, 검사용 `trace("dialog-cancel"/"dialog-confirm")`는 `AlertOutput`의 응답으로 유지.

### 3.3 commands-ui-75 popover

- 코드 변경 없음(앞 작업자가 `ui-popover.rs`와 두 소비 화면 이전을 끝냄). 이번 묶음에서 검증과 판정만 함.

### 3.4 범위 밖 최소 수정

- 앞 작업자가 만든 lane 파일의 `cargo fmt --check` 위반을 손으로 고침: `UI/ui-dialog.rs`, `UI/ui-dialog-tests.rs`, `UI/ui-popover-tests.rs`, `UI/ui-command-list(-tests).rs`, `UI/settings-dialogs.rs`(use 순서), `UI/theme-color-picker.rs`, `APP/close_dialog.rs`. 동작 변화 없음.
- `UI/src/diff-view.rs`, `UI/tests/diff-view.rs`의 fmt 위반은 이 lane 변경이 아니라(HEAD 그대로, `git diff`에 없음) 고치지 않음. UI crate `cargo fmt --check`는 이 두 파일 때문에 실패로 남음.

## 4. 원본과 다르게 둔 점

- `alert_retained`는 연 컨트롤로 focus를 돌려주지 않습니다(`Focus`·`settle`이 필요한데 탐색기·검색·프로젝트 그룹·테마 편집기의 상태 구조에 origin이 없음). 탐색기 삭제는 호출부가 이미 트리로 focus를 돌려줍니다(`domains/explorer_search.rs` `show_explorer_search_delete_dialog`). 나머지는 이전에도 복귀가 없었습니다.
- 공용 알림·대화상자는 `Transition::SETTLED` 고정이라 원본 fade + zoom 95% 200ms 전환이 없습니다. snippet 편집기는 자체 `Presence` 전환과 `Role::AlertDialog`·labelled_by·described_by를 이미 갖고 있어, 공용 모듈로 옮기면 오히려 기능이 줄어 이번에 옮기지 않았습니다.
- 테마 색 선택기 popover는 egui `Popup` 기본 표시라 settings Picker의 열림 전환(`motion`)과 다릅니다. 영역 문서 75 (d)·(e)의 범위(틀·간격·IME Escape)는 충족합니다.

## 5. 검증(실제 실행, 2026-11-09)

| 명령(요약) | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과(기존 `tests/workbench.rs` 1880 `unused_mut` 경고 1개만) |
| 앱 `cargo check --quiet --all-targets` | 통과(기존 vendor `wry-preview`·`editor-code-actions`·`zen`·`inlay-hints-tests` 경고만) |
| UI `--lib -- ui_ command_palette project_display_dialog ai_provider` | 50개 중 1개 실패(새 `take` 검사가 `textures_delta`를 비우지 않음) → 검사 수정 뒤 아래 실행에 포함 |
| UI `--lib -- ui_ command_palette project_display_dialog project_group_dialog theme_editor theme_color_picker settings` | 136 통과 |
| UI 전체 `--features native-host,inspection --no-fail-fast -- --test-threads=4` | lib 253 통과, workbench 등 통합 검사 통과. `snippet-parser` 5·`snippet-session` 1 실패: oracle이 `../../../../node_modules/monaco-editor`를 찾는데 worktree에 `node_modules`가 없음(환경 원인, 이번 변경과 무관) |
| 앱 `--lib -- domains::commands::tests::실제_app_탐색기 domains::commands::tests::실제_app_dirty search_panel project_rail_tests --test-threads=2` | 66 통과 |
| 앱 `--lib -- domains::commands::tests command_palette --test-threads=2` | 24 통과(팔레트 실제 경로 `run_palette` 포함) |
| 앱 `--lib -- 실제_글꼴_picker settings_consumers_tests --test-threads=2` | 7 통과(실제 앱 settings 글꼴 Picker) |
| 앱 fmt 수정 뒤 재실행 `--lib -- domains::commands::tests::실제_app_탐색기 domains::commands::tests::실제_app_dirty close_dialog shell_dialogs_tests` | 4 통과 |
| `cargo fmt -- --check` 앱 | 통과 |
| `cargo fmt -- --check -l` UI | `src/diff-view.rs`, `tests/diff-view.rs`만 남음(이 lane 변경 아님) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(remote-web 기존 dead code 경고만) |
| `git diff --stat -- "*Cargo.*" native/taide-remote-web` | 변경 없음 |

새 검사:

- UI `ui_command_list::tests::목록_키만_입력에서_꺼내고_받지_않은_키와_글자는_남긴다`
- UI `settings_sections_view::tests::ai_provider_선택은_cmdk_목록처럼_ctrl_n과_cmd_화살표로도_움직인다`(바꾸기 전 Picker는 `⌃N`·`⌘↓`를 받지 않아 이 검사는 실패하는 구조. 바꾸기 전 실행은 하지 않았음)
- 앱 `domains::commands::tests::실제_app_탐색기_삭제_확인은_알림으로_cancel_focus_바깥_클릭_무시_escape는_파일을_지킨다`(실제 App에서 `pending_entry_delete` → 공용 알림 modal 배경·테두리 토큰, destructive 버튼 채움, accesskit focus가 Cancel, 바깥 클릭에 열린 채, Escape로 닫히고 파일 유지)

실제 앱 경로: `main.rs` → `NativeApplication` → `show_overlays`의 `show_explorer_search_delete_dialog` → `delete_dialog::Confirmation::show` → `ui_dialog::alert_retained`(위 앱 검사). 팔레트는 `show_palette` → `command_palette::Palette` → `ui_command_list::take`/`paint_selected`(앱 `run_palette` 검사 24개). Picker는 settings 탭 → `settings_code_view::Picker` → `ui_popover::frame`·`ui_command_list`(앱 `실제_글꼴_picker…`).

## 6. 남은 범위

- 67: (1) `ui_dialog`에 열림·닫힘 전환(`modal::Presence`)과 `Role::AlertDialog`/`Role::Dialog`·labelled_by·described_by 추가, (2) snippet 편집기 4개 대화상자(`UI/snippet-editor.rs` `show_dialog`) 이전, (3) git 소비자(`APP/git-gutter.rs` hunk discard, `APP/git-editor.rs` 충돌, `APP/git-scm.rs`)는 git lane 병합 상태에서 (c) 확인, (4) `alert_retained` 소비자의 focus 복귀.
- 73: `UI/project-display-dialog.rs`, `UI/project-group-dialog.rs`(생성·편집), `APP/open_path_dialog.rs`(X 추가), `UI/keybinding-editor.rs`, `APP/system-usage-view.rs`, `UI/snippet-editor.rs` 새 파일 대화상자를 `ui_dialog::dialog`로 이전. git 대화상자는 (c).
- 71: `CommandInput` 줄(36px·아래 테두리·검색 아이콘 16px 50%), `CommandEmpty`, `CommandGroup` 머리, `CommandShortcut`을 모듈로 옮기고 팔레트·Picker·아이콘 grid가 쓰게 함. branch switcher는 (c).
- 72·74: `UI/ui-menu.rs`(틀·항목·구분선·Label·하위 메뉴·typeahead) 신설, `APP/terminal_surface.rs` 메뉴 키 처리 이동, `UI/shell.rs`·`APP/explorer.rs`·`APP/breadcrumb-menu.rs`·`APP/search-panel.rs` 메뉴 이전.
- 75: `APP/git-branch.rs` branch switcher(279~301)를 `ui_popover::frame`·`SIDE_OFFSET`으로 이전(7절 2).

## 7. 수정(commands-ui lane 리뷰 반영, 2026-11-09)

1. commands-ui-67 메인 병합 조건. 이 묶음이 공용 알림으로 옮긴 소비자(`APP/delete_dialog.rs`, `APP/search-panel.rs` 모두 바꾸기, `UI/project-group-dialog.rs`, `UI/theme-editor.rs`)와 앞 작업자의 `APP/close_dialog.rs`는 `Tokens::resolve(context)`를 `ui_dialog::alert_retained`에 넘깁니다. 메인 517af518의 보조 창 theme preview(`swap_presentation_appearances`)가 공용 토큰을 함께 교체하지 않으면, 보조 창에서 이 알림들이 메인 창 토큰으로 그려집니다. 해결 절차·병합 게이트는 `2026-11-09-native-lane-commands-ui-settings-controls.md` 8.1절 하나에 적었습니다. lane 단독 판정(partial)은 바뀌지 않습니다.
2. commands-ui-75 판정 complete → partial. 지적: 병합된 git lane의 branch switcher가 `ui_popover`를 쓰지 않는데 complete. 실제 코드: lane 기준 커밋 8df2a5e2에 git lane이 이미 병합되어 있고, `APP/git-branch.rs` 279~301이 `egui::Popup`에 `Frame::NONE`을 주고 안에서 자체 `Frame::NONE.fill(appearance.panel).stroke(BORDER_WIDTH, appearance.popover_border).shadow(SHADOW_OFFSET·SHADOW_BLUR, appearance.shadow).corner_radius(POPUP_RADIUS)`와 `gap(POPUP_OFFSET)`으로 그립니다. 16 문서 2.6 (c)는 "다른 영역 소유 소비 화면은 그 영역이 병합된 상태에서 그 모듈을 쓰는지 확인"이고, 해당 영역이 병합된 지금 그 화면은 모듈을 쓰지 않으므로 (c)를 충족하지 않습니다. 75 (f)의 "branch switcher는 (c)"는 확인을 미룬다는 뜻이지 면제가 아닙니다. git-diff lane이 같은 시각 git 화면 파일을 고치는 중이고 이 lane은 호출부 변경을 최소로 해야 하므로 이번에 `git-branch.rs`를 고치지 않고 판정을 낮췄습니다. 남은 것: branch switcher 틀·간격을 `ui_popover::frame(&tokens)`·`SIDE_OFFSET`으로 옮기고(폭 `POPUP_WIDTH`·`p-0`은 원본 소비자 덮어쓰기대로 유지) git branch 검사 재실행. git lane이 하거나 git-diff lane 병합 뒤 이 lane이 합니다.
