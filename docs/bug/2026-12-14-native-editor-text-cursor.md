# 편집기·터미널 글자 위 마우스 커서가 I자가 아니라 화살표

> 작성일: 2026-12-14 · lane `fix-desktop-6` cursor 묶음(user-7) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-cursor.md` · 사용자 보고 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 4절

## 대상 파일

- `native/taide-native-ui/src/editor_surface.rs` `NativeEditor::show_request_staged`의 포인터 처리 뒤 커서 블록(`is_pointer_selection`)
- `native/taide-native-ui/src/editor-pointer.rs` `TextDrag.was_grabbed`, `PointerSelection::has_grabbed_text`
- `native/taide-native-ui/src/editor-sticky-scroll.rs` `paint`(고정 줄 내용 손가락)
- `native/taide-native-app/src/terminal_surface.rs` `pointer_cursor`와 `show`의 호출
- 검사 `native/taide-native-ui/tests/editor-mouse-cursor.rs`, `tests/editor-sticky-scroll.rs`, `tests/editor-drag-drop.rs`, 앱 `src/application-editor-drag-drop-tests.rs`, `src/application-terminal-agent-tests.rs`, `src/terminal_surface.rs` tests

## 증상

사용자 보고: "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네". 편집기 글자 위에서 마우스 커서가 화살표였습니다. 터미널 글자 위도 같았습니다.

## 재현

UI 하네스(800×400, 글자 14px, 줄 20px)에서 편집기 글자 위로 포인터를 옮긴 두 번째 프레임의 `platform_output.cursor_icon`이 `Default`였습니다(원본 Monaco는 `text`). 실제 App 경로에서 파일을 연 편집기 글자 위, 실제 셸을 띄운 터미널 글자 위도 `Default`였습니다.

## 원인

- native 편집기 본문은 `ui.interact(…, Sense::click_and_drag())`로 직접 그리고 입력을 처리해, egui `TextEdit`가 hover 때 내는 `CursorIcon::Text`(벤더 `text_edit/builder.rs` 823-825)를 거치지 않습니다. UI·앱 crate 어디에도 `CursorIcon::Text`를 내는 코드가 없었습니다. 끌어 옮기기(editor-94) 때 화살표·복사만 냈고, 그 QA에도 "본문 I-beam 없음"이 남은 차이로 적혀 있었습니다.
- 접기 조절·접힌 자리표시·고정 줄 내용의 손가락(원본 `folding.css`, `stickyScroll.css`)도 없었습니다.
- 터미널 표면도 같은 구조라 xterm `.xterm { cursor: text }`, 마우스 보고 중 화살표, 초점+Option 십자가 없었습니다.

## 해결

- 편집기: 포인터 처리 블록 바로 뒤에서 한 번 커서를 정합니다. 글자를 눌러 끄는 동안은 I자(원본은 view-lines가 `setPointerCapture`로 포인터를 잡음). 아니면 편집기 응답이 hover일 때, 다른 층(`layer_id_at`)·같은 층 위젯(`overlay_widgets`)·고정 줄·필요한 스크롤바 트랙·peek zone·코드 렌즈 명령을 빼고 접기 대상이면 손가락, 글자 칸이면 I자입니다. 뒤 단계(정의 링크, 앱 링크, 고정 줄)는 손가락으로 덮을 수 있습니다.
- 끌어 옮기기: 선택을 한 번 잡으면 놓을 때까지 I자를 내지 않습니다(`has_grabbed_text`). 원본 `dnd.js`처럼 blur 뒤에도 화살표, 놓은 뒤 I자.
- 터미널: `select_pointer` 뒤, 링크 hover 앞에서 `pointer_cursor`가 초점+Alt 십자, 마우스 보고 화살표, 그 밖 I자를 냅니다. 스크롤바 트랙·영역 밖·다른 층·슬라이더 끌기에서는 두지 않습니다.

## 남은 것

겹침 위젯 안쪽(완성 목록 행, 찾기 위젯 버튼·sash, 전구, git 거터 동작)의 손가락과 markdown 미리보기 글자(원본은 선택 불가라 화살표, native는 선택 가능 label이라 I자)는 QA 6절 후보 표에 남겼습니다.
