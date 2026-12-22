# fix-desktop-23 lane 1/1 (flaky-tests): 정식 출시 전 흔들리는 앱 검사 정리

- 날짜: 2026-12-22(다른 기기에서 14:53~15:18 작업 후 기기 정지로 끊김, 같은 날 20:10부터 원래 기기에서 이어받음)
- worktree: `TAIDE-lanes/fix-desktop-23`(브랜치 `lane/fix-desktop-23`), cargo target `TAIDE-lanes/targets/fix-desktop-23`. 이어받은 worktree 는 `3f6b2323` 에 원격 lane 커밋 `cf0eda89` 를 `git cherry-pick -n` 으로 되살린 상태였고, 끊긴 작업자의 변경(20개 파일)이 index 에 올라가 있었습니다. 내용을 읽고 그대로 이어서 했습니다(이번 이어받기에서 코드는 더 고치지 않음).
- 기기(이어받은 뒤): 18코어, 메모리 128GiB. 같은 시간에 `fix-desktop-22` lane 이 다른 worktree 에서 빌드와 앱 검사를 해 측정값에 부하가 섞입니다(각 실행 직전 `uptime` 부하 평균을 함께 적음).
- 대상 ID: f22-busy-waits, f22-minimap, f22-peek-close, f22-order-dependence
- 배경과 후보: `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 16절 끝, `docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md` 3.5·8·10절, `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 4.1절.
- 제품 코드, `crates/`, Cargo.toml·Cargo.lock, 게이트 script, CI yml, 대기 제한 시간, test-threads, 기존 단언은 바꾸지 않았습니다. 바꾼 것은 앱 crate 의 검사 파일과 검사 도우미뿐입니다.
- 기능표(`2026-10-09-native-function-matrix.md`)에 f22-* 행이 없어(`rg -n "f22-"` 0건) 기능표는 고치지 않았습니다. 묶음 지시대로 기능표 행 구현 lane 이 아닙니다.

## 1. 판정 표

| ID | 판정 | 바꾼 파일 | 검사 |
| --- | --- | --- | --- |
| f22-busy-waits | fixed | 검사 파일 8개의 쉬는 줄 11곳(3.1절), `tests/support/idle-step.rs`·새 `tests/support/idle-step-async.rs`·`tests/support/idle-step-tests.rs`(3.2절), 통합 검사 6개 파일의 `#[path]` 한 줄, 찾는 script `docs/utils/2026-12-22-native-restless-wait-loops.mjs` | script 11곳 → 0곳, 도우미 단위 검사 8개가 앱 lib 에서만 돎, 7절 실행 |
| f22-minimap | fixed(검사 결함) | `src/application-minimap-tests.rs`, `src/editor-syntax-tests.rs`(검사 전용 `restart_without_line_time_limit`) | 줄당 시간 제한 1 ms 주입으로 과부하 실패와 같은 메시지 재현 → 제한 없는 토크나이저로 같은 주입에서도 통과(4절), 원래 기기에서 주입 재확인(11.2절), 7절 실행 |
| f22-peek-close | fixed(검사 결함, 재현한 경로) | `src/application-context-menu-tests.rs`(`settle_layout`, 단언 앞 호출 1줄) | host 배치가 창 snapshot 보다 늦게 도착하는 주입으로 같은 단언 실패 재현 → 고친 뒤 같은 주입에서 통과(5절), 원래 기기에서 주입 재확인(11.1절), 7절 실행 |
| f22-order-dependence | deferred | 없음 | 후보 세 곳의 대기 간격·순서 주입에서 실패하는 순서를 찾지 못함(6절) |

- 판정의 근거 실행 가운데 결정적 재현과 주입 실행은 끊긴 작업자가 다른 기기에서 한 것이고(메인이 이어받기 지시에 적은 결과), 주입 코드는 지워져 남아 있지 않습니다(`git diff --cached` 에 주입 흔적 없음을 이번에 확인). 이 기기에서는 최종 코드로 7절의 실행을 했습니다.
- 갱신(2026-12-22 20:33~20:35, 원래 기기): 리뷰 반영으로 minimap·peek 두 주입을 이 기기에서 검사 코드만 임시로 바꿔 다시 실행했고, 수정 전 실패와 수정 뒤 통과를 확인한 뒤 주입을 지웠습니다(11절).

## 2. 원본 근거와 지킨 결정

- 검사 하네스만 바꾸므로 원본 TS 화면·동작과 무관합니다.
- 메인 채택 결정 1(흔들림은 순서·지연 주입으로 결정적으로 재현한 것만 고침, 제한 시간 늘리기·재시도·sleep 맞추기·단언 약화 금지): minimap·peek 두 수정은 모두 재현한 원인을 검사 준비 순서에서 없앴고 제한 시간·단언은 그대로입니다. 쉬는 도우미 호출은 `fix-desktop-21` 결정 1~5의 같은 도우미이며 대기 조건·제한 시간·단언을 바꾸지 않습니다. 재현하지 못한 f22-order-dependence 는 deferred 입니다.
- 메인 채택 결정 2(제품 결함은 고치지 않고 보고): 이번 묶음에서 제품 결함은 찾지 못했습니다. minimap 의 TextMate 줄당 시간 제한(500 ms)은 원본 `@shikijs/monaco` 의 `tokenizeTimeLimit = 500` 과 같은 제품 동작이라(`fix-desktop-4` overload QA 4.1절) 바꾸지 않았습니다.
- `acknowledge` 16절의 결정(쉬는 줄이 없는 대기 11곳에도 도우미를 넣음, minimap `settle` 은 minimap 진단과 함께 다룸)을 따랐습니다.

## 3. f22-busy-waits

### 3.1 쉬는 줄을 넣은 11곳(줄 번호는 바꾼 뒤)

각 반복의 끝(조건 확인과 제한 시간 단언 뒤, 다음 프레임 앞)에 `crate::idle_step::idle(&context)` 한 줄만 넣었습니다. 대기 조건·제한 시간·단언·실패 메시지는 그대로입니다.

| 파일:줄 | 기다리는 것 |
| --- | --- |
| `src/application-commands-tests.rs:1013` | 보조 창 toast 가 모두 닫힘(`auxiliary key reload`) |
| `src/application-editor-actions-tests.rs:155` | `first_token_color` 의 문법 토큰 |
| `src/application-editor-actions-tests.rs:369` | AI ghost 가 그려짐 |
| `src/application-editor-boundary-tests.rs:455` | 편집기 그리기 panic 뒤 pane 의 문제 위젯 |
| `src/application-explorer-search-tests.rs:1085` | 탐색기 tree 의 `note.txt` 행 |
| `src/application-git-base-tests.rs:783`, `:803` | 섹션 접힘이 settings 에 저장됨(두 단계) |
| `src/application-minimap-tests.rs:51` | `settle` 의 minimap section header 수 |
| `src/application-settings-panel-tests.rs:1231` | 프로젝트 열기 안내 |
| `src/application-shell-dividers-tests.rs:133`, `:554` | 두 프로젝트 slot 이 보임 |

- 쉼이 뜻을 바꾸는지(`fix-desktop-21` 결정 4): 도우미는 앱의 다시 그리기 요청, 마지막 프레임이 요청한 지연, 상한 10 ms 가운데 가장 이른 때 돌아오므로 조건을 만드는 일(toast 수명, 토큰 worker, settings 저장 task, tree 적재)이 끝난 뒤의 첫 프레임이 늦어도 10 ms 입니다. 한순간만 참인 조건을 보는 반복은 없습니다(모두 한 번 참이 되면 계속 참인 상태를 기다림).
- 찾는 script(`bun docs/utils/2026-12-22-native-restless-wait-loops.mjs`): 앱 crate `src`·`tests` 의 검사 코드에서 몸통이 시계(`Instant::now()`·`.elapsed()`)를 보면서 쉬는 줄(`idle_step::idle`, `sleep(`, `yield_now(`, `recv_timeout(`, `wait_timeout(`, `park_timeout(`, `.await`)이 없는 `loop`·`while` 반복을 셉니다. 끊긴 작업자가 바꾸기 전에 11곳(apply-rest QA 3.5절의 11곳과 같은 목록)을 찾았고, 이번에 최종 코드에서 다시 실행해 `restless wait loops: 0` 입니다. 반복 머리를 줄 단위 정규식으로 찾으므로 머리가 여러 줄로 나뉜 반복의 시작은 첫 줄로 봅니다.

### 3.2 도우미 단위 검사 중복 실행 정리

- 전: 통합 검사 6개(`tests/lsp-recovery.rs`, `tests/preview-web-http.rs`, `tests/preview-web-lazy-host.rs`, `tests/preview-web-media.rs`, `tests/preview-web-refresh.rs`, `tests/preview-web-served.rs`)가 `#[path = "support/idle-step.rs"] mod idle_step;` 로 도우미 전체를 넣어, 그 안의 `#[cfg(test)] mod tests`(`idle_step::tests` 8개)가 실행 파일마다 다시 돌았습니다(apply-rest QA 8절, 실행 파일당 약 0.5초).
- 후: 신호(`RepaintSignal`)와 tokio 용 `idle_async` 를 `tests/support/idle-step-async.rs` 로 옮겼습니다. `tests/support/idle-step.rs` 는 그 파일을 `mod asynchronous` 로 넣고 동기용 `idle` 과 단위 검사 모듈만 둡니다(앱 lib `src/lib.rs` 의 `#[path = "../tests/support/idle-step.rs"] mod idle_step;` 은 그대로). 통합 검사 6개는 `idle_async` 만 쓰므로 `idle-step-async.rs` 만 넣습니다. 그래서 `idle_step::tests` 8개는 앱 lib 에서 한 번만 돕니다. 도우미 동작은 바뀌지 않았습니다(`git diff --cached` 에서 옮긴 항목은 가시성 `pub(super)` 만 다르고 본문이 같음).

## 4. f22-minimap

- 대상: `minimap_tests::실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다`. 과부하 실패 메시지는 `left: ["X\";", "Bar"] right: ["Foo", "Bar"]` 입니다(fix-desktop-4 overload QA 6.1절).
- 결정적 재현(끊긴 작업자, 임시 주입은 지움): 앱의 TextMate 줄당 시간 제한을 1 ms 로 주입하면 같은 메시지(`["X\";", "Bar"] != ["Foo", "Bar"]`)로 실패하고, 제한이 없으면 통과합니다. 원인은 overload QA 4.1절과 같습니다: 첫 줄(`// MARK: - Foo`)의 토큰화가 시간 제한에 걸려 멈추면 멈춘 지점 상태가 다음 줄로 넘어가 둘째 줄(`const a = "MARK: X";`) 전체가 주석으로 분류되고, 문자열 안 `MARK: X` 가 section header 로 잡힙니다.
- 수정: 제품의 시간 제한(500 ms)은 원본과 같은 동작이라 그대로 두고, 이 검사만 줄당 시간 제한이 없는 토큰화 worker 로 시작합니다. `src/editor-syntax-tests.rs` 에 검사 전용 `EditorSyntax::restart_without_line_time_limit`(`#[cfg(test)]` 파일 안의 `impl`)을 두었습니다. 문서·theme 이 아직 없음을 단언한 뒤 새 worker 를 `EditorSyntax::connect` 와 같은 이름(`WORKER_NAME`)·같은 감독자(`spawn_blocking_transient_handle`)로 띄우고, 기존 worker 를 `disconnect` 로 끊은 뒤 `TokenPipeline::with_limits(client, TokenizerLimits { line_time_limit_millis: None, ..default })` 로 바꿉니다. 다른 제한 값은 기본값 그대로입니다. 검사는 `fixture_with_language` 대신 `fixture_with_language_and_setup` 으로 같은 `open_with` 설정에 이 재시작을 더해 실제 App 경로(`NativeApplication` 의 `editor_state.editor_syntax`, 첫 프레임 전)를 그대로 지납니다.
- 같은 1 ms 주입에서 고친 검사가 통과했습니다(끊긴 작업자). 검사가 시간에 기대던 것은 "시간 제한 안에 첫 줄 토큰화가 끝난다"는 전제였고, 이 전제를 없앤 것이지 제한 시간을 늘린 것이 아닙니다. 시간 제한에 걸린 줄의 다음 줄 동작(원본과 같음)은 이 검사의 대상이 아닙니다.

## 5. f22-peek-close

- 대상: `context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다` 의 `terminal peek closes the owner peek` 단언(CI run 49814905849, 로컬 미재현 기록은 apply-rest QA 5·8절).
- 결정적 재현(끊긴 작업자, 임시 주입은 지움): 터미널 실행이 만든 host 의 layout 배치(revision 6)가 창의 snapshot(revision 5)에 늦게 도착하도록 주입하면 이 단언이 실패합니다. 검사는 터미널 출력이 늘어날 때까지만 기다리고 바로 단언하므로, 창이 아직 앞 revision 의 layout 을 그리는 동안에는 owner peek 를 닫는 프레임이 아직 오지 않았습니다.
- 수정: 단언 앞에 `settle_layout` 을 두어 host(`services.state.layouts`)의 확정 revision 을 읽고, 창의 `controller.snapshot()` 이 그 revision 이상을 보여 줄 때까지 기존 `wait` 도우미(같은 제한 시간)로 기다린 뒤 한 프레임을 그립니다. 같은 주입에서 통과했습니다(끊긴 작업자). 단언과 진단 메시지(ui·host 의 revision 과 owner pane 활성 탭)는 그대로입니다.
- 남은 점: CI 실패 실행에서 실제로 이 경로였는지는 그 실행의 값이 없어 실측하지 못했습니다. 다시 실패하면 진단 메시지의 ui·host revision 으로 갈래를 가립니다.

## 6. f22-order-dependence

후보 세 가지를 읽고 순서·간격 주입으로 확인했습니다(끊긴 작업자, 주입은 지움). 실패하는 순서를 찾지 못해 고친 것이 없습니다.

| 후보 | 위치 | 읽은 순서 의존 | 주입 | 결과 |
| --- | --- | --- | --- | --- |
| `max_blocking_threads(1)` runtime | `src/editor-completion-supply-tests.rs` 403·458행 근처의 단어 worker 검사 2개 | blocking thread 1개를 막는 작업이 쥔 동안 단어 worker 가 queue 에 머물러 `tracked_count() == 2`·취소가 결정됨. 기다리는 반복의 `idle_async(None)` 도 같은 blocking pool 에 `spawn_blocking` 하므로, 막는 작업이 끝난 뒤의 대기에서 단어 worker 뒤에 줄을 섬(runtime thread 는 await 로 쉬므로 교착 없음) | 단어 worker 대기 간격(쉬지 않음, 50 ms) | 통과 |
| 탐색기 '터미널에서 열기'의 `folder terminal session` 단계 | `src/application-explorer-search-tests.rs` 690행 근처, `terminal_session_attached` | PTY spawn 이 끝나 탭에 session 이 붙을 때까지 기다림. 한 번 참이 되면 계속 참 | 탐색기 메뉴·포커스 대기 간격(쉬지 않음, 50 ms) | 통과 |
| `Scene::until_diagnosed` 호출 빈도 | `src/application-settings-sections-tests.rs` 216행 | `fix-desktop-21` 뒤로 `sleep(POLL)` 대신 쉬는 도우미라 앱이 즉시 다시 그리기를 요청하는 동안 더 자주 프레임을 돎. `diagnose` 는 `assert!` 실패 때만 평가됨 | 설정 검사 57개의 대기 간격(쉬지 않음, 50 ms) | 통과 |

- 3코어 CI(4-thread) 자체는 로컬에서 재현할 수단이 없습니다(macOS, 새 도구 금지). 그래서 deferred 이고, CI 에서 실패하면 그 실패 메시지(각 대기의 phase 와 진단 값)로 다시 봅니다.

## 7. 검증

### 7.1 끊긴 작업자의 실행(다른 기기, 최종 코드, 2026-12-22 15:13~15:18, 메인이 이어받기 지시에 적은 결과)

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0 |
| `cargo check --all-targets`(앱) | 종료 0 |
| `cargo clippy --all-targets -- -D warnings`(앱) | 종료 0 |
| 통합 검사 6개 실행 파일(3.2절) | 통과 |
| 앱 lib `-- --test-threads=4`(휴지통 3개 skip) | `1509 passed; 0 failed`(258.29초, 부하 평균 11~19) |

- 위 표는 메인이 이어받기 지시에 적은 요약이고, 명령의 정확한 인자는 그 기록에 없습니다. 이번 이어받기에서 코드를 고치지 않았으므로 fmt·check·clippy·통합 검사는 다시 돌리지 않았습니다(입력이 같은 성공 결과 재사용). 이 기기에서는 앱 lib 검사 빌드(7.2절)가 앱 lib 의 검사 코드를 다시 컴파일했고, 통합 검사 실행 파일은 이 기기에서 빌드·실행하지 않았습니다.

### 7.2 이 기기의 실행(최종 코드, 보통 우선순위, 휴지통 검사 3개 `--skip`)

| 실행 | 직전 부하 평균(1·5·15분) | 결과 |
| --- | --- | --- |
| `cargo build --quiet --manifest-path native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-23` | 15.55 7.82 5.05(빌드 끝 무렵) | 종료 0 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- --test-threads=4 --skip <휴지통 3개>`(20:16 시작) | 8.24 7.11 4.97 | `test result: ok. 1509 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 179.43s` |
| 같은 명령 `-- --test-threads=16 --skip <휴지통 3개>`(20:19 시작) | 3.99 6.03 4.98(끝난 뒤 7.00 6.83 5.39) | `test result: ok. 1509 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.08s` |
| `bun docs/utils/2026-12-22-native-restless-wait-loops.mjs` | - | `restless wait loops: 0` |

| test-threads | 통과 | 실패 | 시간 |
| ---: | ---: | ---: | ---: |
| 4 | 1509 | 0 | 179.43초 |
| 16 | 1509 | 0 | 61.08초 |

- 두 실행 모두 `0 filtered out` 입니다. 묶음 지시의 휴지통 검사 3개 이름은 지금 앱 crate 에 없어 `--skip` 으로 빠진 검사가 없습니다(`remote_files` 검사는 앱 crate 에 없고, 나머지 둘은 앱 lib 이 아닌 통합 검사 이름). `tests/explorer-delete.rs` 는 실행하지 않았습니다.
- 60초를 넘은 검사는 없었습니다(출력에 `running for over 60 seconds` 없음). 그래서 단독 재실행은 하지 않았습니다.
- 16-thread 실행 동안 기기 부하는 낮았습니다(직전 1분 평균 3.99). `fix-desktop-22` lane 의 빌드와 겹친 정도를 이 값으로만 알 수 있고, 이 실행은 과부하 재현이 아닙니다. 과부하에서의 minimap·peek 수정 효과는 4·5절의 결정적 주입으로 확인한 것입니다.
- UI crate·taide-model 을 바꾸지 않아 remote-web wasm check 는 해당하지 않고, 사용자에게 보이는 문구를 더하지 않아 `string_audit` 단독 실행은 하지 않았습니다(두 전체 실행에 포함되어 통과).
- 문서: `git -C … diff --check`(수정한 추적 문서 2개) 종료 0·출력 없음, 새 문서 세 개의 `git diff --no-index --check /dev/null <파일>` 은 모두 공백 오류 출력 없음(새 파일이라 종료 1).

## 8. 남은 것과 테스트 부채

- f22-order-dependence(deferred): 재현 조건은 3코어 CI 의 4-thread 실행입니다. 로컬 macOS 에서 CPU 수를 줄일 수단이 없어 직접 재지 못했습니다. 남은 위험: 세 후보가 CI 에서만 실패할 수 있음. 실행이 필요해지는 때: CI `native` 에서 이 검사들이 실패하면 그 phase 와 진단 값으로 원인을 가림.
- f22-peek-close: 고친 경로가 CI 실패 실행의 경로였는지는 실측하지 못했습니다(5절).
- 앱 lib 전체 실행의 휴지통 `--skip` 이름 3개는 지금 앱 lib 에 없는 이름이라 지시와 실제가 다릅니다(`00-README.md` 1절 2번은 옛 위치 기준). 앱 lib 에 실제 휴지통을 쓰는 검사가 있는지는 이번 범위에서 다시 조사하지 않았습니다(`00-README.md` 1절 0번의 2026-12-04 갱신: 휴지통은 주입 포트 `DirectoryTrash` 로 바뀜).
- 저우선순위 1회에서 33분 넘게 끝나지 않은 검사(이름 미확인, `acknowledge` 16절 후보 목록)는 이번 두 실행에서 보이지 않았고, 이름이 없어 따로 다루지 않았습니다.
- `fix-desktop-21` 의 남은 것(즉시 다시 그리기 요청 중의 바쁜 프레임, 3코어 CI 효과 미측정)은 그대로입니다.
- 제품의 TextMate 줄당 시간 제한(500 ms)에 기댈 수 있는 다른 앱 검사(`src/application-editor-actions-tests.rs` `first_token_color` 의 TS 토큰 대기, `unicode_links_tests` 의 TS 검사 등)는 바꾸지 않았습니다. 재현 조건: 첫 줄 토큰화가 500 ms 를 넘는 과부하. 생략 이유: 이 묶음의 후보가 아니고 과부하 실패가 기록된 적이 없음. 남은 위험: minimap 과 같은 종류로 토큰 종류가 어긋나는 실패. 실행이 필요해지는 때: CI 나 저우선순위 실행에서 이 검사들이 토큰 기대값 차이로 실패할 때 4절과 같은 1 ms 주입으로 가림.

## 9. 바꾼 파일

- 검사(끊긴 작업자가 바꾸고 이번에 그대로 이어받음):
    - `native/taide-native-app/src/application-commands-tests.rs`, `application-editor-actions-tests.rs`, `application-editor-boundary-tests.rs`, `application-explorer-search-tests.rs`, `application-git-base-tests.rs`, `application-settings-panel-tests.rs`, `application-shell-dividers-tests.rs`: 쉬는 줄(3.1절)
    - `native/taide-native-app/src/application-minimap-tests.rs`: 쉬는 줄 1곳, `fixture_with_language_and_setup` 과 시간 제한 없는 재시작(4절)
    - `native/taide-native-app/src/editor-syntax-tests.rs`: `restart_without_line_time_limit`(4절)
    - `native/taide-native-app/src/application-context-menu-tests.rs`: `settle_layout`(5절)
    - `native/taide-native-app/tests/support/idle-step.rs`, `tests/support/idle-step-async.rs`(새 파일), `tests/support/idle-step-tests.rs`: 도우미 나눔(3.2절)
    - `native/taide-native-app/tests/lsp-recovery.rs`, `preview-web-http.rs`, `preview-web-lazy-host.rs`, `preview-web-media.rs`, `preview-web-refresh.rs`, `preview-web-served.rs`: `#[path]` 한 줄
- 보조 script: `docs/utils/2026-12-22-native-restless-wait-loops.mjs`
- 문서(이번에 씀): 이 QA, `docs/bug/2026-12-22-native-app-test-flake-minimap-line-time-limit.md`, `docs/bug/2026-12-22-native-app-test-flake-peek-close-stale-window-layout.md`, `docs/bug/2026-12-17-native-app-test-wait-busy-spin.md` 남은 위험 끝 갱신 한 줄, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 절 끝 갱신 문단
- 고치지 않은 것: 제품 코드, `src/lib.rs`(모듈 선언 그대로), 공용 파일, 기능표(f22-* 행 없음), `04-rules-and-conventions.md`(67행의 흔들리는 검사 규칙과 이번 변경이 맞고 대기 방식에 관한 절이 없음), `fix-desktop-22` 의 경계 파일(`application-ports.rs`, `application.rs`, `host.rs`, `projects.rs`)

## 10. 이어받은 변경의 리뷰(2026-12-22 20:10~)

끊긴 작업자의 변경을 이어받으며 다음을 코드로 확인했습니다. 고칠 것은 찾지 못했습니다.

- `settle_layout` 이 읽는 host revision 이 충분한지: 터미널 실행은 `editor-context-menu.rs` `terminal_target` 이 `begin_mutation` 잠금 아래에서 대상 터미널 탭을 열어 layout 을 확정한 뒤 창에 답하고(`Reply::EditorTerminalTarget`), 창이 그 뒤에 본문 쓰기(`Command::WriteEditorText`)를 보냅니다. 그래서 검사가 터미널 출력 증가를 본 시점의 host layout 은 대상 탭을 연 revision 이상이고, 그 revision 을 창이 보여 줄 때까지 기다리는 것이 재현한 경쟁을 덮습니다.
- `restart_without_line_time_limit`: `EditorSyntax::connect` 와 같은 worker 이름·감독자·wake 를 쓰고 pipeline 의 제한 값만 다릅니다. 기존 worker 는 `disconnect` 로 끊겨 스스로 끝나고, 문서·theme 이 없을 때만 부를 수 있게 단언합니다. `#[cfg(test)]` 파일 안에만 있어 제품 빌드에는 없습니다.
- 도우미 나눔: `idle-step-async.rs` 의 `pub(super)` 항목은 앱 lib 에서는 `idle_step` 모듈과 그 `tests` 에, 통합 검사에서는 crate 안에만 보입니다. 옮긴 항목은 가시성(`pub(super)`)만 달라졌고 본문은 같으며 새 주석은 없습니다.
- 임시 주입 코드: `git diff --cached` 에 시간 제한·배치 지연·대기 간격 주입 흔적이 없습니다. `#[allow]`·제한 시간 변경·재시도·단언 변경도 없습니다.

## 11. 리뷰 반영 수정(2026-12-22 20:30~, 원래 기기)

리뷰의 차단 항목은 없었습니다. 과대 판정 세 가지와 비차단 항목을 실제 코드와 실행으로 확인했습니다.

| 리뷰 항목 | 처리 |
| --- | --- |
| 과대 판정 1: f22-peek-close 의 '재현·같은 주입에서 통과'가 다른 기기 결과이고 이 기기에서 재확인되지 않음 | 근거 보강. 이 기기에서 검사 코드만 임시로 바꾼 주입으로 수정 전 실패와 수정 뒤 통과를 다시 얻었습니다(11.1절). CI 실패 실행이 같은 경로인지는 여전히 실측하지 못해 판정은 `fixed(검사 결함, 재현한 경로)` 그대로 두고 남은 것에 적습니다 |
| 과대 판정 2: 16-thread `1509 passed`(직전 부하 평균 3.99)는 과부하 재현이 아님 | 고칠 것 없음. 7.2절 셋째 항목과 `20-gates-31-33.md` 문단이 부하 값을 함께 적고 과부하 해소를 주장하지 않습니다 |
| 과대 판정 3: f22-order-dependence 는 deferred | 고칠 것 없음 |
| 비차단: 같은 500 ms 제한에 기댈 수 있는 다른 앱 검사 | 8절에 테스트 부채로 적었습니다(검사는 바꾸지 않음) |
| 비차단: `20-gates-31-33.md` 31-B2 절 끝 문단의 병합 순서 | 내용 충돌이 아니라 바꾸지 않았습니다. 병합 때 메인이 순서를 정리합니다 |
| 그 밖의 비차단 항목(경계 파일, 주석·sleep·재시도 없음, 휴지통 경로, 도우미 나눔, 찾는 script) | 리뷰가 확인한 내용이 문서와 같아 고칠 것이 없습니다 |

### 11.1 f22-peek-close 주입 재확인

- 주입(임시, 지움): `src/application-context-menu-tests.rs` 의 대상 검사에서 한 반복의 `run_terminal_command` 바로 앞에, `src/application-ipc-sync-tests.rs` 의 `hold_shell_snapshot` 과 같은 방식으로 shell controller 의 `set_before_mutation` 을 붙잡는 capture 로 바꾸고 `ShellMutation::FocusSlot(지금 focused slot)` 을 보내 controller worker 가 capture 에 들어갈 때까지 기다렸습니다. 붙잡힌 동안 worker 는 새 `ShellSnapshot` 을 보내지 못하므로, host 가 확정한 layout(터미널 탭 활성)이 창의 snapshot 에 늦게 도착하는 상황이 결정적으로 생깁니다. `ActivateTab(focused tab)` 대신 `FocusSlot` 을 쓴 것은 놓아준 뒤 그 mutation 이 owner 탭을 다시 활성으로 만들어 결과를 바꾸지 않게 하려는 것입니다(`session_focus_shell_slot` 은 layout 을 바꾸지 않음). 수정 쪽 실행에서는 터미널 출력 대기 뒤 `release_shell_snapshot` 과 같이 앱의 view state flush capture 로 되돌리고 놓아준 다음 `settle_layout` 을 불렀습니다.
- 명령은 모두 `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir TAIDE-lanes/targets/fix-desktop-23 -- <검사 이름> --test-threads=2`, 보통 우선순위입니다.

| 실행 | 주입 | 직전 부하 평균(1·5·15분) | 결과 |
| --- | --- | --- | --- |
| A1 | 첫 반복에서 붙잡음, `settle_layout` 호출 뺌 | 2.20 3.94 4.85 | 실패하지만 다른 단계: `phase=terminal peek uses body` 대기 시간 초과(11.75초 안에 끝남). 첫 반복은 새 터미널 탭(`session_id` 가 빈 문자열)을 열고, `domains/editor.rs` `flush_dirty` 는 창 쪽 터미널 session 이 붙을 때까지 쓰기를 다시 줄 세우므로 창이 그 layout 을 보기 전에는 출력이 늘지 않습니다(코드로 읽은 해석). 그래서 이 경쟁은 기존 터미널 session 을 다시 쓰는 둘째 반복부터만 생깁니다 |
| A2 | 둘째 반복에서 붙잡음, `settle_layout` 호출 뺌 | 3.30 3.87 4.74 | 실패 `terminal peek closes the owner peek: ui(revision, owner pane active)=Some((6, Some("current.rs"))); host(revision, owner pane active)=Some((7, Some("Terminal")))`(1.71초) |
| B | 둘째 반복에서 붙잡음, 출력 대기 뒤 놓아주고 `settle_layout` | 3.66 3.93 4.74 | `1 passed; 0 failed`(3.07초) |
| 최종 | 주입 지움(최종 코드) | 3.87 3.95 4.70 | 대상 검사와 minimap 검사 `2 passed; 0 failed`(2.74초) |

- A2 의 revision(창 6, host 7)은 끊긴 작업자가 적은 값(창 5, host 6)과 다릅니다. 붙잡은 반복이 달라서이고, 창의 revision 이 host 보다 하나 뒤이며 owner pane 의 활성 탭이 창에서는 원래 파일, host 에서는 터미널인 같은 모양의 실패입니다.
- 남은 것: CI run 49814905849 의 실패가 이 경로였는지는 그 실행의 메시지에 revision 값이 없어 여전히 실측하지 못했습니다. 다시 실패하면 진단 메시지의 ui·host revision 으로 가립니다.

### 11.2 f22-minimap 주입 재확인

- 주입(임시, 지움): 제품 코드를 건드리지 않도록 `src/editor-syntax-tests.rs` `restart_without_line_time_limit` 의 `line_time_limit_millis: None` 을 `NonZeroU64::new(1)` 로 바꿨습니다. 검사가 줄당 시간 제한에 걸린 토크나이저로 도는 상태(과부하에서 500 ms 를 넘는 것과 같은 갈래)입니다.
- 결과: 위 A1 실행에서 `left: ["X\";", "Bar"] right: ["Foo", "Bar"]` 로 실패했습니다(fix-desktop-4 overload QA 6.1절의 과부하 메시지와 같음). `None` 으로 되돌린 A2 실행과 최종 실행에서 통과했습니다. 이 기기에서도 1 ms 제한은 첫 줄에서 걸렸습니다.

### 11.3 되돌림 확인과 다시 돌리지 않은 검사

- 주입을 지운 뒤 `git -C … diff cf0eda89 -- native docs/utils` 출력 없음(종료 0), `git -C … diff --stat -- native docs/utils`(작업 트리와 index) 출력 없음입니다. 최종 코드는 7절에서 검사한 코드와 같으므로 fmt·check·clippy·앱 lib 4/16-thread 실행은 다시 돌리지 않았습니다(입력이 같은 성공 결과 재사용). 최종 실행의 빌드 출력에 `never used` 경고는 없었습니다.
- 이번 수정에서 바꾼 것은 문서뿐입니다: 이 QA 1·8·11절, `docs/bug/2026-12-22-native-app-test-flake-peek-close-stale-window-layout.md`, `docs/bug/2026-12-22-native-app-test-flake-minimap-line-time-limit.md`, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 절 끝 문단(이 lane 이 붙인 문단 안의 한 문장).
