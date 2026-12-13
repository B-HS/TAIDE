# rw-fix-editor / core: 원격 편집기 기본: untitled, 저장, dirty, view state, 접기, 토큰, 죽은 분기

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 18건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## editor-core-1 (confirmed, critical, unwired)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2290`
- 제목: untitled 미러 목록 응답이 poll에 연결되지 않아 untitled 탭이 끝까지 빈 화면

### 근거

browser-editor.rs:2290 `if self.mirrors.response(*seq, result) || self.dirty.response(*seq, result) {`에서 `MirrorState::response`는 `self.pending`(파일 미러)만 확인합니다(mirrors.rs:330-333). `MirrorState::untitled_response`(mirrors.rs:202)를 부르는 곳은 tests/untitled-d2.rs:66 하나뿐이고 src에는 없습니다(D2 커밋 331e9243 이후 계속 그렇습니다). browser-editor.rs:2692-2695 `if !self.mirrors.untitled_ready(project) { self.mirrors.request_untitled(project.clone()); return true; }`. 준비 조건은 mirrors.rs:251-255 `entry.mirrors.is_some() || entry.failure.is_some()`입니다. `untitled_sent`(mirrors.rs:186-193)가 mirrors를 None으로 만들고 seq를 untitled_pending에 넣으며, `next_untitled_reads`(mirrors.rs:166-176)는 pending에 남은 project를 다시 보내지 않습니다.

### 실패 시나리오

연결된 원격 클라이언트에서 '새 untitled'로 탭을 만들거나 기존 untitled 탭을 표시합니다. 첫 프레임에 request_untitled가 불리고, poll이 file_list_untitled_mirrors를 보낸 뒤 untitled_sent를 기록합니다. 응답은 어떤 핸들러도 받지 않아 버려지고, seq는 untitled_pending에 영원히 남아 재요청도 나가지 않습니다. 그 결과 show_tab이 매 프레임 `return true`만 하고 편집기를 그리지 않습니다. 입력, 500ms 미러, view state, 초안 복원 모두 진입점에서 닿지 않습니다. 연결이 한 번 끊겨 failure=Closed가 되어야 ready로 바뀌는데, 그때도 초안 없이 빈 문서로 열립니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

poll 응답 체인에서 mirrors.response 앞에 `if self.mirrors.untitled_response(*seq, result) { continue; }`를 넣고, reconnect/refresh_all에서 untitled 항목도 다시 요청하게 합니다.

### 확인 명령 제안

rg -n "untitled_response" /Users/hyunseokbyun/development/TAIDE/native/taide-remote-web/src (정의 1건만 나오면 결함 확정). 수정 뒤 browser-probe에서 untitled 탭이 실제로 그려지고 초안이 복원되는지 실기로 확인

### 반증 검증 사유

src 전체에서 untitled_response 정의는 mirrors.rs:202 하나뿐이고 호출은 tests/untitled-d2.rs:66뿐입니다. browser-editor.rs:2154-2296 응답 체인은 mirrors.response(2290)만 부르는데 이는 pending(파일 미러)만 봅니다(mirrors.rs:330-333). poll(2399-2409)이 untitled_sent로 seq를 untitled_pending에 넣고 mirrors를 None으로 만들면(mirrors.rs:186-193) 응답은 어느 핸들러도 받지 못합니다. show_tab(2692-2695)은 untitled_ready가 false인 동안 request_untitled 후 return true만 하므로 편집기가 그려지지 않습니다. disconnected(mirrors.rs:360-370)에서 failure=Closed가 되어야 ready가 되고 그때는 draft 없이 열립니다. 시나리오가 코드로 성립합니다.

## editor-core-2 (confirmed, high, unwired)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2666`
- 제목: 파일 탭 Cmd+S의 save_requested를 show_tab이 버려 원격에서 파일 저장 경로가 없음

### 근거

browser-editor.rs:2666-2683 `match self.show_file(ui, project, &key, false) { Ok(output) => { if output.as_ref().is_some_and(|output| output.changed) ... self.persist_view_state(&tab.id, view); true }`에는 `save_requested` 처리가 없습니다. 반면 앱 파일 경로는 1723-1725 `if output.save_requested { self.save_app_file(&owner)?; }`로 처리합니다. `save_prepared`(2022)는 src 안에 호출자가 없고 tests/browser-probe에서만 부릅니다. remote-domains/editor.rs:2275 `Intent::RequestSaveTab(_) => {}`, remote-domains/shell.rs:604-611은 닫기 대화상자의 Save를 'Save before close is not available in the remote client' 오류로 막습니다. remote-domains/commands.rs:334-346 `is_supported`에는 저장 명령이 없습니다.

### 실패 시나리오

원격 브라우저에서 프로젝트 파일 탭을 열고 편집한 뒤 Cmd/Ctrl+S를 누릅니다. 편집기 keymap이 save_requested=true를 돌려주지만 show_tab이 이를 무시해 file_save가 나가지 않습니다. 탭 메뉴 '저장'(RequestSaveTab)과 닫기 대화상자 'Save'도 아무 일을 하지 않거나 오류를 냅니다. 사양 1.6절이 원격 범위로 둔 '파일 편집·저장'이 제품 진입점에서 동작하지 않고, 편집 내용은 hot-exit 미러에만 남습니다(IDE save 배너 경로만 예외).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

show_tab File 분기에서 `output.save_requested`면 `self.save_prepared(view)`를 호출하고, RequestSaveTab intent도 같은 경로로 연결합니다.

### 확인 명령 제안

rg -n "save_prepared\(" /Users/hyunseokbyun/development/TAIDE/native/taide-remote-web/src (정의 외 호출 0건 확인). 수정 뒤 browser-probe 또는 실기에서 Cmd+S로 file_save 요청이 나가고 dirty가 해제되는지 확인

### 반증 검증 사유

show_tab File 분기(browser-editor.rs:2666-2689)는 output.changed만 보고 save_requested를 쓰지 않습니다. src에서 save_requested 사용처는 앱 파일 경로 1723뿐이고, save_prepared(2022)는 src 호출자가 없으며 tests/browser-probe만 부릅니다. files.rs show(869-913)와 show_surface도 save_requested를 처리하지 않습니다. RequestSaveTab은 no-op(remote-domains/editor.rs:2275)이고 닫기 대화상자 Save는 오류(shell.rs:604-608)입니다. 사양 103행 editor 범위에 파일 저장이 있습니다. 다만 D1 이전(92c567c7^1)에도 show_tab에는 저장 처리가 없었으므로 D1이 만든 회귀가 아니라 미배선 상태가 이어진 것입니다. D1 QA 87행은 Cmd+S를 실기 항목으로만 둡니다. 기능 자체는 핵심이라 critical 대신 high로 봅니다.

## editor-core-3 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1517`
- 제목: untitled 탭의 dirty가 DirtyState.retain에서 매번 지워져 layout_set_dirty가 나가지 않음

### 근거

browser-editor.rs:2801 `self.dirty.observe(tab.id.clone(), true);`. collect_file_events 1515-1517 `let mut active = self.files.bound_tabs(); active.extend(self.app_files.owners()...); self.dirty.retain(|tab| active.contains(tab));`. files.rs:428-430 `bound_tabs`는 `self.bindings`(파일 경로 바인딩) 키만 돌려주고, bind_untitled(files.rs:223-238)는 bindings에 넣지 않습니다. poll에서는 2082·2378의 collect_file_events가 2386의 flush_dirty_and_choice보다 먼저 실행됩니다. 원본 untitled-pane.tsx:95-98은 변경 시, 159-160은 미러 복원 시 `setTabDirty({ tabId, dirty: true })`를 보냅니다.

### 실패 시나리오

(editor-core-1을 고친 뒤 기준) untitled 탭에 'abc'를 입력합니다. show_tab에서 observe(tab, true)를 기록해도 다음 poll 첫머리의 retain이 그 항목을 지워 layout_set_dirty가 나가지 않습니다. 서버 tab.dirty가 false로 남아 탭에 dirty 표시가 없습니다. tab-close-batch.rs:51은 `tab.dirty`로 확인 대상을 고르므로 닫을 때 확인 대화상자 없이 바로 닫힙니다. 데스크톱 클라이언트도 이 탭을 깨끗한 탭으로 봅니다. 미러에서 초안을 복원한 탭도 dirty로 표시되지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

retain의 active 집합에 files.untitled 탭 id를 포함하고, 초안 복원 시 observe(tab, true)를 추가합니다.

### 확인 명령 제안

DirtyState와 FileViews로 untitled observe → retain(bound_tabs) → next_updates가 빈 목록이 되는 재현 검사를 tests/untitled-d2.rs에 추가하고 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 실행

### 반증 검증 사유

untitled는 bind_untitled(files.rs:223-238)에서 untitled 맵에만 넣고 bindings에는 넣지 않습니다. bound_tabs(428-430)는 bindings 키만 돌려주므로 collect_file_events 끝(browser-editor.rs:1515-1517)의 dirty.retain이 untitled 탭 항목을 지웁니다. dirty.observe(tab,true)는 show_tab 2801에서 output.changed일 때만 호출되고, next_updates·flush_dirty_and_choice(2386)는 poll에서 collect_file_events(2082·2378) 뒤에 실행됩니다. dirty.observe를 부르는 곳은 observe_dirty(1120)와 2801뿐이고 observe_dirty는 untitled 문서를 거치지 않습니다. layout_set_dirty가 나가지 않는 시나리오가 성립합니다. 단 editor-core-1이 먼저 고쳐져야 도달하는 결함입니다.

## editor-core-4 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:2659`
- 제목: 탭을 다른 pane으로 옮기거나 분할하면 커서·스크롤이 초기화되고 저장된 view state를 덮어씀

### 근거

ViewKey는 `{window:"remote", pane, tab}`입니다(2586-2590). restore는 2659-2665 `if let Some(view) = self.files.view(&key) && self.view_state_restored.insert(tab.id.clone())`로 tab id당 한 번만 합니다. pane이 바뀌면 files.bind/attach_view가 새 view를 만들고, 새 view는 store.rs:1325-1326 `selection: SelectionSet::default(), scroll: ScrollPosition::default()`로 시작합니다. 이어서 2680-2682 persist_view_state가 그 기본값을 layout_set_view_state로 보냅니다. taide-layout service.rs:852-870 move_tab은 같은 Tab(id)을 다른 leaf에 넣습니다. 이전 view는 detach되지 않습니다.

### 실패 시나리오

원격에서 파일 탭의 커서를 120행에 두고 스크롤한 뒤, 탭을 끌어 옆 pane으로 옮기거나 분할합니다. 새 pane의 편집기는 1행 1열, 스크롤 0으로 열리고, 그 상태가 곧바로 서버 tab.view_state를 덮어써 원래 위치가 사라집니다. 원본은 언마운트 때 저장하고 마운트 때 복원하므로 위치가 유지됩니다. 옮길 때마다 옛 view가 남아 MAX_VIEWS(512)를 향해 쌓입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

view_state_restored의 키를 ViewKey로 바꾸거나, 새 view를 만들 때 같은 탭의 기존 view 상태를 옮기고 옛 view를 detach합니다.

### 확인 명령 제안

FileViews에 같은 tab, 다른 pane 키로 bind한 뒤 view_state_json이 기본값이 되는지 확인하는 host 검사를 추가하고 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 실행

### 반증 검증 사유

ViewKey는 pane을 포함합니다(browser-editor.rs:2586-2590). view_state_restored는 tab id만 키로 쓰며(2659-2665), 탭을 옮긴 새 pane에서는 이미 insert되어 복원을 건너뜁니다. files.bind(files.rs:369-385)는 새 키로 attach_view하여 기본 selection·scroll의 새 view를 만들고, persist_view_state(1378-1391)가 기본값 JSON을 view_state_sent와 달라서 layout_set_view_state로 보냅니다. taide-layout move_tab(service.rs:852-871)은 같은 Tab을 다른 leaf에 넣고 split도 새 PaneId leaf를 만듭니다. 옛 view를 detach하는 호출은 없습니다(unbind_file 미호출). 시나리오가 성립합니다. 다만 pane 이동 UI 경로의 빈도는 낮아 medium을 유지합니다.

## editor-core-5 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/files.rs:166`
- 제목: view state가 firstPosition 앵커와 contributionsState를 다루지 않아 데스크톱·Monaco 상태와 서로 깨짐

### 근거

files.rs:166-171 `struct PersistedScroll { scroll_left, scroll_top_without_view_zones }`에는 firstPosition·firstPositionDeltaTop이 없습니다. 데스크톱 editor-view-state.rs:339-351은 앵커가 있으면 `first_position`을 쓰고 `scroll_top_without_view_zones: anchor.is_none().then_some(current.scroll.y)`(앵커가 있으면 None)으로 저장하며, 344행에서 `contributions_state: Some(folding::capture(...))`를 저장합니다. 원격 view_state_json(files.rs:308-314)은 contributionsState 없이 직렬화하고, persist_view_state(browser-editor.rs:1378-1391)는 첫 표시 프레임에 view_state_sent가 비어 있어 바로 전송합니다.

### 실패 시나리오

데스크톱에서 파일을 2000행까지 스크롤하고 접기를 둔 탭을 원격에서 엽니다. 저장값에 scrollTopWithoutViewZones가 없어 원격은 스크롤 0으로 복원합니다. 사용자가 아무것도 하지 않아도 첫 프레임에 원격 형식(contributionsState·firstPosition 없음)이 layout_set_view_state로 서버를 덮어써, 데스크톱이 저장한 접기와 스크롤 앵커가 지워집니다. QA D2 5절은 '접기는 다루지 않는다'고만 적었고, 다른 클라이언트의 저장값을 지운다는 점과 스크롤이 복원되지 않는다는 점은 적지 않았습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

firstPosition·firstPositionDeltaTop을 파싱해 request_scroll_restore로 넘기고, 직렬화할 때 받은 contributionsState를 보존하거나, 사용자 변경이 있기 전에는 전송하지 않습니다.

### 확인 명령 제안

데스크톱 형식 JSON({cursorState:[...], viewState:{scrollLeft:0, firstPosition:{lineNumber:500,column:1}, firstPositionDeltaTop:0}, contributionsState:{...}})을 restore_view_state → view_state_json으로 왕복해 스크롤과 contributionsState가 보존되는지 확인하는 검사를 추가해 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 실행

### 반증 검증 사유

files.rs:166-171 PersistedScroll에는 firstPosition·firstPositionDeltaTop이 없고 view_state_json(308-314)은 contributionsState 없이 scrollLeft·scrollTopWithoutViewZones만 직렬화합니다. 데스크톱 editor-view-state.rs:64-77·339-351은 앵커가 있으면 first_position을 쓰고 scroll_top_without_view_zones는 None으로 저장하며 contributions_state에 접기를 저장합니다. 원격은 이를 읽지 못해 스크롤 0으로 복원하고, 첫 표시 프레임에 view_state_sent가 비어 있어 원격 형식을 그대로 서버에 덮어씁니다. D2 QA 83행은 접기를 다루지 않는다고만 적었고 다른 클라이언트 값을 지우는 점은 적지 않았습니다. 데스크톱이 앵커를 쓰는 경우에 한한 영향이라 medium을 유지합니다.

## editor-core-6 (confirmed, medium, spec-deviation)

- 위치: `native/taide-native-ui/src/presentation.rs:346`
- 제목: 원격 presentation이 folding을 켜지 않아 접기가 원격에서 동작하지 않음

### 근거

presentation.rs:306-342 editor_presentation과 346 editor_presentation_with_colors는 `options.folding`을 설정하지 않습니다. editor_surface.rs:124 `pub folding: bool`은 Default가 false입니다. 데스크톱은 domains/editor.rs:6939-6940 `editor_presentation.options.folding = taide_native_ui::presentation::editor_folding(snapshot.metadata.tier);`로 켭니다. remote-web src에 folding 설정이 0건입니다(rg 결과). editor_surface.rs:559-566 maintain_folds는 tab_size가 None(folding false)이면 기존 folds를 비우고, show_tokenized·show_tokenized_with_save_and_completion(1756·1848)은 `fold_controls: None, fold_commands: &[]`를 넘깁니다.

### 실패 시나리오

원격 파일 탭의 거터에 접기 chevron이 없고, 거터 클릭(3661 `if !has_folding`)과 접기 명령도 동작하지 않습니다. 복원된 접기 상태도 매 프레임 지워집니다. 사양 6.1절 D1 완료 조건 '찾기·바꾸기·미니맵·sticky·접기·괄호 ... remote-web에서 동작'과 다르고, QA D1은 3절에 접기의 원본 근거를 적고 5절에서 '실기 미확인'으로만 두어 비활성이라는 점이 드러나지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

editor_presentation_with_colors 또는 remote 호출부에서 `options.folding = editor_folding(document tier)`를 설정하고 fold_controls painter를 넘깁니다.

### 확인 명령 제안

editor_presentation_with_colors(theme, settings).options.folding 값을 단언하는 UI 검사를 추가하고 cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection 실행(현재 false임을 확인)

### 반증 검증 사유

presentation.rs:306-342 editor_presentation은 folding을 설정하지 않고 Default(false)에 맡깁니다. editor_presentation_with_colors(346-357)도 같습니다. remote-web src에는 folding 설정이 0건이고(rg), options.folding을 true로 두는 곳은 데스크톱 domains/editor.rs:6939-6942와 테스트뿐입니다. tests/editor_surface.rs:6956은 기본 Settings의 folding이 false임을 단언합니다. editor_surface.rs:2837-2845에서 has_folding=false이면 maintain_folds에 tab_size None이 들어가 접기가 동작하지 않고, show_tokenized_with_save_and_completion은 fold_controls None을 넘깁니다(1756). D1 QA는 접기의 원본 근거(62행)를 적고 실기 확인 항목(66·83행)으로만 두어 비활성이라는 사실이 드러나지 않습니다.

## editor-core-7 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1786`
- 제목: 편집한 프레임에서 구문 토큰이 버려지고, 키 입력마다 문법 컴파일과 문서 전체 토큰화를 다시 함

### 근거

browser-editor.rs:1786 ensure_tokens는 show 전에 현재 revision으로 토큰을 만듭니다. editor_surface.rs:2847 `let tokens = tokens(store).filter(|tokens| tokens.describes(&document));`는 입력 처리(2541-2800) 뒤에 실행되고, describes(164-167)는 `self.revision == document.revision`을 요구합니다. remote는 language: None(1753·1845)이라 데스크톱의 `language.syntax.follow_edits(store)`(5169) 같은 편집 추적이 없습니다. remote-domains/editor.rs:59-67은 build마다 `bundled_grammar_set`, `TokenTheme::from_resolved`, `TextmateTokenizer::new`, `style_table`을 새로 만들고, 72-85에서 모든 줄을 동기로 토큰화합니다(줄당 시간 한도 500ms, textmate-tokenizer.rs:30).

### 실패 시나리오

원격 TS 파일에 한 글자를 입력합니다. 그 프레임은 revision이 바뀌어 토큰이 거절되므로 문서 전체가 기본색으로 그려집니다(키마다 깜빡임). 다음 프레임은 다시 그릴 요청(view state 왕복 등)이 올 때까지 오지 않을 수 있습니다. 다음 프레임에는 TypeScript 문법 JSON 파싱과 정규식 컴파일, 수천 줄 토큰화가 UI 스레드에서 매 키 입력마다 반복되어 입력이 지연됩니다. QA D3 4절은 '큰 문서에서 첫 프레임이 느릴 수 있다'고만 적었습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

TextmateTokenizer·TokenStyleTable을 문서·테마 단위로 캐시하고 DocumentTokens::apply로 편집을 추적해 바뀐 줄부터 다시 토큰화합니다. 적어도 이전 토큰을 revision 불일치 프레임에도 쓰거나 변경 시 request_repaint를 요청합니다.

### 확인 명령 제안

HighlightedDocument::build를 1만 줄 TS 문서에 반복 호출해 시간을 재는 검사를 추가하고 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test syntax-d3 -- --nocapture 실행. 실기에서 입력 중 색 깜빡임 확인

### 반증 검증 사유

구조적 사실은 성립합니다. ensure_tokens(browser-editor.rs:1125-1146)는 show_file 시작에서만 revision 기준으로 재생성하고, 편집은 show 안에서 일어나므로 editor_surface.rs:2847 tokens.describes(&document)가 revision 불일치로 토큰을 버립니다. 편집 프레임은 기본색으로 그려집니다. language가 None(1753·1845)이라 follow_edits 같은 편집 추적이 없습니다. HighlightedDocument::build(remote-domains/editor.rs:54-94)는 revision이 바뀔 때마다 TextmateTokenizer::new·style_table 생성과 전체 줄 동기 토큰화를 합니다(bundled manifest 자체는 정적 캐시). 다음 프레임이 언제 오는지는 egui 재그리기 요청에 달려 있어 깜빡임 정도는 실기 확인이 필요합니다. D3 QA 59행이 revision 변경 시 캐시를 통째로 다시 만든다고 부분적으로 기록했지만 편집 프레임 토큰 폐기와 키 입력당 UI 스레드 비용은 적지 않았습니다.

## editor-core-8 (confirmed, medium, unwired)

- 위치: `native/taide-remote-web/src/browser-editor.rs:932`
- 제목: unbind_file이 제품 경로에서 호출되지 않아 닫은 파일 탭의 문서·view·토큰 캐시가 계속 남음

### 근거

browser-editor.rs:932-954 `pub fn unbind_file`의 src 안 호출자가 0건입니다(rg로는 tests/browser-probe만 나옴). 탭 닫기에 맞춰 files 바인딩을 정리하는 reconcile도 없습니다(reconcile_lsp_tabs만 있음). web-entry.rs:20-21은 MAX_DOCUMENTS 256, MAX_VIEWS 512입니다. QA D3 29행 'unbind_file은 캐시와 view state 기록을 지웁니다', 63행 '탭을 닫으면 unbind_file에서 지우지만'.

### 실패 시나리오

원격에서 파일 탭을 여러 개 열고 닫기를 반복합니다. 닫은 탭의 문서와 view가 store에 남고, token_cache(문서 전체 LineTokens와 ResolvedTheme 복제)와 바인딩도 남습니다. 서로 다른 파일 256개를 열면 이후 파일 열기가 EditorError::Capacity로 실패합니다. 닫은 파일도 bound 상태라 fs 이벤트 재읽기와 미러 쓰기 대상에 계속 들어갑니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

poll에서 snapshot의 열린 탭 집합과 files.bindings·untitled를 비교해 사라진 키에 unbind_file·unbind_untitled를 호출합니다.

### 확인 명령 제안

rg -n "unbind_file\(" /Users/hyunseokbyun/development/TAIDE/native/taide-remote-web/src (정의 1건만 나오는지 확인)

### 반증 검증 사유

unbind_file(browser-editor.rs:932)의 src 호출자는 0건이고 tests/browser-probe만 부릅니다. files.unbind·detach_view·release_document 호출 경로(files.rs:264-278·387-402·1128-1131)도 unbind_file 또는 FileViews 내부 경로를 통해서만 닿으며 탭 닫기에 맞춘 reconcile이 없습니다(reconcile_app_files·reconcile_lsp_tabs만 있음). token_cache·view_state_sent·view_state_restored 정리도 unbind_file 안에만 있습니다. web-entry.rs:20-21 한도 256/512가 있어 서로 다른 파일을 많이 열면 Capacity로 실패합니다. 이 미호출은 D1 이전(92c567c7^1)에도 있던 것이라 D3이 새로 만든 회귀는 아닙니다. D3 QA 29·63행이 정리되는 것처럼 쓴 점이 과장입니다.

## editor-core-9 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d2.md:26`
- 제목: QA D1~D3과 기능표가 연결되지 않은 경로를 연결됐다고 기록

### 근거

D2 QA 26행 'BrowserEditor::poll이 next_untitled_reads로 file_list_untitled_mirrors를 보내고 응답을 untitled_response로 적용합니다'와 기능표 798행 'poll은 untitled 미러 file_list_untitled_mirrors/file_mirror_untitled 전송·응답'은 사실과 다릅니다(editor-core-1). D2 QA 15행과 기능표 798행 'observe_untitled·layout_set_dirty를 연결'은 retain 때문에 실제로 전송되지 않습니다(editor-core-3). D3 QA 29·63행의 unbind_file 정리는 호출자가 없습니다(editor-core-8). D1 QA 34·36행과 기능표 797행 'show_presented_with_save ... save_requested를 보존'은 UI 출력까지만 맞고 제품 경로에서는 버려집니다(editor-core-2). D1 QA 3절은 접기 근거를 나열했지만 folding이 꺼져 있습니다(editor-core-6).

### 실패 시나리오

기능표 remote-editor-1~3은 partial이라도 '배선 완료, 실기만 남음'으로 읽힙니다. 실제로는 untitled 표시, untitled dirty, 파일 저장, 접기가 진입점에서 동작하지 않아, 실기 체크리스트만 보고 진행하면 결함이 가려집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

QA D1·D2·D3 문서와 기능표 797-799행의 해당 주장을 위 결함 기준으로 고치고, 미배선 항목을 partial 사유로 명시합니다.

### 확인 명령 제안

rg -n "untitled_response|unbind_file\(|save_prepared\(" /Users/hyunseokbyun/development/TAIDE/native/taide-remote-web/src

### 반증 검증 사유

D2 QA 26행은 poll이 untitled_response로 응답을 적용한다고 쓰지만 src에는 호출이 없습니다(editor-core-1). D2 QA 15행과 기능표 798행의 observe_untitled·layout_set_dirty 연결은 retain 때문에 실제로 나가지 않습니다(editor-core-3). D3 QA 63행의 '탭을 닫으면 unbind_file에서 지우지만'은 호출자가 없어 사실이 아닙니다(editor-core-8). D1 접기는 근거만 나열하고 folding이 꺼져 있다는 점은 적지 않았습니다(editor-core-6). 다만 D1 QA 87행이 Cmd+S를 실기 항목으로 두었고, 기능표 798행은 untitled 닫기·변환 시 정리를 남은 것으로 적었으며, 모든 항목이 partial로 표기되어 있어 일부 주장은 UI 출력까지만이라는 조건부 표현입니다. 핵심 주장 몇 곳은 코드와 어긋납니다.

## editor-core-10 (confirmed, medium, weak-test)

- 위치: `native/taide-remote-web/tests/untitled-d2.rs:51`
- 제목: untitled-d2 검사가 상태 기계 함수를 직접 호출해 BrowserEditor 배선 결함을 잡지 못함

### 근거

untitled-d2.rs:60-71은 `mirrors.untitled_sent(project.clone(), 7)` 뒤 `mirrors.untitled_response(7, ...)`를 테스트가 직접 호출하고 결과를 단언합니다. 실제 poll은 untitled_response를 부르지 않습니다. 188-194·209-222는 observe_untitled와 prepare_untitled를 직접 부르고, untitled dirty 전송(retain 이후)과 show_tab 경로는 다루지 않습니다. QA D2 49행은 이 8건 통과를 'untitled 표시·미러' 검증 근거로 씁니다.

### 실패 시나리오

배선이 전혀 없는 상태(editor-core-1, editor-core-3)에서도 8건이 모두 통과해, 'untitled 미러 읽기·쓰기 보존'이라는 테스트 이름과 달리 제품 흐름을 보장하지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

BrowserEditor 수준(또는 poll 응답 분기를 추출한 함수)에서 응답 seq를 흘려 untitled_ready가 true가 되고 dirty update가 나가는지 확인하는 검사를 추가합니다.

### 확인 명령 제안

cargo test --manifest-path /Users/hyunseokbyun/development/TAIDE/native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 (현재 통과하지만 배선 결함은 잡지 못함을 확인)

### 반증 검증 사유

tests/untitled-d2.rs:60-71은 mirrors.untitled_sent 뒤 테스트가 untitled_response를 직접 호출해 단언합니다. 188-194·209-222는 MirrorWrites와 FileViews 메서드를 직접 호출할 뿐 BrowserEditor poll 응답 체인이나 retain 이후 dirty 전송을 다루지 않습니다. 따라서 poll에 untitled_response가 없어도, retain이 untitled dirty를 지워도 8건이 모두 통과합니다. D2 QA가 이 8건을 untitled 표시·미러 검증 근거로 쓰는 점도 코드와 맞습니다.

## editor-core-11 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/browser-editor.rs:1015`
- 제목: untitled를 깨끗한 상태로 되돌리면 미러를 갱신하지 않아 지운 초안이 다시 복원됨

### 근거

browser-editor.rs:1015-1018 `if !snapshot.dirty { self.mirror_writes.settle_untitled(&project, &tab, false, self.mirror_time); continue; }`는 쓰기 없이 대기만 지웁니다. 원본 untitled-pane.tsx:91-110 handleChange는 변경마다 내용과 관계없이 debounce 뒤 mirrorUntitled를 보냅니다.

### 실패 시나리오

새 untitled에 'secret'을 입력하면 500ms 뒤 미러에 'secret'이 저장됩니다. 이어서 Undo로 빈 상태(저장 시점 revision)로 돌아가면 dirty가 false가 되어 미러 쓰기가 생략되고 서버 미러에는 'secret'이 남습니다. 새로고침하거나 다시 연결하면 지운 내용이 초안으로 복원됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

untitled는 dirty 여부와 관계없이 마지막 내용을 쓰거나, 깨끗해지면 file_clear_untitled_mirror를 보냅니다.

### 확인 명령 제안

FileViews+MirrorWrites로 입력 → commit → undo 뒤 ready_untitled/prepare_untitled 결과를 확인하는 검사를 추가해 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 실행

### 반증 검증 사유

flush_untitled_writes(browser-editor.rs:1015-1018)는 snapshot.dirty가 false이면 쓰기 없이 settle_untitled(false)로 대기만 지웁니다(mirror-writes.rs:229-231). 원본 untitled-pane.tsx handleChange(91-110)는 내용과 무관하게 매 변경마다 미러를 쓰고 dirty를 되돌리지 않습니다. store.restore_untitled(store.rs:830-853)는 draft가 있으면 requires_save=true라 dirty가 유지되지만, draft 없이 새로 연 untitled에 입력한 뒤 undo로 저장 시점 revision에 돌아가면 dirty=false가 되어 미러에 지운 내용이 남습니다. 시나리오는 성립하나 조건이 좁아 low입니다.

## editor-core-12 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/mirror-writes.rs:581`
- 제목: retry가 untitled 미러 실패를 지우지 않아 재연결·재시도 뒤에도 Failed가 남음

### 근거

mirror-writes.rs:581-592 `retry`는 `self.entries`와 cleanups만 초기화하고 `self.untitled`는 건드리지 않습니다. 594-604 `disconnected`는 revision이 있는 untitled 항목에 failure=Closed를 넣고, 628-645 flush_status는 untitled failure가 있으면 Failed를 돌려줍니다. browser-editor.rs:905-918 retry_mirror_writes도 mirror_writes.retry만 부릅니다.

### 실패 시나리오

untitled 입력 직후(500ms 안에) 연결이 끊기면 failure=Closed가 기록됩니다. 다시 연결한 뒤 사용자가 재시도해도 초안은 전송되지 않고 flush_status는 계속 Failed입니다. 사용자가 그 탭을 다시 편집해야만(observe_untitled가 failure를 지움) 회복됩니다. QA D2는 '자동 재시도 없음'만 적었고, 수동 재시도도 효과가 없다는 점은 적지 않았습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

retry에서 untitled 항목의 failure도 지우고 revision이 있으면 due를 now로 둡니다.

### 확인 명령 제안

MirrorWrites에 observe_untitled → disconnected → retry 뒤 ready_untitled가 비어 있는지 단언하는 검사를 추가해 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test untitled-d2 실행

### 반증 검증 사유

mirror-writes.rs:581-592 retry는 entries와 cleanups만 초기화하고 untitled는 건드리지 않습니다. disconnected(594-604)는 revision이 있는 untitled에 failure=Closed를 넣고 flush_status(628-645)는 untitled failure가 있으면 Failed를 반환합니다. observe_untitled(156-179)만 failure를 지웁니다. browser-editor.rs:905-918 retry_mirror_writes도 mirror_writes.retry만 호출하므로 재시도로 복구되지 않습니다. low로 유지합니다.

## editor-core-13 (confirmed, low, rule-bypass)

- 위치: `native/taide-native-ui/src/editor_surface.rs:449`
- 제목: 비-host 대체 분기 41곳을 cfg(any())로 남겨 컴파일되지 않는 죽은 코드가 됨

### 근거

editor_surface.rs:449·704·748·755·1611·1893·2100·2111·2130·2196·2199·2231·2332·2440·2453·2459·2461·2463·2541·2545·2668·2685·2688·2700·3125·3138·3283·3305·3449·3622·3649·3701·3734·3810·3981·3993·3996·4031·4098·4563·4752에 `#[cfg(any())]`가 있습니다. diff 기준으로 모두 기존 `#[cfg(not(feature = "native-host"))]`를 그대로 바꾼 것이고, host 분기는 게이트만 지웠습니다.

### 실패 시나리오

데스크톱(native-host)의 동작은 전후가 같습니다(host 분기 컴파일, 대체 분기 제외). wasm도 host 경로를 쓰므로 빠진 기능은 없습니다. 다만 41곳의 코드가 어떤 빌드에서도 컴파일되지 않는 채 남아 타입 검사를 받지 않고, 이후 수정 때 실제 경로로 오인될 수 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

cfg(any()) 분기 41곳을 삭제합니다.

### 확인 명령 제안

rg -c "cfg\(any\(\)\)" /Users/hyunseokbyun/development/TAIDE/native/taide-native-ui/src/editor_surface.rs

### 반증 검증 사유

editor_surface.rs에서 cfg(any())는 rg 기준 정확히 41곳이며 인용한 줄과 일치합니다. 컴파일되지 않는 죽은 분기가 남은 것은 사실입니다. 다만 D1 QA 10·73행이 의도적 선택으로 기록했고(대체 분기가 host 경로와 같은 이름을 정의해 동시에 컴파일 불가, 기존 최소 경로와 동작이 완전히 같지는 않음), 데스크톱 동작에는 영향이 없습니다. 코드 위생 문제로 low입니다.

## clippy-native-1 (confirmed, low, rule-bypass)

- 위치: `native/taide-native-ui/src/editor_surface.rs:449`
- 제목: HEAD에 영구 비컴파일 #[cfg(any())] 잔재 41곳(범위 밖 커밋 a9a52c87 도입)

### 근거

HEAD에서 `git grep -c "cfg(any())" HEAD -- native`는 editor_surface.rs 41곳, editor-geometry.rs 3곳, retained/tests/retained.rs 1곳입니다. 예: editor_surface.rs:449-450 `#[cfg(any())] let regions = fallback();`, :2100 `#[cfg(any())] editor_keymap: impl FnMut(...)`, :2111-2112 `#[cfg(any())] editor_keymap,`, editor-geometry.rs:270-284 `#[cfg(any())] let tokens = None;` / `let foreground = ...` / `let is_syntax_highlighted = true;`. clippy-native 범위 62694902..9a10c051 에는 `cfg(any())`가 없었고(`git grep -c "cfg(any())" 9a10c051 -- native`는 retained.rs 1곳뿐), `git log -S"cfg(any())"`는 이를 a9a52c87 `feat(native): 편집기 host 게이트 해소 1단계`가 도입했다고 가리킵니다.

### 실패 시나리오

`#[cfg(any())]`는 항상 거짓이라 붙은 코드가 컴파일·clippy 대상에서 영구히 빠집니다. 구 non-native-host 경로가 죽은 채로 남아 시그니처가 바뀌어도 컴파일 오류가 나지 않고 썩습니다. clippy-native 정책(검사기 우회 금지, 쓰이지 않게 된 코드는 함께 삭제)과 게이트의 `-D warnings`가 이 코드에는 효력이 없습니다. 이 범위의 변경은 아니므로 해당 커밋을 맡은 검토 영역에서 다룰 항목입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

#[cfg(any())] 분기와 그에 딸린 미사용 인자·지역 변수를 삭제하고, 비-native-host 경로가 실제로 필요하면 실제 feature cfg로 되돌립니다.

### 확인 명령 제안

git -C /Users/hyunseokbyun/development/TAIDE grep -n "cfg(any())" HEAD -- native 로 목록을 만들고, 남은 사용처가 없으면 해당 분기를 삭제한 뒤 cargo clippy --manifest-path native/taide-native-ui/Cargo.toml --all-targets --no-deps -- -D warnings 를 다시 돌립니다.

### 반증 검증 사유

사실 관계는 모두 직접 확인했습니다. `git grep -c "cfg(any())" HEAD -- native`를 돌리면 editor_surface.rs 41곳, editor-geometry.rs 3곳, retained/tests/retained.rs 1곳이 나옵니다. 같은 명령을 9a10c051에서 돌리면 retained.rs 1곳뿐이라, clippy 범위(62694902..9a10c051)의 변경이 아닙니다. `git log -S` 결과 도입 커밋은 a9a52c87(2026-12-04 17:55, D1 1단계)입니다. 인용한 줄도 맞습니다. editor_surface.rs:449-450 `let regions = fallback();`, :2100·:2130은 `editor_keymap` 인자, :2111-2112, editor-geometry.rs:270-284입니다. `#[cfg(any())]`는 항상 거짓이라 이 41+3개 분기는 컴파일·clippy·`-D warnings` 어디에도 들어가지 않는 죽은 코드입니다. 다만 이 선택은 문서에 의도로 적혀 있습니다. docs/PROCESS.md:86은 '비-host 대체 41곳은 cfg(any())로 위치 보존'이라고 쓰고 있습니다. docs/quality-assurance/2026-12-04-native-lane-rw-editor-d1.md:10은 대체 분기가 host 경로와 같은 이름을 정의해 동시에 컴파일할 수 없다는 사유를, 같은 파일 :73은 non-host 최소 경로와 동작이 완전히 같지 않다는 위험을 적고 있습니다. 동작 차이는 이미 기록돼 있으니, 이 finding에서 성립하는 것은 '쓰이지 않게 된 코드는 지운다'는 규칙 위반과 시간이 지나며 코드가 썩을 위험뿐입니다. 런타임 동작에는 영향이 없으므로 심각도 low는 적절합니다. 검토자 말대로 이 항목은 clippy 영역이 아니라 a9a52c87(rw-editor D1) 검토 영역으로 넘겨야 합니다. 정리할 때 확인할 명령: `git -C /Users/hyunseokbyun/development/TAIDE grep -n "cfg(any())" HEAD -- native` 출력에 나온 분기를 삭제한 뒤 `cargo clippy --manifest-path native/taide-native-ui/Cargo.toml --all-targets --no-deps -- -D warnings`와 `--no-default-features` 빌드를 각각 돌립니다.

## moved-code-7 (confirmed, low, rule-bypass)

- 위치: `native/taide-native-ui/src/editor_surface.rs:449`
- 제목: native-host 게이트 제거 중 `#[cfg(any())]`로 죽은 분기 48곳 남김

### 근거

editor_surface.rs와 editor-geometry.rs의 `#[cfg(not(feature = "native-host"))]`를 일괄 치환해 `#[cfg(any())]`로 만들었습니다. grep 위치: editor_surface.rs:449,704,748,755,1611,1893,2100(`#[cfg(any())] editor_keymap: impl FnMut(...)` 인자),2111,2130,2196,2199,2231,2332,2440,2453,2459,2461,2463,2541,2545,2668,2685,2688,2700,3125,3138,3283,3305,3449,3622,3649,3701,3734,3810,3981,3993,3996,4031,4098,4563,4752, editor-geometry.rs:270,281,283.

### 실패 시나리오

`cfg(any())`는 항상 false라 대체 분기와 함수 인자가 영원히 컴파일·타입검사되지 않습니다. 이 항목은 금지 패턴 목록에 직접 들어 있습니다. 이후 시그니처가 바뀌어도 죽은 코드는 오류 없이 낡아 가고, 읽는 사람은 두 분기가 모두 유효하다고 오해합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`#[cfg(any())]`가 붙은 항목과 인자를 삭제하고 native-host 경로만 남깁니다.

### 확인 명령 제안

grep -rn "cfg(any())" native/taide-native-ui/src 결과가 0건이 되고 cargo check -p taide-native-ui --features native-host, 그리고 wasm32 check가 모두 통과하는지 확인합니다.

### 반증 검증 사유

rg -c 결과 `cfg(any())` 는 editor_surface.rs에 41곳, editor-geometry.rs에 3곳으로 모두 44곳입니다. finding의 48곳은 수가 약간 과합니다. 2100행과 2130행처럼 함수 인자에도 붙어 있습니다. `git log -S` 로 보면 도입 커밋은 구간 내 a9a52c87입니다. D1 QA(2026-12-04-native-lane-rw-editor-d1.md:10,73)와 PROCESS.md:89는 '위치 보존' 목적이라고 의도를 기록했습니다. 그래서 숨겨진 결함은 아니고, 말한 '금지 패턴 목록'도 docs에서 찾지 못했습니다. 그래도 항상 false인 cfg 아래 대체 분기가 영구히 타입검사되지 않는다는 사실은 성립합니다. 전역 규칙인 '내 변경으로 쓰이지 않게 된 코드는 함께 지운다'에도 어긋납니다. 런타임 영향이 없으므로 low입니다.

## moved-code-8 (confirmed, low, correctness)

- 위치: `native/taide-native-editor/src/find.rs:592`
- 제목: wasm32 기본 시계가 항상 0이라 기본 진입점의 검색 제한 시간이 무효

### 근거

find.rs:592-595 `#[cfg(target_arch = "wasm32")] pub(crate) fn default_clock() -> impl Fn() -> Duration { || Duration::ZERO }`. find_matches·find_next·find_previous·replacement_edits(find-replacement.rs:240-253)는 모두 이 기본 시계로 SearchBudget을 만듭니다. SearchBudget::expired는 `(self.now)().saturating_sub(self.started) >= timeout`이라 시계가 상수면 timeout이 0일 때만 만료합니다.

### 실패 시나리오

wasm32에서 기본 함수(`find_matches(.., Some(FIND_SEARCH_TIMEOUT))`)를 호출하면 제한 시간이 끝내 만료되지 않습니다. 병적인 정규식이나 큰 문서에서 브라우저 탭이 멈출 수 있습니다. 현재 UI의 editor-find.rs 호출 3곳은 web_time 시계를 넘기는 `_with` 변형을 써서 가려져 있고, 이후 새 호출이 기본 함수를 쓰면 드러납니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

wasm32 기본 시계를 web_time 기반으로 하거나, wasm32에서는 기본 변형을 노출하지 않아 `_with`만 쓰게 합니다.

### 확인 명령 제안

wasm32 대상 단위 검사 또는 코드 검토로 `find_matches(.., Some(Duration::from_millis(1)))`가 무한히 도는 입력에서 만료되는지 확인합니다.

### 반증 검증 사유

find.rs:592-595의 wasm32 default_clock은 `|| Duration::ZERO` 입니다. SearchBudget::expired(575-578)는 now()-started >= timeout으로 판정하므로, 시계가 상수면 timeout이 0일 때만 만료됩니다. find_matches(185), find_next(265), find_previous(346), replacement_edits(find-replacement.rs:243)가 이 시계를 씁니다. 다만 rg로 찾아보니 현재 wasm 빌드 경로의 호출자인 UI editor-find.rs(220, 468, 599)는 모두 `_with` 변형을 쓰고, remote-web에는 기본 변형 호출이 없습니다. 기본 변형 호출은 앱(editor-highlights.rs, editor-selection-highlight.rs) 같은 데스크톱 전용 코드에만 있습니다. 따라서 지금은 도달하지 않는 잠재 함정이고 low가 맞습니다.

## test-quality-5 (confirmed, low, rule-bypass)

- 위치: `native/taide-native-ui/src/editor_surface.rs:449`
- 제목: cfg(any()) 로 컴파일에서 영구 제외한 죽은 코드 44곳을 새로 들여옴

### 근거

기준 커밋 62694902 에는 cfg(any()) 가 0건이고 HEAD 에는 editor_surface.rs 41곳(449, 704, 748, 755, 1611, 1893, 2100, 2111, 2130, 2196 등)과 editor-geometry.rs 3곳(270, 281, 283)이 있습니다. 기존 #[cfg(not(feature = "native-host"))] 대체 분기를 #[cfg(any())] 로 바꿔 항상 거짓으로 만들었습니다. 예: editor_surface.rs:449-450 `#[cfg(any())] let regions = fallback();`, 2100 과 2130 은 함수 매개변수에 #[cfg(any())] 가 붙어 있습니다. 기능표 remote-editor-1 은 41곳만 적고 editor-geometry 3곳은 언급이 없습니다. 04 규칙 문서 1.3과 1.4(내 변경으로 쓰이지 않게 된 코드는 함께 지운다)와 comments.md 1.2(쓰지 않게 된 코드를 보관하지 않는다)에 어긋납니다.

### 실패 시나리오

컴파일되지 않는 분기라 이후 시그니처가 바뀌어도 어떤 검사도 이를 잡지 못하고, 독자는 살아 있는 대체 경로로 오해합니다. cargo clippy 와 cargo test 모두 이 코드를 보지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

죽은 대체 분기와 매개변수를 삭제합니다.

### 확인 명령 제안

git -C <repo> grep -c 'cfg(any())' HEAD -- native 로 개수를 재고, 제거 후 cargo check --manifest-path native/taide-native-ui/Cargo.toml 및 remote-web wasm32 check 가 그대로 통과하는지 확인합니다.

### 반증 검증 사유

git grep -c 결과 기준 62694902 에서는 native 에 cfg(any()) 가 retained.rs 1건뿐입니다. 3b5fdeef 에서는 editor_surface.rs 41건과 editor-geometry.rs 3건(270, 281, 283)이 새로 생겼습니다. editor_surface.rs:449-450 `#[cfg(any())] let regions = fallback();` 처럼 항상 컴파일에서 빠지는 분기입니다. 기능표 797행(remote-editor-1)에는 41곳을 cfg(any()) 로 뺐다고 적혀 있지만 editor-geometry 3곳은 없습니다. 런타임 영향이 없는 죽은 코드라 심각도는 low 로 낮춥니다.

## test-quality-12 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/tests/untitled-d2.rs:198`
- 제목: untitled 쓰기 디바운스 검사가 이름과 달리 마지막 내용만 한 번 준비하는지 확인하지 않고 import 를 살리려 let _ 로 채움

### 근거

untitled-d2.rs:198-224 untitled_쓰기_디바운스는_마지막_내용을_한_번만_준비한다 는 observe_untitled 를 한 번만 부르고 ready_untitled(ZERO) 가 비었고 ready_untitled(DEBOUNCE) 가 한 건임을 본 뒤 prepare_untitled 한 번의 call 만 확인합니다. 여러 번 편집해 마지막 revision 만 남는지, 준비 뒤 같은 항목이 다시 ready 에 오르지 않는지는 없습니다. 223행 `let _ = InvokeError::Closed;` 는 미사용 import 경고를 지우려는 군더더기입니다.

### 실패 시나리오

observe_untitled 가 debounce 를 누적하거나 prepare 후 due 를 지우지 않는 회귀가 생겨도 통과합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

사례를 보강하고 223행과 미사용 import 를 제거합니다.

### 확인 명령 제안

observe_untitled 를 서로 다른 revision 으로 두 번 부르고 DEBOUNCE 후 ready 가 한 건, prepare 후 ready 가 비는지, content 가 마지막 값인지 단언합니다.

### 반증 검증 사유

tests/untitled-d2.rs:198-224 는 observe_untitled 를 한 번만 부르므로, 여러 revision 중 마지막만 남는지와 prepare 뒤 ready 가 비는지를 보지 않습니다. 223행 `let _ = InvokeError::Closed;` 는 이 파일에서 InvokeError 를 쓰는 유일한 곳(9행 import, 223행)으로, 미사용 import 경고를 막는 군더더기입니다.
