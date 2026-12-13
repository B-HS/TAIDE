# rw-fix-editor core 묶음 QA (원격 편집기 기본: untitled, 저장, dirty, view state, 접기, 토큰, 죽은 분기)

> 대상: `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-editor-core.md`의 finding 18건. 작업 위치는 worktree `TAIDE-lanes/rw-fix-editor`(브랜치 `lane/rw-fix-editor`)이고, 시작할 때 앞 묶음(lsp, ai)의 미커밋 변경이 있어 그대로 두고 이어서 작업했습니다. 경로는 따로 적지 않으면 `native/taide-remote-web/` 기준입니다. 메인 채택 결정 1~4(원본 원격 저장 경로, 데스크톱·Monaco와 서로 읽는 view state, `cfg(any())` 삭제, wasm32 찾기 시계 주입)를 따랐습니다.

## 1. finding별 판정

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| editor-core-1 | fixed | `src/mirrors.rs`(`response`가 untitled 목록 응답도 받음, `untitled_response`는 비공개, `refresh_all`이 untitled 목록도 다시 읽음), `src/files.rs`(`open_untitled`: 이미 열린 untitled 탭은 목록을 기다리지 않음), `src/browser-editor.rs`(`show_tab` Untitled가 `open_untitled` 사용) | `tests/untitled-d2.rs` `poll이_보낸_untitled_목록_읽기의_서버_응답은_mirror_response가_받아_초안을_연다`, `다시_연결하거나_rescan이_오면_untitled_목록을_다시_읽고_열린_탭은_계속_그린다`, 바꾼 `untitled_미러_읽기와_쓰기는_명령_인자와_목록을_보존한다` |
| editor-core-2 | partial | `src/files.rs`(`FileSurface.save_cleanup`, `FileSurfaceOutput.save`: Cmd+S면 `prepare_save_after_format`), `src/browser-editor.rs`(`send_save`: `file_save` 전송·`save_sent`/`save_failed`, 읽기 전용은 `editor.readOnlySaveBlocked` toast, 저장 실패는 `save_failure_error` toast) | `cmd_s는_서버_dto로_읽히는_file_save를_준비하고_응답으로_dirty를_푼다`, `읽기_전용_파일의_cmd_s는_저장하지_않고_읽기_전용_오류를_돌려준다`. 남은 것: 닫기 대화상자의 Save(`src/remote-domains/shell.rs` 666-674, 셸 영역) |
| editor-core-3 | fixed | `src/files.rs`(`bound_tabs`에 untitled 탭 포함, `open_untitled`가 미러 초안 복원 시 `dirty.observe(tab, true)`) | `untitled_탭의_dirty는_poll의_retain에서_지워지지_않고_layout_set_dirty로_나간다` |
| editor-core-4 | fixed | `src/files.rs`(`adopt_moved_view`: 같은 탭의 다른 pane view에서 선택·스크롤·접기·수동 접기·view state 기준값을 옮기고 옛 view를 뗌), `src/browser-editor.rs`(File·Untitled 바인딩 직후 호출) | `파일_탭을_다른_pane으로_옮기면_커서와_스크롤을_새_view로_옮기고_옛_view를_뗀다`, `untitled_탭을_다른_pane으로_옮기면_커서와_스크롤을_새_view로_옮기고_옛_view를_뗀다` |
| editor-core-5 | partial(리뷰 반영으로 fixed에서 낮춤, 11절) | `src/files.rs`(`firstPosition`·`firstPositionDeltaTop`→`request_scroll_restore`, `contributionsState` 접기 복원·저장, 저장 시 받은 값의 모르는 키와 contribution을 데스크톱 `apply_to`처럼 병합), `native/taide-native-ui/src/view-state-folding.rs`(새 공용 모듈, 데스크톱 접기 codec을 옮김), `native/taide-native-app/src/editor-view-state-folding.rs`(공용 모듈 재노출) | `데스크톱이_쓴_view_state의_접기_선택_스크롤을_읽고_다시_쓰면_데스크톱_출력과_같다`, `모나코의_firstposition_기준_위치는_스크롤_복원으로_넘기고_다시_쓸_때_다른_contribution을_보존한다`. 남은 것: 원격이 쓰는 `viewState`에 `firstPosition` 기준 위치가 없어, 첫 표시 프레임의 전송이 데스크톱·Monaco가 쓴 기준 위치를 `scrollTopWithoutViewZones` 픽셀 값으로 바꿈(finding 두 번째 증상) |
| editor-core-6 | partial(리뷰 반영으로 fixed에서 낮춤, 11절) | `native/taide-native-ui/src/presentation.rs`(`apply_document_tier`), `native/taide-native-ui/src/editor_surface.rs`(`TokenizedProviders.fold_controls` 전달), `src/files.rs`(`FileSurface.fold_controls`), `src/browser-editor.rs`(파일·untitled·앱 파일 탭에 tier 적용과 chevron painter) | UI `tests/editor_surface.rs` `문서_크기_등급은_원격_편집기의_접기와_괄호_색을_데스크톱처럼_켜고_끈다`, `tests/untitled-d2.rs` `원격_파일_탭은_보통_크기_문서에서_접기를_켜고_접힌_줄의_chevron을_그린다`. 남은 것: 접기 명령(`Intent::FoldDocument`는 `src/remote-domains/editor.rs` `apply_intent`에서 no-op, 원격 show는 `fold_commands: &[]`) |
| editor-core-7 | fixed | `src/remote-domains/editor.rs`(`HighlightedDocument`가 토크나이저·`DocumentTokens`를 보관하고 `follow`가 `changes_since`로 바뀐 줄만 다시 토큰화), `src/files.rs`(토큰 closure가 입력 처리 뒤 `follow`), `src/browser-editor.rs`(`ensure_tokens`가 같은 문서·언어·테마면 `follow`) | `tests/syntax-d3.rs` `편집한_프레임의_토큰은_같은_프레임에서_새_revision을_따라간다`, `편집_추적은_토크나이저를_다시_만들지_않고_바뀐_줄만_다시_토큰화한다` |
| editor-core-8 | fixed(리뷰 차단 2건과 새로 찾은 결함 1건을 고친 뒤, 11절) | `src/files.rs`(`stale_keys`는 `mark_layout_tab`으로 표시한 레이아웃 탭 바인딩만, `discard_closed`·`discard_closed_untitled`는 닫힌 탭의 미저장 문서를 버림), `src/mirror-writes.rs`(`release_closed_untitled`: 그 탭의 미러 쓰기만 당기고 전송 중이면 다시 보내지 않음, 쓰기가 끝난 뒤 문서를 버림), `src/browser-editor.rs`(`show_tab`이 바인딩 뒤 `mark_layout_tab`, `reconcile_closed_tabs`가 파일은 `detach_file(.., FileViews::discard_closed)`, untitled는 `release_closed_untitled`) | `닫힌_탭의_파일과_untitled_바인딩을_찾아_문서를_놓는다`, `레이아웃_탭으로_묶지_않은_바인딩과_옮겨_떼어낸_view는_닫힌_탭_정리에서_빠진다`, `닫힌_untitled_탭은_응답_전_반복_poll에서_자기_미러_쓰기를_한_번만_보내고_응답_뒤_문서를_놓는다`. 남은 것: `BrowserEditor` 접착 줄(레이아웃 탭 집합 계산, 위 함수 호출)은 wasm check만 |
| editor-core-9 | fixed | `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d1.md`·`-d2.md`·`-d3.md` 정정 줄, 기능표 remote-editor-1~3 | 문서 수정(6절) |
| editor-core-10 | fixed | `tests/untitled-d2.rs`(실제 `Client` seq·서버 `UntitledMirrorEntry` 직렬화 응답을 poll이 부르는 `MirrorState::response`로 흘림, `show_tab`이 부르는 `open_untitled`, poll의 `retain(bound_tabs)`, `flush_untitled_writes`가 부르는 `prepare_ready_untitled`) | 1행·3행 검사, `untitled_쓰기_디바운스는_마지막_편집의_내용을_한_번만_준비한다` |
| editor-core-11 | refuted | 없음(검사만 추가) | `untitled를_undo로_비워도_requires_save가_남아_빈_내용을_미러에_쓴다` |
| editor-core-12 | fixed | `src/mirror-writes.rs`(`retry`가 untitled 실패를 지우고 미저장 revision이면 바로 기한) | `재시도는_연결_종료로_실패한_untitled_미러_쓰기를_다시_준비한다` |
| editor-core-13 | fixed | `native/taide-native-ui/src/editor_surface.rs` 41곳, `native/taide-native-ui/src/editor-geometry.rs` 3곳의 `cfg(any())` 분기 삭제 | UI 전체 검사, remote-web wasm check |
| clippy-native-1 | fixed | editor-core-13과 같은 수정 | 같음 |
| moved-code-7 | fixed | editor-core-13과 같은 수정(실제 수는 44곳) | 같음 |
| test-quality-5 | fixed | editor-core-13과 같은 수정 | 같음 |
| moved-code-8 | fixed | `native/taide-native-editor/src/find.rs`·`find-replacement.rs`(시계를 받지 않는 `find_matches`·`find_next`·`find_previous`·`replacement_edits`와 `default_clock`을 wasm32에서 컴파일하지 않음) | `native/taide-native-editor/tests/find.rs` `주입한_시계가_제한_시간을_넘기면_찾기와_바꾸기는_중간에_멈춘다`(주입 경로), remote-web wasm check |
| test-quality-12 | fixed | `tests/untitled-d2.rs`(두 번 편집해 마지막 revision만, 준비 뒤 다시 준비되지 않음, 서버 DTO로 읽힘, `let _ = InvokeError::Closed`와 import 삭제) | `untitled_쓰기_디바운스는_마지막_편집의_내용을_한_번만_준비한다` |

editor-core-11 반증 근거: 원격 `EditorStore`는 편집(`native/taide-native-editor/src/store.rs` 1806행)과 undo/redo(같은 파일 1900행) 때마다 `requires_save = true`로 두고, `dirty = requires_save || rope != baseline`(171행)입니다. untitled 문서의 `requires_save`를 되돌리는 경로는 저장·변환(723·949·1087행)뿐이라 미러 쓰기 대상이 된(편집된) untitled 문서의 `snapshot.dirty`는 false가 되지 않습니다. 따라서 `flush_untitled_writes`의 깨끗한 문서 건너뛰기는 실제 경로에서 일어나지 않고, undo로 비운 문서도 빈 내용을 씁니다(검사로 확인). 동작을 바꾸지 않았습니다.

## 2. 원본·데스크톱 근거

| 동작 | 근거 |
| --- | --- |
| untitled 미러 목록은 프로젝트 query로 읽고, rescan은 `FILE.ALL`로 다시 읽음 | `src/widgets/editor-pane/untitled-pane.tsx` 54행, `src/app/providers/ipc-sync-provider.tsx` 252-255·266-270행 |
| untitled 변경은 처음 한 번 `setTabDirty(true)`, 미러 복원도 dirty로 표시, 복원은 마운트당 한 번 | `untitled-pane.tsx` 95-98, 154-161, 168-174행 |
| untitled는 변경마다 debounce 뒤 내용과 관계없이 미러 쓰기, 언마운트·blur에 남은 쓰기 flush | `untitled-pane.tsx` 91-110, 176-191행 |
| 파일 저장: 읽기 전용이면 `editor.readOnlySaveBlocked` toast, 정리(공백·마지막 줄바꿈, editorconfig 우선) 뒤 `file_save { path, content }`, 실패는 `describeIpcError` toast | `src/widgets/editor-pane/use-editor-file-persistence.ts` 361-470행, 서버 `native/taide-native-app/src/remote-files.rs` 81-83행·`crates/taide-runtime/src/file_actions.rs` 73행 |
| view state는 탭당 한 번 복원, 언마운트·탭 전환·종료 때 저장 | `src/widgets/editor-pane/use-editor-view-state.ts` 125-167행 |
| 데스크톱 view state: `firstPosition`이 있으면 `request_scroll_restore`, `contributionsState`의 접기 복원·저장, 저장은 받은 값에 최상위 키를 덮고 contribution은 id별로 병합 | `native/taide-native-app/src/editor-view-state.rs` 145-213, 339-351, 391-477행, `editor-view-state-folding.rs`(이번에 UI로 옮김), 형식 근거 `docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md` 2·4절 |
| 접기·괄호 색은 큰 파일에서 끔 | `src/features/editor/code-editor.tsx` 271행, 데스크톱 `domains/editor.rs` 6939-6942행 |
| 접기 chevron은 `Glyph::ChevronRight`를 `FoldControl.rect`에 회전해 그림 | 데스크톱 `domains/editor.rs` 7302-7313행(`problems_icons`는 `taide_native_ui::icons::glyphs` 재노출) |
| 탭 이동·분할은 같은 탭 id를 다른 leaf로 옮김(한 탭은 한 pane에만 있음) | `crates/taide-layout/src/service.rs` 852-871, 925-939행 |
| wasm 찾기 위젯은 `web_time::Instant` 시계를 넘김 | `native/taide-native-ui/src/lib.rs` 1행, `editor-find.rs` 219-220·467-468·598-599행 |

## 3. 구현

- 미러 목록: `MirrorState::response`가 먼저 untitled 대기 seq를 확인해 받습니다. poll의 기존 줄(`self.mirrors.response(*seq, result)`)이 그대로 untitled 응답을 처리합니다. `refresh_all`(재연결, `fs:rescan-required`)은 untitled 목록도 다시 읽습니다. 이미 열린 untitled 탭은 다시 읽는 동안에도 계속 그립니다(`open_untitled`가 바인딩된 탭은 목록을 기다리지 않음, 원본도 복원은 마운트당 한 번).
- 저장: `FileViews::show_surface`가 Cmd+S(`save_requested`)를 받으면 `FileSurface.save_cleanup` 정리 설정으로 `prepare_save_after_format`을 불러 `FileSurfaceOutput.save`에 돌려줍니다. `BrowserEditor::show_file`이 설정의 `trim_trailing_whitespace_on_save`·`insert_final_newline_on_save`를 넘기고 `send_save`로 보냅니다. 저장 실패 이벤트(`SaveFinished Err`)는 IDE 저장이 아니면 `save_failure_error`(서버 `AppError` 그대로, 전송 실패는 `invocation_error`)로 toast를 띄웁니다.
- dirty: `bound_tabs`가 untitled 탭을 포함해 poll의 `dirty.retain`이 untitled 항목을 지우지 않습니다.
- 탭 이동: `adopt_moved_view(key)`가 같은 window·tab의 다른 키 view(같은 문서)에서 상태를 옮기고 옛 키를 `unbind`/`unbind_untitled`합니다. 여러 pane에 같은 탭이 있는 경우는 layout에 없으므로 이 동작이 맞습니다. `FileViews::bind` 자체는 바꾸지 않아 같은 탭 id로 여러 view를 만드는 기존 `tests/files.rs` 검사는 그대로입니다.
- view state: 복원은 데스크톱 `restore`와 같은 순서(선택, 접기·수동 접기, 스크롤, `request_scroll_restore`)입니다. 커서가 비어도 접기·스크롤은 복원합니다(데스크톱과 같게). 저장은 `cursorState`·`viewState{scrollLeft, scrollTopWithoutViewZones}`·접기 contribution을 만든 뒤, 복원 때 받은 값을 기준으로 최상위 키는 덮고 contribution은 id별 병합합니다. 데스크톱 fixture(`crates/taide-runtime/tests/fixtures/native-written-v1.json`)의 `viewState`를 읽어 다시 쓰면 JSON 값이 데스크톱 출력과 같습니다.
- 접기: `apply_document_tier`(Large·ReadOnly면 접기와 괄호 색 끔)를 파일·untitled·앱 파일 탭에 적용하고, `TokenizedProviders.fold_controls`로 chevron painter를 넘깁니다(앱 파일 탭은 같은 동작의 `show_tokenized_with_save_and_completion`으로 바꿈).
- 토큰: `HighlightedDocument`가 `TextmateTokenizer`·`TokenStyleTable`·`DocumentTokens`를 보관합니다. `follow(store)`는 `changes_since`의 변경을 `DocumentTokens::apply`로 옮기고 `plan`이 가리키는 무효 줄부터 끝 상태가 맞을 때까지만 다시 토큰화합니다(추적이 끊기면 전체). 파일 탭 토큰 closure는 입력 처리 뒤 store로 `follow`하므로 편집한 프레임도 새 revision 토큰으로 그립니다.
- 닫은 탭 정리: poll의 `reconcile_closed_tabs`가 layout(본 창·보조 창) 어디에도 없는 탭 id의 바인딩을 찾습니다. 파일은 같은 경로를 쓰는 남은 바인딩이 없으면 대기 미러 쓰기를 버린 뒤(닫기 대화상자의 Discard 결과와 같음) `unbind_file`로 문서·view·토큰 캐시·view state 기록을 지웁니다. untitled는 미저장 미러 쓰기가 있으면 먼저 flush하고, 쓰기가 끝난 다음 poll에 문서를 놓습니다(원본은 언마운트 때 flush하고 내용을 메모리에 둠).
- 찾기 시계: wasm32에서는 시계를 받지 않는 기본 변형을 컴파일하지 않아 새 호출이 생기면 컴파일 오류가 납니다. 데스크톱 빌드의 기본 변형과 `Instant` 시계는 그대로입니다.
- `cfg(any())`: 항상 거짓인 분기 44곳(`editor_surface.rs` 41, `editor-geometry.rs` 3)을 지웠고, 그 분기를 위해 남아 있던 `let event = entry` 같은 중간 바인딩 두 줄도 정리했습니다. host 분기만 남았고 데스크톱 컴파일 대상은 같습니다. `native/taide-native-retained/tests/retained.rs` 49행의 1곳은 검토 기준 커밋(62694902) 전부터 있던 것이라 이 묶음 범위가 아닙니다.

## 4. 실패 검사 → 통과 기록

(검증 명령과 결과 수는 7절)

| 검사 | 수정 전 실패 출력 | 수정 뒤 |
| --- | --- | --- |
| untitled 목록 응답 4건(`poll이_보낸_...`, `다시_연결하거나_...`, `untitled_탭의_dirty는_...`, `untitled_미러_읽기와_쓰기는_...`) | `assertion failed: mirrors.response(seq, &result)` | 통과 |
| `닫힌_탭의_파일과_untitled_바인딩을_찾아_문서를_놓는다` | `left: []` `right: [ViewKey…, ViewKey…]`(stub `stale_keys`) | 통과 |
| 탭 이동 2건 | `assertion failed: files.adopt_moved_view(&after).unwrap()`(stub) | 통과 |
| `데스크톱이_쓴_view_state의_...` | `left: []` `right: [8..34]`(접기 복원 안 됨) | 통과 |
| `모나코의_firstposition_...` | `monaco firstPosition becomes a scroll restore anchor`(None) | 통과 |
| `재시도는_연결_종료로_실패한_...` | `left: Failed(Rpc(Invocation(Closed)))` `right: Pending` | 통과 |
| 원격 접기 | `left: false` `right: true`(stub `apply_document_tier`) | 통과 |
| Cmd+S 2건 | `cmd+s prepares a save`(None), `matches!(saved.save, Some(Err(EditorError::ReadOnly)))` 실패 | 통과 |
| UI `문서_크기_등급은_...` | `assertion left == right failed: Normal` `left: false` `right: true` | 통과 |
| `편집한_프레임의_토큰은_...` | `left: 0` `right: 1`(토큰 revision이 편집 전) | 통과 |
| `편집_추적은_...` | 다시 토큰화한 줄 0(stub `follow`) | 통과 |
| `untitled를_undo로_...`(반증) | 처음에 `!undone.dirty`로 써서 실패 → store 근거 확인 뒤 기대를 반증 내용으로 바꿈 | 통과 |

새 seam(`stale_keys`, `adopt_moved_view`, `apply_document_tier`, `FileSurface.save_cleanup`/`fold_controls`, `HighlightedDocument::follow`, `open_untitled`, `prepare_ready_untitled`)은 먼저 기존 동작 그대로(빈 결과, no-op, 기존 `show_tab`·`flush_untitled_writes` 로직을 옮긴 것) 넣고 검사를 돌려 위 실패를 확인한 뒤 구현했습니다.

### 4.1 묶음 지시의 파일 목록 밖 변경과 사유

| 파일 | 사유 |
| --- | --- |
| `native/taide-native-ui/src/view-state-folding.rs`(새 파일), `native/taide-native-ui/src/lib.rs`(모듈 등록) | 메인 채택 결정 2(데스크톱·Monaco와 서로 읽는 view state). 데스크톱 `editor-view-state-folding.rs`를 그대로 옮겨 원격과 데스크톱이 같은 codec을 씀(두 곳에서 쓰므로 공통화) |
| `native/taide-native-app/src/editor-view-state-folding.rs` | 옮긴 공용 모듈을 `pub(super) use`로 재노출해 데스크톱 동작·검사 코드를 바꾸지 않음(앱 `editor_view_state` 13 통과) |
| `native/taide-native-ui/src/editor-geometry.rs` | finding moved-code-7·test-quality-5가 가리킨 `cfg(any())` 3곳 |
| `native/taide-native-editor/src/find-replacement.rs` | `replacement_edits`도 시계 없는 기본 변형이라 같은 wasm32 게이트 |
| `native/taide-native-editor/tests/find.rs`, `native/taide-native-ui/tests/editor_surface.rs` | 새 검사 1건씩 |
| `native/taide-remote-web/tests/files.rs` | `FileSurface`의 새 필드(`fold_controls`·`save_cleanup`)와 `FileViews::show`가 `FileSurface`를 받게 바뀐 데 맞춘 생성 코드 4곳(검사 내용 불변) |

UI `editor_surface.rs`의 `show_presented_with_save`·`show_tokenized_with_save`는 원격 표시가 모두 `show_tokenized_with_save_and_completion`으로 옮겨 쓰는 곳이 없어져 지웠습니다(데스크톱은 쓰지 않음). 이번 변경과 무관하게 이미 쓰이지 않던 `HighlightedDocument::matches`(`src/remote-domains/editor.rs`)는 지우지 않고 보고만 합니다.

## 5. 원본과 다르게 둔 점

- view state 저장 시 스크롤 기준 위치(`firstPosition`)를 쓰지 않고 `scrollTopWithoutViewZones`를 씁니다. 데스크톱(`editor-view-state.rs` 449-458행)과 Monaco(`reduceRestoreState`의 이전 형식 경로, b7 문서 2.2절)가 모두 읽는 형식이고, 읽기는 `firstPosition`을 지원합니다. 원격 프레임의 기준 위치를 저장하려면 데스크톱 `State::observe`처럼 geometry 관찰이 필요합니다(테스트 부채).
- view state 전송 시점은 기존대로 표시 뒤 값이 바뀐 프레임마다입니다(원본은 언마운트·탭 전환·종료). 받은 값을 보존해 병합하므로 첫 프레임 전송이 다른 클라이언트 값을 지우지 않습니다.
- untitled 탭의 Cmd+S는 원본 원격처럼 아무 일도 하지 않습니다(Save As 대화상자 null).
- `Intent::RequestSaveTab`은 데스크톱 shell keymap(`native/taide-native-app/src/shell_keymap.rs` 402행)만 만들고 원격 UI에는 만드는 곳이 없어(`taide-native-ui`는 `NewUntitled`만 보냄) no-op을 그대로 두었습니다.

## 6. 문서 정정(editor-core-9)

- D1 QA 10·34·62·73행, D2 QA 15·20·26·83행, D3 QA 29·63행 아래에 "정정(2026-12-13)" 줄을 붙였습니다.
- 기능표 remote-editor-1~3 행 끝에 이번 묶음 갱신을 붙였습니다.

## 7. 검증

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-editor`.

| 검사 | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco의_실제_raw문법`(수정 전 기준) | 1013 통과, 1 실패(`tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`가 worktree에 `node_modules`가 없어 실패, 이름에 `snippet_`이 없어 첫 실행은 그 skip 없이 돌림) |
| 같은 명령(수정 뒤) | 1014 통과, 실패 0(새 검사 1). snippet oracle 2개 파일은 메인 병합 게이트에서 실행 |
| UI `cargo check --all-targets --features native-host,inspection`(쓰지 않게 된 `show_presented_with_save`·`show_tokenized_with_save` 삭제 뒤) | exit 0 |
| remote-web `cargo test --quiet --features inspection --no-fail-fast`(수정 전 기준) | 208 통과 |
| 같은 명령(수정 뒤) | 223 통과, 실패 0(`tests/untitled-d2.rs` 9→22, `tests/syntax-d3.rs` 2→4) |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry` | exit 0 |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib` | exit 0 |
| native-editor `cargo test --test find` | 14 통과(새 검사 1) |
| 앱 `cargo check --all-targets` | exit 0 |
| 앱 `cargo test --lib -- editor_view_state --test-threads=2`(접기 codec을 UI로 옮긴 뒤) | 13 통과(b7 문서 4·5절 기록과 같은 수). 수정 전 수는 이 worktree에서 다시 재지 않고 b7 문서의 13을 기준으로 삼았습니다 |
| `cargo fmt -- --check`(remote-web·UI·native-editor) | exit 0 |

경고는 모두 기존 것(vendored eframe `homepage`, egui-input `f32::EPSILON`, UI non-host `dead_code`, remote-web `preview.rs` 미사용 상수 등)이고 이번 변경으로 새로 생긴 경고는 없습니다. clippy와 필터 없는 앱 전체 검사는 lane 허용 범위 밖이라 실행하지 않았습니다(메인 병합 게이트).

## 8. wasm 전용 접착 줄(실행 검사 없음)

`BrowserEditor`는 wasm32 전용이라 host 검사가 만들 수 없습니다(`src/lib.rs` 66-68). 결정 로직은 host에서 컴파일되는 `FileViews`·`MirrorState`·`MirrorWrites`·`HighlightedDocument`로 옮겼고, 아래 접착 줄은 wasm `cargo check`와 코드 읽기로만 확인했습니다.

| 접착 줄(`src/browser-editor.rs`) | 하는 일 |
| --- | --- |
| `show_tab` Untitled | `open_untitled`(None이면 대기) → `adopt_moved_view` → view state 복원 → tier·chevron painter → 변경 시 `observe_untitled`·`dirty.observe` |
| `show_tab` File | `bind_project_file` 뒤 `adopt_moved_view` |
| `show_file` | `apply_document_tier`, chevron painter, `save_cleanup` 설정, 프레임 뒤 `send_save` |
| `send_save` | `file_save` 전송·`save_sent`/`save_failed`, `ReadOnly`→`editor.readOnlySaveBlocked`, 그 밖의 오류 toast |
| `collect_file_events` | `SaveFinished Err`(IDE 저장 제외) → `save_failure_error` toast |
| `ensure_tokens` | 같은 문서·언어·테마면 `follow` |
| `flush_untitled_writes` | `prepare_ready_untitled` 결과 전송 |
| `reconcile_closed_tabs`(poll) | (리뷰 반영 뒤) `live_tabs`로 한 번 만든 레이아웃 탭 집합 → `stale_keys`(레이아웃 탭 바인딩만) → 파일은 미러 대기 버림+`detach_file(.., FileViews::discard_closed)`, untitled는 `MirrorWrites::release_closed_untitled`. 결정 로직은 host 검사(11절)가 poll 순서대로 지나고, 이 줄들은 wasm check만 |
| `show_tab` File·Untitled의 `mark_layout_tab` | 레이아웃이 그린 탭의 바인딩만 닫힌 탭 정리 대상으로 표시 |
| `flush_ai_calls` | (리뷰 반영 뒤) 전송 실패 toast는 `AiCall::reports_failure`(인라인 편집만)일 때만 |
| `show_app_file` | tier·chevron painter |

## 9. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 원격 브라우저에서 새 untitled 탭을 열고 입력 → 새로고침 | 탭이 바로 그려지고, 새로고침 뒤 초안이 복원되며 탭에 dirty 표시 | 1절 editor-core-1·3, 접착 줄은 wasm check만 |
| 파일 탭 편집 후 Cmd/Ctrl+S | `file_save`가 나가고 dirty 표시가 사라짐. 읽기 전용 파일은 "읽기 전용" toast | editor-core-2 |
| 파일 탭 커서를 아래로 옮기고 스크롤한 뒤 탭을 옆 pane으로 끌기·분할 | 새 pane에서 같은 커서·스크롤 | editor-core-4 |
| 데스크톱에서 접기·스크롤을 둔 파일을 원격에서 열고 닫은 뒤 데스크톱에서 다시 열기 | 원격에서 접기·스크롤이 보이고, 데스크톱 접기도 남음 | editor-core-5 |
| 파일 거터에 마우스 올리기·chevron 클릭 | chevron이 보이고 접기·펼치기 | editor-core-6 |
| TS 파일에 연속 입력 | 입력 중 구문 색이 깜빡이지 않고 입력이 느려지지 않음 | editor-core-7 |
| 파일 탭 여러 개를 열고 닫기 반복 | 닫은 뒤 문서가 남지 않아 오래 써도 파일 열기가 실패하지 않음 | editor-core-8 |
| untitled 입력 직후 연결 끊기 → 재연결 → 재시도 | 미러 쓰기가 다시 나감 | editor-core-12 |

## 10. 테스트 부채

- `BrowserEditor` 접착 줄(8절)은 실행 검사가 없습니다. 실행이 필요해지는 시점: browser-probe에 편집기 시나리오를 붙일 때. 남은 위험: 닫힌 untitled 탭의 문서는 미러 쓰기가 실패한 채 재시도하지 않으면 계속 남음(내용 보존을 우선함).
- 원격 view state 저장의 스크롤 기준 위치(`firstPosition`) 기록과 전송 빈도(원본은 언마운트 때)는 다루지 않았습니다. 재현 조건: 줄 바꿈 폭이 다른 클라이언트 사이에서 스크롤 위치가 줄 단위로 어긋남.
- 닫기 대화상자 Save(editor-core-2의 남은 부분)는 셸 영역(`src/remote-domains/shell.rs`)의 일입니다.
- `tests/browser-probe`와 실제 브라우저에서의 chevron 그림·토큰 깜빡임은 실기로만 확인할 수 있습니다.

## 11. 리뷰 반영 수정(2026-12-13)

lane 리뷰의 차단 2건, 과대 판정 3건, 비차단 항목을 실제 코드로 확인했습니다. 이 절의 변경은 모두 `native/taide-remote-web` 안이고 UI·앱 crate는 바꾸지 않았습니다.

### 11.1 판정

| 리뷰 항목 | 확인 결과 | 조치 | 검사 |
| --- | --- | --- | --- |
| 차단 1: `reconcile_closed_tabs`가 browser-probe의 합성 탭(`synthetic`) 바인딩을 해제 | 맞음. 게다가 리뷰가 적은 것보다 넓습니다. file probe의 continuous·prepared-config·disk-choice·dirty-owner·dirty-close 모드는 `project_list`가 `[]`라 `layout_get`이 오지 않지만, 셸 snapshot은 프로젝트 0개로 `Some`이 되어 `live`가 비고 생성자에서 묶은 `synthetic` 두 키가 바로 해제됩니다 | 리뷰가 제안한 픽스처 수정 대신 소유권으로 고쳤습니다(11.2) | `레이아웃_탭으로_묶지_않은_바인딩과_옮겨_떼어낸_view는_닫힌_탭_정리에서_빠진다` |
| 차단 2: 닫힌 untitled의 미러 쓰기가 응답 전 매 poll 다시 나감 | 맞음. 검사로 재현하니 8번의 poll에서 16건이 나갔습니다(닫힌 탭 8건, 그리고 `flush_untitled`가 전체 항목의 기한을 당겨 열린 다른 untitled 탭도 8건, 디바운스가 사라짐) | untitled 항목에 전송 중 revision(`in_flight`)을 두고, 닫힌 탭은 자기 항목만 당김 | `닫힌_untitled_탭은_응답_전_반복_poll에서_자기_미러_쓰기를_한_번만_보내고_응답_뒤_문서를_놓는다` |
| 새로 찾음(차단 2 검사가 드러냄): 닫힌 untitled 문서를 놓지 못함 | 결함. 편집한 untitled 문서는 `requires_save`라 `unbind_untitled`의 `release_document`가 `UnsavedChanges`로 거절합니다. view만 떼어진 채 문서가 남고, 다음 poll에서는 view가 없어 `stale_keys`에도 안 잡혀 영영 남습니다(오류 toast 1회) | 미러 쓰기가 끝난 뒤 `discard_closed_untitled`가 그 revision으로 `discard_document` | 같은 검사(수정 전 `called Result::unwrap() on an Err value: UnsavedChanges`) |
| 새로 찾음: 변경을 버리고 닫은 파일 탭의 문서가 남음 | 결함. `FileViews::unbind`의 `release_unused`는 dirty 문서를 `UnsavedChanges`로 놓지 못해 `entries`에 남깁니다. 같은 세션에서 그 파일을 다시 열면 버린 편집이 dirty로 다시 보입니다. 원본은 탭을 닫으면 다른 탭이 그 경로를 쓰지 않을 때 모델을 dispose합니다(`src/entities/layout/tab-path-change.ts` 145-166행 `releaseClosedFileTabPath`, `layout.query.ts` 284-295행 `useCloseTab`) | `FileViews::discard_closed`: 마지막 바인딩이고 저장·디스크 선택 대기가 없으면 `discard_document` 후 entry 삭제. 저장·선택 대기 판정은 `release_unused`와 같은 `has_pending_operation`으로 묶음 | `닫힌_탭의_파일과_untitled_바인딩을_찾아_문서를_놓는다`(닫힌 파일을 dirty로 만들고, 다시 묶으면 `Loading`과 `file_open` 읽기 대기) |
| 과대 판정: editor-core-5 | 맞음. `merge_view_state`가 `viewState`를 통째로 `{scrollLeft, scrollTopWithoutViewZones}`로 바꿔 데스크톱·Monaco의 `firstPosition` 기준 위치가 첫 표시 프레임 전송에서 지워집니다 | partial로 낮춤. `모나코의_firstposition_...` 검사의 `firstPosition` 부재 단언은 5절의 알려진 차이를 고정하는 것이고, 기준 위치 쓰기를 구현하면 뒤집어야 합니다 | 기존 검사 |
| 과대 판정: editor-core-6 | 맞음. 접기 명령은 미배선입니다 | partial로 낮추고 남은 것에 적음 | 기존 검사 |
| 과대 판정: editor-core-8 | 맞음(위 차단 2건과 새 결함 2건) | 고친 뒤 결정 로직을 host 검사가 poll 순서대로 지남. 접착 줄은 wasm check만이라고 남은 것에 적음 | 위 세 검사 |

### 11.2 차단 1을 픽스처가 아니라 소유권으로 고친 이유

- 리뷰는 `tools/m8-remote-rust-*-probe.ts`의 `layout_get` 목이 `synthetic` 탭을 돌려주게 하라고 제안했습니다. 그런데 프로젝트가 없는 file probe 모드 5개에는 레이아웃 자체가 없어 그 수정만으로는 막히지 않습니다. 모든 모드에 프로젝트를 주면 셸이 `layout_get`을 읽고 편집기가 `file_prune_mirrors`·`file_prune_untitled_mirrors`를 보내는데, 목은 그 명령을 처리하지 않습니다(마지막 `z.enum([...]).parse`가 던짐). 목을 고쳐도 브라우저 실행이 금지라 이 lane에서 실행해 확인할 수 없습니다.
- 그래서 정리 대상을 "레이아웃이 만든 바인딩"으로 좁혔습니다. `show_tab`이 바인딩 직후 `FileViews::mark_layout_tab(key)`로 표시하고, `stale_keys`는 표시된 키만 봅니다. `unbind`·`unbind_untitled`·`discard_closed*`(탭 이동의 `adopt_moved_view` 포함)가 표시를 지웁니다. 공개 API(`files_mut().bind`, `bind_project_file`)로 직접 묶은 바인딩은 묶은 쪽이 `unbind_file`로 놓습니다(file probe의 `unbind(second)`가 이미 그렇게 함).
- 제품 동작: 원격 바인딩은 모두 `show_tab`(레이아웃 탭)에서 생기므로 정리 결과는 같습니다. 셸 snapshot은 모든 프로젝트의 레이아웃이 있을 때만 `Some`이라(`src/shell.rs` `rebuild_snapshot` 318-324행) 레이아웃을 다시 읽는 중에 탭을 닫힌 것으로 잘못 보는 일은 없습니다.
- probe 실기 영향: probe가 직접 묶는 `synthetic` 바인딩은 이 변경 뒤 정리 대상이 아니므로 이 lane의 변경이 m8 file·application·canvas probe를 깨지 않습니다. 다만 목이 D2(331e9243) 이후 생긴 `file_prune_mirrors`·`file_prune_untitled_mirrors`를 처리하지 않는 점은 이 lane과 무관하게 남아 있어, 프로젝트를 주는 모드(mirror-restore, mirror-write, application, canvas)에서 probe가 통과하는지는 실행해야 압니다(브라우저 실행 금지로 미실행). TS 픽스처는 바꾸지 않았습니다.

### 11.3 구현

- `src/mirror-writes.rs`: `UntitledEntry.in_flight: Option<u64>`와 `is_writable()`(revision 있음, 실패 없음, 그 revision이 전송 중이 아님). `untitled_sent(project, tab, revision)`이 전송 중 revision을 기록하고, `untitled_committed`·`untitled_failed`·`disconnected`·`settle_untitled(false)`·문서가 바뀐 `observe_untitled`가 지웁니다. `ready_untitled`·`prepare_untitled`·`flush_untitled`·`retry`·`settle_untitled(true)`·`next_untitled_deadline`은 `is_writable()`만 다룹니다(전송 중 항목에 기한을 걸어 타이머가 0ms로 도는 일도 막음). 응답 뒤 그 사이 편집한 새 revision이 있으면 `untitled_committed`가 바로 기한을 겁니다. `untitled_unsaved`는 지우고 `release_closed_untitled(files, key, now) -> Result<bool, EditorError>`로 바꿨습니다(미저장이면 그 탭 항목만 기한을 당기고 false, 끝났으면 `discard_closed_untitled` 후 true).
- `src/files.rs`: `layout_keys`, `mark_layout_tab`, `discard_closed`, `discard_closed_untitled`(`unbind_untitled`와 같은 `detach_untitled`를 쓰고 놓는 함수만 다름), `has_pending_operation`, 자유 함수 `discard_document`(현재 revision으로 `EditorStore::discard_document`). `release_unused`는 같은 판정을 두 단계(대상 수집 → 놓기)로 나눴고 결과는 같습니다.
- `src/browser-editor.rs`: `live_tabs()`로 레이아웃 탭 집합을 poll당 한 번 만들어 `reconcile_lsp_tabs`·`reconcile_closed_tabs`에 넘김(리뷰 비차단 3: 전에는 두 번 만듦), `unbind_file`의 본문을 `detach_file(key, unbind)`로 옮겨 닫힌 탭은 `FileViews::discard_closed`를 넘김, `show_tab`의 `mark_layout_tab`, `flush_untitled_writes`가 `untitled_sent`에 revision을 넘김, `flush_ai_calls`가 `reports_failure`일 때만 toast.
- `src/remote-domains/editor.rs`: `AiCall::reports_failure`(인라인 편집만 true)와 `AI_INLINE_EDIT_COMMAND` 상수. 리뷰 비차단 1의 개인 함수 doc 주석 5개(`completion_word`, `servers_for`, `markers`, `file_uri`, `normalized_uri`)를 지웠습니다(이 lane이 새로 단 것, 공개 API가 아님).

### 11.4 비차단 항목 처리

| 항목 | 처리 |
| --- | --- |
| 개인 함수 doc 주석 | 지움(11.3) |
| `view_state_json`이 접힌 영역이 있으면 매 프레임 문서 전체를 해시 | 테스트 부채에 추가(11.7) |
| 레이아웃 탭 집합을 poll마다 두 번 만듦 | 한 번으로 줄임(11.3) |
| 완성 전송 실패가 300ms마다 toast | 결함. 원본 `src/shared/lib/ai/inline-completion.ts` 153-154행은 catch에서 null만 돌려줍니다. 인라인 편집은 원본도 toast(`src/features/editor/ai-inline-edit.ts` 270-273행). `AiCall::reports_failure`로 완성·취소는 조용히 넘김. 검사 `tests/ai-d5.rs` `전송_실패_알림은_원본처럼_인라인_편집만_띄우고_완성과_취소는_조용히_넘긴다`(수정 전 `assertion failed: !complete[0].reports_failure()`) |
| editor-core-6 접기 명령 누락 | 1절 editor-core-6 남은 것과 11.7에 적음 |
| 앱 `editor_view_state` 수정 전 수를 재지 않음 | 이번 수정은 앱·UI crate를 바꾸지 않아 다시 재지 않았습니다. 앞 절차의 약점은 7절 기록 그대로 둡니다 |
| `AiState`의 `completions`·`inline_edits`가 떼어진 view 항목을 남김 | 테스트 부채에 추가(11.7) |
| untitled dirty 검사가 poll의 `retain`을 손으로 재현 | 테스트 부채에 추가(11.7) |
| 데스크톱 `strip_code_fence` panic | 데스크톱 동작 불변 규칙으로 고치지 않음. 메인 처리 대상(변동 없음) |

### 11.5 실패 검사 → 통과

| 검사 | 수정 전(기존 동작 그대로의 seam) | 수정 뒤 |
| --- | --- | --- |
| `레이아웃_탭으로_묶지_않은_...` | `left: [ViewKey{..}, ViewKey{..}]` `right: [ViewKey{..}]`(직접 묶은 키도 닫힌 탭으로 봄) | 통과 |
| `닫힌_untitled_탭은_...` | `one write for the closed tab before its response, got [16건]`. in-flight만 고친 뒤 `called Result::unwrap() on an Err value: UnsavedChanges` | 통과 |
| `닫힌_탭의_파일과_untitled_...`(dirty 파일로 바꿈) | `left: 2` `right: 1`(버린 dirty 문서가 남음) | 통과 |
| `전송_실패_알림은_...` | `assertion failed: !complete[0].reports_failure()` | 통과 |

### 11.6 검증

공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-fix-editor`.

| 검사 | 결과 |
| --- | --- |
| remote-web `cargo test --quiet --features inspection --no-fail-fast`(수정 전) | 223 통과 |
| 같은 명령(수정 뒤) | 226 통과, 실패 0(`tests/untitled-d2.rs` 22→24, `tests/ai-d5.rs` 18→19) |
| remote-web wasm `cargo check --target wasm32-unknown-unknown --lib --features web-entry` | exit 0(처음에 `flush_ai_calls`의 `call` 부분 이동 오류 E0382가 나서 `reports_failure`를 invoke 전에 읽게 고친 뒤) |
| browser-probe wasm `cargo check --target wasm32-unknown-unknown --lib` | exit 0 |
| remote-web `cargo fmt -- --check` | exit 0 |

UI·앱 crate를 바꾸지 않아 UI·앱 검사는 다시 돌리지 않았습니다. 새 사용자 문구가 없어 `string_audit`도 돌리지 않았습니다.

### 11.7 남은 범위와 테스트 부채(추가분)

- editor-core-5: 원격 `viewState` 저장에 `firstPosition` 기준 위치가 없음. 원격 frame geometry에서 기준 줄을 계산해야 함(데스크톱 `State::observe` 대응). 그 전까지 첫 표시 프레임 전송이 다른 클라이언트의 기준 위치를 픽셀 값으로 바꿉니다.
- editor-core-6: `Intent::FoldDocument`가 원격에서 no-op이고 원격 show가 `fold_commands: &[]`를 넘깁니다. 데스크톱처럼 탭별 접기 명령 큐를 두고 show에 넘기는 배선이 필요합니다(같은 match의 다른 no-op intent와 함께 원격 명령 배선 범위).
- `view_state_json`의 프레임 비용: `persist_view_state`가 매 프레임 부르고, 접힌 영역이 있으면 `view_state_folding::capture`가 문서 전체를 해시하며 `view_state_bases`를 복제합니다. Normal 등급 최대 2MB·5만 줄 문서를 접은 채 입력·스크롤하면 프레임 비용이 늘 수 있습니다(데스크톱은 변경 시에만 capture). 실행이 필요해지는 시점: 원격 성능 측정 때.
- `AiState`의 `completions`·`inline_edits`는 view가 떼어져도 `poll`/`inline_edit`이 불릴 때만 정리합니다. 장기 세션에서 닫은 view의 대기 항목이 남는 작은 누수입니다.
- `untitled_탭의_dirty는_...` 검사는 poll의 `dirty.retain(bound_tabs)`를 손으로 재현합니다. `BrowserEditor` 접착 줄은 wasm 전용이라 host 실행 검사가 없고, 이번 차단 2건과 새 결함 2건이 그 공백에서 나왔습니다. browser-probe에 편집기 닫기 시나리오를 붙이거나 접착 로직을 host 타입으로 더 옮길 때 다룹니다.
- 닫힌 untitled의 미러 쓰기가 실패한 채 재시도하지 않으면 문서는 계속 남습니다(10절과 같음, 내용 보존 우선).

### 11.8 사용자 실기 항목(추가분)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 원격 untitled 탭에 입력하고 0.5초 안에 탭을 닫기, 네트워크 탭에서 `file_mirror_untitled` 보기 | 닫힌 탭의 `file_mirror_untitled`가 응답 전까지 1건만 나가고, 열려 있는 다른 untitled 탭의 쓰기는 0.5초 디바운스를 지킴 | 11.1 차단 2, 접착 줄은 wasm check만 |
| 원격 파일 탭을 편집한 뒤 닫기 대화상자에서 "저장 안 함"으로 닫고 같은 파일을 다시 열기 | 버린 편집이 아니라 디스크 내용이 dirty 없이 보임 | 11.1 새 결함 |
| `bun tools/m8-remote-rust-file-probe.ts`의 continuous·mirror-write·application 모드 | 이 lane 변경으로 `synthetic` 바인딩이 해제되지 않음. 목의 prune 명령 미처리는 별도 확인 | 11.2 |
