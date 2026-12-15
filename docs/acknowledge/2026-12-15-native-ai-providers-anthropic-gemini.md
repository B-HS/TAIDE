# AI provider 에 Anthropic 과 Gemini 추가 (2026-12-15)

## 사용자 지시

> "[Image #8] AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어"

설정 화면 AI 구역을 보고 한 말입니다. 원본(Tauri 앱)의 provider 는 Ollama Cloud, Codex, oMLX 세 가지이고 Anthropic 과 Gemini 는 원본에 없는 새 기능입니다.

## 메인이 정한 것

사용자에게 다시 묻지 않고 정한 항목입니다. 바꾸고 싶은 항목이 있으면 그 항목만 알려 주시면 됩니다.

| 항목 | 결정 | 근거 |
| --- | --- | --- |
| 범위 | 공용 crate(`taide-model`, `taide-infra`, `taide-ai`, `taide-locale`)와 native 설정 화면·편집기 AI 경로 | provider 식별자(`AiProviderId`)와 토큰 상태가 공용 crate 에 있어 그곳을 고치지 않고는 추가할 수 없음 |
| Tauri 화면(`src/`) | 생성 바인딩(`src/shared/api/bindings.ts`) 갱신과 그 때문에 생기는 타입 오류 해소만. 설정 화면에 행을 더하지 않음 | 이번 세션의 다른 "원본과 다름" 결정(html 기본 열기, slot 헤더 끌기, 메뉴 아이콘)과 같은 방식: 원본은 그대로 두고 차이를 기록 |
| 인증 | API key 를 Keychain 에 저장(계정 이름 `ai-anthropic`, `ai-gemini`). 저장할 때 서버 확인은 하지 않음 | Ollama Cloud 와 같은 방식. 잘못된 키는 모델 목록을 불러올 때 오류로 드러남 |
| 모델 | 사용자가 목록에서 고름. 코드에 기본 모델을 박지 않음 | 기존 provider 와 같은 방식. 모델 이름은 자주 바뀜 |
| 쓰이는 곳 | 기존 provider 와 같은 세 경로: 인라인 자동 완성, 인라인 편집, AI 커밋 메시지 | `AiProviderClient` 의 `complete`·`instruct` 를 구현하면 세 경로가 모두 따라옴 |
| 화면 순서 | 토큰 행과 provider 선택 모두 Ollama Cloud, Codex, Anthropic, Gemini, oMLX | 키만 넣는 provider 를 모으고, 주소가 필요한 oMLX 를 끝에 둠 |
| 새 문구 | provider 이름 두 개(`settings.aiProviderAnthropic`, `settings.aiProviderGemini`)만 카탈로그에 추가 | 고유 명사라 세 언어 모두 같은 값. 그 밖의 문구는 기존 키 재사용 |

## Anthropic

- 공식 Rust SDK 가 없어 Messages API 를 HTTP 로 직접 부릅니다(`POST https://api.anthropic.com/v1/messages`, 헤더 `x-api-key`, `anthropic-version: 2026-10-21`).
- 모델 목록은 Models API(`GET /v1/models`, `after_id` 로 다음 쪽)에서 받습니다.
- `temperature`·`top_p`·`top_k` 는 보내지 않습니다. API 버전 `2026-10-21` 에서는 모든 모델에서 400 입니다.
- `thinking` 은 지정하지 않습니다. 최신 모델은 끌 수 없거나 끄는 방법이 모델마다 다릅니다. 깊이는 `output_config.effort` 로만 조절하고, 자동 완성 요청에만 `low` 를 보냅니다. `effort` 를 받지 않는 모델이 있으므로 Models API 의 `capabilities.effort.low.supported` 가 참일 때만 보냅니다.
- `max_tokens` 는 thinking 과 답 글자를 합친 상한이라 기존 provider 의 자동 완성 예산(256)으로는 답이 잘립니다. 자동 완성 4096, 인라인 편집·커밋 메시지 16000 으로 둡니다.
- 안전 분류기가 요청을 거절하면 HTTP 200 에 `stop_reason: "refusal"` 로 옵니다. 자동 완성은 제안 없음으로, 인라인 편집·커밋 메시지는 오류로 처리합니다.
- 켜지 않은 것: 서버 쪽 거절 fallback(`fallbacks: "default"`, beta header `server-side-fallback-2026-07-01`). Anthropic 은 최신 모델에 이 설정을 기본으로 켜도록 권합니다. 이번에는 켜지 않았습니다. 모델을 사용자가 고르므로 요청 모델이 고정되지 않고, beta header 는 조직에 열려 있지 않으면 요청 전체가 400 이 되며, 실제 키 없이는 확인할 수 없기 때문입니다. 원하시면 실제 키로 확인하면서 다음 lane 에서 켭니다.

## Gemini

- `generateContent`(`POST https://generativelanguage.googleapis.com/v1beta/models/<model>:generateContent`, 헤더 `x-goog-api-key`)를 씁니다. 키를 URL 에 넣지 않습니다(오류 문자열에 URL 이 섞여 키가 새는 경로를 막음).
- Google 문서는 2026년 6월부터 새 프로젝트에 Interactions API 를 권하고 `generateContent` 를 "legacy, 계속 지원"으로 표시합니다. 그래도 `generateContent` 를 고른 이유는 두 가지입니다. Interactions API 는 요청을 기본으로 서버에 저장하고(유료 55일, 무료 1일) 끄려면 요청마다 `store: false` 를 넣어야 하는데, 편집기 코드를 보내는 기능에는 저장하지 않는 쪽이 맞습니다. 그리고 이 세션에서는 Interactions API 의 응답 형태 전문을 확인할 수 없었습니다. provider 는 파일 하나에 들어 있어 나중에 옮기기 쉽습니다.
- 모델 목록은 `GET /v1beta/models`(`pageToken` 으로 다음 쪽)에서 받고, `supportedGenerationMethods` 에 `generateContent` 가 있는 모델만 보여 줍니다.
- thinking 설정은 보내지 않습니다. 모델 세대마다 매개변수가 다르고(2.5 는 `thinkingBudget`, 3 이후는 `thinkingLevel`) 둘을 같이 보내면 400 입니다. `maxOutputTokens` 는 thinking 토큰을 포함한 상한이라 Anthropic 과 같은 값(4096, 16000)을 씁니다.
- 잘못된 키는 401 이 아니라 400(`API_KEY_INVALID`)으로 올 수 있어 그 경우도 인증 오류 문구로 보여 줍니다.

## 확인 방법과 남는 것

- 자동 검사는 네트워크를 쓰지 않습니다. 요청·응답 형태는 순수 함수 검사와 127.0.0.1 임시 포트의 일회용 서버로 확인합니다.
- 실제 키로 하는 확인(모델 목록, 자동 완성, 인라인 편집, 커밋 메시지)은 자동 검사로 대신할 수 없어 사용자 실기 항목으로 남깁니다. 실제 호출은 과금됩니다.
- 이 provider 를 켜면 편집 중인 코드의 앞뒤 일부와 선택 영역이 해당 회사 API 로 전송됩니다. 기존 Ollama Cloud·Codex 와 같은 성격입니다.
- Tauri 앱의 설정 화면에서는 두 provider 를 고를 수 없습니다. native 에서 고른 값이 같은 설정 파일에 저장되면 Tauri 화면의 선택 상자에는 목록에 없는 값으로 보입니다.

## 구현 결과 (2026-12-16, lane `ai-providers`)

- 위 결정대로 구현됐고 리뷰는 차단 없이 통과했습니다. 병합 커밋 `f24db059`.
- Cargo 파일은 바뀌지 않았습니다(새 의존 없음).
- 생성 바인딩 `src/shared/api/bindings.ts` 는 `AiProviderId` 와 `AiTokenStatus` 두 곳만 바뀌었고, TS 쪽에서 타입이 깨지는 곳이 없어 `src/` 의 다른 파일은 고치지 않았습니다. 병합 뒤 TS typecheck·test 통과.
- 기능표에는 settings-84(설정 화면), settings-85(편집기·커밋 메시지 경로)로 들어갔고 판정은 partial 입니다. 실제 API 를 한 번도 호출해 보지 않았기 때문이며, 실제 키로 하는 사용자 실기(`docs/quality-assurance/2026-12-15-native-lane-ai-providers-native-ui.md` 10절)가 끝나면 complete 로 올립니다.
- 기록만 한 위험: HTTP redirect 가 다른 호스트로 갈 때 `x-api-key`·`x-goog-api-key` 헤더가 지워지지 않습니다. 두 API 주소가 코드에 상수로 박혀 있어 지금은 노출 경로가 없고, 공용 HTTP 클라이언트의 redirect 정책을 바꾸는 일이라 이번 범위에서 뺐습니다.

## 근거 문서

- Anthropic: API 버전 `https://platform.claude.com/docs/en/api/versioning`, 2026-10-21 이전 안내 `https://platform.claude.com/docs/en/api/migration-2026-10-21`, 거절과 fallback `https://platform.claude.com/docs/en/build-with-claude/refusals-and-fallback`
- Gemini: `https://ai.google.dev/api/generate-content`, `https://ai.google.dev/api/models`, `https://ai.google.dev/gemini-api/docs/thinking`, `https://ai.google.dev/gemini-api/docs/api-errors`, `https://ai.google.dev/gemini-api/docs/migrate-to-interactions`, `https://ai.google.dev/gemini-api/docs/interactions`

lane 지시문: `docs/utils/2026-12-13-native-fix-lanes/ai-providers.json`
