# fix-desktop-9 lane 2/2 (remaining): 원인을 확정하지 못한 흔들리는 앱 검사와 열고 이동 테스트 부채

- 날짜: 2026-12-15
- worktree: `TAIDE-lanes/fix-desktop-9`(브랜치 `lane/fix-desktop-9`), cargo target `TAIDE-lanes/targets/fix-desktop-9`. 앞 묶음(restore)의 미커밋 변경(제품 `projects.rs`와 검사 파일 11개)을 유지한 채 이어서 작업했습니다.
- 대상 ID: f9-plugins, f9-json-peek, f9-aux-task-runner, f9-aux-reload-toast, f9-revert-reverted, f9-peek-load, f9-navigation-debt
- 출발점: `2026-12-14-native-lane-fix-desktop-8-sweep.md` 4.6~4.8·6·10절, `…-fix-desktop-4-overload.md` 6.1·6.3·9절, `…-navigation.md` 2·10절, `…-exit.md` 8·9절, 앞 묶음 `2026-12-15-native-lane-fix-desktop-9-restore.md`
- 기능표: 대상이 기능표 행이 아니고 제품 코드를 바꾸지 않아(4절) 고치지 않았습니다.
- 제품 코드, UI crate, taide-model, Cargo.toml·Cargo.lock 변경 없음. 바꾼 Rust 파일은 검사 파일 둘(`application-commands-tests.rs`, `application-open-and-go-tests.rs`)입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| f9-aux-reload-toast | fixed(검사 결함, toast 수명) | `application-commands-tests.rs` | `commands::tests::실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고_메인_창_fallback과_toast는_남긴다`(4,300 ms 주입으로 같은 단언·값 재현 → 고친 뒤 같은 주입 통과, 단독 30회는 6절) |
| f9-navigation-debt | fixed(App 검사 추가, 제품 결함 없음. 리뷰 반영 10절) | `application-open-and-go-tests.rs` | 새 검사 2개: `open_and_go_tests::실제_f8의_다른_파일_문제_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭에_문제를_보인다`, `open_and_go_tests::실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_탭과_포커스를_그대로_두고_대상_탭을_다시_열면_정의로_이동한다`. 수집 중 새로 보인 같은 파일의 검사 결함(열기 제출 뒤 paint가 대상 문서 적재를 제출해 잠금을 쥠)을 결정적으로 재현해 고침(2.1절). 처음 제출 때 남았던 새 검사 (2)의 16-thread 포커스 단언 실패(6.3절)는 리뷰 반영에서 원인(원본 탭 활성화 뒤 셸 스냅샷이 host revision을 따라잡기 전에 프레임이 돎)을 실패 실행에서 실측하고 같은 모양을 결정적으로 재현해 검사 순서를 고침(10.1절) |
| f9-aux-task-runner | deferred | 없음 | 가설 1개를 결정적 주입으로 배제(3.3절), 수집 실행에서 재발 없음 |
| f9-json-peek | deferred | 없음 | 가설 1개를 주입과 코드로 배제(3.4절), 수집 실행에서 재발 없음 |
| f9-plugins | deferred | 없음 | 수집 실행에서 재발 없음, 남은 가설과 다음에 볼 곳(3.5절) |
| f9-revert-reverted | deferred | 없음 | 재현 시도(수집 실행·반복 실행)에서 재발 없음(3.6절) |
| f9-peek-load | deferred | 없음 | code_actions 가설 1개를 강제 순서로 배제, context_menu는 경로 분석만(3.7절), 수집 실행에서 재발 없음 |

앞 묶음(restore)의 근원 수정(f9-restore-publish)으로 닫힌 것: 이 묶음 대상 가운데 시작 복원 재검사로 설명되는 것은 없었습니다. f9-json-peek의 peek.rs 문서는 `application.files`에 없어 재검사 관찰 대상이 아니고(3.4절), 나머지는 파일 관찰과 무관한 단계에서 실패했습니다.

## 2. 수집 표(앱 lib 전체, 저우선순위)

명령: `taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<4|16> --skip <휴지통 검사 3개>`(기본 feature, 휴지통 세 이름은 lib에 없어 `0 filtered out`, `tests/explorer-delete.rs`는 실행하지 않음). 다른 lane(fix-desktop-10)이 같은 기기에서 동시에 빌드·검사 중이었습니다(load average 7~8). 출력은 파일로 받아 panic 메시지를 잘림 없이 읽었습니다.

코드 상태: 실행 1·2는 앞 묶음(restore) 변경만 있는 코드(1384개), 실행 3은 3.1절 reload 수정을 더한 코드(1384개), 실행 4·5는 새 검사 2개를 더한 코드(1386개, 임시 코드 없음), 그 뒤 2.1절 (a)(b)를 더한 최종 코드의 실행은 6절입니다.

| 실행 | threads | 결과 | 실패 검사와 메시지 |
| --- | --- | --- | --- |
| 1 | 4 | `test result: ok. 1384 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 268.15s` | 없음 |
| 2 | 4 | `test result: ok. 1384 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 277.71s` | 없음 |
| 3 | 4 | `test result: ok. 1384 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 258.89s` | 없음 |
| 4 | 16 | `test result: FAILED. 1372 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 222.94s` | `typescript_tests` 13(이름만, 메인 채택 결정: `실제_app_js_파일은_javascript_서비스로_문서_포맷과_f2_rename을_공급한다`, `…js_파일은_javascript_서비스의_문법으로_진단하고_tsx는…`, `…js_파일은_javascript_서비스로_hover_완성_정의_참조와_메뉴_포맷을…`, `…ts_large_등급_문서는…`, `…ts_본문_메뉴는…`, `…ts_f2_rename은…`, `…ts_빠른수정은…`, `…ts_섞인_줄바꿈_문서의…`, `…ts_정의_참조_peek_완성과…`, `…ts_파일은_외부서버없이_문서_선택_입력…`, `…ts_파일은_외부서버없이_syntax_진단을…`, `…ts_파일은_외부서버없이_완성_세부_hover…`, `…vtsls_세션이…`). 새로 보인 것 1: `open_and_go_tests::실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다` → `panicked at src/domains/../application-open-and-go-tests.rs:233:13: mutation lock after open: Elapsed(()); pending_replies=Some(2)`(2.1절) |
| 5 | 16 | `test result: FAILED. 1372 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 243.95s`(load average 28~35) | `typescript_tests` 13(이름만, 실행 4와 같은 13개). 새 검사 `open_and_go_tests::실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_…` → `panicked at src/domains/../application-open-and-go-tests.rs:233:13: mutation lock after open: Elapsed(()); pending_replies=Some(2)`(실행 4와 같은 공용 helper·메시지, 2.1절) |

이 묶음 대상 검사(설정 plugins, JSON peek, 보조 창 task runner, 보조 창 reload, revert, code_actions·context_menu peek 두 검사)는 실행 1~5와 6.2절의 실행 6~8에서 한 번도 실패하지 않았습니다. `minimap_tests`, `editor_typescript::tests` 작업 스레드, `shell_layout_tests` 분할선 끌기(메인 채택 결정으로 다루지 않음)도 이번 실행들에서는 실패하지 않았습니다.

### 2.1 새로 보인 실패: 열고 이동 검사의 잠금 대기(검사 결함, 고침)

- 관찰: 실행 4에서 기존 검사 `실제_정의_이동은_열기_앞뒤에_…`(열기 뒤·응답 앞 반복), 실행 5에서 이 묶음의 새 검사 (2)가 공용 helper `activate_after_open`에서 `mutation lock after open: Elapsed(()); pending_replies=Some(2)`. 실행 6(아래 (a)(b)만 더한 코드)에서 새 검사 (2)가 `application-open-and-go-tests.rs:796:5: assertion failed: has_focus(context, source)`. 단독 30회 시도(4-thread, 실행 6과 동시, 25회째에 멈춤)에서 기존 검사 `실제_정의_이동은_응답_적용_전에_대상_탭이_닫히면_…`가 1회 `:101:5: phase=destination closed`. 모두 `settle_without_frames`의 파일 관찰 없음 전제를 통과한 뒤라 잠금을 쥔 것은 파일 관찰이 아닙니다.
- 진단 중 넣은 것: (a) `activate_after_open` 실패 메시지에 `loading`·파일 관찰·task 수(최종 코드에 남김, 대기 조건·시간 그대로). (b) 새 검사 (2)의 두 번째 활성화(응답 소비 뒤 사용자가 대상 탭을 다시 엶)는 순서 주입이 아니라 프레임을 멈출 이유가 없어 `acquire_mutation` + `activate_holding_lock`으로 바꿈(최종 코드에 남김).
- 원인(결정적 재현): "definition open submitted" 대기는 logic → paint → 조건 확인 순서입니다. 열기는 logic(`consume_location_model` → `begin_open`)에서 제출되고 UI 스냅샷은 host가 쓴 layout을 controller 작업이 곧 다시 읽어 싣므로(바로 보는 것은 아님, 10.1절에서 정정), 같은 반복의 paint 전에 host 열기가 끝나면 그 paint가 대상 탭을 그려 문서 적재(`OpenDocument`)를 제출합니다. 응답 소비 전이라 조건은 참으로 남아 대기가 끝나고, 프레임을 멈춘 동안 적재 응답 `PreparedDocument`가 잠금을 쥡니다(`native/taide-native-ui/src/document_admission.rs` 11~17행). 임시 검사(지움): 프레임 없이 host 열기 완료를 기다린 뒤 logic 없이 paint 한 번 → `DIAG after one paint without logic: loading=1 snapshot_has_destination=true`, 이어 `activate_after_open` → `panicked at src/domains/../application-open-and-go-tests.rs:233:13: mutation lock after open: Elapsed(()); pending_replies=Some(3); loading=1; pending_observations={}; observing={}; tasks=11`(`test result: FAILED. 0 passed; 1 failed; … 1386 filtered out; finished in 10.77s`). 실행 4·5와 같은 줄·메시지입니다. 잠금 순서가 반대로 풀리면 대상 탭이 그려진 프레임에 원본 본문이 빠져 egui가 원본 포커스를 놓고(실행 6의 포커스 단언은 이 경로 또는 10.1절의 셸 스냅샷 지연으로 설명되며 어느 쪽인지는 실측하지 않음), paint만 도는 탭 닫기 대기는 host 닫기가 잠금을 못 얻습니다(반복의 `destination closed`).
- 수정(검사 파일만): 새 helper `wait_before_paint`(logic 뒤 조건을 보고 참이면 그 뒤 paint 없이 돌아옴)로 "definition open submitted" 대기 네 곳을 바꿨습니다. 처음 시도한 "logic만 도는 대기"는 F12 뒤 정의 요청에 paint가 필요해 네 검사 모두 `phase=definition open submitted`로 실패했습니다(`test result: FAILED. 5 passed; 4 failed; … finished in 23.20s`). `settle_without_frames` 전제 단언에 "문서 적재 없음"을 더해, 같은 순서가 다시 생기면 원인 메시지로 바로 실패하게 했습니다. 고친 뒤 `cargo test --quiet … --lib -- open_and_go_tests --test-threads=2` → `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1377 filtered out; finished in 3.57s`. 반복·전체 실행은 6절.
- 원인 문서: `docs/bug/2026-12-15-native-app-test-flake-open-and-go-paint-after-open.md`. 앞 묶음의 시작 복원 근원 수정과는 별개의 원인이며, fix-desktop-4 navigation QA 11절의 수정(관찰 정착·프레임을 돌리는 잠금 획득)이 닫지 못한 남은 경합입니다.

## 3. 항목별 진단

### 3.1 f9-aux-reload-toast (검사 결함, fixed)

- 실패 지점: `application-commands-tests.rs` 866행(지금 874행) `the main window toaster is another window's`, `left: []`(fix-desktop-4 overload 16-thread 실행 A·C, exit 16-thread 실행 2).
- 무엇을 기다리다 실패했나: 검사는 메인 창·보조 창 toaster에 toast를 하나씩 넣고(`Instant::now()`), `settle`, 보조 창 팔레트 열기·명령 고르기 대기(`run_auxiliary_palette` 안 `auxiliary_until` 둘), reload 대기를 지난 뒤 메인 창 toast가 남았는지 단언합니다. toast는 `LIFETIME` 4,000 ms 뒤 닫히고 수명은 `hidden || expanded || interacting`일 때만 멈춥니다(`native/taide-native-ui/src/toast.rs` 20·627~660·818행). 메인 창 toaster는 logic(`application.rs` 1041~1044행), 보조 창 toaster는 그 창 pass(`domains/shell.rs` 1461~1466·1633행)에서 실제 시계로 줄어듭니다. 같은 시간 의존은 보조 창 쪽에도 있어, 보조 창 toast가 수명으로 닫히면 "reload가 그 창 toaster를 비운다" 단언이 reload와 무관하게 참이 됩니다.
- 결정적 재현(임시 주입, 지움): 보조 창 toast 확인 직후 `std::thread::sleep(4300 ms)`. 고치기 전 `cargo test … --lib -- 실제_app_보조_창_window_reload는 --test-threads=2 --nocapture` → `panicked at src/domains/../application-commands-tests.rs:867:5: assertion left == right failed: the main window toaster is another window's left: [] right: ["synthetic failure before reload"]`, `test result: FAILED. 0 passed; 2 failed; …`(같은 실행의 다른 실패는 3.7절 임시 검사). 부하 실패와 같은 단언·값입니다.
- 수정(fix-desktop-4가 팔레트 panic 검사에 쓴 방법을 두 창에 각각): toast를 넣은 직후 보조 창 입력(`RoutedEvents`)과 메인 창 입력에 같은 프레임으로 Alt+T(sonner 단축키, `toast.rs` 767~775행)를 보내 두 toaster를 펼칩니다. 보조 창 toaster는 그 창 pass에서, 메인 창 toaster는 다음 logic에서 펼침을 읽고(`settle`이 네 프레임) 수명을 멈춥니다. reload는 보조 창 `layer.clear()`(`domains/commands.rs` 332~336행)로 펼침과 항목을 함께 지우므로 이후 단언은 reload의 효과만 봅니다.
- 고친 뒤 같은 주입: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 5.97s`(고친 검사 + 3.7절 임시 검사). 주입은 지웠습니다.
- 원본 근거: sonner는 펼친 동안(hover·focus·Alt+T) 타이머를 멈춥니다. 제품 동작을 바꾸지 않았으므로 원본과 다른 점이 없습니다.
- 원인 문서: `docs/bug/2026-12-15-native-app-test-flake-aux-reload-toast-lifetime.md`

### 3.2 f9-navigation-debt (App 검사 추가, 제품 결함 없음)

navigation QA 10절의 두 부채를 `application-open-and-go-tests.rs`에 실제 App 검사로 다뤘습니다. 검사 (1)은 이 묶음 실행에서 부하에서도 실패하지 않았습니다. 검사 (2)는 처음 제출 때 16-thread에서 원본 포커스 단언이 실패한 채 남아 있었고(6.3절), 리뷰 반영에서 원인(셸 스냅샷 지연)을 실측·결정적으로 재현해 고쳤습니다(10절). 두 검사 모두 fixture 직후 `quiesce_file_observations`를 부르고, 잠금은 `acquire_mutation`(프레임을 돌리며 획득)으로 얻습니다.

(1) F8 다른 파일 문제 이동(`MarkerOpened`) 순서 주입: `실제_f8의_다른_파일_문제_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭에_문제를_보인다`

- fixture: LSP mock `--native-code-actions`는 didOpen마다 `"synthetic action diagnostic"`(1행 4~10열, UTF-16)을 publish합니다(`examples/native-lsp-mock.rs` 1842~1855행). 원본 문서와 같은 줄의 `peek.rs`를 실제 host 명령 `OpenProblem`으로 같은 pane에 열어 진단을 받게 한 뒤(대기 조건: `lsp_diagnostics.problems`에 peek.rs 문서가 있음), 잠금 아래 활성화 변이로 원본 탭으로 돌아갑니다.
- 진입: 원본 본문 끝에 커서를 두고 실제 F8 키(`monaco.editor.action.marker.nextInFiles`, 기본 F8) → `editor_problems::Provider::execute` → `Command::OpenMarker` → host `open_marker` → `Reply::MarkerOpened` → `document_reply_is_current`·`State::opened`.
- 순서: 열기 앞(잠금을 쥔 채 F8, 같은 잠금 아래 원본 탭 활성화 변이 뒤 놓음), 열기 뒤·응답 앞(프레임 없이 host가 peek.rs 탭을 활성화할 때까지 기다린 뒤 그 탭 활성화 변이). 둘 다 응답 뒤 peek.rs 탭이 활성이고 커서가 문제 시작(byte 12)이며, 그 view에서 문제 위젯(`Provider::current`)이 보이고 toast 변화가 없음을 단언합니다.
- 판정 근거: navigation QA 3절 표의 `MarkerOpened` 행(무관한 layout 변화는 적용을 막지 않음)과 같은 동작을 실제 App 경로로 확인했습니다.

(2) 열기 요청 뒤 사용자가 다른 탭으로 옮긴 다음 응답이 오는 경우: `실제_정의_이동의_응답_전에_사용자가_원본_탭으로_옮기면_탭과_포커스를_그대로_두고_대상_탭을_다시_열면_정의로_이동한다`

- 원본(navigation QA 2절 표): 열기 응답은 돌려받은 layout에서 연 탭을 찾아 `revealInTab`으로 탭 id에 5초 대기를 겁니다. 캐시보다 오래된 revision이면 캐시를 덮어쓰지 않아(`applyFreshLayout`) 사용자가 고른 탭이 그대로이고, reveal은 그 탭 편집기가 다시 mount될 때(5초 안) 커서를 옮기고 `focus()`합니다. 탭을 되돌리거나 그 사이 포커스를 가져가지 않습니다.
- native 코드 대조: `Reply::SymbolLocationOpened`(`domains/editor.rs` 911~957행)는 `reply_is_current` 뒤 `controller.apply_layouts`(오래된 revision이면 건너뜀), `reveals.queue`(탭 id, `REVEAL_TTL` 5초, `editor_reveal.rs` 84~128행), `queue_navigation`(탭 id, `NAVIGATION_TTL` 5초)을 하고, 이동과 포커스는 그 탭이 그려질 때(`domains/editor.rs` 6944~6968행) 적용합니다. 원본과 같은 모양입니다.
- 검사: F12로 다른 파일 정의 열기 → 프레임 없이 host 열기 완료 대기 → 잠금 아래 원본 탭 활성화(사용자가 원본 탭으로 돌아감) → 응답 소비(원본 session이 닫힐 때까지 프레임). 단언: 원본 탭이 활성 그대로, 원본 커서 그대로(0), 원본 본문이 키보드 포커스 유지, 대상 탭은 남아 있고 아직 이동하지 않음, toast 변화 없음. 이어서 대상 탭을 다시 활성화하면 정의 위치(byte 12)로 이동하고 대상 본문이 포커스를 받음.
- 결과: 두 검사 모두 처음 실행부터 통과했습니다(native가 원본과 같은 동작이라 제품 결함 없음, 실패 검사 → 제품 수정 단계는 해당 없음). `cargo test … --lib -- open_and_go_tests … --test-threads=2` → 새 검사 2개를 포함한 `open_and_go_tests` 9개 통과(같은 실행의 기록은 5절). 이후 16-thread 수집에서 (2)가 같은 파일 공용 대기의 검사 결함으로 실패해 2.1절에서 고쳤고, 그 과정에서 (2)의 "definition open submitted" 대기를 `wait_before_paint`로, 대상 탭을 다시 여는 단계를 프레임을 돌리는 잠금 획득(`acquire_mutation`)으로 바꿨습니다. 리뷰 반영(10절)에서 원본 탭 활성화 뒤 프레임 없이 셸 스냅샷을 기다리는 단계를 더했습니다. 단언은 바꾸지 않았습니다.

### 3.3 f9-aux-task-runner (deferred)

- 실패 지점: `application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`(sweep 수집 실행 7, overload 16-thread 실행 A, exit 16-thread 실행 3). 기다린 것: 보조 창에 Cmd+Shift+P를 보낸 뒤 `palette.is_open() && has_input_focus`.
- 배제한 가설(결정적 주입, 임시 검사 지움): fix-desktop-8의 보조 창 검색 검사와 같은 "늦게 열린 편집기의 첫 포커스가 입력을 가져감". 실행 첫 프레임 전에 mutation 잠금을 잡아 보조 창 문서 열기를 멈춘 채 탭 이름이 보일 때까지 진행하고, 잠금을 놓은 뒤 문서 적재 응답이 잠금을 쥘 때까지(프레임 없이) 기다린 다음 Cmd+Shift+P를 보냈습니다. 출력: `frame 0: open=true focus=false overlay_is_aux=true aux_document=false`, `frame 1: open=true focus=true …`, `frame 2: … aux_document=true focused_editor=Some(..)` 이후 `focus=true` 유지, 검사 통과. 편집기 첫 포커스가 팔레트가 열린 직후에 와도 팔레트 입력은 매 프레임 포커스를 다시 요청해(`taide-native-ui/src/command-palette.rs` 771~773행) 유지되므로 이 가설은 실패를 설명하지 못합니다. 같은 출력에서 `overlay_viewport`는 보조 창이었습니다.
- 남은 가설: sweep 4.8절 (1) 팔레트가 열릴 때 `overlay_viewport`(`domains/shell.rs` 1552~1580행)가 보조 창이 아닌 경우. 이 검사 경로에서 보조 창 pass는 `RawInput::default()`(`focused: true`, `vendor/egui-input/src/data/input/raw_input.rs` 106행)라 메인 창이 `focused: false`인 한 보조 창이 선택되므로, 이것이 일어날 조건은 찾지 못했습니다. (2) Cmd+Shift+P가 든 보조 창 pass가 진행하지 않아 키가 버려짐: 확인하지 않았습니다.
- 다음에 볼 곳: 다시 실패하면 phase 메시지에 `overlay_viewport`·`palette.is_open()`·`has_input_focus`·보조 창 pass의 `proceeded`를 함께 찍는 진단(sweep 4.8절과 같음).

### 3.4 f9-json-peek (deferred)

- 실패 지점: `application-json-tests.rs:1897:5`(앞 묶음이 위쪽에 한 줄을 더해 지금 1898행) `actual peek hover must display the current JSON diagnostic`. 그린 글자는 peek 본문 1~18줄, peek 머리글, 상태 표시줄뿐이었습니다(sweep 4.7절).
- 새로 본 모양: 이 검사의 setup은 peek.rs(확장자 `.rs`)를 `store.open_file`로 `language_id: "json"`, `read_only`를 넣어 엽니다(`application-json-tests.rs` 1750~1771행). store에만 쓴 metadata라 원인 유형 (마)의 모양입니다.
- 주입(임시, 지움): 진단 대기 직후 peek 문서 관찰을 줄 세워(`pending_file_observations`에 넣음) 관찰 응답이 잠금을 쥘 때까지 기다린 뒤 logic+paint 한 번(대기 마지막 프레임에서 적용된 것과 같은 순서). 결과: `language=rust read_only=false`로 되돌아가고 진단 marker 응답은 남은 채 툴팁에 메시지가 없어 같은 줄에서 실패했습니다. 다만 그린 글자 맨 앞에 rust hover의 `Loading...`가 있어 수집 실패의 그린 글자(툴팁 없음)와 다릅니다.
- 이 경로가 실제로 생기는지 코드로 확인: (a) 늦은 재검사·감시자 관찰은 `queue_project_observations`(`domains/editor.rs` 5604~5619행)가 `self.files`만 줄 세우는데, 주입 시점에 `application.files.contains_key(peek.rs)`가 거짓이었습니다(같은 임시 출력 `DIAG peek in files: false`). `pending_file_observations`에 넣는 곳은 이 함수 하나뿐입니다. (b) peek 모델 응답 `PeekModels`는 이미 store에 있는 문서를 그대로 둡니다(`peek-models.rs` 43~52행 `admit`). 그래서 이 검사에서 peek.rs의 metadata를 되돌리는 실제 경로가 없어 (마) 가설은 배제했습니다. 앞 묶음의 근원 수정과도 무관합니다.
- 남은 가설: sweep 4.7절의 "한 layer에 툴팁 하나"(vendor `containers/tooltip.rs` 318~332행), 그리고 egui가 popup이 열린 동안 hover 툴팁을 보이지 않는 경로. 둘 다 확인하지 않았습니다.
- 다음에 볼 곳: 다시 실패하면 마지막 대기 프레임의 `prev_pass` layer `widget_with_tooltip`, 열린 popup id, marker `hovered()`를 실패 메시지에 넣어 수집.

### 3.5 f9-plugins (deferred)

- 실패 지점: sweep 수집 실행 6 한 번(`Scene::until` 대기 초과, phase 이름 잘림). 그린 글자에 `Zipped Plugin` 행과 그 행 바로 아래 `Uninstall` 툴팁 하나만 있고 대화상자 글자가 없었습니다.
- 코드로 좁힌 것: 검사는 "reloaded" 뒤 한 프레임(`scene.step`) 출력에서 `Zipped Plugin` 행에 가장 가까운 휴지통 노드를 골라 누르고 "uninstall dialog"를 기다립니다(`application-settings-plugins-tests.rs` 206~233행). 휴지통 툴팁이 그 행 아래에 있었다는 것은 포인터가 휴지통 위에 있었다는 뜻이고 대화상자가 없으므로, 남은 phase는 "uninstall dialog"(누름이 버려짐)가 유력합니다. 누름이 버려지는 이미 알려진 모양은 원인 유형 (바)(앞쪽 위젯 수가 바뀌어 뒤 위젯 id 이동)이며, 같은 화면의 Plugins 버튼 줄은 fix-desktop-flaky가 같은 유형으로 고쳤습니다(`docs/bug/2026-12-14-native-app-test-flake-plugin-list-widget-id.md`). 목록 행 안 휴지통 id가 늦은 `Reply::Plugins`로 바뀌는지는 확인하지 않았습니다.
- 경계: 휴지통 버튼과 목록은 UI crate(`native/taide-native-ui/src/settings-sections-view.rs`)에 있어 이 lane이 고칠 수 없습니다(lane 경계). 원인이 그쪽으로 확정되면 UI crate 담당 lane이 고칩니다.
- 수집 실행에서 이 검사는 재발하지 않았습니다(2절).
- 다음에 볼 곳: 늦은 `Reply::Plugins`를 누름 프레임에 도착시키는 주입(sweep 4.6절)과, 휴지통 노드를 읽은 프레임과 누른 프레임의 휴지통 egui id 비교.

### 3.6 f9-revert-reverted (deferred)

- 대상: `claude_history_tests::실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다`의 `phase=reverted`(exit QA 2.2절 4번 경합 재현 2/2, `application-git-base-tests.rs:149:9`).
- 코드로 본 단계: "cursor hunk button" 대기가 접근성 이름 `Revert Block` 버튼을 찾은 출력에서 버튼 중심을 읽고 다음 프레임에 누릅니다. 버튼은 `ui.interact(button, gutter.id.with(("item", index)), Sense::click())`(`taide-native-ui/src/diff-view.rs` 2662~2714행)이고 누르면 `revert_edits`를 돌려줍니다. 누름이 버려지려면 두 프레임 사이 `revert_items` 순서가 바뀌어 id(`index`)가 이동하거나(유형 바), hover 불투명도가 0이 되어 그 항목을 건너뛰어야(같은 파일 2648~2669행) 합니다. 이 검사에서 그 변화를 만드는 경로는 찾지 못했습니다.
- 재현 시도: 수집 실행 5회(2절)와 단독 반복(5절)에서 이 검사는 모두 통과했습니다. fix-desktop-4의 경합 재현(spin 스레드 16개, exit QA 9절)도 이미 재현되지 않았습니다.
- 다음에 볼 곳: exit QA 9절과 같음(버튼 rect를 읽은 프레임과 누름 프레임 사이 `revert_items` 변화, 되돌림 편집이 수정 쪽 문서에 닿는 경로). 다시 실패하면 그 두 프레임의 `items`와 `pressed`를 메시지에 넣습니다.

### 3.7 f9-peek-load (deferred)

overload QA 6.3절 실행 1에서 한 번씩 실패하고 단독 통과한 두 검사입니다.

- `code_actions_tests::실제_app의_다른_uri_참조_명령은_원본_파일과_utf16_위치에_peek를_옮긴다`(`application-code-actions-tests.rs:78:5: phase=navigation-file; tasks=7; request=None; …`): `opened_navigation`은 logic만 도는 대기로 host 쪽 `services.state.layouts`에 peek.rs 탭이 생기기를 기다린 뒤 paint 한 번, 다시 logic만 도는 대기로 `files`에 peek.rs가 생기기를 기다립니다(같은 파일 326~369행). 문서 적재 요청은 paint(`show_window`의 `load_files`, `application.rs` 1694·1975·2166행)에서 만들어지므로 "host 상태는 바뀌었지만 응답을 소비하기 전의 낡은 스냅샷으로 paint 한 번 → 이후 logic만으로는 적재가 시작되지 않음"을 가설로 세웠습니다. 강제 순서 임시 검사(지움): 잠금을 쥔 채 코드 작업을 고르고 열기가 제출되기를 기다린 뒤 잠금을 놓고, 프레임 없이 host가 탭을 쓸 때까지 기다려(`pending_replies=Some(1)`, UI 스냅샷에 탭 없음) paint 한 번 뒤 원래 대기 → 통과. logic만으로도 응답 소비 뒤 적재가 진행되므로 이 가설은 틀렸습니다. 실패 메시지의 나머지(`documents=…; loading=…`)가 남아 있지 않아 더 좁히지 못했습니다.
- `context_menu_tests::실제_터미널_실행의_추가_peek와_보조창은_원래_본문과_pane을_보존한다`(`application-context-menu-tests.rs:1061:13`, 지금 1063~1069행 `editor_locations.current(owner).is_none()`): 대기 조건은 터미널 글자(host layout과 PTY 내용)이고, peek 닫힘은 paint의 `retain_active`가 UI 스냅샷에서 owner 탭이 가려졌는지로 정합니다(`domains/editor.rs` 6019~6021행, `editor-locations.rs` 416~470행). 터미널은 owner pane에 열리고(`editor-context-menu.rs` 90~116행) 응답 `EditorTerminalTarget`은 layout을 싣지 않으므로(`domains/editor.rs` 1067~1075행), 쓰기·PTY 반향이 UI 스냅샷의 layout 갱신보다 먼저 끝나면 대기가 끝난 순간 peek이 아직 열려 있을 수 있다는 가설입니다. 결정적 재현은 하지 않았습니다.
- 수집 실행에서 두 검사는 재발하지 않았습니다(2절).
- 다음에 볼 곳: code_actions는 실패 메시지 전체(`loading`, `documents`)와 그 순간 UI 스냅샷의 탭 유무. context_menu는 대기가 끝난 프레임의 UI 스냅샷 활성 탭과 `current(owner)`를 함께 찍고, 맞으면 대기 조건을 "UI 스냅샷에서 터미널 탭이 활성"까지 넓히는 수정(검사)입니다.

## 4. 원본과 다르게 둔 점

- 없음. 제품 코드를 바꾸지 않았습니다. 3.2절 (2)의 동작(응답 전에 사용자가 다른 탭으로 옮기면 탭을 되돌리지 않고 포커스를 가져가지 않으며, 연 탭이 5초 안에 다시 보이면 이동과 포커스)은 원본 `revealInTab`·`applyFreshLayout`과 같음을 코드 대조와 새 App 검사로 확인했습니다.

## 5. 실패 검사 → 통과 기록과 새 검사 실행

| 실행 | 명령(공통 꼬리 `--locked --offline --target-dir <lane target>` 생략) | 결과 |
| --- | --- | --- |
| reload 고치기 전(4,300 ms 주입) | `cargo test --quiet --manifest-path <앱> --lib --no-fail-fast -- 실제_app_보조_창_window_reload는 diag_navigation_file_after_stale_paint --test-threads=2 --nocapture` | `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 20.72s`. reload는 3.1절 메시지, 임시 code_actions 검사는 첫 형태(잠금 없이 host 탭 대기)가 host 진행 전 대기라 `DIAG host tab without frames: false`로 재현이 성립하지 않아 잠금을 쓰는 형태로 고침 |
| reload 고친 뒤(같은 주입), code_actions 강제 순서 | 같은 명령 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1383 filtered out; finished in 5.97s`(`DIAG host tab without frames: true; pending_replies=Some(1); ui_snapshot_has_tab=false` 뒤 원래 대기 통과, 3.7절) |
| 새 검사·임시 진단 | `cargo test --quiet … --lib --no-fail-fast -- open_and_go_tests actual_app의_json_peek는_현재_문서_구조와 diag_aux_palette_with_late_document 실제_app_보조_창_window_reload는 --test-threads=2 --nocapture` | `test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 1375 filtered out; finished in 5.99s`. 통과 11: `open_and_go_tests` 9(새 검사 2 포함), reload 1, 임시 보조 창 팔레트 검사 1(3.3절). 실패 1은 JSON peek 임시 주입(3.4절, `src/application-json-tests.rs:1930:5`, 주입 32줄만큼 밀림) |

임시 검사·주입은 모두 지웠습니다(7절).

## 6. 단독 반복과 고친 뒤 앱 lib 전체

### 6.1 단독 반복(이 lane 예외 2번)

| 반복 | 명령 | 결과 |
| --- | --- | --- |
| 고친 검사·새 검사, 2.1절 수정 전 코드 | `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> open_and_go_tests 30 4 실제_app_보조_창_window_reload는` | `summary: 30 ok, 0 failed`(매회 `10 passed`, 2.48~2.97초). 16-thread 실행 5와 동시 |
| 같은 필터, 2.1절 (a)(b)만 더한 코드 | 같은 명령 | 25회째에 멈춤(진단 검사를 넣으려 소스를 바꾸기 전에 멈춤). 24 ok, 1 failed: 3회째 `실제_정의_이동은_응답_적용_전에_대상_탭이_닫히면_…` `:101:5: phase=destination closed`(2.1절 원인). 16-thread 실행 6과 동시 |
| 최종 코드 | 같은 명령 | `summary: 30 ok, 0 failed, filter=open_and_go_tests, test-threads=4`(매회 `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1376 filtered out`, 2.48~3.40초). 16-thread 실행 7과 동시(load average 20~26) |
| deferred 대상 재현 시도(최종 전 코드, 검사 내용은 최종과 같음) | `bash … 실제_plugins_section은_목록_zip_설치 10 4 actual_app의_json_peek는_현재_문서_구조와 실제_app_보조창_task_runner는 실제_app_claude_diff_revert_block은 실제_app의_다른_uri_참조_명령은 실제_터미널_실행의_추가_peek와_보조창은` | `summary: 10 ok, 0 failed`(매회 `6 passed`, 3.99~4.23초, load average 28~30) |

| deferred 대상 재현 시도(최종 코드) | 같은 필터, `10 6` | `summary: 10 ok, 0 failed, filter=실제_plugins_section은_목록_zip_설치, test-threads=6`(매회 `6 passed`, 3.68~4.07초, 4-thread 실행 8과 동시) |
| 같은 시도 추가(최종 코드) | 같은 필터, `20 6` | `summary: 20 ok, 0 failed`(매회 `6 passed`, 3.46~4.13초, 4-thread 실행 9와 동시) |

| `open_and_go_tests` 전부 병렬(최종 코드) | `bash … open_and_go_tests 30 9` | `summary: 30 ok, 0 failed, filter=open_and_go_tests, test-threads=9`(매회 `9 passed`, 1.59~2.30초, 4-thread 실행 8과 동시) |
| `open_and_go_tests` 전부 병렬 추가(최종 코드) | `bash … open_and_go_tests 30 9` | `summary: 30 ok, 0 failed`(매회 `9 passed`, 1.55~2.17초, 4-thread 실행 9와 동시) |
| 새 검사 (2)만(최종 코드) | `bash … 실제_정의_이동의_응답_전에_사용자가 30 1` | `summary: 30 ok, 0 failed`(매회 `1 passed`, 0.48~0.68초, 4-thread 실행 9와 동시) |
| reload 검사만(최종 코드) | `bash … 실제_app_보조_창_window_reload는 30 1` | `summary: 30 ok, 0 failed`(매회 `1 passed`, 1.56~1.88초, 4-thread 실행 9와 동시) |
| 새 검사 2개만(최종 코드) | `bash … 실제_정의_이동의_응답_전에_사용자가 30 2 실제_f8의_다른_파일_문제_이동은` | `summary: 30 ok, 0 failed`(매회 `2 passed`, 0.96~1.66초, 4-thread 실행 8과 동시) |

매회 돈 10개: `open_and_go_tests` 9(새 검사 2 포함), reload 검사 1.

추가 확인(최종 코드): `cargo test --quiet … --features inspection --lib -- open_and_go_tests 실제_app_보조_창_window_reload는 --test-threads=2` → `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1385 filtered out; finished in 5.12s`(inspection 검사 수 1395). `cargo test --quiet … --test projects -- --test-threads=2` → `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s`(앞 묶음의 `projects.rs` 변경을 지나는 통합 검사).

### 6.2 고친 뒤 앱 lib 전체(저우선순위)

명령은 2절과 같습니다. 검사 수 1386개(기본 feature).

| 실행 | threads | 코드 | 결과 | 실패 검사와 메시지 |
| --- | --- | --- | --- | --- |
| 6 | 16 | 2.1절 (a)(b)만 더함(`wait_before_paint` 전) | `test result: FAILED. 1372 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 227.60s` | `typescript_tests` 13(이름만). 새 검사 (2) `:796:5: assertion failed: has_focus(context, source)` |
| 7 | 16 | 최종 | `test result: FAILED. 1372 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 214.04s`(최종 30회 반복과 동시, load average 16~29) | `typescript_tests` 13(이름만). 새 검사 (2) `src/domains/../application-open-and-go-tests.rs:820:5: assertion failed: has_focus(context, source)`(6.3절) |
| 8 | 4 | 최종 | `test result: ok. 1386 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 281.88s` | 없음. 60초 넘게 도는 검사 경고 없음 |
| 9 | 4 | 최종 | `test result: ok. 1386 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 281.49s` | 없음. 60초 경고 없음 |
| 10 | 4 | 최종 | `test result: ok. 1386 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 220.57s` | 없음. 60초 경고 없음 |

정리: 최종 코드의 4-thread 세 번은 모두 실패 0입니다. 16-thread 한 번(실행 7)은 `typescript_tests` 13(메인 채택 결정)과 새 검사 (2)의 포커스 단언(6.3절, 처음 제출 때 unresolved, 리뷰 반영 10절에서 원인 확정·수정) 하나가 실패했습니다.

### 6.3 남은 실패: 새 검사 (2)의 원본 포커스 단언(처음 제출 때 unresolved, 리뷰 반영 10절에서 원인 확정·수정)

아래는 처음 제출 때의 기록입니다. 가설 (1)의 "한 프레임에 원본 본문이 그려지지 않아 egui가 포커스를 놓고 되찾지 못함"은 실측과 맞는 메커니즘이었고(실패 때 `editor_focused`가 원본 (pane, tab) 그대로, egui 포커스 없음), 그 프레임이 생긴 원인은 셸 스냅샷 지연이었습니다(10.1절). 가설 (2)(다른 위젯이 포커스를 가져감)는 해당하지 않았습니다(egui 포커스가 어떤 위젯에도 없음).

- 실행 6·7(16-thread)에서 새 검사 (2)가 "응답 소비 뒤 원본 본문이 키보드 포커스를 유지한다" 단언에서 실패했습니다. 실행 7은 2.1절 수정(제출 뒤 paint 없음, 전제 단언에 문서 적재 없음)을 담은 최종 코드이고, 그 전제 단언과 잠금 대기는 통과했으므로 2.1절의 대상 문서 적재 경로는 아닙니다. 단독 30회(6.1절)와 4-thread에서는 실패하지 않았습니다.
- 확인한 것: 응답 처리(`domains/editor.rs` 911~957행)는 `apply_layouts`(오래된 revision이라 건너뜀), `reveals.queue`, `queue_navigation`, `editor_locations.close(source)`만 하고 포커스를 요청하지 않습니다. 이동과 포커스는 대상 탭이 그려질 때만 적용됩니다(6944~6968행). 응답 앞에 프레임을 멈춘 동안 UI는 대상 탭을 그리지 않았습니다(전제 단언).
- 남은 가설(확인하지 않음): (1) 응답 소비 대기 중 어느 한 프레임에 원본 본문이 그려지지 않아 egui가 포커스를 놓고, 편집기 첫 포커스 규칙(`domains/editor.rs` 6840~6844행, 이미 포커스한 (pane, tab)이면 다시 요청하지 않음) 때문에 되찾지 못함. (2) 다른 위젯(toast, 탭 줄 등)이 포커스를 가져감.
- 같은 검사는 단독 30회(1 thread), 새 검사 둘 30회, `open_and_go_tests` 9개 병렬 30회 두 번(모두 4-thread 전체 실행과 동시)에서 실패하지 않았습니다(6.1절).
- 단언은 원본 동작(응답이 포커스를 가져가지 않음)을 지키는 것이므로 약하게 하거나 지우지 않았습니다. 그래서 처음 제출 때 f9-navigation-debt는 partial이었습니다(리뷰 반영 10절에서 원인을 닫고 fixed).
- 다음에 볼 곳: 실패 때 `memory.focused()`의 id, 대기 중 각 프레임에서 원본 본문 response가 있었는지, `editor_state.focused`를 메시지에 넣어 수집.

## 7. 정적 검사와 임시 코드

- `cargo clippy --quiet --manifest-path <앱> --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`(기본 feature, 최종 코드): 종료 0, 출력에 `taide-native-app/src` 진단과 `error` 줄 0건(남은 경고는 vendor crate 빌드 경고).
- 같은 명령 `--features inspection`(최종 코드): 종료 0, 같은 기준 0건.
- `cargo fmt --manifest-path <앱> -- --check`: 중간에 새 검사와 reload 수정의 줄바꿈이 걸려 `cargo fmt`로 맞췄고, 최종 코드에서 종료 0·출력 없음. `git diff --check` 출력 없음.
- 임시 코드: 임시 검사 `diag_navigation_file_after_stale_paint`(code_actions), `diag_aux_palette_with_late_document`(terminal_agent), `diag_paint_after_open_before_reply`(open_and_go), JSON peek 주입 32줄, reload 4,300 ms 주입을 지웠습니다. `git diff -G "DIAG|diag_|eprintln!|thread::sleep" --stat` 출력 없음. `application-code-actions-tests.rs`·`application-json-tests.rs`는 앞 묶음 변경(각 1·2줄)만 남고 `application-terminal-agent-tests.rs`는 diff에 없습니다.
- 새 코드 주석·`#[allow]`·`#[ignore]`·sleep·deadline 변경·재시도 없음. 바꾼 대기는 "조건을 확인하는 시점"(logic 뒤, paint 앞)이고 조건·시간은 그대로입니다.
- UI crate·taide-model·Cargo 파일 변경 없음이라 UI 전체 검사와 wasm check는 해당 없습니다. 사용자 문구를 더하지 않아 `string_audit`도 해당 없습니다.

## 8. 사용자 실기 항목

- 느린 기기에서 F12로 다른 파일 정의를 연 직후(탭이 바뀌기 전에) 원래 탭을 누름: 원래 탭과 커서·키보드 포커스가 그대로여야 하고, 5초 안에 열린 대상 탭을 누르면 정의 줄로 이동하며 그 편집기가 포커스를 받아야 합니다(3.2절 (2), 원본과 같음).
- 다른 파일에 문제가 있는 상태에서 파일 끝의 커서로 F8: 그 파일 탭이 열리고 문제 위치와 문제 위젯이 보여야 합니다. 누르자마자 탭을 눌러도 같아야 합니다(3.2절 (1)).
- 보조 창을 연 상태에서 두 창에 오류 알림이 있을 때 보조 창에서 Window: Reload를 실행: 보조 창 알림만 사라지고 메인 창 알림과 메인 창 오류 화면은 남아야 합니다(제품 동작은 바꾸지 않음, 3.1절).

## 9. 테스트 부채

- f9-aux-task-runner, f9-json-peek, f9-plugins, f9-revert-reverted, f9-peek-load(두 검사): 원인 미확정. 재현 조건은 저우선순위 과부하(4·8·16-thread). 고치지 않은 이유는 결정적 재현 없이 대기를 바꾸면 원인을 가리는 우회가 되기 때문입니다. 남은 위험: 재시도 없는 게이트에서 같은 검사가 다시 실패할 수 있음. 실행이 필요해지는 때: 다시 실패하면 3.3~3.7절의 "다음에 볼 곳"부터.
- 3.2절 (2) 검사는 원본 탭으로 돌아간 뒤 대상 탭을 다시 열 때까지 `REVEAL_TTL`·`NAVIGATION_TTL`(5초, 실제 시계) 안이어야 합니다. 그 사이는 응답 소비 대기와 잠금 획득뿐이지만, 극단 부하에서 5초를 넘기면 이동이 버려져 실패합니다(원본과 같은 제품 TTL). 같은 TTL은 기존 open_and_go 검사들의 응답 뒤 이동 대기에도 있습니다. 실행이 필요해지는 때: 이 검사가 "definition navigation after reopening the destination"에서 실패하면 그 사이 경과 시간부터 봅니다.
- 3.2절 (1) 검사는 문서 링크·breadcrumb 검사와 달리 실제 F8 키로 들어가지만, 대상 파일은 Problems 패널 클릭 대신 같은 host 명령 `OpenProblem`으로 미리 엽니다(클릭 → 명령 경로는 기존 problems 검사).
- 새 검사 (2)의 원본 포커스 단언(6.3절): 처음 제출 때 16-thread 전체 실행 2회 실패, 원인 미확정이었던 것을 리뷰 반영에서 원인 확정·수정했습니다(10.1절). 남은 위험은 10.5절.
- `typescript_tests` 13개는 16-thread 실행마다 실패했습니다(메인 채택 결정으로 이름만, 2절).
- 수집 실행에서 보인 그 밖의 실패는 2절에 적습니다.

## 10. 리뷰 반영(2026-12-15)

리뷰의 차단 1건, 과대 판정 3건, 비차단 항목을 실제 코드·실행으로 확인해 처리했습니다. 바꾼 Rust 파일은 `application-open-and-go-tests.rs` 하나(검사 파일)이고 제품 코드·UI crate·taide-model·Cargo 파일은 바꾸지 않았습니다.

### 10.1 차단: 새 검사 (2)의 원본 포커스 단언(원인 확정, 검사 결함, 고침)

- 리뷰 판정 확인: 맞습니다. 처음 제출 코드에서 16-thread 실행 6·7이 `has_focus(context, source)`로 실패했고 원인을 확정하지 않은 채였습니다. 리뷰가 고른 (a)안(실패 메시지에 진단 값을 넣어 16-thread에서 원인 확정 → 그 원인을 닫음)으로 처리했습니다.
- 무엇을 기다리다 실패했나: 검사는 F12 → 열기 제출(프레임 멈춤) → host 열기가 대상 탭을 활성으로 쓴 것을 확인(`settle_without_frames`, host 상태만 봄) → 잠금 아래 원본 탭 활성화(`activate_after_open`, host 상태만 바꿈) → 응답 소비까지 logic+paint(`wait`) → 원본 본문 포커스 단언 순서입니다. 프레임을 다시 돌리기 전에 기다린 것은 host 상태뿐이었습니다.
- 제품 경로: UI가 그리는 layout은 host 상태가 아니라 셸 스냅샷(`ShellController::snapshot`, `native/taide-native-ui/src/controller.rs` 127~150행)입니다. controller 작업은 이벤트 알림(`publish` → `refresh.notify_one`, 30~33행)마다 `ShellSnapshot::read`(mutation 잠금을 얻은 뒤 읽음, `snapshot.rs` 22~35행)로 다시 읽어 보냅니다(87~90행). host 열기가 publish한 뒤 작업이 검사보다 먼저 잠금을 얻으면 스냅샷은 대상 탭 활성 revision에 머물고, 검사의 원본 활성화 알림을 읽기 전에 첫 프레임이 돌면 그 프레임은 대상 탭을 그리고 원본 본문을 그리지 않습니다. egui는 그려지지 않은 포커스 위젯의 포커스를 지우고(`native/vendor/egui-input/src/memory/mod.rs` 643~650행), 원본이 다시 그려져도 편집기 첫 포커스 규칙(`domains/editor.rs` 6835~6839행)에서 `editor_state.focused`가 원본 (pane, tab) 그대로라 다시 요청하지 않습니다. 작업이 대상 탭 revision도 읽기 전이면 응답 소비의 `controller.apply_layouts`(`domains/editor.rs` 926~929행)가 응답 layout을 스냅샷보다 새것으로 보고 덧씌워(`controller.rs` 152~168행, 비교 대상이 host가 아니라 스냅샷) 같은 결과가 됩니다. 원인 유형 (마)의 변형(낡은 스냅샷)입니다.
- 실패 실행에서 실측(임시 진단, 지움): 단언 메시지에 프레임 직전 셸 스냅샷의 (revision, 활성 탭), 대기 각 반복 뒤 스냅샷과 포커스, `editor_state.focused`, egui `memory.focused()`, 원본 본문 id를 넣고 16-thread 앱 lib 전체(실행 11, 아래 10.4절)를 돌렸습니다. 이 검사가 `application-open-and-go-tests.rs:931:5`에서 실패했고 메시지는 `host_revision=5 before_frames=(Some(4), Some(<대상 탭>)) frames=[((Some(5), Some(<원본 탭>)), false)] editor_focused=Some((<pane>, <원본 탭>)) memory_focused=None`입니다. 프레임 직전 스냅샷이 host보다 한 revision 뒤(대상 탭 활성)였고, 응답을 소비한 첫 반복 뒤에 스냅샷은 따라잡았지만 포커스는 이미 없었습니다. 다른 위젯이 포커스를 가져간 것이 아닙니다(`memory_focused=None`). 첫 paint가 revision 4를 읽은 것 자체는 프레임 안이라 직접 찍지 못했습니다.
- 결정적 재현(임시, 지움):
  - 임시 검사 `diag_source_focus_after_stale_ui_snapshot`: 프레임 없이 스냅샷이 대상 탭 revision을 싣기를 기다린 뒤, 잠금을 쥔 채 원본 탭을 활성화하고 잠금을 놓지 않은 채(controller 작업이 새 revision을 읽지 못함) 응답 소비까지 프레임 → `DIAG held: host_revision=5 ui=(Some(4), Some(<대상 탭>)) focus=true`, `DIAG after reply: ui=(Some(4), …) focus=false`, 잠금을 놓고 스냅샷이 원본을 실은 뒤에도 `focus=false … memory_focused=None`, `panicked at src/domains/../application-open-and-go-tests.rs:867:5: assertion failed: has_focus(context, source)`(`test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 1385 filtered out; finished in 0.83s`, 통과 1은 같은 실행의 검사 (2) 원래 형태).
  - 실제 검사 (2)에 주입: 원본 탭 활성화를 잠금을 쥔 채 하고 그 guard를 300 ms 뒤에 놓는 runtime task에 넘김(그동안 controller 작업이 새 revision을 읽지 못함). 고치기 전 `cargo test --quiet … --lib --no-fail-fast -- 실제_정의_이동의_응답_전에_사용자가 --test-threads=2` → `panicked at src/domains/../application-open-and-go-tests.rs:942:5: DIAG … host_revision=5 before_frames=(Some(4), Some(<대상 탭>)) frames=[((Some(4), Some(<대상 탭>)), false)] editor_focused=Some((<pane>, <원본 탭>)) memory_focused=None`, `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1386 filtered out; finished in 0.81s`. 실패 실행과 같은 단언·같은 `editor_focused`·`memory_focused` 모양입니다.
- 수정(검사 파일만): 원본 탭 활성화 뒤, 프레임을 돌리기 전에 셸 스냅샷이 host와 같은 revision에서 원본 탭을 활성으로 싣기를 프레임 없이 기다립니다(`settle_without_frames(… "shell snapshot after the user returned to the source tab", shell_snapshot_shows(…))`, 새 helper `shell_snapshot_shows`). 이 단계는 검사가 단언하는 경우("대상 탭이 그려지기 전에 사용자가 원본으로 돌아감")의 전제를 상태로 확정합니다. 이 뒤 첫 프레임은 원본 탭을 그리고, 응답의 layout은 스냅샷보다 오래되어 `apply_layouts`가 건너뜁니다. 대기 시간·단언·재시도·sleep은 바꾸거나 더하지 않았습니다.
- 고친 뒤 같은 주입: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1386 filtered out; finished in 0.98s`(300 ms 주입 포함). 주입·진단 코드는 모두 지웠습니다(`git diff -G "DIAG|diag_|eprintln!|thread::sleep|time::sleep|from_millis" --stat` 출력 없음).
- 원본 근거: 원본 프런트엔드도 layout을 돌려주는 응답은 캐시 revision보다 새것일 때만 쓰고(`applyFreshLayout`, `src/entities/layout/layout.query.ts` 66~71행), 다른 출처의 변경은 `layout:changed` 뒤 다시 읽어(`src/app/providers/ipc-sync-provider.tsx` 78~96행) 받는 순서대로 그립니다. host가 대상 탭을 활성으로 만든 revision이 사용자의 되돌림보다 먼저 닿으면 그 탭이 잠깐 보이는 것은 원본과 같은 동작이라 제품을 바꾸지 않았습니다.
- 원인 문서: `docs/bug/2026-12-15-native-app-test-flake-open-and-go-stale-shell-snapshot.md`. 2.1절 원인 문서(`…-paint-after-open.md`)의 "UI 스냅샷은 host가 쓴 layout을 바로 봅니다"와 포커스 단언 설명을 이 결과에 맞게 정정했습니다.
- 같은 모양의 다른 자리: 이 파일에서 host 직접 변이(`activate_after_open`·`activate_holding_lock`) 뒤 프레임을 돌리는 다른 곳을 모두 봤습니다. 열기 뒤 활성화 대상이 host가 이미 활성으로 둔 대상 탭인 곳(정의·peek·문서 링크·breadcrumb·F8의 `AfterOpen`)과 이미 활성인 원본 탭인 곳(workspace 심볼, 대상이 같은 파일)은 낡은 스냅샷도 같은 탭을 보여 결과가 같습니다. `marker_fixture`의 원본 복귀 뒤에는 F8 전에 `focus_body`로 포커스를 다시 잡습니다. 원본 포커스를 단언하는 곳은 검사 (2)뿐입니다.

### 10.2 과대 판정 정정

| 리뷰 지적 | 확인 | 고친 곳 |
| --- | --- | --- |
| restore '재현된 9개 검사(11곳)'가 곳 8·9를 재현처럼 셈 | 맞음. restore QA 4.2절 표에서 8·9는 "자리별 주입 없이 코드로 노출 판정" | restore QA 1절 표 f9-store-metadata 행, 4.2절 정리 문장, `20-gates-31-33.md` restore 문단을 "재현 9개 검사의 9곳 + 같은 검사의 코드 판정 2곳"으로 |
| f9-navigation-debt를 '검사 2개로 닫았다'고 읽히게 씀 | 맞음(처음 제출 때). 검사 (2)는 16-thread에서 실패하는 미확정 상태였음 | 이 문서 3.2절 첫 문단, 6.3절 머리, 9절, `20-gates-31-33.md` remaining 문단. 10.1절 수정 뒤 판정은 fixed로 올리고 근거(실측·재현·실행 수)를 붙임 |
| 거절 캐시 'fixed로 올릴 수 있음'·'navigation 11.5절 남은 근원도 닫힘'은 시작 복원 출처에 한함 | 맞음. 실제 감시자의 과부하 `RescanRequired`는 검사가 감시자를 떼어 피한 것(bug 문서 '남은 것'과 같음) | restore QA 1절 앞 판정 갱신 표 두 행, 3.5절 두 항목, `20-gates-31-33.md` restore 문단에 한정 구절 |

### 10.3 비차단 항목

- `projects.rs` 제품 변경의 교착 검토: 리뷰가 코드로 문제없음을 확인. 변경 없음.
- restore 새 검사의 `!can_settle_before_rescan`이 다른 잠금 보유자 때문에 이전 순서 회귀를 놓칠 수 있음: 맞는 지적입니다. 이번 차단 범위 밖이라 고치지 않고 restore QA 10절 테스트 부채에 재현 조건과 다음 조치를 적었습니다.
- "고치기 전 통과 수 먼저 기록" 규칙 미준수: 맞습니다. restore QA 7절의 근거 문장(04 문서 1.3 인용)이 이 누락의 근거가 되지 않음을 적고 미준수로 정정했습니다. 이번 리뷰 반영은 제품·UI crate를 바꾸지 않아 이 규칙 대상이 아닙니다.
- `quiesce_file_observations`의 감시자 떼기와 harness 프레임 크기: 리뷰가 위험 낮음으로 판정. 변경 없음.
- `20-gates-31-33.md` 31-B2 '갱신' 문단 병합 충돌 가능성: 이번 반영은 새 문단을 더하지 않고 이 lane의 두 문단(restore, remaining)을 그 자리에서 고쳤습니다.
- `code_lenses_tests` 읽기 전용 단언 부채, `f9-aux-reload-toast` Alt+T의 포커스 영향, deferred 5건, 변경 범위 확인: 리뷰가 타당·위험 없음으로 판정. 변경 없음. `f9-plugins`는 UI crate 쪽일 수 있어 fix-desktop-10 lane과 조율이 필요하다는 점을 그대로 둡니다(3.5절).

### 10.4 검증

| 실행 | 명령(공통 꼬리 `--locked --offline --target-dir <lane target>` 생략) | 코드 | 결과 |
| --- | --- | --- | --- |
| 11 | `taskpolicy -b cargo test --manifest-path <앱> --lib --no-fail-fast -- --test-threads=16 --skip diag_source_focus_after_stale_ui_snapshot --skip <휴지통 검사 3개>` | 처음 제출 코드 + 검사 (2) 진단 메시지(임시) | `test result: FAILED. 1370 passed; 16 failed; 0 ignored; 0 measured; 1 filtered out; finished in 218.27s`(load average 약 20~24). 실패: 검사 (2) `:931:5`(10.1절 실측), `typescript_tests` 13(이름만, 메인 채택 결정, 2절 실행 4와 같은 13개), `unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`(`application-unicode-links-tests.rs:129:9: unicode hover 문구`), `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(`application-startup-tests.rs:47:5: phase=active-documentation-before-exit; shutting_down=false; closing=false; host=true; tasks=10`) |
| 단독 | `cargo test --quiet --manifest-path <앱> --lib --no-fail-fast -- open_and_go_tests 실제_app_보이지_않는_문자는_테두리로 actual_app의_아웃라인_workspace_심볼과_구문_접기는 --test-threads=2` | 최종 | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1375 filtered out; finished in 5.88s`(`open_and_go_tests` 9와 실행 11의 다른 두 실패를 단독 재실행) |
| 12 | `taskpolicy -b cargo test --manifest-path <앱> --lib --no-fail-fast -- --test-threads=16 --skip <휴지통 검사 3개>` | 최종 | `test result: FAILED. 1372 passed; 14 failed; 0 ignored; 0 measured; 0 filtered out; finished in 207.84s`(load average 약 15~23). 검사 (2)와 `open_and_go_tests` 9개 모두 ok. 실패: `typescript_tests` 13(이름만, 실행 11과 같은 13개), `unicode_links_tests::실제_app_보이지_않는_문자는_…`(`:129:9: unicode hover 문구`, 실행 11과 같음, 10.5절) |
| 13 | 실행 12와 같음 | 최종 | `test result: FAILED. 1373 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 199.84s`(load average 약 22~23). 검사 (2)와 `open_and_go_tests` 9개 모두 ok. 실패: `typescript_tests` 13(이름만)뿐 |
| 14 | 실행 12와 같음 | 최종 | `test result: FAILED. 1373 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 199.41s`(load average 약 20~24). 검사 (2)와 `open_and_go_tests` 9개 모두 ok. 실패: `typescript_tests` 12(이름만), `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_…`(`application-startup-tests.rs:47:5: phase=active-documentation-before-exit; shutting_down=false; closing=false; host=true; tasks=10`, 실행 11과 같음, 10.5절) |
| 15 | 실행 12의 명령에서 `--test-threads=4` | 최종 | `test result: ok. 1386 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 260.77s`. 60초 경고 없음 |
| 반복 A | `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> open_and_go_tests 30 9` | 최종 | `summary: 30 ok, 0 failed, filter=open_and_go_tests, test-threads=9`(매회 `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1377 filtered out`, 1.40~1.53초) |
| 반복 B | `bash … 실제_정의_이동의_응답_전에_사용자가 30 1` | 최종 | `summary: 30 ok, 0 failed, filter=실제_정의_이동의_응답_전에_사용자가, test-threads=1`(매회 `1 passed`, 0.48~0.56초) |

### 10.5 남은 위험과 이번 실행에서 보인 다른 실패

- 검사 (2): 새 대기는 셸 스냅샷이 host revision에 닿을 때까지 기존 `settle_without_frames` deadline(10초) 안에서 기다립니다. controller 작업이 그 안에 잠금을 얻지 못하면 원인 메시지(`phase=shell snapshot after the user returned to the source tab`)로 실패합니다. 9절의 TTL 부채(대상 탭을 다시 열 때까지 5초)는 그대로입니다.
- `unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`: 16-thread 실행 11·12에서 `application-unicode-links-tests.rs:129:9: unicode hover 문구`로 실패했고 실행 13·14와 단독 재실행은 통과했습니다. `frame_until`이 툴팁 문구가 보일 때까지 프레임을 도는 대기입니다. fix-desktop-8이 같은 검사를 원인 유형 (사) 가설로 고쳤고 그 가설은 실패 실행에서 실측하지 않았다고 적었습니다(`docs/bug/2026-12-15-native-app-test-flake-unicode-hover-frame-time.md`). 이 리뷰 반영의 범위(차단·과대 판정) 밖이고 원인을 확인하지 않아 고치지 않았습니다. 다음에 볼 곳: 실패 때 마지막 프레임의 egui 시간, 포인터 위치, 툴팁 대상 위젯의 hover 여부를 메시지에 넣어 16-thread에서 수집.
- `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`: 실행 11·14에서 같은 메시지 `phase=active-documentation-before-exit; …; tasks=10`으로 실패했고 실행 12·13과 단독 재실행은 통과했습니다. fix-desktop-4 리뷰 반영 기록의 "아웃라인 시작 검사 1"과 같은 검사입니다. 이 리뷰 반영의 범위 밖이고 원인을 확인하지 않아 고치지 않았습니다. 다음에 볼 곳: `application-startup-tests.rs` 47행 대기가 기다리는 "종료 전 활성 문서" 조건과 그 순간의 활성 탭·문서 적재 상태를 메시지에 넣어 수집.
- `typescript_tests`는 16-thread 실행마다 12~13개 실패했습니다(메인 채택 결정으로 이름만).

### 10.6 정적 검사와 임시 코드

- 임시 코드: 임시 검사 `diag_source_focus_after_stale_ui_snapshot`, 임시 helper `diag_ui_active_tab`, 검사 (2)의 진단 메시지·반복 기록, 300 ms 잠금 지연 주입을 모두 지웠습니다. `git diff -G "DIAG|diag_|eprintln!|thread::sleep|time::sleep|from_millis" --stat` 출력 없음. 새 코드 주석·`#[allow]`·`#[ignore]`·sleep·deadline 변경·재시도 없음.
- `cargo fmt --manifest-path <앱> -- --check`: 종료 0, 출력 없음.
- `cargo clippy --quiet --manifest-path <앱> --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`(기본 feature, 최종 코드): 종료 0, 출력에 `taide-native-app/src` 진단과 `error` 줄 0건.
- UI crate·taide-model·Cargo 파일 변경 없음이라 UI 전체 검사와 wasm check는 해당 없습니다. 사용자 문구를 더하지 않아 `string_audit`도 해당 없습니다. 기능표는 제품 결함을 고친 것이 아니라 바꾸지 않았습니다.
