# commands-actions lane 묶음 2/2: decisions

> 작성일: 2026-11-30 · 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-actions`(브랜치 `lane/commands-actions`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-actions`
> 기준: 메인 채택 결정 4·5·6(lane 지시), `docs/handoff/native-completion/06-decisions.md` 9절 2·5·6번, `docs/HANDOFF.md` 6절 2·5·6번
> 시작 상태: 묶음 1/2(editor-actions)의 미커밋 변경을 유지하고 이어서 작업했습니다. 이 묶음의 앞선 시도가 남긴 것: App 검사 2개(`APP/application-editor-actions-tests.rs` 끝), UI 행 검사(`UI/keybinding-catalog.rs`), 편집기 단위 검사(`APP/keybinding-editor-tests.rs` 끝), `Row.is_unavailable`, `Editor::with_unavailable_rows_disabled`·`is_row_disabled`(미사용 상태), `APP/application.rs` 생성자 연결. 경로 약어: UI = `native/taide-native-ui`, APP = `native/taide-native-app`, SYN = `native/taide-native-syntax`.

## 1. 대상 ID와 판정

기능표 행이 없는 결정 묶음입니다(기능표는 고치지 않음).

| ID | 판정 | 요지 |
| --- | --- | --- |
| decision:global-cmd-n | 완료 | `APP/application.rs` `show_window`의 `consume_key(COMMAND, N)` → `Command::NewUntitled` 블록 삭제. 새 untitled는 원본에 있는 탭 막대 경로(빈 곳 더블클릭·추가 메뉴·탭 막대 메뉴 `tab.newUntitledFile`)로만 |
| decision:keybinding-unavailable-rows | 완료(해석상, 7절) | `Execution::Unavailable` 명령 행을 흐리게(egui 비활성 `disabled_alpha`) 그리고 변경·초기화·해제·충돌 해제 버튼과 Tab 이동 대상에서 뺌. 검색·목록 표시는 유지 |
| decision:theme-color | 완료 | `intellij-islands-light.json` 1119행 `#0083080` → `#083080`, 원본 생성 스크립트로 기준 자료 재생성, 거절 집합 기대를 빈 집합으로 |

## 2. 원본 동작 근거

- 전역 ⌘N: 원본 TS에서 ⌘N은 탐색기 트리에 포커스가 있을 때의 새 파일뿐입니다(`src/features/explorer/explorer-shortcuts.ts` 43-44 `newFile`/`newFolder`). 새 untitled 탭은 `src/widgets/editor-area/pane-tab-bar.tsx` 127(`handleNewUntitledFile`)을 빈 곳 더블클릭(275)·추가 메뉴(284)·탭 막대 메뉴(`src/features/tab/tab-bar-menu-items.ts` 44)에서만 부릅니다. Tauri 메뉴 accelerator는 `CmdOrCtrl+Q` 하나뿐입니다(`src-tauri/src/domain/window/commands.rs` 128). Monaco 기본 키에 ⌘N은 없고 mac ⌃N(`WinCtrl | KeyN`, 커서 아래·제안·매개변수 힌트)만 있습니다(MON `editor/browser/coreCommands.js` 645, `contrib/suggest/browser/suggestController.js` 771, `contrib/parameterHints/browser/parameterHints.js` 122).
- 키바인딩 편집기 행: 원본 행 구조는 `src/features/settings/keybinding-row.tsx` 28-163(제목·when·충돌 경고와 해제 버튼 / 키 또는 기록 프롬프트·충돌 배지 / 출처 / 변경·초기화·해제 버튼), 목록은 `src/widgets/keybindings-editor/keybindings-editor.tsx` 287-321(무필터). 비활성 표시는 메인 채택 결정 5(06 문서 9절 6번 추천안)이고 원본에는 없습니다.
- 테마 색: 메인 채택 결정 6(IntelliJ Light의 Properties key 색 `#083080`에 0이 하나 더 붙은 값). TS는 Monaco가 `Illegal value for token color: 0083080`을 던져 이 테마의 토큰 색 적용 전체가 실패했습니다(옛 기준 자료 `SYN/tests/fixtures/token-themes/reference/bundled/intellij-islands-light.json`).

## 3. 구현

### 3.1 전역 ⌘N 제거

- `APP/application.rs` `show_window`의 ⌘N 블록(키바인딩 기록·팔레트가 아니면 `consume_key(COMMAND, N)` 뒤 `HostCommand::Editor(Command::NewUntitled{..})`)만 지웠습니다. `target`·`editor_project`는 다른 곳(`AppSurfaces.target`, 터미널 키 라우팅)이 계속 씁니다. `Command::NewUntitled`는 탭 막대 intent(`UI/shell.rs` 1661·1731·2408 → `intents::editor::Intent::NewUntitled` → `apply_editor_intent`)가 계속 씁니다.
- 탐색기 포커스의 ⌘N(새 파일)은 `APP/explorer.rs` 2002의 탐색기 키 처리로 그대로 남습니다.

### 3.2 키바인딩 편집기 비활성 행

- `UI/keybinding-catalog.rs`: `Row.is_unavailable = command.execution == Execution::Unavailable`(명령 없는 keymap 전용 행은 false).
- `UI/keybinding-editor.rs`: `Editor::with_unavailable_rows_disabled()`(기본 꺼짐), `is_row_disabled`. 행 목록 루프가 비활성 행의 `UiBuilder`에 `.disabled()`를 붙여 기존 `row` 그리기 경로를 그대로 탑니다. egui 비활성 Ui는 painter 불투명도에 `disabled_alpha`를 곱하고 응답을 비활성으로 만들어 클릭·포커스가 되지 않습니다(`vendor/egui-input/src/ui.rs` 500-504). 그래서 `register_row_control`이 등록하지 않고, `tab_targets`도 비활성 행을 건너뜁니다.
- `APP/application.rs` 생성자: `keybinding_editor::Editor::with_appearance(..)?.with_unavailable_rows_disabled()`. 동결 remote-web(`native/taide-remote-web/src/browser-editor.rs` 156)은 `Editor::new`를 그대로 써 바뀌지 않습니다(그 빌드는 `native-host` 없이 컴파일돼 host가 실행하는 명령도 registry에서 `Unavailable`로 나옴).

### 3.3 번들 테마 색

- `crates/taide-theme/resources/themes/intellij-islands-light.json` 1119행 `"#0083080"` → `"#083080"`.
- 원본 생성 스크립트 `docs/utils/2026-10-06-generate-syntax-reference.ts --token-themes`는 bare import(`@shikijs/*`, `monaco-editor/*`)를 쓰는데 worktree에는 `node_modules`가 없습니다. 새 실행기 `docs/utils/2026-11-30-token-theme-reference-runner.mjs`가 Bun runtime plugin `onResolve`로 그 두 접두사만 메인 저장소 `node_modules`에서 풀고 원본 스크립트를 수정 없이 import합니다(`--token-themes` 없이 실행하면 거절, 표본 기준 자료는 다시 만들지 않음). 출력은 worktree `SYN/tests/fixtures/token-themes/reference/**`.
- 재생성 결과 바뀐 기준 자료는 `bundled/intellij-islands-light.json` 하나뿐이고(`git status`), 나머지 bundled 46개·synthetic 12개는 바이트 단위로 같았습니다. 새 기준 자료는 26색(색 표에 `#083080`), 416 스타일입니다.
- `SYN/tests/token-theme.rs`: 번들 테마 거절 집합 기대를 `BTreeSet::new()`로, 쓰지 않게 된 `BUNDLED_THEME_WITH_ILLEGAL_COLOR` 상수 삭제. 합성 `#0083080` 입력 검사(`SYN/src/token-theme-tests.rs` 141, `SYN/src/monaco-token-theme-tests.rs` 114, `APP/src/editor-syntax-tests.rs` 1025)는 번들 테마가 아니므로 그대로 둡니다.

### 3.4 실제 앱 경로 도달

- ⌘N: `main.rs` → `NativeApplication` → `show_window` 키 처리. App 검사가 편집기 본문 포커스에서 ⌘N을 보내고 직렬 worker 장벽(`OpenUntitled` 실패 응답) 뒤 untitled 탭 수와 본문을 확인합니다.
- 키바인딩 편집기: `NativeApplication::new`의 `commands_state.keybindings`(비활성 켬) → 팔레트 `keybindings.open` → `Editor::show` → 행 루프. App 검사가 실제 팔레트로 편집기를 열고 검색어 입력 뒤 행의 "변경"을 눌러 `goToLocation`(Unavailable)은 기록이 시작되지 않고 `gotoLine`(연결됨)은 시작됨을 확인합니다.
- 테마: `crates/taide-theme/src/service.rs` 38-39 `include_str!`로 번들되어 native 앱 구문 강조(`TokenTheme::from_resolved`)가 이 테마를 더 이상 거절하지 않습니다(`SYN/tests/token-theme.rs` 기준 자료 비교).

## 4. 원본과 다르게 둔 점·작은 결정(근거)

1. 비활성 범위: 행 전체(변경·초기화·해제·충돌 해제)를 막았습니다. 결정 문구 "편집·기록 시작 불가"를 행 단위 비활성으로 해석했습니다. 비활성 행에 남은 사용자 override가 다른 행과 충돌하면 상대(활성) 행의 충돌 경고 "해제"가 비활성 행의 키를 풀 수 있으므로 키를 되돌릴 경로는 남습니다.
2. 충돌 계산·검색·목록에는 비활성 행이 그대로 들어갑니다(결정 "검색·표시 유지").
3. 흐린 정도는 새 색을 만들지 않고 egui 기본 `disabled_alpha`(전역 visuals)를 씁니다. 원본에 해당 디자인이 없어 기존 비활성 위젯 표현을 따랐습니다.
4. 범위 밖 최소 수정: 앞선 시도가 남긴 검사 2곳의 rustfmt 차이(`APP/application-editor-actions-tests.rs` ⌘N 검사의 `wait` 호출, `APP/keybinding-editor-tests.rs` 끝 검사의 remote 블록)를 맞췄습니다. `APP/keybinding-editor-tests.rs` 953행의 기존 rustfmt 차이(`include!`로만 읽혀 `cargo fmt` 대상 밖)는 이 묶음 이전 상태라 두었습니다.
5. 30 문서 4절 표의 "번들 테마의 7자리 색"·"전역 ⌘N"·"실행 경로 없는 명령의 키바인딩 편집기 노출" 행은 지시 범위 밖이라 고치지 않았습니다(메인 정리 대상).

## 5. 검증(실제 실행)

| 명령(요지, cargo는 모두 `--locked --offline --target-dir …/targets/commands-actions`) | 결과 |
| --- | --- |
| `cargo test … APP --lib -- --test-threads=2 cmd_n은 실행_경로가_없는_명령행은 실행_경로_없는_명령행을`(⌘N 제거 전) | 3개 중 ⌘N 검사 1 실패(untitled 탭 1개 생성, 실패 확인), 키바인딩 2개는 UI 구현 뒤라 통과 |
| `bun docs/utils/2026-11-30-token-theme-reference-runner.mjs --token-themes` | 첫 실행은 plugin 안 `Bun.resolveSync`가 plugin을 다시 불러 재귀(스택 초과) → `node_modules` 안 importer는 기본 해석으로 넘기게 고친 뒤 exit 0, bundled 47·synthetic 12 출력(합성 거절 5개는 기존과 같은 오류) |
| `cargo test … SYN --test token-theme` | 2 통과 |
| `cargo test … crates/taide-theme` | 63 통과 |
| `cargo check … 루트 Cargo.toml --workspace` | 통과 |
| `cargo test … UI --lib --features native-host,inspection -- --test-threads=2 keybinding command_registry` | 25 통과 |
| `cargo check … UI --all-targets --features native-host,inspection` | 통과(기존 `tests/workbench.rs` 경고만) |
| `cargo test … APP --lib -- --test-threads=2 editor_actions_tests keybinding_editor string_audit --skip <휴지통 3개>` | 28 통과(⌘N 검사 포함) |
| `cargo check … APP --all-targets` | 통과(기존 경고만) |
| `cargo check … taide-remote-web --target wasm32-unknown-unknown --lib` | 통과(기존 dead_code 경고만) |
| `cargo fmt … -- --check` UI·APP·SYN, APP에 `keybinding-editor-tests.rs` 지정 | 통과(지정 파일은 953행 기존 차이만 남음, 4절 4) |

검사 이름: App `실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다`, `실제_app_키바인딩_편집기는_실행_경로_없는_명령행을_보이되_변경_기록을_막는다`(`APP/application-editor-actions-tests.rs`), 편집기 단위 `실행_경로가_없는_명령행은_검색에_남고_흐리게_그려지며_변경과_tab_이동을_막는다`(`APP/keybinding-editor-tests.rs`, 비활성 끈 편집기는 기록 시작도 단언), UI `실행_경로가_없는_명령의_행만_unavailable로_표시하고_검색_목록에는_남긴다`(`UI/keybinding-catalog.rs`), SYN `번들_테마_전체의_엔진_설정과_색_표와_스타일_표가_ts_기준과_같다`.

## 6. 남은 범위

- 없음(세 결정 완료). 실기 확인(실제 창에서 흐린 행의 가독성)은 메인 화면 캡처 몫입니다.
- 테스트 부채: 비활성 행의 초기화·해제 버튼(override가 있는 Unavailable 행)을 직접 누르는 검사는 없습니다. `tab_targets`·`register_row_control`과 egui 비활성 Ui 규칙으로 같은 경로를 덮습니다. 재현: Unavailable 행에 override를 넣은 `Overrides`로 편집기를 열고 초기화 아이콘 클릭 → `output.saves`가 비어야 함. 생략 이유: 변경 버튼과 같은 비활성 Ui 경로. 실행 시점: 키바인딩 편집기 행 구조를 바꾸는 다음 묶음.

## 7. 수정(리뷰 반영, 2026-11-30)

- 리뷰 과대 판정 지적: decision:keybinding-unavailable-rows의 "완료"는 결정 (5) "실행 경로가 없는 명령"을 `Execution::Unavailable`로 해석한 범위에서만 맞습니다. `UI/command-registry.rs` 436행의 `terminal.copyImeDebug`·`app.showPerfSnapshot`은 `Enablement::WebviewDiagnostics`(408행에서 언제나 비활성)라 어떤 문맥에서도 실행되지 않는데 키바인딩 편집기에서는 편집 가능한 행입니다. settings-67 거절 분류 (나)와 같은 "비활성 동등" 명령입니다. 결정 범위를 넓히는 해석이라 이 lane이 정하지 않고 메인 확인으로 남기며(반환 `needsUserDecision`), 그때까지 판정은 "완료(해석상)"입니다. 넣기로 하면 `UI/keybinding-catalog.rs`의 `Row.is_unavailable` 조건에 `command.enablement == Enablement::WebviewDiagnostics`를 더하고 같은 파일 행 검사와 App 검사에 두 id를 추가하면 됩니다.
- 이번 수정에서 이 묶음의 코드는 바뀌지 않았습니다. 리뷰의 다른 지적과 검증은 `2026-11-30-native-lane-commands-actions-editor-actions.md` 7절에 있습니다.
