# rw-base B1 셸 프레임과 surfaces 골격

작성일 2026-12-04 · lane rw-base(브랜치 `lane/rw-base`) · 대상 ID `remote-base-1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 3.3·6.1절 B1 행.

## 1. 구현

- `native/taide-remote-web/src/remote-surfaces.rs`: `RemoteSurfaces`가 `ShellSurfaces`와 하위 5개 trait를 구현합니다. `Strings`는 `ResolvedLocale`이 있으면 `presentation::message`로 번역하고 없으면 키를 그대로 돌려줍니다. `RemoteState`에 shell·commands·editor·explorer_search·git·terminal_agent·settings·preview의 `State`를 둡니다.
- `native/taide-remote-web/src/remote-domains/{shell,commands,editor,explorer_search,git,terminal_agent,settings,preview}.rs`: 영역별 `State`와 `apply_intent` 틀. shell 외 7개 영역의 `Intent`는 remote-web 빌드에 있는 변형을 모두 나열한 exhaustive match입니다.
- `ShellIntent` 최상위 32개를 `RemoteSurfaces::apply_intent`에서 exhaustive match로 처리합니다. `Mutate`는 기존 `shell::mutation_call`을 그대로 씁니다. `RevealPath`·`OpenPath`·`MoveTabToWindow`는 원본과 같은 `system_reveal_path`·`system_open_path`·`layout_move_tab_to_window`를 보냅니다. `OpenFolder`만 원본 원격의 대화상자 `null`처럼 무동작입니다. `OpenProjectByPath`·`OpenWelcome`·`OpenFile`·`CopyText`·`RequestCloseTab(s)`·그룹/표시 대화상자 변형은 `remote-domains/shell.rs`의 `State` 메서드로 넘겼고, 그 메서드는 C1·C2·B4가 채웁니다.
- 영역 변형 8개는 각 `apply_intent`로 위임합니다. B1이 직접 연결한 중첩 변형은 `commands::Intent::OpenKeybindings`(기존 `BrowserEditor::open_keybindings`)와 `settings::Intent::OpenSettings`·`OpenSettingsFile`(포커스 프로젝트·pane에 `layout_open_tab` kind `Settings` / `AppFile{Settings}`, 기존 `AppFileOpens::settings_call`과 같은 인자)입니다.
- `native/taide-remote-web/src/web-entry.rs`: `Contents::show`가 `PresentationState::shell_colors()`와 `ShellSnapshot` 복제본, 로케일로 `NativeShell{scope: Main, has_title_bar: false}`를 만들어 `show`를 호출하고 반환된 intents를 dispatch합니다. splash 게이트(`data-theme-ready`·`data-locale-ready`)는 그대로입니다.
- `native/taide-remote-web/src/browser-editor.rs`: `impl RemoteActions`. `show_tab`이 `TabKind::File`을 `bind_project_file` + `show_file`, `Settings`를 `settings_owner::Owner` + `show_settings`, `AppFile`을 `app_files::Owner` + `show_app_file`로 기존 화면에 연결합니다.
- `native/taide-remote-web/src/lib.rs`: 영역 모듈 8개와 `channels`(전 target), `web_fonts`·`browser_platform`(wasm32)을 등록했습니다. 세 파일은 B2~B4가 채울 빈 모듈입니다.
- Cargo.toml·Cargo.lock은 바꾸지 않았습니다.

## 2. 중첩 Intent 수

사양 3.3절은 remote-web 빌드 중첩 변형을 69개(commands 2, editor 4, explorer_search 8, git 50, terminal_agent 1, settings 3, preview 1)로 적었습니다. 실제 `native/taide-native-ui/src/intents/explorer_search.rs`에는 `OpenAuxiliarySearch`가 더 있어 **70개**(explorer_search 9)입니다. match는 실제 enum 70개를 모두 나열해 컴파일로 확인했습니다. 사양 수치와 차이가 나므로 메인이 사양 쪽을 갱신해야 합니다.

## 3. Forbidden 오류 toast 경로

- `BrowserEditor`에 `forbidden_responses: BTreeSet<u32>`를 더했습니다.
- `RemoteActions::invoke`가 `system_reveal_path`·`system_open_path`·`layout_move_tab_to_window`일 때만 invoke seq를 기록합니다.
- `BrowserEditor::poll`의 `Delivery::Response` 처리에서 기존 app_files/mirrors/dirty/files보다 먼저 그 seq를 소비합니다. `Err(value)`면 `serde_json::from_value::<AppError>(value.clone())`로 오류를 만들어 `Feedback::Ipc`로 보내고, 기존 `show_feedback` → `toasts.ipc_error` 경로가 원본 `notifyError`와 같은 오류 toast를 그립니다. 성공 응답은 조용히 버립니다. 연결이 끊기면 기록을 비웁니다.
- 다른 명령의 오류 표면은 바꾸지 않았습니다.

## 4. 검사

실행한 명령과 결과입니다. 모두 rw-base target-dir을 씁니다.

1. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base --no-fail-fast`
   - 통과: lib 4 + 통합 53 = **57**, 실패 0. 기존 53건은 그대로입니다.
   - 새 검사 `src/remote-surfaces-tests.rs`: `영역_밖_24개_변형은_명령과_인자_또는_무동작으로_연결된다`(24행 표, `ShowOpenProjectNotice`만 `app.openProjectFirst` info toast), `고정_snapshot으로_native_shell_한_프레임을_렌더한다`(`Context::run_ui` + 1280×720 `RawInput`, 고정 snapshot 1 project·1 slot·파일/설정 탭 2개, intents 없음·shape 존재·활성 파일 탭 `show_tab` 1회), `최근_project_변형은_열려_있지_않으면_root로_연다`, `drop_edge는_기존_분할_인자로_전달된다`.
2. `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir ...`: exit 0.
3. `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir ...`: exit 0.
4. `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: exit 0.
5. host `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir ...`: exit 0.

경고는 기존 외부 crate(vendored eframe `homepage`, egui-input `f32::EPSILON`)와 probe의 기존 remote-web 경고(`Feedback` 필드 4건, `show_keybindings`·`show_feedback` 미사용)뿐입니다.

## 5. 남은 골격과 테스트 부채

- 상태바는 `StatusOutput = ()`와 빈 `status_bar`입니다(C3).
- 탐색기 패널은 `ExplorerSearchSurfaces`의 빈 구현이라 배경만 그립니다(E1~E3).
- 레일·탭 아이콘은 `rail_icon`·`tab_icon` 기본 no-op입니다.
- 문제 패널은 `problems_open = false`, 그리기 없음입니다.
- 보조 창은 `WindowScope::Main`만 그립니다.
- 브라우저 실기 확인 항목: 실제 페이지에서 레일·슬롯·탭 바와 파일/설정 탭 내용이 그려지는지, `system_reveal_path`·`system_open_path`·`layout_move_tab_to_window`의 서버 Forbidden 응답이 원본과 같은 오류 toast로 보이는지. 자동 검사는 host 렌더와 명령 표까지입니다.
- 새 검사 중 실제 `BrowserEditor`의 `show_tab` 경로는 host 테스트의 fake `RemoteActions`로 대체됐습니다. 실제 file/settings 탭 렌더는 브라우저 실기 몫입니다.
- `settings::Intent::ChangeEditorFontSize`는 아직 H1로 넘겼고, `commands::Intent::OpenPalette`는 C4 대기입니다.
- `OpenProjectInSlot`의 명령 인자는 `{"request": {"path": null, "projectId", "targetSlot", "edge"}}` 형태입니다. `TabWindowTarget`은 서버와 같이 `{"kind": "newAuxiliary"}`로 직렬화됩니다(검사에서 고정).

## 6. 원본과 다르게 둔 점

- `OpenFile`은 원격 원본에서 `plugin:dialog|open`이 `null`이라 무동작이지만, B1은 C2가 채울 `shell::State::open_file_dialog`로 넘겼습니다. 현재 동작은 무동작입니다.
- 위 5절의 골격 항목은 B1 완료 조건 밖(후속 묶음)이라 빈 구현으로 두었습니다.
