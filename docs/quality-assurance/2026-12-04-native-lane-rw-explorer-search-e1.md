# rw-explorer-search E1 탐색기 트리·파일 조작 surface

작성일 2026-12-04 · lane rw-explorer-search(브랜치 `lane/rw-explorer-search`) · 대상 ID `remote-explorer-1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 E1 행(303행).

## 1. 범위와 커밋

- `de8747f8`: 탐색기 toolbar·navigation-icons·git decorations를 UI crate로 이동.
- `598f4ce9`: `explorer.rs` 순수 UI 1~2115행과 `explorer-tests.rs`를 UI crate로 이동하고 app은 shim+host helper만 남김.
- `d4f7801a`: remote-web `explorer-ui`·tree 명령·`ExplorerSearchSurfaces`·domain 9 intent·`open_file_tab` 배선.
- `1d5821fd`·`5d480ff2`: E1 host 검사 3건과 import 정렬.
- Cargo.toml·Cargo.lock 변경 없음. UI crate의 `native-host` 의존(taide-runtime·taide-layout·taide-project·taide-infra·taide-file·tokio)은 그대로 optional이며, 옮긴 `explorer` 모듈은 `taide-model`+`egui`만 씁니다.

## 2. 데스크톱 위젯 이동

- `native/taide-native-ui/src/explorer.rs`(2,204줄): app `explorer.rs`의 타입·`Explorer::show`·draft·paint·typeahead·context menu·clipboard 상태를 옮겼습니다. `eframe::egui`는 `egui`, `taide_native_ui::*`는 crate 내부 경로, `crate::problems_icons`는 `crate::icons::glyphs`로 바꿨습니다.
- UI에 함께 둔 순수 타입: `ClipboardMode`·`ClipboardEntry`·`PasteRequest`·`parent_dir`(app `explorer_clipboard`에서 재수출, `Request`는 owner를 더해 유지), `OpenMode`·`PreviewKind`·`preview_kind`(app `open_with`에서 재수출), `moved_path`(app `workspace_rename`에서 재수출), `SearchAppearance`(app `search-panel`의 `Appearance`를 대체).
- `native/taide-native-ui/src/explorer-tests.rs`(289줄): 행 배경·git 장식·AccessKit 검사를 UI `native-host` feature에서 실행합니다.
- `explorer-toolbar.rs`(127줄)·`navigation-icons.rs`(453줄)·`explorer-git-decorations.rs`(199줄)는 `de8747f8`에서 이미 UI로 왔고 이번 E1에서 같은 경로로 함께 그립니다.
- app `native/taide-native-app/src/explorer.rs`(131줄)는 `pub use taide_native_ui::explorer::*;`와 host helper `create_entry`·`rename_entry`·`move_entry`만 남겼습니다. helper는 `CreateRequest`·`RenameRequest`·`CreatedEntry`를 재수출로 받고, 파일 생성·tree refresh/reveal·layout open tab·dirty flush는 데스크톱 host에 그대로 둡니다.
- app `domains/explorer_search.rs`는 `Action::Paste(PasteRequest)`를 `explorer_clipboard::Request`로 변환한 뒤 owner를 채웁니다.

## 3. 원격 surface

- `native/taide-remote-web/src/explorer-ui.rs`(334줄): `ExplorerUi`가 프로젝트·slot별 `SlotState`(`Explorer`·`Icons`·`TreeRowPage`·`Appearance`·표시용 `ShellSlotId`)를 보관합니다. `begin`은 캐시 page가 없으면 `tree_rows`를 한 번만 요청하고, `finish`가 프레임 요청을 돌려주며, `response`가 seq를 page에 반영합니다.
- tree 명령 인자(원본 `tree.query.ts`·`bindings.ts` 324~338행과 같은 모양):
  - `tree_rows`: `{"projectId", "offset": 0, "limit": null}`
  - `tree_toggle`: `{"projectId", "path"}`
  - `tree_refresh`: `{"projectId", "dir"}`
  - `tree_collapse_all`: `{"projectId"}`
  - `tree_reveal`: `{"projectId", "path"}`
- `remote-surfaces.rs`의 `ExplorerSearchSurfaces`는 캐시 page를 `show_with_icons`로 그리고 `Output.actions` 중 Toggle→`tree_toggle`, Refresh→프로젝트 root `tree_refresh`, Collapse→`tree_collapse_all`, Open→`layout_open_tab`(kind file, title=파일명, target null, preview)로 보냅니다. Create/Rename/Delete/Paste/FindInFolder 등은 E2/E3까지 무시합니다.
- 아이콘은 `taide_native_ui::icons::glyphs::Icons`, appearance는 `BrowserEditor::explorer_appearance`가 presentation의 `ResolvedTheme`으로 `taide_native_ui::explorer::Appearance::new`를 만듭니다. git decorations는 아직 `None`입니다.
- `BrowserEditor`가 `ExplorerUi`를 소유하고 `RemoteActions::explorer_ui`로 노출합니다. `poll`은 `Delivery::Response`를 `explorer.response`로 먼저 소비하고, `fs:changed`·`fs:rescan-required`에서 `projectId`를 읽어 해당 프로젝트 mount의 page를 모두 지운 뒤 mount마다 `tree_rows`를 다시 invoke합니다. 끊김·dispose는 요청·pending을 비웁니다.
- `browser-workbench.rs`의 `open_file_tab`이 `layout_open_tab`을 보내고 기존 `AppFileOpens`로 layout 응답을 추적해 `BrowserShell` snapshot을 갱신합니다.

## 4. explorer_search domain 9 intent

`remote-domains/explorer_search.rs`가 9개 변형을 모두 나열합니다.

- `RevealInExplorer`: `tree_reveal` + page 응답 반영, `RevealInAuxiliaryExplorer`는 auxiliary mount key로 같은 경로.
- `ShowExplorer`·`ShowAuxiliaryExplorer`: 캐시가 없으면 `tree_rows`.
- `ReopenProject`: 원본(`explorer-container.tsx` 249~253행)처럼 `project_close` 뒤 `project_open {path}`. close 응답을 기다리지 않고 연속 전송하는 차이가 있습니다.
- `ToggleAuxiliaryExplorer`·`SetAuxiliaryExplorerOpen`은 원격에 보조 창이 아직 없어 무동작입니다.
- `OpenSearch`·`OpenAuxiliarySearch`는 E3까지 무동작입니다.
- `rename` 플래그는 이름 변경 입력 시작(E2) 전까지 무시합니다.

## 5. 원본 근거

- 트리: `src/entities/tree/tree.query.ts` 18~21행(`tree_rows` offset 0·limit null), `src/widgets/explorer/explorer-container.tsx` 63~76·104~110행(페이지 렌더·파일 탭 열기), 265·305행(보이는 tree refresh).
- 파일 조작(E2 예정): `use-explorer-entry-crud.ts` 115~185행, `use-explorer-clipboard.ts` 57~60행, `file.ipc.ts` 9~15행, `tab-path-change.ts` 316~337행(`layout_apply_path_change`).
- 재열기: `explorer-container.tsx` 238~253행.
- 사양: 6.1절 E1 행(303행), 3.3절 원격 중첩 Intent 70개 중 explorer_search 9개.

## 6. 검사

- `cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir <T> --lib`: **391 통과**(메인 확인, `598f4ce9` 계열).
- 앱 explorer 필터 `cargo test --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir <T> --lib -- explorer -- --test-threads=2`: **45 통과**(이동 뒤 감소 허용, 0 failed. 메인 확인).
- `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`: **60 통과**(lib 4 + 통합 56, 0 failed). 신규 `tests/explorer-ui.rs` 3건:
  - `tree_rows_응답은_프로젝트_slot_페이지로_반영된다`: `tree_rows` 인자·seq 응답이 `MountKey` page로 반영.
  - `toggle_요청은_tree_toggle_path_인자를_보낸다`: `Request::Toggle`이 `tree_toggle`에 projectId·path를 보냄.
  - `fs_changed는_해당_프로젝트_페이지를_무효화하고_rows를_다시_요청한다`: `fs:changed`가 page를 지우고 `tree_rows` call을 돌려줌.
- `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>`: exit 0.
- `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>`: exit 0.
- `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: exit 0.

`<T>`는 이 lane target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-explorer-search`입니다. 경고는 vendored egui-input `f32::EPSILON`과 probe의 기존 remote-web 미사용 경고뿐입니다.

## 7. 원본과 다르게 둔 점·남은 것

- **partial 판정**: 트리 렌더·5명령·fs 무효화·파일 열기·reveal·재열기는 연결됐지만 아래 항목이 남아 E1 완료 조건(트리 5명령, `fs:*`, Git 장식, explorer_search 8개 중 탐색기 변형) 중 Git 장식과 보조 탐색기 일부가 미완입니다.
- Git 장식: `RowIcons.decorations = None`이라 원본의 git 색·U/M 배지가 원격에서 그려지지 않습니다. `git_status` 공급은 F1 뒤에 연결해야 합니다.
- 보조 탐색기: `ToggleAuxiliaryExplorer`·`SetAuxiliaryExplorerOpen`은 무동작이고, `RevealInAuxiliaryExplorer`·`ShowAuxiliaryExplorer`는 mount key만 만듭니다. B1이 main window만 그리므로 보조 창 surface 자체가 없습니다.
- 심볼 사이드바 view 전환: 원본 `explorer-container.tsx` 58·286행의 Files/Search 전환과 `symbol-sidebar` 버튼이 없습니다. 검색 보기는 E3입니다.
- 파일 조작: Create/Rename/Delete/Paste(`file_create`·`file_rename`·`file_delete`·`file_copy`·`layout_apply_path_change`)는 아직 Output action을 소비하지 않습니다(E2). `rename` 플래그도 무시합니다.
- `tree_refresh`는 toolbar Refresh에서 프로젝트 root 한 곳만 갱신합니다. 원본은 보이는 tree의 무효화된 dir을 함께 갱신합니다.
- `ReopenProject`는 close 응답을 기다리지 않습니다.
- `open_file_tab`은 `layout_open_tab` 응답의 layout을 `AppFileOpens`로 반영하지만, 원본의 reveal(line/column)·preview 탭 경로는 tree action에서 오지 않습니다.
- 브라우저 실기 항목(D11): 실제 연결에서 트리 렌더·확장/접기·스크롤·선택, 파일 탭 열기, 외부 변경의 `fs:changed` 재조회, `tree_reveal` 위치 표시, ReopenProject, CJK 글꼴·아이콘 픽셀. 자동 검사는 host fake `RemoteActions`와 page/인자 수준까지입니다.

## 8. 테스트 부채

- E1 host 3건은 구현 뒤에 추가됐습니다. 이 lane의 "실패 검사 → 구현" 순서 기록은 없고, 새 검사의 사전 실패 출력도 남기지 못했습니다.
- `ExplorerSearchSurfaces::explorer`의 실제 `Output.actions` → `Request` 변환과 egui 클릭 경로는 host 검사로 직접 덮지 않았습니다. 3건은 `Request`/`ExplorerUi` 경계를 고정합니다.
- `tree_rows`·`tree_toggle` 등 서버 왕복은 앱 `remote-files-tests.rs`가 별도로 검사합니다. remote-web 쪽은 fake recorder라 실제 WebSocket 프레임은 브라우저 실기 몫입니다.
- Git 장식·보조 탐색기·view 전환·E2/E3 동작은 후속 묶음의 테스트가 필요합니다.
