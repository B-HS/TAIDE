# 2026-12-22 native lane fix-desktop-20 4/4: overlays

- 대상: o20-hover-corner-handle, o20-peek-split-limits, o20-peek-height-limit, o20-diff-sash-hover-color
- 출발점: `2026-12-16-native-lane-fix-desktop-16-cursors-keys.md` 7절, `2026-12-16-native-lane-fix-desktop-16-slot-drag.md` 4.3·6절, `docs/bug/2026-12-16-native-divider-release-color.md`
- 약칭: UI = `native/taide-native-ui`, APP = `native/taide-native-app/src`, Monaco = `/Users/woka/personal-repo/TAIDE/node_modules/monaco-editor/esm/vs`(읽기 전용)
- 앞 묶음 세 개의 미커밋 변경 위에서 작업했습니다. GUI는 실행하지 않았고 화면은 headless egui 하네스와 실제 `NativeApplication` 프레임으로 쟀습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| o20-hover-corner-handle | fixed. 모서리를 쓰는 데 필요한 높이 조절 결함(4.2절)과, 리뷰가 찾은 크기 고정 회귀(11절)도 함께 고침 | UI 새 `sash.rs` `edges`, `editor-documentation.rs` `resize_hover`·`popup`·`hover_contains`, `editor-completion.rs`(손잡이 코드를 `sash.rs`로 옮김) | UI `호버의_모서리_손잡이는_줄_아래와_위_…`, 11절의 새 검사 4개, 실제 App `실제_app의_참조_peek과_hover와_완성_목록의_sash는_…` |
| o20-peek-split-limits | fixed | UI `editor-locations.rs` `preview_width`, `paint_chrome` | UI `참조_peek_분할선은_원본_splitview처럼_미리보기_200px과_…`, 기존 `…_원본_splitview_sash처럼_최소에서_e_resize_…` |
| o20-peek-height-limit | fixed. 처음 열 때의 높이 상한도 원본 값으로 맞춤 | UI `editor-locations.rs` `paint_tail`·`State::height`, `editor-problems.rs` `maximum_lines` | UI `참조_peek_높이_조절은_원본_zone_widget처럼_…` |
| o20-diff-sash-hover-color | fixed. 참조 peek·hover 문서·완성 목록·찾기 위젯의 sash도 같은 규칙으로 맞춤 | UI `sash.rs`, `diff-view.rs` `drag_split`, `editor-find-widget.rs` `paint_resize_bar`, `editor_surface.rs` 옵션 `sash_hover`, APP `domains/editor.rs` 한 줄 | UI 위젯별 검사 5개와 `sash::tests` 5개, 실제 App 2개 |

## 2. 고치기 전후 통과 수

| 묶음 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 전체(`--skip snippet_ --skip 설치된_monaco`) | 38 바이너리 1223 통과, 0 실패 | 38 바이너리 1236 통과, 0 실패(새 검사 13개) |
| APP lib `editor peek documentation diff` | 593 통과, 0 실패 | 595 통과, 0 실패(새 검사 2개) |

고치기 전 수는 앞 묶음 세 개의 변경이 들어 있는 작업 트리에서 쟀습니다.

## 3. 원본 규칙

| 규칙 | 원본(파일·줄) | native |
| --- | --- | --- |
| hover 문서에서 켜지는 sash | `hover/browser/resizableContentWidget.js` 80·83: 줄 위에 뜨면 위·오른쪽, 줄 아래에 뜨면 아래·오른쪽 | 같음 |
| 모서리 손잡이 | `sash.js` 186-205, `sash.css` 64-103: 가로 sash의 자식이며 8×8px이고 모서리가 가운데. 북동 `nesw-resize`, 남동 `nwse-resize`, 끄는 동안 `all-scroll`(`sash.js` 284-296·320-322) | 같음. 완성 목록과 세부 창의 모서리도 4×4px에서 8×8px로 맞춤 |
| hover 문서의 최소 크기 | `contentHoverWidget.js` 40-42·319: 폭 min(내용 폭, 150), 높이 줄 높이 + 8 | 같음(이전에는 10×10) |
| 크기를 바꾼 뒤 다시 열린 hover 문서 | `contentHoverWidget.js` 304-310·323-325: 새 결과를 보일 때마다 `auto` 크기로 다시 잡음. 상한은 243-247: 높이 max(편집기 높이 ÷ 4, 250, 마지막으로 바꾼 높이), 폭 max(편집기 폭 × 0.66, 750, 마지막으로 바꾼 폭). 마지막 크기는 모든 편집기가 함께 씀(29·139) | 같음(11절). 리뷰 전에는 한 번 바꾼 크기가 이후 모든 hover에 그대로 남았음 |
| 참조 peek 분할선 | `referencesWidget.js` 337·346: 미리보기 200px, 목록 100px. `splitview.js` 730-773: 한쪽 한계에서 한쪽 커서, 둘 다 움직일 수 없으면 꺼짐 | 같음. 폭이 300px보다 좁으면 원본처럼 미리보기가 200px을 갖고 목록이 잘림 |
| 분할 비율의 저장 형식 | `referencesWidget.js` 354-356: 끌기가 끝난 실제 폭 ÷ 전체 폭 | 형식은 그대로 `ratio`. 손잡이가 꺼진 동안에는 바뀌지 않음 |
| 참조 peek 높이 | `zoneWidget.js` 372-392: 누른 때의 줄 수에 온전한 줄 수만큼 더하고, 결과가 5줄 초과 35줄 미만일 때만 바뀜 | 같음(6~34줄). 한계 밖으로 한 번에 끌면 원본처럼 직전 값이 남음 |
| 참조 peek을 처음 열 때의 높이 | `zoneWidget.js` 248-265: min(저장된 줄 수, max(12줄, 편집기 높이의 80%)). 끌기에는 이 상한이 없음 | 같음(이전에는 끌 때도 편집기 높이에서 막힘). 문제 peek이 이미 쓰던 계산을 함께 씀 |
| 색 키 | `miscColors.js` 11: `sash.hoverBorder`의 기본값은 `focusBorder`. TAIDE `src/shared/lib/monaco/theme.ts`는 `focusBorder`를 `app.focusBorder`로만 지정 | `app.focusBorder`. 완성 목록이 이미 쓰던 `sash.hoverBorder` → `focusBorder` → `app.focusBorder` 순서를 peek과 hover도 씀 |
| 굵기 | `sash.css` 6-9·123-131: 4px, sash 가운데 | 4px |
| 나타나는 지연 | `sash.js` 36·382-397: 포인터가 들어온 뒤 300ms. 누르면 바로(315), 끄는 중에 다시 들어오면 바로 | 같음. 네 단계를 `sash.rs` `Highlight`가 재현 |
| 색이 바뀌는 시간 | `sash.css` 114-116: 0.1초 ease-out. `monaco-enable-motion`은 `accessibilityService.js` 72-73이 첫 편집기보다 먼저 `body`에 붙임(`standaloneLayoutService.js` 23-25) | 0.1초 ease-out |
| 모서리에서의 색 | `sash.js` 196-198: 손잡이의 `mouseenter`가 옆 sash에도 전달되어 두 변이 함께 물듦. 옆 변에서 모서리로 옮기면 옆 변만 300ms를 다시 셈 | 같음 |
| 숨긴 위젯 | `contentHoverWidget.js` 297 `clearSashHoverState` | 한 프레임이라도 그려지지 않으면 처음부터 셈 |
| 찾기 위젯의 sash | `findWidget.js` 1041 `size: 2`, `findWidget.css` 243-246: 왼쪽 안쪽에 붙은 2px 띠를 `editorWidget.resizeBorder`로 늘 칠함. TAIDE `theme.ts` 37이 이 키를 `app.focusBorder`로 지정. hover 색 4px은 위젯의 `overflow: hidden`에 잘려 3px만 보임 | 같음. 띠는 위젯의 둥근 모서리를 따라 잘림 |
| diff sash 자리 | `sash.js` 416, `diffEditorSash.js` 57: `sashLeft`가 가운데이고 수정 쪽의 왼쪽 테두리(`diffEditor/style.css` 296-299)도 `sashLeft`에서 시작. 되돌리기 칸 sash는 35px 왼쪽(`gutterFeature.js` 98) | 같음. 이전에는 0.5px 오른쪽 |

문제 peek(F8)에는 sash를 넣지 않았습니다. 원본은 이 위젯의 크기 조절을 끄지만(`zoneWidget.js` 357-359) 위젯을 보일 때 `_updateSashEnablement`(293·385-389)가 sash를 다시 켭니다. 그래서 커서와 색은 바뀌는데 끌어도 크기가 그대로입니다(`gotoErrorWidget.js` 328-330이 높이를 메시지 줄 수로 되돌림). 원본의 결함으로 보고 재현하지 않았습니다.

## 4. 실패 → 통과 기록

### 4.1 UI 검사

| 검사 | 고치기 전 실패 |
| --- | --- |
| `호버의_모서리_손잡이는_…` | 줄 아래·위 모두 `corner: Text, expected ResizeNwSe`(위는 `ResizeNeSw`), `dragging the corner: Text, expected AllScroll`, `pressing the corner closed the hover` |
| `참조_peek_분할선은_…_미리보기_200px과_…` | 폭 640에서 최소 128.6(원본 201)·최대 511.4(539), 폭 340에서 68.6(201)·271.4(239), 폭 1000에서 최대 799.4(899), `narrow: the split sash is still enabled` |
| `참조_peek_높이_조절은_…` | 0.9줄을 끌면 18.9줄(원본 18), 1.5줄이면 19.5줄(19), 17줄이면 35줄(34), 40줄이면 45줄(34), -13줄이면 5줄(6). 20줄 편집기에서 18줄로 열림(16), 15줄 편집기에서 15줄로 열리고(12) 더 늘어나지 않음 |
| `참조_peek의_분할선과_높이_조절은_…_hover_색이다` | hover·누름·한계 밖 끌기 세 단계에서 색 없음 |
| `호버의_sash는_…` | 옆 변·아래 변·모서리의 같은 세 단계에서 색 없음 |
| `completion_목록과_상세창의_sash는_…` | 들어온 뒤 200ms 안에 이미 색이 있음, 모서리에서 변 대신 4×4px만 물듦 |
| `찾기_위젯의_크기_조절_띠는_…` | 일곱 단계 모두 띠가 없음 |
| `가운데_분할선과_되돌리기_칸_분할선은_…` | 두 분할선 모두 hover·누름·한계 밖 끌기에서 색 없음 |

`sash::tests` 5개는 `sash.rs`와 함께 썼습니다. 첫 실행에서 하나가 실패했는데, 입력이 있던 프레임은 egui가 곧바로 다시 그리기를 요청하는 것을 검사가 고려하지 않은 탓이라 검사를 고쳤습니다. 실제 App 검사 2개는 UI를 고친 뒤에 써서 처음부터 통과했습니다. 고치기 전 실패 기록은 없고 실제 경로에 도달한다는 근거로만 씁니다.

### 4.2 모서리를 넣으면서 찾은 hover 높이 결함

모서리 손잡이만 넣은 상태에서 새 검사가 다시 실패했습니다. 세로로 40px 줄여도 높이가 76px에 머물렀고, 줄 위에 뜬 hover는 줄어들지 않은 채 아래로 내려와 자기 줄을 덮었습니다(`[10 224]-[702 300]` → `[10 264]-[602 340]`). 아래·위 가장자리 손잡이에도 전부터 있던 결함입니다. 원인과 해결은 `docs/bug/2026-12-22-native-hover-height-resize.md`에 적었습니다.

같은 원인으로, 짧게 열린 hover에 긴 내용이 나중에 도착하면 높이가 늘지 않던 것도 함께 고쳐졌습니다. 이 부분은 새 검사가 여는 순서(짧은 내용 → 긴 내용)에서 높이 100px 이상을 단언합니다. 다만 이 수정은 그 편집기에서 sash를 건드린 적이 없을 때만 맞았고, 건드린 뒤의 경우는 11절에서 고쳤습니다. 이 단언과 다시 늘리는 단언은 고치면서 추가했고, 고치기 전 실행에서는 긴 내용의 높이가 52~76px이었습니다.

참조 peek이 처음 열리는 높이의 단언은 끌기 한계를 고친 뒤에 추가했고, 추가한 상태에서 실패를 확인한 다음 고쳤습니다.

### 4.3 기존 검사

기존 검사의 기대값은 바꾸지 않았습니다. 참조 peek 하네스에는 화면 크기와 프레임 간격을, hover 하네스에는 문서 내용을 바꿀 수 있는 필드를 더했습니다.

## 5. 원본과 다르게 둔 점

| 곳 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 손잡이를 잡을 수 있는 범위 | sash의 4px | egui가 5px 옆까지 잡아 주므로 커서는 더 넓은 범위에서 바뀜. 색은 원본의 4px 위에서만 나타남 | 전부터 있던 egui 동작. 색 범위는 분할선 결정(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 10절)과 같은 쪽 |
| 찾기 위젯에서 잡는 범위 | 테두리 안쪽 2px | 테두리 1px을 포함한 3px | 기존 검사가 단언하는 테두리 위의 커서를 유지 |
| 참조 peek 높이 sash의 자리 | 아래 테두리가 4px의 가운데 | 아래 테두리 안쪽 4px | native의 peek에는 원본의 화살표 높이만큼 비는 아래 여백이 없어서 절반이 다음 줄에 걸림 |
| 동작 줄이기 설정 | 켜면 색이 바로 바뀜 | 0.1초 전환이 그대로 있음 | 편집기 위젯에 OS 설정을 전달하는 경로가 없음. 스크롤 막대 같은 다른 편집기 전환도 같음 |
| hover 문서의 크기를 바꾼 뒤 같은 요청이 새 내용 없이 끝날 때 | 결과 객체가 새로 만들어져 자연 크기로 돌아감 | 보이는 문서와 대기 표시가 그대로면 바꾼 크기를 유지 | 내용이 같은데 사용자가 정한 크기를 잃는 것은 원본 구현의 부수 효과로 봄 |
| 색이 바뀌는 도중에 되돌아갈 때 | CSS가 남은 시간을 줄임 | 다시 0.1초 | 차이가 0.1초 안쪽 |

## 6. 확인했지만 고치지 않은 차이

이번 대상에 없어서 고치지 않았습니다. 모두 코드로만 확인했습니다.

| 곳 | 원본 | native |
| --- | --- | --- |
| diff 분할선의 한계 | 양쪽 최소 100px, 폭이 200px 이하면 가운데(`diffEditorSash.js` 33-44) | 비율 0.1~0.9(`diff-view.rs` `MIN_SPLIT`·`MAX_SPLIT`). 좌우 보기는 폭 900px 초과에서만 나오므로 최소가 90px 이상 |
| diff 분할선을 두 번 클릭 | 가운데로 돌아감(`diffEditorSash.js` 68) | 아무 일 없음 |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 |
| --- | --- |
| 심볼 위에 마우스를 두어 hover 문서를 띄우고, 오른쪽 아래(줄 위에 떴으면 오른쪽 위) 모서리로 옮김 | 대각선 커서. 0.3초 머물면 오른쪽 변과 아래(위) 변이 함께 강조색 |
| 그 모서리를 눌러 안쪽과 바깥쪽으로 끎 | 네 방향 커서, 폭과 높이가 함께 바뀜. 줄 위에 뜬 문서도 자기 줄을 덮지 않음 |
| hover 문서를 가장 작게 줄이고 닫은 뒤, 다른 심볼에 마우스를 올림 | 새 문서가 내용에 맞는 크기로 열림 |
| 긴 hover 문서를 아래로 크게 늘리고 닫은 뒤, 다른 긴 문서와 짧은 문서를 띄움 | 긴 문서는 늘린 높이까지 열리고, 짧은 문서는 내용 크기 그대로 |
| 참조 peek(⇧F12)의 분할선을 양쪽 끝까지 끎 | 미리보기는 200px, 목록은 100px에서 멈추고 한쪽 방향 커서 |
| 편집기를 좁게 나눈 뒤(약 300px) 참조 peek을 엶 | 분할선에서 커서가 바뀌지 않고 끌리지 않음 |
| 참조 peek의 아래 가장자리를 끎 | 한 줄씩 바뀌고 6줄과 34줄에서 멈춤. 편집기가 34줄보다 낮아도 34줄까지 늘어남 |
| diff 탭의 가운데 분할선에 마우스를 잠깐 스침, 이어서 0.3초 이상 둠 | 스칠 때는 색이 없고, 머물면 4px 강조색이 부드럽게 나타남. 끄는 동안 유지되고 놓은 뒤 벗어나면 사라짐 |
| ⌘F로 찾기 위젯을 엶 | 왼쪽 안쪽에 2px 강조색 띠가 늘 보이고, 0.3초 머물면 3px |
| 완성 목록의 가장자리와 모서리에 마우스를 둠 | 바로 물들지 않고 0.3초 뒤에 물듦. 모서리에서는 두 변이 함께 물듦 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 참조 peek 한계와 찾기 위젯 띠의 실제 App 검사 | 실제 App에서 분할선과 높이를 한계까지 끌기, 찾기 위젯 열기 | 앱은 같은 UI 함수를 부르고, 실제 App 검사가 같은 peek의 sash 색까지 지남. 찾기 위젯의 색은 기존 `FindAppearance.focus` | 낮음 | 두 위젯의 연결을 바꿀 때 |
| 파일 이력·Claude diff·충돌 비교 대화상자의 분할선 색 | 세 화면에서 분할선에 머묾 | 모두 같은 `diff_view`와 같은 색 값을 씀. 실제 App 검사는 diff 탭만 지남 | 낮음 | 세 화면의 diff 연결을 바꿀 때 |
| 끄는 동안 창이 좁아져 분할선이 꺼지는 경우 | 참조 peek 분할선을 누른 채 편집기 폭이 300px 이하로 줄어듦 | 한 포인터로 동시에 할 수 없는 조작 | 낮음 | 재현 보고가 들어올 때 |

## 9. 검증 명령과 결과

공통 인자는 `--manifest-path <crate>/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-20`입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1236 통과, 0 실패, 34 제외 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 통과 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과. vendor crate 경고만 출력 |
| APP `cargo test --quiet --lib -- editor peek documentation diff --test-threads=2 --skip <휴지통 3개>` | 0 | 595 통과, 0 실패, 914 제외, 160.10초 |
| APP `cargo test --quiet --lib -- sash_tests --test-threads=2` | 0 | 2 통과 |
| APP `cargo check --quiet --all-targets`(기본, `--features inspection` 각각) | 0 | 통과. vendor crate 경고만 출력 |
| APP `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과. vendor crate 경고만 출력 |
| UI·APP `cargo fmt -- --check` | 0 | 차이 없음 |

새 문구를 추가하지 않아 string_audit는 따로 실행하지 않았습니다. 원격 crate는 삭제되어 wasm check 대상이 없습니다. UI의 `snippet_`·`설치된_monaco` 검사와 앱 전체 검사는 실행하지 않았습니다.

## 10. 바꾼 파일과 사유

| 파일 | 사유 |
| --- | --- |
| UI `src/sash.rs`, `src/sash-tests.rs`(새 파일), `src/lib.rs` | hover 색의 상태와 크기 조절 손잡이 셋을 다섯 위젯이 함께 쓰기 위한 모듈 |
| UI `src/editor-completion.rs` | `resize_edges`를 `sash::edges`로 옮김 |
| UI `src/editor-documentation.rs` | 모서리 손잡이, 최소 크기, 높이 조절 결함, 손잡이 바깥 절반의 누름 |
| UI `src/editor-locations.rs` | 분할선·높이 한계, 색. 미리보기를 그린 뒤 분할선을 다시 맨 위로 올려 4px 전체가 반응하게 함 |
| UI `src/editor-problems.rs` | 높이 상한 계산을 함수로 빼서 참조 peek과 함께 씀. 문제 peek의 높이는 그대로 |
| UI `src/diff-view.rs`, `src/editor-find-widget.rs` | sash 색과 자리 |
| UI `src/editor_surface.rs` | 옵션 `sash_hover`와 두 위젯으로의 전달 |
| APP `domains/editor.rs` | `sash_hover`에 완성 목록이 쓰던 색을 넣는 한 줄 |
| APP `application-tab-boundary-tests.rs` | 새 검사 파일 선언, `step`에서 화면 크기를 받는 `step_sized` 분리(`step`의 서명은 그대로) |
| APP `application-sash-tests.rs`(새 파일) | 실제 App 검사 2개 |

## 11. 수정(리뷰 반영)

### 11.1 차단: 크기를 바꾼 값이 이후 hover를 고정함

리뷰 지적이 맞았습니다. `manual-size`와 `resize-start`는 편집기별 임시 저장소에 쓰기만 하고 지우지 않았습니다. 4.2절의 수정으로 64px 하한이 없어지면서, 짧은 hover의 sash를 한 번 누르기만 해도 이후 hover가 모두 그 높이로 잘렸습니다.

- 두 값을 `State`의 `HoverResize`로 옮겼습니다. `reset_hover`가 함께 비우므로 닫기, Escape, 명령, 다른 심볼로 이동, 창 초점 잃음이 모두 같은 경로를 지납니다.
- 보이는 문서나 "Loading..." 표시가 바뀌면 바꾼 크기를 버립니다. 원본도 새 결과를 보일 때마다 자연 크기로 잡습니다(`contentHoverWidgetWrapper.js` 150-163·201-206 → `contentHoverWidget.js` 278). 리뷰에는 없던 경우이며, 대기 표시의 크기를 바꾼 뒤 문서가 도착하면 같은 이유로 잘렸습니다.
- 마지막으로 바꾼 크기는 자연 크기의 상한으로만 남깁니다(3절). 늘린 높이가 다음 긴 문서에 이어지던 것은 원본 동작이기도 해서, 값을 지우기만 하면 원본과 달라집니다.

| 검사(UI `tests/editor-documentation.rs`) | 고치기 전 첫 실행 |
| --- | --- |
| `크기를_바꾼_호버를_닫고_다시_열면_원본처럼_내용에_맞는_크기로_열린다` | 줄인 뒤 다시 열면 `[10 20]-[356 106]`(원본 `[10 20]-[702 192]`). 줄 위에 뜬 경우도 같음. 짧은 hover의 sash를 누른 뒤에는 긴 문서가 44.8×32px |
| `크기를_바꾼_호버에서_다른_심볼로_포인터를_옮기면_내용에_맞는_크기로_열린다` | `[26 312]-[176 340]`(원본 `[26 168]-[718 340]`), 곧 최소 크기 150×28px |
| `크게_늘린_호버_뒤에는_원본처럼_그_크기까지만_내용에_맞춰_열린다` | 짧은 문서가 폭 692px로 열림(원본 45px) |
| `대기표시_호버의_크기를_바꿔도_도착한_문서는_내용에_맞는_크기로_보인다` | 전제 단언에서 멈춤(아래) |

첫 실행 뒤에 검사도 고쳤습니다. 크기 비교에 1px 허용 오차를 넣었고, 닫을 때 포인터를 창 밖으로 보냈습니다. 포인터를 남겨 두면 그 자리의 심볼에 마우스 hover가 먼저 떠서 여는 자리가 달라졌습니다. 그래서 다음 두 가지는 고치기 전 실패를 보지 못했습니다.

- 대기 표시 검사의 마지막 단언. 첫 실행은 그 앞의 "누르기만 하면 크기가 그대로"라는 전제에서 0.1px 차이로 멈췄습니다.
- 크게 늘린 뒤의 상한 단언. 첫 실행은 그 앞의 짧은 문서 단언에서 멈췄습니다.

실제 App 검사 `실제_app의_참조_peek과_hover와_완성_목록의_sash는_…`에는 모서리로 줄인 hover를 닫고 다시 열어 처음 크기와 같은지 보는 단언을 더했습니다. 수정 뒤에 넣었으므로 실제 경로에 도달한다는 근거로만 씁니다.

### 11.2 비차단

| 지적 | 처리 |
| --- | --- |
| 공개 API가 아닌 항목의 새 `///` | 지웠습니다. 지적된 네 파일 외에 이 lane이 비공개 항목에 새로 넣은 `editor-locations.rs`와 검사 파일(`sash-tests.rs`, `ui-dialog-input-tests.rs`, `application-sash-tests.rs`, `tests/editor-find.rs`, `tests/editor-locations.rs`)의 것도 함께 지웠습니다. 전부터 있던 주석을 고쳐 쓴 것과 `pub` 항목의 주석은 남겼습니다. 설명은 3·5절에 있습니다 |
| `git-scm.rs`의 붙은 stash 머리로 키보드 이동 | 결함이 맞아 고쳤습니다. `2026-12-22-native-lane-fix-desktop-20-git-panels.md` 12절 |
| UI `snippet_`·`설치된_monaco`, 앱 lib 전체 검사 | 이번에도 실행하지 않았습니다. 병합 게이트에서 실행해야 합니다 |

### 11.3 검증

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --test editor-documentation`(고치기 전) | 101 | 18 통과, 4 실패(새 검사 4개) |
| 같은 명령(고친 뒤) | 0 | 22 통과 |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1241 통과, 0 실패, 34 제외(리뷰 전 1236 + 새 검사 5개) |
| APP `cargo test --quiet --lib -- editor peek documentation diff git_panels --test-threads=2 --skip <휴지통 3개>` | 0 | 595 통과, 0 실패(리뷰 전과 같은 수) |
| APP `cargo test --quiet --lib -- sash_tests --test-threads=2` | 0 | 2 통과 |
| APP `cargo test --quiet --lib -- git --test-threads=2 --skip <휴지통 3개>` | 0 | 138 통과, 0 실패 |
| UI `cargo check --quiet --all-targets --features native-host,inspection`, APP `cargo check --quiet --all-targets` | 0 | 통과 |
| UI·APP `cargo clippy --quiet --all-targets … -- -D warnings` | 0 | 통과 |
| UI·APP `cargo fmt -- --check` | 0 | 차이 없음 |
