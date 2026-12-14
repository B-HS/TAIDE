# fix-desktop-7 1/1 (open-default): html·htm·svg·csv 기본 열기를 코드 편집기로

> 작성일: 2026-12-14 · lane `fix-desktop-7`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-7`, 브랜치 `lane/fix-desktop-7`) · 묶음키 `open-default`
> 근거: 사용자 결정 `docs/acknowledge/2026-12-14-native-text-preview-default-editor.md`, lane 지시문의 "메인 채택 결정" 1~7, 기능표 preview-1·2·3

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-6 | fixed | `native/taide-native-ui/src/explorer.rs`(`TEXT_PREVIEW_EXTENSIONS`, `default_open_mode`, 확장자 helper), `native/taide-native-app/src/open_with.rs`(`Registry`가 경로마다 고른 방식 기억, `forget`, 기본과 같은 선택은 지움) | 앱 통합 `tests/open-with.rs`: `open_with_기본은_html_htm_svg_csv만_편집기이고_나머지_미리보기_형식은_미리보기다`, `open_with는_고른_방식을_양방향으로_기억하고_기본과_같은_선택은_기억을_지워_상한을_쓰지_않는다`, `open_with의_미리보기_선택도_탭경로변경으로_옮기고_마지막_탭_닫힘과_project_close에서_지운다`. 앱 lib 실제 App(`src/application-open-default-tests.rs`, `domains/preview.rs` 끝에서 선언): `실제_app_탐색기_클릭은_html_htm_svg_csv를_편집기로_png_pdf_xlsx를_미리보기로_그린다`, `실제_app_html은_탐색기_우클릭과_탭_다시열기로_미리보기와_편집기를_오가고_탭을_닫으면_편집기_기본으로_돌아온다`, `실제_app_검색_결과로_html_줄에_들어가면_편집기에서_그_줄로_가고_미리보기를_고른_경로는_미리보기를_유지한다`. 메뉴 노출 보강: `tests/explorer.rs` `open_with_하위메뉴는_preview_파일에서만_editor_preview_선택을_반환한다` |

## 2. 원본 근거

- 기억: `src/entities/editor/open-with-registry.ts` 전체. 값은 `'editor'` 한 종류(`OpenWithOverride = 'editor'`), `setOpenWithOverride(path, null)`이 지움, 상한 `OPEN_WITH_OVERRIDE_MAX_ENTRIES = 200`, 넘치면 가장 오래 쓰지 않은 경로부터 버림(`Map` 재삽입 순서), `pruneOpenWithOverrides(keepPaths)`.
- 지우는 시점: 탭 닫힘(`src/entities/layout/tab-path-change.ts` 159 `deps.setOpenWithOverride(path, null)`), 경로 변경 이동(같은 파일 257-263: 옛 경로 값을 읽어 지우고 새 경로에 같은 값), 프로젝트 닫힘(`src/app/providers/ipc-sync-provider.tsx` 322 `pruneOpenWithOverrides`).
- 그리는 표면 판정: `src/widgets/editor-area/pane-node-view.tsx` 76·132 `activePreviewKind = openWithOverride === 'editor' ? null : resolvePreviewKind(파일 이름)`. 경로와 기억만 보고, 어떤 경로로 열렸는지는 보지 않습니다.
- 탐색기 메뉴: `src/features/explorer/file-tree-context-menu.tsx` 91-122(노출 조건 `resolvePreviewKind(row.name) !== null`, 항목 `explorer.openWith` → `explorer.openWithEditor`·`explorer.openWithPreview`, 체크 표시 없음), 처리 `src/widgets/explorer/explorer-container.tsx` 199-206(기억을 바꾸고 `openRowFileTab(row, false)`로 고정 탭).
- 탭 메뉴: `src/features/tab/tab-context-menu.tsx` 94-156 중 156-163(`tab.reopenEditorWith` → 같은 두 항목, 체크 표시 없음), 처리 `src/widgets/editor-area/pane-tab-bar.tsx` 228-229.
- 위치가 있는 열기와 기억: 원본에서 `setOpenWithOverride`를 부르는 곳은 탐색기 메뉴(`explorer-container.tsx` 200·204), 탭 메뉴(`pane-tab-bar.tsx` 228·229), 경로 변경(`tab-path-change.ts` 159·262·263)뿐입니다(`rg -n "setOpenWithOverride" src`). 검색 결과·정의로 이동·문서 링크는 기억을 바꾸지 않고, 표면은 위 `pane-node-view.tsx` 132가 경로만으로 정합니다. 그래서 원본에서 미리보기가 기본인 html에 검색 결과로 들어가면 미리보기가 그려지고 줄 이동은 보이지 않습니다.

## 3. 구현

- UI crate `explorer.rs`: `preview_kind` 옆에 `pub const TEXT_PREVIEW_EXTENSIONS: [&str; 4] = ["html", "htm", "svg", "csv"]`와 `pub fn default_open_mode(file_name) -> OpenMode`를 두었습니다. 판정은 확장자 기준입니다(svg와 png가 같은 `PreviewKind::Image`, csv와 xlsx가 같은 `PreviewKind::Spreadsheet`이므로). `preview_kind`가 없는 파일과 위 네 확장자는 `Editor`, 나머지 preview 형식은 `Preview`입니다. 확장자 추출(`rfind('.')`, 맨 앞 점은 확장자가 아님, 소문자화)은 `preview_kind`와 같은 규칙을 private `extension`으로 함께 씁니다.
- 앱 `open_with.rs`: `Registry`가 `VecDeque<(String, Mode)>`로 경로마다 고른 방식을 기억합니다. `set(path, mode)`는 먼저 그 경로의 기억을 지우고, 고른 방식이 그 경로의 기본(`default_open_mode`)과 같으면 기억하지 않습니다(기본으로 돌아감). 다르면 뒤에 넣고 200개를 넘으면 가장 오래 쓰지 않은 것부터 버립니다. `surface(path)`는 preview 형식이 아니면 `Editor`, 맞으면 기억한 방식 또는 기본으로 `Editor`/`Preview(kind)`를 돌려줍니다. 수명 규칙은 원본 그대로입니다: 그 경로의 마지막 탭이 닫히면 `forget`(`close_path`, `reconcile`의 닫힌 탭), 프로젝트가 닫히면 다른 프로젝트에 열려 있지 않은 경로를 `prune`, 탭 경로가 바뀌면 옛 경로의 기억을 지우고 같은 방식을 새 경로에 `set`(새 경로의 기본과 같으면 기억하지 않음).
- 메뉴는 바꾸지 않았습니다. 탐색기 `Action::OpenWith`(`domains/explorer_search.rs` 2196-2205)와 탭 `Intent::ReopenWith`(`domains/preview.rs` `apply_preview_intent`)는 원래부터 `Registry::set`을 양방향으로 불렀고, 바뀐 `set`이 양쪽을 기억하므로 html에서 "미리보기"를 고르면 미리보기, "에디터"를 고르면 편집기로 열립니다. 원본 메뉴에 현재 방식 체크 표시가 없어 native도 두지 않았습니다.
- 세션: 기억은 메모리에만 있고 세션에 저장하지 않습니다(원본도 모듈 변수). 세션 복원으로 다시 그려지는 html·svg·csv 탭은 새 기본대로 편집기입니다. 저장 형식은 바꾸지 않았습니다.
- svg·csv·html을 편집기로 열 때는 다른 텍스트 파일과 같은 `domains/editor.rs` 6437-6500(missing draft·거절·실패·적재 `load_files`·`show_document`) 경로를 씁니다. 새 처리는 없습니다.

### 3.1 열기 경로 표(메인 채택 결정 4번)

모든 일반 열기는 `TabKind::File { path }` 탭을 만들고, 파일 탭은 한 곳에서만 그려집니다: `domains/editor.rs` 6429-6436(`let TabKind::File { path } = &tab.kind` → `if let Surface::Preview(kind) = self.open_with.surface(path)` → `show_preview_tab`, 아니면 편집기). `rg -n "show_preview_tab\(" native/taide-native-app/src` 결과는 정의(`domains/preview.rs` 839)와 이 호출(`domains/editor.rs` 6434) 둘뿐이고, `rg -n "\.surface\(" native/taide-native-app/src -g '!*tests*'` 결과는 이 호출과 미리보기 캐시 정리(`domains/preview.rs` 524·597, 그리는 표면과 같은 판정으로 캐시 대상을 고름)뿐입니다. 그래서 아래 경로는 모두 같은 판정을 지납니다. 경로별로 판정을 따로 하는 곳은 없어 고친 열기 경로는 없습니다.

| 열기 경로 | 탭을 만드는 코드 | 표면 판정 |
| --- | --- | --- |
| 탐색기 클릭(preview 탭)·더블클릭(고정 탭) | `domains/explorer_search.rs` 2177 `Command::OpenFileTab { preview }` → `domains/editor.rs` 652-660 → `host.rs` 395 `open_file_tab`(`TabKind::File`) | `editor.rs` 6433 |
| 탐색기 "다른 프로그램으로 열기…" | `explorer_search.rs` 2196-2205(`open_with.set` 뒤 고정 탭) | 같음 |
| 탐색기 "옆으로 열기" | `explorer_search.rs` 2184-2193 → `editor.rs` 665-668 `layout_open_tab_in_split` | 같음 |
| 빠른 열기 | `domains/commands.rs` 118-130 `OpenPaletteFile` → `host::open_file_tab` | 같음 |
| 검색 결과 | `explorer_search.rs` 612 `open_search_match` → 624 `layout_open_tab` | 같음 |
| 문서 링크 | `editor-links.rs` 522 → `editor-documentation.rs` 990-1016 `OpenDocumentationFile` → 685-725 `TabKind::File` | 같음 |
| 정의로 이동·참조 위치 | `symbol-location-host.rs` 92-100 | 같음 |
| breadcrumb | `breadcrumb-host.rs` 41 | 같음 |
| Problems 항목 | `domains/editor.rs` 743 `open_problem` → 763 `layout_open_tab` | 같음 |
| 드래그해서 열기 | `domains/shell.rs` 523-550 `open_dropped_paths` → `open_file_tab` | 같음 |
| 파일 열기 대화상자 | `domains/shell.rs` 822 `Command::OpenFileTab` | 같음 |
| IDE 요청 openFile | `ide-tools.rs` 131 `open_file` → 55 `TabKind::File` | 같음 |
| 외부 열기(CLI·단일 인스턴스) | `external-open.rs` 222 `host::open_file_tab` | 같음 |
| 터미널 파일 링크 | `terminal_tabs.rs` 90 → 284 `open_tab_in_split` | 같음 |
| Git 변경 파일 열기 | `domains/git.rs` 1752·2027 `Command::OpenFileTab` | 같음 |
| 세션 복원 | 저장된 layout의 `TabKind::File` 그대로 | 같음(기억은 비어 있으므로 기본) |
| 최근 파일 | native에 파일 단위 최근 목록 진입점이 없음(`rg -n -i "recent" native/taide-native-app/src` 결과는 최근 프로젝트 `app-menu.rs` 43·`domains/shell.rs` 244뿐) | 해당 없음 |

### 3.2 위치가 있는 열기(메인 채택 결정 5번)

- 새 기본에서 html·svg·csv는 위치가 있는 열기에서도 편집기로 열려 그 줄로 갑니다(`실제_app_검색_결과로_…` 앞부분).
- 사용자가 그 경로에 "미리보기"를 기억시켜 둔 상태에서 위치가 있는 열기가 오면 기억이 이깁니다(미리보기를 그리고 기억을 바꾸지 않음). 원본도 위치가 있는 열기는 기억을 바꾸지 않고(2절 마지막 항목) 표면을 경로와 기억으로만 정하므로, 미리보기가 기본이던 원본 html에 검색 결과로 들어가면 미리보기였습니다. 같은 규칙이고 코드 변경은 없습니다. 검사: `실제_app_검색_결과로_…` 뒷부분(기억을 미리보기로 둔 뒤 같은 검색 결과를 누르면 그 탭이 활성이고 표면은 `Preview(Html)`).

## 4. 실패 검사 → 통과 기록

새 검사를 먼저 쓰고 구현 전 코드에서 실행했습니다.

`cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-7 --test open-with` (구현 전): `2 passed; 3 failed`

```
open_with_기본은_html_htm_svg_csv만_편집기이고_나머지_미리보기_형식은_미리보기다 panicked at tests/open-with.rs:142:9:
assertion `left == right` failed: page.html  left: Preview(Html)  right: Editor
open_with의_미리보기_선택도_탭경로변경으로_옮기고_마지막_탭_닫힘과_project_close에서_지운다 panicked at tests/open-with.rs:235:5:
assertion `left == right` failed  left: Preview(Html)  right: Editor
open_with는_고른_방식을_양방향으로_기억하고_기본과_같은_선택은_기억을_지워_상한을_쓰지_않는다 panicked at tests/open-with.rs:196:5:
assertion `left == right` failed  left: Preview(Image)  right: Editor
```

`cargo test … --lib … -- open_default_tests --test-threads=2` (구현 전): `0 passed; 3 failed`

```
실제_app_html은_탐색기_우클릭과_탭_다시열기로_… panicked at src/domains/../application-open-default-tests.rs:310:5:
assertion `left == right` failed  left: Preview(Html)  right: Editor   (탭을 닫은 뒤 기본으로 돌아오는 단언)
실제_app_검색_결과로_html_줄에_들어가면_… panicked at src/application-auxiliary-window-tests.rs:122:9: phase=revealed line
실제_app_탐색기_클릭은_html_htm_svg_csv를_… panicked at src/application-auxiliary-window-tests.rs:122:9: phase=page.html
```

구현 뒤 첫 실행에서 실제 App 검사 2개가 검사 쪽 이유로 실패했고 검사를 고쳤습니다(구현은 그대로).

- `실제_app_탐색기_클릭은_…`: `phase=book.xlsx`. 텍스트 바이트로 만든 xlsx는 읽기 실패 문구(`preview.spreadsheet.loadFailed`)가 아니라 다른 형식으로 해석될 수 있어, 미리보기가 그려졌다는 근거를 "그 탭의 시트 캐시에 결과(통합 문서 또는 실패)가 생김"으로 바꿨습니다. pdf는 실패 문구가 그려지는 것을 그대로 봅니다. 또 png를 실행 뒤에 쓰던 순서를 `project_state` → png 쓰기 → `launch`로 바꿔 트리 적재와의 경쟁을 없앴습니다.
- `실제_app_html은_…`: 310행 `left: Preview(Html)`. 레이아웃에서 탭이 사라진 프레임에 바로 단언했는데, 기억을 지우는 `reconcile`은 다음 프레임의 preview tick에서 돕니다. 단언을 "탭이 0개이고 표면이 편집기"를 기다리는 `step_until`(기본 제한 시간 그대로)로 바꿨습니다. 기억을 지우지 않는 결함이면 여전히 제한 시간에 실패합니다.

위 "구현 전" 실패 출력은 두 검사를 고치기 전 버전으로 얻은 것입니다. 고친 뒤의 두 검사가 구현 전 코드에서 실패한다는 문장은 처음에는 추론이었고, 리뷰 반영 때 실제로 실행해 확인했습니다(10.2절: 구현 전 `open_with.rs`로 `0 passed; 3 failed`, 실패 지점 `phase=page.html`·`phase=closed`·`phase=revealed line`).

구현 뒤: `--test open-with` `5 passed`, `--lib -- open_default_tests` `3 passed`(8절 최종 실행 포함).

## 5. 바꾼 기존 검사

| 검사 | 파일 | 바꾼 것 | 이유 |
| --- | --- | --- | --- |
| `실제_app_html과_오디오_미리보기는_준비되기_전에_로딩_표시_없이_빈_배경을_둔다` | `src/application-preview-tests.rs` | 실행 직후 `open_with.set(page.html, Mode::Preview)` | html 미리보기 화면 자체를 보는 검사라 미리보기를 명시적으로 고른 뒤 계속 검사 |
| `실제_app_미리보기는_외부_수정과_삭제와_프로젝트_닫힘을_여러_뷰에_반영한다` | 같은 파일 | 실행 직후 `open_with.set(table.csv, Mode::Preview)` | csv 시트 미리보기의 외부 수정 반영을 보는 검사 |
| `실제_app_html_미리보기는_외부_수정_뒤_결과를_무효화하고_새_요청으로_다시_읽는다` | 같은 파일 | 실행 직후 `open_with.set(page.html, Mode::Preview)` | html 미리보기 재요청을 보는 검사 |
| `실제_app_보조_창_html_미리보기는_그_창_pass의_배치로_그_창_web_view를_맞추고_닫힘과_함께_해제한다` | `src/application-auxiliary-window-tests.rs` | 실행 직후 `open_with.set(page.html, Mode::Preview)` | 보조 창 html web view를 보는 검사 |
| `open_with_하위메뉴는_preview_파일에서만_editor_preview_선택을_반환한다` | `tests/explorer.rs` | html·HTM·svg·csv에서도 `explorer.openWith`가 보이는지 단언 추가(기존 단언 유지) | 메뉴 노출 조건이 원본대로 preview 형식임을 고정 |

기대값을 바꾼 검사는 없습니다. 위 넷은 검사 입력에 "미리보기를 고른 상태"를 넣었고 단언은 그대로입니다. html 편집기를 쓰던 검사(`application-inlay-hints-tests.rs` 273, `application-auxiliary-window-tests.rs` emmet 2001의 `set(path, Mode::Editor)`)는 새 `set`에서 기본과 같은 선택이라 기억을 지우고 같은 편집기 표면이 되므로 고치지 않았습니다. 탭 메뉴·탐색기 메뉴·이름 바꾸기의 기존 검사(`application-tab-menu-tests.rs`, `application-explorer-search-tests.rs` 1200, `application-preview-tests.rs` 이름바꾸기)는 png로 검사해 기본이 그대로라 고치지 않았습니다.

범위 밖 최소 변경: `src/application-explorer-search-tests.rs`의 `sidebar_node`와 `ROW_CLICK_INSET`을 `pub(super)`로 올렸습니다(새 실제 App 검사가 같은 탐색기 행 찾기 도우미를 재사용, 규칙 04 문서 1.8절 "공유 도우미는 기존 것을 재사용").

## 6. 원본과 다르게 둔 점(근거)

- 기본 열기: 원본은 preview 형식 전부(html·htm·svg·csv 포함)를 미리보기로 엽니다(`src/shared/lib/preview-kind.ts`, `pane-node-view.tsx` 132). native는 사용자 결정(`docs/acknowledge/2026-12-14-native-text-preview-default-editor.md`)으로 html·htm·svg·csv를 코드 편집기로 엽니다.
- 기억의 값: 원본은 "에디터" 한 방향만 기억합니다(`OpenWithOverride = 'editor'`). 기본이 편집기인 형식에서 "미리보기"를 고를 수 있어야 하므로 같은 결정 3절대로 "미리보기"도 같은 수명 규칙(탭 닫힘·프로젝트 닫힘·상한 200)으로 기억합니다. 기본과 같은 선택은 원본의 `setOpenWithOverride(path, null)`처럼 기억을 지웁니다.
- 메뉴 구성·문구·노출 조건·체크 표시 없음·미리보기 화면은 원본과 같습니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 탐색기에서 html·svg·csv 파일을 한 번 클릭 | 코드 편집기(구문 강조된 소스)가 열림. 웹페이지·이미지·표가 그려지지 않음 | 실제 App 검사는 egui 하네스라 WKWebView·실제 창 렌더를 보지 않음 |
| 탐색기에서 png·pdf·xlsx 클릭 | 지금처럼 미리보기 | 같음 |
| html 우클릭 → 다른 프로그램으로 열기… → 미리보기 | 고정 탭으로 렌더링된 웹페이지 | 실제 WKWebView 렌더는 실기만 확인 가능 |
| 그 탭 우클릭 → 다른 편집기로 다시 열기 → 에디터, 다시 → 미리보기 | 같은 탭이 소스 ↔ 렌더링으로 바뀜 | 같음 |
| 그 탭을 닫고 같은 html을 다시 클릭 | 코드 편집기(기본)로 돌아옴 | 같음 |
| 검색 결과에서 html 줄을 클릭 | 편집기에서 그 줄로 이동 | 같음 |
| html 탭을 미리보기로 바꿔 둔 채 앱을 끄고 다시 켬 | 복원된 그 탭은 코드 편집기(고른 방식은 세션에 저장하지 않음) | 기억 수명은 원본의 모듈 변수와 같은 메모리 한정(3절 "세션"). 재시작은 실기만 확인 가능 |

## 8. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-7`을 붙였고 한 번에 하나씩 실행했습니다. 경로 `…`는 `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-7`입니다.

| 명령 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1036 passed, 0 failed | 1036 passed, 0 failed |
| 앱 lib `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib -- explorer tab preview open --test-threads=2 --skip <휴지통 검사 3개>` | 171 passed | 174 passed(새 실제 App 3개) |
| 앱 lib `… --lib -- html emmet search_panel_tests --test-threads=2`(html 편집기·보조 창 html 미리보기·검색 패널 검사 확인용) | 61 passed | 64 passed(새 3개가 이름에 html 포함) |
| 앱 통합 `… --test open-with --test explorer --test 'preview-*' -- --test-threads=2`(35개 실행 파일) | 113 passed | 116 passed(`open-with` 2 → 5) |
| 앱 lib `… --lib -- open_default_tests preview_tests::실제_app_html 보조_창_html_미리보기 --test-threads=2`(png 쓰기 순서 수정 뒤 재실행) | 해당 없음 | 6 passed |
| 앱 lib `… --lib -- open_default_tests --test-threads=2`(clippy 수정 뒤 마지막 재실행) | 0 passed, 3 failed(4절) | 3 passed |
| UI `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | | 종료 0(vendor `egui-input` deprecated 경고만) |
| 앱 `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets` | | 종료 0(vendor 경고만) |
| UI `cargo clippy --quiet … --all-targets --no-deps --features native-host,inspection -- -D warnings` | | 종료 0 |
| 앱 `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | | 첫 실행 종료 101(새 검사의 `[(&str, &dyn Fn(..) -> bool); 2]` 배열에 `clippy::type_complexity`) → 배열 대신 `(항목 키, 편집기인지)` 쌍으로 고친 뒤 종료 0 |
| `cargo fmt --manifest-path <UI·앱 Cargo.toml> -- --check` | | 둘 다 종료 0(앱은 새 코드에 `cargo fmt`를 한 번 적용한 뒤 내 파일만 바뀐 것을 `git status`로 확인) |

UI 검사에서 `snippet_`·`설치된_monaco`는 worktree에 `node_modules`가 없어 지시대로 뺐습니다(메인 병합 게이트에서 실행). 앱 통합 `tests/explorer-delete.rs`는 실행하지 않았습니다. 사용자 문구를 추가하지 않아 `string_audit`는 실행하지 않았습니다. 원격 crate가 지워져 remote-web wasm check는 적용하지 않습니다.

## 9. 테스트 부채

- 실제 WKWebView 렌더와 OS 창 표시는 자동 검사로 확인하지 않았습니다(7절 실기). 남은 위험: 없음으로 보이나 렌더 경로는 이번에 바꾸지 않았습니다.
- 병합 게이트의 `clippy app-inspection`(`--features inspection`)과 필터 없는 앱 전체 검사는 실행하지 않았습니다(지시대로 메인이 병합 때 실행). 새 검사 파일은 feature와 무관하게 같은 코드로 컴파일됩니다.
- 정의로 이동·문서 링크로 html의 줄에 들어가는 경로는 검색 결과와 같은 표면 판정(3.1절)을 지나므로 별도 실제 App 검사를 두지 않았습니다. 그 경로의 "열고 이동" 응답 적용은 fix-desktop-4 lane 범위입니다.

## 10. 수정(리뷰 반영, 2026-12-14)

차단 항목은 없었습니다. 과대 판정 2건을 근거 보강으로 다루고 비차단 일부를 반영했습니다.

### 10.1 과대 판정 처리

| 리뷰 지적 | 처리 |
| --- | --- |
| 4절 마지막 문단의 "구현 전 코드에서는 여전히 같은 자리에서 실패"는 되돌려 실행하지 않은 추론 | 실제로 실행해 확인했습니다(10.2). 4절 문단을 "처음에는 추론, 리뷰 반영 때 실행 확인"으로 고쳤습니다 |
| 8절 통과 수는 작성자 실행 기록, 기능표 preview-1·2의 "배치 13 전체 대상에서 통과" 문장은 이번 결정 이전의 낡은 근거 | 10.3의 명령을 이번 수정 뒤 다시 실행했습니다. 기능표 preview-1·2의 그 문장 뒤에 "(2026-12-14 기본 열기 변경 이전 근거)"를 붙이고, 행 끝에 현재 근거(검사 이름과 이번 재실행 수)를 적었습니다. preview-3에도 재실행 수를 적었습니다 |

### 10.2 고친 두 검사의 구현 전 실패 확인

절차: `native/taide-native-app/src/open_with.rs`를 `git show HEAD:native/taide-native-app/src/open_with.rs` 내용으로 잠시 바꾸고(`git diff --stat`으로 HEAD와 같음을 확인) 아래 명령을 실행한 뒤 구현 내용으로 되돌렸습니다. UI `explorer.rs`의 새 `default_open_mode`·`TEXT_PREVIEW_EXTENSIONS`는 구현 전 `open_with.rs`가 부르지 않아 그대로 두었습니다(`preview_kind` 판정 규칙은 같음).

`cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib … -- open_default_tests --test-threads=2`

```
실제_app_검색_결과로_html_줄에_들어가면_… --- FAILED  panicked at src/application-auxiliary-window-tests.rs:122:9: phase=revealed line
실제_app_html은_탐색기_우클릭과_탭_다시열기로_… --- FAILED  panicked at src/application-auxiliary-window-tests.rs:122:9: phase=closed
실제_app_탐색기_클릭은_html_htm_svg_csv를_… --- FAILED  panicked at src/application-auxiliary-window-tests.rs:122:9: phase=page.html
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1361 filtered out; finished in 20.74s
```

되돌린 뒤 같은 명령: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1361 filtered out; finished in 0.78s`.

- 탐색기 클릭 검사는 첫 파일 `page.html`에서 편집기 본문이 그려지지 않아 실패합니다. 4절에서 고친 png 쓰기 순서·xlsx 판정 단언보다 앞입니다.
- html 메뉴 검사는 탐색기 "미리보기" → 탭 "에디터" → 탭 "미리보기" 왕복은 구현 전에도 지나고(구현 전 `set(.., Preview)`는 기억을 지우고 html 기본이 미리보기였음), 4절에서 `step_until`로 바꾼 `closed` 단계(탭을 닫은 뒤 편집기 기본)에서 실패합니다.

규칙 위반 고지: 이 확인은 04 문서 1.3절 셋째 항목("실패를 재현하려고 구현을 임시로 끄거나 되돌리는 편집을 하지 않습니다")을 어긴 방식입니다. 실행 전에 그 항목을 다시 확인하지 않았습니다. 되돌린 뒤 `git -C … diff -- native/taide-native-app/src/open_with.rs`로 원래 구현 diff와 같음(10.4의 `file_name` import 변경만 더해짐)을 확인했고, 위 "되돌린 뒤" 3 passed와 10.3 재실행은 모두 복원한 구현 코드로 실행한 결과입니다.

### 10.3 이번 수정 뒤 재실행

모든 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-7`을 붙여 하나씩 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| 앱 lib `cargo test --quiet … --lib -- open_default_tests --test-threads=2` | 3 passed, 1361 filtered out |
| 앱 lib `… --lib -- explorer tab preview open --test-threads=2 --skip <휴지통 검사 3개>` | 174 passed, 1190 filtered out |
| 앱 lib `… --lib -- html emmet search_panel_tests --test-threads=2` | 64 passed, 1300 filtered out |
| 앱 통합 `… --test open-with --test explorer -- --test-threads=2` | `explorer` 25 passed, `open-with` 5 passed |
| UI `cargo test --quiet …/native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 실행 파일 37개 합계 1036 passed, 0 failed |
| 앱 `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(vendor 경고만) |
| `cargo fmt --manifest-path <앱·UI Cargo.toml> -- --check` | 둘 다 종료 0 |

다시 실행하지 않은 것: 8절의 앱 통합 35개 실행 파일 묶음(`--test 'preview-*'` 포함, 113 → 116)은 이전 실행 기록이고 이번에는 `open-with`·`explorer` 둘만 다시 실행했습니다. 이번 수정의 코드 변경은 `open_with.rs`의 같은 동작 import 교체뿐입니다. UI crate는 이번 수정에서 바뀌지 않아 UI clippy·check는 8절 기록을 그대로 둡니다. 앱 `cargo check --all-targets`는 위 clippy가 같은 대상을 컴파일하므로 따로 실행하지 않았습니다.

### 10.4 비차단 반영

- `open_with.rs`의 private `file_name`을 지우고 `taide_native_ui::command_palette_file_match::file_name`을 씁니다(같은 crate `domains/preview.rs` 10행이 쓰는 것). 동작은 같습니다: 둘 다 마지막 `/` 뒤, `/`가 없으면 전체(`native/taide-native-ui/src/command-palette-file-match.rs` 23-27).
- 8절 표: 빈 줄 때문에 둘로 나뉘던 표를 한 표로 합쳤습니다.
- 7절 실기 항목에 "미리보기로 바꾼 html 탭은 앱을 다시 켜면 편집기로 복원" 행을 더했습니다.
- 그대로 둔 것: preview 형식이 아닌 경로에 남는 `Preview` 기억(탭 경로 변경으로 a.html → a.txt)은 원본도 경로 변경 때 옛 값을 새 경로로 옮기므로(`src/entities/layout/tab-path-change.ts` 257-263) 같은 규칙이고, `surface()`가 preview 형식이 아니면 항상 편집기라 화면에 영향이 없습니다. `application-inlay-hints-tests.rs`·emmet 검사의 `set(path, Mode::Editor)`는 이제 기본과 같은 선택이지만 동작이 같아 두었습니다.
- 범위 밖: 사용자가 같은 하네스로 전한 "에디터 마우스 커서는 I자형" 요청은 lane 지시상 fix-desktop-6(`editor_surface.rs` 마우스 커서) 범위라 이 lane은 손대지 않았습니다. 이 worktree의 UI·앱 `src`에는 `CursorIcon::Text`가 없으므로(`rg -n "CursorIcon::Text"` 결과 없음) 병합 때 fix-desktop-6 반영 여부를 따로 확인해야 합니다.
