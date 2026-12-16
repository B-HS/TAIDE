# 2026-12-16 native lane fix-desktop-18 1/1: fallback-stack (ci18-fallback-stack, ci18-build-dependent-tests)

대상 ID: `ci18-fallback-stack`, `ci18-build-dependent-tests`(묶음 지시의 메인 진단, 기능표 행이 아님). 배경: 2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 native job 이 UI crate `--test workbench` 4건으로 실패했고 같은 커밋의 로컬 게이트(gate-1215d)는 통과했습니다. 로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49565374049/ui.log`(읽기 전용).

이어서 한 작업: 이 lane 은 2026-12-16 00:25 사용자 지시(취침, 팬 소음)로 정지됐습니다. 정지 때 worktree 에는 앞 작업자의 미커밋 변경 4개 파일(`button-audit.rs`, `button-audit-tests.rs`, `error-boundary.rs`, `error-boundary-tests.rs`)이 있었고 QA·버그 문서는 없었습니다. 다시 시작한 작업자(이 문서 작성)는 그 변경을 읽고 유지했으며, 완료 조건의 검증 명령을 모두 다시 실행했습니다. 컴파일되지 않는 코드, 임시 출력, 임시 검사는 없었습니다. 이어서 한 변경은 6절의 같은 부류 검사 1건 수정과 rustfmt 차이 1줄입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| ci18-fallback-stack | fixed | `native/taide-native-ui/src/error-boundary.rs`(stack 상자 크기·왼쪽 위 시작), `native/taide-native-ui/src/button-audit.rs`(보이는 부분 측정, 막대 노드) | workbench `welcome_fallback은_…`, `welcome_panic은_…`, `루트_fallback은_…`, `루트_panic은_…`(CI 설정·debug 설정 통과), UI lib `error_boundary::tests::개발_빌드의_stack이_좁고_낮으면_…`, `…_영역보다_넓으면_…`, `…_128px보다_높으면_…` |
| ci18-build-dependent-tests | fixed | `native/taide-native-ui/src/button-audit.rs`, `native/taide-native-ui/src/button-audit-tests.rs`, `native/taide-native-ui/src/error-boundary-tests.rs` | 고치기 전 실패를 잰 검사: workbench 네 검사(CI 설정에서 CI 로그·메인 재현 `0 passed; 4 failed` → 이 lane 두 설정 통과, 5.2절). 새로 쓴 회귀 검사: UI lib `button_audit::tests::스크롤_영역이_자른_글은_보이는_부분만_재고_스크롤_막대는_내용_묶음에_든다`, `error_boundary::tests::개발_빌드의_stack_줄_수와_줄_길이가_달라도_…`(리뷰 반영, 10절), `error_boundary::tests::개발_빌드의_stack이_넘치면_…`(정해진 stack 으로 전환). UI crate 전체가 두 빌드 설정에서 binary 별로 같은 수로 통과(10.3절). 새 회귀 검사는 옛 코드로 실행한 실패 기록이 없고, 입력이 옛 측정을 가르는지만 실행으로 단언합니다(10.2절) |

`tests/workbench.rs`(`assert_fallback`)는 바꾸지 않았습니다(fix-desktop-17 이 같은 함수의 좁은 rail 단언을 고치는 중, 병합 충돌 방지). 앱 crate 도 바꾸지 않았습니다.

## 2. 원본 근거

- `src/shared/ui/error-boundary.tsx` 62-81: fallback 은 `flex flex-col items-center justify-center gap-2 p-4 text-center text-sm`이고, 76행 `{import.meta.env.DEV && error instanceof Error && error.stack && (<pre className='text-status-error max-h-32 max-w-full overflow-auto text-left text-[10px]'>{error.stack}</pre>)}`입니다.
- 그 `pre`의 상자: flex column `items-center` 안이라 폭은 내용 폭(shrink-to-fit)이고 `max-w-full`로 부모 폭까지, 높이는 내용 높이이고 `max-h-32`로 128px 까지입니다. 내용이 부모보다 좁으면 상자가 줄어 가운데에 놓입니다. `text-left`라 글은 상자 왼쪽에서 시작하고, `overflow-auto`의 scroll 시작점은 왼쪽 위(LTR)입니다.
- 막대: `src/shared/styles/global.css` 325-345 의 `::-webkit-scrollbar`(10px, 사용자 지정 막대라 겹침형이 아닌 레이아웃 막대). 막대는 상자 안 자리를 차지합니다(fix-desktop-12 QA `2026-12-15-native-lane-fix-desktop-12-scrollbar.md` 2.1절). 세로 막대가 생긴 내용 폭 상자는 WebKit 이 막대 폭만큼 넓혀 글이 가려지지 않게 하는 것으로 보고 native 도 "글 폭 + 10"으로 두었습니다(실제 WebKit 값은 8절 실기 항목).
- 상태 표시줄(줄 영역) fallback 은 stack 을 그리지 않는 기존 결정 그대로입니다(`2026-10-27-native-error-boundary-foundation.md` 82행).

## 3. 원인

### 3.1 제품 결함 (`docs/bug/2026-12-16-native-error-boundary-stack.md`)

옛 코드(27328e5e `error-boundary.rs` 466-476)는 fallback 묶음의 `top_down(Align::Center)` ui 에서 `ui_scroll::show_default(ScrollArea::both().max_height(128).max_width(영역 폭))`을 바로 열었습니다. egui `ScrollArea`의 내용 ui 는 부모 layout 을 물려받으므로(벤더 `egui-input/src/containers/scroll_area.rs` 807-811) `Label`이 viewport 가로 가운데에 놓였고, viewport 보다 넓은 stack 은 왼쪽으로 viewport 밖까지 나갔습니다. CI 가 잰 stack 글 범위 x −758.8 ~ 2028.8(영역 0 ~ 1280)의 가운데 635 는 (1280 − 막대 10) / 2 입니다. scroll offset 은 0 이상이라 줄 머리 약 759px 은 닿을 수 없었습니다. 좁은 stack 에서 상자가 가운데에 오지 않고 64px 최소 크기가 남는 점은 코드 읽기로 판단했습니다(같은 파일 399·765-784, 실행으로 잰 값 없음).

### 3.2 검사 결함 (`docs/bug/2026-12-16-native-ui-test-build-dependent-measure.md`)

`button_audit::collect`가 clip 과 겹치는 도형의 잘리지 않은 전체 rect 를 내용으로 썼고(27328e5e `button-audit.rs` 159행), `content_block`은 가운데가 영역 안인 rect 만 합칩니다. 잘려 보이는 stack 글 전체(폭 2787.6, 높이 892.5)가 내용에 들어가는지가 backtrace 줄 수에 달렸습니다. CI(`CARGO_PROFILE_DEV_DEBUG=0`)는 frame 의 파일·줄 번호 줄이 없어 글이 짧아 가운데(세로 742.8)가 영역(29 ~ 776) 안이라 내용에 잡혀 `[-5.0 340.2] off the center`로 실패했고, 로컬 debug 설정은 글이 길어 가운데가 영역 밖이라 걸러져 우연히 통과했습니다(로컬 쪽은 메인 진단이며 이 lane 이 옛 코드로 다시 재지 않음).

두 결함의 관계: 측정만 고치면 옛 제품 코드에서도 네 검사가 통과합니다(보이는 글 = viewport, 막대 포함 → 가운데). 그래서 제품 결함은 `assert_fallback`이 아니라 stack 전용 검사 세 개(정해진 stack)가 잡습니다. 제품만 고치고 옛 측정을 두면, 왼쪽에서 시작하는 2787px 글의 가운데가 영역 밖이면 빠지고 안이면 들어가 결과가 여전히 backtrace 길이에 달립니다.

## 4. 구현

### 4.1 `error-boundary.rs`

- `stack_box_size(content, max)`: 원본 `pre` 상자 규칙. `is_wide = content.x > max.x`, `is_tall = content.y > max.y`, 가로 막대 = `is_wide || (is_tall && content.x > max.x − 10)`, 세로 막대 = `is_tall || (is_wide && content.y > max.y − 10)`, 크기 = `(content + 막대 칸).min(max)`. `max`는 `(영역 폭, STACK_MAX_HEIGHT 128)`, 막대 칸은 `ui_scroll::DEFAULT_BAR_SIZE`(10).
- `ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), …)` 안에서 `show_default`를 엽니다. 칸은 부모 `top_down(Align::Center)`가 가운데에 두고, 칸 안 layout `Align::Min`을 scroll 내용 ui 가 물려받아 글이 왼쪽 위에서 시작합니다.
- `.min_scrolled_width(0.0).min_scrolled_height(0.0)`: egui 기본 최소 64px 를 없애 작은 stack 상자가 내용 크기가 되게 했습니다.
- 묶음 높이 계산의 stack 높이는 `size.y + GAP`입니다. fix-desktop-12 의 기본 막대(`ui_scroll::show_default`)는 그대로입니다.

### 4.2 `button-audit.rs`

- `collect`: `Content.rect`는 도형 rect 와 clip rect 의 교차(보이는 부분)이고 비면 버립니다. `Content` doc 을 그에 맞게 고쳤습니다.
- `content_block`: egui 기본 막대의 접근성 노드(`Role::ScrollBar`, 벤더 `scroll_area.rs` 1338-1340 `WidgetType::ScrollBar`, rect 는 막대 전체 칸 `max_bar_rect`)도 합칩니다. 보이는 글만 재면 `overflow-auto` 상자의 막대 칸 10px 이 빠져 가운데가 5px 어긋나기 때문입니다(원본은 상자째 `items-center`). overlay 막대(`ui_scroll::show`·`show_area`)는 egui 막대를 `AlwaysHidden`으로 두어 이 노드가 없으므로 다른 빈 화면 측정은 바뀌지 않습니다.
- `nodes(output, role)`: 버튼·막대 노드 읽기를 공용으로 묶었습니다(`buttons`의 필터 `rect.is_positive() && area.contains_rect(rect)`는 그대로).

### 4.3 검사

- `error-boundary-tests.rs`: 정해진 stack 을 `Failure`에 넣는 `fallback_with_stack`·`stack_fallback`, stack 글·viewport(clip)·막대 노드를 읽는 `stack_box`, 묶음키 지시의 세 경우(가)(나)(다) 검사 세 개. 세 검사 모두 `button_audit::empty_state_findings`로 묶음 가운데와 버튼을 함께 단언합니다.
- `button-audit-tests.rs`: 200×120 상자의 `show_default(Orientation::Both)` 안 20줄×80열 글에서 묶음 = 상자(보이는 글 + 두 막대).
- 같은 부류 수정 1건은 6절.

## 5. 검증

### 5.1 고치기 전 통과 수

| 설정 | 근거 | UI crate |
| --- | --- | --- |
| debug 정보 있음(평소) | 메인 gate-1215d(13141dd0) | 1176 통과 |
| CI 설정(`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`) | CI ui.log 의 binary 별 결과 합(lib 563, workbench 밖 통합 검사 35개 binary 513, workbench `96 passed; 4 failed`) | 1172 통과, 4 실패 |
| CI 설정, workbench 네 검사 | 메인 재현(13141dd0, 메인 작업 트리) | `0 passed; 4 failed; 96 filtered out` |

이 worktree 의 고치기 전 수는 다시 잴 수 없었습니다. 다시 시작했을 때 이미 앞 작업자의 제품 변경이 들어 있었고, 제품 코드를 되돌려 재는 것은 금지입니다(04 문서 1.3). 아래 "같은 필터" 수는 위 1176 에서 이번 필터가 빼는 34건(lib 3, snippet-editor 16, snippet-parser 10, snippet-session 5)을 뺀 1142 입니다.

앱 lib 의 아래 필터 37건은 CI 에서 앱 검사 1680건이 모두 통과했으므로(메인 기록) 고치기 전에도 통과였습니다. 이 lane 은 앱 검사를 추가·변경하지 않았습니다.

### 5.2 실패 → 통과

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| workbench 네 검사, CI 설정 | 메인 재현과 CI: `0 passed; 4 failed; 96 filtered out`, `content [[-758.8 296.5] - [2028.8 1189.0]] is [-5.0 340.2] off the center of [[0.0 29.0] - [1280.0 776.0]]` | 이 lane: `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test … --target-dir …/fix-desktop-18-nodebug --test workbench -- welcome_fallback welcome_panic 루트_fallback 루트_panic` → `4 passed; 0 failed; 96 filtered out` |
| workbench 네 검사, debug 설정 | 통과(gate-1215d, 우연 통과) | workbench 전체 `100 passed; 0 failed` |
| 새 lib 검사 4건(3절의 stack 세 개와 button_audit 한 개) | 앞 작업자가 쓰고 정지 전에 실행했는지, 실패 출력이 무엇이었는지 기록이 없습니다. 제품 코드를 되돌리지 않으므로 이 lane 에서 실패를 다시 만들지 않았습니다. 옛 코드(27328e5e)로 읽은 예상 실패 지점: button_audit 검사는 옛 `collect`가 글 전체 rect(상자보다 훨씬 큼)를 쓰고 막대 노드가 없어 "fill the box" 단언, (나)는 글이 viewport 가운데에 놓여 "the first glyph starts at the box's left edge" 단언(CI 값 −758.8 대 0), (가)(다)는 상자가 왼쪽에 놓이고 글이 가운데에 놓여 "the box is the size of its text"·"the text starts at the box's top left" 단언. 이 판정은 코드 읽기이고 실행 기록이 아닙니다. | `cargo test … --lib -- error_boundary button_audit` → `11 passed; 0 failed; 556 filtered out`(두 설정의 전체 실행에도 포함) |
| `개발_빌드의_stack이_넘치면_…`(입력만 정해진 stack 으로) | 두 설정 모두 통과였음(결과가 backtrace 크기에 달림, 6절) | 두 설정 통과 |

### 5.3 고친 뒤 수 (최종 코드, 모두 종료 코드 0)

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/fix-desktop-18 --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 1146 통과, 0 실패, 34 filtered(lib `564 passed; 3 filtered`, workbench `100 passed`, 그 밖 통합 검사 35개 binary 482 통과·31 filtered) |
| 위와 같은 명령을 `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`, `--target-dir …/targets/fix-desktop-18-nodebug`로 | 1146 통과, 0 실패, 34 filtered(binary 별 수가 debug 설정과 같음) |
| 같은 필터 기준 비교 | 고치기 전 1142(debug 통과, CI 설정 1138 통과·4 실패) → 고친 뒤 1146 두 설정 모두 통과(새 검사 4건). 고치기 전 두 수는 측정값이 아니라 5.1절의 합계에서 34건을 뺀 계산값입니다. 측정값끼리의 binary 별 비교는 10.3절 |
| `cargo check --quiet … taide-native-ui … --all-targets --features native-host,inspection` | 통과 |
| `cargo check --quiet … taide-native-ui … --lib --no-default-features` | 통과(UI `native-host` 경계 구조 규칙 확인, 기존 dead code 경고만) |
| `cargo clippy --quiet … taide-native-ui … --all-targets --features native-host,inspection … -- -D warnings` | 통과(경고는 벤더 egui 의 기존 deprecated 하나, UI crate 밖) |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` | 통과(처음 실행에서 `error-boundary.rs` 445행 줄바꿈 1건 차이, Edit 로 고친 뒤 통과) |
| `cargo check --quiet … taide-native-app … --all-targets` / `--all-targets --features inspection` | 둘 다 통과 |
| `cargo test --quiet … taide-native-app … --lib -- --test-threads=2 welcome file_loading error_boundary preview_status preview_spreadsheet_surface problems_빈_목록_안내 git_claude_diff tooltips::preview_tests terminal_실패와_종료_화면` | `37 passed; 0 failed; 1377 filtered out`(실제 App welcome·file_loading·error_boundary 검사와 앱의 `button_audit` 사용 검사 전부) |

- remote-web wasm check 는 적용하지 않았습니다(crate 삭제, 2026-12-14 사용자 결정).
- `string_audit`는 실행하지 않았습니다. 사용자에게 보이는 문구를 추가하지 않았습니다(검사 안의 정해진 stack 문자열만).
- 앱 lib 전체, snippet oracle 검사(`snippet_`, worktree 에 node_modules 없음)와 `설치된_monaco`는 메인이 병합 게이트에서 실행합니다. 정정(리뷰 반영): `--skip snippet_ --skip 설치된_monaco`가 뺀 34건 가운데 bun oracle 을 쓰는 검사는 6건(snippet-parser 5, 그중 하나가 `설치된_monaco`, snippet-session 1)뿐이고 나머지 28건(lib 3, snippet-editor 16, snippet-parser 5, snippet-session 4)은 이름만 필터에 걸렸습니다. 10.3절에서 oracle 6건만 빼고 다시 실행했습니다.

### 5.4 `button_audit` 변경이 다른 검사에 준 영향

UI crate 전체(두 설정)와 앱의 `button_audit` 사용 검사 전부(`application-file-loading-layout-tests.rs`, `file-loading.rs`, `preview_status.rs`, `preview_spreadsheet_surface.rs`, `problems-tests.rs`, `git-claude-diff-tests.rs`, `preview-tooltip-tests.rs`, `terminal_surface.rs`, `application-welcome-layout-tests.rs`)를 실행했고 결과가 바뀐 검사는 CI 설정의 workbench 네 검사(실패 → 통과)뿐입니다. 통과에서 실패로 바뀐 검사는 없습니다.

## 6. 같은 부류 점검 (빌드 환경에 달린 값을 그려 위치를 단언하는 UI 검사)

찾은 방법: `rg -n "panicked at|Backtrace|env!\(|file!\(\)|current_dir|home_dir|CARGO_MANIFEST_DIR"`, `rg -n "temp_dir\(\)|std::env::var\(|tempfile::"`(UI `src`·`tests`), 실제 panic 을 일으키는 검사 `rg -l "inject_panic|inject_instance_panic|inject_paint_panic|errorBoundary\."`.

| 곳 | 빌드 환경 값 | 판정 | 처리 |
| --- | --- | --- | --- |
| `tests/workbench.rs` `assert_fallback`을 지나는 fallback 검사(실제 panic, 실제 backtrace) | backtrace 줄 수·줄 길이(debuginfo) | 결과가 값에 달렸음(이번 CI 실패) | 측정(4.2)과 제품(4.1)으로 고침. stack 상자는 영역 폭·128 로 묶이고 측정은 보이는 부분이라 backtrace 길이와 무관 |
| `src/error-boundary-tests.rs` `개발_빌드의_stack이_넘치면_…` | 실제 backtrace 가 400×128 보다 커야 "막대 오른쪽 끝 = 영역 오른쪽" 이 맞음 | 결과가 값에 달렸음(지금 두 설정은 전제가 맞아 통과) | 정해진 stack(20줄 × 120열)을 `fallback_with_stack`로 넣고, 전제(폭 > 400, 높이 > 128)를 단언으로 확인한 뒤 기존 단언 넷을 그대로 둠. 빠진 "렌더 → 주입 → fallback" 세 단언은 `reset_viewport는_…`이 같은 순서로 단언하고, 실제 panic 의 stack 표시는 workbench `cfg!(debug_assertions)` 단언(7396-7404·7734-7742행)이 덮음 |
| `tests/editor-boundary.rs` 438행 재시도 버튼이 pane 안 | backtrace 높이 | 값과 무관: stack 상자는 최대 128 이라 가장 큰 경우가 지금 실행되는 경우 | 바꾸지 않음 |
| workbench 의 `panicked at ` 단언 | `debug_assertions`(프로필, debuginfo 아님) | 원본 `import.meta.env.DEV`와 같은 조건이고 `cfg!(debug_assertions)`로 감쌌음 | 바꾸지 않음 |
| `src/lucide-icons-tests.rs` 83행 `CARGO_MANIFEST_DIR` | 저장소 경로 | 자원 파일을 읽을 뿐 그리지 않음 | 해당 없음 |
| `temp_dir()` 경로(UI 21개 파일 32곳) | 임시 디렉터리 경로 길이 | `rg -n -A2`로 읽어 31곳은 `AppPaths::new` 데이터 경로(테마·설정·키 바인딩 저장소), `tests/document_admission.rs` 28행은 파일 적재 판정의 프로젝트 root 이고, 어느 것도 화면에 그린 뒤 위치를 단언하지 않음 | 해당 없음 |
| `tests/snippet-*.rs`의 `TAIDE_M8_ORACLE_BUN`·`CARGO_MANIFEST_DIR` | oracle 실행 경로 | 위치 단언 아님 | 해당 없음 |

앱 crate 의 `application-error-boundary-tests.rs`는 재시도 버튼을 접근성 노드 위치로 눌러 stack 높이와 무관합니다(앱은 이 lane 범위 밖, 확인만).

## 7. 원본과 다르게 둔 점

- `p-4`: native fallback 은 원본의 안쪽 여백 16px 를 빼지 않는 기존 결정(`2026-10-27-native-error-boundary-foundation.md` 83행)이라 `max-w-full`이 영역 폭입니다(원본은 영역 − 32). 이 lane 은 바꾸지 않았습니다(좁은 rail 줄바꿈은 fix-desktop-17).
- 막대 모양은 fix-desktop-12 의 egui 기본 막대(10px, 둥근 thumb, track 모서리 5)입니다.
- 측정의 한계: `button_audit`는 이제 보이는 부분만 재므로 자기 clip 밖으로 넘친 내용(이번 제품 결함처럼 scroll viewport 밖으로 나간 글)은 `content_block`으로 드러나지 않습니다. 그런 결함은 화면별 전용 검사(이번에는 (나)의 "첫 글자가 상자 왼쪽" 단언)로 잡습니다.

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 저장소 루트에서 `./start.sh --fallback sidebarPanel`(또는 `app`·`editorArea`, `start.sh` 25-28행)로 개발 빌드를 격리 데이터로 실행해 fallback 을 띄움(`docs/quality-assurance/2026-12-01-native-manual-checksheet.md` R절) | stack 의 각 줄이 상자 왼쪽 끝에서 `panicked at …`·frame 번호부터 보이고, 상자는 영역 폭(또는 그보다 좁은 stack 이면 그 폭)·최대 128px 높이로 영역 가로 가운데에 놓임 | 원본 76행 `max-h-32 max-w-full overflow-auto text-left` |
| 그 stack 을 트랙패드·휠로 가로·세로 스크롤하고, 막대를 끌어 오른쪽 끝·아래 끝까지 감 | 가장 긴 줄의 끝까지, 마지막 frame 까지 보임. 막대는 10px, 둘 다 보이면 모서리 칸이 track 색 | 원본 `overflow-auto`, `global.css` 325-345 |
| 같은 화면을 설치된 TAIDE(Tauri) 개발 빌드의 fallback 과 비교할 수단은 없음(체크시트 R절) | 세로 막대가 있을 때 상자 폭이 "글 폭 + 10"인지(WebKit 의 shrink-to-fit 폭에 막대 포함 여부)는 원본 실측이 없어 native 결정으로 둠 | 2절 |

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 소수 폭 경계 | 영역 폭이 소수(예 399.6)이고 stack 폭이 영역 폭보다 크지만 그 올림보다 작을 때(399.6 < 폭 ≤ 400) | `stack_box_size`는 `content > max`, egui 는 `ceil(inner) < content`로 넘침을 판정해 1px 안쪽의 드문 경우만 다름 | 막대 없이 10px 빈 칸이 생기고 글이 1px 안쪽 잘림 | 분할 pane 폭이 소수인 실기에서 보이면 `ceil` 기준으로 맞추고 검사 추가 |
| 새 lib 검사 5건의 고치기 전 실패 출력(리뷰 반영의 stack 크기 검사 포함) | 27328e5e 의 `error-boundary.rs`·`button-audit.rs`로 실행 | 제품 코드를 되돌리지 않는 규칙, 앞 작업자 기록 없음, lane 은 worktree 를 만들 수 없음 | 검사가 옛 결함을 잡는다는 근거가 코드 읽기와 "입력이 옛 측정을 가른다"는 실행 단언(10.2절)뿐 | 병합 전 메인이 별도 worktree 에서 옛 제품 코드 + 새 검사로 실행 |
| 글 원점 반올림과 합의 f32 오차 | 앞으로 바꾸거나 새로 넣는 stack 문자열에서 상자 왼쪽(또는 스크롤 뒤 글 왼쪽)의 소수부가 .5 에 3e-5 안으로 가까울 때 | 지금 입력은 결정적이고 두 설정에서 통과 | (나)의 "스크롤 뒤 줄 끝 = 상자 오른쪽"(`(scrolled.text.right() - scrolled.viewport.right()).abs() <= 0.5`)이 0.5 를 f32 오차만큼 넘어 실패할 수 있음 | 그 검사의 입력을 바꿀 때. 10.1절 표의 반올림 행 참고 |
| 앱 lib 전체·bun oracle 6건(10.3절) | 필터 없는 실행 | 메인 병합 게이트 몫(지시), worktree 에 node_modules 없음 | 없음(이 lane 은 앱·snippet 을 바꾸지 않음) | 병합 게이트 |

## 10. 수정 (리뷰 반영, 2026-12-16)

차단 항목은 없었습니다. 과대 판정 4건과 비차단 항목을 실제 코드·CI 로그·`--list`로 확인해 아래처럼 처리했습니다. 이 절에서 바꾼 코드는 검사 파일 2개(`native/taide-native-ui/src/button-audit-tests.rs`, `native/taide-native-ui/src/error-boundary-tests.rs`)뿐이고 제품 코드(`error-boundary.rs`, `button-audit.rs`)와 `tests/workbench.rs`, 앱 crate 는 바꾸지 않았습니다.

### 10.1 항목별 처리

| 리뷰 항목 | 확인 | 처리 |
| --- | --- | --- |
| 과대 1: `ci18-build-dependent-tests`가 fixed 인데 적힌 새 `button_audit` 검사의 고치기 전 실패 출력이 없음 | 맞음. 다만 이 id 의 증상(CI 설정에서만 workbench 네 검사 실패)은 고치기 전 실패가 측정돼 있습니다(CI ui.log 1611행 `96 passed; 4 failed`, 메인 재현 `0 passed; 4 failed; 96 filtered out`, 5.2절). 판정 표가 그 검사를 이 id 에 적지 않았습니다 | 1절 판정 표에 "고치기 전 실패를 잰 검사"(workbench 네 검사, CI 설정)와 "옛 코드 실행 기록이 없는 새 회귀 검사"를 나눠 적었습니다. 새 `button_audit` 검사에 입력이 옛 측정을 가르는지 보는 단언 둘을 더해 실행했습니다(10.2). 옛 코드로 실행한 기록은 여전히 없어 9절 부채로 둡니다. 증상의 전·후가 모두 측정됐으므로 판정은 fixed 를 유지합니다 |
| 과대 2: 20 문서·기능표의 "같은 필터 1138 통과·4 실패"는 측정값이 아님 | 맞음. 5.1절의 CI 합계 1172 에서 34 를 뺀 계산값입니다 | 두 문서에서 그 문장을 지우고 측정값끼리의 binary 별 비교(10.3)로 바꿨습니다. 5.3절 행에는 계산값이라고 적었습니다 |
| 과대 3: "(snippet oracle 34 제외)"의 34건은 oracle 검사만이 아님 | 맞음. `cargo test … --lib -- snippet_ 설치된_monaco --list`와 `grep -n "TAIDE_M8_ORACLE_BUN"`으로 다시 셌습니다. bun oracle 을 쓰는 검사는 6건(`tests/snippet-parser.rs` 129·291·453·695·809행, 809행이 `설치된_monaco…`, `tests/snippet-session.rs` 463행)이고 나머지 28건은 이름에 `snippet_`이 있어 빠졌습니다. lib 의 3건은 `snippet_catalog::tests::앱_전체_snippet_catalog는_…`, `snippet_edit::tests::승인된_snippet_쓰기만_…`, `toast::tests::snippet_toast는_…`입니다(리뷰가 적은 settings-view·editor-completion 이 아님). `설치된_monaco`는 lib 이 아니라 snippet-parser 의 oracle 검사입니다 | oracle 6건만 `--skip`으로 빼고 UI crate 전체를 두 설정에서 다시 실행했습니다(1175 통과, 6 filtered, 10.3). 20 문서·기능표·5.3절의 표현을 고쳤습니다 |
| 과대 4: 16 문서의 "fallback 가운데 단언이 backtrace 길이와 무관"은 길이를 바꿔 잰 값이 없음 | 맞음 | stack 크기를 바꿔 가는 검사를 새로 썼습니다(10.2). 16 문서 문장을 "구조상 달리지 않음, 확인한 범위는 정해진 stack 16가지 크기와 두 빌드 설정의 실제 backtrace 두 길이, 그 밖의 실제 길이는 잰 값 없음"으로 고쳤습니다 |
| 비차단: 새 lib 검사 4건의 고치기 전 실패를 실행으로 확인하지 않음 | 맞음 | 9절 부채를 5건(새 stack 크기 검사 포함)으로 고쳤고, 메인이 병합 전에 돌릴 때의 예상 실패 지점을 10.4 에 적었습니다 |
| 비차단: 병합 충돌 위험 (a) 기능표 commands-ui-82 셀 끝, (b) 16·20 문서의 같은 위치, (c) `error-boundary.rs` `fallback`의 이웃 hunk | 맞음 | 10.4 병합 안내 |
| 비차단: `button_audit`가 보이는 부분만 재므로 fix-desktop-17 의 새 훑기 검사를 병합 뒤 다시 봐야 함 | 맞음 | 10.4 병합 안내 |
| 비차단: (가)(나)(다)의 `is_near` 허용 오차 0.5 가 반올림 최대값과 같아 여유가 없음 | 일부 맞음. 원점끼리의 비교(`is_near(viewport.min, text.min)`, (나)의 첫 글자 왼쪽)는 차이가 정확히 `round(m) − m`입니다. egui 가 내용 원점을 `round_to_pixels`(벤더 `scroll_area.rs` 803-805)로 맞추고 clip 은 맞추지 않는데, 두 값이 서로 두 배 안이라 f32 뺄셈이 정확하므로 0.5 를 넘을 수 없습니다. 원점에 크기를 더한 값끼리의 비교((가)의 `max`와 글 가운데, (나)의 스크롤 뒤 줄 끝)는 합의 반올림 오차(값 400 안팎에서 약 3e-5)가 더해져, 원점 소수부가 .5 근처이면 0.5 를 넘을 수 있습니다 | (가)를 "상자 원점 = 글 원점(원점끼리), 상자 크기 = 글 크기, 상자 가운데 = 영역 가운데"로 바꿔 반올림에 달리지 않게 했습니다(단언의 뜻은 같음). (나)의 스크롤 뒤 줄 끝은 바꾸지 않고 9절 부채로 남겼습니다. (다)는 원점끼리와 크기만 비교해 해당 없습니다 |
| 비차단: `개발_빌드의_stack이_넘치면_…`에서 panic → fallback 앞쪽 세 단언을 뺀 것 | 리뷰 설명과 같음(왼쪽 시작은 (나)가 전담) | 바꾸지 않음 |
| 비차단: 세로 막대가 있을 때 "글 폭 + 10"은 native 결정, 소수 폭 경계 부채 | 2·8·9절에 이미 있음 | 바꾸지 않음 |

### 10.2 검사 변경

- `button_audit::tests::스크롤_영역이_자른_글은_보이는_부분만_재고_스크롤_막대는_내용_묶음에_든다`: 마지막 pass 의 출력을 남겨 두 단언을 더했습니다. (1) 잘리지 않은 글 전체 rect 가 상자보다 가로·세로 모두 큽니다. 옛 `collect`처럼 도형 전체 rect 를 재면 묶음이 상자보다 커지거나(가운데가 영역 안일 때) 글이 빠집니다(가운데가 영역 밖일 때). (2) 보이는 글만의 묶음은 상자 왼쪽 위에서 시작하고 오른쪽·아래가 막대 폭(`ui_scroll::DEFAULT_BAR_SIZE`)만큼 모자랍니다. 막대 노드를 합치지 않으면 묶음이 상자가 되지 않음을 실행으로 보입니다. 기존 단언(묶음 = 상자)은 그대로입니다.
- 새 검사 `error_boundary::tests::개발_빌드의_stack_줄_수와_줄_길이가_달라도_상자는_영역_폭과_128px_안이고_fallback_묶음은_가운데에_놓인다`: 정해진 stack 16가지(줄 `1·6·20·80` × 열 `4·40·80·400`, 각 줄은 `synthetic frame <n> ` 뒤 `x` 반복)를 `fallback_with_stack`로 넣고, 경우마다 상자(viewport ∪ 막대)가 영역 폭(400)·128px 안인지와 `button_audit::empty_state_findings`가 비는지(묶음 가운데와 버튼 훑기)를 단언합니다. 마지막으로 그 16가지에 "영역보다 넓은데 글 전체의 가운데가 영역 안"인 경우와 "글 전체의 가운데가 영역 밖"인 경우가 모두 있는지 단언합니다. 옛 측정은 앞의 경우 글 전체를 넣고 뒤의 경우 빼서, 결과가 backtrace 크기에 달렸습니다(3.2절). 이 단언이 통과하므로 이 검사는 두 경우를 모두 지납니다.
- `error_boundary::tests::개발_빌드의_stack이_좁고_낮으면_…`: "상자 = 글"을 `is_near(min) && is_near(max)`에서 `is_near(min) && 크기 차 ≤ 0.5`로, 가운데 단언을 글 가운데에서 상자(viewport) 가운데로 바꿨습니다(10.1의 반올림 행). 상자가 글 크기이고 원점이 0.5 안이므로 글 가운데도 0.5 안에 놓입니다.
- 실패 → 통과 기록이 없는 이유: 세 변경 모두 이미 고쳐진 제품 코드 위에서 쓴 검사라 처음 실행부터 통과했습니다. 제품 코드를 되돌리지 않는 규칙(04 문서 1.3)으로 옛 코드의 실패는 만들지 않았습니다(9절 부채).

### 10.3 검증 (모두 종료 코드 0)

| 명령 | 결과 |
| --- | --- |
| 수정 전 `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir …/targets/fix-desktop-18 --lib` | `567 passed; 0 failed`(이 절의 고치기 전 수) |
| `cargo test … --lib -- error_boundary button_audit` | `12 passed; 0 failed; 556 filtered out`(새 검사 추가 뒤와 (가) 변경 뒤 각 1회) |
| `cargo test … --no-fail-fast -- --skip snippet_variables는_실제_rope_선택과 --skip snippet_whitespace는_원본_삽입순서 --skip snippet_expansion은_원본_variable해석 --skip snippet_normalization은_원본_기본값 --skip 설치된_monaco --skip snippet_session은_원본_범위stickiness` (debug 정보 있음) | 1175 통과, 0 실패, 6 filtered(lib 568, workbench 100, 그 밖 35개 binary 507 통과, snippet-parser `5 passed; 5 filtered out`, snippet-session `4 passed; 1 filtered out`) |
| 같은 명령을 `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`, `--target-dir …/targets/fix-desktop-18-nodebug`로 | 1175 통과, 0 실패, 6 filtered(binary 별 수가 debug 설정과 모두 같음) |
| (가) 변경 뒤 `cargo test … --lib`, 두 설정 | 각각 `568 passed; 0 failed`(이 변경은 lib 검사 binary 만 바꿈) |
| `cargo clippy --quiet … --all-targets --features native-host,inspection … -- -D warnings`, `cargo check --quiet … --all-targets --features native-host,inspection` | 통과(경고는 벤더 egui 의 기존 deprecated 하나) |
| `cargo fmt --manifest-path …/taide-native-ui/Cargo.toml -- --check` | 통과 |

측정값끼리의 binary 별 비교(고치기 전은 CI ui.log 의 `test result` 줄, CI 설정, 필터 없음): lib 563 → 568(새 lib 검사 5: 앞 작업자의 4 와 10.2 의 stack 크기 검사), workbench `96 passed; 4 failed` → `100 passed`, snippet-parser 10 → 5 통과·5 filtered, snippet-session 5 → 4 통과·1 filtered, 나머지 통합 검사 33개 binary 와 doc-tests(0건)는 같은 수입니다. 합계는 고치기 전 1172 통과·4 실패(전체 1176), 고친 뒤 1175 통과·6 filtered(전체 1181 = 1176 + 새 검사 5)입니다.

앱 crate 검사는 다시 실행하지 않았습니다. 이 절의 변경은 UI lib 의 `#[cfg(test)]` 모듈뿐이라 앱이 쓰는 UI 라이브러리 코드가 그대로이므로 5.3절의 앱 lib 37건 결과를 그대로 씁니다. `string_audit`는 사용자 문구를 추가하지 않아 실행하지 않았습니다.

### 10.4 병합 안내

- 충돌 위치: (a) 기능표 commands-ui-82 행의 셀 끝에 이 lane 의 "갱신(2026-12-16, fix-desktop-18 fallback-stack)" 문장을 붙였습니다. fix-desktop-17 이 같은 행을 고치면 같은 줄이 충돌하므로 두 문장을 모두 남깁니다. (b) 16 문서 commands-ui-82 절의 마지막 갱신 줄 뒤와 20 문서 31-B2 의 마지막 갱신 문단 뒤에 한 줄·한 문단씩 붙였습니다. 같은 자리에 다른 lane 의 줄이 오면 둘 다 남깁니다. (c) `error-boundary.rs` `fallback`에서 이 lane 은 stack galley 와 상자 크기 묶음, `stack_height = size.y + GAP`, stack 그리기 블록(`allocate_ui_with_layout` + `min_scrolled_*`)을 바꿨습니다. fix-desktop-17 이 같은 함수의 label·description 줄바꿈과 `content` 높이 식을 바꾸면 이웃 hunk 가 충돌하므로, 높이 식에는 이 lane 의 `stack_height`를 넣고 label·description 쪽은 fix-desktop-17 것을 씁니다.
- `button_audit` 측정 변경: `content_block`은 이제 보이는 부분(rect ∩ clip)과 egui 기본 막대 노드를 잽니다. fix-desktop-17 의 `button_audit` 훑기 검사가 옛 측정(잘리지 않은 rect)에서 만들어졌다면, 병합 뒤 그 검사를 다시 실행하고 clip 밖으로 넘친 글을 `content_block`으로 잡으려던 단언이 있으면 그 화면 전용 단언으로 옮겨야 합니다(7절).
- 9절 부채를 닫는 방법: 별도 worktree 에서 27328e5e 의 `native/taide-native-ui/src/error-boundary.rs`·`button-audit.rs`와 이 lane 의 검사 파일 2개로 `cargo test … --lib -- error_boundary button_audit`를 실행합니다. 코드 읽기로 예상한 첫 실패 지점: `스크롤_영역이_…`는 "the visible text ends one bar short" 단언(옛 `collect`가 잘리지 않은 rect 를 돌려줌), (가)는 "the box is the size of its text"(옛 상자의 64px 최소 높이), (나)는 "the first glyph starts at the box's left edge"(CI 가 잰 옛 글 왼쪽 −758.8 과 같은 원인), (다)는 "the text starts at the box's top left"(옛 상자는 왼쪽, 글은 가운데), stack 크기 검사는 좁은 stack 경우의 `empty_state_findings`(옛 상자가 영역 왼쪽에 놓임). 다섯 검사 모두 실행 기록이 아니라 예상입니다.

## 11. 메인 확인 (2026-12-16 19:45, 병합 뒤)

9절의 부채(새 lib 검사 5건을 옛 제품 코드로 실행한 실패 기록이 없음)를 10.4절의 방법으로 닫았습니다.

- 방법: 병합 커밋 `51d3e685` 로 임시 worktree 를 만들고 `native/taide-native-ui/src/error-boundary.rs` 와 `button-audit.rs` 두 파일만 `27328e5e` 의 내용으로 바꾼 뒤(검사 파일은 이 lane 의 것 그대로) `cargo test --quiet --manifest-path <임시 worktree>/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir <lane target> --lib --no-fail-fast -- error_boundary button_audit` 를 실행했습니다. 임시 worktree 는 실행 뒤 지웠습니다.
- 결과: 종료 코드 101, 7 통과·5 실패. 실패한 다섯이 새 검사 다섯과 같습니다(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/fix-desktop-18-before.log`).

| 검사 | 옛 코드에서의 실패 메시지 |
| --- | --- |
| `개발_빌드의_stack이_좁고_낮으면_…` (가) | `error-boundary-tests.rs:227` `the box is the size of its text and starts where it does`: 글 `[[100.7 146.0] - [299.3 174.0]]`, 상자 `[[0.0 146.0] - [400.0 210.0]]`(상자가 영역 폭이고 64px 높이) |
| `개발_빌드의_stack이_영역보다_넓으면_…` (나) | `error-boundary-tests.rs:262` `the first glyph starts at the box's left edge`: 글 `[[-161.2 139.0] - [561.2 181.0]]`(왼쪽이 음수 x) |
| `개발_빌드의_stack이_128px보다_높으면_…` (다) | `error-boundary-tests.rs:304` `max-h-32 box of the text's width and its bar`: 글 `[[140.8 96.0] - [249.2 376.0]]`, 상자 `[[0.0 96.0] - [390.0 224.0]]`. 10.4절이 예상한 단언(`the text starts at the box's top left`)보다 앞의 단언에서 먼저 실패했습니다 |
| `개발_빌드의_stack_줄_수와_줄_길이가_달라도_…` | `error-boundary-tests.rs:348` `content [[-95.0 101.0] - [495.0 209.0]] is [0.0 5.0] off the center of [[0.0 0.0] - [400.0 300.0]]` |
| `스크롤_영역이_자른_글은_…` | `button-audit-tests.rs:204` `the visible text ends one bar short of the box's right and bottom edges`: 잰 값 `[[100.0 40.0] - [654.1 340.0]]`(잘리지 않은 전체 rect), 기대 `[[100.0 40.0] - [300.0 160.0]]` |

같은 검사들은 최종 코드에서 통과합니다(10.3절). 이로써 새 검사 다섯 모두 "고치기 전 실패 → 고친 뒤 통과"가 실행으로 확인됐습니다.
