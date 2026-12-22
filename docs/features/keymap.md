# 기능 — 키맵 엔진: chord · when (Wave H)

> **읽는 법(2026-12-22)**: 이 문서는 동작 명세이고 지금의 native 앱이 같은 동작을 재현합니다. 본문에 나오는 `.ts`·`.tsx`·`.css` 파일,
> `src-tauri`·`domain/` 경로, Monaco·xterm·React·IPC 커맨드·원격 dispatch 이야기는 v0.3.0 까지의 앱이 그 동작을 구현한 방법이며,
> 코드는 원격 브랜치 `old-taide` 에 있습니다(`git show origin/old-taide:<경로>`).
> 지금의 구현: `native/taide-native-ui/src/keymap.rs`, `native/taide-native-ui/src/keymap-defaults.json`, `native/taide-native-ui/src/editor-keymap-defaults.json`, `native/taide-native-ui/src/keybinding-editor.rs`, `native/taide-native-app/src/shell_keymap.rs`, `native/taide-native-app/src/keymap.rs`.
> 동작별 구현 상태와 원본과 다른 점은 `docs/quality-assurance/2026-10-09-native-function-matrix.md` 의 commands-ui 영역에 있습니다.

> Wave I(F2) 추가: `toggle-zen-mode`(⌘K Z)가 `open-keybindings-editor`(⌘K ⌘S)와 같은 1단(⌘K)을
> 공유하는 두 번째 실제 chord 엔트리로 들어오면서, §1·§2 가 서술하던 "pending 은 엔트리 하나만
> 기억한다" 전제가 깨졌다. `KeymapChordPendingState.entryId`(단수) → `entryIds`(복수,
> `KeymapActionId[]`)로 바뀌었고, `findMatchingChordPrefixEntry`(단수, 첫 후보만) 옆에
> `findMatchingChordPrefixEntries`(복수, 전체 후보)가 신설되어 `decideKeymapDispatch` 가 실제로
> 이걸 쓴다 — §8 이 진작부터 서술하던 "같은 1단을 여러 chord 가 공유할 수 있다"는 지금까지는
> 충돌*판정*에만 해당하고 실제 *디스패치*는 첫 엔트리만 영구 우선했던 결함이었다(2단 pending 이
> 하나의 `entryId` 만 기억). 아래 본문(Wave H 원문)은 이 변경 이전 기준으로 "엔트리 하나"를
> 전제로 서술되어 있으니, `entryId`를 읽는 곳은 전부 `entryIds`(배열)로 치환해서 읽는다 — 자세한
> 근거는 `keymap-chord-store.ts`/`keymap-dispatch.ts`의 최신 doc comment 참고.
>
> 계약: `docs/acknowledge/2026-08-16-wave-h-keymap-contract.md`.
> ContextKeyExpr 딥임포트 선례: `docs/acknowledge/2026-08-16-monaco-contextkeyexpr-deep-import.md`.
> 핵심 파일: `shared/lib/keymap/keymap.ts`(엔트리·매칭·직렬화) · `shared/lib/keymap/keymap-dispatch.ts`(순수
> 상태머신) · `shared/lib/keymap/keymap-chord-store.ts`(전역 chord/monaco유예 스토어) ·
> `shared/lib/keymap/keymap-context.ts` + `shared/lib/keymap/keymap-when.ts`(when 평가) ·
> `shared/hooks/use-global-keymap.ts`(소비처 훅, 부작용 지점).

## 1. 엔트리 모델

`APP_KEYMAP: KeymapEntry[]`(41건 — Wave H chord 표본 + Wave I `toggle-zen-mode` 2번째 chord + d-59
에디터 그룹/탭 단축키 18건 포함)의 각 엔트리:

```ts
type KeymapEntry = {
    id: KeymapActionId
    key: string
    mods: KeymapModifier[]
    chord?: { key: string; mods: KeymapModifier[] } // 2단(선택) — 있으면 key/mods 는 1단(프리픽스)
    when?: string // ContextKeyExpr 문자열(선택) — 없으면 항상 매칭(구조적 보장)
    descriptionKey: string
}
```

- `chord` 는 **선택 필드**다. 구버전 파서(`isKeymapOverrideEntry` 의 얕은 가드)는 이 필드를 몰라도
  조용히 통과한다 — 데이터 소실 없이 1단만 아는 것으로 해석된다(전방호환).
- `when` 이 있는 엔트리는 41건 중 **20건**이다. Wave H 당시에는
  `terminal-jump-to-previous/next-command` 2건(의미적 스코프)뿐이었고(마이그레이션 전략 1 — 보수),
  여기에 ⌘K chord 2건과 d-59 가 더한 에디터 그룹 단축키 16건(⌘K chord 7 + ⌘1~⌘9 9)의
  `!terminalFocus` 가 붙었다(§5). 나머지 21건은 `when` 이 없어 `findMatchingKeymapEntry` 가
  `isWhenSatisfied` 콜백을 **아예 호출하지 않는다**(구조적 보장, 조건문이 아니라 `entry.when ===
  undefined` 단락 평가) — 어떤 컨텍스트 게터를 넘겨도 이 21건의 행동은 절대 변하지 않는다.
- `KeymapOverrideEntry`(사용자 재바인딩 저장 포맷)도 동일한 선택 `chord?` 필드를 가진다.
  **재바인딩은 완전한 재선언**이다 — `applyKeymapOverrides` 가 오버라이드에 `chord` 가 없으면 base
  엔트리의 `chord` 를 무조건 제거한다("이전 chord 유지"가 아니라 "단일 키로 확정"으로 해석).
- **chord 엔트리의 `when` 은 1단 보호용이라 1단이 바뀌면 승계되지 않는다**(d-51 F4).
  `APP_KEYMAP` 의 chord 9건이 가진 `!terminalFocus` 는 오로지 1단이 ⌘K 이기 때문에 붙어 있다(§5) —
  ⌘K ⌘S 를 ⌘J 같은 다른 1단으로 재바인딩하면 그 근거가 사라지는데도 게이트만 남아 터미널 포커스
  중에는 새 바인딩이 조용히 죽어 있었다. `applyKeymapOverrides` 는 **base 엔트리에 `chord` 가 있고
  오버라이드의 1단(key+mods)이 base 와 다를 때만** `when` 을 떨어뜨린다. `chord` 가 없는 엔트리의
  `when`(터미널 jump 2건의 `terminalFocus` — 의미적 스코프)은 어떤 재바인딩에도 그대로 유지된다.

## 2. 디스패치 상태머신 (`decideKeymapDispatch`)

순수 함수(DOM·스토어 부작용 없음) — 매 `keydown` 마다 아래 순서로 판정한다.

1. **`monacoDeferral` 이 무장됨** → 이 keydown 은 monaco 것(수식어 단독 keydown 은 예외 —
   `ignore-modifier-only`, 그 외는 `defer-to-monaco`, 앱은 아무것도 하지 않고 이벤트를 그대로
   통과시킨다).
2. **chord `pending`** → 2단 판정. 일치하면 `resolve-chord-matched`, **불일치해도 무조건**
   `resolve-chord-no-match`(오입력 방지 — 수식어 단독 keydown 은 예외).
3. 앱이 소유한 chord 엔트리의 1단이 매칭 && `!editorTextFocus` → `enter-chord`(에디터 포커스 중엔
   앱 chord 진입 자체가 억제된다 — monaco 에 양보).
4. 에디터 포커스 && 이벤트가 monaco 전용 프리픽스(⌘K/Ctrl+K, `MONACO_CHORD_PREFIX_KEY`) →
   `observe-monaco-chord-prefix`(삼키지 않고 관찰만, monaco 유예 창 무장).
5. 그 외 — 기존과 동일한 단일 키 `when`-게이팅 매칭(`dispatch` 또는 `none`).

실제 `preventDefault`/`stopPropagation`/스토어 mutation/핸들러 호출은 전부
`use-global-keymap.ts::handleKeyDown` 이 수행한다 — `decideKeymapDispatch` 자체는 "무엇을 할지"만
answer 한다.

## 3. 멀티 리스너 팬아웃과 그 레이스 (중요 — Phase D 에서 발견·수정)

**앱에는 `useGlobalKeymap` 소비처가 동시에 여러 개(app-shell·editor-area·command-palette·
status-bar-content·터미널 패널마다 각 1개) 떠 있고, 각각 자신만의 `window` `keydown` capture
리스너를 등록한다.** 브라우저는 **같은 물리 keydown 이벤트를 이 모든 리스너에 순서대로** 전달한다
— `event.stopPropagation()` 은 다른 DOM 노드로의 전파만 막을 뿐, **같은 타겟(`window`)에 등록된
형제 리스너는 막지 못한다**(`stopImmediatePropagation()` 이어야 막힌다. 이 앱은 안 쓴다). 즉 chord
1단·monaco 프리픽스 관찰처럼 **부작용(스토어 mutation)을 일으키는 판정은 하나의 물리 keydown 마다
N 번(리스너 수만큼) 반복 실행된다.**

### 3.1 증상이었던 레이스

`armKeymapMonacoDeferral()`/`enterKeymapChordPending()` 은 스토어 상태를 **동기적으로 즉시**
바꾼다. 리스너 #1 이 이 함수를 호출하면, 같은 이벤트를 처리 중인 리스너 #2..N 이 `decideKeymapDispatch`
를 호출할 때는 **이미 바뀐(무장된) 상태**를 보게 된다 — 그 결과 리스너 #2..N 은 **지금 막 진입한
바로 그 keydown 을, "그다음" keydown(유예/대기를 해소하는 키)으로 오판**한다:

- monaco 유예: 리스너 #1 은 `observe-monaco-chord-prefix`(올바름), 리스너 #2..N 은 `defer-to-monaco`
  로 오판 → `consumeKeymapMonacoDeferral()` 이 마이크로태스크로 유예 해제를 **예약**한다. 이
  마이크로태스크는 현재 동기 디스패치가 끝나자마자(=사용자의 **진짜** 다음 물리 keydown 이 오기
  한참 전에) 플러시되어 `monacoDeferral` 을 도로 `false` 로 되돌린다. 그 결과 진짜 두 번째 keydown
  (예: ⌘B)이 도착했을 때는 이미 유예가 풀려 있어 `toggle-sidebar` 가 그대로 발동·`preventDefault`
  해버린다 — **이 wave 가 상환하려던 monaco chord 회귀 4건이 그대로 재현된다.**
- 앱 자체 chord 1단: 리스너 #1 은 `enter-chord`(올바름), 리스너 #2..N 은 방금 그 1단 keydown 을
  "2단"으로 오판해 `resolve-chord-no-match` 를 반환 → `notifyKeymapChordNoMatch()`(무매칭 인디케이터
  오발) + `resolveKeymapChordPending()` 이 pending 해제를 예약 → 마찬가지로 진짜 2단(⌘S)이 도착하기
  전에 `pending` 이 사라져 있어 **⌘K ⌘S 자체가 동작하지 않는다.**

두 시나리오 모두 `docs/acknowledge/2026-08-16-wave-h-keymap-contract.md` §5 완료조건이 요구하는
**"monaco chord 21건 실보존"** 을 직접 위반한다 — 재현은 `keymap-chord-store.ts`/`keymap-dispatch.ts`
를 그대로 호출하는 유닛 테스트로 결정적으로 재현했다(아래 3.3 의 테스트가 그 회귀 고정본).

### 3.2 수정 — 이벤트 참조 아이덴티티로 메모이즈

`getKeymapChordDispatchSnapshot(event)`(`keymap-chord-store.ts`) 를 신설했다. `use-global-keymap.ts`
는 더 이상 `getKeymapChordStoreSnapshot()`(항상-최신, UI 구독용 — `status-bar-content.tsx` 가 그대로
계속 쓴다)을 직접 부르지 않고, 이 함수에 **자신이 받은 `KeyboardEvent` 참조**를 넘긴다.

```ts
export const getKeymapChordDispatchSnapshot = (event: KeymapEvent): KeymapChordStoreState => {
    if (event !== lastDispatchEvent) {
        lastDispatchEvent = event
        lastDispatchSnapshot = state
    }
    return lastDispatchSnapshot
}
```

같은 물리 이벤트 객체로 다시 불리면(=형제 리스너가 같은 keydown 을 처리 중) **첫 호출 시점에
캐시해 둔 스냅샷을 그대로 반환**한다 — 그 사이 다른 리스너가 스토어를 mutate 했더라도 무시된다.
그 결과 N 개 리스너 전부가 **정확히 같은 판정**(`observe-monaco-chord-prefix` 전부, 또는
`enter-chord` 전부)에 도달하고, `armKeymapMonacoDeferral`/`enterKeymapChordPending` 을 N 번 불러도
멱등(타이머만 재시작, 부작용 무해)하다. **진짜 다음** keydown(별개의 `KeyboardEvent` 객체)이 오면
`event !== lastDispatchEvent` 가 되어 캐시가 새로고침되고, 그제서야 실제 최신 상태(무장/대기 중)가
보인다.

이 메모이즈는 **타이머가 아니라 이벤트 참조 동등성**에만 의존한다 — "리스너가 몇 개인지", "몇
번 불렸는지" 를 전혀 몰라도 되고, 마이크로태스크 타이밍 가정도 없다. `getKeymapChordStoreSnapshot()`
(UI 구독 경로)는 건드리지 않았다 — 상태바 chord 인디케이터가 이 메모이즈 때문에 stale 하게 보이는
일은 없다.

### 3.3 command-palette 의 두 번째 window 리스너도 이 팬아웃의 일부다

`command-palette.tsx` 는 `useGlobalKeymap`(APP_KEYMAP 디스패치) 과 **별개로** 자기만의 window
keydown capture 리스너를 하나 더 등록한다 — `runsViaCommand` 커맨드 행(`keymapId` 도 없고
`monaco.*` 도 아닌 `AppCommand`, 예: `window.reload`)은 대응하는 `APP_KEYMAP` 엔트리가 없어
`useGlobalKeymap` 이 아예 디스패치하지 못하기 때문이다. 이 리스너도 §3 이 말하는 "같은 물리
keydown 을 받는 형제 리스너" 하나이므로, chord `pending`/`monacoDeferral` 을 스스로 확인하지 않으면
2단 무조건 삼킴과 monaco 유예 창을 전부 우회해버린다 — 사용자가 `runsViaCommand` 행을 chord/유예
창과 충돌하는 키로 재바인딩하면 재현된다. `getKeymapChordDispatchSnapshot(event)` 로 같은 메모이즈
스냅샷을 읽어 `pending`/`monacoDeferral` 중 하나라도 참이면 즉시 return 한다.

**d-51 F4 — 같은 이유로 `APP_KEYMAP` 매칭 자체도 두 리스너가 공유한다.** 위 두 상태만 확인하는
것으로는 부족했다: `runsViaCommand` 행을 **이미 `APP_KEYMAP` 이 쓰는 키**(예: ⌘B)로 재바인딩하면
한 번의 키 입력에 `useGlobalKeymap` 의 `toggle-sidebar` 와 이 리스너의 커맨드가 **둘 다** 발동했다
(키바인딩 에디터는 저장 시 경고만 하고 막지는 않는다 — 경고가 재바인딩 자체를 금지해선 안 되므로
이 정책은 유지). 이제 `decideCommandBindingRun`(`shared/lib/keymap/command-binding-dispatch.ts`)이
같은 `decideKeymapDispatch` 를 한 번 더 돌려(순수 함수라 두 번 평가해도 부작용 0) `none` 이 아니면
커맨드 쪽이 물러난다 — 한 키의 승자는 항상 `APP_KEYMAP` 이다. `when` 이 불충족이라 `APP_KEYMAP` 이
그 keydown 을 놓치는 경우에는 커맨드가 그대로 가져간다. 또한
`findRunnableCommandBinding`(`keybinding-catalog.ts`)은 `row.chord` 가 있는 행을 매칭 대상에서
제외한다 — 이 경로는 2단 상태머신에 참여하지 않으므로, chord 로 재바인딩된 행이 1단 keydown 만으로
즉시 발동(표시는 두 단계인데 동작은 한 단계)하는 것을 막기 위해서다.

### 3.4 회귀 고정 테스트

`keymap-chord-store.test.ts` 의 `getKeymapChordDispatchSnapshot`·"멀티 리스너 팬아웃 통합" 두
`describe` 블록이 이 레이스를 결정적으로 재현·고정한다 — 4개의 가짜 리스너가 `APP_KEYMAP` +
`decideKeymapDispatch` + 실제 스토어로 같은 `KeyboardEvent` 객체를 순차 처리하는 시나리오다.

## 4. monaco chord 유예 창 (기존 회귀 4건 상환)

에디터 포커스 상태에서 ⌘K/Ctrl+K 를 누르면(§2 단계 4) 앱은 그 keydown 을 **삼키지 않고**
`armKeymapMonacoDeferral()` 만 호출한다 — monaco 자신의 domNode 리스너(window capture 보다 나중에
실행됨)가 정상적으로 이 keydown 을 받아 자기 chord 대기 상태로 들어간다. 다음 keydown(예: ⌘B) 은
§2 단계 1 에서 `defer-to-monaco` 로 판정되어 **앱은 이 keydown 에 대해 아무것도 하지 않는다**(단일
키 바인딩 포함, `toggle-sidebar`/`find`/`font-size-up`/`font-size-down` 전부 이 keydown 에 한해
비활성) — monaco 가 자신의 ⌘K ⌘B/⌘K ⌘F/⌘K ⌘=/⌘K ⌘- chord 를 그대로 처리한다.

- **타임아웃 5000ms**(`KEYMAP_CHORD_PENDING_TIMEOUT_MS`, monaco 자신의
  `abstractKeybindingService.js` chord 타임아웃과 동일 상수 — 미러링).
- **이탈**: window `blur`(OS 포커스 상실) 시 `clearKeymapChordState()` 로 pending·유예 둘 다 즉시
  해제(`use-keydown-capture.ts`). 유예만 별도로도 이탈한다 — `document` `focusin` 리스너가 유예가
  무장된 상태에서 포커스가 `editorTextFocus` 밖으로 나가면(같은 앱 안에서 에디터→사이드바/터미널
  등으로 클릭 이동, OS blur 없음) `consumeKeymapMonacoDeferral()` 을 호출한다 — 그러지 않으면 유예가
  더 이상 받을 수 없는 monaco 인스턴스를 향해 다음 keydown 1개를 계속 양보해 그 키가 조용히
  사라진다. `pending`(앱 자체 chord 대기)은 이 focusin 리스너로 건드리지 않는다 — 앱 chord 는 에디터
  포커스에 스코프되지 않으므로(예: ⌘K 대기 중 팔레트를 여는 것 자체가 포커스 이동이다) 취소하면 안
  된다.
- **수식어 단독·키 자동반복(`event.repeat`) keydown 은 유예·2단 소비에서 제외**된다
  (`isIgnorableKeydown`, `keymap-dispatch.ts`) — Cmd 키를 누르고 있는 것, ⌘K 를 길게 눌러 생기는
  반복 keydown 은 "다음 keydown" 으로 카운트되지 않는다.
- **IME 조합 중의 수식키 없는 keydown 은 `decideKeymapDispatch` 진입부에서 전부 차단**된다
  (`isImeCompositionKeydownWithoutCommandModifier` = `isImeCompositionKeydown`(
  `shared/lib/ime-composition.ts` — 판정은 `event.isComposing` 이 아니라 `keyCode === 229`) 이면서
  Cmd·Ctrl 이 눌리지 않은 경우). **Cmd/Ctrl 조합은 예외**다 — 입력기가 소비하지 않는 키이고, 조합 중에
  ⌘S 를 누른 사용자의 의도는 정확히 저장이다(예외가 없으면 229 를 수식 조합에도 싣는 환경에서 조합 중
  모든 앱 단축키가 무음으로 죽는다). Option/Alt 는 예외가 아니다 — macOS 는 Option 으로 dead key 를
  조합한다. 유예·2단 소비뿐 아니라 **단일 키 매칭·chord 1단 진입까지** 포함한다:
  `normalizeKeymapEventKey` 가 `event.key`(조합 중에는 `Process`)를 못 읽으면 `event.code` 로
  폴백하므로, 가드가 없으면 한글 한 글자를 칠 때마다 그 물리 키에 걸린 수식어 없는 바인딩이 발동한다.
  `event.isComposing` 이 아니라 `keyCode` 를 보는 이유는 이 앱의 WKWebView 가 조합 이벤트를 아예
  발생시키지 않아 `isComposing` 이 영구히 `false` 이기 때문이다
  (`docs/bug/2026-08-06-wkwebview-ime-composition.md` 실측). 같은 판정을 `decideCommandBindingRun`
  이 재사용하므로 커맨드 바인딩 리스너도 함께 물러난다.
- `MONACO_CHORD_PREFIX_KEY`(⌘K/Ctrl+K)는 앱이 정의한 chord 유무와 **독립적으로** 항상 추적한다 —
  앱이 자기 chord 를 하나도 안 가지고 있어도 monaco 의 21개 기본 chord 를 보호해야 하기 때문이다.
  사용자가 `monaco.*` 행을 **다른** 프리픽스의 chord 로 재바인딩하면(예: ⌘J ⌘S) 그 1단도
  `deriveMonacoChordPrefixes`(`monaco-keybinding.ts`)로 동적으로 뽑혀 `decideKeymapDispatch` 의
  `monacoChordPrefixes` 인자에 합류한다 — 그러지 않으면 그 프리픽스는 유예 대상이 아니어서, 2단이
  앱의 다른 단일 키 바인딩에 먼저 잡아먹혀 버린다.
- 상태바 chord 인디케이터는 `pending` 뿐 아니라 `monacoDeferral` 도 표시한다
  (`status-bar-content.tsx`) — monaco standalone 자신의 chord 상태 표시가 no-op 스텁이라(§ "확정
  사실" 4), 유예 창이 무장된 동안 사용자가 받는 유일한 피드백이기 때문이다.

## 5. 앱 자체 chord — ⌘K 프리픽스

에디터 포커스가 **아닌** 상태에서만 앱은 자기 chord 를 소유할 수 있다(§2 단계 3). 1단이 매칭되면
`enter-chord` → 상태바에 대기 인디케이터(`keymap.chordPending`, "( {{shortcut}} ) 다음 키 대기")가
뜬다. 2단은 **무조건 삼킨다** — 일치하면 핸들러 실행, 불일치해도(오타 등) 그냥 흡수하고
`keymap.chordNoMatch`("일치하는 단축키가 없습니다") 를 1.5초 플래시로 보여준다(오입력이 엉뚱한
단일 키 바인딩으로 새는 것을 막기 위한 설계 — 계약 §3.1).

**표본 엔트리**: `open-keybindings-editor` = `⌘K` → `⌘K ⌘S`(2단도 `mod` 필요 — 계약 §3.1 문언
"VS Code 관성" 그대로. 표시는 `formatKeymapShortcut` 이 "⌘K ⌘S" 로 렌더링한다, monaco
`defaultBindingLabel` 관례와 동일한 공백 join). 핸들러는 **`KeybindingsRuntimeProvider`(app 레이어)가
직접 등록**해 자기 창의 다이얼로그를 연다 — d-51 F4 이전에는 `AppShell` 이 등록했는데, 보조 창은
`AppShell` 을 마운트하지 않으므로 거기서는 chord 가 해소되고 `preventDefault` 까지 된 뒤 **핸들러가
없어 아무 일도 일어나지 않았다**(키만 삼켜짐). 프로바이더는 두 창 모두에 마운트되므로 창마다 정확히
하나의 소유자가 생긴다. 키 입력 없이 이 다이얼로그에 닿는 나머지 두 경로(팔레트 커맨드·설정 화면
버튼)는 여전히 `requestOpenKeybindingsEditor()`(`keybindings-bridge.ts`)로 같은 프로바이더에 도달한다. `command-catalog.ts`(d-30 분할 이전 command-registry.ts) 의 `keybindings.open`
커맨드에도 `keymapId: 'open-keybindings-editor'` 가 붙어 있어(Phase D 접합) 팔레트·카탈로그에
**행이 하나로 통일**된다(붙지 않았다면 "바인딩 있는 keymap 전용 행"과 "바인딩 없는 커맨드 행"
2개로 쪼개져 보였을 것). 이 리네임으로 예전 `keybindings.open` actionId 로 저장된 오버라이드가
고아가 되는 것을 막기 위해 `parseKeymapOverrides` 가 `keybindings.open → open-keybindings-editor`
1회성 별칭 마이그레이션을 수행한다(`keymap.ts::LEGACY_KEYMAP_OVERRIDE_ACTION_ID_ALIASES`).

**같은 이유로 `font-size-up`/`font-size-down`(⌘= / ⌘−)의 등록처도 `KeybindingsRuntimeProvider` 다**(d-66).
d-66 이전의 유일한 등록처는 메인 창 전용 상태바(`widgets/window-chrome/status-bar-content.tsx`)여서 보조 창에서는
두 키가 아무 동작도 하지 않았다. 증감·리셋 로직은 `entities/settings/use-editor-font-size.ts` 훅 하나로 모았고
(clamp·step 소유), 상태바 버튼은 같은 훅을 재사용하되 **자기 `useGlobalKeymap` 두 엔트리를 제거**했다 — 남겨 두면
메인 창에서 §3 팬아웃으로 한 번의 키 입력이 두 번 반영된다. 위 `open-keybindings-editor` 와 함께 "창마다 정확히 하나의
소유자" 규칙의 두 번째 사례다. → `docs/bug/2026-09-17-editing-surface-audit-fixes.md` §2

이 엔트리는 `when: '!terminalFocus'` 도 함께 가진다 — 그러지 않으면 터미널에 포커스가 있을 때 ⌘K
를 누르는 것만으로(macOS 터미널 관용구 "화면 지우기") chord 대기에 들어가 다음 keydown 1개를 xterm
에 전혀 전달하지 않고 삼켜버린다. `terminalFocus` 는 §6 화이트리스트 게터이므로 `findMatchingChordPrefixEntry`
가 소비하는 `isWhenSatisfied` 콜백을 그대로 통과한다.

### 5.1 ⌘K 네임스페이스 현황 (d-59)

d-59 가 에디터 그룹 단축키를 들이면서 ⌘K 아래 형제 chord 는 **9건**이 됐다. 전부
`when: '!terminalFocus'`(위와 같은 근거, `keymap.ts::GROUP_SHORTCUT_TERMINAL_GUARD_WHEN`)이고,
2단이 서로 달라 §8 충돌 판정에 걸리지 않는다.

| 2단 | 액션 | 처리 |
|-----|------|------|
| `⌘S` | `open-keybindings-editor` | `KeybindingsRuntimeProvider` |
| `Z` | `toggle-zen-mode` | `zen-mode-bridge` |
| `⌘←` / `⌘→` / `⌘↑` / `⌘↓` | `focus-group-left/right/up/down` | `editor-area.tsx` → `useFocusPane` |
| `⌘⇧←` / `⌘⇧→` | `move-tab-to-group-left/right` | `editor-area.tsx` → `useMoveTab` |
| `⌘W` | `close-all-tabs` | `editor-area.tsx` → `useCloseTab`(pinned 제외, 직렬) |

chord 가 아닌 나머지 d-59 엔트리는 `⌥⌘←/→`(`editor-previous`/`editor-next`, `when` 없음 — monaco
카탈로그에 그 조합이 없다. `⌥⌘↑/↓` 는 monaco `insertCursorAbove/Below` 라 의도적으로 미배정)와
`⌘1`~`⌘9`(`focus-group-1`~`-9`, 단일 단계 + `!terminalFocus`)다. 그룹 순서는
`pane-tree.ts::collectPaneLeaves` 의 DFS(좌→우·상→하) 이고, 방향 이웃은 `findAdjacentPaneLeaf` 가
**같은 축의 가장 가까운 형제 서브트리**에서 맞닿은 끝 leaf 를 고른다(기하 계산 없음 — `sizes` 는
픽셀이 아니라 비율이라 트리 중첩만이 렌더와 합의된 순서다). 가장자리에서는 순환하지 않고 무동작.

### 5.2 에디터 텍스트 포커스 중의 그룹 chord — monaco 액션 미러 (d-59 검토 G-1)

§2 단계 3 의 규칙("chord 1단은 에디터 텍스트 포커스 중 진입하지 않는다")은 위 표의 신규 7건에도
그대로 적용된다. 즉 **편집 중에는 앱 디스패치가 ⌘K 를 monaco 에 양보**하고
(`observe-monaco-chord-prefix` → 다음 keydown `defer-to-monaco`), 그룹 이동/탭 이동/전체 닫기는
앱 경로로는 발동하지 않는다. 그런데 이 7건의 주 사용 시나리오가 바로 편집 중이므로, 양보받은
monaco 쪽에 **같은 chord 를 monaco 액션으로 미러 등록**해 그 상태를 되살린다.

- 등록: `CodeEditor` 가 마운트 시 `attachEditorGroupShortcutActions`(`features/editor/`)를 호출해
  `editor.addAction({ id: 'taide.<키맵 id>', keybindingContext: 'editorTextFocus', keybindings: [2단 chord 인코딩] })`
  7건을 건다. `run()` 은 `requestEditorPaneCommand(...)` 로 **앱 핸들러와 같은 브리지 커맨드**를
  발행하므로 실행부(`editor-area.tsx`)는 하나다.
- 키 변환: 등록 키는 `APP_KEYMAP` 기본값이 아니라 **유효 키맵**(`applyKeymapOverrides`)에서 나온다.
  인코딩은 기존 `monaco-keybinding.ts::buildMonacoChordKeybinding`(1단 저 16비트 · 2단 고 16비트)
  재사용. 오버라이드가 바뀌면 `settings.keymapOverrides` 문자열이 바뀌고 등록 effect 가 다시 돌아
  **재등록**된다(`useKeymapOverridesJson`).
- 오버라이드가 chord 를 **없애면**(단일 키로 재바인딩) 키 없이 액션만 등록한다 — 단일 단계 엔트리는
  애초에 에디터 포커스 게이트를 받지 않아 앱 디스패치가 그 키의 단독 주인이고, monaco 에도 키를
  걸면 한 키에 주인이 둘이 된다.
- 이 7개 액션은 `MONACO_ACTIONS`/`TAIDE_CUSTOM_ACTIONS`(§10)에 **넣지 않는다.** 넣으면 키바인딩
  에디터에 미러가 원본과 별개 행으로 한 벌 더 생겨 같은 키를 두 행이 주장한다. 대신 monaco 자체
  명령 팔레트(F1)에는 노출된다(액션 id 를 camelCase 가 아니라 키맵 id 그대로 둔 이유 — 어느
  엔트리의 미러인지 그 자리에서 보인다).
- ⌘1~⌘9 는 미러 대상이 아니다: chord 가 아니라 단일 단계라 에디터 포커스 중에도 원래대로 앱
  디스패치가 처리한다.
- 2단 무충돌은 정적으로 고정돼 있다 — `monaco-group-shortcut-actions.test.ts` 가 `MONACO_ACTIONS`
  의 `defaultBindingLabel` 중 `⌘K ` 로 시작하는 21건을 뽑아 우리 7건의 2단 라벨과 교집합이 0 임을
  검사한다.

## 6. when 컨텍스트

- **평가기 = monaco `ContextKeyExpr` 딥임포트**(`shared/lib/keymap/keymap-when.ts`,
  `monaco-editor/platform/contextkey/common/contextkey`). bun:test(DOM 없음) 환경에서도 top-level
  정적 import 로 정상 로드됨을 실측 확인(`keymap-when.test.ts`) — 동적 import 대신 정적 import 를
  택한 이유는 `docs/acknowledge/2026-08-16-monaco-contextkeyexpr-deep-import.md` 참조(when 평가가
  keydown 핸들러 안에서 **동기적으로** 끝나야 `preventDefault` 판단이 가능하기 때문).
- **소스 = pull 게터 맵**(`keymap-context.ts`, 1차 화이트리스트 2종):
  - `editorTextFocus`: `document.activeElement?.closest('.monaco-editor')`
  - `terminalFocus`: `document.activeElement?.closest('.xterm')`
  - 둘 다 **전역** 판정이다 — "어떤 monaco 인스턴스가 포커스됐는가" 가 아니라 "포커스된 요소가
    monaco/xterm 컨테이너 *안*에 있는가"만 본다. 인스턴스별 구분은 없다(§7 에서 이게 왜 중요한지
    설명).
- `when === undefined` → 항상 매칭(구조 보장). deserialize 실패(빈 문자열·문법 오류) →
  **`false`**(엔트리 비활성 — "항상 매칭"으로 폴백하지 않는다, 안전한 실패).
- **마이그레이션은 보수(전략 1)**: 기존 21건 중 `terminal-jump-to-previous/next-command` 2건만
  `when: 'terminalFocus'` 로 데이터화했다. 나머지 19건은 `when` 이 없다 — §1 의 구조적 보장 덕에
  이 19건의 매칭 로직 자체가 when 도입 전과 **바이트 단위로 동일**하다.

## 7. terminal-pane 의 `isFocused` 게이팅 — 계약 문구와 다른, 검증된 유지 결정

계약 §3.2 는 "터미널jump 2건... 핸들러 undefined 게이팅 제거" 라고 명시했지만, **Phase D 에서
코드 추적으로 재검증한 결과 이 게이팅은 제거하지 않고 유지했다.** 이유:

- `useGlobalKeymap` 은 §3 의 팬아웃 구조 그대로 **탭된 터미널 패널마다 독립적으로** 등록된다
  (`pane-node-view.tsx` 가 스플릿 리프마다 `TerminalSession`/`TerminalPane` 을 각각 마운트).
- `when: 'terminalFocus'` 게터는 §6 처럼 **전역** 판정이다 — "지금 어느 xterm 이든 포커스됐는가"
  만 알지 "이 특정 `TerminalPane` 인스턴스가 포커스됐는가" 는 구분하지 못한다.
- 만약 `isFocused ? handler : undefined` 삼항을 제거하고 모든 인스턴스가 핸들러를 무조건 등록하면
  — 터미널 패널을 스플릿으로 2개 이상 열어 둔 상태에서 `mod+ArrowUp` 을 누르면, **포커스되지 않은
  패널까지** `jumpToPreviousCommand()` 를 실행해버린다(전역 `terminalFocus` 는 참이지만, dispatch
  는 이벤트당 N 개 리스너 전부에서 독립적으로 일어나므로 각자의 `attachRef` 를 건드린다).
- 이는 계약 §5 완료조건의 **"기존 21 엔트리 행동 변화 0"** 을 직접 위반하는 회귀다(스플릿 터미널
  시나리오는 기존에 정상 동작하던 경우다) — 계약의 "게이팅 제거" 문구를 문자 그대로 따르는 것보다
  이 완료조건을 우선했다.

`when: 'terminalFocus'` 데이터 자체는 유지한다(인스펙터 표시·충돌 판정·문서 일관성 목적) — **두
게이트가 함께 있어도 기존 동작과 동일하다**(둘 다 참이어야 발동 = 로컬 `isFocused` 하나만으로
게이팅하던 기존과 관측 가능한 차이가 없다). 인스턴스 스코프의 when 컨텍스트(예: pane id 별 포커스
게터)는 이번 범위 밖으로 남겨 둔다 — 필요해지면 §6 의 게터 맵을 pane 단위로 확장해야 한다.

## 8. 충돌 판정 — when-aware + chord-aware

`findKeymapConflict`(`keymap.ts`) 는 아래 둘 다에 해당하지 **않아야** 같은 key+mods 를 충돌로
본다.

- **when 이산**: 양쪽 모두 `when` 이 있고 서로 다르면 비충돌(한쪽만 있거나 둘 다 없거나 같으면
  여전히 충돌 — "한쪽만 스코프됨"은 안전하게 충돌로 간주).
- **chord 2단 이산**: 양쪽 모두 `chord` 가 있고 2단(key+mods)이 서로 다르면 비충돌 — VS Code 의
  ⌘K 네임스페이스처럼 같은 1단 프리픽스를 여러 chord 가 공유할 수 있다. **한쪽만 chord 거나 둘 다
  chord 가 없으면 여전히 충돌**로 본다 — chord 엔트리는 `decideKeymapDispatch` §2 단계 3 에서
  **항상 먼저** 매칭되므로(단계 5 보다 우선), 같은 1단을 쓰는 비-chord 단일 키 엔트리는 영구히
  가려진다(진짜 충돌).

**d-51 F4 — monaco 기본 바인딩도 판정에 들어온다.** `monaco.*` 행은 사용자가 재바인딩하기 전까지
`key: ''` 라, 카탈로그의 ~200개 monaco 행 전부가 "미할당" 으로 취급돼 ⌘D·⌘/·F12 같은 monaco 기본
키 위로 앱 액션을 재바인딩해도 아무 경고가 없었다. `parseMonacoDefaultBindingLabel`
(`shared/lib/monaco/monaco-binding-label.ts`)이 표시용 라벨(`'⌘K ⌘C'`·`'⇧F10'`·`'⌘⌫'`)을
`{ key, mods, chord }` 로 되읽고, `keybinding-catalog.ts::resolveKeybindingRowBinding` 이 그것을
"그 행이 실제로 응답하는 바인딩" 으로 돌려준다(`findKeymapConflict` 의 새 `resolveBinding` 인자로
주입). 사용자 오버라이드가 있으면 그쪽이 이기고, 해제(unbind)된 행은 라벨을 보지 않는다. 라벨은
mac 표기지만 `⌘` → `mod` 매핑이 monaco 자신의 `KeyMod.CtrlCmd` 와 같아 비-mac 에서도 성립한다.
파싱은 라벨 단위로 캐시돼 카탈로그 전체 대조가 추가 할당 없이 돈다.

**d-59 §1.C — 카탈로그 행이 `when` 을 나르지 않던 갭.** 위 "when 이산" 규칙은 `APP_KEYMAP` 을 직접
비교할 때만 성립했다. 키바인딩 에디터가 쓰는 `KeybindingRow` 에는 `when` 필드 자체가 없어
`buildKeybindingRows` 가 채우지 못했고, 그래서 카탈로그 경로의 모든 비교가 "양쪽 무스코프"로
내려가 터미널 전용 ⌘↑/⌘↓ 가 다른 스코프의 같은 키와 충돌로 오탐됐다(사용자가 해소할 방법이 없는
경고). 이제 `KeybindingRow.when` 이 base 엔트리의 `when` 을 그대로 받고,
`findConflictingRowInIndex` 가 후보에 `when: row.when` 을 실어 보낸다 — `resolveKeybindingRowBinding`
이 돌려주는 monaco 기본 바인딩에는 `when` 이 없으므로(스코프는 액션의 것이지 대역 바인딩의 것이
아니다) 반드시 행에서 읽는다. 재바인딩된 행의 `when` 도 디스패치와 같은 규칙
(`resolveOverriddenKeymapWhen`, §1)을 통과시켜, 1단을 옮긴 chord 는 카탈로그에서도 게이트를 잃는다.

이 chord-aware 판정은 Phase D 에서 추가했다 — 원래 `findKeymapConflict` 는 chord 를 전혀 몰라서,
같은 프리픽스를 쓰는 두 chord(예: 미래에 ⌘K ⌘X 를 새로 추가)를 항상 오탐 충돌로 잘못 표시했다.
`keybinding-catalog.ts::findConflictingRow` 는 `KeybindingRow` 가 이미 `chord` 필드를 나르고 있어
카탈로그 쪽 변경 없이 이 수정의 혜택을 그대로 받는다.

키바인딩 에디터의 `handleChangeBinding` 도 Phase D 에서 접합했다 — 저장 전 미리보기 충돌 검사
(`findConflictingRow(rows, { ...currentRow, key, mods })`) 가 **새로 캡처한 `chord` 를 후보에
포함하지 않던** 미배선 갭을 고쳐 `{ ...currentRow, key, mods, chord }` 로 전달한다(그렇지 않으면
2단까지 입력했는데도 낡은 1단짜리 후보로 충돌을 검사해 경고 토스트가 부정확했다).

## 9. 캡처 UI · 컨텍스트 인스펙터 (`widgets/keybindings-editor`)

- 행을 클릭하면 1단 캡처 → "대기" 배지(`settings.keymapChordWaitingBadge`) + 프롬프트
  (`settings.keymapChordCapturePrompt`, `{{shortcut}}` 보간) + 즉시 확정 버튼
  (`settings.keymapChordConfirmSingle`, Enter 로도 확정) 노출. 2타째로 chord 확정, Escape 로 취소,
  블러 시 정리.
- **수식어 요구는 1단에만 적용된다**(d-51 F4). 2단은 프리픽스로 이미 스코프되므로 무수식 키도
  유효하다 — `APP_KEYMAP` 자신이 그런 chord 를 하나 갖고 있는데(⌘K Z, `toggle-zen-mode`) 캡처 UI 는
  그것을 재현할 수 없었다(행 쪽 `settings.keymapModifierRequired` 경고 + 에디터 쪽 저장 거부로
  이중 차단). 무수식 Enter 는 여전히 "단일 키로 확정" 이므로 2단이 될 수 없다(수식어를 얹은 Enter 는
  가능).
- **키로 검색 모드에 들어가면 텍스트 필터를 비운다**(d-51 F4) — 그 모드에서는 텍스트 입력 칸이
  캡처 버튼으로 교체돼, 남아 있는 필터가 보이지도 지워지지도 않는 채로 목록을 계속 좁혔다.
- monaco 재바인딩 불가 키 가드(`isKeyBindable`)는 1단·2단 **양쪽 모두**에 동일하게 적용한다.
- **화살표 키 라벨은 글리프다**(d-59 검토 B-1): `formatKeymapShortcut` 은 `ArrowLeft`/`Right`/`Up`/
  `Down` 을 `←`/`→`/`↑`/`↓` 로 바꾼 뒤 나머지 키만 대문자화한다. 그 전에는 d-59 가 들인 화살표
  바인딩 10건이 "⌥⌘ARROWLEFT" 로 렌더됐다. 플랫폼 분기는 없다 — `MONACO_ACTIONS` 의
  `defaultBindingLabel` 도 같은 글리프를 쓰므로(`⌥⌘↑`), 앱 행과 monaco 내장 행이 한 표에서 같은
  표기로 읽힌다. 화살표가 아닌 다중 문자 키(`Backspace`·`F12`)는 종전대로 대문자 raw key 다.
- **행의 `when` 표기**(d-59 §1.C): 스코프가 있는 행은 커맨드 라벨 아래에 `when` 식을 **원문 그대로**
  작은 모노 글씨로 보여준다(`!terminalFocus`·`terminalFocus`). 바로 위 컨텍스트 인스펙터가 쓰는
  어휘와 같아서 번역하지 않는다 — 번역하면 두 패널이 서로 다른 이름으로 같은 것을 가리키게 된다.
  스코프 없는 행(21건)에는 아무것도 붙지 않는다.
- 저장 전 미리보기 충돌 검사도 **저장 후 실제로 적용될 스코프**로 판정한다 — chord 를 다른 1단으로
  옮기는 캡처면 `resolveOverriddenKeymapWhen` 이 게이트를 떨어뜨린 뒤 비교한다(§8 d-59 문단).
- **컨텍스트 인스펙터**: `settings.keymapInspectorTitle` 아래 현재 활성 컨텍스트 키 배지
  (`settings.keymapInspectorEmpty` — 없을 때) — `DEFAULT_KEYMAP_CONTEXT_GETTERS` 를 500ms
  (`KEYMAP_CONTEXT_INSPECTOR_POLL_MS`) 폴링해 표시한다. **다이얼로그가 닫혀 있을 때만 폴링한다**
  (열려 있는 동안은 멈춘다) — Radix `Dialog` 는 기본 `modal=true` 로 포커스를 다이얼로그 안에
  가둬서, 열려 있는 동안 `document.activeElement` 가 `.monaco-editor`/`.xterm` 안에 있을 수 없다
  (포인터 이벤트도 뒤쪽 배경으로 전달되지 않는다). 그 상태에서 계속 폴링하면 인스펙터는 항상
  "활성 컨텍스트 키가 없습니다"만 보여주는 죽은 UI가 된다. 대신 닫혀 있는 동안 배경에서 계속
  추적하다가 `open` 이 `true` 로 바뀌는 순간 이펙트 클린업으로 폴링을 멈춰, **다이얼로그를 열기
  직전에 실제로 포커스돼 있던 컨텍스트를 그대로 얼려 보여준다** — "지금 이 순간"은 아니지만
  "방금까지 뭘 하고 있었는지"는 여전히 유효한 when 디버깅 신호다. 값이 안 바뀌면 이전 배열
  참조를 그대로 유지해(`setActiveContextKeys` 콜백 내 얕은 비교) 매 폴링마다 카탈로그 전체가
  재렌더되는 것도 함께 막는다.

## 10. 커스텀 `taide.*` monaco 액션 카탈로그

`monaco-actions.ts::TAIDE_CUSTOM_ACTIONS`(7건 — saveFile·toggleMinimap·aiInlineEdit·
gitStageSelection·toggleBlame·openFileHistory·runSelectedTextInTerminal)가 `MONACO_ACTIONS` 에
병합돼 있다 — `addAction` 으로만 등록되던 커스텀 monaco 액션이 이제 키바인딩 에디터·팔레트·재바인딩·
충돌 탐지 대상이 된다.

**주의(검토 단계에서 확정)**: `editor.addAction` 은 그 액션의 `id` 를 **진짜 전역 커맨드로 등록하지
않는다** — monaco 는 `${editor.getId()}:${id}` 라는 에디터-인스턴스별 "unique id" 로 커맨드를
만들고(`standaloneCodeEditor.js::addAction`), `InternalEditorAction.id` 도 그 unique id 다. 이 사실이
두 곳에서 문제가 됐다:

1. **팔레트 게이팅** — `editor-area.tsx` 가 `editor.getSupportedActions().map(a => a.id)` 로
   `activeEditorActionIds` 를 채우던 방식은 그 unique id 를 그대로 담아, `monaco-action-commands.ts`
   의 `isEnabled`(원본 id 로 조회)가 항상 실패해 7행 전부가 팔레트에서 영구 비활성(회색)이었다.
   `editor-area.tsx` 가 이제 `editor.getId()` 접두사를 벗겨 원본 id 로 정규화한다.
2. **재바인딩** — `addKeybindingRules` 로 만든 오버라이드 규칙(`command: 'taide.toggleBlame'`)은
   CommandsRegistry 에 존재하지 않는 원본 id 를 가리켜, 키를 삼키기만 하고 아무 동작도 하지
   않았다. `monaco-action-commands.ts::registerTaideCustomActionCommands()` 가 부트스트랩 시점에
   각 `taide.*` 원본 id 로 `monaco.editor.registerCommand`(공식 API — `lsp/command-relay.ts` 와 같은
   패턴)를 호출해 실제 전역 커맨드를 만든다. 핸들러는 포커스된 에디터에 그 액션을 `trigger`(팔레트
   실행과 동일 경로 — `requestEditorPaneCommand`).
3. **잔여 한계**: `taide.aiInlineEdit` 의 기본 `⌘I` 는 `addAction` 의 dynamic keybinding 이라
   `isDefault: false` 로 등록된다 — monaco 의 unbind 규칙(`-command`)은 `isDefault: true` 항목만
   제거하므로, 이 행을 재바인딩해도 `⌘I` 자체는 계속 살아 있다(새 키가 **추가**로 동작하지, 기존
   키를 대체하지는 못한다). 다른 6건은 기본 바인딩이 없어 해당 없음.

**알려진 부작용(결정 보류)**: `git.toggleBlame`/`git.openFileHistory`/`ai.inlineEdit` 는
`entities/*/*.commands.ts` 에도 손으로 등록된 `AppCommand` 가 이미 있어, 팔레트에 같은 동작이 2행
보인다 — 위 수정 이전에는 `monaco.taide.*` 쪽이 항상 비활성이라 사실상 무해했지만, 이제는 **양쪽
다 실행 가능한 진짜 기능 중복**이다. 어느 쪽을 남길지(손등록 `AppCommand` 제거 vs `keymapId` 접합—
`keybindings.open` 이 쓴 방식)는 제품 판단이 필요해 이번 수정 범위에서는 보류했다.

### 10.1 monaco 소스 행의 chord 재바인딩 — 인코딩 지원 (Phase D 접합)

`monaco.editor.addKeybindingRules` 의 `keybinding: number` 는 monaco 자신의 `decodeKeybinding`
언패킹 규칙(`vs/base/common/keybindings.js`)을 따라 **1단을 하위 16비트, 2단을 상위 16비트로
시프트**해 인코딩하면 2단 chord 를 표현할 수 있다(`(first & 0xffff) | (second << 16)`). Phase D
이전에는 `monaco-keybinding.ts::buildMonacoKeybindingRuleGroup` 이 `override.chord` 를 완전히
무시해, monaco 소스 행에 chord 를 캡처해 저장하면 카탈로그·팔레트 표시(`formatKeymapShortcut`)는
정확히 두 단계를 보여주는데 **실제 monaco 에는 1단만 단일 바인딩으로 적용되고 2단은 전혀 동작하지
않는** 표시-동작 불일치가 있었다. `buildMonacoChordKeybinding(firstStage, secondStage)` 를 신설해
이 인코딩을 지원하도록 고쳤다 — held-modifier 위젯-탐색 동반 규칙(`buildHeldModifierNavRules`)은
chord 오버라이드에는 만들지 않는다(그 스킴은 "쥔 채로 화살표" 라는 동시-입력 개념이라, 트리거 자체가
2키 *순차* chord 가 되면 대응 개념이 없다).

## 11. 남은 갭 (의도적 보류, 소유 밖 표시)

- `KeybindingRow` 에 `when` 필드가 없다 — `findConflictingRow` 가 when-aware 판정의 이점을 못
  받는다. 현재는 실질적 영향 0(같은 key+mods 를 공유하면서 서로 다른 `when` 을 가진 행 쌍이
  카탈로그에 없다 — terminal-jump 2건은 키 자체가 다르다). 인스펙터 완성 이후 필요해지면 §8 과
  같은 패턴(3개 매핑 지점에 `when` 전달)으로 확장.
- `taide.*` 커스텀 액션과 손으로 등록된 `AppCommand` 의 중복 행(§10) — 통합 여부 미결정.
- `taide.runSelectedTextInTerminal`(에디터 컨텍스트 메뉴) 과 `terminal.runSelectedText`
  (`AppCommand`) 가 같은 기능의 서로 다른 구현 경로로 병존 — 회귀는 아니나 통합 검토 권장.

## 12. 엔트리별 동작 보정 — 터미널 토글의 복귀 대상 (d-67 #19)

`toggle-terminal`(⌃\`, `editor-area.tsx` 의 `toggleTerminal`)은 "활성 탭이 터미널이면 원래 보던 탭으로 돌아가고,
아니면 그 pane 의 터미널로 간다" 는 왕복 키다. 복귀 대상을 **위치로만**(활성 탭이 아닌 첫 탭) 고르고 있어서,
터미널이 둘 이상인 pane 에서는 키가 터미널끼리만 오가며 **빠져나갈 수 없었다**(터미널만 있는 pane 에서는 두
터미널을 번갈아 활성화했다).

- 이제 복귀 대상은 `resolveTerminalToggleFallbackTab(leaf)` = "활성 탭이 아니면서 `kind !== 'terminal'` 인 첫 탭"
  이다. 그런 탭이 없으면(= pane 이 터미널로만 이루어져 있으면) `null` 이고 키는 **아무 일도 하지 않는다** —
  제자리에 있는 편이 튀는 것보다 정직하다.
- 터미널로 **가는** 방향은 불변이다(그 pane 의 첫 터미널, 없으면 새 터미널 탭). 태스크 실행의 대상 선택은
  다른 규칙을 쓴다 — 그쪽은 활성 탭 우선이다(`tasks.md` §3).
- 두 판정 모두 순수 헬퍼 `widgets/editor-area/terminal-tab-targets.ts` 에 있고 단위 테스트로 잠겨 있다.
