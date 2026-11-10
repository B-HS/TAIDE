# editor lane 묶음 2/3 — occurrence-minimap (editor-90 · editor-15 · editor-16)

> 작성일: 2026-11-09 · lane: editor (`/Users/hyunseokbyun/development/TAIDE-lanes/editor`, 브랜치 `lane/editor`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.2·3.3·3.16 C, `06-decisions.md` 결정 2 A·9절 1번, `30-pending-permissions.md` P16.
> 앞 묶음(semantic)의 미커밋 변경은 그대로 두고 이어서 작업했습니다. 이 묶음은 두 번에 나눠 진행했습니다(1차: editor-90·접힌 영역 배경, 2차: section header 완료·검증).

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| editor-90 선택 텍스트 발생 강조 | complete | 본문 배경 + 문서 하이라이트 공급자가 없을 때 overview·미니맵 표시까지 실제 App 경로로 연결 |
| editor-15 minimap과 토글 액션 | complete | section header(MARK·region 계산·주석 필터·미니맵 그리기), 접힌 영역 미니맵 배경, 선택 발생 미니맵 표시(editor-90)를 실제 App 경로로 연결 |
| editor-16 sticky scroll | partial | 이 lane이 닫을 CSS 비의존 잔여가 없음. CSS 문서 심볼은 editor-langsvc lane(editor-57 C2), TS/JS 내장 심볼은 사용자 허락(P16·미결 1번) |

## 2. 원본 동작 근거

### 2.1 editor-90 (`MON` = 메인 저장소 `node_modules/monaco-editor/esm/vs`)

- `MON/editor/contrib/multicursor/browser/multicursor.js` 688~900 `SelectionHighlighter`·`_createState`·`_setState`, 230~270 `MultiCursorSession.create`, 380~460 세션 수명, 906~924 `modelRangesContainSameText`.
- `MON/editor/contrib/wordHighlighter/browser/highlightDecorations.js` 59~75·100~109: 공급자가 있으면 `_SELECTION_HIGHLIGHT_OPTIONS_NO_OVERVIEW`(overview·미니맵 없음), 배경은 `editor.selectionHighlightBackground`의 `transparent(0.5)`.
- `MON/editor/common/model/textModel.js` 79·854: `findMatches` 기본 상한 `LIMIT_FIND_COUNT` 999.
- `MON/editor/common/core/range.js` 341~352 `areIntersecting`(맞닿음은 겹침 아님).
- 원본 TS는 `selectionHighlight`·`occurrencesHighlight`를 바꾸지 않습니다(11 문서 3.16 서문).

### 2.2 editor-15 접힌 영역·미니맵 줄 배경

- 접힌 영역: `MON/editor/contrib/folding/browser/foldingDecorations.js` 22·30·42~82(`foldBackground` = `editor.selectionBackground` × 0.3, highlighted 변형의 `minimap: Inline`), `foldingModel.js` 82~100(장식 범위 = 시작 줄 끝 → 끝 줄 끝).
- 미니맵 줄 배경: `MON/editor/browser/viewParts/minimap/minimap.js` 1195~1290(선택 줄 배경이 먼저 줄을 차지, 장식 줄 배경은 `transparent(0.5)`·한 줄 한 색).

### 2.3 editor-15 section header

- 계산: `MON/editor/common/services/findSectionHeaders.js` 전체(region 30~51, MARK 52~118 100줄 묶음·5줄 겹침·`gdm` 플래그, `getHeaderText` 121~126). MARK 정규식 기본값은 `editorOptions.js` 1528줄 `\bMARK:\s*(?<separator>-?)\s*(?<label>.*)$`.
- 일정·필터: `MON/editor/contrib/sectionHeaders/browser/sectionHeaders.js` 33~75(언어 변경·설정 0ms, 내용 변경마다 `RunOnceScheduler.schedule()` 250ms 재예약, 토큰 변경은 예약이 없을 때만 1000ms), 78~95(주석 설정도 folding marker도 없으면 계산 안 함), 117~135(`shouldBeInComments`면 시작 위치 표준 토큰이 Comment일 때만), 162~175(장식 stickiness `GrowsOnlyWhenTypingAfter`, 편집 사이에는 장식으로 위치 이동).
- 그리기: `MON/editor/browser/viewParts/minimap/minimap.js` 74~77(글꼴 크기 9 × pixelRatio, 자간 1px은 배율 미적용), 97~103(글자색 = `editor.foreground`), 843~847(뷰포트 위로 글꼴 높이만큼 확장), 1394~1458(`_renderSectionHeaders`: 시작 줄 순 정렬, 배경 높이 글꼴×1.5·미니맵 배경 RGB α0.7, 기준선 y = 줄 y + 글꼴 크기, 구분선 y+2·두께 0.4, `_fitSectionHeader` 가운데 `…` 줄임). `minimap.css` 65~67: 미니맵 canvas 전체 불투명도 0.9(장식 canvas 포함), 장식 canvas는 본 canvas 위(926·931줄).
- oracle: `docs/utils/2026-11-09-monaco-section-headers-oracle.mjs`(원본 `findSectionHeaders`를 bun으로 직접 실행)의 4사례 출력이 `native/taide-native-editor/tests/section-headers.rs` 기대값과 줄·끝 줄·글자·구분선·주석 필요 여부까지 같습니다.

## 3. 구현

### 3.1 editor-90

| 파일 | 내용 |
| --- | --- |
| `native/taide-native-app/src/editor-selection-highlight.rs`(신규) | `State::display`: 뷰별로 (문서, revision, 선택, 단어 세션, 찾기 검색어·옵션·표시·focus)가 바뀔 때만 다시 계산. 조건: 주 선택이 여러 줄이면 없음, 빈 커서에서 시작한 다음 일치 추가 세션(찾기 위젯 focus가 아닐 때)이면 세션 글자를 단어 단위·대소문자 구분으로 찾고 다중 선택 같은 글자 검사는 건너뜀(7절 수정, 원래 "없음"은 오판), 다중 선택은 찾기 대소문자 옵션 기준 같은 글자일 때만, 찾기 위젯이 focus·표시·검색어 있음이면 검색어를 찾을 글자로 사용, 빈 선택·공백/탭만·UTF-16 200자 초과면 없음, 찾기 위젯이 같은 검색어·옵션(정규식 아님)이면 없음. 일치는 `FindQuery` 리터럴(대소문자·단어 단위는 찾기 옵션), 상한 999·시간 1초, 선택과 같거나 겹치는 일치 제외(원본 병합 루프 그대로). 표시는 배경 `Inline`(α×0.5) + 공급자가 없을 때만 `Overview { Center, editorOverviewRuler.selectionHighlightForeground, minimap: minimap.selectionOccurrenceHighlight }` |
| `native/taide-native-app/src/domains/editor.rs` | `State.selection_highlight` 추가, `show_document`의 `find_layers` 체인에 문서 하이라이트 다음으로 추가. 공급자 유무는 `lsp.highlight_providers(project, latest)` |
| `native/taide-native-app/src/editor-highlights.rs` | `Colors`에 `selection`(`editor.selectionHighlightBackground`, 기존 계산값)·`selection_overview`(기존 `text_overview`) 필드 노출, `is_highlight_model`(20Mi UTF-16·30만 줄 = 원본 `isTooLargeForTokenization`)을 `pub(crate)`로 재사용 |
| `native/taide-native-editor/src/view.rs`, `cursor-commands.rs` | `ViewState::word_match_session(revision) -> Option<&str>`(7절 수정에서 `has_word_match_session` bool을 대체): 빈 커서에서 시작한 add-next-match 세션(native `MatchSession`의 whole_word·match_case가 둘 다 참)의 검색 글자 |

실제 앱 경로: `main.rs` → `NativeApplication::ui` → 편집기 pane → `show_document`(`domains/editor.rs`) → `editor_state.selection_highlight.display` → `find_layers` → `show_request_with_code_lenses`(본문 배경·overview·미니맵 mark).

### 3.2 editor-15 접힌 영역 미니맵 배경

- `native/taide-native-ui/src/editor-minimap.rs` `paint`: 선택 줄 배경 다음, mark 줄 배경 앞에서 `display.hidden_lines()`의 각 범위 머리 줄(시작 줄 − 1)의 줄 끝 byte로 `paint_background`를 부릅니다. 색은 본문과 같은 `appearance.selection × FOLD_BACKGROUND_OPACITY(0.3)`(`editor-paint.rs` 상수를 `pub(crate)`로 공유), 감쇠는 기존 줄 배경과 같은 `HALF_OPACITY × CANVAS_OPACITY`.
- 원본 장식 범위가 시작 줄 끝에서 시작하므로 줄바꿈된 머리 줄은 마지막 행만 칠합니다(줄 끝 byte 기준).
- `display.hidden_lines()`에는 diff 접힘(`extra_hidden_lines`)도 섞이지만 diff 화면은 미니맵을 끄므로(`diff-view.rs` 771줄) 미니맵에서는 접기만 해당합니다.

### 3.3 editor-15 선택 발생 미니맵 표시

editor-90의 Overview 장식이 기존 `marks` → 미니맵 `paint` 경로로 그려집니다. 공급자가 있으면 장식을 만들지 않습니다.

### 3.4 editor-15 section header

| 파일 | 내용 |
| --- | --- |
| `native/taide-native-editor/src/language-configuration.rs` | trait `LanguageRules`에 기본 구현 메서드 `has_region_markers`(기본 false)·`region_marker_length`(기본 None) 추가(추가만, 다른 구현자 영향 없음) |
| `native/taide-native-syntax/src/language-configuration.rs` | `MonacoLanguage` 구현: `fold_markers.is_some()`, `fold_markers.start.first_range(line).map(len)`(원본 `match[0].length`) |
| `native/taide-native-editor/src/section-headers.rs`(신규) | `find`: 주석 설정도 marker도 없으면 빈 결과, region(줄마다 marker 일치 뒤 나머지, 비면 버림, `getHeaderText` = ECMA 공백 trim → `-` 시작이면 구분선 → 앞뒤 `-` 제거) 다음 MARK(100줄 묶음·5줄 겹침, 손으로 만든 매처: ASCII 단어 경계 `\b`, JS `\s`(줄바꿈 포함)를 `is_ecma_whitespace`로 건너뜀, 선택 `-`, label은 줄 끝 문자(`\n`·`\r`·U+2028·U+2029) 전까지 trim 없이, 앞 header의 끝 줄보다 뒤일 때만 추가, 다음 검색은 일치 끝부터). `track`: 편집 사이에 header 시작 byte를 change journal로 옮김(장식 이동 함수 `decoration::moved_marker`, stickiness `GrowsOnlyWhenTypingAfter`의 시작 marker 규칙), journal이 끊기면(`Lagged`) `None` |
| `native/taide-native-editor/src/decoration.rs` | `moved_marker`·`Stickiness::start_sticks_to_previous_character`를 crate 안에서 재사용하도록 `pub(crate)`(동작 변경 없음) |
| `native/taide-native-app/src/editor-section-headers.rs`(신규) | 문서별 일정: 처음·언어 변경은 즉시 계산, 새 revision을 볼 때마다 250ms 재예약(원본 `schedule()`의 debounce), 같은 revision에서 토큰 세대가 바뀌고 예약이 없으면 1000ms. 계산 시 `shouldBeInComments` header는 그 revision 토큰에서 시작 위치 토큰 종류가 `Comment`일 때만 남기고(그 줄 토큰이 무효면 숨김), 시작 위치 순으로 정렬(원본 그리기 전 정렬과 같은 순서). 예약이 끝나기 전에는 표시 중인 header를 `track`으로 현재 revision에 맞춰 옮기고, journal이 끊기면 즉시 다시 계산. Normal 등급이 아니면 항목을 지우고 없음 |
| `native/taide-native-app/src/domains/editor.rs` | `State.section_headers` 추가. `show_document`에서 미니맵이 켜진 문서만 `headers(store, document, editor_syntax.tokens(..), ctx, now)`를 `EditorDisplayOptions.section_headers`에 넣음 |
| `native/taide-native-ui/src/editor_surface.rs`, `editor-minimap.rs` | `EditorDisplayOptions.section_headers: Option<Arc<Vec<SectionHeader>>>`(native-host 전용) → `MinimapFrame.section_headers` → `paint_section_headers`: 뷰포트 시작 행을 글꼴 높이/미니맵 줄 높이만큼 위로 넓힘, 숨겨진 줄 header 제외, label이 있으면 미니맵 폭 전체 배경(높이 9×1.5, 미니맵 배경 RGB α0.7) + 9pt 글자(자간 1px/배율, 기준선 = 줄 top + 9), 폭을 넘으면 원본 `_fitSectionHeader` 그대로 가운데 `…`, 구분선은 배경 top + 2px/배율에 두께 0.4px/배율. 배경·글자·선 모두 미니맵 canvas 불투명도 0.9를 곱함. 텍스처(`render_image`) 위 painter로 그리므로 `ImageKey`는 바꾸지 않음 |

실제 앱 경로: `main.rs` → `NativeApplication::ui` → 편집기 pane → `show_document`(`domains/editor.rs`) → `editor_state.section_headers.headers` → `editor_presentation.options.section_headers` → `NativeEditor` 그리기 → `editor_minimap::paint` → `paint_section_headers`.

## 4. 원본과 다르게 둔 점(근거)

1. editor-90 내용 변경 뒤 재계산 시점: 원본은 기존 장식을 편집에 따라 옮겨 두고 300ms 뒤 다시 계산합니다. native는 revision이 바뀐 프레임에 바로 다시 계산합니다(최종 결과 같음, 300ms 동안의 중간 표시만 다름). 입력은 보통 선택을 비우므로 대부분 즉시 지워지는 원본과 같습니다.
2. editor-90 "편집기 text focus 없음" 판정은 찾기 위젯 focus로 대신합니다. 원본은 이벤트(선택·찾기 상태·내용 변경) 때만 다시 판정하므로 focus만 바뀐 경우의 순간 상태는 다를 수 있습니다.
3. editor-90 선택이 비어 있지 않은 상태에서 시작한 add-next-match 세션은 세션 없이 현재 선택으로 계산합니다(세션 검색어 = 그 선택 글자). native 세션은 찾기 옵션을 쓰지 않고 대소문자·단어 단위를 끈 상태로 시작하므로(기존 native 차이) 그 세션의 옵션은 따로 쓰지 않습니다. 원본은 이 세션의 옵션을 시작 시점 찾기 옵션으로 정하고 찾기 옵션이 바뀌면 세션을 끝내므로, 찾기 옵션을 그대로 쓰는 쪽이 원본과 같습니다. 빈 커서에서 시작한 세션은 7절에서 고쳤습니다.
4. editor-90 문서 하이라이트 공급자 유무는 LSP 공급자만 봅니다. 원본은 Monaco 내장 CSS/SCSS/LESS·HTML·TS/JS 공급자도 있어 그 언어에서는 미니맵·overview가 없지만, native에는 그 내장 공급자가 아직 없어(editor-langsvc lane C4·H1, P16) 단어 하이라이트도 textual로 동작합니다. 내장 공급자가 생기면 같은 판정에 합쳐야 합니다.
5. section header 계산 위치: 원본은 editor worker에서 비동기로 계산합니다. native는 UI 프레임에서 동기로 계산합니다. 계산 대상이 Normal 등급(2MiB·5만 줄 미만, `CR/taide-model/src/file.rs` 6~7줄)뿐이고 debounce 250ms 뒤 한 번이라 11 문서 3.2 (d) 3·2-5의 `spawn_blocking`·작업 예산·취소 플래그는 두지 않았습니다. 2MiB 근처 파일에서 편집 멈춤 뒤 한 프레임 비용이 남은 위험입니다(아래 6절).
6. section header 전달 형태: 11 문서 3.2 (d) 5-1의 `SectionHeaders { document, revision, items }` 대신, APP가 매 프레임 표시 목록을 현재 revision으로 옮겨(`track`) 그 문서의 표시 옵션에만 넣습니다. revision이 다르면 비우는 방식은 입력 중 header가 깜박이므로 원본(장식 이동)과 다릅니다.
7. 주석 필터의 언어 비교: 원본은 토큰 언어 = 그 위치 언어를 함께 확인하지만 단일 언어 토큰에서는 항상 같습니다. native 토큰에는 위치별 언어 id가 없어 토큰 종류만 봅니다. 편집 직후 다시 토큰화되지 않은 줄(`is_valid` 거짓)은 숨깁니다(원본은 이동된 이전 토큰으로 판정).
8. 원본 장식의 `collapseOnReplaceEdit`(장식 범위 전체를 바꾸는 편집이면 접힘)은 재현하지 않았습니다. 시작 위치만 옮기며 250ms 뒤 재계산으로 정리됩니다.
9. 글꼴 굵기 500은 egui에 없어 기본 굵기, 글꼴은 egui proportional 9pt입니다(원본 `DEFAULT_FONT_FAMILY`).
10. 미니맵이 꺼진 문서는 계산하지 않습니다(원본은 계산하지만 그려지는 곳이 미니맵뿐이라 화면 결과가 같음). peek 편집기는 미니맵을 끄므로(`editor-locations.rs` 1629줄) 따로 넣지 않습니다.

## 5. 검증

실제 실행 명령과 결과(lane target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor`, 모두 `--locked --offline`):

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- selection_highlight --test-threads=2` | (1차) 9 통과(단위 5 + 실제 App 3 + 필터에 걸린 기존 1). 처음 실행에서 기대값 오류 3건(원문 `foo baz`의 `foo b` 발생 누락, Cmd+D 수정 키, 같은 선택 재설정은 세션을 끝내지 않음)을 원본 기준으로 고친 뒤 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-editor/Cargo.toml --test section-headers` | (2차) 4 통과(region·MARK 혼합, CRLF·주석/marker 없는 언어, 100줄 묶음 경계, 신규 편집 사이 위치 이동·`Lagged`) |
| `bun …/docs/utils/2026-11-09-monaco-section-headers-oracle.mjs` | (2차) 원본 `findSectionHeaders` 4사례 출력이 위 ED 기대값과 같음 |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --test editor-minimap` | (2차) 20 통과(section header 그리기 1·접힌 영역 배경 1 포함) |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- selection_highlight minimap section_header --test-threads=2` | (2차, 정렬 추가 전) 12 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- minimap_tests --test-threads=2` | (2차, 정렬·그리기 순서 검사 추가 뒤) 1 통과 |
| `cargo check --quiet --all-targets`: editor · syntax · UI(`--features native-host,inspection`) · app | 통과(경고는 이 lane이 바꾸지 않은 `tests/document-symbols.rs`·`tests/workbench.rs`·`zen.rs`·`editor-code-actions.rs`·`application-inlay-hints-tests.rs`·vendor뿐) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(동결 crate의 기존 경고만) |
| `cargo fmt -- --check`: editor · syntax · app | 통과 |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check` | 이 묶음 파일은 통과. 차이는 이 lane이 바꾸지 않은 `src/diff-view.rs` 156줄·`tests/diff-view.rs` 654·679줄(git-diff 영역, HEAD 상태)뿐이라 손대지 않음 |

검사 내용:

- `[C]` `src/editor-selection-highlight-tests.rs` 5건: 한 줄 선택의 다른 발생·α×0.5 배경·공급자 유무에 따른 Overview, 여러 줄·빈 선택·공백만·201자(200자는 표시), 찾기 위젯 같은 검색어(대소문자 옵션 포함)·정규식이면 표시, 다중 선택 같은 글자/다른 글자/빈 보조 커서, 찾기 위젯 focus 시 검색어·단어 단위 옵션.
- `[A]` `src/application-selection-highlight-tests.rs` 3건(`domains/editor.rs` 끝에서 선언): `.txt` 실제 파일에서 본문 배경 rect 2개와 미니맵 rect, 여러 줄 선택 시 없음, 찾기 위젯 같은 검색어면 없음; 빈 커서 + Cmd+D(실제 keymap 경로) 뒤 강조 없음(7절에서 오판으로 정정, 지금은 세션 단어의 다른 발생을 강조), 다른 선택으로 바꾸면 다시 표시; `--native-highlights` mock 공급자가 있는 `.rs`에서 본문 배경만 있고 미니맵 rect 없음.
- `[C]` `native/taide-native-editor/tests/section-headers.rs` 4건: `// #region Foo`·`// #region -`(구분선만)·`// #region`(버림), `// MARK: - Bar`·`// MARK: Baz`, `// MARK:` 뒤 빈 줄·`fn x()`(label `fn x()`, 범위 6~8줄), `XMARK:`(버림), `// MARK:Tail  `(trim 없음), `// MARK: -`; CRLF, 주석만/marker만/둘 다 없음; 99·100·101줄 경계의 MARK가 한 번만, 묶음 끝 `// MARK:`가 다음 묶음 줄을 label로; 줄 삽입 뒤 줄 번호 이동, header 시작에서 입력하면 시작이 뒤로 밀림, journal 끊김이면 `None`.
- `[U]` `tests/editor-minimap.rs` `section_header는_미니맵_줄_위에_9px_글자와_0_7_배경_구분선을_그리고_빈_label은_선만_그린다`: 글자 1개 "Foo"·9pt, 배경 rect 1개(높이 13.5, 미니맵 top, α0.7×0.9), 구분선 2개(빈 label header는 선만). `접힌_영역의_시작_줄은_미니맵에_선택색_0_3_배경을_반투명_행으로_표시한다`: 접기 전 없음, 접은 뒤 머리 행 배경 1개, 같은 행의 선택이 줄을 먼저 차지하면 없음, 커서를 옮기면 다시 표시.
- `[A]` `src/application-minimap-tests.rs` 1건: 실제 `.ts` 파일의 `// MARK: - Foo`·`//#region Bar`가 미니맵 9pt 글자로 줄 순서("Foo","Bar")대로 그려지고 문자열 안 `"MARK: X"`는 없음; 실제 입력(`// MARK: Q` + Enter) 직후 프레임에서 "Foo"가 옛 위치에 그려지지 않음(위치 이동), 250ms 이상 지난 뒤 "Q","Foo","Bar"; `FoldCommand::FoldAll` 뒤 미니맵에 `selection×0.3×0.45` 배경 rect가 생김.

## 6. 남은 범위

1. editor-16: CSS 문서 심볼(editor-langsvc lane C2), TS/JS 내장 심볼(P16·06 문서 9절 1번 사용자 허락).
2. section header 테스트 부채: 2MiB 근처 Normal 파일의 편집 멈춤 뒤 동기 계산 한 프레임 비용은 측정하지 않았습니다. 성능 게이트(메인 병합 때)에서 느리면 `spawn_blocking_transient_handle`로 옮기는 것이 다음 단계입니다. HTML 안 `<script>`처럼 위치별 언어가 다른 토큰의 주석 판정(4절 7번)은 실제 사례가 생길 때 확인합니다.
3. Large 등급 파일은 미니맵 자체가 없음을 `[U]`(`미니맵_휠과_읽기_전용_클릭은_스크롤하며_대형_제한은_폭을_예약하지_않는다`)와 APP `headers`의 등급 확인으로 덮고, 별도 `[A]`는 두지 않았습니다.

## 7. 수정(리뷰 반영, 2026-11-10)

### 7.1 차단: 빈 커서에서 시작한 Cmd+D 세션의 선택 발생 강조

- 리뷰 지적이 맞습니다. 원본 `MON/editor/contrib/multicursor/browser/multicursor.js`: `MultiCursorSession.create`(230~270)가 빈 커서면 `currentMatch`를 단어로 두고 `wholeWord = matchCase = true`로 시작하지만, 첫 Cmd+D의 `_getNextMatch`(297~312)가 `currentMatch`를 꺼내며 `null`로 비우고, `_setSelections`(437~441)가 `_ignoreSelectionChange` 안에서 선택을 바꾸므로 세션은 살아 있습니다. 그래서 `SelectionHighlighter._createState`(772~840)는 `getSession` 가지로 들어가 `currentMatch === null`이고, 세션 글자(`searchText`)를 `wholeWord`·`matchCase` 참으로 찾아 다른 발생을 강조합니다. 세션이 있으면 다중 선택 같은 글자 검사(`modelRangesContainSameText`)도 건너뜁니다. 원래 구현은 native `match_selection`이 `current_match`를 첫 실행에서 바로 소비하는데도 세션이 있으면 `None`을 돌려 원본과 달랐습니다.
- 수정: `ED` `CursorMemory::word_match_session(revision) -> Option<&str>`와 `ViewState::word_match_session`을 bool 대신 두고, `APP/editor-selection-highlight.rs` `search`가 세션 글자가 있으면(찾기 위젯 focus가 아닐 때) 그 글자를 `match_case = whole_word = true`로 찾습니다. 다중 선택 같은 글자 검사는 세션이 없을 때만 합니다. 찾기 위젯 비교는 원본 규칙(같은 글자·`matchCase` 같음·`wholeWord` 같음·정규식 아님)으로 바꿨습니다. 세션이 없을 때는 이 두 옵션이 찾기 옵션과 같아 이전 결과와 같습니다.
- 찾기 위젯 focus: 원본은 편집기 blur(`onDidBlurEditorText`, 413~415)에서 세션을 끝내므로 찾기 위젯에 focus가 있으면 세션이 없습니다. native는 그때 세션을 무시합니다.
- 남은 차이(이 행 판정 밖, editor-15·찾기 영역): 원본은 세션 시작 때 찾기 상태의 `searchString`을 세션 글자로 바꾸고 `wholeWordOverride`·`matchCaseOverride`·`isRegexOverride`를 겁니다(`_beginSessionIfNeeded` 393~420). 그래서 원본에서 찾기 위젯이 열려 있으면 세션 동안 선택 발생 강조가 항상 꺼집니다. native Cmd+D는 찾기 상태를 바꾸지 않으므로 native에서는 사용자가 넣은 찾기 검색어·옵션이 세션과 같을 때만 꺼집니다. 또 native 세션은 편집기 blur로 끝나지 않아, 찾기 위젯에서 돌아오면 세션이 다시 쓰입니다(원본은 이미 끝난 세션이라 현재 선택과 찾기 옵션으로 계산).
- 실제 앱 경로: `main.rs` → `NativeApplication::ui` → `show_document` → `editor_state.selection_highlight.display`(`state.word_match_session`) → `find_layers` → 본문 배경·overview·미니맵 mark.

### 7.2 검사

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/editor selection_highlight -- --test-threads=2` | 1회째 9 통과·1 실패(새 단위 검사의 기대값 오류: 찾기 위젯 focus + 같은 검색어면 원본도 없음. 정규식 옵션으로 바꿈) → 2회째 10 통과 |
| 같은 명령 `-- --list` | 실제 App 3건(`application::domains::editor::selection_highlight_tests::*`)·단위 6건·기존 1건이 걸림 |
| `cargo check --quiet --all-targets`: editor · app | 통과(기존 경고만) |
| `cargo test --quiet --manifest-path …/native/taide-native-editor/Cargo.toml --test cursor-commands --test unicode-highlight --test link-computer` | 18 + 2 + 6 통과 |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(ED 공개 API 이름 변경, 동결 crate 기존 경고만) |
| `cargo fmt -- --check`: editor · app | 통과(app은 새 검사 파일 3개를 `cargo fmt`로 정리한 뒤) |

- `[C]` 새 단위 `빈_커서에서_시작한_다음_일치_추가_세션은_세션_글자를_단어_단위_대소문자_구분으로_강조한다`: `foo bar foo bar\nFOO BAR foo barx`에서 커서 1 + `AddNextMatch` → `[8..11, 24..27]`(FOO 제외), 두 번째 → `[24..27]`, 찾기 위젯이 "foo"·대소문자·단어 단위로 열려 있으면 없음, 찾기 옵션이 기본이면 다시 `[24..27]`, 찾기 위젯 focus(정규식 옵션, "bar")면 세션 대신 찾기 검색어 `[4..7, 12..15, 20..23, 28..31]`, 커서 5에서 새 세션 "bar" → `[12..15]`(BAR·barx 제외).
- `[A]` `실제_app_빈_커서에서_시작한_다음_일치_추가는_세션_단어의_다른_발생을_단어_단위_대소문자_구분으로_강조한다`(이전 `…_선택_발생_강조를_하지_않는다`를 고쳐 씀): `.txt` `foo bar foo bar\nFoo foobar foo`에서 실제 ⌘D 키 → 선택 `[0..3]`, 강조 `[8..11, 27..30]`(Foo·foobar 제외)와 본문 배경 rect 2개·미니맵 rect; 두 번째 ⌘D → 선택 `[0..3, 8..11]`, 강조 `[27..30]`·배경 rect 1개; 선택을 `8..11`로 바꾸면 세션이 끝나 찾기 기본 옵션으로 `[0..3, 16..19, 20..23, 27..30]`.
