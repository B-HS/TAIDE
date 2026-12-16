# 2026-12-16 native lane fix-desktop-19 2/4: files

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19`(브랜치 `lane/fix-desktop-19`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`. 시작 시 앞 묶음(registry-view)의 미커밋 변경 22개 파일과 새 파일 2개가 있었고 그대로 두고 이어서 작업했습니다.
- 대상: k19-new-untitled, k19-save-as, k19-save-all
- 정본 결정: `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`(메인 채택 표의 동작·이유는 그대로 구현)
- 출발 구조: 앞 묶음 QA `2026-12-16-native-lane-fix-desktop-19-registry-view.md` 3.2절(`NATIVE_ADDITIONS` 한 곳 선언, 등록부 꼬리, 전수 검사 기대표)
- GUI·실제 OS 대화상자는 실행하지 않았습니다. 저장 대화상자는 주입 포트 `editor_state.save_picker` 로만 검사했습니다.

`APP` = `native/taide-native-app/src`, `UI` = `native/taide-native-ui/src`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| k19-new-untitled | partial(2026-12-17 리뷰 반영으로 고침. mac 은 완료. 다른 OS 의 Ctrl+N 이 명령 목록의 ⌃N 다음 키를 가림, 7.1절 사용자 결정. 처음 판정 fixed 는 다른 OS 소유자 판정이 틀렸음) | `UI/keymap.rs`(`NATIVE_ADDITIONS` 항목), `UI/keymap-defaults.json`, `UI/keybinding-commands.json`, `UI/command-registry.rs`(`Run::NewUntitled`), `APP/shell_keymap.rs` | 앱 `file_command_tests::실제_app_cmd_n은_빈_pane_포커스에서_그_pane에_활성_untitled_탭을_하나_열고_팔레트_실행도_같은_pane에_하나_더_연다`, `…프로젝트가_없을_때_cmd_n은_터미널_열기와_같은_프로젝트_먼저_열기_안내만_보인다`, `…탐색기_포커스의_cmd_n은_탐색기의_새_파일_입력을_시작하고_untitled_탭을_만들지_않는다`, `editor_actions_tests::실제_app_편집기_본문의_cmd_n은_같은_pane에_새_untitled_탭을_하나_열어_활성으로_두고_본문을_바꾸지_않는다`(6절), 전수 검사 5건(`OpensUntitled`, 49행), `command_dispatch::tests::명령_실행은_keymap액션과_명령을_같은_typed_intent로_해석한다` |
| k19-save-as | fixed | 위 자료 파일들(`Run::SaveActiveTabAs`), `UI/intents/editor.rs`(`RequestSaveTabAs`), `APP/shell_keymap.rs`, `APP/domains/editor.rs`(`save_file_tab_as`, `Command::SaveFileAs`, `Reply::FileSavedAs`), `APP/save.rs`(`save_copy`) | 앱 `file_command_tests::실제_app_shift_cmd_s는_취소하면_그대로이고_다른_경로를_고르면_지금_내용을_써서_같은_pane에_보통_탭으로_열며_원래_탭과_파일은_그대로_둔다`, `…shift_cmd_s에서_지금_경로를_고르면_cmd_s처럼_저장해_변경_표시가_사라지고_새_탭을_열지_않는다`, `…untitled_탭의_shift_cmd_s는_기존_untitled_저장으로_그_탭을_고른_경로의_파일로_바꾸고_탭을_더하지_않는다`, `…shift_cmd_s의_프로젝트_밖_경로와_쓰기_실패는_untitled_저장과_cmd_s의_쓰기와_같은_오류_toast를_내고_새_탭을_열지_않는다`, `missing_draft_tests::실제_원본이_사라진_초안_탭의_shift_cmd_s는_초안_저장_버튼과_같은_저장_대화상자와_저장을_탄다`, 전수 검사 5건(`AsksSavePath`, 터미널 열은 무동작) |
| k19-save-all | partial(구현·검사 완료. 남은 것: 재시작 뒤 한 번도 표시되지 않아 문서가 메모리에 없는 hot-exit 초안 탭은 저장하지 않음, 4.3절) | 위 자료 파일들(`Run::SaveAllTabs`), `UI/intents/editor.rs`(`SaveAllTabs`), `APP/shell_keymap.rs`, `APP/domains/editor.rs`(`save_all_file_tabs`) | 앱 `file_command_tests::실제_app_option_cmd_s는_두_프로젝트_두_pane_보조_창의_변경_파일_탭을_모두_저장하고_untitled와_충돌_탭과_쓰기_실패_탭만_남긴다`, 전수 검사 5건(`Saves`, 터미널 열은 저장할 것 없음 무동작) |

명령 id 는 결정 표의 제안(`file.newUntitled`, `file.saveAs`, `file.saveAll`)이 등록부의 기존 관례(`file.quickOpen` 이 분류 `keymap.category.file`)와 맞아 그대로 확정했습니다. 세 명령 모두 `keymap.category.file`("File: …") 분류입니다.

## 2. 원본 근거

- 원본 키맵 `src/shared/lib/keymap/keymap.ts` 97-243 `APP_KEYMAP` 41개에 ⌘N·⇧⌘S·⌥⌘S 가 없습니다. 원본에 없는 추가이고 근거는 2026-12-16 사용자 지시와 메인 채택 표입니다.
- 새 파일: 원본 탭 막대 메뉴 `src/features/tab/tab-bar-menu-items.ts` 44행 `tab.newUntitledFile`, native `UI/shell.rs` 의 `intents::editor::Intent::NewUntitled { project, pane }` → `APP/domains/editor.rs` `Command::NewUntitled`(`layout_open_untitled(project, Some(pane))`). 새 명령은 이 intent 를 포커스된 pane 으로 그대로 냅니다.
- 다른 이름으로 저장: 원본 `src/widgets/editor-pane/untitled-pane.tsx` 122-135행 `handleSaveAs`(`save({ defaultPath, title: t('tab.saveAsTitle') })` → `saveFile` → 실패 `toast.error(describeIpcError(error))`), `editor-pane.tsx` 202-219행 `handleSaveMissingSourceDraft`(`save({ defaultPath: path, title })` → ⌘S 와 같은 `saveFile` → 다른 경로면 `openFileTab({ path: selected, preview: false })`). native 는 같은 동작을 `APP/domains/editor.rs` `save_untitled`·`save_missing_draft` 로 이미 갖고 있습니다.
- ⌘S: native `APP/domains/editor.rs` `request_tab_save` → `APP/save.rs` `keymap_request` → 파일 탭은 `Command::Save { path, snapshot }`(`prepare_editor_submission` 의 서식·정리·코드 동작, `file_sync::save_snapshot` → `taide_runtime::file_actions::save_file_within_open_projects`), untitled 는 `save_untitled`. 원본 `use-editor-file-persistence.ts` 361-412행 `handleSave` 도 디스크 충돌을 묻지 않고 씁니다.

## 3. 구조에 더한 방법

앞 묶음 3.2절 구조 그대로 더했습니다.

- `UI/keymap.rs` `NATIVE_ADDITIONS` 를 5 → 8개로(세 항목 모두 `AddedCommand::Appended`, `when` 없음). `UI/keymap-defaults.json` 끝에 같은 순서로 세 항목(46 → 49개), `UI/keybinding-commands.json` 끝에 세 명령(215 → 218개, `keymapId` 없음, 같은 id 의 키맵 항목이 기본 키).
- `UI/command-registry.rs` `execution()`: `"file.newUntitled" => Run::NewUntitled`, `"file.saveAs" => Run::SaveActiveTabAs`, `"file.saveAll" => Run::SaveAllTabs`(native-host). 활성은 모두 `Enablement::Always`(quick-open 과 같은 포커스 규칙, 메인·보조 창 모두).
- 원본 대조 검사는 고치지 않았습니다. 등록부·키맵·키 바인딩 편집기 검사는 선언에서 기대값을 만들어 그대로 통과했고, 다른 OS 라벨 겹침 표(`NON_MAC_LABEL_OVERLAPS`, fixture 표 `ADDED_CONFLICTS`)는 바뀌지 않았습니다(7절).
- 전수 검사 기대표(`APP/application-shortcut-audit-tests.rs` `expectation`)에 세 행을 더했습니다. 자료를 순회하므로 기대가 빠지면 `panic!("no audit expectation for …")` 로 실패합니다.

## 4. 구현

### 4.1 k19-new-untitled (⌘N)

- `APP/shell_keymap.rs` `intent`: 프로젝트가 없으면 `Run::OpenTerminalTab` 과 같은 팔에서 `ShellIntent::ShowOpenProjectNotice`(toast `app.openProjectFirst`), 있으면 창의 트리(메인 또는 보조 창)에서 포커스된 pane 으로 `intents::editor::Intent::NewUntitled { project, pane }`. 탭 막대 메뉴의 New File 과 같은 intent·같은 처리기입니다.
- 탐색기 포커스: 탐색기 트리(`UI/explorer.rs` `key_press`)가 UI 패스에서 ⌘N 을 먼저 소비하고(`input.events.retain`), 앱 창 키맵(`APP/application.rs` `route_window_keys`)은 그 뒤에 남은 이벤트만 봅니다. 그래서 코드 변경 없이 탐색기 새 파일이 먼저이고 명령은 실행되지 않습니다(검사로 확인).

### 4.2 k19-save-as (⇧⌘S)

`APP/shell_keymap.rs` 가 활성 탭 종류로 나눕니다: 파일 탭 → `Intent::RequestSaveTabAs(tab)`, untitled → ⌘S 와 같은 `Intent::RequestSaveTab(tab)`(= `save_untitled`, 새 경로를 만들지 않음), 그 밖(터미널, 미리보기, 설정 등) → `None`(무동작).

`APP/domains/editor.rs` `save_file_tab_as`:

1. 탭의 프로젝트·pane·경로를 찾음. 원본이 사라진 초안 탭이면 초안 띠의 Save As 버튼과 같은 `save_missing_draft` 로 넘김(그 탭의 저장 경로는 그것뿐이고 원본 `editor-pane.tsx` 202행이 같은 동작). 문서가 메모리에 없으면 무동작.
2. 저장 대화상자: 주입 포트 `save_picker`, `SaveRequest { directory: 지금 파일의 폴더, name: 지금 파일 이름, title: tab.saveAsTitle }`(기본 경로 = 지금 파일 경로). 취소면 끝.
3. 고른 경로를 `root_guard::resolve_owning_project` 로 검증, 실패하면 `toasts.ipc_error`(4.4절, untitled 저장과 같은 결과).
4. 지금 경로와 같으면(정규화 비교) ⌘S 와 같은 `request_tab_save(tab, Some(document))`.
5. 다른 경로: 열린 문서가 그 경로를 저장하지 않은 채 들고 있으면 `DIRTY_SAVE_DESTINATION_REFUSED`(untitled·초안 저장과 같은 거절), 아니면 `flush_dirty` 뒤 `store.save_snapshot(document)`(편집기의 지금 내용, 저장하지 않은 변경 포함)으로 `Command::SaveFileAs { project, pane, destination, snapshot }`.
6. 작업자 `APP/save.rs` `save_copy`: 크기 정책, 소유 프로젝트 재검증, 목적지의 hot-exit 초안·저장하지 않은 탭 거절(untitled 저장과 같은 문구), 쓰기는 ⌘S 가 쓰는 `taide_runtime::file_actions::save_file_within_open_projects`(프로젝트 안 경로 검증, 원자적 쓰기, self-write 표시, 오류 변환), 쓴 파일을 다시 열어 돌려줌.
7. 응답 `Reply::FileSavedAs`: 성공이면 목적지가 이미 깨끗한 문서로 열려 있을 때 `refresh_clean_file`(초안 저장의 `MissingDraftSaved` 와 같은 처리), 이어 `Command::OpenFileTab { project, pane: Some(pane), path, preview: false }` 로 같은 pane 에 보통 탭으로 열고 활성. 실패면 `self.report(&error)`(⌘S 의 `Reply::Saved` 실패와 같은 `ipc_error` toast), 탭을 열지 않음.

원래 탭: 문서·변경 표시·뷰를 건드리지 않습니다. ⌘S 의 서식 적용(`format_on_save`, 코드 동작, 줄 끝 공백 정리·마지막 줄바꿈)은 `prepare_editor_submission` 의 `Command::Save` 경로에서만 일어나므로 다른 경로로 쓰는 내용에는 적용되지 않고 원래 탭 내용도 바뀌지 않습니다(검사는 `trim_trailing_whitespace_on_save` 를 켠 채 줄 끝 공백이 그대로 쓰이고 원래 문서가 그대로임을 단언).

### 4.3 k19-save-all (⌥⌘S)

`APP/domains/editor.rs` `save_all_file_tabs`: 모든 프로젝트 레이아웃의 모든 트리(`all_roots` = 메인 + 보조 창)의 탭 중 `TabKind::File` 이고, 원본이 사라진 초안이 아니며, 문서가 `files` 에 올라 있는 탭을 모읍니다. 충돌 상태 문서를 빼고, 같은 문서는 한 번만, 저장하지 않은 변경이 있는 문서만 탭마다 ⌘S 와 같은 `request_tab_save(tab, Some(document))` 로 저장합니다. 활성 탭이 아닌 탭도 문서가 메모리에 있으면 같은 snapshot(`store.save_snapshot`)을 얻으므로 포함됩니다(편집기 표면이 떠 있을 필요 없음, 탭 닫기 확인의 Save 와 같은 방식). 저장 하나하나가 따로 `Command::Save` 로 제출되므로 한 탭의 실패는 그 탭의 `Reply::Saved` 오류 toast 로 끝나고 다른 탭을 막지 않습니다. 저장할 것이 없으면 아무것도 제출하지 않습니다.

모두 저장이 건너뛰는 상태(⌘S 코드에서 확인):

| 상태 | ⌘S 가 그 탭에서 하는 일(코드) | 모두 저장 | 근거 |
| --- | --- | --- | --- |
| untitled 탭 | `keymap_request` → `KeymapSave::Untitled` → `save_untitled` 저장 대화상자 | 건너뜀(변경 표시 유지) | 결정 표 |
| 원본이 사라진 초안(`missing_drafts`) | 문서가 `files` 에 없어 `keymap_request` 가 `Ok(None)`. 저장은 초안 띠의 Save As(대화상자)뿐 | 건너뜀 | 대화상자가 필요한 상태 |
| 디스크와 충돌(`store.has_disk_conflict`, 충돌 띠 `ChangedOnDisk`) | ⌘S 자체는 묻지 않고 덮어씀(원본 `handleSave` 도 같음). 다만 탭에 "디스크 보기 / 내 것 유지" 선택을 묻는 충돌 띠가 떠 있음 | 건너뜀(변경 표시 유지, 디스크 내용 유지) | 묶음 지시의 검사 조건("충돌 상태 탭은 그대로"). 보이지 않는 탭의 충돌 선택을 사용자 대신 "내 것 유지"로 정하지 않기 위함. 5절 |
| hot-exit 초안 복원 충돌(`restore_notices` 의 `MirrorRestoredConflict`) | 위와 같음(충돌 띠) | 건너뜀 | 같은 충돌 띠 |
| 읽기 전용 문서 | `save_snapshot` 이 `ReadOnly` → 저장 실패 toast | 따로 거르지 않음(읽기 전용은 편집할 수 없어 변경이 생기지 않음. 생기면 ⌘S 와 같은 toast) | ⌘S 와 같은 처리 |
| 설정 JSON 등 앱 파일 탭(`TabKind::AppFile`) | `save_settings_app_file` 의 앱 파일 쓰기 | 대상 아님 | 결정 표·묶음 지시의 범위가 파일 탭의 `Command::Save` |
| 문서가 메모리에 없는 탭 | 활성 탭이 아니면 ⌘S 를 받을 수 없음 | 건너뜀 | 아래 남은 범위 |

남은 범위(unresolved): 재시작 뒤 hot-exit 초안으로 복원돼 변경 표시가 있지만 한 번도 표시되지 않은 탭은 문서가 로드되지 않아(`files` 에 없음, 로드는 편집기 표면이 그 탭을 그릴 때 `load_files` 로 일어남) 모두 저장이 저장하지 않습니다. 재현: 파일 두 개를 같은 pane 에서 고치고 저장하지 않은 채 종료 → 재시작 → 활성 탭이 아닌 쪽을 한 번도 누르지 않고 ⌥⌘S → 그 탭은 변경 표시가 남음. 탭 닫기 확인의 Save 는 이 경우 `Command::SaveMirroredTab` 으로 초안 내용을 쓰지만, 그것은 ⌘S 경로(서식 적용 포함)가 아니라서 지시대로 저장 경로를 넓히지 않았습니다.

### 4.4 untitled 저장의 프로젝트 밖 경로 (먼저 확인한 것)

- 코드: `save_untitled`(`APP/domains/editor.rs`)와 `save_missing_draft` 는 대화상자 직후 `resolve_owning_project` 가 실패하면 `toasts.ipc_error` 를 띄우고 끝냅니다(쓰기 없음, 탭 변화 없음). 작업자 `untitled::prepare_save` 도 같은 검증을 다시 합니다.
- 기존 검사: `missing_draft_tests::실제_초안_저장_오류는_목적지와_최신_mirror를_보호하고_새_초안을_다시_표시한다` 의 `outside` 경우(프로젝트 밖 경로 → 저장 없음, 파일 생기지 않음).
- 다른 이름으로 저장도 같은 자리에서 같은 함수로 같은 toast 를 냅니다(허용하지 않음). 검사 `…프로젝트_밖_경로와_쓰기_실패는_…` 가 toast 문구를 `describe_error(resolve_owning_project 의 오류)` 와 같다고 단언합니다.

## 5. 새 문구 키와 원본과 다르게 둔 점

| 키 | en | ko | ja | 이유 |
| --- | --- | --- | --- | --- |
| `keymap.saveAll` | Save All | 모두 저장 | すべて保存 | 뜻이 맞는 기존 키가 없음. 같은 분류의 `keymap.save`("Save"/"저장"/"保存") 형식을 따름 |

`file.newUntitled` 는 기존 `tab.newUntitledFile`("File: New File"), `file.saveAs` 는 기존 `tab.saveAsTitle`("File: Save As")을 그대로 씁니다. 세 카탈로그에 같은 키를 알파벳 순서 자리에 넣고, 카탈로그 검사가 요구하는 `crates/taide-locale/src/service.rs` `MESSAGE_NAMESPACES` 의 `keymap` 이름공간에 `saveAll` 을 더했습니다(앞 묶음과 같은 방식).

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| ⌘N·⇧⌘S·⌥⌘S 기본 키, 세 명령 | 없음 | 있음 | 2026-12-16 사용자 지시, 메인 채택 표 |
| 다른 이름으로 저장 뒤 탭을 여는 곳 | 초안 저장은 `openFileTab(target: null)`(기본 pane) | 원래 탭의 pane | 결정 표("같은 pane 에 탭으로 엶") |
| 모두 저장의 충돌 탭 | 없음(⌘S 는 충돌에서도 덮어씀) | 건너뜀 | 4.3절 표. 묶음 지시의 검사 조건 |
| 다른 OS 키 | 없음 | Ctrl+N, Ctrl+Shift+S, Ctrl+Alt+S(⌘→Ctrl 치환) | Ctrl+Shift+S·Ctrl+Alt+S 는 다른 OS 에서도 기존 키와 겹치지 않음. Ctrl+N 은 명령 목록의 cmdk vim 키 ⌃N(다음)과 같은 조합이고 앱 키가 먼저 받음(7.1절, 2026-12-17 리뷰 반영에서 고침. 처음 적은 "세 키 모두 겹치지 않음"은 틀렸음). Linux·Windows 터미널의 Ctrl+N(셸 다음 기록)은 `when` 없는 앱 키가 먼저 받음(원본의 quick-open Ctrl+P 와 같은 규칙, 결정 표 "공통"). Windows 의 AltGr 배열에서 Ctrl+Alt+S 는 13절 |

## 6. 실패 검사 → 통과 기록, 기존 검사를 바꾼 이유

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `command_registry::tests::command_registry는_원본_전체명령의_…`(선언·자료만 더하고 실행 경로 없음) | 실패: 꼬리 세 명령 `"isUnavailable": Bool(true)`(기대 false) | `execution()` 연결 뒤 통과 |
| UI `keymap::audit_tests::추가한_단축키는_…`(같은 시점) | 실패: `file.newUntitled`(행이 실행 경로 없음, 588행 `!row.is_unavailable`) | 통과(소유자 없음, 7절) |
| UI `keymap::audit_tests::키바인딩_편집기의_모든_기본_키는_포커스별로_원본_우선순위대로_실행된다`(같은 시점) | 실패: 실행되는 키 집합에 `file.newUntitled`·`file.saveAll`·`file.saveAs` 없음 | 통과 |
| UI 위 필터 전체(`keymap keybinding command_registry command_palette`) | 113건 중 3건 실패 | 114건 통과(새 검사 `파일_세_명령은_…` 포함) |
| 앱 `file_command_tests` 첫 실행(구현 뒤 처음 쓴 검사) | 8건 중 3건 실패, 모두 검사 쪽 결함: 빈 pane 검사의 시작 레이아웃이 비어 있지 않음(`default_layout` 의 Welcome 탭), 탐색기 검사가 탐색기 새 파일이 여는 탭까지 "변화 없음"으로 단언, 모두 저장 검사의 저장소 직접 편집이 탭 변경 표시를 보내지 않음(`phase=every edit marks its tab`) | 빈 leaf 로 시작, 더해진 탭이 만든 파일 탭뿐임을 단언, 편집 뒤 편집기 표면이 보내는 것과 같은 `Command::SetDirty` 제출. 8건 통과 |

앱 실제 App 검사(`file_command_tests`, 초안 탭 ⇧⌘S 검사)는 구현을 먼저 넣은 뒤 썼습니다. 그래서 그 검사들의 구현 전 실패 출력은 없고, 제품 코드를 되돌려 재현하지 않았습니다(04 문서 1.3). 구현 전 상태의 근거는 기준선 실행에서 ⌘N 무동작을 고정한 아래 기존 검사가 통과한 것과 위 UI 실패입니다.

기존 검사를 바꾼 이유:

| 검사 | 바꾼 것 | 이유 |
| --- | --- | --- |
| 앱 `editor_actions_tests::실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다`(`APP/application-editor-actions-tests.rs`) | 이름을 `…cmd_n은_같은_pane에_새_untitled_탭을_하나_열어_활성으로_두고_본문을_바꾸지_않는다` 로 바꾸고, ⌘N 뒤 untitled 탭이 하나 늘어 원래 pane 에서 활성이며 본문 글자는 그대로임을 단언 | 공통 규칙 9. 기준선(168건)에서 옛 단언으로 통과했고, 새 결정(⌘N = 새 파일)에서는 옛 단언이 틀림. "본문을 바꾸지 않음" 단언은 유지. 쓰이지 않게 된 `HostCommand` import 를 지움 |
| 앱 `save::tests::save_keymap은_재지정_실제_editor와_등록문서_host_저장을_연결한다`(`APP/save.rs`) | "⌘S 에 수식 키를 더한 키는 저장이 아니다" 예의 키 ⇧⌘S → ⌥⇧⌘S | 고친 뒤 첫 필터 실행에서 `left: ["save", "save", "file.saveAs"] right: ["save", "save"]` 로 실패. ⇧⌘S 가 `file.saveAs` 기본 키가 되어 앱 키맵이 먼저 받음(원본 우선순위 그대로). 단언("save" 가 두 번뿐)은 그대로 두고 어떤 기본 키도 없는 같은 뜻의 키로 바꿈(앞 묶음 5.1절 ⌘J 와 같은 처리) |
| 앱 `command_dispatch::tests` `PROJECTLESS_KEYMAP_ACTIONS` | 17 → 20(세 명령) | 세 명령은 활성 `Always` 라 프로젝트 없이도 받음(⌘N 은 안내, 나머지는 무동작) |
| 앱 전수 검사 도우미 `default_strokes`·`press_default` | `APP/application-view-toggle-shortcut-tests.rs` 에서 부모 `APP/application-shortcut-audit-tests.rs` 로 옮김 | 두 자식 모듈이 함께 씀. 동작 변경 없음 |

## 7. 키 소유자 검사 결과

UI `keymap::audit_tests::추가한_단축키는_…`(mac, 비 mac 각각: 앱 키맵 모든 항목, 편집기 키맵 mac·win·linux 와 `decide_editor`, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, macOS 시스템 단축키 8개)가 세 키 모두 그 범위에서 소유자 없음으로 통과했습니다. 키 바인딩 편집기 fixture 의 충돌 표(`ADDED_CONFLICTS`)와 다른 OS 라벨 겹침(`NON_MAC_LABEL_OVERLAPS`)은 늘지 않았습니다(원본 카탈로그에 S·N 으로 끝나는 mac 라벨이 없음). 이 검사와 아래 코드 대조는 명령 목록 공용 키(`UI/ui-command-list.rs` `navigation`)를 보지 않았고, 2026-12-17 리뷰 반영에서 그 키를 보는 검사를 더해 비 mac Ctrl+N 의 겹침을 찾았습니다(7.1절).

| 키 | mac | 비 mac | 코드 대조(고정 키) |
| --- | --- | --- | --- |
| ⌘N / Ctrl+N | 소유자 없음(명령 목록의 ⌃N 은 ⌘N 과 다른 조합) | 앱·편집기 키맵·키 바인딩 편집기 행·위젯에는 없음. 명령 목록(팔레트·quick-open·git 브랜치·프로젝트 표시·설정 선택기)의 cmdk vim 키 ⌃N(다음)과 같은 조합이고 앱 키가 먼저 받음(7.1절. 처음 판정 "소유자 없음"은 틀렸음) | 탐색기 ⌘N(새 파일)은 결정된 예외이고 탐색기가 먼저 소비(검사). 편집기 위젯의 ⌃N(mac 자동완성·코드 동작·시그니처 다음)은 ⌘N 과 다른 조합. 터미널 고정 키 없음(셸 Ctrl+N 은 5절) |
| ⇧⌘S / Ctrl+Shift+S | 소유자 없음 | 소유자 없음 | 앱 ⌘S(`save`)·⌘K ⌘S 와 다른 조합 |
| ⌥⌘S / Ctrl+Alt+S | 소유자 없음 | 소유자 없음 | 없음. mac 에서 ⌘ 가 있어 글자 이벤트가 없음. Windows 의 AltGr 은 Ctrl+Alt 로 보고되므로 AltGr+S 가 글자를 넣는 배열(예: 폴란드어 ś)에서 모두 저장이 함께 실행될 수 있음(실행 확인 없음, 13절 테스트 부채·사용자 결정) |

### 7.1 다른 OS 의 명령 목록 키 겹침 (unresolved, 사용자 결정, 2026-12-17 리뷰 반영)

registry-view QA 6.3절과 같은 항목이고 근거·순서·원본 대조·선택지는 그 절에 있습니다. 요약: 다른 OS 에서 `file.newUntitled` 의 Ctrl+N 은 명령 목록(commands-ui-71 의 cmdk vim 키)의 ⌃N 다음 키와 같은 조합이고, 앱 창 키맵이 `show_overlays` 보다 먼저 돌아(원본 `window` capture 리스너와 같은 우선순위) 목록이 열린 채 Ctrl+N 을 누르면 untitled 탭이 열리고 목록은 움직이지 않습니다. mac 은 ⌘N 이라 겹치지 않습니다. 키 표는 메인 결정이라 바꾸지 않았고 UI `keymap::audit_tests::추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다` 가 이 겹침을 정확히 고정합니다.

## 8. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1188 통과(앞 묶음 마지막 실행, 이 묶음 시작 때 작업 트리와 같은 입력이라 재사용) | 38 바이너리 1189 통과, 실패 0(34 제외). lib 596 → 597(+1 새 검사 `파일_세_명령은_…`) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- keymap commands shortcut_audit untitled save tab auxiliary --test-threads=2 --skip <휴지통 3건>` | 168 통과, 실패 0, 1279 제외, 115.66초 | 176 통과, 실패 0, 1280 제외, 99.15초(+8 은 `file_command_tests`. 전수 검사 5건은 49행. ⌘N 검사는 이름을 바꿔 같은 수) |

## 9. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19` 를 붙였습니다. `…` 는 worktree 입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --lib -- keymap keybinding command_registry command_palette`(자료만 더한 뒤) | 101 | 113건 중 3건 실패(6절) |
| 같은 명령(실행 경로 연결 뒤) | 0 | 114 통과 |
| 앱 `cargo test --quiet --lib -- file_command_tests --test-threads=2`(첫 실행) | 101 | 8건 중 3건 실패(6절, 검사 쪽 결함) |
| 같은 명령(검사 고친 뒤) | 0 | 8 통과, 1.83초 |
| 앱 `cargo test --quiet --lib -- keymap commands shortcut_audit untitled save tab auxiliary --test-threads=2 --skip <휴지통 3건>`(첫 실행) | 101 | 176 중 175 통과. 실패 1건 `save::tests::save_keymap은_…`(6절, ⇧⌘S 를 빈 키로 쓰던 기존 검사) |
| 앱 `cargo test --quiet --lib -- save_keymap은 missing_draft_tests file_command_tests --test-threads=2`(위 검사 고치고 초안 탭 ⇧⌘S 검사 더한 뒤) | 0 | 14 통과 |
| UI·앱 `cargo fmt` | 0 | 바꾼 파일은 이 lane 파일뿐(`git status`, fix-desktop-11 목록 파일 없음) |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1189 통과, 실패 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | vendored egui 기존 deprecated 경고 1건뿐 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | vendored eframe·wry 기존 경고뿐(앱 소스 진단 없음) |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets` | 0 | 같은 기존 경고뿐 |
| 루트 `cargo test --quiet --manifest-path …/Cargo.toml -p taide-locale` | 0 | 20 통과(새 키 등록 포함) |
| UI·앱·`-p taide-locale` `cargo fmt -- --check` | 0, 0, 0 | 통과 |
| 앱 `cargo test --quiet --lib -- keymap commands shortcut_audit untitled save tab auxiliary --test-threads=2 --skip <휴지통 3건>`(마지막 코드) | 0 | 176 통과, 실패 0, 1280 제외, 99.15초. 흔들려 재실행한 검사 없음(보조 창 theme preview 시간 초과도 나오지 않음). `string_audit` 는 `commands` 필터에 들어 있음 |

초안 탭 ⇧⌘S 검사(`missing_draft_tests::실제_원본이_사라진_초안_탭의_shift_cmd_s는_…`)는 위 필터 이름에 걸리지 않아 바로 위의 14건 실행에서만 돌았습니다(마지막 코드와 fmt 차이만 있음).

셸 명령 하나는 규칙과 달리 파이프로 출력을 걸렀습니다(UI 첫 실패 실행의 `2>&1 | grep -v`). 검사 결과에는 영향이 없고 이후 명령은 파이프 없이 실행했습니다.

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), 필터 없는 앱 전체, 휴지통 검사, 비 mac 실행.

## 10. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 파일 탭 편집기 본문, 터미널 탭, 빈 pane 에 각각 초점을 두고 ⌘N | 그 pane 에 "Untitled-N" 탭이 하나 생기고 활성 | 4.1 |
| 명령 팔레트에서 "File: New File" 실행 | 포커스된 pane 에 untitled 탭 | 4.1 |
| 탐색기 트리를 누른 뒤 ⌘N | 탐색기의 새 파일 이름 입력이 나타남, untitled 탭은 생기지 않음 | 4.1 |
| 프로젝트가 없는 Welcome 화면에서 ⌘N | "프로젝트를 먼저 여세요" 안내(터미널 열기 키와 같은 안내) | 4.1 |
| 파일을 고친 뒤(저장하지 않음) ⇧⌘S → 같은 폴더에 다른 이름 | 대화상자 제목 "다른 이름으로 저장", 기본 이름이 지금 파일 이름. 새 파일이 같은 pane 에 활성 탭(이탤릭 아님)으로 열리고 고친 내용이 들어 있음. 원래 탭은 변경 표시(점) 유지, 원래 파일 디스크 내용 그대로 | 4.2 |
| ⇧⌘S 에서 지금 파일 경로 그대로 저장(덮어쓰기 확인) | ⌘S 와 같이 저장, 변경 표시 사라짐, 새 탭 없음 | 4.2 |
| ⇧⌘S 대화상자 취소 | 아무 변화 없음 | 4.2 |
| untitled 탭에서 ⇧⌘S | 기존 untitled 저장과 같이 그 탭이 고른 파일로 바뀜(탭이 늘지 않음) | 4.2 |
| 원본 파일이 지워진 초안 탭에서 ⇧⌘S | 초안 띠의 "다른 이름으로 저장" 버튼과 같음 | 4.2 |
| ⇧⌘S 로 열린 프로젝트 밖 폴더 선택 | 오류 toast, 파일 생기지 않음(untitled 저장과 같음) | 4.4 |
| 두 프로젝트를 나란히 열고 각 pane·보조 창의 파일 여러 개를 고친 뒤(일부는 다른 탭으로 가려 둠) ⌥⌘S | 고친 파일 탭이 모두 저장되고 변경 표시가 사라짐. untitled 탭과 "디스크에서 바뀜" 띠가 뜬 탭은 그대로 | 4.3 |
| 키 바인딩 편집기에서 세 행(File: New File, File: Save As, File: Save All) 재지정·초기화·해제 | 새 키로만 동작, 초기화하면 ⌘N·⇧⌘S·⌥⌘S | 3 |

## 11. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 비 mac 실제 App | Linux·Windows 에서 Ctrl+N·Ctrl+Shift+S·Ctrl+Alt+S | 이 환경은 mac. UI 검사가 비 mac 키 판정과 소유자를 단언 | 터미널 Ctrl+N 이 앱 키가 됨(5절) | 비 mac 배포 검증 때 |
| 실제 OS 저장 대화상자 | rfd `save_file` 의 기본 폴더·이름 표시, 덮어쓰기 확인 | 실제 대화상자를 띄우지 않음(주입 포트만) | 낮음(요청 값은 검사로 단언) | 사용자 실기 때 |
| 모두 저장의 `MirrorRestoredConflict` 건너뜀 | hot-exit 초안을 복원했는데 디스크가 바뀐 탭에서 ⌥⌘S | 검사는 `ChangedOnDisk` 충돌만 만듦 | 낮음(같은 조건식의 다른 갈래) | 복원 충돌 보고 때 |
| 모두 저장 검사의 편집 방식 | 저장소 직접 편집 + 편집기 표면과 같은 `SetDirty` 제출 | 두 프로젝트·보조 창의 편집기마다 초점을 옮겨 타자하는 하네스가 없음 | 낮음(저장 판정은 저장소의 변경 상태를 봄) | 편집 경로가 바뀔 때 |
| 보조 창의 편집기 밖 초점 열, `main_unfocused_step` | fix-desktop-16 QA 9절 부채 그대로 | 같음 | 같음 | 같음 |

## 12. 바꾼 파일과 사유, 가져다 쓴 검사 도우미

| 파일 | 사유 |
| --- | --- |
| `UI/keymap.rs`, `UI/keymap-defaults.json`, `UI/keybinding-commands.json` | 세 항목·세 명령(3절) |
| `UI/command-registry.rs` | `Run::NewUntitled`·`SaveActiveTabAs`·`SaveAllTabs`, `execution`, 검사(새 1건, 실행경로 구분 검사의 제외 팔) |
| `UI/intents/editor.rs` | `RequestSaveTabAs(TabId)`, `SaveAllTabs` |
| `APP/shell_keymap.rs` | `Run` → intent(4.1·4.2·4.3) |
| `APP/domains/editor.rs` | `Command::SaveFileAs`, `Reply::FileSavedAs`, `save_file_tab_as`, `save_all_file_tabs`, intent 처리 |
| `APP/save.rs` | 작업자 쓰기 `save_copy`·`SavedCopy`, 기존 검사의 빈 키 ⇧⌘S → ⌥⇧⌘S(6절) |
| `APP/command-dispatch.rs` | 검사(무프로젝트 목록, typed intent 단언) |
| `APP/application-shortcut-audit-tests.rs` | 기대표 세 행, `Probe` 의 `untitled`·`save_requests`, 주입 저장 대화상자, 공용 도우미, 새 검사 모듈 선언 |
| `APP/application-view-toggle-shortcut-tests.rs` | 공용 도우미를 부모로 옮김(동작 무변경) |
| `APP/application-file-command-shortcut-tests.rs`(새 파일, 전수 검사 모듈의 자식) | 실제 App 검사 8건 |
| `APP/application-editor-actions-tests.rs` | ⌘N 검사를 새 결정에 맞게 바꿈(6절). fix-desktop-11 목록 파일 아님 |
| `APP/application-missing-draft-tests.rs` | 초안 탭 ⇧⌘S 검사 1건. fix-desktop-11 목록 파일 아님 |
| `crates/taide-locale/resources/locales/{en,ko,ja}.json`, `crates/taide-locale/src/service.rs` | `keymap.saveAll`(5절) |

가져다 쓴 검사 도우미(서명이 바뀌면 새 검사도 고쳐야 함): 전수 검사 모듈의 `Scene`·`launch_scene`·`prepare`·`probe`·`wait`·`settle`·`window_tree`·`is_first_file_dirty`·`leaf`·`strokes`·`key_events`·`launch_without_projects`·`step_until`, `application/project_rail_tests` 의 `Fixture`·`isolated_state`·`insert_project`·`project_ref`·`launch`·`step`, `application/auxiliary_window_tests` 의 `install_viewports`, `application/inlay_hints_tests` 의 `fixture_with_language`·`body_view`·`paint`·`key`·`wait`(fix-desktop-11 목록 파일 `application-inlay-hints-tests.rs`, 읽기만 함), `missing_draft_tests` 의 `main_fixture`.

## 13. 리뷰 반영 (2026-12-17)

차단 항목의 검사·실행 기록은 registry-view QA 13절에 한 번만 적었습니다(한 검사가 Ctrl+N·Ctrl+J 를 함께 고정). 이 묶음에 해당하는 판정입니다.

| 리뷰 항목 | 판정 | 반영 |
| --- | --- | --- |
| 차단: 다른 OS 의 `file.newUntitled` Ctrl+N 이 명령 목록 `ui_command_list::navigation` 의 ⌃N(다음)과 겹침, QA 7절 "소유자 없음" 이 틀림 | 맞음(검사로 확인: 처음 쓴 단언이 `left: [("view.togglePanel", Next), ("file.newUntitled", Next)] right: []` 로 실패) | 키 표는 바꾸지 않음(메인 결정, 공통 규칙 4). 7절 표·5절 다른 OS 행·1절 판정을 고치고 7.1절에 unresolved 로 적음. UI 검사 `추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다` 로 고정. 기능표 commands-ui-108 은 partial |
| 비차단: Windows AltGr 배열에서 Ctrl+Alt+S | 확인 불가(비 mac 실행 없음). 코드상 가능성은 맞음 | 아래 13.1, 7절 표, 테스트 부채 |
| 비차단: 다른 이름으로 저장이 ⌘S 의 "목적지 read-only" 검사를 하지 않음 | 결함 아님(원본과 같음) | 아래 13.2 |

### 13.1 Windows AltGr 과 Ctrl+Alt+S

- 원본 41개에는 `mod+alt` 글자 키가 없고(화살표뿐) `file.saveAll` 의 다른 OS 키 Ctrl+Alt+S 가 처음입니다. Windows 는 AltGr 을 Ctrl+Alt 로 보고하므로 AltGr+S 가 글자를 넣는 배열(예: 폴란드어 프로그래머 배열의 ś)에서 앱 키맵이 그 키를 모두 저장으로 받을 수 있습니다. `UI/keymap.rs` `claimed_text` 는 ctrl 이 없는 처리 키 뒤 글자만 삼키므로 글자도 함께 들어갈 수 있습니다. 실제로 어떤 이벤트가 오는지(egui-winit 이 그 배열에서 논리 키를 S 로 주는지, 글자 이벤트를 내는지)는 이 환경(mac)에서 확인하지 못했습니다.
- 판정: 결정 표의 키(⌥⌘S → 다른 OS Ctrl+Alt+S, 공통 규칙 5 의 ⌘ → Ctrl 치환)라 바꾸지 않았습니다. 사용자 결정 항목: (1) 그대로 둠(그 배열 사용자는 재지정·해제), (2) 다른 OS 기본 키 없음(`is_mac_only`, 전체 화면·뒤로·앞으로와 같은 처리).

### 13.2 다른 이름으로 저장의 목적지 read-only

- 코드: ⌘S 의 `APP/file_sync.rs` `save_snapshot` 은 쓰기 전에 `taide_file::service::open_file(..).read_only`(바이너리·큰 파일 등 편집기가 읽기 전용으로 여는 파일)면 거절합니다. 다른 이름으로 저장의 `APP/save.rs` `save_copy` 와 기존 untitled 저장 `untitled::prepare_save` 는 이 검사가 없고, OS 덮어쓰기 확인 뒤 그 파일을 덮어씁니다.
- 원본: 원본의 다른 이름으로 저장(`untitled-pane.tsx` `handleSaveAs`, `editor-pane.tsx` `handleSaveMissingSourceDraft`)과 ⌘S 가 모두 부르는 `saveFile` 은 `crates/taide-runtime/src/file_actions.rs` 73-79 `file_save` → `save_file_within_open_projects` 이고 목적지 read-only 검사가 없습니다. 목적지 검사는 프로젝트 안 경로, hot-exit 초안, 저장하지 않은 탭(native 가 untitled 저장과 같게 둠)입니다.
- 판정: 원본 `saveFile` 과 같은 동작이고 native ⌘S 의 read-only 검사는 읽기 전용 문서를 편집기가 저장하지 않게 하는 native 쪽 보호입니다. 고치지 않았습니다.

### 13.3 테스트 부채 추가

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 다른 OS 의 명령 목록 Ctrl+N | Windows·Linux 에서 팔레트를 열고 Ctrl+N | 이 환경은 mac. UI 검사가 키 판정과 앱 키 실행을, mac 전수 검사 팔레트 열이 "앱 키맵이 목록보다 먼저" 순서를 단언 | 사용자 결정(7.1) 전까지 목록 ⌃N 이 동작하지 않음 | 7.1 결정 뒤, 비 mac 배포 검증 때 |
| Windows AltGr+S | AltGr+S 가 글자를 넣는 배열에서 편집기에 그 글자 입력 | 비 mac 실행 없음 | 모두 저장이 실행되고 글자도 들어갈 수 있음 | 13.1 결정 뒤, Windows 배포 검증 때 |
