# 이 lane 의 배경과 메인 채택 결정 (2026-12-03, 아래 경로는 이 lane worktree 기준 상대 경로)
대상 행 shell-12·commands-ui-82(같은 기능, 지금 partial)의 남은 것은 '그리기 단계가 편집기 영역 경계 밖에 있는 3곳'입니다. lane 3개가 한 곳씩 맡아 동시에 진행합니다: boundary-popups(텍스트 편집기 peek·popup), boundary-chrome(텍스트 편집기 주변 chrome), boundary-diff(Diff·ClaudeDiff·파일 이력 diff 본문).

먼저 읽을 근거(이 순서):
1. docs/acknowledge/2026-11-30-native-error-boundary-stages.md 전문(세 단계 결정과 기각된 대안).
2. docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md 3.3절·7.1절, docs/quality-assurance/2026-12-01-native-lane-boundary-2-tab-contents-b.md 3~7절(공용 형태 PaintStage·AreaStage·discard, 남은 범위의 원인 분석).
3. docs/quality-assurance/2026-11-30-native-lane-boundary-editor-boundary.md(편집기 본문 그리기 세 단계 분리의 선례).
4. 원본: src/widgets/app-shell/project-shell.tsx 150-160행(편집기 영역 ErrorBoundary 가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌈), src/shared/ui/error-boundary.tsx(재시도 = 새 mount, 컴포넌트 지역 상태는 사라지고 store 는 남음). React 경계는 render 오류만 잡고 이벤트 핸들러 오류는 잡지 않습니다.

메인 채택 결정(그대로 구현, 다시 묻지 않음):
1. 한 pass = 입력(경계 밖: 문서·undo·선택·세션 시작/종료 같은 공유 상태 변경) → 그리기(경계 안: 공유 상태는 읽기만, 그 view 소유 상태와 지역 출력만 변경) → 적용(그리기가 끝났을 때만 지역 출력 반영). 클릭처럼 그리는 중에 알게 되는 입력은 그리기의 지역 출력(효과 값)으로 돌려주고 적용 단계가 실행합니다(터미널 메뉴의 MenuEffect 형태).
2. 금지: 공유 상태를 바꾸는 코드를 catch_unwind·AssertUnwindSafe 로 감싸 경계 안에 두기, EditorStore snapshot·restore(체크포인트 복원). &mut EditorStore 가 필요한 동작은 입력 단계나 적용 단계(경계 밖)에 둡니다.
3. 탭 내용의 그리기는 그 pane 의 (Region::EditorArea, pane instance) 경계 하나에 속합니다. 여러 조각으로 나눠 그릴 때는 같은 key 로 합류합니다(native/taide-native-ui/src/error-boundary.rs 의 catch_outside 가 그 형태입니다: fallback 중이면 실행하지 않고, panic 이면 그 instance 의 실패로 기록하고 pass 를 폐기). 한 조각이 panic 하면 그 pass 의 다른 조각 출력도 적용하지 않습니다.
4. fallback 은 그 pane 의 탭 내용 전체를 덮습니다. 다른 pane·탭 바·탐색기·상태 표시줄은 유지됩니다. panic pass 는 출력을 버리고 그 탭의 view 소유 상태(위젯 세션, egui 기억)를 새 mount 로 만들며 문서·undo·git cache·설정 같은 store 는 유지합니다.
5. 입력 처리·tick·host 응답 처리의 panic 은 경계 대상이 아닙니다(error_boundary::uncaught, 앱 종료 뒤 hot-exit 복구).
6. panic 이 없을 때 매 frame 큰 복제(문서 본문·결과 목록)를 더하지 않습니다. 키 입력은 같은 frame 에 그려집니다(입력을 그리기 전에 적용).
7. 경계 없이 그리는 기존 호출자(Direct, UI 하네스)는 동작이 이전과 같아야 하고, 기존 검사의 기대값은 바꾸지 않습니다.

검사용 주입 지점(세 lane 이 같은 코드를 넣어 병합 충돌이 없도록 아래를 글자 그대로 씁니다): 한 그리기 단계에 조각이 여럿이면 기존 inject_paint_panic 은 첫 paint_point 에서 터져 뒤 조각을 겨냥하지 못합니다. native/taide-native-ui/src/error-boundary.rs 의 fn paint_point 정의 바로 뒤(fn injected_panic_point 앞)에 다음 두 함수를 정확히 이 내용으로 추가합니다(이미 있으면 그대로 둠). 조각마다 그리기 코드 안에 cfg(any(test, feature = "inspection")) 로 paint_point_at(ui.ctx(), "<조각 이름>") 을 두고 검사는 inject_paint_panic_at 으로 그 조각을 겨냥합니다.

/// Arms a panic at the next [`paint_point_at`] of the region instance named `point`, so a check
/// can fail one part of a paint stage that has several.
#[cfg(any(test, feature = "inspection"))]
pub fn inject_paint_panic_at(
    context: &egui::Context,
    region: Region,
    instance: egui::Id,
    point: &'static str,
) {
    context.data_mut(|data| {
        data.insert_temp(egui::Id::new((PAINT_INJECTION_KEY, region, instance, point)), true)
    });
}

/// A named point inside a region's paint stage where a panic armed by [`inject_paint_panic_at`]
/// with the same name fires for the innermost boundary running its contents.
#[cfg(any(test, feature = "inspection"))]
pub fn paint_point_at(context: &egui::Context, point: &'static str) {
    let Some((region, instance)) = active_boundary() else {
        return;
    };
    if context
        .data_mut(|data| {
            data.remove_temp::<bool>(egui::Id::new((PAINT_INJECTION_KEY, region, instance, point)))
        })
        .unwrap_or(false)
    {
        panic!("synthetic native error boundary paint panic in {region:?} at {point}");
    }
}

병합 충돌을 피하는 규칙:
- 기능표의 shell-12·commands-ui-82 행과 docs/handoff 영역 문서는 이 lane 에서 고치지 않습니다(세 lane 병합 뒤 메인이 갱신). 아래 '검증과 문서' 절의 대응표·영역 문서 갱신은 건너뛰고, QA 문서에 갱신된 조사 표(경계 안/밖, verdict QA 3.3절 형식)와 '판정 제안'을 적습니다. 반환의 idStatus 에는 이 lane 지점 기준 판정을 적습니다.
- 실제 App 검사는 native/taide-native-app/src/application-tab-boundary-tests.rs 끝에 추가만 합니다(기존 helper 는 고치지 않고 사용, 새 helper 도 끝에 추가).
- 소유 범위 밖 파일은 서명 맞춤처럼 꼭 필요한 최소만 고치고 QA 의 '병합 주의' 절에 파일·함수·이유를 적습니다.
- 사용자 문구를 새로 만들지 않습니다(fallback 문구는 기존 errorBoundary.* 키).

