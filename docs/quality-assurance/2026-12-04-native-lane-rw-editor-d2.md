# rw-editor D2 untitled·view state 기반

작성일 2026-12-04 · lane rw-editor(브랜치 `lane/rw-editor`) · 대상 ID `remote-web-D2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 D2 행 · 이번 실행 범위: untitled 표시·미러·view state·prune의 BrowserEditor 배선까지.

## 1. 구현

### 1.1 untitled 문서·뷰 상태(`src/files.rs`)

- `FileViews`에 `untitled: BTreeMap<TabId, UntitledEntry>`를 더했습니다. `UntitledEntry`는 프로젝트와 `DocumentId`를 보관합니다.
- `bind_untitled(project, key, tab, draft)`는 `EditorStore::restore_untitled(tab, draft)`로 문서를 만들고 `attach_view`로 뷰를 붙입니다. 같은 `TabId`가 이미 있으면 새 문서를 만들지 않고 기존 문서에 뷰만 붙입니다. draft는 새 문서에만 적용되므로 두 번째 바인딩의 draft는 무시됩니다(`restore_untitled`의 기존 동작).
- `untitled_document`·`untitled_content`·`untitled_project`·`unbind_untitled`를 추가했습니다. `unbind_untitled`는 뷰를 떼고 마지막 뷰였으면 문서를 해제합니다.
- `view_state_json(view)`는 Monaco `saveViewState` 모양으로 직렬화합니다. `cursorState`는 primary를 먼저 두고 나머지 선택을 이어 붙이며 `selectionStart`·`position`의 `lineNumber`·`column`을 UTF-16 기준 1-based로 씁니다(`taide_native_editor::lsp::byte_to_position`). `viewState`에는 `scrollLeft`·`scrollTopWithoutViewZones`를 씁니다.
- `restore_view_state(view, saved)`는 같은 모양을 파싱해 `SelectionSet`·`ScrollPosition`으로 복원합니다. malformed·빈 cursorState는 무시하고, 최대 `MAX_RESTORED_CURSORS`(10,000)로 자릅니다. 기존 `folds`는 유지합니다.
- 원격 명령 호출 헬퍼를 공개 함수로 두었습니다: `prune_mirrors_call`(`file_prune_mirrors`), `prune_untitled_mirrors_call`(`file_prune_untitled_mirrors`), `convert_untitled_call`(`layout_convert_untitled`), `clear_untitled_mirror_call`(`file_clear_untitled_mirror`).
- `BrowserEditor`는 `show_tab`의 `TabKind::Untitled`에서 미러 목록이 준비될 때까지 `request_untitled`로 요청하고, 준비되면 `bind_untitled`에 미러 초안을 넘깁니다. 첫 표시에 `restore_view_state`로 `tab.view_state`를 복원하고, `NativeEditor::show_presented_with_save`로 그립니다. `output.changed`면 `observe_untitled`·`layout_set_dirty`(`DirtyState` 경유)를 연결하고, `save_requested`는 원본 원격의 Save As 대화상자 null처럼 no-op입니다. 표시 뒤 `layout_set_view_state`를 중복 억제해 보냅니다.
  - 정정(2026-12-13, rw-fix-editor core, editor-core-1·3·9): 3b5fdeef까지 이 경로는 실제로 동작하지 않았습니다. 미러 목록 응답을 poll이 받지 않아 untitled 탭이 빈 화면으로 남았고, `observe(tab, true)`는 poll 첫머리의 `dirty.retain(bound_tabs)`가 지워 `layout_set_dirty`가 나가지 않았습니다. 지금은 `MirrorState::response`가 목록 응답을 받고, `FileViews::open_untitled`가 대기·초안 복원(복원 시 dirty)을 하며, `bound_tabs`가 untitled 탭을 포함합니다. 검사: `tests/untitled-d2.rs` `poll이_보낸_untitled_목록_읽기의_서버_응답은_mirror_response가_받아_초안을_연다`, `untitled_탭의_dirty는_poll의_retain에서_지워지지_않고_layout_set_dirty로_나간다`. QA `2026-12-13-native-lane-rw-fix-editor-core.md`.

### 1.2 untitled 미러 목록(`src/mirrors.rs`)

- 원격 전용 `UntitledMirror { tab_id, content, saved_at_ms }`를 추가했습니다. `taide_model::file::UntitledMirrorEntry`는 `Serialize`만 있어 원격에서 `file_list_untitled_mirrors` 응답을 역직렬화할 수 없으므로, 같은 JSON 모양(`camelCase`)의 `Deserialize` 구조체를 원격 crate에 둡니다.
- `MirrorState`에 프로젝트별 untitled 목록·dirty·pending을 추가했습니다: `request_untitled`, `untitled_mirrors`, `next_untitled_reads`, `untitled_read_call`(`file_list_untitled_mirrors`), `untitled_sent`·`untitled_response`·`untitled_invocation_failed`, `record_untitled_write`, `settle_untitled`. `disconnected`가 untitled pending/dirty를 정리하고 실패를 기록합니다.
  - 정정(2026-12-13): `untitled_response`는 제품 경로가 부르지 않았습니다. 지금은 비공개이고 `MirrorState::response`가 untitled 대기 seq를 먼저 처리하며, `refresh_all`(재연결·rescan)이 untitled 목록도 다시 읽습니다.

### 1.3 untitled 미러 쓰기 디바운스(`src/mirror-writes.rs`)

- `UNTITLED_MIRROR_DEBOUNCE = 500ms`(원본 `HOT_EXIT_MIRROR_DEBOUNCE_MS`)와 `UntitledWriteRequest`(`file_mirror_untitled`, args `projectId`·`tabId`·`content`)를 추가했습니다.
- `MirrorWrites`에 탭별 untitled 엔트리를 두고 `observe_untitled`, `ready_untitled`, `prepare_untitled`, `settle_untitled`, `untitled_sent`, `untitled_failed`, `flush_untitled`, `retain_untitled_active`, `next_untitled_deadline`, `untitled_has_project`를 추가했습니다. 파일 경로 엔트리와 분리되어 기존 파일 미러 동작은 바뀌지 않습니다.
- `BrowserEditor::poll`이 `next_untitled_reads`로 `file_list_untitled_mirrors`를 보내고 응답을 `untitled_response`로 적용합니다. `ready_untitled`·`prepare_untitled`로 500ms 뒤 `file_mirror_untitled`를 보내며, 응답 성공 시 `record_untitled_write`·`untitled_committed`, 실패 시 `untitled_failed`로 정리합니다. `flush_mirrors`(닫기)도 `flush_untitled`·`flush_untitled_writes`를 포함합니다.
  - 정정(2026-12-13): 위 첫 문장의 "응답을 `untitled_response`로 적용"은 3b5fdeef 코드와 달랐습니다(호출 없음). 지금은 `MirrorState::response`가 적용합니다. 미러 쓰기 준비는 `MirrorWrites::prepare_ready_untitled`로 옮겼고, `retry`가 연결 종료로 실패한 untitled 쓰기도 다시 준비합니다(editor-core-12).

### 1.4 새 untitled intent(`src/remote-domains/editor.rs`)

- `new_untitled_call(project, pane)`가 `layout_open_untitled`를 `{"projectId", "target"}` 인자로 만듭니다.
- `apply_intent`의 `Intent::NewUntitled { project, pane }` arm이 `actions.invoke`로 그 명령을 보내고, 실패하면 `actions.notify_error(AppError::Internal(...))`로 알립니다. 나머지 intent arm은 기존 no-op입니다.
- B1의 `RemoteSurfaces`가 `ShellIntent::Editor`를 이 모듈로 보내므로, UI 탭바/메뉴의 "새 untitled" intent는 원격 서버에 `layout_open_untitled`를 보냅니다.
### 1.5 BrowserEditor 배선

- `poll`은 프로젝트 레이아웃이 처음 보일 때 프로젝트당 1회 `file_prune_mirrors`(열린 File 탭 경로 유지)와 `file_prune_untitled_mirrors`(열린 탭 + `closed_tabs`의 Untitled 탭 id 유지)를 보냅니다. 보조 창 레이아웃의 탭도 keep 집합에 포함합니다.
- 파일 탭은 bind 뒤 첫 표시에 `tab.view_state`를 복원하고, 표시 뒤 같은 중복 억제 경로로 `layout_set_view_state`를 보냅니다.
- `MirrorState::retain`이 untitled 항목·dirty를 함께 정리하고, `MirrorWrites::flush_status`가 untitled 대기·실패를 포함하며, `settle_untitled(dirty=true)`는 현재 시각을 due로 씁니다.

### 1.6 Cargo

- `Cargo.toml`·`Cargo.lock`은 바꾸지 않았습니다. 새 외부 의존 없음.

## 2. 실패 검사 → 통과

- 구현 전 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2`는 `FileViews::bind_untitled` 등 API 부재와 `UntitledMirror` 미정의로 컴파일 실패했습니다(exit 101, E0599·E0425 계열). 이 실패를 확인한 뒤 API를 추가했습니다.
- 구현 중 테스트 자체 오류 2건을 고쳤습니다.
  1. `view_state` 기대 column을 2로 적었으나 Monaco/원본 앱은 1-based입니다. 앱 `native/taide-native-app/src/editor-view-state.rs` 31~32행 `ModelPosition::from_byte`가 `byte_to_position`의 `character + 1`을 쓰므로 "a\nbc"의 byte 4는 line 2, column 3입니다. 기대값을 3으로 정정했습니다(구현에 맞춘 조작이 아니라 원본 규칙 근거).
  2. 같은 키 재사용 테스트의 helper가 호출마다 새 `PaneId`를 만들어 `ViewKey`가 달라졌습니다(두 번째는 새 뷰가 정상). 같은 `ViewKey`를 재사용하도록 테스트를 고쳤습니다. `bind_untitled`는 같은 키면 기존 뷰를 돌려줍니다.
- 최종 `--test untitled-d2`: **8 통과, 실패 0**(기존 6 + retain·flush_status 2).

## 3. 검사

| 검사 | 결과 |
| --- | --- |
| remote-web host `cargo test --features inspection --no-fail-fast` | **65 통과**(기존 57 + 신규 8), 실패 0 |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry` | exit 0 |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib --locked` | exit 0 |
| `cargo fmt -- --check` (remote-web) | exit 0 |
| UI·앱 검사 | UI/앱을 바꾸지 않아 이번 실행에서 생략(D1에서 UI 389·앱 편집기 필터 494 통과) |

경고는 기존 외부 crate(vendored eframe `homepage`, egui-input `f32::EPSILON`), UI non-host `dead_code` 3건, probe의 기존 remote-web 경고뿐입니다.

## 4. 원본 근거

| 동작 | 원본 근거 |
| --- | --- |
| untitled 초안·dirty·500ms 미러·마운트 복원·저장 대화상자 null | `src/widgets/editor-pane/untitled-pane.tsx` 37~190행 |
| untitled 미러 목록 조회 | `src/entities/file/file.ipc.ts` 31행, `file.query.ts` 73~78행 |
| untitled 6개 명령 인자 | `src/shared/api/bindings.ts` 242·245·246·300·302~305행 |
| view state 직렬화·복원·중복 억제·malformed 허용 | `src/widgets/editor-pane/use-editor-view-state.ts` 31~168행 |
| prune 시점과 keep 집합 | `src/widgets/editor-area/editor-area.tsx` 428~443행(open File 경로, open+closed Untitled tab id) |
| untitled 탭 메뉴 생성 | `src/widgets/editor-area/pane-tab-bar.tsx` 127행 |
| 서버 명령 처리 | `native/taide-native-app/src/remote-layout.rs` 187~214행, `remote-files.rs` 154~175행 |
| untitled 문서 API | `native/taide-native-editor/src/store.rs` 628~644(open_untitled)·830~853(restore_untitled) |

## 5. 원본과 다르게 둔 점·미완

- **convert 사용자 경로 없음**: 원본 원격은 `plugin:dialog|save`가 null이라 untitled Save As→`layout_convert_untitled`가 사용자 조작으로 도달하지 않습니다. `convert_untitled_call`은 상태·명령 헬퍼와 단위 검사만 두었고, 원본처럼 브라우저에서 저장 대화상자를 만들지 않습니다. `save_requested`도 no-op입니다.
- **`file_clear_untitled_mirror` 미호출**: `clear_untitled_mirror_call` 헬퍼는 있지만 untitled 탭 닫기·변환 시 호출하지 않습니다. 서버 prune이 닫힌 탭의 미러를 정리하는 것은 다음 실행의 close/unbind 배선에서 확인해야 합니다.
- **untitled 탭 unbind 미배선**: `FileViews::unbind_untitled`는 구현했지만 `BrowserEditor`/상위 탭 닫기 경로가 이를 호출하지 않습니다. 탭을 닫아도 문서·미러 상태가 세션 동안 남습니다.
- **view state 전송 시점**: 원본은 탭 전환·언마운트·종료 시 저장하지만, 원격은 매 프레임의 값이 마지막 전송과 다르면 보냅니다. 문자열 중복은 억제하지만 커서 이동마다 `layout_set_view_state`가 나갈 수 있어 원본보다 자주 호출됩니다.
- **모델 타입 재정의**: `UntitledMirrorEntry`에 `Deserialize`가 없어 원격 전용 `UntitledMirror`를 두었습니다. JSON 모양은 `camelCase`로 같습니다.
- **파일 탭 view state**: 파일 탭도 첫 표시에 복원하고 표시 뒤 저장하지만, 앱 D1의 `PersistedViewState`처럼 접기(contributionsState)는 다루지 않고 커서·스크롤만 저장합니다.
  - 정정(2026-12-13, editor-core-5): 이 차이 때문에 원격의 첫 표시 프레임이 데스크톱이 저장한 접기와 `firstPosition` 스크롤 기준을 지웠고, 원격은 `firstPosition`만 있는 값을 스크롤 0으로 복원했습니다. 지금은 `firstPosition`을 스크롤 복원으로 넘기고 접기를 데스크톱과 같은 공용 codec(`taide_native_ui::view_state_folding`)으로 읽고 쓰며, 받은 값의 모르는 키·contribution을 보존합니다. 탭을 다른 pane으로 옮길 때 상태를 새 view로 옮기고(editor-core-4), 닫힌 탭은 `unbind_file`/`unbind_untitled`로 정리합니다(editor-core-8). QA `2026-12-13-native-lane-rw-fix-editor-core.md`.

## 6. 브라우저 실기 항목

아래는 자동 검사로 확인하지 못한 "미확인(실기)"입니다.

1. 탭바/메뉴의 "새 untitled"로 탭이 생기고 빈 편집기가 그려지는지.
2. untitled에 입력하면 dirty 표시와 500ms 뒤 `file_mirror_untitled`가 전송되고, 새로고침 뒤 `file_list_untitled_mirrors`로 초안이 복원되는지.
3. 파일/untitled 탭을 전환·닫을 때 `layout_set_view_state`가 저장되고, 다시 열면 커서·스크롤이 복원되는지.
4. 프로젝트 활성 시 `file_prune_mirrors`·`file_prune_untitled_mirrors`가 각 1회 실행되고, 열린 탭·닫힌 untitled 탭의 초안이 유지되는지.
5. untitled Save As는 원본 원격처럼 대화상자가 null이라 아무 일도 하지 않는지(원본과 같은 동작인지).
6. 한국어 IME 입력과 untitled draft 저장·복원.

## 7. 테스트 부채·남은 작업

- untitled 탭 닫기·변환 시 `unbind_untitled`·`file_clear_untitled_mirror` 호출과 dirty 상태 정리.
- `MirrorWrites` untitled 실패의 재시도·재연결 flush 정책. 현재 `untitled_failed`는 실패만 기록하고 자동 재시도하지 않습니다.
- view state 전송 빈도(프레임별 변경 전송)를 원본처럼 탭 전환·종료 시점으로 줄일지 검토.
- `file_prune_mirrors` keepPaths·`file_prune_untitled_mirrors` keepTabIds 계산과 보조 창 포함은 코드 경로만 있고 자동 검사가 없습니다.
- view state는 원본 Monaco 모양과 호환되지만, 데스크톱 앱과의 상호 복원(원격에서 저장한 상태를 데스크톱이 읽기)은 실제 앱에서 확인하지 않았습니다.
- untitled 표시·미러·view state·prune 배선은 host 검사(단위 상태)와 wasm 컴파일로만 확인했고, 실제 egui 프레임에서 `show_tab`을 돌리는 자동 검사는 없습니다.
- clippy는 실행하지 않았습니다.
