# followups-4 lane 묶음 settings-release (2026-12-03)

> 근거: lane 지시 followups-4 2/2(메인 채택 결정 1~3), 재감사 QA `2026-12-03-native-lane-audit-settings-settings-a.md` 5절, `2026-12-03-native-gate-b6-local-bundle.md` 9.2절. Cargo 파일은 바꾸지 않았습니다(6절 수정: 처음 넣었던 UI `Cargo.toml` `[[test]]` 변경은 허락 범위 밖이라 되돌림).
> worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-4`(브랜치 `lane/followups-4`), cargo target `TAIDE-lanes/targets/followups-4`. `application.rs`와 `domains/*.rs`는 바꾸지 않았습니다(새 실제 App 검사는 `domains/settings.rs`가 이미 선언한 `application-settings-panel-tests.rs`에 추가). 동결 `native/taide-remote-web`의 소스·Cargo 파일도 바꾸지 않았습니다. Cargo.lock은 바뀌지 않았습니다(모든 cargo 실행이 `--locked`).

## 1. 결과 표

| ID | 이전 | 결과 | 요지 |
| --- | --- | --- | --- |
| settings-6 | complete(재조회 중 대기 문구 차이 남음) | complete | 테마 revision·VSIX 테마 저장·테마 편집기 저장 뒤 목록 재조회 동안 이전 목록을 그대로 그리고 새 응답으로 바꿈. 재조회 실패는 이전 목록 유지(TanStack Query와 같음). 6절 수정: 첫 적재 실패도 원본처럼 오류 문구 없이 빈 목록 |
| settings-8 | complete(대기 중 새로 만들기 비활성 차이 남음) | complete | 새로 만들기를 목록 대기·실패와 관계없이 활성. 이름은 편집기가 원본 테마를 읽은 뒤 `themeEditor.duplicateNameTemplate`로 만듦 |
| 31-B6 release 전용 실패 | 원인 미확인 | 완화(미재현) | 검사 결함으로 추정하고 검사 준비 순서를 고침. gate-b6의 실패는 이 lane에서 재현하지 못해 해결로 확정하지 않음. 첫 행 클릭이 연 편집기가 비동기로 초점을 가져가는 시점을 기다리지 않고 다음 클릭·삭제 키를 보내던 검사 순서. 4.3절, 6절 |
| UI `--all-targets` 기본 feature | 2 target 컴파일 실패 | 관찰만(변경 없음) | HEAD 기존 상태. 고치려면 `Cargo.toml` 변경이 필요해 허락 항목(P22). 6절 |

## 2. 원본 동작 근거

### 2.1 settings-6 재조회 중 이전 목록 유지

- `src/widgets/settings-view/settings-appearance-section.tsx` 33: `const { data: themes = [], isPending: isThemesPending } = useQuery(themeListQueryOptions())`, 40·77: `isThemesPending`일 때만 `settings.loading`.
- TanStack Query v5(`/Users/hyunseokbyun/development/TAIDE/node_modules/@tanstack/query-core/src/query.ts`): 648-653 `case 'fetch'`는 `fetchState(state.data, …)`로 기존 `data`를 남기고, 670-684 `case 'error'`도 `...state`로 `data`를 그대로 두고 `status: 'error'`만 바꿉니다. `isPending`은 data가 한 번도 없을 때뿐이라 재조회(무효화) 중이나 재조회 실패 뒤에도 이전 목록이 보입니다.
- 언어 구역도 같은 형태입니다(`settings-language-section.tsx` 21 `data: locales = [], isPending`).
- 창 reload는 원본에서 webview 전체가 다시 뜨므로 cache가 비고 `isPending`입니다. native는 `reset_viewport`로 그 창의 Settings를 새로 mount해 같은 대기 문구가 나옵니다(바꾸지 않음, 검사에서 확인).

### 2.2 settings-8 새로 만들기

- 같은 파일 64-74: 버튼에 `disabled`가 없습니다. 클릭은 `onOpenThemeEditor({ mode: 'create', sourceThemeId: settings.themeId ?? BUILTIN_THEME_ID.DARK })`.
- 이름은 편집기가 정합니다: `src/widgets/theme-editor/theme-editor.tsx` 72 `useQuery(themeQueryOptions(sourceThemeId))`, 85-100에서 원본 테마를 읽은 뒤 94 `t('themeEditor.duplicateNameTemplate', { name: sourceResolved.name })`.

## 3. 구현

### 3.1 settings-6 (`native/taide-native-ui/src/settings-view.rs`)

- `Views::invalidate`가 `catalog = None`을 하지 않습니다. `attempted = false`·`pending = None`만 해 다음 frame에 새 요청을 내고, 기존 `catalog`는 응답이 올 때까지 그대로 그립니다.
- `Views::accept`: 새 응답의 테마·언어 목록이 각각 실패이고 이전 값이 성공이면 이전 값을 남깁니다(TanStack `case 'error'`). 첫 적재 실패는 이전처럼 오류를 그대로 둡니다.
- 앱 진입 경로(바꾸지 않음): `domains/settings.rs` 973 `observe_theme_revision`(테마 revision), 1135 `invalidate_catalog`(VSIX 테마 저장), 1033 `accept_theme`(편집기 저장·삭제의 `mutated`), 1052·1661 `accept`, `domains/commands.rs` 337·339(창 reload: 무효화 뒤 그 창 `reset_viewport`).
- 동결 remote-web 미러(`browser-editor.rs` 1310·1333·1381의 `invalidate_catalog`)도 같은 의미로 바뀝니다. remote-web 소스는 바꾸지 않았고 Wasm check와 inspection 검사로 확인했습니다(4절).

### 3.2 settings-8 (`settings-view.rs`, `theme-draft.rs`, `theme-edit.rs`)

- 새로 만들기 버튼의 `enabled(is_loaded)`를 없앴습니다. 클릭은 `(settings.theme_id, Mode::Create, message("themeEditor.duplicateNameTemplate"))`로 편집기를 엽니다. 인자 없는 `message`는 `{{name}}`을 그대로 둔 문구를 돌려줍니다(`presentation.rs` 591-601).
- 편집기 적재 계약(lane 지시가 허용한 범위): `Draft::from_resolved`가 Create 모드에서 `create_name`의 `{{name}}`을 읽은 원본 테마 이름으로 바꿉니다(`SOURCE_NAME_PLACEHOLDER`). 자리표시가 없는 이름(카드·사용자 목록의 복제 버튼이 채워 보내는 이름, 기존 검사의 리터럴)은 그대로입니다. 공개 API `from_resolved`·`load_request`에 영어 doc comment를 더했습니다. `Draft::load`(host)와 `LoadRequest::resolve`(remote-web)가 모두 `from_resolved`를 지나므로 두 경로가 같습니다.
- 결과: 원본처럼 이름이 카탈로그가 아니라 읽은 원본 테마에서 옵니다. 카탈로그 요약에 현재 테마가 없을 때 테마 id를 이름으로 쓰던 native 대체도 없어졌습니다.

### 3.3 UI crate 기본 feature `--all-targets`(관찰, 변경 없음)

- 기본 feature `cargo check --all-targets --keep-going`에서 실패한 target은 `settings-shell-profiles`(`Output::traces`, `cfg(any(test, feature = "inspection"))`)와 `workbench`(`ui_scroll::inspection_tracks`, `error_boundary::inject_*`) 두 개입니다. HEAD에서도 같습니다.
- 병합 게이트는 UI crate를 `--features native-host,inspection`으로 실행하므로(`docs/utils/2026-11-03-native-merge-gate.sh` 34행) 게이트에는 영향이 없습니다.
- 처음에는 `Cargo.toml`의 `[[test]] required-features`를 바꿔 고쳤으나, 리뷰 지적대로 2026-12-01 사용자 결정 5번은 배치 31 구조 정리(vendored fork 경로 이동·workspace 통일)의 Cargo 변경만 허락하고 그 밖의 `Cargo.toml` 변경은 30 문서 P22(허락 항목)입니다. 변경을 되돌렸고(`git diff`에 `Cargo.toml` 없음) 고칠지 여부는 메인 결정으로 남깁니다(6절).

### 3.4 31-B6 release 전용 실패 (`native/taide-native-app/src/application-error-boundary-tests.rs`)

원인 조사:

- 검사 사이 공유 상태: 아님으로 판단. 이 검사는 자기 임시 디렉터리·`egui::Context`·tokio runtime·`NativeApplication`을 만들고(`fixture`, `project_rail_tests::launch`), 실패한 단언은 그 앱의 `explorer_search_state.pending_entry_delete`입니다. gate-b6에서 단독·1 thread 실행은 통과했습니다.
- 최적화에서 드러나는 코드 순서 의존: 아님으로 판단. 검사의 입력 시간은 `RawInput.time`이 없어 매 frame `predicted_dt`(1/60초)씩 늘어 build와 관계없이 같습니다(`vendor/egui-input/src/input_state/mod.rs` 374). release에서 달라지는 것은 frame 속도와 host 비동기 작업 완료 사이의 상대 시점입니다.
- 제품 코드의 경쟁(원본 대비 결함): 아님으로 판단. 행 클릭은 선택·tree 초점 요청과 함께 `Action::Open`을 냅니다(`explorer.rs` 1514-1533). 연 파일의 편집기는 대상 pane에서 새로 활성인 탭을 처음 그리는 frame에 초점을 요청합니다(`domains/editor.rs` 6238-6242의 `focus`, 7051-7053에서 `focused` 기록). 문서 적재는 host 왕복 뒤라 비동기입니다. 탐색기 키 처리는 tree 초점이 있을 때만 돕니다(`explorer.rs` 1221·1270-1280). 원본도 같습니다: `src/features/editor/code-editor.tsx` 360-374에서 model을 붙일 때(파일 내용 조회 뒤) `autoFocus && isPathChange`면 `editor.focus()`.
- 검사 결함: 검사는 첫 클릭(327행 이전 단계)이 연 `a.txt` 편집기가 초점을 가져가는 비동기 시점을 기다리지 않고, panic·재시도·재mount 뒤 두 번째 클릭과 Cmd+Backspace를 보냈습니다. debug나 단독 실행에서는 재mount를 기다리는 동안 편집기가 먼저 초점을 가져가 두 번째 클릭이 tree 초점을 되찾지만, release 병렬 실행에서 편집기의 첫 그리기가 두 번째 클릭 frame과 겹치면 초점이 편집기로 가고 삭제 키가 탐색기에 닿지 않습니다(gate-b6 9.2절의 `pending_entry_delete` 없음과 일치).

수정(검사 준비 순서, 제한 시간·건너뛰기 없음):

- 첫 클릭 뒤 "opened editor focus" 단계에서 초점이 편집기 위젯(앱의 `editor_keymap_targets`에 등록된 그 창 위젯 id, 6절 수정에서 "tree가 아닌 아무 위젯"에서 좁힘)으로 옮겨질 때까지 기다리고, 행을 다시 클릭해 선택과 tree 초점을 되찾은 뒤 panic 단계로 갑니다. 이미 활성인 탭이라 다시 연 `Action::Open`은 초점을 옮기지 않습니다.
- panic pass 직전과 재mount 뒤 삭제 키 직전에 "선택이 `a.txt`"·"tree가 초점을 가짐"을 단언합니다. 그래서 panic pass의 "삭제 요청이 버려짐" 단언이 tree에 키가 닿는 조건에서 확인되고(이전에는 편집기가 초점을 가져간 뒤면 공허하게 통과할 수 있었음), 흔들림이 다시 생기면 원인 단계가 메시지로 드러납니다.

## 4. 검증

### 4.1 실행한 명령과 결과

| 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4`) | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets`(수정 전, 기본 feature, `--keep-going`) | 실패: `settings-shell-profiles` 1 오류, `workbench` 16 오류 |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과 |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets`(`Cargo.toml` 수정 뒤, 기본 feature) | 통과. 단 6절 수정에서 그 `Cargo.toml` 변경을 되돌려 이 결과는 더 이상 해당하지 않음(기본 feature는 다시 HEAD와 같은 2 target 실패) |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --test-threads=2 --skip snippet_` | 912 통과, 실패 1: `snippet-parser`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`(worktree에 `node_modules`가 없어 bun oracle이 원본을 못 읽음, 이 묶음과 무관, 이름에 `snippet_`이 없어 skip에서 빠짐) |
| 같은 crate `--test settings-shell-profiles --test theme-portable --test workbench -- --test-threads=2` | 1·3·73 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- native_settings_ 실제_테마_선택_뒤 error_boundary_tests:: string_audit --test-threads=2`(debug) | 22 통과(settings_view 14, 새 실제 App 1, error_boundary 5, string_audit 2) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(경고는 동결 crate 기존 것) |
| `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection -- --test-threads=2` | 53 통과 |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 통과(앱은 첫 실행에서 새 검사 3곳 형식 차이, 고친 뒤 통과) |
| `cargo test --quiet --release --manifest-path native/taide-native-app/Cargo.toml --lib -- error_boundary_tests:: editor_boundary_tests:: --test-threads=2`(31-B6, 4.3절) | 4.3절 |

- 앱 debug 실행 뒤의 변경은 `cargo fmt` 지적 3곳의 줄바꿈뿐이고, 그 뒤 release 실행이 앱 lib 검사 전체(필터와 관계없이 컴파일)를 다시 컴파일해 통과했습니다.
- 필터 없는 앱 전체 검사, 병합 게이트 전체는 실행하지 않았습니다(메인이 병합 때 실행).

### 4.2 새·바뀐 검사

- settings-6: UI 하네스 `native_settings_appearance는_재조회_동안_이전_테마를_그리고_새_응답으로_바꾸며_실패는_이전_목록을_남긴다`(앱 `src/settings-view-tests.rs`; revision 무효화 뒤 다음 frame에 요청이 나가고 대기 문구 없이 번들·사용자 카드와 목록 행이 남음 → 응답의 새 사용자 테마가 카드·목록에 나타남 → `invalidate_catalog` 뒤 재조회 실패에도 마지막 목록 유지 → `reset_viewport`면 새 mount로 대기 문구 3곳). 실제 host 검사 `native_settings_theme는_실제_create_host와_목록갱신_닫힘을_연결한다`에 "저장 뒤 재조회 응답 전까지 이전 목록 유지" 단언 추가. 실제 App `실제_테마_선택_뒤_목록_재조회는_대기_문구_없이_이전_목록을_그리고_새로만들기는_읽은_현재_테마_이름으로_편집기를_연다`(앱 `src/application-settings-panel-tests.rs`; `NativeApplication`에서 Light 카드 클릭 → 테마 전환·revision → 새 목록 요청이 끝날 때까지 매 frame `settings.loading` 없음).
- settings-8: UI 하네스 `native_settings_theme_header의_새로만들기는_목록_대기와_실패에도_눌려_현재_테마로_편집기를_연다`(목록 대기·실패 두 경우 버튼 활성, 클릭 → 현재 테마 Create, 적재된 초안 이름이 `duplicateNameTemplate(원본 이름)`). 기존 `native_settings_theme_header는_…`의 기대값은 그대로 두고 관찰 지점만 요청의 `create_name`에서 적재된 초안 이름(`Panel::opened_draft`)으로 옮겼습니다(이름 계약이 템플릿으로 바뀌어 요청 필드는 더 이상 화면 이름이 아님). 실제 host 검사에 "host가 읽은 원본 테마 이름으로 초안 이름을 만든다" 단언 추가. 위 실제 App 검사의 뒷부분(새로 만들기 → `preview` 이름). UI `tests/theme-portable.rs`에 `{{name}} (copy)` → `Synthetic theme (copy)` 단언 추가.
- 실패 검사 먼저: 위 검사는 구현과 같은 시점에 작성했고, 수정 전 코드로 실행해 실패를 확인하지는 않았습니다. 수정 전 코드에서 실패하는 이유는 코드로 확인했습니다: 무효화가 `catalog = None`이라 다음 frame에 `settings.loading`이 그려지고(settings-6 단언), 버튼이 `enabled(is_loaded)`라 대기·실패 때 `enabled == false`이며(settings-8 단언), `from_resolved`가 `create_name`을 그대로 넣어 `{{name}} (copy)`가 남습니다(theme-portable 단언).

### 4.3 31-B6 release 실행

명령: `cargo test --quiet --release --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir … -- error_boundary_tests:: editor_boundary_tests:: --test-threads=2`(gate-b6 9.2절과 같은 대상 16개, 앱 `[profile.release]`).

| 실행 | 결과 |
| --- | --- |
| 수정 전 순서 + 진단 단언만 추가(두 번째 클릭 뒤 선택·tree 초점 단언), release 2 thread, 1회 | 16 통과(이번 실행에서는 흔들림이 재현되지 않음) |
| 수정 뒤, debug 2 thread(4.1절 앱 lib 실행에 포함) | 통과. 새 `step_until("opened editor focus")`가 끝났다는 것은 첫 클릭 뒤 초점이 비동기로 tree에서 다른 위젯으로 옮겨진다는 직접 확인 |
| 수정 뒤, release 2 thread, 3회 | 3회 모두 16 통과 |

- 판단의 한계: gate-b6의 실패(2회 중 2회)는 이번 lane에서 직접 재현하지 못했습니다(수정 전 순서로 1회 실행해 통과). 원인은 4.1절의 실행 근거(첫 클릭 뒤 비동기 초점 이동이 실제로 일어남)와 3.4절의 코드 근거로 판단한 것이고, 수정은 그 시점을 기다려 경쟁 자체를 없앴습니다. 흔들림이 다시 나면 새 단언("the remounted tree holds focus…", `focused=` 값 포함)이 어느 단계인지 보여 줍니다.
- 이 검사의 비동기 초점 이동은 원본과 같은 제품 동작이므로(3.4절) 제품 코드는 바꾸지 않았고 재현 검사도 더하지 않았습니다(지시: 검사 결함이면 검사 준비 순서 수정).

## 5. 남은 범위와 원본과 다르게 둔 점

- (6절 수정에서 닫음) 첫 적재가 실패하면 native는 Appearance 자리에 오류 문구를 그리고 원본은 빈 목록(`data = []`)을 그렸습니다.
- `tests/workbench.rs` 2579행 `let mut choose` 경고(불필요한 `mut`)는 HEAD에도 있는 기존 경고입니다. 이 묶음에서 고치지 않았습니다.
- 영역 문서 `15-remaining-settings.md`에는 settings-6·8 절이 없어 덧붙일 곳이 없습니다. 31-B6과 UI `[[test]]` 정리는 기능표 대상이 아닙니다.

## 6. 수정(followups-4 lane 리뷰 반영, 2026-12-03)

### 6.1 차단: UI `Cargo.toml` 변경(허락 범위 밖) — 되돌림

- 리뷰 지적이 맞습니다. 2026-12-01 사용자 결정 5번은 배치 31 구조 정리(vendored fork 경로 이동, workspace 통일)의 Cargo 변경만 허락하고, 그 밖의 `Cargo.toml`·`Cargo.lock` 변경은 `30-pending-permissions.md` P22 허락 항목입니다. `workbench`의 `required-features`에 `inspection`을 더하고 `settings-shell-profiles` `[[test]]`를 새로 등록한 변경은 그 어느 쪽도 아니었습니다.
- `native/taide-native-ui/Cargo.toml`을 HEAD와 같게 되돌렸습니다(`git diff`에 `Cargo.toml` 없음, `Cargo.lock`도 그대로). 1절 표의 "UI `--all-targets` 기본 feature 통과" 행과 3.3절·4.1절의 해당 주장은 "관찰만"으로 고쳤습니다.
- 남는 관찰: UI crate를 기본 feature로 `cargo check --all-targets` 하면 `settings-shell-profiles`·`workbench` 두 test target이 컴파일되지 않습니다(HEAD 기존 상태). 병합 게이트는 `--features native-host,inspection`으로 실행하므로 영향이 없습니다. 고칠지 여부는 needsUserDecision으로 넘깁니다.

### 6.2 과대 판정: settings-6 첫 적재 실패의 오류 문구 — 닫음

- 원본: `settings-appearance-section.tsx` 33 `data: themes = []`, `src/app/query-client.ts` 12 `retry: 0`이라 첫 조회가 실패하면 곧바로 `isPending = false`, `themes = []`입니다. `ThemePicker`는 빈 배열에서 그룹마다 `null`(`src/features/settings/theme-picker.tsx` 30)이고, `CustomThemeList`는 `themeEditor.noCustomThemes`(`src/features/theme/custom-theme-list.tsx` 16)입니다. 오류 문구는 그리지 않습니다.
- native: `settings-view.rs` `appearance`의 `Some(Err(error))` 분기가 `error.to_string()`(카탈로그 키가 아닌 원문)을 그렸습니다. 이 분기를 빈 목록과 같게(아무것도 그리지 않음) 바꿨습니다. 사용자 테마 목록은 이미 실패를 빈 목록으로 다뤄 `noCustomThemes`를 그립니다(변경 없음).
- 검사(실패 → 구현 순서 확인): 새 UI 하네스 `native_settings_appearance의_첫_목록_실패는_오류_문구_없이_원본처럼_빈_테마_목록과_사용자_테마_없음을_그린다`(앱 `src/settings-view-tests.rs`; 첫 응답이 테마 실패면 오류 원문·`settings.loading`·TAIDE/번들 그룹 제목이 없고 `noCustomThemes` 하나). 구현을 잠시 이전 분기로 되돌려 실행하면 "useQuery leaves `data = []` …" 단언에서 실패하고, 되살리면 통과함을 확인했습니다.
- 실제 앱 경로: Settings 패널 → `Views::show` → `appearance`(기존 `native_settings_` 실제 App·host 검사가 같은 경로, 4.1절). 첫 적재 실패를 실제 App에서 만드는 주입 포트는 없어 UI 하네스(앱 lib의 실제 `Views`)로 확인했습니다.
- 범위 밖 관찰: 언어 구역(`settings-view.rs` `Some(Err(error))`, 1535행 부근)도 첫 적재 실패에 오류 원문을 그립니다. 원본 `settings-language-section.tsx` 21도 `locales = []`로 빈 `LanguagePicker`입니다. settings-6 행이 아니라 바꾸지 않았습니다(언어 picker 행의 후속 후보).

### 6.3 과대 판정: 31-B6 "해결" — "완화(미재현)"으로 낮춤, 대기 조건 좁힘

- gate-b6의 release 실패(2회 중 2회)는 이 lane에서 재현하지 못했고, 수정은 코드 읽기와 debug 실행 근거의 검사 순서 변경입니다. 그래서 상태를 "완화(미재현)"으로 적었습니다(1절 표, gate-b6 QA 갱신 줄).
- 리뷰 비차단 지적대로 "opened editor focus" 대기는 "tree가 아닌 아무 초점"이면 끝나 다른 위젯이 잠깐 초점을 가지면 일찍 끝날 수 있었습니다. 초점 id가 앱 `editor_keymap_targets`(편집기 위젯과 그 초점 id를 그 frame에 등록하는 표, `domains/editor.rs` 7027-7037)에 있을 때만 끝나도록 좁혔습니다. `step_until`은 `application`을 넘기지 않아 이 한 곳만 같은 deadline 반복을 직접 썼습니다.

### 6.4 비차단 반영과 남긴 것

- `{{name}}` 이중 치환(카드·사용자 목록 복제 버튼이 이미 치환한 이름을 넘기고 `Draft::from_resolved`가 다시 `{{name}}`을 치환): 사용자 테마 이름에 `{{name}}` 글자가 그대로 들어 있을 때만 생깁니다(원본 i18next는 값 안의 자리표시를 다시 치환하지 않음). 고치려면 복제 버튼들이 템플릿을 넘기도록 바꾸고 그 요청 이름을 단언하는 기존 검사 4개 파일(`settings-view-tests.rs`·`settings-sections-view-tests.rs`·`application-settings-plugins-tests.rs`·`application-settings-panel-tests.rs`)의 관찰 지점을 옮겨야 해 이번 수정에서는 하지 않았습니다(남은 차이).
- 실패 검사 순서(결정 1): 이번 수정의 새 검사는 구현을 잠시 되돌려 실패를 확인한 뒤 통과시켰습니다(6.2). 앞선 4.2절 검사들은 여전히 코드 근거로만 실패 이유를 확인했습니다.

### 6.5 수정 뒤 실행한 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-4`)

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과(기존 경고만) |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --test-threads=2 --skip snippet_ --skip 설치된_monaco` | 913 통과, 실패 0(lib 386, workbench 74 포함) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(기존 경고만) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- shell_layout_tests error_boundary_tests native_settings_ 실제_테마_선택_뒤 terminal_fonts editor_fonts terminal_surface::tests string_audit tab_menu_tests tab_drag_tests auxiliary_window_tests shell_dialogs_tests explorer_search_tests editor_boundary_tests tab_boundary_tests project_rail_tests domains::shell:: shell_keymap settings_panel_tests --test-threads=2 --skip <휴지통 검사 3개>` | 190 통과 |
| 같은 앱 lib, 구현을 되돌린 상태로 `-- native_settings_appearance의_첫_목록_실패는` | 1 실패(기대한 실패), 되살린 뒤 위 실행에서 통과 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(동결 crate 기존 경고만) |
| `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection -- --test-threads=2` | 53 통과 |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 처음에 새 검사 코드만 형식 차이, `cargo fmt` 적용 뒤 다시 `--check` 실행해 둘 다 차이 없음 |
| `cargo test --quiet --release --manifest-path native/taide-native-app/Cargo.toml --lib -- error_boundary_tests:: editor_boundary_tests:: --test-threads=2` | 실행하지 못함: release 재컴파일이 6분을 넘겨 다른 lane CPU 부하를 줄이려고 중단(결과 없음). 좁힌 대기 조건은 debug 2회 실행(위 79·190개 실행)에서 통과. 앞선 라운드의 release 3회 통과는 좁히기 전 조건 기준. 메인 병합 게이트의 release 실행이 다음 확인 지점 |
