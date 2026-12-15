# QA: lane fix-desktop-13 buttons 묶음 (user-8, user-14, b13-button-audit)

> 작성일: 2026-12-15 · worktree `TAIDE-lanes/fix-desktop-13`(브랜치 `lane/fix-desktop-13`) · 버그 문서 `docs/bug/2026-12-15-native-button-content-alignment.md`

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| user-8 | fixed | `native/taide-native-ui/src/ui-button.rs` `show` | UI `welcome_버튼_세_개는_배율_1과_2와_비활성에서도_원본_button_default처럼_36px_상자_세로_가운데에_16px_아이콘과_글자를_여백_12_간격_8로_그린다`(workbench), UI `ui_button::tests::show와_고정_id_버튼은_부모_layout과_배율과_무관하게_원본_items_center_justify_center처럼_아이콘과_글자를_상자_가운데에_둔다`, 실제 App `application::welcome_layout_tests::실제_app_welcome_버튼_세_개는_원본_button_items_center처럼_아이콘과_글자를_36px_상자_세로_가운데에_글자색으로_그린다` |
| user-14 | fixed | `native/taide-native-app/resources/snippets/folder-open.svg`·`plus.svg`·`trash-2.svg`, `resources/toasts/success.svg`, `resources/problems/palette.svg` | UI `icons::tests::아이콘_raster는_모두_흰색이라_버튼이_준_글자색_tint가_원본_current_color처럼_그대로_칠해진다`, `lucide_icons::tests::native_resource의_svg는_모두_흰색_raster라_tint한_색이_원본_current_color처럼_그대로_칠해진다`, `settings_view::sections_view::tests::플러그인_폴더_열기_버튼의_아이콘은_원본_current_color처럼_쉴때와_hover에_글자와_같은_색이다` |
| b13-button-audit | partial | 새 `native/taide-native-ui/src/button-audit.rs`(검사 전용, `cfg(any(test, feature = "inspection"))`), `ui-button.rs`(고정 폭 글자 가운데), `settings-view.rs`(테마 고르기 행), (리뷰 수정) `theme-color-picker.rs`(색 트리거 테두리), `snippet-editor.rs`(파일 행 테두리), `search-panel.rs`(안내·빈·실패 글 줄) | 표면별 훑기 검사 16개(4절, 리뷰 수정에서 8개 추가). 남은 것: 직접 그린 비-shadcn 버튼 화면(toast 닫기·동작, 명령 팔레트, 상태바 항목, git 패널 머리 아이콘), `ui_button` 소비자 3곳(git 커밋·저장소 만들기, 누락 원본 초안, 설정 code view 트리거)의 화면 훑기, 후보(7절) |

## 2. 원본 Button 수치 (`src/shared/ui/button.tsx` 7-35)

| 항목 | 원본 클래스 | 수치 |
| --- | --- | --- |
| 공통 | `inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium whitespace-nowrap` | 내용 가로·세로 가운데, 간격 8, 14px/20 medium, 모서리 6 |
| 아이콘 기본 | `[&_svg:not([class*='size-'])]:size-4` | 16×16 |
| size default | `h-9 px-4 py-2 has-[>svg]:px-3` | 높이 36, 좌우 16(아이콘 있으면 12) |
| size xs | `h-6 gap-1 px-2 text-xs has-[>svg]:px-1.5`, 아이콘 `size-3` | 높이 24, 좌우 8(6), 간격 4, 12px/16, 아이콘 12 |
| size sm | `h-8 gap-1.5 px-3 has-[>svg]:px-2.5` | 높이 32, 좌우 12(10), 간격 6 |
| size lg | `h-10 px-6 has-[>svg]:px-4` | 높이 40 (TAIDE 화면에서 쓰지 않아 native에 없음) |
| size icon·icon-xs·icon-sm·icon-lg | `size-9`·`size-6`(아이콘 `size-3`)·`size-8`·`size-10` | 36·24·32·40 정사각 (native는 icon-xs만) |
| variant | default `bg-primary text-primary-foreground`, destructive `bg-destructive text-white`, outline `border bg-background shadow-xs`, secondary, ghost, link | 색과 테두리만 다름. outline `border`는 Tailwind preflight `box-sizing: border-box`라 상자 안쪽 1px → 같은 크기에서 내용 상자가 2px 작고 가운데는 같음 |
| Welcome 버튼 (`welcome-screen.tsx` 55-67) | `flex flex-wrap items-center gap-2`, Button default(첫째 variant default, 나머지 outline) + 아이콘 + 글자 | 상자 36, 아이콘 16과 글자 줄 20이 상자 세로 가운데, 왼쪽 12(+outline 1), 아이콘-글자 8, 세 버튼 같은 높이 |

## 3. native 버튼 helper 표

| helper | 상자 크기 | 내용 위치 | 원본 대응 | 이번 판정 |
| --- | --- | --- | --- | --- |
| `ui_button::show` (`ui-button.rs`) | `Size` 높이 × (내용 + padding + outline 테두리), `width`면 그 폭 | 수정 전: 부모 layout 정렬(`atom_layout.rs` 341-343)이라 `left_to_right(Min)`·`top_down(Min)`에서 위/왼쪽. 수정 후: grow·strut atom으로 항상 가운데 | shadcn `Button` 전 variant × default·xs·sm·icon-xs | 결함 → 고침 |
| `ui_button::show_with_id` | 같은 계산을 직접 해 `allocate_space` | `rect.center()` 기준 직접 그림 → 이미 가운데 | 고정 id가 필요한 Button(미리보기 도구 줄, git 커밋, Claude diff, 상태 외부 열기) | 이상 없음(검사로 확인) |
| `ui_button::paint_frame` | 호출자가 잡은 rect | 호출자가 내용 배치 | `PopoverTrigger asChild` 트리거(글꼴·옵션·언어 picker) | 언어 트리거 글자 줄 14→16으로 가운데(`settings-view.rs` `text`) |
| `shell.rs` `icon_button`·`close_button`·`tab_action_button` | `Button::new(()).frame(false).small().min_size(16)` 16×16 | 글리프를 `response.rect.center()`에 직접 그림 | `IconButton` `size-4`, slot 닫기 | 이상 없음 |
| settings `tooltip_icon_button` (`settings-sections-view.rs`) | `Button::opt_image_and_text(image).frame(false).small()` = 아이콘 크기 | 상자 = 아이콘이라 가운데 | `IconButton` | 이상 없음 |
| settings `xs_button`·`xs_icon_button`·`outline_xs` | `ui_button::show` | `show`를 따름 | Button outline·ghost xs | `show` 수정으로 함께 닫힘 |
| settings-view 테마 고르기 행 선택 칸 | 행(50) 안쪽 `(12, 8)` 칸 | 두 줄을 칸 위끝부터 14px 줄로 | `theme-picker.tsx` 39-54 `border px-3 py-2`, `<button class="flex-1 flex-col text-left">`, `text-xs` | 결함(내용 2px 위) → 고침. 리뷰 수정: 가로 1px·이름 굵기·`gap-2`·복제 위치도 고침(11절) |
| theme-color-picker 트리거 | 글자 + 견본 + `6 × 3`, 테두리 폭 빠짐 | 견본·글자가 테두리 안 6px | `color-picker.tsx` 171 `flex h-6 items-center gap-1.5 rounded-sm border px-1.5` | 리뷰 수정: 결함(1px) → 고침(11절) |
| snippet-editor 파일 행 | `egui::Button` 행 폭 × 30, `button_padding (12, 6)` | 글자가 행 왼쪽 12px | `snippet-file-list.tsx` 26 `w-full truncate rounded-md border px-3 py-1.5 text-left text-xs` | 리뷰 수정: 결함(1px) → 고침(11절) |
| git-scm `icon_button`, search-panel `icon_button`·토글, editor-find-widget `icon_button` | `ui.interact(rect)` 직접 | 아이콘을 `rect.center()`에 그림(deferred) | `IconButton`, Monaco 찾기 위젯 | 가운데 계산은 맞음. 검색 패널은 훑기로 행 정렬만 확인, 찾기 위젯은 fix-desktop-12 담당 |
| keybinding-editor `filter_button`·`text_button`·`icon_button`, snippet-editor `small_button`, theme-editor 머리, conflict_banner, error-boundary, ui-dialog footer | `ui_button::show` | `show`를 따름 | Button 각 variant | `show` 수정으로 함께 닫힘. 대화상자 footer 고정 폭 글자는 왼쪽 → 가운데로 고침 |
| explorer `paste_button`, editor-documentation `signature_button`, editor-context-menu·markup·ai-edit의 `egui::Button` | 화면별 | 화면별 | 화면별 | 이번 묶음에서 훑지 못함(7절 후보) |

## 4. 훑기 검사(`button_audit`)와 표면

`button_audit::buttons(output, area)`가 접근성 트리에서 `Role::Button` 노드를 모으고, 그린 글자(줄 상자)와 texture 아이콘(이미지 rect·lucide mesh)을 중심이 들어가는 가장 작은 버튼에 붙입니다. `findings`는 (1) 내용 묶음 세로 중심 = 상자 세로 중심(허용 0.5), (2) 가로 중심(원본이 왼쪽 정렬인 버튼은 호출자가 뺌), (3) 한 줄 위 아이콘·글자의 세로 중심이 같음, (4) 아이콘 색 = 옆 글자 색(비활성 투명도 포함, 허용 채널 2), (5) 가로로 붙은 이웃 버튼(간격 12 이하)의 세로 중심이 같고 높이가 같음(중심과 높이가 같으면 위끝도 같음)을 봅니다. 검사 자체의 판정은 `button_audit::tests` 3건(가운데·위 붙음·다른 색 아이콘·다른 높이 이웃·중첩 버튼 귀속)이 단언합니다.

| 표면 | 검사 | 버튼 수(내용 잰 수) | 결과 |
| --- | --- | --- | --- |
| Welcome 프로젝트 0개(비활성 둘)·Welcome 탭 × 배율 1·2 | workbench `welcome_버튼_세_개는_…` | 경우마다 3(3) | 수정 전 실패 → 통과 |
| 두 slot shell(rail, 탭과 탭 닫기, slot 헤더) × 배율 1·2 | workbench `두_slot_shell의_rail_탭_slot_헤더_버튼은_…` | 16(11) | 통과(예외 표 5절) |
| 설정 전체 section(macOS, 사용자 테마 1, 플러그인 1) | `settings_view::sections_view::tests::설정_모든_section의_버튼은_…` | 48(39), 리뷰 수정에서 잰 수 하한 39 단언 추가 | 테마 행 실패 → 고친 뒤 통과 |
| 설정 Plugins 폴더 열기 쉴 때·hover | `플러그인_폴더_열기_버튼의_아이콘은_…` | 1 | 통과(raster 색은 아래 raster 검사가 맡음) |
| 공용 알림 default·small·좁은 창, 대화상자, 오른쪽 drawer | `ui_dialog::tests::알림_대화상자_drawer의_버튼은_…` | 단언 하한 3 | 고정 폭 footer 글자 왼쪽 실패(6건) → 고친 뒤 통과 |
| 프로젝트 표시 대화상자 | `project_display_dialog::tests::표시_대화상자의_버튼은_…` | 단언 하한 1 → 리뷰 수정: 잰 수 하한 2(footer) | 통과 |
| 검색 패널 도구 줄(사이드바) | `search_panel::tests::검색_패널_도구_줄_버튼은_…` | 7(0, 아이콘이 deferred) → 리뷰 수정: 하네스가 `Deferred::fill`로 아이콘을 채워 7(7), 잰 수 하한 7 단언 | 통과, 예외 1(5절) |
| 키 바인딩 편집기 | `keybinding_editor::tests::keybinding_편집기의_버튼은_…` | 단언 하한 1 | 통과 |
| `ui_button` 단위(4 variant × 4 size × show·고정 id × 부모 layout 3 × 배율 2) | `ui_button::tests::show와_고정_id_버튼은_…` | 192 경우 | `show` 실패 → 통과 |
| 실제 App Welcome(프로젝트 0개) | `실제_app_welcome_버튼_세_개는_…` | 3 | 통과(UI 수정 뒤 작성) |
| (리뷰 수정) 테마 편집기 머리와 색 트리거 16개 | `theme_editor::tests::native_theme_editor의_버튼은_…` | 머리 2(2) 단언, 트리거는 견본·글자 inset 7 단언 | 트리거 실패 16건 → 고친 뒤 통과 |
| (리뷰 수정) 스니펫 편집기(목록·머리·추가·삭제) | `--test snippet-editor` `스니펫_편집기의_버튼은_…` | 7(7), 하한 3 | 파일 행 inset 실패 → 고친 뒤 통과 |
| (리뷰 수정) 경로 열기 대화상자 | `open_path_dialog::tests::경로_열기_대화상자의_버튼은_…` | 취소·열기 잰 것 단언 | 처음부터 통과 |
| (리뷰 수정) 그룹 만들기 대화상자·그룹 삭제 확인 | `project_group_dialog::tests::그룹_dialog와_삭제_확인의_버튼은_…` | 경우마다 footer 2개 잰 것 단언 | 처음부터 통과 |
| (리뷰 수정) 충돌 배너 3종 | `conflict_banner::tests::충돌_배너의_선택지_버튼은_…`(새 lib 검사, 통합 검사 `tests/conflict_banner.rs`는 `inspection` feature가 없어 lib에 둠) | 선택지 수 = 잰 수 | 처음부터 통과 |
| (리뷰 수정) 앱 미리보기 pdf·hwp 도구 줄 | 앱 `tooltips::tests::미리보기_pdf_hwp_도구_줄_버튼은_…` | 하한 pdf 4·hwp 2 | 처음부터 통과 |
| (리뷰 수정) 앱 Claude diff 수락·거절 막대(쉼·처리 중) | 앱 `git_claude_diff::tests::claude_diff_막대의_…` | 2(2) | 처음부터 통과 |
| (리뷰 수정) 검색 안내·결과 없음·실패 본문 | `search_panel::tests::검색_안내와_결과_없음과_실패_글은_…`(빈 상태 측정) | 사이드바 3·편집기 2 상태 | 실패 → 고친 뒤 통과 |

## 5. 훑기 예외(원본 근거)

| 표면 | 버튼 | 뺀 단언 | 근거 |
| --- | --- | --- | --- |
| 설정 | 목차 13항목 | 가로 가운데 | 원본 목차 `text-left px-3` 전체폭 행(`docs/bug/2026-12-13-native-settings-sidebar-alignment.md`) |
| 설정 | 테마 고르기 행 선택 칸 | 가로 가운데 | `theme-picker.tsx` 49 `flex-col text-left` |
| 설정 | 테마 행 선택 칸 ↔ 복제 아이콘, 스니펫 관리(sm 32) ↔ 스니펫 폴더(xs 24) | 이웃 높이 같음(중심은 단언 유지) | 원본 크기가 다름: 선택 칸은 두 줄 32, 복제는 `size-6`(`theme-picker.tsx` 62), 스니펫은 `size='sm'`·`size='xs'`(기존 `설정_버튼은_원본_shadcn_outline_xs_sm과_size_3_5_아이콘으로_그린다`) |
| shell | 탭 제목 ↔ 탭 닫기 | 이웃 높이 같음(중심 단언 유지) | 탭 닫기는 `IconButton size-4`(`tab-item.tsx` 67-86), 제목 노드는 다른 크기 |
| 검색 패널 | 머리 Search Editor ↔ 입력 안 토글 | 이웃 세로 중심 | 원본 머리 줄 `flex items-start`(`search-panel.tsx` 143)라 머리 버튼은 위 정렬, 입력 안 토글은 입력 상자 가운데. 원본에서도 중심이 3px 다름 |
| (리뷰 수정) 테마 편집기 | 색 트리거(`Pick color`) | 가로 가운데 → 견본 왼쪽·글자 오른쪽 inset 7 단언으로 대체 | `color-picker.tsx` 171 `flex items-center`(기본 `justify-start`), 견본(채운 사각형)은 측정 도구가 내용으로 잡지 않음 |
| (리뷰 수정) 스니펫 편집기 | 파일 행 | 가로 가운데 → 글자 왼쪽 inset 13 단언으로 대체 | `snippet-file-list.tsx` 26 `text-left` |

## 6. 실패 → 통과 기록

수정 전(제품 코드를 되돌리지 않고 검사를 먼저 써서 실행):

- `welcome_버튼_세_개는_…`: 실패. `NoProjects ppp 1 app.openFolder: text line center y 326.5 instead of 334.5`, `app.openFile … 327.5 instead of 334.5`(outline은 7px), `ProjectTab ppp 2 … content … is -8 off the vertical center` 등 36건.
- `ui_button::tests::show와_고정_id_버튼은_…`: 실패. `left_to_right(Min) wrapped ppp 1 Default Default fixed false: Go: content [[12.0 0.0] - [53.4 20.0]] is -8 off the vertical center of [[0.0 0.0] - [65.4 36.0]]`, `top_down(Min) ppp 1 Default IconXs fixed false: … -6 off the horizontal center`, `top_down(Min) cross_justify … -167.3125 off the horizontal center` 등. `fixed true`(show_with_id)는 실패 없음.
- `icons::tests::아이콘_raster는_모두_흰색이라_…`: 실패. `Trash at 1: 98 non-white pixels`, `Plus at 1: 36`, `FolderOpen at 1: 94`(배율 2에서 338·136·307).
- `lucide_icons::tests::native_resource의_svg는_…`: 실패. `problems/palette.svg: 9`, `snippets/folder-open.svg: 375`, `snippets/plus.svg: 152`, `snippets/trash-2.svg: 394`, `toasts/success.svg: 524` non-white pixels.
- `설정_모든_section의_버튼은_…`(첫 실행): 테마 행 `Sweep: content [[273.0 163.0] - [308.7 193.0]] is -2 off the vertical center of [[273.0 163.0] - [543.0 197.0]]` 외 원본 근거 예외(5절)만.
- `알림_대화상자_drawer의_버튼은_…`(첫 실행): `Keep: content [[282.0 299.0] - [313.8 319.0]] is -32.625 off the horizontal center of [[265.0 291.0] - [396.0 327.0]]` 등 고정 폭 footer 6건.

수정 후: 위 검사 모두 통과(7절 명령).

`플러그인_폴더_열기_버튼의_아이콘은_…`은 SVG 수정 뒤 작성했고, tint 값은 수정 전에도 글자색이었으므로 이 검사만으로는 수정 전 실패가 나지 않습니다. user-14의 수정 전 실패는 raster 검사 두 개가 맡고, 이 검사는 tint = 글자색(쉴 때·hover)을 맡아 둘을 합쳐 칠해진 색 = 글자색을 단언합니다. 실제 App 검사도 UI 수정 뒤 작성해 통과로만 실제 App 경로(`main.rs` → `NativeApplication` → `NativeShell::show` → `welcome` → `ui_button::show`) 도달을 입증합니다.

## 7. 남긴 후보와 테스트 부채

| 후보 | 내용 | 남긴 이유 |
| --- | --- | --- |
| 화면 훑기가 없는 표면(리뷰 수정 뒤) | `ui_button` 소비자: git 커밋·저장소 만들기(`UI/git-scm.rs`, 하네스 없음, 실제 App 검사 파일은 fix-desktop-11 대상), 누락 원본 초안 저장(`APP/domains/editor.rs`), 설정 code view 언어 트리거(`UI/settings-code-view.rs` `paint_frame`, 통합 검사에 inspection feature 없음). 비-shadcn: git 패널 머리 아이콘·스테이징 행, 명령 팔레트, 상태바 항목, toast 닫기(fix-desktop-12)·동작, 탐색기 도구 줄, VSIX 대화상자 본문 | 앞 묶음의 목록 중 터미널 실패(empty-states 묶음), 미리보기 도구 줄·테마 편집기·경로 열기·그룹·충돌 배너·Claude diff(리뷰 수정)는 닫음. 남은 것은 하네스가 없거나 다른 lane 파일이라 이번 수정에서 만들지 않음 |
| 누락 원본 초안 화면 | 원본 `editor-pane.tsx` 383-393: `bg-status-error/15` 띠, `TriangleAlert size-3.5`, 글 `flex-1`(버튼이 띠 오른쪽 끝), `px-3 py-1.5 text-xs`, 아래 `pre px-3 py-2 font-mono text-xs`. native(`APP/domains/editor.rs` 6434-6455)는 띠 배경·아이콘 없이 글과 버튼을 `horizontal`로 붙이고 본문은 egui 기본 monospace | 버튼 안 정렬이 아니라 띠 구성이 다른 화면 차이. 리뷰 수정 범위 밖이라 후보로만 남김. 고칠 때 띠 높이·버튼 오른쪽 끝·아이콘 색을 단언하는 검사를 먼저 씀 |
| 검색 패널 머리 버튼 위치 | native 머리 버튼이 입력 줄 위끝보다 2px 아래(`BUTTON_OFFSET`), 원본은 `items-start`로 위끝 | 버튼 안 내용이 아니라 버튼 위치. 원본 근거 재확인 필요 |
| ~~테마 고르기 행 가로~~ | 리뷰 수정에서 고침(11절) | — |
| 찾기 위젯 버튼, toast 닫기, 설정 small 글자 | — | fix-desktop-12 담당 |
| 설정 Plugins section | 휴지통 버튼 id | fix-desktop-11 담당(이 lane은 폴더 아이콘 원인만 고침, 고친 것은 SVG라 section 코드는 그대로) |
| 선으로 그린 글리프·deferred 아이콘 | 훑기 검사가 내용으로 잡지 못함 | 검사 한계. 해당 helper는 `rect.center()` 기준이라 3절에서 코드로 확인 |
| 탐색기 행·탭·메뉴 항목·상태바 항목의 한 줄 세로 어긋남 | 버튼 역할이 아닌 행은 이번 훑기에 안 잡힘 | 후보로만 남김 |

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 0개로 앱 시작(배율 1 외부 모니터와 Retina 둘 다) | Open Folder·Open File·New Terminal의 아이콘과 글자가 버튼 세로 가운데, 채운 버튼과 테두리 버튼의 글자 높이가 같음, 비활성 둘도 같은 위치 | `welcome-screen.tsx` 55-67, `button.tsx` 8·20 |
| 프로젝트 안 Welcome 탭 | 위와 같음 | 같음 |
| 설정 → Plugins → Open Plugins Folder, Snippets의 폴더 열기·추가·삭제, Appearance의 설정 파일 열기 | 폴더·더하기·휴지통 아이콘이 글자와 같은 밝은 색, hover 때 글자와 같이 바뀜 | lucide `currentColor` |
| 설정 → Appearance 테마 고르기 | 테마 이름·종류 두 줄이 칸 세로 가운데 | `theme-picker.tsx` 39-54 |
| 탭 닫기 확인 등 알림 대화상자(좁은 창 포함) | footer 버튼 글자가 버튼 가로 가운데 | `button.tsx` 8 `justify-center` |
| 저장 성공 toast | success 아이콘이 초록(검정이 아님) | sonner 아이콘 `currentColor` |

## 9. 원본과 다르게 둔 점

- 고정 폭 글자 버튼에서 글자가 상자보다 길면 `…`로 줄입니다(원본은 넘쳐 그림). egui `AtomLayout`에서 고정 폭과 넘침을 함께 둘 방법이 없어 폭 유지를 택했습니다. 현재 문구는 모두 상자 안에 들어갑니다.

## 10. 검증 명령과 결과

공통 인자: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-13`, manifest는 각 crate의 `Cargo.toml`.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette --test-threads=2 --skip <휴지통 3개>` | 고치기 전 | 269 passed, 0 failed (1120 filtered out) |
| UI `cargo test --quiet --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 고치기 전 | 38개 결과 줄 합계 1076 passed, 0 failed (lib 519, workbench 88) |
| UI 같은 명령 | 고친 뒤 | 1090 passed, 0 failed (lib 531 = +12 새 검사, workbench 90 = +2 새 검사, 나머지 바이너리 수 같음) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 고친 뒤 | 종료 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 (처음 실행에서 새 검사 코드의 `int_plus_one`·`chunks_exact_to_as_chunks` 2건을 고친 뒤) |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0 (`cargo fmt`가 이 lane이 쓴 파일만 다시 맞춤) |
| 앱 `cargo check --quiet --all-targets` | 고친 뒤 | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 종료 0 |
| 앱 `cargo test --quiet --lib -- 실제_app_welcome_버튼_세_개는 --test-threads=2` | 고친 뒤 | 1 passed |
| 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 270 passed, 0 failed (고치기 전 269 + 새 실제 App 검사 1) |
| 앱 `cargo test --quiet --lib -- string_audit --test-threads=2` | 고친 뒤 | 2 passed |
| 앱 `cargo test --quiet --lib -- file_loading missing_draft preview_tests error_boundary 실행실패 keybinding conflict theme snippet --test-threads=2` | 고친 뒤 | 52 passed, 0 failed. `ui_button::show`의 다른 소비자(파일 열기 실패·누락 초안·미리보기·오류 경계·터미널 재시작·키 바인딩·충돌 배너·테마·스니펫) 확인용. 이 필터는 고치기 전 수를 따로 재지 않았습니다 |

snippet_(bun으로 worktree에 없는 node_modules를 읽음)과 `설치된_monaco` 검사는 이 lane 변경과 무관하고 실행하지 못했습니다(메인 병합 게이트). remote-web wasm check는 원격 삭제(2026-12-14 결정)로 적용하지 않았습니다.

## 11. 리뷰 수정(2026-12-15)

리뷰의 차단 항목은 없었고, 과대 판정 3건과 비차단 항목을 실제 코드로 확인해 처리했습니다. empty-states 묶음에 해당하는 항목은 그 QA 10절에 적었습니다.

### 11.1 과대 판정 처리

| 리뷰 항목 | 확인 결과 | 처리 |
| --- | --- | --- |
| 기능표 commands-ui-68과 handoff 16의 `complete 유지`가 같은 행에 미완 표면을 나열 | 맞음. 행 상태는 complete인데 본문 '남은 것'이 Button 구성요소가 아닌 화면 훑기 범위까지 적어 상태 열만 보면 과장 | 근거 보강: 화면 훑기 8건을 더하고(11.3), 행 본문을 'Button 구성요소의 complete 근거(192 경우 + 소비 화면 훑기)'와 'b13-button-audit(partial)의 남은 훑기 범위'로 나눠 적음. 훑기가 없는 `ui_button` 소비자 3곳과 비-shadcn 화면은 이 QA 1·7절에 남김 |
| 검색 패널 `…내용이_상자_가운데이고…` 검사가 잰 내용 0개 | 맞음. 하네스가 `navigation_icons::Deferred`로 아이콘 자리만 잡고 채우지 않아 `button_audit`이 아무 내용도 못 잼 | 하네스에 `with_icons`(실제 앱의 `Deferred::fill`과 같은 경로로 glyph·navigation 아이콘을 채움)를 더하고 검사가 잰 수 하한 7(사이드바 도구 줄 전부)을 단언. 이제 7(7) |
| empty-states QA 9절 `file_loading_tests 바로 뒤` | 맞음. 실제 diff는 바로 앞 | 문장을 정정하고, 선언 자체를 04 문서 1.8절대로 `APP/domains/editor.rs` 검사 모듈 목록으로 옮김(empty-states QA 9·10절) |

### 11.2 비차단 항목 처리

| 리뷰 항목 | 처리 | 검사 |
| --- | --- | --- |
| (1) 검색 빈·실패 글 1px 위, 안내 글 줄 14 | 고침(`UI/search-panel.rs` `centered_message`: 원본 `text-xs` 16px 줄, 실제 글 높이로 가운데) | `search_panel::tests::검색_안내와_결과_없음과_실패_글은_…`(수정 전 실패 10건 확인) |
| (2) 테마 고르기 행 글자 1px 왼쪽, `font-medium` 아님 | 고침. 같은 행에서 원본 flex 계산과 다르던 `gap-2`(선택 칸과 동작 묶음 사이)와 복제 버튼 위치(3px 왼쪽)·체크 위치(1px 오른쪽)도 함께 고침(`UI/settings-view.rs`, 새 `family_text`) | `settings_view::sections_view::tests::테마_고르기_행은_…`(수정 전 실패 17건 확인) |
| (3) 파일 적재 중 spinner | 남김(empty-states QA 6절, 동작 위험 판단 그대로) | — |
| (4) git 저장소 아님 글 줄·앱 파일 열기 실패 글꼴 | 남김. git 패널은 UI 하네스가 없고 실제 App 검사 파일(`application-git-base-tests.rs`)은 다른 lane 대상, 앱 파일 열기 실패는 실제 App 진입 검사가 없어 이번 수정에서 실패 검사를 먼저 쓸 수 없었음 | — |
| (5) 좁은 rail 오류 경계 글 넘침 | 넘침 자체는 남김. workbench `assert_fallback`이 넘침을 통째로 건너뛰던 것을 좁힘(아래) | workbench 90 통과 |
| (6) 앱 crate 버튼 표면 훑기 | 8건 추가(11.3) | 11.3 |
| project_display_dialog 검사가 잰 수를 단언하지 않음 | 잰 수 하한 2(footer)를 단언. 설정 전체 훑기에도 잰 수 하한 39를 더함 | 통과 |
| workbench `assert_fallback`이 넘치면 가운데 단언을 건너뜀 | 넘침은 `errorBoundary.sidebar`(rail 56px)에서만 허용하고(다른 영역이 넘치면 실패), 넘칠 때도 세로 가운데와 버튼 훑기는 단언 | workbench 90 통과 |
| 병합 충돌 지점(workbench 새 블록 위치, application.rs 선언) | workbench의 이 lane 블록(Welcome 버튼·두 slot shell 훑기)을 파일 끝으로 옮김. `application.rs` 선언은 `domains/editor.rs`로 옮겨 `application.rs` 변경 없음. 기능표 shell-26·commands-ui-82 행은 fix-desktop-12와 같은 행이라 한 줄 충돌이 남음(둘 다 유지하면 됨) | 앱 lib 필터 510 통과 |
| 새 실제 App 검사가 `inlay_hints_tests` 도우미에 의존 | 그대로 둠. 실제 진입 경로(바이너리 파일 탭을 실제 host 명령으로 여는 fixture)를 주는 도우미가 그것뿐이고 fix-desktop-11은 다음 차수로 미뤄져 지금 같은 파일을 고치지 않음. 병합 순서에서 fix-desktop-11이 시그니처를 바꾸면 이 검사(`file_loading_layout_tests`) 한 개를 함께 맞춰야 함 | — |
| 고정 폭 글자 버튼의 `…` 줄임과 아이콘+글자 고정 폭 경로의 차이 | 그대로 둠(9절). 현재 문구는 모두 상자 안에 들어가고, 고정 폭 + 아이콘 소비자는 없음 | — |
| user-8·user-14 GUI 확인 | 8절 실기 항목 그대로, 메인 병합 뒤 창 캡처 | — |

### 11.3 새 훑기에서 찾은 어긋남

| 화면 | 어긋남 | 원본 | 수정 |
| --- | --- | --- | --- |
| 테마 편집기 색 트리거(토큰 행마다) | 상자 폭에서 1px 테두리 두 개가 빠져 견본이 테두리 안 6px, 글자 오른쪽 여백 6px | `color-picker.tsx` 171 `flex h-6 items-center gap-1.5 rounded-sm border px-1.5`(border-box라 테두리 1 + 여백 6 = 7) | `UI/theme-color-picker.rs` `show`·`trigger_width`에 테두리 폭을 더하고 견본을 테두리 안쪽에서 시작 |
| 스니펫 편집기 파일 행 | 글자가 행 왼쪽 12px | `snippet-file-list.tsx` 26 `border px-3 text-left`(13) | `UI/snippet-editor.rs` 행 `button_padding.x`에 테두리 폭을 더함. 기존 검사 `snippet_목록의_…`의 기대값 `FILE_PADDING` 12는 같은 원인을 그대로 옮긴 값이라 원본 수치 13으로 바로잡음(그 줄만) |

실패 → 통과 기록(제품 코드를 되돌리지 않고 검사를 먼저 써서 실행):

- `native_theme_editor의_버튼은_…`: `border + px-1.5 trigger [[766.7 641.0] - [847.0 665.0]]: swatch Some([[772.7 645.0] - [788.7 661.0]]), text … [[794.7 646.5] - [841.0 659.5]]` 등 16건(첫 실행에서는 색 트리거를 가로 가운데로 단언해 `+11 off the horizontal center` 16건이 났고, 원본이 `justify-start`라 가로 가운데 대신 inset 7을 단언하도록 검사를 고친 뒤 위 16건) → 고친 뒤 통과.
- `스니펫_편집기의_버튼은_…`: `border px-3 text-left file row: Some(([[16.0 113.0] - [239.0 143.0]], [[28.0 120.0] - [74.0 136.0]]))`(첫 실행은 파일 행을 가로 가운데로 단언해 `-76.5 off the horizontal center`, 원본 `text-left`라 inset 13 단언으로 바꿈) → 고친 뒤 `--test snippet-editor` 19 통과.
- `검색_안내와_결과_없음과_실패_글은_…`: `sidebar search.noResults: content [[133.0 281.5] - [187.1 295.5]] is [0.1 -1.0] off the center of [[0.0 99.0] - [320.0 480.0]]`, `text-xs lines of [[67.0 285.5] - [253.5 299.5]] are not 16` 등 10건 → 고친 뒤 통과(`search_panel::tests` 48 통과).
- `테마_고르기_행은_…`: `Builtin Row: name family Proportional is not font-medium`, `Resting Row: select left 273 instead of 274`, `select right 543 instead of 538`, `duplicate left 543 instead of 546` 등 17건 → 고친 뒤 통과(`settings_view::` 60 통과).
- 처음부터 통과한 새 훑기: 경로 열기, 그룹·삭제 확인, 충돌 배너 3종, 앱 미리보기 pdf·hwp 도구 줄, 앱 Claude diff 막대, 검색 도구 줄(아이콘 채운 뒤).

검색 안내의 아이콘-글 간격은 아이콘 mesh가 `round_to_pixels`로 반올림되고 글 위치는 반 픽셀로 남아 7.5로 재어지므로 `button_audit::TOLERANCE`(0.5) 안에서 8을 단언합니다(원본도 브라우저가 반 픽셀 위치를 그릴 때 맞춤).

### 11.4 원본과 다르게 둔 점(추가)

- 없음. 이번 수정의 변경은 모두 원본 수치에 맞춘 것입니다.

### 11.5 사용자 실기 항목(추가)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 사이드바 검색에서 결과 없는 검색어로 Enter, 잘못된 정규식으로 Enter | "No results"·실패 문구가 본문 세로 가운데 | `search-panel.tsx` 256·261 |
| 설정 → Appearance 테마 카드 | 이름이 굵게(medium), 이름·종류가 테두리 안 13px에서 시작, 복제 버튼과 체크가 오른쪽 13px 안쪽 | `theme-picker.tsx` 42-65 |
| 테마 편집기 색 견본 트리거 | 견본과 hex 글자가 테두리 안쪽에 고르게(왼쪽·오른쪽 7px) | `color-picker.tsx` 171 |
| 스니펫 편집기 파일 목록 | 파일 이름이 행 테두리 안 13px에서 시작 | `snippet-file-list.tsx` 26 |

### 11.6 검증 명령과 결과

공통 인자는 10절과 같습니다.

| 명령 | 시점 | 결과 |
| --- | --- | --- |
| 앱 `cargo test --quiet --lib -- welcome shell settings dialog git palette file_loading preview terminal search problems outline toast status_bar theme --test-threads=2 --skip <휴지통 3개>` | 고치기 전(앞 두 묶음 변경 위) | 508 passed, 0 failed (889 filtered out) |
| UI `cargo test --quiet --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 고치기 전 | 38개 결과 줄 합계 1095 passed, 0 failed (lib 536, workbench 90). 리뷰가 재현하지 못했다고 적은 앞 묶음 보고 수를 이 실행으로 다시 확인 |
| UI `cargo test --quiet --features native-host,inspection --test snippet-editor` | 고치기 전 | 18 passed(새 검사 추가 전), 새 검사 넣은 뒤 18 passed 1 failed |
| 같은 명령 | 고친 뒤 | 19 passed, 0 failed |
| UI 전체(위 명령) | 고친 뒤 | 38개 결과 줄 합계 1102 passed, 0 failed (lib 542 = 536 + 새 6: 검색 빈 상태, 테마 고르기 행, 테마 편집기·경로 열기·그룹·충돌 배너 훑기; snippet-editor 바이너리 3 = 2 + 스니펫 편집기 훑기; workbench 90 = 같은 수, 블록을 파일 끝으로 옮기고 `assert_fallback`을 좁힘; 나머지 바이너리 수 같음) |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 고친 뒤 | 종료 0 |
| UI `cargo fmt -- --check` | 고친 뒤 | 종료 0 (`cargo fmt`가 이 lane이 고친 파일 5개만 다시 맞춤) |
| 앱 `cargo check --quiet --all-targets` | 고친 뒤 | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 고친 뒤 | 종료 0 |
| 앱 `cargo fmt -- --check` | 고친 뒤 | 종료 0 (`cargo fmt`가 `domains/editor.rs` 검사 모듈 목록을 이름순으로 맞춤) |
| 앱 `cargo test --quiet --lib -- <고치기 전과 같은 필터> 미리보기_pdf_hwp claude_diff_막대의 --test-threads=2 --skip <휴지통 3개>` | 고친 뒤 | 510 passed, 0 failed (889 filtered out) = 508 + 새 2(미리보기 도구 줄, Claude diff 막대). 옮긴 `file_loading_layout_tests`(이제 `application::domains::editor::file_loading_layout_tests`)도 `file_loading` 필터로 통과 |
| 앱 `cargo test --quiet --lib -- string_audit --test-threads=2` | 고친 뒤 | 2 passed |
