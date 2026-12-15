# fix-desktop-15 lane 2/2 (additions): ⌘O 폴더 열기와 표준 키 추가

- 대상 ID: user-16-open, user-16-additions (사용자 보고 2026-12-15 "keyboard shortcut에 command + o 누르면 open 창이 나와야하는데 그것도없고 shortcut도 다 확인해서 수정 및 고도화해두고" 중 "command + o"와 "고도화" 부분). 전수 확인과 고침은 1/2 묶음 QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-audit.md`.
- 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-15`(브랜치 `lane/fix-desktop-15`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-15`. GUI 는 실행하지 않았고, 실제 OS 폴더 대화상자는 검사에서 열지 않았습니다(주입한 `project_path_picker` 포트).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| user-16-open | fixed | `native/taide-native-ui/src/keymap-defaults.json`(항목 `open-folder`), `native/taide-native-ui/src/command-registry.rs`(`Run::OpenFolder`, `keymap_run`), `native/taide-native-ui/src/keybinding-catalog.rs`(키 바인딩 편집기 분류), `native/taide-native-app/src/shell_keymap.rs`(`Run::OpenFolder` → `ShellIntent::OpenFolder`, 프로젝트 없이 실행) | 앱 `shortcut_audit_tests::실제_app_프로젝트가_없을_때_cmd_o는_폴더_고르기를_요청하고_고른_폴더를_연다`, `shortcut_audit_tests::실제_app은_재지정한_폴더_열기_키로만_폴더_고르기를_요청하고_키바인딩_편집기에_추가한_행을_보인다`, 전수 표 4건(`open-folder` 행), UI `keymap::audit_tests` 3건 |
| user-16-additions | fixed (후보 표 4절의 조건을 모두 만족한 1건 `settings.open` ⌘, 추가, 나머지는 이유와 함께 남김) | `native/taide-native-ui/src/keymap-defaults.json`(항목 `settings.open`), `native/taide-native-ui/src/keybinding-catalog.rs`(명령 행이 같은 id 의 기본 키를 씀) | 앱 전수 표 4건(`settings.open` 행), UI `keymap::audit_tests` 3건, 팔레트 키 배지 `command_palette` 검사 |

## 2. 원본 근거

- 원본 앱 키맵 `src/shared/lib/keymap/keymap.ts` 97-243(`APP_KEYMAP` 41개)에는 ⌘O·⌘, 가 없습니다. Tauri 메뉴 `src-tauri/src/domain/window/commands.rs` 124-160 `build_app_menu` 도 단축키는 Quit ⌘Q 와 macOS 기본 항목(Edit·Window·Hide)뿐입니다. 그래서 두 키 모두 원본에 없는 추가이고, 사용자 지시(2026-12-15)가 근거입니다.
- 폴더 열기 경로: 원본 `src/entities/project/project.query.ts` 53-62 `useOpenFolderDialog`(디렉터리 고르기 → `openProject`)를 Welcome 의 Open Folder 버튼(`src/widgets/welcome/welcome-container.tsx` 55·90, `src/features/welcome/welcome-screen.tsx` 56-58)과 사이드바 `+` 메뉴의 Finder 로 열기(`src/widgets/app-sidebar/app-sidebar.tsx` 82·182)가 함께 씁니다. 원본 명령 팔레트에는 폴더 열기 명령이 없습니다(`src` 전체에서 `openFolder` 를 쓰는 곳은 위 세 파일과 `bindings.ts` 뿐). native 의 대응은 `ShellIntent::OpenFolder`(Welcome 버튼 `native/taide-native-ui/src/shell.rs` 2568-2575, 레일 메뉴 1457-1463)이고 처리는 `native/taide-native-app/src/domains/shell.rs` 782-796(주입 포트 `project_path_picker(frame, ProjectPathRequest::Folder)` → `Command::OpenProject`)입니다. 묶음 지시의 "명령 팔레트의 폴더 열기"는 원본·native 모두 없으므로 Welcome 버튼·레일 메뉴와 같은 intent 를 씁니다.
- 포커스 규칙: 같은 성격의 원본 항목 `quick-open`(`when` 없음)을 따릅니다. 원본은 `window` keydown 을 capture 단계로 받아(`src/shared/hooks/use-keydown-capture.ts` 37-46) 입력칸·팔레트·터미널(xterm 보다 먼저)·편집기 어디서나 앱 키를 먼저 판정합니다.
- 명령이 기본 키를 얻을 때의 원본 관례: `AppCommand.keymapId` 가 `APP_KEYMAP` 항목을 가리키고, 옛 `actionId` override 는 `LEGACY_KEYMAP_OVERRIDE_ACTION_ID_ALIASES`(`keymap.ts` 354-370, `keybindings.open` → `open-keybindings-editor`)로 옮깁니다. 이번 `settings.open` 은 5절의 이유로 같은 id 의 키맵 항목을 둡니다.
- 문구: 키 바인딩 편집기 제목은 카탈로그에 이미 있는 키만 씁니다. `open-folder` 는 Welcome 버튼의 `app.openFolder`, 분류는 quick-open 과 같은 `keymap.category.file`, `settings.open` 은 명령 등록부의 기존 `settings.title`·`keymap.category.app` 입니다(`crates/taide-locale/resources/locales/en.json` 32·355·365·929). 새 카탈로그 키는 없습니다.

## 3. 구현

### 3.1 user-16-open (⌘O, 다른 OS Ctrl+O)

- `keymap-defaults.json` 끝에 `{"id":"open-folder","key":"o","mods":["mod"],"descriptionKey":"app.openFolder"}`(원본 41개 뒤, 순서·내용 그대로).
- UI `command_registry::Run::OpenFolder` 와 `keymap_run("open-folder")`. 앱 `shell_keymap::intent` 가 프로젝트 유무와 창 종류에 상관없이 `ShellIntent::OpenFolder` 를 내고(quick-open 의 `OpenPalette` 와 같은 자리), `runs_without_focused_project` 에 넣어 Welcome(프로젝트 없음)에서도 받습니다. 이후 처리는 Welcome 버튼과 같은 `domains/shell.rs` 782-796 입니다.
- 키 바인딩 편집기: 명령이 없는 키맵 행이므로 `keybinding-catalog.rs` `rows` 의 키맵 전용 행으로 보이고(제목 `app.openFolder`, 분류 `keymap.category.file`), override·초기화·해제는 다른 키맵 행과 같은 경로(`Overrides::assign/reset/unbind` → `Keymap::update`)입니다.

### 3.2 user-16-additions (⌘, 설정)

- `keymap-defaults.json` 끝에 `{"id":"settings.open","key":",","mods":["mod"],"descriptionKey":"settings.title"}`.
- `keybinding-catalog.rs` `rows`: `keymapId` 가 없는 명령은 자기 id 와 같은 키맵 항목이 있으면 그 키를 기본 키로 씁니다(그 항목은 키맵 전용 행으로 중복되지 않음). 그래서 키 바인딩 편집기 행 id·`actionId` 는 그대로 `settings.open` 이고, 팔레트 "App: Settings" 행의 키 배지도 ⌘, 가 됩니다(`command-palette.rs` 1041-1085 가 행 id 로 라벨을 찾음).
- 실행 경로: `Keymap::decide` → `Dispatch("settings.open")` → 앱 `command_dispatch::accepts/intent` 가 기존 명령 경로(`command_run("settings.open")` → `Run::OpenSettingsTab`)로 실행합니다. 프로젝트가 없으면 팔레트에서 실행할 때와 같은 "프로젝트를 먼저 여세요" 안내입니다(`domains/settings.rs` 1150-1176).

## 4. 후보 표(고도화 범위)

판정 조건(묶음 지시의 메인 채택 결정): (a) 명령이 이미 있고 팔레트나 메뉴에서 실행됨, (b) 지금 정의된 어떤 단축키(앱, 편집기, 터미널, chord 첫 키)와도 겹치지 않음, (c) 편집기·터미널의 글자 입력이나 macOS 시스템 단축키(⌘Q, ⌘H, ⌘M, ⌘Tab, ⌘Space, ⌘`)를 가리지 않음, (d) 설명 문구로 쓸 카탈로그 키가 이미 있음. VS Code 기본 키는 확실한 것만 적고, 확실하지 않으면 "미확인"으로 두고 후보에서 뺐습니다. 조건 판정의 "-"는 앞 조건에서 이미 빠져 따지지 않았다는 뜻입니다.

대상은 native 명령 등록부(`UI/keybinding-commands.json` 212개, `UI/command-registry.rs`) 가운데 기본 키가 없는 명령과, 묶음 지시가 예로 든 항목입니다.

### 4.1 더한 것

| 후보 | 제목 키 | VS Code macOS 기본 키 | macOS 관례 키 | (a) | (b) | (c) | (d) | 판정 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 폴더 열기 `open-folder` (user-16-open) | `app.openFolder` | ⌘O("Open...", 파일·폴더 열기) | ⌘O(열기) | 사용자 지시: 명령 대신 Welcome 의 Open Folder·레일 메뉴와 같은 `ShellIntent::OpenFolder` | 예. UI 검사가 앱·편집기(mac, win, linux 키)·키 바인딩 편집기 모든 행·편집기 위젯 단축키에서 소유자 0을 확인. 편집기의 ⇧⌘O(`quickOutline`)·⌥⇧O(`organizeImports`)는 수식키가 다름. 터미널 고유 키(⌘K 지우기, ⌘↑·⌘↓ 점프)·탐색기 키(`UI/explorer.rs` 2094-2232: ⌘N·⇧⌘N·⌘C·⌘X·⌘V·⌥⌘C·⌥⇧⌘C·⌥⌘R·⌘⌫·⌘↓)·편집기 본문 고유 키(`UI/editor_surface.rs` 5287-5346: ⌘A·⌘Z·⇧⌘Z·⌘Home·⌘End·⌘화살표·⌘⌫)에도 없음(코드 대조) | 예(⌘ 조합이라 글자를 치지 않음, 시스템 키 아님) | 예 | 더함 ⌘O |
| 설정 열기 `settings.open` | `settings.title` | ⌘,(Preferences: Open Settings) | ⌘,(설정...) | 예(팔레트 "App: Settings") | 예. 같은 UI 검사로 소유자 0. 편집기의 ⌘K ⌘,(`createFoldingRangeFromSelection`)는 chord 둘째 키라 첫 키가 아니고(편집기 포커스의 ⌘K 뒤 키는 편집기로 넘어가며 기존 전수 표 검사가 그 행 실행을 단언), ⇧⌘,(`inPlaceReplace.up`)는 수식키가 다름. 터미널·탐색기·편집기 본문 고유 키에도 없음(위와 같은 코드 대조) | 예 | 예 | 더함 ⌘, |

### 4.2 남긴 것

| 후보 | 제목 키 | VS Code macOS 기본 키 | macOS 관례 키 | (a) | (b) | (c) | (d) | 판정과 이유 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ai.inlineEdit` | `ai.inlineEditPaletteLabel` | ⌘I(인라인 채팅) | 없음 | 예 | 아니오: 같은 동작의 편집기 행 `monaco.taide.aiInlineEdit` 가 이미 ⌘I | - | 예 | 남김(키 겹침) |
| `window.reload` | `app.reloadWindow` | 미확인(사용자 기본 키로 확실하지 않음) | 없음 | 예 | - | - | 예 | 남김(표준 키 미확인) |
| `app.openSettingsFile` | `app.openSettingsFile` | 없음 | 없음 | 예 | - | - | 예 | 남김(표준 키 없음) |
| `view.welcome` | `app.welcome` | 없음 | 없음 | 예 | - | - | 예 | 남김(표준 키 없음) |
| `tab.moveToNewWindow`, `tab.moveToMainWindow` | `tab.moveToNewWindow`, `tab.moveToMainWindow` | 미확인 | 없음 | 예 | - | - | 예 | 남김(표준 키 미확인) |
| `sync.uploadNow`, `sync.downloadNow` | `settings.syncUploadNow`, `settings.syncDownloadNow` | 없음(대응 명령 없음) | 없음 | 예 | - | - | 예 | 남김(표준 키 없음) |
| `cli.connectExternalEditor`, `cli.installShellCommand`, `cli.uninstallShellCommand` | `keymap.cliConnectExternalEditor` 등 | 없음 | 없음 | 예(mac) | - | - | 예 | 남김(표준 키 없음) |
| `git.revertHead`, `git.createTagOnHead`, `git.toggleBlame`, `git.openFileHistory` | `git.revert` 등 | 미확인 | 없음 | 예 | - | - | 예 | 남김(표준 키 미확인) |
| `terminal.runSelectedText` | `terminal.runSelectedText` | 미확인 | 없음 | 예 | - | - | 예 | 남김(표준 키 미확인) |
| `task.runTask` | `task.runTask` | 없음(⇧⌘B 는 다른 명령 "Run Build Task") | 없음 | 예 | - | - | 예 | 남김(표준 키 없음) |
| `terminal.copyImeDebug`, `app.showPerfSnapshot` | `terminal.copyImeDebugLog`, `app.showPerfSnapshot` | 대응 없음(TAIDE 진단) | 없음 | 아니오(실행 경로 없음, 키 바인딩 편집기 unavailable) | - | - | 예 | 남김(명령 실행 안 됨) |
| `monaco.*` 기본 키 없는 행(74개, `grep -c '"defaultBindingLabel": null'`: `cursorRedo`, `deleteInsideWord`, `addCursorsToBottom/Top`, `fontZoomIn/Out/Reset`, `goToTypeDefinition`, `inlineSuggest.trigger`, `sortLines*`, `transformTo*`, 접기 이동 3개, `taide.*` 7개 등) | 각 `keymap.monaco.*` | 원본 카탈로그 `defaultBindingLabel` 이 null(Monaco 기본 키 없음), VS Code 기본 키는 행마다 확인하지 않음 → 미확인 | 없음 | 행마다 다름 | 특기: `taide.saveFile` 은 ⌘S(앱 `save`), `fontZoom*` 은 ⌘=·⌘-(앱 글꼴 키)와 겹침 | - | 예 | 남김(표준 키 미확인 또는 겹침) |
| 새 untitled 파일 | - | ⌘N | ⌘N(새로 만들기) | 아니오: 등록부에 명령 없음 | 아니오: 탐색기 포커스의 ⌘N(새 파일)·⇧⌘N(새 폴더)(`UI/explorer.rs` 2106-2120). 기존 검사 `실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다` 가 원본대로 편집기 ⌘N 무동작을 지킴 | - | - | 남김(새 명령 필요, 키 겹침) |
| 새 창 | - | ⇧⌘N | ⇧⌘N | 아니오: 빈 새 창 명령 없음(`tab.moveToNewWindow` 는 탭 이동) | 아니오: 탐색기 ⇧⌘N | - | - | 남김(새 명령 필요) |
| 다른 이름으로 저장, 모두 저장 | - | ⇧⌘S, ⌥⌘S | ⇧⌘S | 아니오: 등록부에 명령 없음 | - | - | - | 남김(새 명령 필요) |
| 탭 고정 | - | 미확인(⌘K ⇧⏎ 로 기억하지만 확인 못 함) | 없음 | 아니오: 등록부에 명령 없음(탭 메뉴에만) | - | - | - | 남김(새 명령 필요) |
| 창 닫기 | - | ⇧⌘W | ⌘W(이 앱에서는 탭 닫기) | 아니오: 등록부에 명령 없음 | - | - | - | 남김(새 명령 필요) |
| 전체 화면 | - | ⌃⌘F | ⌃⌘F | 아니오: 등록부에 명령 없음(Window 메뉴의 macOS 기본 항목이 맡음) | - | - | - | 남김(새 명령 필요) |
| 줄 바꿈 토글, 문제 보기, 패널 토글, 뒤로·앞으로 | - | ⌥Z, ⇧⌘M, ⌘J, ⌃-·⌃⇧- | 없음 | 아니오: 등록부에 명령 없음 | - | - | - | 남김(새 명령 필요) |

## 5. 원본과 다르게 둔 점(근거)

1. ⌘O(`open-folder`)와 ⌘,(`settings.open`) 기본 키는 원본에 없습니다(2절). 근거는 2026-12-15 사용자 지시이고, 기능표 commands-ui-103·104 의 원본 근거 칸에 "원본에 없음, 2026-12-15 사용자 지시"로 적었습니다.
2. `settings.open` 은 원본 관례(명령에 `keymapId` 를 달고 옛 `actionId` 를 별칭으로 옮김, 2절) 대신 명령과 같은 id 의 키맵 항목을 둡니다. 원본에 이 키가 없어 따를 원본 행 구조가 없고, 행 id 를 `open-settings` 같은 새 id 로 바꾸면 (가) 사용자가 이미 저장한 `actionId: "settings.open"` override 를 옮기는 별칭이 새로 필요하고, (나) 원본 fixture 대조 검사(`command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다`)가 지키는 명령 메타데이터(`keymapId: null`, `runsViaCommand: true`)가 원본과 달라지기 때문입니다. 사용자에게 보이는 결과(키 바인딩 편집기 행 "App: Settings" ⌘,, 재지정·초기화·해제, 팔레트 배지)는 같습니다.
3. 다른 OS 에서는 Ctrl+O·Ctrl+, 입니다. quick-open(Ctrl+P)과 같은 규칙이라 터미널 포커스에서도 앱 키가 먼저 받습니다(묶음 지시). 그래서 Linux·Windows 셸에서 Ctrl+O 제어 문자(bash `operate-and-get-next`, nano 저장)는 셸로 가지 않습니다. 원본 quick-open 의 Ctrl+P 와 같은 성격이고, 키 바인딩 편집기에서 해제·재지정할 수 있습니다. 이 환경(mac)에서는 실행하지 않았습니다(9절).
4. 키 바인딩 편집기에서 `open-folder` 행의 분류는 같은 성격의 quick-open 과 같은 "File"(`keymap.category.file`)입니다. 원본에 행이 없어 원본 분류가 없습니다.
5. 원본 명령 팔레트에는 폴더 열기 명령이 없어 묶음 지시의 "명령 팔레트의 폴더 열기"와 같은 경로는 Welcome 버튼·레일 메뉴의 intent 로 대신했고, 팔레트에 새 명령을 만들지 않았습니다(새 명령 금지).

## 6. 실패 검사 → 통과 기록

| 검사 | 고치기 전(제품 코드 변경 전 실행) | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::audit_tests::추가한_단축키는_키바인딩_편집기에_보이고_정의된_다른_어떤_단축키와도_겹치지_않는다` | `panicked at src/keymap-audit-tests.rs:467:36: open-folder: the keybinding editor has no row`(1 failed) | 통과(mac·비 mac 각각 두 항목) |
| 앱 `shortcut_audit_tests::실제_app_프로젝트가_없을_때_cmd_o는_폴더_고르기를_요청하고_고른_폴더를_연다` | `panicked at src/domains/../application-shortcut-audit-tests.rs:780:9: phase=the picked folder opens as a project`(⌘O 뒤 폴더 고르기 요청 없음) | 통과 |
| 앱 `shortcut_audit_tests::실제_app은_재지정한_폴더_열기_키로만_폴더_고르기를_요청하고_키바인딩_편집기에_추가한_행을_보인다` | `panicked at ...application-shortcut-audit-tests.rs:780:9: phase=the rebound key requests a folder` | 통과 |

- 두 앱 검사의 고치기 전 실행은 한 번에 돌렸고 `0 passed; 2 failed; ... finished in 10.30s` 였습니다. 제품 코드를 되돌려 재현하지 않았습니다(이 lane 규칙).
- 전수 표 4건(`실제_app의_모든_앱_단축키는_*`)의 새 기대(`open-folder` → 폴더 고르기 요청, `settings.open` → 설정 탭)는 구현 전에 썼지만 자료 `keymap-defaults.json` 에 항목이 없어 그 행을 돌지 않았으므로 고치기 전 실패 출력은 없습니다. 구현 뒤 43행 × 4조건이 통과했습니다.

## 7. 검증(실제 명령과 결과 수)

명령의 `…` 는 `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-15` 와 target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-15` 입니다. 모두 `--locked --offline`.

고치기 전 기준(같은 worktree, 1/2 묶음 변경 위, 이 묶음 변경 전):

- UI 전체 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco`: 1078 passed, 0 failed (34 filtered out).
- 앱 lib 필터 `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- commands keymap terminal editor string_audit --test-threads=2 --skip <휴지통 검사 3개>`: 625 passed, 0 failed (770 filtered out, 130.50s).

고친 뒤(마지막 코드 기준):

- UI 전체 같은 명령: 1079 passed, 0 failed (34 filtered out). `cargo fmt` 뒤 마지막 코드로 다시 실행해 같은 수였습니다. 늘어난 1건은 새 UI 검사입니다. `--skip snippet_ --skip 설치된_monaco` 로 뺀 검사는 worktree 에 `node_modules` 가 없어 실행하지 못했습니다(이 묶음 변경과 무관, 메인 병합 게이트에서 실행).
- 앱 lib 필터 같은 명령: 627 passed, 0 failed (770 filtered out, 129.48s). 늘어난 2건은 새 실제 App 검사입니다. `string_audit` 검사는 `commands` 필터에 들어 있고 새 사용자 문구는 없습니다. 흔들려 재실행한 검사는 없습니다.
- 앱 lib `-- shortcut_audit_tests command_dispatch shell_keymap --test-threads=2`: 26 passed, 0 failed (39.94s, `cargo fmt` 전 실행. fmt 는 줄바꿈만 바꿨고 이 검사들은 위 필터 627건에 `shortcut_audit_tests`·`명령_gate는_keymap액션의_*` 로 다시 포함됨, `command_dispatch`·`shell_keymap` 전체는 아래 55건 실행에 포함).
- 앱 lib `-- keybinding_editor override로_라우팅되는 welcome palette command_dispatch shell_keymap zen presentation --test-threads=2 --skip <휴지통 검사 3개>`(키 바인딩 편집기·팔레트·Welcome·catalog override 판정 소비자 보조 확인, 고치기 전 기준 없음): 55 passed, 0 failed (2.43s).
- UI `cargo check --quiet --all-targets --features native-host,inspection`, `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings`: 둘 다 종료 코드 0(경고는 vendored egui `scene.rs` 의 기존 `f32::EPSILON` 한 건).
- 앱 `cargo check --quiet --all-targets`, `cargo clippy --quiet --all-targets -- -D warnings`, `cargo clippy --quiet --all-targets --features inspection -- -D warnings`: 모두 종료 코드 0(경고는 vendored `eframe` manifest·`egui-input`·`wry-preview` 의 기존 경고).
- `cargo fmt -- --check`: UI 종료 코드 0, 앱 종료 코드 0. `cargo fmt` 는 이 묶음 파일 네 개(`keymap.rs`, `keybinding-search.rs`, `command-registry.rs`, `application-shortcut-audit-tests.rs`)의 줄바꿈만 바꿨고 다른 파일은 바뀌지 않음을 `git status` 로 확인했습니다.
- remote-web wasm check 는 원격 삭제(2026-12-14 사용자 결정)로 해당 없음입니다.

## 8. 사용자 실기 항목

자동 검사로 대신하지 못한 것(실제 macOS 폴더 대화상자, 실제 키 입력, 입력기)입니다. 조작 / 기대 결과 / 근거.

1. 프로젝트가 하나도 없는 Welcome 화면에서 ⌘O / macOS 폴더 선택 창이 뜨고, 폴더를 고르면 그 폴더가 프로젝트로 열림, 취소하면 아무 일 없음 / 3.1, 6절 검사는 주입 포트로 "폴더 고르기 요청"과 "고른 폴더가 열림"까지만 확인.
2. 프로젝트를 연 상태에서 편집기 본문·터미널·탐색기 행·명령 팔레트 입력칸에 포커스를 두고 각각 ⌘O / 매번 폴더 선택 창 / 전수 표 4건이 같은 조건을 headless 로 단언.
3. ⌘, / 포커스된 pane 에 설정 탭이 열림(이미 있으면 그 탭이 활성), 프로젝트가 없을 때는 "프로젝트를 먼저 여세요" 안내 / 3.2.
4. 키 바인딩 편집기(⌘K ⌘S)에서 "File: Open Folder"(⌘O)와 "App: Settings"(⌘,) 행이 보임, 각 행을 다른 키로 바꾸면 새 키로만 동작하고 ⌘O·⌘, 는 동작하지 않음, 초기화하면 원래 키로 돌아옴 / 3.1·3.2.
5. 명령 팔레트(⇧⌘P)의 "App: Settings" 행 오른쪽 키 배지가 ⌘, / 3.2.
6. 편집기에서 범위를 고르고 ⌘K ⌘,(선택 영역으로 접기 범위 만들기) / 설정 탭은 열리지 않고 접기 범위가 생김(⌘, 는 chord 둘째 키라 편집기가 받음) / 4.1.
7. 한글 입력기를 켠 상태(조합 없이)로 ⌘O, ⌘, / 영문 입력기와 같은 결과 / 1/2 묶음 QA 3.4 의 물리 키 판정.

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 실제 OS 폴더 대화상자 | GUI 에서 ⌘O | 작업자는 GUI·OS 대화상자를 열지 않음. 검사는 `project_path_picker` 주입 포트 | `rfd` 대화상자의 부모 창·포커스 복귀 같은 OS 경계 | 8절 실기 1 |
| 보조 창의 ⌘O·⌘, | 보조 창 viewport 를 띄워 키 입력 | 보조 창 구동이 무겁고 intent 는 창과 상관없는 경로(`shell_keymap::intent` 앞부분, `domains/settings.rs` 1158-1166 이 보조 창 pane 을 고름) | 보조 창 pass 의 `frame` 으로 여는 대화상자의 부모 창 | 보조 창 단축키 보고가 들어올 때 |
| 비 mac Ctrl+O·Ctrl+, | Linux 에서 터미널 포커스로 Ctrl+O | 이 환경은 mac. UI 검사는 비 mac 키 판정(소유자 0, 모든 포커스에서 `Dispatch`)까지 단언 | 셸로 가던 Ctrl+O 제어 문자가 앱 키가 됨(5절 3, 원본 quick-open 과 같은 성격) | Linux 배포를 검증할 때 |
| 확인 대화상자가 열린 동안 | 저장 안 한 탭 닫기 대화상자를 띄운 채 ⌘O | 1/2 묶음 4절의 기존 설계(대화상자 동안 앱 키맵을 돌리지 않음) | 없음(의도한 차이) | 그 설계를 바꿀 때 |

## 10. 범위 밖 수정과 기존 검사를 바꾼 이유

이 lane 의 영역(키맵 정의·판정·dispatch 와 그 검사) 안이지만 기존 검사의 전제("⌘O·⌘, 는 비어 있음", "기본 키맵은 원본 41개", "`settings.open` 은 기본 키가 없음")가 이번 추가로 바뀌어 고친 검사들입니다. 단언을 지우거나 약하게 하지 않았고, 원본 fixture 는 바꾸지 않았습니다.

- UI `keymap-tests.rs` `keymap_catalog와_override는_...`: 기본 키맵 수 `41` → `41 + ADDED_SHORTCUTS.len()`. `keymap_override는_keymap_id없는_명령행을_...`: `editor.save` 로 잘못 건 override 가 아무것도 실행하지 않음을 보이는 빈 키로 ⌘O 를 쓰고 있어 ⌘L(앱 키맵에 없음)로 바꿈.
- UI `command-registry.rs` 검사: 키맵 수와 `keymap_run` 이 있는 키맵 수에 추가분을 더하고, `keymap_run("open-folder") == Run::OpenFolder` 단언을 더함. `keymap_run("settings.open") == None`(명령 경로로 실행) 단언은 그대로.
- UI `command-palette-tests.rs`: "App: Settings" 배지가 없음 → ⌘,, 기본 키가 없는 예로 `app.openSettingsFile` 배지 없음 단언을 더함, override 로 배지가 바뀌는 예를 ⌘, → ⌘J 로 바꿈.
- UI `keybinding-catalog.rs` fixture 대조 검사: 원본 fixture 에 이 묶음이 선언한 추가분(`settings.open` 기본 키, 마지막 키맵 전용 행 `open-folder`, 충돌 없음, 미지정 목록에서 `settings.open` 제외)을 적용한 기대값과 비교(`with_added_shortcuts`). 나머지 행·충돌·필터·override JSON 은 원본 그대로 비교.
- UI `keybinding-search.rs` fixture 대조 검사: 원본 상태의 행(추가 행 빼고 `settings.open` 을 키 없음으로 되돌린 행)을 원본 fixture 그대로와 비교하고, 실제 행에서는 (가) 추가분을 뺀 나머지 순서가 원본 정렬과 같고 (나) 추가 행이 키가 있는 행 무리에 정렬되며 (다) 자기 라벨로 검색됨을 따로 단언.
- 앱 `command-dispatch.rs` 검사: `KEYMAP_ACTIONS`·`PROJECTLESS_KEYMAP_ACTIONS`·`KEYMAP_DEFAULT_COUNT` 에 추가분 2개.
- 앱 `application-shortcut-audit-tests.rs`: 두 추가 행의 기대(폴더 고르기 요청, 설정 탭)와 관찰 상태(`folder_requests`, `settings`), 모든 장면에 대화상자 대신 기록만 하는 주입 포트.
- `UI/keymap.rs` 에는 검사 전용(`#[cfg(test)]`) 상수 `ADDED_SHORTCUTS` 만 더했습니다(위 UI 검사들이 같은 추가분 목록을 씀).

## 11. 수정(리뷰 반영, 2026-12-15)

- 판정은 그대로입니다(user-16-open, user-16-additions 모두 fixed). 리뷰의 차단 항목은 없었고, 이 묶음에 해당하는 지적은 기능표 commands-ui-103 행의 실기 절 번호뿐이라 "QA 7절"을 "QA 8절"로 고쳤습니다(이 문서의 7절은 검증, 8절이 사용자 실기 항목).
- `ADDED_SHORTCUTS` 와 `keymap-defaults.json` 의 이중 자료원, `settings.open` 전용인 "명령 id == 키맵 id" 매칭 규칙은 리뷰가 동작 문제 없음으로 본 비차단 항목이라 바꾸지 않았습니다. 두 값이 다르면 UI 검사 `추가한_단축키는_키바인딩_편집기에_보이고_정의된_다른_어떤_단축키와도_겹치지_않는다` 가 실패합니다.
- 기능표 상단 합계 표는 지시대로 건드리지 않았습니다. 이 묶음이 commands-ui-103·104 두 행을 더해 합계가 어긋나므로 메인이 병합 뒤 `bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote` 로 재집계해야 합니다(리뷰 예상 616행, commands-ui 104행 중 complete 100행).
- 같은 리뷰 반영에서 1/2 묶음(audit)의 `UI/keymap.rs` 해제 키 계산을 플랫폼별로 고쳤습니다(audit QA 9.1). 이 묶음의 검사는 그 뒤 UI 전체 1080 passed, 앱 lib 필터 627 passed 실행에 포함돼 통과했습니다(audit QA 9.4).
