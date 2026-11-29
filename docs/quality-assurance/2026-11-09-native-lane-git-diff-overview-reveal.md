# git-diff lane 2차: diff overview ruler와 커서 이동 펼침 (overview-reveal)

- 대상 ID: git-40, editor-76, git-50(비고 갱신), git-42
- 브랜치: `lane/git-diff` (worktree `/Users/hyunseokbyun/development/TAIDE-lanes/git-diff`)
- 기준: `docs/handoff/native-completion/14-remaining-git.md` 3.3.7(overview ruler 1~6단계), 3.4.4 6번(커서 이동 펼침, 메인 결정으로 git-42 범위)
- 판정: git-40 complete, editor-76 complete, git-50 complete 유지(overview ruler 이관 문구 정리), git-42 partial(남은 것: breadcrumb 가상 diff 문서 심볼 공급)

## 1. 원본 동작 근거

### 1.1 overview ruler (git-40, editor-76, git-50 표면 공통)

| 항목 | 원본 | native |
| --- | --- | --- |
| 열 폭 | `overviewRulerFeature.js` `ONE_OVERVIEW_WIDTH = 15`, `ENTIRE_DIFF_OVERVIEW_WIDTH = 30` | `diff_view::OVERVIEW_WIDTH`, `OVERVIEW_TOTAL_WIDTH` |
| 배치 | `diffEditorWidget.js` 92-102: 수정 편집기 폭 = 전체 − 수정 시작 − ruler 폭. 157줄: 분할선 비율의 기준 폭 = 전체 − ruler 폭. 139줄: inline 전환 폭 비교는 전체 폭 | `show`가 오른쪽 30px를 떼고 남은 폭으로 분할·inline 열을 나눔. `is_side_by_side`는 떼기 전 폭 |
| 두 칸 | 같은 파일 130-150: 원본 ruler `right: 15`, 수정 ruler `right: 0`, 높이 = 전체 높이 | 왼쪽 15px = 원본 삭제, 오른쪽 15px = 수정 삽입 |
| 칸 내용 | 같은 파일 100-120: `diff.mappings`의 원본·수정 줄 범위 중 길이 > 0만, 시작 view 줄과 view 줄 수(`heightInLines`)로 zone | hunk의 `old_lines`/`new_lines` > 0인 쪽(`changed_ranges`), 편집기가 첫 행 top과 행 수 × 줄 높이로 돌려준 `EditorOutput.overview_offsets` |
| 투영 | `overviewZoneManager.js` `resolveColorZones`: y = 높이 × offset / scrollHeight, 최소 높이 4(`MINIMUM_HEIGHT`), 가운데 정렬·열 안으로 자름. `overviewRuler.js` 같은 색 겹침은 합쳐 한 번 칠함 | `editor_overview::paint_zones` = 기존 스크롤바 표시 투영(`projected`)에 최소 4, 겹침 합치기(`paint_ranges`, 간격 0) |
| 색 | 58-59줄: `diffEditorOverview.insertedForeground`가 없으면 `diffEditor.insertedTextBackground`의 `transparent(2)`(alpha × 2, 1에서 자름). TAIDE `theme.ts` 28-30: `diff.insertedBackground`/`removedBackground` | `Appearance::new`가 두 색의 alpha를 2배(`saturating_mul`)로 `inserted_overview`/`removed_overview` |
| 열 배경 | `style.css` 183-184: light `rgba(0,0,0,0.03)`, dark `rgba(255,255,255,0.01)` | `OVERVIEW_BACKGROUND_LIGHT (0,0,0,8)`, `_DARK (255,255,255,3)` |
| viewport | 같은 파일 133-140: `ScrollbarState(0, size, 0, 수정 편집기 높이, 수정 scrollHeight, scrollTop)`의 slider 위치·크기, 폭 30. `scrollbarState.js`: 필요 없으면 크기 = 보이는 높이, 필요하면 `max(20, floor(visible² / scroll))` | `Slider::new`(같은 식, `VIEWPORT_MIN_SIZE = 20`) |
| viewport 색 | `style.css` 306-316: `scrollbarSlider.background`, hover·active `scrollbarSlider.hoverBackground`/`activeBackground`. TAIDE `theme.ts` 175-177: `scrollbar.thumb`, 둘 다 `scrollbar.thumbHover` | `Colors.viewport`/`viewport_hover` |
| 누름·끌기 | 68-70줄 `delegateVerticalScrollbarPointerDown` → `abstractScrollbar.js` 128-193: slider 안 누름은 끌기 시작, 밖 누름은 그 높이가 slider 가운데가 되게 스크롤(`getDesiredScrollPositionFromOffset`) 뒤 끌기, 끌기는 시작 상태의 `getDesiredScrollPositionFromDelta`. 왼쪽 버튼만 | `drag_overview`(누름은 `is_pointer_button_down_on`, 한 프레임 안 누름·뗌은 `clicked`로 같은 이동) |
| 휠 | 71-73줄 `delegateScrollFromMouseWheelEvent`: 수정 편집기 스크롤 | 열 위 휠을 수정 편집기 scroll top으로(같은 위젯의 revert 열 휠과 같은 즉시 스크롤) |

### 1.2 커서 이동 펼침 (git-42)

- `hideUnchangedRegionsFeature.js` 65-88: 원본·수정 편집기 `onDidChangeCursorPosition`(이유가 `ContentFlush`면 무시)마다 모든 selection의 시작 줄과 끝 줄에 `ensureOriginalLineIsVisible`/`ensureModifiedLineIsVisible(.., FromCloserSide)`.
- `diffEditorViewModel.js` 236-259: 그 줄이 숨긴 범위에 든 첫 영역만 `showOriginalLine`/`showModifiedLine`. 455-464 `showModifiedLine`: `top = line + 1 − (시작 + visibleTop)`, `bottom = (시작 − visibleBottom + lineCount) − line`, `top < bottom`이면 위를 `top`만큼, 아니면 아래를 `bottom`만큼 더 펼침.

## 2. 구현

### 2.1 overview ruler

- `native/taide-native-ui/src/editor_surface.rs`: `SurfaceExtras.overview_lines`(0부터, 끝 제외 줄 범위)를 받아 `EditorOutput.overview_offsets`(각 범위의 첫 행 top부터 `rows_of_line` 행 수 × 줄 높이)와 `EditorOutput.content_height`(세로 스크롤바가 쓰는 높이)를 돌려줍니다. 범위 사이 zone(이동 문구 띠 등)은 높이에 넣지 않습니다(monaco `heightInLines`).
- `native/taide-native-ui/src/editor-overview.rs`: `paint_zones` — 기존 스크롤바 표시와 같은 `projected` 투영, 최소 높이 인자, `paint_ranges`(간격 0)로 겹침 합치기.
- `native/taide-native-ui/src/diff-view.rs`:
    - `show`가 처음에 오른쪽 `OVERVIEW_TOTAL_WIDTH`(30)를 떼어 열 배경(`Colors.overview_background`)을 칠하고 `Sense::click_and_drag()`로 잡습니다. 남은 폭으로 side-by-side 분할(분할 비율 기준 폭도 줄어듦)·inline 열을 나눕니다. inline 전환 판정은 떼기 전 폭입니다.
    - `changed_ranges(hunks, is_original)`: 줄 수가 0이 아닌 쪽의 hunk 줄 범위. 원본 편집기(side-by-side)는 삭제 범위, 수정 편집기는 삽입 범위를 `overview_lines`로 넘깁니다. 기존 Compare 아닌 경우의 줄 배경 목록도 이 결과를 씁니다(같은 계산 두 번을 하나로).
    - inline에는 원본 편집기가 없으므로 원본 칸은 수정 편집기 안 삭제 줄 띠(`inline_zones`)의 content 위치를 씁니다(monaco inline의 원본 편집기는 이 띠와 같은 높이에 원본 줄을 둠). 투영 높이는 수정 편집기 것.
    - `overview_ruler`: 왼쪽 15px = 원본 삭제(`removed_overview`), 오른쪽 15px = 수정 삽입(`inserted_overview`), 그 위에 `Slider`(monaco `ScrollbarState`)로 계산한 viewport(`viewport`, hover나 끄는 중이면 `viewport_hover`). 누름·끌기는 `drag_overview`, 열 위 휠은 수정 편집기 scroll top을 바꿉니다. 결과 scroll top은 side-by-side면 두 편집기 동기화 목표(`target.y`)로, inline이면 수정 편집기 `scroll_by`로 반영합니다.
- `native/taide-native-app/src/git-diff.rs` `Appearance::new`: `inserted_overview`/`removed_overview` = `diff.insertedBackground`/`removedBackground` alpha × 2(`OVERVIEW_ALPHA_FACTOR`, 255에서 자름), `overview_background` = `OVERVIEW_BACKGROUND_DARK`/`_LIGHT`(`ThemeType`), `viewport`/`viewport_hover` = `scrollbar.thumb`/`scrollbar.thumbHover`.
- 모든 diff 표면(작업 트리·staged·비교·커밋 diff 탭, ClaudeDiff, 파일 이력 inline, 충돌 비교)이 같은 `diff_view::show`를 지나므로 표면별 설정 없이 모두 그립니다. 원본도 어느 표면도 `renderOverviewRuler`를 끄지 않습니다(`src/features/git/diff-view.tsx` 46-50, `src/widgets/claude-diff-pane/claude-diff-pane.tsx` 58).

### 2.2 커서 이동 펼침

- `UnchangedRegion::show_line(reveal, line, is_original)`: `line`이 `hidden(reveal)` 범위에 있으면 monaco `showModifiedLine` 식으로 위(`top`)나 아래(`bottom`) 중 적은 쪽을 펼친 `Reveal`.
- `State.selection_lines`(쪽마다 마지막으로 본 selection의 시작·끝 줄 목록)와 `reveal_selections`: 편집기를 그린 뒤 selection 줄이 직전과 다르고 문서 revision이 바뀐 프레임(원본 `ContentFlush`에 해당, 이 프레임에 펼침 상태도 초기화됨)이 아니면 각 줄로 첫 해당 영역을 펼치고, 펼쳤으면 그 view에 caret reveal을 요청합니다(새 배치에서 caret이 보이게). 처음 보는 selection은 기록만 합니다. side-by-side는 두 편집기, inline은 수정 편집기만(원본 기록은 비움).

### 2.3 다른 영역 파일 수정(병합 주의)

- `native/taide-native-ui/src/editor_surface.rs`(editor 영역 공용 파일): 14 문서 3.3.7 2·4단계가 지정한 대로 추가만 했습니다 — `SurfaceExtras.overview_lines`, `EditorOutput.content_height`·`overview_offsets`(둘 다 `native-host`), 기존 `editor_overview::paint` 호출 바로 뒤 offsets 계산 블록, `EditorOutput` 생성에 두 필드. 요청 목록이 비면 빈 Vec이라 다른 편집기 동작은 바뀌지 않습니다. editor lane과 병합할 때 같은 구조체에 필드가 겹치면 양쪽 필드를 모두 남기면 됩니다.
- `native/taide-native-ui/src/editor-overview.rs`: `paint_zones` 함수 추가만.

## 3. 검증

### 3.1 새 검사

| 종류 | 검사 | 확인하는 것 |
| --- | --- | --- |
| [U] | `overview_ruler는_오른쪽_30px_열의_두_칸에_원본_삭제와_수정_삽입_위치를_그리고_viewport를_덮는다` | 수정 편집기 오른쪽 끝 = 열 왼쪽, 열 배경, `overview_offsets`(원본은 맨 위 채움 띠 아래 2·4번째 줄, 수정 1·3번째 줄), 두 칸 사각형 top = 높이 × offset / scroll 높이, viewport top 0·크기 = `floor(h² / content)`. 900px inline: 원본 칸은 삭제 띠(2·5줄 높이), 수정 칸은 띠 아래로 밀린 삽입 줄 |
| [U] | `overview_ruler를_누르면_viewport_가운데를_그_높이에_두고_끌면_따라오며_휠은_수정_쪽을_스크롤한다` | 40줄·200px: viewport 밖 누름 → 그 높이가 viewport 가운데(±1px), 원본 스크롤 동기화, 끌기 30px → viewport 30px 이동(±1px), 열 위 휠 40px → 두 편집기 scroll top +40, 한 프레임 안 누름·뗌도 같은 이동 |
| [U] | `커서가_숨긴_줄로_가면_가까운_쪽부터_그_줄까지_펼친다` | `show_line` 식(보이는 줄 None, 위가 가까우면 top, 아래가 가까우면 bottom, 양쪽 시작이 다른 영역), 숨김 diff에서 수정 쪽 5번째 줄 선택 → "11 hidden lines"(위 5줄), 원본 쪽 37번째 줄 → "13 hidden lines"(아래 5줄), 다른 영역 유지, 보이는 줄로 옮기면 그대로 |
| [A] | `실제_app_diff_탭은_오른쪽_overview_ruler에_바뀐_줄과_viewport를_그리고_누르면_그_높이로_스크롤한다` | 실제 작업 트리 diff 탭(120줄, 60번째 변경): 열이 두 편집기 오른쪽, 삭제·삽입 칸이 같은 높이 하나씩, viewport 맨 위·열보다 짧음, 열 가운데 누름 → `row 001`이 사라지고 `row 070`이 양쪽에 보임, viewport 가운데 = 누른 높이(±1px) |
| [A] | `실제_app_숨김_diff에서_커서가_숨긴_줄로_가면_가까운_쪽부터_그_줄까지_펼친다` | 숨김 설정 diff 탭에서 보이는 줄 클릭은 펼치지 않고, ⌘End(문서 끝 41번째 빈 줄, 끝 영역 안) → 끝 영역이 아래 1줄 펼쳐져 "17 hidden lines" 양쪽, 첫 영역 15줄 유지 |
| [A] | `실제_app_claude_diff는_오른쪽_overview_ruler의_두_칸에_원본_삭제와_수정_삽입_위치를_그린다` | 실제 IDE `openDiff` → ClaudeDiff 탭(hunk `3,1,3,1`까지 기다림): 열이 수정 편집기 오른쪽, 삭제·삽입 칸 하나씩 같은 높이, viewport 맨 위. reject로 IDE 요청에 응답한 뒤 단언 |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::show_diff`/`show_claude_diff_tab` → `show_surface` → `taide_native_ui::diff_view::show` → `overview_ruler`/`reveal_selections`(위 [A] 3개가 이 경로를 지남). 색은 `git_state.diff_appearance`(`Appearance::new`).

검사 작성 순서: overview 검사는 구현 전에는 `Colors`·`EditorOutput`에 새 필드가 없어 컴파일되지 않는 상태였고, 커서 펼침 검사는 `show_line`이 없던 상태였습니다. 구현을 임시로 되돌려 실패를 재현하지는 않았습니다(04 문서 1.3). ClaudeDiff [A]는 처음에 hunk가 비지 않은 때를 기다려 디스크 읽기 전 hunk(`0,0,1,3`)로 그린 프레임을 보고 실패했고(그 상태로는 올바른 표시), 원본 읽기 뒤 hunk를 기다리도록 검사를 고쳤습니다.

### 3.2 실행 결과

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view --locked --offline --target-dir <lane target>` | 29 passed(기존 26 + 새 3). 기존 3개(`가운데_분할선을_끌면_원본_폭이_바뀐다`, `쓰기_가능한_수정_쪽은_…revert_block…`, `이동_표시는_좌우_보기에서_…`)는 분할 기준 폭이 `WIDE.x`에서 `WIDE.x − 30`(monaco `diffEditorWidget.js` 157)으로 바뀌어 기대값 상수를 `CONTENT_WIDTH`로 고쳤습니다 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> -- domains::git::diff_tests domains::git::claude_history_tests domains::git::editor_tests --test-threads=2` | 26 passed(새 3 포함, 충돌 비교·커밋 diff·파일 이력·ClaudeDiff 회귀 포함) |
| `cargo test --quiet --no-fail-fast --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir <lane target>` | 29개 대상 666 passed. 실패 2개 대상(`snippet-parser` 5건, `snippet-session` 1건)은 모두 `Cannot find module '../../../../node_modules/monaco-editor/...'` — 검사가 실행 시 bun oracle로 worktree의 `node_modules`를 읽는데 lane worktree에 없음(이번 변경과 무관, 메인 저장소 병합 게이트에서 실행됨) |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets ...` | 통과(기존 `tests/workbench.rs` unused_mut 경고 1건) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets ...` | 통과(기존 vendor·`zen.rs`·`editor-code-actions.rs` 경고만) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib ...` | 통과(기존 dead_code 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 통과(`cargo fmt` 적용 뒤 바뀐 파일은 이번에 고친 파일뿐) |

`taide-native-editor`·`taide-model`·`crates/*`는 바꾸지 않았습니다.

## 4. 원본과 다르게 둔 점(근거)

1. **원본 쪽 커서 펼침 식**: monaco `showOriginalLine`(`diffEditorViewModel.js` 465-474)은 `top = line − 시작`, `bottom = 시작 + lineCount − line`로 계산한 뒤 위에 `bottom − top`, 아래에 `top − bottom`을 더합니다. 예를 들어 영역 10줄부터 20줄에서 19번째 줄은 위로 2줄만 펼쳐 커서 줄이 여전히 숨고, 11번째 줄은 18줄을 펼칩니다. 커서 줄을 보이게 한다는 목적과 맞지 않는 결함이라(04 문서 1.3 "원본 결함은 재현하지 않음") 원본 쪽도 수정 쪽 `showModifiedLine` 식을 원본 줄 번호로 씁니다(`UnchangedRegion::show_line`).
2. **마지막 줄까지 닿는 변경의 ruler 높이**: monaco는 끝 줄(끝 제외 번호)을 `convertModelPositionToViewPosition(new Position(endLineNumberExclusive, 1))`로 바꾸는데, 문서 끝을 넘는 번호는 `validatePosition`이 마지막 줄로 당겨 그 변경의 표시가 한 줄 짧아집니다. 결함이므로 재현하지 않고 변경 줄 수 그대로 그립니다.
3. **휠 전달**: monaco는 수정 편집기의 휠 처리로 넘겨 편집기 smooth scrolling 설정을 따릅니다. native는 같은 위젯의 revert 열 휠(1차 revert 묶음)과 같게 수정 편집기 scroll top을 바로 바꿉니다. 끝 위치는 같고 애니메이션만 없습니다.
4. **viewport hover**: CSS `:hover`/`:active`는 viewport 요소 위에서만 적용됩니다. native는 포인터가 viewport 사각형 안에 있거나 열을 누른 채 끄는 동안 hover 색입니다. 열의 viewport 밖 누름은 원본도 viewport를 포인터 아래로 옮긴 뒤 끌기를 시작하므로 끄는 동안 포인터는 viewport 위입니다.
5. **inline의 원본 칸**: monaco inline에는 보이지 않는 원본 편집기가 있고 그 ruler가 원본 편집기 배치로 삭제 범위를 그립니다. native inline은 원본 편집기를 만들지 않으므로(1차 refine-render 묶음 3.3.4 결정) 수정 편집기 안 삭제 줄 띠의 위치를 씁니다. 원본 편집기의 정렬 zone이 이 띠와 같은 높이라 위치가 같습니다.

## 5. 남은 범위

- git-42: breadcrumb의 가상 diff 문서 심볼 공급(editor-langsvc lane이 같은 파일을 고치는 중이라 이번 묶음에서 하지 않음, 메인 결정).
- 3.3.8 원본 차이(inline 삭제 zone 전구 메뉴, 두 편집기 사이 그림자, diff 안 sticky scroll)는 범위 결정 대기라 하지 않았습니다(git-40 행 범위 밖).

## 6. 리뷰 반영(2차 수정)

리뷰 차단 항목은 없었고, 과대 판정 3건과 비차단 항목을 아래처럼 처리했습니다.

### 6.1 git-40·editor-76 complete와 3.3.8 (과대 판정 1) — 근거 보강, 판정 유지, 사용자 결정 요청

- 판정 범위: git-40 기능 열("side-by-side, 줄 단위 변경 하이라이트, 공백 변경도 diff, 읽기 전용, 자동 레이아웃, 언어별 하이라이트")과 결정 4 A가 채택한 열거 목록(06 문서 6.4 결정 4: 900px 자동 inline, 분할선 끌기, filler 빗금, ± 표시, 문자 단위 강조, overview ruler, ClaudeDiff revert 화살표)입니다. 14 문서 3.3 (a)도 git-40의 남은 범위를 이 목록의 다섯 항목으로 적었고 모두 구현·검사됐습니다. "원본에서 보이고 누를 수 있는 것은 모두"는 사양(`docs/research/2026-10-28-lane-git-spec.md` 722줄)의 추천 이유 문구이고, 3.3.8은 14 문서 스스로 "기능표에 없는 원본 차이 … 범위를 넓히는 일"로 분리해 둔 항목입니다.
- 새로 확인한 사실(정적 읽기): sticky scroll은 원본 기본 설정에서 diff에 보일 가능성이 높습니다. TAIDE 숨김 설정 기본값 false(`src/shared/lib/diff-view-settings.ts`) → `diffEditorEditors.js` 162-167이 편집기 기본 `stickyScroll`을 넘김 → monaco 기본 `enabled: true`·`defaultModel: 'outlineModel'`(`editorOptions.js` 1382) → 개요 공급이 없으면 접기 공급·들여쓰기 모델로 대체(`stickyScrollModelProvider.js` 47-56) → 원본은 `monaco-editor` 전체를 import(`src/shared/lib/monaco/setup.ts` 1줄)해 기여가 등록됨. GUI 확인은 하지 않았습니다.
- 처리: 판정은 complete로 두되, 두 행 비고에 "3.3.8을 사용자가 범위에 넣으면 partial로 돌아감"을 적고 결정을 요청합니다(14 문서 3.3.8 갱신 줄). 포함하면 14 문서 3.5 (f)의 "3.3의 공통 장식" 조건 때문에 git-50도 영향을 받습니다. `docs/acknowledge` 기록은 메인 소유라 하지 않았습니다.

### 6.2 editor-76 "모든 diff 표면" 표현 (과대 판정 2) — 근거 보강과 표현 정정

- 새 [A] `실제_app_커밋_diff_탭도_오른쪽_overview_ruler의_두_칸에_원본_삭제와_수정_삽입_위치를_그린다`(`application-git-claude-history-tests.rs`): 임시 저장소의 두 커밋(`alpha\nbeta\n` → `alpha\nBETA\n`)으로 커밋 diff 탭을 열고, 열이 수정 편집기 오른쪽, 삭제·삽입 칸이 하나씩 같은 높이, viewport 맨 위임을 단언합니다. 이미 구현된 동작의 표면 확대 검사라 구현 전 실패 단계는 없습니다.
- 표현: overview ruler의 실제 App 검사는 diff 탭·커밋 diff·ClaudeDiff 세 표면이고, 파일 이력 inline·충돌 비교는 같은 `domains/git.rs` `show_surface` → `diff_view::show` 호출 경로와 위젯 단위 UI 하네스(inline 원본 칸 포함)가 근거라고 기능표 editor-76·11 문서 3.12에 고쳐 적었습니다.

### 6.3 git-42 partial (과대 판정 3)

리뷰가 판정과 남은 범위를 맞다고 봤으므로 판정은 바꾸지 않았습니다. 14 문서 3.4.4 6번·(g)의 "범위 확인 뒤 진행" 문장에 구현 사실을 갱신 줄로 덧붙였습니다.

### 6.4 비차단 항목

1. **커서 펼침 발생 조건(코드 수정)**. 리뷰 반박: monaco `onDidChangeCursorPosition`은 주 커서 위치가 바뀔 때만이 아니라 커서 상태(보조 커서·anchor 포함) 하나라도 바뀌면 발생합니다(`cursor.js` 321-335 `_emitStateChangedIfNecessary`가 모든 cursor `modelState`를 비교, `codeEditorWidget.js` 1351-1361이 그 이벤트로 발생). 그래서 모든 selection의 시작·끝 줄을 보는 native 동작은 원본과 같습니다. 실제로 남아 있던 차이는 native가 "selection 줄 목록"이 바뀔 때만 확인해 같은 줄 안 열 이동을 놓친 점이었습니다. `State.known_selections`(쪽마다 마지막 `SelectionSet`)와 비교하도록 고쳤고, 줄 계산(`text_position`)은 바뀐 프레임에만 합니다(리뷰 성능 메모의 매 프레임 계산도 함께 줄어듦). 새 [U] `숨긴_줄의_커서가_같은_줄_안에서만_움직여도_그_줄까지_펼친다`: 첫 프레임 전에 숨긴 5번째 줄에 caret을 두면 기록만 하고("15 hidden lines" 유지, head 그대로 단언), 같은 줄 2열로 옮기면 위에서 5줄을 펼칩니다("11 hidden lines"). 수정 전 실행에서 마지막 단언이 `left: 0, right: 2`로 실패하는 것을 확인했습니다.
2. **caret reveal 대상**: 펼친 뒤 주 selection head만 보이게 합니다. monaco 키보드 커서 명령은 `revealAllCursors`(`viewModelImpl.js` 984-986)로 모든 커서 범위를 보이게 하므로, 숨긴 줄을 가리킨 것이 보조 selection뿐인 다중 selection에서는 스크롤 위치가 다를 수 있습니다. 읽기 전용 diff에서 다중 selection으로 숨긴 줄을 가리키는 일은 드물어 바꾸지 않았습니다(남은 원본 차이).
3. **`THIRD_PARTY_LICENSES.md`**: `src/diff-view.rs` 항목 끝(git-diff lane 블록)에 `overviewRulerFeature.js`, `scrollbarState.js`, `abstractScrollbar.js`, `overviewZoneManager.js`, `hideUnchangedRegionsFeature.js` 커서 listener, `diffEditorViewModel.js` `showModifiedLine` 출처를 한 문단 추가했습니다.
4. **문서 문구**: 14 문서 3.3 (a) 2차 갱신 줄을 "범위 결정을 기다리는 중이라 구현하지 않았습니다"로 고쳤습니다. 기능표 shell-89 비고의 "git-40 overview ruler는 git-40 행이 추적합니다"는 이번 묶음 행이 아니라 고치지 않았습니다(메인 정리 대상).
5. **그대로 둔 것**: 병합 위험(`editor_surface.rs`·`editor-overview.rs` 추가 부분, 병합 뒤 `--test diff-view` 30개 재실행 필요), `overview_offsets`의 프레임당 O(hunk × zone) 비용(수천 hunk diff에서 첫 후보), 새 private 항목의 영어 `///`(같은 파일 기존 패턴)는 리뷰 의견대로 바꾸지 않았습니다. `docs/acknowledge` 기록(3.4.4 6번 메인 결정, 3.3.8 보류, canvas caret reveal은 monaco에 없는 native 보정)은 메인 소유입니다.

### 6.5 검증(이번 수정)

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view --locked --offline --target-dir <lane target> -- 숨긴_줄의_커서가_같은_줄_안에서만` (수정 전) | 1 failed(`11 hidden lines` 기대 2, 실제 0) |
| 같은 명령, 필터 없음(수정 뒤) | 30 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> -- domains::git::claude_history_tests::실제_app_커밋_diff_탭도 --test-threads=2` | 1 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> -- domains::git::diff_tests domains::git::claude_history_tests domains::git::editor_tests --test-threads=2` | 27 passed |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets --locked --offline --target-dir <lane target>` | 통과(기존 `tests/workbench.rs` unused_mut 경고 1건) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir <lane target>` | 통과(기존 vendor·`zen.rs`·`editor-code-actions.rs`·`fixture_with_emmet_peek` 경고만) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <lane target>` | 통과(기존 dead_code 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 통과(UI 새 검사의 줄바꿈 1곳을 rustfmt 형태로 고친 뒤) |

UI crate 전체 검사(3.2의 666 passed)는 이번 수정이 `diff-view.rs` 내부 상태 하나라 다시 돌리지 않았습니다. `taide-native-editor`·`taide-model`·`crates/*`·Cargo 파일은 바꾸지 않았습니다.
