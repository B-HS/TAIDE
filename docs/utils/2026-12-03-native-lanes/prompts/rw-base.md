# lane rw-base 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-03-native-lanes/rw-base.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-03-native-lanes/rw-base.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `BASE_COMMIT`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-base`(브랜치 `lane/rw-base`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:rw-base:b1 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-base" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base (브랜치 lane/rw-base) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/HANDOFF.md 는 읽지 않습니다.
# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.

# 이번 묶음 (rw-base 1/4: b1)
대상 ID: remote-web-B1
사양(docs/research/2026-12-03-native-remote-web-unfreeze-spec.md) 6.1절 표의 B1 행(셸 프레임과 surfaces 골격)입니다. 아래는 그 행을 옮긴 것이고, 사양 본문과 다르면 사양이 맞습니다.
대상 파일: 신규 `src/remote-surfaces.rs`(`RemoteSurfaces`: `ShellSurfaces`·하위 5개 trait, 영역 필드 블록), 신규 `src/remote-domains/{shell,editor,explorer_search,git,terminal_agent,settings,preview,commands}.rs`(영역별 `State`·`apply_intent` 틀), `src/web-entry.rs`(제품 `CanvasContents`), `src/lib.rs`(영역 모듈과 B2~B4가 채울 `channels`·`web_fonts`·`browser_platform` 모듈을 미리 등록, 6.2절)
완료 조건: (1) `NativeShell::show`가 `BrowserShell` snapshot으로 레일·슬롯·탭 바를 그림. (2) `ShellIntent` 최상위 32개를 exhaustive match로 처리: 영역 밖 24개는 B1이 직접 연결(`Mutate` → `BrowserShell::mutate`, 원본이 서버 거부 명령을 부르는 `RevealPath`·`OpenPath`·`MoveTabToWindow`는 원본처럼 같은 명령을 보내 `Forbidden` 오류 toast를 보임(원본: `src/widgets/explorer/explorer-container.tsx` 208행 `systemRevealPath(...).catch(notifyError)`, `src/widgets/editor-pane/editor-pane.tsx` 407행 `systemOpenPath(...).catch(...toast.error...)`, `src/widgets/editor-area/pane-tab-bar.tsx` 120행 `moveTabToWindow(..., { onError: notifyError })`), 원본 대화상자가 `null`인 `OpenFolder`만 아무 일도 하지 않음, 화면이 필요한 `OpenProjectByPath`·`OpenWelcome`·`RequestCloseTab(s)`·그룹·표시 대화상자 변형은 C1·C2가 채울 shell 영역 함수로 넘김), 영역 변형 8개는 `remote-domains/<영역>.rs`의 `apply_intent`로 넘김. 각 `apply_intent`는 중첩 `Intent`의 remote-web 빌드 변형(3.3절: 69개)을 빠짐없이 나열한 match이고, 아직 연결하지 않은 arm은 그 영역 lane이 채웁니다. B1이 바로 연결하는 중첩 변형은 이미 remote-web에 화면이 있는 `commands::Intent::OpenKeybindings`(`browser-editor.rs` `open_keybindings` 146행)와 `settings::Intent::OpenSettings`·`OpenSettingsFile`(`show_settings` 321행, `app-file-opens.rs`)입니다. (3) 기존 파일 편집·설정 화면이 탭 내용으로 연결됨
검사: 공통 + host target 검사: snapshot 고정값으로 `NativeShell::show` 1프레임 렌더, 영역 밖 24개 변형 → 명령 이름·인자 표 검사. 여기에 사양 6.1절의 공통 검사를 모두 더합니다.
선행: A1, D4. 선행 묶음의 결과가 이 worktree 에 없으면 구현하지 말고 그 사실을 unresolved 에 적습니다.
크기(사양의 추정): 큼(새 코드 약 1,500줄 이상, 데스크톱 `AppSurfaces` 대응)
QA 문서: docs/quality-assurance/<날짜>-native-lane-rw-base-b1.md. 기능표는 공통 배경의 D10 을 따릅니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-12-04-native-lane-rw-base-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-04)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "b1" 입니다.
````

## 2단계: impl:rw-base:b2 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-base" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base (브랜치 lane/rw-base) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/HANDOFF.md 는 읽지 않습니다.
# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.

# 이번 묶음 (rw-base 2/4: b2)
대상 ID: remote-web-B2
사양(docs/research/2026-12-03-native-remote-web-unfreeze-spec.md) 6.1절 표의 B2 행(채널)입니다. 아래는 그 행을 옮긴 것이고, 사양 본문과 다르면 사양이 맞습니다.
대상 파일: `src/browser.rs`, `src/browser-shell.rs`, `src/channels.rs`(B1이 등록한 빈 모듈)
완료 조건: 채널 id 할당과 `__CHANNEL__:<id>` 인자, `ChannelJson`·`ChannelBinary`·`ChannelEnd`를 구독자에게 index 순서로 전달, 연결 끊김 때 구독 종료
검사: 공통 + host target 단위 검사(순서·종료·끊김). 여기에 사양 6.1절의 공통 검사를 모두 더합니다.
선행: B1. 선행 묶음의 결과가 이 worktree 에 없으면 구현하지 말고 그 사실을 unresolved 에 적습니다.
크기(사양의 추정): 중간(약 300줄)
QA 문서: docs/quality-assurance/<날짜>-native-lane-rw-base-b2.md. 기능표는 공통 배경의 D10 을 따릅니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-12-04-native-lane-rw-base-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-04)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "b2" 입니다.
````

## 3단계: impl:rw-base:b3 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-base" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base (브랜치 lane/rw-base) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/HANDOFF.md 는 읽지 않습니다.
# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.

# 이번 묶음 (rw-base 3/4: b3)
대상 ID: remote-web-B3
사양(docs/research/2026-12-03-native-remote-web-unfreeze-spec.md) 6.1절 표의 B3 행(글꼴)입니다. 아래는 그 행을 옮긴 것이고, 사양 본문과 다르면 사양이 맞습니다.
대상 파일: `src/web-fonts.rs`(B1이 등록한 빈 모듈), `web/` 글꼴 자산, `THIRD_PARTY_LICENSES.md`, `.prettierignore`(필요 시)
완료 조건: 한국어·일본어·codicon이 그려짐(브라우저 실기), 데스크톱과 같은 family 이름
검사: 공통 + 체크시트 실기. 여기에 사양 6.1절의 공통 검사를 모두 더합니다.
선행: B1, D5. 선행 묶음의 결과가 이 worktree 에 없으면 구현하지 말고 그 사실을 unresolved 에 적습니다.
크기(사양의 추정): 중간(코드 약 200줄 + 자산·라이선스)
QA 문서: docs/quality-assurance/<날짜>-native-lane-rw-base-b3.md. 기능표는 공통 배경의 D10 을 따릅니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-12-04-native-lane-rw-base-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-04)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "b3" 입니다.
````

## 4단계: impl:rw-base:b4 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-base" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base (브랜치 lane/rw-base) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/HANDOFF.md 는 읽지 않습니다.
# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.

# 이번 묶음 (rw-base 4/4: b4)
대상 ID: remote-web-B4
사양(docs/research/2026-12-03-native-remote-web-unfreeze-spec.md) 6.1절 표의 B4 행(브라우저 경로)입니다. 아래는 그 행을 옮긴 것이고, 사양 본문과 다르면 사양이 맞습니다.
대상 파일: `src/browser-platform.rs`(B1이 등록한 빈 모듈), `src/remote-domains/shell.rs`(`CopyText` arm), `Cargo.toml` web-sys feature
완료 조건: 외부 URL `window.open`, 클립보드 능력 판정(없으면 원본처럼 터미널 메뉴 비활성, 1.5절 5번), `ShellIntent::CopyText`를 `navigator.clipboard.writeText`로 쓰고 클립보드가 없거나 실패하면 `common.copyFailed` 오류 toast(1.5절 9번, 메뉴는 숨기지 않음), 재연결 뒤 영역별 `reconnect()` 호출, OS 알림·성능 기록 없음
검사: 공통. 여기에 사양 6.1절의 공통 검사를 모두 더합니다.
선행: B1. 선행 묶음의 결과가 이 worktree 에 없으면 구현하지 말고 그 사실을 unresolved 에 적습니다.
크기(사양의 추정): 작음~중간(약 200줄, web-sys feature 추가는 lock 불변, 7.2절)
QA 문서: docs/quality-assurance/<날짜>-native-lane-rw-base-b4.md. 기능표는 공통 배경의 D10 을 따릅니다.
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-12-04-native-lane-rw-base-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-04)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "b4" 입니다.
````

## 5단계: review:rw-base (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "rw-base" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 의 기준 커밋 BASE_COMMIT 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base diff BASE_COMMIT --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, 사양 7.2절 표 밖의 Cargo 변경, 공통 배경의 허용 범위를 넘는 remote-web 변경과 네트워크 사용, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 6단계: fix:rw-base (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "rw-base" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/rw-base (브랜치 lane/rw-base) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 만 씁니다.
- 다른 lane(없음)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/HANDOFF.md 는 읽지 않습니다.
# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
# 이 lane(rw-base)의 범위
사양 6.1절의 lane B(B1, B2, B3, B4)입니다. 묶음은 위에서부터 직렬로 합니다.
시작 순서와 동시 실행 제약은 사양 6.2·6.3절입니다. lock 을 바꾸는 묶음(A1, D3, G1, I3, web-time 을 택한 D1)은 다른 lane 의 같은 종류 묶음과 동시에 돌지 않습니다(메인이 순서를 잡음).
idStatus 의 id 는 remote-web-<묶음 번호> 로 적습니다. 묶음이 끝나도 브라우저 실기가 남으면 partial 로 적고 남은 실기 항목을 remaining 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/rw-base status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/rw-base 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 사양 7.2절 표에 적힌 변경만, 그 절의 lock 갱신 절차로 합니다. 표에 없는 새 외부 의존이나 버전 변경이 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native/taide-remote-web 의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 이 lane 은 그 crate 의 소스·Cargo.toml·lockfile 을 공통 배경에 적힌 범위 안에서 바꿉니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 묶음 b3 에서만 Noto Sans KR 과 Noto Sans JP 글꼴 파일과 라이선스 전문을 공식 배포처에서 받는 네트워크 사용을 허용합니다. 받은 URL·버전·SHA-256 을 QA 와 저장소에 기록합니다. 그 밖의 네트워크 사용은 금지입니다.

# 수정 (rw-base lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-12-04-native-lane-rw-base-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/rw-base/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-04)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
