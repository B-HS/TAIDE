# lane fix-desktop-18 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-18.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-18.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `27328e5e`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18`(브랜치 `lane/fix-desktop-18`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-18:fallback-stack (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-18" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 (브랜치 lane/fix-desktop-18) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-18)의 범위
2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 native job 이 UI crate 의 --test workbench 4건으로 실패했습니다. 같은 커밋의 로컬 게이트(gate-1215d)는 통과했습니다. 앱 검사 1680건은 CI 에서 모두 통과했습니다. 이 lane 은 그 4건의 원인을 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 메인의 진단을 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 UI crate 의 버튼 훑기 검사(button_audit 를 쓰는 새 검사 추가), 가운데 안내 화면, tests/workbench.rs 의 assert_fallback 가운데 '좁은 rail(56px) fallback 의 글 넘침' 단언과 error-boundary.rs 의 좁은 rail 줄바꿈을 고칩니다. 이 lane 은 button-audit.rs 의 측정 방식(painted, content_block)과 error-boundary.rs 의 stack 영역, 그리고 그 검사만 고치고, rail 줄바꿈과 다른 화면의 배치는 건드리지 않습니다. assert_fallback 은 꼭 필요한 최소 변경만 합니다(병합 때 충돌이 납니다).
- fix-desktop-16 lane 이 우클릭 메뉴, slot 헤더 끌기와 분할선, 겹침 위젯 커서를, fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 이 lane 은 앱 crate 를 고치지 않습니다(앱 crate 의 검사가 button_audit 의 바뀐 측정에 영향을 받는지는 확인합니다).

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 하나뿐인 묶음 fallback-stack 진행 중(끝난 묶음 없음). 변경 4개 파일(UI button-audit.rs, button-audit-tests.rs, error-boundary.rs, error-boundary-tests.rs), QA 문서는 아직 없습니다. CI 설정 재현용 target(<lane target>-nodebug)에는 앞 작업자의 빌드가 남아 있습니다. 이어서 합니다. 이 lane 이 끝나기 전에는 push 의 CI native job 이 workbench 4건으로 실패하므로 네 lane 가운데 먼저 끝내 병합할 가치가 가장 큽니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): CI 설정 재현을 위해 'env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo …' 처럼 env 명령으로 환경 변수를 준 cargo 한 줄을 실행해도 됩니다(변수 대입 금지의 예외). 그 실행의 --target-dir 는 묶음 지시가 적은 별도 경로(<lane target>-nodebug)를 씁니다. 저장소 밖 로그 파일 하나를 읽기 전용으로 읽습니다(묶음 지시의 CI 로그). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 게이트 script 와 CI yml 은 고치지 않습니다(CI 의 빌드 설정에 검사를 맞추려고 설정을 바꾸지 않음). 고치기 전에 UI crate 전체의 통과 수를 먼저 적습니다.

# 이번 묶음 (fix-desktop-18 1/1: fallback-stack)
대상 ID: ci18-fallback-stack, ci18-build-dependent-tests
CI 에서만 실패하는 오류 경계 fallback 검사 4건의 원인을 고칩니다.

ci18-fallback-stack: 실패한 검사는 welcome_fallback은_프로젝트가_생겨_사라졌다가_다시_0개가_되면_새_welcome으로_그린다, welcome_panic은_welcome만_fallback으로_바꾸고_상태표시줄을_유지하며_재시도로_새로_그린다, 루트_fallback은_진행_중인_탭과_프로젝트_drag를_버려_재시도_뒤에_떨구지_않는다, 루트_panic은_창_전체를_fallback으로_바꾸고_그_pass_intent를_버리며_재시도는_창을_다시_적재한다 입니다. 모두 tests/workbench.rs 의 assert_fallback 에서 'errorBoundary.welcome: content [[-758.8 296.5] - [2028.8 1189.0]] is [-5.0 340.2] off the center of [[0.0 29.0] - [1280.0 776.0]]' 같은 메시지로 실패했습니다(로그: /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49565374049/ui.log, 읽기 전용).

메인의 진단(코드로 다시 확인할 것):
1. fallback 은 debug 빌드에서 stack 을 보여 줍니다(error-boundary.rs 의 stack 함수: 'panicked at …' 과 Backtrace::force_capture()). backtrace 의 줄 수와 줄 길이는 빌드 설정에 따라 다릅니다. CI 는 CARGO_PROFILE_DEV_DEBUG=0 이라 파일·줄 번호 줄이 없어 짧고, 로컬은 깁니다.
2. button-audit.rs 의 painted·collect 는 clip rect 와 겹치는 도형을 고른 뒤 도형의 '잘리지 않은 전체 rect' 를 내용으로 씁니다. content_block 은 rect 의 중심이 영역 안에 있는 것만 합칩니다. 그래서 scroll area 안에서 잘려 보이는 stack 글 전체(폭 2787, 높이 약 840)가 내용으로 잡히는지가 backtrace 길이에 달려 있습니다. CI 길이에서는 중심이 영역 안이라 잡혀 가운데 단언이 깨지고, 로컬 길이에서는 중심이 영역 밖이라 걸러져 우연히 통과합니다.
3. 제품 결함 후보: 실패 메시지의 x 범위(-758.8 ~ 2028.8)는 stack 글이 scroll area 안에서 가로 가운데로 놓였다는 뜻입니다. 왼쪽 절반이 음수 x 로 나가 스크롤로 닿을 수 없고 줄 머리가 잘립니다. 원본은 src/shared/ui/error-boundary.tsx 76행 `<pre className='text-status-error max-h-32 max-w-full overflow-auto text-left text-[10px]'>` 입니다: 글은 왼쪽 정렬이고, 상자는 내용 폭(최대 부모 폭)과 내용 높이(최대 128px)이며 넘치면 왼쪽 위부터 스크롤합니다. 내용이 부모보다 좁으면 상자가 내용 폭으로 줄어 부모의 items-center 로 가운데에 놓입니다.

할 일:
1. 재현: CI 와 같은 설정으로 실패를 먼저 봅니다. 'env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18-nodebug --test workbench -- welcome_fallback welcome_panic 루트_fallback 루트_panic' 한 줄입니다(설정이 달라 전체를 다시 빌드하므로 target 을 따로 둠). 메인이 같은 명령으로 재현을 돌렸고 결과는 지시문 끝의 '메인 재현 결과'에 있습니다.
2. 빌드 설정과 무관한 검사를 먼저 씁니다. stack 문자열을 정해 넣을 수 있는 경로(검사에서 Failure 를 만드는 기존 방법, 없으면 error-boundary.rs 의 검사 전용 생성 경로)를 써서 세 경우를 단언합니다: (가) stack 이 영역보다 좁고 128px 보다 낮음 → 상자가 내용 크기이고 fallback 묶음 전체가 영역 가운데, (나) stack 이 영역보다 넓음 → 보이는 stack 상자의 왼쪽이 영역 안이고 첫 글자가 상자의 왼쪽 끝에서 시작하며 가로 막대가 나오고, 끝까지 스크롤하면 줄 끝이 보임, (다) stack 이 128px 보다 높음 → 상자 높이 128, 세로 막대, 묶음 전체는 여전히 가운데. 이 검사들이 지금 코드에서 실패하는 것을 실행으로 확인합니다.
3. 제품을 고칩니다: stack 글이 scroll area 안에서 왼쪽 위에서 시작하게 하고, 상자 크기를 원본 규칙(내용 크기, 최대 부모 폭·128px)으로 맞춥니다. fix-desktop-12 가 넣은 기본 스크롤 막대(ui_scroll::show_default)는 유지합니다.
4. 측정을 고칩니다: button-audit.rs 의 painted 가 도형의 보이는 부분(clip rect 와의 교차)을 내용으로 쓰게 합니다. 이 변경이 button_audit 를 쓰는 다른 검사(UI crate 전체와 앱 crate 의 welcome·file_loading 검사 등)의 결과를 바꾸는지 전체 실행으로 확인하고, 바뀌는 검사가 있으면 원인을 하나씩 판정합니다(잘린 내용을 재던 검사라면 그 검사가 틀렸던 것이고, 고친 뒤의 값이 원본과 맞는지 확인). 단언을 지우거나 약하게 하지 않습니다.
5. 같은 부류 점검: 검사 결과가 backtrace 길이나 절대 경로 길이처럼 빌드 환경에 달린 값에 좌우되는 곳이 UI crate 검사에 더 있는지 찾습니다(Backtrace, env!, file!, 현재 디렉터리, 사용자 이름이 들어가는 문자열을 그려 놓고 위치를 단언하는 검사). 있으면 표로 적고 같은 방식으로 고칩니다.
6. 확인: 고친 뒤 debug 정보가 있는 설정(평소 명령)과 없는 설정(위 env 명령)에서 workbench 전체와 UI crate 전체(-- --skip snippet_ --skip 설치된_monaco)가 모두 통과해야 합니다. 두 설정의 통과 수를 QA 에 적습니다.

완료 조건: 실패 검사 → 통과 기록(두 빌드 설정 모두), 고치기 전후 통과 수. UI cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사 두 설정, 앱 cargo check --quiet --all-targets(기본과 --features inspection), 앱 lib 의 welcome·file_loading·error_boundary 관련 필터(-- --test-threads=2), UI clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 docs/bug/2026-12-16-native-error-boundary-stack.md, 검사 결함은 docs/bug/2026-12-16-native-ui-test-build-dependent-measure.md. 기능표 commands-ui-82 행의 근거를 고칩니다(상단 합계 표는 건드리지 않음). docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-16, fix-desktop-18)' 한 줄을 적습니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(사용자 실기 항목: debug 빌드에서 오류 화면의 stack 이 왼쪽부터 보이고 스크롤되는지)

메인 재현 결과: 2026-12-16 00:15 에 메인 작업 트리(13141dd0 의 코드)에서 위 env 명령으로 네 검사가 CI 와 똑같은 값으로 실패했습니다(0 passed; 4 failed; 96 filtered out, 첫 메시지 'content [[-758.8 296.5] - [2028.8 1189.0]] is [-5.0 340.2] off the center of [[0.0 29.0] - [1280.0 776.0]]'). debug 정보가 있는 평소 설정에서는 같은 코드가 통과합니다(gate-1215d 의 UI 1176 통과). 즉 실패는 부하나 시점이 아니라 빌드 설정으로 결정됩니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "fallback-stack" 입니다.
````

## 2단계: review:fix-desktop-18 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-18" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 의 기준 커밋 27328e5e 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 diff 27328e5e --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-18)의 범위
2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 native job 이 UI crate 의 --test workbench 4건으로 실패했습니다. 같은 커밋의 로컬 게이트(gate-1215d)는 통과했습니다. 앱 검사 1680건은 CI 에서 모두 통과했습니다. 이 lane 은 그 4건의 원인을 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 메인의 진단을 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 UI crate 의 버튼 훑기 검사(button_audit 를 쓰는 새 검사 추가), 가운데 안내 화면, tests/workbench.rs 의 assert_fallback 가운데 '좁은 rail(56px) fallback 의 글 넘침' 단언과 error-boundary.rs 의 좁은 rail 줄바꿈을 고칩니다. 이 lane 은 button-audit.rs 의 측정 방식(painted, content_block)과 error-boundary.rs 의 stack 영역, 그리고 그 검사만 고치고, rail 줄바꿈과 다른 화면의 배치는 건드리지 않습니다. assert_fallback 은 꼭 필요한 최소 변경만 합니다(병합 때 충돌이 납니다).
- fix-desktop-16 lane 이 우클릭 메뉴, slot 헤더 끌기와 분할선, 겹침 위젯 커서를, fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 이 lane 은 앱 crate 를 고치지 않습니다(앱 crate 의 검사가 button_audit 의 바뀐 측정에 영향을 받는지는 확인합니다).

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 하나뿐인 묶음 fallback-stack 진행 중(끝난 묶음 없음). 변경 4개 파일(UI button-audit.rs, button-audit-tests.rs, error-boundary.rs, error-boundary-tests.rs), QA 문서는 아직 없습니다. CI 설정 재현용 target(<lane target>-nodebug)에는 앞 작업자의 빌드가 남아 있습니다. 이어서 합니다. 이 lane 이 끝나기 전에는 push 의 CI native job 이 workbench 4건으로 실패하므로 네 lane 가운데 먼저 끝내 병합할 가치가 가장 큽니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 3단계: fix:fix-desktop-18 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-18" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 (브랜치 lane/fix-desktop-18) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-18)의 범위
2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 native job 이 UI crate 의 --test workbench 4건으로 실패했습니다. 같은 커밋의 로컬 게이트(gate-1215d)는 통과했습니다. 앱 검사 1680건은 CI 에서 모두 통과했습니다. 이 lane 은 그 4건의 원인을 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 메인의 진단을 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 UI crate 의 버튼 훑기 검사(button_audit 를 쓰는 새 검사 추가), 가운데 안내 화면, tests/workbench.rs 의 assert_fallback 가운데 '좁은 rail(56px) fallback 의 글 넘침' 단언과 error-boundary.rs 의 좁은 rail 줄바꿈을 고칩니다. 이 lane 은 button-audit.rs 의 측정 방식(painted, content_block)과 error-boundary.rs 의 stack 영역, 그리고 그 검사만 고치고, rail 줄바꿈과 다른 화면의 배치는 건드리지 않습니다. assert_fallback 은 꼭 필요한 최소 변경만 합니다(병합 때 충돌이 납니다).
- fix-desktop-16 lane 이 우클릭 메뉴, slot 헤더 끌기와 분할선, 겹침 위젯 커서를, fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 이 lane 은 앱 crate 를 고치지 않습니다(앱 crate 의 검사가 button_audit 의 바뀐 측정에 영향을 받는지는 확인합니다).

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 하나뿐인 묶음 fallback-stack 진행 중(끝난 묶음 없음). 변경 4개 파일(UI button-audit.rs, button-audit-tests.rs, error-boundary.rs, error-boundary-tests.rs), QA 문서는 아직 없습니다. CI 설정 재현용 target(<lane target>-nodebug)에는 앞 작업자의 빌드가 남아 있습니다. 이어서 합니다. 이 lane 이 끝나기 전에는 push 의 CI native job 이 workbench 4건으로 실패하므로 네 lane 가운데 먼저 끝내 병합할 가치가 가장 큽니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): CI 설정 재현을 위해 'env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo …' 처럼 env 명령으로 환경 변수를 준 cargo 한 줄을 실행해도 됩니다(변수 대입 금지의 예외). 그 실행의 --target-dir 는 묶음 지시가 적은 별도 경로(<lane target>-nodebug)를 씁니다. 저장소 밖 로그 파일 하나를 읽기 전용으로 읽습니다(묶음 지시의 CI 로그). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 게이트 script 와 CI yml 은 고치지 않습니다(CI 의 빌드 설정에 검사를 맞추려고 설정을 바꾸지 않음). 고치기 전에 UI crate 전체의 통과 수를 먼저 적습니다.

# 수정 (fix-desktop-18 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-18/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
