# native lane fix-desktop-12 3/3 cursor: 겹침 위젯 안쪽 커서·hover 글자 커서·바꾸기 활성·small 줄 높이·toast 닫기 판정

> 작성일: 2026-12-15 · lane `fix-desktop-12`(브랜치 `lane/fix-desktop-12`) · 앞 문서 `2026-12-15-native-lane-fix-desktop-10-cursor.md` 2·5·10절, `2026-12-15-native-lane-fix-desktop-10-visual.md` 6·10.4절, `2026-12-14-native-lane-fix-desktop-6-cursor.md` 3절 · 기능표 editor-97

## 1. 판정

| id | 판정 | 고친 파일 | 검사(새로 씀, 수정 전 실패 확인) |
| --- | --- | --- | --- |
| c12-widget-inner-cursor | fixed(AI 인라인 편집 단추는 이미 원본과 같아 검사만 더함) | UI `src/editor-color-picker.rs`, `src/editor-inline-suggest-toolbar.rs`, `src/editor-locations.rs`, `src/editor-problems.rs`, `src/editor-documentation.rs` | UI lib `editor_color_picker::tests::색_선택기의_머리_상자와_단추는_손가락이고_띠는_grab_끄는_동안_밖에서도_grabbing이며_채도_상자는_화살표다`, `editor-completion::inline_suggest_toolbar의_활성_항목과_메뉴_행은_원본_action_item처럼_손가락이고_하나뿐인_제안의_이전_다음과_개수는_화살표다`, `editor-locations::참조_peek의_목록_행과_제목_글자와_닫기는_원본처럼_손가락이고_제목_밖_머리는_화살표이며_분할선과_높이_조절은_mac_크기_조절_커서다`, `editor-display::문제_peek의_다음_이전_닫기_단추는_원본_action_item처럼_손가락이고_제목은_화살표다`, `editor-documentation::호버와_시그니처_본문은_…_시그니처_이전_다음은_손가락이다`(시그니처 단추 부분), `editor-completion::completion_상세_본문_글자는_…_ai_inline_edit_단추는_원본_button처럼_화살표다`(AI 단추 부분) |
| c12-hover-text-cursor | fixed | UI `src/editor-markup.rs`(공용 `keep_default_cursor`와 plugin), `src/editor-documentation.rs`, `src/editor-completion.rs`, `src/editor-diagnostics.rs` | `editor-documentation::호버와_시그니처_본문은_원본_monaco_hover처럼_끌어_선택되지만_커서는_화살표이고_시그니처_이전_다음은_손가락이다`, `editor-completion::completion_상세_본문_글자는_…`, `editor-display::진단_hover_글자는_원본_monaco_hover처럼_선택되지만_커서는_화살표다` |
| c12-replace-enabled | fixed | UI `src/editor-find-widget.rs` | `editor-find::바꾸기와_모두_바꾸기는_원본처럼_검색어만_있으면_일치가_없어도_활성이고_누르면_문서와_오류를_바꾸지_않는다` |
| c12-small-line-height | fixed | UI `src/settings-sections-view.rs`(`small` 한 함수) | UI lib `settings_view::sections_view::tests::공용_small_글자는_원본_p_text_xs처럼_줄_16이다` |
| c12-toast-close-hit | fixed | UI `src/toast.rs` | UI lib `toast::tests::native_toast_닫기_hover와_누름은_원본_sonner의_border_radius_50퍼센트처럼_둥근_버튼_안만이고_모서리는_카드로_간다` |

기능표 editor-97은 8절에 적은 대로 다시 판정했습니다.

## 2. 원본 대 native 표

원본 편집기는 Monaco(`/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm`, 읽기 전용), TAIDE 스타일은 `src/shared/styles/global.css`, Tailwind preflight는 `node_modules/tailwindcss/preflight.css`입니다. 줄 번호는 이번에 직접 읽은 값입니다.

### 2.1 c12-widget-inner-cursor

| 곳 | 원본 커서와 근거 | native 수정 전 | native 수정 뒤 |
| --- | --- | --- | --- |
| 색 선택기 머리의 고른 색(형식 전환) | 손가락. `colorPicker.css` 42-53 `.picked-color { cursor: pointer }` | 화살표 | 손가락 |
| 색 선택기 머리의 원래 색 | 손가락. `colorPicker.css` 70-74 | 화살표 | 손가락 |
| 색 선택기 닫기·삽입(standalone 전용) | 손가락. `colorPicker.css` 86-90·195-207. hover 선택기에는 닫기가 없음(`colorPickerHeader.js` 55-57 `type === "standalone"`일 때만 만듦) | 화살표 | 손가락(standalone만 그대로 만듦) |
| 채도·명도 상자 | 화살표. `.saturation-box`·`.saturation-wrap`에 커서 규칙 없음(114-125), 선택기는 hover(`cursor: default`) 안 | 화살표 | 화살표 |
| 투명도·색조 띠 | `grab`. `colorPicker.css` 147-161 | 화살표 | `Grab` |
| 띠를 끄는 동안(선택기 밖 포함) | `grabbing`. `colorPicker.css` 163-165 `.strip.grabbing`, 누를 때 붙이고 뗄 때 뗌(`colorPickerStrip.js` 50·59), `GlobalPointerMoveMonitor`가 pointer capture로 끄는 동안 띠가 커서를 정함 | 화살표 | `Grabbing`(뗄 때까지) |
| 인라인 제안 도구 모음의 활성 항목(이전·다음·Accept·Accept Word·…) | 손가락. `actionbar.css` 24-30 `.action-item { cursor: pointer }` | 화살표 | 손가락 |
| 도구 모음의 비활성 이전·다음(제안 1개) | 화살표. `actionbar.css` 32-34 `.disabled { cursor: default }` | 화살표 | 화살표 |
| 도구 모음의 개수 `1/N` | 화살표. 비활성 action(`.disabled`), TAIDE `body { user-select: none }`(`global.css` 318) | 앱은 전역 `selectable_labels = false`(`presentation.rs` 290)라 화살표, 하네스는 선택 가능 label이라 I자 | 화살표(`selectable(false)`를 명시해 전역 설정과 무관하게 같음) |
| 도구 모음 "…" 메뉴의 행 | 손가락. `menu.js` 785-790 `.monaco-menu .monaco-action-bar .action-item { cursor: pointer }`(특정도 0,3,0)이 1062-1064 `.monaco-menu .action-item { cursor: default }`(0,2,0)를 이김 | 화살표 | 손가락 |
| 참조 peek 목록 행 | 손가락. `list.css` 41-43 `.monaco-list.mouse-support .monaco-list-row { cursor: pointer }` | 화살표 | 손가락 |
| 참조 peek 제목 | 손가락. `peekViewWidget.css` 27-29 `.peekview-title.clickable`, 참조 peek만 `supportOnTitleClick: true`(`referencesWidget.js` 214, `peekView.js` 148-151). 제목 요소는 머리 flex의 내용 폭만 차지 | 커서 없음, 누름 영역은 머리 왼쪽 끝부터 닫기 앞까지 전체 | 손가락, 누름·커서 영역을 제목 글자 폭(시작 여백 뒤 galley 폭)으로 맞춤 |
| 참조 peek 머리의 제목 뒤 빈 칸 | 화살표(`.peekview-actions`는 flex 1이지만 커서 규칙 없음) | 화살표(누르면 파일을 엶) | 화살표(누르지 않음) |
| 참조 peek 닫기 | 손가락. `peekView.js` 163-167 action bar의 `peekview.close`, `actionbar.css` 24-30 | 화살표 | 손가락 |
| 참조 peek 분할선(미리보기·목록 사이) | mac `col-resize`, 그 밖 `ew-resize`. `sash.css` 21-23·50-55 | 화살표 | mac `ResizeColumn`, 그 밖 `ResizeHorizontal`, 끄는 동안 유지 |
| 참조 peek 아래 높이 조절 | mac `row-resize`, 그 밖 `ns-resize`. `sash.css` 33-35·57-59, 참조 peek만 `isResizeable: true`(`referencesWidget.js` 214) | 화살표 | mac `ResizeRow`, 그 밖 `ResizeVertical`, 끄는 동안 유지 |
| 문제 peek 다음·이전·닫기 | 손가락. 머리 action bar(`actionbar.css` 24-30) | 화살표 | 손가락 |
| 문제 peek 제목 | 화살표. marker widget은 `supportOnTitleClick` 없음(`peekView.js` 148) | 화살표 | 화살표 |
| 문제 peek 메시지 | I자. `gotoErrorWidget.css` 29-35 `.descriptioncontainer { user-select: text }`, 커서 규칙 없음(`auto` → 선택 가능한 글자 위 I자) | I자(선택 가능 label) | I자(바꾸지 않음) |
| AI 인라인 편집 ×·Reject·Accept 단추 | 화살표. TAIDE `src/features/editor/ai-inline-edit.ts` 97-112의 `<button>`에 커서 class가 없고 Tailwind v4 preflight는 단추에 `cursor: pointer`를 주지 않음(`preflight.css`에 cursor 규칙 없음), `global.css`도 단추 커서 없음(424-428 git 거터만) | 화살표(egui `Button`, 전역 `interact_cursor` 없음) | 화살표(바꾸지 않음, 검사만 더함) |
| AI 인라인 편집 생성 중 문구 | 화살표(`body` user-select none) | 앱 화살표(전역 선택 끔) | 그대로 |
| signature help 이전·다음 | 손가락. `parameterHints.css` 129-136 `.multiple .button { cursor: pointer }` | 화살표 | 손가락 |
| signature help 위젯 글자(서명·매개변수 문서·문서) | 화살표. `parameterHints.css` 6-13 `.parameter-hints-widget { cursor: default }` | I자(서명은 `selectable(true)`, 문서는 markup label) | 화살표(c12-hover-text-cursor와 같은 방식, 선택은 유지) |
| signature help 문서 링크 | 손가락. `parameterHints.css` 94-97 | 손가락(공유 `show_span`) | 그대로 |

### 2.2 c12-hover-text-cursor

| 곳 | 원본 | native 수정 전 | native 수정 뒤 |
| --- | --- | --- | --- |
| hover 문서 본문 | 화살표이면서 선택 가능. `hoverWidget.css` 6-11 `.monaco-hover { cursor: default; user-select: text }` | I자(egui 선택 가능 label이 hover 때 `label_text_selection.rs` 541, 끄는 동안 패스 끝 219에서 I자) | 화살표, 끌어 선택 유지 |
| 완성 세부 창 본문(detail·문서) | 화살표. `suggest.css` 354-358 `.suggest-details { cursor: default }` | 문서 I자(하네스에서는 detail label도 I자) | 화살표 |
| 문제(진단) hover 글자 | 화살표. Monaco marker hover는 같은 `.monaco-hover` 안(`hoverWidget.css` 7) | I자(`editor-diagnostics.rs`가 tooltip 안에서 `selectable_labels = true`) | 화살표, 선택 유지 |
| 본문 안 링크 | 손가락. `hoverWidget.css` 25-27 | 손가락 | 손가락(링크 label 뒤의 `on_hover_cursor`가 I자가 아니므로 그대로) |
| 완성 세부 닫기(×) | 손가락 | 손가락 | 손가락 |

egui가 I자를 정하는 곳은 두 군데입니다. 벤더 `native/vendor/egui-input/src/text_selection/label_text_selection.rs` 541(`on_label`: label이 hover이면 `set_cursor_icon(Text)`)과 219(`on_end_pass`: 선택 끌기 중이면 패스 끝에서 `Text`)입니다. 뒤쪽은 plugin의 `on_end_pass`라 UI 코드가 같은 패스에서 덮을 수 없습니다. 벤더 `plugin.rs` 145-169는 plugin을 등록 순서대로 부르고, `context.rs` 940-945가 기본 plugin(`CallbackPlugin` → `DebugTextPlugin` → `LabelSelectionState` → `DragAndDrop`)을 먼저 등록하므로, 그 뒤에 등록한 plugin의 `on_end_pass`가 선택 plugin보다 늦게 돕니다(`Context::on_end_pass` 콜백은 `CallbackPlugin` 안이라 더 먼저 돌아 쓸 수 없음). 그래서 fork를 고치지 않고 UI crate에 `DefaultTextCursor` plugin(`editor-markup.rs`)을 두었습니다. 위젯이 매 패스 `keep_default_cursor(ui, rect)`로 자기 층과 사각형을 등록하고, plugin은 패스 끝에 커서가 `Text`이고 포인터가 그 층의 맨 위(`layer_id_at`)에서 등록한 사각형 안일 때만 `Default`로 바꿉니다. 링크·닫기 단추·크기 조절은 `Text`가 아니라 그대로이고, 위젯 밖으로 끌고 나가면 바꾸지 않습니다.

### 2.3 c12-replace-enabled

| 항목 | 원본 | native 수정 전 | native 수정 뒤 |
| --- | --- | --- | --- |
| 바꾸기·모두 바꾸기 활성 | 위젯이 보이고 바꾸기 줄이 열렸고 검색어가 비어 있지 않음(`findWidget.js` 400-405). 읽기 전용이면 바꾸기 줄 자체가 열리지 않음(같은 파일 123-126·258-261, 408-409) | 일치가 있고 오류가 없고 읽기 전용이 아님(`has_matches && !read_only`) | 검색어가 비어 있지 않고 읽기 전용이 아님(`!find.search.is_empty() && !read_only`). 바꾸기 줄은 기존대로 읽기 전용이면 닫힘(`editor-find.rs` 177-179) |
| 일치가 없을 때 누름 | 아무것도 하지 않음. `findModel.js` 384-387 `replace()`와 410-413 `replaceAll()`이 `_hasMatches()`(194-196, `matchesCount > 0`) 거짓이면 바로 반환 | 비활성이라 누를 수 없음 | 누를 수 있고 아무것도 하지 않음: `replace_one`은 일치가 없으면 `navigate`가 `Ok(false)`, `replace_all`은 편집이 없어 `apply_replacement_edits`가 `Ok(false)`(`find-replacement.rs` 298-300). 잘못된 정규식이면 기존 오류 문자열을 같은 값으로 다시 적을 뿐이라 보이는 변화가 없음(`editor-find-widget.rs` `apply`) |
| 커서 | 활성 손가락, 비활성 화살표(`findWidget.css` 137·177) | 일치 없는 검색어에서 화살표 | 손가락 |

`editor-find.rs`(명령 실행)는 바꾸지 않았습니다. 일치가 없을 때의 결과가 이미 원본과 같기 때문이고, 새 검사가 누름 뒤 문서와 오류가 그대로인지 단언합니다.

### 2.4 c12-small-line-height

원본 `text-xs`는 12px/16px(Tailwind v4 `--text-xs--line-height: calc(1 / 0.75)`)입니다. native `small`(`settings-sections-view.rs` 368)은 `RichText::size(12)`만 주어 egui 기본 줄 높이(약 14)였습니다. `small`을 쓰는 곳을 모두 원본과 대조했고, 모두 `text-xs` 줄 16입니다.

| native 호출 | 원본 |
| --- | --- |
| CLI 상태 행(`keymap.category.shellCommand`, 설치 상태) | `agent-cli-status-row.tsx` 30-37 부모 `div … text-xs` |
| agent hooks 머리·`app.noProjectOpen` | `agent-hooks-project-list.tsx` 46-48 `span … text-xs` |
| 알림 개발 안내(`settings.notificationsDevHint`) | `settings-notification-section.tsx` 125 `span … text-xs` |
| LSP 불러오는 중·상태 안내·설치 안내·진행·실패 문구 | `settings-lsp-section.tsx` 36 `text-xs`, `lsp-server-status-list.tsx` 123 `li … text-xs` 안(40·44-46·108-114·152-155) |
| AI 토큰 경고, 모델 오류·빈 목록, 프롬프트 행 이름 | `ai-provider-token-row.tsx` 29·41(`li … text-xs`), `settings-ai-section.tsx` 98-103 `span … text-xs`, 114-130 `li … text-xs` |
| Plugins 불러오는 중·빈 목록·manifest 안내·플러그인 오류 | `plugin-list-body.tsx` 29·33-35·42·56(`text-xs`) |
| VSIX 빈 테마·테마 종류·경고 수·중복·실패, 문법 성공·오류 | `vsix-import-dialog.tsx` 124 `p text-xs`, 132(`li … text-xs`) 안 141-158, `vsix-import-grammars-section.tsx` 28·33 `p … text-xs` |
| Sync 설명·토큰 안내·새 버전 배지·Gist 경고·세부 행 이름 | `sync-section.tsx` 47·68(`div … text-xs`) 안 48·50·75·79-87·89 |

수정은 `small` 한 함수에 `.line_height(Some(LINE_HEIGHT))`(16, 같은 파일의 `section_heading`과 같은 방식)를 더한 것입니다. Plugins section의 코드는 바꾸지 않았고(다음 차수 fix-desktop-11 범위), 공용 함수의 결과로 그 section의 `small` 글자도 16이 됩니다.

### 2.5 c12-toast-close-hit

원본 sonner 닫기 단추는 `[data-close-button]{… height:20px;width:20px;… border-radius:50%;cursor:pointer …}`(`node_modules/sonner/dist/index.mjs`, 줄 번호 404는 visual 문서 2.2절 기준이고 이번에는 `grep -o`로 규칙 내용을 확인)입니다. 둥근 모서리 밖은 단추가 아니므로 hover 색·손가락·누름은 원 안에서만 일어나고, 카드 안에 걸친 모서리(오른쪽 아래)는 카드의 pointerdown(스와이프 시작)으로 갑니다.

| 항목 | native 수정 전 | native 수정 뒤 |
| --- | --- | --- |
| hover 색 전환 | 20×20 사각형 안 | 원(중심 거리 ≤ 반지름) 안 |
| 커서 | 화살표(커서 없음) | 원 안 손가락(원본 `cursor:pointer`) |
| 포인터 누름 | egui 사각형 hit이면 닫힘 | 누름과 뗌이 모두 같은 토스트의 원 안일 때만 닫힘(브라우저 click은 down·up이 같은 요소). 키보드·AccessKit 누름은 그대로 |
| 카드 안 모서리 누름 | 스와이프 시작 안 됨 | 스와이프 시작(카드 pointerdown) |

egui hit 판정은 사각형이라 닫기 위젯은 그대로 20×20 `Sense::click()`(focus·키보드 유지)으로 두고, 원 판정은 `is_on_close_button`(중심 거리)으로 hover·커서·스와이프 시작·포인터 누름에 적용했습니다. 포인터 누름은 기존 스와이프처럼 raw 사건에서 누른 원(`close_press`)과 뗀 원(`close_click`)을 기록하고, `close.clicked_by(Primary)`일 때 그 값으로 거릅니다.

## 3. 실패 검사 → 통과 기록

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-12`입니다.

수정 전 기준(제품 코드를 고치기 전, 앱 필터부터 실행):

- 앱 lib `cargo test --quiet … --lib -- editor_cursor_tests find toast settings colors ai_edit locations problems inline_suggest signature string_audit --skip <휴지통 3> --test-threads=2`: 214 통과, 0 실패, 1177 filtered out(35.84초).
- UI 전체 `cargo test --quiet … --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`: 1091 통과, 0 실패(lib 529 + 통합 562, 38 실행 파일). 이 작업 트리의 앞 묶음(context-menu·scrollbar) 변경이 포함된 상태입니다.

새 검사를 쓴 뒤 제품 코드를 고치기 전에 실행한 결과(`… --no-fail-fast -- <새 검사 이름들>`):

| 검사 | 수정 전 결과 |
| --- | --- |
| `editor-find::바꾸기와_모두_바꾸기는_…` | `'\u{eb3d}' with an unmatched search shows Default, expected the enabled pointer`, 모두 바꾸기 같음(빈 검색어의 화살표 단언은 통과) |
| `toast::tests::native_toast_닫기_hover와_누름은_…` | `corner [633.0 735.0] outside the round button hovers it: colors Some((#1F_1F_1F_FF, #40_40_40_FF)), cursor Default`, `pressing the corner … did not start the card swipe`, `clicking the corner … dismissed the toast`, `round button center hover: colors None, cursor Default …`(모서리 누름으로 이미 닫혀 사라짐), `clicking the round button center did not dismiss the toast` |
| `settings_view::sections_view::tests::공용_small_글자는_…` | `no themes text [[409.0 3972.0] - [565.7 3986.0]], expected the 16px text-xs line`(높이 14) |
| `editor_color_picker::tests::색_선택기의_…` | picked·original·close·insert `Default, expected PointingHand`, opacity·hue `Default, expected Grab`, `dragging the hue strip outside the picker: Default`(채도 상자 화살표 단언은 통과) |
| `editor-completion::inline_suggest_toolbar의_활성_항목과_…` | Accept·Accept Word·more·Accept Line·Always Show Toolbar `Default, expected PointingHand`, `count: Text, expected Default`(비활성 이전 화살표는 통과) |
| `editor-completion::completion_상세_본문_글자는_…` | `details text [[33.0 113.0] - [100.4 145.0]] shows Text`, `details text [[33.0 148.0] - [175.4 168.0]] shows Text`(AI 단추 화살표 단언은 통과 → AI 단추 부분은 원본과 같음) |
| `editor-documentation::호버와_시그니처_본문은_…` | `hover text shows Text`, `dragging over hover text shows Text`, `signature label shows Text`, `signature previous button shows Default`, `signature next button shows Default`(끌어 선택 단언은 통과) |
| `editor-display::문제_peek의_…` | next·previous·close `Default, expected PointingHand`(제목 화살표는 통과) |
| `editor-locations::참조_peek의_…` | reference row·title text·close `Default, expected PointingHand`, split sash `Default, expected ResizeColumn`, height sash `Default, expected ResizeRow`(제목 뒤 머리 화살표는 통과) |
| `editor-display::진단_hover_글자는_…` | `left: Text, right: Default`(다른 고침 뒤, `editor-diagnostics.rs`를 고치기 전에 실행) |

토스트 검사는 첫 실행에서 `circle(..).unwrap()`과 `entries[0]` 때문에 첫 차이에서 panic해 뒤쪽 단언을 보지 못했습니다. 두 곳을 `Option` 비교로 바꿔(검사 설계만, 단언 내용 같음) 다시 실행한 결과가 위 표입니다.

수정 뒤: 위 10개 모두 통과(9절 전체 실행에 포함).

## 4. 실제 앱 경로

바꾼 함수는 앱이 그대로 부르는 UI 경로입니다(앱 crate 제품 코드는 바꾸지 않음).

- 찾기 위젯: 앱 `domains/editor.rs`가 `editor_find_widget::paint`·`apply`를 부름(앞 묶음 cursor 4절).
- hover·signature: `NativeEditor::show_request` → `editor_documentation` `popup`, 완성 세부: 같은 경로 → `editor_completion` 세부 Area, 진단 hover: `editor_diagnostics` tooltip. UI 하네스 검사는 `NativeEditor::show_request`로 들어갑니다.
- 색 선택기: 앱 `editor-colors.rs` → `editor_color_picker::show`.
- 참조 peek: `NativeEditor::show_request` → `editor_locations` `paint`(UI 하네스 진입과 같음), 문제 peek: `editor_problems`.
- 인라인 제안 도구 모음: `NativeEditor` → `editor_inline_suggest_toolbar::show`(실제 App `application-ai-completion-tests.rs` 969의 기존 검사가 같은 도구 모음 Accept를 누름).
- 설정 `small`: `Views::show_with_host` → 각 section. 토스트: 앱 `ToastLayers` → `Toasts::show`.

실제 App 검사(앱 lib 필터)는 9절 결과처럼 모두 통과했고, 새 기하·커서를 단언하는 실제 App 검사는 더하지 않았습니다(6절 부채). 기존 실제 App 검사 파일(`application-*-tests.rs`)은 fix-desktop-11 범위라 고치지 않았습니다.

## 5. 원본과 다르게 둔 점과 남은 후보

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 첫 hover 팝업의 첫 패스 | 화살표 | `DefaultTextCursor` plugin을 처음 등록한 패스는 plugin 목록 스냅숏(`context.rs` 994)에 없어 그 한 패스만 I자일 수 있음 | 앱 실행 뒤 첫 팝업이 포인터 아래에 뜨는 한 프레임뿐. 다음 패스부터 화살표 |
| 참조 peek 분할선이 최소·최대일 때 | `sash.css` 25-31 `e-resize`·`w-resize`, 37-43 `s-resize`·`n-resize` | 항상 양방향 커서 | egui `CursorIcon`에 같은 한쪽 커서(`ResizeEast` 등)가 있으나 분할 비율이 끝에 닿았는지의 상태 판정을 새로 만들어야 해 후보로 남김 |
| toast 액션 단추 | `cursor:pointer`(sonner 주입 CSS에서 `--toast-button-margin-start`를 쓰는 단추 규칙, `grep -o`로 확인) | 화살표 | 이번 묶음 대상(닫기 판정) 밖에서 새로 찾은 차이. 후보 |
| egui 전역 hit 확장 | 브라우저는 요소 경계 그대로 | egui `interact_radius`(기본 5)로 가까운 위젯을 잡음 | egui 전역 동작, 이번 범위 밖 |
| 설정 세부 행의 값 글자 | `text-xs` 16 | `detail_row` 값 label은 `small`이 아니라 줄 높이 14(행 높이 16 안 가운데 정렬) | `small`을 쓰지 않는 별도 label이라 이번 함수 수정 범위 밖. 후보. 갱신(2026-12-16): fix-desktop-17 scrollbars 가 16 으로 고침(그 QA 3절) |

## 6. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 새 커서·판정의 실제 App 단언 | 실제 App에서 색 선택기·도구 모음·peek·hover·toast·설정 | 실제 App 검사 파일은 fix-desktop-11 범위, LSP 응답이 필요한 화면이 많음 | 낮음(앱은 같은 UI 함수를 부름) | 배치 31 창 캡처 실기 또는 그 화면을 다시 바꿀 때 |
| Windows의 참조 peek 분할선·높이 조절 커서 | `set_os(Windows)` | mac만 단언, 코드는 찾기 위젯 sash와 같은 OS 분기 | 낮음 | OS별 커서를 다시 바꿀 때 |
| toast 닫기의 같은 패스 누름+뗌(한 묶음 사건) | 한 프레임에 down·up | raw 사건 순서대로 기록해 처리되지만 전용 단언 없음(기존 검사 `native_toast는_실제_카드_…`는 다른 프레임) | 낮음 | toast 누름 처리를 바꿀 때 |
| `small` 글자 16의 모든 호출 위치 단언 | 각 section | VSIX 빈 테마 문구 하나로 함수 결과를 단언, 나머지 배치는 9절의 기존 배치 검사 통과로 확인 | 낮음 | 설정 배치를 다시 맞출 때 |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| CSS 파일의 색 상자를 눌러 색 선택기를 열고 머리의 색·원래 색 위 / 채도 상자 위 / 투명도·색조 띠 위, 띠를 끌어 선택기 밖으로 | 손가락 / 화살표 / 손 펼침(grab), 끄는 동안 쥔 손(grabbing) | `colorPicker.css` 48·73·150·157·164 |
| AI 인라인 제안 도구 모음의 Accept·…·메뉴 행 위 / 제안이 하나일 때 이전·다음·`1/1` 위 | 손가락 / 화살표 | `actionbar.css` 28·33 |
| 참조 peek(⇧F12)의 목록 행·제목 글자·닫기 위 / 제목 뒤 빈 머리 위(누르면 아무 일 없음) / 가운데 분할선·아래 가장자리 | 손가락 / 화살표 / 좌우·상하 크기 조절 커서 | `list.css` 42, `peekViewWidget.css` 28, `sash.css` 22·34 |
| 문제 peek(F8)의 다음·이전·닫기 위 / 제목 위 / 메시지 위 | 손가락 / 화살표 / I자 | `actionbar.css` 28, `gotoErrorWidget.css` 29-35 |
| hover 문서·signature help·완성 세부·진단 hover의 글자 위, 글자를 끌어 선택 | 화살표, 선택되고 복사됨, 링크는 손가락 | `hoverWidget.css` 7-11·26, `suggest.css` 357, `parameterHints.css` 12 |
| signature help가 여럿일 때 위·아래 단추 위 | 손가락 | `parameterHints.css` 135 |
| 찾기 위젯(⌘⌥F)에서 없는 단어를 입력하고 바꾸기·모두 바꾸기 위, 누르기 | 손가락, 누르면 아무 일 없음 | `findWidget.js` 404-405, `findModel.js` 385·411 |
| 설정 Sync·AI·Plugins·VSIX 대화상자의 작은 안내 글자 | 줄 높이 16(이전보다 2px씩 아래로) | 2.4절 |
| 오류 토스트 닫기 단추의 둥근 바깥 모서리(카드 쪽) 위·누르기 / 원 안 | 배경 전환·손가락 없음, 누르면 닫히지 않고 카드를 끌 수 있음 / 배경 전환·손가락, 누르면 닫힘 | sonner `index.mjs` 404 |

## 8. 기능표·영역 문서

- 기능표 editor-97: partial 유지. 이번 묶음 결과를 행 끝에 덧붙였고, 남은 것은 참조 peek 분할선·높이 조절이 최소·최대에 닿았을 때의 한쪽 커서(5절)와 실기 확인(7절)입니다. 상단 합계 표는 건드리지 않았습니다.
- 영역 문서 `11-remaining-editor-preview.md` editor-97 단락 끝에 "갱신(2026-12-15)" 한 줄.
- 버그 문서 `docs/bug/2026-12-15-native-widget-cursor-and-hit-areas.md`.

## 9. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-12`입니다. 실행 순서대로 적습니다.

| 명령 | 결과 |
| --- | --- |
| 고치기 전 앱 `cargo test --quiet … --lib -- editor_cursor_tests find toast settings colors ai_edit locations problems inline_suggest signature string_audit --skip <휴지통 3> --test-threads=2` | 214 통과, 0 실패, 1177 filtered out(35.84초) |
| 고치기 전 UI `cargo test --quiet … --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 1091 통과, 0 실패(lib 529 + 통합 562) |
| 새 검사 수정 전 실행 | 10개 모두 실패(3절 표) |
| 고친 뒤 UI 같은 명령 | 1101 통과, 0 실패(lib 532 + 통합 569, 새 10개만큼 증가: lib 3, editor-find 1, editor-completion 2, editor-display 2, editor-documentation 1, editor-locations 1). `small` 줄 높이 변경 뒤에도 기존 설정 배치 검사(넓힌 전체 화면 workbench 검사, VSIX 묶음 제목 검사 등)가 모두 그대로 통과해 기대값을 바꾼 검사는 없음 |
| UI `cargo fmt … -- --check` | 처음 새 코드·검사 줄바꿈 차이 → `cargo fmt`(바뀐 파일은 이번에 고친 6개뿐, `git status`로 확인) → 종료 0 |
| UI `cargo clippy --quiet … --all-targets --features native-host,inspection --no-deps -- -D warnings` | 종료 0(벤더 `egui-input` `f32::EPSILON` 경고만) |
| UI `cargo check --quiet … --all-targets --features native-host,inspection` | 종료 0(같은 벤더 경고만) |
| 앱 `cargo check --quiet … --all-targets` | 종료 0(벤더 eframe·egui·wry 경고만) |
| 고친 뒤 앱 같은 필터(`--test-threads=2`) | 214 통과, 0 실패, 1177 filtered out(41.11초). 실제 App 커서 검사(`editor_cursor_tests`)·찾기·toast·설정·색·AI 편집·위치·문제·string_audit 포함, 휴지통 검사 제외 |
| 앱 `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(벤더 경고만) |
| 앱 `cargo fmt … -- --check` | 종료 0(앱 crate는 바꾸지 않음) |
| `cargo fmt` 뒤 UI 전체 다시 실행 | 1101 통과, 0 실패 |

- 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(작업 트리에 `node_modules` 없음, 메인 병합 게이트), 필터 없는 앱 전체(메인 병합 게이트), 앱 `tests/explorer-delete.rs`(지시대로 실행 안 함), remote-web wasm check(원격 삭제로 해당 없음), GUI.
- 사용자 문구 추가 없음(새 문자열은 검사 안에만 있음), 새 코드 주석 없음(`keep_default_cursor` 의 영어 `///` 는 `pub(crate)` 라 공개 API 가 아니어서 리뷰 반영 때 지웠습니다, 11절. 설명은 2.2절에 있습니다), Cargo.toml·Cargo.lock·벤더 변경 없음.
- 담당 파일 밖 변경: 검사 하네스의 결과 구조에 커서 필드를 더함(`tests/editor-display.rs` `Shown.cursor`와 그 구조를 만드는 세 곳, `tests/editor-documentation.rs`·`tests/editor-locations.rs` `Fixture.cursor`·`painted_rects`). `src/editor-diagnostics.rs`는 진단 hover가 Monaco에서 같은 `.monaco-hover`라 c12-hover-text-cursor 범위로 함께 고쳤습니다.

## 10. 다른 lane과의 경계

- fix-desktop-11: 실제 App 검사 파일(`application-*-tests.rs`)과 Plugins section 코드는 고치지 않았습니다. 공용 `small`의 줄 높이 변경이 Plugins section의 작은 글자에도 적용됩니다(2.4절).
- fix-desktop-13: 공용 버튼 helper·Welcome 버튼은 건드리지 않았습니다.
- fix-desktop-14: shell.rs 분할선·slot 헤더·project-drag.rs는 건드리지 않았습니다.
- fix-desktop-15: keymap·dispatch 파일은 건드리지 않았습니다.
- 병합 순서 알림: 공용 `small`(`settings-sections-view.rs`)의 줄 높이를 14에서 16으로 바꿨습니다(2.4절). fix-desktop-11 이 Plugins section 검사 기대값을 줄 높이 14 전제로 쓰면 이 lane 과 병합한 뒤 어긋날 수 있습니다.

## 11. 리뷰 반영 수정(2026-12-15)

차단 항목은 없었습니다. 비차단 컨벤션 지적 두 건을 실제 코드로 확인했습니다.

| 지적 | 판정 | 처리 | 검사 |
| --- | --- | --- | --- |
| `editor-markup.rs` `pub(crate) fn keep_default_cursor` 위의 영어 `///` 5줄은 공개 API 가 아님 | 맞음 | `///` 5줄을 지웠습니다. 같은 설명은 이 문서 2.2절과 버그 문서 해결 2번에 있습니다. 동작 변경 없음 | UI `cargo fmt … -- --check` 종료 0, UI `cargo check --quiet … --all-targets --features native-host,inspection` 종료 0(벤더 `f32::EPSILON` 경고 1건뿐) |
| `toast.rs` `is_on_close_button` 의 `close.width() * 0.5` 에 이름 있는 상수가 없음 | 바꾸지 않음 | 지름을 반지름으로 바꾸는 `* 0.5` 는 `toast.rs` 의 기존 패턴입니다(같은 파일 제품 코드 184·1178·1190·1256·1262·1336·1645줄이 모두 `* 0.5`). 이 한 곳만 상수로 빼면 파일 안에서 표기가 갈립니다. 판정은 원으로 그리는 반지름(`CLOSE_SIZE * 0.5`, 1262줄)과 같은 기준입니다 | - |
