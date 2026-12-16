# 2026-12-15 native lane fix-desktop-12 2/3: scrollbar (s12-default-scrollbar)

대상 ID: `s12-default-scrollbar`(메인 채택 결정). 배경: `2026-12-15-native-lane-fix-desktop-10-visual.md` 2.5절, `2026-12-14-native-lane-fix-desktop-6-welcome.md` 6절·9절.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| s12-default-scrollbar | partial | `native/taide-native-ui/src/ui-scroll.rs`(공용 `show_default`), `shell.rs`(Welcome), `error-boundary.rs`(stack), `settings-sections-view.rs`(Performance pre, VSIX 후보 목록), `native/taide-native-app/src/domains/editor.rs`(원본이 지워진 초안 보기) | UI `ui_scroll::tests::기본_막대…` 3개, `welcome이_넘치면_…`, `welcome_열은_…`(낮은 창 기대값 갱신), `개발_빌드의_stack이_넘치면_…`, `performance_json이_넘치면_…`, `vsix_후보_목록이_넘치면_…`, 앱 실제 App `실제_원본이_지워진_초안_보기가_넘치면_…` |

partial 인 이유: 메인이 확인한 여섯 곳(native 대응 다섯 곳)은 모두 적용했지만, 1단계 rg 에서 기본 막대가 나오는 곳이 세 군데 더 나왔고(2.2절 표의 7~9행) 이번 묶음의 "고치는 파일" 밖이라 적용하지 않았습니다. 남은 것은 7절에 정확히 적었습니다.

## 2. 원본 근거

### 2.1 원본 기본 막대 규칙 (`src/shared/styles/global.css` 325-345, 토큰 107-109)

| 항목 | 원본 | native (`ui_scroll::show_default`) |
| --- | --- | --- |
| 폭·높이 | `::-webkit-scrollbar { width: 10px; height: 10px }` | `DEFAULT_BAR_SIZE` 10. egui `ScrollStyle { floating: false, bar_width: 10, bar_inner_margin: 0, bar_outer_margin: 0 }`(solid 계열, 벤더 `style.rs` 593-616·656-662) |
| 내용 폭 | 사용자 지정 `::-webkit-scrollbar` 가 있으면 WebKit 은 겹침형이 아닌 레이아웃 막대를 그려 상자 안에서 폭(높이)을 차지 | `floating: false` 라 `allocated_width` 10 만큼 inner 가 줄어듦(벤더 `scroll_area.rs` 758-763) |
| 넘치지 않을 때 | `overflow: auto` 는 넘칠 때만 막대 | `ScrollBarVisibility::VisibleWhenNeeded`, 넘침 판정은 egui 와 같은 `inner.ceil() < content`(벤더 1207-1210) |
| track | `::-webkit-scrollbar-track { background-color: var(--taide-scrollbar-track) }`, 모서리 없음 | egui 가 track 을 `visuals.extreme_bg_color` 로 그림 → `scrollbar.track` 토큰. 모서리는 thumb 와 같은 5(6절 차이) |
| corner | `::-webkit-scrollbar-corner { background-color: var(--taide-scrollbar-track) }` | 두 막대가 모두 보일 때 10×10 사각형을 `scrollbar.track` 으로 칠함(egui 는 corner 를 그리지 않음) |
| thumb | `background-color: var(--taide-scrollbar-thumb); border-radius: 9999px` | `widgets.inactive.bg_fill` = `scrollbar.thumb`, `corner_radius` 5(10px 막대에서 9999px 이 만드는 알약 모양), `foreground_color: false`(벤더 1503-1507 이 `bg_fill` 을 쓰게) |
| hover | `::-webkit-scrollbar-thumb:hover` → `--taide-scrollbar-thumb-hover` | `widgets.hovered.bg_fill` = `scrollbar.thumbHover`. egui 는 포인터가 thumb 안일 때만 hovered(벤더 1455-1468), track 위는 thumb 색 그대로 |
| active(끌기) | 규칙 없음. WebKit 은 thumb 를 누른 채 끄는 동안 hover 부분을 thumb 로 유지해 hover 색 | `widgets.active.bg_fill` = `scrollbar.thumbHover` |
| 단추 | `::-webkit-scrollbar-button` 규칙 없음 → 사용자 지정 막대라 단추 없음 | egui 막대도 단추 없음 |
| 가장자리 흐림 | 없음 | egui 0.36 기본 `ScrollFadeStyle { strength: 0.5 }`(벤더 795-802, 1576)을 이 막대에서는 0 |
| 나타나는 시점 | 레이아웃 단계에서 바로 | egui solid 는 막대 폭을 `animate_bool_responsive` 로 키우고(754-762) 넘침을 한 frame 늦게 반영. 직전 넘침 기록으로 그 애니메이션 값을 0초로 맞추고(`animate_bool_with_time(.., 0.0)`, 벤더 `animation_manager.rs` 49-64), 넘침이 바뀐 pass 는 `request_discard` 로 같은 frame 에 다시 그림 |

토큰: `--taide-scrollbar-thumb` `#45475a`, `--taide-scrollbar-thumb-hover` `#585b70`, `--taide-scrollbar-track` `transparent`(기본 테마). native 는 `Tokens::resolve`(테마의 `scrollbar.thumb`·`thumbHover`·`track`, `ui-tokens.rs` 72-74).

### 2.2 원본 `overflow-*-auto` 사용처 (`rg -n "overflow-auto|overflow-y-auto|overflow-x-auto|overflow-scroll|overflow-y-scroll|overflow-x-scroll" src`)

| 원본 | 막대 | native 대응 | 이번 처리 |
| --- | --- | --- | --- |
| `shared/scroll/scroll-container.tsx` 36-39(`ScrollContainer` 자신, `scrollbar-hidden` + `OverlayScrollbar`). 사용 20개 파일(`rg -l ScrollContainer src`) | 겹침형 | `ui_scroll::show`·`show_viewport`·`show_rows` | 해당 없음(기존) |
| `scrollbar-hidden` 직접: `outline-panel.tsx` 121, `context-menu.tsx` 73, `dropdown-menu.tsx` 28, `command.tsx` 68, `markdown-preview.tsx` 6(바깥), `problems-panel.tsx` 82, `file-tree.tsx` 357, `search-results-list.tsx` 54, `pane-tab-bar.tsx` 263 | 없음 | 각 화면 | 해당 없음 |
| 1. `welcome-screen.tsx` 47 `overflow-y-auto` | 기본 | `shell.rs` `welcome` | 적용 |
| 2. `error-boundary.tsx` 76 `pre max-h-32 max-w-full overflow-auto`(DEV) | 기본 | `error-boundary.rs` stack(디버그 빌드) | 적용 |
| 3. `settings-performance-section.tsx` 81·87·93 `pre overflow-auto` 3개 | 기본 | `settings-sections-view.rs` `performance` 의 native snapshot `pre` 1개. frontend·memory `pre` 는 native 에 없음(기존 차이) | 적용(있는 1개) |
| 4. `editor-pane.tsx` 391 원본이 지워진 초안 `pre flex-1 overflow-auto whitespace-pre-wrap` | 기본 | 앱 `domains/editor.rs` missing draft | 적용 |
| 5. `vsix-import-dialog.tsx` 127 `ul max-h-64 overflow-y-auto` | 기본 | `settings-sections-view.rs` VSIX 대화상자 | 적용 |
| 6. `ai-inline-edit.ts` 220 view zone `pre overflow-x-auto whitespace-pre` | 기본(가로) | `editor-ai-edit.rs` 가 편집기 가로 스크롤(`scroll_x`)로 함께 그림, 따로 스크롤하지 않음 | 적용 안 함: 원본은 zone 높이가 `lineHeight × 줄 수`라 막대가 나오면 마지막 줄을 10px 가림(원본 결함 성격). native 구조가 다름 |
| 7. `markdown-preview.tsx` 18 `[&_pre]:overflow-x-auto [&_pre]:p-3`(코드 블록) | 기본(가로) | `editor-markup-preview.rs` 1096 `ScrollArea::horizontal` | 미적용(7절) |
| 8. `spreadsheet-preview.tsx` 55 시트 탭 줄 `overflow-x-auto px-2 py-1 border-b` | 기본(가로) | 앱 `preview_spreadsheet_surface.rs` 153 | 미적용(7절) |
| 9. `breadcrumbs-bar.tsx` 183 `h-8 overflow-x-auto border-b px-2` | 기본(가로) | 앱 `breadcrumbs.rs` 261 | 미적용(7절) |
| rg 클래스 밖: `textarea`(`commit-box.tsx` 59, `snippet-entry-editor.tsx` 56)는 기본 `overflow: auto` | 기본 | egui `TextEdit` | 미적용(7절) |
| rg 클래스 밖: `.xterm-viewport { scrollbar-width: thin }`(`global.css` 455-457), html 미리보기 `iframe`(자기 문서, `global.css` 없음) | 별도 규칙 | 터미널·미리보기 | 해당 없음 |

결론: 메인이 적은 여섯 곳이 전부가 아닙니다. 기본 막대가 나오는 곳은 위 1~9와 textarea 두 곳입니다.

## 3. 구현

- `ui-scroll.rs` `show_default(ui, id_salt, orientation, area, add_contents)`: 공용 `ui_scroll::show` 와 같은 모양의 인자. `ui` 의 style 을 잠시 바꿔(`default_bar_style`) egui solid 막대를 원본 수치·토큰으로 그리게 하고, 내용 Ui 는 원래 style 로 되돌립니다(내용 위젯의 `bg_fill`·`extreme_bg_color` 가 바뀌지 않게). id 는 기존처럼 `area.id_salt(id_salt)` 라 바꾼 화면의 스크롤 상태 id 가 그대로입니다(Welcome 은 id_salt 가 없어 `welcome-scroll` 을 새로 둠).
- 적용: Welcome(`Orientation::Vertical`, 기존 세로 가운데 배치와 위아래 40 그대로), 오류 경계 stack(`Both`, `max_height` 128, `max_width` 영역 폭), Performance native snapshot(`Horizontal`), VSIX 후보(`Vertical`, `max_height` 256), 초안 보기(`Vertical`, `auto_shrink([false, false])`: 원본 `pre flex-1` 이 남은 영역 전체라 막대가 영역 오른쪽 끝에 붙음. 이전에는 기본 `auto_shrink` 라 글자 폭으로 줄어 막대가 글자 옆에 붙었음).
- 실제 앱 경로: Welcome `NativeShell::show` → `welcome`, 오류 경계 `error_boundary::show_instance` → `fallback`, 설정 `AppSurfaces::show_settings_tab` → `Views::show_with_host` → `performance`·VSIX 대화상자, 초안 보기 `eframe::App::ui` → 편집기 영역 `show_tab` → missing draft. 초안 보기는 실제 App 검사가 그 경로를 지납니다.

## 4. 실패 검사 → 통과 기록

모든 명령 공통 꼬리: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-12`, UI 는 `--features native-host,inspection`. 공용 함수는 먼저 `area.id_salt(id_salt).show(..)` 로 넘기기만 하는 형태로 두고 검사를 써서 실행했습니다(제품 코드를 되돌리지 않음).

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| UI lib(수정 전) | `--lib -- 기본_막대 performance_json이 vsix_후보_목록이 개발_빌드의_stack이` | 6 실패: `one vertical thumb in the first overflowing frame: []`, 두 방향 `vertical thumb`, hover `thumb`, Performance `one horizontal thumb in the first frame: [] under [[261.0 4829.0] - [3273.7 4969.0]]`, VSIX `one vertical thumb: []`, 오류 경계 `a vertical thumb on the stack: []` |
| workbench(수정 전) | `--test workbench -- welcome이_넘치면 welcome_열은` | 2 실패: `NoProjects: one vertical thumb in the first frame: [] [[0.0 29.0] - [1100.0 356.0]]`, `NoProjects low, centered beside the 10px scrollbar: … starting at 353`(실제 358) |
| 앱(수정 전) | `--lib -- missing_draft_scrollbar --test-threads=2` | 1 실패: `one vertical thumb beside the draft: [] [[297.0 92.0] - [409.5 3092.0]]` |
| UI lib(1차 구현) | 같은 명령 + `ui_scroll error_boundary` | 6 실패 그대로. 진단을 실패 문구에 더하니 thumb 가 `#B4_B4_B4`(egui `fg_stroke`)였음: 기본 `ScrollStyle::floating()` 의 `foreground_color: true` 를 물려받음 → `foreground_color: false` |
| UI lib(2차) | 같은 명령 | 15 통과, 1 실패: Performance thumb 위끝 4968.7, 글자 아래끝 4969.0(0.3px). egui 가 내용 크기로 쓰는 label 사각형과 글자 galley 의 1px 미만 차이라 허용치를 0.5(`SUBPIXEL_TOLERANCE`)로 둠 |
| UI lib(최종) | UI 전체(5절) | lib 529 통과(새 6 포함) |
| workbench(최종) | `--test workbench -- welcome` | 10 통과(새 검사 포함) |
| 앱(최종) | 앱 필터(5절) | 108 통과(새 실제 App 1 포함) |

## 5. 검증 명령과 결과

고치기 전 수는 앱 필터를 먼저, 그다음 UI 전체를 실행해 얻었습니다(앞 묶음 context-menu 의 변경이 들어 있는 같은 작업 트리).

| 명령(공통 꼬리 4절) | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| 앱 `cargo test --quiet … --lib -- welcome settings error_boundary string_audit missing_draft --test-threads=2 --skip <휴지통 3건>` | 107 통과, 1283 제외 | 108 통과, 1283 제외(새 `missing_draft_scrollbar_tests` 1) |
| UI `cargo test --quiet … -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1084 통과(lib 523, workbench 88) | 38 바이너리 1091 통과(lib 529, workbench 89), 실패 0 |
| UI `cargo check --quiet … --all-targets` | — | 종료 0(벤더 `egui-input` `f32::EPSILON` 경고만) |
| UI `cargo clippy --quiet … --all-targets -- -D warnings` | — | 종료 0(같은 벤더 경고만) |
| 앱 `cargo check --quiet … --all-targets` | — | 종료 0 |
| 앱 `cargo clippy --quiet … --all-targets -- -D warnings` | — | 종료 0 |
| UI·앱 `cargo fmt … -- --check` | — | 처음 이 묶음이 고친 파일만 차이(UI `ui-scroll.rs`·`ui-scroll-tests.rs`·`settings-sections-view-tests.rs`, 앱 새 검사 파일·`domains/editor.rs`) → `cargo fmt` → 둘 다 종료 0. 앱 `domains/editor.rs` 는 rustfmt 가 검사 모듈 선언을 이름 순으로 옮김(앞 묶음의 `editor_context_menu_release_tests` 선언 포함, 동작 무관) |

- 앱 필터 108 은 rustfmt 전에 실행했습니다. 그 뒤 바뀐 것은 서식뿐이고 앱 check·clippy 는 rustfmt 뒤에 실행해 통과했습니다.
- `string_audit` 는 앱 필터에 포함되어 통과했습니다(새 사용자 문구 없음).
- 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 `node_modules` 없음, 메인 병합 게이트), 필터 없는 앱 전체(메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), GUI.
- 영역 문서(`10-remaining-shell.md`·`11-remaining-editor-preview.md`·`15-remaining-settings.md`)에는 이 막대에 해당하는 행 절이 없어 고치지 않았습니다(15 문서 settings-42 절은 테마 서비스 검사 도우미 중복 제거로 무관).
- 기능표: shell-26, settings-42, settings-54, editor-64, commands-ui-82, commands-ui-87 의 끝에 갱신 문장만 더했습니다(판정 칸과 상단 합계 표는 그대로).

## 6. 원본과 다르게 둔 점

- track 모서리: egui 는 track 과 thumb 를 같은 `corner_radius` 로 그려(벤더 1509-1523) track 끝도 5px 둥급니다. 원본 track 은 사각형입니다. 내장 테마와 VSIX 변환 테마의 `scrollbar.track` 은 모두 `transparent`(`crates/taide-theme/resources/themes/*.json` 126행, `convert/tables.rs` 725 `Rule::Transparent`)라 사용자가 테마 편집기에서 track 을 불투명하게 바꿀 때만 보입니다. 벤더 fork 를 고치지 않는 한 egui 로 나눌 수 없습니다.
- track 누름: WebKit 은 누른 쪽으로 한 쪽씩 반복 이동하고, egui 는 thumb 가운데를 누른 곳으로 옮겨 끌기를 시작합니다(벤더 1409-1431). egui 동작 그대로 둡니다.
- thumb 최소 길이: WebKit 사용자 지정 thumb 의 최소 길이는 확인하지 못했습니다. egui 기본 `handle_min_length` 12 를 그대로 둡니다. 내용이 영역의 약 8배를 넘을 때만 차이가 납니다.
- 넘침이 바뀐 frame 에 다른 화면도 `request_discard` 를 이미 써서 pass 가 2개를 넘으면(egui `max_passes` 2) 그 frame 은 막대 없이 그리고 다음 frame 에 맞춥니다(egui 가 `show_scroll` 변경으로 repaint 를 요청).
- 오류 경계: 원본 stack 은 개발 빌드(`import.meta.env.DEV`)에서만, native 도 디버그 빌드(`cfg!(debug_assertions)`)에서만 보입니다. 가운데 배치 계산(`content` 높이)은 stack 을 128 로만 자르고 가로 막대 10 을 더하지 않습니다. stack 은 backtrace 전체라 항상 128 보다 높아 차이가 나지 않습니다(8절).

## 7. 남은 것 (partial)

| 원본 | native | 남은 일과 이유 |
| --- | --- | --- |
| `markdown-preview.tsx` 18 코드 블록 `pre p-3 overflow-x-auto` | `editor-markup-preview.rs` 1096 | 막대는 원본에서 `pre` 의 padding 상자 아래끝(안쪽 여백 밖)에 붙습니다. native 는 `Frame.inner_margin` 안에 스크롤 영역이 있어, `show_default` 로 바꾸고 여백을 `ScrollArea::content_margin` 으로 옮겨야 같은 자리가 됩니다. 이번 "고치는 파일" 밖 |
| `spreadsheet-preview.tsx` 55 시트 탭 줄 `px-2 py-1 overflow-x-auto border-b` | 앱 `preview_spreadsheet_surface.rs` 153 | 같은 이유(여백 `Frame` 안의 스크롤 영역). 앱 crate 실제 App 검사 필요 |
| `breadcrumbs-bar.tsx` 183 `h-8 overflow-x-auto border-b px-2` | 앱 `breadcrumbs.rs` 261 | 원본은 높이 32 안에서 막대가 10 을 차지하고 항목이 남은 21 의 가운데로 올라갑니다. native 는 내용이 `set_height(HEIGHT)` 라 막대가 32 밖으로 나가 잘립니다. 막대를 넣으려면 배치(내용 높이)를 함께 바꿔야 합니다 |
| `textarea` 2곳(rg 클래스 밖) | `TextEdit` | 원본 기본 `overflow: auto`. egui `TextEdit` 의 스크롤 구조가 달라 따로 판단 필요 |

갱신(2026-12-16): 위 네 행은 fix-desktop-17 scrollbars 묶음이 모두 `show_default` 와 `content_margin` 으로 적용했습니다(`2026-12-16-native-lane-fix-desktop-17-scrollbars.md` 2절).

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 오류 경계 stack 의 가로 막대 | 128 보다 낮고 영역보다 넓은 stack | 디버그 stack 은 backtrace 전체라 항상 128 보다 높음 | 가로 막대 10 만큼 가운데 배치가 5 어긋날 수 있음 | stack 내용을 줄이는 변경이 생길 때 |
| 오류 경계 가로 막대 단언 | backtrace 줄 폭 | 줄 폭이 빌드 설정(디버그 정보)에 따라 달라 세로 막대만 단언 | 낮음(공용 함수의 두 방향 검사가 덮음) | — |
| Retina(배율 2) | 실기 | 하네스는 배율 1 | 둥근 thumb 의 반픽셀 | 메인 창 캡처 |
| 7절 미적용 세 곳 | 각 화면에서 넘침 | 이번 고치는 파일 밖 | 그 화면에 원본과 다른 egui 기본 떠 있는 막대 | 다음 묶음 |

## 9. 사용자 실기 항목 (메인이 병합 뒤 확인)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 0개로 앱을 열고 창 높이를 Welcome 내용보다 낮게 줄임 | 오른쪽 끝에 폭 10 의 둥근 막대(`#45475a`, 테마 thumb)가 바로 보이고, 열이 막대 폭의 절반(5)만큼 왼쪽으로 감. 막대 위에 포인터를 올리면 `#585b70`, track 위는 그대로. 다시 키우면 막대가 사라지고 열이 가운데로 돌아옴 | 2.1절, `welcome-screen.tsx` 47 |
| 설정 → Performance 에서 읽기를 누르고 창 폭을 JSON 줄보다 좁게 줄임 | JSON 바로 아래에 높이 10 의 둥근 가로 막대, 끌면 hover 색 | `settings-performance-section.tsx` 87 |
| 설정 → Plugins → VSIX 가져오기에서 테마가 많은 VSIX 를 고름 | 목록 높이 256 에서 오른쪽 10 에 막대, 행이 막대 앞에서 끝남 | `vsix-import-dialog.tsx` 127 |
| 원본 파일이 지워진 dirty 탭(초안 보기)에서 긴 초안 | 편집 영역 오른쪽 끝에 막대 | `editor-pane.tsx` 391 |
| 디버그 빌드에서 영역 오류(fallback) | stack 상자 오른쪽 10 에 막대 | `error-boundary.tsx` 76 |

## 10. 담당 파일 밖 변경

- 앱 `src/application-missing-draft-scrollbar-tests.rs`(새 검사 파일)와 `domains/editor.rs` 의 모듈 등록 3줄: fix-desktop-11 이 고칠 수 있는 기존 `application-missing-draft-tests.rs` 를 건드리지 않으려고 검사를 새 파일에 두었습니다. fixture 는 `inlay_hints_tests` 에 이미 있던 `pub(super)` 도우미 `fixture_with_view_state_and_setup`(`application-inlay-hints-tests.rs` 240줄)·`paint`(32줄)·`wait`(62줄)를 그대로 재사용했고, `application-inlay-hints-tests.rs` 는 바꾸지 않았습니다(리뷰 반영 정정, 11절).
- 문서: 기능표 6행 끝의 갱신 문장, `2026-12-15-native-lane-fix-desktop-10-visual.md` 8절 부채 행과 `2026-12-14-native-lane-fix-desktop-6-welcome.md` 9절 첫 항목에 갱신 한 줄, 버그 문서 `docs/bug/2026-12-15-native-default-scrollbar.md`.
- Cargo.toml·Cargo.lock·벤더 변경 없음. fix-desktop-13·14·15 경계 파일(공용 버튼 helper, slot·pane 분할선, 단축키 파일)은 건드리지 않았습니다. `shell.rs` 는 Welcome 의 스크롤 영역 호출만 바꿨습니다.
- `tests/workbench.rs` 의 기존 `welcome_열은_…` 검사: 낮은 창(넘침)에서 열 가운데의 기대값을 영역 폭에서 막대 10 을 뺀 폭의 가운데로 바꿨습니다(아래 표).

| 검사 | 바꾼 줄 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- | --- |
| `welcome_열은_두_사용처_모두_원본처럼_384px로_영역_가운데에_놓이고_좁으면_줄며_낮으면_위_40px부터_스크롤된다` | 낮은 창의 `assert_welcome_column` | 영역 전체 폭의 가운데(왼쪽 358) | 영역에서 막대 10 을 뺀 폭의 가운데(왼쪽 353) | `justify-center` 는 내용 상자(막대 제외) 안에서 가운데, `global.css` 325-328 |

## 11. 리뷰 반영 수정(2026-12-15)

| 리뷰 지적 | 확인 | 처리 |
| --- | --- | --- |
| 과대 판정: 10절의 "`inlay_hints_tests` 의 `pub(super)` 함수로 새로 만들었습니다"는 사실과 다름 | 맞음. `git -C … status --short` 에 `application-inlay-hints-tests.rs` 가 없고, 새 검사 파일 10줄은 `use crate::application::inlay_hints_tests::{fixture_with_view_state_and_setup, paint, wait};` 로 이미 `pub(super)` 였던 도우미(240·32·62줄)를 가져옵니다. 같은 도우미를 다른 실제 App 검사 파일 40여 개도 씁니다 | 10절 첫 항목을 "이미 있던 도우미를 재사용, 그 파일은 바꾸지 않음"으로 정정했습니다. 코드 변경 없음 |
| 비차단: 남은 적용처(마크다운 코드 블록, 스프레드시트 시트 탭 줄, breadcrumbs, textarea 2곳) | 7절 표 네 행과 같음. 1절의 "세 군데 더"는 rg 클래스 검색으로 나온 세 곳이고, textarea 2곳은 rg 클래스 밖이라 7절에 따로 적었습니다 | 이번 수정에서 적용하지 않음(고치는 파일 밖, 7절 사유 그대로). s12-default-scrollbar 는 partial 유지 |
