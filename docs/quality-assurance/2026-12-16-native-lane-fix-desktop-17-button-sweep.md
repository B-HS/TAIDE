# QA: lane fix-desktop-17 1/3 button-sweep (b17-sweep-rest, b17-search-header, b17-missing-draft-band, b17-toast-action-cursor)

> 작성일: 2026-12-16 · worktree `TAIDE-lanes/fix-desktop-17`(브랜치 `lane/fix-desktop-17`) · 출발점 `2026-12-15-native-lane-fix-desktop-13-buttons.md` 4·7·11절, `-empty-states.md` 2·6·10절, `2026-12-15-native-lane-fix-desktop-12-cursor.md` 5절 · 버그 문서 `docs/bug/2026-12-16-native-button-*.md` 5건

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| b17-toast-action-cursor | fixed | UI `src/toast.rs` | UI `toast::tests::toast_닫기와_액션_버튼은_원본_sonner처럼_내용이_상자_가운데이고_액션_위에서도_cursor_pointer다` |
| b17-missing-draft-band | fixed | 앱 `src/file-loading.rs`(새 `show_missing_draft`), `src/domains/editor.rs`(분기가 그 함수를 부름, 쓰이지 않게 된 `ui_button` import 삭제) | 실제 App `missing_draft_scrollbar_tests::실제_원본이_지워진_초안_보기는_원본_editor_pane처럼_오류색_15퍼센트_띠_왼쪽에_14px_경고_아이콘과_text_xs_글을_두고_저장_버튼을_띠_오른쪽_끝_세로_가운데에_둔다`, 같은 파일 막대 검사(`py-2`·`px-3` 기대로 바로잡음), 앱 `file_loading::tests::누락_초안_띠는_좁은_폭에서도_…`(4.2절) |
| b17-search-header | refuted | 없음 | UI `search_panel::tests::검색_패널_머리_버튼은_원본_items_start와_icon_button_mt_0_5처럼_입력_상자_위끝보다_2px_아래에서_시작하고_입력_안_토글은_입력_상자_가운데다`(처음부터 통과, 판정 근거로 남김) |
| b17-sweep-rest | partial | UI `src/button-audit.rs`(검사 도구: `controls`·`targets`·`content`), `src/settings-view.rs`·`src/settings-code-view.rs`(언어 트리거 inset), `src/settings-sections-view.rs`(VSIX 후보 행), 앱 `src/problems.rs`(머리 줄) | 2절 표면 표의 훑기 검사 13개. 남은 것: 3.3절 |

b17-sweep-rest를 partial로 둔 이유: 지시 목록의 표면은 모두 훑었으나(2절), 원본 `rg`로 더 찾은 화면 중 git stash 목록·커밋 상세·파일 이력·태그 만들기·새 스니펫 파일 대화상자·플러그인 관리자·상태 오류 띠·미리보기 presentation·spreadsheet 도구 줄·outline 행·rail 프로젝트 아이콘/그룹 머리·편집기 탭 줄은 이번 묶음에서 훑지 못했습니다(3.3절).

2026-12-16 저녁 새 기준(`ca8c5f62`)에서 다시 확인했습니다(10절). 판정은 그대로이고, 바뀐 `button_audit` 측정(보이는 부분만 잼) 때문에 팔레트 훑기 검사 하나를 목록 viewport 안에 다 보이는 행만 재도록 고쳤습니다(10.2절). 완료 조건의 검증 명령은 모두 새 기준에서 종료 0입니다(10.3절).

## 2. 표면 표

훑기는 모두 `button_audit`(fix-desktop-13 도구)로 합니다. 이번 묶음에서 버튼이 아닌 누름 대상을 같은 규칙으로 재려고 도구에 세 함수를 더했습니다(새 helper가 아니라 같은 모듈의 일반화, `buttons`는 `controls(.., &[Role::Button])`).

- `controls(output, area, roles)`: 고른 접근성 역할(ComboBox·CheckBox 등)의 노드를 `buttons`와 같은 방식으로 잼.
- `targets(output, rects)`: 접근성 노드가 없는 누름 대상(명령 팔레트 cmdk 항목, 탐색기 트리 행)을 rect로 받아 같은 방식으로 잼.
- `content(output, area)`: 영역 안 글 줄·아이콘 raster 목록(한 줄 `items-center` 단언용).

도구 자체는 `button_audit::tests::버튼이_아닌_누름_대상은_고른_역할이나_rect로_재고_버튼_훑기는_그_대상을_세지_않는다`가 단언합니다.

### 2.1 이미 훑은 표면(앞 lane, 이번에 다시 재지 않음)

| 지시 목록 표면 | 근거 |
| --- | --- |
| 터미널 실패·재시작 화면 | empty-states QA 2절 3번, 앱 `terminal_surface` `terminal_실패와_종료_화면은_…`이 `empty_state_findings`(버튼 `findings` 포함)와 Restart 버튼을 잼 |
| 미리보기 도구 줄(pdf·hwp) | buttons QA 11.3·4절, 앱 `tooltips::tests::미리보기_pdf_hwp_도구_줄_버튼은_…` |
| 경로로 열기·충돌 배너·그룹 대화상자 | buttons QA 4절(리뷰 수정 행) |
| 테마 편집기 | buttons QA 4절, `theme_editor::tests::native_theme_editor의_버튼은_…` |

### 2.2 이번에 훑은 표면

| # | 표면 | 진입 경로 | 원본 정렬 규칙 | 검사(잰 수 하한) | 결과 |
| --- | --- | --- | --- | --- | --- |
| 1 | toast 닫기·동작 버튼 | UI `Toasts::show`(앱 `ToastLayers` → 같은 함수) | sonner `[data-button]{display:flex;align-items:center;cursor:pointer}`, `[data-close-button]{… justify-content:center;align-items:center;cursor:pointer}` | `toast::tests::toast_닫기와_액션_버튼은_…`(설명 유무 2경우 × 잰 버튼 2, 동작 hover 손가락, 카드 본문 화살표) | 내용 가운데는 이상 없음. 동작 버튼 커서 결함 → 고침 |
| 2 | 누락 원본 초안 저장 띠 | 실제 App(`main.rs` → `NativeApplication` → 편집기 탭 분기 → `file_loading::show_missing_draft`) | `editor-pane.tsx` 383-393 | 실제 App 띠 검사(버튼 1, 아이콘 1, 글 1, 초안 1) | 결함 → 고침(4절) |
| 3 | 설정 combobox 트리거(언어, 글꼴·선택 picker) | UI 설정 전체 section 장면(`button_sweep_scene`) | `language-picker.tsx`·`font-picker.tsx`·`option-picker.tsx`: `Button outline sm` + `justify-between` + `ChevronDown size-4` → 테두리 1 + `px-2.5` 10 = 11 | `설정의_combobox_트리거는_…`(트리거 하한 4, 글 왼쪽 11·chevron 가운데 오른쪽 19·세로 가운데·높이 32) | 언어 트리거 1px 결함 → 고침. Picker(`settings-code-view.rs`)는 이상 없음 |
| 4 | VSIX 가져오기 대화상자 본문 | UI 설정 Plugins → Import VSIX(`open_vsix`) | `vsix-import-dialog.tsx` 128-171: 후보 `li flex items-center gap-2 px-2 py-1.5`, 저장 `Button xs`, 문법 가져오기 `outline xs`, 닫기 `outline` | `vsix_대화상자_본문의_버튼은_…`(대화상자 안 버튼 하한 3, 후보 행 2 × 체크박스·두 줄 글 = 행 가운데) | 버튼은 이상 없음. 후보 행 체크박스 −7 결함 → 고침 |
| 5 | 명령 팔레트 항목 | UI `Palette::show`(파일·명령 모드) | `command.tsx` 107-118 `CommandItem flex items-center gap-2 px-2 py-1.5`, svg `text-muted-foreground` | `팔레트_항목은_원본_command_item_items_center처럼_…`(모드마다 목록 viewport 안에 다 보이는 행만 재고 잰 행 하한 2, 명령 모드는 단축키가 있는 잰 행 하한 1, 두 줄 파일 행은 아이콘 = 두 줄 묶음 가운데. 10절: 기준 변경 뒤 바꾼 점) | 이상 없음 |
| 6 | 상태 표시줄 항목 | 실제 App(프로젝트 1개, 상태 표시줄 그리기) | `status-bar.tsx` 97 `flex h-6 items-center border-t`, 항목 `flex items-center gap-1` | 실제 App `실제_app_상태_표시줄_항목은_…`(버튼 하한 4, 아이콘 하한 2, 모든 글·아이콘·버튼 가운데 = 위끝 + 1 + 11.5) | 이상 없음 |
| 7 | git 패널 머리 아이콘·커밋 버튼·구역 머리·변경 행 | UI 새 하네스 `git_scm::show`(합성 `GitStatus`, 지연 아이콘 채움) | `git-panel.tsx` 496 `flex h-8 items-center border-b px-2`, `IconButton size-5`, `commit-box.tsx` Button, `git-section-header.tsx` 98 `flex h-6 items-center`(왼쪽 정렬), `status-row-item.tsx` 66(왼쪽 정렬) | `git_패널_머리_아이콘과_커밋_버튼과_구역_행_버튼은_…`(머리 버튼 하한 3, 잰 버튼 하한 4, 커밋 버튼 잼, 머리 내용 = 머리 가운데) | 이상 없음 |
| 8 | git 저장소 만들기 버튼 | 같은 하네스, 상태 오류 | `git-panel-container.tsx` 247-253 `Button outline sm` | `git_저장소가_아닐_때_저장소_만들기_버튼은_…` | 이상 없음 |
| 9 | 탐색기 도구 줄·트리 행 | UI `Explorer::show_with_icons` | `explorer-panel.tsx` 203 `flex h-8 items-center justify-between border-b px-2`, `file-tree-toolbar.tsx` 20 `flex items-center gap-0.5`, 버튼 `size-6`, `file-tree-row.tsx` 62 `flex items-center gap-1` | `탐색기_도구_줄_버튼과_트리_행은_…`(도구 버튼 4개 24×24·간격 2·오른쪽 8·머리 가운데, 잰 행 하한 3) | 이상 없음 |
| 10 | 닫기 확인 대화상자 | UI `close_dialog::show_titles`(제목 1·2개 × 넓음·좁음) | `alert-dialog.tsx` footer, Button | `닫기_확인_대화상자의_버튼은_…`(경우마다 잰 버튼 하한 3) | 이상 없음 |
| 11 | 삭제 확인 대화상자 | UI `delete_dialog::Confirmation::show`(넓음·좁음) | 같음 | `삭제_확인_대화상자의_버튼은_…`(하한 2) | 이상 없음 |
| 12 | 검색 패널 머리 버튼 위치 | UI 검색 패널 하네스(지연 아이콘 채움) | `search-panel.tsx` 143-205 `flex items-start gap-1`, 두 머리 `IconButton`의 `containerClassName='mt-0.5'` | `검색_패널_머리_버튼은_…`(b17-search-header) | 원본과 같음(refuted, 3.2절) |
| 13 | problems 패널 머리(심각도 필터 4·닫기) | 앱 `Views::paint_panel`(`show_panel` 하네스) | `problems-panel.tsx` 61-73 `flex items-center px-2 py-1.5 border-b`, 필터 `px-1.5 py-0.5 text-xs`(20), 닫기 `size-5` | 앱 `problems_머리의_심각도_필터와_닫기_버튼은_…`(버튼 하한 5, 머리 내용 = 6 + 10) | 제목 −1 결함 → 고침 |

훑기 예외(원본 근거):

| 표면 | 뺀 단언 | 근거 |
| --- | --- | --- |
| combobox 트리거 | 가로 가운데 | `justify-between`: 글 왼쪽·chevron 오른쪽을 inset 11로 따로 단언 |
| 팔레트 항목, 탐색기 행 | 가로 가운데, 아이콘 색 = 글자색 | cmdk 항목은 `justify-start`이고 svg가 `text-muted-foreground`(`command.tsx` 112), 탐색기 행은 파일 종류 아이콘 색 |
| 팔레트 두 줄 파일 행 | 한 줄 단언(아이콘과 각 줄의 세로 중심) | 원본은 `flex-col` 묶음이 아이콘과 `items-center` → 아이콘 = 두 줄 묶음 가운데로 대신 단언 |
| git 구역 머리·변경 행 | 가로 가운데 | `git-section-header.tsx` 98·`status-row-item.tsx` 66 모두 `justify-start` |
| problems 필터 | 아이콘 색 = 글자색 | `problem-severity-filter.tsx` 28 `PROBLEM_SEVERITY_COLOR_CLASS` |

### 2.3 남은 표면

3.3절 표. 지시 목록에 있던 표면은 모두 2.1·2.2절에서 닫았고, 남은 것은 원본 `rg`로 더 찾은 화면입니다.

## 3. 원본 근거와 판정 상세

### 3.1 b17-toast-action-cursor

`node_modules/sonner/dist/index.mjs`(메인 작업 트리, `grep -o`로 규칙 내용 확인): `[data-sonner-toast][data-styled=true] [data-button]{border-radius:4px;padding-left:8px;padding-right:8px;height:24px;font-size:12px;…;font-weight:500;cursor:pointer;…;display:flex;align-items:center;…}`, `[data-close-button]{…;justify-content:center;align-items:center;…;border-radius:50%;cursor:pointer;…}`. cursor를 주는 규칙은 이 둘과 `[data-disabled=true]{cursor:not-allowed}`뿐이라 카드 본문은 화살표입니다. `app-toaster.tsx`는 `richColors closeButton`만 주고 버튼 스타일을 바꾸지 않습니다. 닫기 손가락(원 안)은 fix-desktop-12가 이미 고쳤고 이번 검사에서 동작 버튼만 화살표였습니다.

### 3.2 b17-search-header(refuted)

buttons QA 7절 후보는 "원본 `items-start`라 위끝"이라 적었지만, 원본 머리의 두 `IconButton`(바꾸기 토글 `search-panel.tsx` 144-152, 검색 편집기 열기 199-205)은 모두 `containerClassName='mt-0.5'`입니다. `IconButton`은 이 클래스를 버튼을 감싼 `span`(flex 자식)에 주므로(`icon-button.tsx` 31-33) 버튼 위끝 = 입력 열 위끝 + 2입니다. native `BUTTON_OFFSET`(2)과 같습니다. 입력 안 토글(`size-6`, 입력 상자 30 안 `items-center`)은 입력 상자 가운데이고 native도 같습니다. 검사가 두 사실을 단언하고 처음부터 통과했습니다. buttons QA 5절 예외(머리 버튼 ↔ 입력 안 토글 중심이 다름)는 원본도 같은 배치라 유지됩니다(원본 차이는 1px: 2 + 12 = 14 대 30/2 = 15).

### 3.3 남은 표면(b17-sweep-rest partial)

원본 `rg -l "<Button|<button|IconButton" src --glob "*.tsx"`(85개 파일)에서 이번과 앞 lane이 훑은 화면을 뺀 나머지입니다. 하네스를 새로 만들어야 하는 화면이 많아 이번 묶음에서 다 하지 못했습니다.

| 화면 | 원본 | native | 남긴 이유 |
| --- | --- | --- | --- |
| git stash 목록·커밋 상세·파일 이력 | `stash-list.tsx`, `commit-detail-panel.tsx`, `file-history-panel.tsx` | `UI/git-scm.rs`(stash 구역), `git-commit-detail.rs`, `git-history.rs` | stash 행은 이번 하네스에 stash 데이터가 없어 안 그려짐, 상세·이력은 하네스 없음. 갱신(2026-12-22): 훑음(`2026-12-22-native-lane-fix-desktop-20-git-panels.md` 3절) |
| git 태그 만들기 대화상자 | `create-tag-dialog.tsx` | `UI/git-graph.rs` `tag_dialog`(`ui_dialog`) | 같은 `ui_dialog` footer(ui_dialog 훑기가 덮는 함수)지만 화면 하네스 없음. 갱신(2026-12-22): 훑음. 입력 두 줄의 높이가 결함이라 고침(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| 새 스니펫 파일 대화상자 | `new-snippet-file-dialog.tsx` | `UI/snippet-editor.rs` | 스니펫 편집기 훑기(`--test snippet-editor`)는 목록·머리만 잼. 갱신(2026-12-22): 훑음. 언어 이름이 없고 고르기 버튼이 폭 전체를 차지하던 결함을 고침(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| 플러그인 관리자·설치 버튼 | `plugin-manager.tsx`, `plugin-install-button.tsx`, `plugin-list-body.tsx` | 설정 Plugins section | 설정 전체 section 훑기가 Plugins section 버튼을 이미 잼(buttons QA 4절). 별도 관리자 화면은 native에 대응 화면이 있는지 확인하지 못함. 갱신(2026-12-22): 원본도 설정 Plugins section에서만 관리자를 띄우므로 이 section이 대응 화면의 전부임. 목록 행과 빈 안내 상자의 결함을 고침(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3.1절) |
| 상태 오류 띠 | `status-error-banner.tsx`(밑줄 `<button>`) | 미확인 | 대응 native 화면 확인 못 함. 갱신(2026-12-22): 대응 화면은 `APP/status-error-banner.rs`이고 훑은 결과 결함 없음(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3.2절) |
| 미리보기 presentation·spreadsheet 도구 줄 | `presentation-preview.tsx`, `spreadsheet-preview.tsx` | `APP/preview_presentation*`, `preview_spreadsheet_surface.rs` | 앱 하네스 확인 못 함. 갱신(2026-12-22): 실제 App으로 훑음. 발표 안내 띠, 시트 잘림 안내, 시트 탭 모서리의 결함을 고침(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| outline 행 | `outline-symbol-row.tsx` | `UI/symbol-outline.rs` | 빈 상태만 잼(empty-states). 갱신(2026-12-22): 심볼이 있는 상태로 훑은 결과 결함 없음(`2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 3절) |
| rail 프로젝트 아이콘·그룹 머리·추가 메뉴 | `sortable-project-icon.tsx`, `sortable-project-group-header.tsx`, `sidebar-add-project-menu.tsx` | `UI/project-rail.rs` | 두 slot shell 훑기(buttons QA 4절)가 rail 버튼을 잼. 그룹 머리·추가 메뉴는 다른 lane(fix-desktop-16, 메뉴) 파일과 겹쳐 손대지 않음. 갱신(2026-12-22): 훑음. 그룹 머리 안과 추가 메뉴는 결함 없음, rail의 간격·가로 가운데·구분선·더하기 그림의 결함을 고침(`2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md` 3.2절) |
| git 변경 행 hover 동작 아이콘, 구역 머리 hover 동작 | `status-row-item.tsx` 78-90, `git-section-header.tsx` 103-111 | `UI/git-scm.rs` | 이번 하네스는 hover 없이 그려 동작 아이콘이 없음. 갱신(2026-12-22): hover 상태로 훑음(`2026-12-22-native-lane-fix-desktop-20-git-panels.md` 3절) |
| 편집기 탭 줄(탭 안 아이콘·이름·닫기) | 탭 줄 원본(이번에 원본 정렬 규칙을 확인하지 않음) | `UI/shell.rs` | 2026-12-16 저녁 재확인에서 추가(10.4절). fix-desktop-16이 같은 파일의 slot 머리 끌기를 고치는 중이라 손대지 않음. 갱신(2026-12-22): 훑음. 탭 안의 배치는 결함 없음, 제목 글자 크기와 더하기 버튼의 결함을 고침(`2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md` 3.1절) |

## 4. 실패 검사 → 통과 기록

고치기 전 통과 수(제품 코드 변경 전, 이 worktree 상태 그대로):

- UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`: 38개 결과 줄 합계 1142 passed, 0 failed(lib 560).
- 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette file_loading preview terminal search problems outline toast status_bar theme missing_draft explorer string_audit --test-threads=2 --skip <휴지통 3개>`: 541 passed, 0 failed, 873 filtered out(81.08초).

새 검사를 먼저 쓰고 실행한 결과(제품 코드를 되돌리지 않음):

| 검사 | 수정 전 결과 | 수정 뒤 |
| --- | --- | --- |
| `toast_닫기와_액션_버튼은_…` | `description false: action [[913.9 735.0] - [959.0 759.0]] hover shows Default, expected the [data-button] cursor:pointer`, 설명 있는 경우 같음(훑기·카드 본문 단언은 통과) | 통과 |
| `설정의_combobox_트리거는_…` | `Select a language: text left 273 instead of 272 in [[261.0 423.4] - [1243.0 455.4]]`, `chevron center x 1223 instead of 1224` | 통과 |
| `vsix_대화상자_본문의_버튼은_…` | 첫 실행은 대화상자를 `Role::Dialog` 노드로 찾았는데 노드에 bounds가 없어 `one vsix dialog: []`(검사 설계). 대화상자 틀(`modal_background` 채움)로 찾게 바꾼 뒤: `row [[409.0 3914.0] - [871.0 3960.0]]: checkbox center Some(3930.0) is off the items-center row center`(두 행 모두 −7) → 첫 수정(행 높이 고정) 뒤 `row … 3912 - 3960`, 체크박스 −1(종류 줄이 `ui.horizontal` 최소 높이 18) → 종류 줄 높이 16·이름 줄 16으로 고친 뒤 통과 | 통과(`settings_view` 66 통과) |
| 실제 App 누락 초안 띠 | `no bg-status-error/15 band; texts Some(([[297.0 66.5] - [659.4 81.5]], TextFormat { font_id: FontId { size: 13.0, … } …` | 통과 |
| 실제 App 누락 초안 막대(기대 바로잡음) | `… starting at the top of its padding box, py-2 above the draft: RectShape { rect: [[990.0 92.0] - [1000.0 205.7]] … } [[297.0 92.0] - [409.5 3092.0]]`(막대 위끝 = 글 위끝, 원본은 8 위) | 통과 |
| `problems_머리의_심각도_필터와_닫기_버튼은_…` | 첫 실행: 제목 `Text [[8.0 8.0] - [58.7 22.0]]`(가운데 15) 대 버튼·숫자·아이콘 16. 같은 실행의 나머지 실패는 검사 설계(기준선을 구분선 35에서 잡음, 원본 색인 심각도 아이콘)라 원본 수치(6 + 20/2)와 색 예외로 바로잡음 → 머리 줄만 고정했을 때 필터 묶음이 7-27로 1px 내려감 → 필터 묶음도 고정한 뒤 | 4.1절 |
| `탐색기_도구_줄_버튼과_트리_행은_…` | 첫 실행 `Refresh gap -50 instead of 2` 등: 검사가 접근성 노드 순서로 간격을 쟀음(검사 설계). x 순으로 정렬한 뒤 처음부터 통과 | 통과 |
| `팔레트_항목은_…` | 첫 실행: 두 줄 파일 행의 아이콘과 각 줄을 한 줄로 보고 `+8 apart`·`-10 apart`(검사 설계, 원본은 `flex-col` 묶음과 `items-center`). 아이콘 = 두 줄 묶음 가운데 단언으로 바꾼 뒤 처음부터 통과 | 통과 |
| git 패널 두 검사, 상태 표시줄, 닫기·삭제 확인, 검색 머리, 도구 단위 검사 | 처음부터 통과(git 패널 첫 실행의 실패는 왼쪽 정렬 행·구역 머리의 가로 가운데 단언이라 원본 근거로 뺌) | 통과 |

### 4.1 problems 머리

- 첫 실행(위 표): 제목만 −1(가운데 15).
- 머리 줄을 높이 20 칸으로 고정한 첫 수정 뒤: 제목은 16이 됐으나 필터 묶음(안쪽 `ui.horizontal`)이 `[[66.7 7.0] - [101.5 27.0]]`처럼 1px 내려감(`button Error … is off the header line 16`, 아이콘·숫자·닫기 아이콘도 17). 같은 egui 가로 layout 원인.
- 필터 묶음도 높이 20 칸으로 고정한 뒤: 통과. 앱 `problems` 필터 33 passed(기존 problems 검사 32 + 새 1).

### 4.2 누락 초안 좁은 폭

`file_loading::tests::누락_초안_띠는_좁은_폭에서도_글이_저장_버튼과_겹치지_않고_…`(넓음 900·좁음 260)는 `show_missing_draft`를 쓴 뒤, 글이 가로 layout에서 줄바꿈 없이 넘쳐 좁은 폭에서 버튼과 겹칠 수 있음을 코드로 보고 글에 `truncate`를 준 다음에 썼습니다. 그래서 이 검사의 수정 전 실패는 기록이 없습니다(제품 코드를 되돌리지 않는 규칙). 통과로 띠 높이 36·버튼 오른쪽 12·글 오른쪽 ≤ 버튼 왼쪽 − 8을 두 폭에서 확인합니다.

## 5. 원본과 다르게 둔 점

- 누락 초안 띠의 글은 좁은 폭에서 줄바꿈하지 않고 `…`로 줄입니다(원본 `span flex-1`은 줄바꿈해 띠가 높아짐). egui 가로 layout에서는 버튼 폭을 알기 전에 글 높이를 정할 수 없어, 띠 높이 36과 버튼 오른쪽 끝을 지키고 글이 버튼과 겹치지 않는 쪽을 택했습니다. en 문구("The original file was deleted. Only this unsaved draft is left.", 12px 약 334px)는 편집기 영역이 약 500px보다 좁으면 줄어듭니다. 같은 구조인 충돌 배너(`UI/conflict_banner.rs`)는 줄이지도 않아 좁은 폭에서 넘칩니다(이번 범위 밖, 7절).

## 6. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| dirty 초안이 있는 파일을 Finder에서 지운 뒤 그 탭 열기 | 붉은 옅은 띠 왼쪽에 경고 아이콘과 작은 글, 띠 오른쪽 끝에 Save Draft As, 아래 초안이 12px 고정폭 글로 띠 아래 8px·왼쪽 12px에서 시작 | `editor-pane.tsx` 383-393 |
| 동작 버튼이 있는 toast(예: 원격 충돌 Pull Remote) 위에 포인터 | 동작 버튼 위에서 손가락, 카드 본문에서는 화살표 | sonner `[data-button]` |
| 설정 → Language 언어 선택 트리거와 Editor 글꼴 트리거를 위아래로 보기 | 두 트리거의 글자 시작과 chevron 위치가 같음 | `language-picker.tsx`, `font-picker.tsx` |
| 설정 → Plugins → Import VSIX에서 테마가 둘 이상인 vsix 고르기 | 각 후보 행의 체크박스가 이름·종류 두 줄의 세로 가운데 | `vsix-import-dialog.tsx` 128-158 |
| problems 패널 열기 | "Problems" 제목과 심각도 필터·닫기 버튼이 같은 높이 | `problems-panel.tsx` 61-73 |
| 사이드바 검색 머리 | 바꾸기 토글과 검색 편집기 버튼이 입력 상자 위끝보다 2px 아래(이번에 바꾸지 않음, 원본과 같음 확인용) | `search-panel.tsx` 143-205 |

## 7. 후보와 테스트 부채

| 항목 | 내용 | 남긴 이유 / 필요해지는 때 |
| --- | --- | --- |
| problems 머리 구분선 | 선이 y 35(원본 `border-b` 32-33), 목록·빈 안내가 2.5px 아래에서 시작(`Frame` 뒤 `item_spacing.y`) | 버튼 안 정렬이 아니라 패널 머리 높이. 기존 빈 안내 검사가 이 선을 본문 위끝으로 쓰므로 선과 본문을 함께 옮겨야 함. empty-states 묶음이나 problems 화면을 고칠 때 |
| toast 동작·제목 글 굵기 | sonner `[data-button]`·`[data-title]`은 `font-weight:500`, native는 regular | 정렬이 아닌 글꼴 차이. toast 화면을 다시 고칠 때 |
| 3.3절 남은 표면 | 위 표 | 하네스를 만들 때 각 화면 훑기를 더함 |
| 누락 초안 좁은 폭 줄바꿈 | 5절(원본은 줄바꿈, native는 `…`) | 좁은 pane 실기에서 잘린 문구가 문제로 보일 때. 글을 먼저 재는 2단계 배치가 필요 |
| 충돌 배너 좁은 폭 | `UI/conflict_banner.rs`도 같은 가로 layout이라 좁은 폭에서 글이 버튼 쪽으로 넘칠 수 있음(코드 확인, 검사 없음) | 충돌 배너를 다시 고칠 때 좁은 폭 검사를 먼저 씀 |

## 8. 검증 명령과 결과

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-17`, manifest는 각 crate의 `Cargo.toml`. `<휴지통 3개>`는 04 문서 2절의 앱 휴지통 검사 3개 `--skip`.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 고치기 전 | 38개 결과 줄 합계 1142 passed, 0 failed(lib 560) |
| 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette file_loading preview terminal search problems outline toast status_bar theme missing_draft explorer string_audit --test-threads=2 --skip <휴지통 3개>` | 고치기 전 | 541 passed, 0 failed, 873 filtered out |
| UI 같은 전체 검사 | 고친 뒤 | 38개 결과 줄 합계 1153 passed, 0 failed(lib 571 = 560 + 새 11: 도구 1, toast 1, 설정 2, 검색 1, 탐색기 1, 팔레트 1, git 2, 닫기·삭제 확인 2; 나머지 바이너리 수 같음) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고친 뒤 | 종료 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0(`cargo fmt`가 이 lane이 고친 파일만 다시 맞춤) |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 종료 0 |
| 앱 `cargo check --quiet --all-targets` | 고친 뒤 | 종료 0 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 고친 뒤 | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo test --quiet --lib -- <고치기 전과 같은 필터> 실제_원본이_지워진_초안_보기 실제_app_상태_표시줄_항목은 --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 545 passed, 0 failed, 873 filtered out(101.99초) = 541 + 새 4(누락 초안 띠 실제 App, 상태 표시줄 실제 App, problems 머리, 누락 초안 좁은 폭). 바로잡은 막대 검사와 기존 `file_loading`·`missing_draft`·`problems`·`toast`·`settings`·`string_audit` 포함 |
| UI `cargo test --quiet --features native-host,inspection --lib -- toast` | toast 검사의 카드 본문 위치를 상수 없는 `card.center()`로 바꾼 뒤 | 35 passed, 0 failed. 같은 뒤 UI clippy·fmt --check 다시 종료 0 |

실행하지 않은 것: UI `snippet_`(bun으로 worktree에 없는 `node_modules`를 읽음)·`설치된_monaco` 검사(이 lane 변경과 무관, 메인 병합 게이트), 필터 없는 앱 전체 검사(메인 병합 게이트), remote-web wasm check(원격 삭제로 `native/taide-remote-web`이 없음). GUI·실기는 하지 않았습니다(6절).

## 9. 범위 밖 수정과 사유

- `UI/settings-code-view.rs`: `COMBO_INSET_X`·`COMBO_ICON_GAP`을 `pub(crate)`로(언어 트리거가 같은 값을 쓰도록). 값 변경 없음.
- `APP/application-missing-draft-scrollbar-tests.rs`(fix-desktop-12가 만든 실제 App 검사): 초안 띠 검사가 같은 fixture를 쓰도록 fixture를 `open_missing_draft`로 뽑고, 막대 검사의 기대값 "막대 위끝 = 초안 글 위끝"을 원본 `pre`의 `py-2`(`editor-pane.tsx` 391)대로 "글 위끝 − 8"로, "글 오른쪽 ≤ 막대 왼쪽"을 `px-3`대로 "≤ 막대 왼쪽 − 12"로 바로잡음. 앞 기대값은 여백 없는 native 배치를 그대로 옮긴 값이었습니다.
- `APP/domains/shell.rs`: 새 실제 App 검사 파일 `application-status-bar-layout-tests.rs` 선언 한 줄(04 문서 1.8절, 영역 파일 끝 검사 모듈 목록). fix-desktop-16이 같은 파일의 메뉴·slot 부분을 고치므로 목록 한 줄 충돌만 날 수 있습니다.
- `UI/close-dialog.rs`·`UI/delete-dialog.rs`: 검사 모듈 선언만.
- `UI/git-scm.rs`: 검사 모듈 선언만(새 `git-scm-tests.rs`).
- `UI/explorer-tests.rs`(fix-desktop-16이 `explorer.rs` 메뉴를 고침): 파일 끝에 검사 1개 추가만.
- 들여쓰기 변화: `APP/problems.rs`(머리 줄·필터 묶음)와 `UI/settings-sections-view.rs`(VSIX 후보 행·`candidate_detail`)는 `ui.horizontal`을 `allocate_ui_with_layout`으로 바꾸면서 rustfmt가 안쪽 블록을 다시 들여써 diff가 큽니다(`git diff -w --stat`: `problems.rs` 25줄, `settings-sections-view.rs` 32줄 변경, 두 파일 합 42줄 추가·15줄 삭제). `settings-sections-view.rs`에서 바꾼 곳은 Plugins의 VSIX 부분뿐이고 AI 구역(ai-providers lane)은 건드리지 않았습니다.

## 10. 기준 변경 뒤 다시 확인 (2026-12-16 저녁, 새 기준 `ca8c5f62`)

메인이 이 worktree를 `ca8c5f62`(ai-providers·fix-desktop-18 병합 뒤) 위로 올렸고 미커밋 변경은 그대로 다시 적용됐습니다. 다시 시작한 작업자가 diff(21개 파일)와 새 파일(검사 4, 버그 문서 5, 이 QA)을 읽었고, 넣다 만 편집·임시 출력(`eprintln`·`dbg!`·`#[ignore]`·`#[allow]`)은 없었습니다. 정지 전 지시가 말한 centered-states 묶음의 미커밋 변경은 실제로는 없었습니다: `file-loading.rs`·`domains/editor.rs`·`problems.rs`의 변경은 모두 이 묶음의 누락 초안 띠(`show_missing_draft`)와 problems 머리 줄이고, centered-states QA 초안도 없습니다.

### 10.1 합친 `button_audit` 확인

메인이 합친 `button-audit.rs`(fix-desktop-18의 `collect` = 도형 rect ∩ clip, `content_block`의 `Role::ScrollBar`, `nodes`와 이 lane의 `controls`·`targets`·`content`, `controls`가 `nodes(output, roles)`로 모음)를 먼저 확인했습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --quiet --features native-host,inspection --lib -- button_audit error_boundary` | 13 passed, 0 failed(fix-desktop-18의 12 + 이 lane 도구 검사 1) |

### 10.2 측정 변경으로 실패한 검사와 처리

UI 전체 검사(`-- --skip snippet_ --skip 설치된_monaco`)를 새 기준에서 돌리자 이 lane 검사 하나가 실패했습니다.

- 실패: `command_palette::tests::팔레트_항목은_원본_command_item_items_center처럼_…`, 명령 모드 `view.toggleSidebar: content [[257.0 562.0] - [743.0 568.0]] is -7 off the vertical center of [[249.0 556.0] - [751.0 588.0]]`와 같은 행의 `on one line are +1 apart` 두 건. 행(556-588)이 목록 viewport 아래 끝(568)에 걸려 일부만 보이는 행입니다. 옛 측정은 잘리지 않은 글 rect를 재서 통과했고, 새 측정은 보이는 부분(위 6px)만 재므로 가운데가 어긋나 보입니다. 제품 결함이 아닙니다: 원본 `CommandList`도 `max-h-[300px] overflow-y-auto`(`command.tsx` 68)라 아래 끝에 걸린 행은 잘려 보입니다.
- 처리(그 화면 전용 단언): 이 검사는 이제 `Inspection::list`(목록 `ScrollArea` viewport) 안에 다 들어오는 행만 `button_audit::targets`로 잽니다. 완전히 가려진 행은 새 측정이 이미 버리므로(보이는 부분이 비면 `collect`가 버림) 일부만 보이는 행도 같은 기준으로 뺀 것입니다. 단언은 줄이지 않고 더했습니다: 잰 행 하한 2는 그대로 두고, 이름이 말하는 단축키 정렬을 실제로 재도록 명령 모드에서 "단축키가 있는 행을 1개 이상 잼"을 새로 단언합니다(`PALETTE_SWEEP_MIN_SHORTCUT_ROWS`). 이 lane의 다른 훑기 검사(toast·설정 combobox·VSIX·탐색기·git 2·닫기/삭제 확인·검색 머리·도구 검사, 앱 쪽 4건)는 새 측정에서 바꾸지 않고 통과했습니다(10.3).
- 수정 뒤 `cargo test … --lib -- 팔레트_항목은`: 1 passed.

### 10.3 새 기준의 통과 수

| 명령 | 결과 | 옛 기준(8절)과의 차이 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`(팔레트 검사 고치기 전) | 38개 결과 줄 합계 1163 passed, 1 failed(lib 581 passed·1 failed, 위 10.2) | lib가 571 → 582(+11), 나머지 37개 바이너리 수 같음. +11은 새 기준에 더해진 UI lib 검사 수와 같음(`git diff 27328e5e ca8c5f62`의 `#[test]` 추가: `button-audit-tests.rs` 1, `error-boundary-tests.rs` 4, `settings-sections-data-tests.rs` 2, `settings-sections-view-tests.rs` 4) |
| UI `cargo test --quiet --features native-host,inspection --lib -- --skip snippet_ --skip 설치된_monaco`(팔레트 검사 고친 뒤) | 582 passed, 0 failed, 3 filtered out(4.91초). 바꾼 것은 lib 검사 파일 하나라 나머지 37개 바이너리는 위 실행의 582 passed를 그대로 씀 → UI 전체 1164 passed, 0 failed | 옛 기준 1153 + 새 기준 검사 11 |
| UI `cargo test --quiet --features native-host,inspection --lib -- button_audit error_boundary` | 13 passed(10.1) | — |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0(10.1, 팔레트 검사 수정 뒤에는 아래 clippy가 같은 대상을 다시 검사) | — |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 종료 0 | — |
| UI `cargo fmt -- --check` | 종료 0 | — |
| 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette file_loading preview terminal search problems outline toast status_bar theme missing_draft explorer string_audit 실제_원본이_지워진_초안_보기 실제_app_상태_표시줄_항목은 --test-threads=2 --skip <휴지통 3개>` | 548 passed, 0 failed, 877 filtered out(114.34초). 시간 초과·흔들림 없음 | 545 → 548(+3), filtered 873 → 877(+4). 새 기준에 더해진 앱 lib 검사 7개 가운데 필터에 걸리는 것이 3개(`domains::settings::settings_sections_tests` 2, `domains::git::commit_tests` 1), 걸리지 않는 것이 4개(`application::ai_completion_tests` 2, `ai_edit_tests` 1, `editor_ai_completion` 1). 이 lane의 앱 검사 4건(누락 초안 띠·좁은 폭, 상태 표시줄, problems 머리)과 바로잡은 막대 검사, `string_audit` 포함 |
| 앱 `cargo check --quiet --all-targets` | 종료 0 | — |
| 앱 `cargo check --quiet --all-targets --features inspection` | 종료 0 | — |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 종료 0 | — |
| 앱 `cargo fmt -- --check` | 종료 0 | — |

경고 출력은 모두 `native/vendor`(egui-input `f32::EPSILON`, wry-preview deprecated·`unused_unsafe`, eframe `package.homepage`)이고 이 lane 파일의 경고는 없습니다. 실행하지 않은 것은 8절과 같습니다(UI `snippet_`·`설치된_monaco`, 필터 없는 앱 전체 검사, 원격 삭제로 remote-web wasm check 해당 없음, GUI·실기).

### 10.4 남은 표면 추가

지시가 예로 든 버튼이 아닌 누름 대상 가운데 편집기 탭 줄(탭 안 파일 아이콘·이름·닫기 버튼)은 이 묶음의 2절 표에도 3.3절 표에도 없었습니다. 탭 줄은 `UI/shell.rs`에 있고 같은 시간에 fix-desktop-16이 그 파일의 slot 머리 끌기를 고치므로 이번에 훑기 검사를 더하지 않았습니다. 3.3절 표에 한 줄로 더했습니다.

## 11. 리뷰 반영 (2026-12-16)

이 묶음 파일에 닿은 비차단 리뷰 항목의 처리입니다. 자세한 근거와 실행 결과는 `2026-12-16-native-lane-fix-desktop-17-centered-states.md` 9.3·9.4절입니다. 판정 표(1절)는 바뀌지 않습니다.

- 누락 초안 보기(b17-missing-draft-band): `APP/file-loading.rs` `show_missing_draft`가 호출자 ui 의 `item_spacing.y`를 바꾸지 않게 본문을 `ui.scope`로 감쌌고, `pub(crate)` 함수의 `///` 주석을 지웠습니다. 새 검사 `file_loading::tests::누락_초안_보기는_호출한_ui의_항목_간격을_바꾸지_않는다`(수정 뒤에 써서 수정 전 실패 기록 없음).
- VSIX 후보 행(b17-sweep-rest 2.2절 4번): 검사 `vsix_대화상자_본문의_버튼은_…`이 이제 failure 행(흐린 테두리, 비활성 체크박스, 오른쪽 실패 사유 글)까지 세 행을 잽니다. 처음부터 통과. 7절에 이 덮개 부채를 따로 적지 않은 것은 이번에 닫았기 때문입니다.
- 검사 모듈 선언 자리(`APP/domains/editor.rs`·`shell.rs`): 리뷰 반박. rustfmt `reorder_modules`가 이름 순으로 정렬해 목록 끝에 둘 수 없습니다(centered-states QA 9.3).
