# fix-desktop-4 lane 2/3 (navigation): '열고 이동' 응답이 무관한 layout 변경과 겹치면 이동이 빠지던 제품 경쟁 창

- 날짜: 2026-12-14
- 대상 ID: `d4-open-and-go`
- 출발점: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md` 2.3·5.3절, `docs/bug/2026-12-14-native-app-test-flake-outline-activation-and-stale-observation.md` "남은 위험"
- 버그 기록: `docs/bug/2026-12-14-native-open-and-go-reply-race.md`
- 작업 위치: worktree `TAIDE-lanes/fix-desktop-4`(브랜치 `lane/fix-desktop-4`), 앞 묶음(exit)의 미커밋 변경을 유지한 채 이어서 작업했습니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| d4-open-and-go | fixed | `native/taide-native-app/src/editor-problems.rs`(응답 판정 한 곳), `symbol-location-host.rs`·`workspace-symbol-host.rs`(요청 revision 비교 삭제), `editor-locations.rs`·`domains/editor.rs`·`domains/commands.rs`(요청 생성에서 revision 제거) | 새 실제 App 검사 7개(`application-open-and-go-tests.rs`), 기대값을 바꾼 단위 검사 4개와 새 단위 검사 1개(4.3절). 리뷰 반영(11절): 새 검사 7개가 과부하에서 mutation 잠금을 기다리다 실패·매달리던 검사 결함을 결정적으로 재현해 고침 |

## 2. 원본 근거 표(메인 채택 결정 1)

원본은 '열고 이동'을 모두 `openFileTab`(또는 Monaco opener → 같은 함수)으로 처리하고, 열기가 돌려준 layout에서 연 탭을 찾아 그 탭에 reveal을 맡깁니다. 그 사이의 전역 변화(다른 탭 활성화, 저장, dirty 표시, layout 저장)는 확인하지 않습니다.

| 동작 | 원본 위치 | 확인하는 것 | 확인하지 않는 것 |
| --- | --- | --- | --- |
| F12 등 정의·선언·구현·참조로 다른 파일 이동 | Monaco `gotoSymbol/browser/goToCommands.js` 96-100(`EditorStateCancellationTokenSource(editor, Value \| Position)`), `editorState/browser/editorState.js` 70-95 | 결과가 오기 전 원본 편집기의 모델 교체·내용 편집·커서 이동이면 결과를 버림 | layout·다른 탭·pane 상태 |
| 위 결과의 파일 열기 요청 | `src/shared/lib/bridge/editor-opener-bridge.ts` 41-59, `src/widgets/editor-area/editor-area.tsx` 348-351 | 같은 모델이면 Monaco가 처리, file이면 발행. 받는 쪽은 슬롯 포커스(`isFocused`)만 보고 발행 순간의 `paneTree.focusedPane`에 `openFileTab(..., reveal)` | 원본 pane이 그대로인지, layout revision |
| 열기 | `src/entities/layout/layout.query.ts` 101-104·248-262(`withCurrentWindowTarget`), Rust `crates/taide-runtime/src/layout_actions.rs` 261-300(`layout_open_tab` → `run_layout_mutation`) | 대상 파일 존재, 대상 pane 존재(mutation 잠금 아래) | revision |
| 열기 응답 | `layout.query.ts` 263-268·203-209(`openedFileTabIdOf`), 66-71(`applyFreshLayout`) | 돌려받은 layout에서 요청 pane의 활성 탭이 그 파일이면 그 탭에 `revealInTab`. 캐시보다 오래된 revision이면 캐시만 덮어쓰지 않음(reveal은 그대로) | 응답 사이의 다른 변화, 사용자가 다른 pane·탭으로 옮겼는지 |
| reveal | `src/entities/editor/reveal-registry.ts` 57-67·20-25 | 탭 id로 대기(5초). 편집기가 있으면 즉시 커서 이동·`focus()`, 없으면 그 탭이 다시 mount될 때 적용 | 탭이 지금 활성인지 |
| peek 안 F4·Shift+F4(다른 파일 참조) | Monaco `gotoSymbol/browser/peek/referencesController.js` 179-203·223-255 | `openCodeEditor` 뒤 같은 편집기면 위젯 다시 표시, 다른 편집기면 모델을 그 편집기 controller로 넘김(peek 이전) | 전역 상태 |
| 문서(hover) 파일 링크 | Monaco `browser/services/openerService.js` 79-96(`EditorOpener.open`) | `openCodeEditor({resource, selection}, getFocusedCodeEditor())` → 위 opener 경로 | 같음 |
| F8 다른 파일 문제 | Monaco `gotoError/browser/gotoError.js` 134-141 | `openCodeEditor` → 위 opener 경로, 열린 편집기에서 다음 문제로 | 같음 |
| breadcrumb 파일 | `src/widgets/editor-pane/breadcrumbs-bar.tsx` 116-117 | 클릭 순간 `currentWindowFocusedPane(layout)`에 `openFileTab(..., reveal: BREADCRUMB_FILE_REVEAL)` | 같음 |
| workspace 심볼(`#`) | `src/widgets/command-palette/command-palette.tsx` 357-360 | `openFileTab({ target: null → currentWindowFileTabPane, reveal })` | 같음 |

결론: 원본은 revision 같은 전역 변화 감지 없이 이동을 끝냅니다(메인 채택 결정 2 적용). 응답 사이 사용자가 다른 탭·pane으로 옮겨도 원본은 연 탭에 reveal을 걸어 두고, 그 탭이 보이면(5초 안) 커서를 옮기고 focus합니다.

## 3. 판정 기준 표(응답 종류 × 적용·버림)

응답 판정은 `editor-problems.rs` `destination_is_current` 한 곳이고, `reply_is_current`(파일)와 `document_reply_is_current`(untitled 포함)가 이 함수를 부릅니다.

| 응답 | 요청 때(host 열기, mutation 잠금 아래) | 응답 적용 때 | 버리는 경우 |
| --- | --- | --- | --- |
| `SymbolLocationOpened`(F12·정의/선언/구현·peek 열기·peek F4·참조 내비게이션) | 프로젝트·슬롯 열림, 창의 포커스 pane이 소유 pane이고 소유 탭이 활성. revision 비교 삭제 | `is_current_open`(같은 원본의 최신 열기 token, 취소 안 됨), `describes`(원본 문서 그대로), `reply_is_current`(돌려받은 layout에서 연 탭이 포커스 pane의 활성 탭 + 그 탭이 지금 layout에 같은 파일로 있음) | 같은 원본의 더 새 요청, 원본 문서 변경, 연 탭 닫힘, 프로젝트 닫힘, 앱 종료 중 |
| `DocumentationFileOpened`·`BreadcrumbOpened`(`apply_current_file_link_reply`) | 문서 링크: 원본 pane 포커스 + 원본 탭 활성(`view_key_is_active`). breadcrumb: pane의 활성 탭이 원본 탭·경로(`Source::is_active`) | `reply_is_current` | 연 탭 닫힘, 프로젝트 닫힘, 앱 종료 중 |
| `WorkspaceSymbolOpened`(`apply_current_file_link_reply`) | 프로젝트·슬롯 열림, 창 포커스 pane이 요청 때와 같고 대상 pane이 있음. revision 비교 삭제 | `reply_is_current` | 같음 |
| `MarkerOpened`(F8 다른 파일·untitled) | 원본 편집기 활성(`source_is_active`) | `accepts`(token), `document_reply_is_current`, `State::opened`의 돌려받은 layout 확인 | 더 새 요청, 연 탭 닫힘, 프로젝트 닫힘, 종료 중 |
| (변경 없음) `ProblemOpened`·`TerminalFileOpened`·`SearchMatchOpened`(`apply_file_link_reply`) | 각 host 함수 그대로 | 판정 없이 현재 layout 적용, reveal은 탭 존재로 판정(`Reveals::queue`의 `is_live`) | 연 탭 닫힘(reveal 안 걸림) |

적용하는 경우 `controller.apply_layouts(opened.layout)`는 오래된 revision이면 건너뜁니다(`native/taide-native-ui/src/controller.rs` 152-168, 원본 `applyFreshLayout`과 같음). reveal·이동 대기는 탭 id로 걸고 그 탭이 그려질 때 소비합니다(`editor_reveal.rs` `Reveals`, `editor-locations.rs` `queue_navigation`), 원본 `revealInTab`과 같은 모양입니다.

## 4. 원인과 수정

### 4.1 원인

- 요청 때: `symbol-location-host.rs` 71행과 `workspace-symbol-host.rs` 76행이 `layout.revision == request.revision`을 요구했습니다. `activate_tab`(`crates/taide-layout/src/service.rs` 772-784)을 비롯한 모든 layout 변이가 revision을 올리므로 원본 pane·탭이 그대로여도 실패해 오류 toast가 떴습니다. workspace 심볼의 revision은 UI 스냅샷 값이라 스냅샷이 늦기만 해도 실패할 수 있었습니다.
- 응답 때: `reply_is_current`·`document_reply_is_current`가 현재 layout 전체가 열기 결과 layout과 같을 때만 적용했습니다. 열기 뒤 어떤 변이든 끼면 응답을 조용히 버려, 탭은 열렸는데 이동·peek 이전만 빠졌습니다.

### 4.2 수정

- 요청 때: revision 비교를 지우고 pane·탭 확인만 남겼습니다. `symbol_location_host::Request.revision`, `workspace_symbol_host::Request.revision` 필드를 지우고, 요청을 만드는 세 곳(`editor-locations.rs` `Provider::open`, `domains/editor.rs` `request_window` 두 호출, `domains/commands.rs` `OpenWorkspaceSymbol`)에서 값을 넣지 않습니다. `request_window`는 scope만 돌려줍니다(프로젝트가 닫혔으면 여전히 `None`).
- 응답 때: `destination_is_current`(돌려받은 layout에서 연 탭이 포커스 pane의 활성 탭이고 같은 문서 + 지금 layout에 그 탭이 같은 문서로 있음) 한 곳으로 모았습니다. 탭·문서 대조는 `holds_document`, 돌려받은 layout 확인은 `destination_is_active(layout, pane, tab, key)`로 `State::opened`와 같이 씁니다.
- `domains/commands.rs`는 commands 영역 파일이지만 지운 필드를 채우던 한 줄만 지웠습니다(최소 변경).

### 4.3 기존 검사의 기대값 변경(원본 근거 2절)

| 검사 | 바꾼 것 |
| --- | --- |
| `symbol_location_host::tests::peek_위치_host는_소유_닫힘과_늦은_레이아웃의_파일_열기를_거절한다` | '늦은 레이아웃' 사례를 revision 증가에서 소유 pane 포커스 이동(주 창·보조 창)으로 바꿈 |
| `symbol_location_host::tests::위치_host는_취소_프로젝트_닫힘_탭_교체_레이아웃_변경과_루트_밖_대상을_거절한다` | case 3을 revision 증가에서 포커스 pane 이동으로 바꿈 |
| `workspace_symbol_host::tests::workspace_host는_잠금대기후_닫힌_대상_pane_바뀐_포커스_프로젝트_창_슬롯과_경계밖_파일을_거절한다`(옛 이름 `…바뀐_pane_세대_…`) | case 0을 revision 증가에서 대상 pane 닫힘으로 바꾸고 이름을 실제 사례에 맞춤 |
| `workspace_symbol_host::tests::workspace_host는_현재창의_기존_고정탭과_preview_및_utf16_reveal을_보존한다` | 요청 뒤 포커스 pane의 탭 활성화(revision 증가)가 있어도 열림을 단언, 응답 판정은 활성화 뒤 적용·탭 닫힘 뒤 버림으로 바꿈 |
| `breadcrumb_host::tests::breadcrumb_실제_preview와_기존탭_1대1_reveal은_보조창과_다른_pane_프로젝트를_보존한다` | 응답 판정을 활성화 뒤 적용·탭 닫힘 뒤 버림으로 바꿈 |
| `editor_problems::tests::문제_응답은_연_탭이_현재_layout에_남아_있을_때만_적용하고_보조창의_입력원을_확인한다`(옛 이름 `…현재_layout과_같을_때만_…`) | 같음 |
| 새 단위 검사 `symbol_location_host::tests::위치_host와_응답_판정은_원본_pane과_탭이_그대로면_무관한_레이아웃_변경을_넘기고_연_탭이_닫히면_버린다` | 요청 뒤 소유 탭 활성화 → 열림, 응답 뒤 활성화 → 적용, 탭 닫힘·프로젝트 닫힘 → 버림(주 창·보조 창) |

옛 단위 검사는 지운 `revision` 필드로 요청을 만들었으므로 고치기 전 코드로는 새 단위 검사가 컴파일되지 않습니다. 고치기 전 실패 기록은 5.1절의 실제 App 검사가 근거입니다.

## 5. 실패 → 통과 기록

### 5.1 고치기 전(실제 App 검사 7개, `--test-threads=2`)

명령: `cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> -- open_and_go_tests --test-threads=2`

- 결과 `test result: FAILED. 2 passed; 5 failed`(31.58초). 실패 다섯은 모두 이동 대기 시간 초과입니다.
    - `실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다`: `phase=definition navigation`(첫 반복 = 열기 앞)
    - `실제_peek의_다른_파일_참조_이동은_열기_뒤에_낀_탭_활성화와_무관하게_이동하고_peek을_옮긴다`: `phase=peek reference navigation`
    - `실제_workspace_심볼_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_심볼_위치로_이동한다`: `phase=workspace symbol navigation`(첫 반복 = 열기 앞)
    - `실제_문서_링크_파일_열기는_열기_뒤에_낀_탭_활성화와_무관하게_링크_위치로_이동한다`: `phase=documentation link navigation`
    - `실제_breadcrumb_파일_열기는_열기_뒤에_낀_탭_활성화와_무관하게_파일_처음으로_이동을_예약한다`: `breadcrumb reveal`(`expect` 실패, reveal이 걸리지 않음)
    - 통과 둘은 기존 동작을 지키는 (c)(d) 검사입니다: `실제_정의_이동의_열기가_잠금을_기다리는_동안_같은_원본의_새_요청이_오면_옛_열기는_적용하지_않는다`, `실제_정의_이동은_응답_적용_전에_대상_탭이_닫히면_이동을_버리고_원본_탭을_보존한다`.
- 정의 이동과 workspace 심볼은 첫 반복(열기 앞)에서 멈추므로, 반복 목록을 임시로 열기 뒤 하나로 줄여 다시 돌렸습니다: `test result: FAILED. 0 passed; 2 failed`(둘 다 이동 대기 시간 초과). 목록은 되돌렸습니다.

### 5.2 고친 뒤

- 같은 명령: `test result: ok. 7 passed; 0 failed`.
- 관련 필터(고치기 전 기준 `58 passed`): `-- symbol definition link breadcrumb workspace --test-threads=2` → `61 passed; 0 failed`(새 검사 3개가 필터에 걸림).
- 단독 30회(`docs/utils/2026-12-14-native-app-test-repeat.sh`, 필터 `open_and_go_tests symbol_location_host workspace_symbol_host breadcrumb_host editor_problems`, `--test-threads=4`): `summary: 30 ok, 0 failed`(매회 `29 passed`, 1.69~1.88초).
- `cargo fmt -- --check`(앱): `cargo fmt`로 새 검사 파일·`editor-problems.rs`·`workspace-symbol-host-tests.rs`의 줄바꿈만 바뀐 뒤 종료 0. `cargo clippy --all-targets --no-deps -- -D warnings`(앱): 종료 0(출력의 경고는 vendor crate 빌드 경고).
- 앱 lib 전체 저우선순위: 6절.

## 6. 앱 lib 전체 실행

명령: `taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>`(다른 lane 빌드 중, load average 9~12). 앞 묶음(exit) 4-thread 기준은 `1363 passed`이고 이 묶음이 검사 8개(실제 App 7, 단위 1)를 더해 1371개입니다.

- 실행 1: `test result: FAILED. 1367 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 424.11s`. 실패 넷은 `typescript_tests::실제_app_ts_large_등급…`(`phase=built-in typescript service before the large tier`), `…ts_빠른수정은…`(`phase=typescript syntax markers`), `…ts_섞인_줄바꿈…`(`phase=mixed line ending syntax marker`), `search_panel_tests::실제_app_보조_창_검색_보기의_일치는…`(`auxiliary-window-tests.rs:122:9: phase=auxiliary results`)입니다. 모두 내장 TS 서비스 준비·보조 창 검색 결과 대기 단계의 시간 초과이고 이 묶음이 바꾼 경로(열기 요청·응답 판정)에 닿기 전이며, 앞 묶음 4.4절 실행 3의 부하 흔들림 목록과 같습니다. 네 검사를 `--test-threads=1`로 다시 돌려 `4 passed; 0 failed`였습니다.
- 실행 2: `test result: FAILED. 1370 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 389.18s`. 실패 하나는 실행 1과 같은 `typescript_tests::실제_app_ts_large_등급…`(`phase=built-in typescript service before the large tier`, 내장 TS 서비스 시작 대기)이고 단독 재실행 `1 passed`입니다. 같은 시간에 다른 lane(fix-desktop-8)의 앱 검사가 돌았습니다(`ps`에 그 lane 검사 프로세스 120~270% CPU).
- 실행 3: `test result: FAILED. 1367 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 440.40s`. 실패 넷은 실행 1과 같은 네 검사, 같은 단계입니다. 네 검사를 `--test-threads=1`로 다시 돌려 `4 passed; 0 failed`(5.15초)였습니다.
- 판정: 완료 조건인 "전체 저우선순위 한 번 실패 0"은 세 번 모두 만족하지 못했습니다. 세 번의 실패는 모두 내장 TS 서비스 시작(`typescript_tests` 3개)과 보조 창 검색 결과(`search_panel_tests` 1개) 대기 단계의 부하 흔들림이고, 앞 묶음(exit) 4.4절 실행 3과 `fix-desktop-flaky-editor` 5.1절 목록에 이미 있는 검사이며, 단독 재실행에서 매번 통과했습니다. 이 묶음이 바꾼 열기 요청·응답 판정 경로에 닿지 않습니다. 새 검사와 고친 검사는 세 번 모두 통과했습니다. 남은 일은 10절 테스트 부채에 적었습니다.
- 새 검사 7개와 고친 단위 검사는 세 실행에서 모두 통과했습니다. 휴지통 검사는 lib에 없고(`--skip` 인자는 무해), `tests/explorer-delete.rs`는 실행하지 않았습니다.
- 정정(리뷰 반영): 위 세 실행과 5.2절 단독 30회는 모두 `--test-threads=4` 이하입니다. 뒤 overload 묶음의 16-thread 실행 A(overload QA 6.1절)에서 새 검사 `실제_정의_이동은_열기_앞뒤에_낀_탭_활성화와_무관하게_대상_탭의_정의로_이동한다`가 `application-open-and-go-tests.rs:209:10: mutation lock after open: Elapsed(())`로 실패했습니다. 원인은 검사 결함(프레임을 멈춘 동안 파일 관찰 응답이 mutation 잠금을 쥠)이고 11절에서 결정적으로 재현해 고쳤습니다.

## 7. 검사 설계

- 새 검사 파일 `native/taide-native-app/src/application-open-and-go-tests.rs`는 `domains/editor.rs` 끝에 선언했습니다(공용 `application.rs` 대신 영역 파일). fixture는 `inlay_hints_tests::fixture_with_provider`(LSP mock `--native-locations-cross-file`: current.rs의 정의가 peek.rs 1:4, `--native-workspace-symbols-folding-highlights`: current.rs 1:4)를 재사용합니다.
- 진입 경로: F12·F4는 실제 키 입력(`egui::Event::Key`), peek는 팔레트 `monaco.editor.action.peekDefinition`, workspace 심볼은 팔레트 `#` 목록 + Enter입니다. 문서 링크와 breadcrumb은 UI 클릭 대신 UI가 만드는 것과 같은 host 명령(`FileRequest::new`, `breadcrumbs::Source`)을 앱 `submit`으로 보내고, 응답은 실제 bridge → `poll` → `apply_editor_reply` → `apply_current_file_link_reply`를 지납니다(클릭 → 명령 생성 경로는 기존 editor-89·editor-71 검사).
- 순서 주입(sleep·재시도 없음):
    - 열기 앞: 검사가 mutation 잠금을 쥔 채 F12(또는 Enter)를 누르고, `editor_locations.current(source).model`이 생길 때까지(= 같은 logic 호출에서 열기 명령 제출) 프레임을 돌립니다. host 작업자는 순차이고 열기는 잠금을 기다립니다. 그 상태에서 같은 잠금 아래 활성화 변이 본문(`run_layout_mutation`과 같은 `activate_tab` + `finish_mutation`)을 실행하고 잠금을 놓습니다. 활성화가 열기보다 먼저 잠금을 얻은 순서입니다.
    - 열기 뒤·응답 앞: 열기 명령을 보낸 뒤 프레임을 돌리지 않고(응답은 logic의 `poll`에서만 소비) layout에 열기 결과(원본 pane의 활성 탭이 대상 파일, 또는 revision 증가)가 보일 때까지 기다린 다음, 잠금을 얻어 같은 활성화 변이를 실행합니다. 그 뒤 logic+paint로 응답을 소비합니다.
    - controller `ShellMutation::ActivateTab`을 쓰지 않은 이유: 새 탭이 그려지면 그 문서 적재 응답(`PreparedDocument`, `native/taide-native-ui/src/document_admission.rs` 11-17행의 `guard: OwnedMutexGuard`)이 logic의 응답 소비 때까지 mutation 잠금을 쥡니다. paint만 돌리면 controller 활성화가 잠금에서 멈추고(임시 진단: `lock_free=false pending_replies=Some(2)`, 진단은 지움), logic을 돌리면 열기 응답까지 소비해 "응답 앞" 순서를 만들 수 없습니다. 활성화 본문은 controller 경로의 `layout_activate_tab`과 같은 함수이고, 빠진 것은 그 앞의 view-state 캡처(또 하나의 무관한 layout 변경)입니다.
- (c) 더 새 요청: 잠금을 쥔 채 F12로 열기를 보내고, 같은 원본에서 peek 정의(더 새 같은 종류 요청)를 연 뒤 잠금을 놓습니다. 옛 열기는 host에서 취소로 끝나고(`is_cancelled`), 응답은 `is_current_open`이 거짓이라 버립니다. peek 미리보기는 host의 `ReadPeekModels` 응답이 필요하고 host 작업자는 순차라, 미리보기가 생겼으면 옛 열기 응답은 이미 소비됐습니다. 원본 탭이 활성 그대로, peek.rs 탭 없음, toast 변화 없음을 단언합니다.
- (d) 대상 탭 닫힘: 열기 뒤·응답 앞에 실제 `Command::CloseTab`을 보내 대상 탭을 닫고(view-state flush를 위해 paint만 돌림) 응답을 소비합니다. 이동·reveal 대기가 없고 원본 탭·caret 그대로, toast 변화 없음을 단언합니다.
- toast는 검사 시작 때의 보이는 toast 제목 목록과 끝의 목록을 비교합니다(열기 실패 오류 toast가 없음).

## 8. 원본과 다르게 둔 점

- 요청 때 원본 pane·탭 확인(메인 채택 결정 2): F12 뒤 host 열기 전에 사용자가 실제로 다른 pane이나 탭으로 옮겼으면 native는 지금처럼 열기를 거절하고 오류 toast를 냅니다. 원본은 다른 pane으로 옮기면 발행 순간의 포커스 pane에 열고(`editor-area.tsx` 348-351), 같은 pane의 탭을 바꾸면 key 없는 `CodeEditor`(`editor-pane.tsx` 417)에 다른 path가 들어가 Monaco가 결과를 버리는 것으로 읽힙니다(`goToCommands.js` 96-100, 실기 미확인). 결정 2가 요청 때 확인을 명시해 이 묶음에서는 바꾸지 않았고 테스트 부채에 적었습니다.
- 같은 원본의 더 새 요청(메인 채택 결정 4): 옛 열기가 끝난 뒤·응답 적용 앞에 같은 원본에서 새 요청이 오면 옛 응답의 이동을 버립니다(연 탭은 남음). 원본은 이미 보낸 열기의 reveal을 그대로 겁니다. 원본 편집기가 다른 탭에 가려지는 일반 이동에서는 그 창이 거의 없고(새 요청이 가려진 원본에서 나올 수 없음), 옆 열기처럼 원본이 계속 보일 때만 생깁니다. 새 요청이 열기 전에 오면 옛 열기는 host에서 취소되어 탭도 열리지 않습니다.

## 9. 사용자 실기 항목

- 느린 기기(또는 무거운 작업 중)에서 탭을 누르자마자 F12로 다른 파일의 정의로 이동: 대상 탭이 열리고 정의 줄로 이동하며 오류 toast가 없어야 합니다.
- 다른 파일을 가리키는 참조 peek을 연 상태로 탭을 누르자마자 F4: 다음 참조 파일로 이동하고 peek이 따라와야 합니다(앞 lane `fix-desktop-flaky-editor` 8절 항목).
- 편집 중(dirty 표시가 바뀌는 중) breadcrumb 파일 메뉴·hover 파일 링크·`#` 심볼로 다른 파일 열기: 각 위치로 이동해야 합니다.
- 근거: 7절의 순서 주입 실제 App 검사. 실제 OS 입력과 체감 지연은 자동 검사로 대신하지 않았습니다.

## 10. 테스트 부채

- F8 다른 파일 문제 이동(`MarkerOpened`)은 같은 판정 함수를 쓰지만 실제 App 순서 주입 검사가 없습니다(단위 검사 `문제_응답은_연_탭이_현재_layout에_남아_있을_때만_…`만). 재현 조건: 다른 파일 진단이 있는 상태에서 F8 열기 뒤·응답 앞 활성화. 실행이 필요해지는 때: F8 경로를 바꿀 때.
- 실제 controller `ShellMutation::ActivateTab`(view-state 캡처 포함)으로 "응답 앞" 순서를 만드는 검사는 7절 이유로 없습니다. 남은 위험: 캡처의 `apply_to`가 만드는 변화도 같은 종류의 revision 변화라 판정 결과는 같다고 봅니다.
- 문서 링크·breadcrumb 검사는 클릭 대신 같은 host 명령을 보냅니다(7절).
- 응답 전에 사용자가 다른 탭으로 옮겨 연 탭이 가려진 경우(이동 대기가 TTL 안에 그 탭이 다시 보일 때 적용) App 검사가 없습니다. 원본 `revealInTab` 대기와 같은 모양이라는 것은 코드 대조(3절)입니다.
- 8절의 요청 때 원본 pane 차이는 원본 동작(다른 pane에 열기, 같은 pane 탭 전환은 조용히 취소)을 실기로 확인하지 않았습니다.
- 앱 lib 전체 저우선순위 실패 0 실행을 얻지 못했습니다(6절). 재현 조건: 다른 lane의 앱 검사가 함께 도는 `taskpolicy -b … --test-threads=4`. 남은 위험: `typescript_tests` 3개(내장 TS 서비스 시작)와 `search_panel_tests::실제_app_보조_창_검색_보기의_일치는…`가 재시도 없는 게이트에서 흔들릴 수 있음. 실행이 필요해지는 때: 메인 병합 게이트(부하 없는 실행) 또는 다음 흔들림 묶음.
- (닫음, 11절) 새 검사 7개가 프레임을 멈춘 동안 파일 관찰 응답이 쥔 mutation 잠금을 기다리던 검사 결함: 16-thread 실행 A의 `mutation lock after open: Elapsed(())`.
- (남음, 11.5절) 시작 감시자 복원이 잠금을 놓은 뒤 `FsRescanRequired`를 publish하는 순간과 검사의 정착 확인 사이의 이론상 경합. 일어나면 `settle_without_frames`의 전제 단언이 원인 메시지로 실패합니다(매달리지 않음). 같은 경합이 overload QA 9절 거절 캐시 검사에도 남아 있습니다. 실행이 필요해지는 때: 복원 완료 신호를 확보할 때(후속 항목).

## 11. 리뷰 반영(2026-12-15): 새 검사 7개의 mutation 잠금 교착

### 11.1 지적과 코드 확인

리뷰 차단 지적: 새 검사 7개가 잠금을 얻거나 프레임을 멈추기 전에 시작 감시자 복원과 늦은 파일 관찰을 정착시키지 않아, 프레임을 멈춘 사이 관찰 응답이 잠금을 쥔 채 남고 열기 뒤 반복은 `Elapsed`, 열기 앞 반복과 더 새 요청 검사는 시간 제한 없는 `block_on(begin_mutation())`에서 영구 대기할 수 있다. 실제 코드로 확인한 경로:

- fixture(`application-inlay-hints-tests.rs` `fixture_with_ports` 452~459행)는 `document`·`provider` 준비만 기다립니다. 감시자 복원은 `NativeApplication::new`가 `RestoreWatchers`를 제출하고(`application.rs` 403~405행) 별도 task가 attach 뒤 잠금을 놓고 `FsRescanRequired`를 publish합니다(`domains/explorer_search.rs` 270~291행, `projects.rs` 67~90·128·177행). 검사가 기다리지 않으므로 그 rescan과 실제 감시자 이벤트는 검사 도중 언제든 옵니다.
- 이벤트는 logic의 `tick_explorer_search_trees`(`application.rs` 1240행, `domains/explorer_search.rs` 1290~1314행)가 `queue_project_observations`(`domains/editor.rs` 5604~5619행)로 열린 문서 관찰을 걸고, paint의 `flush_observations`(`application.rs` 2229행, `domains/editor.rs` 5621~5657행)가 `ObserveFile`을 제출합니다.
- host 작업자는 순차이고(`host.rs` 250~272행), `ObserveFile`(`domains/editor.rs` 514~521행)은 `prepare_document`(`file_sync.rs` 11~35행) → `prepare_opened_document`가 `begin_owned_mutation`으로 잡은 guard를 `PreparedDocument`에 넣어 응답으로 보냅니다(`native/taide-native-ui/src/document_admission.rs` 11~17·162~170행). guard는 logic이 응답을 소비해 `commit_observation`(같은 파일 50~63행)을 부를 때만 풀립니다.
- 그래서 프레임을 멈추기 직전 paint가 열기 명령 뒤에 `ObserveFile`을 제출하면, 열기는 끝나지만 관찰 응답이 잠금을 쥔 채 채널에 남습니다. 열기 뒤 반복의 `activate_after_open`은 10초 뒤 `Elapsed`, 열기 앞 반복의 무제한 `block_on`은 끝나지 않습니다. 지적이 맞습니다.

### 11.2 결정적 재현(임시 검사, 지움)

명령: `cargo test --quiet --manifest-path <앱> --lib --locked --offline --target-dir <lane target> -- temp_diag_ --test-threads=2 --nocapture`. 늦은 rescan이 마지막 logic에서 소비된 효과를 `application.queue_project_observations(&project)`로 같은 자리에 넣었습니다(sleep·재시도 없음).

| 임시 검사 | 주입 | 고치기 전 helper 결과 |
| --- | --- | --- |
| 열기 뒤 | F12 뒤 열기 명령을 제출한 logic 바로 다음에 관찰을 걸고 paint 한 번, 그 뒤 프레임 없이 기존 `settle_without_frames`·`activate_after_open` | `panicked at src/domains/../application-open-and-go-tests.rs:209:10: mutation lock after open: Elapsed(())`(16-thread 실행 A와 같은 줄·메시지), 진단 `observing={DocumentId(1)}` |
| 열기 앞 | 관찰을 걸고 `focus_body`(paint)로 제출, 관찰 응답 도착(`pending_replies=Some(1)`) 뒤 프레임 없이 잠금 시도 3초 | `Err(Elapsed(()))`. logic 한 번 뒤 같은 시도 `Ok(())`, `observing={}`. 응답이 잠금을 쥔 것이고 옛 무제한 `block_on`은 여기서 끝나지 않음 |
| 실제 감시자 | `settle_startup_observations` 뒤 프로젝트에 파일 하나를 씀 | 프레임을 돌리는 동안 `observing={DocumentId(1)}`. 이 fixture의 실제 감시자 이벤트가 열린 문서 관찰을 만듦 |

16-thread 실행 A의 실패가 시작 복원 rescan과 실제 감시자 이벤트 가운데 어느 쪽에서 왔는지는 그 실행 기록으로 가릴 수 없습니다. 둘 다 같은 경로(관찰 → 잠금 쥔 응답)로 이어지고 11.3절 수정은 둘 다 막습니다.

### 11.3 수정(검사 파일 `application-open-and-go-tests.rs`만)

- `quiesce_file_observations`: `settle_startup_observations`(복원 감시자 부착 → 잠금 해제 → 관찰이 빔) 뒤 그 프로젝트의 실제 감시자를 떼고(`watchers.remove`) `watcher_stops.wait_for_idle()`로 정지를 기다린 다음, 떼기 전에 기록된 이벤트까지 소비해 관찰이 빌 때까지 프레임을 돌립니다. file-loading 검사(`application-file-loading-tests.rs` 97~112행)와 같은 방식에 마지막 대기를 더했습니다. 7개 검사 모두 fixture 직후 부릅니다.
- `acquire_mutation`: 잠금을 `begin_owned_mutation`을 spawn한 획득으로 얻고, 얻을 때까지 `wait`로 프레임을 돌립니다(`DEADLINE` 그대로). 열기 앞 반복 둘(정의·workspace 심볼)과 더 새 요청 검사의 무제한 `block_on(begin_mutation())`을 바꿨습니다. 프레임이 도는 동안 잠금을 쥔 응답은 소비되므로 영구 대기가 없습니다.
- `settle_without_frames` 시작에 전제 단언을 넣었습니다: 프레임을 멈추는 순간 대기·진행 중인 파일 관찰이 없어야 합니다. 열기 뒤 반복은 설계상 응답을 소비하지 않아야 해서 프레임을 돌릴 수 없으므로, 남은 경합(11.5절)이 생기면 10초 잠금 대기 대신 원인을 적은 메시지로 바로 실패합니다.
- `activate_after_open`의 실패 메시지에 `pending_replies`를 더했습니다(대기 시간은 그대로).
- 대기 시간·재시도·sleep·`#[ignore]`·단언 약화는 쓰지 않았습니다. 제품 코드는 바꾸지 않았습니다.

### 11.4 고친 뒤

| 임시 검사(같은 주입, 지움) | 결과 |
| --- | --- |
| 열기 뒤 | `panicked at src/domains/../application-open-and-go-tests.rs:133:5: phase=definition opened; a file observation would hold the mutation lock while frames stop: pending={}; observing={DocumentId(1)}`(10초 대기 없이 원인 메시지). 실제 검사에서는 `quiesce_file_observations`가 이 주입의 근원(복원 rescan, 실제 감시자)을 막습니다 |
| 열기 앞 | `quiesce_file_observations` 뒤 같은 주입, 관찰 응답 도착 뒤 `acquire_mutation`: 잠금 획득, `observing={}`(프레임이 응답을 소비) |
| 실제 감시자 | `quiesce_file_observations` 뒤 파일을 쓰고 2초(495프레임) logic+paint: 모든 프레임에서 대기·진행 중 관찰 없음 |

- 실제 검사: `-- open_and_go_tests editor_problems --test-threads=2` → `test result: ok. 14 passed; 0 failed`(새 검사 7개 + `editor_problems` 7개).
- 반복: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> open_and_go_tests 30 4` → `summary: 30 ok, 0 failed`(매회 `7 passed`, 1.79~1.84초).
- 16-thread 앱 lib 전체: 11.6절.
- `cargo fmt --manifest-path <앱> -- --check`: 종료 0.
- 비차단 지적 반영: `editor-problems.rs`의 `reply_is_current`·`document_reply_is_current`에 새로 붙였던 `///` 주석(pub(crate), 공개 API 아님)을 지웠습니다. 설명은 이 문서 3절에 있습니다.

### 11.5 남은 것

- 시작 감시자 복원은 감시자를 넣고 잠금을 놓은 뒤(`projects.rs` 177행) 같은 poll 안에서 `invalidate_status`와 `FsRescanRequired` publish를 합니다(같은 파일 78~84행, 사이에 await 없음). 복원 스레드가 그 사이에서 OS에 밀려나 있는 동안 검사가 잠금 해제와 관찰 비움을 모두 확인하고 지나가면 rescan이 뒤늦게 올 수 있습니다. 감시자를 뗀 뒤 남은 근원은 이것 하나이고, 그 rescan이 프레임을 멈추기 직전 logic에서 소비될 때만 위험합니다. 일어나면 전제 단언이 원인 메시지로 실패합니다. 복원 완료를 알리는 신호(task 이름별 완료, 이벤트 구독)가 지금 없어 검사만으로 닫지 못했습니다. 제품 쪽 신호가 필요하므로 이 lane에서 만들지 않았습니다(후속 항목, overload QA 9절 거절 캐시 검사와 같음).
- d4-open-and-go 판정은 fixed를 유지합니다. 제품 경쟁 창 수정(4~6절)과 이번 검사 교착 수정은 모두 결정적 재현 → 수정 → 통과 근거가 있고, 남은 것은 위 이론상 경합의 진단 메시지화입니다.

### 11.6 16-thread 앱 lib 전체

명령: `taskpolicy -b cargo test --manifest-path <앱> --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=16`(앱 lib에 휴지통 검사가 없어 `--skip` 생략, `tests/explorer-delete.rs`는 실행하지 않음, 다른 lane 검사·빌드와 동시).

- 결과: `test result: FAILED. 1356 passed; 15 failed; 0 ignored; 0 measured; 0 filtered out; finished in 211.95s`.
- `open_and_go_tests` 7개는 모두 `ok`입니다(overload 실행 A에서 실패하던 정의 이동 검사 포함). `file_loading_tests::실제_거절_캐시는_…`, `claude_history_tests` 9개도 `ok`입니다.
- 실패 15: `typescript_tests` 13(`application-inlay-hints-tests.rs:106:5`·`application-json-tests.rs:70:13`, 내장 TS 서비스 지연, overload QA 4.2절 deferred), `search_panel_tests::실제_app_보조_창_검색_보기의_일치는_…`(`application-auxiliary-window-tests.rs:122:9: phase=auxiliary results`), `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_…`(`application-startup-tests.rs:47:5: phase=active-documentation-before-exit`, exit QA 5.1절에 있던 과부하 실패). 앞의 둘이 아닌 두 검사를 `--test-threads=1`로 다시 돌려 `2 passed; 0 failed`였습니다. 모두 이 묶음이 바꾼 검사 파일을 지나지 않습니다.
- 한 번의 16-thread 실행 통과는 경합이 사라졌다는 증명이 아닙니다. 근거는 11.2·11.4절의 결정적 재현과 고친 뒤 결과입니다.
