# lane rw-removal 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/rw-removal.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/rw-removal.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `ca93f3c2`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal`(브랜치 `lane/rw-removal`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:rw-removal:client (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal)의 범위
사용자 결정(2026-12-14): native 원격 전체 삭제. 원문과 범위는 docs/acknowledge/2026-12-14-native-remote-removal.md 입니다. 처음에 끝까지 읽습니다. 이 lane 은 native 쪽 원격 접속 기능(브라우저 클라이언트 crate, 앱의 원격 서버, 설정의 원격 접속 항목, 빌드·게이트·CI 단계, 현재 상태를 말하는 문서)을 걷어 내고, 데스크톱 native 앱이 삭제 전과 같은 동작과 같은 검사 결과를 내게 합니다. 새 기능을 만들지 않고 원격과 무관한 코드는 고치지 않습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 결정 문서를 읽습니다. '원본 재현' 기준에서 원격 접속 기능만 사용자 결정으로 예외입니다.

## 지우는 것
1. native/taide-remote-web 전체(tests/browser-probe 포함).
2. native/taide-native-app/src 의 원격 서버 모듈(remote-*.rs 와 그 검사)과 그 배선(lib.rs, application.rs, bootstrap.rs, host.rs, event-relay.rs, application-ports.rs, settings 쪽 등). 이름이나 식별자에 remote 가 있어도 Git 원격 저장소(git remote, 원격 브랜치, fetch·push)는 원격 접속 기능이 아니므로 지우지 않습니다. 파일마다 내용을 읽고 분류합니다.
3. 설정 화면의 원격 접속 항목(UI crate 의 settings 쪽 section·데이터·intent, 앱의 settings ports·integrations 에서 원격 접속을 켜고 포트·비밀번호·접속 링크를 다루는 부분)과 거기서만 쓰는 명령.
4. scripts/build-remote-web.ts, scripts/package-native.ts 의 원격 자산 단계, tools/ 의 m8-remote-rust-*.ts 가운데 native 원격만 대상으로 하는 것(원본 TS·Tauri 원격이 대상이면 남김), package.json 의 관련 script 항목.
5. docs/utils/2026-11-03-native-merge-gate.sh 의 remote-web·remote-web-host·remote-web-probe 단계, docs/utils/2026-12-04-native-lane-acceptance.sh 의 remote-web 절, docs/utils/2026-12-03-native-cargo-audit.sh 의 remote-web lockfile 항목, .github/workflows/ci.yml 과 release.yml 의 wasm32 target·wasm-bindgen 설치·remote fetch·원격 자산 단계.
6. UI·editor·terminal·syntax·retained crate 와 앱에서 원격 클라이언트만 쓰던 코드. 조건은 아래 '공용 코드' 절입니다.

## 지우지 않는 것
- crates/(Tauri 와 함께 쓰는 공용 crate), src/, src-tauri/, e2e 등 원본 TS·Tauri 앱. 원본의 원격 기능은 배치 33에서 TS 와 함께 없어집니다. 공용 crate 안의 원격 서버 구현과 taide-model 의 타입, taide-locale 카탈로그의 원격 문구 키는 그대로 둡니다.
- native/vendor 의 fork(eframe 의 web 코드 포함).
- 2026-12-13 수정 lane 이 UI crate 의 데스크톱 공용 코드(터미널 입력, 탐색기, 검색 패널, 편집기 표면 등)에 넣은 수정.
- UI crate 를 앱과 분리한 구조와 native-host feature. 구조를 되돌리는 일은 범위 밖입니다.
- docs/ 의 과거 기록(docs/history, 날짜가 붙은 QA·bug·acknowledge·research 문서, docs/utils 의 날짜별 lane 지시문과 script). 지우지도 고치지도 않습니다. 고치는 문서는 prune-docs 묶음에 적은 것뿐입니다.
- 사용자 데이터: 저장된 설정 파일의 원격 관련 필드와 Keychain 의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native 가 설정을 다시 저장해도 원격 관련 필드가 남아야 합니다(31-B7 의 Tauri v0.3.0 왕복 호환, docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md).

## 파일 삭제 방법
작업자는 파일을 지울 수 없습니다(rm 과 git 상태 변경 금지). 그래서 이렇게 합니다.
1. 지울 파일을 참조하는 곳(mod 선언, #[path], include_str!·include_bytes!, 검사의 경로 상수, script, yml, Cargo.toml 의 path 의존)을 모두 고쳐 그 파일이 빌드와 검사에서 쓰이지 않게 합니다.
2. 지울 파일과 폴더를 QA 문서의 '메인이 지울 파일' 절에 저장소 상대 경로로 한 줄씩 적고, 반환값 unresolved 에 'delete: <경로>' 형식으로 그대로 적습니다. 폴더 전체면 폴더 경로 하나로 적습니다.
3. 메인이 검수 때 git rm 으로 지우고 게이트를 실행합니다. 따라서 '그 파일들이 지워진 뒤에도 통과하는 상태'가 완료 기준입니다. 지울 경로를 가리키는 문자열이 살아 있는 코드·script·yml·toml 에 남아 있으면 안 됩니다.
글꼴: 데스크톱 검사(native/taide-native-app/src/system_fonts.rs 와 ui-fonts.rs 의 검사)가 native/taide-remote-web/web/fonts 의 NotoSansKR-Variable.ttf 와 NotoSansJP-Variable.ttf 를 읽습니다. 메인이 이 두 파일과 라이선스(OFL-NotoSansKR.txt, OFL-NotoSansJP.txt)를 이 worktree 의 native/taide-native-app/tests/fixtures/fonts/ 에 복사해 두었습니다(git status 에 미추적 파일로 보이며 그대로 둡니다). 검사의 경로를 그 위치로 바꿉니다.

## 공용 코드에서 원격 전용 부분을 지우는 조건
- 지우는 것: (a) native/ 아래(vendor 제외)에서 cfg(target_arch = "wasm32") 가 붙은 항목, 그리고 그 짝인 cfg(not(target_arch = "wasm32")) 의 cfg 속성(코드는 남김), Cargo.toml 의 wasm32 target 절. (b) rg 로 저장소 전체를 찾아 native/taide-remote-web 밖에 호출처와 검사가 없는 pub 항목 가운데, git -C <worktree> log 로 원격 lane 의 커밋(메시지에 rw-, remote-web, 원격)이 더한 것이 확인되는 것.
- 지우지 않는 것: 데스크톱 경로에서 쓰이는 것, 호출처가 검사뿐이어도 데스크톱 동작을 검사하는 것, 원격 lane 이전부터 있던 것, 원격 때문에 생겼지만 데스크톱 코드나 검사도 쓰는 추상화(시계·플랫폼 주입 등).
- 판단이 서지 않으면 남기고 QA 의 '남긴 것' 표에 이유를 적습니다. 지나치게 지우는 것보다 남기는 쪽이 안전합니다.

## Cargo
삭제에 따르는 변경만 합니다: native/taide-remote-web 의 Cargo.toml·Cargo.lock 은 '메인이 지울 파일'에 올리고, 앱·UI·editor·terminal·syntax·retained 의 Cargo.toml 에서 원격 서버나 wasm 에서만 쓰이던 의존·feature·target 절을 지웁니다. Cargo.lock 은 이 lane 의 예외 2번 명령으로 다시 쓰고, git -C <worktree> diff -- <Cargo.lock> 에 새로 추가된 [[package]] 와 버전 변경이 없는지 확인해 QA 에 적습니다. 의존을 지워도 되는지 확실하지 않으면(다른 곳에서 쓰는지 rg 로 확인되지 않으면) 남깁니다.

## 검사와 기대값
- 삭제한 기능을 단언하던 검사는 지웁니다(파일 전체면 mod 선언을 지우고 '메인이 지울 파일'에 적음).
- 목록이나 개수에 원격 항목이 들어 있던 검사(설정 section 목록, 명령 표, 문자열 감사, 설정 직렬화 등)는 기대값을 '원격 없음'에 맞게 고치고 QA 에 검사 이름과 바꾼 값을 표로 적습니다.
- 그 밖의 검사 기대값은 바꾸지 않습니다. 원격과 무관한 검사가 삭제 때문에 실패하면 삭제 범위가 잘못된 것이므로 범위를 되돌립니다.
- 개수 대조: 묶음을 시작할 때 앱 lib 와 UI crate 의 검사 개수를 'cargo test … -- --list' 의 마지막 요약 줄로 적고, 지운 검사 개수(모듈 이름 필터를 준 --list 로 셈)를 적고, 묶음 끝의 개수가 '시작 - 지운 것 + 더한 것'과 같은지 확인합니다. 다르면 이름을 찾아 설명합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)의 흔들림을 고치고 있습니다. 이 파일들에서 원격 관련 줄을 지워야 하면 그 줄만 고칩니다. 2026-12-13 CI 에서 흔들린 검사는 일곱 개입니다(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보). 전체 실행에서 이 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기(언어 팝업, 사용자 테마 행), 글꼴 적재(system_fonts.rs 와 ui-fonts.rs 의 제품 코드), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 settings-view.rs 에서 원격 접속 부분만, system_fonts.rs 와 ui-fonts.rs 에서 검사의 글꼴 경로만 고칩니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. 삭제에 따르는 Cargo 변경만 합니다(lane 지시의 Cargo 절). 의존 추가, 버전 변경, feature 추가는 하지 않습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제합니다. 이 crate 안의 파일은 고치지 않고 '메인이 지울 파일'에 올립니다. 이 lane 에서는 'UI crate 를 바꾸면 remote-web wasm check' 규칙을 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 묶음마다 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 로 실행합니다(이름 필터 제한의 예외). (2) Cargo.toml 을 고친 crate 는 --locked 없이 'cargo check --quiet --offline --manifest-path <그 Cargo.toml 절대 경로> --target-dir <lane target>' 를 한 번 실행해 Cargo.lock 을 다시 쓰게 하고, 그 뒤의 모든 명령은 --locked 로 실행합니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts --remote' 와 'bash -n <고친 sh script 절대 경로>' 를 실행해도 됩니다. (4) 삭제한 기능을 단언하던 검사는 지우거나 기대값을 '원격 없음'에 맞게 고칩니다(lane 지시의 '검사와 기대값' 절의 범위 안에서만).

# 이번 묶음 (rw-removal 1/3: client)
대상 ID: removal-client-crate, removal-build-gate-ci, removal-fonts
브라우저 클라이언트 crate 와 그것을 빌드·검사하던 단계를 떼어 냅니다.

removal-client-crate: native/taide-remote-web 전체를 '메인이 지울 파일'에 올리고, 살아 있는 코드·script·설정에서 이 crate 를 가리키는 곳을 모두 없앱니다.
removal-build-gate-ci: lane 지시 '지우는 것' 4번과 5번입니다. 게이트 script 에서 세 단계를 지우면 단계가 24개에서 21개로 줄어듭니다(script 안에 단계 수나 요약 표기가 있으면 맞춥니다). ci.yml 과 release.yml 은 실행 확인을 하지 않으므로 고친 줄을 QA 에 적습니다. scripts/package-native.ts 를 고치면 그 검사가 있는지 찾아 'bun test <검사 파일 절대 경로>' 로 실행하고, worktree 에 node_modules 가 없어 실행할 수 없으면 '실행하지 않음'으로 적습니다(메인이 병합 뒤 실행).
removal-fonts: 데스크톱 검사의 글꼴 경로를 native/taide-native-app/tests/fixtures/fonts/ 로 바꾸고(lane 지시 '파일 삭제 방법' 끝) 그 검사를 실행합니다.

완료 조건:
- 'rg -n "taide-remote-web|remote-public|build-remote-web|wasm-bindgen" <worktree> -g "!docs/**" -g "!native/taide-remote-web/**" -g "!native/vendor/**" -g "!**/Cargo.lock" -g "!THIRD_PARTY_LICENSES.md"' 의 결과가 없거나, 남은 줄마다 남긴 이유(다음 묶음에서 지움 포함)가 QA 에 있습니다. docs/utils 의 살아 있는 script(게이트, 기계 확인, cargo-audit)는 따로 rg 로 확인합니다.
- 앱 'cargo check --quiet --all-targets', UI 'cargo check --quiet --all-targets --features native-host,inspection' 종료 코드 0, 글꼴을 읽는 검사 통과, 'bash -n' 으로 고친 sh script 문법 확인.
- '메인이 지울 파일' 절과 unresolved 의 delete: 줄.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "client" 입니다.
````

## 2단계: impl:rw-removal:server (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal)의 범위
사용자 결정(2026-12-14): native 원격 전체 삭제. 원문과 범위는 docs/acknowledge/2026-12-14-native-remote-removal.md 입니다. 처음에 끝까지 읽습니다. 이 lane 은 native 쪽 원격 접속 기능(브라우저 클라이언트 crate, 앱의 원격 서버, 설정의 원격 접속 항목, 빌드·게이트·CI 단계, 현재 상태를 말하는 문서)을 걷어 내고, 데스크톱 native 앱이 삭제 전과 같은 동작과 같은 검사 결과를 내게 합니다. 새 기능을 만들지 않고 원격과 무관한 코드는 고치지 않습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 결정 문서를 읽습니다. '원본 재현' 기준에서 원격 접속 기능만 사용자 결정으로 예외입니다.

## 지우는 것
1. native/taide-remote-web 전체(tests/browser-probe 포함).
2. native/taide-native-app/src 의 원격 서버 모듈(remote-*.rs 와 그 검사)과 그 배선(lib.rs, application.rs, bootstrap.rs, host.rs, event-relay.rs, application-ports.rs, settings 쪽 등). 이름이나 식별자에 remote 가 있어도 Git 원격 저장소(git remote, 원격 브랜치, fetch·push)는 원격 접속 기능이 아니므로 지우지 않습니다. 파일마다 내용을 읽고 분류합니다.
3. 설정 화면의 원격 접속 항목(UI crate 의 settings 쪽 section·데이터·intent, 앱의 settings ports·integrations 에서 원격 접속을 켜고 포트·비밀번호·접속 링크를 다루는 부분)과 거기서만 쓰는 명령.
4. scripts/build-remote-web.ts, scripts/package-native.ts 의 원격 자산 단계, tools/ 의 m8-remote-rust-*.ts 가운데 native 원격만 대상으로 하는 것(원본 TS·Tauri 원격이 대상이면 남김), package.json 의 관련 script 항목.
5. docs/utils/2026-11-03-native-merge-gate.sh 의 remote-web·remote-web-host·remote-web-probe 단계, docs/utils/2026-12-04-native-lane-acceptance.sh 의 remote-web 절, docs/utils/2026-12-03-native-cargo-audit.sh 의 remote-web lockfile 항목, .github/workflows/ci.yml 과 release.yml 의 wasm32 target·wasm-bindgen 설치·remote fetch·원격 자산 단계.
6. UI·editor·terminal·syntax·retained crate 와 앱에서 원격 클라이언트만 쓰던 코드. 조건은 아래 '공용 코드' 절입니다.

## 지우지 않는 것
- crates/(Tauri 와 함께 쓰는 공용 crate), src/, src-tauri/, e2e 등 원본 TS·Tauri 앱. 원본의 원격 기능은 배치 33에서 TS 와 함께 없어집니다. 공용 crate 안의 원격 서버 구현과 taide-model 의 타입, taide-locale 카탈로그의 원격 문구 키는 그대로 둡니다.
- native/vendor 의 fork(eframe 의 web 코드 포함).
- 2026-12-13 수정 lane 이 UI crate 의 데스크톱 공용 코드(터미널 입력, 탐색기, 검색 패널, 편집기 표면 등)에 넣은 수정.
- UI crate 를 앱과 분리한 구조와 native-host feature. 구조를 되돌리는 일은 범위 밖입니다.
- docs/ 의 과거 기록(docs/history, 날짜가 붙은 QA·bug·acknowledge·research 문서, docs/utils 의 날짜별 lane 지시문과 script). 지우지도 고치지도 않습니다. 고치는 문서는 prune-docs 묶음에 적은 것뿐입니다.
- 사용자 데이터: 저장된 설정 파일의 원격 관련 필드와 Keychain 의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native 가 설정을 다시 저장해도 원격 관련 필드가 남아야 합니다(31-B7 의 Tauri v0.3.0 왕복 호환, docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md).

## 파일 삭제 방법
작업자는 파일을 지울 수 없습니다(rm 과 git 상태 변경 금지). 그래서 이렇게 합니다.
1. 지울 파일을 참조하는 곳(mod 선언, #[path], include_str!·include_bytes!, 검사의 경로 상수, script, yml, Cargo.toml 의 path 의존)을 모두 고쳐 그 파일이 빌드와 검사에서 쓰이지 않게 합니다.
2. 지울 파일과 폴더를 QA 문서의 '메인이 지울 파일' 절에 저장소 상대 경로로 한 줄씩 적고, 반환값 unresolved 에 'delete: <경로>' 형식으로 그대로 적습니다. 폴더 전체면 폴더 경로 하나로 적습니다.
3. 메인이 검수 때 git rm 으로 지우고 게이트를 실행합니다. 따라서 '그 파일들이 지워진 뒤에도 통과하는 상태'가 완료 기준입니다. 지울 경로를 가리키는 문자열이 살아 있는 코드·script·yml·toml 에 남아 있으면 안 됩니다.
글꼴: 데스크톱 검사(native/taide-native-app/src/system_fonts.rs 와 ui-fonts.rs 의 검사)가 native/taide-remote-web/web/fonts 의 NotoSansKR-Variable.ttf 와 NotoSansJP-Variable.ttf 를 읽습니다. 메인이 이 두 파일과 라이선스(OFL-NotoSansKR.txt, OFL-NotoSansJP.txt)를 이 worktree 의 native/taide-native-app/tests/fixtures/fonts/ 에 복사해 두었습니다(git status 에 미추적 파일로 보이며 그대로 둡니다). 검사의 경로를 그 위치로 바꿉니다.

## 공용 코드에서 원격 전용 부분을 지우는 조건
- 지우는 것: (a) native/ 아래(vendor 제외)에서 cfg(target_arch = "wasm32") 가 붙은 항목, 그리고 그 짝인 cfg(not(target_arch = "wasm32")) 의 cfg 속성(코드는 남김), Cargo.toml 의 wasm32 target 절. (b) rg 로 저장소 전체를 찾아 native/taide-remote-web 밖에 호출처와 검사가 없는 pub 항목 가운데, git -C <worktree> log 로 원격 lane 의 커밋(메시지에 rw-, remote-web, 원격)이 더한 것이 확인되는 것.
- 지우지 않는 것: 데스크톱 경로에서 쓰이는 것, 호출처가 검사뿐이어도 데스크톱 동작을 검사하는 것, 원격 lane 이전부터 있던 것, 원격 때문에 생겼지만 데스크톱 코드나 검사도 쓰는 추상화(시계·플랫폼 주입 등).
- 판단이 서지 않으면 남기고 QA 의 '남긴 것' 표에 이유를 적습니다. 지나치게 지우는 것보다 남기는 쪽이 안전합니다.

## Cargo
삭제에 따르는 변경만 합니다: native/taide-remote-web 의 Cargo.toml·Cargo.lock 은 '메인이 지울 파일'에 올리고, 앱·UI·editor·terminal·syntax·retained 의 Cargo.toml 에서 원격 서버나 wasm 에서만 쓰이던 의존·feature·target 절을 지웁니다. Cargo.lock 은 이 lane 의 예외 2번 명령으로 다시 쓰고, git -C <worktree> diff -- <Cargo.lock> 에 새로 추가된 [[package]] 와 버전 변경이 없는지 확인해 QA 에 적습니다. 의존을 지워도 되는지 확실하지 않으면(다른 곳에서 쓰는지 rg 로 확인되지 않으면) 남깁니다.

## 검사와 기대값
- 삭제한 기능을 단언하던 검사는 지웁니다(파일 전체면 mod 선언을 지우고 '메인이 지울 파일'에 적음).
- 목록이나 개수에 원격 항목이 들어 있던 검사(설정 section 목록, 명령 표, 문자열 감사, 설정 직렬화 등)는 기대값을 '원격 없음'에 맞게 고치고 QA 에 검사 이름과 바꾼 값을 표로 적습니다.
- 그 밖의 검사 기대값은 바꾸지 않습니다. 원격과 무관한 검사가 삭제 때문에 실패하면 삭제 범위가 잘못된 것이므로 범위를 되돌립니다.
- 개수 대조: 묶음을 시작할 때 앱 lib 와 UI crate 의 검사 개수를 'cargo test … -- --list' 의 마지막 요약 줄로 적고, 지운 검사 개수(모듈 이름 필터를 준 --list 로 셈)를 적고, 묶음 끝의 개수가 '시작 - 지운 것 + 더한 것'과 같은지 확인합니다. 다르면 이름을 찾아 설명합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)의 흔들림을 고치고 있습니다. 이 파일들에서 원격 관련 줄을 지워야 하면 그 줄만 고칩니다. 2026-12-13 CI 에서 흔들린 검사는 일곱 개입니다(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보). 전체 실행에서 이 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기(언어 팝업, 사용자 테마 행), 글꼴 적재(system_fonts.rs 와 ui-fonts.rs 의 제품 코드), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 settings-view.rs 에서 원격 접속 부분만, system_fonts.rs 와 ui-fonts.rs 에서 검사의 글꼴 경로만 고칩니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. 삭제에 따르는 Cargo 변경만 합니다(lane 지시의 Cargo 절). 의존 추가, 버전 변경, feature 추가는 하지 않습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제합니다. 이 crate 안의 파일은 고치지 않고 '메인이 지울 파일'에 올립니다. 이 lane 에서는 'UI crate 를 바꾸면 remote-web wasm check' 규칙을 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 묶음마다 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 로 실행합니다(이름 필터 제한의 예외). (2) Cargo.toml 을 고친 crate 는 --locked 없이 'cargo check --quiet --offline --manifest-path <그 Cargo.toml 절대 경로> --target-dir <lane target>' 를 한 번 실행해 Cargo.lock 을 다시 쓰게 하고, 그 뒤의 모든 명령은 --locked 로 실행합니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts --remote' 와 'bash -n <고친 sh script 절대 경로>' 를 실행해도 됩니다. (4) 삭제한 기능을 단언하던 검사는 지우거나 기대값을 '원격 없음'에 맞게 고칩니다(lane 지시의 '검사와 기대값' 절의 범위 안에서만).

# 이번 묶음 (rw-removal 2/3: server)
대상 ID: removal-server-modules, removal-settings-remote, removal-server-deps, removal-user-data
앱의 원격 서버와 설정의 원격 접속 항목을 걷어 냅니다. 앞 묶음의 QA(docs/quality-assurance/2026-12-14-native-lane-rw-removal-client.md)를 먼저 읽습니다.

removal-server-modules: native/taide-native-app/src/remote-*.rs(기준 커밋에서 40개 파일, 약 15,000줄)를 파일마다 읽어 원격 접속 서버인지 분류하고, 서버 모듈의 선언과 호출(시작·종료, 이벤트 중계, 명령 dispatch, 상태 표시)을 걷어 냅니다. 원격 서버가 데스크톱 기능과 함께 쓰던 코드(예: 이벤트 중계가 데스크톱 창이나 IPC 동기화에도 쓰이는 경우)는 데스크톱 쪽 동작이 그대로 남게 나눕니다. 지우기 전에 '무엇이 데스크톱에도 쓰이는가' 표를 QA 에 먼저 적습니다.
removal-settings-remote: 설정 화면의 원격 접속 항목과 그 데이터·intent·ports·명령을 지웁니다. 원본 설정 화면에서 원격 접속이 어느 section 의 어느 항목인지 src/ 에서 확인해 QA 에 적습니다(지우는 범위의 근거). 설정 목차와 section 순서에서 그 항목만 빠지고 나머지 순서와 모양은 그대로여야 합니다. 상태바·팔레트·메뉴·단축키·시작 인자에 원격 접속 관련 항목이 있으면 함께 지웁니다.
removal-server-deps: 앱 Cargo.toml 에서 원격 서버만 쓰던 의존을 지웁니다(lane 지시 Cargo 절).
removal-user-data: 설정 저장 형식에서 원격 관련 필드가 어떻게 보존되는지 확인하고(lane 지시 '지우지 않는 것' 마지막 항목), 보존을 단언하는 검사가 없으면 더합니다(원격 필드가 든 설정 파일을 읽고 다시 저장해도 그 필드와 값이 남음). 저장 타입이 공용 crate(taide-model 등)에 있으면 그 타입은 바꾸지 않습니다. 보존되지 않는 구조면 보존되게 고칩니다.

완료 조건:
- 앱 'cargo check --quiet --all-targets' 와 'cargo clippy --quiet --all-targets --no-deps … -- -D warnings'(앱, UI 는 --features native-host,inspection), 'cargo fmt … -- --check' 종료 코드 0.
- 개수 대조가 맞습니다(lane 지시 '검사와 기대값').
- 앱 lib 전체 검사 한 번(이 lane 의 예외 1번)에서 원격과 무관한 실패가 없습니다. 앱 통합 검사(tests/)도 'cargo test --quiet … --tests' 에서 explorer-delete 를 뺀 범위로 실행하거나, 원격을 참조하던 통합 검사만 골라 실행하고 범위를 QA 에 적습니다.
- UI crate 전체 검사(--features native-host,inspection, -- --skip snippet_) 통과, 앱 lib 의 string_audit 검사 통과.
- '메인이 지울 파일' 절과 unresolved 의 delete: 줄.
기능표: 원격 접속 기능을 다루는 데스크톱 행(설정·셸 영역에서 원격 접속을 말하는 행)을 not-applicable 로 바꾸고 비고에 '2026-12-14 사용자 결정으로 삭제(docs/acknowledge/2026-12-14-native-remote-removal.md)'를 적습니다. 바꾼 행 ID 를 QA 에 적습니다.
QA 문서: docs/quality-assurance/2026-12-14-native-lane-rw-removal-server.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "server" 입니다.
````

## 3단계: impl:rw-removal:prune-docs (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal)의 범위
사용자 결정(2026-12-14): native 원격 전체 삭제. 원문과 범위는 docs/acknowledge/2026-12-14-native-remote-removal.md 입니다. 처음에 끝까지 읽습니다. 이 lane 은 native 쪽 원격 접속 기능(브라우저 클라이언트 crate, 앱의 원격 서버, 설정의 원격 접속 항목, 빌드·게이트·CI 단계, 현재 상태를 말하는 문서)을 걷어 내고, 데스크톱 native 앱이 삭제 전과 같은 동작과 같은 검사 결과를 내게 합니다. 새 기능을 만들지 않고 원격과 무관한 코드는 고치지 않습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 결정 문서를 읽습니다. '원본 재현' 기준에서 원격 접속 기능만 사용자 결정으로 예외입니다.

## 지우는 것
1. native/taide-remote-web 전체(tests/browser-probe 포함).
2. native/taide-native-app/src 의 원격 서버 모듈(remote-*.rs 와 그 검사)과 그 배선(lib.rs, application.rs, bootstrap.rs, host.rs, event-relay.rs, application-ports.rs, settings 쪽 등). 이름이나 식별자에 remote 가 있어도 Git 원격 저장소(git remote, 원격 브랜치, fetch·push)는 원격 접속 기능이 아니므로 지우지 않습니다. 파일마다 내용을 읽고 분류합니다.
3. 설정 화면의 원격 접속 항목(UI crate 의 settings 쪽 section·데이터·intent, 앱의 settings ports·integrations 에서 원격 접속을 켜고 포트·비밀번호·접속 링크를 다루는 부분)과 거기서만 쓰는 명령.
4. scripts/build-remote-web.ts, scripts/package-native.ts 의 원격 자산 단계, tools/ 의 m8-remote-rust-*.ts 가운데 native 원격만 대상으로 하는 것(원본 TS·Tauri 원격이 대상이면 남김), package.json 의 관련 script 항목.
5. docs/utils/2026-11-03-native-merge-gate.sh 의 remote-web·remote-web-host·remote-web-probe 단계, docs/utils/2026-12-04-native-lane-acceptance.sh 의 remote-web 절, docs/utils/2026-12-03-native-cargo-audit.sh 의 remote-web lockfile 항목, .github/workflows/ci.yml 과 release.yml 의 wasm32 target·wasm-bindgen 설치·remote fetch·원격 자산 단계.
6. UI·editor·terminal·syntax·retained crate 와 앱에서 원격 클라이언트만 쓰던 코드. 조건은 아래 '공용 코드' 절입니다.

## 지우지 않는 것
- crates/(Tauri 와 함께 쓰는 공용 crate), src/, src-tauri/, e2e 등 원본 TS·Tauri 앱. 원본의 원격 기능은 배치 33에서 TS 와 함께 없어집니다. 공용 crate 안의 원격 서버 구현과 taide-model 의 타입, taide-locale 카탈로그의 원격 문구 키는 그대로 둡니다.
- native/vendor 의 fork(eframe 의 web 코드 포함).
- 2026-12-13 수정 lane 이 UI crate 의 데스크톱 공용 코드(터미널 입력, 탐색기, 검색 패널, 편집기 표면 등)에 넣은 수정.
- UI crate 를 앱과 분리한 구조와 native-host feature. 구조를 되돌리는 일은 범위 밖입니다.
- docs/ 의 과거 기록(docs/history, 날짜가 붙은 QA·bug·acknowledge·research 문서, docs/utils 의 날짜별 lane 지시문과 script). 지우지도 고치지도 않습니다. 고치는 문서는 prune-docs 묶음에 적은 것뿐입니다.
- 사용자 데이터: 저장된 설정 파일의 원격 관련 필드와 Keychain 의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native 가 설정을 다시 저장해도 원격 관련 필드가 남아야 합니다(31-B7 의 Tauri v0.3.0 왕복 호환, docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md).

## 파일 삭제 방법
작업자는 파일을 지울 수 없습니다(rm 과 git 상태 변경 금지). 그래서 이렇게 합니다.
1. 지울 파일을 참조하는 곳(mod 선언, #[path], include_str!·include_bytes!, 검사의 경로 상수, script, yml, Cargo.toml 의 path 의존)을 모두 고쳐 그 파일이 빌드와 검사에서 쓰이지 않게 합니다.
2. 지울 파일과 폴더를 QA 문서의 '메인이 지울 파일' 절에 저장소 상대 경로로 한 줄씩 적고, 반환값 unresolved 에 'delete: <경로>' 형식으로 그대로 적습니다. 폴더 전체면 폴더 경로 하나로 적습니다.
3. 메인이 검수 때 git rm 으로 지우고 게이트를 실행합니다. 따라서 '그 파일들이 지워진 뒤에도 통과하는 상태'가 완료 기준입니다. 지울 경로를 가리키는 문자열이 살아 있는 코드·script·yml·toml 에 남아 있으면 안 됩니다.
글꼴: 데스크톱 검사(native/taide-native-app/src/system_fonts.rs 와 ui-fonts.rs 의 검사)가 native/taide-remote-web/web/fonts 의 NotoSansKR-Variable.ttf 와 NotoSansJP-Variable.ttf 를 읽습니다. 메인이 이 두 파일과 라이선스(OFL-NotoSansKR.txt, OFL-NotoSansJP.txt)를 이 worktree 의 native/taide-native-app/tests/fixtures/fonts/ 에 복사해 두었습니다(git status 에 미추적 파일로 보이며 그대로 둡니다). 검사의 경로를 그 위치로 바꿉니다.

## 공용 코드에서 원격 전용 부분을 지우는 조건
- 지우는 것: (a) native/ 아래(vendor 제외)에서 cfg(target_arch = "wasm32") 가 붙은 항목, 그리고 그 짝인 cfg(not(target_arch = "wasm32")) 의 cfg 속성(코드는 남김), Cargo.toml 의 wasm32 target 절. (b) rg 로 저장소 전체를 찾아 native/taide-remote-web 밖에 호출처와 검사가 없는 pub 항목 가운데, git -C <worktree> log 로 원격 lane 의 커밋(메시지에 rw-, remote-web, 원격)이 더한 것이 확인되는 것.
- 지우지 않는 것: 데스크톱 경로에서 쓰이는 것, 호출처가 검사뿐이어도 데스크톱 동작을 검사하는 것, 원격 lane 이전부터 있던 것, 원격 때문에 생겼지만 데스크톱 코드나 검사도 쓰는 추상화(시계·플랫폼 주입 등).
- 판단이 서지 않으면 남기고 QA 의 '남긴 것' 표에 이유를 적습니다. 지나치게 지우는 것보다 남기는 쪽이 안전합니다.

## Cargo
삭제에 따르는 변경만 합니다: native/taide-remote-web 의 Cargo.toml·Cargo.lock 은 '메인이 지울 파일'에 올리고, 앱·UI·editor·terminal·syntax·retained 의 Cargo.toml 에서 원격 서버나 wasm 에서만 쓰이던 의존·feature·target 절을 지웁니다. Cargo.lock 은 이 lane 의 예외 2번 명령으로 다시 쓰고, git -C <worktree> diff -- <Cargo.lock> 에 새로 추가된 [[package]] 와 버전 변경이 없는지 확인해 QA 에 적습니다. 의존을 지워도 되는지 확실하지 않으면(다른 곳에서 쓰는지 rg 로 확인되지 않으면) 남깁니다.

## 검사와 기대값
- 삭제한 기능을 단언하던 검사는 지웁니다(파일 전체면 mod 선언을 지우고 '메인이 지울 파일'에 적음).
- 목록이나 개수에 원격 항목이 들어 있던 검사(설정 section 목록, 명령 표, 문자열 감사, 설정 직렬화 등)는 기대값을 '원격 없음'에 맞게 고치고 QA 에 검사 이름과 바꾼 값을 표로 적습니다.
- 그 밖의 검사 기대값은 바꾸지 않습니다. 원격과 무관한 검사가 삭제 때문에 실패하면 삭제 범위가 잘못된 것이므로 범위를 되돌립니다.
- 개수 대조: 묶음을 시작할 때 앱 lib 와 UI crate 의 검사 개수를 'cargo test … -- --list' 의 마지막 요약 줄로 적고, 지운 검사 개수(모듈 이름 필터를 준 --list 로 셈)를 적고, 묶음 끝의 개수가 '시작 - 지운 것 + 더한 것'과 같은지 확인합니다. 다르면 이름을 찾아 설명합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)의 흔들림을 고치고 있습니다. 이 파일들에서 원격 관련 줄을 지워야 하면 그 줄만 고칩니다. 2026-12-13 CI 에서 흔들린 검사는 일곱 개입니다(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보). 전체 실행에서 이 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기(언어 팝업, 사용자 테마 행), 글꼴 적재(system_fonts.rs 와 ui-fonts.rs 의 제품 코드), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 settings-view.rs 에서 원격 접속 부분만, system_fonts.rs 와 ui-fonts.rs 에서 검사의 글꼴 경로만 고칩니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. 삭제에 따르는 Cargo 변경만 합니다(lane 지시의 Cargo 절). 의존 추가, 버전 변경, feature 추가는 하지 않습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제합니다. 이 crate 안의 파일은 고치지 않고 '메인이 지울 파일'에 올립니다. 이 lane 에서는 'UI crate 를 바꾸면 remote-web wasm check' 규칙을 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 묶음마다 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 로 실행합니다(이름 필터 제한의 예외). (2) Cargo.toml 을 고친 crate 는 --locked 없이 'cargo check --quiet --offline --manifest-path <그 Cargo.toml 절대 경로> --target-dir <lane target>' 를 한 번 실행해 Cargo.lock 을 다시 쓰게 하고, 그 뒤의 모든 명령은 --locked 로 실행합니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts --remote' 와 'bash -n <고친 sh script 절대 경로>' 를 실행해도 됩니다. (4) 삭제한 기능을 단언하던 검사는 지우거나 기대값을 '원격 없음'에 맞게 고칩니다(lane 지시의 '검사와 기대값' 절의 범위 안에서만).

# 이번 묶음 (rw-removal 3/3: prune-docs)
대상 ID: removal-shared-prune, removal-matrix, removal-docs
공용 crate 의 원격 전용 코드를 정리하고 문서를 지금 상태에 맞춥니다. 앞 두 묶음의 QA 를 먼저 읽습니다.

removal-shared-prune: lane 지시의 '공용 코드에서 원격 전용 부분을 지우는 조건'대로 UI·editor·terminal·syntax·retained crate 와 앱을 정리합니다. 지운 항목과 남긴 항목을 표(항목, 파일, 근거)로 적습니다. Cargo.toml 의 wasm 전용 target 절과 의존도 같은 조건으로 지웁니다.
removal-matrix: 기능표의 원격 30행(remote-entry-*, remote-base-*, remote-shell-*, remote-editor-*, remote-explorer-*, remote-git-*, remote-terminal-agent-*, remote-settings-*, remote-preview-*)과 원격 클라이언트 때문에 frozen 인 행을 not-applicable 로 바꾸고 같은 비고를 적습니다. 상단 합계 표는 건드리지 않습니다. 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts --remote' 가 오류 없이 집계하는지 확인하고 출력을 QA 에 적습니다.
removal-docs: 현재 상태를 말하는 문서만 고칩니다. docs/handoff/native-completion/03-architecture.md(crate 목록과 원격 구조), 20-gates-31-33.md(게이트 단계와 원격 관련 조건의 절 끝에 '갱신(2026-12-14)' 줄), 04-rules-and-conventions.md 와 30-pending-permissions.md 의 remote-web 규칙(해당 줄에 '갱신(2026-12-14)'), docs/deployment.md, docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md 와 2026-12-01-native-manual-checksheet.md 의 원격 절(머리에 '2026-12-14 사용자 결정으로 폐기' 한 줄을 더하고 본문은 그대로 둠), THIRD_PARTY_LICENSES.md(원격 웹 번들 전용 고지를 지우고 데스크톱 번들이 실제로 싣는 글꼴·자산의 고지는 남김. docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-preview-entry-entry.md 의 entry-security-5 가 지적한 'egui 기본 글꼴 고지 없음'이 데스크톱 번들에도 해당하는지 확인해, 해당하면 고지를 더하고 근거를 QA 에 적음), 저장소 루트의 README 류에서 native 원격을 말하는 곳.

완료 조건:
- 'rg -n "target_arch = \"wasm32\"" <worktree>/native -g "!native/vendor/**" -g "!native/taide-remote-web/**"' 의 결과가 없거나 남긴 이유가 QA 에 있습니다.
- 앱·UI·editor·terminal·syntax·retained 의 'cargo check --quiet --all-targets'(UI 는 --features native-host,inspection), clippy -D warnings, fmt --check 종료 코드 0, 고친 crate 의 검사 통과, 앱 lib 전체 검사 한 번.
- 세 묶음의 '메인이 지울 파일'을 합친 최종 목록이 이 QA 문서에 있고 unresolved 에 delete: 줄로 모두 있습니다.
- 고친 문서는 prettier 형식을 지킵니다(실행할 수 없으면 '실행하지 않음', 메인이 확인).
QA 문서: docs/quality-assurance/2026-12-14-native-lane-rw-removal-prune-docs.md
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "prune-docs" 입니다.
````

## 4단계: review:rw-removal (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "rw-removal" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 의 기준 커밋 ca93f3c2 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal diff ca93f3c2 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): 
# 이 lane(rw-removal)의 범위
사용자 결정(2026-12-14): native 원격 전체 삭제. 원문과 범위는 docs/acknowledge/2026-12-14-native-remote-removal.md 입니다. 처음에 끝까지 읽습니다. 이 lane 은 native 쪽 원격 접속 기능(브라우저 클라이언트 crate, 앱의 원격 서버, 설정의 원격 접속 항목, 빌드·게이트·CI 단계, 현재 상태를 말하는 문서)을 걷어 내고, 데스크톱 native 앱이 삭제 전과 같은 동작과 같은 검사 결과를 내게 합니다. 새 기능을 만들지 않고 원격과 무관한 코드는 고치지 않습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 결정 문서를 읽습니다. '원본 재현' 기준에서 원격 접속 기능만 사용자 결정으로 예외입니다.

## 지우는 것
1. native/taide-remote-web 전체(tests/browser-probe 포함).
2. native/taide-native-app/src 의 원격 서버 모듈(remote-*.rs 와 그 검사)과 그 배선(lib.rs, application.rs, bootstrap.rs, host.rs, event-relay.rs, application-ports.rs, settings 쪽 등). 이름이나 식별자에 remote 가 있어도 Git 원격 저장소(git remote, 원격 브랜치, fetch·push)는 원격 접속 기능이 아니므로 지우지 않습니다. 파일마다 내용을 읽고 분류합니다.
3. 설정 화면의 원격 접속 항목(UI crate 의 settings 쪽 section·데이터·intent, 앱의 settings ports·integrations 에서 원격 접속을 켜고 포트·비밀번호·접속 링크를 다루는 부분)과 거기서만 쓰는 명령.
4. scripts/build-remote-web.ts, scripts/package-native.ts 의 원격 자산 단계, tools/ 의 m8-remote-rust-*.ts 가운데 native 원격만 대상으로 하는 것(원본 TS·Tauri 원격이 대상이면 남김), package.json 의 관련 script 항목.
5. docs/utils/2026-11-03-native-merge-gate.sh 의 remote-web·remote-web-host·remote-web-probe 단계, docs/utils/2026-12-04-native-lane-acceptance.sh 의 remote-web 절, docs/utils/2026-12-03-native-cargo-audit.sh 의 remote-web lockfile 항목, .github/workflows/ci.yml 과 release.yml 의 wasm32 target·wasm-bindgen 설치·remote fetch·원격 자산 단계.
6. UI·editor·terminal·syntax·retained crate 와 앱에서 원격 클라이언트만 쓰던 코드. 조건은 아래 '공용 코드' 절입니다.

## 지우지 않는 것
- crates/(Tauri 와 함께 쓰는 공용 crate), src/, src-tauri/, e2e 등 원본 TS·Tauri 앱. 원본의 원격 기능은 배치 33에서 TS 와 함께 없어집니다. 공용 crate 안의 원격 서버 구현과 taide-model 의 타입, taide-locale 카탈로그의 원격 문구 키는 그대로 둡니다.
- native/vendor 의 fork(eframe 의 web 코드 포함).
- 2026-12-13 수정 lane 이 UI crate 의 데스크톱 공용 코드(터미널 입력, 탐색기, 검색 패널, 편집기 표면 등)에 넣은 수정.
- UI crate 를 앱과 분리한 구조와 native-host feature. 구조를 되돌리는 일은 범위 밖입니다.
- docs/ 의 과거 기록(docs/history, 날짜가 붙은 QA·bug·acknowledge·research 문서, docs/utils 의 날짜별 lane 지시문과 script). 지우지도 고치지도 않습니다. 고치는 문서는 prune-docs 묶음에 적은 것뿐입니다.
- 사용자 데이터: 저장된 설정 파일의 원격 관련 필드와 Keychain 의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native 가 설정을 다시 저장해도 원격 관련 필드가 남아야 합니다(31-B7 의 Tauri v0.3.0 왕복 호환, docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md).

## 파일 삭제 방법
작업자는 파일을 지울 수 없습니다(rm 과 git 상태 변경 금지). 그래서 이렇게 합니다.
1. 지울 파일을 참조하는 곳(mod 선언, #[path], include_str!·include_bytes!, 검사의 경로 상수, script, yml, Cargo.toml 의 path 의존)을 모두 고쳐 그 파일이 빌드와 검사에서 쓰이지 않게 합니다.
2. 지울 파일과 폴더를 QA 문서의 '메인이 지울 파일' 절에 저장소 상대 경로로 한 줄씩 적고, 반환값 unresolved 에 'delete: <경로>' 형식으로 그대로 적습니다. 폴더 전체면 폴더 경로 하나로 적습니다.
3. 메인이 검수 때 git rm 으로 지우고 게이트를 실행합니다. 따라서 '그 파일들이 지워진 뒤에도 통과하는 상태'가 완료 기준입니다. 지울 경로를 가리키는 문자열이 살아 있는 코드·script·yml·toml 에 남아 있으면 안 됩니다.
글꼴: 데스크톱 검사(native/taide-native-app/src/system_fonts.rs 와 ui-fonts.rs 의 검사)가 native/taide-remote-web/web/fonts 의 NotoSansKR-Variable.ttf 와 NotoSansJP-Variable.ttf 를 읽습니다. 메인이 이 두 파일과 라이선스(OFL-NotoSansKR.txt, OFL-NotoSansJP.txt)를 이 worktree 의 native/taide-native-app/tests/fixtures/fonts/ 에 복사해 두었습니다(git status 에 미추적 파일로 보이며 그대로 둡니다). 검사의 경로를 그 위치로 바꿉니다.

## 공용 코드에서 원격 전용 부분을 지우는 조건
- 지우는 것: (a) native/ 아래(vendor 제외)에서 cfg(target_arch = "wasm32") 가 붙은 항목, 그리고 그 짝인 cfg(not(target_arch = "wasm32")) 의 cfg 속성(코드는 남김), Cargo.toml 의 wasm32 target 절. (b) rg 로 저장소 전체를 찾아 native/taide-remote-web 밖에 호출처와 검사가 없는 pub 항목 가운데, git -C <worktree> log 로 원격 lane 의 커밋(메시지에 rw-, remote-web, 원격)이 더한 것이 확인되는 것.
- 지우지 않는 것: 데스크톱 경로에서 쓰이는 것, 호출처가 검사뿐이어도 데스크톱 동작을 검사하는 것, 원격 lane 이전부터 있던 것, 원격 때문에 생겼지만 데스크톱 코드나 검사도 쓰는 추상화(시계·플랫폼 주입 등).
- 판단이 서지 않으면 남기고 QA 의 '남긴 것' 표에 이유를 적습니다. 지나치게 지우는 것보다 남기는 쪽이 안전합니다.

## Cargo
삭제에 따르는 변경만 합니다: native/taide-remote-web 의 Cargo.toml·Cargo.lock 은 '메인이 지울 파일'에 올리고, 앱·UI·editor·terminal·syntax·retained 의 Cargo.toml 에서 원격 서버나 wasm 에서만 쓰이던 의존·feature·target 절을 지웁니다. Cargo.lock 은 이 lane 의 예외 2번 명령으로 다시 쓰고, git -C <worktree> diff -- <Cargo.lock> 에 새로 추가된 [[package]] 와 버전 변경이 없는지 확인해 QA 에 적습니다. 의존을 지워도 되는지 확실하지 않으면(다른 곳에서 쓰는지 rg 로 확인되지 않으면) 남깁니다.

## 검사와 기대값
- 삭제한 기능을 단언하던 검사는 지웁니다(파일 전체면 mod 선언을 지우고 '메인이 지울 파일'에 적음).
- 목록이나 개수에 원격 항목이 들어 있던 검사(설정 section 목록, 명령 표, 문자열 감사, 설정 직렬화 등)는 기대값을 '원격 없음'에 맞게 고치고 QA 에 검사 이름과 바꾼 값을 표로 적습니다.
- 그 밖의 검사 기대값은 바꾸지 않습니다. 원격과 무관한 검사가 삭제 때문에 실패하면 삭제 범위가 잘못된 것이므로 범위를 되돌립니다.
- 개수 대조: 묶음을 시작할 때 앱 lib 와 UI crate 의 검사 개수를 'cargo test … -- --list' 의 마지막 요약 줄로 적고, 지운 검사 개수(모듈 이름 필터를 준 --list 로 셈)를 적고, 묶음 끝의 개수가 '시작 - 지운 것 + 더한 것'과 같은지 확인합니다. 다르면 이름을 찾아 설명합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)의 흔들림을 고치고 있습니다. 이 파일들에서 원격 관련 줄을 지워야 하면 그 줄만 고칩니다. 2026-12-13 CI 에서 흔들린 검사는 일곱 개입니다(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보). 전체 실행에서 이 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기(언어 팝업, 사용자 테마 행), 글꼴 적재(system_fonts.rs 와 ui-fonts.rs 의 제품 코드), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 settings-view.rs 에서 원격 접속 부분만, system_fonts.rs 와 ui-fonts.rs 에서 검사의 글꼴 경로만 고칩니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 삭제 범위를 벗어난 변경(원격과 무관한 코드나 검사 기대값의 변경, crates/·src/·src-tauri/·native/vendor 변경, 의존 추가나 버전 변경), 데스크톱 동작 변화, 사용자 데이터(설정의 원격 필드, Keychain 항목)를 지우는 코드, 지울 파일을 아직 참조하는 살아 있는 코드, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 5단계: fix:rw-removal (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-removal" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal (브랜치 lane/rw-removal) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 만 씁니다.
- 다른 lane(fix-desktop-flaky, fix-desktop-3)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(rw-removal)의 범위
사용자 결정(2026-12-14): native 원격 전체 삭제. 원문과 범위는 docs/acknowledge/2026-12-14-native-remote-removal.md 입니다. 처음에 끝까지 읽습니다. 이 lane 은 native 쪽 원격 접속 기능(브라우저 클라이언트 crate, 앱의 원격 서버, 설정의 원격 접속 항목, 빌드·게이트·CI 단계, 현재 상태를 말하는 문서)을 걷어 내고, 데스크톱 native 앱이 삭제 전과 같은 동작과 같은 검사 결과를 내게 합니다. 새 기능을 만들지 않고 원격과 무관한 코드는 고치지 않습니다. 대상은 기능표 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 이 지시와 결정 문서를 읽습니다. '원본 재현' 기준에서 원격 접속 기능만 사용자 결정으로 예외입니다.

## 지우는 것
1. native/taide-remote-web 전체(tests/browser-probe 포함).
2. native/taide-native-app/src 의 원격 서버 모듈(remote-*.rs 와 그 검사)과 그 배선(lib.rs, application.rs, bootstrap.rs, host.rs, event-relay.rs, application-ports.rs, settings 쪽 등). 이름이나 식별자에 remote 가 있어도 Git 원격 저장소(git remote, 원격 브랜치, fetch·push)는 원격 접속 기능이 아니므로 지우지 않습니다. 파일마다 내용을 읽고 분류합니다.
3. 설정 화면의 원격 접속 항목(UI crate 의 settings 쪽 section·데이터·intent, 앱의 settings ports·integrations 에서 원격 접속을 켜고 포트·비밀번호·접속 링크를 다루는 부분)과 거기서만 쓰는 명령.
4. scripts/build-remote-web.ts, scripts/package-native.ts 의 원격 자산 단계, tools/ 의 m8-remote-rust-*.ts 가운데 native 원격만 대상으로 하는 것(원본 TS·Tauri 원격이 대상이면 남김), package.json 의 관련 script 항목.
5. docs/utils/2026-11-03-native-merge-gate.sh 의 remote-web·remote-web-host·remote-web-probe 단계, docs/utils/2026-12-04-native-lane-acceptance.sh 의 remote-web 절, docs/utils/2026-12-03-native-cargo-audit.sh 의 remote-web lockfile 항목, .github/workflows/ci.yml 과 release.yml 의 wasm32 target·wasm-bindgen 설치·remote fetch·원격 자산 단계.
6. UI·editor·terminal·syntax·retained crate 와 앱에서 원격 클라이언트만 쓰던 코드. 조건은 아래 '공용 코드' 절입니다.

## 지우지 않는 것
- crates/(Tauri 와 함께 쓰는 공용 crate), src/, src-tauri/, e2e 등 원본 TS·Tauri 앱. 원본의 원격 기능은 배치 33에서 TS 와 함께 없어집니다. 공용 crate 안의 원격 서버 구현과 taide-model 의 타입, taide-locale 카탈로그의 원격 문구 키는 그대로 둡니다.
- native/vendor 의 fork(eframe 의 web 코드 포함).
- 2026-12-13 수정 lane 이 UI crate 의 데스크톱 공용 코드(터미널 입력, 탐색기, 검색 패널, 편집기 표면 등)에 넣은 수정.
- UI crate 를 앱과 분리한 구조와 native-host feature. 구조를 되돌리는 일은 범위 밖입니다.
- docs/ 의 과거 기록(docs/history, 날짜가 붙은 QA·bug·acknowledge·research 문서, docs/utils 의 날짜별 lane 지시문과 script). 지우지도 고치지도 않습니다. 고치는 문서는 prune-docs 묶음에 적은 것뿐입니다.
- 사용자 데이터: 저장된 설정 파일의 원격 관련 필드와 Keychain 의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native 가 설정을 다시 저장해도 원격 관련 필드가 남아야 합니다(31-B7 의 Tauri v0.3.0 왕복 호환, docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md).

## 파일 삭제 방법
작업자는 파일을 지울 수 없습니다(rm 과 git 상태 변경 금지). 그래서 이렇게 합니다.
1. 지울 파일을 참조하는 곳(mod 선언, #[path], include_str!·include_bytes!, 검사의 경로 상수, script, yml, Cargo.toml 의 path 의존)을 모두 고쳐 그 파일이 빌드와 검사에서 쓰이지 않게 합니다.
2. 지울 파일과 폴더를 QA 문서의 '메인이 지울 파일' 절에 저장소 상대 경로로 한 줄씩 적고, 반환값 unresolved 에 'delete: <경로>' 형식으로 그대로 적습니다. 폴더 전체면 폴더 경로 하나로 적습니다.
3. 메인이 검수 때 git rm 으로 지우고 게이트를 실행합니다. 따라서 '그 파일들이 지워진 뒤에도 통과하는 상태'가 완료 기준입니다. 지울 경로를 가리키는 문자열이 살아 있는 코드·script·yml·toml 에 남아 있으면 안 됩니다.
글꼴: 데스크톱 검사(native/taide-native-app/src/system_fonts.rs 와 ui-fonts.rs 의 검사)가 native/taide-remote-web/web/fonts 의 NotoSansKR-Variable.ttf 와 NotoSansJP-Variable.ttf 를 읽습니다. 메인이 이 두 파일과 라이선스(OFL-NotoSansKR.txt, OFL-NotoSansJP.txt)를 이 worktree 의 native/taide-native-app/tests/fixtures/fonts/ 에 복사해 두었습니다(git status 에 미추적 파일로 보이며 그대로 둡니다). 검사의 경로를 그 위치로 바꿉니다.

## 공용 코드에서 원격 전용 부분을 지우는 조건
- 지우는 것: (a) native/ 아래(vendor 제외)에서 cfg(target_arch = "wasm32") 가 붙은 항목, 그리고 그 짝인 cfg(not(target_arch = "wasm32")) 의 cfg 속성(코드는 남김), Cargo.toml 의 wasm32 target 절. (b) rg 로 저장소 전체를 찾아 native/taide-remote-web 밖에 호출처와 검사가 없는 pub 항목 가운데, git -C <worktree> log 로 원격 lane 의 커밋(메시지에 rw-, remote-web, 원격)이 더한 것이 확인되는 것.
- 지우지 않는 것: 데스크톱 경로에서 쓰이는 것, 호출처가 검사뿐이어도 데스크톱 동작을 검사하는 것, 원격 lane 이전부터 있던 것, 원격 때문에 생겼지만 데스크톱 코드나 검사도 쓰는 추상화(시계·플랫폼 주입 등).
- 판단이 서지 않으면 남기고 QA 의 '남긴 것' 표에 이유를 적습니다. 지나치게 지우는 것보다 남기는 쪽이 안전합니다.

## Cargo
삭제에 따르는 변경만 합니다: native/taide-remote-web 의 Cargo.toml·Cargo.lock 은 '메인이 지울 파일'에 올리고, 앱·UI·editor·terminal·syntax·retained 의 Cargo.toml 에서 원격 서버나 wasm 에서만 쓰이던 의존·feature·target 절을 지웁니다. Cargo.lock 은 이 lane 의 예외 2번 명령으로 다시 쓰고, git -C <worktree> diff -- <Cargo.lock> 에 새로 추가된 [[package]] 와 버전 변경이 없는지 확인해 QA 에 적습니다. 의존을 지워도 되는지 확실하지 않으면(다른 곳에서 쓰는지 rg 로 확인되지 않으면) 남깁니다.

## 검사와 기대값
- 삭제한 기능을 단언하던 검사는 지웁니다(파일 전체면 mod 선언을 지우고 '메인이 지울 파일'에 적음).
- 목록이나 개수에 원격 항목이 들어 있던 검사(설정 section 목록, 명령 표, 문자열 감사, 설정 직렬화 등)는 기대값을 '원격 없음'에 맞게 고치고 QA 에 검사 이름과 바꾼 값을 표로 적습니다.
- 그 밖의 검사 기대값은 바꾸지 않습니다. 원격과 무관한 검사가 삭제 때문에 실패하면 삭제 범위가 잘못된 것이므로 범위를 되돌립니다.
- 개수 대조: 묶음을 시작할 때 앱 lib 와 UI crate 의 검사 개수를 'cargo test … -- --list' 의 마지막 요약 줄로 적고, 지운 검사 개수(모듈 이름 필터를 준 --list 로 셈)를 적고, 묶음 끝의 개수가 '시작 - 지운 것 + 더한 것'과 같은지 확인합니다. 다르면 이름을 찾아 설명합니다.

## 경계
- fix-desktop-flaky lane 이 앱 lib 의 실제 App 검사(application-git-base-tests.rs, application-ipc-sync-tests.rs, application-shell-layout-tests.rs, application-settings-plugins-tests.rs, application-startup-tests.rs, editor-completion-consumer-tests.rs, editor-completion-emmet-consumer-tests.rs)의 흔들림을 고치고 있습니다. 이 파일들에서 원격 관련 줄을 지워야 하면 그 줄만 고칩니다. 2026-12-13 CI 에서 흔들린 검사는 일곱 개입니다(git 충돌 파일, ipc_sync 닫힌 프로젝트, pane 분할선 끌기, vsix 가져오기, 아웃라인 workspace 심볼, emmet 기존 후보, ai_inline 선택 후보). 전체 실행에서 이 가운데 하나가 실패하면 단독으로 한 번 다시 실행해 구분하고 QA 에 적습니다.
- fix-desktop-3 lane 이 editor-ai-edit.rs, 검색 패널의 바꾸기 알림, UI crate 의 explorer.rs 헤더·shell.rs·settings-view.rs 그리기(언어 팝업, 사용자 테마 행), 글꼴 적재(system_fonts.rs 와 ui-fonts.rs 의 제품 코드), preview_spreadsheet_html.rs 를 고칩니다. 이 lane 은 settings-view.rs 에서 원격 접속 부분만, system_fonts.rs 와 ui-fonts.rs 에서 검사의 글꼴 경로만 고칩니다.
- docs/HANDOFF.md, docs/PROCESS.md, docs/GUIDE.md 와 기능표 상단 합계 표는 메인이 고칩니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-removal 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal" 형태, 한 번에 하나, --quiet. 삭제에 따르는 Cargo 변경만 합니다(lane 지시의 Cargo 절). 의존 추가, 버전 변경, feature 추가는 하지 않습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 은 2026-12-14 사용자 결정으로 삭제합니다. 이 crate 안의 파일은 고치지 않고 '메인이 지울 파일'에 올립니다. 이 lane 에서는 'UI crate 를 바꾸면 remote-web wasm check' 규칙을 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-removal 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): (1) 앱 lib 전체 검사를 묶음마다 끝에 한 번 'cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <절대 규칙의 휴지통 검사 3개>' 로 실행합니다(이름 필터 제한의 예외). (2) Cargo.toml 을 고친 crate 는 --locked 없이 'cargo check --quiet --offline --manifest-path <그 Cargo.toml 절대 경로> --target-dir <lane target>' 를 한 번 실행해 Cargo.lock 을 다시 쓰게 하고, 그 뒤의 모든 명령은 --locked 로 실행합니다. (3) 'bun <worktree>/docs/utils/2026-11-30-native-matrix-count.ts --remote' 와 'bash -n <고친 sh script 절대 경로>' 를 실행해도 됩니다. (4) 삭제한 기능을 단언하던 검사는 지우거나 기대값을 '원격 없음'에 맞게 고칩니다(lane 지시의 '검사와 기대값' 절의 범위 안에서만).

# 수정 (rw-removal lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-12-14-native-lane-rw-removal-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-removal/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-14)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
