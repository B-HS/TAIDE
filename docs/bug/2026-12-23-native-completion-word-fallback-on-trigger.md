# 2026-12-23 native에서 띄어쓰기만 해도 단어 목록이 뜨고 Enter가 첫 단어를 넣음

## 증상

- TypeScript 파일의 주석에 `// hello `를 치면 문서 속 단어 목록이 뜹니다. 여기서 Enter를 누르면 줄이 바뀌지 않고 첫 단어가 들어갑니다(`// hello Date`).
- `const x = ` 뒤처럼 띄어 쓰는 모든 자리에서 같은 일이 생깁니다.

## 원인

1. 띄어쓰기는 vtsls가 선언한 trigger character입니다. native는 trigger character로 시작한 요청에도 모든 공급자를 불렀고, 서버가 0건을 주면 문서 속 단어로 목록을 채웠습니다. Monaco는 그 글자를 선언한 공급자만 부릅니다(`suggestModel.js` `checkTriggerCharacter`의 `providerFilter`). 단어 공급자는 trigger character가 없어 불리지 않습니다.
2. 요청에 `context`를 싣지 않았습니다. `contextSupport`를 선언하고도 싣지 않는 것은 원본도 같지만, vtsls는 `context`가 있어야 띄어쓰기에서 빈 목록을 줍니다.

## 해결

- 세션이 시작한 글자와 그 글자를 선언한 서버를 요청이 기억합니다(`TriggerCharacter`). 내장 JSON·CSS·HTML·TypeScript 서비스와 Emmet도 그 글자를 선언했을 때만 부르고, 사용자 스니펫과 문서 속 단어는 부르지 않습니다. 이미 떠 있는 목록에 맞는 후보가 남아 있으면 부르지 않은 공급자의 후보는 이어 씁니다.
- 커서가 단어 끝이면 trigger character로 시작하지 않고 빠른 제안을 따릅니다(Monaco `LineContext.shouldAutoTrigger`).
- `textDocument/completion`에 `context`를 싣습니다. 직접 호출과 글자 입력은 1, trigger character는 2와 그 글자, 불완전한 목록의 재요청은 3입니다.

원본은 `context`를 싣지 않아 `const x = ` 뒤에 전체 목록이 뜹니다. 메인이 원본의 결함으로 정해 재현하지 않았습니다.

## 함께 고친 것

- 불완전한 목록을 다시 요청하는 동안 옛 후보가 하나도 맞지 않으면 세션이 닫혔습니다. 이제 응답을 기다립니다.
- 내장 서비스의 불완전한 목록(CSS `width:` 뒤 숫자 등)은 다시 요청되지 않았습니다. 이제 그 서비스를 다시 부릅니다.
- 팔레트에서 실행한 Trigger Suggest가 아무 일도 하지 않았습니다. 본문에 초점을 돌려준 뒤 엽니다.

## 검증

앱 단위 검사 6개, 실제 App 검사 3개(가짜 서버의 새 방식 `--native-completion-contexts`), 실제 vtsls. 가짜 서버는 이제 `context`가 없는 완성 요청을 거절합니다. QA `2026-12-23-native-lane-fix-desktop-33-core.md`.
