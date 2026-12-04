# rw-explorer-search E2 탐색기 파일 조작

작성일 2026-12-04 · lane rw-explorer-search(브랜치 `lane/rw-explorer-search`) · 대상 ID `remote-explorer-2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 E2 행(304행).

## 1. 범위와 커밋

- `b9ca759e`: 삭제 확인 대화상자를 UI crate로 옮기고, remote `ExplorerUi`·`ExplorerSearchSurfaces`에 delete/create/rename/paste 배선.
- `fb2e1c39`: host 검사 4건 추가(host 64, fmt 통과).
- Cargo.toml·Cargo.lock 변경 없음.

## 2. 삭제 확인 대화상자 이동

- `native/taide-native-ui/src/delete-dialog.rs`(63줄): app `delete_dialog.rs`의 `Confirmation`·`Output`과 확인/취소 응답을 그대로 옮기고, `crate::presentation::message`·`crate::ui_dialog`·`crate::ui_tokens::Tokens`를 씁니다. 확인 동작 인덱스·`explorer.deleteConfirmTitle`/`Description`·`common.cancel`·`explorer.delete` 키는 원본과 같습니다.
- 같은 파일의 `Request`(project/path/name)를 UI 공용 타입으로 옮겼습니다. app `explorer_delete.rs`는 `pub use taide_native_ui::delete_dialog::Request;`로 재수출해 기존 `explorer_delete::Request` 경로와 필드를 유지합니다.
- app `delete_dialog.rs`는 `pub use taide_native_ui::delete_dialog::*;` shim만 남겼고 app `lib.rs`의 모듈 등록·기존 호출부(`domains/explorer_search.rs`의 `Confirmation`)는 그대로 동작합니다.
- `unique_name`(붙여넣기 충돌 이름)도 UI `explorer.rs`로 옮기고 app `explorer_clipboard`가 재수출합니다. 데스크톱의 붙여넣기 이름 규칙은 바뀌지 않습니다.

## 3. 원격 배선

- `native/taide-remote-web/src/explorer-ui.rs`: `Request`에 `Delete`·`Create`·`Rename`·`Paste`·`LayoutChange`를 더했습니다. `ExplorerUi`는 `Confirmation`을 보관하고 `show_delete`가 확인/취소를 처리합니다. pending seq는 page 외에 create·rename·paste·delete 결과를 기억하고, 성공 응답 뒤 follow-up 요청을 `take_follow_ups`로 돌려줍니다.
- `remote-surfaces.rs`: `ExplorerSearchSurfaces::explorer`가 `Action::RequestDelete(row)`→`Delete`, `Action::Create(request)`→`Create`, `Action::Rename(request)`→`Rename`, `Action::Paste(request)`→`Paste`로 바꿉니다. `finish_explorer`는 `Delete`를 대화상자 상태로만 저장하고 나머지는 명령으로 보냅니다.
- 삭제 확인: `web-entry.rs`가 셸 렌더 뒤 `BrowserEditor::show_explorer_delete`를 부릅니다. 확인하면 `file_delete {"path"}`를 보내고, 성공 응답 뒤 `layout_apply_path_change {"projectId","change":{"kind":"deleted","path"}}`를 보냅니다. 취소는 대화상자 상태만 지웁니다.
- 만들기: `file_create {"path","isDir"}` 성공 뒤 `tree_refresh {"projectId","dir": parent}`, 파일이면 `layout_open_tab`(kind file, title=파일명, target null, preview false)로 엽니다.
- 이름 변경: `file_rename {"from","to"}` 성공 뒤 `layout_apply_path_change {"kind":"renamed","from","to"}`, 이어 `tree_refresh {"dir": from의 부모}`.
- 붙여넣기: `file_copy {"from","to"}` 성공 뒤 `tree_refresh {"dir": 대상 디렉터리}`. `to`는 UI explorer의 `target`·`entry.path`·`sibling_names`·`conflict_suffix`로 계산하고, 충돌 시 `name copy.ext`, `name copy 2.ext` 규칙을 씁니다.
- 원본 명령 인자 모양은 `src/entities/file/file.ipc.ts` 9~15행, `src/entities/layout/layout.ipc.ts` 67~68행과 같습니다.

## 4. 검사

- `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`: **64 통과**(lib 4 + 통합 60, 0 failed).
- 신규 `tests/explorer-ui.rs` 4건:
  - `delete_확정은_file_delete와_deleted_path_change를_보낸다`: `file_delete` path와 `layout_apply_path_change` deleted change 인자.
  - `create는_file_create_is_dir_인자를_보낸다`: `file_create` path·isDir.
  - `rename은_file_rename과_renamed_path_change_인자를_보낸다`: `file_rename` from/to와 renamed change, 뒤따르는 `tree_refresh` dir.
  - `paste는_충돌_이름을_붙인_file_copy_인자를_보낸다`: `file_copy` from/to와 `main copy.rs` 충돌 이름.
- `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: exit 0(`fb2e1c39`).
- `cargo check --quiet ... --target wasm32-unknown-unknown --lib --features web-entry ...`와 probe `--locked` check는 E2 코드 커밋 `b9ca759e`에서 통과했습니다.

`<T>`는 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-explorer-search`입니다.

## 5. 원본 근거

- 삭제 확인: `src/features/explorer/entry-delete-dialog.tsx` 24~34행(제목·설명·Cancel·destructive Delete), `explorer-container.tsx` 316~319행.
- 만들기·이름 변경·삭제: `src/widgets/explorer/use-explorer-entry-crud.ts` 115행(create), 165행(rename), 184행(delete).
- 복사·이동: `src/widgets/explorer/use-explorer-clipboard.ts` 57~60행(copy는 `copyEntry`, cut은 `renameEntry`).
- 탭 경로 추종: `src/entities/layout/tab-path-change.ts` 316~337행(rename/delete 뒤 `layout_apply_path_change`).
- 사양: 6.1절 E2 행(304행), 완료 조건 "만들기·이름 변경·삭제·복사·`layout_apply_path_change`".

## 6. 원본과 다르게 둔 점·남은 것

- **partial 판정**: 삭제 확인·만들기·이름 변경·복사·`layout_apply_path_change`는 연결됐지만 아래 항목이 남아 E2를 complete로 두지 않습니다.
- **잘라내기 붙여넣기(이동)**: 현재 `Action::Paste`는 `entry.mode`와 무관하게 `file_copy`를 보냅니다. 원본은 `mode: 'cut'`이면 `file_rename`으로 이동하고 원래 디렉터리도 refresh합니다. 원격에서 잘라내기 후 붙여넣기는 복사로 동작하는 차이가 있습니다.
- **drag 이동**: 원본 탐색기의 drag/drop 이동 경로가 원격 surface에 없습니다.
- **삭제 후 tree 갱신**: `file_delete` 성공 뒤 `tree_refresh`를 직접 보내지 않고 `fs:changed`/`fs:rescan-required` 이벤트에 의존합니다. 원본 `confirmDelete`는 부모 dir를 refresh합니다.
- **layout 응답 파싱**: `layout_apply_path_change`의 `TabPathChangeResult`(layout·moved·closed_paths)를 읽지 않고 `layout:changed` 이벤트의 `layout_get` 갱신에 의존합니다. 원본은 응답의 moved/closedPaths로 프론트 모델·mirror·탭 상태를 즉시 옮깁니다.
- **순서**: create는 `tree_refresh` 응답을 기다리지 않고 파일 탭 열기를 이어 보내고, rename은 layout 변경 응답을 기다리지 않습니다.
- **복사 충돌 이름**: `unique_name` 한 건만 host 검사로 고정했고, 대소문자·확장자 없는 폴더·여러 번 충돌·원본 `pasteWithUniqueEntryName`의 모든 분기를 대조하지 않았습니다.
- **삭제 대화상자**: host 검사는 `sent_delete`로 확인 이후를 고정하고, 실제 confirm 버튼 클릭·취소·Esc·포커스는 브라우저 실기 몫입니다.
- **브라우저 실기(D11)**: 실제 연결에서 대화상자 표시·확인/취소, 파일 만들기·이름 변경·삭제·복사·붙여넣기, 탭 경로 추종, 오류 toast, CJK 글꼴·아이콘.

## 7. 테스트 부채

- 4건은 `Request::call`·`ExplorerUi::sent`/`response` 경계를 검사합니다. `ExplorerSearchSurfaces::explorer`의 실제 `Output.actions` 변환과 egui 컨텍스트 메뉴 클릭은 덮지 않았습니다.
- 삭제 확인 대화상자의 확인 클릭은 자동 검사에 없습니다. `Confirmation::show`의 버튼 라벨·`alert_retained` 동작은 UI crate 검사(`ui-dialog-tests`)가 일반 알림에 대해 갖지만 이 대화상자 전용 검사는 없습니다.
- 잘라내기(`Mode::Cut`)·drag 이동·삭제 후 tree refresh·layout 응답의 moved/closedPaths 처리는 후속 수정과 검사가 필요합니다.
- 실제 WebSocket 왕복·서버 `file_*` 응답·브라우저 파일 시스템 동작은 앱 `remote-files-tests.rs`와 실기 몫입니다.
