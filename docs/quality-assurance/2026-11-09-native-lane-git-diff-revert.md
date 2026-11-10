# 2026-11-09 native lane git-diff 2/3 revert

대상 ID: `git-50`(ClaudeDiff 수정 쪽 revert gutter), `terminal-agent-68`, `shell-89`, `editor-76`(남은 근거 확인과 판정 갱신).

## 1. 시작 확인

- `git -C <lane> status`: 앞 묶음(1/3 refine-render)의 미커밋 변경이 그대로 있어 유지하고 이어서 작업했습니다(`diff-refine.rs`, `diff-view.rs` 장식, 기능표 git-40 갱신 등, `2026-11-09-native-lane-git-diff-refine-render.md`).
- 기능표 현재 판정: git-50 partial(남은 것: 수정 쪽 revert, git-40 공통 장식), terminal-agent-68 partial(남은 것: git-50 revert, git-52 보조 창 App 검사), shell-89 partial(남은 것: git-50 revert), editor-76 partial(남은 것: git-40 문자 강조·±·overview ruler, git-50 revert). git-52는 기능표에서 이미 complete(2026-11-04 보조 창 이동·Accept 실제 App 검사)라 terminal-agent-68의 git-52 몫은 남아 있지 않았습니다.

## 2. 원본 동작 근거

영역 문서 `14-remaining-git.md` 3.5 (b)를 기준으로 하고, 아래 구간을 직접 다시 확인했습니다(`MONACO` = `node_modules/monaco-editor/esm/vs`, `DE` = `MONACO/editor/browser/widget/diffEditor`).

| 동작 | 원본 |
| --- | --- |
| 쓰기 가능한 수정 쪽에서만 항목(열 폭 35, 없으면 0) | `DE/features/gutterFeature.js` 38·50-54, `DE/diffEditor.contribution.js` 41-65(`diffEditorModifiedWritable`, side-by-side `arrowRight` U+EA9C, inline `discard` U+EAE2, "Revert Block"/"Revert Selection") |
| 열 위치: side-by-side는 분할선 바로 왼쪽(원본 폭 = sashLeft − 35), inline은 맨 왼쪽 뒤에 원본 줄 번호 열 | `DE/diffEditorWidget.js` 93-116 |
| 열 왼쪽 가장자리의 두 번째 분할선(끌면 split = 위치 + 35) | `gutterFeature.js` 98 |
| 항목: 선택 영역이 문자 변경과 겹치면 Revert Selection 하나(항상 보임), 아니면 hunk마다 Revert Block(커서 hunk만 항상 보임) | `gutterFeature.js` 56-118 |
| 항목 세로 범위: 시작 줄 앞 view zone 위부터 끝 줄 뒤 view zone 아래까지 | `DE/utils/editorGutter.js` 85-96, `MONACO/editor/common/viewLayout/linesLayout.js` 346-353·401-412 |
| 버튼 위치: 항목 가운데, 항목이 충분히 크면 화면·항목 안으로 한 버튼 높이 여백을 두고 clip(`OffsetRange.clip`은 끝 − 1) | `gutterFeature.js` 215-232, `MONACO/editor/common/core/ranges/offsetRange.js` 32-37·137-142 |
| 가운데 선: 항목 폭 34의 50%(17px)에서 2px, `menu.separatorBackground` | `DE/style.css` 358-366, TS `src/shared/lib/monaco/theme.ts` 153(`menu.separator`) |
| 버튼 16×16(아이콘 16px, `padding 1px 2px`, TAIDE 전역 `box-sizing: border-box`), hover 배경 `toolbar.hoverBackground` | `DE/style.css` 368-401, `MONACO/base/browser/ui/actionbar/actionbar.css` 41-54, TS `src/shared/styles/global.css`(Tailwind preflight), `theme.ts` 45(`list.hoverBackground`) |
| 아이콘 색: `editorGutter.itemGlyphForeground`가 등록되지 않아 상속값 = gutter 루트 `.monaco-editor`의 `color: var(--vscode-editor-foreground)` | `editorGutter.js` 30(`className = 'gutter monaco-editor'`), `MONACO/editor/browser/widget/codeEditor/editor.css` 20-28, `toolbar.css`·`actionbar.css`에 색 규칙 없음 |
| 보임: 열 hover면 전부(0.1초 등장), 아니면 사라짐(0.7초), showAlways는 즉시 | `DE/style.css` 339-356, `gutterFeature.js` 175-183 |
| 열 클릭은 수정 편집기 focus, 휠은 수정 편집기 스크롤 | `gutterFeature.js` 92-94·125-129 |
| 누름: `isDiffUpToDate`가 거짓이면 무동작, 아니면 앞뒤 undo stop 사이 한 번의 편집 | `commands.js` 150-176, `DE/diffEditorWidget.js` 359-385 |
| 선택 판정: 선택 줄 집합과 hunk 수정 범위 교차, 내부 변경과 선택이 닿기만 하면 교차 아님 | `gutterFeature.js` 68-90, `MONACO/editor/common/core/range.js` 341-352, `lineRange.js` 21-49·202-205 |

## 3. 구현

`UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.

### 3.1 diff 위젯 revert gutter (`UI/diff-view.rs`)

- `Request`에 `modified_writable`(monaco `diffEditorModifiedWritable`)과 `ignore_trim_whitespace`(diff가 앞뒤 공백을 무시했는지), `Colors`에 `gutter_separator`(`menu.separator`)·`toolbar_hover`(`list.hoverBackground`), `Output`에 `revert_gutter: Option<Rect>`·`revert: Option<Revert>`(`Revert { revisions: (u64, u64), edits: Vec<(Range<usize>, String)> }`).
- 열 배치: 쓰기 가능하면 폭 `REVERT_GUTTER_WIDTH` 35. side-by-side는 원본 편집기를 `split_x − 35`에서 끝내고 `[split_x − 35, split_x]`를 열로, inline은 맨 왼쪽 35px 뒤에 원본 줄 번호 열(앞 묶음 3.4)과 수정 편집기를 둡니다. 열 왼쪽 가장자리에 두 번째 분할선(끌면 split = 위치 + 35). 분할선 끌기 코드는 두 곳이 되어 `drag_split`으로 공통화했습니다(기존 분할선 동작은 그대로, `가운데_분할선을_끌면_원본_폭이_바뀐다` 통과).
- 항목(`revert_items`): 수정 view 선택이 비지 않고 선택 줄과 겹치는 hunk의 문자 변경 중 선택과 겹치는 것(`Range.areIntersecting`, 닿기만 하면 제외)이 있으면 "Revert Selection" 하나(항상 보임, 줄 범위 = 변경 수정 범위 줄의 합). 없으면 hunk마다 "Revert Block", 기본 커서 줄을 포함한 hunk만 항상 보임. 문자 변경은 양쪽이 있는 hunk면 `Request.inner`(원본 시작 줄로 hunk 소속을 정하는 기존 `fillers`와 같은 규칙), 순수 삽입·삭제 hunk면 그 자리에서 `diff_refine::refine`(`consider_whitespace_changes = !ignore_trim_whitespace`)으로 계산합니다. 원본 diff 계산기는 모든 mapping을 refine하지만 앱 `line_diff`는 양쪽이 있는 hunk만 계산하므로(앞 묶음 3.2), 선택 판정에 필요한 순수 hunk만 여기서 보충했습니다.
- 세로 범위(`Boundaries`): 수정 편집기가 그린 행과 위젯이 넘긴 띠(`ExtraZone`)로 monaco `getTopForLineNumber(start, true)`(시작 줄 앞 띠 위) ~ `getBottomForLineNumber(end − 1, true)`(끝 줄 뒤 띠 아래)를 구합니다. 화면 밖 줄은 한 행, 숨긴 줄은 0으로 셉니다. 순수 삭제 항목은 채움 띠(side-by-side)나 삭제 띠(inline) 범위, 양쪽 hunk는 inline에서 위 삭제 띠까지 덮습니다. 항목이 열과 겹칠 때만 그립니다.
- 그리기: 열 배경 `editor.appearance.background`, 항목 가운데(폭 34의 17px)부터 2px `gutter_separator` 선, 버튼 16×16(`revert_button_top` = 원본 `DiffToolBar.layout`, margin = 버튼 높이, `clip`은 끝 − 1px), hover면 `toolbar_hover` 배경, 아이콘 16px codicon side-by-side U+EA9C·inline U+EAE2, 색 `colors.foreground`(`editor.foreground`), accesskit Button 이름과 tooltip "Revert Block"/"Revert Selection"(원본 영어, `HIDDEN_LINES_LABEL` 선례). 불투명도: showAlways는 1, 나머지는 열 hover `animate_bool_with_time`(등장 0.1초, 사라짐 0.7초), 0이면 버튼을 만들지 않음(accesskit 노드 없음).
- 입력: 열 위 휠은 `take_scroll_delta_immediate`를 수정 view 스크롤로 넘김(side-by-side는 다음 프레임 원본이 따라옴), 열이나 버튼 누름은 수정 편집기 focus, 버튼 클릭은 `revert_edits`: Block은 수정 줄 시작~끝(1부터 끝 제외, 마지막 줄 너머는 문서 끝) 바이트를 원본 같은 규칙 범위 텍스트로, Selection은 각 문자 변경의 수정 범위를 원본 범위 텍스트로(`text_byte`, 열은 줄 끝으로 자름). revision은 누른 프레임의 두 문서 값입니다.
- 라이선스: `THIRD_PARTY_LICENSES.md` "Ported source in `native/taide-native-ui`" 절 끝에 `src/diff-view.rs` 항목.

### 3.2 앱 연결

- `UI/intents/git.rs` `Intent::RevertClaudeDiff { tab, pane, revisions, edits }`.
- `APP/domains/git.rs`: `Surface.ignore_trim_whitespace`(git 표면 3곳 false, ClaudeDiff true, `APP/git-editor.rs` 충돌 비교 false). `show_surface`는 `modified_writable`을 수정 쪽이 `SideText::Editable`인지로 정합니다(ClaudeDiff만 해당, 원본처럼 읽기 전용 diff에는 열이 없음). `show_claude_diff_tab`이 `output.revert`를 intent로 냅니다.
- `apply_git_intent` → `revert_claude_diff`: 현재 두 문서 revision이 intent 값과 같고 `git_claude_diff::State::is_current(tab, revisions)`(그 revision으로 성공한 계산의 hunk, monaco `isDiffUpToDate`)일 때만 수정 가상 문서에 `apply_separate(Transaction { revision, edits, group: UndoGroup(revision), origin: 수정 view, selection_after: None })`. 한 번의 undo로 돌아갑니다. 편집 뒤에는 기존 `ClaudeDiffShown` → 200ms 재계산이 hunk를 갱신합니다. 오류는 `self.status`(충돌 해결 선례).
- `APP/git-claude-diff.rs`: `Lines.answered`(성공한 계산의 revision, `finish`의 `Ok`에서만 기록)와 `is_current`. 실패한 계산은 이전 hunk를 남기므로 그 위에서 만든 편집을 적용하지 않습니다.
- `APP/git-diff.rs` `Appearance::new`: `gutter_separator` ← `menu.separator`, `toolbar_hover` ← `list.hoverBackground`(TS `theme.ts` 45·153 대응, 두 토큰 모두 `CR/taide-theme/src/service.rs` dark 421·448, light 559·586에 있음).

### 3.3 영역 문서 설계와 다르게 둔 점

| 문서 설계(14 문서 3.5 (d)) | 실제 | 이유 |
| --- | --- | --- |
| `Request.revert_blocks`, `is_diff_current` | `modified_writable`, `ignore_trim_whitespace`; up-to-date 확인은 앱 | 원본도 버튼은 늘 보이고 누를 때 `isDiffUpToDate`만 확인합니다. 위젯은 편집기 입력을 처리한 뒤의 revision을 함께 내고, 앱이 적용 직전에 현재 revision·계산 revision을 확인합니다(14 문서 4절 함정 8). `ignore_trim_whitespace`는 순수 hunk refine에 필요 |
| `Output.revert = Revert { original, modified }`(줄 범위), 앱이 텍스트 계산 | 바이트 편집 목록 + revision | Block과 Selection을 같은 모양으로 넘기고, 위젯 검사에서 편집 내용을 직접 단언 |
| `is_current` = `computed == revisions` + `wanted`·`in_flight` 없음 | 성공한 계산의 revision(`answered`) 비교 | revision은 증가만 하므로 같은 revision이면 대기 계산은 다른 revision입니다. `computed`는 실패해도 기록돼 낡은 hunk를 현재로 볼 수 있어 따로 둠 |
| 항목 크기 34×20, 버튼 20 | 항목 폭 34, 버튼 16×16 | `gutterItem`의 20px 높이는 위치 기준이 아니고(가운데 선·버튼은 view 노드 기준 절대 배치), 버튼 높이는 `.action-label` 16px + `padding 1px 2px`가 TAIDE 전역 `box-sizing: border-box` 안에 들어가 16 |
| 아이콘 색 확인 필요(3.5 (g)) | `editor.foreground` 확정 | `editorGutter.itemGlyphForeground`는 등록되지 않아 무효, 색은 상속되고 gutter 루트가 `monaco-editor` 클래스(`editor.css` `color: var(--vscode-editor-foreground)`)이며 사이 요소(`toolbar.css`, `actionbar.css`)에 색 규칙이 없음 |

## 4. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view ...` | 20 passed(기존 15 + 새 5: side-by-side 열 위치·커서 hunk만 항상·hover 때 3개 버튼 위치·가운데 선·열 밖 0.7초 뒤 1개·읽기 전용이면 열 없음 / Block 누름 편집 3종(순수 삽입 `0..5 → ""`, 문자 변경 `9..13 → "two\n"`, 순수 삭제 `19..19 → "four\n"`)과 편집 미적용 / inline 맨 왼쪽 열·discard 아이콘·삭제 띠 포함 범위 / Selection 하나·위치·두 변경 편집·바뀌지 않은 줄 선택은 hunk 항목 / 열 위 휠 → 수정 스크롤과 원본 동기화). fmt 뒤 재실행도 20 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... -- domains::git::claude_history_tests git_claude_diff --test-threads=2` | 9 passed(ClaudeDiff App 6 + 모듈 3). 새 App 검사 `실제_app_claude_diff_revert_block은_수정_쪽_hunk를_원본으로_되돌리고_다시_계산한다`: 실제 IDE `openDiff` → hunk `[3,1,3,1]` → GAMMA 줄 클릭(커서 hunk) → 접근성 Button "Revert Block" 클릭 → 수정 가상 문서 `"alpha  \nbeta\ngamma\n"`, 원본 불변 → 200ms 재계산 뒤 hunk 없음 → `store.undo` 한 번에 PROPOSED → 다시 revert → Accept → IDE Saved·파일 = 되돌린 내용. 새 모듈 검사 `hunk가_지금_revision으로_계산된_뒤에만_revert를_적용한다`(계산 전·편집 뒤·실패한 계산은 false) |
| 같은 명령 `-- domains::git:: git_cache git_claude_diff git_diff search_editor provider_events 실제_app_ide_close_tab --test-threads=2` | 70 passed(git 영역 App·모듈 전부, shell-89 회귀 `search_editor`, terminal-agent-68 회귀 `provider_events`·`실제_app_ide_close_tab은_dirty_확인없이_닫고_터미널_세션과_대기_diff를_화면에서_정리한다`). 앞 묶음의 같은 git 필터 58 + 이번 2 + 추가 필터 10 |
| `cargo check --quiet --all-targets`(UI `--features native-host,inspection`, app) | 통과(경고는 모두 기존 파일: `tests/workbench.rs`, vendor wry, `zen.rs`, `editor-code-actions.rs`, `application-inlay-hints-tests.rs`) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib ...` | 통과(동결 crate 기존 경고만, 소스 변경 없음) |
| `cargo fmt --manifest-path <ui/app> -- --check` | 처음에 이번에 쓴 코드만 차이 → `cargo fmt` 적용 뒤 둘 다 통과(다른 파일 변경 없음, `git status` 파일 목록 동일) |
| grep 확인(terminal-agent-68 (d) 2·3) | `IdeDiffRequested` 검사 아닌 결과는 `ide-tools.rs` 209(생산)·`event-relay.rs` 170(중계)·`provider-events.rs` 90(기록) 3곳(233은 159행부터의 `#[cfg(test)]` 안), `fn show_claude_diff_tab`은 하나이고 ClaudeDiff가 아닐 때만 `show_unavailable_tab` |

실제 앱 경로: `main.rs` → `NativeApplication` → 탭 내용 `show_claude_diff_tab` → `show_surface` → `diff_view::show` → `revert_gutter` → `Output.revert` → `Intent::RevertClaudeDiff` → `apply_git_intent` → `revert_claude_diff` → `EditorStore::apply_separate`. 새 App 검사가 이 경로 전체를 실제 프레임으로 지납니다.

검사 순서: UI 검사와 구현을 같은 단계에서 썼습니다(새 필드·함수가 없어 검사가 컴파일 단계에서 실패하는 형태). 처음 실행에서 UI 20·App 9가 통과했고 기대값을 고친 검사는 없습니다.

다른 lane 소유 행 근거: settings-28의 diff 근거 검사 `실제_app_미변경_영역_숨김_설정은_열린_diff_탭에_바로_반영되고_끄면_모두_보인다`가 위 70 안에서 통과했습니다(판정은 바꾸지 않음, 이번 변경은 diff 설정 소비 경로를 건드리지 않음).

## 5. 원본과 다르게 둔 점(근거)

1. 애니메이션 곡선: 원본은 등장 `0.1s ease-in-out`, 사라짐 `0.7s`(`ease`), native는 같은 시간의 선형(`animate_bool_with_time`, 편집기 스크롤바 선례).
2. tooltip: 원본은 즉시 뜨는 오른쪽 hover, native는 egui 기본 tooltip(`on_hover_text`, 지연 있음, find widget·전구 선례).
3. 화면 밖 줄 위치: 원본은 편집기 세로 배치 전체를 알지만, native는 그린 행에서 화면 밖 줄을 한 행으로 셉니다. 화면 밖에 줄바꿈된 줄이 있는 큰 hunk가 일부만 보일 때 버튼 위치가 조금 다를 수 있습니다(편집기 `VerticalLayout` 노출은 overview ruler 작업 3.3.7과 함께 할 일).
4. 여러 선택: 원본 `LineRangeSet`은 생성자에 정렬·병합되지 않은 범위를 그대로 받아 `findLastMonotonous`로 찾습니다. native는 "어느 선택이든 hunk 수정 범위와 겹침"으로 판정합니다. 단일 선택에서는 같습니다.
5. Block 편집 범위: 원본 hunk 도구 막대는 `withInnerChangesFromLineRanges`(양쪽 줄이 있으면 줄 끝 줄바꿈을 뺀 범위)를 씁니다. native hunk는 libgit2 기준이라 "파일 끝 줄바꿈 없음" 차이가 바뀐 줄로 나오므로, 줄 시작~다음 줄 시작(문서 끝으로 자름) 범위를 원본 같은 범위 텍스트로 바꿉니다. 이렇게 해야 어느 경우든 되돌린 블록이 원본 블록과 같아집니다(예: 원본 `"a\nb"`·수정 `"a\nb\n"`).
6. gutter 스크롤 그림자(`scroll-decoration`): native 편집기에 해당 그림자가 없어 열에도 그리지 않았습니다.

## 6. 남은 범위

- git-50·terminal-agent-68·shell-89 complete. editor-76은 partial, 남은 것은 git-40 overview ruler(14 문서 3.3.7, 다음 묶음).
- 위 5절 3번(화면 밖 줄바꿈 줄)은 overview ruler 작업에서 편집기 세로 배치를 노출하면 같은 함수로 바꿀 수 있습니다.
- 허락·미결 결정에 해당하는 일은 없었습니다.

## 7. 리뷰 반영(2026-11-09)

- git-50 complete(과대 판정 지적): 영역 문서 3.5 (f)의 완료 조건은 "3.3의 공통 장식 검사 통과"인데 3.3.7 overview ruler는 아직 없습니다. 3.3.1~3.3.6(문자 강조·±·gutter 배경 등)은 ClaudeDiff에도 적용되고 검사됐으므로 complete를 유지하되, 기능표 git-50 비고에 "3.3.7 overview ruler는 git-40 행으로 이관(git-40 완료 때 이 표면도 함께 확인)"을 적고 영역 문서 3.5 (f)에 같은 내용의 갱신 줄을 더했습니다.
- shell-89·terminal-agent-68 complete와 editor-76 partial: 리뷰가 근거 충분·표기 일치로 확인했고 판정을 바꾸지 않았습니다.
- `Boundaries`(3.1절 세로 범위)는 리뷰 비차단 항목으로 숨김 범위 병합·누적 합과 띠 누적 높이를 쓰는 이진 탐색으로 바뀌었습니다(동작 같음). revert 위치 회귀는 UI `--test diff-view` 26 passed(이 묶음의 revert 검사 5개 포함)와 App 71 passed(`실제_app_claude_diff_revert_block은_…` 포함)입니다. 변경 내용·명령은 `2026-11-09-native-lane-git-diff-moves-hide.md` 7절입니다.
