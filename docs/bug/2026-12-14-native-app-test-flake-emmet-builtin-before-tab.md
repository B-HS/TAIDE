# 편집 뒤 다시 연 완성 목록의 내장 HTML 완성이 끝나기 전에 Tab을 누르면 확장되지 않는다

- 날짜: 2026-12-14
- 대상 검사: `editor_completion::consumer_tests::emmet_tests::native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다`(flaky-emmet), 같은 모양의 `native_emmet의_다중커서와_mirror는_실제문서에_한번의_undo로_삽입한다`
- 처음 관찰: CI run 49108592271(커밋 c424d3ec) `src/editor-completion-emmet-consumer-tests.rs:144` `left: "div.foo ", right: "<div class=\"foo\"></div>"`. 앞 묶음 부하 실행 1과 최종 실행 1에서도 같은 메시지.
- 분류: 검사 결함(제품 동작은 원본과 같음)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md`

## 증상

`div`에서 완성을 연 뒤 `.foo`를 입력하고 두 프레임 뒤 Tab을 누르면, Tab이 완성 수락이 아니라 들여쓰기로 처리되어 `div.foo `(다음 탭 위치까지 공백 1)가 남았습니다.

## 원인

- `.foo` 입력에서 단어 시작이 바뀌므로 `cache::refresh`가 기존 목록을 닫고(`editor-completion-cache.rs` 112행 `word.start != tracked…` → `Ok(false)` → `close`), 다음 프레임의 자동 재요청이 새 목록을 엽니다. 새 요청은 내장 HTML 완성(`editor-completion-html.rs` → `json::spawn_worker`, blocking 작업)을 다시 띄웁니다.
- 내장 완성이 끝나기 전에는 `State::pending`이 참이고(`entry.json.is_some()`, `editor-completion.rs` 373~387행) `model`이 `None`이라 위젯은 수락할 후보가 없습니다. 그 프레임의 Tab은 편집기의 들여쓰기로 갑니다.
- 검사는 `.foo` 뒤 두 프레임 만에 Tab을 눌렀고, 그 사이에 기다린 것은 동기로 만들어지는 Emmet 후보(`emmet_items`)였습니다. Tab 수락에 필요한 상태(내장 완성이 끝나 목록이 그려짐)는 기다리지 않았습니다. 부하가 없으면 내장 완성이 한 프레임 안에 끝나 통과했고, 부하가 크면 늦어 실패했습니다.
- 원본 근거: Monaco는 자동 요청(`auto`)이면 결과가 올 때까지 위젯을 띄우지 않고(`suggestWidget.js` `showTriggered` 439~448행, 자동이면 Loading 상태도 만들지 않음) 그동안 Tab은 일반 입력입니다. 결과가 오기 전 Tab이 확장되지 않는 것은 원본과 같습니다.

## 재현(결정적)

임시 검사에서 `.foo` 뒤 재요청 프레임 다음에 내장 완성의 `oneshot` 수신자를 검사가 쥔 채널로 바꿔(응답 지연 주입) Tab을 누르면 매번 CI와 같은 `left: "div.foo "`로 실패했습니다. 임시 출력: `.foo` 프레임 직후 목록 없음(`entry=false`), 재요청 프레임 뒤 `json=true complete=true emmet=1`. 같은 주입 뒤 응답을 보내고 `settle_builtin`과 한 프레임을 거쳐 목록이 그려진 다음 Tab을 누르면 `<div class="foo"></div>`로 통과했습니다. 임시 검사는 지웠습니다.

## 해결

두 검사 모두 Tab 전에 `settle_builtin`(내장 완성 대기)과 한 프레임을 거친 뒤 `geometry.rows`가 비어 있지 않음(목록이 그려짐)을 단언합니다. 같은 파일의 여섯 언어 검사·peek 검사가 이미 쓰는 순서입니다.

## 남은 위험

- 원본과 다른 점 관찰: 원본 Monaco는 입력으로 목록을 다시 요청할 때 완결된 공급자의 결과를 재사용하고 불완전 공급자만 다시 부릅니다(`suggestModel.js` `_onNewContext` 652~687행). native는 단어 시작이 바뀌면 목록을 닫고 모든 공급자를 다시 부릅니다. 이번 흔들림의 원인은 아니며(원본도 자동 요청 결과 전 Tab은 확장되지 않음) 이 묶음 범위 밖이라 QA 테스트 부채에 적었습니다.
