# lane ai-providers 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/ai-providers.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/ai-providers.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `b079365b`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers`(브랜치 `lane/ai-providers`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:ai-providers:core (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "ai-providers" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers (브랜치 lane/ai-providers) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(ai-providers)의 범위
사용자가 2026-12-15 에 설정 화면 AI 구역을 보고 지시한 건입니다(user-15). 사용자 문장: "AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어". 원본(Tauri 앱)의 provider 는 Ollama Cloud, Codex, oMLX 세 가지이고 Anthropic 과 Gemini 는 원본에 없는 새 기능입니다. 메인이 정한 범위와 API 선택의 근거는 docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md 에 있습니다. 구현 전에 그 문서를 끝까지 읽습니다.

이 lane 은 공용 crate(루트 workspace 의 crates/taide-model, taide-infra, taide-ai, taide-locale 과 그 변경 때문에 컴파일이 깨지는 crate)와 native(native/taide-native-ui, native/taide-native-app)를 함께 고칩니다. 원격은 2026-12-14 에 삭제됐으므로 원격 사양과 원격 진입 경로는 해당 없습니다. GUI 는 실행하지 않습니다.

## 기존 구조 (먼저 읽을 파일)
- crates/taide-model/src/ai.rs: AiProviderId(serde camelCase), AiTokenStatus, 요청·응답 타입.
- crates/taide-infra/src/secret.rs: SecretAccount 와 as_str(Keychain 계정 이름). crates/taide-infra/src/redact.rs: mask_provider_error.
- crates/taide-ai/src/providers/mod.rs: AiProviderClient(list_models, complete, instruct), provider_http_error, provider_transport_error, post_json_and_parse. providers/ollama.rs 가 가장 단순한 본보기입니다(상수, 요청 body 함수, 응답 추출 함수, fail_on_truncation, 한국어 이름의 단위 검사). providers/omlx.rs 는 base_url 을 필드로 갖는 본보기입니다.
- crates/taide-ai/src/service.rs: provider_account, token_status, set_token, clear_token, ResolvedAiProvider, resolve_provider.
- crates/taide-runtime/src/ai_actions.rs: 앱이 부르는 진입 함수. HTTP 클라이언트는 outbound_http_client(HttpClientProfile::Api).
- crates/taide-locale/resources/locales/en.json·ko.json·ja.json 과 crates/taide-locale/src/service.rs 의 키 목록.
- native/taide-native-ui/src/settings-sections-view.rs(AI_PROVIDERS, AI 구역 토큰 행, provider·model 선택), settings-sections-data.rs(provider_index, PROVIDER_COUNT, ai_models), settings-controls.rs.
- native/taide-native-app/src/editor-ai-completion.rs(토큰 상태 판정, account), editor-ai-edit.rs(account).

## 루트 workspace 명령
공용 crate 와 src-tauri 는 루트 workspace(이 worktree 의 Cargo.toml)에 있습니다. cargo 는 --manifest-path <worktree>/Cargo.toml -p <crate> 형태로 부르고 target 은 이 lane 전용 target 을 그대로 씁니다(규칙의 --locked --offline --target-dir 꼬리 유지). 루트 workspace 의 rustfmt·clippy 설정은 native 와 다를 수 있으니 고친 crate 마다 fmt --check 와 clippy -D warnings 를 따로 돌립니다. src-tauri(패키지 이름 taide)의 첫 빌드는 오래 걸립니다.

## 경계
- 같은 시간에 fix-desktop-12(편집기 컨텍스트 메뉴·메뉴 아이콘 제거·스크롤 막대·겹침 위젯 커서), fix-desktop-13(버튼 정렬 전수 점검과 가운데 안내 화면. 설정 화면의 버튼도 대상), fix-desktop-15(단축키 정의·판정·dispatch) lane 이 native 를 고치고 있습니다. 분할선과 slot 헤더 끌기(fix-desktop-14)는 이 기준 커밋에 이미 병합돼 있습니다. 이 lane 은 settings-sections-view.rs 에서 AI 구역(토큰 행, provider·model 선택)만 고치고 다른 구역의 버튼·간격·정렬은 건드리지 않습니다.
- src/(Tauri 화면)는 생성 파일 src/shared/api/bindings.ts 갱신과, 그 때문에 타입이 깨지는 곳의 최소 수정만 합니다. Tauri 설정 화면에 provider 행을 더하지 않습니다.
- native/vendor 는 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 필요한 crate(reqwest, serde, serde_json, futures-util)는 taide-ai 에 이미 있습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 기능(AI provider 두 개)을 더합니다. "새 기능·디자인 추가 금지"는 이 lane 지시가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate(crates/)와 src-tauri, 생성 파일 src/shared/api/bindings.ts 를 묶음 지시의 범위 안에서 고칠 수 있습니다. 검사에서 127.0.0.1 임시 포트의 loopback 연결은 허용합니다(외부 주소로 나가는 요청, 실제 API key, 실제 Keychain 은 금지). API 의 요청·응답 형태는 이 지시문에 적힌 것만 씁니다. 지시문에 없는 필드·헤더·엔드포인트가 필요해 보이면 추측으로 더하지 말고 unresolved 에 적습니다. API key 는 어떤 로그·오류·검사 출력에도 남기지 않고, 검사에는 지어낸 문자열만 씁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 native UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.

# 이번 묶음 (ai-providers 1/2: core)
대상 ID: user-15-model, user-15-anthropic, user-15-gemini, user-15-compat
공용 crate 에 provider 두 개를 더하고, 그 변경으로 깨지는 모든 곳(루트 workspace, native, 생성 바인딩)을 다시 통과시킵니다. 화면에 행을 더하는 일은 다음 묶음입니다.

할 일:
1. taide-model: AiProviderId 에 Anthropic, Gemini 를 끝에 더합니다(직렬화 값 anthropic, gemini). AiTokenStatus 에 anthropic, gemini 필드를 더합니다. 기존 값의 직렬화가 바뀌지 않음을 검사로 고정합니다.
2. taide-infra: SecretAccount 에 AiAnthropic("ai-anthropic"), AiGemini("ai-gemini")를 더합니다. redact.rs 의 mask_provider_error 가 두 회사의 키 모양("sk-ant-" 로 시작하는 긴 문자열, "AIza" 로 시작하는 39자 문자열)을 가리는지 검사를 먼저 쓰고, 가리지 못하면 고칩니다. 검사에 쓰는 키는 실제 키가 아닌 지어낸 문자열입니다.
3. taide-ai: 아래 두 provider 를 구현하고 providers/mod.rs 와 service.rs(provider_account, token_status, set_token, ResolvedAiProvider, resolve_provider)에 연결합니다. set_token 은 Ollama Cloud 와 같이 빈 값만 거절하고 서버 확인 없이 저장합니다. 키가 없을 때의 오류 문구는 기존 provider 의 것과 같은 형태(AppError::InvalidArgument)로 둡니다.
4. 모델 id 는 사용자가 설정에 적을 수 있는 문자열입니다. URL 경로에 format! 으로 그대로 이어 붙이지 않습니다. reqwest::Url 의 path_segments_mut 로 조각을 붙이거나(슬래시·물음표·샵이 인코딩되고 점 두 개 조각은 버려짐), 허용 문자가 아니면 AppError::InvalidArgument 로 거절합니다. "../x?y#z" 같은 값이 다른 경로나 쿼리로 해석되지 않음을 검사로 고정합니다.
5. taide-locale: en.json·ko.json·ja.json 에 "settings.aiProviderAnthropic": "Anthropic", "settings.aiProviderGemini": "Gemini" 를 정렬 순서에 맞게 더하고, crates/taide-locale/src/service.rs 의 키 목록에도 같은 규칙으로 더합니다. 그 밖의 새 문구는 만들지 않습니다.
6. 루트 workspace 에서 이 변경으로 컴파일이 깨지는 곳(taide-settings, taide-sync, taide-runtime, src-tauri 의 match·검사·주석의 계정 수)을 고칩니다. 동작을 바꾸지 않고 새 값을 받아들이는 최소 수정입니다. src-tauri/src/remote_gateway.rs 의 원격 거부 목록은 provider 인자로 판정하므로 새 provider 도 같은 거부를 받는지 기존 검사로 확인합니다.
7. 생성 바인딩: cargo test --manifest-path <worktree>/Cargo.toml -p taide --lib typescript_바인딩을_생성한다 로 src/shared/api/bindings.ts 를 다시 만듭니다. diff 가 AiProviderId 와 AiTokenStatus 두 곳뿐인지 git diff 로 확인합니다(다른 줄이 바뀌면 원인을 QA 에 적음). worktree 에는 node_modules 가 없어 TS 검사를 돌릴 수 없으므로, src/ 에서 AiProviderId·AiTokenStatus·aiTokenStatus 를 쓰는 곳을 grep 으로 모두 읽어 타입이 깨질 곳(전체 필드를 적는 객체 리터럴, Record<AiProviderId, ...>, 빠짐없는 switch)을 찾아 최소로 고치고 QA 에 목록을 적습니다. 메인이 병합 때 bun run typecheck·test 를 돌립니다.
8. native: enum 이 늘어 깨지는 match(settings-sections-data.rs 의 provider_index 와 PROVIDER_COUNT, settings-sections-view.rs 의 is_configured, 앱 editor-ai-completion.rs·editor-ai-edit.rs 의 상태·계정 대응)와 AiTokenStatus 를 만드는 검사 fixture 를 고쳐 컴파일과 기존 검사를 통과시킵니다. 화면에 새 행을 그리는 일과 AI_PROVIDERS 목록은 다음 묶음입니다.

### Anthropic (crates/taide-ai/src/providers/anthropic.rs, 새 파일)
- 구조체: api_key 와 base_url(기본값 상수 "https://api.anthropic.com"). service.rs 는 기본값으로 만들고, 검사는 127.0.0.1 주소를 넣습니다.
- 모든 요청의 헤더: x-api-key: <key>, anthropic-version: 2026-10-21. POST 는 content-type: application/json(reqwest 의 .json() 이 넣음). Authorization: Bearer 는 쓰지 않습니다. anthropic-beta 헤더를 보내지 않습니다.
- 모델 목록: GET {base}/v1/models?limit=1000. 응답은 { data: [{ id, display_name, capabilities }], has_more, last_id } 입니다. has_more 가 true 이고 last_id 가 있으면 after_id=<last_id> 를 붙여 다음 쪽을 받습니다(쪽 수 상한을 상수로 둬서 끝없이 돌지 않게 함). AiModelInfo { model_id: id, display_name: Some(display_name) } 로 바꾸고 API 가 준 순서를 유지합니다.
- effort 지원 판정: 모델 객체의 capabilities.effort.low.supported 가 true 일 때만 지원으로 봅니다(필드가 없거나 형태가 다르면 미지원). 목록을 받을 때 모델마다 이 값을 프로세스 안 캐시(모델 id → bool)에 넣습니다. complete 에서 캐시에 없으면 GET {base}/v1/models/{model id} 를 한 번 불러 판정하고 캐시에 넣습니다. 이 조회가 실패하면 effort 를 보내지 않고 캐시에도 넣지 않으며, 완성 요청 자체는 계속합니다.
- 요청: POST {base}/v1/messages, body 는 { "model": <id>, "max_tokens": <N>, "system": <system 문자열>, "messages": [{ "role": "user", "content": <user 문자열> }] } 입니다. 자동 완성(complete)이고 effort 지원이면 "output_config": { "effort": "low" } 를 더합니다. instruct 는 output_config 를 보내지 않습니다.
- 보내지 않는 필드(검사로 고정): thinking, temperature, top_p, top_k, stream, tools, fallbacks, 마지막 assistant 메시지(prefill). API 버전 2026-10-21 은 temperature·top_p·top_k 를 모든 모델에서 400 으로 거절하고, 최신 모델은 thinking 을 끌 수 없으며 prefill 도 400 입니다.
- max_tokens: 자동 완성 4096, instruct 16000(각각 상수). max_tokens 는 thinking 과 답 글자를 합친 상한이라 기존 provider 의 256 을 쓰면 답이 잘립니다.
- complete 는 template.chat 의 system·user 를 prompt::render 로 만들어 보냅니다(ollama.rs 의 complete_chat 과 같은 방식). FIM 경로는 없습니다.
- 응답: { "content": [블록...], "stop_reason": <문자열> }. 블록 가운데 type 이 "text" 인 것의 text 를 순서대로 이어 붙입니다. 그 밖의 type(thinking, 알 수 없는 type)은 무시하고, 모르는 필드나 type 때문에 역직렬화가 실패하면 안 됩니다. 이어 붙인 글자가 비었거나 공백뿐이면 None 입니다.
- stop_reason 판정: "end_turn" 과 "stop_sequence" 는 완료. "refusal" 은 거절: 자동 완성은 Ok(None), instruct 는 Err(AppError::Internal(영어 한 문장)). 그 밖의 값("max_tokens" 포함, 모르는 값 포함)은 미완료: 자동 완성은 받은 글자를 그대로 돌려주고(비었으면 None), instruct 는 Err(AppError::Internal(잘림을 알리는 영어 한 문장)). ollama.rs 의 fail_on_truncation 과 같은 구조로 둡니다.
- 오류: 2xx 가 아니면 provider_http_error("anthropic", status, body), 전송 실패는 provider_transport_error. 오류 body 는 { "type": "error", "error": { "type", "message" } } 형태지만 문구를 해석해 분기하지 않습니다(상태 코드로만 분류). 529(과부하)는 5xx 분기에 들어갑니다.

### Gemini (crates/taide-ai/src/providers/gemini.rs, 새 파일)
- 구조체: api_key 와 base_url(기본값 상수 "https://generativelanguage.googleapis.com").
- 모든 요청의 헤더: x-goog-api-key: <key>. 키를 URL 의 key= 쿼리로 보내지 않습니다(전송 오류 문자열에 URL 이 들어가 키가 샐 수 있음).
- 모델 목록: GET {base}/v1beta/models?pageSize=1000. 응답은 { models: [{ name: "models/<id>", displayName, supportedGenerationMethods: [...] }], nextPageToken } 입니다. nextPageToken 이 있으면 pageToken=<값> 으로 다음 쪽을 받습니다(쪽 수 상한 상수). supportedGenerationMethods 에 "generateContent" 가 있는 모델만 남깁니다(이 필드가 아예 없는 항목은 남김). model_id 는 name 에서 앞의 "models/" 를 뗀 값, display_name 은 displayName 입니다. API 순서를 유지합니다.
- 요청: POST {base}/v1beta/models/{model id}:generateContent, body 는 { "systemInstruction": { "parts": [{ "text": <system> }] }, "contents": [{ "role": "user", "parts": [{ "text": <user> }] }], "generationConfig": { "maxOutputTokens": <N> } } 입니다.
- 보내지 않는 필드(검사로 고정): thinkingConfig(모델 세대마다 매개변수가 달라 thinkingBudget 과 thinkingLevel 중 틀린 것을 보내면 400), temperature·topP·topK, safetySettings, tools.
- maxOutputTokens: 자동 완성 4096, instruct 16000(각각 상수). thinking 토큰이 이 상한에 포함됩니다. 스트리밍이 아닌 호출은 32768 을 넘기면 400 입니다.
- complete 는 Anthropic 과 같이 template.chat 을 씁니다.
- 응답: { "candidates": [{ "content": { "parts": [{ "text", "thought"? }] }, "finishReason" }], "promptFeedback": { "blockReason"? } }. 첫 candidate 의 parts 가운데 thought 가 true 가 아닌 것의 text 를 순서대로 이어 붙입니다. candidates 가 없거나 content·parts 가 없어도 역직렬화가 실패하면 안 됩니다.
- 판정: promptFeedback.blockReason 이 있거나 candidates 가 비었으면 차단. finishReason 이 "STOP" 이거나 없으면 완료. "MAX_TOKENS" 는 잘림. 그 밖의 값(SAFETY, RECITATION, PROHIBITED_CONTENT, 모르는 값 포함)은 차단으로 봅니다. 자동 완성: 완료와 잘림은 받은 글자(비었으면 None), 차단은 Ok(None). instruct: 완료만 글자를 돌려주고, 잘림과 차단은 각각 Err(AppError::Internal(영어 한 문장, 차단이면 사유 값을 포함)).
- 오류: 2xx 가 아니면 provider_http_error("gemini", status, body). 단, 잘못된 키는 401 이 아니라 400 으로 오고 body 의 error.details[].reason 에 "API_KEY_INVALID" 가 들어 있습니다. 이 경우는 인증 오류와 같은 locale 키(error.ai.unauthorized)의 오류를 돌려줍니다(provider_http_error 에 StatusCode::UNAUTHORIZED 를 넘기지 말고 실제 상태 400 이 args 에 남게 함). 오류 body 는 { "error": { "code", "message", "status", "details" } } 형태입니다.

### 검사
- 네트워크를 쓰지 않습니다. 순수 함수 검사: 요청 body(있어야 할 필드와 없어야 할 필드), 응답 추출(text 블록 이어 붙이기, thinking·thought 무시, 모르는 type), 판정표의 각 행, 다음 쪽 판단, 모델 id 경로 처리, effort 판정(capabilities 형태별).
- 배선 검사: 검사 안에서 std::net::TcpListener 를 127.0.0.1:0 에 열어 정해 둔 응답을 돌려주는 일회용 서버를 만들고(요청 줄·헤더·body 를 채널로 돌려받음), provider 의 base_url 을 그 주소로 두어 list_models·complete·instruct 를 실제로 부릅니다. 단언: 메서드와 경로, 인증 헤더 이름과 값, anthropic-version 값, 키가 URL 에 없음, body JSON, 두 쪽짜리 목록의 둘째 요청 쿼리, 401·429·500 과 Gemini 의 400 API_KEY_INVALID 가 기대한 locale 키의 오류가 됨, 오류에 키 문자열이 남지 않음. 서버 스레드는 정해진 요청 수만 받고 끝나게 하고 sleep·재시도·제한 시간 늘리기를 쓰지 않습니다. crate::test_runtime::block_on 을 씁니다.
- effort 캐시는 프로세스 전역이므로 검사끼리 간섭하지 않게 검사마다 다른 모델 id 를 쓰거나 캐시를 인자로 받는 함수를 따로 둡니다.
- service.rs: token_status 의 새 필드, set_token·clear_token·list_models(키 없음 → InvalidArgument)의 새 provider 경우.

완료 조건: 실패 검사 → 통과 기록. 루트 workspace 에서 cargo test -p taide-model, -p taide-infra, -p taide-ai, -p taide-locale, -p taide-settings, -p taide-sync, -p taide-runtime 통과(공용 crate 검사의 skip 은 docs/utils/2026-11-03-native-merge-gate.sh 가 쓰는 것과 같게), cargo check -p taide --all-targets 통과, cargo test -p taide --test ai_actions_runtime --test taide_model_ai --test taide_ai_extraction --test rust_native_phase0_persistence_fixture 통과, src-tauri lib 는 바인딩·remote_gateway 의 ai 토큰 관련 이름 필터만 돌립니다(lib 전체는 돌리지 않음). 고친 루트 crate 의 clippy --all-targets -- -D warnings 와 cargo fmt --manifest-path <worktree>/Cargo.toml --all -- --check 종료 코드 0. native UI cargo check --all-targets --features native-host,inspection, 앱 cargo check --all-targets(기본과 --features inspection), UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco)와 앱 lib 의 ai·settings 관련 필터(-- --test-threads=2)가 고치기 전과 같은 수 이상 통과, native UI·앱 clippy -D warnings 와 fmt --check 종료 코드 0.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-ai-providers-core.md(요청·응답 형태 표, 판정표, 보내지 않는 필드와 이유, 켜지 않은 것(Anthropic 서버 쪽 fallback, Gemini thinking 설정과 Interactions API), bindings.ts diff 요약, src/ 에서 확인한 사용처 목록, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-12-15-native-lane-ai-providers-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "core" 입니다.
````

## 2단계: impl:ai-providers:native-ui (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "ai-providers" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers (브랜치 lane/ai-providers) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(ai-providers)의 범위
사용자가 2026-12-15 에 설정 화면 AI 구역을 보고 지시한 건입니다(user-15). 사용자 문장: "AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어". 원본(Tauri 앱)의 provider 는 Ollama Cloud, Codex, oMLX 세 가지이고 Anthropic 과 Gemini 는 원본에 없는 새 기능입니다. 메인이 정한 범위와 API 선택의 근거는 docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md 에 있습니다. 구현 전에 그 문서를 끝까지 읽습니다.

이 lane 은 공용 crate(루트 workspace 의 crates/taide-model, taide-infra, taide-ai, taide-locale 과 그 변경 때문에 컴파일이 깨지는 crate)와 native(native/taide-native-ui, native/taide-native-app)를 함께 고칩니다. 원격은 2026-12-14 에 삭제됐으므로 원격 사양과 원격 진입 경로는 해당 없습니다. GUI 는 실행하지 않습니다.

## 기존 구조 (먼저 읽을 파일)
- crates/taide-model/src/ai.rs: AiProviderId(serde camelCase), AiTokenStatus, 요청·응답 타입.
- crates/taide-infra/src/secret.rs: SecretAccount 와 as_str(Keychain 계정 이름). crates/taide-infra/src/redact.rs: mask_provider_error.
- crates/taide-ai/src/providers/mod.rs: AiProviderClient(list_models, complete, instruct), provider_http_error, provider_transport_error, post_json_and_parse. providers/ollama.rs 가 가장 단순한 본보기입니다(상수, 요청 body 함수, 응답 추출 함수, fail_on_truncation, 한국어 이름의 단위 검사). providers/omlx.rs 는 base_url 을 필드로 갖는 본보기입니다.
- crates/taide-ai/src/service.rs: provider_account, token_status, set_token, clear_token, ResolvedAiProvider, resolve_provider.
- crates/taide-runtime/src/ai_actions.rs: 앱이 부르는 진입 함수. HTTP 클라이언트는 outbound_http_client(HttpClientProfile::Api).
- crates/taide-locale/resources/locales/en.json·ko.json·ja.json 과 crates/taide-locale/src/service.rs 의 키 목록.
- native/taide-native-ui/src/settings-sections-view.rs(AI_PROVIDERS, AI 구역 토큰 행, provider·model 선택), settings-sections-data.rs(provider_index, PROVIDER_COUNT, ai_models), settings-controls.rs.
- native/taide-native-app/src/editor-ai-completion.rs(토큰 상태 판정, account), editor-ai-edit.rs(account).

## 루트 workspace 명령
공용 crate 와 src-tauri 는 루트 workspace(이 worktree 의 Cargo.toml)에 있습니다. cargo 는 --manifest-path <worktree>/Cargo.toml -p <crate> 형태로 부르고 target 은 이 lane 전용 target 을 그대로 씁니다(규칙의 --locked --offline --target-dir 꼬리 유지). 루트 workspace 의 rustfmt·clippy 설정은 native 와 다를 수 있으니 고친 crate 마다 fmt --check 와 clippy -D warnings 를 따로 돌립니다. src-tauri(패키지 이름 taide)의 첫 빌드는 오래 걸립니다.

## 경계
- 같은 시간에 fix-desktop-12(편집기 컨텍스트 메뉴·메뉴 아이콘 제거·스크롤 막대·겹침 위젯 커서), fix-desktop-13(버튼 정렬 전수 점검과 가운데 안내 화면. 설정 화면의 버튼도 대상), fix-desktop-15(단축키 정의·판정·dispatch) lane 이 native 를 고치고 있습니다. 분할선과 slot 헤더 끌기(fix-desktop-14)는 이 기준 커밋에 이미 병합돼 있습니다. 이 lane 은 settings-sections-view.rs 에서 AI 구역(토큰 행, provider·model 선택)만 고치고 다른 구역의 버튼·간격·정렬은 건드리지 않습니다.
- src/(Tauri 화면)는 생성 파일 src/shared/api/bindings.ts 갱신과, 그 때문에 타입이 깨지는 곳의 최소 수정만 합니다. Tauri 설정 화면에 provider 행을 더하지 않습니다.
- native/vendor 는 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 필요한 crate(reqwest, serde, serde_json, futures-util)는 taide-ai 에 이미 있습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 기능(AI provider 두 개)을 더합니다. "새 기능·디자인 추가 금지"는 이 lane 지시가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate(crates/)와 src-tauri, 생성 파일 src/shared/api/bindings.ts 를 묶음 지시의 범위 안에서 고칠 수 있습니다. 검사에서 127.0.0.1 임시 포트의 loopback 연결은 허용합니다(외부 주소로 나가는 요청, 실제 API key, 실제 Keychain 은 금지). API 의 요청·응답 형태는 이 지시문에 적힌 것만 씁니다. 지시문에 없는 필드·헤더·엔드포인트가 필요해 보이면 추측으로 더하지 말고 unresolved 에 적습니다. API key 는 어떤 로그·오류·검사 출력에도 남기지 않고, 검사에는 지어낸 문자열만 씁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 native UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.

# 이번 묶음 (ai-providers 2/2: native-ui)
대상 ID: user-15-settings, user-15-editor
native 설정 화면과 편집기 AI 경로에서 Anthropic·Gemini 를 고르고 쓸 수 있게 합니다. 앞 묶음의 QA 를 먼저 읽습니다.

메인 채택 결정:
- 토큰 행 순서와 provider 선택 순서는 모두 Ollama Cloud, Codex, Anthropic, Gemini, oMLX 입니다(oMLX 의 주소·키 블록은 지금처럼 토큰 행들 뒤).
- Anthropic·Gemini 토큰 행은 Ollama Cloud 행과 같은 구성입니다: 상태 표시(settings.aiTokenSaved / settings.aiTokenNotSet), 입력칸(settings.aiTokenPlaceholder), 저장·해제. 경고 줄은 없습니다. 이름은 settings.aiProviderAnthropic, settings.aiProviderGemini 입니다.
- 새 문구·새 아이콘·새 레이아웃을 만들지 않습니다. 기존 행을 그리는 코드(배열을 도는 반복)에 항목을 더하는 방식으로 하고, 행마다 다른 id 가 유지되는지(egui 자동 id 가 밀리지 않는지) 확인합니다. 2026-12-14 에 이 화면에서 자동 id 이동 결함을 고친 적이 있습니다.

할 일:
1. settings-sections-view.rs: AI_PROVIDERS 를 다섯 개로 늘리고 위 순서로 둡니다. 토큰 행에 두 항목을 더하고 OwnerState 에 입력 초안 두 개를 더합니다. is_configured 가 새 필드를 읽습니다. 선택한 provider 의 키가 저장돼 있으면 모델 목록을 불러오고(기존 Query::AiModels 경로), 로딩·오류(settings.aiModelLoadFailed)·빈 상태는 기존 provider 와 같게 동작합니다.
2. settings-sections-data.rs: PROVIDER_COUNT 와 provider_index 가 다섯 provider 를 서로 다른 칸에 대응시키는지, 토큰 저장·해제 뒤 해당 provider 의 모델 목록 칸만 무효화되는지 확인하고 검사로 고정합니다.
3. 앱: editor-ai-completion.rs 와 editor-ai-edit.rs 에서 새 provider 가 설정 여부 판정, Keychain 계정 대응, 키 변경 감지(SecretStore::revision 을 쓰는 캐시가 있으면 그것)까지 기존 provider 와 같은 경로를 타는지 확인합니다. 설정에서 provider 를 Anthropic 이나 Gemini 로 고르고 모델을 고른 상태에서 자동 완성 요청과 인라인 편집 요청이 그 provider·model 로 포트까지 전달되는지 실제 App 경로의 검사로 단언합니다(네트워크 없이 기존 검사가 쓰는 주입 포트로).
4. AI 커밋 메시지 경로(git 패널)가 설정의 provider 를 그대로 쓰는지 확인합니다. provider 별 분기가 따로 있으면 새 값을 받게 합니다.
5. 검사: UI 하네스에서 다섯 행이 위 순서로 그려짐, Anthropic·Gemini 행에서 저장을 누르면 그 provider 의 저장 요청이 나감, 해제도 같음, 저장 중 표시가 그 행에만 붙음, provider 선택 상자에 다섯 항목이 위 순서로 나옴, 키가 없는 provider 를 고르면 모델 목록을 요청하지 않음, 키가 있으면 요청함. 기존 Ollama Cloud·Codex·oMLX 행의 검사가 그대로 통과해야 합니다.
6. 문서: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) settings 영역 끝에 새 행을 더합니다(원본 근거 칸에 '원본에 없음, 2026-12-15 사용자 지시'). 상단 합계 표는 건드리지 않습니다. docs/handoff/native-completion/15-remaining-settings.md 에 새 provider 를 한 단락으로 적습니다.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI cargo check --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --all-targets(기본과 --features inspection), 앱 lib 의 ai·settings·git 커밋 메시지 관련 필터(-- --test-threads=2)와 string_audit 통과, UI·앱 clippy -D warnings(앱은 --features inspection 도), fmt --check 종료 코드 0.
QA 문서: docs/quality-assurance/2026-12-15-native-lane-ai-providers-native-ui.md(사용자 실기 항목: 실제 키를 넣어 모델 목록이 뜨는지, 자동 완성·인라인 편집·커밋 메시지가 되는지, 잘못된 키에서 보이는 오류 문구. 실제 호출은 과금된다는 점을 적음)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-12-15-native-lane-ai-providers-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "native-ui" 입니다.
````

## 3단계: review:ai-providers (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "ai-providers" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 의 기준 커밋 b079365b 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers diff b079365b --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): 
# 이 lane(ai-providers)의 범위
사용자가 2026-12-15 에 설정 화면 AI 구역을 보고 지시한 건입니다(user-15). 사용자 문장: "AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어". 원본(Tauri 앱)의 provider 는 Ollama Cloud, Codex, oMLX 세 가지이고 Anthropic 과 Gemini 는 원본에 없는 새 기능입니다. 메인이 정한 범위와 API 선택의 근거는 docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md 에 있습니다. 구현 전에 그 문서를 끝까지 읽습니다.

이 lane 은 공용 crate(루트 workspace 의 crates/taide-model, taide-infra, taide-ai, taide-locale 과 그 변경 때문에 컴파일이 깨지는 crate)와 native(native/taide-native-ui, native/taide-native-app)를 함께 고칩니다. 원격은 2026-12-14 에 삭제됐으므로 원격 사양과 원격 진입 경로는 해당 없습니다. GUI 는 실행하지 않습니다.

## 기존 구조 (먼저 읽을 파일)
- crates/taide-model/src/ai.rs: AiProviderId(serde camelCase), AiTokenStatus, 요청·응답 타입.
- crates/taide-infra/src/secret.rs: SecretAccount 와 as_str(Keychain 계정 이름). crates/taide-infra/src/redact.rs: mask_provider_error.
- crates/taide-ai/src/providers/mod.rs: AiProviderClient(list_models, complete, instruct), provider_http_error, provider_transport_error, post_json_and_parse. providers/ollama.rs 가 가장 단순한 본보기입니다(상수, 요청 body 함수, 응답 추출 함수, fail_on_truncation, 한국어 이름의 단위 검사). providers/omlx.rs 는 base_url 을 필드로 갖는 본보기입니다.
- crates/taide-ai/src/service.rs: provider_account, token_status, set_token, clear_token, ResolvedAiProvider, resolve_provider.
- crates/taide-runtime/src/ai_actions.rs: 앱이 부르는 진입 함수. HTTP 클라이언트는 outbound_http_client(HttpClientProfile::Api).
- crates/taide-locale/resources/locales/en.json·ko.json·ja.json 과 crates/taide-locale/src/service.rs 의 키 목록.
- native/taide-native-ui/src/settings-sections-view.rs(AI_PROVIDERS, AI 구역 토큰 행, provider·model 선택), settings-sections-data.rs(provider_index, PROVIDER_COUNT, ai_models), settings-controls.rs.
- native/taide-native-app/src/editor-ai-completion.rs(토큰 상태 판정, account), editor-ai-edit.rs(account).

## 루트 workspace 명령
공용 crate 와 src-tauri 는 루트 workspace(이 worktree 의 Cargo.toml)에 있습니다. cargo 는 --manifest-path <worktree>/Cargo.toml -p <crate> 형태로 부르고 target 은 이 lane 전용 target 을 그대로 씁니다(규칙의 --locked --offline --target-dir 꼬리 유지). 루트 workspace 의 rustfmt·clippy 설정은 native 와 다를 수 있으니 고친 crate 마다 fmt --check 와 clippy -D warnings 를 따로 돌립니다. src-tauri(패키지 이름 taide)의 첫 빌드는 오래 걸립니다.

## 경계
- 같은 시간에 fix-desktop-12(편집기 컨텍스트 메뉴·메뉴 아이콘 제거·스크롤 막대·겹침 위젯 커서), fix-desktop-13(버튼 정렬 전수 점검과 가운데 안내 화면. 설정 화면의 버튼도 대상), fix-desktop-15(단축키 정의·판정·dispatch) lane 이 native 를 고치고 있습니다. 분할선과 slot 헤더 끌기(fix-desktop-14)는 이 기준 커밋에 이미 병합돼 있습니다. 이 lane 은 settings-sections-view.rs 에서 AI 구역(토큰 행, provider·model 선택)만 고치고 다른 구역의 버튼·간격·정렬은 건드리지 않습니다.
- src/(Tauri 화면)는 생성 파일 src/shared/api/bindings.ts 갱신과, 그 때문에 타입이 깨지는 곳의 최소 수정만 합니다. Tauri 설정 화면에 provider 행을 더하지 않습니다.
- native/vendor 는 건드리지 않습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, Cargo.toml·Cargo.lock 변경, API key 가 로그·오류 문자열·URL·디버그 출력에 남는 경로, 사용자 입력 모델 id 가 URL 경로에 검증 없이 들어가는 경로, 지시문이 '보내지 않는 필드'로 정한 것을 보내는 요청, 지시문에 없는 API 필드·헤더를 추측으로 더한 곳, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 4단계: fix:ai-providers (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "ai-providers" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers (브랜치 lane/ai-providers) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 만 씁니다.
- 다른 lane(fix-desktop-12, fix-desktop-13, fix-desktop-15)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/HANDOFF.md 는 읽지 않습니다.

# 이 lane(ai-providers)의 범위
사용자가 2026-12-15 에 설정 화면 AI 구역을 보고 지시한 건입니다(user-15). 사용자 문장: "AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어". 원본(Tauri 앱)의 provider 는 Ollama Cloud, Codex, oMLX 세 가지이고 Anthropic 과 Gemini 는 원본에 없는 새 기능입니다. 메인이 정한 범위와 API 선택의 근거는 docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md 에 있습니다. 구현 전에 그 문서를 끝까지 읽습니다.

이 lane 은 공용 crate(루트 workspace 의 crates/taide-model, taide-infra, taide-ai, taide-locale 과 그 변경 때문에 컴파일이 깨지는 crate)와 native(native/taide-native-ui, native/taide-native-app)를 함께 고칩니다. 원격은 2026-12-14 에 삭제됐으므로 원격 사양과 원격 진입 경로는 해당 없습니다. GUI 는 실행하지 않습니다.

## 기존 구조 (먼저 읽을 파일)
- crates/taide-model/src/ai.rs: AiProviderId(serde camelCase), AiTokenStatus, 요청·응답 타입.
- crates/taide-infra/src/secret.rs: SecretAccount 와 as_str(Keychain 계정 이름). crates/taide-infra/src/redact.rs: mask_provider_error.
- crates/taide-ai/src/providers/mod.rs: AiProviderClient(list_models, complete, instruct), provider_http_error, provider_transport_error, post_json_and_parse. providers/ollama.rs 가 가장 단순한 본보기입니다(상수, 요청 body 함수, 응답 추출 함수, fail_on_truncation, 한국어 이름의 단위 검사). providers/omlx.rs 는 base_url 을 필드로 갖는 본보기입니다.
- crates/taide-ai/src/service.rs: provider_account, token_status, set_token, clear_token, ResolvedAiProvider, resolve_provider.
- crates/taide-runtime/src/ai_actions.rs: 앱이 부르는 진입 함수. HTTP 클라이언트는 outbound_http_client(HttpClientProfile::Api).
- crates/taide-locale/resources/locales/en.json·ko.json·ja.json 과 crates/taide-locale/src/service.rs 의 키 목록.
- native/taide-native-ui/src/settings-sections-view.rs(AI_PROVIDERS, AI 구역 토큰 행, provider·model 선택), settings-sections-data.rs(provider_index, PROVIDER_COUNT, ai_models), settings-controls.rs.
- native/taide-native-app/src/editor-ai-completion.rs(토큰 상태 판정, account), editor-ai-edit.rs(account).

## 루트 workspace 명령
공용 crate 와 src-tauri 는 루트 workspace(이 worktree 의 Cargo.toml)에 있습니다. cargo 는 --manifest-path <worktree>/Cargo.toml -p <crate> 형태로 부르고 target 은 이 lane 전용 target 을 그대로 씁니다(규칙의 --locked --offline --target-dir 꼬리 유지). 루트 workspace 의 rustfmt·clippy 설정은 native 와 다를 수 있으니 고친 crate 마다 fmt --check 와 clippy -D warnings 를 따로 돌립니다. src-tauri(패키지 이름 taide)의 첫 빌드는 오래 걸립니다.

## 경계
- 같은 시간에 fix-desktop-12(편집기 컨텍스트 메뉴·메뉴 아이콘 제거·스크롤 막대·겹침 위젯 커서), fix-desktop-13(버튼 정렬 전수 점검과 가운데 안내 화면. 설정 화면의 버튼도 대상), fix-desktop-15(단축키 정의·판정·dispatch) lane 이 native 를 고치고 있습니다. 분할선과 slot 헤더 끌기(fix-desktop-14)는 이 기준 커밋에 이미 병합돼 있습니다. 이 lane 은 settings-sections-view.rs 에서 AI 구역(토큰 행, provider·model 선택)만 고치고 다른 구역의 버튼·간격·정렬은 건드리지 않습니다.
- src/(Tauri 화면)는 생성 파일 src/shared/api/bindings.ts 갱신과, 그 때문에 타입이 깨지는 곳의 최소 수정만 합니다. Tauri 설정 화면에 provider 행을 더하지 않습니다.
- native/vendor 는 건드리지 않습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/ai-providers 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 필요한 crate(reqwest, serde, serde_json, futures-util)는 taide-ai 에 이미 있습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 기능(AI provider 두 개)을 더합니다. "새 기능·디자인 추가 금지"는 이 lane 지시가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate(crates/)와 src-tauri, 생성 파일 src/shared/api/bindings.ts 를 묶음 지시의 범위 안에서 고칠 수 있습니다. 검사에서 127.0.0.1 임시 포트의 loopback 연결은 허용합니다(외부 주소로 나가는 요청, 실제 API key, 실제 Keychain 은 금지). API 의 요청·응답 형태는 이 지시문에 적힌 것만 씁니다. 지시문에 없는 필드·헤더·엔드포인트가 필요해 보이면 추측으로 더하지 말고 unresolved 에 적습니다. API key 는 어떤 로그·오류·검사 출력에도 남기지 않고, 검사에는 지어낸 문자열만 씁니다. 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 native UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다.

# 수정 (ai-providers lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-12-15-native-lane-ai-providers-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/15-remaining-settings.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/ai-providers/docs/handoff/native-completion/20-gates-31-33.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-15)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
