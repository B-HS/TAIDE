# native lane misc-decisions — diff-extras 묶음(git-66, git-67, git-68, git-42)

> 작성일: 2026-11-30 · lane misc-decisions(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc-decisions`, 브랜치 `lane/misc-decisions`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`)
> 근거: 메인 채택 결정 (5) "git-66·67·68(diff 원본 기능 3종)은 기능표에 등록했으므로 구현", (6) "git-42 breadcrumb는 내장 JSON·CSS·HTML 심볼 공급을 가상 diff 문서로 넓혀 채움". 영역 문서 `14-remaining-git.md` 3.3.8·3.4.4 7번.
> 시작 시 `git status`: 앞 두 묶음(trash-port, table-a11y-aux-input)의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| git-66 | missing | complete | inline 삭제 띠 hover 줄의 gutter 오른쪽 전구(U+EA61), 누르면 첫 항목에 focus한 메뉴: Copy deleted/changed line(s), 여러 줄이면 Copy deleted/changed line (n), 수정 쪽이 편집 가능하면 Revert this change. 복사는 편집기 복사와 같은 platform clipboard 명령(`OutputCommand::CopyText`)으로 내고 검사는 그 명령을 단언합니다 |
| git-67 | missing | complete | side-by-side에서 수정 편집기가 원본 쪽 가장자리 6px에 `app.shadow`(monaco `scrollbar.shadow`) 그라데이션 그림자를 드리우고, 둘 사이에 revert 열·이동 연결선 열이 있으면 원본 편집기도 그 열 위로 그림자를 드리웁니다 |
| git-68 | missing | complete | 숨김 설정이 꺼진 diff는 양쪽 편집기에 sticky scroll을 켭니다(TAIDE 편집기 sticky 설정과 무관, 원본과 같음). 각 쪽 문서의 심볼 sticky 모델(outline)을 먼저 쓰고 없으면 들여쓰기 모델입니다 |
| git-42 | partial | complete | 가상 diff 문서(원본·수정 쪽)에 내장 JSON·CSS·HTML 심볼·접기를 공급합니다(`inmemory://model/<owner>` URI). diff 탭·파일 이력·충돌 비교가 이 심볼로 숨김 막대 breadcrumb와 sticky scroll을 채웁니다(ClaudeDiff는 숨김 설정을 쓰지 않아 sticky만). 남은 native 차이(문서 첫 줄은 숨기지 못함)는 비고 유지 |

## 2. 원본 동작 근거

- git-66: `node_modules/monaco-editor/esm/vs/editor/browser/widget/diffEditor/components/diffEditorViewZones/inlineDiffDeletedCodeMargin.js` 전체. 전구는 `Codicon.lightBulb`(40), margin 오른쪽 끝(`right: 0px`, 43), 높이·line-height = 줄 높이(45-46). 수정 편집기 mouse move가 이 zone(content·gutter view zone)이면 보이고 아니면 숨김, 위치는 hover 줄(102-110, 119-135). 왼쪽 버튼 mousedown에서 메뉴를 `(e.posx, 전구 bottom + floor(lineHeight/3))`에 엽니다(93-101). 항목(55-89): `diff.modified.isEmpty`이면 deleted, 아니면 changed, `original.length > 1`이면 lines 문구와 `... line ({start + offset})` 항목, 편집 가능(`!readOnly`)이면 "Revert this change"(`DiffEditorWidget.revert` = `diffEditorWidget.js` 359-371, 수정 범위를 원본 범위 텍스트로 교체). 첫 항목 자동 선택(`autoSelectFirstItem: true`, 90). 줄 복사는 빈 줄이면 문서 EOL(73-79). zone 생성 조건은 inline이고 원본 범위가 빈 경우가 아닐 때(`diffEditorViewZones.js` 174-204). 문구는 monaco nls 영어(TAIDE는 monaco nls를 바꾸지 않음, 기존 Revert Block과 같은 처리). 색은 별도 규칙이 없어 편집기 전경색을 상속(`style.css` 242는 cursor만).
- git-67: `diffEditor/style.css` 296-304(`.editor.modified { box-shadow: -6px 0 5px -5px var(--vscode-scrollbar-shadow) }`, `.editor.original { box-shadow: 6px 0 5px -5px ... }`), TAIDE 매핑 `src/shared/lib/monaco/theme.ts` 178(`scrollbar.shadow` ← `app.shadow`). DOM 순서는 gutter(prepend, `features/gutterFeature.js` 91) → original → modified(`diffEditorWidget.js` 64-67)라, 수정 편집기 그림자는 항상 원본 쪽 위에 보이고 원본 편집기 그림자는 수정 편집기에 가려지며 사이에 gutter·이동 연결선 열이 있을 때만 그 열 위에 보입니다.
- git-68: TAIDE `src/features/git/diff-view.tsx` 46-50(diff 편집기 옵션은 `automaticLayout`, `readOnly`, `ignoreTrimWhitespace`뿐), monaco `components/diffEditorEditors.js` 162-167(숨김 설정이 켜지면 `stickyScroll.enabled: false`, 아니면 diff 옵션의 `stickyScroll` = 넘기지 않았으므로 편집기 기본값), 기본값 `common/config/editorOptions.js` 1382(`enabled: true`, `defaultModel: 'outlineModel'`), 모델 순서 `contrib/stickyScroll/browser/stickyScrollModelProvider.js` 47-56(outline → 접기 공급 → 들여쓰기). TAIDE 편집기 sticky 설정(`code-editor-settings.ts` 58)은 `CodeEditor`에만 적용되고 diff 편집기에는 닿지 않습니다.
- git-42: breadcrumb 출처는 `contrib/diffEditorBreadcrumbs/browser/contribution.js`(그 언어의 document symbol provider). monaco 내장 JSON·CSS·HTML worker는 언어별로 등록되어 diff가 만든 inmemory model에도 심볼을 줍니다(TAIDE `diff-view.tsx` 65-66 `monaco.editor.createModel(text, languageId)`, URI는 `inmemory://model/<n>`). LSP 소유 언어는 기존 경로 그대로입니다(아래 3.4).

## 3. 구현

### 3.1 git-66 inline 삭제 띠 전구와 메뉴 (`native/taide-native-ui/src/diff-view.rs`)

- 새 공개 상수: `COPY_DELETED_LINES_LABEL`·`COPY_DELETED_LINE_LABEL`·`COPY_CHANGED_LINES_LABEL`·`COPY_CHANGED_LINE_LABEL`·`REVERT_CHANGE_LABEL`(원본 영어), `LIGHTBULB_CODICON`(U+EA61). 비공개 `LIGHTBULB_MENU_GAP_DIVISOR = 3.0`(원본 `floor(lineHeight / 3)`).
- `removed_band_menu`(inline 분기에서 원본 줄 번호 열을 그린 뒤): 삭제 띠(`inline_zones` 순서 = `old_lines > 0`인 hunk 순서)마다 띠 사각형(수정 편집기 폭 × zone 높이, clip)을 `ui.rect_contains_pointer`로 확인하고 hover 줄 offset = `floor((y - zone.top) / 줄 높이)`. 메뉴가 열려 있으면 그 띠·줄의 전구를 계속 그립니다(원본은 메뉴 위로 마우스가 가도 편집기 mouse move가 없어 그대로 보임).
- 전구 칸: x = `gutter_rect.right() - 16 .. gutter_rect.right()`, y = hover 줄 행. `Sense::click`, pointer 커서. 누르면 `State.lightbulb = Some(Lightbulb { band, offset, anchor })`, anchor = (누른 x, 칸 bottom + floor(줄 높이/3)), `Popup::open_id`.
- 메뉴: `egui::Popup::new(..).kind(Menu).layout(top_down_justified).style(menu_style).open_memory(None)`(UI crate의 기존 메뉴와 같은 egui menu 형태). 여는 프레임에 첫 항목 `request_focus`. 항목 누름은 `ui.close()`. Escape·바깥 누름으로 닫히면 다음 프레임에 상태를 지웁니다. diff 내용이 바뀌면(revision 변화) 상태를 지웁니다.
- 동작: 전체 복사·Revert는 기존 `revert_edits(RevertAction::Block(hunk))`를 재사용합니다(원본 범위 텍스트가 줄 시작~줄 시작, 마지막 줄 뒤는 문서 끝 = monaco `toExclusiveRange` + `getValueInRange`). Revert는 그 결과를 `Output.revert`로 돌려주고(ClaudeDiff가 기존 `Intent::RevertClaudeDiff`로 적용), 복사는 `ui.ctx().copy_text(..)`. 줄 복사는 원본 줄 내용(EOL 제외), 빈 줄이면 `metadata.line_ending.as_str()`.
- 앱 배선 변경 없음: 모든 diff 표면이 `show_surface` → `diff_view::show`를 지나므로 diff 탭·파일 이력·충돌 비교·ClaudeDiff의 inline 모드에 모두 적용됩니다.

### 3.2 git-67 편집기 사이 그림자

- `Colors.editor_shadow`(공개 필드, `APP/git-diff.rs` `Appearance::new`에서 `app.shadow`). UI 검사 `COLORS`에 값 추가.
- `paint_editor_shadow`: 편집기 가장자리에서 `EDITOR_SHADOW_EDGE_OPACITY = 0.66` 배 색, 6px(`EDITOR_SHADOW_WIDTH`) 밖에서 투명인 수평 그라데이션 mesh. 0.66은 CSS `5px` blur(σ = 2.5)와 `-5px` spread·6px offset으로 그림자 상자 가장자리가 편집기 경계 1px 안쪽에 있을 때 경계에서의 덮임 Φ(0.4) ≈ 0.66입니다. 곡선은 선형으로 근사했고 위·아래 끝 5px의 감쇠는 그리지 않았습니다(기존 숨김 막대 그림자와 같은 근사 방식).
- side-by-side 분기 마지막(revert 열·연결선 뒤, 1px 경계선 앞)에 수정 편집기 그림자 `[split, split - 6]`, 원본 편집기 오른쪽 끝이 split보다 왼쪽이면(revert 열이나 이동 연결선 열) `[원본 right, min(원본 right + 6, split)]`.

### 3.3 git-68 diff sticky scroll

- `diff_view::show`: 기존 `presentation.options.sticky_scroll = false`를 `!request.hide_unchanged`로 바꾸고, 새 `Request.sticky_models: [Option<Arc<StickyModel>>; 2]`를 쪽마다 presentation 복제본의 `sticky_model`로 넣어 각 편집기에 줍니다. 편집기의 기존 sticky 계산(`editor_sticky_scroll::State::model`)이 공급 모델(그 문서를 설명할 때만) → 접기 영역 → 들여쓰기 순으로 고릅니다. diff 편집기는 접기를 끄므로 공급 모델이 없으면 들여쓰기입니다.
- 앱 `show_surface`: `Parts.sticky`(`EditorStickyColors`, 앱 `editor_sticky_colors`)를 `sticky_colors`로 넣고, 쪽마다 `editor_symbols.sticky(project, snapshot)`로 sticky 모델을 구합니다. 네 표면 모두 `Parts.outline`에 프로젝트를 넘깁니다(ClaudeDiff는 이전에 None, 숨김 설정을 쓰지 않으므로 breadcrumb 변화는 없고 sticky만 받음).
- sticky 줄 우클릭 메뉴(`sticky_toggle_label`)는 diff에서 주지 않았습니다. 원본 diff 편집기의 sticky 토글은 standalone 설정 서비스 경로라 TAIDE 설정과 연결되지 않고, native diff 편집기는 원래 편집기 우클릭 메뉴를 받지 않습니다(5절 8번).

### 3.4 git-42 가상 diff 문서 내장 심볼

- `APP/editor-html.rs` `provides_symbols`(Normal tier, AppFile 아님, `html`): 기존 `is_html`은 `Virtual`이 아니고 `provides_symbols`인 문서로 같은 결과를 유지합니다. `APP/editor-css.rs` `symbol_dialect`도 같은 구조(기존 `dialect`는 Virtual 제외 유지). 다른 내장 기능(검증·서식·완성·선택 범위)은 기존 함수를 그대로 써서 가상 문서로 넓어지지 않습니다.
- `APP/editor-json.rs`: `provides_symbols`가 새 두 함수를 쓰고, `tick` 대상에서 `Virtual` 제외를 뺐습니다(AppFile 제외 유지, 보이는 view가 있는 문서만). 기존 필터의 `|| dialect(..).is_some()`는 `provides_symbols`에 이미 포함되어 지웠습니다. `build`의 JSON URI는 가상 문서면 `inmemory://model/<owner tab>`(JSON 심볼 계산에서 URI는 keybindings 판정에만 쓰임, `ED/json-symbols.rs` 235-236). 내장 JSON 검증(`editor_json_validation`)은 그대로 가상 문서를 제외합니다.
- 결과: `editor_symbols.model(project, 가상 snapshot)`이 내장 모델을 돌려주므로 기존 `Parts.outline` 경로(diff 탭·파일 이력)가 breadcrumb를 채우고, 충돌 비교는 `show_conflict_compare`에 프로젝트를 넘겨 `outline: Some(..)`으로 연결했습니다(`APP/git-editor.rs`).
- LSP 소유 언어: 가상 문서는 LSP에 보내지 않는 문서(`VirtualKey` 문서 주석)라 LSP 심볼 entry가 없습니다. `editor_symbols.model`은 기존대로 LSP 모델을 먼저 보고 없으면 내장 모델이라, LSP만 공급하는 언어(TS·JS 등)의 diff breadcrumb·sticky outline은 비어 있고 sticky는 들여쓰기 모델입니다. TS/JS 내장 공급은 P16 범위입니다.

## 4. 검증

실제 앱 경로: `main.rs` → `NativeApplication` → 탭 내용 `show_diff_tab` → `show_diff` → `show_surface` → `diff_view::show`(전구 메뉴·그림자·sticky·breadcrumb), 충돌 비교는 `show_git_editor` → `show_conflict_compare` → `show_surface`, 심볼 공급은 `logic` → `reconcile_builtin_json` → `editor_json::State::tick` → `editor_symbols.install_builtin`. 새 App 검사 4개가 이 경로를 실제 프레임으로 지납니다.

모든 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`를 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(기존 경고만: `is_applying`, `zen.rs`, `fixture_with_emmet_peek` 등 이 묶음과 무관) |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view` | 36 passed(기존 30 + 새 6: 전구 위치·띠 밖 지움 / 메뉴 항목·위치·첫 항목 focus·빈 줄 복사·전체 복사 / Revert this change 편집·한 줄 삭제 / 그림자 좌우·revert 열·inline 없음 / sticky 양쪽·숨김 켜면 없음 / 심볼 모델은 그 문서에만). fmt 뒤 재실행 36 passed |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- domains::git::diff_tests --test-threads=2` | 17 passed(새 3 + 기대를 바꾼 기존 2 포함) |
| `cargo test ... --lib -- 실제_app_충돌_비교_대화상자의_숨긴_영역_막대는 --test-threads=2` | 처음 4회 실패(단계별 진단 단언을 더해 원인 확인: 해결 대화상자가 자리 잡기 전 첫 프레임 좌표로 "Compare Changes"를 눌러 뒤의 편집기가 눌림, `pending=true`·커서 Ln 8. 검사 설계 결함이라 기존 충돌 검사처럼 대화상자 제목을 기다리고 settle한 뒤 누르게 고침), 수정 뒤 1 passed |
| `cargo test ... --lib -- domains::git:: git_cache git_claude_diff git_diff editor_json editor_css editor_html editor_symbols string_audit json_tests sticky breadcrumb outline css_tests html_tests --test-threads=2` | 130 passed(fmt 뒤, string_audit 포함) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(remote-web 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check`, 같은 명령 app | 통과(`cargo fmt` 적용 결과 이 묶음 파일 4개만 바뀜) |

실행하지 않은 것: 필터 없는 앱 전체 테스트(메인 병합 게이트 몫), 휴지통 검사(규칙상 제외), UI crate 전체 테스트(`snippet_` 검사는 worktree에 node_modules가 없어 실패하는 기존 제약, 이 묶음은 diff-view 하네스만 바꿈), editor·syntax crate(변경 없음).

### 4.1 기대를 바꾼 기존 검사(근거)

- `실제_app_json_파일_diff_탭은_구문_강조를_그리고_내장_json_서비스_오류_toast를_띄우지_않는다`: 마지막 단언을 "가상 문서는 내장 json 서비스 대상이 아님"에서 "내장 구조(심볼) 공급 대상이고 검증 대상은 아님"으로 바꾸고, 두 가상 문서에 내장 심볼이 설치될 때까지 기다립니다. 오류 toast 없음 단언은 그대로입니다. 근거: 메인 채택 결정 6과 2절 git-42 원본 근거(monaco JSON worker가 inmemory model에 심볼을 줌). 이 검사가 원래 막던 것은 가상 문서 `InvalidIdentity` 오류 toast였고, 이제 가상 문서는 `inmemory://` URI로 계산되어 오류가 나지 않습니다.
- `실제_app_css와_html_파일_diff_탭의_가상_문서는_내장_구조_서비스_대상이_아니고_오류_toast가_없다` → 이름을 `실제_app_css와_html_파일_diff_탭의_가상_문서는_내장_심볼을_받고_오류_toast가_없다`로 바꾸고 같은 방향으로 기대를 바꿨습니다(같은 근거).
- `application-git-editor-tests.rs` `merge_conflict`: 저장소 준비를 `conflict(workspace, 이름, [base, ours, theirs])`로 빼고 기존 함수는 그것을 불러 같은 `MERGED` 단언을 합니다(새 JSON 충돌 검사와 공유, 동작 동일).

## 5. 원본과 다르게 둔 점(근거)

1. 전구 메뉴는 누름이 아니라 클릭(뗌)에서 엽니다. egui popup은 연 프레임 다음의 클릭을 닫기 클릭으로 처리해 누름에서 열면 같은 클릭의 뗌에 바로 닫힙니다(`vendor/egui-input/src/containers/popup.rs` 617-626). egui `Popup::menu`와 같은 시점입니다.
2. 전구가 이미 열린 메뉴에서 다시 눌리면 egui menu toggle처럼 닫힙니다(원본은 닫고 다시 엶).
3. 전구는 포인터가 지금 띠 위에 있을 때 보입니다. 원본은 마지막 편집기 mouse move 기준이라 편집기 밖으로 빠르게 나가면 남을 수 있는데, 이 원본 결함은 재현하지 않았습니다.
4. inline 삭제 띠는 줄바꿈 없이 원본 줄 하나가 한 행이라 hover offset은 줄 번호 차입니다(원본 `viewLineCounts` 보정 불필요).
5. 복사 실패 toast 없음: 원본 `clipboardService.writeText` 실패도 알림이 없습니다. native는 편집기 복사와 같은 platform clipboard 경로라 앱 host clipboard 포트(`Command::CopyText`)를 지나지 않습니다.
6. 편집기 사이 그림자는 선형 근사(3.2)입니다.
7. diff 편집기의 들여쓰기 sticky 모델은 언어 구성(offSide·folding marker)을 쓰지 않습니다. diff 편집기 요청이 원래 `language: None`이라 기존 diff 편집기의 다른 언어 규칙 동작과 같습니다. 원본 `IndentRangeProvider`는 언어 구성의 offSide·marker를 씁니다(Python 같은 offSide 언어와 `#region` 표시에서만 차이).
8. diff sticky 줄에는 우클릭 토글 메뉴가 없습니다(3.3).
9. LSP만 심볼을 주는 언어(TS/JS 등)의 가상 diff 문서는 breadcrumb·outline sticky가 비어 있습니다. 원본은 monaco 내장 TS worker가 inmemory model에도 심볼을 줄 수 있으나 native TS/JS 내장 공급은 허락 대기 P16입니다.

## 6. 남은 범위

- 네 행 모두 complete입니다. 실기 확인(P23)은 메인 몫입니다.
- 기능표 settings-28 비고의 "남은 것: `editorDiffShowMoves` 소비자(git-42, git-diff lane)"는 낡았지만 이 묶음 대상 행이 아니라 고치지 않았습니다(메인 병합 때 정리 권장).
- 14 문서 3.4 (f)가 요구한 `docs/acknowledge` 기록은 breadcrumb를 범위에서 빼지 않았으므로 해당 없습니다.

## 7. 수정(리뷰 반영, 2026-11-30)

리뷰 차단 항목은 없었습니다. 과대 판정 1건과 비차단 2건을 반영했습니다. 이 절이 1절 표와 6절 "네 행 모두 complete"보다 우선합니다.

### 7.1 git-42 판정을 partial로 낮춤(과대 판정 수긍)

- 리뷰 지적이 맞습니다. 메인 채택 결정 6의 범위(JSON·CSS·HTML)는 구현했지만, 원본 monaco는 내장 TS worker가 diff가 만든 inmemory model(`diff-view.tsx` 65-66 `monaco.editor.createModel`)에도 document symbol을 주므로 TS/JS diff의 숨김 막대 breadcrumb와 sticky outline이 원본에는 채워집니다. native는 가상 문서를 LSP에 보내지 않고(`VirtualKey`) TS/JS 내장 공급이 없어 비어 있습니다(5절 9번).
- 이 잔여는 허락 항목 P16(TS/JS 내장 서비스 엔진)에 해당하므로 04 문서 규칙대로 행을 partial로 두고 결정으로 올립니다. 허락 뒤에는 이번 묶음이 가상 문서로 넓힌 같은 경로(`editor_json::State::tick` → `editor_symbols.install_builtin`, `editor_symbols.model`의 LSP 우선·내장 대체 순서)에 TS/JS 공급을 붙이면 breadcrumb·sticky가 함께 채워집니다.
- 기능표 git-42 행: 상태 partial, 옛 "남은 것" 두 문장은 "당시 남은 것"으로 표시해 현재 상태와 모순되지 않게 하고 끝에 "남은 것: TS/JS 가상 diff 문서 심볼 공급(P16)"을 붙였습니다. 14 문서 3.4절에 갱신 한 줄을 더했습니다.
- git-66·67·68은 그대로 complete입니다.

### 7.2 전구 메뉴 줄 복사 index(비차단 `[diff-view]` 반영)

- `removed_band_menu`의 "Copy deleted/changed line (n)"이 원본 줄 index를 `line as usize - 1`(line = `LineRange::from_hunk_side(old_start, old_lines).start + offset`)로 구해, `old_lines > 0`이면서 `old_start == 0`인 비정상 hunk에서 debug 빌드 underflow였습니다.
- 띠가 실제로 그리는 줄 범위(`inline_zones` → `changed_lines(old_start, old_lines)`, `saturating_sub(1)`)와 같은 식으로 바꿨습니다: `changed_lines(hunk.old_start, hunk.old_lines).start + shown.offset`. 정상 hunk(`old_start >= 1`)에서는 이전 식과 같은 값이고, 비정상 hunk에서도 hover한 띠 행의 줄을 복사합니다. 항목 문구의 줄 번호(`line`)는 그대로입니다.
- 재현 검사는 만들지 않았습니다. libgit2 hunk와 ClaudeDiff 줄 diff는 `old_lines > 0`이면 `old_start >= 1`이고, 같은 비정상 hunk는 이미 다른 기존 경로(`diff-view.rs` `compare_lines`의 `lines.start as usize - 1`, 이동 Compare refine 경로)에서도 같은 가정을 쓰므로 이 메뉴만 따로 재현할 입력이 없습니다. 테스트 부채로 둡니다: 재현 조건 `Hunk { old_start: 0, old_lines: >0 }`, 남은 위험은 그런 hunk를 만드는 새 diff 공급원이 생길 때 refine 경로의 같은 underflow, 실행이 필요해지는 시점은 libgit2 밖의 diff 공급원(예: 새 줄 diff 엔진)을 추가할 때입니다.

### 7.3 문서 정리(비차단 `[docs]` 반영)

- git-42 행은 7.1대로 정리했습니다. settings-28 비고의 "남은 것: `editorDiffShowMoves` 소비자(git-42, git-diff lane)"는 이번 묶음 대상 행이 아니라(지시: 이번 묶음 ID 행만 갱신) 고치지 않았습니다. 메인 병합 때 "git-42가 소비자(2026-11-09 git-diff lane 3/3)"로 정리하길 권합니다.

### 7.4 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/misc-decisions`입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test diff-view` | 36 passed(전구 메뉴 줄 복사·빈 줄 EOL 복사 검사 포함) |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 통과(기존 경고만) |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(remote-web 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 통과 |
