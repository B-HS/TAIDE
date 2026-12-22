# QA: lane fix-desktop-17 3/3 scrollbars (s17-default-scrollbar-rest, s17-detail-row-line-height)

> 작성일: 2026-12-16 · worktree `TAIDE-lanes/fix-desktop-17`(브랜치 `lane/fix-desktop-17`, 기준 `ca8c5f62`) · 출발점 `2026-12-15-native-lane-fix-desktop-12-scrollbar.md` 2·7절, `2026-12-15-native-lane-fix-desktop-12-cursor.md` 5절 · 버그 문서 `docs/bug/2026-12-16-native-default-scrollbar-rest.md`

이어서 한 작업: 이 묶음 시작 때 worktree 의 미커밋 변경은 button-sweep·centered-states 두 묶음 것뿐이었고(`git status` 파일 목록을 두 QA 의 수정 파일 목록과 대조), scrollbars 의 변경·QA 초안은 없었습니다. 두 묶음의 변경은 그대로 두고 그 위에서 고쳤습니다. 고치기 전 통과 수(5절)는 두 묶음 변경이 들어 있는 지금 worktree 에서 다시 잰 값입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| s17-default-scrollbar-rest | fixed | UI `src/editor-markup-preview.rs`(코드 블록), `src/git-scm.rs`(커밋 textarea), `src/snippet-editor.rs`(본문 textarea), 앱 `src/breadcrumbs.rs`, `src/preview_spreadsheet_surface.rs`(시트 탭 줄) | UI `tests/editor-markup-preview.rs` `미리보기_코드_블록이_가로로_넘치면_…`, UI lib `git_scm::tests::커밋_메시지_textarea가_세로로_넘치면_…`, UI `tests/snippet-editor.rs` `스니펫_본문_textarea가_세로로_넘치면_…`, 앱 lib `breadcrumbs::tests::breadcrumb_경로가_가로로_넘치면_…`, 실제 App `default_scrollbar_tests::실제_app_breadcrumb_경로가_넘치면_…`, `…::실제_app_spreadsheet_시트_탭_줄이_넘치면_…` |
| s17-detail-row-line-height | fixed | UI `src/settings-sections-view.rs`(`detail_row`) | UI lib `settings_view::sections_view::tests::sync_세부_행의_이름과_값은_원본_text_xs처럼_둘_다_16px_줄에_놓이고_세로_가운데가_같다` |

## 2. 적용처별 표 (s17-default-scrollbar-rest)

원본 기본 막대 규칙은 `src/shared/styles/global.css` 325-345(폭·높이 10, track·corner `--taide-scrollbar-track`, 둥근 thumb `--taide-scrollbar-thumb`, hover `--taide-scrollbar-thumb-hover`)이고, 사용자 지정 `::-webkit-scrollbar` 라 막대가 겹치지 않고 padding 상자 안에서 자리를 차지합니다(넘칠 때만). native 는 앞 lane 의 공용 `ui_scroll::show_default`(UI `src/ui-scroll.rs` 303-368)를 그대로 썼고 새 helper 는 만들지 않았습니다. 원본 padding 이 스크롤되는 내용 안쪽 여백이라는 점(막대는 padding 상자 끝, 즉 padding 밖)은 egui `ScrollArea::content_margin`(벤더 `scroll_area.rs` 1036-1049, 여백을 스크롤 내용의 `Frame::inner_margin`으로 넣음)으로 옮겨 맞췄습니다.

| # | 원본 요소 | overflow·높이·여백 | native 진입 경로 | 고침 | 원본과 다르게 둔 것 |
| --- | --- | --- | --- | --- | --- |
| 1 | `markdown-preview.tsx` 18 `[&_pre]:overflow-x-auto rounded p-3 my-2` (바깥 div 는 `scrollbar-hidden`이지만 `scrollbar-width`·`::-webkit-scrollbar`는 상속되지 않아 `pre` 는 기본 막대) | 가로만. 높이 = 12 + 줄 20 + 12, 넘치면 그 아래 10 이 더해짐. 막대 폭 = `pre` 전체 폭 | 앱 `editor-markdown.rs` 529 `show_preview_blocks` → UI `editor_markup::preview::show` → `Block::Code` | `Frame.inner_margin(CODE_PADDING)` 를 지우고 `show_default(Horizontal, ScrollArea::horizontal().content_margin(CODE_PADDING))` | 원본 `rounded`(4px)가 막대 양 끝을 자르는지(WebKit 의 scrollbar 와 border-radius 상호작용)는 확인하지 못함. thumb 가 이미 반지름 5 라 차이는 track 의 모서리뿐(track 기본 투명) |
| 2 | `spreadsheet-preview.tsx` 55 시트 탭 줄 `flex items-center gap-1 overflow-x-auto border-b px-2 py-1` | 가로만. 높이 auto = 4 + 탭 24 + 4 + border 1 = 33, 넘치면 padding 아래·border 위에 10 이 더해져 43 | 앱 `domains/preview.rs` 938 → `preview_spreadsheet_surface::show` | Frame 의 (8,4) 여백을 스크롤 내용 여백으로 옮기고 `show_default(Horizontal)`. Frame 아래 여백 1(`HEADER_BORDER`)을 두어 기존 `hline(bottom − 0.5)` border 가 막대 아래 자기 줄에 그려짐 | 없음. 수정 전 줄 높이 32 는 border 가 아래 padding 의 마지막 1px 위에 겹쳐 원본보다 1 낮았음(이번에 33 으로 맞춤) |
| 3 | `breadcrumbs-bar.tsx` 183 `nav h-8 flex items-center gap-0.5 overflow-x-auto border-b px-2` | 가로만. border-box 높이 32 고정 → padding 상자 31, 넘치면 막대 10 이 그 안을 차지해 항목은 남은 21 의 가운데(위끝 + 10.5), 안 넘치면 31 의 가운데(위끝 + 15.5) | 앱 `domains/explorer_search.rs` 2553 `paint_breadcrumbs` → `breadcrumbs::Bar::show` | 스크롤 영역을 border 를 뺀 padding 상자(31)로, px-2 를 스크롤 내용 여백으로, `show_default(Horizontal)`, 내용 높이 = 남은 높이(`available_height`). border 선을 `rect.bottom()` 중심(31.5~32.5, 아래 요소로 0.5 넘침)에서 `rect.bottom() − 0.5`(31~32)로 | 없음. 안 넘칠 때 항목 가운데가 16 → 15.5 로 0.5 올라감(원본 값) |
| 4 | `commit-box.tsx` 59 `textarea rows=3 resize-none border py-1.5 pr-7 pl-2 text-xs` (UA 기본 `overflow: auto`, `overflow-wrap: break-word` 라 가로 막대 없음) | 세로만. 높이 = 3×16 + 12 + 2 = 62, 막대는 테두리 안 오른쪽, padding 상자 높이 60 전체, pr-7 은 막대 왼쪽 | UI `git_scm::show` 의 커밋 상자(앱 git 패널 `domains/git.rs` → `git_scm::show`) | 스크롤 영역을 테두리 안 padding 상자로, (8,28,6,6) 을 스크롤 내용 여백으로, `show_default(Vertical)`, `min_scrolled_height` = padding 상자 높이 | 생성 버튼(`absolute top-1.5 right-1.5`)이 원본처럼 막대 위쪽에 겹쳐 그려지고 누름도 버튼이 받음(원본과 같음) |
| 5 | `snippet-entry-editor.tsx` 56 `textarea rows=4 resize-none border px-2 py-1 text-xs font-mono` | 세로만. 높이 = 4×16 + 8 + 2 = 74, 막대는 테두리 안 오른쪽, padding 상자 높이 72 | UI 설정 스니펫 편집기 `snippet_editor::field`(multiline) | multiline 만 Frame 여백을 0 으로, (8,4) 를 스크롤 내용 여백으로, `show_default(Vertical)`, 스크롤 높이 = 64 + 8 | 없음 |

원본 재조사(`rg -n "overflow-auto|overflow-y-auto|overflow-x-auto|overflow-scroll|overflow-y-scroll|overflow-x-scroll|<textarea|overflow:|overflowY|overflowX" src -g "*.tsx" -g "*.ts" -g "*.css"`, 2026-12-16): 기본 막대가 나오는 곳은 앞 lane 표의 1~9행과 textarea 2곳 그대로이고 새로 나온 곳은 없습니다. 같은 조건을 하나 더 확인한 것: `react-resizable-panels` 의 `Panel` 안쪽 div 가 `overflow: auto`(`editor-pane.tsx` 479-480 주석)지만 자식이 `h-full w-full` 이라 넘치지 않고, 마크다운 미리보기가 없을 때는 `overflow: visible` 로 덮어씁니다(495). 해당 없음으로 둡니다. `ai-inline-edit.ts` 220 은 앞 lane 판정(적용 안 함, 구조 다름) 그대로입니다.

이로써 원본 기본 막대가 나오는 곳 가운데 native 대응이 있는 곳(Welcome, 오류 경계 stack, Performance pre, VSIX 후보, 초안 보기, 위 1~5)은 모두 `show_default` 를 씁니다. 남은 차이는 앞 lane 6절의 egui 한계(track 모서리, track 누름 동작, thumb 최소 길이)뿐입니다.

## 3. s17-detail-row-line-height

- 원본 `src/features/settings/sync-section.tsx` 69 `flex flex-col gap-2 text-xs`, 79·83 행 `flex items-center justify-between gap-3 pl-5.5` 의 이름·값 `span` 둘 다 `text-xs`(12px, 줄 16).
- native `detail_row`(UI `settings-sections-view.rs` 2564): 이름은 `small`(16 줄)이었지만 값 label 은 `RichText::size(12)` 만이라 줄 높이가 글꼴 행 높이 14 였습니다. `line_height(Some(LINE_HEIGHT))`(16)를 더했습니다. 행은 16 높이 `Align::Center` 라 세로 가운데는 그대로입니다.
- 쓰는 곳은 Sync 연결 화면의 두 행(gist id, 마지막 동기화)뿐이고 AI 구역은 건드리지 않았습니다.

## 4. 실패 검사 → 통과 기록

제품 코드를 되돌리지 않고, 검사를 먼저 써서 실행한 뒤 고쳤습니다. 공통 꼬리 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17`, UI 는 `--features native-host,inspection`.

| 검사 | 수정 전 결과 | 수정 뒤 |
| --- | --- | --- |
| UI 마크다운 코드 블록 | `one horizontal scrollbar.thumb thumb in the first overflowing frame: [] [[0.0 8.0] - [400.0 52.0]]`(egui 떠 있는 막대라 thumb 색이 토큰이 아니고 `pre` 높이 44 그대로) | 통과 |
| UI lib 커밋 textarea | `one vertical scrollbar.thumb thumb in the first overflowing frame: [] [[8.0 38.0] - [352.0 100.0]]` | 1차 구현에서 `the scrollbar.track track spans the padding box height: [[[341.0 39.0] - [351.0 103.0]]] [[341.0 39.0] - [351.0 99.0]]` → 원인: egui `min_scrolled_height` 기본 64 가 padding 상자 60 보다 커서 스크롤 영역이 상자 아래로 4 넘침(수정 전에도 내용 상자 48 에서 16 넘쳤던 기존 결함) → `min_scrolled_height(padding 상자 높이)` → 통과 |
| UI 스니펫 본문 textarea | 첫 실행 `a bordered textarea around [[302.0 607.0] - [954.0 767.0]]`(검사 설계 결함: 넘친 TextEdit rect 는 160 높이라 그 가운데가 테두리 상자 밖. 상자 찾기를 TextEdit 왼쪽 위로 바꿈) → 다시 실행 `one vertical scrollbar.thumb thumb in the overflowing body: []` | 통과 |
| UI lib Sync 세부 행 | `gist-fixture: text-xs is 12px on a 16px line, got 12px in [[1185.0 4746.7] - [1243.0 4760.7]] over 1 rows`, `local 2026-10-28T05:05:09Z: … [[1095.0 4770.7] - [1243.0 4784.7]]`(값 줄 14) | 통과 |
| 앱 lib breadcrumbs 모듈 | `one horizontal scrollbar.thumb thumb in the first overflowing frame: [] [[0.0 22.0] - [800.0 54.0]]` 와 함께 쌓인 실패: 안 넘칠 때 항목 5개 가운데 38(원본 37.5), `border-b is the last 1px row of the 32px box … [[[0.0 54.0], [800.0 54.0]]]` | 통과 |
| 실제 App breadcrumbs | `one horizontal scrollbar.thumb thumb inside the breadcrumbs [[57.0 65.0] - [1000.0 97.0]]: []` | 통과 |
| 실제 App 시트 탭 줄 | `one horizontal scrollbar.thumb thumb in the overflowing sheet tabs [[57.0 65.0] - [528.0 97.0]]: [] ["one-sheet row height 32 instead of 33"]` | 통과 |

## 5. 검증 명령과 결과

공통 인자는 4절. `<휴지통 3개>`는 04 문서 2절의 앱 휴지통 검사 3개 `--skip`. 앱 필터 `<관련 필터>` = `preview breadcrumbs settings spreadsheet string_audit textarea commit snippet`.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 고치기 전(button-sweep·centered-states 변경 위, 기준 `ca8c5f62`) | 38개 결과 줄 합계 1168 passed, 0 failed(lib 584, workbench 102, editor-markup-preview 36, snippet-editor 3) — centered-states QA 5절 고친 뒤 수와 같음 |
| 앱 `cargo test --quiet --lib -- <관련 필터> --test-threads=2 --skip <휴지통 3개>` | 고치기 전 | 173 passed, 0 failed, 1257 filtered out(44.40초) |
| UI 같은 전체 검사 | 고친 뒤 | 38개 결과 줄 합계 1172 passed, 0 failed(lib 586 = 584 + 새 2: 커밋 textarea, Sync 세부 행; editor-markup-preview 37 = 36 + 1; snippet-editor 4 = 3 + 1; 나머지 바이너리 수 같음) |
| UI `cargo test --quiet --features native-host,inspection --test snippet-editor`(skip 없이) | 고친 뒤 | 20 passed, 0 failed. `--skip snippet_` 이 이 파일의 `snippet_…` 검사 16개도 빼므로(bun 과 무관) 바꾼 `snippet_editor::field` 의 이웃 검사를 따로 돌림 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 고친 뒤 | 종료 0 |
| 앱 `cargo test --quiet --lib -- <관련 필터> default_scrollbar --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 176 passed, 0 failed, 1257 filtered out(100.14초). 고치기 전 173 + 새 3(breadcrumbs 모듈 1, 실제 App 2), 전체 수 1430 → 1433 도 새 3 만큼. 시간 초과·흔들림 없음(다른 lane 빌드로 고치기 전보다 느림) |
| 앱 `cargo test --quiet --lib -- markdown git_panel --test-threads=2` | 고친 뒤 | 37 passed, 0 failed(마크다운 미리보기 실제 App 검사가 코드 블록을 바꾼 `show_preview_blocks` 경로를 지남. 고치기 전 수는 재지 않음, 추가 확인용) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고친 뒤 | 종료 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 처음 이 묶음이 고친 파일만 차이(`git-scm.rs`, `tests/editor-markup-preview.rs`, `tests/snippet-editor.rs`) → `cargo fmt` → 종료 0 |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 처음 이 묶음이 고친 검사 파일만 차이(`breadcrumbs-tests.rs`, `application-default-scrollbar-tests.rs`) → `cargo fmt` → 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |

- UI 전체 1172 는 `cargo fmt` 전에 실행했습니다. 그 뒤 바뀐 것은 서식뿐이고 UI check·clippy 는 fmt 뒤에 실행했습니다. 앱 검사는 모두 앱 `cargo fmt` 뒤에 실행했습니다.
- 경고 출력은 모두 `native/vendor`(egui-input `f32::EPSILON`, wry-preview deprecated·`unused_unsafe`, eframe `package.homepage`, 링커 `__eh_frame`)입니다.
- 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(bun 으로 worktree 에 없는 `node_modules`를 읽는 `tests/snippet-parser.rs`·`snippet-session.rs`, 메인 병합 게이트. 같은 skip 에 걸리는 `tests/snippet-editor.rs` 16건은 따로 돌려 통과), 필터 없는 앱 전체 검사(메인 병합 게이트), remote-web wasm check(원격 삭제로 `native/taide-remote-web` 없음), GUI·실기(7절). 사용자 문구는 더하지 않았고 `string_audit`는 앱 관련 필터에 포함되어 통과했습니다.

### 5.1 실제 앱 경로

- 마크다운 코드 블록: `eframe::App::ui` → 편집기 영역 → 앱 `editor-markdown.rs` 517-535(`ui_scroll::show` 안 `show_preview_blocks`) → UI `editor_markup::preview::show` → `Block::Code`. UI 검사는 같은 `show_preview` 진입점을 부르고, 앱 `markdown` 실제 App 검사 37건이 이 경로를 지나 통과했습니다.
- 커밋 textarea: 앱 `domains/git.rs` 3372 `git_scm::show` → `commit_box`. UI 검사는 같은 `show` 를 부릅니다.
- 스니펫 본문: 앱 `AppSurfaces::show_settings_tab` → UI `settings_view::Views::show_with_host` → 스니펫 편집기(`snippet_editor::field`, multiline). UI 검사 `tests/snippet-editor.rs` 는 `Views::show` 에서 들어갑니다.
- breadcrumbs: 앱 `domains/explorer_search.rs` 2553 `paint_breadcrumbs` → `breadcrumbs::Bar::show`. 실제 App 검사가 지납니다.
- 시트 탭 줄: 앱 `domains/preview.rs` 938 `preview_spreadsheet_surface::show`. 실제 App 검사가 지납니다(`.xls` 이름의 SpreadsheetML 파일, 형식은 `tests/preview-spreadsheet-xlml.rs` 41·74 와 같은 `Workbook`/`Worksheet ss:Name`).
- Sync 세부 행: 앱 설정 탭 → UI `Views::show_with_host` → `sections_view::sync` → `detail_row`. UI 검사가 `show_with_host` 로 들어갑니다.

### 5.2 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 마크다운 코드 블록·커밋·스니펫 textarea 의 실제 App 단언 | 실제 App 에서 넘치는 코드 블록, 다섯 줄 커밋 메시지, 긴 스니펫 본문 | UI 하네스가 앱이 부르는 같은 함수를 지나고 실제 App 경로는 위 5.1 코드 대조. 커밋 상자 실제 App 검사 파일은 다른 lane 이 고칠 수 있는 git 검사들과 같은 묶음 | 낮음 | 해당 화면 배치를 다시 바꿀 때 |
| Retina(배율 2) | 실기 | 하네스는 배율 1 | 둥근 thumb·1px border 의 반픽셀 | 메인 창 캡처(배치 31) |
| WebKit 의 block `pre` 끝 padding | 6절 2행 | headless 로 원본 WebKit 을 띄울 수 없음(브라우저 실행 금지) | 코드 블록 끝까지 밀었을 때 12px 차이 가능 | 실기 7절 1행 |

갱신(2026-12-16, 리뷰 반영): breadcrumbs 의 border·스크롤 영역 변경 이웃인 실제 App 검사(`application-tab-boundary-tests.rs`의 breadcrumb 검사, `application-open-and-go-tests.rs`)는 5절 필터 밖이었습니다. 앱 필터에 `tab_boundary open_and_go`를 더해 실행한 결과는 `2026-12-16-native-lane-fix-desktop-17-centered-states.md` 9.4절입니다.

## 6. 원본과 다르게 둔 점, 남긴 것

| 항목 | 내용 | 이유 / 필요해지는 때 |
| --- | --- | --- |
| egui 막대 한계 | track 모서리 반지름 5(원본 사각, 기본 테마 track 은 투명이라 안 보임), track 누름 시 thumb 가운데 이동(원본은 한 쪽씩), thumb 최소 길이 12 | 앞 lane QA 6절 그대로. 벤더 fork 를 고칠 때 |
| 스크롤 끝의 오른쪽 padding | egui `content_margin` 은 오른쪽 여백도 스크롤 내용 크기에 넣어 끝까지 밀면 마지막 글자 뒤에 padding 이 보임. WebKit 이 block `pre`(마크다운 코드 블록)의 inline-end padding 을 scrollable overflow 에 넣는지는 확인하지 못함(flex 인 시트 탭 줄·breadcrumbs 는 넣는 것이 CSS Overflow 3 규칙) | 실기 7절 1행에서 차이가 보이면 코드 블록만 오른쪽 여백을 내용 밖으로 |
| `pre rounded` 와 막대 | 원본 `rounded`(4px)가 막대 양 끝을 자르는지 확인하지 못함. native 는 자르지 않음(thumb 는 자체 반지름 5) | 실기 7절 1행 |
| 시트 잘림 안내 줄 | `spreadsheet-preview.tsx` 75 `border-b px-3 py-1 text-xs` 는 원본 높이 25 인데 native 는 border 를 아래 padding 마지막 1px 위에 그려 24. 막대가 없는 줄이라 이번 범위 밖 | 시트 미리보기 배치를 다시 맞출 때(후보). 갱신(2026-12-22): 25로 고침(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| 커밋 textarea 의 줄 높이 | 원본 `text-xs` 줄 16 이지만 egui `TextEdit` 는 글꼴 행 높이로 줄을 쌓음(이번에 재지 않음). 넘침이 시작되는 줄 수가 원본(4번째 줄)과 다를 수 있음 | 기존 차이, 이번 묶음은 막대 자리만. 후보. 갱신(2026-12-22): 줄 간격을 16으로 고침. 고치기 전에도 넘침은 원본과 같은 넷째 줄에서 시작했음(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| 생성 버튼과 막대 겹침 | 원본처럼 커밋 textarea 오른쪽 위 생성 버튼(`absolute top-1.5 right-1.5`, 20px)이 막대 위쪽에 겹쳐 그려지고 누름은 버튼이 받음 | 원본과 같음(재현) |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 마크다운 파일에 아주 긴 한 줄 코드 블록을 두고 미리보기 | 회색 코드 상자 맨 아래(아래 padding 12 밑)에 상자 전체 폭의 10px 둥근 막대(`#45475a`), 상자 높이가 10 늘어남, 막대 위 포인터에서 `#585b70`. 오른쪽 끝까지 밀었을 때 마지막 글자 뒤 여백과 상자 모서리의 막대 모양을 원본과 비교 | 2절 1행, 6절 |
| 시트가 많은(창보다 넓은) xlsx 미리보기 | 시트 탭 아래 4px 밑에 10px 막대, 줄이 33 → 43 으로 커지고 그 아래 1px 테두리. 시트 하나짜리는 막대 없이 33 | 2절 2행 |
| 깊은 경로의 파일을 좁은 pane 에서 열기 | breadcrumbs 높이 32 그대로, 아래 테두리 바로 위에 10px 막대, 경로 항목이 위로 올라가 남은 21 의 가운데. 넓히면 막대가 사라지고 항목이 가운데로 돌아옴 | 2절 3행 |
| 커밋 메시지에 다섯 줄 이상 입력 | 입력 상자 테두리 안 오른쪽에 위아래 padding 까지 닿는 10px 막대, 글은 막대 왼쪽 28 에서 줄바꿈, 생성 버튼은 막대 위쪽에 겹침. 넘친 줄이 상자 아래(커밋 버튼 쪽)로 그려지지 않음 | 2절 4행 |
| 설정 → 스니펫 편집에서 본문에 다섯 줄 이상 | 본문 상자 테두리 안 오른쪽에 10px 막대, 글은 막대 왼쪽 8 에서 끝남 | 2절 5행 |
| 설정 → Sync 연결 화면 | Gist ID·마지막 동기화 값 글자가 이름 글자와 같은 줄 높이(16)로 나란함 | 3절 |

## 8. 범위 밖 수정과 사유

- 앱 `src/application-preview-tests.rs`: `file_tab`·`leaf`·`open`·`wait` 네 함수에 `pub(super)`만 붙였습니다(새 실제 App 검사가 같은 fixture 를 다시 쓰려고, 동작 변경 없음). fix-desktop-11 대상 파일이 아닙니다.
- 앱 `src/domains/editor.rs`: 새 검사 모듈 등록 3줄(`default_scrollbar_tests`, 이름 순 자리).
- 앱 `src/breadcrumbs-tests.rs`: 새 모듈 검사 1개와 도우미(`filled`, `long_source`)를 파일 끝에 더함.
- UI `src/git-scm-tests.rs`(이 lane 이 button-sweep 에서 만든 파일): `Harness::frame_with(status, message, events)`를 더하고 `frame` 이 그것을 부르게 함, 새 검사 1개.
- UI `tests/editor-markup-preview.rs`, `tests/snippet-editor.rs`, `src/settings-sections-view-tests.rs`: 새 검사를 파일 끝에 더함.
- fix-desktop-16 경계: `git-scm.rs` 는 커밋 상자(`commit_box` 부분)만 바꿨고 메뉴 부분은 건드리지 않았습니다. `shell.rs`·`ui-menu.rs`·`lucide-icons.rs`·편집기 겹침 위젯 파일은 이번 묶음에서 바꾸지 않았습니다. 설정 AI 구역(ai-providers)은 건드리지 않았습니다(`detail_row` 는 Sync 에서만 씀).
- Cargo.toml·Cargo.lock·벤더 변경 없음. 새 사용자 문구 없음.
- 문서: 기능표 commands-ui-87(남은 다섯 곳 적용)·settings-46(세부 행 줄 높이) 행 끝 갱신 문장(판정 칸과 상단 합계 표는 그대로), 영역 문서 `16-remaining-commands-ui.md` commands-ui-87 절 끝 갱신 한 줄, `2026-12-15-native-lane-fix-desktop-12-scrollbar.md` 7절과 `-cursor.md` 5절의 해당 행에 갱신 한 줄, 버그 문서 `docs/bug/2026-12-16-native-default-scrollbar-rest.md`. 다른 영역 문서(10·11·14·15)에는 이 두 id 에 해당하는 행 절이 없어 고치지 않았습니다.
