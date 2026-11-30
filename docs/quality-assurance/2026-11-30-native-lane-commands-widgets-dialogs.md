# commands-widgets lane 묶음 dialogs 검증 기록

> 작성일: 2026-11-30 · lane: commands-widgets(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-widgets`, 브랜치 `lane/commands-widgets`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 2.6절(공용 위젯 완료 기준, 메인 채택 결정), 3.5절 67·73·71·75, 3.6절 1 / 앞 묶음 `2026-11-09-native-lane-commands-ui-layered.md`, `2026-11-09-native-lane-commands-ui-global.md`, `2026-11-30-native-lane-commands-widgets-controls-2.md`
> 시작 시 worktree에는 앞 묶음(controls-2)의 미커밋 변경과, 이 묶음을 먼저 시작한 작업자의 미커밋 변경(QA 초안만 있고 검증 기록 없음)이 있었습니다. 둘 다 유지하고, 이 묶음 몫을 다시 검증한 뒤 이어서 작업했습니다. 아래 3절은 이 묶음의 변경 전체(앞 작업자 몫 + 이번 세션 몫)이며 세션 구분을 표시합니다.

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-67 alert-dialog | partial | 공용 `ui_dialog`에 열림·닫힘 fade+zoom 200ms, `Role::AlertDialog`+labelled_by/described_by, `alert_retained` 소비자 focus 복귀, sm 미만 창 배치(제목 가운데, 버튼 전체폭 역순 세로 쌓기). git 소비자 3곳(hunk discard·충돌 해결·git 패널 discard/stage-all) 이전. 남은 것: snippet 편집기 확인 대화상자 3종 이전(5절) |
| commands-ui-73 dialog | partial | 같은 전환과 `Role::Dialog`, 모서리 X를 원본 대로(현재 글자색 70%→hover 100% 150ms, 채움 없음, focus 시 2px 링 + 2px offset). 프로젝트 표시·그룹 생성/편집·경로로 열기(X 추가)·키바인딩 편집기·시스템 사용량·git 태그·git 충돌 비교 이전. 남은 것: 새 스니펫 파일 대화상자, 파일 이력 drawer(5절) |
| commands-ui-71 command | partial | branch switcher가 `ui_command_list::take`/`target`(cmdk 키, 순환 없음)와 `paint_selected`를 씀. 남은 것: `CommandInput`·`CommandEmpty`·`CommandGroup` 머리·`CommandShortcut` 공용화(팔레트·settings Picker·프로젝트 표시·branch switcher 4곳, 5절) |
| commands-ui-75 popover | complete | branch switcher가 `ui_popover::frame`(p-0 덮어씀)·`SIDE_OFFSET`을 씀. 2.6 (b)(c)의 마지막 미이전 소비자 해소. App 검사에 sideOffset 4·start 정렬 단언 추가 |
| commands-ui-1 window.reload | partial | 그 창의 settings view(대화상자·VSIX·sync 충돌·hooks 동의·테마 편집 초안·snippet 편집기)를 새로 mount, 그 창의 git 패널(태그·discard·stage-all 확인·메뉴)·파일 편집기 git 상태(hunk discard·충돌·비교 대화상자·blame)·파일 이력 drawer를 닫음. 보조 창 경로 App 검사, 테마 파일 복구 뒤 reload 배너 App 검사 추가. 남은 것: 5절 |

## 2. 원본 동작 근거

- 공용 틀: `src/shared/ui/alert-dialog.tsx`(Content `duration-200 data-[state=closed]:fade-out-0 zoom-out-95`, `data-[state=open]:fade-in-0 zoom-in-95`, Header `place-items-center text-center sm:group-data-[size=default]:place-items-start sm:text-left`, Footer `flex flex-col-reverse gap-2 group-data-[size=sm]:grid grid-cols-2 sm:flex-row sm:justify-end`), `src/shared/ui/dialog.tsx` 49~123(같은 전환, Header `text-center sm:text-left`, Footer `flex-col-reverse gap-2 sm:flex-row sm:justify-end`, Close `absolute top-4 right-4 rounded-xs opacity-70 transition-opacity hover:opacity-100 focus:ring-2 focus:ring-ring focus:ring-offset-2 ring-offset-background`, `data-[state=open]:bg-modal-item-hover data-[state=open]:text-muted-foreground`).
- 모서리 X 색: Radix `DialogClose`는 `data-state`를 달지 않습니다(`/Users/hyunseokbyun/development/TAIDE/node_modules/@radix-ui/react-dialog/dist/index.mjs` 272~285, `Primitive.button`에 `type`·props·`onClick`만). 따라서 `data-[state=open]:` 두 클래스는 적용되지 않고 X는 상속 글자색(`app.foreground`), 배경 없음이 실제 원본입니다. 앞 묶음(layered)의 `modal.itemHover` 채움 + muted X는 이 클래스를 그대로 읽은 것이라 이번에 고쳤습니다(snippet 편집기 자체 구현과 그 검사 `snippet_close의_150ms_투명도는_링까지_적용되고…`가 이미 원본 쪽 해석).
- git 소비자: `src/features/git/hunk-discard-dialog.tsx` 33~34(Cancel + Action default), `conflict-resolution-dialog.tsx` 45~55(Cancel, outline 3개, default 1개), `create-tag-dialog.tsx` 46~73(Header에 Title·Description=대상, 입력 2개 `flex-col gap-2`, Footer outline Cancel + default 만들기 비활성 조건 `!trimmedName || isPending`), `widgets/git-panel/git-panel.tsx`(discard·stage-all AlertDialog), `features/git/branch-switcher.tsx` 48~79(`PopoverContent align='start' className='w-64 p-0'`, 안쪽 `Command className='bg-panel-background'`).
- 다른 dialog 소비자 근거는 16 문서 3.5절 73 (b)(c).
- reload: 16 문서 3.6절 1 (b) — 실행한 창의 webview만 다시 읽어 React 상태(확인 대화상자·메뉴·popover·편집 초안)는 사라지고 Rust 상태는 남습니다.

## 3. 구현

### 3.1 공용 `UI/ui-dialog.rs` (앞 작업자 몫, 이번 세션 검증)

- `Presences` egui plugin: 대화상자 id별 `Record`(`modal::Presence`). 처음 그린 프레임부터 200ms 동안 95%→100% zoom과 fade(`present`), 한 pass 동안 그리지 않으면 마지막 프레임 도형을 잡아 두었다가 200ms 동안 흐리며 축소해 다시 그림(`on_end_pass`·`paint_exit`). 닫힘 시작에 modal layer를 unmount하고 연 컨트롤로 focus를 돌려줌(`return_focus`: focus가 없거나 대화상자 안에 있을 때만).
- `describe(ui, (id, Role), title, description)`: 내용 Ui 노드에 `Role::AlertDialog`/`Role::Dialog`, `labelled_by`=제목, `described_by`=설명. `alert`·`alert_retained`·`dialog`·`dialog_retained`·키바인딩 편집기가 씀.
- `Focus::capture(context)`(지금 focus를 연 컨트롤로), `Retained`(상태 없는 호출부의 첫 focus·IME 조합), `dialog_retained`, `surface`(자체 키·focus를 가진 키바인딩 편집기용 틀+전환), `corner_close`, `footer(ui, Vec<Spec>, tokens)`, `wide_content_width`와 `Dialog.max_width`(`sm:max-w-*`, 충돌 비교 896), `focus_first`가 이미 뒤쪽 항목에 들어간 자동 focus를 덮지 않음.

### 3.2 공용 `UI/ui-dialog.rs` (이번 세션)

- `paint_close`: `button_color_motion::animate_amount`로 70%↔100% 150ms(소유자 없는 화면은 즉시), lucide X를 `tokens.foreground`로, 채움 없음, `has_focus`이면 rect에 2px `background`(ring-offset) + `expand(2)`에 2px `ring`, 둘 다 같은 투명도(`opacity`가 링까지 적용). 상수 `CLOSE_RING_WIDTH` 2, `CLOSE_OPACITY_KEY`.
- sm(640px) 미만 창: `is_narrow`, `stacked`(전체폭 버튼을 마지막부터 위에 쌓고 응답은 읽는 순서로). `footer`와 default 크기 `alert_footer`가 사용(sm 크기 알림은 원본처럼 2열 grid 유지). alert 제목·설명과 dialog 제목·설명을 가운데 정렬. Tab 순서는 그대로(Cancel 먼저).

### 3.3 소비 화면 이전 (앞 작업자 몫, 이번 세션 검증)

- 73: `UI/project-display-dialog.rs`·`UI/project-group-dialog.rs`(egui `Modal` → `ui_dialog::dialog`, X 추가, footer outline Cancel + default 저장/확인, 라디오·검색·이름·색 견본 12개·버튼을 Tab 순서에 등록, `color_picker`가 견본 id 반환, 쓰이지 않게 된 `dialog_width`·`SECTION_GAP`·`DIALOG_CONTENT_WIDTH`·`DIALOG_VIEWPORT_INSET` 삭제), `APP/open_path_dialog.rs`(X 추가, `Focus::capture`), `UI/keybinding-editor.rs`(`surface` + `corner_close` + `describe`, 개별 X 그림·focus 링·`modal.*`/`app.shadow` 색 필드 삭제), `APP/system-usage-view.rs`(`dialog_retained`), `APP/git-graph.rs` 태그 대화상자(`dialog_retained`, 설명=대상, 입력 gap 8), `APP/git-editor.rs` 충돌 비교(`dialog_retained`, `max_width` 896, 본문 높이 70vh).
- 67: `APP/git-gutter.rs` `alert`(→`alert_retained`, Cancel + 변형 지정 action), `APP/git-editor.rs` hunk discard·충돌 해결 호출부, `APP/git-scm.rs` `confirmation`(→`alert_retained`, destructive/default), 쓰이지 않게 된 `Appearance.list_active`·`popover_border`·`popover_separator`·`shadow`·`DIALOG_MAX_WIDTH` 삭제.
- 75·71: `APP/git-branch.rs` popup 틀 `ui_popover::frame(&tokens).inner_margin(0).fill(appearance.panel)`(Command의 `bg-panel-background`), `gap(SIDE_OFFSET)`, 구분선 `tokens.popover_separator`, 키 처리 `ui_command_list::take`/`target`(Enter 활성화, Escape는 popup이 처리), 선택 행 `paint_selected`. 쓰이지 않게 된 `POPUP_OFFSET`·`POPUP_RADIUS`·`SHADOW_*`·`ITEM_RADIUS`·`RING_WIDTH` 삭제.
- 화면 검사 갱신: 닫힌 대화상자가 200ms 동안 흐리며 남으므로 "닫힌 직후 다음 프레임에 글자가 없다"는 단언을 fade 뒤로 옮김(`application-git-changes-tests.rs`, `application-settings-plugins-tests.rs`, `search-panel-tests.rs`, `settings-sections-view-tests.rs` `exited`, `project-display-dialog-tests.rs`). 기대값(사라짐) 자체는 그대로입니다.

### 3.4 commands-ui-1 (이번 세션)

- `UI/settings-view.rs` `Views::reset_viewport(viewport)`: 그 창에 그려진 settings view 항목을 지워 다음 프레임에 새로 mount(대화상자·VSIX·sync 충돌·hooks 동의 Alert, 테마 편집 초안·미리보기, snippet 편집기와 그 대화상자, 스크롤·활성 절). settings 영역 파일 최소 추가(7절).
- `APP/git-scm.rs` `Panels::remount(is_reloaded)`: 해당 slot 패널을 지워 다음 show에서 저장된 접힘 목록으로 새로 mount(선택·메뉴·discard/stage-all 확인·태그 대화상자). `APP/git-gutter.rs` `Editors::remount(is_reloaded)`: 해당 pane의 파일 편집기 git 상태(blame, hunk discard, 충돌 대기, 비교 대화상자)를 지움.
- `APP/domains/commands.rs` `reload_window` → `settings_views.reset_viewport(viewport)`, `remount_window_git(viewport)`: 파일 이력 drawer `histories.apply(viewport, Close)`, 보조 창이면 그 창 layout(`auxiliary_windows[slot].root`)의 pane과 그 창 sidebar slot(`window.explorer`)만, 메인 창이면 각 프로젝트 `layout.root`의 pane과 보조 창 sidebar가 아닌 slot.

## 4. 원본과 다르게 둔 점(근거)

1. 닫힘 전환 중 입력: 원본 Radix는 exit 애니메이션 동안 내용이 mount된 채 바깥 pointer를 막지만, native 공용 전환은 닫히는 순간 modal layer를 풀고 마지막 모습을 입력 없이 다시 그립니다(앞 작업자 설계, `닫힌_알림은_마지막_모습을_200ms_동안_흐리며_축소해_그리고_입력과_focus를_막지_않는다`). 200ms 동안 아래 화면이 먼저 입력을 받습니다. snippet 편집기 자체 구현은 원본처럼 막으므로 이전 시 이 차이를 정해야 합니다(5절).
2. sm 미만 제목 가운데 정렬은 egui Label을 가운데 배치합니다. 여러 줄로 감긴 제목·설명의 줄마다 가운데 맞춤(`text-center`)은 아닙니다.
3. branch switcher popup은 egui `Popup`(Area) 기본 fade-in을 그대로 둡니다. 원본은 fade+zoom(popover 공통)이라 zoom이 빠집니다(75 앞 묶음 QA 4절의 색 선택기와 같은 처리).
4. reload의 settings·git 상태 초기화는 "그 창의 컴포넌트 재mount"로 구현했습니다. 원본 reload도 React 상태 전체를 버리므로 결과가 같고, 진행 중 요청의 응답은 소유자가 사라져 버려집니다(원본도 reload로 응답을 잃음).

## 5. 남은 범위

- 67·73 snippet 편집기(`UI/snippet-editor.rs` `show_dialog`, 확인 3종 + 새 스니펫 파일): 자체 `Presence`·역할·focus 가둠·640px 분기·X 150ms를 이미 원본대로 가지고 있어 동작 결함은 없지만 2.6 (b) 복제 제거가 남았습니다. 이전하려면 (1) 4절 1의 닫힘 중 입력 차단을 공용 모듈이 원본처럼 하도록 바꾸거나 snippet 검사(`snippet_dialog은_200ms_presence…`의 exit 중 `dialog-content` trace·`new-file` 비상호작용 단언)를 공용 방식으로 옮길지 결정, (2) snippet 검사의 `dialog-content`·`dialog-backdrop`·`dialog-*` trace를 `ui_dialog` 출력(`AlertOutput`·`DialogOutput`, area rect × layer transform)에서 만들기, (3) X 아이콘이 texture(Icons)에서 lucide 벡터로 바뀌므로 `tint` 검사를 선분 색으로 바꾸기가 필요합니다. 공용 모듈 쪽 선행 조건(전환·역할·X 150ms·640px 분기)은 이번에 모두 갖췄습니다.
- 73 파일 이력(`APP/git-history.rs` 161 `modal`, 원본 `widgets/file-history/file-history-panel.tsx` 50~52): `DialogContent`를 오른쪽 전체 높이 drawer로 덮어쓰는 소비자(`top-0 right-0 h-full w-96 rounded-l-lg p-0`, X 없음). egui `Modal` 그대로라 공용 전환·`Role::Dialog`가 없습니다. 공용 모듈에 위치·크기 덮어쓰기가 필요합니다.
- 71: `CommandInput`(36px·아래 1px 테두리·검색 아이콘 16px 50%), `CommandEmpty`(위아래 24px 가운데 14px), `CommandGroup` 머리(12px medium muted, 8/6px), `CommandShortcut`(12px muted tracking-widest)을 `ui_command_list`로 옮기고 팔레트(`UI/command-palette.rs` 1325 `empty`, 1352 `heading`, `SHORTCUT_LETTER_SPACING`), settings Picker(`UI/settings-code-view.rs` `SEARCH_*`·`EMPTY_PADDING`), 프로젝트 표시 아이콘 검색, branch switcher(`APP/git-branch.rs` `INPUT_*`·`HEADING_*`·`EMPTY_HEIGHT`)가 쓰게 하는 일. 네 화면의 배치 방식(Ui 배치 대 rect 그리기)이 달라 공용 API를 rect 기반으로 정해야 합니다.
- commands-ui-1: (a) reload가 overlay 창이 아닌 창에서 실행될 때 overlay 대화상자를 건드리지 않는 분기, (b) 보조 창 reload가 그 창 프로젝트만 재조회하는지(두 프로젝트 fixture 필요), (c) 메인 창 reload가 보조 창의 settings·git 상태를 남기는지, 각각의 App 검사. 이번 App 검사는 보조 창 toaster·팔레트·파일 색인 재조회와 메인 창 fallback·toast 유지까지입니다.

## 6. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`.

| 명령 | 결과 |
| --- | --- |
| 시작 시 UI `cargo check --quiet --features native-host,inspection --all-targets`, 앱 `cargo check --quiet --all-targets` | 둘 다 통과(앞 작업자 변경 포함, 경고는 기존 것만) |
| 시작 시 UI `--lib`(전체) | 277 passed |
| 시작 시 UI `--test snippet-editor --test workbench --test settings-code-controls` | 18 / 47 / 1 passed |
| 시작 시 앱 `--lib -- open_path system_usage keybinding domains::git search_panel vsix 실제_app_dirty 실제_app_탐색기_삭제 project_rail theme_editor` + 휴지통 검사 3개 `--skip`, `--test-threads=2` | 146 passed, 1 failed(`실제_app_브랜치_스위처는…`: 앞 작업자가 추가한 popover 단언이 마지막으로 찾은 `popover.border` 사각형(rail 버튼)을 골랐음) |
| 같은 검사 단독 재실행(단언을 트리거 아래 사각형으로 좁힘) | 1 failed(후보 목록에 popup 틀 없음: egui Area fade-in 중이라 stroke 색이 흐림) → 틀이 그려질 때까지 기다리는 `until`로 바꾼 뒤 1 passed. 같은 가정의 수정 2회 |
| UI `--lib -- ui_dialog settings_sections_view project_display project_group`(X 수정 뒤) | 20 passed |
| 앱 `--lib -- window_reload 브랜치_스위처 --test-threads=2`(새 reload 검사 2건 추가 뒤) | 1차 컴파일 오류(`auxiliary_until` 클로저는 `&NativeApplication`이라 `toasts.auxiliary` 가변 대여 불가) → 수정 뒤 3 passed(reload 3건) |
| 앱 `--lib -- window_reload --test-threads=2`(git 태그 reload 검사 추가, `remount_window_git` 구현 뒤) | 4 passed |
| UI `--lib -- reset_viewport vsix` | 7 passed(새 `reset_viewport는_그_창의_settings_view만_…` 포함) |
| UI `--lib`(전체, sm 미만 배치 뒤) | 279 passed |
| UI `cargo fmt -- --check -l` | 차이 없음 |
| 앱 `cargo fmt -- --check -l` | `application-commands-tests.rs`·`domains/commands.rs`(둘 다 이번 변경) → `cargo fmt` → 다시 `--check -l` 차이 없음 |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor·`editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과 |
| 앱 `--lib -- domains::commands::tests domains::git open_path system_usage keybinding search_panel settings_ vsix project_rail project_group project_display theme_editor string_audit close_dialog delete_dialog snippet error_boundary command_dispatch` + 휴지통 검사 3개 `--skip`, `--test-threads=2` | 239 passed(사용자 문구 감사 `string_audit` 포함) |
| UI `--test snippet-editor --test workbench --test settings-code-controls`(마지막 변경 뒤) | 18 / 47 / 1 passed |
| `git status --short` | `Cargo.toml`·`Cargo.lock` 변경 없음 |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle이 실패하는 환경 원인, 이번 변경과 무관, 메인 병합 게이트에서 실행), `native/taide-native-app/tests/explorer-delete.rs`(실제 휴지통, 메인 병합 게이트), 앱 lib 필터 없는 전체 실행(메인 병합 게이트). 메인 2026-11-30 `focus_first` 수정(크기 측정 단계에서도 첫 focus 요청, 그리기 단계까지 대기 유지)은 그대로이고 앞 작업자가 "이미 뒤쪽 항목에 들어간 자동 focus는 덮지 않음" 조건만 더했습니다. 그 근거 검사 중 settings 대화상자 검사(`settings_sections_view`)는 통과, 탐색기 삭제 확인 통합 검사는 위 사유로 실행하지 않았습니다(같은 경로의 lib App 검사 `실제_app_탐색기_삭제_확인은_알림으로_…`는 통과).

실패 먼저 확인하지 못한 검사: `실제_app_window_reload는_열린_git_태그_대화상자를_…`, `reset_viewport는_그_창의_settings_view만_…`, `sm_보다_좁은_창의_알림은_…`은 구현 뒤에 작성해 실패 단계를 실행하지 않았습니다(구현 전 코드에는 해당 메서드·분기가 없어 각각 대화상자 유지·컴파일 불가·가로 배치로 실패하는 것은 코드상 명확). 보조 창 reload·배너 reload 검사는 기존 구현을 확인하는 검사로 처음부터 통과했습니다.

새 검사:

- UI: `ui_dialog::tests::sm_보다_좁은_창의_알림은_제목을_가운데_두고_버튼을_전체폭으로_마지막부터_쌓는다`, 기존 `대화상자는_바깥_클릭과_x로_닫히고_ime_조합중_escape는_무시한다`에 X 채움 없음·선분 색(글자색 70%)·focus 링 2개 단언(앞 묶음의 `modal_item_hover` 채움 단언을 원본 근거로 교체, 2절), `settings_view::…::reset_viewport는_그_창의_settings_view만_새로_mount해_열린_vsix_대화상자를_닫는다`.
- UI(앞 작업자): `ui_dialog::tests::{알림은_열릴_때_흐린_95퍼센트에서_200ms_동안_원래_크기와_불투명으로_커진다, 닫힌_알림은_마지막_모습을_200ms_동안_흐리며_축소해_그리고_입력과_focus를_막지_않는다, 상태_없는_알림은_닫히면_열_때_focus였던_컨트롤로_focus를_돌려준다, 알림은_alertdialog_대화상자는_dialog_역할로_제목을_이름으로_설명을_설명으로_단다}`, `project_display_dialog::tests::표시_대화상자는_공용_dialog로_x와_바깥_클릭에_닫히고_tab은_라디오부터_버튼까지_돈다`.
- 앱: `domains::commands::tests::{실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고_메인_창_fallback과_toast는_남긴다, 실제_app_window_reload는_고친_테마_파일을_다시_읽어_재시도_없이_테마_배너를_닫는다, 실제_app_window_reload는_열린_git_태그_대화상자를_닫고_git_패널을_새로_mount한다}`, `domains::git::header_tests::실제_app_브랜치_스위처는_…`의 popover 틀 단언(트리거 아래 4px, start 정렬).
- 앱(앞 작업자): `open_path_dialog::tests::경로_열기는_공용_대화상자로_x와_바깥_클릭과_취소로_닫히고_dialog_역할을_단다`, keybinding·시스템 사용량 검사의 Dialog 역할·공용 X 단언.

## 7. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `UI/settings-view.rs` | settings | `Views::reset_viewport` 1개 | commands-ui-1 (d) 9.2 "각 영역 닫기 메서드" |
| `APP/git-scm.rs`, `APP/git-gutter.rs` | git | `Panels::remount`, `Editors::remount` 각 1개(이번 세션), 대화상자 이전(앞 작업자) | commands-ui-1, 67·73 git 소비자 |
| `APP/git-graph.rs`, `APP/git-editor.rs`, `APP/git-branch.rs` | git | 대화상자·popover 그리기 함수만 | 67·73·75·71 git 소비자(lane 지시: git 소비자 함께 이전) |
| `APP/application-git-header-tests.rs`, `APP/application-git-changes-tests.rs` | git | popover 단언 추가·fade 대기 | 75 App 단언, 67 전환 |
| `UI/project-display-dialog.rs`, `UI/project-group-dialog.rs`, `APP/open_path_dialog.rs`, `APP/system-usage-view.rs` | shell | 대화상자 틀만 | 73 소비 화면 |
| `UI/keybinding-editor.rs` | commands-actions(행 표시) | 틀·X·역할만, 행 표시는 그대로 | 73 소비 화면 |
| `UI/settings-sections-view-tests.rs`, `APP/application-settings-plugins-tests.rs`, `APP/search-panel-tests.rs` | settings·explorer-search | 닫힘 fade 대기(앞 작업자), `reset_viewport` 검사 1건(이번 세션) | 67·73 전환, commands-ui-1 |

## 8. 리뷰 수정(2026-11-30)

- 그룹 생성·편집 대화상자(73 소비 화면) 확인 버튼 활성 한 프레임 지연: 리뷰 지적이 맞습니다. 대화상자 이전 때 `can_confirm`을 내용 closure 밖(TextEdit보다 먼저)에서 계산해, 이름을 입력한 프레임에는 만들기 버튼이 아직 비활성이었습니다. `UI/project-group-dialog.rs`가 footer 직전에 `can_confirm(is_pending, name)`을 계산합니다(옛 코드처럼 TextEdit 뒤). 검사: `project_group_dialog::tests::새_그룹_dialog는_…`에 "입력한 그 프레임에 만들기 활성" 단언 추가, 수정 전 실패(`the typed name enables Create in the same frame`) → 수정 뒤 `project_group` 5 passed.
- 닫힘 fade 동안 입력 차단(Presences `on_end_pass`의 즉시 unmount), 보조 창 record 정리·shape 복제 비용, 검사들의 "언젠가 사라짐" 대기 전환은 이번에 바꾸지 않았습니다. 공용 대화상자 검사(`닫힌_알림은_…_입력과_focus를_막지_않는다`)의 기대 동작을 바꾸는 별도 작업이며 67·73은 partial 그대로입니다(5절).
- `tests/explorer-delete.rs`의 첫 검사(삭제 확인 첫 프레임 Cancel focus, zoom 중 클릭 좌표)는 이번에도 실행하지 않았습니다(메인 병합 게이트). 이번 수정은 `ui_dialog`를 건드리지 않았습니다.
