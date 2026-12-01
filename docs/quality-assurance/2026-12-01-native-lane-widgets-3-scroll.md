# widgets-3 lane 묶음 scroll 검증 기록

> 작성일: 2026-12-01 · lane: widgets-3(브랜치 `lane/widgets-3`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/widgets-3`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.4절 77 / 앞 묶음 `2026-11-30-native-lane-widgets-2-buttons-scroll.md` 5절 / 기능표 commands-ui-77 비고 / 메인 채택 결정 (2)

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| commands-ui-77 scroll-area / overlay-scrollbar / scroll-container / use-overlay-scrollbar | complete | `UI/ui-scroll.rs`에 `Tracks`(track 두께·끝 여백, `trackClassName` 대응)와 `show_rows`를 더하고, 남은 소비 화면(탭 바 가로, 마크다운 미리보기, 미리보기 pdf·hwp·spreadsheet·image·presentation, 탐색기 트리, outline, 검색 패널 본문·검색 편집기, git 변경 목록·commit 상세, commit graph, 파일 이력)을 이전. 원본 TS 소비자 21개 파일이 모두 `ui_scroll`을 거침 |

## 2. 원본 동작 근거

- `src/shared/scroll/scroll-container.tsx`: viewport 기본 scrollbar 숨김, `orientation` 기본 vertical. both면 세로 track `bottom-2.5`, 가로 track `right-2.5`(두 track이 서로 비켜 감), 그 밖은 0.
- `src/shared/scroll/overlay-scrollbar.tsx`: track 10px(`w-2.5`/`h-2.5`), `trackClassName`이 track 모양을 덮어씀, thumb는 track 두께 전체(`w-full`/`h-full`).
- 소비 화면(`grep -rn -E "<ScrollContainer|<OverlayScrollbar" src`) 중 이번 묶음 대상:
    - `widgets/editor-area/pane-tab-bar.tsx` 287: 가로, `trackClassName='h-[3px]'`. track은 탭 목록과 추가 메뉴를 감싼 바깥 `relative` div 기준이라 추가 메뉴 아래까지 이어짐.
    - `features/editor/markdown-preview.tsx` 34·35: 세로 `bottom-2.5`·가로 `right-2.5` = both와 같은 모양. 여백 `px-6 py-4`는 viewport 안.
    - `features/preview/pdf-preview.tsx` 202, `hwp-preview.tsx` 161, `spreadsheet-preview.tsx` 80, `image-preview.tsx` 10: `orientation='both'`.
    - `features/preview/presentation-preview.tsx` 67(왼쪽 `w-48` 슬라이드 목록, `py-1`)·81(본문, `px-4 py-3`): vertical.
    - `features/explorer/file-tree.tsx` 413, `features/outline/outline-panel.tsx` 148: vertical(가상 목록).
    - `features/search/search-panel.tsx` 248, `widgets/search-editor/search-editor-pane.tsx` 181: vertical. native에서 이 컨테이너에 해당하는 것은 hint·결과 없음·실패 보기(결과 목록은 `search-results-list.tsx` 83, 앞 묶음에서 이전).
    - `widgets/git-panel/git-panel.tsx` 556(변경 목록)·680(commit 상세 파일 목록), `commit-graph.tsx` 131, `widgets/file-history/file-history-panel.tsx` 86: vertical.
- overlay 대상이 아닌 목록: `UI/settings-view.rs` 언어 Picker 목록은 원본 `features/settings/language-picker.tsx` 54 `CommandList`(`shared/ui/command.tsx` 68 `scrollbar-hidden`)라 scrollbar를 숨기는 것이 원본입니다. 같은 `CommandList`인 `font-picker.tsx` 66·`option-picker.tsx` 63(native `UI/settings-code-view.rs` Picker), `branch-switcher.tsx`(`APP/git-branch.rs`), 프로젝트 표시 아이콘 grid(`UI/project-display-dialog.rs`)도 같습니다. 넷 다 기준 커밋에는 egui 기본 scrollbar였고 이번 lane이 `ScrollBarVisibility::AlwaysHidden`을 새로 적용했습니다(8절, 처음 보고의 "native 이미 숨김"은 잘못). `spreadsheet-preview.tsx` 55의 시트 탭 줄은 일반 `overflow-x-auto`(overlay 아님)라 대상 밖입니다.

## 3. 구현

### 3.1 공용 API (`native/taide-native-ui/src/ui-scroll.rs`, 메인 채택 결정 (2))

- `Tracks`: `Tracks::new(Orientation)`(10px, both면 각 track 끝 10px 비움) + `.thickness(f32)`(`h-[3px]`) + `.end_inset(f32)`(`bottom-*`/`right-*`, 음수면 viewport 밖까지 늘림). `From<Orientation>`이라 기존 호출자는 `Orientation`을 그대로 넘깁니다(`show`·`show_viewport`의 인자 타입이 `impl Into<Tracks>`).
- `show_rows(ui, id_salt, tracks, area, row_height, total_rows, |ui, range| ..)`: `ScrollArea::show_rows` 대응(탐색기 트리·spreadsheet 표).
- 검사용(`cfg(test)` 또는 `inspection` feature): `inspection_area_at(context, pos)`(마지막 pass에 그린 가장 안쪽 viewport와 방향), `inspection_tracks(context, shapes)`(완전히 보이는 track과 그 thumb).

### 3.2 화면 이전(id_salt는 기존 값 유지)

| 화면 | native 파일 | 방향·모양 |
| --- | --- | --- |
| 탭 바 | `UI/shell.rs`(`TAB_BAR_SCROLL`, child를 탭+추가 메뉴 막대로 넓히고 `ScrollArea::max_width(tabs_rect.width())`) | 가로, 3px, 끝 여백 `tabs_rect.right() - bar.right()`(음수, 추가 메뉴 아래까지) |
| 마크다운 미리보기 | `APP/editor-markdown.rs`(여백 Frame을 scroll 안으로) | both |
| 이미지 | `APP/preview.rs` `show_image`(`IMAGE_SCROLL`) | both |
| pdf·hwp | `APP/preview_pdf_surface.rs` `canvas`, `APP/preview_hwp_surface.rs` | both |
| spreadsheet | `APP/preview_spreadsheet_surface.rs`(`show_rows`) | both |
| presentation | `APP/preview_presentation_surface.rs` 두 목록 | vertical |
| 탐색기 트리 | `APP/explorer.rs`(`show_rows`, `("native-tree", project)`) | vertical |
| outline | `APP/symbol-outline.rs`(`show_viewport`, 키보드 reveal용 `vertical_scroll_offset` 유지) | vertical |
| 검색 패널·검색 편집기 hint·빈·실패 보기 | `APP/search-panel.rs` `show_message` | vertical |
| git 변경 목록 | `APP/git-scm.rs`(`show_viewport`) | vertical |
| commit 상세 | `APP/git-commit-detail.rs` | vertical |
| commit graph | `APP/git-graph.rs`(`show_viewport`) | vertical |
| 파일 이력 | `APP/git-history.rs` | vertical |

### 3.3 실제 앱 경로

`main.rs → NativeApplication` → 탭 바 `NativeShell`(UI `shell.rs`), 미리보기 `domains/preview.rs` `show_preview_tab`(822, hwp·pdf·presentation·spreadsheet·image 분기), 마크다운 `editor_markdown::State` 미리보기, 사이드바 `symbol_sidebar` 보기(탐색기 트리·outline·검색·git), git 그래프·상세·파일 이력 패널. App 검사는 아래 5절의 실제 App 경로를 지납니다.

### 3.4 이 묶음의 진행 메모

이 묶음은 같은 지시로 한 번 시작됐다가 끊긴 뒤 이어서 마쳤습니다. 앞 실행이 `ui_scroll` API·화면 이전·화면별 단언 대부분(탭 바, 마크다운, 탐색기 트리, 검색 패널·검색 편집기, git 네 곳)을 이미 작업 트리에 남겼고, 이어 받은 실행은 단언이 없던 화면(outline, presentation 두 목록, pdf·hwp·spreadsheet·image)에 검사를 더하고 전체 검증·문서를 마쳤습니다. 이 화면들의 구현은 단언을 쓰기 전에 이미 들어와 있어 "실패 먼저"를 그 순서로 재현하지 못했습니다. 새 단언은 `ui_scroll`을 거치지 않으면 `inspection_area_at`이 `None`을 돌려 실패하는 형태입니다.

## 4. 원본과 다르게 둔 점(근거)

1. hwp: 원본은 쪽 그림이 없어도 `ScrollContainer`를 그립니다(`hwp-preview.tsx` 161, 안이 빔). native는 texture가 있을 때만 scroll 영역을 만듭니다. 내용이 없으면 스크롤할 것이 없어 overlay track이 나타나지 않으므로 보이는 결과가 같아 기존 구조를 유지했습니다.
2. outline: 키보드 이동 reveal을 위해 매 frame `vertical_scroll_offset(self.scroll_offset)`을 넘기는 기존 구조를 유지합니다. thumb drag·track 누름의 목표 offset은 `ui_scroll`이 그 뒤에 덮어쓰고, 화면이 frame 끝에 `state.offset`을 다시 저장하므로 두 경로가 충돌하지 않습니다.
3. 탭 바: track이 추가 메뉴 아래까지 이어지도록 child UI를 탭+추가 메뉴 막대(`bar`)로 넓히고 viewport는 `ScrollArea::max_width(tabs_rect.width())`로 제한했습니다. 탭 내용은 viewport로 잘리고, track은 원본처럼 스크롤 가능할 때만 포인터를 받습니다.
4. 검색 패널·검색 편집기: 원본 `ScrollContainer`는 hint·결과 없음·실패 문구와 결과 목록을 함께 감쌉니다. native 결과 목록은 이미 `search-results.rs`의 가상 목록(`show_viewport`, 앞 묶음)이라 이번에는 문구 보기만 `show_message`로 감쌌습니다. 문구가 viewport보다 길면 스크롤됩니다.

## 5. 검증(실제 실행 명령과 결과)

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-3`. 경고는 모두 기존 것(벤더 crate deprecated, `zen.rs` unused mut, `fixture_with_emmet_peek`, `workbench.rs` 2203 등)이고 이번 변경에서 생긴 것은 없습니다.

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과 |
| `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과 |
| `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib --test workbench -- --test-threads=2` | lib 316 통과(`ui_scroll::tests` 7건 중 새 3건: `both는_세로_track이_아래_10px_…`, `track_두께와_끝_여백은_…`, `inspection_area_at은_…`), workbench 52 통과(`탭바는_세로_휠을_가로_스크롤로_바꾼다`에 3px track·추가 메뉴까지 단언) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- explorer git search markdown preview outline problems system_usage symbol_sidebar --test-threads=2 --skip <휴지통 검사 3개>` | 397 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- outline 실제_app_미리보기는_외부_수정과 실제_app_pdf_미리보기는 --test-threads=2` | 12 통과(fmt 전), fmt 뒤 `string_audit`를 더해 14 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --test preview-presentation-host --test preview-spreadsheet-host --test preview-hwp-host --test preview-pdf -- --test-threads=2` | hwp-host 2, pdf 3, presentation-host 2, spreadsheet-host 5 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --test explorer -- --test-threads=2` | 22 통과 |
| `cargo fmt --manifest-path <app·UI Cargo.toml> -- --check` | 처음 실패(이 묶음 검사 코드의 `assert_eq!` 줄바꿈, `ui-scroll.rs` `inspection_area_at` 한 줄) → `cargo fmt` 적용 뒤 두 crate 모두 통과 |

화면별 단언(원본 위치 → 검사):

| 화면 | 검사 | 단언 |
| --- | --- | --- |
| 탭 바 `pane-tab-bar.tsx` 287 | UI workbench `탭바는_세로_휠을_가로_스크롤로_바꾼다` | track 1개, 높이 3px, 왼쪽 = 탭 viewport 왼쪽, 오른쪽 = 막대 오른쪽(추가 메뉴 포함), thumb 높이 3px |
| 마크다운 `markdown-preview.tsx` 34·35 | 앱 `실제_markdown_lossy_readonly는_미리보기_scroll과_선택을_허용하고_입력을_거절한다` | 스크롤 뒤 세로 track 10px, 미리보기 오른쪽 끝, 아래 끝이 10px 위(both 비켜 감) |
| image `image-preview.tsx` 10 · spreadsheet `spreadsheet-preview.tsx` 80 | 앱 `실제_app_미리보기는_외부_수정과_삭제와_프로젝트_닫힘을_여러_뷰에_반영한다`(새 단언) | 두 이미지 뷰와 시트 셀이 각각 `Both` viewport 안, viewport는 탭 막대 아래 |
| pdf `pdf-preview.tsx` 202 | 앱 `실제_app_pdf_미리보기는_…`(새 단언), 통합 `preview-pdf` `surface` | 쪽 그림 중심이 `Both` viewport 안 |
| hwp `hwp-preview.tsx` 161 | 통합 `preview-hwp-host` `surface`(새 단언) | 쪽 그림 중심이 `Both` viewport 안 |
| spreadsheet | 통합 `preview-spreadsheet-host` `spreadsheet_surface의_…`(새 단언) | 셀 글자가 `Both` viewport 안 |
| presentation `presentation-preview.tsx` 67·81 | 통합 `preview-presentation-host` `presentation_surface의_…`(새 단언) | 슬라이드 이름은 오른쪽 끝 ≤ 192px인 `Vertical` viewport, 본문은 왼쪽 ≥ 192px인 `Vertical` viewport |
| 탐색기 트리 `file-tree.tsx` 413 · 검색 패널 `search-panel.tsx` 248 | 앱 `실제_app_사이드바는_네_보기를_slot별로_전환하고_검색은_패널을_git은_scm_본문을_보인다` | 두 slot의 파일 행이 `Vertical` viewport 안, 검색 hint가 사이드바 본문 안의 `Vertical` viewport 안 |
| outline `outline-panel.tsx` 148 | 앱 `symbol_outline::tests::outline_목록은_스크롤하면_오른쪽_끝에_원본_10px_overlay_track과_thumb를_그린다`(새) | 마지막 행 reveal 뒤 `Vertical` viewport, track 1개 10px·viewport 높이 전체·오른쪽 끝, thumb가 track 두께 전체이고 위에서 내려옴 |
| 검색 편집기 `search-editor-pane.tsx` 181 | 앱 `실제_app_검색_편집기_탭은_패널_입력으로_열려_…` | 사이드바와 편집기 hint가 각각 `Vertical` viewport 안, 둘은 겹치지 않음 |
| git 변경 목록 `git-panel.tsx` 556 | 앱 `실제_app_긴_목록은_보이는_행만_그리고_sticky_머리말과_화살표_roving을_원본대로_한다` | 첫 행이 `Vertical` viewport 안, sticky 머리말도 그 안 |
| commit graph `commit-graph.tsx` 131 · commit 상세 `git-panel.tsx` 680 | 앱 `실제_app_그래프는_로그를_레인_refs_배지_해시로_그리고_선택하면_상세와_commit_diff_탭을_연다` | 그래프 행과 상세 파일 행이 각각 `Vertical` viewport 안 |
| 파일 이력 `file-history-panel.tsx` 86 | 앱 `실제_app_파일_이력은_명령_탭_메뉴로_열리고_항목을_inline_diff로_보여준다` | 항목이 drawer 안의 `Vertical` viewport 안 |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 `node_modules`가 없어 bun oracle이 실패, 이번 변경과 무관, 메인 병합 게이트에서 실행), `--test snippet-editor`(snippet-editor 두 목록은 앞 묶음 이전분이고 이번 변경은 `show`의 인자 타입이 `impl Into<Tracks>`로 바뀐 것뿐이라 `--all-targets` 컴파일로 확인), 필터 없는 앱 전체 검사(메인 병합 때).

## 6. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 영역 | 수정 | 사유 |
| --- | --- | --- | --- |
| `UI/shell.rs` | shell | 탭 바 scroll 1곳(`ui_scroll::show`, child rect를 막대로) | 77 소비 화면(탭 바 가로) |
| `APP/editor-markdown.rs` | editor | 미리보기 scroll 1곳, 여백 Frame을 scroll 안으로 | 77 소비 화면 |
| `APP/explorer.rs`, `symbol-outline.rs`, `search-panel.rs`, `git-scm.rs`, `git-graph.rs`, `git-history.rs`, `git-commit-detail.rs`, `preview*.rs` | explorer-search·git·preview | 각 scroll 호출부만(id_salt 유지). `explorer.rs` diff가 큰 것은 closure 한 단계가 얕아져 rustfmt가 본문 들여쓰기를 다시 맞춘 것이고 `git diff -w`로 보면 호출부 교체뿐 | 77 소비 화면 |
| `APP/tests/preview-{pdf,hwp-host,presentation-host,spreadsheet-host}.rs`, `APP/application-preview-tests.rs`, `APP/symbol-outline-tests.rs` | preview·explorer-search | 화면별 overlay 단언, outline 검사 symbol 생성 helper(`flat_symbols`, 두 검사 공용) | 77 화면별 단언 |

`APP/domains/*.rs`·`APP/application.rs`의 status 대입·상태 표시줄, `UI/command-registry.rs`, `UI/editor_surface.rs`는 이 묶음에서 건드리지 않았습니다.

## 7. 남은 범위

- 77: 없음. 원본 소비자 21개 파일(`grep -rlE "scroll-container'|use-overlay-scrollbar'|overlay-scrollbar'" src`에서 `shared/scroll/` 제외)이 모두 `ui_scroll`을 거칩니다.
- 대상 밖으로 확인한 것: settings 언어·글꼴·옵션 Picker, branch switcher, 프로젝트 표시 아이콘 grid의 목록(원본 `CommandList` `scrollbar-hidden`, 이번 lane에서 숨김 적용, 8절), spreadsheet 시트 탭 줄(원본 일반 `overflow-x-auto`), 편집기 본문(원본 Monaco 자체 scrollbar).
- 메인 채택 결정 (3)(쓰이지 않는 Lucide 8종)은 buttons 묶음에서 처리했습니다(QA `2026-12-01-native-lane-widgets-3-buttons.md`). 이번 묶음은 아이콘을 바꾸지 않았습니다.

## 8. 수정(widgets-3 리뷰 반영, 2026-12-01)

- 리뷰 판정: "원본 소비자 21개 파일이 모두 `ui_scroll`을 거친다"는 리뷰가 grep으로 다시 확인해 맞다고 했습니다. 지적은 2·7절과 기능표 77행의 "settings Picker·branch switcher·프로젝트 표시 목록은 native가 이미 숨김"이 거짓이라는 것이고, 확인 결과 맞습니다.
- 확인: `git -C <worktree> grep -n AlwaysHidden HEAD -- native/taide-native-ui/src/settings-code-view.rs native/taide-native-ui/src/settings-view.rs native/taide-native-ui/src/project-display-dialog.rs native/taide-native-app/src/git-branch.rs` 결과 없음. 이번 lane diff가 네 곳에 `ScrollBarVisibility::AlwaysHidden`을 새로 더했습니다: `UI/settings-code-view.rs` 880(글꼴·옵션 Picker 목록), `UI/settings-view.rs` 1587(언어 Picker 목록), `UI/project-display-dialog.rs` 338(아이콘 grid), `APP/git-branch.rs` 313(branch switcher 목록). 원본 `src/shared/ui/command.tsx` 68 `CommandList`의 `scrollbar-hidden`과 같은 방향이라 결함은 아니고, 2·7절 문구를 "이번 lane에서 숨김 적용"으로 고쳤습니다.
- 검사 추가: UI `project_display_dialog::tests::아이콘_목록은_카탈로그가_넘쳐도_원본_command_list처럼_scrollbar를_숨긴다`. 아이콘 모드의 빈 검색어(카탈로그 56개, 8열 7줄)가 목록 최대 높이 176px를 넘는 것(첫·마지막 항목 accesskit rect)을 확인하고, `Role::ScrollBar` accesskit 노드가 없음을 단언합니다. vendored egui `ScrollArea`는 bar를 보일 때만(`show_factor != 0`) `WidgetType::ScrollBar` interact를 만들고(`scroll_area.rs` 1291~1340), `ui_scroll`은 egui bar를 `AlwaysHidden`으로 숨겨 이 노드를 만들지 않습니다. `AlwaysHidden` 한 줄을 잠시 빼고 실행해 1 failed를 확인한 뒤 되돌렸고, `project_display_dialog` 7 passed.
- 나머지 세 곳(settings 두 Picker, branch switcher)은 같은 한 줄 설정이라 대표 검사 1건으로 두었습니다(리뷰 권고 "검사 한 건").
- 6절 표에 더할 행: `UI/settings-code-view.rs`·`UI/settings-view.rs`·`UI/project-display-dialog.rs`·`APP/git-branch.rs` / settings·git / `AlwaysHidden` 한 줄씩(command-list 묶음 이전과 같은 diff) / 원본 `CommandList` `scrollbar-hidden`. `UI/project-display-dialog-tests.rs` / commands-ui / 위 검사 1건.
- 판정: commands-ui-77 complete 유지(구현·실제 앱 경로·자동 검사 충족, 문서 정정과 숨김 검사 추가).
