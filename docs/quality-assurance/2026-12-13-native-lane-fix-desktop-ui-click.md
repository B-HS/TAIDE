# 2026-12-13 native lane fix-desktop-ui 1/3: click (user-1)

lane `fix-desktop-ui`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui`(브랜치 `lane/fix-desktop-ui`, 시작 커밋 `da85431e`, 시작 시 미커밋 변경 없음). 버그 문서: `docs/bug/2026-12-13-native-explorer-row-text-selection.md`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-1 | fixed (이름 글자 위 클릭, 데스크톱과 원격 탐색기 행). 아이콘 위 클릭은 수정 전 모의·수정 뒤 실제 App에서 모두 동작해 실패가 재현되지 않음(2.3절·8.2절), 사용자 실기로 확인 | `native/taide-native-ui/src/presentation.rs`(새 `disable_label_text_selection`), `native/taide-native-app/src/application.rs`(시작 경로에서 호출 1줄), `native/taide-native-app/src/presentation.rs`(재수출 1개), 리뷰 반영: `native/taide-native-ui/src/explorer.rs`(행 이름 label 2곳 `.selectable(false)`) | UI `explorer::tests::행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`, UI `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`, UI `presentation::tests::disable_label_text_selection은_모든_테마_style의_label_선택을_끄고_테마가_바뀌어도_유지한다`, 실제 App `application::explorer_search_tests::실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_글자를_고르지_않고_폴더를_펼치고_접으며_파일을_연다`(8절에서 이름을 바꿈, 옛 이름 `실제_app_탐색기_행_이름_글자_위_클릭은_글자를_고르지_않고_폴더를_펼치고_파일을_연다`) |

검사 파일: `native/taide-native-ui/src/explorer-tests.rs`, `native/taide-native-ui/src/presentation-tests.rs`, `native/taide-native-app/src/application-explorer-search-tests.rs`(끝에 추가).

## 2. 원인과 원본 근거

### 2.1 원본

- `src/shared/styles/global.css` 311-319: `body { ...; user-select: none; }`. 앱 전체 글자 선택이 기본으로 꺼져 있습니다.
- `src/features/explorer/file-tree-row.tsx` 54-82: 행 `div` 하나가 `onClick`·`onDoubleClick`을 받고 class에 `select-none`. chevron·아이콘·이름 `span`은 클릭을 따로 받지 않으므로 행 어디를 눌러도 같은 클릭입니다.
- 원본에서 글자를 고를 수 있는 곳(전수 grep `user-select`·`select-`): `src/features/settings/remote-section.tsx` 91(`select-all`, 원격 접속 URL), `src/features/settings/sync-section.tsx` 51(`select-all`, 토큰 생성 URL), Monaco 내부의 `.monaco-hover`(`node_modules/monaco-editor/esm/vs/base/browser/ui/hover/hoverWidget.css` 10), 진단 view zone `.marker-widget .descriptioncontainer`(`.../gotoError/browser/media/gotoErrorWidget.css` 32), action widget hover 머리(`.../actionWidget/browser/actionWidget.css` 489), diff 삭제 줄(`.../diffEditor/style.css` 431), 편집기 본문·입력란. `select-text`를 쓰는 곳은 없습니다.

### 2.2 native 결함

- `native/taide-native-ui/src/explorer.rs` `render_rows`: 행 전체 클릭 `ui.interact(row_rect, .., Sense::click())`(1527-1531) 뒤에 이름 `egui::Label::new(name).truncate()`(1603·1607)를 추가합니다.
- `Label`은 `selectable` 미지정 시 `style.interaction.selectable_labels`(기본 `true`, `native/vendor/egui-input/src/style.rs` 1489)를 따르고 그때 `Sense::click_and_drag()`를 더합니다(`native/vendor/egui-input/src/widgets/label.rs` 141-169).
- hit test는 직접 맞은 클릭 위젯 중 나중에 등록된 것을 고릅니다(`native/vendor/egui-input/src/hit_test.rs` 422-444, 동률이면 마지막). 이름 글자 위는 label이 클릭을 받고 글자 선택을 시작하며 행 `clicked()`는 거짓입니다.
- 전역으로 label 선택을 끄는 코드는 이력 전체에 없었습니다(`git log -S selectable_labels -- native`: `40057316` 벤더 코드, `913bcf5b` 진단 hover 지역 설정뿐).
- 언제부터: 첫 native 체크포인트 `40057316`(2026-10-06) `native/taide-native-app/src/explorer.rs` 902(`Sense::click()`) → 914(`RichText::new(&row.name)` label). `3b5e1cc4`(2026-11-03)가 `Label::new(name).truncate()` 형태로, `598f4ce9`(2026-12-04)가 UI crate로 옮겼습니다.
- 기존 검사가 놓친 이유: 실제 App 행 클릭 검사가 모두 `row.left() + ROW_CLICK_INSET`(8px, chevron 자리)을 눌렀습니다(`application-explorer-search-tests.rs` 567·1183·1262행 등).

### 2.3 아이콘 위 클릭 진술

아이콘·chevron은 `painter`로만 그립니다(`explorer.rs` 428-456 `RowIcon::paint`, `glyph-icons.rs` 659-669). 수정 전 하네스(`Context::default()`, 앱과 같은 기본 style)에서 아이콘 중심과 chevron 중심 클릭은 `Toggle`/`Open`을 냈고 실패 목록에 들지 않았습니다(3절). 실제 App의 기존 폴더 행 검사도 chevron 자리 클릭으로 통과해 왔습니다. 아이콘 위 실패는 재현하지 못했고, 아이콘 바로 오른쪽 이름 시작점을 누른 경우를 아이콘으로 본 것일 수 있어 사용자 실기 항목(6절)으로 남깁니다. 수정 뒤 검사는 이름·아이콘·chevron 세 좌표를 모두 단언합니다. 리뷰 반영 때 실제 App에서도 수정 전 상태를 모의해 아이콘 클릭이 동작함을 확인했습니다(8.2절).

## 3. 실패 검사 → 통과 기록

UI 하네스(수정 전 판: `Context::default()`로 그림, 모든 좌표의 누락을 모아 한 번에 단언).

```
cargo test --quiet --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir .../targets/fix-desktop-ui --lib -- explorer::tests::행의_이름_글자
panicked at src/explorer-tests.rs:370:5:
[
    "src name: [] None Some(true)",
    "main.rs name: [] None Some(true)",
]
test result: FAILED. 0 passed; 1 failed
```

(형식: `이름 좌표: actions selected 글자선택`. 이름 클릭은 intent 없음·선택 행 없음·label 글자 선택 생김. `icon`·`chevron`은 목록에 없음 = 통과.)

이어서 Git 장식 행의 이름 label(`explorer.rs` 1600-1604, `allocate_ui_with_layout` 안)도 덮도록 각 행을 장식 없음/있음 두 번 그리게 넓혔고, 앱 style 적용 줄을 잠시 빼고 실행해 두 label 경로가 모두 실패함을 확인한 뒤 되돌렸습니다.

```
panicked at src/explorer-tests.rs:384:5:
[
    "src name git=false: [] None Some(true)",
    "src name git=true: [] None Some(true)",
    "main.rs name git=false: [] None Some(true)",
    "main.rs name git=true: [] None Some(true)",
]
test result: FAILED. 0 passed; 1 failed; 487 filtered out
```

실제 App(수정 전):

```
cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --locked --offline --target-dir .../targets/fix-desktop-ui --lib -- 실제_app_탐색기_행_이름_글자_위_클릭은 --test-threads=2
panicked at src/application-explorer-search-tests.rs:1356:5:
assertion `left == right` failed
  left: Some(true)
 right: Some(false)
test result: FAILED. 0 passed; 1 failed; 1412 filtered out
```

(폴더 이름 글자 클릭 직후 label 글자 선택이 생김.)

수정 뒤: 하네스는 앱 시작 경로와 같은 `crate::presentation::disable_label_text_selection`을 적용한 context로 그립니다. 실제 App 검사는 검사 쪽 style 조작 없이 `NativeApplication::new`가 적용한 style 그대로 지나갑니다.

```
UI --lib -- explorer::tests presentation::tests            (Git 장식 확장 뒤 재실행)
test result: ok. 7 passed; 0 failed; 481 filtered out
App --lib -- explorer settings status auxiliary_window problems presentation string_audit project_rail tab_ breadcrumb --test-threads=2 --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다
test result: ok. 274 passed; 0 failed; 1139 filtered out
App --lib -- explorer_search_tests --test-threads=2          (앱 검사 파일 cargo fmt 뒤 재실행)
test result: ok. 13 passed; 0 failed; 1400 filtered out
```

## 4. 검증 (실제 명령과 수)

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui`.

| 검사 | 수정 전 | 수정 뒤 |
| --- | --- | --- |
| UI crate 전체 `cargo test --quiet --no-fail-fast --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco의` | 1013 passed, 0 failed(lib 483) | 1015 passed, 0 failed(lib 485, 새 검사 2) |
| 앱 lib 필터 `-- explorer settings status auxiliary_window problems presentation string_audit project_rail tab_ breadcrumb --test-threads=2 --skip <휴지통 검사>` | 270 passed, 4 failed(3건은 `native-lsp-mock` 미빌드로 `tests/support/lsp-mock.rs:11` panic, 1건은 새 실패 검사) | 274 passed, 0 failed(LSP mock 빌드 뒤) |
| `string_audit`(위 필터에 포함) | 통과 | 통과(새 사용자 문구 없음) |
| `cargo check --quiet --all-targets` UI(`--features native-host,inspection`) | - | 통과 |
| `cargo check --quiet --all-targets` 앱 | - | 통과 |
| `cargo fmt -- --check` UI·앱 | - | 통과(앱 검사 파일 1곳은 `cargo fmt`로 맞춘 뒤 `check --all-targets`와 `explorer_search_tests` 13건을 다시 돌림) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | - | 통과(기존 경고만) |

- `--skip snippet_`만으로는 `tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`가 걸러지지 않아(worktree에 `node_modules` 없음) 이름으로 함께 뺐습니다. 이 lane 변경과 무관하며 메인 병합 게이트에서 실행합니다.
- 실제 앱 경로 도달: `main.rs` → `NativeApplication::new`(`application.rs`, `presentation::apply_text_styles` 다음 줄에서 `disable_label_text_selection`) → 사이드바 region `explorer_search.rs` `show_with_icons`(1985행) → `taide_native_ui::explorer::Explorer::render_rows` → `finish_explorer`. 실제 App 검사가 이 경로를 지나 폴더 펼침과 `TabKind::File` 탭 생성을 단언합니다.

## 5. 같은 원인 전수 조사

방법: UI·앱 crate 비검사 소스에서 `Label::new(`·`ui.label(`·`ui.heading(`·`ui.colored_label(`·`ui.small(`·`ui.monospace(` 등 label 위젯을 모두 찾고(rg), 요청된 화면은 글자를 그리는 방식과 클릭 대상과의 등록 순서를 읽었습니다. 조치는 모두 같은 전역 기본값 하나입니다(화면별 `.selectable(false)` 추가 없음).

| 화면 | 파일:줄 | 글자 그리는 방식 | 원본에서 선택 가능? | 조치 |
| --- | --- | --- | --- | --- |
| 탐색기 트리 행 이름 | UI `explorer.rs` 1603·1607 | 기본값 `Label`, 행 클릭(1527) 뒤에 등록되어 클릭을 가로챔 | 아니오(`file-tree-row.tsx` 62 `select-none`) | 전역 끄기로 해소, 검사 3건. 리뷰 반영: 행 label `.selectable(false)`로 원격도 해소, 검사 1건 추가(8절) |
| 탐색기 생성·이름 변경 초안 | UI `explorer.rs` 1472·1513 | `TextEdit` | 입력란(선택 가능) | 해당 없음 |
| 탐색기 루트 누락 안내 | UI `explorer.rs` 1152·1164 | 기본값 `Label`, 정적 | 아니오(body) | 전역 끄기로 선택 불가 |
| 검색 결과 행 | 앱 `search-results.rs` | `painter`(label 위젯 없음) | 아니오(`search-match-row.tsx` 33) | 해당 없음 |
| Git 변경 목록 | UI `git-scm.rs` | `painter`(`action.label()`은 문자열 메서드) | 아니오(`status-row-item.tsx` 56) | 해당 없음 |
| 아웃라인·심볼 | 앱 `symbol-outline.rs`, UI·앱 `symbol-sidebar.rs` | `painter` | 아니오(`outline-symbol-row.tsx` 65) | 해당 없음 |
| 명령 팔레트 항목 | UI `command-palette.rs` | `painter` | 아니오(`command.tsx` 112) | 해당 없음 |
| 탭 제목 | UI `shell.rs` `fn tab`(2245~) | `painter`(label 위젯 없음) | 아니오(`tab-item.tsx` 51) | 해당 없음 |
| 제목줄 제목·branch | UI `shell.rs` 1164·1182 | `Label::selectable(false)` 명시 | 아니오(`title-bar.tsx` 19) | 변경 없음 |
| 프로젝트 rail | UI `shell.rs` 1483-1500 | `click_and_drag` 버튼 + `painter` 아이콘 | 아니오(body) | 해당 없음 |
| 슬롯 머리 프로젝트명 | UI `shell.rs` 1758 | 기본값 `Label`, 클릭 대상 아님 | 아니오(body) | 전역 끄기로 선택 불가 |
| 설정 사이드바 | UI `settings-view.rs` 949-963 | `egui::Button`(글자 선택 없음) | 아니오(body) | 해당 없음 |
| 설정 카드 제목·설명, 목록 이름(사용자 테마·플러그인·허용 호스트) | UI `settings-view.rs` 1014-1026·1495, `settings-sections-view.rs` 1970·3237 | 기본값 `Label`, 정적(옆 버튼은 별도 위젯) | 아니오(body) | 전역 끄기로 선택 불가 |
| 설정 스위치 줄 | UI `settings-view.rs` 2028-2044 | 기본값 `Label` 뒤에 줄 클릭 등록 → 클릭은 줄이 받았고 드래그만 글자 선택 | 아니오(body) | 전역 끄기로 드래그 선택도 없어짐 |
| 설정 URL 줄 | UI `settings-sections-view.rs` 2545-2554(2662·2970에서 사용) | `Label::selectable(true)` 명시 | 예(`select-all`) | 유지 |
| 상태바 항목 | 앱 `status-ide.rs` 204-210, `status-editor.rs` 122-132, `lsp-status.rs` 98-104, `status-error-banner.rs` 213, UI `status-chord.rs` 93-99 | `Label::selectable(false)` 명시 | 아니오(`status-bar.tsx` 97) | 변경 없음 |
| 메뉴 | UI `ui-menu.rs` | `painter`(label 위젯 없음) | 아니오(`context-menu.tsx` 44 등) | 해당 없음 |
| 편집기 hover 본문 | UI `editor-markup.rs` 517·532·614·731, `editor-documentation.rs` 937 | `Label::selectable(true)` 명시 | 예(`.monaco-hover`) | 유지 |
| 진단 hover | UI `editor-diagnostics.rs` 130 | tooltip 안 지역 style `selectable_labels = true` | 예(`.monaco-hover`) | 유지 |
| 진단 view zone 메시지 | UI `editor-problems.rs` 488-492 | `Label::selectable(true)` 명시 | 예(`gotoErrorWidget.css` 32) | 유지 |
| suggest 상세 detail 줄 | UI `editor-completion.rs` 1834 | 기본값 `Label` | 아니오(body, Monaco suggest CSS에 `user-select: text` 없음) | 전역 끄기로 선택 불가 |

요청 화면 중 label이 클릭 대상 위에 등록되어 클릭을 가로챈 곳은 탐색기 행뿐이라 다른 화면에 붙일 클릭 검사는 없습니다. 나머지 기본값 label은 원본처럼 선택만 꺼집니다.

## 6. 원본과 다르게 둔 점, 사용자 실기 항목

- 다르게 둔 점 없음. 명시 `.selectable(false)` 위치(상태바 5곳, 제목줄 2곳, `error-boundary.rs` 3곳, `tooltips.rs` 1곳, `system-usage-view.rs` 1곳)는 이제 기본값과 같아 중복이지만 범위 밖 정리라 두었습니다(보고만).
- 사용자 실기(데스크톱 앱, 격리 데이터):
    1. 탐색기에서 파일 이름 글자 위를 한 번 클릭 → 파일 탭이 열리고 행이 선택됨, 글자 선택 표시 없음. 근거: 2.1절 `file-tree-row.tsx`.
    2. 폴더 이름 글자 위, 폴더·파일 아이콘 위, chevron 위 클릭 → 펼침·접힘 또는 열기. 사용자 진술의 아이콘 위 실패가 남는지 확인(자동 검사로는 재현 안 됨, 2.3절).
    3. 이름 위에서 드래그 → 글자가 선택되지 않음. 진단 hover·진단 view zone·설정 Sync/Remote URL은 여전히 드래그로 선택되고 복사됨.
    4. (리뷰 반영) 원격 브라우저 클라이언트에서 탐색기 파일 이름 글자·폴더 이름 글자 위 클릭 → 파일 열림·폴더 펼침, 글자 선택 없음. 근거: 8절 원격 context UI 검사. 브라우저에서만 확인됩니다.

## 7. 테스트 부채·남은 범위

- 원격 브라우저 클라이언트: `native/taide-remote-web`는 egui 전역 style을 두지 않습니다(`rg set_visuals|apply_visuals|Visuals` 결과 없음, 리뷰 반영 때 `rg selectable_labels|all_styles_mut|set_global_style|global_style_mut|style_mut\(` 도 결과 없음). 원격 탐색기 행은 8절 행 수정으로 해소했습니다. 원격의 나머지 기본값 label(클릭을 가로채지 않는 정적 글자, 설정 스위치 줄의 드래그 선택)은 원격에서 여전히 선택됩니다. 원격 앱의 context 생성 직후(`src/canvas.rs` 119행 `creation.egui_ctx` 부근)에서 `taide_native_ui::presentation::disable_label_text_selection`을 한 번 부르는 일은 원격 lane 후속입니다. 실행 필요 시점: 원격 설정 화면 정리 때.
- 원본에서 선택 가능한데 기본값에 기대던 label: 조사 범위에서는 없었습니다. 새 화면이 원본 `select-all`/`user-select: text` 영역을 옮길 때는 `.selectable(true)`를 명시해야 합니다(이 기본값을 모르고 기대면 선택이 안 됨).
- 실행하지 않은 검사: 앱 lib 필터 없는 전체, `tests/` 통합 검사, `snippet-parser`·`snippet-session`의 bun oracle 검사(worktree에 `node_modules` 없음). 메인 병합 게이트에서 실행합니다.
- UI crate 전체 실행(1015 passed)은 Git 장식 확장 전 판입니다. 확장은 같은 검사 한 개 안의 반복만 늘렸고, 확장 뒤 `explorer::tests presentation::tests` 7건과 `cargo fmt --check`를 다시 통과했습니다.

## 8. 리뷰 반영 수정 (2026-12-13)

리뷰 차단 항목은 없었고, 과대 판정 1건(user-1 fixed)과 비차단 2건(원격 탐색기 행 잔존, 아이콘 진술 미재현)을 다뤘습니다.

### 8.1 원격 탐색기 행 (비차단 1 → 고침)

- 확인: 원격 `native/taide-remote-web/src/remote-surfaces.rs` 655 `slot.explorer.show_with_icons(..)`가 UI crate `Explorer::render_rows`를 지나고, remote-web 소스에 label 선택을 끄는 코드가 없습니다(7절 rg). 원격 행은 결함이 그대로였습니다.
- 원본 근거: `src/features/explorer/file-tree-row.tsx` 62 행 `div` class의 `select-none`. 원본은 전역 `body` 규칙과 별도로 행 자신에게도 선택 끄기를 둡니다. 행 이름 label 두 곳(`explorer.rs` 1603 Git 장식 있음, 1607 없음)에 `.selectable(false)`를 붙여 같은 뜻을 UI crate 안에 두었습니다. remote-web 소스·Cargo 파일은 바꾸지 않았습니다.
- 실패 검사: 기존 하네스 검사 본문을 `assert_row_clicks_open_or_toggle_without_text_selection(app_context: fn() -> egui::Context)`로 옮기고, 데스크톱 context(기존 이름)와 원격 context(`egui::Context::default`, 원격 클라이언트처럼 전역 style 없음) 두 검사가 부릅니다.

```
cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui/native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui --lib -- explorer::tests
explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다 --- FAILED
panicked at src/explorer-tests.rs:380:5:
[
    "src name git=false: [] None Some(true)",
    "src name git=true: [] None Some(true)",
    "main.rs name git=false: [] None Some(true)",
    "main.rs name git=true: [] None Some(true)",
]
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 486 filtered out
```

수정 뒤 같은 필터에 `presentation::tests`를 더해: `test result: ok. 8 passed; 0 failed; 482 filtered out`.

### 8.2 아이콘 위 클릭 진술 (과대 판정 → 근거 보강)

- 실제 App 검사를 넓혔습니다: 파일 2개(`icon.txt`, `name.txt`)와 폴더 1개로, 폴더 아이콘 클릭 → 펼침, 파일 아이콘 클릭 → `icon.txt` 탭, 폴더 이름 글자 클릭 → 접힘, 파일 이름 글자 클릭 → `name.txt` 탭, 매 클릭 뒤 글자 선택 없음. 아이콘 좌표는 행 사각형 안·이름 글자 왼쪽에 있는 텍스처 mesh(SVG 아이콘) 중 가장 오른쪽 것의 중심입니다(폴더는 chevron이 아닌 폴더 아이콘). 이름은 `실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_글자를_고르지_않고_폴더를_펼치고_접으며_파일을_연다`로 바꿨습니다.
- 수정 전 모의(임시, 실행 뒤 지움): 행 수정 전 UI crate에서 검사 안에 `context.all_styles_mut(|style| style.interaction.selectable_labels = true);`를 넣어 `NativeApplication::new`가 끈 선택을 다시 켜고 실행했습니다.

```
cargo test --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui -- 실제_app_탐색기_행_이름_글자와_아이콘 --test-threads=2
panicked at src/application-explorer-search-tests.rs:1407:5:
assertion `left == right` failed
  left: Some(true)
 right: Some(false)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1418 filtered out
```

1407행은 폴더 이름 글자 클릭 뒤 단언입니다. 앞의 폴더 아이콘 클릭(펼침 대기 통과)과 파일 아이콘 클릭(`icon.txt` 탭 대기 통과)은 수정 전 상태에서도 성공했습니다. 같은 모의의 첫 판(아이콘 1개 뒤 바로 폴더 이름)도 폴더 아이콘은 통과하고 폴더 이름 단언에서 실패했습니다.
- 판정: 실제 아이콘 렌더링과 실제 사이드바 경로에서도 아이콘 위 클릭은 수정 전부터 동작했습니다. 사용자 문장은 "아이콘과 글자 아닌 곳에서만 클릭된다"로 읽으면 이 결과와 같고, "아이콘도 글자도 아닌 곳"으로 읽으면 재현되지 않은 진술입니다. 확인된 결함(이름 글자 위 클릭)은 데스크톱·원격 모두 고쳐졌고 아이콘 클릭도 검사로 지키므로 판정은 fixed로 두고, 아이콘 진술은 사용자 실기(6절 2번)로 확인합니다. 실기에서 남으면 다른 원인이므로 새로 조사합니다.
- 모의 줄을 지운 뒤 행 수정과 함께 실행: `-- 실제_app_탐색기_행_이름_글자와_아이콘 fonts --test-threads=2` → `16 passed; 0 failed; 1403 filtered out`.

### 8.3 검증

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui`) | 결과 |
| --- | --- |
| UI 전체 `cargo test --quiet --no-fail-fast --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1018 passed, 0 failed(lib 487, workbench 77). 리뷰 반영 전 1017 + 새 원격 context 검사 1 |
| 앱 lib `-- explorer settings status auxiliary_window problems presentation string_audit project_rail tab_ breadcrumb fonts font_preview terminal_surface markdown font --test-threads=2 --skip <휴지통 검사 3개>` | 379 passed, 0 failed, 1040 filtered out |
| `cargo check --quiet --all-targets` UI(`--features native-host,inspection`)·앱 | 통과(vendor 기존 경고만) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과(기존 경고만) |
| `cargo fmt -- --check` UI·앱 | 통과 |

- 실제 앱 경로 도달은 4절과 같고, 원격 경로는 `remote-surfaces.rs` 655 → `Explorer::show_with_icons` → `render_rows`입니다. 원격 실제 클릭은 브라우저 실기(6절 4번)입니다.
- `string_audit`은 위 379개 안에서 통과했습니다. 새 사용자 문구는 없습니다.
