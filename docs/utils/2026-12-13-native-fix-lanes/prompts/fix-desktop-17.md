# lane fix-desktop-17 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-17.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-17.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ca8c5f62`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17`(브랜치 `lane/fix-desktop-17`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-17:button-sweep (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-17" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 (브랜치 lane/fix-desktop-17) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-17)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 13)이 시작한 세 가지 전수 점검의 남은 화면을 마무리합니다: 버튼 안 내용의 정렬, 영역 가운데에 놓여야 하는 안내 화면, 원본 기본 스크롤 막대. 사용자는 정렬 어긋남을 여러 번 짚었고("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?") 한 곳씩이 아니라 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(4절 표면 표, 7절, 11절), -empty-states.md(2절 표, 6절, 10절), 2026-12-15-native-lane-fix-desktop-12-scrollbar.md(7절), -cursor.md(5절)입니다. 먼저 읽습니다. 앞 lane 이 만든 공용 도구(UI crate 의 button_audit 검사 모듈, centered_stack, 기본 스크롤 막대 show_default)를 그대로 쓰고 같은 일을 하는 새 helper 를 만들지 않습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-16 lane 이 우클릭 메뉴를 여닫는 코드(ui-menu.rs, explorer.rs·git-*.rs·shell.rs 의 메뉴 부분), slot 헤더 끌기와 분할선(shell.rs, project-drag.rs, split.rs), 편집기 겹침 위젯 손잡이 커서(editor-completion.rs, editor-documentation.rs, editor-locations.rs), lucide-icons.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. toast.rs 는 이 lane 이 맡습니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일(application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일)은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면의 AI 구역(settings-sections-view.rs 의 토큰 행과 provider·model 선택)을 고칩니다. 이 lane 은 설정 화면에서 AI 구역을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 button-sweep 은 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 버그 문서 5개, 판정: b17-toast-action-cursor·b17-missing-draft-band fixed, b17-search-header refuted(원본과 같음), b17-sweep-rest partial), 둘째 묶음 centered-states 진행 중이었습니다(file-loading.rs, problems.rs, domains/editor.rs 등에 미커밋 변경). button-sweep 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. centered-states 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨). 겹친 곳은 native/taide-native-ui/src/button-audit.rs 하나였고 메인이 합쳤습니다. 합친 내용: fix-desktop-18 의 변경(collect 가 도형의 보이는 부분 rect ∩ clip 만 내용으로 씀, content_block 이 Role::ScrollBar 노드를 포함, nodes 도우미)과 이 lane 의 controls·targets·content 를 함께 두고, controls 가 nodes(output, roles) 로 노드를 모읍니다. 맨 먼저 UI cargo check 와 lib 의 button_audit·error_boundary 검사를 돌려 이 합친 상태를 확인합니다. 측정이 바뀌었으므로(이제 스크롤 영역이 자른 글은 보이는 부분만 잼) 이 lane 이 button-sweep 묶음에서 쓴 훑기 검사와 centered-states 묶음의 가운데 단언을 모두 다시 실행하고, 잘리지 않은 전체 rect 에 기대던 단언이 있으면 그 화면 전용 단언으로 옮깁니다(단언을 지우거나 약하게 하지 않음). 근거는 docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md 7절과 10.4절입니다. error-boundary.rs 의 fallback 함수는 fix-desktop-18 이 stack 상자(stack_box_size, stack_height, allocate_ui_with_layout)를 고쳤으므로 centered-states 묶음에서 그 함수를 고칠 때 그 부분을 유지합니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. scrollbars 묶음의 s17-default-scrollbar-rest 는 메인 채택 결정이므로 그대로 구현합니다. 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-17 1/3: button-sweep)
대상 ID: b17-sweep-rest, b17-search-header, b17-missing-draft-band, b17-toast-action-cursor
버튼 훑기 검사(button_audit)가 아직 닿지 않은 화면을 훑고, 나온 어긋남을 고칩니다. buttons QA 4절(훑은 표면), 7절과 11절(남긴 후보)을 먼저 읽어 이미 훑은 화면과 남은 화면을 표로 정리합니다.

b17-sweep-rest: 남은 표면은 git 커밋·저장소 만들기 버튼(UI git-scm.rs), 누락 원본 초안 저장(앱 domains/editor.rs), 설정 code view 언어 트리거(UI settings-code-view.rs), toast 닫기·동작 버튼, 명령 팔레트, 상태바 항목, git 패널 머리 아이콘, 탐색기 도구 줄, VSIX 대화상자 본문, 터미널 실패·재시작 화면, 미리보기 도구 줄, 경로로 열기·충돌·삭제·닫기 확인·그룹 대화상자, 테마 편집기입니다(이 가운데 앞 lane 의 리뷰 수정이 이미 훑은 것은 QA 11절로 확인해 빼고, 원본에 버튼이 있는데 목록에 없는 화면을 원본 rg 로 찾아 더함). 화면마다 실제로 그려지는 진입 경로(UI 하네스, 하네스가 없으면 실제 App 검사)에서 button_audit 로 재고, 잰 버튼 수의 하한을 단언합니다(0개를 재고 통과하는 검사를 만들지 않음). 버튼이 아닌 누름 대상(탐색기 행, 탭, 상태바 항목처럼 원본이 button 요소가 아닌 것)은 원본의 정렬 규칙(items-center 등)을 화면별로 확인해 같은 방식으로 단언합니다.
b17-search-header: 검색 패널 머리 버튼이 원본 items-start 보다 2px 아래에 있다는 후보(buttons QA 7절)를 원본과 대조해 판정하고 다르면 고칩니다.
b17-missing-draft-band: 누락 원본 초안 화면이 원본(src/widgets/editor-pane/editor-pane.tsx 383-393: bg-status-error/15 띠, TriangleAlert 아이콘, 글이 flex-1 이라 버튼이 오른쪽 끝)과 다릅니다(buttons QA 11절). 원본 구성으로 맞춥니다.
b17-toast-action-cursor: toast 액션 버튼 위에서 원본은 cursor:pointer 입니다(cursor QA 5절). native 는 화살표입니다. 닫기 버튼과 함께 원본 값을 확인해 맞춥니다.

완료 조건: 표면별 판정 표(훑음, 고침, 원본과 다르게 둠과 근거), 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets(기본과 --features inspection), 앱 lib 의 관련 필터(-- --test-threads=2)와 string_audit, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 원인 단위로 docs/bug/2026-12-16-native-button-<주제>.md. 기능표 commands-ui-68 행의 근거를 고칩니다(상단 합계 표는 건드리지 않음).
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md(사용자 실기 항목 포함)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "button-sweep" 입니다.
````

## 2단계: impl:fix-desktop-17:centered-states (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-17" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 (브랜치 lane/fix-desktop-17) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-17)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 13)이 시작한 세 가지 전수 점검의 남은 화면을 마무리합니다: 버튼 안 내용의 정렬, 영역 가운데에 놓여야 하는 안내 화면, 원본 기본 스크롤 막대. 사용자는 정렬 어긋남을 여러 번 짚었고("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?") 한 곳씩이 아니라 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(4절 표면 표, 7절, 11절), -empty-states.md(2절 표, 6절, 10절), 2026-12-15-native-lane-fix-desktop-12-scrollbar.md(7절), -cursor.md(5절)입니다. 먼저 읽습니다. 앞 lane 이 만든 공용 도구(UI crate 의 button_audit 검사 모듈, centered_stack, 기본 스크롤 막대 show_default)를 그대로 쓰고 같은 일을 하는 새 helper 를 만들지 않습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-16 lane 이 우클릭 메뉴를 여닫는 코드(ui-menu.rs, explorer.rs·git-*.rs·shell.rs 의 메뉴 부분), slot 헤더 끌기와 분할선(shell.rs, project-drag.rs, split.rs), 편집기 겹침 위젯 손잡이 커서(editor-completion.rs, editor-documentation.rs, editor-locations.rs), lucide-icons.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. toast.rs 는 이 lane 이 맡습니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일(application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일)은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면의 AI 구역(settings-sections-view.rs 의 토큰 행과 provider·model 선택)을 고칩니다. 이 lane 은 설정 화면에서 AI 구역을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 button-sweep 은 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 버그 문서 5개, 판정: b17-toast-action-cursor·b17-missing-draft-band fixed, b17-search-header refuted(원본과 같음), b17-sweep-rest partial), 둘째 묶음 centered-states 진행 중이었습니다(file-loading.rs, problems.rs, domains/editor.rs 등에 미커밋 변경). button-sweep 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. centered-states 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨). 겹친 곳은 native/taide-native-ui/src/button-audit.rs 하나였고 메인이 합쳤습니다. 합친 내용: fix-desktop-18 의 변경(collect 가 도형의 보이는 부분 rect ∩ clip 만 내용으로 씀, content_block 이 Role::ScrollBar 노드를 포함, nodes 도우미)과 이 lane 의 controls·targets·content 를 함께 두고, controls 가 nodes(output, roles) 로 노드를 모읍니다. 맨 먼저 UI cargo check 와 lib 의 button_audit·error_boundary 검사를 돌려 이 합친 상태를 확인합니다. 측정이 바뀌었으므로(이제 스크롤 영역이 자른 글은 보이는 부분만 잼) 이 lane 이 button-sweep 묶음에서 쓴 훑기 검사와 centered-states 묶음의 가운데 단언을 모두 다시 실행하고, 잘리지 않은 전체 rect 에 기대던 단언이 있으면 그 화면 전용 단언으로 옮깁니다(단언을 지우거나 약하게 하지 않음). 근거는 docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md 7절과 10.4절입니다. error-boundary.rs 의 fallback 함수는 fix-desktop-18 이 stack 상자(stack_box_size, stack_height, allocate_ui_with_layout)를 고쳤으므로 centered-states 묶음에서 그 함수를 고칠 때 그 부분을 유지합니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. scrollbars 묶음의 s17-default-scrollbar-rest 는 메인 채택 결정이므로 그대로 구현합니다. 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-17 2/3: centered-states)
대상 ID: e17-loading-spinner, e17-rail-fallback-overflow, e17-font-and-line, e17-measure-pattern-only
영역 가운데에 놓여야 하는 안내 화면의 남은 것을 고칩니다. empty-states QA 2절 표와 6절·10절을 먼저 읽습니다.

e17-loading-spinner: 파일 적재 중에 native 는 영역 왼쪽 위에 spinner 를 그리고 원본(editor-pane.tsx 363 부근)은 빈 배경만 그립니다. spinner 의 repaint 요청이 적재 완료 갱신에 필요한지 코드로 확인한 뒤(필요하면 그리지 않고 repaint 만 요청하는 방식으로) 원본과 같게 합니다.
e17-rail-fallback-overflow: 좁은 rail(56px)의 오류 경계 fallback 에서 글이 가로로 넘칩니다(원본은 p-4 안에서 줄바꿈). 원본처럼 줄바꿈되게 하고 workbench 의 assert_fallback 이 이 경우도 가운데와 넘침 없음을 단언하게 합니다.
e17-font-and-line: 앱 파일 열기 실패 글꼴 13(원본 14), git 저장소 아님 글의 줄 높이(원본 20)를 원본 값으로 맞춥니다.
e17-measure-pattern-only: 앞 lane 이 코드 pattern 이나 계산으로만 판정한 화면(파일 없음, 프로젝트 선택, 편집기 아닌 탭, 앱 파일 열기 실패, 이미지 해독 실패, diff 실패, git 저장소 아님, 검색 안내, 끌어 놓기 덮개)을 실제로 그려 가운데 위치·글꼴·줄 높이·간격을 재는 검사를 더합니다. 다른 것이 나오면 고칩니다.

완료 조건: 화면별 판정 표, 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI·앱 check, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 lib 의 관련 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 제품 결함은 docs/bug/2026-12-16-native-centered-<주제>.md.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-centered-states.md(사용자 실기 항목 포함)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "centered-states" 입니다.
````

## 3단계: impl:fix-desktop-17:scrollbars (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-17" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 (브랜치 lane/fix-desktop-17) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-17)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 13)이 시작한 세 가지 전수 점검의 남은 화면을 마무리합니다: 버튼 안 내용의 정렬, 영역 가운데에 놓여야 하는 안내 화면, 원본 기본 스크롤 막대. 사용자는 정렬 어긋남을 여러 번 짚었고("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?") 한 곳씩이 아니라 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(4절 표면 표, 7절, 11절), -empty-states.md(2절 표, 6절, 10절), 2026-12-15-native-lane-fix-desktop-12-scrollbar.md(7절), -cursor.md(5절)입니다. 먼저 읽습니다. 앞 lane 이 만든 공용 도구(UI crate 의 button_audit 검사 모듈, centered_stack, 기본 스크롤 막대 show_default)를 그대로 쓰고 같은 일을 하는 새 helper 를 만들지 않습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-16 lane 이 우클릭 메뉴를 여닫는 코드(ui-menu.rs, explorer.rs·git-*.rs·shell.rs 의 메뉴 부분), slot 헤더 끌기와 분할선(shell.rs, project-drag.rs, split.rs), 편집기 겹침 위젯 손잡이 커서(editor-completion.rs, editor-documentation.rs, editor-locations.rs), lucide-icons.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. toast.rs 는 이 lane 이 맡습니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일(application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일)은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면의 AI 구역(settings-sections-view.rs 의 토큰 행과 provider·model 선택)을 고칩니다. 이 lane 은 설정 화면에서 AI 구역을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 button-sweep 은 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 버그 문서 5개, 판정: b17-toast-action-cursor·b17-missing-draft-band fixed, b17-search-header refuted(원본과 같음), b17-sweep-rest partial), 둘째 묶음 centered-states 진행 중이었습니다(file-loading.rs, problems.rs, domains/editor.rs 등에 미커밋 변경). button-sweep 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. centered-states 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨). 겹친 곳은 native/taide-native-ui/src/button-audit.rs 하나였고 메인이 합쳤습니다. 합친 내용: fix-desktop-18 의 변경(collect 가 도형의 보이는 부분 rect ∩ clip 만 내용으로 씀, content_block 이 Role::ScrollBar 노드를 포함, nodes 도우미)과 이 lane 의 controls·targets·content 를 함께 두고, controls 가 nodes(output, roles) 로 노드를 모읍니다. 맨 먼저 UI cargo check 와 lib 의 button_audit·error_boundary 검사를 돌려 이 합친 상태를 확인합니다. 측정이 바뀌었으므로(이제 스크롤 영역이 자른 글은 보이는 부분만 잼) 이 lane 이 button-sweep 묶음에서 쓴 훑기 검사와 centered-states 묶음의 가운데 단언을 모두 다시 실행하고, 잘리지 않은 전체 rect 에 기대던 단언이 있으면 그 화면 전용 단언으로 옮깁니다(단언을 지우거나 약하게 하지 않음). 근거는 docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md 7절과 10.4절입니다. error-boundary.rs 의 fallback 함수는 fix-desktop-18 이 stack 상자(stack_box_size, stack_height, allocate_ui_with_layout)를 고쳤으므로 centered-states 묶음에서 그 함수를 고칠 때 그 부분을 유지합니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. scrollbars 묶음의 s17-default-scrollbar-rest 는 메인 채택 결정이므로 그대로 구현합니다. 새 기능·새 화면·새 문구는 만들지 않습니다.

# 이번 묶음 (fix-desktop-17 3/3: scrollbars)
대상 ID: s17-default-scrollbar-rest, s17-detail-row-line-height
원본 기본 스크롤 막대의 남은 적용처와 설정 화면의 글자 줄 높이를 고칩니다. scrollbar QA 7절과 cursor QA 5절을 먼저 읽습니다.

s17-default-scrollbar-rest(메인 채택 결정): 원본에서 기본 막대(global.css 의 ::-webkit-scrollbar, scrollbar-hidden 없음)가 나오는 곳에는 모두 같은 막대를 적용합니다. 남은 곳은 마크다운 미리보기 코드 블록(UI editor-markup-preview.rs, 여백을 Frame.inner_margin 에서 ScrollArea 쪽 여백으로 옮겨야 원본 자리가 됨), 스프레드시트 시트 탭 줄(앱 preview_spreadsheet_surface.rs), breadcrumbs(앱 breadcrumbs.rs, 막대가 높이 안에서 자리를 차지하도록 배치 변경 필요), textarea 두 곳입니다. 곳마다 원본 요소의 overflow 와 높이·여백을 확인하고, 넘칠 때만 막대가 나오고 막대가 차지하는 자리와 색(scrollbar.thumb, thumbHover, track)이 원본과 같은지 검사합니다. 원본 rg 로 같은 조건의 요소가 더 있는지 한 번 더 확인해 표에 적습니다.
s17-detail-row-line-height: 설정 화면 detail_row 의 값 label 줄 높이가 14 입니다(원본 text-xs 는 16). 설정 화면의 AI 구역은 다른 lane 이 고치므로 detail_row helper 와 그 검사만 고칩니다.

완료 조건: 적용처별 표(원본 근거, 고침, 원본과 다르게 둠), 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI·앱 check, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 lib 의 preview·breadcrumbs·settings 관련 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-scrollbars.md(사용자 실기 항목 포함)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "scrollbars" 입니다.
````

## 4단계: review:fix-desktop-17 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-17" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 의 기준 커밋 ca8c5f62 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 diff ca8c5f62 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-17)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 13)이 시작한 세 가지 전수 점검의 남은 화면을 마무리합니다: 버튼 안 내용의 정렬, 영역 가운데에 놓여야 하는 안내 화면, 원본 기본 스크롤 막대. 사용자는 정렬 어긋남을 여러 번 짚었고("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?") 한 곳씩이 아니라 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(4절 표면 표, 7절, 11절), -empty-states.md(2절 표, 6절, 10절), 2026-12-15-native-lane-fix-desktop-12-scrollbar.md(7절), -cursor.md(5절)입니다. 먼저 읽습니다. 앞 lane 이 만든 공용 도구(UI crate 의 button_audit 검사 모듈, centered_stack, 기본 스크롤 막대 show_default)를 그대로 쓰고 같은 일을 하는 새 helper 를 만들지 않습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-16 lane 이 우클릭 메뉴를 여닫는 코드(ui-menu.rs, explorer.rs·git-*.rs·shell.rs 의 메뉴 부분), slot 헤더 끌기와 분할선(shell.rs, project-drag.rs, split.rs), 편집기 겹침 위젯 손잡이 커서(editor-completion.rs, editor-documentation.rs, editor-locations.rs), lucide-icons.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. toast.rs 는 이 lane 이 맡습니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일(application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일)은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면의 AI 구역(settings-sections-view.rs 의 토큰 행과 provider·model 선택)을 고칩니다. 이 lane 은 설정 화면에서 AI 구역을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 button-sweep 은 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 버그 문서 5개, 판정: b17-toast-action-cursor·b17-missing-draft-band fixed, b17-search-header refuted(원본과 같음), b17-sweep-rest partial), 둘째 묶음 centered-states 진행 중이었습니다(file-loading.rs, problems.rs, domains/editor.rs 등에 미커밋 변경). button-sweep 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. centered-states 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨). 겹친 곳은 native/taide-native-ui/src/button-audit.rs 하나였고 메인이 합쳤습니다. 합친 내용: fix-desktop-18 의 변경(collect 가 도형의 보이는 부분 rect ∩ clip 만 내용으로 씀, content_block 이 Role::ScrollBar 노드를 포함, nodes 도우미)과 이 lane 의 controls·targets·content 를 함께 두고, controls 가 nodes(output, roles) 로 노드를 모읍니다. 맨 먼저 UI cargo check 와 lib 의 button_audit·error_boundary 검사를 돌려 이 합친 상태를 확인합니다. 측정이 바뀌었으므로(이제 스크롤 영역이 자른 글은 보이는 부분만 잼) 이 lane 이 button-sweep 묶음에서 쓴 훑기 검사와 centered-states 묶음의 가운데 단언을 모두 다시 실행하고, 잘리지 않은 전체 rect 에 기대던 단언이 있으면 그 화면 전용 단언으로 옮깁니다(단언을 지우거나 약하게 하지 않음). 근거는 docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md 7절과 10.4절입니다. error-boundary.rs 의 fallback 함수는 fix-desktop-18 이 stack 상자(stack_box_size, stack_height, allocate_ui_with_layout)를 고쳤으므로 centered-states 묶음에서 그 함수를 고칠 때 그 부분을 유지합니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 5단계: fix:fix-desktop-17 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-17" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 (브랜치 lane/fix-desktop-17) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 만 씁니다.
- 다른 lane(fix-desktop-11, fix-desktop-16)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-17)의 범위
2026-12-15 사용자 보고 lane(fix-desktop-12, 13)이 시작한 세 가지 전수 점검의 남은 화면을 마무리합니다: 버튼 안 내용의 정렬, 영역 가운데에 놓여야 하는 안내 화면, 원본 기본 스크롤 막대. 사용자는 정렬 어긋남을 여러 번 짚었고("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?") 한 곳씩이 아니라 종류 전체가 맞기를 요구했습니다. 출발점은 docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(4절 표면 표, 7절, 11절), -empty-states.md(2절 표, 6절, 10절), 2026-12-15-native-lane-fix-desktop-12-scrollbar.md(7절), -cursor.md(5절)입니다. 먼저 읽습니다. 앞 lane 이 만든 공용 도구(UI crate 의 button_audit 검사 모듈, centered_stack, 기본 스크롤 막대 show_default)를 그대로 쓰고 같은 일을 하는 새 helper 를 만들지 않습니다.

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다. 항목마다 원본(src/ 와 메인 작업 트리의 node_modules 에 있는 라이브러리 소스)을 먼저 확인하고, 앞 lane 의 QA 가 적은 내용이 원본이나 지금 코드와 다르면 원본과 지금 코드를 따릅니다.

## 경계
- 같은 시간에 fix-desktop-16 lane 이 우클릭 메뉴를 여닫는 코드(ui-menu.rs, explorer.rs·git-*.rs·shell.rs 의 메뉴 부분), slot 헤더 끌기와 분할선(shell.rs, project-drag.rs, split.rs), 편집기 겹침 위젯 손잡이 커서(editor-completion.rs, editor-documentation.rs, editor-locations.rs), lucide-icons.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다. toast.rs 는 이 lane 이 맡습니다.
- fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다. 기존 검사 파일(application-git-graph-tests.rs, application-git-changes-tests.rs, application-inlay-hints-tests.rs, typescript·startup·settings_plugins·json·terminal_agent 검사 파일)은 그 lane 이 고칠 수 있으므로, 이 lane 은 새 단언을 새 검사 파일에 두고 그 파일들은 꼭 필요한 최소 변경만 합니다.
- ai-providers lane 이 설정 화면의 AI 구역(settings-sections-view.rs 의 토큰 행과 provider·model 선택)을 고칩니다. 이 lane 은 설정 화면에서 AI 구역을 건드리지 않습니다.

## 다시 시작할 때 (2026-12-16 00:25 사용자 지시로 정지됨)
이 lane 은 실행 도중에 사용자 지시로 정지됐습니다(취침, 팬 소음). worktree 에는 정지 전 작업자의 미커밋 변경과 QA·버그 문서 초안이 그대로 있습니다. 다시 시작한 작업자는 다음을 지킵니다.
- 맨 먼저 git status 와 git diff 로 worktree 의 미커밋 변경을 읽고, docs/quality-assurance 와 docs/bug 에 있는 이 lane 의 2026-12-16 문서를 끝까지 읽습니다. 앞 작업자가 한 일을 버리거나 처음부터 다시 하지 않고 이어서 합니다.
- 앞 작업자가 끝냈다고 적은 것도 그대로 믿지 않습니다. 그 묶음의 완료 조건에 있는 검증 명령을 다시 실행해 지금 worktree 에서 통과하는지 확인합니다. 중간에 끊긴 편집(컴파일되지 않는 코드, 넣다 만 임시 출력 eprintln, 임시 검사)이 있으면 먼저 정리합니다.
- 실패 검사 → 통과 기록 가운데 앞 작업자가 이미 실행해 QA 에 적은 것은 다시 만들지 않습니다(제품 코드를 되돌려 실패를 재현하지 않음). QA 에 없는 것만 새로 확인합니다.
- 정지 시점: 첫 묶음 button-sweep 은 끝났고(QA docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 버그 문서 5개, 판정: b17-toast-action-cursor·b17-missing-draft-band fixed, b17-search-header refuted(원본과 같음), b17-sweep-rest partial), 둘째 묶음 centered-states 진행 중이었습니다(file-loading.rs, problems.rs, domains/editor.rs 등에 미커밋 변경). button-sweep 묶음 단계는 다시 구현하지 말고 QA 와 diff 를 읽은 뒤 완료 조건의 검증 명령만 다시 돌려 확인하고 QA 의 판정을 그대로 돌려줍니다. centered-states 묶음부터 이어서 구현합니다.
- 2026-12-16 저녁에 바뀐 것(기준 커밋): 메인이 이 worktree 를 최신 메인(ca8c5f62) 위로 올렸습니다. 미커밋 변경과 새 파일은 그대로 다시 적용돼 있습니다. 새 기준에는 정지 뒤에 병합된 ai-providers(AI provider Anthropic·Gemini: 공용 crate, 설정 화면 AI 구역, 편집기 AI 경로)와 fix-desktop-18(오류 화면 stack 상자, button_audit 측정 변경)이 들어 있습니다. git diff 는 이 lane 의 변경만 보여 줍니다. 기준이 바뀌었으므로 앞 작업자가 QA 에 적은 통과 수는 옛 기준의 값입니다. 끝난 묶음의 검증 명령을 다시 돌려 지금 기준의 통과 수를 QA 에 함께 적습니다(달라진 수는 새 기준에 더해진 검사 때문인지 확인). 같은 시간에 도는 lane 은 fix-desktop-16, fix-desktop-17, fix-desktop-11 셋입니다(ai-providers 와 fix-desktop-18 은 이미 병합됨). 겹친 곳은 native/taide-native-ui/src/button-audit.rs 하나였고 메인이 합쳤습니다. 합친 내용: fix-desktop-18 의 변경(collect 가 도형의 보이는 부분 rect ∩ clip 만 내용으로 씀, content_block 이 Role::ScrollBar 노드를 포함, nodes 도우미)과 이 lane 의 controls·targets·content 를 함께 두고, controls 가 nodes(output, roles) 로 노드를 모읍니다. 맨 먼저 UI cargo check 와 lib 의 button_audit·error_boundary 검사를 돌려 이 합친 상태를 확인합니다. 측정이 바뀌었으므로(이제 스크롤 영역이 자른 글은 보이는 부분만 잼) 이 lane 이 button-sweep 묶음에서 쓴 훑기 검사와 centered-states 묶음의 가운데 단언을 모두 다시 실행하고, 잘리지 않은 전체 rect 에 기대던 단언이 있으면 그 화면 전용 단언으로 옮깁니다(단언을 지우거나 약하게 하지 않음). 근거는 docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md 7절과 10.4절입니다. error-boundary.rs 의 fallback 함수는 fix-desktop-18 이 stack 상자(stack_box_size, stack_height, allocate_ui_with_layout)를 고쳤으므로 centered-states 묶음에서 그 함수를 고칠 때 그 부분을 유지합니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. scrollbars 묶음의 s17-default-scrollbar-rest 는 메인 채택 결정이므로 그대로 구현합니다. 새 기능·새 화면·새 문구는 만들지 않습니다.

# 수정 (fix-desktop-17 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/14-remaining-git.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-17/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
