# 2026-12-16 native lane fix-desktop-16 2/3: slot-drag

- worktree: `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-16`(브랜치 `lane/fix-desktop-16`, 기준 `ca8c5f62`). 정지 전 작업자가 남긴 미커밋 변경(`UI/src/project-drag.rs`, `project-drag-tests.rs`, `UI/tests/workbench.rs` 의 자기 slot 검사)을 이어받았습니다. 이 묶음의 QA 초안은 없었습니다.
- 대상: sd16-self-slot-noop(메인 채택 결정), sd16-divider-press-focus, sd16-divider-release-color(user-17, 정지 뒤 추가), sd16-move-test-debt
- 출발점: `docs/acknowledge/2026-12-15-native-slot-header-drag.md` 6절, `2026-12-15-native-lane-fix-desktop-14-slot-drag.md` 8·10.3절, `2026-12-15-native-lane-fix-desktop-14-dividers.md` 3·7·12.3절
- 버그 기록: `docs/bug/2026-12-16-native-divider-release-color.md`

`APP` = `native/taide-native-app`, `UI` = `native/taide-native-ui`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| sd16-self-slot-noop | fixed | `UI/src/project-drag.rs`(`Press::target` 가 헤더 누름의 `source` slot 대상을 거름, `resolve_header_drop` 은 남은 slot 요청을 모두 이동으로), `project-drag-tests.rs`, `UI/tests/workbench.rs`(앞 작업자) | UI 단위 `project_drag::tests::슬롯_헤더에서_시작한_끌기는_다른_슬롯에_놓으면_이동이고_자기_슬롯_위에는_대상이_없어_요청하지_않는다`, UI `슬롯_헤더를_자기_슬롯의_네_가장자리와_가운데에_놓으면_미리보기도_요청도_없고_rail_끌기는_그대로_요청한다` |
| sd16-divider-press-focus | partial(남은 것: Git 그래프 분리선, Problems 전용 검사) | `UI/src/split.rs`(`divider_pointer`: 주 버튼 `drag_started_by`·`drag_stopped_by` 에 손잡이 초점) | 실제 App `실제_app_프로젝트_사이_분할선과_탐색기_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다`(slot·사이드바), `실제_app_markdown_편집기와_미리보기_사이_분할선은_끌었다_놓으면_…`, UI `divider_findings`(slot·pane 좌우·상하) |
| sd16-divider-release-color | partial(남은 것: 4절 표의 전용 검사 없는 분리선, 사용자 문장의 "다시 드래그해야" 재현) | `UI/src/split.rs`(`is_divider_ring`), `UI/src/shell.rs`(`split_regions` 색·`released` 크기 유지, `explorer_resize`, `problems_resize`), `UI/src/git-scm.rs`(`graph_separator`), `APP/src/editor-markdown.rs`(`regions`) | 위 실제 App 두 검사, UI `divider_findings`, 기존 실제 App markdown 검사 기대 색 수정 |
| sd16-move-test-debt | fixed(검사만 추가, 제품 코드 변경 없음) | `APP/src/application-project-rail-tests.rs` | 실제 App `실제_app_슬롯_헤더_이동에서_닫은_뒤_놓기가_실패하면_오류_toast를_띄우고_프로젝트는_열린_채_어느_slot에도_없으며_rail에서_다시_놓을_수_있다` |

## 2. 고치기 전후 통과 수

| 범위 | 명령(공통: `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16`) | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| UI 전체 | `cargo test --quiet --manifest-path …/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 38 바이너리 1158 통과(menus QA 11절, 자기 slot 미커밋 변경 포함 상태) | 38 바이너리 1158 통과, 실패 0(lib 575, workbench 100). 새 UI 검사 함수는 없고 기존 검사에 단언을 더함 |
| 앱 lib 이 묶음 필터 | `cargo test --quiet --manifest-path …/taide-native-app/Cargo.toml --lib -- shell_layout project_rail shell_dividers auxiliary markdown --test-threads=2` | 79 통과, 1343 제외(이 세션 시작 때 실행) | 82 통과, 1343 제외, 20.79초(새 실제 App 검사 3) |
| 앱 lib menus 필터(앞 묶음 재확인) | `… --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 340 통과, 1082 제외(menus QA 11절) | 341 통과, 1084 제외, 78.50초(+1 은 이름에 `rail` 이 든 새 이동 실패 검사) |

## 3. 원본 근거

| 동작 | 원본 |
| --- | --- |
| 분할선 색: `bg-app-border hover:bg-ring`, 두께 `thickness` 상자 | `src/features/split/pane-separator.tsx` 12-21(18행 className, 19행 style). 색은 요소 자신의 CSS `:hover`, 8px 누름 영역은 라이브러리의 문서 전체 pointer 처리라 커서만 바꿈(dividers QA 2절) |
| 전역 css 의 separator·focus 규칙 | 없음(`src/shared/styles/global.css` 에서 `separator` 는 메뉴·팝오버·모달 구분선 색 변수뿐, `focus-visible`·`outline` 없음). 초점은 색을 바꾸지 않음 |
| 누를 때 분할선에 초점 | `node_modules/react-resizable-panels/dist/react-resizable-panels.js` 1177-1199 `je`: 마우스 주 버튼 `pointerdown` 에서 겹친 hit region 의 첫 separator 를 `focus({ focusVisible: false })` |
| 초점 뒤 키보드 크기 조절 | 같은 라이브러리 keydown(dividers QA 2절, shell-57 행 1114-1176) |
| 놓은 뒤 배치 | 원본 패널 그룹이 배치를 직접 들고 있어 놓은 자리에서 되돌아가지 않음(저장은 비동기) |
| 같은 구성요소 | slot `shell-slot-tree-view.tsx` 133-138, 사이드바 `project-shell.tsx` 154, 보조 창 탐색기 `auxiliary-window-shell.tsx` 136, pane `pane-node-view.tsx` 88-91, Problems `editor-area.tsx` 529, Markdown `editor-pane.tsx` 503, Git 그래프 `git-panel.tsx` 649(모두 `PaneSeparator`). diff 가운데 sash 는 Monaco `DiffEditorSash` |
| 헤더 끌기 자기 slot 무동작 | 원본에 없는 기능(사용자 결정), 무동작은 메인 채택 결정(`docs/acknowledge/2026-12-15-native-slot-header-drag.md` 6절 셋째 항목) |

## 4. 구현

### 4.1 sd16-self-slot-noop(앞 작업자 구현, 이번에 검증)

`Press::target(frame, pointer)` 가 `resolve_target` 결과에서 `Press.source`(헤더 누름의 slot)와 같은 slot 대상을 걸러, 끄는 동안 `over` 와 놓을 때 요청이 모두 없습니다. 미리보기(`project_drag_feedback`)도 `over` 를 그리므로 같이 사라집니다. rail 누름은 `source` 가 `None` 이라 그대로입니다. 자기 slot 대상이 오지 않으므로 `resolve_header_drop` 은 남은 slot 요청을 모두 `MoveToSlot` 으로 바꿉니다. 기존 검사(자기 slot 가장자리에는 rail 과 같은 요청)는 새 결정에 맞게 다섯 자리 전부 무요청·무미리보기, rail 은 가장자리 넷에 요청을 단언하도록 바뀌었습니다.

### 4.2 sd16-divider-press-focus

`split::divider_pointer` 가 포인터 대상의 `drag_started_by(Primary)`(Sense::DRAG 라 누름 프레임에 참)와 `drag_stopped_by(Primary)` 에 초점 손잡이 id 로 `request_focus` 합니다. 놓는 프레임에도 다시 주는 이유: 손잡이는 포인터 대상 아래라 hover 가 아니어서, 끌지 않고 클릭하면 egui 의 클릭 초점 반납(`vendor/egui-input/src/context.rs` 1759-1800)이 손잡이 초점을 먼저 풀기 때문입니다(dividers QA 7절 셋째 항목이 적은 결함). 이것으로 slot·pane·Markdown 분할선이 누름에 초점을 받고 놓아도 유지해 화살표 키 조절이 이어집니다. 사이드바(보조 창 포함)·Problems 분리선은 이전부터 `drag_started` 에 `request_focus` 하고 응답 자체가 hover 라 클릭에도 유지됩니다(원본과 같음). Git 그래프 분리선은 native 에 키보드 크기 조절이 없어(git-30 행, QA 5절) 초점만 주면 다른 입력 초점을 빼앗기만 하므로 넣지 않았습니다(6절).

### 4.3 sd16-divider-release-color

원인과 재현은 버그 문서. 요약:

- `split::is_divider_ring(response, line)`: 끄는 중이거나 포인터가 칠한 선 상자(두께 px) 위일 때만 ring. 커서는 기존대로 8px 누름 영역 hover·끄는 중.
- 적용: `shell.rs` `split_regions`(slot·pane, 선 상자 = 중심에서 두께), `explorer_resize`(사이드바·보조 창 탐색기, `separator`), `problems_resize`(`divider`), `git-scm.rs` `graph_separator`(`layout.separator`), 앱 `editor-markdown.rs` `regions`(`[edge, edge + gap]`, 칠하는 x 는 이전과 같은 `edge + gap/2`).
- `split_regions`: 놓을 때 놓은 크기를 그때의 snapshot 크기와 함께 `released`(`SPLIT_RELEASED_SALT`) temp 로 남기고, snapshot 크기가 그 값에서 바뀔 때까지 그 크기로 그립니다. 바뀌면 지우고 snapshot 을 씁니다. 이전에는 놓자마자 끄는 동안의 크기를 지워 host 응답 전 프레임이 옛 자리로 되돌아갔고, 응답이 다중 pass 중간에 들어오면 둘째 pass 의 hit test 가 옛 자리 기준이라 포인터가 선 위인데도 한 프레임 border 였습니다.
- diff sash: native 에 색이 없어 놓은 뒤 남는 색도 없습니다(6절).

분할선 7종 × 놓는 경우 넷의 검사 범위:

| 분할선 | (가) 누름 영역 안에서 놓음(선 위·선 3px 옆) | (나) 한계 너머에서 놓음 | (다) 놓은 뒤 입력 없음(repaint 요청이 끝날 때까지 모든 프레임 + 다음 프레임 같음) | (라) 놓은 뒤 밖으로 | 누름 초점·화살표 |
| --- | --- | --- | --- | --- | --- |
| slot(실제 App) | 둘 다 | 있음 | 있음 | 있음 | 있음 |
| 사이드바(실제 App) | 둘 다 | 있음 | 있음 | 있음 | 있음 |
| Markdown(실제 App) | 둘 다 | 있음 | 있음 | 있음 | 있음 |
| pane(UI `divider_findings`) | hover 만(선 위 ring, 3px 옆 border) | 있음(놓은 프레임과 다음 프레임 border) | 다음 한 프레임 | 없음 | 초점만 |
| slot(UI `divider_findings`, 좌우·상하) | hover 만 | 있음 | 다음 한 프레임 | 없음 | 초점만 |
| 보조 창 탐색기 | 없음(사이드바와 같은 `explorer_resize`) | 없음 | 없음 | 없음 | 없음 |
| Problems | 없음(같은 `is_divider_ring`) | 없음 | 없음 | 없음 | 없음(이전부터 초점) |
| Git 그래프 | 없음(검사 도우미가 fix-desktop-11 소관 파일) | 없음 | 없음 | 없음 | 해당 없음 |
| diff sash | 색 없음 | 색 없음 | 색 없음 | 색 없음 | 해당 없음(Monaco sash 는 초점 없음). 갱신(2026-12-22): 색을 넣음(6절) |

### 4.4 sd16-move-test-debt

새 주입 포트 없이 임시 data 디렉터리의 그 프로젝트 파일 자리(`AppPaths::project_file`)에 비어 있지 않은 디렉터리를 두면 `write_atomic` 의 rename 이 실패합니다. 닫기(`close_shell_slot`)는 session 만 저장하고 놓기(`place_project_in_slot`)는 프로젝트 파일(`save_project`)도 저장하므로(`crates/taide-project/src/service.rs` 221-277) 두 번째 호출만 실패합니다. 헤더 누름은 이미 초점인 slot 이라 `FocusSlot` 을 내지 않아(`UI/src/shell.rs` 1989) 그 전에 같은 파일을 쓰지 않습니다. 검사는 실제 헤더 끌기 경로(`drag_from`)로 alpha 헤더를 beta 오른쪽 가장자리에 놓고, 오류 toast 1개, session slot 트리에 beta 만, 두 프로젝트 모두 열림, 화면 snapshot 트리도 beta 만이고 rail 에 alpha 가 있음, 막은 디렉터리를 치운 뒤 rail 에서 alpha 를 다시 놓으면 좌우 배치가 되고 오류 toast 는 늘지 않음을 단언합니다.

## 5. 실패 검사 → 통과 기록

| 검사 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 임시 탐침(실제 App, 고치기 전 코드, 지운 뒤 아래 실제 App 검사로 바꿈) | 놓은 뒤 포인터를 선에서 4px 옮겨도 slot 분할선 `#89_B4_FA`(ring), 5px 부터 `#31_32_44`. 탐색기 분리선도 같은 규칙. 끌기 상태 잔존·repaint 누락은 재현되지 않음(버그 문서 표) | - |
| 실제 App `실제_app_프로젝트_사이_분할선과_탐색기_분리선은_…` | `is_divider_ring` 적용 뒤 처음 실행: FAILED `on the line frame 1 after the release: #31_32_44_FF for pointer [580.0 352.5] and line [[579.5 29.0] - [580.5 676.0]]`(놓은 크기를 지워 생긴 한 프레임 깜빡임) | `released` 크기 유지 뒤 통과(앱 lib `shell_dividers` 4 통과) |
| 실제 App `실제_app_markdown_편집기와_미리보기_사이_분할선은_끌었다_놓으면_…` | 수정 뒤 작성 | 통과 |
| UI `슬롯_헤더의_닫기_버튼과_root누락_경고와_옆_분할선에서_시작한_누름은_헤더_끌기가_되지_않는다` | `released` 유지 뒤 FAILED `right header: the slot divider's 8px target keeps a press inside the header`(검사가 한 Context 에서 왼쪽 헤더 안 누름으로 크기를 바꾼 뒤 옛 자리 기준 좌표로 오른쪽을 누름. 고정 snapshot 이라 원래는 놓으면 옛 자리로 돌아갔음) | 두 누름이 각각 새 Context 에서 시작하도록 고침(단언 그대로), 통과 |
| UI `슬롯_분할선은_끄는_동안_크기만_바꾸고_놓을때와_화살표키에_그_경로의_퍼센트를_저장_요청한다` | 기대값을 먼저 고침(고정 snapshot 에서 놓은 크기가 유지되므로 화살표는 놓은 크기에서 한 칸. 원본도 지금 배치에서 조절) | 통과 |
| 실제 App 이동 실패 검사 | 제품 코드를 고치지 않는 테스트 부채라 첫 실행이 상태 단언까지 통과, 화면 단언 하나(`slot 이 하나면 헤더가 없음`)를 snapshot 트리 단언으로 바꿈 | 통과 |

과정의 어긋남: sd16-divider-press-focus 와 색 규칙은 제품 코드를 먼저 고친 뒤 검사를 썼습니다. lane 규칙상 제품 코드를 되돌려 수정 전 실패를 다시 만들지 않았고, 색 규칙의 수정 전 동작은 위 탐침 실행 기록으로만 남습니다. 누름 초점의 수정 전 동작(끌어도 초점이 없고 클릭하면 초점이 풀림)은 dividers QA 7절·12.3절의 분석 기록뿐이고 실행 기록은 없습니다.

## 6. 원본과 다르게 둔 점

- fix-desktop-14 dividers QA 7절 첫 항목의 "hover 색을 8px 누름 영역 전체에" 결정을 되돌려 원본(선 상자 `:hover`)에 맞췄습니다. 분할선끼리의 일관성은 모든 분할선에 같은 규칙을 써서 지킵니다.
- Git 그래프 분리선: 원본은 누를 때 초점과 키보드 조절이 있지만 native 는 키보드 조절 자체가 없어 누름 초점도 넣지 않았습니다(새 키보드 기능은 이 묶음 밖).
- diff 가운데 sash: Monaco sash 는 hover(지연 뒤)·끄는 중에 `sash.hoverBorder` 색을 보이지만 native 는 색이 없습니다. 이번 항목(놓은 뒤 남는 색)과 무관한 기존 차이라 고치지 않았습니다. 갱신(2026-12-22): 닫음. hover 300ms 뒤와 끄는 동안의 색을 넣었고 놓은 뒤 벗어나면 사라집니다(`2026-12-22-native-lane-fix-desktop-20-overlays.md`).
- 다른 버튼(보조 버튼 등)으로 분할선을 끌면 egui 는 끌기로 보지만 초점은 주 버튼만 줍니다(원본 `pointerdown` 의 `e.button > 0` 무시와 같은 쪽).
- 누름 영역 4px 이 옆 slot 본문에 걸쳐 있어 slot 분할선을 옆 slot 쪽에서 누르면 그 slot 에 slot 초점(`FocusSlot`)이 갑니다(검사 중 관찰, 이 묶음 전부터). 원본은 분리선이 패널 밖이라 slot 초점을 옮기지 않습니다. 범위 밖이라 보고만 합니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 둘을 좌우로 열고 사이 분할선을 끌었다 놓고 마우스를 그대로 둠 | 포인터가 1px 선 위가 아니면 곧바로 기본 색. 선 위면 hover 색 | user-17, 3절 1행 |
| 분할선 위 8px 안에 마우스를 올림(선에서 조금 옆) | 크기 조절 커서만, 선 색은 기본. 선 정확히 위에서만 hover 색 | 원본 `hover:bg-ring` |
| 같은 조작을 pane 분할선, 사이드바 분리선, Problems 위 분리선, Git 그래프 분리선, Markdown 편집기·미리보기 분할선에서 | 같음 | 4.3 표 |
| 분할선을 끌었다 창 밖에서 놓고 다시 창 안으로 | 선이 기본 색, 분할선이 포인터를 따라오지 않음(따라오면 놓기가 전달되지 않은 것, 버그 문서 남은 위험) | 버그 문서 |
| slot·pane·Markdown 분할선을 끌지 않고 클릭한 뒤 ←/→ | 초점이 분할선에 있어 크기가 8px 씩 바뀜. 끌고 놓은 뒤에도 같음 | 3절 3·4행 |
| 끌고 놓은 직후 | 분할선이 한 프레임도 옛 자리로 돌아가지 않음 | 4.3 |
| 헤더를 자기 slot 본문의 가장자리 넷·가운데로 끌기 | 끄는 동안 자기 slot 에 미리보기 없음, 놓아도 아무 일 없음, toast 없음. rail 아이콘으로 같은 자리에 놓으면 원본처럼 거절 toast | sd16-self-slot-noop |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| 보조 창 탐색기·Problems·Git 그래프 분리선의 놓은 뒤 색 전용 검사 | 4.3 표의 "없음" 칸 | 같은 `is_divider_ring` 한 줄을 쓰고, Git 그래프 실제 App 도우미는 fix-desktop-11 이 고치는 파일에 비공개로 있음 | 낮음 | 그 분리선 코드를 바꿀 때, fix-desktop-11 병합 뒤 갱신(2026-12-22): 닫음. 세 분리선 모두 실제 App 검사를 추가했고 놓은 뒤 색 결함은 없었습니다. 그래프 분리선에는 누름 초점과 키보드 조절도 넣었습니다(`2026-12-22-native-lane-fix-desktop-20-git-panels.md` 6절). |
| pane 분할선의 (가)·(라) 실제 App 검사 | pane 이 둘인 layout | slot 과 같은 `split_regions`, UI 검사가 hover·놓은 뒤·초점을 봄 | 낮음 | pane 분할 코드를 바꿀 때 갱신(2026-12-22): 닫음(같은 문서 6절). 결함 없음. |
| 사용자 문장의 "다시 드래그해야 원래대로" | 놓기가 egui 에 전달되지 않는 OS 경로(창 경계에서 바로 놓기 등) | headless 합성 입력으로 재현할 수 없음(GUI 실행 금지) | 중간: 그 경우 끌기 상태가 다음 누름까지 남음 | 7절 실기에서 재현되면 |
| 닫고 놓는 이동의 controller `CloseSlot` 경쟁 실패 | 같은 순간 대상 slot 닫기 | 이번 검사는 IO 실패로 같은 화면 상태를 고정, 경쟁은 시점 제어 포트가 없음 | 낮음(결과 화면 같음) | 서버 원자 이동 명령을 둘지 정할 때 |

## 9. 검증 명령과 결과

모든 명령에 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-16` 를 붙였습니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 38 바이너리 1158 통과, 실패 0 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과(vendored egui 기존 deprecated 경고 1건뿐) |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과(첫 실행은 새 검사의 `type_complexity` 로 실패, `Locate`·`IsSettled` 별칭으로 고친 뒤 통과) |
| 앱 `cargo check --quiet --all-targets --features inspection` | 0 | vendored eframe·wry 기존 경고뿐 |
| 앱 `cargo check --quiet --all-targets` | 0 | vendored eframe·wry 기존 경고뿐 |
| 앱 `cargo test --quiet --lib -- shell_layout project_rail shell_dividers auxiliary markdown --test-threads=2` | 0 | 82 통과, 1343 제외 |
| 앱 `cargo test --quiet --lib -- context_menu explorer tab rail terminal git --test-threads=2 --skip <휴지통 3건>` | 0 | 341 통과, 1084 제외 |
| UI·앱 `cargo fmt -- --check` | 0, 0 | `cargo fmt` 한 번 뒤 통과, 바뀐 파일은 이 묶음 파일뿐(`git status` 확인) |

실행하지 않은 것: UI `snippet_`·`설치된_monaco`(worktree 에 node_modules 없음, 메인 병합 게이트), remote-web wasm check(원격 삭제), `string_audit`(새 사용자 문구 없음), `terminal-host`(이 묶음이 터미널 코드를 바꾸지 않음, menus QA 11절 18 통과), 필터 없는 앱 전체, 휴지통 검사. 시간 초과로 실패한 검사는 없었습니다.

## 10. 바꾼 파일과 사유

| 파일 | 사유 |
| --- | --- |
| `UI/src/split.rs` | `is_divider_ring`(공개 API 영어 doc), `divider_pointer` 누름 초점 |
| `UI/src/shell.rs` | `split_regions` 색·`released` 크기, `explorer_resize`·`problems_resize` 색, 상수 `SPLIT_RELEASED_SALT` |
| `UI/src/git-scm.rs` | `graph_separator` 색 한 줄(우클릭 메뉴 경계 밖이지만 같은 종류 전수 요구, 최소 변경) |
| `APP/src/editor-markdown.rs` | Markdown 분할선 색 |
| `UI/src/project-drag.rs`, `project-drag-tests.rs` | sd16-self-slot-noop(앞 작업자) |
| `UI/tests/workbench.rs` | 자기 slot 검사(앞 작업자), `divider_findings` 단언, 키보드 기대값, 헤더 안쪽 누름 검사의 Context 분리 |
| `APP/src/application-shell-dividers-tests.rs` | 새 실제 App 검사 2, 기존 markdown 검사의 양옆 hover 기대 색 |
| `APP/src/application-project-rail-tests.rs` | 새 이동 실패 실제 App 검사, 상수 `PROJECT_FILE_BLOCKER` |

`toast.rs`, 버튼 정렬, 안내 화면, 스크롤 막대, AI 경로 파일, fix-desktop-11 소관 검사 파일은 건드리지 않았습니다.

## 11. 리뷰 반영(2026-12-16)

리뷰의 차단 항목은 없었고, 이 묶음에 걸린 비차단 항목을 아래처럼 처리했습니다.

| 리뷰 항목 | 처리 |
| --- | --- |
| `git-scm.rs` `graph_separator` 위 `///` 가 "포커스 색은 hover 나 끌기 중"이라고 남아 있음 | 코드(`is_divider_ring`: 포인터가 칠한 선 위이거나 끄는 중)에 맞게 "the pointer is on the painted line or dragging" 으로 고침. 주석 문장만 바뀌어 검사 대상 동작은 같습니다 |
| `split_regions` 의 `released` 는 host 가 이동을 거절하거나 놓기 전 크기로 되돌려 snapshot 이 그대로면 놓은 크기에 머묾 | 코드로 확인한 그대로입니다. 원본 패널 그룹도 배치를 직접 들고 있어 저장 실패가 화면 배치를 되돌리지 않습니다(3절 5행). 동작은 바꾸지 않고 아래 8절 테스트 부채에 한 행을 더했습니다 |
| `git-scm.rs` 한 줄이 "git-*.rs 는 우클릭 메뉴 여닫는 코드만" 경계 밖, 같은 시간 fix-desktop-17 이 같은 파일을 고침 | 10절에 사유가 있습니다. 병합 충돌 여부를 `git diff ca8c5f62 to_rust_native -- native/taide-native-ui/src/git-scm.rs` 로 확인했습니다: 병합된 fix-desktop-17 변경은 상수(47·74-76행), `commit_box`(738-831행), `not_a_repository`(932-939행), 검사 모듈 선언(2145행)뿐이고 이 lane 이 고친 `graph_separator`(1349-1381행) 구간과 겹치지 않습니다 |
| 새 실제 App 검사가 fix-desktop-11 소관 도우미(`inlay_hints_tests::key`, `base_tests`)에 의존 | 같은 명령으로 메인(`to_rust_native`)의 `application-inlay-hints-tests.rs`·`application-git-base-tests.rs` 가 기준 `ca8c5f62` 이후 바뀌지 않았음을 확인했습니다. fix-desktop-11 병합 뒤 서명이 바뀌면 병합 게이트의 앱 컴파일이 잡습니다(메인 확인 항목) |
| Git 그래프·Problems·보조 창 탐색기 분리선의 놓은 뒤 색 전용 검사 없음 | 8절 첫 행 그대로(테스트 부채) |

8절에 더한 행:

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요해지는 시점 |
| --- | --- | --- | --- | --- |
| slot·pane 분할선을 놓은 뒤 host 가 이동을 거절하거나 같은 크기로 답할 때의 화면 | 저장 실패를 주입해 snapshot 크기를 그대로 둠 | 원본과 같은 동작(놓은 배치 유지)이고 거절을 만드는 주입 포트가 slot 크기 저장 경로에 없음 | 낮음: snapshot 이 다시 바뀔 때까지 놓은 크기로 보임 | slot 크기 저장 실패를 사용자에게 알리거나 되돌리기로 정할 때 |
