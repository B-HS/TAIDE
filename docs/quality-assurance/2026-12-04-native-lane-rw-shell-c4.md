# rw-shell C4 명령 팔레트·키맵

작성일 2026-12-04 · lane rw-shell(브랜치 `lane/rw-shell`) · 대상 ID `remote-web-C4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 C4 행.

## 1. 대상과 원본 근거

C4는 UI `command-registry`·`command-palette`를 remote-web 빌드에서 쓸 수 있게 유지하고, 원격 셸의 명령 팔레트 4모드와 키맵에서 고른 명령을 원격 실행 경로로 보내는 묶음입니다. 팔레트 모드와 실행 목록은 원본 `src/widgets/command-palette`·`src/shared/lib/command-catalog.ts`와 UI `command-palette-query.rs`의 `Mode`·`PaletteEntry`를 따릅니다.

| 원본 동작 | 근거 |
| --- | --- |
| 팔레트 모드 | `palette.commandPlaceholder`·`palette.filePlaceholder`·`palette.symbolPlaceholder`·`palette.linePlaceholder` (Commands/Files/Symbol/Line), `palette.workspaceSymbolPlaceholder` |
| 실행 | `Action::RunCommand(id)` → `registry().command(id).runnable(context)`의 `Run` |
| 비활성 표시 | 팔레트 항목의 `is_enabled`는 `Command::is_runnable`과 registry enablement 결과를 씀 |
| 파일 열기 | 팔레트 Files 모드 결과는 `layout_open_tab` kind File(preview)로 엶 |
| 키맵 편집기 | `OpenKeybindingsEditor` → `RemoteActions::open_keybindings` (기존 BrowserEditor 경로) |
| 원격 실행 경로 | `Run::OpenSettingsTab`·`OpenSettingsFile`·`ReopenClosedTab`·`ToggleSidebar`·`Split`·`ToggleZenMode`·`CycleTab`은 기존 `ShellMutation`/`layout_open_tab` 경로 |

## 2. 구현

### 2.1 UI 게이트

- `native/taide-native-ui/src/command-registry.rs`·`command-palette.rs`는 host 전용 타입(`Task`, `SymbolIndex`, `WorkspaceSymbolIndex`, task picker 등)을 `#[cfg(feature = "native-host")]`로 묶은 상태를 유지합니다. UI `cargo check`를 native-host 없이(remote-web과 같은 구성) 실행해 통과했고, remote-web이 두 모듈을 import해도 컴파일됩니다.
- 순수 dispatch·표시 API(`registry`, `CommandContext`, `Run`, `Palette`, `Scope`, `FileIndex`, `Action`, `PaletteEntry`)는 공개 상태 그대로 씁니다. C4에서 UI 공개 API를 새로 넓히거나 게이트를 더 풀지 않았습니다.

### 2.2 remote-web 팔레트

- `remote-domains/commands.rs`의 `State`가 `Palette::new(theme, collation, is_mac)`로 팔레트를 만들고, `RemoteSurfaces::prepare`가 테마·로케일·mac 여부를 넘깁니다. `show_palette`는 `NativeShell::show` → intent dispatch → `show_dialogs` 뒤에 매 프레임 호출됩니다.
- `Intent::OpenPalette(entry)`는 `PaletteEntry`의 Commands/Files/Symbol/Line/WorkspaceSymbols를 그대로 엽니다. remote 빌드에는 심볼 인덱스가 없으므로 Symbol·WorkspaceSymbols 목록은 비고 원본 문구(`palette.noResults`/`app.openProjectFirst`)를 씁니다.
- `Scope`는 snapshot의 활성 프로젝트·집중 shell slot·활성 파일 경로·`WindowKind::Main`으로 `CommandContext`를 만들고, `FileIndex`는 root만 채우고 paths는 빈 목록입니다. 파일 목록 조회는 C4에서 연결하지 않았습니다.
- `Action::RunCommand(id)`는 registry의 `Command::runnable` 결과가 있을 때만 `Run`을 실행합니다. 실행한 `Run`은 `OpenPalette`, `OpenSettingsTab`, `OpenSettingsFile`, `OpenKeybindingsEditor`, `ReopenClosedTab`, `ToggleSidebar`, `Split`, `ToggleZenMode`, `CycleTab`입니다. Settings 탭은 `layout_open_tab` kind Settings/AppFile, 나머지는 `ShellMutation`으로 보냅니다.
- `Action::OpenFile(path)`는 `layout_open_tab` kind File(preview)로 엽니다. `Action::RevealLine`은 연결하지 않았습니다.
- 실행하지 않는 `Run`(OpenTerminalTab, CloseTab, ShowExplorer, ShowGit, Git, OpenSearch, SaveActiveTab, ToggleTerminal, FocusGroup, MoveTabToGroup, CloseAllTabs, ChangeEditorFontSize, EditDocument, FoldDocument)은 현재 무동작입니다. CloseTab은 C2의 닫기 확인 경로를 팔레트에서 다시 부르지 않도록 비워 두었습니다.

## 3. 검사

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir ...` | exit 0 |
| UI `cargo test ... --features native-host,inspection --lib` | 391 통과, 실패 0 |
| remote-web `cargo check ... --features inspection` | exit 0 |
| remote-web `cargo test ... --features inspection` | lib 9 + 통합 53 = 62 통과, 실패 0 |
| remote-web wasm `cargo check ... --target wasm32-unknown-unknown --lib --features web-entry` | exit 0 |
| UI·앱·remote-web `cargo fmt -- --check` | 세 crate 모두 exit 0 (앱은 변경하지 않았지만 검사만 실행) |

UI 전체 통합의 `snippet-parser` 5건은 worktree에 `node_modules`가 없어 실패하는 기존 제약이며 이번 변경과 무관합니다. 앱은 변경하지 않아 앱 전체 검사를 생략했습니다.

## 4. 남은 것과 원본 차이

- **키맵 dispatch 미완료**: 팔레트의 `RunCommand` 경로는 원격 실행 경로로 가지만, 실제 키 입력을 `keymap::Windows::route`에 넣어 `Decision::Dispatch(id)`를 실행하는 경로는 아직 없습니다. 키맵 편집기 자체는 기존 `OpenKeybindings`로 열립니다.
- **파일 목록 미연결**: Files 모드는 `paths: []`라 항상 빈 목록입니다. 원본의 프로젝트 파일 목록은 `search_list_files`/file index와 연결해야 합니다.
- **Symbol/WorkspaceSymbols 비어 있음**: remote 빌드에 심볼 인덱스가 없어 원본 문구만 보입니다.
- **비활성 표시 불완전**: registry가 runnable로 보는 비-host `Run` 14개(OpenTerminalTab, CloseTab, ShowExplorer, ShowGit, Git, OpenSearch, SaveActiveTab, ToggleTerminal, FocusGroup, MoveTabToGroup, CloseAllTabs, ChangeEditorFontSize, EditDocument, FoldDocument)는 팔레트에서 활성으로 보이지만 선택해도 무동작입니다. 원본/데스크톱 결정(`06-decisions.md` 9절 6번)처럼 원격 실행 경로가 없는 명령을 비활성으로 표시하려면 `CommandContext`/palette에 원격 실행 가능 여부를 넘기는 후속 작업이 필요합니다.
- **팔레트 상태 지속**: `Palette`는 `RemoteState.commands`에 들어가 프레임 사이 유지됩니다. 테마가 바뀌면 `prepare_palette`가 기존 팔레트를 유지하므로 새 테마의 appearance로 다시 만들지 않습니다.
- **테스트 부채**: C4 전용 자동 검사를 추가하지 않았습니다. 팔레트 열기·모드 전환·RunCommand dispatch는 브라우저 실기와 후속 단위 검사가 필요합니다.
- **브라우저 실기**: 팔레트 열기(각 모드), 검색·선택, Settings/Reopen/Split/Zen/Cycle 실행, 파일 열기, 비활성 항목 표시, 키맵 편집기 열기.
