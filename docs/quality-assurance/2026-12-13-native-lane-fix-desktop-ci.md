# fix-desktop lane 2/2 (ci): 게이트 재시도, 약해진 검사, CI·release

- 날짜: 2026-12-13
- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop` (브랜치 `lane/fix-desktop`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop`
- finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-ci.md` (17건)
- 앞 묶음(perf)의 미커밋 변경은 그대로 두고 이어서 작업했습니다.

## 1. finding 판정

| id | 판정 | 고친 파일 | 검사·확인 |
| --- | --- | --- | --- |
| ci-release-1 | fixed | `docs/utils/2026-11-03-native-merge-gate.sh` | `bash -n` 종료 0. 앱 단계는 `--test-threads=4` 한 번의 결과로 판정 |
| test-quality-8 | fixed | 위와 같음(같은 결함) | 위와 같음 |
| ci-release-2 | fixed | `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md` 4절 정정·9절 추가, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 갱신 | 31-B2를 partial로 되돌림 |
| ci-release-3 | fixed (uncertain → 검사로 결함 확정) | `native/taide-native-app/src/domains/explorer_search.rs`, `native/taide-native-app/src/domains/shell.rs` | `실제_app은_앱_밖에서_닫힌_프로젝트의_탐색기_실패를_비우고_늦게_온_tree_응답을_버린다` 수정 전 실패 → 수정 후 통과, 변이 검사 |
| ci-release-4 | fixed | `native/taide-native-app/src/application-commands-tests.rs` | `실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고_문서는_유지하며_데이터를_다시_읽는다` 통과, `close_all` 제거 변이에서 실패 |
| test-quality-7 | fixed | `application-commands-tests.rs`, `application-file-loading-tests.rs` | 위 검사와 `실제_외부_삭제로_관찰이_실패하면_편집기_자리_인라인_오류와_lsp_제외를_유지하고_다음_관찰_성공에_회복한다` |
| moved-code-4 | fixed | `application-commands-tests.rs` | ci-release-4와 같음 |
| moved-code-5 | fixed | `application-file-loading-tests.rs` | 재현 검사 실패 → 수정 후 통과 |
| ci-release-6 | fixed | `.github/workflows/release.yml` | 실행하지 않음(workflow_dispatch 필요, 메인) |
| ci-release-7 | fixed | `.github/workflows/release.yml` | 실행하지 않음 |
| ci-release-8 | fixed | `.github/workflows/release.yml` | 실행하지 않음 |
| ci-release-9 | fixed | `docs/utils/2026-11-03-native-merge-gate.sh` | 같은 명령을 직접 실행: retained `--workspace` 6+1 검사·doctest 3 통과 |
| ci-release-11 | fixed | `native/taide-native-app/src/editor-completion-emmet-consumer-tests.rs`, first-run QA 9절 | `native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다` 통과(기본값 확인 단언) |
| ci-release-12 | fixed | `src/shared/lib/perf-mark.test.ts`, `src/entities/app/perf.ipc.test.ts`, `src/shared/lib/command-catalog.test.ts` | `perf-mark.test.ts` 19 통과. `command-catalog.test.ts`·`perf.ipc.test.ts`는 worktree에 node_modules가 없어 실행하지 못함(메인) |
| ci-release-13 | fixed | `scripts/package-native.ts`, `docs/acknowledge/2026-12-03-native-release-bundle.md` | 번들 재생성·`plutil -p` 확인은 실행하지 않음 |
| ci-release-14 | fixed | `docs/deployment.md`, `docs/acknowledge/2026-12-03-native-release-bundle.md` | 문서 대조(ci.yml·release.yml 현재 내용) |
| test-quality-17 | fixed | `.github/workflows/release.yml` | 실행하지 않음 |

## 2. 원본 근거와 구현

### 2.1 게이트 재시도 제거와 retained 단계(ci-release-1, test-quality-8, ci-release-9)

- 메인 채택 결정 1: 프로젝트 규칙은 흔들리는 검사를 재시도로 덮지 않습니다(04 문서 1.3절).
- `report app $?`로 4 thread 실행 한 번의 결과만 판정합니다. `app-retry.log`는 더 생기지 않습니다.
- 메인 채택 결정 3: `terminal` 단계 뒤에 `cargo test --manifest-path native/taide-native-retained/Cargo.toml --workspace` 단계(`retained.log`, `report retained`)를 더했습니다. `--workspace`는 `derive` member까지 돌립니다. remote-web clippy·fmt(ci-release-10)는 rw-fix-closing lane 몫이라 하지 않았습니다.
- `ci.yml`의 native job은 게이트 script를 그대로 실행하고 따로 재시도하지 않으므로 고치지 않았습니다.

### 2.2 window reload 팝업 단언(ci-release-4, test-quality-7, moved-code-4)

- 원본: `src/shared/lib/command-catalog.ts` 20행 `window.reload`는 `window.location.reload()`로 webview를 다시 읽어 열린 메뉴·팝업이 모두 사라집니다. native는 `domains/commands.rs` `reload_window`의 `egui::Popup::close_all(context)`가 이를 맡습니다.
- 원인: 지운 단언은 `Popup::open_id`로 메모리에만 넣은 팝업을 봤습니다. 그리는 위젯이 없는 팝업은 egui `Memory::end_pass`가 두 번째 pass 끝에 지우므로, 그 프레임의 pass 수에 따라 사전 단언이 달라졌습니다. 사후 단언도 `close_all`이 없어도 통과하는 공허한 단언이었습니다. 상세와 CI 쪽 가설(동작 줄이기 설정의 toast 크기 측정 `request_discard`)은 `docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md` 1절입니다.
- 수정: 같은 검사 앞부분에 편집기 본문 focus → Shift+F10으로 실제 context menu를 열고(`step_until` 대기 조건이 곧 "팝업 열림"), `inject_panic(StatusBar)`으로 2 pass 프레임을 만들어 `num_completed_passes == 2`와 팝업 열림을 단언한 뒤 4프레임 더 열린 채인지 확인합니다. 그 다음 keymap 경로(`palette_commands`에 `window.reload`)로 reload를 보내고 그 프레임 직후 `!Popup::is_any_open`을 단언합니다. 팔레트 경로 reload의 기존 단언(팔레트 닫힘, alert 없음, toast 비움, 문서 보존, 파일 목록 재조회, 열린 경로 대화상자 닫힘)은 그대로입니다.
- 팔레트로 reload를 보내는 경로에 팝업 단언을 두지 않은 이유: 팔레트가 열리면 shell이 비활성이 되고 context menu는 `!enabled`로 스스로 닫히므로(`taide-native-ui/src/editor-context-menu-widget.rs` 478~499행) 그 경로의 사후 단언은 `close_all`을 검증하지 못합니다.
- 검사 맨 끝(열린 경로 대화상자 확인 뒤)에 같은 단계를 두면 context menu가 열리지 않았습니다(`step_until` 시간 초과). 그래서 문서 편집 직후, 팔레트 단계 앞에 두었습니다.

### 2.3 외부 삭제 첫 페인트 단언(moved-code-5, test-quality-7)

- 원인: fixture의 LSP mock `--native-inlay-hints` 모드는 1행 4번째 글자에 hint를 넣어(`examples/native-lsp-mock.rs` 1729~1733행) `  body`를 `bo`·`dy`로 나눕니다. hint 응답이 첫 페인트보다 먼저 오면 `text_contains(paint, "body")`가 false입니다. 상세는 bug 문서 2절입니다.
- 수정: 지운 단언 `assert!(text_contains(&paint(..), STALE_LINE))`을 되살리고, 이 검사의 mock 모드를 `HINTLESS_LSP_MODE = "--native-inlay-hints-empty"`로 바꿨습니다. 이 모드도 inlay hint capability를 광고하고 저장을 추적하므로(`should_track_saves`) LSP 동기화·제외 단언은 그대로 의미가 있습니다. `--native-inlay-hints` 모드가 추가로 켜는 locations·completion은 이 검사가 쓰지 않습니다. 회복 뒤 `RESTORED_LINE`(`  restored`, 같은 위치에서 나뉨) 단언의 같은 경쟁도 함께 사라집니다.

### 2.4 닫힌 프로젝트의 탐색기 캐시(ci-release-3)

- 원본: `src/app/providers/ipc-sync-provider.tsx` 313~334행 `projectClosed`는 `PROJECT_SCOPED_KEYS`(tree·git 포함)를 `removeQueries`로 지웁니다. 지운 뒤 도착한 fetch 결과는 캐시에서 빠진 query 객체로 가서 화면에 쓰이지 않습니다.
- 결함(검사로 확정): (가) 앱 밖 닫기 이벤트와 닫기 응답의 `forget_closed_project`(`domains/shell.rs`)가 `tree_failures`·`git_decorations`를 지우지 않았습니다. (나) `accept_explorer_tree`와 실패 기록이 프로젝트가 열려 있는지 보지 않아, 닫힌 뒤 도착한 watcher 동기화·tree 페이지·펼치기·reveal 응답이 `trees`·`tree_failures`·`explorers`를 다시 채웠습니다.
- 수정: `forget_closed_project`가 `forget_explorer_search_project`를 불러 정리 범위를 하나로 합쳤습니다. `accept_explorer_tree`·새 `fail_explorer_tree`·`ExplorerPathRevealed` 성공 분기는 `services.state.projects`에 없는 프로젝트의 응답을 버립니다. `Reply::Tree`의 다음 페이지는 원래 `trees`에 항목이 있을 때만 더하므로 그대로입니다. `TreeSynced{Delete}`의 오류 toast는 그대로 보입니다.
- 범위 밖 최소 변경: `domains/shell.rs`(정리 범위 통합 3줄), `application-ipc-sync-tests.rs`(새 검사), `application-failure-log-tests.rs`(기존 검사 `실제_app_탐색기_다음_페이지_실패는…`이 열리지 않은 임의 프로젝트로 실패를 넣던 것을 `insert_project`로 연 프로젝트로 바꿈. 기대값은 그대로).
- 진입 경로: 닫기는 실제 runtime `project_close` → `AppEvent::ProjectClosed` → 앱 frame 처리로 지나고, 늦은 응답은 `HostBridge::poll`이 넘기는 `apply_explorer_search_reply`로 서버가 만드는 형태(닫기 전 실제 tree 페이지 복제, `AppError::Internal`)를 넣었습니다. bridge 채널에 응답을 주입하는 seam이 없어 채널 자체는 지나지 않습니다.
- ipc_sync 검사의 CI 흔들림 원인이 (나)였는지는 CI에서 확인하지 못했습니다.

### 2.5 emmet 대입(ci-release-11)

- `Fixture::with_language`는 검사마다 새 `AppState`를 만들고 기본값이 `emmet_enabled: true`라 대입은 효과가 없었습니다. 대입을 `assert!(fixture.services.state.settings.read().emmet_enabled)`로 바꿔 전제를 단언합니다(통과). 이 검사의 CI 실패 기록은 없었고 first-run QA 9절에 적었습니다.

### 2.6 perf gate 누수(ci-release-12)

- `perf-mark.test.ts`에 `afterEach(() => applyNativePerfGate(false))`, `perf.ipc.test.ts`의 `afterEach`에 같은 정리를 더하고, 소비 쪽 `command-catalog.test.ts`의 보정 한 줄을 지웠습니다. 이제 그 검사는 다시 "기본 상태에서는 비활성"을 봅니다(`IS_DEV_BUILD`는 bun test에서 false).

### 2.7 release.yml(ci-release-6·7·8, test-quality-17, 메인 채택 결정 4)

- native job 첫 step: 태그 ref면 `MACOS_CERTIFICATE_P12`·`MACOS_CERTIFICATE_PASSWORD`·`APPLE_ID`·`APPLE_APP_SPECIFIC_PASSWORD`·`APPLE_TEAM_ID`가 모두 있는지 `secrets.X != ''` 식으로만 보고(값은 env에 들어가지 않음) 하나라도 없으면 실패합니다.
- `Configure Apple code signing`·`Import Developer ID certificate` step을 없앴습니다. secret을 `GITHUB_ENV`에 쓰지 않습니다. 패키징 step은 secret 없이 돌고 `package-native.ts`는 ad-hoc 서명·검증까지 합니다.
- `Sign native app with Developer ID` step만 인증서 secret 3개를 `env`로 받아, `uuidgen` 암호의 임시 키체인을 만들고 .p12를 import한 직후 지우며, 아이덴티티(override 또는 키체인에서 추출)로 기존과 같은 `codesign` 세 줄을 실행합니다.
- `Remove signing keychain` step(`if: always()`)이 키체인과 .p12를 지웁니다.
- `Zip and notarize native app` step만 공증 secret 3개를 `env`로 받습니다. 체크섬은 `(cd dist-native && shasum -a 256 TAIDE-native.zip > SHA256SUMS-native.txt)`라 dmg의 `SHA256SUMS.txt`를 덮지 않고 경로 접두가 없습니다.
- Tauri `build` job의 같은 `GITHUB_ENV` 패턴은 TS 시절 기존 코드라 고치지 않았습니다(7절).

### 2.8 LSMinimumSystemVersion(ci-release-13, 메인 채택 결정 5)

- `docs/acknowledge/2026-12-03-native-release-bundle.md` "남은 것"의 11.0을 정본으로 보고 `MINIMUM_SYSTEM_VERSION = '11.0'`으로 고쳤습니다. `otool -l`의 minos와 비교하는 검증 단계는 더하지 않았습니다(제안일 뿐이고 결정은 값 맞추기).

### 2.9 deployment.md(ci-release-14, 메인 채택 결정 6)

- 머리말 산출물, 1절 브랜치, 3절 job 타임아웃, 4.1절(트리거에 `to_rust_native`·`workflow_dispatch`, `native` job 행과 게이트 단계·env·캐시), 4.2절(`native` job 행, release의 needs와 받는 파일 4개, 체크섬 검증 명령), 5절(두 job이 같은 secrets, 태그에서 5건 필수)을 지금 workflow에 맞췄습니다.
- ack 결정 6(native release job은 사용자 실기 뒤)과 실제 순서가 다른 점을 ack 문서 갱신 항목과 deployment.md 4.2절에 적고 사용자 결정으로 남겼습니다.

## 3. 실패 검사 → 통과 기록

### 3.1 기준 수(고치기 전)

`cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- --test-threads=2 explorer ipc_sync domains::commands::tests file_loading emmet failure_log`

```
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 1326 filtered out; finished in 19.72s
```

### 3.2 재현(고치기 전, 세 검사)

window reload는 `open_id`를 `inject_panic` 프레임 앞에 두고 원래 단언을 되살린 재현, 파일 로딩은 inlay hint가 표시될 때까지 기다린 뒤 원래 단언을 되살린 재현, 탐색기는 새 검사입니다.

```
running 3 tests
application::domains::shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_탐색기_실패를_비우고_늦게_온_tree_응답을_버린다 --- FAILED
application::domains::commands::tests::실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고_문서는_유지하며_데이터를_다시_읽는다 --- FAILED
application::file_loading_tests::실제_외부_삭제로_관찰이_실패하면_편집기_자리_인라인_오류와_lsp_제외를_유지하고_다음_관찰_성공에_회복한다 --- FAILED
… panicked at src/domains/../application-ipc-sync-tests.rs:308:5:
assertion failed: !application.explorer_search_state.tree_failures.contains(&project)
… panicked at src/domains/../application-commands-tests.rs:710:5:
assertion failed: egui::Popup::is_id_open(&context, egui::Id::new(RELOAD_TOAST))
… panicked at src/application-file-loading-tests.rs:488:5:
assertion failed: text_contains(&paint(application, context, Vec::new()), STALE_LINE)
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1419 filtered out; finished in 0.75s
```

window reload 재현에서 바로 앞 단언 `num_completed_passes == 2`는 통과했습니다(2 pass 프레임에서 팝업이 버려짐).

### 3.3 수정 뒤

- 다섯 검사(위 셋, emmet, failure-log 탐색기): emmet·failure-log·탐색기·파일 로딩 4 통과, window reload는 팝업 단계를 검사 끝에 둔 첫 시도에서 `phase=editor context menu`로 실패 → 2.2절대로 위치를 옮긴 뒤 `test result: ok. 1 passed; 0 failed; … 1421 filtered out; finished in 1.34s`.
- 변이 1(`domains/commands.rs`의 `egui::Popup::close_all(context);` 임시 제거): `application-commands-tests.rs:716:5 assertion failed: !egui::Popup::is_any_open(&context)`로 실패. 줄을 되돌렸고 `git diff -- native/taide-native-app/src/domains/commands.rs`가 비어 있습니다.
- 변이 2(`is_explorer_project_open`이 항상 true): `application-ipc-sync-tests.rs:355:5 assertion failed: !explorer.trees.contains_key(&project)`로 실패. 되돌렸습니다.
- 기준 필터 재실행: `test result: ok. 96 passed; 0 failed; 0 ignored; 0 measured; 1326 filtered out; finished in 19.33s`(95 + 새 검사 1).
- 닫기 관련 필터 `project_rail exit_tests remote_projects`: `14 passed; 0 failed; … 1408 filtered out`(이 필터의 검사는 바꾸지 않았습니다).
- `cargo test --quiet --manifest-path …/native/taide-native-retained/Cargo.toml --workspace --locked --offline --target-dir … --no-fail-fast`: 6·1·doctest 3 통과, 실패 0.
- `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets …`: 종료 0(경고는 vendored 의존 crate 것뿐).
- `cargo clippy --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --no-deps … -- -D warnings`: 종료 0.
- `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check`: 첫 실행에서 `application-file-loading-tests.rs` 한 줄 차이 → 고친 뒤 종료 0.
- `bash -n docs/utils/2026-11-03-native-merge-gate.sh`: 종료 0.
- `bun test …/src/shared/lib/perf-mark.test.ts …/src/shared/lib/command-catalog.test.ts`: perf-mark 19 통과, command-catalog는 `Cannot find package 'sonner'`로 불러오지 못함(종료 1). `bun test …/src/entities/app/perf.ipc.test.ts`: `Cannot find module '@tauri-apps/api/window'`로 불러오지 못함. 두 파일과 파일 순서 누수 재현(perf-mark 다음 command-catalog를 한 프로세스에서)은 메인 저장소에서 실행해야 합니다.
- UI crate·taide-model은 바꾸지 않아 UI 전체 검사와 remote-web Wasm check는 실행하지 않았습니다. 앱 필터 없는 전체 검사와 게이트 전체는 메인이 병합 때 실행합니다.

## 4. 원본과 다르게 둔 점

- 닫힌 프로젝트로 늦게 온 tree 응답: TS는 `setQueryData` 경로에서 지운 query를 다시 만들 수 있고(관찰자 없는 항목은 gcTime 뒤 수거) native는 수거가 없어 버립니다. 화면에 보이는 차이는 없습니다.
- release native job: 태그에서 서명·공증 secret이 없으면 실패합니다. Tauri `build` job은 여전히 서명 없이 진행합니다(기존 TS 시절 동작, 배치 33에서 사라질 job).

## 5. 사용자·메인 실기 항목

| 항목 | 조작 | 기대 결과 | 근거 |
| --- | --- | --- | --- |
| CI native job green | 병합 뒤 `to_rust_native` push 또는 workflow_dispatch로 `ci.yml` 실행 | `Native merge gate`가 재시도 없이 통과하고 단계 목록에 `retained 0` | 2.1절, first-run QA 9절 |
| CI 동작 줄이기 가설 | native job에 `defaults read com.apple.universalaccess reduceMotion` 출력을 임시로 넣어 1회 실행 | 1이면 bug 문서 1절 가설 확인 | bug 문서 1절 |
| release native job | workflow_dispatch로 `release.yml` 실행 | `code signing: enabled`, 공증 성공, `Remove signing keychain` 실행, artifact `taide-native`에 `TAIDE-native.zip`·`SHA256SUMS-native.txt`, 로그에 secret 값 없음 | 2.7절 |
| 태그 release 체크섬 | draft release의 자산 4개를 받은 디렉터리에서 `shasum -a 256 -c SHA256SUMS.txt`, `shasum -a 256 -c SHA256SUMS-native.txt` | 둘 다 OK | 2.7절 |
| 번들 최소 버전 | `bun scripts/package-native.ts` 뒤 `plutil -p …/TAIDE.app/Contents/Info.plist` | `LSMinimumSystemVersion` `11.0` | 2.8절 |
| TS 검사 | 메인 저장소에서 `bun test src/shared/lib/perf-mark.test.ts src/shared/lib/command-catalog.test.ts src/entities/app/perf.ipc.test.ts`와 `bun run test` | 모두 통과 | 2.6절 |

## 6. 이 lane 파일 목록 밖의 변경과 사유

- `native/taide-native-app/src/domains/shell.rs`: ci-release-3의 정리 범위 통합(finding이 가리킨 함수).
- `native/taide-native-app/src/application-ipc-sync-tests.rs`: ci-release-3 검사(같은 fixture를 쓰는 기존 닫힘 검사 옆).
- `native/taide-native-app/src/application-failure-log-tests.rs`: 2.4절의 검사 준비 변경.
- `src/entities/app/perf.ipc.test.ts`: ci-release-12가 원인 파일로 지목.
- 문서: `docs/acknowledge/2026-12-03-native-release-bundle.md`, `docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md`(새 파일), `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md`, 기능표 shell-37·shell-93 행.

## 7. 테스트 부채

- 실제 App 검사가 `motion_preference::Preference::current()`로 OS "동작 줄이기" 설정을 그대로 읽습니다. 설정이 켜진 기기에서는 toast·팔레트·모달의 pass 수와 애니메이션이 달라집니다. 주입 포트로 바꾸는 일은 이 묶음 범위 밖입니다. 다시 볼 때: CI에서 이 설정 의존 실패가 또 나올 때.
- `ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다`의 CI 흔들림 원인이 늦은 tree 응답이었는지 확인하지 못했습니다. 재시도가 없어졌으므로 다시 흔들리면 게이트가 실패로 드러냅니다.
- Tauri `build` job도 서명 secret을 `GITHUB_ENV`에 씁니다(기존 코드). 배치 33에서 Tauri job을 없앨 때 함께 사라집니다.
- release native job의 `security import`는 `set-key-partition-list` 없이 `-T /usr/bin/codesign`만 씁니다. 이전 구조의 import·`codesign --keychain` 명령을 그대로 두었고, 이번 구조로는 실행하지 않았습니다(5절 실기 항목).
- `package-native.ts`는 실행 파일 minos와 `LSMinimumSystemVersion`의 일치를 검사하지 않습니다.
