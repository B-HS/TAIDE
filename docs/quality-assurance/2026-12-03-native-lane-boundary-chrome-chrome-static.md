# boundary-chrome lane 1/2 chrome-static: 텍스트 편집기 탭 내용 전체 fallback과 문서를 바꾸지 않는 chrome의 경계 안 그리기 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · lane `lane/boundary-chrome`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-chrome`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-chrome`) · 근거: 메인 채택 결정(2026-12-03 lane 지시 1~7), `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, `2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 3.3·7.1절, `2026-12-01-native-lane-boundary-2-tab-contents-b.md` 3~7절, `2026-11-30-native-lane-boundary-editor-boundary.md`

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능, 이 묶음 전 partial).
- 이 묶음(chrome-static): (1) 텍스트 편집기 탭(File·Untitled·AppFile, Markdown 분할 미리보기 포함)의 fallback을 탭 내용 전체로, (2) 문서를 바꾸지 않는 chrome(브레드크럼, 읽기 전용·충돌·유니코드 배너, Markdown toolbar·영역 나누기·미리보기, Git footer)의 그리기를 그 pane의 `(Region::EditorArea, pane instance)` 경계 안으로 옮기고 결과를 지역 출력으로 돌려 그리기가 끝났을 때만 적용.
- 하지 않은 것(다음 묶음 chrome-dynamic): 찾기 위젯, context menu, 색 선택기, 링크 hover·입력, 안내 말풍선, 본문 위 장식 paint(3절 표). 다른 lane: boundary-popups(본문 적용 단계의 peek·popup), boundary-diff(Diff·ClaudeDiff·파일 이력 diff 본문, `show_surface`).
- 기능표 shell-12·commands-ui-82 행과 `docs/handoff` 영역 문서는 lane 지시대로 고치지 않았습니다(세 lane 병합 뒤 메인 갱신). 8절에 판정 제안을 적습니다.

## 2. 원본 동작 근거

- `src/widgets/app-shell/project-shell.tsx` 150-160: 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. `src/shared/ui/error-boundary.tsx`: 재시도는 새 mount(컴포넌트 지역 상태가 사라지고 store는 남음). React 경계는 render 오류만 잡고 이벤트 handler 오류는 잡지 않습니다.
- `src/widgets/editor-pane/editor-pane.tsx` 534-561: `BreadcrumbsBar`, 읽기 전용 문구(535-538), `ConflictBanner`(540-546), Markdown toggle(548-561)이 같은 `EditorPane` 안에 있고 499-505에서 편집기와 `MarkdownPreview`, 439-442에서 `BlameFooterBar`를 그립니다. 그래서 이 chrome의 render 오류도, 본문 render 오류도 같은 편집기 영역 경계가 `EditorPane` 전체를 fallback으로 바꿉니다.
- 지역 상태(재시도 뒤 처음 값): Markdown 미리보기 표시 `useState(false)`와 미리보기 원본(`use-editor-markdown-preview.ts` 12-13), 분할 크기(react-resizable-panels 기본값), blame overlay·blame 줄(`use-editor-blame.ts` 30-34), hunk 버림·충돌 대화상자·비교 요청(`use-editor-git-gutter-and-conflicts.ts` 53-56). 유니코드 배너 닫힘과 끈 종류는 창 단위 편집기 설정(Monaco `unicodeHighlighter`)이라 store와 같은 쪽입니다.

## 3. 조사 표: `show_document`의 그리기 호출, 경계 안과 밖

verdict QA 3.3 형식입니다. 이번 묶음이 바꾼 행에 "(이번)"을 붙였습니다. 표는 `domains/editor.rs` `show_document`/`show_mounted_document` 전체를 읽고 만들었습니다(지시 목록에 없던 "본문 위 장식 paint"와 "충돌 비교 대화상자"를 더함).

| 지점 | 입력 단계(경계 밖) | 그리기 단계 | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| (이번) fallback 중인 탭 내용 | 없음(입력·chrome·본문 모두 건너뜀) | 탭 내용 rect 전체에 fallback(`AreaStage`) | 없음 | 경계 안 |
| view 붙이기·view 상태 복원·들여쓰기 설정·snapshot | `attach_view`, `editor_view_state.restore`, `configure_indentation` | | | 입력(그리기 아님) |
| (이번) 브레드크럼 | 없음 | `paint_breadcrumbs`: store·심볼·tree 읽기, 막대 view 상태(`Bar`)와 아이콘 cache만 바꿈 | `apply_breadcrumbs`: focus·`FocusPane`, `RevealBreadcrumbTree`·`OpenBreadcrumbFile` 명령, 심볼 reveal 예약 | 경계 안(조각 `breadcrumbs`) |
| (이번) 읽기 전용·충돌(복원)·유니코드 배너 | 유니코드 표시 cache(`unicode_highlight.display`), 링크 표시 cache | 문구, `conflict_banner::show`, `unicode_highlight.show_banner`(`&self`) | `banner_actions`, `apply_banner`(끄기·닫기) | 경계 안(조각 `banners`) |
| (이번) Markdown toolbar·영역 나누기 | 없음 | `toolbar`·`regions`: 그 pane 항목(toggle, 분할 비율, divider 키)만 바꿈 | 없음(view 소유 상태, panic이면 discard가 항목 제거) | 경계 안(조각 `markdownToolbar`) |
| 문서 편집·찾기 명령·reveal·peek 탐색 | `reveals.consume`, `document_edits` 실행, `apply_document_edits_with_cursor`, `find.execute` | | | 입력(그리기 아님) |
| 찾기 위젯 | 위젯 안에서 섞임(`&mut EditorStore`로 바꾸기) | 경계 밖 | 섞임 | 밖(다음 묶음) |
| 본문 | 키·IME·클립보드·명령 편집 | `show_request_bounded` 그리기 closure | 뷰 상태·표시 cache·peek·popup | 경계 안(앞 lane). peek·popup은 boundary-popups |
| (이번) Markdown 미리보기 | `editor_markdown.prepare`: 원본 갱신(지연)·이미지 적재 시작과 완료 수거 | `editor_markdown.paint`: 그 pane 미리보기 view 상태(스크롤 요청·block 위치)와 이미지 표시 cache | 링크 명령 | 경계 안(조각 `markdownPreview`) |
| (이번) Git footer·blame overlay·gutter lane·hunk/충돌 대화상자 | 없음 | `paint_git_editor`(연관 함수, `&EditorStore`·`&git::State`만 받음) | `apply_git_editor`: lane press·hunk 답·충돌 동작 intent, `ShownEditor`(Git 읽기 관찰) | 경계 안(조각 `gitFooter`) |
| Git 충돌 비교 대화상자 | | `show_conflict_compare` → `show_surface`(side 편집기가 `&mut EditorStore`) | `CloseConflictCompare` | 밖. 적용 단계에서 그림(boundary-diff의 `show_surface` 단계 분리 뒤 이동 가능) |
| context menu | | `editor_context_menu::show`(`&mut` store·명령) | 메뉴 열림 focus | 밖(다음 묶음) |
| 본문 위 장식 paint(문서 하이라이트·유니코드·링크 표시, 값 바꾸기 외곽선) | | `display.paint`, `rect_stroke`(읽기 전용) | | 밖(다음 묶음, 읽기 전용이라 조각으로 옮기기만 하면 됨) |
| 색 선택기 | | `colors.show`(`&mut` store로 값 바꾸기) | | 밖(다음 묶음) |
| 안내 말풍선 | `message.open`(읽기 전용 시도) | `message.show` | | 밖(다음 묶음) |
| 링크 입력·hover | `links.input`, `OpenLink`·클립보드 명령 | `on_hover_ui`(유니코드·링크 설명) | `reveal_own`(선택), 링크 명령 | 밖(다음 묶음) |
| 관찰·keymap 대상·focus·변경 보고 | | | inlay·view 상태·code lens·선택 범위·IDE 선택·하이라이트·코드 동작 관찰, `keymap_targets`, `report_document_change` | 적용(그리기 아님) |

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/error-boundary.rs`: lane 지시의 `inject_paint_panic_at`·`paint_point_at` 두 함수를 `fn paint_point` 바로 뒤에 글자 그대로 추가했습니다(세 lane 공통).
- 그 밖의 UI 파일은 바꾸지 않았습니다(`editor_surface.rs` 포함).

### 4.2 앱(`native/taide-native-app`)

- `src/domains/editor.rs`
    - `State.document_mounts: HashMap<PaneId, u64>`(`editor_area` 다음 줄): pane마다 텍스트 편집기 탭 내용이 재시도로 새로 mount된 횟수.
    - `show_document`(새 진입): 그 pane 경계가 fallback이면(`error_boundary::is_fallback_shown`) 탭 내용 rect 전체에 `AreaStage`로 fallback만 그리고 끝냅니다(입력·chrome·본문 없음). 아니면 `ui.new_child(UiBuilder::new().id_salt((DOCUMENT_MOUNT_SALT, mount)))`로 만든 자식 ui에서 기존 본체(`show_mounted_document`로 이름만 바꿈)를 실행하고 커서를 그 min_rect 뒤로 옮깁니다. 자식 ui는 같은 max_rect·layout·clip이라 배치는 같고, 이 ui에서 만든 id(본문 `InputState`, 브레드크럼 막대, Markdown 미리보기 스크롤, 배너 버튼)가 mount 번호로 바뀝니다.
    - `show_mounted_document`: 조각마다 `error_boundary::catch_outside(&context, (Region::EditorArea, area.instance), || { 그리기; paint_point_at(조각 이름); 출력 })`를 부르고, `None`(panic이나 fallback)이면 그 pass를 멈춥니다. 본문 앞 조각(브레드크럼, 배너, Markdown toolbar)은 본문 입력 전이라 그대로 `return`, 본문 뒤 조각(Markdown 미리보기, Git footer)은 `show_request_bounded`의 `None` 처리와 같이 입력 단계 편집이 있으면 `report_document_change`를 부른 뒤 `return`합니다. Markdown 미리보기와 Git footer 그리기는 본문 바로 뒤(앱 쪽 본문 적용 블록 앞)로 옮겼고, 모든 조각과 본문이 끝난 뒤 함수 끝에서 브레드크럼·배너·유니코드 배너·Markdown 명령·Git 출력을 적용합니다. `show_request_bounded` 호출식과 인자, 그 `None` 블록은 그대로입니다.
    - `close_pane_widgets`(편집기 영역 discard와 영역 단위 discard가 함께 씀): `document_mounts`를 올리고 `editor_markdown.remount(pane)`, `breadcrumbs.remount(pane)`를 부릅니다.
    - 주입 지점 이름 상수 5개(`BREADCRUMBS_PAINT_POINT` 등, `cfg(any(test, feature = "inspection"))`).
- `src/domains/explorer_search.rs`: `show_breadcrumbs`를 `paint_breadcrumbs`(막대 그리기, 출력 `BreadcrumbsPaint { is_focused, actions }`)와 `apply_breadcrumbs`(기존 focus·명령·reveal 처리 그대로)로 나눴습니다. 막대 id는 `Id::new(..)` 대신 같은 값의 `ui.make_persistent_id(..)`라 mount 번호를 따릅니다.
- `src/breadcrumbs.rs`: `Views::remount(pane)`(그 pane의 막대 항목 제거, 열린 메뉴는 그려지지 않은 pass 끝에 egui가 닫음).
- `src/editor-markdown.rs`: `show`를 `prepare`(입력: 원본 갱신·지연, 이미지 적재 시작과 수거)와 `paint`(미리보기 그리기, 링크 명령을 돌려줌)로 나눴습니다. `remount(pane)`(그 pane 항목 제거: toggle·분할·원본), 검사용 `is_enabled`. `paint`는 원본이 없으면 `expect` 대신 빈 출력으로 돌아갑니다(경계 안 그리기에서 불필요한 panic 방지).
- `src/editor-unicode-highlight.rs`: `show_banner`를 `&self`로 바꾸고 `BannerChoice { Disable, Close }`를 돌려주며, `apply_banner`가 기존 끄기(`disable`)와 닫힘 기억을 적용합니다. 닫힘 기억은 (문서, 창) 단위로 다른 pane과 공유하는 상태라 그리기에서 바꾸지 않습니다.
- `src/git-editor.rs`(`domains::git::editor`): `show_git_editor`를 `paint_git_editor`(연관 함수, store·git 상태·locale을 공유 참조로만 받음, 출력 `GitEditorPaint { pressed, hunk_discard, conflict }`)와 `apply_git_editor`(intent, `ShownEditor`, 충돌 비교 대화상자)로 나눴습니다. `ShownEditor`의 커서 줄은 이전처럼 적용 시점의 선택으로 셉니다. `show_conflict_compare`는 바꾸지 않았습니다.

## 5. 다음 묶음이 따라 할 공용 형태

1. 조각을 경계에 합류시키는 방법: `show_mounted_document` 안에서 `let Some(출력) = taide_native_ui::error_boundary::catch_outside(&context, boundary, || { let value = 그리기(ui, &store 읽기, view 소유 상태); #[cfg(any(test, feature = "inspection"))] taide_native_ui::error_boundary::paint_point_at(&context, 조각_PAINT_POINT); value }) else { 멈춤 };`. `boundary`는 함수 앞에서 `editor_area`로 만든 `(Region::EditorArea, area.instance)`입니다. `catch_outside`는 fallback 중이면 실행하지 않고, panic이면 그 instance 실패로 기록하고 `request_discard`하므로 셸의 `is_failed` 뒤 `discard_editor_region`이 불립니다.
2. 멈추는 법: 본문 앞 조각은 `return Ok(())`. 본문 뒤 조각은 `let is_edited = document_revision(self.store) != revision_before_editor; if is_edited || edited || find_edited || self.changed_documents.contains_key(&document) { self.report_document_change(tab, document, view)?; } return Ok(());`(본문 panic 경로와 같음). 조각을 하나 더하면 Markdown 미리보기·Git footer처럼 앞 조각이 `Some`일 때만 실행하고, 실패 확인은 한 곳에서 합니다.
3. 지역 출력 구조: 조각 그리기 함수는 공유 상태를 `&` 참조로만 받고(`paint_git_editor`처럼 연관 함수로 두면 타입이 지킴), 동작은 작은 구조체·enum(`BreadcrumbsPaint`, `GitEditorPaint`, `BannerChoice`, `Option<BannerAction>`, `Vec<HostCommand>`)으로 돌려줍니다. 함수 끝 적용 블록이 원래 순서대로 실행합니다. view 소유 상태(Markdown toggle·분할, 브레드크럼 메뉴)는 그리기에서 바꿔도 되고, discard(`close_pane_widgets`)에서 그 pane 항목을 지워 새 mount로 만듭니다.
4. egui 기억: `show_document`의 자식 ui id가 `document_mounts`로 바뀌므로 ui에서 파생한 id는 자동으로 새 mount입니다. `egui::Id::new(..)`로 만든 절대 id(예: Markdown divider `("markdown-divider", key)`, Git 대화상자 id)는 바뀌지 않으니 새 조각에서 기억이 남으면 안 되는 id는 `ui.make_persistent_id`로 만듭니다.
5. 주입 지점 이름(`domains::editor`의 상수, 검사는 `inject_paint_panic_at(&context, Region::EditorArea, egui::Id::new(&pane), 이름)`): `breadcrumbs`, `banners`, `markdownToolbar`, `markdownPreview`, `gitFooter`. 본문은 기존 `inject_paint_panic`(UI 그리기 closure의 `paint_point`).

## 6. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-chrome`를 붙였습니다(아래 표에서는 생략). 앱 lib 검사는 `--test-threads=2`입니다.

| 명령 | 결과 |
| --- | --- |
| 앱 `cargo check --lib`(구현 직후, 빈 target에서 처음 빌드) | 통과, 경고는 기존 것뿐 |
| 앱 lib `tab_boundary_tests`(첫 실행) | 14 중 12 통과. 실패 2는 검사 코드 문제: 브레드크럼 경로 조각의 접근성 이름이 `breadcrumbs.dropdownAriaLabel: sub`인데 `sub`로 찾음, Markdown 검사가 panic frame 직후 `body_rect`를 읽어 egui가 버린 첫 pass의 응답을 봄(앞 묶음 앱 파일 검사처럼 다음 frame에서 단언하도록 고침) |
| 앱 lib `tab_boundary_tests`(둘째 실행, Markdown 링크 단언 추가 뒤) | 13 통과, 1 실패: egui `Label`은 글자를 AccessKit label이 아니라 value로 내보내 링크를 찾지 못함(검사용 `text_rect` helper로 고침). 이어 그 검사 단독 실행 통과 |
| 앱 lib `application::domains::editor:: application::markdown_tests application::domains::git::editor_tests breadcrumb error_boundary string_audit editor_markdown editor_unicode git_gutter` | 135 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음) |
| `cargo fmt -- --check`(앱) | 새 코드의 rustfmt 차이(검사 코드, `breadcrumbs.rs` 1곳, `git-editor.rs` 1곳)를 Edit로 고친 뒤 통과. `show_mounted_document` 안 긴 식은 rustfmt가 손대지 않는 기존 형태 그대로 |
| `cargo fmt -- --check`(UI) | 지시대로 글자 그대로 넣은 두 함수만 차이(10절 1) |
| 앱 `cargo check --all-targets --message-format short` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 `cargo check --lib --features inspection` | 통과, 경고는 기존 것 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 `tests/workbench.rs` 2248 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 기존 dead code |
| `cargo build --example native-lsp-mock` | 통과(LSP 검사용) |

| 앱 lib 넓은 회귀(seams 문서 352행 editor·preview 필터 + `application::error_boundary_tests application::auxiliary_window_tests`), 휴지통 검사 3개 `--skip` | 665 통과, 실패 0 |
| 앱 lib `tab_boundary_tests editor_boundary_tests error_boundary string_audit`(fmt 정리 뒤 최종) | 32 통과, 실패 0(새 App 검사 4건 포함) |

실행하지 않은 것: 필터 없는 앱 전체 lib·통합 검사(메인 병합 게이트), UI lib·workbench·`editor-boundary` 검사(UI 변경은 inspection 전용 함수 두 개 추가뿐이고 기존 함수는 그대로라 컴파일 확인만 함), `snippet_` 검사(worktree에 node_modules 없음).

새 검사(앱 lib, `src/application-tab-boundary-tests.rs` 끝):

1. `실제_app은_브레드크럼_그리기_panic을_그_pane_탭_내용_전체_fallback으로_바꾸고_그_pass_경로_클릭을_버리며_재시도로_새로_mount한다`: 왼쪽 pane `sub/left.txt`(탐색기 자동 reveal 끔), 오른쪽 `right.txt`. 탐색기에 `left.txt` 행이 없음을 먼저 확인. `inject_paint_panic_at(.., BREADCRUMBS_PAINT_POINT)`와 같은 frame에 브레드크럼 `sub` 조각 클릭 → fallback 문구 3개, alert가 브레드크럼 막대와 본문을 덮고 오른쪽 본문과 겹치지 않음, 왼쪽 브레드크럼 노드·본문 없음, 탭 바 제목·탐색기 행·상태 표시줄 문제 토글 유지. 4 frame 동안 fallback 유지, 탐색기에 `left.txt` 없음(그 pass의 `RevealBreadcrumbTree` 미적용), 열린 popup 없음, 문서 그대로. 재시도 뒤 본문과 브레드크럼이 다시 그려지고 popup 없음. 대조군: 같은 클릭이 이제 탐색기에 `left.txt`를 드러냄.
2. `실제_app은_배너_그리기_panic을_그_pane_탭_내용_전체_fallback으로_바꾸고_그_pass_닫기를_버리며_재시도로_배너와_본문을_새로_mount한다`: 왼쪽 탭에 복원 안내(`MirrorRestored`) 배너. `BANNERS_PAINT_POINT` 주입과 같은 frame에 배너 닫기 클릭 → 전체 fallback(배너 문구·본문 없음, alert가 닫기 버튼 자리를 덮음), 다른 pane·탐색기·상태 표시줄 유지, 4 frame 뒤에도 `restore_notices`에 안내가 남음(그 pass의 `Dismiss` 미적용), 문서 그대로. 재시도 뒤 배너와 본문 복귀(복원 안내는 store라 남음). 대조군: 닫기 클릭으로 안내가 사라짐.
3. `실제_app은_markdown_미리보기_그리기_panic을_분할_전체_fallback으로_바꾸고_입력_편집과_undo를_유지하며_재시도로_분할과_본문을_새로_mount한다`: 왼쪽 `left.md`(제목과 `https://example.com/` 링크), toggle로 분할 미리보기. 본문 focus 뒤 `MARKDOWN_PREVIEW_PAINT_POINT` 주입과 같은 frame에 글자 `x` 입력 + 미리보기 링크 클릭 → 전체 fallback(alert가 미리보기 rect를 덮음, 미리보기 제목 없음), 그 frame 출력에 `OpenUrl` 없음(링크 동작 미적용), 문서는 `x` + 원문(입력 단계 유지), Markdown 항목 새 mount(미리보기 꺼짐). 4 frame 동안 fallback·본문 없음. 재시도 뒤 본문 복귀, 미리보기는 처음 값(꺼짐), 문서 유지, Cmd+Z로 원문(undo 유지). 대조군: 다시 켠 미리보기의 링크 클릭 frame에 `OpenUrl`.
4. `실제_app은_텍스트_편집기_본문_그리기_panic에서도_브레드크럼과_배너까지_탭_내용_전체를_fallback으로_덮고_재시도로_함께_새로_그린다`: 브레드크럼과 복원 안내 배너가 있는 왼쪽 편집기에 기존 본문 주입(`inject_paint_panic`) → alert가 브레드크럼 막대와 배너 버튼 자리를 덮고 브레드크럼 노드·배너 문구 없음, 다른 pane 유지, 4 frame 유지, 재시도 뒤 본문·브레드크럼·배너 복귀.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_document` → `show_mounted_document` → 조각마다 `error_boundary::catch_outside((Region::EditorArea, pane))`, 본문은 `show_request_bounded`. 셸이 그 pass 실패를 보고 `discard_editor_region` → `close_pane_widgets`. App 검사 1~4가 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 chrome이 어느 경계 안에도 없고 `paint_point_at`도 없어 이름 주입이 터지지 않으므로 검사 1~3이 fallback 단언에서 실패하고, 구현 전 Markdown 미리보기는 웹 링크를 그리기 중에 `ctx.open_url`로 열어 egui가 버린 pass의 출력 명령도 합쳐지므로(`PlatformOutput::append`) 검사 3의 `OpenUrl` 단언이 실패합니다(코드로 확인, 실행하지 않음). 검사 4는 앞 lane부터 셸 leaf가 실패한 pane 내용 전체에 fallback을 그리고 egui가 panic pass를 버린 뒤 다시 그리므로 구현 전에도 통과했을 수 있는 확인 검사입니다.

성능: panic이 없을 때 더한 비용은 텍스트 편집기 탭마다 `new_child` 하나와 조각 5개의 `catch_outside`(각각 `catch_unwind`), 작은 출력 구조체입니다. 문서 본문·결과 목록 같은 큰 복제는 없습니다(Markdown 원본 snapshot은 이전에도 매 frame 만들던 것). 키 입력은 이전처럼 본문 입력 단계가 그리기 전에 적용해 같은 frame에 그려집니다.

## 7. 원본과 다르게 둔 점(근거)

1. 본문 앞 조각(브레드크럼, 배너, Markdown toolbar) panic pass의 키 입력: 이 조각들은 배치 때문에 본문 입력 단계보다 먼저 그려지므로, 그 pass는 본문 입력 전에 멈추고 그 frame의 키·명령 편집은 적용되지 않습니다(queued `document_edits`는 남아 재시도 뒤 적용, egui 키 이벤트는 버려짐). 문서·undo는 바뀌지 않아 일관성은 유지됩니다. 원본은 키 입력이 render 전 이벤트 handler에서 끝나므로 남습니다. 본문 입력 단계를 chrome보다 앞에 두려면 `show_request_bounded`를 입력과 그리기로 나눠야 해(UI `editor_surface.rs`, boundary-popups 소유) 이번에는 두지 않았습니다(9절 1).
2. 본문 뒤 조각(Markdown 미리보기, Git footer) panic pass: 본문 입력 편집은 남고(본문 panic과 같은 A안), 앱 쪽 본문 적용(명령·intent·focus·keymap 대상·관찰)과 모든 chrome 출력은 버립니다. `show_request_bounded` 안의 본문 적용(선택·스크롤 기록, 표시 cache, peek·popup)은 그 호출 안에서 이미 끝났으므로 남습니다. 원본에서 Monaco 이벤트 처리 결과가 뒤따른 render 오류와 무관하게 남는 것과 같습니다.
3. 브레드크럼 심볼 reveal: 이전에는 같은 frame의 본문 입력 단계가 바로 소비했지만 이제 적용 단계에서 예약하므로 다음 frame(`request_repaint`)에 반영됩니다. 메인 결정 1(그리는 중에 알게 되는 입력은 지역 출력으로 돌려 적용 단계가 실행)의 결과입니다.
4. Markdown 미리보기 원본은 본문 직후 snapshot으로 갱신합니다(이전에는 앱 본문 적용 블록 뒤). 그 사이 문서를 바꾸는 것은 색 선택기뿐이고 미리보기 갱신은 원래 200ms 지연이라 보이는 차이는 없습니다.
5. Markdown 미리보기 이미지의 GIF frame 진행(`editor_documentation_images::Cache::show_with_max_width`의 `texture.set`)은 경로별 표시 cache라 그리기 단계에 둡니다(완성 frame만 통째로 바꿈). hover 문서와 같은 함수라 boundary-popups와 겹치지 않게 그대로 두었습니다.
7. Markdown toolbar의 미리보기 toggle과 divider 끌기·화살표 키는 지역 출력이 아니라 그리기 단계의 view 소유 상태 변경으로 두었습니다(메인 결정 1의 "그 view 소유 상태는 그리기에서 바꿀 수 있음"). 원본에서 이 상태는 `EditorPane` 지역 상태이고, 같은 pass의 `regions`가 바뀐 toggle·비율로 분할을 그려야 같은 frame에 배치가 반영되며, 기존 단위 검사(`editor-markdown-tests.rs` 21-99)가 `toolbar` 호출 직후의 `enabled`를 단언합니다. panic pass에서는 discard가 그 pane 항목을 통째로 지우므로 그 pass의 toggle도 남지 않습니다(검사 3의 재시도 뒤 꺼짐).
8. 재시도 뒤 새 mount 범위: Markdown toggle·분할·원본, 브레드크럼 막대·메뉴, 본문 위젯 egui 상태는 처음 값입니다(원본 `EditorPane` 지역 상태). Git footer의 pane 상태(blame overlay, hunk·충돌 대화상자)는 기존 `Editors::finish_frame`이 그려지지 않은 frame에 지우므로 fallback 동안 사라지고 재시도 뒤 처음 값입니다. 유니코드 배너 닫힘·끈 종류, 복원 안내(`restore_notices`), 문서·undo·git cache·설정은 store라 남습니다.

## 8. 판정 제안과 남은 범위

- shell-12, commands-ui-82: 이 lane 지점 기준 partial 유지를 제안합니다. 판정 기준(acknowledge 결정 5: 그리기 단계가 섞인 지점이 경계 밖에 남으면 partial)에 따라, 3절 표의 "밖" 행 중 그리기 단계인 것이 남아 있습니다.
- 이번 묶음으로 경계 안에 들어온 것: 텍스트 편집기 탭 내용 전체 fallback(File·Untitled·AppFile, Markdown 분할 포함, 재시도 뒤 본문·chrome 새 mount), 브레드크럼, 읽기 전용·충돌(복원)·유니코드 배너, Markdown toolbar·영역 나누기·미리보기(링크 명령과 웹 링크 열기는 적용 단계), Git footer·blame overlay·gutter lane·hunk/충돌 대화상자.
- 남은 것(이 lane 2/2 chrome-dynamic): 찾기 위젯, context menu, 색 선택기, 링크 입력·hover, 안내 말풍선, 본문 위 장식 paint. 다른 lane: 본문 적용 단계의 peek·popup(boundary-popups), Diff·ClaudeDiff·파일 이력 diff 본문(boundary-diff). Git 충돌 비교 대화상자는 `show_surface`(boundary-diff 소유)가 단계로 나뉜 뒤 `apply_git_editor`에서 조각으로 옮길 수 있습니다.
- 기능표 비고에 붙일 문장 제안: "2026-12-03 boundary-chrome lane 1/2(chrome-static): 텍스트 편집기 탭(File·Untitled·AppFile)이 경계 fallback 중이면 탭 내용 전체에 fallback만 그리고(입력·chrome·본문 없음), 탭 내용은 pane별 mount 번호로 id를 바꿔 재시도 뒤 본문·chrome의 egui 기억이 새로 시작합니다. 브레드크럼·읽기 전용·충돌·유니코드 배너·Markdown toolbar·영역·미리보기·Git footer(blame overlay, gutter lane, hunk/충돌 대화상자)를 `error_boundary::catch_outside`로 그 pane 경계에 합류시킨 조각으로 그리고(공유 상태는 읽기만), 동작(브레드크럼 명령·reveal, 배너 동작, 유니코드 끄기·닫기, Markdown 링크 명령·웹 링크, Git intent)은 모든 조각과 본문이 끝났을 때만 적용합니다. 조각 panic은 그 pass의 본문 앱 쪽 적용과 다른 조각 출력을 버리고 discard가 Markdown 분할·브레드크럼 막대를 새 mount로 만듭니다. 검사: 실제 App 4건. partial 유지, 남은 것: 찾기 위젯·context menu·색 선택기·링크 입력·hover·안내 말풍선·본문 위 장식 paint(chrome-dynamic), Git 충돌 비교 대화상자(`show_surface` 의존), peek·popup, Diff·ClaudeDiff. QA `2026-12-03-native-lane-boundary-chrome-chrome-static.md`."

## 9. 테스트 부채

1. Git footer 조각(`gitFooter`) panic의 실제 App 검사: 주입 지점은 있지만 Git 저장소·appearance·gutter hunk가 있는 고정물이 필요해 이번에는 두지 않았습니다. 같은 `catch_outside` 형태이고 본문 뒤 조각 실패 처리는 Markdown 미리보기 검사가 덮습니다. 위험: lane press·hunk 답 출력이 panic pass에 남을 가능성(코드상 `Some`일 때만 적용). 시점: chrome-dynamic 묶음이나 병합 게이트.
2. Markdown toolbar 조각(`markdownToolbar`) panic의 실제 App 검사: 브레드크럼·배너와 같은 본문 앞 조각 경로입니다. 위험 낮음. 시점: 1과 같음.
3. 유니코드 배너 클릭(끄기·닫기)과 충돌(`ChangedOnDisk`)·읽기 전용 배너의 panic pass 폐기: 배너 검사는 복원 안내(`MirrorRestored`)의 닫기만 단언합니다. 같은 조각·같은 적용 블록입니다. 위험 낮음. 시점: 배너를 다시 다룰 때.
4. 본문 앞 조각 panic pass의 키 입력 미적용(7절 1)을 확인하는 검사 없음. 조건: 브레드크럼 panic과 같은 frame의 타자. 위험: 그 한 frame의 키가 사라짐(문서 일관성은 유지). 시점: `show_request_bounded`가 입력과 그리기로 나뉠 때.
5. 보조 창 텍스트 편집기의 chrome panic: 같은 `show_document` 경로이고 보조 창 본문 panic 검사는 앞 lane에 있습니다. 위험 낮음. 시점: 보조 창 경계 검사를 다시 다룰 때.

## 10. 병합 주의

1. UI `src/error-boundary.rs`: lane 지시의 두 함수를 글자 그대로 넣었습니다. 이 두 함수 본문은 rustfmt 결과와 다릅니다(`insert_temp(..)`·`remove_temp(..)` 인자 줄바꿈). 세 lane이 같은 글자를 넣어야 병합 충돌이 없으므로 이 lane에서는 고치지 않았고, UI crate `cargo fmt -- --check`는 이 두 곳만 차이로 보고합니다. 병합 뒤 메인이 한 번 rustfmt 결과로 맞추면 됩니다.
2. 앱 `src/domains/editor.rs`(이 lane과 boundary-popups가 함께 고침):
    - `State`에 `document_mounts`(`editor_area` 다음 줄).
    - `close_pane_widgets` 앞부분 세 줄(mount 번호, Markdown·브레드크럼 remount)과 doc comment.
    - `show_document` 앞의 상수 6개, 새 `show_document`(fallback 판단·mount 자식 ui)와 기존 본체의 이름 바꿈 `show_mounted_document`.
    - 본문 앞 chrome 블록(이전 브레드크럼·배너·Markdown toolbar 줄 전체 교체).
    - `let Some(output) = shown else { .. };` 블록 바로 뒤 삽입(Markdown 미리보기·Git footer 조각). boundary-popups가 이 `None` 블록을 고치면 인접 hunk 충돌이 날 수 있습니다. 이 lane은 그 블록과 `show_request_bounded` 호출식·인자를 바꾸지 않았습니다.
    - closure 끝의 Markdown `show`·`show_git_editor` 호출을 적용 블록으로 교체.
    - 텍스트 편집기 본문과 chrome의 egui id가 mount 자식 ui(`DOCUMENT_MOUNT_SALT`, mount 번호) 아래로 바뀌었습니다. 본문 id는 `editor_context_menu::body`로 찾는 검사에는 영향이 없고, 다른 lane이 본문 id를 pane 내용 ui에서 직접 만들면 달라집니다.
3. 앱 `src/git-editor.rs`(`domains::git::editor`, lane 지시의 "git.rs"가 아니라 이 파일에 있음): `show_git_editor`를 `paint_git_editor`·`apply_git_editor`로 나누고 import 두 개(`ResolvedLocale`, `EditorStore`)를 더했습니다. `show_conflict_compare`는 그대로이며 이제 `apply_git_editor`에서 부릅니다. boundary-diff가 `show_surface`·`Parts` 서명을 바꾸면 `show_conflict_compare`만 맞추면 됩니다.
4. 앱 `src/domains/explorer_search.rs`(탐색기 영역 파일): 브레드크럼 chrome인 `show_breadcrumbs`만 `paint_breadcrumbs`·`apply_breadcrumbs`로 나누고 파일 끝에 `BreadcrumbsPaint`를 더했습니다.
5. 앱 `src/editor-markdown.rs`(`show` → `prepare`·`paint`, `remount`, `PreviewOutput`, 검사용 `is_enabled`), `src/editor-unicode-highlight.rs`(`show_banner` `&self`, `BannerChoice`, `apply_banner`), `src/breadcrumbs.rs`(`Views::remount`).
6. 검사: `src/application-tab-boundary-tests.rs` 끝에 상수·helper·App 검사 4건만 더했습니다(기존 helper·import 무변경, 새 주입 함수는 전체 경로로 부름).
