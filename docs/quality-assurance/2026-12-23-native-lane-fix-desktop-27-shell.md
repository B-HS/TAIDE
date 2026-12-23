# fix-desktop-27 shell: 셸의 틀을 원본 화면과 맞춤

> 작성일: 2026-12-23 · lane `fix-desktop-27` 1/1 · 기준 커밋 `edb2c057`(`fix-desktop-26` 포함)
> 원본: `old-taide`(v0.3.0). 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-27-shell.md`
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-27/{shots,compare}`(저장소 밖, `before-*`가 고치기 전, `after-*`가 고친 뒤).

검사 이름에 파일을 적지 않은 것은 `native/taide-native-ui/tests/workbench/shell-parity.rs`(새 파일, `workbench.rs`의 하위 모듈)에 있습니다.

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| shell-2, sidebarPanels-1 | fixed | `UI/shell.rs` `explorer_panel`, `UI/presentation.rs`(`ShellColors.explorer`) | `사이드바_본문은_…`(메인, 보조 창), 앱 `실제_app_dracula_테마의_…` |
| shell-3 | fixed | `UI/shell.rs` `pane_tree`, `UI/presentation.rs`(`ShellColors.tab_bar`) | `탭_줄의_빈_곳과_더하기_칸은_…`, 앱 `실제_app_dracula_테마의_…` |
| shell-4, shell-20 | fixed | `UI/shell.rs` `title_bar`, `title_text` | `제목줄_글은_…`, `제목줄이_좁으면_…` |
| shell-5 | fixed | `UI/shell.rs` `tab_face` | `탭_위의_커서는_…` |
| shell-6, shell-7 | fixed | `UI/shell.rs` `square_button` | `더하기_버튼_두_개는_…` |
| shell-8 | fixed | `UI/shell.rs` `pane_tree`의 `tab-add-cell` | `탭_줄의_더하기_칸은_…` |
| shell-10 | fixed | `UI/shell.rs` `welcome_column`, `RecentRowPlace::Welcome` | `환영_화면의_제목과_이름과_…` |
| shell-12 | fixed | `UI/drag-motion.rs`(새 파일), `UI/tab-drag.rs`, `UI/project-drag.rs`, `UI/button-color-motion.rs` | `탭을_끄는_동안_…`, `빈_곳에_놓은_탭_…`, `옮긴_탭은_새_순서가_…`, `동작_줄이기에서는_…`, `rail_끌기도_…` |
| shell-13 | fixed | `UI/split.rs` `resized_layout`, `UI/shell.rs` `split_regions` | `세_칸의_첫_분할선을_…` |
| shell-14 | fixed | `UI/shell.rs` `ExplorerSplit`, `ExplorerLimits`, `explorer_regions` | `사이드바는_원본_preserve_…`, `slot이_나뉘거나_…`, `전체_화면이나_최대화로_…`, 앱 `실제_app_dracula_테마의_…`. 접힌 동안의 비율은 리뷰에서 고침(11절): `접힌_사이드바는_…`, `접힌_사이드바의_비율은_…`, `보조_창의_접힌_…`, 앱 `실제_app_단축키로_접은_…` |
| shell-19 | fixed | `UI/shell.rs` `project_shell` | `slot_머리의_긴_이름은_…` |
| shell-23, seen-welcome-offsets | fixed | `UI/shell.rs` `welcome_*` | `환영_화면의_글과_버튼과_카드는_…`, `환영_화면의_글은_상자마다_…` |
| shell-26 | fixed | `UI/split.rs` `divider_color`, `UI/button-color-motion.rs` `animate_by_id`, `UI/shell.rs` 3곳, `APP/editor-markdown.rs` 1곳 | `분할선의_hover_색은_…`, 앱 `application-shell-dividers-tests.rs` |
| shell-27 | fixed | `UI/shell.rs` `problems_resize` | `problems_분할선을_두_번_누르면_…` |
| shell-28 | fixed | `UI/shell.rs` `project_rail` | `프로젝트가_넘친_rail은_…` |
| shell-31 | fixed | `UI/shell.rs` 4곳, `UI/project-display-dialog.rs` 1곳 | `줄어든_제목줄과_slot_머리와_…`, UI lib `줄어든_미리보기_이름에는_…` |
| shell-32 | fixed | `UI/shell.rs` `PROJECT_DRAG_SHADOWS` | `끌리는_프로젝트_타일의_그림자는_…` |

실제 앱 경로: `main.rs` → `NativeApplication::ui` → `NativeShell::show` → 위의 함수. 3절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

### 새로 찾은 차이

| id | 판정 | 차이와 고친 것 |
| --- | --- | --- |
| seen-1 환영 제목의 글자 간격 | fixed | "TAIDE"가 원본보다 5px 넓었음(원본 62.9, native 68). CoreText는 24px에서 글자 사이가 좁은 optical size를 쓰는데 native의 글꼴은 본문 크기의 것임. `WELCOME_TITLE_OPTICAL_TRACKING_EM` -0.0425em을 더함. 값은 캡처에서 잰 폭에 맞춘 것 |
| seen-2 slot·pane 분할선의 키보드 조절 | fixed | 화살표가 8px이고 Home·End가 없었음. 원본 라이브러리는 5%, Home·End는 최소까지(`react-resizable-panels.js` `onDocumentKeyDown`). 화살표가 초점을 옮기지 않게 잠그고, 누른 직후의 크기를 snapshot이 따라올 때까지 유지함. 검사 `slot_분할선의_화살표와_home_end는_…` |
| seen-3 셸 단추의 키보드 초점 테두리 | fixed | rail 더하기·설정, 그룹 머리, 탭 줄 더하기, 탭·slot 닫기에 없었고, rail 아이콘은 마우스로 준 초점에도 그렸음(`fix-desktop-26`이 넘긴 항목). `ui_focus`로 그림. 검사 `rail과_탭_줄과_slot_머리의_단추는_…`(그룹 머리는 검사에 없음) |
| seen-4 배율 1의 12px 아이콘 | fixed | 탭 닫기 X의 잉크가 원본 21.8, native 13.1이었음. `tiny-skia`는 굵기가 1화소 이하인 선을 hairline으로 그려 덮은 넓이보다 옅음. `UI/lucide-icons.rs`가 그 크기에서는 4배로 그린 뒤 평균을 냄. 검사 UI lib `한_화소_굵기의_선도_…` |
| seen-5 탭 제목의 한글 | fixed | 탭 제목을 `line_text`로 그림. 한글 대체 글꼴의 baseline이 라틴 글자와 맞음(`fix-desktop-26` foundation 3절). 새 검사는 없고 기존 탭 검사가 자리를 봄 |

## 2. 원본 근거와 정한 규칙

- **사이드바 폭(shell-14)**: `project-shell.tsx` 142-149의 `defaultSize 240px`, `minSize 180px`, `maxSize 40%`와 라이브러리의 `preserve-relative-size`. 비율의 분모는 분리선을 뺀 폭입니다(이전에는 분리선을 포함). 좁아져 180px에 걸리면 그 비율이 새 비율이 되어, 다시 넓히면 240px보다 넓어집니다. 1400 → 800 → 1400에서 180 / 743 × 1343 = 325px이고 원본도 매 크기 변경마다 같은 계산을 합니다.
- **접힌 사이드바의 폭(shell-14)**: 원본은 `collapse()` 때의 비율을 `expandToSize`에 적어 두고 `expand()`가 그 값으로 펼칩니다(`getImperativePanelMethods.ts`). 접힌 동안 창이나 slot의 크기가 바뀌어도 그 값은 그대로입니다. native도 펼쳐진 동안에만 비율을 고쳐 씁니다. 좁은 창에서 펼쳐 180px에 걸리면 그때부터 그 비율이 새 비율입니다.
- **폭은 저장하지 않음**: 원본도 저장하지 않으므로 앱을 다시 켜면 그 창 크기에서 240px입니다. 저장 형식은 바꾸지 않았습니다.
- **slot을 나누거나 합칠 때**: 원본은 slot 트리에서의 자리가 바뀌면 `ProjectShell`을 새로 만들어 240px로 돌아갑니다. native는 `ExplorerSplit.place`(트리 경로)가 바뀌면 기본값으로 시작합니다. 이 처리가 없으면 나눈 뒤 두 사이드바의 폭이 180px과 240px로 서로 달라집니다.
- **전체 화면이나 최대화로 열리는 창**: 첫 프레임이 커지기 전 크기일 수 있어, 창이 첫 누름(포인터나 키)을 받기 전이고 전체 화면·최대화 상태이면 그 크기에서 다시 240px로 시작합니다. 없으면 전체 화면으로 다시 켤 때마다 240px보다 넓어질 수 있습니다. 실제 창으로 확인하지는 않았습니다(6절).
- **분할선 끌기(shell-13)**: `adjustLayoutByDelta`는 누른 순간의 배치와 전체 이동량으로 계산합니다. 그래서 최소에 닿은 뒤 포인터를 되돌리면 처음 배치로 돌아갑니다. 이전 native는 프레임마다 더해 포인터와 선이 어긋났습니다.
- **끌기의 움직임(shell-12)**: `@dnd-kit/sortable`의 `transform 200ms ease`, `@dnd-kit/core`의 놓기 250ms `ease`. 놓은 뒤 미리보기가 닿을 때까지 그 탭이나 아이콘은 보이지 않습니다(`defaultDropAnimationSideEffects`의 `opacity: 0`). Escape로 취소해도 같습니다.
- **제목 줄(shell-4, 20)**: 네 글을 따로 놓고 6px 간격을 둡니다. 좁으면 `flex-shrink`처럼 탭 제목과 '기호 + 프로젝트'가 각자의 폭에 비례해 줄고 branch는 줄지 않습니다.
- **환영 화면의 세로 자리**: 32 + 4 + 19.5 + 24 + 36 + 24 + 카드 126 = 265.5px 열을 pane 가운데에 둡니다. 글 배치기가 19.5px 줄 높이를 20px로 올리므로 높이는 `css_height`로 따로 셉니다. 최근 항목의 이름 줄도 같습니다.
- **커서(shell-5)**: 탭은 `cursor-pointer`, 닫기 단추는 WebKit 기본 스타일의 `button { cursor: default }`입니다.
- **메뉴가 열린 동안의 hover**: 원본 메뉴는 modal이라 뒤의 단추가 hover를 잃습니다. 더하기 단추 두 개와 설정 단추에 적용했습니다. rail 아이콘과 탭에는 적용하지 않았습니다.

## 3. 캡처 측정(배율 1)

`compare.py --spans`의 값입니다. cols는 열이 많으면 첫 열과 마지막 열만 적었습니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 환영 제목 24/32 (`01`, 650,336,732,372) | rows=[[346,363]] cols=[[657,684],[685,689],[691,706],[707,719]] ink=484.5 | rows=[[345,362]] cols=[[658,686],[688,692],[695,710],[712,724]] ink=479.9 | rows=[[346,363]] cols=[[658,685],[686,690],[692,707],[708,720]] ink=479.9 |
| 환영 안내 13/19.5 (`01`, 650,372,840,395) | rows=[[377,389]] cols=[[657,667],[825,836]] ink=515.7 | rows=[[376,388]] cols=[[657,668],[826,836]] ink=526.8 | rows=[[377,389]] cols=[[657,668],[826,836]] ink=526.9 |
| 환영 버튼 줄 (`01`, 650,410,980,460) | rows=[[417,453]] cols=[[657,757],[952,963]] ink=3290.6 | rows=[[419,455]] cols=[[657,757],[953,964]] ink=3262.6 | rows=[[417,453]] cols=[[657,757],[953,964]] ink=3262.7 |
| 카드 제목 글 12/16 (`01`, 690,490,730,512) | rows=[[497,508]] cols=[[694,720],[722,724]] ink=109.2 | rows=[[498,509]] cols=[[694,721],[722,724]] ink=106.2 | rows=[[497,508]] cols=[[694,721],[722,724]] ink=106.2 |
| 카드 키보드 아이콘 14 (`01`, 670,490,692,512) | rows=[[496,508]] cols=[[674,688]] ink=68.1 | rows=[[497,508]] cols=[[674,687]] ink=65.9 | rows=[[496,508]] cols=[[674,688]] ink=64.7 |
| 단축키 설명 세 줄 (`01`, 670,520,745,590) | rows=[[529,540],[551,562],[573,584]] cols=[[674,693],[694,710],[712,739]] ink=382.9 | rows=[[527,538],[549,560],[571,582]] cols=[[674,684],[685,694],[695,711],[712,739]] ink=361.9 | rows=[[529,540],[551,562],[573,584]] cols=[[674,684],[685,694],[695,711],[712,739]] ink=361.9 |
| 단축키 글쇠 세 줄 (`01`, 815,520,845,590) | rows=[[530,539],[552,561],[574,583]] cols=[[818,833],[834,840]] ink=159.3 | rows=[[529,538],[551,560],[573,582]] cols=[[820,842]] ink=155.7 | rows=[[530,539],[552,561],[574,583]] cols=[[820,842]] ink=154.9 |
| 카드 오른쪽 테두리 (`01`, 1036,470,1048,620) | rows=[] cols=[] ink=295.9 | rows=[] cols=[] ink=287.7 | rows=[] cols=[] ink=292.6 |
| 제목 줄 탭 제목 12/16 (`02`, 600,4,668,26) | rows=[[9,19]] cols=[[622,624],[625,631],[632,638],[639,652],[653,659],[660,666]] ink=108.6 | rows=[[9,19]] cols=[[620,622],[661,666]] ink=119 | rows=[[9,19]] cols=[[623,624],[626,631],[632,639],[640,652],[653,655],[656,666]] ink=109.7 |
| 제목 줄 구분 기호 (`02`, 668,4,685,26) | rows=[[15,16]] cols=[[672,682]] ink=11.5 | rows=[[15,16]] cols=[[671,682]] ink=11.5 | rows=[[15,16]] cols=[[672,682]] ink=10.6 |
| 제목 줄 프로젝트 (`02`, 685,4,733,26) | rows=[[9,21]] cols=[[689,694],[695,701],[702,711],[712,719],[720,721],[722,728]] ink=110.2 | rows=[[9,21]] cols=[[686,692],[693,699],[700,710],[711,718],[720,721],[722,729]] ink=118.7 | rows=[[9,21]] cols=[[690,695],[696,701],[703,712],[713,719],[720,722],[723,729]] ink=109.8 |
| 제목 줄 branch (`02`, 733,4,790,26) | rows=[[9,19]] cols=[[736,746],[752,761],[762,767],[769,770],[772,777]] ink=99.1 | rows=[[9,19]] cols=[[737,747],[753,763],[764,770],[771,773],[774,781]] ink=98.6 | rows=[[9,19]] cols=[[736,746],[752,761],[762,768],[769,770],[772,777]] ink=92.7 |
| 탭 제목 Welcome (`02`, 325,34,385,60) | rows=[[43,52]] cols=[[329,346],[347,349],[350,356],[357,363],[364,373],[374,380]] ink=138.1 | rows=[[42,52]] cols=[[329,346],[348,349],[350,356],[357,363],[364,374],[375,381]] ink=136.3 | rows=[[42,52]] cols=[[329,347],[348,349],[350,356],[357,374],[375,381]] ink=136.3 |
| 탭 닫기 X(12px) (`02`, 386,34,404,60) | rows=[[43,51]] cols=[[391,399]] ink=21.8 | rows=[[43,51]] cols=[[391,399]] ink=13.1 | rows=[[43,51]] cols=[[391,399]] ink=19.2 |
| 탭 줄 더하기 (`02`, 1372,34,1396,60) | rows=[[42,52]] cols=[[1379,1389]] ink=24.7 | rows=[[42,52]] cols=[[1379,1389]] ink=23.3 | rows=[[42,52]] cols=[[1379,1389]] ink=23.3 |
| rail 더하기 (`02`, 16,84,40,112) | rows=[[94,108]] cols=[[21,35]] ink=42.9 | rows=[[94,108]] cols=[[21,35]] ink=39.4 | rows=[[94,108]] cols=[[21,35]] ink=39.4 |
| rail 설정 (`02`, 12,830,44,870) | rows=[[839,857]] cols=[[19,37]] ink=121 | rows=[[839,857]] cols=[[19,37]] ink=120.7 | rows=[[839,857]] cols=[[19,37]] ink=120.7 |
| 밝은 테마 제목 줄 (`70`, 600,4,790,26) | rows=[[9,21]] cols=[[622,624],[772,777]] ink=272.4 | rows=[[9,21]] cols=[[620,622],[774,781]] ink=289.1 | rows=[[9,21]] cols=[[623,624],[772,777]] ink=268.3 |

- 환영 화면은 제목부터 단축키 세 줄까지 행이 모두 원본과 같습니다. 메인이 적은 345·376·419·527·549·571이 346·377·417·529·551·573이 되었습니다.
- 안내 글은 메인이 준 원본 값 378이 아니라 이 상자에서 잰 377에 맞췄습니다. 원본과 native를 같은 상자로 쟀습니다.
- 제목 줄은 글마다 시작 자리가 원본과 1px 안입니다.
- 단축키 글쇠는 오른쪽 끝이 원본보다 1~2px 오른쪽입니다. 원본이 배율 1에서 고정폭 글자 폭을 정수로 버린 차이입니다.
- 탭 제목의 첫 행이 42 대 43인 것은 글자 위 끝의 옅은 화소가 문턱값을 넘은 것이고 baseline(52)은 같습니다.
- 제목 줄 branch의 잉크(92.7 대 99.1)는 아이콘이 다른 그리기 경로(`glyph-icons`)라 seen-4와 같은 이유로 옅기 때문입니다(5절).
- 더하기 단추 두 개의 잉크(24.7 대 23.3, 42.9 대 39.4)는 선의 가장자리 때문입니다. 14px과 20px 그림의 선은 1.167px, 1.667px이라 두 화소에 0.583, 0.833씩 걸칩니다. 가득 칠한 화소를 151로 보면 원본의 선은 0.585(88.3), 0.834(126)로 계산과 같고, native는 0.505(76.3), 0.757(114.3)입니다. `tiny-skia`가 화소를 4x4로 나누어 세어(`scan/path_aa.rs`의 `SUPERSAMPLE_SHIFT` 2) 선의 가장자리가 1/4 화소 단위로 끊깁니다. 그림의 자리와 크기(rows, cols)는 같습니다. `averaged`를 1px보다 굵은 선에도 쓰면 줄어들지만, 모든 lane의 lucide 아이콘이 함께 바뀌어 이 묶음에서는 하지 않았습니다.
- 탭 닫기 X의 잉크(21.8 대 19.2): 선 두 개가 덮는 넓이는 17.5화소이고 native가 칠한 양은 같은 기준(151)으로 17.8입니다. 원본은 19.8로 넓이보다 진합니다. 원본 렌더러가 대각선을 조금 두껍게 그린 것으로 보이며, 자리와 크기는 같습니다.
- `dracula` 테마로 찍은 `after-dracula`에서 탐색기 본문이 보기 전환 줄과 같은 색이고 rail과 구분되며, `after-hover-add`·`after-hover-rail-add`에서 더하기 단추의 hover 배경을 보았습니다. 이 화면의 원본 캡처는 없습니다.
- 배율 2로 찍은 `x2-welcome`·`x2-editor`에서 글과 아이콘이 상자 가운데인 것을 보았습니다. 원본의 배율 2 캡처가 없어 비교한 것은 아닙니다.

## 4. 원본과 다르게 둔 점과 이유

- **옮긴 뒤의 자리**: 원본은 놓은 순간부터 서버 응답까지 옆 탭이 되돌아가기 시작하고, 미리보기는 옛 자리로 날아간 뒤 탭이 새 자리에 나타납니다. 응답이 늦을 때 드러나는 깜박임이라 재현하지 않았습니다. native는 새 순서가 올 때까지(최대 250ms) 비킨 자리를 지키고 미리보기는 새 자리에 닿습니다.
- **slot 머리에서 시작한 끌기**: 원본에 없는 기능(사용자 결정)이라 놓으면 타일이 바로 사라집니다.
- **창을 크게 줄일 때**: 원본은 한 번에 절반 넘게 줄면 사이드바가 90px 아래로 계산되어 접힙니다. 사용자가 접지 않은 것이라 재현하지 않고 180px에서 멈춥니다.
- **slot·pane의 최소 120px**: 창이 줄 때 원본은 120px보다 좁아진 칸을 120px로 올립니다. native는 비율만 지킵니다. 전부터 있던 차이이고 finding에 없어 바꾸지 않았습니다.
- **분할선이 만나는 자리**: 원본은 두 분할선이 만나는 곳을 끌면 함께 움직입니다. native는 하나만 움직입니다. 전부터 있던 차이입니다.

## 5. 이 묶음 밖의 파일을 바꾼 사유와 넘기는 것

| 파일 | 사유 |
| --- | --- |
| `UI/button-color-motion.rs`, `UI/css-motion.rs`, `UI/lib.rs` | 이미 있는 CSS 전환 계산(`Motion`)을 200ms `ease`와 소유자 없는 색에도 쓰려고 시간과 곡선을 인자로 뺌. 기존 단추의 값은 그대로 |
| `UI/lucide-icons.rs` | seen-4. 탭 닫기 X가 이 묶음의 화면이고 그리는 곳은 여기뿐 |
| `UI/project-display-dialog.rs` | shell-31의 '표시 편집' 1줄 |
| `APP/editor-markdown.rs` | shell-26의 검증자 정정(마크다운 분할선도 같은 상태) 1줄 |
| `APP/domains/shell.rs` | 새 앱 검사 파일의 선언 |

병합할 때 컴파일이 깨질 수 있는 이름: `split::resized_pair`가 `split::resized_layout`으로 바뀌었고, `ShellColors`에 `explorer`·`tab_bar`가 더해졌고, `button_color_motion::Motion`은 `Timing`을 받습니다. 다른 lane이 옛 이름을 부르거나 `ShellColors`를 모든 칸으로 새로 만들면 그 자리를 고칩니다.

- 다른 묶음(`fix-desktop-30`): Git 그래프의 분리선(`UI/git-scm.rs`의 `is_divider_ring`)은 색이 바로 바뀝니다. `split::divider_color(&response, line, border, ring)`로 바꾸면 됩니다.
- 다른 묶음(`fix-desktop-31`): 마크다운 분할선의 화살표는 8px(`split::KEYBOARD_RESIZE_STEP`)이고 원본은 5%입니다. `split::KEYBOARD_RESIZE_PERCENT`를 쓰면 됩니다. 그 뒤 `KEYBOARD_RESIZE_STEP`은 쓰는 곳이 없습니다.
- 다른 묶음(아이콘): `UI/glyph-icons.rs`·`navigation-icons.rs`·`icons.rs`도 배율 1의 12px 이하 아이콘이 원본보다 옅습니다(제목 줄 branch 아이콘 29.8 대 26.7). `lucide-icons.rs`의 `averaged`와 같은 방법으로 고칠 수 있습니다. 배율 2에서는 생기지 않습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| workbench `welcome_단축키_카드는_…` | 제목 줄 14px | 16px | `tailwind-merge`가 `text-xs` 때문에 `leading-none`을 지움(shell-23) |
| workbench `welcome_제목_글꼴과_…`, 앱 `application-welcome-layout-tests.rs` | 글자 간격 -0.6 | -1.62 | seen-1, 캡처 `01` |
| workbench `슬롯_분할선은_끄는_동안_…` | 화살표 8px | 5% | seen-2 |
| workbench `탐색기_분리선은_초점에서_…` | 분모에 분리선 포함, 허용 오차 1/32px | 분리선 제외, 0.5px(폭을 화소에 맞춤) | 라이브러리의 group 크기 |
| workbench 제목 줄 2개, 앱 `실제_app_보조_창은_…` | "제목 — 프로젝트" 한 글 | 세 글 | `title-bar.tsx` 21-31 |

기대값은 그대로이고 찾는 법이나 기다림을 고친 검사:

- 끌기 검사(`drag_pointer`)와 분할선 색 검사(`divider_findings`, 앱 `release_findings`)는 전환이 끝난 뒤 읽습니다. 앱 쪽은 매 프레임의 색이 목표 색에서 멀어지지 않는지도 단언합니다.
- 제목 줄의 탭 제목과 프로젝트 이름이 따로 그려져, 글로 탭·slot 머리를 찾던 도우미가 제목 줄을 먼저 찾았습니다. `tab_title_rect`와 앱 `slot_header_name`은 제목 줄 아래에서 찾고, `application-git-diff-tests.rs` 5개는 프로젝트 이름이 본문의 "alpha"와 같아 `diff-project`로 바꿨습니다.
- 앱 `실제_app의_peek_내장_편집기에서_…`은 중간에 창 폭을 1000으로 그려 사이드바 비율이 바뀝니다. 탐색기 영역을 분리선의 실제 자리로 정합니다.

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 것: `shell-parity.rs`의 27개 가운데 26개(나머지 1개는 상수 확인), UI lib `한_화소_굵기의_…`(덮은 넓이 13.1, 기대 17.5), `줄어든_미리보기_이름에는_…`.
- 그 26개 가운데 탭 끌기 검사 4개는 처음 실행에서 도우미가 탭 말고 제목 줄과 본문의 글도 세어 실패했습니다. 도우미를 고친 뒤에는 구현된 코드에서만 실행했으므로, 움직임이 없어서 실패하는 것을 직접 본 것은 rail 검사(`rail_끌기도_…`)입니다.
- 구현한 뒤에 써서 실패 기록이 없는 것: `전체_화면이나_최대화로_…`, 앱 `실제_app_dracula_테마의_…`.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-27`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --quiet --features native-host,inspection`(필터 없음) | 1,359개 통과, 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `shell rail tab split welcome sidebar slot theme title drag divider explorer_view zen problems string_audit git auxiliary markdown project_display` `--test-threads=2`, 휴지통 검사 3개 제외 | 433개 통과(마지막 코드) |
| 앱 lib `auxiliary editor preview git explorer search terminal` | 899개 중 895개 통과. 실패 4개는 6절의 git diff·분리선 도우미로, 고친 뒤 `git divider` 146개 통과 |
| 앱 lib `settings theme keybinding … error_boundary string_audit`(설정·명령·대화상자 등) | 628개 중 627개 통과. 실패 1개는 그때 공용 git 도우미를 잘못 고친 것으로, 되돌린 뒤 `git`에서 통과 |
| 앱 통합 검사 65개 파일(`explorer-delete.rs` 제외) | 모두 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 lib 전체(메인의 병합 게이트), `tests/explorer-delete.rs`(lane 규칙으로 금지), `taide-remote-web` wasm check(crate가 지워짐). 앱 lib의 넓은 두 묶음과 통합 검사는 UI의 작은 마무리(표시 편집 도움말, clippy 지적 1줄) 전에 돌렸습니다.

## 9. 사용자 실기

- [ ] 창 가장자리를 끌어 넓히고 좁힐 때 사이드바가 원본과 같은 비율로 바뀌는지, 전체 화면으로 끄고 다시 켰을 때 사이드바가 240px인지
- [ ] 탭과 프로젝트 아이콘을 끌 때 옆 항목이 비키는 속도, 놓았을 때 미리보기가 자리로 들어가는 모습
- [ ] Dracula나 One Dark Pro 테마에서 파일 트리 바탕과 탭 줄의 빈 곳
- [ ] 분할선 위를 지날 때 색이 서서히 바뀌는지, 세 칸으로 나눈 뒤 첫 분할선을 끝까지 끌기
- [ ] 배율 1 모니터에서 탭 닫기 X의 굵기

## 10. 테스트 부채

- 전환 도중의 화면은 원본 캡처가 없어 원본 CSS에서 계산한 값과 비교했습니다. 속도가 다르다는 지적이 있으면 원본을 녹화해 비교합니다.
- 전체 화면·최대화로 여는 첫 프레임들의 실제 크기 순서는 창이 있어야 볼 수 있어 검사하지 않았습니다. 다시 켰을 때 사이드바가 240px이 아니라는 지적이 있으면 `is_window_enlarged`가 읽는 viewport 값부터 확인합니다.
- 끄는 도중 다른 이유로 탭이 닫히거나 순서가 바뀌는 경우의 자리는 검사하지 않았습니다(다시 그리기를 멈추는지만 봄, 11절). 그런 때 탭이 튄다는 지적이 있으면 `tab_drag::sync_order`를 끄는 중에도 적용합니다.

## 11. 수정(리뷰 반영)

| 지적 | 확인 | 고친 것 |
| --- | --- | --- |
| 차단: 접힌 사이드바의 비율이 창·slot 크기에 따라 다시 잘림(shell-14) | 맞음. 접음 → 창 800 → 창 1400 → 펼침이 325px, 보조 창은 315px, slot을 절반에서 25%로 좁혔다 되돌리면 268px이었음(원본은 모두 240px) | `UI/shell.rs` `explorer_regions`가 펼쳐진 동안에만 `share`를 고쳐 씀. 메인과 보조 창이 같은 함수를 씀 |
| 과대 판정: shell-14를 fixed로 적음 | 맞음. 고치기 전 상태는 partial이었음 | 고친 뒤 fixed. 전체 화면으로 다시 켜는 것은 9절의 사용자 실기로 남음 |
| 비차단: 비키던 항목이 화면에서 없어지면 계속 다시 그림 | 코드로 맞음. `Offsets`가 그려지지 않는 항목의 `is_moving`을 지우지 않았음 | `UI/drag-motion.rs`가 이번 프레임에 그린 항목만 셈(`moving_frame`) |
| 비차단: 공개 API가 아닌 항목의 새 `///` 주석 | 맞음 | 이 lane이 새로 붙인 것을 지움. 전부터 있던 주석을 고친 것과 `split.rs`의 pub 항목 3개는 남김 |
| 비차단: 병합 주의 | 맞음 | 5절에 적음 |
| 비차단: 잉크 차이의 이유 | 맞음 | 3절에 적음 |

실패에서 통과까지:

- 고치기 전에 실행해 실패를 본 것: UI `접힌_사이드바는_원본_expand_to_size처럼_…`(325), `접힌_사이드바의_비율은_slot이_…`(268), `보조_창의_접힌_사이드바도_…`(315). 고친 뒤 모두 240으로 통과합니다.
- `끌기는_비킴이_끝나거나_…`은 고치기 전에도 실패했지만, 포인터가 자동 스크롤 자리에 있어 난 실패였습니다. 검사의 포인터 자리를 옮긴 뒤에는 고친 코드에서만 실행했으므로, 다시 그리기가 멈추지 않는 결함 때문에 실패하는 것은 직접 보지 못했습니다.
- 앱 `실제_app_단축키로_접은_사이드바는_…`은 고친 뒤에 썼습니다. 실제 앱에서 Cmd+B로 접고 창을 800으로 줄였다 1400으로 되돌린 뒤 다시 펼칩니다.

그리는 값은 바뀌지 않아(접힌 동안의 기억과 다시 그리기 요청만 바뀜) 캡처는 다시 찍지 않았습니다. 3절의 이유는 이미 있던 `after-02-editor-ts`를 `compare.py`로 다시 재어 적었습니다.

| 명령(수정 뒤) | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection`(필터 없음) | 1,363개 통과, 실패 0(새 검사 4개) |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings`, 같은 인자의 `cargo check` | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 종료 0 |
| 앱 lib `shell tab split sidebar slot drag divider explorer_view zen auxiliary string_audit project_rail markdown button` `--test-threads=2`, 휴지통 검사 3개 제외 | 250개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

수정 뒤에 다시 돌리지 않은 것: 앱 통합 검사, 앱의 `--features inspection` 검사, 8절의 나머지 앱 lib 필터. 메인의 병합 게이트에서 함께 확인합니다.
