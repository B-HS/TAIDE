# followups-3 lane: 31-B2 자동 검사 실패 수정 (b2-failures)

> 작성일: 2026-12-03 · lane: followups-3(worktree `TAIDE-lanes/followups-3`, 브랜치 `lane/followups-3`) · 대상 ID: 31-B2 · 근거: `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 6.1절·7절, `docs/handoff/native-completion/20-gates-31-33.md` 31-B2
> 기능 변화가 없는 수정이라 기능표 행과 영역 문서는 바꾸지 않았습니다(메인 지시).
> 완료 범위는 이 lane의 B2 실패 수정뿐이고 31-B2 전체는 남아 있습니다(8.1절).

## 1. 대상

| # | 실패 | 위치 |
| --- | --- | --- |
| 1 | remote-web `tests/presentation.rs` `원격_presentation은_필수_시스템_인자와_같은_색상_편집기_번역을_사용한다` 79행 `unwrap`: `Internal("native theme color is unavailable: tabBar.tabBorder")` | `native/taide-native-ui/src/presentation.rs` `shell_colors` |
| 2 | clippy `invisible_characters` 7건 | `native/taide-native-editor/src/web-data/html-data.rs` 7990~7993·8047·8564·9001행 |
| 3 | clippy `reversed_empty_ranges` 2건 + B2 기록 뒤 드러난 1건 | `native/taide-native-ui/tests/snippet-session.rs` 620·624행, `native/taide-native-editor/tests/cursor-commands.rs` 431행 |
| 4 | clippy `unused_io_amount` 2건 | `native/taide-native-app/src/editor-documentation-images-tests.rs` 318·333행 |

## 2. 1번: remote-web presentation 검사

### 2.1 원인

- 동결 검사의 합성 테마(`native/taide-remote-web/tests/presentation.rs` 23~47행 `theme`)는 색 15개만 가집니다. 이 중 11개가 동결 당시 `shell_colors`가 요구한 키이고 4개(`editor.lineNumber`·`selection`·`cursor`·`lineHighlight`)는 `editor_appearance`용입니다.
- 동결(2026-10-06) 뒤 `shell_colors`가 필수로 더한 키(`git log -L109,142:native/taide-native-ui/src/presentation.rs`로 확인):
    - `c4d7ae86`(2026-10-16): `tabBar.tabBorder`
    - `4a580bad`(2026-10-26): `appSidebar.itemHover`·`appSidebar.itemActive`·`app.accent`·`appSidebar.iconAgentWorking`·`iconAgentAwaiting`·`iconAgentIdle`·`iconAgentUnknown`, `graph.lane1`~`lane12`
    - `7d5861e8`(2026-10-27): `tabBar.dropTarget`
- 합계 21개. 검사는 첫 번째로 없는 키인 `tabBar.tabBorder`에서 멈췄고, 그 키만 고치면 나머지 20개에서 차례로 같은 오류가 납니다.
- `editor_appearance`가 요구하는 6개는 동결 뒤 바뀌지 않았고 합성 테마에 모두 있습니다.

### 2.2 원본 동작

- 원본 TS는 테마 색을 CSS 변수로만 적용합니다. `src/app/providers/theme-provider.tsx` 46~59행이 `applyThemeVariables(theme.colors, document.documentElement)`를 부르고, `src/shared/lib/theme-variables.ts` 7~12행은 테마에 **있는 키만** `--taide-<토큰>`으로 `setProperty`합니다.
- 테마에 없는 키의 변수는 `src/shared/styles/global.css` `:root`(6~158행)의 기본값이 그대로 남습니다. 해당 21개의 값: `--taide-app-accent: #89b4fa`(11행), `--taide-app-sidebar-item-hover: #313244`(14), `item-active: #45475a`(15), `icon-agent-working: #89b4fa`(18), `awaiting: #f9e2af`(19), `idle: #a6e3a1`(20), `unknown: #6c7086`(21), `--taide-tab-bar-tab-border: #313244`(29), `drop-target: #89b4fa`(32), `--taide-graph-lane1`~`lane12`(81~92).
- 소비처는 fallback 없이 `var(..)`로 읽습니다: `--color-tab-bar-tab-border: var(--taide-tab-bar-tab-border)`(global.css 182), 레일 색 `var(--taide-graph-laneN)`(`src/shared/constants/project-display.ts` 21~48, `src/widgets/git-panel/commit-graph.tsx` 48), 탭 하단선 `border-tab-bar-tab-border`(`src/widgets/editor-area/pane-tab-bar.tsx` 263·281).
- 테마 해석 경로: 제품에서는 `crates/taide-theme/src/service.rs` `load_theme`(996~1012행)가 사용자 테마를 `extends` 또는 같은 종류의 내장 테마로 채우고(`resolve_theme` 902~907행), 내장 테마는 모든 토큰을 가진다는 검사가 있습니다(1125~1145행). 그래서 제품에서는 키가 빠진 테마가 화면 층에 오지 않고, 빠진 경우의 그리기 기준은 위 `:root` 기본값입니다. `:root` 값은 내장 dark 테마 표(`service.rs` 316행~ `dark_colors`)와 같습니다.

### 2.3 구현

- `native/taide-native-ui/src/presentation.rs`
    - `ROOT_DEFAULT_COLORS`: 위 21개 토큰의 `global.css` `:root` 값 표.
    - `color_or_root_default`: 테마에 키가 있으면 기존 `color`와 같이 그 값을 쓰고(형식이 틀리면 지금처럼 오류), 키가 없고 표에 있으면 `:root` 값을 씁니다. 표에 없는 키는 기존 `color`의 오류 그대로입니다.
    - `shell_colors`에서 동결 뒤 더해진 21개 필드만 `color_or_root_default`로 바꿨습니다. 동결 당시 필수였던 11개는 그대로 필수입니다.
- 모든 토큰이 있는 테마에서는 결과 색이 이전과 같습니다(키가 있으면 같은 `color` 경로).

### 2.4 원본과 다르게 둔 점(근거)

- `color` 전체에 `:root` fallback을 넣지 않았습니다. 기존 검사가 특정 키가 빠진 테마를 오류로 다루는 계약을 고정하고 있습니다(`native/taide-native-ui/tests/workbench.rs` 1194행 `menu.background`, `native/taide-native-ui/src/command-palette-tests.rs` 1587행 `panel.matchHighlight`, `native/taide-native-ui/src/ui-tokens-tests.rs` 125행 `input.border`, `native/taide-native-app/src/presentation-refresh.rs` 652행 `editor.foreground`). 기대값을 바꾸지 않는다는 규칙에 따라, fallback은 동결 원격 계약 밖에서 더해진 `shell_colors` 키로 한정했습니다.
- 원본의 "이전 테마가 inline style로 남긴 값이 다음 테마의 빠진 키에 남는" 동작은 원본 부수효과라 재현하지 않았습니다(`setProperty`만 하고 `removeProperty`가 없음, `theme-variables.ts` 10~12행).

## 3. 2번: `html-data.rs`의 보이지 않는 문자

- clippy `invisible_characters`가 잡는 문자는 U+200B(zero width space), U+00AD(soft hyphen), U+2060(word joiner)입니다. 생성 파일에서 이 세 문자가 들어간 줄은 `rg -n "[\x{ad}\x{200b}\x{2060}]"`로 7곳(위 표)이고 모두 `ENTITIES` 표의 값입니다.
- 생성기 `docs/utils/2026-11-10-html-web-data.mjs`의 `literal`이 이 세 문자를 `\u{..}`(공용 `rustLiteral`과 같은 소문자 16진 형식)로 쓰게 고쳤습니다. 공용 도우미 `native/taide-native-editor/tests/fixtures/emmet-rust-literal.mjs`는 oracle 약 50개가 함께 쓰므로 바꾸지 않았습니다.
- 다시 생성: `bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-3/docs/utils/2026-11-10-html-web-data.mjs`(출력 `{"tags":113,...,"entities":2125}`) 뒤 생성기 머리의 안내대로 editor crate `cargo fmt`.
- 바이트 비교: `git diff -U0 -- native/taide-native-editor/src/web-data/html-data.rs`의 hunk는 7990~7993·8047·8564·9001행 7줄뿐이고, 각 줄은 보이지 않는 문자 하나가 `\u{200b}`·`\u{2060}`·`\u{ad}`로 바뀐 것입니다. 나머지 바이트는 같습니다. Rust escape는 같은 문자로 해석되므로 실행 시점 문자열 값은 같습니다.

## 4. 3번: 뒤집힌 범위 리터럴(`reversed_empty_ranges`)

- `native/taide-native-ui/tests/snippet-session.rs` 620·624행: 검사 의도는 뒤집힌 범위(`start > end`)를 `map_utf16_range`에 넣었을 때 `EditorError::InvalidBoundary`가 나는지입니다. 리터럴 `1..0` 대신 같은 값의 `Range { start: 1, end: 0 }`을 넘기도록 바꿨습니다(파일 1행에 `use std::ops::Range`가 이미 있음).
    - 이 검사 파일은 bun으로 `node_modules`의 원본을 읽어 worktree에서 실행할 수 없습니다. 컴파일과 clippy로만 확인했고 실행은 메인 병합 게이트에 맡깁니다.
- 추가 1건(B2 기록에 없던 것): `native/taide-native-editor/tests/cursor-commands.rs` 431행 `for bytes in [1..2, 4..3, 0..7]`의 `4..3`이 같은 lint의 오류 등급입니다. 메인의 첫 clippy 실행에서는 editor lib(`html-data.rs`)가 먼저 실패해 이 lib에 의존하는 검사 target이 검사되지 않았고, 2번을 고친 뒤 처음 드러났습니다. 검사 `다중_조합의_잘못된_utf8_범위는_상태를_바꾸지_않고_거절한다`의 의도(뒤집힌 범위를 `compose_text`가 거절)를 유지하고 `Range { start: 4, end: 3 }`으로 바꿨습니다(`use std::ops::Range` 추가). 같은 일이 남지 않게 이후 clippy는 `--keep-going`으로 모든 target을 검사했습니다.

## 5. 4번: 도움말 이미지 검사 서버의 요청 읽기

- 검사용 HTTP 서버가 `stream.read(..)`의 읽은 양을 버려 요청이 일부만 읽혀도 진행했습니다.
- `read_request_head`를 더해 요청 헤더 끝(`\r\n\r\n`)까지 1바이트씩 `read_exact`로 읽고 `BYTE_LIMIT` 미만인지 확인합니다. 같은 파일 묶음의 기존 패턴(`native/taide-native-app/src/editor-schema-transport-tests.rs` 299~305행)과 같은 방식입니다. 두 번째 연결에서 응답 대기 취소(EOF)를 확인하는 마지막 `read`는 그대로입니다.

## 6. 검증

모든 명령은 worktree 절대 경로의 `--manifest-path`, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-3`로 실행했습니다(아래 표에서는 줄임).

| 명령 | 결과 |
| --- | --- |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --test presentation` | 3 통과, 실패 0(수정 전 재현 대상 검사 포함) |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast` | 53 통과, 실패 0(B2 6.1절의 52 통과·1 실패가 해소) |
| remote-web Wasm `cargo check --target wasm32-unknown-unknown --lib` | 통과(동결 crate 자체 경고만) |
| remote-web Wasm `cargo check --target wasm32-unknown-unknown --lib --features canvas` | 통과 |
| UI `cargo test --features native-host,inspection --lib -- presentation::tests` | 2 통과(새 검사 `shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다` 포함) |
| UI `cargo test --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco의_실제_raw문법` | 867 통과, 실패 0, 필터 제외 34(lib 3, snippet 계열 검사 파일 31. `snippet-session.rs` 5, `snippet-parser.rs` 10 포함) |
| 앱 `cargo test --lib -- editor_documentation_images::tests --test-threads=2` | 4 통과, 실패 0(4번 수정 검사 `실제_http_도움말_이미지는_픽셀을_표시하고_닫힌_응답대기를_취소한다` 포함) |
| 앱 `cargo test --lib -- native_presentation --test-threads=2` | 5 통과, 실패 0(`shell_colors`를 쓰는 `Appearances`와 `editor.foreground`가 빠진 테마의 오류 계약) |
| editor `cargo test --no-fail-fast` | 491 통과, 무시 1, 실패 0(B2 기록과 같은 수. `ENTITIES`를 쓰는 `html-completion`·`html-hover` 검사 포함) |
| `cargo clippy --keep-going --all-targets` editor | 종료 0, 오류 등급 0 |
| `cargo clippy --all-targets --features native-host,inspection` UI | 종료 0, 오류 등급 0 |
| `cargo clippy --keep-going --all-targets` 앱 | 종료 0, 오류 등급 0 |
| `cargo fmt -- --check` UI·editor·앱 | 세 crate 모두 통과 |

- 실제 앱 경로: `main.rs` → `NativeApplication` → `presentation-refresh.rs` 249행 `shell: shell_colors(theme)?`(`Appearances::new`)가 고친 함수를 그대로 부릅니다. 제품 테마는 `taide-theme`가 모든 토큰을 채우므로 앱 화면 색은 바뀌지 않습니다(위 `native_presentation` 5건 통과).
- clippy 경고(warning 등급)는 이번 범위가 아닙니다(메인 채택 4번). UI의 `src/presentation.rs` `unneeded return` 경고 1건은 기존 `editor_presentation`의 것으로, 이번 변경으로 줄 번호만 밀렸습니다.

## 7. 남은 범위

- `native/taide-native-ui/tests/snippet-session.rs`·`snippet-parser.rs`는 bun으로 메인 저장소의 `node_modules`를 읽어 worktree에서 실행하지 않았습니다(컴파일과 clippy만 확인). 메인 병합 게이트에서 실행이 필요합니다.
- 앱 lib 전체·통합 검사는 실행하지 않았습니다(필터 없는 앱 전체는 메인이 병합 때 실행).
- 동결 `native/taide-remote-web`의 소스·검사·Cargo 파일은 바꾸지 않았습니다.

## 8. 리뷰 반영 수정 (2026-12-03)

차단 항목은 없었습니다. 과대 판정 1건과 비차단 6건을 아래처럼 처리했습니다.

### 8.1 과대 판정: 31-B2 완료 범위 한정

- 이 lane이 끝낸 것은 31-B2 중 **이 lane의 실패 수정**뿐입니다: B2 문서 6.1절의 remote-web 실패 1건, 7절의 clippy 오류 등급 11건, 그 수정 뒤 드러난 같은 lint의 오류 등급 1건(4절 `cursor-commands.rs`).
- 31-B2 전체(20 문서 31-B2)는 끝나지 않았습니다. 메인에 남은 것:
    - B2 문서 8절 1번: 앱 `cargo check --all-targets` 경고의 기존 목록 대조(clippy 경고 정리 lane과 함께).
    - B2 문서 8절 2번: 최종 구조(wave 1~3 병합 뒤)에서의 native 병합 게이트와 루트 workspace 재실행.
    - 병합 게이트에서의 UI `tests/snippet-session.rs`·`snippet-parser.rs` 실행(이 lane은 컴파일과 clippy만 확인)과 필터 없는 앱 lib 전체 실행.
- 그래서 반환의 `idStatus`에서 31-B2를 `partial`로 낮췄습니다. 기능표나 게이트 행에 쓸 때는 "followups-3 lane의 B2 실패 수정 완료"로 한정해야 합니다.

### 8.2 비차단 1: 생성기 정규식의 보이지 않는 문자

- `docs/utils/2026-11-10-html-web-data.mjs` 11행 `INVISIBLE_CHARACTERS`가 U+00AD·U+200B·U+2060 문자 자체를 소스에 담고 있었습니다. `/[\u{ad}\u{200b}\u{2060}]/gu`로 바꿔 escape로만 쓰게 했습니다. 표기는 이 생성기가 Rust 쪽에 쓰는 `\u{..}` 형식과 같고, 세 문자는 모두 BMP 단일 코드 유닛이라 `u` 플래그는 일치 결과를 바꾸지 않습니다.
- 확인:
    - `rg -c "[\x{ad}\x{200b}\x{2060}]" docs/utils/2026-11-10-html-web-data.mjs`: 일치 0.
    - 다시 생성 `bun /Users/hyunseokbyun/development/TAIDE-lanes/followups-3/docs/utils/2026-11-10-html-web-data.mjs`(출력 `{"tags":113,...,"globalAttributes":143,"valueSets":38,"entities":2125}`) 뒤 editor crate `cargo fmt`.
    - `git diff -U0 --stat -- native/taide-native-editor/src/web-data/html-data.rs`: 7 추가·7 삭제, index `48a26b93..c0a9d932`로 다시 생성 전과 blob hash가 같습니다. 생성 결과가 바이트 단위로 같으므로 6절의 Rust 검사 결과를 그대로 재사용했습니다. `git status`의 변경 파일 목록도 그대로입니다(`cargo fmt`가 다른 파일을 바꾸지 않음).
- 같은 종류의 문자가 남은 다른 파일은 `docs/utils/2026-11-09-monaco-unicode-links-oracle.mjs` 하나이고, 이 lane이 바꾸지 않은 기존 oracle이라 고치지 않았습니다(보고만).

### 8.3 비차단 2~6: 확인만 하고 코드는 그대로

- `presentation-tests.rs`의 `shell_colors` 검사는 결과를 `ROOT_DEFAULT_COLORS` 표 자체와 비교해 표의 오타를 잡지 못합니다. 독립 검증은 `tab_border`와 `lanes[0]` 두 값입니다. 리뷰가 표 21개 값을 `src/shared/styles/global.css` `:root`와 `crates/taide-theme/src/service.rs` 내장 dark 표에 대조해 모두 일치를 확인했으므로 지금은 결함이 아닙니다. 남은 위험: 이후 `:root` 값이 바뀌면 이 검사로는 드러나지 않습니다.
- `color_or_root_default`는 `shell_colors`의 21개 필드에만 적용됩니다. `settings-view.rs`·`keybinding-editor.rs`·`theme-editor.rs`·`snippet-editor.rs`·`ui-tokens.rs`는 같은 키(`appSidebar.itemHover`·`itemActive`·`app.accent`)를 여전히 `color()`로 엄격하게 읽습니다. 2.4절의 근거(기존 오류 계약 검사 보존)에 따른 의도된 범위입니다. 남은 위험: remote-web 설정 미러가 15색 테마로 이 위젯들을 그리게 되면 같은 종류의 오류가 다시 납니다. 그때 같은 표를 쓰도록 넓히는지 판단해야 합니다.
- snippet 검사 2파일 미실행은 7절·8.1절에 적었습니다. 이 lane의 변경은 `snippet-session.rs`의 `Range` 리터럴 두 곳뿐입니다.
- 리뷰가 확인한 사항(원본 근거 인용 일치, 동결 crate·`Cargo.toml`·`Cargo.lock` 무변경, Rust 소스의 보이지 않는 문자 0, `#[allow]`·주석·임계값·기대값 변경 없음, `read_request_head`의 기존 패턴 일치와 EOF 단언 유지)은 추가 조치가 없습니다.
