# lane fix-desktop-3 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-3.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-3.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ca93f3c2`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3`(브랜치 `lane/fix-desktop-3`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-3:logic (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-3" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 (브랜치 lane/fix-desktop-3) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-flaky)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-3)의 범위
2026-12-13 수정 lane 들이 데스크톱 쪽에 남긴 후속입니다. 검토 finding 전문 파일이 없는 항목이 많아 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 문서 절을 읽습니다.

원격은 2026-12-14 사용자 결정으로 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). 앞 lane 의 QA 문서가 '데스크톱과 원격 모두'라고 적은 항목은 데스크톱 부분만 합니다. native/taide-remote-web 과 앱의 remote-*.rs 는 고치지 않고, 공통 배경이 말하는 원격 사양·원격 진입 경로·remote-web wasm check 는 이 lane 에 해당하지 않습니다(같은 시간에 rw-removal lane 이 그 crate 를 걷어 냅니다).

화면 항목은 원본 TS(src/ 의 컴포넌트와 CSS)에서 배치 수치·색 토큰·상태를 먼저 확인하고, 원본과 같으면 고치지 않고 refuted 로 적습니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)과 그 원인이 되는 제품 코드를 고칩니다. 이 lane 은 그 검사 파일을 고치지 않고, 새 실제 App 검사가 필요하면 새 검사 파일이나 다른 기존 검사 파일에 더합니다.
- rw-removal lane 이 UI crate settings 쪽의 원격 접속 항목, system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수, THIRD_PARTY_LICENSES.md, 게이트 script, CI yml 을 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. 검사에서 글꼴 파일이 필요하면 기존 검사가 쓰는 경로 상수를 그대로 씁니다.
- 앱 lib 전체 실행에서 2026-12-13 CI 에서 흔들린 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다. 그 원인은 fix-desktop-flaky lane 이 다룹니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): memory 묶음의 원인 진단과 실측에 한해, 실제 시스템 글꼴 목록과 글꼴 파일을 읽기 전용으로 읽는 임시 검사를 써서 실행해도 됩니다(읽기만 하고 쓰지 않음). 그 임시 검사는 커밋 대상에 남기지 않고 지웁니다. 남기는 검사는 주입한 글꼴 DB 와 주입 포트만 씁니다.

# 이번 묶음 (fix-desktop-3 1/3: logic)
대상 ID: d3-code-fence, d3-replace-toast, d3-html-merge, d3-parser-tests
데스크톱 동작 결함과 검사 범위 항목 네 개입니다.

d3-code-fence: 데스크톱 native/taide-native-app/src/editor-ai-edit.rs 의 strip_code_fence 가 백틱만 있는 AI 응답(예: 백틱 네 개)에서 panic 합니다. 근거는 docs/quality-assurance/2026-12-13-native-lane-rw-fix-editor-ai.md 의 판정 표 editor-lsp-ai-9 줄과 '데스크톱 … strip_code_fence 에도 같은 panic' 문장입니다. 원본 TS 의 같은 처리(src/ 에서 AI 인라인 편집 응답의 코드 fence 를 벗기는 곳)를 확인해 결과를 원본과 같게 맞춥니다. 실패 검사(백틱만 있는 응답, 여는 fence 만 있는 응답, 언어 표기만 있는 응답, 정상 응답)를 먼저 쓰고 고칩니다. 실제 App 경로(인라인 편집 응답 수신)에서 panic 없이 세션이 닫히는 검사도 하나 둡니다.

d3-replace-toast: 검색 패널에서 '모두 바꾸기'를 실행한 뒤 응답이 오기 전에 사이드바를 다른 view 로 바꾸면, 데스크톱은 성공 요약 toast 와 건너뛴 파일 경고를 띄우지 않습니다(파일은 이미 바뀜). 근거는 docs/quality-assurance/2026-12-13-native-lane-rw-fix-explorer-search.md 5절 9번이고, 데스크톱 코드는 native/taide-native-app/src/domains/explorer_search.rs 의 apply_search_replaced 부근입니다. 원본은 src 의 search-panel-container.tsx(124~161행 부근)에서 컴포넌트가 사라져도 toast 를 띄운다고 적혀 있습니다. 메인 채택 결정: 원본을 직접 확인해 그 설명이 맞으면 데스크톱을 원본에 맞춥니다(패널이 해제돼도 성공 요약과 건너뛴 파일 경고를 띄움. 패널 상태 갱신은 패널이 있을 때만). 원본이 그렇게 동작하지 않으면 고치지 않고 refuted 로 적습니다. 검사는 실제 App 경로로 '바꾸기 요청 → view 전환 → 응답 도착 → toast' 를 단언합니다.

d3-html-merge: docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-preview-entry-preview.md 의 preview-7 절을 끝까지 읽습니다. native/taide-native-ui/src/preview_spreadsheet_html.rs 의 병합 탐색이 행 수의 세제곱 시간입니다. 이 파서는 데스크톱 미리보기도 씁니다. 메인 채택 결정: 디코드 결과가 지금과 같으면서 입력 크기에 선형에 가깝게 고칩니다(시작 열로 병합을 찾는 색인 등). 기존 검사(앱 tests/preview-spreadsheet-html.rs 와 UI crate 의 해당 검사)의 결과가 바뀌면 안 됩니다. 큰 입력 검사(rowspan 사슬이 수천 행 이어지는 표)는 벽시계 제한이 아니라 구조나 연산 횟수로 단언합니다(시간 제한 검사는 부하에서 흔들립니다). 데스크톱에서 이 디코드가 어느 스레드에서 도는지 확인해 QA 에 적습니다.

d3-parser-tests: 같은 파일의 preview-4 절을 읽습니다. 시트·발표 파서를 UI crate 로 옮긴 뒤 앱의 tests/preview-spreadsheet-*.rs, preview-presentation*.rs 가 실제로 옮겨진 파서를 검사하는지 확인합니다. native/taide-native-app/src/lib.rs 에 preview_spreadsheet* 와 preview_presentation 모듈이 남아 있고 native/taide-native-ui/src/lib.rs 에도 같은 이름의 모듈이 있습니다. 앱 쪽이 UI crate 의 re-export 인지 사본인지 밝히고, 사본이 남아 실제 경로가 아닌 코드를 검사하고 있으면 검사가 실제 경로를 지나게 고칩니다(죽은 사본은 '메인이 지울 파일'로 QA 에 적고 mod 선언을 지움). 고치기 전후의 검사 개수('cargo test … -- --list' 의 요약 줄)를 QA 에 적습니다. 문제가 없으면 refuted 로 적고 근거를 남깁니다.

고치는 파일: 위에 적은 파일과 그 검사.
검사(공통 꼬리는 절대 규칙의 cargo 형식):
- 고친 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection)
- 관련 이름 필터 검사(앱 lib 는 -- --test-threads=2), UI crate 를 고쳤으면 UI 전체(-- --skip snippet_, 게이트 gate-1213d 기준 1071 통과에 snippet 검사 포함)
- cargo clippy --quiet --manifest-path <고친 crate 의 Cargo.toml> --all-targets --no-deps <공통 꼬리> -- -D warnings (UI 는 --features native-host,inspection)
- cargo fmt --manifest-path <고친 crate 의 Cargo.toml> -- --check
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-logic.md. 버그로 확정한 것은 docs/bug/2026-12-14-native-<주제>.md 를 씁니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "logic" 입니다.
````

## 2단계: impl:fix-desktop-3:memory (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-3" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 (브랜치 lane/fix-desktop-3) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-flaky)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-3)의 범위
2026-12-13 수정 lane 들이 데스크톱 쪽에 남긴 후속입니다. 검토 finding 전문 파일이 없는 항목이 많아 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 문서 절을 읽습니다.

원격은 2026-12-14 사용자 결정으로 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). 앞 lane 의 QA 문서가 '데스크톱과 원격 모두'라고 적은 항목은 데스크톱 부분만 합니다. native/taide-remote-web 과 앱의 remote-*.rs 는 고치지 않고, 공통 배경이 말하는 원격 사양·원격 진입 경로·remote-web wasm check 는 이 lane 에 해당하지 않습니다(같은 시간에 rw-removal lane 이 그 crate 를 걷어 냅니다).

화면 항목은 원본 TS(src/ 의 컴포넌트와 CSS)에서 배치 수치·색 토큰·상태를 먼저 확인하고, 원본과 같으면 고치지 않고 refuted 로 적습니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)과 그 원인이 되는 제품 코드를 고칩니다. 이 lane 은 그 검사 파일을 고치지 않고, 새 실제 App 검사가 필요하면 새 검사 파일이나 다른 기존 검사 파일에 더합니다.
- rw-removal lane 이 UI crate settings 쪽의 원격 접속 항목, system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수, THIRD_PARTY_LICENSES.md, 게이트 script, CI yml 을 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. 검사에서 글꼴 파일이 필요하면 기존 검사가 쓰는 경로 상수를 그대로 씁니다.
- 앱 lib 전체 실행에서 2026-12-13 CI 에서 흔들린 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다. 그 원인은 fix-desktop-flaky lane 이 다룹니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): memory 묶음의 원인 진단과 실측에 한해, 실제 시스템 글꼴 목록과 글꼴 파일을 읽기 전용으로 읽는 임시 검사를 써서 실행해도 됩니다(읽기만 하고 쓰지 않음). 그 임시 검사는 커밋 대상에 남기지 않고 지웁니다. 남기는 검사는 주입한 글꼴 DB 와 주입 포트만 씁니다.

# 이번 묶음 (fix-desktop-3 2/3: memory)
대상 ID: d3-startup-memory
d3-startup-memory: 앱 시작 직후 메모리의 순간 최대가 1.2~1.3G 입니다.
실측(메인, 2026-12-13, 같은 세션 상태로 앱을 띄운 뒤 vmmap --summary): 30초 뒤에는 physical footprint 211.2M·malloc 할당 174MB·RSS 346MB 로 내려가지만, 시작 직후에는 1.2~1.3G 까지 올라갑니다. fix-desktop-2(글꼴 버퍼 공유) 병합 전후 두 빌드에서 같았습니다. 해제된 큰 블록('Malloc Large (empty)')이 수백 MB 잡혔다가 풀리는 형태라 시작 때 큰 임시 할당이 있습니다. 성능 게이트 31-B4 는 RSS 를 Tauri 와 비교하므로(docs/acknowledge/2026-12-03-native-perf-gate-criteria.md) 이 순간 최대가 지표에 걸릴 수 있습니다.
출발점: docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-fonts.md(글꼴 파일 읽기와 공유 버퍼 구조, 실측 방법).

할 일:
1. 시작 경로(main.rs → bootstrap → NativeApplication 생성 → 첫 프레임)에서 큰 임시 할당을 코드로 찾습니다. 후보: 시스템 글꼴 DB 적재(글꼴 파일 전체를 메모리로 읽는지, face 정보만 읽는지), 글꼴 파일을 읽은 뒤 복사하고 원본을 버리는 곳, 같은 파일을 여러 번 읽는 곳, 글꼴 atlas 초기 생성, 세션 복원 중 미리보기·문서 적재. 후보마다 '몇 바이트를 언제 잡고 언제 놓는지'를 표로 적습니다.
2. 이 lane 의 예외(실제 시스템 글꼴을 읽는 임시 검사)로 후보의 실제 크기를 잽니다. 예: 시작 경로의 글꼴 적재 함수를 그대로 불러 읽은 바이트 합계와 동시에 들고 있는 최대 바이트를 셉니다. GUI 는 실행하지 않습니다.
3. 원인이 확인된 것은 동작(선택되는 글꼴, 대체 순서, 보안 검사인 O_NOFOLLOW·face 당 64MiB 한도·읽는 중 변경 감지, 예산 계산)을 바꾸지 않고 임시 할당을 줄입니다. 예: 필요한 face 의 파일만 읽기, 읽은 버퍼를 복사 없이 공유 버퍼로 넘기기, DB 는 메타데이터만 들기. Cargo 변경(새 의존, feature)이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
4. 남기는 검사는 주입한 글꼴 DB 로 '시작 경로가 읽는 바이트 합계와 동시 최대 보유량이 상한 이하'를 단언합니다(상한은 의미 있는 상수로 두고 근거를 QA 에 적음). 수정 전에 실패하는 것을 실행으로 확인합니다.
5. 원인을 찾지 못했거나 글꼴이 아닌 곳(wgpu 초기화, 세션 복원)이 원인이면 고치지 말고 확인한 것과 배제한 가설, 메인이 실제 앱에서 잴 방법(어느 시점에 vmmap 을 찍으면 구분되는지)을 QA 와 unresolved 에 적습니다.

완료 조건: 원인 표와 실측값(수정 전후)이 QA 에 있고, 고쳤으면 새 검사와 기존 글꼴 검사(앱 lib 의 system_fonts, ui_fonts, terminal_fonts, editor_fonts 필터)가 통과하며, 앱 cargo check --all-targets·clippy -D warnings·fmt --check 종료 코드 0. 실제 앱의 순간 최대 확인은 메인이 병합 뒤에 하므로 '실행하지 않음'으로 적습니다.
고치는 파일: native/taide-native-app/src/system_fonts.rs, ui-fonts.rs, terminal_fonts.rs, editor-fonts.rs, bootstrap.rs 의 시작 경로와 그 검사(system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수는 rw-removal lane 이 바꾸므로 건드리지 않음).
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-memory.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "memory" 입니다.
````

## 3단계: impl:fix-desktop-3:visual (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-3" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 (브랜치 lane/fix-desktop-3) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-flaky)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-3)의 범위
2026-12-13 수정 lane 들이 데스크톱 쪽에 남긴 후속입니다. 검토 finding 전문 파일이 없는 항목이 많아 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 문서 절을 읽습니다.

원격은 2026-12-14 사용자 결정으로 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). 앞 lane 의 QA 문서가 '데스크톱과 원격 모두'라고 적은 항목은 데스크톱 부분만 합니다. native/taide-remote-web 과 앱의 remote-*.rs 는 고치지 않고, 공통 배경이 말하는 원격 사양·원격 진입 경로·remote-web wasm check 는 이 lane 에 해당하지 않습니다(같은 시간에 rw-removal lane 이 그 crate 를 걷어 냅니다).

화면 항목은 원본 TS(src/ 의 컴포넌트와 CSS)에서 배치 수치·색 토큰·상태를 먼저 확인하고, 원본과 같으면 고치지 않고 refuted 로 적습니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)과 그 원인이 되는 제품 코드를 고칩니다. 이 lane 은 그 검사 파일을 고치지 않고, 새 실제 App 검사가 필요하면 새 검사 파일이나 다른 기존 검사 파일에 더합니다.
- rw-removal lane 이 UI crate settings 쪽의 원격 접속 항목, system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수, THIRD_PARTY_LICENSES.md, 게이트 script, CI yml 을 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. 검사에서 글꼴 파일이 필요하면 기존 검사가 쓰는 경로 상수를 그대로 씁니다.
- 앱 lib 전체 실행에서 2026-12-13 CI 에서 흔들린 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다. 그 원인은 fix-desktop-flaky lane 이 다룹니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): memory 묶음의 원인 진단과 실측에 한해, 실제 시스템 글꼴 목록과 글꼴 파일을 읽기 전용으로 읽는 임시 검사를 써서 실행해도 됩니다(읽기만 하고 쓰지 않음). 그 임시 검사는 커밋 대상에 남기지 않고 지웁니다. 남기는 검사는 주입한 글꼴 DB 와 주입 포트만 씁니다.

# 이번 묶음 (fix-desktop-3 3/3: visual)
대상 ID: cap-2, vis-slot-close, vis-statusbar, vis-language-popup, vis-theme-rows
fix-desktop-2 lane 의 visual 묶음이 남긴 화면 항목입니다. docs/quality-assurance/2026-12-13-native-lane-fix-desktop-2-visual.md 의 2.2절, 6절, 7절, 10.5절을 먼저 읽습니다. cap-2 를 뺀 네 개는 '후보'이므로 원본 코드로 먼저 판정하고, 원본과 같으면 refuted 로 적습니다.

cap-2: 사이드바 제목(프로젝트 이름)이 가운데 정렬로 그려집니다(원인 확정, 2.2절). native/taide-native-ui/src/explorer.rs 의 header 에서 add_sized(… Label … truncate()) 를 crate::theme_editor::leading_label 로 바꾸고, 제목 글자의 왼쪽이 패널 왼쪽 + 8 임을 하네스 검사로 단언합니다(수정 전 실패 확인). 같은 행의 font-medium·tracking-wide 누락도 2.2절대로 원본 수치를 확인해 맞춥니다. 긴 이름의 말줄임 동작은 그대로여야 합니다.
vis-slot-close: slot 헤더 닫기 버튼의 세로 위치가 0.5px 어긋나 보이는 후보(7절).
vis-statusbar: 상태바 내용의 세로 가운데가 0.5px 어긋나 보이는 후보(7절).
vis-language-popup: 설정의 언어 선택 팝업의 폭·틀·선택 표시가 원본과 다른 후보(6·7절).
vis-theme-rows: 설정의 사용자 테마 행의 모서리·간격이 원본과 다른 후보(6·7절).

할 일: 항목마다 원본 수치·토큰·상태를 확인해 판정하고, 결함이면 하네스에서 그리기(위치, 크기, 색 토큰, 상태별 모양)를 단언하는 실패 검사를 먼저 쓴 뒤 고칩니다. 0.5px 항목은 원본의 높이·padding·line-height 로 계산한 기대 위치와 native 의 실제 위치를 QA 에 숫자로 적고, 차이가 반올림(픽셀 맞춤) 때문이면 원본 브라우저의 맞춤 규칙과 같은 쪽으로 정합니다. 같은 원인이 같은 파일의 다른 곳에 있으면 함께 고치고 QA 에 표로 적습니다. 버그로 확정한 것은 docs/bug/2026-12-14-native-<주제>.md 를 씁니다.
고치는 파일: native/taide-native-ui/src/explorer.rs 의 header, shell.rs, settings-view.rs(언어 팝업과 사용자 테마 행. 원격 접속 항목은 rw-removal lane 이 고치므로 건드리지 않음), slot 헤더를 그리는 파일과 그 검사.
검사: UI crate cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_), 앱 cargo check --quiet --all-targets, 앱 lib 의 관련 필터 검사(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-visual.md. 기능표는 이 묶음이 근거를 바꾼 행만 고칩니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "visual" 입니다.
````

## 4단계: review:fix-desktop-3 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-3" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 의 기준 커밋 ca93f3c2 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 diff ca93f3c2 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-3)의 범위
2026-12-13 수정 lane 들이 데스크톱 쪽에 남긴 후속입니다. 검토 finding 전문 파일이 없는 항목이 많아 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 문서 절을 읽습니다.

원격은 2026-12-14 사용자 결정으로 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). 앞 lane 의 QA 문서가 '데스크톱과 원격 모두'라고 적은 항목은 데스크톱 부분만 합니다. native/taide-remote-web 과 앱의 remote-*.rs 는 고치지 않고, 공통 배경이 말하는 원격 사양·원격 진입 경로·remote-web wasm check 는 이 lane 에 해당하지 않습니다(같은 시간에 rw-removal lane 이 그 crate 를 걷어 냅니다).

화면 항목은 원본 TS(src/ 의 컴포넌트와 CSS)에서 배치 수치·색 토큰·상태를 먼저 확인하고, 원본과 같으면 고치지 않고 refuted 로 적습니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)과 그 원인이 되는 제품 코드를 고칩니다. 이 lane 은 그 검사 파일을 고치지 않고, 새 실제 App 검사가 필요하면 새 검사 파일이나 다른 기존 검사 파일에 더합니다.
- rw-removal lane 이 UI crate settings 쪽의 원격 접속 항목, system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수, THIRD_PARTY_LICENSES.md, 게이트 script, CI yml 을 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. 검사에서 글꼴 파일이 필요하면 기존 검사가 쓰는 경로 상수를 그대로 씁니다.
- 앱 lib 전체 실행에서 2026-12-13 CI 에서 흔들린 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다. 그 원인은 fix-desktop-flaky lane 이 다룹니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 5단계: fix:fix-desktop-3 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-3" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 (브랜치 lane/fix-desktop-3) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-flaky)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-3)의 범위
2026-12-13 수정 lane 들이 데스크톱 쪽에 남긴 후속입니다. 검토 finding 전문 파일이 없는 항목이 많아 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 문서 절을 읽습니다.

원격은 2026-12-14 사용자 결정으로 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). 앞 lane 의 QA 문서가 '데스크톱과 원격 모두'라고 적은 항목은 데스크톱 부분만 합니다. native/taide-remote-web 과 앱의 remote-*.rs 는 고치지 않고, 공통 배경이 말하는 원격 사양·원격 진입 경로·remote-web wasm check 는 이 lane 에 해당하지 않습니다(같은 시간에 rw-removal lane 이 그 crate 를 걷어 냅니다).

화면 항목은 원본 TS(src/ 의 컴포넌트와 CSS)에서 배치 수치·색 토큰·상태를 먼저 확인하고, 원본과 같으면 고치지 않고 refuted 로 적습니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사 파일(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)과 그 원인이 되는 제품 코드를 고칩니다. 이 lane 은 그 검사 파일을 고치지 않고, 새 실제 App 검사가 필요하면 새 검사 파일이나 다른 기존 검사 파일에 더합니다.
- rw-removal lane 이 UI crate settings 쪽의 원격 접속 항목, system_fonts.rs 와 ui-fonts.rs 의 검사 글꼴 경로 상수, THIRD_PARTY_LICENSES.md, 게이트 script, CI yml 을 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. 검사에서 글꼴 파일이 필요하면 기존 검사가 쓰는 경로 상수를 그대로 씁니다.
- 앱 lib 전체 실행에서 2026-12-13 CI 에서 흔들린 검사(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보)가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다. 그 원인은 fix-desktop-flaky lane 이 다룹니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): memory 묶음의 원인 진단과 실측에 한해, 실제 시스템 글꼴 목록과 글꼴 파일을 읽기 전용으로 읽는 임시 검사를 써서 실행해도 됩니다(읽기만 하고 쓰지 않음). 그 임시 검사는 커밋 대상에 남기지 않고 지웁니다. 남기는 검사는 주입한 글꼴 DB 와 주입 포트만 씁니다.

# 수정 (fix-desktop-3 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
