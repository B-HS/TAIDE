# 2026-12-16 native lane fix-desktop-19 3/4: windows-tabs

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19`(브랜치 `lane/fix-desktop-19`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`. 시작 시 앞 두 묶음(registry-view, files)의 미커밋 변경 25개 파일과 새 파일 4개가 있었고 그대로 두고 이어서 작업했습니다.
- 대상: k19-new-window, k19-close-window, k19-toggle-full-screen, k19-toggle-pin
- 정본 결정: `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`(메인 채택 표의 동작·이유는 그대로 구현)
- 출발 구조: registry-view QA 3.2절(`NATIVE_ADDITIONS` 한 곳 선언, 등록부 꼬리, 전수 검사 기대표), files QA 3절
- GUI·실제 창·실제 OS 메뉴는 실행하지 않았습니다. 창 닫기·전체 화면은 egui viewport 명령 관찰과, egui-winit 이 그 명령을 받아 하는 일(2절)을 하네스에서 같은 모양으로 되돌려 주는 방식으로 검사했습니다.

`APP` = `native/taide-native-app/src`, `UI` = `native/taide-native-ui/src`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| k19-new-window | fixed | `UI/keymap.rs`(`NATIVE_ADDITIONS` 항목, `AddedCommand::Original`), `UI/keymap-defaults.json` | 앱 `window_tab_tests::실제_app_shift_cmd_n은_편집기의_활성_탭을_새_보조_창으로_옮기고_탐색기_포커스에서는_새_폴더_입력을_시작한다`, `…명령_팔레트는_창과_탭_네_명령_행에_기본_키_배지를_보인다`, 전수 검사 5건(`MovesToNewWindow`, 53행), UI `keymap::audit_tests::추가한_단축키는_…`, `…창과_탭_네_기본_키는_원본_표기_규칙대로_보이고_전체_화면만_mac_밖에서_키가_없다`, `command_registry::tests::창과_탭_고정_세_명령과_새_창_명령은_…` |
| k19-close-window | fixed | 위 자료 파일들, `UI/keybinding-commands.json`, `UI/command-registry.rs`(`Run::CloseWindow`), `UI/intents/commands.rs`(`CloseWindow`), `APP/shell_keymap.rs`, `APP/domains/commands.rs` | 앱 `window_tab_tests::실제_app_shift_cmd_w는_메인_창에_닫기_요청을_한번_보내_닫기_버튼과_같은_종료_흐름을_타고_cmd_w는_탭만_닫는다`, `…보조_창_포커스의_shift_cmd_w는_그_보조_창에만_닫기_요청을_보내_그_창만_닫고_메인_창은_그대로다`, 전수 검사 5건(`ClosesWindow`), `command_dispatch::tests` 2건 |
| k19-toggle-full-screen | partial(mac 의 실제 ⌃⌘F 는 앱 메뉴의 표준 항목이 받음. 키 바인딩 편집기에서 바꾸거나 해제해도 메뉴의 ⌃⌘F 는 남음, 4절 사용자 결정) | 위 자료 파일들(`Run::ToggleFullScreen`, `Intent::ToggleFullScreen`), `APP/zen.rs`(`Fullscreen::reconcile`), `UI/keymap.rs`(`is_mac_only`, `Keymap::has_platform_key`), `UI/keybinding-catalog.rs`(`platform_binding`) | 앱 `window_tab_tests::실제_app_ctrl_cmd_f는_전체_화면을_켜고_끄며_zen_전에_켠_전체_화면은_zen을_나와도_남고_zen_안에서_끈_결과는_초록_버튼과_같다`, `…은_메뉴가_받은_ctrl_cmd_f의_키_놓기만_오면_전체_화면을_다시_바꾸지_않고_메뉴_가속키는_추가한_다른_키와_겹치지_않는다`, 전수 검사 5건(`EntersFullScreen`), UI 추가 검사(다른 OS 기본 키 없음) |
| k19-toggle-pin | partial(mac 동작 완료. 다른 OS 키 바인딩 편집기의 Ctrl+K 라벨 충돌 표시, registry-view QA 6.2절과 같은 사용자 결정) | 위 자료 파일들(`Run::TogglePinTab`), `APP/shell_keymap.rs`(`ShellMutation::PinTab`), `UI/keymap.rs`(`NATIVE_EDITOR_GROUPS`, `is_editor_group`) | 앱 `window_tab_tests::실제_app_cmd_k_shift_enter는_활성_탭을_메뉴의_고정처럼_고정_자리로_옮기고_다시_누르면_해제하며_빈_pane에서는_아무것도_하지_않는다`, 전수 검사 5건(`TogglesPin`, 터미널 열 무동작), UI `keymap::audit_tests::탭_고정_chord는_다른_cmd_k_chord와_같은_대기_표시를_보이고_편집기에서도_실행되며_터미널에서는_cmd_k를_넘긴다`, `키바인딩_편집기의_모든_기본_키는_포커스별로_원본_우선순위대로_실행된다` |

명령 id 는 결정 표의 제안을 그대로 확정했습니다. 등록부 관례: `window.*` 는 `window.reload` 와 같은 분류 `keymap.category.window`("Window: …"), `tab.*` 는 `tab.moveToNewWindow` 와 같은 분류 `keymap.category.tab`("Tab: …"). 세 새 명령은 모두 `keymapId` 가 없고 같은 id 의 키맵 항목이 기본 키입니다(fix-desktop-15 의 `settings.open` 방식). 새 창은 새 명령을 만들지 않고 원본 명령 `tab.moveToNewWindow` 에 기본 키만 줬습니다(`AddedCommand::Original`).

## 2. 원본·라이브러리 근거

- 원본 키맵 `src/shared/lib/keymap/keymap.ts` 97-243 `APP_KEYMAP` 41개에 ⇧⌘N·⇧⌘W·⌃⌘F·⌘K ⇧Enter 가 없습니다. 원본에 없는 추가이고 근거는 2026-12-16 사용자 지시와 메인 채택 표입니다.
- 키 표기: 원본 `keymap.ts` 468-491 `formatKeymapStage`(화살표만 기호, Enter 등 나머지 여러 글자 키는 대문자 그대로, chord 는 공백으로 이음). 그래서 탭 고정은 "⌘K ⇧ENTER"(다른 OS "Ctrl+K Shift+ENTER")로 보입니다.
- 원본 앱 메뉴 `src-tauri/src/domain/window/commands.rs` 155-160: Window 메뉴에 `PredefinedMenuItem::fullscreen`. native `APP/app-menu.rs` 253-262 와 `APP/app-menu-bar.rs` 104 가 같은 항목을 둡니다.
- muda 0.21.0(`Cargo.lock` 고정, 소스 `~/development/rust/cargo/registry/src/index.crates.io-…/muda-0.21.0`): `src/items/predefined.rs` 666-670 macOS 의 `Fullscreen` 가속키 = `Modifiers::META | Modifiers::CONTROL` + `KeyF`(⌃⌘F), `src/platform_impl/macos/mod.rs` 968 동작 = `toggleFullScreen:`(키 창에 보냄). 같은 파일 654·671-675 로 메뉴의 다른 가속키는 Minimize ⌘M, Hide ⌘H, Hide Others ⌥⌘H 이고 앱 메뉴의 Quit 은 ⌘Q(`APP/app-menu-bar.rs` 110). Edit 메뉴 항목은 가속키 없는 사용자 항목입니다.
- winit 0.30.13 `src/platform_impl/macos/app.rs` 22-51: ⌘ 가 눌린 keyUp 만 키 창으로 다시 보내고, keyDown 은 AppKit 원래 경로(메뉴 key equivalent 먼저)로 갑니다. winit 의 macOS view 는 `performKeyEquivalent:` 를 구현하지 않습니다(`src/platform_impl/macos` 에서 검색 0건). 그래서 메뉴가 ⌃⌘F 를 처리하면 앱에는 키 놓기만 옵니다.
- egui-winit 0.36.2 `src/lib.rs` 1744-1746: `ViewportCommand::Close` 를 받으면 그 viewport 의 `info.events` 에 `ViewportEvent::Close` 를 넣어 다음 프레임의 `close_requested()` 가 참이 됩니다(창의 닫기 버튼이 만드는 것과 같은 입력). 1852-1854: `Fullscreen(v)` 는 `window.set_fullscreen(Borderless)`.
- 창 닫기 처리: 메인 `APP/application.rs` 1226-1235(`close_requested` → `CancelClose` + `close()`), `close()` 957-1019(대화상자 없이 초안을 남기는 종료 절차). 보조 창 `APP/domains/shell.rs` 1724-1735(`close_requested` → `close_auxiliary_window`).
- Zen 전체 화면: 원본 `src/widgets/app-shell/use-window-chrome.ts` 37-39·76-97(`zen && zenFullscreen` 이 바뀔 때만 `setWindowFullscreen(desired)`, 부팅 첫 렌더에 사용자가 직접 켠 전체 화면을 끄지 않으려고 ref 를 둔다는 주석). native `APP/zen.rs` `Fullscreen` 가 같은 전이 규칙.
- 편집기 포커스의 ⌘K chord: 원본 `src/shared/lib/monaco/monaco-group-shortcut-actions.ts` 16-27 은 pane 명령 chord 7개(`focus-group-*`, `move-tab-to-group-*`, `close-all-tabs`)만 Monaco 동작으로 등록해 편집기 안에서도 실행되고, Zen·키 바인딩 편집기 chord 는 Monaco 가 ⌘K 를 먼저 받아 편집기 안에서 실행되지 않습니다(native 전수 검사 `toggle-zen-mode` 편집기 열 = 무동작과 같음).
- 탭 고정: 탭 메뉴 Pin·Unpin(`UI/shell.rs` 2947-2953)과 고정 탭의 닫기 버튼(2463-2468)이 `ShellMutation::PinTab { tab, pinned }` → `taide_layout::service::pin_tab`(`crates/taide-layout/src/service.rs` 794-811, 고정 탭을 앞으로 안정 정렬).

## 3. 구현

### 3.1 구조에 더한 방법

registry-view QA 3.2절 구조 그대로입니다.

- `UI/keymap.rs` `NATIVE_ADDITIONS` 8 → 12개: `tab.moveToNewWindow`(Original), `window.close`, `window.toggleFullScreen`, `tab.togglePin`(Appended). `keymap-defaults.json` 끝에 같은 순서로 네 항목(49 → 53개), `keybinding-commands.json` 끝에 세 명령(218 → 221개).
- `NativeAddition` 에 `is_mac_only`(영어 doc 주석) 를 더했습니다. 4절의 다른 OS 처리에 씁니다. 나머지 11개는 `false`.
- `UI/command-registry.rs` `execution()`: `"window.close" => Run::CloseWindow`, `"window.toggleFullScreen" => Run::ToggleFullScreen`, `"tab.togglePin" => Run::TogglePinTab`(native-host). 활성은 모두 `Enablement::Always`(메인·보조 창, 프로젝트 유무와 상관없이. 실제 대상이 없으면 무동작).
- 원본 대조 검사(등록부 212개, 키맵 41개, 키 바인딩 편집기 fixture, 검색 fixture)는 원본 부분을 그대로 비교하고 추가분은 선언에서 만든 기대값으로 비교합니다. 키 바인딩 편집기 fixture 검사의 `added_row` 는 chord 를 담도록, 기대 미지정 목록은 다른 OS 에서 키가 없는 추가 행을 행 순서대로 끼우도록 넓혔습니다(5.1절).

### 3.2 k19-new-window (⇧⌘N, 기존 명령)

- 키맵 항목 `{"id":"tab.moveToNewWindow","key":"n","mods":["mod","shift"]}`. 키 → `Dispatch("tab.moveToNewWindow")` → `command_dispatch::accepts` → 기존 `Run::MoveFocusedTab(WindowMove::NewWindow)` → `ShellIntent::MoveTabToWindow { tab: 활성 탭, target: NewAuxiliary }`(팔레트 실행과 같은 경로, 새 코드 없음).
- 탐색기 트리에 초점이 있으면 `UI/explorer.rs` 2045-2070 `key_press` 가 UI 패스에서 ⇧⌘N(새 폴더)을 먼저 소비해 앱 키맵에 오지 않습니다(코드 변경 없음, 검사로 확인).
- 보조 창: 그 창의 포커스된 pane 활성 탭을 또 하나의 새 보조 창으로 옮깁니다(팔레트 실행과 같음, 전수 검사 보조 창 열).
- 활성 탭이 없으면 `shell_keymap::intent` 가 `None`(팔레트와 같은 무동작). 터미널 탭이 활성이면 터미널 탭이 옮겨집니다(팔레트와 같음).

### 3.3 k19-close-window (⇧⌘W)

- `Run::CloseWindow` → `ShellIntent::Commands(Intent::CloseWindow)` → `APP/domains/commands.rs` `apply_commands_intent` 가 `context.send_viewport_cmd(ViewportCommand::Close)`. 의도는 그 창의 패스에서 처리되므로 `context` 는 키가 눌린 창(팔레트면 팔레트가 떠 있는 창)입니다(`window.reload` 의 `reload_window` 와 같은 자리).
- 닫기 처리를 새로 만들지 않았습니다. egui-winit 이 `Close` 를 그 viewport 의 `ViewportEvent::Close` 로 바꾸고(2절), 다음 프레임에 기존 `close_requested` 처리(메인: `CancelClose` + 종료 절차, 보조 창: `close_auxiliary_window`)가 돕니다.
- 문서와 실제 코드의 차이: 묶음 지시는 "저장하지 않은 변경이 있으면 닫기 대화상자"라고 적었지만 native 메인 창 닫기(`close()`)에는 대화상자가 없고 저장하지 않은 파일을 hot-exit 초안으로 남긴 채 종료합니다. 실제 코드를 따랐고 검사는 이 흐름(초안 남음)을 단언합니다.
- ⌘W(`close-tab`)는 그대로입니다. 메뉴에도 ⌘W 를 가진 표준 항목(`CloseWindow`)이 없습니다.
- 원본 대조(2026-12-17 리뷰 반영): 원본 메인 창 닫기도 확인 대화상자 없이 모든 창의 hot-exit flush 를 기다린 뒤 앱을 끝냅니다(`src-tauri/src/domain/window/commands.rs` 273-289 `handle_close_requested` 의 `prevent_close` 와 flush handshake, 그 뒤 `AppHandle::exit`). 결정 표의 "main 은 종료 확인" 은 이 종료 절차(flush 확인)로 읽었습니다. 메인 창에서 ⇧⌘W 를 누르면 창의 닫기 버튼처럼 앱 전체가 대화상자 없이 끝나고 저장하지 않은 파일은 초안으로 남는다는 점은 결정 표 문구와 달리 읽힐 수 있어 사용자 알림 항목으로 둡니다.

### 3.4 k19-toggle-full-screen (⌃⌘F, mac 전용 기본 키)

- `Run::ToggleFullScreen` → `Intent::ToggleFullScreen` → 그 창의 `ViewportInfo::fullscreen` 을 읽어 `ViewportCommand::Fullscreen(!지금)`. 상태는 앱이 따로 들지 않고 창이 알려 주는 값을 씁니다(OS 초록 버튼이나 메뉴로 바뀐 상태도 그대로 반영).
- Zen 연동(`APP/zen.rs` `Fullscreen::reconcile`): Zen 이 전체 화면을 켜는 전이에서 그때 창이 이미 전체 화면이었는지 기억하고, 그랬으면 Zen 을 나올 때 `Fullscreen(false)` 를 보내지 않습니다(Zen 이 켠 전체 화면만 Zen 이 끔). 나머지 전이 규칙(설정 `zenFullscreen` 과 Zen 이 바뀔 때만 보냄, 부팅 첫 프레임 무명령)은 그대로입니다. 결과:
  - Zen 전에 명령으로 켠 전체 화면은 Zen 을 나와도 남습니다.
  - Zen 안에서 명령으로 끈 뒤 Zen 을 나오면 Zen 은 기존 규칙대로 `Fullscreen(false)` 를 보내고 창은 창 모드입니다. OS 초록 버튼으로 같은 일을 한 경우와 명령 순서·최종 상태가 같습니다(검사).
- 메뉴와 앱 키맵이 같은 키를 받는지(4절): mac 에서는 앱 메뉴의 표준 항목이 받고 앱 키맵은 받지 않습니다.

### 3.5 k19-toggle-pin (⌘K ⇧Enter, `!terminalFocus`)

- 키맵 항목 `{"id":"tab.togglePin","key":"k","mods":["mod"],"chord":{"key":"Enter","mods":["shift"]},"when":"!terminalFocus"}`.
- `Run::TogglePinTab` → `shell_keymap::intent` 마지막 match(활성 탭이 있을 때만)에서 `ShellIntent::Mutate(ShellMutation::PinTab { tab: 활성 탭, pinned: !tab.pinned })`. 탭 메뉴의 Pin·Unpin 과 같은 변이·같은 처리기(`pin_tab` 이 고정 탭을 앞으로 정렬). 활성 탭이 없으면 `None`.
- 편집기 포커스: 원본은 pane 명령 chord 만 Monaco 동작으로 등록해 편집기 안에서도 실행합니다(2절). 탭 고정은 포커스된 pane 의 활성 탭에 하는 pane 명령이라 같은 무리에 넣었습니다: `UI/keymap.rs` `NATIVE_EDITOR_GROUPS = ["tab.togglePin"]` 과 `is_editor_group`(원본 7개 `EDITOR_GROUPS` 는 그대로 두어 앱 `keymap::tests` 의 7개 단언이 원본 대조로 남음). 그래서 편집기 안에서도 ⌘K ⇧Enter 가 고정을 켜고 끕니다(VS Code 의 Pin Editor 와 같음).
- 터미널 포커스: `when: !terminalFocus` 라 ⌘K 가 키맵 후보가 되지 않고 터미널로 갑니다(지우기, 기존 동작). chord 대기 표시는 다른 ⌘K chord 와 같은 "⌘K"(검사).

## 4. 전체 화면 메뉴 가속키 확인 결과와 판정

- 확인: muda 0.21.0 의 `PredefinedMenuItem::fullscreen` 은 macOS 에서 ⌃⌘F 가속키를 이미 갖습니다(2절 파일·줄). Windows·Linux 에는 가속키가 없고, native 는 메뉴 막대를 macOS 에만 설치합니다(`menu.init_for_nsapp()`).
- 누가 받나: macOS 에서는 앱 메뉴의 표준 항목이 받습니다. AppKit 이 ⌘ 가 든 keyDown 을 메뉴 key equivalent 로 먼저 처리하고(winit view 는 `performKeyEquivalent:` 를 구현하지 않음), 처리된 키는 앱에 키 놓기만 옵니다(winit 의 keyUp 전달). 앱 키맵은 눌림(`pressed: true`)에만 반응하므로 같은 키 입력에 앱 키맵이 다시 실행되지 않습니다. 이것을 검사 `…메뉴가_받은_ctrl_cmd_f의_키_놓기만_오면_…` 가 실제 App 경로로 단언합니다(키 놓기만 넣으면 `Fullscreen` 명령 0개). 메뉴 쪽은 원본(Tauri) 과 같은 표준 항목이라 바꾸지 않았습니다. 앱 키맵 항목 ⌃⌘F 는 키 바인딩 편집기·팔레트의 행과 배지, 재지정 키의 실행 경로입니다.
- 키를 바꾸거나 해제하면: 어긋납니다. 키 바인딩 편집기에서 다른 키(예: F11)로 바꾸면 그 키는 앱 키맵으로 실행되지만 메뉴의 ⌃⌘F 도 계속 전체 화면을 바꿉니다. 해제해도 ⌃⌘F 는 메뉴로 동작합니다. 초기화는 일치합니다. macOS 표준 메뉴 키(⌘M, ⌘H 등)가 키 바인딩 편집기 밖에 있는 것과 같은 성격입니다. 고치려면 표준 항목을 키맵을 따르는 사용자 항목으로 바꿔야 하는데(OS 가 붙이는 "Enter/Exit Full Screen" 제목과 메뉴의 ⌃⌘F 표시를 잃음, AppKit 이 자동 항목을 다시 넣는지도 실기로만 확인 가능) 원본 메뉴와 달라지므로 구현하지 않고 사용자 결정으로 남깁니다.
- 다른 OS: ⌘→Ctrl 치환 결과 Ctrl+F 가 `find` 와 겹칩니다. 키맵 형식(`keymap-defaults.json` 항목은 키 하나)은 OS 별 기본 키를 담지 못하므로 형식을 넓히지 않고 다른 OS 에서는 기본 키 없이 둡니다. 구현은 선언 `NativeAddition::is_mac_only` 를 키맵 판정(`Keymap::has_platform_key`: mac 이거나, 사용자가 다시 지정했거나, mac 전용이 아니면 그 항목을 씀)과 키 바인딩 편집기 행(`keybinding-catalog.rs` `platform_binding`: mac 이 아니면 빈 키)에 적용한 것뿐이고 JSON 형식은 그대로입니다. 그래서 다른 OS 에서 Ctrl+F 는 여전히 찾기이고, 키 바인딩 편집기의 "Window: Toggle Full Screen" 행은 미지정으로 보이며 사용자가 지정한 키는 동작합니다(UI 검사가 비 mac 에서 행 미지정·Ctrl+F 가 이 명령이 아님·재지정 키 실행을 단언).

## 5. 실패 검사 → 통과 기록, 기존 검사를 바꾼 이유

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 필터 `keymap keybinding command_registry command_palette`(선언·자료·검사만 더하고 실행 경로 없음) | 114건 중 4건 실패: 등록부 꼬리 세 명령 `"isUnavailable": Bool(true)`, `추가한_단축키는_…` `window.close`(행이 실행 경로 없음), `키바인딩_편집기의_모든_기본_키는_…`, 키 바인딩 편집기 fixture 충돌 표 | `Run` 연결 뒤 2건 남음(아래 두 줄) |
| UI `추가한_단축키는_…`(실행 경로 연결 뒤) | `tab.togglePin mac=false left: ["monaco.deleteAllRight"] right: []`(다른 OS 라벨 겹침, 6절) | 겹침을 `NON_MAC_LABEL_OVERLAPS` 에 명시, 통과 |
| UI `keybinding_catalog은_전체원본행_…`(같은 시점) | `default-non-mac: conflicts`, 이어 `scope-and-shared-prefix: conflicts`, `non-mac-control-space-and-chord-gate-removal: conflicts`(세 번 실행으로 하나씩 드러남) | 6절 표 `ADDED_CONFLICTS` 세 항목, 통과 |
| UI 필터 전체(마지막) | — | 117건 통과(새 검사 3건 포함) |

앱 실제 App 검사(`window_tab_tests` 7건)와 Zen 규칙 수정은 구현을 먼저 넣은 뒤 검사를 썼습니다. 그래서 그 검사들의 수정 전 실패 출력은 없고, 제품 코드를 되돌려 재현하지 않았습니다(04 문서 1.3). 수정 전 상태의 근거: 기준선 실행(177건 통과)에는 네 키가 키맵에 없었고, `APP/zen.rs` 의 옛 `reconcile` 은 Zen 을 나올 때 조건 없이 `Fullscreen(false)` 를 보내 검사의 "Zen 전에 켠 전체 화면이 남음" 단언과 맞지 않는 코드였습니다(옛 코드는 git diff 로 확인 가능).

기존 검사를 바꾼 이유:

| 검사 | 바꾼 것 | 이유 |
| --- | --- | --- |
| UI `keymap::audit_tests::추가한_단축키는_…` | chord 추가 항목(첫 키 + 둘째 키 소유자, 편집기 키맵 chord), mac 전용 기본 키(비 mac 에서 행 미지정·옛 키가 이 명령 아님), 재지정 뒤 `when` 을 재지정 행에서 읽음(원본 규칙: chord 첫 키를 바꾸면 `!terminalFocus` 가 풀림), 판정을 `Keymap::decide` 직접 호출에서 실제 라우팅(`Windows::route`, 편집기 chord 경로 포함)으로 바꿈 | 단언을 약하게 하지 않고 chord·OS 별 키를 다루도록 넓힘. 기존 단일 키 항목의 기대는 그대로 |
| UI `keymap::audit_tests` 도우미 `outcome` | 플랫폼 인자를 받는 `platform_outcome` 으로 일반화(맥 호출은 그대로), 쓰이지 않게 된 `press` 제거 | 비 mac 실제 라우팅 판정에 필요 |
| UI `keymap::audit_tests::expected` | 편집기 열 chord 실행 판정을 `EDITOR_GROUPS` 에서 `is_editor_group` 으로 | 3.5절 |
| UI `keymap::catalog::tests::keybinding_catalog은_…` | `added_row` 가 chord·플랫폼 키를 담음, 기대 미지정 목록에 비 mac 의 `window.toggleFullScreen`, 공유 파서 단언을 `platform_binding` 으로, `ADDED_CONFLICTS` 9 → 12 | 4·6절 |
| UI `command_registry::tests::실행경로는_…` | 제외 팔에 `Run::CloseWindow \| ToggleFullScreen \| TogglePinTab` | 앞 묶음과 같은 처리(새 명령은 별도 검사가 단언) |
| 앱 `command_dispatch::tests` `PROJECTLESS_KEYMAP_ACTIONS` | 20 → 24 | 네 명령은 활성 `Always` 라 프로젝트 없이도 받음(대상이 없으면 무동작) |
| 앱 전수 검사 `Probe`·`Scene` | `windows`(보조 창별 탭), `pinned`(모든 트리의 고정 탭), `window_commands`(창별 `Close`·`Fullscreen` 명령) 를 더하고 `Scene::step` 이 출력의 viewport 명령을 모음 | 새 기대 네 개의 판정. 모든 무동작 행의 비교(`unchanged == before`)에도 이 셋이 들어가 다른 키가 창을 닫거나 전체 화면을 바꾸지 않음을 함께 단언 |
| 앱 `file_command_tests` 의 `tree_focus`·`launch_single_empty_project` | `pub(super)` | 새 자식 모듈이 함께 씀(동작 무변경) |
| 앱 `auxiliary_window_tests::Viewports::close` | `pub(super)` | 보조 창 닫기 검사가 egui-winit 의 `ViewportEvent::Close` 를 그 viewport 에 되돌려 줌. 이 파일은 fix-desktop-11 목록 파일이 아님 |

## 6. 키 소유자 검사 결과

UI `keymap::audit_tests::추가한_단축키는_…`(mac, 비 mac 각각: 앱 키맵 모든 항목, 편집기 키맵 mac·win·linux 항목 — chord 는 둘째 키까지 —, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, macOS 시스템 단축키 8개)와 앱 `…메뉴_가속키는_추가한_다른_키와_겹치지_않는다`(앱 메뉴 가속키: Quit ⌘Q, Minimize ⌘M, Hide ⌘H, Hide Others ⌥⌘H, Full Screen ⌃⌘F). 명령 목록 공용 키(`UI/ui-command-list.rs` `navigation`)는 2026-12-17 리뷰 반영에서 따로 검사했습니다(registry-view QA 6.3·13절). 이 묶음의 Ctrl+Shift+N·Ctrl+Shift+W 는 shift 가 있어 목록 키가 아니고, Ctrl+K 는 아래 표.

| 키 | mac | 비 mac | 코드 대조(고정 키) |
| --- | --- | --- | --- |
| ⇧⌘N / Ctrl+Shift+N | 소유자 없음 | 소유자 없음 | 탐색기 ⇧⌘N(새 폴더)은 결정된 예외이고 탐색기가 먼저 소비(검사). 터미널 고정 키 없음 |
| ⇧⌘W / Ctrl+Shift+W | 소유자 없음 | 소유자 없음 | 앱 ⌘W(`close-tab`)·⌘K ⌘W 와 다른 조합. 메뉴에 ⌘W·⇧⌘W 항목 없음 |
| ⌃⌘F | 앱 메뉴 표준 항목 Full Screen 만(4절, 의도한 받는 쪽) | 기본 키 없음(Ctrl+F 는 `find` 그대로) | 편집기 키맵·위젯에 ⌃⌘F 없음 |
| ⌘K ⇧Enter / Ctrl+K Shift+Enter | 소유자 없음(⌘K 로 시작하는 다른 chord 는 둘째 키가 다름, 편집기 ⌘K chord 에 ⇧Enter 없음) | 키 바인딩 편집기 행 `monaco.deleteAllRight`(원본 mac 라벨 ⌃K 를 Ctrl+K 로 읽음)와 겹침 표시. 실행 키맵에는 소유자 없음. 명령 목록의 cmdk vim 키 ⌃K(이전)와 첫 키가 같지만 원본 ⌘K chord 들이 이미 그 첫 키를 앱 키로 받으므로 새로 가리는 키가 아님(2026-12-17 리뷰 반영, registry-view QA 6.3·13절 검사의 chord 갈래가 단언) | 터미널: `!terminalFocus` 로 ⌘K 가 터미널로 감 |

다른 OS 의 겹침 표시(unresolved, 사용자 결정): `tab.togglePin` 의 Ctrl+K 는 원본 ⌘K chord 8개(`open-keybindings-editor`, `toggle-zen-mode`, 그룹 chord 들)가 원본 fixture `default-non-mac` 에서 이미 `monaco.deleteAllRight` 와 충돌 표시되는 것과 같은 종류입니다. 지시 4번대로 다른 바인딩이나 라벨 해석은 고치지 않고 `NON_MAC_LABEL_OVERLAPS` 와 fixture 표 `ADDED_CONFLICTS`(`default-non-mac`, `non-mac-control-space-and-chord-gate-removal` 의 `tab.togglePin` ↔ `monaco.deleteAllRight`)에 정확히 고정했습니다. 선택지는 registry-view QA 6.2절과 같습니다. mac fixture `scope-and-shared-prefix`(사용자가 `new-terminal` 을 ⌘K 단일 키로 바꾼 상태)에서는 모든 ⌘K chord 가 `new-terminal` 과 충돌 표시되며 `tab.togglePin` 도 같습니다(원본 규칙 그대로, 표에 명시).

## 7. 원본과 다르게 둔 점

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| ⇧⌘N·⇧⌘W·⌃⌘F·⌘K ⇧Enter 기본 키, 세 명령 | 없음 | 있음 | 2026-12-16 사용자 지시, 메인 채택 표 |
| ⌃⌘F 를 받는 쪽 | 메뉴 표준 항목(앱 키맵 행 없음) | mac 은 같은 메뉴 표준 항목, 키 바인딩 편집기·팔레트에 행과 배지가 더해짐 | 4절. 재지정·해제가 메뉴 키와 어긋남(사용자 결정) |
| 다른 OS 의 전체 화면 키 | 없음 | 기본 키 없음(사용자가 지정 가능) | Ctrl+F 가 `find` 와 겹치고 키맵 형식이 OS 별 키를 담지 못함 |
| Zen 을 나올 때 전체 화면 | Zen 이 전체 화면을 켠 전이 뒤에는 나올 때 항상 끔(`use-window-chrome.ts` 94-96) | Zen 진입 때 이미 전체 화면이었으면 나올 때 끄지 않음 | 메인 채택 표 "Zen 모드의 전체 화면 복원과 어긋나지 않게 함"과 묶음 지시 검사. 원본도 사용자가 직접 켠 전체 화면을 끄지 않으려는 의도(같은 파일 84-91 주석) |
| 편집기 안의 ⌘K ⇧Enter | 없음 | 탭 고정 실행 | 3.5절(원본 pane 명령 chord 와 같은 무리) |
| 메인 창 ⇧⌘W 와 저장하지 않은 변경 | (지시문은 닫기 대화상자를 가정) | 닫기 버튼과 같은 hot-exit 종료(대화상자 없음, 초안 남음) | 실제 코드 `close()` 를 따름(3.3절) |
| 다른 OS 키 | 없음 | Ctrl+Shift+N, Ctrl+Shift+W, Ctrl+K Shift+Enter | ⌘→Ctrl 치환. Linux·Windows 터미널의 Ctrl+Shift+N·Ctrl+Shift+W 는 `when` 없는 앱 키가 먼저 받음(quick-open 과 같은 규칙) |

## 8. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1189 통과(files 묶음의 마지막 실행. 이 묶음 시작 때 작업 트리가 그 실행의 입력과 같아 재사용) | 38 바이너리 1192 통과, 실패 0(34 제외). lib 597 → 600(+3 새 검사) |
| 앱 lib 필터 | `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- keymap commands shortcut_audit auxiliary zen close tab app_menu --test-threads=2 --skip <휴지통 3건>` | 177 통과, 실패 0, 1279 제외, 120.74초 | 첫 실행 184 통과, 실패 0, 1279 제외, 103.66초(+7 은 `window_tab_tests`, 전수 검사 5건은 53행). 마지막 코드 실행은 183 통과·1 실패(환경, 9절)이고 그 1건을 단독 재실행해 통과 |

## 9. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19` 를 붙였습니다. `…` 는 worktree 입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| 앱 기준선 필터(8절) | 0 | 177 통과 |
| UI `cargo test --quiet --features native-host,inspection --lib -- keymap keybinding command_registry command_palette`(선언·자료·검사만 더한 뒤) | 101 | 114건 중 4건 실패(5절) |
| 같은 명령(`Run` 연결 뒤) | 101 | 115건 중 2건 실패(5절) |
| UI `-- keybinding_catalog은_전체원본행`(충돌 표를 하나씩 더하며) | 101, 101, 0 | `scope-and-shared-prefix`, `non-mac-control-space-and-chord-gate-removal` 순으로 실패 → 통과 |
| UI 같은 필터(새 검사 2건 더한 뒤) | 0 | 117 통과 |
| 앱 `cargo test --quiet --lib -- window_tab_tests command_dispatch shell_keymap --test-threads=2`(첫 실행) | 101 | 컴파일 오류(검사 코드의 `AppPaths::clone` 없음) |
| 같은 명령(고친 뒤) | 0 | 25 통과(새 실제 App 검사 7건 포함), 2.84초 |
| 앱 8절 필터(첫 실행) | 0 | 184 통과, 실패 0, 1279 제외, 103.66초. 흔들려 재실행한 검사 없음(보조 창 theme preview 시간 초과도 나오지 않음) |
| UI·앱 `cargo fmt` | 0, 0 | 바꾼 파일은 이 lane 파일뿐(`git status`, fix-desktop-11 목록 파일 없음, `src/shared/api/bindings.ts` 무변경) |
| UI 전체(8절) | 0 | 38 바이너리 1192 통과, 실패 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | vendored egui 기존 deprecated 경고 1건뿐 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings`(첫 실행) | 101 | 새 검사 파일의 `clippy::cloned_ref_to_slice_refs` 1건 → `std::slice::from_ref` 로 고침 |
| 같은 명령(고친 뒤) | 0 | vendored eframe·wry 기존 경고뿐(앱 소스 진단 없음) |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | 같은 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets` | 0 | 같은 기존 경고뿐 |
| 루트 `cargo test --quiet --manifest-path …/Cargo.toml -p taide-locale` | 0 | 20 통과(새 키 3개 등록 포함) |
| 앱·UI·`-p taide-locale` `cargo fmt -- --check` | 0, 0, 0 | 통과 |
| 앱 8절 필터(마지막 코드, clippy 수정·fmt 뒤) | 101 | 183 통과, 1 실패, 1279 제외, 111.69초. 실패는 `shortcut_audit_tests::실제_app의_모든_앱_단축키는_보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다` 의 한 장면 시작에서 tokio 작업자가 `unexpected NULL returned from +[NSFont monospacedSystemFontOfSize:weight:]` 로 panic(`APP/ui-fonts.rs` 332 시스템 글꼴 읽기, 이 lane 이 고치지 않은 파일)한 것. 같은 시간에 다른 lane 의 앱 검사 프로세스가 CPU 185% 로 돌고 있었음 |
| 앱 `cargo test --quiet --lib -- 실제_app의_모든_앱_단축키는_보조_창_편집기_포커스에서_그_창에만_원본_동작을_한다 --test-threads=2`(단독 재실행) | 0 | 1 통과(53행), 26.67초 |

`string_audit` 는 `commands` 필터(`domains::commands::string_audit_tests`)에 들어 있어 위 앱 필터 실행에 포함됩니다(새 사용자 문구는 카탈로그 키뿐, 메뉴 문구는 바꾸지 않음). `command_dispatch` 의 `키맵_기본값의_모든_id는_…` 는 8절 필터 이름에 걸리지 않아 바로 위 25건 실행에서 돌았습니다(그 뒤 바뀐 것은 새 검사 파일의 clippy 수정과 fmt 뿐).

셸 명령 하나는 규칙과 달리 파이프로 출력을 걸렀습니다(앱 clippy 재실행의 `2>&1 | grep -v`). 그 실행의 종료 코드는 grep 의 것이라 판정에 쓰지 않았고, 같은 clippy 를 파이프 없이 다시 실행해 종료 코드 0 을 확인했습니다.

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), 필터 없는 앱 전체, 휴지통 검사, 비 mac 실행, GUI.

## 10. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 파일 탭 편집기 본문에 초점을 두고 ⇧⌘N | 그 탭이 새 창으로 옮겨져 새 창이 뜸(탭 메뉴 Move into New Window 와 같음) | 3.2 |
| 탐색기 트리를 누른 뒤 ⇧⌘N | 탐색기 새 폴더 이름 입력이 나타남, 새 창 없음 | 3.2 |
| 새 창(보조 창)의 편집기에서 ⇧⌘N | 그 창의 활성 탭이 또 하나의 새 창으로 옮겨짐 | 3.2 |
| 메인 창에서 파일을 고친 뒤(저장하지 않음) ⇧⌘W | 창의 빨간 닫기 버튼과 같이 앱이 종료됨(대화상자 없음), 다시 열면 고친 내용이 초안으로 복원됨 | 3.3 |
| 보조 창에 초점을 두고 ⇧⌘W | 그 보조 창만 닫히고 탭이 메인 창으로 돌아감, 앱은 계속 실행 | 3.3 |
| ⌘W | 탭만 닫힘(창은 그대로) | 3.3 |
| 메인 창에서 ⌃⌘F 두 번 | 전체 화면이 켜졌다 꺼짐(한 번 누를 때 한 번만 바뀜), Window 메뉴의 항목 제목이 Enter/Exit Full Screen 으로 바뀜 | 4 |
| 보조 창에서 ⌃⌘F | 그 보조 창만 전체 화면 | 3.4 |
| 설정에서 "Zen 모드 시 전체화면"을 켜고: ⌃⌘F 로 전체 화면 → ⌘K Z 두 번(Zen 들어갔다 나옴) | Zen 을 나와도 전체 화면이 남음 | 3.4 |
| 같은 설정에서: 창 모드 → ⌘K Z(전체 화면이 됨) → ⌃⌘F(창 모드) → ⌘K Z | 창 모드로 끝남. ⌃⌘F 대신 초록 버튼으로 해도 같음 | 3.4 |
| 키 바인딩 편집기에서 "Window: Toggle Full Screen" 을 F11 로 바꾸고 F11, ⌃⌘F 각각 | F11 로 전체 화면이 바뀜. ⌃⌘F 도 메뉴로 계속 바뀜(4절의 알려진 어긋남) | 4 |
| 파일 탭 세 개 중 마지막 탭을 활성으로 두고 편집기에서 ⌘K ⇧Enter, 다시 ⌘K ⇧Enter | 그 탭이 고정되어 맨 앞(고정 자리)으로 감, 상태바에 ⌘K 대기 표시가 다른 ⌘K chord 와 같게 보임. 다시 누르면 해제(자리는 앞에 남음) | 3.5 |
| 터미널 탭에 초점을 두고 ⌘K | 터미널 화면이 지워짐(기존), 탭 고정 없음 | 3.5 |
| 명령 팔레트에서 "Move into New Window", "Close Window", "Toggle Full Screen", "Toggle Pin" 검색 | 행 오른쪽 배지 ⇧⌘N, ⇧⌘W, ⌃⌘F, ⌘K ⇧ENTER, 실행 결과는 키와 같음 | 3.1 |
| 키 바인딩 편집기에서 네 행 재지정·초기화·해제 | 새 키로만 동작, 초기화하면 원래 키(⌃⌘F 는 4절 예외) | 3.1 |
| 한글 입력기를 켠 상태(조합 없이)에서 네 키 | 영문 입력기와 같은 결과 | audit QA 3.4 물리 키 판정 |

## 11. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 실제 OS 메뉴의 ⌃⌘F 처리 | macOS 실제 앱에서 ⌃⌘F | GUI·실제 메뉴를 띄우지 않음. 검사는 앱이 받는 입력 모양(키 놓기만)으로 대신함 | AppKit 이 메뉴 처리 뒤에도 keyDown 을 보내는 경우가 있으면 두 번 바뀔 수 있음(winit 소스상 없음) | 사용자 실기 때 |
| AppKit 자동 전체 화면 메뉴 항목 | View 메뉴가 없는 앱의 자동 "Enter Full Screen" 삽입 여부 | 실기로만 확인 | 낮음(메뉴를 바꾸지 않았음) | 메뉴를 바꾸기로 결정할 때 |
| 실제 창 닫기·전체 화면 | winit 의 `CloseRequested`·`set_fullscreen` | 실제 창을 띄우지 않음. egui-winit 이 하는 일(2절)을 하네스에서 같은 입력으로 되돌려 줌 | 낮음 | 사용자 실기 때 |
| 비 mac 실제 App | Linux·Windows 에서 Ctrl+Shift+N·Ctrl+Shift+W·Ctrl+K Shift+Enter, 전체 화면 미지정 | 이 환경은 mac. UI 검사가 비 mac 키 판정·소유자·미지정을 단언 | 터미널의 Ctrl+Shift+N·W 가 앱 키가 됨 | 비 mac 배포 검증 때 |
| 보조 창의 편집기 밖 초점 열, `main_unfocused_step` | fix-desktop-16 QA 9절 부채 그대로 | 같음 | 같음 | 같음 |
| 부하 중 시스템 글꼴 읽기 실패 | 다른 lane 검사와 동시에 앱 필터 실행, 장면 시작의 `NSFont monospacedSystemFontOfSize:weight:` 가 NULL | 이 lane 의 변경과 무관(`APP/ui-fonts.rs` 무변경, 단독 재실행 통과). 지시대로 고치지 않음 | 부하에서 실제 App 검사가 드물게 같은 panic 으로 실패할 수 있음 | 메인 병합 게이트에서 다시 나오면 |
| Zen 진입 직전 전체 화면 요청이 아직 창에 반영되지 않은 순간 | ⌃⌘F 직후 같은 프레임에 Zen 진입 | `ViewportInfo` 갱신 전이라 "이미 전체 화면"을 모름 → Zen 을 나올 때 끔 | 낮음(사람 손으로 한 프레임 안에 두 조작이 어려움) | 보고가 있을 때 |

## 12. 새 문구 키

| 키 | en | ko | ja | 이유 |
| --- | --- | --- | --- | --- |
| `keymap.closeWindow` | Close Window | 창 닫기 | ウィンドウを閉じる | 뜻이 맞는 기존 키가 없음(`keymap.closeTab` 은 탭) |
| `keymap.toggleFullScreen` | Toggle Full Screen | 전체화면 토글 | フルスクリーン切替 | 기존 `settings.zenFullscreen` 은 설정 이름, `error.window.fullscreenToggleFailed` 는 오류 문구. ko·ja 낱말은 `settings.zenFullscreen` 의 "전체화면"·"フルスクリーン" |
| `keymap.togglePinTab` | Toggle Pin | 고정 토글 | ピン留め切替 | 기존 `tab.pin`("Pin")은 한 방향 동작으로 읽히는데 명령은 켜고 끔. 낱말은 `tab.pin` 의 "고정"·"ピン留め", 형식은 같은 묶음의 `keymap.toggle*` |

`tab.moveToNewWindow` 는 기존 명령의 기존 키를 그대로 씁니다("Tab: Move into New Window"). 세 카탈로그에 같은 키를 알파벳 순서 자리에 넣고, 카탈로그 검사가 요구하는 `crates/taide-locale/src/service.rs` `MESSAGE_NAMESPACES` 의 `keymap` 이름공간에 세 이름을 더했습니다(앞 묶음과 같은 방식).

## 13. 바꾼 파일과 사유, 가져다 쓴 검사 도우미

| 파일 | 사유 |
| --- | --- |
| `UI/keymap.rs` | `NATIVE_ADDITIONS` 네 항목(12개), `NativeAddition::is_mac_only`, `is_mac_only_default`, `Keymap::rebound`·`has_platform_key`(4절), `NATIVE_EDITOR_GROUPS`·`is_editor_group`(3.5절), 검사 전용 `NON_MAC_LABEL_OVERLAPS` 3쌍 |
| `UI/keymap-defaults.json`, `UI/keybinding-commands.json` | 네 키맵 항목, 세 명령(원본 뒤) |
| `UI/command-registry.rs` | `Run::CloseWindow`·`ToggleFullScreen`·`TogglePinTab`, `execution`, 검사(새 1건, 실행경로 구분 검사의 제외 팔) |
| `UI/intents/commands.rs` | `CloseWindow`, `ToggleFullScreen` |
| `UI/keybinding-catalog.rs` | `platform_binding`(4절), 검사(5절 표) |
| `UI/keymap-audit-tests.rs` | 5절 표, 새 검사 2건 |
| `APP/shell_keymap.rs` | `Run` → intent·`PinTab` |
| `APP/domains/commands.rs` | `CloseWindow`·`ToggleFullScreen` 처리 |
| `APP/zen.rs` | `Fullscreen::reconcile` 의 진입 전 상태(3.4절) |
| `APP/command-dispatch.rs` | 검사(무프로젝트 목록, typed intent 단언) |
| `APP/application-shortcut-audit-tests.rs` | 기대표 네 행, `Probe`·`Scene` 필드, `window_commands`, 새 검사 모듈 선언 |
| `APP/application-window-tab-shortcut-tests.rs`(새 파일, 전수 검사 모듈의 자식) | 실제 App 검사 7건 |
| `APP/application-file-command-shortcut-tests.rs` | 도우미 두 개 `pub(super)` |
| `APP/application-auxiliary-window-tests.rs` | `Viewports::close` `pub(super)`(이 lane 의 영역 밖 파일, 한 단어. fix-desktop-11 목록 파일 아님) |
| `crates/taide-locale/resources/locales/{en,ko,ja}.json`, `crates/taide-locale/src/service.rs` | 새 키 3개(12절) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | commands-ui-111~114 추가, commands-ui-56 갱신 한 줄 |
| `docs/handoff/native-completion/16-remaining-commands-ui.md` | 갱신 한 줄 |

가져다 쓴 검사 도우미(서명이 바뀌면 새 검사도 고쳐야 함): 전수 검사 모듈의 `Scene`(`step`·`settle`·`wait`·`probe`·`window_tree`·`window_viewport`·`start_leaf`)·`launch_scene`·`prepare`·`default_strokes`·`press_default`·`key_events`·`step_until`·`launch_without_projects`·`window_commands`, `file_command_tests` 의 `tree_focus`·`launch_single_empty_project`, `application/project_rail_tests` 의 `Fixture`·`step`, `application/auxiliary_window_tests` 의 `install_viewports`·`Viewports`(그 `step` 은 fix-desktop-11 목록 파일 `application-inlay-hints-tests.rs` 의 `paint` 를 씀, 전수 검사가 이미 같은 경로를 씀, 읽기만 함).
