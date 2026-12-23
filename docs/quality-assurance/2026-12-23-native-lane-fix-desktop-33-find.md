# fix-desktop-33 find: 찾기·바꾸기 창

> 작성일: 2026-12-23 · lane `fix-desktop-33` 2/4 · 기준 커밋 `edb2c057`(앞 묶음 core의 미커밋 변경 위에서 작업)
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`. Monaco는 `node_modules/monaco-editor/esm/vs` 아래의 파일입니다.
> 캡처와 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-33/{shots,compare,scenarios}`(저장소 밖). `f1`~`f7`이 고친 뒤이고, 고치기 전은 `parity/shots/native/46-find-replace`입니다.

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| editorWidgets-1 | fixed | `UI/editor-find-widget.rs`, `APP/domains/editor.rs` `editor-locations.rs` | 앱 `실제_app의_찾기_창은_원본처럼_스크롤바_두_개와_minimap만큼_왼쪽에_놓인다` |
| editorWidgets-2 | fixed | `UI/editor-find-widget.rs` | UI `찾기_창의_입력_글과_안내_글은_…` |
| editorMarks-1 | fixed | `UI/editor-find-widget.rs` `make_room`, `UI/editor-find.rs`, `APP/domains/editor.rs` `editor-locations.rs`, `ED/display-layout.rs`, `UI/editor-code-lenses.rs` | 앱 `…문서_맨_위에서_열어도_…` `…스크롤한_자리에서_…` `…창_뒤에_가려질_선택이면_…` `…분할된_칸에서_찾기를_열면_…` `…peek_안_찾기_창도_…` `…편집기_위에_떠서_…`, UI `찾기_창의_빈_구역은_첫_줄의_lens보다_…`, editor crate `줄_위_zone을_더하면_…` |
| editorWidgets-5 | fixed | `UI/editor-find-widget.rs` | UI `찾기_창은_원본처럼_모서리가_직각이고_…` |
| editorWidgets-6 | fixed | `UI/editor-find-widget.rs` | UI `찾기_창의_입력_칸과_단추는_…` |
| editorWidgets-7 | fixed | `UI/editor-find-widget.rs` | UI `찾기_창은_원본처럼_모서리가_직각이고_…` |
| editorWidgets-20 | fixed | `UI/editor-find-widget.rs` | UI `선택_영역에서_찾기는_…` |
| editorWidgets-21 | fixed | `UI/editor-find.rs` `FindCommand::shortcut`, `UI/editor-find-widget.rs` | 앱 `…툴팁에_단축키를_붙이고_…`, UI `찾기_단추의_단축키는_…` |
| editorWidgets-25 | fixed | `APP/presentation-refresh.rs`, `UI/editor-find-widget.rs` | 앱 `…툴팁에_단축키를_붙이고_비활성이면_monaco_기본_회색이다` |
| editorWidgets-26 | fixed | `UI/editor-find-widget.rs` | UI `찾기_창을_닫은_채_옵션을_바꾸면_…`, 앱 `…옵션_단축키를_누르면_…` |
| editorWidgets-27 | fixed | `UI/editor-find-widget.rs` `slide` | 앱 `…200ms_동안_위에서_내려오고_…` |
| editorMarks-7 | fixed | `UI/editor-find.rs`, `APP/presentation-refresh.rs` | 앱 `실제_app에서_다음_일치로_가면_…`, UI `현재_일치는_…` `다음_줄의_처음에서_끝나는_일치는_…` |
| editorMarks-17 | fixed | `UI/editor-find.rs` | UI `현재_일치는_원본처럼_찾기_색_한_겹만_칠하고_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/editor.rs`의 `show_document` → `editor_find_widget::input` → `paint` → `make_room` → `NativeEditor::show_request_bounded`. peek는 `APP/editor-locations.rs`가 같은 순서로 부릅니다. 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

버그 문서: `docs/bug/2026-12-23-native-find-shortcuts-dropped.md`(아래 seen-1).

## 2. 원본 근거와 정한 규칙

### 자리와 크기

`editor/contrib/find/browser/findWidget.css`, `base/browser/ui/{toggle,findinput,inputbox}`의 CSS에서 계산하고 캡처로 확인했습니다. 창의 왼쪽 위를 (0, 0)으로 쓴 값입니다.

| 부분 | 값 |
| --- | --- |
| 창 | 폭 419, 높이 33(바꾸기 줄이 있으면 62), 위 여백 4, 오른쪽 여백 `2 x 14 + minimap 폭` |
| 입력 칸 | x 27~255, y 4~29와 32~57, 모서리 4. 글은 왼쪽 7, 줄 높이 19 |
| 개수 문구 | x 260에서 왼쪽 정렬, 줄 높이 23 |
| 이전·다음, 바꾸기·모두 바꾸기, 닫기 | 16x16, 모서리 5 |
| 선택 영역에서 찾기 | 22x22, 모서리 5. 글리프는 14px 안쪽 칸의 왼쪽 위에서 시작해 1px 오른쪽 아래 |
| 옵션 토글 | 20x20, 간격 22, 모서리 3 |
| 옵션 상자 | 66x20, 편집기 위쪽에 붙음 |

- 전역 CSS와의 관계: `old-taide/src`에 `cornerRadius`나 `shadow-lg`를 정의한 곳이 없어 창 모서리는 0, 그림자는 없습니다. Tailwind `preflight`의 `border-box` 때문에 단추 16x16은 안쪽 여백을 포함합니다.
- 펼치기 단추의 아래 끝은 창 아래에서 3px입니다. CSS 계산으로는 5px인데, 캡처에서 화살표가 1px 아래라 캡처를 따랐습니다.
- 옵션 상자의 세로 자리는 finding과 다릅니다. `findOptionsWidget.js`가 `top: 10px`을 주지만 `overlayWidgets.js` 129가 그릴 때 `setTop(0)`으로 덮습니다. 원본 캡처는 없습니다.
- 소수 좌표에 놓이는 글리프는 브라우저처럼 0.5를 올림해 화면 화소에 맞춥니다.

### 본문을 밀지 않기(editorMarks-1)

- 창은 편집기와 같은 순서의 egui 층(`set_sublayer`)에 그려 본문 위에 뜹니다. 누름과 휠은 본문에 가지 않습니다.
- `make_room`이 첫 줄 위에 창 높이만큼의 빈 구역을 두고 스크롤 값을 같은 만큼 옮깁니다. 여닫을 때, 바꾸기 줄을 펼치고 접을 때, 검색어가 여러 줄이 될 때 같습니다.
- 문서 맨 위에서도 줄은 제자리입니다. 빈 구역은 위로 스크롤하면 보이고, 그때 첫 줄이 창 아래로 내려옵니다. 원본 캡처 `46`에서 1행이 움직이지 않은 것과 같습니다.
- 선택이 창에 가려질 자리이거나 여러 줄이면 스크롤을 옮기지 않아 줄이 창 아래로 내려갑니다(`findWidget.js` 444-468).
- 첫 줄에 code lens가 있으면 빈 구역이 lens보다 위입니다. 기존 배치 함수는 나중에 놓은 구역이 앞의 구역을 지워서 `VerticalLayout::with_more_before_zones`를 더했습니다.

### 현재 일치

원본은 다음·이전으로 옮겼거나 검색어를 쳐서 고른 일치만 현재 일치로 칠합니다(`findDecorations.js` `setCurrentFindMatch`). 낱말을 고른 채 찾기를 열었을 때 native는 그 낱말을 현재 일치 색으로 칠하고 있었습니다. 이번에 원본과 맞췄고, 줄 띠도 같은 조건을 씁니다.

### 툴팁의 단축키

`_keybindingLabelFor`는 그 명령에 마지막으로 등록된 키를 씁니다(`keybindingResolver.js` `lookupPrimaryKeybinding`). 그래서 다음 일치는 ⌘G가 아니라 Enter입니다. 단축키 편집기에서 다시 배정하거나 지운 명령은 그 결과를 따릅니다.

## 3. 새로 찾아 함께 고친 것

| id | 내용 |
| --- | --- |
| seen-1 | 본문에 초점이 있으면 Esc로 찾기 창이 닫히지 않고, ⌥Enter(모든 일치 선택), ⌘⇧1, 옵션 단축키도 아무 일을 하지 않음. 그리는 중에 넣은 명령이 프레임 끝에 버려졌음 |
| seen-2 | seen-1을 고치면 제안 목록·서명 도움말·문제 상자가 떠 있을 때 Esc가 찾기 창부터 닫음. 원본의 우선순위대로 앞의 것부터 닫게 함 |
| seen-3 | 옵션 상자가 화면에 보이지 않음. 편집기보다 먼저 같은 층에 그려 본문에 덮였음 |
| seen-4 | "1234 of 19999+"처럼 긴 개수 문구가 단추와 겹침. 원본처럼 칸을 늘림 |
| seen-5 | 긴 검색어가 두 줄로 접혀 커서가 보이지 않음. 원본처럼 한 줄로 두고 옆으로 밀림 |
| seen-6 | 여러 줄 검색어의 칸 높이가 줄마다 2px 작음(19n+4, 원본 19n+6) |
| seen-7 | 창의 폭을 419보다 좁게 끌 수 있음. 원본은 419 아래로 줄지 않음(`findWidget.js` 1050) |
| seen-8 | 창이 닫혀 있을 때 대소문자 유지를 바꾸면 옵션 상자가 뜸. 원본은 세 옵션에만 뜸 |

seen-3은 고친 뒤의 캡처(`f7-options`)와 고치기 전 코드의 그리는 순서로 판단했고, 고치기 전의 캡처는 찍지 않았습니다. seen-5·6·7은 코드를 읽고 찾았습니다.

## 4. 캡처 측정(배율 1)

`compare.py --spans`의 값입니다. native의 편집기는 원본보다 3px 아래에서 시작합니다. breadcrumb 아래의 틈이고 `fix-desktop-32`의 editorBody-4가 고칩니다. 그래서 고친 뒤의 rows는 원본보다 3 큽니다.

| 자리 | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 창 안쪽 rows | [102,162] | [107,163](둥근 모서리와 안쪽 여백 때문에 짧음) | [105,165] |
| 창 안쪽 columns의 시작과 끝 | 834, 1244 | 954, 1362(창 오른쪽 끝 1371) | 834, 1244 |
| 파란 막대 | [834,836] | [954,956] | [834,836] |
| 펼치기 화살표 | [843,853] | [957,967] | [843,853] |
| 입력 칸 | [860,1088] | [975,1199] | [860,1088] |
| 개수 문구의 시작 | 1092 | 1206 | 1092 |
| 이전 / 다음 | [1166,1177] / [1185,1196] | [1277,1288] / [1302,1313] | [1166,1177] / [1185,1196] |
| 선택 영역 / 닫기 | [1206,1218] / [1234,1244] | [1326,1338] / [1352,1362] | [1206,1218] / [1234,1244] |
| 첫 줄의 단추 rows | [110,124] | 재지 않음 | [113,127] |
| 둘째 줄의 단추 rows, columns | [138,154], [1092,1126] | 재지 않음 | [141,157], [1092,1126] |
| 창 안쪽 ink | 1543.5 | 1579.9 | 1540.1 |
| 줄 번호 1의 rows | [103,112] | [174,183] | [105,114] |

3px를 빼면 창 전체가 원본과 1px 안에서 같습니다. 남은 차이는 입력 커서뿐입니다. 원본은 rows [110,125], native는 [111,130](3px를 빼면 [108,127])이고 1px 왼쪽입니다. egui 커서가 글꼴보다 위아래로 길고 자리의 가운데에 그려지기 때문이며, 벤더 fork는 고치지 않습니다.

다른 장면(원본 캡처 없음, 원본 값은 계산):

- `f2` minimap 끔: 창이 x 953~1372, 오른쪽 여백 28.
- `f4` 폭 451px 칸: 개수 문구가 빠지고 단추는 남음.
- `f3` 폭 351px 칸: 창 폭 170, 옵션·이전·다음·바꾸기 단추가 빠짐.
- `f5-sliding`: 여는 중간에 창이 편집기 위쪽에서 잘림. `f5-zone`: 위로 스크롤하면 첫 줄이 창 아래에서 시작.
- `f6-2x` 배율 2: 글자와 아이콘이 흐려지지 않음.

## 5. 원본과 다르게 둔 점

- 선택이 가려질 때 스크롤을 옮기지 않는 규칙을 열 때마다 씁니다. 원본은 코드상 편집기마다 처음 열 때만 쓰입니다. 닫을 때 `_viewZone`을 비우기 때문이고, 의도와 다른 결과로 보입니다.
- 비활성인 '선택 영역에서 찾기'는 Tab으로 갈 수 없습니다. 원본은 `tabIndex`가 남습니다.
- 다시 배정한 단축키의 표기는 앱의 다른 메뉴와 같습니다(⌥⇧ 순서, 대문자 키 이름). Monaco는 ⇧⌥ 순서입니다.
- 폭이 아주 좁아 170px도 들어가지 않으면 창을 더 줄입니다. 원본은 왼쪽이 잘립니다.
- 툴팁의 모양과 여는 시점은 앱의 공용 툴팁입니다.

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| 앱 `실제_app의_찾기_위젯_닫기_버튼은_손가락이다` | 찾기를 열면 본문이 내려감 | 본문의 자리가 그대로 | `findWidget.js` 510-551 |
| 앱 `실제_app의_찾기_위젯_위로_끌면_…` | 본문 위에 떼어 둔 자리로 끔 | 본문을 덮은 창 위로 끔(이름도 고침) | 같음 |
| 앱 tab_boundary `open_find_replace` 도우미 | 바로 누름 | 창이 다 내려온 뒤 누름 | `findWidget.css` 13 |
| UI `본문_찾기_장식은_…` | 색 네 개를 넘김 | `FindAppearance`를 넘김 | 함수 서명 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI 7개(자리, 입력 글, 모서리, 선택 영역, 개수, 옵션 상자, 대소문자 유지), 앱 9개(맨 위, 스크롤, 가려질 선택, minimap, 전환, 떠 있음, 툴팁·회색, 줄 띠, 낱말을 고르고 열기). 옵션 단축키 검사는 seen-1을 고치기 전에 실패를 보았습니다.
- 그 가운데 툴팁·회색 검사는 첫 단언(회색)에서 멈췄고, 그때는 검색어가 채워져 단추가 활성이었습니다. 단축키가 없던 것은 고치기 전 코드로 확인했습니다. 검사는 일치가 없는 검색어를 치도록 고쳤습니다.
- 단추 자리 검사의 기대값은 구현 뒤 한 번 고쳤습니다. 소수 좌표의 올림과 펼치기 화살표 1px은 캡처를 비교하고 알았습니다.
- **구현한 뒤에 쓴 검사**: 분할, peek, lens와 빈 구역, editor crate, 현재 일치 두 개, 단축키, 긴 검색어, 최소 폭, Esc·⌥Enter, 제안 목록과 Esc. 고치기 전의 실패는 확인하지 않았습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-33`, 모두 `--locked --offline`입니다. 앱 검사는 `--test-threads=2`에 휴지통 검사 3개를 `--skip`했습니다.

| 명령 | 결과 |
| --- | --- |
| editor `cargo test` | 496개 통과 |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1,353개 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| 앱 lib `find replace editor code_lens minimap view_state context_menu drag_drop shortcut string_audit presentation peek` | 665개 통과 |
| editor·UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사와 `tests/` 통합 검사(메인의 병합 게이트). 통합 검사는 컴파일만 확인했습니다.

## 9. 묶음의 파일 밖을 고친 이유

- `ED/display-layout.rs`, `UI/editor-code-lenses.rs`: 빈 구역과 lens 구역이 함께 있어야 합니다. `editor_surface.rs`는 고치지 않았습니다.
- `APP/presentation-refresh.rs`: 비활성 색과 줄 띠 색을 정하는 곳입니다.

## 10. 다른 묶음에 넘기는 것

- `fix-desktop-32` editorBody-4: breadcrumb 아래 3px 틈. 고쳐지면 찾기 창의 rows가 원본과 같은 수가 됩니다.
- 병합 때 `APP/domains/editor.rs`의 7430행 부근(찾기 창)과 7550행 부근(단축키 처리)을 다른 lane이 고쳤는지 봅니다.

## 11. 사용자 실기

- [ ] 파일 맨 위와 중간에서 ⌘F를 눌러 보던 줄이 움직이지 않고, 창이 위에서 내려오는지
- [ ] 맨 위에서 위로 스크롤하면 첫 줄이 창 아래로 내려오는지
- [ ] 본문을 누른 뒤 Esc로 찾기 창이 닫히는지
- [ ] Enter로 다음 일치로 갈 때 그 줄 전체에 옅은 띠가 보이는지(밝은 테마는 노란 띠)
- [ ] 단추에 마우스를 올려 단축키가 보이는지

## 12. 테스트 부채

- 한 줄이 칸보다 길고 줄도 여럿인 검색어는 옆으로 밀리지 않습니다. 6줄을 넘는 검색어는 아래가 잘립니다. 여러 줄 검색어의 지적이 있으면 스크롤을 넣고 검사합니다.
- 서명 도움말과 문제 상자가 떠 있을 때의 Esc 순서는 검사가 없습니다. 제안 목록만 검사했습니다.
- 밝은 테마의 줄 띠와 비활성 색은 캡처로 보지 않았습니다. 값은 Monaco의 기본값입니다.
- peek의 검사는 본문이 창보다 짧은 파일이라 스크롤 보정을 확인하지 못합니다. 같은 함수를 쓰는 본문 편집기의 검사로 대신했습니다.
