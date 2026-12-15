# fix-desktop-flaky lane 2/2 (editor): 재시도 없는 게이트에서 흔들린 편집기 쪽 앱 검사 세 개

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/fix-desktop-flaky`(브랜치 `lane/fix-desktop-flaky`), cargo target `TAIDE-lanes/targets/fix-desktop-flaky`
- 대상 ID: flaky-outline, flaky-emmet, flaky-ai-inline
- 실패 기록 출처: CI run 49094642719(a6f3c010)·49108592271(c424d3ec)의 `app.log`, 로컬 `ci-repro-1213/slow-full-1.log`(07da066e), 앞 묶음의 부하 실행 `full-load-1.log`·`final-full-1.log`. 세 검사 파일은 07da066e·a6f3c010과 이 lane HEAD(ca93f3c2) 사이에 바뀌지 않았으므로 실패 줄 번호가 지금 코드와 같았습니다.
- 앞 묶음과의 관계: 앞 묶음(`2026-12-14-native-lane-fix-desktop-flaky-shell.md`)은 검사 사이의 프로세스 전역 공유 상태를 찾지 못했고, 원인은 "느린 기기에서 비동기 응답이 한 번뿐인 입력·단언과 같은 프레임에 겹치는 것"이었습니다. 이 묶음의 세 검사도 전역 상태 공유가 아니었습니다. 세 검사(원인 넷)의 공통점은 "단언할 상태가 아니라 그 앞 단계의 신호를 기다린 뒤, 아직 끝나지 않은 비동기 작업(응답 전달·내장 완성·shell 변이·파일 관찰)에 기대어 단언하는 것"(lane 지시의 후보 d)입니다.

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 결정적 재현·검사 |
| --- | --- | --- | --- | --- |
| flaky-ai-inline | fixed | 검사 결함 | `native/taide-native-app/src/editor-completion-consumer-tests.rs`(`ai_respond`) | 응답 전달 순서 강제(임시) 실패 → 고친 순서 통과, 단독 30회 0 실패 |
| flaky-emmet | fixed | 검사 결함 | `native/taide-native-app/src/editor-completion-emmet-consumer-tests.rs` | 재요청 내장 완성 지연 주입(임시)으로 CI와 같은 `left: "div.foo "` → 기다린 뒤 통과, 단독 30회 0 실패 |
| flaky-outline | fixed | 검사 결함 두 개(F4 활성화 대기, 읽기 전용 관찰 대기) | `native/taide-native-app/src/application-startup-tests.rs` | 활성화 변이 지연 주입(임시)으로 CI와 같은 `F4 … session=None`, 낡은 관찰 주입(임시)으로 로컬과 같은 `left: (6, false) right: (4, false)` → 고친 대기에서 같은 주입 통과, 단독 30회 0 실패 |

원인 문서: `docs/bug/2026-12-14-native-app-test-flake-ai-inline-helper-paint.md`, `…-emmet-builtin-before-tab.md`, `…-outline-activation-and-stale-observation.md`.

제품 코드는 바꾸지 않았습니다. 데스크톱 동작 변화가 없으므로 UI crate 검사와 remote-web wasm check는 실행하지 않았습니다(UI crate·taide-model 변경 없음).

## 2. 원인과 수정

### 2.1 flaky-ai-inline (검사 결함)

- 실패 지점: `editor-completion-consumer-tests.rs:431` `assertion failed: fixture.painted.iter().any(|text| text.contains(".extra"))`(지금 줄 번호 같음). 기다린 것은 helper `ai_respond`의 "프레임 → `inline.poll`이 비어 있지 않음"입니다.
- 제품 경로: AI 응답은 runtime 작업이 `oneshot`으로 보내고 다음 프레임의 `editor_ai_completion::State::poll`(`try_recv`)이 꺼냅니다. 응답 도착 때 `request_repaint`를 부르므로 실제 앱은 다음 프레임에 그립니다.
- 원인: 응답이 helper의 프레임 안 `poll` 뒤, helper의 `poll` 앞에 도착하면 helper의 `poll`이 꺼내 상태는 준비되지만 `painted`는 응답 전 프레임의 것입니다. 앞 묶음 부하 실행 1의 `native_ai_inline은_설정된_문맥과_ghost를…`(869행 `contains("완성")`)도 같은 helper 뒤의 화면 단언이었습니다.
- 수정: `ai_respond`는 매 반복에서 먼저 준비 여부를 보고, 프레임을 그린 다음, 준비됐던 반복이면 끝냅니다. 돌아올 때 마지막 프레임은 항상 상태 준비 뒤의 프레임입니다.
- 같은 파일의 다른 화면 단언(107·352·360·1254·1284·2016·2205·2222·2393행 부근)은 화면 자체를 기다리거나 상태가 이미 준비된 뒤의 프레임을 봅니다(확인함, 변경 없음).

### 2.2 flaky-emmet (검사 결함)

- 실패 지점: `editor-completion-emmet-consumer-tests.rs:144` `left: "div.foo ", right: "<div class=\"foo\"></div>"`. Tab이 완성 수락이 아니라 들여쓰기로 처리됐습니다.
- 제품 경로: `.foo` 입력으로 단어 시작이 바뀌어 `cache::refresh`가 목록을 닫고(임시 출력 `after-edit entry=false`) 다음 프레임의 자동 재요청이 내장 HTML 완성을 다시 띄웁니다(`after-retrigger json=true complete=true emmet=1`). 내장 완성이 끝나기 전에는 `State::pending`이 참이고 `model`이 없어 위젯이 Tab을 받지 않습니다.
- 원인: 검사가 기다린 것은 동기로 만들어지는 Emmet 후보(`emmet_items`)였고, Tab 수락에 필요한 내장 완성 종료와 목록 그리기는 기다리지 않았습니다.
- 원본 근거: Monaco는 자동 요청이면 결과 전까지 위젯을 띄우지 않고 Loading 상태도 만들지 않으므로(`suggestWidget.js` `showTriggered` 439~448행) 그동안 Tab은 일반 입력입니다. 결과 전 Tab이 확장되지 않는 것은 원본과 같습니다.
- 수정: Tab 전에 `settle_builtin`과 한 프레임을 거쳐 `geometry.rows`가 비어 있지 않음을 단언합니다(같은 파일 여섯 언어·peek 검사가 쓰는 순서). 같은 모양(Trigger 뒤 한 프레임 만에 Tab)인 `native_emmet의_다중커서와_mirror는…`에도 같은 대기를 넣었습니다.

### 2.3 flaky-outline (검사 결함 두 개)

같은 검사가 서로 다른 두 지점에서 실패했고 원인도 둘이었습니다.

- F4(4260행, 지금 4265행 단언): 검사는 이미 포커스된 탭에 `ShellMutation::ActivateTab`을 보내고 `focused_tab == navigation_tab`(이미 참)을 기다린 뒤 F4를 눌렀습니다. 활성화 변이(view state 캡처 + `activate_tab`의 `revision += 1`)가 F4의 열기 뒤·응답 적용 앞에 끼면 `reply_is_current`가 거짓이 되어 응답을 버리고, 열기 앞에 끼면 열기가 `native location source pane changed`로 실패합니다. 수정: 보내기 전 layout revision을 기억하고, 프레임을 그리며 "포커스 탭 일치 그리고 스냅샷 layout revision 증가"를 기다립니다.
- 읽기 전용 관찰(4412행, 지금 4428행 단언): 검사는 디스크를 직접 쓰고 `refresh_clean_file`로 문서를 바꾼 뒤 관찰이 문서를 바꾸지 않음을 단언합니다. 그 전에 감시자 이벤트로 늦게 시작된 관찰이 쓰기 전 디스크를 읽고 검증까지 마쳤으면, 새로 고친 뒤 옛 내용으로 되돌리고(+1) 검사가 줄 세운 관찰이 다시 되돌려(+1) `(refreshed + 2, false)`가 됩니다. 수정: 디스크를 쓰기 전에 줄 선 관찰과 진행 중인 관찰이 모두 끝날 때까지 기다립니다.
- 제품에서는 디스크 쓰기가 mutation guard 아래에서 일어나고 관찰이 guard 아래에서 크기·수정 시각을 다시 확인하므로 두 번째 순서는 생기지 않습니다. 첫 번째(F4)는 제품에도 같은 경쟁 창이 있어 5절과 needsUserDecision에 적었습니다.

## 3. 실패 검사 → 통과 기록

### 3.1 기준 수(고치기 전)

- 앱 lib: 앞 묶음 최종 실행 1 `1427 passed; 2 failed`(이 묶음 대상 두 개: 아웃라인 `left: (6, false) right: (4, false)`, emmet `left: "div.foo "`), 최종 실행 2 `1429 passed; 0 failed`(둘 다 저우선순위 `--test-threads=4`, 휴지통 검사 1개 filtered out). 이 묶음은 그 뒤 검사 파일만 바꿨습니다.

### 3.2 결정적 재현(고치기 전, 임시 검사·주입, 모두 지움)

- AI 인라인: 응답 전에 한 프레임, 응답 뒤 프레임 없이 `poll`로 준비 대기 → `panicked at src/editor-completion-consumer-tests.rs:471:5: assertion failed: fixture.painted.iter().any(|text| text.contains(".extra"))`. 같은 순서 뒤 프레임 하나 더 → 통과(`3 passed; 1 failed`, 실패 1이 재현 검사).
- Emmet: `.foo` 뒤 재요청 프레임 다음 내장 완성 수신자를 쥔 채널로 바꾸고 Tab → `panicked at src/editor-completion-emmet-consumer-tests.rs:184:5: left: "div.foo " right: "<div class=\"foo\"></div>"`. 같은 주입 뒤 응답 → `settle_builtin` → 목록 그림 → Tab → 통과(`1 passed; 1 failed`).
- 아웃라인 F4: Shift+F4 반복에서 `set_before_mutation`을 검사가 쥔 문으로 바꿔 활성화를 열기 뒤로 미룸 → 임시 출력 `gated r0=14 open=16 activate=17`, `symbol-open is_current_open=true describes=true result=Ok(16) current=Some(false)` → `panicked at src/application-startup-tests.rs:4314:9: F4 source=ViewId(1); destination=ViewId(5); …`(CI와 같은 메시지, 12.51초).
- 아웃라인 읽기 전용: 쓰기 전 `file_sync::prepare_document`로 관찰 준비, 쓰기·새로 고침 뒤 `apply_editor_reply(Reply::ObservedFile)` → 임시 출력 `observed document=DocumentId(3) before=Ok(4) after=Ok(5)`, `before=Ok(5) after=Ok(6)` → `panicked at src/application-startup-tests.rs:4449:5: left: (6, false) right: (4, false)`(로컬 두 번의 실패와 같은 값).

### 3.3 수정 뒤

- 아웃라인 F4: 같은 문을 쥔 채 4프레임(임시 출력 `gated-before-release snapshot=Some(15) focused=true`: 옛 대기 조건은 이미 참) 뒤 문을 엶 → 고친 대기가 활성화(→16)를 기다리고 F4 응답 `result=Ok(18) current=Some(true)` → `1 passed`.
- 아웃라인 읽기 전용: 쓰기 직전 관찰 두 건을 실제로 띄움(`in-flight-before-wait observing={DocumentId(1), DocumentId(3)}`) → 고친 대기가 둘을 끝낸 뒤 쓰기 → 관찰 revision 변화 없음(`before=Ok(4) after=Ok(4)`) → `1 passed`.
- consumer 검사 전체 `editor_completion::consumer_tests`: `61 passed; 0 failed`.
- repeat script 단독 30회(`--test-threads=4`):
    - `actual_app의_아웃라인_workspace_심볼과_구문_접기는`: 30 ok, 0 failed(각 회 1 passed, 2.27~3.07초)
    - `native_emmet의_기존후보는_편집후` + `native_emmet의_다중커서와_mirror는` + `native_ai_inline은_선택후보만_열려도` + `native_ai_inline은_설정된_문맥과_ghost를`: 30 ok, 0 failed(각 회 4 passed)
- `cargo fmt -- --check`(앱): 종료 0. `cargo clippy --all-targets --no-deps -- -D warnings`(앱): 종료 0(출력의 경고는 vendor crate 빌드 경고).
- 앱 lib 전체 저우선순위 두 번: 4절.
- 임시 출력: `git diff`에 `DIAG`·`eprintln!`·`diag_`가 없음을 확인했습니다(4절).

## 4. 앱 lib 전체 실행

명령: `taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>`(다른 lane 빌드 중, load average 7~9). 임시 출력과 임시 주입을 모두 지운 최종 코드입니다.

- 최종 실행 1: `test result: ok. 1429 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 256.64s`
- 최종 실행 2: `test result: ok. 1429 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 249.72s`
- 두 번 모두 lane 일곱 검사(앞 묶음 넷, 이 묶음 셋)와 그 밖의 검사 실패가 0입니다. 휴지통 검사는 lib에 있는 1개가 filtered out이고 `tests/explorer-delete.rs`는 실행하지 않았습니다.
- 고치기 전 기준(3.1절)과 같은 검사 수(1429)이고 통과 수는 같거나 많습니다.
- 임시 출력: 최종 `git diff`에 `DIAG`·`eprintln!`·`diag_`를 포함한 변경이 없습니다(`git diff -G "DIAG|eprintln!|diag_" --stat` 출력 없음).

## 5. 다른 검사와 남은 문제

### 5.1 진단 실행(16-thread, 진단 출력 포함, emmet·AI 인라인은 수정 뒤, 아웃라인은 수정 전)

저우선순위 `--test-threads=16`(E-core 한정이라 CI보다 훨씬 무거움)에서 대상 세 검사는 모두 통과했고(아웃라인 실패는 이 실행에서 재현되지 않아 3.2절의 지연 주입으로 확인) 다음 검사가 실패했습니다: `editor_boundary_tests::실제_app은_팔레트_그리기_panic을…`, `typescript_tests` 12개, `file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`, `markdown_tests::실제_markdown_두_뷰는…`. 앞 묶음 5절의 부하 실행 1 목록과 거의 같고, `file_loading_tests` 하나가 새로 보였습니다. 실행 끝의 실패 메시지는 아래 매달림 때문에 출력되기 전에 실행을 멈춰 남지 않았습니다.
- 갱신(2026-12-14, fix-desktop-4 overload): `file_loading_tests::실제_거절_캐시는_…`는 실제 파일 감시자 이벤트(쓰기 debounce 300 ms 뒤 `FsChanged`, 시작 복원의 `FsRescanRequired`)가 거절 캐시를 정상 무효화한 검사 결함이었고 고쳤습니다. 단, 시작 복원이 잠금을 놓은 뒤 rescan을 publish하는 이론상 경합이 남아 판정은 partial입니다(리뷰 반영, 같은 QA 10절). 팔레트 panic·markdown·`typescript_tests`는 같은 QA에 판정이 있습니다. QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md`.

### 5.2 `claude_history_tests::실제_app_claude_diff_revert_block은…` 종료 매달림(미해결)

- 같은 16-thread 실행에서 이 검사가 60초를 넘겨 끝나지 않아 실행을 멈췄습니다(`sample` 1초 기록: `targets/fix-desktop-flaky/hang-sample.txt`).
- 확인한 것: 검사 본문은 끝까지 지났고(490행 `}`에서 `Workspace` drop), `project_rail_tests::Fixture::drop` → `on_exit` → `exit_application` → `shutdown` → `drain_services` → `ExitDrain::wait_for_owned_resources` → `TaskSupervisor::shutdown`(task_supervisor.rs 204~207행, 추적 handle이나 operation lease가 남으면 끝없이 polling)에서 멈춰 있었습니다. tokio 작업자는 모두 park 상태였고 blocking pool 스레드는 없었습니다. 그러므로 남은 것은 끝나지 않는 async handle이 아니라 어딘가에 붙잡힌 operation lease(예: 소비되지 않은 `PreparedDocument`)일 가능성이 큽니다.
- 배제: host 응답 채널의 응답은 `HostBridge::disconnect`가 receiver를 버릴 때 함께 버려집니다(tokio mpsc Rx drop은 남은 값을 비움).
- 다음에 볼 곳: 종료 시점에 `TaskSupervisor`의 `operations` 이름 목록을 찍는 임시 출력, IDE diff 수락 직후 시작되는 관찰·mirror 작업의 lease 보관 위치. 제품의 앱 종료에도 같은 매달림이 있을 수 있으므로 우선순위가 높습니다. 이 묶음 대상이 아니고 시간 안에 원인을 찾지 못해 unresolved로 넘깁니다.
- 갱신(2026-12-14, fix-desktop-4 exit): 남은 lease는 `native-ide-tool`이었습니다. 검사 본문이 diff에 답하기 전에 실패하면, 감독자 밖에서 돌던 검사 helper의 `openDiff`가 600초를 기다려 종료가 끝나지 않았습니다(검사 결함, 제품 종료는 기다리지 않음). helper를 감독자 task로 바꿔 고쳤습니다. 이 실행에서 매달림 뒤에 숨은 원래 실패 메시지는 남지 않았고, 같은 흐름의 과부하 재현(임시 진단)에서는 `phase=reverted` 대기 초과가 드러나 다음 묶음으로 넘겼습니다. QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-exit.md` 2절, `docs/bug/2026-12-14-native-app-test-flake-claude-exit-hang.md`.

### 5.3 F4 이동 응답의 제품 경쟁 창(사용자 결정)

2.3절의 첫 원인은 검사 결함이지만 같은 창이 제품에도 있습니다. 탭을 누르자마자(활성화 변이가 끝나기 전) F4·F12를 누르면, 열기가 `native location source pane changed`로 실패하거나 응답을 조용히 버립니다. 응답을 버리면 layout은 이미 바뀌어 대상 탭이 열리고 포커스되지만 이동과 peek 이전이 빠집니다. 같은 판정을 문서 링크·breadcrumb·문서 위치·workspace symbol 응답이 함께 쓰므로 기준 변경은 설계 결정입니다(needsUserDecision).
- 갱신(2026-12-14, fix-desktop-4 navigation): 메인 채택 결정(원본 기준)으로 고쳤습니다. 요청 때 revision 비교를 지우고 원본 pane·탭만 확인하며, 응답 판정은 `editor-problems.rs` `destination_is_current` 한 곳에서 연 탭이 아직 있는지만 봅니다. 실제 App 순서 주입 검사 7개(`application-open-and-go-tests.rs`)가 고치기 전 5개 실패·고친 뒤 7개 통과, 단독 30회 0 실패입니다. 그 뒤 16-thread에서 이 검사들이 잠금 대기로 실패하던 검사 결함(프레임을 멈춘 동안 파일 관찰 응답이 잠금을 쥠)을 결정적으로 재현해 고쳤습니다(리뷰 반영, 같은 QA 11절). QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md`, 버그 `docs/bug/2026-12-14-native-open-and-go-reply-race.md`.

## 6. 같은 패턴 검사

| 패턴 | 찾은 곳 | 조치 |
| --- | --- | --- |
| 상태 대기 helper가 상태를 꺼낸 뒤 그리지 않고 화면을 단언 | `editor-completion-consumer-tests.rs` `ai_respond`(호출 검사 다수, 화면 단언은 431·869행) | helper 수정 |
| 같은 파일의 다른 화면 단언 | 107(화면 자체 대기)·352·360·1254·1284·2016·2205·2222·2393행 | 변경 없음 |
| 내장 완성이 끝나기 전 Tab 수락 | emmet 파일의 `기존후보는_편집후`, `다중커서와_mirror는` | 두 곳에 `settle_builtin` + 목록 단언 |
| 같은 파일 다른 Tab 검사 | 여섯 언어 검사, peek 검사 | 이미 `settle_builtin` 사용, 변경 없음 |
| 이미 포커스된 탭에 ActivateTab을 보내고 포커스로 대기 | `application-startup-tests.rs` F4 반복 | 대기 조건 수정 |
| ActivateTab 뒤 대기(다른 검사) | missing-draft 167, settings-plugins 803, json 712·1499·1670, search-panel 978, settings-panel 750·778·1134, view-state 1367, settings-sections 895·923, settings-sync-remote 623·669, commands 272 | 대부분 다른 탭을 활성화하고 변이 뒤에만 참이 되는 상태(활성 탭·화면 글자)를 기다림. json 1670(`focused_project`만 대기)은 뒤 동작이 layout revision 판정을 거치지 않음. 변경 없음 |
| 직접 디스크 쓰기 + `refresh_clean_file` 뒤 관찰 단언 | `application-startup-tests.rs`만(`editor-syntax`·`selection-ranges`·`highlights` 검사의 `refresh_clean_file`은 관찰 경로가 없는 단위 검사) | 아웃라인 검사만 수정 |

## 7. 원본과 다르게 둔 점

- 없음(제품 코드 변경 없음). 관찰한 차이: Monaco는 입력으로 목록을 다시 요청할 때 완결된 공급자 결과를 재사용하고 불완전 공급자만 다시 부르지만(`suggestModel.js` `_onNewContext` 652~687행), native는 단어 시작이 바뀌면 목록을 닫고 모든 공급자를 다시 부릅니다. 이번 흔들림의 원인은 아니어서(원본도 자동 요청 결과 전 Tab은 확장하지 않음) 고치지 않고 테스트 부채에 적었습니다.

## 8. 사용자 실기 항목

- 느린 기기(또는 무거운 작업 중)에서 다른 파일을 참조하는 참조 peek을 연 상태로 탭을 누르자마자 F4: 다음 참조 파일로 이동하고 peek이 따라와야 합니다. 지금은 드물게 이동이 빠지거나 오류 toast가 뜰 수 있습니다(5.3절, 사용자 결정 대기). 갱신(2026-12-14, fix-desktop-4 navigation): 고쳤으므로 이 항목은 `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md` 9절에서 확인합니다.

## 9. 테스트 부채

- 5.2절 종료 매달림: 재현 조건 16-thread 저우선순위 전체 실행 1회. 남은 위험: 재시도 없는 게이트에서 앱 검사 단계가 끝나지 않음, 제품 종료 매달림 가능성. 실행이 필요해지는 때: 다음 게이트·CI에서 같은 검사가 60초를 넘길 때.
- 5.1절의 16-thread 실패 목록: 원인 미확인(앞 묶음 9절과 같음). `file_loading_tests::실제_거절_캐시는…`는 새로 보였습니다.
- native 완성 재요청이 완결된 공급자 결과를 버리는 차이(7절): 원본 대조 검사가 없음.
- 6절 ActivateTab 목록은 대기 조건만 읽었고 각 검사를 지연 주입으로 확인하지 않았습니다.
