# native lane misc — preview 묶음(editor-72, preview-5)

> 작성일: 2026-11-09 · lane misc(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/misc`, 브랜치 `lane/misc`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/misc`)
> 근거: `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.8·3.13절, `06-decisions.md` 6.2절 결정 7 A, `30-pending-permissions.md` P10.
> 시작 시 `git status`는 깨끗했습니다(앞 묶음의 미커밋 변경 없음).

## 1. 대상 ID와 판정

| ID | 이전 | 이번 | 요약 |
| --- | --- | --- | --- |
| editor-72 | partial | partial | 결정 7 A 목록 10개 중 `br`(결함 수정)·첫 블록 여백·`a name`/`id` 앵커 이동·목록 AccessKit·`kbd` `[A]` 완료, 문단 안 이미지는 원본 근거로 현행 일치 확인. 남은 것: 혼합 inline code 줄 조각, 중첩 code, raw `input`, `details`/`summary`, 표 AccessKit |
| preview-5 | partial | partial | HTML 외부 수정 `[A]`, 앱 안 rename 뒤 새 경로 표시·override 이동 `[A]` 추가(코드 결함 없음). 남은 것: 앱 안 삭제(P10 휴지통), HTML 새 내용 바이트 확인(통합 검사 수준) |

## 2. 원본 동작 근거

- 표시 클래스: `src/features/editor/markdown-preview.tsx` 5-22(`px-6 py-4 text-sm`, `[&_p]:my-2 leading-relaxed`, `[&_h1]:mt-4 mb-2`, `[&_h3]:mt-3`, `[&_pre]:my-2`, `[&_hr]:my-4`, `[&_ul]:list-disc`, `[&_li]:ml-5`, `[&_img]:max-w-full`). 스크롤 컨테이너 자신이 `overflow-auto px-6 py-4`입니다.
- Tailwind preflight(`/Users/hyunseokbyun/development/TAIDE/node_modules/tailwindcss/preflight.css`): 7-19 `*{margin:0;padding:0;border:0 solid}`, 214-224 `img…{display:block;vertical-align:middle}`, 230-234 `img,video{max-width:100%;height:auto}`, 243-257 `button,input,…{background-color:transparent;border-radius:0;color:inherit}`, 194-195 `summary{display:list-item}`.
- `br`: 강제 줄바꿈. 연속 `<br><br>`는 빈 줄 상자 하나(줄 높이 = `leading-relaxed` 14px×1.625 = 22.75px)를 남깁니다.
- 첫 블록 여백: preflight가 기본 margin을 0으로 만들고 위 클래스가 다시 줍니다. 컨테이너에 `py-4` padding이 있어 첫 블록 margin은 컨테이너와 상쇄되지 않습니다. 결과(컨테이너 padding 안쪽 기준): `p` 8, `h1`·`h2` 16, `h3` 12, `pre` 8, `hr` 16, `blockquote`는 자기 margin이 없고 `border-left`·`pl-3`만 있어 안쪽 `p`의 8이 위로 겹쳐 8, `table`·`ul`(항목이 단순 글자) 0.
- 앵커: marked 14.0.0(`node_modules/marked/package.json` 5줄)은 제목 id를 만들지 않고, DOMPurify 3.4.8은 `id`·`name`을 남깁니다. 같은 origin의 `#fragment` 클릭은 `src/shared/lib/external-anchor.ts`·`external-link-provider.tsx`가 가로채지 않아 webview 기본 fragment 이동이 됩니다. HTML 표준 "find a potential indicated element": `id`가 같은 요소 먼저, 그다음 `name`이 같은 첫 `a`, 없으면 퍼센트 해독한 값으로 다시, 빈 fragment와 대소문자 무시 `top`은 문서 맨 위, 그래도 없으면 무동작. 이동하면 요소 위 변이 스크롤 영역 위 변에 맞춰집니다.
- `kbd`/`samp`: 결정 7 A(2026-11-02 E2 정정)대로 monospace만, `[&_code]` 박스는 `code`에만.
- 목록 접근성: 브라우저는 `ul`/`ol`을 list, `li`를 listitem으로 노출합니다.
- 문단 안 이미지: preflight 214-224의 `display:block` 때문에 원본에서도 문단 안 이미지는 앞뒤 글자와 다른 줄의 블록으로 놓이고 `max-width:100%`로 폭이 제한됩니다. 11 문서 3.8 표 4행("inline 이미지가 글자 baseline에 붙음")은 preflight를 빠뜨린 서술입니다. 현행 구현(기존 `[U]` `미리보기_문단의_이미지는_앞뒤_텍스트와_독립된_블록으로_표시된다`, `PreviewProvider::image`의 `show_with_max_width(available_width)`)이 원본과 같아 코드 변경 없이 닫습니다.
- preview-5: 11 문서 3.13 (b)(`src/app/providers/ipc-sync-provider.tsx` 489-496 외부 변경 무효화, `src/entities/layout/tab-path-change.ts` 296·316 rename 뒤 탭 경로·override 이동).

## 3. 구현

1. parser(`native/taide-native-app/src/editor-markdown-html.rs`)
    - `Anchors { ids, names }`와 `find(fragment)`(id 먼저, 그다음 `a[name]`). 값은 그 요소를 담은 최상위 블록 index입니다.
    - `anchored_blocks`가 최상위 경로에서만 수집합니다. 블록 태그(`p`, 제목, `blockquote`, `pre`, 목록, `table`, `hr`)는 하위 요소 전체를 그 블록에, wrapper(`div`·`html`·`body` 등)는 자기 id를 첫 블록에 두고 중첩 결과를 offset만큼 옮겨 합칩니다. 인라인 요소는 다음 flush 위치(그 인라인 블록, 공백만이라 버려지면 다음 블록)입니다. `hidden`·제거 태그(`script` 등) 아래는 제외, 같은 값은 문서 순서 첫 요소를 씁니다. 기존 `blocks`는 `anchored_blocks(.., None)` 감싸기라 표·목록 내부 호출은 그대로입니다.
    - base가 없는(untitled) 문서의 `#fragment` 링크는 버리지 않고 그대로 링크로 남깁니다(원본은 untitled에서도 이동).
2. `native/taide-native-app/src/editor-markdown-parse.rs`: `parse_with_anchors`, `pub(crate) use html::Anchors`. `parse`는 검사에서만 쓰여 `#[cfg(test)]`입니다.
3. UI(`native/taide-native-ui/src/editor-markup.rs`, `editor-markup-preview.rs`)
    - 공개 함수 `show_preview_blocks`(최상위 블록 rect 목록, 빈 블록은 `Rect::NOTHING`)를 추가하고 `show_preview`는 이를 감쌉니다. 구조체 literal 소비처를 바꾸지 않는 새 진입 함수입니다(04 문서 3절).
    - `flow_blocks_with_prefix`에 `block_rects` 수집 인자(최상위에서만 `Some`).
    - 목록 블록 Ui에 `Role::List`, 항목 Ui에 `Role::ListItem`(`ui.ctx().accesskit_node_builder(ui.unique_id(), ..)`, `snippet-editor.rs` 735-758 선례).
    - 결함 수정: `inlines`의 `Inline::Break`가 빈 행에서 `end_row`만 해 높이 0인 행이 되어 연속 `<br>`의 빈 줄이 사라졌습니다. 행이 비어 있으면 줄 높이만큼 자리를 잡고 넘깁니다. 같은 함수를 쓰는 일반 hover 표시도 같은 브라우저 의미라 함께 고쳐집니다.
4. 앱(`native/taide-native-app/src/editor-markdown.rs`)
    - `Source`에 `anchors`·`base`(렌더 시점 파일 URL)를 두고 `Source::render`로 처음 렌더와 200ms 지연 갱신을 한 곳에서 처리합니다.
    - `Entry`에 `block_rects`(스크롤 내용 원점 기준 좌표)와 `scroll_request`.
    - `PreviewProvider::open_link`: 대상이 현재 문서와 같은 URL의 fragment면 `editor_documentation::open_link`(같은 파일 열기)로 보내지 않고 `fragment_offset`으로 위치를 구해 다음 프레임 `ScrollArea::vertical_scroll_offset`로 옮깁니다. 위치가 없으면 무동작. 대상 블록이 빈 블록이면 그다음 그려진 블록, 끝 뒤면 마지막 블록 아래 변(ScrollArea가 최대값으로 자름).
    - 실제 앱 경로: `main.rs` → `NativeApplication` → 편집기 탭 본문 → `editor_markdown::State::show` → `show_preview_blocks`(기존 경로, `[A]`가 이 경로로 실행).
5. preview-5: 결함이 나오지 않아 코드 변경은 없고 검사만 추가했습니다(11 문서 3.13 (d)).

## 4. 검증(실제 실행)

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …/targets/misc` | exit 0. 경고는 기존 것만(vendor `wry-preview`, `editor-code-actions.rs` `is_applying`, `zen.rs` `mut`, `fixture_with_emmet_peek`) |
| `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection …` | exit 0. 기존 경고 `tests/workbench.rs:1880` 1건 |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection … --test editor-markup-preview --test editor-completion` | 27 + 35 통과, exit 0 |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml … --lib -- markdown --test-threads=2` | 28 통과, exit 0(실제 App markdown 5건 포함) |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml … --lib -- application::preview_tests --test-threads=2` | 6 통과, exit 0 |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib …` | exit 0(기존 `browser-editor.rs` 경고만) |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | 차이 없음 |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check -l` | `src/diff-view.rs`, `tests/diff-view.rs`만 나옴. 둘 다 이 묶음이 바꾸지 않은 기존 차이(git lane 파일)라 손대지 않았습니다 |

새 검사:

- `[U]` `미리보기_br은_같은_문단의_다음_줄에서_시작하고_연속_br은_빈_줄을_남긴다`: 첫 실행은 `22.75`와 `23.0`의 차이로 실패했습니다. egui가 1 point = 1 pixel에서 행 위치를 물리 픽셀에 맞춘 것이고 브라우저도 장치 픽셀에 맞추므로 기대값을 "CSS 값과 물리 픽셀 1개 이내"로 바꿨습니다. 그 뒤 연속 `br`이 `advance=23 lines=2`(빈 줄 소실)로 실패한 것이 실제 결함이었고 3절 3의 수정 뒤 통과했습니다.
- `[U]` `미리보기_첫_블록은_자기_위_여백만_쓰고_표와_목록은_여백이_없다`: p 8, h1 16, h3 12, pre 8, hr 16, 인용 8, 목록 0, 표 0. 기존 구현이 이미 맞았습니다(처음부터 통과). 11 문서의 "첫 table 위 여백 불일치"는 현재 코드에서 재현되지 않습니다.
- `[U]` `미리보기_목록은_list와_listitem_접근성_역할로_항목을_묶는다`: List 노드 2개(항목 2·1), 직접 자식이 모두 ListItem, ListItem마다 내용 노드.
- `[C]` `앵커는_id를_name보다_먼저_찾고_최상위_블록_위치와_숨김_제외를_보존한다`(parser), `[C]` `같은_문서_fragment는_id_name_퍼센트_해독_top_순서로_블록_위치를_찾는다`(앱 모듈).
- `[A]` `실제_markdown_같은_문서_앵커는_미리보기만_대상_블록으로_scroll하고_kbd는_박스없이_monospace다`: 실제 파일 열기 → 미리보기 토글 → `kbd` 글자 monospace·배경 박스 없음(`code`는 박스 있음) → 링크 클릭 뒤 대상 제목 위 변이 스크롤 영역 위 변과 1pt 안 → `#top` 클릭으로 offset 0 → 열린 파일 수·원문 불변·작업 0.
- `[A]` `실제_app_html_미리보기는_외부_수정_뒤_결과를_무효화하고_새_요청으로_다시_읽는다`: 첫 요청 결과가 정착한 뒤 8프레임 동안 재요청 없음 → 외부 수정 이벤트 → 오류 상태가 지워지고 더 큰 token으로 새 요청 → 다시 정착.
- `[A]` `실제_app_앱_안_이름바꾸기는_미리보기_경로와_override를_옮긴다`: 탭 메뉴 "이름 바꾸기" → 탐색기 입력에 새 이름·Enter(임시 프로젝트 안 실제 rename, 휴지통 미사용) → 탭 경로가 새 이름, 새 경로 이미지 texture가 그려짐, 디스크 바이트 동일 → Editor로 바꿔 둔 다른 PNG를 rename하면 새 경로도 `Surface::Editor`.

실패 먼저 확인의 한계: 앵커 `[C]`·`[A]`는 구현 뒤에 작성했고 구현을 임시로 끄는 편집은 금지라(04 문서 1.3) red를 관찰하지 못했습니다. preview-5 두 검사와 첫 블록 여백·목록 역할 외 검사는 기존 동작을 고정하는 검사입니다.

실행하지 않은 것: 앱 전체 lib 검사(메인 병합 때), 휴지통 검사 3개와 `tests/explorer-delete.rs`, 루트 workspace 검사(공용 crate 미변경).

## 5. 원본과 다르게 둔 점(근거)

- 앵커 이동 단위는 최상위 블록입니다. 목록·인용·표 안쪽 요소의 id는 그 블록 맨 위로 이동합니다(브라우저는 요소 자체). 중첩 경로를 기록하려면 UI가 중첩 블록 rect까지 내보내야 해 이번 범위에서 줄였습니다.
- DOMPurify `SANITIZE_DOM`이 `document`·form 속성과 이름이 겹치는 `id`/`name`(예: `title`, `body`)을 지우는 동작은 재현하지 않았습니다. 지워지는 이름 목록이 엔진 속성에 따라 달라집니다.
- 상대 경로 `other.md#x`는 원본에서 앱 페이지 기준으로 해석되어 webview 자체를 이동시키는 결함이 있습니다. native는 기존대로 파일 기준으로 해석하고, 그 대상이 현재 문서 자신일 때만 미리보기를 스크롤합니다.
- native `PREVIEW_PADDING`은 ScrollArea 밖이라 padding이 스크롤되지 않습니다(원본은 함께 스크롤). 앵커 이동 뒤 요소 위치(스크롤 영역 위 변)는 같습니다. 이 차이는 이번 결정 7 A 목록 밖이라 바꾸지 않았습니다.

## 6. 남은 범위

editor-72(결정 7 A 목록 중):

1. 혼합 inline code 줄 조각: 같은 `code_element`가 줄을 넘을 때 조각별 배경과 시작·끝 조각에만 좌우 padding·둥근 모서리(`box-decoration-break: slice`).
2. 중첩 code 박스: `Span`에 바깥 요소 식별자 추가(ED 공개 타입 변경 → 동결 미러 두 명령 필요).
3. raw `input`: 11 문서 3.8 표 5행의 "브라우저 기본 모양"은 preflight를 빠뜨렸습니다. preflight 7-19(`border:0`)와 243-257(`background-color:transparent`) 때문에 원본의 text·button 계열 input은 테두리·배경 없는 빈 상자(기본 크기 폭)이고, checkbox·radio는 `appearance:auto`라 기본 모양입니다. 새 `Inline` 변형이 필요합니다.
4. `details`/`summary`: 새 `Block` 변형, preflight 194-195 `summary{display:list-item}`의 펼침 표식.
5. 표 AccessKit(Table/Row/Cell): 표는 `egui::Grid`로 그려 행 Ui가 없고, vendored egui의 `Context::register_accesskit_parent`가 `pub(crate)`라 Row 노드를 셀의 부모로 지정할 수 없습니다. 표 렌더를 행 단위 Ui로 바꾸는 작업이 필요합니다(egui vendor 패치는 허용 범위 밖, 04 문서 4절 8번).

preview-5:

1. 앱 안 삭제: native 삭제 경로가 `crates/taide-file/src/service.rs`의 `trash::delete`라 P10 허락 전에는 검사하지 않습니다.
2. HTML 새 내용 확인: lib 검사의 `launch`가 helper 실행 파일로 존재하지 않는 `<임시>/bin/taide`를 넘겨 `preview_web_client::prepare`가 실패하므로 `web_previews.source(path)`가 준비되지 않습니다. 이번 `[A]`는 무효화·재요청까지 확인했고, 새 HTML 바이트가 응답에 실리는지는 `CARGO_BIN_EXE_taide-native-app`을 쓰는 통합 검사(`tests/preview-web-host.rs` 형식) 수준으로 남깁니다.

## 7. 수정(리뷰 반영, 2026-11-09)

리뷰 비차단 항목 두 건을 반영했습니다. 제품 코드 변경은 없고 검사만 바꿨습니다.

### 7.1 preview-5 `실제_app_html_미리보기는_외부_수정_뒤…`의 정착 단언

- 지적: "정착 뒤 8프레임 step 다음 `is_settled`" 단언은 감시자 이벤트가 늦게 오면 흔들릴 수 있음.
- 확인: fixture가 `page.html`을 launch 직전에 쓰므로 그 생성 사건이 감시자에서 늦게 올 수 있고, 오면 `reconcile_previews`(`domains/preview.rs` 449-458)가 결과를 지우고 다시 읽습니다(정상 동작). 탐침으로 정착 직후 `record_change(Modified)`를 넣고 기존 단언을 돌리면 부하가 없을 때는 helper 없는 재읽기가 8프레임 안에 끝나 1 통과했습니다. 즉 실패는 재읽기가 8프레임보다 늦을 때만 나는 시간 의존 위험입니다(탐침 줄은 지웠습니다).
- 수정(`application-preview-tests.rs`): 고정 8프레임 뒤 한 번 보는 대신, 기존 `DEADLINE`(10초) 안에서 `is_settled`가 8프레임 **연속** 참일 때까지 step합니다. 중간에 재요청이 보이면 연속 수를 0으로 되돌립니다. 결과마다 재요청하는 결함이면 연속 8프레임이 나오지 않아 기한 초과로 실패하므로 "변경 없을 때 재요청 없음" 판정력은 유지됩니다. 대기 시간이나 단언을 약화하지 않았습니다.
- 같은 파일의 `record_change`를 보조 창 검사가 쓰도록 `pub(super)`로 바꿨습니다(aux-window QA 7절).

### 7.2 editor-72 앵커 `[A]`의 편집기 scroll 불변 단언

- 지적: 검사 이름은 "미리보기만 scroll"인데 편집기 쪽 scroll이 변하지 않았다는 단언이 없음.
- 수정(`application-markdown-tests.rs`): 링크 클릭 전 그 문서 편집기 view의 `scroll`(`ScrollPosition`)을 기록하고, `#target` 이동 뒤와 `#top` 복귀 뒤 둘 다 같은지 단언합니다(같은 파일의 두 뷰 검사가 쓰는 `store.views().get(..).scroll` 방식과 같음).

### 7.3 검증

| 명령(요지) | 결과 |
| --- | --- |
| 앱 lib `-- application::preview_tests::실제_app_html_미리보기는_외부_수정_뒤 --test-threads=2`(탐침: 정착 직후 늦은 `Modified` 사건 + 기존 고정 8프레임 단언) | 1 통과(유휴 상태에서는 재읽기가 8프레임 안에 끝남) |
| 앱 lib `-- application::auxiliary_window_tests::실제_app_보조_창_html application::preview_tests::실제_app_html_미리보기는_외부_수정_뒤 application::markdown_tests::실제_markdown_같은_문서_앵커 --test-threads=2` | 4 통과 |
| 앱 lib `-- option_as application::auxiliary_window_tests application::preview_tests --test-threads=8` | 25 통과 |
| 앱 lib `-- option_as application::auxiliary_window_tests application::preview_tests application::markdown_tests --test-threads=8` | 30 통과 |
| 앱 lib `-- application::terminal_agent_tests application::auxiliary_window_tests application::preview_tests application::markdown_tests --test-threads=8` | 36 통과 |
| 앱 `cargo fmt -- --check` | 통과 |
| 앱 `cargo check --all-targets` | 통과(기존 경고 `is_applying`, `zen.rs` 543 `mut`, `fixture_with_emmet_peek`, vendor `wry-preview`만) |
