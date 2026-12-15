# fix-desktop-5 lane 1/2 (settings): 설정 화면 위젯 id, snippet 원격 API, 설정 글꼴 목록

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/fix-desktop-5`(브랜치 `lane/fix-desktop-5`), cargo target `TAIDE-lanes/targets/fix-desktop-5`
- 시작 상태: `git status` 깨끗함(미커밋 변경 없음), HEAD `505ca224`
- 대상 ID: d5-settings-widget-ids, d5-snippet-remote-api, d5-font-list

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| d5-settings-widget-ids | partial(증거). AI 모델 칸·토큰 입력칸: fixed(올바른 단언의 수정 전 실패 확인). 테마 grid: 코드는 고쳤지만 올바른 단언의 수정 전 실패를 보지 못함(2.4절 블록의 테마 FAILED는 잘못된 단언의 실패라 증거 아님). 메인이 `505ca224`의 `settings-view.rs`로 1회 실행하면 확정(8·10절) | `native/taide-native-ui/src/settings-sections-view.rs`(AI 모델 칸, 토큰 입력칸), `native/taide-native-ui/src/settings-view.rs`(테마 grid, 상수 `SCOPE_AUTO_IDS`·`THEME_GROUPS`), `native/taide-native-ui/src/settings-sections-view-tests.rs`(검사 3개) | UI `settings_view::sections_view::tests::ai_프롬프트_연필은_모델_목록이_도착한_프레임의_누름도_받는다`, `…ai_토큰_입력은_저장_상태가_도착한_프레임의_누름도_받는다`, `…테마_만들기_버튼은_테마_목록이_도착한_프레임의_누름도_받는다` |
| d5-snippet-remote-api | fixed | `native/taide-native-ui/src/snippet-catalog.rs`(`Catalog::disconnected`·`reconnect` 삭제, 검사 단절 부분 삭제·이름 변경), `native/taide-native-ui/src/settings-view.rs`(`Views::reconnect_snippets`·`disconnect_snippets` 삭제), 기능표 explorer-search-13 문장 | UI `snippet_catalog::tests::앱_전체_snippet_catalog는_관찰자_중복_신선도_실패_변경_세대를_보존한다` |
| d5-font-list | fixed | `native/taide-native-app/src/settings-ports.rs`(`font_families`, 기본 포트), `native/taide-native-app/src/settings-ports-tests.rs`(검사 2개), `native/taide-native-app/src/ui-fonts.rs`(검사 할당 계수기 공개 범위만) | 앱 lib `settings_ports::tests::설정_글꼴_목록은_db_face의_모든_family_이름을_바이트_순서로_한번씩_세우고_같은_이름의_face가_하나라도_고정폭이면_고정폭이다`, `settings_ports::tests::설정_글꼴_목록은_넘겨받은_글꼴_db의_face에서_만들고_글꼴_파일을_다시_읽지_않는다`(10절에서 이름 변경). 기본 포트 배선(`Ports::default()`가 시작 DB를 넘김)을 지키는 검사는 없음(8절 부채) |

버그 기록: `docs/bug/2026-12-14-native-settings-async-widget-ids.md`, `docs/bug/2026-12-14-native-settings-font-list-full-read.md`.

## 2. d5-settings-widget-ids

### 2.1 판단 기준과 egui 근거

- egui는 누름을 직전 프레임의 위젯 사각형으로 hit test해 `potential_click_id`를 정하고, 놓을 때 그 id를 `clicked`로 줍니다(`native/vendor/egui-input/src/interaction.rs` 158~187행). 이번 프레임에서 그 id로 만들어진 위젯이 `clicked()`를 받습니다.
- 자식 `Ui`의 `id()`는 부모 `id`와 salt로 정해지지만(`ui.rs` 251~259행 `stable_id`), 자식의 자동 id 카운터는 `unique_id = stable_id.with(부모 카운터)`에서 시작합니다(256·260행). `scope`·`push_id`·`allocate_ui_with_layout`은 내용과 무관하게 부모 카운터를 1 쓰고(2207~2219행, 1268~1279행, 1335~1352행), `Frame::show`는 2를 씁니다. 그래서 앞쪽 형제가 상태마다 다른 수의 자동 id를 쓰면 그 뒤의 자동 id 위젯(버튼, `TextEdit`)은 `push_id`·`scope` 안에 있어도 id가 바뀝니다. 명시 id(`Id::new((ui.id(), ..))`, `make_persistent_id`)를 쓰는 위젯(설정 스위치, 언어 combo, sync 토큰 입력)은 바뀌지 않습니다.
- 판단 질문: "비동기로 도착하는 상태에 따라 앞쪽 위젯의 자동 id 소비가 바뀌고, 그 뒤에 원본에서 DOM이 그대로이고 자리도 그대로인 누를 수 있는 위젯이 자동 id로 있는가".

### 2.2 section별 표 (`settings-sections-view.rs`, 그리고 같은 설정 화면의 `settings-view.rs`·`settings-code-view.rs`)

| section | 비동기 상태와 앞쪽 위젯 | 뒤쪽 누를 수 있는 위젯 | 판정 |
| --- | --- | --- | --- |
| Interface: CLI 행(`cli_row`) | `cli_status`. 행은 `allocate_ui_with_layout`(부모 +1 고정). 행 안 오른쪽부터 조회중·미설치 `[설치#0]`, 설치됨 `[해제#0]`, 끊어진 링크 `[해제#0, 설치#1]` | 상태 버튼 자신뿐 | 해당 없음. 살아남는 설치 버튼은 끊어진 링크 상태에서 자리도 바뀝니다(원본 `agent-cli-status-row.tsx` 39~50도 설치 왼쪽·해제 오른쪽). 그 자리를 누르면 브라우저도 새로 온 해제 버튼을 누르므로 원본과 같습니다 |
| Interface: hooks 프로젝트 행(`hook_project_row`) | `hooks_status`. 행마다 `push_id(project)`·Frame 안. 조회중 label, 설치됨 `[해제, label]`, 미설치 `[설치]` | 상태 버튼 자신뿐, 뒤는 프로젝트 이름 label | 해당 없음 |
| Interface: hooks 사용자 행(`hook_user_row`) | 힌트 줄 수가 `cli_status`·`hooks_status`에 따라 2~3 | 스위치(명시 id `Id::new((ui.id(), "switch-label"))`, `settings-view.rs` `switch_lines`) | 해당 없음 |
| Interface 나머지 | hooks 목록 `scope`(+1), IDE 스위치(명시 id) | 스위치 | 해당 없음 |
| AI: 모델 칸 | 선택 provider 미설정·조회중 0, 오류·빈 목록 `small` 1, 목록 `option_row`(`push_id`) 1 | 프롬프트 3행 연필(`tooltip_icon_button` 안 `egui::Button`, 자동 id), auto-tab 스위치(명시 id) | **해당**. 연필 3개 id가 모델 응답 프레임에 바뀜 |
| AI: 토큰 행(`token_input`) | `ai_tokens`의 저장 여부. 오른쪽부터 저장됨이면 `[해제#0, 저장#1, 입력#2]`, 아니면 `[저장#0, 입력#1]` | 입력칸(`TextEdit`, 자동 id), 저장 버튼 | **해당**(입력칸). 원본 입력칸은 DOM·왼쪽 자리 그대로(`ai-provider-token-row.tsx` 42~57). 저장 버튼은 원본에서도 해제가 생기면 왼쪽으로 밀리므로 그대로 둠 |
| AI: oMLX 행 | 해제 버튼 항상 있음(`has_clear = true`) | 없음 | 해당 없음 |
| LSP | 조회중 `small` 뒤 return, 목록이면 `scope`. 행마다 `push_id(server)` 안에서 진행률·힌트가 바뀜 | 행 안 복사 버튼은 진행 중에 사라졌다 실패·취소 뒤 새로 생김. 살아남은 채 id만 바뀌는 전이 없음(`settings-sections-data.rs` 946~964행: 실패 progress는 다음 설치까지 남고, 취소·오류는 active일 때만 지움) | 해당 없음 |
| Plugins | 앞 lane이 `scope`로 고침 | — | 해당 없음(앞 lane 검사 `plugins_버튼은_목록이_도착한_프레임의_누름도_받는다` 이번 실행에서도 통과) |
| Sync | 연결 여부로 화면 전체가 바뀜(미연결 화면과 연결 화면의 위젯이 서로 다름). 연결 화면 머리의 `remoteNewer` 배지는 `allocate_ui_with_layout` 안 | 미연결: 연결 버튼(그 줄 첫 위젯)·토큰 입력(`id_salt`), 연결: 업로드·다운로드·해제(별도 자식 줄의 첫 위젯들) | 해당 없음 |
| Notifications·Performance | 비동기 상태 없음 / 읽기 결과 블록은 버튼 뒤 | — | 해당 없음 |
| Appearance: 테마 grid(`settings-view.rs` `appearance`) | 카탈로그 조회중 `label` 1, 실패 0, 목록이면 비어 있지 않은 그룹 수(실제 `theme_list`에서 2)만큼 `scope` | 사용자 테마 헤더의 "새로 만들기"(`ui_button::show`, 자동 id)·"폴더 열기" | **해당** |
| Language | 조회중 `label` 1, 목록이면 `allocate_exact_size` 1(글자는 `text` painter, combo는 명시 id `make_persistent_id("language")`) | 폴더 열기 버튼 | 해당 없음(목록이 닫힌 상태 기준 소비 수 같음. 목록을 연 채 카탈로그가 다시 오는 경우는 보지 않음) |
| Editor·Terminal 글꼴 picker, shell profile(`settings-code-view.rs`) | 조회중 `hint`(label 1), 목록이면 `push_id`·`scope` 1 | 뒤 스위치·숫자·옵션 | 해당 없음(소비 수 같음) |

설정 밖 같은 모양 후보(UI crate `rg -l "Status::Pending|\.loading\"|Loading"`, 설정 파일 제외). 고치지 않았고 뒤에 누를 수 있는 자동 id 위젯이 있는지는 확인하지 않았습니다.

| 파일:줄 | 상태 |
| --- | --- |
| `native/taide-native-ui/src/git-commit-detail.rs` 227 | commit detail 조회중 문구 |
| `native/taide-native-ui/src/git-history.rs` 236 | history 조회중 문구 |
| `native/taide-native-ui/src/welcome.rs` 23·65 | `Recent::Loading` |
| `native/taide-native-ui/src/command-palette.rs` 824·953·976·1028 | 팔레트 목록 조회중 문구 |
| `native/taide-native-ui/src/editor-documentation.rs`, `editor-completion.rs` | 문서·완성 조회중 상태 |

### 2.3 수정

- AI 모델 칸: 조회중(`Status::Pending`)과 미설정(`else`)에서 `ui.skip_ahead_auto_ids(SCOPE_AUTO_IDS)`로 자리 1개를 채웁니다. 오류·빈 목록(label 1)과 목록(`push_id` 1)은 그대로 1이라 모든 상태가 1입니다. 그리는 것은 바뀌지 않습니다.
- 토큰 입력칸: `TextEdit::id_salt(placeholder)`. 두 provider 행은 `push_id(label)`로 갈리고 oMLX 행의 다른 입력칸(base URL)과는 salt가 다릅니다.
- 테마 grid: 그룹 3칸(`THEME_GROUPS`)이 각각 `scope` 1 또는 건너뛰기 1입니다. 조회중은 `scope(label)` 1 + 건너뛰기 2, 실패는 건너뛰기 3. 원본은 `isThemesPending ? loading : <ThemePicker>` 한 자리(`settings-appearance-section.tsx` 40~49)이므로 뒤 형제(스위치, 헤더)가 그대로입니다. 배치 확인: 바뀐 것은 자동 id 카운터뿐이고 `skip_ahead_auto_ids`는 배치를 쓰지 않습니다(`ui.rs` 901~904행). 같은 파일의 기존 테마·목차·대화상자 검사가 모두 통과했습니다(4절).
- 상수 `SCOPE_AUTO_IDS = 1`(`scope` 하나가 쓰는 자동 id 수)을 `settings-view.rs`에 두고 하위 모듈 `sections_view`가 씁니다.

### 2.4 실패 검사 → 통과 기록

UI crate `--features native-host,inspection --lib -- 도착한_프레임의_누름도_받는다`(공통 꼬리 생략):

```
고치기 전:
ai_프롬프트_연필은_모델_목록이_도착한_프레임의_누름도_받는다 --- FAILED
  left: None  right: Some((Prompt { id: InlineEditDefault }, "Inline Edit Prompt"))  (models=Ok([AiModelInfo { model_id: "m1", .. }]))
ai_토큰_입력은_저장_상태가_도착한_프레임의_누름도_받는다 --- FAILED
  left: ""  right: "typed"
테마_만들기_버튼은_테마_목록이_도착한_프레임의_누름도_받는다 --- FAILED   is_listed=true
  (이 테마 실패는 잘못된 단언 output.open.is_some()의 실패라 수정 증거가 아님. 아래 첫 문단)
test result: FAILED. 1 passed; 3 failed   (통과 1 = 앞 lane의 plugins 검사)

고친 뒤:
test result: ok. 4 passed; 0 failed
```

- 테마 검사의 고치기 전 실패는 증거로 쓰지 않습니다. 그때 단언은 `output.open.is_some()`이었는데, `Views::show_with_host`가 같은 프레임에 `output.open.take()`로 편집기를 열어(`settings-view.rs` 713행) 수정 여부와 무관하게 실패하는 단언이었습니다. 단언을 "편집기가 열렸고 `theme_error`가 없다"로 고친 뒤에는 제품 코드를 되돌릴 수 없어(04 문서 1.3) 올바른 단언의 고치기 전 실패는 확인하지 못했습니다. 대신 수정 뒤 임시 진단(지움)에서 카탈로그 도착 전후 `create-theme` trace id가 같음을 확인했고, 고치기 전 소비 수(조회중 1, 목록 2)는 코드로 셌습니다.
- 검사는 실제 진입 경로 `Views::show_with_host`(앱 `AppSurfaces::show_settings_tab`이 부르는 함수)로 그리고, 응답은 `Data::accept`(`Reply::AiModels`·`Reply::AiTokens`)와 `Views::accept`(카탈로그, 테마 목록은 `taide_runtime::theme_actions::theme_list`가 만든 값)로 넣습니다. 앞 lane plugins 검사와 같이 "조회중 프레임에서 위치를 읽고, 응답을 넣고, 그 위치를 누르는" 순서입니다. AI 모델 검사는 목록·빈 목록·오류 세 경우, 테마 검사는 목록·실패 두 경우를 지납니다. 토큰 검사는 누른 프레임에 해제 버튼이 2개(OllamaCloud + oMLX)임을 단언해 응답이 그 프레임에 도착했음을 확인합니다.

## 3. d5-snippet-remote-api

- 호출처 재확인(지우기 전): `rg -n "\.disconnected\(|\.reconnect\(|reconnect_snippets|disconnect_snippets|fn disconnected|fn reconnect" native/taide-native-ui native/taide-native-app native/taide-native-editor` → `snippet-catalog.rs` 정의 194·207, 검사 354·363, `settings-view.rs` 413~419(정의만, 호출 없음). 나머지 `reconnect` 4건(`application-typescript-tests.rs` 35 `reconnect` 함수, `git-claude-diff.rs` 206 `reconnect`, `domains/*`의 `reconnect_*`)은 다른 타입의 메서드입니다. rw-removal-2 QA 4.1절 표와 같습니다.
- 지운 것: `Catalog::disconnected`(오류 문구 "remote snippet catalog connection is closed"), `Catalog::reconnect`, `Views::reconnect_snippets`, `Views::disconnect_snippets`.
- 검사: 352~364행(`invalidate` → `disconnected` → 늦은 응답 거절 → `reconnect`)을 지우고 마지막 단언을 `catalog.invalidate(); let pending = catalog.next_read().unwrap(); drop(catalog); assert!(!pending.is_active());`로 유지(4.1절 방법). 이름에서 "와_단절"을 빼 `앱_전체_snippet_catalog는_관찰자_중복_신선도_실패_변경_세대를_보존한다`.
- `Views::accept_snippet_observers`는 `observe_snippet_list`·`accept_snippet_catalog`가 계속 부릅니다(`rg -n accept_snippet_observers`: 정의 414, 호출 387·403). dead code 경고 없음(UI clippy 종료 0).
- 지운 뒤 `rg`(위 패턴 + `remote snippet catalog`, `세대와_단절`)는 다른 타입의 `reconnect` 2건만 찾습니다. 제품 동작 변경이 없는 원격 전용 API 삭제라 "실패 검사 먼저"는 해당하지 않습니다. 남긴 검사는 UI `--lib -- snippet_catalog::tests` 1 통과, `-- snippet_`(lib의 snippet 검사 3개) 3 통과. UI crate 전체 실행은 `--skip snippet_` 때문에 이 검사를 빼므로 따로 실행했습니다.
- 기능표 explorer-search-13의 "원격 브라우저 클라이언트의 탐색기 행(`remote-surfaces.rs` 655 `show_with_icons`)도 함께 고칩니다" 문장을 지금 상태(행 자체가 전역 설정과 무관하게 선택을 끔, 원격 파일은 삭제됨)로 고치고, 검사 설명의 "원격 context"를 "전역 label 선택을 켠 context"로, 끝의 "원격은 브라우저 실기 필요."를 지웠습니다. UI 검사 `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_…`는 이름에 "원격"이 남았지만 데스크톱 행이 전역 설정 없이도 선택을 끄는지 보는 검사라 남깁니다(이름 변경은 범위 밖).

## 4. d5-font-list

### 4.1 원본과 지금 native가 목록을 만드는 방법

| 단계 | 원본(TS·Tauri) | native 바꾸기 전 | native 바꾼 뒤 |
| --- | --- | --- | --- |
| face 출처 | Tauri `font_list`(`src-tauri/src/domain/font/commands.rs` 13) → `taide_font::service::list_families` → 새 `Database` + `load_system_fonts`(파일 통째 읽기) | 같은 함수(`settings-ports.rs` 기본 포트) | 시작 때 만든 `system_fonts::database()`(macOS: 같은 디렉터리·순회 규칙, 메타데이터 표만 읽음, fix-desktop-3에서 face 1,009개 동일 확인. 그 밖 OS: 예전 그대로 `load_system_fonts`) |
| family 규칙 | `crates/taide-font/src/service.rs` 34~48: 모든 face의 `families` 전부(언어별 이름 포함), `BTreeMap<String, bool>` → 바이트 순 정렬·중복 제거, `monospaced`는 같은 이름 face들의 OR | 같음 | 같음(`settings_ports::font_families`가 같은 규칙을 앱에 둠) |
| 캐시 | 프로세스 수명 `OnceLock`(첫 요청 때 1회 스캔) | 같음 | DB가 프로세스 수명 `OnceLock`. 목록은 요청마다 DB face에서 새로 모음(약 81KB 할당) |
| 화면 | `font-picker.tsx` 24: `monospaceOnly`면 `font.monospaced`만, 순서는 받은 그대로 | `settings-code-view.rs` 1294: 같음 | 바꾸지 않음 |

화면이 쓰는 속성은 `name`·`monospaced`와 순서뿐입니다(`FontFamily { name, monospaced }`). 공용 crate가 다른 규칙으로 family를 고르는 경우는 없어 needsUserDecision에 올리지 않았습니다.

### 4.2 구현

- `settings_ports::font_families(database: &Database) -> Vec<FontFamily>`(위 규칙), 기본 포트 `font_families: Arc::new(|| font_families(&crate::system_fonts::database()))`. 공용 crate `crates/taide-font`는 바꾸지 않았습니다(메인 채택 결정 (가)안).
- 앱이 `taide_font`를 더는 쓰지 않아 `cargo check`가 `warning: unused dependency taide-font`(Cargo.toml 77행, `cargo::unused_dependencies`)를 냅니다. 의존 삭제는 Cargo.toml·Cargo.lock 변경이라 하지 않았습니다(needsUserDecision).
- 실제 앱 경로: `main.rs` → `NativeApplication::new` → `sections_ports: Arc::new(settings_ports::Ports::default())`(`application.rs` 648) → 설정 글꼴 picker의 `ReadSettingsResource { Kind::Fonts }`(`domains/settings.rs` 1626) → 작업자 `run_blocking_result("native-settings-fonts")`(334~341) → `(ports.font_families)()` → `font_families(&system_fonts::database())`. 시작 경로(`terminal_fonts::load`)가 이미 DB를 만들었으므로 목록 요청은 글꼴 파일을 읽지 않습니다.
- 검사 할당 계수기: 앞 lane이 넣은 `ui_fonts::tests::allocation::measured`를 다시 썼습니다. 다른 모듈에서 부르려고 `ui-fonts.rs`의 `mod tests` → `pub mod tests`, `mod allocation` → `pub(crate) mod allocation`, `Usage`·필드·`measured`를 `pub(super)` → `pub(crate)`로 바꿨습니다(전역 할당기는 그대로 하나). 처음에 `pub(crate) mod tests`로 했더니 앱 `string_audit`가 검사 모듈을 제품 코드로 읽어 `"Semibold fixture"`를 위반으로 잡았습니다(`string-audit-tests.rs` 38~58행은 `#[cfg(test)]` 다음 줄이 `mod `·`pub mod `일 때만 검사 모듈로 건너뜀). `pub mod tests`로 바꿔 통과했습니다.

### 4.3 실패 검사 → 통과 기록

아래 블록의 검사 이름은 첫 작성 때 이름(`…설정_글꼴_목록은_시작_때_만든_글꼴_db에서_…`)입니다. 10절에서 `…설정_글꼴_목록은_넘겨받은_글꼴_db의_face에서_만들고_글꼴_파일을_다시_읽지_않는다`로 바꿨습니다. 고치기 전 실패의 수치(2,200,952,600 B)는 예전 구현이 DB 인자를 무시하고 실제 시스템 글꼴을 읽은 1회 실행 값이라 저장소 검사로 재현되지 않습니다. 남긴 검사가 재현하는 것은 fixture 글꼴 2개(각 1MiB 초과)의 DB에서 목록 할당이 1MiB 이하라는 것뿐입니다.

```
cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib … -- settings_ports::tests::설정_글꼴_목록은_시작_때_만든_글꼴_db에서 --test-threads=1
고치기 전(새 함수를 먼저 예전 동작 = taide_font::service::list_families 로 만든 상태):
  panicked at src/settings-ports-tests.rs:120:5: font list allocated 2200952600 bytes and held 192434744 bytes at once
  test result: FAILED. 0 passed; 1 failed

cargo test … -- settings_ports::tests::설정_글꼴_목록은 --test-threads=1
고치기 전: 규칙 검사 FAILED(left = 이 기기 실제 시스템 family 목록, right = [("Alpha", true), ("Zeta", true), ("alpha", false), ("제타", false)])

고친 뒤: cargo test … -- settings_ports::tests:: --test-threads=2 → 3 passed; 0 failed(기존 알림 검사 1 + 새 2)
```

- 고치기 전 실패는 새 함수 `font_families`를 먼저 예전 동작(공용 crate 호출, DB 인자 무시)으로 만들고 검사를 쓴 순서로 얻었습니다(fix-desktop-3 QA 6.1과 같은 방식, 되돌림 아님). 그 실행은 실제 시스템 글꼴을 읽기 전용으로 읽었고(이 lane 예외), 고친 뒤의 남긴 검사는 주입 DB(규칙 검사)와 주입 fixture 디렉터리(할당 검사)만 씁니다.
- 할당 검사 첫 작성은 이름 집합 단언을 할당 단언 앞에 두어, 고치기 전 실행이 이름 단언에서 먼저 멈췄습니다. 이름이 말하는 동작(파일을 다시 읽지 않음)을 먼저 단언하도록 순서를 바꿔 위 실패를 얻었습니다. 또 두 검사를 한 프로세스에서 돌리면 규칙 검사가 공용 crate의 `OnceLock` 스캔을 먼저 채워 할당 검사가 복제만 재므로, 고치기 전 할당 실패는 단독 실행으로 확인했습니다(고친 뒤에는 공용 crate를 부르지 않아 순서와 무관).
- 규칙 검사 기대값은 구현 출력이 아니라 원본 규칙(`crates/taide-font/src/service.rs` 34~48)에서 손으로 유도했습니다: 언어별 이름 포함, 대문자가 소문자보다 앞(바이트 순), 한글 이름은 끝, 같은 이름의 face가 고정폭·비고정폭 순서 어느 쪽이든 고정폭, 빈 DB는 빈 목록. face는 egui 내장 글꼴을 fontdb가 실제로 해석한 `FaceInfo`에서 `families`·`monospaced`만 바꿔 넣었습니다.

### 4.4 실제 시스템 진단(임시 검사, 1회 실행 뒤 지움)

이 lane 예외(실제 시스템 글꼴 목록과 파일을 읽기 전용으로 읽는 임시 검사)로 `temp_diag_real_font_list`를 넣어 `--nocapture`로 1회 실행하고 지웠습니다(`grep -rn "temp_diag\|TEMP_DIAG\|eprintln"` 대상 3파일 결과 없음).

아래 표의 값은 모두 지운 임시 검사 1회의 이 기기 값입니다. 저장소 검사로 재현되지 않고, 검사 통과 수와 같은 등급의 근거가 아닙니다(기능표 shell-100·settings-24, `20-gates-31-33.md` 31-B4 갱신 줄에 같은 단서를 붙였습니다). 실제 앱에서의 확인은 7절 실기 항목과 31-B4 실측입니다.

| 항목 | 값 |
| --- | ---: |
| 시작 DB 생성(`system_fonts::database()`, 시작 때 이미 치르는 비용) 할당 합 / 동시 최대 | 5,385,341 B / 361,119 B |
| face 수 | 1,009 |
| 새 기본 포트 `(Ports::default().font_families)()` 할당 합 / 동시 최대 | 81,228 B / 61,615 B |
| 예전 `taide_font::service::list_families()` 할당 합 / 동시 최대 | 2,200,952,600 B / 192,434,744 B |
| family 수 / 고정폭 | 678 / 13 |
| 새 목록 == 예전 목록(이름·순서·고정폭 전부) | true |

## 5. 검증

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-5`.

| 명령 | 결과 |
| --- | --- |
| 기준(고치기 전) UI crate `--features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | lib 499 + 통합 537 = 1036 통과, 0 실패(lib 3 filtered, 통합 31 filtered) |
| 기준(고치기 전) 앱 lib `-- settings system_fonts ui_fonts terminal_fonts editor_fonts font_preview string_audit --test-threads=2` + 휴지통 `--skip` 3개 | 112 통과, 0 실패, 1249 filtered out |
| UI crate 같은 명령(고친 뒤) | lib 502 + 통합 537 = 1039 통과, 0 실패(새 검사 3개만큼 증가) |
| UI `--lib -- snippet_catalog::tests` / `--lib -- snippet_` | 1 통과 / 3 통과 |
| 앱 lib 같은 필터(고친 뒤 1차) | 113 통과, 1 실패(`string_audit`, 4.2절 `pub(crate) mod tests` 원인) |
| 앱 lib 같은 필터(고친 뒤 2차, `pub mod tests`) | 114 통과, 0 실패, 1249 filtered out(새 검사 2개만큼 증가). `string_audit` 포함 |
| 앱 lib `-- settings_ports::tests:: --test-threads=2` | 3 통과 |
| `cargo check --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 종료 0(vendor 경고만) |
| `cargo clippy --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets --no-deps -- -D warnings` | 종료 0 |
| `cargo check --quiet …/taide-native-app/Cargo.toml --all-targets` | 종료 0. 경고: vendor 기존 경고와 새 `unused dependency taide-font`(4.2절) |
| `cargo clippy --quiet …/taide-native-app/Cargo.toml --all-targets --no-deps -- -D warnings` | 종료 0(같은 cargo 경고) |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` | 종료 0 |
| `cargo fmt --manifest-path …/taide-native-app/Cargo.toml -- --check` | 처음 종료 1(새 검사 2곳 줄바꿈), rustfmt 모양으로 고친 뒤 종료 0 |

실행하지 않은 것: UI `tests/snippet-parser.rs`·`snippet-session.rs`의 monaco oracle(worktree에 node_modules 없음, 이 lane 변경과 무관, 메인 병합 게이트), 필터 없는 앱 전체(메인 병합 게이트), remote-web wasm check(crate 삭제됨), 공용 crate `taide-font` 검사(바꾸지 않음). 앱 `tests/explorer-delete.rs`는 실행하지 않았습니다.

## 6. 원본과 다르게 둔 점

- 토큰 행 저장 버튼: 해제 버튼이 생기는 프레임에 저장 버튼 자리를 누르면 해제 버튼이 눌립니다. 원본도 해제가 오른쪽에 생기며 저장이 왼쪽으로 밀려 같은 자리 누름이 해제로 가므로 원본과 같고, 고치지 않았습니다.
- 설정 글꼴 목록은 요청마다 DB face에서 다시 모읍니다(원본은 목록 자체를 캐시). 결과는 같고 비용은 약 81KB 할당입니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 설정을 연 직후 AI section의 모델 목록이 "불러오는 중"에서 바뀌는 순간 프롬프트 연필을 누름 | 프롬프트 파일 탭이 열림 | 2.4절 AI 검사 |
| AI 토큰 저장 상태가 처음 표시되는 순간 토큰 입력칸을 눌러 입력 | 입력칸에 초점이 가고 글자가 들어감 | 2.4절 토큰 검사 |
| 설정을 연 직후 테마 목록이 뜨는 순간 "새로 만들기" 누름 | 테마 편집기가 열림 | 2.4절 테마 검사 |
| 설정 > Editor·Terminal 글꼴 picker를 처음 열고 목록·고정폭 필터 확인, 열기 직후 `vmmap --summary` | 목록이 예전과 같고 순간 메모리 증가가 없음 | 4.4절 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 테마 검사의 고치기 전 실패(올바른 단언) | 수정 전 코드에서 `테마_만들기_버튼은_…` 실행 | 제품 코드 되돌림 금지(04 문서 1.3), 첫 실행 단언 오류(2.4절) | 검사가 수정 전에도 통과할 가능성(코드 셈으로는 수정 전 소비 수 1→2라 실패해야 함. 10절에서 더한 id 같음 단언은 이 소비 차이에 직접 걸림) | 메인 병합 전(메인 판단): `settings-view.rs` `appearance`의 `skip_ahead_auto_ids` 세 줄(약 1227·1229·1249행, `Some(Err(_))` 갈래는 빈 블록)만 뺀 상태로 UI `--features native-host,inspection --lib -- 테마_만들기_버튼은` 1회 실행. 이 상태의 소비 수는 수정 전과 같습니다(조회중 1, 실패 0, 목록 2). 파일 전체를 `505ca224` 판으로 바꾸면 visual 묶음의 `icon_button` 서명 변경과 `SCOPE_AUTO_IDS` 사용처 때문에 컴파일되지 않습니다. `is_listed=true`에서 id 단언 실패가 기대값이고, 실패를 보면 d5-settings-widget-ids를 fixed로 올립니다 |
| 기본 포트 배선 | `Ports::default().font_families`를 예전 `taide_font::service::list_families`로 되돌림 | 배선을 단언하려면 `system_fonts::database()`가 실제 시스템 글꼴을 읽어야 하고, 이 lane은 실제 시스템 글꼴을 읽는 검사를 남기지 않음. 남긴 두 검사는 `font_families(&db)`에 fixture DB를 직접 넘김 | 배선이 바뀌어도 모든 저장소 검사가 통과함(설정 > 글꼴 목록이 다시 2.2GB를 할당) | 시스템 글꼴 DB를 주입할 수 있는 seam이 생기거나 `settings-ports.rs` 기본 포트를 바꿀 때. 그 전까지는 7절 실기(`vmmap`)와 코드 리뷰로 확인 |
| 설정 밖 같은 모양 후보 6파일(2.2절 끝 표) | 각 화면에서 조회중 상태가 바뀌는 프레임에 뒤쪽 버튼 누름 | 이번 lane은 설정 화면만 고침 | 해당 화면에서 같은 순간 누름이 버려질 수 있음 | 해당 화면 검사가 흔들리거나 사용자 보고가 있을 때. 갱신(2026-12-15 fix-desktop-10 visual): 여섯 곳 모두 판단 질문에 해당하지 않음(명시 id이거나 상태별 블록 뒤에 누를 위젯이 없음)을 코드로 판정했습니다. `2026-12-15-native-lane-fix-desktop-10-visual.md` 2.4절 |
| 실제 시스템 family 목록 동일성 | 실제 시스템 글꼴로 새 포트와 `taide_font` 비교 | 실제 시스템 글꼴을 읽는 검사는 남기지 않는 규칙 | macOS 판 올림으로 시작 스캔과 fontdb가 갈라지면 목록이 달라질 수 있음(시작 스캔 동등성은 `system_fonts` fixture 검사가 fontdb와 대조) | macOS 판 올림 때 4.4절 임시 진단 재실행 |
| 할당 검사의 전제 | 같은 프로세스의 다른 검사가 시작 DB나 공유 글꼴 저장소를 채움 | 새 검사는 자기 fixture DB를 직접 만들어 전역 상태에 기대지 않음 | 없음(기록만) | — |
| 앱 `cargo check --all-targets`의 `unused dependency taide-font` 경고 | 앱 check·clippy 실행 | 의존 삭제는 `Cargo.toml`·`Cargo.lock` 변경(P22) | `20-gates-31-33.md` 31-B2의 "앱 check 경고 0" 기준선이 깨진 채 병합됨 | 병합 때 사용자 결정(needsUserDecision) |

## 9. 담당 파일 밖 변경

- `native/taide-native-app/src/ui-fonts.rs`: 검사 모듈·할당 계수기 공개 범위만(4.2절). 지시가 재사용을 권했고, 전역 할당기를 하나 더 만들지 않기 위해서입니다.
- 문서: 기능표 settings-8·24·35·39, shell-100, explorer-search-13(근거 문장·갱신 줄만, 상단 합계 표 그대로), `docs/handoff/native-completion/15-remaining-settings.md` 1.2절 갱신 줄, `20-gates-31-33.md` 31-B4 갱신 줄, 버그 기록 2개.
- fix-desktop-4 경계 파일(`task_supervisor.rs`, `domains/shell.rs`, 열고 이동 판정, 흔들리는 앱 검사 파일)은 건드리지 않았습니다. Cargo.toml·Cargo.lock 변경 없음.

## 10. 수정(fix-desktop-5 lane 리뷰 반영, 2026-12-14)

차단 항목은 없었고, 과대 판정 2건(이 문서 몫)과 비차단 항목을 아래처럼 처리했습니다. 제품 코드는 바꾸지 않았고 검사 파일 2개와 문서만 바꿨습니다.

### 10.1 항목별 처리

| 리뷰 항목 | 판정 | 처리 |
| --- | --- | --- |
| 과대: 판정 표가 d5-settings-widget-ids 세 곳을 같은 수준의 fixed로 적음(테마 grid는 올바른 단언의 수정 전 실패 없음) | 맞음 | 1절 판정을 partial(증거)로 낮추고 칸에 세 곳의 증거 수준을 나눠 적음. 2.4절 블록의 테마 FAILED 줄 아래에 "잘못된 단언의 실패, 증거 아님" 단서. 근거 보강: 테마 검사에 만들기 버튼 id가 조회중 프레임과 도착 프레임에서 같다는 단언을 더함(지운 임시 진단을 남는 단언으로 바꿈). 이 단언의 수정 전 실패도 보지 못했으므로 판정은 partial 유지, 메인 확정 방법은 8절 |
| 과대: shell-100·settings-24·4.4절의 할당 수치가 지운 임시 진단 1회 값 | 맞음 | 4.3절 블록 앞, 4.4절 표 앞, 기능표 shell-100·settings-24, `20-gates-31-33.md` 31-B4 갱신 줄, 버그 기록에 "지운 임시 진단 1회, 저장소 검사로 재현되지 않음, 검사 통과 수와 같은 등급 아님"을 붙임. 남긴 검사가 재현하는 범위(fixture 2개, 1MiB 이하)를 함께 적음 |
| 비차단: 기본 포트 배선을 지키는 검사가 없고 검사 이름 "시작 때 만든"이 단언과 다름 | 맞음 | 검사 이름을 `설정_글꼴_목록은_넘겨받은_글꼴_db의_face에서_만들고_글꼴_파일을_다시_읽지_않는다`로 바꿈(단언 그대로). 배선은 8절 부채로 적음. DB 제공 함수를 받게 바꾸는 안은 넘기는 함수(`system_fonts::database`) 선택이 여전히 검사 밖이라 공백을 줄이지 못해 하지 않음 |
| 비차단: 테마 검사를 `505ca224` 판으로 한 번 돌리면 확정 | 맞음(이 lane은 제품 코드 되돌림 금지) | 8절 부채에 메인이 실행할 정확한 방법(세 줄만 뺌, 파일 전체 교체는 컴파일 안 됨)을 적음 |
| 비차단: `unused dependency taide-font` 경고로 31-B2 "앱 check 경고 0" 기준선이 깨짐 | 맞음 | Cargo 변경(P22)이라 하지 않음. 8절 부채, `20-gates-31-33.md` 31-B2 갱신 줄, needsUserDecision |
| 비차단: `settings-ports.rs` `font_families`의 영어 doc 주석이 `pub(crate)`라 예외 밖 | 리뷰 반박 | `docs/handoff/native-completion/04-rules-and-conventions.md` 1.1절 27행: "유일한 예외는 의미가 자명하지 않은 공개(또는 `pub(crate)`) 항목의 영어 `///` doc comment"이고 같은 절의 예시도 `pub(crate) struct ToastLayers`입니다. 이 함수는 공용 crate 규칙을 시작 DB에 적용한다는 자명하지 않은 의도를 적어 예외 안이라 두었습니다 |
| 비차단: 설정 밖 같은 모양 후보 6파일 미분석 | 기록만 | 이미 2.2절 끝 표와 8절 부채에 있음. 바꾸지 않음 |
| 비차단: 할당 검사의 임시 폴더가 복사·스캔 중 panic이면 남음 | 맞음 | `settings-ports-tests.rs`에 `FontFixtureDirectory`(Drop에서 `remove_dir_all`, `file-log-tests.rs`의 `Scratch`와 같은 모양)를 두고 중간의 `remove_dir_all(..).unwrap()`을 지움. 이제 어느 단계에서 panic이 나도 Drop이 지움 |

### 10.2 바꾼 파일

- `native/taide-native-ui/src/settings-sections-view-tests.rs`: `테마_만들기_버튼은_테마_목록이_도착한_프레임의_누름도_받는다`에 `create-theme` trace id 같음 단언(조회중 프레임 → 도착·누름 프레임).
- `native/taide-native-app/src/settings-ports-tests.rs`: 할당 검사 이름 변경, `FontFixtureDirectory` Drop guard.
- 문서: 이 문서 1·2.4·4.3·4.4·8·10절, `2026-12-14-native-lane-fix-desktop-5-visual.md`(11절), 기능표 shell-100·settings-24·settings-8(테마 검사 갱신 줄)과 visual 행 explorer-search-2·settings-9(앱 검사 단서), `20-gates-31-33.md`(31-B2 갱신 줄 추가, 31-B4 갱신 줄 단서), 버그 기록 2개.

### 10.3 검증

고치기 전 기준은 같은 입력의 직전 결과를 재사용했습니다(UI lib 512 통과: visual QA 5절, 앱 설정 필터: 이 문서 5절 114 + visual 묶음의 앱 설정 스위치 검사 1 = 115 기대).

| 명령(공통 꼬리 5절) | 결과 |
| --- | --- |
| UI `--features native-host,inspection --lib -- 도착한_프레임의_누름도_받는다` | 4 통과(테마 검사 새 단언 포함, plugins 1 + 이 묶음 3), 511 filtered out |
| UI `--features native-host,inspection --lib -- --skip snippet_ --skip 설치된_monaco` | 512 통과, 0 실패, 3 filtered out(바꾸기 전과 같은 수) |
| 앱 `--lib -- settings system_fonts ui_fonts terminal_fonts editor_fonts font_preview string_audit` + 휴지통 `--skip` 3개 `--test-threads=2` | 115 통과, 0 실패, 1250 filtered out(이름 바꾼 할당 검사와 `string_audit` 포함, 흔들림·시간 초과 없음) |
| 앱 `--lib -- settings_ports::tests:: --list` | 3개, 새 이름 `…넘겨받은_글꼴_db의_face에서_…` 확인 |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` / `…/taide-native-app/Cargo.toml` | 둘 다 종료 0 |
| `cargo clippy --quiet …/taide-native-app/Cargo.toml --all-targets --no-deps -- -D warnings` | 종료 0. 경고: vendor 기존 경고와 `unused dependency taide-font`(그대로) |
| `cargo clippy --quiet …/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets --no-deps -- -D warnings` | 종료 0(vendor `egui-input` deprecated 1건만) |

실행하지 않은 것: 테마 검사의 수정 전 실행(8절, 메인), UI `snippet_`·`설치된_monaco`(node_modules 없음), UI 통합 검사(이번에 바꾼 파일은 lib 검사 모듈뿐이라 입력이 같아 visual 5절의 537·538 결과를 재사용), 필터 없는 앱 전체(메인 병합 게이트), 앱 `tests/explorer-delete.rs`.
