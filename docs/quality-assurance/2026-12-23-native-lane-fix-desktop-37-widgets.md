# fix-desktop-37 widgets: 떠 있는 창, 색 견본, 아웃라인, 스크롤 막대

> 작성일: 2026-12-24 · lane `fix-desktop-37` 2/2 · 기준 커밋 `b358a756` + 1/2 묶음(keys)의 미커밋 변경
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`, `OLD` = `old-taide/src`(v0.3.0), `MON` = `node_modules/monaco-editor/esm/vs`(0.56).
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-37-widgets.md`. 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-37/{scenarios,shots}`의 `widgets-before-*`(고치기 전)와 `widgets-after-*`(고친 뒤).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| language-1 | fixed | `APP/lsp-editor-code-actions.rs` | 실제 App `실제_app의_수정은_편집을_적용한_뒤_서버의_명령이_실패해도_…` |
| language-2 | fixed | `UI/editor-completion.rs` | UI `제안이_몇_건뿐이면_상자는_…`(1~5건, 줄 아래와 줄 위) |
| language-3 | fixed(기준 커밋에서 이미 고쳐져 있어 다시 눌러 확인) | 제품 코드 변경 없음. 고친 곳은 `fix-desktop-33` widgets의 `UI/editor-documentation-rows.rs` | UI `서명이_둘_이상이어도_상자는_…`(새 회귀 방지 검사) |
| language-5, search-6(같은 결함) | fixed | `UI/editor-row-text.rs` `editor-geometry.rs` `editor-inline-suggest-toolbar.rs` `editor-color-decorators.rs`(doc 주석) | UI `견본은_줄_처음과_가운데와_이어진_색에서_…` |
| search-4 | fixed | `ED/document-symbols.rs`, `APP/editor-symbols.rs` `domains/editor.rs` | 실제 App `application-symbol-follow-tests.rs` 2개, 앱 `editor_symbols::tests` 2개, editor crate 2개 |
| m37-minimap-scrollbar-drag | fixed | `UI/editor_surface.rs` | UI `미니맵이_있어도_스크롤_막대_띠는_…` `미니맵에_포인터를_올려도_…` |
| m37-reveal-width | fixed(재현됨) | `UI/editor_surface.rs` `reserved_right` | UI `긴_줄의_오른쪽으로_이동하면_…` |
| seen-1 줄바꿈을 켜고 이동하면 minimap 폭을 뺀 행이 아닌 곳으로 감 | fixed | 위와 같음 | UI `줄바꿈을_켜고_이동하면_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::show_mounted_document` → `NativeEditor::show_request_bounded`(이동은 `reveal_tokenized`). 아웃라인은 `domains/explorer_search.rs`의 Outline 보기, 경로 줄은 같은 파일의 `paint_breadcrumbs`입니다. 6절의 캡처가 이 경로를 지납니다.

## 2. 원본 근거와 정한 규칙

### language-1: 편집 뒤의 명령

- `MON/editor/contrib/codeAction/browser/codeAction.js` 246-256: 편집을 적용한 뒤 명령을 실행하고, 실패하면 `notificationService.error`를 부릅니다. standalone 구현은 콘솔에만 씁니다. 알림은 `OLD/shared/lib/lsp/adapters/code-action.ts` `resolveMonacoCodeAction`에서 편집 적용이 실패했을 때만 뜹니다.
- 그래서 명령 단계의 실패는 모두 로그만 남깁니다. 서버가 선언하지 않은 명령뿐 아니라 서버가 오류로 답한 명령, 편집 없이 명령만 있는 수정도 같습니다. 편집을 적용하지 못한 경우의 알림은 그대로입니다.
- 정리할 것이 없는 파일에 저장 안 됨 점이 생기는 것은 원본도 같습니다. 서버가 같은 글을 다시 쓰는 편집을 보내고, Monaco는 이것도 내용 변경으로 알리며(`pieceTreeTextBuffer.js` `_doApplyEdits`), `use-editor-file-persistence.ts` 254의 `handleChange`는 글을 비교하지 않습니다.

### language-2: 목록 높이

- 원본은 항목 수 × 행 높이입니다(`suggestWidget.js` 731-746). native의 자리 계산은 맞았는데, 그리는 `ScrollArea`가 egui 기본 최소 높이 64를 써서 실제 상자만 컸습니다. 최소 높이를 0으로 두어 계산과 그림이 같습니다.
- 마지막 행이 흐린 것은 기준 커밋에서 이미 없습니다. 앱 전체의 스크롤 가장자리 흐림이 0입니다(`UI/presentation.rs` 293).

### 색 견본(language-5, search-6)

- `colorPicker.css` 14-24: 0.8em 상자, 좌우 여백 0.2em. 견본의 자리는 1.2em입니다.
- 원인: epaint 0.36.2는 `extra_letter_spacing`을 글자 앞에 더하고 줄의 첫 글자에는 더하지 않습니다(`text_layout.rs` 296). 견본 상자는 밀린 글자의 왼쪽에서 시작했고, 줄 첫 글자가 색이면 자리 자체가 좁았습니다.
- 자리를 `LayoutSection::leading_space`로 주고(첫 글자에도 더해짐), 상자는 그 공간을 뺀 왼쪽(`RowText::leading_edge`)에서 시작합니다. 커서와 선택은 견본 앞에서 시작하고, 견본 뒤의 글자를 누르면 그 글자에 커서가 놓입니다.
- 같은 간격을 쓰는 타입 힌트의 여백, 입력기 조합 글자의 끝, 인라인 제안의 hover 범위와 테두리도 같은 함수로 맞췄습니다. 전에는 제안이 색 앞에 있으면 hover 범위가 견본까지 넓었습니다.

### search-4: 고치는 동안의 심볼

- 원본은 새 응답이 올 때만 목록을 바꿉니다(`outline-panel-container.tsx` 41·57, `breadcrumbs-bar.tsx` 76·175, `document-symbol-session-waiters.ts` 103).
- 답이 온 뒤의 편집만큼 심볼의 자리를 옮깁니다. 규칙은 Monaco 장식의 `NeverGrowsWhenTypingAtEdges`이고 기존 `moved_marker`를 씁니다. 원본은 옛 줄·열로 이동하지만, native는 옮긴 자리로 갑니다.
- `DocumentSymbols`는 '어느 글에 대한 답인지'(`describes`)와 '자리가 어느 글에 맞는지'(`locates`)를 구분합니다. 아웃라인과 경로 줄은 같은 문서와 언어이면 보이고, 이동은 자리가 맞을 때만 합니다. 고정 줄과 diff는 전처럼 그 글에 대한 답만 씁니다.
- 목록의 세대는 새 답이 올 때만 바뀝니다. 그래서 접힘과 선택이 요청을 보낼 때 흔들리지 않습니다.
- 서버가 오류로 답하면 원본처럼 비웁니다(`.catch(() => [])`). 공급자가 바뀌거나 언어가 바뀌면 전처럼 비웁니다.
- 내장 심볼(TypeScript, JSON, CSS, HTML)도 같습니다. 옮겨 보이는 동안 팔레트의 `@`는 '불러오는 중' 상태입니다.

### 스크롤 막대와 이동

- 스크롤 막대 띠(14px)를 minimap과 따로 입력으로 받습니다. 누르기, 끌기, 빈 자리 누르기, 창 밖으로 끌기, 휠은 기존 계산(`Scrollbar::drag`)을 그대로 쓰고, 검사가 minimap을 끈 편집기와 같은 자리로 가는지 비교합니다.
- 원본은 편집기 전체(`editorScrollbar.js` 25의 `listenOnDomNode: viewDomNode`)에 포인터가 있으면 막대를 보입니다. 그래서 minimap 위에서도 나타납니다.
- 이동(`reveal_tokenized`)이 입력 때의 가로 따라가기와 같은 폭을 씁니다. minimap과 overview ruler의 폭을 계산하는 곳은 `reserved_right` 하나입니다.
- 찾기는 재현되지 않았습니다. 찾기는 선택이 바뀔 때의 가로 따라가기를 써서 이미 맞았습니다(`widgets-before-reveal-find`). 줄로 이동, 아웃라인, 검색 결과 열기가 잘못된 쪽입니다.

## 3. 검사가 놓쳤던 이유

| id | 이유 |
| --- | --- |
| language-1 | 가짜 서버의 수정이 모두 선언된 명령만 가졌음 |
| language-2 | 상자의 모서리와 행의 자리만 보고 높이를 보지 않았음 |
| language-5, search-6 | 견본의 오른쪽을 색의 첫 글자가 아니라 **그 글자 뒤의 커서**와 비교했음. 줄 처음의 색은 검사하지 않았음 |
| search-4 | 편집 뒤 새 답을 기다린 다음에만 확인했음 |
| m37-minimap-scrollbar-drag | 스크롤 막대 검사가 minimap을 끈 편집기만 썼음 |
| m37-reveal-width | 이동 검사가 짧은 줄과 minimap 없는 편집기만 썼음 |

## 4. 원본과 다르게 둔 점

- 고친 직후 아웃라인을 누르면 원본은 옛 줄·열로, native는 편집만큼 옮긴 자리로 갑니다(메인 결정).
- 전체 글이 한 번에 바뀐 편집(되돌리기로 큰 조각이 바뀐 경우 등)에서는 자리가 근사값입니다. 새 답이 오면 맞습니다.

## 5. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI 6개(제안 높이 66 ≠ 22, 견본 37.8이 26.4 바로 뒤가 아님, 스크롤 막대 2개, 이동 2개), 앱 3개(알림 "Failed to apply the edit", 아웃라인과 경로 줄 `[0, 0] ≠ [1, 1]`, 고친 직후 누를 행이 없음).
- 처음부터 통과한 회귀 방지 검사: 서명 상자(language-3).
- **구현과 함께 쓴 검사**: `editor_symbols::tests` 2개와 editor crate `document-symbols.rs` 2개. 새 함수가 있어야 컴파일됩니다.
- 구현 중에 잡은 결함: 견본 자리를 앞 글자의 끝으로 계산했더니 조합 글자의 캐럿이 0.3~0.6px 어긋났습니다(기존 조합 검사 4개 실패). 글자 자리에서 간격을 빼는 방식으로 바꿨습니다. 옮긴 심볼을 새 답으로 취급했더니 `actual_app의_json은_외부서버없이_…`가 옛 목록을 읽었습니다. `describes`와 `locates`를 나눠 고쳤습니다.
- 바꾼 기존 기대값은 없습니다. 색 견본과 minimap 검사의 도우미에 글과 이동 인자를 더했습니다.

## 6. 드라이버 확인(실제 vtsls)

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `widgets-*-lang` messy.ts에서 ⌥⇧O 두 번, 정리할 것이 없는 app.ts | 세 번 모두 "편집 내용을 적용하지 못했습니다"(before의 셋째는 app.ts로 넘어가지 못해 messy.ts) | 정리되고 알림 없음 |
| `widgets-*-comp` 화면 맨 아래 37행의 `greetU` | 상자 65px, 입력 줄에 겹침 | 한 행 높이(y 838~859), 입력 줄 바로 아래 |
| 9행의 `greetU` | 빈칸 두 줄 | 한 행 높이 |
| 17행의 `ite` 뒤 PageDown | 마지막 행이 흐리지 않음 | 같음 |
| `widgets-*-sig` `formatValue(`, `"a", ` | 줄 위, 내용 높이 | 같음 |
| `[1].filter(` | (before는 앞 줄에 세미콜론이 없어 뜨지 않음) | 내용 높이. 위에 자리가 모자라 줄 아래 |
| `widgets-*-swatch`(배율 2) `red` `blue` `#ff0000`, TypeScript 문자열 | 견본이 첫 글자를 덮고 앞에 빈칸 | 견본이 글자 앞, 간격 있음. 선택과 커서도 맞음 |
| `widgets-*-sym` 한 글자, 135ms 간격 네 글자 | 직후 "이 파일에 심볼이 없습니다", 경로 줄의 `Shape` 사라짐 | 내내 그대로 |
| `widgets-*-scroll` 기본 설정의 스크롤 막대 띠 | 포인터를 올려도 막대가 안 보이고, 빈 자리(y 800)를 눌러도 1행 그대로. 끌기는 시작 자리를 편집기 밖(y 60)으로 잘못 잡아 증거가 되지 않음(UI 검사의 실패로 확인) | 끌면 111행으로 스크롤, 커서는 1행 1열. 빈 자리(y 800)를 누르면 막대 가운데가 그 자리(391행). minimap 끌기는 그대로 |
| wide.txt에서 ⌃G `2:122` | 찍지 않음(UI 검사로 확인) | 122열이 minimap 왼쪽에 보임 |
| `wrap-after`(줄바꿈과 minimap을 켬, 124자 줄 160개. 글자 폭으로 계산하면 minimap 폭을 빼지 않을 때는 한 행, 뺄 때만 두 행)에서 ⌃G `80`, ⌃G `20`(seen-1) | 찍지 않음(UI 검사로 확인) | 두 번 모두 그 줄이 편집기 가운데(줄 번호 가운데 y 475, 편집기 97~852) |

SCSS 파일은 따로 찍지 않았습니다. CSS와 같은 코드입니다.

## 7. 검증

target은 `TAIDE-lanes/targets/fix-desktop-37`, 모두 `--locked --offline`입니다. 앱 검사는 `--test-threads=2`에 휴지통 검사 3개를 `--skip`했습니다.

| 명령 | 결과 |
| --- | --- |
| editor `cargo test --no-fail-fast` | 511개 통과, 실패 0(원래 ignored 1) |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1590개 통과, 실패 0 |
| 앱 lib `completion signature code_action symbol outline breadcrumb color` | 235개 통과, 실패 0 |
| 앱 lib `minimap scroll reveal find inlay code_lens string_audit open_and_go typescript json css html diff peek locations lsp_ problem ai_edit emmet snippet editor_keys go_to_line` | 452개 통과, 실패 0(첫 실행의 1개 실패는 5절의 결함이고 고친 뒤 통과) |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| editor·UI(`--features native-host,inspection`)·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사와 앱의 `tests/` 통합 검사(메인의 병합 게이트, 컴파일만 확인), 실제 창. `taide-remote-web`은 지워진 crate라 wasm check가 없습니다.

## 8. 묶음의 파일 밖을 고친 이유

- `ED/document-symbols.rs`: 심볼의 자리를 옮기는 함수. 장식의 이동 규칙(`moved_marker`)이 이 crate 안에만 있습니다.
- `UI/editor-inline-suggest-toolbar.rs`, `editor-color-decorators.rs`: 견본의 자리를 쓰는 곳과 그 설명.
- `native/taide-native-app/examples/native-lsp-mock.rs`: 선언하지 않은 명령과 실패하는 명령을 주는 모드 두 개.

## 9. 고치지 않고 넘기는 것

- diff 탭의 숨긴 영역 막대에 보이는 심볼은 고치는 동안 여전히 비었다가 다시 찹니다(코드로 확인, `APP/domains/git.rs` 1295의 `symbols.model`). `locates`를 쓰는 조회를 더하면 됩니다. 이 묶음의 파일이 아닙니다.
- 스크롤 막대의 빈 자리를 누르고 떼는 것이 한 프레임에 함께 오면 이동하지 않습니다. minimap을 끈 편집기와 diff도 전부터 같습니다. 그쪽 동작을 바꾸지 말라는 지시라 두었습니다.
- 코드 동작 메뉴의 목록도 최소 높이 64를 쓰지만 내용에 맞춰 줄어들어 빈칸은 생기지 않습니다. 남은 화면이 64px보다 좁을 때만 다를 수 있고 재현하지 않았습니다.

## 10. 사용자 실기

- [ ] 큰 TypeScript 파일에서 빠르게 입력할 때 아웃라인이 깜박이지 않고 입력이 밀리지 않는지
- [ ] 트랙패드로 스크롤 막대 띠를 눌러 끌기와, 창 밖으로 나갔다 돌아오기
- [ ] CSS 파일의 색 견본을 눌러 색 선택기가 그 자리에 뜨는지

## 11. 테스트 부채

- 심볼이 수천 개인 문서에서 입력마다 자리를 옮기는 시간은 재지 않았습니다. 심볼 수에 비례합니다. 느리다는 지적이 있으면 잽니다.
- 고치는 동안 고정 줄은 전처럼 접기 모델로 잠시 바뀝니다. 깜박임이 보인다는 지적이 있으면 심볼 자리로 다시 만드는 것을 검토합니다.

## 12. 수정(리뷰 반영, 2026-12-24)

- seen-1(줄바꿈을 켜고 이동할 때 minimap 폭)은 UI 검사 하나만 근거로 fixed라고 적었습니다. 드라이버로 실제 앱에서 눌러 확인하고 6절에 `wrap-after` 행을 더했습니다. 고치기 전 상태는 드라이버로 찍지 않았고, 실제 App 검사는 없습니다.
- 비공개 함수 `reserved_right`에 달았던 doc 주석을 지웠습니다.
- 검증은 keys 문서 14절의 표와 같습니다(UI 전체 1591개 통과).
