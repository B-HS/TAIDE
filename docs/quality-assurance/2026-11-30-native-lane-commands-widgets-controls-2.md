# commands-widgets lane 묶음 controls-2 검증 기록

> 작성일: 2026-11-30 · lane: commands-widgets(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-widgets`, 브랜치 `lane/commands-widgets`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 2.6절(공용 위젯 완료 기준, 메인 채택 결정), 3.4절 68·69·77·84 / 앞 묶음 `2026-11-09-native-lane-commands-ui-settings-controls.md`
> 시작 시 worktree는 깨끗했습니다(`git status` 변경 없음).

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-69 card | complete | Welcome 단축키 카드 안쪽을 원본 `welcome-screen.tsx` 110~124대로 바꾸고 workbench 여백·간격 단언 추가 |
| commands-ui-68 button | partial | `UI/ui-button.rs`(4 variant × 4 size) 작성, snippet-editor·공용 dialog(`ui_dialog`)·오류 경계 재시도·Welcome 버튼 이전, snippet-editor focus 판정을 `ui_focus`로 대체, close-dirty-tab App 단언 보강. 남은 화면은 5절 |
| commands-ui-77 overlay scrollbar | partial | `UI/ui-scroll.rs`(metrics 4함수·상수 4개, overlay track·thumb·1초 자동 숨김·hover 유지·thumb drag·track 누름 부드러운 스크롤) 작성, snippet-editor 두 목록과 시스템 사용량 프로세스 목록 이전. 남은 소비 화면은 5절 |
| commands-ui-84 file-group-header | partial | 공용 `APP/file-group-header.rs`(`paint`·`describe`) 작성, 문제 패널·검색 결과 그룹 머리의 그림과 accesskit이 이 모듈을 씀. 남은 것: hover·선택 checkbox·Enter/Space 활성화를 모듈로 옮기는 일(5절) |

## 2. 원본 동작 근거

- 68: `src/shared/ui/button.tsx` 7~35(공통 `inline-flex gap-2 rounded-md text-sm font-medium transition-all`, `focus-visible:border-ring ring-[3px] ring-ring/50`, `disabled:opacity-50 pointer-events-none`, 아이콘 16px; variant default `bg-primary hover:bg-primary/90`, destructive `bg-destructive text-white hover:bg-destructive/90 focus-visible:ring-destructive/20`, outline `border bg-background shadow-xs hover:bg-accent hover:text-accent-foreground`, ghost `hover:bg-accent hover:text-accent-foreground`; size default `h-9 px-4 has-[>svg]:px-3`, xs `h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5` 아이콘 12px, sm `h-8 gap-1.5 px-3 has-[>svg]:px-2.5`, icon-xs `size-6` 아이콘 12px). 소비: `src/widgets/snippet-editor/snippet-editor.tsx` 160~200(ghost sm 뒤로, outline sm 삭제, default sm 저장, outline xs + `Plus size-3.5` 새 파일·추가), `new-snippet-file-dialog.tsx` 65~68(outline·default), `src/shared/ui/alert-dialog.tsx` 119~137(Action = variant 전달 default, Cancel = outline), `src/shared/ui/dialog.tsx` 111(닫기 outline), `src/shared/ui/error-boundary.tsx` 78(outline xs), `src/features/welcome/welcome-screen.tsx` 56~66(default + outline 2개, 아이콘 포함).
- 69: `src/shared/ui/card.tsx`(Card `flex flex-col gap-4`, CardTitle `leading-none font-semibold`), `welcome-screen.tsx` 110~124(Card `py-4`, Header·Content `px-4`, Title `flex items-center gap-1.5 text-xs` + `Keyboard size-3.5`, Content `grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs`, 항목 `flex justify-between gap-2`: 설명 `text-app-sidebar-icon-default truncate`, `kbd shrink-0 opacity-70`).
- 77: `src/shared/lib/scrollbar-metrics.ts`(4함수), `src/shared/constants/scrollbar.ts`(1000ms, 24px, 1px, 100), `src/shared/hooks/use-overlay-scrollbar.ts`(스크롤 시 보임, 1초 뒤 숨김, track hover·thumb drag 중 유지, drag 끝·hover 이탈 시 타이머 재시작, thumb drag 비례, thumb 밖 track 누름은 thumb 중심 이동 `behavior: 'smooth'`), `src/shared/scroll/overlay-scrollbar.tsx`(track `w-2.5`/`h-2.5` `bg-scrollbar-track`, 스크롤 가능할 때만 `pointer-events-auto`, 보임 전환 `transition-opacity duration-200`, thumb `rounded-full bg-scrollbar-thumb hover:bg-scrollbar-thumb-hover`, `aria-hidden`), `src/shared/scroll/scroll-container.tsx`(both면 두 track이 모서리 10px를 비움). 원본 검사 사례는 `src/shared/lib/scrollbar-metrics.test.ts` 전부.

## 3. 구현

### 3.1 commands-ui-68

- 새 `UI/ui-button.rs`: `Variant { Default, Destructive, Outline, Ghost }`, `Size { Default, Xs, Sm, IconXs }`(`height()` 36/24/32/24), `Spec { label, icon, icon_size, variant, size, enabled, width }`와 `Spec::new(..).icon(..).enabled(..).width(..)`, `show(ui, Spec, &Tokens) -> Response`. 그림·motion은 snippet-editor의 `button`·`add_button`·`paint_button_focus`를 옮긴 것: 채움·글자색 hover와 150ms 전환(`button_color_motion`, 소유자가 없으면 즉시), outline 1px border + `shadow-xs`, 비활성 50% 투명도 전환과 클릭 무시, focus-visible일 때 outline border를 `ring`으로, 3px 링 `ring/50`(destructive는 `destructive/20`). focus-visible 판정은 `UI/ui-focus.rs` `is_visible`. 색은 호출자가 넘기는 `Tokens`(창별 테마 교체와 같은 토큰을 쓰도록).
- `UI/ui-focus.rs`: 기존 비공개 `update`를 `pub fn update`로 열어(문서 주석 추가) snippet-editor가 프레임 시작에 부르게 함.
- `UI/snippet-editor.rs`: `ButtonStyle`, `FocusModality`·`focus_modality_id`·`update_focus_modality`, `paint_button_focus`, `button`·`button_hovered`·`animated_button_color`·`button_text`·`add_button` 삭제. 머리 버튼 3개(ghost·default·outline sm), 대화상자 확인(default/destructive)·취소(outline) default size, `small_button`(outline xs + 14px 아이콘)이 `ui_button::show`를 부름. `Appearance`에 `tokens`(Tokens::new) 추가, 쓰이지 않게 된 필드 `button_hover`·`button_hover_foreground`·`primary`·`primary_foreground`와 상수 `SMALL_ICON_BUTTON_X`·`MODAL_BUTTON_HEIGHT`·`MODAL_BUTTON_X`·`BUTTON_HOVER_OPACITY`·`OUTLINE_SHADOW_*`·`BUTTON_RING_*`·`DESTRUCTIVE_RING_OPACITY` 삭제.
- `UI/ui-dialog.rs`: 비공개 `Style`과 개별 `button` 그림을 `ui_button::show`(default size) 호출로 교체. 이 함수를 쓰는 모든 alert·dialog(close-dirty-tab `APP/close_dialog.rs`, 탐색기 삭제 `APP/delete_dialog.rs`, settings 대화상자 `UI/settings-dialogs.rs`, 검색 바꾸기 확인 등)가 hover·focus 링·shadow-xs·medium 글꼴을 함께 얻음. `BUTTON_PADDING_X`와 쓰이지 않는 import 삭제. 첫 focus 동작(`focus_first`, 메인 2026-11-30 수정: 크기 측정 단계에서도 요청, 그리기 단계까지 대기 유지)은 그대로 둠.
- `UI/error-boundary.rs`: 재시도 버튼을 outline xs로(`RETRY_RADIUS`, 버튼 padding 설정 줄, `RichText` import 삭제).
- `UI/shell.rs` Welcome: 폴더 열기 default, 파일 열기·새 터미널 outline(default size, 비활성 50%).

### 3.2 commands-ui-69

- `UI/shell.rs` Welcome 단축키 카드: `welcome_card_title`(lucide keyboard 14px를 벡터로 그림 + gap 6 + 12px semibold `leading-none` 제목, 행 높이 14에서 세로 가운데), 카드 안 gap 16, `welcome_shortcut_grid`(2열, 열 간격 16, 행 간격 6, 칸마다 오른쪽 `kbd` monospace 12px 70% + gap 8 + 왼쪽 설명 muted 12px truncate, 줄높이 16). 기존 `egui::Grid` 4열 배치를 대체.

### 3.3 commands-ui-77

- 새 `UI/ui-scroll.rs`: `pub mod metrics`(`thumb_metrics`, `scroll_percent`, `offset_for_thumb_delta`, `offset_for_track_click`, 상수 `AUTO_HIDE_SECONDS` 1.0·`MIN_THUMB` 24·`SCROLL_EPSILON` 1·`SCROLL_PERCENT_MAX` 100), `Orientation { Vertical, Horizontal, Both }`, `TRACK_SIZE` 10, `show(ui, id_salt, orientation, area: ScrollArea, add_contents) -> ScrollAreaOutput`. 호출자가 설정한 `ScrollArea`에 `id_salt`와 `ScrollBarVisibility::AlwaysHidden`을 넣어 그리고, 그 위에 track·thumb를 그립니다. 상태(마지막 offset, 보임 기한, hover, drag 시작점, 부드러운 스크롤, 다음 프레임 offset)는 `ui.make_persistent_id(id_salt)` 기준 temp data. 스크롤로 offset이 바뀌면 1초 보임, 숨김 예약은 `request_repaint_after_secs`, 보임 전환 0.2초(`animate_bool_with_time`). thumb drag는 `Sense::drag` + `offset_for_thumb_delta`, track 누름은 `offset_for_track_click` 목표로 egui `scroll_animation`(1000pt/s, 0.1~0.3초) 시간과 cubic-out으로 이동, 적용은 다음 프레임 `vertical_scroll_offset`/`horizontal_scroll_offset`. 스크롤 불가면 track은 상호작용을 등록하지 않음(아래 내용이 포인터를 받음).
- 이전: `UI/snippet-editor.rs` 파일 목록(`snippet-files-scroll`)·항목 목록(`snippet-entries-scroll`), `APP/system-usage-view.rs` 프로세스 목록(`native-system-usage-processes`). id_salt 문자열은 그대로라 egui 스크롤 상태 id가 바뀌지 않음.

### 3.4 commands-ui-84

- 원본 `src/shared/ui/file-group-header.tsx` 19~36: 행 `text-xs`, 선택 가능하면 `pl-2` + checkbox, 본문 `role=button aria-expanded` `pl-1`(선택 없음 `pl-2`) `pr-2 gap-1`, `ChevronRight size-3`(펼치면 `rotate-90`), `FileTypeIcon size-3.5`, 이름 `font-medium truncate`, 경로 muted truncate, 개수 `ml-auto` muted.
- 새 `APP/file-group-header.rs`(16 문서 (d)대로 APP crate, `lib.rs` 알파벳 위치 `file_drop` 뒤): `Header { name, path, count, is_expanded, file_icon, file_color }`, `Colors { foreground, muted }`, `paint(ui, content, &Header, &Colors, &mut impl PaintIcon<Glyph>)`(chevron 12px·회전, gap 4, 파일 아이콘 14px, gap 4, 이름 medium, gap 4, 경로 muted, 한 줄 자름, 개수 오른쪽 끝 + gap 4), `describe(ui, response, label, is_expanded)`(Button 역할 + `set_expanded`).
- `APP/problems.rs` `show_panel` 그룹 행: chevron·파일 아이콘·`paint_tail` 개수·이름·경로 그림과 `set_expanded` 블록을 `file_group_header::paint`·`describe` 호출로 교체(본문 상자는 기존 `rect.shrink2(PADDING)`).
- `APP/search-results.rs` 그룹 행: 같은 그림·accesskit을 교체(본문 상자 왼쪽 = checkbox 뒤 `left`, 오른쪽 = `rect.right() - PADDING`), 쓰이지 않게 된 `CHEVRON_SIZE`·`FILE_ICON_SIZE` 삭제.
- 활성화(문제 패널 `inputs.activate(.., SpaceActivation::Press)`, 검색 결과 `activated`)와 hover 배경, 검색 결과 checkbox(`ui_checkbox`)는 각 패널에 남겼습니다. 둘 다 원본 `createActivationKeyDownHandler`처럼 Enter·Space 누름과 클릭에 반응합니다.

## 4. 원본과 다르게 둔 점(근거)

1. 68 motion: `transition-all` 150ms는 `button_color_motion` 소유자가 활성인 화면(snippet-editor)에서만 전환되고, 다른 화면은 즉시 바뀝니다(소유자 없으면 목표값 반환, 기존 동작). 색·크기·상태 판정은 같습니다.
2. 68 Welcome 버튼: 처음에는 아이콘 없이 글자만 그렸습니다. 그때 적은 사유("shell에 아이콘 그림 경로가 없다")는 틀렸습니다(같은 `UI/shell.rs`가 `lucide_icons::image`로 Clock을 그렸고 `ui_button::Spec::icon`이 `egui::Image`를 받음). 리뷰 수정에서 원본 `FolderOpen`·`FileText`·`Terminal` 16px와 `has-[>svg]:px-3`(여백 12)으로 그립니다. 근거·검사는 menus-icons QA 8.1절입니다.
3. 68 close-dirty-tab: 대화상자가 키보드 modality(포인터 입력 전)에서 열리면 첫 focus인 취소 버튼이 focus-visible 링을 그립니다. 브라우저에서 키보드로 연 Radix AlertDialog와 같습니다. App 단언은 취소 버튼을 outline `background` 채움으로 확인합니다.
4. 69 제목 아이콘: lucide `keyboard` SVG(`resources/keybindings/keyboard.svg`)의 rect·점·선을 14px로 축척해 벡터로 그립니다(`ui_dialog`의 lucide X 선례). shell이 `Icons` 텍스처를 갖지 않기 때문입니다.
5. 77 track 누름: 원본 `scrollTo({behavior:'smooth'})`의 시간 곡선은 브라우저 정의라, egui 기본 scroll animation 시간 범위와 cubic-out을 씁니다. thumb drag는 원본처럼 같은 프레임이 아니라 다음 프레임에 offset이 적용됩니다(1프레임 지연).
6. 77 접근성: 원본 track은 `aria-hidden`이라 accesskit 노드를 만들지 않습니다.
7. 84 문제 패널: 개수와 이름 사이 간격이 기존 8px(`paint_tail`의 `PADDING`)에서 원본 `gap-1` 4px로 바뀝니다. 검색 결과 이름·경로도 문제 패널처럼 공백을 접어 그립니다(원본 `truncate` = `white-space: nowrap`, 연속 공백을 접음). 두 패널 모두 자를 때 말줄임표 없이 자르는 기존 방식은 그대로입니다.

## 5. 남은 범위

- 68(완료 기준 2.6절 (b)): 원본 shadcn Button 소비 화면 중 아직 egui 기본 또는 개별 그림인 native 화면. `UI/conflict_banner.rs`(1), `UI/keybinding-editor.rs`(6), `UI/project-display-dialog.rs`(2), `UI/project-group-dialog.rs`(2), `UI/settings-sections-view.rs`(6), `UI/settings-view.rs`(9), `UI/theme-editor.rs`(5), `APP/open_path_dialog.rs`(2), `APP/preview_hwp_surface.rs`·`APP/preview_pdf_surface.rs`·`APP/status-editor.rs`(지역 `fn button`), `APP/search-panel.rs`(1), `APP/terminal_surface.rs`(13, 메뉴 관련 함수만 이 lane 범위), git(`APP/git-scm.rs` 3, `APP/git-graph.rs` 3), `APP/explorer.rs`(17, 원본이 shadcn Button인지 화면별 확인 필요). 괄호 수는 `grep -c -E "egui::Button::(new|opt_image_and_text|image_and_text)|ui\.button\(|Button::new\("` 결과이고 원본에서 shadcn Button이 아닌 것(icon-button 툴바, 메뉴 항목 등)이 섞여 있어 화면별 대조가 필요합니다.
- 갱신(2026-11-30, 리뷰 수정): Welcome 버튼 아이콘은 해소했습니다(4절 2). 같은 grep을 다시 세면 `UI/conflict_banner.rs` 1, `UI/keybinding-editor.rs` 6, `UI/settings-sections-view.rs` 6, `UI/settings-view.rs` 9, `UI/theme-editor.rs` 5, `APP/terminal_surface.rs` 7, `APP/explorer.rs` 1이고, `UI/project-display-dialog.rs`·`UI/project-group-dialog.rs`·`APP/open_path_dialog.rs`는 dialogs 묶음에서 `ui_dialog::footer`로 옮겨 0입니다. `APP/search-panel.rs`·`APP/git-scm.rs`·`APP/git-graph.rs`는 egui Button이 0이지만 직접 그린 버튼(`WidgetType::Button` 정보)이 있어 원본 shadcn Button 여부를 화면별로 대조해야 합니다.
- 77: 16 문서 3.4절 77 (d) 3의 나머지 소비 화면(테마·키바인딩 편집기, 탭 바 가로, 문제 패널, 마크다운 미리보기, 탐색기 트리, 미리보기, outline, Settings, 검색 패널·결과·검색 편집기, git 화면).
- 84: 행 hover 배경(`bg-explorer-item-hover`), 선택 가능할 때 `pl-2` checkbox(`ui_checkbox`), Enter·Space·클릭 활성화를 `file_group_header`로 옮겨 두 패널의 남은 복제(문제 패널 `inputs.activate`, 검색 결과 `activated`와 checkbox 배치)를 없애는 일. 문제 패널의 활성화는 여러 키 이벤트 순서를 보존하는 `ActivationInputs`를 거치므로 모듈 API에 순서 반환이 필요합니다.

## 6. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-widgets`.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection --lib -- ui_button` | 4 passed(새 검사) |
| UI `--test workbench -- welcome_단축키` | 처음 3회 실패(카드 rect가 `Shape::Vec` 안에 있음, `ui.horizontal`의 interact 높이 20, 오른쪽 정렬 galley 원점) → 검사·배치 수정 뒤 1 passed |
| UI `--test snippet-editor` | 18 passed(버튼 이전 뒤, overlay scroll 이전 뒤 각 1회) |
| UI `--lib`(전체) | 268 passed |
| UI `--test workbench`(전체) | 47 passed |
| UI `--lib -- ui_scroll` | 4 passed(새 검사) |
| 앱 `--lib -- 실제_app_dirty_탭_닫기 welcome error_boundary snippet --test-threads=2` | 17 passed, 1 failed(취소 outline border 단언: 키보드 modality focus 링으로 border가 ring 색, 4절 3) → 단언 수정 뒤 단독 1 passed |
| UI `cargo fmt` | 내 변경 파일 7개만 정리(실행 전 `--check -l` 목록이 모두 이번 변경 파일) |
| 앱 `--lib -- system_usage 실제_app_dirty welcome snippet string_audit error_boundary settings_ close_dialog delete_dialog project_group project_display` + 휴지통 검사 3개 `--skip`, `--test-threads=2` | 76 passed(사용자 문구 감사 `string_audit` 포함) |
| 앱 `cargo fmt -- --check -l` | 차이 없음 |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor·`editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| `git status --short` | Cargo.toml·Cargo.lock 변경 없음 |
| 앱 `--lib -- file_group_header problems search_results search_panel search_editor` + 휴지통 검사 `--skip`, `--test-threads=2` (84 이전 뒤) | 118 passed(새 `file_group_header::tests` 2건 포함) |
| 앱 `cargo fmt`(84 이전 뒤 `--check -l` 목록이 새 `file-group-header-tests.rs` 하나) → `--check` | 차이 없음 |
| 앱 `cargo check --quiet --all-targets`(84 이전 뒤) | 통과(경고는 위와 같은 기존 3건과 vendor) |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle이 실패하는 환경 원인, 이번 변경과 무관, 메인 병합 게이트에서 실행), `native/taide-native-app/tests/explorer-delete.rs`(실제 휴지통), 앱 lib 필터 없는 전체 실행(메인 병합 게이트).

새 검사:

- UI: `ui_button::tests::{네_variant와_네_size는_원본_높이_글자크기_채움_테두리_반경으로_그린다, hover는_primary_destructive를_90퍼센트로_outline_ghost를_accent로_바꾼다, 비활성은_50퍼센트로_흐리고_클릭을_무시한다, 포커스_링은_키보드_포커스에만_3px로_그리고_destructive는_20퍼센트_색이다}`, `ui_scroll::tests::{원본_scrollbar_metrics_사례표를_그대로_만족한다, 스크롤하면_10px_track과_thumb가_보이고_1초_뒤_숨으며_hover_중에는_남는다, thumb_drag는_원본_비율로_옮기고_track_누름은_thumb_중심이_누른_곳에_오게_부드럽게_스크롤한다, 스크롤할_수_없으면_track이_포인터를_받지_않고_그리지도_않는다}`, workbench `welcome_단축키_카드는_원본_여백과_제목_아이콘_간격과_2열_grid_간격으로_그린다`.
- 앱: `file_group_header::tests::{머리는_chevron_파일아이콘_이름_경로를_4px_간격으로_두고_개수를_오른쪽_끝에_그린다, 펼친_머리는_chevron을_90도_돌리고_accesskit에_펼침과_라벨을_알린다}`.
- 앱: 기존 `실제_app_dirty_탭_닫기는_공용_알림으로_그려_바깥_클릭에_열린_채이고_escape는_탭을_지킨다`에 저장(primary)·취소(outline background) 단언 추가. 버리기 채움 = `statusIndicator.error`(Tokens.destructive) 단언은 기존에 있었고 이번 공용 버튼 경로로 통과.

## 7. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `UI/shell.rs` | shell | Welcome 버튼 3개와 단축키 카드 안쪽 | 결정 6 A (b)(68·69 소비 화면) |
| `UI/error-boundary.rs` | 공용 | 재시도 버튼 1개 | 68 소비 화면 |
| `UI/snippet-editor.rs` | settings | 버튼·focus 판정·두 목록 scroll | 68·77 소비 화면 |
| `UI/ui-dialog-tests.rs` | 이 lane | `Color32` import 1개 | `ui-dialog.rs`에서 쓰지 않게 된 `Color32` import를 지워 `use super::*`로 들어오던 이름이 빠짐 |
| `APP/system-usage-view.rs` | shell | 프로세스 목록 scroll | 77 소비 화면 |
| `APP/application-commands-tests.rs` | commands | close-dirty-tab 검사 단언 2개 | 68 (e) App 검사 |
| `APP/problems.rs`, `APP/search-results.rs` | explorer-search | 그룹 행 그림·accesskit만 공용 머리 호출로 교체, 쓰이지 않게 된 상수 2개 삭제 | 84 소비 화면 |
| `APP/lib.rs` | 공용 | `file_group_header` 모듈 선언 1개 | 84 |
