# lane followups-5 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-03-native-lanes/followups-5.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-03-native-lanes/followups-5.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `BASE_COMMIT`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-5`(브랜치 `lane/followups-5`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:followups-5:shell-settings (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-5" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 (브랜치 lane/followups-5) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-5 1/4: shell-settings)
대상 ID: shell-5, explorer-search-30, settings-8, settings-10
1. 보조 창 탐색기의 끌어 접기: 원본 src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx 131행 근처의 탐색기 Panel 은 collapsible collapsedSize={0} 이고, 접혀도 분리선이 남으며 분리선을 끌어 접고 펼칩니다(react-resizable-panels 4.12.2 규칙. 주 창과 같은 규칙인지, 최소 폭·기본 폭·접힘 기록 위치가 주 창과 어떻게 다른지 원본에서 먼저 확인). native 보조 창은 egui Panel 이라 최소 폭에서 멈추고, 접힌 상태(is_auxiliary_explorer_open)에서는 분리선이 없습니다. followups-4 가 주 창에 넣은 native/taide-native-ui/src/shell.rs 의 explorer_regions·explorer_resize(끌어 접기, 키보드 조작, 더블클릭 기본 폭, 접근성 값)를 보조 창에서도 쓰게 합니다(두 번째 사용이므로 공용 함수로 정리). 기존 검사 '보조창_셸은_…_접으면_편집기가_왼쪽부터_시작한다' 의 편집기 x=0 단언은 원본에서 접힘 때 분리선 두께만큼 남는지 확인해, 남으면 원본 근거를 적고 고칩니다(결정 2). 접힘이 어디에 기록되는지(보조 창 layout 의 필드)는 원본의 저장 경로를 따라 실제 App 검사로 저장·복원을 확인합니다. 기능표: shell-5 와 explorer-search-30 중 이 동작을 다루는 행의 비고에 결과를 적습니다(행 판정은 원본 확인 결과에 따름).
2. 주 창 탐색기 분리선의 끌기 시작점 회귀 검사: followups-4 가 끌기 시작점을 drag_started 마다 새로 잡게 고쳤지만 회귀 검사는 없습니다. 끌기가 drag_stopped 없이 끝난 뒤(예: 포인터가 창 밖에서 놓임) 다음 끌기가 옛 시작점을 쓰지 않는지 UI 하네스로 확인하는 검사를 더합니다. 하네스로 그 입력 순서를 만들 수 없으면 만들 수 없는 이유를 QA 에 적고 넘어갑니다.
3. 설정 언어 구역의 첫 적재 실패: native 는 언어 목록의 첫 조회가 실패하면 오류 원문을 그립니다. 원본은 빈 LanguagePicker 를 그리는지(TanStack Query 의 retry·기본 data, src 의 설정 Appearance·언어 구역 컴포넌트) 확인해 원본과 같게 맞춥니다. followups-4 가 테마 목록에 한 처리(native/taide-native-ui/src/settings-view.rs 의 Views::accept, 첫 적재 실패 때 빈 목록)와 같은 방식이 맞는지 원본으로 판단합니다. 대상 행은 settings-10(언어 picker)이고, 카탈로그 비동기 로딩을 다루는 settings-79 의 비고와 어긋나지 않게 합니다.
4. settings-8 복제 이름의 이중 치환: 테마 카드와 사용자 테마 목록의 복제 버튼(native/taide-native-ui/src/settings-view.rs 의 복제 요청 2곳, settings-sections-view.rs 1곳)이 이미 치환한 이름을 넘기고 Draft::from_resolved 가 {{name}} 을 다시 치환합니다. 사용자 테마 이름에 {{name}} 글자가 그대로 있을 때 원본 i18next 는 값 안의 자리표시를 다시 치환하지 않습니다. 복제 버튼들이 치환하지 않은 템플릿을 넘기고 치환은 한 곳(Draft::from_resolved)에서만 하게 바꿉니다. 요청 이름을 단언하던 기존 검사 4개 파일(settings-view-tests.rs, settings-sections-view-tests.rs, application-settings-plugins-tests.rs, application-settings-panel-tests.rs)은 관찰 지점을 편집기에 채워진 최종 이름으로 옮깁니다(같은 최종 이름을 단언하므로 기대값 조작이 아님을 QA 에 표로 적음). 이름에 {{name}} 이 들어간 테마의 복제 검사를 더합니다.
검사: 항목마다 UI 하네스나 실제 App·Views 검사. shell·settings 관련 기존 필터 검사가 기대값 변경 없이(결정 2의 예외 제외) 통과해야 합니다. QA 문서: docs/quality-assurance/2026-12-03-native-lane-followups-5-shell-settings.md(원본 근거, 구현, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 테스트 부채).
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-12-03-native-lane-followups-5-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "shell-settings" 입니다.
````

## 2단계: impl:followups-5:terminal-fonts (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-5" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 (브랜치 lane/followups-5) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-5 2/4: terminal-fonts)
대상 ID: terminal-agent-79
terminal-agent-79(partial)의 남은 것 세 가지를 닫습니다. 근거: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 2.4·3.3·5·6.3절, 구현 위치 native/taide-native-app/src/terminal_fonts.rs(prepare_requested, styled_family)와 terminal_surface.rs(paint).
1. 굵은 face 가 없는 글꼴의 굵기 합성: 원본 xterm WebGL 렌더러는 글자 atlas 를 canvas 2D 의 font 문자열(italic·weight·size·family)로 그리므로, 그 family 에 굵은 face 가 없으면 브라우저(Tauri 의 WKWebView)가 굵기를 합성합니다. 먼저 node_modules 의 @xterm/addon-webgl 과 xterm 소스에서 atlas 글자를 그리는 코드를 확인하고, WebKit 이 합성 굵기를 그리는 방식(같은 글자를 정해진 거리만큼 옮겨 한 번 더 그리는 방식인지와 그 거리)을 공개 문서나 공개 소스로 확인해 근거를 QA 에 적습니다. native 는 굵은 face 가 없는 묶음의 BOLD 셀을 같은 방식으로 합성해 그립니다(셀 폭은 그대로, 칸을 넘는 부분은 원본 atlas 의 잘림 규칙을 따름). 확인하지 못한 수치는 추측으로 정하지 말고 '미확인'으로 남기고 그 부분은 구현하지 않습니다.
2. 글자별 기울임 합성: 지금은 묶음의 첫 face 에 기울임 face 가 있으면 fallback 글자(예: 한글)를 똑바로 그립니다. 브라우저는 글자마다 그 글자를 그리는 face 에 기울임 face 가 없으면 기울여 합성합니다. ITALIC 셀을 그릴 때 글자가 어느 face 로 그려지는지에 따라 기울임 face 를 쓰거나 합성 기울임을 쓰게 합니다(같은 셀 줄 안에서 run 을 나눔). egui 의 기울임 합성 기울기와 브라우저 합성 oblique 의 기울기 차이는 수치를 확인해 QA 에 적고, 맞출 수 있으면 맞춥니다.
3. 글꼴 로더 → set_fonts → 터미널 그리기 연쇄의 자동 검사: 로더(terminal_fonts::Loader·load)가 시스템 글꼴 DB 를 직접 읽어 검사에서 글꼴을 주입할 수 없습니다. 글꼴 원천을 주입 포트로 분리해(제품은 시스템 DB, 검사는 합성 face 묶음. editor-fonts.rs 가 같은 문제를 어떻게 다루는지 먼저 보고 같은 방식이 있으면 그것을 씀) 실제 로더가 만든 정의가 presentation 갱신을 거쳐 Context 에 들어가고 터미널 paint 가 그 패밀리로 그리는 것을 한 검사로 확인합니다. 굵은 face 있음·없음, 기울임 face 있음·없음, fallback 글자 조합을 덮습니다.
4. 스타일 face 바이트의 중복 적재(같은 TTC·가변 파일을 스타일마다 다시 읽고 편집기 bold 와도 따로 읽음)는 3번의 포트를 만들 때 한 번 읽은 바이트를 공유할 수 있으면 공유합니다. 동작 변화 없이 할 수 없으면 QA 에 기록만 합니다.
기능표: 결정 6. 13-remaining-terminal-agent.md 의 해당 절 끝에 '갱신(날짜)' 줄을 덧붙입니다. 실제 macOS 글꼴 픽셀 확인은 사용자 실기로 남깁니다(체크시트 T-4). QA 문서: docs/quality-assurance/2026-12-03-native-lane-followups-5-terminal-fonts.md.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-12-03-native-lane-followups-5-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "terminal-fonts" 입니다.
````

## 3단계: impl:followups-5:completion-tab (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-5" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 (브랜치 lane/followups-5) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-5 3/4: completion-tab)
대상 ID: editor-41
완성 목록이 보이지만 focus 된 항목이 없을 때의 Tab 을 원본과 같게 맞춥니다(메인 채택 2026-12-03: 원본 재현이 기준이므로 고침, docs/acknowledge/2026-12-03-native-completion-tab-original.md).
근거: docs/quality-assurance/2026-12-01-native-lane-followups-2-ai-completion-race.md 5절. 원본(Monaco 0.56.0)에서 suggest 위젯이 보이는데 focus 항목이 없는 상태(수동 요청의 Loading… 이 지연 뒤 그려진 상태, 수동 요청의 No suggestions 상태)의 Tab 은 suggest 수락도 인라인 제안 수락도 아닌 편집기 기본 Tab 으로 갑니다. native 는 그 상태에서 native/taide-native-ui/src/editor-completion.rs 의 키 처리(위젯이 보이지 않을 때와 같은 분기)가 AI 인라인 수락으로 넘깁니다. 위젯이 그려지기 전(원본 Hidden)에는 두 쪽 모두 인라인 수락이라 같습니다.
할 일: 먼저 원본의 키 우선순위를 node_modules 의 monaco-editor 소스(suggest 컨트롤러의 acceptSelectedSuggestion precondition 과 context key, inline completions 의 commit keybinding precondition, Tab 의 기본 명령)에서 확인해 상태별 표(위젯 상태 × focus 항목 유무 × 인라인 제안 유무 → Tab 의 결과)를 QA 에 적습니다. 그 표대로 native 의 Tab 분기를 고칩니다. 원본 표의 다른 칸이 native 와 다르면 같은 묶음에서 함께 맞춥니다.
검사: 표의 칸마다 UI 하네스 검사(기존 editor-completion 검사 방식)와, AI 인라인 제안이 있는 상태에서 Loading…·No suggestions 위젯이 보일 때 Tab 이 인라인 제안을 수락하지 않고 들여쓰기(또는 원본 기본 Tab 동작)를 하는 실제 App 검사 1개. 새 검사는 구현 전에 실패를 실행으로 확인합니다. 2026-12-01 에 고친 AI 인라인 수락 검사(흔들림 수정분)와 기존 completion 필터 검사가 기대값 변경 없이 통과해야 합니다.
기능표: editor-41(자동완성 UI)과 AI 인라인 제안을 다루는 행의 비고에 결과를 적습니다. QA 문서: docs/quality-assurance/2026-12-03-native-lane-followups-5-completion-tab.md.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-12-03-native-lane-followups-5-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "completion-tab" 입니다.
````

## 4단계: impl:followups-5:editor-extract (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-5" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 (브랜치 lane/followups-5) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 이번 묶음 (followups-5 4/4: editor-extract)
대상 ID: 31-A1
31-A1 절차 7(docs/handoff/native-completion/20-gates-31-33.md 의 31-A1 절): 루트 NativeApplication 의 background_tick·frame_ui·show_window·finish_frame 에 남은 편집기 전용 문장을 domains/editor.rs 의 tick_editor_*·show_editor_* 메서드로 꺼냅니다. 대상 구간과 남길 구간은 docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목에 줄 번호와 이유가 있습니다(줄 번호는 clippy-native 병합 뒤 달라졌을 수 있으니 문장으로 다시 찾음). 다른 영역이 같은 방식으로 꺼낸 선례(2.7절의 다른 영역 항목)와 이름·서명 형식을 맞춥니다.
규칙: 동작을 바꾸지 않습니다. 문장의 실행 순서, 조건, 빌림 범위를 그대로 옮기고, 다른 영역 문장과 섞여 순서가 뜻을 가지는 구간은 꺼내지 않고 2.7절 형식으로 '남긴 이유'를 적습니다. 꺼내기 전후로 같은 필터(structure-a1 QA 6절의 editor·preview 앱 lib 필터와 통합 테스트 19개 대상)의 통과 수가 같아야 하고 새 경고가 없어야 합니다. git diff 에서 옮긴 문장 외의 변경(문자열, 기대값, 로직)이 없음을 단어 단위 diff 로 확인해 QA 에 적습니다. 검사 파일의 application.<필드> 접근은 바꾸지 않습니다.
문서: seams 문서 2.7절 editor(31-A1) 항목과 20 문서 31-A1 절 끝에 '갱신(날짜)' 줄을 덧붙입니다(공용 문서는 끝에 덧붙이기만). 기능표는 바꾸지 않습니다. QA 문서: docs/quality-assurance/2026-12-03-native-lane-followups-5-editor-extract.md.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-12-03-native-lane-followups-5-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "editor-extract" 입니다.
````

## 5단계: review:followups-5 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "followups-5" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 의 기준 커밋 BASE_COMMIT 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 diff BASE_COMMIT --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 동결 remote-web·Cargo 변경, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 6단계: fix:followups-5 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "followups-5" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 (브랜치 lane/followups-5) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-shell-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-terminal-agent-spec.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/research/2026-10-28-lane-settings-spec.md.
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/HANDOFF.md 는 읽지 않습니다.
# 이 lane(followups-5)의 배경과 메인 채택 결정 (2026-12-03 작성, 아래 경로는 이 lane worktree 기준 상대 경로)
followups-4 lane 과 structure-a1 lane 이 범위 밖이라 남긴 원본 차이와 구조 정리를 닫는 lane 입니다. 근거 문서: docs/quality-assurance/2026-12-03-native-lane-followups-4-shell-terminal.md 5·6절, docs/quality-assurance/2026-12-03-native-lane-followups-4-settings-release.md 5·6절, docs/research/2026-10-28-native-lane-seams.md 2.7절의 editor(31-A1) 항목, docs/quality-assurance/2026-12-03-native-lane-structure-a1-editor-state-move.md. 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만, vendored fork 는 native/vendor/<폴더>.
실행 순서 전제: 이 lane 은 clippy-native lane 이 병합된 뒤에 시작합니다(같은 파일을 넓게 고치므로). 그때는 병합 게이트에 crate 별 clippy 단계가 있으므로, 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다(#[allow] 금지).
메인 채택 결정:
1. 항목마다 먼저 원본 TS 코드(필요하면 node_modules 의 라이브러리 소스)로 원본 동작을 확인하고, 실패 검사 → 구현 → 실제 앱 경로 확인 순서로 합니다. 새 검사는 구현을 넣기 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다. 원본이 그렇게 동작하지 않는다고 확인되면 구현하지 말고 근거를 QA 에 적습니다.
2. 검사 기대값을 구현에 맞춰 조작하지 않습니다. 기존 검사의 단언이 원본과 다르다고 확인된 경우에만 원본 근거(파일과 줄)를 QA 에 적고 고칩니다.
3. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(허락 항목 P22). 동결 native/taide-remote-web 소스도 바꾸지 않습니다. UI crate 를 바꾼 묶음은 remote-web 의 Wasm check(--lib, --lib --features canvas)와 --features inspection 테스트 53개가 통과해야 합니다.
4. 원본 결함은 재현하지 않습니다. 원본과 다르게 둔 점은 QA 의 '원본과 다르게 둔 점' 절에 근거와 함께 적습니다.
5. 보조 script 를 만들면 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
6. 기능표는 대상 행만 고칩니다. terminal-agent-79 는 남은 것 (1)~(3)을 모두 닫고 실기만 남으면 complete 로 올리고, 하나라도 남으면 partial 로 두고 남은 것을 비고에 적습니다. 상단 합계 표는 건드리지 않습니다(메인이 병합 때 갱신).
7. 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 재현하지 못한 것은 '미재현'으로 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/followups-5 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다(새 외부 의존성·버전 변경은 허락 항목). 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- 동결 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web 소스·Cargo 파일 변경 금지. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.

# 수정 (followups-5 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-12-03-native-lane-followups-5-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/13-remaining-terminal-agent.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/followups-5/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-03)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
