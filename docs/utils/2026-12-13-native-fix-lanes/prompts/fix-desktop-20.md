# lane fix-desktop-20 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-20.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-20.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `5cf6e5ff`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20`(브랜치 `lane/fix-desktop-20`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-20:git-panels (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-20" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 (브랜치 lane/fix-desktop-20) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 이 lane 의 항목은 모두 원본에 있는 모양·동작을 맞추는 일입니다. 항목마다 원본(src/ 와 메인 작업 트리 node_modules 의 라이브러리 소스)을 먼저 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA 에 적어 refuted 로 돌려줍니다. 새 기능·새 화면·새 문구는 만들지 않습니다. Cargo.toml·Cargo.lock, crates/, src-tauri, src/ 는 고치지 않습니다.

# 이번 묶음 (fix-desktop-20 1/4: git-panels)
대상 ID: g20-stash-commit-history-sweep, g20-git-hover-actions, g20-diff-failure-center, g20-graph-separator-keyboard, g20-divider-release-tests
Git 패널 쪽에 남은 훑기와 분리선을 마무리합니다.

g20-stash-commit-history-sweep: git stash 목록, 커밋 상세, 파일 이력 화면의 버튼·누름 대상을 훑습니다(button-sweep QA 3.3절 1행). 원본은 src 의 stash-list.tsx, commit-detail-panel.tsx, file-history-panel.tsx(경로는 rg 로 찾음), native 는 UI git-scm.rs 의 stash 구역, git-commit-detail.rs, git-history.rs 입니다. stash 항목이 있는 저장소, 커밋 하나를 고른 상세, 파일 하나의 이력을 실제로 그리는 하네스를 만들어 잽니다.
g20-git-hover-actions: git 변경 행에 포인터를 올렸을 때 나오는 동작 아이콘과 구역 머리의 hover 동작(원본 status-row-item.tsx 78-90, git-section-header.tsx 103-111)을 hover 상태로 그려 잽니다. 아이콘 크기·간격·세로 가운데와 행 글자가 아이콘에 가려지는 방식(원본이 글을 줄이는지 덮는지)을 원본과 맞춥니다.
g20-diff-failure-center: 커밋 상세와 파일 이력 패널에서 diff 를 불러오지 못했을 때의 안내(UI git-commit-detail.rs 226-252 부근, git-history.rs 235 부근)가 패널 가운데인지 empty_state_findings 로 잽니다(centered-states QA 6절 5행). 실패 상태는 기존 주입 포트로 만듭니다.
g20-graph-separator-keyboard(메인 채택 결정: 원본 기능의 빈칸이므로 구현): Git 변경 목록과 그래프 사이 분리선은 원본에서 다른 분리선과 같은 PaneSeparator(react-resizable-panels Separator)라 누르면 초점을 받고 화살표·Home·End·Enter 로 크기를 바꿉니다. native 는 키보드 크기 조절과 누름 초점이 없습니다(기능표 git-30, slot-drag QA 4.2절). 원본의 키 동작(걸음 크기, Home·End·Enter 의 뜻, 접힘과의 관계)을 node_modules 의 react-resizable-panels 소스와 git-panel.tsx 649 부근으로 확인한 뒤, 사이드바 분리선(shell.rs explorer_resize, 기능표 shell-57, 체크시트 T-2)이 이미 구현한 방식과 같은 구조로 넣습니다. 영속 높이(gitGraphPanelSizePx)와 최소 크기 미만에서 접힘으로 기록하는 기존 규칙을 지킵니다.
g20-divider-release-tests: 보조 창 탐색기 분리선, Problems 위 분리선, Git 그래프 분리선에 '끌었다 놓은 뒤의 색' 전용 검사가 없습니다(slot-drag QA 8절 1행). application-shell-dividers-tests.rs 의 검사가 slot·사이드바·Markdown 에 쓰는 것과 같은 단언(놓은 프레임과 repaint 가 끝날 때까지 '포인터가 선 상자 위면 ring, 아니면 border', 포인터를 밖으로 옮기면 border)을 세 분리선에 더합니다. pane 분할선의 실제 App 검사(8절 2행)도 같은 도우미로 더합니다. 다른 결과가 나오면 고칩니다.

완료 조건: 실패 검사 → 통과 기록(결함이 있던 항목), 화면별 잰 대상 수, 고치기 전후 통과 수. UI cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets(기본과 --features inspection), 앱 lib 의 git·shell_dividers·auxiliary·problems 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 원인 단위로 docs/bug/2026-12-22-native-git-<주제>.md. 기능표 git-30 과 고친 화면의 행 근거를 고칩니다(상단 합계 표는 건드리지 않음).
QA 문서: docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-git-panels.md(화면별 원본 규칙 표, 판정 표, 사용자 실기 항목, 테스트 부채)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-22)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "git-panels" 입니다.
````

## 2단계: impl:fix-desktop-20:dialogs-previews (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-20" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 (브랜치 lane/fix-desktop-20) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 이 lane 의 항목은 모두 원본에 있는 모양·동작을 맞추는 일입니다. 항목마다 원본(src/ 와 메인 작업 트리 node_modules 의 라이브러리 소스)을 먼저 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA 에 적어 refuted 로 돌려줍니다. 새 기능·새 화면·새 문구는 만들지 않습니다. Cargo.toml·Cargo.lock, crates/, src-tauri, src/ 는 고치지 않습니다.

# 이번 묶음 (fix-desktop-20 2/4: dialogs-previews)
대상 ID: d20-tag-snippet-dialogs, d20-plugin-manager, d20-status-error-banner, d20-preview-toolbars, d20-outline-rows, d20-sheet-truncation-line, d20-commit-textarea-line-height
대화상자, 설정, 미리보기, outline 에 남은 훑기와 작은 차이를 마무리합니다. 앞 묶음의 QA 를 먼저 읽고 같은 방법을 씁니다.

d20-tag-snippet-dialogs: git 태그 만들기 대화상자(원본 create-tag-dialog.tsx, native UI git-graph.rs 의 tag_dialog)와 새 스니펫 파일 대화상자(원본 new-snippet-file-dialog.tsx, native UI snippet-editor.rs)를 실제로 띄워 입력 줄·footer 버튼·제목의 정렬을 잽니다(button-sweep QA 3.3절 2·3행).
d20-plugin-manager: 원본 plugin-manager.tsx, plugin-install-button.tsx, plugin-list-body.tsx 에 대응하는 native 화면이 설정 Plugins section 말고 따로 있는지 먼저 확인합니다. 있으면 훑고, 설정 section 이 전부면 그 section 의 행(설치·제거·켜기 버튼, 설치 중 표시)이 원본 목록 본문과 같은지 원본 줄 번호로 대조해 QA 에 적습니다.
d20-status-error-banner: 원본 status-error-banner.tsx(밑줄 button 이 든 띠)에 대응하는 native 화면을 찾습니다(상태바나 패널의 오류 띠). 대응 화면이 있으면 훑고, 없으면 원본에서 그 띠가 뜨는 조건과 native 가 그 조건에서 무엇을 그리는지 확인해 QA 에 적습니다. 원본에 있는 화면이 native 에 아예 없으면 구현하지 말고 unresolved 에 '없는 화면'으로 돌려줍니다(범위 판단은 메인).
d20-preview-toolbars: 프레젠테이션 미리보기와 스프레드시트 미리보기의 도구 줄(원본 presentation-preview.tsx, spreadsheet-preview.tsx, native 앱 preview_presentation*, preview_spreadsheet_surface.rs)의 버튼·글·구분선 정렬을 잽니다.
d20-outline-rows: outline 패널의 심볼 행(원본 outline-symbol-row.tsx, native UI symbol-outline.rs)을 심볼이 있는 상태로 그려 접기 화살표·종류 아이콘·이름·세부 글의 정렬과 들여쓰기를 잽니다(지금은 빈 상태만 잼).
d20-sheet-truncation-line: 시트 잘림 안내 줄이 원본 높이 25(spreadsheet-preview.tsx 75 의 border-b px-3 py-1 text-xs)인데 native 는 border 를 아래 padding 의 마지막 1px 위에 그려 24 입니다(scrollbars QA 6절 4행). 원본처럼 내용 24 아래에 border 1 이 오게 고칩니다.
d20-commit-textarea-line-height: 커밋 메시지 입력의 줄 높이가 원본 text-xs 의 16 이 아니라 글꼴 행 높이입니다(scrollbars QA 6절 5행). 넘침이 시작되는 줄 수가 원본(네 번째 줄)과 같아지게 줄 높이를 16 으로 맞출 수 있는지 봅니다. egui TextEdit 가 줄 높이를 받는 방법(LayoutJob 의 line_height 를 쓰는 layouter)이 이미 다른 입력(예: 검색 입력, 스니펫 본문)에 쓰이고 있으면 같은 방식으로 맞추고, 벤더 fork 를 고쳐야만 되면 고치지 말고 이유를 QA 에 적습니다.

완료 조건: 실패 검사 → 통과 기록(결함이 있던 항목), 화면별 잰 대상 수, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 preview·settings·git·outline·snippet 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 docs/bug/2026-12-22-native-sweep-<주제>.md. 기능표에서 고친 화면의 행 근거를 고칩니다.
QA 문서: docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md(화면별 원본 규칙 표, 판정 표, 사용자 실기 항목, 테스트 부채)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-22)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "dialogs-previews" 입니다.
````

## 3단계: impl:fix-desktop-20:shell-tabs-rail (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-20" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 (브랜치 lane/fix-desktop-20) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 이 lane 의 항목은 모두 원본에 있는 모양·동작을 맞추는 일입니다. 항목마다 원본(src/ 와 메인 작업 트리 node_modules 의 라이브러리 소스)을 먼저 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA 에 적어 refuted 로 돌려줍니다. 새 기능·새 화면·새 문구는 만들지 않습니다. Cargo.toml·Cargo.lock, crates/, src-tauri, src/ 는 고치지 않습니다.

# 이번 묶음 (fix-desktop-20 3/4: shell-tabs-rail)
대상 ID: s20-editor-tab-bar, s20-rail-group-header-add-menu
UI shell.rs 와 project-rail.rs 에 남은 훑기를 합니다. fix-desktop-19 가 같은 shell.rs 에 명령과 키 처리를 더했으므로(기준 커밋에 포함) 이 묶음의 제품 변경은 정렬 수정에 필요한 줄로 한정하고, 새 단언은 새 검사 파일(또는 tests/ 의 새 통합 검사)에 둡니다.

s20-editor-tab-bar: 편집기 탭 줄의 탭 하나(파일 아이콘, 이름, 변경 표시 점, 닫기 버튼, 고정 표시)를 원본 탭 구성요소(src 의 pane-tab-bar.tsx 와 탭 항목 구성요소, 경로는 rg 로 찾음)와 대조합니다. 보통 탭, 미리보기 탭(기울임), 변경된 탭, 고정된 탭, hover 한 탭, 활성 탭을 각각 그려 아이콘·글자·닫기 버튼의 세로 가운데, 좌우 padding, 간격, 닫기 버튼과 변경 점이 같은 자리를 쓰는 방식(hover 때 바뀜)을 잽니다. 탭 줄의 오른쪽 + 버튼도 잽니다. 2026-12-03 의 shell-74 결정(탭이 간격 없이 붙고 오른쪽 선, 닫기 버튼은 오른쪽 끝, 활성 표시선 2px, 체크시트 T-3)은 유지합니다.
s20-rail-group-header-add-menu: rail 의 그룹 머리(원본 sortable-project-group-header.tsx)와 프로젝트 추가 메뉴(원본 sidebar-add-project-menu.tsx), native UI project-rail.rs 를 그룹이 있는 상태로 그려 잽니다. 추가 메뉴의 항목은 2026-12-15 결정대로 아이콘이 없고 글자가 같은 왼쪽에서 시작해야 합니다(메뉴를 여닫는 동작은 fix-desktop-16 이 끝냈으므로 바꾸지 않음).

완료 조건: 실패 검사 → 통과 기록(결함이 있던 항목), 잰 대상 수, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 tab·rail·shell_layout 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 docs/bug/2026-12-22-native-sweep-<주제>.md. 기능표 shell-74 와 고친 화면의 행 근거를 고칩니다.
QA 문서: docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md(원본 규칙 표, 판정 표, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-22)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "shell-tabs-rail" 입니다.
````

## 4단계: impl:fix-desktop-20:overlays (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-20" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 (브랜치 lane/fix-desktop-20) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 이 lane 의 항목은 모두 원본에 있는 모양·동작을 맞추는 일입니다. 항목마다 원본(src/ 와 메인 작업 트리 node_modules 의 라이브러리 소스)을 먼저 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA 에 적어 refuted 로 돌려줍니다. 새 기능·새 화면·새 문구는 만들지 않습니다. Cargo.toml·Cargo.lock, crates/, src-tauri, src/ 는 고치지 않습니다.

# 이번 묶음 (fix-desktop-20 4/4: overlays)
대상 ID: o20-hover-corner-handle, o20-peek-split-limits, o20-peek-height-limit, o20-diff-sash-hover-color
편집기 겹침 위젯과 diff 의 크기 조절에서 원본과 다른 것을 맞춥니다. cursors-keys QA 7절과 slot-drag QA 4.3 표를 먼저 읽습니다.

o20-hover-corner-handle: 원본 hover 문서는 위 또는 아래 sash 와 오른쪽 sash 가 함께 켜져 모서리(NE 또는 SE)로 두 축을 함께 조절합니다(Monaco resizableContentWidget.js 80-83, sash.js 186-205. 메인 작업 트리 node_modules 에서 확인). native 는 오른쪽·위아래 가장자리만 있습니다(UI editor-documentation.rs). 완성 목록이 이미 가진 모서리 손잡이(editor-completion.rs, fix-desktop-16 이 커서를 맞춤)와 같은 구조로 hover 문서에 모서리 손잡이를 넣고, 커서는 원본 값(대각선, 끄는 동안의 값)을 씁니다.
o20-peek-split-limits: 참조 peek 의 미리보기·목록 사이 분할선은 원본에서 미리보기 최소 200px, 목록 최소 100px 이고 둘 다 움직일 수 없으면(폭 300px 이하) 손잡이가 꺼집니다(Monaco referencesWidget.js 의 SplitView 설정에서 확인). native 는 비율 0.2·0.8 로 묶습니다(UI editor-locations.rs). 원본 픽셀 최소로 바꾸고, fix-desktop-16 이 넣은 한쪽 방향 커서가 새 한계에서 나오게 합니다. 저장되는 분할 비율의 형식은 바꾸지 않습니다.
o20-peek-height-limit: 참조 peek 의 높이 조절은 원본에서 5줄 초과 35줄 미만으로만 바뀝니다(Monaco zoneWidget.js 372-391). native 는 최소 5줄만 있고 상한이 없습니다. 원본 상한을 넣습니다.
o20-diff-sash-hover-color: diff 가운데 sash 는 Monaco 에서 hover 와 끄는 동안 sash.hoverBorder 색을 냅니다(sash.css 와 테마 색 키). native 는 색이 없습니다(UI diff-view.rs, slot-drag 버그 문서 '해결' 마지막 항목). 원본의 색 키, 굵기(hover 크기), 나타나는 지연(sash hover delay)을 node_modules 의 Monaco 소스로 확인해 같은 규칙으로 넣습니다. 지연을 재현하기 어렵거나 테마 색 키가 native 테마 자료에 없으면 넣을 수 있는 부분까지만 넣고 차이를 QA 에 적습니다. 참조 peek·찾기 위젯·완성 목록·hover 문서의 sash 도 원본이 같은 hover 색을 내면 같은 규칙으로 맞춥니다.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 editor·peek·documentation·diff 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표 editor-97 과 고친 위젯의 행 근거를 고칩니다.
QA 문서: docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-overlays.md(원본 규칙 표, 판정 표, 원본과 다르게 둔 점, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-22)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "overlays" 입니다.
````

## 5단계: review:fix-desktop-20 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-20" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 의 기준 커밋 5cf6e5ff 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 diff 5cf6e5ff --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 6단계: fix:fix-desktop-20 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-20" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 (브랜치 lane/fix-desktop-20) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-20)의 범위
2026-12-16 의 fix-desktop-16·17 이 고치고 남긴 것을 마무리합니다. 사용자는 화면의 작은 어긋남을 직접 써 보며 짚었고('이런 자잘한 … 문제도 좀 잘 해결해두고', '일관성'), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 다음 QA 절이고 먼저 읽습니다: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(2절 훑은 표면과 방법, 3.3절 남은 표면, 10절 측정 변경), -centered-states.md(6절), -scrollbars.md(6절), 2026-12-16-native-lane-fix-desktop-16-slot-drag.md(4.3 표, 8절), -cursors-keys.md(7절), 2026-12-16-native-lane-fix-desktop-18-fallback-stack.md(7절 측정 한계). 메인이 정한 결정은 docs/acknowledge/2026-12-14-native-fix-session-instructions.md 10절입니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 훑기 검사의 방법(앞 lane 과 같게)
- 버튼·누름 대상의 정렬은 UI crate 의 button_audit(buttons·controls·targets·content, findings, empty_state_findings, content_block)로 잽니다. 2026-12-16 부터 이 도구는 도형의 보이는 부분(rect ∩ clip)만 재고 content_block 에 스크롤 막대 노드를 넣습니다. 스크롤 영역에 걸려 일부만 보이는 행은 재는 대상에서 빼고(그 화면 전용 단언으로), 잰 대상 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 막음).
- 원본에서 그 화면의 정렬 규칙(className 의 items-center·justify-*·gap·padding·크기)을 파일과 줄 번호로 QA 에 적고, native 가 다르면 고칩니다. 원본과 같으면 refuted 가 아니라 '확인(결함 없음)'으로 적습니다.
- 하네스가 없는 화면은 그 화면을 실제로 그리는 가장 작은 경로(UI 통합 검사 또는 실제 App 검사)를 새 검사 파일에 만듭니다. 화면을 그릴 데이터(예: stash 항목, 커밋 상세)는 기존 주입 포트와 임시 git 저장소로 만듭니다.

## 경계
- 같은 시간에 도는 다른 lane 은 없습니다. 기준 커밋에는 fix-desktop-19(새 단축키 11개와 명령: 명령 등록부·키맵·shell_keymap·command-dispatch, 앱 domains/editor.rs 의 저장·untitled·위치 이력, domains/shell.rs 의 창 닫기·전체 화면, problems.rs 의 토글, 단축키 전수 검사)와 fix-desktop-21(앱 검사의 대기 방식)이 들어 있습니다. 이 lane 은 명령·키맵·단축키를 건드리지 않습니다. 같은 파일(UI shell.rs, 앱 domains/editor.rs·domains/shell.rs)을 고쳐야 하면 해당 함수 안의 최소 변경만 하고 새 단언은 새 검사 파일에 둡니다.
- fix-desktop-21 이 앱 crate 검사의 대기 반복을 쉬는 도우미로 바꿨습니다(native/taide-native-app/tests/support/idle-step.rs 의 idle·idle_async, docs/quality-assurance/2026-12-17-native-lane-fix-desktop-21-apply-rest.md 2·3절). 이 lane 이 앱 crate 에 새로 쓰는 대기 반복은 std::thread::yield_now 나 sleep 이 아니라 crate::idle_step::idle(&context)(tokio 검사는 crate::idle_step::idle_async(..).await)로 쉽니다. 기존 공유 대기 도우미(step_until, wait, until 등)를 쓸 수 있으면 그것을 씁니다. 도우미 자체와 기존 대기 반복은 바꾸지 않습니다.
- fix-desktop-11(흔들리는 검사 4차)이 고친 검사 파일(application-typescript-tests.rs, application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs 등)의 도우미를 쓸 때는 서명을 바꾸지 않습니다. 비공개 도우미가 필요하면 공개 범위를 넓히는 최소 변경만 하고 QA 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 이 lane 의 항목은 모두 원본에 있는 모양·동작을 맞추는 일입니다. 항목마다 원본(src/ 와 메인 작업 트리 node_modules 의 라이브러리 소스)을 먼저 확인하고, 원본이 그렇게 동작하지 않으면 구현하지 말고 근거를 QA 에 적어 refuted 로 돌려줍니다. 새 기능·새 화면·새 문구는 만들지 않습니다. Cargo.toml·Cargo.lock, crates/, src-tauri, src/ 는 고치지 않습니다.

# 수정 (fix-desktop-20 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-22)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
