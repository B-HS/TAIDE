# native lane status-strings 2/2 (editor-field) — 편집기 영역 status 대입 이전과 상태 표시줄 라벨 제거

> 작성일: 2026-12-01 · lane `status-strings`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/status-strings`, 브랜치 `lane/status-strings`) · 기준 `docs/handoff/native-completion/15-remaining-settings.md` settings-78 (d)(e)(f), `16-remaining-commands-ui.md` commands-ui-96 (d)(e)(f), 결정 3 A(`06-decisions.md`, 채택된 결정의 실행)
> 대상 ID: settings-78(오류 표시 경로), commands-ui-96(비국제화 문자열). 앞 묶음 `2026-12-01-native-lane-status-strings-shell-domains.md`(편집기 밖 49곳 → 0, `FailureLog` 도입)의 미커밋 변경 위에서 이어 작업했습니다.

## 1. 대상과 결과 요약

| 항목 | 묶음 전 | 묶음 뒤 |
| --- | ---: | ---: |
| `domains/editor.rs` `self.status`·`*self.status`·`*status` 대입 | 56 (+ `let status = &mut *self.status` 1) | 0 |
| 편집기 밖(1/2 묶음) | 0 | 0 |
| `NativeApplication.status` 필드 | 있음 | 삭제 |
| `show_window`의 `self.status.take()`·`self.status = status` | 있음 | 삭제 |
| `AppSurfaces.status: &mut Option<String>`와 `status: &mut status` | 있음 | 삭제 |
| `status_bar`의 `ui.label(status)` | 있음 | 삭제 |
| 검사 파일의 `application.status` 참조(`grep -rn "application\.status"`, 여러 줄 식 `application`/`.status` 2곳 별도) | 19개 파일 44줄 | 0 |

세는 명령: `grep -n -e "status = Some(" -e "status =$" -e "self\.status" -e "\*status" native/taide-native-app/src/domains/editor.rs`(56곳 + 6198 `let status = &mut *self.status;`). 15 문서 (e)의 grep(`grep -rn -e "self\.status\b" -e "status: &mut Option<String>" native/taide-native-app/src`) 결과 11줄은 모두 다른 타입의 자기 필드입니다: `search-panel.rs` 10줄(검색 패널 `Status` enum 상태), `git-scm.rs` 168(SCM 모델 상태). 제외 기준은 "`NativeApplication`·`AppSurfaces`의 필드가 아닌 것"이고, 그 둘의 `status`와 `status: &mut Option<String>`은 0줄입니다.

## 2. 분류 규칙과 표면

- TOAST-KEEP: 같은 자리에서 이미 `self.report(..)`/`toasts.ipc_error`를 띄움 → `status` 줄만 삭제.
- PROPAGATED: 오류가 같은 자리의 `event.completion.send(result)`로 호출자에게 그대로 돌아가고, 호출자가 원본 표면(toast·LSP 응답)으로 보임 → `status` 줄만 삭제.
- TOAST: TS 대응이 `toast.error(describeIpcError(error))` → `self.report(&error)`.
- INLINE-KEEP: 원본과 같은 인라인 표면이 이미 그 오류를 그림 → 기록하지 않음.
- LOG: TS 화면 표시 없음(렌더·저장소 내부, LSP 전송·동기화, native 전용 가드) → 1/2 묶음의 `FailureLog::warn`(같은 문구 한 번만 `log::warn!`). 문구는 `"native <단계> failed: {..}"`이고 값은 `AppError::kind()` 또는 필드 없는 enum(`EditorError`)의 `Debug`라 경로·본문·시크릿이 들어가지 않습니다.

## 3. 지점별 분류표 (`domains/editor.rs`, 줄 번호는 1/2 묶음 뒤 작업 트리 기준)

### 3.1 `apply_editor_reply`·`apply_editor_intent`·요청 함수

| 함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `apply_editor_reply` PeekModels 803 | peek 참조 모델 적재(저장소) 실패 | 원본 Monaco peek 모델 해석은 로컬, 실패 표시 없음 | LOG `native peek model failed` |
| `apply_editor_reply` MarkerOpened 894 | 문제 marker 열기의 저장소 반영 실패 | 같은 자리의 host 실패(`Err(error)`)는 이미 `self.report`; 저장소 반영은 로컬 | LOG `native problem marker open failed` |
| `apply_editor_reply` ObservedFile 1004 | 외부 변경 관찰 반영 실패(NotFound면 자동 저장 끔) | 원본은 `fileQueryOptions` 재조회 실패가 `isError` → 편집기 자리 인라인 오류(`src/widgets/editor-pane/editor-pane.tsx` 365-371). native는 관찰 실패 뒤에도 마지막 내용을 유지하므로 인라인으로 바꾸면 편집기 상태 전이(문서 숨김·회복)가 바뀜 → 이 lane은 동작을 바꾸지 않음(6절 2번) | LOG `native file observation failed` (문구에서 경로 제거, `Reply::ObservedFile.path`는 이 문구에만 쓰여 함께 삭제) |
| `apply_editor_reply` DiskChosen 1047 | 충돌 배너 "디스크 보기/내 것 유지" 반영 실패 | `src/widgets/editor-pane/use-editor-file-persistence.ts` 534-548 `handleViewDisk`·`handleKeepMine`은 이미 받은 내용으로 하는 로컬 연산, 실패 경로 없음 | LOG `native disk choice failed` |
| `apply_editor_reply` MissingDraftSaved 1187 | 저장 뒤 열린 문서 refresh(저장소) 실패 | 저장소 내부 | LOG `native saved draft refresh failed` |
| `apply_editor_reply` 1401 | 닫기 저장 중 문서가 다시 바뀌어 확인 대화상자로 돌아감 | `src/widgets/editor-area/use-request-close-tab.tsx` 150-165는 이 검사 자체가 없음(native 전용 안전장치), 대화상자 재표시가 사용자 표면 | LOG `native document changed during close save` |
| `apply_editor_intent` 1529 | 들여쓰기 요청 준비(저장소) 실패 | commands lane 선례(들여쓰기 적용 실패 = native 편집 오류 → `log::warn!`) | LOG `native indentation request failed` |
| `apply_editor_intent` 1620 | 독립 색 선택기 열기 실패 | 원본 `StandaloneColorPickerController`는 로컬 위젯 | LOG `native standalone color picker failed` |
| `request_editor_code_actions_from_source` 2086 | code action 시작(view 조회) 실패 | Monaco code action 트리거는 로컬, 오류는 `onUnexpectedError` = console | LOG `native code action request failed` |
| `request_editor_rename_from_source` 2150 | rename 시작(view 조회) 실패 | 같은 근거(rename 결과 실패 toast는 `application.rs` `background_tick`에서 이미 처리) | LOG `native rename request failed` |
| `request_editor_formatting` 2343 | LSP 서식 요청 제출 실패 | Monaco 서식 provider 오류는 `onUnexpectedExternalError` = console. 바로 아래 줄 기존 선례 `log::warn!("native formatter request refused: ..")` | LOG `native formatting request failed` |

### 3.2 `reconcile_lsp`·`dispatch_completion`·`consume_location_model`

| 함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `reconcile_lsp` 2522 | LSP 모델 정합 실패 | 원본 language client 동기화 오류는 console, 상태는 LSP 상태 표시가 맡음 | LOG `native language server model reconcile failed` |
| `reconcile_lsp` 2533 | 프로젝트 유지 목록 반영 실패 | 같은 근거 | LOG `native language server project retain failed` |
| `reconcile_lsp` 2557·2607 | 문서 sync 제출 실패(보이는 문서, peek 문서) | 같은 근거 | LOG `native language server sync failed` |
| `reconcile_lsp` 2568 | 문서 기호 요청 제출 실패 | 같은 근거 | LOG `native document symbols request failed` |
| `reconcile_lsp` 2580 | 구문 접기 요청 제출 실패 | 같은 근거 | LOG `native syntax folding request failed` |
| `reconcile_lsp` 2613 | 바인딩 유지 목록 반영 실패 | 같은 근거 | LOG `native language server binding retain failed` |
| `dispatch_completion` 2879 | provider 없는 완성 응답 반영 실패 | Monaco suggest 오류는 `onUnexpectedError` | LOG `native editor completion failed` |
| `dispatch_completion` 2885 | 완성 요청 제출 실패 | 같은 근거 | LOG `native completion request failed` |
| `consume_location_model` 3037 | Go to 계열 결과 없음("No definition found") | Monaco `goToCommands.js` 114·209-212: `MessageController.showMessage`(커서 위 말풍선, NLS 미설정 영어). native에 같은 말풍선 위젯이 없음(`grep -rn "MessageController\|showMessage" native` 결과 없음, 11 문서 E표의 "읽기 전용 편집 시도 안내"와 같은 위젯) → 새 위젯은 범위 추가라 하지 않음(needsUserDecision) | LOG `native symbol location not found: <Kind>` |
| `consume_location_model` 3067 | 정의 위치에서 참조로 넘기는 요청 제출 실패 | Monaco 오류는 console | LOG `native symbol locations request failed` |
| `consume_location_model` 3080 | 같은 파일 위치로 이동 실패 | 로컬 커서 이동 | LOG `native symbol location navigation failed` |

### 3.3 `poll_lsp`

| 함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| CodeLensExecuted 3234 | code lens 명령 실행 실패 | commands lane 선례: 원본 Monaco `codelensController`가 `notificationService.error` → standalone `console.error` | LOG `native code lens command failed` |
| Completion 3326 | 완성 응답 반영 실패 | `onUnexpectedError` | LOG `native editor completion failed`(2879와 같은 문구) |
| Documentation 3356 | hover·signature 응답 반영 실패 | 같은 근거 | LOG `native editor documentation failed` |
| SymbolLocations 3385 | 위치 응답 반영 실패 | 같은 근거 | LOG `native symbol locations failed` |
| DocumentSymbols 3410 | 문서 기호 응답 반영 실패 | 같은 근거 | LOG `native document symbols failed` |
| Renamed 3509 | 파일 이름 바꾸기 뒤 mirror·소유 프로젝트·파일 재열기 경고 | 보내는 곳이 둘(8절 수정). workspace rename: `workspace_rename.rs` 390·412-414가 첫 경고를 `Err`로 바꿔 workspace edit 결과로 돌려줌 → rename/code action 호출자의 `editor.workspaceEditApplyFailed` toast 또는 서버 `applied:false`(원본 `src/shared/lib/lsp/workspace-edit-applier.ts` 22·72, `adapters/rename.ts` 35, `adapters/code-action.ts` 178). 탐색기 이동·이름 바꾸기: `explorer_move.rs` 214가 같은 `warnings`를 싣지만 `Err` 변환이 없음(232-233 `result?; Ok(())`). 원본 `src/entities/file/file.query.ts` 153 `followRenamedPathInTabs(..).catch(() => null)`가 후속 실패(`tab-path-change.ts` 213 `clearMirror`·217 `mirrorDirty`·269 `openFile`)를 화면 표시 없이 삼킴 | workspace rename: PROPAGATED. 탐색기 이동: LOG `native rename follow-up failed: <kind>`(8절 수정, 두 경로 모두 같은 줄에서 기록) |
| Renamed 3512 | 이름 바꾸기 문서 반영 실패 | 같은 `completion.send(result)`로 `workspace_rename::apply` 411 `result?` | PROPAGATED |
| ExplorerDeleted/ExplorerMoved 3630 | 탐색기 삭제·이동의 문서 반영 실패 | `explorer_delete.rs` 136-142 `result`, `explorer_move.rs` 356-362 `result?` → `ExplorerDeleteFinished` 등 → `domains/explorer_search.rs` 1129 `self.report(&error)` toast | PROPAGATED |
| Deleted 3676 | workspace edit 파일 삭제의 문서 반영 실패 | `workspace_delete.rs` 145-147·207 → workspace edit 결과 | PROPAGATED |
| WorkspaceEdit 3713 | 열린 문서 편집 적용 실패 | `completion.send(false)` → `lsp_workspace_worker.rs` 359-363이 일반 `Forbidden`으로 바꿔 돌려주므로 실패 종류는 여기서만 남음 | PROPAGATED + LOG `native workspace edit failed: <EditorError>` |
| Failed 3718 | LSP 세션 실패(서버 응답 전송 실패, 재초기화 소진, didSave 실패) | 원본 language client 전송 오류는 console, 서버 상태는 LSP 상태 표시(`publish_status`) | LOG `native language server failed` |

### 3.4 저장·디스크·준비

| 함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `save_untitled` 4721 | untitled 문서가 아직 적재되지 않음 | 원본 untitled 모델은 항상 적재됨(native 전용 가드) | LOG `native untitled document is not loaded` |
| `save_untitled` 4776 · `save_missing_draft` 4879 | 다른 이름으로 저장 대상이 열린 dirty 문서 | 원본 Save As 실패 표면은 `toast.error(describeIpcError(error))`(`src/widgets/editor-pane/untitled-pane.tsx` 127-137, `use-request-close-tab.tsx` 134·156). 이 거절은 native 전용 데이터 보호 가드지만 사용자 동작의 실패라 같은 표면 | TOAST `AppError::Forbidden(DIRTY_SAVE_DESTINATION_REFUSED)` |
| `save_untitled` 4782 · `save_missing_draft` 4885 | 저장 대상 경로가 UTF-8 아님 | 1/2 묶음 `shell.rs` UTF-8 가드와 같은 근거(원본 경로는 JS 문자열) | LOG `native (untitled )save destination is not UTF-8` |
| `choose_disk` 5062 | 충돌 배너 동작의 현재 문서 조회 실패 | 저장소 내부 | LOG `native disk choice snapshot failed` |
| `reconcile_editor_features` 5520·5529 | hover·완성 코드 블록 토큰 준비 실패 | 렌더 준비 내부 | LOG `native documentation code failed` / `native completion code failed` |

### 3.5 `AppSurfaces` 그리기(`problems_panel`·`tab_icon`·`show_document`)

| 함수(줄) | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `problems_panel` 5559 | Problems 패널 그리기 실패 | 렌더 내부 | LOG `native problems panel failed` |
| `tab_icon` 5711 | 탭 아이콘 그리기 실패 | 렌더 내부 | LOG `native tab icon failed` |
| `show_document` 5910 | 다음/이전 문제 이동 실패 | Monaco marker navigation은 로컬 | LOG `native problem navigation failed` |
| `show_document` 5942 | 강조 이동 명령 실패 | 로컬 | LOG `native document highlight command failed` |
| `show_document` 5996 | 색 hover 표시 실패 | 로컬 위젯 | LOG `native color hover failed` |
| `show_document` 6034 | peek·위치 명령 실패 | 로컬 | LOG `native symbol location command failed` |
| `show_document` 6145 | 찾기 위젯 명령 실패 | 정규식·시간 초과(`FindError::Pattern`)는 찾기 위젯이 `find.error`로 인라인 표시(`UI/editor-find-widget.rs` 860-884, 결정 2026-10-09 6번 영어 원문). 편집 오류(`FindError::Editor`)는 로컬 | Pattern: INLINE-KEEP, Editor: LOG `native find command failed` |
| `show_document` 6163 | 찾기 위젯 키맵 routing 실패 | 1/2 묶음 창 키맵 routing과 같은 근거 | LOG `native find keymap routing failed` |
| `show_document` 6198·6276 | 편집기 키맵 routing 실패(클로저가 `&mut *self.status` 대신 `&mut *self.failure_log`를 잡음) | 같은 근거 | LOG `native editor keymap routing failed` |
| `show_document` 6361 | 색 선택기 그리기 실패 | 로컬 위젯 | LOG `native color picker failed` |
| `show_document` 6406 | 링크 위치 이동 실패 | Monaco link opener 로컬 | LOG `native link reveal failed` |
| `show_document` 6435 | 접기 화살표 아이콘 실패 | 렌더 내부 | LOG `native fold control icon failed` |
| `show_document` 6480 | 편집기 그리기 출력 오류 | 렌더 내부 | LOG `native editor failed` |
| `show_document` 6495 | 편집기 탭 본문 전체 실패 | 렌더 내부 | LOG `native editor view failed` |

합계 56곳: LOG 50(3713은 PROPAGATED와 함께, 6145는 Pattern 분기만 INLINE-KEEP), TOAST 2(4776·4879), PROPAGATED 4(3509·3512·3630·3676). 남은 대입 0.

### 3.6 commands-ui-96 (e): 팔레트 Files 조회의 호스트 큐 가득 참

| 파일:함수 | 상황 | TS 대응 근거 | 처리 |
| --- | --- | --- | --- |
| `domains/commands.rs` `show_palette` 503-517 | Files 모드가 파일 목록을 host에 요청했는데 제출이 실패(큐 가득 참·host 닫힘) | 원본 팔레트 파일 목록은 `useQuery({...projectFilesQueryOptions(projectId)})`(`src/widgets/command-palette/command-palette.tsx` 126-133)이고 `isError`를 쓰지 않으며 전역 query onError도 없음 → 화면 표시 없이 빈 목록(`palette.noResults`, 같은 파일 322-330) | 변경 전: 공용 `submit`이 `report_once`로 원문 "native host command queue is full" toast. 변경 뒤: 새 `NativeApplication::submit_without_report`로 제출하고 실패하면 `FailureLog` `native palette file index failed: <kind>` + `palette_files.accept(Err)`(빈 목록, 대기 아님) |

사용자 명령 제출 실패(공용 `submit` → `report_once`)는 batch3 QA(`2026-10-06-native-batch3-toast-feedback.md` 80·137줄, 원본 `command-registry.ts` 106-114 `runCommandSafely` toast)의 결정이라 바꾸지 않았습니다. 바꾼 것은 원본이 `useQuery`인 배경 조회 한 곳뿐입니다.

## 4. 구현

### 4.1 변경 파일

- `native/taide-native-app/src/domains/editor.rs`: 3절 56곳 이전. `Reply::ObservedFile.path`(status 문구에만 쓰이던 필드)와 생성 쪽 `path.clone()` 삭제. `pub(crate) const DIRTY_SAVE_DESTINATION_REFUSED`(두 저장 함수가 같은 거절 문구를 쓰고 검사가 참조).
- `native/taide-native-app/src/application.rs`: `status` 필드·초기값, `show_window`의 `let mut status = self.status.take()`와 `self.status = status`, `AppSurfaces.status` 필드와 `status: &mut status`, `status_bar`의 `if let Some(status) = &self.status { ui.label(status); }` 삭제. `submit`의 host 제출 식을 `submit_without_report`로 빼서 `submit`과 팔레트 조회가 함께 씀.
- `native/taide-native-app/src/domains/commands.rs`: 3.6절. `AppError` import가 쓰이지 않게 되어 삭제(같은 파일에 선언된 `application-commands-tests.rs`는 `super::*`로 받던 `AppError`를 직접 import).
- 검사: 19개 파일의 `application.status` 정리(5.1), `application-failure-log-tests.rs`에 새 검사 2개, `application-missing-draft-tests.rs`에 거절 toast 단언 1개.

### 4.2 범위 밖 최소 수정

- `domains/commands.rs` `show_palette`의 파일 목록 제출: commands 영역 파일이지만 이번 묶음 지시의 16 문서 (e) 검사 대상 경로라 그 제출 한 곳만 바꿨습니다(widgets-3 lane이 고치는 팔레트 목록 그리기와 다른 줄).
- `application-commands-tests.rs`: 위 import 한 줄.
- `workspace_rename::Renamed.warnings`는 `pub` 구조체 필드이고 통합 검사(`tests/lsp-workspace-worker.rs` 213, `tests/explorer.rs` 2887, `tests/explorer-clipboard.rs` 112)가 읽으므로 남겼습니다. 8절 수정 뒤에는 편집기 `Reply::Renamed` 처리도 이 필드를 읽어 기록합니다.

## 5. 검증

### 5.1 검사 갱신(`application.status` 19개 파일 44줄)

| 종류 | 파일 | 처리 |
| --- | --- | --- |
| 실패 메시지 출력용 `status={:?}` | `app-menu`·`code-actions`·`colors`·`commands`(3곳)·`context-menu`·`editor-boundary`(2곳)·`file-drop`(3곳)·`inlay-hints`·`json`(2곳)·`notifications`·`sticky-definition`·`terminal-agent`(4곳)·`window-state`·`startup`(4곳) | 15 문서 (d) 4번대로 자리표시자와 인자 삭제 |
| `assert!(application.status.is_none())` | `typescript`(8곳)·`html`(1)·`css`(2) | `assert!(application.failure_log.logged.is_empty())`. 이전 단언은 "그 검사 동안 오류 문구가 한 번도 대입되지 않음"이었고 `status`는 제품 코드에서 비우는 곳이 없었으므로, 같은 자리들이 이제 기록하는 `FailureLog`가 비었는지가 같은 강도의 단언입니다(TOAST·PROPAGATED로 바뀐 자리는 기록하지 않아 더 약해지지 않음) |
| `startup_tests` rename 성공 구간(815·864) | `application.status = None` → `application.failure_log.logged.clear()`, `status.is_none()` → `failure_log.logged.is_empty()` | 같은 강도 |
| `startup_tests` "rename-error-presented"(750) | 1/2 묶음이 넣은 `assert_ne!(status, toast 문구)` 삭제 | error toast 단언은 그대로 |
| `explorer_views_tests` 394-401 | 설정 배너 실패가 status 라벨에 남지 않는다는 단언 삭제 | 라벨이 없어졌고 원본 표면인 배너 2개·재시도 버튼 단언이 같은 검사에 있음 |
| `failure_log_tests`(1/2 묶음) 3곳 | `status` 단언 삭제 | 기록·toast 수 단언은 그대로 |
| `missing_draft_tests::실제_초안_저장_오류는_목적지와_최신_mirror를_보호하고_새_초안을_다시_표시한다` | 첫 반복("dirty": 열린 dirty 문서를 저장 대상으로 고름) 뒤 `DIRTY_SAVE_DESTINATION_REFUSED` error toast 단언 추가 | 3.4절 TOAST 분류의 실제 App 확인 |

### 5.2 새 검사(`application-failure-log-tests.rs`, 모듈 `application::domains::settings::failure_log_tests`)

| 검사 | 확인 내용 | 경로 |
| --- | --- | --- |
| `실제_app_호스트_실패_응답은_오류_toast로_보이고_실패_기록을_남기지_않는다` | 없는 프로젝트로 `editor::Command::NewUntitled`를 실제 host에 제출 → `HostReply::Failed` → error toast 1개 증가, `FailureLog` 변화 없음 | 실제 App `submit` → host worker → `poll` → `report` |
| `실제_app_호스트_큐가_가득_차면_팔레트_파일_조회_실패는_화면_문구없이_기록만_남긴다` | 프로젝트를 연 App의 `bridge`를 worker가 돌지 않는 current-thread runtime 위 `HostBridge`(`connect_with_clipboard_ports`, 가짜 clipboard)로 바꾸고 `HOST_COMMAND_CAPACITY`(64)개를 채워 65번째가 실패함을 확인 → 팔레트 Files 모드 → toast 수 불변, 파일 목록 대기·갱신 아님, `native palette file index failed: Internal` 기록. 끝에 원래 bridge를 돌려놓고 멈춘 runtime을 버림 | 실제 App `logic`·`ui` → `show_commands_overlays` → `show_palette` |

순서: 팔레트 검사는 `commands.rs`를 바꾸기 전에 먼저 실행해 실패를 확인했습니다(`left: 1 right: 0`, toast 제목 `["native host command queue is full"]`). 그 뒤 3.6절 구현으로 통과했습니다. 호스트 실패 검사는 이미 원본 표면(toast)인 경로의 대표 확인이라 처음부터 통과했습니다. `missing_draft` 거절 toast 단언과 `status` 정리 단언은 구현과 같은 단계에서 넣었습니다(구현 전 코드는 `status`에만 문구를 남겨 새 단언이 실패하는 구조).

대표 경로 3건(15 문서 (e)): 호스트 실패 → toast(위 새 검사), 설정 저장 실패 → `settings.saveFailed` toast(`search_panel_tests::실제_app_검색_이력_저장이_실패하면_설정_저장_실패_toast를_띄우고_대기_목록을_비운다`, 5.3 C), 터미널 오류 → 분류 결과 LOG(1/2 묶음 `failure_log_tests::실제_app_터미널_글꼴_적재_실패는_상태줄_없이_한_번만_기록한다`).

실제 앱 경로: `main.rs` → `NativeApplication::new` → `eframe::App::logic`/`ui` → `background_tick`·`poll`·`show_window`에서 각 영역 `apply_editor_reply`·`apply_editor_intent`·`poll_lsp`·`reconcile_lsp`·`dispatch_completion`과 `AppSurfaces::show_document`·`problems_panel`·`tab_icon`이 `failure_log.warn`/`report`에 닿습니다. 검사는 같은 `NativeApplication`을 kittest 문맥으로 구동합니다.

### 5.3 실행한 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/status-strings`, `--manifest-path native/taide-native-app/Cargo.toml`입니다. 넓은 실행에는 휴지통 검사 3개 `--skip`을 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --lib` | 처음 2건 오류(`FindError`에 `kind()` 없음, `ObservedFile.path` 미사용 경고) → 3.5 6145 분기와 4.1 필드 삭제로 고친 뒤 통과(기존 경고만) |
| `cargo check --quiet --all-targets` | 통과. 경고는 기존 것뿐(vendor deprecated, `editor-code-actions.rs` `is_applying`, `zen.rs` mut, `fixture_with_emmet_peek`) |
| `cargo test --quiet --lib -- failure_log_tests --test-threads=2`(`commands.rs` 변경 전) | 5 통과 1 실패(팔레트 검사, toast `["native host command queue is full"]`) |
| 같은 명령(`commands.rs` 변경 뒤) | 처음 `application-commands-tests.rs`가 `AppError`를 찾지 못해 컴파일 실패 → import 추가 뒤 6 통과 |
| `cargo fmt -- --check` | 처음 이 묶음 줄 6곳 차이 → `cargo fmt` 적용, 바뀐 파일은 이 묶음 파일(`application-failure-log-tests.rs`, `domains/editor.rs`)뿐 → 다시 `--check` 통과 |
| A: `cargo test --quiet --lib -- application::json_tests application::code_actions_tests application::inlay_hints_tests application::context_menu_tests application::sticky_definition_tests application::missing_draft_tests application::domains::editor::colors_tests application::domains::editor::editor_boundary_tests --test-threads=2 --skip <휴지통 3개>`(`json_tests` 안의 `css_tests`·`html_tests` 포함) | 80 통과, 0 실패(30.7초) |
| B: `cargo test --quiet --lib -- application::domains::editor::typescript_tests --test-threads=2` | 14 통과, 0 실패(13.4초) |
| C: `cargo test --quiet --lib -- application::domains::git application::domains::shell application::domains::terminal_agent application::domains::preview application::domains::commands application::auxiliary_window_tests application::terminal_agent_tests application::project_rail_tests application::window_state_tests application::app_menu_tests application::file_drop_tests application::error_boundary_tests application::shell_dialogs_tests application::explorer_views_tests application::exit_tests application::startup_tests application::preview_tests application::search_panel_tests explorer_search_tests string_audit failure_log_tests --test-threads=2 --skip <휴지통 3개>` | 196 통과, 0 실패(52.0초). `--list`로 `string_audit_tests` 2개와 `search_panel_tests::실제_app_검색_이력_저장이_실패하면_설정_저장_실패_toast를_띄우고_대기_목록을_비운다`가 이 필터 안임을 확인 |
| `grep -n -e "status = Some(" -e "status =$" -e "self\.status" -e "\*status" native/taide-native-app/src/domains/editor.rs` | 0줄 |
| `grep -rn -e "application\.status" -e "app\.status\b" -e "\bstatus: &mut" native/taide-native-app/src native/taide-native-app/tests` | 0줄 |

시간 초과로 실패한 검사는 없었습니다. 필터 없는 앱 lib 전체와 통합 검사(`tests/*.rs`, `explorer-delete.rs` 제외)는 메인 병합 게이트에서 실행합니다. `tests/disk.rs`는 `Reply::ObservedFile { result, .. }`로 `..`을 쓰므로 `path` 삭제의 영향이 없고 `--all-targets` 컴파일로 확인했습니다.

## 6. 남은 범위와 위험

1. 원본 표면과 남은 차이(편집기 영역 동작 변경이 필요해 이 lane에서 하지 않음):
    - Go to 계열 결과 없음(3037): 원본은 Monaco `MessageController` 말풍선(커서 위, 영어). native에 같은 위젯이 없어 지금은 화면 표시 없이 기록만 남습니다(이전에는 원본에 없는 상태 표시줄 영어 문구). 11 문서 3절 E표의 "읽기 전용 편집 시도 안내"(같은 `MessageController`)와 함께 편집기 영역 새 행으로 다룰지 메인 결정이 필요합니다.
    - 외부 변경 관찰 실패(1004): 원본은 파일 query 재조회 실패가 편집기 자리 인라인 오류(`editor-pane.tsx` 365-371, mirror가 있으면 원본 삭제 초안 화면)입니다. native는 관찰 실패 뒤에도 마지막 내용을 계속 보여 주고 NotFound면 자동 저장만 끕니다. 인라인으로 바꾸려면 `failed` 맵 진입·회복(다음 관찰 성공 시 제거)과 LSP 동기화 제외가 함께 바뀌므로 편집기 영역 후속으로 남깁니다.
2. 앱 lib 필터 없는 전체 실행(15 문서 (e) 마지막 줄)은 lane 규칙대로 메인 병합 게이트에서 합니다. 이 묶음은 바꾼 검사 파일과 status에 기대던 모듈만 필터로 실행했습니다(5.3).
3. `FailureLog`는 1/2 묶음 설계대로 같은 문구를 회복 뒤에도 다시 기록하지 않습니다(같은 단계·같은 종류의 재발은 첫 기록 이후 로그에 남지 않음).
4. 팔레트 큐 가득 참 검사는 worker를 돌리지 않는 runtime에 붙인 별도 `HostBridge`로 큐를 채웁니다. 실제 worker를 멈추는 방법(FIFO 열기 등)은 macOS에서 `rustix::fs::mkfifoat`이 없고 새 의존이 필요해 쓰지 않았습니다. 앱이 쓰는 `HostBridge::submit`의 `TrySendError::Full` 분기와 `show_palette` 경로는 같으므로 검사 대상 동작은 같습니다.
5. 실제 로그 출력(stderr 로거)은 검사하지 않고 기록 집합만 단언합니다(1/2 묶음과 같음).
6. UI crate·taide-model을 바꾸지 않아 remote-web Wasm 확인과 UI `snippet_` 검사는 해당 없음. 위젯 리터럴은 새로 넣지 않았습니다(`string_audit` 통과). 다만 8.3절대로 저장 대상 dirty 거절(3.4절 TOAST 2곳)은 영어 원문을 error toast로 보이는 새 사용자 표면입니다.

## 7. 판정

- 8절 수정에서 settings-78을 partial로 낮췄습니다. 아래 두 줄은 수정 전 판정입니다.
- settings-78: complete. (f)의 세 조건 중 `status` 필드·라벨 제거(1절)와 분류 표(3절, 1/2 묶음 3절과 합쳐 105곳)를 마쳤고, (e)의 grep·대표 경로 3건·status에 기대던 영역 검사(5.3 A·B·C 290개)가 통과했습니다. (e) 마지막 줄의 앱 lib 필터 없는 실행은 lane 규칙상 병합 게이트 몫이라 실행하지 않았습니다. 6절 1번의 두 차이는 원본 표면 위젯·편집기 상태 전이가 없는 편집기 영역 기능이라 이 행의 status 제거와 분리해 남겼습니다.
- commands-ui-96: complete. (f) "감사 검사 통과 + status 대입 0건"을 만족하고, (e)의 호스트 큐 가득 참 팔레트 Files App 검사가 통과합니다(변경 전 실패 확인).

## 8. 수정 (status-strings lane 리뷰 반영, 2026-12-01)

### 8.1 차단 1건: 탐색기 이동의 `Reply::Renamed.warnings`가 어떤 표면에도 가지 않음

- 확인: 리뷰가 맞습니다. `domains/editor.rs` `poll_lsp`의 `Reply::Renamed` 처리(3498)는 이 lane 2/2 묶음에서 `if let Some(error) = event.warnings.first() { self.status = .. }`를 지운 뒤 `warnings`를 읽지 않았습니다. 보내는 곳은 둘입니다.
    - `workspace_rename.rs` 393: 390에서 첫 경고를 문자열로 잡아 두고 412-414에서 `Err(AppError::Internal(..))`로 호출자에게 돌려줍니다 → PROPAGATED(3.3절 근거 그대로).
    - `explorer_move.rs` 214(`move_selected`, 탐색기 이름 바꾸기·같은 프로젝트 이동·잘라내기 붙여넣기 공통): 같은 `warnings`(138-167 mirror `mirror_dirty`·`clear_mirror` 실패, 181-187 소유 프로젝트 해석 실패, 188-193 `open_file` 실패)를 싣지만 `Err` 변환이 없고 끝이 `result?; Ok(())`(232-233)라 호출자에게 가지 않습니다. 그래서 toast도 기록도 없이 사라졌습니다.
- 원본 표면: 탐색기 이름 바꾸기 `useRenameEntry`(`src/entities/file/file.query.ts` 145-161)의 `onSuccess`가 `followRenamedPathInTabs(..).catch(() => null)`(153)로 후속 실패를 화면 표시 없이 삼킵니다. 후속 단계는 `src/entities/layout/tab-path-change.ts` `migrateMirror` 213(`clearMirror(..).catch(() => undefined)`)·217(`mirrorDirty`, 실패하면 위 `.catch`까지 전파)과 `migrateRenamedFileTabPath` 269(`openFile(..).catch(() => null)`)입니다. TS 화면 대응이 없으므로 lane 규칙대로 LOG입니다.
- 재현 검사(먼저 작성): `application-failure-log-tests.rs` `실제_app_탐색기_이동의_mirror_정리_실패는_toast없이_종류만_한_번_기록한다`(323). 프로젝트 `alpha/src/a.txt`를 파일 탭으로 둔 상태에서, 시작 전에 그 파일의 mirror를 `taide_file::service::mirror_dirty`로 한 번 만들어 경로를 알아낸 뒤 같은 이름의 디렉터리로 바꿉니다(`list_mirrors`·`prune_mirrors`는 디렉터리를 건너뛰므로 시작과 이동 준비는 정상이고, 이동 뒤 `clear_mirror`의 `remove_file`만 실패합니다). 실제 App `rename_entry`(`domains/explorer_search.rs` 1506) → LSP worker `Command::ExplorerRename` → `explorer::rename_entry` → `explorer_move::move_selected` → `Reply::Renamed` → `poll_lsp` 경로로 `alpha/dest/a.txt`로 옮기고, 탭이 새 경로를 따라간 뒤 몇 프레임 더 돌려 파일 이동, `native rename follow-up failed:` 기록 정확히 1개, error toast 수 불변을 단언합니다. 수정 전 실행: 이동과 탭 추종은 성공하고 기록 단언이 `left: 0 right: 1`(기록 집합 `{}`)로 실패했습니다.
- 수정: `Reply::Renamed` 처리에서 `commit_documents` 바로 뒤에 `for warning in &event.warnings { self.failure_log.warn(format!("native rename follow-up failed: {:?}", warning.kind())) }`(3513-3518). 문구에는 `AppErrorKind`만 들어가 경로·본문이 없습니다. 파일 시스템 이동은 이미 끝났으므로 `commit_documents` 결과와 무관하게 기록합니다. workspace rename 경로에서는 같은 경고가 `Err`로도 돌아가 toast와 기록이 함께 남지만, 기록은 화면에 보이지 않고 같은 문구는 한 번만 남으므로 그대로 두었습니다(경로 구분 필드를 `Renamed`에 새로 더하지 않음).
- 3.3절 Renamed 행을 "workspace rename은 PROPAGATED, 탐색기 이동 경고는 LOG"로 바로잡았습니다. 3.5절 합계 문장은 수정 전 값입니다. 수정 뒤 3509는 PROPAGATED와 LOG가 함께이며(3713과 같은 형태), 대입 수 56·남은 대입 0은 그대로입니다.

### 8.2 과대 판정 조정

- settings-78: complete → partial. 15 문서 (f)는 "status 필드·라벨 제거, 분류 표 QA 기록, 위 검사 통과"이고 "위 검사"에는 (e) 마지막 줄의 앱 lib 필터 없는 실행이 들어갑니다. lane 규칙상 그 실행은 메인 병합 게이트 몫이라 이 lane에서는 확인하지 못했습니다. 또 6절 1번의 원본 표면 차이 2개(Go to 결과 없음의 Monaco `MessageController` 말풍선, 외부 변경 관찰 실패의 편집기 자리 인라인 오류)는 메인 결정이 필요합니다. 남은 것: 병합 게이트의 앱 lib 필터 없는 실행과 통합 검사, 6절 1번 두 차이의 메인 결정, 15 문서 (d) 5번(바뀐 표면을 다른 영역 행 비고에 기록).
- commands-ui-96: complete 유지. 16 문서 (f)는 "감사 검사 통과 + status 대입 0건"뿐이고 둘 다 확인했습니다(`string_audit` 통과, (e) 호스트 큐 가득 참 App 검사는 변경 전 실패 확인 뒤 통과). 병합 게이트 전체 실행은 모든 lane 결과에 공통인 조건이라 이 행만 낮추지 않았습니다. 6절 6번의 "화면 문구를 새로 넣지 않았다"는 아래 8.3절대로 고쳤습니다.

### 8.3 비차단 항목 확인

| 리뷰 항목 | 확인 | 처리 |
| --- | --- | --- |
| `native editor completion failed`·`native editor documentation failed`·`native symbol locations failed`·`native document symbols failed`의 `{error:?}` 타입 | 네 `accept`(`editor-completion.rs` 309, `editor-documentation.rs` 473, `editor-locations.rs` 919, `editor-symbols.rs` 193)의 오류 타입은 모두 `taide_lsp::native::Failure`(`crates/taide-lsp/src/native.rs` 37-58). 필드 없는 변형 20개와 `ServerError(i64)`(LSP 오류 코드)뿐이라 경로·본문·문자열이 들어가지 않습니다 | 변경 없음 |
| 종류만 남기는 문구가 서로 다른 `Internal` 실패를 합침, `finish_explorer`의 고정 문구 | lane 지시(오류 종류만)와 같고 진단력이 낮다는 지적은 맞습니다. `finish_explorer` 문구는 1/2 묶음 QA가 적은 대로 widgets-3 병합 뒤 그 줄을 `error.kind()`로 바꿀 수 있습니다 | 변경 없음, 남은 것 |
| Go to 결과 없음이 화면 표시 없이 기록만 됨 | 6절 1번과 같습니다. 원본 위젯이 native에 없어 메인 결정 대기입니다 | settings-78 partial 사유에 포함 |
| `editor-find.rs` 471 `all_matches`의 한도 초과 재조회 시간 초과가 `self.error`에 저장되지 않음 | 맞습니다. `all_matches`(449-475)는 `&self`라 465-473의 두 번째 조회 오류·시간 초과를 위젯 상태에 남기지 못하고 `FindError::Pattern`으로만 돌려주며, 앱의 `Err(FindError::Pattern(_)) => {}`(6198)가 이를 버립니다. 이전에는 상태 표시줄 문구가 있었습니다. 원본 Monaco 찾기에는 시간 제한이 없어 TS 대응이 없는 native 전용 실패입니다 | 바꾸지 않음. 고치려면 UI crate `editor-find.rs`(이 lane 소유 밖, 찾기 위젯)의 상태 저장을 바꾸거나, 앱에서 Pattern 분기를 기록하면 인라인으로 이미 보이는 정규식 오류까지 함께 기록되고 문구에 사용자 패턴이 섞일 수 있습니다. 남은 것으로 둡니다 |
| `save_untitled`·`save_missing_draft`의 dirty 대상 거절 toast | 사용자 동작 실패이고 원본 Save As 실패 표면이 `toast.error(describeIpcError(error))`라는 3.4절 근거 그대로입니다. 16 문서 commands-ui-96 (b)대로 원본 `describeIpcError`도 Localized가 아닌 백엔드 오류는 영어 원문을 보이므로 `describe_error`(`UI/toast.rs` 1606-1626)의 원문 표시는 같은 규칙입니다. 다만 상태 표시줄에만 있던 영어 문구가 error toast로 새로 보이게 된 것은 사실이라 6절 6번 서술을 고쳤습니다 | 서술 수정 |
| `status.is_none()` → `failure_log.logged.is_empty()`의 "같은 강도" | LOG로 옮긴 지점에 대해서만 같은 강도입니다. TOAST·PROPAGATED로 옮긴 지점의 실패는 이 단언이 잡지 않으며, 그 지점은 toast 단언(missing_draft·startup·failure_log 검사)이 따로 맡습니다. 5.1절 표의 "더 약해지지 않음"은 이 범위로 읽어야 합니다 | 서술 정정 |
| 시간 초과 진단 출력에서 `status={:?}`를 지우고 `failure_log.logged`를 넣지 않음 | 15 문서 (d) 4번이 "출력용 `application.status`는 지우고"라고 정했고 widgets-3 lane이 같은 검사 파일들을 고치므로 진단 인자를 새로 더하지 않았습니다 | 변경 없음 |
| `failure_log_tests`의 트리 다음 페이지 실패 검사가 도달 불가 경로 | 맞습니다. 앱이 `TreeRows`를 보내는 곳은 `domains/explorer_search.rs` 1295-1298 한 곳이고 `offset: 0`입니다. 1/2 묶음이 `Reply::Tree` 처리의 분류를 직접 확인하려고 넣은 검사이며 사용자 동작 변화는 없습니다 | 변경 없음 |
| `Renamed.warnings`가 소비처 없음 | 8.1 수정으로 편집기 처리가 읽습니다 | 해소 |
| 15 문서 (d) 5번 다른 영역 행 비고 기록 | lane 지시(이번 묶음 ID 행만 갱신) 때문에 하지 않았습니다 | 메인 병합 게이트 몫, settings-78 남은 것 |
| 기능표 두 행의 낡은 "남은 것" 문장 | settings-78·commands-ui-96 행의 이전 단계 "남은 …" 문장을 "당시 남은 …(해소)"로 고쳤습니다 | 수정 |

### 8.4 실행한 명령과 결과

모든 cargo 명령은 `--manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/status-strings`입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --lib -- failure_log_tests::실제_app_탐색기_이동의 --test-threads=2`(수정 전) | 1 실패: `assertion left == right failed: {}` `left: 0 right: 1`(이동·탭 추종은 성공, 기록 없음) |
| `cargo test --quiet --lib -- failure_log_tests --test-threads=2`(수정 뒤) | 7 통과, 0 실패(0.72초) |
| `cargo test --quiet --lib -- application::startup_tests application::domains::editor::typescript_tests application::json_tests application::missing_draft_tests explorer_search_tests application::explorer_views_tests failure_log_tests string_audit --test-threads=2 --skip <휴지통 3개>` | 76 통과, 0 실패(29.3초). `failure_log.logged.is_empty()`를 단언하는 rename·workspace edit 검사(`startup_tests`, `typescript_tests`, `json_tests` 안 `css_tests`·`html_tests`)와 탐색기·초안 검사를 포함 |
| `cargo fmt -- --check` | 처음 새 검사의 `step_until` 호출 1곳 차이 → 같은 모양으로 고친 뒤 통과 |
| `cargo check --quiet --all-targets` | 통과. 경고는 기존 것뿐(vendor deprecated, `editor-code-actions.rs` `is_applying`, `zen.rs` mut, `fixture_with_emmet_peek`) |

시간 초과로 실패한 검사는 없었습니다. 통합 검사(`tests/explorer.rs`·`tests/explorer-clipboard.rs`·`tests/lsp-workspace-worker.rs`)는 `Renamed`를 앱 처리 없이 직접 받으므로 이번 수정의 영향이 없고 `--all-targets` 컴파일로만 확인했습니다. 실행은 병합 게이트 몫입니다.
