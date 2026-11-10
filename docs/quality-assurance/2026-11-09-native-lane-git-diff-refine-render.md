# 2026-11-09 native lane git-diff 1/3 refine-render

대상 ID: `git-40` (Diff 렌더의 남은 monaco 기본 장식). 판정에 영향을 주는 다른 행: `editor-76`(남은 것이 git-40·git-50과 같음, 판정은 바꾸지 않음), `git-50`(공통 장식이 ClaudeDiff에도 적용됨, 판정 유지).

## 1. 시작 확인

- `git -C <lane> status`: 미커밋 변경 없음(앞 묶음 작업 없음).
- git-42 결함 3.4.1·3.4.2: 커밋 `f8cb76f0 fix(native): 변경 없는 diff의 전체 숨김과 내용 변경 뒤 펼침 유지 결함 수정`에서 이미 수정됨. `UI/diff-view.rs`에 `visible_regions`와 `State.revisions` 초기화가 있고, UI 하네스 `변경이_없는_diff는_숨김_설정에도_아무것도_숨기지_않는다`·`내용이_바뀌면_펼침_상태가_처음으로_돌아간다`가 있습니다. 이번 묶음에서 손대지 않았습니다.

## 2. 원본 동작 근거

영역 문서 `docs/handoff/native-completion/14-remaining-git.md` 3.3절 (b)를 기준으로 했고, 이번에 직접 다시 확인한 원본 구간은 아래입니다(`MONACO` = `node_modules/monaco-editor/esm/vs`).

| 동작 | 원본 |
| --- | --- |
| 내부 변경 계산 | `MONACO/editor/common/diff/defaultLinesDiffComputer/defaultLinesDiffComputer.js` 160-186(`refineDiff`, `toLineRangeMapping`), `rangeMapping.js` 89-120(`toRangeMapping2`, `normalizePosition`), `algorithms/diffAlgorithm.js`, `algorithms/dynamicProgrammingDiffing.js`, `algorithms/myersDiffAlgorithm.js`, `linesSliceCharSequence.js`, `heuristicSequenceOptimizations.js` 9-252·291-372 |
| 내부 변경은 그 줄 범위 안에서 시작할 때만 장식 | `MONACO/editor/browser/widget/diffEditor/components/diffEditorDecorations.js` 48-55 |
| 순수 삽입·삭제 줄의 `char-insert`/`char-delete` 줄 전체 장식 | 같은 파일 38-45, `registrations.contribution.js` 63-67·78-82(`isWholeLine: true`) |
| 줄바꿈을 넘는 문자 장식은 줄 오른쪽 끝까지 | `registrations.contribution.js` 58-62·73-77(`shouldFillLineOnLineBreak: true`), `MONACO/editor/browser/viewParts/decorations/decorations.js` 168-179(`continuesOnNextLine`이면 `width:100%`) |
| 빈 범위 3px 막대(삭제 쪽은 1px 왼쪽) | `diffEditor/style.css` 146-154(`.char-delete.diff-range-empty { margin-left: -1px; border-left: 3px }`) |
| ± 표시·gutter 배경 | `registrations.contribution.js` 25-40(`insert-sign codicon-add`, `delete-sign codicon-remove`, `marginClassName: gutter-insert/delete`), `style.css` 200-208(11px, `opacity: 0.7`, `display: flex; align-items: center` = 세로 가운데, 가로는 lines-decorations 칸 왼쪽) |
| 색 | `TS/shared/lib/monaco/theme.ts` 28-32(`diffEditor.insertedTextBackground` ← `diff.insertedBackground`, `removedTextBackground` ← `diff.removedBackground`) |

## 3. 구현

### 3.1 내부 변경 계산 이식 (3.3.1)

- 새 모듈 `native/taide-native-editor/src/diff-refine.rs`(`pub mod diff_refine`): `LineRange`(`from_hunk_side`), `TextPosition`·`TextRange`·`RangeMapping`(monaco 좌표, 열은 UTF-16), `Refined { mappings, hit_timeout }`, `split_lines`(monaco 모델과 같은 `\r\n|\r|\n` 분할), `refine(original_lines, modified_lines, (LineRange, LineRange), consider_whitespace_changes, is_valid)`.
- 순서는 원본 `refineDiff`와 같습니다: `toRangeMapping2` → `LinesSliceCharSequence`(공백 무시면 줄마다 JS `trimStart`/`trimEnd`, JS 공백 집합 그대로) → 길이 합 500 미만이면 DP, 아니면 Myers → `optimizeSequenceDiffs`(두 번 join + shift, 경계 점수 표) → `extendDiffsToEntireWordIfAppropriate`(단어 = `[a-zA-Z0-9]`) → `removeShortMatches` → `removeVeryShortMatchingTextBetweenLongDiffs` → `translateRange`. diff 편집기가 넘기지 않는 `extendToSubwords`는 옮기지 않았습니다.
- `is_valid`는 monaco `ITimeout.isValid()` 대응 클로저입니다(editor crate는 Wasm에도 컴파일되므로 `Instant`를 직접 쓰지 않음). 앱은 diff 하나 계산에 5000ms 마감(`MAX_DIFF_COMPUTATION`, monaco `maxComputationTime`)을 한 번 만들어 모든 hunk refine에 같이 씁니다(원본 `computeDiff`의 `DateTimeout` 하나와 같음).
- Myers 경로는 `Rc` 연결 목록으로 원본 `SnakePath`를 옮기고 `Drop`을 반복문으로 바꿔 긴 경로에서 재귀 drop이 없게 했습니다.
- 원본과 다르게 둔 점(원본 결함 비재현): 원본 Myers의 `FastInt32Array.get`은 배열 길이 밖 색인을 `undefined`로 돌려 `NaN` 좌표 snake를 만들 수 있습니다(수정 쪽 길이가 홀수이고 원본 쪽 길이가 `10·2^m − 1`일 때 등). native는 길이 안의 미설정 칸과 같이 0으로 읽습니다. 길이 안에서는 두 동작이 같아 기준 자료 340건이 모두 일치합니다. 원본이 `BugIndicatingError`를 던질 수 있는 지점(`toRangeMapping2`의 불가능 분기, `intersect` 결과 없음)은 빈 결과나 해당 항목 건너뛰기로 처리합니다.
- libgit2 hunk 줄 번호는 `\n`만 셉니다. 외톨이 `\r`이 있는 파일은 monaco 분할과 줄 번호가 어긋날 수 있습니다(native 편집기 rope도 `cr_lines`라 monaco와 같은 쪽). 이번 범위에서는 기록만 합니다.
- 라이선스: `THIRD_PARTY_LICENSES.md` "Ported source in `native/taide-native-editor`" 절 끝에 `src/diff-refine.rs` 항목.

### 3.2 계산 결과 전달과 문자 강조 (3.3.2)

- `APP/git-cache.rs` `Diff`에 `inner: Vec<RangeMapping>`.
- `APP/domains/git.rs` `line_diff(original, modified, ignore_trim_whitespace) -> AppResult<LineDiff>`(`LineDiff = (Vec<Hunk>, Vec<RangeMapping>)`): `diff_hunks` 뒤 두 쪽 줄 수가 모두 있는 hunk만 `refine`(`consider_whitespace_changes = !ignore_trim_whitespace`). git 표면(`with_hunks`, false)과 ClaudeDiff(`Command::Hunks`, true) 두 곳이 같은 함수를 씁니다. `Reply::Hunks.result`와 `git_claude_diff::State`(`Lines.inner`, `inner(&TabId)`)가 내부 변경을 함께 받습니다. revision 검사(`finish`)는 그대로입니다.
- `Surface.inner` → `diff_view::Request.inner`. 호출처 4곳(diff 탭, 파일 이력, ClaudeDiff, 충돌 비교).
- `diff_view::Colors`에 `inserted_text`·`removed_text`(`APP/git-diff.rs` `Appearance::new`가 `diff.insertedBackground`·`diff.removedBackground`).
- `UI/diff-view.rs` `text_changes`: 한쪽이 빈 hunk는 다른 쪽 줄에 문자색 `LineBackground`를 하나 더(원본 `isWholeLine`), 양쪽이 있는 hunk 안에서 시작하는 내부 변경만 `DecorationKind::Inline` 배경(별도 `DecorationLayer`), 줄바꿈을 넘는 범위는 그 줄 텍스트 끝 바이트를 `SurfaceExtras.line_end_fills`로 넘겨 텍스트 영역 오른쪽 끝까지 채움, 빈 범위는 편집기를 그린 뒤 `caret_rect` 왼쪽에 3px 막대(삭제 쪽은 1px 왼쪽). 좌표 변환 `text_byte`는 (줄, UTF-16 열) → rope 바이트, 줄 텍스트 끝으로 자름.
- `UI/diff-view.rs` `side_lines`는 `LineRange::from_hunk_side`를 쓰도록 바꿨습니다(같은 규칙이 두 곳).

### 3.3 ± 표시와 gutter 배경 (3.3.3)

- `UI/editor_surface.rs` `SurfaceExtras`에 `gutter_backgrounds: Vec<(Range<usize>, Color32)>`·`line_end_fills: Vec<(usize, Color32)>`(둘 다 `Default`라 다른 생성처는 그대로). `UI/editor-paint.rs` `Layers`에 같은 두 slice 필드를 더하고 `row_background` 끝에서 칠합니다(줄 번호·텍스트보다 먼저). `Layers` 생성처 2곳(`editor_surface.rs`, `editor-sticky-scroll.rs`의 빈 slice) 수정. editor 영역 파일이지만 영역 문서 3.3.3 2단계가 지정한 확장점입니다.
- diff 위젯이 바뀐 줄의 gutter에 `inserted_line`/`removed_line`, 그린 뒤 lane 칸에 `U+EA60`(수정)·`U+EB3B`(원본) 11px, `foreground × 0.7`. 원본 CSS가 가로 `flex-start`라 lane 칸 왼쪽 정렬로 두었습니다(영역 문서는 "가운데"라고 적었으나 CSS 근거를 따름). 장식 범위가 줄 전체(`toInclusiveRange`)라 줄바꿈된 줄은 모든 행에 그립니다(영역 문서는 첫 segment만이라 적음, 원본 lines-decorations는 view line마다 붙음).
- inline 모드에서는 수정 쪽 +와 gutter 배경을 그리고, 삭제 띠 안의 `-`·문자 삭제는 3.5절(3.3.5)에서 그립니다.

### 3.4 inline 원본 줄 번호 열 (3.3.4)

- 원본: inline이면 원본 편집기를 `max(5, layoutInfoDecorationsLeft)` 폭(줄 번호 칸)으로 수정 편집기 왼쪽에 두고, 원본 쪽 zone으로 줄을 맞춤(`diffEditorWidget.js` 104-114, `diffEditorViewZones.js` 228-236: 수정 쪽 삽입 높이의 zone, margin `gutter-delete`).
- native 선택(영역 문서와 다름): 두 번째 `NativeEditor`를 폭이 gutter뿐인 사각형에 그리면 텍스트 영역 폭이 음수가 되므로, 원본 편집기 대신 수정 편집기 행 위치에서 원본 줄 번호 열을 직접 그립니다(`paint_original_numbers`). 폭은 `Gutter::measure(원본 줄 수)`의 줄 번호 폭(최소 5, `ORIGINAL_GUTTER_MIN`), 글꼴·색은 편집기 줄 번호와 같은 `appearance.font`·`muted`. 바뀌지 않은 행은 hunk 오프셋으로 구한 원본 번호, 삭제 띠 행은 원본 번호 + `removed_line` 배경, 삽입 행은 `removed_line` 배경(원본 `gutter-delete` zone), 접힌 영역 막대 zone은 `unchanged_region` 배경. 수정 편집기 행에서 파생하므로 숨김·막대와 자동으로 맞습니다. `Output.original`은 inline에서 계속 `None`이라 기존 검사 `폭_900_이하는_수정_쪽만_그리고_삭제_줄을_띠_안에_보인다`의 단언은 바꾸지 않았습니다. `editor-gutter.rs`에 `Gutter::line_numbers_width()`(native-host) 접근자 하나를 더했습니다.

### 3.5 inline 삭제 줄의 구문 색·문자 삭제·`-` (3.3.5)

- `paint_removed_lines`가 `RowText::expanded` + 원본 문서 토큰(`Tokens::tokens(store, original)`) → `layout_job`으로 그립니다(토큰이 없으면 전경 단색). 앱 `show_surface`는 inline(`output.original == None`)일 때 삭제 hunk 원본 줄 범위들의 합을 `syntax.show_lines(documents[0], ..)`로 요청합니다.
- 문자 삭제 배경: 그 줄에 걸친 원본 내부 변경 바이트 범위를 `RowText.model_bytes` → galley 커서 x로 바꿔 글자 아래에 `removed_text`. 순수 삭제 hunk는 원본처럼 내부 변경이 범위 전체이므로 줄 텍스트 전체(원본 inline 뷰는 `a.diff.innerChanges`를 그대로 쓰고, 순수 삭제의 refine 결과가 범위 전체).
- `-`: 삭제 띠 줄마다 수정 편집기 lane 칸에 `U+EB3B`(3.3과 같은 크기·색, 원본 `delete-sign` `right:0; width: lineDecorationsWidth`).

### 3.6 hunk 안 정렬 (3.3.6)

- `fillers(hunks, inner, original_max_column, line_height)`: 원본 `computeRangeAlignment`의 `emitAlignment`를 옮겼습니다(첫 정렬은 빈 범위여도 `first`를 소비, 강제가 아니면 같은 줄 재정렬 무시, 내부 변경 시작 열이 양쪽 모두 1보다 크면 시작 줄, 원본 끝 열이 그 줄 `getLineMaxColumn`보다 작으면 끝 줄, hunk 끝 강제). 정렬 구간마다 짧은 쪽에 차이만큼 filler(`afterLineNumber = endExclusive − 1`). side-by-side에서만 호출됩니다(원본 `innerHunkAlignment = renderSideBySide`). 내부 변경 소속은 원본 시작 줄이 hunk 원본 범위 `[start, endExclusive]`에 드는 것으로 정합니다(내부 변경은 hunk마다 계산되고 hunk 사이에는 바뀌지 않은 줄이 있음). 줄바꿈된 줄의 추가 높이(`getAdditionalLineHeights`)는 native filler에 없어 0으로 둡니다.
- 기존 검사 `채움_띠는_짧은_쪽_hunk_뒤에_줄_수_차만큼_놓이고_맨_위_삽입은_첫_줄_위다`는 호출 인자만 `(&HUNKS, &[], &|_| u32::MAX, LINE_HEIGHT)`로 바꿨고 기대값은 그대로 통과합니다.

## 4. 검증

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-09-monaco-diff-refine-oracle.mjs` | 340건 생성(`native/taide-native-editor/tests/fixtures/diff-refine-reference.tsv`, 65,735 bytes): 이름 붙인 20쌍(공백 두 모드) + 무작위 300건(짧은 260, 500자 넘는 긴 40) |
| `cargo test --quiet --manifest-path native/taide-native-editor/Cargo.toml --test diff-refine ...` | 4 passed(기준 자료 340건 전부 일치, 시간 초과, 줄 분할, hunk 쪽 범위) |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view ...` | 15 passed(기존 10 + 새 5: 문자 배경·줄 전체 문자 배경, 줄 끝 채움·빈 범위 3px, ±·gutter 배경 양쪽 모드, hunk 안 정렬, inline 원본 줄 번호 열·`-`·문자 삭제) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... -- 실제_app_inline_diff의_삭제_줄은 실제_app_diff_탭은_바뀐_글자만 --test-threads=2` | 2 passed. 실제 App 경로: `main.rs` → `NativeApplication` → 탭 내용 `show_diff_tab` → `show_diff` → `show_surface` → `diff_view::show`, 데이터는 `Command::Read` → `with_hunks` → `line_diff` → `git_cache::Diff.inner`. 첫 검사는 작업 트리 diff 탭의 문자 배경·줄 전체 배경·± 개수, 둘째는 `.json` diff를 Alt+\로 inline 전환 뒤 삭제 줄이 여러 색 구문 강조로 그려지고 `-` 1개·원본 줄 번호 2가 같은 행에 있음 |
| `cargo test --quiet ... --lib ... -- domains::git:: git_cache git_claude_diff git_diff --test-threads=2` | 58 passed(git 영역 App·모듈 회귀, ClaudeDiff `Command::Hunks` 경로 포함) |
| `cargo test --quiet --no-fail-fast --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection ... -- --skip snippet_ --skip 설치된_monaco의_실제_raw문법` | 전부 ok(lib 223 + 통합 검사 전부). 같은 명령을 skip 없이 돌리면 `tests/snippet-parser.rs` 5건이 실패하는데, 검사가 bun으로 `../../../../node_modules/..`(worktree에 없음)를 읽기 때문인 환경 문제이고 이번 변경과 무관합니다. 메인 저장소 병합 게이트에서는 node_modules가 있어 확인 가능합니다 |
| `cargo check --quiet --all-targets`(editor, UI `--features native-host,inspection`, app) | 통과(경고는 모두 기존 파일) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib ...` | 통과(동결 crate 소스 변경 없음) |
| `cargo fmt --manifest-path <editor/ui/app> -- --check` | 통과. `cargo fmt`가 고친 줄 중 `diff-view.rs` `visible_regions` 시그니처와 `tests/diff-view.rs`의 기존 검사 2곳(685·710줄 부근)은 `f8cb76f0`이 남긴 비정형 코드로, 이번에 수정한 같은 파일이라 함께 정리됐습니다(동작 변화 없음) |

검사를 구현보다 먼저 실패시키는 순서는 지키지 못했습니다(새 필드·함수가 없어 컴파일 단계에서 실패하는 검사였음). UI 검사 하나(`inline_보기는_…`)는 처음 기대 y가 틀려(three 행은 삭제 띠 뒤라 4줄 아래) 검사 쪽을 고쳤습니다(구현 출력에 맞춘 것이 아니라 행 배치 계산 오류 수정).

## 5. 원본과 다르게 둔 점(근거)

1. Myers `FastInt32Array` 범위 밖 읽기의 `NaN`(3.1절): 재현하지 않음.
2. inline 원본 열: 편집기 대신 직접 그림(3.4절). 원본 편집기의 glyph margin·선택 등 상호작용은 inline 원본 열에 없음(원본도 inline에서 glyph margin을 끔).
3. ± 위치: lane 칸 왼쪽 정렬, 줄바꿈된 줄의 모든 행(3.3절, 영역 문서 문구와 다르나 원본 CSS·장식 범위 근거).
4. 빈 범위 막대와 줄 끝 채움은 편집기 장식 대신 위젯 덧칠·`SurfaceExtras` 확장으로 그립니다(native 장식 종류에 해당 표현 없음).

## 6. 남은 범위

- **3.3.7 overview ruler**(git-40의 유일한 남은 것): 위젯 오른쪽 30px 열(원본 15px 두 개), 줄 → y 투영(편집기 내부 `VerticalLayout`·`content_height`가 필요해 `SurfaceExtras.diff_overview` + `editor_overview::paint` 계열 함수와 `EditorOutput.content_height` 추가가 필요), viewport 사각형(`scrollbar.thumb`/`thumbHover`), 누름·끌기·휠 → 수정 편집기 스크롤, 열 배경 상수. 영역 문서 3.3.7 1~6단계 그대로 진행하면 됩니다. 이번 묶음에서는 착수하지 않았습니다.
- editor-76 행(이 lane 소유)의 비고 "남은 것"은 git-40 갱신과 같아졌지만 이번 묶음 대상 ID가 아니라 기능표를 바꾸지 않았습니다. 다음 묶음이나 병합 때 "남은 것: git-40 overview ruler와 git-50 revert 화살표"로 맞추면 됩니다.
- 3.3.8(전구 메뉴, 편집기 사이 그림자, diff 안 sticky scroll)은 기능표 밖이라 사용자 확인 전 범위 밖입니다.
- 외톨이 `\r` 파일의 줄 번호 불일치(3.1절)는 기록만 했습니다.
- settings-28(다른 lane 소유)의 근거 검사는 바뀌지 않았습니다(이번 변경은 diff 설정 2종의 소비 경로를 건드리지 않음).

## 7. 리뷰 반영(2026-11-09)

- 3.2절 `text_changes`와 3.6절 `fillers`(→ `aligned_fillers`)의 hunk × 내부 변경 중첩 순회를 이진 탐색으로 바꿨습니다(소속 조건·결과 같음, `Request.inner`·`fillers` 공개 문서에 "inner는 문서 순서" 전제 명시).
- 3.5절 inline 삭제 줄 범위 합집합 요청은 사양 그대로 두었습니다. `show_lines`가 같은 문서 요청을 다시 합집합으로 묶어 hunk별 요청으로 바꿔도 범위가 줄지 않고, 줄이려면 editor 영역 `editor-syntax.rs` 변경이 필요합니다(성능 후보).
- 4절의 oracle(`2026-11-09-monaco-diff-refine-oracle.mjs`)은 하드코딩한 절대 경로 대신 `process.argv[2] ?? <docs/utils>/../../node_modules`에서 monaco를 동적 import합니다. 재생성 결과 340건·65,735 bytes로 같고 `--test diff-refine` 4 passed입니다.
- 세부 근거와 명령: `2026-11-09-native-lane-git-diff-moves-hide.md` 7절.
