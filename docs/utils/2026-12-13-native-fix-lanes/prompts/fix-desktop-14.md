# lane fix-desktop-14 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-14.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-14.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `59b4f4c8`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14`(브랜치 `lane/fix-desktop-14`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-14:dividers (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-14" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 (브랜치 lane/fix-desktop-14) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-14)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 두 건입니다. user-9: "그리고 프로젝트 | 프로젝트일떄 | 에 갖다대면 <|> 커서가나와야하는데 여기선 안나오고"(프로젝트 두 개를 나란히 둔 화면에서 사이의 분할선에 마우스를 올리면 좌우 크기 조절 커서가 나와야 하는데 나오지 않음). user-10: "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"(배치된 프로젝트 창의 이름 줄을 끌어 위치를 바꾸고 싶음. 원본에 없는 기능이고 사용자가 추가를 결정함). 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 사용자가 직접 확인합니다.

## 경계
- fix-desktop-13 lane 이 버튼 안 내용의 정렬(shell.rs 의 Welcome 버튼과 UI crate 의 버튼 helper)과 가운데에 놓여야 하는 안내·빈 상태 화면을 고칩니다. fix-desktop-12 lane 이 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯, toast 닫기 판정, 설정의 small 글자를 고칩니다. 이 lane 은 shell.rs 에서 slot·pane 분할선과 slot 헤더, project-drag.rs 만 고치고 Welcome 표면과 버튼 helper 는 건드리지 않습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개, application-shell-layout-tests.rs 에는 진단 값을 넣어 둠)를 고칩니다. 이 lane 의 새 실제 App 검사는 application-project-rail-tests.rs 나 새 검사 파일에 두고, 새 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행). slot-drag 묶음은 사용자 결정(docs/acknowledge/2026-12-15-native-slot-header-drag.md)으로 원본에 없는 기능을 더합니다. 그 결정이 정한 범위 밖의 새 기능은 만들지 않습니다.

# 이번 묶음 (fix-desktop-14 1/2: dividers)
대상 ID: user-9, d13-resize-handle-audit
user-9: 프로젝트(셸 slot)를 나란히 나눈 화면에서 사이의 분할선에 마우스를 올려도 크기 조절 커서가 나오지 않습니다.

원본: 분할선은 모두 src/features/split/pane-separator.tsx 의 PaneSeparator 하나입니다(18행: 가로로 나뉜 것은 cursor-col-resize, 세로로 나뉜 것은 cursor-row-resize, 바탕 bg-app-border, hover 때 bg-ring, 두께는 설정의 resizerThickness). 쓰는 곳은 src/widgets/app-shell/shell-slot-tree-view.tsx 133행(프로젝트 slot 사이), project-shell.tsx 154행(사이드바와 편집 영역 사이), src/widgets/editor-pane/editor-pane.tsx 503행(편집기와 미리보기 사이), src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx, 그리고 pane 분할(편집 영역을 나눈 pane 사이)입니다. 원본이 쓰는 분할 라이브러리(react-resizable-panels)가 끄는 동안 문서 전체에 커서를 거는지도 /Users/hyunseokbyun/development/TAIDE/node_modules 에서 확인합니다(끄는 동안 포인터가 분할선을 벗어나도 커서가 유지되는지).

native: slot 과 pane 의 분할선은 native/taide-native-ui/src/shell.rs 의 split_regions(3947행 부근)가 누름 영역을 만들고 호출부("pane-split" id 는 2009행 부근)가 끌기를 처리합니다. rg 로 보면 shell.rs 에서 크기 조절 커서를 내는 곳은 사이드바 분리선(3783행 부근 ResizeColumn)과 Problems 패널 분리선(3866행 부근 ResizeVertical) 두 곳뿐이고, slot·pane 분할선에는 없습니다.

할 일:
1. slot 분할선과 pane 분할선에 원본과 같은 커서를 냅니다: 좌우로 나뉜 것은 col-resize(egui CursorIcon::ResizeColumn), 위아래로 나뉜 것은 row-resize(CursorIcon::ResizeRow). hover 때와 끄는 동안 모두 내고, 끄는 동안 포인터가 누름 영역을 벗어나도 원본처럼 유지합니다. hover 색(bg-ring)과 두께(resizerThickness), 누름 영역 폭도 원본과 같은지 함께 확인합니다.
2. 검사: 하네스에서 slot 두 개를 나란히 둔 화면과 위아래로 둔 화면, pane 을 좌우·상하로 나눈 화면에서 분할선 위에 포인터를 올린 프레임의 출력 커서(platform_output.cursor_icon)와 분할선 색을 단언하고, 끄는 동안의 커서도 단언합니다. 수정 전에 실패하는 것을 실행으로 확인합니다. 실제 App 경로 검사도 하나 둡니다(프로젝트 두 개를 나란히 연 상태의 분할선 위 커서). 끌기 동작 자체(크기 저장)는 기존 검사가 그대로 통과해야 합니다.

d13-resize-handle-audit: 크기를 조절하는 손잡이를 모두 찾아 원본 커서와 대조합니다. 사이드바 분리선, Problems·터미널 등 아래 패널의 분리선(지금 ResizeVertical 인데 원본이 row-resize 인지 ns-resize 인지 확인), 편집기와 미리보기 사이, 보조 창의 분할선, Git 패널의 분리선(git-scm.rs), diff 보기의 sash, 설정이나 대화상자의 크기 조절 손잡이, 표 열 너비 조절이 있으면 그것까지. 곳마다 원본 클래스와 native 커서를 표로 적고 다르면 같은 방식으로 고칩니다. 편집기 겹침 위젯(완성 목록, 찾기 위젯, hover 문서)의 크기 조절 손잡이는 fix-desktop-10 이 다뤘고 fix-desktop-12 가 이어서 다루므로 표에만 적습니다.

완료 조건: 원본 대 native 손잡이 표, 실패 검사 → 통과 기록, 고치기 전후 통과 수, UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets, 앱 lib 의 shell_layout·project_rail·auxiliary 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. docs/bug/2026-12-15-native-split-divider-cursor.md 를 씁니다. 기능표는 근거가 바뀐 행만 고칩니다(slot·pane 분할을 다루는 shell 행의 비고).
고치는 파일: native/taide-native-ui/src/shell.rs 의 분할선 처리와 그 검사, 표에서 결함으로 판정한 손잡이의 파일. 앱의 application-shell-layout-tests.rs 는 fix-desktop-11 이 고치는 검사 파일이므로 새 실제 App 검사는 다른 검사 파일에 둡니다.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-dividers.md(사용자 실기 항목에 프로젝트 사이·pane 사이·사이드바 분리선 위의 커서를 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "dividers" 입니다.
````

## 2단계: impl:fix-desktop-14:slot-drag (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-14" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 (브랜치 lane/fix-desktop-14) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-14)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 두 건입니다. user-9: "그리고 프로젝트 | 프로젝트일떄 | 에 갖다대면 <|> 커서가나와야하는데 여기선 안나오고"(프로젝트 두 개를 나란히 둔 화면에서 사이의 분할선에 마우스를 올리면 좌우 크기 조절 커서가 나와야 하는데 나오지 않음). user-10: "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"(배치된 프로젝트 창의 이름 줄을 끌어 위치를 바꾸고 싶음. 원본에 없는 기능이고 사용자가 추가를 결정함). 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 사용자가 직접 확인합니다.

## 경계
- fix-desktop-13 lane 이 버튼 안 내용의 정렬(shell.rs 의 Welcome 버튼과 UI crate 의 버튼 helper)과 가운데에 놓여야 하는 안내·빈 상태 화면을 고칩니다. fix-desktop-12 lane 이 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯, toast 닫기 판정, 설정의 small 글자를 고칩니다. 이 lane 은 shell.rs 에서 slot·pane 분할선과 slot 헤더, project-drag.rs 만 고치고 Welcome 표면과 버튼 helper 는 건드리지 않습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개, application-shell-layout-tests.rs 에는 진단 값을 넣어 둠)를 고칩니다. 이 lane 의 새 실제 App 검사는 application-project-rail-tests.rs 나 새 검사 파일에 두고, 새 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행). slot-drag 묶음은 사용자 결정(docs/acknowledge/2026-12-15-native-slot-header-drag.md)으로 원본에 없는 기능을 더합니다. 그 결정이 정한 범위 밖의 새 기능은 만들지 않습니다.

# 이번 묶음 (fix-desktop-14 2/2: slot-drag)
대상 ID: user-10
user-10(사용자 결정으로 더하는 새 기능): 나란히 배치된 프로젝트 창의 헤더(프로젝트 이름 줄)를 끌어 위치를 바꿉니다. 결정 문서 docs/acknowledge/2026-12-15-native-slot-header-drag.md 를 처음에 끝까지 읽습니다.

원본에 있는 것(기준): 왼쪽 rail 의 프로젝트 아이콘을 끌면 slot 본문(헤더 아래)에 가장자리 1/4 띠 네 개와 가운데 1/2 영역이 생기고, 가장자리에 놓으면 그 slot 을 그 방향으로 나눠 프로젝트를 놓고 가운데에 놓으면 그 slot 의 프로젝트를 바꿉니다(src/widgets/app-shell/use-project-drag.ts, src/shared/lib/project-drag.ts 79~83행 resolveShellSlotDrop, src/widgets/app-shell/shell-slot-tree-view.tsx 49~110행, 끌기 미리보기는 app-shell.tsx 223행의 ProjectDragPreview). native 는 이것을 native/taide-native-ui/src/project-drag.rs 와 shell.rs 에 옮겨 두었습니다(기능표 shell-52, docs/quality-assurance/2026-10-26-native-project-drag 로 시작하는 문서). 헤더는 원본 src/features/shell-slot/shell-slot-header.tsx 와 기능표 shell-54 입니다.

메인 채택 결정:
1. 헤더를 끄는 것은 '그 slot 의 프로젝트를 rail 에서 끄는 것'과 같게 처리합니다. 끌기 자료(프로젝트 id), 놓기 영역과 판정, 미리보기, 요청 경로(기존 OpenProjectInSlot, 실패 toast), 취소(Escape, 창 크기 변경), 끄는 동안 web preview 숨김까지 rail 끌기의 기존 코드를 그대로 씁니다. 판정과 요청을 헤더용으로 복사하지 않고 끌기의 출발점만 하나 더합니다. 새 서버 명령을 만들지 않습니다.
2. 먼저 확인할 것: 이미 어떤 slot 에 놓여 있는 프로젝트를 rail 에서 끌어 다른 slot 의 가장자리나 가운데에 놓으면 지금 어떻게 되는지(원래 slot 에서 빠지고 옮겨지는지, 두 곳에 보이는지, 거절되는지)를 서버 쪽 코드(crates/ 의 project_open_in_slot 처리)와 기존 검사로 확인해 QA 에 적습니다. 헤더 끌기의 결과는 그 동작과 같습니다. 자기 slot 의 가운데에 놓는 것은 원본 규칙대로 요청하지 않습니다(resolveShellSlotDrop 81행). 자기 slot 의 가장자리에 놓는 경우는 rail 끌기와 같은 결과가 나오게 두고, 그 결과가 무엇인지 검사로 고정합니다. rail 끌기 자체가 이미 배치된 프로젝트에서 원본과 다르게 동작하면 그것은 결함이므로 먼저 고칩니다.
3. 끌기 시작 조건은 rail 끌기와 같은 이동 거리 문턱을 씁니다(원본 use-project-drag.ts 의 sensor 설정과 native project-drag.rs 의 대응 상수). 문턱을 넘지 않은 누름은 지금처럼 그 slot 에 포커스를 줍니다. 닫기 버튼과 root 누락 경고 아이콘 위에서 시작한 누름은 끌기가 되지 않습니다.
4. 헤더는 slot 이 둘 이상이고 Zen 이 아닐 때만 보이므로(shell-54) 그때만 끌 수 있습니다. 끄는 동안 헤더 자신의 모양(원본 rail 아이콘이 끌릴 때의 표시에 대응하는 것)은 rail 끌기의 미리보기를 그대로 쓰고 헤더에는 새 장식을 더하지 않습니다.
5. 접근성과 커서: 헤더에 새 역할이나 문구를 더하지 않습니다(카탈로그에 없는 문구를 만들지 않음). 마우스 커서는 rail 아이콘 위와 같은 규칙을 씁니다.
6. 프로젝트 rail 을 숨긴 상태나 보조 창에서 헤더가 보이면 그 창 안에서의 끌기만 지원합니다(rail 끌기가 지원하는 범위와 같게). 창 사이 이동은 만들지 않습니다.

검사: UI 하네스에서 (a) 헤더를 문턱 넘게 끌면 놓기 영역이 나타나고 미리보기가 그려짐, (b) 다른 slot 의 가장자리 네 곳과 가운데에 놓았을 때의 요청이 rail 끌기와 같음, (c) 자기 slot 가운데에 놓으면 요청 없음, (d) Escape 와 창 크기 변경으로 취소, (e) 문턱 아래 누름은 포커스만, (f) 닫기 버튼에서 시작하면 끌기가 아님. 실제 App 경로에서 프로젝트 두 개를 나란히 연 뒤 한쪽 헤더를 끌어 다른 쪽의 반대편 가장자리에 놓으면 두 프로젝트의 좌우가 바뀌고 layout 이 저장됨을 단언합니다. 새 기능이므로 수정 전 실패는 '헤더를 끌어도 놓기 영역이 나타나지 않는다'로 확인합니다. rail 끌기의 기존 검사는 모두 그대로 통과해야 합니다.

완료 조건: 이미 배치된 프로젝트의 rail 끌기 동작 표(서버 근거), 결정 1~6 의 구현 근거, 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets, 앱 lib 의 project_rail·shell_layout·ipc_sync 필터(-- --test-threads=2)와 string_audit, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표 shell 영역 표 끝에 새 행을 더합니다(원본 근거 칸에 '원본에 없음, 2026-12-15 사용자 결정(docs/acknowledge/2026-12-15-native-slot-header-drag.md)'). 상단 합계 표는 건드리지 않습니다. docs/handoff/native-completion/10-remaining-shell.md 의 slot 절에 갱신(2026-12-15) 한 줄을 적습니다.
고치는 파일: native/taide-native-ui/src/shell.rs 의 slot 헤더와 끌기 연결, project-drag.rs, 그 검사, 필요하면 앱의 project rail 배선과 application-project-rail-tests.rs.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-slot-drag.md(원본과 다르게 둔 점 절에 이 결정을 적고, 사용자 실기 항목에 헤더를 끌어 좌우·상하로 옮기기와 취소를 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "slot-drag" 입니다.
````

## 3단계: review:fix-desktop-14 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-14" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 의 기준 커밋 59b4f4c8 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 diff 59b4f4c8 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-14)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 두 건입니다. user-9: "그리고 프로젝트 | 프로젝트일떄 | 에 갖다대면 <|> 커서가나와야하는데 여기선 안나오고"(프로젝트 두 개를 나란히 둔 화면에서 사이의 분할선에 마우스를 올리면 좌우 크기 조절 커서가 나와야 하는데 나오지 않음). user-10: "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"(배치된 프로젝트 창의 이름 줄을 끌어 위치를 바꾸고 싶음. 원본에 없는 기능이고 사용자가 추가를 결정함). 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 사용자가 직접 확인합니다.

## 경계
- fix-desktop-13 lane 이 버튼 안 내용의 정렬(shell.rs 의 Welcome 버튼과 UI crate 의 버튼 helper)과 가운데에 놓여야 하는 안내·빈 상태 화면을 고칩니다. fix-desktop-12 lane 이 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯, toast 닫기 판정, 설정의 small 글자를 고칩니다. 이 lane 은 shell.rs 에서 slot·pane 분할선과 slot 헤더, project-drag.rs 만 고치고 Welcome 표면과 버튼 helper 는 건드리지 않습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개, application-shell-layout-tests.rs 에는 진단 값을 넣어 둠)를 고칩니다. 이 lane 의 새 실제 App 검사는 application-project-rail-tests.rs 나 새 검사 파일에 두고, 새 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:fix-desktop-14 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-14" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 (브랜치 lane/fix-desktop-14) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-14)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 두 건입니다. user-9: "그리고 프로젝트 | 프로젝트일떄 | 에 갖다대면 <|> 커서가나와야하는데 여기선 안나오고"(프로젝트 두 개를 나란히 둔 화면에서 사이의 분할선에 마우스를 올리면 좌우 크기 조절 커서가 나와야 하는데 나오지 않음). user-10: "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"(배치된 프로젝트 창의 이름 줄을 끌어 위치를 바꾸고 싶음. 원본에 없는 기능이고 사용자가 추가를 결정함). 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 사용자가 직접 확인합니다.

## 경계
- fix-desktop-13 lane 이 버튼 안 내용의 정렬(shell.rs 의 Welcome 버튼과 UI crate 의 버튼 helper)과 가운데에 놓여야 하는 안내·빈 상태 화면을 고칩니다. fix-desktop-12 lane 이 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯, toast 닫기 판정, 설정의 small 글자를 고칩니다. 이 lane 은 shell.rs 에서 slot·pane 분할선과 slot 헤더, project-drag.rs 만 고치고 Welcome 표면과 버튼 helper 는 건드리지 않습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개, application-shell-layout-tests.rs 에는 진단 값을 넣어 둠)를 고칩니다. 이 lane 의 새 실제 App 검사는 application-project-rail-tests.rs 나 새 검사 파일에 두고, 새 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-14 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행). slot-drag 묶음은 사용자 결정(docs/acknowledge/2026-12-15-native-slot-header-drag.md)으로 원본에 없는 기능을 더합니다. 그 결정이 정한 범위 밖의 새 기능은 만들지 않습니다.

# 수정 (fix-desktop-14 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
