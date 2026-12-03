# followups-5 lane 1/4: shell-settings

- 기준 커밋: `326d9e91`(지시문 머리의 `BASE_COMMIT`은 자리표시). 시작 때 worktree 미커밋 변경 없음.
- 대상 ID: shell-5, explorer-search-30, settings-8, settings-10(+ settings-79 비고 정합).
- 작업 방식: 항목마다 원본 근거 확인 → 실패 검사 작성·실행 → 구현 → 같은 검사 통과 → 관련 필터 검사.

## 1. 결과 요약

| ID | 판정 | 이번 변경 |
| --- | --- | --- |
| shell-5 | complete(유지) | 보조 창 탐색기 끌어 접기·접힌 분리선 끌어 펼치기·키보드·더블클릭·접근성 값을 주 창과 같은 함수로 연결, 접힘은 그 창 상태에만 기록 |
| explorer-search-30 | complete(유지) | 같은 동작(이 행의 "+접기, 폭 조절")을 shell-5와 같은 규칙으로 맞춤 |
| settings-10 | complete(유지) | 언어 목록 첫 적재 실패 때 오류 원문 대신 빈 `LanguagePicker`(시스템 항목만) |
| settings-8 | 기존 판정 유지 | 카드·사용자 목록 복제 이름의 `{{name}}` 이중 치환 제거 |
| (shell-57 회귀 검사) | 행 판정 변경 없음 | 주 창 탐색기 분리선 끌기 시작점 회귀 검사 추가 |

## 2. 원본 근거

### 2.1 보조 창 탐색기 (shell-5, explorer-search-30)

- `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 131: `Panel id='explorer' defaultSize='240px' minSize='180px' maxSize='40%' collapsible collapsedSize={0}`. 136: `PaneSeparator`는 조건 없이 항상 그림(`zen={false}` 고정, 139).
- `src/widgets/app-shell/project-shell.tsx` 142-154: 주 창 Panel 속성이 위와 같음(240px/180px/40%/collapsible/0). 차이는 두 가지입니다: 주 창은 Zen에서 분리선을 숨기고(154), 접힘을 `shell_view.sidebarCollapsed`에 기록합니다(70, 88).
- `auxiliary-window-shell.tsx` 50-55, 76-82: 보조 창 접힘은 의도적으로 view-local(`useState`)이고 저장 필드가 없습니다(`sidebarCollapsed`는 프로젝트 키라 주 창과 서로 덮어쓰기 때문). `Group`에 `defaultLayout`·`autoSaveId`도 없어 폭도 저장하지 않습니다.
- `src/features/split/pane-separator.tsx` 16-20: `Separator`는 `width: thickness`, `shrink-0`이라 탐색기가 0으로 접혀도 분리선 두께만큼 남고 편집기는 그 오른쪽에서 시작합니다.
- 끌기 규칙(최소 폭 절반 아래면 접힘, 접힌 분리선을 절반 넘게 끌면 최소 폭, 키보드 5%·Home·End·Enter, 더블클릭 기본 폭)은 같은 Panel 속성에 대해 followups-4가 react-resizable-panels 4.12.2 소스로 확인해 `explorer_regions`·`explorer_resize`로 구현한 규칙을 그대로 씁니다(`2026-12-03-native-lane-followups-4-shell-terminal.md`). 이번에 node_modules 라이브러리 소스를 다시 읽지는 않았습니다.
- 결론: 끌기 규칙은 주 창과 같고, 다른 점은 (1) 분리선이 항상 있음(Zen 없음), (2) 접힘 기록이 view-local입니다. 지시문의 "보조 창 layout 의 필드"는 원본에 없으므로 layout·`shell_view` 필드를 만들지 않았습니다. native의 view-local 상태는 이미 있는 앱 `shell_state.auxiliary_windows`의 창별 `is_explorer_open`(창 수명 동안 유지, 저장소에 쓰지 않음)입니다.

### 2.2 주 창 분리선 끌기 시작점 (회귀 검사)

- followups-4가 끌기 시작점을 `drag_started()`마다 새로 잡고, 응답이 없거나 끌리지 않는 frame에서 지우게 고쳤습니다(`shell.rs` `explorer_regions`). 회귀 검사는 없었습니다(followups-4 QA 129행).

### 2.3 언어 구역 첫 적재 실패 (settings-10)

- `src/widgets/settings-view/settings-language-section.tsx` 21: `const { data: locales = [], isPending } = useQuery(localeListQueryOptions())`. 27-36: `isPending`이면 `settings.loading`, 아니면 `LanguagePicker locales={locales}`. 조회가 (재시도 뒤) 실패하면 `isPending`이 거짓이고 `data`가 없어 빈 배열로 picker를 그립니다. 오류 문구는 그리지 않습니다.
- followups-4가 테마 목록에 한 처리(첫 적재 실패는 `Views::accept`에서 `Err`로 두고 화면이 빈 목록으로 그림, 재조회 실패는 이전 성공 유지)와 같은 형태입니다. `Views::accept`는 바꾸지 않았습니다.

### 2.4 복제 이름 (settings-8)

- `src/widgets/theme-editor/theme-editor.tsx` 94: `t('themeEditor.duplicateNameTemplate', { name: sourceResolved.name })`로 편집기가 읽은 원본 테마 이름을 한 번만 넣습니다. i18next는 넣은 값 안의 `{{name}}`을 다시 치환하지 않습니다.
- `src/widgets/plugin-manager/vsix-import-dialog.tsx` 85: VSIX 가져오기의 id 충돌 사본 이름도 한 번만 치환하고 바로 저장합니다(편집기를 거치지 않음).

## 3. 구현

- `native/taide-native-ui/src/shell.rs`
  - 공용 메서드 `explorer_panel`: 탐색기 패널(접근성 Group, `exact_size` egui Panel, `sidebar_panel`)을 그리고 패널 control id를 돌려줍니다. 주 창의 같은 코드를 옮겼고(id salt `("project-explorer", slot)`·`("explorer", slot)` 그대로), 보조 창이 두 번째 사용처입니다.
  - 보조 창 분기: egui `Panel::left(...).min_size(...)` 대신 `explorer_regions`(끌기·접힘 계산) → `explorer_panel` → 편집기 → `explorer_resize`(키보드·더블클릭·접근성·분리선 그리기) 순서로 주 창과 같습니다. 접힘 상태에서도 분리선 영역이 남고 편집기는 `regions.editor`(분리선 오른쪽)입니다. 선호 접힘은 `!is_auxiliary_explorer_open`입니다.
  - 접힘이 바뀌면 `ShellIntent::ExplorerSearch(Intent::SetAuxiliaryExplorerOpen { project, slot, is_open })`을 보냅니다.
- `native/taide-native-ui/src/intents/explorer_search.rs`: `SetAuxiliaryExplorerOpen` 변형 추가. 토글이 아니라 값 지정인 이유: 주 창 `SetSidebarCollapsed`와 같은 의미이고, 한 frame에 놓기와 키 입력이 함께 기록돼도 서로 상쇄되지 않습니다.
- `native/taide-native-app/src/domains/explorer_search.rs`·`auxiliary-windows.rs`: 그 intent를 받아 `AuxiliaryWindows::set_explorer_open`으로 그 창의 `is_explorer_open`만 바꿉니다(`shell_view.sidebar_collapsed`·layout 미변경).
- `native/taide-native-ui/src/settings-view.rs`
  - `language`: `catalog.locales.as_deref().unwrap_or_default()`로 실패를 빈 목록으로 그려 오류 원문 분기를 없앴습니다. 대기(`catalog == None`) 때 `settings.loading`은 그대로입니다.
  - 테마 카드·사용자 목록의 복제 버튼은 치환하지 않은 템플릿(`message(locale, "themeEditor.duplicateNameTemplate", &[])`)을 넘깁니다. 치환은 `Draft::from_resolved`(`theme-draft.rs` 117, `str::replace`는 넣은 값을 다시 훑지 않음) 한 곳에서만 합니다. 새로 만들기 버튼은 이미 템플릿을 넘기고 있었습니다.
- 지시문과 다른 점: 지시문은 복제 요청 3곳 중 `settings-sections-view.rs` 1곳을 들었지만, 그 자리(270행)는 VSIX 가져오기의 충돌 사본 이름이고 `Draft::from_resolved`를 거치지 않고 바로 저장하므로 이중 치환이 없습니다(원본 `vsix-import-dialog.tsx` 85와 같음). 바꾸지 않았습니다.

## 4. 검사

### 4.1 새 검사와 구현 전 실패

| 검사 | 위치 | 구현 전 실행 결과 |
| --- | --- | --- |
| `보조창_탐색기_분리선을_최소폭_절반_아래로_끌면_접혀_놓을때_그_창에_기록하고_접혀도_남은_분리선을_끌어_최소폭으로_펼친다` | UI `tests/workbench.rs` | FAILED `tests/workbench.rs:9014` `[[0.0 28.0] - [239.0 800.0]]`(egui Panel 폭 239, 최소 폭에서 멈추는 옛 Panel) |
| `보조창_셸은_…_접으면_분리선만_남고_편집기가_그_오른쪽에서_시작한다`(기존 검사 단언 수정, 4.2) | UI `tests/workbench.rs` | FAILED `tests/workbench.rs:6047` `the collapsed explorer keeps its separator …: [[0.0 64.0] - [1280.0 800.0]]` |
| `실제_app_보조_창_탐색기_분리선을_끌어_접으면_그_창_상태에_기록되고_남은_분리선을_끌어_다시_펼친다` | 앱 lib `application-auxiliary-window-tests.rs` | FAILED `:122` `phase=dragged collapse is recorded in that window`(10초 deadline) |
| `native_settings_language는_첫_목록_적재가_실패하면_오류_원문_없이_빈_언어_picker를_그린다` | 앱 lib `settings-view-tests.rs` | FAILED `:2013` `the original section draws no error text` |
| `native_settings_테마_카드와_사용자_목록_복제는_이름에_자리표시가_있어도_원본_이름을_한번만_넣는다` | 앱 lib `settings-view-tests.rs` | FAILED `:1990` left `"Custom Custom {{name}} synthetic synthetic copy"`, right `"Custom {{name}} synthetic copy"` |
| `탐색기_분리선_끌기가_놓임을_보지_못하고_끝나면_다음_끌기는_새로_누른_자리를_시작점으로_쓴다` | UI `tests/workbench.rs` | 통과(이미 고쳐진 코드의 회귀 검사, 4.3) |

- 실제 앱 경로: `main.rs` → `NativeApplication` → 보조 viewport pass → `NativeShell::show`(`WindowScope::Auxiliary`) → `explorer_regions`/`explorer_resize` → intent → `domains/explorer_search.rs` → `AuxiliaryWindows::set_explorer_open`. 실제 App 검사가 보조 viewport에 포인터 누름·이동·놓기를 넣어 끌어 접기 → 그 창 `is_explorer_open == false`와 행 숨김(기록) → x=0의 남은 분리선을 끌어 펼치기 → `is_explorer_open == true`와 행 다시 보임(복원)을 확인하고, `shell_view.sidebar_collapsed`가 바뀌지 않음(view-local)을 단언합니다.
- 설정 두 검사는 앱 lib의 실제 `Views`(Settings 패널 → `Views::show` → `appearance`/`language`)를 egui 하네스로 그립니다. 첫 적재 실패를 실제 App에서 만드는 주입 포트는 없습니다(followups-4 QA 6.2와 같음).

### 4.2 기존 검사 단언·관찰 지점 변경

| 파일 | 검사 | 바꾼 것 | 기대값 |
| --- | --- | --- | --- |
| UI `tests/workbench.rs` | `보조창_셸은_…`(이름의 "접으면_편집기가_왼쪽부터_시작한다" → "접으면_분리선만_남고_편집기가_그_오른쪽에서_시작한다") | 접힘 때 편집기 x `0.0` → `SPLIT_THICKNESS`(±`GEOMETRY_EPSILON`) | 결정 2의 예외. 근거 `pane-separator.tsx` 16-20, `auxiliary-window-shell.tsx` 136 |
| 앱 `settings-view-tests.rs` | `native_settings_appearance는_…`(번들 카드·사용자 카드), `native_settings_custom…`(사용자 목록 복제) 3단언 | 관찰 지점을 요청의 `create_name`(`opened_editor`)에서 편집기에 채워진 초안 이름(`opened_draft`)으로 | 같은 `duplicate_name(BUNDLED_NAME / CUSTOM_NAME)`. 기대값 조작 아님 |
| 앱 `settings-view-tests.rs` | `opened_draft` 도우미 | 해석할 카탈로그를 인자로 받음. 기존 호출 2곳은 전과 같은 `appearance_themes()` | 변화 없음 |
| UI `settings-sections-view-tests.rs` 1409-1416 | VSIX 저장 요청의 사본 이름 | 바꾸지 않음: 저장되는 최종 이름을 이미 관찰 | 같음 |
| 앱 `application-settings-plugins-tests.rs` 421-429 | 실제 App VSIX 저장 테마 이름 | 바꾸지 않음: 저장된 최종 이름을 이미 관찰 | 같음 |
| 앱 `application-settings-panel-tests.rs` 588-601 | 새로 만들기 → preview 이름 | 바꾸지 않음: 초안 최종 이름을 이미 관찰 | 같음 |

### 4.3 회귀 검사의 입력 순서 (항목 2)

- 하네스로 만들 수 있었습니다: 분리선 오른쪽(+3px)을 눌러 40px 끄는 중에 Zen을 켜 분리선을 없애고, 그 상태에서 놓아 `explorer_regions`가 `drag_stopped`를 보지 못하게 한 뒤, Zen을 끄고 분리선 왼쪽(−3px)을 눌러 다시 40px 끕니다. 옛 시작점(+3px 자리, 옛 크기)을 쓰면 결과가 6px 작아지므로 "현재 폭 + 40px"을 단언합니다.
- 이 검사는 현재 코드에서 통과합니다. 수정 전 코드로 되돌려 실패를 확인하지는 않았습니다(되돌림 실행 안 함, 미검증).

### 4.4 실행한 명령과 결과

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test workbench --locked --offline --target-dir <lane> -- 보조창_ 탐색기_분리선`(구현 전) | exit 101, 9 passed 2 failed(위 표) |
| 같은 명령(구현 뒤) | exit 0, 11 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib … -- native_settings_테마_카드와 native_settings_language는_첫 실제_app_보조_창_탐색기_분리선 --test-threads=2`(구현 전) | exit 101, 3 failed(위 표) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib … -- native_settings_ auxiliary_window_tests auxiliary_windows 실제_테마_선택_뒤 explorer_search string_audit --skip lsp --test-threads=2` | exit 0, 55 passed |
| `cargo clippy --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --no-deps … -- -D warnings` | 첫 실행 exit 101(새 검사의 상수 단언 `assertions_on_constants`) → `const { assert!(…) }`로 고친 뒤 exit 0 |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps … -- -D warnings` | exit 0 |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 첫 실행 exit 1(새 검사 2줄) → `cargo fmt` 뒤 exit 0 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 첫 실행 exit 1(새 검사 서식 + 4.5의 기존 서식 차이) → `cargo fmt` 적용 뒤 `--check` exit 0 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib [--features canvas] …` | 두 형태 모두 exit 0(동결 crate의 기존 dead_code 경고만) |
| `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection …` | exit 0, 53 passed |

### 4.5 범위 밖 수정

- 앱 crate `cargo fmt --check`가 이번 변경과 무관한 기존 서식 차이(기준 커밋 그대로의 `application-auxiliary-window-tests.rs`의 `use` 순서·`assert!` 줄바꿈·긴 검사 이름 줄바꿈, `auxiliary-windows-tests.rs` 88행 `assert!`)도 보고해, 게이트 통과를 위해 `cargo fmt`로 함께 정리했습니다. 서식만 바뀌고 동작 변화는 없습니다.

## 5. 원본과 다르게 둔 점

- 없음. 보조 창 폭은 원본처럼 창 수명 동안만 유지되고(native는 egui 임시 데이터, 원본은 Panel 내부 상태) 저장하지 않습니다.

## 6. 남은 범위와 테스트 부채

- 실기 확인(실제 창에서 끌기 감각, 창 밖에서 놓기)은 하지 않았습니다(GUI 실행 금지).
- 항목 2 회귀 검사를 수정 전 코드로 되돌려 실패시키는 확인은 하지 않았습니다.
- 실행하지 않은 검사: 앱 전체 테스트(메인 병합 게이트), 보조 창 LSP 검사(`--skip lsp`, mock 미빌드), UI `snippet_` 검사(bun·node_modules 필요), 휴지통 검사와 `explorer-delete.rs`.
- `cargo fmt`(서식만)와 UI 검사의 `const { assert!(…) }` 변경 뒤 테스트는 다시 돌리지 않았습니다. 그 뒤 실행한 UI·앱 `clippy --all-targets`와 두 crate의 `fmt --check`는 통과했습니다.
- 영역 문서: `15-remaining-settings.md`에는 settings-8·settings-10 행 절 제목이 없어(제목 검색 결과 없음) 고치지 않았습니다. `10-remaining-shell.md` 3.2절에 갱신 줄을 더했습니다.
