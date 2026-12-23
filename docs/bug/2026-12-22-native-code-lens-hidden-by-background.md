# 2026-12-22 CodeLens 글자가 편집기 배경에 덮여 보이지 않음

> 고침: 2026-12-23 · lane `fix-desktop-32` marks · id `m32-code-lens-hidden`

## 증상

실제 rust-analyzer가 준 렌즈의 자리(줄 위의 빈칸)와 누름은 있는데 글자가 없었습니다. 표본 `rust-sample/src/main.rs`에서 "2 implementations"가 보이지 않았습니다.

## 원인

`UI/editor_surface.rs`가 `code_lenses.show`에서 렌즈의 자리 계산, 누름, 글자 그리기를 한 번에 하고, 그 뒤에 `layers.background()`로 편집기 배경을 칠했습니다. 도형 목록에는 글자가 있지만 나중에 칠한 불투명한 배경이 덮었습니다. 기존 검사는 도형 목록에 글자가 있는지만 봐서 잡지 못했습니다.

## 해결

- `editor_code_lenses::State::show`는 자리와 누름만 처리하고 글자 도형은 `Output::shapes`에 모읍니다.
- 편집기는 본문 행과 인라인 제안의 추가 줄을 그린 뒤, 캐럿과 고정 줄보다 먼저 그 도형을 그립니다. Monaco의 `contentWidgets`가 `viewLines` 위, `viewCursors` 아래인 순서와 같습니다(`browser/view.js` 174-181).
- 배경보다 먼저 그리는 다른 호출은 없습니다. 그리기 단계의 시작부터 `layers.background()`까지 painter를 쓰는 곳은 글자 폭 재기(`layout_no_wrap`)와 렌즈뿐이었습니다.

## 검사

- 도우미 `button_audit::visible_texts(shapes, area)`: 도형 목록의 글 가운데, 뒤에 그린 불투명한 사각형이나 mesh가 절반 넘게 덮지 않은 글만 돌려줍니다. 글자가 화면에 보이는지는 이 함수로 단언합니다.
- UI `lens_글자는_본문_위에_그려져_편집기_배경과_현재_줄_띠와_눈금선에_덮이지_않는다`(고치기 전 실패).
- 같은 도우미를 inlay hint, 인라인 제안, 고정 줄, blame overlay, AI 편집 미리보기의 검사에도 썼습니다. 다섯 모두 배경보다 나중에 그려져 덮이지 않습니다.
- 캡처 `TAIDE-lanes/parity/lanes/fix-desktop-32/shots/marks-rust6-idle.png`에서 실제 rust-analyzer의 렌즈 글자 세 개를 보았습니다.
