# native lane ai-providers 묶음 1/2 (core): 공용 crate 에 Anthropic·Gemini provider 추가

작성일: 2026-12-15 · lane `ai-providers`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/ai-providers`, 브랜치 `lane/ai-providers`) · 기준 `b079365b`(시작 시 미커밋 변경 없음) · 사용자 지시 user-15, 메인 결정 `docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md`

대상: user-15-model, user-15-anthropic, user-15-gemini, user-15-compat. 원본(Tauri 앱)의 provider 는 Ollama Cloud·Codex·oMLX 세 가지이고 Anthropic·Gemini 는 원본에 없는 새 기능입니다(사용자 지시로 추가). 이 묶음은 공용 crate 와 그 변경 때문에 깨지는 곳만 고칩니다. 설정 화면에 행을 그리는 일(`AI_PROVIDERS` 목록, 토큰 행)은 다음 묶음(native-ui)입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 근거 검사 |
| --- | --- | --- | --- |
| user-15-model | fixed | `crates/taide-model/src/ai.rs`(`AiProviderId::{Anthropic, Gemini}` 끝에 추가, `AiTokenStatus.{anthropic, gemini}`), `crates/taide-infra/src/secret.rs`(`SecretAccount::{AiAnthropic, AiGemini}` = `ai-anthropic`·`ai-gemini`), `crates/taide-locale`(이름 키 2개) | `새_provider_아이디는_anthropic_gemini로_직렬화되고_기존_값은_그대로_읽힌다`, `토큰_상태는_provider_아이디와_같은_키로_직렬화된다`(새 필드 포함, 둘 다 수정 전 컴파일 실패 → 통과), `anthropic과_gemini_계정은_자기_keychain_계정_이름을_쓴다`(수정 전 컴파일 실패 → 통과), locale 기존 검사 `en_메시지의_모든_키는_required_message_keys에_포함된다`·`내장_3종_로케일은_같은_키_집합을_가진다` |
| user-15-anthropic | partial(core 완료. 남은 것: 다음 묶음의 설정 화면 행과 실제 App 경로 검사, 사용자 실제 키 실기 10절) | `crates/taide-ai/src/providers/anthropic.rs`(새 파일), `providers/mod.rs`(공용 도우미), `service.rs` | `providers::anthropic::tests` 16개(4·5절), service 검사 4개 |
| user-15-gemini | partial(core 완료. 남은 것: 다음 묶음의 설정 화면 행과 실제 App 경로 검사, 사용자 실제 키 실기 10절) | `crates/taide-ai/src/providers/gemini.rs`(새 파일), `providers/mod.rs`, `service.rs` | `providers::gemini::tests` 15개(4·6절), service 검사 4개 |
| user-15-compat | fixed(Rust·생성 바인딩 확인됨). TS `bun run typecheck`·`test` 는 확인 대기(worktree 에 node_modules 가 없어 7.3절 grep 으로만 확인, 메인 병합 게이트에서 실행. 11절) | `crates/taide-settings/src/service.rs`(검사 2곳의 "허용 목록 밖" 값), `src-tauri/src/remote_gateway.rs`(주석의 계정 수), `src/shared/api/bindings.ts`(생성), native UI `settings-sections-data.rs`·`settings-sections-view.rs`·검사 fixture, 앱 `editor-ai-completion.rs`·`editor-ai-edit.rs`·`application-settings-sections-tests.rs` | 7절 |

## 2. 원본 동작 근거와 이 묶음의 위치

- 원본에는 두 provider 가 없습니다. 메인 결정 문서의 범위(공용 crate + native, Tauri 화면은 바인딩만)와 API 선택(Anthropic Messages API, Gemini `generateContent`)을 그대로 따랐습니다.
- 기존 provider 의 구조를 본보기로 삼았습니다: `providers/ollama.rs`(상수, body 함수, 응답 추출 함수, `fail_on_truncation`), `providers/omlx.rs`(`base_url` 필드), `service.rs`(`provider_account`·`token_status`·`set_token`·`ResolvedAiProvider`·`resolve_provider`).
- `set_token` 은 Ollama Cloud 와 같이 빈 값(공백만 포함)만 `AppError::InvalidArgument` 로 거절하고 서버 확인 없이 저장합니다. 키가 없을 때 `resolve_provider` 는 기존 provider 와 같은 형태의 `AppError::InvalidArgument("Anthropic API key is not configured")`·`("Gemini API key is not configured")` 를 돌려줍니다.
- 세 사용 경로(인라인 자동 완성 `complete`, 인라인 편집·커밋 메시지 `instruct`)는 `ResolvedAiProvider` 의 `AiProviderClient` 구현을 거쳐 새 provider 로 갑니다. `taide-runtime::ai_actions` 는 provider 별 분기가 없어 고치지 않았습니다.

## 3. 요청·응답 형태 표

| 항목 | Anthropic | Gemini |
| --- | --- | --- |
| 기본 주소(상수) | `ANTHROPIC_BASE_URL = https://api.anthropic.com` | `GEMINI_BASE_URL = https://generativelanguage.googleapis.com` |
| 인증 헤더 | `x-api-key: <key>`(민감 표시), `anthropic-version: 2026-10-21`. `Authorization`·`anthropic-beta` 없음 | `x-goog-api-key: <key>`(민감 표시). URL 의 `key=` 없음 |
| 모델 목록 | `GET /v1/models?limit=1000`, `has_more` 이고 비지 않은 `last_id` 면 `&after_id=<last_id>` | `GET /v1beta/models?pageSize=1000`, 비지 않은 `nextPageToken` 이면 `&pageToken=<값>` |
| 쪽 수 상한 | `MODELS_MAX_PAGES = 20` | `MODELS_MAX_PAGES = 20` |
| 목록 변환 | `AiModelInfo { model_id: id, display_name }`, API 순서 유지. 모델마다 effort 지원을 캐시에 넣음 | `supportedGenerationMethods` 에 `generateContent` 가 있거나 필드가 없는 모델만, `name` 의 `models/` 를 뗀 id, `displayName`, API 순서 유지 |
| 완성 요청 | `POST /v1/messages`, `{ model, max_tokens, system, messages: [{ role: user, content }] }` + 자동 완성이고 지원 모델이면 `output_config: { effort: "low" }` | `POST /v1beta/models/<id>:generateContent`, `{ systemInstruction: { parts: [{ text }] }, contents: [{ role: user, parts: [{ text }] }], generationConfig: { maxOutputTokens } }` |
| 토큰 상한 | 자동 완성 `COMPLETE_MAX_TOKENS = 4096`, instruct `INSTRUCT_MAX_TOKENS = 16000` | 자동 완성 `COMPLETE_MAX_OUTPUT_TOKENS = 4096`, instruct `INSTRUCT_MAX_OUTPUT_TOKENS = 16000` |
| 자동 완성 프롬프트 | `template.chat` 의 system·user 를 `prompt::render` 로(FIM 경로 없음) | 같음 |
| 응답 글자 | `content` 블록 중 `type == "text"` 의 `text` 를 순서대로 이어 붙임. 블록은 `serde_json::Value` 로 받아 thinking·redacted_thinking·모르는 type·모르는 필드로 역직렬화가 실패하지 않음 | 첫 candidate 의 `parts` 중 `thought != true` 인 것의 `text` 를 순서대로. part 는 `Value` 로 받아 functionCall·inlineData 등도 실패하지 않음. `candidates`·`content`·`parts` 가 없어도 기본값 |
| 빈 글자 | 이어 붙인 글자가 비었거나 공백뿐이면 `None` | 같음 |
| HTTP 오류 | 2xx 아님 → `provider_http_error("anthropic", status, body)`(상태 코드로만 분류, 529 는 5xx 분기) | `provider_http_error("gemini", ...)`, 단 400 이고 `error.details[].reason == "API_KEY_INVALID"` 면 `unauthorized_error("gemini", 400, 가린 body)`(locale 키 `error.ai.unauthorized`, args `status` 는 실제 400) |
| 전송 오류 | `provider_transport_error`(기존) | 같음 |
| effort 캐시 | 프로세스 전역 `Mutex<HashMap<모델 id, bool>>`. 목록이 채우고, `complete` 에서 없으면 `GET /v1/models/<id>` 한 번. 조회 실패면 effort 없이 보내고 캐시에 넣지 않음 | 없음 |

모델 id 경로 처리(두 provider 공통, `providers/mod.rs`): `provider_endpoint(base, segments, query)` 가 `reqwest::Url::path_segments_mut().pop_if_empty().extend(segments)` 로 조각마다 퍼센트 인코딩(`/`·`?`·`#`·`%` 포함)하고 쿼리는 `query_pairs_mut` 로 form 인코딩합니다. `model_path_segment` 는 빈 값·`.`·`..` 와 제어 문자가 든 id 를 `AppError::InvalidArgument` 로 거절합니다. 제어 문자를 거절하는 이유: url crate 의 경로 조각 파서가 탭·개행을 조용히 지워(로컬 레지스트리 사본 `url-2.5.8/src/parser.rs` 1241-1249, `Cargo.lock` 은 2.5.9) `".\n."` 이 `..` 조각이 되어 앞 조각을 지우기 때문입니다(`extend` 의 `.`·`..` 건너뛰기는 지우기 전 원문만 봅니다, `path_segments.rs` 247). 실제로 빌드된 버전의 인코딩 결과는 `providers::tests` 의 경로 검사 5개가 고정합니다.

## 4. 판정표

### 4.1 Anthropic `stop_reason`

| stop_reason | 분류 | 자동 완성(`complete`) | instruct(인라인 편집·커밋 메시지) |
| --- | --- | --- | --- |
| `end_turn`, `stop_sequence` | 완료 | 글자(비었으면 `None`) | 글자(비었으면 `None`) |
| `refusal` | 거절 | `Ok(None)` | `Err(Internal("anthropic declined to answer this request"))` |
| `max_tokens`, `pause_turn`, 모르는 값, 필드 없음 | 미완료 | 받은 글자(비었으면 `None`) | `Err(Internal("anthropic response stopped before it was complete (stop_reason: <값>)"))` |

`stop_reason` 이 없는 경우를 미완료로 둔 것은 지시문의 "그 밖의 값" 에 넣은 판단입니다(완료를 확인할 수 없으면 instruct 는 잘린 답을 정상 답처럼 쓰지 않음).

### 4.2 Gemini 판정

| 조건(위에서부터 먼저) | 분류 | 자동 완성 | instruct |
| --- | --- | --- | --- |
| `promptFeedback.blockReason` 있음 | 차단(사유 = blockReason) | `Ok(None)` | `Err(Internal("gemini did not answer this request (reason: <사유>)"))` |
| `candidates` 비었거나 없음 | 차단(사유 `no candidates`) | `Ok(None)` | 같은 형태의 오류 |
| 첫 candidate `finishReason` 이 `STOP` 이거나 없음 | 완료 | 글자(비었으면 `None`) | 글자(비었으면 `None`) |
| `MAX_TOKENS` | 잘림 | 받은 글자(비었으면 `None`) | `Err(Internal("gemini response was truncated at the output token limit"))` |
| 그 밖(`SAFETY`, `RECITATION`, `PROHIBITED_CONTENT`, 모르는 값) | 차단(사유 = 값) | `Ok(None)` | 사유를 담은 오류 |

## 5. 보내지 않는 필드와 이유(검사로 고정)

| provider | 보내지 않는 것 | 이유 | 고정한 검사 |
| --- | --- | --- | --- |
| Anthropic | `temperature`·`top_p`·`top_k` | API 버전 2026-10-21 은 모든 모델에서 400 | `자동_완성_body는_…`, `instruct_body는_…`, 배선 검사 2개가 실제 요청 body 에서 확인 |
| Anthropic | `thinking` | 최신 모델은 끌 수 없고 끄는 방법이 모델마다 다름. 깊이는 `output_config.effort` 로만 조절 | 같음 |
| Anthropic | `stream`, `tools`, `fallbacks`, `anthropic-beta` 헤더 | 스트리밍·도구를 쓰지 않음. 서버 쪽 fallback 은 켜지 않음(8절) | 같음, 헤더는 `assert_authorized` |
| Anthropic | 마지막 assistant 메시지(prefill) | 400 | `messages` 길이 1·role user 단언 |
| Anthropic | instruct 의 `output_config` | effort 는 자동 완성에만 | `instruct는_output_config_없이_16000_토큰으로_보내고_잘리면_오류다` |
| Gemini | `thinkingConfig`(최상위·`generationConfig` 안) | 모델 세대마다 `thinkingBudget`·`thinkingLevel` 이 달라 틀리면 400 | `요청_body는_…`, 배선 검사가 `generationConfig == { maxOutputTokens }` 로 확인 |
| Gemini | `temperature`·`topP`·`topK`, `safetySettings`, `tools` | 지시 범위 밖 | 같음 |
| Gemini | URL `key=` 쿼리 | 전송 오류 문자열에 URL 이 들어가 키가 샐 수 있음 | `assert_authorized` 가 모든 요청 target 에서 확인 |

## 6. 키 노출 방지

- 키 헤더 값은 `api_key_header_value` 가 `HeaderValue::set_sensitive(true)` 로 만들어 `Debug` 출력에 나오지 않습니다. 헤더에 넣을 수 없는 문자(개행 등)가 든 키는 키 없이 `InvalidArgument` 를 돌려줍니다(`api_key_헤더_값은_민감_표시되고_오류에_키가_남지_않는다`).
- 오류 body 는 기존 `provider_http_error` 가 `mask_provider_error` 로 가립니다. `mask_provider_error` 가 두 회사의 키 모양(`sk-ant-` 로 시작하는 긴 문자열, `AIza` + 35자)을 이미 가리는지 검사를 먼저 썼고 그대로 통과했습니다(`provider_오류에_담긴_anthropic과_gemini_키는_마스킹된다`, 기존 `SECRET_PATTERN` 의 `anthropic`·`google` 가지). 그래서 `redact.rs` 의 제품 코드는 바꾸지 않았습니다.
- 배선 검사는 서버가 오류 body 에 지어낸 키를 되돌려 보내게 하고, 결과 오류의 `Debug`·JSON 직렬화에 키가 없음을 단언합니다(401·429·500·529, Gemini 400 `API_KEY_INVALID`·일반 400). 닫힌 loopback 포트로 보내는 전송 오류에도 키가 없음을 단언합니다.
- 검사의 키는 지어낸 문자열이고, 소스에 키 모양 문자열이 통째로 적히지 않게 접두와 본문을 나눠 `format!` 으로 붙입니다(`redact.rs` 검사와 같은 방식).
- 남는 위험: reqwest 기본 redirect 정책은 다른 호스트로 넘어갈 때 `Authorization` 만 지우고 `x-api-key`·`x-goog-api-key` 는 지우지 않습니다. 두 API 의 HTTPS 응답이 다른 호스트로 redirect 하는 경우는 알려져 있지 않고, 공용 HTTP 클라이언트(`taide-infra::http`) 정책 변경은 이 묶음 범위 밖이라 기록만 합니다.

## 7. 호환(user-15-compat)

### 7.1 루트 workspace

- `taide-settings`: `aiProvider` 정화 검사 2개(`허용목록_밖의_ai_provider는_raw_json_단계에서_null로_보정된다`, `손으로_편집된_settings_파일의_잘못된_값은_로드시_보정되어_재저장된다`)가 "허용 목록 밖" 값으로 `"anthropic"` 을 쓰고 있었습니다. 이제 유효한 값이므로 검사의 의도(목록 밖 값은 null 로 보정)를 지키려고 입력을 `"notAProvider"` 로 바꿨습니다. 기대값은 그대로입니다. 새 검사 `anthropic과_gemini_ai_provider는_raw_json_보정에서_그대로_남아_설정으로_읽힌다` 로 새 값이 보정에서 지워지지 않고 `SettingsPatch` 로 읽힘을 고정했습니다.
- `taide-sync`·`taide-runtime`·`src-tauri`: `AiProviderId`·`AiTokenStatus` 를 빠짐없이 나누는 `match` 나 구조체 리터럴이 없어 컴파일이 깨지지 않았습니다(`grep -rn "AiProviderId::\|AiTokenStatus {"`로 확인).
- `src-tauri/src/remote_gateway.rs`: 원격 거부는 `remote_denied_response(name)` 이 명령 이름만으로 판정하고 인자(provider)를 읽기 전에 돌려줍니다(`dispatch` 300-302). 새 provider 도 `ai_set_token`·`ai_clear_token` 이름으로 같은 거부를 받습니다. 기존 검사 `원격_세션은_ai_토큰과_github_pat를_변경하거나_지울_수_없다` 를 다시 돌렸고, 그 doc 주석의 계정 수(5 → 7, 나머지 4 → 6)만 고쳤습니다.
- `crates/taide-ai`: 고친 함수에 붙은 doc 주석의 provider·계정 수 표현("all three providers'", "The three provider clients", "a fourth `SecretAccount` variant")을 수와 무관한 표현으로 고쳤습니다.

### 7.2 생성 바인딩 `src/shared/api/bindings.ts`

`cargo test -p taide --lib typescript_바인딩을_생성한다` 로 다시 만들었습니다. `git diff -- src/shared/api/bindings.ts` 는 두 곳뿐입니다.

- 1121: `export type AiProviderId = "ollamaCloud" | "codex" | "omlx";` → `... | "anthropic" | "gemini";`
- 1142-1146: `AiTokenStatus` 에 `anthropic: boolean,`·`gemini: boolean,` 두 줄 추가.

그 밖의 줄은 바뀌지 않았습니다.

### 7.3 src/ 사용처(TS 검사는 worktree 에 node_modules 가 없어 돌리지 못함)

| 파일 | 쓰는 방식 | 새 값으로 타입이 깨지는가 |
| --- | --- | --- |
| `src/shared/constants/query-key.ts` 171 | `MODELS: (provider: AiProviderId) => [...]` | 아니요(인자 타입만) |
| `src/shared/lib/ai/inline-completion.ts` 12·34·39 | `provider: AiProviderId`, `tokenStatus?.[provider]` | 아니요. `AiTokenStatus` 키가 `AiProviderId` 와 같은 이름이라 새 키로도 색인 가능 |
| `src/shared/lib/ai/inline-completion.test.ts` 105 | `{ codex: true, omlx: false } as unknown as AiTokenStatus` | 아니요(`as unknown` 단언) |
| `src/widgets/settings-view/settings-ai-section.tsx` 20·22-26·48·70·78 | 기본값 `'ollamaCloud'`, `AI_PROVIDER_OPTIONS` 세 항목(`as const`, 빠짐없음 검사 아님), `aiTokenStatus?.[selectedAiProvider]`, 필드 직접 읽기 | 아니요. 행을 더하지 않음(메인 결정). native 에서 고른 Anthropic·Gemini 는 Tauri 선택 상자에서 목록에 없는 값으로 보임(결정 문서 "확인 방법과 남는 것") |
| `src/entities/ai/ai.query.ts`, `src/entities/ai/ai.ipc.ts` | 인자 타입 `AiProviderId` | 아니요 |
| `src/widgets/editor-pane/editor-pane.tsx` 79·414, `untitled-pane.tsx` 53·144, `app-file-pane/app-file-pane.tsx` 59·122 | `useQuery(aiTokenStatusQueryOptions())` 결과를 `resolveAiInlineCompletionConfig` 로 넘김 | 아니요 |

`Record<AiProviderId, …>`, `satisfies Record<…>` 로 provider 를 빠짐없이 적는 곳, provider `switch`, `AiTokenStatus` 전체 필드 객체 리터럴은 src/·e2e/ 에 없습니다(`grep -rn "Record<AiProviderId\|case 'omlx'\|case 'ollamaCloud'\|case 'codex'\|ollamaCloud: "`). 그래서 src/ 는 생성 파일 외에 고치지 않았습니다. 메인이 병합 때 `bun run typecheck`·`test` 를 돌립니다.

### 7.4 native

- UI `settings-sections-data.rs`: `PROVIDER_COUNT` 3 → 5, `provider_index` 에 Anthropic 3·Gemini 4(모델 목록 칸). 새 UI 검사 `anthropic과_gemini_모델_목록은_다른_provider와_섞이지_않는_자기_칸에_받는다`.
- UI `settings-sections-view.rs`: AI 구역의 `is_configured` 에 두 필드 대응만 더했습니다. `AI_PROVIDERS` 목록과 토큰 행은 다음 묶음이라 손대지 않았습니다(다른 구역 미변경).
- UI 검사 fixture: `settings-sections-data-tests.rs` 3곳, `settings-sections-view-tests.rs` `tokens()` 에 `anthropic: false, gemini: false`.
- 앱 `editor-ai-completion.rs`(토큰 상태 판정 `match`, `account`), `editor-ai-edit.rs`(`Config::new` 의 계정 대응): 새 provider 를 자기 상태 필드·Keychain 계정에 대응. 앱 검사 fixture `application-settings-sections-tests.rs` 의 `account_key` 에 두 계정.
- 실제 앱 경로: `main.rs` → `NativeApplication` → 편집기 자동 완성(`editor_ai_completion` 의 `complete` 포트 → `taide_runtime::ai_actions::ai_token_status`/`ai_inline_complete` → `taide_ai::service::complete` → `ResolvedAiProvider::Anthropic|Gemini`)과 인라인 편집(`editor_ai_edit` → `ai_inline_edit` → `service::inline_edit`)이 같은 함수를 부릅니다. 설정에서 두 provider 를 고르는 화면 경로와 그 실제 App 검사는 다음 묶음입니다.

## 8. 켜지 않은 것

- Anthropic 서버 쪽 거절 fallback(`fallbacks: "default"`, beta header `server-side-fallback-2026-07-01`): 결정 문서대로 켜지 않았습니다. 모델을 사용자가 고르므로 요청 모델이 고정되지 않고, beta header 가 조직에 열려 있지 않으면 요청 전체가 400 이며, 실제 키 없이 확인할 수 없습니다.
- Gemini thinking 설정(`thinkingConfig`): 보내지 않습니다(5절).
- Gemini Interactions API: 쓰지 않고 `generateContent` 를 씁니다. Interactions API 는 요청을 기본으로 서버에 저장하고 끄려면 매 요청 `store: false` 가 필요하며, 응답 형태 전문을 이 세션에서 확인하지 못했습니다(결정 문서). provider 가 파일 하나라 나중에 옮기기 쉽습니다.

## 9. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers` 꼬리를 붙여 한 번에 하나씩 실행했습니다.

### 9.1 고치기 전 기준

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1087 통과, 0 실패 |
| 앱 `cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- --test-threads=2 ai_ settings` | 155 통과, 0 실패(1239 filtered out) |

### 9.2 수정 전 실패 → 통과

| 검사 | 수정 전 | 수정 뒤 |
| --- | --- | --- |
| taide-model `새_provider_아이디는_…`, `토큰_상태는_provider_아이디와_같은_키로_직렬화된다` | 컴파일 실패(E0599 `Anthropic`·`Gemini` 없음, E0560 `anthropic`·`gemini` 필드 없음) | 통과(`ai::` 4개) |
| taide-infra `anthropic과_gemini_계정은_자기_keychain_계정_이름을_쓴다` | 컴파일 실패(E0599 `AiAnthropic`·`AiGemini` 없음) | 통과 |
| taide-infra `provider_오류에_담긴_anthropic과_gemini_키는_마스킹된다` | 제품 코드 수정 없이 첫 실행에 통과(기존 패턴이 이미 가림, 6절) | 통과 |
| taide-ai service 새 검사 4개 | 컴파일 실패(E0004 `provider_account`·`set_token`·`resolve_provider` 의 빠진 가지, E0063 `AiTokenStatus` 필드 없음) | 통과 |
| taide-ai `providers::anthropic`·`providers::gemini`·`providers::tests` 39개 | 새 파일이라 검사와 구현을 함께 썼고 첫 실행에 통과했습니다. 수정 전 실패를 실행으로 본 적은 없습니다 | 통과 |
| UI `anthropic과_gemini_모델_목록은_…_자기_칸에_받는다`, 앱 `ai_inline의_keychain_계정은_provider마다_자기_계정이다` | 같은 변경(빠짐없는 `match`)이 없으면 컴파일되지 않는 대응을 고정한 검사로, 구현 뒤에 썼습니다 | 통과 |
| taide-settings `anthropic과_gemini_ai_provider는_raw_json_보정에서_그대로_남아_설정으로_읽힌다` | 구현(enum 추가) 뒤에 썼습니다. 같은 변경으로 기존 검사 2개의 "anthropic = 목록 밖" 전제가 깨져 입력을 바꿨습니다(7.1) | 통과 |

### 9.3 고친 뒤

| 명령 | 결과 |
| --- | --- |
| 루트 `cargo test -p taide-model -p taide-infra -p taide-ai -p taide-locale -p taide-settings -p taide-sync -p taide-runtime --no-fail-fast` | 865 통과, 0 실패(병합 게이트 script 의 공용 crate 단계와 같이 `--skip` 없음) |
| fmt 적용 뒤 `cargo test -p taide-ai -p taide-infra` | taide-ai 129, taide-infra 260+3+3, 0 실패 |
| `cargo check -p taide --all-targets` | 통과 |
| `cargo test -p taide --test ai_actions_runtime --test taide_model_ai --test taide_ai_extraction --test rust_native_phase0_persistence_fixture` | 9+3+1+2 = 15 통과 |
| `cargo test -p taide --lib -- typescript_바인딩을_생성한다 원격_세션은_ai` | 3 통과(바인딩 생성, `원격_세션은_ai_토큰과_github_pat를_변경하거나_지울_수_없다`, `원격_세션은_ai_및_github_동기화_상태_조회는_그대로_할_수_있다`). src-tauri lib 전체는 돌리지 않음 |
| 루트 `cargo clippy -p taide-model -p taide-infra -p taide-ai -p taide-locale -p taide-settings --all-targets --no-deps -- -D warnings` | 종료 0 |
| 루트 `cargo clippy -p taide --all-targets --no-deps -- -D warnings` | 종료 0 |
| 루트 `cargo fmt --all -- --check` | 종료 0(처음 실행에서 제가 쓴 taide-ai 5파일·redact.rs 검사의 줄바꿈 차이 → `cargo fmt -p taide-ai -p taide-infra` 적용, 다른 파일 변경 없음을 `git status` 로 확인) |
| UI `cargo test --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1088 통과(기준 1087 + 새 검사 1), 0 실패 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과 |
| UI `cargo clippy --all-targets --no-deps --features native-host,inspection -- -D warnings` | 종료 0 |
| UI `cargo fmt -- --check` | 종료 0(새 UI 검사의 `assert!` 줄바꿈 1곳을 맞춘 뒤. 공백만 바뀌어 UI 검사는 다시 돌리지 않음) |
| 앱 `cargo check --all-targets`, `--features inspection` | 둘 다 통과(벤더 경고만) |
| 앱 `cargo test --lib -- --test-threads=2 ai_ settings string_audit` | 158 통과(기준 155 + 새 검사 1 + `string_audit` 2), 0 실패 |
| 앱 `cargo clippy --all-targets --no-deps -- -D warnings`, `--features inspection` | 둘 다 종료 0 |
| 앱 `cargo fmt -- --check` | 종료 0 |

돌리지 않은 것: UI `snippet_` 검사(worktree 에 node_modules 가 없어 실패하는 검사, 이 변경과 무관, 메인 병합 게이트), 앱 lib 전체·통합 검사(메인 병합), src-tauri lib 전체, TS `bun run typecheck`·`test`(node_modules 없음, 7.3절 grep 으로 대신 확인, 메인 병합), remote-web wasm check(2026-12-14 삭제로 해당 없음), GUI 실기.

### 9.4 기능표·영역 문서

- 기능표(`2026-10-09-native-function-matrix.md`)에는 user-15 행이 아직 없습니다. lane 지시문(`docs/utils/2026-12-13-native-fix-lanes/ai-providers.json`)이 settings 영역 끝에 새 행을 더하는 일을 다음 묶음(native-ui)에 두었으므로 이 묶음은 기능표를 바꾸지 않았습니다.
- 영역 문서(15·11·03·20)에는 AI provider 행의 절이 없고(settings-35~38 은 complete 행이라 3절 상세가 없음), `15-remaining-settings.md` 의 새 provider 단락도 다음 묶음의 일이라 바꾸지 않았습니다.

## 10. 사용자 실기 항목(실제 키·과금 필요, 자동 검사로 대신할 수 없음)

1. 설정에서 Anthropic·Gemini 키를 저장하고 모델 목록이 불러와지는지(다음 묶음에서 화면 행이 생긴 뒤).
2. 두 provider 로 인라인 자동 완성이 제안을 내는지, effort `low` 를 받는 Anthropic 모델에서 첫 요청 전에 모델 조회가 한 번만 나가는지.
3. 인라인 편집·AI 커밋 메시지가 끝까지 답하는지(16000 상한 안에서 잘림 오류가 나지 않는지).
4. 잘못된 키: Anthropic 401, Gemini 400 `API_KEY_INVALID` 가 모두 인증 오류 문구로 보이는지.
5. 이 provider 를 켜면 편집 중인 코드의 앞뒤 일부와 선택 영역이 해당 회사 API 로 전송됩니다(기존 Ollama Cloud·Codex 와 같은 성격).
6. 갱신(2026-12-16, 리뷰 반영): 3번은 잘림 오류뿐 아니라 시간 초과(`error.ai.timeout`)도 봅니다. 공용 API 클라이언트의 전체 요청 제한이 60초(`taide-infra` `http.rs` `API_REQUEST_TIMEOUT_SECS`)이고 instruct 는 출력 상한 16000 을 비스트리밍으로 보내며 thinking 은 끄지 않습니다.
7. 갱신(2026-12-16, 리뷰 반영): 2번의 effort 는 "설정에서 모델 목록을 연 직후" 와 "앱을 다시 시작한 직후(목록을 열기 전)" 를 나눠 봅니다. 목록 응답에 `capabilities` 가 없는 모델은 목록이 "미지원" 으로 캐시에 넣어 그 실행 동안 effort 가 가지 않고, 다시 시작한 직후에는 첫 요청 전 단건 조회가 정합니다.

## 11. 수정(리뷰 반영, 2026-12-16)

리뷰의 차단 항목은 없었습니다. 이 문서의 ID 에 걸린 과대 판정과 비차단 항목을 아래처럼 처리했습니다. 설정 화면·편집기 쪽 근거 보강(실제 App 검사 2개)은 `2026-12-15-native-lane-ai-providers-native-ui.md` 11절에 있습니다.

### 11.1 ID 판정(현재)

| id | 판정 | 남은 것 |
| --- | --- | --- |
| user-15-model | fixed | 없음 |
| user-15-anthropic | complete(core + native-ui 묶음의 설정 행·실제 App 검사, native-ui 11.1 보강) | 사용자 실기(10절, 실제 키·과금) |
| user-15-gemini | complete(같음) | 사용자 실기(10절) |
| user-15-compat | fixed(Rust·생성 바인딩) | TS `bun run typecheck`·`test` 확인 대기. worktree 에 node_modules 가 없고 이 lane 의 bun 허용 범위(원본 대조 oracle·자료 표 생성)에 typecheck 가 들지 않아 돌리지 않았습니다. 7.3절 grep 이 대신하며 메인 병합 게이트에서 실행해야 "확인됨" 이 됩니다 |

user-15-anthropic·gemini 를 complete 로 볼지는 user-15-settings·editor 와 같은 기준입니다(실제 성공 응답을 완료 기준에 넣으면 partial). 기능표에는 이 네 ID 의 행을 만들지 않고 user-15-settings 행 근거 칸에 이 표의 판정을 한 줄로 적었습니다(native-ui 11.2).

### 11.2 주석 규칙(비차단 항목)

`docs/handoff/native-completion/04-rules-and-conventions.md` 1.1 은 공개 또는 `pub(crate)` 항목의 영어 `///` 만 허용합니다. 이 lane 이 새로 쓴 비공개 항목의 `///` 를 지웠습니다(코드 동작 변경 없음). 같은 crate 의 `ollama.rs` 는 기존 코드라 그대로 둡니다. `providers/mod.rs` 의 새 `pub(crate)` 함수, `test_server.rs` 의 `pub(crate)` 항목에 붙은 `///` 는 규칙 안이라 남겼습니다.

| 파일 | 지운 doc 주석의 항목 | 설명이 남은 곳 |
| --- | --- | --- |
| `crates/taide-ai/src/providers/anthropic.rs` | `MODELS_MAX_PAGES`, `COMPLETE_MAX_TOKENS`, `EffortSupportCache`, `extract_message_text`, `auto_tab_effort` | 아래 목록, 3절 표(쪽 수 상한·토큰 상한·effort 캐시), 4.1절 판정표 |
| `crates/taide-ai/src/providers/gemini.rs` | `MODELS_MAX_PAGES`, `COMPLETE_MAX_OUTPUT_TOKENS`, `extract_generated_text`, `gemini_http_error` | 아래 목록, 3절 표, 4.2절 판정표 |

지운 주석의 내용:

- 쪽 수 상한 20: 다음 쪽 표시(`has_more`·`nextPageToken`)를 끝없이 주는 서버에서 반복이 끝나도록 둔 상한입니다.
- 자동 완성 출력 상한 4096: 두 API 의 상한(`max_tokens`, `maxOutputTokens`)은 thinking 과 답 글자를 합친 값이라 다른 provider 의 ghost 예산(256)으로는 답 글자가 오기 전에 상한에 닿습니다. Gemini 의 비스트리밍 호출은 32768 을 넘는 값을 거절합니다.
- effort 캐시: 모델 id → `output_config.effort: "low"` 를 받는지. `list_models` 가 채우고 `complete` 의 단건 조회가 채웁니다. 단건 조회가 실패하면 effort 없이 보내고 캐시에 넣지 않아 다음 요청이 다시 묻습니다(일시 실패를 고정하지 않음).
- 응답 글자 변환(`extract_message_text`·`extract_generated_text`): 자동 완성은 받은 글자를 쓰고 거절·차단은 "제안 없음" 으로, instruct 는 끝난 답만 받아 잘리거나 거절된 답이 정상 편집처럼 쓰이지 않게 합니다(`ollama::extract_chat_text` 의 `fail_on_truncation` 과 같은 나눔).
- Gemini 오류 분류(`gemini_http_error`): 잘못된 키를 401 대신 400 `API_KEY_INVALID` 로 답하므로 그 경우만 `error.ai.unauthorized` 문구를 쓰고 args 의 `status` 는 실제 400 을 남깁니다.

### 11.3 그 밖의 비차단 항목

- effort 캐시 키가 모델 id 뿐이라 base_url·키가 달라도 공유됩니다. 지금은 base_url 이 상수(`ANTHROPIC_BASE_URL`)이고 사용자 주소 입력 경로가 없어 영향이 없습니다. 사용자 주소를 받게 되면 키에 base_url 을 넣어야 합니다.
- `send_and_parse` 와 `post_json_and_parse` 의 본문 중복: `post_json_and_parse` 가 `send_and_parse` 에 위임하면 한 곳이 되지만 기존 함수(Ollama Cloud·oMLX 가 쓰는)를 고치는 범위 확장이라 보고만 합니다.
- redirect 위험(6절 마지막 항목)과 수정 전 실패 미관찰(9.2절)은 이미 적힌 그대로입니다.
- 시간 제한·effort 캐시 실기 항목은 10절 6·7번에 더했습니다.

### 11.4 검증

| 명령 | 결과 |
| --- | --- |
| 고치기 전 루트 `cargo test -p taide-ai` | 129 통과, 0 실패 |
| 주석 삭제 뒤 루트 `cargo test -p taide-ai` | 129 통과, 0 실패 |
| 루트 `cargo fmt -p taide-ai -- --check` | 종료 0 |
| 루트 `cargo clippy -p taide-ai --all-targets --no-deps -- -D warnings` | 종료 0 |

모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/ai-providers` 꼬리로 한 번에 하나씩 실행했습니다. `taide-ai` 를 쓰는 다른 crate(taide-runtime, src-tauri, native)는 doc 주석만 바뀌어 다시 돌리지 않았습니다(native 앱 검사는 native-ui 11.4 에서 이 상태로 실행됨).
