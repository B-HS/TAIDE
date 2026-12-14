# lane fix-desktop-6 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-6.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-6.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `fd704272`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6`(브랜치 `lane/fix-desktop-6`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-6:welcome (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-6" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 (브랜치 lane/fix-desktop-6) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 만 씁니다.
- 다른 lane(fix-desktop-4, fix-desktop-5, fix-desktop-7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-6)의 범위
사용자가 2026-12-14 에 병합된 개발 빌드를 직접 보고 알려 준 화면 버그 두 건(user-5, user-7)입니다. 사용자 문장: "Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아", "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네". 원문 기록은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 4절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표의 shell-26~31 행과 관련되지만 실행 순서 2번에서는 묶음 지시의 증상부터 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

화면 항목이므로 원본 TS(src/ 의 컴포넌트와 CSS, 공용 Button·Card 컴포넌트의 크기 규칙)에서 배치 수치·색 토큰·글꼴·상태를 먼저 확인합니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다.

## 경계
- 같은 시간에 fix-desktop-5 lane 이 native/taide-native-ui/src/shell.rs 의 닫기 글리프(slot 헤더와 탭), symbol-sidebar.rs, 설정 화면 파일들, theme-editor.rs 를 고칩니다. 이 lane 은 shell.rs 에서 Welcome 표면을 그리는 함수들과 그 호출부만 고치고 닫기 글리프·탭 막대·slot 헤더는 건드리지 않습니다.
- fix-desktop-4 lane 이 앱의 종료·프로젝트 닫힘 경로, '열고 이동' 응답 판정, 부하에서 흔들리는 앱 검사(shell layout, typescript, minimap, markdown, claude history 등)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않고, 새 실제 App 검사는 Welcome 을 다루는 기존 검사 파일이나 새 검사 파일에 둡니다.
- 앱 lib 전체 실행에서 Welcome 과 무관한 검사가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-7 lane 이 파일의 기본 열기 방식(html·htm·svg·csv 를 코드 편집기로)과 탐색기·탭 우클릭의 열기 방식 선택을 고칩니다(앱의 open_with.rs 와 열기 경로, UI crate 의 explorer.rs 컨텍스트 메뉴). 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (fix-desktop-6 1/2: welcome)
대상 ID: user-5
user-5: Welcome 화면의 내용이 가운데가 아니라 왼쪽 위에 붙어 있습니다.

사용자 캡처(2026-12-14, 프로젝트 안의 Welcome 탭)에서 보인 것: 제목 'TAIDE'와 힌트 'Open a folder to start a project', 버튼 세 개(Open Folder, Open File, New Terminal. New Terminal 은 둘째 줄로 넘어감), 'Keyboard Shortcuts' 카드가 편집 영역의 왼쪽 위(왼쪽에서 약 83px, 탭 줄 바로 아래)에서 시작합니다. 제목 글자가 원본보다 작고 굵지 않아 보입니다. 제목·힌트·버튼 줄 사이의 세로 간격이 거의 없습니다.

원본: src/features/welcome/welcome-screen.tsx 47~48행이 바깥을 'bg-app-background flex h-full w-full justify-center overflow-y-auto', 안쪽 열을 'my-auto flex w-96 flex-col gap-6 py-10'으로 둡니다. 곧 폭 384px 의 열이 가로 가운데, 세로 가운데(my-auto)에 놓이고, 내용이 영역보다 길면 위에서부터 스크롤됩니다(위아래 여백 py-10). 제목은 50행 'text-2xl font-semibold tracking-tight', 힌트는 51행, 버튼 줄은 55행 'flex flex-wrap items-center gap-2', 최근 프로젝트는 76~100행, 단축키 카드는 110~121행(Card 'py-4', 제목 줄, 'grid grid-cols-2 gap-x-4 gap-y-1.5 px-4 text-xs')입니다. 이 화면은 두 곳에서 같은 컴포넌트로 쓰입니다(src/widgets/welcome/welcome-container.tsx: 프로젝트가 없을 때의 전체 화면과 프로젝트 안의 welcome 탭).

native: Welcome 표면은 native/taide-native-ui/src/shell.rs 에서 그립니다(Region::Welcome, welcome_shortcut_grid 와 그 주변 함수, 데이터는 welcome.rs 의 WelcomeContent). 앱 쪽 배선은 native/taide-native-app/src/welcome.rs 입니다.

할 일:
1. 원본의 배치를 요소별로 표로 적습니다(바깥·안쪽 열의 정렬과 폭, 요소 사이 간격, 제목·힌트·버튼·섹션 머리·최근 프로젝트 행·단축키 카드의 글꼴 크기·굵기·자간·색 토큰·높이·padding·모서리, 버튼의 variant 별 모양과 아이콘 크기, 비활성 상태와 그때의 안내 문구, 최근 프로젝트 조회 실패 안내). 공용 Button·Card 의 수치는 src/shared/ui 에서 확인합니다.
2. native 의 두 사용처(프로젝트 0개 전체 화면, 프로젝트 안의 welcome 탭과 빈 pane 의 Welcome 분기)에서 같은 요소의 실제 사각형과 글꼴을 하네스로 재어 같은 표에 나란히 적습니다. 영역 크기를 넓은 것(예: 1100×800), 좁은 것(열 폭 384 보다 좁음), 낮은 것(내용보다 낮아 스크롤이 필요함) 세 가지로 잽니다.
3. 차이마다 결함인지 판정하고, 결함이면 그리기를 단언하는 실패 검사를 먼저 쓴 뒤 고칩니다. 최소한 이것을 단언합니다: (a) 넓은 영역에서 열의 가로 가운데가 영역의 가로 가운데와 같고 열 폭이 384, (b) 열의 세로 가운데가 영역의 세로 가운데와 같음, (c) 낮은 영역에서는 위쪽 여백 40 에서 시작해 스크롤되고 내용이 잘리지 않음, (d) 좁은 영역에서의 동작이 원본과 같음(원본의 w-96 이 줄어드는지 넘치는지 확인해 같게), (e) 요소 사이 간격(gap-6, gap-1, gap-2)과 제목 글꼴(크기 24px, semibold, tracking-tight), (f) 버튼 세 개의 줄바꿈이 원본과 같음(원본 수치로 계산해 384px 안에 셋이 한 줄에 들어가는지 먼저 확인), (g) 두 사용처가 같은 배치를 씀.
4. 사용자 캡처에는 탭 줄과 Welcome 내용 사이에 빈 띠와 그 아래 가로선이 보입니다. Welcome 탭에서 원본은 탭 줄 바로 아래부터 Welcome 영역인지(breadcrumb 나 도구 줄이 없는지) 확인하고, native 가 Welcome 탭에 원본에 없는 띠나 선을 그리면 고칩니다. 원본과 같으면 refuted 로 적습니다.
5. 실제 App 경로 검사: 프로젝트가 열린 상태에서 Welcome 탭이 활성일 때와 프로젝트가 0개일 때, Welcome 열이 영역 가운데에 그려지고 버튼 누름이 기존처럼 동작함을 단언합니다(기존 Welcome 검사가 위치에 기대고 있으면 원본 수치를 근거로 고치고 QA 에 표로 적음).
6. 같은 원인(가운데 정렬해야 할 열을 왼쪽 위에 그림)이 다른 빈 상태 화면에 있는지 UI crate 에서 후보를 찾아 QA 에 표로 적습니다. 고치는 것은 Welcome 으로 한정하고 나머지는 후보 목록으로 남깁니다.

완료 조건: 원본 대 native 수치 표, 실패 검사 → 통과 기록, UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco. 이 두 가지는 worktree 에 node_modules 가 없어 실행하지 못함), 앱 cargo check --quiet --all-targets, 앱 lib 의 welcome·shell 필터(-- --test-threads=2)와 string_audit, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. docs/bug/2026-12-14-native-welcome-not-centered.md(증상, 재현, 원인, 해결, 검증, 남은 위험)를 씁니다. 기능표는 shell-26~31 가운데 근거가 바뀐 행만 고칩니다.
고치는 파일: native/taide-native-ui/src/shell.rs 의 Welcome 표면 함수와 호출부, welcome.rs, 그 검사, 필요하면 native/taide-native-app/src/welcome.rs 와 Welcome 실제 App 검사.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md(사용자 실기 항목에 '프로젝트 안의 Welcome 탭과 프로젝트 0개 화면에서 내용이 가운데에 보이는지'를 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "welcome" 입니다.
````

## 2단계: impl:fix-desktop-6:cursor (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-6" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 (브랜치 lane/fix-desktop-6) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 만 씁니다.
- 다른 lane(fix-desktop-4, fix-desktop-5, fix-desktop-7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-6)의 범위
사용자가 2026-12-14 에 병합된 개발 빌드를 직접 보고 알려 준 화면 버그 두 건(user-5, user-7)입니다. 사용자 문장: "Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아", "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네". 원문 기록은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 4절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표의 shell-26~31 행과 관련되지만 실행 순서 2번에서는 묶음 지시의 증상부터 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

화면 항목이므로 원본 TS(src/ 의 컴포넌트와 CSS, 공용 Button·Card 컴포넌트의 크기 규칙)에서 배치 수치·색 토큰·글꼴·상태를 먼저 확인합니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다.

## 경계
- 같은 시간에 fix-desktop-5 lane 이 native/taide-native-ui/src/shell.rs 의 닫기 글리프(slot 헤더와 탭), symbol-sidebar.rs, 설정 화면 파일들, theme-editor.rs 를 고칩니다. 이 lane 은 shell.rs 에서 Welcome 표면을 그리는 함수들과 그 호출부만 고치고 닫기 글리프·탭 막대·slot 헤더는 건드리지 않습니다.
- fix-desktop-4 lane 이 앱의 종료·프로젝트 닫힘 경로, '열고 이동' 응답 판정, 부하에서 흔들리는 앱 검사(shell layout, typescript, minimap, markdown, claude history 등)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않고, 새 실제 App 검사는 Welcome 을 다루는 기존 검사 파일이나 새 검사 파일에 둡니다.
- 앱 lib 전체 실행에서 Welcome 과 무관한 검사가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-7 lane 이 파일의 기본 열기 방식(html·htm·svg·csv 를 코드 편집기로)과 탐색기·탭 우클릭의 열기 방식 선택을 고칩니다(앱의 open_with.rs 와 열기 경로, UI crate 의 explorer.rs 컨텍스트 메뉴). 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (fix-desktop-6 2/2: cursor)
대상 ID: user-7
user-7: 편집기 글자 영역 위에서 마우스 커서가 I자(텍스트) 모양이 아니라 화살표입니다.

단서: native/taide-native-ui/src 와 native/taide-native-app/src 에 egui 의 CursorIcon::Text 를 쓰는 곳이 없습니다(rg 로 확인됨). 편집기 표면은 native/taide-native-ui/src/editor_surface.rs 와 그 주변 모듈입니다.

원본: 편집기는 Monaco 입니다. 영역별 마우스 커서는 Monaco 의 CSS 와 옵션이 정합니다. /Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor 의 CSS(읽기 전용)에서 글자 영역(view-lines, mouseStyle 기본값), 줄 번호와 glyph margin, 접기 아이콘, minimap, 스크롤바, overview ruler, 링크(수식 키를 누른 채 올렸을 때), 찾기 위젯·완성 목록·hover 같은 겹침 위젯 위의 커서를 확인하고, 원본 TAIDE 가 편집기 옵션(src/ 의 Monaco 생성 옵션)이나 자체 CSS 로 바꾼 것이 있는지 확인해 표로 적습니다. diff 편집기와 읽기 전용 편집기도 같은 표에 넣습니다.

할 일:
1. 위 표대로 native 편집기의 영역별 커서를 맞춥니다. 글자 영역 위에서는 I자, 그 밖의 영역은 원본대로(기본 화살표, 누를 수 있는 곳은 원본이 pointer 면 pointer). 끌어서 선택하는 동안 포인터가 편집기 밖으로 나가도 원본처럼 유지되는지, 겹침 위젯이 글자 영역을 덮고 있을 때는 위젯의 커서가 우선하는지 확인합니다.
2. 검사는 하네스에서 포인터를 각 영역에 올린 프레임의 출력 커서(egui 의 platform_output.cursor_icon)를 단언합니다. 수정 전에 글자 영역 단언이 실패하는 것을 실행으로 확인합니다. 실제 App 경로 검사도 하나 둡니다(파일을 연 편집기의 글자 위에서 I자, 줄 번호 위에서 원본과 같은 모양).
3. 같은 원인이 다른 텍스트 표면에도 있는지 판정합니다. 터미널(원본 xterm 의 CSS: 글자 영역, 마우스 보고가 켜진 프로그램일 때, 링크 위), markdown 미리보기의 글자, 미리보기의 선택 가능한 글자, 편집기 안의 입력칸(찾기·바꾸기, 이름 바꾸기, 인라인 편집 입력)을 원본 CSS 와 대조해 표로 적고, 원본과 다르면 같은 방식으로 고칩니다. 터미널 표면은 native/taide-native-app/src/terminal_surface.rs 입니다. 범위가 커서 이 묶음 안에 끝내지 못하는 표면은 고치지 말고 후보 표로 남깁니다(편집기는 반드시 끝냄).
4. egui 가 커서를 정하는 순서(같은 프레임에서 뒤에 그린 위젯이 덮어씀)를 native/vendor 의 egui 소스에서 확인해, 편집기 위에 그리는 겹침 위젯과 충돌하지 않게 합니다. vendor fork 는 고치지 않습니다.

완료 조건: 원본 대 native 영역별 커서 표, 실패 검사 → 통과 기록, UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets, 앱 lib 의 편집기·터미널 관련 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. docs/bug/2026-12-14-native-editor-text-cursor.md 를 씁니다. 기능표는 근거가 바뀐 행만 고치고, 영역별 커서를 다루는 행이 없으면 editor 영역 표 끝에 새 행을 더합니다(원본 근거는 위에서 확인한 Monaco CSS 와 옵션).
고치는 파일: native/taide-native-ui/src/editor_surface.rs 와 편집기 겹침 위젯 파일, 3번에서 결함으로 판정한 표면의 파일과 그 검사.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-cursor.md(사용자 실기 항목에 편집기 글자·줄 번호·minimap·스크롤바 위의 커서 모양을 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "cursor" 입니다.
````

## 3단계: review:fix-desktop-6 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-6" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 의 기준 커밋 fd704272 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 diff fd704272 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-6)의 범위
사용자가 2026-12-14 에 병합된 개발 빌드를 직접 보고 알려 준 화면 버그 두 건(user-5, user-7)입니다. 사용자 문장: "Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아", "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네". 원문 기록은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 4절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표의 shell-26~31 행과 관련되지만 실행 순서 2번에서는 묶음 지시의 증상부터 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

화면 항목이므로 원본 TS(src/ 의 컴포넌트와 CSS, 공용 Button·Card 컴포넌트의 크기 규칙)에서 배치 수치·색 토큰·글꼴·상태를 먼저 확인합니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다.

## 경계
- 같은 시간에 fix-desktop-5 lane 이 native/taide-native-ui/src/shell.rs 의 닫기 글리프(slot 헤더와 탭), symbol-sidebar.rs, 설정 화면 파일들, theme-editor.rs 를 고칩니다. 이 lane 은 shell.rs 에서 Welcome 표면을 그리는 함수들과 그 호출부만 고치고 닫기 글리프·탭 막대·slot 헤더는 건드리지 않습니다.
- fix-desktop-4 lane 이 앱의 종료·프로젝트 닫힘 경로, '열고 이동' 응답 판정, 부하에서 흔들리는 앱 검사(shell layout, typescript, minimap, markdown, claude history 등)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않고, 새 실제 App 검사는 Welcome 을 다루는 기존 검사 파일이나 새 검사 파일에 둡니다.
- 앱 lib 전체 실행에서 Welcome 과 무관한 검사가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-7 lane 이 파일의 기본 열기 방식(html·htm·svg·csv 를 코드 편집기로)과 탐색기·탭 우클릭의 열기 방식 선택을 고칩니다(앱의 open_with.rs 와 열기 경로, UI crate 의 explorer.rs 컨텍스트 메뉴). 이 lane 은 그 파일들을 건드리지 않습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:fix-desktop-6 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-6" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 (브랜치 lane/fix-desktop-6) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 만 씁니다.
- 다른 lane(fix-desktop-4, fix-desktop-5, fix-desktop-7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-6)의 범위
사용자가 2026-12-14 에 병합된 개발 빌드를 직접 보고 알려 준 화면 버그 두 건(user-5, user-7)입니다. 사용자 문장: "Welcome 페이지도 좀 잘 해놔 중앙에없고 맨위에 붙어있잖아", "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네". 원문 기록은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 4절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표의 shell-26~31 행과 관련되지만 실행 순서 2번에서는 묶음 지시의 증상부터 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

화면 항목이므로 원본 TS(src/ 의 컴포넌트와 CSS, 공용 Button·Card 컴포넌트의 크기 규칙)에서 배치 수치·색 토큰·글꼴·상태를 먼저 확인합니다. GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다.

## 경계
- 같은 시간에 fix-desktop-5 lane 이 native/taide-native-ui/src/shell.rs 의 닫기 글리프(slot 헤더와 탭), symbol-sidebar.rs, 설정 화면 파일들, theme-editor.rs 를 고칩니다. 이 lane 은 shell.rs 에서 Welcome 표면을 그리는 함수들과 그 호출부만 고치고 닫기 글리프·탭 막대·slot 헤더는 건드리지 않습니다.
- fix-desktop-4 lane 이 앱의 종료·프로젝트 닫힘 경로, '열고 이동' 응답 판정, 부하에서 흔들리는 앱 검사(shell layout, typescript, minimap, markdown, claude history 등)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않고, 새 실제 App 검사는 Welcome 을 다루는 기존 검사 파일이나 새 검사 파일에 둡니다.
- 앱 lib 전체 실행에서 Welcome 과 무관한 검사가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-7 lane 이 파일의 기본 열기 방식(html·htm·svg·csv 를 코드 편집기로)과 탐색기·탭 우클릭의 열기 방식 선택을 고칩니다(앱의 open_with.rs 와 열기 경로, UI crate 의 explorer.rs 컨텍스트 메뉴). 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 수정 (fix-desktop-6 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-6/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
