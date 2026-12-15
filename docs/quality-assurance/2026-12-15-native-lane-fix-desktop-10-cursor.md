# native lane fix-desktop-10 1/2 cursor: 편집기 겹침 위젯·색 장식·git 거터·markdown 미리보기 커서

> 작성일: 2026-12-15 · lane `fix-desktop-10`(브랜치 `lane/fix-desktop-10`) · 앞 묶음 `2026-12-14-native-lane-fix-desktop-6-cursor.md` 2·3·6·10절의 후보를 원본과 대조해 닫는 묶음 · 기능표 editor-97

## 1. 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| c10-overlay-pointer | partial(지시가 든 네 곳 + 같은 파일의 코드 액션 목록 행은 고침. 같은 갈래의 다른 겹침 위젯 안쪽 커서는 후보로 남김, 5절. 리뷰 반영 10절에서 표기를 partial로 맞춤) | UI `src/editor-completion.rs`, `src/editor-find-widget.rs`, `src/editor-code-actions.rs`, `src/editor-code-lenses.rs`, `src/editor_surface.rs` | UI `editor-completion::completion_목록_행과_더보기와_상세_닫기는_손가락이다`, `editor-find::찾기_위젯_버튼과_옵션은_손가락이고_비활성_탐색은_화살표이며_크기_조절_띠는_os별_크기_조절_커서다`, `editor-code-actions::전구와_사용_가능한_항목과_비활성_표시_전환은_손가락이고_비활성_항목은_화살표다`, `editor-code-lenses::lens_명령은_손가락이고_명령_사이_구분자와_끝_여백은_화살표이며_lens_밖_zone은_i자다`, 실제 App `domains::editor::editor_cursor_tests::실제_app의_찾기_위젯_닫기_버튼은_손가락이다` |
| c10-color-box | fixed | UI `src/editor_surface.rs` | UI `editor-mouse-cursor::인라인_색_장식_상자는_손가락이고_상자_옆_여백과_색_글자는_i자다` |
| c10-git-gutter | refuted(이미 원본과 같음, 검사를 남김) | 없음(검사 파일만 추가) | UI `diff-view::수정_쪽_stage_lane_칸은_손가락이고_hunk_밖_lane은_화살표다`, 실제 App `domains::git::gutter_cursor_tests::실제_app_충돌_시작_줄_lane은_손가락이고_충돌_안_다른_줄과_일반_hunk_lane은_화살표다` |
| c10-markdown-select | fixed(메인 채택 결정: 미리보기 글자 선택 끔, 화살표, 링크 손가락 유지) | UI `src/editor-markup.rs`, `src/editor-markup-aligned.rs`, `src/editor-markup-preview.rs` | UI `editor-markup-preview::미리보기_글자와_코드_블록은_선택되지_않는_화살표이고_링크만_손가락이며_눌러_연다`, `editor-markup-preview::일반_markup_표시의_링크는_손가락이고_글자_선택과_복사는_유지한다`, 실제 App `domains::editor::editor_cursor_tests::실제_app의_markdown_미리보기_글자는_화살표이고_링크는_손가락이다` |

기능표 editor-97은 partial 그대로입니다. 남은 것은 5절 표(같은 갈래의 다른 겹침 위젯 안쪽 커서, hover·완성 세부 글자의 `cursor: default`, 실기 확인)입니다.

## 2. 원본 근거

원본 편집기는 Monaco(`/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm`, 읽기 전용), TAIDE 스타일은 `src/shared/styles/global.css`입니다. 줄 번호는 이번에 직접 읽은 값입니다.

### 2.1 영역별 커서 표(앞 묶음 6절 후보의 원본 대 native)

| 영역 | 원본 커서와 근거 | native 수정 전 | native 수정 뒤 | 검사 |
| --- | --- | --- | --- | --- |
| 완성 목록 행 | 손가락. `suggest.css` 105-115 `.monaco-list-row { cursor: pointer }` | 화살표(행 `Sense::click`, 커서 없음) | 손가락 | UI `completion_목록_행과_…` |
| 완성 행의 "Read More" | 손가락. `suggest.css` 163-169 `.readMore::before` | 손가락(기존) | 손가락 | 같은 UI 검사 |
| 완성 세부 닫기(×) | 손가락. `suggest.css` 163-169 `.codicon-close` | 화살표 또는 세부 글자 I자 | 손가락(세부 글자 뒤에 등록해 덮음) | 같은 UI 검사 |
| 완성 "No suggestions."/"Loading..." | 화살표(`.message`, 행이 아님) | 화살표 | 화살표(바꾸지 않음) | 코드 확인 |
| 찾기 위젯 단추(닫기·이전·다음·선택 영역에서 찾기·바꾸기·모두 바꾸기·바꾸기 열기) | 손가락. `findWidget.css` 127-141 `.button { cursor: pointer }` | 화살표 | 손가락(활성일 때) | UI `찾기_위젯_버튼과_…`, App `실제_app의_찾기_위젯_닫기_버튼은_손가락이다` |
| 찾기 위젯 옵션 토글(대소문자·단어·정규식·대소문자 보존, 숨김 옵션 토글) | 손가락. `toggle.css` 6-19 `.monaco-custom-toggle { cursor: pointer }` | 화살표 | 손가락 | 같은 UI 검사(대소문자) |
| 비활성 단추(일치 없음의 이전·다음) | 화살표. `findWidget.css` 175-178 `.disabled { cursor: default }`, 활성 조건 `findWidget.js` 400-405 | 화살표 | 화살표 | 같은 UI 검사(다음) |
| 찾기 위젯 너비 조절 sash | mac `col-resize`, 그 밖 `ew-resize`. `sash.css` 21-23·50-55, mac 클래스 `sash.js` 232-233, 끄는 동안 전체 커서 고정 `sash.js` 318-346, 찾기 위젯 sash는 상태를 바꾸지 않음(`findWidget.js` 1041) | 화살표 | mac `ResizeColumn`, 그 밖 `ResizeHorizontal`, 끄는 동안 유지. 바꾸기 열기 단추와 겹치는 2px 띠에서는 sash 커서가 이김(`z-index: 35`) | 같은 UI 검사(Mac·Windows, 끄는 중 포함) |
| 전구(코드 액션) | 손가락. `lightBulbWidget.css` 12-14 `:hover`, 거터 배치 48-51 | 커서를 정하지 않음(글자 칸이면 I자, 거터면 화살표) | 손가락(편집기 커서 블록 뒤에 그려 덮음) | UI `전구와_사용_가능한_…`(줄 번호 유무·거터 배치 세 경우) |
| 코드 액션 목록 행(사용 가능) | 손가락. `actionWidget.css` 57-63 `.monaco-list-row { cursor: pointer }` | 화살표 | 손가락 | 같은 UI 검사 |
| 코드 액션 목록 비활성 행·그룹 머리 | 화살표. `actionWidget.css` 115-120 `.option-disabled`·`.group-header { cursor: default !important }` | 화살표 | 화살표 | 같은 UI 검사(비활성 행) |
| 코드 액션 "Show/Hide Disabled" | 손가락. `actionbar.css` 24-29 `.action-item { cursor: pointer }` | 화살표 | 손가락 | 같은 UI 검사 |
| 코드 렌즈 명령 | 손가락. `codelensWidget.css` 34-37 `a:hover` | 손가락(기존) | 손가락 | UI `lens_명령은_…` |
| 코드 렌즈 명령 사이 구분자·끝 여백 | 화살표. 구분자는 `<span>` (`codelensWidget.js` 72-74), 장식 `.codelens-decoration`은 content widget(글자 층 밖)이고 `user-select: none`, 끝 여백 `padding-right: fontSize*0.5`(`codelensWidget.css` 6-18) | I자 | 화살표(장식 상자 전체를 I자에서 뺌) | 같은 UI 검사 |
| 코드 렌즈 zone의 장식 밖 빈 칸 | I자(view-lines가 zone을 덮음, 앞 묶음 2.1절) | I자 | I자 | 같은 UI 검사 |
| 인라인 색 장식 상자 | 손가락. `colorPicker.css` 14-24 `.colorpicker-color-decoration { cursor: pointer }`(0.8em 상자, 여백 0.2em) | I자 | 손가락(상자만, 옆 0.2em 여백은 I자) | UI `인라인_색_장식_상자는_…` |
| 충돌 파일의 충돌 시작 줄 거터 동작 | 손가락. TAIDE `global.css` 424-428 `.taide-conflict-gutter-action { cursor: pointer }`, 장식은 시작 줄 한 줄(`use-editor-git-gutter-and-conflicts.ts` 217-220) | 손가락(앱 `git-editor.rs` 558-562 `lane_line(…, true, …)`) | 그대로 | App `실제_app_충돌_시작_줄_lane은_…` |
| 충돌 영역 안 다른 줄, 일반 파일의 hunk 막대 | 화살표(`taide-gutter-*`에 커서 규칙 없음, Monaco `linesDecorations.css`에도 없음) | 화살표(`lane_line(…, false, …)`) | 그대로 | 같은 App 검사 |
| diff 수정 쪽 stage 거터 | 손가락. `global.css` 424-428 `.taide-diff-gutter-stage`, 장식은 stage 가능할 때 hunk 범위(`diff-pane.tsx` 87-96) | 손가락(UI `diff-view.rs` `lane_press` → `lane_line(…, true, …)`) | 그대로 | UI `수정_쪽_stage_lane_칸은_…` |
| markdown 미리보기 글자(문단·제목·표·목록·인용·코드 블록·인라인 코드) | 화살표, 선택 불가. `markdown-preview.tsx` 5-20에 `select-text` 없음, `global.css` 318 `body { user-select: none }`, TS 전체에 `user-select`를 켜는 곳은 설정 화면 `select-all` 두 곳뿐(`remote-section.tsx` 91, `sync-section.tsx` 51) | I자, 끌어 선택·복사 가능 | 화살표, 선택 안 됨 | UI `미리보기_글자와_코드_블록은_…`, App `실제_app의_markdown_미리보기_…` |
| markdown 미리보기 링크(글자·이미지 링크) | 손가락(UA `a:-webkit-any-link`), 누르면 연다 | I자(선택 가능 label이 I자를 냄), 누르면 연다 | 손가락, 누르면 연다 | 같은 UI·App 검사 |
| hover 문서·완성 세부의 링크 | 손가락. `hoverWidget.css` 25-27 `.monaco-hover a:hover { cursor: pointer }` | I자 | 손가락(공유 `show_span` 수정의 결과) | UI `일반_markup_표시의_링크는_…` |
| hover 문서·완성 세부의 글자 선택 | 선택 가능. `hoverWidget.css` 6-11 `user-select: text` | 선택 가능 | 선택 가능(유지) | 같은 UI 검사(끌어 복사) |

### 2.2 미리보기 안에서 원본이 선택을 허용하는 요소 확인

지시대로 먼저 확인했습니다. 원본 미리보기는 `renderMarkdownToSafeHtml`(`src/shared/lib/markdown.ts` 4-6: `marked` → DOMPurify)의 HTML을 그대로 넣고, 미리보기 컨테이너 클래스(`markdown-preview.tsx` 5-20)에는 선택을 켜는 클래스가 없습니다. 코드 블록(`pre`, `code`)·표·인용 모두 `body`의 `user-select: none`을 물려받습니다. 예외가 될 수 있는 것은 DOMPurify 기본 허용 태그(`node_modules/dompurify/dist/purify.es.mjs` 299 `input`, `textarea`)로 사용자가 raw HTML로 넣은 입력 컨트롤뿐입니다. native는 이 입력을 비상호작용 상자로 그리는 기존 결정(editor-72 행의 2026-11-09 preview-2, `Inline::Input`)이라 선택·편집 대상이 아니고, 이번 묶음은 그 결정을 바꾸지 않았습니다(5절).

## 3. 구현

- 완성(`editor-completion.rs`): 목록 행 응답에 `on_hover_cursor(PointingHand)`, 세부 닫기 응답에 같은 커서. "Read More"는 기존 그대로입니다. 완성 목록은 Foreground 층이라 편집기 커서 블록은 `layer_id_at`로 이미 빠집니다.
- 찾기 위젯(`editor-find-widget.rs`): `icon_button`이 활성일 때만 손가락. sash는 바꾸기 열기 단추 뒤에서 `resize.hovered() || resize.dragged()`이면 OS에 따라 `ResizeColumn`(mac) 또는 `ResizeHorizontal`. 찾기 위젯은 같은 층이고 편집기 위 예약 띠라 편집기 커서 블록과 겹치지 않습니다(`overlay_widgets` 제외도 유지).
- 코드 액션(`editor-code-actions.rs`): 전구 응답에 손가락(전구는 편집기 커서 블록 뒤 `rejoin.paint` 단계에서 그려 마지막 호출이 이김, 앞 묶음 3절의 결정 순서), 사용 가능한 목록 행과 "Show/Hide Disabled"에 손가락. 비활성 행은 툴팁만 둡니다. 편집기 I자 제외 목록에 `bulb_rect`를 넣는 안(앞 묶음 6절 제안)은 쓰지 않았습니다. 전구가 자기 커서를 뒤에서 내므로 같은 결과이고, 지시의 "위젯이 자기 커서를 내는 방식"에 맞습니다.
- 코드 렌즈(`editor-code-lenses.rs`): `Geometry.decorations`(줄마다 장식 상자 = 첫 명령 왼쪽부터 마지막 명령 오른쪽 + `fontSize × 0.5` 끝 여백, zone 높이, 글자 칸으로 자름)를 더했습니다. `editor_surface.rs` 커서 블록의 I자 제외를 명령 사각형에서 장식 상자로 바꿨습니다. 명령 손가락은 기존 코드(앞 단계에서 냄)가 그대로 남습니다.
- 색 장식(`editor_surface.rs` 커서 블록): 다른 층·위젯·고정 줄·스크롤바·peek·코드 렌즈 장식·접기 판정 뒤, 글자 칸 안에서 보이는 줄의 색 상자(`Row::swatches`, 칠하는 상자와 같은 사각형)에 포인터가 있으면 손가락, 아니면 I자.
- markdown(`editor-markup.rs`, `editor-markup-aligned.rs`, `editor-markup-preview.rs`): 미리보기 범위에서 `interaction.selectable_labels = false`, 공유 `show_span`과 이미지 대체 글자는 `selectable(!is_preview)`, 정렬 문단(미리보기 전용)과 미리보기 코드 블록은 `selectable(false)`. 링크(글자·이미지)는 `on_hover_cursor(PointingHand)`. hover 문서(`show`)는 선택 가능 그대로입니다.
- 앱 crate: 제품 코드는 바꾸지 않았습니다. 새 실제 App 검사 파일 두 개를 영역 파일 끝에 선언했습니다(`domains/editor.rs`의 검사 모듈 목록, `domains/git.rs` 끝). `domains/editor.rs`의 선언은 `cargo fmt`(rustfmt `reorder_modules`)가 연속 모듈 목록을 알파벳 순으로 옮겨 `editor_boundary_tests` 뒤에 놓였습니다.
- 사용자 문구 추가 없음.

## 4. 실패 검사 → 통과 기록

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-10`입니다.

수정 전 기준(이번에 실행):

- UI 크레이트 전체 `cargo test --quiet … --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`: 1060 통과, 0 실패(38 실행 파일).
- 앱 lib 필터 `-- domains::editor::editor_drag_drop_tests domains::editor::editor_message_tests editor_markdown application::markdown_tests domains::git::editor_tests domains::git::diff_tests git_gutter --test-threads=2`: 첫 실행은 LSP mock 실행 파일이 없어 16 실패(`tests/support/lsp-mock.rs:11` panic, 모두 mock 경로 때문)였고, `cargo build … --example native-lsp-mock` 뒤 재실행 71 통과, 0 실패(14.23초).

수정 전 실패(검사 작성 뒤, 제품 수정 전 한 번 실행):

| 검사 | 수정 전 결과 |
| --- | --- |
| `editor-completion::completion_목록_행과_…` | 1924줄(목록 행) `left: Default, right: PointingHand` |
| `editor-find::찾기_위젯_버튼과_…` | 857줄(닫기 단추) `left: Default, right: PointingHand` |
| `editor-code-actions::전구와_사용_가능한_…` | 720줄 `left: Default, right: PointingHand`, `line_numbers=false, gutter=true` |
| `editor-code-lenses::lens_명령은_…` | 190줄(구분자) `left: Text, right: Default`(명령 위 손가락 단언은 통과) |
| `editor-mouse-cursor::인라인_색_장식_상자는_…` | 456줄(상자 가운데) `left: Text, right: PointingHand` |
| `editor-markup-preview::미리보기_글자와_코드_블록은_…` | 3545줄(문단 글자) `left: Text, right: Default` |
| `editor-markup-preview::일반_markup_표시의_링크는_…` | 3596줄(링크) `left: Text, right: PointingHand` |
| `diff-view::수정_쪽_stage_lane_칸은_…` | 통과(이미 원본과 같음 → c10-git-gutter refuted 근거) |

각 검사는 첫 실패 단언에서 멈추므로 뒤쪽 단언의 수정 전 상태는 실행으로 보지 못했고 코드로만 판단했습니다: 완성 세부 닫기(커서 없음), 찾기 위젯 sash·끌기(커서 없음), 코드 액션 목록 행·"Show/Hide Disabled"(커서 없음), 코드 렌즈 끝 여백(I자), 미리보기 코드 블록·이미지 링크·끌어 복사(선택 가능 label). 미리보기 검사의 이미지 링크 단언은 첫 실패 실행 뒤에 더했습니다(수정 전 이미지 대체 글자는 `selectable(true)` label이라 I자).

수정 뒤 첫 실행에서 두 검사가 검사 설계 때문에 실패해 검사를 고쳤습니다(제품 코드와 무관).

- 찾기: "dog" 검색은 `RejectCompiler`에서도 일반 검색으로 일치가 생겨 다음 단추가 활성(손가락)이었습니다. 일치가 없는 "fish"로 바꾸고 `find.results().matches.is_empty()` 단언을 더했습니다(원본도 일치가 없을 때만 비활성, `findWidget.js` 402-403).
- 코드 액션: 비활성 행은 "Show Disabled"를 누르기 전에는 목록에 없습니다(`editor-code-actions.rs` `rows`, 원본 action widget 동작). 토글 손가락 단언 → 토글 클릭 → 비활성 행 화살표 단언 순서로 고쳤습니다.

수정 뒤: 새 UI 검사 8개 모두 통과(아래 9절 전체 실행에 포함). 새 실제 App 검사 3개 `cargo test … --lib -- editor_cursor_tests gutter_cursor_tests --test-threads=2` 3 통과(0.92초).

실제 App 검사는 UI 수정 뒤에 써서 처음부터 통과했습니다. 따라서 실제 App 경로(main.rs → `NativeApplication` → 편집기 영역 → 찾기 위젯·markdown 미리보기, git 영역 → `git-editor.rs` 거터)에 닿는다는 것은 통과로만 입증됐고, 수정 전 실패는 같은 UI 경로(`NativeEditor::show_request`, `editor_markup::show_preview`)의 하네스 검사로만 확인했습니다. 앱 crate 제품 코드는 바꾸지 않았으므로 앱 경로는 UI 경로를 그대로 부릅니다(`domains/editor.rs` 7244 `editor_find_widget::paint`, `editor-markdown.rs` 504 `show_preview_blocks`).

## 5. 원본과 다르게 둔 점과 남은 후보

| 표면 | 원본 | native 지금 | 이유 |
| --- | --- | --- | --- |
| hover 문서·완성 세부 본문 글자 | 화살표(`hoverWidget.css` 7 `.monaco-hover { cursor: default }`, `suggest.css` 354-358 `.suggest-details { cursor: default }`)이면서 선택 가능 | I자(선택 가능 label) | 새로 찾은 후보. 앞 묶음 2.3절은 "Monaco hover는 선택 가능 → I자, 같음"으로 판정했지만 원본 CSS가 커서를 `default`로 고정합니다. 선택은 유지하고 커서만 화살표로 두려면 egui label 선택(`label_text_selection.rs` 219·541)이 hover와 끄는 동안 I자를 내는 것을 넘어서야 해서 이번 범위(지시의 네 갈래) 밖으로 남깁니다 |
| 같은 갈래의 다른 겹침 위젯 안쪽 | 색 선택기(`colorPicker.css` 48·73·87 pointer, 150·157 grab, 164 grabbing, 206 pointer), 인라인 제안 도구 모음(`actionbar.css` 24-29 pointer), 참조·문제 peek 목록, AI 인라인 편집 단추, signature help 단추 | 커서를 정하지 않음(`editor-color-picker.rs`, `editor-inline-suggest-toolbar.rs`, `editor-locations.rs`, `editor-problems.rs`, `editor-documentation.rs`에 `on_hover_cursor` 없음, `rg`로 확인) | 지시가 든 대상 밖. 색 선택기·도구 모음 외에는 원본 CSS를 행별로 확인하지 않았습니다 |
| 찾기 위젯 바꾸기·모두 바꾸기 활성 조건 | 검색어가 비어 있지 않으면 활성(`findWidget.js` 404-405) | 일치가 있고 읽기 전용이 아닐 때 활성(`editor-find-widget.rs` 바꾸기 단추 `has_matches && !read_only`) | 커서는 활성 상태를 따르므로 일치 없는 검색어에서 원본은 손가락, native는 화살표입니다. 활성 조건 자체의 차이라 커서 묶음 범위 밖, 후보로 기록 |
| 미리보기 raw HTML 입력(`input` text, `textarea`) | 편집 가능한 입력 컨트롤(I자) | 비상호작용 상자(화살표) | 기존 결정(editor-72, preview-2)을 바꾸지 않음 |
| id 없는 코드 렌즈 명령 | 손가락 없는 `<span>` 제목으로 표시(`codelensWidget.js` 64-71) | 표시하지 않음(앱 `editor-code-lenses.rs` 206이 빈 `command`를 거름) | 커서가 아닌 표시 차이, 이번 묶음에서 바꾸지 않음(후보) |
| 찾기 위젯 sash의 2px 띠를 누른 채 떼기 | sash가 위에 있어 바꾸기 열기 단추를 누르지 않음 | 움직이지 않고 떼면 egui click 판정상 바꾸기 열기가 눌릴 수 있음 | 커서와 별개인 기존 동작, 실기 확인 항목 |

갱신(2026-12-15 fix-desktop-12 cursor): 위 표의 hover·완성 세부 본문 글자, 같은 갈래의 다른 겹침 위젯 안쪽, 찾기 위젯 바꾸기·모두 바꾸기 활성 조건 세 행을 원본대로 고쳤습니다(AI 인라인 편집 단추는 이미 같음). `2026-12-15-native-lane-fix-desktop-12-cursor.md` 1·2절.

## 6. 테스트 부채

- 코드 액션 메뉴의 그룹 머리 줄 화살표는 전용 단언이 없습니다(머리 줄은 `interact`가 없어 커서를 내지 않는 코드만 확인). 필요 시점: 메뉴 행 구성을 바꿀 때.
- 전구의 실제 App 경로(LSP 코드 액션 응답 필요)와 색 장식의 실제 App 경로(LSP 색 응답 필요)는 실제 App 검사가 없습니다. 둘 다 앱이 `NativeEditor`에 넘기는 같은 UI 경로라 UI 하네스로만 덮었습니다. 필요 시점: 앱 쪽 코드 액션·색 장식 배선을 바꿀 때(LSP mock으로 검사 가능).
- 완성 목록의 실제 App 경로 커서 검사 없음(같은 이유, UI 하네스는 `NativeEditor::show_request` 완성 경로를 지남).
- 찾기 위젯 sash 커서는 UI 하네스에서 Mac·Windows 두 OS로 검사했고 실제 App은 닫기 단추만 검사했습니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 완성 목록을 열고 행 위, 선택 행의 ">"(Read More) 위, 세부 창의 × 위 | 손가락 | `suggest.css` 113·168 |
| 찾기 위젯(⌘F)의 단추·옵션 토글 위 / 일치가 없을 때 이전·다음 위 | 손가락 / 화살표 | `findWidget.css` 137·177, `toggle.css` 9 |
| 찾기 위젯 왼쪽 가장자리 위, 그 가장자리를 끄는 동안 | 좌우 크기 조절 커서(mac `col-resize`), 끄는 동안 유지 | `sash.css` 22, `sash.js` 343 |
| 코드 액션 전구 위(글자 칸·거터) / 메뉴의 사용 가능한 항목·"Show Disabled" 위 / 비활성 항목 위 | 손가락 / 손가락 / 화살표 | `lightBulbWidget.css` 13, `actionWidget.css` 60·120 |
| 코드 렌즈 명령 위 / 명령 사이 `|` 위 / 렌즈 줄의 오른쪽 빈 칸 | 손가락 / 화살표 / I자 | `codelensWidget.css` 35, `codelensWidget.js` 72-74 |
| CSS 파일의 `#ff0000` 앞 색 상자 위 / 상자 옆 여백·색 글자 위 | 손가락 / I자 | `colorPicker.css` 23 |
| 충돌 파일의 `<<<<<<<` 줄 거터 막대 위 / 충돌 안 다른 줄·일반 수정 막대 위 / diff 탭 수정 쪽 stage 막대 위 | 손가락 / 화살표 / 손가락 | `global.css` 424-428 |
| markdown 미리보기 글자·코드 블록 위, 끌어 선택 시도 / 링크 위, 링크 누르기 | 화살표, 선택 안 됨 / 손가락, 링크 열림 | `global.css` 318, UA `a` |
| hover 문서의 링크 위 / hover 문서 글자 끌어 선택 | 손가락 / 선택·복사됨(커서는 원본 화살표, native I자 차이는 5절) | `hoverWidget.css` 7-11·26 |

## 8. 기능표·영역 문서

- 기능표 editor-97: 판정 partial 유지, 이번 묶음 결과와 남은 것을 갱신(5절).
- 기능표 editor-72(markdown 미리보기 분할): 미리보기 글자 선택을 끄고 링크 손가락을 더한 사실을 한 줄 덧붙임(판정 complete 유지).
- 영역 문서 `11-remaining-editor-preview.md` editor-97 갱신 단락 끝에 "갱신(2026-12-15)" 한 줄.

## 9. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-10`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 종료 0(벤더 egui `f32::EPSILON` 경고만) |
| UI `cargo test --quiet … --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 1068 통과, 0 실패(수정 전 1060 + 새 8). `snippet_`·`설치된_monaco`는 worktree에 `node_modules`가 없어 빼었고 메인 병합 게이트가 실행 |
| UI `cargo clippy --quiet … --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| UI `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 종료 0(`cargo fmt`로 이번 변경 파일만 정리한 뒤, `git status`로 다른 파일 변경 없음 확인) |
| 앱 `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 종료 0(벤더 경고와 기존 `taide-font` unused dependency 경고) |
| 앱 `cargo test --quiet … --lib -- domains::editor::editor_drag_drop_tests domains::editor::editor_message_tests editor_markdown application::markdown_tests domains::git::editor_tests domains::git::diff_tests git_gutter editor_cursor_tests gutter_cursor_tests code_lenses string_audit --test-threads=2` | 84 통과, 0 실패(17.68초). 수정 전 기준 필터의 71개가 모두 포함되어 통과했고, 새 실제 App 3개와 코드 렌즈·string_audit 검사가 더해짐. 휴지통 검사는 필터에 들지 않음 |
| 앱 `cargo clippy --quiet … --all-targets -- -D warnings` | 종료 0 |
| 앱 `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0(`cargo fmt`가 `domains/editor.rs` 모듈 선언 순서만 정리) |

원격 web crate는 2026-12-14 사용자 결정으로 삭제돼(`native/`에 없음) wasm check는 해당 없습니다. GUI·브라우저는 실행하지 않았습니다. 앱 lib 전체 실행은 하지 않았습니다(메인 병합 게이트).

## 10. 리뷰 반영(2026-12-15)

차단 항목은 없었습니다. 이 묶음에 해당하는 과대 판정 2건과 비차단 1건을 다뤘습니다. 코드 변경은 visual 묶음 10절에 있고, 이 묶음 문서는 표기만 고쳤습니다.

| 리뷰 항목 | 판정 | 처리 |
| --- | --- | --- |
| 1절 표의 `c10-overlay-pointer`가 `fixed(...)`로 적혀 워커 요약의 partial과 어긋남 | 맞음(표기 과장) | 1절 표를 `partial`로 고쳤습니다. 남은 것은 5절 표 둘째 행(색 선택기, 인라인 제안 도구 모음, 참조·문제 peek 목록, AI 인라인 편집, signature help 안쪽 커서)입니다. 코드 변경 없음 |
| `11-remaining-editor-preview.md` 2026-12-15 갱신 문장의 "위 남은 것을 닫았습니다" | 문맥상 과장은 아니지만 표현이 넓음 | "위 남은 것 중 지시가 든 갈래를 고쳤습니다"로 고쳤습니다. 같은 문장 뒤의 editor-97 partial과 남은 항목은 그대로입니다 |
| `domains/editor.rs`의 `editor_cursor_tests` 선언이 모듈 목록 중간에 들어가 다른 lane과 병합 충돌할 수 있음(비차단) | 리뷰 반박 | 이 파일 7731-7768행의 검사 모듈 목록은 알파벳 순 연속 목록이고 `cargo fmt`(rustfmt `reorder_modules`)가 끝에 둔 선언을 정렬 위치로 옮깁니다. 공용 파일 규칙(`docs/research/2026-10-28-native-lane-seams.md` 1.4절 103행)도 모듈 목록은 "새 모듈 한 줄을 정렬 위치에 추가, 충돌해도 정렬 병합"으로 정해 두었으므로 같은 방식입니다. 바꾸지 않았습니다 |

나머지 비차단 항목 중 이 묶음 것(실제 App 검사 3개가 UI 수정 뒤 작성돼 수정 전 실패는 UI 하네스로만 확인, 각 UI 검사의 뒤쪽 단언은 수정 전 실행을 보지 못함, 찾기 위젯 sash 2px 띠의 누름)은 4절·5절·6절에 이미 적힌 그대로이고 이번에 바꾸지 않았습니다. 제품 코드를 되돌려 수정 전 실패를 다시 보는 일은 lane 규칙(04 문서 1.3)상 하지 않습니다.

검증: 이 묶음 문서·영역 문서만 바뀌었습니다. 같은 작업 트리에서 리뷰 반영 뒤 UI 크레이트 전체 1076 통과(이 묶음의 UI 검사 8개 포함, visual 10절 표)와, 9절과 같은 이 묶음 앱 필터(`… editor_cursor_tests gutter_cursor_tests code_lenses string_audit --test-threads=2`)를 다시 실행해 84 통과, 0 실패(18.00초)를 확인했습니다. 리뷰가 "cargo를 실행하지 않고 QA 기록을 믿었다"고 적은 통과 수 중 지금 작업 트리 상태의 것(UI 1074, 앱 84·278)은 이번 실행으로 다시 확인됐습니다(UI는 리뷰 반영 전 1074, 뒤 1076). cursor 묶음 끝 시점의 UI 1068은 그 뒤 visual 묶음이 검사를 더해 같은 상태로 다시 실행할 수 없습니다.
