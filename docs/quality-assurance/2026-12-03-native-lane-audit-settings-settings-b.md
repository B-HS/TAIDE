# audit-settings lane 2/2 (settings-b): 재감사 하향 settings·commands-ui 행 보강

> 작성일 2026-12-03 · lane worktree `/Users/hyunseokbyun/development/TAIDE-lanes/audit-settings`(브랜치 `lane/audit-settings`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-settings`
> 근거: 배치 31-B1 재감사 `docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`(판정 뜻·4절 사유)와 원자료 `2026-12-03-native-gate-b1-matrix-audit.json`의 행별 implementation·reach·tests·reason, 영역 문서 `docs/handoff/native-completion/15-remaining-settings.md`·`16-remaining-commands-ui.md`(2.6절 결정 6 A), 기능표 '원본' 열.
> 대상: settings-29, 31, 43, 64, 65, commands-ui-3, 53, 78 (weak 8행), commands-ui-84, 86 (note-mismatch 2행). 앞 묶음(settings-a)의 미커밋 변경은 그대로 두고 이어서 작업했습니다.

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 결과 |
| --- | --- | --- | --- | --- |
| settings-29 | weak | 검사 추가 | `실제_snippet과_plugin_폴더_버튼은_앱데이터_폴더를_만들어_가짜_플랫폼에_보이고_snippet_관리는_편집기로_바꾼다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-31 | weak | 검사 추가 | `실제_keymap_버튼은_키바인딩_편집기를_열고_충돌_배정은_경고_toast와_함께_settings에_저장되며_행의_충돌_해제와_해제_아이콘도_저장된다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-43 | weak | 검사 추가 | settings-29와 같은 실제 App 검사(plugins 폴더 성공·거절), 새로고침은 기존 `실제_plugins_section은_목록_zip_설치_새로고침_제거와_폴더_경로를_원본대로_처리한다`(앱 `src/application-settings-plugins-tests.rs`) | complete |
| settings-64 | weak | 검사 추가 + 원본 차이 수정(inspector 제목 대문자) | `keybinding_충돌_pill은_원본처럼_충돌_행을_세고_누르면_충돌_행만_남기며_inspector는_닫힌_동안_본_context_키를_칩으로_그린다`(UI `src/keybinding-editor-tests.rs`), 기존 `keybinding_controls는_검색glyph_pill_헤더와_필터입력을_연결한다`(미할당 pill·헤더) | complete |
| settings-65 | weak | 검사 추가 | `keybinding_충돌_배정은_상대_명령_경고와_함께_저장되고_충돌_해제는_상대를_해제_아이콘은_자기를_해제하며_chord는_두_단계로_저장된다`(UI `src/keybinding-editor-tests.rs`), settings-31의 실제 App 검사(경고 toast·settings 저장·충돌 해제·해제 아이콘) | complete |
| commands-ui-3 | weak | 검사 추가 | `실제_팔레트_settings_파일_열기는_포커스_pane에_settings_json_탭을_열고_재실행은_그_탭을_활성화한다`, `실제_프로젝트가_없으면_팔레트_settings_파일_열기는_프로젝트_먼저_열기_안내만_보인다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| commands-ui-53 | weak | 검사 추가 | `일치_글자는_원본_mark처럼_semibold와_match_highlight_색으로_그리고_나머지는_선택과_비선택_행_글자색이다`(UI `src/command-palette-tests.rs`), 기존 선택 행·이동·빈 상태 검사 | complete |
| commands-ui-78 | weak | 원본 소비자 0건 확인 스크립트 추가, 비고 수정 | `docs/utils/2026-12-03-unused-ui-primitive-check.mjs`(원본 `@shared/ui/separator` 소비자 0건, 대조군 checkbox 2건), 메뉴 구분선 기존 `구분선과_label과_틀은_원본_토큰과_간격을_쓴다`(UI `src/ui-menu-tests.rs`) | complete |
| commands-ui-84 | note-mismatch | 비고 수정 | 코드 변경 없음. `show_panel` → 운영 `problems.rs` `paint_panel`(editor.rs 5682 호출) | complete 유지 |
| commands-ui-86 | note-mismatch | 비고 수정 | 코드 변경 없음. `apply_presentation_appearances` → `domains/settings.rs` `swap_presentation_appearances`(1291, `tokens.swap` 1299), 병합 조건 문단을 완료 사실로 정리 | complete 유지 |

## 2. 원본 동작 근거

- settings-29: `src/widgets/settings-view/settings-snippets-section.tsx` 19-27(outline sm `settings.snippetsManage` → `onManage`, outline xs FolderOpen `settings.snippetsOpenFolder` → `onOpenAppDataFolder('snippets')`), 처리 `src/widgets/settings-view/settings-view.tsx` 57(`systemOpenAppDataPath(kind).catch(toast.error(describeIpcError))`, 성공 알림 없음).
- settings-31: `src/widgets/settings-view/settings-keymap-section.tsx` 14-19(outline sm `settings.keymapOpenEditor` → `requestOpenKeybindingsEditor()`).
- settings-43: `src/widgets/plugin-manager/plugin-manager.tsx` 36(`handleOpenFolder = systemOpenAppDataPath('plugins').catch(toast.error(describeIpcError))`), 60-67(새로고침·폴더 버튼).
- settings-64: `src/widgets/keybindings-editor/keybindings-editor.tsx` 93-97(충돌 필터 = 충돌 있는 행, 개수 = 전체 행 중 충돌 행 수), 248-267(pill `({count})`, 선택 시 `bg-status-warning/15 text-status-warning`, 아니면 `text-app-sidebar-icon-default`), 203-213(편집기가 닫힌 동안 500ms 폴링, `DEFAULT_KEYMAP_CONTEXT_GETTERS` 순서 `editorTextFocus`·`terminalFocus`), 269-280(제목 `tracking-wide uppercase`, 키가 없으면 `settings.keymapInspectorEmpty`, 있으면 `bg-app-sidebar-item-active rounded-full font-mono` 칩), 282-286(컬럼 헤더).
- settings-65: `keybindings-editor.tsx` 104-149(`handleChangeBinding`: 충돌이면 `toast.warning(settings.keymapConflictWarning{action})` 뒤 그래도 저장, `handleCaptureStage` chord 2단계, `handleUnbind` = `mergeKeybindingOverride(buildUnbindOverride)`), 319(`onResolveConflict` = 충돌 상대 `handleUnbind(conflict.id)`), `src/features/settings/keybinding-row.tsx` 45-66(맨 Enter 확정, 첫 단계 modifier 필요, 둘째 단계는 맨 키 허용), 75-83(충돌 줄 TriangleAlert + 문구 + ghost xs `settings.keymapUnbind`), 150-159(해제 아이콘). 합치기 순서 `src/shared/lib/keymap/keybinding-catalog.ts` 233-238(같은 actionId를 빼고 끝에 추가). 충돌 판정 `keymap.ts` 445-461(`when` 한쪽이 없으면 겹침, chord 둘째 단계 비교).
- commands-ui-3: `src/shared/lib/command-catalog.ts` 23-26, `src/widgets/command-palette/command-palette.tsx` 216-228(프로젝트 없으면 `toast.info(app.openProjectFirst)`, 있으면 `openTab({kind: appFile settings, title: SETTINGS_JSON_TAB_TITLE, preview: false})`). 같은 종류 탭 재사용은 공용 코어 `crates/taide-layout/src/service.rs` 397-414(`is_dedupable`이면 기존 탭 활성화).
- commands-ui-53: `src/shared/ui/command.tsx` 112(선택 행 `bg-list-active-background text-accent-foreground ring-1 ring-inset ring-app-accent`), `src/features/command-palette/highlighted-text.tsx`(일치 구간 `<mark className='bg-transparent text-panel-match-highlight font-semibold'>`). 방향키: `cmdk` `loop` 기본값 false(`node_modules/cmdk/dist/index.d.ts` 51-54)이고 원본 `Command`는 `loop`를 넘기지 않으므로 끝에서 멈춤이 원본입니다. 기능표 기능 열의 '방향키 순환'은 이동 자체를 뜻하는 표현으로 보고, 기존 검사 `탐색_키는_활성_항목_사이만_이동하고_양_끝에서_멈춘다`가 원본과 맞습니다.
- commands-ui-78: `src/shared/ui/separator.tsx`(radix Separator, `bg-border h-px`). 원본 `src` 전체에서 이 파일을 가져오는 곳이 없음(`features/split/pane-separator.tsx`의 `Separator`는 `react-resizable-panels`의 다른 컴포넌트). 결정 6 A(16 문서 2.6절: 원본에 소비자가 없는 variant는 대상이 아님)에 따라 이식 대상이 없습니다. 메뉴 구분선은 `dropdown-menu.tsx` 124-128·`context-menu.tsx` 161-165의 `bg-menu-separator`로 따로 있고 commands-ui-72·74 행 소관입니다.

## 3. 구현과 검사

### 3.1 원본과 달라 고친 것 (lane 지시 (다))

1. 키바인딩 편집기 context inspector 제목(settings-64): 원본은 `tracking-wide uppercase`라 "CONTEXT INSPECTOR"로 보이는데 native는 카탈로그 문구 그대로("Context Inspector") 그렸습니다. `native/taide-native-ui/src/keybinding-editor.rs` `content`의 inspector 제목을 컬럼 헤더와 같이 `.to_uppercase()`로 그립니다. 새 검사가 고치기 전 `missing rendered text: CONTEXT INSPECTOR`로 실패하는 것을 확인했습니다. `tracking-wide`(10px의 0.025em = 0.25px 자간)는 컬럼 헤더와 마찬가지로 그리지 않습니다(픽셀 단위, 실기 몫).

### 3.2 추가한 검사

- UI `keybinding_editor::tests`(UI crate, `Editor::show` 직접 구동, 화면 1000x800, en, macOS 키 표기):
    - settings-64: 첫 화면의 inspector 제목(대문자)과 같은 줄 오른쪽의 `settings.keymapInspectorEmpty`. 충돌 pill 텍스트의 개수 N0과 muted 색 → 클릭 → 개수 그대로, warning 색, 보이는 행 = N0개이고 `font-size-up`·`save`가 없음. override `[{font-size-up, s, [mod]}]`를 주면 개수 N0+2, 보이는 행 = 이전 집합 ∪ {font-size-up, save}(원본 판정: 둘이 서로 충돌하고 다른 행의 충돌 여부는 그대로). 다시 클릭 → muted, 보이는 행 = 전체 행. 편집기를 닫고 `observe_closed(editor+terminal)` 뒤 다시 열면 제목 오른쪽에 `editorTextFocus`·`terminalFocus` 칩이 그 순서로 같은 줄에 있고 칩마다 `appSidebar.itemActive` 채움, 빈 문구 없음.
    - settings-65: `font-size-up` 행 변경 → ⌘S(대기 단계, 저장·경고 없음) → 맨 Enter → 경고 = `keymapConflictWarning{action: save 행 이름}` 1건, 저장 = `[{font-size-up,s,[mod]}]`. 그 override로 다시 그리면 행 제목 아래 충돌 문구, 오른쪽 열에 충돌 배지, 문구 오른쪽 같은 줄의 `settings.keymapUnbind` 버튼 → 클릭 저장 = `[{font-size-up,s,[mod]}, {save,"",[]}]`(경고 없음). 다시 그리면 충돌 문구가 사라지고, 행의 해제 아이콘 클릭 저장 = `[{save,"",[]}, {font-size-up,"",[]}]`(원본 합치기 순서). override 없이 다시 변경 → ⌘K(대기 배지 `settings.keymapChordWaitingBadge`) → 맨 Z → 경고 = `keymapConflictWarning{action: toggle-zen-mode 행 이름}`(원본 ⌘K Z), 저장 = `[{font-size-up,k,[mod],chord:{z,[]}}]`, 캡처 종료.
- UI `command_palette::tests`(commands-ui-53): `taide-ui-semibold` family를 등록한 context에서 명령 모드에 `openset` 입력. 선택 행과 비선택 행이 모두 있고, 활성 행마다 그려진 label galley의 section 중 `panel.matchHighlight` 색 section은 모두 semibold family, 나머지는 비례 글꼴에 선택 행이면 `list.foreground`, 아니면 `app.foreground`. 강조 section을 이은 글자(소문자)가 질의 `openset`과 같음.
- 실제 App(앱 `domains::settings::settings_panel_tests`, 앞 묶음의 `src/application-settings-panel-tests.rs`에 추가). 경로: `main.rs → NativeApplication → show_window → domains::settings::show_settings_tab → Views::show_with_host → View(snippets·keymap)/sections_view::plugins → Output.folders·open_keybindings·open_snippets → apply_settings_tab → Command::OpenSettingsFolder → dispatch`, `ShellIntent::Commands(Intent::OpenKeybindings) → apply_commands_intent → keybindings.open`, `show_commands_overlays → Editor::show → Output.warnings·saves → toasts.warning·Command::SetKeymapOverrides`, 팔레트 `Palette → command_dispatch → ShellIntent::Settings(Intent::OpenSettingsFile) → apply_settings_intent → app_file_views::settings_command → Command::OpenAppFile → layout_open_tab`.
    - settings-29·43: 가짜 플랫폼 `FolderPlatform`(앞 묶음) → snippets 폴더·plugins 폴더 버튼 클릭 순서대로 `paths.snippets_dir()`·`plugins_dir()` reveal, 두 폴더가 만들어짐, 성공·오류 toast 없음. 거절 → plugins 버튼 → error toast 제목 = `describe_error(Internal)`, `settings.saveFailed` 아님, reveal 추가 없음. `settings.snippetsManage` → snippet 편집기(`snippetEditor.fileListTitle`, `snippetEditor.backToSettings`)로 바뀌고 Settings 버튼이 사라짐 → 돌아가기 → Settings 다시.
    - settings-31·65: Settings 탭 `settings.keymapOpenEditor` 클릭 → `keybindings.is_open()`, 검색 입력 `font-size-up` → 행의 변경 → ⌘S(macOS `MAC_CMD|COMMAND`, 그 외 `CTRL|COMMAND`) → Enter → warning toast 제목 = `keymapConflictWarning{save}` 1건, 메모리 settings와 settings.json `keymapOverrides`가 `[{font-size-up,s,[mod]}]`. 행의 충돌 해제 버튼(Unbind 노드 중 변경 버튼보다 왼쪽) → `[{font-size-up,s,[mod]},{save,"",[]}]`. 그 행의 해제 아이콘 → `[{save,"",[]},{font-size-up,"",[]}]`, settings.json 같음, 추가 경고 없음.
    - commands-ui-3: Settings 탭이 있는 pane에서 팔레트 `app.openSettingsFile` 실행 → 같은 pane 끝에 `TabKind::AppFile{Settings}` 탭(제목 `settings.json`, preview 아님, 활성), `DocumentKey::AppFile(Settings)` 문서 적재. Settings 탭을 활성화하고 다시 실행 → 새 탭 없이 그 탭이 활성. 프로젝트가 없는 앱(`project_rail_tests::launch`)에서 실행 → 보이는 toast = `[(Info, app.openProjectFirst)]`만, layout 없음, 문서 없음.
- commands-ui-78: `bun docs/utils/2026-12-03-unused-ui-primitive-check.mjs [이름]`이 원본 `src`의 `.ts`·`.tsx`에서 `@shared/ui/<이름>`(또는 상대 경로)을 가져오는 파일을 찾아 JSON으로 출력하고 있으면 종료 코드 1. `separator` → 소비자 0건(종료 0), 대조군 `checkbox` → `file-group-header.tsx`·`vsix-import-dialog.tsx` 2건(종료 1).

## 4. 검증

공통 옵션 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-settings`, manifest는 lane worktree 아래 절대 경로. 앱 lib LSP mock(`debug/examples/native-lsp-mock`)은 앞 묶음에서 만든 것이 있어 다시 빌드하지 않았습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --lib --features native-host,inspection -- keybinding_충돌 일치_글자는 --test-threads=2` (inspector 수정 전) | `1 failed`: `missing rendered text: CONTEXT INSPECTOR`(원본 차이 재현), 나머지 2개 통과 |
| 같은 명령 (수정 뒤) | `running 3 tests`, `ok. 3 passed` |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- settings_panel_tests::실제_snippet과 settings_panel_tests::실제_keymap settings_panel_tests::실제_팔레트 settings_panel_tests::실제_프로젝트가 --test-threads=2` | 첫 실행 `3 passed; 1 failed`: settings 파일 검사가 pane 탭을 2개로 가정했으나 Scene 기본 layout에 탭이 더 있어 실패(검사 가정 오류). 실행 전 탭 목록 + 새 탭 1개로 고친 뒤 그 검사 단독 `1 passed`, 나머지 3개는 첫 실행에서 통과 |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml`, 앱 같은 명령, 이어서 두 crate `-- --check` | fmt가 바꾼 파일은 이번에 쓴 검사 파일 3개뿐(`command-palette-tests.rs`, `keybinding-editor-tests.rs`, 앱 `application-settings-panel-tests.rs`, `git status`로 확인), `--check` 두 crate 모두 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --lib --features native-host,inspection -- keybinding command_palette settings ui_menu --test-threads=2` | `running 135 tests`, `ok. 135 passed`(8.52s) |
| `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 성공(기존 경고만: vendor egui `f32::EPSILON`, editor `fetch_update`, `tests/workbench.rs` `unused_mut`) |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- settings keybinding string_audit app_file_views --test-threads=2 --skip <휴지통 검사 3개>` | `running 84 tests`, `ok. 84 passed`(21.23s). 새 실제 App 검사 4개, 앞 묶음 검사, 앱 `keybinding_editor`·`app_file_views` 검사, `string_audit` 포함 |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets` | 성공(바꾼 파일의 경고 없음. 기존 경고: vendor, `editor-code-actions.rs` `is_applying`, `zen.rs` `unused_mut`, `application-inlay-hints-tests.rs` `fixture_with_emmet_peek`) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 성공(동결 미러 기존 dead_code 경고만) |
| `bun …/docs/utils/2026-12-03-unused-ui-primitive-check.mjs` | `{"primitive":"src/shared/ui/separator.tsx","consumers":[]}`, 종료 0 |
| `bun …/docs/utils/2026-12-03-unused-ui-primitive-check.mjs checkbox` (대조군) | `consumers: ["src/shared/ui/file-group-header.tsx","src/widgets/plugin-manager/vsix-import-dialog.tsx"]`, 종료 1 |

변이 확인(구현을 잠시 어긋나게 했을 때 새 검사가 실패하는지, 모두 되돌림):

| 변이 | 실패한 검사 | 실패 내용 |
| --- | --- | --- |
| M1 `keybinding-editor.rs` `apply_effect`가 배정 전 행으로 충돌 판정(`.find(row)`) | UI settings-65 검사 | 경고 `[]` ≠ `[keymapConflictWarning{Editor: Save}]` |
| M2 충돌 해제가 상대 대신 자기 행을 해제(`unbind(&row.id)`) | UI settings-65 검사 | 저장 `[{font-size-up,"",[]}]` ≠ 원본 기대 |
| M3 `command-palette.rs` `highlighted` 일치 구간을 비례 글꼴로 | UI commands-ui-53 검사 | family `Proportional` ≠ `taide-ui-semibold` |
| M4 `settings-view.rs` snippets 폴더 버튼이 Plugins 요청 | 앱 settings-29·43 검사 | reveal `[plugins, plugins]` ≠ `[snippets, plugins]` |
| M5 `domains/settings.rs` `apply_settings_tab`이 `open_keybindings`를 무시 | 앱 settings-31·65 검사 | `phase=keybindings editor` 30초 시간 초과 |
| M6 `apply_settings_intent` `OpenSettingsFile`에서 프로젝트 없음 알림 제거 | 앱 commands-ui-3 프로젝트 없음 검사 | `open project notice` 10초 시간 초과 |
| M7 `app_file_views::settings_command` 제목 `settings.jsonc` | 앱 commands-ui-3 탭 검사 | 제목 `settings.jsonc` ≠ `settings.json` |

M1·M3은 한 번에 실행(`1 passed; 2 failed`), M2는 M1을 되돌린 뒤 단독 실행, M4~M7은 앱 검사를 하나씩 단독 실행(묶어 실행하면 시간 초과 검사의 painted 덤프로 출력이 잘려 요약 줄을 볼 수 없었음). 되돌린 뒤 `git diff`로 구현 파일의 차이가 앞 묶음 변경과 inspector 대문자 한 줄뿐임을 확인했고, 위 135·84개 통과는 되돌린 뒤 실행했습니다.

실행하지 않은 것: 필터 없는 앱 lib 전체·통합 검사(메인 병합 게이트 몫), UI `tests/snippet-*.rs`(이번 변경과 무관, worktree에 node_modules 없음), 공용 crate `taide-git`(바꾸지 않음). 앱 검사는 macOS에서만 실행했습니다(키 배정 검사의 비 macOS `CTRL|COMMAND` 분기는 실행하지 않음).

## 5. 남은 범위와 원본과 다르게 둔 점

- `tracking-wide`(inspector 제목·컬럼 헤더, 10px의 0.025em = 0.25px 자간)는 native가 그리지 않습니다. 컬럼 헤더와 같은 기존 처리이고 픽셀 단위라 실기 몫으로 둡니다.
- commands-ui-86 테스트 부채: 2026-11-09 QA가 병합 게이트로 적은 "보조 창 card 토큰·복원 App 단언"은 아직 없습니다. 지금은 UI `ui_tokens::tests::swap은_…`·`ui_progress::tests::창이_바꿔_넣은_토큰으로_…`(교체 계약)과 앱 `실제_app_보조_창_theme_preview는_…`(창별 visuals 배경·입력 채움)만 있습니다. 재현 조건: 보조 창 Settings 탭 theme preview 중 `Tokens::resolve` 위젯(card·switch)의 채움색. 생략 이유: note-mismatch 행은 비고만 고치는 범위이고 결함이 아니라 단언 누락입니다. 남은 위험: `begin/finish_window_appearances`의 토큰 교체 순서가 바뀌면 앱 검사로는 잡히지 않음. 실행 시점: 보조 창 테마 미리보기나 `swap_presentation_appearances`를 바꿀 때.
- commands-ui-3: 원본은 `openTab`에 `target: null`(호스트가 포커스 pane 선택)이고 native는 창의 포커스 pane을 직접 넘깁니다. 메인 창에서는 같은 pane이고(이번 검사), 보조 창은 기존 `app-file-views-tests.rs`가 그 창 pane을 단언합니다. 바꾸지 않았습니다.
- settings-31·65 실제 App 검사는 기대 행 이름을 `taide_native_ui::keymap::catalog::rows` + `keybinding_search::label`(편집기와 같은 이름 함수)로 만듭니다. 이 검사의 대상은 경로·경고·저장이고 이름 형식 자체는 기존 `keybinding_search` 검사 몫입니다.
- 실제 Finder 창 열림, 키 캡처의 실제 OS 키 입력·IME, 픽셀 배치는 사용자 실기 몫입니다.
- 영역 문서: `15-remaining-settings.md`에는 settings-29·31·43·64·65 절이 없어(작성 당시 complete) 덧붙일 곳이 없습니다. `16-remaining-commands-ui.md`는 commands-ui-84·86 절 끝에 갱신(2026-12-03) 한 줄씩 더했고, commands-ui-3·53·78은 행 절이 없습니다(53은 71 절 (c)에서 complete로 언급되며 그대로 맞음).
- 앞 묶음(settings-a)의 미커밋 변경과 새 파일은 그대로 두었고, 이번 묶음은 앞 묶음의 `src/application-settings-panel-tests.rs`에 검사 4개를 더했습니다.

## 6. 수정 (audit-settings lane 리뷰 반영, 2026-12-03)

리뷰 차단 항목은 없었습니다. 코드 수정과 검증 명령은 settings-a 6절에 모았고, 이 묶음 행에 닿는 것만 적습니다.

- commands-ui-86(과대 판정, 보조 창 card 토큰·복원 App 단언 부재): complete 유지. note-mismatch 행이라 비고만 고치는 범위이고, 리뷰도 판정 변경이 필요 없다고 봤습니다. 테스트 부채는 5절 둘째 항목 그대로입니다.
- commands-ui-86 비고의 줄 번호: settings-a 6절의 `is_settings_command` 한 줄 삭제로 `domains/settings.rs`가 한 줄 당겨져 `swap_presentation_appearances` 1291, `tokens.swap` 1299, `begin_window_appearances` 1415, `finish_window_appearances` 1479로 기능표 비고·1절 표·`16-remaining-commands-ui.md` 갱신 줄을 고쳤습니다(grep으로 확인).
- settings-29·43의 폴더 버튼도 settings-a 6.2 1번(호스트 제출 실패 문구 통일)의 영향을 받습니다. dispatch 거절 단언은 그대로이고, 제출 실패 단언은 themes 버튼으로 settings-a 폴더 검사에 넣었습니다(분류는 폴더 종류와 무관한 `Command::OpenSettingsFolder` 단위).
- `src/application-settings-panel-tests.rs`의 비공개 도우미 `///` 4개 삭제와 1절 표 뒤 초안 잔재 문구 삭제는 두 묶음 공통입니다. 새로 고친 검사 파일은 앱 `cargo fmt -- --check` 통과, 앱 settings·keybinding·string_audit·app_file_views 84개 통과(settings-a 6.4).
