# 2026-12-16 native lane fix-desktop-19 1/4: registry-view

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19`(브랜치 `lane/fix-desktop-19`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`. 시작 시 미커밋 변경 없음(`git status` clean).
- 대상: k19-additions-structure, k19-toggle-word-wrap, k19-toggle-problems, k19-toggle-panel
- 정본 결정: `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`(메인 채택 표의 동작·이유는 그대로 구현)
- 출발점: `2026-12-15-native-lane-fix-desktop-15-additions.md`, `2026-12-15-native-lane-fix-desktop-15-audit.md` 3.1절, `2026-12-16-native-lane-fix-desktop-16-cursors-keys.md` 3.4·9절
- GUI 는 실행하지 않았습니다.

`APP` = `native/taide-native-app/src`, `UI` = `native/taide-native-ui/src`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| k19-additions-structure | fixed | `UI/keymap.rs`(`NATIVE_ADDITIONS`·`NativeAddition`·`AddedCommand`, `Keymap::update` 의 `command_bindings` 조건), 원본 대조 검사들(`UI/keymap-tests.rs`, `UI/command-registry.rs`, `UI/keybinding-catalog.rs`, `UI/keybinding-search.rs`, `UI/keymap-audit-tests.rs`), 앱 `APP/command-dispatch.rs`·`APP/application-shortcut-audit-tests.rs` 검사 | UI `keymap::tests::원본_뒤의_키맵_항목은_native_추가_목록과_순서_키_포커스조건_문구가_같다`, `command_registry::tests::command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다`, `keymap::catalog::tests::keybinding_catalog은_전체원본행_등록순서_override_충돌과_필터를_보존한다`, `keybinding_search::tests::keybinding_search는_원본_nfc_utf16_토큰과_전체3언어정렬을_보존한다`, `keymap::audit_tests::추가한_단축키는_키바인딩_편집기에_보이고_정의된_다른_어떤_단축키와도_겹치지_않는다`, 앱 `command_dispatch::tests::키맵_기본값의_모든_id는_실행경로가_있거나_터미널_점프다`, 전수 검사 5건 |
| k19-toggle-word-wrap | fixed | `UI/keymap-defaults.json`, `UI/keybinding-commands.json`, `UI/command-registry.rs`(`Run::ToggleEditorWordWrap`), `UI/intents/settings.rs`, `APP/shell_keymap.rs`, `APP/domains/settings.rs`, `UI/keymap.rs`(`claimed_text` ⌥ 글자), locale 3개 | 앱 `shortcut_audit_tests::view_toggle_tests::실제_app_편집기_포커스의_option_z는_줄바꿈_설정을_뒤집어_저장하고_열린_편집기를_다시_그리며_글자를_넣지_않고_한번_더_누르면_되돌린다`, `…실제_app_터미널_포커스의_option_z는_줄바꿈을_바꾸지_않고_터미널에_원래_가던_esc_z를_보낸다`, `…실제_app_팔레트_입력칸의_option_z는_줄바꿈을_바꾸지_않고_입력칸에_글자를_넣는다`, 전수 검사 5건, UI `keymap::audit_tests::처리한_option_키_바로_뒤에_오는_그_키의_글자는_삼키고_넘긴_option_키의_글자는_그대로_둔다` |
| k19-toggle-problems | partial(mac 동작 완료. 다른 OS 의 키 바인딩 편집기 충돌 표시는 6.2절, 사용자 결정) | `UI/keymap-defaults.json`, `UI/keybinding-commands.json`, `UI/command-registry.rs`(`Run::ToggleProblems`, 메인 창 활성), `UI/intents/editor.rs`, `APP/shell_keymap.rs`, `APP/domains/editor.rs` | 앱 `view_toggle_tests::실제_app_shift_cmd_m과_cmd_j는_포커스된_slot의_문제_패널만_상태바_버튼과_같은_상태로_여닫는다`, `…실제_app_프로젝트가_없으면_문제_보기와_패널_토글_키는_안내_없이_아무것도_하지_않는다`, 전수 검사 5건(보조 창 열 무동작), 앱 `command_dispatch::tests::명령_실행은_keymap액션과_명령을_같은_typed_intent로_해석한다`, UI `command_registry::tests::보기_전환_세_명령은_같은_id의_기본_키로_실행되고_문제_보기와_패널_토글은_한_실행경로를_메인창에서만_쓴다` |
| k19-toggle-panel | partial(같은 이유. 2026-12-17 리뷰 반영: 다른 OS 의 Ctrl+J 가 명령 목록의 ⌃J 다음 키를 가림, 6.3절 사용자 결정) | k19-toggle-problems 와 같은 파일(`execution()` 의 한 match 팔 `"view.toggleProblems" \| "view.togglePanel" => Run::ToggleProblems`) | 위 검사들, 앱 `view_toggle_tests::실제_app은_재지정한_패널_토글_키로만_문제_패널을_여닫고_해제하면_키가_없으며_초기화하면_cmd_j로_돌아온다` |

## 2. 원본 근거

- 원본 키맵 `src/shared/lib/keymap/keymap.ts` 97-243 `APP_KEYMAP` 41개에 ⌥Z·⇧⌘M·⌘J 가 없습니다. 원본에 없는 추가이고 근거는 2026-12-16 사용자 지시와 메인 채택 표(`docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`)입니다.
- 포커스 조건: 원본 `src/shared/lib/keymap/keymap-context.ts` 28 `editorTextFocus: () => isActiveElementWithin('.monaco-editor')`. native 키맵의 `when` 은 이미 `editorTextFocus` 를 지원합니다(`UI/keymap.rs` `Entry::enabled`, `Context.editor` = 코드 편집기 본문이 키보드 초점, 앱의 `keymap_editor_scope`·`terminal_surface.rs` `editor_composition`). 새 조건은 더하지 않았습니다. 나머지 두 키는 quick-open 과 같이 `when` 없음.
- 줄 바꿈: 설정 `editor_word_wrap`(`crates/taide-model/src/settings.rs` 127, 기본 false). 설정 화면 스위치는 `HostCommand::Settings(Command::UpdateSettings(Change::Code(Switch(EditorWordWrap, v))))` 를 보내고(`APP/application-settings-sections-tests.rs` 349 `update` 가 같은 명령), 처리는 `APP/domains/settings.rs` `Command::UpdateSettings` → `change.patch()` → `host::update_control_settings`. 새 명령은 지금 값을 뒤집어 같은 명령을 보냅니다(`Intent::ChangeEditorFontSize` 가 현재 값을 읽어 보내는 것과 같은 자리).
- Problems: 상태바 버튼은 메인 창 상태바에만 있습니다(`UI/shell.rs` `main_window` 의 status bar, 보조 창 셸에는 없음). 누르면 `APP/application.rs` `apply_status_bar` 가 `self.problems.toggle(slot)`(slot = `snapshot.shell.focused`)를 부릅니다. 새 명령은 같은 `problems::Views::toggle` 을 같은 slot 으로 부릅니다(`APP/domains/editor.rs` `Intent::ToggleProblems`). 보조 창에는 버튼이 없어 무동작(명령 활성 `Enablement::MainWindow`, `view.toggleZenMode` 와 같은 자리).

## 3. 더한 구조 (k19-additions-structure)

### 3.1 지금 구조의 판정

fix-desktop-15 의 구조는 다음과 같았습니다.

- `UI/keymap-defaults.json` 끝(원본 41개 뒤)에 `open-folder`·`settings.open` 두 항목.
- `UI/keymap.rs` 의 `#[cfg(test)] ADDED_SHORTCUTS`(id, 제목 키, 기본 키) 두 항목. UI 검사만 이 목록을 씀.
- 앱 검사는 따로 목록을 둠: `APP/command-dispatch.rs` 의 `ADDED_KEYMAP_ACTIONS`, `APP/application-shortcut-audit-tests.rs` 의 `ADDED_ROWS`.
- 원본 대조: 명령 등록부 검사는 등록부 전체가 원본 fixture 와 같다고 단언(`COMMAND_COUNT = 212`), 키 바인딩 편집기 fixture 검사 `with_added_shortcuts` 는 키맵 전용 행 하나(`ADDED_KEYMAP_ROW`, `open-folder` 고정 JSON)와 원본 명령의 기본 키(`settings.open`)만 다룸.

판정: 11개가 더 들어오면 부족합니다. (가) 새 명령은 등록부(`keybinding-commands.json`)에 들어가야 팔레트·키 바인딩 편집기 행이 되는데 원본 대조 검사가 등록부 전체를 fixture 와 비교해 끼워 넣을 자리가 없고, (나) 키맵 전용 행 JSON 이 `open-folder` 한 개로 고정돼 있으며, (다) 추가 목록이 UI 검사 전용(`cfg(test)`)이라 앱 검사가 세 곳에서 따로 적고 있었습니다.

### 3.2 정한 구조

- 한 곳 선언: `UI/keymap.rs` 의 공개 상수 `NATIVE_ADDITIONS: [NativeAddition; 5]`(영어 doc 주석). 항목마다 id, 제목 키, 분류 키, 기본 키(JSON), `when`, 명령 관계(`AddedCommand::KeymapOnly` 키맵 전용 행, `Original` 원본 명령에 기본 키, `Appended` 원본 등록부 뒤에 더한 명령). 앱 검사도 `taide_native_ui::keymap::NATIVE_ADDITIONS` 를 그대로 씁니다(`ADDED_SHORTCUTS`·`ADDED_KEYMAP_ACTIONS`·`ADDED_ROWS` 는 없앰).
- 자료 위치(제품 자료는 JSON 그대로):
  - 기본 키: `UI/keymap-defaults.json` 의 원본 41개 뒤, `NATIVE_ADDITIONS` 순서 그대로(지금 46개).
  - 새 명령: `UI/keybinding-commands.json` 의 원본 212개 뒤, `Appended` 항목 순서 그대로(지금 215개). 명령에 `keymapId` 를 두지 않고 같은 id 의 키맵 항목이 기본 키(fix-desktop-15 의 `settings.open` 방식). 명령 id 는 결정 표의 제안(`view.toggleWordWrap`, `view.toggleProblems`, `view.togglePanel`)이 등록부의 `view.*` 관례(`view.toggleSidebar`, `view.toggleZenMode`)와 맞아 그대로 확정.
  - 실행 경로: `UI/command-registry.rs` `execution()` 의 명령 id → `Run`(`window.reload`·`tab.moveToNewWindow` 와 같은 자리). 앱 `APP/command-dispatch.rs` `accepts/intent` 는 고치지 않고 기존 명령 경로(`command_run` → `shell_keymap::intent(Run)`)를 탐. 키 입력은 `Keymap::decide` → `Dispatch(id)` → `terminal_surface.rs` `application_keymap_decision` → `accepts` → `application.rs` `intent_with_editor` 로 팔레트 실행과 같은 경로.
- 원본 대조를 지키는 검사(원본 fixture 는 고치지 않음):
  - `UI/keymap-tests.rs` `원본_뒤의_키맵_항목은_native_추가_목록과_순서_키_포커스조건_문구가_같다`(새 검사): 41번째 뒤 항목들의 id·키·수식·chord·`when`·`descriptionKey` 가 `NATIVE_ADDITIONS` 와 순서까지 같고, 원본 41개에는 추가 id 가 없음.
  - `UI/command-registry.rs` `command_registry는_원본_전체명령의_…`: 등록부를 원본 212개와 꼬리로 나눠, 앞 212개는 원본 fixture 와 그대로 비교하고 꼬리는 `Appended` 목록(id·제목·분류·`keymapId` 없음·명령 경로·전 플랫폼 등록·실행 경로 있음)과 정확히 같음을 단언.
  - `UI/keybinding-catalog.rs` `keybinding_catalog은_전체원본행_…`: 원본 fixture 행에 추가분을 적용한 기대값과 비교. `Appended` 행은 원본 명령 행 뒤(키맵 전용 행 앞), `KeymapOnly` 행은 끝, `Original` 은 원본 행의 기본 키만 바뀜. 행 JSON 은 선언에서 만들고(`added_row`), 추가로 생기는 충돌 표시는 fixture 마다 명시한 표 `ADDED_CONFLICTS`(9항목, 6.2절)로만 바뀜. 필터 결과는 원본 id 에 기본 키가 맞는 추가 행만 더함.
  - `UI/keybinding-search.rs`: 원본 상태의 행(`Appended`·`KeymapOnly` 행을 빼고 `Original` 의 키를 비운 행)을 원본 fixture 그대로 비교.
  - 전수 검사(`APP/application-shortcut-audit-tests.rs`): 자료 `keymap-defaults.json` 을 그대로 순회하므로 더한 행이 자동으로 들어가고, 기대표 `expectation` 에 없는 id 는 `panic!("no audit expectation for …")` 로 실패합니다(뒤 묶음이 키맵에만 더하고 기대를 빠뜨리면 실패). 이번 묶음 실행에서 세 행이 다섯 열(포커스 없음·편집기·터미널·팔레트·보조 창 편집기) 모두 기대대로 통과(46행 × 5).
- 뒤 묶음이 할 일: `NATIVE_ADDITIONS` 에 항목을 더하고, 같은 순서로 `keymap-defaults.json` 끝(새 명령이면 `keybinding-commands.json` 끝)에 더하고, `execution()` 에 `Run` 을 연결하고, 전수 검사 `expectation` 에 행을 더합니다. 다른 OS 에서 키 바인딩 편집기 행과 새로 겹치면 `keymap.rs` 의 `NON_MAC_LABEL_OVERLAPS`(검사 전용)와 fixture 표 `ADDED_CONFLICTS` 를 같이 고쳐야 검사가 통과하므로, 겹침이 조용히 늘지 않습니다.

### 3.3 같은 id 키맵 항목과 명령 override 의 포커스 조건 (고침)

- 결함(이 묶음에서 드러남): 키맵 id 없는 명령은 override 가 있으면 `Keymap::update` 가 `command_bindings`(포커스 조건 없음)로도 등록했습니다. 같은 id 의 키맵 항목이 있는 명령(`settings.open`, 이번 세 명령)은 override 를 키맵 항목에도 적용하므로, `when` 이 있는 `view.toggleWordWrap` 을 다른 키로 바꾸면 그 키가 편집기 밖(터미널·입력칸)에서도 `command_bindings` 경로로 실행됩니다.
- 수정: `UI/keymap.rs` `Keymap::update` 가 같은 id 의 키맵 항목이 있는 명령은 `command_bindings` 에 넣지 않습니다(그 명령은 키맵 항목이 override 를 받아 `when` 을 지킴). 원본 41개 id 는 모두 kebab-case 라 원본 명령 id 와 겹치지 않아 이 조건은 추가 항목에만 걸립니다.
- 검사: `keymap::audit_tests::추가한_단축키는_…` 의 재지정 단언(모든 추가 항목을 `F9+⌘⌥⇧` 로 바꿔 세 포커스에서 새 키는 `when` 이 허용하는 곳에서만 실행, 옛 키는 어디서도 그 명령이 아님). 이 단언은 수정 전에 썼지만 첫 실행이 앞 단언(행 없음)에서 멈춰 수정 전 실패 출력은 없습니다(제품 코드를 되돌려 재현하지 않음, 04 문서 1.3).
- 같은 이유로 `keybinding-catalog.rs` `keymap의_명령행_dispatch는_catalog의_runnable_command와_같은_행을_앱_keymap_뒤에_고른다` 는 같은 id 의 키맵 항목이 있는 명령 행을 비교 대상에서 뺐습니다(그 행들은 키맵 항목으로 dispatch 되고 위 검사가 단언. 전에는 `settings.open` 이 단언 없는 통과 분기를 탔음).

## 4. 구현

### 4.1 k19-toggle-word-wrap (⌥Z, `editorTextFocus`)

- `keymap-defaults.json` `{"id":"view.toggleWordWrap","key":"z","mods":["alt"],"when":"editorTextFocus","descriptionKey":"keymap.toggleWordWrap"}`, 명령 `{"id":"view.toggleWordWrap","titleKey":"keymap.toggleWordWrap","categoryKey":"keymap.category.view"}`(팔레트 "View: Toggle Word Wrap").
- `Run::ToggleEditorWordWrap`(native-host) → `shell_keymap::intent` 가 프로젝트·창과 상관없이 `intents::settings::Intent::ToggleEditorWordWrap` → `domains/settings.rs` 가 `!settings.editor_word_wrap` 으로 `Command::UpdateSettings(Change::Code(Switch(EditorWordWrap, v)))` 를 보냄(설정 화면 스위치와 같은 명령, 새 저장 경로 없음).
- ⌥ 글자 삼키기(`UI/keymap.rs` `Windows::route_editor` `claimed_text`): macOS egui-winit 은 ⌥Z 를 `Key{Z, alt}` 와 `Text("Ω")` 로 냅니다(⌥ 는 cmd 가 아니라 글자를 보냄). 기존 규칙은 처리한 키 바로 뒤 글자를 키 이름과 같을 때만(`z` 등) 삼켜, ⌥Z 를 명령이 처리해도 편집기에 "Ω" 가 들어갔습니다(5절 실패 출력). 처리한 키에 ⌥ 가 있으면 바로 뒤 글자를 내용과 상관없이 삼킵니다. 원본은 브라우저 keydown 에서 명령이 처리하면 입력 이벤트가 생기지 않으므로 원본과 같은 결과입니다. 같은 `route_editor` 를 지나는 기존 ⌥ 편집기 명령(`blockComment` ⌥⇧A 등)도 처리된 뒤 바로 오는 글자("Å")가 삼켜집니다(코드 경로 근거, 그 명령들의 실제 App 글자 검사는 없음, 11절).
- 터미널·입력칸: `when` 이 맞지 않아 키맵이 `Decision::None` 을 내고 키가 그 위젯으로 갑니다. 터미널은 기존 option-as-meta 처리로 `ESC z` 를 보내고 뒤 글자는 억제(`terminal_surface.rs` `buffer_starting_input`, 기존 검사 `option_as_alt_…`), 입력칸에는 "Ω" 가 들어갑니다.

### 4.2 k19-toggle-problems·k19-toggle-panel (⇧⌘M, ⌘J)

- 키맵 `view.toggleProblems`(m, mod+shift, 제목 `problems.toggleAriaLabel`), `view.togglePanel`(j, mod, 제목 `keymap.togglePanel`), 같은 id 명령 두 개(분류 View).
- `execution()` 의 한 팔 `"view.toggleProblems" | "view.togglePanel" => Run::ToggleProblems` 로 두 명령이 실행 경로 하나를 씁니다(판정 복사 없음). 활성은 `Enablement::MainWindow`.
- `shell_keymap::intent(Run::ToggleProblems)`: 메인 창이면 `snapshot.shell.focused` slot 으로 `intents::editor::Intent::ToggleProblems { slot }`, slot 이 없거나 보조 창이면 `None`(안내 toast 없음). `domains/editor.rs` 가 `self.editor_state.problems.toggle(&slot)` 을 부릅니다(상태바 `apply_status_bar` 와 같은 함수·같은 slot).
- 보조 창: 명령이 비활성이라 `accepts` 가 거절해 키가 소비되지 않고 그 창 편집기로 갑니다(⇧⌘M·⌘J 단독은 편집기 키맵에 없음). 결과는 무동작.

### 4.3 새 문구 키

| 키 | en | ko | ja | 이유 |
| --- | --- | --- | --- | --- |
| `keymap.toggleWordWrap` | Toggle Word Wrap | 자동 줄바꿈 토글 | 折り返し切替 | 기존 `settings.editorWordWrap`("Word Wrap")은 설정 이름이라 명령 제목 "View: Word Wrap" 이 토글 동작으로 읽히지 않음. 같은 분류의 `keymap.toggleSidebar`·`keymap.toggleTerminal` 형식을 따름(ko·ja 낱말은 `settings.editorWordWrap` 의 "자동 줄바꿈"·"折り返し") |
| `keymap.togglePanel` | Toggle Panel | 패널 토글 | パネル切替 | `problems.toggleAriaLabel`("Toggle Problems panel")을 쓰면 팔레트·키 바인딩 편집기에 같은 제목 행이 둘이 되어 구분되지 않음 |

`view.toggleProblems` 는 기존 `problems.toggleAriaLabel` 을 그대로 씁니다("View: Toggle Problems panel", 뜻이 정확히 맞음). 세 카탈로그에 같은 키를 알파벳 순서 자리에 넣었습니다. 카탈로그 검사 `service::tests::en_메시지의_모든_키는_required_message_keys에_포함된다` 가 `MESSAGE_NAMESPACES에 등록되지 않은 키: keymap.togglePanel` 로 실패해, 같은 crate 의 키 등록 목록 `crates/taide-locale/src/service.rs` `MESSAGE_NAMESPACES` 의 `keymap` 이름공간에 두 키를 더했습니다(카탈로그 규칙의 일부, 다른 코드 변경 없음). 뒤 고친 실행 20 통과.

## 5. 실패 검사 → 통과 기록

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::tests::원본_뒤의_키맵_항목은_…` 외 6건(구조 검사, 선언만 바꾼 뒤 실행) | 67건 중 7건 실패: 등록부 `left: 212 right: 215`, 키맵 `left: 43 right: 46`, `view.toggleWordWrap: the keybinding editor has no row`, 키 바인딩 편집기 행 불일치, 검색 `Option::unwrap() on None` | 같은 필터 113건 통과(9절, 5.1절의 기존 검사 수정 포함) |
| 앱 `view_toggle_tests` 6건 + `command_dispatch` 2건(선언만 바꾼 뒤) | 8건 실패: 키맵 자료에 행이 없어 `view.toggleWordWrap has no default key` 등, `left: 43 right: 46`, `view.toggleWordWrap`(accepts 거절) | 통과 |
| 앱 `view_toggle_tests`(키맵 자료만 더하고 명령·실행 경로 없음) | 6건 중 3건 실패: 편집기 ⌥Z `phase=the editor follows the toggled setting`, 두 slot `phase=the focused slot opens`, 재지정 `scene.wait(… problems != before.problems)`. 통과한 3건(터미널 ESC z, 입력칸 Ω, 프로젝트 없음 무동작)은 키가 소비되지 않는 동작을 지키는 검사 | 통과 |
| 앱 편집기 ⌥Z(명령 연결 뒤, ⌥ 글자 삼키기 전) | `assertion failed: option-z typed into the code editor`, 문서 끝에 `…wrapword119Ωsynthetic` | 통과 |
| UI `keymap::audit_tests::처리한_option_키_바로_뒤에_오는_그_키의_글자는_삼키고_…` | `Editor left: [true, false] right: [true, true]` | 통과 |
| UI `keymap::audit_tests::추가한_단축키는_…`(명령 연결 뒤) | `view.toggleProblems mac=false: ["monaco.editor.action.toggleTabFocusMode"]`(6.2절의 다른 OS 라벨 겹침을 찾음) | 겹침을 `NON_MAC_LABEL_OVERLAPS` 로 명시하고 정확히 그 행만임을 단언, 통과 |

### 5.1 기존 검사를 바꾼 이유

⌘J 를 "어떤 기본 키도 없는 키"로 쓰던 검사들입니다. ⌘J 가 `view.togglePanel` 기본 키가 되어 앱 키맵이 먼저 받으므로(원본 우선순위 그대로) 같은 뜻의 빈 키로 바꿨습니다. 단언은 지우거나 약하게 하지 않았습니다.

| 검사 | 고치기 전 실패 | 바꾼 것 |
| --- | --- | --- |
| UI `keymap::tests::keymap_catalog와_override는_첫_우선순위_scope_chord제거와_legacy를_보존한다` | `left: Dispatch("view.togglePanel") right: None` | 잘못된 JSON override 뒤 빈 키 ⌘J → ⌘G |
| UI `keymap::tests::keymap_override는_keymap_id없는_명령행을_앱_keymap_다음_순위와_등록순서로_dispatch한다` | `left: Dispatch("view.togglePanel") right: Dispatch("cli.installShellCommand")` | mac 전용 명령 override 키 ⌘J → ⌘G |
| UI `keymap::tests::keymap_physical키와_정확한_mod_ime_명령조합을_보존한다` | `left: Dispatch("view.togglePanel") right: None` | "깨끗한 논리 키는 물리 코드로 바꾸지 않음" 예의 키 j → g |
| UI `keymap::audit_tests::재지정한_모든_행은_새_키로만_실행되고_…` | `view.toggleWordWrap: (Nothing, Passes, Passes)` | 행의 본래 포커스(`Focus::home`)에 `when: editorTextFocus` 를 편집기로 더함(monaco 행과 같은 규칙) |
| UI `keymap::catalog::tests::keybinding_catalog은_…` | `default-non-mac: conflicts`, `default-non-mac: filter`, `legacy-first-…: conflicts`, `non-mac-control-space-…: conflicts` | 6.2절 표 `ADDED_CONFLICTS`, 필터 기대에 기본 키가 맞는 추가 행 |
| 앱 `shell_keymap::tests::명령행_override는_window_route에서_실행경로가_있는_명령만_소비한다` | `left: ["view.togglePanel"] right: ["app.openSettingsFile"]` | 명령행 override 키 ⌘J → ⌘G |
| 앱 `shortcut_audit_tests::실제_app은_재지정한_자동완성_키로만_제안을_열고_옛_기본_키는_무시한다` | `the rebound key never opened suggestions` | 재지정 키 ⌘J → ⌘Y(⌘G 는 편집기 `nextMatchFindAction`) |
| 앱 `commands::tests::실제_app_overlay가_아닌_보조_창의_window_reload는_…`(`APP/application-commands-tests.rs`) | `the reloaded window's project is read again left: None` | `RELOAD_KEYMAP` ⌘J → ⌘Y |
| 앱 `command_dispatch::tests` 두 건 | 개수 43 → 46, 새 명령 accepts | 원본 39개 목록 + `NATIVE_ADDITIONS`, 무프로젝트 목록에 새 세 명령 |

`APP/application-commands-tests.rs` 는 이 lane 의 영역 파일이 아니지만 fix-desktop-11 목록에도 없고, 위 한 상수와 한 줄만 바꿨습니다.

## 6. 키 소유자 검사 결과

### 6.1 표

검사 `keymap::audit_tests::추가한_단축키는_…`(mac, 비 mac 각각): 앱 키맵 모든 항목, 편집기 키맵 mac·win·linux 항목과 `decide_editor`, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키(`editor_problems`·`editor_completion`·`editor_locations`), macOS 시스템 단축키 8개(⌘Q·⌘H·⌘M·⌘Tab·⇧⌘Tab·⌘Space·⌘\`·⇧⌘\`, 이번에 키만 보던 비교를 수식까지 같은 조합으로 바꿈: ⇧⌘M 은 ⌘M 과 다름). 터미널·탐색기·편집기 본문의 고정 키는 코드 대조입니다(`UI/explorer.rs` 와 `APP/terminal_surface.rs` 에 J·M·Z 고정 키 없음, `UI/editor_surface.rs` `command_action` 의 Z 는 ⌘ 가 있어야 함). 이 검사와 코드 대조는 명령 목록 공용 키(`UI/ui-command-list.rs` `navigation`)를 보지 않았습니다. 2026-12-17 리뷰 반영에서 그 키를 보는 검사를 더했고(13절) 비 mac Ctrl+J 의 겹침이 드러나 아래 표와 6.3절을 고쳤습니다.

| 키 | mac | 비 mac | 코드 대조 |
| --- | --- | --- | --- |
| ⌥Z / Alt+Z | 소유자 없음 | 소유자 없음 | 편집기 본문 ⌘Z(undo)는 ⌘ 필요. 터미널은 고정 키가 아니라 option-as-meta 로 ESC z |
| ⇧⌘M / Ctrl+Shift+M | 소유자 없음(편집기 `toggleTabFocusMode` 는 ⌃⇧M) | 앱·편집기 키맵(win·linux `toggleTabFocusMode` 는 Ctrl+M)·위젯에는 없음. 키 바인딩 편집기 행 `monaco.editor.action.toggleTabFocusMode`(원본 mac 라벨 ⌃⇧M 을 Ctrl+Shift+M 으로 읽음)와 겹침 | 없음 |
| ⌘J / Ctrl+J | 소유자 없음(편집기 `unfoldAll` ⌘K ⌘J 는 chord 둘째 키, `joinLines` 는 ⌃J. 명령 목록의 ⌃J 는 ⌘J 와 다른 조합) | 앱·편집기 키맵(win·linux 에 `joinLines` 없음)·위젯에는 없음. 키 바인딩 편집기 행 `monaco.editor.action.joinLines`(mac 라벨 ⌃J 를 Ctrl+J 로 읽음)와 겹침. 명령 목록(팔레트·quick-open·git 브랜치·프로젝트 표시·설정 선택기)의 cmdk vim 키 ⌃J(다음)와 같은 조합이고 앱 키가 먼저 받음(6.3절, 2026-12-17 리뷰 반영에서 고침. 처음 판정 "소유자 없음"은 틀렸음) | Linux·Windows 터미널의 Ctrl+J(LF)는 앱 키가 먼저 받음 |

### 6.2 다른 OS 의 겹침 (unresolved, 사용자 결정)

- 무엇이 겹치나: 키 바인딩 편집기의 monaco 행은 원본 카탈로그의 mac 라벨(`defaultBindingLabel`)을 모든 OS 에서 기본 키로 읽습니다(원본 fixture `default-non-mac` 도 같은 방식으로 `monaco.deleteAllRight` ⌃K 를 Ctrl+K 로 읽어 충돌 표시가 여럿 있음). 그래서 Windows·Linux 에서 새 기본 키 Ctrl+Shift+M·Ctrl+J 가 `toggleTabFocusMode`(⌃⇧M)·`joinLines`(⌃J) 행과 충돌 표시됩니다. 실제 키 처리는 겹치지 않습니다(편집기 키맵의 win·linux 값은 `toggleTabFocusMode` Ctrl+M, `joinLines` 없음, 검사 `editor_owners` 비어 있음).
- 지시 4번("겹치면 고치지 말고 멈춰 그 항목만 unresolved")대로 다른 바인딩이나 라벨 해석은 고치지 않았습니다. 키맵 형식(`keymap-defaults.json`)에는 OS 별 기본 키가 없어 mac 키만 따로 둘 수 없으므로, mac 동작(겹침 없음)은 구현하고 이 겹침은 검사에 정확히 고정했습니다: UI `NON_MAC_LABEL_OVERLAPS`(두 쌍, 그 행이 monaco 행이고 mac 전용 ⌃ 라벨임을 함께 단언)와 fixture 표 `ADDED_CONFLICTS`(9항목: `default-non-mac` 4, `legacy-first-invalid-chord-and-future-fields` 2 — 이 fixture 는 `keybindings.open` 을 ⌘J 로 재지정해 `open-keybindings-editor` ↔ `view.togglePanel` 충돌, `non-mac-control-space-and-chord-gate-removal` 3).
- 선택지(추천 순): (1) 그대로 둠 — 실행 충돌 없음, 원본 키 바인딩 편집기도 다른 OS 에서 mac 라벨 충돌 표시가 이미 여럿 있음. (2) 키맵 형식에 OS 별 기본 키를 더해 다른 OS 에서 기본 키 없음 — 형식 확장이라 지시상 lane 이 정할 수 없음. (3) 다른 OS 키를 바꿈 — VS Code Windows 값도 Ctrl+Shift+M·Ctrl+J 라 바꿀 근거가 약함.

### 6.3 다른 OS 의 명령 목록 키 겹침 (unresolved, 사용자 결정, 2026-12-17 리뷰 반영)

files QA 7.1절과 같은 항목입니다(그 묶음의 Ctrl+N 과 이 묶음의 Ctrl+J 를 한 검사가 함께 고정).

- 무엇이 겹치나: 명령 목록 공용 키 `UI/ui-command-list.rs` `navigation`(원본 cmdk 의 vim 키, `ctrl && !shift` 일 때 N·J 다음, P·K 이전)을 팔레트·quick-open(`UI/command-palette.rs` 603), git 브랜치 목록(`UI/git-branch.rs` 297), 프로젝트 표시 대화상자(`UI/project-display-dialog.rs` 282), 설정 선택기(`UI/settings-code-view.rs` 660)가 `ui_command_list::take` 로 씁니다(commands-ui-71). mac 의 ⌘J·⌘N 은 ctrl 이 아니라 겹치지 않습니다. Windows·Linux 에서는 `mod` 가 Ctrl 이 되어 `view.togglePanel` Ctrl+J 와 `file.newUntitled` Ctrl+N 이 그 키와 같은 조합입니다.
- 실제 순서: 앱 창 키맵(`APP/application.rs` `route_window_keys` 호출, `APP/terminal_surface.rs` `route_window_keys`)이 같은 프레임의 `show_overlays` 보다 먼저 돌고 처리한 이벤트를 `input.events` 에서 지웁니다. 목록이 열려 있어도 `is_enabled` 는 참이고 두 명령은 `when` 이 없어 포커스 없음 범위에서 실행됩니다. 그래서 다른 OS 에서 목록이 열린 채 Ctrl+J 를 누르면 Problems 패널이 토글되고 Ctrl+N 은 untitled 탭을 열며 목록 선택은 움직이지 않습니다. 같은 순서를 mac 에서는 전수 검사의 팔레트 열(⌘N 이 팔레트가 열린 채로도 untitled 를 엶)이 실제 App 경로로 단언합니다.
- 원본 근거: 원본 앱 키맵은 `window` capture 단계 keydown 리스너(`src/shared/hooks/use-keydown-capture.ts` 38)이고 처리한 키는 `preventDefault`·`stopPropagation`(`src/shared/hooks/use-global-keymap.ts` 95-101)이라 cmdk 의 목록 키보다 먼저입니다. cmdk 는 `ctrlKey` 로 vim 키를 봅니다(`node_modules/cmdk/dist/index.mjs` `case"n":case"j":{j&&e.ctrlKey&&ie(e)`). 그래서 원본도 Windows·Linux 에서 원본 키 Ctrl+P(quick-open)와 Ctrl+K(chord 첫 키)가 목록의 ⌃P·⌃K 를 가립니다(`src/widgets/command-palette/command-palette.tsx` 166 "the same shortcuts pressed while the palette is already up just swap the mode prefix"). native 의 우선순위는 원본과 같고, 이번 추가로 새로 가려지는 키는 ⌃N·⌃J(둘 다 "다음") 둘입니다. 결과적으로 다른 OS 에서는 원본 vim 키 넷이 모두 앱 키에 가려지고 목록 이동은 화살표·Home·End 로만 됩니다.
- 판정: 공통 규칙 4("겹치면 고치지 말고 멈춰 그 항목만 unresolved")와 리뷰 지시("키 표는 메인 결정이므로 바꾸지 않음")대로 키 표와 우선순위를 고치지 않았습니다. 검사로 정확히 고정했습니다: UI `keymap::audit_tests::추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다`(표 `NON_MAC_LIST_KEY_OVERLAPS`. mac 은 없음, 비 mac 은 정확히 두 쌍이고 그 키가 포커스 없음에서 그 앱 명령으로 실행됨. chord 첫 키는 원본 chord 가 이미 쓰는 첫 키일 때만 허용 — `tab.togglePin` 의 Ctrl+K). 겹침이 늘거나 줄면 이 검사가 실패합니다.
- 선택지(추천 순): (1) 그대로 둠 — VS Code 의 Windows·Linux 기본 키도 Ctrl+N(New File)·Ctrl+J(Toggle Panel)이고, 원본도 같은 우선순위로 Ctrl+P·Ctrl+K 를 가림. 목록 이동은 화살표. (2) 목록이 열려 있는 동안 앱 키맵이 목록 키를 넘기게 함 — 원본에 없는 우선순위 규칙이라 사용자 결정 필요(원본 Ctrl+P·Ctrl+K 에도 적용할지 포함). (3) 두 키를 다른 OS 에서 기본 키 없이 둠(`is_mac_only`) — 다른 OS 에서 두 명령은 팔레트·재지정으로만 실행.

## 7. 원본과 다르게 둔 점

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| ⌥Z·⇧⌘M·⌘J 기본 키, 세 명령 | 없음 | 있음 | 2026-12-16 사용자 지시, 메인 채택 표 |
| 처리한 ⌥ 키 뒤 글자 | 브라우저 keydown 처리 시 입력 이벤트 없음 | 처리한 ⌥ 키 바로 뒤 `Text` 를 삼킴 | 원본과 같은 결과를 egui 이벤트 모양에서 냄. 기존 ⌥ 편집기 명령(⌥⇧A 등)의 "Å" 같은 잔여 글자도 없어짐 |
| 다른 OS 키 | 없음 | Alt+Z, Ctrl+Shift+M, Ctrl+J(⌘→Ctrl 치환) | 키맵 형식이 OS 별 키를 담지 못함. Ctrl+Shift+M·Ctrl+J 는 VS Code Windows 값과 같음. 겹침 표시는 6.2절 |
| Linux·Windows 터미널의 Ctrl+J | 원본에 키 없음 | 앱 키(패널 토글)가 먼저 받아 셸로 LF 가 가지 않음 | quick-open·⌘O 와 같은 `when` 없는 규칙(결정 표 "공통"). 키 바인딩 편집기에서 해제·재지정 가능. 6.2절 선택지와 함께 결정 |
| Linux·Windows 의 명령 목록 ⌃J | cmdk vim 키 "다음"(원본은 앱 키가 없어 목록이 받음) | 앱 키(패널 토글)가 먼저 받아 목록이 움직이지 않음 | 원본과 같은 우선순위(앱 키맵이 먼저, 원본도 Ctrl+P·Ctrl+K 가 목록 키를 가림). 6.3절 사용자 결정 |
| 미국 외 배열의 ⌥Z(mac) | 없음 | 편집기 초점에서 ⌥Z 가 그 배열의 글자(예: 폴란드어 Pro 의 ż)를 넣지 않고 줄 바꿈을 뒤집음 | 메인 채택 키(⌥Z, VS Code 와 같은 키). 그 배열 사용자는 재지정·해제로 피함. 사용자에게 알릴 항목(13절) |
| 보조 창의 ⇧⌘M·⌘J | 없음 | 무동작(명령 비활성) | 보조 창에 상태바 버튼과 slot 이 없음(결정 표) |

## 8. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1185 통과, 실패 0(34 제외) | 38 바이너리 1188 통과, 실패 0(34 제외). lib 593 → 596(+3 새 검사) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- keymap commands shortcut_audit settings problems --test-threads=2 --skip <휴지통 3건>` | 178 통과, 1263 제외, 86.69초 | 184 통과, 실패 0, 1263 제외, 96.88초(+6 은 새 실제 App 검사, 전수 검사 5건은 46행) |

## 9. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19` 를 붙였습니다. `…` 는 worktree 입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1188 통과, 실패 0 |
| UI `cargo test --quiet --features native-host,inspection --lib -- keymap keybinding command_registry command_palette`(마지막 코드) | 0 | 113 통과 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | vendored egui 기존 deprecated 경고 1건뿐 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo test --quiet --lib -- keymap commands shortcut_audit settings problems --test-threads=2 --skip <휴지통 3건>`(첫 실행) | 101 | 184 중 182 통과(178 + 새 6), 1263 제외, 97.37초. 실패 2건은 ⌘J 를 빈 키로 쓰던 기존 검사(5.1절 표 마지막 두 앱 검사) |
| 앱 `cargo test --quiet --lib -- 재지정한_자동완성_키로만 window_reload editor_locations --test-threads=2`(위 두 건 고친 뒤 + ⌘J 를 재지정 키로 쓰는 `editor_locations` 확인) | 0 | 22 통과 |
| 앱 `cargo test --quiet --lib -- view_toggle_tests command_dispatch shell_keymap --test-threads=2` | 0 | 24 통과(1.63초) |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | vendored eframe·wry 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | 같은 기존 경고뿐 |
| UI·앱 `cargo fmt` 후 `cargo fmt -- --check` | 0, 0 | fmt 가 바꾼 파일은 이 묶음 파일뿐(`git status`) |
| 앱 `cargo check --quiet --all-targets` | 0 | 기존 vendored 경고뿐 |
| 루트 `cargo test --quiet --manifest-path …/Cargo.toml -p taide-locale` | 101 → 0 | 첫 실행 19 통과 1 실패(`MESSAGE_NAMESPACES에 등록되지 않은 키: keymap.togglePanel`), 키 등록 뒤 20 통과 |
| 루트 `cargo fmt --manifest-path …/Cargo.toml -p taide-locale -- --check` | 0 | 통과 |
| 앱 `cargo test --quiet --lib -- keymap commands shortcut_audit settings problems --test-threads=2 --skip <휴지통 3건>`(마지막 코드, 키 등록·fmt 뒤) | 0 | 184 통과, 실패 0, 1263 제외, 96.88초. 흔들려 재실행한 검사 없음(보조 창 theme preview 시간 초과도 나오지 않음) |
| UI `cargo test --quiet --features native-host,inspection --lib`(키 등록 뒤 locale 의존 확인) | 0 | 599 통과(skip 없이 실행) |

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음, `native/taide-remote-web` 없음), 필터 없는 앱 전체, 휴지통 검사, `tests/terminal-host.rs`(터미널 코드 무변경). `string_audit` 는 `commands` 필터(`domains::commands::string_audit_tests`)에 들어 있어 위 앱 필터 실행에 포함됩니다(새 사용자 문구는 카탈로그 키뿐).

## 10. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 긴 한 줄이 있는 파일을 열고 편집기 본문에 초점을 둔 채 ⌥Z, 다시 ⌥Z | 줄이 화면 폭에서 감겼다 풀림, 설정 화면의 "자동 줄바꿈" 스위치도 따라 바뀜, 본문에 "Ω" 가 들어가지 않음 | 4.1 |
| 터미널에 초점을 두고 ⌥Z(예: zsh 에서) | 줄 바꿈 설정은 그대로, 셸이 ESC z(meta-z)를 받음 | 4.1 |
| 명령 팔레트(⇧⌘P) 입력칸에서 ⌥Z | 입력칸에 "Ω" 가 들어감, 줄 바꿈 설정 그대로 | 4.1 |
| 프로젝트 두 개를 나란히 연 상태에서 왼쪽 slot 에 초점, ⇧⌘M, 다시 ⇧⌘M, 이어 ⌘J 두 번 | 왼쪽 slot 의 Problems 패널만 열렸다 닫힘(오른쪽 그대로), 상태바 Problems 버튼의 선택 표시가 함께 바뀜 | 4.2 |
| 오른쪽 slot 을 눌러 초점을 옮기고 ⌘J, 이어 상태바 Problems 버튼 클릭 | 오른쪽 slot 패널이 열리고 버튼 클릭으로 닫힘 | 4.2 |
| 프로젝트가 없는 Welcome 화면에서 ⇧⌘M·⌘J | 아무 일 없음, 안내 toast 없음 | 4.2 |
| 탭을 새 창으로 옮긴 보조 창 편집기에서 ⇧⌘M·⌘J, ⌥Z | 문제 패널은 무동작(메인 창 패널도 그대로), ⌥Z 는 줄 바꿈 설정을 뒤집음 | 4.2, 4.1 |
| 키 바인딩 편집기(⌘K ⌘S)에서 "View: Toggle Word Wrap"(⌥Z), "View: Toggle Problems panel"(⇧⌘M), "View: Toggle Panel"(⌘J) 행을 찾아 다른 키로 바꾸기, 초기화, 해제 | 새 키로만 동작, 초기화하면 원래 키, 해제하면 키 없음. ⌥Z 를 바꾼 키도 편집기 본문에서만 동작 | 3.3 |
| 한글 입력기를 켠 상태(조합 없이)에서 ⇧⌘M·⌘J, 편집기에서 ⌥Z | 영문 입력기와 같은 결과(⌥Z 는 입력기에 따라 글자가 다를 수 있으나 명령이 처리하면 글자가 들어가지 않아야 함) | audit QA 3.4 물리 키 판정 |
| 명령 팔레트에서 "Toggle Word Wrap", "Toggle Problems", "Toggle Panel" 검색 | 세 행이 보이고 오른쪽 키 배지 ⌥Z·⇧⌘M·⌘J, 실행 결과는 키와 같음 | 3.2 |
| (Windows·Linux) 명령 팔레트를 열고 Ctrl+J, Ctrl+N | 지금 동작: 목록 선택은 움직이지 않고 Problems 패널 토글·untitled 탭 열기가 실행됨. 6.3절 결정에 따라 기대가 바뀜 | 6.3 |

## 11. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 비 mac 실제 App | Linux·Windows 에서 Alt+Z·Ctrl+Shift+M·Ctrl+J | 이 환경은 mac. UI 검사는 비 mac 키 판정과 소유자(6.2절 겹침 포함)를 단언 | Linux X11 에서 Alt+Z 의 글자 이벤트 모양, 터미널 Ctrl+J | 비 mac 배포 검증 때 |
| macOS 실제 ⌥ 글자 이벤트 | 실제 키보드 배열(미국 외)에서 ⌥Z | 하네스는 egui-winit 이벤트 모양(`Key{Z, alt}` + `Text("Ω")`)을 흉내냄 | 다른 배열에서 ⌥Z 가 dead key 이면 `Text` 대신 IME 조합 이벤트가 올 수 있음(그때는 삼키지 않음) | 사용자 실기 보고 때 |
| 기존 ⌥ 편집기 명령의 뒤따르는 글자 | 편집기에서 ⌥⇧A(`blockComment`) 등 ⌥ 만 쓰는 monaco 명령 + egui-winit 의 `Text` | 이 묶음의 결정 범위 밖 명령이라 실제 App 검사를 더하지 않음(UI 검사는 ⌥Z 로 같은 `route` 규칙을 단언) | 낮음(전에는 명령 실행 뒤 "Å" 가 들어갔을 것으로 보이며 이번 수정으로 원본처럼 들어가지 않음) | 그 명령들의 실기 보고 때 |
| 보조 창의 편집기 밖 초점 열 | 보조 창 초점을 비운 채 세 키 | fix-desktop-16 QA 9절 부채와 같음(하네스가 보조 창 초점을 비우지 못함) | 낮음(보조 창은 명령 비활성·`when` 규칙이 창과 무관) | 보조 창 단축키 보고 때 |
| 기존 보조 창 도우미 `main_unfocused_step` | 메인 pass `viewports` 가 비어 있음 | fix-desktop-16 QA 9절 부채 그대로. 이 묶음은 전수 검사의 기존 `Scene::step`(메인·보조 viewport 를 채움)만 씀 | 그 도우미로 보조 창 chord 를 단언하면 실제와 다를 수 있음 | 그 도우미를 쓰는 검사를 고칠 때 |

## 12. 바꾼 파일과 사유, 가져다 쓴 검사 도우미

| 파일 | 사유 |
| --- | --- |
| `UI/keymap.rs` | `NATIVE_ADDITIONS` 선언, 검사 전용 `NON_MAC_LABEL_OVERLAPS`, `command_bindings` 조건(3.3), ⌥ 글자 삼키기(4.1) |
| `UI/keymap-defaults.json`, `UI/keybinding-commands.json` | 세 키맵 항목, 세 명령(원본 뒤) |
| `UI/command-registry.rs` | `Run::ToggleEditorWordWrap`·`Run::ToggleProblems`, `execution`·`enablement`, 검사 |
| `UI/intents/settings.rs`, `UI/intents/editor.rs` | `ToggleEditorWordWrap`, `ToggleProblems { slot }` |
| `UI/keymap-tests.rs`, `UI/keymap-audit-tests.rs`, `UI/keybinding-catalog.rs`, `UI/keybinding-search.rs` | 3.2·5.1 |
| `APP/shell_keymap.rs` | `Run` → intent, 검사 키(5.1) |
| `APP/domains/settings.rs`, `APP/domains/editor.rs` | intent 처리기 |
| `APP/command-dispatch.rs` | 검사(목록·intent 단언) |
| `APP/application-shortcut-audit-tests.rs` | 기대표 세 행, `Probe` 의 줄 바꿈·문제 패널, ⌥ 글자 이벤트(`OPTION_TEXT`), 새 검사 모듈 선언, 검사 키(5.1) |
| `APP/application-view-toggle-shortcut-tests.rs`(새 파일, 전수 검사 모듈의 자식) | 실제 App 검사 6건 |
| `APP/application-commands-tests.rs` | 검사 키 한 상수·한 줄(5.1) |
| `crates/taide-locale/resources/locales/{en,ko,ja}.json` | 새 키 2개(4.3) |
| `crates/taide-locale/src/service.rs` | `MESSAGE_NAMESPACES` 의 `keymap` 에 같은 두 키 등록(카탈로그 검사가 요구, 4.3) |

가져다 쓴 검사 도우미(서명이 바뀌면 새 검사도 고쳐야 함): 전수 검사 모듈의 `Scene`·`launch_scene`·`prepare`·`strokes`·`key_events`·`command`·`option_text`·`launch_without_projects`·`step_until`·`Probe`, `application/project_rail_tests` 의 `Fixture`·`isolated_state`·`insert_project`·`project_ref`·`launch`·`step`·`click_label`(그 `step` 은 fix-desktop-11 목록 파일 `application-inlay-hints-tests.rs` 의 `paint` 를 씀, 전수 검사가 이미 같은 경로를 씀). fix-desktop-11 목록 파일은 읽기만 했습니다(`application-settings-editor-display-tests.rs` 의 줄 바꿈 표시 판정 방식을 새 파일에 따로 구현).

## 13. 리뷰 반영 (2026-12-17)

lane 전체(네 묶음) 리뷰의 차단 1건, 과대 판정 3건, 비차단 11건을 실제 코드로 확인했습니다. 이 절이 이번 수정의 기록 원본이고, 묶음별 문서(files 13절, navigation 14절, windows-tabs 3.3절)는 자기 항목만 적습니다. GUI·비 mac 실행은 하지 않았습니다.

### 13.1 판정 표

| 리뷰 항목 | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| 차단: 다른 OS 에서 `view.togglePanel` Ctrl+J·`file.newUntitled` Ctrl+N 이 명령 목록 `UI/ui-command-list.rs` `navigation` 의 cmdk vim 키(⌃J·⌃N 다음)와 겹치고, 소유자 검사가 그 키를 보지 않아 QA 가 "소유자 없음" 으로 적었음 | 맞음. 처음 쓴 단언("추가분은 목록 키를 가리지 않음")이 실패해 확인(13.2). 앱 창 키맵이 `show_overlays` 보다 먼저 도는 순서는 원본 capture 리스너와 같음(6.3절) | 키 표·우선순위는 바꾸지 않음(메인 결정, 공통 규칙 4). `UI/keymap-audit-tests.rs`(새 검사, 표 `NON_MAC_LIST_KEY_OVERLAPS`, 도우미 `command_list_step`), 이 문서 1·6.1·6.3·7절, files QA 1·5·7·7.1·13절, 기능표 commands-ui-107·108, `16-remaining-commands-ui.md` 갱신 한 줄 | UI `keymap::audit_tests::추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다` |
| 과대: registry-view 6.1·files 7절의 "Ctrl+N·Ctrl+J 비 mac 소유자 없음" | 맞음 | 위와 같은 문서 고침 | 위와 같음 |
| 과대: 기능표 commands-ui-115 `complete` 가 모든 기록 경로를 검사한 것처럼 읽힘 | 맞음 | 기능표 115 를 partial 로, 실제 App 검사 경로와 코드 대조만 한 경로를 나눠 적음. navigation QA 1·14절 | 없음(문서) |
| 과대: commands-ui-105·108 `complete` 와 "ok" 표현이 mac 에서만 성립 | 맞음 | 105 는 complete 유지(명령 실행 경로와 키 판정을 자동 검사가 모두 단언, 공통 규칙 8)하되 행에 검사 범위(mac 실제 App, 비 mac 은 UI 키 판정까지, 미국 외 배열 한계)를 적음. 108 은 차단 항목의 사용자 결정 때문에 partial(06·30 문서의 미결 결정 처리와 같은 규칙) | 없음(문서) |
| 비차단: Windows AltGr 과 `file.saveAll` Ctrl+Alt+S | 확인 불가(비 mac 실행 없음), 코드상 가능성은 맞음 | files QA 7·13.1·13.3절, 기능표 110 남은 것 | 없음(테스트 부채, 사용자 결정) |
| 비차단: 미국 외 배열의 ⌥Z(예: 폴란드어 Pro ż)가 글자 대신 줄 바꿈 토글 | 맞음(코드: `claimed_text` 가 처리한 ⌥ 키 뒤 글자를 내용과 상관없이 삼킴, 4.1절) | 7절 표, 13.5 테스트 부채, 기능표 105 | 없음(메인 채택 키, 사용자 알림) |
| 비차단: 이력의 열기 오류 항목에서 뒤로가 멈춤 | 맞음(동작 설명) | navigation QA 14.1 | 없음 |
| 비차단: 루트 필드 규칙과 다름 | 맞음 | navigation QA 14.2(편집기 예외와 `reveals` 옆 자리) | 없음 |
| 비차단: `Intent::ToggleEditorWordWrap` 이 UI 스레드에서 지금 값을 읽어 뒤집은 값을 보냄 | 맞음(가설적 경쟁) | 13.4 | 없음 |
| 비차단: `REBOUND_OPEN_FOLDER` 가 지금 `view.togglePanel` 기본 키인 ⌘J 로 재지정 | 맞음(항목 순서 덕에만 통과) | `APP/application-shortcut-audit-tests.rs` 상수 ⌘J → ⌘Y, 검사의 누르는 키 J → Y(5.1절의 다른 검사와 같은 빈 키, 앱 키맵·편집기 없음) | 앱 `shortcut_audit_tests::실제_app은_재지정한_폴더_열기_키로만_폴더_고르기를_요청하고_키바인딩_편집기에_추가한_행을_보인다` |
| 비차단: 다른 이름으로 저장이 ⌘S 의 목적지 read-only 검사를 하지 않음 | 결함 아님(원본 `saveFile` 과 같음) | files QA 13.2 | 없음 |
| 비차단: commands-ui-115 의 실제 App 검사 없는 기록 경로 | 맞음 | 위 과대 항목과 같은 반영 | 없음 |
| 비차단: `TabMarks` 가 남기는 탭 id | 이미 navigation QA 10절 | 변경 없음 | 없음 |
| 비차단: 메인 창 ⇧⌘W 는 확인 대화상자 없이 앱 종료 | 맞음, 원본과 같음 | windows-tabs QA 3.3절(원본 `handle_close_requested` 대조), 사용자 알림 | 없음 |
| 비차단: 금지 편집 없음 | 확인 | 이번 수정도 Cargo 파일·`src/`·`src-tauri`·fix-desktop-11 목록 파일 무변경, 새 비문서 주석·`#[allow]`·`#[ignore]`·sleep 없음(`git status` 의 파일 목록이 수정 전과 같음) | 없음 |

### 13.2 실패 검사 → 통과 기록

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `keymap::audit_tests::추가한_단축키가_앱_키로_가리는_명령_목록_키는_다른_os의_ctrl_n과_ctrl_j_다음_키뿐이다` 첫 판(QA 의 처음 주장 "추가분이 가리는 목록 키 없음" 을 그대로 단언) | `panicked at src/keymap-audit-tests.rs:813:9: assertion left == right failed: mac=false left: [("view.togglePanel", Next), ("file.newUntitled", Next)] right: []`. 같은 실행에서 mac 은 통과(없음), `tab.togglePin` 의 Ctrl+K 는 원본 chord 첫 키라 chord 갈래의 단언을 통과(실패 줄이 고리 뒤의 마지막 단언) | 겹침을 표 `NON_MAC_LIST_KEY_OVERLAPS` 로 정확히 고정한 뒤 통과(UI 필터 129건 통과) |

검사가 단언하는 것: (가) 모든 추가 기본 키(비 mac 은 `is_mac_only` 제외)의 첫 단계를 그 플랫폼 수식으로 만든 egui 키 이벤트가 `ui_command_list::navigation` 에 걸리는지, (나) 걸리는 단일 키는 정확히 표와 같고(mac 은 없음) 그 키가 포커스 없음(목록이 열린 상태의 범위)에서 그 앱 명령으로 실행됨(`platform_outcome` = `Runs(id)`), (다) chord 의 첫 키가 걸리면 원본 키맵(추가분 제외)에 같은 첫 키의 chord 가 이미 있음(새로 가리는 키가 아님). 앱 키맵이 목록보다 먼저 받는 순서 자체는 mac 전수 검사 팔레트 열이 실제 App 경로로 단언합니다(⌘N 이 팔레트가 열린 채 untitled 를 엶).

제품 코드는 고치지 않았습니다(겹침은 사용자 결정, 6.3절). `REBOUND_OPEN_FOLDER` 는 검사 자료의 낡은 키라 고치기 전 실패가 없습니다(항목 순서상 `open-folder` 가 `view.togglePanel` 보다 앞이라 통과하던 것).

### 13.3 고치기 전후 통과 수와 검증 명령

모든 cargo 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19` 를 붙였습니다. `…` 는 worktree 입니다.

| 범위 | 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1194 통과, 실패 0(lib 602) | 38 바이너리 1195 통과, 실패 0(lib 603, +1 새 검사) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- keymap commands shortcut_audit navigation open_and_go auxiliary tab --test-threads=2 --skip <휴지통 3건>` | 203 통과, 실패 0, 1285 제외, 184.20초 | 203 통과, 실패 0, 1285 제외, 106.62초(바꾼 폴더 열기 재지정 검사 포함). 흔들려 재실행한 검사 없음 |

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --lib -- 추가한_단축키가_앱_키로_가리는_명령_목록_키는`(첫 판) | 101 | 1 실패(13.2) |
| UI `cargo test --quiet --features native-host,inspection --lib -- keymap keybinding command_registry command_palette ui_command_list`(표 고정 뒤) | 0 | 129 통과 |
| UI `cargo fmt -- --check` | 1 → 0 | 첫 확인에서 새 도우미 서명 줄바꿈 차이 1건, 손으로 맞춘 뒤 통과 |
| 앱 `cargo fmt -- --check` | 0 | 통과 |
| UI 전체(위 표) | 0 | 1195 통과 |
| 앱 lib 필터(위 표) | 0 | 203 통과 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | vendored egui 기존 deprecated 경고 1건뿐 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets` | 0 | vendored eframe·egui·wry 기존 경고뿐 |

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), 앱 clippy(앱 변경은 검사 파일의 문자열 상수와 키 하나), `-p taide-locale`(이번 수정에서 locale 무변경), remote-web wasm check(원격 삭제로 해당 없음), 필터 없는 앱 전체, 휴지통 검사, `tests/explorer-delete.rs`, 비 mac 실행, GUI.

### 13.4 줄 바꿈 토글의 값 읽기

- 코드: `APP/domains/settings.rs` `Intent::ToggleEditorWordWrap` 은 UI 스레드에서 `!settings.read().editor_word_wrap` 을 계산해 설정 화면 스위치와 같은 `UpdateSettings(Code(Switch(EditorWordWrap, v)))` 를 보냅니다. 미니맵 토글(`Command::ToggleEditorMinimap`)은 직렬 host 작업자 안에서 뒤집습니다.
- 위험: 작업자가 앞 변경을 반영하기 전에 진짜 키 누름이 두 번 오면 둘 다 같은 값을 보내 한 번만 바뀐 것처럼 됩니다. 키 반복은 키맵이 무시하므로(`UI/keymap.rs` 974 `event.repeat` 는 ignorable) 사람이 같은 키를 작업자 왕복(밀리초 단위)보다 빨리 두 번 눌러야 합니다.
- 판정: 가설적 경쟁이고, 메인 채택 결정("설정 화면 스위치와 같은 명령")과 기존 `Intent::ChangeEditorFontSize`(지금 값을 읽어 보냄)와 같은 자리입니다. 바꾸지 않았고 테스트 부채에 둡니다.

### 13.5 테스트 부채 추가

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 다른 OS 의 명령 목록 Ctrl+J·Ctrl+N | Windows·Linux 에서 팔레트·quick-open·git 브랜치·프로젝트 표시·설정 선택기를 열고 Ctrl+J·Ctrl+N | 이 환경은 mac. UI 검사가 키 판정·앱 키 실행을, mac 전수 검사 팔레트 열이 키맵 순서를 단언 | 사용자 결정(6.3) 전까지 목록의 ⌃J·⌃N 다음 키가 동작하지 않고 패널 토글·새 파일이 실행됨 | 6.3 결정 뒤, 비 mac 배포 검증 때 |
| 미국 외 배열의 ⌥Z | macOS 폴란드어 Pro 등 ⌥Z 가 글자인 배열에서 편집기에 ⌥Z | 실제 키보드 배열을 하네스가 만들지 않음 | 그 글자를 ⌥Z 로 넣을 수 없음(줄 바꿈이 바뀜). 재지정·해제로 피함 | 사용자 결정·실기 보고 때 |
| 줄 바꿈 토글 두 번 빠른 누름 | 작업자 왕복 안에 ⌥Z 두 번 | 13.4(가설적) | 한 번만 바뀐 것처럼 보임 | 보고가 있을 때 |
