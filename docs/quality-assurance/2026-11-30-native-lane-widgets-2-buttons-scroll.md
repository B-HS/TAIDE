# widgets-2 lane 묶음 buttons-scroll 검증 기록

> 작성일: 2026-11-30 · lane: widgets-2(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/widgets-2`, 브랜치 `lane/widgets-2`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-2`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.4절 68·77·84, 2.6절(공용 위젯 완료 기준) / 앞 묶음 `2026-11-30-native-lane-commands-widgets-controls-2.md` 4·5절
> 시작 시 worktree에는 앞 묶음(dialog-exit)의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다(QA `2026-11-30-native-lane-widgets-2-dialog-exit.md`).

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-84 file-group-header | complete | 행 hover 배경, 선택 가능 시 `pl-2` checkbox, 본문 `pl-1`/`pl-2`·`pr-2`, Enter·반복 아닌 Space 누름·클릭 활성화를 `APP/file-group-header.rs` `show`로 옮김. 문제 패널의 순서 보존 활성화(`ActivationInputs`)를 이 모듈로 옮겨 두 패널이 같은 구현을 씀 |
| commands-ui-68 button | partial | 충돌 배너·테마 편집기 머리·키바인딩 편집기 버튼을 `ui_button`으로 이전하고 화면별 단언 추가. `ui_button::Spec::color`(outline·ghost가 부모 `currentColor`를 물려받음) 추가. 남은 화면은 5절 |
| commands-ui-77 overlay scrollbar | partial | `ui_scroll::show_viewport` 추가, 문제 패널·검색 결과·테마 편집기 두 목록·키바인딩 편집기 행 목록·Settings 본문을 이전. 남은 화면은 5절 |

## 2. 원본 동작 근거

- 84: `src/shared/ui/file-group-header.tsx` 19~36(바깥 행 `hover:bg-explorer-item-hover … text-xs`, `onToggleSelect`면 `pl-2` + `Checkbox`; 본문 `role=button tabIndex=0 aria-expanded`, `onClick`, `onKeyDown={createActivationKeyDownHandler(onToggle)}`, `py-0.5 pr-2`, 선택 가능하면 `pl-1` 아니면 `pl-2`). `src/shared/lib/activation-key.ts`(Enter·Space keydown이 활성화, Space는 `event.repeat`면 무시, Enter 반복은 활성화). 소비자 `src/features/problems/problems-panel.tsx` 100~105(선택 없음), `src/features/search/search-results-list.tsx`(선택 있음).
- 68: `src/shared/ui/button.tsx` 7~35(outline·ghost는 글자색을 지정하지 않아 부모 색을 물려받고 hover에만 `text-accent-foreground`). 소비 화면: `src/features/editor/conflict-banner.tsx` 22~26·46~62(배너 `text-status-error`/`text-status-warning`, 디스크 보기 outline xs, 내 것 유지·닫기 ghost xs), `src/widgets/theme-editor/theme-editor.tsx` 173~197(돌아가기 ghost sm, 삭제 outline sm, 저장 default sm), `src/widgets/keybindings-editor/keybindings-editor.tsx` 242~245(키 검색 토글: 켜짐 default·꺼짐 outline, xs, `Keyboard size-3.5`), `src/features/settings/keybinding-row.tsx` 79~81(충돌 해제 ghost xs, `text-status-warning` 상속), 103~110(단일 확정 ghost xs), 137~157(변경 outline xs, 초기화·해제 ghost icon-xs + 아이콘 `size-3`). 키바인딩 필터 pill(249~266)과 capture 버튼(88~97)은 일반 `<button>`이라 대상 아님. 테마 편집기 행 버튼은 `IconButton`(`src/features/theme/*-token-row.tsx`)이라 대상 아님.
- 77: 소비 화면(`grep -rn -E "<ScrollContainer|<OverlayScrollbar" src`): problems-panel 117(vertical), search-results-list 83(vertical), theme-editor 202·268(ScrollContainer 기본 vertical), keybindings-editor 288, settings-view 177. 동작 규칙은 controls-2 QA 2절.

## 3. 구현

### 3.1 commands-ui-84 (`APP/file-group-header.rs`)

- 새 `show(ui, &mut ActivationInputs, &Row, &Colors, icons) -> AppResult<Output>`: `Row { rect, id, label, header, selection: Option<Selection { is_selected, label }> }`, `Colors`에 `hover` 추가, `Output { toggles, selections }`(이번 프레임 입력 이벤트 안의 위치). 선택 가능하면 행 왼쪽 8px에 14px checkbox(`ui_checkbox::paint`·`describe`, id = 본문 id + `select`), 본문 interact 영역은 checkbox 오른쪽부터 행 끝까지(원본 본문 div의 `pl-1` 포함), 내용 상자는 본문 왼쪽 + 4(선택 가능) 또는 8, 오른쪽 − 8. hover 배경은 포인터가 행 안에 있거나 본문이 focus일 때.
- `ActivationInputs`·`SpaceActivation`·`SpaceInputs`를 `APP/problems.rs`에서 이 모듈로 옮김(`pub(crate)`). `SpaceActivation`을 `Press | Release(&mut SpaceInputs)`로 바꿔 누름 방식이 `SpaceInputs`를 요구하지 않게 함(문제 패널의 상태·필터·닫기 버튼은 `Release(&mut spaces)`로 그대로 동작). `paint`·`describe`는 모듈 내부로 내림.
- `APP/problems.rs` `show_panel`: 그룹 행은 `file_group_header::show` 한 번 호출 후 `continue`, `output.toggles`의 순서로 `PanelAction::Collapse`를 넣어 기존 순서 정렬(`actions.sort_by_key`)을 유지. 문제 행은 기존 그림·활성화 그대로.
- `APP/search-results.rs` `show`: 시작에 `ActivationInputs::new`, 그룹 행은 `file_group_header::show`(선택 = `list.excluded`가 있을 때)로 교체, `Select`·`Toggle`을 활성화 수만큼 넣음. 쓰이지 않게 된 `GAP`·`CHECKBOX_SIZE` 삭제. 일치 행의 `activated`는 그룹 머리와 무관해 그대로 둠.

### 3.2 commands-ui-68

- `UI/ui-button.rs`: `Spec.color: Option<Color32>`와 `Spec::color(..)`. outline·ghost는 hover가 아닐 때 이 색(없으면 테마 foreground)을 글자·아이콘에 씀. default·destructive는 무시.
- `UI/conflict_banner.rs`: egui `Button`(배너 색 글자, `frame(outline)`)을 `ui_button::show`(디스크 보기 outline xs, 내 것 유지·닫기 ghost xs, `color(배너 색)`)로. `BUTTON_HEIGHT` 삭제.
- `UI/theme-editor.rs`: 머리 돌아가기 ghost sm, 저장 default sm(`enabled = 저장 중 아님 && draft 유효`), 삭제 outline sm(`enabled = 삭제 중 아님`). 쓰이지 않게 된 `Appearance.primary`·`primary_foreground`·`BUTTON_HEIGHT` 삭제.
- `UI/keybinding-editor.rs`(행 표시·활성 판정은 손대지 않음): `text_button`이 `ui_button::Spec`을 받아 같은 row-control scope·focus 준비 안에서 `ui_button::show`(충돌 해제 ghost xs + `color(warning)`, 단일 확정 ghost xs, 변경 outline xs), `icon_button`은 ghost icon-xs + 아이콘 12px, 키 검색 토글은 capture 중 default 아니면 outline xs + `Keyboard` 14px. 폭 계산 세 곳을 버튼 글꼴(medium)로. 쓰이지 않게 된 `Appearance.primary`·`primary_foreground` 삭제. pill 필터는 일반 `<button>`이라 기존 `Appearance::buttons` 그대로.
- `APP/keybinding-editor.rs`(UI 파일을 `include!`하는 검사용 호환 모듈): `font_families`·`ui_button`·`ui_scroll` import 추가.

### 3.3 commands-ui-77

- `UI/ui-scroll.rs`: `show_viewport(ui, id_salt, orientation, area, |ui, viewport| ..)` 추가(내부 `show_area`를 `show`와 공유).
- 이전(모두 vertical, id_salt는 기존 문자열·튜플 그대로라 egui 스크롤 상태 id 불변): `APP/problems.rs`(`("problems", slot, mount)`, `show_viewport`), `APP/search-results.rs`(`id`, `show_viewport`), `UI/theme-editor.rs`(`token-scroll`·`preview-scroll`), `UI/keybinding-editor.rs`(`native-keybinding-rows`, `animated(false)`·`max_height` 유지), `UI/settings-view.rs`(`settings-scroll`, `show_viewport`, `reset_scroll`의 `vertical_scroll_offset(0)` 유지).

## 4. 원본과 다르게 둔 점(근거)

1. 84 hover: 원본은 CSS hover만 배경을 칠하고 키보드 focus는 브라우저 기본 focus 표시입니다. native는 문제 패널이 쓰던 규칙(hover 또는 본문 focus일 때 배경)을 공용으로 써 검색 결과 그룹 머리도 focus 때 배경을 칠합니다(egui에는 브라우저 기본 focus 표시가 없음).
2. 84 checkbox 키: 원본 Radix Checkbox는 Enter를 막고 Space를 떼는 순간 토글하지만, 기존 native 검색 결과 checkbox처럼 Enter·Space 누름으로 토글합니다(commands-ui-70의 기존 동작, VSIX checkbox도 egui 클릭 판정으로 같음).
3. 68 키바인딩 편집기 pill 필터: 원본은 일반 `<button>`(hover 스타일 없음)이고 native는 기존 hover 채움을 유지합니다(이 lane 범위 밖, 행 표시는 followups lane).

## 5. 남은 범위

- 68(완료 기준 2.6절 (b), 화면별 원본 대조 필요):
    - `UI/settings-sections-view.rs`(egui Button 6곳)·`UI/settings-view.rs`(9곳): 원본 `src/features/settings/{font-picker, remote-section, option-picker, ai-omlx-row, remote-allowed-hosts-row, remote-password-row, lsp-server-status-list, ai-provider-token-row, language-picker, sync-section}.tsx`, `src/widgets/settings-view/{settings-view, settings-*-section, agent-cli-status-row, agent-hooks-project-row}.tsx`가 shadcn Button을 씁니다. 버튼마다 variant·size 대조와 settings 검사 단언이 남았습니다(이번 묶음 미착수).
    - `APP/preview_pdf_surface.rs`·`preview_hwp_surface.rs`(원본 ghost icon-xs + 아이콘 `size-3.5`, 비활성 조건), `APP/status-editor.rs`(원본 `preview-status.tsx` 16 outline sm): 지역 `fn button`이 고정 id(`control_id(viewport, tab, key)`)로 interact하고 focus 복귀·검사가 그 id를 씁니다. `ui_button::show`는 auto id만 받으므로 id를 받는 API(또는 rect·response를 받는 그림 API)를 더한 뒤 옮겨야 합니다.
    - `APP/terminal_surface.rs`: 메뉴 함수(`menu_item` 등)는 원본이 Radix 메뉴 항목이라 shadcn Button 대상이 없습니다(이전할 것 없음). 다만 같은 파일의 실행 실패·종료 상태 `status`의 재시작 버튼은 원본 `src/widgets/terminal-pane/terminal-session.tsx` 392·403 outline sm(글자는 `text-status-error`/`text-muted-foreground` 상속)이라 대상입니다. 기능표 비고의 범위(메뉴 함수) 밖이고 terminal 영역 색 필드·검사 fixture(`terminal_surface.rs` 8159)까지 바뀌어 남겼습니다.
    - `APP/explorer.rs` 1071(egui Button 1곳), `APP/search-panel.rs`·`APP/git-scm.rs`·`APP/git-graph.rs`의 직접 그린 버튼: 원본 대조 미착수.
- 77(소비 화면 중 남은 것, 원본 위치는 2절 grep):
    - 트랙 모양이 다른 화면: 탭 바 가로(`pane-tab-bar.tsx` 287 `trackClassName='h-[3px]'`), 마크다운 미리보기(`markdown-preview.tsx` 34·35 세로 `bottom-2.5`·가로 `right-2.5`, 두 track이 서로 비켜 감). `ui_scroll`에 track 두께·끝 여백 인자가 필요합니다.
    - both 방향: 미리보기 pdf·hwp·spreadsheet·image(`orientation='both'`).
    - vertical: 탐색기 트리(`file-tree.tsx` 413, 가상 목록이라 `show_viewport`), outline(`outline-panel.tsx` 148), presentation 미리보기 두 목록, 검색 패널 본문(`search-panel.tsx` 248), 검색 편집기(`search-editor-pane.tsx` 181), git 패널 두 곳(`git-panel.tsx` 556·680), commit graph(`commit-graph.tsx` 131), 파일 이력(`file-history-panel.tsx` 86), `UI/settings-view.rs` 1621의 내부 목록(원본 대조 미착수).
- 84: 없음.
- 메인 채택 결정 (2)(쓰이지 않는 Lucide 8종): 이번 묶음도 아이콘 enum·SVG를 바꾸지 않았습니다(삭제는 메인).

## 6. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `APP/problems.rs`, `APP/problems-tests.rs`, `APP/search-results.rs` | explorer-search | 그룹 행을 공용 `file_group_header::show`로, `ActivationInputs` 이동, 목록 scroll을 `ui_scroll::show_viewport`로, overlay 단언 1건 | 84·77 소비 화면 |
| `UI/conflict_banner.rs`, `UI/tests/conflict_banner.rs` | editor | 버튼 3종과 단언 1건 | 68 소비 화면 |
| `UI/theme-editor.rs`, `UI/theme-editor-tests.rs` | settings | 머리 버튼 3개, 두 목록 scroll, 단언 2건 | 68·77 소비 화면 |
| `UI/keybinding-editor.rs`, `APP/keybinding-editor.rs`, `APP/keybinding-editor-tests.rs` | followups(행 표시·활성 판정) | 버튼 그림·행 목록 scroll만, 검사용 호환 모듈 import, 단언 1건 | lane 지시(키바인딩 편집기는 버튼·스크롤 그림만) |
| `UI/settings-view.rs` | settings | 본문 scroll 1곳 | 77 소비 화면 |

## 7. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-2`, 앱 lib은 `--test-threads=2`.

| 명령 | 결과 |
| --- | --- |
| 앱 `--lib -- file_group_header`(84 새 검사) | 1차 4 passed, 1 failed(검사 입력이 egui가 다시 계산하는 `repeat` 순서와 달랐음: 뗀 뒤 누른 Space는 egui가 repeat=false로 바꿈) → 검사 입력을 실제 순서(누름·반복·뗌)로 고친 뒤 5 passed |
| 앱 `--lib -- problems search_results search_panel search_editor file_group_header` + 휴지통 검사 3개 `--skip` | 121 passed |
| UI `--test conflict_banner` | 2 passed |
| UI `--lib -- ui_button` | 5 passed |
| UI `--lib -- theme_editor` | 6 passed(버튼 단언 포함) |
| UI `cargo check --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`, vendor) |
| 앱 `--lib -- keybinding` | 1차 컴파일 오류(검사에서 `ui_tokens` 경로) → 수정 → 23 passed, 1 failed(키 검색 토글 클릭 직후 포인터가 남아 hover 90% 채움) → 포인터를 치운 뒤 한 프레임 더 → 24 passed |
| UI `--lib`(전체, 77 이전 뒤) | 296 passed |
| UI `--lib -- theme_editor::tests::native_theme_editor_token` | 1차 실패(같은 색의 다른 rect를 잡음) → 폭·thumb 단언으로 좁힌 뒤 1 passed |
| 앱 `--lib -- problems search_results search_panel search_editor file_group_header keybinding settings_ theme_editor string_audit` + 휴지통 `--skip`(77 이전 뒤) | 204 passed |
| 앱 `--lib -- problems_목록은`(새 overlay 단언) | 1 passed |
| UI·앱 `cargo fmt -- --check -l` | 이번 변경 파일만 차이(UI 5, 앱 3) → `cargo fmt` → `--check` 차이 없음, `git status`로 다른 파일 변경 없음 확인. `include!`되는 `APP/keybinding-editor-tests.rs`는 rustfmt가 보지 않아 새 검사 시그니처 줄을 손으로 정리 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor·`editor-code-actions.rs`·`editor-colors.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| 앱 최종 `--lib -- problems search_results search_panel search_editor file_group_header keybinding settings_ theme_editor string_audit explorer_search` + 휴지통 `--skip` | 214 passed(사용자 문구 감사 `string_audit` 포함, 새 사용자 문구 없음) |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle 실패, 이번 변경과 무관, 메인 병합 게이트), 앱 lib 필터 없는 전체(메인 병합 게이트), 앱 `--test explorer`·`--test explorer-delete`(메뉴·대화상자 모듈을 바꾸지 않음. `ui_button::Spec`에 기본값 `None`인 `color`만 더해 대화상자 footer 동작은 그대로).

실제 앱 경로: 문제 패널 `main.rs → NativeApplication → domains/editor.rs`(`self.problems.show_panel`, 5477 부근) → `file_group_header::show`·`ui_scroll::show_viewport`. 검색 결과 `search-panel.rs` 1235 `search_results::show`. 테마·키바인딩 편집기와 Settings 본문은 settings 탭·키바인딩 modal 경로(기존 `settings_`·`keybinding` App 검사가 지남). 충돌 배너는 `domains/editor.rs`의 `conflict_banner::show`.

새 검사:

- 앱: `file_group_header::tests::{선택_가능한_머리는_pl_2_뒤에_checkbox를_두고_본문을_pl_1로_시작하며_클릭이_선택만_바꾼다, 행_hover와_본문_focus에_explorer_item_hover_배경을_그린다, 본문은_enter와_반복_아닌_space_누름마다_입력_순서대로_펼침을_바꾸고_키를_소비한다}`(기존 2건은 `show` 경유로 바꿈), `problems::tests::problems_목록은_스크롤하면_오른쪽_끝에_원본_10px_overlay_track과_thumb를_그린다`, `keybinding_editor::compatibility::tests::keybinding_버튼은_원본_xs_outline_변경과_ghost_icon_xs_해제와_키검색_토글이다`.
- UI: `ui_button::tests::outline_ghost_글자는_부모_색을_물려받고_hover에_accent_foreground가_되며_default는_무시한다`, `tests/conflict_banner.rs` `선택지는_원본_xs_버튼이고_디스크_보기는_outline_나머지는_ghost이며_글자는_배너_색을_물려받는다`, `theme_editor::tests::{native_theme_editor_머리의_돌아가기와_저장은_원본_shadcn_sm_ghost와_default_버튼이다, native_theme_editor_token_목록은_스크롤하면_오른쪽_끝에_10px_overlay_track을_그린다}`.
- 검사 순서: 84 모듈 검사는 구현과 함께 쓰고 처음 실행에서 입력 순서 문제로 1건 실패한 뒤 통과했습니다. 68·77 화면 단언은 구현 직후 작성해 실패 단계 없이 통과한 것이 많습니다(키바인딩·테마 overlay는 1차 실패 후 검사 조건 수정).

## 8. 수정(widgets-2 lane 리뷰 반영, 2026-12-01)

- 판정 변경 없음: 리뷰가 84 complete, 68·77 partial(남은 목록 5절)을 그대로 인정했습니다. 메인 채택 결정 (2)의 Lucide 8종 이름은 dialog-exit QA 5절에 옮겼습니다.
- `UI/settings-view.rs` 병합 충돌 면적(리뷰 비차단): 77 이전 때 `crate::ui_scroll::show_viewport(ui, "settings-scroll", Orientation, scroll, |ui, viewport| { … })`가 인자마다 줄을 나눠 본문 약 320줄이 한 단계 깊어지고, rustfmt가 안쪽 `ui.scope(|ui| {` 본문을 포기해 들여쓰기가 어긋난 채 남았습니다. `ui_scroll::{self, Orientation}`을 import하고 `let (salt, axis) = ("settings-scroll", Orientation::Vertical);` 뒤 `ui_scroll::show_viewport(ui, salt, axis, scroll, |ui, viewport| {`를 한 줄(100자 이내)로 써서 본문이 원래 깊이로 돌아가게 했습니다. `cargo fmt` 뒤 이 파일의 diff는 기준 커밋 대비 4줄 추가·4줄 삭제(import 1, `id_salt` 제거, 호출 2줄, 닫는 줄)이고 어긋난 들여쓰기가 없습니다. id_salt 문자열과 `reset_scroll`·`_scroll` inspection 사용은 그대로입니다.
- 최종 트리 게이트(리뷰 비차단 "묶음 2 뒤 통합 검사 미실행"): dialog-exit QA 8.4절의 실행이 이 묶음 변경도 덮습니다. 최종 트리 UI `--lib` 300 passed, `--test snippet-editor` 18·`--test workbench` 47·`--test settings-code-controls` 1·`--test conflict_banner` 2 passed, 앱 broad 필터(`problems`·`search_results`·`search_editor`·`file_group_header`·`keybinding`·`settings_`·`theme_editor`·`string_audit` 포함) 330 passed + 대기를 더한 VSIX 검사 1 passed, 앱 `--test explorer` 22·`--test explorer-delete` 4 passed, UI `cargo check --all-targets`·remote-web wasm check 통과, UI·앱 `cargo fmt --check` 차이 없음.
