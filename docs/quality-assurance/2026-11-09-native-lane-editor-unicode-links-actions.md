# editor lane 묶음 3/3: unicode-links-actions

> 작성일: 2026-11-09 · 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/editor`(브랜치 `lane/editor`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/editor`
> 기준 문서: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.4·3.5·3.16 A·B, `15-remaining-settings.md` settings-28 절, `16-remaining-commands-ui.md` commands-ui-43 표(같은 범위 참고)
> 앞 묶음(semantic, occurrence-minimap)의 미커밋 변경은 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| editor-88 Unicode 강조 | complete | 원본 표 생성·계산 이식, 250ms 일정, 배경·테두리, 주석 숨김, 1,000개 배너, disable 3개, hover 문구 |
| editor-89 링크 감지·열기 | complete | `linkComputer` 이식, 1000ms 일정, 밑줄, ⌘ hover 활성색·손가락, ⌘ 클릭·`openLink` |
| editor-34 Monaco 액션 | partial | openLink·unicode disable 3·fontZoom 3·hideHover·toggleAlwaysShowToolbar 팔레트 연결, 남은 13개 목록 고정 |
| editor-32 formatOnType·Paste | partial(변화 없음) | TS/JS 내장 공급(E6)이 허락 P16·결정 9절 1번 대기 |
| settings-28 표시·입력 옵션 반영 | partial | wordWrap·rulers·lineNumbers·renderWhitespace App 검사 4개, 남은 것은 diff showMoves 소비자(git-42) |

## 2. 원본 동작 근거

- Unicode 강조: 11 문서 3.16 A (b)를 원본으로 다시 확인했습니다. 계산 `node_modules/monaco-editor/esm/vs/editor/common/services/unicodeTextModelHighlighter.js` 12-187, 표 `vs/base/common/strings.js` 752-844(`AmbiguousCharacters` 지역 표 선택: `_`로 시작하지 않고 표에 있는 locale만, 없으면 `_default`, locale 표 교집합을 `_common`에 합침), 일정·배너·장식·hover·액션 `vs/editor/contrib/unicodeHighlighter/browser/unicodeHighlighter.js` 41-240·340-460·463-669, 색 `editorColorRegistry.js` 92-93과 `platform/theme/common/colors/editorColors.js` 26-27(`editorWarning.foreground` dark `#CCA700` light `#BF8803`, `editorWarning.background` 없음).
- 링크: `vs/editor/common/languages/linkComputer.js` 24-267, `vs/editor/contrib/links/browser/links.js` 36-372(처음·모델 변경 즉시, 내용 변경 적응형 1000~4000ms, `.detected-link` 밑줄, ⌘ hover 활성, 클릭 제스처, "Follow link (cmd + click)", `editor.action.openLink`은 선택 끝 위치), 색 `editorColors.js` 34(`editorLink.activeForeground` dark `#4E94CE` light `#0000FF`), http(s) 열기 검증은 `crates/taide-infra/src/external_url.rs` 38(원본 Tauri new-window 경로와 같은 검증).
- fontZoom: `vs/editor/contrib/fontZoom/browser/fontZoom.js` 9-43, `vs/editor/common/config/editorZoom.js` 16-17(−5..20), `fontInfo.js` 34-36(× (1 + 0.1 × 수준)).
- hideHover: `vs/editor/contrib/hover/browser/hoverActions.js` 135-150(열린 content hover 닫기, 조건 없음).
- toggleAlwaysShowToolbar: `vs/editor/contrib/inlineCompletions/browser/controller/commands.js` 313-334(Action2, 조건 없음).
- settings-28: 15 문서 settings-28 (b), `src/shared/lib/code-editor-settings.ts` 43-65, `src/features/editor/code-editor.tsx` 284.

## 3. 구현

### editor-88 Unicode 강조

- 자료: `docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs`(bun)가 원본 `strings.js`의 표를 읽어 `native/taide-native-editor/src/unicode-data.rs`(지역 키 16개, 보이지 않는 문자 465개, MIT 출처 `//!`)를 만들고 oracle `tests/fixtures/unicode-highlight-oracle.rs`·`link-computer-oracle.rs`를 씁니다. 다시 만들면 `cargo fmt`를 한 번 돌려 형식을 맞춥니다(생성 직후 표는 rustfmt 형식이 아님).
- ED `src/unicode-highlight.rs`: `Options::standalone(os_locale)`(작업 공간 항상 신뢰 → nonBasicASCII·주석 꺼짐, 문자열 켜짐, `_os`·`_vscode` = OS locale·`en`), `Highlighter::compute(rope, word_at)`(후보 code point → 단어 문맥 판정 → 1,000개 상한·`has_more`·종류별 개수), `reason`(혼동 대상·허용 가능 locale), `might_contain_non_basic_ascii`.
- APP `src/editor-unicode-highlight.rs`(상태는 `domains::editor::State.unicode_highlight`): (문서, 창) 항목별 250ms 일정, 계산 사이 편집은 `DecorationLayer::tracking`으로 추적, 옵션이 바뀌면 새로 계산(배너 닫힘은 유지), `has_more`면 장식 없이 배너(가장 많은 종류의 문구·짧은 Disable 이름·`common.close`), 주석/문자열 토큰 판정은 `editor_section_headers::token_style`(같은 판정을 쓰도록 `is_comment`를 이 함수 위로 옮김). 표시: 배경 `editorUnicodeHighlight.background` Inline 장식 + `Display::paint`의 1px 테두리(폭 0 문자는 caret 위치 2px 상자). hover: 커서 아래 강조 문자의 원본 문구를 본문 tooltip으로. 색 3개는 `editor_highlights::Colors`에 추가(공용 파일 변경 없음).
- 명령: UI `UnicodeHighlightCommand` + `Run::UnicodeHighlight` → `intents::editor::Intent::UnicodeHighlight` → 창 realm 옵션 끄기. Action2라 `editor_action_ids`에서 뺌(`Enablement::Always` 그대로).

### editor-89 링크

- ED `src/link-computer.rs`: 상태 기계·문자 분류·괄호/따옴표 규칙을 UTF-16 단위로 이식, 결과는 rope byte 범위와 url.
- APP `src/editor-links.rs`(상태 `domains::editor::State.links`): 문서별 처음 즉시 계산, 편집 1000ms 뒤 재계산, 사이 편집 추적. 앞 프레임 geometry로 ⌘ hover 활성 링크를 정해 `editorLink.activeForeground` 글자색 Inline 장식과 손가락 커서, 밑줄은 링크 시작 토큰 글자색(활성은 활성색)으로 geometry 위에 그림. ⌘ 누름·뗌이 같은 링크이고 `max_click_dist` 안이면 열기. `open`은 http(s)를 `validate_external_url`로 검증한 뒤 기존 `editor_documentation::open_link`(egui `OpenUrl`, file은 `OpenDocumentationFile`)로 보냄. hover tooltip "Follow link (cmd + click)"(mac 외 "ctrl + click").
- `editor.action.openLink`: `DocumentEdit::OpenLink`(읽기 전용에서도 활성, `editor_action_ids`에 명시 추가) → `show_document`가 각 선택 끝(anchor·head 중 큰 쪽)을 포함하는 링크를 엶.

### editor-34 남은 액션

- 연결: openLink, unicode disable 3, fontZoom 3(`Run::FontZoom` → `Intent::FontZoom`, `State.font_zoom: HashMap<ViewportId, i8>`, `show_document`에서 appearance 복사본의 글꼴·줄 높이에 곱함, 저장 안 함), hideHover(`ED/documentation.rs` `Command::HideHover`, UI `EditorDocumentation::command`가 열린 hover만 닫음, 닫기 공용 `reset_hover`), toggleAlwaysShowToolbar(`Run::ToggleInlineSuggestToolbar` → `toggle_always_shown(context)`).
- 목록 고정 검사 `UI/command-registry.rs` `실행_경로가_없는_monaco_액션은_남은_목록과_같다`: 시작 목록 22개(16 문서 commands-ui-43 (d) 1번의 2026-11-04 값) → 이번 연결 9개(openLink, unicode disable 3, fontZoom 3, hideHover, toggleAlwaysShowToolbar) → 지금 13개. 처음 쓴 "18개"는 셈 오류였습니다(7절).
- `shell_keymap::intent`의 새 Run 3종은 프로젝트 없이도 처리(원본 Action2·EditorAction은 프로젝트 조건 없음).

### editor-32

- 코드 변경 없음. `APP/editor-formatting.rs` 내장 onType 거절은 TS/JS 내장 공급이 없는 지금 그대로 맞습니다.

### settings-28

- `APP/application-settings-editor-display-tests.rs`(선언 `APP/domains/settings.rs` 끝): `Scene::launch_empty_pane` + `OpenFileTab`로 실제 파일 탭을 열고 `update(scene, Change::Code(..))`로 설정 경로를 탄 뒤 표시 변화를 단언. 제품 코드 변경 없음.

## 4. 원본과 다르게 둔 점(근거)

1. Unicode Disable 3개·toggleAlwaysShowToolbar: 원본 standalone은 `IConfigurationService.updateValue`만 하고 standalone 편집기는 그 변경을 듣지 않아(`standaloneCodeEditor.js` 184·218은 편집기 옵션 → 설정 서비스 단방향) 실제로는 바뀌지 않습니다. 결함으로 보고 창 realm 메모리 값으로 실제 반영합니다(11 문서 3.16 A (b)·editor-77의 기존 결정과 같음).
2. 보조 평면 문자: 원본은 `u` 플래그 없는 문자 클래스라 서로게이트 단위로 맞고 같은 문자를 두 번 강조할 수 있습니다. code point 단위로 한 번만 강조합니다(oracle에서 보조 평면 사례를 빼고 손 계산 검사로 확인).
3. 계산 위치: 원본은 worker 계산입니다. 프레임 안 계산(250ms 일정, 비기본 ASCII가 없으면 건너뜀)으로 두었습니다. 큰 문서의 한 번 계산 지연은 성능 확인 범위로 남깁니다.
4. hover: 원본은 hover 위젯 안의 markdown 조각("Adjust settings" 링크 포함)입니다. 문서 hover 공급 구조가 LSP 전용이고 내장 hover 앱 소비(J1)는 langsvc lane 범위라, 같은 문구를 본문 tooltip으로 보이고 링크·quick pick은 두지 않았습니다.
5. 링크 지연: 원본 적응형(1000~4000ms, 측정값 기반) 대신 1000ms 고정(측정 근거 없음, 11 문서 3.16 B (d) 2).
6. 링크 밑줄 색: 원본 CSS `text-decoration`은 글자색입니다. 행 텍스트 장식은 밑줄 색을 고정값으로만 받으므로 링크 시작 토큰 글자색으로 geometry 위에 그립니다(정의 이동 밑줄과 같은 방식).

## 5. 검증(실제 실행)

| 명령(요지) | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs` | exit 0, `{"locales":16,"invisible":465,"unicodeCases":13,"linkCases":13}` |
| `cargo test … taide-native-editor … --test unicode-highlight --test link-computer` | 6 + 2 통과(fmt 뒤 재실행 같은 결과) |
| `cargo check … taide-native-editor --all-targets`, `--lib --target wasm32-unknown-unknown` | 통과(기존 `tests/document-symbols.rs` deprecated 경고만) |
| `cargo check … taide-native-ui --all-targets --features native-host,inspection` | 통과(기존 `tests/workbench.rs` 경고만) |
| `cargo test … taide-native-ui --features native-host,inspection --lib -- command_registry` | 19 통과 |
| `cargo test … taide-native-ui --features native-host,inspection --test editor-documentation` | 14 통과(새 hideHover 1개 포함) |
| `cargo check … taide-native-app --all-targets` | 통과(기존 경고 3개: `is_applying`, `zen.rs`, `fixture_with_emmet_peek`) |
| `cargo test … taide-native-app --lib -- unicode --test-threads=2` | 7 통과(App 5: unicode 2·링크 1·fontZoom 1·toolbar 1, 단위 2) |
| `cargo test … taide-native-app --lib -- settings_editor_display --test-threads=2` | 4 통과 |
| `cargo test … taide-native-app --lib -- command_dispatch --test-threads=2` | 9 통과 |
| `cargo test … taide-native-app --lib -- editor_highlights section_headers selection_highlight shell_keymap editor_documentation minimap settings_editor_display unicode settings_consumers sticky --test-threads=2 --skip remote_files::…` | 81 통과 |
| `cargo check … taide-remote-web --target wasm32-unknown-unknown --lib` | 통과(기존 dead_code 경고만) |
| `cargo fmt --check` app·editor | 통과. UI는 이 묶음과 무관한 커밋된 `src/diff-view.rs`·`tests/diff-view.rs` 차이만 남음 |

실패 뒤 고친 것: fontZoom App 검사는 처음에 팔레트 실행 직후 같은 프레임을 재서 한 단계만 반영된 값(20→22)을 읽었습니다. intent가 다음 프레임에 적용되므로 실행 뒤 한 프레임을 더 돌리게 검사 순서를 고쳤습니다(기대값은 그대로 × 1.2).

## 6. 남은 범위

- editor-34: gotoLine·quickOutline(`PaletteEntry` 확장, commands-ui 팔레트 파일), hover verbosity 2(공급자 미지원이라 원본도 무동작), inPlaceReplace 2(ED 이식 필요), 서식 복사(결정 3 A, arboard HTML 확인), pasteAs·pasteAsText(주입 clipboard), toggleTabFocusMode, showOrFocusStandaloneColorPicker(editor-91, langsvc lane), unicodeHighlight.showExcludeOptions, goToLocation(원본 무동작). commands-ui-43과 같은 범위라 병합 때 중복 구현 여부를 확인해야 합니다.
- editor-32: TS/JS 내장 붙여넣기·onType(E6, P16).
- settings-28: `editorDiffShowMoves` 소비자(git-42).
- editor-88/89 판정 밖: hover 통합, Adjust settings·exclude quick pick, worker 계산, HTML 링크 공급(H2), 적응형 지연, `file://./상대경로`.
- 정리 필요: `native/taide-native-ui/tests/editor-documentation-hide.rs`는 작업 중 잘못 만든 빈 검사 파일입니다(셸 삭제 금지라 비워 둠). 메인이 지워야 합니다.

## 7. 수정(리뷰 반영, 2026-11-10)

### 7.1 과대 판정 보강

- editor-89 (e) "file:// 링크가 파일 탭을 연다" `[A]`가 없었습니다. 새 `[A]` `실제_app_file_링크의_cmd_클릭은_같은_프로젝트_파일을_탭으로_연다`(`APP/application-unicode-links-tests.rs`): 실제 `.txt` 탭에 실제 입력(`egui::Event::Text`)으로 `see file:///…/project/peek.rs `를 넣고, 문서 글자와 `link_computer::compute` 결과(그 url 1개)를 먼저 확인한 뒤, Home 키로 가로 스크롤을 되돌리고 ⌘ hover가 활성색 밑줄을 그릴 때까지(편집 1000ms 뒤 재계산) 프레임을 돌립니다. ⌘ 누름·뗌 뒤 `OpenUrl` 출력이 없고, `controller.snapshot()`의 pane에서 `peek.rs` File 탭이 활성이며 `files`에 문서가 열림을 확인합니다. 경로: `editor_links::State::input` → `editor_links::open` → `editor_documentation::open_link`(file) → `HostCommand::Editor(Command::OpenDocumentationFile)` → `FileRequest::open`(같은 프로젝트·존재 파일 확인) → `Reply::DocumentationFileOpened` → `apply_current_file_link_reply`.
  - 검사 작성 중 실패 3회(모두 검사 쪽 원인, 제품 코드 변경 없음): 링크 전체 rect 중심이 화면 밖(긴 임시 경로) → `file` scheme 부분 rect를 hover, 밑줄 개수 `== 1`(줄바꿈 가능) → `> 0`, 입력 직후 caret이 줄 끝이라 가로 스크롤돼 링크 시작이 보이지 않음 → Home 키. 세 번째 원인은 진단 단언(`link_computer::compute` 결과)으로 링크 감지는 정상임을 확인한 뒤 찾았습니다.
- editor-88 (e) "hover 문구" `[A]`가 없었습니다. `실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`에 단계를 더했습니다: `let b\u{a0}= 2;`의 NBSP 위(문자 rect 왼쪽 1/4 지점)로 pointer를 옮기면 egui tooltip이 `The character U+00a0 is invisible.`(NBSP는 oracle `nbsp_and_soft_hyphen` 사례에서 invisible)을 그립니다. 경로: `show_document`의 `unicode_highlights.range_at` → `unicode_highlight.hover` → `output.response.on_hover_ui`. "Adjust settings" 링크·showExcludeOptions quick pick 없음, LSP hover 위젯과 합치지 않은 별도 tooltip은 그대로 판정 밖(행 비고에 이미 공개)입니다.

### 7.2 비차단 반영

- ⌘ 클릭이 위에 덮인 층(모달·팔레트·hover 위젯)을 뚫고 아래 링크를 여는 문제: `show_document`가 `editor_links::State::input`에 넘기는 표시를 `ui.is_enabled() && output.response.hovered()`일 때만 줍니다(`openLink` 명령 경로의 `is_enabled` 확인과 같은 기준, egui `hovered`는 위 층이 pointer를 가리면 거짓). 기존 http ⌘ 클릭 `[A]`와 새 file `[A]`가 그대로 통과합니다. 덮인 상태의 음성 `[A]`는 만들지 않았습니다(테스트 부채: 팔레트를 링크 위에 띄운 채 ⌘ 클릭 → `OpenUrl` 없음).
- `docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs`의 출력 위치를 lane 절대 경로 대신 `import.meta.url` 기준(`../../native/taide-native-editor`)으로 바꿨습니다. 다시 실행해 같은 요약(`{"locales":16,"invisible":465,"unicodeCases":13,"linkCases":13}`)을 얻고, `cargo fmt` 뒤 `unicode-data.rs` 크기가 이전과 같은 59,415 byte, fixture 두 개도 같은 크기(30,086·1,564 byte)임을 확인했습니다. 원본 Monaco import 경로는 04 규칙대로 메인 저장소 `node_modules` 절대 경로를 유지합니다.
- `THIRD_PARTY_LICENSES.md` "Ported source in `native/taide-native-editor`" 끝에 `unicode-data.rs`(생성 표)·`unicode-highlight.rs`·`link-computer.rs`·`section-headers.rs`·`semantic-tokens.rs`와 oracle fixture 2개의 Monaco 0.56.0 출처(MIT, `LICENSE-MONACO-SNIPPET`)를 추가했습니다(규칙 4.7).
- 리뷰 반박(부분): settings-28 검사 모듈을 `domains/editor.rs` 끝으로 옮기라는 제안은 따르지 않았습니다. `application-settings-editor-display-tests.rs`가 `super::settings_sections_tests::{Scene, update}`(settings.rs 안 비공개 형제 모듈)와 settings.rs의 `super::*`를 쓰므로, 옮기려면 settings lane 파일의 가시성을 바꿔야 해 충돌 범위가 더 커집니다. settings.rs 끝 4줄 추가는 병합 때 정렬 병합으로 풀립니다.
- commands-ui-43 병합 충돌: 이 lane이 `UI/command-registry.rs`(`Run::FontZoom`·`Run::UnicodeHighlight`·`Run::ToggleInlineSuggestToolbar`, `실행_경로가_없는_monaco_액션은_남은_목록과_같다`), `APP/shell_keymap.rs`, `APP/command-dispatch.rs`, `UI/intents/editor.rs`(`DocumentEdit::OpenLink`), `ED/documentation.rs`(`Command::HideHover`)에 fontZoom·hideHover·toggleAlwaysShowToolbar·openLink·unicode disable 실행을 이미 넣었습니다. commands-ui lane이 같은 시각에 commands-ui-43 행·16 문서 절을 고치므로 그 행과 절에는 쓰지 않고, 메인이 병합 때 한곳에서 정리하도록 남깁니다(commands-ui-43의 목록 고정 검사 `실행되지_않는_monaco_액션은_결정과_의존으로_남긴_목록뿐이다`와 이 lane 검사는 같은 목적이라 하나만 남겨야 합니다).

- 기록만 한 리뷰 항목(이번에 고치지 않음, 테스트 부채):
  - 성능: `link_computer::compute`는 줄의 UTF-16 단위마다 byte 대응 `Vec`을 만들고, 링크·Unicode 계산 모두 등급 제한 없이 UI 프레임에서 돕니다. 원본은 두 계산 모두 editor worker에서 하며 50MiB(`isTooLargeForSyncing`)까지 계산하므로 Large 등급을 막는 것은 원본과 다릅니다. 바른 해결은 `spawn_blocking_transient_handle`로 옮기고 revision별 결과를 재사용하는 것입니다. `editor_links::State::display`가 매 프레임 url `String`을 복제하고 `input`이 `EditorGeometry`를 복제하는 비용, 문서에 비ASCII 글자가 하나라도 있으면 `Highlighter::is_candidate`가 모든 글자에 이진 탐색·`HashMap` 조회를 하는 비용도 같은 성능 확인 범위입니다. 재현: 수 MiB 한 줄 Large 파일을 열고 첫 표시·편집 1초 뒤 프레임 시간 측정. 실행 시점: 메인 병합 뒤 성능 게이트.
  - fontZoom: `show_document`의 본문 편집기 appearance에만 곱합니다. 원본 `EditorZoom`은 창 전역이라 같은 창의 diff 편집기·git 편집기도 커집니다. 다른 편집기 표면에 같은 배율을 넘기는 것은 commands-ui-43과 병합할 때 함께 정합니다.
  - 미니맵 접힌 머리 줄 배경이 줄바꿈된 머리 줄의 마지막 행만 칠하는 차이는 occurrence-minimap QA 3.2에 이미 적혀 있습니다.

### 7.3 검사

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/editor -- --test-threads=2 실제_app_file_링크 실제_app_보이지_않는_문자는` | 1회째 hover 통과·file 실패(위 7.1 원인) → 고친 뒤 file 단독 통과 |
| `… --lib -- --test-threads=2 unicode_links_tests semantic selection_highlight editor_links editor_unicode_highlight` | 25 통과(⌘ 클릭 gating 뒤) |
| `bun …/docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs` | exit 0, 같은 요약 |
| `cargo fmt --manifest-path …/native/taide-native-editor/Cargo.toml` 뒤 `-- --check` | 통과 |
| `cargo test --quiet --manifest-path …/native/taide-native-editor/Cargo.toml --test cursor-commands --test unicode-highlight --test link-computer` | 18 + 2 + 6 통과 |
| `cargo check --quiet --all-targets` app, `cargo fmt -- --check` app | 통과(기존 경고 3개만) |
