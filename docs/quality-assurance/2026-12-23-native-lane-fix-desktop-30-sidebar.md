# fix-desktop-30 sidebar: 탐색기·검색·outline·Problems의 화면 차이

> 작성일: 2026-12-23 · lane `fix-desktop-30` 1/2 · 기준 커밋 `edb2c057`(fix-desktop-26 병합 뒤)
> 원본: `old-taide`(v0.3.0). 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-30-sidebar.md`
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-30/{shots,compare}`(저장소 밖, `before-*`가 고치기 전, `x-*`는 배율 2).

## 1. 다음 묶음(git)과 다른 lane이 쓰는 것

| 하는 일 | 이름 | 비고 |
| --- | --- | --- |
| `tabular-nums` 숫자 | `file_group_header::TabularText::new(ui, text, font, line_height, color)`의 `.width`와 `.paint(painter, left_center)` | 숫자마다 `0`의 폭을 씀. egui는 글꼴 기능을 켤 수 없음 |
| WebKit이 배치하는 `text-xs` 줄 높이 | `file_group_header::TEXT_XS_LINE_HEIGHT`(15.984375) | 3절. 줄이 여러 개 쌓이는 화면에서만 필요 |
| 파일 머리 행의 초점 색 | `file_group_header::Colors::focus` | `app.focusBorder`를 넘김 |

## 2. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| sidebarPanels-2 | fixed | `UI/explorer-toolbar.rs`, `UI/explorer.rs` | UI `탐색기_도구_버튼은_원본_toolbar_button_class처럼_…` |
| sidebarPanels-3 | fixed(오류 때 빨간 테두리는 정정대로 넣지 않음) | `UI/explorer.rs` `RenameDraft::show` | UI `이름_입력_행은_…`, `이름_입력은_초점이_없으면_…` |
| sidebarPanels-4 | fixed | `UI/search-panel.rs` `input`, `UI/explorer.rs` | UI `검색_입력의_안내_글과_글은_…`, `이름_입력_행은_…` |
| sidebarPanels-5 | refuted(원본 결함, 5절) | 없음 | |
| sidebarPanels-6 | partial(코드는 고침. 원본·native 캡처가 모두 없음, 12절) | `UI/search-panel.rs` `status_line` | UI `잘린_결과_안내는_…` |
| sidebarPanels-7 | partial(버튼 모양은 원본 캡처가 없어 확인하지 못했고, 누르고 있을 때의 연속 증감은 없음, 5절·12절) | `UI/search-panel.rs` `take_step` `stepper` | UI `컨텍스트_줄_수는_…`, `컨텍스트_줄_수의_라벨_글을_…` |
| sidebarPanels-8 | fixed | `UI/symbol-outline.rs` | UI `고른_심볼_행도_…` |
| sidebarPanels-9 | fixed | `UI/search-panel.rs` | UI `비활성_모두_바꾸기_버튼도_…` |
| sidebarPanels-10 | refuted(메인 채택 결정, 5절) | 없음 | |
| sidebarPanels-11 | fixed(`leading_label`은 그대로 두고 탐색기에서만 끔) | `UI/explorer.rs` | UI `긴_파일_이름은_…` |
| sidebarPanels-12, -13 | partial(코드는 고치고 native 캡처로 확인. 원본 캡처가 없어 화면 비교가 남음, 12절) | `UI/editor-problems.rs` | UI `tests/editor-display.rs` `문제_위젯은_…` |
| sidebarPanels-14, -15 | fixed | `APP/problems.rs` | 앱 `problems_머리_아래_선은_…` |
| sidebarPanels-16, -23 | fixed | `UI/search-panel.rs` `Field` | UI `검색_입력의_안내_글과_글은_…`, `검색_입력_상자는_…` |
| sidebarPanels-17 | fixed | `UI/explorer.rs` | UI `긴_파일_이름은_…` |
| sidebarPanels-18 | fixed(화살표만. 행 hover 색의 전환은 메인 결정으로 넣지 않음) | `UI/search-panel.rs` `replace_arrow_angle` | UI `바꾸기_화살표는_…` |
| sidebarPanels-19 | fixed | `UI/search-panel.rs` | UI `검색_중_회전_표시는_…` |
| sidebarPanels-20 | fixed | `UI/explorer-toolbar.rs` | UI `탐색기_도구_버튼은_…`(lucide 그림 16px) |
| sidebarPanels-21 | refuted(5절) | 없음 | 기존 UI `outline은_untitled_키에서_파일경로없이_트리를_표시하고_…` |
| sidebarPanels-22 | fixed | `UI/search-results.rs`, `UI/file-group-header.rs`, `UI/explorer-toolbar.rs`, `APP/problems.rs` | UI `검색_결과_행과_검색_머리_버튼의_…`, `행_hover에만_…`, `탐색기_도구_버튼의_키보드_초점은_…`, 앱 `problems_행과_닫기_버튼의_…` |

캡처와 코드를 보며 새로 찾은 차이입니다.

| id | 차이 | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- | --- |
| seen-1 | 탐색기 머리의 제목과 버튼이 1px 아래. `h-8 border-b`의 내용은 31px인데 32px의 가운데에 둠 | fixed | `UI/explorer.rs` `header` | UI `탐색기_머리_제목과_행_이름과_git_배지는_…` |
| seen-2 | Git 배지 글자가 이름보다 1px 위, 폴더 점의 가장자리가 1px 번짐 | fixed | `UI/explorer.rs` `paint_decoration` | 위와 같음, `git_데코레이션은_…` |
| seen-3 | outline의 이름과 세부 글이 1px 위 | fixed | `UI/symbol-outline.rs` | UI `outline_행의_이름과_세부_글은_…` |
| seen-4 | 검색·바꾸기·제외·이름 입력의 안내 글이 12px이 아니라 13px. `hint_text`는 `.font`를 따르지 않음 | fixed | `UI/search-panel.rs`, `UI/explorer.rs` | -4와 같음 |
| seen-5 | Problems 제목·필터 숫자·행의 글이 1px 위 | fixed | `APP/problems.rs` | 앱 `problems_머리와_행의_글은_…` |
| seen-6 | `tabular-nums` 숫자가 비례폭. 필터 단추가 1마다 2px 좁아 뒤 단추가 밀림(상태바 오류 수, 줄 번호, 개수도 같음) | fixed | `UI/file-group-header.rs` `TabularText`, `UI/search-results.rs`, `APP/problems.rs` | 앱 `problems_필터의_개수는_…`(시스템 글꼴) |
| seen-7 | F8 위젯의 아래 테두리가 9px 아래(원본은 화살표 높이 + 2px을 비움), 단추가 오른쪽으로 1px | fixed | `UI/editor-problems.rs` | `문제_위젯은_…` |
| seen-8 | 검색 머리의 버튼과 Problems 닫기 버튼에 키보드 초점 표시가 없음 | fixed | `UI/search-panel.rs` `paint_focus`, `APP/problems.rs` | -22와 같음 |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/explorer_search.rs`(탐색기·검색·outline), `domains/editor.rs`(검색 편집기 탭, F8 위젯), `problems::Views`(패널과 상태바 단추). 4절의 캡처는 이 경로로 찍었습니다.

## 3. 정한 규칙

- **text-xs의 줄 높이**: Tailwind의 `12px * calc(1 / 0.75)`는 16에 조금 못 미치고 WebKit이 1/64px 단위로 버려 15.984375가 됩니다. 검색 머리처럼 줄이 여러 개 쌓이면 합이 0.05px이 되어 그 아래 글의 baseline이 배율 1에서 한 화소 위로 갑니다(원본 캡처 `07`의 건수 줄과 결과 행). 검색 화면만 이 값을 씁니다. 정수 높이에서 시작하는 Problems·outline·탐색기는 16을 써도 화소가 같습니다. 배율 2에서는 차이가 없습니다.
- **검색 결과 목록의 시작**: egui `ScrollArea`는 내용의 시작을 화소로 반올림합니다. 반올림한 만큼 되돌려 원본의 소수 위치에서 baseline을 계산합니다(`UI/search-results.rs` `pixel_rounding`).
- **증감 버튼**: 원본은 macOS 기본 컨트롤이라 실제 모양을 확인하지 못했습니다. 폭 13px, 라벨과 같은 색(`appSidebar.iconDefault`)의 위·아래 화살표로 그렸습니다. 버튼이나 라벨을 누르면 입력이 초점을 받습니다.
- **범위 밖 파일**: `APP/application-explorer-views-tests.rs`의 기대값 1줄(6절)만 고쳤습니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 rows, cols, ink입니다. 원본 캡처는 초점이 없는 상태로 찍혀 입력 상자의 테두리와 선택 영역이 보이지 않습니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 탐색기 제목 (`02`, 62,68,120,94) | rows=[[76,85]] cols=[[65,71],[72,80],[81,91],[92,99],[100,106],[107,113]] ink=156.3 | rows=[[77,86]] cols=[[65,71],[72,80],[81,91],[92,99],[100,106],[108,114]] ink=159.9 | rows=[[76,85]] cols=[[65,71],[72,80],[81,91],[92,99],[100,106],[108,114]] ink=159.9 |
| Git 배지 M (`02`, 276,274,292,294) | rows=[[280,289]] cols=[[278,287]] ink=33.1 | rows=[[279,288]] cols=[[279,288]] ink=33.7 | rows=[[280,289]] cols=[[279,288]] ink=33.7 |
| 폴더 점 (`02`, 276,140,292,162) | rows=[[149,155]] cols=[[282,288]] ink=28.1 | rows=[[149,155]] cols=[[282,288]] ink=28.9 | rows=[[149,155]] cols=[[282,288]] ink=27.4 |
| 이름 입력 상자 (`60`, 104,226,296,253) | rows=[[235,245]] cols=[[111,122],[123,143],[144,148],[149,155],[156,162]] ink=212.6 | rows=[[230,250]] cols=[[106,296]] ink=778 | rows=[[229,251]] cols=[[106,288]] ink=661.4 |
| 검색 제외 안내 글 (`06`, 96,111,240,132) | rows=[[115,127]] cols=[[101,108],"..",[225,228]] ink=322.5 | rows=[[114,127]] cols=[[100,108],[109,110],[112,121],[123,134],[138,159],[165,168],[169,179],[181,183],[188,194],[195,207],[208,218],[220,227],[228,233],[234,237]] ink=359.5 | rows=[[115,127]] cols=[[101,108],"..",[225,228]] ink=314.8 |
| 검색 질의 상자 (`06`, 72,68,264,104) | rows=[[74,98]] cols=[[73,78],[102,110],[112,121],[122,127],[141,153],[164,171],[172,178],[188,202],[213,225],[231,255]] ink=495 | rows=[[71,101]] cols=[[73,78],[92,260]] ink=785.2 | rows=[[71,101]] cols=[[73,78],[92,260]] ink=771.1 |
| 검색 머리 아래 선 (`07`, 56,157,296,166) | rows=[[163,164]] cols=[[56,296]] ink=240 | rows=[[163,164]] cols=[[56,296]] ink=240 | rows=[[163,164]] cols=[[56,296]] ink=240 |
| 검색 결과 첫 행 (`07`, 118,184,250,204) | rows=[[188,200]] cols=[[120,124],[125,145],[149,157],[158,171],[172,176],[180,186],[190,195]] ink=180.6 | rows=[[188,200]] cols=[[120,131],[132,138],[139,145],[149,157],[158,171],[172,176],[180,187],[191,195]] ink=177.7 | rows=[[188,200]] cols=[[120,131],[132,138],[139,145],[149,157],[158,171],[172,176],[180,187],[191,195]] ink=177.7 |
| 검색 결과 줄 번호 14 (`07`, 90,244,114,264) | rows=[[249,258]] cols=[[98,102],[105,112]] ink=33 | rows=[[249,258]] cols=[[99,103],[105,112]] ink=33.2 | rows=[[249,258]] cols=[[98,102],[105,112]] ink=33.2 |
| Problems 제목 (`04`, 303,660,328,686) | rows=[[667,678]] cols=[[305,325]] ink=74.6 | rows=[[666,677]] cols=[[305,315],[316,325]] ink=72.2 | rows=[[667,678]] cols=[[305,315],[316,325]] ink=72.2 |
| Problems 필터 네 개 (`04`, 332,658,500,684) | rows=[[658,684]] cols=[[332,500]] ink=1075.6 | rows=[[658,684]] cols=[[332,500]] ink=1086.1 | rows=[[658,684]] cols=[[332,500]] ink=1041.8 |
| Problems 머리 아래 선 (`04`, 600,684,800,693) | rows=[[688,689]] cols=[[600,800]] ink=200 | rows=[[691,692]] cols=[[600,800]] ink=200 | rows=[[688,689]] cols=[[600,800]] ink=200 |
| Problems 첫 문제 아이콘 (`04`, 326,711,348,731) | rows=[[713,727]] cols=[[329,343]] ink=59.4 | rows=[[714,728]] cols=[[329,343]] ink=54.5 | rows=[[713,727]] cols=[[329,343]] ink=54.4 |
| Problems 첫 문제 글 (`04`, 350,711,500,731) | rows=[[714,727]] cols=[[351,364],"..",[496,500]] ink=344.8 | rows=[[715,727]] cols=[[351,364],"..",[496,500]] ink=343.4 | rows=[[714,726]] cols=[[351,364],"..",[496,500]] ink=343.4 |
| outline 첫 행 이름 (`09`, 100,66,150,86) | rows=[[70,80]] cols=[[103,109],[110,120],[121,140]] ink=102.2 | rows=[[69,79]] cols=[[103,109],[110,134],[135,140]] ink=102.8 | rows=[[70,80]] cols=[[103,109],[110,134],[135,140]] ink=102.8 |
| 상태바 오류 수 (`05`, 10,878,60,898) | rows=[[883,895]] cols=[[12,24],[29,33],[51,60]] ink=91 | rows=[[880,897]] cols=[[10,37],[49,60]] ink=145 | rows=[[880,897]] cols=[[10,39],[51,60]] ink=144.5 |

- 검색 질의 상자의 rows가 다른 것은 상자 크기가 아니라 초점 테두리입니다. 원본의 테두리(#313244)는 문턱값 아래라 안쪽의 버튼(74~98)만 잡히고, native는 초점을 받아 파란 테두리(71~101)가 잡힙니다. 넓은 상자로 재면 원본도 71~101입니다. 메인이 물은 '입력 높이나 위치'의 차이는 없습니다.
- 이름 입력 상자도 같습니다. 원본 그림에서 상자는 y 229~251, x 106~288이고 고친 뒤와 같습니다(고치기 전 230~250, 오른쪽 296).
- `63-tooltip`의 탐색기 머리 단추 네 개는 결함이 아닙니다. 원본 `file-tree-toolbar.tsx` 20의 `opacity-0 group-hover/explorer:opacity-100` 때문에 사이드바에 포인터가 있을 때만 보이고, 원본 캡처에는 hover가 적용되지 않았습니다. native는 포인터가 사이드바 위에 있었습니다.
- 12px 화살표(탐색기 행, 파일 머리, outline)는 원본의 잉크가 13.6, native가 10.3입니다. 14px 화살표는 13.1과 13.9로 같습니다. 배율 1에서 굵기가 딱 1px인 사선을 CoreGraphics가 더 진하게 그리는 차이로 보고 결함으로 세지 않았습니다.
- 배율 2로 도구 버튼의 hover(`x-toolbar`), 새 파일 입력(`x-create`), 바꾸기 줄(`x-replace`), 검색 편집기(`x-search-editor`), F8 위젯(`x-f8`)을 찍어 보았습니다. 이 화면들은 원본 캡처가 없습니다.
- 캡처를 찍은 뒤 고친 것은 범위 칩의 줄임(아래 7절) 하나이고 위 화면에는 나오지 않습니다.

## 5. 원본과 다르게 둔 점과 이유

- **제외 칸의 바탕(sidebarPanels-5)**: 원본은 `bg-panel-input-background`와 `bg-transparent`가 부딪혀 투명해집니다. 캡처 `06`에서 실제로 투명한 것을 확인했습니다. 검증자의 정정대로 원본 결함으로 보고 질의 칸과 같은 채움을 유지했습니다. 원본 모양을 따르기로 하면 `UI/search-panel.rs`의 제외 상자에서 `paint_box`의 채움만 빼면 됩니다.
- **긴 경로의 줄임표와 개수(sidebarPanels-10)**: 메인 결정. 원본은 캡처 `07`에서 경로가 오른쪽 끝에서 잘리고 개수(14)가 보이지 않습니다.
- **새 파일 탭의 outline 문구(sidebarPanels-21)**: native는 새 파일의 심볼도 트리로 보여 주므로(기존 검사로 확인) 심볼이 없을 때 '이 파일에 심볼이 없습니다'(`outline.empty`)가 '열린 파일이 없습니다'보다 맞습니다.
- **질의 칸의 안내 글**: 기본 폭에서 원본은 '검색0'처럼 글자 중간이 잘리고 native는 줄임표로 끝납니다. fix-desktop-26의 `InputLine`이 정한 모양입니다.
- **행 hover 색의 150ms 전환 없음**: 메인 결정.
- **증감 버튼을 누르고 있을 때**: WebKit은 0.5초 뒤부터 계속 바꾸고 native는 한 번만 바꿉니다. 0~10 범위라 넣지 않았습니다.
- **잘림 안내의 줄바꿈 자리**: 원본은 한글을 음절 사이에서도 끊고 egui는 띄어쓰기에서 끊습니다. 줄 수가 같거나 하나 더 많을 수 있습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| UI `git_데코레이션은_…` | 점이 `Shape::Circle` | 6px 둥근 사각형(`paint_disc`) | 캡처 `02`의 점 가장자리 |
| UI `행_hover와_본문_focus에_…`(이름도 바꿈) | 초점에 hover 바탕 | 초점에 본문 둘레 테두리, 바탕 없음 | `file-group-header.tsx` 24~31(초점 class 없음) |
| UI `머리_영역은_24px_버튼과_…`, `results_body` | 구분선 중심이 머리 끝 | 머리 끝 + 0.5(선이 1px 안쪽에 놓임) | `search-panel.tsx` 140 `border-b` |
| UI `검색_안내와_결과_없음과_…` | 줄 높이가 정확히 16 | 15.984와 0.05 안 | 3절 |
| 앱 `실제_app_탐색기_머리_제목은_…`(git 묶음에서 고침) | 단추 중심이 머리 위에서 16 | 15.5 | 위와 같음. 8절의 필터에 걸리지 않아 실패한 채였음 |
| 앱 `실제_app_사이드바_보기_전환_줄은_…` | 단추 중심이 머리 위에서 16 | 15.5 | `explorer-panel.tsx` 203 `h-8 items-center border-b`, 캡처 `02` |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI 22건(explorer 7, file_group_header 2, search_panel 10, symbol_outline 2, `editor-display` 1), 앱 problems 3건. 구현 뒤 모두 통과했습니다.
- 실패 기록이 없는 검사: `problems_필터의_개수는_…`. 처음에는 egui 기본 글꼴로 썼는데 숫자 폭이 모두 같아 차이가 나지 않았고, 구현 뒤에 시스템 글꼴을 쓰는 검사로 바꿨습니다. 고치기 전의 근거는 캡처 `04`의 단추 간격(원본 39.5, native 37.5)입니다.
- 작업 중 만든 결함과 고친 것: 범위 칩의 글을 공용 함수로 옮기며 `break_anywhere`를 빠뜨려, 띄어쓰기 없는 긴 경로가 'Folder:' 뒤에서 통째로 줄임표가 되었습니다. 검사 `긴_범위_경로는_…`를 써서 실패(폭 51, 기대 276)를 보고 고쳤습니다.
- 라벨을 눌러 초점을 주는 코드는 `TextEdit`이 같은 프레임에 '바깥을 눌렀다'며 초점을 돌려주어 처음에 실패했습니다. 입력을 그린 뒤에 초점을 요청합니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-30`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --quiet --features native-host,inspection`(필터 없음) | 1350개 통과(lib 706), 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `problems explorer search outline symbol status_ string_audit tooltip focus sidebar editor_problems auxiliary` `--test-threads=2`, 휴지통 검사 3개 제외 | 223개 통과 |
| 앱 `--test explorer --test paste-shortcuts` | 27개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

앱 `cargo check`와 통합 검사 두 개는 7절의 범위 칩 수정 전에 실행했습니다. 그 뒤의 앱 lib 검사와 clippy(`--all-targets`)가 같은 코드를 다시 컴파일했습니다. 실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `tests/explorer-delete.rs`(금지), `taide-remote-web`(crate가 지워짐).

## 9. 다른 묶음에 넘기는 것

- `fix-desktop-33`: 참조·정의 목록 창(`UI/editor-locations.rs` 777)도 같은 Monaco zone widget인데 네 변에 테두리를 그리고 아래 빈 칸이 없습니다. 원본은 위아래 테두리만 있습니다(`zoneWidget.js` 293~298). 코드만 보았고 캡처로 비교하지는 않았습니다.
- `fix-desktop-30` git: `TabularText`, `Colors::focus`를 1절처럼 씁니다.

## 10. 사용자 실기

- [ ] 사이드바에 포인터를 올렸을 때 도구 버튼 네 개의 밝기와 hover 바탕(테마 vitesse-dark·vitesse-light에서도 보이는지)
- [ ] 새 파일과 이름 바꾸기 입력의 높이, 글자 크기, 파란 테두리
- [ ] 검색 칸의 여백을 눌러도 입력되는지, 바꾸기 화살표가 부드럽게 도는지
- [ ] 검색 편집기에서 컨텍스트 줄 수를 화살표 키와 버튼으로 바꾸기
- [ ] 편집기에서 F8을 눌렀을 때 문제 위젯의 모양
- [ ] Tab으로 검색 결과와 Problems 행을 옮길 때 테두리가 보이는지

## 11. 테스트 부채

- F8 위젯의 긴 파일 이름: 원본은 이름과 개수가 각각 줄임표로 줄고 native는 오른쪽에서 잘립니다. 전부터 있던 차이이고 좁은 pane에서만 보입니다. 지적이 있으면 확인합니다.
- 바꾸기 화살표를 도는 도중에 다시 누를 때의 속도 곡선은 비교하지 않았습니다.
- 화면 배율이 1이 아닌 정수가 아닌 값(1.5 등)에서의 `pixel_rounding`은 확인하지 않았습니다. 최대 오차는 한 화소입니다.

## 12. 리뷰 반영(2026-12-23)

원본 캡처가 없는 항목을 fixed로 적은 것이 과했습니다. 원본 코드의 값으로 고치고 검사한 것은 그대로이고, 남은 것은 원본 화면과의 비교입니다.

| id | 근거로 가진 것 | 없는 것 |
| --- | --- | --- |
| sidebarPanels-6 | 원본 class의 값, UI 검사 | 원본 캡처, native 캡처(둘 다 찍지 않음) |
| sidebarPanels-7 | `type=number`의 동작, UI 검사, native 캡처 `x-search-editor` | 원본 캡처(macOS 기본 컨트롤의 모양), 연속 증감 |
| sidebarPanels-12, -13 | `zoneWidget.js`·`peekViewWidget`의 값, UI 검사, native 캡처 `x-f8`와 `r-f8-no-minimap` | 원본 캡처 |

F8 위젯은 minimap을 끈 편집기에서 오른쪽 14px이 overview ruler 밑으로 들어가는 회귀가 git 묶음(seen-12)에서 생겨 고쳤습니다. 검사는 UI `minimap을_끈_편집기의_문제_위젯은_…`이고 자세한 기록은 git QA 12절에 있습니다. 이 묶음의 `UI/explorer.rs` `paint_decoration`에 붙인 비공개 문서 주석은 지웠습니다(행의 Git 배지를 그리고 배지의 왼쪽 끝을 돌려주는 함수).
