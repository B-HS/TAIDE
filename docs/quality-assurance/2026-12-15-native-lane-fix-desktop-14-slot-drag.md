# native lane fix-desktop-14 묶음 2/2 (slot-drag): 슬롯 헤더를 끌어 프로젝트 위치 바꾸기

작성일: 2026-12-15 · lane `fix-desktop-14`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-14`, 브랜치 `lane/fix-desktop-14`) · 기준 `59b4f4c8`(앞 묶음 dividers의 미커밋 변경 위에서 이어 작업) · 사용자 결정 `docs/acknowledge/2026-12-15-native-slot-header-drag.md`

대상: user-10(나란히 배치된 프로젝트 창의 헤더, 즉 프로젝트 이름 줄을 끌어 위치를 바꾸고 싶음). 원본에 없는 기능이고 사용자가 추가를 결정했습니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-10 | partial(10절 리뷰 반영에서 fixed → partial, 남은 것: 4절 첫 문단의 지시 이탈(헤더 놓기를 rail 요청 대신 닫고 놓는 이동으로 둠, 비원자)과 자기 slot 가장자리 거절 toast의 사용자 확인, GUI 실기) | `native/taide-native-ui/src/project-drag.rs`(`slot_header`, `resolve_header_drop`, `DropRequest::MoveToSlot`, `Press.source`), `native/taide-native-ui/src/shell.rs`(`project_shell` 헤더 grip, `project_drag_feedback`), `native/taide-native-ui/src/intents/shell.rs`(`Intent::MoveProjectToSlot`), `native/taide-native-app/src/domains/shell.rs`(`Command::MoveProjectToSlot`, `ensure_slot_move_allowed`, intent 처리) | UI workbench `슬롯_헤더의_프로젝트_이름을_4px_넘게_끌면_rail_끌기처럼_놓기_영역_미리보기와_끌기_타일을_그리고_rail_아이콘을_흐린다`(수정 전 실패, 10절에서 이름 끝 `_그리고_rail_아이콘을_흐린다`와 그 단언 추가), `슬롯_헤더를_다른_슬롯의_네_가장자리와_가운데에_놓으면_rail_끌기와_같은_자리로_그_프로젝트를_옮기길_요청한다`, `슬롯_헤더를_자기_슬롯_가운데에_놓으면_요청이_없고_자기_슬롯_가장자리에는_rail_끌기와_같은_요청을_보낸다`, `슬롯_헤더_끌기는_escape와_창_크기_변경에_취소되어_놓아도_요청이_없다`, `슬롯_헤더를_4px_안에서_놓으면_끌기가_아니라_그_슬롯_포커스만_요청한다`, `슬롯_헤더의_닫기_버튼과_root누락_경고와_옆_분할선에서_시작한_누름은_헤더_끌기가_되지_않는다`, UI 단위 `슬롯_헤더에서_시작한_끌기는_다른_슬롯에_놓으면_이동이고_자기_슬롯과_나머지는_rail_결과를_그대로_쓴다`, 실제 App `실제_app_이미_놓인_프로젝트의_rail_끌기는_거절되고_슬롯_헤더를_다른_슬롯_반대편_가장자리에_놓으면_좌우가_바뀌어_세션에_저장된다`, 실제 App `실제_app_슬롯_헤더를_끄는_동안_web_preview를_숨기고_그_프로젝트를_보이지_않는_slot에서_온_이동_요청은_어느_slot도_닫지_않고_거절된다`(10절 추가) |

## 2. 원본 근거

- rail 끌기: `src/widgets/app-shell/use-project-drag.ts` 22(`DRAG_ACTIVATION_DISTANCE_PX = 4`, `PointerSensor` `activationConstraint.distance`), 59-65(`pointerWithin` 우선, rail 위에서만 `closestCenter`), 121-128(`handleDragEnd`: `resolveShellSlotDrop`이 있으면 `openProjectInSlot`, 실패는 `toast.error(describeIpcError)`), `onDragCancel`.
- 놓기 판정: `src/shared/lib/project-drag.ts` 42-48(가운데는 `replace`), 79-83(`resolveShellSlotDrop`: 자기 slot 가운데만 요청하지 않음, "같은 프로젝트가 다른 slot에 있는 경우"는 서버에 맡긴다고 주석에 명시).
- 놓기 영역: `src/widgets/app-shell/shell-slot-tree-view.tsx` 49-110(헤더 아래 본문에만 `SplitDropZones`), 미리보기 `app-shell.tsx` 223 `ProjectDragPreview`.
- 헤더: `src/features/shell-slot/shell-slot-header.tsx`(이름 `span`, root 누락 경고 `span role='img'`, 닫기 `IconButton`은 `SHELL_SLOT_FOCUS_IGNORE_ATTRIBUTE` 안). 헤더에는 끌기 리스너가 없습니다(원본에 없는 기능).
- 커서: rail 아이콘(`src/widgets/app-sidebar/sortable-project-icon.tsx` 98-130)에는 `cursor` 클래스가 없고 dnd-kit도 커서를 바꾸지 않습니다. native rail 아이콘도 커서를 내지 않으므로 헤더도 커서를 바꾸지 않습니다(결정 5).

## 3. 이미 배치된 프로젝트를 rail에서 끌 때(결정 2, 서버 근거)

서버 규칙은 `crates/taide-project/src/service.rs` 175-209 `ensure_slot_placement_allowed`입니다: 대상 slot이 없으면 `NotFound`, 놓을 프로젝트가 어느 slot에든 있으면(`edge != Replace`이거나 그 slot이 대상이 아니면) `error.shellSlot.projectAlreadyInSlot`으로 거절합니다(원본 계약 §0.1 S-3, 한 프로젝트는 한 slot에만). `crates/taide-runtime/src/project_actions.rs` 382-434 `project_open_in_slot`이 이것을 먼저 부르고, native 앱 `domains/shell.rs`의 `Command::OpenProjectInSlot`도 같은 함수를 먼저 부릅니다.

| 끈 프로젝트 | 놓은 곳 | 요청 | 결과(원본·native 같음) | 근거 |
| --- | --- | --- | --- | --- |
| slot A에 있는 프로젝트 | 다른 slot B 가장자리 | `project_open_in_slot(edge)` | 거절, 오류 toast "이미 다른 슬롯에 열려 있는 프로젝트입니다…", 배치 불변 | service.rs 201-206, 크레이트 검사 `같은_프로젝트를_다른_슬롯에_또_두는_요청은_거부된다`, 실제 App 새 검사 1단계 |
| slot A에 있는 프로젝트 | 다른 slot B 가운데 | `replace` | 거절, 같은 toast | service.rs 203(`slot_id != target_slot`), 위 크레이트 검사(Replace로 단언) |
| slot A에 있는 프로젝트 | 자기 slot A 가장자리 | `project_open_in_slot(edge)` | 거절, 같은 toast | 크레이트 검사 `대상_슬롯을_같은_프로젝트로_교체하는_것은_허용되고_분할은_거부된다` |
| slot A에 있는 프로젝트 | 자기 slot A 가운데 | 없음(`resolveShellSlotDrop` 81) | 무동작 | UI 단위 `드롭_결과는_슬롯_분할_교체와_자기교체_무동작을_원본처럼_고른다` |
| 열려 있지만 slot에 없는 프로젝트 | 어느 slot 가장자리·가운데 | 같은 요청 | 분할·교체 | 기존 실제 App `실제_app_rail_drag는_프로젝트_순서_그룹_순서와_슬롯_분할을_runtime에_반영한다` |

native rail 끌기는 원본과 같으므로(두 곳에 보이거나 옮겨지지 않고 거절) 결함이 아닙니다. 고치지 않았습니다.

## 4. 결정 1~6의 구현 근거

결정 문서 3절의 "같은 규칙으로 옮겨짐"과 이 lane 지시의 결정 2("헤더 끌기의 결과는 rail 끌기와 같음")·완료 검사("좌우가 바뀌고 layout이 저장됨")가 3절 표 때문에 서로 맞지 않습니다. rail 끌기와 똑같은 요청을 보내면 헤더를 다른 slot에 놓을 때마다 거절 toast만 나오고 아무것도 옮겨지지 않습니다. 사용자가 고른 것은 "옮겨짐"이고 지시의 완료 검사도 이동이므로, 판정(놓기 영역·충돌·`resolve_drop`)은 rail 것을 그대로 쓰고 **헤더에서 시작해 다른 slot에 놓인 경우에만** 원래 slot을 닫은 뒤 같은 자리에 놓습니다. 새 서버(runtime) 명령은 만들지 않았고 기존 `shell_slot_close`와 `project_open_in_slot`을 한 host 명령 안에서 차례로 부릅니다. 자기 slot에 놓는 경우는 rail과 같습니다(가운데 무요청, 가장자리 rail 요청 → 서버 거절). 이 선택은 6절과 반환의 needsUserDecision에 확인 항목으로 적었습니다.

1. 끌기 자료·판정·미리보기·요청·취소·web preview 숨김: `project_drag::slot_header`가 rail 항목과 같은 `Press`(item `RailItem::Project(그 slot의 프로젝트)`)를 만들고 `source`에 slot id만 더 넣습니다. 이후 `begin_frame`·`advance`·`resolve_target`·`end_frame`·`is_dragging`(앱의 web preview 숨김이 읽는 값)이 rail과 같은 코드로 돕니다. 놓을 때 `resolve_drop` 결과를 `resolve_header_drop`이 다른 slot을 향한 `OpenInSlot`만 `MoveToSlot { from }`으로 바꿉니다. UI는 `ShellIntent::Shell(intents::shell::Intent::MoveProjectToSlot)`(영역 경계 규칙 04 문서 1.9: 새 shell intent는 `intents/shell.rs`), 앱은 `Command::MoveProjectToSlot`으로 보냅니다. 앱 처리: 프로젝트 확인 → `ensure_slot_move_allowed`(`from`이 아직 그 프로젝트를 보이고 대상과 다르며, 대상 slot이 있음을 `project_actions::contains_slot`으로 확인. 10절에서 쓰이지 않던 `edge` 인자를 뺌) → view state flush → `shell_slot_close(from)` → `project_open_in_slot`. 실패는 기존처럼 `HostReply::Failed` → 오류 toast입니다. host 명령은 한 worker가 차례로 처리하므로(`host.rs` 260-271) 닫기와 놓기 사이에 다른 host 명령이 끼지 않습니다.
2. 3절 표와 위 설명. 자기 slot 가장자리의 결과(rail과 같은 요청, 서버 거절)는 UI `슬롯_헤더를_자기_슬롯_가운데에_놓으면_요청이_없고_자기_슬롯_가장자리에는_rail_끌기와_같은_요청을_보낸다`와 UI 단위 검사로 고정했습니다.
3. 시작 조건: rail과 같은 `DRAG_ACTIVATION_DISTANCE`(4px 초과, `use-project-drag.ts` 22)를 같은 `PointerInput::advance`가 판정합니다. 문턱 아래 누름은 기존 `pointer_in_body`가 그대로 `FocusSlot`을 냅니다(누름 시점에 끌기 여부를 알 수 없으므로 문턱을 넘는 누름도 누를 때 포커스를 주는 것은 고치기 전과 같습니다). 헤더 grip은 헤더 사각형에 `Sense::CLICK`(초점 없음, 접근성 노드 없음)으로 자식보다 먼저 등록하므로 닫기 버튼(나중에 등록된 click 위젯)이 누름을 가져가고, hover 전용인 root 누락 경고는 `slot_header`의 `ignored` 사각형으로 뺍니다. 닫기 사각형도 `ignored`에 넣었습니다. 앞 묶음이 위로 올린 slot 분할선 포인터(`Sense::DRAG`, move_to_top)는 egui hit test 규칙(`native/vendor/egui-input/src/hit_test.rs` 395-412: 위에 있는 drag 전용 위젯이면 아래 click 위젯을 고르지 않음)으로 헤더 높이에서도 누름을 가져갑니다.
4. 헤더가 보이는 조건(slot 2개 이상, Zen 아님)은 그대로이고 grip은 헤더를 그릴 때만 등록됩니다. 끄는 동안의 모양은 rail 끌기의 40px 미리보기 타일(`project_drag_feedback`, `ProjectDragPreview`)을 그대로 쓰고, 타일 크기는 rail 버튼(`RAIL_BUTTON_SIZE` 40)이며 누른 점을 가운데로 둡니다. 헤더에는 새 장식이 없습니다. rail에 그 프로젝트 아이콘이 보이면 rail 끌기와 같은 코드가 그 아이콘을 0.4로 흐리게 그립니다(같은 프로젝트 끌기라는 결정 1의 결과).
5. 새 역할·문구 없음(`Sense::CLICK`은 focusable이 아니라 AccessKit 노드를 만들지 않음, `native/vendor/egui-input/src/context.rs` 1486-1491). 커서 변경 없음(rail 아이콘과 같음, 2절).
6. `project_shell`은 주 창의 slot 트리에서만 쓰이고 `project_drag::begin_frame`·`end_frame`도 `WindowScope::Main`에서만 돕니다. rail을 숨긴 상태(`sidebar_rail_collapsed`)에서도 헤더는 보이므로 끌 수 있고, rail이 없으니 rail 재정렬 대상도 없습니다. 보조 창에는 slot 헤더가 없습니다. 창 사이 이동은 만들지 않았습니다.

## 5. 검증

### 5.1 고치기 전 통과 수(제품 코드 변경 전, 앞 묶음 변경 포함 상태)

- 앱 lib 필터(먼저 실행): `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/fix-desktop-14 -- project_rail shell_layout ipc_sync --test-threads=2` → `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 1370 filtered out; finished in 3.13s`.
- UI crate 전체: `cargo test --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --features native-host,inspection --no-fail-fast --locked --offline --target-dir …/targets/fix-desktop-14 -- --skip snippet_ --skip 설치된_monaco` → 바이너리별 합 1080 passed, 0 failed(lib 519, workbench 91).

### 5.2 실패 검사 → 통과

- 새 기능이므로 수정 전 실패는 "헤더를 끌어도 놓기 영역이 나타나지 않는다"로 확인했습니다. UI `--test workbench -- 슬롯_헤더의_프로젝트_이름을`(제품 코드 변경 전): `panicked at tests/workbench.rs:10787:5: a press on a slot header's name carried past 4px is the project's drag`, `test result: FAILED. 0 passed; 1 failed; … 91 filtered out`.
- 구현 뒤 같은 명령: `test result: ok. 1 passed; 0 failed; … 91 filtered out`.
- 나머지 새 UI 검사 5개·UI 단위 1개·실제 App 1개는 구현 뒤에 썼으므로 수정 전 실행 기록이 없습니다(새 기능이라 수정 전에는 헤더 끌기 자체가 없음).

### 5.3 고친 뒤 통과 수와 게이트

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI 전체 `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco`(fmt 뒤) | 바이너리별 합 1087 passed, 0 failed(고치기 전 1080 + 새 검사 7: lib 519 → 520, workbench 91 → 97, 나머지 바이너리 수 불변). rail 끌기 기존 검사 `프로젝트_rail_drag는_…`·`프로젝트를_슬롯_가장자리와_가운데에_떨구면_…`·`그룹_헤더_drag는_…`·`루트_fallback은_진행_중인_탭과_프로젝트_drag를_…`와 앞 묶음의 분할선 검사 포함 |
| 앱 `cargo check --quiet --all-targets` | 종료 0 |
| 앱 lib `-- project_rail shell_layout ipc_sync --test-threads=2`(고치기 전과 같은 필터, fmt 뒤) | `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 1370 filtered out; finished in 2.90s`(고치기 전 22 + 새 실제 App 1, 시간 초과 없음) |
| 앱 lib `-- string_audit --test-threads=2` | `2 passed; 0 failed; … 1391 filtered out` |
| 크레이트 `taide-project` lib `-- 같은_프로젝트를_다른_슬롯에 대상_슬롯을_같은_프로젝트로 슬롯만_닫으면`(3절 표의 서버 근거, 코드 변경 없음) | `3 passed; 0 failed; … 95 filtered out` |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo clippy --quiet --all-targets -- -D warnings` | 종료 0 |
| UI·앱 `cargo fmt -- --check` | 둘 다 종료 0(`cargo fmt`를 한 번씩 돌렸고 바뀐 파일은 이 묶음이 고친 파일뿐, `git status`로 확인) |

UI crate의 `tests/snippet-parser.rs`·`snippet-session.rs`는 worktree에 `node_modules`가 없어 `--skip snippet_`로 뺐습니다(이 묶음과 무관, 메인 병합 게이트에서 실행). taide-model과 remote-web은 바꾸지 않았고 remote-web은 삭제됐으므로 wasm check는 해당 없습니다.

## 6. 원본과 다르게 둔 점(근거)

- 헤더 끌기 자체가 원본에 없습니다(사용자 결정 `docs/acknowledge/2026-12-15-native-slot-header-drag.md`, 원본 재현 기준의 예외).
- 헤더를 다른 slot에 놓으면 rail 끌기와 달리 원래 slot을 닫고 놓습니다(4절 첫 문단). rail 끌기의 같은 놓기는 원본대로 거절입니다. 그래서 "판정·미리보기·취소"는 rail과 같고 "요청"만 다른 slot일 때 이동으로 바뀝니다. 지시의 결정 1("판정과 요청을 헤더용으로 복사하지 않음")은 판정을 복사하지 않고 `resolve_drop` 결과를 감싸는 것으로 지켰습니다.
- 이동은 한 host 명령 안의 두 runtime 호출(`shell_slot_close` → `project_open_in_slot`)이라 원자적이지 않습니다. 닫기 뒤 놓기가 실패하면(세션 저장 IO 오류, 같은 순간 controller 쪽 `CloseSlot`으로 대상 slot이 사라짐 등) 프로젝트는 열린 채 어느 slot에도 없고 오류 toast가 뜹니다(rail에서 다시 놓을 수 있음). 사전 검사(`ensure_slot_move_allowed`)가 `from`이 그 프로젝트를 보이는지, 대상이 다른 slot이고 존재하는지를 닫기 전에 확인합니다. 이 사전 검사 실패 문구는 원본 키가 없는 내부 오류라 영어 원문이 toast에 그대로 나옵니다(기존 `shell slot not found: …`와 같은 방식, 실제로는 오래된 요청에서만 남).
- 닫기와 놓기 사이에 `ShellSlotsChanged`가 두 번 나가므로 한두 프레임 동안 남은 slot 하나만 보일 수 있습니다(실기 확인 항목).
- 옮긴 프로젝트는 새 slot id를 받으므로 slot 단위 화면 상태(Problems 열림, 사이드바 보기 전환·검색 패널 상태)는 원본에서 slot을 닫고 rail로 다시 놓을 때처럼 기본값으로 돌아갑니다. 프로젝트 단위 상태(탭·pane 트리·탐색기 폭)는 그대로입니다.
- 자기 slot 가장자리에 놓으면 rail과 같은 요청이라 서버가 "이미 다른 슬롯에 열려 있는 프로젝트입니다…" toast로 거절합니다(지시 결정 2대로 고정). 헤더 끌기로는 어색한 문구일 수 있어 확인 항목에 적었습니다.
- 헤더를 누르는 순간 그 slot에 포커스를 주는 기존 동작은 그대로라, 끌기가 된 누름도 누를 때 원래 slot에 포커스를 줍니다. 이동이 끝나면 서버가 새 slot에 포커스를 둡니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 프로젝트 둘을 좌우로 둔 상태에서 왼쪽 헤더의 이름을 눌러 오른쪽 프로젝트 본문의 오른쪽 가장자리로 끌어 놓기 | 끄는 동안 오른쪽 프로젝트 본문 오른쪽 절반에 파란 미리보기와 40px 끌기 타일, 놓으면 두 프로젝트의 좌우가 바뀜(잠깐 한 slot만 보일 수 있음) | UI·실제 App 검사, 6절 |
| 같은 헤더를 오른쪽 프로젝트 본문의 위·아래 가장자리에 놓기 | 상하로 나뉘어 끈 프로젝트가 위·아래에 놓임 | UI 검사(다섯 놓기 자리) |
| 오른쪽 프로젝트 본문 가운데에 놓기 | 오른쪽 slot의 프로젝트가 끈 프로젝트로 바뀌고 원래 왼쪽 slot은 사라짐(바뀐 프로젝트는 rail에 열린 채 남음) | UI 검사, 6절 |
| 끄는 중 Escape, 또는 끄는 중 창 크기 바꾸기 | 미리보기가 사라지고 놓아도 아무 일 없음 | UI 검사 |
| 헤더를 짧게 누르기(4px 안), 닫기 버튼·root 누락 경고에서 끌기, 두 헤더 사이 분할선 끌기 | 짧은 누름은 그 slot 포커스, 닫기·경고에서는 끌기가 시작되지 않음, 분할선은 크기 조절 | UI 검사 |
| 끄는 동안 web preview 탭이 보이는 slot | 끄는 동안 web preview가 숨고 놓으면 다시 보임 | 실제 App 검사가 web view 표시 조건(`is_web_view_unobstructed`)이 끄는 동안 거짓, 놓은 뒤 참임을 단언(10절). 실제 WKWebView 숨김은 실기 |
| 자기 slot 본문의 가장자리에 놓기 | 오류 toast "이미 다른 슬롯에 열려 있는 프로젝트입니다…", 배치 불변(rail 끌기와 같음) | UI 검사, 크레이트 검사 |

## 8. 테스트 부채

- 닫기 뒤 놓기 실패(6절 비원자성) 경로의 자동 검사는 없습니다. 재현에는 세션 저장 IO 실패 주입이나 controller `CloseSlot`과의 경쟁이 필요한데 지금 포트가 없습니다. 위험: 드물게 프로젝트가 slot 밖으로 빠짐(열림 유지, rail에서 다시 놓을 수 있음). 실행이 필요해지는 때: 서버에 원자 이동 명령을 둘지 결정할 때.
- (10절에서 갚음) 헤더 끌기 중 web preview 숨김은 실제 App 검사로 web view 표시 조건까지 단언했습니다. 실제 WKWebView가 숨는 모습은 headless라 실기 항목입니다.
- 닫기 뒤 놓기의 비원자성은 그대로입니다(첫 항목). 사전 검사로 막는 오래된 요청 경로는 10절 실제 App 검사로 덮었고, 남은 것은 6절의 닫기 뒤 실패 경로(세션 저장 IO 오류 등)입니다.
- 보조 창에는 slot 헤더가 없어 보조 창 헤더 끌기 검사는 해당 없습니다. rail 숨김 상태의 헤더 끌기는 같은 코드 경로라 따로 검사하지 않았습니다(헤더 grip 등록 조건이 rail 표시와 무관함을 코드로 확인, `shell.rs` `project_shell`).

## 9. 바꾼 파일과 범위 밖 변경 사유

- `native/taide-native-ui/src/project-drag.rs`, `project-drag-tests.rs`: 지시의 고칠 파일.
- `native/taide-native-ui/src/shell.rs`: `project_shell` 헤더 grip과 `project_drag_feedback`의 `MoveToSlot` 변환만. Welcome·버튼 helper·스크롤 영역은 건드리지 않았습니다(fix-desktop-12·13 경계).
- `native/taide-native-ui/src/intents/shell.rs`(지시 목록 밖): 앱으로 이동 요청을 보낼 intent가 필요했고, 04 문서 1.9 영역 경계 규칙이 새 shell intent를 루트 `ShellIntent`가 아니라 이 파일에 두라고 정합니다.
- `native/taide-native-app/src/domains/shell.rs`(지시 목록 밖, "앱의 project rail 배선"에 해당): `Command::MoveProjectToSlot`, worker 처리, `ensure_slot_move_allowed`, intent 처리. fix-desktop-15가 고치는 `command-dispatch.rs`·`domains/commands.rs`·keymap 파일은 건드리지 않았습니다.
- `native/taide-native-ui/tests/workbench.rs`(끝에 helper와 검사 6개 추가), `native/taide-native-app/src/application-project-rail-tests.rs`(`drag_rail_entry`가 새 `drag_from`을 부르도록 나누고 `slot_header_name`·`side_by_side`·실제 App 검사 1개 추가).
- 문서: 기능표 shell 영역 끝 새 행 shell-101(상단 합계 표는 건드리지 않음), `docs/handoff/native-completion/10-remaining-shell.md` 1.1절 갱신 한 줄.

## 10. 수정(fix-desktop-14 lane 리뷰 반영, 2026-12-15)

차단 항목은 없었습니다. 과대 판정 한 건(user-10·shell-101)과 slot-drag 몫의 비차단 항목을 반영했습니다. dividers 몫은 그 QA 12절입니다.

### 10.1 판정 정정: user-10 fixed → partial

리뷰 지적대로 두 가지가 남습니다.

1. 지시 결정 1·2("요청 경로는 기존 `OpenProjectInSlot`", "헤더 끌기의 결과는 rail 끌기와 같음")와 다르게 새 host 명령 `Command::MoveProjectToSlot`(닫기 → 놓기, 비원자)을 둔 것과, 자기 slot 가장자리에 놓으면 rail과 같은 요청이라 "이미 다른 슬롯에 열려 있는 프로젝트입니다…" 거절 toast가 뜨는 것은 사용자 확인 항목입니다(4절 첫 문단·6절). 사용자 결정 문서 3절의 "같은 규칙으로 옮겨짐"과 rail 서버 규칙(3절 표)이 함께 성립할 수 없어 생긴 이탈이므로 반환 needsUserDecision에 올렸습니다. 확인 전까지 user-10과 기능표 shell-101은 partial입니다.
2. shell-101의 complete 근거 중 "끄는 동안 web preview 숨김"과 "rail 아이콘 흐림"은 헤더 끌기로 직접 단언한 검사가 없었습니다. 아래 10.2로 보강했습니다.

### 10.2 근거 보강 검사

모두 구현 뒤에 쓴 단언이라 고치기 전 실행 기록은 없습니다(새 기능이고, 이 lane은 제품 코드를 임시로 되돌리지 않습니다).

| 검사 | 단언 | 기능 전·결함 시 실패 방식(분석) |
| --- | --- | --- |
| UI `슬롯_헤더의_프로젝트_이름을_4px_넘게_끌면_rail_끌기처럼_놓기_영역_미리보기와_끌기_타일을_그리고_rail_아이콘을_흐린다`(기존 검사에 단언 추가, 이름 갱신) | 헤더를 끄는 동안 그 프로젝트의 rail 아이콘이 제자리에서 `DRAGGING_OPACITY`(0.4) 하나로만 그려짐(`surfaces.rail_icons`) | 헤더 누름이 rail 항목과 같은 `RailItem`을 쓰지 않으면 1.0으로 그려져 실패 |
| 실제 App `실제_app_슬롯_헤더를_끄는_동안_web_preview를_숨기고_그_프로젝트를_보이지_않는_slot에서_온_이동_요청은_어느_slot도_닫지_않고_거절된다`(새 검사, `application-project-rail-tests.rs`) | (1) 끌기 전 web view 표시 조건 `NativeApplication::is_web_view_unobstructed`가 참, 헤더를 4px 넘게 끌어 다른 slot 위에 둔 프레임에서 `project_drag::is_dragging` 참이고 표시 조건 거짓, 놓아 이동이 끝난 뒤 다시 참. (2) 이동 뒤 `MoveProjectToSlot { project: alpha, from: beta가 보이는 slot, slot: alpha의 새 slot }`을 host에 보내면 오류 toast가 하나 늘고 session의 slot 트리가 그대로 | (1) 헤더 끌기가 `project_drag` 상태를 쓰지 않으면 표시 조건이 참으로 남아 실패. (2) 사전 검사가 없으면 `shell_slot_close`가 beta의 slot을 닫은 뒤 `project_open_in_slot`이 `projectAlreadyInSlot`으로 거절되어 toast는 늘지만 slot 트리가 바뀌어 실패 |

표시 조건을 검사에서 읽으려고 앱 `domains/preview.rs`의 `is_web_view_unobstructed`를 비공개에서 `pub(in crate::application)`로 바꿨습니다(지시 목록 밖 파일, 동작 변화 없음, 한 줄). 검사 도우미 `drag_from`은 놓기 직전 프레임에서 부르는 `held` 콜백을 받도록 바꾸고, 두 실제 App 검사가 같은 두 slot 준비를 `alpha_beta_side_by_side`·`right_edge_of`로 함께 씁니다(기존 검사의 단언은 그대로).

실제 WKWebView가 숨는 모습은 headless라 7절 실기 항목으로 남습니다.

### 10.3 비차단 항목

| 리뷰 항목 | 판단 | 반영 |
| --- | --- | --- |
| 새 UI·App 검사 7개 중 수정 전 실패를 실행으로 본 것은 1개뿐 | 맞음(5.2가 이미 밝힘). 이 lane은 제품 코드를 되돌려 실패를 보지 않으므로 실행 기록을 새로 만들 수는 없습니다 | 각 검사가 헤더 끌기가 없던 코드에서 어떻게 되는지 분석으로 적습니다(아래 표). `4px 안` 검사는 기존 동작 보존 검사라 기능 전에도 통과합니다 |
| 닫기·경고 제외 검사가 grip의 `ignored`를 비워도 통과하는지 미확인 | 분석: root 누락 경고는 `Sense::hover()`(`shell.rs` `project_shell`)라 hit test가 click 위젯으로 grip을 고르므로 `ignored`에서 빼면 경고 위 누름이 헤더 끌기가 되어 검사의 경고 부분이 실패합니다. 닫기 버튼은 grip보다 나중에 등록된 click 위젯이라 `hit_test.rs`가 위의 닫기만 click으로 고르고 grip은 `is_pointer_button_down_on`이 거짓이 되어, `ignored`에서 빼도 검사의 닫기 부분은 통과합니다(닫기 사각형의 `ignored`는 이중 보호) | 코드는 그대로 두고 이 분석을 적었습니다 |
| 지시 결정 1·2와 다른 새 host 명령, 비원자, 영어 원문 toast, `edge` 인자 실효 없음 | 이탈·비원자·자기 slot 거절 toast는 10.1과 needsUserDecision. `edge` 인자는 맞음: `ensure_slot_placement_allowed(session, None, …)`는 `project`가 `None`이면 대상 slot 존재만 보고 `edge`를 쓰지 않습니다(`crates/taide-project/src/service.rs` 183-209). 같은 사전 검사로 충분한 이유: 서버 규칙상 한 프로젝트는 한 slot에만 있으므로 `from`이 그 프로젝트를 보이면 `from`을 닫은 뒤 그 프로젝트는 어느 slot에도 없고, 대상은 `from`과 다른 slot이라 닫기 뒤에도 남아 `project_open_in_slot`의 같은 검사를 통과합니다 | `ensure_slot_move_allowed`에서 `edge` 인자를 빼고 대상 존재를 `project_actions::contains_slot`으로 확인(오류는 서버와 같은 `AppError::NotFound("shell slot not found: …")`, 동작 변화 없음). 오래된 요청 경로를 10.2 실제 App 검사로 덮었습니다. `from`이 그 프로젝트를 보이지 않을 때의 문구(`shell slot … does not show project …`)는 원본에 대응 키가 없어(원본에 없는 기능, `crates/taide-locale/resources/locales/ko.json`에 `error.shellSlot.*`는 `projectAlreadyInSlot` 하나) 기존 `shell slot not found: …`처럼 영어 원문으로 두었고 사용자 확인 항목에 넣었습니다 |
| 비공개 항목의 `///` doc 주석 | 맞음 | UI `project-drag.rs`의 `pub(crate)` `resolve_header_drop`·`slot_header` doc 주석을 지웠습니다. `intents/shell.rs`의 `Intent::MoveProjectToSlot`은 `pub mod intents`의 `pub` 항목이라 두었습니다 |
| GUI 실기 | 맞음 | 7절 그대로(web preview 줄만 근거 갱신) |

헤더 끌기가 없던 코드에서 각 검사가 어떻게 되는지(분석):

| 검사 | 기능 전 |
| --- | --- |
| `슬롯_헤더를_다른_슬롯의_네_가장자리와_가운데에_놓으면_…` | 헤더 요청이 비어 `landed(&header) == landed(&rail)`이 거짓 → 실패 |
| `슬롯_헤더를_자기_슬롯_가운데에_놓으면_…` | `assert!(was_dragging)` 실패 |
| `슬롯_헤더_끌기는_escape와_창_크기_변경에_…` | `assert!(was_dragging)` 실패 |
| `슬롯_헤더를_4px_안에서_놓으면_…` | 통과(기존 포커스 동작 보존 검사) |
| `슬롯_헤더의_닫기_버튼과_root누락_경고와_옆_분할선에서_시작한_누름은_…` | 통과(기능이 과하게 넓어지지 않는지 막는 검사). 분할선 부분은 dividers QA 12.2에서 헤더 안쪽 2px 누름으로 바꿔 raise가 없으면 실패하게 했습니다 |
| UI 단위 `슬롯_헤더에서_시작한_끌기는_…` | `resolve_header_drop`이 없어 컴파일 실패 |
| 실제 App `실제_app_이미_놓인_…` | 헤더 끌기가 없어 "header move" 대기가 시간 초과로 실패 |

### 10.4 게이트(이번 수정 뒤)

| 명령 | 결과 |
| --- | --- |
| UI `--test workbench -- 슬롯_ pane_분할선 problems_분리선` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 79 filtered out; finished in 0.30s` |
| UI 전체 `--no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 바이너리별 합 1087 passed, 0 failed(이전 차수와 같은 수, lib 520·workbench 97) |
| 앱 lib `-- project_rail shell_layout ipc_sync shell_dividers --test-threads=2` | `test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 1368 filtered out; finished in 3.31s`(이전 차수 `project_rail shell_layout ipc_sync` 23 + 새 실제 App 1 + `shell_dividers` 2) |
| UI·앱 `cargo clippy --quiet --all-targets -- -D warnings`(UI는 `--features native-host,inspection`) | 둘 다 종료 0 |
| UI·앱 `cargo fmt -- --check` | 둘 다 종료 0 |

`string_audit`은 새 사용자 문구가 없어 다시 돌리지 않았습니다(이전 차수 2 passed). 시간 초과로 실패한 검사는 없었습니다.
