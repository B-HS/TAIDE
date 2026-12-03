# 이 lane 의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
배치 31-B1 재감사가 기능표의 complete 584행을 코드로 다시 확인해 근거가 부족한 행을 내렸습니다. 이 lane 은 그 가운데 자기 영역 행을 닫습니다. 근거는 docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md(방법, 판정 뜻, 4절의 행별 사유)와 원자료 docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.json 입니다. 원자료에서 행 id 로 찾으면 감사자가 본 implementation(구현 위치), reach(호출 사슬), tests(찾은 검사), reason(사유)이 있습니다. 작업 전에 대상 행 전부의 원자료 항목을 읽습니다.

감사 판정별 할 일:
- weak(기능표에서는 지금 partial): 구현과 제품 경로 도달은 확인됐으나 그 동작을 단언하는 자동 검사를 감사자가 찾지 못한 행입니다. 먼저 실제 코드로 다시 확인합니다. (가) 이미 그 동작을 단언하는 검사가 있으면 새로 만들지 않고 비고에 검사 이름과 파일을 적습니다. (나) 없으면 그 동작을 단언하는 검사를 추가합니다. 가능하면 실제 App 경로나 UI 하네스로, 순수 계산이면 단위 검사로 씁니다. 검사는 원본 TS 동작(기능표 '원본' 열이 가리키는 파일)을 기준으로 단언합니다. (다) 검사를 쓰다가 native 동작이 원본과 다르거나 빠진 것을 발견하면 원본을 확인해 고치고 QA 에 적습니다. 사용자 실기로만 확인할 수 있는 부분(실제 OS 창, 픽셀, IME)은 검사 대상에서 빼고 비고에 그 부분을 명시합니다.
- missing·unwired: 원본 TS 동작을 확인해 구현하거나 제품 실행 경로에 연결하고 검사를 추가합니다.
- note-mismatch(판정은 complete 그대로): 비고를 지금 코드에 맞게 고칩니다(없어진 파일·함수 이름, 사실과 다른 설명). 코드는 바꾸지 않습니다. 비고를 고치다가 실제 결함을 찾으면 QA 와 unresolved 에 적습니다.

기능표 갱신: 닫은 행은 complete 로 되돌리고, 비고 끝의 '재감사(2026-12-03, 31-B1): …' 문장을 '재감사(2026-12-03, 31-B1) 뒤 보강: <검사 이름과 파일, 또는 구현·연결 요약>. QA `<이 lane 의 QA 문서 이름>`.' 로 바꿉니다. 닫지 못한 행은 내려간 판정 그대로 두고 남은 것을 적습니다. 이 lane 의 대상 행만 고칩니다. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 갱신).

규칙:
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. 새 검사는 원본 동작을 근거로 쓰고, 가능하면 구현을 잠시 어긋나게 했을 때 실패하는지 확인한 뒤 되돌립니다(확인하지 못했으면 QA 에 그렇게 적음).
- 사용자 문구는 원본 카탈로그 키만 씁니다. 새 기능·새 디자인을 만들지 않습니다. 요청 밖 리팩터링을 하지 않습니다.
- vendored fork 는 native/vendor/<폴더> 에 있습니다(옛 문서의 다른 경로는 낡음).

다른 lane 과의 경계: boundary-4 lane 이 편집기 peek·diff·말풍선을 고치는 중입니다(UI 의 src/editor_surface.rs, src/diff-view.rs, src/editor-*.rs, src/error-boundary.rs, 앱의 src/domains/editor.rs, src/domains/git.rs, src/editor-locations.rs, src/git-editor.rs, src/application-tab-boundary-tests.rs). 다른 audit lane 도 자기 영역 파일을 고칩니다. 그 파일들은 건드리지 않습니다. 공용 파일(application.rs, lib.rs 의 모듈 목록, locale 카탈로그)은 자기 영역 블록 끝에 추가만 합니다.

