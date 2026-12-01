# followups-2 lane: AI 인라인 후보확장 검사 흔들림 원인 수정 (2026-12-01, 묶음키 ai-completion-race)

## 1. 대상

- 대상 ID: 없음. 기능 대응표 행 판정은 바꾸지 않습니다.
- 대상 검사: `application::ai_completion_tests::실제_ai_inline의_후보확장은_미리보기_설정과_독립적으로_표시하고_두번에_수락한다` (`native/taide-native-app/src/application-ai-completion-tests.rs`).
- 근거 문서: `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 6절 2026-12-01 항목. 메인 관측은 단독 실행에서도 통과·실패가 섞이고(병합본 13회 중 3회 통과), 실패가 두 갈래(후보가 있는데 첫 Tab이 AI 제안 전체를 수락, 후보 목록이 끝내 채워지지 않음)였습니다.

## 2. 원인 (코드로 확정)

### 2.1 제품 결함: 완성 공급자 집합이 바뀌면 열린 완성 세션을 닫음

- 검사 fixture의 공급자 준비 조건이 `|_, _, _| true`라서 LSP mock(`--native-inlay-hints`, completionProvider 있음)이 준비되기 전에 Ctrl+Space가 눌릴 수 있습니다. 문서 동기화(`reconcile_lsp` → `lsp.sync`)는 `logic`에서만 돌고 서버 초기화는 비동기이므로, Ctrl+Space 시점의 공급자 집합은 실행마다 `{}` 또는 `{LSP}`입니다.
- 진단 실행(임시 계측, 되돌림)에서 실패한 실행의 값: Ctrl+Space 직전 LSP completion 공급자 0개, 요청의 `providers` 0개, Tab 직전 LSP 공급자 1개, 요청은 아직 `providers` 0개. 다른 실패 실행은 Ctrl+Space 직후 대기의 첫 반복에서 세션이 사라져 `AI candidate list` 대기가 10초 뒤 시간 초과(`application-inlay-hints-tests.rs` 106행)로 끝났습니다. 두 실패가 메인이 본 두 갈래와 같습니다.
- 닫는 지점 세 곳: `editor-completion.rs` `State::reconcile`(공급자 집합이 요청의 집합과 다르면 entry 제거), `State::accept`(응답 시점 공급자 집합이 다르면 `close`), `domains/editor.rs` `dispatch_completion`(전송 직전 집합이 다르면 `close`). 세션이 닫히면 Tab 시점에 suggest 위젯이 없으므로 `taide-native-ui/src/editor-completion.rs` `event`의 `shortcut`이 `None`을 내고 `provider.inline_event`가 AI 제안 `sole.extra` 전체를 수락해 본문이 `console.extra`가 됩니다. 대기 전에 닫히면 요청이 다시 생기지 않아 후보 목록이 끝내 채워지지 않습니다.
- 원본 동작: Monaco `suggestModel.js` 127-130행에서 `completionProvider.onDidChange`가 `_updateActiveSuggestSession`(257-266행)을 부르고, 세션이 있으면 `trigger({ auto: this._triggerState.auto, retrigger: true })`로 다시 요청합니다. 공급자가 하나도 없을 때만 `cancel`인데, `editorWorkerService.js` 79행이 모든 언어(`'*'`)에 단어 기반 공급자를 등록하므로 실제로는 항상 재요청입니다. 재요청의 cancel은 `retrigger: true`라 `suggestController.js` 227-229행이 위젯을 숨기지 않고, `suggestWidget.js` 439-442행 `showTriggered`도 위젯이 열려 있으면 아무것도 하지 않으므로 새 결과가 올 때까지 이전 목록과 포커스 항목이 그대로 보입니다.
- TS 원본에서 이 사건이 나는 지점: `src/entities/lsp/lsp-session-registry.ts`의 `ensureLanguageRegistered`가 세션 `initialize` 뒤 `registerCompletion`(Monaco `registerCompletionItemProvider`)을 등록합니다. 즉 LSP가 늦게 준비되면 원본은 열린 suggest 세션을 재요청하고, 네이티브는 닫았습니다.

### 2.2 검사 결함: 포커스 항목이 생기기 전에 Tab을 누름

- 원래 대기 조건은 "완성 요청이 있음"이라 LSP가 먼저 준비된 실행에서는 LSP 응답 전(모델 없음, 선택 항목 없음)에 Tab을 누릅니다. 이때 네이티브는 선택 항목이 없으면 Tab을 AI 인라인으로 넘깁니다(`editor-completion.rs` 1186행).
- 원본도 이 시점의 Tab은 suggest 항목을 수락하지 않습니다: `suggestController.js` 687-702행 `acceptSelectedSuggestion`의 precondition이 `Visible && HasFocusedSuggestion`이고 `editorExtensions.js` 42-55행이 이 precondition을 키 조건에 합칩니다. 반대로 인라인 수락 Tab은 `inlineCompletions/browser/controller/commands.js` 186-188행에서 `SuggestContext.Visible`이 꺼져 있어야 합니다. 따라서 "Tab 한 번에 suggest 후보, 두 번째에 AI 나머지"라는 검사 시나리오의 전제는 포커스 항목이 있는 상태이며, 검사가 그 상태를 기다리지 않은 것이 둘째 원인입니다.

## 3. 구현

- `native/taide-native-app/src/editor-completion-cache.rs`
    - `retarget(entry, providers)`: 공급자 집합이 바뀐 세션을 닫지 않고 새 집합으로 다시 요청합니다. 새 token·취소 watch를 만들고 이전 요청을 취소하며, `providers`와 `query_providers`를 새 집합으로 두고 `complete = false`, `queued = true`로 다음 frame의 `dispatch_completion`이 보내게 합니다. `widget_token`과 모델은 유지해 원본처럼 새 결과가 올 때까지 이전 목록과 선택이 보입니다.
    - 사라진 공급자의 group은 지우고 그때만 모델을 다시 만들게 합니다(아래 5절 결정). 내장 JSON·CSS·HTML·TS 공급 대기는 token으로 결과를 맞추므로 대기 중이었으면 `supplied = false`로 되돌려 다시 공급하게 하고, 클립보드 요청도 `refresh`와 같이 다시 읽게 합니다.
    - `State::retarget(request, providers)`(현재 요청일 때만), `State::has_queued()`.
- `native/taide-native-app/src/editor-completion.rs`: `reconcile`과 `accept`의 공급자 불일치 처리를 `close`에서 `retarget`으로 바꿨습니다. `reconcile`은 조건 사슬을 early return으로 풀었고 나머지 조건(프로젝트·활성·snippet choice·`describes`/`refresh`)은 그대로입니다.
- `native/taide-native-app/src/domains/editor.rs`: `dispatch_completion`의 불일치도 `retarget`으로 바꿨고, `reconcile_editor_features`가 대기 중인 재요청이 있으면 다음 frame을 요청합니다(`logic`의 `accept`·`dispatch`에서 생긴 재요청도 같은 frame의 `ui`에서 보고 repaint를 걸게 됩니다).
- 검사
    - `application-ai-completion-tests.rs`: 원래 검사를 `ai_inline_candidate_extension(false)`로 옮기고 같은 본문에 늦은 LSP 경로 `실제_ai_inline의_후보확장은_늦은_lsp준비에도_완성을_다시요청해_두번에_수락한다`(`true`)를 추가했습니다. fixture 준비 조건은 completion 공급자가 있음으로 바꿨고, 늦은 경로는 Ctrl+Space 직전에 `connect_lsp_mock`으로 LSP bridge를 새로 연결해 공급자 `{}` 상태를 결정적으로 만든 뒤 Ctrl+Space 직후 요청의 공급자 집합이 비었는지 단언합니다(경로가 실행마다 바뀌지 않게 하는 자기 확인). Tab 전 대기는 상태 기반으로 "LSP 공급자가 있고, 세션 요청의 공급자 집합이 그와 같고, 대기 중이 아니며, 후보에 `con`이 있음"입니다. 시간 기반 대기·재시도·제한 시간 변경은 넣지 않았습니다.
    - `editor-completion-tests.rs`: `completion_provider집합이_바뀌면_세션을_유지한채_새집합으로_다시요청한다`(공급자 추가 시 모델·표시 token 유지와 새 집합 재요청, 공급자 제거 시 그 group 제거와 모델 재구성, 응답 시점 불일치도 닫지 않고 재요청).

## 4. 검증

모든 cargo 명령은 `--manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-2`로 한 번에 하나씩 실행했습니다. 반복 실행은 캐시된 경고 재출력을 줄이려고 `--config "build.warnings='allow'"`를 붙였습니다(표시만 바꾸며 재빌드를 일으키지 않음, 경고 확인은 아래 `cargo check`에서 따로 함).

- 수정 전 실패율(이 lane, 원래 제품·검사 코드, `--exact … --test-threads=1`): 14회 중 6회 통과·8회 실패. 처음 4회(임시 계측 2회 포함) 2통과·2실패, 이어서 원래 코드로 되돌린 10회 4통과·6실패. 실패 8회는 Tab 단언(`console.extra`) 4회, `AI candidate list` 대기 시간 초과 4회로 메인이 본 두 갈래와 같습니다.
- 재현 검사: 제품 수정만 임시로 되돌리고 새 검사 `실제_ai_inline의_후보확장은_늦은_lsp준비에도_완성을_다시요청해_두번에_수락한다`를 실행하면 `AI candidate list` 대기에서 실패(세션이 닫혀 다시 생기지 않음)하고, 같은 빌드에서 LSP 준비 경로 검사는 통과했습니다. 제품 수정을 되살리면 둘 다 통과합니다.
- 수정 뒤 대상 검사 단독 30회(`--exact … --test-threads=1`): 30회 모두 통과, 실패 0.
- 수정 뒤 새 늦은 LSP 경로 검사 단독 10회: 10회 모두 통과.
- `application::ai_completion_tests` 모듈 전체 `--test-threads=2`: 10건 통과.
- 부하 조건 `application::ai_` `--test-threads=8`(AI 인라인·AI 편집 앱 검사 17건 동시 실행) 3회: 매회 17건 통과.
- 관련 완성 검사: `completion` 필터 `--test-threads=2` 106건 통과(새 단위 검사 포함, `editor_completion`·`lsp_editor_completion`·consumer·supply 검사 포함). `application::json_tests application::emmet_tests application::inlay_hints_tests domains::editor::typescript_tests` `--test-threads=2` 46건 통과(JSON·CSS·HTML·Emmet·TS 내장 완성 공급 경로 포함). `domains::commands::editor_actions_tests application::auxiliary_window_tests domains::editor::editor_boundary_tests domains::settings::settings_sections_tests` `--test-threads=2` 36건 통과. 완성 공급을 직접 쓰는 시작 검사 `application::startup_tests::actual_app_constructor는_bundle_startup_settings_file_save와_정상_exit_owner를_연결한다` 통과.
- `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check`: 차이 없음.
- `cargo check --quiet --all-targets`(앱 crate, 경고 표시 유지): 종료 코드 0. 바꾼 파일의 새 경고 없음. 남은 경고는 모두 기존 것입니다(vendor crate, `editor-schema-transport.rs`·`preview_svg.rs`·`preview_web_published.rs`의 `fetch_update`, `zen.rs` 543행 `mut`, 사용되지 않는 `editor-code-actions.rs` `is_applying`·`application-inlay-hints-tests.rs` `fixture_with_emmet_peek`). 요청 밖이라 보고만 합니다.
- 실제 앱 경로: `main.rs` → `NativeApplication`의 `logic`(`application.rs` `dispatch_completion`·`poll_lsp`)과 `ui`(`reconcile_editor_features`) → `editor_completion::State`의 `reconcile`·`accept`·`retarget`. 위 앱 lib 검사는 실제 `NativeApplication`과 실제 LSP 프로세스(mock)로 이 경로를 지납니다.
- 실행하지 않은 것: 필터 없는 앱 전체 검사(메인 병합 게이트 몫), UI crate·remote-web 검사(UI crate·taide-model을 바꾸지 않음).

## 5. 결정과 남은 범위

- 결정(원본에 가장 가까운 안): 공급자가 사라진 경우 원본은 새 결과가 올 때까지 이전 목록을 그대로 보여 주지만, 네이티브는 사라진 공급자의 항목만 즉시 지우고 남은 항목으로 목록을 다시 만듭니다. 사라진 공급자(세대가 바뀐 LSP 포함)의 항목을 수락하면 이미 없는 서버의 명령·편집을 적용하게 되므로 이 차이를 두었습니다. 공급자가 추가만 된 경우(이번 원인)는 원본과 같이 이전 목록을 유지합니다.
- 남은 차이(이번 원인 아님, 수정하지 않음): suggest 위젯이 원본 기준으로 보이는데(수동 요청의 "Loading…"이 지연 뒤 그려진 상태, 수동 요청의 "No suggestions" 상태) 포커스 항목이 없을 때, 원본의 Tab은 suggest 수락도 인라인 수락도 아닌 편집기 기본 Tab으로 가지만 네이티브는 `taide-native-ui/src/editor-completion.rs` 1186행에서 AI 인라인 수락으로 넘깁니다. 위젯이 그려지기 전(원본 Hidden)에는 두 쪽 모두 인라인 수락이라 같습니다. 이번 흔들림의 원인이 아니고 UI crate의 키 경로를 바꾸는 일이라 좁은 수정 범위 밖으로 두었습니다. 실행이 필요해지는 시점: 해당 행(편집기 완성·AI 인라인)의 원본 대조를 다시 할 때.

## 6. 수정 (followups-2 lane 리뷰 반영, 2026-12-01)

리뷰 차단 항목은 없었고, 비차단 두 건(`retarget`의 단어 worker 누락, snippet choice 세션의 retarget)을 코드로 확인해 둘 다 실제 결함이라 재현 검사 → 수정 순서로 고쳤습니다.

### 6.1 retarget이 대기 중인 단어 worker를 다시 공급하지 않음

- 원인(코드로 확정): `retarget`은 `entry.cancel.send_replace(true)`로 이전 요청의 watch를 취소하는데, 같은 watch를 쓰는 단어 fallback worker(`editor-completion-supply.rs` `supply` 268-275행)의 `word_result`와 `supplied`는 그대로 두었습니다. worker는 `words()`의 `is_cancelled` 검사로 빈 `Vec`을 돌려주고, `poll_supply`(313-334행)는 새 요청도 같은 snapshot이라 `describes`가 참이므로 그 빈 목록을 `entry.words`로 받습니다. `supplied`가 참으로 남아 다음 `dispatch_completion`의 `supply`도 다시 돌지 않습니다. 결과: 단어 worker가 도는 중에 공급자 집합이 바뀌고 LSP·snippet 후보가 모두 비면 단어 fallback이 사라져 "No suggestions"가 됩니다. 같은 파일 `refresh`는 `word_result = None`을 하므로 `retarget`만 빠져 있었습니다.
- 원본: Monaco `suggestModel.js` `_updateActiveSuggestSession`(257-266행)의 `trigger({ retrigger: true })`는 `providerFilter` 없이 모든 공급자를 다시 부르므로(429-468행) 단어 기반 공급자(`editorWorkerService.js` 79행, 모든 언어)도 새 요청으로 다시 계산됩니다.
- 재현 검사(수정 전 실패 확인): `editor_completion::supply::tests::completion_공급자변경_재요청은_취소된_단어worker의_빈결과대신_단어후보를_다시_공급한다`. 기존 종료 검사와 같이 `max_blocking_threads(1)` runtime에서 blocker로 blocking 스레드를 잡아 두어 단어 worker가 `retarget` 뒤에 돌게 만들고(시간 대기 없음, 채널로 상태 고정), `reconcile`로 공급자를 `{first}` → `{first, second}`로 바꾼 뒤 blocker를 풀고 실제 worker 종료(`tracked_count() == 0`)까지 기다립니다. 이어서 앱의 `dispatch_completion`과 같은 순서(`take_queued` → `supply` → 빈 응답 `accept`)로 진행해 단어 후보 `console`이 보이는지 단언합니다. 수정 전: `left: []`, `right: ["console"]`로 실패.
- 수정: `cache::retarget`에서 `word_result.take()`가 `Some`이면 `supplied = false`(JSON·CSS·HTML·TS 대기 처리와 같은 방식). 다음 `dispatch_completion`의 `supply`가 새 요청으로 snippet·내장 공급과 단어 worker를 다시 돌립니다.

### 6.2 snippet choice 세션이 LSP 공급자로 retarget됨

- 원인(코드로 확정): choice 세션은 `editor-completion-provider.rs` `choice`(297-318행)가 `begin(.., HashSet::new())`로 공급자 `{}`인 세션을 만들고 choice 항목을 `snippets`에 넣습니다. `reconcile`은 `entry.choice.is_none()`일 때만 retarget하지만 `State::accept`와 `dispatch_completion`에는 choice 가드가 없었습니다. choice placeholder 안에서 커서가 origin 앞으로 가면 `refresh`가 restart로 `queued`를 세우고, LSP completion 공급자가 있는 문서에서는 `dispatch_completion`이 `{}`와 LSP 집합의 불일치를 보고 LSP 집합으로 retarget해 choice 목록에 LSP 후보가 섞였습니다. ai-completion-race 수정 전에는 같은 경우 세션을 닫았습니다(그것도 원본과 다름).
- 원본: Monaco `snippetController2.js` 113-162행이 choice 공급자를 `exclusive: true` selector로 등록하고, `languageFeatureRegistry.js` 128-143행이 exclusive selector가 맞으면 다른 모든 공급자의 점수를 0으로 만듭니다. 따라서 choice가 활성인 동안 재요청(`suggestModel.js` 638-646행 커서 왼쪽 이동, `_updateActiveSuggestSession`)은 choice 공급자만 부릅니다. 다른 공급자 등록·변경이 있어도 choice 목록만 다시 계산됩니다.
- 재현 검사(수정 전 실패 확인): `editor_completion::tests::completion_snippet_choice_재요청은_lsp_공급자집합과_달라도_choice후보만_다시_보인다`. 공급자 `{}` 세션에 choice 항목(`const`)과 `choice`를 두고 `refresh` restart와 같은 재요청 상태(`complete = false`, `queue`)를 만든 뒤, `dispatch_completion`과 같이 LSP 공급자 집합으로 `State::retarget`과 `accept`를 부릅니다. retarget하지 않고, 요청이 현재로 남고, 새 재요청이 없으며, 후보가 `["const"]`뿐인지 단언합니다. 수정 전(`accept` 부분): `accept`가 LSP 집합으로 retarget해 `Ok(false)`를 돌려 실패.
- 수정: 공급자 불일치 판단을 `cache::retarget` 한 곳으로 모았습니다. `retarget(entry, &providers) -> bool`은 choice 세션이거나 집합이 같으면 `false`(아무것도 바꾸지 않음), 그 밖에는 기존 재요청을 하고 `true`입니다. `accept`는 `true`일 때만 `Ok(false)`로 끝나고, `State::retarget`은 현재 요청이면서 retarget했을 때 `true`이며, `dispatch_completion`은 `true`일 때만 `continue`합니다. choice 세션은 `supply`(이미 공급됨) → 빈 응답 `accept`로 choice 항목만 다시 보입니다. 리뷰가 권한 "`State::retarget`에서 choice면 건너뛰기"만 하면 `dispatch_completion`이 `continue`해 `complete = false`인 세션이 다시 요청되지 않고 대기 상태로 남으므로, `accept`까지 같은 판단을 쓰게 했습니다. `reconcile`은 choice 세션에 공급자 조회를 하지 않던 기존 가드를 유지합니다.

### 6.3 남은 차이와 범위

- 6.1의 다시 공급은 `supply`가 모델을 비우므로, 단어 worker나 내장 공급이 대기 중일 때 공급자 집합이 바뀌면 새 응답이 올 때까지 이전 목록 대신 대기 상태가 보입니다(원본은 이전 목록 유지). 대기 중이 아니었으면 이전과 같이 목록을 유지합니다. 단어 worker만 다시 돌리려면 `supply`를 나누어야 해서 좁은 수정 범위 밖으로 두었습니다.
- 앱 수준 경로: `main.rs` → `NativeApplication`의 `logic`(`dispatch_completion`·`poll_lsp`의 `accept`)과 `ui`(`reconcile_editor_features` → `reconcile`) → `cache::retarget`. 6.1·6.2의 앱 수준 재현(실제 LSP mock + 큰 문서의 단어 worker 경합, 실제 snippet choice + LSP 준비)은 시점을 결정적으로 만들 seam이 없어 단위 검사로 고정했고, 앱 경로는 기존 늦은 LSP 앱 검사가 같은 `retarget` 호출 지점을 지납니다.

### 6.4 검증

모든 cargo 명령은 `--manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-2`입니다.

| 명령 | 결과 |
| --- | --- |
| 수정 전 `cargo test --quiet … -- 공급자변경_재요청은_취소된_단어worker 재요청은_lsp_공급자집합과_달라도 --test-threads=2` | 2 실패(기대대로): 단어 검사 `left: []`, `right: ["console"]`; choice 검사 `accept`가 `Ok(false)` |
| 수정 뒤 `cargo test --quiet … -- completion --test-threads=2` | 108 통과(앞선 106 + 새 2) |
| `cargo test --quiet … -- application::ai_completion_tests --test-threads=2` | 10 통과 |
| `cargo test --quiet … -- ai_inline의_후보확장은 --test-threads=1` 5회 | 매회 4 통과(대상 검사·늦은 LSP 검사 포함), 실패 0 |
| 부하 `cargo test --quiet … -- application::ai_ --test-threads=8` | 17 통과 |
| `cargo test --quiet … -- application::json_tests application::emmet_tests application::inlay_hints_tests domains::editor::typescript_tests --test-threads=2` | 46 통과(내장 JSON·CSS·HTML·Emmet·TS 공급의 재공급 경로) |
| `cargo check --quiet --all-targets --manifest-path native/taide-native-app/Cargo.toml …` | 종료 코드 0, 새 경고 없음(남은 경고는 4절과 같은 기존 것) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 처음 새 choice 검사의 `accept` 호출 1곳 위반 → 수정 뒤 차이 없음 |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인 병합 게이트 몫), UI crate·remote-web 검사(UI crate·taide-model을 바꾸지 않음), 새 사용자 문구가 없어 `string_audit`.

