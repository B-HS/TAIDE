# rw-fix-explorer 2/2 (search): 원격 검색 패널·심볼 모듈 사본·고아 검사 파일 결함 수정

> 2026-12-13, lane `rw-fix-explorer`, 묶음키 `search`. 대상 finding 8건의 전문은 `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-explorer-search.md`입니다. 기준은 원본 TS(`src/widgets/search-panel/search-panel-container.tsx`, `src/widgets/explorer/explorer-container.tsx`, `src/entities/layout/layout.query.ts`, `src/entities/editor/reveal-registry.ts`, `src/entities/search/search-history.ts`)와 데스크톱 native 배선(`native/taide-native-app/src/domains/explorer_search.rs`)입니다. 앞 묶음(tree)의 미커밋 변경 위에서 작업했습니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| explorer-search-6 | fixed(host 검증) | `src/explorer-ui.rs`(`Request::SearchReplace{key}`, `Pending::SearchReplace`, `replace_finished`, `SlotState.rerun`, `take_replaced`, `failed`·`disconnected` 정리), `src/remote-surfaces.rs`(`report_explorer_search`, 거부 표에 `search_replace`, `RemoteActions::toast_success`·`toast_warning`), `src/browser-editor.rs`(두 toast 구현) | `tests/explorer-ui.rs`: `바꾸기_완료_응답은_버튼을_다시_켜고_요약과_건너뛴_파일_경고를_띄우며_바꾼_질의를_다시_검색한다`, `서버가_거부한_바꾸기는_오류_toast만_남기고_버튼을_다시_켜며_다시_검색하지_않는다` |
| explorer-search-7 | fixed(host 검증) | `src/explorer-ui.rs`(`Request::SearchOpen{open}` preview true, `Pending::SearchOpen`, `queue_search_reveal`, `take_search_reveal`, `reveal_search_match`), `src/remote-surfaces.rs`(Open의 line·column 보존), `src/browser-editor.rs`(`show_tab`에서 reveal 적용 1문장과 `show_file`의 focus 인자) | `검색_결과_행은_preview_탭으로_열고_연_탭에_매치_위치를_남긴다`, `다른_파일이_활성인_열기_응답은_매치_위치를_남기지_않는다`, `매치_위치_reveal은_utf16_열의_caret과_가운데_스크롤_요청을_남긴다` |
| explorer-search-16 | partial | `src/remote-domains/explorer_search.rs`(`search_request(replace)`), `src/explorer-ui.rs`(`SlotState::request_search`, `open_search(request)`), `src/remote-surfaces.rs`(Find in Folder, `clear_scope`, 검색 패널 `output.tooltips`) | `바꾸기_검색은_replace_입력을_펼치고_폴더에서_찾기는_범위를_싣고_범위_해제는_다음_검색에서_뺀다`, `검색_패널_버튼_설명은_tooltip으로_보인다`. 남은 것: ⇧⌘F의 편집기 선택 영역 seed(7절) |
| explorer-search-18 | fixed | `tests/explorer-ui.rs`: 손으로 만든 `Request`의 인자만 비교하던 4건을 실제 렌더 경로(행 클릭·툴바·행 메뉴·키 입력 → `RemoteSurfaces` → Recorder → 서버 응답 → 다음 프레임)와 서버 인자 타입 역직렬화로 다시 씀 | `폴더_행을_두_번_누르면_tree_toggle_서버_인자로_펼치고_접은_응답_page를_반영한다`, `툴바_새_폴더는_실제_입력에서_is_dir_true인_file_create를_보내고_성공_뒤_draft를_닫는다`, `행_메뉴_이름_변경은_실제_입력에서_file_rename과_renamed_경로_변경을_서버_형태로_보낸다`, `행_메뉴_복사_붙여넣기는_실제_메뉴에서_충돌_이름을_붙인_file_copy를_서버_형태로_보낸다` |
| explorer-search-19 | fixed | `docs/quality-assurance/2026-12-04-native-lane-rw-explorer-search-e3.md`(7·9·14·17·18·19·28·47·63행 정정), 기능표 `remote-explorer-3` 행 | 정정 근거는 2.3절. symbol shim 주장은 이번 묶음의 moved-code-3 수정으로 참이 됐습니다 |
| explorer-search-21 | fixed(host 검증) | `src/remote-surfaces.rs`(설정의 `search_on_type`·debounce, 최근 검색 history, 명시 실행의 `settings_update` 기록, 검색 에디터 제목), `src/explorer-ui.rs`(`RecentSearches` 큐, `Request::RecordSearches`, `Pending::RecentSearches`, `take_settings_failures`), `RemoteActions::settings`·`settings_failed`, `src/browser-editor.rs`(두 메서드 구현) | `기본_설정은_입력만으로_검색하고_최근_검색_기록은_남기지_않는다`, `enter_검색은_최근_검색을_settings_update로_저장하고_기록_메뉴에_보이며_실패는_설정_저장_오류로_알린다`, `검색_에디터_열기_제목은_검색어이고_빈_검색어는_원본_카탈로그_제목이다` |
| moved-code-3 | partial | 앱 `src/symbol-sidebar.rs`(UI `View`·`window_tree` 재수출과 `Sidebar`·`Views` = UI 제네릭의 `<search_panel::Panel, search_panel::Request>` 별칭), `src/symbol-outline.rs`·`src/symbol-navigation.rs`(UI 모듈 재수출 1줄), UI `src/symbol-sidebar.rs`(`#[path] symbol-sidebar-tests.rs` 등록, `Views::search`·`search_request`의 `#[cfg(test)]` 해제), UI 새 파일 `src/symbol-sidebar-tests.rs`(앱에만 있던 검사 5건 이동), 앱 `src/navigation-icons.rs`(쓰이지 않게 된 `PaintIcon` 재수출 제거) | UI lib `symbol_sidebar::tests` 5건, 앱 `cargo check --all-targets`, 앱 lib 필터. 남은 것: 컴파일되지 않게 된 앱 사본 검사 파일 3개 삭제(7절) |
| moved-code-6 | partial | 없음(삭제만 필요) | 양쪽 `#[test]` 이름 대조(2.4절). 남은 것: 앱 고아 검사 파일 삭제(7절). 이 lane의 셸 규칙(`rm`·git 상태 변경 금지)으로 파일을 지울 수 없었습니다 |

판정의 "fixed(host 검증)"은 remote-web host 검사, wasm `cargo check`, 코드 읽기까지만 확인했다는 뜻입니다. 그 finding은 wasm 전용 `BrowserEditor` 접착(아래 1.1절 마지막 행)을 지나야 화면에 나타나므로 브라우저 확인은 6절 실기로 남았습니다(리뷰 반영으로 표기를 나눔. tree 묶음의 explorer-search-12·13·15도 같음).

### 1.1 근거 범위

| 경로 | 무엇으로 확인했나 |
| --- | --- |
| 제품 셸 → 검색 패널 | tree 묶음과 같은 하네스가 web-entry `Contents::show` 순서(`RemoteSurfaces::prepare` → `NativeShell::show` → `RemoteSurfaces::dispatch`)를 egui 프레임 안에서 돌리고, 검색 입력·바꾸기 토글·모두 바꾸기·확인·결과 행·범위 해제·검색 에디터 버튼을 AccessKit 노드 위치의 실제 포인터·텍스트·키 이벤트로 누릅니다. `OpenSearch` intent는 `RemoteSurfaces::dispatch`로 넣습니다 |
| 응답 → 영역 상태 | `Recorder::server_response`가 `BrowserEditor::poll` 응답 분기와 같은 순서(`RemoteRequests::response` → `ExplorerUi::retries` → `ExplorerUi::response` → follow-up)를 지나고, 검색 채널 batch는 `Channels::dispatch` → `ExplorerUi::flush_search_channels`로 들어갑니다. 서버 값은 `SearchReplaceResult`·`ProjectLayout`·`SearchFileMatches`·`AppError` 타입을 직렬화해 넣었습니다 |
| 클라이언트 인자 | `search_replace`(`ProjectId`·`SearchQuery`·`String`·`Option<Vec<String>>`), `layout_open_tab`(`TabKind`·`String`·`Option<PaneId>`·`bool`), `settings_update`(`SettingsPatch`), `file_create`·`file_rename`·`file_copy`(`String`·`bool`), `layout_apply_path_change`(`TabPathChange`)를 서버 인자 타입으로 역직렬화해 단언합니다(서버: `remote-search.rs` 89-99, `remote-layout.rs` 99-114·215-220, `remote-files.rs` 84-91, `layout_actions.rs` 494-499) |
| `BrowserEditor` 접착(wasm 전용) | `RemoteActions`의 `toast_success`·`toast_warning`·`settings_failed`·`settings` 구현과 `show_tab`의 reveal 적용은 wasm `cargo check`와 코드 읽기로만 확인했습니다. reveal 적용 함수 `reveal_search_match` 자체는 host 검사가 실제 `EditorStore`로 확인합니다. 실행 확인은 6절 실기입니다 |

## 2. 원본 근거

### 2.1 검색 패널

- 바꾸기: 원본 `search-panel-container.tsx` 124-161은 성공이면 `toast.success(t('search.replaceDone', {files, matches}))`, `buildReplaceSkipReport`가 있으면 `toast.warning(t('search.replaceSkipped', {count}), {description})`, `run(replacedQuery, {recordHistory: false})`, 실패면 `toast.error(describeIpcError(error))`입니다. `notifyNative`(134-142)는 원격에서 OS 알림을 보내지 않으므로(사양 1.5절 2번) 원격은 부르지 않습니다. 데스크톱은 `domains/explorer_search.rs` 817-879 `apply_search_replaced`이며 `is_replacing()`인 패널만 받습니다(사라진 패널은 결과를 받지 않음).
- 결과 열기: 원본 `explorer-container.tsx` 109-110 `openFileTab({..., preview: true, reveal: {line, column}})`, `layout.query.ts` 203-209·262-267(열린 탭 = 응답 layout의 대상 pane 활성 탭이고 kind·path가 맞을 때만 `revealInTab`), `reveal-registry.ts` 16·57-73(탭 id로 5초 대기, 편집기 마운트 뒤 view state 복원 다음에 적용, `setPosition`·`revealPositionInCenter`·`focus`). 데스크톱 `domains/explorer_search.rs` 612-652는 대상 pane을 응답 `focused_pane`으로 정하고 `editor_reveal.rs`의 `REVEAL_TTL` 5초 큐에 넣습니다. 열 단위는 `SearchLineMatch.column`(1-based UTF-16, `taide-model/src/search.rs` 113-119)이고 `taide_native_editor::editing::reveal_position`이 같은 단위를 받습니다.
- 열기 요청: 원본 `editor-area.tsx` 163-168(⇧⌘F는 포커스 편집기의 한 줄 선택을 seed, ⇧⌘H는 replace만 펼침), `explorer-panel.tsx` 131-140(nonce로 seed·replace 적용). 데스크톱 `domains/explorer_search.rs` 978-1024 `search_request`, 2269-2275 Find in Folder(`scope_dir`), 1795-1808 `output.tooltips`·`clear_scope`(`Request::without_scope`).
- 설정·최근 검색·제목: 원본 `search-panel-container.tsx` 59·74-75(`settings.searchOnType ?? DEFAULT_SEARCH_ON_TYPE`, debounce), 170(`searchQuery.text || t('searchEditor.title')`), `search-history.ts` 6-71(20개, 같은 머리 항목이면 쓰지 않음, 진행 중 쓰기 위에 쌓는 큐, `updateSettings`), `settings.query.ts` 26-32(실패는 `toast.error(t('settings.saveFailed'), {description: describeIpcError})`). 데스크톱 1767-1778·2350-2373·2067-2072.

### 2.2 심볼 모듈과 고아 파일

- UI가 정본(메인 채택 결정 2). 앱 `symbol-navigation.rs`·`symbol-outline.rs`는 UI 사본과 가시성(`pub(crate)`↔`pub`)과 경로(`taide_native_ui::`↔`crate::`)만 다르고, 앱 `symbol-sidebar.rs`는 UI 제네릭 `Sidebar<S,R>`·`Views<S,R>`의 `S = search_panel::Panel`, `R = search_panel::Request` 고정판입니다(`diff`로 확인). `SearchState for Panel`은 이미 UI `search-panel.rs` 1410에 있습니다.
- 앱 `search-panel.rs`·`search-results.rs`·`file-group-header.rs`는 `pub use taide_native_ui::...::*;` 한 줄이라 앱의 `search-panel-tests.rs`·`search-results-tests.rs`·`file-group-header-tests.rs`는 어느 모듈에도 등록되지 않습니다(`grep`으로 `#[path]` 선언이 UI 쪽 `search-panel.rs` 1419, `search-results.rs` 446, `file-group-header.rs` 406에만 있음을 확인).

### 2.3 explorer-search-19 정정 근거

| 문서 문장 | 3b5fdeef 실제 | 지금 |
| --- | --- | --- |
| E3 7행 "symbol-sidebar-tests.rs 306 … UI crate로 옮기고" | UI에 그 파일이 없었음 | 이번 묶음이 UI `symbol-sidebar-tests.rs`(5건)로 옮김 |
| E3 14·17행 "app은 `Sidebar<Panel,Request>` 별칭 / 재수출 shim" | 앱은 318·458·157줄 원본 사본을 자기 `#[path]` 검사와 함께 컴파일 | 이번 묶음이 앱 세 파일을 UI 재수출·별칭으로 바꿈(앱 `cargo check --all-targets` 통과) |
| E3 9·28·47행 "search_cancel·채널 결과·search_replace 연결" | `SearchCancel` 생성 지점 없음, 채널 frame 미도달, `search_replace` 응답 버림 | 채널·취소는 rw-fix-protocol channels, 바꾸기 응답은 이번 묶음(explorer-search-6) |
| E3 18·19행 "Outline은 빈 Scope로 그림 / Git view는 placeholder" | `remote-surfaces.rs` `if slot.sidebar.view != View::Files { return; }`로 둘 다 아무것도 그리지 않음 | 그대로(원격 Outline·Git view 화면은 이 묶음 범위 밖) |
| 기능표 807행·E1 70행 "응답 page 반영" | toggle·refresh·collapse 응답 버림 | tree 묶음이 고침(807행에 갱신 기록 있음) |
| 기능표 809행 "app shim·`Sidebar<Panel,Request>` 별칭" | 위와 같이 사본 | 이번 묶음으로 참 |

### 2.4 이동·삭제 전 `#[test]` 이름 대조

| 앱 파일 | UI 파일 | 앱/UI 검사 수 | 이름 비교 |
| --- | --- | --- | --- |
| `search-panel-tests.rs` | `search-panel-tests.rs` | 46 / 46 | `diff` 결과 첫 줄 import(`eframe::egui`↔`egui`)만 다름, 이름 같음 |
| `search-results-tests.rs` | `search-results-tests.rs` | 22 / 22 | 파일 내용 같음 |
| `file-group-header-tests.rs` | `file-group-header-tests.rs` | 5 / 5 | import와 아이콘 경로(`problems_icons`↔`icons::glyphs`)만 다름, 이름 같음 |
| `symbol-navigation-tests.rs` | `symbol-navigation-tests.rs` | 3 / 3 | 파일 내용 같음 |
| `symbol-outline-tests.rs` | `symbol-outline-tests.rs` | 5 / 5 | `taide_native_ui::`↔`crate::` 경로만 다름, 이름 같음 |
| `symbol-sidebar-tests.rs` | 없음 → 새로 만듦 | 5 / 0 → 5 | 앱에만 있던 5건을 같은 이름으로 UI로 옮김(제네릭 별칭 `Views<Panel, Request>`만 덧붙임) |

## 3. 실패 검사 → 통과 기록

명령(공통 꼬리 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-explorer`):

- 구현 전 기준: remote-web host는 tree 묶음 결과 23 target 207 통과(`explorer-ui` 38). UI crate `cargo test --quiet ... --features native-host,inspection --no-fail-fast <꼬리> -- --skip snippet_`는 1013 통과·1 실패(lib 483 통과, 실패는 `tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`로 worktree에 `node_modules`가 없어 oracle이 `snippetParser.js`를 못 찾음. 이름에 `snippet_`가 없어 `--skip`에 걸리지 않음, 이 lane 변경과 무관). 앱 `cargo test --quiet ... --lib <꼬리> -- symbol_outline symbol_navigation symbol_sidebar search_panel explorer_views explorer_search --test-threads=2`는 44 통과(첫 실행은 LSP mock이 없어 1건 실패, `--example native-lsp-mock` 빌드 뒤 다시 실행).
- 순서에 대한 사실: 이번 묶음은 구현을 먼저 하고 검사를 뒤에 썼습니다. 그래서 검사가 결함을 잡는지는 고친 지점을 원래 동작으로 임시 되돌린 상태에서 실행해 확인했고(되돌린 지점: `Pending::SearchReplace` 처리 무시, SearchOpen `preview: false`와 reveal 큐 무시, OpenSearch의 `open_replace` 무시, Find in Folder 무시, `clear_scope` 무시, 검색 패널 tooltip 미표시, `is_live: false`·`debounce_ms: 0`·`history: &[]`, 명시 실행 기록 무시, 검색 에디터 제목 고정, `tree_toggle` 응답 page 버림, `Settle::Created` 무시), 확인 뒤 모두 되돌려 놓았습니다(`grep`으로 흔적 없음 확인).
- 임시 되돌림 상태(`--test explorer-ui --no-fail-fast`): exit 101, 36 passed / 12 failed.

| 검사 | 되돌림 상태의 실패 |
| --- | --- |
| `바꾸기_완료_응답은_…` | `assertion failed: !harness.search_panel().is_replacing()` |
| `서버가_거부한_바꾸기는_…` | `assertion failed: !harness.search_panel().is_replacing()` |
| `검색_결과_행은_preview_탭으로_…` | `assertion failed: serde_json::from_value::<bool>(args["preview"].clone()).unwrap()` |
| `바꾸기_검색은_replace_입력을_펼치고_…` | 바꾸기 토글 `left: Some(False)`, `right: Some(True)` |
| `검색_패널_버튼_설명은_tooltip으로_보인다` | `left: None`, `right: Some("Toggle Replace")` |
| `기본_설정은_입력만으로_검색하고_…` | `left: 0`, `right: 1`(입력만으로 `search_run` 없음) |
| `enter_검색은_최근_검색을_…` | `assertion failed: harness.is_enabled(Role::Button, &text("search.recentSearches"))` |
| `검색_에디터_열기_제목은_…` | `left: "Search Editor"`, `right: "needle"` |
| `폴더_행을_두_번_누르면_…` | `assertion failed: harness.find(Role::Button, "main.rs").is_some()` |
| `툴바_새_폴더는_…` | `assertion failed: harness.explorer().create.is_none()` |
| (기존) `폴더_클릭의_tree_toggle_…`, `만들기_성공_뒤_…` | 같은 되돌림에서 함께 실패 |

`다른_파일이_활성인_…`은 reveal을 남기지 않는 쪽이라 되돌림 상태에서도 통과하고, `매치_위치_reveal은_…`은 새 함수 `reveal_search_match`의 단위 검사라 되돌림 대상이 아닙니다. `바꾸기_검색은_…`은 첫 단언(바꾸기 토글)에서 멈춰, 이 표만으로는 Find in Folder·범위 해제 단언의 되돌림 실패를 확인하지 못했습니다(위 되돌린 지점 목록의 "Find in Folder 무시, `clear_scope` 무시"는 이 시점에는 "통과만 확인됨"이었습니다). 리뷰 반영 때 두 지점을 하나씩 따로 되돌려 실패를 확인했습니다(8.1절).

통과(되돌림을 푼 뒤):

- `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast <꼬리>`: exit 0, 23 target 217 통과(207 + 10, `explorer-ui` 38 → 48. 약한 검사 4건은 같은 수의 렌더 검사로 바뀜).
- `cargo check --quiet ... --target wasm32-unknown-unknown --lib --features web-entry <꼬리>`: exit 0(바꾼 파일에서 경고 없음).
- `cargo check --quiet --manifest-path <worktree>/native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib <꼬리>`: exit 0.
- `cargo fmt --manifest-path <worktree>/native/taide-remote-web/Cargo.toml -- --check`: 처음 실행은 줄바꿈 차이로 exit 1, `cargo fmt`로 맞춘 뒤 exit 0. probe crate fmt `--check` exit 0. fmt로 바뀐 것은 줄바꿈뿐입니다. 그 뒤 비공개 항목에 붙였던 doc 주석(규칙상 공개 API만 허용)을 지우고, 최종 코드에서 remote-web host 검사(23 target 217 통과)·fmt `--check`(exit 0)·wasm web-entry check를 다시 실행했습니다. probe check는 그 전 코드에서 실행했고 이후 바뀐 것은 줄바꿈과 주석뿐입니다.
- UI·앱 crate fmt `--check`: exit 0(앱 `symbol-sidebar.rs`는 처음 차이가 나서 rustfmt 형태로 다시 씀).
- 앱 `cargo check --quiet ... --all-targets <꼬리>`: exit 0. 처음 실행에서 앱 `navigation-icons.rs`의 `PaintIcon` 재수출이 쓰이지 않게 됐다는 경고가 나와 지웠습니다.

## 4. 데스크톱 쪽 검사(UI·앱을 고쳤으므로)

| 검사 | 고치기 전 | 고친 뒤 | 설명 |
| --- | --- | --- | --- |
| UI `cargo test --quiet ... --features native-host,inspection --no-fail-fast <꼬리> -- --skip snippet_` | 1013 통과·1 실패(lib 483) | 1018 통과·1 실패(lib 488) | +5는 앱에서 옮긴 `symbol_sidebar::tests`. 실패 1건은 양쪽 모두 `tests/snippet-parser.rs` oracle(worktree `node_modules` 부재, 메인 병합 게이트에서 실행) |
| 앱 `cargo test --quiet ... --lib <꼬리> -- symbol_outline symbol_navigation symbol_sidebar search_panel explorer_views explorer_search --test-threads=2` | 44 통과, 1379 filtered(lib 전체 1423) | 고친 뒤에는 같은 필터에 `string_audit`를 더해 33 통과, 1377 filtered(lib 전체 1410) | lib 전체가 13건 줄어든 것은 앱 사본 모듈 검사 `symbol_outline::tests` 5·`symbol_navigation::tests` 3·`symbol_sidebar::tests` 5가 빠진 수와 같습니다. 앞 둘은 UI에 같은 이름·같은 내용으로 이미 있고(2.4절), 뒤 5건은 UI로 옮겨 위 UI 행에서 통과합니다. 남은 앱 검색·탐색기 검사와 `string_audit`는 모두 통과 |
| 앱 `cargo check --quiet ... --all-targets <꼬리>` | 해당 없음 | exit 0 | 앱 모든 사용처(`Sidebar`·`Views`·`View`·`window_tree`·symbol outline·navigation 타입)가 UI 타입으로 컴파일됨 |

데스크톱 동작: 앱 `Sidebar`·`Views`는 같은 필드·메서드를 가진 UI 제네릭 타입이 되었고(차이는 `Default`가 수동 구현인 점과 `running_search`가 `SearchState`를 거치는 점, 결과는 같음), outline·navigation은 내용이 같은 UI 모듈입니다. 데스크톱 화면·동작 변화는 없습니다.

## 5. 원본·데스크톱과 다르게 둔 점

1. 바꾸기 뒤 다시 검색은 응답을 받은 순간이 아니라 그 slot의 다음 탐색기 pass(`ExplorerUi::begin`)에서 보냅니다. 검색에는 셸 채널 구독이 필요해 `RemoteSurfaces::run_search`를 거쳐야 하고, `BrowserEditor`의 follow-up 경로(`send_explorer_request`)는 채널을 열지 않기 때문입니다. 사이드바가 보이는 동안은 다음 프레임이고, 사이드바를 숨긴 상태면 다시 보일 때 나갑니다(그 사이 패널은 검색 중으로 보임).
2. 바꾸기 요약 toast와 건너뛴 파일 경고는 응답 다음 프레임의 `RemoteSurfaces::prepare`에서 띄웁니다(로케일 문구가 필요해 surfaces에서 처리). OS 알림(`notifyNative`)은 원격에서 보내지 않습니다(사양 1.5절 2번).
3. `search_replace` 거부는 공통 거부 표(`DESCRIBED_COMMANDS`)에 넣어 `RemoteRequests`가 `toast.error(describeIpcError)`로 올리고, 끊김은 `RemoteRequests::disconnected`, 보낼 수 없음은 `unsent`가 알립니다. `ExplorerUi`는 패널만 풉니다. 성공 응답이 `SearchReplaceResult`로 읽히지 않으면(원본은 타입을 믿음) 내부 오류 toast를 띄우고 패널을 풉니다.
4. 결과 열기의 대상 pane은 원본처럼 클라이언트가 정하지 않고 데스크톱처럼 `target: null`로 보낸 뒤 응답 layout의 `focused_pane` 활성 탭을 열린 탭으로 봅니다(원격 클라이언트에는 원본 `withCurrentWindowTarget`의 layout 캐시 해석이 없고, 서버 `resolve_default_open_pane`이 focused pane을 씀). 활성 탭이 다른 파일이면 reveal을 남기지 않습니다(원본과 같은 "안전한 쪽").
5. reveal은 탭 id로 5초(`REVEAL_PENDING_TTL_MS`) 기다리고, 원격 편집기 view가 생긴 뒤 view state 복원 다음에 `reveal_position`으로 caret을 옮기고 `request_selection_reveal(.., true)`로 가운데 스크롤을 요청하며, 그 프레임의 `show_file`에 focus를 요청합니다(원본 `applyReveal`의 `focus`). 경로가 다르면 데스크톱처럼 남겨 두고 TTL에 맡깁니다.
6. Find in Folder의 `scope_dir`은 UI 탐색기가 주는 프로젝트 상대 경로입니다(데스크톱과 같은 위젯).
7. 최근 검색 쓰기를 보낼 수 없거나 연결이 끊기면 `error.remote.disconnected`로 설정 저장 실패 toast를 띄웁니다(원본 invoke 거부와 같은 경로).
8. 설정을 아직 읽지 못한 동안은 `Settings::default()`(search-on-type true, debounce 300ms, 최근 검색 없음)를 씁니다(원본 `?? DEFAULT_*`).
9. (리뷰 반영, 정책 메모) `search_replace` 응답이 왔을 때 사이드바가 이미 Files로 바뀌어 검색 패널이 해제됐으면(`replace_finished`가 `is_replacing()`인 패널을 찾지 못함) 성공 요약 toast와 건너뛴 파일 경고를 띄우지 않습니다. 파일은 이미 바뀐 뒤입니다. 데스크톱 `apply_search_replaced`(`domains/explorer_search.rs` 817-879)도 같은 동작이라 데스크톱과는 일치하지만, 원본 `search-panel-container.tsx` 124-161은 컴포넌트가 사라져도 비동기 뒤쪽에서 toast를 띄웁니다. 데스크톱과 원격을 함께 원본에 맞출지는 정책 결정 사항으로 남깁니다. 서버 거부는 공통 거부 표가 올리므로 이 경우에도 오류 toast는 뜹니다. 정정(2026-12-14, fix-desktop-3 logic, d3-replace-toast): 원본도 toast를 띄우지 않습니다. toast는 `replaceAll(.., { onSuccess, onError })`처럼 `mutate`에 넘긴 콜백 안에 있고(`search-panel-container.tsx` 128-160), 검색 패널은 `view === 'search'`일 때만 마운트되며(`src/widgets/explorer/explorer-panel.tsx` 246-258), TanStack Query 5.101.4의 `MutationObserver`는 구독자가 없으면 `mutate` 콜백을 부르지 않습니다(`@tanstack/query-core/src/mutationObserver.ts` 96-100·164). 데스크톱 동작이 원본과 같으므로 고치지 않았습니다. QA `2026-12-14-native-lane-fix-desktop-3-logic.md`. 실패 응답도 같습니다(같은 날 리뷰 반영): 원본 `onError`도 `mutate` 콜백이고 `replaceSearch`·`unwrapResult`·`query-client.ts`에 전역 오류 toast가 없어 실패를 조용히 버리며, 데스크톱 `apply_search_replaced`는 패널 확인(826-833) 뒤의 `Err` 갈래에서만 `report`를 부르므로 패널이 해제됐으면 오류 toast도 없습니다. 위 "서버 거부는 공통 거부 표가 올리므로 이 경우에도 오류 toast는 뜹니다"는 원격 브라우저 클라이언트(2026-12-14 결정으로 삭제 중)에만 해당합니다. 검사 `실제_app_검색_보기를_떠난_뒤_온_바꾸기_실패_응답은_원본처럼_오류_toast를_띄우지_않는다`(QA `2026-12-14-native-lane-fix-desktop-3-logic.md` 9.1).

이 lane 파일 목록 밖 변경과 사유:

- `src/browser-editor.rs`: `RemoteActions` 구현 4개(`toast_success` 3줄, `toast_warning` 8줄, `settings_failed` 3줄, `settings` 3줄)와 `show_tab`의 reveal 적용 1문장(11줄) 및 `show_file(.., false)` → `show_file(.., is_revealed)`. 바꾸기 결과 toast·설정 저장 실패 toast·설정 읽기는 `BrowserEditor`만 가진 `toasts`·`feedback`·셸 설정에 닿아야 하고, reveal은 편집기 view가 생기는 `show_tab`에서만 적용할 수 있습니다.
- UI `src/symbol-sidebar.rs`: `Views::search`·`search_request`의 `#[cfg(test)]`를 풀었습니다. 앱 검사(`application-search-panel-tests.rs` 173·615)가 앱 별칭을 통해 이 두 접근자를 부르는데, UI 쪽 `#[cfg(test)]`는 앱 검사 빌드에서 켜지지 않기 때문입니다.
- 앱 `src/navigation-icons.rs`: 앱 `symbol-sidebar.rs` 사본이 사라져 쓰이지 않게 된 `PaintIcon` 재수출을 지웠습니다.

## 6. 사용자 실기 항목(브라우저)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 검색어 입력 → 바꾸기 펼침 → 바꿀 말 입력 → 모두 바꾸기 → 확인 | 파일이 바뀌고 "N개 파일에서 M개 바꿈" 성공 toast, 같은 검색어로 결과가 다시 채워지고 모두 바꾸기 버튼이 다시 눌림 | explorer-search-6 |
| 바이너리 파일이 섞인 범위에서 모두 바꾸기 | 성공 toast와 함께 "N개 파일을 건너뜀" 경고 toast(파일 — 사유 목록) | explorer-search-6 |
| 정규식 오류 등으로 바꾸기 실패 | 오류 toast, 버튼이 다시 눌림, 다시 검색하지 않음 | explorer-search-6 |
| 결과에서 1200행 매치 클릭, 다른 매치 연달아 클릭 | 파일이 preview(기울임) 탭으로 열리고 매치 위치로 caret·스크롤이 이동, preview 탭이 쌓이지 않고 바뀜, 편집기에 focus | explorer-search-7, `BrowserEditor` 접착 |
| 이미 열린 파일의 매치 클릭 | 열린 탭이 활성화되고 그 위치로 이동 | explorer-search-7 |
| ⇧⌘H, 폴더 우클릭 Find in Folder, 범위 칩 X | 바꾸기 입력이 펼쳐진 검색 패널, 폴더 범위 칩이 보이고 그 폴더만 검색, X 뒤 전체 검색 | explorer-search-16 |
| 검색 패널 버튼 hover | 원본 문구 tooltip | explorer-search-16 |
| 기본 설정에서 검색어 입력(Enter 없이) | 잠시 뒤 결과가 나옴. Enter로 검색한 말은 최근 검색 메뉴에 남고 데스크톱 설정에도 저장 | explorer-search-21 |
| 검색 에디터로 열기(검색어 있음/없음) | 탭 제목이 검색어 / "Search Editor" | explorer-search-21 |

## 7. 메인이 할 일과 테스트 부채

메인이 할 일(이 lane은 `rm`·git 상태 변경이 금지라 실행하지 못함):

- 컴파일되지 않는 앱 검사 파일 6개 삭제: `native/taide-native-app/src/search-panel-tests.rs`, `search-results-tests.rs`, `file-group-header-tests.rs`(moved-code-6), `symbol-sidebar-tests.rs`, `symbol-outline-tests.rs`, `symbol-navigation-tests.rs`(moved-code-3으로 앱 모듈이 재수출이 되어 등록이 사라짐, UI 쪽 같은 이름 검사가 정본). 예: `git rm native/taide-native-app/src/{search-panel,search-results,file-group-header,symbol-sidebar,symbol-outline,symbol-navigation}-tests.rs`.

남은 범위(explorer-search-16 partial):

- ⇧⌘F의 선택 영역 seed. 원본 `editor-area.tsx` 163-168은 텍스트 focus를 가진 편집기의 한 줄 선택을 `seedText`로, 데스크톱 `domains/explorer_search.rs` 1026-1054는 편집기 body focus(`editor_context_menu::body`)와 primary selection을 씁니다. 원격은 편집기 body 위젯 id(`ui.make_persistent_id(("native-code-editor", view))`, 부모 ui 경로에 따라 달라짐)를 기록하는 곳이 없어 "어느 편집기가 focus인가"를 알 수 없습니다. 구현하려면 `BrowserEditor::show_file`이 `EditorOutput.response`의 id를 view별로 기억하고 `RemoteActions`로 focus 편집기의 선택 문자열을 내주는 변경이 필요한데, 그 파일은 rw-fix-editor lane이 고치는 중이라 이번 묶음에서는 하지 않았습니다. 그 접착이 생기면 `remote-domains/explorer_search.rs`의 `search_request(replace)`에 `seed_text`만 채우면 됩니다.

테스트 부채:

- `BrowserEditor` 접착(toast 2종·설정 저장 실패·설정 읽기·`show_tab` reveal 적용)은 wasm 전용이라 host 검사가 지나지 못합니다. 재현 조건: 6절 실기. 남은 위험: 접착 한 줄이 빠져도 host 검사는 통과합니다. 실행 시점: 원격 실기(31-B3 계열).
- 검색 에디터 탭 본문(원격 search editor pane)의 search-on-type·최근 검색은 이번 finding 범위가 아니라 확인하지 않았습니다.
- 사이드바를 숨긴 채 바꾸기 응답이 오는 경우(5절 1번)는 검사하지 않았습니다. 실행 시점: 원격 사이드바 접기 실기.

## 8. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 항목은 없었습니다. 이 묶음 문서에 걸린 과대 판정 3건과 비차단 권고를 아래처럼 처리했습니다. 코드 수정(여러 폴더 새로고침 직렬화, 닫힌 프로젝트 slot 정리, 실제 메뉴 잘라내기 검사)은 tree QA 7절에 있습니다.

### 8.1 Find in Folder·범위 해제 되돌림 실패 확인

3절에서 "통과만 확인됨"이던 두 지점을 하나씩 따로 되돌려 `바꾸기_검색은_replace_입력을_펼치고_폴더에서_찾기는_범위를_싣고_범위_해제는_다음_검색에서_뺀다`가 실패하는지 확인하고 원래대로 돌려놓았습니다(`grep`으로 복원 확인). 명령: `cargo test --quiet --manifest-path <worktree>/native/taide-remote-web/Cargo.toml --features inspection --test explorer-ui <꼬리> -- 바꾸기_검색은`.

| 되돌린 지점(`src/remote-surfaces.rs`) | 결과 |
| --- | --- |
| `ExplorerAction::FindInFolder(scope_dir) => search_scope = Some(scope_dir)`를 `FindInFolder(_) => {}`로 | exit 101, `tests/explorer-ui.rs:2470` `left: Files`, `right: Search`(폴더에서 찾기가 Search view로 가지 않음) |
| `if output.clear_scope {`를 `if output.clear_scope && slot.search_request.is_none() {`로(범위 해제 무시) | exit 101, `tests/explorer-ui.rs:2496` `left: Some("src")`, `right: None`(범위 해제 뒤 검색에 범위가 남음) |
| 복원 뒤 | 같은 명령 exit 0, 그리고 remote-web host 전체 222 통과(tree QA 7.4) |

줄 번호는 실행 당시 것입니다(그 뒤 실제 메뉴 잘라내기 검사를 앞쪽에 더해 밀렸습니다).

이제 3절 되돌린 지점 목록의 모든 지점이 실패 확인됨입니다.

### 8.2 표기 정정

- explorer-search-6·7·21(이 문서)과 12·13·15(tree 문서)의 판정을 "fixed(host 검증)"으로 바꿨습니다(1절 아래 설명).
- `20-gates-31-33.md`의 "UI 전체 1018 통과"를 "1018 통과·1 실패(snippet oracle, worktree `node_modules` 부재)"로 고쳤습니다. 기능표 `remote-explorer-3` 행도 같게 고쳤습니다.

### 8.3 병합 때 메인이 확인할 것

- 앱 lib 검사 수: 앱 lib 전체는 1423 → 1410으로 13건 줄었습니다(4절). `symbol_outline::tests` 5·`symbol_navigation::tests` 3은 UI에 같은 내용이 이미 있고, `symbol_sidebar::tests` 5는 UI로 옮겨 UI lib이 483 → 488로 늘었습니다. 합계는 같지만 앱 필터 기준으로는 줄어든 수치이므로, 병합 게이트에서 UI lib 488과 앱 필터 결과를 함께 확인해야 합니다.
- `browser-editor.rs` 변경량: 이 lane은 이 파일을 "꼭 필요한 호출 한두 줄"만 고치기로 했지만, tree·search 두 묶음 합계 8곳 약 50줄을 바꿨습니다(응답 분기 `retries` 조건, fs 이벤트 루프, `explorer_tooltips`, `toast_success`, `toast_warning`, `settings_failed`, `settings`, `show_tab` reveal 적용과 `show_file` 인자). 접착이 `BrowserEditor` 안에 있어야 하는 사유는 tree QA 4절 끝과 이 문서 5절 끝에 있습니다. 리뷰가 기준 b9744689의 줄 번호로 rw-fix-editor worktree와 비교한 결과 직접 겹치는 곳은 없지만, 그쪽 2138-2142와 이쪽 2150 부근은 8줄 간격이라 병합 때 충돌 여부를 확인해야 합니다. 리뷰 반영 수정은 `browser-editor.rs`를 바꾸지 않았습니다.
- 앱 고아 검사 파일 6개 삭제(7절)는 그대로 메인 몫이고, moved-code-3·6은 그때까지 partial입니다.
