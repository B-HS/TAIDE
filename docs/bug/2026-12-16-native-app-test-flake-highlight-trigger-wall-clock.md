# 아웃라인 시작 검사가 F8 강조 지연 deadline을 실제 시계와 비교해 과부하에서 실패한다

- 날짜: 2026-12-16
- 대상 검사: `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`
- 처음 관찰: fix-desktop-11 typescript 묶음의 16-thread 저우선순위 앱 lib 전체 실행 1(`docs/quality-assurance/2026-12-16-native-lane-fix-desktop-11-typescript.md` 6.1절), `application-startup-tests.rs:3582:5: assertion failed: peek_trigger_deadline > Instant::now()`
- 분류: 검사 결함(제품 동작 변경 없음)
- 수정 기록: `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-11-remaining.md`

## 원인

검사는 F8(키맵으로 `monaco.editor.action.wordHighlight.trigger`에 묶음)을 보낸 paint 뒤에 `editor_highlights.rendering_deadline`을 읽고 `deadline > Instant::now()`를 단언했습니다. 같은 모양이 두 곳에 있었습니다(고친 뒤 줄로 본문 F8: 2680~2716행, peek F8: 3570~3600행). 앱 검사 파일 전체에서 `> Instant::now()` 꼴의 남은 시간 단언을 찾아 이 둘뿐임을 확인했습니다(그 밖은 모두 대기 deadline). 제품은 명시적 강조 요청을 받은 시각에 `render_after = now + TRIGGER_DELAY`(250 ms, `editor-highlights.rs` 595~626행)를 기록하므로, 키를 처리한 paint와 단언 사이(본문 쪽은 paint가 하나 더 있음)에 검사 스레드가 250 ms 넘게 밀리면 deadline이 이미 지나 단언이 실패합니다. 제품이 지연을 두지 않은 것이 아니라 검사가 실제 시계의 남은 시간을 단언한 것입니다. 원인 유형 (사)(시간에 기대는 단언이 실행 속도에 묶임)의 실제 시계 판입니다.

## 재현(결정적)

임시 주입(지움): 두 단언 앞에 `std::thread::sleep(300 ms)`. `cargo test --quiet … --lib -- --test-threads=1 actual_app의_아웃라인_workspace_심볼과_구문_접기는` → `panicked at src/application-startup-tests.rs:2712:5: actual F8 must dispatch the delayed explicit trigger`, `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1420 filtered out; finished in 1.23s`. 실패 실행 기록의 peek 쪽 단언과 같은 모양입니다.

## 해결

F8 paint 직전 시각 `before`를 기록하고 `deadline >= before + TRIGGER_DELAY`를 단언합니다. 제품 deadline은 키를 처리한 시각(≥ `before`) + 250 ms이므로 실행 속도와 무관하게 참이고, 지연 없이 바로 그리게 바뀌면(deadline이 처리 시각과 같아지면) 실패합니다. 실패 메시지에 키부터 deadline까지 걸린 시간을 넣었습니다. 단언이 참조할 수 있게 `editor_highlights::TRIGGER_DELAY`의 공개 범위만 `pub(crate)`로 바꿨습니다(값·동작 그대로). 강조가 보인 뒤의 `Instant::now() >= deadline` 단언과 "F8 직후 강조 없음" 단언은 그대로 둡니다(둘 사이에 logic이 돌지 않아 응답이 소비되지 않으므로 실제 시계에 묶이지 않음, 아래 검증).

## 검증

- 같은 300 ms 주입(본문 F8 뒤 두 번째 paint 앞, peek F8 단언 앞)을 둔 채 고친 코드: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1420 filtered out; finished in 2.83s`. 주입은 지웠습니다.
- 단독 반복·앱 lib 전체 실행은 QA 문서에 적었습니다.

## 원본

원본 Monaco word highlighter도 명시적 trigger 뒤 250 ms 지연으로 장식을 그립니다(native 상수가 이를 옮긴 것). 제품 코드를 바꾸지 않았으므로 원본과 다른 점이 없습니다.
