# rw-fix-explorer / search: 원격 검색 패널과 심볼, 고아 검사 파일

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 8건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## explorer-search-6 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:202`
- 제목: search_replace 응답을 버려 replace_finished가 불리지 않음: 첫 Replace All 뒤 버튼이 영구 비활성, 완료 알림·재실행·실패 보고 없음

### 근거

explorer-ui.rs:202-210은 `search_replace`를 보내지만 :392 `| Request::SearchReplace { .. }`는 pending을 남기지 않습니다. search-panel.rs:1376 `self.is_replacing = true;`, :906 `let can_replace = has_selection && !self.is_replacing && is_query_shown;`. `is_replacing`은 replace_finished(370-377)에서만 풀립니다. 원본 search-panel-container.tsx:128-161은 성공하면 toast.success·skip 경고·`run(replacedQuery, …)`, 실패하면 `toast.error`를 냅니다. 데스크톱은 domains/explorer_search.rs:841·846에서 replace_finished를 부릅니다.

### 실패 시나리오

원격에서 Replace All 확인 → 서버가 파일을 실제로 고침(디스크 변경) → 화면은 완료 toast 없이 옛 결과를 그대로 보여 주고 Replace All 버튼은 다시 눌리지 않습니다. 실패해도 아무 알림이 없습니다. E3 문서 6절은 이 명령이 없다고 적었지만 실제로는 전송됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

SearchReplace seq를 slot과 함께 기억하고, 응답에서 `replace_finished(streams, Some(query)/None)`로 재실행 Run을 보내세요. replaceDone·skip_report toast를 띄우세요.

### 확인 명령 제안

SearchReplace 응답을 넣은 뒤 `panel.is_replacing()==false`와 재실행 SearchRun 요청을 단언하는 검사

### 반증 검증 사유

explorer-ui.rs:202-210이 search_replace를 보내지만 sent()(392)는 pending을 남기지 않습니다. search-panel.rs:1376이 is_replacing=true를 세우고, 906의 can_replace가 !is_replacing이며, 해제는 replace_finished(370-377)뿐입니다. remote-web에 replace_finished 호출이 없어 첫 Replace All 뒤 버튼이 영구 비활성이고 완료·실패 알림과 재실행도 없습니다. 디스크는 실제로 바뀝니다.

## explorer-search-7 (confirmed, high, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:615`
- 제목: 검색 결과 열기가 line·column을 버리고 preview=false로 열어 매치 위치로 이동하지 않음(문서에 차이 기록 없음)

### 근거

remote-surfaces.rs:615-627은 `output.open`에서 `path`만 꺼내 `Request::SearchOpen { project, path, title }`를 만듭니다. explorer-ui.rs:221-234는 `layout_open_tab`을 `"preview": false`로 보내고 reveal이 없습니다. 원본 src/widgets/explorer/explorer-container.tsx:109-110은 `openFileTab({ projectId, path, target: null, preview: true, reveal: { line, column } })`입니다. 데스크톱은 domains/explorer_search.rs:2080-2087 `OpenSearchMatch { open, … }`로 위치를 넘깁니다.

### 실패 시나리오

원격 검색 결과에서 1200행 매치를 클릭 → 파일이 맨 위(1행)에서 고정 탭으로 열림 → 사용자가 매치를 직접 찾아야 하고, 결과를 훑어볼 때마다 preview가 아닌 탭이 쌓입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Open의 line/column을 보존해 원본처럼 preview true로 열고, reveal(또는 열린 뒤 editor reveal)을 연결하세요.

### 확인 명령 제안

SearchOpen call 인자에 preview true와 reveal 위치가 들어가는지 단언하는 검사

### 반증 검증 사유

search-panel.rs:223-227 Open은 path/line/column을 갖는데 remote-surfaces.rs:615-627은 path만 SearchOpen에 넣고, explorer-ui.rs:221-234는 preview:false에 reveal 없이 layout_open_tab을 보냅니다. 원본 src/widgets/explorer/explorer-container.tsx:110은 preview:true와 reveal:{line,column}을 씁니다. E3 QA 문서에도 이 차이 기록이 없습니다(line/reveal 관련 언급 없음). 매치 위치로 이동하지 않고 고정 탭이 쌓입니다.

## explorer-search-16 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:595`
- 제목: OpenSearch의 replace 플래그·선택 영역 seed, Find in Folder, scope 해제가 원격에서 동작하지 않음

### 근거

explorer-ui.rs:595 `pub fn open_search(&mut self, project, mount, _replace: bool)`는 replace를 버리고 `search_request`를 설정하지 않습니다(nonce만 증가). remote-surfaces.rs:732 `_ => {}`는 `Action::FindInFolder`를 버리고, 패널 output.clear_scope도 쓰지 않습니다. 데스크톱 domains/explorer_search.rs:969-980은 `self.search_request(context, snapshot, &project, replace)`로 seed와 open_replace를 채우고, 2260-2266은 FindInFolder를 `request_search(Request { scope_dir, .. })`로 처리합니다. E3 문서는 이 차이를 적지 않았습니다.

### 실패 시나리오

원격에서 ⇧⌘H(Replace in Files) → 검색 패널만 열리고 바꾸기 입력은 접혀 있음. 편집기에서 단어를 선택한 채 ⇧⌘F → 검색어가 채워지지 않음. 폴더 우클릭 'Find in Folder' → 무동작.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

open_search에서 replace와 선택 seed로 `search_request`를 만들고, FindInFolder와 clear_scope를 desktop처럼 연결하세요.

### 확인 명령 제안

OpenSearch{replace:true} 적용 뒤 slot.search_request.open_replace 단언

### 반증 검증 사유

explorer-ui.rs:595 open_search는 _replace를 쓰지 않고 search_request도 설정하지 않으며 nonce만 올립니다. remote-surfaces.rs:732 `_ => {}`는 Action::FindInFolder를 버리고, 검색 패널 output에서는 run/open/replace/open_editor만 처리해 clear_scope를 쓰지 않습니다. 데스크톱 domains/explorer_search.rs의 search_request·request_search 경로에 해당하는 연결이 remote에 없어 Replace in Files 펼침, 선택 영역 seed, Find in Folder가 동작하지 않습니다.

## explorer-search-18 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/tests/explorer-ui.rs:173`
- 제목: E1·E2 host 검사가 손으로 만든 Request의 인자만 확인해 위 결함들을 하나도 잡지 못함

### 근거

tests/explorer-ui.rs:186-189는 `frame.push(Request::Toggle { … })`로 요청을 직접 넣고 :192-198에서 호출 인자만 단언합니다(응답 반영 없음). :257-269 create, :276-291 rename, :319-335 paste도 Request 구조체를 직접 만들어 `.call()`만 비교합니다. Explorer 위젯 → Action → Request 변환, 응답 → Explorer 정리(create_finished 등), root 설정, tree_toggle 응답 반영은 검사하지 않습니다.

### 실패 시나리오

폴더 펼치기 불가(1번), 첫 만들기 뒤 조작 잠김(3번), 루트 만들기 불가(4번)가 있어도 7건이 모두 통과 → QA가 '통과'를 근거로 기능이 연결됐다고 적었습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

egui Context로 RemoteSurfaces::explorer를 실제 렌더하고, 클릭이나 키 입력 → Recorder 호출 → 응답 주입 → 다음 프레임 상태(page·draft·selected)를 단언하는 검사로 바꾸세요.

### 확인 명령 제안

`cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --test explorer-ui`에 렌더 기반 검사를 추가하고, 1·3·4번 수정 전에는 실패하는지 확인

### 반증 검증 사유

tests/explorer-ui.rs:173-199 toggle, 253-270 create, 272-313 rename, 315-336 paste는 Request를 직접 만들어 call() 인자나 response 뒤 follow-up 요청만 단언합니다. Explorer 위젯 렌더, Action에서 Request로의 변환, *_finished 호출, root 설정, tree_toggle 응답의 page 반영은 하나도 검사하지 않아 1·3·4번 결함이 있어도 통과합니다.

## explorer-search-19 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-explorer-search-e3.md:17`
- 제목: QA·기능표가 symbol 모듈 shim화, search_cancel·채널 연결, Outline·Git 화면, 트리 5명령 연결을 실제보다 높게 적음

### 근거

E3 문서 17행 'app symbol-sidebar.rs는 UI 타입 별칭과 window_tree 재수출, symbol-navigation.rs·symbol-outline.rs는 UI 모듈 재수출 shim'이라는 주장과 달리, native-app/src/symbol-sidebar.rs(318줄)·symbol-outline.rs(458줄)·symbol-navigation.rs(157줄)는 BASE 이후 바뀌지 않은 원본 그대로입니다(git log 2143e41a..HEAD 변경 없음, app symbol-sidebar.rs:56 자체 `pub(crate) struct Sidebar`). 그래서 UI 사본과 두 벌로 갈라졌습니다. 7행의 'symbol-sidebar-tests.rs 306 … UI crate로 옮기고'와 달리 UI에는 symbol-sidebar-tests.rs가 없습니다. 9·28·47행은 search_cancel·채널 결과를 연결했다고 적었지만 SearchCancel을 만드는 곳이 없고(rg 결과 정의만), 채널 frame은 도달하지 않습니다(2번). 18행 'Outline은 … 빈 Scope로 그립니다'·'Git view는 placeholder'와 달리 remote-surfaces.rs:643-645 `if slot.sidebar.view != View::Files { return; }`이라 둘 다 아무것도 그리지 않습니다. 기능표 807행과 E1 문서 70행은 Toggle/Refresh/Collapse 연결·'응답 page 반영'을 적었지만 응답은 버려집니다(1번). 기능표 809행은 'app shim·Sidebar<Panel,Request> 별칭'이라고 적었습니다.

### 실패 시나리오

후속 lane이 문서를 믿고 데스크톱 symbol 동작을 UI 쪽만 고침 → 데스크톱 앱은 옛 app 사본을 계속 써서 수정이 반영되지 않습니다. 원격 트리·검색이 '연결됨'으로 분류돼 브라우저 실기 전까지 결함이 드러나지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

E3 문서와 기능표의 해당 문장을 실제 상태로 고치세요. app symbol 3파일을 UI 재수출로 바꿀지(테스트 포함) 결정하세요.

### 확인 명령 제안

`wc -l native/taide-native-app/src/symbol-*.rs`와 `rg -n "SearchCancel \{" native/taide-remote-web/src`로 대조

### 반증 검증 사유

wc -l 결과 app의 symbol-sidebar.rs 318, symbol-outline.rs 458, symbol-navigation.rs 157줄로 E3 문서가 옮겼다고 적은 줄 수와 같고, symbol-sidebar.rs:56에 자체 `pub(crate) struct Sidebar`가 있으며 lib.rs:354-355가 이 파일을 mod로 씁니다. 마지막 변경 커밋도 BASE 이전(3b5e1cc4)이라 17행의 UI 재수출 shim 주장은 사실이 아니고 UI와 app에 사본이 두 벌입니다. UI에 symbol-sidebar-tests.rs가 없다는 점도 확인했습니다(ls에는 navigation·outline 테스트만 있음). SearchCancel 생성 지점이 없어 search_cancel 연결 주장도 사실이 아닙니다. Outline/Git 미그림은 remote-surfaces.rs:643-645에서 확인했습니다. 문서와 기능표가 실제보다 높게 기록되었습니다.

## explorer-search-21 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:594`
- 제목: 원격 검색이 search-on-type 설정·최근 검색 기록을 무시하고 검색 에디터 제목을 'Search'로 고정

### 근거

remote-surfaces.rs:594-598 `settings: search_panel::Settings { is_live: false, debounce_ms: 0 }, history: &[]`이고 `run.record`도 쓰지 않습니다. 원본 src/shared/constants/search.ts:21 `DEFAULT_SEARCH_ON_TYPE = true`, search-panel-container.tsx:74-75는 settings에서 읽습니다. explorer-ui.rs:216 `"title": "Search"`는 원본 search-panel-container.tsx:170 `searchQuery.text || t('searchEditor.title')`, 데스크톱 domains/explorer_search.rs:2059-2063과 다릅니다. QA에 차이로 기록되지 않았습니다.

### 실패 시나리오

기본 설정 사용자가 원격에서 검색어를 입력 → 데스크톱·원본과 달리 Enter 전까지 검색하지 않음. 최근 검색 드롭다운은 항상 비어 있음. 검색 에디터 탭 제목이 검색어 대신 영어 'Search'로 표시됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

BrowserShell settings의 searchOnType·debounce·recentSearches를 Inputs에 넣고 record를 저장하세요. 제목은 query.text 또는 locale 'searchEditor.title'로 하세요.

### 확인 명령 제안

SearchEditor call의 title 인자와 Inputs.settings 값을 단언하는 검사

### 반증 검증 사유

remote-surfaces.rs:594-598이 Settings{is_live:false, debounce_ms:0}와 history:&[]를 고정하고, 데스크톱은 domains/explorer_search.rs:1761-1763에서 settings.search_on_type과 debounce를 씁니다. 원본 src/shared/constants/search.ts:21은 DEFAULT_SEARCH_ON_TYPE=true, :23은 300ms입니다. explorer-ui.rs:216은 검색 에디터 제목을 'Search'로 고정합니다. 기능은 동작하지만 설정 반영과 최근 검색이 빠진 차이이며 QA에 기록이 없습니다.

## moved-code-3 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-explorer-search-e3.md:17`
- 제목: E3 문서가 symbol 모듈 이동과 검사 이동을 주장하지만 앱은 원본 복사본을 그대로 유지

### 근거

E3 문서 7행은 symbol-sidebar-tests.rs 306줄을 포함한 검사를 UI crate로 옮겼다고 적고, 14행은 앱이 `Sidebar<search_panel::Panel, search_panel::Request>` 별칭을 쓴다고, 17행은 앱 symbol-sidebar.rs·symbol-navigation.rs·symbol-outline.rs가 재수출 shim이라고 적었습니다. 실제로 `git log 2143e41a..3b5fdeef -- native/taide-native-app/src/symbol-*.rs`는 비어 있고, 앱 symbol-sidebar.rs(318줄)·symbol-outline.rs(458줄)·symbol-navigation.rs(157줄)는 BASE와 같은 전체 구현이며 자기 #[path] 테스트(symbol-sidebar.rs:317 등)를 컴파일합니다. 앱은 비제네릭 Sidebar/Views를 씁니다(application.rs:596, domains/explorer_search.rs:158,1625). native-ui/src에는 symbol-sidebar-tests.rs가 없고 lib 테스트 목록에도 없습니다.

### 실패 시나리오

UI crate의 symbol-sidebar(Sidebar<S,R>, Views<S,R>, SearchState)는 remote-web만 쓰는 복제본이며 검사가 없습니다. 같은 View enum, window_tree, Tree, Panel이 두 벌이라 한쪽만 고치면 데스크톱과 원격 사이드바가 조용히 어긋납니다. 문서의 '472 통과(E3A symbol 검사 포함)'는 symbol-sidebar를 덮지 않습니다. 이 영역의 'app은 shim' 판정을 신뢰하면 앱 쪽 변경을 UI 쪽 검사가 막는다고 오해합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

앱 symbol-*.rs를 UI 재수출 shim으로 바꾸고 symbol-sidebar-tests를 UI로 옮기거나, 문서에서 이동 주장을 정정합니다.

### 확인 명령 제안

git -C /Users/hyunseokbyun/development/TAIDE diff --stat 2143e41a..3b5fdeef -- native/taide-native-app/src/symbol-sidebar.rs native/taide-native-app/src/symbol-outline.rs native/taide-native-app/src/symbol-navigation.rs (빈 출력 확인). 이어서 diff 3b5fdeef:native/taide-native-app/src/symbol-sidebar.rs 3b5fdeef:native/taide-native-ui/src/symbol-sidebar.rs로 복제 차이를 확인합니다.

### 반증 검증 사유

`git log 2143e41a..3b5fdeef -- native/taide-native-app/src/symbol-{sidebar,outline,navigation}.rs` 출력이 비어 있습니다. 이 파일들의 최근 커밋은 3b5e1cc4 등 구간 이전입니다. wc 기준 앱 symbol-sidebar.rs 318줄, symbol-outline.rs 458줄, symbol-navigation.rs 157줄은 모두 전체 구현이고, 각자 #[path] 테스트(symbol-sidebar.rs:317, symbol-outline.rs:457, symbol-navigation.rs:156)를 가집니다. 앱 lib.rs:354-355는 자기 symbol_sidebar 모듈을 컴파일합니다. 반면 UI symbol-sidebar.rs(338줄)에는 #[path] 테스트 선언이 없고, native-ui/src에 symbol-sidebar-tests.rs도 없습니다(find 결과). 이 UI 모듈은 remote-web(explorer-ui.rs:19, explorer_search.rs:6, remote-surfaces.rs:23)만 씁니다. E3 문서 7행(검사 이동), 14행(앱 별칭), 17행(앱 shim)은 HEAD 코드와 맞지 않습니다.

## moved-code-6 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/search-panel-tests.rs:1`
- 제목: 앱에 남은 검사 파일 3개(73건)가 모듈에 연결되지 않은 고아 파일

### 근거

앱 search-panel.rs·search-results.rs·file-group-header.rs는 각각 `pub use taide_native_ui::...::*;` 한 줄뿐이고 #[path] 테스트 선언이 없습니다. grep으로 `search-panel-tests|search-results-tests|file-group-header-tests` 선언을 찾으면 native-ui/src 쪽(search-panel.rs:1419, search-results.rs:446, file-group-header.rs:406)에만 있습니다. 앱의 search-panel-tests.rs(46건)·search-results-tests.rs(22건)·file-group-header-tests.rs(5건)는 BASE에서 거의 그대로 복사된 사본으로 컴파일되지 않습니다. E3 문서 62행은 이 가능성을 확인 필요로만 적었습니다.

### 실패 시나리오

앱 쪽 사본을 고치거나 실행 결과를 앱 검사 수로 읽으면 실행되지 않는 검사를 기준으로 삼게 됩니다. UI 쪽 사본과 내용이 갈라져도 컴파일 오류가 나지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

앱의 고아 검사 파일 3개를 삭제합니다.

### 확인 명령 제안

git -C /Users/hyunseokbyun/development/TAIDE grep -n "search-panel-tests" 3b5fdeef -- native 로 앱 쪽 mod 선언이 없음을 확인한 뒤 파일 삭제 후 cargo test -p taide-native-ui --features native-host,inspection --lib -- search_panel file_group_header 로 UI 쪽 71건 통과를 확인합니다.

### 반증 검증 사유

앱 search-panel.rs, search-results.rs, file-group-header.rs는 모두 1줄짜리 재수출입니다(wc). `rg search-panel-tests|search-results-tests|file-group-header-tests` 를 native 전체에서 찾으면 UI 쪽 선언(search-panel.rs:1419, search-results.rs:446, file-group-header.rs:406)만 나오고, 앱 쪽 선언은 없습니다. application.rs:3087의 application-search-panel-tests.rs는 별개 파일입니다. 따라서 앱의 search-panel-tests.rs(1097줄), search-results-tests.rs(363줄), file-group-header-tests.rs(291줄)는 컴파일되지 않는 고아 파일입니다. E3 문서 62행도 이를 미확인으로만 적었습니다.
