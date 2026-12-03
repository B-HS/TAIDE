# 장애 경계: 입력·그리기·적용 세 단계와 경계 범위 (shell-12, commands-ui-82)

> 최종 갱신일: 2026-12-01 · 대응 커밋: `8edd2039`(boundary-2 병합본)

## 배경

원본 TS는 React `ErrorBoundary`를 8곳에 둡니다: 루트(`src/main.tsx` 45행), Welcome·Activity Bar·상태 표시줄(`src/widgets/app-shell/app-shell.tsx` 185·195·227행), 사이드바 패널과 편집기 영역(`src/widgets/app-shell/project-shell.tsx` 150·156행, 보조 창은 `auxiliary-window-shell.tsx` 132·138행). 편집기 영역 경계는 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. React 경계는 render와 lifecycle 오류만 잡습니다.

native(egui)는 그리는 중에 공유 상태(`EditorStore`의 문서·undo, PTY, 설정 명령)를 바로 바꾸므로, panic을 그냥 잡으면 반쯤 바뀐 상태가 남습니다.

## 결정

1. 구조(2026-10-26 사용자 결정 A, 2026-11-30 메인 채택 31-A2 A안): 영역의 한 pass를 입력(경계 밖, 되돌릴 수 없는 효과와 공유 상태 변경) → 그리기(경계 안, 공유 상태는 읽기만, 영역 소유 view 상태와 지역 출력만 변경) → 적용(그리기가 끝났을 때만 출력 반영)으로 나눕니다. panic pass는 출력을 버리고 그 영역의 view 소유 상태를 새 mount로 만들며, 영역 밖 store는 유지합니다. 앱 쪽 공용 형태는 `native/taide-native-app/src/domains/editor.rs`의 `PaintStage`입니다.
2. 루트 재시도의 의미(2026-11-30 메인 채택): `window.reload`와 같게 그 창의 UI만 다시 적재합니다(문서·undo·터미널·LSP·레이아웃 유지).
3. 범위(2026-12-01 사용자 결정 "원본 범위 전체"): 모든 탭 내용, 탭 바·문제 패널, 탐색기, 상태 표시줄을 경계 안으로 넣고 루트 fallback 동안 셸 밖 UI(팔레트·대화상자·toast 등)를 숨깁니다.
4. 확장 설계(2026-12-01 메인 채택): 편집기 영역 경계를 두 겹으로 둡니다. 바깥은 원본처럼 프로젝트 편집기 영역 전체, 안쪽은 pane 단위입니다. 한 pane의 탭 내용 장애가 다른 pane을 가리지 않습니다.
5. 판정 기준(2026-12-01 메인 채택): 다른 행과 같은 기준(구현 + 실제 App 경로 + 자동 검사)을 씁니다. fallback 픽셀 대조와 keypress→paint 측정은 사용자 실기 항목입니다. 그리기 단계가 섞인 지점이 경계 밖에 남아 있으면 partial입니다.
6. 경계 대상이 아닌 것: 입력 처리·tick·host 응답 처리의 panic은 앱 종료 뒤 hot-exit 복구로 둡니다(React 경계가 이벤트 핸들러를 잡지 않는 것과 같음). 이런 host 작업은 `error_boundary::uncaught`로 표시합니다.

## 이유

- 문서·undo·PTY 입력은 되돌릴 수 없으므로 경계 밖에서 끝난 트랜잭션으로 둬야 panic 뒤에도 일관됩니다.
- 입력을 그리기 전에 적용하므로 키 입력이 같은 frame에 그려집니다(한 frame 지연 없음).

## 기각된 대안

- 모든 경계를 `AssertUnwindSafe`로 감싸기(2026-10-27 기각된 C안): 편집 중 panic 뒤 깨진 문서가 저장될 수 있습니다(`docs/quality-assurance/2026-10-27-native-error-isolation-file-drop.md`).
- 체크포인트 복원(31-A2 설계 표의 C): `EditorStore`에 snapshot·restore API를 새로 만들어야 하고 복원 누락 시 위와 같은 위험이 있습니다.
- 31-A2 설계 표의 B안: `docs/handoff/native-completion/20-gates-31-33.md` 31-A2 "설계" 소절에 비교가 있습니다.
- fallback 픽셀 실기 전까지 partial로 두는 판정 기준(20 문서 31-A2 원문): 다른 행과 기준이 달라 5번으로 대체했습니다.

## 현재 상태와 남은 것

- 끝난 범위와 남은 3곳(Diff·ClaudeDiff와 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 주변 chrome)은 `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 7절에 있습니다.
- 실기에서 fallback을 보는 수단: `inspection` 빌드 + `TAIDE_NATIVE_PAINT_PANIC`(`./start.sh --fallback <영역>`).
- 갱신(2026-12-03): 위 남은 3곳은 2026-12-03 wave(boundary-popups·boundary-chrome·boundary-diff lane과 boundary-4 1/2)에서 모두 경계 안으로 옮겨졌고 shell-12·commands-ui-82는 complete입니다. 여러 편집기가 한 표면의 조각인 diff는 side 편집기의 view 쓰기도 모든 조각이 끝난 뒤 적용합니다(결정 1의 적용 단계). 최종 조사 표는 `docs/quality-assurance/2026-12-03-native-lane-boundary-4-leftovers-verdict.md` 3절입니다.

## 2026-12-03 보강 결정 (남은 지점을 닫을 때 정한 것)

1. 한 표면을 여러 조각으로 그릴 때는 조각마다 같은 경계 key에 합류시킵니다(`error_boundary::catch_outside`, UI `editor_surface.rs`의 `JoinedBoundary`). fallback 중이면 조각을 실행하지 않고, 한 조각이 panic하면 그 pass의 다른 조각 출력도 적용하지 않습니다.
2. 텍스트 편집기 탭과 Diff·ClaudeDiff 탭의 fallback 범위는 본문만이 아니라 탭 내용 전체입니다(브레드크럼, 배너, 찾기 위젯, Markdown 미리보기, Git footer, diff chrome, 수락·거절 막대 포함). 원본의 편집기 영역 경계가 탭 내용 전체를 감싸기 때문입니다.
3. 클릭처럼 그리는 중에 알게 되는 입력은 그리기의 지역 출력(효과 값)으로 돌려주고 적용 단계가 실행합니다. 키 입력은 그리기 앞 입력 단계에서 처리해 같은 frame에 그려지게 합니다.
4. 파일 이력 drawer의 diff 본문은 원본처럼 루트 경계에, 충돌 비교 대화상자의 diff 본문은 그 pane의 편집기 영역 경계에 속합니다.
5. 검사는 조각 이름으로 panic을 겨냥합니다(`inject_paint_panic_at`, `paint_point_at`). 조각이 여럿이면 이름 없는 주입은 첫 조각에서 터져 뒤 조각을 확인하지 못합니다.

기각된 대안: diff에서 side 편집기만 경계에 넣고 chrome을 밖에 두기(완료 조건 미달), 그리기 중 `&mut EditorStore`를 쓰는 위젯을 그대로 `catch_unwind`로 감싸기(위 "기각된 대안" 1번과 같은 이유).

근거와 조사 표: `docs/quality-assurance/2026-12-03-native-lane-boundary-popups-*.md`, `…-boundary-chrome-*.md`, `…-boundary-diff-diff-paint.md`, `…-boundary-4-leftovers-verdict.md`.
