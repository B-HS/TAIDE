# 배치 31-B1 재감사의 후속 결과

> 작성일: 2026-12-03 · 재감사 결과와 행별 사유는 `2026-12-03-native-gate-b1-matrix-audit.md`(생성 문서)와 같은 이름의 `.json`에 있습니다. 이 문서는 내린 57행을 어느 lane이 어떻게 닫았는지 적습니다.

## 1. 요약

| 시점 | complete | 미완료 |
| --- | --: | --- |
| 재감사 전 | 584 | 6 (shell-12, commands-ui-82, editor-95, 실기 3행) |
| 재감사 반영 직후(`58bebd1f`) | 527 | 63 |
| boundary-4 병합(`70048a0a`) | 530 | 60 |
| 수정 lane 4개 병합(`ab4cb524`) | 586 | 4 (shell-57, 실기 3행) |

분모는 590으로 같습니다. followups-4 lane이 터미널 굵은·기울임 글꼴을 새 행으로 등록하면 591이 됩니다.

## 2. lane별 결과

| lane | 대상 행 | 결과 | QA 문서 |
| --- | --- | --- | --- |
| audit-shell | shell 24행(weak 18, shell-43, 비고 5) | 23행 complete, shell-57 partial(탐색기 분리선으로 접기·펼치기 없음) | `2026-12-03-native-lane-audit-shell-shell-a.md`, `…-shell-b.md` |
| audit-terminal | terminal-agent 9행(missing 1, unwired 1, weak 7) | 9행 complete. 스크롤바 thumb 구현, IDE 대기 요청 정리 루프 연결 | `2026-12-03-native-lane-audit-terminal-terminal-wiring.md`, `…-terminal-tests.md` |
| audit-settings | settings 14행, commands-ui 5행 | 19행 complete | `2026-12-03-native-lane-audit-settings-settings-a.md`, `…-settings-b.md` |
| audit-misc | explorer-search 5, preview 6, git 4, editor 4행 | 19행 complete. preview-23·24는 원본 앱 실기 확인이 남음(체크시트 S-1·S-2) | `2026-12-03-native-lane-audit-misc-explorer-preview.md`, `…-git-editor.md` |

## 3. 검사를 보강하다가 찾아 고친 원본 차이

각 항목의 근거와 검사는 위 QA 문서에 있습니다.

- 셸: 창 배경색 `#1e1e2e` 미연결, Welcome의 프로젝트 밖 파일 거부 누락, rail 설정 버튼이 글자였던 것, 그룹 구분선과 접근성 묶음, 제목줄 여백 8px, 이미 포커스된 pane 클릭이 layout을 바꾸던 것, 탭 전체가 아닌 일부만 클릭되던 것, 탭 색 토큰.
- 터미널: `38;5;0~7` 색의 bold bright, inverse 뒤 bold·dim 순서와 dim 불투명도, 밑줄 5종과 밑줄 색, Shift+PageUp·PageDown 이동량, IME 조합 시작 때 바닥으로 이동, 키 조합 20건(원본 xterm과 656건 대조), IME 조합 글자의 배경, 스크롤바와 overview ruler의 그리기 순서.
- 설정: 폴더 열기 실패 때의 toast 문구, 사용자 테마 목록의 로딩·빈 상태 문구, 언어팩 폴더 버튼 정렬.
- 탐색기: 트리를 읽는 동안 header와 툴바를 그리지 않던 것.
- 편집기: 활성 줄 번호 색과 포커스 없는 선택 색, mac에서 Cmd+Y가 redo로 동작하던 것.
- 미리보기: PDF·HWP가 외부 수정으로 다시 읽을 때 빈 화면이 되던 것.

## 4. 남긴 것

| 항목 | 상태 | 다룰 곳 |
| --- | --- | --- |
| shell-57 접기·펼치기 | partial | followups-4 lane |
| 탭의 좌우 여백·닫기 버튼 위치·탭 사이 선 | complete 유지, 배치 수치가 원본과 다름 | followups-4 lane |
| 미리보기 탭 제목 더블클릭이 고정 탭으로 바꾸는 동작 | 원본에 있는지 미확인 | followups-4 lane |
| 터미널 굵은·기울임 글꼴 | 기능표에 행 없음 | followups-4 lane이 새 행으로 등록하고 구현 |
| 설정 Appearance가 테마 재조회 동안 로딩으로 접힘, 새 테마 버튼의 적재 전 비활성 | 원본 차이 | followups-4 lane |
| preview-23·24의 원본 동작 | 코드만으로 미확정 | 사용자 실기(체크시트 S-1·S-2) |
| 테스트 부채(설정값의 저장 동작 전달, 보조 창 card 토큰, 대화상자 틀 조각 panic 등) | 기록됨 | 각 lane QA의 "테스트 부채" 절 |

## 5. 재감사의 한계

- 구현 존재, 제품 경로 도달, 자동 검사만 봤습니다. 원본과 동작이 같은지는 범위 밖입니다. 3절의 차이는 검사를 쓰면서 원본을 다시 읽었기 때문에 드러난 것이고, 검사를 새로 쓰지 않은 ok 513행에는 같은 종류의 차이가 남아 있을 수 있습니다. 사용자 실기가 그 확인입니다.
- 새 검사의 일부는 구현을 어긋나게 했을 때 실패하는지 실행으로 확인하지 않았습니다(작업자 규칙이 구현을 임시로 끄는 편집을 금지). 어느 검사가 그런지는 각 lane QA에 적혀 있습니다.
