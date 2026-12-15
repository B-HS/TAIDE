# lane fix-desktop-13 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-13.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-13.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `59b4f4c8`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13`(브랜치 `lane/fix-desktop-13`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-13:buttons (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-13" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 (브랜치 lane/fix-desktop-13) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-14, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-13)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 정렬 버그 두 건입니다(user-8 버튼 안 내용의 정렬, user-11 안내 화면이 가운데가 아님)과 버튼 아이콘 색 한 건(user-14). 두 번째 건의 사용자 문장: "이런게 계쏙나오네 align 제대로 안맞춰 ?"(바이너리 파일을 열었을 때의 안내가 영역 위쪽에 붙어 있는 캡처와 함께). 같은 종류가 계속 나온다는 지적이므로 한 곳씩이 아니라 종류 전체를 훑어 닫아야 합니다. 아래는 첫 번째 건의 배경입니다.
사용자가 2026-12-15 에 병합된 개발 빌드의 Welcome 화면을 캡처해 알려 준 화면 버그입니다(user-8). 사용자 문장: "이런 자잘한 button align 문제도 좀 잘 해결해두고". 캡처에서는 Welcome 의 버튼 세 개(Open Folder, Open File, New Terminal) 안의 아이콘과 글자가 버튼의 세로 가운데가 아니라 위쪽에 붙어 있고, 채워진 Open Folder 버튼이 옆의 테두리 버튼과 1px 어긋나 보입니다. 메인이 같은 빌드의 창 캡처에서 잰 값은 버튼 사각형 높이 약 36 에 글자 중심이 버튼 중심보다 약 8px 위입니다. Welcome 화면은 2026-12-14 의 fix-desktop-6 lane 이 가운데 배치·간격·제목 글꼴을 고친 곳이고(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md, docs/bug/2026-12-14-native-welcome-not-centered.md), 그때 버튼 안쪽 내용의 세로 위치는 단언하지 않았습니다.

사용자의 말은 이 한 곳이 아니라 '이런 종류'를 가리키므로, 이 lane 은 Welcome 버튼을 고치고 같은 종류의 어긋남(버튼 안 내용의 세로·가로 위치, 같은 줄에 놓인 버튼들의 높이와 위끝, 아이콘과 글자의 간격)을 UI 전체에서 찾아 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

원본 TS(src/ 의 컴포넌트와 CSS)에서 수치를 먼저 확인합니다. 원본 공용 버튼은 src/shared/ui/button.tsx 입니다: 기본 'inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium', 크기 default 'h-9 px-4 py-2 has-[>svg]:px-3', xs 'h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5'(아이콘 size-3), sm 'h-8 gap-1.5 px-3 has-[>svg]:px-2.5', lg 'h-10 px-6 has-[>svg]:px-4', icon 'size-9', icon-xs 'size-6', icon-sm 'size-8', icon-lg 'size-10', 아이콘 기본 size-4. variant(default, outline, ghost, secondary, destructive, link)는 색과 테두리만 다르고 상자 크기는 같습니다(outline 의 1px 테두리가 상자 안쪽인지 바깥쪽인지 확인). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- 같은 시간에 fix-desktop-12 lane 이 UI crate 의 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯 바꾸기 버튼의 활성 조건, 설정의 공용 small 글자 줄 높이, toast 닫기 버튼의 판정 영역을 고칩니다. 이 lane 은 shell.rs 의 Welcome 에서 버튼을 그리는 부분만 고치고 스크롤 영역은 건드리지 않습니다. 찾기 위젯과 toast 닫기 버튼, 설정의 small 글자 함수는 fix-desktop-12 가 고치므로 이 lane 은 어긋남을 찾아도 고치지 말고 표에만 적습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개)와 settings-sections-view.rs 의 Plugins section 을 고칩니다. 이 lane 은 그 검사 파일과 Plugins section 을 고치지 않습니다. 기존 실제 App 검사가 이 lane 의 배치 변경 때문에 기대값을 바꿔야 하면 원본 수치를 근거로 그 줄만 고치고 QA 에 표로 적습니다.
- fix-desktop-14 lane 이 shell.rs 의 slot·pane 분할선(크기 조절 커서)과 slot 헤더 끌기(새 기능), project-drag.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행).

# 이번 묶음 (fix-desktop-13 1/2: buttons)
대상 ID: user-8, user-14, b13-button-audit
user-8: Welcome 의 버튼 안 내용이 세로 가운데가 아닙니다.
위치는 native/taide-native-ui/src/shell.rs 의 welcome_column(2519행 부근, 버튼은 "app.openFolder" 키 부근)과 그 함수가 쓰는 버튼 그리기 helper 입니다. 원본은 src/features/welcome/welcome-screen.tsx 55~67행의 Button(default 크기, 첫째는 variant default, 나머지는 outline, 아이콘과 글자)입니다. 원본 수치로 기대 위치를 계산합니다: 상자 높이 36, 아이콘 16×16 과 글자 줄(text-sm 의 줄 높이)이 상자 세로 가운데, 왼쪽 여백은 아이콘이 있으므로 12, 아이콘과 글자 사이 8, 세 버튼의 위끝과 높이가 같음(variant 와 무관). 하네스에서 세 버튼 각각의 상자 사각형, 아이콘 사각형, 글자 사각형을 재어 실패하는 검사를 먼저 씁니다(글자와 아이콘의 세로 중심 = 상자 세로 중심, 허용 오차는 픽셀 맞춤 범위인 0.5 이하, 세 버튼의 위끝과 높이가 같음, 좌우 여백과 간격). 배율 1 과 2 에서 모두 단언합니다. 그 뒤 고칩니다. 비활성 상태(프로젝트가 없을 때의 Open File, New Terminal)도 같은 위치여야 합니다.

b13-button-audit: 같은 종류의 어긋남을 UI 전체에서 찾아 고칩니다.
1. UI crate 에서 버튼을 그리는 방식을 모두 찾습니다(rg 로 egui::Button, add_sized, allocate_exact_size 뒤 painter 로 글자를 그리는 직접 구현, 공용 helper). helper 마다 '상자 크기를 어떻게 정하고 내용을 어디에 놓는가'를 표로 적고, 원본의 어느 Button 크기·variant 에 대응하는지 적습니다. 2026-12-13 에 같은 계열의 결함이 있었습니다(docs/bug/2026-12-13-native-add-sized-centered-text.md, 2026-12-13-native-icon-button-frame.md). 먼저 읽습니다.
2. 화면을 훑는 검사를 만듭니다. 검사 하네스가 주는 접근성 노드 트리에서 역할이 버튼인 노드를 모두 찾아(설정 검사가 Switch 노드를 순회하는 방식과 같음), 버튼마다 상자 사각형 안에 그려진 글자와 아이콘의 세로 중심이 상자 세로 중심과 같은지(허용 0.5), 같은 가로줄에 나란히 놓인 버튼들의 위끝과 높이가 같은지를 단언합니다. 이 검사를 주요 표면에 돌립니다: Welcome(프로젝트 0개와 탭), 설정의 모든 section, 대화상자(닫기 확인, 프로젝트 표시·그룹, 삭제 확인, VSIX 가져오기, 충돌 해결, 경로로 열기), 탐색기와 검색 패널의 도구 줄, Git 패널(커밋, 스테이징, 브랜치), 명령 팔레트, 탭 막대와 slot 헤더, 상태바, 터미널 탭의 실패·재시작 화면, 미리보기의 도구 줄, 테마 편집기와 키 바인딩 편집기, toast 의 동작 버튼. 원본에서 일부러 가운데가 아닌 버튼(왼쪽 정렬 목록 항목 등)은 가로 위치 단언에서 빼고 그 근거(원본 클래스)를 표에 적습니다. 세로 가운데는 원본 버튼이 모두 items-center 이므로 예외를 두지 않습니다(원본이 다르면 그 근거를 적음).
3. 훑기 검사가 실패한 곳마다 원본 수치를 확인해 판정하고 고칩니다. 같은 helper 가 원인이면 helper 를 고쳐 한 번에 닫고, 고친 helper 를 쓰는 다른 화면의 기존 배치 검사가 원본 수치로 통과하는지 확인합니다(기대값을 바꿔야 하는 검사는 원본 수치를 근거로 표로 적음). lane 지시 '경계'의 fix-desktop-12 담당(찾기 위젯, toast 닫기, 설정 small 글자)과 fix-desktop-11 담당(설정 Plugins section)은 표에만 적습니다.
4. 버튼 말고도 같은 훑기에서 드러나는 한 줄 안의 세로 어긋남(아이콘과 글자가 같은 줄에서 중심이 다른 행: 탐색기 행, 탭, 메뉴 항목, 상태바 항목)은 후보 표로 적고, 원본 수치로 결함이 분명하고 수정이 그 helper 안에서 끝나는 것만 고칩니다. 나머지는 후보로 남깁니다.

완료 조건: 원본 Button 수치 표, native 버튼 helper 표, 훑기 검사가 돈 표면 목록과 표면별 버튼 수, 실패 → 통과 기록(Welcome 세 버튼은 수정 전 실패를 반드시 실행으로 확인), 고친 곳과 남긴 후보의 표, 고치기 전후 통과 수. UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco. 이 두 가지는 worktree 에 node_modules 가 없어 실행하지 못함), 앱 cargo check --quiet --all-targets, 앱 lib 의 welcome·shell·settings·dialog·git·palette 필터(-- --test-threads=2)와 string_audit, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. docs/bug/2026-12-15-native-button-content-alignment.md 를 씁니다(증상, 재현, 원인, 해결, 검증, 남은 위험). 기능표는 근거가 바뀐 행만 고칩니다.
고치는 파일: native/taide-native-ui/src/shell.rs 의 Welcome 버튼과 UI crate 의 버튼 helper, 훑기 검사에서 결함으로 판정한 화면의 파일과 그 검사.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md(사용자 실기 항목에 Welcome 버튼과 고친 화면의 버튼을 적음)

user-14: 설정 Plugins section 의 "Open Plugins Folder" 버튼에서 폴더 아이콘이 검은색으로 보입니다(글자는 밝은 색). 사용자 문장: "얘는 왜 검은색 아이콘이고". 원본 아이콘은 lucide 의 SVG 라 글자색(currentColor)을 따릅니다. 원인(아이콘 텍스처에 tint 를 주지 않음, 다른 색 토큰을 씀 등)을 찾아 고치고, 위 훑기 검사에 '버튼 안 아이콘의 색 = 그 버튼 글자의 색(원본이 아이콘에 따로 색을 준 곳은 그 근거와 함께 예외)'을 더해 모든 버튼에서 확인합니다. 비활성·hover 상태의 색도 글자와 같이 바뀌어야 합니다. 이 항목에 한해 settings-sections-view.rs 의 Plugins section 에서 버튼을 그리는 줄을 고쳐도 됩니다(fix-desktop-11 은 같은 section 의 휴지통 버튼 id 문제만 다룹니다). 수정 전 실패를 실행으로 확인합니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "buttons" 입니다.
````

## 2단계: impl:fix-desktop-13:empty-states (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-13" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 (브랜치 lane/fix-desktop-13) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-14, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-13)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 정렬 버그 두 건입니다(user-8 버튼 안 내용의 정렬, user-11 안내 화면이 가운데가 아님)과 버튼 아이콘 색 한 건(user-14). 두 번째 건의 사용자 문장: "이런게 계쏙나오네 align 제대로 안맞춰 ?"(바이너리 파일을 열었을 때의 안내가 영역 위쪽에 붙어 있는 캡처와 함께). 같은 종류가 계속 나온다는 지적이므로 한 곳씩이 아니라 종류 전체를 훑어 닫아야 합니다. 아래는 첫 번째 건의 배경입니다.
사용자가 2026-12-15 에 병합된 개발 빌드의 Welcome 화면을 캡처해 알려 준 화면 버그입니다(user-8). 사용자 문장: "이런 자잘한 button align 문제도 좀 잘 해결해두고". 캡처에서는 Welcome 의 버튼 세 개(Open Folder, Open File, New Terminal) 안의 아이콘과 글자가 버튼의 세로 가운데가 아니라 위쪽에 붙어 있고, 채워진 Open Folder 버튼이 옆의 테두리 버튼과 1px 어긋나 보입니다. 메인이 같은 빌드의 창 캡처에서 잰 값은 버튼 사각형 높이 약 36 에 글자 중심이 버튼 중심보다 약 8px 위입니다. Welcome 화면은 2026-12-14 의 fix-desktop-6 lane 이 가운데 배치·간격·제목 글꼴을 고친 곳이고(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md, docs/bug/2026-12-14-native-welcome-not-centered.md), 그때 버튼 안쪽 내용의 세로 위치는 단언하지 않았습니다.

사용자의 말은 이 한 곳이 아니라 '이런 종류'를 가리키므로, 이 lane 은 Welcome 버튼을 고치고 같은 종류의 어긋남(버튼 안 내용의 세로·가로 위치, 같은 줄에 놓인 버튼들의 높이와 위끝, 아이콘과 글자의 간격)을 UI 전체에서 찾아 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

원본 TS(src/ 의 컴포넌트와 CSS)에서 수치를 먼저 확인합니다. 원본 공용 버튼은 src/shared/ui/button.tsx 입니다: 기본 'inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium', 크기 default 'h-9 px-4 py-2 has-[>svg]:px-3', xs 'h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5'(아이콘 size-3), sm 'h-8 gap-1.5 px-3 has-[>svg]:px-2.5', lg 'h-10 px-6 has-[>svg]:px-4', icon 'size-9', icon-xs 'size-6', icon-sm 'size-8', icon-lg 'size-10', 아이콘 기본 size-4. variant(default, outline, ghost, secondary, destructive, link)는 색과 테두리만 다르고 상자 크기는 같습니다(outline 의 1px 테두리가 상자 안쪽인지 바깥쪽인지 확인). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- 같은 시간에 fix-desktop-12 lane 이 UI crate 의 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯 바꾸기 버튼의 활성 조건, 설정의 공용 small 글자 줄 높이, toast 닫기 버튼의 판정 영역을 고칩니다. 이 lane 은 shell.rs 의 Welcome 에서 버튼을 그리는 부분만 고치고 스크롤 영역은 건드리지 않습니다. 찾기 위젯과 toast 닫기 버튼, 설정의 small 글자 함수는 fix-desktop-12 가 고치므로 이 lane 은 어긋남을 찾아도 고치지 말고 표에만 적습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개)와 settings-sections-view.rs 의 Plugins section 을 고칩니다. 이 lane 은 그 검사 파일과 Plugins section 을 고치지 않습니다. 기존 실제 App 검사가 이 lane 의 배치 변경 때문에 기대값을 바꿔야 하면 원본 수치를 근거로 그 줄만 고치고 QA 에 표로 적습니다.
- fix-desktop-14 lane 이 shell.rs 의 slot·pane 분할선(크기 조절 커서)과 slot 헤더 끌기(새 기능), project-drag.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행).

# 이번 묶음 (fix-desktop-13 2/2: empty-states)
대상 ID: user-11, e13-centered-state-audit
user-11: 편집기로 열 수 없는 파일(바이너리이거나 너무 큼)을 열었을 때의 안내가 영역의 세로 가운데가 아니라 위쪽에 붙어 있습니다.

사용자 캡처: 탭 줄 바로 아래에 "This file cannot be opened in the editor", "It is binary or too large", [Open Externally] 버튼이 가로로는 가운데지만 세로로는 맨 위에 있습니다.
원본: src/widgets/editor-pane/editor-pane.tsx 398~411행. 바깥이 "bg-editor-background text-app-sidebar-icon-default flex h-full w-full flex-col items-center justify-center gap-2 text-sm" 이고, 둘째 줄은 "text-xs opacity-70", 버튼은 Button variant outline size xs 입니다. 곧 세 요소가 영역의 가로·세로 가운데에 8px 간격으로 놓입니다.
native: native/taide-native-app/src/file-loading.rs("editor.cannotOpen" 키를 그리는 곳, 18행 부근).

e13-centered-state-audit: 같은 종류(영역 가운데에 놓여야 하는 안내·빈 상태·오류·적재 중 화면이 위쪽이나 왼쪽에 붙음)를 전부 찾아 고칩니다. 2026-12-14 의 fix-desktop-6 lane 은 Welcome 을 고치면서 "같은 원인의 다른 빈 상태 화면 후보는 확인한 범위에서 없었다"고 적었지만(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md 8절) 이 화면이 빠져 있었습니다. 이번에는 원본에서 출발해 빠짐없이 찾습니다.
1. 원본 목록: src/ 에서 영역 전체를 차지하며 내용을 가운데에 놓는 화면을 rg 로 모두 찾습니다(h-full 이나 flex-1 과 items-center·justify-center 가 함께 있는 곳, my-auto·m-auto·place-items-center·grid place-content-center 포함). 2026-12-15 에 메인이 한 번 찾은 파일은 다음과 같고 이것이 전부라는 보장은 없습니다: widgets/editor-pane/editor-pane.tsx(2곳), widgets/editor-area/pane-node-view.tsx(2곳), widgets/search-editor/search-editor-pane.tsx(3곳), features/search/search-panel.tsx(3곳), widgets/terminal-pane/terminal-session.tsx(2곳), widgets/git-panel/git-panel-container.tsx, widgets/explorer/explorer-panel.tsx, widgets/diff-pane/diff-pane.tsx, widgets/commit-file-diff/commit-file-diff.tsx, widgets/app-file-pane/app-file-pane.tsx, features/problems/problems-panel.tsx, features/preview/video-preview.tsx·unsupported-preview.tsx·preview-status.tsx·audio-preview.tsx, features/outline/outline-panel.tsx, shared/ui 의 오류 경계 fallback. 화면마다 원본 클래스(정렬, 간격, 글자 크기, 색 토큰, 버튼 크기)를 표로 적습니다.
2. native 대응: 표의 화면마다 native 에서 그리는 곳을 찾아(카탈로그 키로 rg) 하네스로 내용 묶음의 사각형을 재고, 영역의 가로·세로 가운데와 비교해 같은 표에 적습니다. 영역 크기를 넓은 것과 좁은 것 두 가지로 잽니다.
3. 어긋난 곳마다 실패 검사를 먼저 쓰고(내용 묶음의 가로·세로 중심 = 영역 중심, 요소 사이 간격, 글자 크기) 고칩니다. 같은 모양이 여러 곳이면 공용 helper 하나(영역 가운데에 세로로 쌓는 안내 묶음)로 모아 한 번에 닫습니다. 원본이 일부러 위쪽이나 왼쪽에 두는 화면은 그 근거(원본 클래스)를 적고 refuted 로 둡니다.
4. 실제 App 경로 검사: 바이너리 파일을 연 탭에서 안내 묶음이 영역 가운데에 그려지고 Open Externally 버튼 누름이 기존처럼 동작함을 단언합니다. 표에서 고친 다른 화면도 실제 App 경로에 닿는지 기존 검사로 확인하고, 위치에 기대던 기존 검사는 원본 수치를 근거로 고칩니다.
5. 앞 묶음(buttons)의 버튼 훑기 검사가 이 화면들의 버튼에도 돌게 표면 목록에 넣습니다.

완료 조건: 원본 대 native 표(화면, 원본 클래스, native 위치, 측정값, 판정), 실패 검사 → 통과 기록(user-11 은 수정 전 실패를 반드시 실행으로 확인), 고치기 전후 통과 수. UI crate cargo check --quiet --all-targets --features native-host,inspection 와 UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets, 앱 lib 의 file_loading·preview·terminal·git·search·problems·outline 필터(-- --test-threads=2)와 string_audit, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. docs/bug/2026-12-15-native-centered-states-top-aligned.md 를 씁니다. 기능표는 근거가 바뀐 행만 고칩니다.
고치는 파일: native/taide-native-app/src/file-loading.rs 와 표에서 결함으로 판정한 화면을 그리는 파일(앱과 UI crate), 그 검사. fix-desktop-11 이 고치는 흔들리는 실제 App 검사 파일에는 새 검사를 더하지 않습니다.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-empty-states.md(사용자 실기 항목에 바이너리 파일 안내와 고친 화면을 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "empty-states" 입니다.
````

## 3단계: review:fix-desktop-13 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-13" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 의 기준 커밋 59b4f4c8 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 diff 59b4f4c8 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/30-pending-permissions.md.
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

# 이 lane(fix-desktop-13)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 정렬 버그 두 건입니다(user-8 버튼 안 내용의 정렬, user-11 안내 화면이 가운데가 아님)과 버튼 아이콘 색 한 건(user-14). 두 번째 건의 사용자 문장: "이런게 계쏙나오네 align 제대로 안맞춰 ?"(바이너리 파일을 열었을 때의 안내가 영역 위쪽에 붙어 있는 캡처와 함께). 같은 종류가 계속 나온다는 지적이므로 한 곳씩이 아니라 종류 전체를 훑어 닫아야 합니다. 아래는 첫 번째 건의 배경입니다.
사용자가 2026-12-15 에 병합된 개발 빌드의 Welcome 화면을 캡처해 알려 준 화면 버그입니다(user-8). 사용자 문장: "이런 자잘한 button align 문제도 좀 잘 해결해두고". 캡처에서는 Welcome 의 버튼 세 개(Open Folder, Open File, New Terminal) 안의 아이콘과 글자가 버튼의 세로 가운데가 아니라 위쪽에 붙어 있고, 채워진 Open Folder 버튼이 옆의 테두리 버튼과 1px 어긋나 보입니다. 메인이 같은 빌드의 창 캡처에서 잰 값은 버튼 사각형 높이 약 36 에 글자 중심이 버튼 중심보다 약 8px 위입니다. Welcome 화면은 2026-12-14 의 fix-desktop-6 lane 이 가운데 배치·간격·제목 글꼴을 고친 곳이고(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md, docs/bug/2026-12-14-native-welcome-not-centered.md), 그때 버튼 안쪽 내용의 세로 위치는 단언하지 않았습니다.

사용자의 말은 이 한 곳이 아니라 '이런 종류'를 가리키므로, 이 lane 은 Welcome 버튼을 고치고 같은 종류의 어긋남(버튼 안 내용의 세로·가로 위치, 같은 줄에 놓인 버튼들의 높이와 위끝, 아이콘과 글자의 간격)을 UI 전체에서 찾아 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

원본 TS(src/ 의 컴포넌트와 CSS)에서 수치를 먼저 확인합니다. 원본 공용 버튼은 src/shared/ui/button.tsx 입니다: 기본 'inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium', 크기 default 'h-9 px-4 py-2 has-[>svg]:px-3', xs 'h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5'(아이콘 size-3), sm 'h-8 gap-1.5 px-3 has-[>svg]:px-2.5', lg 'h-10 px-6 has-[>svg]:px-4', icon 'size-9', icon-xs 'size-6', icon-sm 'size-8', icon-lg 'size-10', 아이콘 기본 size-4. variant(default, outline, ghost, secondary, destructive, link)는 색과 테두리만 다르고 상자 크기는 같습니다(outline 의 1px 테두리가 상자 안쪽인지 바깥쪽인지 확인). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- 같은 시간에 fix-desktop-12 lane 이 UI crate 의 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯 바꾸기 버튼의 활성 조건, 설정의 공용 small 글자 줄 높이, toast 닫기 버튼의 판정 영역을 고칩니다. 이 lane 은 shell.rs 의 Welcome 에서 버튼을 그리는 부분만 고치고 스크롤 영역은 건드리지 않습니다. 찾기 위젯과 toast 닫기 버튼, 설정의 small 글자 함수는 fix-desktop-12 가 고치므로 이 lane 은 어긋남을 찾아도 고치지 말고 표에만 적습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개)와 settings-sections-view.rs 의 Plugins section 을 고칩니다. 이 lane 은 그 검사 파일과 Plugins section 을 고치지 않습니다. 기존 실제 App 검사가 이 lane 의 배치 변경 때문에 기대값을 바꿔야 하면 원본 수치를 근거로 그 줄만 고치고 QA 에 표로 적습니다.
- fix-desktop-14 lane 이 shell.rs 의 slot·pane 분할선(크기 조절 커서)과 slot 헤더 끌기(새 기능), project-drag.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:fix-desktop-13 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-13" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 (브랜치 lane/fix-desktop-13) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-14, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/HANDOFF.md 는 읽지 않습니다.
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

# 이 lane(fix-desktop-13)의 범위
사용자가 2026-12-15 에 병합된 개발 빌드를 직접 써 보며 알려 준 정렬 버그 두 건입니다(user-8 버튼 안 내용의 정렬, user-11 안내 화면이 가운데가 아님)과 버튼 아이콘 색 한 건(user-14). 두 번째 건의 사용자 문장: "이런게 계쏙나오네 align 제대로 안맞춰 ?"(바이너리 파일을 열었을 때의 안내가 영역 위쪽에 붙어 있는 캡처와 함께). 같은 종류가 계속 나온다는 지적이므로 한 곳씩이 아니라 종류 전체를 훑어 닫아야 합니다. 아래는 첫 번째 건의 배경입니다.
사용자가 2026-12-15 에 병합된 개발 빌드의 Welcome 화면을 캡처해 알려 준 화면 버그입니다(user-8). 사용자 문장: "이런 자잘한 button align 문제도 좀 잘 해결해두고". 캡처에서는 Welcome 의 버튼 세 개(Open Folder, Open File, New Terminal) 안의 아이콘과 글자가 버튼의 세로 가운데가 아니라 위쪽에 붙어 있고, 채워진 Open Folder 버튼이 옆의 테두리 버튼과 1px 어긋나 보입니다. 메인이 같은 빌드의 창 캡처에서 잰 값은 버튼 사각형 높이 약 36 에 글자 중심이 버튼 중심보다 약 8px 위입니다. Welcome 화면은 2026-12-14 의 fix-desktop-6 lane 이 가운데 배치·간격·제목 글꼴을 고친 곳이고(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md, docs/bug/2026-12-14-native-welcome-not-centered.md), 그때 버튼 안쪽 내용의 세로 위치는 단언하지 않았습니다.

사용자의 말은 이 한 곳이 아니라 '이런 종류'를 가리키므로, 이 lane 은 Welcome 버튼을 고치고 같은 종류의 어긋남(버튼 안 내용의 세로·가로 위치, 같은 줄에 놓인 버튼들의 높이와 위끝, 아이콘과 글자의 간격)을 UI 전체에서 찾아 고칩니다. 검토 finding 전문 파일이 없으므로 묶음 지시에 증상과 단서를 적었습니다. 공통 배경의 'finding 하나를 다루는 순서'와 검사 원칙은 그대로 적용합니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 묶음 지시를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨).

원본 TS(src/ 의 컴포넌트와 CSS)에서 수치를 먼저 확인합니다. 원본 공용 버튼은 src/shared/ui/button.tsx 입니다: 기본 'inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium', 크기 default 'h-9 px-4 py-2 has-[>svg]:px-3', xs 'h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5'(아이콘 size-3), sm 'h-8 gap-1.5 px-3 has-[>svg]:px-2.5', lg 'h-10 px-6 has-[>svg]:px-4', icon 'size-9', icon-xs 'size-6', icon-sm 'size-8', icon-lg 'size-10', 아이콘 기본 size-4. variant(default, outline, ghost, secondary, destructive, link)는 색과 테두리만 다르고 상자 크기는 같습니다(outline 의 1px 테두리가 상자 안쪽인지 바깥쪽인지 확인). GUI 는 실행하지 않습니다. 메인이 병합 뒤 앱을 띄워 창 캡처로 확인합니다.

## 경계
- 같은 시간에 fix-desktop-12 lane 이 UI crate 의 스크롤 막대 공용 규칙(Welcome 의 스크롤 영역 포함), 편집기 겹침 위젯 안쪽 커서, 찾기 위젯 바꾸기 버튼의 활성 조건, 설정의 공용 small 글자 줄 높이, toast 닫기 버튼의 판정 영역을 고칩니다. 이 lane 은 shell.rs 의 Welcome 에서 버튼을 그리는 부분만 고치고 스크롤 영역은 건드리지 않습니다. 찾기 위젯과 toast 닫기 버튼, 설정의 small 글자 함수는 fix-desktop-12 가 고치므로 이 lane 은 어긋남을 찾아도 고치지 말고 표에만 적습니다.
- (다음 차수로 미룬) fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사(application-*-tests.rs 여러 개)와 settings-sections-view.rs 의 Plugins section 을 고칩니다. 이 lane 은 그 검사 파일과 Plugins section 을 고치지 않습니다. 기존 실제 App 검사가 이 lane 의 배치 변경 때문에 기대값을 바꿔야 하면 원본 수치를 근거로 그 줄만 고치고 QA 에 표로 적습니다.
- fix-desktop-14 lane 이 shell.rs 의 slot·pane 분할선(크기 조절 커서)과 slot 헤더 끌기(새 기능), project-drag.rs 를 고칩니다. 이 lane 은 그 부분을 건드리지 않습니다.
- fix-desktop-15 lane 이 단축키 정의·판정·dispatch(keymap.rs, keymap-defaults.json, keybinding-catalog.rs, 앱의 command-dispatch.rs·domains/commands.rs)를 고치고 Cmd+O 등 새 단축키를 더합니다. 이 lane 은 그 파일들을 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다(UI 를 고치기 전에 앱 필터부터 실행).

# 수정 (fix-desktop-13 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-13/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
