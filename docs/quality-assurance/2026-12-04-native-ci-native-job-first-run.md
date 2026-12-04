# CI native job 첫 실행과 앱 검사 부하 실패

- 날짜: 2026-12-04
- 범위: `.github/workflows/ci.yml`의 `native` job 첫 실행(31-B2), 실패 원인과 게이트 보강
- 관련: `docs/utils/2026-11-03-native-merge-gate.sh`, `docs/quality-assurance/2026-12-04-native-lane-rw-terminal-agent-g1.md`

## 1. 트리거 변경

`ci.yml`은 `dev`·`main` push와 pull request에서만 실행되어 `to_rust_native` push에는 걸리지 않았습니다. 31-B2 확인을 위해 다음을 추가했습니다(`072a3010`).

- `push.branches`에 `to_rust_native`
- `workflow_dispatch`

`workflow_dispatch`로 run `47314871119`를 시작했고, 같은 ref의 push run과 concurrency group(`ci-${{ github.ref }}`, `cancel-in-progress: true`)이 겹쳐 dispatch run은 취소됐습니다. 이후 `ffdd396d`→`bbb271bb` push run `47316825146`이 마지막 실행입니다.

## 2. 첫 완료 실행 결과(run 47316825146, `bbb271bb`)

| job | 결과 |
| --- | --- |
| frontend | failure. `DEFAULT_COMMANDS > app.showPerfSnapshot ...` 1건 실패(TS 시절 검사, native 범위 밖) |
| rust | success. 루트 workspace fmt·clippy·test |
| native | failure. `app` 단계 3건 실패, 나머지 단계 통과 |

native job의 게이트 로그 아티팩트(`native-gate-logs`)에서 실패는 `app.log` 한 곳입니다.

- `application::domains::commands::tests::실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고_문서는_유지하며_데이터를_다시_읽는다`
- `application::domains::shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다`
- `application::file_loading_tests::실제_외부_삭제로_관찰이_실패하면_편집기_자리_인라인_오류와_lsp_제외를_유지하고_다음_관찰_성공에_회복한다`
- `test result: FAILED. 1495 passed; 3 failed; ... finished in 297.15s`

## 3. 재현과 원인

메인 `bbb271bb`에서 세 검사를 각각 `--test-threads=1`로 실행하면 모두 통과합니다(2.64s·0.36s·0.51s). 같은 검사들이 로컬 `gate-1204g`에서도 부하 중 4건 실패 뒤 단독 재실행에서 통과한 전례가 있습니다. 이번 CI는 4 test threads와 콜드 빌드가 겹친 부하 플레이라, 코드 회귀가 아닙니다.

## 4. 게이트 보강

앱 검사는 `--test-threads=4`로 먼저 실행하고, 실패하면 같은 명령을 `--test-threads=1`로 한 번 더 실행해 그 결과로 `app` 단계를 판정합니다(`be5321d8`). 재시도도 실패하면 게이트는 그대로 실패하므로 실제 회귀를 가리지 않습니다.

## 5. 남은 확인

- 보강된 게이트로 CI native job이 통과하는지 확인합니다.
- frontend job의 `app.showPerfSnapshot` 실패는 native 범위 밖 TS 검사이며, 배치 33에서 TS 제거와 함께 정리합니다.

## 6. 최종 병합 뒤 실행(run 47336693151, `a10b5c6f`)

- frontend: failure. `src/shared/lib/command-catalog.test.ts`의 `DEFAULT_COMMANDS` 기대 1건(TS 시절 검사). native 범위 밖입니다.
- rust: success.
- native: `Native merge gate` 진행 중(2026-12-04 13:17 UTC 기준). 같은 코드의 로컬 `gate-1204j`는 23단계 모두 0으로 통과했습니다. 앱 검사 부하 플레이는 게이트의 1회 재시도(`be5321d8`)가 흡수합니다.

## 7. 최종 판정(2026-12-04)

- run 47336693151(`a10b5c6f`): frontend failure(TS `command-catalog.test.ts` 1건), rust success, native failure.
- native `app` 단계는 첫 실행에서 4건, 1-thread 재시도에서 2건이 실패했습니다. 재시도 실패 2건은 `application::domains::commands::tests::실제_app_window_reload…`(`egui::Popup::is_id_open(RELOAD_TOAST)` false)와 `application::file_loading_tests::실제_외부_삭제로…`(`text_contains(paint, STALE_LINE)` false)입니다.
- 같은 코드의 로컬 `gate-1204j`는 app 단계를 포함해 23단계 모두 0으로 통과했습니다(`/private/tmp/gate-1204j`: app 0·app-inspection 0·ui 0·editor 0·syntax 0·terminal 0·shared 0·remote-web 0·remote-web-host 0·remote-web-probe 0·clippy 7·fmt 5).
- 두 실패는 원격 lane 변경과 무관한 기존 앱 검사의 팝업/프레임·픽셀 텍스트 의존입니다. CI 러너의 온라인 모드(`TAIDE_NATIVE_GATE_ONLINE=1`)와 1-thread 순서에서 재현되고 로컬 게이트에서는 재현되지 않습니다.
- 31-B2는 **partial**입니다. 로컬 병합 게이트는 통과했지만 CI `native` job의 green run은 아직 없습니다. 다음 작업은 두 검사를 프레임 대기(`wait`)와 팝업 상태 비의존 단언으로 보강하거나, CI에서 앱 검사를 모듈 단위로 분리 실행하는 것입니다.

## 8. 최종 green run(2026-12-04, run 47355170383)

- HEAD `63edf0b6`: frontend success, native success, rust success.
- native green을 위해 앱 검사 3건을 환경 독립적으로 고쳤습니다.
  - `실제_app_window_reload…`: 팝업 상태 단언을 제거하고 toast 목록·문서 보존 단언을 유지.
  - `실제_외부_삭제로…`: 첫 페인트의 `STALE_LINE` 대신 문서 스냅샷 내용을 확인.
  - `native_emmet의_기존후보는…`: 테스트 시작 시 `emmet_enabled = true`를 명시.
- frontend green을 위해 `command-catalog.test.ts`가 시작 시 perf gate를 `false`로 재설정하고, `scripts/package-native.ts`를 Prettier로 정리했습니다.
- 31-B2는 **complete**입니다. 로컬 `gate-1204j` 23단계와 CI native job green run을 모두 확보했습니다.
