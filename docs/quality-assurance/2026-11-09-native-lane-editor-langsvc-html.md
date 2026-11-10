# editor-langsvc lane 4/4 — html (editor-57 H1·H3·H4, editor-49, editor-32)

> 작성일: 2026-11-10(묶음 키 날짜 2026-11-09) · lane `editor-langsvc`(worktree `TAIDE-lanes/editor-langsvc`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.7절 H1~H4, 앞 묶음 QA `2026-11-09-native-lane-editor-langsvc-css-complete-format.md`·`…-css-services.md`·`…-json-css-parse.md`

요약: HTML 하이라이트(H1)·rename(H3)·완성·hover(H4)를 원본 language service와 모든 위치에서 대조한 core와 앱 내장 공급으로 닫았습니다. HTML 링크(H2)는 core·앱 모두 하지 않았습니다(소비자인 3.16 B 링크 UI가 editor lane 소유이고 이 worktree에 없음, 아래 "남은 범위"). 세 행 모두 TS/JS(E6, 허락 P16 대기)가 남아 partial입니다.

## 대상 ID와 판정

| ID | 판정 | 이번 묶음 |
| --- | --- | --- |
| editor-57 | partial 유지 | H1·H3·H4 완료. H2(링크)는 3.16 B 소비자 대기. TS/JS(E6)는 P16 허락 대기 |
| editor-49 | partial 유지 | HTML 포맷은 이전 묶음에서 이미 닫힘(변경 없음). 남은 것은 TS/JS(E6, P16 허락 대기) |
| editor-32 | partial 유지 | HTML 붙여넣기 포맷·onType 없음은 이전 묶음에서 이미 확인(변경 없음). 남은 것은 TS/JS(E6, P16 허락 대기) |

## 이어받은 상태

작업 시작 때 worktree에 앞 작업자의 미완료 HTML 변경이 있었고 유지한 채 이어서 작업했습니다: `docs/utils/2026-11-10-html-web-data.mjs`(자료 표 생성기), `ED/web-data/html-data.rs`(생성물, fmt 안 됨), `ED/html-completion.rs`·`html-highlighting.rs`·`html-rename.rs`, `ED/html-parser.rs` `find_node_before`. `ED/lib.rs`가 없는 `html-hover.rs`·`html-links.rs`를 선언해 crate가 컴파일되지 않는 상태였습니다. `html-hover.rs`를 새로 만들고 `html_links` 선언은 지웠습니다(H2 보류).

## 원본 근거

- 등록: `MON/languages/features/html/htmlMode.js` 6~36줄(완성 트리거 `. : < " = /`, hover, 하이라이트, 링크, rename). worker `MON/languages/features/html/htmlWorker.js` 22~107줄: `doComplete(document, position, htmlDocument, suggest={})`(경로 완성 `doComplete2` 아님), `doHover(document, position, htmlDocument)`(options 없음 → 문서·참조 표시), `findDocumentLinks(document, null)`, `doRename`. 기본 자료 `register.js` 46~48줄 `data: { useDefaultDataProvider: true }`, `clientCapabilities` 없음 → markdown 문서.
- 완성 `MEXT/vscode-html-languageservice/lib/esm/services/htmlCompletion.js` 47~447줄, 자료 `languageFacts/dataProvider.js` 35~113줄(`provideTags`·`provideAttributes`·`provideValues`·`generateDocumentation`), void 판정 `languageFacts/dataManager.js` 24~34줄, 문자 참조 `parser/htmlEntities.js`.
- hover `services/htmlHover.js` 19~218줄, 하이라이트 `services/htmlHighlighting.js` 9~43줄, rename `services/htmlRename.js` 5~51줄, 노드 탐색 `parser/htmlParser.js` 28~53줄(`findNodeBefore`·`findNodeAt`, 문서 루트에서도 루트를 돌려줌).
- Monaco 변환 `MON/languages/features/common/lspLanguageFeatures.js` `CompletionAdapter`·`HoverAdapter`·`RenameAdapter`(368~398줄: `doRename`이 null이면 `toWorkspaceEdit`가 undefined → `rename.js` 101~104줄 "No result." 거절). 빈 markdown hover는 `markdownHoverParticipant.js` 150줄에서 표시하지 않습니다.

## 구현

- 자료 표: `docs/utils/2026-11-10-html-web-data.mjs`가 원본 `webCustomData.js`의 태그 113(입력 순서, `provideTags`)·전역 속성 143·값 집합 38과 `generateDocumentation(item, undefined, true)` markdown·`described`(원본 `attr.description` 참 여부), `htmlEntities.js`의 `;`로 끝나는 문자 참조 2,125개를 `ED/web-data/html-data.rs`로 생성합니다(태그 이름 소문자·중복 없음·ASCII 검사, 생성 뒤 `cargo fmt`). 이번에 다시 실행해 fmt했습니다. MIT 고지를 `THIRD_PARTY_LICENSES.md`에 추가했습니다.
- ED `html-completion.rs` `complete(text, offset, Limits)`: 열기/닫기 태그(열린 요소 닫기, 들여쓰기가 다르면 시작 줄 들여쓰기로 맞춤, 뒤에 `>`가 있으면 생략), 첫 줄 `!DOCTYPE`, 자동 닫기 `$0</tag>`(void 제외), 속성 이름(기존 속성 제외, `="$1"`, 값 집합·style이면 triggerSuggest 명령, handler면 Function 종류, `data-` 속성 모음), 속성 값(따옴표 안 단어 범위, 밖이면 따옴표 추가), 문자 참조. 앞 작업자 구현을 원본과 줄 단위로 대조했고 수정할 차이는 없었습니다.
- ED `html-hover.rs`(새 파일) `hover(text, offset, html_parser::Limits)`: 끝 태그·시작 태그 이름 → 태그 설명(설명 없는 알려진 태그는 빈 문자열 → 앱이 hover 없음), 속성 이름 → `described` 속성의 마지막 일치, 요소 안 `&name;` → `Character entity representing '…', unicode equivalent 'U+XXXX'`(첫 UTF-16 단위, 범위는 `&` 뒤부터), 속성 값 → 값 바로 앞 속성 이름으로 찾은 `described` 값(따옴표 제거). 결과는 `Hover { contents, range }`(byte).
- ED `html-highlighting.rs`(시작·끝 태그 이름, 모두 Read), `html-rename.rs`(`<`·`</` 뒤 UTF-16 태그 길이 범위, 태그 이름 밖이면 편집 없음)는 앞 작업자 구현 그대로입니다.
- 앱 `APP/editor-html.rs`: `provider()`(프로세스 고정 identity), `completion`·`hover`·`highlights`·`rename_edits`(대상 `is_html`: 언어 `html`·Normal·AppFile/Virtual 제외, 입력 상한 `LARGE_FILE_BYTES`).
- 앱 `APP/editor-completion-html.rs`(새 파일, worker `native-html-completion`): JSON 완성 worker 슬롯을 공유(`editor-completion-supply.rs` `json → css → html`), 모든 항목 textEdit·filterText·snippet/plain·명령 전달, 트리거 `. : < " = /`를 `editor-completion-provider.rs` `triggers`에 추가.
- 앱 `APP/editor-documentation-html.rs`(새 파일, worker `native-html-hover`): markdown 한 부분, 빈 내용은 hover 없음. `editor_documentation::providers`·`supply_builtin`에 HTML 분기.
- 앱 `APP/editor-highlights.rs`: LSP 공급자가 없을 때 css/scss에 더해 html도 내장 worker(`native-html-highlights`)로 계산(`has_builtin`, `builtin_highlights`), 범위는 Read 종류로 기존 CSS 결과 형식에 넣습니다.
- 앱 `APP/editor-rename-controller.rs`: 내장 공급자를 문서별로 고름(`builtin_provider(snapshot)`: CSS 또는 HTML identity, `is_builtin`). prepare는 원본 `RenameAdapter`에 `resolveRenameLocation`이 없어 CSS와 같이 단어 위치로 시작합니다.

## 원본과 다르게 둔 점(근거)

- `doRename`이 null(태그 이름 밖)일 때 원본은 "No result." 알림을 띄우지만 native는 편집 없이 끝납니다. native의 외부 LSP rename도 null을 빈 WorkspaceEdit로 처리하는 기존 동작(`APP/lsp-editor-rename.rs` 126줄 `unwrap_or_default`)이라 HTML만 따로 바꾸지 않았습니다. 별도 결정이 필요하면 rename 공통 행에서 다룹니다.
- 원본 `provideValues`는 속성 이름 없이 불리면 예외를 던집니다. native는 같은 지점에서 `Refused`(앱은 결과 없음)입니다. oracle 991위치에서는 이 경우가 나오지 않았습니다(완성 예외 0).

## 검증

- oracle `native/taide-native-editor/tests/fixtures/html-services-oracle.mjs`(`bun <절대 경로>` 1회) → `html-services-oracle.rs`: 원본 `doComplete`(settings `{}`)·`doHover`·`findDocumentHighlights`·`doRename('section')`을 28사례(빈 문서, `<`, DOCTYPE 문서, 대소문자 다른 끝 태그, 들여쓰기 닫기, 암시 닫힘, 빈/따옴표 없는 값, `data-` 속성, handler, 문자 참조, 문서 밖 텍스트의 `&am`, 사용자 정의 요소, form/select 값 집합, 한글·`&hearts;`, 여러 줄 속성, self-close, 주석, script/style, `</d`)의 모든 문자 경계 991위치에서 실행. 완성은 위치마다 항목 수와 항목 전체(라벨·종류·문서 종류와 본문·filterText·삽입 문자열·byte 범위·snippet·명령)의 FNV-1a(UTF-16) 해시, hover는 결과가 바뀌는 위치마다 범위·내용 해시, 하이라이트·rename은 범위 원문. 결과: `{"cases":28,"positions":991,"completionThrows":0,"hovers":463,"highlights":365,"renames":365}`. 불일치 시 `bun …/html-services-oracle.mjs <사례> <byte>`가 원본 항목을 출력합니다.
- `cargo test --quiet --manifest-path …/native/taide-native-editor/Cargo.toml --locked --offline --target-dir …/targets/editor-langsvc --test html-language-services --test html-services --test html-style-format --test css-completion`: 4 + 4 + 7 + 1 통과(새 `tests/html-language-services.rs` 4건: 완성 991위치, hover, 하이라이트·rename, 경계·상한 거절). 실패 테스트를 먼저 보지는 못했습니다: 이어받은 core가 이미 있었고 oracle 검사가 첫 실행부터 통과했습니다(첫 컴파일 오류 1건은 `Edit`에 `PartialEq`가 없어 `assert!(matches!(…))`로 바꾼 테스트 코드 문제).
- `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib … html_tests -- --test-threads=2`: 7 통과(기존 3 + 새 실제 App 4: 닫는 태그 완성 수락·undo·종료 뒤 작업 0, 끝 태그 설명·문자 참조 hover와 공급자 집합={HTML 내장}·종료 뒤 작업 0, 시작·끝 태그 이름 하이라이트, F2 `div`→`section` 두 태그 변경·undo 1회). fmt 뒤 다시 실행해 7 통과.
- 공유 경로 회귀: `cargo test … --lib … -- css_tests editor_rename editor_highlights editor_documentation editor_completion json_tests --test-threads=2 --skip <휴지통 3건>`: 169 통과(CSS rename·하이라이트·hover·완성, LSP rename, JSON 내장 공급 포함). HTML 문서에 새 완성 그룹·내장 하이라이트가 붙어 HTML을 여는 다른 검사도 돌렸습니다: `-- emmet inlay_hints_tests auxiliary_window_tests git_diff_tests explorer_search_tests --test-threads=2 --skip <휴지통 3건>`: 32 통과(HTML emmet 실제 App 포함).
- `cargo check --quiet --all-targets`(editor·app): 통과(경고는 기존 파일 `editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs`·vendor wry·`tests/document-symbols.rs`의 것뿐). `cargo check --quiet …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib`: 통과(ED 변경). `cargo fmt -- --check -l`(editor·app): 출력 없음.

## 남은 범위

- H2 HTML 링크: 원본 `findDocumentLinks(document, null)`은 경로 속성(`src`·`href`·`PATH_TAG_AND_ATTR`)의 값을 `vscode-uri` `URI.parse`로 정리한 target(상대 경로는 그대로, `#id`는 `문서uri#줄,열`)으로 줍니다. 소비자인 3.16 B 링크 표시·열기(`APP/editor-links.rs`)가 editor lane 소유이고 이 worktree에 없어 공급할 곳이 없습니다. core(`ED/html-links.rs`)와 앱 합치기는 3.16 B와 함께 하는 것이 맞습니다(같은 이유로 `ED/lib.rs`의 `html_links` 선언을 지웠습니다).
- 영역 문서 (e)의 HTML 전용 `[A]` 중 untitled·peek 안 완성/hover, readonly(완성 거절·hover 허용은 CSS와 같은 공용 경로), Large 제외(`is_html` 조건), LSP mock과 공존은 이번에 실제 App으로 따로 확인하지 않았습니다. (수정 2026-11-10: untitled 완성·hover와 readonly·Large 판정은 아래 "수정" 절에서 더했습니다.)
- TS/JS(E6)는 허락 P16 대기이므로 editor-57·49·32 모두 partial입니다.

## 수정(리뷰 반영, 2026-11-10)

### 3.7 하위 묶음 "완료"의 범위

- 리뷰: H1·H3·H4(그리고 C4·C5·C7·J1)의 "완료"는 (e)의 언어별 공통 `[A]`(파일·untitled·peek, 외부 공급자 공존, readonly, Large 제외, 닫힘 취소, 종료 뒤 작업 0) 중 일부만 실행한 상태. 타당합니다. 영역 문서의 각 갱신 줄을 "기능 완료(언어별 공통 `[A]`는 (e) 갱신 참조)"로 낮추고 (e)에 언어별 현황 한 줄을 더했습니다. 기능표 editor-57은 처음부터 partial이라 판정은 그대로입니다.
- 추가 실제 App `actual_app의_html_내장_완성_hover는_readonly_large_untitled_조건을_따른다`(공용 절차 `assert_builtin_readonly_large_and_untitled`, CSS와 2회 사용): 파일 문서 끝 태그 hover 범위 → readonly만 바꾼 snapshot은 `applies` 참·hover 공급자 집합={HTML 내장}, Large만 바꾼 snapshot은 둘 다 제외 → untitled HTML 탭(`<div>a</div>\n<p>text</`)에서 HTML 내장 완성 그룹과 닫는 태그 후보 `/p`(단어 후보와 섞이지 않음)·끝 태그 hover 범위 → 종료 tasks 0. readonly·Large를 앱 store에서 바꾸는 실제 프레임 흐름을 판정 단계로 대신한 이유와 흔들림 기록은 css-complete-format QA "C7 공통 `[A]` 보강" 절에 있습니다.
- 남은 HTML 공통 `[A]`: peek 안 완성·hover, HTML을 소유하는 외부 LSP mock과의 실제 App 공존, 닫힘 취소, readonly·Large의 HTML 실제 App 프레임 흐름.
- `APP/editor-documentation-html.rs` 비공개 `hover`의 `///` 주석을 지웠습니다(원본 대응은 css-complete-format QA 표).

### 수정 검증(이번 리뷰 반영 전체, 다른 묶음 QA가 참조)

| 명령 | 결과 |
| --- | --- |
| editor `cargo test --quiet --test css-parser` | 4 통과(새 깊이 검사 1건 포함) |
| editor `cargo test --quiet --test css-parser --test css-completion --test css-navigation --test html-language-services`(비공개 주석 제거 뒤) | 4 + 2 + 4 + 4 = 14 통과 |
| editor `cargo fmt -- --check` | 출력 없음(통과) |
| app `cargo check --quiet --all-targets` | 성공, 기존 경고만(vendor wry·`is_applying`·`zen.rs` mut·`fixture_with_emmet_peek`) |
| app `cargo test --lib -- css_tests html_tests json_tests editor_documentation editor_completion symbol_locations --test-threads=2 --skip <휴지통 3건>`(1차) | 140 중 139 통과, 새 CSS 공통 검사 1건 실패(단어 후보 `color`, 위 실패 기록(1)) |
| 같은 필터 + `emmet`(2차) | 141 중 140 통과, CSS 공통 검사 readonly hover 미도착 1건(실패 기록(2)) |
| app `cargo test --lib -- 내장_완성_hover는 --test-threads=2`(판정 단계로 바꾼 뒤) | 2 통과 |
| app `cargo fmt -- --check` | 출력 없음(통과) |

최종 필터 실행 결과와 wasm 검사는 아래 "수정 최종 검증"에 적습니다.
