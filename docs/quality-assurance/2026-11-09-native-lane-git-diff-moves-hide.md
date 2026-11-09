# 2026-11-09 native lane git-diff 3/3 moves-hide

대상 ID: `git-42`(`editorDiffHideUnchangedRegions`/`editorDiffShowMoves` 설정 반영의 남은 범위). 근거만 적는 다른 lane 행: `settings-28`(판정 변경 없음).

## 1. 시작 확인

- `git -C <lane> status`: 앞 묶음(1/3 refine-render, 2/3 revert)의 미커밋 변경이 그대로 있어 유지하고 이어서 작업했습니다.
- 기능표 git-42 판정 partial, 남은 범위: `editorDiffShowMoves`, 가장자리 끌기, 다시 접기 glyph, hover 강조, breadcrumb, 재계산 때 펼침 재매핑. 영역 문서 `14-remaining-git.md` 3.4.
- 3.4.1(변경 없는 diff 전체 숨김)·3.4.2(내용이 바뀌면 펼침 초기화)는 커밋 `f8cb76f0`에서 이미 끝났습니다(1/3 QA 1절). 기능표의 "재계산 때 펼침 재매핑"은 원본이 내용·언어가 바뀌면 model을 새로 만들어 펼침을 초기화하므로(`TS/features/git/diff-view.tsx` 61-73, monaco `diffEditorWidget.js` `setModel`) 3.4.2 규칙으로 대체됐습니다.

## 2. 원본 동작 근거

`MONACO` = `node_modules/monaco-editor/esm/vs`, `DE` = `MONACO/editor/browser/widget/diffEditor`, `DC` = `MONACO/editor/common/diff/defaultLinesDiffComputer`.

| 동작 | 원본 |
| --- | --- |
| 이동 계산 | `DC/computeMovedLines.js` 16-247(단순 삭제·삽입 유사도 > 0.90, 3줄 해시 이동, 비슷한 줄 확장, 거리 합 2 이하 합치기, 15자·2자 줄 2개 미만 제외, 같은 diff 안 이동 제거), `DC/utils.js` 19-60(`isSpace`, `LineRangeFragment`) |
| 줄 해시·계산 생략 | `DC/defaultLinesDiffComputer.js` 26-49(한 줄 이하 같은 문서·빈 한 줄 문서는 이동 없음, `trim()` 완전 해시) |
| 이동 안 변경 | 같은 파일 151-159(`computeMoves` → `refineDiff` → `lineRangeMappingFromRangeMappings(.., true)`), `MONACO/editor/common/diff/rangeMapping.js` 179-227 |
| 집합·탐색 | `MONACO/editor/common/core/ranges/lineRange.js` 161-310(`LineRangeSet`), `MONACO/base/common/arraysFind.js` 27-50·87-112(`MonotonousArray`는 앞 답 다음부터 찾음) |
| 이동 표시 조건 | `DE/diffEditorOptions.js` 63(`showMoves && renderSideBySide`) |
| zone·문구·Compare | `DE/features/movedBlocksLinesFeature.js` 138-158(양쪽 18px), 236-275(문구 네 가지, Compare 토글), `DE/style.css` 160-170, `MONACO/base/browser/ui/actionbar/actionbar.css` 41-59(11px, padding 3px, 비활성 `disabledForeground`) |
| 연결선 | 같은 기능 파일 40-121(블록 가운데 y, 트랙 간격 10·좌우 10, 화살표 15×15, 18px 사각형), 204-235(`LinesLayout`, 최대 6, 넘치면 가장 많이 겹치는 트랙), `DE/diffEditorWidget.js` 97-99(원본 편집기가 그 폭만큼 좁아짐) |
| 활성 이동 | 같은 기능 파일 159-201(마지막 focus 편집기의 커서 줄, 바뀌면 Compare 해제) |
| 테두리·Compare 장식 | `DE/components/diffEditorDecorations.js` 25-107, `MONACO/editor/browser/viewParts/blockDecorations/blockDecorations.js` 66-83(앞 zone 위~뒤 zone 아래, padding [4,0,4,4]), `DE/style.css` 104-145 |
| 다른 zone 정렬 | `DE/components/diffEditorViewZones/diffEditorViewZones.js` 387-519(`computeRangeAlignment`의 `handleAlignmentsOutsideOfDiffs`, `getAdditionalLineHeights`) |
| 숨김 막대 세부 | `DE/features/hideUnchangedRegionsFeature.js` 146-235(fold glyph, `collapseAll`), 266-431(끌기 2px·줄 단위·아래 스크롤 보정, tooltip 4종, breadcrumb), `DE/style.css` 6-102(띠 4px 위치·`focusBorder`·커서·그림자) |
| breadcrumb 출처·누름 | `MONACO/editor/contrib/diffEditorBreadcrumbs/browser/contribution.js` 46-56, `DE/diffEditorViewModel.js` 236-247·455-464(`FromBottom`) |
| 설정 소비 | `TS/shared/lib/diff-view-settings.ts` 12-15(두 설정 기본 false), ClaudeDiff는 적용 안 함(`TS/widgets/claude-diff-pane/claude-diff-pane.tsx` 58) |

## 3. 구현

`UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`.

### 3.1 이동 계산 (`ED/diff-moves.rs`, 새 모듈 `diff_moves`)

- 공개 항목: `LineMapping`(monaco `LineRangeMapping`), `LineChange { original, modified, inner }`(`DetailedLineRangeMapping`), `MovedText { original, modified, changes }`, `moved_lines`(`computeMovedLines`), `moved_texts`(`computeMoves` + `computeDiff`의 생략 조건).
- 원본 순서 그대로 옮겼습니다: 단순 삭제·삽입 짝(문자 히스토그램 유사도) → 남은 변경에서 3줄 창 해시 후보(마지막 후보 확장, 길이 역순 안정 정렬, `LineRangeSet` 빼기·교차) → 위아래 비슷한 줄 확장(`MonotonousArray` 질의 순서 포함) → 가까운 이동 합치기 → 짧은 이동 제외 → 같은 diff 안 이동 제거 → 이동마다 1/3 묶음의 `diff_refine::refine`과 `lineRangeMappingFromRangeMappings` 묶기.
- `areLinesSimilar`는 원본 식 그대로입니다: Myers 입력 범위 끝 열이 줄 길이(마지막 글자 제외), 공백 무시 slice의 색인을 원래 줄에 대어 공백을 셈, 긴 줄의 비공백 수를 첫 줄 길이만큼만 셈. 화면에 보이는 이동 판정이 원본과 같아야 해서 결함 여부와 무관하게 유지했고 기준 자료가 이를 확인합니다.
- `ED/diff-refine.rs`는 `OffsetRange`·`SequenceDiff`(seq1·`invert`)·`Slice`(`new`·`elements`)·`myers`·`trim_js`를 `pub(crate)`로만 올렸습니다(동작 변경 없음, refine 기준 자료 4개 검사 통과).

### 3.2 계산 결과 전달

- `APP/git-cache.rs` `Diff.moves: Vec<MovedText>`.
- `APP/domains/git.rs` `with_hunks`: 한 blocking 작업 안에서 5000ms 마감 하나(`MAX_DIFF_COMPUTATION`)로 hunk·refine·이동을 계산합니다(원본 `computeDiff`의 `DateTimeout` 하나와 같음). 설정을 켜고 끄는 즉시 반영돼야 하고 캐시 키에 설정이 없어 항상 계산합니다(영역 문서 4절 함정 12). `line_diff`는 마감을 인자로 받게 했고 ClaudeDiff `Command::Hunks`는 지금처럼 따로 5000ms입니다. ClaudeDiff는 이동을 계산하지 않습니다.
- `Surface.moves`·`show_moves`: diff 탭(작업 트리·staged·커밋 diff)과 충돌 비교가 `settings.editor_diff_show_moves`를 매 프레임 읽고, 파일 이력(inline 고정)·ClaudeDiff는 false.
- `Parts.outline`: 편집기의 기존 심볼 공급 `editor_symbols.model(project, 수정 쪽 snapshot)`(LSP 모델, 없으면 내장 JSON/HTML 모델)을 diff 위젯 `Request.outline`으로 넘깁니다. diff 탭·파일 이력은 그 프로젝트로, 충돌 비교·ClaudeDiff는 None.
- `APP/git-diff.rs` `Appearance::new`: `focus_border` ← `app.focusBorder`(TS `theme.ts` 40 `focusBorder`), `unchanged_region_shadow` dark `#000000`/light `#737373BF`, `disabled_foreground` dark `#CCCCCC80`/light `#61616180`(monaco 기본값, TAIDE 매핑 없음).

### 3.3 diff 위젯 이동 표시 (`UI/diff-view.rs`, side-by-side에서만)

- `Request.moves`·`show_moves`·`outline`, `Colors.focus_border`·`unchanged_region_shadow`·`disabled_foreground`. 공개 상수 `MOVED_BLOCK_ZONE_HEIGHT`(18)·`MOVE_BORDER`(`#8b8b8b9c`)·`MOVE_ACTIVE_BORDER`(`#FFA500`)·`COMPARE_LABEL`과 tooltip 문구 상수.
- zone: 이동마다 양쪽 블록 첫 줄 앞 18px. 띠 목록 순서는 채움 → 막대 → 이동 zone이라 기존 색인(채움 빗금, 막대 누름)이 그대로입니다.
- 정렬: `aligned_fillers`(기존 `fillers`는 빈 추가 높이로 이것을 부름)가 `computeRangeAlignment`의 바깥 정렬과 hunk 안 추가 높이를 옮겨, 한쪽 이동 zone 높이만큼 다른 쪽 대응 줄 뒤에 채움 띠를 둡니다. 그래서 이동 뒤 바뀌지 않은 줄이 양쪽 같은 높이입니다.
- 문구·Compare: zone 오른쪽(편집기 오른쪽 − 스크롤 막대 − 4px), zone 위에서 4px 올려 11px 글자. 원본 쪽 "Code moved (with changes) to line a-b", 수정 쪽 "... from line a-b"(이동 안 변경이 있으면 "with changes"), 문구 색 `disabledForeground`, Compare는 `editor.foreground`이고 켜지면 `focusBorder` 40% 배경. accesskit Button(selected 상태) 이름 "Compare".
- 테두리: 블록 앞 zone 위~뒤 zone 아래(revert 묶음의 `Boundaries`), padding 위·아래·왼쪽 4, 2px 안쪽 선. 활성 이동은 `MOVE_ACTIVE_BORDER`.
- 연결선: 원본 블록 가운데에서 트랙까지, 수정 블록 가운데까지 내려가 화살표 앞까지 2px 선, 15×15 화살표, 화살표 뒤 18px 높이 편집기 배경 사각형(수정 쪽 줄 번호 칸 폭). 트랙은 `LinesLayout` 그대로(정렬 키, 최대 6). 열 폭 `(트랙 수 − 1) × 10 + 20`을 상태에 두고 다음 프레임부터 원본 편집기를 그만큼 좁힙니다(원본 observable 순환과 같은 한 프레임 뒤 반영).
- 활성 이동: 마지막으로 focus를 가진 쪽(기본 수정 쪽)의 커서 줄이 든 이동. focus 쪽이나 커서 줄이 바뀌고 새 활성 이동이 Compare 중인 이동과 다르면 Compare를 끕니다.
- Compare: 켜진 이동의 줄 변경만 줄 배경·± 표시·gutter 배경을, 내부 변경 전부를 문자 배경으로 그리고 hunk 장식은 그리지 않습니다(정렬·채움은 그대로, 원본도 같음). 다시 누르면 해제. 내용이 바뀌거나 이동이 사라지면 해제.

### 3.4 숨김 막대 세부 (`UI/diff-view.rs`)

- 끌기: 위·아래 띠 `Sense::click_and_drag`, 누르면 `Drag { 띠, 영역, 끝, 누른 y, 시작 값, 2px 넘음 }` 기록. 매 프레임 포인터 y 차이를 줄 높이로 반올림해 위는 `시작 + 줄`, 아래는 `시작 − 줄`을 `0..=줄 수 − 반대쪽`으로 자르고, 아래 끌기는 바뀐 줄 수만큼 스크롤을 보정합니다. 끄는 동안 그 영역은 전부 펼쳐져도 막대를 유지합니다(`shouldHideControls`). 떼었을 때 한 번도 2px를 넘지 않았으면 기존 20줄 펼침(아래는 기존 스크롤 보정). 끄는 동안 커서는 원본 `canMoveTop/canMoveBottom` 규칙(n/s/ns-resize), hover 커서도 같은 규칙으로 바꿨습니다.
- hover 강조: 이 막대를 끄는 중이 아니면 hover한 띠, 끄는 중이면 그 띠에 4px `focusBorder`(띠 위에서 4px 아래, 즉 가장자리 ±2px, 원본 transform·border 계산과 같음).
- 그림자: 막대 위·아래 가장자리에서 4px 동안 그림자 색 20% → 투명 그라데이션 mesh.
- tooltip: 위 띠 "Click or drag to show more above", 아래 띠 "... below", 아이콘 "Show Unchanged Region", 숨긴 줄 수 문구 "Double click to unfold"(문구 영역만 더블클릭 대상).
- 다시 접기: 영역이 전부 펼쳐지고 끄는 중이 아니면 양쪽 영역 첫 줄 lane 칸에 `U+EAF5`(16px, `editor.foreground`), 누르면 그 영역을 처음(모두 접힘)으로. hover 문구 "Fold Unchanged Region".
- breadcrumb: `outline`이 수정 문서 snapshot을 설명할 때, 숨긴 수정 줄 범위에서 시작하고 범위 밖에서 끝나는 심볼을 크기 역순(안정)으로 `"  |  "` 뒤에 codicon(`SymbolKinds.toIcon` 26종)·`" " + 이름`·chevron으로 잇고 문구와 함께 가운데 정렬. 누르면 `bottom = 영역 시작 + 줄 수 − 심볼 첫 줄`(`showModifiedLine FromBottom`).

## 4. 검증

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-09-monaco-moved-lines-oracle.mjs` | 503건 생성(`native/taide-native-editor/tests/fixtures/diff-moves-reference.tsv`, 이동 있는 사례 230): 이름 붙인 13쌍 × 공백 두 모드 + 무작위 240 × 2. monaco `computeDiff`가 TypeError를 던진 3건(random-11 1, random-94 2)은 기준 자료에서 뺐습니다(5절 1번) |
| `cargo test --quiet --manifest-path native/taide-native-editor/Cargo.toml --test diff-moves --test diff-refine ...` | diff-moves 2 passed(기준 자료 503건 전부 일치, 예산 소진), diff-refine 4 passed(가시성 변경 회귀). 첫 실행부터 일치 |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view ...` | 26 passed(기존 20 + 새 6: 이동 zone·문구·Compare 2개·정렬·테두리 2개·연결선·원본 20px 좁아짐·설정 끄면 없음·inline 없음 / Compare 누름 → 이동 안 바뀐 줄 하나만 줄 배경·문자 배경·켜짐 배경, 다시 누르면 hunk 장식 / 커서가 블록 안이면 활성 색 테두리 2·화살표 / 위 띠 3줄 끌기 중 띠 강조와 뒤 결과 15줄·2px 이하 떼기 20줄 / 그림자 mesh·아래 띠 hover 4px 강조·아이콘 전부 펼침 뒤 fold glyph 2개·누르면 다시 접힘 / breadcrumb 큰 것부터·숨긴 범위 안에서 끝나는 심볼 제외·누르면 12번째 줄부터 펼쳐 10줄 숨김). fmt 뒤 재실행 26 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... -- 실제_app_이동_표시 실제_app_미변경_영역_숨김 --test-threads=2` | 2 passed. 새 검사 `실제_app_이동_표시_설정은_열린_diff_탭에_바로_반영되고_inline이면_보이지_않는다`: 실제 저장소에서 함수 블록을 옮긴 작업 트리 diff 탭 → 설정 기본 꺼짐이면 문구 없음, 캐시 `Diff.moves` 1개(원본 2 → 수정 8) → `Command::PatchSettings(editor_diff_show_moves: true)` → 양쪽 문구·Compare 2개, 마지막 줄 "end"가 양쪽 같은 높이, 화살표 → Alt+\ inline이면 없음 → 다시 side-by-side면 있음 → 끄면 없음 |
| `cargo test --quiet ... --lib ... -- domains::git:: git_cache git_claude_diff git_diff search_editor provider_events 실제_app_ide_close_tab --test-threads=2` | 71 passed(앞 묶음 같은 필터 70 + 새 1, 시간 초과 없음) |
| `cargo check --quiet --all-targets`(editor, UI `--features native-host,inspection`, app) | 통과(경고는 모두 기존 파일: `tests/document-symbols.rs`, `tests/workbench.rs`, vendor wry, `editor-code-actions.rs`, `zen.rs`, `application-inlay-hints-tests.rs`) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib ...` | 오류 없음(동결 crate 소스 변경 없음) |
| `cargo fmt --manifest-path <editor/ui/app> -- --check` | 처음에 이번에 쓴 코드만 차이 → `cargo fmt` 적용 뒤 세 crate 모두 통과(`git status` 파일 목록 동일) |

실제 앱 경로: `main.rs` → `NativeApplication` → 탭 내용 `show_diff_tab` → `show_diff` → `show_surface` → `diff_view::show`(이동 zone·정렬·문구·테두리·연결선, 막대 끌기·glyph·breadcrumb), 데이터는 `Command::Read` → `with_hunks` → `diff_moves::moved_texts` → `git_cache::Diff.moves`. 새 App 검사가 설정 변경부터 그리기까지 이 경로를 실제 프레임으로 지납니다. 숨김 막대 세부 상호작용은 같은 위젯 함수라 UI 하네스로 확인했고, 설정 소비 App 검사(`실제_app_미변경_영역_숨김_...`)가 같은 경로 회귀입니다.

검사 순서: UI·App 검사를 구현 뒤에 썼습니다(새 필드·함수가 없어 검사가 컴파일 단계에서 실패하는 형태). App 검사의 처음 내용(옮긴 블록이 가운데 두 줄보다 짧지 않은 텍스트)은 libgit2 최소 편집이 가운데 두 줄을 옮긴 것으로 볼 수 있어, 실행 전에 가운데를 6줄로 늘려 블록 이동이 최소 편집이 되게 고쳤습니다(기대값을 출력에 맞춘 것이 아니라 입력 설계 수정). 기대값을 바꾼 검사는 없습니다.

다른 lane 소유 행 근거: settings-28의 diff 설정 2종은 이제 둘 다 소비자 App 검사가 있습니다 — `editorDiffHideUnchangedRegions`는 `실제_app_미변경_영역_숨김_설정은_열린_diff_탭에_바로_반영되고_끄면_모두_보인다`, `editorDiffShowMoves`는 `실제_app_이동_표시_설정은_열린_diff_탭에_바로_반영되고_inline이면_보이지_않는다`(둘 다 위 2 passed). settings-28 판정은 바꾸지 않았습니다.

## 5. 원본과 다르게 둔 점(근거)

1. 이동 위쪽 확장이 문서 첫 줄 앞(줄 0)에 닿으면 원본 `areLinesSimilar`가 `undefined.trim()`으로 TypeError를 던져 diff 계산 전체가 실패합니다(oracle 실행에서 3건 확인). native는 그 지점에서 확장을 멈춥니다(원본 결함 비재현). 그 밖의 원본 식은 그대로입니다.
2. Compare 해제: 원본은 Compare 누름이 편집기 focus를 옮기고, focus 이벤트가 `setTimeout` 뒤 활성 이동을 다시 계산해 커서가 그 이동 밖이면 방금 켠 Compare를 바로 끕니다. native는 누를 때 그 쪽 focus와 커서를 기준으로 기록해, 그 뒤 커서·focus 쪽이 바뀔 때만 같은 규칙으로 끕니다.
3. 문구 세로 위치는 zone 위 4px 올린 상자 안 3px padding으로 근사했습니다(원본 flex 줄 높이 대신). Compare 켜짐 배경의 둥근 모서리는 없습니다.
4. 연결선 시작 x는 원본 편집기 오른쪽 − 스크롤 막대 폭(`rect.right − content_rect.right`), 화살표 뒤 사각형 폭은 수정 쪽 gutter에서 lane 칸 앞까지(원본 `glyphMarginWidth + lineNumbersWidth` 대응)입니다.
5. 그림자는 원본 `inset 0 ±5px 5px -7px`의 흐림 꼬리를 4px·20% 선형 그라데이션으로 근사했습니다(UI 검사는 색 존재만 단언).
6. 띠 강조의 0.1초 전환은 없이 즉시 칠합니다. 원본 `.diff-hidden-lines:not(.dragging)`는 막대 DOM마다 판정하는데, native는 이 막대의 띠를 끄는 중이면 이 막대 hover를 칠하지 않는 것으로 같게 두었습니다.
7. fold glyph는 원본 glyph margin 대신 lane 칸에 그립니다(native diff 편집기에 glyph margin이 없음, 영역 문서 3.4.4 5번). 색은 상속값 `editor.foreground`.
8. tooltip은 앱 tooltip 경로 대신 egui `on_hover_text`(지연 있음)입니다(revert 묶음 선례). breadcrumb hover 색(`editorLink.activeForeground`)은 없습니다.
9. 정렬 보정에 넣는 다른 zone은 이동 zone뿐입니다. 숨김 막대는 양쪽 대응 줄에 같은 높이로 놓여 원본 계산에서도 같은 거리로 짝지어져 채움이 생기지 않고, 줄바꿈 추가 높이는 기존 채움처럼 0입니다(1/3 QA 3.6).
10. 같은 줄 뒤 zone 순서는 채움 → 막대 → 이동 zone입니다(원본은 별도 기능의 view zone 순서).

## 6. 남은 범위

- breadcrumb 심볼 출처(결정 필요): 지시대로 기존 편집기 심볼 공급(`editor_symbols.model`)을 재사용했고 위젯 표시·누름은 UI 검사로 확인했지만, diff 문서는 가상 문서라 LSP 심볼(보이는 파일 문서만 관찰, `APP/domains/editor.rs` 2438-2459)과 내장 JSON/HTML 공급(`APP/editor-json.rs` 116-119가 `DocumentKey::Virtual` 제외) 대상이 아니어서 실제 앱에서는 breadcrumb가 비어 있습니다. 원본은 monaco 내장 worker(JSON·CSS·HTML·TS)가 inmemory model에도 심볼을 줍니다. 공급 범위 확대는 editor lane 파일 변경이고 TS/JS는 P16에 걸려 이 묶음에서 하지 않았습니다. 원본 앱의 실제 표시 확인은 GUI 실행(P23)이 필요합니다(영역 문서 3.4 (g)).
- 3.4.4 6번 커서 이동 펼침(`ensureOriginalLineIsVisible`/`ensureModifiedLineIsVisible`): 기능표 비고 밖이라 영역 문서대로 범위 확인 뒤 진행할 항목으로 남겼습니다.
- 충돌 비교의 breadcrumb는 그 경로에 프로젝트가 없어 outline을 넘기지 않습니다(위 공급 문제가 풀리면 함께 연결).
- 허락 항목(30 문서 P01~P26)·미결 결정(06 문서 9절)에 해당하는 일은 하지 않았습니다.

## 7. 리뷰 반영(2026-11-09)

차단 항목은 없었습니다. 과대 판정 3건 중 git-50은 근거 보강(revert 묶음 문서 7절), shell-89·terminal-agent-68과 git-40·git-42·editor-76 partial은 리뷰가 타당하다고 확인해 판정을 유지했습니다. 비차단 7건은 모두 실제 코드·원본으로 확인했고 처리는 아래와 같습니다.

### 7.1 항목별 확인과 처리

| 리뷰 항목 | 확인 | 처리 |
| --- | --- | --- |
| Compare 켜짐 배경 출처 | 맞습니다. `movedBlocksLinesFeature.js` 260 `new ActionBar(.., { highlightToggledItems: true })` → `MONACO/platform/actionWidget/browser/actionWidget.css` 245 `.actions-container.highlight-toggled .action-label.checked { background: var(--vscode-actionBar-toggledBackground) !important }`(이 CSS는 `actionWidget.js` 4줄이 가져와 편집기 번들에 들어 있음), `actionWidget.js` 33 `actionBar.toggledBackground` 기본값 = `inputActiveOptionBackground`, TS `theme.ts` 64가 `inputOption.activeBackground` ← `button.primaryBackground`로 덮습니다. checked 상태의 글자색 규칙은 없습니다 | `Colors.toggled_background`를 더하고(앱 `Appearance::new`가 `button.primaryBackground`, dark `#89b4fa`·light `#1e66f5`) 켜진 Compare는 그 색을 그대로 칠합니다. `TOGGLED_OPACITY`(focusBorder 40%)는 지웠습니다. 3.3절의 "켜지면 `focusBorder` 40% 배경"은 이것으로 대체됩니다 |
| 프레임당 O(hunk 수 × 내부 변경 수) | 맞습니다(`text_changes`의 `refined.iter().any`, `aligned_fillers`·`selected_changes`의 hunk마다 `inner.iter().filter`) | `text_changes`는 바뀐 쪽 hunk 범위를 이진 탐색(O(M log H)). `aligned_fillers`·`selected_changes`는 공통 `hunk_changes`(원본 시작 줄로 `partition_point` 두 번, hunk당 O(log M))를 씁니다. 소속 조건 `old.start ≤ 시작 줄 ≤ old.end_exclusive`는 그대로입니다. 전제인 "inner는 문서 순서"는 `line_diff`가 hunk 순서대로 refine 결과를 이어 붙이고 refine 결과가 문서 순서라 성립하며(호출처 4곳 모두 `line_diff` 결과), 공개 문서(`Request.inner`, `fillers`)에 적었습니다. 정렬되지 않은 입력이 와도 범위 밖 slice로 멈추지 않게 `get(..).unwrap_or_default()`입니다 |
| `Boundaries::span` O(줄 거리 × 숨김 영역 수) | 맞습니다 | `Boundaries::new`가 숨김 범위를 정렬·병합하고 누적 줄 수를, 띠를 정렬된 Vec와 누적 높이(f64)를 만듭니다. `span`·`is_hidden`·`bands_after`가 이진 탐색(O(log K))입니다. 숨김 줄 수는 정수라 같고, 띠 높이 합은 f64 누적 차를 f32로 바꿔 기존 f32 순차 합과 정수 높이에서 같습니다 |
| `hunks.len() < 2`이면 이동 계산 생략 | 맞습니다. 단순 이동은 삭제 전용·삽입 전용 두 변경의 짝이고, 해시 이동은 한 변경의 원본 3줄 창과 수정 창에서만 나오며 위아래 확장도 그 변경 경계 안(`lines_above`·`lines_below`)입니다. 변경이 하나면 찾은 이동은 모두 `remove_moves_in_same_diff`에서 원본·수정 쪽이 같은 변경 색인이라 빠집니다 | `ED/diff-moves.rs` `moved_texts`가 `changes.len() < MOVE_MIN_CHANGES`(2)면 빈 결과를 냅니다. 리뷰는 `with_hunks`를 제안했지만, oracle 검사가 `moved_texts`를 그대로 부르므로 여기에 두어 기준 자료 503건이 가드 포함으로 회귀를 덮게 했습니다(변경이 1개 이하인 기준 사례 9건, 모두 이동 없음). 새 검사 `변경이_하나뿐이면_그_안에서_옮긴_블록도_같은_diff_안_이동이라_이동이_없다`: 같은 두 텍스트를 두 변경으로 주면 이동 1개, 한 변경으로 주면 가드 없는 `moved_lines`도 `moved_texts`도 0개 |
| inline `show_surface`의 삭제 줄 범위 합집합 | 맞습니다(영역 문서 3.3.5 그대로, 결함 아님) | 바꾸지 않았습니다. `APP/editor-syntax.rs` 575 `show_lines`가 같은 문서의 요청을 다시 하나의 합집합으로 묶으므로 hunk별로 나눠 불러도 요청 범위가 줄지 않습니다. 줄이려면 editor 영역 파일(`editor-syntax.rs`)의 범위 목록화가 필요해 이 lane 범위 밖이고, 큰 파일 inline 성능 작업 후보로만 남깁니다 |
| oracle 두 개의 절대 경로 | 맞습니다 | 두 `.mjs`가 `process.argv[2] ?? resolve(import.meta.dir, '../../node_modules')`에서 monaco 모듈을 동적 import합니다(기존 oracle의 `import.meta.dir` 기준 상대 경로 관례). 메인 저장소에서는 `bun docs/utils/<파일>.mjs`, node_modules가 없는 worktree에서는 node_modules 경로를 인자로 줍니다. 확장자 `.js` 변경은 이 lane 규칙상 파일 삭제가 불가해 하지 않았습니다(병합 때 메인 판단) |
| breadcrumb 실사용 공급 없음 | 맞습니다(6절에 이미 기록) | 바꾸지 않았고 git-42 partial을 유지합니다 |

### 7.2 검증

| 명령 | 결과 |
| --- | --- |
| `bun <lane>/docs/utils/2026-11-09-monaco-diff-refine-oracle.mjs /Users/hyunseokbyun/development/TAIDE/node_modules` | 340건. `wc -c -l` 전후 같음(340줄, 65,735 bytes) |
| `bun <lane>/docs/utils/2026-11-09-monaco-moved-lines-oracle.mjs /Users/hyunseokbyun/development/TAIDE/node_modules` | 503건, 이동 있는 사례 230, monaco 예외 3건(random-11 1, random-94 2) 그대로. `wc -c -l` 전후 같음(503줄, 574,435 bytes) |
| `cargo test --quiet --manifest-path native/taide-native-editor/Cargo.toml --test diff-moves --test diff-refine ...` | diff-moves 3 passed(기준 자료 503건 가드 포함 일치, 예산, 새 한 변경 검사), diff-refine 4 passed |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view ...` | 26 passed. Compare 검사는 이제 `toggled_background` 사각형이 양쪽 zone에 2개, 다시 누르면 0개임을 단언합니다. 숨김·revert·정렬·문자 강조 검사가 `Boundaries`·`hunk_changes`·`text_changes` 변경의 회귀입니다 |
| `cargo test --quiet ... --lib ... -- 실제_app_이동_표시 --test-threads=2` | 1 passed. 기존 검사를 넓혀 `diff_appearance.colors.toggled_background == button.primaryBackground`(실제 테마), 수정 쪽 Compare 클릭 뒤 그 색 사각형이 2개 늘고 하나가 클릭 지점을 포함함을 확인합니다 |
| `cargo test --quiet ... --lib ... -- domains::git:: git_cache git_claude_diff git_diff search_editor provider_events 실제_app_ide_close_tab --test-threads=2` | 71 passed(앞 수와 같음, 시간 초과 없음). settings-28 근거 검사 2개(`실제_app_미변경_영역_숨김_…`, `실제_app_이동_표시_…`) 포함, settings-28 판정은 바꾸지 않았습니다 |
| `cargo check --quiet --all-targets`(editor, UI `--features native-host,inspection`, app) | 통과(경고는 모두 기존 파일: `tests/document-symbols.rs`, `tests/workbench.rs`, vendor wry, `editor-code-actions.rs`, `zen.rs`, `application-inlay-hints-tests.rs`) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib ...` | 통과(동결 crate 기존 경고만, 소스 변경 없음) |
| `cargo fmt --manifest-path <editor/ui/app> -- --check` | 세 crate 모두 차이 없음 |

검사 순서: Compare 색은 UI·App 단언과 `Colors` 필드를 같은 단계에서 썼습니다(필드가 없어 컴파일 단계에서 실패하는 형태). 성능 세 건과 이동 가드는 동작을 바꾸지 않는 변경이라 기존 검사와 oracle 일치로 회귀를 확인했고, 새 한 변경 검사는 가드 유무와 무관하게 같은 결과임을 보이는 동치 검사입니다. 시간 단언 검사는 다른 lane 빌드 부하로 흔들릴 수 있어 넣지 않았습니다(복잡도 근거만).
