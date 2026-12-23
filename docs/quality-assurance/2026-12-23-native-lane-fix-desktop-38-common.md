# fix-desktop-38 common: 일본어 글자 높이·툴팁·대화상자 단추·층 누름·두 번 누르기·탐색기 초점

- 날짜: 2026-12-23 ~ 24, 브랜치 `lane/fix-desktop-38`(기준 `2108dc40`)
- 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-38-common.md`
- 약어: `UI/` = `native/taide-native-ui/src/`, `APP/` = `native/taide-native-app/src/`, 드라이버 폴더 = `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/fix-desktop-38`

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| language3-1, settings-3, migration-3 | fixed | `APP/system_fonts.rs` `drop_kanji_line_gaps`, `APP/terminal_fonts.rs` `face_data` | 앱 `시스템_대체_글꼴의_가나와_한자는_line_text_없이_그려도_라틴_글자의_baseline에서_화소_하나나_한글의_자리_안에_놓인다`, `줄_간격_값이_큰_일본어_대체_글꼴은_파일을_고치지_않고_적재한_글꼴에서만_그_값을_빼고_라틴과_한글_글꼴은_그대로_둔다` |
| gitBranches-1, gitChanges-6 | fixed | `UI/ui-focus.rs` `restore`, `UI/tooltips.rs`, `UI/ui-dialog.rs`, `UI/ui-menu.rs`, `UI/modal.rs` | UI `메뉴와_대화상자와_팔레트가_닫히며_돌려준_초점은_마우스로_누른_단추의_tooltip을_열지_않고_tab으로_옮긴_초점은_연다`, 앱 `실제_app은_사이드바_단추를_누른_뒤_팔레트와_메뉴를_닫아도_그_단추의_tooltip을_열지_않는다` |
| gitChanges-2 | fixed | `UI/ui-dialog.rs` `footer`·`small_footer`, `UI/ui-button.rs` `Spec::column_padding` | UI `단추_줄이_상자보다_넓은_알림은_…`, `단추_줄이_창_밖으로_나가는_알림은_…`, 앱 `모든_알림_대화상자는_세_언어와_네_창_크기에서_창_가운데에_있고_모든_단추가_창_안에서_글을_다_보인다` |
| workspace-2 | fixed | `UI/shell.rs` `Press` | 앱 `실제_app은_다른_슬롯_위에_뜬_팔레트와_메뉴를_눌러도_초점_슬롯을_바꾸지_않고_슬롯을_직접_누르면_바꾼다` |
| workspace-5 | fixed | `APP/pointer-settings.rs`(새 파일), `APP/application.rs` 1줄, `native/vendor/egui-input/src/input_state/mod.rs` | UI `tests/pointer-click-count.rs` 2개, 앱 `실제_app의_두_번_누르기는_시스템_간격을_따르고_다른_곳을_누른_직후에도_탭_줄에_무제_탭을_연다` |
| explorer-1 | fixed | `UI/explorer.rs` | UI `폴더_만들기와_이름_바꾸기의_완료_응답은_…`, `새_파일의_완료_응답과_그사이_다른_곳으로_옮긴_초점은_…`, 앱 `실제_app은_폴더를_만들거나_이름을_바꾼_직후의_새_폴더_키를_탐색기에서_받는다` |
| explorer-2 | fixed | `UI/explorer.rs` | UI `트리_아래_빈_곳을_누르면_선택은_그대로_두고_트리가_초점을_받는다` |
| explorer-3 | fixed | `UI/explorer.rs` | UI `끌기가_없는_행은_원본_onclick처럼_멀리_움직이거나_오래_눌러도_같은_행에서_놓으면_한_번_눌린다` |
| m38-scroll-fade | fixed | `UI/settings-view.rs` `settings-code-view.rs` `keybinding-editor.rs` `snippet-editor.rs` `theme-editor.rs`에서 한 줄씩 지움 | 앱 전체 설정은 기존 `application-widget-foundation-tests`가 봄. UI 검사 2개는 6절 |
| m38-terminal-ime-rect | fixed(입력기 실기 남음) | `APP/terminal_surface.rs` | 단위 `조합중_preedit는_xterm_composition_view처럼_…`, 실제 App `실제_app_터미널의_입력기_자리는_…`(리뷰 반영) |
| seen-1 나눈 칸 위의 팔레트를 누르면 뒤 칸으로 초점이 넘어감 | fixed | `UI/shell.rs` `Press`(pane) | 앱 `실제_app은_나눈_칸_위에_뜬_팔레트를_눌러도_초점_칸을_바꾸지_않는다` |
| seen-2 터미널도 다른 곳을 누른 직후의 두 번 누르기를 줄 선택으로 셈 | fixed | `APP/terminal_surface.rs` `Clicks` | 실제 App `실제_app_터미널은_다른_단어를_누른_직후에_두_번_누르면_…`(리뷰 반영), 단위 `다른_칸을_누른_직후의_두_번_누르기는_브라우저처럼_새로_세어_…` |
| seen-3 작은 알림(320px)의 단추 글이 말줄임표로 잘림 | fixed | `UI/ui-dialog.rs` `small_footer`, `UI/ui-button.rs` | 위 앱 `모든_알림_대화상자는_…`, 실제 App `실제_sync_충돌_알림은_세_언어에서_…`(리뷰 반영) |

실제 앱 경로: `main.rs` → `NativeApplication::new`(글꼴 적재, 누름 간격) → 셸·탐색기·공용 메뉴·대화상자. 5절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 2. 원인과 고친 방법

- **일본어 글자 높이**: epaint는 글꼴 높이에 줄 간격 값(hhea lineGap)을 넣고 대체 글꼴의 글자를 그 높이의 가운데에 놓습니다. Hiragino는 이 값이 0.5em이라 0.25em 위로 갔습니다. `FontTweak`의 세로 보정은 `Glyph`에 드러나지 않아 `line_text`가 한 번 더 내리므로 쓰지 않았습니다. 대신 글꼴 파일을 읽은 직후의 메모리 사본에서 lineGap(hhea, OS/2 typo)을 0으로 바꿉니다. 디스크의 파일은 그대로입니다.
    - 대상은 한자가 있고 한글이 없는 글꼴뿐입니다. 처음에는 모든 CJK 글꼴에 적용했다가, 팔레트 안내 글 "파일 이름으로 검색..."의 한글이 1px 내려가는 것을 화소 비교로 찾아 한글 글꼴을 뺐습니다.
    - 기준 커밋에서는 앞 lane(28, 30)이 설정·목차·Git 그래프를 `line_text`로 바꿔 finding의 화면 대부분이 이미 맞아 있었습니다. 남아 있던 자리는 팔레트의 안내 글과, 편집기에서 한글 글꼴에 없는 한자(検 등)입니다.
- **툴팁**: 초점을 돌려주는 자리(`ui_dialog` 2곳, `ui_menu` 2곳, `modal::FocusReturn` 2곳)가 `ui_focus::restore`를 부르고, 툴팁은 그 초점을 여는 원인에서 뺍니다.
- **대화상자 단추**: 단추 줄 폭을 먼저 재고, 상자 안쪽보다 넓으면 상자 크기에 넣지 않은 자리에 왼쪽부터 놓습니다. 그래서 상자는 512px로 창 가운데에 남습니다.
- **층 누름**: 누른 자리의 맨 위 층이 셸의 층이거나, 그 슬롯(칸)이 이번 pass에 그린 층일 때만 초점을 옮깁니다. 모달이 떠 있으면 옮기지 않습니다. 편집기 위의 AI 편집 상자처럼 슬롯이 그린 층은 원본의 DOM 포함 관계처럼 그 슬롯에 속합니다.
- **두 번 누르기**: 시작할 때 `NSEvent.doubleClickInterval`을 egui의 `max_double_click_delay`에 넣습니다(이 기기 0.5초). egui의 세 번 누르기 판정은 바로 앞 누름이 두 번 누르기로 이어졌을 때만 참이 되게 고쳤습니다.
- **탐색기**: 완료 응답 뒤 첫 그리기에서, 초점이 비었거나 이름 입력칸에 있을 때만 트리에 줍니다. 빈 곳은 누르는 순간 초점을 받습니다. 행은 누른 행을 기억했다가 같은 행에서 놓으면 눌림입니다.

## 3. 검사가 놓쳤던 이유

- 글꼴: 기준선 검사가 `line_text::centered`를 거친 한글 한 글자만 봤습니다.
- 툴팁: 초점을 `request_focus`로 직접 주거나 메뉴가 열린 동안만 봤고, 닫힌 뒤 여러 프레임을 돌리지 않았습니다.
- 대화상자: 단추 셋 이하의 짧은 글만 썼습니다.
- 층 누름: 팔레트를 키보드(Enter)로만 실행했습니다.
- 두 번 누르기: 한 프레임에 누르고 떼는 사건만 넣었고, 앞에 다른 자리를 누르지 않았습니다.
- 탐색기: `create_finished` 뒤의 초점을 단언하지 않았고, 행은 움직이지 않는 클릭만 넣었습니다.

## 4. 원본과 다르게 둔 점

- 초점 복원 툴팁: Radix는 단추가 키보드로 초점을 가졌다가 돌려받을 때 툴팁을 엽니다. 메인 결정대로 열지 않습니다. 브랜치 전환 팝오버는 메인 결정의 목록(메뉴·대화상자·팔레트)에 없고 원본도 여므로 그대로 두었습니다.
- 단추 줄이 **창 밖**까지 나가면 원본은 오른쪽 단추가 잘려 누를 수 없습니다. 좁은 창의 `flex-col-reverse`로 쌓습니다. 창 안이면 원본처럼 상자 오른쪽 밖으로 나갑니다(영어 1400px에서 357px).
- 작은 알림(`grid-cols-2`): 글이 여백까지 쓰면 들어가는 경우 원본처럼 여백을 먹습니다. 단추 상자보다 긴 글(일본어·영어의 동기화 충돌 등)은 원본에서 옆 단추와 겹치므로 한 줄에 하나씩 쌓습니다.
- 탐색기 초점(explorer-1): 원본도 돌려주지 않지만 ⌘N·⇧⌘N의 결정(`docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`) 때문에 줍니다.
- 편집기·터미널 글꼴 목록에서 가나와 흔한 한자는 Apple SD Gothic Neo가 그립니다. 편집기에서는 한글과 같은 자리라 18pt·배율 2에서 기준선보다 2px 위입니다. 한글을 움직이지 않는 조건이라 그대로 두었습니다. 터미널은 자체 기준선 보정이 있습니다.

## 5. 드라이버 확인(`scenarios/`의 이름, before는 고치기 전 실행 파일)

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `*-g1-tip` | "Git" 툴팁이 (124,76)에 남음 | 네 캡처 모두 없음 |
| `after-conflict-en`·`ko`·`ja`·`en900` | 고치기 전은 점검 캡처 `i2-dialog-en.png` | 상자 444~956, 단추 다섯 개가 모두 창 안. 900px은 세로로 쌓임 |
| `*-w32`, `*-w30` | 점검 결과와 같음 | 제목이 "터미널 — beta", "b2.txt — beta"로 남음 |
| `*-w18` | 1은 무시, 2·3만 열림 | 세 경우 모두 무제 탭 |
| `*-l2`, `*-p3`, `*-u1` | ⌘N이 Untitled 탭, 두 번째 ⇧⌘N에서 드라이버가 멈춤 | 이름 입력칸이 열림 |
| `*-q1`, `*-q2` | 화살표·F2 무반응 | ⌘N 입력칸, F2 이름 바꾸기 |
| `after-o2` | 표본의 행 위치가 달라 고치기 전 비교 없음(점검 캡처와 UI 검사로 대신) | 9pt 끌기에서 폴더가 접히고 파일이 열림 |
| `after-quick-ja`, `after-scroll` | 점검 캡처 `pl08-quick-ja.png`에서 안내 글이 위로 뜸 | "ファイル名で検索..."이 맞고, 탐색기·팔레트·메뉴의 끝이 흐려지지 않음 |

- **한국어 화면 불변**: 편집기·설정 13장·Git·검색·아웃라인·팔레트·찾기 캡처를 임계값 0으로 비교했습니다. 본문 영역의 차이는 0이고, 남은 것은 깜빡이는 커서(2×19px)와 사라지는 중인 스크롤 막대(x 1390~1400)뿐입니다. 충돌 표본 `conflict.txt`를 넣은 뒤의 재비교는 파일 목록이 달라진 왼쪽 패널을 뺐습니다.
- 충돌 표본은 이 lane의 `play` 안에서 앱의 스테이지·커밋·스태시 적용으로 만들었습니다.
- 첫 드라이버 비교 뒤에 고친 작은 알림은 리뷰 반영 때 화면으로 확인했습니다(11절).

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| `조합중_preedit는_…` | `rect` 터미널 전체, `cursor_rect` 커서 칸 | 둘 다 조합 글자 끝의 칸, 조합이 없으면 커서 칸 | 메인이 더한 항목 m38-terminal-ime-rect |
| `편집기의_줄_높이가_있는_글은_…`, `설정_화면과_고르기_목록의_…` | 화면이 스스로 흐림을 끔 | 기대값은 그대로, 장면에 앱처럼 `disable_scroll_fade`를 부름 | 흐림을 끄는 자리가 앱 시작 한 곳 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI 새 검사 중 대화상자 2개, 툴팁 1개, 탐색기 4개(그중 '새 파일' 검사의 실패는 검사 준비가 틀린 탓이라 고친 뒤 통과만 확인), 앱 새 검사 10개(그중 IME는 기대값을 바꾼 기존 검사). 단, 커밋되는 `다른_칸을_누른_직후의_…`는 고치면서 만든 `Clicks::press`를 부르므로 기준 커밋에서는 컴파일되지 않습니다. 이 검사의 고치기 전 실패는 커밋된 검사로 재현할 수 없습니다.
- 실패를 본 뒤 조건을 고친 새 검사 3개: 글꼴 기준선(편집기·터미널에서 한글 글꼴이 그리는 가나는 한글의 자리까지 허용), 줄 간격(한글 글꼴 불변을 추가, 라틴은 바이트 비교), 대화상자 언어 검사(단추 폭 대신 글이 잘리지 않고 단추 안에 있는지, 상자 밖으로 나가는 것은 충돌 대화상자만 허용). 세 검사가 지키는 결함은 고치기 전 실행에서 모두 실패로 나왔습니다.
- 실패를 보지 못한 검사: `tests/pointer-click-count.rs`는 lib 검사가 먼저 실패해 고치기 전에 실행되지 않았습니다. 같은 결함의 고치기 전 근거는 `before-w18` 캡처입니다. 앱의 두 번 누르기 검사는 간격 단언(0.3 대 0.5)에서 먼저 멈췄습니다.

## 8. 검증

모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-38`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 40개 묶음 1,534개 통과, 실패 0 |
| 앱 lib `tooltip menu dialog focus explorer shell font` `--test-threads=2`(휴지통 3개 제외) | 229개 통과 |
| 앱 lib `rail tab_ git terminal palette command keybinding snippet theme editor settings string_audit pointer preview search welcome toast window sash status problems breadcrumb symbol zen` | 1,239개 통과, 1개 실패(아래) |
| UI·앱 `cargo check --all-targets`(앱은 기본과 `--features inspection`) | 종료 0 |
| UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

- **실패 1개는 이 묶음의 변경과 무관한 것으로 봅니다**: `실제_app_diff_탭은_파일_편집기_설정과_상관없이_…overview_ruler로_그린다`. 단독으로도 실패합니다. 검사는 overview ruler 테두리를 테마 색 그대로 찾는데, `d3a55954`가 `editor-overview.rs`에서 그 색을 절반 농도로 칠하게 바꿨습니다. 두 파일 모두 이 lane이 고치지 않았습니다. 기준 커밋에서 직접 돌려 보지는 않았습니다.
- 실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `native/vendor/egui-input` crate 자체의 검사(잠금 파일이 없음. UI 검사가 이 fork를 씀).

## 9. 사용자 실기

- [ ] 터미널에서 한국어·일본어를 조합할 때 후보 창이 커서 옆에 뜨는지
- [ ] 시스템 설정에서 두 번 누르기 속도를 바꾸고 앱을 다시 켜면 탭 줄 두 번 누르기가 따라가는지
- [ ] 일본어로 두고 팔레트(⌘P)의 안내 글과 편집기의 한자가 영문과 나란한지

## 10. 테스트 부채

- 실행 중에 시스템의 두 번 누르기 간격을 바꾼 경우: 시작할 때만 읽습니다. 지적되면 창이 초점을 받을 때 다시 읽습니다.
- 6pt 넘게 움직인 누름은 탐색기 행만 고쳤습니다. 검색 결과·Git 변경 행 등 `clicked()`를 쓰는 다른 끌기 없는 행은 그대로이고 눌러 보지 않았습니다. 같은 지적이 나오면 `UI/explorer.rs`의 판정을 공용으로 뺍니다.
- 메뉴 바깥(다른 슬롯)을 눌러 메뉴를 닫는 경우: 원본은 그 누름을 삼키지만 native는 뒤로 전달되어 초점이 옮겨 갑니다. finding의 범위(위에 뜬 층을 누름) 밖이라 두었습니다.

## 11. 리뷰 반영(2026-12-24)

제품 코드는 바뀌지 않았습니다(비공개 항목의 doc 주석만 지움). 근거가 모자란다는 지적을 실제 App 검사와 드라이버로 채웠습니다. 전체 검증 표는 screens 문서 11절에 있습니다.

| id | 더한 실제 App 검사 | 드라이버(`scenarios/`) |
| --- | --- | --- |
| seen-2 | `실제_app_터미널은_다른_단어를_누른_직후에_두_번_누르면_줄이_아니라_그_단어를_고르고_…` | `after-r-term`: "alpha"를 누른 직후 "beta"를 두 번 누르면 "beta", 세 번 누르면 줄 전체가 선택됨 |
| seen-3 | `실제_sync_충돌_알림은_세_언어에서_두_단추의_글을_줄임표_없이_…` | `after-r-small-en`·`ja`: 테마 편집기의 작은 알림에서 "Discard changes", "変更を破棄"가 다 보이고, 누르면 설정으로 돌아감 |
| gitChanges-6 | 없음(기존 검사 그대로) | `after-r-g6-row`: 변경 행 우클릭 → Escape → 포인터를 옮기고 7초 뒤까지 "Git" 툴팁 없음. `after-r-g6-open`: "파일 열기"로 닫고 3초 뒤에도 없음 |
| seen-1 | 없음(기존 검사 그대로) | `after-r-pane`: 왼쪽 터미널에 초점을 두고 오른쪽 칸 위의 팔레트를 눌러도 제목이 "Terminal"로 남음 |
| m38-terminal-ime-rect | `실제_app_터미널의_입력기_자리는_커서_칸이고_조합_중에는_조합_글자_끝의_칸이다` | 없음. 드라이버는 조합 사건과 입력기 자리를 다루지 않음 |
| gitChanges-2 | `영어_충돌_알림에서_상자_오른쪽_밖으로_나간_단추를_눌러도_그_선택으로_닫힌다`(`ui_dialog::alert_retained` 직접 호출) | `after-r-foot-en`·`ja`, `after-r-snippet-en`·`ja`: 태그 만들기, 프로젝트 표시, 새 프로젝트 그룹, 경로로 열기, 새 스니펫 파일 다섯 대화상자가 두 언어에서 창 가운데에 있고 두 단추가 상자 안에서 글을 다 보임 |

- **고치기 전 실패**: 위 검사 4개는 고친 코드 위에서 썼으므로 처음부터 통과했습니다. 고치기 전 실행 기록은 없습니다.
- **드라이버를 돌리다 생긴 일**: `after-r-g6-row`와 첫 `after-r-g6-open`은 "파일 열기"를 메뉴 안으로 한정하지 않고 찾아, 같은 글의 Welcome 단추를 눌렀을 가능성이 큽니다. 두 실행 모두 그 자리에서 멈춰 300초 제한에 끝났습니다. macOS 파일 선택 창이 떴을 수 있습니다. 메뉴 안(`within`)으로 한정하자 바로 끝났습니다. 파일을 고르거나 연 것은 없습니다. 저장된 `after-r-g6-row`에서는 그 단계를 지웠습니다.
