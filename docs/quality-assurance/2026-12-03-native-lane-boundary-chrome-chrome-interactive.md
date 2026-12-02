# boundary-chrome lane 2/2 chrome-interactive: 문서·선택을 바꾸는 텍스트 편집기 chrome의 경계 안 그리기 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · lane `lane/boundary-chrome`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-chrome`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-chrome`) · 앞 묶음: `2026-12-03-native-lane-boundary-chrome-chrome-static.md`(공용 형태 5절, 이 묶음은 그 위에 이어 작업) · 근거: 메인 채택 결정(2026-12-03 lane 지시 1~7), `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, `2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 3.3·7.1절, `2026-12-01-native-lane-boundary-2-tab-contents-b.md` 3~7절

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능, 이 묶음 전 partial).
- 이 묶음: 찾기 위젯, context menu, 본문 위 장식(문서 하이라이트·유니코드·링크 밑줄·값 바꾸기 외곽선), 색 선택기, 안내 말풍선, 링크 클릭·hover tooltip을 그 pane의 `(Region::EditorArea, pane)` 경계 안 조각으로 옮기고, 문서·선택을 바꾸는 동작을 입력 단계(키, 오른쪽 클릭, 비동기 응답)와 적용 단계(그리는 중에 알게 된 클릭의 효과 값)로 나눴습니다.
- 앞 묶음 작업자의 미커밋 변경(chrome-static)은 그대로 두고 이어서 작업했습니다.
- 이 묶음의 구현·검사는 첫 세션이 넓은 회귀 직전까지 마쳤고, 이어받은 세션이 코드·문서 조사 표를 다시 읽어 확인한 뒤 넓은 회귀와 최종 재검증(6절 마지막 표)을 실행했습니다. 이어받은 세션은 코드를 바꾸지 않았고 이 문서의 3절 한 행, 6절 재검증 표, 7절 6을 더했습니다.
- 기능표 shell-12·commands-ui-82 행과 `docs/handoff` 영역 문서는 lane 지시대로 고치지 않았습니다(세 lane 병합 뒤 메인 갱신). 8절에 판정 제안을 적습니다.

## 2. 원본 동작 근거

- `src/widgets/app-shell/project-shell.tsx` 150-160: 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. `src/shared/ui/error-boundary.tsx`: 재시도 = 새 mount(컴포넌트 지역 상태는 사라지고 store는 남음). React 경계는 render 오류만 잡고 이벤트 handler 오류는 잡지 않습니다.
- 찾기 위젯·context menu·색 선택기·안내 말풍선·링크는 Monaco 편집기 DOM 안의 content/overlay widget이라 같은 `EditorPane` 아래, 같은 편집기 영역 경계 안에 있습니다. 이 위젯들의 동작(찾기 입력 keydown·input, 오른쪽 mousedown의 caret 이동과 메뉴 열기, 메뉴 항목 click, 색 적용, 링크 click, 읽기 전용 입력 시도의 말풍선)은 DOM 이벤트 handler에서 실행되므로 render 오류와 무관하게 남고, render 오류 뒤 재시도는 이 위젯 상태(찾기 세션, 열린 메뉴, 열린 색 선택기, 말풍선)를 새 mount로 만듭니다. 문서·undo·선택은 store(모델)라 남습니다.

## 3. 조사 표: `show_document`의 그리기 호출, 경계 안과 밖

verdict QA 3.3 형식입니다. `domains/editor.rs`의 `show_document`·`show_mounted_document` 전체를 다시 읽고 만들었습니다(그리기 호출 grep: `painter(`, `label`, `ui.add`, `Area::`, `allocate_`, `new_child`, `.show(`, `on_hover`, `paint(`). "(이번)"은 이 묶음이 바꾼 행, "(앞)"은 chrome-static 묶음입니다.

| 지점 | 입력 단계(경계 밖) | 그리기 단계(경계 안) | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| (앞) fallback 중인 탭 내용 | 없음 | 탭 내용 rect 전체에 fallback(`AreaStage`) | 없음 | 경계 안 |
| view 붙이기·view 상태 복원·들여쓰기·snapshot | `attach_view`, `restore`, `configure_indentation` | | | 입력(그리기 아님) |
| (앞) 브레드크럼, 배너, Markdown toolbar·영역 | 유니코드·링크 표시 cache | 조각 `breadcrumbs`, `banners`, `markdownToolbar` | 명령·배너 동작 | 경계 안 |
| reveal·peek 탐색·문서 편집·찾기 명령 | `reveal_tokenized`(`&Ui`, 스크롤 계산만), `document_edits`, `find.execute` | | | 입력(그리기 아님) |
| (이번) 찾기 위젯 키 | `editor_find_widget::input`: keymap, Escape·Tab·Cmd+Down·Enter·Cmd+Enter·Cmd+Shift+1·Alt 옵션·기록 화살표, 일치 번호 입력의 Escape·Enter를 그 자리에서 실행(같은 frame) | | | 입력 |
| (이번) 찾기 위젯 그리기 | | 조각 `findWidget`: `editor_find_widget::paint`(`&EditorStore`), 예약 높이 `allocate_space`. 입력란 텍스트·너비·치환 표시·옵션 표시 시각·일치 번호 입력은 view 소유 상태 | 입력란 편집의 선택 이동(`apply_typing`, 찾기 조각 직후, 7절 1), 버튼 클릭 명령(`apply`, 함수 끝), focus 기록 | 경계 안 |
| 본문 | 키·IME·클립보드·명령 편집 | `show_request_bounded` 그리기 closure(접기 chevron 포함) | 뷰 상태·표시 cache·peek·popup | 경계 안(앞 lane). peek·popup은 boundary-popups |
| (앞) Markdown 미리보기, Git footer | `editor_markdown.prepare` | 조각 `markdownPreview`, `gitFooter` | 링크 명령, Git intent | 경계 안 |
| (이번) 읽기 전용 시도 말풍선 열기 | 본문 입력 단계가 돌려준 `read_only_attempt`로 `message.open`(선택 reveal 요청) | | | 입력(본문 입력의 결과) |
| (이번) context menu 열기 | `editor_context_menu::open`: 오른쪽 클릭 caret 이동(`right_click`), 키보드 요청, 메뉴 세션 시작, 본문 id 기억 | | | 입력 |
| (이번) 색 선택기 standalone 응답 | `colors.prepare`(비동기 색 계산 완료 → 선택 변경과 선택기 열기) | | | 입력(host 응답) |
| (이번) 값 바꾸기 외곽선 수명 | `value_replacements.retain` | | | 입력(그리기 아님) |
| Escape로 색 선택기·말풍선 닫기, 색 장식 cache | `colors.hide_standalone_on_escape`, `message.close_on_escape`, `colors.decorations`(본문 앞) | | | 입력(그리기 아님) |
| 링크 열기 명령·클립보드 명령 | `OpenLink` 요청의 URL 수집, 붙여넣기·서식 복사 명령 | | | 입력(그리기 아님) |
| (이번) context menu 그리기 | | 조각 `contextMenu`: `crate::editor_context_menu::paint`(`&EditorStore`), 메뉴 탐색·focus·popup 기억은 view 소유(egui 기억, mount 번호 아래 id) | 항목의 host 명령, 열림 focus·`FocusPane` | 경계 안 |
| (이번) 본문 위 장식 | | 조각 `decorations`: 문서 하이라이트·유니코드·링크 밑줄 `display.paint`, 값 바꾸기 외곽선 `rect_stroke` | 없음 | 경계 안 |
| (이번) 색 선택기 | | 조각 `colorPicker`: `colors.paint`(`&EditorStore`, 견본 클릭·hover로 열기·닫기는 선택기 상태) | `colors.apply`(색 문서 편집 한 undo 단계, 삽입 뒤 닫기) | 경계 안 |
| (이번) 안내 말풍선 | | 조각 `editorMessage`: `message.show`(`&EditorStore`, 말풍선 상태만) | 없음 | 경계 안 |
| (이번) 링크 클릭·hover | | 조각 `linkHover`: `links.input`(클릭 gesture 상태), 유니코드·링크 설명 `on_hover_ui` | `reveal_own`(선택), `editor_links::open`(URL 열기·파일 열기 명령) | 경계 안 |
| 관찰·keymap 대상·focus·변경 보고 | | | inlay·view 상태·code lens·선택 범위·IDE 선택·하이라이트·코드 동작 관찰, `keymap_targets`, `report_document_change` | 적용(그리기 아님) |
| (앞) 브레드크럼·배너·Markdown·Git 적용 | | | `apply_breadcrumbs`, 배너, Markdown 명령, `apply_git_editor` | 적용 |
| Git 충돌 비교 대화상자 | | `apply_git_editor` → `show_conflict_compare` → `ui_dialog::dialog_retained` + `show_surface`(side 편집기가 `&mut EditorStore`) | `CloseConflictCompare` | 밖(적용 단계에서 그림). `show_surface`는 boundary-diff 소유, 8절 |

결과: `show_document`에서 경계 밖에 남은 그리기는 Git 충돌 비교 대화상자 하나입니다(대화상자가 열려 있을 때만). 나머지 경계 밖 호출(`reveal_tokenized`, `new_child`, `request_keyboard`, `request_repaint`, `editor_links::open`의 `open_url`)은 그리기가 아닙니다.

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/editor-find-widget.rs`
    - `input`(입력 단계): 찾기 기록 flush, 편집기 focus 요청, 보이는 위젯이면 `refresh`와 focus 순서(`focus_order`), IME 조합 추적, keymap 경로, 키 명령(Escape 닫기, Tab 순환, Cmd+Down, Enter 다음·이전·치환, Cmd+Enter 전체 치환, Cmd+Shift+1, Alt 옵션 전환, 위·아래 기록)과 기록 화살표의 선택 이동, 일치 번호 입력의 Escape·Enter(`go_to_match`)를 실행합니다. 편집기가 focus를 다시 받을지 돌려줍니다.
    - `paint`(그리기 단계, `store: &EditorStore`): 기존 그리기 코드 그대로(키 처리 블록만 `input`으로 옮김). 버튼·숨김 옵션 버튼 클릭은 `FindClicks`, 입력란 편집(기록 대상, 질의 변경의 첫 일치 선택, 일치 번호 미리보기)은 `FindTyping`으로 `FindWidgetOutput`에 담습니다.
    - `apply_typing`: `FindTyping` 적용(찾기 기록 `record`, `navigate`, `preview_match`). `apply`: `FindClicks` 적용(숨김 옵션 버튼은 이전처럼 `?`, 보이는 위젯 버튼은 이전처럼 기록 후 실행하고 오류는 `find.error`).
    - `show`: 기존 호출자(peek 찾기 위젯, `editor-locations.rs` 1679)용으로 `input` → `paint` → `apply_typing` → `apply`를 바로 잇고, 클릭 명령이 편집기 focus를 요청하면 이전처럼 같은 출력에 반영합니다. 공용 보조 `is_collapsed`·`focus_order`·`match_index`(이전 closure 본문).
- `src/editor-context-menu-widget.rs`: `show`를 `open`(입력: 상태 읽기, focus 등록, 열기 판단, `right_click`, 세션 시작과 상태 저장, `Opening` 반환)과 `paint`(`&EditorStore`, 기존 무효 판단·popup·탐색·항목 선택)로 나누고 `show`는 둘을 잇습니다. `src/editor-context-menu.rs`의 재노출에 `Opening`, `open`, `paint`를 더했습니다.
- `src/error-boundary.rs`: 앞 묶음에서 넣은 lane 공통 두 함수 그대로(변경 없음).

### 4.2 앱(`native/taide-native-app`)

- `src/domains/editor.rs`
    - 주입 지점 상수 6개 추가: `FIND_WIDGET_PAINT_POINT`(`findWidget`), `CONTEXT_MENU_PAINT_POINT`(`contextMenu`), `DECORATIONS_PAINT_POINT`(`decorations`), `COLOR_PICKER_PAINT_POINT`(`colorPicker`), `EDITOR_MESSAGE_PAINT_POINT`(`editorMessage`), `LINK_HOVER_PAINT_POINT`(`linkHover`).
    - `show_mounted_document` 찾기 구간: `editor_find_widget::input`(경계 밖) → `catch_outside` 조각 `findWidget`(`paint`와 예약 높이) → `None`이면 입력 단계 편집이 있을 때 `report_document_change` 후 멈춤 → `apply_typing` → 버튼 클릭은 `find_clicks`로 보관.
    - 본문 뒤 구간: 앞 묶음의 Markdown·Git 조각 뒤에 입력(말풍선 열기, 메뉴 `remember_body`·`groups`·`open`, `colors.prepare`, 외곽선 수명, 링크·클립보드 명령) → 조각 하나(`catch_outside`) 안에 `contextMenu`·`decorations`·`colorPicker`·`editorMessage`·`linkHover` 지점을 차례로 둔 그리기 → `None`이면 본문 panic 경로와 같이 변경 보고 후 멈춤 → 적용(메뉴 host 명령·열림 focus, 본문 명령, 서식 입력, 색 적용, 링크 열기, 찾기 focus 기록과 버튼 명령, 그 뒤 기존 관찰·변경 보고·앞 묶음 적용). `show_request_bounded` 호출식·인자·`None` 블록은 그대로입니다.
    - `close_pane_widgets`(discard): 그 pane view의 색 선택기(`colors.discard`)와 값 바꾸기 외곽선(`value_replacements.remove`)도 지웁니다. 찾기 세션·말풍선은 이전부터 닫혔습니다.
- `src/editor-context-menu.rs`: `show`를 `remember_body` + `groups`(keymap 행을 한 번만 계산한 groups closure) + UI `open` + `paint`(항목의 `HostCommand`를 돌려줌)로 다시 구성했습니다. peek(`editor-locations.rs` 2180)는 `show`를 그대로 씁니다.
- `src/editor-colors.rs`: `show`를 `prepare`(standalone 응답), `paint`(`&EditorStore`, `Option<ColorEdit>` 반환), `apply`(문서 편집과 standalone 삽입 뒤 닫기)로 나누고 `discard(view)`를 더했습니다. 기존 내부 `apply`는 이름만 `apply_color`로 바꿨습니다.
- `src/application-tab-boundary-tests.rs`: 끝에 상수·helper·App 검사 3건만 더했습니다(기존 helper·import 무변경).

## 5. 다음 작업이 따라 할 공용 형태(앞 묶음 5절에 더함)

1. 여러 조각을 한 `catch_outside`에 담고 그 안에서 `paint_point_at`을 조각마다 두면 이름으로 각각을 겨냥할 수 있습니다(본문 뒤 overlay 조각).
2. 그리는 중 클릭이 공유 상태를 바꾸는 위젯은 `input`(키·포인터 입력과 세션 시작을 그 자리에서 실행) / `paint`(`&EditorStore`, 효과 값 반환) / `apply`로 나누고, 기존 호출자용 `show`는 세 단계를 바로 잇습니다(찾기 위젯, context menu, 색 선택기).
3. 입력 단계가 본문 출력(geometry·response)을 필요로 하면(오른쪽 클릭 열기, 읽기 전용 시도) 본문 뒤, overlay 조각 앞에 둡니다. 그 pass의 앞 조각(Markdown·Git)이 panic이면 실행되지 않습니다.

## 6. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-chrome`를 붙였습니다. 앱 lib 검사는 `--test-threads=2`이고 넓은 실행에는 휴지통 검사 3개를 `--skip`했습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --lib --features native-host,inspection`(찾기 위젯·메뉴 분리 뒤 각각) | 통과, 경고는 기존 것 |
| 앱 `cargo check --lib`(구현 직후) | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying` 등) |
| 앱 lib `찾기_위젯_그리기 context_menu_그리기 안내_말풍선_그리기`(첫 실행) | 3 중 2 통과. 실패 1은 검사 코드 문제: 메뉴 항목 Button의 AccessKit label에 단축키 글자가 붙어 `node_rect`로 찾지 못함(그린 글자 helper `text_shape_rect`로 고침) |
| 앱 lib `context_menu_그리기`(고친 뒤) | 1 통과 |
| UI `--test editor-find --test editor-context-menu --test editor-context-menu-widget` | 38 통과(16·13·9). 기존 `show` 경로(Direct) 기대값 무변경 |
| 앱 lib 넓은 필터 1차(`application::domains::editor:: context_menu_tests editor_colors editor_links error_boundary markdown breadcrumb string_audit 찾기 find peek 말풍선`) | 202 통과, 실패 0 |
| `cargo fmt -- --check`(UI) | 재노출 줄 1곳을 고친 뒤 `error-boundary.rs`의 lane 공통 두 함수(글자 그대로 넣은 것, 앞 묶음 10절 1)만 차이 |
| `cargo fmt -- --check`(앱) | 새 검사 코드 4곳을 rustfmt 결과대로 Edit로 고친 뒤 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 `tests/workbench.rs` 2248 |
| 앱 `cargo check --all-targets` | 통과, 경고는 기존 것 |
| 앱 `cargo check --lib --features inspection` | 통과 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 기존 dead code |
| `cargo build --example native-lsp-mock` | 통과 |
| UI `--lib --test editor-find --test editor-context-menu --test editor-context-menu-widget --test editor-boundary -- --skip snippet_`(숨김 분기 `input_focused` 보정 뒤 최종) | lib 319·editor-boundary 5·나머지 38 통과, 실패 0(`snippet_` 3개 제외) |
| 앱 lib 최종 lane 필터(`tab_boundary_tests editor_boundary_tests error_boundary editor_message application::domains::editor:: context_menu_tests editor_colors editor_links markdown breadcrumb string_audit 찾기 find peek 말풍선 color`) | 204 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음) |
| 앱 lib 넓은 회귀(seams 문서 352행 editor·preview 필터 + `application::error_boundary_tests application::auxiliary_window_tests`), 휴지통 검사 3개 `--skip` | 665 통과, 실패 0 |

이어받은 세션의 최종 재검증(코드 변경 없이 위 상태 그대로, 같은 날):

| 명령 | 결과 |
| --- | --- |
| 앱 `cargo check --all-targets --message-format short` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 lib 최종 lane 필터(위와 같은 필터, 휴지통 검사 3개 `--skip`) | 204 통과, 실패 0(49.7초) |
| 앱 lib 넓은 회귀(위와 같은 필터) | 665 통과, 실패 0(103.1초) |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 `tests/workbench.rs` 2248 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 기존 dead code |
| UI `--lib --test editor-find --test editor-context-menu --test editor-context-menu-widget --test editor-boundary -- --skip snippet_` | lib 319·editor-boundary 5·widget 9·context-menu 13·find 16 통과, 실패 0(`snippet_` 3개 제외) |
| `cargo fmt -- --check`(앱) | 통과 |
| `cargo fmt -- --check`(UI) | `error-boundary.rs`의 lane 공통 두 함수(글자 그대로 넣은 것)만 차이 |

실행하지 않은 것: 필터 없는 앱 전체 lib·통합 검사(메인 병합 게이트), UI workbench 전체, `snippet_` 검사(worktree에 node_modules 없음).

새 검사(앱 lib, `src/application-tab-boundary-tests.rs` 끝, 고정물 `left-occurrences.txt` = `alpha beta alpha\n`):

1. `실제_app은_찾기_위젯_그리기_panic에서_그_frame_키는_입력_단계로_적용하고_버튼_클릭은_버리며_찾기_세션을_닫고_문서를_유지한다`: `DocumentEdit::Find(Open)`으로 찾기(검색어 `alpha`, 입력란 focus)를 열고 치환 입력(`omega`)을 보이게 함. `FIND_WIDGET_PAINT_POINT` 주입과 같은 frame에 Enter 키 + "Replace All" 클릭 → 그 pane 탭 내용 전체 fallback(alert가 Replace All 자리를 덮음), 다른 pane·탐색기·상태 표시줄 유지, Enter의 다음 찾기는 입력 단계라 적용됨(선택 `0..5`), 클릭의 전체 치환은 버림(문서 그대로), 찾기 세션은 discard로 닫힘(`editor_find`에 없음). 4 frame 유지. 재시도 뒤 본문 복귀, 찾기 위젯 없음, 문서 그대로. 대조군: 다시 연 위젯의 Replace All 클릭이 적용 단계에서 `omega beta omega`로 바꿈.
2. `실제_app은_context_menu_그리기_panic에서_그_pass_메뉴_항목을_버리고_메뉴를_닫으며_재시도_뒤_같은_항목은_적용한다`: 본문 focus 뒤 Shift+F10으로 메뉴를 열고 `CONTEXT_MENU_PAINT_POINT` 주입과 같은 frame에 "Change All Occurrences" 클릭 → 전체 fallback, 메뉴 글자 없음, 4 frame 동안 popup 없음·선택 하나(`0..0`, 항목 동작 미적용), 문서 그대로. 재시도 뒤 popup 없음. 대조군: 다시 연 메뉴의 같은 항목 클릭으로 선택 두 개.
3. `실제_app은_안내_말풍선_그리기_panic을_탭_내용_전체_fallback으로_바꾸고_말풍선을_닫으며_재시도_뒤에도_다시_보이지_않는다`: `message.open`으로 읽기 전용 안내 말풍선을 띄운 뒤 `EDITOR_MESSAGE_PAINT_POINT` 주입 → 전체 fallback, 말풍선 글자 없음, `visible_text` 없음(discard가 말풍선 제거), 4 frame 유지, 문서 그대로. 재시도 뒤에도 말풍선 없음.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_document` → `show_mounted_document` → 찾기 조각·본문(`show_request_bounded`)·overlay 조각마다 `error_boundary::catch_outside((Region::EditorArea, pane))`. 셸이 그 pass 실패를 보고 `discard_editor_region` → `close_pane_widgets`. App 검사 1~3이 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 되돌리는 편집은 하지 않았습니다. 구현 전 코드에는 `findWidget`·`contextMenu`·`editorMessage` 이름의 `paint_point_at`이 없어 이름 주입이 터지지 않으므로 세 검사 모두 `assert_left_fallback`에서 실패하고, 구현 전 찾기 위젯은 클릭한 Replace All을 그리기 중에 바로 실행하므로 검사 1의 문서 단언도 실패합니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 텍스트 편집기 탭마다 `catch_outside` 두 번(찾기 조각, overlay 조각)과 작은 효과 값(`FindTyping`·`FindClicks`·`Opening`·`Option<ColorEdit>`), 찾기 위젯이 보일 때 `focus_order` 한 번(id 열몇 개)입니다. context menu의 keymap 행은 이전처럼 frame마다 한 번만 계산합니다. 문서 본문·결과 목록 복제는 없습니다. 찾기 입력란의 키 명령과 편집의 선택 이동은 본문 입력 전에 적용되어 같은 frame에 그려집니다.

## 7. 원본과 다르게 둔 점(근거)

1. 찾기 입력란 편집의 선택 이동: egui `TextEdit`은 키 이벤트를 그리기 호출 안에서 처리하므로 입력란 텍스트 변경은 그리기 단계의 view 소유 상태 변경입니다(메인 결정: 입력란 텍스트 편집 상태는 view 소유). 그 결과인 첫 일치 선택(`navigate`)·찾기 기록·일치 번호 미리보기는 `FindTyping`으로 돌려받아 찾기 조각이 끝난 직후, 본문 입력 단계 전에 적용합니다(`apply_typing`). 함수 끝 적용 단계로 미루면 입력란 타자의 선택 이동이 한 frame 늦게 그려져 완료 조건 (1)(키 입력 같은 frame 반영)을 어기기 때문입니다. 이 적용은 키보드 입력의 결과라 원본의 input handler와 같은 성격이고, 뒤 조각(본문·overlay)이 panic이어도 본문 입력 단계 편집처럼 남습니다. 찾기 조각 자체가 panic이면 적용하지 않습니다. 검토 요청: 메인 결정 1의 "그리는 중에 알게 되는 입력은 적용 단계"와 완료 조건 (1)이 egui `TextEdit`에서 동시에 지켜지지 않아 고른 절충입니다.
2. 찾기 위젯·메뉴·색 선택기·링크의 클릭 효과는 적용 단계(그 pass 끝)에 실행되므로 본문에는 다음 frame에 그려집니다(클릭 입력이 있는 frame은 egui가 바로 다음 frame을 요청). 이전에는 찾기 위젯 버튼 클릭이 같은 frame 본문에 반영됐습니다. 메인 결정 1의 결과입니다. 버튼으로 닫은 뒤 편집기 focus 복귀도 다음 frame 입력 단계에서 일어납니다.
3. 찾기 위젯 키 명령은 이제 위젯을 그리기 전에 실행됩니다. Escape로 닫으면 같은 frame에 위젯이 사라지고(이전에는 그 frame까지 그려짐), 키 명령 뒤의 일치 개수가 같은 frame에 그려집니다. 같은 frame에 입력란 타자와 Enter가 함께 오면 Enter가 먼저 실행됩니다(이전에는 타자 먼저). 일치 번호 입력의 Enter는 입력란 `TextEdit`보다 먼저 소비되어 입력란이 focus를 잃지 않습니다.
4. 오른쪽 클릭의 caret 이동·메뉴 세션 시작, 읽기 전용 시도의 말풍선 열기, standalone 색 선택기 응답은 본문 출력이 필요한 입력이라 본문 뒤, overlay 조각 앞(경계 밖)에서 실행합니다. 같은 pass의 Markdown 미리보기·Git footer 조각이 panic이면 그 frame의 오른쪽 클릭은 처리되지 않습니다(앞 묶음 7절 1과 같은 성격).
5. 재시도 뒤 새 mount 범위에 색 선택기(열린 선택기, hover 후보, 대기 중 standalone 요청)와 값 바꾸기 외곽선을 더했습니다. 원본에서 둘 다 편집기 instance의 contribution·decoration이라 remount로 사라집니다. context menu 상태·popup 기억은 본문 response id(앞 묶음의 mount 번호 아래)에서 파생하므로 자동으로 새 mount입니다.
6. 링크 클릭 gesture의 눌림 기억(`editor_links::State.pressed`)은 discard 대상에 넣지 않았습니다. 링크는 같은 링크 위 누름 뒤의 떼기에서만 열리고 누름은 항상 기억을 덮어씁니다. fallback 동안의 떼기와 재시도 버튼 클릭(떼기 frame에서 재시도)은 링크 입력에 닿지 않으므로 재시도 뒤 링크 입력이 처음 보는 포인터 사건은 누름이고, 남은 기억이 링크를 열 수 없습니다. 원본 Monaco의 gesture 상태는 편집기 instance 소유라 remount로 사라지지만 보이는 차이가 없어 코드를 늘리지 않았습니다.

## 8. 판정 제안과 남은 범위

- shell-12, commands-ui-82: 이 lane 지점 기준 partial 유지를 제안합니다. 텍스트 편집기 chrome에서 경계 밖 그리기는 Git 충돌 비교 대화상자 하나만 남았고(3절), 다른 lane 범위(peek·popup, Diff·ClaudeDiff·파일 이력 diff 본문)도 이 지점에는 없습니다.
- 남은 것(이 lane 범위): Git 충돌 비교 대화상자(`show_conflict_compare`). `show_surface`(boundary-diff 소유)가 입력·그리기·적용으로 나뉜 뒤, `apply_git_editor`에서 대화상자를 overlay 조각으로 옮기고 side 편집기 입력은 그 앞, `CloseConflictCompare`는 적용 단계에 두면 됩니다. 지금 옮기면 `&mut EditorStore`를 쓰는 `show_surface`가 `catch_unwind` 안에 들어가 메인 결정 2(금지)에 걸립니다.
- 세 lane 병합 뒤 complete 조건: boundary-popups(peek·popup 적용 단계)와 boundary-diff(`show_surface` 단계 분리)가 들어오고 위 대화상자를 옮기면 원본 경계 범위의 그리기 단계가 모두 경계 안입니다.
- 기능표 비고에 붙일 문장 제안: "2026-12-03 boundary-chrome lane 2/2(chrome-interactive): 찾기 위젯을 `input`(키 명령·기록·일치 번호 Enter/Escape를 그리기 전에 실행)·`paint`(`&EditorStore`, 클릭과 입력란 편집을 효과 값으로)·`apply_typing`(입력란 편집의 첫 일치 선택, 찾기 조각 직후)·`apply`(버튼 명령, pass 끝)로, context menu를 `open`(오른쪽 클릭 caret 이동·세션 시작)·`paint`(항목 host 명령 반환)로, 색 선택기를 `prepare`·`paint`·`apply`로 나눴습니다. 찾기 위젯과 본문 뒤 overlay(context menu, 문서 하이라이트·유니코드·링크·값 바꾸기 장식, 색 선택기, 안내 말풍선, 링크 클릭·hover)를 그 pane 경계(`catch_outside`)에 합류시킨 조각으로 그리고, panic이면 그 pass의 메뉴 명령·색 적용·링크 열기·찾기 버튼 명령을 버리며 discard가 찾기 세션·말풍선·색 선택기·값 바꾸기 외곽선을 닫습니다. 기존 호출자(peek)의 `show`는 단계를 바로 잇습니다. 검사: 실제 App 3건(찾기 위젯 panic frame의 Enter는 적용·Replace All 클릭은 버림·세션 닫힘, 메뉴 항목 클릭 버림과 재시도 뒤 대조군, 말풍선 panic). partial 유지, 남은 것: Git 충돌 비교 대화상자(`show_surface` 단계 분리 뒤 이동), peek·popup(boundary-popups), Diff·ClaudeDiff·파일 이력 diff 본문(boundary-diff). QA `2026-12-03-native-lane-boundary-chrome-chrome-interactive.md`."

## 9. 테스트 부채

1. 색 선택기 조각(`colorPicker`) panic의 실제 App 검사: CSS 색 계산과 견본 클릭 고정물이 필요해 두지 않았습니다(완료 조건은 색 선택기 또는 말풍선). 위험: panic pass의 색 적용이 남을 가능성(코드상 조각이 `Some`일 때만 `colors.apply`), discard 뒤 선택기가 다시 보일 가능성(`colors.discard`). 시점: 색 선택기를 다시 다룰 때나 병합 게이트.
2. `decorations`·`linkHover` 조각 panic의 실제 App 검사 없음. 같은 overlay 조각이고 적용은 `Some`일 때만입니다. 위험: 링크 클릭 panic pass의 URL 열기(코드상 버림). 시점: 1과 같음.
3. 찾기 입력란 타자의 선택 이동이 같은 frame 본문에 그려지는지를 직접 보는 검사 없음(7절 1). 기존 찾기 검사(UI `editor-find` 16건, 앱 `찾기`·`find` 필터)는 통과합니다. 조건: 입력란 focus 상태의 `Event::Text` 한 frame 뒤 그 frame 출력의 선택 그림. 시점: keypress→paint 실기(31-B4)나 찾기 위젯을 다시 다룰 때.
4. 포인터 오른쪽 클릭으로 연 메뉴의 panic pass: 검사 2는 키보드로 엽니다. 오른쪽 클릭 caret 이동은 입력 단계라 panic pass에도 남는 것이 의도입니다. 위험 낮음. 시점: 메뉴를 다시 다룰 때.
5. 숨김 상태 옵션 버튼(`FindClicks.options`) 클릭의 panic pass 폐기 App 검사 없음. 위험 낮음(같은 `apply`).
6. 앞 묶음 9절 1~5(Git footer·Markdown toolbar 조각 검사 등)는 그대로 남습니다.

## 10. 병합 주의

1. UI `src/editor-find-widget.rs`(이 lane 소유 위젯 모듈): `show` 본문을 `input`·`paint`·`apply_typing`·`apply`로 나눴고 `FindWidgetOutput`에 `typing`·`clicks` 필드를 더했습니다. 구조체 literal로 `FindWidgetOutput`을 만드는 곳은 이 파일뿐입니다. peek(`editor-locations.rs` 1679, boundary-popups 범위)는 `show`를 그대로 쓰므로 서명 변경이 없습니다.
2. UI `src/editor-context-menu-widget.rs`·`src/editor-context-menu.rs`(재노출 한 줄): `show` 서명 그대로, `Opening`·`open`·`paint` 추가. boundary-popups가 peek 메뉴(앱 `editor-locations.rs` 2180의 `crate::editor_context_menu::show`)를 단계로 나눌 때 같은 함수를 쓰면 됩니다.
3. 앱 `src/editor-context-menu.rs`: `show` 서명 그대로, `remember_body`·`groups`·`paint` 추가.
4. 앱 `src/editor-colors.rs`: `show` 제거(호출자는 `show_mounted_document` 하나), `prepare`·`paint`·`apply`·`discard`·`ColorEdit` 추가, 내부 `apply` → `apply_color` 이름 변경.
5. 앱 `src/domains/editor.rs`(이 lane과 boundary-popups가 함께 고침):
    - `close_pane_widgets`의 view 반복에 두 줄(`colors.discard`, `value_replacements.remove`)과 doc comment.
    - 주입 지점 상수 6개(앞 묶음 상수 뒤).
    - 찾기 구간(`editor_find_widget::show` 호출 줄을 `input` + 조각 + `apply_typing`으로 교체, `allocate_space` 줄은 조각 안으로).
    - `let git_painted = git_painted?;` 뒤부터 `inlay_consumer.observe` 앞까지 전부 교체(메뉴·장식·색 선택기·말풍선·링크·hover). boundary-popups가 이 구간의 `location_commands`·`documentation_host_commands`·`completion_host_commands` append 줄을 고치면 hunk가 겹칩니다. 순서는 메뉴 명령 → 세 append → 서식 입력 → 색 적용 → 링크 열기 → 찾기 버튼 명령입니다.
    - `show_request_bounded` 호출식·인자와 그 `None` 블록은 바꾸지 않았습니다.
6. 검사: `src/application-tab-boundary-tests.rs` 끝에 상수 7개·helper 5개(`occurrences_file`, `text_shape_rect`, `selected_ranges`, `open_find_replace`, `occurrences_ready`)·App 검사 3건만 더했습니다. 다른 lane도 이 파일 끝에 더하므로 상수 이름(`OCCURRENCES_FILE` 등)이 겹치지 않는지 병합 때 확인이 필요합니다.
