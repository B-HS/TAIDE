# CI native job 단축: 문서 전용 push 건너뛰기, 병렬 4묶음, 의존성 캐시 (2026-12-16)

## 사용자 지시

> (2026-12-16 22:57경) "그리고 무슨 CI 가 36분이나 걸리는데 어떻게 최적화는못하는거야 ?"

측정 결과와 방법 네 가지(A 문서 전용 push 건너뛰기, B 병렬 job 4개, C 의존성 빌드 캐시, D 검사 실행 방식 변경)를 보여 주고 선택형으로 물었습니다.

| 질문 | 답 |
| --- | --- |
| "CI native job(지금 36~43분)을 어디까지 줄일까요? 측정 결과 검사 실행은 약 10분 30초이고 나머지 약 25분은 캐시 없는 컴파일입니다. 검사 항목과 명령은 어느 안에서도 그대로입니다." | "A+B (Recommended)" |

같은 때에 들어온 추가 문장입니다.

> "githuc action의 cache도이용할수잇으면 이요하고 뭐 여러가지 기법 많을듯한데"

적용(메인 해석): A 와 B 를 하고, C(GitHub Actions 캐시)도 함께 켭니다. 그 밖의 기법은 아래 "검토한 기법" 표대로 판단했습니다. D 는 하지 않습니다.

## 측정 (바꾸기 전)

run 49799055865(`e86dbb55`)의 `native` job, 게이트 단계 35분 31초. 단계 시각은 job 로그의 `<단계> <종료 코드>` 줄에서, 검사 실행 시간은 run 49771122329 의 로그 artifact 의 `finished in` 합에서 뽑았습니다.

| 구간 | 시간 | 그 가운데 검사 실행 |
| --- | --- | --- |
| 의존성과 앱 첫 빌드(`lsp-mock`) | 7분 25초 | 없음 |
| 앱 검사(`app`) | 11분 54초 | 7분 37초(lib 하나가 6분 47초) |
| 앱 inspection | 2분 57초 | 8초 |
| UI | 3분 36초 | 52초 |
| editor·syntax·terminal·retained·공용 | 4분 22초 | 1분 57초 |
| clippy 7종 | 5분 6초 | 없음 |
| fmt 5종 | 10초 | 없음 |

검사 실행은 합쳐 약 10분 30초이고 나머지 약 25분은 컴파일입니다. 원인은 셋입니다: 빌드 산출물 캐시를 꺼 둠(`cache-targets: false`), 21단계가 한 job 에서 직렬, 문서만 바꾼 push 도 전체 실행(2026-12-16 저녁 커밋 25개 가운데 17개가 문서뿐).

## 바꾼 것

| 항목 | 내용 |
| --- | --- |
| A. 문서 전용 변경 | 새 `changes` job 이 바뀐 파일을 GitHub compare API 로 받아, 전부 `docs/**/*.md` 또는 `docs/utils/**/*.json` 이면 `rust`·`native` job 을 건너뜁니다. `frontend` job 은 언제나 돕니다(prettier 검사가 문서를 덮음). 비교할 수 없는 경우(첫 실행, 파일 300개 이상, 수동 실행, API 오류)는 코드 변경으로 봅니다 |
| A 의 비교 기준 | push 는 직전 push 가 아니라 "이 브랜치에서 끝까지 돈(취소되지 않은) 마지막 CI 실행의 커밋"과 비교합니다. 새 push 가 앞 실행을 취소하므로, 직전 push 와만 비교하면 코드 push 의 실행을 문서 push 가 취소한 뒤 건너뛰어 그 코드가 검사되지 않는 구멍이 생깁니다(2026-12-16 23:35 에 메인이 찾아 같은 날 고침). PR 은 PR 의 base 와 비교합니다 |
| 문서로 치지 않는 것 | `docs/quality-assurance/assets/*.json`(native 검사가 `include_str!` 로 읽는 원본 대조 자료 2개가 있음), `docs/utils/` 의 script(게이트 script 포함), 저장소 루트의 md |
| B. 병렬 4묶음 | 게이트 script 에 환경 변수 `TAIDE_NATIVE_GATE_GROUPS`(공백으로 구분, 기본은 네 묶음 전부)를 더했습니다. 묶음: `app`(lsp-mock, 앱 검사), `app-extra`(lsp-mock, 앱 inspection, 앱 clippy 2종, 앱 fmt), `ui`(UI 검사·clippy·fmt), `crates`(editor·syntax·terminal·retained·공용 검사, clippy 4종, fmt 3종). 네 묶음을 합치면 기존 21단계 전부이고 명령은 한 글자도 바뀌지 않았습니다. 모르는 묶음 이름과 빈 선택은 종료 코드 2 로 거절합니다(이름을 잘못 적어 아무것도 돌지 않고 통과하는 일을 막음) |
| 로컬 게이트 | 변수를 주지 않으면 지금까지와 같은 순서로 21단계 전부를 돕니다 |
| C. 캐시 | `Swatinem/rust-cache` 의 target 캐시를 켜고 묶음마다 키를 나눴습니다(`native-<묶음>`). 캐시 복원 바로 뒤에 추적 파일 전부의 수정 시각을 새로 고쳐(`git ls-files -z \| xargs -0 touch`) 저장소 안의 crate 와 vendored fork 는 매번 다시 컴파일되고, registry 의존성만 캐시에서 옵니다 |
| C 의 정정(23:58) | 처음에는 위 touch 단계가 없었습니다. 이 action 이 저장소 안 crate 의 산출물을 남기지 않는다고 본 것이 틀렸고(workspace 밖 path 의존성은 남김), cargo 는 수정 시각으로 최신 여부를 판단하므로 바뀐 코드가 다시 빌드되지 않을 수 있었습니다. 캐시를 켠 지 55분 뒤, 캐시를 복원해 돈 실행 하나(49820915145)의 소요 시간이 이상해 찾았습니다. 그 실행을 근거로 한 판정은 없습니다. `docs/bug/2026-12-16-ci-target-cache-stale-local-crates.md` |
| 실패 로그 | artifact 이름이 `native-gate-logs` 에서 `native-gate-logs-<묶음>` 으로 바뀝니다 |
| 캐시 저장 | 검사가 실패한 job 도 의존성 캐시를 저장합니다(`cache-on-failure: true`). 캐시에는 registry 의존성 산출물만 들어 검사 결과와 무관합니다 |

## 검토한 기법

| 기법 | 판단 | 이유 |
| --- | --- | --- |
| 문서 전용 건너뛰기, 병렬 묶음, registry 의존성 캐시 | 적용 | 검사 내용이 바뀌지 않음 |
| 파일 수정 시각을 git 기록으로 되돌려 저장소 안 crate 까지 캐시 | 하지 않음 | cargo 는 저장소 안 crate 의 최신 여부를 수정 시각으로 판단합니다. lane 커밋은 병합보다 먼저 만들어지므로, 캐시보다 오래된 시각을 가진 바뀐 파일이 "최신"으로 판정돼 옛 코드를 검사할 수 있습니다. 게이트가 틀린 통과를 낼 수 있는 방법은 쓰지 않습니다 |
| sccache(내용 기준 캐시) | 보류 | 내용 기준이라 위 위험은 없지만 저장소 안 crate 는 거의 매 push 마다 바뀌고, GitHub 캐시에 작은 항목을 수천 개 올려 요청 제한에 걸리는 사례가 있습니다. A·B·C 의 실측을 본 뒤 앱 묶음이 여전히 길면 시험합니다 |
| 앱 검사 thread 수 변경, 다른 실행기, 검사 나눠 돌리기 | 하지 않음 | 검사끼리의 동시 실행 조합이 달라져 "재시도 없는 게이트"로 모아 온 흔들림 판정 기준이 바뀝니다 |
| 더 큰 runner | 하지 않음 | 유료입니다. 필요하면 따로 묻습니다 |

## 확인

- 로컬: `bash -n`, 모르는 묶음(`nope`)과 빈 선택 → 종료 코드 2, `TAIDE_NATIVE_GATE_GROUPS=crates` 실행 → 자기 12단계만 돌고 종료 코드 0(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-group-crates-1216.out`).
- workflow: `actionlint` 종료 코드 0, prettier 통과. 문서 전용 판정 식은 표본 파일 목록 여섯 가지(문서만, 게이트 script 포함, docs 자산, native 코드, workflow, 루트 md)로 확인.
- CI 실측 1회차(run 49814905849, 캐시 없음): `changes` 3초, `frontend` 1분 14초, `rust` 2분 14초, `native (crates)` 9분 35초, `native (ui)` 8분 37초, `native (app-extra)` 24분 7초, `native (app)` 20분 22초. 전체 벽시계 24분(바꾸기 전 36~43분). 캐시 크기: app-extra 728MiB, ui 376MiB, crates 124MiB, 저장소 합계 2.6GiB(한도 10GB)라 C 를 유지합니다. `app-extra` 가 가장 긴 것은 캐시가 없을 때 검사용과 clippy 용 의존성을 둘 다 처음부터 컴파일하기 때문이고, 캐시가 채워진 뒤의 수치는 `docs/PROCESS.md` 에 적습니다.
- CI 실측 2회차(run 49820915145, `ui`·`crates`·`app-extra` 는 캐시 복원): `ui` 1분 38초, `crates` 3분 48초, `app-extra` 6분 32초, `app` 22분 12초(캐시 없음), `rust` 5분 46초. 이 수치는 저장소 안 crate 를 다시 빌드하지 않은 상태의 것이라 쓰지 않습니다(위 정정). touch 단계를 넣은 뒤의 수치가 기준입니다.
- CI 실측 3회차(run 49826785944, touch 단계 포함, 네 묶음 모두 캐시 복원, 전체 success): `changes` 6초, `frontend` 1분 9초, `rust` 5분 57초, `native (ui)` 5분 53초, `native (app-extra)` 8분 30초, `native (crates)` 9분 41초, `native (app)` 16분 12초. 전체 벽시계 16분(바꾸기 전 36~43분). `app` 묶음 안에서는 의존성 첫 빌드가 7분 25초에서 1분 49초로 줄었고, 남은 14분은 저장소 안 crate 의 컴파일(약 6분)과 앱 검사 실행(약 7분)입니다. 캐시 합계 3.2GiB. 더 줄이려면 앱 검사 실행 시간을 줄여야 하고, 그 후보가 대기 방식 수정(`fix-desktop-21`)입니다.

## 영향

- 31-B2 의 연속 통과 표본은 새 구조(네 묶음이 모두 success)에서 다시 셉니다. 기준은 그대로입니다(`fix-desktop-11` 병합 뒤 연속 2회).
- 병합 게이트(로컬)는 바뀌지 않습니다.
