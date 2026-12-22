# fix-desktop-26 common: 공용 부품과 대화상자의 화면 차이

> 작성일: 2026-12-23 · lane `fix-desktop-26` 2/2 · 기준 커밋 `aae96cd8` + 앞 묶음(foundation)의 미커밋 변경
> 원본: `old-taide`(v0.3.0). 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-26-common.md`
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-26/{shots,compare}`(저장소 밖, `before2-*`가 고치기 전).

## 1. 다음 lane이 쓰는 것

앞 묶음의 표(foundation QA 1절)에 더해지는 것입니다.

| 하는 일 | 이름과 서명 | 쓰는 예 |
| --- | --- | --- |
| 모달이 덮은 화면의 입력 막기 | `modal::cover(ui)` | 셸 진입에서 이미 부름. 화면은 따로 할 일이 없음 |
| 스스로 비활성인 egui 위젯 하나 | `ui_tokens::add_disabled(ui, widget)` | `ui.add_enabled(false, w)` 대신. `add_enabled`는 덮인 화면에서 흐림이 사라짐. `add_enabled_ui(false, ..)`와 `ui_button`은 그대로 써도 됨 |
| 단추 아래에 여는 메뉴 | `ui_menu::dropdown(&trigger, align, \|ui, entries\| ..)` | 누르는 순간 열리고 누른 채 항목에서 놓으면 고름. `Popup::menu`를 만들 필요 없음 |
| 자기 `Popup`을 가진 Radix 메뉴·팝오버의 전환 | `ui_menu::show(popup, \|ui\| ..)` | `popup.show(..)` 대신. 열림 상태는 egui memory(`open_memory`)에 있어야 하고 닫힌 pass에도 불러야 함. breadcrumb가 쓰는 예 |
| Monaco가 그리는 우클릭 메뉴 | `ui_menu::show_monaco_context(popup, is_opening, ..)` | Radix 전환이 없음. 편집기 우클릭, sticky scroll |
| 메뉴 안에서 폭을 직접 정할 때 | `ui_menu::MIN_CONTENT_WIDTH`(118) | `MIN_WIDTH`(128)는 테두리와 안쪽 여백을 포함한 상자 폭 |
| `entries.item`이 아닌 행을 메뉴에 둘 때 | `ui_menu::register_choice(&response)` | 누른 채 끌어 놓아 고르기에 포함 |
| 메뉴를 누르는 검사 | `ui_menu::is_moving(context)` | 거짓이 될 때까지 그린 뒤 좌표를 읽음. 앱 검사는 `project_rail_tests::settle_menus` |
| 동작 줄이기 | `css_motion::set_reduced_motion`(앱이 매 frame), `css_motion::is_reduced_motion` | 메뉴와 `ui_dialog`가 읽음. 새 전환도 같은 값을 읽음 |
| CSS `box-shadow` | `ui_tokens::css_shadow(offset, blur, color)` | `Shadow { blur: 8, .. }` 대신. CSS 값을 그대로 넘김 |
| `rounded-full` 채움 | `ui_tokens::paint_disc(painter, center, radius, fill)` | 작은 원에서 `circle_filled`는 가장자리가 1px 번짐 |
| 꾸밈 없는 라디오 | `ui_radio::show(ui, is_checked, label, TextSize, color)` | 프로젝트 표시 창 |
| Context만 있을 때의 medium 글꼴 | `font_families::medium_in(context)` | toast |

아직 바꾸지 않은 곳: `UI/git-branch.rs`의 브랜치 팝오버와 `UI/theme-color-picker.rs`는 `Popup::show`를 직접 불러 여닫는 전환이 없습니다. 편집기 위젯(`editor-find-widget` `editor-rename` `editor-code-actions`), `ui-card`, `APP/zen.rs`의 그림자는 `css_shadow`를 쓰지 않습니다.

## 2. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| shell-1 | fixed | `APP/application.rs`, `UI/modal.rs` `cover`, `UI/ui-tokens.rs` `add_disabled`, 마크다운 체크박스 3파일, `UI/file-group-header.rs` | 앱 `실제_app은_모달이_떠도_뒤_셸을_원본처럼_불투명하게_…`(팔레트, 시스템 사용량), UI `모달이_덮은_화면에서_활성_버튼은_그대로이고_…` |
| shell-9 | fixed | `UI/welcome.rs` | UI `단축키_설명은_원본처럼_언어를_바꾸면_…` |
| shell-11 | fixed | `UI/toast.rs`, `UI/font-families.rs` | UI `제목과_동작_글은_원본_sonner처럼_medium이고_…` |
| shell-15 | fixed | `UI/project-group-dialog.rs`, `UI/project-display-dialog.rs` `input_label` | UI `이름_글을_누르면_원본_label처럼_…`, `라벨_칸은_원본_label처럼_…` |
| shell-16 | fixed | `UI/ui-radio.rs`(새 파일), `UI/project-display-dialog.rs` | UI `표시_방식_라디오는_원본_캡처처럼_…`, `라디오의_초점_테두리는_…` |
| shell-17 | fixed | `UI/system-usage-view.rs` | UI `묶음_제목은_원본_semibold이고_…` |
| shell-18 | fixed | `UI/command-palette.rs` | UI `작업_실행_목록은_원본_task_runner_dialog처럼_…` |
| shell-22 | fixed | `APP/status-editor.rs`, `UI/system-usage-view.rs` | 앱 `줄임과_늘림_단추는_…`, UI `사용량_행의_hover_배경은_…` |
| shell-24 | fixed | `UI/ui-menu.rs` `dropdown`, 호출부 `UI/shell.rs` 2곳과 `UI/search-panel.rs` | workbench `rail과_탭_줄의_더하기_메뉴는_…`, UI `더하기_메뉴의_단추는_키보드로_…` |
| shell-25 | fixed(리뷰에서 찾은 두 창 회귀를 12절에서 고침) | `UI/ui-menu-motion.rs`(새 파일), `UI/ui-menu.rs`, `APP/breadcrumb-menu.rs` | UI `메뉴는_원본_animate_in처럼_…`, `하위_메뉴도_옆으로_…`, `메뉴의_전환은_동작_줄이기에서_…`, `다른_창이_같은_메뉴를_닫은_채_…`, `두_창이_같은_메뉴를_함께_열어도_…`, 앱 `실제_app_탐색기_빈_곳_메뉴는_…`, `열린_메뉴의_앞이나_뒤_단추를_…` |
| shell-29 | fixed | `UI/project-display-dialog.rs` `swatch_row`(그룹 창과 공용) | UI `고른_색_단추는_원본_ring_offset_1처럼_…` |
| shell-30 | fixed | `APP/status-editor.rs`, `APP/lsp-status.rs`, `UI/status-chord.rs`(닫기 X는 앞 묶음) | 앱 `줄임과_늘림_단추는_…`, `상태_렌더는_원본_문구와_…`, UI `연속_단축키_대기는_…` |
| missed-shell-1 | fixed | `APP/lsp-status.rs` | 앱 `상태_렌더는_원본_문구와_…` |
| settings-15 | partial | 없음(`Lucide::Check`·`ChevronDown`은 앞 묶음에서 준비) | `화면이_함께_쓰는_아이콘은_…` |
| seen-usage-columns | fixed | `UI/system-usage-view.rs` | UI `프로세스_이름과_머리글은_원본처럼_왼쪽_정렬이고_…` |
| seen-display-dialog | fixed | `UI/project-display-dialog.rs`, 그림자는 seen-3 | UI `미리보기_이름과_프로젝트_이름은_…` |

settings-15에 남은 것: 설정 화면(`settings-view.rs` 2곳, `settings-code-view.rs` 1곳)이 직접 그리는 체크와 화살표를 두 아이콘으로 바꾸는 일. 메인 결정대로 설정 lane이 합니다.

### 캡처와 코드에서 새로 찾은 차이

| id | 판정 | 차이와 고친 것 |
| --- | --- | --- |
| seen-1 메뉴 상자의 최소 폭 | fixed | 원본 `min-w-[8rem]`은 border-box라 상자가 128px인데 native는 내용이 128px이라 상자가 138px이었음. `MIN_CONTENT_WIDTH` 118. 검사 UI `메뉴_상자의_최소_폭은_…` |
| seen-2 탭 줄 더하기를 우클릭 | fixed | 더하기 단추의 우클릭 메뉴와 더하기 메뉴가 같은 popup id를 써서 서로의 열림 상태를 읽음. 더하기 메뉴에 자기 id를 줌. 검사 workbench `탭_줄의_더하기를_우클릭하면_…` |
| seen-3 그림자의 번짐 | fixed | CSS는 Gaussian, epaint는 곧은 경사라 같은 숫자를 주면 바깥이 짧음. 가장자리 기울기가 같아지는 1.25배로 옮김(3절). 검사 UI `css_shadow는_…` |
| seen-4 상태바 한글의 baseline | fixed | "시작하는 중", "1행, 1열"의 한글이 라틴 글자보다 1px 위였음. `line_text::Label`로 그림 |
| seen-5 사용량 아이콘의 흐림 | fixed | `Activity` 아이콘이 반 화소 자리에 놓여 흐렸음. 화소에 맞춤 |
| seen-6 동작 줄이기에서의 대화상자 | fixed | 공용 배경의 결정과 달리 `ui_dialog`가 설정을 읽지 않았음. 검사 UI `동작_줄이기에서_대화상자는_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → 셸(`self.shell.show`), 상태바(`status_bar`), 각 대화상자와 메뉴. 4절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 3. 원본 근거와 정한 규칙

- **모달 뒤 화면(shell-1)**: 원본은 `modal-scrim`(`app.shadow`의 50%)만 덮습니다. `cover`는 `disable` 뒤 원래 투명도를 되돌립니다. 검증자가 지적한 `parent_opacity`는 앞 묶음이 `Fade::new`에서 이미 고쳐 `ui-button.rs`는 바꾸지 않았고, 네 variant와 두 그리기 방식에서 덮기 전후의 글자색이 같은지 검사합니다. egui의 `Ui::add_enabled(false, ..)`는 이미 비활성인 `Ui` 안에서 흐림을 곱하지 않으므로 마크다운 미리보기의 체크박스를 `add_disabled`로 바꿨습니다. 검색 결과 묶음의 체크박스는 `response.enabled()`로 흐림을 정해 모달 중에만 흐려지게 되므로 항상 활성으로 그립니다(원본 `Checkbox`에 disabled 없음).
- **라디오(shell-16)**: 캡처 `66`의 화소에서 읽었습니다. 고르지 않은 것은 바깥 1px이 검정 50%, 다음 1px이 `#b8b8b8`, 안쪽이 흰색입니다. 고른 것은 `#f3f3f3` 원과 가운데 지름 4px의 `#252525` 점입니다. 상자 12px, 글과 6px, 항목 사이 16px. `color-scheme`이 없으므로 밝은 테마도 같은 색으로 봅니다(밝은 테마 캡처는 없음).
- **메뉴를 여는 시점(shell-24)**: `@radix-ui/react-dropdown-menu` `index.mjs` 77의 `pointerdown`. 주 버튼이고 ctrl이 눌리지 않았을 때만 엽니다. 누른 채 항목으로 옮기면 초점이 따라가고 놓으면 고릅니다(`react-menu` `MenuItem` `pointerup`). 메뉴가 열려 있을 때 단추를 누르면 닫기만 합니다.
- **전환(shell-25)**: `dropdown-menu.tsx` 28, `context-menu.tsx`의 `animate-in`/`animate-out`. 열 때 150ms `ease`로 투명도 0→1, 크기 95%→100%, 열린 쪽에서 8px. 닫을 때 150ms로 1→0, 100%→95%, 미끄러짐 없음. 기준점은 Radix `transform-origin`처럼 단추 쪽 모서리입니다. 닫히는 메뉴는 마지막 모습만 그리고 입력을 받지 않습니다. 열린 채 주인이 그려지지 않으면(오류 경계, 화면 제거) React의 unmount처럼 바로 없어집니다.
- **제자리에서 놓기**: 메뉴가 포인터 밑으로 미끄러져 들어오는 동안 우클릭을 놓으면 그 항목이 골라질 수 있습니다. 누른 자리에서 6px(egui `max_click_dist`) 넘게 옮겼을 때만 놓기로 고릅니다. 원본도 같은 순간에 고를 수 있지만 분명히 틀린 동작이라 재현하지 않았습니다.
- **그림자(seen-3)**: 캡처 `66`의 오른쪽 가장자리에서 바깥으로 0·2·4·8·12·18px의 빨강 값이 원본 13·14·15·16·17·17(16진수), 고치기 전 13·14·15·17·18·18, 고친 뒤 13·14·15·16·17·18입니다. 경사 하나로는 Gaussian의 긴 꼬리를 그릴 수 없어 그 바깥은 1단계 밝습니다.
- **사용량 표**: `system-usage-modal.tsx` 41-77. 머리글과 묶음 제목은 10px에 줄 높이 15px(줄 높이 class가 없어 `body`의 1.5를 물려받음), 행은 12/16에 위아래 4px, 묶음 사이 12px, 제목과 행 사이 4px. `tracking-wide`는 마지막 글자 뒤에도 붙으므로 오른쪽 정렬한 머리글을 0.25px 당깁니다.
- **상태바 글**: 11px 글에 줄 높이 16.5px을 주면 epaint가 17px로 반올림해 글이 원본보다 1px 위로 갔습니다. 줄 높이 없이 `line_text`로 그리면 원본과 행이 같습니다.
- **웰컴 단축키(shell-9)**: 언어 id가 아니라 문구를 비교합니다. 사용자가 같은 언어의 문구 파일을 고쳐 다시 읽어도 바뀝니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 값입니다. cols는 열이 5개 이상이면 첫 열과 마지막 열만 적었습니다. "고치기 전"은 앞 묶음까지 반영한 상태입니다.

| 자리(캡처, 상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 사용량 머리글 이름 열 (`64`, 380,192,480,212) | rows=[[197,206]], cols=[[401,409], [410,418], [419,427], [428,436]], ink=79.9 | rows=[], cols=[], ink=0 | rows=[[197,206]], cols=[[401,409], [410,418], [419,427], [428,436]], ink=84 |
| 사용량 머리글 CPU (`64`, 870,192,920,212) | rows=[[198,205]], cols=[[885,892], [893,899], [900,906]], ink=46 | rows=[[199,206]], cols=[[886,893], [894,899], [900,906]], ink=40.2 | rows=[[198,205]], cols=[[885,892], [893,899], [900,906]], ink=40.5 |
| 사용량 1행 메모리 (`64`, 930,244,1000,268) | rows=[[252,261]], cols=[[951,955], [984,991]], ink=118.4 | rows=[[249,258]], cols=[[952,958], [984,991]], ink=116.5 | rows=[[252,261]], cols=[[952,958], [984,991]], ink=116.5 |
| 라디오, 고르지 않음 (`66`, 466,372,484,391) | rows=[[376,386]], cols=[[470,480]], ink=70.8 | rows=[[374,390]], cols=[[468,484]], ink=97.1 | rows=[[376,386]], cols=[[470,480]], ink=69.2 |
| 라디오, 고름 (`66`, 620,372,638,391) | rows=[[375,387]], cols=[[623,635]], ink=102.5 | rows=[[372,391]], cols=[[620,638]], ink=46.2 | rows=[[375,387]], cols=[[623,635]], ink=100.8 |
| 색 단추 (`66`, 466,428,494,458) | rows=[[430,452]], cols=[[469,493]], ink=389.4 | rows=[[428,458]], cols=[[466,494]], ink=416.8 | rows=[[429,453]], cols=[[469,493]], ink=387.2 |
| 미리보기 이름 (`66`, 466,472,514,502) | rows=[[483,494]], cols=[[470,475], [508,509]], ink=107.7 | rows=[[472,483]], cols=[[470,475], [508,510]], ink=105 | rows=[[484,495]], cols=[[470,475], [508,510]], ink=104.4 |
| 프로젝트 이름 (`66`, 570,478,620,504) | rows=[[483,495]], cols=[[575,580], [608,615]], ink=110 | rows=[[484,496]], cols=[[575,581], [609,615]], ink=109.8 | rows=[[484,496]], cols=[[575,581], [609,615]], ink=109.8 |
| 새 탭 메뉴 상자 (`58`, 1200,68,1400,142) | rows=[[68,132], [136,137], [139,142]], cols=[[1200,1262], [1268,1269], [1274,1390], [1395,1400]], ink=754.4 | rows=[[69,131], [136,142]], cols=[[1200,1255], [1258,1259], [1264,1390], [1395,1400]], ink=633.9 | rows=[[69,131], [136,142]], cols=[[1200,1264], [1268,1269], [1274,1390], [1395,1400]], ink=674.1 |
| 상태바 줄임 (`02`, 1244,880,1262,897) | rows=[[888,890]], cols=[[1248,1256]], ink=16 | rows=[[888,889]], cols=[[1248,1256]], ink=8 | rows=[[888,890]], cols=[[1248,1256]], ink=15.5 |
| 상태바 늘림 (`02`, 1288,880,1306,897) | rows=[[885,893]], cols=[[1292,1300]], ink=20 | rows=[[885,892]], cols=[[1292,1300]], ink=14 | rows=[[885,893]], cols=[[1292,1300]], ink=19.4 |
| 상태바 LSP 아이콘 (`02`, 48,880,66,897) | rows=[[883,895]], cols=[[51,63]], ink=45.2 | rows=[[882,895]], cols=[[51,63]], ink=43 | rows=[[883,895]], cols=[[51,63]], ink=39.1 |
| 상태바 IDE 문구 (`02`, 134,880,200,897) | rows=[[884,894]], cols=[[134,140], [191,193]], ink=124.6 | rows=[[883,893]], cols=[[134,138], [189,191]], ink=118 | rows=[[884,894]], cols=[[134,138], [189,191]], ink=117.7 |
| 상태바 커서 위치 (`02`, 1020,880,1070,897) | rows=[[884,895]], cols=[[1027,1031], [1056,1065]], ink=90.2 | rows=[[883,895]], cols=[[1027,1031], [1053,1062]], ink=95.5 | rows=[[884,895]], cols=[[1027,1031], [1053,1062]], ink=95 |
| 팔레트 뒤 편집기 4행 (`45`, 346,162,470,176) | rows=[[162,174]], cols=[[364,370], [446,449]], ink=169.9 | rows=[[163,176]], cols=[[363,369], [442,445]], ink=179.6 | rows=[[163,176]], cols=[[363,369], [442,445]], ink=179.2 |

- `45`에서 편집기 글자의 밝기(peak)는 원본 146.3, 고치기 전 73, 고친 뒤 145.3이고 줄 번호는 65.3, 33.3, 66.7입니다. 행이 1~2px 아래인 것은 편집기 본문의 자리입니다(8절).
- 사용량 창의 묶음 제목은 원본과 같이 x 393에서 시작하고 행의 이름은 401에서 시작합니다. 행의 글자 y는 메인이 준 원본 값 252·306·361·385·409와 같은 칸에 놓입니다(`64` 비교 그림).
- 상태바 숫자와 LSP 개수는 두 앱의 상태가 달라 폭과 잉크가 다릅니다. `58`의 잉크 차이는 항목 아이콘이 없는 것(사용자 결정)입니다.
- 색 단추는 바깥 테두리의 옅은 1px이 문턱값을 넘어 행이 1px씩 넓게 잡힙니다. 12배로 확대한 그림에서 채움과 테두리의 자리는 같습니다.
- 배율 2로 `66`, `58`, `64`를 찍어 라디오, 색 단추, 표의 선명도를 보았습니다(`x2-*`).

## 5. 원본과 다르게 둔 점과 이유

- 프로젝트 표시 창의 '미리보기'와 프로젝트 이름이 배율 1에서 1px 아래입니다(484 대 483). 원본의 `text-xs` 줄 높이가 15.98px이 되어 앞줄들에서 모인 0.02px 때문에 WebKit이 baseline을 한 화소 위로 내리는 것으로 봅니다. 배율 2에서는 많아야 0.5px입니다.
- 사용량 표와 상태바의 `tabular-nums`는 egui가 글꼴 기능을 고를 수 없어 비례폭 숫자입니다. 오른쪽 정렬이라 끝은 맞습니다.
- 닫히는 150ms 동안 원본의 메뉴 상자는 그 자리의 누름을 막고 native는 뒤로 통과시킵니다.
- 메뉴가 열린 채 바깥의 다른 단추를 누르면 원본은 메뉴만 닫고 native는 그 단추도 눌립니다. 전부터 있던 차이입니다. 더하기 메뉴의 단추만 원본처럼 닫기만 합니다.
- 더하기 메뉴를 키보드로 열 때 원본은 아래 화살표로도 열고 첫 항목에 초점을 줍니다. native는 Enter·Space만 받고 초점은 메뉴 상자에 있습니다. 전부터 있던 차이이고 finding에 없어 바꾸지 않았습니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| UI `구분선과_label과_틀은_…`, `틀은_popover_배경과_…`, `전환이_없는_레이어는_…`, `keybinding_modal_frame은_…`, workbench의 테마 `visuals` 검사 | 그림자 blur 8, 24 | `css_shadow`가 옮긴 10, 30 | `global.css` 348-354와 캡처 `66`·`58`의 화소 |
| 앱 `상태_렌더는_원본_문구와_…` | 원 1개와 선 | lucide `CircleCheck`·`CircleX` | `status-bar.tsx` 118 |
| 앱 `chord_status는_원본문구와_…` | 점 9개 | lucide `Keyboard` | `status-bar.tsx` 148 |
| UI `누름에_연_메뉴는_…` | `OpeningPress::pressed()` | 누른 버튼과 자리를 가짐 | 동작은 같음 |

기대값은 그대로이고 메뉴가 움직이는 동안 좌표를 읽던 검사는 전환이 끝난 뒤 읽도록 고쳤습니다: UI `explorer-tests` 1건과 `ui-menu-tests` 1건, workbench 4건(`MENU_SETTLE_SECONDS`), 앱 `project_rail_tests` `tab_menu_tests` `auxiliary_window_tests` `explorer_search_tests` `git::diff_tests`의 메뉴 도우미, 통합 검사 `explorer.rs` `explorer-delete.rs`. 앱 `실제_app_탐색기_삭제_확인은_…`은 알림이 다 열렸는지를 창 배경색으로 가렸는데, 이제 흐려지지 않는 셸에 같은 색 상자가 있어 전환이 끝났는지로 가립니다.

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 2절의 UI 검사 가운데 welcome, toast, 두 이름 글, 라디오 2개, 미리보기, 색 고리, 사용량 3개, 작업 실행, 메뉴 전환, workbench의 더하기 메뉴, 앱 3개(모달 뒤 셸, -/+, LSP 아이콘).
- 새 함수와 함께 써서 실패 기록이 없는 검사: 하위 메뉴 전환, 동작 줄이기 2개, 메뉴 최소 폭(근거는 캡처 `58`), 더하기 우클릭, 키보드로 열기, 덮인 화면의 버튼, `css_shadow`, 연속 단축키 아이콘.
- 작업 중 만든 결함과 고친 것: toast 배치가 글꼴 잠금 안에서 글꼴 목록을 다시 물어 'Deadlock?'으로 실패(잠금 밖에서 먼저 구함), 오류 경계가 잡은 영역의 메뉴가 흐려지며 남음(`error_boundary`가 `ui_menu::unmount`를 부름), 닫힌 보조 창의 메뉴 기록이 남아 움직이는 중으로 보임(없어진 창의 기록을 지움).

## 8. 다른 묶음에 넘기는 것

- 편집기: 본문 글자가 원본보다 1~2px 아래입니다(`45`, 346,162: 원본 rows 162~174, native 163~176). `APP/breadcrumb-menu.rs`의 단추는 뗄 때 열립니다(원본은 `DropdownMenuTrigger`라 누를 때).
- Git·설정: 1절의 '아직 바꾸지 않은 곳'의 팝오버 전환.
- 설정: settings-15의 적용.

## 9. 검증

target은 `TAIDE-lanes/targets/fix-desktop-26`, 모두 `--locked --offline`입니다. 12절의 리뷰 반영까지 끝난 마지막 코드에서 다시 실행한 결과입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1,295개 통과, 실패 0 |
| UI(`native-host,inspection`)·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| 앱 lib `dialog menu toast tooltip palette button presentation theme status_ problems focus error_boundary widget_foundation 시스템_ui_글꼴 string_audit system_usage usage welcome layout snippet settings keybinding project modal` `--test-threads=2` | 350개 통과 |
| 앱 lib `menu rail tab_ explorer git_ branch terminal_ breadcrumb search open_default auxiliary editor_context modal dialog` `--test-threads=2`, 휴지통 검사 3개 제외 | 376개 통과 |
| 앱 `--test explorer` | 25개 통과 |
| 앱 `--test terminal-host -- terminal_menu` | 18개 통과 |
| 앱 `cargo check --all-targets --features inspection` | 종료 0 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `tests/explorer-delete.rs`(lane 규칙으로 금지, 메뉴 대기 3줄을 더하고 컴파일만 확인), UI `snippet_` 검사(worktree에 `node_modules` 없음), `taide-remote-web` wasm check(crate가 지워짐).

## 10. 사용자 실기

- [ ] ⌘P를 눌렀을 때 뒤 화면의 글자가 흐려지지 않고 전체가 살짝 어두워지는지(밝은 테마도)
- [ ] rail과 탭 줄의 더하기를 누르는 순간 메뉴가 열리고, 누른 채 항목으로 끌어 놓으면 그 항목이 실행되는지
- [ ] 메뉴가 커지며 나타나고 흐려지며 사라지는 속도가 원본과 같아 보이는지
- [ ] 빠르게 우클릭했다 놓아도 항목이 골라지지 않는지
- [ ] 탭을 새 창으로 분리해 두 창에 같은 프로젝트의 파일 트리가 보일 때, 각 창의 트리 아래 빈 곳을 우클릭하면 메뉴가 보이는지
- [ ] 프로젝트 표시 창의 라디오와 고른 색의 흰 고리
- [ ] 설정에서 언어를 바꾼 뒤 환영 화면의 단축키 설명

## 11. 테스트 부채

- 전환 도중의 화면은 캡처로 비교하지 않았습니다. 원본 캡처가 정지 화면뿐이라 Motion의 값(원본 CSS에서 계산한 곡선)과 비교하는 검사로 대신했습니다. 속도가 다르다는 지적이 있으면 원본을 녹화해 비교합니다.
- `show_submenu`는 egui의 자체 fade를 끄려고 하위 메뉴를 그리는 동안 전역 style의 `animation_time`을 0으로 바꿨다 되돌립니다. egui가 하위 메뉴의 fade를 끄는 설정을 주면 바꿉니다.
- 밝은 테마의 라디오 색과 그림자는 원본 캡처가 없어 어두운 테마의 값으로 정했습니다. 밝은 테마의 대화상자가 지적되면 원본을 찍어 확인합니다.
- 하위 메뉴의 키보드 상태(`Menu::submenu`의 `Level`)는 창을 구분하지 않습니다. 두 창에서 같은 하위 메뉴를 동시에 펼쳐 둘 때만 서로 영향을 주며 검사하지 않았습니다. 그런 지적이 있으면 `content`처럼 창을 key에 넣습니다.

## 12. 리뷰 반영(2026-12-23)

### 차단: shell-25, 다른 창이 메뉴의 전환을 되돌림

실제 결함입니다. 전환 기록의 key가 popup id 하나라, 두 창이 같은 id를 쓰면 메뉴를 열지 않은 창이 매 pass 열린 창의 기록을 '닫힘'으로 바꾸고 다음 pass의 전환이 0초부터 다시 시작했습니다. 탐색기의 빈 곳 메뉴(`("native-tree-blank", project)`)가 메인 창과 보조 창에서 같은 id입니다.

| 고친 것 | 파일 | 내용 |
| --- | --- | --- |
| 전환 기록 | `UI/ui-menu-motion.rs` | key를 `(ViewportId, Id)`로 바꿈. `present`·`close`·`forget`·`unmount`·`close_with_parents`가 자기 창의 기록만 읽고 바꿈 |
| 레이어 변환 | `UI/ui-menu-motion.rs` | egui는 레이어 변환(`Memory::to_global`)을 모든 창에 하나만 둡니다. key만 나눴을 때 두 창의 메뉴가 함께 움직이면 한 창이 다른 창의 변환으로 그려졌습니다. 기록에 변환을 두고 각 창의 입력 전(`input_hook`)과 pass 끝(`on_end_pass`)에 자기 것을 다시 놓음 |
| seen-7 메뉴의 키보드 초점 | `UI/ui-menu.rs` `content` | 전환 전부터 있던 결함. 메뉴를 마지막으로 보인 pass 번호를 창 구분 없이 저장해, 메인 창에서 닫은 메뉴를 pass 번호가 더 작은 보조 창에서 열면 '이미 열려 있음'으로 보고 초점을 주지 않음. 저장 key에 창을 넣음 |

실패 기록(UI `ui_menu::`, `ui-menu-tests.rs`):

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `다른_창이_같은_메뉴를_닫은_채_그려도_연_창의_메뉴는_끝까지_나타나고_다시_그리기를_멈춘다` | 어느 창에서 열어도 0.5초 뒤 채움 `#00_00_00_00`(기대 `#1B_1B_1B_FF`), 다시 그리기 요청이 계속됨 | 통과 |
| `두_창이_같은_메뉴를_함께_열어도_각_창의_전환은_자기_모양과_자리를_지킨다` | 상자 왼쪽 199.9(기대 201.4). key만 나눴을 때도 198.6으로 실패 | 통과 |
| `한_창에서_닫은_메뉴를_다른_창에서_열어도_그_창의_메뉴_내용이_focus를_받는다` | 보조 창의 초점 없음 | 통과 |

실제 앱 경로는 앱 `실제_app_탐색기_빈_곳_메뉴는_메인_창과_보조_창이_같은_프로젝트를_보여도_연_창에서_끝까지_나타난다`가 확인합니다. `NativeApplication`에서 두 창의 탐색기를 모두 띄우고 메인, 보조, 메인 순서로 빈 곳을 우클릭해 메뉴가 멈추고 다른 창에는 보이지 않으며 Escape로 사라지는 것을 봅니다. 고친 뒤에 쓴 검사라 앱에서의 실패 기록은 없습니다.

### 비차단

| 지적 | 결과 |
| --- | --- |
| 모달 검사가 가림막만으로도 통과함 | 앱 `실제_app은_모달이_떠도_…`에 단언을 더함. 모달 전에 누를 수 있던 셸의 접근성 노드가 팔레트와 시스템 사용량 창이 뜬 동안 모두 비활성이고, 팔레트를 닫으면 같은 노드가 돌아옴. Enter를 직접 보내지 않은 것은 막기가 빠졌을 때 '폴더 열기'가 실제 OS 대화상자를 띄우기 때문 |
| breadcrumb가 닫힌 pass에 `ui_menu::show`를 부르지 않음 | 고침. 열린 메뉴보다 앞쪽 단추를 누를 때도 닫는 전환을 그림. 앱 `열린_메뉴의_앞이나_뒤_단추를_눌러_다른_메뉴를_열면_…`(고치기 전 앞쪽 방향에서 실패, 고친 뒤 두 방향 모두 통과) |
| `ui-menu-tests.rs`에 창이 둘인 검사가 없음 | 위 3개 |
| 결정 문서 9절 7번의 상태 | '해결'로 고침 |

모양은 바뀌지 않아 4절의 캡처는 다시 찍지 않았습니다.
