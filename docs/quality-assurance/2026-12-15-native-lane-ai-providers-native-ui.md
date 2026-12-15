# native lane ai-providers 묶음 2/2 (native-ui): 설정 화면과 편집기 AI 경로의 Anthropic·Gemini

작성일: 2026-12-15 · lane `ai-providers`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers`, 브랜치 `lane/ai-providers`) · 기준 `b079365b` + 앞 묶음(core) 미커밋 변경 · 사용자 지시 user-15, 메인 결정 `docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md`, 앞 묶음 QA `docs/quality-assurance/2026-12-15-native-lane-ai-providers-core.md`

대상: user-15-settings, user-15-editor. 원본(Tauri 앱)의 provider 는 Ollama Cloud·Codex·oMLX 세 가지이고 Anthropic·Gemini 는 원본에 없는 새 기능입니다(사용자 지시로 추가). 시작할 때 worktree 의 미커밋 변경은 모두 앞 묶음(core) 작업자의 것이라 그대로 두고 이어서 작업했습니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 근거 검사 |
| --- | --- | --- | --- |
| user-15-settings | complete(사용자 실기 10절은 실제 키·과금이 필요해 자동 검사 밖. 키가 있는 provider 의 host 모델 목록 경로는 11.1 에서 실제 App 검사로 보강) | `native/taide-native-ui/src/settings-sections-view.rs`(`AI_PROVIDERS` 5개, 토큰 행 2개, `OwnerState.{anthropic_token, gemini_token}`), 검사 `settings-sections-view-tests.rs`·`settings-sections-data-tests.rs`·앱 `application-settings-sections-tests.rs` | 5.1·5.2절 |
| user-15-editor | complete(같은 이유로 실제 provider 호출은 사용자 실기. 기본 complete 포트의 키 있는 provider 호출은 11.1 에서 실제 App 검사로 보강) | 제품 코드 변경 없음(앞 묶음의 `editor-ai-completion.rs`·`editor-ai-edit.rs` 계정 대응이 이미 경로를 완성). 검사 `application-ai-completion-tests.rs`·`application-ai-edit-tests.rs`·`application-git-commit-tests.rs` | 5.3절 |

앞 묶음의 user-15-anthropic·user-15-gemini 가 남겨 둔 "설정 화면 행과 실제 App 경로 검사" 는 이 묶음으로 채워졌습니다. 그 두 ID 의 남은 것은 사용자 실기(10절)뿐입니다.

## 2. 원본 동작 근거와 메인 채택 결정

- 원본에는 두 provider 가 없습니다. 화면 구성은 원본 Ollama Cloud 행(`src/widgets/settings-view/settings-ai-section.tsx` 의 토큰 행: 이름·상태 `settings.aiTokenSaved`/`settings.aiTokenNotSet`, 입력 `settings.aiTokenPlaceholder`, 저장·해제)을 그대로 따랐고, native 의 기존 반복(`settings-sections-view.rs` `ai` 의 `for (provider, label, warning, draft) in [...]`)에 항목 두 개를 더했습니다. 새 문구·아이콘·레이아웃은 없습니다(이름 키 2개는 앞 묶음에서 추가).
- 메인 채택 결정(lane 지시): 토큰 행과 provider 선택 모두 Ollama Cloud, Codex, Anthropic, Gemini, oMLX 순서. oMLX 의 주소·키 블록은 토큰 행들 뒤 그대로. Anthropic·Gemini 행은 경고 줄 없음.
- 데이터 계층(`settings-sections-data.rs` 의 `PROVIDER_COUNT = 5`, `provider_index` 0~4)과 `is_configured` 의 새 필드 대응은 앞 묶음에서 이미 들어가 있었고, 이 묶음은 그것을 검사로 고정했습니다.

## 3. 구현

- `AI_PROVIDERS: [(AiProviderId, &str); 5]` 를 결정한 순서로 늘렸습니다. provider 선택 상자의 항목은 이 배열 순서 그대로입니다.
- 토큰 행 반복에 `(Anthropic, "settings.aiProviderAnthropic", None, &mut state.anthropic_token)`, `(Gemini, "settings.aiProviderGemini", None, &mut state.gemini_token)` 를 Codex 뒤에 더했습니다. 행마다 `ui.push_id(label, ..)` 안에서 그리고 입력칸은 `TextEdit::id_salt(placeholder)` 라, 행 id 는 이름 키로 갈리고 상태 도착 전후에 바뀌지 않습니다(5.1 첫 검사가 입력 id 5개가 서로 다르고 Pending → Ready 에서 같음을 단언). 행 수는 프레임마다 고정이라 2026-12-14 에 고친 "비동기 도착 프레임의 자동 id 이동" 과 같은 종류의 이동은 생기지 않습니다.
- `OwnerState` 에 초안 두 필드를 더했습니다. `reset_section_state` 는 `Self::default()` 로 되돌리므로 새 필드도 함께 비워집니다.
- 저장 중 표시: `token_input` 이 `data.is_saving_ai_token(provider)` 로 그 행 저장 버튼만 끕니다(기존 동작). 데이터는 마지막 저장 요청 하나만 따르므로(`ai_token_saving`), 다른 행 저장을 누르면 앞 행의 저장 중 표시는 풀립니다. 원본 `src/widgets/settings-view/settings-ai-section.tsx` 43 도 `useSetAiToken()` 하나를 공유하고 행마다 `isSettingAiToken && settingAiTokenVariables?.provider === '<id>'`(71·79·86)로 판정하는 같은 구조입니다.
- 모델 목록: 선택한 provider 의 키가 저장돼 있으면 기존 `Query::AiModels(selected)` 로 요청하고, 로딩(`Pending` 은 자동 id 를 건너뜀)·오류(`settings.aiModelLoadFailed`, oMLX 만 `settings.aiOmlxConnectFailed`)·빈 목록(`settings.aiModelSelectPlaceholder`)은 기존 provider 와 같은 분기를 탑니다.

## 4. 앱 경로 확인(제품 코드 변경 없음)

- 자동 완성 `editor-ai-completion.rs`: 기본 `complete` 포트의 설정 여부 판정(`status.anthropic`/`status.gemini`), `account()`(`AiAnthropic`/`AiGemini`), 캐시 키의 `credential = services.secrets.0.revision(account(config.provider))` 가 모두 새 provider 를 자기 필드·계정으로 대응합니다(앞 묶음 변경). 
- 인라인 편집 `editor-ai-edit.rs`: `Config::new` 가 `settings.ai_provider`·`ai_model` 을 요청에 그대로 싣고, `credential` 은 같은 계정 대응의 `revision` 입니다. `is_open` 이 `Config` 가 바뀌면(키 삭제 포함) 세션을 회수합니다.
- AI 커밋 메시지(git 패널): `domains/git.rs` `toggle_commit_message` 는 `provider: None, model: None` 으로 보내고, `taide_runtime::ai_actions::ai_commit_message` 가 `resolve_provider_and_model` 로 설정의 provider·model 을 고릅니다. provider 별 분기가 native 에 없어 고칠 곳이 없습니다. 기본 포트 `taide_native_ui::git_commit::runtime_ai` 가 이 함수를 부릅니다.
- 실제 앱 경로: `main.rs` → `NativeApplication` → Settings 탭(`domains/settings.rs` 의 sections 요청 처리: `ai_token_status`·`ai_list_models`·`ai_set_token`·`ai_clear_token`) / 편집기(`editor_completion.inline`·`inline_edit` 포트) / git 패널(`git_state.commit.ai` 포트). 5.2·5.3절 검사가 모두 `NativeApplication` 을 띄워 이 경로를 지납니다.

## 5. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers` 꼬리를 붙여 한 번에 하나씩 실행했습니다. 앱 lib 검사는 `-- --test-threads=2` 입니다.

### 5.0 고치기 전 기준(앞 묶음 변경 포함, 이 묶음 수정 전)

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1088 통과, 0 실패(lib 521) |
| 앱 `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- --test-threads=2 ai_ settings string_audit 커밋` | 167 통과, 0 실패(1228 filtered out) |

### 5.1 UI 하네스(`settings_view::sections_view::tests`, `settings_sections_data::tests`)

| 검사 | 수정 전 | 수정 뒤 |
| --- | --- | --- |
| `ai_토큰_행은_ollama_cloud_codex_anthropic_gemini_omlx_순서이고_입력_id는_행마다_다르며_상태_도착에도_그대로다`: 입력 id 5개(토큰 4 + oMLX 키)가 서로 다르고 Pending → Ready 에서 같음, 이름 줄 위치가 Ollama Cloud < Codex < Anthropic < Gemini < oMLX `Base URL`, `keyed(true, false)` 에서 `Not set` 이 Gemini 행에 있음(행마다 자기 상태 필드), 저장됨 3·미설정 1·Codex 경고 1·저장 버튼 5·해제 버튼 4 | 실패(`left: 3, right: 5`, 입력 id 3개) | 통과 |
| `ai_anthropic과_gemini_행은_자기_provider로_저장과_해제를_요청하고_저장중은_그_행에만_붙는다`: 두 행 입력 → 저장 버튼 `[f, f, t, t, f]`, Anthropic 저장 → `AiSetToken { Anthropic, sequence 1 }`(Debug 에 초안 없음, 초안 비움, Gemini 초안 유지), Anthropic 에 다시 입력해도 저장 중이라 `[f, f, f, t, f]`, Gemini 저장 → `AiSetToken { Gemini, 2 }` 로 저장 중이 Gemini 로 옮겨 `[f, f, t, f, f]`, 해제 버튼 3·4번째가 `AiClearToken(Anthropic)`·`AiClearToken(Gemini)` | 실패(`index out of bounds: the len is 2 but the index is 2`) | 통과 |
| `ai_provider_선택_상자는_ollama_cloud_codex_anthropic_gemini_omlx_순서로_고른다`: 상자를 열고 ↓ 1~4번 + Enter 가 Codex·Anthropic·Gemini·oMLX, oMLX 선택 상태에서 Enter(첫 항목)가 Ollama Cloud | 실패(↓2번이 `Omlx`, 기대 `Anthropic`) | 통과 |
| `ai_anthropic과_gemini는_키가_없으면_모델을_요청하지_않고_있으면_자기_모델을_요청해_오류_빈목록_선택을_그린다`: 두 provider 각각, 다른 provider 키만 있으면 `Query::AiModels` 요청 0·모델 행 없음·auto-tab 비활성, 자기 키가 있으면 요청이 정확히 `[AiModels(자기)]`·placeholder muted·Enter 로 `AiModel { provider, "fixture-model" }`, 오류면 `settings.aiModelLoadFailed`(error 색, `aiOmlxConnectFailed` 0), 빈 목록이면 placeholder muted·모델 행 없음 | 첫 실행 통과(앞 묶음이 `is_configured`·`provider_index` 를 이미 넣어 둠) | 통과 |
| `ai_토큰_저장과_해제_성공은_그_provider의_모델_칸만_무효화한다`(data): 5 provider × 저장/해제 10경우, 모델 칸 5개를 모두 채운 뒤 성공 응답이면 mount 아닌 관찰에서 그 provider 만 generation 2 로 다시 요청 | 첫 실행 통과(같은 이유) | 통과 |

결정한 순서 때문에 기대값을 바꾼 기존 검사 4개(입력·조작은 그대로, 근거는 메인 채택 결정의 순서):

- `ai_토큰_행은_상태_경고_저장중_비활성과_입력비움_해제를_원본대로_처리한다`: 저장 버튼 활성 목록 3칸 → 5칸(모두 비활성).
- `ai_omlx_행은_base_url을_blur에서_trim해_패치하고_키를_저장한다`: oMLX 저장 버튼 위치 `[2]` → `[OMLX_ROW]`(4).
- `ai_provider와_모델_선택은_키보드로_패치를_만들고_빈_모델은_muted_placeholder다`: ↓2번 결과 `Omlx` → `Anthropic`.
- `ai_provider_선택은_cmdk_목록처럼_ctrl_n과_cmd_화살표로도_움직인다`: Ctrl+N·Ctrl+J 결과 `Omlx` → `Anthropic`, Cmd+↓(끝 = oMLX)·Ctrl+K 결과 `Codex` → `Gemini`.

### 5.2 앱 설정 경로(`domains::settings::settings_sections_tests`)

- 새 검사 `실제_anthropic과_gemini_토큰은_자기_keychain_계정에_저장_해제되고_고른_provider는_settings_json에_남는다`: 실제 `NativeApplication` 의 Settings 탭, 가짜 Keychain(`Keychain`, 이 파일의 기존 fixture). 미설정 4행, 이름 줄 순서, Anthropic·Gemini 행 입력·저장 → 가짜 Keychain 의 `anthropic`·`gemini` 계정에만 값, 해제 버튼 3개(Anthropic, Gemini, oMLX) 중 앞 둘로 각각 지움, 키가 없는 상태에서 provider 상자 ↓2·↓3 + Enter → `settings.ai_provider` 와 settings.json `aiProvider` 가 `"anthropic"`·`"gemini"`, auto-tab 은 `settings.aiAutoTabProviderRequired`. 키를 지운 뒤에 provider 를 고르므로 이 검사는 모델 목록(실제 API)을 요청하지 않습니다.
  - 첫 실행 실패와 수정: 두 번째 선택이 Anthropic 에 머물렀습니다. 앞 선택 뒤 대기 조건이 설정 값만 보고 끝나 팝업 닫힘 애니메이션 중에 다시 눌렀고, `Picker::show` 는 팝업이 아직 보이면(`was_present`) 커서를 0 으로 되돌리지 않습니다(`UI/settings-code-view.rs` 738-747). 대기 조건에 "선택 상자 항목(`OMLX`)이 더 이상 그려지지 않음" 을 더해 단언할 상태 자체를 기다리게 고쳤고 단독 재실행에서 통과했습니다(제품 코드 변경 없음, 검사 설계 결함).
- 기존 `실제_ai_토큰은_가짜_keychain에_저장_해제되고_실패는_원본_문구로_알린다`: 미설정 행 수·입력 수 2 → `AI_TOKEN_ROWS`(4). 행이 늘어 기대값이 바뀐 것이고 조작은 그대로입니다(수정 전 상태로 실행해 실패를 보지는 않았습니다. 바꾸지 않으면 `until` 이 2를 기다리다 시간 초과).

### 5.3 앱 편집기·git 경로

| 검사 | 단언 | 결과 |
| --- | --- | --- |
| `ai_completion_tests::실제_ai_inline은_anthropic과_gemini를_설정의_provider_model로_요청하고_그_자격증명_삭제에_표시를_회수한다` | 한 fixture 에서 Anthropic → Gemini 순서로 설정(auto-tab, provider, model)을 바꾸고 `;` 입력 → 주입 `complete` 포트가 받은 요청의 `provider`·`model`·`prefix` 가 그 설정, ghost 표시 → `ai_clear_token(provider)` 전 `revision(AiAnthropic|AiGemini) == None`, 뒤 `Some` → 다음 프레임에 ghost 회수·`poll` 비어 있음. 계정 대응이 틀리면 캐시 키의 `credential` 이 바뀌지 않아 ghost 가 남으므로 이 검사가 실패합니다 | 첫 실행 통과 |
| `ai_edit_tests::실제_ai_edit은_anthropic과_gemini를_설정의_provider_model로_요청하고_그_자격증명_삭제에_세션을_회수한다` | Cmd+I → "rename" → Enter 의 요청 `provider == Some(..)`·`model == Some(..)`·`selection "old"`, 키 삭제 뒤 세션 닫힘과 진행 중 요청 취소(`reply.is_closed()`)를 그 상태 자체로 기다림, 문서·디스크 원문 보존 | 첫 실행 통과 |
| `git::commit_tests::실제_app_ai_커밋_메시지는_설정의_anthropic과_gemini를_runtime_경로로_쓰고_키가_없으면_그_provider_오류를_알린다` | 가짜 빈 Keychain(`get` 기록, 값 없음)과 기본 runtime 포트로 git 패널의 생성 버튼 → 실패 toast 설명이 `Anthropic API key is not configured` → 설정을 Gemini 로 바꾸면 `Gemini API key is not configured`, 가짜 Keychain 이 `AiAnthropic`·`AiGemini` 를 읽음. 키가 없어 요청은 provider HTTP 단계 전에 끝나므로 네트워크를 쓰지 않습니다 | 첫 실행 통과 |

이 세 검사는 앞 묶음에서 이미 이어진 경로를 고정한 것이라 수정 전 실패를 보지 못했습니다.

### 5.4 고친 뒤 전체

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --all-targets --features native-host,inspection` | 통과(vendor `egui-input` 경고만) |
| UI `cargo test --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1093 통과(기준 1088 + 새 검사 5, lib 526), 0 실패 |
| UI `cargo clippy --all-targets --no-deps --features native-host,inspection -- -D warnings` | 종료 0 |
| UI `cargo fmt -- --check` | 종료 0(처음 검사에서 제가 쓴 검사 파일의 줄바꿈 차이 → `cargo fmt` 적용, `git status` 로 다른 파일 변경 없음 확인) |
| 앱 `cargo check --all-targets`, `--all-targets --features inspection` | 둘 다 통과(vendor 경고만) |
| 앱 `cargo test --lib -- --test-threads=2 ai_ settings string_audit 커밋` | 171 통과(기준 167 + 새 실제 App 검사 4), 0 실패, 1228 filtered out. `string_audit` 2개 포함(제품 코드에 새 문구 없음) |
| 앱 `cargo clippy --all-targets --no-deps -- -D warnings`, `--features inspection` | 둘 다 종료 0 |
| 앱 `cargo fmt -- --check` | 종료 0(같은 방식으로 제가 쓴 검사 4파일만 `cargo fmt`) |

돌리지 않은 것: UI `snippet_` 검사(worktree 에 node_modules 가 없어 실패하는 검사, 이 변경과 무관, 메인 병합 게이트), 앱 lib 필터 없는 전체·통합 검사(메인 병합), remote-web wasm check(2026-12-14 삭제로 해당 없음), 루트 workspace(이 묶음은 공용 crate 를 바꾸지 않음, 앞 묶음 9.3절), GUI 실기.

## 6. 원본과 다르게 둔 점, 남은 범위

- 원본에 없는 기능입니다. Tauri 설정 화면은 바뀌지 않아 native 에서 고른 `anthropic`·`gemini` 는 Tauri 선택 상자에 목록 밖 값으로 보입니다(결정 문서 "확인 방법과 남는 것").
- 테스트 부채 1: 실제 App 에서 "키가 있는 Anthropic·Gemini 를 고르면 모델 목록을 요청" 하는 부분은 검사하지 않았습니다. 앱 host 의 `ai_list_models` 는 실제 API 주소(`https://api.anthropic.com`, `https://generativelanguage.googleapis.com`)로 나가고 설정 포트에 모델 목록 주입 지점이 없어, 검사하면 외부 요청이 됩니다. 대신 UI 하네스가 요청 발생과 응답 처리를, 앞 묶음의 loopback 검사가 HTTP 형태를 고정합니다. 남은 위험: host 의 `Query::AiModels` → `ai_list_models` 배선이 새 provider 에서만 다를 가능성(코드상 provider 를 그대로 넘기는 한 줄, `APP/domains/settings.rs` 520-527). 실행 시점: 사용자 실기 1번, 또는 설정 포트에 모델 목록 주입 지점을 만드는 작업이 생길 때. 갱신(2026-12-16): 배선 위험은 11.1 검사 1 이 실제 App 에서 provider client 까지 고정했습니다. 남은 것은 실제 주소로 성공 응답을 받는 일(사용자 실기 1번)뿐입니다.
- 테스트 부채 2: 자동 완성 기본 `complete` 포트의 "키가 있으면 호출" 가지는 실제 App 에서 검사하지 않았습니다(키가 있으면 실제 API 로 나감). 계정·상태 필드 대응은 `editor_ai_completion::tests::ai_inline의_keychain_계정은_provider마다_자기_계정이다`(앞 묶음)와 5.3 첫 검사의 `revision` 회수로 고정했습니다. 실행 시점: 사용자 실기 2번. 갱신(2026-12-16): 기본 포트의 "키가 있으면 호출" 가지와 상태 필드 대응(`status.anthropic`·`status.gemini`)은 11.1 검사 2 가 실제 App 에서 provider client 까지 고정했습니다. 남은 것은 실제 주소의 성공 응답(사용자 실기 2번)뿐입니다.

## 7. 문서 갱신

- 기능표 `2026-10-09-native-function-matrix.md` settings 표 끝에 user-15-settings·user-15-editor 두 행을 더했습니다(TS 근거 칸 "원본에 없음, 2026-12-15 사용자 지시", 판정 complete, 근거 묶음 ai-providers). 상단 합계 표는 건드리지 않았습니다. 앞 묶음의 user-15-model·anthropic·gemini·compat 는 기능표 행으로 만들지 않았습니다(이번 묶음 ID 만 갱신하는 규칙). 그 상태는 앞 묶음 QA 1절과 이 문서 1절에 있습니다.
- `docs/handoff/native-completion/15-remaining-settings.md` 1.2절 끝에 새 provider 단락(갱신 2026-12-15).
- `docs/handoff/native-completion/20-gates-31-33.md` 32-1 사실 목록 뒤에 keyring 계정 7개 갱신 한 줄(그 절의 계정 목록이 5개로 적혀 있어 실제와 달라짐).
- `11-remaining-editor-preview.md`·`03-architecture.md` 에는 AI provider 목록이나 user-15 행 절이 없어 바꾸지 않았습니다.

## 10. 사용자 실기 항목(실제 키·과금 필요)

실제 API 호출은 각 회사 계정에 과금됩니다. 자동 검사는 네트워크와 실제 키·Keychain 을 쓰지 않아 아래는 사용자만 확인할 수 있습니다.

1. 설정 → AI 에서 Anthropic·Gemini 행에 실제 키를 넣고 저장하면 상태가 "Token saved" 로 바뀌고, provider 를 그 회사로 고르면 모델 목록이 뜨는지. 모델을 골라 auto-tab 스위치가 켜지는지.
2. 고른 provider·model 로 편집기 인라인 자동 완성 제안(ghost)이 나오는지.
3. 인라인 편집(Cmd+I → 지시 → Enter)이 미리보기를 내고 수락되는지.
4. git 패널의 AI 커밋 메시지 생성이 메시지를 채우는지.
5. 잘못된 키: 모델 목록 자리에 `Failed to load models`(`settings.aiModelLoadFailed`)가 보이고, 자동 완성·인라인 편집·커밋 메시지 실패 toast 설명이 인증 오류 문구(`error.ai.unauthorized`, Anthropic 401·Gemini 400 `API_KEY_INVALID`)인지.
6. 키 해제(Clear Token) 뒤 편집기 ghost·인라인 편집 미리보기가 사라지는지.
7. 이 provider 를 켜면 편집 중인 코드의 앞뒤 일부와 선택 영역, 커밋 diff 가 해당 회사 API 로 전송됩니다(기존 Ollama Cloud·Codex 와 같은 성격).
8. 갱신(2026-12-16, 리뷰 반영) 시간 제한: 공용 API 클라이언트의 전체 요청 제한은 60초(`crates/taide-infra/src/http.rs` `API_REQUEST_TIMEOUT_SECS`)이고 인라인 편집·커밋 메시지는 비스트리밍으로 출력 상한 16000(Anthropic `max_tokens`, Gemini `maxOutputTokens`)을 보내며 thinking 은 끄지 않습니다(결정 문서). 생각이 긴 모델에서 3·4번이 잘림 오류가 아니라 시간 초과(`error.ai.timeout`)로 끝나는지도 봅니다.
9. 갱신(2026-12-16, 리뷰 반영) Anthropic effort 캐시: 모델 목록을 받을 때 `capabilities` 가 없는 모델도 "effort 미지원" 으로 프로세스 캐시에 들어가 같은 실행 동안 자동 완성에 `effort` 가 가지 않습니다(lane 지시대로). 2번을 "설정에서 모델 목록을 연 직후" 와 "앱을 다시 시작한 직후(목록을 열기 전)" 두 경우로 나눠 봅니다. 앞의 경우는 목록의 `capabilities`, 뒤의 경우는 첫 요청 전 단건 조회(`GET /v1/models/<id>`)가 effort 를 정합니다.

## 11. 수정(리뷰 반영, 2026-12-16)

리뷰의 차단 항목은 없었습니다. 과대 판정 3건과 비차단 항목 가운데 이 lane 에서 고칠 수 있는 것을 처리했습니다. core 쪽 수정(주석 규칙, user-15-compat 표기)은 `2026-12-15-native-lane-ai-providers-core.md` 11절에 있습니다.

### 11.1 과대 판정 1: 키가 있는 provider 의 실제 App 경로 근거 보강

리뷰 지적: user-15-settings·user-15-editor 를 complete 로 올렸지만 "키가 있는 Anthropic·Gemini 를 고르면 host 의 `Query::AiModels` → `ai_list_models` 가 실제로 나간다" 와 "기본 complete 포트가 키가 있을 때 provider 를 부른다" 는 실제 App 검사가 없었습니다(6절 테스트 부채 1·2).

방법: 실제 API 로 나가지 않으면서 provider client 까지 가는 길을 썼습니다. 두 client 는 요청을 보내기 전에 키를 헤더 값으로 만들고(`authorized` → `providers::api_key_header_value`, `crates/taide-ai/src/providers/anthropic.rs` `authorized`, `gemini.rs` `authorized`), 헤더에 넣을 수 없는 문자(개행)가 든 키는 `send` 전에 `InvalidArgument("<provider> API key contains characters an HTTP header cannot carry")` 로 끝납니다(core 검사 `api_key_헤더_값은_민감_표시되고_오류에_키가_남지_않는다` 가 이 동작을 고정). 그래서 가짜 Keychain 에 개행이 든 지어낸 키(`"fixture\nkey"`)를 두면 상태 판정은 "키 있음" 이고, 요청은 그 provider client 의 헤더 단계에서 네트워크 없이 끝납니다. 오류 문구에 provider 이름이 들어 있어 어느 client 까지 갔는지 단언할 수 있습니다. Anthropic 자동 완성의 effort 단건 조회(`fetch_effort_support`)도 같은 `authorized` 를 먼저 거쳐 전송 전에 실패하고, 실패는 캐시에 넣지 않습니다. 실제 Keychain·실제 키·외부 주소는 쓰지 않습니다.

| 새 검사(실제 App) | 경로와 단언 | 결과 |
| --- | --- | --- |
| `domains::settings::settings_sections_tests::실제_키가_있는_anthropic과_gemini를_고르면_host_모델_목록_요청이_자기_provider_client에서_실패해_오류를_그린다` | 실제 `NativeApplication` 의 Settings 탭, 가짜 Keychain(`anthropic`·`gemini` 계정에 개행 든 키). `Token saved` 2행을 기다린 뒤 provider 상자 ↓2+Enter(Anthropic), ↓3+Enter(Gemini) 마다 `settings.ai_provider == provider`, sections data 의 `ai_models(provider)` 가 `Failed(InvalidArgument("anthropic API key contains …"))`·`("gemini …")`, 화면의 `settings.aiModelLoadFailed` 1개, 선택 상자 닫힘을 한 조건으로 기다립니다. 끝에 Ollama Cloud·Codex·oMLX 칸은 `Pending`(요청 없음), Keychain 은 두 계정 그대로(쓰기 없음). 경로: UI `Query::AiModels(selected)` → host `execute_sections`(`APP/domains/settings.rs` 520-527) → `ai_actions::ai_list_models` → `service::list_models` → `resolve_provider` → `AnthropicProvider`·`GeminiProvider::list_models` → `authorized`. host 가 다른 provider 를 넘기면 문구(또는 `… API key is not configured`)가 달라 실패합니다 | 첫 실행 통과 |
| `application::ai_completion_tests::실제_ai_inline_기본_포트는_키가_있는_anthropic과_gemini만_자기_provider_client로_보낸다` | 실제 `NativeApplication` 편집기. 기본 complete 포트를 새 `#[cfg(test)]` 접근자 `editor_ai_completion::State::runtime_complete()`(`APP/editor-ai-completion.rs`, `with_complete` 옆, 제품 동작 변경 없음)로 꺼내 결과만 기록하는 포장으로 주입합니다. 네 경우를 차례로: Anthropic + Anthropic 키 → `Err("invalid argument: anthropic API key contains …")`, Gemini + Anthropic 키만 → `Ok(None)`(미설정 가지, provider 호출 없음), Gemini + Gemini 키 → `Err("… gemini API key …")`, Anthropic + Gemini 키만 → `Ok(None)`. 경우마다 `;` 입력 뒤 그 provider 의 결과가 기록될 때까지(단언할 상태 자체) 기다리고, 그 뒤 기록이 모두 기대값인지 단언합니다. ghost 없음, 종료 뒤 tracked task 0. 기본 포트의 `configured` match(`status.anthropic`·`status.gemini`, `APP/editor-ai-completion.rs` 246-252)가 뒤바뀌면 1·3번째가 `Ok(None)`, 2·4번째가 `… API key is not configured` 오류가 되어 실패합니다 | 첫 실행 통과 |

두 검사 모두 제품 코드가 이미 맞게 이어진 경로를 고정한 것이라 수정 전 실패는 보지 못했습니다(지시대로 제품 코드를 임시로 되돌려 확인하지 않았습니다). 실패 조건은 위 표의 "뒤바뀌면" 설명으로 대신합니다.

판정: user-15-settings·user-15-editor 는 complete 로 둡니다. 근거는 구현, 실제 App 경로(설정 화면 → host → provider client, 편집기 → 기본 포트 → runtime → provider client)의 자동 검사, 동작 자동 검사(모델 목록 표시·오류·빈 목록·선택은 UI 하네스 5.1, HTTP 요청·응답 형태와 목록 변환은 core loopback 검사)입니다. 남는 것은 실제 주소(`https://api.anthropic.com`, `https://generativelanguage.googleapis.com`)에 실제 키를 보내 성공 응답을 받는 일뿐이고, 과금·네트워크가 필요해 사용자 실기(10절 1·2번)입니다. 메인이 "실제 성공 응답" 을 완료 기준에 넣으면 두 행을 partial("남은 것: 사용자 실기 10절 1·2번")로 낮추면 됩니다.

### 11.2 과대 판정 2·3: core ID 의 표기와 기능표

- user-15-compat 의 "fixed" 는 Rust 쪽 확인만 끝난 상태라 core QA 1절 표기를 "fixed(Rust·생성 바인딩). TS 확인 대기" 로 고쳤습니다(core 11절).
- 기능표에는 core 4 ID(user-15-model·anthropic·gemini·compat)의 행이 없습니다. 새 행을 만들지 않고 user-15-settings 행 근거 칸에 네 ID 의 현재 판정을 한 줄로 더했습니다. 이유: lane 지시문의 "settings 영역 끝에 새 행" 은 native-ui 묶음이 두 행으로 이미 적용했고, 상단 합계 표를 건드리지 않는 규칙에서 행을 더 늘리면 합계와의 차이만 커집니다. 메인이 행 분리를 원하면 core QA 1절 표를 그대로 옮기면 됩니다.

### 11.3 비차단 항목

| 항목 | 처리 |
| --- | --- |
| 30 문서 P04 의 Keychain 계정 목록(5개) | `docs/handoff/native-completion/30-pending-permissions.md` P04 행 계정 칸 끝에 `ai-anthropic`·`ai-gemini` 갱신(2026-12-16)을 더했습니다. 같은 5개 목록이 남은 `16-remaining-commands-ui.md`(commands-ui 영역 문서)와 옛 lane 사양 `docs/research/2026-10-28-lane-settings-spec.md` 는 이 lane 의 영역 문서가 아니라 고치지 않았습니다 |
| 시간 제한 위험 | 10절 8번으로 실기 항목에 더했습니다(코드 변경 없음) |
| Anthropic effort 캐시 | 10절 9번으로 실기 경우를 나눴습니다. 캐시 키가 모델 id 뿐인 점은 base_url 이 상수라 지금은 영향이 없습니다(core 11절) |
| 편집기 기본 포트의 상태 필드 대응 미검사 | 11.1 두 번째 검사로 고정했습니다 |
| 비공개 항목의 `///` | core 11절에서 지웠습니다 |
| `settings-sections-view-tests.rs` 병합 위험, `send_and_parse`·`post_json_and_parse` 중복, redirect 위험, 수정 전 실패 미관찰, src/ 사용처 | 보고만 합니다. 이번 수정은 `settings-sections-view-tests.rs` 를 건드리지 않았습니다 |

### 11.4 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers` 꼬리를 붙여 한 번에 하나씩 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| 고치기 전 UI `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1093 통과(lib 526), 0 실패 |
| 고치기 전 앱 `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- --test-threads=2 ai_ settings string_audit 커밋` | 171 통과, 0 실패, 1228 filtered out |
| 앱 새 검사 2개(`-- --test-threads=2 실제_키가_있는_anthropic과_gemini를_고르면 실제_ai_inline_기본_포트는`) | 2 통과, 0 실패, 1399 filtered out |
| 앱 `cargo fmt -- --check` | 처음 한 곳(제가 쓴 `until` 한 줄의 줄바꿈) 차이 → 손으로 맞춘 뒤 종료 0 |
| 앱 `cargo clippy --all-targets --no-deps -- -D warnings`, `--features inspection` | 둘 다 종료 0(vendor 경고만) |
| 고친 뒤 앱 `cargo test --lib -- --test-threads=2 ai_ settings string_audit 커밋` | 173 통과(기준 171 + 새 실제 App 검사 2), 0 실패, 1228 filtered out. `string_audit` 포함(제품 코드에 새 문구 없음) |

UI crate 는 이번 수정에서 바뀌지 않았고, 의존하는 `taide-ai` 는 비공개 항목의 doc 주석만 지웠으므로 UI 전체 검사는 다시 돌리지 않았습니다.
