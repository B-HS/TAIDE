# native 겹침 위젯 안쪽 커서·hover 글자 커서·찾기 바꾸기 활성·설정 small 줄 높이·toast 닫기 판정

> 작성일: 2026-12-15 · lane fix-desktop-12 cursor 묶음 · QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-12-cursor.md`

## 증상

1. 편집기 겹침 위젯 안쪽에서 커서가 원본과 달랐습니다. 색 선택기 머리·단추가 손가락이 아니고 띠가 grab·grabbing이 아님, 인라인 제안 도구 모음·"…" 메뉴 행·참조 peek 목록 행·제목·닫기·문제 peek 단추·signature help 위아래가 손가락이 아님, 참조 peek 분할선·높이 조절에 크기 조절 커서가 없음, 참조 peek 제목 뒤 빈 머리를 눌러도 파일이 열림.
2. hover 문서·signature help·완성 세부·진단 hover의 글자 위와 끌어 선택하는 동안 I자 커서가 나왔습니다(원본은 화살표, 선택은 가능).
3. 찾기 위젯의 바꾸기·모두 바꾸기가 일치가 없으면 비활성이었습니다(원본은 검색어만 있으면 활성).
4. 설정의 작은 안내 글자(`small`)가 줄 높이 14로 원본 `text-xs` 16보다 2px 낮았습니다.
5. toast 닫기 단추의 hover 색·누름이 20px 사각형 전체에서 일어났고, 카드 안에 걸친 모서리를 누르면 닫혔습니다(원본은 둥근 단추 안만, 모서리는 카드 스와이프).

## 원인

1. 각 위젯이 `interact` 응답에 커서를 정하지 않았습니다(egui 기본 화살표). 참조 peek 제목은 머리 전체 폭으로 누름 영역을 잡았습니다.
2. egui 선택 가능 label은 hover 때(`label_text_selection.rs` 541)와 끌기 중 패스 끝(219, plugin `on_end_pass`)에 I자를 정합니다. 위젯 코드가 같은 패스 안에서 덮을 수 없는 시점입니다.
3. 활성 조건을 `has_matches && !read_only`로 두었습니다(원본 `findWidget.js` 404-405는 `findInputIsNonEmpty`).
4. `small`이 `RichText::size(12)`만 주고 줄 높이를 주지 않았습니다.
5. egui hit 판정이 사각형이고, hover·스와이프 제외·누름이 모두 `Rect::contains`였습니다.

## 해결

1. 원본 CSS대로 응답마다 `on_hover_cursor`(손가락·Grab), 끄는 동안 `Grabbing`, peek 분할선·높이 조절은 OS별(mac `ResizeColumn`·`ResizeRow`, 그 밖 `ResizeHorizontal`·`ResizeVertical`) `on_hover_and_drag_cursor`. 참조 peek 제목 누름·커서 영역을 제목 글자 폭으로 줄임. 도구 모음 개수 label은 `selectable(false)`.
2. `editor-markup.rs`의 `keep_default_cursor`가 위젯 사각형을 등록하고, 선택 plugin보다 뒤에 등록되는 `DefaultTextCursor` plugin이 패스 끝에 그 사각형 안의 `Text`를 `Default`로 바꿉니다(벤더 fork 무변경).
3. 활성 조건을 `!find.search.is_empty() && !read_only`로 바꿈. 일치가 없을 때 누름은 기존 실행 경로가 이미 아무것도 하지 않음(원본 `findModel.js` 385·411과 같음).
4. `small`에 `.line_height(Some(LINE_HEIGHT))`(16).
5. `is_on_close_button`(중심 거리 ≤ 반지름)으로 hover·손가락·스와이프 시작을 판정하고, 포인터 누름은 raw 사건에서 누른 원과 뗀 원이 같은 토스트일 때만 닫음. 키보드 누름은 그대로.

## 검사

QA 문서 1·3절의 새 검사 10개(모두 수정 전 실패 확인), UI 전체·앱 필터 통과(QA 9절).
