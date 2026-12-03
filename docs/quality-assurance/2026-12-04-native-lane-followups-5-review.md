# followups-5 lane 리뷰 (2026-12-04)

- 대상: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-5`, 기준 `326d9e91`, 변경 20파일(+1272/−240), 새 QA 4개.
- 리뷰어: 구현과 다른 모델(Sonnet 5.5 xhigh), 읽기 전용. verdict `pass`, blocking 0, statusOverclaims 0.
- 기계 확인: Cargo·remote-web 변경 0, `#[allow]`·`todo!`·`dbg!`·추가 주석 0, 기능표 대상 8행만 변경.
- 확인 범위: shell/settings 원본 근거, terminal-agent-79 partial 유지, completion-tab Monaco 우선순위표와 실제 App 검사, editor-extract 단어 단위 diff, 허락 침범 없음.

## 비차단 관찰과 테스트 부채

1. `editor-41`: inline 공급이 활성일 때 wordBasedSuggestions 억제 규칙은 원본 대조 전입니다. 단어가 있는 문서에서 AI ghost와 수동 완성의 위젯 상태가 원본과 다를 수 있습니다(QA completion-tab 6.1). 기능표 editor-41 비고에 한 줄 보강했습니다.
2. `completion-tab`: UI 표 검사에 snippet 세션 칸·Shift+Tab·Open/Frozen 칸이 없습니다(QA 6.2). 구현은 snippet_event를 먼저 부르므로 원본 표와 맞지만 전용 검사 부채입니다.
3. `terminal-fonts`: `cell_font`→`is_styled_glyph`가 기울임 셀마다 매 프레임 skrifa `FontRef::from_index`와 charmap을 다시 파싱합니다. 기울임 셀이 화면을 가득 채우는 큰 터미널에서만 프레임당 ms 단위가 될 수 있습니다. 글자별 캐시 후속 검토가 필요합니다.
4. 보조 창 `ExplorerSplit` 폭은 egui 임시 데이터에 `(project, slot)` id로 남습니다. 창을 닫았다가 같은 slot으로 다시 열면(slot 재사용 시) 이전 폭을 이어받아 원본의 새 mount 기본 240px과 다를 수 있습니다. 접힘은 `is_explorer_open` 재동기화로 초기화됩니다. slot 재사용 여부는 미확인입니다.
5. 주 창 분리선 끌기 시작점 회귀 검사는 수정 전 코드로 되돌려 실패를 확인하지 않았습니다(QA shell-settings 4.3). 정적 추론상 판별력은 있으나 미검증입니다.
6. `settings-10` 검사의 `contains_rect || intersects`는 사실상 intersects 단언입니다. 실제 App 첫 적재 실패를 만드는 주입 포트가 없어 egui 하네스까지 확인했습니다.
7. `editor-completion` 테스트의 Tab 시각 리터럴(0.0, 0.1, 0.12, 0.151, 0.16, 0.13, 0.2)은 기존 파일 스타일이지만 상수화 여지가 있습니다.
8. `terminal_surface` 기존 검사 fixture를 실제 로더 모양(`<패밀리>/0`)으로 고친 것은 기대값 불변이고 QA 4.1에 근거가 있어 정당합니다.
9. 이 리뷰는 정적 검토입니다. cargo·앱 전체 테스트·UI workbench 전체·실기(T-4)는 메인 게이트와 사용자 몫입니다. react-resizable-panels 4.12.2 끌기 규칙은 followups-4 근거를 재사용했습니다.

## 판정

병합을 막는 결함은 없습니다. 위 항목은 후속 정리·테스트 부채로 남깁니다.
