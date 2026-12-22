# fix-frontend-1 test-isolation: 검사 파일 사이의 상태 누수 수정

- 날짜: 2026-12-22
- 대상 ID: f1-search-panel-leak, f1-settings-ipc-sweep, f1-order-sweep
- 환경: macOS, 로컬 bun 1.4.5. CI는 ubuntu와 bun 1.3.14를 쓰며, 이 lane에서는 CI 환경으로 실행하지 않았습니다.
- 버그 문서: `docs/bug/2026-12-22-frontend-test-cross-file-mock-leak.md`
- 제품 코드, 실행 설정(package.json, bunfig.toml, CI yml), 기능표는 바꾸지 않았습니다.

## 판정

| ID | 판정 | 고친 파일 | 근거 검사 |
| --- | --- | --- | --- |
| f1-search-panel-leak | fixed | `src/shared/testing/dom-preload.ts`, `status-bar-content.test.tsx`, `search-panel-container.test.tsx` | 재현 명령 1 → 0, 'Enter 실행의 실패는 토스트로 알린다' |
| f1-settings-ipc-sweep | fixed | 위 파일과 `settings.query.test.ts`, `use-explorer-auto-reveal.test.tsx` | 조합 21개를 세 방식으로 실행해 모두 종료 코드 0 |
| f1-order-sweep | fixed | 아래 "순서 의존" 표의 파일 | seed 1~5 모두 2980 pass |

실패하던 단언 `expect(errorMessages).toEqual([SEARCH_FAILURE_MESSAGE])`는 바꾸지 않았습니다. 건너뛴 검사나 늘린 대기 시간도 없습니다.

## 실패 기록과 통과 기록

수정 전, 재현 명령(`bun --cwd=<worktree> test src/widgets/window-chrome/status-bar-content.test.tsx src/widgets/search-panel/search-panel-container.test.tsx`)의 출력입니다. 종료 코드는 1입니다.

```
error: expect(received).toEqual(expected)
    "regex parse error",
+   "settings.saveFailed",
(fail) SearchPanelContainer 실시간 검색 (d-58 §1.B B4) > Enter 실행의 실패는 토스트로 알린다
 13 pass
 1 fail
```

| 실행 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 상태바, 검색 패널(지시된 명령) | 1 (13/1) | 0 (14/0) |
| 인자 순서만 바꿈 | 1 (13/1) | 0 (14/0) |
| `./`로 고정, 상태바 → 검색 패널 | 1 (13/1) | 0 (14/0) |
| `./`로 고정, 검색 패널 → 상태바 | 0 (14/0) | 0 (14/0) |
| 상태바만 | 0 (2/0) | 0 (2/0) |
| 검색 패널만 | 0 (12/0) | 0 (12/0) |

칸의 형식은 "종료 코드 (통과/실패)"입니다. 지시된 명령에서 인자 순서를 바꿔도 결과가 같았던 이유는, bun이 `./`로 시작하지 않는 인자를 파일 이름 필터로 다루어 두 경우 모두 상태바 파일을 먼저 돌렸기 때문입니다.

## 기전 확인

두 검사 파일과 preload에 임시 기록을 넣어 `settingsIpc.updateSettings`의 정체를 시점별로 관찰했습니다. 임시 기록은 되돌렸습니다.

| 시점(상태바 → 검색 패널 순서) | `updateSettings` |
| --- | --- |
| 상태바 파일 로드 | 실제 구현 |
| 상태바 `afterAll` | spy |
| 검색 패널, `mock.module` 직전 | 앞 파일의 spy |
| 검색 패널, `mock.module` 직후 | 성공하는 가짜 |
| 검색 패널, 첫 검사의 `beforeEach`(preload의 `mock.restore` 뒤) | 실제 구현 |

- 후보 (나)가 맞습니다. 앞 파일의 마지막 spy가 뒤 파일의 `mock.module`보다 늦게 되돌려지면서, spy가 기억하던 실제 구현을 가짜 위에 다시 씁니다. 그 뒤로 이 파일의 모든 검사가 실제 구현을 씁니다.
- 후보 (가)는 맞지 않습니다. 상태바 파일이 `settings.query.ts`를 먼저 평가한 상태에서도, `mock.module` 직후 `settingsQueryOptions().queryFn`은 가짜 `getSettings`를 가리켰습니다. bun 문서(`bun-types/docs/test/mocks.mdx`)도 이미 import한 모듈의 묶음이 갱신된다고 설명합니다.
- 반대 순서에서는 되돌릴 spy가 없어 가짜가 유지됐습니다.

## 고친 방법과 이유

- 새는 쪽은 공용 preload에서 고쳤습니다. `afterEach`에서 `cleanup()` 다음에 `mock.restore()`를 부릅니다. spy를 거는 검사 파일이 21개이므로 파일마다 되돌리기를 넣는 것보다 한 곳에서 시점을 바로잡는 편이 빠짐이 없습니다. `cleanup()`을 먼저 두어, 언마운트 효과가 부르는 함수는 아직 spy가 받습니다.
- 상태바 검사는 `window.__TAURI_INTERNALS__`를 `undefined`로 두지 않고 속성을 지웁니다. 하네스의 기본 상태가 "없음"이기 때문입니다.
- 당하는 쪽인 검색 패널 검사는 `settings.ipc`의 `mock.module`을 없애고, 자기 `beforeEach`에서 `spyOn`으로 `getSettings`와 `updateSettings`의 성공을 겁니다. preload의 `beforeEach`가 먼저 돈 뒤에 걸리므로 덮어쓰이지 않습니다.
- 두 수정이 독립적으로 성립하는지 하나씩만 적용해 재현 명령을 돌렸고, 각각 종료 코드 0이었습니다. preload만 고친 상태에서는 조합 표의 2, 6, 11번도 통과했습니다.

## settings.ipc를 쓰는 검사 파일 7개(수정 전 상태)

| 파일 | `settings.ipc` 사용 | 되돌리지 않던 것 | 처리 |
| --- | --- | --- | --- |
| `keybindings-runtime-provider` | `spyOn` 1곳 | 마지막 spy가 다음 파일까지 남음. monaco 모듈 mock. URL은 `afterEach`에서 되돌림 | preload로 해결 |
| `status-bar-content` | `spyOn` 2곳 | 마지막 spy가 다음 파일까지 남음. monaco 모듈 mock. `__TAURI_INTERNALS__`를 `undefined`로 둠 | preload와 `afterAll` 수정 |
| `search-panel-container` | `mock.module`, `spyOn` 2곳 | 모듈 mock 5개(sonner, monaco, search.ipc, settings.ipc, layout.ipc) | settings.ipc를 `spyOn`으로 전환 |
| `use-explorer-auto-reveal` | `mock.module` | 모듈 mock 3개(monaco, layout.ipc, settings.ipc). URL은 `finally`에서 되돌림 | settings.ipc를 `spyOn`으로 전환 |
| `git-panel` | 설명 주석에만 등장 | monaco 모듈 mock. `offsetWidth`·`offsetHeight`는 `afterAll`에서 되돌림 | 사실과 달라진 주석 정정 |
| `settings.constant` | 실제 `emptySettingsPatch` 사용 | 없음 | 당하는 쪽. 새는 쪽 두 파일을 고쳐 해결 |
| `settings.query` | `mock.module` | 모듈 mock 1개 | `spyOn`으로 전환 |

이제 `settings.ipc`를 `mock.module`로 대체하는 검사 파일은 없습니다.

### 조합 21개

칸의 형식은 "종료 코드 (통과/실패)"입니다. "지시된 명령"은 `bun --cwd=<worktree> test <A> <B>`이고, 뒤의 두 열은 `./`를 붙여 순서를 고정한 실행입니다.

| 번호 | A + B | 수정 전, 지시된 명령 | 수정 후, 지시된 명령 | 수정 후, A → B | 수정 후, B → A |
| --- | --- | --- | --- | --- | --- |
| 1 | keybindings-runtime-provider + status-bar-content | 0 (6/0) | 0 (6/0) | 0 (6/0) | 0 (6/0) |
| 2 | keybindings-runtime-provider + search-panel-container | 1 (15/1) | 0 (16/0) | 0 (16/0) | 0 (16/0) |
| 3 | keybindings-runtime-provider + use-explorer-auto-reveal | 0 (16/0) | 0 (16/0) | 0 (16/0) | 0 (16/0) |
| 4 | keybindings-runtime-provider + git-panel | 0 (22/0) | 0 (22/0) | 0 (22/0) | 0 (22/0) |
| 5 | keybindings-runtime-provider + settings.constant | 0 (10/0) | 0 (10/0) | 0 (10/0) | 0 (10/0) |
| 6 | keybindings-runtime-provider + settings.query | 1 (7/6) | 0 (13/0) | 0 (13/0) | 0 (13/0) |
| 7 | status-bar-content + search-panel-container | 1 (13/1) | 0 (14/0) | 0 (14/0) | 0 (14/0) |
| 8 | status-bar-content + use-explorer-auto-reveal | 0 (14/0) | 0 (14/0) | 0 (14/0) | 0 (14/0) |
| 9 | status-bar-content + git-panel | 0 (20/0) | 0 (20/0) | 0 (20/0) | 0 (20/0) |
| 10 | status-bar-content + settings.constant | 0 (8/0) | 0 (8/0) | 0 (8/0) | 0 (8/0) |
| 11 | status-bar-content + settings.query | 1 (5/6) | 0 (11/0) | 0 (11/0) | 0 (11/0) |
| 12 | search-panel-container + use-explorer-auto-reveal | 0 (24/0) | 0 (24/0) | 0 (24/0) | 0 (24/0) |
| 13 | search-panel-container + git-panel | 0 (30/0) | 0 (30/0) | 0 (30/0) | 0 (30/0) |
| 14 | search-panel-container + settings.constant | 1 (13/5) | 0 (18/0) | 0 (18/0) | 0 (18/0) |
| 15 | search-panel-container + settings.query | 0 (21/0) | 0 (21/0) | 0 (21/0) | 0 (21/0) |
| 16 | use-explorer-auto-reveal + git-panel | 0 (30/0) | 0 (30/0) | 0 (30/0) | 0 (30/0) |
| 17 | use-explorer-auto-reveal + settings.constant | 1 (13/5) | 0 (18/0) | 0 (18/0) | 0 (18/0) |
| 18 | use-explorer-auto-reveal + settings.query | 0 (21/0) | 0 (21/0) | 0 (21/0) | 0 (21/0) |
| 19 | git-panel + settings.constant | 0 (24/0) | 0 (24/0) | 0 (24/0) | 0 (24/0) |
| 20 | git-panel + settings.query | 0 (27/0) | 0 (27/0) | 0 (27/0) | 0 (27/0) |
| 21 | settings.constant + settings.query | 0 (15/0) | 0 (15/0) | 0 (15/0) | 0 (15/0) |

수정 전에 실패한 조합은 6개입니다. 2, 6, 7, 11번은 앞 파일의 마지막 spy가 원인입니다. 14, 17번은 `settings.ipc`의 모듈 mock이 `emptySettingsPatch`를 빈 객체로 바꾼 채 남은 것이 원인입니다.

## 순서 의존

`--randomize`는 파일 순서와 파일 안 검사 순서를 함께 섞습니다. preload에 임시로 파일 전환을 기록해 확인했습니다. seed마다 295개 파일의 실행 순서가 달랐습니다. `./` 경로를 두 개 직접 준 실행에서는 seed 1과 2에서 파일 순서가 바뀌지 않았으므로, 파일 순서까지 섞으려면 전체 실행이 필요합니다.

| seed | 수정 전 통과/실패 | 수정 후 통과/실패 |
| --- | --- | --- |
| 1 | 2977/3 | 2980/0 |
| 2 | 2706/237(로드 실패 5건 포함) | 2980/0 |
| 3 | 2976/4 | 2980/0 |
| 4 | 2748/187(로드 실패 6건 포함) | 2980/0 |
| 5 | 2975/5 | 2980/0 |
| 섞지 않음 | 2980/0 | 2980/0 |

수정 전 seed 2와 4의 수는 순서 기록용 임시 줄을 preload에 넣은 실행에서 얻었습니다. 수정하지 않은 상태로도 두 seed 모두 종료 코드 1이었지만, 출력이 길어 도구가 끝부분을 잘라 합계를 읽지 못했습니다. seed 1, 3, 5의 합계는 두 실행에서 같았습니다. 중간 수정 상태에서 seed 6~15도 한 번씩 돌렸고 모두 2980/0이었습니다. 리뷰 반영으로 검사 파일을 더 고친 뒤에는 seed 1~5만 다시 돌렸습니다(아래 "리뷰 반영").

수정 전에 실패한 검사입니다.

- seed 1
    - lsp-session-registry.test.ts: acquireLspSession / releaseLspSession — dispose 유예 > 유예 기간 내 재획득하면 동일 record 를 반환하고 dispose 되지 않는다
    - lsp-session-registry.test.ts: createSession — sibling.ready 대기 타임아웃 (correctness minor) > sibling 의 initialize 가 응답 없이 멈춰 있어도, sibling 대기 타임아웃 이후에는 자신의 spawn 을 진행한다
    - lsp-session-registry.test.ts: handleLspSessionStatusChanged — 자동 재시작 재핸드셰이크 (R7#1) > 모든 재시도가 실패하면 lsp_confirm_reinitialize 를 호출하지 않고 isReinitializing 을 해제한다 (무한 재시도 아님)
- seed 3
    - lsp-session-registry.test.ts: acquireLspSession / releaseLspSession — dispose 유예 > 유예 기간 내 재획득하면 동일 record 를 반환하고 dispose 되지 않는다
    - lsp-session-registry.test.ts: createSession — workspace/applyEdit 세션 핸들러 등록 시점 (T0 계약 #6) > initialize 왕복이 끝나기 전에 도착한 workspace/applyEdit 요청도 이 세션의 root 스코프 핸들러가 처리한다
    - lsp-session-registry.test.ts: createSession — sibling.ready 대기 타임아웃 (correctness minor) > sibling 의 initialize 가 응답 없이 멈춰 있어도, sibling 대기 타임아웃 이후에는 자신의 spawn 을 진행한다
    - git-panel.test.tsx: GitPanel 접힘 상태 정본 > 토글 전이면 늦게 도착한 설정을 반영한다
- seed 5
    - git-panel.test.tsx: GitPanel 그래프 pane > 헤더를 클릭하면 접힌 섹션 목록을 설정에 저장한다
    - snippet-completion.test.ts: registerSnippetCompletionsForLanguages — 플러그인 언어 스니펫 provider (audit §4-B D6) > 설치 이후 등록된 플러그인 언어에도 provider 를 붙인다(재현: 플러그인 언어에는 스니펫 완성 전무)
    - lsp-session-registry.test.ts: acquireLspSession / releaseLspSession — dispose 유예 > 유예 기간 내 재획득하면 동일 record 를 반환하고 dispose 되지 않는다
    - lsp-session-registry.test.ts: createSession — sibling.ready 대기 타임아웃 (correctness minor) > sibling 의 initialize 가 응답 없이 멈춰 있어도, sibling 대기 타임아웃 이후에는 자신의 spawn 을 진행한다
    - status-bar-content.test.tsx: StatusBarContent 폰트 크기 > 폰트 크기 버튼은 그대로 동작한다 (공용 훅 재사용)
- seed 2(검사 이름이 232개여서 파일별 수로 적습니다): entities/lsp/lsp-session-registry 33, entities/layout/tab-path-change 26, entities/layout/use-open-file-tab 16, widgets/explorer/use-explorer-auto-reveal 12, widgets/search-panel/search-panel-container 12, widgets/editor-area/use-request-close-tab 12, widgets/editor-pane/use-editor-file-persistence 10, widgets/terminal-pane/terminal-session 9, features/editor/code-editor 9, entities/editor/model-registry 7, widgets/editor-pane/use-editor-lsp-integration 6, entities/file/file.query 6, widgets/auxiliary-window-shell/auxiliary-window-shell 5, entities/settings/settings.constant 5, widgets/editor-pane/use-lsp-session 5, widgets/editor-area/pane-node-view-welcome 5, entities/file/workspace-resource-operations 5, widgets/claude-diff-pane/claude-diff-pane 5, widgets/explorer/explorer-container 5, widgets/app-shell/app-shell 4, widgets/editor-area/pane-node-view-focus 4, entities/theme/theme.query 4, widgets/command-palette/command-palette 4, widgets/outline-panel/outline-panel-container 3, entities/tree/tree.query 3, shared/lib/snippet-completion 3, widgets/editor-pane/editor-pane-missing-source 3, app/providers/ide-sync-provider 3, entities/search/search.query 3, widgets/window-chrome/status-bar-content 2, entities/layout/use-open-terminal-tab 2, shared/lib/bridge/terminal-write-bridge 1
- seed 4(검사 이름이 181개여서 파일별 수로 적습니다): entities/lsp/lsp-session-registry 34, entities/layout/use-open-file-tab 16, widgets/search-panel/search-panel-container 12, widgets/editor-area/use-request-close-tab 12, widgets/explorer/use-explorer-auto-reveal 12, widgets/editor-pane/use-editor-file-persistence 10, widgets/terminal-pane/terminal-session 9, entities/file/file.query 6, widgets/editor-pane/use-editor-lsp-integration 6, widgets/auxiliary-window-shell/auxiliary-window-shell 5, widgets/claude-diff-pane/claude-diff-pane 5, widgets/explorer/explorer-container 5, widgets/editor-area/pane-node-view-welcome 5, widgets/editor-pane/use-lsp-session 5, entities/file/workspace-resource-operations 5, widgets/app-shell/app-shell 4, widgets/command-palette/command-palette 4, entities/theme/theme.query 4, widgets/editor-area/pane-node-view-focus 4, entities/search/search.query 3, app/providers/ide-sync-provider 3, widgets/outline-panel/outline-panel-container 3, widgets/editor-pane/editor-pane-missing-source 3, entities/layout/use-open-terminal-tab 2, widgets/window-chrome/status-bar-content 2, shared/lib/snippet-completion 1, shared/lib/bridge/terminal-write-bridge 1

### 원인과 결정적 재현

재현 명령의 앞 파일을 HEAD의 내용으로 잠시 되돌려 돌린 뒤 복원했습니다. 수정 후에는 모두 종료 코드 0입니다.

| 새는 파일 | 원인 | 재현(앞 → 뒤) | 수정 전 | 수정 |
| --- | --- | --- | --- | --- |
| `commit-detail-panel`, `use-editor-view-state`, `layout.query` | monaco 대체를 다른 파일에 기대어, 먼저 돌면 `css.worker.js?worker` 로드에 실패함. 실패한 모듈은 다시 로드되지 않아 뒤 파일도 실패함 | 각 파일 → `use-open-terminal-tab` | 0/3 | 파일 안에서 monaco를 대체하고 동적 import |
| `tab-path-change` | `layout.ipc`를 export 1개만 있는 가짜로 대체함(실제 20개) | → `use-open-terminal-tab` | 26/2, `Export named 'activateTab' not found` | 의존성을 주입받는 검사라 필요 없던 `layout.ipc`·`file.ipc` 대체를 제거 |
| `lsp.query` | `lsp.ipc` 가짜에 `reportLspReinitializeFailure`가 빠짐 | → `use-lsp-session` | 2/5 | 빠진 export 추가 |
| `create-tag-dialog-bridge` | 구독자가 없을 때 보관된 요청을 남겨, 처음 마운트된 GitPanel이 태그 대화상자를 엶 | → `git-panel` | 22/1 | 양쪽 파일에서 보관된 요청을 비움 |
| `lsp-session-registry`(파일 안) | 원격 재접속 검사가 먼저 돌면 이후 spawn이 복구 promise를 기다려 비동기가 됨. 정지 호출 수를 파일 전체로 셈 | `--randomize --seed=1`~`8`, 이 파일만 | 8번 모두 2~3건 실패 | 검사 본문의 반복문이 spawn이 기록될 때까지만 마이크로태스크를 한 번씩 양보하고(이미 기록됐으면 양보하지 않음), 정지 호출은 그 검사의 root로 셈 |
| `snippet-completion`(파일 안) | 요청한 플러그인 언어 id가 모듈에 계속 남음 | 전체 실행 seed 2, 4, 5 | 1~3건 실패 | 이 파일이 요청한 id를 기록해 기대값에 포함하고, 검사마다 다른 id 사용 |
| `terminal-write-bridge`(파일 안) | 두 검사가 `tab-1`의 대기열을 공유함 | 전체 실행 seed 2, 4 | 1건 실패 | 검사마다 다른 탭 id를 쓰고, 등록 해제 검사가 남긴 대기열을 다시 등록해 비움 |
| `status-bar-content`(파일 안) | 캐시를 채운 뒤 동적 import를 기다리는 사이 `gcTime: 0`인 시드가 회수됨 | 두 파일 조합의 seed 2, 전체 실행 seed 5 | 기대 21, 실제 14 | import를 먼저 하고 시드와 렌더를 이어서 함. 같은 모양인 검색 패널도 함께 수정 |

`theme.query`, `tree.query`, `search.query`는 seed 2와 4에서 `mock.module`로 건 가짜 대신 실제 IPC를 불러 실패했습니다. `search.query`는 "`commit-detail-panel`(HEAD) → `command-palette` → `search.query`"로 재현했습니다(3건 실패, 수정 후 12/0). 로드에 실패한 모듈 묶음에 들어 있던 ipc 모듈에는 `mock.module`이 듣지 않는 것으로 보입니다. `theme.query`와 `tree.query`는 오류 메시지가 같지만 따로 재현하지는 못했습니다. 로드 실패를 없앤 뒤 seed 1~15에서 다시 나타나지 않았습니다.

### 단언이 달라진 곳

- `lsp-session-registry`: `stopCalls` 전체가 0건이라는 단언을 "이 검사의 root로 온 정지 호출이 0건"으로 바꿨습니다. 파일 순서대로 돌 때는 첫 검사여서 두 단언이 같은 뜻입니다. 다른 검사의 정지 호출까지 세던 것이 순서 의존의 원인이었습니다.
- `lsp-session-registry`의 계약 #6 검사: `workspace/applyEdit`를 넣기 직전에 "이 검사가 연 spawn이 1건 기록됐다"는 단언을 추가했습니다. 넣는 시점은 두 순서 모두 "spawn이 기록된 뒤, `createSession`이 spawn 결과를 받아 이어가기 전"입니다. 첫 수정은 이 시점을 이어간 뒤로 늦춰 계약을 확인하지 못하게 만들었고, 리뷰 반영에서 바로잡았습니다.
- `terminal-write-bridge`: '등록 해제 후에는 … 다시 대기열에 쌓인다'에 다시 등록하면 `['echo hi\n']`을 받는다는 단언을 추가했습니다. 전에는 대기열에 쌓였는지를 확인하지 않았습니다.
- `snippet-completion`: 기대 목록이 `TAIDE_LANGUAGE_IDS`에서 "`TAIDE_LANGUAGE_IDS`와 이 파일이 요청한 플러그인 언어"로 바뀌었습니다. 제품의 계약과 같고, 목록 전체의 일치를 여전히 확인합니다.

## `--isolate` 측정

| 실행 | 결과 | 시간 |
| --- | --- | --- |
| 수정 전 기본 | 2980/0 | 25.7초 |
| 수정 전 `--isolate` | 2958/3(파일 3개 로드 실패), 종료 코드 1 | 40.9초 |
| 수정 후 기본(2회) | 2980/0 | 13.0초, 13.0초 |
| 수정 후 `--isolate`(2회) | 2980/0 | 25.7초, 25.0초 |

- 이 종류의 누수를 막습니다. 수정 전에도 검색 패널 검사는 `--isolate`에서 통과했고, 실패한 것은 다른 파일에 기대던 3개 파일뿐이었습니다.
- 시간은 약 2배(약 12초 증가)입니다. 수정 전 값은 다른 작업의 부하가 섞여 있어 같은 시점에 잰 수정 후 값끼리 비교했습니다.
- CI의 bun 1.3.14에도 이 선택지가 있습니다. `docs/bug/2026-09-29-ci-88-frontend-test-isolation.md`에 1.3.14로 시험해 34건이 실패한 기록이 있습니다. 이번 수정 뒤의 1.3.14 결과는 확인하지 못했습니다.
- 리뷰 반영 뒤에 다시 잰 값은 기본 13.0초, `--isolate` 27.3초이고 둘 다 2980/0입니다(각 1회).
- 실행 방식은 바꾸지 않았습니다. 채택 여부는 메인과 사용자가 정하도록 작업 보고의 needsUserDecision에 올립니다.

## 검증

아래 표는 첫 제출 때의 결과입니다. 리뷰를 반영한 뒤의 결과는 "리뷰 반영" 절에 있습니다.

| 명령(`bun --cwd=<worktree>` 뒤) | 종료 코드 | 결과 |
| --- | --- | --- |
| `test` | 0 | 2980 pass, 0 fail, 295개 파일 |
| `test --randomize --seed=1`~`5` | 0(5회 모두) | 2980 pass, 0 fail |
| `run typecheck` | 0 | 오류 없음 |
| `run lint` | 0 | 오류 0, 경고 11(모두 제품 파일의 기존 경고) |
| `run format:check` | 0 | 통과 |

임시 검사 파일은 만들지 않았습니다. 기존 파일에 넣었던 임시 기록은 되돌렸고, `git status`에 의도한 파일만 남은 것을 확인했습니다.

## 저장소 전체의 같은 모양

- 실제 ipc 모듈에 `spyOn`을 걸고 스스로 되돌리지 않는 파일은 수정 전 6개입니다: `keybindings-runtime-provider`, `status-bar-content`, `search-panel-container`, `use-project-drag`(project.ipc), `use-request-close-tab`(layout.ipc, file.ipc), `pane-node-view-focus`(layout.ipc). 수정 후에는 `settings.query`와 `use-explorer-auto-reveal`이 더해져 8개이고, 모두 preload가 검사마다 되돌립니다.
- 생성된 `commands`·`events`에 `spyOn`을 거는 파일은 10개입니다: `perf.ipc`, `agent.commands`, `use-project-drag`, `app-shell`, `project.query`, `ide-sync-provider`, `shell-slot-provider`, `ipc-settings-sync`, `terminal-session`, `sortable-project-group-header`. 이 spy들도 preload가 되돌립니다.
- 전역 값(`window`, `globalThis`, `navigator`, `HTMLElement.prototype`, URL)을 바꾸는 파일은 23개입니다. 그중 `__TAURI_INTERNALS__`나 브라우저 저장소를 원래 상태로 되돌리지 않던 파일은 상태바를 빼고 7개였고, 리뷰 반영에서 모두 고쳤습니다.

## 테스트 부채

실패를 만들지 않은 것은 고치지 않고 적어 둡니다.

| 항목 | 재현 조건과 남은 위험 | 처리가 필요해지는 시점 |
| --- | --- | --- |
| `mock.module` 76곳(검사 파일 48개)이 프로세스가 끝날 때까지 남음. 그중 35곳은 `@shared/lib/monaco/setup` | 뒤 파일이 같은 모듈의 실제 구현을 기대하면 실패함. 여러 파일이 대체하는 모듈은 layout.ipc 5, lsp.ipc 4, file.ipc 3, project.ipc 3, search.ipc 2, tree.ipc 2, git.ipc 2, ai.ipc 2, sonner 2, project-shell 2 | 대체된 모듈의 실제 구현을 쓰는 검사를 추가할 때, 또는 `--isolate`를 채택하지 않기로 할 때 |
| `git.query`의 `ai.ipc` 가짜는 export 7개 중 2개만 채움 | 지금은 이 파일이 `git.query`를 정적으로 import해 실제 모듈이 먼저 로드되므로 실패하지 않음 | 그 정적 import를 없앨 때 |
| CI와 로컬의 bun 버전이 다름(1.3.14, 1.4.5) | 파일 순서와 mock 동작의 차이를 로컬에서 볼 수 없음 | push 뒤 frontend job이 다시 실패할 때 |

## 리뷰 반영(2026-12-22)

### 차단 항목: 계약 #6 검사가 등록 시점을 확인하지 못함

리뷰가 맞습니다. 첫 수정은 `acquireLspSession` 뒤에 비동기 도우미 `flushUntilSpawned`를 기다렸습니다. 이 도우미는 spawn이 이미 기록된 경우에도 반환하면서 마이크로태스크를 한 번 양보합니다. 그 사이에 `createSession`이 먼저 이어져, 요청이 세션 id 할당과 `initialize` 전송 뒤에 들어갔습니다.

등록 위치를 옮긴 변이로 확인했습니다. 변이는 `lsp-session-registry.ts`의 `applyEditDisposable` 등록을 `record.group.pendingSessionId = sessionId` 바로 뒤로 옮긴 것입니다. 제품 파일에 잠시 적용했다가 되돌렸고, 되돌린 내용이 처음과 같은 것과 `git diff`가 비어 있는 것을 확인했습니다.

| 검사 | 제품 코드 | 기본 순서(재접속 전) | seed 3, 7(재접속 전) | seed 1, 2, 4, 5, 6, 8(재접속 뒤) |
| --- | --- | --- | --- | --- |
| 첫 수정 | 변이 | 34/0(놓침) | 34/0(놓침) | 34/0(놓침) |
| 리뷰 반영 | 변이 | 33/1 | 33/1 | 33/1 |
| 리뷰 반영 | 원래 코드 | 34/0 | 34/0 | 34/0 |

- 칸은 "통과/실패"이고, 명령은 `bun --cwd=<worktree> test ./src/entities/lsp/lsp-session-registry.test.ts`에 `--randomize --seed=<수>`를 붙인 것입니다.
- 실패한 검사는 9번 모두 계약 #6 검사 하나이고, 기본 순서에서 받은 값은 `{ code: -32601, message: "method not found: workspace/applyEdit" }`입니다.
- 재접속 전후는 `acquireLspSession`이 반환된 직후 spawn이 이미 기록됐는지를 임시로 출력해 구분했습니다. 이 출력은 지웠습니다.

수정은 도우미를 없애고 반복문을 검사 본문에 둔 것입니다. 이미 spawn이 기록됐으면 한 번도 양보하지 않습니다. 재접속 뒤에는 spawn이 보이는 첫 마이크로태스크에서 멈추므로, `createSession`이 이어가기 전에 요청을 넣습니다. 20회 안에 spawn이 없으면 앞 검사의 세션으로 헛통과하지 않도록 spawn 수를 단언합니다. 검사의 설명 주석도 이 동작에 맞췄습니다. 같은 도우미를 쓰던 sibling 대기 검사도 같은 반복문으로 바꿨습니다.

### 비차단 항목: 전역 값 되돌리기

preload에 임시 기록을 넣어 파일별로 끝난 뒤의 전역 값을 쟀습니다. 기록은 되돌렸습니다.

| 파일 | 고치기 전, 파일이 끝난 뒤 | 고친 뒤 |
| --- | --- | --- |
| `perf.ipc`, `ide-sync-provider`, `auxiliary-window-shell`, `terminal-session` | `__TAURI_INTERNALS__` 속성이 `undefined` 값으로 남음 | 속성 없음 |
| `terminal.ipc`, `ipc-settings-sync` | 원래 값(없음)을 다시 대입해 같은 상태로 남음. 리뷰와 첫 제출의 목록에 없던 파일 | 속성 없음 |
| `agent-wait-marker-registry` | `localStorage`와 `sessionStorage`가 없어짐 | 처음의 속성 정의로 돌아옴 |

- `agent-wait-marker-registry`의 "localStorage 없는 환경" 검사 4건은 기본 순서에서 happy-dom의 저장소가 있는 채로 돌았습니다. 이제 이 묶음의 `beforeEach`가 `localStorage`를 지웁니다. 검사 안에서 `typeof localStorage`가 `undefined`인 것을 임시 출력으로 확인했습니다.
- `notify`와 `status-bar-content`는 이미 속성을 지우고 있어 바꾸지 않았습니다.

### 리뷰 반영 뒤 검증

| 명령(`bun --cwd=<worktree>` 뒤) | 종료 코드 | 결과 |
| --- | --- | --- |
| `test` 뒤에 상태바, 검색 패널 파일(지시된 재현 명령) | 0 | 14 pass, 0 fail |
| `test` | 0 | 2980 pass, 0 fail, 295개 파일 |
| `test --randomize --seed=1`~`5` | 0(5회 모두) | 2980 pass, 0 fail |
| `test --isolate` | 0 | 2980 pass, 0 fail |
| `run typecheck` | 0 | 오류 없음 |
| `run lint` | 0 | 오류 0, 경고 11 |
| `run format:check` | 0 | 통과 |

조합 21개 표와 `./`로 순서를 고정한 실행은 다시 돌리지 않았습니다. 그 표에 나오는 검사 파일은 리뷰 반영에서 바꾸지 않았습니다.

## 원본 문서와의 차이

- 지시문은 앞 파일의 spy가 원인일 가능성과 import 묶음이 원인일 가능성을 함께 적었습니다. 확인 결과 앞의 것만 해당합니다.
- `src/widgets/editor-area/pane-node-view-focus.test.tsx`는 preload를 설명하는 주석 한 곳만 바꿨습니다.
- 영역 문서로 지정된 `04-rules-and-conventions.md`는 Rust 쪽 규칙이라 고칠 내용이 없습니다. 이번 규칙은 `docs/memory/test-conventions.md` 1절과 3절에 추가했습니다.
- 브라우저나 실제 앱에서 확인할 항목은 없습니다. 제품 동작을 바꾸지 않았습니다.
