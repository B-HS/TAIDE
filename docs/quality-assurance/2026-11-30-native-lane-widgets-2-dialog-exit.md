# widgets-2 lane 묶음 dialog-exit 검증 기록

> 작성일: 2026-11-30 · lane: widgets-2(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/widgets-2`, 브랜치 `lane/widgets-2`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-2`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 2.6절, 3.5절 67·73·71, 3.6절 1 / 앞 묶음 `2026-11-30-native-lane-commands-widgets-dialogs.md` 4·5·8절 / lane 지시의 메인 채택 결정 (1)(2)
> 시작 시 worktree는 깨끗했습니다(`git status --short` 출력 없음). 아래는 모두 이 묶음의 변경입니다.

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-67 alert-dialog | complete | 공용 닫힘 전환이 원본처럼 전환이 끝날 때까지 아래 화면의 클릭·휠·focus·Escape를 막고 그 뒤에 focus를 돌려줌. snippet 편집기 확인 3종(파일 삭제·변경 폐기 sm·항목 삭제)을 `ui_dialog::alert`로 이전해 원본 소비 화면 전부가 공용 모듈을 씀 |
| commands-ui-73 dialog | complete | 새 스니펫 파일 대화상자를 `ui_dialog::dialog`로, 파일 이력 drawer(`APP/git-history.rs` egui `Modal`)를 새 `ui_dialog::drawer`(오른쪽 전체 높이·왼쪽만 둥근 모서리·자기 중심 전환·`Role::Dialog`+sr-only 제목 이름)로 이전. 남은 원본 소비 화면 없음 |
| commands-ui-71 command | partial | 이번 묶음에서 손대지 않음. 남은 것 그대로: `CommandInput`·`CommandEmpty`·`CommandGroup` 머리·`CommandShortcut` 공용화와 네 화면 이전(5절) |
| commands-ui-1 window.reload | complete | 남았던 App 검사 3건 추가: 두 프로젝트에서 보조 창 reload가 그 창 프로젝트만 다시 읽음, overlay 창이 아닌 창의 reload가 메인 창 대화상자를 남김, 메인 창 reload가 보조 창 settings view(snippet 편집기)·파일 이력을 남김 |

## 2. 원본 동작 근거

- 닫힘 전환 중 차단(메인 채택 결정 (1)): Radix Dialog는 `Presence`가 exit 애니메이션 동안 Overlay·Content를 mount한 채 둡니다(`/Users/hyunseokbyun/development/TAIDE/node_modules/@radix-ui/react-dialog/dist/index.mjs` 94·102·134, `Presence present={forceMount || context.open}`). 그동안 `fixed inset-0` overlay(`src/shared/ui/dialog.tsx`·`alert-dialog.tsx`의 Overlay)가 아래 화면의 pointer를 받고, `RemoveScroll`이 휠을 막고, DismissableLayer가 가장 위 층으로 남아 Escape를 먹으며, `FocusScope`의 `onUnmountAutoFocus`(226)가 unmount 때(=전환 끝) 연 컨트롤로 focus를 돌려줍니다. `disableOutsidePointerEvents: context.open`(153)은 닫힘 중 false지만 overlay가 화면을 덮으므로 아래로 클릭이 가지 않습니다.
- 닫힘 시작 시점: Radix는 닫는 이벤트(클릭·Escape)를 처리한 그 렌더에서 `data-state=closed`로 바뀌어 exit가 시작됩니다. native는 대화상자를 마지막으로 그린 pass 시각을 exit 시작으로 씁니다.
- 겹친 대화상자: Radix layer 순서는 mount 순서입니다. 닫히는 A의 exit 중 새로 연 B가 가장 위 층이라 B가 Escape·pointer를 받습니다.
- 제목·설명(snippet 편집기가 이미 가진 원본 값을 공용으로 올림): `dialog.tsx` 119 `DialogTitle text-lg leading-none font-semibold`(18px, 줄높이 18), `alert-dialog.tsx` 85 `AlertDialogTitle text-lg font-semibold`(줄높이 28), Description 98·123 `text-sm`(14px, 줄높이 20).
- snippet 편집기: `src/widgets/snippet-editor/snippet-editor.tsx`의 AlertDialog 3종(파일 삭제·변경 폐기 `size='sm'`·항목 삭제), `src/widgets/snippet-editor/new-snippet-file-dialog.tsx` 42~72(`DialogContent` 기본 X, 언어 picker, 전역이면 `autoFocus` 입력, Footer Cancel outline + Create default `disabled={!canCreate}`).
- 파일 이력: `src/widgets/file-history/file-history-panel.tsx` 49~52(`DialogContent showCloseButton={false} className='top-0 right-0 left-auto flex h-full max-h-full w-96 max-w-full translate-x-0 translate-y-0 … rounded-none rounded-l-lg p-0 sm:max-w-96'`, `DialogTitle className='sr-only'` = `git.fileHistory`). 전환은 `DialogContent` 공통 fade+zoom 95%이며 transform-origin은 요소 중심입니다.
- reload: 16 문서 3.6절 1 (b).

## 3. 구현

### 3.1 공용 닫힘 전환 (`UI/ui-dialog.rs` `Presences`, 67·73)

- 닫힘 시작: 대화상자를 그리지 않고 끝난 첫 pass에서 `is_closing`, exit 시작 시각은 마지막으로 그린 pass 시각(`Record.drawn_at`).
- 전환 중(`hold`): 마지막 모습을 흐리며 축소해 다시 그리고, `set_modal_layer`로 아래 층의 focus·상호작용을 막고, dismissal layer를 원래 자리에 다시 등록해 아래 층이 Escape를 받지 않게 함. 클릭·휠은 plugin `input_hook`이 그 창 입력에서 눌림(`PointerButton { pressed: true }`)과 `MouseWheel`을 지움(그 창에 열린 대화상자가 없고 닫히는 것만 있을 때).
- 전환 끝: `modal::unmount`, 연 컨트롤로 focus 복귀(`return_focus`), 기록 삭제. stateful `Focus`의 `Returning`/`settle`도 top modal이 그 층이 아닐 때까지 기다리므로 같은 시점에 돌려줌.
- 겹친 대화상자: `Record.mount`(mount 순번). 닫히는 대화상자는 그 창의 열린 대화상자보다 나중에 mount된 경우에만 modal layer를 잡음. `Focus` drop은 즉시 layer를 내리지 않고(dismissal 순서 유지) 그 층 안의 focus만 놓음.
- 시도했다 버린 방식: 닫힘 중 Area를 그려 backdrop 위젯을 다는 방식은 `on_end_pass`가 plugin lock 안에서 돌고 debug 빌드의 `create_widget`이 `on_widget_under_pointer`로 모든 plugin을 다시 lock해 교착(`Failed to acquire Mutex after 10s`)이 나서 `input_hook` 방식으로 바꿈.
- 제목: `RichText::strong()`(명시 색이 있어 효과 없음) 대신 `font_families::semibold`와 줄높이(dialog 18, alert 28), 설명 줄높이 20.
- `AlertOutput.frame`·`DialogOutput.frame`(layer 좌표의 내용 surface rect) 추가: 소비자 trace용.

### 3.2 snippet 편집기 (`UI/snippet-editor.rs`, 67·73)

- `show_dialog`를 `show_alert`(`ui_dialog::alert`, Cancel → destructive action, 변경 폐기만 `Size::Small`)와 `show_new_file`(`ui_dialog::dialog`, picker·전역 이름 입력·`ui_dialog::footer` Cancel/Create(`can_create`를 입력 뒤 계산)·모서리 X)로 바꿈. 첫 focus는 공용 `focus_first`(picker trigger), 전역 이름 입력은 나타날 때 focus(원본 `autoFocus`).
- 삭제한 자체 구현: `Presence`·`Layer`·`Composition`·자체 X 그림·640px 분기·focus 가둠, `focused_dialog`·`dialog_presence`·`dialog_layer`·`focus_pending`·`composition` 필드, `sync_dialog`·`clear_dialog_layer`, `Drop for Editor`, 대화상자 열린 동안 편집기 본문 `ui.disable()`(공용 modal이 막음), 쓰이지 않게 된 상수 15개와 `Appearance.modal`·`modal_border`·`shadow`.
- inspection trace(`dialog-cancel`·`dialog-confirm`·`dialog-close`·`dialog-content`·`new-global-name`·picker)는 layer transform을 곱해 그대로 냄. `dialog-backdrop`·`dialog-description` trace는 없앰(검사는 그린 scrim 도형과 accesskit `described_by`로 확인).

### 3.3 파일 이력 drawer (`UI/modal.rs`, `UI/ui-dialog.rs`, `APP/git-history.rs`, `APP/domains/git.rs`, 73)

- `modal::Placement { rect, corner_radius }`와 `Layer::show_placed`(Area를 `rect.min`에 두고 그 중심으로 zoom). `Layer::show`는 `show_placed(.., None, ..)`.
- `ui_dialog::Drawer { label, width }`·`drawer(context, id, &Drawer, tokens, origin, content) -> DrawerOutput { inner, close }`: 화면 오른쪽 `min(width, 창 폭)` × 전체 높이, `rounded-l-lg`, padding 0, 공용 전환(`present_at`으로 자기 중심), `Role::Dialog` + label, 바깥 클릭(top modal일 때)·Escape로 close.
- `show_git_file_history`가 `ui_dialog::drawer`를 씀(origin = 연 순간 focus). 쓰이지 않게 된 `git_history::modal`·`PANEL_RADIUS`·`Appearance.chrome` 삭제.

### 3.4 키바인딩 편집기 focus 복귀 (`UI/keybinding-editor.rs`, 최소 수정)

- `ui_dialog::surface`에 origin `None` 대신 `self.previous_focus.origin()`을 넘김. 닫힘 전환 중에는 아래 층 위젯이 focus를 못 가지므로(egui가 modal 아래 focus를 `surrender`) 편집기 자체 `FocusReturn`이 닫는 프레임에 돌려준 focus가 사라지고, 전환 끝에 공용 `return_focus`가 다시 돌려줌. 행 표시·활성 판정은 건드리지 않음.

### 3.5 commands-ui-1 App 검사 (`APP/application-commands-tests.rs`)

- 도우미 `launch_with_auxiliary_window(name, moved)`: 두 프로젝트(alpha 슬롯 표시, beta는 열린 프로젝트), alpha의 탭 하나를 `tab.moveToNewWindow`로 보조 창에.
- `실제_app_overlay가_아닌_보조_창의_window_reload는_그_창_프로젝트만_다시_읽고_메인_창_대화상자를_남긴다`: 메인 창(overlay 창)에 경로로 열기 대화상자, 보조 창 toaster에 오류 toast, `keymap_overrides`로 `window.reload`를 ⌘J에 묶고 보조 창에 ⌘J → 보조 창 toaster 비움(실행 확인), 경로로 열기 대화상자 유지, overlay 창 ROOT 유지, 파일 색인 alpha는 다시 조회(`observe`가 fetch 반환), beta는 유지(`None`).
- `실제_app_메인_창의_window_reload는_보조_창의_settings_view와_파일_이력을_남긴다`: 보조 창 settings 탭에 snippet 편집기를 열고, 메인·보조 창 모두 파일 이력을 연 뒤 메인 창 reload → 메인 파일 이력 닫힘, 보조 창 파일 이력과 settings view의 snippet 편집기 유지.
- 두 검사 모두 기존 구현을 확인하는 검사라 처음부터 통과했습니다(실패 단계 없음).

## 4. 원본과 다르게 둔 점(근거)

1. (8절 리뷰 반영에서 해소) 닫힘 전환 중 hover: 눌림·휠은 막지만 `PointerMoved`는 지우지 않아 아래 위젯이 200ms 동안 hover 색을 보일 수 있습니다(원본 overlay는 hover도 막음). 전환 중 pointer 위치를 고정하면 전환이 끝난 뒤 위치가 틀어지고, 막는 위젯을 plugin에서 만들 수 없어(3.1 교착) 남겼습니다.
2. 닫힘 전환 중 accesskit: 다시 그리는 것은 도형뿐이라 `AlertDialog`/`Dialog` 노드는 닫는 순간 사라집니다(원본은 unmount까지 DOM에 남음). 앞 묶음 검사 기대 그대로입니다.
3. 닫힘 전환 중 focus: 원본은 focus가 exit 중인 내용 안에 남지만 native는 그린 위젯이 없어 focus가 비고, 전환 끝에 연 컨트롤로 돌아갑니다(키바인딩 편집기는 닫는 프레임에 잠깐 돌려줬다가 비고 다시 돌려줌).
4. 부모 unmount: 원본은 대화상자를 연 화면이 unmount되면 exit 없이 사라지지만, native는 상태(`Focus`)를 버리는 것과 닫는 것을 구별하지 못해 settings view를 지워도 200ms exit를 그리고 입력을 막습니다(snippet 검사 `…drop을_보존한다`의 기대를 이 동작으로 고침).
5. (8절 리뷰 반영에서 해소) 파일 이력 drawer: Radix의 열림 직후 첫 tabbable 자동 focus(닫기 버튼)는 넣지 않았습니다(앞 구현에도 없음). focus 가둠은 modal layer가 아래 층 focus를 막는 것으로 대신합니다. 크기는 앞 구현대로 내용 384px + 테두리입니다.

## 5. 남은 범위

- commands-ui-71(변경 없음): `CommandInput`(36px·아래 1px 테두리·검색 아이콘 16px 50%), `CommandEmpty`(위아래 24px 가운데 14px), `CommandGroup` 머리(12px medium muted, 8/6px), `CommandShortcut`(12px muted tracking-widest)을 `ui_command_list`의 rect 기반 API로 옮기고 팔레트(`UI/command-palette.rs` `empty` 1325·`heading` 1352·`SHORTCUT_LETTER_SPACING`), settings Picker(`UI/settings-code-view.rs` `SEARCH_*`·`EMPTY_PADDING`), 프로젝트 표시 아이콘 검색, branch switcher(`APP/git-branch.rs` `INPUT_*`·`HEADING_*`·`EMPTY_HEIGHT`)가 쓰게 하는 일. 팔레트 머리는 새로고침 spinner를 같이 그리므로 공용 머리는 오른쪽 부가 영역을 받는 형태가 필요합니다. 이번 묶음은 67·73·1을 닫는 데 썼습니다.
- 메인 채택 결정 (2)(쓰이지 않는 Lucide 8종): enum 변형과 SVG는 그대로 두었고 삭제는 메인이 합니다. 대상 8종: `ChevronLeft`·`FileQuestion`·`FileWarning`·`Music`·`TableProperties`·`Type`·`ZoomIn`·`ZoomOut`(앞 lane QA `2026-11-30-native-lane-commands-widgets-menus-icons.md` 152행 목록, 이 worktree에서 `UI/lucide-icons.rs` 밖 `Lucide::<변형>` 참조 없음).

## 6. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-2`, 앱 lib은 `--test-threads=2`.

| 명령 | 결과 |
| --- | --- |
| UI `--features native-host,inspection --lib -- ui_dialog`(닫힘 차단 구현 직후, 검사 기대 수정 전) | 8 passed, 3 failed(옛 기대: 닫힌 직후 top modal 없음·2프레임 안 focus 복귀 2건) |
| 같은 검사(기대를 원본 동작으로 고친 뒤) | 1차 backdrop Area 방식: 1 failed(교착, 3.1) → `input_hook` 방식: 11 passed |
| UI `--lib`(전체) | 1 failed(`theme_editor::tests::native_theme_editor는_…`: 취소 직후 다음 프레임 save 클릭이 exit 중 막힘) → 전환 2프레임 대기 뒤 292 passed |
| UI `--test snippet-editor`(snippet 이전 뒤, 검사 수정 전) | 12 passed, 6 failed(닫힘 중 `dialog-content` trace, `dialog-backdrop`/`dialog-description` trace, X 아이콘 texture tint, 검사 context 전역 visuals가 앱과 달라 공용 버튼 응답 rect가 그린 rect보다 2px 넓음 2건) |
| 같은 검사(검사 context에 앱과 같은 `presentation::apply_visuals`, 닫힘 단언을 공용 방식 `is_exiting`·클릭 차단으로, X tint를 선분 색으로, 설명을 accesskit `described_by`로) | 18 passed |
| 앱 `--lib -- window_reload` | 6 passed(새 2건 포함) |
| 앱 `--lib -- domains::commands::tests domains::git open_path system_usage keybinding search_panel settings_ vsix project_rail project_group project_display theme_editor string_audit close_dialog delete_dialog snippet error_boundary command_dispatch` + 휴지통 검사 3개 `--skip` | 242 passed, 7 failed(닫힌 대화상자 exit 중 아래 화면 조작 6건, 키바인딩 focus 복귀 1건) |
| 7건 단독 재실행(겹친 대화상자 mount 순서 수정 뒤) | `compare closed` 단계 해소, 나머지는 검사가 exit 중 조작 → 검사에 exit 대기(`until_dialog_exited`, rail `settle_snapshot`, settings `Scene::until_dialog_exited`) 추가, 키바인딩 surface origin 전달 → 7 passed |
| UI `--lib -- ui_dialog modal`(drawer 추가 뒤) | 27 passed |
| 앱 `--lib -- 실제_app_파일_이력은 실제_app_팔레트_git_blame과_파일_이력은 window_reload` | 1 failed(Dialog 노드에 bounds가 없어 `nodes` 도우미가 못 찾음) → accesskit 노드와 `area_rect`로 단언 → 통과 |
| 앱 위 broad 필터 재실행 | 249 passed |
| 앱 `--test explorer --test explorer-delete`(가짜 휴지통 `DirectoryTrash` 확인 뒤) | 22 / 4 passed |
| 앱 `--lib -- explorer_search zen startup_tests` + 휴지통 `--skip` | 22 passed |
| UI·앱 `cargo fmt -- --check -l` | 이번 변경 파일만 차이 → `cargo fmt` → `git status`로 다른 파일 변경 없음 확인 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과 |
| UI 마지막 `--lib --test snippet-editor --test workbench --test settings-code-controls` | 294 / 18 / 47 / 1 passed |
| UI `cargo check --quiet --features native-host,inspection --all-targets`, 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor·`completion-model.rs`·`tests/workbench.rs` `unused_mut`) |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle 실패, 이번 변경과 무관, 메인 병합 게이트), 앱 lib 필터 없는 전체(메인 병합 게이트). `string_audit`는 위 broad 필터에 포함돼 통과(새 사용자 문구 없음, drawer 이름은 기존 키 `git.fileHistory`).

새 검사:

- UI: `ui_dialog::tests::{닫힌_알림은_마지막_모습을_200ms_동안_흐리며_축소하고_그동안_아래_입력과_focus와_escape를_막는다(옛 …막지_않는다를 원본 기대로), 닫히는_알림이_연_대화상자는_닫힘_전환_중에도_modal과_escape를_가진다, 오른쪽_drawer는_전체_높이에_왼쪽만_둥글고_자기_중심으로_전환하며_이름_있는_dialog로_바깥과_escape에_닫힌다}`, 기존 `닫힌_알림은_연_컨트롤로_focus를_돌려준다`·`상태_없는_알림은_닫히면_…`은 전환 뒤 복귀로 고침.
- UI `tests/snippet-editor.rs`: 도우미 `dialog_layer`·`is_exiting`, presence 검사의 exit 중 `new-file` 클릭 무시, drop 뒤 exit 완료 단언.
- 앱: 3.5절 2건, `실제_app_파일_이력은_…`에 Dialog 역할·이름·오른쪽 전체 높이·닫힘 중 modal 유지 단언.

## 7. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `UI/snippet-editor.rs`, `UI/tests/snippet-editor.rs` | settings | 대화상자 4종 이전, 검사 이전 | 67·73 소비 화면(lane 지시 (b)) |
| `UI/keybinding-editor.rs` | followups(행 표시) | `surface` origin 1줄 | 결정 (1)로 전환 끝 focus 복귀가 공용 모듈 몫이 됨 |
| `UI/theme-editor-tests.rs`, `APP/keybinding-editor-tests.rs`, `APP/application-settings-{sections,plugins}-tests.rs`, `APP/application-project-rail-tests.rs`, `APP/application-git-{base,editor,graph,claude-history}-tests.rs` | settings·shell·git | 닫힘 전환 대기만 추가(기대 결과는 그대로) | 결정 (1): 원본도 exit 200ms 동안 아래 화면이 입력을 받지 않음 |
| `APP/git-history.rs`, `APP/domains/git.rs` | git | drawer 틀 교체, 쓰이지 않게 된 항목 삭제 | 73 소비 화면(lane 지시 (c)) |

## 8. 수정(widgets-2 lane 리뷰 반영, 2026-12-01)

리뷰 차단 항목은 없었고, 과대 판정 2건(67·73 complete)을 근거 보강이 아니라 차이를 고쳐서 닫았습니다. 68·71·77 partial, 1·84 complete는 리뷰가 그대로 인정해 바꾸지 않았습니다.

### 8.1 commands-ui-73: drawer 열림 직후 첫 tabbable focus

- 원본: `file-history-panel.tsx` 49~73은 `DialogContent`를 그대로 쓰고 `onOpenAutoFocus`를 덮어쓰지 않습니다(`src/shared/ui/dialog.tsx`·`file-history` grep에 `AutoFocus` 없음). Radix `FocusScope`는 mount 때 첫 tabbable에 focus를 주므로, 열린 순간(선택 항목 없음, 뒤로 버튼 없음) 머리의 닫기 버튼(`IconButton label=common.close`)이 focus를 받습니다. `IconButton`은 `TooltipTrigger`라 그 focus로 tooltip이 바로 열리고(`@radix-ui/react-tooltip` 208~209 `onFocus: if (!isPointerDownRef.current) context.onOpen()`), tooltip 내용은 나중에 mount된 DismissableLayer라(335~341) 첫 Escape는 tooltip만 닫고 두 번째 Escape가 대화상자를 닫습니다.
- 구현: `ui_dialog::drawer`의 `content`가 `(&mut Ui, Vec2, &mut Vec<Id>)`로 Tab 순서를 받고, `Retained`(그리지 않은 프레임 뒤 다시 열림 판정)와 공용 `focus_first`로 첫 항목에 focus를 줍니다. `focus_first`는 event filter를 인자로 받게 했고(alert·dialog는 그대로 `modal::FOCUS_FILTER` + `trap_focus`), drawer는 기본 filter라 Tab은 egui 순서로 modal layer 안에서만 돕니다(아래 층은 `set_modal_layer`가 focus를 막고 마지막 다음은 첫 항목으로 돌아감). drawer에 `trap_focus`를 쓰지 않은 이유: diff 보기의 편집기 surface가 원본 Monaco textarea처럼 Tab 순서에 들어가야 하는데 명시 순서 목록으로는 그 id를 담을 수 없습니다.
- 소비 화면: `APP/git-history.rs` `header`가 뒤로·닫기 버튼 id를 순서에 넣음(`order` 인자 추가), `APP/domains/git.rs` `show_git_file_history`가 전달.
- 검사: UI `ui_dialog::tests::오른쪽_drawer는_열리면_첫_tabbable에_focus를_주고_tab은_drawer_안에서_돌며_닫히면_연_컨트롤로_돌려준다`(첫 focus = 첫 항목, Tab 두 번에 다시 첫 항목, 닫힘 전환 뒤 연 컨트롤, 다시 열면 첫 항목). App `claude_history_tests::실제_app_파일_이력은_…`: 팔레트로 연 직후 accesskit focus가 `common.close` Button인지 단언, 탭 메뉴로 연 경우 닫기 tooltip이 보이고 첫 Escape 뒤 tooltip만 사라지고 panel은 열린 채, 두 번째 Escape에 닫힘(위 원본 근거). 이 검사의 탭 메뉴 단계는 처음에 `phase=closed`로 실패했고(Escape 1회로 닫힌다는 옛 기대), 원인이 원본과 같은 tooltip Escape 순서임을 확인한 뒤 기대를 원본 동작으로 고쳤습니다. 팔레트 단계의 Escape(목록 항목·뒤로 버튼을 포인터로 누른 뒤)는 tooltip이 이미 닫혀 있어 1회로 닫히는 기존 기대 그대로입니다. 탐색기 메뉴 단계 뒤의 Escape 1회는 이제 tooltip만 닫고, 이어지는 팔레트 `git.openFileHistory`가 열린 panel을 새 파일로 다시 가리키므로 그 뒤 단언(추적 안 된 파일의 빈 이력)은 바뀌지 않았습니다.

### 8.2 commands-ui-67: 닫힘 전환 중 hover 차단

- 원본: 닫힘 전환 동안 `fixed inset-0` Overlay가 mount된 채 화면을 덮으므로(2절) 아래 요소는 hover도 받지 않습니다.
- 구현(`UI/ui-dialog.rs` `Presences`):
    - `input_hook`: 그 창이 닫히는 대화상자에만 덮여 있으면 `Hidden::capture`(그 창 InputState의 마지막 포인터 위치와 눌린 버튼, `Context::input_for`)를 만들고, `PointerMoved`·`PointerGone`·휠·눌림을 지우며(위치는 기억), 전환 전에 눌린 버튼의 뗌만 통과시키고, 처음 한 번(그리고 통과시킨 뗌 뒤)에 `PointerGone`을 넣어 포인터를 창 밖으로 둡니다. 덮임이 끝난 첫 입력에 기억한 위치로 `PointerMoved`를 맨 앞에 넣어, 멈춰 있던 포인터 아래 위젯이 바로 hover를 다시 받습니다(브라우저도 overlay가 사라지면 그 자리 요소가 hover됨).
    - 첫 exit pass 덮개: egui는 각 pass의 hit test를 그 pass 시작 때 이전 pass 위치와 이전 pass 위젯으로 합니다. `PointerGone`은 다음 pass부터 위치를 지우므로, 닫힘이 시작된 pass(on_end_pass)에서 대화상자 layer에 화면 전체를 덮는 `Sense::hover` 위젯을 한 번 만들어 다음 pass의 hit test가 아래 위젯 대신 이 덮개를 잡게 합니다. id는 `(EXIT_COVER_KEY, mount)`로 매번 새것이라 이전 pass hit에 없으므로 debug 빌드의 `on_widget_under_pointer` plugin 재잠금(3.1의 교착 원인)이 일어나지 않고, 다음 pass부터는 다시 만들지 않습니다(그때는 포인터가 없음). 덮개 없이 실행하면 새 검사가 `exit frame 1`에서 실패하는 것을 확인했습니다(`if record.is_exiting(now) && now < 0.0`로 잠시 끈 실행: 1 failed, 되돌린 뒤 통과).
    - `Record::is_exiting`: 기존 unmount 조건(`is_present && opacity > 0`)을 덮개 생성 조건과 함께 씀.
    - 덮임 판정: 3.1의 "그 창에 열린 대화상자가 없고 닫히는 것만 있을 때"를 "그 창에서 가장 나중에 mount된 기록이 닫히는 중일 때"로 바꿈(`hold`의 modal 판정과 같은 기준). 원본은 대화상자 위에 연 알림이 닫히는 200ms 동안 알림 overlay가 아래 대화상자도 덮으므로, 이제 그 동안 아래 대화상자의 눌림·휠·hover도 지웁니다. 닫히는 알림 위에 나중에 연 대화상자가 있으면 그 대화상자가 가장 위라 입력을 받는 기존 동작(`닫히는_알림이_연_대화상자는_…`)은 그대로입니다.
- 검사: UI `ui_dialog::tests::닫히는_알림은_전환_내내_아래_hover를_막고_끝나면_멈춘_포인터_자리의_hover를_되살린다`(열리기 전 hover, 열림 중 막힘, 닫힘 시작부터 dismissal 자리가 풀릴 때까지 매 프레임 포인터를 움직여도 hover 없음(전환 프레임 수 > 1), 끝난 다음 프레임에 새 입력 없이 hover 회복), `대화상자_위에서_닫히는_알림은_전환_동안_아래_대화상자의_클릭도_막는다`(먼저 연 대화상자 위의 알림을 닫은 뒤 3번째 프레임에 아래 대화상자 X를 눌러도 닫히지 않고, 전환 뒤에는 닫힘. 가장 오래된 기록으로 판정하게 잠시 바꾼 실행에서 1 failed 확인 후 되돌림). 이 판정 변경으로 App `settings_plugins_tests::실제_vsix_가져오기는_…`가 덮어쓰기 확인 알림을 누른 직후 VSIX 대화상자의 문법 가져오기를 눌러 `phase=grammar import failure is inline`으로 실패했고(알림 exit 중 클릭), 다른 대기와 같은 방식으로 알림 exit가 끝날 때까지(dismissal layer가 VSIX 대화상자 하나) 기다리게 고쳤습니다(기대 결과는 그대로).
- 남은 차이(이 행을 complete로 두는 근거와 함께): 닫힘 전환 중 `AlertDialog`/`Dialog` accesskit 노드는 닫는 순간 사라집니다(원본 DOM은 unmount까지 남음, 4절 2). 다시 그리는 것은 도형 기록뿐이라 노드 트리(제목·설명·버튼 노드와 labelled_by 관계)를 200ms 동안 재현하려면 pass accesskit 상태를 복제하는 별도 경로가 필요합니다. 입력·focus·화면 결과에는 영향이 없고(focus 복귀 시점은 원본과 같은 전환 끝), 0.4절이 VoiceOver 실기를 complete 범위에서 뺐으므로 complete를 유지했습니다. 메인이 이 차이를 partial 사유로 보면 67 비고의 이 문장만 바꾸면 됩니다.

### 8.3 리뷰 비차단 항목 처리

| 항목 | 처리 |
| --- | --- |
| Lucide 8종 목록 | 5절에 8종 이름을 옮김 |
| 최종 트리 게이트 공백 | 8.4의 최종 트리 실행으로 메움 |
| settings-view.rs 재들여쓰기(병합 충돌 면적) | buttons-scroll QA 8절: 호출 모양을 바꿔 diff 4줄로 줄이고 어긋난 들여쓰기 해소 |
| 닫힘 전환 중 입력 (a) 명령 팔레트 | 변경 없음(원본과 다름). 원본은 exit 중 나중에 연 팔레트가 위 층이라 입력을 받지만, native 팔레트는 `Presences` 기록 밖의 자체 modal이라 그 창은 여전히 닫히는 대화상자에 덮인 것으로 보고 남은 exit 시간(200ms 이내) 동안 팔레트의 포인터 입력(눌림·휠·hover)도 지웁니다. 키 입력은 막지 않고 시간이 짧아 남깁니다. 고치려면 팔레트가 `Presences`에 mount 순번을 남기는 공용 경로가 필요합니다 |
| (b) 닫히는 layer의 Escape | 변경 없음. 닫히는 layer가 dismissal 마지막 자리를 차지하므로 `modal::takes_escape`·`dismissal_layers().last()`를 보는 처리는 받지 못합니다. 이를 보지 않는 전역 Escape 처리가 있는지는 이번에도 전수 확인하지 않았습니다 |
| (c) 닫힘 시작 시각 | 변경 없음. 입력 이벤트가 있던 pass는 egui가 즉시 다음 pass를 요청하므로(`InputState::wants_repaint_after`, 이벤트가 있으면 `Duration::ZERO`) 클릭·Escape로 닫으면 exit가 생깁니다. 입력 없이 코드가 닫고 repaint를 요청하지 않은 경우에만 다음 pass가 200ms 넘게 늦어 exit 없이 사라질 수 있습니다(멈춤·입력 차단 잔류는 없음) |
| snippet-editor `Dialog::Discard \| Dialog::New` arm | 리뷰 반박: `show_alert`의 `match dialog`는 완전해야 하므로 `New` arm을 지우면 컴파일되지 않습니다. 닿지 않는 arm을 없애려면 alert 전용 enum을 새로 두는 구조 변경이 필요해 남겼습니다. `_frame`은 `cfg(any(test, feature = "inspection"))` 밖 빌드의 미사용 경고를 피하는 이름이라 그대로 둡니다(`#[allow]` 금지) |
| 비공개 항목 `///` | 테스트 도우미 `launch_with_auxiliary_window`, `until_dialog_exited` 2곳, snippet 편집기 비공개 메서드 `show_alert`·`show_new_file`, `ui_dialog`의 비공개 `Presences` 설명을 지움(04 문서 1.1절). 동작 설명은 이 문서 3.1·8.2절 |

### 8.4 검증(최종 트리, 실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-2`, 앱 lib은 `--test-threads=2`.

| 명령 | 결과 |
| --- | --- |
| UI `--features native-host,inspection --lib -- ui_dialog`(hover·drawer 구현 뒤) | 15 passed |
| 같은 검사 중 hover 검사만, 첫 exit pass 덮개를 잠시 끈 상태 | 1 failed(`exit frame 1`) → 되돌린 뒤 위 15 passed에 포함 |
| 앱 `--lib -- 실제_app_파일_이력은 실제_app_팔레트_git_blame과_파일_이력은 window_reload` | 7 passed, 1 failed(파일 이력 탭 메뉴 단계 `phase=closed`, 8.1) → 기대를 원본 tooltip Escape 순서로 고친 뒤 `실제_app_파일_이력은` 1 passed |
| UI·앱 `cargo fmt -- --check -l` | UI `ui-dialog-tests.rs` 두 단언 줄바꿈만 차이 → 손으로 맞춤. settings-view 호출 모양 변경 뒤 UI `cargo fmt`, `git status`로 다른 파일 변경 없음 확인. 최종 트리 UI·앱 모두 차이 없음 |
| (중간) UI `--lib` 299, UI 통합 4종, 앱 broad 필터 331, 앱 `--test explorer`/`explorer-delete` 22/4, UI·앱 `cargo check --all-targets`, remote-web wasm | 모두 통과(덮임 판정 변경 전 트리) |
| UI `--lib -- ui_dialog::tests::대화상자_위에서`(덮임 판정을 가장 오래된 기록 기준으로 잠시 바꾼 상태) | 1 failed(`the exiting alert still covers the dialog it was opened over`) → 가장 나중 기록 기준으로 되돌림 |
| UI `--lib`(전체, 최종 트리) | 300 passed |
| UI `--test snippet-editor --test workbench --test settings-code-controls --test conflict_banner`(최종 트리) | 18 / 47 / 1 / 2 passed |
| 앱 `--lib -- domains::commands::tests domains::git open_path system_usage keybinding search_panel settings_ vsix project_rail project_group project_display theme_editor string_audit close_dialog delete_dialog snippet error_boundary command_dispatch window_reload problems search_results search_editor file_group_header explorer_search zen startup_tests` + 휴지통 검사 3개 `--skip`(덮임 판정 변경 뒤) | 330 passed, 1 failed(`실제_vsix_가져오기는_…`, 8.2 알림 exit 중 클릭) → 검사에 알림 exit 대기 추가 뒤 `--lib -- 실제_vsix_가져오기는` 1 passed. 나머지 330건은 그 뒤 코드 변경이 없어 다시 돌리지 않음 |
| 앱 `--test explorer --test explorer-delete`(가짜 휴지통 `DirectoryTrash` 확인 뒤, 최종 트리) | 22 / 4 passed |
| UI `cargo check --quiet --features native-host,inspection --all-targets`(최종 트리) | 통과(경고는 기존 vendor·`completion-model.rs`·`tests/workbench.rs` `unused_mut`) |
| 앱 `cargo check --quiet --all-targets`(덮임 판정 변경 전 트리, 이후 앱 변경은 검사 파일 1곳이고 lib 검사 빌드로 컴파일 확인) | 통과(경고는 기존 vendor·`editor-code-actions.rs`·`editor-colors.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib`(최종 트리) | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle 실패, 이번 변경과 무관, 메인 병합 게이트), 앱 lib 필터 없는 전체(메인 병합 게이트).

실제 앱 경로: 공용 닫힘 전환은 모든 `ui_dialog` 소비자(`main.rs → NativeApplication`의 각 대화상자 경로)가 같은 `Presences` plugin을 지납니다. 파일 이력은 `main.rs → NativeApplication → domains/git.rs show_git_file_history → ui_dialog::drawer`이고 App 검사가 팔레트·탭 메뉴·탐색기 메뉴 세 경로로 엽니다.
