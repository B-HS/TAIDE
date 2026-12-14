# lane fix-desktop-flaky 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-flaky.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-flaky.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ca93f3c2`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky`(브랜치 `lane/fix-desktop-flaky`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-flaky:shell (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-flaky" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky (브랜치 lane/fix-desktop-flaky) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-flaky)의 범위
재시도를 없앤 게이트(2026-12-13)부터 CI native job 의 앱 검사가 실행마다 다른 검사로 실패합니다. 이 lane 은 그 원인을 찾아 고칩니다. 방법은 docs/GUIDE.md 8.2절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 실패 기록을 적었습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 'finding 하나를 다루는 순서'는 아래 '검사 하나를 다루는 순서'로 바꿔 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시의 실패 기록을 읽습니다.

## 사실
- CI 환경: GitHub hosted macos-26-arm64, CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0. 게이트 script docs/utils/2026-11-03-native-merge-gate.sh 36행이 앱 검사를 '--no-fail-fast -- --test-threads=4' 로 실행합니다.
- 앱 lib 실행 시간: 실패 3건인 CI 두 번은 348.59초와 319.63초, 실패 1건인 CI 는 143.52초, 로컬 저우선순위(taskpolicy -b) 실행은 279.04초(실패 2건)였습니다. 부하가 없는 로컬 게이트에서는 같은 커밋이 모두 통과했습니다.
- 실패한 검사만 골라 12회 반복(--test-threads=4, 다른 lane 4개 빌드 중)한 것은 모두 통과했습니다. 전체를 함께 돌릴 때만 실패했습니다.
- 대기 helper 는 벽시계 deadline 을 씁니다: application-git-base-tests.rs 의 until(DEADLINE 20초), application-shell-layout-tests.rs 의 paint_until(10초), application-startup-tests.rs(10초), application-settings-plugins-tests.rs(30초). 10~30초를 넘겼다는 것은 단순히 느린 것이 아니라 기다리는 상태가 끝내 오지 않는 경로(경합에서 진 뒤 복구되지 않음)일 수 있으므로 그 가설을 먼저 확인합니다.
- 지금까지 드러난 검사는 일곱 개이고 실행마다 실패하는 검사가 달랐습니다. 일곱 개 밖에도 같은 원인을 가진 검사가 있을 수 있습니다.

## 검사 하나를 다루는 순서
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 무엇을 단언하다가) 실패했는지 적습니다. 줄 번호는 실패한 커밋 기준이므로 지금 코드에서 다시 찾습니다.
2. 그 상태가 만들어지는 제품 경로(백그라운드 작업, 이벤트, 프레임 순서, 전역 상태)를 따라가 '느린 기기에서 왜 다른 결과가 되는지' 가설을 세웁니다. 후보: (a) 다른 검사와 함께 쓰는 프로세스 전역 상태(static, 환경 변수, 임시 경로, 포트, 전역 캐시), (b) 백그라운드 응답과 프레임의 순서에 기대는 한 번뿐인 소비(이벤트를 놓치면 복구되지 않음), (c) 벽시계로 재는 제품 타이머(디바운스, 만료)와 검사의 가정, (d) 검사가 단언할 상태가 아니라 그 앞 단계의 신호를 기다리는 것.
3. 가설을 실행으로 확인합니다. 순서를 강제하는 검사(주입 시계, 주입 포트, 응답 지연 주입)로 실패를 결정적으로 재현하는 것이 가장 좋은 증거입니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
4. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면(사용자도 느린 기기에서 겪을 수 있는 경합) 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꾸거나 검사 사이의 공유 상태를 없앱니다.
5. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정. deadline 을 늘리는 것 말고는 방법이 없다고 판단되면 고치지 말고 측정값(그 단계가 실제로 걸린 시간과 프레임 수)과 함께 needsUserDecision 에 적습니다.
6. 일곱 검사에 공통 원인이 있는지 먼저 봅니다(같은 helper, 같은 전역 상태, 같은 백그라운드 경로). 공통 원인을 고쳤으면 같은 패턴을 쓰는 다른 검사를 grep 으로 찾아 QA 에 표로 적고 함께 고칩니다.
7. 원인을 찾지 못한 검사는 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다.

## 경계
- 2026-12-14 사용자 결정으로 native 원격(브라우저 클라이언트 crate 와 앱의 원격 서버)은 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). rw-removal lane 이 native/taide-remote-web, native/taide-native-app/src/remote-*.rs 와 그 배선을 걷어 내고 있으므로 이 lane 은 그 파일들을 고치지 않습니다. 실패 원인이 원격 서버 코드에 있으면 고치지 말고 unresolved 에 적습니다. 공통 배경이 말하는 원격 사양과 원격 진입 경로는 이 lane 에 해당하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재(system_fonts.rs, ui-fonts.rs), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 검사 파일과, 원인이 확인된 제품 코드의 최소 범위만 고칩니다.
- 기능표에는 고칠 행이 없습니다. 31-B2(자동 검사 게이트)의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 '갱신(2026-12-14)' 한 줄로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). 과부하 재현용으로 --test-threads 를 8이나 16으로 올려도 됩니다. (2) 같은 검사를 여러 번 돌리는 보조 script docs/utils/2026-12-14-native-app-test-repeat.sh 를 Write 로 만들고 'bash <worktree 아래 script 절대 경로> <인자>' 한 줄로 실행합니다. script 는 인자로 manifest 경로, target-dir, 검사 이름 필터, 횟수, test-threads 를 받고 회차별 통과·실패와 실패 메시지 줄을 출력합니다. script 안에 lane worktree 절대 경로를 넣지 않습니다. (3) 저장소 밖 로그 파일 네 개를 읽기 전용으로 읽습니다: /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49094642719/app.log, run-49108592271/app.log, run-49112956437/app.log, /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213/slow-full-1.log. (4) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)을 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다.

# 이번 묶음 (fix-desktop-flaky 1/2: shell)
대상 ID: flaky-git-conflict, flaky-ipc-sync, flaky-shell-layout, flaky-vsix
앱 lib 의 domains 쪽 실제 App 검사 네 개입니다.

flaky-git-conflict: application::domains::git::editor_tests::실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다. CI 두 번(run 49094642719 커밋 a6f3c010, run 49112956437 커밋 bd7c1390) 모두 src/application-git-base-tests.rs:149 에서 'phase=Compare Changes' 로 panic(until 의 20초 deadline). 세 번의 CI 가운데 두 번 실패한 유일한 검사입니다.
flaky-ipc-sync: application::domains::shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다. CI 한 번(run 49094642719) src/application-ipc-sync-tests.rs:244 'assertion failed: explorer.explorers.of_project(&project).next().is_none()'.
flaky-shell-layout: application::domains::shell::shell_layout_tests::실제_app_슬롯과_pane_분할선_끌기는_runtime_크기에_저장되고_다른_pane_누름은_그_pane으로_포커스를_옮긴다. CI 한 번(run 49112956437) src/application-shell-layout-tests.rs:146 에서 'phase=pane sizes saved' 로 panic(paint_until 의 10초 deadline).
flaky-vsix: application::domains::settings::settings_plugins_tests::실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다. CI 한 번(run 49112956437) src/application-settings-plugins-tests.rs:334 'assertion left == right failed, left: 0, right: 1'.

할 일:
1. lane 지시의 '검사 하나를 다루는 순서'대로 네 검사의 원인을 찾아 고칩니다. 먼저 네 검사가 함께 쓰는 helper 와 전역 상태를 확인합니다.
2. 보조 script docs/utils/2026-12-14-native-app-test-repeat.sh 를 만듭니다(이 lane 의 예외 2번). 다음 묶음도 이 script 를 씁니다.
3. 원인 단위로 docs/bug/2026-12-14-native-app-test-flake-<주제>.md 를 씁니다(증상, 재현, 원인, 해결, 검증, 남은 위험). 같은 원인이면 문서 하나에 검사를 함께 적습니다.

완료 조건:
- 검사마다 원인 분류(제품 결함 또는 검사 결함)와 근거(코드 경로, 결정적 재현 검사 이름 또는 측정값)가 QA 표에 있습니다.
- 고친 검사마다 단독 30회 반복(repeat script, --test-threads=4) 실패 0.
- 앱 lib 전체를 저우선순위로 두 번 실행(이 lane 의 예외 1번)해 이 묶음의 네 검사 실패 0. 다른 검사가 실패하면 이름과 메시지를 QA 에 적고, 같은 원인이면 함께 고치고 다른 원인이면 unresolved 에 적습니다(다음 묶음의 세 검사는 다음 묶음에서 다룹니다).
- cargo clippy --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --all-targets --no-deps <공통 꼬리> -- -D warnings 종료 코드 0, cargo fmt --manifest-path <같은 Cargo.toml> -- --check 종료 코드 0. UI crate 를 고쳤으면 UI crate 전체 검사(--features native-host,inspection, -- --skip snippet_)도 실행합니다.
- 임시 출력이 남아 있지 않습니다(git -C <worktree> diff 로 확인).
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "shell" 입니다.
````

## 2단계: impl:fix-desktop-flaky:editor (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-flaky" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky (브랜치 lane/fix-desktop-flaky) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-flaky)의 범위
재시도를 없앤 게이트(2026-12-13)부터 CI native job 의 앱 검사가 실행마다 다른 검사로 실패합니다. 이 lane 은 그 원인을 찾아 고칩니다. 방법은 docs/GUIDE.md 8.2절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 실패 기록을 적었습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 'finding 하나를 다루는 순서'는 아래 '검사 하나를 다루는 순서'로 바꿔 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시의 실패 기록을 읽습니다.

## 사실
- CI 환경: GitHub hosted macos-26-arm64, CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0. 게이트 script docs/utils/2026-11-03-native-merge-gate.sh 36행이 앱 검사를 '--no-fail-fast -- --test-threads=4' 로 실행합니다.
- 앱 lib 실행 시간: 실패 3건인 CI 두 번은 348.59초와 319.63초, 실패 1건인 CI 는 143.52초, 로컬 저우선순위(taskpolicy -b) 실행은 279.04초(실패 2건)였습니다. 부하가 없는 로컬 게이트에서는 같은 커밋이 모두 통과했습니다.
- 실패한 검사만 골라 12회 반복(--test-threads=4, 다른 lane 4개 빌드 중)한 것은 모두 통과했습니다. 전체를 함께 돌릴 때만 실패했습니다.
- 대기 helper 는 벽시계 deadline 을 씁니다: application-git-base-tests.rs 의 until(DEADLINE 20초), application-shell-layout-tests.rs 의 paint_until(10초), application-startup-tests.rs(10초), application-settings-plugins-tests.rs(30초). 10~30초를 넘겼다는 것은 단순히 느린 것이 아니라 기다리는 상태가 끝내 오지 않는 경로(경합에서 진 뒤 복구되지 않음)일 수 있으므로 그 가설을 먼저 확인합니다.
- 지금까지 드러난 검사는 일곱 개이고 실행마다 실패하는 검사가 달랐습니다. 일곱 개 밖에도 같은 원인을 가진 검사가 있을 수 있습니다.

## 검사 하나를 다루는 순서
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 무엇을 단언하다가) 실패했는지 적습니다. 줄 번호는 실패한 커밋 기준이므로 지금 코드에서 다시 찾습니다.
2. 그 상태가 만들어지는 제품 경로(백그라운드 작업, 이벤트, 프레임 순서, 전역 상태)를 따라가 '느린 기기에서 왜 다른 결과가 되는지' 가설을 세웁니다. 후보: (a) 다른 검사와 함께 쓰는 프로세스 전역 상태(static, 환경 변수, 임시 경로, 포트, 전역 캐시), (b) 백그라운드 응답과 프레임의 순서에 기대는 한 번뿐인 소비(이벤트를 놓치면 복구되지 않음), (c) 벽시계로 재는 제품 타이머(디바운스, 만료)와 검사의 가정, (d) 검사가 단언할 상태가 아니라 그 앞 단계의 신호를 기다리는 것.
3. 가설을 실행으로 확인합니다. 순서를 강제하는 검사(주입 시계, 주입 포트, 응답 지연 주입)로 실패를 결정적으로 재현하는 것이 가장 좋은 증거입니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
4. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면(사용자도 느린 기기에서 겪을 수 있는 경합) 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꾸거나 검사 사이의 공유 상태를 없앱니다.
5. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정. deadline 을 늘리는 것 말고는 방법이 없다고 판단되면 고치지 말고 측정값(그 단계가 실제로 걸린 시간과 프레임 수)과 함께 needsUserDecision 에 적습니다.
6. 일곱 검사에 공통 원인이 있는지 먼저 봅니다(같은 helper, 같은 전역 상태, 같은 백그라운드 경로). 공통 원인을 고쳤으면 같은 패턴을 쓰는 다른 검사를 grep 으로 찾아 QA 에 표로 적고 함께 고칩니다.
7. 원인을 찾지 못한 검사는 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다.

## 경계
- 2026-12-14 사용자 결정으로 native 원격(브라우저 클라이언트 crate 와 앱의 원격 서버)은 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). rw-removal lane 이 native/taide-remote-web, native/taide-native-app/src/remote-*.rs 와 그 배선을 걷어 내고 있으므로 이 lane 은 그 파일들을 고치지 않습니다. 실패 원인이 원격 서버 코드에 있으면 고치지 말고 unresolved 에 적습니다. 공통 배경이 말하는 원격 사양과 원격 진입 경로는 이 lane 에 해당하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재(system_fonts.rs, ui-fonts.rs), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 검사 파일과, 원인이 확인된 제품 코드의 최소 범위만 고칩니다.
- 기능표에는 고칠 행이 없습니다. 31-B2(자동 검사 게이트)의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 '갱신(2026-12-14)' 한 줄로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). 과부하 재현용으로 --test-threads 를 8이나 16으로 올려도 됩니다. (2) 같은 검사를 여러 번 돌리는 보조 script docs/utils/2026-12-14-native-app-test-repeat.sh 를 Write 로 만들고 'bash <worktree 아래 script 절대 경로> <인자>' 한 줄로 실행합니다. script 는 인자로 manifest 경로, target-dir, 검사 이름 필터, 횟수, test-threads 를 받고 회차별 통과·실패와 실패 메시지 줄을 출력합니다. script 안에 lane worktree 절대 경로를 넣지 않습니다. (3) 저장소 밖 로그 파일 네 개를 읽기 전용으로 읽습니다: /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49094642719/app.log, run-49108592271/app.log, run-49112956437/app.log, /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213/slow-full-1.log. (4) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)을 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다.

# 이번 묶음 (fix-desktop-flaky 2/2: editor)
대상 ID: flaky-outline, flaky-emmet, flaky-ai-inline
앱 lib 의 편집기 쪽 검사 세 개입니다. 앞 묶음의 QA(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md)와 docs/bug/2026-12-14-native-app-test-flake-*.md 를 먼저 읽어, 앞 묶음이 찾은 공통 원인이 이 세 검사에도 해당하는지부터 확인합니다.

flaky-outline: application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다. 같은 검사가 서로 다른 두 지점에서 실패했습니다. CI(run 49094642719, 커밋 a6f3c010) src/application-startup-tests.rs:4260 'F4 source=ViewId(1); destination=ViewId(5); focus=Some(…("native-code-editor", ViewId(1))…); focused_tab=Some(TabId(…)); session=None'. 로컬 저우선순위 실행(커밋 07da066e) src/application-startup-tests.rs:4412 'assertion left == right failed, left: (6, false), right: (4, false)'(시간 초과가 아니라 상태 값 불일치).
flaky-emmet: editor_completion::consumer_tests::emmet_tests::native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다. CI(run 49108592271, 커밋 c424d3ec) src/editor-completion-emmet-consumer-tests.rs:144 'assertion left == right failed, left: "div.foo ", right: "<div class=\"foo\"></div>"'(축약식이 확장되지 않고 그대로 남음).
flaky-ai-inline: editor_completion::consumer_tests::native_ai_inline은_선택후보만_열려도_공급자를_요청하고_확장해_표시한다. 로컬 저우선순위 실행 src/editor-completion-consumer-tests.rs:431 'assertion failed: fixture.painted.iter().any(|text| text.contains(".extra"))'.

단서: completion 검사 두 개는 fix-desktop lane(2026-12-13)이 CI 통과용으로 지워졌던 단언을 되살린 곳과 가깝습니다. docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md 와 docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md 를 먼저 읽습니다.

할 일과 완료 조건은 앞 묶음과 같습니다(검사마다 원인 분류와 근거, 단독 30회 반복 실패 0, 앱 lib 전체 저우선순위 두 번에서 일곱 검사 실패 0, clippy 와 fmt, 임시 출력 없음, 원인 단위 docs/bug 문서). 마지막 전체 실행 두 번에서 일곱 개 밖의 검사가 실패하면 같은 방법으로 진단하고, 이 묶음 안에 끝내지 못하면 이름·메시지·확인한 것을 unresolved 에 적습니다.
마지막에 docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-14)' 한 줄(고친 원인 수, 남은 것, CI 확인은 메인이 병합 뒤)을 적습니다.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "editor" 입니다.
````

## 3단계: review:fix-desktop-flaky (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-flaky" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 의 기준 커밋 ca93f3c2 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky diff ca93f3c2 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-flaky)의 범위
재시도를 없앤 게이트(2026-12-13)부터 CI native job 의 앱 검사가 실행마다 다른 검사로 실패합니다. 이 lane 은 그 원인을 찾아 고칩니다. 방법은 docs/GUIDE.md 8.2절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 실패 기록을 적었습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 'finding 하나를 다루는 순서'는 아래 '검사 하나를 다루는 순서'로 바꿔 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시의 실패 기록을 읽습니다.

## 사실
- CI 환경: GitHub hosted macos-26-arm64, CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0. 게이트 script docs/utils/2026-11-03-native-merge-gate.sh 36행이 앱 검사를 '--no-fail-fast -- --test-threads=4' 로 실행합니다.
- 앱 lib 실행 시간: 실패 3건인 CI 두 번은 348.59초와 319.63초, 실패 1건인 CI 는 143.52초, 로컬 저우선순위(taskpolicy -b) 실행은 279.04초(실패 2건)였습니다. 부하가 없는 로컬 게이트에서는 같은 커밋이 모두 통과했습니다.
- 실패한 검사만 골라 12회 반복(--test-threads=4, 다른 lane 4개 빌드 중)한 것은 모두 통과했습니다. 전체를 함께 돌릴 때만 실패했습니다.
- 대기 helper 는 벽시계 deadline 을 씁니다: application-git-base-tests.rs 의 until(DEADLINE 20초), application-shell-layout-tests.rs 의 paint_until(10초), application-startup-tests.rs(10초), application-settings-plugins-tests.rs(30초). 10~30초를 넘겼다는 것은 단순히 느린 것이 아니라 기다리는 상태가 끝내 오지 않는 경로(경합에서 진 뒤 복구되지 않음)일 수 있으므로 그 가설을 먼저 확인합니다.
- 지금까지 드러난 검사는 일곱 개이고 실행마다 실패하는 검사가 달랐습니다. 일곱 개 밖에도 같은 원인을 가진 검사가 있을 수 있습니다.

## 검사 하나를 다루는 순서
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 무엇을 단언하다가) 실패했는지 적습니다. 줄 번호는 실패한 커밋 기준이므로 지금 코드에서 다시 찾습니다.
2. 그 상태가 만들어지는 제품 경로(백그라운드 작업, 이벤트, 프레임 순서, 전역 상태)를 따라가 '느린 기기에서 왜 다른 결과가 되는지' 가설을 세웁니다. 후보: (a) 다른 검사와 함께 쓰는 프로세스 전역 상태(static, 환경 변수, 임시 경로, 포트, 전역 캐시), (b) 백그라운드 응답과 프레임의 순서에 기대는 한 번뿐인 소비(이벤트를 놓치면 복구되지 않음), (c) 벽시계로 재는 제품 타이머(디바운스, 만료)와 검사의 가정, (d) 검사가 단언할 상태가 아니라 그 앞 단계의 신호를 기다리는 것.
3. 가설을 실행으로 확인합니다. 순서를 강제하는 검사(주입 시계, 주입 포트, 응답 지연 주입)로 실패를 결정적으로 재현하는 것이 가장 좋은 증거입니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
4. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면(사용자도 느린 기기에서 겪을 수 있는 경합) 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꾸거나 검사 사이의 공유 상태를 없앱니다.
5. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정. deadline 을 늘리는 것 말고는 방법이 없다고 판단되면 고치지 말고 측정값(그 단계가 실제로 걸린 시간과 프레임 수)과 함께 needsUserDecision 에 적습니다.
6. 일곱 검사에 공통 원인이 있는지 먼저 봅니다(같은 helper, 같은 전역 상태, 같은 백그라운드 경로). 공통 원인을 고쳤으면 같은 패턴을 쓰는 다른 검사를 grep 으로 찾아 QA 에 표로 적고 함께 고칩니다.
7. 원인을 찾지 못한 검사는 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다.

## 경계
- 2026-12-14 사용자 결정으로 native 원격(브라우저 클라이언트 crate 와 앱의 원격 서버)은 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). rw-removal lane 이 native/taide-remote-web, native/taide-native-app/src/remote-*.rs 와 그 배선을 걷어 내고 있으므로 이 lane 은 그 파일들을 고치지 않습니다. 실패 원인이 원격 서버 코드에 있으면 고치지 말고 unresolved 에 적습니다. 공통 배경이 말하는 원격 사양과 원격 진입 경로는 이 lane 에 해당하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재(system_fonts.rs, ui-fonts.rs), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 검사 파일과, 원인이 확인된 제품 코드의 최소 범위만 고칩니다.
- 기능표에는 고칠 행이 없습니다. 31-B2(자동 검사 게이트)의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 '갱신(2026-12-14)' 한 줄로 적습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:fix-desktop-flaky (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-flaky" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky (브랜치 lane/fix-desktop-flaky) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 만 씁니다.
- 다른 lane(rw-removal, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-flaky)의 범위
재시도를 없앤 게이트(2026-12-13)부터 CI native job 의 앱 검사가 실행마다 다른 검사로 실패합니다. 이 lane 은 그 원인을 찾아 고칩니다. 방법은 docs/GUIDE.md 8.2절입니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 실패 기록을 적었습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 'finding 하나를 다루는 순서'는 아래 '검사 하나를 다루는 순서'로 바꿔 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시의 실패 기록을 읽습니다.

## 사실
- CI 환경: GitHub hosted macos-26-arm64, CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0. 게이트 script docs/utils/2026-11-03-native-merge-gate.sh 36행이 앱 검사를 '--no-fail-fast -- --test-threads=4' 로 실행합니다.
- 앱 lib 실행 시간: 실패 3건인 CI 두 번은 348.59초와 319.63초, 실패 1건인 CI 는 143.52초, 로컬 저우선순위(taskpolicy -b) 실행은 279.04초(실패 2건)였습니다. 부하가 없는 로컬 게이트에서는 같은 커밋이 모두 통과했습니다.
- 실패한 검사만 골라 12회 반복(--test-threads=4, 다른 lane 4개 빌드 중)한 것은 모두 통과했습니다. 전체를 함께 돌릴 때만 실패했습니다.
- 대기 helper 는 벽시계 deadline 을 씁니다: application-git-base-tests.rs 의 until(DEADLINE 20초), application-shell-layout-tests.rs 의 paint_until(10초), application-startup-tests.rs(10초), application-settings-plugins-tests.rs(30초). 10~30초를 넘겼다는 것은 단순히 느린 것이 아니라 기다리는 상태가 끝내 오지 않는 경로(경합에서 진 뒤 복구되지 않음)일 수 있으므로 그 가설을 먼저 확인합니다.
- 지금까지 드러난 검사는 일곱 개이고 실행마다 실패하는 검사가 달랐습니다. 일곱 개 밖에도 같은 원인을 가진 검사가 있을 수 있습니다.

## 검사 하나를 다루는 순서
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 무엇을 단언하다가) 실패했는지 적습니다. 줄 번호는 실패한 커밋 기준이므로 지금 코드에서 다시 찾습니다.
2. 그 상태가 만들어지는 제품 경로(백그라운드 작업, 이벤트, 프레임 순서, 전역 상태)를 따라가 '느린 기기에서 왜 다른 결과가 되는지' 가설을 세웁니다. 후보: (a) 다른 검사와 함께 쓰는 프로세스 전역 상태(static, 환경 변수, 임시 경로, 포트, 전역 캐시), (b) 백그라운드 응답과 프레임의 순서에 기대는 한 번뿐인 소비(이벤트를 놓치면 복구되지 않음), (c) 벽시계로 재는 제품 타이머(디바운스, 만료)와 검사의 가정, (d) 검사가 단언할 상태가 아니라 그 앞 단계의 신호를 기다리는 것.
3. 가설을 실행으로 확인합니다. 순서를 강제하는 검사(주입 시계, 주입 포트, 응답 지연 주입)로 실패를 결정적으로 재현하는 것이 가장 좋은 증거입니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
4. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면(사용자도 느린 기기에서 겪을 수 있는 경합) 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꾸거나 검사 사이의 공유 상태를 없앱니다.
5. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정. deadline 을 늘리는 것 말고는 방법이 없다고 판단되면 고치지 말고 측정값(그 단계가 실제로 걸린 시간과 프레임 수)과 함께 needsUserDecision 에 적습니다.
6. 일곱 검사에 공통 원인이 있는지 먼저 봅니다(같은 helper, 같은 전역 상태, 같은 백그라운드 경로). 공통 원인을 고쳤으면 같은 패턴을 쓰는 다른 검사를 grep 으로 찾아 QA 에 표로 적고 함께 고칩니다.
7. 원인을 찾지 못한 검사는 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다.

## 경계
- 2026-12-14 사용자 결정으로 native 원격(브라우저 클라이언트 crate 와 앱의 원격 서버)은 삭제합니다(docs/acknowledge/2026-12-14-native-remote-removal.md). rw-removal lane 이 native/taide-remote-web, native/taide-native-app/src/remote-*.rs 와 그 배선을 걷어 내고 있으므로 이 lane 은 그 파일들을 고치지 않습니다. 실패 원인이 원격 서버 코드에 있으면 고치지 말고 unresolved 에 적습니다. 공통 배경이 말하는 원격 사양과 원격 진입 경로는 이 lane 에 해당하지 않습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기, 글꼴 적재(system_fonts.rs, ui-fonts.rs), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 검사 파일과, 원인이 확인된 제품 코드의 최소 범위만 고칩니다.
- 기능표에는 고칠 행이 없습니다. 31-B2(자동 검사 게이트)의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 해당 절 끝에 '갱신(2026-12-14)' 한 줄로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제 예정이므로 고치지 않습니다. 바로 뒤 문장의 remote-web wasm check 는 이 lane 에 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-flaky 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). 과부하 재현용으로 --test-threads 를 8이나 16으로 올려도 됩니다. (2) 같은 검사를 여러 번 돌리는 보조 script docs/utils/2026-12-14-native-app-test-repeat.sh 를 Write 로 만들고 'bash <worktree 아래 script 절대 경로> <인자>' 한 줄로 실행합니다. script 는 인자로 manifest 경로, target-dir, 검사 이름 필터, 횟수, test-threads 를 받고 회차별 통과·실패와 실패 메시지 줄을 출력합니다. script 안에 lane worktree 절대 경로를 넣지 않습니다. (3) 저장소 밖 로그 파일 네 개를 읽기 전용으로 읽습니다: /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49094642719/app.log, run-49108592271/app.log, run-49112956437/app.log, /Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213/slow-full-1.log. (4) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)을 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다.

# 수정 (fix-desktop-flaky lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-flaky/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
