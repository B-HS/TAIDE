# 배치 31-B7: 데이터·rollback 호환 자동 검사 (gate-b7 lane, 묶음 data-compat)

> 작성일: 2026-12-03 · lane `gate-b7`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/gate-b7`, 기준 커밋 `ab4cb524`) · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B7 · 메인 채택 결정 4건(lane 지시)
> 범위: 31-B7 절차 1·3·4의 자동 검사. 절차 2(native → Tauri → native 실제 앱 왕복)는 GUI와 사용자 홈 경로가 필요해 하지 않았고 6절에 사용자 실기 절차로 남겼습니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않았습니다.
> 상태: 자동 검사 부분 완료(partial). 검사 중 native가 쓴 편집기 뷰 상태를 Tauri `v0.3.0`(Monaco 0.56.0)이 읽다가 예외를 던지는 결함 1건을 찾아 고쳤습니다(4절). 31-B7 완료 기준의 "왕복 뒤 데이터 손실 없음 기록"은 사용자 실기 뒤에 채워집니다. 리뷰 반영 수정은 8절입니다.

## 1. 대상과 결과 요약

| 절차 | 결과 |
| --- | --- |
| 1. Phase 0 fixture 검사 6개 | 메인이 2026-12-03 루트 workspace 검사에서 통과를 확인함(lane 지시). 이 lane은 다시 돌리지 않음 |
| 1. native가 쓴 layout·session·settings를 공용 로더가 읽음 | `crates/taide-runtime/tests/native_data_compat.rs` 새 검사 3개 통과. layout fixture는 native 실제 쓰기 경로의 출력과 같다는 것을 native 검사가 확인(골든) |
| 3. native 전용 파일·필드 목록과 무시 확인 | 2절 표. 공용 복원이 `native-window-state.json`을 경고·백업·재기록 없이 넘김은 검사로 확인. 뷰 상태(`viewState`) 안의 native 전용 키는 Rust 로더가 불투명 문자열로 넘기므로 검사가 보이는 것은 바이트 보존까지이고, Tauri TS·Monaco가 그 키를 무시한다는 것은 2.2절의 소스 읽기 근거(원본 라이브러리 실행 검사 없음) |
| 4. 미래 schema를 조용히 낮춰 쓰지 않음 | 파싱되고 값이 범위 안인 미래 version 파일(모르는 필드만 더한 additive 형태)은 공용 복원(Tauri와 같은 함수)과 native 실제 App 시작·종료 모두 다시 쓰지 않음. layout은 메모리에서만 기본값으로 대신하고 settings·session은 version을 그대로 유지. 그 밖의 읽기 경로(타입이 바뀌어 파싱되지 않는 파일, sanitize가 값을 바꾸는 settings)는 읽을 때 백업·기본값·재기록으로 가며 v0.3.0과 같은 동작임을 검사로 고정(3.1절, 7절). 사용자가 바꾼 뒤의 저장 정책은 결정 필요(7절) |
| 추가 결함 | native 뷰 상태의 `"firstPosition": null` 때문에 Tauri의 Monaco `restoreViewState`가 `TypeError`를 던져 편집 영역 오류 경계까지 갈 수 있음 → 고침(4절) |

## 2. native만 쓰는 파일과 필드

코드에서 뽑은 목록입니다. 데이터 경로는 shell-15 결정대로 Tauri와 같은 `~/Library/Application Support/net.gumyo.taide`이고, 그 아래 파일은 모두 공용 `AppPaths`(`crates/taide-model/src/paths.rs` 14-68)와 공용 crate 저장 함수로 씁니다. native 앱 src에서 데이터 디렉터리에 직접 쓰는 곳은 아래 1행뿐입니다(`rg "data_dir\.join\("`, `std::fs::write`, `OpenOptions` 검색, 검사 코드 제외).

### 2.1 파일

| 파일 | 쓰는 곳 | Tauri `v0.3.0`이 읽는가 | 확인 |
| --- | --- | --- | --- |
| `native-window-state.json`(데이터 디렉터리 바로 아래, `{"main": {width, height, position, maximized, fullscreen}}`) | `native/taide-native-app/src/window-state.rs` 13(`FILE_NAME`), 101-113(`load`), 314-318(`Tracker::save`) | 읽지 않음. 공용 복원(`crates/taide-runtime/src/project_actions.rs` 23-62)은 `settings.json`, `session.json`, `projects/<id>/project.json`, `projects/<id>/layout.json`만 열고, 테마·언어팩·snippet·plugin·LSP 목록은 각자 하위 폴더만 나열함. Tauri 창 위치는 window-state 플러그인 파일을 따로 씀 | 검사 `native가_쓴_layout_session_settings와_native_전용_파일을_공용_복원이_경고없이_그대로_읽는다`: 파일을 둔 채 복원해 경고 0, 바이트 그대로 |
| `native-latency.json`(데이터 디렉터리 바로 아래, `TAIDE_PERF`가 켜진 실행의 종료 때만. 형식은 `docs/quality-assurance/2026-12-03-native-gate-b4-instrumentation.md` 3절. 2026-12-04 gate-b4 lane 추가) | `native/taide-native-app/src/perf_latency.rs` 13(`FILE_NAME`), 355-(`Recorder::write_to`), `src/application.rs` 1313-1320(`on_exit`) | 읽지 않음. 공용 복원(`crates/taide-runtime/src/project_actions.rs` 23-62)이 여는 파일은 위 행과 같고 이 파일은 그 목록 밖. `src`·`src-tauri`·`crates`에 이 이름을 읽거나 쓰는 코드가 없음(`native-latency` 검색 결과는 `perf_latency.rs`뿐) | 앱 검사 `실제_app은_종료_때_격리_데이터_디렉터리에_native_지연_파일을_qa_형식으로_쓴다`: 실제 종료(`on_exit`)로 파일을 쓴 격리 데이터 디렉터리를 공용 `restore_state`로 복원해 경고 0, 파일 바이트 그대로 |
| `<--data-dir>/logs/`(격리 실행 전용) | `native/taide-native-app/src/bootstrap.rs` 21, 54-66 | 해당 없음. 제품 실행(`--data-dir` 없음)은 Tauri와 같은 `~/Library/Logs/net.gumyo.taide`에 같은 형식으로 씀(shell-15 log-coexistence) | 코드 확인만 |
| 단일 인스턴스 소켓 `$TMPDIR/taide-native-<fnv1a>.sock` | `native/taide-native-app/src/single-instance.rs` 41-46 | 데이터 디렉터리 밖, 종료 때 지움(`SocketFile` drop, 50-56) | 코드 확인만 |

### 2.2 필드

| 위치 | native 전용 내용 | v0.3.0이 무시하는 근거 |
| --- | --- | --- |
| `settings.json`, `session.json`, `project.json`, `layout.json` 구조 | 없음. 두 앱이 같은 `taide-model` 구조체와 같은 저장 함수(`taide_settings::service::save_settings`, `taide_project::service::save_session`·`save_project`, `taide_layout::service::save_layout`)를 씀. `git diff v0.3.0 HEAD -- crates/taide-model/src/{layout,settings,project}.rs`의 차이는 `find_leaf` 함수 이동뿐이고 `TabKind` 등 저장 형식 변화 없음 | 공용 crate 동일(중복 검사 만들지 않음) |
| `layout.json` 탭 `viewState`(문자열) 안 `contributionsState["editor.contrib.folding"].collapsedRegions[].taideBodyHash` | `native/taide-native-app/src/editor-view-state-folding.rs` 29-30, 145 | Rust 로더는 `Tab.view_state: Option<String>`(`crates/taide-model/src/layout.rs` 118-119)으로 문자열 그대로 넘김. TS는 `JSON.parse` 뒤 Monaco `restoreViewState`에 넘기고(`src/widgets/editor-pane/use-editor-view-state.ts` 31-42, 157-167), Monaco `applyMemento`는 `startLineNumber`·`endLineNumber`·`checksum`·`isCollapsed`·`source`만 읽음(`node_modules/monaco-editor/esm/vs/editor/contrib/folding/browser/foldingModel.js` 155-178) |
| 같은 곳 `provider: "native"` | `editor-view-state-folding.rs` 149 | Monaco `restoreViewState`는 `foldedImports`와 `collapsedRegions`만 읽음(`folding.js` 133-151) |
| `viewState` 최상위의 모르는 키, 모르는 contribution id | native가 이전 값에서 보존(editor-67, `editor-view-state.rs` 169-203 `apply_to`) | Monaco는 `cursorState`·`viewState`·`contributionsState`만 읽고(`codeEditorWidget.js` 742-761), contribution은 등록된 id만 찾음(`codeEditorContributions.js` 70-76) |
| `viewState.viewState`에 기준 위치가 없을 때의 형태 | 고친 뒤: `firstPosition`·`firstPositionDeltaTop` 키 없이 `scrollTopWithoutViewZones`만 씀(4절) | Monaco `reduceRestoreState`는 `firstPosition`이 `undefined`이면 `scrollTopWithoutViewZones`를 쓰는 이전 형식 경로로 감(`viewModelImpl.js` 586-604) |
| hot-exit mirror `projects/<id>/buffers/*.json`의 `write_id` | `crates/taide-file/src/service.rs` 35-36, 291-306(`mirror_dirty_with_receipt`, v0.3.0 뒤 추가, `taide-runtime` `file_actions`가 씀) | v0.3.0의 `MirrorFile`(`git show v0.3.0:crates/taide-file/src/service.rs` 26-32)은 `deny_unknown_fields`가 없어 serde 기본값대로 무시. 지금 공용 crate의 `deny_unknown_fields` 두 타입(`MirrorWriteReceipt`, `ThemeEditorContext`)은 디스크에 쓰지 않는 요청·응답 값 |

Monaco 판본: `package.json`의 `monaco-editor`는 `0.56.0`이고 `git diff v0.3.0 HEAD -- package.json bun.lock` 차이가 없어 v0.3.0과 같습니다. 위 Monaco 경로는 `/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs/editor/` 기준입니다.

## 3. 추가한 검사

### 3.1 공용 crate(`crates/taide-runtime/tests/native_data_compat.rs`, 루트 workspace 검사에 포함)

검사 위치를 `taide-runtime`으로 한 이유: Tauri 부팅(`src-tauri/src/lib.rs` 917 → `src-tauri/src/domain/project/commands.rs` 567-568)과 native 부팅(`native/taide-native-app/src/bootstrap.rs` 169-181)이 같은 `taide_runtime::project_actions::restore_state`를 부르고, 이 crate가 layout·project·settings crate를 모두 의존해 Cargo 파일을 바꾸지 않고 검사할 수 있기 때문입니다. 공용 로더 파일의 v0.3.0 이후 차이는 함수 이동과 `validate_open_root` 추출뿐이라(`git diff v0.3.0 HEAD -- crates/taide-{layout,settings,project}/src/service.rs crates/taide-runtime/src/project_actions.rs`) 지금 로더의 결과가 v0.3.0 로더의 결과와 같습니다.

| 검사 | 확인 내용 |
| --- | --- |
| `공용_schema_상수와_native_기록_fixture는_롤백_대상_tauri_v0_3_0의_schema와_같다` | `LAYOUT 2`·`SETTINGS 1`·`SESSION 1`·`PROJECT 1`이 v0.3.0 값(상수 `ROLLBACK_RELEASE_*`)과 같고 fixture layout도 version 2. 누가 schema를 올리면 실패해 "native 전용 schema를 쓰기 전까지 Tauri로 되돌아갈 수 있어야 함"(전환 계약 3.1절)을 지키는지 다시 보게 함 |
| `native가_쓴_layout_session_settings와_native_전용_파일을_공용_복원이_경고없이_그대로_읽는다` | native가 쓰는 함수로 session(shell slot·window chrome·group·display 포함)·project·settings를 쓰고, layout은 fixture(native 출력), `native-window-state.json`을 둔 뒤 `restore_state` → 경고 0, session·project·settings·layout이 쓴 값과 같음, 다섯 파일 바이트 그대로(백업·재기록 없음). 이어서 Tauri가 다음 변경 때 쓰는 `save_layout` → `load_layout` 뒤에도 탭 `viewState` 문자열이 바이트 그대로 |
| `필드만_더한_미래_schema_파일은_공용_복원이_오류없이_읽고_다시_쓰지_않으며_layout만_기본값으로_대신한다` | 파싱되고 값이 범위 안인 additive 형태만 다룸. settings·session·project version +1과 모르는 필드, layout version +1을 두고 `restore_state` → 경고 0, session·settings는 미래 version을 그대로 가진 채 알려진 값 사용, layout은 메모리에서만 기본 layout, 네 파일 바이트 그대로. 그 뒤 `save_settings`·`save_session`도 version을 낮추지 않음 |
| `타입이_바뀐_미래_settings와_session은_v0_3_0과_같이_백업하고_기본값으로_시작한다` | 기존 필드의 타입이 바뀐 미래 settings(`editorMinimap`이 문자열)와 session(`projects`가 문자열) → session은 `session.json.bak`으로 옮기고 경고 1건과 함께 기본 session, 원래 파일은 없음. settings는 경고 없이 `settings.json.bak`으로 옮긴 뒤 version 1 기본값을 `settings.json`에 다시 씀(`load_settings` 155-160) |
| `파싱되지_않거나_정리되는_미래_project_layout_settings는_v0_3_0과_같은_경로로_대신한다` | 타입이 바뀐 미래 project(`name`이 객체) → `.bak`으로 옮기고 경고 1건, session 참조로 project를 다시 만듦. 파싱되지 않는 미래 layout(`root`가 문자열) → 경고 없이 메모리 기본 layout, 파일은 읽을 때 그대로이고 다음 `save_layout`에서 version 2로 덮어씀. 범위 밖 값(`editorTabSize` 99)을 가진 미래 settings → sanitize 결과가 달라 읽을 때 version은 유지한 채 모르는 필드를 뺀 값으로 다시 씀(`load_settings` 147-152) |

fixture `crates/taide-runtime/tests/fixtures/native-written-v1.json`:

- `monacoViewState`: Tauri(Monaco)가 썼다고 가정한 탭 뷰 상태. 모르는 최상위 키 `futureField`, 모르는 contribution `editor.contrib.futureContribution`, 접기 contribution의 Monaco 키 `foldedImports`를 넣었습니다.
- `layout`: 위 값을 가진 탭을 native가 갱신해 쓴 `layout.json` 그대로. 3.2절 골든 검사가 native 실제 쓰기 경로의 출력과 같음을 확인하므로, native 쓰기 형식이 바뀌면 그 검사가 실패해 fixture를 다시 맞추게 됩니다. 값(접기 checksum `610988`, `taideBodyHash`)은 native 출력에서 가져왔습니다. 이 값은 원본 동작의 기준 자료가 아니라 "native가 쓴 표본"이고, Monaco checksum 호환은 기존 검사 `접기_checksum은_설치_monaco의_utf16_signed_값과_호환되고_수동_열림을_복원한다`가 맡습니다.
- `nativeWindowState`: `window-state.rs` 25-33 `WindowState`를 `BTreeMap<"main", _>`로 쓴 형태.

### 3.2 native 앱 lib

| 검사 | 파일 | 확인 내용 |
| --- | --- | --- |
| `공용_로더_fixture의_layout은_native_캡처_병합_종료_flush가_실제로_쓴_파일과_같다` | `native/taide-native-app/src/editor-view-state-tests.rs` 761- | 실제 종료 경로(`application.rs` 2567-2571: 캡처 → `editor_view_state::apply` → `host::flush_layouts`)와 같은 순서로 실제 `EditorStore` 뷰(선택·scroll·접힌 영역)를 캡처·병합·flush해 디스크의 `layout.json`이 fixture `layout`과 같음(뷰 상태는 JSON 값으로 비교). `futureField`, 모르는 contribution, `foldedImports`가 보존됨 |
| `캡처_scroll은_기준_위치_유무에_따라_monaco가_읽는_scroll_키만_쓴다` | 같은 파일 454- | 4절 결함의 실패 검사. 기준 위치가 없으면 `firstPosition`·`firstPositionDeltaTop` 키가 없고 `scrollTopWithoutViewZones`가 있음. 있으면 `firstPosition`·`firstPositionDeltaTop`에 값이 있고 `scrollTopWithoutViewZones` 키가 없음 |
| `실제_app_필드만_더한_미래_schema_파일_4종은_시작과_종료에서_다시_쓰지_않는다` | `native/taide-native-app/src/application-data-path-tests.rs` 433- | 실제 진입 순서(`main.rs` 41 `Launch::parse` → `bootstrap::restore` → `NativeApplication`)로 `--data-dir` 격리 디렉터리를 열고, 모르는 필드만 더한 미래 version 파일 4종으로 2초 동안 프레임을 돌린 뒤 실제 종료(`on_exit`, layout flush 포함) → 네 파일 바이트 그대로, 종료 뒤 남은 작업 0. Keychain은 가짜 저장소. 타입이 바뀌거나 sanitize가 값을 바꾸는 미래 파일은 같은 `restore_state`를 거치므로 3.1절 두 검사가 맡음 |

shell-15의 기존 검사(`제품_경로_복원은_지원하지_않는_미래_layout과_plugin_manifest를_거부하고_원본_파일을_보존한다`)는 복원 직후 layout·plugin manifest만 봤고, 새 검사는 실제 App 시작·종료까지 settings·session·project를 더해 봅니다.

## 4. 고친 결함: native 뷰 상태의 `firstPosition: null`

- 증상: native가 편집기 뷰 상태를 캡처할 때 scroll 기준 위치(`observed.anchor`)가 없으면 `{"firstPosition": null, "firstPositionDeltaTop": null, "scrollTopWithoutViewZones": y}`를 썼습니다(`ScrollState`의 `Option` 필드가 `null`로 직렬화). 3.2절 골든 검사의 첫 출력에서 확인했습니다.
- 원인과 영향: Monaco `reduceRestoreState`(`viewModelImpl.js` 586-598)는 `typeof firstPosition === 'undefined'`일 때만 이전 형식 경로(`scrollTopWithoutViewZones`)로 가고, `null`이면 `model.validatePosition(null)`(`textModel.js` 765-775)에서 `position.lineNumber`를 읽다 `TypeError`를 던집니다. Tauri TS는 `cursorState` 배열과 `viewState` 객체만 확인하고 넘기므로(`use-editor-view-state.ts` 31-42) native에서 되돌아간 Tauri v0.3.0이 그런 탭을 열면 `restoreViewState`를 부르는 `useEffect`(157-167) 안에서 예외가 납니다. React는 effect 안의 예외를 가장 가까운 오류 경계로 보내므로 `src/widgets/app-shell/project-shell.tsx` 156의 편집 영역 오류 경계(`errorBoundary.editorArea`)가 그 프로젝트의 편집 영역 전체를 대체 화면으로 바꿀 수 있습니다. 같은 탭을 다시 그리면 같은 값으로 다시 예외가 납니다.
- 이미 쓴 데이터: 수정 전 native 빌드가 디스크에 쓴 `null` 뷰 상태는 그 탭의 뷰 상태가 다시 저장될 때까지 Tauri에서 계속 예외를 냅니다. 고친 native로 그 탭을 한 번 열었다가 종료하면 `apply_to`가 최상위 `viewState` 키를 통째로 바꾸므로(`editor-view-state.rs` 199) `null` 없는 값으로 다시 쓰입니다. native는 출시 전이라 개발 데이터에만 해당합니다(6절 주의).
- 수정: `native/taide-native-app/src/editor-view-state.rs` 61-69 `ScrollState`의 `first_position`·`first_position_delta_top`·`scroll_top_without_view_zones`에 `#[serde(skip_serializing_if = "Option::is_none")]`. 세로 위치 키로는 기준 위치가 있으면 `firstPosition`·`firstPositionDeltaTop`만, 없으면 Monaco가 원래 읽는 이전 형식(`scrollTopWithoutViewZones`)만 씁니다(`scrollLeft`는 늘 씀). 세 번째 attribute는 리뷰 반영(8절)으로, 기준 위치가 있을 때 남던 `"scrollTopWithoutViewZones": null`을 없애 출력을 대칭으로 맞춘 것입니다. Monaco는 `firstPosition`이 있으면 그 값을 읽지 않아 동작 차이는 없습니다. native 자신의 복원은 키가 없어도 `None`으로 읽으므로 동작 변화가 없습니다(편집기 뷰 상태 검사 13개, 실제 App 뷰 상태 검사 15개 통과).
- 범위 밖 수정 사유: editor 영역 파일이지만 31-B7의 "native가 쓴 데이터를 Tauri가 읽을 수 있어야 함"(전환 계약 3.1절)을 직접 깨는 결함이고 attribute 세 줄로 끝나 최소로 고쳤습니다. editor-67 행의 판정·설명은 바꾸지 않았습니다(사용자에게 보이는 동작 변화 없음).

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path crates/taide-runtime/Cargo.toml --test native_data_compat --locked --offline --target-dir <lane target>` | 3 통과(fixture 수정 뒤 재실행 포함) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... -- 캡처한_scroll은_monaco --test-threads=2`(수정 전, 이름 변경 전) | 1 실패: `{"firstPosition": Null, "firstPositionDeltaTop": Null, ...}` — 결함 재현 |
| `cargo test ... --lib -- editor_view_state --test-threads=2`(수정 뒤) | 13 통과 |
| `cargo build --quiet ... --example native-lsp-mock` 뒤 `cargo test ... --lib -- application::view_state_tests data_path_tests --test-threads=2` | 18 통과(실제 App 뷰 상태 15, 데이터 경로 3). LSP mock 없이 처음 돌렸을 때 15개가 "build the native-lsp-mock example" 로 실패한 것은 준비 누락이라 mock을 만든 뒤 다시 돌림 |
| fixture 줄바꿈 정리 뒤 `cargo test ... --test native_data_compat`, `cargo test ... --lib -- editor_view_state 미래_schema --test-threads=2` | 3 통과, 14 통과(뷰 상태 13, 실제 App 미래 schema 1) |
| `cargo check --quiet --all-targets --manifest-path crates/taide-runtime/Cargo.toml ...` | 통과 |
| `cargo check --quiet --all-targets --manifest-path native/taide-native-app/Cargo.toml ...` | 통과(기존 경고만) |
| `cargo fmt --manifest-path crates/taide-runtime/Cargo.toml -- --check`, `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과(처음 지적된 차이는 이번에 추가한 코드뿐이라 그대로 맞춤) |
| 리뷰 반영 뒤(8절) `cargo test ... --test native_data_compat` | 5 통과(기존 3, 새 2). 검사 이름 변경 뒤 다시 실행해 5 통과 |
| 리뷰 반영 뒤 `cargo test ... --lib -- editor_view_state 미래_schema --test-threads=2` | 14 통과(뷰 상태 13, 실제 App 미래 schema 1) |
| 리뷰 반영 뒤 `cargo test ... --lib -- application::view_state_tests --test-threads=2` | 15 통과(`scrollTopWithoutViewZones` attribute 추가로 출력이 바뀌어 실제 App 뷰 상태 검사를 다시 실행) |
| 검사 이름 변경 뒤 `cargo test ... --lib -- data_path_tests --test-threads=2` | 3 통과(새 이름 포함 데이터 경로 3) |
| 리뷰 반영 뒤 `cargo check --quiet --all-targets` 두 crate, `cargo fmt ... -- --check` 두 crate | 통과(앱은 기존 경고만). 앱 검사 이름이 100열을 넘어 rustfmt가 줄을 나누려 해 이름을 줄여 맞춤 |

실행하지 않은 것: 루트 workspace `cargo clippy --workspace --all-targets -- -D warnings`(lane 허용 명령 목록에 clippy가 없음, 메인 병합 게이트에서 실행), 필터 없는 앱 전체 검사와 루트 workspace 전체 검사(메인 병합 게이트), `bun run format:check`(worktree에 `node_modules`가 없고 lane이 prettier를 실행할 수 없음). 새 fixture JSON은 `crates/`가 `.prettierignore`에 없어 prettier 검사 대상이므로 기존 `src-tauri/tests/fixtures/rust-native/persistence-v1.json`과 같은 형식(4칸, 150자 안에서 한 줄 객체)으로 맞췄고, 150자를 넘는 줄은 나눌 수 없는 `viewState` 문자열 한 줄뿐입니다(`rg "^.{151,}"`로 확인). 메인 게이트의 `format:check`에서 확인이 필요합니다. UI crate·`taide-model`은 바꾸지 않아 remote-web wasm 확인과 snippet 검사는 해당 없음. 사용자에게 보이는 문구를 추가하지 않아 `string_audit`도 해당 없음.

## 6. 사용자 실기로 남는 왕복 절차(31-B7 절차 2)

GUI 실행과 사용자 홈 경로가 필요해 에이전트가 하지 않습니다. 실제 사용자 데이터 왕복은 배치 32(32-1 절차 3)입니다. 아래는 합성 데이터 왕복입니다.

주의: 4절 수정이 들어간 native 빌드로, 비어 있는 새 격리 경로에서 시작합니다. 수정 전 native 빌드가 쓴 `layout.json`을 재사용하면 `"firstPosition": null`이 남은 탭에서 Tauri 편집 영역이 오류 경계로 갈 수 있습니다(4절 "이미 쓴 데이터"). 그런 데이터를 써야 하면 먼저 고친 native로 해당 탭을 한 번 열었다가 종료해 뷰 상태를 다시 쓰게 합니다.

1. native를 격리 경로로 실행: `taide-native-app --data-dir /tmp/taide-b7-roundtrip/data`(또는 `./start.sh`). 프로젝트 하나를 열고, 파일 하나에서 줄 몇 개를 접고 커서를 옮기고 아래로 스크롤, 다른 파일에 저장하지 않은 초안을 남김, 설정에서 테마와 언어를 바꿈, 창 크기를 바꾼 뒤 종료.
2. `~/Library/Application Support/net.gumyo.taide.dev`가 있으면 다른 곳에 백업하고, `/tmp/taide-b7-roundtrip/data` 내용을 그 위치로 복사.
3. Tauri dev overlay(`src-tauri/tauri.dev.conf.json`, identifier `net.gumyo.taide.dev`)로 Tauri 앱 실행. 확인: 시작 오류 없음, 프로젝트·탭·테마·언어 복원, 초안 복원 제안, 접은 파일 탭을 열 때 오류 없이 커서·scroll·접기 복원(4절 수정 확인. 수정 전 native가 쓴 데이터면 개발자 도구 콘솔에 `Cannot read properties of null (reading 'lineNumber')`가 났을 것), `native-window-state.json`이 남아 있어도 영향 없음.
4. Tauri에서 탭 하나를 더 열고 종료한 뒤, 같은 디렉터리를 `--data-dir`로 native 실행해 Tauri가 쓴 값이 복원되는지 확인.
5. 2번의 백업을 되돌림. 결과(데이터 손실 여부)를 이 문서 끝이나 수동 체크시트에 적음.

## 7. 결정이 필요한 것

공용 crate 정책(Tauri v0.3.0과 같음): 모르는 필드만 더해 파싱되고 값이 범위 안인 미래 version 파일은 읽을 때 다시 쓰지 않습니다(3.1절 세 번째 검사, 3.2절 실제 App 검사). 그 밖의 미래 파일은 읽을 때 이미 다음 경로로 갑니다(3.1절 네·다섯 번째 검사가 고정).

- settings가 지금 구조체로 파싱되지 않음(기존 필드 타입 변경 등): `settings.json.bak`으로 옮기고 version 1 기본값을 경고 없이 다시 씀(`crates/taide-settings/src/service.rs` 155-160).
- settings가 파싱되지만 sanitize가 값을 바꿈(범위 밖 값 등): version은 유지한 채 모르는 필드를 뺀 값으로 경고 없이 다시 씀(같은 파일 147-152).
- session·project가 파싱되지 않음: `.bak`으로 옮기고 경고와 함께 기본 session 또는 session 참조로 만든 project로 시작(`crates/taide-project/src/service.rs` 869-893, 899-914).
- layout이 파싱되지 않음: 경고 없이 메모리 기본 layout으로 대신하고 파일은 그대로 둠(`crates/taide-layout/src/service.rs` 1305-1318). 다음 저장에서 아래와 같이 덮어씀.

사용자가 그 뒤 값을 바꾸면 다음과 같이 저장됩니다.

- layout: 메모리의 기본 layout으로 그 프로젝트의 미래 version `layout.json`을 version 2로 덮어씀(`crates/taide-layout/src/service.rs` 1305-1318 fallback 뒤 `save_layout` 1262-1265).
- settings·session: version은 그대로 두지만 모르는 필드는 다음 저장에서 빠짐(`Settings`·`SessionState`에 남는 필드를 담는 자리가 없음).

전환 계약 3.1절 "미래 버전을 조용히 downgrade하지 않음"을 엄격히 적용하면 공용 crate를 바꿔야 하고 Tauri 앱 동작도 함께 바뀝니다. 추천은 지금 정책 유지입니다. 두 앱이 같은 schema 상수를 쓰므로 native → v0.3.0 rollback 경로에는 미래 version 파일이 생기지 않고, schema를 올리는 일은 3.1절 첫 검사가 실패로 알립니다. 위 읽기 경로(백업·기본값·재기록)도 같은 결정에 포함되고, 정책을 바꾸면 3.1절 네·다섯 번째 검사가 실패해 함께 고치게 됩니다.

## 8. 리뷰 반영 수정(2026-12-03)

차단 항목은 없었습니다. 과대 판정 3건과 비차단 항목을 실제 코드로 다시 확인해 아래처럼 처리했습니다.

| 지적 | 확인 | 처리 |
| --- | --- | --- |
| 과대 1: "미래 version 파일 4종을 다시 쓰지 않는다"(1절 4행, 7절 첫 문장, 20 문서 갱신 문단)는 파싱되고 범위 안인 additive fixture에서만 성립 | 맞음. `load_settings`(`crates/taide-settings/src/service.rs` 144-162), `load_session`·`load_project`(`crates/taide-project/src/service.rs` 869-914), `load_layout`(`crates/taide-layout/src/service.rs` 1305-1318)을 다시 읽음 | 세 곳 문구를 additive 범위로 좁히고 7절에 나머지 읽기 경로 4가지를 적음. 공용 crate 검사 2개(`타입이_바뀐_...`, `파싱되지_않거나_정리되는_...`)로 그 경로를 고정. v0.3.0과 같은 정책이라 코드는 바꾸지 않음(lane 규칙: 원본과 같은 정책). 기존 미래 schema 검사 2개 이름에 `필드만_더한`을 넣어 이름도 검사 범위와 맞춤 |
| 과대 2: 1절 3행 "공용 로더가 native 전용 필드를 오류 없이 무시함을 검사로 확인"은 `viewState` 안 키에 해당하지 않음 | 맞음. Rust 로더는 `viewState`를 불투명 문자열로 넘겨 검사는 바이트 보존만 보임 | 1절 3행을 "`native-window-state.json`은 검사, `viewState` 안 키는 바이트 보존까지 검사, Tauri TS·Monaco가 무시한다는 것은 2.2절 소스 읽기 근거"로 고침 |
| 과대 3: 완료 기준(왕복 뒤 데이터 손실 없음 기록) 미충족, partial 적절 | 동의 | 상태 partial 유지 |
| 비차단: `firstPosition: null`의 영향을 scroll 미복원 정도로 적음 | 맞음. `use-editor-view-state.ts` 157-167의 `useEffect`가 던지고, `project-shell.tsx` 156 편집 영역 오류 경계까지 감 | 4절 영향 문구를 고치고 "이미 쓴 데이터" 항목과 6절 주의 추가 |
| 비차단: 기준 위치가 있을 때 `"scrollTopWithoutViewZones": null`이 남음 | 맞음(`editor-view-state.rs` 349-351) | 같은 attribute 추가. 검사 `캡처_scroll은_기준_위치_유무에_따라_monaco가_읽는_scroll_키만_쓴다`가 두 경우 모두 반대쪽 키가 없음을 확인. 실제 App 뷰 상태 검사 15개 다시 통과 |
| 비차단: Monaco 호환(접기 contribution 키 무시, `firstPosition` 이전 형식 경로)은 소스 읽기만 | 그대로 | 리뷰도 단순한 코드 경로라 받아들임. 원본 라이브러리 실행 확인은 6절 실기의 3번(Tauri가 native 데이터를 열 때 콘솔 오류 없음)이 맡음 |
| 비차단: 실제 App 미래 schema 검사의 2초 wall-clock 대기 | 그대로 | 2초 뒤에 생기는 dirty 경로는 종료 `on_exit`의 layout flush가 같은 경로를 덮으므로 바꾸지 않음 |
| 비차단: 앱 검사가 `include_str!`로 crates 쪽 fixture에 결합 | 그대로 | 같은 저장소라 동작 문제 없음. fixture를 옮기면 `crates/taide-runtime/tests/native_data_compat.rs` 16과 `native/taide-native-app/src/editor-view-state-tests.rs` 28-29를 함께 고침 |
| 비차단: 게이트 미확인(clippy, `format:check`, 필터 없는 전체 검사) | 그대로 | 5절 "실행하지 않은 것"대로 메인 병합 게이트에서 실행. fixture의 150자 초과 줄은 여전히 `viewState` 문자열 1줄(`rg "^.{151,}" --count` → 1) |

이번 수정에서 바꾼 파일: `crates/taide-runtime/tests/native_data_compat.rs`(검사 2개 추가, 1개 이름 변경), `native/taide-native-app/src/editor-view-state.rs`(attribute 1줄), `native/taide-native-app/src/editor-view-state-tests.rs`(scroll 검사 이름·기대값), `native/taide-native-app/src/application-data-path-tests.rs`(검사 이름), 이 문서, `docs/handoff/native-completion/20-gates-31-33.md` 31-B7 갱신 문단.
