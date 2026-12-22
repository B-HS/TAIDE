# 이전 테스트 규범: bun test DOM 하네스

> 옮긴 날짜: 2026-12-22. `docs/memory/test-conventions.md` 를 그대로 옮긴 기록입니다. 현행 검사 규칙은 `docs/handoff/native-completion/04-rules-and-conventions.md` 입니다.
> 이 문서가 가리키는 `src/`·`src-tauri/`·`e2e/`·`node_modules/` 경로와 `bun` 명령은 v0.3.0 까지의 Tauri + React 앱의 것이고, 원격 브랜치 `old-taide` 에 남아 있습니다.

---

# 테스트 규범 — DOM 하네스 사용법과 커버 범위 한계

> 사용성 배치 4 H.2-1 에서 DOM 렌더 하네스를 도입하며 신설(2026-09-04).
> 계약 `docs/acknowledge/2026-09-04-usability-batch4-contract.md` §H.2-1, 결정 정본
> `2026-09-04-usability-batch4-user-decisions.md` 2차 결정 5.
> **이 문서가 "bun test 로 무엇을 검증할 수 있고 무엇은 e2e 로만 잡히는가"의 정본이다.**

---

## 1. 하네스 구성

| 파일 | 역할 |
|------|------|
| `bunfig.toml` | `[test] preload = ["./src/shared/testing/dom-preload.ts"]` — `bun test` 에만 적용된다(스크립트 실행·빌드는 영향 없음) |
| `src/shared/testing/dom-preload.ts` | 테스트 프로세스당 1회: happy-dom 전역 등록 + `beforeEach(mock.restore)` + `afterEach(cleanup → mock.restore)` |
| `src/shared/testing/render.tsx` | `renderWithProviders` · `renderHookWithProviders` · `createTestQueryClient` + Testing Library 재수출 |
| `src/shared/testing/render.test.tsx` | 하네스 자체의 스모크(effect·이벤트·ref·provider) — 여기가 깨지면 컴포넌트/훅 테스트 전부를 믿을 수 없다 |

### 개발 의존성 4종 (전부 devDependency — 앱 번들 무영향)

| 패키지 | 버전 | 비고 |
|--------|------|------|
| `happy-dom` | 20.14.0 | DOM 구현체 |
| `@happy-dom/global-registrator` | 20.14.0 | **`GlobalRegistrator` 는 `happy-dom` 본체에 없다**(실물 확인: `happy-dom/lib` 에 미포함, 별도 패키지). 조사·계약이 "happy-dom 제공"으로 적은 부분의 정정 |
| `@testing-library/react` | 16.3.3 | `render`/`renderHook`/`fireEvent`/`cleanup` |
| `@testing-library/dom` | 10.4.1 | 위 패키지의 peerDependency — `screen`·역할/라벨 쿼리 |

버전은 캐럿 없이 고정한다(`docs/tech-stack.md` 서문 규칙).

---

## 2. 쓰는 법

- 테스트에서 Testing Library 를 **직접 import 하지 않는다.** 항상 `@shared/testing/render` 에서 가져온다
  (FSD barrel 금지 규칙과 무관 — 레이어 재수출이 아니라 하네스 파사드다).
- 컴포넌트 테스트 파일은 대상 옆에 `*.test.tsx` 로 둔다. `describe`/`test` 설명은 한국어.
- 쿼리는 **역할·라벨 우선**(`getByRole`·`getByLabelText`·`findByText`). `querySelector`·`data-testid` 는
  역할/라벨로 접근할 수 없을 때만.

```tsx
import { fireEvent, renderWithProviders, screen } from '@shared/testing/render'

const { queryClient } = renderWithProviders(<SomeWidget projectId={projectId} />)
fireEvent.click(screen.getByRole('button', { name: 'tab.close' }))
```

- `renderWithProviders` 가 감싸는 것은 **`QueryClientProvider` + `I18nextProvider` 둘뿐**이다.
  `AppProviders` 와 달리 토스터·툴팁 프로바이더는 없다 — 필요한 컴포넌트는 넘기는 `ui` 안에서 직접 감싼다.
- i18n 은 앱과 같은 `i18next` 싱글톤이며 **리소스 번들이 비어 있다.** `t('tab.close')` 는 키 문자열
  `'tab.close'` 를 그대로 렌더하므로, 단언은 번역문이 아니라 **키**로 쓴다.
- `queryClient` 를 함께 돌려주므로 캐시 시드(`setQueryData`)·검사(`getQueryState`)가 가능하다.
  기본값은 `retry: 0` · `gcTime: 0` · `staleTime: 0` · `networkMode: 'always'`(IPC 앱이므로 프로덕션과 동일).
- 훅 단독 테스트는 `renderHookWithProviders`, 상태 갱신은 `act(() => ...)` 로 감싼다.
- 비동기 해소는 `findBy*` / `waitFor` 를 쓴다(둘 다 내부에서 `act` 로 감싸진다).

---

## 3. 프로세스 전역 규약 (bun 특성)

- **bun 은 테스트 파일 간 모듈을 격리하지 않는다.** 한 프로세스에서 전 파일이 돌아간다.
- `mock.restore()` 가 preload 의 `afterEach` 와 `beforeEach` 에 등록돼 있다 — `spyOn` 으로 만든 스파이는
  그 테스트가 끝날 때 원본으로 되돌아간다. 2026-12-22 까지는 `beforeEach` 에만 있어서, 앞 파일의 마지막
  스파이가 뒤 파일의 `mock.module` 등록보다 늦게 되돌려지며 가짜 위에 실제 구현을 다시 썼다
  (`docs/bug/2026-12-22-frontend-test-cross-file-mock-leak.md`). **`mock.restore()` 는 `mock.module()` 을 되돌리지 않는다.** 모듈 목은 등록한
  파일 밖으로도 남고 마지막 등록이 이긴다. 그래서:
  - `mock.module` 팩토리는 그 모듈의 **export 전체**를 채운다(부분 목은 다른 파일에서
    "named export not found" 를 만든다 — `entities/file/file.query.test.ts` JSDoc 선례).
  - 목의 동작을 테스트마다 바꿔야 하면 팩토리 안에서 **가변 참조 1개를 읽게** 만든다
    (`entities/notification/notify.test.ts` 의 `sendNativeNotificationImpl.current` 패턴).
- `afterEach(cleanup)` 가 마운트된 트리를 전부 언마운트한다. RTL 의 자동 cleanup 은 `afterEach` 가
  러너 전역일 때만 스스로 붙는데 bun 에서는 훅이 `bun:test` import 라 붙지 않는다 — preload 가 대신 건다.
- 모듈 전역 상태(모듈 스코프 Map·플래그)를 쓰는 모듈은 테스트가 **스스로 리셋**해야 한다. 전역 훅은
  이를 대신해 주지 않는다.
- **목의 원본을 되돌릴 때 라이브 네임스페이스를 읽으면 무한 재귀가 된다.** `mock.module('x')` 을 건 뒤
  `afterEach` 에서 `ns.fn` 으로 원복하면 그 `ns.fn` 은 이미 목이라 가짜가 자기 자신을 부른다 — 스위트가
  실패하지 않고 **통째로 멈춘다**(2026-09-04 `shared/lib/window-appearance.test.ts` 에서 실제 발생).
  원본은 `mock.module` **등록 전에** 상수로 붙잡는다.
- 다른 테스트가 실제 렌더할 UI 컴포넌트 export를 `mock.module`로 프로세스 전체에서 대체하지 않는다. `app-shell.test.tsx`의 AppSidebar·StatusBarContent 목은 CI #88에서 사이드바 4건을 실패시켰다. 조립 테스트 안에서만 대체할 때는 실제 모듈을 import한 뒤 `spyOn(...).mockImplementation(...)`을 등록하고 preload의 `mock.restore()`로 그 테스트가 끝날 때 원복한다.
- UI에서 IPC를 호출하는지 확인할 때는 그 UI가 직접 사용하는 IPC export를 감시한다. CI #89의 상태바 테스트는 `settings.ipc.updateSettings`가 다른 테스트에서 목 처리된 상황에서 그 아래 `commands.settingsUpdate`를 감시해 버튼을 눌러도 호출을 보지 못했다.
- 다른 파일도 목 처리하는 IPC의 호출을 확인할 때는 특정 파일의 목 구현이 채우는 로컬 배열을 합격 근거로 쓰지 않는다. CI #90의 검색 패널 이력 테스트는 다른 설정 IPC 목이 호출되어도 감지할 수 있도록 실행 시점의 export에 `spyOn`을 등록한다.
- `settings.ipc`는 `mock.module`로 대체하지 않는다. 실제 모듈을 `import * as settingsIpc`로 가져와 `beforeEach`에서 `spyOn(settingsIpc, ...).mockImplementation(...)`을 건다. 이 방식은 앞 파일이 무엇을 남겼는지와 무관하게 성립하고, 뒤 파일에도 남지 않는다. 다른 ipc 모듈의 가짜를 새로 만들 때도 이 방식을 먼저 쓴다.
- 검사 파일은 혼자 돌려도 통과해야 한다. monaco에 닿는 모듈을 쓰면 그 파일이 직접 `@shared/lib/monaco/setup`을 대체하고 대상 모듈을 동적 `import()`로 가져온다. 앞 파일의 대체에 기대면 파일 순서가 바뀔 때 로드가 실패하고, 실패한 모듈은 프로세스가 끝날 때까지 다시 로드되지 않아 뒤 파일 수십 개가 함께 실패한다.
- 하네스에 없는 전역 값을 심었으면 `undefined`를 대입하지 말고 `Reflect.deleteProperty`로 속성을 지운다. 하네스에 있는 전역(`localStorage` 등)을 대체하거나 지웠으면 처음의 `Object.getOwnPropertyDescriptor`를 보관했다가 `afterEach`에서 되돌린다.
- 두 비동기 흐름 사이의 정해진 시점에 값을 넣는 검사는 기다림을 비동기 도우미로 빼지 않는다. 도우미는 반환하면서 마이크로태스크를 한 번 더 양보하므로 대상 코드가 먼저 이어진다. 반복문을 검사 본문에 두고, 대상 코드의 순서를 바꾼 변이에서 실패하는지 확인한다(`lsp-session-registry.test.ts`의 계약 #6 검사).
- 캐시를 채운 뒤 동적 `import()`를 기다리지 않는다. `createTestQueryClient`의 `gcTime`이 0이라 기다리는 사이에 시드가 사라진다. import를 먼저 하고 시드와 렌더를 이어서 한다.
- 모듈이 요청을 보관하면(`create-tag-dialog-bridge`의 `queue-latest`) 그 요청을 만든 검사 파일이 끝날 때 비운다.
- 파일 순서를 고정해 재현하려면 경로 앞에 `./`를 붙인다. `bun test src/a.test.ts src/b.test.ts`는 인자를 파일 이름 필터로 다루므로 인자 순서가 실행 순서가 되지 않는다. `--randomize --seed=<수>`는 전체 실행에서 파일 순서와 파일 안 검사 순서를 함께 섞는다(bun 1.4.5에서 확인).

### `createTestQueryClient` 의 `gcTime` 은 0 이다

`shared/testing/render.tsx` 의 테스트 클라이언트는 `retry: 0` · `staleTime: 0` · **`gcTime: 0`** 이라,
관찰자가 없는 쿼리는 즉시 회수된다. 캐시를 미리 채워 두고 `await` 를 끼는 테스트는 그 사이에 시드가
사라지므로 `fetchQuery({ ...options, gcTime: Infinity })` 로 심는다.

---

## 4. 하네스가 정의하는 런타임 환경 (계약)

| 전역 | 값 | 이유 |
|------|-----|------|
| `location` | `http://localhost/` (쿼리 없음) | `getWindowContext()` 가 **main 창**으로 해소된다. 보조창 분기는 두 가지로 본다 — 순수 함수라면 `readWindowContext(search)` 를 직접 부르고, **렌더가 필요하면**(d-66 의 보조 창 위젯 테스트 5종) `window.history.replaceState({}, '', '/?projectId=…&windowSlot=1')` 로 same-document 전환한 뒤 `afterEach` 에서 `/` 로 되돌린다. `location` 은 프로세스 전역이라(§3) 복원을 빠뜨리면 뒤에 도는 파일이 보조 창 컨텍스트로 돈다 |
| `navigator.userAgent` | macOS WKWebView UA 고정 | happy-dom 은 UA 괄호부에서 `navigator.platform` 을 만든다. `IS_MAC`(`shared/constants/platform.ts`)이 수식키 라벨과 macOS 전용 커맨드 카탈로그를 좌우하므로 **호스트 OS 에 따라 테스트 결과가 바뀌지 않도록** 고정했다(ubuntu CI 러너 대비) |
| `navigator.clipboard` | 존재함(`writeText`/`readText`) | 원격 미러(평문 HTTP)의 "클립보드 없음" 분기를 보려면 테스트에서 own property 로 가려야 한다 — `widgets/terminal-pane/terminal-clipboard-availability.test.ts` 의 `withoutClipboardApi` 참고 |
| `window.__TAURI_INTERNALS__` | **없음** | `invoke`·`listen` 은 여전히 거부(reject)된다. IPC 모듈은 `mock.module` 로 대체하는 기존 관례를 유지한다. `getCurrentWindow().label` 이 필요한 코드(예: `isRemoteMirrorRuntime`)만 그 파일에서 `{ metadata: { currentWindow: { label: 'main' } } }` 를 심고 `afterAll` 에서 지운다 |

---

## 5. 커버 범위 한계 — 하네스가 잡지 못하는 것

**"컴포넌트 테스트 그린"을 실기·e2e 통과와 동일시하지 않는다.**

- **WKWebView 고유 결함은 e2e 전용이다.** happy-dom 은 WebKit 이 아니다. 감사가 반복 확인한 결함
  클래스 — IME `keyCode` 229 전면 사망, 클립보드/`keyboard.type()` 콘텐츠 손상, WebKit #269922·#274700 —
  는 **어떤 DOM 하네스로도 재현되지 않는다.**
- **레이아웃·페인트가 없다.** 요소 크기는 전부 0, `getBoundingClientRect()` 는 0 을 돌려준다 — sticky·
  스크롤 위치·가상화의 실제 창 계산·chevron 회전 같은 시각 회귀는 검증되지 않는다.
- **monaco·xterm 은 하네스에서 띄우지 않는다.** monaco 는 `base/browser/window.js` 로 실 DOM 을 요구하고
  (`shared/lib/lsp/command-relay.ts` JSDoc), xterm 은 캔버스/WebGL 렌더러를 쓴다. 기존 관례대로
  `mock.module` 로 대체하고, 에디터·터미널의 실제 동작은 e2e 로 남긴다. (하네스에서의 렌더 가능 여부는
  **미검증** — 시도한다면 먼저 별도로 확인하고 결과를 이 문서에 적는다.)
- **네이티브 다이얼로그·OS 알림·창 관리**는 Rust 소유다. Rust 순수 함수(`decide_delivery` 등)와
  `cargo test` 가 정본이고, 하네스는 FE 쪽 게이트 함수까지만 본다.
- **DOM 변화를 기다리는 `waitFor` 는 쓰지 않고, 마이크로태스크 플러시로 대체한다.** happy-dom 은
  `MutationObserver` 레코드를 `queueMicrotask` 로 전달하므로 `await Promise.resolve()` 반복이면 충분하고
  더 결정적이다 — `shared/hooks/use-overlay-scrollbar.test.tsx` 선례. 기본 `timeout` 을 그대로 둔 채
  영영 오지 않을 DOM 조건을 기다리다 **런이 멈춘 것처럼 보이는**(출력 0, SIGTERM) 사례가 이 규약의
  출발점이다.
  - **절대 금지는 아니다(정정).** 현재 고정 버전 조합(bun 1.4.0 · happy-dom 20.14.0 ·
    `@testing-library/dom` 10.4.1)에서는 실패 조건도 지정한 `timeout` 에 정상적으로 에러로 끝난다
    (실측: `{ timeout: 1000 }` → 1005ms 만에 실패). 멈춤은 **DOM 변화를 기다리는 대기 + 긴 기본
    타임아웃** 조합에서 나타난 것이라, 그 형태를 피하는 것이 규약의 실체다.
  - **현재 예외 3파일** — `entities/settings/settings.query.test.ts` ·
    `entities/layout/use-open-file-tab.test.tsx` · `widgets/explorer/use-explorer-auto-reveal.test.tsx`
    (총 12곳). 전부 DOM 이 아니라 **TanStack Query 상태·목 호출 배열**이 채워지기를 기다리고, 세 파일을
    함께 돌려 894ms 에 전부 그린이다(실측). 새 대기를 추가할 때는 이 형태(비-DOM 조건)인지 먼저
    확인하고, DOM 조건이면 마이크로태스크 플러시를 쓴다.

---

## 6. 하네스 도입으로 낡아진 기록 (다음 테스트 배치에서 정정)

아래 JSDoc 은 "이 프로젝트에는 DOM 하네스가 없다"를 전제로 쓰였고, 이제 사실과 다르다. 해당 파일을
손대는 작업이 생길 때 함께 정정한다(이번 배치는 최소 변경 원칙으로 두 파일만 고쳤다).

- `src/shared/ui/error-boundary.test.tsx:5-41` — "This project has no DOM render harness" 선언과,
  그래서 포기했다고 적은 "크래시 → 폴백 → 재시도 클릭 → children 재마운트" 왕복. 이제 검증 가능하다.
- `src/shared/lib/lsp/document-symbol-session-waiters.ts:46` — "no DOM/testing-library environment
  configured for `bun:test`".
- `src/shared/lib/window-context.ts` · `src/shared/lib/remote/runtime-environment.ts` ·
  `src/shared/lib/error-log-forwarding.ts` · `src/widgets/terminal-pane/terminal-clipboard-availability.ts` —
  "`bun:test` 에는 `window`/`navigator` 가 없다"는 문장. 순수 함수를 분리한 **설계 자체는 여전히 유효**하고
  (전역에 의존하지 않는 편이 낫다) 문장만 낡았다.
- `src/features/tab/tab-bar-menu-items.ts:69` — "메뉴 컴포넌트는 이 저장소에서 단위 테스트가 불가
  (no testing-library)". `features/tab/tab-bar-context-menu.test.tsx` 가 이제 실제로 렌더한다. 순수
  빌더로 표시 규칙을 분리한 설계는 유지한다(빌더 테스트가 조합을, 컴포넌트 테스트가 렌더를 본다).

---

## 7. 관련 문서

- `docs/tech-stack.md` — 패키지·버전 정본
- `docs/quality-assurance/` — e2e 하네스 제약(스위트 후반 열화, `Option` 설정 원복 불가)
- 컨벤션 `frontend.md` §11 (Testing Library·역할/라벨 쿼리) · `backend.md` §13 (한국어 describe)
