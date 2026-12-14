# 데스크톱 AI 인라인 편집: 백틱만 있는 응답에서 fence 제거가 panic

> 작성일: 2026-12-14 · lane `fix-desktop-3` logic 묶음(d3-code-fence) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-logic.md`

## 대상 파일

- `native/taide-native-app/src/editor-ai-edit.rs` `strip_code_fence`

## 증상

AI 인라인 편집(Cmd+I)의 응답 본문이 백틱 4개(`` ```` ``)나 5·6개처럼 fence 표시만으로 이루어지면, 응답을 받는 프레임에서 앱이 `byte range starts at 3 but ends at 1`로 panic 합니다. 진입 경로는 `editor-completion-provider.rs`의 `inline_edit.poll` → `editor_ai_edit::State::poll` → `strip_code_fence`이고 화면 그리기 중에 일어납니다.

## 원인

여는 fence 위치 `open`과 마지막 fence 위치 `close`가 겹칠 때(`"````"`이면 `open = 0`, `close = 1`), 여는 줄 끝이 없으면 본문 시작을 `open + 3`으로 잡아 `start > close`가 됩니다. 그 상태로 `trimmed[start..close]`를 잘라 panic 했습니다.

## 원본 동작

`src/shared/lib/inline-edit-fence.ts` 15-27행은 같은 계산 뒤 `trimmed.slice(contentStart, closeStart)`를 씁니다. JS `slice`는 시작이 끝보다 크면 빈 문자열을 돌려주므로 결과는 `""`이고, `src/features/editor/ai-inline-edit.ts` 260-265행이 빈 결과에 `ai.inlineEditEmptyResponse` 오류 toast를 띄우고 세션을 닫습니다. 원본을 bun으로 직접 실행한 결과(`docs/utils/2026-12-14-inline-edit-fence-oracle.mjs`)를 검사 기대값으로 썼습니다.

## 해결

`trimmed.get(start..close)`가 없으면(역전 범위) 빈 문자열을 돌려줍니다. 빈 결과는 기존 경로대로 `Poll::Empty` → `EditNotice::Empty` → `ai.inlineEditEmptyResponse` toast와 세션 닫기로 이어집니다.

## 검사

- `editor_ai_edit::tests::ai_edit의_fence_제거는_백틱만_여는_fence만_언어표기만_있는_응답도_원본_결과를_낸다`(원본 oracle 11개 입력)
- `application::ai_edit_tests::실제_ai_edit의_백틱만_있는_응답은_panic없이_빈응답_toast를_띄우고_세션을_닫는다`(실제 App: Cmd+I → 지시 입력 → Enter → 응답 수신 → 오류 toast·세션 닫힘·문서와 디스크 불변·task 0)
