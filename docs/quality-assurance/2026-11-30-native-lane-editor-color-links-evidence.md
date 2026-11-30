# native lane editor-color 묶음 links-evidence (editor-57 H2·공통 [A], editor-32, settings-28)

> 작성일: 2026-11-30 · lane `editor-color`(worktree `TAIDE-lanes/editor-color`, 브랜치 `lane/editor-color`) · 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.7절 H2·(e), 3.4절, 3.16 B, `docs/handoff/native-completion/15-remaining-settings.md` settings-28 절, 앞 묶음 QA `2026-11-30-native-lane-editor-color-color.md`, `2026-11-09-native-lane-editor-langsvc-html.md` 54·63줄, `2026-11-09-native-lane-editor-langsvc-json-css-parse.md` 110줄

요약: HTML 문서 링크(H2)를 원본 `findDocumentLinks`와 target 정리 규칙대로 이식해 bun oracle 34사례 전부 일치를 확인했고, 기존 링크 표시·열기(`APP/editor-links.rs`)에 HTML 내장 공급자로 합쳤습니다. 같은 문서를 가리키는 링크(`#id` → `#줄,열`)는 원본 Monaco처럼 그 편집기 안에서 커서를 옮기도록 열기 경로를 보강했습니다(파일·untitled). 공통 `[A]`로 JSON peek 안 완성, HTML peek 안 완성·hover, HTML untitled 링크, readonly·Large의 실제 프레임 흐름, peek 닫힘 취소를 실제 App으로 확인했습니다. editor-32 CSS onType 부정 단언은 요청 경로가 끝났음을 확인한 뒤 텍스트 불변을 보도록 바꿨고, settings-28은 settings 경로의 `editorDiffShowMoves` App 검사를 더해 complete로 판정했습니다. editor-57은 TS/JS(E6)가 남아 partial입니다.

## 대상 ID와 판정

| ID | 판정 | 내용 |
| --- | --- | --- |
| editor-57 | partial 유지 | H2 완료, JSON·HTML 공통 `[A]` 보강. 남은 것은 E6(P16)과 전체 게이트 |
| editor-32 | partial 유지 | CSS onType 부정 단언 보강. 남은 것은 TS/JS(E6) |
| settings-28 | complete | 마지막 소비자 `editorDiffShowMoves`의 settings 경로 App 검사 추가 |

## 원본 동작 근거

- 링크 공급: `MEXT/vscode-html-languageservice/lib/esm/services/htmlLinks.js` 전체(`normalizeRef`·`validateRef`·`getWorkspaceUrl`·`createLink`·`validateAndCleanURI`·`findDocumentLinks`, `#id`를 `<문서 uri>#줄,열`(1부터)로 바꾸고 없는 id는 문서 uri), 경로 속성 표 `languageFacts/dataManager.js` 35~78줄. Monaco worker는 `findDocumentLinks(document, null)`로 부릅니다(`MON/languages/features/html/htmlWorker.js` 64~73줄, documentContext 없음 → 상대 경로는 그대로, base는 기억만).
- `validateRef`의 정규식 `/\b(w[\w\d+.-]*:\/\/)?[^\s()<>]+(?:\([\w\d]+\)|([^[:punct:]\s]|\/?))/`은 끝 대안 `\/?`가 빈 문자열과 맞아 "ASCII 단어 글자(`[A-Za-z0-9_]`)가 하나라도 있음"과 같습니다(native `is_valid_reference`).
- 공급자 합치기: `MON/editor/contrib/links/browser/getLinks.js` 111~132줄(`ordered(model).reverse()`라 언어 지정 HTML 공급자가 `*` 기본 링크 공급자 뒤), `LinksList._union` 75~110줄(뒤 공급자 링크가 겹치거나 닿는 앞 링크를 대체). 둘 다 끝나야 표시가 바뀝니다.
- 열기: `MON/editor/contrib/links/browser/links.js` 193~232줄. target 없는 링크는 `resolve`가 `missing`으로 거절되고 standalone 알림 서비스(`standaloneServices.js` 195~215줄)가 `console.warn`만 하므로 화면 변화가 없습니다. 같은 모델을 가리키는 링크는 `openerService.js`의 `extractSelection`(`L?줄(,열)?(-L?줄(,열)?)?`)과 TAIDE opener가 같은 모델에서 `false`를 돌려주는 규칙(`TS/shared/lib/bridge/editor-opener-bridge.ts` 41~42줄) 때문에 Monaco 기본 `StandaloneCodeEditorService.doOpenEditor`가 그 편집기에서 위치를 잡고 가운데로 보입니다(선택 없으면 아무 일 없음).
- 외부 LSP 공존: 언어 서버 목록은 원본 Tauri와 native가 같은 `crates/taide-lsp/resources/lsp-servers.json`(`src-tauri/Cargo.toml` 68줄 `taide-lsp`, `crates/taide-lsp/src/manifest.rs` 42~46줄 고정 목록)이고 json·css·scss·html을 소유하는 서버가 없습니다. 따라서 "JSON·HTML을 소유하는 외부 LSP와 내장 서비스의 공존"은 원본에도 생기지 않는 경로입니다.
- editor-32: CSS·HTML은 원본에 onType 공급자가 없습니다(앞 묶음 QA). settings-28 diff 2종은 `TS/features/git/diff-view.tsx` 80~81줄.

## 구현

- ED `html-links.rs`(앞 시도에서 작성, 이번에 원본과 다시 대조): `document_links(text, document_uri, Limits)`. 입력 바이트·토큰·URI 작업 상한(`Capacity`). ED `json-schema-uri.rs` `clean_link_target`(`URI.parse` 예외 → `None`, file의 query 제거, 같은 문서가 아닌 file의 fragment 제거, `toString(true)`).
- APP `editor-html.rs` `links`(문서 모델 URI = `editor_json_validation::resource_uri`), `editor-links.rs`: HTML 문서(`is_html`: Normal·AppFile/Virtual 제외)는 기본 링크를 계산한 뒤 감독 worker `native-html-links`로 HTML 링크를 구하고, 답이 오면 `union`으로 합쳐 한 번에 바꿉니다(취소 `AtomicBool`, 문서가 닫히거나 다시 계산하면 `Pending` drop으로 취소). target 없는 링크도 밑줄·hover 문구는 보이고 열기만 없습니다.
- APP `editor-links.rs` `reveal_own`(이번 묶음): 링크 URL이 보기 문서의 모델 URI와 같고 fragment가 `L?줄(,열)?(-…)?`이면 그 보기에서 선택·접힘 펼침·가운데 보이기, 위치가 없으면 아무 일 없음, 다른 자원이면 기존 `open`. `domains/editor.rs`의 링크 열기 반복이 먼저 부릅니다. 원본 `validatePosition`처럼 줄·열을 1 이상으로 맞추고 범위를 넘으면 끝으로, 대리쌍 중간이면 한 칸 앞으로 둡니다.
- APP `editor-formatting.rs`: 검사 전용 `is_requested(view)`(요청 항목 또는 실행 중 내장 작업 유무).
- 검사 도구: `experiments/lsp-coordinator-spike/src/bin/mock-server.rs`에 `--native-locations-cross-file-json`(정의 → 같은 폴더 `peek.json`) 모드 추가, `APP/application-inlay-hints-tests.rs`의 peek fixture를 `fixture_with_peek(mode, 파일 이름, 내용)`로 일반화(기존 `fixture_with_emmet_peek`은 같은 값으로 그것을 부름).

## 원본과 다르게 둔 점(근거)

1. 원본 `isPathAttribute`는 `PATH_TAG_AND_ATTR[tag]`가 prototype 이름(`constructor` 등)이면 함수에 `indexOf`를 불러 예외를 던지고 문서 전체 링크가 사라집니다. 원본 결함이라 재현하지 않고 다른 링크를 유지합니다(crate 검사 1건).
2. 원본은 링크 재계산 지연에 적응형 debounce를 씁니다. native는 3.16 B의 고정 1000ms를 그대로 씁니다(앞 묶음 QA `2026-11-09-native-lane-editor-unicode-links-actions.md`).
3. HTML 링크는 이 영역 공통 규칙대로 Large 이상 등급을 제외합니다(기본 링크는 등급과 무관).
4. 차이가 아니라 3.16 B 열기 경로의 정정: 기본 링크 공급자의 `file://<같은 파일>#줄,열` 링크도 이제 `OpenDocumentationFile`(탭 열기 요청) 대신 그 보기 안에서 이동합니다. 원본 TAIDE opener가 같은 모델이면 `false`를 돌려 Monaco가 원래 편집기에서 처리하는 것과 같습니다(분할 pane에서도 누른 편집기가 움직임). 다른 파일 링크와 위치가 아닌 fragment는 기존 경로 그대로입니다.

## 검증

| 명령 | 결과 |
| --- | --- |
| `bun …/native/taide-native-editor/tests/fixtures/html-links-oracle.mjs` | 원본 `getLanguageService().findDocumentLinks(document, null)` 34사례 생성(앞 시도의 fixture와 같은 172줄로 다시 생성) |
| editor `cargo test --test html-links` | 3 통과(oracle 34사례 범위·target, prototype 이름 태그 비재현, 입력·토큰·URI 상한). `cargo fmt` 뒤 다시 3 통과 |
| editor `cargo test --no-fail-fast`(crate 전체) | 89 binary 482 통과, 실패 0, 무시 1(기존) |
| editor `cargo check --lib --target wasm32-unknown-unknown`, `cargo check --all-targets` | 오류 없음(기존 경고만) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib`, `cargo check --tests --features inspection` | 둘 다 오류 없음(remote-web 자체의 기존 경고) |
| app `cargo build --example native-lsp-mock` | 새 mock 모드 포함 빌드 |
| app `cargo test --lib -- html_tests::actual_app의_html은_경로 …` (첫 실행, `reveal_own` 전) | 1 실패: `local id link` 단계에서 `#top`(→ `file://…#4,9`)을 ⌘ 클릭해도 커서가 움직이지 않음. 링크 계산·합치기·http 열기·target 없는 링크 무동작까지는 통과 |
| app `cargo test --lib -- html_tests::actual_app의_html은_경로 html_tests::actual_app의_html_peek json_tests::actual_app의_json_peek는_내장 css_tests::actual_app의_css는_입력_포맷 --test-threads=2` | 4 통과 |
| app `cargo test --lib -- 실제_diff_이동_표시는_settings_경로로 --test-threads=2` | 1 통과 |
| app `cargo test --lib -- json_tests unicode_links_tests colors_tests settings_editor_display_tests editor_formatting editor_links documentation completion_tests string_audit inlay_hints_tests git_diff_tests --test-threads=2 --skip <휴지통 lib 검사 3개>` | 99 통과, 실패 0(`reveal_own`의 fragment 규칙 수정 뒤 실행) |
| app `cargo check --all-targets` | 오류 없음. 이 묶음의 새 경고 없음(남은 dead_code는 앞 묶음의 `BLACK`·`show_or_focus_standalone`, 기존 `is_applying`·`fixture_with_emmet_peek`(emmet 검사가 `inspection` 기능 전용)) |
| `cargo fmt -- --check`(app·editor) | 처음에 이 묶음 파일만 차이 → `cargo fmt`로 정리, `git status`로 다른 파일 변경 없음 확인, 다시 검사 차이 없음 |
| `cargo fmt --manifest-path experiments/lsp-coordinator-spike/Cargo.toml -- --check` | 차이 있음. 모두 이 묶음이 고치지 않은 기존 줄(`use serde_json` 정렬, 긴 index 식, `tests/native-session.rs`)이라 정리하지 않았습니다 |

실제 App 검사(모두 `NativeApplication` kittest 프레임, 진짜 창 없음):

- `html_tests::actual_app의_html은_경로_속성_링크를_기본_링크와_합쳐_보이고_cmd_클릭으로_url과_같은_문서_id_위치를_연다`: 기본 공급자는 http 2개만 찾고, HTML 공급자를 합친 결과가 4개(`href` URL, 본문 URL, `#top` → `<uri>#4,9`, `foo bar:baz` → target 없음). ⌘ 클릭은 `OpenUrl` 1회, target 없는 링크는 출력 없음, `#top`은 같은 보기의 커서를 id 위치로. `observe_file`로 Large 등급이 되면 HTML 링크가 빠지고 기본 링크 2개만, readonly Normal로 돌아오면 4개와 열기 유지. untitled HTML 탭의 링크 target은 `untitled:<tab>#4,9`이고 ⌘ 클릭으로 그 탭 안에서 이동, 탭을 닫으면 링크 항목 회수, 종료 뒤 `tracked_count() == 0`.
- `html_tests::actual_app의_html_peek는_내장_완성과_hover를_공급하고_닫으면_완성요청을_취소한다`: 다른 파일 `peek.html` peek에서 HTML 내장 그룹의 `/p` 완성 수락·디스크 불변·undo, `⌘K ⌘I`로 끝 태그 `div` hover, peek 닫힘이 대기 중 완성 요청을 취소, 종료 뒤 작업 0.
- `json_tests::actual_app의_json_peek는_내장_schema_완성을_공급하고_닫으면_완성요청을_취소한다`: `peek.json` peek에서 JSON 내장 그룹의 `title` 완성 수락·디스크 불변·undo, 닫힘 취소, 종료 뒤 작업 0.
- `css_tests::actual_app의_css는_입력_포맷_공급자가_없어_닫는_중괄호_입력을_포맷하지_않는다`(보강): 실제 `}` 입력 프레임 뒤 `is_requested` 거짓, 같은 `FormatEditorInput`(Type `}`) 제출이 `false`·여전히 요청 없음 → 텍스트 불변. 대조로 같은 문서·revision의 Paste 입력 제출은 `true`·요청 생김 → 요청이 끝난 뒤 범위 포맷 결과와 같음.
- `settings_editor_display_tests::실제_diff_이동_표시는_settings_경로로_켜면_열린_diff_탭에_그리고_끄면_지운다`: 임시 git 저장소의 작업 트리 diff 탭(좌우 두 쪽에 `middle2`)에 기본값에서는 이동 표시 없음, settings 경로로 켜면 `Code moved to line 8-11`, 끄면 사라지고 좌우 보기 유지.

## 실행 기록

- 이 묶음 시작 시 worktree에는 앞 묶음(color)의 변경과 함께 H2 core·oracle·앱 연결·실제 App 검사 1건이 미커밋으로 있었습니다(앞 시도). 원본 `htmlLinks.js`·`dataManager.js`·`getLinks.js`와 다시 대조해 유지했고, 그 검사의 첫 실행이 같은 문서 `#id` 이동에서 실패해 `reveal_own`을 더했습니다.
- `reveal_own` 첫 판은 같은 문서 URL 뒤의 위치가 아닌 fragment(`#foo`)를 "아무 일 없음"으로 처리했으나, 원본은 `extractSelection`이 맞지 않으면 fragment가 남은 URI로 TAIDE opener에 가서 같은 파일을 1줄 1열로 엽니다. 위치가 아닌 fragment는 기존 `open` 경로로 넘기도록 고친 뒤 회귀 99건을 실행했습니다.
- 셸은 단일 명령만 썼고 저장소 상태 변경(git add 등)은 하지 않았습니다. 공용 파일 변경: `experiments/lsp-coordinator-spike/src/bin/mock-server.rs`(모드 한 개 추가, 기존 arm 뒤), `APP/application-inlay-hints-tests.rs`(peek fixture 일반화, 기존 호출 결과 동일).
- 실행하지 않은 검사: emmet 검사(`--features inspection` 전용, `fixture_with_emmet_peek`이 같은 값으로 새 도우미를 부르도록 바뀜)는 이 lane에서 `inspection` 기능 빌드를 하지 않아 실행하지 않았습니다. 메인 병합 게이트에서 실행이 필요합니다.

## 남은 범위

- editor-57: E6 TS/JS(허락 P16), 전체 게이트. JSON·HTML을 소유하는 외부 LSP 공존은 원본에 없는 경로라 검사 대상에서 뺐습니다(위 근거).
- editor-32: TS/JS 붙여넣기·onType(E6).

## 수정(2026-11-30, editor-color lane 리뷰 반영)

차단 항목은 없었습니다. 판정은 editor-57 partial, editor-32 partial, settings-28 complete 그대로입니다(리뷰가 세 판정 모두 타당하다고 봄).

- 과대 판정(J3·공통 `[A]`의 외부 공급자 공존): 고정 서버 목록 근거는 리뷰도 맞다고 봤고, 완료 표현 안에 "JSON의 실제 App 공존 검사는 없고 J1 consumer 검사로 갈음했다"는 사실을 남기라는 지적에 따라 기능표 editor-57 비고의 "공통 `[A]`가 닫혔습니다" 문장 바로 뒤에 그 단서를 붙였습니다. 이 QA의 "남은 범위"와 영역 문서 3.7 J3·`[A]` 갱신 줄은 이미 "실제 App 공존 검사 대상에서 뺐다·consumer 검사로 갈음"이라고 적고 있어 그대로 둡니다.
- 과대 판정(J2): 리뷰가 정직하다고 본 대로 TAIDE JSON에는 `format: color` schema가 연결되지 않아 사용자 화면에 J2 견본이 나타나지 않는다는 점을 기능표 editor-57 비고에도 한 문장으로 적었습니다(color QA 차이 6).
- 비차단(링크 Entry의 언어 추적): `APP/editor-links.rs` `Entry.is_html`이 바뀌면 Entry를 새로 만들어 곧바로 다시 계산합니다. 근거와 검사는 color QA "수정" 절 비차단 3(앱 단위 `editor_links::tests::저장으로_html이_된_문서는_편집없이_곧바로_html_링크를_합친다`, 수정을 끈 빌드에서 실패 확인).
- 비차단(`#id` 위치 계산 비용): `ED/html-links.rs`가 링크마다 문서 앞을 다시 훑던 것을 정렬한 offset으로 문서를 한 번 훑는 `positions`로 바꿨습니다. `cargo test --test html-links` 3 통과(oracle 34사례).
- 원본과 다르게 둔 점 5(추가): 상대 경로 링크(`href="style.css"`)는 밑줄·hover 문구는 보이지만 ⌘ 클릭은 아무 일도 하지 않습니다. native `open_link`가 상대 참조를 `Url::parse`로 읽지 못하기 때문입니다. 원본은 `URI.parse`가 이를 `file:///style.css`로 바꿔 TAIDE opener에 보내고 존재하지 않는 `/style.css` 열기를 시도합니다(문서 위치와 무관한 루트 경로라 원본 결함). 결함을 재현하지 않으려고 그대로 둡니다.
- 비차단(공용 검사 도구): `mock-server.rs` 모드 목록 한가운데의 새 모드와 `fixture_with_peek` 일반화는 다른 lane과 병합 충돌이 날 수 있습니다. emmet 검사(`APP/application-emmet-tests.rs`, `--features inspection` 전용)는 이번에 실행해 15건 중 14 통과(일반화한 `fixture_with_peek`을 쓰는 peek 검사 포함), CSS 축약 Tab 수락 1건이 결정적으로 실패했습니다. 색 연결을 끈 빌드에서도 같아 이 lane의 색 연결 때문은 아니며, 원인은 확인하지 못했습니다(color QA "수정" 절 비차단 10).
- 공용 테스트 도우미 변경: color QA의 새 실제 App 검사가 쓰도록 `APP/application-json-tests.rs`의 `new_untitled`를 `pub(super)`로 열었습니다(동작 변경 없음).
