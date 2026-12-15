# lane fix-desktop-9 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-9.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-9.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `92b996c3`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9`(브랜치 `lane/fix-desktop-9`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-9:restore (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-9" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 (브랜치 lane/fix-desktop-9) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 만 씁니다.
- 다른 lane(fix-desktop-10)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-9)의 범위
2026-12-14~15 의 fix-desktop-flaky, fix-desktop-4, fix-desktop-8 lane 이 남긴 흔들리는 앱 검사의 세 번째 차수입니다. 앞 lane 들은 CI 와 로컬 부하 실행에서 흔들린 검사 스무 개 남짓을 결정적 재현 뒤 고쳤고, 같은 코드의 CI 는 세 번 가운데 한 번 통과했습니다. 이 lane 은 남은 경합의 근원 하나(제품 코드)를 닫고, 같은 모양으로 노출된 검사와 원인을 확정하지 못한 검사를 다룹니다. 출발점은 docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md(1·3·4·10·11절), 2026-12-14-native-lane-fix-desktop-4-overload.md(4·5·9·10절), -navigation.md(10·11절), -exit.md(8·9절)와 docs/bug/2026-12-14-native-app-test-flake-*.md, 2026-12-15-native-app-test-flake-*.md 입니다. 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

## 진단 방법 (앞 lane 들과 같음)
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 단언하다가) 실패했는지 적습니다.
2. 그 상태가 만들어지는 제품 경로를 따라가 가설을 세우고, 순서나 지연을 강제하는 임시 검사·주입으로 실패를 결정적으로 재현합니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
3. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꿉니다.
4. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정.
5. 원인을 찾지 못한 항목은 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다. 주입으로 재현한 가설과 실패 실행에서 실측한 원인을 구분해 적습니다.
6. 지금까지 확인된 원인 유형: (가) 대화상자나 팝업이 퇴장하는 동안의 누름이 버려짐, (나) helper 가 상태를 꺼낸 뒤 그리지 않고 단언, (다) 다시 요청한 비동기 결과가 오기 전에 입력, (라) 이미 참인 조건을 기다린 뒤 다음 입력, (마) 낡은 관찰이나 낡은 스냅샷이 뒤늦게 적용됨(store 에만 쓴 metadata 를 늦은 재검사 관찰이 되돌림 포함), (바) 상태에 따라 앞쪽 위젯 수가 바뀌어 뒤 위젯의 egui id 가 이동함, (사) egui 시간이 프레임마다 1/60초만 흘러 시간에 기대는 동작(툴팁 지연, 두 번 누름 간격, toast 수명)이 프레임 수에 묶임, (아) 프레임을 멈춘 동안 도착한 응답이 mutation 잠금을 쥠.

## 메인 채택 결정
- minimap 의 TextMate 줄당 시간 제한과 내장 TS 서비스의 과부하 지연(typescript_tests, editor_typescript 작업 스레드)은 원본과 같은 동작이거나 극단 부하에서만 생기므로 이 lane 에서 고치지 않습니다. 반복 실행에서 실패하면 이름만 적습니다.
- pane 분할선 끌기(shell_layout_tests)는 로컬에서 재현되지 않아, CI 가 같은 검사로 다시 실패해 진단 값이 들어온 실패 메시지가 생길 때까지 두고 이 lane 에서 다루지 않습니다.

## 경계
- 같은 시간에 fix-desktop-10 lane 이 UI crate 의 편집기 겹침 위젯 커서(editor-completion.rs, editor-find-widget.rs, editor_surface.rs 의 커서 블록), markdown 미리보기의 글자 선택, 설정 화면의 남은 배치 차이, toast.rs, command-palette·git-history·git-commit-detail 의 위젯 id 후보를 고칩니다. 이 lane 은 UI crate 를 고치지 않습니다. 원인이 UI crate 에 있으면 고치지 말고 unresolved 에 적습니다.
- 31-B2 의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-15, fix-desktop-9 <묶음>)' 한 줄로 적습니다. 기능표는 제품 결함을 고쳐 근거가 바뀐 행만 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 가운데 남아 있는 것>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). --test-threads 는 4, 8, 16 을 씁니다. 실행이 60초 넘게 출력 없이 멈추면 매달림으로 보고 그 실행만 멈춘 뒤 기록합니다. (2) 같은 검사를 여러 번 돌릴 때 'bash <worktree>/docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> <검사 이름 필터> <횟수> <test-threads>' 한 줄로 실행합니다. (3) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)과 순서·지연을 강제하는 임시 검사를 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. (4) 셸 명령에 파이프를 쓰지 않습니다. 긴 출력은 cargo 가 남긴 파일이나 반복 script 의 로그 파일을 rg 로 읽습니다.

# 이번 묶음 (fix-desktop-9 1/2: restore)
대상 ID: f9-restore-publish, f9-store-metadata
늦은 재검사 관찰(원인 유형 마)의 근원과, 그 경로에 노출된 검사입니다.

f9-restore-publish(제품 코드, 메인 채택 결정): 시작 때 감시자를 복원하는 native/taide-native-app/src/projects.rs 의 restore_watchers(67행 부근)가 감시자를 넣고 mutation 잠금을 놓은 뒤, await 없이 AppEvent::FsRescanRequired 를 publish 합니다(83행 부근. 앞 lane 의 기록은 78~84행과 177행). 그래서 복원 스레드가 밀리면 재검사 관찰이 '시작 관찰이 끝났다'고 본 뒤에 늦게 도착할 수 있고, 이것이 fix-desktop-4 의 거절 캐시 검사(partial), open_and_go 검사, ide-selection·view-state 검사와 fix-desktop-8 의 읽기 전용 계열 검사에 남은 경합입니다(overload QA 9·10절, navigation QA 11절, sweep QA 10·11절). 결정: 재검사 publish 를 잠금을 놓기 전에 하도록 순서를 바꿉니다(동작은 같고 순서만 확정됨). 먼저 원본(src-tauri 의 감시자 복원 경로)이 복원 뒤 재검사를 어떤 순서로 알리는지 확인해 QA 에 적고, 순서를 바꿔도 사용자에게 보이는 동작(시작 뒤 탐색기·문서가 디스크와 맞춰지는 것)이 달라지지 않음을 확인합니다. 잠금 안에서 publish 해서 교착이 생길 수 있는지(구독자가 같은 잠금을 기다리는지) 코드로 확인합니다. 교착 위험이 있으면 순서를 바꾸지 말고, 복원 완료를 앱 상태로 남겨 검사가 그것을 기다릴 수 있게 하는 안으로 바꾸고 근거를 적습니다. 검사: 복원 스레드를 늦춘 주입에서 '시작 관찰이 끝났다고 본 뒤에는 재검사 관찰이 오지 않는다'를 단언하는 검사를 수정 전에 실패시키고 고칩니다. 고친 뒤 settle_startup_observations helper(검사 쪽)가 이 보장에 기대도록 정리하고, fix-desktop-4 가 partial 로 남긴 거절 캐시 검사를 다시 판정합니다.

f9-store-metadata(검사): store 에만 metadata(읽기 전용·등급·언어·내용)를 써서 디스크 상태를 흉내 내는 실제 App 검사 16곳이 같은 늦은 관찰 경로에 노출돼 있습니다. 목록은 sweep QA 10절과 11.2절입니다(selection-ranges, code-actions, sticky-definition, context-menu, json, tab-boundary, ide-selection, code-lenses, inlay-hints, html 등). 곳마다 (1) 늦은 FsRescanRequired 주입으로 실패가 재현되는지 확인하고, (2) 재현되면 앞 lane 이 쓴 방법(디스크 자체를 그 상태로 만든다, 또는 관찰이 끝나길 기다린 뒤 쓴다)으로 고칩니다. f9-restore-publish 를 먼저 고친 뒤에도 재현되는 곳만 고치면 되고, 근원 수정으로 닫힌 곳은 '근원 수정으로 해소'라고 적고 그 근거(같은 주입에서 통과)를 답니다. 같은 fixture 를 여러 검사가 쓰면 공용 fixture 하나로 모읍니다(fix-desktop-8 의 fixture_with_lossy_css 가 예).

완료 조건: 원본 근거, 교착 검토, 실패 검사 → 통과 기록, 16곳의 판정 표(재현 여부, 처리), 고친 검사와 새 검사 단독 30회 반복(이 lane 의 예외 2번, test-threads=4) 실패 0, 앱 lib 전체 저우선순위 4-thread 두 번과 8-thread 한 번의 결과(실패한 검사 이름과 메시지). cargo clippy --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --all-targets --no-deps <공통 꼬리> -- -D warnings 를 기본 feature 와 --features inspection 으로 각각, cargo fmt … -- --check 종료 코드 0. 임시 출력과 임시 검사가 남아 있지 않습니다. 제품 변경은 docs/bug/2026-12-15-native-startup-rescan-publish-order.md 에 적습니다.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-restore.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "restore" 입니다.
````

## 2단계: impl:fix-desktop-9:remaining (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-9" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 (브랜치 lane/fix-desktop-9) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 만 씁니다.
- 다른 lane(fix-desktop-10)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-9)의 범위
2026-12-14~15 의 fix-desktop-flaky, fix-desktop-4, fix-desktop-8 lane 이 남긴 흔들리는 앱 검사의 세 번째 차수입니다. 앞 lane 들은 CI 와 로컬 부하 실행에서 흔들린 검사 스무 개 남짓을 결정적 재현 뒤 고쳤고, 같은 코드의 CI 는 세 번 가운데 한 번 통과했습니다. 이 lane 은 남은 경합의 근원 하나(제품 코드)를 닫고, 같은 모양으로 노출된 검사와 원인을 확정하지 못한 검사를 다룹니다. 출발점은 docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md(1·3·4·10·11절), 2026-12-14-native-lane-fix-desktop-4-overload.md(4·5·9·10절), -navigation.md(10·11절), -exit.md(8·9절)와 docs/bug/2026-12-14-native-app-test-flake-*.md, 2026-12-15-native-app-test-flake-*.md 입니다. 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

## 진단 방법 (앞 lane 들과 같음)
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 단언하다가) 실패했는지 적습니다.
2. 그 상태가 만들어지는 제품 경로를 따라가 가설을 세우고, 순서나 지연을 강제하는 임시 검사·주입으로 실패를 결정적으로 재현합니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
3. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꿉니다.
4. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정.
5. 원인을 찾지 못한 항목은 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다. 주입으로 재현한 가설과 실패 실행에서 실측한 원인을 구분해 적습니다.
6. 지금까지 확인된 원인 유형: (가) 대화상자나 팝업이 퇴장하는 동안의 누름이 버려짐, (나) helper 가 상태를 꺼낸 뒤 그리지 않고 단언, (다) 다시 요청한 비동기 결과가 오기 전에 입력, (라) 이미 참인 조건을 기다린 뒤 다음 입력, (마) 낡은 관찰이나 낡은 스냅샷이 뒤늦게 적용됨(store 에만 쓴 metadata 를 늦은 재검사 관찰이 되돌림 포함), (바) 상태에 따라 앞쪽 위젯 수가 바뀌어 뒤 위젯의 egui id 가 이동함, (사) egui 시간이 프레임마다 1/60초만 흘러 시간에 기대는 동작(툴팁 지연, 두 번 누름 간격, toast 수명)이 프레임 수에 묶임, (아) 프레임을 멈춘 동안 도착한 응답이 mutation 잠금을 쥠.

## 메인 채택 결정
- minimap 의 TextMate 줄당 시간 제한과 내장 TS 서비스의 과부하 지연(typescript_tests, editor_typescript 작업 스레드)은 원본과 같은 동작이거나 극단 부하에서만 생기므로 이 lane 에서 고치지 않습니다. 반복 실행에서 실패하면 이름만 적습니다.
- pane 분할선 끌기(shell_layout_tests)는 로컬에서 재현되지 않아, CI 가 같은 검사로 다시 실패해 진단 값이 들어온 실패 메시지가 생길 때까지 두고 이 lane 에서 다루지 않습니다.

## 경계
- 같은 시간에 fix-desktop-10 lane 이 UI crate 의 편집기 겹침 위젯 커서(editor-completion.rs, editor-find-widget.rs, editor_surface.rs 의 커서 블록), markdown 미리보기의 글자 선택, 설정 화면의 남은 배치 차이, toast.rs, command-palette·git-history·git-commit-detail 의 위젯 id 후보를 고칩니다. 이 lane 은 UI crate 를 고치지 않습니다. 원인이 UI crate 에 있으면 고치지 말고 unresolved 에 적습니다.
- 31-B2 의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-15, fix-desktop-9 <묶음>)' 한 줄로 적습니다. 기능표는 제품 결함을 고쳐 근거가 바뀐 행만 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 가운데 남아 있는 것>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). --test-threads 는 4, 8, 16 을 씁니다. 실행이 60초 넘게 출력 없이 멈추면 매달림으로 보고 그 실행만 멈춘 뒤 기록합니다. (2) 같은 검사를 여러 번 돌릴 때 'bash <worktree>/docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> <검사 이름 필터> <횟수> <test-threads>' 한 줄로 실행합니다. (3) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)과 순서·지연을 강제하는 임시 검사를 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. (4) 셸 명령에 파이프를 쓰지 않습니다. 긴 출력은 cargo 가 남긴 파일이나 반복 script 의 로그 파일을 rg 로 읽습니다.

# 이번 묶음 (fix-desktop-9 2/2: remaining)
대상 ID: f9-plugins, f9-json-peek, f9-aux-task-runner, f9-aux-reload-toast, f9-revert-reverted, f9-peek-load, f9-navigation-debt
원인을 확정하지 못한 채 남은 검사와 테스트 부채입니다. 앞 묶음의 QA 를 먼저 읽어, 근원 수정(f9-restore-publish)으로 닫힌 것이 있는지부터 확인합니다.

f9-plugins: settings_plugins_tests::실제_plugins_section은_목록_zip_설치_새로고침_제거와_폴더_경로를_원본대로_처리한다. 수집 실행에서 1회 대기 초과(Zipped Plugin 행과 휴지통 툴팁만 남음). 배제한 가설과 남은 가설(늦은 Reply::Plugins)은 sweep QA 4.6절입니다.
f9-json-peek: json_tests::actual_app의_json_peek는_현재_문서_구조와_키_접기_및_닫힘을_소비한다. application-json-tests.rs:1897 'actual peek hover must display the current JSON diagnostic'. 1회 실패(4-thread 수집과 16-thread 실행). 남은 가설은 한 layer 에 툴팁 하나만 허용되는 규칙입니다(sweep QA 4.7절). 이 검사는 툴팁 시간을 이미 지정하고도 실패했으므로 원인 유형 (사)만으로 설명되지 않습니다.
f9-aux-task-runner: terminal_agent_tests::실제_app_보조창_task_runner는_그_창에_세_출처를_보이고_그_창_포커스_pane_새_터미널로_실행한다. application-terminal-agent-tests.rs:1840 'phase=auxiliary palette'. 남은 가설은 overlay_viewport 선택 경쟁, 또는 첫 보조 창 pass 에서 키가 버려지는 것입니다(sweep QA 4.8절). fix-desktop-8 이 고친 보조 창 검색 검사(늦게 열린 편집기의 첫 포커스가 입력을 가져감)와 같은 원인인지 먼저 봅니다.
f9-aux-reload-toast: commands::tests::실제_app_보조_창_window_reload는_… 가 16-thread 3회 중 2회 실패(866행 부근, 메인 창 toast 가 4초 수명으로 닫힌 것으로 보임). fix-desktop-4 가 팔레트 panic 검사에서 쓴 방법(toaster 를 펼쳐 수명 타이머를 멈춤)과 같은 모양인지 확인하고, 두 창의 toaster 를 각각 다뤄야 하면 그렇게 합니다(overload QA 9절).
f9-revert-reverted: claude_history_tests 의 revert block 검사가 경합 재현에서 application-git-base-tests.rs:149 'phase=reverted' 로 실패한 기록이 있고 원인은 미확인입니다(exit QA 8·9절. fix-desktop-4 가 닫은 것은 'phase=cursor hunk button' 단계뿐). 재현을 다시 시도하고, 재현되지 않으면 확인한 것과 배제한 가설을 적고 deferred 로 둡니다.
f9-peek-load: fix-desktop-4 의 4-thread 실행에서 한 번씩 실패하고 단독으로는 통과한 code_actions 와 context_menu 의 peek 검사(overload QA 6절 실행 기록에서 이름과 메시지를 찾습니다).
f9-navigation-debt: fix-desktop-4 navigation 이 테스트 부채로 남긴 두 가지를 실제 App 검사로 닫습니다(navigation QA 10절). (1) F8 로 다른 파일의 문제로 이동하는 응답(MarkerOpened)의 순서 주입 검사, (2) 사용자가 열기 요청 뒤 실제로 다른 탭으로 옮겨 간 다음 응답이 오는 경우의 동작. (2)는 원본이 그 경우 어떻게 하는지(이동을 적용하는지, 포커스를 빼앗는지) navigation QA 2절의 원본 근거 표로 확인하고, native 가 다르면 제품 결함으로 고칩니다. 새 검사는 application-open-and-go-tests.rs 에 두고, 그 파일의 quiesce_file_observations·acquire_mutation helper 를 씁니다.

할 일: 항목마다 lane 지시의 진단 방법대로 합니다. 먼저 앱 lib 전체를 저우선순위로 4-thread 세 번, 16-thread 두 번 돌려 지금 코드에서 무엇이 실패하는지와 메시지를 다시 모읍니다(lane 지시 '메인 채택 결정'의 제외 대상은 이름만 적음). 새로 보이는 검사가 있으면 같은 방법으로 다루고, 이 묶음 안에 끝내지 못하면 이름·메시지·가설을 unresolved 에 적습니다.

완료 조건: 수집 표(실행별 실패), 항목마다 판정과 근거, 고친 검사 단독 30회 반복 실패 0, 고친 뒤 앱 lib 전체 저우선순위 4-thread 세 번과 16-thread 한 번의 결과. clippy -D warnings(기본 feature 와 --features inspection)와 fmt --check 종료 코드 0, 임시 출력 없음. 제품 결함은 원인 단위로 docs/bug/2026-12-15-native-<주제>.md. 마지막에 20-gates 문서의 31-B2 절 끝에 갱신 줄(모은 검사 수, 고친 수, 남은 것)을 적습니다.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-remaining.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "remaining" 입니다.
````

## 3단계: review:fix-desktop-9 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-9" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 의 기준 커밋 92b996c3 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 diff 92b996c3 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-9)의 범위
2026-12-14~15 의 fix-desktop-flaky, fix-desktop-4, fix-desktop-8 lane 이 남긴 흔들리는 앱 검사의 세 번째 차수입니다. 앞 lane 들은 CI 와 로컬 부하 실행에서 흔들린 검사 스무 개 남짓을 결정적 재현 뒤 고쳤고, 같은 코드의 CI 는 세 번 가운데 한 번 통과했습니다. 이 lane 은 남은 경합의 근원 하나(제품 코드)를 닫고, 같은 모양으로 노출된 검사와 원인을 확정하지 못한 검사를 다룹니다. 출발점은 docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md(1·3·4·10·11절), 2026-12-14-native-lane-fix-desktop-4-overload.md(4·5·9·10절), -navigation.md(10·11절), -exit.md(8·9절)와 docs/bug/2026-12-14-native-app-test-flake-*.md, 2026-12-15-native-app-test-flake-*.md 입니다. 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

## 진단 방법 (앞 lane 들과 같음)
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 단언하다가) 실패했는지 적습니다.
2. 그 상태가 만들어지는 제품 경로를 따라가 가설을 세우고, 순서나 지연을 강제하는 임시 검사·주입으로 실패를 결정적으로 재현합니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
3. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꿉니다.
4. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정.
5. 원인을 찾지 못한 항목은 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다. 주입으로 재현한 가설과 실패 실행에서 실측한 원인을 구분해 적습니다.
6. 지금까지 확인된 원인 유형: (가) 대화상자나 팝업이 퇴장하는 동안의 누름이 버려짐, (나) helper 가 상태를 꺼낸 뒤 그리지 않고 단언, (다) 다시 요청한 비동기 결과가 오기 전에 입력, (라) 이미 참인 조건을 기다린 뒤 다음 입력, (마) 낡은 관찰이나 낡은 스냅샷이 뒤늦게 적용됨(store 에만 쓴 metadata 를 늦은 재검사 관찰이 되돌림 포함), (바) 상태에 따라 앞쪽 위젯 수가 바뀌어 뒤 위젯의 egui id 가 이동함, (사) egui 시간이 프레임마다 1/60초만 흘러 시간에 기대는 동작(툴팁 지연, 두 번 누름 간격, toast 수명)이 프레임 수에 묶임, (아) 프레임을 멈춘 동안 도착한 응답이 mutation 잠금을 쥠.

## 메인 채택 결정
- minimap 의 TextMate 줄당 시간 제한과 내장 TS 서비스의 과부하 지연(typescript_tests, editor_typescript 작업 스레드)은 원본과 같은 동작이거나 극단 부하에서만 생기므로 이 lane 에서 고치지 않습니다. 반복 실행에서 실패하면 이름만 적습니다.
- pane 분할선 끌기(shell_layout_tests)는 로컬에서 재현되지 않아, CI 가 같은 검사로 다시 실패해 진단 값이 들어온 실패 메시지가 생길 때까지 두고 이 lane 에서 다루지 않습니다.

## 경계
- 같은 시간에 fix-desktop-10 lane 이 UI crate 의 편집기 겹침 위젯 커서(editor-completion.rs, editor-find-widget.rs, editor_surface.rs 의 커서 블록), markdown 미리보기의 글자 선택, 설정 화면의 남은 배치 차이, toast.rs, command-palette·git-history·git-commit-detail 의 위젯 id 후보를 고칩니다. 이 lane 은 UI crate 를 고치지 않습니다. 원인이 UI crate 에 있으면 고치지 말고 unresolved 에 적습니다.
- 31-B2 의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-15, fix-desktop-9 <묶음>)' 한 줄로 적습니다. 기능표는 제품 결함을 고쳐 근거가 바뀐 행만 고칩니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:fix-desktop-9 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-9" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 (브랜치 lane/fix-desktop-9) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 만 씁니다.
- 다른 lane(fix-desktop-10)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-9)의 범위
2026-12-14~15 의 fix-desktop-flaky, fix-desktop-4, fix-desktop-8 lane 이 남긴 흔들리는 앱 검사의 세 번째 차수입니다. 앞 lane 들은 CI 와 로컬 부하 실행에서 흔들린 검사 스무 개 남짓을 결정적 재현 뒤 고쳤고, 같은 코드의 CI 는 세 번 가운데 한 번 통과했습니다. 이 lane 은 남은 경합의 근원 하나(제품 코드)를 닫고, 같은 모양으로 노출된 검사와 원인을 확정하지 못한 검사를 다룹니다. 출발점은 docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md(1·3·4·10·11절), 2026-12-14-native-lane-fix-desktop-4-overload.md(4·5·9·10절), -navigation.md(10·11절), -exit.md(8·9절)와 docs/bug/2026-12-14-native-app-test-flake-*.md, 2026-12-15-native-app-test-flake-*.md 입니다. 먼저 읽습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시가 가리키는 QA 절을 읽습니다. 공통 배경의 '검사 원칙'과 '규칙'은 그대로 적용하고, 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

## 진단 방법 (앞 lane 들과 같음)
1. 실패 지점의 코드를 읽어 무엇을 기다리다가(또는 단언하다가) 실패했는지 적습니다.
2. 그 상태가 만들어지는 제품 경로를 따라가 가설을 세우고, 순서나 지연을 강제하는 임시 검사·주입으로 실패를 결정적으로 재현합니다. 부하를 걸어 가끔 실패하는 것만으로 원인을 확정하지 않습니다.
3. 원인을 제품 결함과 검사 결함으로 나눕니다. 제품 결함이면 결정적 재현 검사를 먼저 실패시키고 제품 코드를 고칩니다. 검사 결함이면 대기 조건을 단언할 상태 자체로 바꿉니다.
4. 금지: deadline 늘리기, 재시도, sleep 으로 맞추기, #[ignore], 단언 삭제와 약화, test-threads 낮추기, 게이트 script 와 CI yml 수정.
5. 원인을 찾지 못한 항목은 fixed 로 적지 않습니다. partial 이나 deferred 로 적고 확인한 것, 배제한 가설, 다음에 볼 곳을 remaining 에 적습니다. 주입으로 재현한 가설과 실패 실행에서 실측한 원인을 구분해 적습니다.
6. 지금까지 확인된 원인 유형: (가) 대화상자나 팝업이 퇴장하는 동안의 누름이 버려짐, (나) helper 가 상태를 꺼낸 뒤 그리지 않고 단언, (다) 다시 요청한 비동기 결과가 오기 전에 입력, (라) 이미 참인 조건을 기다린 뒤 다음 입력, (마) 낡은 관찰이나 낡은 스냅샷이 뒤늦게 적용됨(store 에만 쓴 metadata 를 늦은 재검사 관찰이 되돌림 포함), (바) 상태에 따라 앞쪽 위젯 수가 바뀌어 뒤 위젯의 egui id 가 이동함, (사) egui 시간이 프레임마다 1/60초만 흘러 시간에 기대는 동작(툴팁 지연, 두 번 누름 간격, toast 수명)이 프레임 수에 묶임, (아) 프레임을 멈춘 동안 도착한 응답이 mutation 잠금을 쥠.

## 메인 채택 결정
- minimap 의 TextMate 줄당 시간 제한과 내장 TS 서비스의 과부하 지연(typescript_tests, editor_typescript 작업 스레드)은 원본과 같은 동작이거나 극단 부하에서만 생기므로 이 lane 에서 고치지 않습니다. 반복 실행에서 실패하면 이름만 적습니다.
- pane 분할선 끌기(shell_layout_tests)는 로컬에서 재현되지 않아, CI 가 같은 검사로 다시 실패해 진단 값이 들어온 실패 메시지가 생길 때까지 두고 이 lane 에서 다루지 않습니다.

## 경계
- 같은 시간에 fix-desktop-10 lane 이 UI crate 의 편집기 겹침 위젯 커서(editor-completion.rs, editor-find-widget.rs, editor_surface.rs 의 커서 블록), markdown 미리보기의 글자 선택, 설정 화면의 남은 배치 차이, toast.rs, command-palette·git-history·git-commit-detail 의 위젯 id 후보를 고칩니다. 이 lane 은 UI crate 를 고치지 않습니다. 원인이 UI crate 에 있으면 고치지 말고 unresolved 에 적습니다.
- 31-B2 의 상태는 docs/handoff/native-completion/20-gates-31-33.md 의 31-B2 절 끝에 '갱신(2026-12-15, fix-desktop-9 <묶음>)' 한 줄로 적습니다. 기능표는 제품 결함을 고쳐 근거가 바뀐 행만 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-9 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 재현과 확인을 위해 다음을 해도 됩니다. (1) 앱 lib 전체를 'taskpolicy -b cargo test --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 가운데 남아 있는 것>' 한 줄로 실행합니다(이름 필터와 test-threads=2 제한의 예외). --test-threads 는 4, 8, 16 을 씁니다. 실행이 60초 넘게 출력 없이 멈추면 매달림으로 보고 그 실행만 멈춘 뒤 기록합니다. (2) 같은 검사를 여러 번 돌릴 때 'bash <worktree>/docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <lane target> <검사 이름 필터> <횟수> <test-threads>' 한 줄로 실행합니다. (3) 실패 지점 앞에 값을 찍는 임시 출력(eprintln)과 순서·지연을 강제하는 임시 검사를 넣어 진단하되 묶음을 끝내기 전에 모두 지웁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. (4) 셸 명령에 파이프를 쓰지 않습니다. 긴 출력은 cargo 가 남긴 파일이나 반복 script 의 로그 파일을 rg 로 읽습니다.

# 수정 (fix-desktop-9 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-9/docs/handoff/native-completion/11-remaining-editor-preview.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
