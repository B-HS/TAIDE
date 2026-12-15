# 편집기 동작을 다른 키로 재지정해도 옛 기본 키(⌃Space, F8 계열)가 계속 실행된다

- 날짜: 2026-12-15
- 분류: 단축키 판정 차이(override)
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-audit.md` 3.2절, 리뷰 반영 9.1절

## 증상

키 바인딩 편집기에서 `monaco.editor.action.triggerSuggest`(기본 ⌃Space)를 ⌘J로 바꾸면 ⌘J로 제안이 열리지만, 옛 키 ⌃Space도 계속 제안을 엽니다. 문제 이동 네 명령(`monaco.editor.action.marker.next` ⌥F8, `marker.prev` ⌥⇧F8, `marker.nextInFiles` F8, `marker.prevInFiles` ⇧F8)도 같은 구조라 재지정 뒤에도 옛 F8 계열 키가 그대로 동작합니다.

## 원본

`src/shared/lib/monaco/monaco-keybinding.ts` 194, 222-255: 재지정 한 건마다 `{ keybinding: 0, command: '-<actionId>' }` 해제 규칙을 먼저 넣어 그 명령의 기본 키를 모두 지우고(`KeybindingResolver.handleRemovals`), 새 키 규칙을 더합니다. 그래서 재지정한 명령은 새 키로만 실행되고 옛 기본 키는 아무것도 하지 않습니다. 해제(`key: ''`)만 한 경우도 같습니다.

## 원인

native 편집기 키맵(`native/taide-native-ui/src/keymap.rs`)은 `editor-*-keymap-defaults.json` 에 있는 기본 키만 알고, 재지정하면 그 id 의 기본 행을 지웁니다. 그런데 위 다섯 명령의 기본 키는 JSON 이 아니라 편집기 위젯의 고정 단축키가 처리합니다(`editor-problems.rs` `shortcut` 78-103, `editor-completion.rs` `shortcut` 1915-1944, 호출은 `editor_surface.rs` `execute_problem_shortcut`과 자동완성 consumer). 키맵이 옛 키를 판정하지 않고 넘기면(`Decision::None`) 위젯 단축키가 그 키를 받아 재지정 전과 똑같이 실행했습니다.

## 해결

`Keymap::update` 가 `monaco.*` override 중 기본 키가 편집기 키맵 JSON 에 없는(위젯이 기본 키를 처리하는) 명령마다 카탈로그 기본 키(`default_binding_label`, 원본 `MONACO_DEFAULT_BINDING_LABEL`)를 읽어, 재지정하지 않은 다른 편집기 명령이 같은 기본 키를 쓰지 않으면 `editor_unbound` 로 둡니다. JSON 이 기본 키를 가진 명령은 원래대로 재지정 때 그 JSON 행이 빠지는 것으로 충분해 대상에서 뺐습니다. `decide_editor` 는 어떤 바인딩도 맞지 않은 키가 여기에 들면 `Decision::Unbound` 를 내고, 앱의 `application_keymap_decision`(`terminal_surface.rs`)은 이를 소비한 키로 처리해 위젯 단축키까지 가지 않게 합니다. 재지정하지 않은 상태와 다른 키의 동작은 바뀌지 않습니다.

## 재현

- UI `keymap::audit_tests::재지정한_모든_행은_새_키로만_실행되고_옛_기본_키는_편집기_위젯으로도_실행되지_않는다`: 고치기 전 `1 failures of 124: {"monaco.editor.action.triggerSuggest": (Editor, Runs(..), Runs(..))}`로 실패(그때 검사의 위젯 대조가 marker 네 명령을 놓치고 있었고, 대조를 고친 뒤 실행은 수정 뒤라 marker 실패 출력은 없음), 고친 뒤 124행 통과.
- 앱 `shortcut_audit_tests::실제_app은_재지정한_자동완성_키로만_제안을_열고_옛_기본_키는_무시한다`: 실제 App 에서 ⌃Space 는 제안을 열지 않고 ⌘J 는 엽니다(수정 뒤 작성, 수정 전 실행 없음).

## 추가 원인과 해결(2026-12-15, 리뷰 반영)

- 증상: 위 해결 뒤에도 (가) Windows·Linux 에서 재지정한 자동완성의 옛 키 Ctrl+Space, (나) macOS 에서 자동완성의 보조 기본 키 ⌥Esc, (다) Linux 에서 보조 기본 키 Ctrl+I 가 계속 제안을 열었습니다.
- 원인: 해제할 키를 카탈로그 라벨(macOS 주 키 하나, `⌃Space` → `ctrl`)에서 만들었습니다. 원본 `-command` 규칙은 그 명령의 기본 키를 플랫폼마다 주 키와 보조 키까지 모두 지웁니다(Monaco 0.56 `suggestController.js` 659-665: 기본 `CtrlCmd+Space`, 보조 `CtrlCmd+I`, mac 은 `WinCtrl+Space`, 보조 `Alt+Escape`·`CtrlCmd+I`). 게다가 비 mac 의 편집기 판정은 meta 와 control 을 맞바꾼 이벤트와 비교하므로 mac 라벨의 `ctrl` 은 Ctrl+Space 가 아니라 Win+Space 와 맞았습니다.
- 해결: 위젯이 처리하는 다섯 명령의 Monaco 기본 키를 플랫폼별로 원본 소스에서 생성한 `native/taide-native-ui/src/editor-widget-keymap-defaults.json`(생성 스크립트 `docs/utils/2026-12-15-monaco-widget-keybindings.mjs`, 기존 `editor-keymap-defaults.json` 생성 방식과 같은 형식)을 `Keymap::new` 가 읽고, `unbound_editor_defaults` 는 재지정한 명령의 이 행들을 `platform` 과 함께 해제 목록에 둡니다. 재지정하지 않은 다른 편집기 명령(JSON 기본 키와 위젯 기본 키)이 같은 플랫폼에서 같은 키를 쓰면 빼고(예: mac·win 의 ⌘I/Ctrl+I 는 `monaco.taide.aiInlineEdit` 이 가짐), `decide_editor_for_platform` 은 현재 플랫폼 행만 비교합니다.
- 재현: UI `keymap::audit_tests::재지정한_위젯_처리_편집기_동작은_모든_플랫폼에서_monaco의_기본_키와_보조_키를_모두_내려놓는다`. 고치기 전 `4 failures of 19`(mac ⌥Esc, win Space+mod, linux Space+mod, linux I+mod 가 `[None]` 으로 위젯까지 감), 고친 뒤 통과.
