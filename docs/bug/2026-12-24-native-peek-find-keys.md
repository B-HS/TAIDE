# 참조 peek 안의 찾기 창이 Escape 로 닫히지 않음 (`r39-peek-find`)

> 작성일: 2026-12-24 · 기준 커밋 `b72be416` · 브랜치 `fix/peek-find`
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-39-robust.md`, 처음 기록 `docs/quality-assurance/2026-12-23-native-lane-fix-desktop-37-keys.md` 7절

## 증상

참조나 정의 peek 안에서 찾기 창을 연 뒤 미리보기 본문을 누르면, Escape 를 몇 번 눌러도 찾기 창도 peek 도 닫히지 않았습니다. 정규식, 대소문자 같은 옵션 단축키(⌥⌘R 등)와 ⌘⇧1, ⌥⌘Enter 도 듣지 않았습니다.

## 원인

peek 는 찾기 창이 보이는 동안 Escape 를 미리보기 편집기에 넘깁니다(`taide-native-ui` `editor_locations.rs` `find_escape`). 그런데 미리보기의 키 처리(`taide-native-app` `editor-locations.rs`)가 찾기 창의 단축키를 확인하지 않아, 넘겨받은 Escape 가 버려졌습니다. 본문 편집기는 33번 묶음에서 같은 확인을 이미 넣었습니다(`domains/editor.rs`).

## 해결

미리보기도 본문과 같은 `editor_find_widget::editor_shortcut` 을 씁니다. 조건도 본문과 같습니다.

- 사용자가 바꾼 단축키를 먼저 보고, 처리되지 않은 키만 찾기 창에 넘깁니다.
- 한글 등 조합 중이면 넘기지 않습니다. 읽기 전용 문서에서는 바꾸기를 하지 않습니다.
- 자동완성 목록이나 매개변수 도움말이 떠 있으면 Escape 는 그쪽을 먼저 닫습니다.

## 검증

- 앱 `실제_app의_peek_본문에_초점이_있어도_찾기_옵션_단축키가_듣고_escape는_찾기_창과_peek를_차례로_닫는다`: 본문에 초점을 둔 채 ⌥⌘R 이 정규식을 켜고, 첫 Escape 는 찾기 창만, 다음 Escape 는 peek 를 닫는지 봅니다. 초점이 본문에 남는지도 봅니다.
- 빌드와 검사는 PR 의 macOS CI 로 돌립니다.
