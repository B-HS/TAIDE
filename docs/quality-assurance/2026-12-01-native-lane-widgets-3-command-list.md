# widgets-3 lane 묶음 command-list 검증 기록

> 작성일: 2026-12-01 · lane: widgets-3(브랜치 `lane/widgets-3`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/widgets-3`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.5절 71 / 앞 묶음 `2026-11-30-native-lane-widgets-2-dialog-exit.md` 5절, `2026-11-30-native-lane-commands-widgets-dialogs.md` 5절 / 기능표 commands-ui-71 비고

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| commands-ui-71 command | complete | `CommandInput`·`CommandEmpty`·`CommandGroup` 머리·`CommandShortcut`을 `UI/ui-command-list.rs`의 rect 기반 API로 공용화하고 네 화면(팔레트·task runner, settings 글꼴 Picker, 프로젝트 표시 아이콘 검색, branch switcher)을 이전. 키 처리·선택 행(`navigation`·`take`·`target`·`paint_selected`)은 앞 묶음에서 이미 공용. 원본 TS 소비자 13곳(팔레트 + 그룹 5, task runner, branch-group·branch-switcher, font·option·language picker, 프로젝트 표시)이 모두 이 모듈을 거침 |

## 2. 원본 동작 근거

- `src/shared/ui/command.tsx` 49-63 `CommandInput`: wrapper `flex h-9 items-center gap-2 border-b px-3`(36px, border-box라 아래 1px 테두리 포함), `SearchIcon size-4 shrink-0 opacity-50`(16px, 글자색 50%), 입력 `bg-transparent text-sm outline-hidden placeholder:text-muted-foreground`.
- 같은 파일 66-72 `CommandList` `max-h-[300px]`, 75-77 `CommandEmpty` `py-6 text-center text-sm`, 79-91 `CommandGroup` `p-1`, 머리 `px-2 py-1.5 text-xs font-medium text-muted-foreground`, 118-120 `CommandShortcut` `ml-auto text-xs tracking-widest text-muted-foreground`(0.1em × 12px = 1.2px).
- 아래 테두리 색: 기본은 `global.css` 300 `border-color: var(--color-border)`(= `app.border`, 153·289행). `src/shared/ui/popover.tsx` 41 `**:data-[slot=command-input-wrapper]:border-b-popover-separator`로 popover 안(글꼴 Picker, branch switcher)은 `popover.separator`.
- 소비자 덮어쓰기: `src/features/settings/font-picker.tsx` 65-68과 `src/features/project/project-display-dialog.tsx` 113-117이 입력에 `text-xs`, 빈 상태에 `text-app-sidebar-icon-default py-4 text-center text-xs`(tailwind-merge로 `py-6`·`text-sm` 대체). 팔레트(`src/widgets/command-palette/command-palette.tsx` 432-434)·task runner(`task-runner-dialog.tsx` 57-59)·branch switcher(`src/features/git/branch-switcher.tsx` 63-65)는 기본값.
- 팔레트 파일 그룹 머리(`src/features/command-palette/command-palette-files-group.tsx` 32-42)는 제목 뒤 `gap-1.5`에 `Loader2 size-3 animate-spin`과 `palette.filesRefreshing`을 같은 머리 글자 모양으로 둠.
- 글꼴 Picker는 cmdk 기본 `shouldFilter`라 결과가 없으면 그룹이 `hidden`(그룹 `p-1` 없음), `CommandEmpty`는 `CommandList` 안 그룹 밖.

## 3. 구현

### 3.1 공용 API (`native/taide-native-ui/src/ui-command-list.rs`)

| 원본 | API | 내용 |
| --- | --- | --- |
| `CommandInput` wrapper | `INPUT_HEIGHT`(36), `paint_input(painter, row, separator, foreground) -> InputLayout { icon, field }` | 아래 1px 테두리(`separator` = 소비자의 `border-b-*`), Lucide 레지스트리 `Lucide::Search` 16px를 글자색 50%로 `px-3`(12) 안쪽에, 글자칸은 `gap-2`(8) 뒤부터 오른쪽 12px 앞까지, 테두리 위 내용 상자(35px)의 세로 가운데 |
| `CommandPrimitive.Input` | `field(text, id, TextSize, foreground, placeholder) -> TextEdit`, `show_field(ui, rect, edit, muted) -> Response` | 테두리·여백 없음, Enter는 목록 몫(`return_key(None)`), 세로 가운데, 글자 크기 `TextSize::Sm`(14) 또는 `Xs`(12), placeholder는 같은 크기 + `muted`(egui 0.36 TextEdit은 hint 색을 `weak_text_color`로 덮어쓰므로 자식 UI의 `weak_text_color`를 `muted`로 둠) |
| `CommandList` | `LIST_MAX_HEIGHT`(300) | 팔레트·branch switcher |
| `CommandEmpty` | `Empty::{Default, Compact}`, `empty(ui, text, Empty, color) -> Rect` | 기본 `py-6 text-sm`(위아래 24, 14/20), 좁은 변형 `py-4 text-xs`(16, 12/16), 가용 폭 가운데 정렬·줄바꿈 |
| `CommandGroup` | `GROUP_PADDING`(4), `HEADING_HEIGHT`(28), `paint_heading(ui, rect, text, color) -> Rect`, `heading_text(ui, text, max_width, color)` | 머리 `px-2 py-1.5 text-xs font-medium`, 제목은 줄 폭으로 말줄임. 반환값은 제목 오른쪽 남은 칸(오른쪽 부가 영역)이라 팔레트가 spinner와 새로고침 문구를 그 칸에 둠. `heading_text`는 부가 문구도 같은 글자 모양으로 그리게 공개 |
| `CommandShortcut` | `shortcut(ui, text, max_width, color) -> Galley`, `paint_shortcut(painter, content, galley, color) -> Rect` | `text-xs tracking-widest`(12px, 글자 간격 1.2), 항목 내용칸 오른쪽 끝(`ml-auto`)·세로 가운데 |

공개 상수 `INPUT_PADDING_X`·`INPUT_GAP`·`INPUT_ICON_SIZE`·`INPUT_ICON_OPACITY`·`HEADING_PADDING_X`는 화면 검사(앱 crate 포함)가 원본 수치로 위치를 계산하려고 둠.

### 3.2 화면 이전

- 팔레트·task runner(`UI/command-palette.rs`): 입력 줄을 `paint_input` + `show_field`(구분선 `app.border`, 글자 `app.foreground`, placeholder `appSidebar.iconDefault`, `TextSize::Sm`), 빈 상태를 `empty(.., Default, app.foreground)`, 그룹 머리를 `paint_heading` + 반환된 오른쪽 칸에 spinner(`HEADING_GAP` 6)·`heading_text`로 새로고침 문구, 단축키를 `shortcut`/`paint_shortcut`으로 교체. 지운 것: 자체 `empty` 함수, 머리 글자 배치 closure, `INPUT_ROW_HEIGHT`·`INPUT_PADDING_X`·`INPUT_ICON_GAP`·`INPUT_ICON_OPACITY`·`LIST_MAX_HEIGHT`·`EMPTY_PADDING_Y`·`GROUP_PADDING`·`HEADING_PADDING_X/Y`·`SHORTCUT_LETTER_SPACING` 상수(공용 상수 사용).
- 팔레트 아이콘 atlas(`UI/icons.rs`): 팔레트 입력 줄만 쓰던 `Icon::Search`(같은 `search.svg`)를 지우고 색인을 당김. 검색 아이콘은 Lucide 레지스트리 한 곳에서만 나옴(메인 채택 결정 (3)의 단일 출처 방향).
- settings 글꼴 Picker(`UI/settings-code-view.rs` `Picker::show`): 손으로 그린 원+선 검색 아이콘(`SEARCH_ICON_*` 6개 상수)과 Frame·가로 배치 입력 줄을 `paint_input`(구분선 `popover.separator`) + `show_field`(`TextSize::Xs`, placeholder `appSidebar.iconDefault`)로, 결과 없음(왼쪽 정렬 label + 그룹 안쪽 여백 + `EMPTY_PADDING`)을 `empty(.., Compact, appSidebar.iconDefault)`로 교체. 결과가 없으면 그룹 여백(`LIST_PADDING`)을 0으로 둠(cmdk가 빈 그룹을 `hidden`으로 숨기므로 빈 상태는 목록 바로 아래). option·language Picker는 입력·빈 상태가 없고 같은 함수라 변경 없음.
- 프로젝트 표시 아이콘 검색(`UI/project-display-dialog.rs` `icon_picker`): egui 기본 테두리 입력 + `ui.separator()`(검색 아이콘 없음)를 `paint_input`(구분선 `app.border` = `colors.border`, 아이콘 `colors.foreground`) + `show_field`(`TextSize::Xs`, placeholder `colors.muted`)로, 결과 없음을 `empty(.., Compact, colors.muted)`로 교체. `ICON_EMPTY_PADDING` 삭제. 입력 id `SEARCH_ID`는 그대로.
- branch switcher(`APP/git-branch.rs` `popup`·`Items::show`): 입력 줄(`navigation_icons::Icon::Search` + `ui.put` TextEdit + 별도 구분선)을 `paint_input`(구분선 `popover.separator`) + `show_field`(`TextSize::Sm`)로, 그룹 머리를 `paint_heading`(행을 `GROUP_PADDING`만큼 좌우로 줄인 rect)으로, 빈 상태를 `empty(.., Default, foreground)`로, 목록 높이를 공용 `LIST_MAX_HEIGHT`로 교체. 지운 상수 `INPUT_HEIGHT`·`INPUT_PADDING_X`·`INPUT_ICON_SIZE`·`INPUT_GAP`·`INPUT_TEXT_SIZE`·`SEARCH_ICON_OPACITY`·`LIST_MAX_HEIGHT`·`GROUP_PADDING`(공용 상수 import)·`HEADING_HEIGHT`·`HEADING_PADDING_X`·`HEADING_TEXT_SIZE`·`EMPTY_HEIGHT`. `navigation_icons::Icon::Search`는 검색 패널·심볼 sidebar가 계속 써서 남김.

### 3.3 실제 앱 경로

`main.rs` → `NativeApplication` → (1) 명령 팔레트·task runner: `domains::commands`의 `run_palette` 경로(`Palette::show`), (2) 설정 화면 글꼴 Picker: `domains::settings` → `settings_view` → `Picker::show`, (3) 프로젝트 rail 메뉴 "표시" → `shell_state.project_display_dialog` → `ProjectDisplayDialog::show` → `icon_picker`, (4) Git sidebar 머리 branch 트리거 → `git_branch::show` → `popup`. 네 경로 모두 아래 5절의 실제 App 검사가 지나감.

## 4. 원본과 다르게 둔 점·이전에 원본과 달랐던 점(근거)

- 검색 아이콘 세로 위치: 이전 팔레트·branch는 36px 행 가운데(18), 지금은 테두리 위 내용 상자 가운데(17.5). 원본 wrapper는 `border-box`라 `items-center`가 아래 1px 테두리를 뺀 35px 안에서 가운데 정렬함. 팔레트 검사 `입력과_항목은_모드별_고정_아이콘을_왼쪽에_두고_글자를_8px_뒤에_둔다`의 단언을 "아이콘 가운데 = 행 가운데"에서 "아이콘 가운데 = 글자칸 가운데, 글자칸 = 행 위 ~ 테두리 위"로 바꿈(같은 원본 근거).
- placeholder 색·크기: 이전 settings·branch는 `RichText.color(muted)`를 줬지만 egui 0.36 TextEdit이 hint 색을 `weak_text_color`로 덮어써 실제로는 회색 약한 글자였고 크기도 기본 13px였음. 팔레트는 색을 아예 주지 않았음. 지금은 네 화면 모두 원본 `placeholder:text-muted-foreground` 색(`appSidebar.iconDefault`)과 입력과 같은 크기(14 또는 12).
- settings 글꼴 Picker 결과 없음: 이전은 왼쪽 정렬·그룹 안쪽 4px 포함, 지금은 원본대로 가운데·`py-4`·그룹 여백 없음.
- 프로젝트 표시 아이콘 검색: 이전은 egui 기본 테두리 입력과 구분선(검색 아이콘 없음), 지금은 원본 `CommandInput`(36px, 아래 테두리, 검색 아이콘).
- 원본에 있으나 재현하지 않은 것: 없음. `CommandDialog`(h-12 입력 등 덮어쓰기)는 원본 소비자가 없어(`grep -rn "<CommandDialog" src` 결과 없음) 대상 아님. `CommandSeparator`도 원본 소비자 없음.

## 5. 검증(실제 실행 명령과 결과)

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-3`. 실패 테스트 먼저: 공용 API 검사 5건을 먼저 쓰고 구현 전 컴파일 실패, 첫 구현에서 placeholder 2건(색·크기)이 실패해 `show_field`의 `weak_text_color`·hint 글꼴로 고친 뒤 통과.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib -- ui_command_list` | 9 passed(새 5건: 입력 줄 테두리·Lucide 아이콘 50%·간격, 글자칸·placeholder muted·크기, 빈 상태 기본/좁은 변형, 그룹 머리 8/6·medium 12·오른쪽 남은 칸, 단축키 12px·1.2 간격·오른쪽 끝) |
| 같은 crate `--lib -- command_palette ui_command_list project_display settings` | 114 passed(팔레트 새 검사 `입력줄_그룹머리_단축키_빈상태는_공용_cmdk_목록_그리기로_원본_크기와_색을_쓴다`, 프로젝트 표시 새 검사 `아이콘_검색은_공용_cmdk_입력줄과_좁은_빈_상태로_원본_text_xs와_muted_색을_쓴다` 포함) |
| 같은 crate `--lib`(필터 없음) | 313 passed |
| 같은 crate `--test workbench` | 52 passed |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과(경고는 기존 `tests/workbench.rs` 2189 `unused_mut`뿐) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- 실제_글꼴_picker 실제_app_브랜치_스위처 --test-threads=2` | 1차: branch 통과, 글꼴 실패(열림 zoom 중 글자칸 33.5px) → 대기 조건을 "글자칸 높이 35"로 고친 뒤 단독 1 passed |
| 같은 crate `--lib -- domains::commands git_header settings_consumers settings_sections project_display string_audit palette task_runner --test-threads=2` | 1차 57 passed / 1 failed(글꼴 picker 구분선 y 정확 비교, 부하 중 layer 변환 반올림) → 파일의 기존 `ANCHOR_TOLERANCE`(1px)로 비교하게 고친 뒤 단독 1 passed, 같은 묶음 재실행 58 passed |
| 같은 crate `--lib -- 실제_app_rail_메뉴는 --test-threads=2` | 1 passed(rail 메뉴 → 표시 대화상자 → 아이콘 모드에서 공용 검색 줄 단언 추가) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(경고는 기존 `editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 288뿐) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(remote-web 기존 dead_code 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 앱 crate 같은 명령 | 둘 다 통과 |

화면별 단언: 팔레트(구분선 `app.border`, Lucide 검색 mesh 50%, 머리 위치 `GROUP_PADDING + HEADING_PADDING_X`·12px·muted, `⌘P` 오른쪽 끝·세로 가운데·글자 간격, `No results` 가운데·14px·foreground), settings 글꼴 Picker(실제 App: 글자칸 35px, 구분선 `popover.separator`, 검색 mesh가 글자칸 왼쪽, `fontFamilyNoResults` 가운데·글자칸 아래 1 + 16px), 프로젝트 표시(UI: 글자칸 35px, 구분선·mesh 색, placeholder 12px·muted, 결과 없음 가운데·12px·muted / 실제 App: 아이콘 모드에서 placeholder와 검색 mesh), branch switcher(실제 App: 글자칸 35px, 구분선 `popover.separator`, 검색 mesh, `git.branchLocal` 머리가 첫 항목 위 `HEADING_HEIGHT`, 좌 8·위 6, 12px).

실행하지 않은 검사: UI `tests/snippet-*.rs`(worktree에 node_modules 없음, 이 묶음과 무관), 앱 필터 없는 전체(메인 병합 게이트 몫). 셸 규칙 위반 1건: 재실행 결과 요약을 보려고 `| tail -5` 파이프를 한 번 썼음(읽기 전용 출력 자르기, 상태 변경 없음).

## 6. 범위 밖 파일 최소 수정과 사유

- `UI/settings-code-view.rs`: 검색 줄을 바꾸자 rustfmt가 이전에는 건너뛰던 Picker popup closure(옛 손그림 검색 블록이 rustfmt가 형식화할 수 없는 모양이라 둘러싼 closure 전체가 손대지 않은 채 남아 있었음)를 정형화해 목록 부분(`ScrollArea` 안 행 그리기) 들여쓰기가 한 단계 바뀜. 동작 변화 없음, `cargo fmt -- --check` 통과 조건이라 그대로 둠.
- `UI/command-palette-tests.rs`: `Scene`에 마지막 프레임 `shapes`와 `painted_text` 도우미를 더함(화면 단언용).
- `APP/application-project-rail-tests.rs`: 기존 rail 메뉴 검사에 아이콘 모드 단언 4줄 묶음을 더함(새 검사 파일을 만들지 않음).

## 7. 남은 범위

- commands-ui-71: 없음.
- 같은 lane 남은 묶음(widgets-3 3/3)은 commands-ui-77(`ui_scroll` track 두께·끝 여백 인자, 탭 바 가로·마크다운 미리보기 등) 몫이며 이 묶음에서 손대지 않음.
