# native lane fix-desktop-6 2/2 cursor: 편집기·터미널 영역별 마우스 커서 (user-7)

> 작성일: 2026-12-14 · lane `fix-desktop-6`(브랜치 `lane/fix-desktop-6`) · 사용자 보고 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 4절 · 버그 기록 `docs/bug/2026-12-14-native-editor-text-cursor.md`

## 1. 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| user-7 | fixed(편집기 글자 영역·접기·sticky·터미널), 위젯 안쪽 일부는 후보로 남김(6절) | UI `src/editor_surface.rs`, `src/editor-pointer.rs`, `src/editor-sticky-scroll.rs`, 앱 `src/terminal_surface.rs` | UI `tests/editor-mouse-cursor.rs` 6개, `tests/editor-sticky-scroll.rs` 1개, `tests/editor-drag-drop.rs` 기존 2개(1개 기대값 정정), 앱 실제 App `editor_drag_drop_tests::실제_app의_파일_편집기_글자_위는_i자이고_줄_번호와_말풍선_위는_화살표다`, `terminal_agent_tests::실제_app_터미널_글자_영역은_i자이고_마우스_보고_프로그램이_켜지면_화살표다`, 앱 lib `terminal_surface::tests::pointer_cursor는_…` |

증상: 편집기 글자 위에서 마우스 커서가 I자가 아니라 화살표였습니다. 원인은 native UI·앱 crate 어디에도 `CursorIcon::Text`를 내는 곳이 없었던 것입니다(편집기 표면은 `ui.interact`로 직접 그려 egui `TextEdit`의 I자 설정을 거치지 않음). 같은 원인이 터미널 표면에도 있었습니다.

## 2. 원본 근거

원본 편집기는 Monaco(`node_modules/monaco-editor/esm`), 터미널은 xterm(`node_modules/@xterm/xterm`)입니다. TAIDE는 Monaco 생성 옵션(`src/features/editor/code-editor.tsx` 180-200)에서 `mouseStyle`을 넘기지 않아 기본값 `text`(`editorOptions.js` 3249)이고 `glyphMargin: false`입니다. TAIDE CSS(`src/shared/styles/global.css`)에는 `.monaco-editor`·`.view-lines`·`.xterm`의 `cursor`를 바꾸는 규칙이 없고, `body { user-select: none }`(318)이라 `cursor: auto`인 글자는 화살표로 보입니다(선택할 수 없는 글자). TAIDE가 더한 커서 규칙은 `global.css` 424-428 `.taide-conflict-gutter-action, .taide-diff-gutter-stage { cursor: pointer }` 하나입니다.

### 2.1 영역별 커서 표(원본 대 native)

| 영역 | 원본 커서와 근거 | native 수정 전 | native 수정 뒤 | 검사 |
| --- | --- | --- | --- | --- |
| 글자 영역(view-lines) | I자. `viewLines.js` 94 `view-lines monaco-mouse-cursor-text`, `mouseCursor.css` 6-8 `cursor: text` | 화살표 | I자 | UI `글자_영역과_줄끝_뒤와_마지막_줄_아래는_i자이고_줄_번호는_화살표다`, App `실제_app의_파일_편집기_글자_위는_…` |
| 줄 끝 뒤 빈 칸, 마지막 줄 아래 | I자. view-lines 크기 = scrollWidth × min(scrollHeight, 1e6)(`viewLines.js` 481-482), scrollHeight는 viewport 이상 | 화살표 | I자 | 같은 UI 검사 |
| 읽기 전용 편집기 | I자(`readOnly`는 커서 클래스를 바꾸지 않음) | 화살표 | I자 | 같은 UI 검사(`read_only=true`) |
| diff 편집기 양쪽 | I자(양쪽 모두 code editor, inline 삭제 줄 zone도 `diffEditorViewZones.js` 178 `monaco-mouse-cursor-text`) | 화살표 | I자(diff side도 같은 `NativeEditor` 경로) | UI 공통 경로(diff 전용 검사는 7절 부채) |
| 줄 사이 view zone(filler, inline 미리보기, 코드 렌즈 빈 칸) | I자. `view.js` 178-179에서 view-zones 뒤에 view-lines를 붙여 view-lines가 zone 위를 덮음 | 화살표 | I자 | UI `줄_사이_view_zone은_글자_층이_덮어_i자이고_거터는_화살표다` |
| 문제 peek·참조 peek 영역(ZoneWidget) | 위젯 본체가 overlay widget으로 zone을 덮음 → 화살표 | 화살표 | 화살표(`layout.zone()` 제외) | 코드 경로 확인(전용 검사는 7절 부채) |
| 줄 번호 | 화살표. `lineNumbers.css` 14 `cursor: default` | 화살표 | 화살표 | UI·App 같은 검사 |
| glyph margin | 없음(`glyphMargin: false`) | — | — | — |
| 접기 조절(접기 머리 줄) | 손가락. `folding.css` 6-9 `.margin-view-overlays .codicon-folding-*` | 화살표 | 손가락(접기 머리 줄의 접기 칸만) | UI `접기_머리의_접기_칸과_접힌_자리표시는_손가락이고_…` |
| 접힌 자리표시 `⋯` | 손가락. `folding.css` 35-39 `.inline-folded:after` | I자 아님(화살표) | 손가락 | 같은 UI 검사 |
| 접기 머리가 아닌 줄의 접기 칸 | 화살표(장식 없음) | 화살표 | 화살표 | 같은 UI 검사 |
| minimap·slider | 화살표(canvas, cursor 규칙 없음) | 화살표 | 화살표 | UI `필요한_스크롤바_띠와_minimap과_overview_띠는_화살표다` |
| 세로·가로 스크롤바(필요할 때) | 화살표. 필요 없으면 `.invisible { pointer-events: none }`(`scrollbars.css` 22-25)라 아래 글자 영역 I자 | 화살표 | 필요할 때 화살표, 필요 없으면 I자 | 같은 UI 검사와 `right_edge` 단언 |
| overview ruler | 화살표 | 화살표 | 화살표 | 같은 UI 검사 |
| 스크롤바 화살표 버튼 | 손가락(`scrollbars.css` 7-8), 단 Monaco 기본 `arrowSize`로 화살표 버튼 없음 | — | — | — |
| sticky scroll 줄 내용 | 손가락. `stickyScroll.css` 70-73 `.sticky-line-content:hover` | 화살표 | 손가락 | UI `고정_줄_내용_위는_손가락이고_고정_줄_번호는_화살표이며_아래_본문은_i자다` |
| sticky scroll 줄 번호 | 화살표 | 화살표 | 화살표 | 같은 UI 검사 |
| 링크(Cmd/Ctrl 누른 채) | 손가락. `links.css` 11-12 `.detected-link-active` | 손가락(앱 `editor-links.rs` 184) | 손가락(편집기 I자 뒤에 그려 덮음) | 기존 App `unicode_links_tests::실제_app_링크는_…` |
| 정의로 이동 링크(Cmd hover) | 손가락. `goToDefinitionAtPosition.css` 6-8 | 손가락(`editor-definition-link.rs` 315) | 손가락(그리기 단계 뒤) | 기존 검사, 순서 확인 3절 |
| 코드 렌즈 명령 | 손가락. `codelensWidget.css` 34-35 `a:hover` | 손가락(`editor-code-lenses.rs` 383) | 손가락(명령 사각형은 I자 제외) | 코드 경로 확인 |
| 선택 끌어 옮기기 중 | 화살표·복사. `dnd.css` 21-31, `dnd.js` 끌기 `default`/`copy` | 화살표·복사 | 화살표·복사(유지) | 기존 UI·App drag-drop 검사 |
| 끌어 옮기기 놓은 뒤 | I자. `dnd.js` `_onEditorMouseDrop`·`_onEditorMouseUp` `mouseStyle: 'text'` | 화살표 | I자 | UI `선택_안을_눌러_끌면_…`(기대값 정정, 4절) |
| 끌어 옮기기 중 blur | 화살표 유지. `dnd.js` 43-48 `onEditorBlur`는 mouseStyle을 되돌리지 않음 | 화살표 | 화살표(새 `has_grabbed_text`) | UI `끌기_중_blur는_…`(기존 단언 유지) |
| 글자를 눌러 끄는 동안(편집기 밖·줄 번호 위 포함) | I자. `mouseHandler.js` 335·355 `startMonitoring(viewLinesDomNode)` → `globalPointerMoveMonitor.js` 43 `setPointerCapture`로 view-lines가 포인터를 잡음 | 화살표 | I자 | UI `글자를_눌러_끄는_동안_편집기_밖과_줄_번호_위에서도_i자를_유지하고_놓으면_되돌린다` |
| 같은 층 겹침 위젯(찾기 위젯·말풍선·peek) | 위젯 커서(배경은 화살표) | 화살표 | 화살표(`overlay_widgets` 제외) | UI `다른_층과_같은_층_위젯이_글자를_덮으면_i자를_내지_않는다`, App 말풍선 단언 |
| 다른 층 겹침 위젯(완성 목록·hover·AI 인라인 편집·signature) | 위젯 커서 | 화살표 | 위젯 커서(편집기는 I자를 내지 않음, `layer_id_at` 제외) | 같은 UI 검사(Foreground Area) |
| 찾기·바꾸기 입력칸, 이름 바꾸기 입력, AI 인라인 편집 입력 | I자(입력 요소는 편집 가능한 글자) | I자(egui `TextEdit`, 벤더 `text_edit/builder.rs` 823-825) | I자(유지) | egui 기본 동작 |

### 2.2 터미널(xterm)

| 영역 | 원본 커서와 근거 | native 수정 전 | native 수정 뒤 | 검사 |
| --- | --- | --- | --- | --- |
| 글자 영역 | I자. `xterm.css` 38-39 `.xterm { cursor: text }` | 화살표 | I자 | App `실제_app_터미널_글자_영역은_i자이고_마우스_보고_프로그램이_켜지면_화살표다`, lib `pointer_cursor는_…` |
| 마우스 보고 프로그램이 켜진 동안 | 화살표. `xterm.css` 124-126 `.enable-mouse-events`, `CoreBrowserTerminal.ts` 733-737 | 화살표 | 화살표 | 같은 App·lib 검사 |
| 초점 + Option(Alt) | 십자. `xterm.css` 134-136 `.column-select.focus`, `SelectionService.ts` 591-592(TAIDE는 `macOptionClickForcesSelection` 미지정 = false, `terminal-view.tsx` 271 부근) | 화살표 | 십자 | lib `pointer_cursor는_…` |
| 스크롤바(필요할 때) | 화살표. `xterm.css` 226-228 | 화살표 | 화살표 | lib `pointer_cursor는_…` |
| 링크 hover | 손가락. `xterm.css` 129-131 `.xterm-cursor-pointer` | 손가락(`terminal_surface.rs` `show_external_link`) | 손가락(I자 뒤에 그려 덮음) | 기존 터미널 링크 검사 |

### 2.3 그 밖의 텍스트 표면 판정

| 표면 | 원본 | native | 판정 |
| --- | --- | --- | --- |
| markdown 미리보기 글자 | 화살표. `markdown-preview.tsx` 5-20에 `select-text`가 없고 body `user-select: none`, 링크만 UA 손가락 | 선택 가능 label(`editor-markup-preview.rs` 1117 등)이라 egui가 I자(벤더 `label_text_selection.rs` 219·541) | 반대 방향 차이. 선택 가능 여부 자체가 원본과 달라 커서만 고칠 수 없음 → 후보(6절) |
| hover·완성 세부 문서 글자 | Monaco hover는 글자 선택 가능 → I자 | 선택 가능 label → I자 | 같음 |

## 3. egui 커서 결정 순서와 겹침 위젯

- 벤더 egui `context.rs` 1884-1885: `set_cursor_icon`은 `output.cursor_icon`을 덮어씁니다. 한 패스에서 마지막 호출이 이깁니다. `context.rs` 2931에서 패스 끝에 output을 통째로 가져가므로 다음 패스는 기본값에서 시작합니다.
- `response.rs` 762-776: `on_hover_cursor`는 `hovered()`일 때만 씁니다. `hit_test.rs` 147-170: 다른 층의 위젯이 덮으면 아래 층 위젯은 hover에서 빠지지만, 같은 층의 hover 전용 위젯은 아래 위젯의 click·drag hit를 막지 않습니다.
- 그래서 편집기는 (1) `response.hovered()`일 때만, (2) 포인터 아래 층이 편집기 층과 다르면(`layer_id_at`) 내지 않고, (3) 같은 층 겹침 위젯은 호출자가 넘기는 `EditorDisplayOptions.overlay_widgets`로 빼고, (4) 손가락을 내는 뒤 단계(정의 링크 그리기 4632 이후, 앱 링크 `paint`, sticky `paint`, 접기 조절)가 덮을 수 있도록 포인터 처리 블록 바로 뒤에서 한 번만 씁니다. 앞 단계에서 손가락을 내는 코드 렌즈 명령은 I자 영역에서 뺐습니다. 벤더 fork는 고치지 않았습니다.

## 4. 구현

- UI `editor_surface.rs`: 포인터 선택 블록의 조건을 `is_pointer_selection`으로 이름 붙이고(조건 순서만 바꿈, 부작용 없는 bool 검사), 그 뒤에 커서 블록을 둡니다. 선택을 누르고 있는 동안은 I자, 아니면 hover 위치에서 다른 층·같은 층 위젯·sticky·필요한 스크롤바 트랙·peek zone·코드 렌즈 명령을 빼고, 접기 대상(`fold_target`, 접기 칸은 `FoldingModel::header`가 있는 줄만)이면 손가락, 글자 칸(`text_rect.left()` 이후)이면 I자입니다.
- UI `editor-pointer.rs`: `TextDrag.was_grabbed`와 `PointerSelection::has_grabbed_text`. 선택을 한 번 잡으면(원본 첫 `_onEditorMouseDrag`) 놓을 때까지 I자를 내지 않습니다(blur 뒤에도 원본처럼 화살표 유지).
- UI `editor-sticky-scroll.rs`: 고정 줄 hover 위치가 내용 칸이면 손가락.
- 앱 `terminal_surface.rs`: `pointer_cursor`(초점+Alt 십자, 마우스 보고 화살표, 그 밖 I자, 스크롤바 트랙·다른 층·영역 밖·슬라이더 끌기는 두지 않음)를 `select_pointer` 뒤, 링크 hover 앞에 호출합니다.
- 사용자 문구 추가 없음(string_audit 대상 아님).

## 5. 실패 검사 → 통과 기록

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-6`입니다.

수정 전 기준: UI 크레이트 전체 1039 통과(같은 worktree의 welcome 묶음 최종 실행, 그 뒤 UI 코드 변경 없음을 확인하고 재사용), 앱 lib 필터 `domains::editor::editor_drag_drop_tests domains::editor::editor_message_tests domains::editor::unicode_links_tests domains::editor::editor_boundary_tests terminal_surface:: zen:: editor_links:: --test-threads=2` 81 통과(8.47초, 이번에 실행).

1. UI `--test editor-mouse-cursor`(검사 작성 뒤, 제품 수정 전): 0 통과 6 실패. 글자 위 `left: Default, right: Text`, 접기 칸 `left: Default, right: PointingHand`, 스크롤바 검사는 화살표 단언 둘은 통과하고 글자 위 I자 단언에서 실패. 편집기 수정 뒤 6 통과.
2. UI `--test editor-sticky-scroll -- 고정_줄_내용_위는`(수정 전): 1 실패 `left: Default, right: PointingHand`. sticky 수정 뒤 파일 전체 19 통과.
3. 앱 `-- 실제_app_터미널_글자_영역은`(검사 작성 뒤, `pointer_cursor` 연결 전): 1 실패 `left: Default, right: Text`. 연결 뒤 lib 단위 검사와 함께 2 통과.
4. UI 전체 실행에서 기존 `tests/editor-drag-drop.rs` 2개가 실패(`left: Text, right: Default`).
   - `선택_안을_눌러_끌면_…` 373줄: 놓은 뒤 글자 위 커서. 원본 `dnd.js` `_onEditorMouseDrop`·`_onEditorMouseUp`이 `mouseStyle: 'text'`로 되돌려 I자입니다. 이 단언은 editor-94 QA가 "본문 I-beam 없음"으로 적어 둔 native 한계를 고정한 값이라 원본에 맞춰 `CursorIcon::Text`로 고쳤습니다.
   - `끌기_중_blur는_…` 473줄: 끌어 옮기기 중 blur. 원본 `onEditorBlur`는 mouseStyle을 되돌리지 않아 화살표가 맞으므로 단언은 그대로 두고 제품을 고쳤습니다(`has_grabbed_text`). 재실행 drag-drop 12 통과.
5. 실제 App 편집기 검사(`실제_app의_파일_편집기_글자_위는_…`)는 UI 수정 뒤에 써서 처음부터 통과했습니다. 따라서 "실제 App 경로가 고친 편집기 커서 블록에 닿는다"는 것은 통과 검사로만 입증됐고, 수정 전 실패는 같은 UI 경로(`NativeEditor`)의 하네스 검사(1번 6개, 2번 sticky 1개)로만 확인했습니다. 보강 근거(실행 아님): `git -C <worktree> log -S"CursorIcon::Text" --oneline --name-status -- native/taide-native-ui native/taide-native-app`의 결과는 vendored egui 파일 두 개(`label_text_selection.rs`, `text_edit/builder.rs`)를 더한 40057316과 그 파일을 `native/vendor`로 옮긴 a14819f0뿐입니다. 즉 기준 커밋 fd704272의 UI·앱 crate에는 `CursorIcon::Text`를 내는 코드가 없었고, 편집기 글자는 egui `TextEdit`·선택 가능 label이 아니므로 그 위치의 `CursorIcon::Text` 단언은 수정 전 코드에서 성립할 수 없습니다. 터미널 lib 단위 검사도 `pointer_cursor`를 쓴 뒤에 작성했습니다(연결 전 실패는 3번 App 검사로 실행해 확인).

## 6. 원본과 다르게 둔 점과 후보(이번에 고치지 않음)

| 표면 | 원본 | native 지금 | 이유 |
| --- | --- | --- | --- |
| 완성 목록 행, 세부 닫기 | 손가락(`suggest.css` 105-113, 162-168) | 화살표(행), "more"만 손가락 | 겹침 위젯 안쪽, 이번 원인(I자 부재)과 다름. `editor-completion.rs` 1538 행 `Sense::click`에 손가락 추가 후보 |
| 찾기 위젯 버튼, 크기 조절 sash | 손가락·비활성 화살표(`findWidget.css` 127-137, 175-178), mac `col-resize`(`sash.css` 21-22) | 화살표 | 같은 이유. `editor-find-widget.rs` `icon_button` 1286, resize 777 후보 |
| 전구(code action) | 손가락(`lightBulbWidget.css` 12-13, 48-50) | 커서를 정하지 않음: `editor-code-actions.rs` 451-453이 `ui.interact(rect, …, Sense::CLICK).on_hover_text(…)`만 하고, 편집기 커서 블록(`editor_surface.rs` 3732-3751)의 제외 목록에 `bulb_rect`가 없습니다. 거터 배치면 화살표, 글자 칸 배치면 egui hit 판정에 따라 I자 또는 화살표(브라우저·실기 미확인) | 후보. 고치려면 전구 응답에 손가락을 주고 편집기 I자 제외에 `bulb_rect`를 넣는 것 |
| 인라인 색 장식 상자 | 손가락(`colorPicker.css` 14-23 `.colorpicker-color-decoration { cursor: pointer }`) | 글자 칸 안(`editor-paint.rs` 351 `paint_swatch`)이라 I자 | 후보(위젯 안쪽과 같은 갈래, 사용자 보고 "글자 위 I자"와는 별개) |
| 충돌 거터 동작, diff 거터 stage | 손가락(TAIDE `global.css` 424-428) | 확인하지 않음 | git 영역 후보 |
| markdown 미리보기 글자 | 화살표(선택 불가) | I자(선택 가능 label) | 선택 동작 차이라 커서만 바꿀 수 없음, 미리보기 선택 허용 여부 결정 필요 |
| 코드 렌즈 명령 사이 구분자 | 화살표(span) | I자(명령 사각형만 제외) | 픽셀 몇 개 폭, 후보 |
| 끌어 옮기기 중 Option(Alt)을 누른 채 blur | 복사 커서 유지 | 화살표 | 드문 경우, 부채 |
| 터미널 선택을 끌어 터미널 밖으로 | 아래 요소의 커서(xterm은 포인터를 잡지 않음) | 화살표(끄는 동안 다른 위젯은 hover가 아님) | egui 구조 차이 |
| 글자 선택을 줄 번호에서 시작해 누른 직후(움직이기 전) | 브라우저가 다음 이동 때 갱신(포인터 capture) | 누르는 프레임부터 I자 | 실기 확인 항목 |

## 7. 테스트 부채

- diff 편집기 side·inline 삭제 줄 zone 위 I자 전용 검사 없음(같은 `NativeEditor` 경로라 공통 검사로 덮음). 필요 시점: diff 표면을 바꿀 때.
- 문제 peek·참조 peek zone 위 화살표 전용 검사 없음(`layout.zone()` 제외 코드만). 필요 시점: peek 위젯을 바꿀 때.
- 정의 링크(Cmd hover) 손가락이 I자를 덮는 순서는 기존 링크 검사와 코드 순서로만 확인.
- 터미널 십자 커서는 lib 단위 검사만(실제 App 경로는 글자 I자·마우스 보고 화살표).

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 파일을 열고 편집기 글자 위, 줄 끝 뒤 빈 칸, 마지막 줄 아래에 포인터 | I자 커서 | Monaco `mouseCursor.css`, `viewLines.js` 481-482 |
| 줄 번호 위 | 화살표 | `lineNumbers.css` 14 |
| 접기 머리 줄의 접기 칸, 접힌 `⋯` 위 | 손가락 | `folding.css` 9·39 |
| minimap 위, 세로 스크롤바(긴 파일) 위 | 화살표 | minimap canvas, `scrollbars.css` |
| 짧은 파일에서 편집기 오른쪽 끝(스크롤바 자리) | I자 | `scrollbars.css` 22-25 |
| 글자를 눌러 편집기 밖으로 끌기 | 끄는 동안 I자 유지 | `setPointerCapture`(WKWebView에서 실제 동작은 원본 앱으로 비교 필요) |
| 선택을 끌어 옮기는 중 / 놓은 뒤 | 화살표(⌥ 누르면 복사) / 놓은 뒤 I자 | `dnd.js` |
| 찾기 위젯 입력칸 위 | I자, 위젯 배경은 화살표 | egui `TextEdit`, overlay 제외 |
| 터미널 글자 위 / vim·htop처럼 마우스를 쓰는 프로그램 실행 중 / 초점 상태에서 ⌥ | I자 / 화살표 / 십자 | `xterm.css` 38·124·134 |

## 9. 검증

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 종료 0(벤더 egui `f32::EPSILON` 경고만) |
| UI `cargo test --quiet … --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 1046 통과, 0 실패(수정 전 1039 + 새 7). `snippet_`·`설치된_monaco`는 worktree에 `node_modules`가 없어 빼었고 메인 병합 게이트가 실행 |
| UI `cargo clippy --quiet … --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| UI `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 종료 0(새 검사 파일을 `cargo fmt`로 정리한 뒤) |
| 앱 `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 종료 0 |
| 앱 `cargo test --quiet … --lib -- domains::editor::editor_drag_drop_tests domains::editor::editor_message_tests domains::editor::unicode_links_tests domains::editor::editor_boundary_tests terminal_surface:: zen:: editor_links:: 실제_app_터미널_글자_영역은 --test-threads=2` | 84 통과, 0 실패(8.87초). 수정 전 같은 필터 81 + 새 3(App 편집기 커서, App 터미널 커서, lib `pointer_cursor`). 휴지통 검사는 필터에 들지 않음 |
| 앱 `cargo clippy --quiet … --all-targets -- -D warnings` | 종료 0 |
| 앱 `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 종료 0(`terminal_surface.rs`를 `cargo fmt`로 정리한 뒤) |

원격 web crate는 2026-12-14 사용자 결정으로 삭제돼 wasm check는 해당 없습니다. GUI·브라우저는 실행하지 않았습니다.

## 10. 수정 (fix-desktop-6 lane 리뷰 반영, 2026-12-14)

차단 항목은 없었고 이 묶음의 제품 코드는 바꾸지 않았습니다. 검증 명령과 결과는 welcome 문서 10.3절에 함께 적었습니다(같은 worktree, 같은 실행).

| 리뷰 지적 | 처리 |
| --- | --- |
| (과대 판정) 기능표 editor-97과 5절: 실제 App 편집기 커서 검사가 UI 수정 뒤 작성돼 "실제 App 경로 도달"은 통과로만 입증 | 5절 5번에 입증 범위를 명시하고, 기준 커밋 fd704272의 UI·앱 crate에 `CursorIcon::Text`를 내는 코드가 없었다는 `git log -S` 결과를 실행 아닌 근거로 더했습니다. 기능표 editor-97의 실제 App 검사 이름 뒤에 같은 단서를 붙였습니다. 판정은 partial 그대로입니다 |
| (비차단) 커서 후보 목록 누락: 인라인 색 장식 상자 `colorPicker.css` 14-23 `cursor: pointer`, 전구는 "확인하지 않음"뿐이고 `bulb_rect`가 hover 제외에 없음 | 6절 표에 색 장식 상자 행을 더하고 전구 행을 코드 근거(`editor-code-actions.rs` 451-453, `editor_surface.rs` 3732-3751)로 고쳤습니다. 기능표 editor-97 "남은 것"에도 두 항목을 적었습니다. 사용자 보고(글자 위 I자)와 다른 갈래라 이번에 고치지 않았습니다 |
| (비차단) 스크롤바가 필요 없는 짧은 파일의 오른쪽 14px 띠를 I자로 낸 판단은 `scrollbars.css` 22-25·`viewLines.js` 481-482 해석이고 브라우저로 재지 않음 | 맞습니다. 8절 실기 항목 "짧은 파일에서 편집기 오른쪽 끝(스크롤바 자리) → I자"로 남겨 두었고 자동 검사(`right_edge` 단언)는 native 동작만 고정합니다 |
| (비차단) 비공개 검사 도우미 `///` 주석 | 이 묶음 파일에는 없습니다(`tests/editor-mouse-cursor.rs`·앱 커서 검사에 `///` 없음 확인). welcome 묶음 두 곳은 welcome 문서 10.2절 |
