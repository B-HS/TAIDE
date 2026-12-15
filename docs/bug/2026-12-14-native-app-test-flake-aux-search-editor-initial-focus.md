# 보조 창 검색 검사: 보조 창 파일이 늦게 열리면 편집기의 첫 포커스가 검색 입력의 포커스를 가져간다

- 날짜: 2026-12-14
- 대상 검사: `application::search_panel_tests::실제_app_보조_창_검색_보기의_일치는_그_창의_pane에_preview로_열린다`(ci2-aux-search)
- 처음 관찰: CI run 49299422210(병합 커밋 6c281fe9), `src/application-auxiliary-window-tests.rs:122:9` `phase=auxiliary results`(`step_until` 10초 대기 초과)
- 분류: 검사 결함(lane 지시의 후보 다, 비동기 결과가 오기 전에 입력). 제품 동작은 원본과 같습니다.
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-ci.md`

## 증상

보조 창 Search 보기에서 검색어를 입력하고 Enter를 누른 뒤 일치 요약(`search.matchCount`)이 10초 안에 나타나지 않았습니다. 부하가 없는 로컬 실행에서는 0.4초 안에 통과했습니다.

## 원인

- 검사의 보조 창은 `a.txt` 파일 탭 하나를 가진 pane이 포커스된 pane입니다(`application-search-panel-tests.rs` `project_state`의 `auxiliary_window(AUX_SLOT, file_tab(a.txt))`). 검사는 보조 창의 Search 탭과 안내 문구만 기다린 뒤 검색 입력을 누르고, 다음 프레임에 `needle`, 그 다음 프레임에 Enter를 보냅니다. `a.txt` 문서가 열렸는지는 기다리지 않습니다.
- 편집기는 그 창의 포커스된 pane에서 처음 그려지는 프레임에 포커스를 요청합니다: `focus = Some(pane) == self.target && self.focused != (pane, tab)`(`native/taide-native-app/src/domains/editor.rs` 6840~6844행) → `EditorRequest { request_focus: focus }`(7333행) → 같은 프레임에 `*self.focused = Some((pane, tab))`(7660~7662행). 보조 창은 이 값을 창별로 보관합니다(`application.rs` 1702~1708·2084~2087행, `auxiliary-windows.rs` 196~214행).
- 문서 열기는 host 작업자의 `OpenDocument` → `prepare_document`(mutation guard 대기 포함)로 비동기입니다. CI처럼 느리면 문서가 검사가 검색 입력을 누른 뒤에 도착하고, 그 프레임의 편집기 첫 그리기가 포커스를 가져갑니다. 그 뒤의 `needle`과 Enter는 편집기로 들어가고(`a.txt` 본문이 바뀜), 검색 입력의 `take_enter`(`native/taide-native-ui/src/search-panel.rs` 511~541행)는 포커스가 없어 Enter를 받지 않으므로 검색이 시작되지 않습니다.

## 원본 근거(제품 동작은 원본과 같음)

- `src/widgets/editor-pane/editor-pane.tsx` 363행: 파일 쿼리가 `isPending`이면 빈 `div`를 그리고, 데이터가 오면 `CodeEditor`를 붙입니다.
- `src/widgets/editor-area/pane-node-view.tsx` 179행: `autoFocus={node.id === focusedPaneId}`.
- `src/features/editor/code-editor.tsx` 360~374행: 모델을 붙이는 effect가 `autoFocus && isPathChange`이면 `editor.focus()`를 부릅니다. 처음 붙을 때 `activePathRef`가 비어 있으므로 `isPathChange`가 참입니다.

따라서 원본도 포커스된 pane의 파일이 늦게 열리면 그 순간 편집기가 키보드 포커스를 가져갑니다. native는 같은 동작이므로 제품 코드는 바꾸지 않았습니다.

## 재현(결정적)

임시 검사(지움): 원래 검사와 같은 fixture에서 첫 프레임 전에 `services.state.begin_owned_mutation()` guard를 잡아 `a.txt`의 문서 열기를 멈춘 채 Search 탭·안내 문구·검색 입력 누름까지 진행하고, guard를 놓아 문서가 도착하게 한 다음 원래 검사처럼 `needle`·Enter를 보냈습니다.

- 임시 출력: 누름 직후 `files=[] focused_editor=None`, 문서 도착 뒤 `focused_editor=Some((PaneId(..), TabId(..)))`, Enter 뒤 `documents=["needle\nneedle one\nother\n"]`(입력이 편집기로 들어감)
- 결과: `panicked at src/application-auxiliary-window-tests.rs:122:9: phase=auxiliary results`(CI와 같은 메시지, 10.42초)

## 해결

검색 입력을 누르기 전에 그 보조 창의 편집기가 첫 포커스를 가져간 상태(`shell_state.auxiliary_windows.focused_editor(auxiliary).is_some()`)를 프레임을 그리며 기다립니다(phase `auxiliary editor initial focus`). 이 값이 채워진 뒤에는 같은 pane·탭의 편집기가 다시 포커스를 요청하지 않으므로 검색 입력의 포커스가 유지됩니다.

## 검증

- 같은 guard 주입을 고친 검사 순서에 적용한 임시 검사: guard를 쥔 채 4프레임 동안 `files=[] focused_editor=None`, guard를 놓은 뒤 새 대기가 편집기 첫 포커스를 기다렸고, Enter 뒤 `documents=["needle one\nother\n"]`(편집기 본문 그대로), 일치 요약이 나타나 통과(지움).
- 고친 검사 단독 30회 반복과 앱 lib 전체 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- 보조 창이나 주 창에 파일 탭이 있는 상태에서 그 문서가 열리기 전에 사이드바·대화상자 입력에 타자를 치는 다른 실제 App 검사가 같은 방식으로 흔들릴 수 있습니다. 확인한 후보는 QA 문서 6절입니다.
- 사용자도 느린 기기에서 보조 창을 연 직후 파일이 열리기 전에 검색 입력에 타자를 치면 파일이 열리는 순간 입력이 편집기로 넘어갑니다. 원본과 같은 동작이라 고치지 않았고 QA 문서 실기 항목에 적었습니다.
