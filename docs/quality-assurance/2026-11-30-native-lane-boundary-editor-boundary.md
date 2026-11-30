# boundary lane 2/3 editor-boundary: 편집기 영역 경계의 앱 배치 (shell-12, commands-ui-82)

> 작성일: 2026-11-30 · lane `lane/boundary`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary`) · 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-A2 절차 3~5, `docs/handoff/native-completion/10-remaining-shell.md` 3.3절 (d) 4·(e), 메인 채택 결정(31-A2 A안 입력 선처리), 앞 묶음 QA `2026-11-30-native-lane-boundary-survey-split.md`

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능).
- 이 묶음: 절차 3(`Region::EditorArea`, 앞 묶음에서 추가, 키 `errorBoundary.editorArea`), 절차 4의 `EditorSurfaces` `begin`/`finish`/`discard` 짝, 절차 5의 메인 창 slot과 보조 창 양쪽 경계(instance = pane id), 실제 App 검사(panic 뒤 hot-exit mirror, 다른 pane·탭 바·사이드바 유지, 재시도).
- 하지 않은 것(다음 묶음 3/3): 루트 `errorBoundary.app` 경계와 재시도 의미(commands-ui 결정 1 A).

## 2. 원본 동작 근거

- `src/shared/ui/error-boundary.tsx` 32-126: 자식 render 오류를 그 subtree만 fallback(`role='alert'`, 영역 라벨, `errorBoundary.description`, 개발 빌드 stack, `common.retry` 새 mount)으로 바꿉니다.
- 편집기 경계 위치: `src/widgets/app-shell/project-shell.tsx` 155-159(`errorBoundary.editorArea`가 `EditorArea`를 감쌈), 보조 창 `src/widgets/auxiliary-window-shell/auxiliary-window-shell.tsx` 137-141. 정리는 `10-remaining-shell.md` 3.3절 (b).
- 결정: `docs/acknowledge/2026-10-26-native-autonomous-continuation.md` 32행 A(경계 안은 읽기 + intent, 공유 상태 변경은 render 밖), 메인 채택 31-A2 A안(입력 선처리: 문서 변경은 경계 밖, 그리기는 `&EditorStore`만 읽음, 그리기가 끝났을 때만 출력 적용, panic이면 출력 폐기).

## 3. 구현

### 3.1 UI crate

- `native/taide-native-ui/src/surfaces/editor.rs`
    - `pub struct EditorArea { instance: egui::Id, colors: FallbackColors }`: pane 하나의 편집기 영역 경계(메인·보조 창 공통).
    - `EditorSurfaces`에 `begin_editor_region(project, pane, area)`, `finish_editor_region(project, pane)`, `discard_editor_region(project, pane)`를 더했습니다. 사이드바 선례(`ExplorerSearchSurfaces`)와 달리 연관 타입이 없습니다: A안에서는 `tab_content`가 경계 밖 입력 단계(`&mut self`)를 실행하고 그리기 단계만 경계 안에서 돌므로, 영역 상태를 꺼내 `&self` render에 넘길 필요가 없고 호스트가 `area`를 그 pane의 tab content 동안 들고 있으면 됩니다.
- `native/taide-native-ui/src/shell.rs` `pane_tree`의 leaf 내용(메인 slot의 pane과 보조 창의 pane이 같은 코드 경로):
    1. `area = EditorArea { instance: Id::new(pane), colors: 셸 fallback 색 }`, 경계 키 `(Region::EditorArea, area.instance)`.
    2. 그 pane의 경계가 실패 상태면 tab content를 부르지 않고(입력 단계도 없음) pane 내용 전체에 `show_instance(.., |_| ())`로 fallback만 그립니다. 탭 종류(편집기·터미널·Welcome·빈 pane)와 상관없이 재시도 전까지 fallback입니다.
    3. 아니면 Welcome·빈 pane은 그대로, 탭 내용은 `begin_editor_region` → `tab_content` → 경계가 이 pass에 실패했으면 `discard_editor_region`, 아니면 `finish_editor_region`.
    4. 탭 바와 pane focus(포인터 누름 → `FocusPane`)는 경계 밖이라 그대로 동작합니다.
- `native/taide-native-ui/src/error-boundary.rs`: `is_failed`의 `native-host` cfg를 지웠습니다(이제 cfg 없는 `shell.rs`가 씀, 규칙은 그대로).

### 3.2 앱

- `native/taide-native-app/src/domains/editor.rs`
    - `State.editor_area: Option<EditorArea>`(영역 블록 끝): `begin`이 넣고 `finish`/`discard`가 비웁니다.
    - `show_document`: `show_request_with_code_lenses` 대신 앞 묶음의 `show_request_bounded`를 `EditorBoundary { instance: area.instance, colors: area.colors, text: 앱 locale }`로 부릅니다. 반환이 `None`(이 pass에 그리기 단계 panic)이면 적용 단계 이후(메뉴, 링크, 명령 append, focus·keymap 대상, view state 관찰, Markdown·Git footer)를 건너뛰고, 입력 단계가 문서를 바꿨으면(그리기 전 revision과 비교, 또는 `edited`/`find_edited`/`changed_documents`) 정상 경로와 같은 `report_document_change`를 부릅니다. 이 호출이 `changed_documents`를 채워 `persistence.changed` → hot-exit mirror와 `SetDirty`로 이어집니다.
    - `report_document_change`: 정상 경로에 있던 변경 보고 블록(AppFile 갱신, `changed_documents`, 그 문서 탭들의 `SetDirty`)을 그대로 옮긴 메서드입니다. 두 경로가 같이 씁니다.
    - `discard_editor_region`: 그 pane에 붙은 모든 view(`ViewKey.pane == pane`)의 편집기 위젯 상태를 지웁니다: 찾기 위젯(`editor_find`), 완성(`editor_completion.close`), peek·정의 hover(`editor_locations.close`), hover·signature help(`editor_documentation.close`). 편집기 본문 위젯 상태(`InputState`)는 앞 묶음의 `show_request_bounded`가 지웁니다. 문서·undo·선택·스크롤(공유 `EditorStore`)은 유지합니다. 보강(2026-11-30, 리뷰 반영): 그리기 단계의 `&mut self` provider가 바꾸는 view 소유 상태인 문제 위젯 세션(`editor_problems.close`, 새 메서드)과 AI 편집 세션(`editor_completion.inline_edit.close`)도 닫습니다(root-boundary QA 8.2).

## 4. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection` | 통과(진단 없음) |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets --message-format short` | 통과. 경고는 손대지 않은 파일의 기존 것(`editor-code-actions.rs` 454, `editor-colors.rs` 564, `zen.rs` 543, `application-inlay-hints-tests.rs` 271, deprecated `fetch_update`) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(경고는 remote-web 소스의 기존 것, UI crate 진단 없음) |
| `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --tests --features inspection` | 통과(UI crate 진단 없음) |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 둘 다 통과(`cargo fmt`가 바꾼 것은 이 묶음의 새 검사 코드와 rustfmt 모듈 정렬뿐) |
| UI `cargo test --features native-host,inspection --lib --test workbench --test editor-boundary --test editor_surface -- --test-threads=2` | lib 292, `editor-boundary` 4, `editor_surface` 88, `workbench` 49 통과 |
| 앱 lib, seams 문서 352행 editor·preview 필터 + `error_boundary auxiliary_window`, 휴지통 검사 3개 `--skip`, `--test-threads=2` | 641 통과(새 App 검사 2건 포함, 보조 창 검사 추가 전) |
| 앱 lib `-- --test-threads=2 editor_boundary_tests string_audit error_boundary_tests` | 10 통과(새 App 검사 3, 기존 경계 App 검사 5, `string_audit` 2) |

새 검사:

1. workbench `편집기_영역_panic은_그_pane_내용만_fallback으로_바꾸고_탭바와_다른_slot을_유지하며_재시도로_새로_그린다`: 두 slot 고정물, 시험용 `tab_content`가 `begin`에서 받은 `EditorArea`로 `show_instance`(편집기 그리기 단계 대역). 첫 pane 주입 → 그 frame 호출 기록이 `begin`·`discard`, 다른 pane은 discard 없음, fallback(`errorBoundary.editorArea`·설명·재시도, `Alert` focus)이 pane 내용 rect와 같음, 탭 바 제목·다른 slot 내용은 그려짐. 다음 frame은 그 pane의 `tab_content`·`begin`을 부르지 않고 fallback 유지. 재시도 다음 frame에 `begin`·`finish`와 내용 복귀. 호출 기록마다 instance = `Id::new(pane)`을 단언합니다.
2. workbench `보조창_편집기_영역_panic은_편집기만_fallback으로_바꾸고_탐색기와_탭바를_유지하며_재시도로_새로_그린다`: 보조 창 셸에서 같은 단언 + 보조 창 탐색기 유지.
3. App `실제_app은_편집기_그리기_panic을_그_pane만_fallback으로_바꾸고_입력_편집을_hot_exit_mirror로_저장하며_다른_pane과_탭바와_사이드바를_유지한다`: 좌우 두 pane(`left.txt`·`right.txt`), 왼쪽 편집기 focus, 같은 frame에 글자 `x` 입력 + `inject_instance_panic(EditorArea, Id::new(왼쪽 pane))`. fallback 문구 3개, alert rect가 왼쪽 편집기 본문을 덮고 오른쪽 본문과 겹치지 않음, 왼쪽 문서 `x` + 원문(입력 단계 편집 유지), 오른쪽 원문 그대로, `discard`가 왼쪽 view의 찾기 상태만 지움, 오른쪽 편집기 본문·두 탭 제목 노드 유지. 이어 frame을 돌리면 fallback이 남은 채 왼쪽 탭이 dirty가 되고 `taide_file::service::list_mirrors`에 편집 본문의 hot-exit mirror가 생김. 오른쪽 편집기에 `y`를 입력하면 오른쪽 문서만 바뀌고 그 frame 출력에 바뀐 줄이 그려짐(키 입력이 같은 frame에 반영). 탐색기 행 클릭으로 선택이 바뀜.
4. App `실제_app은_편집기_fallback_재시도로_그_pane_편집기를_새로_mount하고_문서와_선택을_유지한다`: panic 다음 frame에 왼쪽 본문 위젯이 없음, 재시도 클릭 뒤 본문이 다시 생기고 fallback 문구가 사라짐, 문서는 panic frame 입력 유지, 다시 입력하면 panic 전 caret(입력 단계 선택) 뒤에 들어감.
5. App `실제_app은_보조_창_편집기_그리기_panic을_그_창_pane만_fallback으로_바꾸고_탭바와_탐색기를_유지하며_재시도로_새로_mount한다`: `install_viewports`로 보조 창 viewport를 그리고, 보조 창 pane 주입 → 그 viewport만 fallback(메인 창 alert 없음), 본문 줄이 사라지고 탐색기 행과 탭 바 제목 노드가 유지됨(두 frame), 그 viewport 재시도 클릭 뒤 본문 복귀.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`의 `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_document` → `NativeEditor::show_request_bounded`. App 검사 3건이 `eframe::App::ui`로 이 경로를 그대로 실행하고, 앱 lib 641건이 바뀐 `show_document` 경로로 모든 편집기를 그립니다.

성능(입력 선처리의 목적): 키 입력은 경계 밖 입력 단계에서 적용되어 같은 frame에 그려집니다(App 검사 3의 `y`). 포인터 결과는 그리기 단계의 지역 `state`로 그 frame에 그려지고 store 쓰기만 적용 단계로 옮겨지므로 한 frame 늦지 않습니다. 이 확인은 앞 묶음의 UI `editor-boundary` 4번(`show_request_bounded`, 앱이 이번에 쓰기 시작한 같은 진입점)이 하며 이번에 다시 통과했습니다. release 빌드 keypress→paint 측정(31-B4)은 하지 않았습니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고, 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 workbench 검사가 새 trait 메서드와 `EditorArea`가 없어 컴파일되지 않고, App 검사는 앱이 `show_request_with_code_lenses`(경계 없음)를 써서 주입 panic이 일어나지 않으므로 fallback 단언에서 실패합니다. panic pass의 변경 보고가 없으면 `changed_documents`가 채워지지 않아 mirror 단언이 시간 초과로 실패합니다. 이 세 가지는 코드로 확인한 것이고 실행해 보지는 않았습니다.

## 5. 원본과 다르게 둔 점(근거)

1. 경계 단위: 원본은 편집기 영역 전체(pane tree·탭 바·탭 내용·문제 패널) 하나를 감싸지만, 20 문서 31-A2 절차 5(instance = pane id)와 절차 2(b)(같은 창 다른 pane·탭 바가 계속 그려짐)대로 pane의 탭 내용만 감쌉니다. 탭 바·분할 경계·문제 패널은 경계 밖입니다.
2. 경계 안에서 실행되는 것은 텍스트 편집기(`show_document`: File·Untitled·AppFile 탭)의 그리기 단계뿐입니다. 터미널·설정·미리보기·diff·claudeDiff·검색 편집기 탭 내용과 편집기의 breadcrumbs·찾기 위젯·배너·Markdown toolbar·peek·popup(적용 단계)은 공유 상태를 render 중에 바꾸므로(결정 A의 "바꾼 영역에만 경계") 경계 밖이고, 그 안의 panic은 지금처럼 앱 종료와 hot-exit 복구입니다. 단 pane이 fallback인 동안에는 탭 종류와 상관없이 pane 내용 전체가 fallback입니다.
3. panic pass의 입력 단계 편집(키·IME·클립보드·명령)은 남고 저장·mirror 대상이 됩니다(A안, 원본 Monaco도 오류 전 model 편집을 유지). 그 pass의 입력 단계가 만든 LSP 완성·hover·peek 요청(지역 명령 목록)은 적용 단계에서 append되므로 버려지고, 같은 view의 그 위젯 세션도 `discard`가 닫습니다(원본 재mount 때 새 Monaco 인스턴스에 suggest·hover·peek가 없음).
4. 이름 바꾸기·코드 동작 controller는 view별 닫기 API가 없고(`clear`는 전체) 경계 밖 적용 단계에서만 그려지므로 `discard`에서 건드리지 않았습니다. 보강(2026-11-30, 리뷰 반영): 두 controller는 그리기 단계에서 바뀌지 않습니다(코드 동작 `current`는 `&self`, 이름 바꾸기는 입력 단계의 `current`만). 그래서 반쯤 바뀐 상태는 없고, 남는 차이는 재시도 뒤 같은 view에 열려 있던 이름 바꾸기 입력·코드 동작 메뉴가 다시 보일 수 있다는 점입니다(원본 재mount는 닫힘). AI 인라인 제안(`editor_completion.inline`)은 그리기 단계의 `preview`가 `observe`로 요청을 시작할 수 있으나 view별 `close`가 있어도 실제 App 검사 고정물(AI 설정·응답 대역)이 커서 이번에는 닫지 않았고, 재시도 뒤 그 제안이 보일 수 있습니다. 세 가지 모두 테스트 부채로 root-boundary QA 8.5에 적었습니다.
6. panic pass에서 `show_document`가 `show_request_bounded` 앞에서 이미 넣은 출력(브레드크럼 클릭 intent, 충돌 배너 동작, 찾기 위젯 단축키의 `document_edits`, Markdown toolbar)은 잘라내지 않습니다. 10 문서 3.3 (d) 2.7 (가)의 "진입 직전 길이로 잘라내기"와 다른 의도된 차이입니다. 근거: A안에서 경계 안은 그리기 단계뿐이고 이 위젯들은 그 앞(경계 밖)에서 끝난 트랜잭션입니다. 원본에서 이 클릭·단축키는 render가 아니라 이벤트 handler에서 실행되어 뒤따른 render 오류가 되돌리지 않는 것과 같습니다. 그리기 단계와 그 뒤에서 나오는 출력(지역 명령 목록 `location_commands`·`documentation_host_commands`·`completion_host_commands`, formatting 입력, 메뉴, focus·keymap 대상, `FocusPane`)은 `let Some(output) = shown else { .. return }` 조기 반환으로 모두 버려집니다(`domains/editor.rs` `show_document`).
5. instance 규칙: 원본 경계는 slot 트리 경로 key라 트리 모양이 바뀌면 새로 mount되지만 native는 pane id입니다. 경계 상태는 그려지지 않은 frame 뒤 새 mount(`is_unmounted_while_hidden`)이므로 pane이 사라졌다 생기면 fallback이 풀립니다.

## 6. 남은 범위

- 루트 `errorBoundary.app` 경계(다음 묶음).
- 31-B3 fallback 픽셀 실기, 31-B4 keypress→paint 측정.
- 경계 밖 탭 내용(터미널·설정·미리보기·diff 등)의 읽기 전용 render 전환.
