# lane followups-4 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-03-native-lanes/followups-4.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-03-native-lanes/followups-4.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ab4cb524`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-4`(브랜치 `lane/followups-4`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:followups-4:shell-terminal (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 (브랜치 lane/followups-4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 만 씁니다.
- 다른 lane(structure-a1, gate-b5, gate-b7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-4)의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
재감사 수정 lane 들(audit-shell, audit-terminal, audit-settings, audit-misc, gate-b6)이 검사를 보강하다가 찾았지만 범위 밖이라 남긴 원본 차이를 닫는 lane 입니다. 항목마다 근거 QA 문서가 있습니다(docs/quality-assurance/2026-12-03-native-lane-audit-shell-shell-b.md, ...-audit-terminal-terminal-tests.md, ...-audit-settings-settings-a.md, 2026-12-03-native-gate-b6-local-bundle.md). 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 기능표는 대상 행만 고칩니다: shell-57 은 닫으면 complete 로, 터미널 굵은·기울임 글꼴은 terminal-agent 영역 표 끝에 새 행으로 등록합니다(메인 채택: 원본 xterm 의 fontWeightBold·italic 은 눈에 보이는 기본 기능이라 행으로 추적, 등록 근거를 비고에 적고 상단 합계 표는 건드리지 않음).
3. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거를 QA 에 적고 고칩니다.
다른 lane 과의 경계: structure-a1 lane 이 앱의 application.rs 와 domains/*.rs 의 impl NativeApplication 구간에서 편집기 필드 접근 경로(self.editor_* → self.editor_state.*)를 일괄로 옮기는 중입니다. 이 lane 은 application.rs 를 건드리지 않고, domains/shell.rs·domains/settings.rs·domains/terminal_agent.rs 는 필요한 최소만 고칩니다. gate-b5·gate-b7 은 crates/ 와 보안·호환 검사를 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-4 1/2: shell-terminal)
대상 ID: shell-57, shell-74, terminal-agent-3
1. shell-57(partial): 원본 탐색기 Panel 의 collapsible·collapsedSize 0 을 재현합니다. 분리선을 최소 폭 미만으로 끌면 접히고 sidebarCollapsed 로 기록되며, 접힌 상태의 분리선을 끌면 펼쳐집니다(src/widgets/app-shell/project-shell.tsx 84-90, 142-149 와 그 Panel 라이브러리의 접힘 규칙을 node_modules 소스에서 확인). 닫으면 shell-57 을 complete 로 올립니다.
2. shell-74(complete, 배치 차이): 탭의 좌우 px-3, 닫기 버튼 ml-auto, gap-1.5, 탭 사이 border-r 을 원본(src 의 tab-item.tsx·tab-bar)대로 맞춥니다. 기존 검사 '탭은_제목_앞에_14px_아이콘_칸을_두고_6px_뒤에_제목을_그린다' 의 왼쪽 끝 단언과 끌기 overlay 배치는 원본 수치를 근거로 함께 고칩니다.
3. 미리보기 탭 제목 더블클릭 → KeepTab: audit-shell 이 '원본 tab-item.tsx 에 없는 native 동작'으로 관찰했습니다. 원본에서 미리보기 탭을 고정 탭으로 바꾸는 입력(더블클릭 포함)이 무엇인지 확인해, 원본에 없으면 제거하고 있으면 근거를 적습니다.
4. 터미널 굵은·기울임 글꼴: native 는 bold·italic 셀을 항상 기본 글꼴로 그립니다(terminal_surface.rs paint, CellFlags::BOLD 는 색에만 사용). 원본 xterm 은 fontWeightBold 와 italic 으로 그립니다(원본 terminal-view.tsx 의 xterm 옵션과 xterm 렌더러 확인). 앱이 싣는 글꼴에 굵은·기울임 face 가 있는지 확인하고 원본과 같은 결과가 되게 그립니다(face 가 없을 때 원본 브라우저가 합성하는 방식과의 차이는 QA 에 적음). 새 행으로 등록합니다.
검사: 항목마다 UI 하네스나 실제 App·Views 검사. shell·terminal 관련 기존 필터 검사가 기대값 변경 없이(3번 결정의 예외 제외) 통과해야 합니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-12-03-native-lane-followups-4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "shell-terminal" 입니다.
````

## 2단계: impl:followups-4:settings-release (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 (브랜치 lane/followups-4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 만 씁니다.
- 다른 lane(structure-a1, gate-b5, gate-b7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-4)의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
재감사 수정 lane 들(audit-shell, audit-terminal, audit-settings, audit-misc, gate-b6)이 검사를 보강하다가 찾았지만 범위 밖이라 남긴 원본 차이를 닫는 lane 입니다. 항목마다 근거 QA 문서가 있습니다(docs/quality-assurance/2026-12-03-native-lane-audit-shell-shell-b.md, ...-audit-terminal-terminal-tests.md, ...-audit-settings-settings-a.md, 2026-12-03-native-gate-b6-local-bundle.md). 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 기능표는 대상 행만 고칩니다: shell-57 은 닫으면 complete 로, 터미널 굵은·기울임 글꼴은 terminal-agent 영역 표 끝에 새 행으로 등록합니다(메인 채택: 원본 xterm 의 fontWeightBold·italic 은 눈에 보이는 기본 기능이라 행으로 추적, 등록 근거를 비고에 적고 상단 합계 표는 건드리지 않음).
3. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거를 QA 에 적고 고칩니다.
다른 lane 과의 경계: structure-a1 lane 이 앱의 application.rs 와 domains/*.rs 의 impl NativeApplication 구간에서 편집기 필드 접근 경로(self.editor_* → self.editor_state.*)를 일괄로 옮기는 중입니다. 이 lane 은 application.rs 를 건드리지 않고, domains/shell.rs·domains/settings.rs·domains/terminal_agent.rs 는 필요한 최소만 고칩니다. gate-b5·gate-b7 은 crates/ 와 보안·호환 검사를 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-4 2/2: settings-release)
대상 ID: settings-8, settings-6, 31-B6
1. 설정 Appearance 재조회: taide_native_ui::settings_view::Views::invalidate 가 테마 revision·VSIX 테마 저장·창 reload 때 catalog 를 None 으로 지워, 다시 읽는 동안 Appearance 구역과 사용자 테마 목록이 settings.loading 으로 접혔다 펴집니다. 원본(TanStack Query)은 재조회 중 이전 data 를 유지합니다. 원본처럼 이전 내용을 유지한 채 새 응답으로 바꾸게 고칩니다. UI crate 는 동결 remote-web 도 쓰므로 remote-web 소스는 바꾸지 않고, remote-web 의 Wasm check 와 --features inspection 테스트(53개)가 통과해야 합니다. 근거: audit-settings-settings-a QA 5절.
2. settings-8: 사용자 테마 '새로 만들기' 버튼이 카탈로그가 오기 전이나 목록 조회 실패 때 비활성입니다. 원본은 대기 중에도 누를 수 있습니다. 원본 동작을 확인해 맞춥니다(편집기 적재 계약 Draft::load 의 create_name 변경이 필요하면 그 범위에서).
3. release 빌드에서만 실패하는 검사: 앱 lib 검사 application::error_boundary_tests::실제_app은_사이드바_패널_panic을_그_패널만_fallback으로_바꾸고_그_pass_요청과_패널_상태를_버리며_재시도로_새로_mount한다 가 cargo test --release -- --test-threads=2 에서 2회 중 2회 실패했습니다(333행, pending_entry_delete 가 비어 있음). 단독 실행, 1 thread, debug 2 threads 에서는 통과합니다. 근거: gate-b6 QA. 원인을 조사합니다(검사 사이의 공유 상태, 최적화에서 드러나는 순서 의존, 제품 코드의 경쟁 가운데 무엇인지). 제품 결함이면 고치고 재현 검사를 더하고, 검사 결함이면 검사 준비 순서를 고칩니다. 제한 시간을 늘리거나 건너뛰는 방식은 쓰지 않습니다.
4. UI crate 의 inspection 전용 통합 검사: tests/settings-shell-profiles.rs 처럼 inspection feature 가 필요한 tests/*.rs 에 [[test]] required-features 가 없어, 기본 feature 의 cargo check --all-targets 가 컴파일에 실패합니다. native/taide-native-ui/Cargo.toml 에 필요한 [[test]] 항목과 required-features 를 더해 기본 feature 에서도 --all-targets 가 통과하게 합니다(2026-12-01 사용자 결정 5번의 구조 정리 범위, Cargo.lock 변경 없음을 --locked 로 확인, 병합 게이트의 UI 검사 수가 줄지 않음을 확인).
기능표: 1·2번을 닫으면 settings-6·settings-8 비고의 남은 차이 문장을 결과로 바꿉니다. 3·4번은 기능표 대상이 아닙니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-12-03-native-lane-followups-4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "settings-release" 입니다.
````

## 3단계: review:followups-4 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "followups-4" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 의 기준 커밋 ab4cb524 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 diff ab4cb524 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 이 lane(followups-4)의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
재감사 수정 lane 들(audit-shell, audit-terminal, audit-settings, audit-misc, gate-b6)이 검사를 보강하다가 찾았지만 범위 밖이라 남긴 원본 차이를 닫는 lane 입니다. 항목마다 근거 QA 문서가 있습니다(docs/quality-assurance/2026-12-03-native-lane-audit-shell-shell-b.md, ...-audit-terminal-terminal-tests.md, ...-audit-settings-settings-a.md, 2026-12-03-native-gate-b6-local-bundle.md). 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 기능표는 대상 행만 고칩니다: shell-57 은 닫으면 complete 로, 터미널 굵은·기울임 글꼴은 terminal-agent 영역 표 끝에 새 행으로 등록합니다(메인 채택: 원본 xterm 의 fontWeightBold·italic 은 눈에 보이는 기본 기능이라 행으로 추적, 등록 근거를 비고에 적고 상단 합계 표는 건드리지 않음).
3. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거를 QA 에 적고 고칩니다.
다른 lane 과의 경계: structure-a1 lane 이 앱의 application.rs 와 domains/*.rs 의 impl NativeApplication 구간에서 편집기 필드 접근 경로(self.editor_* → self.editor_state.*)를 일괄로 옮기는 중입니다. 이 lane 은 application.rs 를 건드리지 않고, domains/shell.rs·domains/settings.rs·domains/terminal_agent.rs 는 필요한 최소만 고칩니다. gate-b5·gate-b7 은 crates/ 와 보안·호환 검사를 고칩니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:followups-4 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-4" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 (브랜치 lane/followups-4) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 만 씁니다.
- 다른 lane(structure-a1, gate-b5, gate-b7)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-4)의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
재감사 수정 lane 들(audit-shell, audit-terminal, audit-settings, audit-misc, gate-b6)이 검사를 보강하다가 찾았지만 범위 밖이라 남긴 원본 차이를 닫는 lane 입니다. 항목마다 근거 QA 문서가 있습니다(docs/quality-assurance/2026-12-03-native-lane-audit-shell-shell-b.md, ...-audit-terminal-terminal-tests.md, ...-audit-settings-settings-a.md, 2026-12-03-native-gate-b6-local-bundle.md). 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 기능표는 대상 행만 고칩니다: shell-57 은 닫으면 complete 로, 터미널 굵은·기울임 글꼴은 terminal-agent 영역 표 끝에 새 행으로 등록합니다(메인 채택: 원본 xterm 의 fontWeightBold·italic 은 눈에 보이는 기본 기능이라 행으로 추적, 등록 근거를 비고에 적고 상단 합계 표는 건드리지 않음).
3. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거를 QA 에 적고 고칩니다.
다른 lane 과의 경계: structure-a1 lane 이 앱의 application.rs 와 domains/*.rs 의 impl NativeApplication 구간에서 편집기 필드 접근 경로(self.editor_* → self.editor_state.*)를 일괄로 옮기는 중입니다. 이 lane 은 application.rs 를 건드리지 않고, domains/shell.rs·domains/settings.rs·domains/terminal_agent.rs 는 필요한 최소만 고칩니다. gate-b5·gate-b7 은 crates/ 와 보안·호환 검사를 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-4 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 수정 (followups-4 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-12-03-native-lane-followups-4-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-4/docs/handoff/native-completion/15-remaining-settings.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
