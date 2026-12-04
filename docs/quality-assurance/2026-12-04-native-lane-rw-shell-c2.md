# rw-shell C2 환영·경로로 열기·닫기 확인

작성일 2026-12-04 · lane rw-shell(브랜치 `lane/rw-shell`) · 대상 ID `remote-web-C2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 C2 행.

## 1. 대상과 원본 근거

C2는 앱 crate에 있던 환영·경로로 열기·닫기 확인 코드를 host 없이 컴파일되는 UI crate로 옮기고, remote-web이 같은 화면과 흐름을 쓰게 하는 묶음입니다. 이동 뒤 앱은 re-export로 기존 호출부와 동작을 유지합니다.

| 원본 동작 | 근거 |
| --- | --- |
| 경로로 열기 form | `src/features/project/open-project-by-path-dialog.tsx` (입력 trim, 열 때 비우기, Enter/확인, 대기 중 중복 금지, 실패 시 입력 유지) |
| 환영 화면 | `src/widgets/welcome/welcome-container.tsx`, `src/widgets/welcome/welcome-shortcuts.tsx`, `src/entities/system/system.query.ts`(최근 프로젝트) |
| 탭 닫기 확인 | `src/widgets/editor-area/use-request-close-tab.tsx`, `src/widgets/editor-area/close-tabs-serially.ts` (dirty 확인, Save/Discard/Cancel, 여러 탭 순차 닫기) |
| 열기·닫기 명령 | `src/entities/project/project.ipc.ts` 15(`projectOpen`)·17(`projectClose`), `src/entities/layout/layout.ipc.ts` 20(`layoutCloseTab`) |
| 환영 탭 | `layout_open_tab` kind `Welcome`, 원본 `tab.newWelcome` 흐름 |

## 2. 구현

### 2.1 UI crate로 이동

- 새 UI 모듈: `native/taide-native-ui/src/open-path-dialog.rs`, `close-dialog.rs`, `tab-close-batch.rs`, `welcome.rs`. `lib.rs`에 알파벳 위치로 등록했습니다.
- 앱 `open_path_dialog.rs`·`close_dialog.rs`·`tab_close_batch.rs`는 UI 타입을 `pub(crate) use`하는 shim입니다. 기존 호출부(`domains/shell.rs`, `domains/editor.rs`, `application.rs`)는 경로를 바꾸지 않았습니다.
- `open-path-dialog-tests.rs`를 앱에서 UI로 옮기고 UI `open-path-dialog.rs`에 `#[cfg(test)] #[path = "open-path-dialog-tests.rs"] mod tests;`를 두었습니다. `use super::*`가 `egui`·`ResolvedLocale`·`INPUT_ID`·private `path`에 접근합니다. 앱 shim의 테스트 include는 제거했습니다.
- `tab_close_batch`의 inline 테스트는 앱 파일에 그대로 두고, 부모 shim이 `Batch`·`Prepared`·`Task`·`CloseChoice`와 테스트가 쓰던 `Tab`·`TabKind`·`TabId`를 re-export합니다. 테스트 본문과 기대값은 바꾸지 않았습니다.
- `welcome.rs`는 host 의존(`AppState`·`TaskSupervisor`·tokio·`project_list_recent`)이 있는 최근 프로젝트 로더만 앱에 남기고, `display_label`·최근 개수 상수·shortcut 캐시·`content`/`rail` 순수 계산을 `taide_native_ui::welcome`으로 옮겼습니다. 앱 `State`는 같은 공개 메서드(`shortcuts`·`content`·`rail`)를 유지합니다.

### 2.2 remote-web 연결

- `OpenProjectByPath`: `OpenPathDialog`를 열고, 확인 시 trim한 경로를 `project_open {path}`로 보냅니다. 실패하면 dialog를 유지합니다(전송 실패 시 `finish(false)`).
- `OpenWelcome`: `layout_open_tab {projectId, kind:"welcome", title:"Welcome", target, preview:false}`를 보내고, `ShellSurfaces::welcome_content`가 `taide_native_ui::welcome::Shortcuts`로 만든 단축키 행을 돌려줍니다. 최근 프로젝트는 원격이 `project_list_recent`를 거부하므로 `recent: None`(원본 `app.recentProjectsUnavailable`)입니다.
- `OpenFolder`: 원본 원격의 `plugin:dialog|open` → `null`과 같이 무동작입니다.
- `RequestCloseTab`/`RequestCloseTabs`: snapshot에서 탭을 찾아 `tab_close_batch::Batch`를 만들고, dirty 탭이 있으면 `close_dialog::show_titles`로 한 번 확인합니다. Cancel은 batch를 버리고 아무것도 닫지 않습니다. Discard는 batch의 Close 단계에서 `layout_close_tab {tabId}`를 순서대로 보냅니다. clean 탭은 확인 없이 닫습니다.
- Save는 원격에 호스트 저장 파이프라인이 없어 지원하지 않습니다. `common.operationFailed` 오류 toast를 띄우고 batch를 버리며 탭을 유지합니다(저장 없이 닫지 않음).
- `project_open`·`layout_open_tab`·`layout_close_tab`의 서버 거부 응답은 `BrowserEditor`의 `forbidden_responses` 추적에 추가해 원본처럼 오류 toast가 뜨게 했습니다.
- 대화상자 상태는 `web-entry::Contents`가 보유한 `RemoteState`에 남아 프레임 사이에 유지됩니다.

## 3. 검사

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-shell` | lib **391 통과**(기존 389 + 이동한 경로 열기 2), 실패 0. `snippet-parser` 통합 5건은 worktree에 `node_modules`가 없어 `Cannot find module .../monaco-editor/...`로 실패(이 lane의 기존 제약, 이번 변경과 무관) |
| 앱 `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --features inspection --lib --locked --offline --target-dir ... -- welcome --test-threads=2` | 10 통과, 실패 0 |
| 앱 같은 명령 `-- close --test-threads=2` | 11 통과, 실패 0 |
| 앱 같은 명령 `-- tab_close --test-threads=2` | 2 통과, 실패 0 |
| remote-web `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir ...` | lib 9 + 통합 53 = **62 통과**, 실패 0 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir ...` | exit 0 |
| `cargo fmt --manifest-path <UI·앱·remote-web>/Cargo.toml -- --check` | 세 crate 모두 exit 0 |

앱 lib 테스트 컴파일 오류는 0입니다. UI `snippet-parser` 5건은 메인이 병합 때 `node_modules`가 있는 트리에서 실행합니다.

## 4. 남은 것과 원본 차이

- 브라우저 실기(D11): 환영 탭 렌더·단축키, `app.recentProjectsUnavailable`, 경로로 열기 dialog의 trim/Enter/실패 유지, 단일·여러 탭 닫기 확인, Cancel 취소, Save 오류 toast와 탭 유지, 서버 거부 toast. 자동 검사는 상태·명령·UI 대화상자 단위까지입니다.
- Save 미지원: 원본은 dirty 탭을 저장한 뒤 닫지만, 원격은 저장 파이프라인이 없어 저장 없이 닫지 않고 오류 toast만 띄웁니다. 후속 묶음에서 원격 저장 경로를 연결해야 합니다.
- 환영 최근 프로젝트: 원격 서버가 `project_list_recent`를 거부하므로 항상 `recent: None`입니다. 원본 원격과 같은 거부 동작이지만, 실제 목록은 보이지 않습니다.
- 앱 `welcome.rs`의 host 로더는 UI로 옮기지 않았습니다. 사양 C2의 "welcome.rs 이동" 중 host 의존이 없는 순수 부분만 옮긴 것입니다.
- `open-path-dialog-tests.rs`가 앱에서 UI로 이동해 앱 lib 테스트가 2건 줄고 UI lib 테스트가 2건 늘었습니다. 테스트 기대값은 그대로입니다.
