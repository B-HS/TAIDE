# native 종료 저장이 첫 실패에서 남은 초안과 배치 저장을 건너뜀 (2026-12-22)

- 영역: shell (기능표 shell-10), lane fix-desktop-22 lifecycle-parity(a22-exit-parity)
- 심각도: 데이터 보존. 직접 종료(macOS 종료 요청 등 `on_exit` 경로)에서 저장하지 않은 편집 내용과 마지막 배치 변경을 잃을 수 있었습니다.

## 증상

`native/taide-native-app/src/application.rs` `shutdown`이 host·LSP·web worker 결과를 `?`로 확인하고 초안을 하나씩 mirror하며 `?`로 멈췄습니다. worker 하나가 실패(panic 등)하거나 초안 하나의 mirror가 실패하면 남은 초안, 편집기 위치 적용, 배치 저장(`host::flush_layouts`)을 모두 건너뛰었습니다. 직접 종료는 `finish_direct_exit`가 서비스를 정리하고 그대로 끝났습니다. 창 닫기는 실패하면 창을 유지하므로 메모리에는 남았습니다.

## 원본 동작

v0.3.0(`old-taide`, 326d5a35)의 `src-tauri/src/lib.rs` 1124~1136행은 `ExitRequested`·`Exit`에서 다른 단계와 무관하게 `flush_dirty_layouts`를 부르고, `src/entities/editor/mirror-flush-registry.ts` 58~70행은 pane 하나의 flush 실패를 삼켜 나머지 pane의 저장을 막지 않습니다.

## 원인

native 종료 저장을 한 함수의 순차 `?`로 옮기면서 각 단계의 실패가 뒤 단계를 막게 됐습니다.

## 해결

`shutdown`이 worker 결과, 초안 mirror(새 `mirror_drafts`·`mirror_draft`), 위치 적용, 배치 저장을 모두 실행한 뒤 첫 오류를 돌려줍니다. 오류의 우선순위와, 오류가 있으면 `drain_services` 전에 돌아가는 동작(창 닫기 실패 시 창 유지)은 그대로입니다.

## 검사

`native/taide-native-app/src/application-lifecycle-parity-tests.rs` 2개(초안 mirror 실패, host worker panic). 고치기 전 0 통과·2 실패, 고친 뒤 2 통과. 상세: `docs/quality-assurance/2026-12-22-native-lane-fix-desktop-22-lifecycle-parity.md` 4절.

갱신(2026-12-22, 리뷰 반영): 같은 파일에 실행 중인 `NativeApplication`의 창 닫기(`ViewportEvent::Close` → `close`)와 직접 종료(`on_exit` → `exit_application`) 경로에서 mirror 폴더를 막아 초안 mirror를 실패시켜도 배치가 저장되는지 보는 검사 2개를 더했습니다. 구현 뒤에 썼고 고치기 전 실패는 실행하지 않았습니다(04-rules 1.3절). 같은 문서 9.3절.
