# CI frontend 단위 검사 1건이 앞 파일의 spy 때문에 실패

## 대상 파일

- `src/shared/testing/dom-preload.ts`
- `src/widgets/window-chrome/status-bar-content.test.tsx`, `src/widgets/search-panel/search-panel-container.test.tsx`
- 같은 종류로 함께 고친 검사 파일의 목록은 `docs/quality-assurance/2026-12-22-native-lane-fix-frontend-1-test-isolation.md`에 있습니다.

## 증상

CI의 frontend job(ubuntu, bun 1.3.14, `bun run test`)에서 'SearchPanelContainer 실시간 검색 (d-58 §1.B B4) > Enter 실행의 실패는 토스트로 알린다' 1건이 실패했습니다. 기대한 오류 toast는 `["regex parse error"]`인데 뒤에 `"settings.saveFailed"`가 하나 더 들어왔습니다. 2026-12-17에는 흔들림으로 기록했지만, 2026-12-21~22의 push 7건에서는 7번 모두 같은 값으로 실패했습니다.

## 재현

```
bun test ./src/widgets/window-chrome/status-bar-content.test.tsx ./src/widgets/search-panel/search-panel-container.test.tsx
```

수정 전에는 13 pass, 1 fail이고 종료 코드가 1입니다. 두 파일의 순서를 바꾸거나 따로 돌리면 통과합니다. 경로 앞의 `./`가 있어야 인자 순서대로 돕니다. `./`가 없으면 bun이 인자를 필터로 다루어 순서와 무관하게 상태바 파일이 먼저 돌았습니다.

## 원인

1. `status-bar-content.test.tsx`의 마지막 검사가 실제 `settings.ipc`의 `updateSettings`에 spy를 겁니다. 이때 spy는 실제 `updateSettings`를 원본으로 기억합니다.
2. 공용 preload는 `beforeEach`에서만 `mock.restore()`를 불렀습니다. 그래서 이 spy는 다음 검사가 시작될 때까지 남습니다.
3. 다음 파일인 `search-panel-container.test.tsx`의 본문이 먼저 실행되어, `mock.module`이 `updateSettings`를 항상 성공하는 가짜로 바꿉니다.
4. 이 파일의 첫 검사 직전에 `mock.restore()`가 돌면서, spy가 기억하던 실제 `updateSettings`를 가짜 위에 다시 씁니다.
5. 검사 환경에는 Tauri가 없으므로 실제 `updateSettings`는 실패합니다. Enter 실행이 검색 이력을 저장하다가 실패해 `settings.saveFailed` toast가 추가됩니다.

이미 평가된 `settings.query.ts`가 실제 모듈에 묶인 채 남는다는 가설은 맞지 않았습니다. `mock.module` 직후 `settingsQueryOptions().queryFn`이 가짜 `getSettings`를 가리키는 것을 확인했습니다.

앱 동작의 결함은 아닙니다. 설정 저장이 실패하면 toast로 알리는 것은 제품이 의도한 동작입니다.

## 해결

- 새는 쪽: preload의 `afterEach`에서 `cleanup()` 다음에 `mock.restore()`를 부릅니다. 모든 검사 파일의 spy가 그 검사가 끝날 때 되돌려집니다.
- 당하는 쪽: 검색 패널 검사는 `settings.ipc`를 `mock.module`로 바꾸지 않고, 자기 `beforeEach`에서 `spyOn`으로 성공하는 가짜를 겁니다. 앞 파일이 무엇을 남겼는지와 무관하게 성립합니다.
- 두 수정은 각각 하나만 적용해도 재현 명령이 통과합니다.
- 실패하던 단언 `toEqual([SEARCH_FAILURE_MESSAGE])`는 그대로 두었습니다. 기다리는 시간도 늘리지 않았습니다.

## 검증

로컬 bun 1.4.5(macOS)에서 확인했습니다.

- 두 파일을 두 순서로 함께, 그리고 각각 따로 실행: 모두 종료 코드 0
- 전체 실행: 2980 pass, 0 fail
- `--randomize --seed=1`~`5`: 모두 2980 pass(수정 전에는 다섯 번 모두 실패)
- `--isolate`: 2980 pass(수정 전에는 파일 3개가 로드에 실패)

## 남은 위험

- CI의 bun 1.3.14와 ubuntu에서는 아직 실행하지 않았습니다. push 뒤 frontend job의 결과로 확정합니다.
- `mock.module`은 되돌릴 방법이 없어, 대체한 모듈이 프로세스가 끝날 때까지 남습니다. 남은 목록은 QA 문서의 테스트 부채에 있습니다.
