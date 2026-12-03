# audit-shell lane 묶음 shell-a (2026-12-03)

배치 31-B1 재감사(`docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`, 원자료 `…-audit.json`)가 내린 shell 행 가운데 묶음 1/2를 닫습니다.

- 대상: shell-2, shell-11, shell-17, shell-29, shell-37, shell-38, shell-39, shell-40, shell-42, shell-43, shell-46, shell-49
- 작업 위치: worktree `TAIDE-lanes/audit-shell`(브랜치 `lane/audit-shell`), target `TAIDE-lanes/targets/audit-shell`
- 시작 상태: `git status` 깨끗함(앞 묶음의 미커밋 변경 없음)

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 판정 |
| --- | --- | --- | --- | --- |
| shell-2 | weak | 구현 보강(배경색) + 검사 추가 | `주_창_기본값은_원본_tauri_창의_크기_최소크기_제목_배경색과_overlay_제목줄을_쓴다`(`native/taide-native-app/src/window-state-tests.rs`), `실제_app은_셸이_그리지_않은_창_배경을_원본_backgroundcolor로_지운다`(`application-window-state-tests.rs`) | complete |
| shell-11 | weak | 검사 추가(창 범위) + 기존 검사 확인(프로젝트·앱 범위) | 새 `실제_app_보조_창_닫힘은_debounce_전에_그_창_문서만_mirror하고_메인_창_문서는_기다린다`(`application-auxiliary-window-tests.rs`), 기존 `실제_app은_전송중_mirror보다_새_본문을_닫기_전에_mirror한다`(`application-ipc-sync-tests.rs`), `application-exit-tests.rs` | complete |
| shell-17 | weak | 검사 추가 | `zen은_rail과_슬롯헤더와_탭바와_탐색기와_다른_슬롯을_숨겨_포커스_편집기가_본문을_채우고_상태바는_설정을_따른다`(`native/taide-native-ui/tests/workbench.rs`) | complete |
| shell-29 | weak | 구현 보강(root 밖 거부 toast, 대화상자 주입 포트) + 검사 추가 | `welcome_탭의_폴더_파일_터미널_버튼은_그_프로젝트와_pane으로_열기를_요청하고_프로젝트없는_welcome은_폴더만_연다`(workbench.rs), `실제_app_welcome_파일_열기는_root_밖_선택을_원본_오류_toast로_거절하고_root_안_파일은_그_pane에_연다`(`application-project-rail-tests.rs`) | complete(OS 대화상자 자체는 실기) |
| shell-37 | note-mismatch | 비고 수정 | 기존 검사 그대로 | complete |
| shell-38 | note-mismatch | 비고 수정 | 기존 검사 그대로 | complete |
| shell-39 | note-mismatch | 비고 수정 | 기존 검사 그대로 | complete |
| shell-40 | weak | 검사 추가 | `rail_추가메뉴_최근목록은_열린_프로젝트를_빼고_원본_순서로_10개까지_4코드포인트_표시라벨을_쓴다`(`welcome-tests.rs`), `rail_추가메뉴의_finder와_최근_프로젝트_항목은_폴더_선택과_그_root_열기를_요청한다`(workbench.rs), `실제_app_rail_추가메뉴는_최근_프로젝트를_root로_열고_finder_폴더를_열며_설정_버튼은_설정_탭을_연다`(`application-project-rail-tests.rs`) | complete |
| shell-42 | weak | 구현 수정(원본 IconButton 외형) + 검사 추가 | `rail_설정_버튼은_추가메뉴_아래_40px_톱니_아이콘에_오른쪽_tooltip을_달고_클릭하면_설정을_연다`(workbench.rs), 위 실제 App rail 검사의 설정 단계 | complete |
| shell-43 | missing(기능표 partial) | 구현(미분류 구분선, 그룹별 group 역할) + 검사 추가 | `rail은_그룹마다_이름있는_group으로_묶고_그룹과_미분류가_함께일_때만_미분류_위에_구분선을_긋는다`(workbench.rs), 기존 `프로젝트_rail_구역은_열린_순서와_마지막_그룹_소속으로_한번씩만_배치한다` | complete |
| shell-46 | note-mismatch | 비고 수정 | 기존 검사 그대로 | complete |
| shell-49 | note-mismatch | 비고 수정 | 기존 검사 그대로 | complete |

## 2. 행별 원본 근거와 구현

### shell-2 창 크기·최소 크기·타이틀·배경색

- 원본: `src-tauri/tauri.conf.json` 17-25(`title` "TAIDE", 1400×900, 최소 720×480, `backgroundColor` `#1e1e2e`, `titleBarStyle` Overlay, `hiddenTitle`).
- 전: 크기·제목 상수가 `main.rs`(bin)에만 있어 검사할 수 없었고, `backgroundColor`에 대응하는 설정이 없어 eframe 기본 지움 색 `rgba(12,12,12,180)`이 쓰였습니다.
- 구현: 상수와 기본 viewport를 `window_state`(lib)로 옮겼습니다(`INITIAL_SIZE`·`MINIMUM_SIZE`·`WINDOW_TITLE`·`BACKGROUND_COLOR`, `main_viewport_defaults()`). `main.rs`는 그 함수를 씁니다. 제목은 eframe이 app 이름으로 채우던 것을 viewport에 직접 적었습니다(값 같음). `NativeApplication`의 `eframe::App::clear_color`가 `#1e1e2e`를 돌려줍니다(`application.rs` eframe 구현 블록에 메서드 1개 추가).
- 검사 테스트 파일의 `INITIAL_SIZE` 사본(감사가 지적)은 지우고 제품 상수를 쓰게 했습니다. 새 검사는 원본 값을 `TAURI_*` 상수로 따로 적어 단언합니다.
- 실기로만: 실제 OS 창 크기·최소 크기 제약·배경이 보이는 순간(창 크기 조절 중 등)의 픽셀.

### shell-11 flush 범위 window/project 응답

- 원본: `src/app/providers/hot-exit-flush-provider.tsx` 54-58 `planMirrorFlush`. `all`은 모든 창이 전부 flush, `{ window }`는 닫히는 그 창만 전부 flush하고 다른 창은 무시, `{ project }`는 그 프로젝트 문서만 flush.
- native: 앱 종료(`shutdown`), 프로젝트 닫기(`close_project` → `closing_mirror_job`), 보조 창 닫기(`close_auxiliary_window`가 그 창 layout의 문서를 `MirrorDraft`로 제출).
- 새 검사: 보조 창 하나와 메인 창에 파일을 하나씩 열고 둘 다 debounce가 60초 남은 수정본을 만든 뒤, 실제 viewport Close 이벤트로 보조 창을 닫습니다. 보조 창 문서는 debounce 전에 hot-exit mirror로 써지고(내용 일치), 메인 창 문서는 mirror가 없음을 단언합니다(원본 IGNORE 분기).
- 프로젝트·앱 범위는 감사가 찾은 기존 검사(`application-ipc-sync-tests.rs` 353, `application-view-state-tests.rs` 34, `application-exit-tests.rs` 2건)를 그대로 근거로 둡니다.

### shell-17 Zen 숨김

- 원본: `src/widgets/app-shell/app-shell.tsx` 194(`!zen && !sidebarRailCollapsed` rail), 226(`!(zen && hideStatusBar)` 상태바), `shell-slot-tree-view.tsx` 83(`slotCount > 1 && !zen` slot 헤더), 129(Zen이면 포커스 slot 밖 숨김), `project-shell.tsx` 130(Zen이면 탐색기 접힘)·154(분리선 숨김), `src/widgets/editor-area/pane-node-view.tsx` 174(`!zen` 탭바).
- 새 검사: 두 slot fixture에서 보통 상태는 rail(추가 메뉴·설정 이름), slot 닫기 2개, pane 2개, 탐색기 2개를 보이고 편집기가 rail·slot 헤더·탭바 아래에서 시작함을 확인합니다. Zen에서는 rail 이름·slot 닫기·탐색기·상태바가 없고, 포커스 프로젝트 pane 하나가 제목줄 아래 본문 전체(탭바·slot 헤더 자리 없음)를 채웁니다. `hide_status_in_zen = false`면 Zen에서도 상태바가 보이고 편집기가 그 위에서 끝납니다.

### shell-29 Welcome 열기 버튼

- 원본: `src/widgets/welcome/welcome-container.tsx` 64-74. 파일 열기는 프로젝트 root에서 대화상자를 열고, 고른 파일이 root 밖이면 `toast.error(t('app.openFileOutsideRoot'))`로 거절, 안이면 `openFileTab({ preview: false })`. 프로젝트 없는 Welcome은 파일·터미널 버튼이 비활성(`canOpenFile`/`canOpenTerminal`).
- 차이(고침): native는 root 검사 없이 `OpenFileTab`을 보내 runtime 오류 문구로 끝났습니다. 이제 `apply_shell_intent`의 `OpenFile`이 `external_open::is_within_root`(원본 `isWithinRoot` 이식)로 먼저 거절하고 `app.openFileOutsideRoot` 오류 toast를 띄웁니다.
- 검사 가능하게: OS 대화상자 호출을 `shell_state.project_path_picker`(`file_dialogs::ProjectPathPicker`, 기본값 rfd `pick_project_path`) 주입 포트로 바꿨습니다. 저장 대화상자의 `save_picker`와 같은 방식입니다. 폴더 열기(`OpenFolder`, Welcome과 rail `Finder로 열기` 공용)도 같은 포트를 씁니다.
- 새 검사: workbench가 프로젝트 Welcome 탭의 세 버튼 클릭이 `OpenFolder`, `OpenFile { project, pane }`, `NewTerminal { project, pane }`를 내고 프로젝트 없는 Welcome은 폴더만 여는 것을 확인합니다. 실제 App 검사가 주입한 대화상자 답(root 밖 → root 안)으로 오류 toast와 탭 없음, 그다음 같은 pane의 고정 탭 열림, 대화상자 요청의 시작 폴더가 프로젝트 root임을 확인합니다.
- 실기로만: 실제 OS 파일·폴더 대화상자.

### shell-40 rail `+` 메뉴

- 원본: `src/widgets/app-sidebar/app-sidebar.tsx` 92-93(열린 프로젝트 제외, `RECENT_PROJECT_MENU_LIMIT` 10), 183(`onSelectRecent` → `openProject(project.root)`), `src/features/project/sidebar-add-project-menu.tsx`(경로로 열기·Finder로 열기·최근 항목, 라벨은 `resolveProjectDisplay(...).label ?? project.name`, root 누락 비활성), `src/shared/lib/project-display.ts` 83-88(trim 뒤 4코드포인트).
- 새 검사: `welcome::State::rail` 단위 검사(열린 프로젝트 제외, 원본 순서, 10개 상한, `"  가나다라마  "` → `가나다라`, 빈 라벨은 이름, root 누락 유지, 실패 시 빈 목록), workbench의 Finder 항목 → `OpenFolder`, 최근 항목 → `SelectRecentProject { project, root }`, 실제 App의 최근 항목 클릭 → 그 root가 열림과 Finder 항목 → 주입한 폴더가 열림(요청은 `Folder` 하나).

### shell-42 rail 설정 버튼

- 원본: `app-sidebar.tsx` 201-208 `IconButton`(lucide `Settings` size-5, 이름 `sidebar.settingsAriaLabel`, tooltip `side='right'`, 40px `rounded-md`, hover `item-hover`, 색 `app-sidebar-icon-default`, `mt-auto`).
- 차이(고침): native는 `sidebar.settingsAriaLabel` 글자를 그린 기본 egui 버튼이었고 아이콘·tooltip이 없었습니다. 이제 40px 버튼에 20px lucide `Settings`(새 `Lucide::Settings`, 원본 lucide-react `settings.mjs`와 같은 경로인 `resources/icons/settings.svg`)를 `muted`(`appSidebar.iconDefault`) 색으로 가운데 그리고, hover는 `rail.item_hover` 둥근 6px, 이름은 접근성 이름과 오른쪽 tooltip으로만 둡니다.
- 새 검사: workbench가 이름 있는 40px 버튼이 추가 메뉴 아래에 있고, 20px Settings 아이콘이 가운데이며, 글자를 그리지 않고, tooltip이 오른쪽 한 줄이며, 클릭이 `Settings(OpenSettings)`를 냄을 확인합니다. 실제 App rail 검사가 버튼 클릭 뒤 포커스 프로젝트 layout에 설정 탭이 생김을 확인합니다.
- 실기로만: hover 색·아이콘 픽셀.

### shell-43 그룹 섹션 구성

- 원본: `app-sidebar.tsx` 155-177. 그룹마다 `role='group' aria-label={group.name}` 묶음(헤더 + 펼친 멤버), 미분류는 항상 `role='group' aria-label={t('projectGroup.ungrouped')}` 묶음이고 그룹과 미분류가 둘 다 있을 때만 `border-t pt-1`.
- 구현: `shell.rs` `project_rail`이 그룹마다, 그리고 미분류를 `rail_group`(자식 `Ui`의 AccessKit 노드를 `Role::Group` + 이름)으로 감쌉니다. 그룹과 미분류가 함께일 때 미분류 묶음 맨 위에 rail 폭 전체의 1px `border` 선을 긋고 1px + 4px(`RAIL_UNGROUPED_PADDING_TOP`, `pt-1`) 아래에서 첫 미분류 아이콘을 시작합니다. 문구는 원본 키 `projectGroup.ungrouped`(카탈로그에 이미 있음)입니다.
- 새 검사: workbench가 그룹 묶음의 자손 이름이 헤더와 멤버뿐이고 미분류 묶음의 자손이 나머지 프로젝트임을, 구분선이 하나이고 첫 미분류 아이콘이 그 1+4px 아래임을, 모두 그룹에 속하거나 그룹이 없으면 구분선이 없고 미분류 묶음은 비거나 전부임을 확인합니다.
- 원본과 다르게 둔 점(기존): rail 세로 간격은 egui 기본 3px(원본 `gap-1` 4px)으로 이번 변경 전과 같습니다. 픽셀은 실기 범위입니다.

### shell-37·38·39·46·49 비고 정정(코드 변경 없음)

- shell-37: `HostReply::ProjectClosed` → `HostReply::Shell(Reply::ProjectClosed)`(`domains/shell.rs` 103·296·618).
- shell-38: "공통 dialog 외형(닫기 X·검색 아이콘·포커스 이동)은 남은 범위"는 낡았습니다. `project-display-dialog.rs`가 `ui_dialog::dialog`(`show_close: true`, `Focus::capture`)를 쓰고 `표시_대화상자는_공용_dialog로_x와_바깥_클릭에_닫히고_tab은_라디오부터_버튼까지_돈다`, `아이콘_검색은_공용_cmdk_입력줄과_좁은_빈_상태로_원본_text_xs와_muted_색을_쓴다`가 단언합니다.
- shell-39: `HostCommand::ReorderProjects` → `HostCommand::Shell(Command::ReorderProjects)`.
- shell-46: "공통 dialog 외형(닫기 X·focus trap)은 남은 범위"는 낡았습니다. `project-group-dialog.rs`가 `ui_dialog::dialog`(`show_close: true`, `Focus::capture`)를 씁니다. 그룹 dialog 전용 X·Tab 순환 검사는 없고 공용 `ui-dialog-tests.rs`의 `대화상자는_바깥_클릭과_x로_닫히고_ime_조합중_escape는_무시한다`와 표시 dialog 검사에 기댑니다(같은 공용 함수).
- shell-49: `HostCommand::ReorderProjectGroups` → `HostCommand::Shell(Command::ReorderProjectGroups)`.

## 3. 검증 중 고친 것

- 창 범위 flush 검사의 첫 실행은 공용 `single_window` fixture(정규화하지 않은 임시 경로 `/var/folders/...`)를 써서 실패했습니다. `persistence::write_mirror`가 문서 키가 정규 경로가 아니면 "canonical identity changed"로 거절하기 때문입니다. 제품의 탭 경로는 runtime `layout_open_tab`이 정규화하므로 제품 결함이 아니라 fixture 차이입니다. 새 검사는 root를 `canonicalize`한 자체 fixture로 바꿔 통과했습니다(공용 fixture는 바꾸지 않음).

## 4. 실행한 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-shell`을 붙였습니다.

| 명령(요지) | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test workbench -- zen은 rail_ rail은 welcome_탭의 --test-threads=2`(새 검사 첫 실행) | 13 passed |
| 앱 `cargo test --lib -- 주_창_기본값은 실제_app은_셸이 실제_app_보조_창_닫힘은 rail_추가메뉴_최근목록은 실제_app_rail_추가메뉴는 실제_app_welcome_파일_열기는 --test-threads=2` | 5 passed, 1 failed(창 범위 flush, 3절 fixture 원인) |
| 앱 `cargo test --lib -- 실제_app_보조_창_닫힘은 --test-threads=2`(fixture 수정 뒤) | 1 passed |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml` / `native/taide-native-app/Cargo.toml` 뒤 `-- --check` | 바뀐 곳은 이 묶음 코드뿐, 이후 check 통과 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과(경고는 기존 `tests/workbench.rs` 2382 `unused_mut`, vendored·editor deprecated뿐) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 `editor-code-actions.rs` `is_applying` 등) |
| UI `cargo test --features native-host,inspection --test workbench -- --test-threads=2`(전체) | 61 passed |
| UI `cargo test --features native-host,inspection --lib -- lucide project_drag project_display_dialog project_group_dialog shell:: --test-threads=2` | 23 passed |
| 앱 `cargo test --lib -- project_rail_tests window_state welcome::tests string_audit 실제_app_보조_창_닫힘은 --test-threads=2` | 32 passed(기존 rail 메뉴·그룹·drag App 검사, 창 상태, welcome, `string_audit_tests` 포함) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib`(UI crate 변경 확인) | 통과(경고는 remote-web 기존 미사용 메서드뿐, 동결 소스 변경 없음) |

실행하지 않은 것: 필터 없는 앱 전체·UI 전체 lib(메인 병합 게이트), UI `tests/snippet-*.rs`(worktree에 node_modules 없음, 이 묶음과 무관), 휴지통 검사, LSP 검사(이 묶음은 LSP mock을 쓰지 않아 `native-lsp-mock`을 만들지 않음).

## 4.1 제품 경로 도달

- shell-2: `main.rs` → `window_state::main_viewport_defaults()`·`WINDOW_TITLE` → `eframe::create_native`. 배경색은 vendored eframe이 매 프레임 `App::clear_color`를 부르는 자리(`native/vendor/eframe/src/native/wgpu_integration.rs` 827, `glow_integration.rs` 695)에서 `NativeApplication`의 구현이 쓰입니다.
- shell-29·40: `NativeShell::welcome`/`add_project_menu` → `ShellIntent::{OpenFolder, OpenFile, SelectRecentProject}` → `apply_shell_intent` → `shell_state.project_path_picker`(제품 기본값 `file_dialogs::pick_project_path`, rfd) → `HostCommand::Shell(OpenProject)`/`Editor(OpenFileTab)`.
- shell-42·43: `NativeShell::show` → `project_rail`(실제 App 검사가 rail 설정 클릭에서 설정 탭까지 확인).
- shell-11: viewport Close → `close_auxiliary_window` → `HostCommand::Editor(MirrorDraft)`(실제 App 검사가 디스크 mirror까지 확인).
- shell-17: `NativeApplication::show_window` → `NativeShell::show`의 Zen 분기(UI 하네스가 같은 `show`를 그림).

## 4.2 작은 결정(원본에 가장 가까운 안)

- 대화상자 주입 포트: OS 대화상자를 headless로 검사할 수 없어 `shell_state.project_path_picker`를 두었습니다. 기존 `save_picker`(`application.rs`)·설정 `pick_file` 포트와 같은 방식이고 제품 기본값은 이전과 같은 rfd 호출(부모 창 지정 포함)입니다. 새 기능이 아니라 검사 경계입니다.
- root 밖 판정: 원본 `isWithinRoot`(`src/shared/lib/path-root.ts`)를 이미 이식한 `external_open::is_within_root`를 재사용했습니다(문자열 정규화, 파일시스템 접근 없음).
- 원본과 다르게 둔 점(기존 유지): 원본은 Welcome의 프로젝트가 열린 목록에 없으면 시작 폴더 없이 대화상자를 열고 root 검사를 건너뜁니다. native는 그 경우 대화상자를 열지 않습니다(Welcome 탭의 프로젝트는 항상 열려 있어 사용자에게 드러나지 않는 분기).
- 공용 파일 변경: `application.rs`는 shell 상태 초기화 블록 끝에 `project_path_picker` 한 줄, `eframe::App` 구현에 `clear_color` 하나만 추가했습니다. `file-dialogs.rs`는 끝에 타입·함수를 추가만 했습니다. locale 카탈로그 변경 없음(원본 키 `app.openFileOutsideRoot`, `projectGroup.ungrouped`, `sidebar.settingsAriaLabel` 재사용).

## 5. 남은 범위와 테스트 부채

- 새 검사의 "구현을 잠시 어긋나게 했을 때 실패" 확인: 규칙 문서 `04-rules-and-conventions.md` 1.3절이 구현을 임시로 끄는 편집을 금지하므로 실행하지 않았습니다. shell-42·43·29(root 밖 거부)·2(배경색)는 이번 변경 전 코드에 해당 동작이 없었으므로(글자 버튼, group 노드·구분선 없음, root 검사 없음, 기본 지움 색) 새 검사가 그 코드에서 실패하는 것은 구조상 분명합니다. shell-11·17·40의 새 검사는 이미 있던 동작을 단언하므로 어긋남 확인을 하지 못했습니다.
- 실기: 실제 OS 창(크기·최소 크기·배경이 드러나는 순간), 실제 OS 파일·폴더 대화상자, rail 설정 버튼 hover·아이콘 픽셀, 미분류 구분선 픽셀.

## 6. 수정(audit-shell lane 리뷰 반영, 2026-12-03)

리뷰의 차단·과대 판정 항목은 묶음 shell-b 행(shell-62·74·76)이라 그 문서 6절에 적었습니다. 이 묶음 행에 해당하는 비차단 항목만 여기 적습니다.

- shell-29: 4.2의 "원본과 다르게 둔 점"(원본은 Welcome의 프로젝트가 열린 목록에 없으면 시작 폴더 없이 대화상자를 열고 root 검사를 건너뜀, native는 그 경우 대화상자를 열지 않음)이 기능표 비고에 없었습니다. 비고에 한 줄 더했습니다. Welcome 탭은 항상 열린 프로젝트의 pane 안에 있고 프로젝트 없는 Welcome은 파일 버튼이 비활성이라(원본 `canOpenFile`) 사용자에게 드러나지 않는 분기입니다. 코드는 바꾸지 않았습니다.
- shell-42 `lucide-icons.rs`의 `Settings` 추가 위치와 병합 충돌 가능성: shell-b 6.4.
- 검증: 이 절은 문서만 바꿨습니다. 같은 worktree 전체 검증 결과는 shell-b 6.5입니다(이 묶음의 workbench·앱 rail·창 상태·welcome·string_audit 검사 포함, 모두 통과).
