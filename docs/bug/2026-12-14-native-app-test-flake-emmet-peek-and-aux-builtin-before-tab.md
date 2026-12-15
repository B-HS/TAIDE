# 실제 App의 Emmet 검사 두 개가 내장 HTML 완성이 끝나기 전에 Tab을 누른다

- 날짜: 2026-12-14~15
- 대상 검사(정적 탐색에서 찾음, 앞 lane `flaky-emmet`과 같은 원인 유형 (다))
    - `application::emmet_tests::실제_emmet의_다른파일_html_peek는_source만_수락하고_owner_디스크_닫힘을_보존한다`(`--features inspection`, 병합 게이트 `app-inspection` 단계)
    - `application::auxiliary_window_tests::실제_app_보조_창_html_편집기도_emmet_축약식을_공급_수락하고_되돌린다`
- 분류: 검사 결함(제품 동작은 원본과 같음)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md`
- 같은 원인 앞 기록: `docs/bug/2026-12-14-native-app-test-flake-emmet-builtin-before-tab.md`

## 원인

- 두 검사는 HTML 문서에서 완성 Trigger를 보낸 뒤 "후보 목록에 Emmet 후보가 있음"을 기다리고 곧바로 Tab을 누릅니다.
- `candidates()`(`editor-completion-supply.rs` 339~356행)는 LSP 공급자가 끝나면(`entry.complete`) 동기로 만들어진 Emmet 후보를 돌려주지만, 그때 내장 HTML 완성(`editor-completion-html.rs` → `json::spawn_worker`, blocking 작업)은 아직 끝나지 않았을 수 있습니다. 그동안 `State::pending`이 참이고(`entry.json.is_some()`, `editor-completion.rs` 373~387행) `model()`이 `None`이라 위젯은 Tab을 받지 않고, Tab은 편집기의 들여쓰기로 갑니다.
- 같은 파일의 다른 Emmet 검사(`actual_emmet`, `application-emmet-tests.rs` 343~358행 부근)는 이미 "built-in completion settled"(`!pending`)를 기다리고 한 프레임을 그린 뒤 Tab을 누릅니다. 두 검사만 그 대기가 빠져 있었습니다.
- 원본 근거: 앞 기록과 같습니다. 수동 요청이면 Monaco는 결과 전 Loading 위젯을 띄우고 그동안 Tab은 편집기 기본 동작입니다(native 검사 `ai_inline_tab_under_suggest_message`가 같은 동작을 단언).

## 재현(결정적, 임시 검사·임시 hook, 모두 지움)

`editor-completion.rs`에 `#[cfg(test)]` 임시 메서드를 두어 내장 완성의 `oneshot` 수신자를 검사가 쥔 채널로 바꾸고(응답 지연 주입), 원래 검사와 같은 순서로 Emmet 후보를 기다린 뒤 Tab을 눌렀습니다.

- peek 검사 복제: 임시 출력 `DIAG before tab: pending=true` → `panicked at src/application-emmet-tests.rs:94:5: left: "div.foo " right: "<div class=\"foo\"></div>"`
- 보조 창 검사 복제: 임시 출력 `DIAG aux before tab: pending=true`, Tab 뒤 `text="div.foo>span    "` → `panicked at src/application-auxiliary-window-tests.rs:122:9: phase=diag auxiliary Emmet accepted`

## 해결

두 검사 모두 Emmet 후보 대기 뒤 `!pending`(내장 완성 종료)을 기다리고 한 프레임을 그린 다음 Tab을 누릅니다(`actual_emmet`과 같은 순서). 같은 지연 주입 뒤 응답을 보내면 고친 대기가 종료를 기다렸고 Tab이 축약식을 확장해 통과했습니다.

## 남은 위험

- 이 두 검사는 수집 실행(기본 feature 앱 lib)에서 실패한 기록이 없습니다. 정적 탐색에서 같은 모양으로 찾았고 결정적 주입으로 결함을 확인했습니다.
