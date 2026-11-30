# followups lane 묶음 2/2: emmet-eframe

> 작성일: 2026-11-30 · 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups`(브랜치 `lane/followups`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups`
> 근거: 메인 게이트 2026-11-30(inspection 단계 `emmet_tests` 17 통과·1 실패), 메인 채택 결정 (4) shell-3 vendored eframe 셀 공유 검사는 10 문서 추천안 (가)로 실행, 영역 문서 `10-remaining-shell.md` 3.1·4.2, `11-remaining-editor-preview.md` 4절 3번, `30-pending-permissions.md` P18.
> 시작 상태: 앞 묶음(color-command)의 미커밋 변경이 있어 그대로 두고 이어서 작업했습니다. 경로 약어: APP = `native/taide-native-app`, EFRAME = `experiments/native-shell-spike/vendor/eframe`, MON = 메인 저장소 `node_modules/monaco-editor/esm/vs`.

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| regression:emmet-css | 해결 | 원인은 검사 쪽 경쟁입니다. CSS·SCSS 파일은 내장 CSS 완성 작업자(e7cbfdd1)의 결과가 오기 전까지 완성 위젯이 대기 상태(원본 Monaco와 같음)인데, App 검사가 그 결과를 기다리지 않고 Tab을 눌렀습니다. 같은 커밋이 소비자 검사에는 `settle_builtin`을 넣었으나 App 검사에는 넣지 않았습니다. App 검사에 같은 대기를 넣었고 기대값은 그대로입니다 |
| regression:agent-probe | 해결 | 낡은 단언입니다. `81e96198`(refactor, 동작 변화 없음)이 probe 호출 두 줄을 `src-tauri/src/domain/agent/commands.rs`에서 `crates/taide-runtime/src/agent_host.rs`로 옮겼는데 소스 문자열 단언이 옛 파일을 읽었습니다. 단언이 옮겨 간 파일을 읽게 고치고, Tauri가 그 함수를 재수출해 쓰는 연결을 함께 단언했습니다 |
| shell-3 창 위치·크기 복원 | complete | 메인 채택 결정 (4)대로 EFRAME `Cargo.toml`의 dev-dependency `directories`와 그것만 쓰는 `file_storage.rs` 검사 모듈을 지우고, `run.rs`에 셀 공유 단위 검사를 추가해 실행했습니다(1 통과). 앱 lock은 바뀌지 않았습니다. 남은 것은 실기(배치 31)뿐입니다 |

## 2. 원본 동작 근거

### 2.1 regression:emmet-css

- Monaco는 같은 점수의 완성 공급자 묶음을 모두 기다린 뒤 한 모델로 합칩니다: MON `editor/contrib/suggest/browser/suggest.js` 182-212(`for (const providerGroup of registry.orderedGroups(model))` 안에서 `await Promise.all(providerGroup.map(...))`, 결과가 있으면 다음 묶음은 보지 않음), 218(`new CompletionItemModel(result.sort(...))`).
- 두 공급자는 같은 묶음입니다. CSS 내장 공급자는 문자열 language selector로 등록하고(MON `languages/features/css/cssMode.js` 19-21 `languages.registerCompletionItemProvider(languageId, new CompletionAdapter(worker, ["/", "-", ":"]))`), Emmet도 같은 형태입니다(`node_modules/emmet-monaco-es/dist/emmet-monaco.esm.js` 6129 `monaco.languages.registerCompletionItemProvider(language, {...})`, TS 등록 `src/shared/lib/emmet-integration.ts` 1·29 `emmetCSS(monaco, CSS_LANGUAGE_IDS, EMMET_OPTIONS)`). 같은 selector 점수라 `orderedGroups`가 한 묶음으로 묶고, 두 결과가 모두 온 뒤에야 위젯에 후보가 보입니다.
- 그 뒤 각 항목은 자기 범위와 filterText로 걸러집니다. `.box {` 다음 줄 `m10-20`에서 CSS 속성 후보(`margin` 등, 범위 = 식별자 `m10-20`)는 퍼지 점수가 없어 빠지고 Emmet 후보(filterText = 축약식 전체)만 남습니다. native `Model::filter`(`native/taide-native-editor/src/completion-model.rs` 184-263)가 같은 규칙입니다.

### 2.2 regression:agent-probe

- 단언이 가리키는 소스: `crates/taide-runtime/tests/agent_probe.rs` `native는_같은_등록_감독자와_lazy_os_port를_모든_probe_호출에_주입한다`의 `native.contains("agent_probe::probe_process_names(...)")`·`native.contains("agent_probe::probe_process_tree(...)")`. `native`는 `src-tauri/src/domain/agent/commands.rs`입니다.
- 이력: `git log -- crates/taide-runtime/src/agent_host.rs src-tauri/src/domain/agent/commands.rs crates/taide-runtime/tests/agent_probe.rs`에서 `81e96198 refactor(crates): native 공유를 위한 Tauri 전용 로직의 crate 이전`이 `commands.rs`의 `resolve_process_infos`·`resolve_agent_names`·`detect_agents_for_pids`·`detect_agents_for_pids_blocking`(두 cfg)을 지우고 `pub use taide_runtime::agent_host::detect_agents_for_pids_blocking;`로 바꿨습니다(`git show 81e96198 -- src-tauri/src/domain/agent/commands.rs`). 같은 두 호출 줄은 지금 `crates/taide-runtime/src/agent_host.rs` 90·99행에 글자 그대로 있습니다. 함수 본문이 바뀌지 않은 이동이므로 회귀가 아니라 낡은 단언입니다.
- 나머지 단언(`commands.rs`의 `detect_agents_for_pids_blocking(&tasks, &agents, pids)` 2회, `let tasks = app.state::<TaskSupervisor>();` 3회, `|| resolve_claude_hook_emitter(&tasks)`, `hooks.rs`의 emitter 2회·state 5회·`apply_hook_payload`, `agent_hook_reconcile.rs`의 `resolve_project_emitter().await`, `claude --version` 호출)은 지금 소스와 맞습니다(rg로 확인).

### 2.3 shell-3

- 원본 동작과 앱 쪽 구현·검사는 `10-remaining-shell.md` 3.1 (b)·(c)와 기능표 96행 비고 그대로입니다. 이번 묶음은 남은 것이던 "창 생성 뒤 eframe 치명 오류가 `main`의 오류 결과로 돌아오는 경로"의 vendored eframe 쪽 자동 검사만 다룹니다.
- 앱 경로: `APP/src/main.rs` 70(`eframe::create_native`) → 86(`window_state::MonitorProbe::new(application, monitors)`) → 89(`window_state::exit_result(outcome, probe.take_result())`) → `APP/src/window-state.rs` 145-146(`MonitorProbe::take_result` → `EframeWinitApplication::take_result`) → EFRAME `src/lib.rs` 380-398(`create_native` → `native::run::create_wgpu`) → `src/native/run.rs` 477-487(`EframeWinitApplication::new(WinitAppWrapper::new(wgpu_eframe, true))`) → 550-566(`new`가 `app.return_result.clone()`을 보관, `take_result`가 `self.result.replace(Ok(()))`). 창 생성 뒤 오류는 `run.rs` 164-168에서 같은 셀에 기록됩니다.

## 3. 구현

### 3.1 regression:emmet-css

- `APP/src/application-emmet-tests.rs` `actual_emmet`: "Emmet candidate" 대기와 구문 토큰 단언 뒤, 화면 확인·Tab 앞에 `wait(.., "built-in completion settled", |application| !application.editor_completion.pending(&application.store, view))`를 넣었습니다(323-332행). `pending`은 `APP/src/editor-completion.rs` 365-379의 기존 판정이고 내장 JSON·CSS·HTML 작업자(`entry.json`)가 남아 있으면 참입니다. 소비자 검사의 대기 `settle_builtin`(`APP/src/editor-completion-emmet-consumer-tests.rs` 22-34, e7cbfdd1에서 추가, `entry.json.is_some()` 동안 frame 진행)과 같은 목적이며, App 검사는 비공개 `entries`에 닿지 않으므로 그 조건을 포함하는 공개 판정 `pending`을 씁니다. 기대 문자열(`.box {\n    margin: 10px 20px;`, `.box {\n    margin: 10px;`)과 undo·설정 끄기 단언은 그대로입니다.
- 진단(임시 `eprintln!`, 확인 뒤 삭제): Tab 직전 `pending`이 css·scss는 `true`, html·heex·jsx·tsx는 `false`였습니다. 대기를 넣은 뒤 15건 모두 통과했습니다. 즉 제품의 공급·필터·위젯 표시 조건(후보 병합 `APP/src/editor-completion-supply.rs` 329-346, 모델 생성 348-387, 위젯 대기 `UI/editor-completion.rs` 1298-1315)은 원본대로 동작하고, 실패는 CSS 작업자 결과(debug 빌드에서 수백 속성 후보와 문서를 만듦)가 오기 전 2 프레임 안에 Tab을 누른 검사 순서 때문이었습니다. html이 통과한 것은 HTML 작업자가 그 2 프레임 안에 끝났기 때문입니다(검사가 기다리지 않는 점은 같음, 이번 대기로 함께 막힘).
- 제품 코드는 바꾸지 않았습니다. 원본도 같은 묶음의 공급자가 모두 끝나기 전에는 후보를 보이지 않으므로(2.1), 내장 결과를 기다리지 않고 Emmet 후보만 먼저 보이게 바꾸는 것은 원본과 다른 동작입니다.

### 3.2 regression:agent-probe

- `crates/taide-runtime/tests/agent_probe.rs`: `let host = include_str!("../src/agent_host.rs");`를 읽고, probe 호출 두 단언을 `native`에서 `host`로 옮겼습니다. 옮긴 뒤에도 "Tauri의 모든 probe 호출이 등록 감독자와 lazy OS port를 쓴다"는 검사 의도가 이어지도록 `native.contains("pub use taide_runtime::agent_host::detect_agents_for_pids_blocking;")`와 `!host.contains("spawn_blocking")`(감독 없는 blocking 금지, `native`에 대한 기존 단언과 같은 뜻)을 더했습니다. 나머지 단언은 그대로입니다.

### 3.3 shell-3

- EFRAME `Cargo.toml`: `[target.'cfg(not(target_arch = "wasm32"))'.dev-dependencies.directories]`(`version = "6.0"`)를 지웠습니다(메인 채택 결정 (4), 10 문서 3.1 (d) 2-1 (가)). 허용된 vendored manifest 변경은 이것뿐이고 다른 Cargo 파일은 바꾸지 않았습니다.
- EFRAME `src/native/file_storage.rs`: 그 dev-dependency만 쓰던 `#[cfg(test)] mod tests`(`directories_storage_dir`, 상위 검사 `storage_path_matches_directories`)를 지웠습니다. 배포 코드는 그대로입니다.
- EFRAME `src/native/run.rs` 끝: `#[cfg(test)] mod tests`. 모든 메서드가 `None`·`Ok(EventResult::Wait)`인 가짜 `WinitApp`(`on_accesskit_event`는 `#[cfg(feature = "accesskit")]`)과 검사 1건 `외부_event_loop용_application은_만든_뒤_wrapper_셀에_기록된_오류를_한번만_꺼내고_ok를_남긴다`입니다. 본문은 10 문서 3.1 (d) 2-3 그대로입니다: `WinitAppWrapper::new(Fake, false)` → 셀 복제 → `EframeWinitApplication::new(wrapper)` → 그 뒤 셀에 `Err(crate::Error::AppCreation("synthetic".into()))` → 첫 `take_result`는 오류, 둘째는 `Ok`. 오류를 `new` 뒤에 넣으므로 셀이 값 복사로 바뀌면 첫 단언이 실패합니다.
- EFRAME `TAIDE-CHANGES.md`: "2026-11-30 dev-dependency 제거와 결과 셀 공유 검사" 절을 추가했습니다(10 문서 3.1 (d) 2-4).

## 4. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups`입니다.

| 명령 | 결과 |
| --- | --- |
| 수정 전 `cargo test --quiet --manifest-path APP/Cargo.toml --features inspection --lib -- emmet_tests --test-threads=2` | 14 통과·1 실패(`실제_emmet는_css와_scss파일의_축약식을_공급_수락하고_되돌린다`, 333행 `left: ".box {\n    m10-20  "`), 메인 게이트와 같은 재현 |
| 수정 뒤 같은 명령에 `sticky_definition_tests` 필터 추가 | 18 통과(emmet 15 + sticky definition 3), 0 실패 |
| `cargo test --quiet --manifest-path APP/Cargo.toml --features inspection --lib -- native_emmet native_json의 --test-threads=2` | 9 통과(소비자 Emmet 8 + JSON 트리거 1) |
| 수정 전 `cargo test --quiet --manifest-path ROOT/Cargo.toml -p taide-runtime --test agent_probe` | 9 통과·1 실패(`native는_같은_등록_감독자와_lazy_os_port를_모든_probe_호출에_주입한다`, 296행 `probe_process_names` 단언) |
| 수정 뒤 같은 명령 | 10 통과 |
| `cargo check --quiet --manifest-path ROOT/Cargo.toml -p taide-runtime --all-targets` | 통과 |
| `cargo test --quiet -p eframe --lib --manifest-path APP/Cargo.toml -- native::run::tests` | 1 통과(1 filtered out). dev-dependency 제거 뒤 비멤버 path 의존 검사가 거부되지 않음(10 문서 3.1 (d) 2-6의 중단 조건에 해당 없음) |
| `git -C <worktree> status --short` | `native/taide-native-app/Cargo.lock`·루트 `Cargo.lock`·`native/taide-remote-web/Cargo.lock` 변경 없음(10 문서 3.1 (d) 2-5) |
| `cargo test --quiet --manifest-path APP/Cargo.toml --features inspection --lib -- window_state stderr_log --test-threads=2` | 18 통과(`window_state::tests` 14, `stderr_log` 1, 실제 App `window_state_tests` 3). 앱 쪽 종료 결과 조합(10 문서 3.1 (e) 1) 포함 |
| `cargo check --quiet --manifest-path APP/Cargo.toml --all-targets` | 통과 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과 |
| 같은 명령 `--features canvas` | 통과 |
| `cargo fmt --manifest-path APP/Cargo.toml -- --check` | 통과 |
| `cargo fmt --manifest-path crates/taide-runtime/Cargo.toml -- --check` | 통과 |
| `cargo fmt --manifest-path EFRAME/Cargo.toml -- --check`, `cargo fmt --manifest-path APP/Cargo.toml -p eframe`·`--all` | 실행 불가. EFRAME은 `experiments/native-shell-spike` workspace 안에 있지만 그 workspace가 의존하지 않아 `cargo metadata`가 "current package believes it's in a workspace when it's not"으로 거부하고, 앱 workspace에서는 비멤버라 `-p eframe`이 거부됩니다. 셸 규칙상 `rustfmt` 직접 실행은 쓰지 않았습니다. 추가한 검사 모듈은 rustfmt 기본값(폭 100, 넘는 시그니처는 인자별 줄바꿈)으로 손으로 맞췄고 자동 확인은 하지 않았습니다. 갱신(2026-11-30): 앱 manifest의 `cargo fmt -- --check <파일>`로 자동 확인하는 방법을 찾아 6절에서 해소했습니다 |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인 병합 게이트 몫), UI crate 검사(UI 변경 없음), GUI 실행.

## 5. 남은 범위와 비고

- shell-3: 실기(배치 31, P23) 실제 모니터 읽기·위치 적용·AppKit `isZoomed` 판정, 창 생성 뒤 실제 eframe 오류의 종료 코드. vendored 셀 공유 검사는 `WinitAppWrapper`를 직접 만들어 검사하며 `create_wgpu`의 생성 경로(같은 `EframeWinitApplication::new(WinitAppWrapper::new(..))` 호출)는 코드 확인입니다. winit event loop가 필요해 headless로는 실행할 수 없습니다(`2026-11-30-native-lane-misc-decisions-table-a11y-aux-input.md` 3.4절).
- 추가 검사의 이름은 저장소 관례대로 한국어입니다. EFRAME `Cargo.toml`의 `[lints.clippy] disallowed_script_idents = "warn"`이 있어 vendored eframe에 clippy를 돌리면 이 이름에 경고가 납니다. clippy는 게이트에 없고 vendored crate에 돌리지 않습니다.
- regression:emmet-css로 editor-80(Emmet, complete)의 CSS·SCSS 실제 App 근거가 다시 통과합니다. 행 판정은 그대로라 기능표는 고치지 않았습니다.
- `crates/taide-git/Cargo.toml`의 쓰이지 않는 `trash` 의존은 메인 채택 결정 (5)대로 건드리지 않았습니다.
- 문서 갱신: 기능표 shell-3 행, `10-remaining-shell.md` 3.1 (g)·4.2 3번, `11-remaining-editor-preview.md` 4절 3번, `30-pending-permissions.md` P18.

## 6. 수정(followups lane 리뷰 반영, 2026-11-30)

차단 항목은 없었습니다.

### 6.1 과대 판정 확인

- shell-3 complete: 판정을 유지합니다. 리뷰 환경에서 재현하지 못한 eframe 단위 검사를 이번에 다시 실행했습니다(`cargo test -p eframe --lib --manifest-path APP/Cargo.toml -- native::run::tests` 1 통과, 아래 6.3). `create_wgpu`가 같은 `EframeWinitApplication::new(WinitAppWrapper::new(..))`를 부르는 것은 여전히 코드 확인이며(5절), winit event loop가 필요해 headless 검사로 바꿀 수 없습니다. 실기(배치 31, P23)는 남습니다.
- regression:emmet-css 해결: 판정을 유지합니다. 리뷰가 원인 분석(같은 묶음 공급자 대기, emmet-monaco-es는 완성 공급자만 등록)과 결정적 상태 대기임을 확인했습니다.

### 6.2 vendored eframe 검사 시그니처 rustfmt 폭(비차단 6, 수정)

- 리뷰가 맞습니다. `cargo fmt --manifest-path APP/Cargo.toml -- --check EFRAME/src/native/run.rs`(cargo fmt가 뒤의 파일 경로를 rustfmt에 넘기고 `--check`라 쓰지 않음)로 확인하니 rustfmt는 검사 함수 시그니처(한글 2열 계산으로 `()`까지 101열)를 `()` 뒤에서 끊어 다음 줄에 ` {`를 두고, 파일 끝 빈 줄을 지우려 했습니다. 같은 방법으로 `file_storage.rs`도 확인하니 지운 검사 모듈 앞의 빈 줄이 파일 끝에 남아 있었습니다.
- 수정: `run.rs` 시그니처를 rustfmt 출력대로 두 줄로 나누고(저장소의 폭을 넘는 다른 검사 이름과 같은 꼴, 예 `APP/src/editor-fonts.rs` 387-388), 이 lane이 더한 검사 모듈 뒤의 파일 끝 빈 줄과 `file_storage.rs`의 파일 끝 빈 줄을 지웠습니다. 두 줄 모두 이 lane이 더하거나 남긴 것이고 배포 코드는 바꾸지 않았습니다.
- 4절의 "fmt 실행 불가" 행은 이 방법으로 해소됐습니다. vendored eframe은 여전히 fmt 게이트 목록에 없으므로, 메인이 게이트에 넣으려면 같은 명령을 쓰면 됩니다.

### 6.3 검증(실제 실행)

| 명령(요지) | 결과 |
| --- | --- |
| `cargo fmt --manifest-path APP/Cargo.toml -- --check EFRAME/src/native/run.rs`(수정 전) | 차이: `run.rs` 시그니처·파일 끝 빈 줄(그리고 같은 판에서 쓰던 App 검사 2곳, color-command QA 7.7) |
| `cargo fmt --manifest-path APP/Cargo.toml -- --check EFRAME/src/native/file_storage.rs`(수정 전) | 차이: 파일 끝 빈 줄 |
| `cargo fmt --manifest-path APP/Cargo.toml -- --check EFRAME/src/native/file_storage.rs EFRAME/src/native/run.rs`(수정 뒤) | 통과(APP 전체 포함) |
| `cargo test --quiet -p eframe --lib --manifest-path APP/Cargo.toml -- native::run::tests` | 1 통과(1 filtered out) |
| `cargo check --quiet --manifest-path APP/Cargo.toml --all-targets` | 통과(기존 경고만) |
| `git status --short` | 앱·루트·remote-web `Cargo.lock` 변경 없음, vendored manifest 변경은 앞 판의 `Cargo.toml` dev-dependency 제거뿐 |
