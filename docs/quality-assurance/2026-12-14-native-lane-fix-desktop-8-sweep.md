# fix-desktop-8 lane 2/2 (sweep): 로컬 반복 실행으로 흔들리는 앱 검사 모으기

- 날짜: 2026-12-14~15
- worktree: `TAIDE-lanes/fix-desktop-8`(브랜치 `lane/fix-desktop-8`, 기준 fix-desktop-7 커밋 6f46f8c7 + 앞 묶음(ci)의 미커밋 변경 유지), cargo target `TAIDE-lanes/targets/fix-desktop-8`
- 대상 ID: ci2-sweep
- 출발점: 앞 묶음 `2026-12-14-native-lane-fix-desktop-8-ci.md`(6절 같은 패턴 표, 9절 테스트 부채), `2026-12-14-native-lane-fix-desktop-flaky-shell.md`·`…-editor.md`, `docs/bug/2026-12-14-native-app-test-flake-*.md`
- 실행 조건: 다른 lane 세 개가 동시에 빌드·검사 중(load average 6~10). 앱 lib 전체 실행 명령은 `taskpolicy -b cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=<4|8> --skip <휴지통 검사 3개>`입니다. 휴지통 세 이름은 lib에 더 없어 `0 filtered out`이고 `tests/explorer-delete.rs`는 실행하지 않았습니다.

## 1. 판정 표

| id | 판정 | 내용 |
| --- | --- | --- |
| ci2-sweep | partial | 수집 8회(4-thread 6, 8-thread 2, 2절)에서 fix-desktop-4 담당 밖으로 실패한 검사는 여섯 개였습니다: 아웃라인 F4(실행 2·3), 설정 plugins(실행 6), unicode hover·JSON peek hover·보조 창 task runner 팔레트·`editor_typescript` 작업 스레드(실행 7). 아웃라인 F4는 '열고 이동' 응답 판정의 제품 경쟁으로 결정적으로 재현했지만 fix-desktop-4 담당이라 고치지 않았습니다(4.4절). unicode hover는 새 원인 유형 (사)로 결정적으로 재현해 고쳤습니다(4.5절). 정적 탐색으로 같은 결함이 분명한 검사 네 개를 결정적 주입으로 확인해 고쳤습니다(4.1~4.3절). 설정 plugins·JSON peek hover·보조 창 팔레트는 원인을 확정하지 못했고(4.6~4.8절), `editor_typescript` 작업 스레드 검사는 fix-desktop-4의 `typescript_tests`와 같은 내장 TS 작업 스레드 지연으로 보여 기록만 했습니다(4.9절). 확인 실행 5(8-thread)에서 3절 후보였던 rename 검사가 실패해 결정적으로 재현하고 고쳤습니다(4.10절). 같은 모양이지만 분명하지 않은 곳은 후보로 남겼습니다(3절). 리뷰 반영(11절): unicode hover의 원인은 느린 프레임 주입으로 같은 메시지를 만든 가설이고, 실패한 수집 실행 7의 프레임 시간은 실측하지 않았습니다. store에만 metadata(읽기 전용·등급·언어·내용)를 써서 흉내 내는 검사 가운데 고치지 않은 16곳(3절 (마) 후보 10곳과 리뷰가 더 찾은 6곳)은 이 묶음이 rename 검사에서 확인한 늦은 관찰 경로에 그대로 노출되어 있으므로, 이 계열 흔들림은 정리되지 않았습니다 |

고친 검사(모두 검사 결함, 제품 코드 변경 없음):

| 검사 | 원인 유형 | 고친 파일 | 결정적 재현 → 통과 | 단독 30회 |
| --- | --- | --- | --- | --- |
| `domains::editor::editor_message_tests::실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다` | (마) store에만 쓴 읽기 전용을 늦은 관찰이 되돌림 | `native/taide-native-app/src/application-editor-message-tests.rs` | 4.1절 | 5.3절 |
| `startup_tests::actual_app의_문서_선택_peek와_저장_포맷은_현재_편집_폭과_소유를_보존한다` | (마) 직접 쓴 디스크보다 먼저 읽힌 관찰 | `native/taide-native-app/src/application-startup-tests.rs` | 4.2절 | 5.3절 |
| `application::emmet_tests::실제_emmet의_다른파일_html_peek는_source만_수락하고_owner_디스크_닫힘을_보존한다` | (다) 내장 완성 전 Tab | `native/taide-native-app/src/application-emmet-tests.rs` | 4.3절 | 5.3절 |
| `application::auxiliary_window_tests::실제_app_보조_창_html_편집기도_emmet_축약식을_공급_수락하고_되돌린다` | (다) 내장 완성 전 Tab | `native/taide-native-app/src/application-auxiliary-window-tests.rs` | 4.3절 | 5.3절 |
| `application::domains::editor::unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다` | (사, 새 유형) egui 시간이 프레임 수로만 흐르는 helper로 툴팁 지연을 벽시계 deadline 안에서 기다림 | `native/taide-native-app/src/application-unicode-links-tests.rs` | 4.5절(가설 원인을 느린 프레임 주입으로 재현, 실패 실행의 프레임 시간은 실측 안 함, 11.1절) | 5.3절 |
| `startup_tests::actual_app의_rename은_f2와_peek에서_현재_문서만_편집하고_undo와_취소를_보존한다` | (마) store에만 쓴 읽기 전용을 감시자 다시 읽기 관찰이 되돌림 | `native/taide-native-app/src/application-startup-tests.rs` | 4.10절 | 5.3절 |

원인 문서: `docs/bug/2026-12-14-native-app-test-flake-readonly-mark-late-observation.md`, `docs/bug/2026-12-14-native-app-test-flake-emmet-peek-and-aux-builtin-before-tab.md`, `docs/bug/2026-12-15-native-app-test-flake-unicode-hover-frame-time.md`, `docs/bug/2026-12-14-native-open-and-move-reply-dropped-by-unrelated-layout-change.md`(제품 결함, 담당 fix-desktop-4).

제품 코드, UI crate, taide-model, Cargo.toml·Cargo.lock은 바꾸지 않았습니다(임시 진단 hook·출력은 지움). 데스크톱 동작 변화가 없으므로 UI crate 전체 검사는 실행하지 않았습니다. 기능표 행 변경은 없습니다(대상이 기능표 행이 아님). 사용자 문구 추가 없음(string_audit 해당 없음). 검사 파일 밖 변경은 반복 실행 script `docs/utils/2026-12-14-native-app-test-repeat.sh`에 `--features=<목록>` 인자(cargo로 넘김)를 더한 것 하나입니다. `--features inspection` 전용인 Emmet peek 검사를 다른 고친 검사와 함께 30회 돌리려고 넣었고, 인자가 없으면 동작은 전과 같습니다.

## 2. 수집 표(앱 lib 전체, 저우선순위)

실행 1~2는 앞 묶음 변경만 있는 코드, 실행 3~8은 4.1~4.3절 검사 수정(검사 파일 네 개)을 더한 코드입니다. 수정은 해당 검사의 대기·fixture만 바꾸므로 다른 검사의 흔들림 수집에는 영향이 없습니다. 실행 4~6에는 아웃라인 검사의 실패 순간 revision 흐름을 남기려고 임시 진단 출력(검사 안 `eprintln`과 `Reply::SymbolLocationOpened` 처리의 `#[cfg(test)] eprintln`)을 넣었고, 실행 7 전에 지웠습니다(출력만 하며 동작은 바꾸지 않음). 실행 7~8은 이 묶음을 이어받은 작업자가 2026-12-15에 실행했고, 출력 전체를 파일로 받아 panic 메시지를 잘림 없이 읽었습니다. 검사 수는 모두 1364개(기본 feature)입니다.

| 실행 | threads | 결과 | 실패 검사 | panic 위치·메시지 |
| --- | --- | --- | --- | --- |
| 1 | 4 | `1364 passed; 0 failed`(282.85초) | 없음 | |
| 2 | 4 | `1363 passed; 1 failed`(284.51초) | `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다` | `src/application-startup-tests.rs:4242:9` `F4 source=ViewId(1); destination=ViewId(5); … session=None` |
| 3 | 4 | `1363 passed; 1 failed`(302.61초) | 같은 아웃라인 검사 | `:4254:9`(위 4.2절 대기 12줄만큼 밀림) 같은 메시지 |
| 4 | 4 | `1355 passed; 9 failed`(423.94초, load average 12~13) | `typescript_tests` 9개(js hover·js 문법 진단·f2 rename·large 등급·본문 메뉴 포맷·빠른수정·섞인 줄바꿈·정의 참조 peek·syntax 진단) | 8개 `src/application-inlay-hints-tests.rs:106:5` `phase=<각 단계>; tasks=9; lsp=[None]`, f2 rename은 `src/application-json-tests.rs:70:13`. fix-desktop-4 담당(고치지 않음) |
| 5 | 4 | `1357 passed; 7 failed`(429.76초) | `typescript_tests` 7개(실행 4의 9개 가운데 본문 메뉴 포맷·syntax 진단을 뺀 7개) | 실행 4와 같은 위치·단계 메시지. f2 rename은 `src/application-json-tests.rs:787:5: deadline has elapsed`(json helper `:70:13`). fix-desktop-4 담당 |
| 6 | 4 | `1363 passed; 1 failed`(518.30초) | `domains::settings::settings_plugins_tests::실제_plugins_section은_목록_zip_설치_새로고침_제거와_폴더_경로를_원본대로_처리한다` | `Scene::until` 대기 초과(`phase=…, painted=[…]`). 그린 글자 목록에 `Zipped Plugin` 행이 남아 있고 `Uninstall` 글자가 그 행 바로 아래 하나뿐이었습니다. 출력 앞부분이 도구 출력 한도로 잘려 phase 이름은 남지 않았습니다(4.6절) |
| 7 | 8 | `1348 passed; 16 failed`(385.80초) | `typescript_tests` 11개(fix-desktop-4), `markdown_tests::실제_markdown_두_뷰는…`(fix-desktop-4), `unicode_links_tests::실제_app_보이지_않는_문자는…`, `json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다`, `terminal_agent_tests::실제_app_보조창_task_runner는_그_창에_세_출처를_보이고_그_창_포커스_pane_새_터미널로_실행한다`, `editor_typescript::tests::작업_스레드는_보이는_ts_js_문서에만_심볼과_진단을_주고_편집과_세션_소유와_종료를_따른다` | typescript 10개 `src/application-inlay-hints-tests.rs:106:5: phase=<각 단계>; tasks=9(peek은 10); lsp=[None]`, f2 rename `src/application-json-tests.rs:70:13`(`:787:5: deadline has elapsed`), markdown `src/editor-markdown.rs:193:9: assertion failed: source.pending.is_some()`, unicode `src/domains/../application-unicode-links-tests.rs:117:9: unicode hover 문구`(4.5절), JSON peek `src/application-json-tests.rs:1897:5: actual peek hover must display the current JSON diagnostic: [peek 본문 1~18줄, peek 머리글, 상태 표시줄 글자]`(4.7절), 보조 창 task runner `src/application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`(4.8절), TS 작업 스레드 `src/editor-typescript-tests.rs:744:6: called Result::unwrap() on an Err value: Elapsed(())`(4.9절). 진행 중 `file_loading_tests::실제_파일_크기_등급은_host_로딩과_본문_입력에서_편집_읽기전용을_구분한다 has been running for over 60 seconds`가 한 번 찍혔지만 통과했고 실행은 끝까지 진행했습니다 |
| 8 | 8 | `1353 passed; 11 failed`(258.85초) | `typescript_tests` 11개(fix-desktop-4) | 실행 7과 같은 위치·단계 메시지. 진행 중 `auxiliary_window_tests::실제_app_보조_창_theme_preview는… has been running for over 60 seconds`가 찍혔지만 통과 |

실행 7~8은 4.1~4.3절 수정만 있는 코드(4.5절 수정 전)이고 임시 진단 출력은 없습니다.

## 3. 정적 탐색 후보 표

앱 lib의 실제 App 검사 파일(`src/application-*-tests.rs`와 helper)을 원인 유형 (가)~(바)별로 rg로 찾고 해당 구간을 읽었습니다. "고침"은 결정적 주입으로 결함을 확인한 뒤 고친 곳, "후보"는 같은 모양이지만 실패 기록이 없고 분명하지 않아 남긴 곳입니다.

| 파일:줄(기준 커밋) | 유형 | 모양 | 판단 |
| --- | --- | --- | --- |
| `application-editor-message-tests.rs` 89~93 | (마) | `fixture_with_language(CSS)` 직후 store에만 읽기 전용 표시, 이어서 입력 | 고침. 앞 묶음 색 선택기 검사(CI 실패)와 fixture·표시 시점이 같음. 늦은 `FsRescanRequired` 주입으로 결정적 재현(4.1절) |
| `application-startup-tests.rs` 1592~1600 | (마) | mutation guard 밖 디스크 직접 쓰기 + `observe_file` | 고침. 앞 묶음 실행 1 실패. 쓰기 전 읽힌 관찰 주입으로 결정적 재현(4.2절) |
| `application-emmet-tests.rs` 77~104 | (다) | Trigger → Emmet 후보 대기 → 곧바로 Tab | 고침. 같은 파일 `actual_emmet`은 `!pending` 대기를 이미 씀. 내장 완성 지연 주입으로 재현(4.3절). `--features inspection` 전용 검사 |
| `application-auxiliary-window-tests.rs` 2038~2083 | (다) | 보조 창 HTML, Emmet 후보 대기 → Tab | 고침. 같은 주입으로 재현(4.3절) |
| `application-startup-tests.rs` 4152~4260(아웃라인 F4) | (라)+(마) | 무관한 layout 변경이 F4 열기·응답 사이에 낌 | 제품 경쟁(4.4절). fix-desktop-4 담당이라 고치지 않음 |
| `application-startup-tests.rs` 552~558 | (마) | LSP 대기 여러 번 뒤 store에만 읽기 전용 표시, 이후 rename 작업 공간 편집이 프로젝트 안 파일을 만들고 옮김 | 처음에는 후보로 두었으나 확인 실행 5에서 실패. 감시자 다시 읽기 주입으로 결정적 재현 뒤 고침(4.10절). 처음 판단("늦은 관찰의 다른 출처가 없음")은 틀렸습니다. 과부하에서 감시자 `RescanRequired`가 열린 문서 전체를 다시 관찰합니다 |
| `application-selection-ranges-tests.rs` 199~203 | (마) | smart select LSP 응답 대기 뒤 store 표시 | 후보(같은 이유) |
| `application-code-actions-tests.rs` 758~763, 1010~1015 | (마) | 코드 작업 공급자 대기 뒤 store 표시 | 후보 |
| `application-sticky-definition-tests.rs` 115~123 | (마) | 정의 공급자 대기 뒤 store 표시(`--features inspection`) | 후보 |
| `application-context-menu-tests.rs` 780~786, 1200~1240 | (마) | LSP 위치 공급자 대기 뒤 store 표시, 등급·손실 여부를 번갈아 넣는 반복 | 후보. 반복 구조라 디스크 읽기 전용 파일로 바꿀 수 없음 |
| `application-json-tests.rs` 1158~1163, 2484~2489 | (마) | schema·hover 대기 뒤 `retarget_file`로 store 표시 | 후보 |
| `application-tab-boundary-tests.rs` 3509~3515 | (마) | SCSS 편집기·peek 대기 뒤 store 표시, 이어서 입력 | 후보 |
| `application-ide-selection-tests.rs` 113~122 | (마) | `settle_startup_observations` 뒤 store 표시 | 후보(helper의 남은 창, 앞 묶음 9절) |
| `application-code-lenses-tests.rs` 439~462 | (마) | dirty 문서에 등급(Large·ReadOnly·Normal)을 바꿔 가며 `observe_file`로 `read_only: true` 표시, 반복 | 후보(리뷰 추가, 11.2절). `store.rs` 1143~1156행이 dirty 문서도 metadata를 디스크 판정으로 바꾸므로 늦은 관찰이 등급·읽기 전용을 되돌림. 반복 구조라 디스크 파일로 바꿀 수 없음 |
| `application-inlay-hints-tests.rs` 784~807 | (마) | 같은 등급 반복 `observe_file`, `read_only: true` | 후보(리뷰 추가, 같은 이유) |
| `application-html-tests.rs` 798~840 | (마) | `observe` 클로저로 디스크와 다른 내용·등급·읽기 전용을 넣음 | 후보(리뷰 추가). 늦은 관찰이 디스크 판정으로 되돌림(깨끗한 문서면 본문까지, `store.rs` 1124~1141행) |
| `application-json-tests.rs` 1130~1135, 1187~1192, 2522~2527 | (마) | `retarget_file`로 언어(`plaintext`)나 등급(`Large`)만 바꿈 | 후보(리뷰 추가). 늦은 관찰의 `DocumentMetadata::from_opened`(`document.rs` 109~121행)가 언어·등급도 디스크 판정으로 되돌림 |
| `application-auxiliary-window-tests.rs` 1092~1143 | 첫 포커스(앞 묶음 ci2-aux-search와 같은 유형) | 보조 창 탐색기 이름 바꾸기 입력에 타자 | 후보. 탭 메뉴가 대상 탭을 활성화해 편집기를 처음 그리는지 확인하지 않음. 결정적 재현 안 함 |
| `application-ai-completion-tests.rs` 398~420, `application-ai-edit-tests.rs` 331~346 | (라) | 이미 포커스된 pane에 `FocusPane`을 보내고 `focused_pane == pane` 대기 | 해당 없음으로 판단. 뒤 동작(AI 인라인·편집 요청)이 layout revision 판정을 거치지 않음 |
| `application-json-tests.rs` 2104~2135·2380~2420·2600~2625, `application-css-tests.rs` 821~860, `application-html-tests.rs` 414~450·980~1000 | (다) | 완성 후보 대기 뒤 키 | 해당 없음. 기다리는 후보가 내장 완성 자체의 결과라 대기가 내장 완성 종료를 포함 |
| `application-project-rail-tests.rs`(`settle_snapshot`), `application-explorer-search-tests.rs` 836~877, `application-git-*-tests.rs` | (가) | 대화상자 확인 뒤 다음 누름 | 해당 없음. modal layer가 없어질 때까지, 제목이 사라질 때까지, `until_dialog_exited`로 기다림(git은 앞 lane이 고침) |
| `application-inlay-hints-tests.rs` `wait`, `application-commands-tests.rs` `step_until`, `application-ai-completion-tests.rs` 그리기 대기 반복 | (나) | 상태를 꺼낸 뒤 그리지 않고 단언 | 해당 없음. 모두 그린 뒤 조건을 봄. `application-startup-tests.rs` `wait_for`는 logic만 돌리지만 뒤에서 검사가 직접 그림 |
| UI crate 상태별 위젯 뒤 버튼 | (바) | 자동 id 이동 | 이번에 보지 않음. 설정 화면은 fix-desktop-5 범위 |
| `application-unicode-links-tests.rs` 162~170(기준 커밋) | (사, 새 유형) | `time`을 비운 `frame`으로 포인터를 옮기고 툴팁 문구를 벽시계 10초·20ms sleep으로 기다림(툴팁 0.5초 = 30프레임) | 고침. 실행 7에서 실패, 느린 프레임 주입으로 결정적 재현(4.5절) |
| `application-git-header-tests.rs` 269~277 "switcher tooltip" | (사) | `application-git-base-tests.rs` `frame`도 `time`을 비움, `until`(20초, sleep 없음)로 툴팁 대기 | 후보. 필요한 프레임이 적고(400ms = 24프레임) 한 프레임이 0.8초를 넘어야 실패. 실패 기록 없음 |
| `application-json-tests.rs` 1855~1875, `problems-tests.rs` 680·789 | (사) | 툴팁 전에 egui 시간을 `tooltip_delay` 뒤로 직접 지정 | 해당 없음(이미 프레임 수와 무관) |
| `application-terminal-agent-tests.rs` 1901~1925 | 미정 | 보조 창 파일 탭 이름이 보인 뒤 곧바로 보조 창에 Cmd+Shift+P | 원인 미확정(4.8절) |

## 4. 대상별 원인과 수정

모든 결정적 재현은 임시 검사·임시 주입(`#[cfg(test)]` 임시 hook 포함)으로 했고 묶음을 끝내기 전에 모두 지웠습니다(7절). 고치기 전 실패를 보려고 제품 코드를 되돌리지 않았습니다.

### 4.1 읽기 전용 말풍선 검사 (검사 결함, 유형 마)

- 검사: `domains::editor::editor_message_tests::실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다`
- 원인: 쓰기 가능한 CSS 파일을 연 직후 store에만 읽기 전용을 표시합니다. 시작 감시자 복원의 `FsRescanRequired`가 그 뒤에 처리되면 관찰 응답이 `observe_file`로 디스크 판정(`read_only=false`)을 다시 씁니다. 앞 묶음 색 선택기 검사(CI run 49299422210 실패)와 fixture·표시 시점이 같습니다.
- 재현(고치기 전): `settle_startup_observations` → store 표시 → `services.events.publish(FsRescanRequired)` → 관찰이 줄 섰다 끝날 때까지 프레임 → 원래 검사의 입력. `DIAG read_only after late rescan = false`, `panicked at src/domains/../application-editor-message-tests.rs:139:5: left: ".a { xmargin: 0; }\n.b { padding: 0; }\n" right: ".a { margin: 0; }\n.b { padding: 0; }\n"`.
- 수정: 앞 묶음과 같은 방식으로 fixture setup에서 손실 바이트(`LOSSY_CSS` = CSS + `/* \xff */\n`)를 써서 디스크 자체가 읽기 전용인 파일을 엽니다(`read_only_css_fixture`, 리뷰 반영 뒤 공용 `fixture_with_lossy_css`, 11.3절). 검사는 읽기 전용으로 열렸는지와 본문이 디스크 내용과 같은지를 먼저 단언하고, 본문 비교를 `CSS`에서 디스크 내용(`String::from_utf8_lossy(LOSSY_CSS)`)으로 바꿨습니다. `MARGIN` 위치는 파일 앞부분이라 그대로입니다. 쓰이지 않게 된 `use std::path::Path`는 지웠습니다.
- 수정 뒤 같은 주입: `DIAG read_only after late rescan = true`, 통과.
- 기대값 변경이 아닌 근거(`04-rules-and-conventions.md` 1.3): 단언하는 동작("읽기 전용 문서에 입력하면 본문은 그대로이고 말풍선이 뜸")은 같고, 비교 문자열은 읽기 전용을 디스크에서 만들려고 바뀐 파일 내용 자체입니다. 읽기 전용 전제와 열린 본문을 새로 단언하므로 약해지지 않았습니다.
- 원인 문서: `docs/bug/2026-12-14-native-app-test-flake-readonly-mark-late-observation.md` 1절

### 4.2 저장 포맷 검사 (검사 결함, 유형 마)

- 검사: `startup_tests::actual_app의_문서_선택_peek와_저장_포맷은_현재_편집_폭과_소유를_보존한다`(앞 묶음 실행 1에서 `left: (…, 17, true, false) right: (…, 17, true, true)`)
- 원인: 검사가 mutation guard 밖에서 `current.rs`에 손실 바이트를 덧붙여 쓰고 같은 내용을 `store.observe_file`로 넣습니다. 앞 단계(`peek.rs` 직접 쓰기, 저장 두 번)의 감시자 이벤트로 시작된 관찰이 쓰기 전 디스크를 읽고 검증을 마친 뒤 응답이 늦게 적용되면, dirty 문서라도 metadata가 디스크 판정으로 바뀌어(`store.rs` 1143~1156행) `read_only`가 거짓이 됩니다. 앞 lane 아웃라인 검사 2절과 같은 순서입니다.
- 재현(고치기 전): 쓰기 전 `crate::file_sync::prepare_document`로 관찰을 준비, 쓰기·`observe_file` 뒤 `apply_editor_reply(Reply::ObservedFile)`. `DIAG read_only after late observation = false`, `panicked at src/application-startup-tests.rs:1674:5: left: (["formatted:2:false:formatted:4:true:input!!"], 17, true, false) right: (…, 17, true, true)`(앞 묶음 실패와 같은 값).
- 수정: 디스크를 쓰기 전에 `pending_file_observations`와 `observing_files`가 빌 때까지 기다립니다(아웃라인 검사와 같은 대기, 단계 이름 `observations-before-readonly-write`). 그 뒤 시작되는 관찰은 쓴 뒤의 디스크를 읽어 판정이 같습니다.
- 수정 뒤: 쓰기 직전에 `queue_project_observations` + `flush_observations`로 관찰을 실제로 띄운 상태(`DIAG in-flight before wait: observing={DocumentId(1)}`)에서 고친 대기를 지나 통과.
- 원인 문서: 같은 문서 2절

### 4.3 Emmet 검사 두 개 (검사 결함, 유형 다)

- 검사: `application::emmet_tests::실제_emmet의_다른파일_html_peek는_source만_수락하고_owner_디스크_닫힘을_보존한다`(`--features inspection`), `application::auxiliary_window_tests::실제_app_보조_창_html_편집기도_emmet_축약식을_공급_수락하고_되돌린다`
- 원인: Trigger 뒤 "Emmet 후보가 있음"만 기다리고 Tab을 누릅니다. Emmet 후보는 LSP 공급자가 끝나면 동기로 보이지만, 내장 HTML 완성(blocking 작업)이 끝나기 전에는 `pending`이 참이고 `model()`이 없어 Tab이 들여쓰기로 갑니다. 같은 파일 `actual_emmet`은 이미 `!pending` 대기 뒤 Tab을 누릅니다.
- 재현(고치기 전): `editor-completion.rs`의 `#[cfg(test)]` 임시 메서드로 내장 완성 `oneshot` 수신자를 검사가 쥔 채널로 바꾸고 원래 순서대로 진행. peek: `DIAG before tab: pending=true`, `panicked at src/application-emmet-tests.rs:94:5: left: "div.foo " right: "<div class=\"foo\"></div>"`. 보조 창: `DIAG aux before tab: pending=true`, Tab 뒤 `text="div.foo>span    "`, `panicked at src/application-auxiliary-window-tests.rs:122:9: phase=diag auxiliary Emmet accepted`.
- 수정: 두 검사 모두 Emmet 후보 대기 뒤 `!pending`을 기다리고(`Emmet HTML peek built-in completion settled`, `auxiliary built-in completion settled`) 한 프레임을 그린 다음 Tab을 누릅니다.
- 수정 뒤 같은 주입: 쥔 응답을 보낸 뒤 고친 대기 → Tab → 둘 다 통과.
- 원본 근거: 앞 lane `flaky-emmet`과 같습니다(Monaco 수동 요청은 결과 전 Loading 위젯, 그동안 Tab은 편집기 기본 동작).
- 원인 문서: `docs/bug/2026-12-14-native-app-test-flake-emmet-peek-and-aux-builtin-before-tab.md`

### 4.4 아웃라인 검사 F4 재실패 (제품 경쟁, fix-desktop-4 담당)

- 검사: `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`. 수집 실행 2에서 `panicked at src/application-startup-tests.rs:4242:9: F4 source=ViewId(1); destination=ViewId(5); … session=None`(Shift+F4 반복). 앞 lane이 활성화 변이 대기를 고친 뒤의 재실패입니다.
- 진단 출력(정상 실행): 반복 1 활성화 대기 `live=9→12`, F4 뒤 14, 응답 `Ok(14) live=14`. 반복 2 활성화 15, F4 뒤 17, 응답 `Ok(17) live=17`. 반복 시작 때 관찰·dirty 대기열은 비어 있었습니다.
- 재현(결정적): 반복 2에서 F4 뒤 열기 commit(+2)을 기다리고 응답 적용 전에 `layout_set_dirty`로 무관한 dirty 표시 한 번(`bump=Ok(20)`) → `symbol-open reply result=Ok(19) live=Some(20)` → 수집 실행 2·CI와 같은 `F4 source=ViewId(1); destination=ViewId(5); … session=None`.
- 분류: 제품 결함. `reply_is_current`가 revision 일치를 요구하므로 열기와 응답 사이의 무관한 layout 변경(값이 같아도 항상 revision을 올리는 `set_dirty`, view state 캡처 등)이 하나라도 끼면 응답을 조용히 버립니다. 관찰 응답마다 모든 탭에 `SetDirty`를 보내므로 앞 단계 저장의 늦은 감시자 이벤트로 생길 수 있습니다.
- 조치: lane 지시 경계("fix-desktop-4는 '열고 이동' 응답 판정도 고침")에 따라 제품 코드와 이 검사를 바꾸지 않았습니다. 검사 쪽 대기는 늦게 도착하는 감시자 이벤트를 막지 못해 결정적 수정이 아니므로 넣지 않았습니다. 기록 `docs/bug/2026-12-14-native-open-and-move-reply-dropped-by-unrelated-layout-change.md`.

### 4.5 unicode hover 검사 (검사 결함, 새 유형 사)

- 검사: `application::domains::editor::unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`(수집 실행 7: `application-unicode-links-tests.rs:117:9: unicode hover 문구`)
- 원인: 검사 helper `frame`은 `RawInput.time`을 비워 egui 시간이 프레임마다 1/60초만 흐릅니다(vendor `egui-input/src/input_state/mod.rs` 374행). NBSP 안내 문구는 본문 응답의 `on_hover_ui` 툴팁이라 포인터가 멈춘 뒤 egui 시간 0.5초(`tooltip_delay`)가 지나야 열립니다(vendor `containers/tooltip.rs` 354~376행). 검사는 이것을 벽시계 10초 deadline과 20ms sleep의 `frame_until`로 기다리므로, 한 프레임이 약 0.33초를 넘으면 30프레임을 못 채우고 실패합니다. 실제 앱(eframe)은 프레임마다 실제 시간을 넣으므로 제품 결함이 아닙니다.
- 재현(고치기 전 순서, 임시 검사): 원래 검사와 같은 fixture·hover 위치, 포인터 이동 뒤 프레임마다 400ms를 쉬며 같은 deadline으로 대기 → `panicked at src/domains/../application-unicode-links-tests.rs:231:9: DIAG unicode hover 문구 after 24 slow frames, egui time=0.6000000312924385`(`0 passed; 1 failed; … 1364 filtered out; finished in 10.59s`). 실패 phase가 수집 실행 7과 같습니다.
- 수정: 포인터를 옮긴 프레임 뒤에 egui 시간을 `현재 + tooltip_delay + TOOLTIP_SETTLE_SECONDS(1초)`로 지정한 프레임 하나를 그립니다. `frame`을 `frame_at(…, time: Option<f64>)`의 `None` 호출로 바꿔 시간 지정 프레임을 같은 경로로 그립니다. 같은 방식은 이미 `application-json-tests.rs` 1856~1875행, `problems-tests.rs` 680·789행이 씁니다. deadline·sleep·단언은 그대로입니다.
- 수정 뒤 같은 주입: `DIAG hover after 1 slow frames`, `test result: ok. 2 passed; 0 failed; … 1363 filtered out; finished in 1.37s`(임시 검사 + 고친 실제 검사). 임시 검사는 지웠습니다.
- 원인 확정 수준(리뷰 반영, 11.1절): 위 원인은 느린 프레임을 주입해 같은 phase 메시지를 만든 가설입니다. 실패한 수집 실행 7에서 프레임 시간이나 egui 시간을 실측하지 않았으므로, 그 실행의 실제 원인이 이것이었다고 확정하지는 않습니다. 수정은 가설 경로를 닫고 문구 대기를 그대로 두며, 단독 30회와 주입 통과가 근거입니다.
- 원인 문서: `docs/bug/2026-12-15-native-app-test-flake-unicode-hover-frame-time.md`

### 4.6 설정 plugins 검사 (원인 미확정)

- 검사: `domains::settings::settings_plugins_tests::실제_plugins_section은_목록_zip_설치_새로고침_제거와_폴더_경로를_원본대로_처리한다`(수집 실행 6 한 번). 확인 실행에서는 실패하지 않았습니다(6절).
- 실패 상태: 그린 글자에 `Zipped Plugin` 행이 남고 `Uninstall` 글자 하나가 그 행 바로 아래에 있었습니다. 이 글자는 휴지통 버튼(`tooltip_trigger::wrap_button`, `settings-sections-view.rs` 1937~1952행)의 툴팁 위치(`RectAlign::BOTTOM`)와 맞고, 대화상자 제목·설명·Cancel이 없으므로 확인 대화상자는 그려지지 않은 상태입니다. phase 이름이 잘려 "uninstall dialog"(휴지통 누름이 대화상자를 열지 못함)와 "uninstalled"(확인 뒤 포커스가 휴지통으로 돌아와 툴팁이 열렸는데 목록이 바뀌지 않음)를 가르지 못했습니다.
- 확인한 것과 배제한 가설:
    - 목록이 다시 읽는 동안 사라지는 경로: `Slot::observe`·`accept`(`settings-sections-data.rs` 446~491행)는 다시 읽는 중에도 값을 지우지 않고, `Status::Pending`은 값이 없을 때뿐이라 배제.
    - 위쪽 섹션의 늦은 응답(글꼴 목록 `settings-code-view.rs` 1236~1239행의 Loading 한 줄 → picker 등)으로 plugins 행이 밀리는 경로: egui는 누름의 대상을 직전 pass 위젯 위치로 정하고 검사는 그 직전 pass(`scene.step`) 출력에서 위치를 읽으므로, 위치 읽기와 누름 사이에 밀림이 끼지 않습니다. 배제.
    - 휴지통 위의 토스트: 화면이 1400×9000이고 토스트는 아래쪽이라 배제.
    - 대화상자 바깥 누름 닫힘: 이 alert는 Escape나 바닥 버튼만 답합니다(`ui-dialog.rs` 948~972행). 배제.
    - 남은 가설: 같은 plugins slot에 대해 늦은 `Reply::Plugins`(설치 성공 뒤 invalidate로 시작된 fetch)가 `PluginsReloaded`·`PluginUninstalled`의 `replace` 뒤에 도착해 낡은 목록으로 되돌리는 경로(`settings-sections-data.rs` 485~491·993~1015행). 설치 성공 대기("zip installed")가 그 fetch 결과(`Zipped Plugin` 행)를 기다리므로 이 검사 순서에서는 겹치지 않는 것으로 읽었지만, 결정적 재현은 하지 않았습니다.
- 다음에 볼 곳: `Scene::until`의 실패 메시지가 길어 잘리지 않도록 결과를 파일로 받아 phase를 확인(이번 확인 실행은 출력을 파일로 받았고 재발하지 않음), 그 phase에 따라 위 남은 가설을 주입(늦은 `Reply::Plugins` 지연)으로 재현.

### 4.7 JSON peek hover 검사 (원인 미확정)

- 검사: `application::json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다`(수집 실행 7 한 번, `application-json-tests.rs:1897:5`).
- 검사 순서: peek 진단 marker 응답이 생길 때까지 logic+paint 반복 → marker 중심으로 포인터 이동(`paint`, logic 없음) → egui 시간을 `tooltip_delay + 1초` 뒤로 지정한 두 프레임(logic 없음) → 마지막 프레임에 진단 문구가 있어야 함. 실패 때 그린 글자는 peek 본문 1~18줄, peek 머리글, 상태 표시줄뿐이고 툴팁이 없었습니다.
- 확인한 것과 배제한 가설: 툴팁 지연은 시간을 직접 지정하므로 (사) 유형이 아님. 스크롤 복원은 다음 그리기에서 즉시 적용(`editor_surface.rs` 2933~2948행)되어 애니메이션 없음. UI·앱 crate의 egui 시간 애니메이션은 스크롤바·편집기 불투명도뿐이라(`ui-scroll.rs` 438행, `editor_surface.rs` 4289행) peek 배치를 옮기지 않음.
- 남은 가설: 같은 layer의 다른 위젯 툴팁이 직전 pass에 열려 있으면 egui는 한 layer에 툴팁 하나만 허용(vendor `containers/tooltip.rs` 318~332행)하므로, 마지막 대기 프레임에 다른 hover(본문 hover 등)가 열린 경우.
- 다음에 볼 곳: 실패 때 `prev_pass` layer의 `widget_with_tooltip`과 marker `hovered()`를 함께 출력하도록 임시 진단을 넣어 수집.

### 4.8 보조 창 task runner 팔레트 검사 (원인 미확정)

- 검사: `application::terminal_agent_tests::실제_app_보조창_task_runner는_그_창에_세_출처를_보이고_그_창_포커스_pane_새_터미널로_실행한다`(수집 실행 7 한 번, `application-terminal-agent-tests.rs:1840:9: phase=auxiliary palette`).
- 검사 순서: 보조 창 출력에 파일 탭 이름(`AUXILIARY_FILE`)이 보일 때까지 → 보조 창 입력에 Cmd+Shift+P → 팔레트가 열리고 입력이 포커스를 가질 때까지.
- 확인한 것과 배제한 가설: 앞 묶음 ci2-aux-search와 같은 "편집기 첫 포커스가 입력을 가져감"은 아님. 팔레트 입력은 포커스를 잃으면 매 프레임 다시 요청합니다(`taide-native-ui/src/command-palette.rs` 771~773행). 원본 cmdk 대화상자(Radix focus trap)와 같은 동작입니다.
- 남은 가설: (1) 팔레트를 그릴 viewport(`overlay_viewport`, `domains/shell.rs` 1540~1568행)가 팔레트가 열릴 때 보조 창이 아니면(열린 뒤에는 `has_overlay`라 바뀌지 않음) 팔레트가 포커스 없는 메인 viewport에 그려져 입력 포커스를 얻지 못함. (2) 탭 이름이 보인 직후 보조 창 pass의 `show_window`가 진행하지 않아(`domains/shell.rs` 1625행) 그 pass의 Cmd+Shift+P가 버려짐.
- 다음에 볼 곳: 실패 때 `overlay_viewport`·`palette.is_open()`·`has_input_focus`를 함께 출력하도록 phase 메시지를 넓혀 수집하고, (1)이면 문서 열림 전후로 `overlay_viewport`를 바꾸는 주입으로 재현.

### 4.9 `editor_typescript` 작업 스레드 검사 (기록만)

- 검사: `editor_typescript::tests::작업_스레드는_보이는_ts_js_문서에만_심볼과_진단을_주고_편집과_세션_소유와_종료를_따른다`(수집 실행 7, `src/editor-typescript-tests.rs:744:6: called Result::unwrap() on an Err value: Elapsed(())`).
- 판단: 같은 실행에서 `typescript_tests` 11개가 모두 내장 TS 서비스 응답 없음(`tasks=9; lsp=[None]`)으로 실패했고, 이 검사도 같은 내장 TS 작업 스레드의 응답 시간 초과입니다. fix-desktop-4가 `typescript_tests`의 원인을 다루므로 이 lane은 고치지 않고 이름과 메시지만 넘깁니다.

### 4.10 rename 검사 (검사 결함, 유형 마)

- 검사: `startup_tests::actual_app의_rename은_f2와_peek에서_현재_문서만_편집하고_undo와_취소를_보존한다`(확인 실행 5, 8-thread: `panicked at src/application-startup-tests.rs:985:5: assertion failed: owner_after.metadata.read_only`)
- 원인: owner `current.rs`(디스크 쓰기 가능)에 `read_only = true`로 고친 `OpenedFile`을 `store.observe_file`로 넣어 읽기 전용을 흉내 낸 뒤, rename 작업 공간 편집이 프로젝트 안에 파일을 만들고 옮기고 고칩니다. 과부하에서 감시자가 `RescanRequired`(`projects.rs` 238~243행)를 내면 열린 문서 관찰이 줄 서고 응답이 owner metadata를 디스크 판정(`read_only=false`)으로 다시 씁니다. 4.1절과 같은 경로입니다.
- 재현(고치기 전, 임시 주입): 마지막 단언 직전에 `services.events.publish(AppEvent::FsRescanRequired { project_id })` → 관찰이 줄 섰다 끝날 때까지 `wait_for` → `DIAG owner read_only after late rescan = false`, `panicked at src/application-startup-tests.rs:1009:5: assertion failed: owner_after.metadata.read_only`(`0 passed; 1 failed; … 1363 filtered out; finished in 1.22s`). 확인 실행 5와 같은 단언입니다.
- 수정: 4.2절과 같은 방식입니다. 읽기 전용 표시 전에 줄 선·진행 중 관찰이 끝나길 기다리고(`rename-observations-before-readonly-write`), `current.rs`에 `\xff`를 덧붙여 써서 디스크 자체를 손실 인코딩 읽기 전용으로 만든 뒤 그 `OpenedFile`을 넣습니다. 열린 판정(`read_only && encoding_lossy`, owner `read_only && lossy`)을 새로 단언하고, 이후 `current.rs` 디스크 비교 네 곳은 `TEXT` 대신 쓴 바이트(`readonly_disk`)와 비교합니다. owner 본문은 관찰 뒤에도 `TEXT`이므로(store가 손실 디코딩 내용으로 바꾸지 않음) 본문 단언은 그대로입니다. 처음에는 owner 본문이 손실 디코딩 내용이 된다고 단언했다가 `left: "class\n  😀method\nend" right: "class\n  😀method\nend�"`로 틀려 그 단언을 빼고 원래 `TEXT` 단언을 유지했습니다.
- 기대값 변경이 아닌 근거(`04-rules-and-conventions.md` 1.3): 단언하는 동작("읽기 전용 owner는 rename·취소·작업 공간 편집 동안 본문·revision·dirty·디스크가 그대로")은 같고, 디스크 비교 대상이 바뀐 것은 읽기 전용을 디스크에서 만들려고 파일 내용이 바뀌었기 때문입니다. 읽기 전용 전제를 새로 단언하므로 약해지지 않았습니다.
- 수정 뒤 같은 주입: `DIAG owner read_only after late rescan = true`, `test result: ok. 1 passed; 0 failed; … 1363 filtered out; finished in 1.15s`. 주입과 출력은 지웠습니다.
- 원인 문서: `docs/bug/2026-12-14-native-app-test-flake-readonly-mark-late-observation.md` 3절

## 5. 실패 검사 → 통과 기록

### 5.1 결정적 재현(고치기 전, 임시 검사·주입 한 번에 실행)

명령: `cargo test --quiet --manifest-path <앱 Cargo.toml> --features inspection --lib --locked --offline --target-dir <lane target> -- diag_ actual_app의_문서_선택_peek와_저장_포맷은 actual_app의_아웃라인_workspace --test-threads=2 --nocapture`

- 결과: `test result: FAILED. 1 passed; 4 failed; … 1371 filtered out; finished in 10.45s`. 실패 4개는 4.1~4.3절의 재현 메시지 그대로이고, 통과 1개는 진단 출력만 넣은 아웃라인 검사(정상 실행의 revision 흐름 기록, 4.4절)입니다.

### 5.2 수정 뒤(같은 주입을 고친 순서에 적용)

같은 필터에 고친 실제 검사 세 이름(`실제_app의_읽기전용_문서에_입력하면`, `실제_emmet의_다른파일_html_peek는`, `실제_app_보조_창_html_편집기도_emmet`)을 더해 실행: `test result: FAILED. 7 passed; 1 failed; … 1368 filtered out; finished in 13.31s`. 통과 7개는 고친 순서의 임시 검사 3개(말풍선·peek Emmet·보조 창 Emmet), 관찰을 띄운 상태의 저장 포맷 검사, 고친 실제 검사 3개입니다. 실패 1개는 4.4절의 무관한 dirty 표시 주입을 넣은 아웃라인 검사(의도한 재현)입니다. 그 뒤 임시 검사·hook·주입·진단 출력을 모두 지웠습니다.

4.5절의 결정적 재현·수정 뒤 기록은 4.5절에 적었습니다(같은 방식의 임시 검사, 지움).

### 5.3 고친 검사 단독 30회

명령(이 묶음에서 script에 `--features=` 인자를 더함): `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> 실제_app의_읽기전용_문서에_입력하면 30 4 --features=inspection actual_app의_문서_선택_peek와_저장_포맷은 실제_emmet의_다른파일_html_peek는 실제_app_보조_창_html_편집기도_emmet 실제_app_보이지_않는_문자는_테두리로`

- 결과: `summary: 30 ok, 0 failed`. 매회 `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1368 filtered out`(1.42~1.45초, 첫 회는 inspection 빌드 포함 18초). 고친 검사 다섯 개(4.1·4.2·4.3 두 개·4.5)가 매회 함께 돌았습니다. inspection 빌드의 lib 검사 수는 1373개입니다.
- 4.10절 rename 검사(확인 실행 5 뒤에 고침): `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> actual_app의_rename은_f2와_peek에서 30 4` → `summary: 30 ok, 0 failed`(매회 `1 passed; 0 failed; … 1363 filtered out`, 1.09~1.14초).

## 6. 확인 실행(앱 lib 전체, 저우선순위)

명령은 2절과 같습니다. 실행 1~5는 4.1~4.3·4.5절 수정을 담은 코드(임시 코드 없음), 실행 6은 4.10절 수정까지 담은 최종 코드입니다.

| 실행 | threads | 결과 | 실패 검사 | 수집 때 실패한 이 lane 대상 |
| --- | --- | --- | --- | --- |
| 1 | 4 | `1364 passed; 0 failed`(297.23초) | 없음 | 재발 없음 |
| 2 | 4 | 1364개 중 1363개 끝남, 실패 9개, 1개 매달림으로 멈춤 | `typescript_tests` 9개(fix-desktop-4). `claude_history_tests::실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다 has been running for over 60 seconds` 뒤 마지막 하나로 남아 출력이 60초 넘게 멈췄고 검사 프로세스 CPU가 0.5%여서 lane 규칙대로 그 실행만 멈췄습니다(fix-desktop-4 담당 종료 매달림, `TaskSupervisor::shutdown`) | 재발 없음(끝난 1363개 기준) |
| 3 | 4 | `1361 passed; 3 failed`(366.81초) | `typescript_tests` 3개(fix-desktop-4, `application-inlay-hints-tests.rs:106:5`) | 재발 없음 |
| 4 | 4 | `1364 passed; 0 failed`(408.35초) | 없음 | 재발 없음 |
| 5 | 8 | `1349 passed; 15 failed`(367.30초) | `typescript_tests` 12개, `file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`(`application-file-loading-tests.rs:176:5: assertion failed: application.editor_state.refused.contains(&fixture.peek_path)`), 아웃라인 F4(`application-startup-tests.rs:4254:9: F4 source=ViewId(5); destination=ViewId(1); … session=None`) — 셋 다 fix-desktop-4 담당. `startup_tests::actual_app의_rename은…`(`:985:5: assertion failed: owner_after.metadata.read_only`) — 새로 보여 4.10절에서 고침 | 수집 때 실패한 이 lane 대상(4.1~4.3·4.5, 설정 plugins, JSON peek, 보조 창 팔레트)은 재발 없음 |
| 6 | 4 | `1364 passed; 0 failed`(303.55초) | 없음(최종 코드) | 재발 없음(4.10절 rename 검사 포함) |

정리: 확인 6회(4-thread 5, 8-thread 1) 가운데 수집 때 실패한 이 lane 대상 검사는 한 번도 다시 실패하지 않았습니다. 남은 실패는 fix-desktop-4 담당(`typescript_tests`, `file_loading_tests` 거절 캐시, 아웃라인 F4, `claude_history_tests` revert block 매달림)과 4.10절에서 고친 rename 검사뿐입니다. 4-thread를 네 번이 아니라 다섯 번 돌린 것은 실행 2가 fix-desktop-4 담당 매달림으로 끝까지 가지 못했고, 4.10절 수정 뒤 최종 코드를 한 번 더 확인하려 했기 때문입니다.

## 7. 정적 검사와 임시 코드 확인

- `cargo clippy --quiet --manifest-path <앱 Cargo.toml> --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0, 출력에 `native/taide-native-app/src` 진단과 `error` 줄 0건(남은 경고는 vendor crate 빌드 경고). 최종 코드(4.10절 포함)에서 실행. 이 실행은 기본 feature 기준이라 `--features inspection` 전용 파일(`application-emmet-tests.rs` 등)은 거치지 않았습니다. 병합 게이트 `app-inspection` 단계와 같은 inspection clippy는 리뷰 반영 때 실행했습니다(11.4절).
- `cargo fmt --manifest-path <앱 Cargo.toml> -- --check`: 종료 0, 출력 없음. 최종 코드에서 실행.
- 임시 코드: `git diff -G "DIAG|eprintln!|diag_|begin_owned_mutation|cfg\(test\)" --stat` 출력 없음(최종 코드). 바뀐 Rust 파일은 검사 파일 일곱 개(`application-auxiliary-window-tests.rs`, `application-colors-tests.rs`, `application-editor-message-tests.rs`, `application-emmet-tests.rs`, `application-search-panel-tests.rs`, `application-startup-tests.rs`, `application-unicode-links-tests.rs`)이고 그 가운데 colors·search-panel은 앞 묶음(ci) 변경입니다. 리뷰 반영에서 공용 fixture를 옮기며 `application-inlay-hints-tests.rs`가 더해져 여덟 개가 됐습니다(11.3절).
- UI crate·taide-model·Cargo 파일 변경 없음이라 UI 전체 검사와 wasm check는 해당 없습니다.

## 8. 원본과 다르게 둔 점

- 없음(제품 코드 변경 없음). 4.4절의 제품 경쟁은 원본(React 상태가 같은 렌더 주기에서 맞춰짐)에는 드러나지 않는 native 쪽 결함이며 담당 lane에 넘겼습니다.

## 9. 사용자 실기 항목

- 손실 인코딩(Latin-1 바이트가 섞인) CSS 파일을 열고 본문에 글자를 입력: 본문이 바뀌지 않고 커서 위치에 읽기 전용 말풍선이 떠야 합니다. 근거 4.1절(제품 동작은 바꾸지 않았고 검사가 디스크 읽기 전용 파일을 쓰도록 바꿈).
- 느린 기기(또는 무거운 작업 중)에서 HTML 파일(보조 창 포함)에 `div.foo`를 쓰고 Ctrl+Space 직후 Tab: 목록이 아직 Loading이면 Tab은 들여쓰기로 가고, 목록이 뜬 뒤의 Tab은 `<div class="foo"></div>`로 확장해야 합니다. 원본 Monaco와 같은 동작입니다. 근거 4.3절.
- 느린 기기에서 참조 peek이 열린 상태로 F4·Shift+F4를 누른 직후 다른 파일이 저장되거나 dirty 표시가 바뀌는 경우: 지금은 드물게 이동이 빠질 수 있습니다(4.4절, fix-desktop-4 담당).
- TS 파일의 NBSP(U+00A0) 위에 마우스를 올리고 0.5초 이상 멈추면 `The character U+00a0 is invisible.` 안내가 떠야 합니다. 제품 동작은 바꾸지 않았고 검사가 egui 시간을 실제처럼 흐르게 했습니다(4.5절).
- 설정 Plugins에서 플러그인 휴지통을 누르면 확인 대화상자가 뜨고, Uninstall을 누르면 행이 사라지고 성공 알림이 떠야 합니다. 수집 실행 6에서 한 번 이 흐름이 멈췄고 원인을 확정하지 못했습니다(4.6절).
- 보조 창을 연 직후 그 창에서 Cmd+Shift+P를 누르면 팔레트가 그 창에 뜨고 바로 입력할 수 있어야 합니다. 수집 실행 7에서 한 번 팔레트가 입력 포커스를 갖지 못했고 원인을 확정하지 못했습니다(4.8절).

## 10. 테스트 부채

- 3절 (마) "후보" 16곳(4.10절로 고친 rename 검사 제외): `application-selection-ranges-tests.rs` 199~203, `application-code-actions-tests.rs` 758~763·1010~1015, `application-sticky-definition-tests.rs` 115~123, `application-context-menu-tests.rs` 780~786·1200~1240, `application-json-tests.rs` 1130~1135·1158~1163·1187~1192·2484~2489·2522~2527, `application-tab-boundary-tests.rs` 3509~3515, `application-ide-selection-tests.rs` 113~122, `application-code-lenses-tests.rs` 439~462, `application-inlay-hints-tests.rs` 784~807, `application-html-tests.rs` 798~840(줄은 기준 커밋. 리뷰가 더 찾은 여섯 곳은 json 1130~1135·1187~1192·2522~2527과 code-lenses·inlay-hints·html). 모두 store에만 metadata(읽기 전용·등급·언어, html은 내용까지)를 써서 흉내 내고, 늦은 `ObserveFile` 응답이 `store.rs` 1124~1156행에서 dirty 여부와 무관하게 metadata를 디스크 판정으로 다시 씁니다. 이 묶음은 rename 검사에서 "시작 재검사가 끝났으니 늦은 관찰의 다른 출처가 없다"는 처음 판단이 틀렸음을 확인했으므로(4.10절), 실패 기록이 없다는 것은 안전하다는 근거가 아닙니다. 재현 조건: 표시와 그 표시를 읽는 단언·입력 사이에 감시자 관찰(시작 재검사, 과부하의 `RescanRequired`, 앞 단계 쓰기의 늦은 이벤트)이 끼는 부하. 이번에 고치지 않은 이유: 곳마다 결정적 주입 재현이 먼저 필요하고(lane 진단 방법 2), 등급 반복(code-lenses·inlay-hints·context-menu)과 언어·등급 retarget(json)은 디스크 손실 인코딩 파일로 표현할 수 없어 4.1·4.10절 방식이 그대로 맞지 않습니다(등급은 큰 파일, 언어는 확장자가 필요). JSON은 손실 바이트를 넣을 주석 자리가 없어 문서 구조가 바뀝니다. 남은 위험: 재시도 없는 게이트에서 이 16곳 가운데 어느 것이든 같은 모양으로 실패할 수 있음. 실행이 필요해지는 때: 다음 흔들림 묶음에서 곳마다 늦은 `FsRescanRequired` 주입으로 먼저 재현하고, 디스크로 표현할 수 있는 곳(읽기 전용만 표시하고 언어가 손실 바이트를 넣을 주석 자리를 허용하는 곳, 곳마다 확인 필요)은 4.1절 방식, 나머지는 관찰을 멈추는 검사 구성이나 표시 직후 관찰 대기 같은 별도 설계로 고칩니다.
- 4.4절 아웃라인 F4: fix-desktop-4의 응답 판정 수정이 병합되면 이 검사를 저우선순위 반복 실행으로 다시 확인해야 합니다. 같은 때 `docs/bug/2026-12-14-native-open-and-move-reply-dropped-by-unrelated-layout-change.md`에 fix-desktop-4 기록(`docs/bug/2026-12-14-native-open-and-go-reply-race.md`)을 가리키는 해결 표기를 더합니다(11절).
- `application-emmet-tests.rs`·`application-sticky-definition-tests.rs`는 `--features inspection` 전용이라 이 묶음의 수집 실행(기본 feature)에 들어가지 않습니다. 병합 게이트 `app-inspection` 단계가 실행합니다.
- 4.6~4.8절의 세 검사(설정 plugins, JSON peek hover, 보조 창 task runner 팔레트): 각각 수집 8회 중 한 번 실패했고 원인을 확정하지 못했습니다. 재현 조건은 저우선순위 과부하(4-thread 또는 8-thread). 고치지 않은 이유는 결정적 재현 없이 대기를 바꾸면 원인을 가리는 우회가 되기 때문입니다. 남은 위험: CI에서 같은 검사가 다시 실패할 수 있음. 실행이 필요해지는 때: 다시 실패하면 각 절의 "다음에 볼 곳"부터.
- 3절 (사) 후보 `application-git-header-tests.rs` "switcher tooltip": 실패 기록 없음. 실패하면 먼저 느린 프레임 주입으로 (사) 유형인지 재현하고, 맞을 때만 4.5절처럼 툴팁 전에 egui 시간을 지정합니다. 시간 지정은 툴팁 검사의 만능 해법이 아닙니다: 이미 시간을 지정하는 JSON peek hover 검사도 수집 실행 7에서 한 번 실패했고 원인은 미확정입니다(4.7절).
- 4.9절 `editor_typescript` 작업 스레드 검사와 `typescript_tests` 11개, `markdown_tests` 두 뷰: fix-desktop-4 병합 뒤 저우선순위 8-thread 반복 실행으로 다시 확인해야 합니다.

## 11. 수정(리뷰 반영, 2026-12-15)

리뷰 결과는 차단 0건, 과대 판정 2건, 비차단 6건이었습니다. 제품 코드는 이번에도 바꾸지 않았습니다.

| 리뷰 항목 | 판정 | 조치 |
| --- | --- | --- |
| 과대 판정 1: unicode hover의 원인은 주입으로 재현한 가설이고, (마) 후보가 "같은 모양이지만 실패 기록 없음"으로만 남아 읽기 전용 표시 계열이 정리된 것처럼 읽힘 | 받아들임 | 1절 판정, 고친 검사 표 unicode 행, 4.5절, 10절, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2의 sweep 갱신 문단, unicode bug 문서에 "가설 원인, 실패 실행에서 실측 안 함"과 "고치지 않은 (마) 16곳이 같은 경로에 노출, 이 계열은 정리되지 않음"을 적었습니다(11.1·11.2절) |
| 과대 판정 2: ci QA 5절의 "clippy 종료 0"은 기본 feature 기준 | 받아들임 | inspection clippy를 실행하고(11.4절) ci QA 5절과 이 문서 7절에 범위를 적었습니다 |
| 비차단 1: 후보 열거에서 빠진 여섯 곳 | 받아들임(문서) | 코드로 확인해 3절 표에 네 행(여섯 곳)을 더하고 10절에 16곳 목록·노출 근거·고치지 않은 이유·다음에 할 일을 적었습니다(11.2절). 검사 수정은 하지 않았습니다 |
| 비차단 2: `read_only_css_fixture` 중복 | 고침 | 11.3절 |
| 비차단 3: inspection clippy | 실행 | 11.4절 |
| 비차단 4: 시간 지정을 툴팁 검사의 만능 해법으로 일반화하지 않기 | 받아들임 | 10절 (사) 후보 행과 unicode bug 문서에 "먼저 느린 프레임 주입으로 유형 확인, JSON peek hover는 시간 지정인데도 실패"를 적었습니다 |
| 비차단 5: fix-desktop-4의 같은 제품 경쟁 문서와 상호 참조 | 받아들임 | `docs/bug/2026-12-14-native-open-and-move-reply-dropped-by-unrelated-layout-change.md`에 "관련 기록" 줄, 10절에 병합 때 할 일을 적었습니다. fix-desktop-4 worktree는 lane 규칙(저장소 밖 탐색 금지)에 따라 읽지 않고 리뷰가 준 파일 이름만 적었습니다 |
| 비차단 6: 코드 변경·대기 순서 확인 | 해당 없음 | 리뷰가 확인한 내용이라 바꾼 것 없음 |

### 11.1 unicode hover 원인의 확정 수준

4.5절의 원인(프레임 수로만 흐르는 egui 시간 대비 벽시계 deadline)은 느린 프레임 400ms 주입으로 수집 실행 7과 같은 phase 메시지(`unicode hover 문구`)를 만든 가설입니다. 수집 실행 7은 출력만 파일로 받았고 프레임 시간·egui 시간을 남기는 진단은 넣지 않았으므로, 그 실행의 실제 원인을 실측으로 확정하지 않았습니다. fixed로 둔 근거는 가설 경로를 닫는 수정(툴팁 지연을 시간 지정 프레임으로 끝내고 문구 대기는 유지), 같은 주입의 수정 전 실패·수정 뒤 통과, 단독 30회 0 실패, 확인 실행 1~6 재발 없음입니다. 같은 방식을 이미 쓰는 JSON peek hover 검사가 수집 실행 7에서 실패했으므로(4.7절) 이 수정을 다른 툴팁 검사에 일반화하지 않습니다.

### 11.2 (마) 후보 추가와 노출 근거

리뷰가 지적한 여섯 곳을 직접 읽어 같은 모양임을 확인했습니다.

- `application-code-lenses-tests.rs` 439~462, `application-inlay-hints-tests.rs` 784~807(기준 커밋 줄): 편집해 dirty인 문서에 등급 세 개를 돌며 `observe_file`로 `read_only: true`를 넣습니다.
- `application-html-tests.rs` 798~840: `observe` 클로저로 디스크와 다른 내용·등급·읽기 전용을 넣습니다.
- `application-json-tests.rs` 1130~1135(언어 `plaintext`), 1187~1192·2522~2527(등급 `Large`): `retarget_file`로 metadata만 바꿉니다.
- 노출 근거: `taide-native-editor/src/store.rs` 1124~1141행(깨끗한 문서: 같은 내용이면 metadata를 디스크 판정으로, 다르면 `refresh_clean_file`로 본문까지)과 1143~1156행(dirty 문서도 metadata를 디스크 판정으로), `document.rs` 109~121행(`from_opened`가 언어·등급·읽기 전용을 모두 디스크 값으로 정함). 4.10절 rename 검사가 이 경로로 실패했습니다.

이번에 고치지 않은 이유와 다음에 할 일은 10절 첫 항목에 적었습니다. 이 16곳 때문에 ci2-sweep은 partial 그대로입니다.

### 11.3 손실 인코딩 CSS fixture 공통화

- `application-inlay-hints-tests.rs`에 `fixture_with_lossy_css(text, lossy)`를 두고(같은 파일의 `fixture_with_language_and_setup` 위에 Editor 열기 설정과 손실 바이트 쓰기를 얹음), `application-colors-tests.rs`·`application-editor-message-tests.rs`의 같은 모양 `read_only_css_fixture` 두 개를 지워 이 함수를 부르게 했습니다. 두 파일에서 쓰이지 않게 된 `Fixture`·`fixture_with_language_and_setup` import도 지웠습니다(`fixture_with_language_and_setup`은 `application-typescript-tests.rs`가 계속 씁니다). setup 클로저 내용은 전과 같아 검사 동작은 바뀌지 않습니다.
- 확인: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> 실제_app의_읽기전용_문서에_입력하면 10 4 읽기_전용_문서는_견본과_선택기를` → `summary: 10 ok, 0 failed`(매회 `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1362 filtered out`, 0.43~0.50초). 검사 수 1364는 그대로입니다.

### 11.4 정적 검사(최종 코드)

- `cargo clippy --quiet --manifest-path <앱 Cargo.toml> --all-targets --no-deps --features inspection --locked --offline --target-dir <lane target> -- -D warnings`(병합 게이트 `docs/utils/2026-11-03-native-merge-gate.sh` 54행 `clippy app-inspection app --features inspection`과 같은 인자): fixture 공통화 전후 두 번 모두 종료 0, 출력에 `taide-native-app/src` 진단과 `error` 줄 0건(남은 경고는 vendor `eframe`·`egui-input`·`wry-preview`). 이로써 `application-emmet-tests.rs`의 4.3절 변경도 clippy를 거쳤습니다.
- 같은 명령의 기본 feature 실행(fixture 공통화 뒤): 종료 0, 같은 기준 0건.
- `cargo fmt --manifest-path <앱 Cargo.toml> -- --check`: 종료 0, 출력 없음.
- `git diff --check`: 출력 없음. 새 코드 주석·`#[allow]`·`#[ignore]`·sleep 없음.
- 앱 lib 전체 실행은 이번 수정이 fixture 함수의 위치만 옮긴 것이라 다시 하지 않았습니다(6절 확인 실행 6이 마지막 전체 실행).
