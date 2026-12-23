# fix-desktop-32 marks: 렌즈, minimap, 스크롤 자리, AI 편집 칸, snippet 자리 표시

> 작성일: 2026-12-23 · lane `fix-desktop-32` 2/2 · 기준 커밋 `edb2c057` + 1/2 묶음(body)의 미커밋 변경
> 원본: `old-taide`(v0.3.0)와 `node_modules/monaco-editor`(0.56, 약어 `MON` = `esm/vs/editor`). 약어 `ED` = `native/taide-native-editor/src`, `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-32-marks.md`. 캡처와 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-32/{shots,compare,scenarios}`의 `marks-*`(저장소 밖).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| m32-code-lens-hidden | fixed | `UI/editor-code-lenses.rs`, `UI/editor_surface.rs`, `UI/button-audit.rs` `visible_texts` | UI `lens_글자는_본문_위에_그려져_…`. 버그 문서 `docs/bug/2026-12-22-native-code-lens-hidden-by-background.md` |
| editorMarks-2 | fixed | `UI/editor-minimap.rs`, `UI/presentation.rs` | UI `화면보다_긴_줄은_원본처럼_미니맵_아래로_옅게_이어지고_미니맵_왼쪽에_그림자가_없다` |
| editorMarks-13 | fixed | `UI/editor-minimap.rs`(바탕 채우기 제거), `UI/editor_surface.rs` `body_rect` | 위와 같음 |
| editorMarks-3 | fixed | `UI/editor-overview.rs` | UI `overview_ruler의_테두리는_원본_canvas처럼_…`(배율 1·2) |
| editorMarks-6 | fixed | `UI/editor-display.rs` `scroll_shadow`, `EditorDisplayColors::shadow` | UI `아래로_스크롤한_본문의_위쪽에만_…`, `편집기_기본_색은_…` |
| editorMarks-14 | fixed(측정은 11절) | `UI/editor_surface.rs` `horizontal_view` | UI `가로_스크롤은_원본처럼_가장_긴_줄에_네_글자와_…`(3가지 구성), `내용이_원본의_보이는_폭에_들어맞으면_…` |
| editorMarks-5 | fixed(측정은 11절) | `ED/decoration.rs` `InlineStyle::outline`, `UI/editor-paint.rs`, `APP/editor-completion-provider.rs` `snippet_layer`, `APP/domains/editor.rs`, `APP/editor-locations.rs`(peek 본문) | UI `장식의_외곽선은_원본_css_outline처럼_…`, 앱 `실제_app은_snippet을_수락하면_…`, `실제_peek_본문도_수락한_snippet의_…` |
| editorMarks-9 | fixed | `UI/editor-ai-edit.rs`, `APP/presentation-refresh.rs`(`input.placeholder`) | UI `ai_edit의_지시_입력은_원본처럼_칸_하나에_…` |
| editorMarks-10 | fixed | `UI/editor-ai-edit.rs`(`editor-overlay.rs` `place_overlay`를 씀) | UI `ai_edit의_칸은_모든_상태에서_…` |
| editorMarks-11 | partial(캡처 대조 없음, 11절) | `UI/editor-ai-edit.rs`, `UI/ui-button.rs` `Size::Plain` | UI `ai_edit의_생성중은_…`, `ai_edit의_미리보기는_…`, `plain_size는_…` |
| editorMarks-12 | partial(캡처 대조 없음, 11절) | `UI/editor-inline-suggest-toolbar.rs` | UI `inline_suggest_toolbar는_원본_action_label_크기와_…` |
| editorMarks-15 | partial(캡처 대조 없음, 11절) | `UI/editor-ai-edit.rs` `PREVIEW_INDENT` | UI `ai_edit의_미리보기는_…` |
| editorMarks-16 | partial(캡처 대조 없음, 11절) | `APP/domains/editor.rs` | 앱 `실제_app_새_파일_탭은_적재하는_동안_…` |
| seen-1 minimap이 꺼진 편집기에서 긴 줄이 스크롤 막대 자리 14px 앞에서 잘림 | fixed | `UI/editor_surface.rs` `body_right` | UI `미니맵이_꺼지면_긴_줄은_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::tab_content` → `show_mounted_document` → `NativeEditor::show_request_bounded`. 앱 검사와 4절의 캡처가 이 경로를 지납니다.

## 2. 원본 근거와 정한 규칙

- **렌즈의 순서**: `MON/browser/view.js` 174-181. 본문 글 위, 캐럿과 고정 줄 아래입니다.
- **minimap(2·13)**: `minimap.css` 28의 `--vscode-shadow-md`는 정의가 없습니다. canvas는 농도 0.9라 아래가 0.1만큼 비칩니다. native는 바탕을 먼저 채우던 것을 없애 그림 한 장의 농도 0.9만 남겼습니다. 본문 clip은 minimap 오른쪽까지입니다.
- **스크롤 막대 자리(3)**: `decorationsOverviewRuler.js` 407-416의 선은 canvas 가장자리에 걸쳐 절반만 남습니다. 왼쪽은 전체 높이, 위쪽은 둘째 화소부터입니다.
- **본문 위쪽 그림자(6)**: `scrollDecoration.css` 10의 `0 6px 6px -6px inset`은 위 가장자리에서 농도 0.5로 시작하는 sigma 3의 Gaussian입니다. 화소마다의 값을 표로 두었습니다.
    - 전문은 minimap을 그린 뒤에 그리라고 했지만, 원본은 `.minimap`이 `z-index: 5`이고 고정 줄이 4라 둘 다 그림자 위입니다. 그래서 고정 줄과 minimap보다 먼저 그립니다.
- **가로 스크롤(14)**: `viewLayout.js` 212-229와 `layoutInfo.contentWidth`. 보이는 폭에 막대 14px가 들어 있으므로 native도 그 폭과 비교합니다. 끝까지 스크롤하면 마지막 글자는 막대 자리에서 4글자 왼쪽에 놓여 가리지 않습니다. 줄바꿈을 켠 경우는 그대로입니다.
- **snippet(5)**: `snippetSession.css`, `snippetSession.js` 30-36, `editorColors.js` 69-72. TAIDE 테마는 이 색을 덮지 않아 Monaco 기본색입니다. 지금 채우는 자리만 입력한 글자만큼 늘어납니다. 외곽선은 범위 바깥 1px이라 빈 끝 자리는 폭 2px의 세로 막대로 보입니다. 끝 자리만 있는 snippet은 원본처럼 표시하지 않습니다.
- **AI 편집 칸(9·10·11)**: `ai-inline-edit.ts` 83-127. 줄 높이는 상속한 1.5배입니다(입력 19.5px, 단추 18 + 4px). 칸의 높이는 입력 33.5px, 나머지 36px입니다. 위치는 `contentWidgets.js` 235-281의 규칙(위 우선, 창 위아래 22px·좌우 15px 여유, 편집기의 왼쪽·오른쪽 끝을 제 폭까지만 벗어남, 위아래 모두 모자라면 위)입니다. 고치기 전에는 칸이 대상 줄을 7px 덮었습니다(검사에서 479 대 472).
- **`ui_button::Size::Plain`**: 원본의 이 단추들은 `Button`이 아니라 `rounded px-2 py-0.5 text-[12px]`인 생 `<button>`입니다. 메인 결정대로 `ui_button`을 쓰되 높이 22px, 모서리 4px, 보통 굵기인 크기를 더했습니다. 취소는 `Spec::padding(6)`입니다. 묶음 밖 파일이지만 이 값이 없으면 24px·6px·중간 굵기가 됩니다. 초점 모양이 없는 단추라 키보드 초점에는 `ui_focus::paint_outline`을 씁니다.
- **제안 도구 줄(12)**: `actionbar.css` 48-54, `inlineCompletionsHintsWidget.css` 32-45, `keybindingLabel.css`. 단축키 묶음에도 `padding: 3px`이 있어 글에서 상자까지 7px, 도구 줄 높이는 38px입니다. `⌘→`는 `keybindingLabel.js` `renderChord`처럼 키마다 상자 하나입니다.
- **제안 코드의 들여쓰기(15)**: 전문은 원본이 편집기와 따로 스크롤된다고 했지만, view zone은 `lines-content` 안에 있어(`view.js` 178) 편집기의 가로 스크롤을 따라 움직입니다. 12px만 더했습니다.
- **새 파일 탭(16)**: 적재 중에는 바탕만, 실패는 파일 탭과 같은 `file_loading::show_failed`와 `toast::describe_error`입니다.

## 3. 덮인 글자를 찾는 도우미

`taide_native_ui::button_audit::visible_texts(&output.shapes, area)`는 화면에 실제로 보이는 글만 돌려줍니다. 뒤에 그린 불투명한 사각형이나 mesh가 글 상자의 절반을 넘게 덮으면 뺍니다. 렌즈, inlay hint, 인라인 제안, 고정 줄, blame overlay, AI 편집 미리보기의 검사에 썼습니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 값입니다. '잉크'와 '최고'는 바탕과의 차이입니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 스크롤 막대 자리의 선 (`02`, 1376,300,1396,400) | 잉크 100, 최고 14 | 잉크 98.8, 최고 27.7 | 잉크 97.1, 최고 14 |
| 같은 자리의 위쪽과 커서 표시 (`02`, 1380,95,1400,103) | rows [97,99], columns [1387,1400] | rows [100,103], columns [1386,1400] | rows [97,99], columns [1387,1400] |
| 나눈 편집기의 minimap 아래 본문 (`65`, 776,283,836,330) | 잉크 222.3, 최고 15.7 | 잉크 46.4, 최고 27.7(선만) | 잉크 190.3, 최고 16.3 |
| 같은 편집기의 minimap 왼쪽 (`65`, 760,150,784,280) | 잉크 2.8 | 잉크 94.4(그림자) | 잉크 4.4 |
| 찾기 창 화면의 선 (`46`, 1376,500,1396,600) | 최고 14 | 최고 27.7 | 최고 14 |

- 본문 위쪽 그림자는 `46`의 원본과 10px 스크롤한 native(`marks-scroll-shadow`)의 292,92,332,108을 16배로 확대해 보았습니다(`compare/marks-shadow.png`). y 97에서 시작해 아래로 옅어지는 모양이 같습니다. 두 캡처의 스크롤 값이 달라 숫자로 비교하지 않았습니다.
- `70`의 원본은 스크롤 막대 자리의 선과 커서 표시가 모두 없습니다. 그 canvas가 아직 그려지지 않은 때의 캡처로 보고 비교에서 뺐습니다.
- 렌즈 글자는 실제 rust-analyzer로 찍은 `marks-rust6-idle`과 `marks-rust6-scroll`에서 보입니다.
- AI 편집 칸은 실제 앱에서 ⌘I만 눌러 배율 2로 찍었습니다(`marks-ai-input`). 칸 하나에 안내 글만 있고 대상 줄의 바로 위에 붙습니다. 생성 중과 미리보기, 제안 도구 줄은 캡처가 없고 하네스의 도형으로만 확인했습니다. snippet 표시와 가로 스크롤은 11절에서 찍어 쟀습니다.

## 5. 원본과 다르게 둔 점

- 현재 줄 띠, 줄 전체 배경, 진단 밑줄은 minimap 왼쪽에서 끝납니다(앞 묶음의 메인 결정과 기존 동작). 원본은 이것들도 minimap 아래로 10% 비칩니다.
- 제안 도구 줄의 화살표와 더 보기 아이콘은 16px 상자의 가운데에 둡니다. 원본은 `border-box`에 여백 3px이 있어 그림이 상자 오른쪽으로 3px 넘칩니다.
- 더 보기 메뉴(12px, 모서리 3px)는 전문에 없어 그대로 두었습니다.
- 제안 코드가 편집기의 가장 긴 줄보다 길어도 가로 스크롤 범위를 늘리지 않습니다(기존 동작).

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| `ai_edit의_마우스_수락은_…`, `completion_상세_본문_글자는_…` | 취소 단추의 글 `common.cancel` | `×` | `ai-inline-edit.ts` 95 |
| `inline_suggest_toolbar는_hover_지연_뒤_…` | 글 하나 `⌘→` | `⌘`와 `→` | `keybindingLabel.js` `renderChord` |
| `편집기_기본_색은_…` | 토큰 11개 | `app.shadow`를 더해 12개 | `theme.ts` 178 |
| `네_variant와_모든_size는_…`(이름도 바꿈) | 크기 4개, 모서리 6 | `Plain`을 더하고 모서리 4 | `ai-inline-edit.ts` 91-107 |

`EditorMinimapColors::shadow`를 지워 검사 2곳의 구성에서도 뺐습니다. `ED/tests/decoration.rs`는 새 필드 `outline`을 채웠습니다.

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 렌즈, minimap 아래 본문과 그림자, minimap이 꺼진 긴 줄, 가로 스크롤 2개, 스크롤 막대 자리의 선, 본문 위쪽 그림자, 외곽선, 실제 앱의 snippet 표시, AI 편집 칸 4개, 도구 줄, 새 파일 탭.
- 실제 앱의 snippet 검사는 처음에 자리 두 개를 기대했습니다. Emmet은 마지막 자리를 끝 자리로 바꾸므로 기대값을 자리 하나와 외곽선으로 바로잡았습니다. 제품이 틀린 것이 아니었습니다.
- 새 파일 탭은 적재 중의 회전 표시에서 실패한 것까지 보았습니다. 오류 화면 부분은 고친 뒤에 처음 실행했습니다.
- 실패 기록이 없는 검사: inlay hint, 인라인 제안, 고정 줄, blame overlay가 보이는지 보는 검사는 렌즈를 고친 뒤에 처음 실행해 통과했습니다. 이 글들이 전부터 배경보다 나중에 그려졌다는 것은 코드로 본 판단입니다. `plain_size는_…`와 peek 본문의 snippet 검사도 구현 뒤에 썼습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-32`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection --no-fail-fast`(필터 없음) | 1,368개 통과, 실패 0 |
| editor `cargo test --no-fail-fast` | 498개 통과, 실패 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 lib, 앞 묶음의 필터 + `minimap scroll snippet inline ai_edit overview code_lens completion file_loading 새_파일` `--test-threads=2`(휴지통 3개 제외) | 735개 통과, 1개 실패 |
| 위에서 실패한 `editor_drag_drop_tests`만 다시 실행 | 4개 통과 |
| 앱 lib `--features inspection` `emmet code_lens inlay ai_edit snippet minimap typescript` | 94개 통과, 실패 0 |
| 취소 단추에 말풍선을 더한 뒤 앱 lib `ai_edit string_audit completion snippet minimap code_lens` | 154개 통과, 실패 0 |
| UI·editor·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| UI·editor·앱 `cargo fmt -- --check` | 종료 0 |

- 실패 1개는 `+[NSFont monospacedSystemFontOfSize:weight:]`가 NULL을 돌려준 panic입니다. 이 묶음의 코드가 아니며, 같은 글이 `2026-12-01-native-lane-boundary-2-area-panels.md`와 `2026-12-16-native-lane-fix-desktop-19-windows-tabs.md`에 있습니다. 단독 재실행에서 통과해 흔들림으로 봅니다.
- 실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `taide-remote-web` wasm check(crate가 지워짐), GUI, 실제 AI 호출.

## 9. 사용자 실기

- [ ] Rust 파일의 렌즈 글자가 보이고, 올리면 색이 바뀌며, 누르면 참조·구현이 열리는지
- [ ] 레티나에서 minimap 오른쪽 세로선의 굵기와 진하기
- [ ] 긴 줄이 minimap 아래로 옅게 이어지고, 스크롤하면 breadcrumb 아래에 그림자가 생기는지
- [ ] ⌘I → 지시 입력 → 생성 중(고리, ×) → 거절·적용. 칸이 고치려는 줄을 덮지 않는지
- [ ] AI 제안에 포인터를 올렸을 때 도구 줄의 글자 크기와 키 상자
- [ ] 함수 완성을 받아들인 뒤 다음 자리와 끝 자리 표시, 밝은 테마의 색

## 10. 테스트 부채

- 밝은 테마의 snippet 색: 값만 원본에서 옮겼고 검사는 어두운 테마만 봅니다. 밝은 테마의 표시가 지적되면 검사를 더합니다.
- AI 편집 단추의 키보드 초점 테두리: 공용 함수를 부르는 것까지만 확인했습니다. ⌘I를 키보드로 쓸 때 취소·적용에 테두리가 보여야 합니다.
- AI 편집의 생성 중·미리보기, 제안 도구 줄, 새 파일 탭의 적재 화면: 자동 검사는 도형의 값만 봅니다. 화면 캡처와 원본 대조가 없습니다. 9절의 실기에서 어긋남이 지적되면 그 상태를 찍어 비교합니다.

## 11. 리뷰 반영(2026-12-23)

차단 항목은 없었습니다. 본문 묶음의 처리와 검증 결과는 `2026-12-23-native-lane-fix-desktop-32-body.md` 12절에 함께 적었습니다.

### 과대 판정: 캡처 없이 fixed였던 항목

원본 캡처에는 이 여섯 상태가 하나도 없고, 원본 앱을 다시 실행하는 것은 이 lane에서 허용되지 않습니다. 그래서 native로 찍을 수 있는 둘은 원본 코드에서 계산한 값과 비교했고, 찍을 수 없는 넷은 partial로 낮췄습니다. 네 항목의 구현과 자동 검사는 그대로입니다.

| id | 판정 | 이유 |
| --- | --- | --- |
| editorMarks-5 | fixed | 아래 표 |
| editorMarks-14 | fixed | 아래 표 |
| editorMarks-11, -15 | partial | 생성 중과 미리보기는 AI 공급자의 응답이 있어야 나옵니다. 실제 AI 호출과 네트워크는 금지입니다. |
| editorMarks-12 | partial | 도구 줄은 AI 인라인 제안에만 뜹니다. 일반 완성의 미리보기(`editorSuggestPreview`)로 시도했지만 뜨지 않았고, 코드도 완성 목록이 열린 동안에는 숨깁니다. |
| editorMarks-16 | partial | 적재가 몇 프레임 만에 끝나 시나리오로 잡기 어렵다고 보고 시도하지 않았습니다. 오류 화면도 찍지 않았습니다. |

| 자리(캡처, 배율 1) | 원본 코드에서 계산한 값 | native 캡처에서 잰 값 |
| --- | --- | --- |
| 끝까지 가로 스크롤한 줄의 오른쪽 끝(`fix-long-right`, 줄 폭 2,387.1) | 내용 폭 934 = 1400 - 346 - minimap 120. 스크롤 폭 = 올림(2,387.1) + 4 x 7.83 + 14 = 2,433.3. 줄 끝 x = 1,233.8 (`viewLayout.js` 212-229, `viewLines.js` 539) | 1,233.8 |
| snippet의 지금 자리에 `xyz`를 친 뒤(`fix-snippet-filled`) | 세 글자 416.4~439.9, 줄 높이 전체, 현재 줄 `#313244` 위의 `rgba(124,124,124,.3)` = `#474855` | columns [416,440], 색 `#474854` |
| 빈 끝 자리의 외곽선(`fix-snippet-empty`) | `#525252`, x 525~527, 줄의 위아래로 1px씩 y 116~138 (`snippetSession.css`) | columns [525,527], y 116~138, `#525252` |

### 캡처로 새로 찾은 결함

- **seen-2 배율 1에서 빈 끝 자리의 외곽선이 아래로 1px 더 나옴**: fixed. 처음 잰 값은 y 116~139였습니다. egui 0.36.2의 `tessellate_rect`는 폭이 2px 이하인 사각형을 선분으로 그리는데, 가로 2px·세로 1px 조각은 선분의 두 끝이 같은 화소로 반올림돼 2px 높이로 번집니다. 세로 선을 줄 위아래 1px까지 한 번에 그리고 폭이 0인 가로 선은 빼도록 바꿨습니다(`UI/editor-paint.rs` `range_overlay`). 배율 2에서는 전부터 맞았습니다. 검사 UI `빈_범위의_외곽선은_배율_1에서도_…`(고치기 전 41.5 대 40.5로 실패).
    - 기존 검사 `장식의_외곽선은_원본_css_outline처럼_…`의 사각형 개수 기대값을 8에서 6으로 바꿨습니다. 같은 테두리를 더 적은 조각으로 그리기 때문이고, 테두리의 바깥 상자와 넓이 단언은 그대로입니다.

### 비차단

| 지적 | 처리 | 검사 |
| --- | --- | --- |
| AI 편집 칸의 자리 계산이 `place_overlay`와 중복이고 편집기 기준 한계가 없음 | 맞습니다. 새 함수를 지우고 `place_overlay(OverlayBounds::Page)`를 씁니다. 가로로 스크롤한 오른쪽 pane에서 칸이 옆 pane 위로 멀리 가지 않고, 위아래 모두 모자라면 대상 줄을 덮지 않고 위에 둡니다. | UI `ai_edit의_칸은_원본_content_widget처럼_편집기_왼쪽_끝을_…`, `…_위아래_모두_모자라면_…`(둘 다 고치기 전 실패) |
| Always Show Toolbar에서 조합 중 도구 줄만 남음 | 맞습니다. 조합 중에는 제안 글과 함께 숨기고 끝나면 돌아옵니다. | UI `inline_suggest_toolbar는_조합_중에_…`(고치기 전 실패) |

고친 뒤 앞 묶음의 캡처를 다시 찍었습니다. `65`의 minimap 아래 본문은 잉크 190.3, 최고 16.3으로 4절과 같고, AI 편집 칸의 입력 상태는 대상 줄 바로 위 그대로입니다.
