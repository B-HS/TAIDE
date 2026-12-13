# rw-explorer-search E3 사이드바 view·검색 패널

작성일 2026-12-04 · lane rw-explorer-search(브랜치 `lane/rw-explorer-search`) · 대상 ID `remote-explorer-3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 E3 행(305행).

## 1. 범위와 커밋

- `9a9d3547`: E3A. `symbol-sidebar.rs`(318줄)·`symbol-navigation.rs`(157줄)·`symbol-outline.rs`(458줄)와 검사(`symbol-sidebar-tests.rs` 306·`symbol-navigation-tests.rs` 123·`symbol-outline-tests.rs` 426)를 UI crate로 옮기고, remote가 사이드바 view를 전환합니다. 정정(2026-12-13, explorer-search-19·moved-code-3): 이 커밋은 UI에 사본을 만들었을 뿐 앱 세 파일은 원본 그대로 남았고 `symbol-sidebar-tests.rs`는 UI로 오지 않았습니다. rw-fix-explorer search 묶음이 앱 세 파일을 UI 재수출·별칭으로 바꾸고 `symbol-sidebar-tests.rs` 5건을 UI로 옮겼습니다(QA `2026-12-13-native-lane-rw-fix-explorer-search.md`).
- `3b1ad228`: E3B. `search-panel.rs`(1,426줄)·`search-results.rs`(450줄)·`search-stream.rs`(84줄)·`file-group-header.rs`(407줄)와 검사(1,097+363+291)를 UI crate로 옮기고 app은 shim으로 바꿉니다.
- E3C(이번 실행, 미커밋): `ExplorerUi`에 Search 패널·`Streams`·채널 매핑을 더하고 remote `ExplorerSearchSurfaces`가 Search view에서 UI `search_panel`을 그리며 `search_run` 채널 결과를 처리합니다. `search_cancel`·`search_replace`·검색 에디터/결과 열기 요청을 연결했습니다. 퀵 오픈은 남았습니다. 정정(2026-12-13, explorer-search-19): 3b5fdeef에서 채널 결과는 도달하지 않았고 `search_cancel`을 만드는 곳이 없었으며 `search_replace` 응답은 버려졌고 결과 열기는 line·column 없이 고정 탭으로 열었습니다. 채널·취소는 rw-fix-protocol channels, 바꾸기 응답·결과 열기 위치·search-on-type·최근 검색·검색 에디터 제목은 rw-fix-explorer search가 고쳤습니다.
- Cargo.toml·Cargo.lock 변경 없음.

## 2. E3A: 사이드바 view

- `native/taide-native-ui/src/symbol-sidebar.rs`: `View`(Files/Search/Git/Outline)와 `switch`(TabList/Tab AccessKit, IME 조합, Enter/Space, 포커스, 아이콘·hover/selected 색)를 옮겼습니다. `Sidebar<S,R>`·`Views<S,R>`는 Search 패널 타입을 generic으로 받고, `SearchState` trait(활성 검색 세션)로 드롭·교체 시 취소할 세션을 노출합니다. UI에서는 `()` 구현으로 빈 상태, app은 `Sidebar<search_panel::Panel, search_panel::Request>`·`Views<...>` 별칭을 씁니다. 정정(2026-12-13): 3b5fdeef의 앱은 별칭이 아니라 비제네릭 사본 `Sidebar`·`Views`를 썼습니다. 별칭은 rw-fix-explorer search 묶음에서 생겼습니다.
- `native/taide-native-ui/src/symbol-navigation.rs`: `Tree`·`Row`·`path_segments`·`direct_children` 등 심볼 트리·breadcrumb 계산을 그대로 옮겼습니다.
- `native/taide-native-ui/src/symbol-outline.rs`: `Appearance`·`Scope`·`Panel`·행 렌더·접기·키보드·AccessKit·빈 상태(`outline.empty`/`outline.noActiveFile`)를 옮겼습니다. `SymbolIndex`는 원래 `native-host` 게이트였는데 UI `command_palette`에서 게이트를 풀어 remote 빌드에서도 타입을 쓸 수 있게 했습니다(이번 E3A 변경).
- app `symbol-sidebar.rs`는 UI 타입 별칭과 `window_tree` 재수출, `symbol-navigation.rs`·`symbol-outline.rs`는 UI 모듈 재수출 shim입니다. app `domains/explorer_search.rs`의 기존 `Sidebar`/`Views` 사용은 그대로 유지됩니다. 정정(2026-12-13, explorer-search-19·moved-code-3): 3b5fdeef에서는 사실이 아니었습니다(앱 세 파일이 318·458·157줄 원본 사본과 자기 `#[path]` 검사를 컴파일). 지금은 rw-fix-explorer search 묶음의 변경으로 사실이고, 앱 `cargo check --all-targets`와 앱 lib 검색·심볼 필터가 통과합니다. 등록이 풀린 앱 사본 검사 파일 3개는 메인 삭제 대기입니다.
- remote `explorer-ui.rs`: `SlotState`에 `Sidebar`·`NavigationIcons`·`SymbolAppearance`를 두고, `ExplorerSearchSurfaces`가 `switch`를 그린 뒤 Files/Outline/Search/Git를 분기합니다. Outline은 심볼 인덱스가 없어 빈 `Scope`로 그립니다. `remote-domains/explorer_search.rs`가 `ShowExplorer`→Files, `OpenSearch`→Search, 보조 변형→Auxiliary mount로 view를 바꿉니다. 정정(2026-12-13, explorer-search-19): Outline은 그리지 않습니다. `remote-surfaces.rs`의 탐색기 surface가 Search 다음에 `if slot.sidebar.view != View::Files { return; }`로 끝나 Outline·Git view는 빈 영역입니다(2026-12-13 현재도 같음).
- Git view는 F1 패널이 없어 placeholder입니다. 정정(2026-12-13): placeholder도 그리지 않고 빈 영역입니다(위 줄과 같은 이유).

## 3. E3B: 검색 패널 이동

- UI `search-panel.rs`: `Panel`·`Settings`·`Inputs`·`Output`·`Request`·`Run`/`Open`/`Replace`·라이브 검색·바꾸기 확인·결과 목록·툴팁을 옮겼습니다. `Appearance`는 UI `explorer::SearchAppearance`, `ui_dialog`·`ui_tokens`·`ui_scroll`·`ui_menu`는 UI 내부 경로입니다.
- UI `search-results.rs`: 파일 그룹·행·매치 강조·선택·컨텍스트를 옮겼고, `file-group-header.rs`(활성화 입력·행 헤더·체크박스)도 함께 옮겼습니다. `file_group_header`는 검색 결과와 문제 패널이 공유합니다.
- UI `search-stream.rs`: `Session`과 `Streams`(세션별 batch buffer, Mutex)를 옮겼습니다.
- app은 네 모듈 모두 `pub use taide_native_ui::...::*` shim입니다. `search_panel::Panel`의 `SearchState` 구현은 UI crate 안(`impl SearchState for Panel`)으로 옮겼습니다. app `lib.rs`에서 `search-results` 등록을 제거했습니다.
- UI `symbol-sidebar`의 Search view는 app 쪽에서 기존 `sidebar.search`(이제 UI `search_panel::Panel`)를 그대로 그립니다. 데스크톱 검색 패널 동작은 바뀌지 않습니다.
- remote는 `OpenSearch`/`OpenAuxiliarySearch`에서 `View::Search`로 전환하고, E3C에서 `ExplorerUi`의 Search 상태(패널·`Streams`·채널 id)와 `search_run` 채널 구독, `search_cancel`·`search_replace`·검색 에디터/결과 열기를 연결했습니다. 퀵 오픈(`search_list_files`)은 아직입니다. 정정(2026-12-13): 9행 정정과 같습니다. 또 `OpenSearch`의 replace 플래그·Find in Folder·범위 해제가 버려졌고, rw-fix-explorer search가 replace 플래그·Find in Folder·범위 해제·패널 tooltip을 연결했습니다(⇧⌘F 선택 영역 seed는 남음).
- `search_list_files` 퀵 오픈과 C4 명령 팔레트 연결은 시작하지 않았습니다.

## 4. 원본 근거

- 사이드바: `src/widgets/explorer/explorer-panel.tsx`(view 탭·전환), `src/widgets/explorer/symbol-outline.tsx`/`symbol-sidebar.tsx` 계열, `src/widgets/explorer/explorer-container.tsx` 58·147·286행(Files/Search view 상태).
- 검색: `src/widgets/search-panel/search-panel-container.tsx`, `src/features/search/*`(옵션·이력·결과 행), `src/entities/search/search.ipc.ts` 27~43행(`searchRun`·`searchCancel`·`searchReplace`·`searchListFiles`), `src/shared/api/bindings.ts` 339~369행.
- 사양: 6.1절 E3 행(305행), 1.3절 explorer/search 명령, 1.5절 원격 검색 분기.

## 5. 검사

- UI lib `cargo test --manifest-path native/taide-native-ui/Cargo.toml --lib --features native-host,inspection --locked --offline --target-dir <T>`: **472 통과**(메인 확인, `3b1ad228` 계열). E3A에서 옮긴 symbol 검사와 E3B 검색·file-group 검사를 포함합니다.
- 앱 search 필터: **44 통과**(메인 확인, 이동 뒤 감소 허용, 0 failed).
- remote host: **64 통과**(E3A/E3B 코드 커밋 기준). wasm web-entry check·probe `--locked`·fmt도 통과(메인 확인).
- `<T>`는 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-explorer-search`입니다.

## 6. 원본과 다르게 둔 점·남은 것

- **partial 판정**: UI 이동·원격 view 전환·E3C 검색 실행은 연결됐지만 퀵 오픈과 보조 검색·Outline 인덱스가 남아 E3를 complete로 두지 않습니다.
- remote Search view는 E3C에서 UI `search_panel::Panel`을 그리고 `search_run` 채널(`__CHANNEL__:<id>`) 결과를 `search_stream::Streams`에 넣습니다. 취소·바꾸기·검색 에디터·결과 열기를 요청으로 보냅니다.
- `search_run` 스트림: 세션/generation별 `Streams` 버퍼와 채널 id→session/generation 매핑을 `ExplorerUi`에 두었습니다. 채널 종료·끊김 시 정리합니다.
- 갱신(2026-12-13): 47-48행과 9·28행의 채널·취소 주장은 3b5fdeef 시점에는 참이 아니었습니다(검색이 자체 id를 써서 `BrowserShell::poll`에서 frame이 버려짐, 응답 미추적, `search_cancel` 생성 지점 없음). rw-fix-protocol channels가 고쳤고 근거는 `tests/explorer-ui.rs`의 새 검사 8건입니다(QA `2026-12-13-native-lane-rw-fix-protocol-channels.md`). `search_replace` 응답 처리는 여전히 없습니다(explorer-search-6).
- 갱신(2026-12-13, rw-fix-explorer search): `search_replace` 응답으로 패널을 풀고(`replace_finished`) 성공 요약·건너뛴 파일 경고 toast와 같은 질의 재검색, 실패는 오류 toast입니다. 결과 열기는 preview 탭과 매치 위치 reveal, 사이드바 패널은 search-on-type 설정·최근 검색(기록·메뉴)·검색 에디터 제목(검색어 또는 `searchEditor.title`)을 씁니다. 검사: `tests/explorer-ui.rs` 새 10건(remote-web host 217 통과). 브라우저 실기와 `BrowserEditor` 접착은 남았습니다.
- 바꾸기(`search_replace`)와 취소(`search_cancel`)의 remote 명령·확인 대화상자·결과 후 tree/file 갱신이 없습니다.
- `search_list_files` 퀵 오픈과 C4 명령 팔레트(Files 그룹) 연결이 없습니다.
- E3C의 새 host 검사(검색 요청 인자·채널 결과→목록·취소·퀵 오픈)를 추가하지 못했습니다. 현재 remote host 64는 E3A/E3B 기준입니다.
- 보조 검색(`OpenAuxiliarySearch`)은 view만 바꾸고 보조 창 surface가 없습니다.
- Outline은 심볼 인덱스가 없어 항상 빈 상태입니다. 원격 LSP·심볼 공급은 D4/E3 이후입니다.
- Git view는 placeholder입니다(F1).
- 브라우저 실기(D11): view 탭 클릭·키보드, 검색 입력·결과·바꾸기·취소, CJK 글꼴·아이콘, 보조 창.

## 7. 테스트 부채

- E3A/E3B 검사는 UI crate로 옮긴 기존 검사와 app 필터 감소로 확인했습니다. remote 쪽은 view 전환 인자 검사가 없고 host 64 기존 검사만 통과합니다.
- `search_run` 채널·스트림·취소·바꾸기·퀵 오픈의 remote 검사가 없습니다. 브라우저 실기 전까지 자동 검증이 없습니다.
- 이동한 검사는 구현 뒤에 옮겨진 것이라 "실패 검사 → 구현" 순서 기록이 없습니다.
- app에 옛 `search-*-tests.rs`·`file-group-header-tests.rs` 파일이 모듈에서 빠진 채 남아 있는지 확인이 필요합니다. 확인(2026-12-13, moved-code-6): 남아 있고 UI 쪽 같은 이름 검사와 내용이 같습니다(import만 다름). 앱 `symbol-*-tests.rs` 3개도 이번에 등록이 풀렸습니다. 6개 모두 메인 삭제 대기입니다(QA `2026-12-13-native-lane-rw-fix-explorer-search.md` 7절).
