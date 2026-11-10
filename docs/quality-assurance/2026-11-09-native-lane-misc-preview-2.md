# native lane misc — preview 2차 묶음(editor-72, preview-5)

> 작성일: 2026-11-09 · lane misc(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc`, 브랜치 `lane/misc`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc`)
> 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.8·3.13절, `06-decisions.md` 6.2절 결정 7 A, `30-pending-permissions.md` P10·P23, 1차 기록 `2026-11-09-native-lane-misc-preview.md`.
> 시작 시 `git status`는 깨끗했습니다(앞 묶음의 미커밋 변경 없음).

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-72 | partial | partial | 결정 7 A 잔여 중 혼합 inline code 줄 조각(slice), 중첩 code 박스, raw `input`, `details`/`summary`를 구현했습니다. 남은 것: 표 AccessKit Table/Row/Cell(vendored egui 변경 결정 필요) |
| preview-5 | partial | partial | HTML 외부 수정 뒤 새 요청이 새 내용 바이트를 응답하는지 실제 helper 실행 파일 통합 검사로 확인했습니다(코드 결함 없음). 남은 것: 앱 안 삭제(P10 휴지통) |

## 2. 원본 동작 근거

- 표시 클래스: `src/features/editor/markdown-preview.tsx` 9줄 `[&_code]:rounded [&_code]:bg-app-sidebar-item-hover [&_code]:px-1 [&_code]:py-0.5`(가로 4px·세로 2px·반지름 4px), 컨테이너 `text-sm`(14px, 줄 높이 20px), `[&_p]:my-2 leading-relaxed`(22.75px). 갱신은 `dangerouslySetInnerHTML`(33줄)이라 html 문자열이 바뀔 때마다 DOM 전체가 새로 만들어집니다.
- 혼합 code 줄 조각: CSS 2.2 10.6.1·10.8.1(인라인 비대체 상자의 세로 padding·배경은 글꼴 content area 기준이고 line box 높이에 영향이 없음), CSS Fragmentation `box-decoration-break` 초기값 `slice`(줄마다 배경 조각, 왼쪽 padding·둥근 모서리는 요소가 시작하는 조각, 오른쪽은 끝나는 조각에만). 줄 끝 soft wrap의 공백은 칠하지 않습니다.
- 중첩 code: 같은 `[&_code]` 규칙이 안쪽 `code`에도 적용되어 바깥 상자 안에 안쪽 상자(각자 좌우 4px padding)가 그려집니다.
- raw `input`: DOMPurify 3.4.8 기본 허용에 `input`과 `type`·`value`·`placeholder`·`size`·`checked`가 있습니다. Tailwind preflight(`/Users/hyunseokbyun/development/TAIDE/node_modules/tailwindcss/preflight.css`) 7-19(`*{margin:0;padding:0;border:0 solid}`), 243-257(`button,input{font:inherit;color:inherit;border-radius:0;background-color:transparent}`), 377-381(button 계열 `appearance: button`), 287-301(placeholder 색 = 글자색 50%, Safari 17+ 조건). WebKit은 text field·button에 작성자 배경·테두리가 있으면 기본 모양을 끄고(`RenderTheme::isControlStyled`) checkbox·radio는 그대로 둡니다. text field 폭은 `size`(기본 20, 0 이하·무효는 20) × 평균 글자 폭, password 값은 U+2022로 가립니다(UA `-webkit-text-security: disc`), `type=hidden`은 표시하지 않습니다.
- `details`/`summary`: preflight 194-195 `summary{display:list-item}`, WebKit UA `details > summary:first-of-type { display:list-item; list-style: disclosure-closed inside }`, `details[open] > summary:first-of-type { list-style-type: disclosure-open }` → 표식은 CSS Counter Styles의 `▸ `(U+25B8)·`▾ `(U+25BE). 접히면 첫 summary 외 내용은 숨고, summary 클릭으로 토글, 위 갱신 방식 때문에 내용이 바뀌면 `open` 속성 상태로 돌아갑니다. `details`·`summary`는 margin이 없어 본문 첫 `p`의 8px만 summary와 본문 사이에, 마지막 `p`의 8px은 다음 형제 margin과 상쇄됩니다.
- preview-5: 11 문서 3.13 (b)(`src/app/providers/ipc-sync-provider.tsx` 489-496 외부 변경 무효화 → 다시 읽음).

## 3. 구현

1. ED 공개 타입(`native/taide-native-editor/src/documentation.rs`): `Span.code_parent: Option<usize>`(바로 바깥 `code` 요소 식별자), `Inline::Input { kind, checked, value, placeholder, size }`, `InputKind { Text, Button, Checkbox, Radio }`, `Block::Details { summary, body, open }`. 동결 remote-web은 이 타입을 미러하지 않아(`rg "Span|Block::|Inline::" native/taide-remote-web/src` 결과 없음) Wasm check로 컴파일만 확인했습니다.
2. parser(`native/taide-native-app/src/editor-markdown-html.rs`)
    - `code`를 만나면 현재 요소를 `code_parent`로 넘기고 새 식별자를 발급합니다. 같은 span 병합 조건에 `code_parent`를 더했습니다.
    - `input`: `input()`이 종류·값·placeholder·size를 만들고 hidden은 버립니다. 목록 항목의 작업 checkbox(`checkbox()`가 고른 노드)는 `is_task_checkbox`로 걸러 `ListItem.checked` 하나로만 남깁니다. 처음 DOM에서 노드를 떼는 방식은 바깥 `children_it` 순회 중 `RefCell already borrowed` panic이 나서(첫 실행 5건 실패) 노드 id 비교로 바꿨습니다.
    - `details`: `BLOCK_TAGS`·앵커 블록 목록에 추가, 첫 `summary` 자식을 summary 인라인으로, 나머지 자식을 본문 블록으로 만듭니다(그 summary는 `anchored_blocks`에서 건너뜀).
3. UI(`native/taide-native-ui/src/`)
    - 새 `editor-markup-code.rs`: 미리보기 code 요소를 Frame 자식 Ui 대신 문단 흐름 안에서 그립니다. 시작·끝에 4px 공간을 두고, 각 span label을 egui `Label`의 wrap 배치와 같은 job(`wrapped_galley`)으로 미리 계산해 행마다 글꼴 content area(`font_ascent`·`font_height`, line height 아님)를 모읍니다. 줄마다 합친 조각에 세로 2px을 더하고 첫 조각만 왼쪽 4px·nw/sw 반지름, 마지막 조각만 오른쪽 4px·ne/se 반지름을 줍니다. 배경은 글자 앞에 예약한 shape 자리(`Shape::Noop` → `set`)에 넣고, 조각이 하나면 `Shape::Rect`, 여럿이면 `Shape::Vec`입니다. 중첩 요소는 재귀로 그리고 그 조각을 바깥 요소의 줄 조각에 포함합니다.
    - `editor-markup.rs`: `inlines`의 Text 처리를 `span_text`·`show_span`으로 나눠 code 요소와 일반 span이 같이 쓰고, Frame 두 경로(묶음 Frame, 단일 span Frame)를 지웠습니다. `input()`·`input_width()`: text는 `size` × '0' 폭, button은 값 글자 폭, 둘 다 배경·테두리 없이 글자만(placeholder는 50%), checkbox·radio는 비활성 egui 위젯(미리보기에서는 작업 목록과 같은 13px). AccessKit은 TextInput(value·placeholder)·Button(label)·CheckBox·RadioButton, 모두 disabled. 일반 hover 표시의 `Block::Details`는 summary와 `open`일 때 본문을 정적으로 그립니다.
    - `editor-markup-preview.rs`: `Block::Details` 렌더(표식 + summary를 줄 높이 20px로, summary 영역 클릭으로 토글하고 repaint 요청, 펼치면 본문 첫 margin을 둔 뒤 끝 margin은 다음 형제와 상쇄). 펼침 상태는 details Ui id의 egui temp 데이터 `(문서 fingerprint, 펼침)`이고, `show()`가 문서에 details가 있을 때만 `egui::Id::new(&document.blocks)`를 UiStack tag로 걸어 fingerprint가 바뀌면 `open` 속성으로 돌아갑니다(이 구현은 옛 fingerprint 항목을 지우지 않아 "현재 fingerprint와 다른 상태는 무시"만 성립했고, 옛 내용 복귀·탭 전환·미리보기 토글 뒤에는 펼침이 되살아났습니다. 7절에서 수정). 폭 계산(`inline_widths`)은 중첩 요소마다 시작 여백을 한 번씩 세고 input 폭을 더합니다.
    - `editor-markup-flow.rs`(edges·has_content), `editor-markup-aligned.rs`(input은 일반 경로로), `editor-markup-table.rs`(이미지 metric)에 새 변형을 더했습니다.
4. 앱의 나머지 match: `editor-markup-autolinks.rs`·`editor-documentation-images.rs`(details summary·본문 순회), `editor-markup.rs`(hover markdown alt 문자열, `code_parent: None`).
5. 실제 앱 경로: `main.rs` → `NativeApplication` → 편집기 탭 본문 → `editor_markdown::State::show` → `show_preview_blocks` → `preview::show` → `flow_blocks_with_prefix`(details) / `inline_contents` → `inlines` → `code::show`·`input`. `[A]`가 이 경로로 실행됩니다.
6. preview-5: 결함이 없어 제품 코드는 그대로이고 통합 검사만 추가했습니다(`native/taide-native-app/tests/preview-web-refresh.rs`).

## 4. 검증(실제 실행)

| 명령(요지, 모두 `--locked --offline --target-dir …/targets/misc`) | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test editor-markup-preview 미리보기_줄을_넘는`(구현 전) | 1 실패: 배경이 `[[29.7 8.5] - [383.2 81.5]]` 상자 1개(조각 0개 분리) |
| UI `cargo test --features native-host,inspection --test editor-markup-preview` | 31 통과(새 4건 포함). 중간 1회는 line height 기준 배경이 다음 줄 배경과 겹쳐 실패 → content area 기준으로 고친 뒤 통과 |
| UI `cargo test --features native-host,inspection --test editor-documentation --test editor-completion` | 35 + 13 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | exit 0, 기존 경고 `tests/workbench.rs:1880` 1건 |
| 앱 `cargo test --lib -- markdown --test-threads=2` | 첫 실행 5 실패(DOM 노드 제거 `RefCell already borrowed`) → 수정 뒤 32 통과(새 `[C]` 3건·`[A]` 1건 포함) |
| 앱 `cargo test --lib -- editor_markup editor_documentation application::preview_tests --test-threads=2` | 33 통과 |
| 앱 `cargo test --lib -- markdown editor_markup editor_documentation application::preview_tests --test-threads=2`(UI 마지막 변경 뒤 최종) | 64 통과 |
| 앱 `cargo test --test preview-web-refresh` | 1 통과 |
| 앱 `cargo check --all-targets` | exit 0, 기존 경고만(vendor `wry-preview`, `is_applying`, `zen.rs` `mut`, `fixture_with_emmet_peek`) |
| editor `cargo check --all-targets` | exit 0, 기존 `tests/document-symbols.rs` deprecated 경고만 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib`(UI 마지막 변경 뒤 재실행) | exit 0, 기존 `browser-editor.rs`·`browser-application.rs` 경고만 |
| `cargo fmt -- --check`(editor·app) | 차이 없음 |
| `cargo fmt -- --check -l`(UI) | `src/diff-view.rs`, `tests/diff-view.rs`만(이 묶음이 바꾸지 않은 git lane 기존 차이) |

새 검사:

- `[U]` `미리보기_줄을_넘는_혼합_code는_줄마다_배경을_나누고_시작과_끝_조각만_여백과_둥근_모서리를_쓴다`: 일반·굵은 span이 섞인 code가 2줄 이상 넘을 때 조각 수 ≥ 2, 첫 조각만 nw·sw 4, 마지막만 ne·se 4, 조각 = 그 줄 글자 content area ± 세로 2px(가로 4px은 첫·끝만), 조각끼리 겹치지 않음, 둘째 줄부터는 문단 왼쪽(앞 글자 "lead"의 왼쪽)에서 시작.
- `[U]` `미리보기_중첩_code는_바깥_상자_안에_안쪽_상자를_그리고_상자마다_시작과_끝에_여백을_둔다`: 배경 2개, 바깥 왼쪽 = 첫 글자 − 4, 안쪽 왼쪽 = 바깥 글자 끝, 안쪽 글자 = 안쪽 왼쪽 + 4, 꼬리 글자 시작 = 안쪽 오른쪽, 바깥 오른쪽 = 꼬리 끝 + 4, 세로 범위 같음, 그리기 순서 바깥 배경 < 안쪽 배경 < 안쪽 글자.
- `[U]` `미리보기_raw_input은_text와_button을_테두리와_배경_없는_상자로_checkbox와_radio를_기본_모양으로_그린다`: 값·placeholder·button 글자에 상자 없음, placeholder 50% 색, TextInput 2개 폭 = size × '0' 폭(20·5), Button label, CheckBox toggled true, RadioButton toggled false, 모두 disabled, 한 줄 유지.
- `[U]` `미리보기_details는_접힌_summary와_펼침_표식을_그리고_클릭으로_토글하며_내용이_바뀌면_open_속성으로_돌아간다`: 접힘 ▸·본문 없음, summary–다음 문단 8px, 클릭 → ▾·본문, summary–본문·본문–다음 문단 각 8px, 같은 내용 재그리기에서 유지, 다시 토글, 내용 변경 시 `open=false`/`true` 각각으로 복귀(다른 내용을 거쳐 처음 내용으로 돌아오는 경로는 없었음, 7절에서 추가).
- `[C]` `중첩_code는_안쪽_요소에_바깥_요소_식별자를_남긴다`(3단 중첩과 형제 요소), `raw_input은_종류별_값과_크기를_보존하고_작업_목록_checkbox는_한번만_표시한다`(size 5·무효 0→20, PASSWORD 대소문자·마스킹, hidden 제외, 작업 목록 checkbox 1개 + raw checkbox 1개), `details는_첫_summary와_나머지_본문과_open_속성을_블록으로_보존한다`.
- `[A]` `실제_markdown_중첩_code_raw_input_details는_원본_상자와_접힘을_그리고_입력하면_open_속성으로_돌아간다`: 실제 파일 열기 → 미리보기 토글 → "inner"를 덮는 배경 2개·"outer "는 1개, text input 값에 상자 없음 → summary 클릭으로 본문 표시·다음 프레임 유지 → 편집기에 글자 입력(지연 갱신 만료) → 새 본문 표시와 함께 접힘 복귀 → undo로 원문, 디스크 원문 불변, 닫기 뒤 작업 0(undo는 편집기 문서 텍스트와 디스크 원문만 단언했고 undo 뒤 미리보기 details 상태는 단언하지 않았음, 7절에서 추가).
- `[통합]` `html_미리보기는_외부_수정_뒤_새_token_요청에서_새_내용_바이트를_응답한다`(`tests/preview-web-refresh.rs`, `CARGO_BIN_EXE_taide-native-app` helper + loopback 서버): 첫 요청 응답 바이트 = 첫 내용, 외부 저장 뒤 옛 URL 403, token+1 요청의 html과 HTTP 응답 바이트가 새 내용이고 옛 내용 없음, 정리 뒤 작업 0.

실패 먼저 확인: slice `[U]`는 구현 전 실행에서 실패를 관찰했습니다. 중첩·input·details `[U]`, `[C]` 3건, `[A]`는 새 공개 타입(`code_parent`, `Inline::Input`, `Block::Details`)이 없어 구현 전에는 컴파일되지 않았습니다(컴파일 실패가 red). preview-5 통합 검사는 기존 동작을 고정하는 검사라 처음부터 통과했습니다.

기존 검사 수정(기대값은 그대로, 측정 방식만): code 글자가 이제 Frame 자식 Ui가 아니라 문단 흐름에 놓여 label galley 시작이 문단 왼쪽이 됩니다. (1) UI `코드_요소의_강조와_링크는_같은_프레임을_공유한다`의 글자 범위를 행 rect(line box) 대신 글자 content area로, (2) 앱 `실제_markdown_같은_문서_앵커는…`의 `text` 도우미를 `Rect::from_min_size(pos, galley.size())`(앞 공백 포함) 대신 `rect_without_leading_space` 합으로 바꿨습니다. 같은 이유로 UI 검사의 Span 전체 literal 3곳에 `code_parent: None`을 더했습니다.

실행하지 않은 것: 앱 전체 lib 검사(메인 병합 때), 휴지통 검사 3개와 `tests/explorer-delete.rs`, 루트 workspace 검사(공용 crate 미변경).

## 5. 원본과 다르게 둔 점(근거)

- text input 폭은 WebKit의 평균 글자 폭·최대 글자 폭 보정 대신 '0' 폭 × size입니다. Safari 글꼴 metric 측정은 사람 실기 범위입니다(11 문서 3.8 (g), P23).
- `submit`/`reset`의 값 없는 기본 글자("Submit"/"Reset")와 summary 없는 details의 기본 글자("Details")는 엔진이 지역화하는 문자열이고 원본 카탈로그 키가 없어 그리지 않았습니다(표식만).
- 코드 요소 시작 직전에서 줄이 바뀌면 시작 4px이 앞 줄 끝에 남고 배경은 다음 줄 글자 왼쪽 4px부터 칠해집니다(브라우저는 padding이 글자와 함께 다음 줄로 감). `code` 안의 `br`은 두 묶음으로 나뉘어 각각 양끝 여백을 가집니다.
- 첫 summary가 아닌 `summary`는 인라인 글자로 흐릅니다. summary 안 링크를 눌러도 토글됩니다(브라우저는 링크만 따라감).
- input은 결정 7 A대로 비활성(값 입력·선택 불가)입니다.
- egui는 줄 높이가 글꼴 높이보다 크면 글자를 행 위쪽에 둡니다(epaint `text_layout.rs` 977-984, 브라우저는 위아래 반씩). code 배경은 글자 content area를 따라가므로 글자와는 맞습니다. 이 기존 배치 차이는 이번 범위 밖이라 바꾸지 않았습니다.
- 바뀐 결과: 예전 Frame은 code가 있는 줄을 4px 높였고 배경이 줄 높이 + 4px이었습니다. 지금은 CSS 10.6.1대로 줄 높이가 그대로이고 배경은 content area + 4px입니다.

## 6. 남은 범위

- editor-72: 표 AccessKit Table/Row/Cell. 표는 `egui::Grid`로 그려 행 Ui가 없고 vendored egui의 `Context::register_accesskit_parent`가 `pub(crate)`라 Row 노드를 셀의 부모로 둘 수 없습니다. 표를 행 단위 Ui로 다시 짜거나 vendored egui를 바꾸는 결정이 필요합니다. 그 외 비대상(결정 7 A): 임의 CSS·SVG·MathML·audio/video·counter.
- preview-5: 앱 안 삭제(`crates/taide-file/src/service.rs`의 `trash::delete`, P10 허락 전 검사 안 함).
- 실기(P23): 실제 창의 픽셀 비교와 Safari 기대값 측정.

## 7. 수정(리뷰 반영, 2026-11-09)

리뷰의 차단 1건(details 펼침 상태가 되살아남)과 과대 판정 2건을 실제 코드로 확인했고 셋 다 맞았습니다. 비차단 9건 중 summary 클릭 영역·키보드·AccessKit, 동결 미러 두 명령, 기능표 행 모순은 처리했습니다. 나머지는 7.5에 적었습니다.

### 7.1 결함과 원본 근거

- 결함: `native/taide-native-ui/src/editor-markup-preview.rs`의 Details 분기(수정 전 784~787줄)는 저장된 `(fingerprint, 펼침)`이 현재 fingerprint와 다를 때 읽기에서만 무시하고, 지우거나 덮어쓰지 않았습니다. 그래서 세 경우에 펼침이 되살아났습니다. (1) 펼침 → 입력(fpB, 접힘) → undo(fpA) (2) 같은 pane에서 details가 없는 탭을 거쳐 돌아옴 (3) 미리보기를 껐다 켬.
- 원본: `src/features/editor/markdown-preview.tsx` 33줄의 `dangerouslySetInnerHTML`은 html 문자열이 바뀔 때마다 DOM을 새로 만듭니다(React는 `__html`이 같으면 DOM을 건드리지 않음). `src/widgets/editor-pane/editor-pane.tsx` 501~508줄 `{showPreviewPanel && (...)}`은 미리보기를 끄면 `MarkdownPreview`를 unmount합니다. `src/widgets/editor-area/pane-node-view.tsx` 178~180줄의 `EditorPane`에는 탭 key가 없습니다. 같은 pane에서 탭을 바꾸면 html prop만 바뀌므로, 내용이 다르면 DOM을 새로 만들고 markdown이 아닌 탭이면 미리보기를 unmount합니다. 어느 경우든 돌아오면 `open` 속성 상태입니다.

### 7.2 수정

- 펼침 상태를 `DetailsState { document: 문서 fingerprint, pass: 마지막으로 그린 egui pass 번호(`cumulative_pass_nr`, viewport별), is_open }`로 바꾸고 details를 그릴 때마다 덮어씁니다. 저장된 fingerprint가 현재와 같고 직전 pass나 현재 pass에 그렸을 때만 상태를 이어 씁니다. 그 밖의 경우(내용 변경, 옛 내용 복귀, 탭 전환으로 그 자리에 details가 없던 pass, 미리보기 끔, 오류 표시)에는 `open` 속성으로 시작합니다. 이는 "DOM이 살아 있는 동안만 상태가 유지된다"는 원본 수명과 같습니다. 같은 내용의 다른 탭으로 바꾸면 상태가 이어지는데, 원본도 html이 같으면 DOM을 유지하므로 같습니다.
- summary 클릭 영역: preflight 194-195 `summary{display:list-item}`은 블록이라 원본은 줄 전체를 클릭할 수 있습니다. 상호작용 영역을 summary 글자 영역과 같은 줄의 컨테이너 폭(`ui.max_rect()` 가로 범위)의 합집합으로 넓혔습니다.
- 키보드: egui `Sense::click()`은 이미 focus 대상입니다. focus 상태에서 누른 Enter/Space가 click으로 들어오므로 별도 코드 없이 토글됩니다(아래 `[U]`로 확인).
- AccessKit: summary 노드에 `Role::DisclosureTriangle`, label(summary의 글자 span을 이어 붙인 값), `expanded`(이번 프레임에 그린 상태)를 지정했습니다. WebKit macOS 역할 대응(Summary → AXDisclosureTriangle, AXExpanded)을 따랐습니다. 다만 WebKit 원문은 저장소에 없어 이번에 직접 대조하지 못했고, 실기 확인은 P23 범위입니다.
- 클릭한 프레임은 이전처럼 이전 상태로 그리고 repaint를 요청합니다. 그래서 표식과 본문은 다음 프레임에 함께 바뀝니다.

### 7.3 검증(실제 실행)

| 명령(요지, 모두 `--locked --offline --target-dir …/targets/misc`) | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection --test editor-markup-preview 미리보기_details`(새 검사 2건 추가 직후, 수정 전) | 3건 중 2 실패: 상태 검사는 "returning to the earlier content restores open=false"에서, summary 검사는 DisclosureTriangle 노드 0개에서 실패 |
| 같은 명령(수정 뒤) | 3 통과 |
| UI `cargo test --features native-host,inspection --test editor-markup-preview` | 33 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | exit 0, 기존 경고 `tests/workbench.rs:1880` 1건 |
| 앱 `cargo test --lib -- 실제_markdown_중첩_code_raw_input_details --test-threads=2` | 첫 실행 1 실패. undo 뒤 접힘 단언은 통과했고, 다시 펼치려는 클릭이 입력 때 열린 completion 목록(Tooltip layer `completion-list`)에 가려 본문이 보이지 않았습니다(임시 진단 출력으로 `layer_id_at`을 확인한 뒤 진단 출력은 지움). 제품 결함이 아니라 검사 순서 문제라 Escape로 목록을 닫고 그 위치가 Tooltip layer가 아님을 단언하도록 고친 뒤 1 통과 |
| 앱 `cargo test --lib -- markdown editor_markup editor_documentation application::preview_tests --test-threads=2` | 64 통과 |
| 앱 `cargo check --all-targets` | exit 0, 기존 경고만 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | exit 0, 기존 `browser-editor.rs`·`browser-application.rs` 경고만 |
| remote-web `cargo check --tests --features inspection`(11 문서 0.3의 8번, 1차에서 빠진 것) | exit 0 |
| remote-web `cargo check --lib --features canvas --target wasm32-unknown-unknown`(같은 8번) | exit 0 |
| `cargo fmt -- --check`(앱) | 차이 없음 |
| `cargo fmt -- --check -l`(UI) | `src/diff-view.rs`, `tests/diff-view.rs`만(이 묶음이 바꾸지 않은 git lane 기존 차이) |

새 검사와 보강:

- `[U]` `미리보기_details_펼침은_다른_내용이나_미리보기를_그리지_않은_프레임을_거치면_open_속성으로_돌아간다`: 펼침 → 다른 내용 → 처음 내용이면 접힘, 펼침 → details 없는 문서(탭 전환) → 처음 내용이면 접힘, 펼침 → 미리보기를 그리지 않은 프레임 → 처음 내용이면 접힘.
- `[U]` `미리보기_details_summary는_줄_전체_클릭과_키보드로_토글하고_접근성_펼침_상태를_알린다`: DisclosureTriangle 노드 1개, label "Summary line", expanded false. summary 글자 오른쪽(화면 오른쪽 끝에서 2px 안쪽)을 클릭하면 펼치고 expanded true. Tab으로 focus한 뒤 Enter를 누르면 접히고 expanded false.
- `[A]` `실제_markdown_중첩_code_raw_input_details는…`에 덧붙임: undo 뒤 지연 갱신 만료 → "intro" 표시·"Body text" 없음. 이어서 Escape(completion 닫기) → summary 클릭으로 펼침 → 미리보기 끄기·켜기 → summary 표시·"Body text" 없음. 실제 경로는 3절 5번과 같습니다.

실패 먼저 확인: UI 두 검사는 수정 전 실패를 관찰했습니다. `[A]`의 추가 단언은 UI 수정 뒤에 넣었으므로 수정 전 실패는 관찰하지 않았습니다(같은 원인은 UI 검사가 수정 전 실패로 재현).

실행하지 않은 것: 앱 전체 lib 검사(메인 병합 때), 휴지통 검사 3개와 `tests/explorer-delete.rs`.

### 7.4 과대 판정 정정

- 3절, 기능표, 11 문서 3.8의 "문서 내용이 바뀌면 `open` 속성으로 복귀"는 수정 전 구현에서 한 방향(A→B)만 맞았습니다. 3절에 정정 문구를 달았습니다. 7.2 수정 뒤에는 옛 내용 복귀, 탭 전환, 미리보기 토글까지 성립합니다(7.3의 `[U]`·`[A]`).
- 4절 `[A]`의 "undo"는 편집기 텍스트와 디스크만 단언했다는 사실을 4절에 적었습니다. undo 뒤 미리보기 상태 단언은 7.3대로 추가했습니다.
- 기능표 editor-72 행의 앞쪽 미완료 목록(배치 23 문장, 1차 misc 문장)이 행 끝의 "남은 것"과 모순되었습니다. 두 문장에 현재 상태를 표시했습니다.

### 7.5 원본과 다르게 둔 점과 남은 범위

- 키보드: WebKit summary는 Space를 놓을 때 토글하지만, egui 일반 click 위젯은 누를 때 토글합니다. 키보드 focus 표시(WebKit focus ring)는 그리지 않습니다. details 자체의 group 노드는 만들지 않았습니다.
- 사용자가 토글한 상태가 아니라 `open` 속성만 보는 곳이 남아 있습니다: 표 셀 폭(`block_widths`), 첫 baseline, `flow::edges`(컨테이너 끝 margin 상쇄). 최상위 흐름은 실제 상태로 다음 형제 margin을 정하므로, 영향은 목록·인용·표 안의 details를 토글했을 때 몇 px입니다. 또 접힌 details의 본문 폭이 표 셀 폭 계산에 들어갑니다(브라우저는 접힌 본문을 그리지 않아 폭에서 뺍니다). 표 셀 안 details를 토글한 뒤의 행 높이는 검사하지 않았습니다. 폭 계산은 Ui id 없이 도는 순수 함수라 상태를 넘기려면 구조를 바꿔야 해서 이번 범위에서 뺐습니다.
- details가 있는 문서에서는 fingerprint(`egui::Id::new(&document.blocks)`)와 `has_details`가 매 프레임 전체 블록을 순회합니다. `Source::render` 때 한 번 계산해 넘기려면 공개 함수 `show_preview_blocks`나 `RichDocument`를 바꿔야 해서 이번에는 하지 않았습니다(비용 측정 없음).
- `code::wrapped_galley`는 egui `Label::layout_in_ui`의 줄바꿈 분기(wrap mode Wrap, 가로 wrap 배치, 유한 폭)를 전제합니다. 현재 미리보기 경로는 모두 `horizontal_wrapped`와 유한 폭(ScrollArea::both의 내부 폭)이라 조건이 맞습니다. 다만 egui 내부 구현에 결합된 위험은 남습니다.
- `code::parents`는 글자 span에서만 부모 관계를 모읍니다. 그래서 직접 글자가 없는 중간 code(`<code><code><code>x</code></code></code>`)가 chain에서 빠져 상자가 2개로 그려집니다(사용 빈도가 낮아 고치지 않음).
- ▸(U+25B8)·▾(U+25BE)는 Proportional 패밀리 글리프를 쓰고, `[U]`는 문자열만 확인합니다. 글리프 누락 여부는 실기(P23) 항목입니다.
- `tests/preview-web-refresh.rs`는 `preview-web-served.rs`의 도우미를 복제했습니다(통합 검사 crate 사이에 공유 모듈이 없음). 고치지 않았습니다.
- 그대로 남은 것: 표 AccessKit Table/Row/Cell(vendored egui 결정 필요), preview-5 앱 안 삭제(P10), 실기(P23).
