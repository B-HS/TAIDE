# fix-desktop-26 foundation: 화면이 함께 쓰는 그리기 토대

> 작성일: 2026-12-22 · lane `fix-desktop-26` 1/2 · 기준 커밋 `aae96cd8`
> 원본: `old-taide`(v0.3.0). 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-26/{shots,compare}`(저장소 밖).

## 1. 다음 lane이 쓰는 것

같은 일을 하는 함수를 새로 만들지 않습니다.

| 하는 일 | 이름과 서명 | 쓰는 예 |
| --- | --- | --- |
| 줄 높이가 있는 글을 직접 그리기 | `line_text::paint(painter, position, galley, fallback_color)` | `painter.galley(pos, galley, color)`를 `line_text::paint(painter, pos, galley, color)`로 바꿈. `position`은 첫 CSS 줄 상자의 왼쪽 위 |
| 줄 높이가 있는 글을 Label처럼 놓기 | `line_text::Label::new(text)`와 `.wrap()` `.truncate()` `.extend()` `.halign(..)` `.selectable(..)` `.sense(..)` `.show_tooltip_when_elided(..)` `.name(..)` | `ui.add(egui::Label::new(rich).truncate())`를 `ui.add(line_text::Label::new(rich).truncate())`로 바꿈. `ui.label(rich)`는 `ui.add(line_text::Label::new(rich))` |
| egui가 스스로 그리는 자리에 넘길 갤리 | `line_text::centered(galley) -> Arc<Galley>` | 여러 줄 `TextEdit`의 layouter 끝에서 `line_text::centered(ui.fonts_mut(\|fonts\| fonts.layout_job(job)))`, `egui::Button`의 글 |
| 한 줄 입력의 글과 안내 글 | `line_text::InputLine { font, line_height, color, align }`의 `.text(ui, String)`(layouter)과 `.placeholder(ui, &str, color, max_width)`(`hint_text`) | `ui_dialog::input`이 쓰는 예. 커서 높이도 글꼴 높이가 됨 |
| 대화상자의 한 줄 입력 | `ui_dialog::input(..)` | 그대로. 안내 글 색과 글 위치가 원본과 맞음 |
| 안내 글 색 | `Tokens::placeholder()` | 원본 `<input>`·`<textarea>`에 `placeholder:` class가 없으면 이 값(글자색의 50%). `CommandInput`처럼 `placeholder:text-muted-foreground`이면 `tokens.muted_foreground` |
| 비활성 버튼의 뒤 배경 | `ui_button::Spec::backdrop(color)` | 배경을 painter로 직접 칠한 화면만 줌(3절) |
| 버튼이 아닌 것의 `opacity-50` | `ui_tokens::BoxOpacity { opacity, backdrop }`의 `.fill(fill)`과 `.content(content, fill)`, 모르면 `ui_tokens::backdrop(ui, tokens)` | 채움이 있는 상자 위의 글·아이콘·테두리. 채움이 없으면 `enabled_color`와 같음 |
| 키보드 초점 테두리(원본에 초점 모양이 없는 button·tabIndex 행) | `ui_focus::paint_outline(ui, &response, rect, radius, color)` | `color`는 `app.focusBorder`. 키보드 초점이 아니면 아무것도 그리지 않으므로 조건 없이 부름. 초점 때 hover 바탕을 칠하던 코드는 지움 |
| 초점이 키보드로 왔는지 | `ui_focus::is_visible(ui, &response)` | `focus-visible:` class가 있는 자리 |
| Lucide 아이콘 | `lucide_icons::paint(painter, rect, Lucide::X, color)`, `lucide_icons::image(..)` | 이번에 더한 것: `Check` `ChevronDown` `ChevronsDownUp` `CircleCheck` `CircleX` `Columns2` `FilePlus` `FolderPlus` `Info` `Keyboard` `LoaderCircle` `Minus` `RefreshCw` |
| 메뉴가 열려 있는지 | `ui_menu::is_open(context)` | 원본의 modal 메뉴처럼 뒤쪽 반응을 끌 때 |
| 검사: 글이 줄 상자 가운데인지 | `button_audit::line_box_findings(output, area)`, `line_text::content_area(&text_shape)` | `button_audit`의 다른 검사는 줄 상자끼리 비교하므로 글이 위로 붙은 것을 찾지 못함 |

`centered`·`paint`·`Label`은 갤리의 줄 자리와 크기, 커서 자리, 선택 영역을 바꾸지 않고 글자만 옮깁니다. 이미 옮긴 갤리를 다시 넣으면 그대로 돌려주므로 겹쳐 불러도 두 번 내려가지 않습니다. `TextShape`의 `pos + galley.rect`는 계속 CSS 줄 상자입니다. `InputLine::text`의 갤리는 `TextEdit`에만 넘깁니다.

줄 높이를 주지만 아직 이 도우미로 그리지 않는 파일: `UI/` `shell` `symbol-outline` `search-panel` `git-scm` `explorer` `keybinding-editor` `settings-view` `settings-code-view` `settings-sections-view` `snippet-editor` `editor-ai-edit` `editor-documentation` `editor-problems` `editor-markup` `editor-markup-aligned` `editor-markup-preview`, `APP/` `problems` `file-loading` `zen` `file-drop` `terminal_surface` `preview_presentation_surface` `preview_spreadsheet_surface` `editor-documentation-code`. 편집기 본문은 `editor-geometry.rs`의 `half_leading`이 이미 내려 그리므로 쓰지 않습니다.

## 2. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| a26-text-weight | fixed | `UI/presentation.rs` `visuals` | UI `모든_내장_테마와_가져온_테마의_글자는_원본_antialiased처럼_덮인_만큼만_칠한다`, 앱 `실제_app의_모든_창_style은_글자를_원본처럼_덮인_만큼만_칠한다` |
| a26-line-box | fixed | `UI/line-text.rs`(새 파일), `ui-button` `ui-dialog` `ui-menu` `ui-command-list` `command-palette` `toast` `tooltips` `error-boundary`, `APP/status-error-banner.rs` | `line_text::tests` 6개, 부품마다 줄 상자 가운데 검사, 앱 `시스템_ui_글꼴의_한글은_line_text로_그리면_원본_css처럼_라틴_글자와_같은_baseline에_놓인다` |
| a26-disabled-composite | fixed | `UI/ui-button.rs`, `UI/ui-tokens.rs` | `비활성_버튼은_원본_opacity_50처럼_버튼_한_장을_뒤_배경과_반씩_섞은_색으로_글자와_테두리를_그린다`, `box_opacity는_상자를_먼저_합성한_뒤_배경과_섞은_색을_돌려준다` |
| a26-pointer-opened-focus | fixed(닫기 X는 refuted, 5절) | `UI/ui-focus.rs` `install`, `APP/application.rs` 시작 1줄 | `마우스로_연_대화상자는_첫_단추에_초점만_주고_테두리를_그리지_않으며_tab부터_그린다`, `키보드로_연_대화상자는_첫_단추에_초점_테두리를_그린다`, `ui_focus::tests` 2개, 앱 `실제_app은_시작부터_누름과_키를_따라가_마우스_뒤에_준_초점에는_테두리를_그리지_않는다` |
| a26-focus-ring-helper | fixed | `UI/ui-focus.rs` `paint_outline`, `APP/status-editor.rs`, `UI/system-usage-view.rs`, `APP/problems.rs` `icon_count_button` | 앱 `글꼴_단추와_사용량_단추는_원본처럼_키보드_초점에만_app_focus_border_테두리를_그리고_hover_바탕은_칠하지_않는다`, `problems_상태_버튼은_원본처럼_키보드_초점에만_app_focus_border_테두리를_그린다` |
| a26-placeholder-color | fixed | `UI/ui-tokens.rs` `placeholder`, `UI/ui-dialog.rs` `input` | `placeholder는_원본_preflight처럼_입력_글자색의_절반이다`, `대화상자_입력의_안내_글은_원본_placeholder처럼_글자색의_절반이고_입력_글과_함께_줄_상자_가운데다` |
| a26-lucide-additions | fixed | `UI/lucide-icons.rs`, `resources/icons/` SVG 5개, `THIRD_PARTY_LICENSES.md`, `UI/ui-dialog.rs` `paint_close` | `화면이_함께_쓰는_아이콘은_원본_lucide_react의_도형을_그대로_담는다`, `닫기_x는_원본_lucide_x_icon을_16px로_그린다` |
| seen-1 메뉴 뒤에서 열리는 툴팁 | fixed | `UI/tooltips.rs`, `UI/ui-menu.rs` `is_open` | `열린_메뉴_뒤의_trigger는_원본_modal_menu처럼_tooltip을_열지_않고_메뉴가_닫히면_다시_연다` |
| seen-2 우클릭 메뉴의 위치 | fixed | `UI/ui-menu.rs` `context_popup` | `우클릭_메뉴는_원본_side_offset_2처럼_포인터_오른쪽_2px에서_시작하고_오른쪽이_좁으면_왼쪽_2px에_열며_아래가_좁으면_위로_민다` |
| seen-3 대화상자 입력의 커서 높이 | fixed | `UI/line-text.rs` `InputLine` | `한_줄_입력의_글과_안내_글은_같은_줄_상자_가운데이고_커서는_빈칸에서도_글꼴_높이만_차지한다` |

실제 앱 경로: `main.rs` → `NativeApplication::new`(`apply_visuals`, `ui_focus::install`) → 각 화면이 부르는 공용 부품. 4절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 3. 원본 근거와 정한 규칙

- **글자 농도**: `global.css`의 `-webkit-font-smoothing: antialiased`. 테마의 `visuals` 한 곳에서 정하므로 시작, 테마 바꾸기, 테마 미리보기, 보조 창(같은 egui context)이 모두 같은 값을 받습니다. `font_hinting`은 켠 채입니다.
- **줄 상자**: 줄 상자의 위에서 `(줄 높이 - 글꼴 높이) / 2 + ascent`가 baseline이고 화면 화소로 반올림합니다. ascent와 descent를 정수로 반올림하지 않습니다. 근거는 원본 캡처 JSON의 글 상자 높이가 크기 10~18에서 모두 크기의 1.18배(12px 14.1, 13px 15.3)인 것입니다. 처음에 ascent·descent를 반올림해 계산했더니 14px 글이 원본보다 1px 아래였습니다.
- **한글의 baseline**: epaint는 대체 글꼴의 글자를 줄 baseline이 아니라 그 글꼴 높이의 가운데에 놓습니다. 시스템 글꼴에서 한글이 배율 1의 10·12·14px, 배율 2의 12·13·14·18px에서 라틴 글자보다 물리 화소 1개 위였습니다. `centered`가 대체 글꼴의 글자를 줄 baseline으로 옮깁니다. 이 도우미로 그리지 않는 글에는 어긋남이 남습니다.
- **비활성 버튼**: 채움은 반투명으로, 그 위의 글·아이콘·테두리는 '버튼을 합성한 색과 뒤 배경의 반반'인 불투명한 색으로 칠합니다. 채움이 투명한 ghost는 글자색을 반투명으로 칠하면 같은 결과라 뒤 배경이 필요 없습니다.
    - 뒤 배경을 정하는 순서: `Spec::backdrop` → 둘러싼 egui `Frame`의 채움(`ui.stack().bg_color()`) → `app.background`. 대화상자와 팝오버는 `Frame`이라 저절로 맞습니다. 사이드바처럼 배경을 painter로 칠한 화면은 `app.background`로 계산되므로 `backdrop`을 주어야 정확합니다(커밋 버튼은 `fix-desktop-30`).
- **다음 묶음 shell-1과의 약속**: `ui_button`은 부모가 비활성이고 `ui.opacity() <= disabled_alpha`일 때만 '부모의 흐림이 곱해져 있다'고 봅니다. 그래서 셸을 `ui.disable(); ui.set_opacity(1.0);`로 막으면 활성 버튼은 흐려지지 않고 스스로 비활성인 버튼은 0.5로 흐려집니다. `ui-button.rs`는 더 고치지 않아도 됩니다.
- **초점**: 원인은 `ui_focus::update`를 부르는 화면이 없던 동안의 누름을 놓친 것이었습니다. `install`이 창마다 매 pass 시작에 입력을 기록합니다.
- **기본 초점 테두리의 모양**: WebKit의 기본 고리 모양은 확인하지 못했습니다. 메인 지시대로 `app.focusBorder`, 1px, 안쪽입니다. 안쪽인 이유는 스크롤 목록이 바깥쪽을 자르기 때문입니다.
- **안내 글 색**: Tailwind `preflight.css` 296-300의 `color-mix(currentcolor 50%, transparent)`. `command.tsx` 55만 `placeholder:text-muted-foreground`이고 팔레트 입력은 이미 그 값이라 바꾸지 않았습니다.
- **우클릭 메뉴**: `@radix-ui/react-context-menu` `index.mjs` 135의 `side: right, sideOffset: 2, align: start`. git 그래프·브랜치 행, 터미널, 편집기 메뉴는 `context_popup`을 쓰지 않아 그대로입니다.
- **툴팁**: Radix 메뉴는 modal이라 열린 동안 뒤쪽이 pointer event를 받지 않습니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 rows와 ink입니다. 칸은 'rows, ink'입니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 삭제 확인 제목 18/28 (`59`, 469,390,548,428) | rows=[[404,419]], 367.1 | rows=[[400,414]], 409.4 | rows=[[404,418]], 354 |
| 삭제 확인 설명 14/20 (`59`, 469,430,530,455) | rows=[[435,446]], 164.8 | rows=[[434,445]], 210.9 | rows=[[435,446]], 166.8 |
| 삭제 확인 취소 (`59`, 822,474,854,500) | rows=[[478,491]], 77.5 | rows=[[476,489]], 106.3 | rows=[[478,491]], 78.4 |
| 삭제 확인 삭제 (`59`, 886,474,920,500) | rows=[[479,491]], 86.1 | rows=[[476,489]], 113.3 | rows=[[479,491]], 87.3 |
| 태그 제목 18/18 (`17`, 469,350,560,382) | rows=[[360,377]], 402.1 | rows=[[361,378]], 485 | rows=[[360,377]], 402.8 |
| 태그 설명 14/20 (`17`, 469,384,640,405) | rows=[[389,400]], 557.9 | rows=[[388,399]], 734.9 | rows=[[389,400]], 578.5 |
| 태그 취소 (`17`, 783,516,812,546) | rows=[[516,529]], 86.4 | rows=[[516,527]], 108.3 | rows=[[516,529]], 87.2 |
| 태그 만들기, 비활성 (`17`, 848,520,918,540) | rows=[[520,529]], 154.8 | rows=[[520,527]], 155 | rows=[[520,529]], 156.5 |
| 태그 이름 안내 글 (`17`, 475,432,535,454) | rows=[[432,442]], 150.6 | rows=[[432,447]], 145.2 | rows=[[432,446]], 103 |
| 팔레트 머리글 12/16 (`45`, 455,408,480,432) | rows=[[415,426]], 74.9 | rows=[[413,424]], 96.7 | rows=[[415,426]], 74 |
| 팔레트 항목 이름 14/20 (`45`, 481,438,536,459) | rows=[[444,455]], 166.9 | rows=[[443,454]], 204.8 | rows=[[444,455]], 166.8 |
| 팔레트 항목 둘째 줄 12/16 (`45`, 481,459,500,478) | rows=[[466,473]], 39.5 | rows=[[465,472]], 51.6 | rows=[[466,473]], 40.9 |
| 팔레트 입력 (`45`, 480,372,503,396) | rows=[[375,391]], 94.2 | rows=[[374,393]], 115.3 | rows=[[374,393]], 99.1 |
| 툴팁 12/16 (`63`, 92,72,118,96) | rows=[[79,90]], 63.1 | rows=[[77,88]], 77.6 | rows=[[79,90]], 60 |
| 메뉴 잘라내기 (`56`, 143,530,196,558) | rows=[[536,550]], 139 | rows=[[538,551]], 198 | rows=[[537,550]], 150 |
| 커밋 버튼 글 (`08`, 150,172,200,200) | rows=[[172,176],[186,198]], 279.4 | rows=[[179,191]], 110.3 | rows=[[181,193]], 84.1 |

- 삭제 확인의 '취소' 둘레에 있던 초점 테두리가 없어졌습니다. `59`를 배율 2로도 찍어 제목·설명·버튼의 글이 상자 가운데인 것을 보았습니다.
- 태그 이름 칸과 팔레트 입력의 행이 원본보다 긴 것은 커서입니다. 커서를 뺀 글자만(481,372,500,396) 재면 원본과 고친 뒤 native 모두 [378,389], ink는 62.2와 61.1입니다.
- 메뉴 `56`은 메뉴 전체가 1px 아래라 글도 1px 아래입니다. 구분선에서 글까지의 거리는 원본과 같습니다. 원본 script의 `MouseEvent`는 좌표를 정수로 버리고(131.55 → 131) native 드라이버는 소수 좌표를 쓴 차이로 봅니다. 왼쪽 테두리는 원본 133, 고치기 전 132, 고친 뒤 134이고 `62`는 29, 28, 30입니다. 둘 다 원본 포인터를 버림한 값 + 2와 맞습니다.
- `08`의 커밋 버튼은 버튼이 원본보다 5px 위(git-12)라 행이 다릅니다. 버튼 안에서 글의 자리와 비활성 글자색은 비교 그림에서 원본과 같아 보입니다.
- `01`의 버튼 줄은 버튼 안의 글과 아이콘이 원본과 맞고, 줄 전체가 2px 아래입니다(`shell.rs`, `fix-desktop-27`).

## 5. 원본과 다르게 둔 점, 결함이 아닌 것

- **닫기 X의 초점 고리(메인의 '64 닫기 단추')는 결함이 아니라고 판정해 그대로 두었습니다.** 원본 `dialog.tsx` 82의 X는 `focus-visible:`가 아니라 `focus:ring-2 focus:ring-ring focus:ring-offset-2`입니다. 창이 활성이면 마우스로 열어도 첫 초점인 X에 고리가 보입니다. 원본 캡처 `64`에 고리가 없는 것은 찍을 때 창이 활성이 아니었기 때문으로 봅니다. 같은 script 묶음의 `60-explorer-rename`에도 `autoFocus`인 입력의 `focus:border-app-focus-border` 색과 `onFocus`의 전체 선택이 없습니다. 활성 창에서 원본을 직접 보지는 못했습니다. 메인이 다르게 정하면 `UI/ui-dialog.rs` `paint_close`의 `response.has_focus()`를 `crate::ui_focus::is_visible(ui, response)`로 바꾸면 됩니다. 고정한 검사는 `닫기_x가_첫_초점이면_원본_focus_ring_2처럼_마우스로_열어도_고리를_그린다`입니다.
- `CommandInput` 입력 글은 `ui_command_list::field`가 `TextEdit`를 돌려주는 서명이라 `InputLine`을 쓰지 않습니다. 배율 1은 원본과 같고, 계산으로는 배율 2에서 0.5pt 낮습니다.
- egui 커서는 글꼴 높이보다 위아래로 1.5px씩 깁니다(vendor `cursor_rect`).
- 이미 흐려지는 중인 대화상자 안의 비활성 버튼은 불투명한 글자색에 대화상자의 투명도가 다시 곱해져 전환 200ms 동안 CSS와 조금 다릅니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| `대화상자는_바깥_클릭과_x로_닫히고_ime_조합중_escape는_무시한다` | X가 선분 2개 | X가 lucide 그림, 같은 색 | `dialog.tsx` 83 `XIcon` |
| `ui-menu-tests.rs` `is_anchored_at`(검사 2개가 씀) | 메뉴 왼쪽 위 = 누른 자리 | 누른 자리 + (2, 0) | `react-context-menu` `index.mjs` 135 |

글자 위치를 단언하던 다른 검사는 줄 상자를 재므로 바뀌지 않았습니다.

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 글자 농도(UI), 비활성 버튼 색, 닫기 X, toast, 툴팁 줄 상자, 명령 목록, 팔레트 항목, 상태바 단추 2개, 한글 baseline(굵기 3종과 배율 2종에서 24건), 메뉴 뒤 툴팁, 우클릭 메뉴 위치. `button_audit`의 글 상자를 잠시 실제 글자 상자로 바꿔 돌렸을 때 이 묶음의 부품과 다른 화면의 기존 검사도 함께 실패했습니다(버튼 글 1~2px 위). 다른 화면은 이 묶음에서 고치지 않으므로 그 변경 대신 `line_box_findings`를 따로 두었습니다.
- 실패를 확인하지 못한 검사: 대화상자의 제목·설명과 마우스 초점 검사는 고치기 전에 돌렸지만 실행 출력이 잘려 결과를 보지 못했습니다. 고치기 전 상태의 근거는 캡처 `59`(제목 4px 위, 취소의 테두리)입니다. `ui_focus`·`BoxOpacity`·`InputLine`·lucide 도형·실제 앱 2개·버튼 줄 상자 검사는 새 함수와 함께 써서 실패 기록이 없습니다.
- 작업 중 만든 결함: `ui_menu::is_open`이 `context.data` 안에서 `viewport_id()`를 불러 잠금이 겹쳤고 앱 검사 3개가 'Deadlock?'으로 실패했습니다. id를 먼저 구하도록 고친 뒤 같은 필터가 통과했습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-26`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1,269개 통과(lib 659), 실패 0 |
| UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 lib `dialog menu toast tooltip palette button presentation theme status_ problems focus error_boundary widget_foundation 시스템_ui_글꼴 string_audit system_usage welcome layout snippet settings keybinding` `--test-threads=2` | 329개 통과 |
| 앱 lib `menu rail tab_ explorer git_ branch terminal_ tooltip dialog status_ focus` `--test-threads=2` | 334개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), UI `snippet_` 검사(worktree에 `node_modules` 없음), `taide-remote-web` wasm check(crate가 지워짐).

## 9. 다른 묶음에 넘기는 것

- `fix-desktop-26` common: `status-editor.rs`의 -/+와 `lsp-status.rs`의 직접 그린 선을 `Lucide::Minus`·`Plus`·`CircleCheck`·`CircleX`로(shell-30, missed-shell-1). toast의 굵기(shell-11), `project-group-dialog`·`project-display-dialog`의 이름 글.
- `fix-desktop-27`: `01-welcome`의 제목·설명·버튼 줄 세로 자리(버튼 위 417 대 419). `shell.rs`의 `has_focus()` 5곳(rail 등)은 마우스 초점에도 테두리를 그림.
- `fix-desktop-28`·`30`: 안내 글 색을 `Tokens::placeholder()`로 바꿀 자리는 `snippet-editor` `keybinding-editor` `theme-editor` `theme-color-picker` `settings-code-view` `settings-sections-view`, `search-panel` `explorer` `git-scm`.
- `fix-desktop-30`: 커밋 버튼에 `Spec::backdrop`, git 그래프·브랜치 행의 우클릭 메뉴에 `CONTEXT_SIDE_OFFSET`.

## 10. 사용자 실기

- [ ] 어두운 테마에서 글자 굵기가 원본과 같아 보이는지(사이드바, 탭, 대화상자)
- [ ] 마우스로 파일 삭제를 열면 '취소'에 테두리가 없고 Tab을 누르면 보이는지
- [ ] 원본에서 상태바의 CPU를 눌러 창을 열었을 때 닫기 X에 파란 고리가 보이는지(5절의 판정 확인)
- [ ] rail 아이콘을 우클릭하고 포인터를 그대로 두었을 때 툴팁이 메뉴를 가리지 않는지

## 11. 테스트 부채

- 창이 비활성일 때의 초점 고리: 원본 WebKit은 비활성 창에서 `:focus`를 끄고 native는 그대로 그립니다. 비활성 창의 모양이 지적되면 확인합니다.
- 줄마다 줄 높이나 글꼴이 다른 갤리: `centered`는 줄마다 가장 큰 글자를 기준으로 옮깁니다. 섞인 글을 쓰는 마크다운 미리보기에 적용할 때 검사를 더합니다.
- `centered`의 비용: 글을 그릴 때마다 갤리를 복사합니다. 긴 문서에 적용하는 lane이 프레임 시간을 잽니다.
