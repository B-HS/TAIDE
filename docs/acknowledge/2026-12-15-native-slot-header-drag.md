# 2026-12-15 프로젝트 slot 헤더를 끌어 재배치

## 1. 배경

사용자가 2026-12-15에 병합된 native 개발 빌드를 직접 써 보다가, 나란히 배치된 프로젝트 창의 프로젝트 이름을 끌어도 위치를 바꿀 수 없다고 알려 주었습니다. 원본 TS 앱에서 배치된 프로젝트를 옮기는 방법은 왼쪽 rail의 프로젝트 아이콘을 끌어 다른 slot의 가장자리(분할)나 가운데(교체)에 놓는 것입니다(`src/widgets/app-shell/use-project-drag.ts`, `src/shared/lib/project-drag.ts` 79~83행 `resolveShellSlotDrop`, `src/widgets/app-shell/shell-slot-tree-view.tsx` 66~70행의 놓기 영역). slot 헤더(`src/features/shell-slot/shell-slot-header.tsx`)는 이름과 닫기 버튼만 있고 끌 수 없습니다. native도 같은 방식으로 옮겨져 있습니다(기능표 shell-52, shell-54).

## 2. 사용자 문장과 답

> "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"

| 질문 | 답 |
| --- | --- |
| "배치된 프로젝트의 위치를 바꾸는 방법을 확인했습니다. 원본 앱은 왼쪽 rail의 프로젝트 아이콘을 끌어 다른 프로젝트 창의 가장자리나 가운데에 놓는 방식이고(native에도 있음), 프로젝트 이름 줄(헤더)은 원본에서 끌 수 없습니다. 헤더의 프로젝트 이름을 끌어 재배치하는 기능을 새로 넣을까요?" | "헤더 끌기 추가 (Recommended)": 프로젝트 이름 줄을 끌면 rail 아이콘을 끌 때와 같은 놓기 영역(가장자리는 분할, 가운데는 교체)이 나오고 같은 규칙으로 옮겨짐. 원본에 없는 새 기능 |

## 3. 결정

- slot 헤더를 끌면 그 slot의 프로젝트를 끄는 것으로 처리합니다. 놓기 영역, 미리보기, 판정, 요청(`project_open_in_slot` 경로), 취소(Escape, 창 크기 변경)는 rail 아이콘을 끌 때와 같습니다. 새 서버 명령은 만들지 않습니다.
- 헤더를 끌지 않고 누르면 지금처럼 그 slot에 포커스가 갑니다. 닫기 버튼은 끌기 대상이 아닙니다.
- 이것은 원본에 없는 기능이고 사용자 결정입니다. 원본 재현 기준의 예외로 기록합니다.

## 4. 적용

lane `fix-desktop-14`(지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-14.json`)의 slot-drag 묶음이 구현합니다. 기능표 shell 영역에 새 행을 더합니다.

## 5. 기각된 대안

- 원본대로 rail 아이콘 끌기만 둠: 사용자가 고르지 않았습니다.

## 6. 구현 결과와 3절에서 달라진 점 (2026-12-15, lane `fix-desktop-14`)

- 3절은 "rail 아이콘을 끌 때와 같은 요청"이라고 적었지만, 그 요청(`project_open_in_slot`)은 이미 어떤 slot에 놓인 프로젝트를 서버가 거절합니다(`crates/taide-project/src/service.rs` 175~209행, `error.shellSlot.projectAlreadyInSlot`). 원본과 native의 rail 끌기도 같은 경우에 거절 toast만 띄웁니다. 메인이 결정을 쓸 때 이 규칙을 확인하지 못했습니다.
- 사용자가 고른 것은 "옮겨짐"이므로, 헤더에서 시작한 끌기를 다른 slot에 놓을 때는 원래 slot을 닫은 뒤 같은 자리에 놓는 host 명령(`MoveProjectToSlot` = `shell_slot_close` 다음 `project_open_in_slot`)으로 구현했습니다. 새 서버 명령은 없습니다. 두 번의 호출이라 원자적이지 않아, 두 번째 호출이 IO 오류로 실패하면 프로젝트가 열린 채 어느 slot에도 없게 됩니다(rail에서 다시 끌어 놓으면 됨). 원자적 이동은 Tauri와 함께 쓰는 서버 명령을 새로 둬야 하므로 하지 않았습니다.
- 메인 채택(다음 lane에서 반영): 헤더를 자기 slot의 가장자리에 놓으면 지금은 rail과 같은 요청이 나가 "이미 다른 슬롯에 열려 있는 프로젝트입니다" 오류 toast가 뜹니다. 바뀌는 것이 없는 놓기이므로 무동작으로 바꿉니다.
- 판정, 놓기 영역, 미리보기, 4px 문턱, Escape·창 크기 변경 취소, web preview 숨김은 rail 코드를 그대로 씁니다.
- QA: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-14-slot-drag.md`(사용자 실기 항목 7절).
