# native lane editor-defaults 2/4 (observe-inline) — 외부 변경 관찰 실패의 편집기 자리 인라인 오류와 settings-78 판정

> 작성일: 2026-12-01 · lane `editor-defaults`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/editor-defaults`, 브랜치 `lane/editor-defaults`) · 기준 `docs/handoff/native-completion/15-remaining-settings.md` settings-78 (d)(e)(f), status-strings QA `2026-12-01-native-lane-status-strings-editor-field.md` 3.1·6절 1번·8절, 메인 채택 결정 2(2026-12-01)
> 대상 ID: settings-78(오류 표시 경로). 앞 묶음 `2026-12-01-native-lane-editor-defaults-message-bubble.md`(editor-95 말풍선, 미커밋)의 변경 위에서 이어 작업했습니다.

## 1. 대상과 결과 요약

| ID | 묶음 전 | 묶음 뒤 | 요약 |
| --- | --- | --- | --- |
| settings-78 | partial | partial | 남은 원본 표면 차이 2개 중 마지막인 "외부 변경 관찰 실패 = 기록만"을 원본 파일 query 재조회 실패 표면(편집기 자리 인라인 오류)으로 바꾸고, LSP 동기화 제외와 다음 관찰 성공 회복을 맞춤. 15 문서 (d) 5번(다른 영역 행 비고) 수행. 남은 것은 15 문서 (e) 마지막 줄의 병합 게이트 앱 lib 필터 없는 실행뿐(7절) |

## 2. 원본 동작 근거

### 2.1 파일 query 재조회 실패 (`src`)

- 편집기 탭 본문은 `useQuery(fileQueryOptions(path))`(`src/widgets/editor-pane/editor-pane.tsx` 76)를 읽습니다. `fileQueryOptions`는 `staleTime: Infinity`(`src/entities/file/file.query.ts` 53-59)이고, 외부 변경은 `fs:changed`가 바뀐 경로의 `FILE.CONTENT` 키만 무효화해 재조회합니다(`src/app/providers/ipc-sync-provider.tsx` 29-52 `isFilePathQueryForChangedPaths`). 전역 `retry: 0`(`src/app/query-client.ts` 12)이라 재조회 1회 실패가 곧 오류입니다.
- 재조회 실패 → `isError` → `editor-pane.tsx` 365-371: `missingSourceMirror`가 없으면 편집기 자리 가운데 `text-status-error` 인라인 문구(`useIpcErrorMessage(error)`, 77), 있으면 382-395 원본 삭제 초안 화면(`editor.sourceDeleted` + `editor.saveDraftAs` + 초안 본문).
- `resolveEditorStateForRender`(360)와 `canRenderCodeEditor`(`code-editor-visibility.ts` 16-17)가 오류 동안 `CodeEditor`를 그리지 않고, LSP 세션도 `enabled: ... canRenderCodeEditor(isPending, isError, tier)`(`use-editor-lsp-integration.ts` 249-255)라 오류 동안 꺼집니다(문서 닫힘).
- 오류 동안의 재조회: TanStack Query v5 `fetchState`(`node_modules/@tanstack/query-core/build/modern/query.js` 411-419)는 데이터가 있으면 `status`를 `pending`으로 되돌리지 않으므로, 다음 재조회가 끝날 때까지 `isError`가 유지됩니다(재조회 시작 시점에 이전 본문이 다시 보이지 않음). 재조회 성공 → `isError` 해제 → 편집기·LSP 복귀.

### 2.2 원본 삭제 초안 분기(`missingSourceMirror`)의 조건

`missingSourceMirror`는 `FILE.MIRRORS` query 캐시(`editor-pane.tsx` 81·94)에서 `sourceMissing`인 항목입니다. 이 캐시는 `fs:changed`에서 무효화되지 않고(`ipc-sync-provider.tsx` 44-46), mirror 쓰기 때 `sourceMissing: diskModifiedMs === null`로 갱신됩니다(`use-editor-file-persistence.ts` 224-237). 따라서 원본에서 열린 dirty 파일이 외부에서 지워졌을 때:

- mirror가 지우기 전에 이미 기록된 흔한 경우: 캐시의 `sourceMissing`이 `false`로 남아 인라인 오류입니다.
- 지운 뒤 mirror 쓰기가 한 번 더 일어난 경우(지우는 순간 debounce 대기 중이던 편집)에만 초안 화면입니다.

## 3. 구현

### 3.1 변경 파일

- `native/taide-native-app/src/domains/editor.rs` `apply_editor_reply`의 `Reply::ObservedFile`(971-1024):
    - 관찰 대상 문서를 가리키는 탭 경로 전부(`self.files`에서 같은 `DocumentId`)를 모읍니다.
    - host 준비(`file_sync::prepare_document` = 원본 `openFile` 재조회에 해당) 실패: NotFound면 자동 저장 끔(기존), 그 경로들을 `failed`에 오류와 함께 넣습니다. `tab_content`의 기존 `failed` 분기(5770-5780, 열기 실패와 같은 가운데 `error_fg_color` 인라인 `describe_error`)가 편집기 대신 그려지고, `reconcile_lsp`의 기존 제외(2577-2583 `failed.contains_key`)로 바인딩이 유지 목록에서 빠져 `retain_bindings`가 닫습니다. 문서는 저장소에 남습니다(원본 Monaco 모델이 오류 동안 남는 것과 같음).
    - 준비 성공 뒤 `commit_observation` 성공: 그 경로들을 `failed`에서 지운 뒤 기존 처리(dirty 동기화·persistence settled). 회복은 이 지점 한 곳입니다.
    - `commit_observation` 실패(저장소 내부: 정체 불일치, 크기 한도, 거절 등급, 종료 중)는 원본 재조회 실패에 대응하지 않는 native 내부 오류라 기존 LOG `native file observation failed`를 유지합니다.
- `native/taide-native-app/src/domains/preview.rs` `reconcile_previews`(441-472, 범위 밖 최소 수정, 3.3절): `fs:changed`·rescan 무효화가 `failed`를 지울 때 적재된 문서(`self.files`에 있는 경로)는 건너뜁니다.
- `native/taide-native-app/src/lsp.rs` 696-699: 검사 전용 `#[cfg(test)] is_synced`(앱 쪽 바인딩 목록 `synced` 조회).
- 검사: `native/taide-native-app/src/application-file-loading-tests.rs` 406-517(새 검사 1개와 도우미 2개, 모듈 `application::file_loading_tests`).

### 3.2 작은 결정(원본에 가장 가까운 안)

1. 관찰 실패에서 원본 삭제 초안 화면을 새로 만들지 않음: 2.2절대로 원본의 흔한 경우는 인라인 오류이고, 초안 분기는 메모리 캐시의 `sourceMissing` 갱신 시점에 달려 있습니다. native는 그 캐시가 없어 디스크 상태(`missing_draft::prepare`)로 대신하면 원본이 인라인 오류인 흔한 경우에도 초안 화면이 됩니다. 또 관찰 문서는 저장소에 dirty로 남아 있어 초안 저장의 기본 대상(원래 경로)이 `save_missing_draft`의 "열린 dirty 대상 거절"(`DIRTY_SAVE_DESTINATION_REFUSED`)과 `refresh_clean_file`의 `UnsavedChanges`에 막힙니다. 그래서 초안 화면은 기존 열기 실패 경로(`Reply::MissingDraft`)에만 두고, `tab_content`의 우선순위(`missing_drafts` → `refused` → `failed`)는 그대로입니다. 남은 차이는 6절 1번.
2. 회복 지점은 다음 관찰 성공뿐: `reconcile_previews`가 `fs:changed`마다 `failed`를 지우면 관찰 응답이 오기 전 프레임에 지워진 파일의 옛 본문이 다시 그려지고 LSP가 다시 열렸다 닫힙니다. 원본은 재조회 동안 `isError`를 유지하므로(2.1절) 적재된 문서의 `failed`는 관찰 결과만 바꿉니다. 적재되지 않은 경로(열기 실패)는 이전처럼 `fs:changed`에 지워져 다시 열기를 시도합니다.
3. 관찰은 기존 경로 그대로: watcher 변경 → `tick_explorer_search_trees` → `queue_project_observations`(프로젝트의 적재 문서 전부) → `flush_observations` → host `ObserveFile`. 실패한 문서도 `self.files`에 남아 다음 변경 때 다시 관찰됩니다.
4. 인라인 문구: 열기 실패와 같은 `describe_error`(원본 `useIpcErrorMessage`와 같은 오류 문구 규칙, 새 문자열 없음).

### 3.3 범위 밖 최소 수정

- `domains/preview.rs` `reconcile_previews`의 `failed` 지우기 3곳에 "적재된 문서가 아니면" 조건. 미리보기 무효화 자체(`refused`·preview 캐시·web 취소)는 바꾸지 않았습니다. widgets-3 lane이 고치는 미리보기 화면 호출부와 다른 함수입니다.
- `lsp.rs`에 검사 전용 조회 함수 1개(제품 빌드에 없음).

## 4. 15 문서 settings-78 (d) 5번: 다른 영역 행 비고 기록

status-strings QA 두 문서의 분류표에서 사용자에게 보이는 표면이 바뀐 지점을 영역별로 골라 기능표 비고 끝에 "2026-12-01 settings-78 (d) 5번(판정 불변)" 한 줄을 붙였습니다. 판정은 바꾸지 않았습니다.

| 행 | 바뀐 표면 | 근거 |
| --- | --- | --- |
| shell-99 | 상태 표시줄 오류 문자열 라벨·`status` 필드 삭제, 앱 전역 21곳(rename·code action toast만, 종료·재연결·키맵·렌더 내부 기록) | shell-domains 3.1 |
| editor-46 | rename 실패 toast만, 시작 실패 기록 | shell-domains 3.1, editor-field 3.1 |
| editor-47 | code action 실패 toast만, 시작 실패·code lens 명령 실패 기록 | shell-domains 3.1, editor-field 3.1·3.3 |
| editor-63 | 외부 변경 관찰 실패 → 편집기 자리 인라인 오류·LSP 제외·다음 관찰 회복(이 묶음) | 이 문서 3절 |
| editor-65 | 다른 이름으로 저장 대상이 열린 dirty 문서 → error toast, native 전용 가드 기록 | editor-field 3.4 |
| explorer-search-26 | 시끄러운 reveal 실패: 상태줄 → 기록(원본 unhandledrejection 파일 로그) | shell-domains 3.2 |
| explorer-search-29 | 트리 다음 page 실패 → `tree_failures` 누락 화면, 펼치기 실패 기록 | shell-domains 3.2 |
| terminal-agent-5 | 글꼴 적재·커서·입력 flush 실패 기록 | shell-domains 3.4 |
| preview-21 | web renderer 실패 → 인라인 + 기록, host 재연결 실패 기록 | shell-domains 3.4 |
| git-50 | Revert Block 편집 실패·Claude diff 그리기 실패 기록 | shell-domains 3.3 |
| git-62 | 충돌 해결 편집 적용 실패 기록 | shell-domains 3.3 |

이미 기록된 행: editor-95(Go to 결과 없음 → 말풍선, 1/4 묶음), commands-ui-96(팔레트 Files 조회 큐 가득 참 → 기록, status-strings 2/2). 렌더 내부 실패만 바뀐 나머지 지점은 화면에 보이던 것이 원본에 없는 상태 표시줄 라벨뿐이라 shell-99 한 줄로 묶었습니다.

## 5. 검증

### 5.1 새 검사

`file_loading_tests::실제_외부_삭제로_관찰이_실패하면_편집기_자리_인라인_오류와_lsp_제외를_유지하고_다음_관찰_성공에_회복한다`(실제 `NativeApplication`, rust-analyzer mock으로 외부 LSP 연결된 `.rs` 파일 탭):

1. 보이는 문서가 LSP에 동기화되고 본문 줄(`body`)이 그려짐을 확인합니다.
2. 파일을 지우고 `AppEvent::FsChanged{Removed}`를 발행 → watcher 경로(`tick_explorer_search_trees` → `queue_project_observations` → `flush_observations` → host `ObserveFile`) → `failed`에 탭 경로, 진행 중 관찰 없음, LSP 바인딩 닫힘. 화면에 `describe_error` 문구가 있고 본문 줄은 없으며 문서는 저장소에 남음.
3. 파일이 여전히 없는 채 `FsChanged{Modified}`를 발행하고 정확히 한 프레임(`logic` + `ui`) → `failed` 유지, 인라인 문구 유지, 옛 본문 없음, LSP 다시 열리지 않음. 그 관찰이 끝난 뒤에도 같음.
4. 새 내용으로 파일을 다시 만들고 `FsChanged{Created}` → `failed` 해제와 LSP 재동기화, 문서가 새 내용·clean, 화면에 새 줄(`restored`)이 있고 인라인 문구 없음. 처음부터 끝까지 toast 수 불변, `file observation` 기록 없음.

실패 확인 순서: 검사를 먼저 넣고 실행해 2단계 대기에서 실패(`phase=observation failure`, 10초 시간 초과, `failed`가 채워지지 않음)했습니다. 구현 뒤 통과했고, `reconcile_previews`의 경로 조건만 되돌려 다시 실행하면 3단계 `assert!(application.failed.contains_key(&path))`(474줄)에서 실패함을 확인한 뒤 되돌렸습니다.

실제 앱 경로: `main.rs` 75 `NativeApplication::new` → `eframe::App::logic` → `background_tick`(`reconcile_previews` 1130, `poll` 1131 → `HostReply::Editor` → `apply_editor_reply` 783, `reconcile_lsp` 1183, 관찰 제출 1349·1365) → `eframe::App::ui` → `AppSurfaces::tab_content`의 `failed` 분기. 검사는 같은 `NativeApplication`을 kittest 문맥으로 구동합니다.

### 5.2 실행한 명령과 결과

모든 cargo 명령은 `--manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/editor-defaults/native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/editor-defaults`입니다. 넓은 실행에는 휴지통 검사 3개 `--skip`을 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --lib -- 실제_외부_삭제로 --test-threads=2`(구현 전) | 0 통과 1 실패(관찰 실패 대기 시간 초과) |
| 같은 명령(구현 뒤) | 1 통과 |
| 같은 명령(`reconcile_previews` 경로 조건만 되돌림) | 0 통과 1 실패(474줄 한 프레임 단언) → 조건 복원 |
| `cargo fmt -- --check` | 처음 새 검사의 `wait` 호출 3곳 차이 → `cargo fmt` 적용(바뀐 파일은 새 검사 파일뿐) → 다시 `--check` 통과 |
| `cargo check --quiet --all-targets` | 통과. 경고는 기존 것뿐(vendor deprecated, `editor-code-actions.rs` `is_applying`, `zen.rs` mut, `fixture_with_emmet_peek`). `tests/disk.rs`의 `Reply::ObservedFile { result, .. }`는 구조체를 바꾸지 않아 영향 없음 |
| `cargo test --quiet --lib -- application::file_loading_tests application::preview_tests application::explorer_search_tests application::missing_draft_tests failure_log_tests application::domains::git::diff_tests application::domains::git::base_tests application::domains::git::editor_tests editor_message_tests string_audit --test-threads=2 --skip <휴지통 3개>` | 67 통과, 0 실패(17.4초). `failed`·`FsChanged`·`reconcile_previews`를 쓰는 검사 파일과 문자열 감사 포함 |
| `cargo test --quiet --lib -- application::domains::editor application::inlay_hints_tests application::startup_tests application::json_tests application::code_actions_tests application::context_menu_tests application::sticky_definition_tests application::view_state_tests --test-threads=2 --skip <휴지통 3개>` | 124 통과, 1 실패(55.4초): `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다` 4524 `readonly_after.metadata.read_only` |
| `cargo test --quiet --lib -- actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다 --test-threads=2`(단독 재실행) | 1 통과 |

위 1건 실패의 판단: 그 검사는 4125-4133에서 peek 파일을 디스크에 쓰고(`std::fs::write`) 저장소 문서만 `read_only`로 바꿉니다. 실제 watcher가 그 쓰기를 늦게 알리면 관찰 성공(`commit_observation` → `observe_file`의 `DocumentMetadata::from_opened`)이 디스크 기준 `read_only: false`로 덮을 수 있는 검사 안의 경합이며, 이 묶음은 관찰 성공 경로의 메타데이터 처리를 바꾸지 않았고(성공 때 `failed` 지우기만 추가) peek 문서는 `self.files`에 없어 새 분기에 닿지 않습니다. 다른 lane 빌드로 CPU 부하가 큰 상황의 흔들림으로 보고 단독 재실행 통과로 구분했습니다.

실행하지 않은 것: 앱 lib 필터 없는 전체 실행과 통합 검사(`tests/*.rs`)는 lane 규칙대로 메인 병합 게이트 몫입니다. UI crate·taide-model을 바꾸지 않아 remote-web Wasm 확인과 UI `snippet_` 검사는 해당 없음. 새 사용자 문자열은 없습니다(`string_audit` 통과).

## 6. 남은 범위와 위험

1. 원본 삭제 초안 분기: 원본은 지운 뒤 mirror 쓰기가 한 번 더 일어난 경우에만 관찰 실패가 초안 화면이 되는데, native 관찰 실패는 항상 인라인 오류입니다(3.2절 1번). 초안을 보려면 탭을 닫았다 다시 열면 기존 열기 실패 경로가 디스크 mirror로 초안 화면을 엽니다. 원본처럼 하려면 persistence의 마지막 mirror 쓰기 결과(`disk_modified_ms` 없음)를 문서별로 기억하고, 관찰 문서용 초안 저장(원래 경로 대상의 dirty 거절 예외, dirty 문서 갱신)을 함께 바꿔야 해서 이 묶음에서 하지 않았습니다.
2. 관찰 성공이지만 저장소 반영이 거절되는 경우(파일이 거절 등급 크기로 바뀜): 원본은 재조회 성공 + `tier === 'refused'`라 거절 안내 화면(`editor-pane.tsx` 398-412)인데, native는 `commit_observation`이 `EditorError::Refused`로 실패해 기록만 남고 이전 본문(또는 이전 관찰 실패의 인라인 오류)이 남습니다. 관찰 실패 표면이 아니라 관찰 성공 뒤 등급 전환이라 이 묶음 범위 밖입니다.
3. 내장 JSON·TypeScript 언어 서비스(`reconcile_builtin_json`, `editor_typescript`)의 문서 동기화는 이 묶음에서 확인하지 않았습니다. 검사는 외부 LSP(rust-analyzer mock) 바인딩만 봅니다.
4. `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`의 부하 시 흔들림(5.2절): 검사가 디스크 쓰기 뒤 저장소 메타데이터만 바꾸는 구조라 watcher 관찰과 경합할 수 있습니다. 이 묶음 범위 밖이라 검사를 고치지 않았고, 병합 게이트에서 다시 실패하면 그 검사의 쓰기 뒤 관찰 정착(`settle_startup_observations`와 같은 대기)을 넣는 것이 후보입니다.
5. (2026-12-01 수정 회차 추가) 회복 시점 차이: 원본은 재조회 실패 query가 invalidated로 남아 탭을 다시 mount할 때도 다시 가져옵니다(TanStack v5 기본 `refetchOnMount: true`, `src/app/query-client.ts`는 `refetchOnWindowFocus`만 끔). 그래서 원본은 파일이 다시 생긴 뒤 다른 탭에 갔다 돌아오기만 해도 회복할 수 있는데, native는 다음 관찰 성공(그 경로의 watcher 변경)에서만 회복합니다. 재현: 열린 파일을 외부에서 지워 인라인 오류를 띄운 뒤, watcher 이벤트가 오지 않는 방법으로 파일을 되돌리고 탭을 전환. 생략 이유: 파일을 되돌리면 보통 watcher 생성 이벤트가 와서 같은 회복 경로를 탑니다. 남은 위험: watcher가 이벤트를 놓친 경우 탭 전환만으로는 회복되지 않음(탭을 닫았다 열면 회복). 실행 시점: 탭 전환 시 재관찰을 넣을 때.

## 7. 판정

- (2026-12-01 수정 반영, 8절) 아래 판정은 그대로입니다.
- settings-78: partial 유지. 15 문서 (f)의 세 조건 중 `status` 필드·라벨 제거와 분류 표 기록은 status-strings lane에서 끝났고, 그 lane이 partial로 낮춘 사유 세 가지 중 원본 표면 차이 2개(Go to 결과 없음 = 1/4 묶음 말풍선, 외부 변경 관찰 실패 = 이 묶음 인라인 오류)와 (d) 5번(4절)을 해소했습니다. 남은 것은 (e) 마지막 줄 "앱 lib 전체를 병합 게이트와 같은 명령으로 한 번"뿐이며 lane 규칙상 이 lane에서 실행할 수 없어 통과로 쓰지 않았습니다. 메인 병합 게이트의 앱 lib 필터 없는 실행이 통과하면 complete로 올릴 수 있습니다.

## 8. 수정(2026-12-01, 리뷰 반영)

리뷰 판정: 차단 0건. 비차단 중 이 묶음에 해당하는 세 가지를 처리했습니다.

### 8.1 옛 경로로 제출된 관찰 결과가 이름 바꾸기 뒤에 도착하는 경쟁

- 문제: `Reply::ObservedFile`이 응답 시점의 `self.files`에서 같은 문서의 경로를 모으므로, 앱 안 이름 바꾸기·이동 동안 옛 경로로 제출된 관찰이 `Renamed` 처리 뒤 NotFound로 돌아오면 새 경로가 `failed`에 들어가 인라인 오류가 뜨고, 그 경로의 watcher 변경이 없으면 회복되지 않았습니다(이 묶음 전에는 기록과 `disable_auto_save`만 남던 기존 경쟁이 화면에 드러난 것).
- 수정: 관찰 응답에 제출 경로를 싣고(`APP/domains/editor.rs` `Reply::ObservedFile.path`, 제출 424-431), 처리(976-993)에서 문서의 현재 key가 `DocumentKey::File(path)`가 아니면 결과를 버립니다. 제출 경로는 `queue_project_observations`(5204)가 그 시점 문서 key에서 만든 것뿐이라 같은 비교가 맞습니다. 버린 뒤에는 새 경로의 watcher 변경이 기존 경로대로 다시 관찰합니다. 옛 경로 결과로 `disable_auto_save`가 새 경로 문서에 걸리던 기존 문제도 함께 사라집니다.
- 검사: `file_loading_tests::실제_옮기기_전_경로로_제출된_관찰이_늦게_실패해도_지금_경로를_인라인_오류로_바꾸지_않는다` — 실제 `NativeApplication`의 `apply_editor_reply`(앱 `poll`이 부르는 같은 함수)에 문서의 이전 경로(`moved-from.rs`)로 NotFound를 주면 `failed`가 비고 본문 줄이 그대로 그려지며, 같은 응답을 현재 경로로 주면 `failed`에 들어감(대조). 가드 뒤에 작성해 수정 전 실패는 실행으로 확인하지 않았습니다(수정 전에는 같은 문서 id의 경로를 모두 `failed`에 넣으므로 첫 단언이 깨지는 구조). `tests/disk.rs`의 `Reply::ObservedFile { result, .. }` 패턴은 그대로 컴파일·통과(2 passed).

### 8.2 6절 5번 추가

원본 `refetchOnMount`로 탭 재mount 때도 회복하는 차이를 6절 5번으로 적었습니다.

### 8.3 병합 보고에서 알릴 선택

메인 지시문은 "mirror가 있으면 원본 삭제 초안 화면"이었지만, 원본 소스상 관찰(재조회) 실패가 초안 화면이 되는 것은 `FILE.MIRRORS` 캐시의 `sourceMissing`이 삭제 뒤 mirror 쓰기로 갱신된 경우뿐이라(`ipc-sync-provider.tsx` 44-46이 그 캐시를 무효화하지 않음, `editor-pane.tsx` 365-371) 흔한 경우인 인라인 오류만 구현했습니다(3.2절 1번, 6절 1번). 지시와 다른 선택이므로 메인 병합 보고에 적어 주십시오.

### 8.4 실행한 명령

message-bubble QA 7.4절(같은 회차에 함께 실행): `실제_외부_삭제로`·`실제_옮기기_전` 포함 8 passed, `application::file_loading_tests`·`preview_tests`·`explorer_search_tests`·`missing_draft_tests` 등 48 passed, `rename`·`retarget`·`find`·`locations`·`observ` 등 66 passed, `--test disk` 2 passed, `cargo check --all-targets`·`cargo fmt --check` 통과.
