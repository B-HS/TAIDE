# 설정 화면 사이드바(목차) 글자가 가운데 정렬됨 (user-4)

## 증상

사용자 보고(2026-12-13, 데스크톱 native 개발 빌드, macOS 27.2, 격리 데이터): 설정(Settings) 화면 왼쪽 사이드바의 section 목록 글자가 가운데 정렬로 보입니다. 원본은 왼쪽 정렬입니다.

## 재현 조건

- 설정 탭을 엶. 목차 14항목(호스트, Performance 게이트 켬) 또는 8항목(미러).
- 결과: 192px 행 안에서 글자가 가운데에 놓입니다(수정 전 하네스: Appearance 글자 왼쪽 x = 80.06, 행 왼쪽 16 → 64px 안쪽. 원본은 16 + 12 = 28).
- 검사로 재현: UI 하네스 `settings_view::sections_view::tests::목차_항목은_원본_text_left_px_3처럼_전체폭_행_왼쪽_12px에서_글자를_시작하고_선택과_hover에도_그대로다`(`native/taide-native-ui/src/settings-sections-view-tests.rs`), 실제 App `application::domains::settings::settings_consumers_tests::실제_목차_항목_글자는_원본_text_left_px_3처럼_192px_버튼_왼쪽_12px에서_시작한다`(`native/taide-native-app/src/application-settings-consumers-tests.rs`). 수정 전 실패 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ui-layout.md` 3.2절.

## 원본

- `src/features/settings/settings-toc.tsx` 16-28: `nav`는 `flex w-48 shrink-0 flex-col gap-0.5`(192px, 항목 사이 2px, `flex-col`이라 버튼이 nav 폭을 채움), 각 버튼은 `rounded-md px-3 py-1.5 text-left text-xs font-medium`(왼쪽 정렬, 좌우 12px, 위아래 6px, 12px 글자).
- `src/widgets/settings-view/settings-view.tsx` 177-196: 페이지 `px-4 py-8`, 목차와 본문 사이 `gap-8`, 목차는 `sticky top-8`.

## 원인

- `native/taide-native-ui/src/settings-view.rs` `View::paint`(수정 전 963행): 각 목차 버튼을 `toc.add_sized([TOC_WIDTH, TOC_ROW_HEIGHT], button)`으로 추가합니다.
- egui `Ui::add_sized`는 `Layout::centered_and_justified`로 위젯을 넣습니다(`native/vendor/egui-input/src/ui.rs` 1542-1551). `Button`의 내용 정렬은 `AtomLayout`이 지정값이 없으면 현재 layout의 `horizontal_align()`·`vertical_align()`을 쓰므로(`native/vendor/egui-input/src/atomics/atom_layout.rs` 341-343) 글자가 행 가운데에 놓입니다.
- 버튼 안쪽 여백도 원본 `px-3`이 아니라 테마 `spacing.button_padding`과 위젯 상태별 `expansion`·`bg_stroke` 폭으로 정해졌습니다(`native/vendor/egui-input/src/widget_style.rs` 146-170). 가운데 정렬이라 드러나지 않았을 뿐 왼쪽 정렬로만 바꾸면 여백이 원본과 다르고 hover 때 1px 움직입니다.

## 언제부터

- 첫 native 체크포인트 `40057316`(2026-10-06)부터입니다(그 커밋의 `native/taide-native-ui/src/settings-view.rs` 825행 `toc.add_sized(..)`, `git blame` 931-972행 = `40057316`, 반복 대상만 `7797b716`(2026-11-03)이 바꿈). egui 버전은 그때부터 `=0.36.2`로 같습니다.
- 검토 구간(62694902..3b5fdeef)의 회귀가 아닙니다. 그 구간에서 `settings-view.rs`를 바꾼 `9a10c051`(clippy 정리)의 변경은 인자 묶기(`ViewContext`·`SwitchState`·`SectionOwner`)와 `Box<Output>`뿐이고 배치 코드는 바뀌지 않았습니다(`git show 9a10c051 -- native/taide-native-ui/src/settings-view.rs`, `git log -G "add_sized\(" 62694902..3b5fdeef` 결과 없음).
- 기존 검사가 놓친 이유: 목차 검사(`목차는_호스트에서_원본_14항목_순서이고_…`, 실제 App `실제_목차는_원본_14항목_순서이고_…`)는 항목 순서·세로 위치·클릭 스크롤만 보았고 가로 위치를 보지 않았습니다.

## 해결

- 목차 버튼을 `add_sized` 대신 `allocate_ui_with_layout(vec2(TOC_WIDTH, TOC_ROW_HEIGHT), Layout::left_to_right(Align::Center).with_main_align(Align::Min).with_main_justify(true).with_cross_justify(true), ..)` 안에서 추가합니다. 버튼은 192×28 전체를 차지하고(클릭·접근성 영역 불변), 글자는 왼쪽·세로 가운데에 놓입니다.
- 그 범위에서만 `spacing.button_padding = (TOC_ROW_PADDING_X = 12, 0)`으로 원본 `px-3`을 두고, 위젯 상태별 `expansion`·`bg_stroke`를 0·없음으로 둡니다. 같은 crate `ui_button::show`(`native/taide-native-ui/src/ui-button.rs` 293-305)가 border-box 버튼에 쓰는 방식과 같습니다. 그래서 선택·hover 상태(검사로 확인)와 누름 상태(같은 설정, 검사 없음)에서도 글자가 행 왼쪽 12px에 머뭅니다.
- 버튼 종류·색·채움·모서리·클릭/키보드 처리는 바꾸지 않았습니다.

## 검증

- UI 하네스: 위 검사(14항목 모두 행 왼쪽 = 페이지 `PAGE_X` 16, 행 폭 = 192, 글자 시작 = 행 왼쪽 + 12, 선택 항목 Appearance와 hover한 Lsp 항목 포함). 기존 목차 검사 3건도 같이 통과.
- 실제 App: 위 실제 App 검사(`NativeApplication` 설정 탭 → `domains::settings`의 `paint_with_host` → `View::paint`, 1400×900에서 14항목 버튼 폭 192·글자 시작 = 버튼 왼쪽 + 12).
- 실행 명령과 수는 QA 문서 4절.

## 같은 원인으로 함께 고친 다른 화면

- 없음. `add_sized`의 가운데 정렬을 받는 후보는 QA 5.2절에 적었습니다: 언어 선택 목록 항목(`settings-view.rs` 1671행, 원본 `CommandItem` `px-2` 왼쪽 정렬), 사용자 테마 이름(`settings-view.rs` 1493행, `Label` 가운데 정렬), 테마 편집기 이름(`theme-editor.rs` 725·821행). 사용자 보고 밖이고 원본 대조와 실패 검사가 각각 필요해 이번에는 고치지 않았습니다.

## 남은 위험

- 원본과 다르게 남은 목차 세부: `font-medium`(native는 보통 굵기), hover 배경 `appSidebar.itemHover`와 hover 글자색 `app.foreground`(native는 hover 때 배경·글자색 변화 없음). 사용자 보고 밖이라 이번 범위에서 바꾸지 않았고 QA 5.2절에 적었습니다.
- 원격 브라우저 클라이언트도 같은 `settings_view`를 씁니다(`native/taide-remote-web/src/remote-domains/settings.rs`). 원격 소스는 바꾸지 않았고 원격 목차도 같은 수정을 받습니다. 원격 화면 확인은 브라우저 실기 항목입니다(QA 6절).
- 실제 화면 확인은 GUI를 띄우지 않아 하지 못했습니다(QA 6절 사용자 실기).
