# rw-shell C4 명령 팔레트·키맵

작성일 2026-12-04 · lane rw-shell(브랜치 `lane/rw-shell`) · 대상 ID `remote-web-C4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 C4 행.

## 1. 대상과 원본 근거

C4는 UI `command-registry`·`command-palette`를 remote-web 빌드에서 쓸 수 있게 유지하고, 원격 셸의 명령 팔레트 모드와 키맵 입력을 원격 실행 경로로 보내는 묶음입니다.

| 원본 동작 | 근거 |
| --- | --- |
| 팔레트 모드 | `palette.commandPlaceholder`·`palette.filePlaceholder`·`palette.symbolPlaceholder`·`palette.linePlaceholder` (Commands/Files/Symbol/Line), `palette.workspaceSymbolPlaceholder` |
| 실행 | `Action::RunCommand(id)` → `registry().command(id).runnable(context)`의 `Run` |
| 비활성 표시 | 팔레트 항목의 `is_enabled`는 `Command::is_runnable`과 원격 실행 가능 ID 집합을 함께 씀 |
| 파일 목록 | `search_list_files`(`crates/taide-runtime/src/search_actions.rs` 182행, 앱 `remote-search.rs` 109~114행) |
| 키맵 편집기 | `OpenKeybindingsEditor` → `RemoteActions::open_keybindings` |
| 원격 실행 | `OpenSettingsTab`·`OpenSettingsFile`·`ReopenClosedTab`·`ToggleSidebar`·`Split`·`ToggleZenMode`·`CycleTab`은 기존 `ShellMutation`/`layout_open_tab` 경로 |

## 2. 구현

### 2.1 UI 게이트와 팔레트 필터

- `command-registry.rs`·`command-palette.rs`의 host 전용 타입은 `#[cfg(feature = "native-host")]`로 유지합니다. UI를 native-host 없이(remote-web과 같은 구성)와 `--features native-host,inspection` 양쪽으로 check해 통과했습니다.
- `Scope`에 `allowed_commands: Option<&HashSet<String>>`을 더했습니다. 팔레트는 `command_items`에서 기존 `is_runnable`과 함께 이 집합을 검사해, 원격 실행 경로가 없는 명령을 비활성으로 그립니다. 데스크톱 호출부는 `None`을 넘겨 기존 표시를 유지합니다.

### 2.2 remote-web 팔레트

- `remote-domains/commands.rs`의 `State`가 `Palette`와 `keymap::Windows`를 보유합니다. `RemoteSurfaces::prepare`가 테마·로케일·mac 여부로 팔레트를 만들고, `web-entry`가 `show_dialogs` 뒤에 팔레트를 매 프레임 그립니다.
- `Intent::OpenPalette(entry)`는 Commands/Files/Symbol/Line/WorkspaceSymbols를 엽니다. remote 빌드에는 심볼 인덱스가 없어 Symbol·WorkspaceSymbols 목록은 비고 원본 문구를 씁니다.
- Files 모드는 열려 있을 때 `search_list_files {projectId}`를 보내 목록을 채웁니다. `BrowserEditor`가 `pending_project_files`로 응답을 추적하고 `project_files`에 저장하며, 팔레트 `FileIndex`가 그 목록을 읽습니다. 거부/실패는 오류 toast가 됩니다.
- `Action::RunCommand(id)`는 registry의 `runnable` 결과와 원격 지원 여부를 모두 통과할 때만 실행합니다. 지원 Run은 `OpenPalette`, `OpenSettingsTab`, `OpenSettingsFile`, `OpenKeybindingsEditor`, `ReopenClosedTab`, `ToggleSidebar`, `Split`, `ToggleZenMode`, `CycleTab`입니다. Settings는 `layout_open_tab` kind Settings/AppFile, 나머지는 `ShellMutation`입니다.
- `Action::OpenFile(path)`는 `layout_open_tab` kind File(preview)로 엽니다. `Action::RevealLine`은 연결하지 않았습니다.
- `remote_command_ids`가 registry에서 지원 Run을 가진 명령 ID만 모아 팔레트 `allowed_commands`로 넘깁니다. 따라서 OpenTerminalTab·CloseTab·ShowExplorer·ShowGit·Git·OpenSearch·SaveActiveTab·ToggleTerminal·FocusGroup·MoveTabToGroup·CloseAllTabs·ChangeEditorFontSize·EditDocument·FoldDocument는 팔레트에서 비활성입니다.

### 2.3 키맵 route

- `CanvasContents::raw_input`이 `BrowserEditor`를 받도록 넓혔습니다. `CanvasApp::raw_input_hook`이 `BrowserApplication::update`로 편집기를 빌려 `RemoteSurfaces::route_keymap`을 부릅니다.
- `RemoteState.commands`의 `keymap::Windows::route`가 키 이벤트를 `Decision`으로 바꾸고, `Decision::Dispatch(id)`를 `commands::State::execute`로 보냅니다. `execute`는 팔레트와 같은 `registry().command(id).runnable` + 지원 Run 검사를 거쳐 `Run`을 실행합니다.
- 키맵 overrides는 `RemoteActions::keymap_overrides`로 현재 설정의 `keymap_overrides`를 읽어 넘깁니다. 팔레트가 열려 있으면 키맵 route를 건너뜁니다.

## 3. 검사

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection ...` | exit 0 |
| UI `cargo test ... --features native-host,inspection --lib` | 391 통과, 실패 0 |
| 앱 `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --features inspection ...` | exit 0 (Scope 필드 추가 반영) |
| remote-web host check | exit 0 |
| remote-web `cargo test ... --features inspection` | lib 9 + 통합 53 = 62 통과, 실패 0 |
| remote-web wasm `cargo check ... --target wasm32-unknown-unknown --lib --features web-entry` | exit 0 |
| UI·앱·remote-web `cargo fmt -- --check` | 세 crate 모두 exit 0 |

UI 전체 통합의 `snippet-parser` 5건은 worktree에 `node_modules`가 없어 실패하는 기존 제약이며 이번 변경과 무관합니다. C4 전용 자동 검사는 추가하지 않았습니다.

## 4. 남은 것과 원본 차이

- **Symbol/WorkspaceSymbols**: remote 빌드에 LSP 심볼 인덱스가 없어 두 모드의 목록이 비어 있습니다. LSP 인덱스는 D4(에디터/LSP) 남은 항목입니다.
- **RevealLine**: 팔레트 Line 모드의 `Action::RevealLine`은 원격에서 파일을 열고 줄로 이동하는 경로를 아직 연결하지 않았습니다.
- **키맵 route 범위**: `keymap::Windows::route`는 키 이벤트를 디스패치하지만, 편집기 텍스트 입력과의 우선순위·조합(IME) 처리는 브라우저 실기에서 확인해야 합니다. `composing`은 false로 넘깁니다.
- **파일 목록**: `search_list_files` 응답을 프로젝트별로 캐시하고 재조회는 하지 않습니다. 파일 생성·삭제 뒤 목록 갱신은 후속입니다.
    - 갱신(2026-12-13, base-protocol-9·10·13, shell-7·8·9): 29행과 이 줄의 서술보다 결함이 더 있었습니다. `FileIndex.revision`이 0으로 고정되고 응답 전에도 `paths: Some(&[])`를 넘겨 첫 퀵 오픈이 응답 뒤에도 빈 결과였고, 실패하면 매 프레임 재요청과 오류 toast를 반복했으며, 끊김 때 대기 항목이 남아 영구 로딩이었습니다. 또 분할 레이아웃에서 탭 순환이 무동작이었습니다. 지금은 `remote_commands::ProjectFiles`가 응답마다 revision을 올리고(응답 전 `paths: None`), 실패는 같은 팔레트 관찰 동안 재요청·toast 없이 "결과 없음"으로 두며(원본 `retry: 0` 질의), 끊기면 대기 항목을 비웁니다. 탭 순환은 포커스 leaf의 탭 2개 이상에서만 돕니다. 검사: `remote_surfaces_tests::quick_open::*` 3건, `분할_레이아웃의_탭_순환은_포커스_pane의_탭_사이를_돈다`, `포커스_pane에_탭이_하나면_탭_순환은_명령을_보내지_않는다`. 29행의 "거부/실패는 오류 toast" 역시 원본과 달라 지금은 toast를 띄우지 않습니다(QA `2026-12-13-native-lane-rw-fix-protocol-errors.md`).
- **비활성 표시**: 지원하지 않는 Run은 팔레트에서 비활성으로 보입니다. 다만 registry 자체의 원격 지원 판정은 `remote_command_ids`에 있고, 키맵에서 직접 `execute`할 때도 같은 지원 검사를 합니다.
- **테스트 부채**: C4 전용 자동 검사가 없습니다. 팔레트 모드·비활성 항목·`RunCommand`/키맵 dispatch는 브라우저 실기와 후속 단위 검사가 필요합니다.
- **브라우저 실기**: 팔레트 열기(각 모드), 파일 목록·검색·선택, Settings/Reopen/Split/Zen/Cycle, 파일 열기, 비활성 항목, 키맵 단축키 dispatch, 키맵 편집기.
