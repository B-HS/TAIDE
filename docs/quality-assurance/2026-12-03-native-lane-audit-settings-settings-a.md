# audit-settings lane 1/2 (settings-a): 재감사 하향 settings 행 보강

> 작성일 2026-12-03 · lane worktree `/Users/hyunseokbyun/development/TAIDE-lanes/audit-settings`(브랜치 `lane/audit-settings`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-settings`
> 근거: 배치 31-B1 재감사 `docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`(판정 뜻·4절 사유)와 원자료 `2026-12-03-native-gate-b1-matrix-audit.json`의 행별 implementation·reach·tests·reason, 영역 문서 `docs/handoff/native-completion/15-remaining-settings.md` 2절(경로·하네스), 기능표 '원본' 열.
> 대상: settings-6, 8, 9, 11, 15, 22, 25, 26, 27 (weak 8행, note-mismatch 1행)

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 결과 |
| --- | --- | --- | --- | --- |
| settings-6 | weak | 검사 추가 | `native_settings_appearance는_테마를_원본_3그룹으로_나누고_taide_외_카드에만_복제와_선택_체크를_그린다`(앱 `src/settings-view-tests.rs`) | complete |
| settings-8 | weak | 검사 추가 + 원본 차이 수정(폴더 열기 실패 toast) | `native_settings_theme_header는_사용자_테마_폴더_열기와_현재_테마로_새로만들기를_원본_순서로_요청한다`(앱 `src/settings-view-tests.rs`), `실제_테마와_언어_폴더_버튼은_앱데이터_폴더를_만들어_가짜_플랫폼에_보이고_실패는_원본처럼_오류_문구만_알린다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-9 | weak | 검사 추가 + 원본 차이 수정(로딩·실패 상태) | `native_settings_custom_themes는_목록의_복제_편집과_로딩_빈상태를_원본대로_보인다`(앱 `src/settings-view-tests.rs`) | complete |
| settings-11 | weak | 검사 추가 + 원본 차이 수정(오른쪽 정렬, 실패 toast) | `native_settings_language_folder는_오른쪽_끝_버튼으로_locales_폴더를_요청한다`(앱 `src/settings-view-tests.rs`), 위 실제 App 폴더 검사 | complete |
| settings-15 | weak | 검사 추가 | `실제_시스템_사용량_스위치는_settings_경로로_끄면_상태바_사용량을_숨기고_켜면_다시_보인다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-22 | note-mismatch | 비고 수정 | 코드 변경 없음. 비고의 `FakePlatform.refusal` → `SettingsPlatform.refusal`(`src/application-settings-interface-tests.rs`) | complete 유지 |
| settings-25 | weak | 검사 추가 | `실제_편집기_저장_동작_스위치_7종은_원본_순서와_설명으로_그리고_클릭하면_settings_json에_반영된다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-26 | weak | 검사 추가 | `실제_편집기_자동저장_지연은_힌트와_함께_입력해_저장되고_그_지연으로_편집한_파일을_자동_저장한다`(앱 `src/application-settings-panel-tests.rs`) | complete |
| settings-27 | weak | 검사 추가 | `실제_편집기_표시_입력_옵션은_원본_순서로_그려지고_선택_rulers_스위치가_settings_json에_반영된다`(앱 `src/application-settings-panel-tests.rs`) | complete |

## 2. 원본 동작 근거

- settings-6: `src/features/settings/theme-picker.tsx` 75-100(TAIDE 2종 `builtinThemesSection`, 번들 `bundledThemesSection`, 사용자 `themeEditor.customThemes` 3그룹, 빈 그룹은 `return null`), 28-73(카드: 선택 버튼 `onSelect`, `onDuplicate`가 있으면 Copy 아이콘 버튼, 활성이면 Check가 맨 오른쪽). TAIDE 그룹에는 `onDuplicate`를 넘기지 않음(83줄). `src/widgets/settings-view/settings-appearance-section.tsx` 43-48(복제 → `onOpenThemeEditor({ mode: 'create', sourceThemeId })`).
- settings-8: `settings-appearance-section.tsx` 56-76(라벨 왼쪽, 오른쪽에 `settings.themesOpenFolder`(FolderOpen) 다음 `themeEditor.createNew`; 새로 만들기는 `mode: 'create', sourceThemeId: settings.themeId`). 폴더 열기 처리 `src/widgets/settings-view/settings-view.tsx` 57: `systemOpenAppDataPath(kind).catch((error) => toast.error(describeIpcError(error)))` — 성공 알림 없음, 실패는 오류 문구 자체가 제목인 error toast. 복제 이름은 `src/widgets/theme-editor/theme-editor.tsx` 94(`themeEditor.duplicateNameTemplate`, 원본 테마 이름).
- settings-9: `src/features/theme/custom-theme-list.tsx` 13-43(빈 목록이면 `themeEditor.noCustomThemes`, 행마다 Copy(복제) 다음 Pencil(편집)), `settings-appearance-section.tsx` 77-85(목록 대기 중 `settings.loading`, 아니면 `themes.filter(!builtin)` 목록; 조회 실패면 `data` 기본값 `[]`이라 빈 상태 문구).
- settings-11: `src/widgets/settings-view/settings-language-section.tsx` 37-42(`flex justify-end` 행의 outline xs 버튼 → `onOpenAppDataFolder('locales')`), 처리는 settings-8과 같은 `settings-view.tsx` 57.
- settings-15: `src/widgets/settings-view/settings-interface-section.tsx` 52-56(스위치 → `showSystemUsage` 패치), `src/widgets/window-chrome/status-bar-content.tsx` 54-55·150(`showSystemUsage`가 꺼지면 조회를 끄고 상태바에 `systemUsage={null}`).
- settings-25·26·27: `src/widgets/settings-view/settings-editor-section.tsx` 81-268(행 순서, 설명 키, autoSave 숫자 0-60000과 힌트, 탭 크기 1-8, OptionPicker 3종의 선택지 순서, rulers `parseEditorRulers`·`normalizeEditorRulersText`(`src/shared/lib/editor-rulers.ts`)), 숫자 필드 blur 확정과 범위 고정 `src/features/settings/numeric-field.tsx`. 자동 저장 지연의 의미(0은 자동 저장 안 함)는 `settings.autoSaveDelayHint` 문구와 같음.
- settings-22: 원본 근거는 기존 비고 그대로(`settings-notification-section.tsx` 48-63, 120-123).

## 3. 구현과 검사

### 3.1 원본과 달라 고친 것 (lane 지시 (다))

1. 폴더 열기 실패 toast(settings-8·11): native는 `Command::OpenSettingsFolder` 실패를 `HostReply::SettingsFailed`로 돌려 `settings.saveFailed`("Failed to save the setting") 제목 + 설명 toast를 띄웠습니다. 원본은 `toast.error(describeIpcError(error))`라 오류 문구가 제목이고 설정 저장 실패 문구가 없습니다. `native/taide-native-app/src/domains/settings.rs`의 `dispatch` `Command::OpenSettingsFolder` 분기가 `HostReply::Failed`를 돌려주게 바꿔 `NativeApplication::report` → `toasts.ipc_error`(제목 = `describe_error`)로 갑니다. 성공은 원본처럼 알림 없음.
    - 처음에는 호스트 제출 자체가 실패하는 경우(호스트가 닫히는 중)의 `is_settings_command` 분류를 `settings.saveFailed`로 남겼으나, 리뷰 반영(6절)에서 분류에서 빼 같은 오류 문구 toast로 맞췄습니다.
2. 사용자 테마 목록의 로딩·실패 상태(settings-9): native는 카탈로그가 없을 때 목록 자리에 아무것도 그리지 않았고 실패면 빈 상태 문구도 없었습니다. `native/taide-native-ui/src/settings-view.rs` `View::appearance` 끝의 목록을 `match`로 바꿔 카탈로그 대기 중이면 `settings.loading`, 실패면 원본 `data = []`와 같은 `themeEditor.noCustomThemes`, 성공이면 기존 목록을 그립니다(목록 행 코드는 들여쓰기만 바뀜). 위쪽 picker 자리의 실패 문구(오류 문자열)는 기존 native 동작 그대로입니다.
3. locales 폴더 버튼 정렬(settings-11): native는 버튼을 왼쪽에 그렸습니다. 원본 `flex justify-end`처럼 `View::language` 끝 버튼을 `egui::Layout::top_down(Align::Max)` 안에 그려 오른쪽 끝에 붙였습니다.

### 3.2 추가한 검사

- UI 하네스(앱 `settings_view::tests`, `Views::show` 실제 화면 코드, 화면 1000x900): `Panel` 도우미(임시 `AppState`, `taide-dark`, 영어 locale, 카탈로그 주입)와 검사 4개.
    - settings-6: 카탈로그 TAIDE 2 + 번들 1 + 사용자 1. 그룹 제목 3개(사용자 제목은 목록 머리와 합쳐 2번) 순서와 카드 소속, 복제 버튼(tooltip `themeEditor.duplicateTheme`)이 번들 카드·사용자 카드·사용자 목록에만 3개이고 TAIDE 카드에는 없음, 선택 체크(accent 색 3점 선)가 활성 카드 하나에만 있고 복제 버튼 오른쪽, 활성 테마를 `taide-light`로 바꾸면 체크가 TAIDE 그룹으로 옮김, 번들·사용자 카드 복제 클릭 → 테마 선택 변경 없이 편집기 `Load(source, Mode::Create, duplicateNameTemplate)`.
    - settings-8: 머리 행의 폴더 버튼이 새로 만들기보다 왼쪽이고 둘 다 라벨 오른쪽 같은 행, 폴더 클릭 → `Output.folders == [Themes]`(편집기 안 열림), 새로 만들기 → `Load(현재 theme_id, Create, 현재 테마 이름의 duplicateNameTemplate)`.
    - settings-9: 카탈로그 대기 중 `settings.loading`이 picker·목록(머리 아래)·언어에 3개, TAIDE만 있으면 사용자 그룹 제목 없이 머리 아래 `noCustomThemes` 1개·목록 버튼 없음, 조회 실패면 `noCustomThemes` 1개, 사용자 테마가 있으면 빈 문구 없음, 행의 복제가 편집 왼쪽 같은 높이, 복제 → `Load(custom, Create, 이름 템플릿)`, 편집 → `Load(custom, Edit, "")`.
    - settings-11: locales 버튼이 언어 picker 아래이고 오른쪽 끝이 picker 오른쪽 끝과 같음(허용 1px), 클릭 → `Output.folders == [Locales]`.
- 실제 App(앱 `domains::settings::settings_panel_tests`, 새 파일 `src/application-settings-panel-tests.rs`, `#[cfg(all(test, unix))]`, 선언은 `domains/settings.rs` 끝). 경로: `main.rs → NativeApplication → show_window → domains::settings::show_settings_tab → Views::show_with_host → View::appearance/language/interface, code_view::State::show → Output.changes·folders → Command::UpdateSettings/OpenSettingsFolder → domains::settings::dispatch`. 하네스는 기존 `settings_sections_tests::Scene`(화면 1400x9000, 메모리 Keychain, CLI 없는 agents 포트)이고, 같은 파일의 `focus_editor_end`와 `BLANK`를 `pub(super)`로 열었습니다(가시성만, 동작 변경 없음). 컨트롤은 AccessKit 역할·라벨(`Role::Switch`·`ComboBox`·`ListBoxOption`, 버튼 라벨)로 찾고, 숫자·텍스트 필드는 같은 열 스위치 행의 오른쪽 끝과 라벨 높이로 찾습니다. 첫 실행에서 카탈로그가 오기 전의 위치로 누른 클릭이 빗나갔으므로(Appearance가 `settings.loading`일 때와 적재 뒤 높이가 다름) 모든 클릭은 `settled`(화면에 `settings.loading`이 없을 때까지 대기) 뒤 그 프레임의 위치로 누릅니다. picker는 닫힘 애니메이션이 끝난 뒤 다음 picker를 엽니다.
    - 폴더(settings-8·11): 가짜 플랫폼 `FolderPlatform`(`reveal_item_in_dir` 기록, `refusal`이면 `AppError::Internal`). 두 버튼(AccessKit 라벨) 클릭 → `services.state.paths.themes_dir()`·`locales_dir()` 순서로 reveal, 두 폴더가 실제로 만들어짐, 성공 toast 없음. 거절 → error toast 제목이 `describe_error(Internal(..))`이고 `settings.saveFailed`가 아님, reveal 추가 없음. (6절에서 추가) `bridge`를 떼어 호스트 제출을 실패시킨 채 themes 버튼 → error toast 1개, 제목 = `describe_error(Forbidden("native host is closing"))`, `settings.saveFailed` 아님.
    - settings-15: `shell_state.system_usage`를 고정 수치 `UsageProvider`의 `Sampler`로 교체 → 상태바 사용량 버튼(`window.systemUsage` 문구, CPU 42·메모리 64) 1개, Interface 스위치(Role::Switch, toggled True) 클릭 → 설정·settings.json `showSystemUsage: false`, 상태바 버튼 사라짐, 다시 클릭 → true와 버튼 복귀.
    - settings-25: Editor 저장 스위치 7종이 원본 순서, 원본 설명 키(formatOnSave는 설명 없음)가 각 행 안에 1개씩, AccessKit toggled가 저장값과 같음, 7개 클릭 → 메모리 설정·스위치 상태·settings.json 키(`formatOnSave` … `editorCodeLensEnabled`)가 모두 반전.
    - settings-26: codeLens < autoSave 라벨 < 힌트 < wordWrap < lineNumbers < tabSize < insertSpaces 순서. 파일 탭을 열고 입력 → 지연 0(기본)이면 600ms 동안 디스크 그대로·문서 dirty. Settings 탭으로 돌아가 autoSave 필드에 `200` 입력·blur → 설정 200·settings.json `autoSaveDelayMs: 200`, tabSize에 `20` → 원본 최대 8로 저장, lineNumbers·insertSpaces 스위치 반전과 settings.json. 파일 탭에서 다시 입력 → 디스크가 두 입력을 담을 때까지 자동 저장(저장 명령 없이).
    - settings-27: wordWrap부터 diffShowMoves까지 24개 라벨이 원본 순서, 스위치 16종의 순서·설명·반전·settings.json, OptionPicker 3종(Role::ComboBox → Role::ListBoxOption)의 선택지 순서가 원본과 같고 All·Block·Phase 선택이 저장(`all`·`block`·`phase`), rulers 빈 값 placeholder → `100, 0x28, abc, 2000, 100` 입력·blur → `[40, 100]` 저장과 필드 `40, 100` 표시(placeholder 사라짐). 입력은 처음 `100, 40, 0x28, …`이었으나 40이 따로 있어 16진 해석을 가르지 못해 6절에서 바꿨습니다.
- 소비 쪽 기존 검사(이번에 새로 쓰지 않음): format·trim·finalNewline `application-html-tests.rs`·`application-typescript-tests.rs`, editorConfig `tests/save.rs`, codeLens `application-code-lenses-tests.rs`, lineNumbers·wordWrap·rulers·renderWhitespace·diff 이동 `application-settings-editor-display-tests.rs`, tab size·insertSpaces 주입 `application-startup-tests.rs`, organizeImports·fixAll 참여는 editor-48 행과 `tests/lsp.rs`(`SaveActionFlags` 직접 주입).

## 4. 검증

공통 옵션 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-settings`, manifest는 lane worktree 아래 절대 경로.

| 명령 | 결과 |
| --- | --- |
| `cargo build --quiet --manifest-path …/native/taide-native-app/Cargo.toml --example native-lsp-mock` | 성공(앱 lib LSP 검사용 mock 준비) |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- settings string_audit --test-threads=2 --skip <휴지통 검사 3개>` | `running 76 tests`, `ok. 76 passed; 0 failed`(17.69s). 새 검사 9개(UI 하네스 4 + 실제 App 5), 기존 settings 검사, string_audit 2개 포함 |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --lib --features native-host,inspection -- settings --test-threads=2` | `running 59 tests`, `ok. 59 passed` |
| `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 성공(기존 경고만: vendor egui `f32::EPSILON`, editor `fetch_update`, `tests/workbench.rs` `unused_mut`) |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets` | 성공(바꾼 파일의 경고 없음, 기존 경고만) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 성공(동결 미러 기존 dead_code 경고만) |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check`, UI 같은 명령 | 앱은 새 검사 파일 2개만 `cargo fmt`로 정리한 뒤 통과(다른 파일 변경 없음을 `git status`로 확인), UI는 바로 통과 |

변이 확인(lane 지시: 구현을 잠시 어긋나게 했을 때 실패하는지): 세 수정을 되돌리고(`HostReply::SettingsFailed`, 목록 대기 표시 제거, locales 버튼 `Align::Min`) 원본 순서 두 곳을 바꾼(저장 스위치 FormatOnSave↔OrganizeImports, 커서 모양 선택지 Line↔Block) 상태로 `-- settings_panel_tests::실제_테마와 settings_panel_tests::실제_편집기_저장 settings_panel_tests::실제_편집기_표시 settings_view::tests::native_settings_custom_themes settings_view::tests::native_settings_language_folder --test-threads=2`를 실행해 5개 모두 실패(`0 passed; 5 failed`: 폴더 검사 `phase=refused` 시간 초과, 대기 표시 개수 단언, 오른쪽 정렬 단언, 스위치 순서 단언, 선택지 순서 단언)를 확인하고 되돌렸습니다(되돌린 뒤 `git diff --stat`에 `settings-code-view.rs`·`settings-code-controls.rs`가 없음, 위 76개 통과는 되돌린 뒤 실행). settings-6·8·15·26의 나머지 단언은 변이 확인을 하지 않았습니다.

실행하지 않은 것: 필터 없는 앱 lib 전체·통합 검사(메인 병합 게이트 몫), UI `tests/snippet-*.rs`(이번 변경과 무관, worktree에 node_modules 없음).

## 5. 남은 범위와 원본과 다르게 둔 점

- 새로 만들기 버튼은 카탈로그가 오기 전 비활성입니다(`Spec::enabled(is_loaded)`). 원본 버튼은 대기 중에도 눌리고 편집기가 원본 테마를 읽은 뒤 이름을 만듭니다. native는 이름을 열 때 카탈로그에서 만들기 때문에(`Editor::new(.., name)` → `Draft::load(.., create_name)`) 대기 중 활성화하려면 편집기 적재 계약을 바꿔야 해서 이번 범위에서 바꾸지 않았습니다. 로컬 카탈로그 적재 순간에만 보이는 차이입니다.
- organizeImports·fixAll 설정값이 저장 참여 `SaveActionFlags`로 가는 줄(`domains/editor.rs` 1852-1860, boundary-4 lane 소유 파일)은 실제 App 검사가 없습니다. 이 행(settings-25)의 원본 범위는 스위치 UI(`settings-editor-section.tsx` 81-121)이고 저장 참여 자체는 editor-48 행(complete)의 `tests/lsp.rs` 검사가 맡습니다. LSP mock `--native-actions` 흐름(fixAll → 명령 → organize 순서 강제)을 실제 App에 붙이는 검사는 테스트 부채로 남깁니다(실행 시점: editor 영역 재감사나 저장 참여 변경 때).
- 관찰만 하고 고치지 않은 차이: `Views::invalidate`(`taide-native-ui/src/settings-view.rs`, 테마 revision·VSIX 테마 저장·창 reload 때)는 `catalog = None`으로 지워 다시 읽는 동안 Appearance가 `settings.loading`으로 접힙니다(이번 수정 뒤에는 사용자 테마 목록 자리도). 원본은 TanStack Query 재조회 중 이전 `data`를 유지해(`isPending`은 첫 적재만) 대기 문구가 다시 나오지 않습니다. 이 무효화는 동결 remote-web 미러(`browser-editor.rs`, `tests/settings-catalog.rs`)와 공유하는 의미 변경이고 이번 행들의 감사 사유 밖이라 고치지 않았습니다(unresolved로 메인에 보고).
- settings-26 실제 App 검사는 설정한 지연으로 편집 파일이 자동 저장되는 것까지 단언하므로 editor-61(자동 저장, 재감사 partial, 이 lane 대상 아님)의 근거로도 쓸 수 있습니다. editor-61 행은 고치지 않았습니다.
- 영역 문서: `15-remaining-settings.md`에는 settings-6·8·9·11·15·25·26·27 절이 없어(작성 당시 complete) 덧붙일 곳이 없고, settings-22 절 끝에 갱신 한 줄(실제 가짜 플랫폼이 `SettingsPlatform`)을 더했습니다.
- 실제 Finder 창 열림, 실제 시스템 사용량 수치, 픽셀 배치는 사용자 실기 몫입니다.
- 갱신(2026-12-03): 위 첫 항목(새로 만들기 비활성)과 셋째 항목(`Views::invalidate`의 대기 문구)은 followups-4 lane이 닫았습니다(`2026-12-03-native-lane-followups-4-settings-release.md`).

## 6. 수정 (audit-settings lane 리뷰 반영, 2026-12-03)

리뷰 차단 항목은 없었습니다. 과대 판정 3건과 비차단 항목을 아래처럼 처리했습니다(commands-ui-86은 settings-b 6절).

### 6.1 과대 판정

- settings-8(카탈로그 적재 전·조회 실패 시 새로 만들기 비활성): complete 유지. 리뷰가 경미한 예외로 허용했고 5절 첫 항목과 기능표 비고에 이미 적혀 있습니다. 대기 중 활성화는 편집기 적재 계약(`Editor::new(.., name)` → `Draft::load(.., create_name)`)을 바꿔야 해서 이번 범위에 넣지 않았습니다.
- settings-25(organizeImportsOnSave·fixAllOnSave의 `SaveActionFlags` 소비 App 검사 없음): complete 유지. 행의 원본 범위는 스위치 UI이고, 소비 줄(`domains/editor.rs` 1856-1859)은 boundary-4 lane 소유 파일입니다. 리뷰 권고대로 boundary-4 병합 뒤 편집기 쪽(editor-48 재감사나 저장 참여 변경 때)에서 닫을 테스트 부채로 5절 둘째 항목에 그대로 둡니다.

### 6.2 고친 것

1. 폴더 열기 제출 실패 문구 통일(settings-8·11·29·43): `native/taide-native-app/src/domains/settings.rs` `is_settings_command`에서 `Command::OpenSettingsFolder`를 뺐습니다. 이제 호스트 제출 자체가 실패해도(`submit_without_report` Err, 호스트 종료 중) `application.rs` `submit`이 `settings.saveFailed` 대신 `report_once`(제목 = `describe_error`)로 알려, dispatch 실패(`HostReply::Failed`)와 원본 `toast.error(describeIpcError(error))`와 같은 문구가 됩니다. 재현: 기존 폴더 검사 끝에 `bridge.take()` → themes 버튼 클릭 → 새 error toast 단계를 더해 고치기 전 실행에서 `["Failed to save the setting", "fixture platform refused"]`로 실패(`1 passed; 1 failed`)하는 것을 확인한 뒤 고쳤습니다.
2. rulers 입력이 16진 해석을 가르게(settings-27): 실제 App 검사의 `TYPED_RULERS`를 `100, 40, 0x28, abc, 2000, 100`에서 `100, 0x28, abc, 2000, 100`으로 바꿨습니다. 원본 `parseEditorRulers`(`src/shared/lib/editor-rulers.ts`)는 `Number('0x28') = 40`, `abc`·`2000` 제외, 중복 제거, 오름차순이라 기대값 `[40, 100]`·필드 `40, 100`은 그대로입니다. 변이 확인: `taide-native-ui/src/settings-code-controls.rs` `parse_rulers`의 `("0x", 16)` 항목을 잠시 지우면 이 검사가 실패(`0 passed; 1 failed`, 31.8s 뒤 painted 덤프를 남기는 `until` 대기 실패)하는 것을 보고 되돌렸습니다(되돌린 뒤 `git status`에 그 파일 없음).
3. 비공개 테스트 도우미의 `///` 4개(`settled`, `toggle_rows`, `type_field`, `choose`, `src/application-settings-panel-tests.rs`)를 지웠습니다(04 문서 1.1절: 공개 API 영어 doc comment만 허용). 지운 설명 가운데 남길 것: `choose`는 같은 라벨의 Terminal picker가 Editor 절 뒤에 있을 수 있어 첫 번째 ComboBox를 엽니다. `settled`는 Settings 절이 카탈로그·자원을 기다리지 않을 때(화면에 `settings.loading` 없음)까지 진행해 클릭 위치가 움직이지 않게 합니다.
4. 1절 표 뒤의 초안 잔재 문구를 지웠습니다.

### 6.3 확인만 한 것

- 동결 remote-web 미러가 공유하는 `settings-view.rs` 변경(사용자 테마 목록 자리의 `settings.loading`·`noCustomThemes`, locales 버튼 오른쪽 정렬): remote-web native 검사 `settings-catalog`·`settings-folders`·`settings-resources`를 실행해 통과했습니다(아래 6.4). remote-web 소스·Cargo 파일은 바꾸지 않았습니다.
- `Views::invalidate`가 재조회 중 Appearance를 `settings.loading`으로 접는 동작은 5절 셋째 항목 그대로 메인 결정으로 남깁니다.

### 6.4 검증

공통 옵션 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-settings`.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- settings_panel_tests::실제_테마와 settings_panel_tests::실제_편집기_표시 --test-threads=2` (분류 수정 전) | `1 passed; 1 failed`: 폴더 검사가 `["Failed to save the setting", "fixture platform refused"]`로 실패(재현), rulers 검사 통과 |
| 같은 명령 (수정 뒤) | `running 2 tests`, `ok. 2 passed` |
| `cargo test … --lib -- settings_panel_tests::실제_편집기_표시 --test-threads=2` (`("0x", 16)` 변이) | `0 passed; 1 failed`, 변이 되돌림 |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- settings keybinding string_audit app_file_views --test-threads=2 --skip <휴지통 검사 3개>` | `running 84 tests`, `ok. 84 passed`(20.01s) |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets` | 성공(기존 경고만: vendor, `editor-code-actions.rs` `is_applying`, `zen.rs` `unused_mut`, `application-inlay-hints-tests.rs` `fixture_with_emmet_peek`) |
| `cargo test --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --features inspection --test settings-catalog --test settings-resources --test settings-folders -- --test-threads=2` | `2 passed`, `1 passed`, `8 passed`(세 파일 모두 통과) |

UI crate와 taide-model은 이번 수정에서 바꾸지 않아(변이는 되돌림) UI 검사·wasm32 check는 다시 실행하지 않았고 4절 결과를 그대로 씁니다.
