# QA: lane fix-desktop-17 2/3 centered-states (e17-loading-spinner, e17-rail-fallback-overflow, e17-font-and-line, e17-measure-pattern-only)

> 작성일: 2026-12-16 · worktree `TAIDE-lanes/fix-desktop-17`(브랜치 `lane/fix-desktop-17`, 기준 `ca8c5f62`) · 출발점 `2026-12-15-native-lane-fix-desktop-13-empty-states.md` 2·6·10절, `2026-12-16-native-lane-fix-desktop-18-fallback-stack.md` 7·10.4절 · 버그 문서 `docs/bug/2026-12-16-native-centered-loading-spinner.md`, `-rail-fallback-wrap.md`, `-font-line-color.md`

이어서 한 작업: 정지 전 지시는 이 묶음의 미커밋 변경(`file-loading.rs`·`problems.rs`·`domains/editor.rs`)이 있다고 했지만, button-sweep QA 10절의 재확인대로 그 변경은 모두 button-sweep 묶음(누락 초안 띠, problems 머리) 것이고 centered-states 의 변경·QA 초안은 없었습니다. 이 묶음은 처음부터 구현했습니다. button-sweep 의 판정은 그 QA 그대로이고, 이 묶음 고치기 전에 그 묶음의 검증 명령(UI 전체, 앱 관련 필터)을 다시 돌려 지금 기준에서 통과함을 확인했습니다(5절 고치기 전 줄).

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| e17-loading-spinner | fixed | 앱 `src/domains/editor.rs`(파일 탭 적재 분기) | 실제 App `file_loading_layout_tests::실제_app_파일을_적재하는_동안의_탭은_원본_editor_pane처럼_편집기_배경만_두고_spinner를_그리지_않으며_적재가_끝나면_본문을_그린다` |
| e17-rail-fallback-overflow | fixed | UI `src/error-boundary.rs`(`line_box`, `CJK_BREAKABLE`에 한글 범위 — 9절 리뷰 반영), 검사 `tests/workbench.rs` `assert_fallback` | UI lib `error_boundary::tests::좁은_rail의_fallback_글은_원본_p_4_text_center처럼_단어_사이에서만_줄을_바꾸고_rail_안_가운데에_놓인다`(en), `…::좁은_rail의_ko_fallback_글은_원본처럼_한글_음절_사이에서_p_4_줄_상자로_줄을_바꿔_rail_안_가운데에_놓인다`(ko, 수정 전 실패 확인), `…::좁은_rail의_ja_fallback_글은_한자_가나_사이에서_줄을_바꿔_rail_안_가운데에_놓인다`(ja), workbench `assert_fallback`을 쓰는 fallback 검사 전부(102 중). fixed 의 범위: 단어 가운데 끊김 제거와 여러 단어·한중일 글의 rail 안 가운데 배치. rail 보다 넓은 공백 없는 라틴 단어 한 개와 nowrap 재시도 버튼은 원본도 넘치고 native 는 영역 clip 에 잘림(6절 첫 행) |
| e17-font-and-line | fixed | 앱 `src/domains/settings.rs`(`show_app_file_tab`), UI `src/git-scm.rs`(`not_a_repository`) | 실제 App `실제_app_앱_파일을_열지_못한_탭은_…_text_sm_20px_줄로_그린다`, UI lib `git_scm::tests::git_저장소가_아닐_때_안내는_…_12px_띄워_쌓는다` |
| e17-measure-pattern-only | partial | UI `src/shell.rs`(파일 없음 줄 높이, 프로젝트 선택 색) | 2절 표. 남은 것: 편집기 아닌 탭(도달 경로 없음), 커밋 상세·파일 이력의 diff 실패(UI 하네스 없음) — 6절 |

e17-rail-fallback-overflow 판정 근거: 지시는 "글이 가로로 넘친다, 원본처럼 줄바꿈되게 하고 가운데와 넘침 없음을 단언"이었습니다. 지금 코드에서 직접 재 보니 rail 의 label·설명은 넘치지 않았고(egui 가 영역 폭 56 에서 감쌈), key 문자열 검사에서 넘친 것은 재시도 버튼(`common.retry` 94px)이었습니다. 실제 en 문구로 잰 결함은 다른 것이었습니다: 설명이 `"Somethin" / "g went " / "wrong."`처럼 단어 가운데에서 끊깁니다(원본 CSS 는 단어 사이에서만 끊음). 이것을 원본 규칙으로 고쳤습니다. "넘침 없음"은 원본 성질이 아니어서(rail 보다 넓은 한 단어와 `whitespace-nowrap` 버튼은 원본도 가운데 기준으로 넘침) workbench 는 "가운데 + 여러 단어 줄은 영역 안, 넘침은 한 단어 줄뿐"을 단언합니다(3.2절).

e17-measure-pattern-only 를 partial 로 둔 이유: 지시 목록 9개 가운데 7개 화면을 실제로 그려 쟀고(파일 없음·프로젝트 선택·앱 파일 열기 실패·이미지 해독 실패·편집기 영역 diff 실패·git 저장소 아님·끌어 놓기 덮개, 검색 안내는 기존 측정 검사에 글꼴 단언을 더함), 편집기 아닌 탭은 실제 App 에서 도달할 경로가 없어 재지 못했습니다. diff 실패 중 커밋 상세·파일 이력 패널(UI `git-commit-detail.rs`, `git-history.rs`)은 하네스가 없어 재지 않았습니다.

## 2. 화면별 표 (e17-measure-pattern-only 와 e17-font-and-line)

측정은 `button_audit::empty_state_findings`(보이는 내용 묶음 중심 = 영역 중심, 허용 0.5)와 글 galley 의 글꼴 크기·줄 높이(= 원본 줄 높이 × 줄 수)·색 단언입니다. 원본 줄 높이를 적지 않은 화면은 원본이 `line-height: normal`(body 13px)이라 단언하지 않았습니다.

| # | 화면 | 원본 | native 진입 경로 | 측정 결과(수정 전) | 판정 / 수정 |
| --- | --- | --- | --- | --- | --- |
| 1 | 파일 적재 중 | `editor-pane.tsx` 363 빈 `bg-editor-background` | 실제 App: `OpenFileTab` → 첫 frame 의 파일 탭 분기(`domains/editor.rs`) | pane 왼쪽 위 spinner `Path`(굵기 3) | 결함 → 고침(e17-loading-spinner). 그리지 않음 |
| 2 | 파일 없음(빈 pane) | `pane-node-view.tsx` 273 `items-center justify-center text-sm opacity-40` | UI workbench `NativeShell::show`(탭 없는 pane, `welcome_on_empty_editor` false) | 가운데 0, 14px, 색 ×0.4 맞음, 줄 높이 16(원본 20) | 줄 높이 결함 → 고침(`EMPTY_EDITOR_LINE_HEIGHT` 20) |
| 3 | 프로젝트 선택 | `app-shell.tsx` 219 `text-app-sidebar-icon-default m-auto`, body 13px | UI workbench `NativeShell::show`(slot tree 없음) | 가운데 0(rail 오른쪽 본문), 13px 맞음, 색 egui 기본 `#40FE0080` | 색 결함 → 고침(`colors.muted` = `appSidebar.iconDefault`) |
| 4 | 편집기 아닌 탭 | `pane-node-view.tsx` 265 `text-sm opacity-60` | `application.rs` `show_unavailable_tab` | 재지 못함 | 도달 경로 없음(6절). native 글에 원본에 없는 `tab.contentUnavailable` 둘째 줄이 있음 — 후보 |
| 5 | 앱 파일 열기 실패 | `app-file-pane.tsx` 143 `text-status-error … justify-center text-sm` | 실제 App: 레이아웃의 `AppFile{Prompt}` 탭, 프롬프트 파일 자리가 폴더(읽기 실패) | 가운데 0, 글꼴 13, 줄 높이 없음(15) | 결함 → 고침(`file_loading::show_failed`, 14/20) |
| 6 | 이미지 해독 실패 | `image-preview.tsx` 10 viewport `flex items-center justify-center p-4`, 깨진 `img`의 alt(body 13px) | 실제 App: 깨진 `broken.png` `OpenFileTab` → `domains/preview.rs` 981 | 가운데 0, 13px | 이상 없음(처음부터 통과) |
| 7 | diff 실패(편집기 영역 diff 탭) | `diff-pane.tsx` 121 `text-status-error … justify-center text-sm` | 실제 App: git 저장소가 아닌 프로젝트에서 `Git::OpenTab{Diff}` → `domains/git.rs` `loaded_diff` | 가운데 0, 14px | 이상 없음(처음부터 통과). 줄 높이는 아래 비고 |
| 8 | git 저장소 아님 | `git-panel-container.tsx` 249 `flex-col items-center justify-center gap-3 p-4 text-center text-sm`, Button outline sm | UI lib git 패널 하네스(`git_scm::show`, 상태 `Err`) | 가운데 0, 간격 12, 14px 맞음, 줄 높이 16(원본 20) | 줄 높이 결함 → 고침(`centered_stack::galley`, 20) |
| 9 | 검색 안내·결과 없음·실패 | `search-panel.tsx` 250·256·261, `search-editor-pane.tsx` 183 `text-xs` | UI lib 검색 패널 하네스(앞 lane 측정 검사) | 가운데·16 줄·아이콘 간격은 앞 lane 이 이미 잼, 글꼴은 단언 없었음 | 이상 없음. 기존 검사에 `text-xs` 12px 단언 추가(본문 안 글만) |
| 10 | 끌어 놓기 덮개 | `drag-drop-overlay.tsx` 11-13 `flex-col items-center justify-center gap-3`, `size-10`, `text-sm font-medium` | 실제 App: `hovered_files` 입력 frame → `file_drop::paint_overlay` | 아이콘 40·간격 12·14/20·묶음 가운데 0 | 이상 없음(처음부터 통과) |

비고(7번 줄 높이): `loaded_diff`는 `painter.text(rect.center(), CENTER_CENTER, …)`라 galley 높이가 글꼴 행 높이입니다. 한 줄 글만 있는 화면이라 원본 20px 줄 상자와의 차이는 글자 위치에만 나타나는데, egui 는 `line_height`를 주면 글자를 줄 상자 위쪽에 두고 남는 높이를 아래에 붙입니다(epaint 0.36.2 `text_layout.rs` 977-984). CSS 는 줄 상자 안 가운데에 둡니다. 그래서 줄 높이를 주지 않은 지금이 원본 글자 위치에 더 가깝다고 보고 바꾸지 않았습니다. 같은 이유로 이 화면은 줄 높이를 단언하지 않습니다(`centered_text_findings(…, None)`).

## 3. 원본 근거와 판정 상세

### 3.1 e17-loading-spinner

- 원본 `editor-pane.tsx` 363: `if (isPending) return <div className='bg-editor-background h-full w-full' />`.
- spinner 의 repaint 가 적재 완료 갱신에 필요한지: 필요하지 않습니다. 적재 요청은 같은 frame 의 `show_editor_requests`(`application.rs` 2161)가 보내고(실패하면 그 자리에서 `request_repaint`, `domains/editor.rs` 5922-5932), host worker 는 `OpenDocument` 응답을 보낸 뒤 매번 `repaint()`를 부릅니다(`host.rs` 260-271, `repaint` = `context.request_repaint()`, `application.rs` 254-256). 보조 창은 immediate viewport 라 메인 repaint 로 함께 그려집니다. 그래서 repaint 만 요청하는 대체도 두지 않았습니다.
- 구현: 적재 분기가 `self.area_stage().paint(ui, rect, |_| ())`만 부릅니다(경계 fallback·개발 빌드 panic 주입 지점 유지).

### 3.2 e17-rail-fallback-overflow

- 원본 `error-boundary.tsx` 68 `flex flex-col items-center justify-center gap-2 p-4 text-center text-sm`, rail 경계 `app-shell.tsx` 195 `fallbackSizeClassName='h-full w-14 shrink-0'`. CSS 는 단어 사이에서만 줄을 바꾸고, `items-center` 자식 `span` 폭은 max(`p-4` 안쪽 폭 24, 가장 넓은 단어). 버튼은 `whitespace-nowrap`(`button.tsx` 8).
- native 수정 전: label·설명을 영역 폭에서 감싸 egui 가 단어 안에서도 끊음(epaint `RowBreakCandidates::get`의 `.or(self.any)`).
- 구현: `line_box(ui, text, font, width)` = max(width − 32, 공백으로 나눈 단어 중 한자·가나·한글이 없는 단어의 최대 폭). 이 글자가 든 단어는 원본 WebKit 이 글자(음절) 사이에서도 줄을 바꾸므로 줄 폭을 넓히지 않습니다(범위 `CJK_BREAKABLE`: 한자·가나는 epaint `font.rs` 863-879 `is_cjk`와 같고, 한글 음절·자모는 9절 리뷰 반영으로 더함). egui 는 이런 단어가 줄보다 넓으면 한자·가나는 `cjk` 후보로, 한글은 `any` 후보로 글자 사이에서 끊습니다(epaint `text_layout.rs` 1282-1323). 줄 영역(상태 표시줄)은 그대로 줄바꿈 없음. fix-desktop-18 의 stack 상자(`stack_box_size`, `stack_height`, `allocate_ui_with_layout`)는 그대로 둡니다.
- 2026-10-27 결정("영역 rect 로 clip")은 유지합니다. rail 보다 넓은 한 단어는 가운데 기준으로 넘쳐 clip 에 잘립니다(원본은 이웃 위로 보임).
- workbench `assert_fallback`: rail 예외(`NARROW_RAIL_FALLBACK`, 넘치면 가로 가운데·넘침 단언을 건너뜀)를 지웠습니다. 모든 영역에서 `empty_state_findings`, 열 영역에서 label·설명 galley 와 재시도 버튼 노드의 가로 중심 = 영역 중심, 여러 단어가 있는 줄이 영역 밖으로 나가지 않음(넘침은 한 단어 줄만)을 단언합니다. 상태 표시줄은 가로 한 줄 묶음이라 항목별 가로 중심 대신 묶음 중심(`empty_state_findings`)만 씁니다.
- 바뀐 측정(fix-desktop-18, 보이는 부분만 잼)과의 관계: 새 단언은 clip 밖으로 넘친 글을 `content_block`이 아니라 galley rect 와 줄 글자로 직접 재므로 측정 변경의 영향을 받지 않습니다(fix-desktop-18 QA 7절의 "화면 전용 단언"). 앞 lane 이 적은 "x +4"는 지금 기준에서 재현되지 않았습니다.

### 3.3 e17-font-and-line

- 앱 파일 열기 실패: 원본 `app-file-pane.tsx` 143 `text-sm`. native 는 `colored_label`(egui Body 13). 편집기 열기 실패와 같은 원본 클래스라 같은 `file_loading::show_failed`(14/20, `centered_stack`)를 씁니다. 색 `banner_appearance.error`는 그대로.
- git 저장소 아님: 원본 `git-panel-container.tsx` 249 `text-sm`(20 줄). native `LayoutJob::simple`은 줄 높이가 없어 16. 공용 `centered_stack::galley`로 20 줄을 줍니다. 버튼 위치는 글 높이를 따라 계산되므로 간격 12 가 원본 줄 상자 기준이 됩니다.

### 3.4 e17-measure-pattern-only

2절 표. 고친 것은 2·3번(UI `shell.rs`)이고, 나머지는 처음부터 원본과 같았습니다.

## 4. 실패 검사 → 통과 기록

제품 코드를 되돌리지 않고, 검사를 먼저 써서 실행한 뒤 고쳤습니다.

| 검사 | 수정 전 결과 | 수정 뒤 |
| --- | --- | --- |
| 실제 App 적재 중 탭 | `bg-editor-background only while loading in [[297.0 65.0] - [1000.0 676.0]]: [Path(PathShape { points: [[309.5 80.1], … [305.4 81.0]], stroke: PathStroke { width: 3.0, … } })]` | 통과 |
| 실제 App 앱 파일 열기 실패 | `Failed to open file in [[297.0 65.0] - [1000.0 676.0]]: Some(([[594.5 363.0] - [702.9 378.0]], TextFormat { font_id: FontId { size: 13.0, … }, line_height: None, … }, 1))` | 통과 |
| UI lib rail fallback(실제 en 문구) | `"Something went wrong." breaks inside a word: ["Somethin", "g went ", "wrong."]` | 통과 |
| workbench `assert_fallback`(rail 예외 지움, 첫 형태 "넘침 없음") | 두 rail 검사: `the text and the retry button overflow [[0.0 29.0] - [56.0 776.0]]: [[[-10.1 532.5] - [66.1 548.5]], [[-19.1 528.5] - [75.1 552.5]]]`(재시도 글과 버튼, label·설명은 영역 안). 원본 `whitespace-nowrap`·단어 단위 넘침 근거로 단언을 3.2절 형태로 바꿈. 그 형태의 첫 실행에서 상태 표시줄(가로 묶음)에 항목별 가로 중심을 적용한 검사 설계 실패 1건(`errorBoundary.statusBar … is off the items-center line` 등 3건) → 열 영역에만 적용 | 102 통과 |
| UI lib git 저장소 아님 | `text-sm [[76.0 290.0] - [284.6 306.0]] TextFormat { font_id: FontId { size: 14.0, … }, line_height: None, … }` | 통과 |
| workbench 파일 없음 | 두 pane 모두 `text-sm opacity-40 [[426.3 424.5] - [539.2 440.5]] … size: 14.0 … line_height: None`(16) | 통과 |
| workbench 프로젝트 선택 | `m-auto text-app-sidebar-icon-default in [[56.0 29.0] - [1280.0 776.0]]: [[618.0 395.0] - [718.0 410.0]] … size: 13.0 … color: #40_FE_00_80` | 통과 |
| UI lib 검색 안내 글꼴 단언 추가 | 첫 실행 `editor searchEditor.noResults: text-xs font sizes [12.0, 12.0]`(같은 글이 검색 편집기에 두 번 그려져 "정확히 하나" 단언이 지나침, 검사 설계) → 본문 안 글만 재도록 고침 | 통과 |
| 실제 App 이미지 해독 실패, diff 실패, 끌어 놓기 덮개 | 처음부터 통과(이상 없음 판정의 근거로 남김) | 통과 |

## 5. 검증 명령과 결과

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17`, manifest 는 각 crate 의 `Cargo.toml`. `<휴지통 3개>`는 04 문서 2절의 앱 휴지통 검사 3개 `--skip`. 앱 필터 `<관련 필터>` = `welcome shell settings dialog git palette file_loading preview terminal search problems outline toast status_bar theme missing_draft explorer string_audit 실제_원본이_지워진_초안_보기 실제_app_상태_표시줄_항목은 error_boundary file_drop unavailable`(button-sweep 필터 + 이 묶음 화면의 `error_boundary file_drop unavailable`).

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 고치기 전(button-sweep 변경 위, 기준 `ca8c5f62`) | 38개 결과 줄 합계 1164 passed, 0 failed(lib 582, workbench 100) — button-sweep QA 10.3절과 같은 수 |
| 앱 `cargo test --quiet --lib -- <관련 필터> --test-threads=2 --skip <휴지통 3개>` | 고치기 전 | 558 passed, 0 failed, 867 filtered out(110.72초) |
| UI 같은 전체 검사 | 고친 뒤 | 38개 결과 줄 합계 1168 passed, 0 failed(lib 584 = 582 + 새 2: rail fallback, git 저장소 아님; workbench 102 = 100 + 새 2: 파일 없음, 프로젝트 선택; 나머지 바이너리 수 같음) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고친 뒤 | 종료 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0(`cargo fmt`가 이 lane 이 고친 파일만 다시 맞춤) |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 종료 0(같음) |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 고친 뒤 | 종료 0 |
| 앱 `cargo test --quiet --lib -- file_loading_layout_tests --test-threads=2` | 고친 뒤 | 6 passed, 0 failed(기존 1 + 새 5) |
| 앱 `cargo test --quiet --lib -- <관련 필터> --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 563 passed, 0 failed, 867 filtered out(5.1절) |

경고 출력은 모두 `native/vendor`(egui-input `f32::EPSILON`, wry-preview deprecated·`unused_unsafe`, eframe `package.homepage`)입니다. 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(bun 으로 worktree 에 없는 `node_modules`를 읽음, 이 lane 변경과 무관, 메인 병합 게이트), 필터 없는 앱 전체 검사(메인 병합 게이트), remote-web wasm check(원격 삭제로 `native/taide-remote-web`이 없음). 사용자 문구는 더하지 않았습니다(`string_audit`는 관련 필터에 포함). GUI·실기는 하지 않았습니다(7절).

### 5.1 앱 관련 필터 고친 뒤

`cargo test --quiet --lib -- <관련 필터> --test-threads=2 --skip <휴지통 3개>`: 563 passed, 0 failed, 867 filtered out(135.99초). 고치기 전 558 + 새 실제 App 검사 5(`file_loading` 필터에 걸리는 `file_loading_layout_tests` 5건), filtered 수는 같음. 시간 초과·흔들림 없음. 이 필터는 이름에 `error_boundary`·`settings`·`file_loading`·`missing_draft`·`git`·`string_audit`가 든 앱 lib 검사를 모두 포함합니다(바꾼 앱 화면의 이웃 검사가 여기에 듭니다).

## 6. 원본과 다르게 둔 점, 남긴 것

| 항목 | 내용 | 이유 / 필요해지는 때 |
| --- | --- | --- |
| rail 보다 넓은 한 단어 | 원본은 이웃 위로 넘쳐 보이고, native 는 영역 clip 에 잘림 | 2026-10-27 결정(영역 clip) 유지. 실기에서 잘린 글자가 문제로 보일 때 |
| 한글 줄바꿈 | 정정(9절 리뷰 반영): 처음 적은 "egui 는 한글을 공백에서만 끊음, ko 는 원본보다 줄이 적을 수 있음"은 틀렸습니다. egui 는 한글을 `cjk` 후보로 보지 않지만(`font.rs` 877 TODO) 줄에 공백 후보가 없으면 `any` 후보로 음절 사이에서 끊습니다(`text_layout.rs` 1314-1323). 실제 결함은 `line_box`가 한글 단어를 끊기지 않는 단어로 재어 줄 폭을 넓힌 것이었고(ko 설명이 67px 한 줄로 rail 양쪽 clip 에 잘림), 한글 범위를 더해 고쳤습니다. 남은 차이: 한 줄에 공백과 음절 경계가 함께 있으면 egui 는 공백을 먼저 고르고(`word_boundary`), WebKit 은 음절까지 채웁니다. 마침표가 줄 머리로 넘어가는 것(egui)과 앞 음절에 붙는 것(WebKit, UAX #14 IS)도 다를 수 있습니다. 둘 다 줄 폭 24 안이라 가운데·rail 안 단언에는 영향이 없습니다 | egui 줄바꿈 규칙 전체의 차이라 이 화면만 따로 맞추지 않음. 실기 7절 ko 행에서 줄 모양이 문제로 보일 때 |
| 라틴·한글 섞인 한 단어 | `line_box`는 한글이 든 단어 전체를 줄 폭 계산에서 뺍니다. "TAIDE에서"처럼 섞인 단어의 라틴 부분이 24 보다 넓으면 egui 가 그 부분 안에서도 끊을 수 있음(원본은 라틴 부분을 끊지 않음) | 지금 오류 경계 문구(en·ko·ja 카탈로그)에는 섞인 단어가 없음. 문구가 바뀔 때 |
| 편집기 아닌 탭(2절 4번) | 모든 `TabKind`가 전용 분기로 가고(`domains/editor.rs` `show_tab` 6374-6426) Welcome 은 shell 이 먼저 그려(`UI/shell.rs` 2258-2260) `show_unavailable_tab`에 닿는 실제 경로가 없음. 원본도 `pane-node-view.tsx` 255-264 가 9개 종류(file·terminal·settings·diff·claudeDiff·untitled·searchEditor·appFile·welcome)를 모두 빼 이 분기가 쓰이지 않음 | 새 탭 종류가 생길 때 측정. native 글의 둘째 줄 `tab.contentUnavailable`(원본에 없는 키 사용)은 그때 함께 확인 |
| 커밋 상세·파일 이력 diff 실패 | UI `git-commit-detail.rs` 226-252, `git-history.rs` 235 가 편집기 영역 diff 실패와 같은 `painter.text(CENTER_CENTER)`. 이번에 재지 않음. 갱신(2026-12-22): 측정함. 앞 문장은 사실과 달랐습니다. 커밋 상세와 이력 목록의 안내는 원본처럼 왼쪽 줄이고, 가운데에 오는 것은 이력에서 고른 커밋의 diff 실패뿐입니다(`2026-12-22-native-lane-fix-desktop-20-git-panels.md` 3절) | 해당 패널 하네스를 만들 때 |
| 가운데 한 줄 글의 20px 줄 상자 | egui 는 `line_height`를 주면 글자를 줄 상자 위에 붙여(epaint `text_layout.rs` 977-984) CSS(줄 상자 가운데)보다 약 2px 위에 그림. 앞 lane 의 관례(측정 = galley rect)를 따라 파일 없음·앱 파일 열기 실패·git 저장소 아님에 20 을 줌 | 픽셀 대조(배치 31)에서 글자 위치 차이가 보이면 `valign`으로 맞춤. 이번 묶음 범위 밖 |
| untitled 탭 적재 중 spinner·실패 글 | 원본에 대응 화면이 없음(`untitled-pane.tsx`) | 바꾸지 않음(앞 lane 6절과 같음) |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 큰 파일(수 MB 텍스트)을 처음 열기 | 적재되는 동안 편집기 자리에 배경만 보이고 왼쪽 위 돌아가는 표시가 없으며, 적재가 끝나면 바로 본문이 나옴 | `editor-pane.tsx` 363 |
| 개발 빌드에서 Activity Bar 오류 화면 띄우기(`./start.sh --fallback` 계열, `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` R절) | "Activity" / "Bar", "Something" / "went" / "wrong."처럼 단어 단위로 줄이 바뀌고 가운데. 단어가 rail 보다 넓으면 양쪽이 조금 잘림 | `error-boundary.tsx` 68 |
| 같은 화면을 언어 한국어·일본어로 | "액티비티 바"·"문제가 발생했습니다."(ja "アクティビティバー"·"問題が発生しました。")가 한두 글자씩 여러 줄로 감겨 rail 가운데에 모두 보이고 양쪽이 잘리지 않음. "다시 시도"·"再試行" 버튼은 원본처럼 한 줄(nowrap)이라 rail 보다 넓으면 양쪽이 조금 잘림 | `error-boundary.tsx` 68, `button.tsx` 8, 9절 |
| 프롬프트 템플릿 파일 자리에 같은 이름 폴더를 만든 뒤 설정 → 프롬프트 편집 | "Failed to open file"이 편집기 영역 가운데에 편집기 열기 실패와 같은 크기로 | `app-file-pane.tsx` 143 |
| git 저장소가 아닌 프로젝트에서 git 패널 | 안내 글과 Initialize Repository 버튼이 패널 가운데, 글과 버튼 사이 12px | `git-panel-container.tsx` 249 |
| 설정에서 빈 편집기에 Welcome 끄고 탭 모두 닫기 | "No file open"이 pane 가운데 흐린 글 | `pane-node-view.tsx` 273 |
| 모든 slot 을 닫아 프로젝트 선택 안내 띄우기 | "Select a project"가 사이드바 아이콘색(흐린 회색)으로 본문 가운데 | `app-shell.tsx` 219 |
| 깨진 png 열기, git 저장소 아닌 프로젝트의 diff 탭, Finder 에서 파일 끌어 오기 | 파일 이름·오류 글·덮개 아이콘과 글이 각 영역 가운데(이번에 바꾸지 않음, 원본과 같음 확인용) | 2절 6·7·10번 |

## 8. 범위 밖 수정과 사유

- `UI/search-panel-tests.rs`(앞 lane 검사): 검색 안내 측정 검사에 `text-xs` 12px 단언과 `ORIGINAL_TEXT_XS` 상수 추가. 지시 목록의 "검색 안내"를 글꼴까지 재기 위함.
- `UI/tests/workbench.rs`: `assert_fallback` 본문 교체(3.2절), 쓰이지 않게 된 `NARROW_RAIL_FALLBACK` 삭제, `text_rows_named`·`text_lines_named`·`centered_shell` 도우미와 검사 2개를 파일 끝에 추가. fix-desktop-18 은 이 함수를 이 lane 몫으로 남겼습니다(fix-desktop-18 QA 1절).
- `APP/application-file-loading-layout-tests.rs`(fix-desktop-13 이 만든 실제 App 검사 파일, fix-desktop-11 대상 목록 밖): 새 실제 App 검사 5개와 도우미를 더함. fix-desktop-11 대상 파일(`application-inlay-hints-tests.rs`, `application-project-rail-tests.rs`의 공용 도우미)은 바꾸지 않고 가져다 씀.
- `UI/shell.rs`: 두 줄(프로젝트 선택 색, 파일 없음 줄 높이)과 상수 1개. fix-desktop-16 이 같은 파일의 slot 머리 끌기·메뉴를 고치므로 이웃 hunk 충돌 가능성만 있습니다(810-818, 2271-2284 부근).
- `UI/git-scm.rs`: `not_a_repository`만. fix-desktop-16 의 git 메뉴 부분과 다른 함수입니다.
- `APP/domains/settings.rs`: `show_app_file_tab`의 실패 분기만. 설정 화면 AI 구역(ai-providers)은 건드리지 않았습니다.

## 9. 리뷰 반영 수정 (2026-12-16)

### 9.1 차단 항목: rail fallback 의 한글 단어가 줄 폭을 넓힘 (e17-rail-fallback-overflow, e17-font-and-line 의 fallback 줄바꿈)

- 확인: 리뷰가 맞았습니다. `UI/error-boundary.rs` `line_box`(358행)가 `CJK_BREAKABLE`(34행, 한자·가나 5범위)에 없는 한글 단어를 끊기지 않는 단어로 재어, ko 설명 "발생했습니다."의 폭(Noto Sans KR 12px 에서 약 67px)까지 줄 폭을 넓혔습니다. galley 가 rail(56) 가운데에 놓여 양쪽이 fallback 의 `set_clip_rect(rect)`에 잘립니다. 3.2절 구현 전에는 같은 입력을 영역 폭 56 에서 감아 모두 보였으므로 이 묶음이 만든 퇴행입니다.
- 원본 근거: `error-boundary.tsx` 68 `p-4 text-center`(span 폭 = max(안쪽 24, 끊을 수 없는 가장 넓은 단위)). WebKit 은 `word-break: normal`에서 한글 음절 사이도 줄바꿈 기회입니다(UAX #14 H2·H3, `keep-all`일 때만 막음). 그래서 한글 글의 단위는 음절 하나이고 span 폭은 24 입니다.
- egui 근거: epaint 0.36.2 `text_layout.rs` 1282-1323 `RowBreakCandidates`. 한글은 `cjk` 후보가 아니지만(`font.rs` 877 TODO) 줄에 공백 후보가 없으면 `get`의 `.or(self.any)`로 글자 사이에서 끊습니다. 그러므로 한글 단어를 줄 폭 계산에서 빼면 egui 가 24 폭에서 음절 사이로 감싸 원본과 같은 단위가 됩니다.
- 수정: `CJK_BREAKABLE`에 한글 음절 U+AC00–D7A3, 자모 U+1100–11FF·U+3130–318F·U+A960–A97F·U+D7B0–D7FF 를 더했습니다(5 → 10범위). `line_box`·fallback 함수의 다른 부분(fix-desktop-18 의 stack 상자 포함)은 그대로입니다.
- 검사(UI lib, 새로 씀): 앱의 글꼴 검사 fixture(`native/taide-native-app/tests/fixtures/fonts/NotoSansKR-Variable.ttf`, `NotoSansJP-Variable.ttf`)를 egui `Proportional` 대체 글꼴로 넣고, 실제 카탈로그(`crates/taide-locale/resources/locales/ko.json`·`ja.json`) 문구로 rail fallback 을 그립니다. egui 기본 글꼴에는 한글·가나 글리프가 없어 대체 글리프 폭으로 재면 결함이 드러나지 않으므로 실제 글꼴을 씁니다. 전제 단언: 설명의 공백 단어 중 하나가 rail 보다 넓음(실패 시나리오가 성립함).
  - `error_boundary::tests::좁은_rail의_ko_fallback_글은_원본처럼_한글_음절_사이에서_p_4_줄_상자로_줄을_바꿔_rail_안_가운데에_놓인다`: label·설명 galley 가 2줄 이상, 폭 ≤ `p-4` 안쪽 24(+0.5), rail 안, 가로 중심 = rail 중심(±0.5), 묶음 중심(`empty_state_findings`), 재시도 버튼 가로 중심 = rail 중심.
  - `…::좁은_rail의_ja_fallback_글은_한자_가나_사이에서_줄을_바꿔_rail_안_가운데에_놓인다`: 같은 단언에서 폭 24 만 뺌. egui 와 원본 모두 금칙 글자(작은 가나 `ィ`, 장음 `ー`, `。`)를 앞 글자에 붙여 단위가 24 보다 넓을 수 있기 때문입니다(`font.rs` 882-885 `is_cjk_break_allowed`, UAX #14 LB1 의 CJ → NS 기본값).
  - 재시도 버튼은 원본 `whitespace-nowrap`(`button.tsx` 8)이라 ko "다시 시도"(약 65px)는 원본도 rail 보다 넓습니다. `button_audit::buttons`는 영역 안 노드만 모으므로 두 검사는 rail 양옆으로 rail 폭만큼 넓힌 영역에서 버튼을 찾고 가로 중심만 단언합니다.
  - 공용 도우미: `rail_fallback`이 글 함수를 받게 하고(en 검사도 같은 함수), 화면 rect 를 rail(높이 600)을 덮는 `RAIL.union(screen())`으로 바꿨습니다. 전에는 400×300 화면에 600 높이 rail 을 그려 내용 묶음이 화면 아래 끝(300)에 걸렸고, ja 처럼 줄이 많으면 설명이 화면 밖에서 그려지지 않아 첫 실행에서 `"問題が発生しました。" is not painted`(검사 설계 실패)가 났습니다. en 검사는 이 변경 뒤에도 통과합니다.
- 실패 → 통과(제품 코드를 되돌리지 않고 검사를 먼저 씀):

| 검사 | 수정 전 | 수정 뒤 |
| --- | --- | --- |
| ko | `"액티비티 바" [[3.0 236.0] - [53.9 276.0]] does not wrap between characters at Some(24.0): ["액티비티", " 바"]`, `"문제가 발생했습니다." [[-6.0 284.0] - [61.0 332.0]] does not wrap … ["문제가 ", "발생했습니다", "."]`, 같은 galley `is not centered inside [[0.0 0.0] - [56.0 600.0]]`(rail 밖으로 왼쪽 6·오른쪽 5px) | 통과 |
| ja | 통과(한자·가나는 처음부터 줄 폭 계산에서 빠져 있었음, ko·ja 덮개 확인용) | 통과 |
| en(기존) | 통과 | 통과 |

### 9.2 과대 판정 정정

- 6절 "한글 줄바꿈" 행을 실제 동작으로 고쳤습니다("egui 는 한글을 공백에서만 끊음"은 틀린 전제, 실제 결함과 수정, 남은 차이). 라틴·한글이 섞인 한 단어의 남은 차이를 6절에 새 행으로 적었습니다.
- 1절 판정 표: e17-rail-fallback-overflow 의 fixed 범위를 "단어 가운데 끊김 제거, 여러 단어·한중일 글의 rail 안 가운데"로 한정해 적고, 지시의 "넘침 없음"은 원본 성질이 아니라 단언하지 않았다는 3.2절 근거와 남은 넘침(rail 보다 넓은 공백 없는 라틴 단어 한 개, nowrap 재시도 버튼은 영역 clip 에 잘림, 6절 첫 행)을 같은 칸에 적었습니다. 판정은 fixed 유지: 지시가 지목한 결함(rail 글 넘침)의 원본 대응 부분은 이제 en·ko·ja 실제 문구로 검사됩니다.
- e17-font-and-line: 판정 fixed 유지. 이 id 의 수정 대상(앱 파일 열기 실패·git 저장소 아님의 글꼴·줄 높이)은 fallback 줄바꿈과 다른 화면이고, 리뷰가 함께 적은 fallback 줄바꿈 결함은 9.1 의 같은 수정으로 닫았습니다.
- 기능표 commands-ui-82 비고에 정정 문장(en 문구만 근거였음, ko 퇴행과 수정, 새 근거)을 붙였습니다. complete 유지.
- 7절에 ko·ja 실기 항목을 더했습니다.

### 9.3 비차단 항목

| 항목 | 처리 |
| --- | --- |
| `domains/editor.rs`·`domains/shell.rs` 검사 모듈 선언이 목록 끝이 아니라 이름 순 중간 | 리뷰 반박: 두 선언을 목록 끝으로 옮기자 `cargo fmt -- --check`가 실패했습니다(rustfmt 기본 `reorder_modules`가 연속한 `mod` 선언을 이름 순으로 정렬, 차이 출력에서 원래 자리로 되돌림). 04 문서 1.9절의 "영역 파일 끝"은 선언 묶음의 자리이고, 묶음 안 순서는 rustfmt 가 정합니다. 원래 자리로 되돌렸습니다(최종 diff 변화 없음) |
| `file-loading.rs` `show_missing_draft`가 호출자 ui 의 `item_spacing.y`를 0 으로 남김 | 고침: 본문을 `ui.scope`로 감쌌습니다. 새 앱 lib 검사 `file_loading::tests::누락_초안_보기는_호출한_ui의_항목_간격을_바꾸지_않는다`. 수정을 먼저 넣고 검사를 뒤에 써서 수정 전 실패 기록은 없습니다(지금은 이어 그리는 위젯이 없어 화면 영향 없음, 리뷰와 같음) |
| `show_missing_draft`(`pub(crate)`)의 `///` 주석 | 지웠습니다(설명은 button-sweep QA 2·5절과 버그 문서 `2026-12-16-native-button-missing-draft-band.md`에 있음). `button_audit`의 `controls`·`targets`·`content`는 UI crate 의 `pub` 함수(공개 API)라 영어 doc 주석 예외에 들어 그대로 둡니다 |
| VSIX 후보 행 검사가 failure 행을 지나지 않음 | 고침: `vsix_대화상자_본문의_버튼은_…` 후보에 `Contrast` failure 행을 더해 세 행을 잽니다. failure 행의 테두리는 `set_opacity(0.5)`로 흐려지므로 행 테두리를 원래 색과 흐린 색 둘로 찾고, 비활성 체크박스·두 줄 글 묶음의 세로 중심과 오른쪽 실패 사유 글(`settings.themeImportThemeContrastFailure`)의 세로 중심이 행 중심인지 단언합니다(원본 `vsix-import-dialog.tsx` 129-161 `li flex items-center`, 실패 사유 `span shrink-0`). 처음부터 통과(결함 없음, 덮개 추가) |
| breadcrumbs 이웃 실제 App 검사(`application-tab-boundary-tests.rs`, `application-open-and-go-tests.rs`)가 필터 밖 | 이번에 앱 필터에 `tab_boundary open_and_go`를 더해 실행했습니다(9.4) |
| 명령 팔레트 훑기의 viewport 안 행만 재기 | 리뷰도 약화가 아니라고 봄. 바꾸지 않음(button-sweep QA 10.2절) |
| 리뷰가 cargo 를 직접 돌리지 못함 | 9.4 의 실행 결과로 대신합니다 |

### 9.4 검증 명령과 결과

공통 인자는 5절. `<휴지통 3개>`도 5절과 같습니다. 앱 필터 `<합친 필터>` = 5절 `<관련 필터>` + scrollbars QA 5절 필터(`breadcrumbs spreadsheet textarea commit snippet default_scrollbar`) + breadcrumbs 이웃 `tab_boundary open_and_go`.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고치기 전(지금 worktree 확인) | 종료 0 |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 고치기 전 | 38개 결과 줄 합계 1172 passed, 0 failed(lib 586, workbench 102) — scrollbars QA 5절 고친 뒤 수와 같음 |
| UI `cargo test --quiet --features native-host,inspection --lib -- 좁은_rail` | 검사 먼저 씀 | 첫 실행 1 passed·2 failed(ja 는 화면 밖이라 그려지지 않은 검사 설계 실패, ko 는 9.1 표의 결함) → 화면 rect·버튼 찾는 영역을 고친 뒤 1 passed·1 failed(ko 결함만) → 수정 뒤 3 passed |
| UI 같은 전체 검사 | 고친 뒤 | 38개 결과 줄 합계 1174 passed, 0 failed(lib 588 = 586 + ko·ja 2, 나머지 바이너리 수 같음) |
| UI `cargo test --quiet --features native-host,inspection --lib -- vsix_` | VSIX 검사에 failure 행을 더한 뒤 | 9 passed, 0 failed. 바꾼 것은 lib 검사 하나라 UI 전체는 위 1174 를 그대로 씀 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤(VSIX 검사 포함) | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0(처음 `painted_text` 서명 줄바꿈 1건을 손으로 맞춤) |
| 앱 `cargo fmt -- --check` | 모듈 선언을 목록 끝으로 옮긴 뒤 | 실패(`domains/editor.rs`, `domains/shell.rs` 선언 순서, 9.3) → 되돌린 뒤 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 고친 뒤 | 종료 0 |
| 앱 `cargo test --quiet --lib -- <합친 필터> --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 621 passed, 1 failed, 812 filtered out(104.50초). 실패는 새 검사 `누락_초안_보기는_…`가 `run_ui` 출력의 `textures_delta`를 비우지 않고 버려 epaint `TexturesDelta` drop 단언에 걸린 검사 설계 실패(`Dropped TexturesDelta with 2 unapplied deltas`). 전체 수 1434 = scrollbars QA 의 1433 + 새 검사 1. 시간 초과·흔들림 없음. breadcrumbs 이웃 `tab_boundary`·`open_and_go` 실제 App 검사 포함 |
| 앱 `cargo test --quiet --lib -- file_loading::tests missing_draft --test-threads=2` | 위 검사 설계를 고친 뒤(`textures_delta.clear()`) | 11 passed, 0 failed. 바꾼 것은 그 검사 하나라 합친 필터는 621 + 1 = 622 통과로 봅니다 |

고치기 전 앱 수: 앱 쪽 변경(`file-loading.rs`)을 먼저 넣은 뒤라 이번에 앱 고치기 전 수를 따로 재지 않았습니다. 비교 기준은 5.1 절(563)과 scrollbars QA 5절(176, 전체 1433)의 기록이고, 이번 합친 필터는 두 필터의 합집합에 `tab_boundary open_and_go`를 더한 것이라 수를 직접 빼서 비교할 수 없습니다. 실패 0 과 전체 수 +1(새 검사)로 확인했습니다. 실행하지 않은 것: UI `snippet_`·`설치된_monaco`(bun 이 worktree 에 없는 `node_modules`를 읽음, 이 변경과 무관), 필터 없는 앱 전체 검사(메인 병합 게이트), remote-web wasm check(원격 삭제로 해당 없음), GUI·실기(7절 ko·ja 행). 사용자 문구는 더하지 않았습니다(`string_audit`는 합친 필터에 포함).

### 9.5 실제 앱 경로

로케일이 ko 일 때 앱은 `main.rs` → `NativeApplication` → UI `NativeShell::show`의 Activity Bar 경계(`UI/shell.rs` 787-791, `Region::ActivityBar`, rail `w-14`)가 panic 하면 이 lane 이 고친 `error_boundary::fallback` → `line_box`를 부릅니다. 글은 `FallbackTexts::new`(`UI/shell.rs` 292)가 경계 앞에서 `ShellSurfaces::text`(앱 locale 카탈로그)로 미리 풀어 둔 값이고, UI 검사는 같은 `crates/taide-locale` 카탈로그 파일을 읽습니다. 앱의 한글 글꼴은 시스템 UI 글꼴 뒤 CJK 대체 글꼴(`APP/ui-fonts.rs`의 한국어 대체 `Apple SD Gothic Neo`)이라 음절 폭이 검사 fixture(Noto Sans KR)와 몇 px 다를 수 있지만, 줄 폭 계산에서 한글 단어를 빼는 규칙은 글꼴과 무관합니다.

### 9.6 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| ko·ja fallback 의 실제 App 검사 | 앱 로케일 ko 로 Activity Bar 경계 panic 주입 | UI lib 검사가 같은 `fallback` 함수와 실제 카탈로그·글꼴 fixture 를 지남. 실제 App 은 시스템 글꼴 적재가 환경마다 다름 | 낮음 | 오류 화면 배치를 다시 바꿀 때 |
| 라틴·한글 섞인 한 단어 | 6절 행 | 지금 문구에 없음 | 낮음 | 오류 경계 문구가 바뀔 때 |
