# boundary-2 lane 2/4 tab-contents-b: 미리보기·검색 편집기·적재 화면 탭 내용 경계와 편집기 popup 세션 닫기 (shell-12, commands-ui-82)

> 작성일: 2026-12-01 · lane `lane/boundary-2`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-2`) · 근거: 메인 채택 결정(2026-12-01 사용자 결정 4번 "원본 범위 전체", `docs/acknowledge/2026-12-01-native-user-decisions.md`), 앞 묶음 QA `2026-12-01-native-lane-boundary-2-tab-contents-a.md`(공용 단계 형태 `PaintStage`, 3절 조사 표), `2026-11-30-native-lane-boundary-root-boundary.md`(8.5절 부채 1), `2026-11-30-native-lane-boundary-editor-boundary.md` 5.4

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 이 묶음 판정은 두 행 모두 partial입니다(7절).
- 이 묶음에서 끝낸 것(범위 1의 일부): 미리보기 전 종류(PDF·HWP·발표·스프레드시트·이미지·웹·동영상·오디오) 탭 내용, SearchEditor 탭 내용, File의 로딩·거절·실패·삭제된 원본 화면, Untitled의 로딩·실패 화면, 내용 없는 탭 화면(`tab.contentUnavailable`), 텍스트 편집기 경계 panic의 popup 세션 닫기(8.5절 부채 1: 이름 바꾸기 입력, 코드 동작 메뉴, AI 인라인 제안).
- 남긴 것(7절): Diff·ClaudeDiff 탭 내용, 텍스트 편집기 peek·popup의 그리기를 경계 안으로 옮기는 일, 텍스트 편집기 그리기 단계 밖 chrome(브레드크럼, 읽기 전용·충돌·유니코드 배너, Markdown toolbar·미리보기, 찾기 위젯, context menu, 색 선택기, 링크 hover, Git footer).

## 2. 원본 동작 근거

- 경계 범위: `src/widgets/app-shell/project-shell.tsx` 156행(보조 창 `auxiliary-window-shell.tsx` 138행)의 `errorBoundary.editorArea`가 모든 종류의 탭 내용을 감쌉니다(메인 확인). 재시도는 새 mount라 컴포넌트 지역 상태는 사라지고 store·react-query cache는 남습니다(`src/shared/ui/error-boundary.tsx` 32-126).
- 미리보기 지역 상태(`src/features/preview/`): `pdf-preview.tsx` 29-33(`currentPage` 1, `scale` 초기값), `hwp-preview.tsx` 50-53(`currentPage` 0), `presentation-preview.tsx` 19-21(`selectedIndex` 0), `spreadsheet-preview.tsx` 27(`activeSheetIndex` 0). 원본 바이트는 preview pane의 query cache(store)라 remount 뒤에도 다시 받지 않습니다. 그래서 재시도는 첫 페이지·첫 슬라이드·첫 시트와 초기 확대율로 시작하고 읽어 둔 원본은 그대로입니다.
- 검색 편집기(`src/widgets/search-editor/search-editor-pane.tsx`): 48행 `readSearchEditorMemory`로 기억을 읽고, 103-109행 자동 실행은 기억이 없을 때 effect에서 한 번, 111-113행 mount마다 검색어 입력 focus, 115-122행 unmount cleanup이 그때의 입력과 결과를 `writeSearchEditorMemory`로 기억합니다. 첫 render에서 오류가 나면 effect·cleanup이 돌지 않아 기억이 없고 재시도 mount가 탭 검색어로 다시 자동 실행합니다. 이미 그려진 편집기가 오류로 unmount되면 cleanup이 기억을 남겨 재시도 mount는 입력과 결과를 되살리고 자동 실행하지 않습니다.
- 편집기 popup: 원본 재시도는 새 Monaco 인스턴스라 이전 인스턴스의 rename input, code action 메뉴(lightbulb), inline suggestion이 없습니다(editor-boundary QA 5.4, root-boundary QA 8.5 부채 1).

## 3. 조사 표: 현재 코드 기준 경계 안과 밖

tab-contents-a QA 3절 형식입니다. 바뀐 행에 "(이번)"을 붙였습니다. 3.1(셸 자체 렌더), 3.2(셸이 `uncaught`로 부르는 host 작업), 3.4(셸 밖 앱 코드)는 tab-contents-a QA와 같습니다.

### 3.3 `tab_content`의 탭 종류별

| 탭 | 입력 단계(경계 밖) | 그리기 단계(경계 안) | 적용 단계(그리기가 끝났을 때만) | 상태 |
| --- | --- | --- | --- | --- |
| File·Untitled·AppFile 텍스트 편집기 | `EditorStore` 문서·undo·선택·IME, 1회성 요청 | `&EditorStore` 읽기, `ViewWrite` 기록, provider view 상태 | 뷰 상태·표시 cache·peek·popup, 변경 보고·focus·keymap 대상 | 그리기 단계 안(앞 lane). (이번) panic이면 discard가 그 pane view의 이름 바꾸기 세션, 코드 동작 메뉴, AI 인라인 제안도 닫음. peek·popup 그리기와 그리기 단계 밖 chrome은 밖(남음) |
| Terminal·Settings·AppFile 적재 전·실패 | tab-contents-a QA 3.3 | | | 경계 안 |
| (이번) Untitled 로딩·실패 | 적재 요청(`load_untitled`) | 실패 문구 또는 spinner | 없음 | 경계 안 |
| (이번) File 로딩·거절·실패·삭제된 원본 | 적재 요청(`load_files`) | spinner, 거절 화면(`file_loading::show_refused`), 실패 문구, 원본 삭제 배너·초안 본문 | 거절 화면 명령, "다른 이름으로 저장"(`save_missing_drafts`) | 경계 안 |
| (이번) 내용 없는 탭(`show_unavailable_tab`) | 없음 | 제목과 `tab.contentUnavailable` | 없음 | 경계 안 |
| (이번) 미리보기 PDF·HWP·발표·스프레드시트 | `focused` 해제, 적재 요청(`load_*_previews`, 탭별 원본 적재는 cache의 `begin`이 중복 제거) | 각 surface(`ensure`, 탭별 view 상태 `change`/`select`/열 너비 측정, 원본·texture 읽기) | tooltip trigger, 외부 앱 열기(`OpenPath`), `FocusPane` | 경계 안. panic이면 그 탭 view 상태 `remount`(첫 페이지·초기 확대율·첫 슬라이드·첫 시트), 원본·texture·적재 상태 유지 |
| (이번) 미리보기 이미지 | 애니메이션 frame 진행(`previews.advance`, 경로별 공유 texture), 적재 요청 | 이미지·디코드 실패 이름·실패 화면 | 외부 앱 열기, `FocusPane` | 경계 안 |
| (이번) 미리보기 웹·동영상·오디오 | 적재 요청(`load_web_previews`) | WKWebView 배치 계산(`Placement`), 실패 화면 | 배치 반영(`web_placements`), 외부 앱 열기, `FocusPane` | 경계 안. panic pass에는 배치를 보내지 않음 |
| (이번) SearchEditor | 본문 mount(`search_editors.mount`), 처음 만든 본문의 자동 실행 준비(`auto_run`: 패널 상태와 stream 시작) | `Panel::show`(패널 입력·결과·스크롤 view 상태), 지연 아이콘 목록 | 아이콘 채우기, tooltip, 자동 실행·실행 요청(`RunSearch`·최근 검색어), 결과 열기 | 경계 안. panic이면 `Editors::discard`(아래 4.1) |
| Diff·ClaudeDiff | | (경계 없음) | diff 편집기가 `&mut EditorStore`로 문서 편집, `git_editors` | 밖(남음, 7절) |

## 4. 구현

### 4.1 앱(`native/taide-native-app`)

- `src/domains/editor.rs`
    - `AreaStage::paint`: 호스트 closure가 끝난 뒤 inspection 주입 지점(`paint_point`)을 자동으로 둡니다. 그래서 `AreaStage`로 그리는 모든 탭 종류에 그리기 단계 끝 주입 지점이 생기고, 앞 묶음이 설정·앱 파일 closure 끝에 직접 둔 두 지점은 같은 자리라 지웠습니다(터미널의 중간 지점은 그대로).
    - `tab_content`: Untitled 로딩·실패, File 삭제된 원본·거절·실패·로딩 화면을 입력(적재 요청) → `AreaStage` 안 그리기 → `Some`일 때만 적용(거절 화면 명령, 초안 저장)으로 나눴습니다. 화면 순서와 조건은 그대로입니다(Untitled는 실패가 있으면 문서보다 먼저, File은 삭제된 원본 → 거절 → 실패 → 로딩).
    - `discard_editor_region`: 그 pane의 view마다 `editor_completion.inline.close`(AI 인라인 제안), `editor_rename.state.close`(이름 바꾸기 세션), `editor_code_actions.state.dismiss`(코드 동작 메뉴)를 더 부릅니다.
- `src/application.rs` `show_unavailable_tab`: 그리기를 `AreaStage` 안으로 옮겼습니다(SearchEditor·Diff의 잘못된 탭에서도 부름).
- `src/domains/preview.rs` `show_preview_tab`: 3.3 표대로 입력(적재 요청, 이미지 frame 진행) → `AreaStage` 안 그리기(지역 출력 `PreviewPaint { tooltips, external, placement, is_pressed }`) → 적용으로 나눴습니다. 종류별 surface 호출은 그대로이고, 출력을 `self`에 바로 넣던 곳만 지역 출력으로 바꿨습니다. panic(`None`)이면 그 탭 view 상태를 `remount`합니다. egui 기억 상태(스크롤 위치 등)는 경계 scope의 id가 재시도마다 바뀌므로(`show_instance`의 `generation`) 따로 지우지 않습니다.
- `src/preview_pdf.rs`·`preview_hwp_cache.rs`·`preview_presentation_cache.rs`·`preview_spreadsheet_cache.rs`: `remount(tab)`(선택만 처음 값으로, 원본·texture·적재 상태는 유지).
- `src/domains/explorer_search.rs` `show_search_editor_tab`: 입력(mount, 자동 실행 준비) → `AreaStage` 안 `Panel::show` → `Some`이면 기존 적용(아이콘, tooltip, 실행, 결과 열기). `None`이면 `Editors::discard` 뒤 멈춘 session을 stream에서 지우고 `CancelSearch`를 보냅니다(목록 밖으로 숨겨질 때 `unmount_hidden` 처리와 같은 순서).
- `src/search-editor.rs` `Editors::discard(tab, is_created)`: 그 pass가 만든 본문이면 항목을 지우고(재시도가 탭 검색어로 다시 만들고 자동 실행), 아니면 mount 표시만 내려(재시도 mount가 focus nonce를 올림) 입력·결과를 기억합니다. 둘 다 진행 중 검색은 `Panel::stop`으로 멈춰 취소할 session을 돌려줍니다.
- `src/editor-rename.rs` `State::close(view)`: 그 view가 시작했거나 보이는 세션을 지웁니다(적용 중인 이름 바꾸기는 끝까지 둠). `Entry` drop이 취소 신호를 보내므로 늦게 온 prepare 응답은 버려집니다.
- `src/editor-code-actions.rs` `State::dismiss(view)`: 토큰 없이 `close`와 같은 규칙으로 owner나 source view의 메뉴를 닫습니다(받은 목록이 있으면 메뉴만 닫고 lightbulb 후보는 유지, 적용 중이면 그대로).

### 4.2 UI crate·taide-model

- 변경 없음. 그래서 remote-web의 wasm32 lib check와 `--tests --features inspection` 컴파일은 이 묶음 변경으로 바뀌지 않으며 다시 실행하지 않았습니다(앞 묶음 tab-contents-a QA 5절 결과 이후 UI crate 소스 변경 없음).

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-2`를 붙였습니다(아래 표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| 앱 `cargo check --lib`(구현 중) | 통과. 경고는 기존 것뿐이고 새 코드의 `for` over `Option` 경고 1건은 `if let`으로 고침 |
| 앱 lib `-- --test-threads=2 tab_boundary_tests dismiss는`(첫 실행) | tab_boundary 7 통과(앞 묶음 3, 새 App 4), 새 단위 검사 1 실패: 시험 고정물의 store 용량 제한으로 다른 view를 붙이지 못함(`Capacity`, 검사 코드 문제). 다른 view 대조를 빼고 다시 실행(아래) |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_boundary_tests error_boundary string_audit editor_code_actions editor_rename css_tests preview search_editor search_panel missing_draft untitled file_loading settings_tests terminal_agent_tests`, 휴지통 검사 3개 `--skip` | 210 통과, 실패 0(`string_audit` 포함, 새 사용자 문구 없음: 쓰인 키는 모두 기존 카탈로그 키) |
| `cargo fmt -- --check`(앱) | rustfmt 차이(새 검사 코드 11곳, `preview.rs` 2곳)를 Edit로 고친 뒤 통과. 고친 것은 줄바꿈뿐 |
| 앱 `cargo check --all-targets` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`(줄 이동), `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 `cargo check --lib --features inspection`(실기 유발 수단 코드) | 통과, 경고는 기존 것 |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_code_actions editor_rename search_editor`(fmt와 단위 검사 수정 뒤) | 36 통과, 실패 0(tab_boundary 7, 새 단위 검사 `dismiss는…` 포함) |

새 검사(앱 lib, `src/application-tab-boundary-tests.rs`와 `src/editor-code-actions-tests.rs`):

1. App `실제_app은_발표_미리보기_그리기_panic을_그_pane만_fallback으로_바꾸고_원본을_유지하며_재시도로_첫_슬라이드부터_새로_mount한다`: 왼쪽 pane에 두 슬라이드 `deck.pptx`(검사가 zip으로 만듦) 미리보기, 오른쪽 파일 편집기. 둘째 슬라이드 버튼 클릭으로 선택 1 → 주입(`inject_paint_panic(EditorArea, 왼쪽 pane)`, 주입 지점은 `AreaStage` closure 끝) → 그 frame에 fallback 문구 3개, alert가 슬라이드 버튼 자리를 덮고 오른쪽 편집기 본문과 겹치지 않음, 탐색기 행과 상태 표시줄 문제 토글 유지. 선택은 0(새 mount), 읽어 둔 outline은 같은 `Arc`(원본 유지). 4 frame 동안 fallback 유지·슬라이드 버튼 없음. 재시도 뒤 슬라이드 버튼이 다시 그려지고 선택 0, outline 같은 `Arc`.
2. App `실제_app은_검색_편집기_그리기_panic에서_그_pass가_만든_본문은_잊어_재시도로_다시_실행하고_기억한_본문은_입력과_결과를_유지한다`: 왼쪽 SearchEditor(`needle`). 첫 frame 전에 주입 → 본문을 처음 만든 pass가 panic → fallback, `search_editors`에 그 탭 본문 없음(4 frame 동안). 재시도 → 본문이 다시 만들어지고 자동 실행(`generation > 0`). 두 번째 주입(기억된 본문) → fallback, 본문과 `generation` 유지. 재시도 뒤 4 frame에도 `generation` 그대로(자동 실행 없음, 원본 `restored`).
3. App `실제_app은_파일_적재_실패_화면_그리기_panic을_그_pane만_fallback으로_바꾸고_재시도로_같은_실패를_다시_그린다`: 왼쪽 탭이 없는 파일 → 적재 실패 문구(`toast::describe_error`). 주입 → fallback, 실패 문구 없음(4 frame), 재시도 뒤 같은 실패 문구와 같은 `failed` 항목.
4. App `실제_app은_이름_바꾸기_입력을_연_편집기_그리기_panic에서_그_세션을_닫아_재시도_뒤에_입력을_다시_보이지_않는다`: 왼쪽 `left.scss` 편집기에서 `$gap` 위 F2 → 내장 rename prepare(`editor_rename.state.prepared()`의 이름 `$gap`). 주입(텍스트 편집기 그리기 closure의 UI 주입 지점) → fallback, 세션 없음. 재시도 뒤 본문 다시 mount, 4 frame 동안 세션 없음(8.5절 부채 1의 이름 바꾸기 입력).
5. 단위 `dismiss는_토큰_없이_owner나_source의_열린_메뉴를_닫고_요청을_취소하지_않는다`: 받은 quick fix 목록의 메뉴를 열고 owner view로 `dismiss` → 메뉴 닫힘, 요청 취소 없음. 다시 열고 source view로 `dismiss` → 닫힘.

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`/`show_auxiliary_windows` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_preview_tab` / `show_search_editor_tab` / File·Untitled 화면 / `show_unavailable_tab` → `AreaStage::paint` → `error_boundary::show_instance(Region::EditorArea, pane)`. 텍스트 편집기 panic은 `show_document` → `show_request_bounded` → 셸의 `discard_editor_region`. App 검사 1~4가 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 미리보기·검색 편집기·실패 화면 그리기가 어느 경계 안에도 없어 `paint_point`가 활성 경계를 찾지 못하므로 주입이 터지지 않고 App 검사 1~3이 fallback 단언에서 실패합니다. App 검사 4는 discard가 이름 바꾸기 세션을 닫지 않아 `prepared().is_none()` 단언에서 실패하고, 단위 검사 5는 `dismiss`가 없어 컴파일되지 않습니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 이 탭 종류들의 그리기마다 `show_instance` 하나(`catch_unwind`와 `scope_builder`)와 작은 지역 출력(미리보기 `PreviewPaint`)입니다. 큰 복제는 없습니다(이미지 texture는 `TextureHandle` 참조 복제). 같은 frame 반영: 검색어 입력은 지금처럼 그리기 단계의 패널 입력이 그 frame에 그려지고, 적용(실행 요청)만 그리기 뒤입니다.

## 6. 원본과 다르게 둔 점(근거)

1. 미리보기 view 상태의 위치: 원본은 컴포넌트 지역 상태(`useState`)이고 native는 앱의 탭별 cache 항목(`selection`, `page`, `selected`) 안에 있어 surface가 그리기 중에 바꿉니다. 이 항목은 그 탭(그 pane의 경계 instance)이 소유한 view 상태로 보고, panic이면 `remount`로 처음 값으로 돌립니다(메인 결정의 "영역 instance가 소유한 view 상태"). 같은 cache의 원본·texture·적재 상태(`active`, `token`, `loading`)는 그리기가 바꾸지 않습니다. 스프레드시트 열 너비 측정(`set_column_widths`)은 데이터에서 계산한 완성 항목만 넣는 표시 cache라 남깁니다.
2. 미리보기 적재 요청은 입력 단계라 panic pass에도 보냅니다. 원본도 preview pane의 데이터 조회가 render 오류와 무관하게 진행되고, 각 cache의 `begin`이 중복 요청을 걸러 냅니다. 설정 자원 요청(tab-contents-a QA 6절 5)과 같은 규칙입니다.
3. 이미지 애니메이션 frame 진행(`advance`)은 경로별 공유 texture를 바꾸므로 입력 단계(그리기 앞)로 옮겼습니다. 원본의 `<img>` 재생도 React render와 무관합니다.
4. 웹 미리보기 배치: panic pass와 fallback 동안에는 그 탭의 WKWebView 배치를 보내지 않아 web view가 그려지지 않습니다. 원본은 fallback 동안 iframe이 unmount됩니다.
5. 검색 편집기: 그 pass가 만든 본문을 지울 때 시작만 하고 보내지 않은 자동 실행의 session도 stream에서 지우고 `CancelSearch`를 보냅니다. 백엔드에 그 session의 작업이 없으면 취소 결과는 버려집니다(`explorer_search.rs` `Command::CancelSearch` 처리의 `let _ =`). panic pass의 패널 입력(그리기 중 텍스트 편집)은 기억에 남을 수 있습니다. 원본은 마지막으로 commit된 입력을 기억합니다. 패널 입력 전체를 checkpoint하려면 결과 목록까지 복제해야 해 매 frame 큰 복제 금지 규칙과 맞지 않아 두지 않았습니다(8절 2).
6. 코드 동작 `dismiss`: 받은 목록이 있고 고르는 중이 아니면 메뉴만 닫고 lightbulb 후보는 남깁니다(사용자가 Escape로 닫을 때와 같은 `close` 규칙). 원본 재mount의 lightbulb는 새 인스턴스가 커서 위치에서 다시 조회하므로 같은 후보가 다시 보입니다.
7. 이름 바꾸기 `close`: 편집 적용 중인 이름 바꾸기는 닫지 않습니다. 원본도 rename의 workspace edit 적용은 편집기 dispose와 무관하게 끝납니다.

## 7. 판정과 남은 범위

- shell-12, commands-ui-82: partial. 이번 묶음으로 그리기 단계 경계 안에 들어온 것: 미리보기 전 종류(PDF·HWP·발표·스프레드시트·이미지·웹·동영상·오디오), SearchEditor, File 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패, 내용 없는 탭 화면. 텍스트 편집기 경계 panic은 이제 이름 바꾸기 세션·코드 동작 메뉴·AI 인라인 제안도 닫습니다(8.5절 부채 1 해소).
- 남은 것:
    1. Diff·ClaudeDiff 탭 내용. `taide_native_ui::diff_view::show`가 두 편집기의 `show_request_with_extras`(입력·그리기·적용을 한 호출에서 `&mut EditorStore`로 실행)와 diff chrome(접힌 구역 막대, overview, 이동 화살표, lightbulb, 스크롤 동기화 `set_view_state`)을 한 함수에서 섞어 실행합니다. 경계 안에 넣으려면 (가) `NativeEditor::show_request_staged`와 `PaintStage`를 crate 안에 열어 각 side 편집기의 그리기 단계만 그 pane 경계 안에서 돌리고 side가 panic하면 diff `State` 기억을 지우고 출력(`lane_press`, `revert`)을 버리는 `diff_view::show_bounded`를 더하거나, (나) 두 side의 입력 단계를 먼저 모두 실행한 뒤 두 side의 그리기와 diff chrome을 한 경계 closure에서 그리는 단계 분리가 필요합니다. (가)는 diff chrome panic을 경계 밖(앱 종료)으로 남기고, (나)는 편집기 단계 함수 분리가 필요한 큰 변경입니다. ClaudeDiff의 수정 쪽 편집(문서 편집)은 두 안 모두 경계 밖 입력 단계입니다.
    2. 텍스트 편집기 peek·popup의 그리기를 경계 안으로 옮기는 일. 지금은 `show_request_staged`의 적용 단계(경계 밖)에서 `&mut EditorStore`로 입력과 그리기를 함께 하는 위젯들입니다: peek(`locations.paint`, 편집 가능한 내장 편집기), AI 편집(`ai_edit.show`), 이름 바꾸기(`rename.show`), 코드 동작(`code_actions.show`), 돌려준 이벤트 재처리(`body_input`), 완성(`completion.paint`), inline suggest toolbar(`completion.command`), hover·signature(`documentation.paint`), 정의 링크(`definition_link.paint`). 위젯마다 입력(키·클릭 결과)과 읽기 전용 그리기, 동작 반환을 나누고 적용 단계가 동작을 실행하게 바꿔야 합니다(터미널 메뉴의 `MenuEffect`와 같은 형태). 이 묶음은 panic 뒤 세션이 남지 않게 하는 discard 쪽(부채 1)만 끝냈습니다.
    3. 텍스트 편집기 그리기 단계 밖 chrome: 브레드크럼(`show_breadcrumbs`), 읽기 전용·충돌·유니코드 배너, Markdown toolbar·영역 나누기·미리보기(`editor_markdown.toolbar`/`regions`/`show`), 찾기 위젯(`editor_find_widget::show`, `&mut EditorStore`), context menu(`editor_context_menu::show`), 색 선택기(`colors.show`), 링크 hover, Git footer(`show_git_editor`). 모두 `show_document` 안에서 경계 밖에 그려집니다(editor-boundary QA 5.2).
    4. 범위 2(프로젝트 편집기 영역 경계: 탭 바·pane tree·분할 경계·문제 패널), 범위 3(탐색기 begin/finish·상태 표시줄 준비/적용), 범위 5(루트 경계의 셸 밖 UI).
- 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트 항목입니다.

## 8. 테스트 부채

1. 미리보기 종류별 App 검사: 발표만 실제 App 검사가 있습니다. PDF·HWP·스프레드시트·이미지·웹은 같은 `show_preview_tab` 경로와 같은 `PreviewPaint`·`remount` 규칙이지만 실제 파일 고정물(PDF·HWP 렌더러, xlsx)이 커서 이번에는 두지 않았습니다. 위험: 종류별 `remount`가 첫 페이지 값을 잘못 고르면 재시도 뒤 페이지가 다를 수 있음(코드상 각 cache `View::new`의 초기값과 같음). 시점: 미리보기 종류별 고정물을 쓰는 묶음.
2. 검색 편집기 panic pass의 입력: 그리기 중 바뀐 검색어 입력이 기억에 남는 차이(6절 5)를 확인하는 검사는 없습니다. 조건: 검색어 입력에 글자를 넣은 frame에 panic. 위험: 재시도 뒤 그 글자가 남음(원본은 commit 전 입력이 사라짐). 시점: 검색 패널 입력을 다시 다룰 때.
3. 웹 미리보기 배치 폐기: WKWebView 배치는 검사 환경에 web bridge가 없어 실제 App 검사가 없습니다. 위험: 낮음(지역 출력 `placement`를 `Some`일 때만 반영). 시점: 웹 미리보기 실기 체크시트.
4. AI 인라인 제안과 코드 동작 메뉴의 실제 App 경로: 닫기 호출은 discard에 있고 코드 동작은 단위 검사가 있지만, AI 응답 대역과 LSP 코드 동작을 쓰는 실제 App 검사는 없습니다(이름 바꾸기만 실제 App 검사). 위험: 낮음(같은 discard 경로). 시점: popup 그리기를 경계 안으로 옮기는 묶음(7절 2).
5. 거절·삭제된 원본·Untitled 화면: 실패 화면만 실제 App 검사가 있고 같은 `AreaStage` 경로입니다. 거절은 큰 파일, 삭제된 원본은 hot-exit 초안 고정물이 필요합니다. 위험: 낮음. 시점: 파일 적재 화면을 다시 다룰 때.

## 9. 실기에서 fallback을 보는 수단(체크시트 "뒤 단계" (나))

- tab-contents-a QA 9절의 수단(`inspection` 빌드 + `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea`)이 이제 `AreaStage`로 그리는 모든 탭 종류(터미널, 설정, 적재 전 앱 파일, 미리보기 전 종류, 검색 편집기, 파일 로딩·거절·실패·삭제된 원본, Untitled 로딩·실패, 내용 없는 탭)에서 처음 그려지는 하나의 그리기 끝에서 한 번 panic합니다. 텍스트 편집기·Diff는 이 변수로 터지지 않습니다.
- 실행 예: `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea cargo run --manifest-path native/taide-native-app/Cargo.toml --features inspection -- --data-dir <절대 경로>` 후 PDF·이미지 파일이나 검색 편집기를 엽니다. 다시 보려면 앱을 다시 실행합니다.
- 제품 빌드: 주입 지점(`paint_point`)은 `AreaStage` 안에서도 `#[cfg(any(test, feature = "inspection"))]`라 기본·release 빌드에는 없습니다.
