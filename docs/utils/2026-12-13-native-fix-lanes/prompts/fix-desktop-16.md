# lane fix-desktop-16 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-16.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-16.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ca8c5f62`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16`(브랜치 `lane/fix-desktop-16`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-16:menus (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-16" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 (브랜치 lane/fix-desktop-16) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-16)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 14, 15)이 고치고 남긴 것 가운데 메뉴 동작, slot 헤더 끌기, 커서와 단축키를 마무리합니다. 사용자는 이런 작은 어긋남을 직접 써 보며 하나씩 짚었고("이런 자잘한 … 문제도 좀 잘 해결해두고", "일관성"), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md(4.4절, 5절, 9절), -cursor.md(5절), 2026-12-15-native-lane-fix-desktop-14-dividers.md(3절, 12.3절), -slot-drag.md(6절, 10.3절), 2026-12-15-native-lane-fix-desktop-15-audit.md(8절)과 docs/acknowledge/2026-12-15-native-slot-header-drag.md(6절), 2026-12-15-native-menu-icons-removed.md 입니다. 먼저 읽습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 버튼 훑기 검사의 남은 화면(git 커밋·저장소 만들기, toast 닫기·동작 버튼, 명령 팔레트, 상태바, git 패널 머리 아이콘, 탐색기 도구 줄, 대화상자), 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea)를 고칩니다. 이 lane 은 버튼의 내용 정렬·안내 화면 배치·스크롤 막대를 건드리지 않고, toast.rs 는 고치지 않습니다(toast 액션 버튼의 커서는 fix-desktop-17 이 맡음). explorer.rs 와 git-*.rs 에서는 우클릭 메뉴를 여닫는 코드만 고칩니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일 application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면 AI 구역과 편집기 AI 경로(editor-ai-completion.rs, editor-ai-edit.rs)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 menus 는 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md, 버그 문서 3개, 판정: m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons 는 SVG 파일 삭제만 메인 몫으로 남음), 둘째 묶음 slot-drag 진행 중이었습니다(project-drag.rs, project-drag-tests.rs 등에 미커밋 변경). menus 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. slot-drag 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 더한 것: slot-drag 묶음에 sd16-divider-release-color(user-17, 분할선을 끌었다 놓은 뒤의 색)가 새로 들어갔습니다. 앞 작업자의 변경과 QA 초안에는 이 항목이 없으므로 처음부터 합니다. 같은 시간에 도는 lane 은 fix-desktop-17 과 fix-desktop-11 이고, ai-providers lane 은 이미 병합됐습니다(경계는 그대로 지킵니다: ai-providers 가 고친 파일을 건드리지 않음).
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. slot-drag 묶음의 sd16-self-slot-noop 과 menus 묶음의 m16-open-timing 은 메인 채택 결정이므로 그대로 구현합니다. 그 밖의 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-16 1/3: menus)
대상 ID: m16-press-outside, m16-reopen, m16-open-timing, m16-git-menu-icons, m16-unused-icons
우클릭 메뉴의 여닫는 동작을 원본과 맞추고, 메뉴 아이콘 제거의 남은 정리를 합니다. 앞 lane 의 context-menu QA 를 먼저 읽습니다.

m16-press-outside: 원본은 메뉴 밖을 '누를 때' 메뉴를 닫습니다(Monaco contextMenuHandler.js 75-92, 원본 탭·탐색기·rail 메뉴가 쓰는 Radix ContextMenu 의 바깥 pointerdown 닫기. 메인 작업 트리 node_modules 에서 확인). native 는 egui 의 클릭(놓기) 기준이라 누른 채로는 메뉴가 남아 있습니다. 공용 ui-menu.rs 에서 메뉴 밖 누름에 닫히게 합니다. fix-desktop-12 가 넣은 OpeningPress(여는 누름의 놓기는 무시)는 유지돼야 합니다.
m16-reopen: 메뉴가 열린 채 다른 자리를 우클릭하면 원본은 앞 메뉴를 닫고 새 자리에 그 자리의 메뉴를 엽니다. native 터미널 메뉴는 다시 열지 않습니다(context-menu QA 5절). 편집기, 터미널, 탐색기(행과 빈 영역), 탭과 탭 막대, rail, Git 패널, Git 그래프 메뉴 전부를 같은 방식의 검사로 확인하고(메뉴가 열린 상태에서 다른 대상 위 보조 누름 → 새 대상의 메뉴가 새 자리에 열림), 다른 것을 고칩니다.
m16-open-timing(메인 채택 결정): 브라우저의 contextmenu 이벤트는 macOS 에서 보조 버튼을 누를 때 발생하고 Windows 에서는 놓을 때 발생합니다. native 는 편집기·터미널만 누를 때 열고 탐색기·탭·rail·Git 패널·Git 그래프 메뉴는 놓을 때 열어서 한 박자 늦습니다. macOS 에서는 모든 메뉴가 누를 때 열리게 통일하고 OpeningPress 를 적용합니다(제자리에서 놓아도 닫히지 않음, 메뉴 위에서 놓으면 그 항목이 실행되지 않음: 원본 macOS 동작이 놓을 때 항목을 실행하는지는 Radix·Monaco 소스로 확인해 같게 함). 다른 OS 는 지금 동작을 그대로 두고 QA 의 '원본과 다르게 둔 점'에 적습니다. 메뉴를 여는 코드가 메뉴마다 따로 있으면 공용 helper 하나로 모읍니다(같은 판정을 여러 곳에 복사하지 않음).
m16-git-menu-icons: Git 패널 행 메뉴와 Git 그래프 행 메뉴에 '글자가 같은 x 에서 시작하고 글자 앞에 아이콘이 없음'을 단언하는 검사가 없습니다(context-menu QA 9절). 다른 메뉴에 넣은 것과 같은 단언을 새 검사 파일에 더합니다.
m16-unused-icons: 메뉴 항목 아이콘을 지우면서 제품 코드에서 쓰이지 않게 된 Lucide variant 27종과 SVG 17개가 남았습니다(context-menu QA 4.4절). 지금 코드에서 쓰이지 않는지 variant 마다 grep 으로 다시 확인한 뒤, 쓰이지 않는 variant 와 그 include, lucide_icons::tests 의 해당 항목을 지웁니다. 파일 삭제는 이 lane 이 할 수 없으므로 지울 SVG 의 저장소 상대 경로 목록을 결과의 unresolved 에 '메인이 지울 파일:' 로 시작하는 한 항목으로 돌려줍니다. 그 파일을 참조하는 코드가 남지 않아야 합니다.

완료 조건: 실패 검사 → 통과 기록(메뉴 7종 × 밖 누름 닫기·다시 열기·여는 시점), 고치기 전후 통과 수. UI cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets(기본과 --features inspection), 앱 lib 의 context_menu·explorer·tab·rail·terminal·git 관련 필터(-- --test-threads=2)와 tests/terminal-host 의 terminal_menu 필터, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 원인 단위로 docs/bug/2026-12-16-native-menu-<주제>.md.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md(메뉴별 판정 표, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "menus" 입니다.
````

## 2단계: impl:fix-desktop-16:slot-drag (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-16" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 (브랜치 lane/fix-desktop-16) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-16)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 14, 15)이 고치고 남긴 것 가운데 메뉴 동작, slot 헤더 끌기, 커서와 단축키를 마무리합니다. 사용자는 이런 작은 어긋남을 직접 써 보며 하나씩 짚었고("이런 자잘한 … 문제도 좀 잘 해결해두고", "일관성"), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md(4.4절, 5절, 9절), -cursor.md(5절), 2026-12-15-native-lane-fix-desktop-14-dividers.md(3절, 12.3절), -slot-drag.md(6절, 10.3절), 2026-12-15-native-lane-fix-desktop-15-audit.md(8절)과 docs/acknowledge/2026-12-15-native-slot-header-drag.md(6절), 2026-12-15-native-menu-icons-removed.md 입니다. 먼저 읽습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 버튼 훑기 검사의 남은 화면(git 커밋·저장소 만들기, toast 닫기·동작 버튼, 명령 팔레트, 상태바, git 패널 머리 아이콘, 탐색기 도구 줄, 대화상자), 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea)를 고칩니다. 이 lane 은 버튼의 내용 정렬·안내 화면 배치·스크롤 막대를 건드리지 않고, toast.rs 는 고치지 않습니다(toast 액션 버튼의 커서는 fix-desktop-17 이 맡음). explorer.rs 와 git-*.rs 에서는 우클릭 메뉴를 여닫는 코드만 고칩니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일 application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면 AI 구역과 편집기 AI 경로(editor-ai-completion.rs, editor-ai-edit.rs)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 menus 는 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md, 버그 문서 3개, 판정: m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons 는 SVG 파일 삭제만 메인 몫으로 남음), 둘째 묶음 slot-drag 진행 중이었습니다(project-drag.rs, project-drag-tests.rs 등에 미커밋 변경). menus 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. slot-drag 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 더한 것: slot-drag 묶음에 sd16-divider-release-color(user-17, 분할선을 끌었다 놓은 뒤의 색)가 새로 들어갔습니다. 앞 작업자의 변경과 QA 초안에는 이 항목이 없으므로 처음부터 합니다. 같은 시간에 도는 lane 은 fix-desktop-17 과 fix-desktop-11 이고, ai-providers lane 은 이미 병합됐습니다(경계는 그대로 지킵니다: ai-providers 가 고친 파일을 건드리지 않음).
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. slot-drag 묶음의 sd16-self-slot-noop 과 menus 묶음의 m16-open-timing 은 메인 채택 결정이므로 그대로 구현합니다. 그 밖의 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-16 2/3: slot-drag)
대상 ID: sd16-self-slot-noop, sd16-divider-press-focus, sd16-divider-release-color, sd16-move-test-debt
slot 헤더 끌기와 분할선의 남은 것을 고칩니다. docs/acknowledge/2026-12-15-native-slot-header-drag.md 6절과 slot-drag QA 10.3절, dividers QA 12.3절을 먼저 읽습니다.

sd16-self-slot-noop(메인 채택 결정): 헤더를 자기 slot 의 가장자리에 놓으면 지금은 rail 과 같은 요청이 나가 '이미 다른 슬롯에 열려 있는 프로젝트입니다' 오류 toast 가 뜹니다. 헤더에서 시작한 끌기를 자기 slot 의 어느 영역(가장자리 넷, 가운데)에 놓아도 요청을 보내지 않고 toast 도 띄우지 않게 합니다. 끄는 동안 자기 slot 위에서는 놓기 미리보기(강조 영역)도 보이지 않아야 일관됩니다. rail 아이콘 끌기의 동작(원본과 같음)은 바꾸지 않습니다. 이 동작을 고정했던 기존 검사(자기 slot 가장자리에는 rail 끌기와 같은 요청을 보낸다)는 새 결정에 맞게 고칩니다.
sd16-divider-press-focus: 원본은 분할선을 누를 때 그 분할선에 초점을 줍니다(react-resizable-panels 의 separator pointerdown, dividers QA 12.3절이 줄 번호를 적음). native 는 끌어도 초점을 주지 않고, 초점을 가진 분할선을 끌지 않고 클릭하면 초점이 풀립니다. slot·pane 분할선과 Markdown 편집기·미리보기 분할선이 누를 때 초점을 받고, 초점을 받은 뒤 화살표 키로 크기 조절이 이어지는지(원본의 키보드 크기 조절) 검사합니다. 사이드바·Problems·Git 그래프 분리선도 원본이 같은 구성요소면 같게 합니다.
sd16-move-test-debt: 헤더 끌기 이동(MoveProjectToSlot = 닫은 뒤 놓기)에서 놓기가 실패하는 경로는 자동 검사가 없습니다(slot-drag QA 8절). 기존 주입 포트로 두 번째 호출의 실패를 만들 수 있으면 그때의 화면 상태(프로젝트가 열린 채 어느 slot 에도 없음, rail 에서 다시 끌어 놓을 수 있음)와 오류 toast 를 검사로 고정합니다. 새 실패 주입 포트를 제품 코드에 넣어야만 가능하면 하지 말고 unresolved 에 적습니다.
sd16-divider-release-color(user-17, 2026-12-16 저녁 사용자 보고. 정지 뒤에 더한 항목이라 앞 작업자의 변경과 QA 에는 없습니다): 사용자 문장은 "divider 드래그했다가 놓으면 색이 원래대로 안돌아왔다가 다시 드래그해야 원래대로 돌아가" 입니다. fix-desktop-14 의 분할선 hover 색·누름 우선이 들어간 빌드에서 분할선을 끌었다 놓으면 선이 ring 색(app.focusBorder)으로 남고, 다시 끌었다 놓아야 기본 색(app.border)으로 돌아옵니다. 어느 분할선인지는 문장에 없습니다(프로젝트 slot 사이일 가능성이 큽니다. 추정). 원본은 pane-separator.tsx 18행 hover:bg-ring 이라, 놓은 뒤 포인터가 분리선 위에 없으면 기본 색이고 놓은 자리가 분리선 위면 hover 색입니다. 먼저 실제 화면 경로의 검사로 결정적으로 재현합니다. 누름 → 끌기 → 놓기를 (가) 놓는 자리가 분할선 누름 영역 안, (나) 크기 한계에 닿아 포인터가 분할선에서 벗어난 자리, (다) 놓은 뒤 입력이 더 없는 경우(다음 프레임이 그려지는지와 repaint 요청), (라) 놓은 뒤 포인터를 분할선 밖으로 옮긴 경우로 나누고, 놓은 뒤 이어지는 프레임들의 선 색을 단언합니다. 원인 후보는 셋입니다(모두 추정이므로 재현으로 가릅니다): split.rs 의 divider_pointer·DividerPointer::raise 가 초점 손잡이와 포인터 대상을 나눈 뒤 끌기가 끝난 프레임의 dragged·hover 상태가 다음 프레임에 남음, 놓은 뒤 repaint 가 요청되지 않아 마지막 프레임이 화면에 남음, 누름이 준 초점 상태가 선 색에 반영됨. 원인을 확정해 고치고 docs/bug/2026-12-16-native-divider-release-color.md 에 적습니다. 같은 종류 전수: slot·pane 분할선, Markdown 편집기·미리보기 분할선, 사이드바(보조 창 탐색기 포함)·Problems·Git 그래프 분리선, diff sash 를 같은 검사 도우미로 '끌었다 놓은 뒤의 색'을 단언하고 다른 것을 고칩니다. sd16-divider-press-focus 로 누를 때 초점을 주게 되면 포인터로 받은 초점이 선 색을 바꾸지 않는지도 같은 검사에 넣습니다(원본 Separator 의 className 에는 focus 색 규칙이 없습니다. src/ 의 전역 css 에 separator focus 규칙이 있는지 확인해 원본과 같게 합니다).

완료 조건: 실패 검사 → 통과 기록(sd16-divider-release-color 는 분할선 7종 × 놓는 경우 넷), 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 shell_layout·project_rail·shell_dividers·auxiliary·markdown 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표 shell-101 행의 근거를 고칩니다(상단 합계 표는 건드리지 않음).
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-slot-drag.md(사용자 실기 항목 포함)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "slot-drag" 입니다.
````

## 3단계: impl:fix-desktop-16:cursors-keys (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-16" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 (브랜치 lane/fix-desktop-16) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-16)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 14, 15)이 고치고 남긴 것 가운데 메뉴 동작, slot 헤더 끌기, 커서와 단축키를 마무리합니다. 사용자는 이런 작은 어긋남을 직접 써 보며 하나씩 짚었고("이런 자잘한 … 문제도 좀 잘 해결해두고", "일관성"), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md(4.4절, 5절, 9절), -cursor.md(5절), 2026-12-15-native-lane-fix-desktop-14-dividers.md(3절, 12.3절), -slot-drag.md(6절, 10.3절), 2026-12-15-native-lane-fix-desktop-15-audit.md(8절)과 docs/acknowledge/2026-12-15-native-slot-header-drag.md(6절), 2026-12-15-native-menu-icons-removed.md 입니다. 먼저 읽습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 버튼 훑기 검사의 남은 화면(git 커밋·저장소 만들기, toast 닫기·동작 버튼, 명령 팔레트, 상태바, git 패널 머리 아이콘, 탐색기 도구 줄, 대화상자), 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea)를 고칩니다. 이 lane 은 버튼의 내용 정렬·안내 화면 배치·스크롤 막대를 건드리지 않고, toast.rs 는 고치지 않습니다(toast 액션 버튼의 커서는 fix-desktop-17 이 맡음). explorer.rs 와 git-*.rs 에서는 우클릭 메뉴를 여닫는 코드만 고칩니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일 application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면 AI 구역과 편집기 AI 경로(editor-ai-completion.rs, editor-ai-edit.rs)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 menus 는 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md, 버그 문서 3개, 판정: m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons 는 SVG 파일 삭제만 메인 몫으로 남음), 둘째 묶음 slot-drag 진행 중이었습니다(project-drag.rs, project-drag-tests.rs 등에 미커밋 변경). menus 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. slot-drag 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 더한 것: slot-drag 묶음에 sd16-divider-release-color(user-17, 분할선을 끌었다 놓은 뒤의 색)가 새로 들어갔습니다. 앞 작업자의 변경과 QA 초안에는 이 항목이 없으므로 처음부터 합니다. 같은 시간에 도는 lane 은 fix-desktop-17 과 fix-desktop-11 이고, ai-providers lane 은 이미 병합됐습니다(경계는 그대로 지킵니다: ai-providers 가 고친 파일을 건드리지 않음).
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. slot-drag 묶음의 sd16-self-slot-noop 과 menus 묶음의 m16-open-timing 은 메인 채택 결정이므로 그대로 구현합니다. 그 밖의 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-16 3/3: cursors-keys)
대상 ID: c16-overlay-resize-cursor, c16-sash-limit-cursor, k16-completion-shortcut-modifiers, k16-aux-window-shortcuts
편집기 겹침 위젯 손잡이의 커서와 단축키 점검의 남은 것을 고칩니다. dividers QA 3절 표, cursor QA 5절, audit QA 8절을 먼저 읽습니다.

c16-overlay-resize-cursor: 완성 목록의 가장자리 크기 조절(editor-completion.rs 의 가장자리 hover 부분)과 hover 문서의 가장자리 크기 조절(editor-documentation.rs)이 mac 에서 ew-resize·ns-resize 를 냅니다. 원본 Monaco 의 sash 는 mac 에서 col-resize·row-resize 입니다(sash.css 의 .mac 규칙). fix-desktop-12 가 참조 peek 과 찾기 위젯 sash 에 쓴 OS 분기와 같은 방식으로 맞춥니다. 모서리(대각선) 손잡이가 있으면 원본 값을 확인해 같게 합니다.
c16-sash-limit-cursor: 참조 peek 분할선·높이 조절이 최소·최대에 닿았을 때 원본은 한쪽 방향 커서(sash.css 25-43 의 e-resize·w-resize·s-resize·n-resize)를 냅니다. 분할 비율이 끝에 닿았는지는 이미 계산하는 clamp 결과로 판정할 수 있는지 먼저 보고, 작은 변경으로 되면 고칩니다. 상태를 새로 크게 만들어야 하면 고치지 말고 이유를 QA 에 적습니다. 완성 목록·hover 문서·찾기 위젯 sash 도 원본이 같은 규칙이면 함께 판정합니다.
k16-completion-shortcut-modifiers: 자동완성 위젯의 고정 단축키 판정(editor_completion 의 shortcut)이 ctrl 여부를 보지 않아 ⌃⌘I 로도 제안이 열립니다(audit QA 8절). 원본 Monaco 의 triggerSuggest 기본 키(주 키와 mac 보조 키)를 node_modules 의 Monaco 소스로 확인해 수식 키가 정확히 일치할 때만 열리게 합니다. 같은 방식으로 수식 키를 느슨하게 보는 편집기 위젯 고정 단축키가 더 있는지 editor-widget-keymap-defaults.json 의 행마다 확인하고 같은 검사 자료로 단언합니다.
k16-aux-window-shortcuts: 앱 단축키 전수 검사(application-shortcut-audit-tests.rs)가 보조 창에 포커스가 있을 때를 순회하지 않습니다(audit QA 8절 테스트 부채). 보조 창 포커스 조건을 한 열로 더해 원본의 보조 창 동작(src/ 의 보조 창 키맵 처리)과 같은지 단언합니다. 다른 것이 나오면 고칩니다.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 editor·keymap·commands·shortcut_audit·auxiliary 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표 editor-97 행의 근거를 고칩니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md(사용자 실기 항목 포함)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "cursors-keys" 입니다.
````

## 4단계: review:fix-desktop-16 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-16" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 의 기준 커밋 ca8c5f62 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 diff ca8c5f62 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-16)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 14, 15)이 고치고 남긴 것 가운데 메뉴 동작, slot 헤더 끌기, 커서와 단축키를 마무리합니다. 사용자는 이런 작은 어긋남을 직접 써 보며 하나씩 짚었고("이런 자잘한 … 문제도 좀 잘 해결해두고", "일관성"), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md(4.4절, 5절, 9절), -cursor.md(5절), 2026-12-15-native-lane-fix-desktop-14-dividers.md(3절, 12.3절), -slot-drag.md(6절, 10.3절), 2026-12-15-native-lane-fix-desktop-15-audit.md(8절)과 docs/acknowledge/2026-12-15-native-slot-header-drag.md(6절), 2026-12-15-native-menu-icons-removed.md 입니다. 먼저 읽습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 버튼 훑기 검사의 남은 화면(git 커밋·저장소 만들기, toast 닫기·동작 버튼, 명령 팔레트, 상태바, git 패널 머리 아이콘, 탐색기 도구 줄, 대화상자), 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea)를 고칩니다. 이 lane 은 버튼의 내용 정렬·안내 화면 배치·스크롤 막대를 건드리지 않고, toast.rs 는 고치지 않습니다(toast 액션 버튼의 커서는 fix-desktop-17 이 맡음). explorer.rs 와 git-*.rs 에서는 우클릭 메뉴를 여닫는 코드만 고칩니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일 application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면 AI 구역과 편집기 AI 경로(editor-ai-completion.rs, editor-ai-edit.rs)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 menus 는 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md, 버그 문서 3개, 판정: m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons 는 SVG 파일 삭제만 메인 몫으로 남음), 둘째 묶음 slot-drag 진행 중이었습니다(project-drag.rs, project-drag-tests.rs 등에 미커밋 변경). menus 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. slot-drag 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 더한 것: slot-drag 묶음에 sd16-divider-release-color(user-17, 분할선을 끌었다 놓은 뒤의 색)가 새로 들어갔습니다. 앞 작업자의 변경과 QA 초안에는 이 항목이 없으므로 처음부터 합니다. 같은 시간에 도는 lane 은 fix-desktop-17 과 fix-desktop-11 이고, ai-providers lane 은 이미 병합됐습니다(경계는 그대로 지킵니다: ai-providers 가 고친 파일을 건드리지 않음).
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨).
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 5단계: fix:fix-desktop-16 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-16" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 (브랜치 lane/fix-desktop-16) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-17)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-16)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 14, 15)이 고치고 남긴 것 가운데 메뉴 동작, slot 헤더 끌기, 커서와 단축키를 마무리합니다. 사용자는 이런 작은 어긋남을 직접 써 보며 하나씩 짚었고("이런 자잘한 … 문제도 좀 잘 해결해두고", "일관성"), 한 곳만이 아니라 같은 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-context-menu.md(4.4절, 5절, 9절), -cursor.md(5절), 2026-12-15-native-lane-fix-desktop-14-dividers.md(3절, 12.3절), -slot-drag.md(6절, 10.3절), 2026-12-15-native-lane-fix-desktop-15-audit.md(8절)과 docs/acknowledge/2026-12-15-native-slot-header-drag.md(6절), 2026-12-15-native-menu-icons-removed.md 입니다. 먼저 읽습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-17 lane 이 버튼 훑기 검사의 남은 화면(git 커밋·저장소 만들기, toast 닫기·동작 버튼, 명령 팔레트, 상태바, git 패널 머리 아이콘, 탐색기 도구 줄, 대화상자), 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea)를 고칩니다. 이 lane 은 버튼의 내용 정렬·안내 화면 배치·스크롤 막대를 건드리지 않고, toast.rs 는 고치지 않습니다(toast 액션 버튼의 커서는 fix-desktop-17 이 맡음). explorer.rs 와 git-*.rs 에서는 우클릭 메뉴를 여닫는 코드만 고칩니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일 application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면 AI 구역과 편집기 AI 경로(editor-ai-completion.rs, editor-ai-edit.rs)를 고칩니다. 이 lane 은 그 파일들을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 menus 는 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-menus.md, 버그 문서 3개, 판정: m16-press-outside·m16-reopen·m16-open-timing·m16-git-menu-icons fixed, m16-unused-icons 는 SVG 파일 삭제만 메인 몫으로 남음), 둘째 묶음 slot-drag 진행 중이었습니다(project-drag.rs, project-drag-tests.rs 등에 미커밋 변경). menus 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. slot-drag 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 더한 것: slot-drag 묶음에 sd16-divider-release-color(user-17, 분할선을 끌었다 놓은 뒤의 색)가 새로 들어갔습니다. 앞 작업자의 변경과 QA 초안에는 이 항목이 없으므로 처음부터 합니다. 같은 시간에 도는 lane 은 fix-desktop-17 과 fix-desktop-11 이고, ai-providers lane 은 이미 병합됐습니다(경계는 그대로 지킵니다: ai-providers 가 고친 파일을 건드리지 않음).
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨).


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. slot-drag 묶음의 sd16-self-slot-noop 과 menus 묶음의 m16-open-timing 은 메인 채택 결정이므로 그대로 구현합니다. 그 밖의 새 기능·새 화면·새 문구는 만들지 않습니다.

# 수정 (fix-desktop-16 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/12-remaining-explorer-search.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
