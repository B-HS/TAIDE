# 탐색기 행 이름을 누르면 글자 선택이 되고 파일이 열리지 않음 (user-1)

## 증상

사용자 보고(2026-12-13, 데스크톱 native 개발 빌드, macOS 27.2, 격리 데이터): 탐색기 파일 트리에서 파일을 열려고 누르면 글자 선택으로 처리되어 행이 선택되지 않습니다. 아이콘이나 글자가 아닌 빈 부분을 눌러야 클릭됩니다.

## 재현 조건

- 탐색기 행의 이름 글자 위를 누름(파일이면 열기, 폴더면 펼침·접힘이 기대 동작).
- 결과: 행 클릭 intent(`Action::Open`/`Action::Toggle`)가 나오지 않고 egui label 글자 선택(`LabelSelectionState::has_selection() == true`)이 생깁니다.
- 검사로 재현: UI 하네스 `explorer::tests::행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`(수정 전 `Context::default()`로 실행), `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`(원격 context), 실제 App `application::explorer_search_tests::실제_app_탐색기_행_이름_글자_위_클릭은_글자를_고르지_않고_폴더를_펼치고_파일을_연다`(리뷰 반영 때 아이콘 클릭을 더해 `실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_글자를_고르지_않고_폴더를_펼치고_접으며_파일을_연다`로 이름을 바꿈). 실패 출력은 QA `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ui-click.md` 3절·8절.

## 원인

- `native/taide-native-ui/src/explorer.rs` `render_rows`: 행 전체 클릭은 `ui.interact(row_rect, .., Sense::click())`(1527-1531행)로 먼저 등록하고, 그 뒤에 이름을 `egui::Label::new(name).truncate()`(1603·1607행)로 추가합니다.
- egui `Label`은 `selectable`을 지정하지 않으면 `style.interaction.selectable_labels`를 따르고(`native/vendor/egui-input/src/widgets/label.rs` 141-169행), 기본값은 `true`입니다(`native/vendor/egui-input/src/style.rs` 1489행). 선택 가능한 label은 `Sense::click_and_drag()`를 더합니다.
- hit test는 같은 위치의 클릭 위젯 중 나중에 등록된 것(위에 있는 것)을 고릅니다(`native/vendor/egui-input/src/hit_test.rs` 422-444행 `find_closest_within`, 동률이면 마지막). 그래서 이름 글자 위 클릭은 label이 받고 행 response의 `clicked()`는 거짓입니다. label은 글자 선택을 시작합니다.
- 앱과 UI crate 어디에도 전역으로 label 선택을 끄는 곳이 없었습니다(이력상 한 번도 없음, `git log -S selectable_labels`). 원본은 `src/shared/styles/global.css` 311-319행 `body { user-select: none }`으로 앱 전체 글자 선택을 끄고, 탐색기 행도 `src/features/explorer/file-tree-row.tsx` 54-65행에서 행 `div` 전체가 `onClick`을 받고 `select-none`입니다.

## 아이콘 위 클릭 진술

- 아이콘과 chevron은 `painter`로만 그려 클릭 위젯이 아닙니다(`explorer.rs` 428-456행 `RowIcon::paint`·`paint_row_icon`, `glyph-icons.rs` 659-669행). 아이콘 위 좌표의 직접 클릭 위젯은 행 response뿐이고 label 사각형은 아이콘 오른쪽 4px(`ROW_SLOT_GAP`) 뒤에서 시작합니다.
- 수정 전 하네스에서 아이콘 중심·chevron 중심 클릭은 행 intent를 냈습니다(QA 3절 실패 출력의 누락 목록에 `icon`·`chevron`이 없음).
- 리뷰 반영(2026-12-13): 실제 App 검사에 아이콘 클릭을 더하고, 검사 안에서 `context.all_styles_mut(|style| style.interaction.selectable_labels = true)`로 수정 전 상태를 임시로 모의해 한 번 실행했습니다. 폴더 아이콘 클릭은 폴더를 펼쳤고 파일 아이콘 클릭은 파일 탭을 열었으며, 그다음 폴더 이름 글자 클릭에서만 글자 선택이 생겨 실패했습니다(QA 8.2절). 실제 codicon·SVG 아이콘과 실제 사이드바 경로에서도 아이콘 위 클릭은 수정 전부터 동작했습니다. 모의 줄은 실행 뒤 지웠습니다.
- 사용자 문장 "아이콘 이나 텍스트가 아닌부분을 들어가야만 클릭할수있는"은 "아이콘과 글자 아닌 곳에서만 클릭된다"로도, "아이콘도 글자도 아닌 곳에서만 클릭된다"로도 읽힙니다. 앞의 해석이면 수정 전 검사 결과와 정확히 같습니다. 뒤의 해석이면 아이콘 위 실패는 자동 검사로 재현되지 않았으므로 사용자 실기로 확인합니다(QA 6절).

## 언제부터

- 행 클릭 response 뒤에 선택 가능 label을 얹는 구조는 첫 native 체크포인트 `40057316`(2026-10-06, `native/taide-native-app/src/explorer.rs` 902행 `Sense::click()` → 914행 `RichText::new(&row.name)`)부터 있었습니다.
- `3b5e1cc4`(2026-11-03)가 Git 장식 색 분기와 함께 `Label::new(name).truncate()` 형태로 바꿨고, `598f4ce9`(2026-12-04)가 UI crate `native/taide-native-ui/src/explorer.rs`로 옮겼습니다. 기존 실제 App 행 클릭 검사는 모두 `row.left() + ROW_CLICK_INSET(8)`(chevron 자리)를 눌러 이름 글자 위를 지나지 않았습니다.

## 해결

- 원본 `body { user-select: none }`과 같은 전역 기본값을 둡니다: `taide_native_ui::presentation::disable_label_text_selection`(모든 테마 style의 `interaction.selectable_labels = false`)을 추가하고, 앱 시작 경로 `NativeApplication::new`(`native/taide-native-app/src/application.rs`, `apply_text_styles` 다음 줄)에서 부릅니다.
- 원본에서 글자를 고를 수 있는 곳은 이미 명시적으로 켜져 있어 그대로입니다: Monaco hover(`.monaco-hover { user-select: text }`) 대응 `editor-markup.rs`·`editor-documentation.rs`·`editor-diagnostics.rs`(tooltip 안 지역 style), 진단 view zone(`gotoErrorWidget.css` `.descriptioncontainer`) 대응 `editor-problems.rs` 490행, Sync·Remote URL(`select-all`) 대응 `settings-sections-view.rs` `selectable_line`.
- 리뷰 반영(2026-12-13): 원본 행 `div`는 전역 `body` 규칙과 별도로 `select-none` class를 직접 가집니다(`file-tree-row.tsx` 62). 같은 뜻으로 UI crate `native/taide-native-ui/src/explorer.rs` `render_rows`의 이름 label 두 곳(Git 장식 있음·없음)에 `.selectable(false)`를 붙였습니다. 전역 style을 두지 않는 원격 브라우저 클라이언트도 같은 `Explorer::show_with_icons`(`native/taide-remote-web/src/remote-surfaces.rs` 655)를 거치므로 원격 탐색기 행도 함께 고쳐집니다. remote-web 소스는 바꾸지 않았습니다.

## 검증

- UI: `explorer::tests::행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`(데스크톱 context), `explorer::tests::전역_label_선택을_끄지_않은_원격_context에서도_행의_이름_글자_아이콘_chevron_위_클릭은_글자를_고르지_않고_파일을_열거나_폴더를_토글한다`(원격 context), `presentation::tests::disable_label_text_selection은_모든_테마_style의_label_선택을_끄고_테마가_바뀌어도_유지한다`.
- 실제 App: `application::explorer_search_tests::실제_app_탐색기_행_이름_글자와_아이콘_위_클릭은_글자를_고르지_않고_폴더를_펼치고_접으며_파일을_연다`(main 경로의 `NativeApplication::new` → 사이드바 region `show_with_icons` → `finish_explorer` → 폴더 아이콘 펼침·폴더 이름 접힘·파일 아이콘과 파일 이름으로 파일 탭).
- 실행 명령과 수는 QA 문서 4절·8절.

## 같은 원인으로 함께 고친 다른 화면

- 전역 기본값이므로 기본값에 기대던 label 전체가 원본처럼 선택 불가가 됩니다. 조사 표는 QA 5절입니다. 요청된 화면(검색 결과 행, Git 변경 목록, 아웃라인·심볼, 명령 팔레트 항목, 탭 제목, 프로젝트 rail, 설정 사이드바와 목록, 상태바 항목, 메뉴) 가운데 label이 클릭 대상 위에 겹쳐 클릭을 가로채던 곳은 탐색기 행뿐이었습니다. 나머지는 `painter`로 글자를 그리거나 이미 `.selectable(false)`이거나 클릭 대상이 아닌 정적 글자입니다.
- 리뷰 반영(2026-12-13): 원격 브라우저 클라이언트의 탐색기 행(같은 UI crate `render_rows`)도 행 이름 label의 `.selectable(false)`로 함께 고쳤습니다.

## 남은 위험

- 원격 브라우저 클라이언트(`native/taide-remote-web`, 이 lane 동결)는 egui 전역 style을 설정하지 않습니다. 탐색기 행은 위 행 수정으로 고쳐졌지만(UI 하네스 원격 context 검사), 원격의 다른 기본값 label(설정 카드 제목, 설정 스위치 줄 글자 등)은 원격에서 여전히 드래그로 선택됩니다. 클릭을 가로채는 곳은 조사 범위에서 탐색기 행뿐이었습니다(QA 5절). 원격 진입점에서 `taide_native_ui::presentation::disable_label_text_selection`을 한 번 부르는 일은 원격 lane 후속입니다(QA 7절). 원격 탐색기 행의 실제 클릭은 브라우저 실기 항목입니다.
- 사용자 진술의 아이콘 위 실패는 수정 전 모의와 수정 뒤 검사 모두에서 재현되지 않았습니다(위 "아이콘 위 클릭 진술"). 실기에서 남으면 다른 원인이므로 새로 조사해야 합니다.
- 원본에서 선택 가능한데 기본값에 기대던 label이 있으면 이번 변경으로 선택이 꺼집니다. 조사한 범위에서는 찾지 못했습니다(QA 5절).
