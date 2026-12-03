# eframe 0.36.2 실험용 수정

이 디렉터리는 crates.io의 eframe 0.36.2 소스입니다. 상위 저작권과 주석은 수정하지 않고 보존했으며 이 복사본은 MIT 라이선스로 사용합니다. 제품 workspace가 아니라 격리 기술 실험에만 연결합니다.

대상은 `src/native/wgpu_integration.rs`입니다. 원본은 root viewport에만 `egui_winit::State::init_accesskit`을 호출하고 추가 창은 호출하지 않습니다. macOS에서 실제 보조 창을 선택하면 화면은 나타나지만 접근성 트리에 내부 컨트롤이 없는 현상을 재현했습니다.

수정은 이벤트 루프 proxy를 공유 상태에 보관하고 신규 viewport를 숨긴 상태로 생성해 State의 AccessKit adapter를 초기화한 뒤 요청한 visible 값을 복구하는 것입니다. 이미 표시된 창에 adapter를 붙이면 accesskit_winit 0.32.2가 panic하므로 초기화 순서는 필수입니다. 접근성 검사를 끄거나 가짜 노드를 주입하지 않습니다.

수정 후 격리 앱의 실제 보조 창에서 checkbox·button·tree 항목·labelled text entry가 macOS AX에 노출됐습니다. 변경 대상은 wgpu backend이며 glow backend는 포함하지 않습니다. 아직 제품 의존성 채택·VoiceOver 실기·전체 hard gate 통과를 의미하지 않습니다. 검증 결과와 유지보수 판단은 `docs/quality-assurance/2026-09-30-m8-native-shell-spike.md`에서 추적합니다.

## 2026-10-02 native 입력 재처리 경계

`src/epi.rs`에 기본 구현이 기존 `raw_input_hook`으로 위임하는 `raw_input_hook_with_replay`를 추가했습니다. `src/native/epi_integration.rs`의 공통 `prepare_raw_input`은 pending 입력과 새 입력을 합치기 전에 pending event 개수를 기록해 새 hook으로 전달합니다. 웹의 기존 hook 호출은 유지합니다.

logic-only 호출은 egui UI pass 없이 필터링된 RawInput을 다음 호출에 다시 붙입니다. 터미널은 pointer 이벤트를 egui의 focus/drag용으로 남기면서 별도 패킷에 복사하므로, 기존 hook만으로는 같은 이벤트를 두 번 복사했습니다. 새 인자는 기존 입력과 새 입력을 값 비교나 추측 없이 구분합니다. 실제 headless 재현에서 2개가 4개로 늘어난 RED를 수정했고, actual Views→PTY 검사에서도 logic 재호출과 두 UI pass 뒤 중복 없는 수신을 확인했습니다. `docs/quality-assurance/2026-10-02-m8-native-terminal-mouse-adapter.md`가 검증 정본입니다. 실제 OS/보조 창 gate는 남습니다.

## 2026-10-27 immediate viewport의 편집 요청

대상은 `src/native/wgpu_integration.rs`입니다. `ViewportCommand::RequestCut`·`RequestCopy`·`RequestPaste`는 `egui_winit::process_viewport_commands`가 그 viewport의 `actions_requested`에 쌓고, 원본은 이를 `egui::Event::Cut`·`Copy`·`Paste`로 바꾸는 drain을 root·deferred viewport 그리기 경로에만 둡니다. `show_viewport_immediate`로 그리는 `render_immediate_viewport`는 이 목록을 읽지 않아 보조 창으로 보낸 요청이 조용히 버려졌습니다(키보드 ⌘C·⌘V는 egui-winit이 키 입력에서 바로 이벤트를 만들어 정상).

수정은 원본 drain을 `push_requested_edits`로 옮겨 두 경로가 함께 쓰게 한 것입니다. root 경로는 원래처럼 그리기 뒤 Screenshot을 먼저 꺼낸 다음 부르므로 동작이 같습니다. immediate 경로는 `take_egui_input` 바로 앞에서 불러, 앞 프레임 root 출력 처리에서 쌓인 요청이 그 viewport의 이번 입력으로 들어갑니다. Paste는 원본과 같이 클립보드 텍스트의 `\r\n`을 `\n`으로 바꾸고 비어 있지 않을 때만 넣습니다. immediate viewport의 Screenshot 요청은 원본처럼 처리하지 않고 목록에 그대로 둡니다. glow backend는 포함하지 않습니다. headless에서는 winit 창·event loop가 없어 이 경로를 직접 실행할 수 없으므로 앱 쪽 검사와 실제 창 확인은 `docs/quality-assurance/2026-10-27-native-app-menu.md`에서 추적합니다.

## 2026-11-02 외부 event loop에서 치명 오류 결과 꺼내기

대상은 `src/native/run.rs`와 `src/lib.rs`입니다. `create_native`가 돌려주는 `EframeWinitApplication`을 앱이 직접 `run_app`으로 돌리면, 창 생성 뒤 그리기 등에서 난 오류는 `WinitAppWrapper.return_result`에 기록되고 event loop만 끝나 호출자는 그 오류를 받을 길이 없었습니다(앱 종료 코드 0).

수정은 `return_result`를 `Rc<RefCell<Result>>`(`SharedResult`)로 바꾸고 `EframeWinitApplication`이 같은 셀을 들게 한 것입니다. `create_wgpu`·`create_glow`는 `EframeWinitApplication`을 직접 만들어 돌려주고 `create_native`는 그것을 그대로 반환합니다. 새 공개 함수 `EframeWinitApplication::take_result`가 셀의 오류를 꺼내고 `Ok(())`를 남깁니다. 원본 `run_native`의 `run_and_return` 경로는 같은 셀에서 꺼내므로 동작이 같습니다. 이벤트 처리·종료 순서는 바꾸지 않았습니다. eframe의 dev-dependency(`directories`)가 lock에 없어 vendored crate 단위 검사는 `--locked --offline`으로 돌릴 수 없고, 앱 `main.rs`가 결과를 돌려주는 경로와 실제 오류 종료는 `docs/quality-assurance/2026-11-02-native-lane-shell-windows-layers.md`에서 추적합니다. wasm 빌드는 `native` 모듈을 포함하지 않습니다.

## 2026-11-09 immediate viewport의 창 핸들

대상은 새 `src/native/immediate.rs`, `src/native/mod.rs`, `src/native/wgpu_integration.rs`, `src/lib.rs`입니다. 앱 보조 창은 `show_viewport_immediate`로 그리는데, 원본 eframe은 그 창의 winit `Window`를 앱에 넘기지 않아 보조 창에 자식 web view(WKWebView)를 붙일 부모가 없었습니다(`eframe::Frame`은 root 창 핸들만 가짐).

수정은 `render_immediate_viewport`가 `take_egui_input` 뒤 그 viewport의 `Arc<Window>`를 복제해 두고, `egui_ctx.run_ui` 동안 thread-local에 넣었다가 끝나면 이전 값으로 되돌리는 것입니다(guard의 `Drop`으로 되돌리므로 다시 들어오는 immediate viewport도 자기 창을 보고 나오면 바깥 창이 복원됩니다). 새 공개 함수 `eframe::immediate_viewport_window()`가 지금 UI pass가 도는 immediate viewport의 창을 돌려주고, 그 밖에서는 `None`입니다. 입력 수집·그리기·출력 처리 순서는 바꾸지 않았습니다. glow backend는 기록하지 않아 항상 `None`입니다. headless 검사는 eframe 렌더러를 쓰지 않으므로 이 경로를 직접 실행할 수 없고, 앱 쪽 검사와 실기 항목은 `docs/quality-assurance/2026-11-09-native-lane-misc-aux-window.md`에서 추적합니다. wasm 빌드는 `native` 모듈을 포함하지 않습니다.

## 2026-11-30 dev-dependency 제거와 결과 셀 공유 검사

대상은 `Cargo.toml`, `src/native/file_storage.rs`, `src/native/run.rs`입니다. 상위 eframe의 dev-dependency `directories`는 앱 lock에 없어, 비멤버 path 의존인 이 crate의 단위 검사를 `--locked --offline`으로 실행할 수 없었습니다(`cargo test -p eframe`이 dev-dependency 때문에 거부됨). 이 의존을 쓰는 곳은 `file_storage.rs`의 검사 전용 `directories_storage_dir`과 상위 검사 `storage_path_matches_directories`뿐이므로 dev-dependency와 그 검사 모듈을 함께 지웠습니다. 배포 코드와 lock은 바뀌지 않습니다.

`run.rs` 끝에 검사 모듈을 두었습니다. 모든 메서드가 `None`·`Ok(EventResult::Wait)`인 가짜 `WinitApp`으로 `WinitAppWrapper`를 만들고 `EframeWinitApplication::new`로 감싼 뒤, wrapper가 가진 셀에 오류를 넣으면 `take_result`가 그 오류를 한 번 꺼내고 다음에는 `Ok(())`를 돌려주는지 확인합니다. 오류를 `new` 뒤에 넣으므로 2026-11-02 수정의 "같은 셀 공유"가 값 복사로 바뀌면 실패합니다. 실행 명령과 결과는 `docs/quality-assurance/2026-11-30-native-lane-followups-emmet-eframe.md`에 있습니다.

## 2026-12-03 위치 이동과 문서 자산 출처

배치 31-A4에서 이 fork를 `experiments/native-shell-spike/vendor/eframe`에서 `native/vendor/eframe`으로 옮겼습니다. 소스는 바꾸지 않았습니다. 지금은 native 앱(`native/taide-native-app`)의 제품 의존이며, 맨 위 문단의 "제품 workspace가 아니라 격리 기술 실험에만 연결"은 2026-09-30 당시의 설명입니다.

같은 날 `native/taide-native-app/vendor/eframe`(문서 자산만 둔 폴더)을 지웠습니다. 그 폴더는 vendored egui 문서 예제의 상대 경로 `../eframe/data/icon.png`를 맞추려고 `data/icon.png`를 따로 두던 곳이고, 이제 같은 상대 경로가 이 fork의 `data/icon.png`를 가리킵니다. 두 파일은 바이트가 같습니다(`cmp`로 확인). 지운 폴더의 README가 적어 둔 출처는 다음과 같습니다: `data/icon.png`는 eframe 0.36.2, 상류 commit `49682f8baa058bf49e011035cfbd6e825f88a5ef`의 `crates/eframe/data/icon.png`이고 Git blob SHA-1은 `4ce7cc588ecd1b3a0bf81a79dc04677c21e9bf98`(12,052 bytes)입니다. 실행 코드는 이 파일을 읽지 않습니다.

## 2026-12-03 상류 재대조와 빠진 기록

배치 31-B5에서 cargo registry 캐시의 eframe 0.36.2 `.crate`와 바이트로 비교했습니다(`docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`). 공통 32파일 중 1파일이 같고, 9파일이 내용이 다르며, 22파일은 파일 끝 줄바꿈만 다릅니다(`README.md`, `src/icon_data.rs`, `src/stopwatch.rs`, `src/native/{app_icon,event_loop_context,macos,winit_integration}.rs`, `src/web/` 15파일. 끝 공백을 빼면 상류와 같습니다). 추가 파일은 `LICENSE-MIT`, 이 문서, `src/native/immediate.rs`, `src/native/paste_shortcuts.rs`이고, 상류의 `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml.orig`는 복사하지 않았습니다. 내용이 다른 9파일은 `Cargo.toml`, `src/epi.rs`, `src/lib.rs`, `src/native/{epi_integration,file_storage,glow_integration,mod,run,wgpu_integration}.rs`입니다.

위 절들에 없던 변경이 하나 있습니다. 2026-10-02에 기본 비활성 feature `preserve_empty_paste_shortcuts`를 더했습니다: `Cargo.toml`의 feature 선언, 새 `src/native/paste_shortcuts.rs`, `src/native/mod.rs`의 모듈 선언, `src/native/epi_integration.rs`의 `on_window_event`(상류 변환 뒤 새 이벤트가 없는 실제 key-down에서만 Paste 명령을 더함)와 `retain_paste_windows`, `src/native/{glow,wgpu}_integration.rs`의 닫힌 창 정리 호출입니다. 클립보드가 비었거나 읽지 못해 상류가 Paste 이벤트를 만들지 않을 때도 키 의도를 앱에 넘기려는 것이고, 텍스트·OS 클립보드 쓰기는 만들지 않습니다. 근거는 `docs/quality-assurance/2026-10-02-m8-native-explorer-clipboard.md` 31행이고 앱이 이 feature를 켭니다(`native/taide-native-app/Cargo.toml`). 바뀌었거나 추가된 `.rs` 파일의 `unsafe` 줄은 상류 14줄과 같은 14줄이며 새 `unsafe`는 없습니다. 결과는 `docs/quality-assurance/2026-12-03-native-gate-b5-security.md` 3절입니다.
