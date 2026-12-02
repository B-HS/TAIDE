# boundary-diff lane 1/1 diff-paint: Diff·ClaudeDiff·파일 이력 diff 본문 그리기의 경계 안 전환 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · 브랜치 `lane/boundary-diff`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-diff`, 기준 커밋 `d80bf720`) · 커밋하지 않음(메인이 병합)

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능, 기능표에서 partial). 이 lane은 남은 세 지점 중 "Diff·ClaudeDiff와 파일 이력 diff 본문"(root-overlays-verdict QA 7.1절 첫째·둘째 행)만 맡습니다. 텍스트 편집기 peek·popup은 boundary-popups, 텍스트 편집기 chrome·Git footer는 boundary-chrome lane입니다.
- 메인 채택 결정(lane 지시 1~7, diff a~e)을 그대로 구현했습니다. 기능표 행과 `docs/handoff` 영역 문서는 lane 규칙대로 고치지 않았고, 판정 제안은 7절에 적습니다.

## 2. 원본 동작 근거

- `src/widgets/app-shell/project-shell.tsx` 150~160행: 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용(Diff·CommitFileDiff·ClaudeDiffPane 포함)·문제 패널을 감쌉니다. native는 결정 4(두 겹)로 pane 단위 `Region::EditorArea`가 탭 내용을 덮습니다.
- `src/shared/ui/error-boundary.tsx`: 재시도는 새 mount입니다. `DiffPane`·`ClaudeDiffPane`의 Monaco DiffEditor(접힌 구역 펼침, 이동 비교, 전구 메뉴, 분할 위치, `renderSideBySide` 같은 컴포넌트 지역 상태)는 처음 상태로 돌아가고, react-query cache(git diff 응답)와 store(Claude 대기 요청의 편집 내용, 설정)는 남습니다.
- React 경계는 render 오류만 잡습니다. 키·클릭 처리(Monaco 입력, stage lane 누름, 수락·거절 클릭)는 이벤트 핸들러라 경계 대상이 아닙니다(결정 5). 파일 이력 패널(`file-history-panel.tsx`)은 Radix Dialog portal이지만 React 트리상 루트 경계 아래라 그 render 오류는 루트 fallback입니다(lane 지시 c).
- 근거 문서: `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, root-overlays-verdict QA 3.3·7.1절, tab-contents-b QA 3~7절(7절 1 (가)(나)), editor-boundary QA.

## 3. 조사 표: 현재 코드 기준 경계 안과 밖

verdict QA 3.3절 형식입니다. 이번에 바뀐 행에 "(이번)"을 붙였습니다.

### 3.1 `diff_view`(UI `native/taide-native-ui/src/diff-view.rs`)

경계용 진입 `show_bounded`(2751행)는 `show_staged`(2805행)를 경계 key와 함께 부르고, 경계 없는 `show`(2732행)는 같은 함수를 경계 없이(`Infallible`) 부릅니다. 각 조각은 `part`(1134행)가 `error_boundary::catch_outside`로 같은 key에 합류시킵니다(fallback 중이면 실행하지 않음, panic이면 그 instance 실패와 pass 폐기).

| 단계 | 하는 일 | 경계 |
| --- | --- | --- |
| 입력 | 각 side 편집기의 `show_request_staged` 입력 단계(키·IME·클립보드·명령, 1회성 요청 take), side 장식 layer 만들기, `Tokens::tokens`(구문 강조 catch-up: side 편집기 앞, inline이면 원본 문서도 chrome 앞에서) | 밖 |
| (이번) 그리기: 배치 조각 `LAYOUT_PAINT_POINT` | `State` 읽기와 flush, overview 열 배경·interact, 미변경 영역·breadcrumb·문자 변경·filler·zone 계산(inline은 원본 줄 번호 열 폭 측정 포함, 좌우는 분할·이동 폭) | 안(`catch_outside`) |
| (이번) 그리기: side 편집기 `ORIGINAL_PAINT_POINT`·`MODIFIED_PAINT_POINT` | 새 `NativeEditor::show_request_joined`(UI `editor_surface.rs` 1865행)가 `JoinedBoundary`(1049행) 단계로 그리기 closure를 같은 key에 합류. 그리기 끝 named 지점은 side salt 이름 | 안 |
| 적용: side 편집기(그 side 그리기 직후) | `show_request_staged` 적용 단계(`UI/editor_surface.rs` 4720~4754행 `ViewWrite` 반영: 포인터 선택·스크롤·접기 클릭·reveal 요청, 표시 cache, 스크롤바 fill) | 밖. 단 pass 끝이 아니라 그 side 그리기가 끝난 직후에 실행되어 뒤 조각의 성공을 기다리지 않습니다. 뒤 조각이 panic해도 이미 끝난 side의 쓰기(`ViewWrite::Pointer`의 `set_composition(None)`·`break_undo_group`·`set_view_state`·`set_wrap_affinities`, `ViewWrite::State`, 접기 클릭, reveal 요청)는 남습니다. 좌우 보기의 원본 side는 수정 side·chrome panic에, 수정 side는 좌우·inline 모두 chrome panic에 해당합니다(수정 10.1, 6절 1). 스크롤바 fill 그리기는 boundary-popups lane이 옮김(popups lane 병합 뒤 닫힘) |
| (이번) 그리기: chrome 조각 `CHROME_PAINT_POINT` | 빈 변경 막대·+/- 표시·빗금 filler·삭제 줄 띠(inline)·원본 줄 번호·전구 메뉴·접힌 구역 막대·fold glyph·overview ruler·revert 열·이동 표시와 연결선·그림자·분할선·sash drag·스크롤 동기화 계산·lane 누름 | 안. 상태 변경은 지역 출력 `Effects`(1234행)로만 남김 |
| (이번) 적용 | `Effects::apply`: 선택 reveal 요청, `scroll_by`(막대 펼침·overview·revert 열 휠), 좌우 스크롤 동기화 `set_view_state`, 전구 메뉴 복사 `copy_text`, egui temp `State` 저장, `Output`(lane_press·revert) 반환 | 밖, 모든 조각이 끝났을 때만 |
| (이번) panic·fallback | 출력 버림(`None`), `forget`(1280행): diff `State`(펼침·compare·전구·drag·분할·동기화 기억) 삭제, 전구 메뉴 popup 닫기, 두 side 편집기 위젯 상태(`InputState`) 삭제 | 밖 |

### 3.2 세 호출자(앱 `native/taide-native-app/src/domains/git.rs`)

| 호출자 | 입력 단계(경계 밖) | 그리기 단계(경계 안) | 적용 단계(그리기가 끝났을 때만) | fallback |
| --- | --- | --- | --- | --- |
| (이번) Diff 탭 `show_diff_tab`(2962행)·`show_diff`(3096행) | `DiffShown` intent(cache 관찰), Alt+\ `ToggleDiffSideBySide`, `take_fresh`, `open_surface`(1200행: 가상 문서 open/replace, attach_view) | `paint_joined`(88행, named 지점 `DIFF_TAB_PAINT_POINT`): 배경·로딩·실패 문구(`loaded_diff`), `paint_surface`(1268행) → `show_bounded`: 3.1의 조각들. key = 그 pane의 `(Region::EditorArea, pane instance)` | `syntax.show_lines`, `StageHunk` intent | 실패면 `show_diff_fallback`(3077행)이 탭 내용 rect 전체에 그 pane 경계 fallback을 그리고(같은 pass), 셸이 `discard_editor_region` |
| (이번) ClaudeDiff 탭 `show_claude_diff_tab`(3178행) | `take_fresh`, `open_surface`, 수정 쪽 문서 편집(side 편집기 입력 단계) | `paint_joined`: 배경과 수락·거절 막대, `paint_surface` → `show_bounded` | `RevertClaudeDiff`, `ResolveClaudeDiff`(수락·거절), `syntax.show_lines` | 같음. `ClaudeDiffShown`(편집 뒤 hunk 재계산 관찰)은 입력 단계 결과라 panic pass에도 보냄 |
| (이번) 파일 이력 drawer `show_git_file_history`(2595행) | cache 관찰, `diffs.shown`, `take_fresh_in`·`open_surface`를 drawer의 `catch_outside(root)` 앞에서 실행 | drawer 머리·목록·실패 문구는 기존처럼 `catch_outside(root)`, diff 본문 조각은 `paint_surface(Some(root))`로 루트 key에 합류 | drawer 동작, `syntax.show_lines` | 루트 fallback(창 전체). drawer가 돌아온 뒤 루트가 실패면 그 pass drawer 동작을 버림 |
| Git footer 충돌 비교 대화상자 `show_conflict_compare`(`APP/git-editor.rs` 658행) | (변경 없음) | `show_surface`(1255행, 경계 없는 호환 함수) | | 밖(남음, 7절). 이 lane 범위 밖(Git footer) |

이 표의 "적용 단계(그리기가 끝났을 때만)" 열은 호출자가 적용하는 것만 적었습니다. 각 side 편집기 자신의 적용 단계는 3.1 표 넷째 행처럼 그 side 그리기 직후에 실행되어 이 조건을 만족하지 않습니다(6절 1, 수정 10.1).

### 3.3 verdict QA 3.3절 표의 갱신 행

| 탭 | 입력 단계(경계 밖) | 그리기 단계 | 적용 단계 | 상태 |
| --- | --- | --- | --- | --- |
| (이번, 수정 10.1에서 고침) Diff·ClaudeDiff | cache 관찰, 가상 문서 open/replace·attach, 두 side 편집기 입력 단계(ClaudeDiff 수정 쪽 문서 편집 포함), Alt+\ 전환 | 배경·로딩·실패 화면·수락·거절 막대, diff 배치, 두 side 편집기 그리기 단계, diff chrome | 모든 조각이 끝났을 때만: diff `Effects`, stage·되돌리기·수락·거절 intent, 구문 강조 줄. 그 side 그리기 직후(pass 끝을 기다리지 않음): side 편집기 적용 단계 | 그리기는 경계 안(pane `Region::EditorArea`). 남은 차이 둘: (1) side 편집기 적용 시점. 좌우 보기에서 수정 side나 chrome이 panic하면 원본 side의 쓰기가, 좌우·inline 모두 chrome이 panic하면 수정 side(ClaudeDiff에서는 편집 가능한 문서)의 쓰기가 남음(6절 1). popups lane이 `show_request_staged`를 단계별로 나눌 때 닫힘. (2) side 편집기 적용 단계 안의 스크롤바 fill. popups lane 병합 뒤 닫힘. 바깥 편집기 영역·루트 재시도: fallback 동안 그리지 않은 diff 탭의 view가 떼어지고 재시도 때 새 `ViewId`로 붙어 diff 기억·전구 popup·side 위젯 상태도 새 mount(수정 10.2, App 검사 4) |

verdict QA 3.2절의 `uncaught` 표에서 "(이번) git 파일 이력 drawer 안의 diff 본문 `show_surface`" 행은 다음으로 바뀝니다: drawer 안 diff 본문은 `uncaught` 안에 남는 것이 두 side 편집기의 입력·적용 단계, `Effects::apply`, `syntax.show_lines`뿐이고(그리기 단계가 아님), 그리기 조각은 그 안에서 루트 key의 `catch_outside`가 잡습니다(6절 3).

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/error-boundary.rs`: lane 지시의 `inject_paint_panic_at`·`paint_point_at`을 `paint_point` 바로 뒤에 넣었습니다(539·556행). rustfmt가 두 함수의 긴 줄 두 곳을 줄바꿈했습니다(8절 1).
- `src/editor_surface.rs`(지정 구간에 추가만, `show_request_staged` 본문과 `PaintStage` 정의는 그대로):
    - `JoinedBoundary`(1049행): `PaintStage` 구현. 그리기 closure를 `catch_outside(boundary)`로 실행하고, inspection이면 끝에 `paint_point_at(point)`를 둡니다. fallback은 그리지 않습니다(호스트가 그림).
    - `show_request_joined`(1865행): `show_request_with_extras`와 같은 인자(+`JoinedBoundary`)로 `show_request_staged`를 지금 인자 그대로 부릅니다. 경계가 fallback이면 입력 단계 없이 `None`.
    - `forget_widget_state`(1903행): 그 view의 `InputState` 삭제.
- `src/diff-view.rs`:
    - `show`(서명·동작 유지)와 `show_bounded`(새 진입)가 `show_staged`를 공유합니다. 조각 실행은 `part`, 경계 표시는 `Joined<Skipped>`(경계 없으면 `Infallible`이라 `show`에 실패 경로가 없음).
    - 앞부분 계산을 배치 조각(반환 구조 `Prepared`), 각 branch의 side 앞 계산을 배치 조각, side 뒤를 chrome 조각으로 감쌌습니다. 코드 내용은 그대로이고 `store` 변경만 지역 출력으로 바꿨습니다: `reveal_selections`·`revert_gutter`는 `&EditorStore`와 `Effects`를 받고, `removed_band_menu`의 복사는 `Effects.copied`로 미룹니다. 적용 순서는 이전 변경 순서와 같습니다(reveal → 막대·overview 스크롤 → revert 열 휠 → 동기화).
    - `Side.presentation`을 참조에서 소유로 바꿨습니다(이전에도 side마다 복제하던 값이라 복제 증가 없음). `modified_changes.whole_lines`·`modified_collapse.backgrounds`는 `mem::take`로 꺼냅니다(배치 조각이 반환하는 구조에 부분 이동 값을 넣지 않기 위해).
    - `forget`(pub): 3.1의 panic·fallback 정리. 호스트 자기 조각이 diff 전에 실패했을 때도 부릅니다.
    - inline chrome의 삭제 줄 구문 색: `paint_removed_lines`는 `Tokens`를 받지 않고, chrome 조각 앞(경계 밖)에서 `tokens.tokens(store, original)`로 한 번 구한 `Option<&EditorTokens>`만 받습니다. 그리기 안에서는 구문 강조 cache를 따라잡지 않는 것이 타입으로 정해집니다(수정 10.3).
    - inspection 전용 공개 상수 `LAYOUT_PAINT_POINT`·`ORIGINAL_PAINT_POINT`·`MODIFIED_PAINT_POINT`·`CHROME_PAINT_POINT`.

### 4.2 앱(`native/taide-native-app`)

- `src/domains/git.rs`:
    - `open_surface`(입력 단계), `paint_surface`(그리기 + 적용, `Option<(Region, Id)>` 경계), `show_surface`(경계 없는 호환 함수: 서명의 인자 모양을 유지해 `git-editor.rs`를 고치지 않음, 반환은 `AppResult<Option<Output>>`).
    - `take_fresh(ui)`는 그대로 두고 `Ui` 없이 쓰는 `take_fresh_in(context)`를 더했습니다(drawer 입력 단계용).
    - `paint_joined`: 탭 자기 조각을 pane 경계에 합류(named 지점 `DIFF_TAB_PAINT_POINT`).
    - `show_diff_tab`·`show_diff`·`show_claude_diff_tab`: 3.2 표대로 나눴고, 자기 조각이 실패하면 `forget_diff`(views를 `ViewKey`로 찾아 `diff_view::forget`)로 diff 상태도 새 mount로 만듭니다. 그 pass의 `StageHunk`·`RevertClaudeDiff`·`ResolveClaudeDiff`는 diff가 끝났을 때만 보냅니다.
    - `show_git_file_history`: 가상 문서 열기를 `catch_outside(root)` 앞으로 옮겼고 diff 본문은 `paint_surface(Some(root))`. drawer가 돌아온 뒤 루트가 실패면 그 pass 동작을 버립니다.
- 사용자 문구 추가 없음(fallback은 기존 `errorBoundary.*`·`common.retry`).

## 5. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-diff`를 붙였습니다(표에서는 생략).

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --lib --features native-host,inspection`, `cargo check --lib`(기본) | 통과. 경고는 기존 것(vendor egui `f32::EPSILON`, editor `fetch_update`) |
| UI `cargo test --features native-host,inspection --test diff-view`(구현 직후, 새 검사 전) | 36 통과(기존 diff 검사 기대값 변경 없음) |
| UI 같은 target `-- 경계_diff` | 새 검사 4 통과 |
| UI `cargo test --no-fail-fast --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 전체 808 통과, 실패 0. 처음 `--skip snippet_`만 준 실행은 `tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`가 worktree에 `node_modules`가 없어 실패하고 fail-fast로 멈췄습니다(이 lane 변경과 무관, 메인 병합 게이트에서 실행) |
| UI `--test diff-view`(`forget` 공개 뒤 재실행) | 40 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`tests/workbench.rs` 2248행 불필요한 `mut` 포함) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 자체 파일의 기존 것(`browser-editor.rs`·`browser-application.rs`) |
| 앱 `cargo build --example native-lsp-mock` | 통과(LSP 검사용 준비) |
| 앱 lib `-- --test-threads=2` 새 App 3건(첫 실행) | 1 통과, 2 실패: fallback 동안 Diff 탭·drawer의 읽기 전용 가상 문서가 해제되어 "fallback 뒤에도 문서 유지" 단언이 틀림. 원인은 기존 규칙(그리지 않은 diff 탭의 문서는 `release_hidden`이 해제, 원본 unmount의 model dispose와 같음)이라 단언을 "panic pass는 문서를 바꾸지 않음 + 재시도 뒤 같은 내용"으로 바로잡음(6절 2) |
| 같은 3건(재실행) | 3 통과 |
| 앱 lib `-- --test-threads=2 domains::git::diff_tests domains::git::claude_history_tests domains::git::editor_tests git_diff git_history git_claude_diff tab_boundary_tests editor_boundary_tests error_boundary string_audit` + 휴지통 검사 3개 `--skip` | 68 통과, 실패 0(`string_audit` 포함). 탭 자기 조각 지점(`DIFF_TAB_PAINT_POINT`)과 `forget_diff`를 더한 뒤 다시 실행해도 68 통과 |
| 앱 lib `tab_boundary_tests`(검사 helper 이름 정리 뒤) | 13 통과(기존 10, 새 3) |
| 앱 `cargo check --all-targets`, `--all-targets --features inspection`, `--lib` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, `fetch_update`, vendor) |
| `cargo fmt -- --check`(UI, 앱) | `cargo fmt` 적용 뒤 통과. 바뀐 것은 이 lane이 쓴 코드의 줄바꿈뿐(diff 본문은 closure 안으로 들어가 들여쓰기가 늘어 diff 줄 수가 큼) |

새 검사:

- UI `native/taide-native-ui/tests/diff-view.rs`(끝에 추가, 호스트를 흉내 내는 `Fixture::bounded`: `show_bounded`가 `None`이면 같은 key로 `show_instance` fallback)
    1. `경계_diff는_panic이_없으면_경계_없는_diff와_같은_그림과_스크롤_동기화를_낸다`(2473행): 좌우·inline 각각 같은 고정물 두 개를 `show`와 `show_bounded`로 4 frame 그려 shape 목록 Debug 문자열·side scroll·store 스크롤이 같음(경계 없는 호출자 동작 유지, panic 없을 때 출력 동일, 키 입력·스크롤 같은 frame 반영 유지).
    2. `경계_diff는_배치_양쪽_편집기_chrome_조각의_그리기_panic에서_…`(2513행): 좌우(배치·원본·수정·chrome)와 inline(배치·수정·chrome)의 각 조각을 `inject_paint_panic_at`으로 겨냥 → `None`, `is_fallback_shown`, fallback 문구 1개, 그 pass diff 그림 없음, 다음 pass도 그리지 않음, 재시도(`reset_viewport`) 뒤 다시 그림, 문서 그대로.
    3. `경계_diff의_편집기_그리기_panic은_펼친_영역을_잊어_…`(2571행): 숨김 막대를 끌어 펼친 뒤(18줄 영역 → 15줄) 수정 쪽 그리기 panic → 재시도 뒤 처음 접힘(18줄·15줄 각 2개), 문서 그대로.
    4. `경계_diff의_chrome_그리기_panic은_그_pass의_스크롤_동기화와_복사를_적용하지_않고_전구_메뉴를_잊는다`(2600행): 수정 쪽만 스크롤한 pass의 chrome panic → 원본 store 스크롤 0 유지(동기화 미적용), 재시도 뒤 동기화. inline 전구 메뉴의 줄 복사 클릭 pass에 chrome panic → `CopyText` 명령 없음(버린 pass의 platform 명령도 egui가 이어 붙이므로 미룬 복사가 필요했음), 재시도 뒤 메뉴 닫힘.
- 앱 `native/taide-native-app/src/application-tab-boundary-tests.rs`(끝에 추가, 실제 `eframe::App::ui` 경로)
    1. `실제_app은_diff_탭_그리기_panic을_그_pane만_fallback으로_바꾸고_그_pass_stage를_버리며_재시도로_같은_diff를_새로_mount한다`(1398행): 임시 git 저장소의 작업트리 diff 탭(왼쪽 pane, inline)과 오른쪽 파일 편집기. stage lane 누름과 같은 frame에 chrome 지점 panic → 왼쪽 pane만 fallback(`assert_left_fallback`: 오른쪽 편집기·탐색기 행·상태 표시줄 문제 토글 유지), panic pass의 가상 문서 그대로, 1초 동안 fallback 유지와 index에 stage 없음(`git diff --cached` 빈 값, status unstaged). 재시도 뒤 같은 문서 내용으로 다시 그림, 같은 lane 누름이 stage(대조군). 끝으로 탭 자기 조각(`DIFF_TAB_PAINT_POINT`) panic → fallback, 재시도 뒤 복귀.
    2. `실제_app은_claude_diff_그리기_panic에서_그_pane만_fallback으로_바꾸고_입력한_수정_쪽_편집을_남기며_그_pass_수락을_버린다`(1509행): 왼쪽 ClaudeDiff 탭(대기 요청 등록). 수정 쪽 클릭 뒤 글자 입력 frame에 chrome panic → 왼쪽 pane fallback, 수정 쪽 문서에 입력 편집이 남음. 재시도 뒤 같은 문서(편집 유지, 원본은 디스크 내용). 수락 클릭 frame에 수정 쪽 그리기 panic → fallback, `is_resolving` 거짓(수락 intent 미적용), 디스크 파일 그대로. 재시도 뒤 수락 클릭이 `is_resolving`(대조군).
    3. `실제_app은_파일_이력_diff_본문_그리기_panic을_창_전체_루트_fallback으로_바꾸고_종료하지_않으며_재시도로_돌아온다`(1632행): 두 커밋 저장소의 파일 이력 drawer에서 항목을 골라 inline diff. 루트 key(`shell.root_boundary()`)의 수정 쪽 지점 panic → 창 전체 루트 fallback(`errorBoundary.app`, alert, 탐색기 행·diff 글자 없음), 가상 문서 그대로, 검사 프로세스 계속. 재시도(`ReloadWindow`) 뒤 drawer 닫힘·편집기 복귀·파일 문서 유지.
    4. (수정 10.2에서 추가) `실제_app은_편집기_영역_재시도에서_diff_탭의_가상_view를_새로_붙여_diff_기억과_보기_방식을_처음으로_되돌린다`(1753행): 작업트리 diff 탭을 inline으로 바꾼 뒤 바깥 편집기 영역 경계(`Region::EditorArea`, slot key) panic → 프로젝트 편집기 영역 fallback(alert, 탐색기·상태 표시줄 유지), fallback 동안 두 가상 view가 떼어짐(`[None, None]`), 재시도 뒤 두 view가 이전과 다른 새 `ViewId`로 붙고 좌우 보기 처음 값, 두 side 문서 내용 그대로.

실제 앱 경로: `main.rs` → `NativeApplication` → `eframe::App::ui` → `show_window` → `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content`(`APP/domains/editor.rs` 5812·5816행) → `show_diff_tab`/`show_claude_diff_tab` → `paint_joined`·`open_surface`·`paint_surface` → `diff_view::show_bounded` → `part`/`show_request_joined` → `error_boundary::catch_outside((EditorArea, pane))`. 실패면 셸의 `is_failed` → `discard_editor_region`과 다음 pass pane fallback. drawer는 `show_window`(`APP/application.rs` 2303행) → `show_git_file_history` → `catch_outside(root)` drawer → `uncaught` → `paint_surface(Some(root))`. App 검사 1~3이 이 경로를 실행하고, App 검사 4는 같은 경로에서 바깥 편집기 영역 경계의 `Caught` → `discard_editor_area` → 재시도를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 하지 않았습니다. 구현 전 코드에서는 `show_bounded`·`*_PAINT_POINT`·`inject_paint_panic_at`이 없어 새 UI·App 검사가 컴파일되지 않고, 지점 이름을 빼더라도 diff 그리기가 어느 경계 안에도 없어(셸 `uncaught`, drawer는 `uncaught`) 주입이 터지지 않거나 앱 종료가 되어 fallback 단언에서 실패합니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 diff마다 `catch_unwind` 3~4회(배치·side·chrome, 탭 자기 조각 1회)와 작은 `Effects` 목록입니다. 문서 본문·결과 목록 복제는 없습니다(`Prepared`는 이동, `Side.presentation`은 이전에도 복제하던 값).

## 6. 원본과 다르게 둔 점(근거)

1. side 편집기 적용 단계의 시점: lane 지시 a대로 `show_request_staged`를 side마다 그대로 부르므로 side의 적용 단계(뷰 상태·표시 cache)는 그 side 그리기 직후 실행되고 pass 전체의 끝을 기다리지 않습니다. 그래서 lane 결정 3("한 조각이 panic하면 그 pass의 다른 조각 출력도 적용하지 않음")은 diff chrome과 호출자 출력에만 성립하고, side 편집기 적용 단계에는 성립하지 않습니다. 결정 3과 지시 a("`show_request_staged` 본문은 건드리지 않음")를 이 lane 안에서 함께 만족할 수 없어 생긴 차이입니다. 남는 경우는 둘입니다.
    - 좌우 보기: 원본 side 적용 뒤 수정 side나 chrome이 panic하면 원본 side의 그 pass 쓰기가 남습니다.
    - 좌우·inline 모두: 수정 side 적용 뒤 chrome이 panic하면 수정 side의 그 pass 쓰기가 남습니다. ClaudeDiff에서는 이 수정 side가 편집 가능한 문서입니다.
    - 남는 쓰기는 `ViewWrite::Pointer`(`set_composition(None)`·`break_undo_group`·`set_view_state`·`set_wrap_affinities`), `ViewWrite::State`(선택·스크롤·접기), 접기 클릭(`click_fold`), reveal 요청입니다(`UI/editor_surface.rs` 4720~4754행). 문서 본문은 바뀌지 않습니다(읽기 전용 원본, ClaudeDiff 수정 쪽 편집은 입력 단계). 편집 가능한 문서에서는 undo 그룹 끊김이 남아 다음 입력이 새 undo 묶음으로 시작할 수 있습니다. 선택·스크롤·접힘은 그 diff 자신의 가상 view 상태입니다.
    - diff chrome의 출력(스크롤 동기화, reveal, 복사, stage, 되돌리기, 수락·거절, compare·전구·펼침)은 모두 버립니다.
    - 보이는 영향(코드 확인): 남는 쓰기 중 view 단위인 것(선택·스크롤·접힘·조합·wrap affinity)은 fallback 동안 그 탭이 그려지지 않아 `release_hidden`이 view를 떼고 재시도 때 새 `ViewId`로 붙으므로 재시도 뒤에는 보이지 않습니다(10.2와 같은 수명). 재시도 뒤까지 남는 것은 문서 단위인 `break_undo_group`, 곧 ClaudeDiff 수정 쪽 문서의 undo 묶음 경계뿐입니다. 예외는 10.2 끝의 `release_hidden` 조기 반환(기존 동작)으로 원본 쪽 view가 떼어지지 않는 경우입니다.
    - 참고: 원본에서 Monaco의 포인터 처리는 이벤트 핸들러라 React render 오류와 상관없이 반영됩니다. 그래서 남는 쓰기는 원본의 결과와 어긋나지 않지만, 클릭을 그리기의 지역 출력으로 다루라는 lane 결정 1·3과는 다릅니다.
    - 결정 2가 EditorStore snapshot·restore를 금지하므로 diff 쪽에서 되돌리지 않았습니다. 이 차이를 없애려면 `show_request_staged`가 적용 단계를 호출자에게 돌려주도록 단계별로 나눠야 하며, popups lane이 그 본문을 고치는 중이라 그 lane 병합 뒤 닫는 것을 제안합니다(테스트 부채 1).
2. fallback 동안의 가상 문서: 그 탭이 그려지지 않으므로 기존 규칙(`git_diff::release_hidden`: 그리지 않은 diff 탭의 가상 문서 해제, `Tabs::finish_frame`: 탭별 좌우 전환 기억 삭제)이 그대로 적용됩니다. 원본도 fallback 동안 `DiffPane`이 unmount되어 model을 dispose하고 `renderSideBySide`(컴포넌트 상태)가 재시도 때 처음 값입니다. panic pass 자체는 문서를 바꾸지 않고, 재시도는 git cache에서 같은 내용을 다시 엽니다. ClaudeDiff의 편집된 수정 쪽 문서는 저장 안 된 변경이 있어 해제되지 않으므로(`release_document`의 `UnsavedChanges`, 숨겨진 ClaudeDiff 탭과 같은 기존 동작) 편집이 남습니다. 설정(`editorDiffHideUnchangedRegions` 등)은 그대로입니다. lane 지시 d의 "가상 문서·side-by-side 설정 유지"를 panic 처리가 지우지 않는다는 뜻으로 읽었습니다.
3. 파일 이력 drawer의 `uncaught`: 지시 c대로 가상 문서 open/replace·attach_view·cache 관찰·`take_fresh`를 `catch_outside(root)` 앞으로 옮겼습니다. 그러나 두 side 편집기의 입력·적용 단계는 drawer가 배치한 `Ui`가 있어야 해서 drawer closure(루트 `catch_outside` 안) 안에서 실행됩니다. 공유 상태를 바꾸는 이 단계를 루트 catch가 잡지 않도록(결정 2) diff 본문 호출만 `uncaught`로 남겼고, 그 안의 그리기 조각은 루트 key의 `catch_outside`가 먼저 잡습니다. 셸이 `uncaught(begin → tab_content → finish)` 안에서 pane 경계를 쓰는 것과 같은 중첩입니다. drawer를 closure 밖에서 그리는 안은 drawer 전환(transform)·modal focus·Tab 순서를 깨뜨려 쓰지 않았습니다.
4. 구문 강조 catch-up: inline chrome의 삭제 줄 색은 `Tokens::tokens`(앱 `EditorSyntax::tokens`가 문서를 따라잡는 `&mut` 호출) 결과를 씁니다. 이 호출은 chrome 조각 앞(경계 밖)에서 한 번만 하고, chrome 조각은 그 결과 `Option<&EditorTokens>`만 받습니다. 그리기 안에서는 `Tokens`를 부르지 않으므로 syntax가 따라잡지 못하는 문서(지원하지 않는 언어)여도 경계 안에서 cache를 바꾸지 않습니다(수정 10.3). 경계 없는 `show`도 같은 순서라 결과가 같습니다.
5. 전구 메뉴 복사: egui는 버린 pass의 platform 명령을 이어 붙이므로(`FullOutput::append`) 그리기 중 `copy_text`는 panic pass에도 클립보드로 나갑니다. 복사를 `Effects`로 미뤄 그리기가 끝났을 때만 냅니다.
6. `forget`의 side 위젯 id: side 편집기 위젯 상태 id는 side 자식 `Ui` id에서 나오므로 같은 salt로 자식 `Ui`를 만들어 지웁니다. 실패·fallback pass(egui가 버리는 pass)에서만 실행됩니다.
7. `PaintStage`·`show_request_staged` 공개: 새 진입 함수를 같은 모듈에 둬 crate 공개가 필요 없었습니다. popups lane과 겹치는 정의 줄을 바꾸지 않으려고 열지 않았습니다(lane 지시 a의 "열고"는 수단이라 같은 결과).
8. 탭 자기 조각 실패: 원본은 탭 내용 전체가 새 mount이므로, 배경·막대 조각이 diff보다 먼저 실패하면 `forget_diff`로 diff 상태도 지웁니다.

## 7. 판정 제안과 남은 범위

- 이 lane 지점(`lane/boundary-diff`) 기준 shell-12, commands-ui-82: partial 유지.
- 이 lane이 맡은 Diff·ClaudeDiff 탭 내용과 파일 이력 diff 본문은 구조 면에서 끝났습니다: 그리기 조각(탭 자기 조각, diff 배치, 두 side 편집기 그리기, diff chrome)은 모두 같은 경계 key 안이고, 입력·적용 단계는 경계 밖입니다(구현 + 실제 App 경로 + UI 4건·App 4건). 단서 둘이 남습니다(수정 10.1·10.2).
    1. side 편집기 적용 단계는 pass 끝이 아니라 그 side 그리기 직후에 실행되어, 뒤 조각 panic 때 이미 끝난 side의 뷰 상태 쓰기가 남습니다(6절 1). boundary-popups lane이 `show_request_staged`를 단계별로 나눈 뒤 닫힙니다. 그 lane의 스크롤바 fill 이동도 같은 함수의 적용 단계입니다.
    2. 바깥 편집기 영역 경계·루트 재시도에서의 diff 새 mount는 `remount_tab_content`에 Diff·ClaudeDiff arm이 없어도 view 수명으로 이루어집니다(10.2, App 검사 4). 다만 이전 `ViewId`의 diff 기억(egui temp)은 쓰이지 않은 채 메모리에 남습니다. 원본과 보이는 동작은 같고, 정리하려면 병합 뒤 `APP/domains/editor.rs`(boundary-chrome lane 파일)에서 지우는 것을 제안합니다.
- 세 lane 병합 뒤 complete 조건(메인 판정): boundary-popups(텍스트 편집기 peek·popup 그리기, side 편집기 적용 단계에 남은 스크롤바 fill), boundary-chrome(텍스트 편집기 그리기 단계 밖 chrome, Git footer)이 끝나고, 아래 남은 지점을 메인이 정리하면 그리기 단계가 섞인 남은 지점이 없습니다.
- 이 lane이 찾은 남은 지점:
    1. Git footer 충돌 비교 대화상자의 diff 본문(`APP/git-editor.rs` `show_conflict_compare` → `show_surface`, 경계 없음). Git footer 소관(boundary-chrome) 또는 병합 뒤 메인. 바꾸는 방법: `open_surface`를 대화상자 앞(입력 단계)에서 하고 `paint_surface(..., Some(그 pane 경계 key))`로 그린 뒤, 실패면 대화상자를 닫힘 전환 없이 unmount(`ui_dialog::unmount_undrawn` 선례). 원본 `ConflictCompareDialog`는 portal이지만 React 트리상 편집기 영역 경계 아래입니다.
    2. 실기 유발 수단: `TAIDE_NATIVE_PAINT_PANIC=errorBoundary.editorArea`는 `AreaStage`에서만 무장합니다(`APP/domains/editor.rs` 6054~6059행 주석이 "text editor or a diff 제외"). diff 탭 자기 조각에 `arm_manual_paint_panic`을 더하면 첫 side 편집기 그리기의 이름 없는 `paint_point`에서 터집니다. `editor.rs`는 boundary-chrome lane 파일이라 병합 뒤 메인이 주석과 함께 정리하는 것을 제안합니다.
- 픽셀 대조와 keypress→paint 측정은 메인 결정으로 사용자 실기 체크시트 항목입니다.

## 8. 병합 주의

1. `UI/error-boundary.rs` `inject_paint_panic_at`·`paint_point_at`: 지시 원문은 rustfmt 기준(100열)을 넘는 줄이 있어 `cargo fmt`가 `insert_temp(` 인자와 `remove_temp::<bool>(egui::Id::new((…)))` 튜플을 여러 줄로 바꿉니다. 세 lane이 모두 `cargo fmt`를 돌렸다면 같은 결과(결정적)라 충돌이 없고, 원문 그대로인 lane과 겹치면 rustfmt 형태를 고르십시오.
2. `UI/editor_surface.rs`: 두 곳에 추가만 했습니다(`EditorBoundary` impl 뒤 `JoinedBoundary`, `show_request_bounded` 뒤 `show_request_joined`·`forget_widget_state`). `show_request_staged` 호출 인자는 지금 서명 그대로이므로 popups lane이 그 서명을 바꾸면 `show_request_joined`의 호출 한 곳을 맞추면 됩니다.
3. `APP/domains/git.rs`: `show_surface`의 반환형이 `AppResult<(Output, [DocumentId; 2])>`에서 `AppResult<Option<Output>>`로 바뀌었습니다. 인자 모양은 같아 `APP/git-editor.rs`(boundary-chrome lane 파일)의 `show_conflict_compare`는 고치지 않았고 그대로 컴파일됩니다(`shown.inner?`만 씀). `take_fresh(ui, …)` 서명도 그대로입니다. Git footer(`show_git_editor`)는 건드리지 않았습니다.
4. `APP/application-tab-boundary-tests.rs`: 끝에 추가만 했고, 다른 lane과 이름이 겹치지 않게 `use` 문 없이 전체 경로와 `diff_` 접두 helper(수정 10.2의 `diff_views` 포함)·`DIFF_`/`CLAUDE_` 접두 상수, 형 별칭 `DiffChangeKind`·`DiffSide`를 썼습니다. 기존 helper는 고치지 않았습니다. 세 lane이 모두 파일 끝에 추가하므로 git은 같은 위치의 충돌로 표시합니다. 두 쪽을 모두 남기면 됩니다. `STAGE_WAIT`·`VIRTUAL_SIDES_FOR_TEST`·`inject_diff_panic`이 다른 lane 추가와 겹치면 이름만 바꾸면 됩니다.
5. `UI/tests/diff-view.rs`: 파일 끝에 `use taide_native_ui::error_boundary::{self, FallbackColors, Region};`과 검사를 추가했습니다(이 lane만 쓰는 파일).
6. `APP/domains/git.rs` 상단 `use`: `use taide_native_editor::view::ViewKey;`를 `{ViewId, ViewKey}`로 바꾸고 `use taide_native_ui::error_boundary::Region;`을 더했습니다(22·24행). boundary-chrome lane이 Git footer 작업으로 같은 자리에 `use`를 넣으면 겹칠 수 있으니 두 쪽 줄을 합치면 됩니다.

## 9. 테스트 부채

1. side 적용 단계 시점(6절 1): 이미 끝난 side의 그 pass 쓰기가 남는 두 경우를 단언하는 검사는 없습니다. 조건: (가) 좌우 보기에서 원본 쪽 클릭과 같은 pass에 수정 side나 chrome panic, (나) 좌우·inline 모두 수정 쪽 클릭과 같은 pass에 chrome panic(ClaudeDiff 수정 쪽에서는 `break_undo_group`이 편집 가능한 문서의 undo 묶음을 끊음). 위험: 낮음(문서 본문 무관, diff 자기 view의 선택·스크롤·접힘과 undo 묶음 경계). 시점: popups lane이 `show_request_staged` 단계 분리를 병합할 때 두 조건을 검사로 더합니다.
2. 좌우 보기 App 검사: App 검사 1·2는 pane 폭 때문에 inline 모드입니다. 좌우 모드의 원본 side 지점은 UI 검사 2만 겨냥합니다. 위험: 낮음(같은 `show_side` 경로). 시점: 넓은 pane 고정물이 필요할 때.
3. 분할 위치·이동 compare의 새 mount: UI 검사 3은 펼침 상태로 새 mount를 확인합니다. 분할(`split`)·compare·drag는 같은 `State` 삭제로 처음 값이 되지만 각각의 검사는 없습니다. 위험: 낮음. 시점: diff 상태 항목을 늘릴 때.
4. 탭 자기 조각 실패의 `forget_diff`: App 검사 1이 자기 조각 panic의 fallback과 복귀만 확인하고 diff 상태 삭제는 단언하지 않습니다(UI `forget`과 같은 함수). 시점: 1과 같음.
5. 앞 묶음 부채(root-overlays-verdict 8절 등)는 그대로입니다.
6. 루트 재시도의 diff 새 mount(수정 10.2): App 검사 4는 바깥 편집기 영역 경계만 실행합니다. 루트 fallback도 셸 전체를 그리지 않아 같은 `release_hidden` 경로를 타는 것은 코드로만 확인했습니다. 위험: 낮음(같은 tick 경로). 시점: 루트 재시도의 탭 내용 remount를 다룰 때.
7. 편집된 ClaudeDiff와 `release_hidden` 조기 반환(수정 10.2 보고): 숨긴 탭의 문서 해제가 편집된 수정 쪽 문서의 `UnsavedChanges`에서 멈출 때 그 뒤 순서 문서의 view가 떼어지지 않는 경우를 검사하지 않았습니다. 조건: 수정 쪽을 편집한 ClaudeDiff 탭과 다른 숨긴 diff 문서가 함께 있고 HashMap 순서상 편집 문서가 앞. 위험: 낮음(편집된 ClaudeDiff가 숨겨진 동안 뒤 순서의 숨긴 가상 문서 해제가 미뤄짐, 원본 쪽 view 상태 유지). 시점: `git_diff::release_hidden`을 고칠 때(요청 밖 기존 동작).

## 10. 수정 (boundary-diff lane 리뷰 반영, 2026-12-03)

리뷰의 차단 항목은 없었습니다. 과대 판정 3건과 비차단 항목을 실제 코드로 확인해 아래처럼 반영했습니다.

### 10.1 과대 판정 1: 3.3절 "적용 단계(그리기가 끝났을 때만)"의 side 편집기 적용 단계

- 확인: 맞습니다. `show_request_joined` → `show_request_staged`는 side마다 그리기 직후 같은 호출 안에서 적용 단계(`UI/editor_surface.rs` 4720~4754행)를 실행합니다. 처음 QA는 좌우 보기의 원본 side만 적었고, 수정 side(좌우·inline 모두 chrome panic, ClaudeDiff에서는 편집 가능한 문서)는 빠져 있었습니다.
- 반영(문서): 3.1 표 넷째 행에 남는 쓰기 목록과 두 경우를 적었습니다. 3.2 표 아래에는 호출자 적용만 "끝났을 때만"이라는 주를, 3.3 표 적용 단계 열에는 "그 side 그리기 직후" 구분과 상태 열 (1)을 더했습니다. 6절 1과 9절 부채 1도 다시 썼습니다.
- 코드는 바꾸지 않았습니다. 이 차이는 lane 결정 3과 지시 a(`show_request_staged` 본문 불변)를 함께 만족할 수 없어 생기고, 결정 2가 EditorStore snapshot·restore를 금지합니다. 보이는 영향은 6절 1처럼 재시도 뒤 ClaudeDiff 수정 쪽 문서의 undo 묶음 경계뿐입니다. popups lane이 `show_request_staged`를 단계별로 나눌 때 닫히므로 판정은 partial입니다.

### 10.2 과대 판정 2: "이 lane 범위는 끝났습니다"와 바깥 재시도의 diff State

- 완료 표현: 7절 첫 항목을 "구조 면에서 끝났다 + 단서 둘"로 바꿨습니다.
- 리뷰의 전제는 맞습니다. `APP/domains/editor.rs` `remount_tab_content`(5960행)에는 Diff·ClaudeDiff arm이 없고, 바깥 편집기 영역 `Caught`(`UI/shell.rs` 774~781행 → `discard_editor_area`)와 루트 재시도(`commands.rs` `reload_window`)는 diff State를 직접 지우지 않습니다.
- 결론 "재시도 뒤 diff State가 남아 새 mount되지 않는다"는 코드와 다릅니다. 보이는 동작은 새 mount입니다.
    1. fallback 동안 그 탭은 그려지지 않아 `DiffShown`이 오지 않고, tick의 `git_diff::finish_frame` → `release_hidden`(`APP/git-diff.rs` 163행)이 두 가상 view를 `detach_view`로 뗍니다.
    2. 재시도 pass의 `open_surface`는 `attach_view`로 다시 붙입니다. 이때 `ViewId`는 단조 증가하는 `next_id`로 새로 정해집니다(`taide-native-editor/src/store.rs` 1313~1318행).
    3. diff State(`memory_id(modified)` = `Id::new((MEMORY_KEY, modified))`), 전구 popup id(`memory.with(…)`), side 위젯 상태(`make_persistent_id(("native-code-editor", view))`)는 모두 `ViewId`를 key로 쓰므로 새 view에서는 처음 값입니다. 좌우 전환 기억은 `Tabs::finish_frame`이 그리지 않은 탭에서 지웁니다(6절 2).
    - 근거 보강: App 검사 4(`실제_app은_편집기_영역_재시도에서_diff_탭의_가상_view를_새로_붙여_diff_기억과_보기_방식을_처음으로_되돌린다`)를 끝에 추가했습니다. 바깥 영역 fallback 동안 view가 떼어지고, 재시도 뒤 새 `ViewId`와 좌우 보기 처음 값, 같은 문서 내용을 확인합니다. 루트 재시도는 코드로만 확인했습니다(부채 6).
- 남는 것: 이전 `ViewId`의 State는 쓰이지 않은 채 egui temp에 남습니다(재시도마다 작은 값 하나). 원본과 보이는 동작은 같습니다. 정리하려면 병합 뒤 메인이 `remount_tab_content`에 Diff·ClaudeDiff arm을 더해 그 탭 view의 State를 지우면 됩니다. 그 함수는 `Ui` 없이 `Context`만 받는데, State id는 `Ui`와 무관하므로 그것으로 충분합니다. 이 파일은 boundary-chrome lane 소유라 고치지 않았습니다.
- 보고(요청 밖 기존 동작, 고치지 않음): `release_hidden`은 문서마다 view를 뗀 뒤 `release_document(document)?`를 불러, 편집된 ClaudeDiff 수정 쪽 문서의 `UnsavedChanges`에서 함수 전체가 멈춥니다. 문서 표가 `HashMap`(`store.rs` 178행)이라, 순서상 그 뒤에 오는 숨긴 가상 문서(같은 탭의 원본 쪽 포함)는 그 frame에 떼어지지 않습니다. 원본 쪽 view가 남으면 그 view 상태가 재시도 뒤에도 남을 수 있습니다(부채 7).

### 10.3 비차단 항목

| 항목 | 확인과 처리 |
| --- | --- |
| 적용 단계 시점(수정 side·inline 포함) | 10.1로 반영(문서) |
| 파일 이력 drawer의 `uncaught` 유지 | 지시 c와 다른 해석을 그대로 둠. 근거는 6절 3(side 편집기의 입력·적용 단계가 drawer `Ui` 안에서 공유 상태를 바꾸므로 루트 `catch_outside`가 잡으면 결정 2 위반, 그리기 조각은 안쪽 루트 key `catch_outside`가 먼저 잡음). 메인 확인 대상 |
| 팩 재시도 경로의 remount 공백 | 10.2로 반영. 보이는 동작은 새 mount(App 검사 4), 남은 것은 쓰이지 않는 egui temp |
| `Tokens` 가변 캡처 | 코드로 고침. `paint_removed_lines`가 `&mut dyn Tokens` 대신 `Option<&EditorTokens>`를 받고, inline 분기는 chrome 조각 앞(경계 밖)에서 `tokens.tokens(store, original_document)`를 한 번 부른 결과만 넘깁니다(`UI/diff-view.rs` 3147행 부근). 그리기 안에서 구문 강조 cache를 따라잡지 않는 것이 타입으로 정해집니다. 경계 없는 `show`도 같은 순서라 출력이 같습니다(UI diff-view 40건 통과) |
| 병합 충돌 주의 | 8절 1·2·4에 있던 것에 8절 4의 끝 추가 충돌 설명과 8절 6(`git.rs` 상단 `use`)을 더함 |
| 실기 유발 수단, Git footer 충돌 비교 대화상자 | 7절 남은 지점 1·2 그대로. shell-12·commands-ui-82 partial 유지 근거 |
| 실패 pass의 `show_diff_fallback` 중복 | 그대로 둠. 버려질 pass에 한 번 더 그리는 것뿐이고, 같은 pass에 fallback을 그려 두면 그 pass 화면도 다른 탭 종류(`AreaStage`)와 같아집니다. 성공 pass의 비용은 `is_fallback_shown` 조회 1회 |
| 검사 사소한 점 | `DIFF_COMMIT_MESSAGE` 상수를 없애고 `diff_commit_message(index)` 하나로 저장소 고정물과 App 검사 3이 같은 문구를 씁니다. UI 검사의 `3.0 * LINE_HEIGHT`는 `SCROLLABLE_HEIGHT` 상수로 바꿨습니다. `STAGE_WAIT`(1초 busy-wait)는 그대로 둡니다. 부재 확인에는 기다릴 시간이 필요하고, 비용이 상한 1초로 정해져 있습니다 |
| 범위와 규칙 | 이번 수정의 코드 변경은 `UI/diff-view.rs`(`Tokens`), `UI/tests/diff-view.rs`(상수), `APP/application-tab-boundary-tests.rs`(문구 함수, App 검사 4와 `diff_views` helper)입니다. lane 전체 변경 파일은 여전히 소유 범위 6개와 이 QA 문서입니다(`git status`). Cargo 파일·remote-web·다른 lane 파일 변경, 새 주석·`#[allow]`·사용자 문구는 없습니다 |

### 10.4 검증(이번 수정)

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-diff`를 붙였습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과, 경고는 기존 것(`fetch_update`, vendor `f32::EPSILON`, `tests/workbench.rs` 2248행) |
| UI `cargo test --quiet --features native-host,inspection --test diff-view` | 40 통과, 실패 0 |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과, 경고는 remote-web 자체 파일의 기존 것 |
| 앱 `cargo check --quiet --all-targets --features inspection` | 통과, 경고는 기존 것 |
| 앱 lib `-- --test-threads=2 tab_boundary_tests domains::git::diff_tests domains::git::claude_history_tests domains::git::editor_tests git_diff git_history git_claude_diff editor_boundary_tests error_boundary string_audit` + 휴지통 검사 3개 `--skip` | 69 통과, 실패 0(이전 68 + App 검사 4, `string_audit` 포함), 17.25초 |
| 앱 lib App 검사 4 단독 | 1 통과 |
| `cargo fmt -- --check`(UI, 앱) | 통과 |

실행하지 않은 것: UI 전체 테스트(이번 코드 변경은 `diff-view.rs` inline chrome의 인자 하나라 `--test diff-view`로 덮음, `snippet_` 검사는 worktree에 `node_modules`가 없어 어차피 메인 게이트), 필터 없는 앱 전체 테스트(메인이 병합 때 실행).
