# boundary-4 lane 1/2 leftovers-verdict: 세 lane이 남긴 경계 밖 그리기를 닫고 shell-12·commands-ui-82를 최종 판정 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · lane `lane/boundary-4`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-4`, 기준 커밋 `3a105747`, 커밋하지 않음) · target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-4` · 근거: 이 lane 지시의 메인 채택 결정 1~8, `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, 직전 wave QA 5개(`2026-12-03-native-lane-boundary-popups-peek-edit-popups.md`, `-popups-completion-hover-popups.md`, `-chrome-chrome-static.md`, `-chrome-chrome-interactive.md`, `-diff-diff-paint.md`), `2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 3절·7절

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 판정은 7절입니다(complete).
- 이 묶음에서 한 일
    1. 경계 합류 타입 통합: `editor_surface.rs`의 `JoinedBoundary`(popups lane)와 `PartBoundary`(diff lane)를 `(Region, Id)` key와 조각 이름을 가진 `JoinedBoundary` 하나로 합쳤고 rejoin을 지원합니다. diff side 편집기의 그리기 뒤 조각(스크롤바 fill)이 이제 같은 key의 경계에 합류합니다(Diff·ClaudeDiff 탭은 pane key, 파일 이력 drawer는 루트 key, 충돌 비교 대화상자는 pane key).
    2. diff side 적용 단계 시점: side 편집기의 view 쓰기(포인터 선택·스크롤·접기 클릭·reveal 요청, ClaudeDiff 수정 쪽 문서의 undo 묶음 경계)를 그 side 그리기 직후가 아니라 diff의 모든 조각이 끝난 뒤에 적용합니다(diff-paint QA 6절 1 닫힘).
    3. peek 내장 편집기 주변의 찾기 위젯과 context menu를 바깥 편집기와 같은 형태(키 입력은 입력 단계, 그리기는 조각 합류, 클릭 결과는 효과 값으로 적용 단계)로 옮겼습니다.
    4. Git footer의 충돌 비교 대화상자: 문서 열기는 입력 단계, 대화상자 틀과 diff 본문의 그리기는 그 pane 경계 안이고, 그 pane key 경계가 실패하면 대화상자를 닫힘 전환 없이 내립니다(프로젝트 편집기 영역 key 실패는 해당 없음, 6절 4).
    5. 실기 유발 수단 `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea`가 텍스트 편집기 탭과 Diff·ClaudeDiff 탭에서도 한 번 panic하게 했고, `start.sh --fallback` 설명과 체크시트 R-1을 고쳤습니다.
    6. 최종 조사(3절)와 판정(7절), 기능표 두 행과 영역 문서 갱신.
- 하지 않은 것: 기능표 다른 행(editor-95는 이 lane 2/2 묶음), 상단 합계 표.

## 2. 원본 동작 근거

- `src/widgets/app-shell/project-shell.tsx` 150-160: 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. Monaco peek(zone widget) 안의 찾기 위젯·context menu, `ConflictCompareDialog`(Radix portal이지만 React 트리상 그 `EditorPane` 아래), `DiffPane`의 DiffEditor(양쪽 편집기와 스크롤바)는 모두 같은 경계 안입니다.
- `src/shared/ui/error-boundary.tsx` 32-126: 재시도 = 새 mount(지역 상태가 사라지고 store는 남음). React 경계는 render 오류만 잡고 이벤트 handler 오류는 잡지 않습니다. 그래서 키 입력의 결과는 남고, 그리는 중에 판정되는 클릭의 결과는 그 pass가 끝났을 때만 적용합니다(메인 결정 1).
- 서브트리가 unmount되면 그 안의 Radix Dialog도 닫힘 애니메이션 없이 함께 사라집니다(root-overlays-verdict QA의 `ui_dialog::unmount_undrawn` 선례와 같은 근거).

## 3. 최종 조사 표: 현재 코드 기준 그리기 호출의 경계 안과 밖

root-overlays-verdict QA 3절 형식입니다. 조사 방법: 셸 `tab_content`(`APP/domains/editor.rs` 5767행~)의 각 분기와 그 하위 함수, `APP/domains/git.rs`의 diff 진입 3곳과 `git-editor.rs`, `APP/editor-locations.rs` `render_preview`, UI `editor_surface.rs` `show_request_staged` 적용 단계, `diff-view.rs` `show_staged`를 다시 읽고 그리기 호출(`painter(`, `label`, `ui.add`, `Area::`, `allocate_`, `.show(`, `on_hover`, `paint(`, `dialog`, `drawer`)이 어느 경계(`show_instance`·`catch_outside`·`AreaStage`·`JoinedBoundary`)의 closure 안에서 실행되는지 확인했습니다. "(이번)"은 이 묶음이 바꾼 행입니다. 이 묶음이 바꾸지 않은 영역(셸 자체 렌더, 남은 `uncaught`, 셸 밖 앱 코드)은 root-overlays-verdict QA 3.1·3.2·3.4 표가 그대로 현재 코드와 같음을 같은 grep으로 확인했고, 달라진 행만 아래에 적습니다.

### 3.1 `tab_content`의 탭 종류별

| 탭 | 입력 단계(경계 밖) | 그리기 단계 | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| File·Untitled·AppFile 텍스트 편집기 본문 | 문서·undo·선택·IME, 1회성 요청 | `show_request_bounded` 그리기 closure(`EditorBoundary`) | 뷰 상태·표시 cache, 변경 보고·focus·keymap 대상 | 경계 안 |
| 텍스트 편집기 peek·popup(바깥 틀·내장 편집기·꼬리, AI 편집, 이름 바꾸기, 코드 동작, 완성, toolbar, hover·signature, 정의 링크, 스크롤바 fill, inlay tooltip) | 각 위젯의 키 처리, 정의 링크 hover 판정 | 위젯 조각(`Rejoin::paint`, key = pane) | 효과 값 | 경계 안(popups lane) |
| (이번) peek 내장 편집기 주변: 찾기 위젯 | `editor_find_widget::input`(키 명령·기록), keymap이 큐에 넣은 찾기 명령·저장 | 조각(`PREVIEW_FIND_PAINT_POINT` = `editor.peekFindWidget`): `editor_find_widget::paint`(`&EditorStore`)와 예약 높이 | 입력란 편집의 선택 이동(`apply_typing`, 조각 직후), 버튼 클릭 명령(`apply`, 모든 조각 뒤) | 경계 안 |
| (이번) peek 내장 편집기 주변: context menu | `remember_body`, `groups`, UI `open`(오른쪽 클릭 caret 이동·세션 시작) | 조각(`PREVIEW_CONTEXT_MENU_PAINT_POINT` = `editor.peekContextMenu`): 앱 `editor_context_menu::paint`(`&EditorStore`) | 항목의 host 명령(모든 조각 뒤) | 경계 안 |
| peek 미리보기 없음 문구, document highlight, 참조 테두리 | | `JoinedBoundary::join` | 관찰·기록 | 경계 안(popups lane) |
| 텍스트 편집기 chrome(브레드크럼·배너·Markdown·Git footer·찾기 위젯·context menu·장식·색 선택기·말풍선·링크) | chrome lane 표 | `catch_outside` 조각 | 각 적용 | 경계 안(chrome lane) |
| (이번) Git 충돌 비교 대화상자 | `take_fresh_in`, `open_surface`(가상 문서 open/replace·attach), side 편집기 입력 단계(`uncaught` 안) | 대화상자 틀(`dialog_retained`)을 `catch_outside(pane)`로, diff 본문 조각은 `paint_surface(Some(pane))`로 같은 key에 합류(주입 지점 `gitConflictCompare`와 diff 조각 이름) | `CloseConflictCompare`(닫힘을 돌려준 pass가 끝났을 때만), 구문 강조 줄 | 경계 안. 실패한 pass는 닫힘을 보내지 않음. 전환 없는 내림은 그 pane key 경계가 실패한 경우에 한함(프로젝트 편집기 영역 key 실패는 닫힘 전환을 그림, 10절 3) |
| Terminal, Settings, AppFile 적재 전·실패, 미리보기 전 종류, File 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패, 내용 없는 탭, SearchEditor | 각 lane 표 | `AreaStage`·`catch_outside` | 지역 출력 | 경계 안(boundary-2) |
| Diff·ClaudeDiff | cache 관찰, `open_surface`, 두 side 입력 단계, Alt+\ | 탭 자기 조각(`paint_joined`), diff 배치·두 side 그리기·(이번) side 그리기 뒤 조각(스크롤바 fill)·chrome | (이번) 두 side의 view 쓰기 → diff `Effects` → stage·되돌리기·수락·거절 intent → 구문 강조 줄. 모두 모든 조각이 끝났을 때만 | 경계 안 |

### 3.2 `uncaught` 표 갱신(root-overlays-verdict QA 3.2)

| 호출 | 바꾸는 상태 | 단계와 이유 |
| --- | --- | --- |
| git 파일 이력 drawer 안의 diff 본문 `paint_surface(Some(root))` | 두 side 편집기의 입력 단계, (이번) 모든 조각 뒤의 view 쓰기 적용, `Effects::apply`, `syntax.show_lines` | 입력·적용 단계. 그리기 조각(배치·side 그리기·(이번) side 스크롤바 fill·chrome)은 안쪽의 루트 key `catch_outside`가 잡음(diff-paint QA 6절 3) |
| (이번) 충돌 비교 대화상자 안의 diff 본문 `paint_surface(Some(pane))` | 위와 같음 | 같은 중첩. 대화상자 틀 그리기는 바깥 `catch_outside(pane)` |

### 3.3 직전 wave QA가 "남음"으로 적은 항목 대조

| 출처 | 남음으로 적은 것 | 지금(코드 위치) | 결과 |
| --- | --- | --- | --- |
| peek-edit-popups 3.2·7절 4·8절, completion-hover 11절 | peek 안 찾기 위젯(`editor_find_widget::show`, `&mut EditorStore`) | `APP/editor-locations.rs` `render_preview`: `input` → `JoinedBoundary::join`(paint) → `apply_typing` → 모든 조각 뒤 `apply` | 닫힘 |
| 같음 | peek 안 context menu(`crate::editor_context_menu::show`) | 같은 함수: `remember_body`·`groups`·`open` → `JoinedBoundary::join`(paint) → 모든 조각 뒤 명령 | 닫힘(앱 `show`는 호출자가 없어져 지움) |
| peek-edit-popups 10절 | diff side에도 경계를 넣으려면 그 stage에서 `rejoin` 구현 | 통합 `JoinedBoundary`의 `rejoin`이 자기 key를 돌려줌 | 닫힘 |
| diff-paint 3.1 넷째 행·3.3 (2)·7절 1 | side 편집기 적용 단계 안의 스크롤바 fill(병합 뒤 `PartBoundary`에 rejoin이 없어 경계 밖에서 그림) | `show_request_part` → `DeferredWrites(JoinedBoundary)` → 위젯 조각 첫머리 `paint_scrollbars`(주입 지점 `editor.scrollbars`) | 닫힘 |
| diff-paint 6절 1·9절 1·10.1 | side 적용 시점(앞 side의 view 쓰기가 뒤 조각 panic에도 남음) | side 쓰기는 `EditorOutput::pending_writes`로 돌아오고 diff가 chrome 조각 뒤 `apply_side_writes` | 닫힘(4.2) |
| diff-paint 7절 남은 지점 1, chrome-static 3절·8절, chrome-interactive 3절·8절 | Git 충돌 비교 대화상자(`show_conflict_compare` → `show_surface`) | `git-editor.rs` `show_conflict_compare`(4.4), `show_surface` 삭제 | 닫힘 |
| diff-paint 7절 남은 지점 2 | 실기 유발 수단이 텍스트 편집기·diff를 제외 | `show_mounted_document` 첫 조각과 `paint_joined`에서 `arm_manual_paint_panic` | 닫힘(4.5) |
| diff-paint 10.2·7절 2 | 이전 `ViewId`의 diff 기억(egui temp)이 쓰이지 않은 채 남음 | 변경 없음 | 그리기 아님(메모리 정리). complete를 막지 않음, 8절 부채 |
| chrome-static 7절 1·9절 4 | 본문 앞 조각 panic pass의 키 입력 미적용 | 변경 없음 | 그리기가 경계 밖에 남은 것이 아니라 입력 순서 차이. 6절 |
| popups 7절 2 | 텍스트 편집기 view 쓰기가 위젯 조각 전에 적용 | 변경 없음(메인 결정 4의 두 번 합류 형태) | 그리기 아님. 6절 |
| popups 7절 3 | peek 내장 편집기의 자기 적용 단계가 바깥 꼬리 조각보다 먼저 | 변경 없음 | 그리기 아님 |

결과: 셸의 `tab_content`가 그리는 모든 탭 종류와 그 안의 위젯, 셸 밖 UI에서 그리기 호출이 경계 밖에 남은 곳은 0입니다. 남은 경계 밖 코드는 입력 처리·tick·host 응답·적용 단계와 `uncaught` 표(3.2, root-overlays-verdict 3.2)뿐입니다. 이 0은 위 조사 방법(그리기 호출 grep과 호출 경로 대조)의 결과이고, 경계 밖에 새 그리기 호출이 생기는 것을 기계적으로 막는 검사는 없습니다. 실제 panic으로 확인한 것은 각 행의 대표 조각(5절·10절의 검사와 각 lane QA의 검사)입니다(10절 1).

## 4. 구현

### 4.1 경계 합류 타입 통합(UI `native/taide-native-ui/src/editor_surface.rs`)

- `pub struct JoinedBoundary { key: (Region, Id), point: &'static str }`(`point`는 `cfg(any(test, feature = "inspection"))`). 생성자 `JoinedBoundary::editor_area(instance)`(pane 편집기 영역 key, 중첩 편집기 그리기 끝 지점 `NESTED_PAINT_POINT`)와 crate 안 `JoinedBoundary::new(key, point)`(diff side: side salt 이름). `join`·`is_failed`·`PaintStage`(그리기 끝에 자기 `point`)·`rejoin`(자기 자신)은 두 타입의 동작을 그대로 합친 것입니다.
- `PartBoundary`는 지웠고, `show_request_part`가 `JoinedBoundary`를 받습니다. `EditorBoundary::rejoin`은 `JoinedBoundary::editor_area`를 돌려줍니다.
- 새 주입 지점 `SCROLLBAR_PAINT_POINT = "editor.scrollbars"`: 위젯 조각 첫머리에서 스크롤바 fill을 그린 직후입니다(텍스트 편집기·peek 내장 편집기·diff side 모두 같은 지점).
- 바깥에서 쓰던 필드 생성(`JoinedBoundary { instance }`)은 앱 검사 `editor-locations-tests.rs` 한 곳뿐이었고 `JoinedBoundary::editor_area(instance)`로 바꿨습니다(기대값 변화 없음).

### 4.2 diff side 적용 단계 시점

- `PaintStage::defers_view_writes`(기본 `false`)와 crate 안 `struct DeferredWrites(JoinedBoundary)`(위임 + `true`)를 더했습니다. `show_request_part`만 `DeferredWrites`로 `show_request_staged`를 부릅니다.
- `show_request_staged`의 view 쓰기 반복을 `write_view(ui, store, view, fold_regions, writes) -> Written`으로 꺼냈습니다(내용 그대로, 위젯 상태 쓰기인 `clicked_fold_line`·`immediate_reveal`만 돌려받아 호출자가 씀). 미루는 stage면 쓰기 목록을 `PendingViewWrites { view, id, fold_regions(Arc 복제), writes }`로 `EditorOutput::pending_writes`(crate 안 필드)에 담고 바로 쓰지 않습니다.
- `PendingViewWrites::apply`는 같은 `write_view`를 실행하고, 접기 클릭·reveal이 있었으면 그 편집기 `InputState`(egui temp)에 같은 값을 넣습니다. `selection()`은 그 pass가 그린(쓰기 전) 선택입니다.
- `diff-view.rs`: chrome 조각이 끝난 뒤 `apply_side_writes(ui, store, [원본, 수정])` → `effects.apply`. 어느 조각이든 끝나지 않으면 쓰기는 버려집니다(문서 본문은 입력 단계에서 이미 끝났고, 쓰기는 view 상태와 undo 묶음 경계뿐). chrome이 같은 pass에 선택을 읽는 세 곳(`reveal_selections`, `cursor_line`, `selected_changes`·`revert_items`)은 새 `side_selection(store, output, view)`로 그 side가 그린 선택을 먼저 봅니다. 그래서 같은 frame의 클릭 선택이 revert 표시·이동 강조·숨김 영역 펼침에 지금처럼 같은 frame에 반영되고, 경계 없는 `show`(쓰기를 바로 적용)와 결과가 같습니다(UI 검사 `경계_diff는_panic이_없으면_경계_없는_diff와_같은_그림과_스크롤_동기화를_낸다` 통과).
- 적용 순서는 이전과 같은 결과입니다: 이전은 원본 쓰기 → 수정 쪽 입력·그리기·쓰기 → chrome → `Effects`, 지금은 원본·수정 쪽 입력·그리기 → chrome → 원본 쓰기 → 수정 쓰기 → `Effects`. side 입력 단계는 자기 view만 쓰고, `Effects`의 `ScrollTo`·`ScrollBy`는 쓰기 뒤에 store를 읽으므로 최종 store가 같습니다.
- 표시 cache(`set_display`)는 미루지 않았습니다. view별 투영 cache이고 다음 pass가 같은 값을 다시 만들기 때문입니다(boundary 10 문서 (d) 2.7 (마) 분류).
- `show_request_staged`의 서명과 다른 호출자(텍스트 편집기 `EditorBoundary`, peek `JoinedBoundary`, `Direct`)의 동작은 그대로입니다.

### 4.3 peek 내장 편집기 주변 찾기 위젯·context menu(앱 `native/taide-native-app/src/editor-locations.rs` `render_preview`)

- 변경 보고 closure `report_change`를 찾기 위젯 앞으로 옮겼습니다(내용 그대로).
- 찾기 위젯: `editor_find_widget::input`(경계 밖) → keymap이 큐에 넣은 찾기 명령·저장 실행(이전에는 위젯을 그린 뒤 실행, 이제 입력 단계라 그리기 전) → `JoinedBoundary::join`으로 `paint`와 예약 높이, 끝에 `PREVIEW_FIND_PAINT_POINT` → `None`이면 변경 보고 뒤 종료 → `apply_typing` → 버튼 클릭(`FindClicks`)은 보관했다가 모든 조각이 끝난 뒤 `apply`.
- context menu: `remember_body`·`groups`·UI `open`(경계 밖) → `JoinedBoundary::join`으로 앱 `paint`, 끝에 `PREVIEW_CONTEXT_MENU_PAINT_POINT` → `None`이면 변경 보고 뒤 종료 → 항목의 host 명령은 모든 조각이 끝난 뒤 `self.commands`에.
- 호출자가 없어진 앱 `editor_context_menu::show`를 지웠습니다(UI crate의 `show` 두 개는 공개 API이고 UI 검사가 써서 둠).

### 4.4 Git 충돌 비교 대화상자(앱 `native/taide-native-app/src/git-editor.rs` `show_conflict_compare`)

- `take_fresh_in`과 `open_surface`(가상 문서 open/replace·attach)를 대화상자 앞(입력 단계)으로 옮겼습니다.
- 대화상자 그리기 전체(`dialog_retained`)를 그 pane key의 `catch_outside`로 감싸고 끝에 주입 지점 `CONFLICT_COMPARE_PAINT_POINT`(`gitConflictCompare`)를 두었습니다. 대화상자 안의 diff 본문은 `uncaught(paint_surface(.., Some(pane key)))`라 side 입력·적용 단계는 경계가 잡지 않고(결정 2), 그리기 조각은 안쪽 같은 key의 `catch_outside`가 먼저 잡습니다(파일 이력 drawer와 같은 중첩).
- 바깥 `catch_outside`가 `None`이거나 그 pass에 경계가 실패했으면 닫힘을 보내지 않고 `false`를 돌려줍니다.
- 전환 없는 unmount: 셸 pane leaf는 실패한 pane에 fallback만 그리고 `tab_content`를 부르지 않으므로, 앱 `show_window`의 루트 unmount 블록(`if !is_root_shown`) 바로 뒤에 `if self.git_state.editors.is_compare_unmounted(&context) { unmount_undrawn }` 한 블록을 더했습니다(공용 파일 규칙: 새 소비 시점만 한 줄 추가, 기존 줄은 그대로). 새 `git_gutter::Editors::is_compare_unmounted`는 비교 대화상자가 열린 pane 가운데 그 pane 편집기 영역 경계가 fallback인 것이 있는지 봅니다. 10절 3에서 hunk 되돌리기 확인·충돌 해결 대화상자까지 넓히고 `is_dialog_unmounted`로 이름을 바꿨습니다. 조건이 참인 기간은 실패 frame의 fallback pass와 그다음 frame입니다(실패 pass가 남긴 `shown` 기록이 그 frame의 `finish_frame`까지 남고, 다음 frame 끝에 pane 항목이 지워짐, 10절 3).
- 경계 없는 호환 함수 `domains::git::show_surface`는 호출자가 없어져 지웠습니다.

### 4.5 실기 유발 수단

- `show_mounted_document`의 첫 조각(브레드크럼) 안과 diff 탭 자기 조각(`paint_joined`) 안에서 `arm_manual_paint_panic(errorBoundary.editorArea)`를 부릅니다(`cfg(feature = "inspection")`). 무장은 그 pane key이고, 이름 없는 다음 `paint_point`(텍스트 편집기 본문 그리기 closure, diff 첫 side 편집기 그리기 closure)에서 터집니다. 무장은 프로세스당 한 번(`Once`)이라 처음 그려지는 탭 내용 하나만 fallback이 됩니다.
- `MANUAL_PAINT_PANIC_VARIABLE`의 기존 문서 주석(텍스트 편집기·diff 제외)을 실제 동작에 맞게 고쳤습니다.
- 저장소 루트 `start.sh` 도움말의 `--fallback` 설명, `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` R-1 기대 결과와 "수정 기록" 한 줄을 고쳤습니다.

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-4`를 붙였습니다(표에서는 생략). 경로 `…`는 `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-4/native`입니다. 앱 lib 검사는 `--test-threads=2`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path …/taide-native-ui/Cargo.toml --lib --features native-host,inspection`(통합 직후) | 통과, 경고는 기존 것(vendor `f32::EPSILON`, editor `fetch_update`) |
| UI `cargo test --features native-host,inspection --test diff-view` | 42 통과(기존 40 + 새 2), 실패 0 |
| 앱 `cargo check --all-targets --features inspection`(구현 직후) | 통과. 새 경고 1개(`editor-context-menu.rs` `show` 미사용)는 호출자가 없어진 함수라 지움 |
| 앱 lib `tab_boundary_tests`(첫 실행) | 28 중 27 통과. 새 충돌 비교 검사 1 실패(`phase=compare`): 해결 대화상자의 진입 전환 중에 "Compare Changes"를 눌러 비교가 열리지 않음(검사 설계 문제, 기존 git 검사처럼 대화상자가 자리 잡은 뒤 누르도록 `DIALOG_SETTLE` 동안 frame을 돌림) |
| 같은 검사 단독(고친 뒤) | 실패: panic frame 출력에 비교 대화상자 제목이 남음. 원인: 셸 pane leaf는 실패한 pane에 fallback만 그리고 `tab_content`를 부르지 않아 `show_document`에 둔 unmount가 다음 pass에서 실행되지 않음(구현 결함). `show_window`의 루트 unmount 줄로 옮김(4.4) |
| 같은 검사 단독(옮긴 뒤) | 1 통과 |
| 기존 충돌 검사 `충돌` 필터 | 14 통과(기존 git 편집기 충돌·비교 대화상자 검사 포함, 위 새 검사 실패 전 실행) |
| `cargo build --example native-lsp-mock` | 통과 |
| 앱 lib `tab_boundary_tests editor_boundary_tests error_boundary string_audit locations peek find 찾기 context_menu rename code_actions completion hover documentation definition inlay diff git_history domains::git::editor_tests 충돌 markdown breadcrumb editor_colors editor_links symbol_location css_tests html_tests` + 휴지통 검사 3개 `--skip` | 450 통과, 실패 0(78.37초, `string_audit` 포함, 새 사용자 문구 없음) |
| 앱 lib `claude auxiliary_window_tests shell_dialogs` | 30 통과, 실패 0 |
| UI `cargo test --features native-host,inspection --lib --test editor-boundary-popups --test editor-boundary --test editor-locations --test editor-find --test editor-context-menu --test editor-context-menu-widget --test editor_surface --test workbench --test editor-completion --test editor-documentation --test editor-rename --test editor-code-actions --test editor-inlay-hints --test editor-code-lenses --test diff-view -- --skip snippet_` | 711 통과, 실패 0(lib 382, diff-view 42, editor-boundary 5, editor-boundary-popups 9, editor-code-actions 13, editor-code-lenses 4, editor-completion 36, editor-context-menu-widget 9, editor-context-menu 13, editor-documentation 14, editor-find 16, editor-inlay-hints 3, editor-locations 15, editor-rename 6, editor_surface 88, workbench 56) |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2248 등) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 소스의 기존 것(UI crate 진단 없음) |
| 앱 `cargo check --all-targets --features inspection`(최종) | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, deprecated `fetch_update`, vendor) |
| `cargo fmt -- --check`(UI, 앱) | 새 코드의 줄바꿈 차이를 rustfmt 출력대로 Edit로 고친 뒤 둘 다 통과 |
| 앱 lib `tab_boundary_tests 충돌 error_boundary`(공용 파일 규칙대로 `application.rs` 변경을 기존 줄 수정에서 블록 추가로 바꾼 뒤) | 47 통과, 실패 0 |
| 비공개 항목에 새로 붙인 `///` 6곳을 지운 뒤(04-rules 1.1, 공개·`pub(crate)`만 허용): 앱 `cargo check --all-targets`, `cargo fmt -- --check`(UI, 앱) | 통과(주석만 바뀜) |

실행하지 않은 것: 필터 없는 앱 전체 lib·통합 검사(메인 병합 게이트), UI `snippet_` 검사(worktree에 node_modules 없음, 이 묶음 변경과 무관), `tests/explorer-delete.rs`(지시로 제외).

새 검사:

- UI `tests/diff-view.rs`(끝)
    1. `경계_diff의_side_편집기_스크롤바_조각_panic은_그_pass_그림을_버리고_fallback을_보이며_재시도로_다시_그린다`: 좌우·inline에서 `SCROLLBAR_PAINT_POINT` 주입 → `None`, fallback 1개, 그 pass diff 그림 없음, 재시도 뒤 다시 그림, 문서 그대로.
    2. `경계_diff의_뒤_조각_panic은_먼저_그린_원본_쪽_편집기의_그_pass_포인터_선택을_적용하지_않는다`: 대조군(주입 없음)에서 원본 쪽 글자 클릭이 같은 pass에 원본 view 선택을 옮김. 수정 쪽 그리기(`MODIFIED_PAINT_POINT`)·chrome(`CHROME_PAINT_POINT`) 주입과 같은 frame의 같은 클릭 → `None`, 원본 view 선택은 클릭 전 그대로.
- 앱 `src/application-tab-boundary-tests.rs`(끝, 실제 `eframe::App::ui` 경로)
    3. `실제_app은_peek_안_찾기_위젯과_context_menu_그리기_panic을_그_pane만_fallback으로_바꾸고_peek를_닫으며_재시도로_본문을_새로_mount한다`: 내장 SCSS 서비스의 참조 peek를 열고 미리보기 편집기에 focus. (가) Cmd+F로 peek 안 찾기 위젯을 연 뒤 `editor.peekFindWidget` 주입, (나) 다시 연 peek에서 Shift+F10으로 메뉴를 연 뒤 `editor.peekContextMenu` 주입 → 각각 왼쪽 pane만 fallback(fallback이 미리보기 자리를 덮고 오른쪽 편집기·탐색기 행·상태 표시줄 문제 토글 유지), peek 세션 닫힘, fallback 동안 popup 없음, 문서 그대로, 재시도 뒤 본문 다시 mount·peek·찾기·popup 없음.
    4. `실제_app은_충돌_비교_대화상자의_diff_본문_그리기_panic을_그_pane만_fallback으로_바꾸고_대화상자를_전환_없이_내리며_재시도로_편집기를_새로_mount한다`: 임시 저장소에서 `main`·`feature` 병합 충돌을 만들고 왼쪽 pane에 충돌 파일. lane 누름 → 해결 대화상자 → "Compare Changes" → 비교 대화상자(가상 문서 ours·theirs). diff chrome 조각(`CHROME_PAINT_POINT`, 그 pane key) 주입 → 왼쪽 pane만 fallback, 같은 frame 출력에 비교 대화상자 제목 없음(닫힘 전환 없이 내림), panic pass는 비교 문서를 바꾸지 않음, 4 frame 동안 fallback·대화상자 없음, 그 뒤 비교 상태 없음. 재시도 뒤 충돌 표시가 다시 그려지고 대화상자는 다시 열리지 않음, 디스크 파일 그대로.
    5. `실제_app은_diff_탭_side_편집기의_스크롤바_조각_panic을_그_pane만_fallback으로_바꾸고_재시도로_같은_diff를_새로_mount한다`: 작업트리 Diff 탭에 `SCROLLBAR_PAINT_POINT` 주입 → 왼쪽 pane만 fallback, 가상 문서 그대로, 4 frame 유지, 재시도 뒤 같은 diff.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → (가) `show_document` → `show_mounted_document` → `show_request_bounded` → `show_request_staged` 적용 단계 → `editor_locations::State::paint` → 앱 `render_preview` → `JoinedBoundary::join`, (나) 같은 경로의 적용 단계 `apply_git_editor` → `show_conflict_compare` → `catch_outside(pane)` → `dialog_retained` → `uncaught(paint_surface(Some(pane)))` → `diff_view::show_bounded`, (다) `show_diff_tab` → `paint_surface` → `show_bounded` → `show_side` → `show_request_part` → `DeferredWrites` → 위젯 조각. App 검사 3~5가 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 하지 않았습니다. 구현 전 코드에서는 (1) `PartBoundary`에 rejoin이 없어 diff side 위젯 조각이 어느 경계 밖에서 실행되므로(`active_boundary()`가 `None`) 스크롤바 주입이 터지지 않아 검사 1·5가 fallback 단언에서 실패하고, `SCROLLBAR_PAINT_POINT`가 없어 컴파일되지도 않습니다. (2) `show_request_staged`가 side 그리기 직후 쓰기를 적용하므로 검사 2의 선택 단언이 실패합니다. (3) peek 찾기 위젯·context menu는 `render_preview`에서 경계 없이 그려지고 이름 지점이 없어 검사 3이 실패합니다. (4) 충돌 비교 diff는 `show_surface`(경계 없음)라 chrome 조각에 주입 지점이 실행되지 않아 검사 4가 실패합니다(코드로 확인). 검사 4는 구현 중간 상태(unmount를 `show_document`에 둠)에서 실제로 실패했고 고친 뒤 통과했습니다.

성능: panic이 없을 때 더한 비용은 diff side마다 위젯 조각 `catch_unwind` 1회(이전에는 경계 없이 실행), `Arc` 복제 1회와 쓰기 목록 이동, chrome의 선택 읽기 분기, peek가 열려 있을 때 `catch_unwind` 2회(찾기 위젯·메뉴), 충돌 비교 대화상자가 열려 있을 때 1회, 프레임마다 `is_dialog_unmounted`(10절 이전 이름 `is_compare_unmounted`)의 pane 항목 순회(열린 git 대화상자가 없으면 경계 조회 없음)입니다. 문서 본문·결과 목록 복제는 없습니다. 키 입력은 지금처럼 입력 단계에서 적용되어 같은 frame에 그려집니다.

## 6. 원본과 다르게 둔 점(근거)

1. peek 찾기 위젯의 keymap 명령(찾기 명령·저장) 실행 시점: 이전에는 위젯을 그린 뒤, 이제는 그리기 전(입력 단계)입니다. 바깥 편집기의 찾기 위젯(chrome-interactive 7절 3)과 같은 순서이고, 키 입력의 결과가 그리기 panic과 상관없이 남는 원본 handler 의미와 같습니다. 같은 frame에 그 결과가 그려집니다.
2. peek 찾기 위젯의 버튼 클릭 효과와 context menu 항목 명령은 pass 끝에 실행되어 미리보기 본문에는 다음 frame에 그려집니다. 버튼으로 닫은 뒤 편집기 focus 복귀도 다음 frame 입력 단계에서 일어납니다(chrome-interactive 7절 2와 같음, 메인 결정 1).
3. peek 찾기 조각이 panic하면 그 pass는 내장 편집기 입력 전에 멈추므로 그 frame의 내장 편집기 키 입력은 적용되지 않습니다(chrome-static 7절 1과 같은 성격). 찾기 위젯 자신의 키 명령은 입력 단계라 남습니다.
4. Git pane 대화상자(10절 3 이후 비교·충돌 해결·hunk 되돌리기 확인): 대화상자가 열린 pane의 pane key 경계가 실패하면, 실패 pass 뒤 fallback pass와 그다음 frame에 그 viewport의 그리지 않은 대화상자를 모두 전환 없이 내립니다(`unmount_undrawn`은 viewport 단위). 그때 다른 대화상자가 닫힘 전환 중이었다면 그것도 바로 사라집니다. 루트 경계와 같은 API의 한계입니다. 범위의 한계: 프로젝트 편집기 영역 key `(EditorArea, slot 또는 보조 창 root instance)`가 실패하면 그 안 pane의 대화상자는 지금도 닫힘 전환(약 100ms)을 그립니다(이 lane 전부터 같고 원본은 즉시 unmount). 창 구분: `is_fallback_shown`의 상태 id가 viewport를 포함하므로 다른 창의 pane 실패는 이 창의 조건을 참으로 만들지 않습니다(이전 판의 "창을 구분하지 않음"은 틀린 서술이라 고침).
5. diff side view 쓰기의 표시 cache(`set_display`)는 미루지 않았습니다(4.2). panic pass에서는 그 view의 투영 cache 하나가 남고, fallback 동안 그 탭이 그려지지 않아 가상 view가 떼어지므로(`release_hidden`) 재시도 뒤 쓰이지 않습니다.
6. 텍스트 편집기(`EditorBoundary`)와 peek 내장 편집기(`JoinedBoundary::editor_area`)는 이전처럼 view 쓰기를 위젯 조각 전에 적용합니다(popups 7절 2, 메인 결정 4의 두 번 합류 형태). 미루기는 여러 편집기가 한 표면의 조각인 diff에만 둡니다.

## 7. 판정

- shell-12, commands-ui-82: complete.
- 근거: 3절 조사(그리기 호출 grep과 호출 경로 대조)에서 그리기 단계가 경계 밖에 남은 곳이 0이고(acknowledge 결정 5), 원본 경계 8곳의 그리기 경로는 모두 구현되어 실제 App 경로에 있습니다. 자동 panic 검사는 각 경로의 대표 조각을 덮습니다(이 lane 5절·10절, 직전 wave lane QA). 남은 경계 밖 코드는 입력 처리·tick·host 응답·적용 단계이고 이는 경계 대상이 아닙니다(acknowledge 결정 6).
- 근거의 한계(10절 1): 0은 조사 결과이지 기계적으로 강제되는 불변식이 아닙니다. 실기 유발 수단의 텍스트 편집기·diff 무장은 컴파일만 확인했고(8절 3), ClaudeDiff 수정 쪽 undo 묶음 경계는 직접 단언이 없습니다(8절 1). 충돌 비교 대화상자 틀 조각은 10절에서 App 검사를 더해 확인으로 바꿨습니다. 이 한계는 구현이 빠진 곳이 아니라 검사 범위라 판정을 바꾸지 않습니다.
- 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트(R절, 31-B4) 항목입니다.
- 남은 범위: 이 두 행의 구현 범위에는 없습니다. 메인 병합 게이트의 필터 없는 앱 전체 검사·UI `snippet_` 검사와 8절 테스트 부채가 남습니다. 기능표 갱신은 이 두 행만 했고 상단 합계 표는 건드리지 않았습니다(합계 재계산은 메인, `bun docs/utils/2026-11-30-native-matrix-count.ts --areas`).

## 8. 테스트 부채

1. ClaudeDiff 수정 쪽의 undo 묶음 경계(4.2의 `break_undo_group`) 직접 단언: UI 검사는 같은 `ViewWrite::Pointer` 쓰기 중 선택이 남지 않음을 확인합니다. 조건: ClaudeDiff 수정 쪽 클릭과 같은 pass의 chrome panic 뒤 재시도, 입력 두 번이 undo 한 번에 묶이는지. 위험: 낮음(같은 쓰기 묶음). 시점: ClaudeDiff undo를 다시 다룰 때.
2. (닫힘, 10절 2) 충돌 비교 대화상자 틀 조각(`gitConflictCompare`) panic의 App 검사: 10절에서 App 검사를 더했습니다.
3. 실기 유발 수단의 텍스트 편집기·diff 무장(4.5): `inspection` 전용 환경 변수 경로라 자동 검사가 없습니다(기존 무장 지점들과 같음). `cargo check --features inspection`으로 컴파일만 확인했습니다. 시점: 체크시트 R-1 실기.
4. 이전 `ViewId`의 diff 기억(egui temp)이 재시도마다 하나씩 남음(diff-paint 10.2): 그리기가 아니고 보이는 동작은 새 mount입니다. 시점: `remount_tab_content`를 다시 다룰 때.
5. 직전 wave QA의 테스트 부채(각 문서 9절)는 그대로입니다.

## 9. 병합 주의

| 파일 | 바뀐 것 |
| --- | --- |
| UI `src/editor_surface.rs` | `PaintStage::defers_view_writes`, `JoinedBoundary` 통합(필드 비공개, 생성자 `editor_area`·`new`), `PartBoundary` 삭제, `DeferredWrites`, `PendingViewWrites`, `Written`·`write_view`(쓰기 반복을 꺼냄), `SCROLLBAR_PAINT_POINT`, `EditorOutput::pending_writes`, `show_request_part` 인자 타입 |
| UI `src/diff-view.rs` | import, `show_side`의 경계 생성, `side_selection`·`apply_side_writes`, 선택을 읽는 세 함수의 인자, 두 branch 끝의 쓰기 적용 |
| UI `tests/diff-view.rs` | 끝에 검사 2건 |
| 앱 `src/editor-locations.rs` | 주입 지점 상수 2개, `render_preview`의 찾기 위젯·context menu 구간 |
| 앱 `src/editor-locations-tests.rs` | `JoinedBoundary::editor_area` 생성 한 줄 |
| 앱 `src/editor-context-menu.rs` | 호출자가 없어진 `show` 삭제 |
| 앱 `src/git-editor.rs` | import, 상수 1개, `show_conflict_compare`(문서 주석은 원래 두 줄로 되돌림, 10절 4) |
| 앱 `src/domains/git.rs` | `show_surface` 삭제, `paint_joined`의 실기 무장, 검사용 `#[cfg(test)]` 재노출 `CONFLICT_COMPARE_PAINT_POINT`(10절) |
| 앱 `src/domains/editor.rs` | 실기 무장 한 줄, 문서 주석 한 줄 |
| 앱 `src/git-gutter.rs` | `Editors::is_dialog_unmounted`(10절에서 이름과 조건을 넓힘) |
| 앱 `src/application.rs`(공용 파일) | `show_window`의 루트 unmount 블록 바로 뒤에 git pane 대화상자 unmount 블록 하나 추가(기존 줄 변경 없음) |
| 앱 `src/application-tab-boundary-tests.rs` | 끝에 상수·helper·App 검사 3건, 10절의 helper 2개(`open_conflict_resolve`, `assert_conflict_compare_panic`, 검사 4를 이 helper로 옮김)와 App 검사 2건 |
| UI `tests/editor-boundary-popups.rs` | 10절의 import 1개와 검사 1건(끝) |
| `start.sh`, 체크시트 R-1·수정 기록 | 4.5 |

## 10. 수정(boundary-4 lane 리뷰 반영, 2026-12-03)

리뷰 결과: 차단 0건, 과대 판정 2건(이 묶음), 비차단 중 이 묶음 몫 6건. 판정(complete)은 유지합니다. 근거는 아래 보강과 범위 서술 정정입니다.

### 10.1 과대 판정 1: 7절의 "모든 그리기가 자동 검사로 확인"

- 실제 코드로 확인: 8절이 인정한 셋(대화상자 틀 조각 App 검사 없음, 실기 무장 컴파일만, ClaudeDiff undo 묶음 단언 없음)은 맞습니다. 3절의 0도 grep과 경로 대조 결과입니다.
- 근거 보강: 대화상자 틀 조각 `gitConflictCompare`의 실제 App 검사를 더했습니다(10.2 검사 1). 이제 충돌 비교 대화상자는 틀 조각과 diff 본문 조각을 모두 실제 panic으로 확인합니다.
- 서술 정정: 3절 결과 문단, 7절 근거를 "구현 + 실제 App 경로 + 대표 조각의 자동 검사"로 고치고 한계(기계적 불변식 아님, 실기 무장 컴파일만, ClaudeDiff undo 단언 없음)를 7절에 적었습니다. 남은 두 항목은 8절 1·3 부채 그대로입니다.

### 10.2 과대 판정 2: 3.1·6절 4의 "전환 없이 내림" 범위, 비차단 [완성도]

- 실제 코드로 확인: 이전 `is_compare_unmounted`는 비교 대화상자가 열린 pane의 pane key `(EditorArea, Id::new(pane))` fallback만 봤습니다. 그래서 (가) 같은 pane의 충돌 해결 대화상자·hunk 되돌리기 확인은 pane 실패 뒤 닫힘 전환(약 100ms)을 그렸고, (나) 프로젝트 편집기 영역 key 실패는 어느 대화상자도 덮지 않았습니다. 원본은 둘 다 서브트리와 함께 즉시 unmount됩니다. 리뷰가 맞습니다.
- 실패 검사 먼저: 새 App 검사 2(충돌 해결 대화상자를 연 뒤 Git footer 조각 panic)를 고치기 전 코드로 실행 → 1 실패(`해결 대화상자는 그 pane과 함께 전환 없이 내려갑니다`, panic frame 출력에 대화상자 제목이 남음). 같은 실행에서 검사 1과 기존 검사 4는 통과.
- 근본 수정 (가): `git_gutter::Editors::is_dialog_unmounted`(이전 `is_compare_unmounted`)가 `pending_hunk`·`conflicts.pending`·`conflicts.compare` 가운데 하나라도 열린 pane을 봅니다. 세 대화상자 모두 `paint_git_editor`·`show_conflict_compare`가 그 pane 경계 안에서 그리고 상태는 pane 항목(`Editors.panes`)에 있어, fallback 동안 그려지지 않다가 다음 frame `finish_frame`에 함께 지워집니다(원본 `EditorPane` 훅 지역 상태와 같음). `application.rs`의 추가 블록은 이름만 바뀌었습니다. App 검사는 충돌 해결(검사 2)과 비교(검사 1, 기존 검사 4)를 덮고, hunk 되돌리기 확인은 같은 조건식의 다른 필드라 따로 검사하지 않았습니다(위험 낮음, 시점: hunk 되돌리기를 다시 다룰 때).
- (나)는 고치지 않았습니다: 영역 key의 instance는 셸이 slot(메인) 또는 보조 창 root instance로 정하고 앱 `Editors`는 pane이 어느 영역에 속하는지 모릅니다. 셸에 새 surfaces 호출이나 key 노출 API를 더해야 하고 이 lane 전부터 같은 동작이며 보이는 차이는 약 100ms 전환입니다. 6절 4에 한계로 적었습니다.
- 정정: 6절 4의 "창을 구분하지 않음"은 틀렸습니다. `is_fallback_shown`의 상태 id에 viewport가 들어가므로 다른 창 pane의 실패는 이 창 조건을 참으로 만들지 않습니다. 또 "조건은 실패 frame의 한 pass뿐"도 틀렸습니다. 실패 pass가 남긴 `shown` 기록 때문에 그다음 frame까지 참입니다(검사 2가 그 뒤 pane 항목 제거를 단언). 4.4·6절 4를 고쳤습니다.

### 10.3 비차단 항목

1. [규칙] `git-editor.rs` 비공개 `show_conflict_compare`의 `///`에 덧붙인 4줄: 맞습니다. 덧붙인 줄을 지우고 이 lane 전의 두 줄로 되돌렸습니다(기존 주석은 범위 밖이라 유지, 04-rules 1.1).
2. [테스트 범위] `SCROLLBAR_PAINT_POINT`가 diff side에서만 검사됨: UI 검사 3을 더해 텍스트 편집기 본문 위젯 조각의 같은 지점을 확인했습니다. peek 내장 편집기의 같은 지점은 바깥 편집기 위젯 조각 안에서 바깥 스크롤바 지점 뒤에 실행되어 같은 이름 주입이 바깥에서 먼저 터지므로 따로 겨냥할 수 없습니다. 경로는 `NESTED_PAINT_POINT` 검사(popups lane)가 덮습니다.
3. [테스트 방식] `DIALOG_SETTLE` 500ms 실시간 spin: 기존 git 대화상자 검사와 같은 방식이라 그대로 둡니다. 새 helper `open_conflict_resolve`가 세 검사에서 같은 대기를 씁니다. 부하가 큰 CI에서 시간 의존인 점은 남은 위험입니다(대기는 상한이 아니라 하한이라 부하는 실패보다 지연으로 나타남).
4. [충돌 위험] 공용 파일 규칙: 이 묶음의 `application.rs` 변경은 추가 블록 하나이고 이번 수정은 그 블록 안 이름만 바꿨습니다. `domains/git.rs`의 재노출 한 줄은 git 영역 파일의 기존 재노출 바로 옆 추가입니다.
5. [원본 대조 확인] 충돌 비교 대화상자 열림 상태가 `EditorPane` 훅 지역 상태라 remount 뒤 다시 열리지 않는 것: 리뷰가 원본과 일치함을 확인했습니다. 새 검사 2도 해결 대화상자에 대해 같은 결과(재시도 뒤 다시 열리지 않음)를 단언합니다.

### 10.4 새 검사

- 앱 `src/application-tab-boundary-tests.rs`(끝, 실제 `eframe::App::ui` 경로). 기존 검사 4는 같은 단언을 helper `assert_conflict_compare_panic(name, point)`로 옮겼고 기대값은 그대로입니다.
    1. `실제_app은_충돌_비교_대화상자_틀_그리기_panic을_그_pane만_fallback으로_바꾸고_대화상자를_전환_없이_내리며_재시도로_편집기를_새로_mount한다`: `CONFLICT_COMPARE_PAINT_POINT`(`gitConflictCompare`, `domains::git`의 `#[cfg(test)]` 재노출) 주입 → 왼쪽 pane만 fallback, 같은 frame에 비교 대화상자 제목 없음, panic pass는 비교 문서를 바꾸지 않음, 4 frame 유지 뒤 비교 상태 없음, 재시도 뒤 다시 열리지 않음, 디스크 그대로.
    2. `실제_app은_충돌_해결_대화상자가_열린_pane의_git_footer_그리기_panic에서_대화상자를_전환_없이_내리고_재시도_뒤_다시_열지_않는다`: 해결 대화상자를 연 뒤 `GIT_FOOTER_PAINT_POINT` 주입 → 왼쪽 pane만 fallback, 같은 frame에 해결 대화상자 제목 없음, 4 frame 유지 뒤 그 pane의 git 항목 없음, 재시도 뒤 충돌 표시는 다시 그려지고 대화상자는 없음, 디스크 그대로.
- UI `tests/editor-boundary-popups.rs`(끝)
    3. `편집기_본문의_스크롤바_조각_panic은_경계를_fallback으로_바꾸고_재시도로_본문을_다시_그린다`: 텍스트 편집기(`EditorBoundary`) 위젯 조각의 `SCROLLBAR_PAINT_POINT` 주입 → 그 frame fallback, 문서·revision 그대로, 재시도 뒤 새 mount와 undo 없음(공용 `panic_and_retry`).

### 10.5 검증(최종 코드)

명령 공통 인자는 5절과 같습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test editor-boundary-popups` | 10 통과(기존 9 + 새 1) |
| 앱 lib `tab_boundary_tests::실제_app은_충돌`(수정 전 코드) | 3 중 2 통과, 새 검사 2 실패(위 10.2) |
| 앱 lib `tab_boundary_tests::실제_app은_충돌 editor_message_tests::실제_app의_peek`(수정 뒤) | 5 통과(충돌 3, message-bubble 묶음 peek 2) |
| 앱 `cargo fmt -- --check`, UI `cargo fmt -- --check` | 둘 다 통과 |
| 앱 `cargo check --all-targets --features inspection` | 통과, 경고는 기존 것(`is_applying`, `zen.rs` 543, `fetch_update`, vendor) |
| 앱 lib 넓은 묶음(message-bubble QA 5절의 410건·36건 필터 + `auxiliary_window_tests shell_dialogs`, 휴지통 검사 3개 `--skip`) | 454 통과, 실패 0(87.81초) |
| 앱 lib `markdown breadcrumb code_actions`(5절 450건 필터 가운데 위 묶음에 없던 것, 같은 `--skip`) | 75 통과, 실패 0(7.70초). 위 454건과 합쳐 5절 450·30건 실행의 필터를 최종 코드로 모두 다시 덮습니다 |

UI 크레이트 src·taide-model은 이번 수정에서 바뀌지 않아 remote-web wasm 검사와 UI 735건 묶음은 다시 실행하지 않았습니다(5절과 message-bubble QA 5절 결과 재사용). 실행하지 않은 것은 5절과 같습니다(필터 없는 앱 전체 lib·통합 검사, UI `snippet_`, `tests/explorer-delete.rs`).
