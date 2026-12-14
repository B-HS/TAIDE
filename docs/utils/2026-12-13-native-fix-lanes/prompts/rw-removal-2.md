# lane rw-removal-2 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/rw-removal-2.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/rw-removal-2.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `e02a088e`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal`(브랜치 `lane/rw-removal-2`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:rw-removal-2:followup (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal-2" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal-2) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal-2)의 범위
rw-removal lane(2026-12-14, 커밋 e02a088e)의 후속입니다. 작업 위치는 같은 worktree 이고 브랜치 이름은 lane/rw-removal 입니다(위 '작업 위치'의 브랜치 표기는 이 lane 이름으로 만들어진 것이므로 무시합니다). 사용자 결정은 docs/acknowledge/2026-12-14-native-remote-removal.md(native 원격 전체 삭제)이고, 앞 단계의 QA 는 docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md, -server.md, -prune-docs.md 입니다. 세 문서를 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 세 QA 문서를 읽습니다.

앞 단계는 리뷰를 통과했고 남긴 것은 두 종류입니다. (1) 원격만 쓰던 코드인데 지시의 보존 조건 때문에 남긴 것, (2) 원격 경로로만 단언하던 데스크톱 동작의 검사를 옮기지 않고 지운 것. 이 lane 은 그 둘을 처리합니다. 원격과 무관한 코드는 고치지 않고, 데스크톱 동작을 바꾸지 않습니다.

## 메인 채택 결정
1. 제품 호출처가 삭제된 원격(브라우저 클라이언트 crate 또는 앱의 원격 서버)뿐이었던 항목은 지웁니다. 그 항목만 검사하던 검사도 함께 지웁니다. 이유: 사용자 결정의 범위가 '원격 클라이언트만 쓰던 코드'까지이고, 앞 단계의 보존 조건(원격 lane 커밋이 더한 것만, '터미널 입력' 보존)은 데스크톱 공용 코드를 지키려던 것이지 원격 전용 코드를 남기려던 것이 아닙니다.
2. 판정 방법: 항목마다 rg 로 저장소 전체(native/vendor 제외)의 호출처를 찾아 표로 적습니다. 데스크톱 제품 경로(main.rs → NativeApplication 에서 닿는 코드)가 쓰면 남깁니다. 호출처가 검사뿐이면, 그 검사가 데스크톱 제품 코드의 동작을 단언하는 데 그 항목을 도구로 쓰는 것인지(남김) 그 항목 자체만 단언하는 것인지(함께 지움) 구분합니다.
3. 지워진 검사가 단언하던 데스크톱 동작은 데스크톱 경로의 검사로 옮깁니다. 원래 단언을 약하게 만들지 않습니다. 원래 검사 본문은 이 lane 의 예외 2번으로 읽습니다.
4. 파일 전체를 지워야 하면 mod 선언을 지우고 QA 의 '메인이 지울 파일' 절과 unresolved 에 'delete: <경로>' 로 적습니다(작업자는 파일을 지울 수 없음).

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)을 고치고 있습니다. 이 파일들에는 새 검사를 더하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재, preview_spreadsheet_html.rs 를 고칩니다. 그 파일들은 건드리지 않습니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 지운 코드 때문에 쓰이지 않게 된 의존이 있으면 지우지 말고 unresolved 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 앞 단계에서 삭제됐습니다. 'UI crate 를 바꾸면 remote-web wasm check' 규칙은 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 가운데 남아 있는 것>' 로 실행합니다(이름 필터 제한의 예외). (2) 지워진 파일의 내용은 'git -C <worktree> show ca93f3c2:<저장소 상대 경로>' 로 읽습니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts' 를 실행해도 됩니다.

# 이번 묶음 (rw-removal-2 1/1: followup)
대상 ID: removal2-ui-terminal, removal2-leftover-api, removal2-test-ports, removal2-test-cleanup, removal2-docs, removal2-font-notice
removal2-ui-terminal: native/taide-native-ui/src/terminal_surface.rs 의 show_grid, encode_event, encode_events, InputState, terminal_size, INPUT_BYTES, cell_size 와 브라우저용 ctrl·IME·paste 단위 검사를 메인 채택 결정 1·2번으로 판정해 지웁니다(prune-docs QA 2.4절 첫 행이 남긴 것). 데스크톱 터미널(native/taide-native-app/src/terminal_surface.rs 와 그것이 부르는 UI crate 항목)이 쓰는 것은 남깁니다. 지우기 전에 UI crate 와 앱의 터미널 검사 개수를 적고, 지운 뒤 데스크톱 터미널 검사가 같은 수로 통과하는지 확인합니다.

removal2-leftover-api: 같은 판정을 남은 후보에 적용합니다. (a) UI crate snippet-catalog 의 disconnected·reconnect 항목(prune-docs QA 2.4절), (b) 앱의 terminal_host::Hub::spawn_observed_with_initial_sink 와 terminal_dispatch 의 Renderer·ObservePorts 경로(server QA 10절: 제품 호출처가 원격뿐이고 통합 검사가 씀), (c) 세 QA 문서의 '남긴 것' 표에 있는 나머지 항목. 항목마다 호출처 표와 판정(지움 또는 남김과 이유)을 QA 에 적습니다. web-time 시계, 찾기 시계 주입, native-host feature 처럼 데스크톱이 쓰는 것은 남깁니다.

removal2-test-ports: 앞 단계가 지운 검사 가운데 데스크톱 동작을 단언하던 것을 데스크톱 경로로 옮깁니다.
- 삭제된 native/taide-native-app/src/remote-utilities-tests.rs 의 세 검사가 system-usage.rs 의 collect_breakdown·collect_usage·domain_label_providers 를 단언했습니다: label provider 호출 순서(root → terminal → agent → lsp → cpu → records), 첫 sample 의 CPU null, 종료 뒤 Forbidden, production label_providers 3개와 빈 결과, pid 실패 전파, 취소된 waiter 뒤 worker 회수. Ports 에 가짜 provider 를 넣어 system-usage-tests.rs 로 옮깁니다.
- 삭제된 검사 '실제_프로젝트_닫힘은_위치_디스크_저장_오류에서_본문을_보존하고_재시도한다': 원격 project_close 대신 HostCommand::Shell(Command::CloseProject)(같은 lane 이 application-file-loading-tests.rs 에서 쓴 방법)로 같은 단언을 합니다.
- 삭제된 검사 '실제_remote_탭_명령과_프로젝트_종료는_최신_본문_위치를_보존한다' 가운데 '프로젝트 닫기가 위치를 flush 한다'는 데스크톱 단언 부분.
- server QA 7절의 테스트 부채에 적힌 다른 항목이 있으면 같은 방법으로 옮깁니다.
옮긴 검사마다 원래 검사 이름, 새 검사 이름과 파일, 옮긴 단언 목록을 QA 표로 적습니다. 데스크톱 경로로 단언할 방법이 없는 것은 옮기지 않고 이유와 함께 테스트 부채로 남깁니다. 새 실제 App 검사는 '경계'에 적힌 파일이 아닌 곳에 둡니다.

removal2-test-cleanup: native/taide-native-app/src/application-view-state-tests.rs 의 '실제_host_프로젝트_열기는_최신_위치를_저장한다'에 남은, 어떤 단언도 쓰지 않는 원격 slot 명령용 setup(두 번째 프로젝트와 ShellSlotTree 분할)을 지웁니다. 검사의 단언은 바꾸지 않습니다. 같은 종류의 잔재(삭제된 원격 명령용이었고 이제 쓰이지 않는 setup·fixture·helper)가 앞 단계가 고친 다른 검사 파일에 있으면 함께 지우고 표로 적습니다.

removal2-docs: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)에서 terminal-agent-11 행(remote_terminal::Ports.terminals 언급)과 settings-17 행(주입 remote_agents::Ports 언급)의 근거 문장, 근거 묶음 표 36·42·43·46·51·55행 부근의 remote-*.rs 와 taide-remote-web 링크를 지금 코드의 이름과 경로로 고칩니다(삭제돼 대응이 없으면 그 근거만 빼고, 그 행의 판정 근거가 여전히 충분한지 확인해 부족하면 QA 에 적음). 상단 합계 표는 건드리지 않습니다. docs/handoff/native-completion/03-architecture.md 와 server QA 의 'remote-*.rs 40개'를 39개로 고칩니다. native/vendor/README.md 9·10행의 remote-web 언급을 지금 상태에 맞게 고칩니다(vendor 의 코드는 건드리지 않고 README 문장만).

removal2-font-notice: THIRD_PARTY_LICENSES.md 의 'egui default fonts' 절(앞 단계가 더함)을 원문과 대조합니다. 'cargo metadata --quiet --offline --format-version 1 --manifest-path <앱 Cargo.toml>' 의 출력이 너무 크면 rg 로 native/vendor 와 cargo registry(~/.cargo/registry/src) 에서 epaint_default_fonts 를 찾습니다(이 읽기는 절대 규칙의 crate 소스 읽기 예외). 그 crate 가 싣는 글꼴(Ubuntu-Light, Hack, NotoEmoji, emoji-icon-font)마다 crate 안의 라이선스 파일 원문과 고지 문구를 대조하고, Hack 의 Bitstream Vera 라이선스처럼 빠진 전문을 더합니다. 원문을 찾지 못한 글꼴은 고지를 지어내지 말고 unresolved 에 적습니다.

완료 조건:
- 앱·UI 'cargo check --quiet --all-targets'(UI 는 --features native-host,inspection), 'cargo clippy --quiet --all-targets --no-deps … -- -D warnings'(앱, UI), 'cargo fmt … -- --check' 종료 코드 0.
- UI crate 전체 검사(--features native-host,inspection, -- --skip snippet_. tests/snippet-parser.rs 는 worktree 에 node_modules 가 없어 실패하므로 그 한 건은 '실행하지 않음'으로 적음)와 앱 lib 전체 검사 한 번(이 lane 의 예외 1번) 통과. 2026-12-13 CI 에서 흔들린 일곱 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보) 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- 개수 대조: 시작 개수(앱 lib 1347, UI lib 500 이 맞는지 먼저 확인), 지운 검사 수, 더한 검사 수, 끝 개수가 맞습니다.
- 지운 항목·남긴 항목 표, 옮긴 검사 표, '메인이 지울 파일' 절(없으면 '없음').
QA 문서: docs/quality-assurance/2026-12-14-native-lane-rw-removal-2-followup.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-2-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "followup" 입니다.
````

## 2단계: review:rw-removal-2 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "rw-removal-2" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 의 기준 커밋 e02a088e 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal diff e02a088e --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): 
# 이 lane(rw-removal-2)의 범위
rw-removal lane(2026-12-14, 커밋 e02a088e)의 후속입니다. 작업 위치는 같은 worktree 이고 브랜치 이름은 lane/rw-removal 입니다(위 '작업 위치'의 브랜치 표기는 이 lane 이름으로 만들어진 것이므로 무시합니다). 사용자 결정은 docs/acknowledge/2026-12-14-native-remote-removal.md(native 원격 전체 삭제)이고, 앞 단계의 QA 는 docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md, -server.md, -prune-docs.md 입니다. 세 문서를 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 세 QA 문서를 읽습니다.

앞 단계는 리뷰를 통과했고 남긴 것은 두 종류입니다. (1) 원격만 쓰던 코드인데 지시의 보존 조건 때문에 남긴 것, (2) 원격 경로로만 단언하던 데스크톱 동작의 검사를 옮기지 않고 지운 것. 이 lane 은 그 둘을 처리합니다. 원격과 무관한 코드는 고치지 않고, 데스크톱 동작을 바꾸지 않습니다.

## 메인 채택 결정
1. 제품 호출처가 삭제된 원격(브라우저 클라이언트 crate 또는 앱의 원격 서버)뿐이었던 항목은 지웁니다. 그 항목만 검사하던 검사도 함께 지웁니다. 이유: 사용자 결정의 범위가 '원격 클라이언트만 쓰던 코드'까지이고, 앞 단계의 보존 조건(원격 lane 커밋이 더한 것만, '터미널 입력' 보존)은 데스크톱 공용 코드를 지키려던 것이지 원격 전용 코드를 남기려던 것이 아닙니다.
2. 판정 방법: 항목마다 rg 로 저장소 전체(native/vendor 제외)의 호출처를 찾아 표로 적습니다. 데스크톱 제품 경로(main.rs → NativeApplication 에서 닿는 코드)가 쓰면 남깁니다. 호출처가 검사뿐이면, 그 검사가 데스크톱 제품 코드의 동작을 단언하는 데 그 항목을 도구로 쓰는 것인지(남김) 그 항목 자체만 단언하는 것인지(함께 지움) 구분합니다.
3. 지워진 검사가 단언하던 데스크톱 동작은 데스크톱 경로의 검사로 옮깁니다. 원래 단언을 약하게 만들지 않습니다. 원래 검사 본문은 이 lane 의 예외 2번으로 읽습니다.
4. 파일 전체를 지워야 하면 mod 선언을 지우고 QA 의 '메인이 지울 파일' 절과 unresolved 에 'delete: <경로>' 로 적습니다(작업자는 파일을 지울 수 없음).

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)을 고치고 있습니다. 이 파일들에는 새 검사를 더하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재, preview_spreadsheet_html.rs 를 고칩니다. 그 파일들은 건드리지 않습니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 이 지시의 범위를 벗어난 변경(원격과 무관한 제품 코드, 기존 검사 기대값, crates/·src/·src-tauri/·native/vendor, Cargo 파일), 데스크톱 동작 변화, 옮긴 검사가 원래 단언을 약하게 만든 것, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 3단계: fix:rw-removal-2 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal-2" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal-2) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal-2)의 범위
rw-removal lane(2026-12-14, 커밋 e02a088e)의 후속입니다. 작업 위치는 같은 worktree 이고 브랜치 이름은 lane/rw-removal 입니다(위 '작업 위치'의 브랜치 표기는 이 lane 이름으로 만들어진 것이므로 무시합니다). 사용자 결정은 docs/acknowledge/2026-12-14-native-remote-removal.md(native 원격 전체 삭제)이고, 앞 단계의 QA 는 docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md, -server.md, -prune-docs.md 입니다. 세 문서를 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 세 QA 문서를 읽습니다.

앞 단계는 리뷰를 통과했고 남긴 것은 두 종류입니다. (1) 원격만 쓰던 코드인데 지시의 보존 조건 때문에 남긴 것, (2) 원격 경로로만 단언하던 데스크톱 동작의 검사를 옮기지 않고 지운 것. 이 lane 은 그 둘을 처리합니다. 원격과 무관한 코드는 고치지 않고, 데스크톱 동작을 바꾸지 않습니다.

## 메인 채택 결정
1. 제품 호출처가 삭제된 원격(브라우저 클라이언트 crate 또는 앱의 원격 서버)뿐이었던 항목은 지웁니다. 그 항목만 검사하던 검사도 함께 지웁니다. 이유: 사용자 결정의 범위가 '원격 클라이언트만 쓰던 코드'까지이고, 앞 단계의 보존 조건(원격 lane 커밋이 더한 것만, '터미널 입력' 보존)은 데스크톱 공용 코드를 지키려던 것이지 원격 전용 코드를 남기려던 것이 아닙니다.
2. 판정 방법: 항목마다 rg 로 저장소 전체(native/vendor 제외)의 호출처를 찾아 표로 적습니다. 데스크톱 제품 경로(main.rs → NativeApplication 에서 닿는 코드)가 쓰면 남깁니다. 호출처가 검사뿐이면, 그 검사가 데스크톱 제품 코드의 동작을 단언하는 데 그 항목을 도구로 쓰는 것인지(남김) 그 항목 자체만 단언하는 것인지(함께 지움) 구분합니다.
3. 지워진 검사가 단언하던 데스크톱 동작은 데스크톱 경로의 검사로 옮깁니다. 원래 단언을 약하게 만들지 않습니다. 원래 검사 본문은 이 lane 의 예외 2번으로 읽습니다.
4. 파일 전체를 지워야 하면 mod 선언을 지우고 QA 의 '메인이 지울 파일' 절과 unresolved 에 'delete: <경로>' 로 적습니다(작업자는 파일을 지울 수 없음).

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)을 고치고 있습니다. 이 파일들에는 새 검사를 더하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재, preview_spreadsheet_html.rs 를 고칩니다. 그 파일들은 건드리지 않습니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 지운 코드 때문에 쓰이지 않게 된 의존이 있으면 지우지 말고 unresolved 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 앞 단계에서 삭제됐습니다. 'UI crate 를 바꾸면 remote-web wasm check' 규칙은 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 가운데 남아 있는 것>' 로 실행합니다(이름 필터 제한의 예외). (2) 지워진 파일의 내용은 'git -C <worktree> show ca93f3c2:<저장소 상대 경로>' 로 읽습니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts' 를 실행해도 됩니다.

# 수정 (rw-removal-2 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-2-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
