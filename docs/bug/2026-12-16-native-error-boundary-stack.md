# 오류 경계 fallback: 디버그 빌드 stack 글이 scroll 상자 안에서 가운데 정렬되어 줄 머리가 잘리고 상자가 원본 크기 규칙과 다름

> 작성일: 2026-12-16 · lane `fix-desktop-18` fallback-stack 묶음(ci18-fallback-stack) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md` · 함께 고친 검사 결함 `docs/bug/2026-12-16-native-ui-test-build-dependent-measure.md`

## 대상 파일

- `native/taide-native-ui/src/error-boundary.rs` `fallback`, 새 `stack_box_size`
- 검사 `native/taide-native-ui/src/error-boundary-tests.rs`, `native/taide-native-ui/tests/workbench.rs`(`assert_fallback`을 쓰는 fallback 검사, 이 lane 에서 바꾸지 않음)

## 증상

개발(debug) 빌드에서 영역이 panic 해 fallback 이 보이면, stack(`panicked at …` + 메시지 + backtrace)이 영역보다 넓을 때 글이 scroll 상자 안에서 가로 가운데로 놓였습니다. 2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 `welcome_fallback…` 검사가 잰 stack 글 범위는 x −758.8 ~ 2028.8(영역 0 ~ 1280, 폭 2787.6)이고 가운데가 635(= (1280 − 막대 10) / 2)였습니다. scroll offset 은 0 이상이라 왼쪽으로 넘친 약 759px(각 줄의 머리, 곧 `panicked at`·frame 번호·함수 이름 앞부분)는 스크롤로도 볼 수 없었습니다.

원본은 `src/shared/ui/error-boundary.tsx` 76행 `<pre className='text-status-error max-h-32 max-w-full overflow-auto text-left text-[10px]'>`입니다. 글은 왼쪽 정렬이고, 상자는 내용 폭(최대 부모 폭)·내용 높이(최대 128px)이며, 넘치면 왼쪽 위부터 스크롤합니다. 내용이 부모보다 좁으면 상자가 내용 폭으로 줄어 부모의 `items-center`로 가운데에 놓입니다.

## 재현

- CI 와 같은 빌드 설정(`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`)에서 메인이 13141dd0 코드로 workbench 네 검사를 실행해 CI 와 같은 값으로 실패했습니다(`0 passed; 4 failed; 96 filtered out`, 첫 메시지 `content [[-758.8 296.5] - [2028.8 1189.0]] is [-5.0 340.2] off the center of [[0.0 29.0] - [1280.0 776.0]]`). 이 실패는 아래 검사 결함 문서의 측정 방식 때문에 backtrace 길이에 따라 드러나거나 숨었고, 글이 왼쪽으로 넘친 것 자체는 빌드 설정과 무관한 제품 결함입니다.
- 빌드 설정과 무관한 재현 검사(stack 문자열을 정해 넣음): `error-boundary-tests.rs`의 `개발_빌드의_stack이_좁고_낮으면_…`, `…_영역보다_넓으면_첫_글자가_영역_안_상자_왼쪽에서_시작하고_가로_막대로_줄_끝까지_스크롤된다`, `…_128px보다_높으면_…`. 이 세 검사는 정지 전 작업자가 썼고 고치기 전 실패 출력은 기록이 남지 않았습니다(QA 5.2절).

## 원인

옛 코드(27328e5e `error-boundary.rs` 466-476)는 fallback 묶음의 `Layout::top_down(Align::Center)` ui 안에서 `ui_scroll::show_default(ScrollArea::both().max_height(128).max_width(영역 폭))`을 바로 열었습니다.

- egui `ScrollArea`의 내용 ui 는 `new_child`로 만들어 부모 layout 을 물려받습니다(벤더 `egui-input/src/containers/scroll_area.rs` 807-811). 그래서 `Label`이 scroll viewport 의 가로 가운데에 놓였고, viewport 보다 넓은 글은 왼쪽으로 viewport 밖(음수 x)까지 나갔습니다. scroll offset 은 0 이상이라 그 부분은 닿을 수 없습니다.
- `ScrollArea`는 바깥 상자를 가운데 정렬 layout 에서도 `available_rect_before_wrap().min`(왼쪽)에 놓습니다(같은 파일 765-784). 상자 폭은 원본처럼 내용 폭으로 줄어든 뒤 부모 가운데에 오지 않았습니다(코드 읽기로 판단, 실행으로 잰 값은 없음).
- `min_scrolled_width`·`min_scrolled_height` 기본값 64(같은 파일 399, 776-780)가 남아 있었습니다.

## 해결

- `stack_box_size(content, max)`가 원본 `pre`의 상자 크기를 계산합니다. 폭은 내용 폭 + (세로 막대가 있으면 10), 높이는 내용 높이 + (가로 막대가 있으면 10)이고 각각 최대 `영역 폭`·128 입니다. 막대 유무는 CSS 처럼 서로를 고려합니다(세로로 넘쳐 막대가 생기면 가로 여유가 10 줄어 가로 막대가 생길 수 있고, 그 반대도 같음).
- `ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), …)`로 그 크기의 칸을 잡습니다. 칸은 부모 `top_down(Align::Center)`가 가운데에 두고(원본 `items-center`), 칸 안 layout 이 `Align::Min`이라 scroll 내용 ui 가 물려받아 글이 viewport 왼쪽 위에서 시작합니다(원본 `text-left`, scroll 시작점 왼쪽 위).
- `min_scrolled_width(0.0)`·`min_scrolled_height(0.0)`로 작은 stack 상자가 64px로 부풀지 않게 했습니다.
- fallback 묶음 높이 계산은 stack 상자 높이(`size.y`)를 씁니다. fix-desktop-12 의 기본 막대(`ui_scroll::show_default`, 10px, 둥근 thumb)는 그대로입니다.

## 검사

- `개발_빌드의_stack이_좁고_낮으면_원본_pre처럼_내용_크기_상자가_되어_fallback_묶음과_함께_가운데에_놓인다`: 막대 없음, 상자 = 글 크기, 글 가로 가운데 = 영역 가운데, 묶음 가운데(`empty_state_findings` 빈 목록).
- `개발_빌드의_stack이_영역보다_넓으면_첫_글자가_영역_안_상자_왼쪽에서_시작하고_가로_막대로_줄_끝까지_스크롤된다`: 가로 막대 하나(높이 10), 상자가 영역 안, 글 왼쪽 = 상자 왼쪽, 묶음 가운데, 막대 오른쪽 끝을 누른 뒤 글 오른쪽 = 상자 오른쪽.
- `개발_빌드의_stack이_128px보다_높으면_원본_max_h_32처럼_128px_상자에_세로_막대를_두고_fallback_묶음은_가운데에_남는다`: 세로 막대 하나(폭 10), 상자 높이 128·폭 = 글 폭 + 10, 글이 상자 왼쪽 위에서 시작, 묶음 가운데.
- workbench 의 fallback 검사(실제 panic, 실제 backtrace)가 debug 정보가 있는 설정과 없는 설정 모두에서 통과합니다(QA 5절).

## 남은 위험

- 영역 폭이 소수이고 stack 폭이 그보다 1px 안쪽으로 클 때: egui 는 `ceil(inner) < content`로 넘침을 판정하고 `stack_box_size`는 `content > max`로 판정해, 막대 없이 10px 여백이 남을 수 있습니다(QA 9절 테스트 부채).
- 원본 fallback 의 `p-4`(좌우 16px 안쪽 여백)는 native 가 빼지 않는 기존 결정(`docs/quality-assurance/2026-10-27-native-error-boundary-foundation.md` 83행)이라 `max-w-full`은 영역 폭입니다(원본은 영역 − 32).
