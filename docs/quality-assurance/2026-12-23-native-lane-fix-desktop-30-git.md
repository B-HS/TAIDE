# fix-desktop-30 git: Git 패널·diff·충돌 띠·blame 줄의 화면 차이

> 작성일: 2026-12-23 · lane `fix-desktop-30` 2/2 · 기준 커밋 `edb2c057` + 앞 묶음(sidebar)의 미커밋 변경
> 원본: `old-taide`(v0.3.0), Monaco는 메인 저장소 `node_modules/monaco-editor` 0.56.0. 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-30-git.md`
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-30/{shots,compare}`(저장소 밖). `gb-*`가 고치기 전, `ga-*`가 고친 뒤, `x-*`가 배율 2.

## 1. 다른 lane이 쓰는 것

| 하는 일 | 이름 | 비고 |
| --- | --- | --- |
| `truncate`·`shrink-0`인 한 줄 글 | `git_scm::Line::truncated(ui, text, font, color, available)`, `Line::fixed(..)`, `.width`, `.paint(ui, left, center, color)` | 줄이면 폭이 `available` 전체가 되고(flex와 같음), 줄임표도 들어가지 않으면 글을 자름. `pub(crate)` |
| 팝오버의 여닫는 전환 | `ui_menu::show_popover(popup, ..)` | `show`와 같고 미끄러짐이 없음. `UI/theme-color-picker.rs`가 아직 안 씀 |
| 행들이 함께 쓰는 우클릭 메뉴의 자리 | `ui_menu::place_context(popup)` | `context_popup`이 쓰던 계산을 뺀 것 |
| 첫 항목에 초점을 주는 메뉴 | `ui_menu::content_from_first_item(ui, ..)` | Monaco `autoSelectFirstItem` |
| 버튼을 그리기 전에 폭 알기 | `ui_button::Spec::natural_width(ui)` | 글과 버튼이 폭을 나누는 줄 |
| diff의 편집기와 표시 설정 | `git_diff::editor(ui, &appearance)`, `git_diff::presentation()`, `git_diff::INDENTATION` | Monaco 기본값. 파일 편집기 설정을 따르지 않음 |
| 편집기 여백의 폭 | `EditorDisplayOptions.gutter: GutterOptions` | 기본값은 파일 편집기(3자리, 여백 칸 없음) |

앱 시작에서 `presentation::disable_scroll_fade`를 부르므로 화면마다 `scroll.fade.strength = 0.0`을 둘 필요가 없습니다(3절 seen-4).

## 2. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| git-1 | fixed(메인 결정대로 Monaco 기본값, Claude diff도 같음) | `UI/git-diff.rs`, `UI/font-families.rs`, `APP/editor-fonts.rs`, `APP/domains/git.rs` `paint_surface` | 앱 `실제_app_diff_탭은_파일_편집기_설정과_상관없이_…`, `실제_app_claude_diff는_오른쪽_overview_ruler의_…`(글꼴 크기 단언 추가), `diff_글꼴은_편집기_글꼴_설정과_상관없이_…`, UI `diff의_편집기와_표시_설정은_…` |
| git-2 | fixed | `UI/diff-view.rs` `paint_removed_lines` | UI `tests/diff-view.rs` `inline_삭제_줄의_글자와_문자_배경은_…` |
| git-3 | fixed(태그 입력은 fix-desktop-26이 이미 고침) | `UI/git-scm.rs` `commit_box` | UI `빈_커밋_입력의_안내_글은_…` |
| git-4 | fixed(여백 칸은 좌우 보기의 원본 쪽에만, 3절) | `UI/editor-gutter.rs`, `UI/editor_surface.rs`, `UI/editor-minimap.rs`, `UI/diff-view.rs` | UI `diff의_여백은_…`, `숨김_막대의_글은_…` |
| git-5, git-6 | fixed | `UI/diff-view.rs` `original_width` `drag_split` | UI `가운데_분할선은_원본_sash처럼_양쪽_100px에서_…` |
| git-7, git-8, git-9 | partial(코드는 고침. 원본 캡처가 없고 native 캡처도 찍지 않아 화면 비교가 남음, 12절) | `UI/conflict_banner.rs`, `UI/ui-button.rs` `natural_width` | UI `배너의_아이콘과_글과_버튼은_…`(영어), `띄어쓰기가_없는_일본어와_한국어_배너도_…` |
| git-10 | fixed | `UI/git-scm.rs` | UI `포인터가_올라간_행과_구역_머리는_…` |
| git-11 | fixed(배지·버튼 5개 상수를 `RADIUS_SM`으로) | `UI/git-scm.rs` `git-branch` `git-graph` `git-commit-detail` `git-history` | UI `아이콘_버튼과_stash_버튼의_hover_바탕과_…` |
| git-12 | fixed(캡처 실측 4.75px) | `UI/git-scm.rs` `TEXTAREA_BASELINE_SPACE` | UI `커밋_버튼은_원본_textarea의_…` |
| git-13 | fixed | 위 다섯 파일 | UI `초점_모양이_없는_원본_버튼과_…` |
| git-15 | fixed | `UI/diff-view.rs` `paint_bar_label` | UI `숨김_막대의_글은_…` |
| git-16 | fixed | `UI/git-scm.rs` `settled_graph_height` | UI `그래프_칸은_패널이_살아_있는_동안_…` |
| git-17 | fixed | `UI/git-branch.rs`, `UI/ui-menu.rs` `show_popover`, `UI/ui-menu-motion.rs` | UI `브랜치_팝오버는_…` |
| git-18 | fixed | `APP/git-blame.rs` | 앱 `footer의_위_테두리는_…` |
| missed-git-1 | fixed | `UI/diff-view.rs` `removed_band_menu` | UI `전구_메뉴는_…`, 기존 전구 검사 2개 |
| seen-graph-ellipsis | fixed | `UI/git-graph.rs`, `UI/git-scm.rs` `Line` | UI `그래프_행은_요약에_줄_폭이_없으면_…` |

캡처와 코드를 보며 새로 찾은 차이입니다.

| id | 차이 | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- | --- |
| seen-1 | 구역 머리, 변경 행, stash, 그래프, 커밋 상세, 파일 이력의 글이 자기 줄의 가운데보다 1px 위. '변경 없음'과 충돌 사유 글도 같음 | fixed | `UI/git-scm.rs` 외 4개 | UI `git_패널의_글은_…`, `변경_없음_안내는_…` |
| seen-2 | 줄인 글 뒤의 글(작성자·시간·해시, 구역 배지)이 원본보다 왼쪽. 원본은 줄인 칸이 남은 폭을 모두 차지함 | fixed | `UI/git-scm.rs` `Line` | `그래프_행은_…` |
| seen-3 | 브랜치 아이콘과 브랜치 팝오버가 1px 아래 | fixed | `UI/git-branch.rs` | 캡처 `08` `15`(4절). 배율 1에서만 생김 |
| seen-4 | 스크롤 영역의 위아래 가장자리 20px이 흐려짐(egui 기본값). 커밋 상세를 열었을 때 그래프 마지막 행에서 보임. 앱 전체에 해당 | fixed | `UI/presentation.rs` `disable_scroll_fade`, `APP/application.rs` 1줄 | 앱 `실제_app의_스크롤_영역은_…` |
| seen-5 | 변경 행과 그래프 행의 우클릭 메뉴가 포인터 위에서 시작(원본은 오른쪽 2px). fix-desktop-26이 넘긴 항목 | fixed | `UI/ui-menu.rs` `place_context`, `git-scm`, `git-graph` | UI `변경_행과_그래프_행의_우클릭_메뉴는_…` |
| seen-6 | 구역 머리에서 Tab을 눌러도 '모두 스테이지' 버튼에 닿지 않음(원본은 `group-focus-within`으로 보이고 닿음) | fixed | `UI/git-scm.rs` `header` | `초점_모양이_없는_원본_버튼과_…` |
| seen-7 | diff에 괄호 쌍 색이 없음. 원본은 Monaco 기본값이라 설정과 상관없이 칠함 | fixed | `UI/diff-view.rs` `Tokens::rules`, `APP/git-diff.rs` | 앱 `실제_app_diff_탭은_…` |
| seen-8 | diff 양쪽 편집기에 overview ruler의 선과 커서 표시가 없음 | fixed | `APP/domains/git.rs` | 위와 같음 |
| seen-9 | 바뀐 줄의 줄 번호 칸을 native만 칠함. 원본 CSS `style.css` 276·293의 `var()`는 대체값이 색 두 개라 무효이고 캡처에서도 칠해지지 않음 | fixed | `UI/diff-view.rs` | UI `바뀐_줄은_lane_칸에_…`, `inline_보기는_…` |
| seen-10 | 빈 문자 변경의 3px 막대가 원본보다 옅음. 원본은 테두리 아래에 같은 색 배경이 한 번 더 깔림 | fixed | `UI/diff-view.rs` `paint_empty_changes` | UI `줄바꿈을_넘는_문자_변경은_…` |
| seen-11 | 숨긴 줄 바로 앞의 줄에 접힘 표시(⋯)와 접힌 줄 바탕이 나옴. 원본의 `setHiddenAreas`는 접기가 아님 | fixed | `UI/editor_surface.rs` 5줄 | UI `숨긴_줄_앞의_줄은_…` |
| seen-12 | 글과 줄 배경이 overview ruler 왼쪽에서 잘림. 원본은 ruler 밑으로 끝까지 이어짐 | fixed(minimap을 끈 파일 편집기도 같음. 커서 드러내기와 문제 위젯은 ruler 왼쪽까지, 12절) | `UI/editor_surface.rs` `body_rect` | UI `본문과_줄_배경은_…`, `minimap을_끈_편집기는_…`, `minimap을_끈_편집기의_문제_위젯은_…`, `overview_ruler_띠를_누르면_…`, `이동_표시의_테두리와_compare는_…` |
| seen-13 | diff의 들여쓰기 안내선이 항상 설정의 탭 폭. 원본은 문서를 보고 추정함(`detectIndentation` 기본값) | fixed | `APP/domains/git.rs` `open_surface` | 앱 `실제_app_diff_탭의_문서는_원본_monaco_모델처럼_…` |
| seen-14 | Claude diff의 수정 쪽에서 여는 괄호를 입력해도 닫는 괄호가 붙지 않음(seen-7과 같은 원인, 언어의 괄호 규칙을 넘기지 않음) | fixed(주석·문자열 안에서는 닫지 않는 것까지, 12절) | seen-7과 같음, `UI/diff-view.rs` `SideSyntax` | 앱 `실제_app_claude_diff의_수정_쪽은_…` 2개 |

실제 앱 경로: `main.rs` → `NativeApplication` → 사이드바 `show_git_view` → `git_scm::show`, 탭 `show_diff_tab`·`show_claude_diff_tab`·파일 이력·충돌 비교 → `paint_surface` → `diff_view`. 4절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 3. 원본 근거와 정한 규칙

- **diff의 여백 칸(git-4의 정정)**: finding은 양쪽 모두, inline은 수정 쪽에 여백 칸이 있다고 했으나 캡처 `13`의 수정 쪽 본문은 편집기 왼쪽에서 46px(36 + 10)입니다. 원인은 `editor.api.js` 14의 `EditorOptions.glyphMargin.defaultValue = false`입니다. `diffEditorEditors.js` 119가 좌우 보기의 원본 쪽에만 켜므로 원본 쪽 64px, 수정 쪽 46px, inline은 여백 칸이 없습니다.
- **다시 접기 그림**: 원본은 여백 칸에만 그려 좌우 보기의 원본 쪽에서만 보입니다. native도 같습니다. inline은 5절.
- **diff의 줄 높이와 글꼴**: `fontInfo.js` 12·156·164~170의 Menlo 12px, 1.5배(18px). `taide-diff` 글꼴 묶음은 Menlo, 나머지 대체 글꼴 순서이고 사용자가 고른 편집기 글꼴은 넣지 않습니다. 새 글꼴 파일을 읽지 않고 이미 읽은 것을 다시 씁니다.
- **커밋 버튼 간격(git-12)**: 캡처 JSON에서 '커밋' 글의 가운데가 191.75, 첫 행의 가운데가 250.75입니다. 위에서부터 더한 값과의 차이가 4.75~4.85px이라 4.75로 정했습니다. 목록이 214.75에서 시작하므로 egui `ScrollArea`가 반올림한 0.25px를 목록 좌표에 되돌려 글의 행이 원본과 같아집니다.
- **그래프 비율(git-16)**: `react-resizable-panels` 4.12.2의 `preserve-relative-size`. 패널이 처음 보일 때, 끌거나 키로 바꿨을 때, 접었다 펼 때의 높이로 비율을 정하고 그 뒤 영역 높이가 바뀌면 비율로 다시 계산합니다. 최소 120px과 저장 값(px)의 형식은 그대로이고 창 크기를 바꾸는 것만으로는 저장하지 않습니다.
- **줄임표(seen-graph-ellipsis)**: 남은 폭이 0이면 WebKit은 아무것도 그리지 않고, 줄임표보다 좁으면 줄임표 없이 글을 자릅니다.
- **팝오버 전환(git-17)**: `popover.tsx` 41에는 메뉴의 `slide-in-from-*`이 없어 투명도와 95% 크기만 움직입니다. 동작 줄이기에서는 즉시 바뀝니다(`ui-menu-motion.rs`의 기존 규칙).
- **충돌 띠(git-9)**: 버튼 폭을 먼저 재고 남은 폭에서 글을 줄바꿈합니다. CSS `min-content`(로마자는 가장 긴 낱말, 한글·가나·한자는 한 글자)보다 좁아지지 않으며, 그보다 좁으면 버튼이 오른쪽으로 넘칩니다. 폭은 마크다운 표가 쓰던 `editor_markup::text_widths`로 잽니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 값입니다. cols는 열이 6개 이상이면 첫 열과 마지막 열만 적었습니다. "고치기 전"은 앞 묶음까지 반영한 상태입니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| Git 패널 전체 행 (`08`, 56,210,296,380) | rows=[[214,216],[219,235],[245,255],[263,264],[267,283],[293,306],[317,327],[341,351],[359,360],[363,379]] | rows=[[209,211],[215,231],[240,250],[258,259],[263,279],[288,300],[312,322],[336,346],[354,355],[359,375]] | rows=[[214,216],[219,235],[245,255],[263,264],[267,283],[293,305],[317,327],[341,351],[359,360],[363,379]] |
| 커밋 버튼 (`08`, 56,28,296,480) | rows=[[176,208]] | rows=[[171,203]] | rows=[[176,208]] |
| 브랜치 이름 (`08`, 70,70,120,92) | rows=[[74,86]] ink=120.2 | rows=[[75,87]] ink=119.5 | rows=[[74,86]] ink=119.5 |
| 커밋 안내 글 (`08`, 72,106,170,122) | rows=[[113,122]] ink=182.4 | rows=[[111,122]] ink=194.9 | rows=[[113,122]] ink=172.6 |
| 커밋 안내 글, 밝은 테마 (`71`, 72,106,170,122) | rows=[[113,122]] ink=182.7 | rows=[[111,122]] ink=195 | rows=[[113,122]] ink=172.7 |
| stash 글 (`11`, 78,382,240,410) | rows=[[392,404]] ink=344.7 | rows=[[387,399]] ink=337.1 | rows=[[392,404]] ink=337 |
| 그래프 ref 배지 (`08`, 98,661,140,684) | rows=[[665,680]] cols=[[100,133]] | rows=[[664,680]] cols=[[100,133]] | rows=[[664,680]] cols=[[100,133]] |
| 배지 뒤 작성자 (`08`, 140,661,192,684) | rows=[[667,679]] cols=[[150,156],"..",[184,191]] ink=116.4 | rows=[[666,678]] cols=[[142,144],"..",[191,192]] ink=103.4 | rows=[[667,679]] cols=[[150,156],"..",[184,191]] ink=115.9 |
| 줄인 행의 해시 (`08`, 232,709,292,728) | rows=[[715,725]] cols=[[237,243],"..",[281,287]] | rows=[[714,724]] cols=[[234,240],"..",[278,284]] | rows=[[715,725]] cols=[[237,243],"..",[281,287]] |
| 커밋 상세 제목 (`12`, 62,804,205,826) | rows=[[809,821]] | rows=[[808,820]] | rows=[[809,821]] |
| 커밋 상세 파일 (`12`, 62,852,220,876) | rows=[[859,871]] | rows=[[858,870]] | rows=[[859,871]] |
| 잘린 그래프 마지막 행 (`12`, 62,782,290,792) | rows=[[782,791]] ink=113.7 | rows=[[782,791]] ink=158.5(흐림 띠) | rows=[[782,791]] ink=116 |
| 브랜치 팝오버 위쪽 (`15`, 56,92,90,106) | rows=[[94,95],[96,97],[99,106]] | rows=[[95,97],[101,106]] | rows=[[94,95],[96,97],[100,106]] |
| 브랜치 항목 (`15`, 98,168,200,190) | rows=[[173,187]] | rows=[[175,189]] | rows=[[173,187]] |
| diff 원본 쪽 줄 번호 3 (`13`, 340,100,356,118) | rows=[[105,114]] cols=[[344,350]] | rows=[[108,118]] cols=[[340,345],[346,353]] | rows=[[105,114]] cols=[[345,350]] |
| diff 원본 쪽 3행 (`13`, 361,100,440,118) | rows=[[104,117]] cols=[[361,375],"..",[435,438]] ink=180.9 | rows=[[108,118]] cols=[[362,368],"..",[411,413]] ink=102.7 | rows=[[104,117]] cols=[[361,368],"..",[435,438]] ink=178.7 |
| diff 수정 쪽 줄 번호 3 (`13`, 858,100,874,118) | rows=[[105,114]] cols=[[863,869]] | rows=[[112,118]] cols=[[868,874]] | rows=[[105,114]] cols=[[864,869]] |
| diff 수정 쪽 3행 (`13`, 880,100,958,118) | rows=[[104,117]] cols=[[880,894],"..",[954,957]] ink=180.9 | rows=[[108,118]] cols=[[880,883],"..",[949,951]] ink=130.8 | rows=[[104,117]] cols=[[880,887],"..",[954,957]] ink=178.8 |
| 태그 이름 안내 글 (`17`, 475,432,535,454) | rows=[[432,442]] ink=150.6 | rows=[[432,442]] ink=149.7 | rows=[[432,442]] ink=149.7 |

색도 상자의 가장 많은 색으로 비교했습니다(`13`).

| 자리(상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 바뀐 줄의 원본 쪽 줄 번호 칸 (300,392,330,405) | #1e1e2d | #34293a | #1e1e2e |
| 빈 문자 변경 막대 (526,392,529,405) | #734e62 | #5b3d52 | #7a4d64 |

- 변경 행 하나의 마지막 행(305 대 306)은 'config.json'의 j 꼬리 가장자리 화소입니다.
- ref 배지의 위 1px은 원본의 그래프 칸이 라이브러리의 퍼센트 계산 때문에 0.3px 아래에 있어 생깁니다. 재현하지 않았습니다.
- 10px 글(배지, 상세 해시)과 14px 글의 폭이 원본과 1~2% 다릅니다. 시스템 글꼴의 크기별 자간을 egui가 쓰지 않기 때문이고 앱 전체에 해당합니다.
- `12`의 고른 행 색, `14`·`16`의 메뉴 자리와 툴팁, 스태시 구역의 펼침은 포인터 자리와 저장된 상태가 달라 생긴 차이입니다. 메뉴 항목의 아이콘이 없는 것은 사용자 결정입니다.
- 배율 2로 `x-diff2`, `x-inline`, `x-hide`, `x-git-tab2`, `x-branch`를 찍어 보았습니다. 이 화면들은 원본 캡처가 없습니다.

## 5. 원본과 다르게 둔 점과 이유

- **inline의 다시 접기 그림**: 원본은 수정 쪽에 여백 칸이 없어 그림이 보이지 않고, 한 번 펼친 영역을 다시 접을 수 없습니다. 누를 수 없는 결함으로 보고 native는 장식 칸에 그대로 둡니다. 좌우 보기의 수정 쪽 그림은 원본처럼 없앴습니다(원본 쪽에서 접을 수 있음).
- **그래프가 최소 높이에 걸린 뒤**: 원본은 걸린 높이로 비율을 새로 정하거나 72px 아래에서 접습니다. native는 처음 비율을 기억해 창을 되돌리면 원래 높이로 돌아갑니다. 메인 결정의 '비율을 유지'와 '최소 크기 규칙은 그대로'를 따랐습니다.
- **충돌 띠의 줄바꿈 자리**: 원본은 한글을 음절 사이에서도 끊고 egui는 띄어쓰기에서 끊습니다.
- **전구 메뉴의 틀**: 원본은 Monaco 메뉴입니다. finding의 제안대로 앱의 다른 메뉴와 같은 부품을 쓰고, 닫힐 때는 Monaco처럼 전환 없이 닫힙니다.
- **바뀐 줄의 들여쓰기 안내선**: 원본은 줄 배경이 안내선 위에 깔려 조금 밝고(#433c4d) native는 안내선이 위라 어둡습니다(#313244). `UI/editor-paint.rs`의 그리는 순서라 9절로 넘깁니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| UI `바뀐_줄은_lane_칸에_…`(이름도 바꿈) | gutter를 줄 배경색으로 칠함 | 칠하지 않음 | 캡처 `13`, `style.css` 276·293 |
| UI `inline_보기는_원본_줄_번호_열과_…` | 삽입 행의 원본 번호 칸이 삭제 줄 색 | 칠하지 않음 | 위와 같음 |
| UI `줄바꿈을_넘는_문자_변경은_…` | 3px 막대 1번 | 같은 자리에 2번 | `style.css` 147·279, 캡처 색 |
| UI `숨김_막대는_가장자리_hover를_…` | 접기 그림 2개, 수정 쪽에서 누름 | 1개, 원본 쪽 여백 칸에서 누름 | `editor.api.js` 14 |
| UI `revert_buttons` 도우미(전구 검사가 씀) | Button 역할만 찾음 | MenuItem도 찾음 | 메뉴 항목의 역할이 원본 메뉴처럼 바뀜 |
| 앱 `실제_app_우클릭_메뉴는_…` | 여는 도중의 글 자리를 읽음 | 전환이 끝난 뒤 읽음 | 메뉴가 오른쪽에서 열려 이제 가로로 미끄러짐(`side: right`) |
| 앱 `실제_app_그래프_분리선은_…`의 `open_graph` | 요약 글이 그려졌는지 | 그래프 행이 있는지 | 좁으면 요약을 그리지 않음 |
| 앱 `실제_app_탐색기_머리_제목은_…` | 단추 가운데 = 머리 위에서 16 | 15.5 | 앞 묶음 seen-1(`h-8 border-b`). 앞 묶음의 영어 필터에 걸리지 않아 실패한 채였음 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI `git-scm-parity-tests.rs` 11개, `tests/diff-view.rs` 새 검사 7개와 기대값을 고친 검사 3개, 충돌 띠 1개, 앱 3개(diff 기본값, 스크롤 가장자리, blame 테두리).
- 실패 기록이 없는 것: `diff_글꼴은_…`, `diff의_편집기와_표시_설정은_…`, `disable_scroll_fade는_…`(새 함수와 함께 씀), seen-3(캡처로 확인), seen-13과 seen-14(고친 뒤에 검사를 씀).
- 작업 중 만든 결함과 고친 것: 브랜치 단추의 접근성 콜백 안에서 팝오버 열림을 물어 'Deadlock?'으로 실패(밖에서 먼저 구함), 충돌 띠가 아주 좁을 때 글자마다 줄이 바뀌어 240px 높이가 됨(가장 긴 낱말 폭을 최소로 둠).
- 앱 `실제_app_claude_diff는_…`이 한 번 `NSFont monospacedSystemFontOfSize`의 NULL로 실패했고 다시 실행하니 통과했습니다. 글꼴을 읽는 기존 코드의 흔들림이고 이 변경과 관계가 없습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-30`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --quiet --features native-host,inspection`(필터 없음) | 1371개 통과(lib 720), 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `git diff conflict blame claude` 외 3개 이름, `--test-threads=2` | 166개 통과 |
| 앱 lib `실제_app` `--test-threads=2`, 휴지통 검사 3개 제외 | 454개 통과 |
| 앱 lib `font presentation widget_foundation string_audit focus menu tooltip scroll overview palette minimap`와 위 필터 | 329개 통과, 1개 실패(6절의 탐색기 머리 검사). 기대값을 고친 뒤 통과 |
| 앱 `--test explorer` | 25개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

`실제_app` 454개와 `--test explorer`는 앱 검사 2개(괄호 자동 닫기, 들여쓰기 추정)를 더하기 전에 실행했고, 그 뒤로 제품 코드는 바뀌지 않았습니다. 실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `tests/explorer-delete.rs`(금지), `taide-remote-web`(crate가 지워짐).

## 9. 다른 묶음에 넘기는 것

- `fix-desktop-32`: 바뀐 줄·충돌 줄에서 들여쓰기 안내선이 줄 배경 위에 그려집니다. Monaco는 안내선, 줄 배경 순서입니다(`13`, 361,390,362,406). diff의 현재 줄 강조가 줄 번호 칸까지 칠해지는 것(editorBody-2)과 overview ruler 선의 농도(editorMarks-3)는 그 lane의 수정이 diff에도 적용됩니다. `UI/editor_surface.rs`를 함께 고치므로 병합 방법은 12절 끝에 있습니다.
- 병합 뒤 정리: `SurfaceExtras.gutter_backgrounds`와 `editor-paint.rs`의 그리는 코드는 쓰는 곳이 없어졌습니다. 다른 lane이 같은 파일을 고치고 있어 지우지 않았습니다.
- `theme-color-picker.rs`의 팝오버 전환(`ui_menu::show_popover`), 2px 모서리가 남은 `keybinding-editor` `system-usage-view` `theme-color-picker` `status-editor`.

## 10. 사용자 실기

- [ ] 변경 파일을 눌러 diff를 열고 글자 크기, 줄 번호 칸, 괄호 색이 원본과 같은지. 편집기 글꼴 크기를 바꿔도 diff는 그대로인지
- [ ] Alt+\로 inline을 켜 삭제 줄의 들여쓰기가 위아래 줄과 맞는지, 전구 메뉴의 글자가 vitesse-dark에서 보이는지
- [ ] diff 가운데 분할선을 끝까지 끌고 두 번 클릭하기
- [ ] Git 패널을 연 채 창 높이를 바꿀 때 그래프 칸이 같은 비율로 바뀌는지
- [ ] Tab으로 그래프 행, 변경 파일, 아이콘 버튼을 옮길 때 테두리가 보이는지
- [ ] 브랜치 팝오버의 여닫는 움직임
- [ ] 다른 프로그램으로 파일을 고쳐 충돌 띠를 띄우고 편집기 칸을 좁혔을 때 글이 버튼과 겹치지 않는지
- [ ] Claude diff의 수정 쪽을 고칠 때 괄호 자동 닫기가 거슬리지 않는지(native에서는 새로 켜짐. 파일 편집기와 같은 규칙이라 주석·문자열 안의 따옴표는 닫지 않음)
- [ ] 충돌 띠의 아이콘 모양과 글·버튼의 정렬(git-7~9는 원본 캡처가 없어 자동 비교를 못 함), 일본어로 바꾼 뒤 좁은 칸에서도 버튼이 보이는지
- [ ] minimap을 끄고 긴 줄 끝에서 입력할 때 커서가 세로 스크롤바에 가리지 않는지

## 11. 테스트 부채

- 내용이 바뀐 가상 문서는 언어가 같으면 처음 추정한 들여쓰기를 계속 씁니다. 원본은 모델을 새로 만들어 다시 추정합니다. 열어 둔 diff의 들여쓰기 방식이 통째로 바뀔 때만 차이가 납니다.

## 12. 리뷰 반영(2026-12-23)

### 차단 항목

| 항목 | 확인 | 고친 것 | 고치기 전 실패 |
| --- | --- | --- | --- |
| 일본어 충돌 띠의 버튼이 칸 밖으로 밀림(git-9) | 실제 결함. 띄어쓰기로만 나눠 문장 전체가 한 낱말이 됨 | `UI/conflict_banner.rs`가 `editor_markup::text_widths`의 최소 폭을 씀 | 새 검사에서 550px 칸의 버튼 오른쪽 끝 682.2(기대 538), 380px 칸은 세 문구 모두 넘침(443.2, 382, 682.2, 기대 368) |
| minimap을 끈 파일 편집기의 커서·문제 위젯이 ruler 밑으로 들어감(seen-12) | 실제 결함. 이 lane이 만든 회귀 | `UI/editor_surface.rs`에서 `editor_right`를 원래 조건으로 되돌리고, 그리는 범위만 `body_rect`로 넓힘 | 커서 오른쪽 끝 400(기대 386), 위젯의 선 세 개 오른쪽 끝 400(기대 386) |

같은 원인으로 함께 고친 것입니다.

- diff의 이동 표시(테두리, 문구와 Compare, 연결선의 시작)가 overview ruler 밑으로 14px 들어갔습니다. 원본은 `blockDecorations.js` 25, `movedBlocksLinesFeature.js` 77·133·251에서 `verticalScrollbarWidth`를 뺍니다. 새 검사가 고치기 전에 실패했습니다.
- 내용이 넘치지 않는 문서에서 ruler 띠를 누르면 커서가 옮겨 가고 포인터가 I자였습니다. 원본은 본문과 줄 번호를 누를 때만 커서를 옮깁니다(`mouseHandler.js` 215~250). 띠를 눌러 세로 스크롤바를 끄는 것은 그대로 됩니다.
- 이 lane이 diff에 overview ruler를 켰으므로 편집기의 입력 범위는 minimap이 없을 때 오른쪽 끝까지입니다. 예전 조건으로 되돌리면 diff의 세로 스크롤바를 끌 수 없게 됩니다.

### 과대 판정

- git-7~9: 원본 캡처에 충돌 띠가 없고 native 캡처도 찍지 않았습니다. 위치는 원본 class에서 계산한 값과 하네스에서 잰 값만 맞췄으므로 partial로 낮췄습니다.
- git-18: 원본 캡처 `02`에 빈 blame 줄이 있어 다시 찍어 비교했습니다. 테두리는 두 앱 모두 y 852의 1px(원본 #313243, native #313244)입니다. 배율 1에서는 고치기 전에도 같았고, 차이는 배율 2에서만 생겨 검사 `footer의_위_테두리는_…`로 확인합니다. 원본 캡처에는 글이 없어 글의 위치는 비교하지 못했습니다.
- git-5·6·16·17은 동작 항목이라 캡처가 아니라 자동 검사로 확인했습니다.
- seen-14: 아래 비차단 첫 항목에서 고쳤습니다.

### 비차단

- **diff 편집기의 문법**: 확인 결과 주석 안에서 따옴표를 치면 닫는 따옴표가 붙었습니다(`# beta ''`). `diff_view::Tokens::side`가 파일 편집기와 같은 `SyntaxLease`를 빌려주고, 색도 입력을 적용한 뒤에 읽습니다. 앱 검사 `실제_app_claude_diff의_수정_쪽은_파일_편집기처럼_…`이 고치기 전에 실패했습니다.
- **주석**: 이 lane이 비공개 항목에 붙인 `///`를 지웠습니다(`GraphShare`, `settled_graph_height`, `line_box_height`, `paint_decoration`, `original_width`, `LINE_NUMBERS_MIN_CHARS`). 내용은 3절과 이 문서에 있습니다. `line_box_height`는 정수 화소 가운데에 놓인 상자가 정수에서 시작하도록 짝수로 올립니다.
- **`GraphShare` 경계**: 처음 잴 때 영역이 저장된 그래프 높이보다 낮으면 그래프가 전체를 차지하고 창을 키워도 비율이 남습니다. 원본 라이브러리도 같습니다. `react-resizable-panels.js`의 `preserve-relative-size`는 이전 비율을 그대로 돌려주고, 원본의 변경 목록 `Panel`에는 `minSize`가 없습니다(`git-panel.tsx` 555). 바꾸지 않았습니다. 라이브러리 코드로만 확인했고 원본 앱에서 실행해 보지는 않았습니다.
- **실패 기록이 없는 검사**: seen-3, seen-13, seen-14의 첫 검사는 7절에 적은 그대로입니다.

### 캡처

| 캡처(배율 1) | 확인한 것 |
| --- | --- |
| `r-f8-no-minimap` | minimap을 끄고 F8을 누르면 위젯의 선과 닫기 단추가 ruler 왼쪽(x 1386)에서 끝나고, 현재 줄 배경은 편집기 끝(1400)까지 이어짐 |
| `r-drag-off-after` | minimap을 끈 편집기에서 세로 스크롤바를 끌면 스크롤되고 커서는 13행에 그대로 |
| `r-13-git-diff` | 고치기 전의 `ga-13-git-diff`와 편집기 영역(296,60,1400,850)에서 다른 화소 0 |
| `r-02-editor-ts` | 위의 git-18 |

### 검증

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection`(필터 없음) | 1376개 통과, 실패 0 |
| UI `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`(둘 다 `--features native-host,inspection`) | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `실제_app` `--test-threads=2`, 휴지통 검사 3개 제외 | 457개 통과 |
| 앱 lib `git diff conflict blame claude syntax editor_problems problem overview minimap string_audit`, 같은 제외 | 233개 통과 |
| 앱 lib `editor_surface editor_ context_menu cursor locations reveal find`, 같은 제외 | 475개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

앱의 통합 검사(`--test`)는 이번에 다시 실행하지 않았습니다.

### 병합할 때

`fix-desktop-32`가 이미 병합된 `to_rust_native`의 `editor_surface.rs`에도 `body_right`·`body_rect`·`horizontal_view`가 있습니다. 이름을 맞춰 두었으므로 정의는 그쪽 것을 쓰고, 이 lane에서는 아래만 옮깁니다.

- `Layers.text_rect`, 진단 밑줄의 오른쪽 끝, `extra_zone_rects`, AI 편집 미리보기의 폭을 `body_rect`로 바꾼 것. 그쪽의 `body_right`는 minimap이 있으면 minimap 밑까지이므로 minimap이 나중에 덮는지 확인합니다.
- 편집기의 `ui.interact` 범위는 minimap이 있으면 그 왼쪽, 없으면 편집기 끝까지입니다. 그쪽의 `body_right`를 그대로 넣으면 minimap과 겹칩니다.
- ruler 띠를 누른 것을 본문 누름으로 보지 않는 조건 세 곳(`is_body_press`, `is_pointer_selection`, 포인터 모양).
- `Gutter::measure`의 새 인자.

### 다른 묶음에 넘기는 것

- minimap을 켠 편집기(기본값)는 세로 스크롤바 띠가 입력 범위 밖이라 끌 수 없고, 띠에 포인터를 올려도 막대가 나타나지 않습니다. 캡처 `r-drag-minimap-after`에서 끈 뒤에도 화면이 그대로였습니다. 이 lane 전부터 그랬고 `to_rust_native`의 코드도 같습니다. 원본은 끌 수 있습니다.
- `NativeEditor::reveal`(찾기, 줄로 이동)은 가로 스크롤을 정할 때 minimap과 ruler의 폭을 빼지 않습니다(`UI/editor_surface.rs` `text_width`). 긴 줄의 오른쪽 결과가 minimap 밑에 놓일 수 있습니다. 전부터 있던 코드이고 실행으로 확인하지는 않았습니다.
