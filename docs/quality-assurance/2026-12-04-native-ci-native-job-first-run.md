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

앱 검사는 `--test-threads=4`로 먼저 실행하고, 실패하면 같은 명령을 `--test-threads=1`로 한 번 더 실행해 그 결과로 `app` 단계를 판정합니다(`be5321d8`).

정정(2026-12-13): 위 재시도는 병렬에서만 드러나는 결함을 직렬 재실행 통과로 가립니다. 재시도로 통과하면 `report app`이 0을 찍고 첫 실행 실패는 판정에 남지 않았습니다. 이 문단의 원래 문장("재시도도 실패하면 … 실제 회귀를 가리지 않습니다")은 틀렸습니다. 재시도는 2026-12-13에 게이트에서 없앴습니다(`docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md`, finding ci-release-1·2, test-quality-8).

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

## 9. 정정(2026-12-13)

8절의 기록은 실제 변경과 맞지 않았습니다. 2026-12-13 검토(finding ci-release-2·4·11, test-quality-7, moved-code-4·5)가 찾은 차이와 지금 상태입니다.

- `실제_app_window_reload…`: 원인을 찾지 않고 팝업 단언 두 개를 지웠습니다. 2026-12-13에 원인을 재현했습니다. 검사가 연 팝업은 그것을 그리는 위젯이 없어서, 한 `run`에 pass가 두 번 돌면 두 번째 pass 끝에 egui가 버립니다. CI 실패 후보는 macOS "동작 줄이기" 설정에서 toast가 처음 나타날 때 하는 크기 측정 `request_discard`입니다(`docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md`). 단언은 위젯이 매 pass 열어 두는 편집기 context menu로 되살렸습니다.
- `실제_외부_삭제로…`: 그려짐 단언을 문서 내용 단언으로 바꿨습니다. 원인은 LSP mock의 inlay hint(1행 4번째 글자)가 `body`를 `bo`·`dy`로 나누고, hint 응답이 첫 페인트보다 먼저 오는지가 부하에 따라 달라지는 것입니다. 단언은 되살렸고 mock은 빈 hint 모드로 바꿨습니다.
- `native_emmet의_기존후보는…`: 실패 기록이 없었고, 추가한 `emmet_enabled = true`는 기본값과 같아 아무것도 바꾸지 않았습니다. 2026-12-13에 대입을 기본값 확인 단언으로 바꿨습니다.
- 2절의 첫 실패 3건 중 `ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트…`는 고치지 않은 채 재시도에 기댔습니다. 2026-12-13에 닫힌 프로젝트로 늦게 온 탐색기 응답이 캐시를 다시 채우는 경로를 막았습니다. 이 흔들림의 원인이 그 경로였는지는 CI에서 확인하지 못했습니다.
- `command-catalog.test.ts`의 perf gate 재설정은 원인 파일(`perf-mark.test.ts`·`perf.ipc.test.ts`)의 `afterEach` 정리로 옮겼습니다.
- 8절의 green run은 게이트의 1회 재시도가 켜진 상태였고, 그 run이 재시도 없이 통과했는지는 기록이 없습니다. 그래서 31-B2는 **partial**입니다. 남은 것은 재시도 없는 게이트로 CI `native` job green run 1회입니다.
