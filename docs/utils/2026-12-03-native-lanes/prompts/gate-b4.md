# lane gate-b4 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-03-native-lanes/gate-b4.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-03-native-lanes/gate-b4.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `BASE_COMMIT`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4`(브랜치 `lane/gate-b4`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:gate-b4:latency-recorder (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "gate-b4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 (브랜치 lane/gate-b4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.

# 이 lane(gate-b4)의 범위와 메인 채택 결정 (2026-12-03 작성)
배치 31-B4(대형 성능·soak) 가운데 자동으로 할 수 있는 부분입니다: 계측 구현, fixture 생성, 측정 결과 판정 도구. 근거와 사실은 20 문서 '31-B4' 절 전체와 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md(측정 횟수·통계·계측 방식 결정)입니다. 통과 기준은 docs/quality-assurance/2026-09-23-rust-native-parity-plan.md 9절 표이고 바꾸지 않습니다. 실제 측정은 사용자가 release 빌드로 실기합니다(GUI 실행 금지는 그대로). 이 lane 은 수치를 주장하지 않습니다.
실행 순서 전제: clippy-native lane 과 followups-5 lane 이 병합된 뒤에 시작합니다(앱의 프레임 흐름과 application.rs 를 같이 고치므로). 병합 게이트에 clippy 단계가 있으므로 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 프레임을 넘는 지연은 native 앱 안의 지연 기록기로 잽니다. 공용 crates/taide-infra/src/perf.rs 의 SpanSlot·CounterSlot 에 새 변형을 넣지 않고 기존 이름도 바꾸지 않습니다(Tauri 앱과 공유하는 기준선 비교 계약). crates/ 를 바꾸지 않는 것이 원칙이고, 바꿔야 하면 이유를 QA 에 적고 루트 workspace 의 fmt·clippy·test 를 실행합니다.
2. 게이트는 기존 TAIDE_PERF 입니다(taide_infra::perf 의 enabled 판정을 그대로 씀). 꺼져 있으면 지연 기록기도 아무것도 기록하지 않고, 시각을 읽는 호출도 하지 않습니다(검사로 보임).
3. 화면과 사용자 문구를 바꾸지 않습니다. 지연 기록기의 결과는 TAIDE_PERF 가 켜진 실행에서만 데이터 디렉터리 아래 파일(Tauri 와 공유하지 않는 native 전용 파일, 이름은 native- 로 시작)로 남깁니다. 파일 형식은 JSON 이고 지표 이름, 표본 수, p50·p95·p99·최댓값, 히스토그램 구간을 담습니다. 31-B7 의 native 전용 파일 표(docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md 2절)에 이 파일을 더하고 Tauri 로더가 무시함을 같은 방식으로 확인합니다.
4. 계측이 측정 대상을 왜곡하지 않게 합니다. 표본 기록은 고정 크기 히스토그램에 더하는 방식으로 하고(표본마다 할당하지 않음), 프레임마다 도는 경로에 잠금 대기나 파일 쓰기를 넣지 않습니다. 파일은 종료 때와 요청 때만 씁니다.
5. 원본과 이름이 같은 구간(setup.*, project_open, project_activate, file_open, tree_toggle, tree_reveal, git_status, search_run, search_list_files)과 counter(pty.output_bytes, pty.output_chunks, pty.scan_events, lsp_send)는 기존 슬롯을 native 의 로컬 경로에서 기록합니다. 먼저 native 로컬 경로가 공용 runtime 의 기록 지점(crates/taide-runtime/src/project_actions.rs, native_file_actions.rs, git_actions.rs 등)을 이미 거치는지 확인하고, 빠진 구간만 Tauri 쪽 기록 지점(src-tauri/src/lib.rs, crates/taide-app/src/service.rs, crates/taide-runtime)과 같은 작업 경계에 둡니다. 경계가 달라 비교할 수 없는 구간은 기록하지 않고 QA 에 이유를 적습니다.
6. 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다. Cargo.toml·Cargo.lock 은 바꾸지 않습니다.
7. 상태를 과장하지 않습니다. 이 lane 이 끝나도 31-B4 는 partial 입니다(측정과 판정이 남음).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (gate-b4 1/3: latency-recorder)
대상 ID: 31-B4
native 앱에 지연 기록기를 넣습니다(새 모듈, 예: native/taide-native-app/src/perf_latency.rs. 파일 이름과 위치는 기존 관례를 따름).
지표(이름은 QA 에 표로 고정):
1. keypress → paint: 편집기에 키 입력 이벤트가 들어온 시각부터 그 입력이 반영된 첫 프레임의 그리기가 끝난 시각까지. 입력이 여러 프레임에 걸쳐 반영되는 경우(IME 조합, 비동기 완성)는 첫 반영 프레임까지만 잽니다. 어디를 '그리기가 끝난 시각'으로 볼지(egui pass 끝, eframe 의 present 뒤) 코드로 확인해 가장 뒤의 관측 가능한 지점을 쓰고 한계를 QA 에 적습니다.
2. scroll frame: 편집기·탐색기·터미널을 스크롤하는 동안의 프레임 간격.
3. LSP 응답 → paint: LSP 응답(진단, 완성 등)이 앱에 도착한 시각부터 그 결과가 반영된 첫 프레임의 그리기 끝까지.
4. 터미널 입력 → paint: 터미널에 키 입력이 들어온 시각부터 그 입력의 echo 가 반영된 첫 프레임까지(64KiB burst 중 입력 지표용). 입력 유실 수를 셀 수 있으면 함께 셉니다(보낸 바이트 수와 PTY 로 쓴 바이트 수).
5. 숨김 pane frame loop: 보이지 않는 pane(숨긴 터미널, 다른 탭의 편집기)이 스스로 다시 그리기를 요청한 횟수.
구현 규칙: 메인 채택 결정 1~4. 기록기는 게이트가 꺼져 있으면 시각을 읽지 않습니다. 기록 지점은 프레임 흐름(application.rs 의 frame_ui·finish_frame, domains 의 tick·show 메서드)에 두되 문장 순서와 동작을 바꾸지 않습니다.
검사: (a) 게이트 off 에서 기록이 0 이고 파일을 쓰지 않음, (b) 기록기 단위 검사(히스토그램 구간, p50·p95·p99 계산, 표본 수), (c) 실제 App 검사로 키 입력 한 번이 keypress → paint 표본 하나를 만들고 숨김 pane 이 다시 그리기를 요청하지 않으면 counter 가 0 임, (d) 종료 때 파일이 격리 데이터 디렉터리에 생기고 형식이 QA 의 표와 같음. 기존 editor·terminal 필터 검사의 통과 수가 그대로여야 합니다. QA 문서: docs/quality-assurance/2026-12-03-native-gate-b4-instrumentation.md(지표 정의, 기록 지점의 파일과 함수, 한계, 검사).
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-12-03-native-lane-gate-b4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "latency-recorder" 입니다.
````

## 2단계: impl:gate-b4:local-spans (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "gate-b4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 (브랜치 lane/gate-b4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.

# 이 lane(gate-b4)의 범위와 메인 채택 결정 (2026-12-03 작성)
배치 31-B4(대형 성능·soak) 가운데 자동으로 할 수 있는 부분입니다: 계측 구현, fixture 생성, 측정 결과 판정 도구. 근거와 사실은 20 문서 '31-B4' 절 전체와 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md(측정 횟수·통계·계측 방식 결정)입니다. 통과 기준은 docs/quality-assurance/2026-09-23-rust-native-parity-plan.md 9절 표이고 바꾸지 않습니다. 실제 측정은 사용자가 release 빌드로 실기합니다(GUI 실행 금지는 그대로). 이 lane 은 수치를 주장하지 않습니다.
실행 순서 전제: clippy-native lane 과 followups-5 lane 이 병합된 뒤에 시작합니다(앱의 프레임 흐름과 application.rs 를 같이 고치므로). 병합 게이트에 clippy 단계가 있으므로 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 프레임을 넘는 지연은 native 앱 안의 지연 기록기로 잽니다. 공용 crates/taide-infra/src/perf.rs 의 SpanSlot·CounterSlot 에 새 변형을 넣지 않고 기존 이름도 바꾸지 않습니다(Tauri 앱과 공유하는 기준선 비교 계약). crates/ 를 바꾸지 않는 것이 원칙이고, 바꿔야 하면 이유를 QA 에 적고 루트 workspace 의 fmt·clippy·test 를 실행합니다.
2. 게이트는 기존 TAIDE_PERF 입니다(taide_infra::perf 의 enabled 판정을 그대로 씀). 꺼져 있으면 지연 기록기도 아무것도 기록하지 않고, 시각을 읽는 호출도 하지 않습니다(검사로 보임).
3. 화면과 사용자 문구를 바꾸지 않습니다. 지연 기록기의 결과는 TAIDE_PERF 가 켜진 실행에서만 데이터 디렉터리 아래 파일(Tauri 와 공유하지 않는 native 전용 파일, 이름은 native- 로 시작)로 남깁니다. 파일 형식은 JSON 이고 지표 이름, 표본 수, p50·p95·p99·최댓값, 히스토그램 구간을 담습니다. 31-B7 의 native 전용 파일 표(docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md 2절)에 이 파일을 더하고 Tauri 로더가 무시함을 같은 방식으로 확인합니다.
4. 계측이 측정 대상을 왜곡하지 않게 합니다. 표본 기록은 고정 크기 히스토그램에 더하는 방식으로 하고(표본마다 할당하지 않음), 프레임마다 도는 경로에 잠금 대기나 파일 쓰기를 넣지 않습니다. 파일은 종료 때와 요청 때만 씁니다.
5. 원본과 이름이 같은 구간(setup.*, project_open, project_activate, file_open, tree_toggle, tree_reveal, git_status, search_run, search_list_files)과 counter(pty.output_bytes, pty.output_chunks, pty.scan_events, lsp_send)는 기존 슬롯을 native 의 로컬 경로에서 기록합니다. 먼저 native 로컬 경로가 공용 runtime 의 기록 지점(crates/taide-runtime/src/project_actions.rs, native_file_actions.rs, git_actions.rs 등)을 이미 거치는지 확인하고, 빠진 구간만 Tauri 쪽 기록 지점(src-tauri/src/lib.rs, crates/taide-app/src/service.rs, crates/taide-runtime)과 같은 작업 경계에 둡니다. 경계가 달라 비교할 수 없는 구간은 기록하지 않고 QA 에 이유를 적습니다.
6. 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다. Cargo.toml·Cargo.lock 은 바꾸지 않습니다.
7. 상태를 과장하지 않습니다. 이 lane 이 끝나도 31-B4 는 partial 입니다(측정과 판정이 남음).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (gate-b4 2/3: local-spans)
대상 ID: 31-B4
메인 채택 결정 5 를 적용합니다. 먼저 표를 만듭니다: 공용 SpanSlot·CounterSlot 마다 Tauri 쪽 기록 지점(파일과 함수, 무엇의 시작부터 끝까지인지)과 native 로컬 경로의 대응 지점, 지금 기록되는지 여부. 지금 native 의 기록 지점은 원격 경로(remote-search.rs, remote-files.rs, remote-projects.rs)와 공용 runtime 함수를 거치는 곳뿐입니다. 빠진 구간에 기존 슬롯으로 span·counter 를 더합니다. setup.* 는 native 의 부팅 단계(창 생성, locale 준비, 상태 복원, 지연 복원)가 Tauri 의 setup 단계와 같은 뜻인 곳에만 둡니다. 팔레트 열기처럼 대응 슬롯이 없는 지표는 묶음 1 의 지연 기록기에 지표를 더해 잽니다(새 공용 슬롯 금지).
검사: 실제 App 검사나 Views 검사로 로컬 경로의 프로젝트 열기·파일 열기·트리 펼치기·Git status·검색이 각각 해당 슬롯의 count 를 1 늘리는 것을 확인합니다(taide_infra::perf 의 registry 를 검사에서 켜는 기존 방법을 따름: native/taide-native-app/src/application-settings-consumers-tests.rs 의 PerfRegistry 사용처 참고). 게이트 off 에서 늘지 않음도 확인합니다. QA 문서: 같은 QA 문서의 새 절에 표와 결과를 더합니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-12-03-native-lane-gate-b4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "local-spans" 입니다.
````

## 3단계: impl:gate-b4:fixtures-verdict (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "gate-b4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 (브랜치 lane/gate-b4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.

# 이 lane(gate-b4)의 범위와 메인 채택 결정 (2026-12-03 작성)
배치 31-B4(대형 성능·soak) 가운데 자동으로 할 수 있는 부분입니다: 계측 구현, fixture 생성, 측정 결과 판정 도구. 근거와 사실은 20 문서 '31-B4' 절 전체와 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md(측정 횟수·통계·계측 방식 결정)입니다. 통과 기준은 docs/quality-assurance/2026-09-23-rust-native-parity-plan.md 9절 표이고 바꾸지 않습니다. 실제 측정은 사용자가 release 빌드로 실기합니다(GUI 실행 금지는 그대로). 이 lane 은 수치를 주장하지 않습니다.
실행 순서 전제: clippy-native lane 과 followups-5 lane 이 병합된 뒤에 시작합니다(앱의 프레임 흐름과 application.rs 를 같이 고치므로). 병합 게이트에 clippy 단계가 있으므로 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 프레임을 넘는 지연은 native 앱 안의 지연 기록기로 잽니다. 공용 crates/taide-infra/src/perf.rs 의 SpanSlot·CounterSlot 에 새 변형을 넣지 않고 기존 이름도 바꾸지 않습니다(Tauri 앱과 공유하는 기준선 비교 계약). crates/ 를 바꾸지 않는 것이 원칙이고, 바꿔야 하면 이유를 QA 에 적고 루트 workspace 의 fmt·clippy·test 를 실행합니다.
2. 게이트는 기존 TAIDE_PERF 입니다(taide_infra::perf 의 enabled 판정을 그대로 씀). 꺼져 있으면 지연 기록기도 아무것도 기록하지 않고, 시각을 읽는 호출도 하지 않습니다(검사로 보임).
3. 화면과 사용자 문구를 바꾸지 않습니다. 지연 기록기의 결과는 TAIDE_PERF 가 켜진 실행에서만 데이터 디렉터리 아래 파일(Tauri 와 공유하지 않는 native 전용 파일, 이름은 native- 로 시작)로 남깁니다. 파일 형식은 JSON 이고 지표 이름, 표본 수, p50·p95·p99·최댓값, 히스토그램 구간을 담습니다. 31-B7 의 native 전용 파일 표(docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md 2절)에 이 파일을 더하고 Tauri 로더가 무시함을 같은 방식으로 확인합니다.
4. 계측이 측정 대상을 왜곡하지 않게 합니다. 표본 기록은 고정 크기 히스토그램에 더하는 방식으로 하고(표본마다 할당하지 않음), 프레임마다 도는 경로에 잠금 대기나 파일 쓰기를 넣지 않습니다. 파일은 종료 때와 요청 때만 씁니다.
5. 원본과 이름이 같은 구간(setup.*, project_open, project_activate, file_open, tree_toggle, tree_reveal, git_status, search_run, search_list_files)과 counter(pty.output_bytes, pty.output_chunks, pty.scan_events, lsp_send)는 기존 슬롯을 native 의 로컬 경로에서 기록합니다. 먼저 native 로컬 경로가 공용 runtime 의 기록 지점(crates/taide-runtime/src/project_actions.rs, native_file_actions.rs, git_actions.rs 등)을 이미 거치는지 확인하고, 빠진 구간만 Tauri 쪽 기록 지점(src-tauri/src/lib.rs, crates/taide-app/src/service.rs, crates/taide-runtime)과 같은 작업 경계에 둡니다. 경계가 달라 비교할 수 없는 구간은 기록하지 않고 QA 에 이유를 적습니다.
6. 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다. Cargo.toml·Cargo.lock 은 바꾸지 않습니다.
7. 상태를 과장하지 않습니다. 이 lane 이 끝나도 31-B4 는 partial 입니다(측정과 판정이 남음).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (gate-b4 3/3: fixtures-verdict)
대상 ID: 31-B4
측정 준비물과 판정 도구를 만듭니다. 측정 자체는 하지 않습니다.
1. fixture 생성 script(bun, docs/utils/ 아래): 2MB·20MB·50MB 텍스트, 300K 줄 문서, 10,000행 트리, 50 탭용 파일, git 저장소 초기화까지 한 명령으로 만들고 대상 경로를 인자로 받습니다(기본값을 두지 않아 실수로 저장소 안에 만들지 않게 함). 내용은 체크시트 N-2 의 명령과 같은 결과가 되게 합니다.
2. 판정 script(bun): 지연 기록기 파일 여러 개(3회 실행분)와 perf snapshot 을 복사한 텍스트(두 앱의 7회분), RSS·CPU 기록(N-rss.log 형식)을 받아 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md 의 결정 2~5 대로 지표별 통과·미달 표를 출력합니다. 입력이 모자란 지표는 '표본 부족'으로 표시하고 통과로 세지 않습니다. 합성 입력으로 판정 로직의 검사를 둡니다(bun test 가 이 저장소에서 쓰이는 방식을 먼저 확인하고 그 방식으로).
3. 측정 절차 문서: docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md 에 사용자가 따라 할 순서(두 앱의 release 빌드, fixture 생성, 지표별 조작과 횟수, 파일을 어디에 모으는지, 판정 script 실행)를 적습니다. Tauri 쪽은 원본 앱의 기존 계측(perf snapshot, docs/debugging.md 의 설명)으로 잴 수 있는 지표만 적고, 잴 수 없는 지표는 '원본 계측 없음, 절대 기준만 적용'으로 적습니다. 체크시트 본문은 고치지 않습니다(메인이 병합 뒤 N절을 고침).
4. 20 문서 31-B4 절 끝에 '갱신(날짜)' 한 줄을 덧붙입니다.
검사: 두 script 를 임시 디렉터리에서 실제로 실행해 결과를 QA 에 적습니다. bun run lint 와 format:check 대상이면 통과해야 합니다(worktree 에 node_modules 가 없으면 실행하지 못했다고 적고 메인 병합 게이트로 넘김).
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-12-03-native-lane-gate-b4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "fixtures-verdict" 입니다.
````

## 4단계: review:gate-b4 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "gate-b4" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 의 기준 커밋 BASE_COMMIT 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 diff BASE_COMMIT --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.

# 이 lane(gate-b4)의 범위와 메인 채택 결정 (2026-12-03 작성)
배치 31-B4(대형 성능·soak) 가운데 자동으로 할 수 있는 부분입니다: 계측 구현, fixture 생성, 측정 결과 판정 도구. 근거와 사실은 20 문서 '31-B4' 절 전체와 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md(측정 횟수·통계·계측 방식 결정)입니다. 통과 기준은 docs/quality-assurance/2026-09-23-rust-native-parity-plan.md 9절 표이고 바꾸지 않습니다. 실제 측정은 사용자가 release 빌드로 실기합니다(GUI 실행 금지는 그대로). 이 lane 은 수치를 주장하지 않습니다.
실행 순서 전제: clippy-native lane 과 followups-5 lane 이 병합된 뒤에 시작합니다(앱의 프레임 흐름과 application.rs 를 같이 고치므로). 병합 게이트에 clippy 단계가 있으므로 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 프레임을 넘는 지연은 native 앱 안의 지연 기록기로 잽니다. 공용 crates/taide-infra/src/perf.rs 의 SpanSlot·CounterSlot 에 새 변형을 넣지 않고 기존 이름도 바꾸지 않습니다(Tauri 앱과 공유하는 기준선 비교 계약). crates/ 를 바꾸지 않는 것이 원칙이고, 바꿔야 하면 이유를 QA 에 적고 루트 workspace 의 fmt·clippy·test 를 실행합니다.
2. 게이트는 기존 TAIDE_PERF 입니다(taide_infra::perf 의 enabled 판정을 그대로 씀). 꺼져 있으면 지연 기록기도 아무것도 기록하지 않고, 시각을 읽는 호출도 하지 않습니다(검사로 보임).
3. 화면과 사용자 문구를 바꾸지 않습니다. 지연 기록기의 결과는 TAIDE_PERF 가 켜진 실행에서만 데이터 디렉터리 아래 파일(Tauri 와 공유하지 않는 native 전용 파일, 이름은 native- 로 시작)로 남깁니다. 파일 형식은 JSON 이고 지표 이름, 표본 수, p50·p95·p99·최댓값, 히스토그램 구간을 담습니다. 31-B7 의 native 전용 파일 표(docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md 2절)에 이 파일을 더하고 Tauri 로더가 무시함을 같은 방식으로 확인합니다.
4. 계측이 측정 대상을 왜곡하지 않게 합니다. 표본 기록은 고정 크기 히스토그램에 더하는 방식으로 하고(표본마다 할당하지 않음), 프레임마다 도는 경로에 잠금 대기나 파일 쓰기를 넣지 않습니다. 파일은 종료 때와 요청 때만 씁니다.
5. 원본과 이름이 같은 구간(setup.*, project_open, project_activate, file_open, tree_toggle, tree_reveal, git_status, search_run, search_list_files)과 counter(pty.output_bytes, pty.output_chunks, pty.scan_events, lsp_send)는 기존 슬롯을 native 의 로컬 경로에서 기록합니다. 먼저 native 로컬 경로가 공용 runtime 의 기록 지점(crates/taide-runtime/src/project_actions.rs, native_file_actions.rs, git_actions.rs 등)을 이미 거치는지 확인하고, 빠진 구간만 Tauri 쪽 기록 지점(src-tauri/src/lib.rs, crates/taide-app/src/service.rs, crates/taide-runtime)과 같은 작업 경계에 둡니다. 경계가 달라 비교할 수 없는 구간은 기록하지 않고 QA 에 이유를 적습니다.
6. 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다. Cargo.toml·Cargo.lock 은 바꾸지 않습니다.
7. 상태를 과장하지 않습니다. 이 lane 이 끝나도 31-B4 는 partial 입니다(측정과 판정이 남음).
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 5단계: fix:gate-b4 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "gate-b4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 (브랜치 lane/gate-b4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane 의 공통 배경 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31 의 출시 전 게이트 작업입니다. 기능 변화가 없으므로 기능표 행은 바꾸지 않습니다(대응표·영역 문서 갱신 없음, 반환의 idStatus 에는 id 를 배치 항목 이름으로 적음). 결과는 QA 문서 하나에 쓰고 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 "갱신(2026-12-03)" 한 줄을 덧붙입니다.

지금 사실(옛 문서보다 우선):
- vendored fork 는 모두 native/vendor/<폴더> 에 있습니다(목록 native/vendor/README.md). LSP mock 소스는 native/taide-native-app/examples/native-lsp-mock.rs 입니다.
- 기본 데이터 경로와 Keychain 서비스명은 Tauri 앱과 같습니다(2026-12-01 shell-15 결정, docs/acknowledge/2026-12-01-native-shell-15-data-path.md). `--data-dir <절대 경로>`를 첫 인자로 주면 격리 실행입니다. 20 문서의 "배치 32 전에는 바꾸지 않습니다" 류 설명은 낡았습니다.
- 휴지통 이동은 주입 포트(taide_infra::trash::Trash)이고 검사는 DirectoryTrash 를 씁니다.
- 루트 workspace 의 fmt·clippy·test 와 TS 검사 5종은 2026-12-03 에 통과 상태로 맞췄습니다(docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md).

금지: GUI 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, Apple 서버 인증(공증), 보호 번들 이름(TAIDE M8 Egui Spike.app, TAIDE M8 Iced Spike.app) 경로 쓰기, experiments/native-shell-spike/package-spike.sh 실행, 동결 native/taide-remote-web 소스 변경.

# 이 lane(gate-b4)의 범위와 메인 채택 결정 (2026-12-03 작성)
배치 31-B4(대형 성능·soak) 가운데 자동으로 할 수 있는 부분입니다: 계측 구현, fixture 생성, 측정 결과 판정 도구. 근거와 사실은 20 문서 '31-B4' 절 전체와 docs/acknowledge/2026-12-03-native-perf-gate-criteria.md(측정 횟수·통계·계측 방식 결정)입니다. 통과 기준은 docs/quality-assurance/2026-09-23-rust-native-parity-plan.md 9절 표이고 바꾸지 않습니다. 실제 측정은 사용자가 release 빌드로 실기합니다(GUI 실행 금지는 그대로). 이 lane 은 수치를 주장하지 않습니다.
실행 순서 전제: clippy-native lane 과 followups-5 lane 이 병합된 뒤에 시작합니다(앱의 프레임 흐름과 application.rs 를 같이 고치므로). 병합 게이트에 clippy 단계가 있으므로 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 프레임을 넘는 지연은 native 앱 안의 지연 기록기로 잽니다. 공용 crates/taide-infra/src/perf.rs 의 SpanSlot·CounterSlot 에 새 변형을 넣지 않고 기존 이름도 바꾸지 않습니다(Tauri 앱과 공유하는 기준선 비교 계약). crates/ 를 바꾸지 않는 것이 원칙이고, 바꿔야 하면 이유를 QA 에 적고 루트 workspace 의 fmt·clippy·test 를 실행합니다.
2. 게이트는 기존 TAIDE_PERF 입니다(taide_infra::perf 의 enabled 판정을 그대로 씀). 꺼져 있으면 지연 기록기도 아무것도 기록하지 않고, 시각을 읽는 호출도 하지 않습니다(검사로 보임).
3. 화면과 사용자 문구를 바꾸지 않습니다. 지연 기록기의 결과는 TAIDE_PERF 가 켜진 실행에서만 데이터 디렉터리 아래 파일(Tauri 와 공유하지 않는 native 전용 파일, 이름은 native- 로 시작)로 남깁니다. 파일 형식은 JSON 이고 지표 이름, 표본 수, p50·p95·p99·최댓값, 히스토그램 구간을 담습니다. 31-B7 의 native 전용 파일 표(docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md 2절)에 이 파일을 더하고 Tauri 로더가 무시함을 같은 방식으로 확인합니다.
4. 계측이 측정 대상을 왜곡하지 않게 합니다. 표본 기록은 고정 크기 히스토그램에 더하는 방식으로 하고(표본마다 할당하지 않음), 프레임마다 도는 경로에 잠금 대기나 파일 쓰기를 넣지 않습니다. 파일은 종료 때와 요청 때만 씁니다.
5. 원본과 이름이 같은 구간(setup.*, project_open, project_activate, file_open, tree_toggle, tree_reveal, git_status, search_run, search_list_files)과 counter(pty.output_bytes, pty.output_chunks, pty.scan_events, lsp_send)는 기존 슬롯을 native 의 로컬 경로에서 기록합니다. 먼저 native 로컬 경로가 공용 runtime 의 기록 지점(crates/taide-runtime/src/project_actions.rs, native_file_actions.rs, git_actions.rs 등)을 이미 거치는지 확인하고, 빠진 구간만 Tauri 쪽 기록 지점(src-tauri/src/lib.rs, crates/taide-app/src/service.rs, crates/taide-runtime)과 같은 작업 경계에 둡니다. 경계가 달라 비교할 수 없는 구간은 기록하지 않고 QA 에 이유를 적습니다.
6. 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다. Cargo.toml·Cargo.lock 은 바꾸지 않습니다.
7. 상태를 과장하지 않습니다. 이 lane 이 끝나도 31-B4 는 partial 입니다(측정과 판정이 남음).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/gate-b4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 수정 (gate-b4 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-12-03-native-lane-gate-b4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
