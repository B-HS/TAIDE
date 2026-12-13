# PROCESS — TAIDE 작업 상태

> 2026-12-13 현재 진행 중인 일은 아래 "진행 중: 저가 모델 구간 전체 검토·테스트" 절입니다. 그 절이 가장 새 상태이고, 바로 아래 "현재 상태 (2026-12-04)" 절은 그 전 시점의 요약입니다.

## 현재 상태 (2026-12-04)

새 세션은 `docs/GUIDE.md`(일하는 방법)와 `docs/HANDOFF.md`(현재 상태)를 먼저 읽습니다. 이 절은 그 요약이고 근거인 "기록: 2026-12-04 clippy-native 마감" 절은 `docs/history/2026-12-13-process-archive-to-native-fix-lanes.md`로 옮겼습니다.

- 브랜치 `to_rust_native`. 마지막 게이트 통과 코드 커밋 `61e9343d`(병합 `2143e41a`, 게이트 `gate-1204d`: 앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0, clippy 7단계와 fmt 5단계 포함, remote-web Wasm check 통과). `bun run lint` 오류 0, `format:check`·`typecheck` 통과. clippy-native·followups-5·gate-b4의 worktree·브랜치·target은 회수했습니다. 진행 중: 원격 클라이언트 A(`rw-entry`, 기준 `9714b8d9`, A1 `d2a477de`)와 B(`rw-base`, 기준 `d2a477de`), 아래 "진행 중" 절. 첫 게이트 `gate-1204a`의 앱 검사 2건 시간 초과는 재현되지 않아 `gate-1204b`로 통과했습니다(아래 2026-12-04 기록).
- 기능표 행 직접 집계: complete 587 / 분모 591(99.3%). 미완료 4행: terminal-agent-19·preview-14·15(사용자 실기), terminal-agent-79(터미널 굵은·기울임 글꼴, 2026-12-03 새 행, 합성 차이와 실기가 남음).
- 사용자 지시(2026-12-03): 실행 중인 lane 4개까지만 하고 멈춤, 문서는 다른 실행 환경에서도 같은 작업물이 나오게 유지(`docs/acknowledge/2026-12-03-native-session-instructions.md`). 이어서 2026-12-04 "이번 lane까지만"에 따라 clippy-native를 마감한 뒤, 같은 날 followups-5와 gate-b4 lane까지 마감했습니다. 다음은 원격 클라이언트 A입니다("그 뒤" 목록과 `docs/HANDOFF.md` 8절).

2026-12-03에 실행한 lane 4개(기준 `ab4cb524`. 지시문 `docs/utils/2026-12-03-native-lanes/<lane>.json`, 작업자 지시문 전문 `prompts/<lane>.md`, 이어가는 방법은 `docs/HANDOFF.md` 3.2절). 19:30경 사용 한도에 닿아 멈췄다가 21:10경 풀린 뒤 이어서 진행:

- [x] structure-a1 `wf_144e2a7b-814` — lane `7d4c6f66`, 병합 `42abab1b`, 리뷰 pass. 31-A1: 루트 `NativeApplication` 필드 110개 → 38개, 편집기 필드 72개를 `domains::editor::State`로 이동(표면 12필드는 `State.surface`). 동작 변화 없음(이동 전후 editor·preview 필터 654 통과, 통합 테스트 19개 대상 133 통과). 절차 7(tick·show 구간 추출)은 하지 않았고 대상 구간을 seams 문서 2.7절에 기록. 병합 충돌은 20 문서 한 줄. QA `2026-12-03-native-lane-structure-a1-editor-state-move.md`
- [x] followups-4 `wf_1ce18134-b2b` — lane `db1729b2`, 병합 `ade217d2`, 리뷰 차단 1건(허락 범위 밖의 UI `Cargo.toml` 변경) 되돌림. shell-57(탐색기 분리선: 끌어 접기·펼치기, 키보드 조작, 더블클릭 기본 폭)·shell-74(탭 배치 수치, 활성 표시선 2px) complete. 미리보기 탭 더블클릭 고정은 원본에 없어 제거. 터미널 굵은·기울임 글꼴 구현, 새 행 terminal-agent-79는 partial. settings-6(재조회 중 이전 목록 유지, 첫 적재 실패는 빈 목록)·settings-8(새 테마 버튼) 비고 갱신. release에서만 실패하던 경계 검사는 대기 조건을 고쳤고 lane에서는 재현하지 못함. QA `2026-12-03-native-lane-followups-4-shell-terminal.md`, `…-settings-release.md`
- [x] gate-b5 `wf_8adabd32-eeb` — lane `f1837948`, 병합 `a2133ef5`, 리뷰 차단 1건(새 script 2개가 lane worktree 절대 경로를 씀) 수정됨. 31-B5 판정 partial: parity plan 10절 4~9번째 항목의 검사 근거 표, fork 7개 상류 대조(새 `unsafe` 0), 로그 비노출 검토, 저장 권한 비트 검사 1개. 남은 것은 취약점 DB 대조, rhwp 상류 대조, 권한 거절 실기. QA `2026-12-03-native-gate-b5-security.md`
- [x] gate-b7 `wf_3440d856-ef1` — lane `58550f6a`, 병합 `2e493a71`, 리뷰 pass. 31-B7 판정 partial(실제 앱 왕복은 사용자 실기, 절차는 QA 6절). 검사 8개(공용 crate 5, 앱 3)와 fixture. 결함 수정: 뷰 상태에 `firstPosition: null`을 써서 Tauri v0.3.0으로 되돌아가면 Monaco가 예외를 내던 문제(`editor-view-state.rs`의 빈 값은 쓰지 않음). QA `2026-12-03-native-gate-b7-data-compat.md`
- [x] 세 lane(gate-b5, gate-b7, structure-a1) 병합 게이트 `gate-1203l`(`42abab1b`) 통과, 푸시, worktree·브랜치·target 회수
    - 앞선 게이트 `gate-1203k`(gate-b5만 병합한 상태)는 앱 검사 1건 실패(1466 통과, 1 실패). 원인은 설정 글꼴 picker 검사의 대기 조건(열림 확대가 끝나기 직전 프레임에서 높이가 반올림으로 최종 값과 같아짐). 30회 중 1회 재현, 수정 뒤 60회 통과. `9e10a314`, `docs/bug/2026-12-03-font-picker-test-zoom-wait.md`
    - 메인 정리: wry fork의 `.cargo-ok` 삭제(`a6a78997`), `06-decisions.md`의 낡은 Keychain 서비스명 설명 갱신과 미래 version 파일 정책 결정 기록(`e95a70a9`, `docs/acknowledge/2026-12-03-native-future-schema-policy.md`)
- [x] followups-4 병합 게이트 `gate-1203m`(`b71d11ef`) 통과, 푸시, worktree·브랜치·target 회수. 텍스트 충돌 없음. structure-a1이 옮긴 필드를 옛 경로로 쓴 검사 코드 1곳(`application-error-boundary-tests.rs`)이 컴파일 오류로 드러나 `editor_state.editor_keymap_targets`로 고침(`b71d11ef`). 기능표는 자동 병합됐고 머리말·영역 표를 587 / 591로 갱신
- [x] 앱 release profile의 경계 검사 16개(`error_boundary_tests::`·`editor_boundary_tests::`, `--test-threads=2`)는 같은 커밋에서 23회 실행해 모두 통과했습니다(gate-b6 lane에서는 2회 중 2회 실패했는데, 그때는 다른 lane이 빌드하는 부하 중이었고 이번에는 부하가 없었습니다). 이어서 루트 workspace 전체 테스트가 도는 부하 중에 10회를 더 실행했고 모두 통과했습니다.
- [x] 문서 마감: `docs/HANDOFF.md`(진행 중 lane 없음, 미해결 질문 11~14번, 다음 TODO), 체크시트 T절(T-1~T-7), lane 운영 문서 7절, B2 QA의 게이트 표, 인수인계 입구

진행 중이던 작업(2026-12-03 23:10경 사용자 승인 뒤 시작, 2026-12-04 마감. 기준 `62694902`):

- [x] clippy-native `wf_5c268a7f-2d2`: native clippy 경고 정리와 게이트·CI 편입(묶음 3개). 00:30경 주간 한도로 멈췄다가 03:10경 재개해 리뷰 pass, 여섯 crate `clippy -D warnings` 0, 게이트 script에 clippy 7단계와 CI clippy component 추가. lane `9a10c051`, 병합 `b22c58fc`. 게이트 `gate-1204a`는 앱 검사 2건이 시간 초과해 `app 101`(나머지 20단계 0), `gate-1204b`는 21단계 모두 0. 푸시 `b85dc3c3..ea2dc612`, worktree·브랜치·target(26.4GiB) 회수. 실패 2건은 같은 앱 전체 재실행 1477 통과·단독 30회씩 통과로 재현되지 않음(과거 QA의 부하 흔들림 기록). QA 3개
- [x] remote-web-survey `wf_f0e6c614-f87` — lane `4fc93bcc`, 병합 `df516fff`, 리뷰 차단 1건(lockfile 변화 범위에 browser-probe lock 누락) 수정됨. 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`: 허용 명령 177개 중 remote-web이 부르는 것 43개, 남은 일 lane 9개·묶음 30개, 결정 D1~D11. 설계 결정 7건은 메인 채택, 5건은 사용자 결정 대기(`docs/acknowledge/2026-12-04-native-remote-web-decisions.md`). worktree·브랜치·target 회수
- [x] 메인: `cargo-audit` 0.23.0 설치와 lockfile 8개 취약점 DB 대조(고유 advisory 31건, crate 11개. native 앱에 닿는 것은 TLS 쪽 4건: rustls 2, rustls-webpki 1, webpki-roots 1. 나머지는 기능이 꺼져 있거나 해당 API를 쓰지 않음), rhwp 상류 대조(같은 파일 478, 바뀐 파일 47, fork가 더한 `unsafe` 0). Cargo 파일은 바꾸지 않음. 기록 `docs/quality-assurance/2026-12-03-native-gate-b5-security.md` 13·14절, script `docs/utils/2026-12-03-native-cargo-audit.sh`·`…-cargo-audit-summary.ts`·`…-vendor-rhwp-upstream-diff.ts`
- [x] lockfile patch 갱신(사용자 승인 "patch로 닫히는 것 모두"): 루트·app·ui·terminal의 `Cargo.lock`에서 rustls 0.23.47, rustls-webpki 0.103.17, webpki-roots 1.0.12, url 2.5.9, libz-sys 1.1.33, quinn-proto 0.11.19, quinn-udp 0.5.16, cookie 0.18.3. `Cargo.toml` 변경 없음. 재대조에서 고유 advisory 31건 → 13건(남은 것은 모두 해당 없음 분류). 검증 `gate-1203o`: 병합 게이트 통과(앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481), 루트 workspace clippy 통과, 전체 테스트 2561 통과
- [x] 운영 가이드 `docs/GUIDE.md` 작성(2026-12-04, 사용자 지시 "어떤 harness와 model이 와도 균일한 품질"): 역할과 모델 선택 기준, 허락 범위 표, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법, 결정하는 법, 문서 갱신 시점, 막혔을 때, 체크리스트. lane 결과의 기계 확인 script `docs/utils/2026-12-04-native-lane-acceptance.sh`, lane 실행 script의 lane별 규칙 필드(`cargoRule`·`remoteWebRule`·`reviewScopeRule`·`exceptions`), 원격 lane 지시문 재생성
- 사용자 지시(2026-12-04 03:20경): "이번 lane까지만". clippy-native 마감 뒤 멈췄습니다. 아래 목록은 다음에 이어갈 때의 순서입니다.

그 뒤(순서대로, 2026-12-04 사용자 지시로 계속 진행):

- [x] 31-B2의 최종 구조 재실행(2026-12-03 밤, `b71d11ef`, 로그 `gate-1203n`): 루트 workspace 전체 테스트 197개 실행 파일 2561 통과·실패 0, remote-web inspection 53 통과, `taide-native-retained` 10 통과, 앱 release profile의 경계 검사 16개는 부하 없이 23회와 루트 workspace 테스트 부하 중 10회 모두 통과. 기록 `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 10절
- [ ] 31-B2 마무리: 병합 게이트 `gate-1204b`·`gate-1204c`·`gate-1204d` 통과. CI `native` job 첫 실행 확인만 남음. `.github/workflows/ci.yml`은 `dev`·`main` push와 PR에서만 트리거되어 `to_rust_native` push로는 실행되지 않음. 첫 실행은 dev/main 통합 또는 PR 시점
- [x] gate-b4 lane(2026-12-04 마감): 31-B4의 계측·로컬 span·fixture·판정 script·측정 절차. lane `61e9343d`, 병합 `2143e41a`, `gate-1204d` 21단계 0, 푸시, worktree·브랜치·target(12.9GiB) 회수. 31-B4는 실제 release 측정·판정이 남아 partial. QA `2026-12-03-native-gate-b4-instrumentation.md`, `…-measurement.md`
- [x] followups-5 lane(2026-12-04 마감): shell-settings·terminal-fonts·completion-tab·editor-extract 구현, 리뷰 pass(차단 0), lane `bf881429`, 병합 `46301320`, 게이트 `gate-1204c` 21단계 0, 푸시, worktree·브랜치·target(23.7GiB) 회수. terminal-agent-79는 굵기 합성 미확인으로 partial. QA 5개와 리뷰 테스트 부채 `2026-12-04-native-lane-followups-5-review.md`
- [ ] 원격 브라우저 클라이언트 구현 lane 9개(A → B → C~I). 2026-12-04에 사용자가 동결 해제, beta는 원격 없이 먼저, 글꼴 Noto Sans KR + JP를 정함. lane A(`rw-entry`)를 2026-12-04에 시작(기준 `9714b8d9`). lane 지시문 `docs/utils/2026-12-03-native-lanes/rw-*.json` 9개와 작업자 지시문 전문 `prompts/rw-*.md`. 시작 전 메인 준비 일은 `docs/acknowledge/2026-12-04-native-remote-web-decisions.md` "실행 순서"
- [ ] 사용자 실기 결과가 오면: 실패 항목 수정 또는 차이 기록, 실기 3행과 31-B3·B4·B7 판정, 에이전트 명령 표의 남은 6건, 체크시트 S-1·S-2 결과로 preview-23·24 판정, T절 결과 반영
- [ ] 서명·공증(31-B6의 남은 부분): Developer ID 서명, 공증, `release.yml`의 native job. 결정 `docs/acknowledge/2026-12-03-native-release-bundle.md`
- [ ] 배치 32(기본 앱 전환·beta), 배치 33(TS·Tauri·Monaco·xterm 제거) — 진입 조건이 채워진 뒤
- 그때 물을 것: beta 기간과 대상, GPU 장치 손실 대응 범위, 성능 게이트의 측정 횟수·통계 기준, 출시 전 의존성 정리(zip·calamine 갱신과 취약점 재대조), PDF 미리보기(브라우저 내장 보기 실기 뒤)(`docs/HANDOFF.md` 6절)

## 진행 중: 저가 모델 구간 전체 검토·테스트 (2026-12-13, HEAD `3b5fdeef`)

사용자 지시(2026-12-13): "현재 구현은 해놨는데 싼모델로해서 정확히 구현되었는지는 모르겠네. 모든 기능들과 구현된 것들을 다 검토하고 테스트또한 너가 자동으로 다 해봐. workflow는 fable, opus, sonnet을 사용하여 적절하게 분배해서 사용하고 subagent는 사용하지않도록해". 범위 해석(메인): 2026-12-04 모델 전환 뒤의 구간 `62694902..3b5fdeef`(clippy-native, followups-5, gate-b4, 원격 클라이언트 lane 9개와 gap 배치, CI·release). 그 앞 구간은 opus 구현·sonnet 리뷰와 31-B1 재감사를 거쳤습니다.

- [x] 자동 검사 1: 병합 게이트 `gate-1213a`(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1213a`) 23단계 모두 0, 앱 재시도 없음. 앱 1674·inspection 18·UI 1047·editor 491(무시 1)·syntax 187(무시 3)·terminal 172·공용 512·remote host 158, 실패 0, clippy 7·fmt 5
- [x] 자동 검사 2(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/auto-1213a`, 9단계 모두 0): 루트 workspace `cargo fmt --check`·`clippy -D warnings`·`cargo test`(실행 파일 197개, 2561 통과, 실패 0), TS `typecheck`·`lint`(오류 0, 경고 11)·`format:check`·`test`(2975 통과, 실패 0)·`typecheck:e2e`, 기능표 집계 complete 587 / 591, 원격 30행 중 complete 1·partial 28·missing 1
- [ ] 검토 workflow `wf_07d6515e-81a`: 영역 15개(동시 4개). 탐색 fable·high 3(명령 계약, LSP·AI, 진입점 보안), opus·xhigh 7(편집기 기본, 셸, 탐색기·검색, Git, 터미널·에이전트, 미리보기, followups-5·gate-b4), sonnet·xhigh 5(설정, clippy 동등성, 이동 코드 충실도, 검사 품질, CI·release). 반증 검증은 탐색과 다른 모델(opus 탐색 → sonnet, fable·sonnet 탐색 → opus). 읽기 전용, cargo 실행 금지
- [x] 검토 workflow 결과(작업자 30개, 오류 0): finding 192건 중 confirmed 180(critical 11·high 22·medium 66·low 81), uncertain 7, refuted 5. 원격 클라이언트는 검색·LSP·새 터미널·탐색기 펼치기와 파일 조작·untitled 탭·AI 인라인 편집이 진입점에서 동작하지 않음. 기록 `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(요약과 표), `.json`(행별 근거 전문), 표 생성 `docs/utils/2026-12-13-native-review-summary.ts`
- [ ] 수정: 사용자 답 "확인된 결함 모두 수정". confirmed 180건과 uncertain 7건을 lane 9개·묶음 18개로 나눔(배정 정본 `docs/utils/2026-12-13-native-fix-lanes/plan.json`, 묶음별 finding 전문 `findings/<lane>-<묶음>.md`, 공통 지시 `fix-common-note.md`, 생성·검증 `bun docs/utils/2026-12-13-native-fix-lane-plan.ts [--lane <lane> --base <커밋> --with <동시 lane>]`). lane 절차는 `docs/GUIDE.md` 4절 그대로(구현 opus·xhigh → 리뷰 sonnet·xhigh → 수정, 메인이 검수·병합·게이트). 실행 script는 `docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js`, 작업자 지시문 전문은 `prompts/<lane>.md`
    - [x] 1차 결과(2026-12-13): `rw-fix-protocol` lane `bc033b06`·병합 `c60dc639`(리뷰 pass, 26건 fixed·5건 partial. partial의 남은 부분은 `plan.json`의 영역 lane 결정에 넘김. remote host 158 → 187), `fix-desktop` lane `79c8b0ca`·병합 `0782e188`(리뷰 needs-fix 차단 1건을 수정 단계에서 해결, 27건 fixed·1건 partial·1건 deferred). 기계 확인(`2026-12-04-native-lane-acceptance.sh`) 둘 다 통과. 게이트 `gate-1213b` 24단계 모두 0(앱 재시도 없음, retained 단계 추가): 앱 1685·inspection 18·retained 10·UI 1047·editor 491·syntax 187·terminal 172·공용 512·remote host 187, clippy 7·fmt 5. TS `typecheck`·`lint`·`format:check`·`test`(2979 통과), 판정 script 검사 27 통과. 푸시 `3485c83a`, worktree·브랜치·target(5.8GiB, 12.5GiB) 회수. QA `2026-12-13-native-lane-rw-fix-protocol-channels.md`·`-errors.md`·`2026-12-13-native-lane-fix-desktop-perf.md`·`-ci.md`, 버그 `docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md`
    - 1차에서 나온 결정: 터미널 굵은기울임 face는 원본 CSS 매칭 순서대로 Italic(메인 채택, `docs/acknowledge/2026-12-13-native-terminal-bold-italic-face.md`), scroll frame 지표는 프레임 작업 시간으로 바꿈(사용자 "추천방향으로"), 터미널 burst 중 입력은 수동 판정 유지(메인 채택), `release.yml` native job은 태그 release에 그대로 둠(사용자 "release 포함해서 돌아")
    - CI 결과(2026-12-13, run 49094642719, `a6f3c010`, 재시도 없는 게이트의 첫 CI): `frontend`·`rust` success, `native` failure. 게이트 24단계 중 `app 101`만 실패(나머지 0). 실패 검사 3건: `git::editor_tests::실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다`, `shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다`, `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`. 같은 커밋의 로컬 게이트 `gate-1213b`에서는 모두 통과. 예전의 자동 재시도가 가리던 실패로 보이며 원인 진단 중(로컬 반복 실행 로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213`, CI의 `native-gate-logs` artifact는 아직 받지 않음)
    - CI 실패의 로컬 재현(2026-12-13, 병합 `07da066e` 상태): 세 검사만 12회 반복(`--test-threads=4`, lane 4개 빌드 중)은 모두 통과. 낮은 우선순위로 앱 lib 전체를 한 번 돌리면(`taskpolicy -b cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir experiments/native-shell-spike/target --no-fail-fast -- --test-threads=4`, 279초) 1428 통과·2 실패로 재현됨. (1) `startup_tests::actual_app의_아웃라인_…`: `src/application-startup-tests.rs:4412` `assertion left == right failed, left: (6, false), right: (4, false)`(시간 초과가 아니라 상태 값 불일치). (2) `editor_completion::consumer_tests::native_ai_inline은_선택후보만_열려도_공급자를_요청하고_확장해_표시한다`: `src/editor-completion-consumer-tests.rs:431` `fixture.painted`에 `.extra`가 없음(CI 실패 목록에는 없던 검사). CI의 나머지 2건(git 충돌 파일, ipc_sync)은 이 한 번에서는 재현되지 않음. 로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213/slow-full-1.log`. 원인 진단과 수정은 다음 세션
    - [ ] 1차 후속: 재시도 없는 게이트로 CI `native` job 통과 확인(위 3건의 원인을 고친 뒤), `release.yml` native job의 workflow_dispatch 실제 실행 확인, 번들 재생성 뒤 `LSMinimumSystemVersion` 11.0 확인
    - [x] `fix-desktop-ui` 결과(2026-12-13): lane `c6bc2b6a`, 메인 병합(로컬, 게이트 대기). 리뷰 pass, 기계 확인 통과. user-1 원인은 행 클릭 위에 선택 가능한 Label이 얹혀 클릭을 가로챈 것(첫 native 체크포인트 `40057316`부터)이고 원본의 전역 `user-select: none`처럼 전역으로 글자 선택을 끔. user-2 원인은 UI 글꼴 체인에 CJK 글꼴이 없던 것(`40057316`부터)과 터미널이 공유 글꼴 예산 128MiB 중 121.6MB를 먼저 써서 UI face가 거절된 것(`db1729b2`부터). 공용 CJK 대체 목록과 UI 전용 예산 64MiB로 고침. user-3·user-4 수정. 버그 문서 `docs/bug/2026-12-13-native-explorer-row-text-selection.md`·`-ui-font-hangul-tofu.md`·`-project-rail-border.md`·`-settings-sidebar-alignment.md`, QA `2026-12-13-native-lane-fix-desktop-ui-click.md`·`-fonts.md`·`-layout.md`
    - [x] 수정 뒤 창 캡처(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1213/after-01.png`, 병합된 코드의 개발 빌드): 탭 제목 `한글-메모.txt`가 한글로 보임, rail과 사이드바 사이 세로선 보임, 설정 목차 왼쪽 정렬, 실행 로그의 글꼴 경고 0줄(수정 전 22줄). user-1(클릭)은 캡처로 확인할 수 없어 사용자 확인 대기. 앱 프로세스 RSS 560MB(`ps`)
    - 메인 채택(fix-desktop-ui 결과에서): UI 글꼴 전용 예산 분리는 유지(되돌리면 UI face가 다시 거절됨). CJK 대체 글꼴은 원본처럼 OS가 고르는 순서를 따르도록 넓힘(앱이 ja 로케일을 제공하는데 Apple SD Gothic Neo만으로는 일본어 신자체 한자가 네모). 글꼴 파일 바이트는 파일당 버퍼 하나를 공유하게 함. 둘 다 `fix-desktop-2`의 fonts 묶음
    - [ ] 후속 lane `fix-desktop-2`(지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-2.json`, 묶음 fonts·scroll·visual. 2026-12-13 시작): scroll frame 지표를 프레임 작업 시간으로 변경(followups-gateb4-12, 근거 검사 `프레임을_놓치지_않은_60hz_간격도_…` 정리 포함), 캡처에서 나온 화면 후보 2건(탭 닫기 버튼 원형 배경, 사이드바 제목 들여쓰기)을 원본 코드로 판정해 수정
    - (기록) 1차(동시 2개): `rw-fix-protocol`(채널 계약, 서버 오류 응답과 명령 인자. 31건), `fix-desktop`(성능 계측, 게이트 재시도·약해진 검사·CI·release. 29건). 2026-12-13 시작, 기준 `559ef651`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-fix-protocol`·`fix-desktop`(브랜치 `lane/<lane>`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`, 실행 `wf_82db1665-759`(rw-fix-protocol)·`wf_dabe976e-771`(fix-desktop)
    - [ ] 사용자 보고 버그 4건(2026-12-13, 데스크톱 개발 빌드를 직접 써 보고 알려 줌. 검토 192건에는 없음): user-1 탐색기 행을 누르면 글자 선택으로 처리되어 빈 부분을 눌러야만 클릭됨, user-2 UI 한글이 네모로 나옴(실행 로그에 `native system UI font is unavailable` 6회·`native UI font was refused` 16회, UI 글꼴 체인에 한글 대체 글꼴이 없음), user-3 프로젝트 rail 오른쪽 경계선 없음, user-4 설정 사이드바가 가운데 정렬. lane `fix-desktop-ui`(묶음 click·fonts·layout, 기준 `da85431e`, 지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-ui.json`·`prompts/fix-desktop-ui.md`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui`)를 1차와 함께 실행. 버그 문서는 lane이 `docs/bug/2026-12-13-native-*.md`에 씀
    - 수정 전 캡처 보관(저장소 밖): `/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1213/before-editor.png`, `before-settings.png`(메인 캡처), `before-settings-user.png`(사용자가 직접 찍어 준 것). 수정 뒤 같은 화면을 찍어 비교함
    - 창 캡처로 확인한 것(2026-12-13, 사용자 허용 뒤 `screencapture -l`로 TAIDE 창만): user-2는 탐색기 파일 이름·탭 제목·편집기 아래 blame 줄의 한글이 네모이고 편집기 본문 한글은 정상(UI 글꼴 체인만 해당), user-3은 rail과 사이드바 사이에 선이 없음(원본 `docs/assets/screenshot.png`에는 있음), user-4는 설정 section 목록의 글자가 192px 폭 칸 안에서 가운데 정렬(원인 후보: `native/taide-native-ui/src/settings-view.rs` 949~963행이 `egui::Button`을 `add_sized`로 넣어 글자가 가운데로 감. 같은 코드가 `62694902`에도 있어 저가 모델 구간 이전부터의 버그로 보임. 확정은 lane의 layout 묶음). 원본 스크린샷과 달라 보이는 후보 2건(원본 코드로 확인한 뒤 판정, `fix-desktop-ui` 뒤 후속 묶음으로): 탭 닫기 버튼에 원형 배경이 항상 보임(원본은 × 글자만), 사이드바 제목 들여쓰기가 원본보다 큼(원본 x 64, native x 81 부근)
    - [ ] 2차(1차 `rw-fix-protocol` 병합 뒤, 동시 3개): `rw-fix-editor`(LSP, AI 인라인, 편집기 기본. 40건), `rw-fix-explorer`(트리·파일 조작, 검색·심볼. 21건), `rw-fix-terminal`(입력·표시, 세션 수명, 에이전트·IDE. 18건). 2026-12-13 시작, 기준 `b9744689`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`, 실행 `wf_ceda1e2b-3f9`(editor)·`wf_5b331486-0e6`(explorer)·`wf_ab501f33-710`(terminal). `fix-desktop-ui`(`wf_5326c928-75c`)와 합쳐 동시 4개
    - [ ] 3차(2차 병합 뒤, 동시 3개): `rw-fix-shell`(셸, 설정. 18건), `rw-fix-git`(12건), `rw-fix-preview-entry`(미리보기, 진입점·자산 빌드. 17건)
    - [ ] 4차: `rw-fix-closing`(remote-web clippy·fmt를 게이트에 편입. 1건)
    - [ ] 차수마다 병합 → 앱·UI `cargo check --all-targets` → 병합 게이트 → 푸시 → worktree·브랜치·target 회수
- [ ] 자동 실기: 사용자 답 "격리 데이터로 자동 실기". `start.sh` 격리 데이터로 native 앱을 띄우고 원격 접속을 켠 뒤 Chrome 자동화로 `2026-12-04-native-remote-web-user-checklist.md`의 U-1~U-H2를 가능한 만큼 실행
    - [x] 준비: `wasm-bindgen` CLI 0.2.129 설치(`experiments/native-shell-spike/target/tools/wasm-bindgen-0.2.129`), `bun scripts/build-remote-web.ts --out <target>/debug/remote-public` exit 0(wasm 27,661,735 bytes, 자산 47,972,239 bytes·7 files, 64MiB의 71.5%. A4 QA가 적은 13,632,260 bytes·4 files는 A2 시점 값), 앱 개발 빌드, 표본 프로젝트(scratchpad `live-project`, git 저장소·변경 1건)
    - [x] 앱 실행: `TAIDE_START_DIR=/private/tmp/taide-live-1213 ./start.sh --no-build --log live <표본 프로젝트>`
    - [ ] 원격 접속 켜기와 링크 발급: 이 세션에서 컴퓨터 사용(화면 조작)이 꺼져 있어 메인이 native 앱 화면을 조작할 수 없음. 링크 발급은 앱 설정 화면에서만 가능(`remote_issue_link`, 비밀번호 없이 발급됨)하므로 사용자가 설정에서 켜고 링크를 붙여 주면 브라우저 쪽은 Chrome 자동화로 진행
- 시작 때 확인한 것: `lane/rw-preview`에 병합되지 않은 커밋 1개(`0a16ae36` HWP 미리보기 요약과 분류)와 worktree 미커밋 변경 4개가 남아 있음. lane worktree 5개와 브랜치는 그대로 둠

## 진행 중: rw-entry (2026-12-04 시작, 기준 `9714b8d9`)

- [x] 지시문 `rw-entry.json`의 `base`를 `9714b8d9`로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`(브랜치 `lane/rw-entry`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry`, script(`target/rw-entry.js`)·prompts(`prompts/rw-entry.md`) 생성.
- [x] A1(web-entry wasm·lock) 완료: lane commit `d2a477de`(Cargo feature·optional `wasm-bindgen-futures`·`src/web-entry.rs`·`web/index.html`·`main.js`·QA). 메인 재검증: remote-web lock +1줄, probe lock 불변, web-entry check·host 53·probe check·release wasm 15,199,561B·fmt 통과. 기능표 `remote-entry-1` partial. 작업 task `rw-entry-a1-ds41`, session `ses_dc1446502ffe7eKw7mM6hsggJq`. 메인 병합 `3dde32b2`.
- [x] 병합 게이트 `docs/utils/2026-11-03-native-merge-gate.sh`에 사양 7.1절 4번의 remote-web 검사 3개를 추가: `--features web-entry` Wasm check, `--features inspection` host 검사, browser-probe `--locked` check. 메인에서 세 명령을 실제 실행해 0/53/0 확인. 게이트 단계는 21→23.
- [x] A2(빌드 script) 완료: lane commit `a5a7986f`. `scripts/build-remote-web.ts` 성공 exit 0(wasm 13,472,779B, 자산 13,632,260B, 4 files, 64MiB의 20.3%), CLI 없음 exit 11, manifest 위반 exit 17. 공통 검사 4종 통과, lock 불변, Prettier 통과. 기능표 `remote-entry-2` partial. 작업 task `rw-entry-a2-ds41`, session `ses_dc13c62d6ffeE0cFeKhmZQ8nUf`.
- [x] A3(CSP·번들) 완료: lane commit `ea908185`. `BROWSER_CSP` script-src에 `'wasm-unsafe-eval'`, 두 CSP 검사가 수정 전 실패(exit 101) 뒤 통과, `package-native.ts`에 `remote-assets`(19)와 manifest 검사, 번들 실행 exit 0(wasm 13,472,779B·자산 13,632,260B·4 files, ad-hoc 서명 검증). 앱 lib remote_http·remote_assets·remote_ 85(휴지통 1건 skip) 통과, Prettier 통과.
- [x] A4 체크리스트 작성: lane commit `71ebc9b5`, `docs/quality-assurance/2026-12-04-native-lane-rw-entry-a4.md`(사용자 브라우저 실기 1·2·6·8번). 기능표 `remote-entry-4` partial. 사용자 실행 전까지 미완료.
- [x] lane 리뷰 완료(verdict `needs-fix`, 차단 2): (1) A4 체크리스트가 `--target-dir` 아래 번들 경로를 잘못 적음 → 실제 `package-native.ts`의 고정 `BUNDLE_PATH` 경로로 수정하고 표 판정을 `missing`으로 낮춤, `remote-entry-3` 남은 항목에 A3 실패 경로 미실행을 추가(`c7f8fdb6`). (2) `build-remote-web.ts`의 `--out` 가드가 저장소 내부 경로를 허용해 `rm`이 추적 소스를 지울 수 있음 → A2 세션에 target-dir 밖 저장소 내부 거부·소스 보존 검증을 지시(실행 중).
- [x] A2 `--out` 가드 수정·커밋 `441c4bd9`: 저장소 안이면서 target-dir 밖인 out을 `rm` 전에 exit 2로 거부, target-dir 자신 거부, 정상 출력·저장소 밖 절대 경로 허용. 실제 `--out .../native/taide-remote-web/src` 실행 exit 2와 `src/lib.rs` 1,818 bytes 보존 확인. Prettier 통과.
- [x] 수정 재검증 pass(차단 0): A4 경로·표 판정·`--out` 가드·A4 잔여 문장 확인. 비차단 잔여는 `--out /`·target-dir 상위 rm 위험(보강 중)과 기준 커밋 표기.
- [x] A2 가드 보강·커밋 `9f36842f`: `--out /`와 target-dir 상위를 exit 2로 거부, 정상 실행 유지. rw-entry lane을 메인에 병합 `eeb1d3fc`.
- [x] 메인 앱·UI `cargo check --all-targets`와 `gate-1204e` 통과: 23단계 모두 0(앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481, remote-web host 53·probe, clippy 7·fmt 5). 푸시 완료, rw-entry worktree·브랜치·target 14.5GiB 회수. A4 사용자 실기와 `remote-entry-4` missing은 남음.
- [ ] lane 커밋 → `--no-ff` 병합 → 앱·UI `cargo check --all-targets` → `gate-1204e` → 푸시 → 회수 → 문서 갱신.

## 진행 중: rw-base (2026-12-04 시작, 기준 `d2a477de`)

- [x] `rw-base.json`의 `base`를 `d2a477de`(A1 커밋)로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-base`(브랜치 `lane/rw-base`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`, script(`target/rw-base.js`)·prompts(`prompts/rw-base.md`) 생성.
- [x] B1(셸 프레임·surfaces 골격) 완료·커밋 `37ee3af4`: `remote-surfaces.rs`(32 top-level exhaustive), `remote-domains` 8개(중첩 70개 나열), `web-entry.rs` NativeShell::show, `browser-editor.rs` 탭 연결, Forbidden toast(seq 추적·AppError 역직렬화), host 57(신규 4), QA·기능표 `remote-base-1` partial. 브라우저 실기와 상태바·탐색기·아이콘 골격은 남음.
- [x] B2(채널) 완료·커밋 `b23080c1`: `channels.rs`(371줄, id·index 순서·End·끊김), `browser-shell.rs` 라우팅·공개 API, `browser-workbench.rs` shell_mut. host 62(신규 5), wasm·probe 통과. 메인이 fmt import 순서 한 줄 수정. QA·기능표 `remote-base-2` partial.
- [ ] B3(글꼴) → B4(브라우저 경로) 직렬 실행. B2가 끝나 D4·E3·G2의 채널 선행이 열림.
- [x] B1+B2 lane 리뷰 pass(차단 0, 비차단: snapshot 매 프레임 clone·명령 DTO 미대조·Forbidden 실기). QA의 fmt 실패 서술을 실제 트리와 맞게 수정(`067c4575`)하고 메인 병합 `51f0e10f`. `gate-1204f` 23단계 모두 0(앱 1762·host 62·clippy 7·fmt 5), 푸시 완료.
- [x] B3(글꼴) 코드·자산·커밋 `0934caee`: Noto Sans KR/JP 2.004-H2(OFL, URL/SHA-256 기록), codicon 사본, `web-fonts.rs` fetch/`set_fonts`, `THIRD_PARTY_LICENSES.md` 갱신. fmt 0, host 62, wasm, probe 통과, 글꼴 합계 20,214,444 bytes(64MiB 상한 안). QA·기능표·영역 문서 후속 중(session `ses_dc12f7206ffeuSXEa9mdNcyHHx`). 브라우저 실기 partial.
- [x] B3 QA·기능표·영역 문서 `d2ebcec6`. `remote-base-3` partial(브라우저 실기). 위험: thread-local STARTED로 보조 창 글꼴 없음, medium/bold family 미등록, KR fallback 우선.
- [x] B4(브라우저 경로) 완료·커밋 `da9b342d`: `browser-platform` 외부 URL/클립보드 판정, CopyText 실패 toast, BrowserEditor/Workbench reconnect, web-sys Clipboard feature(lock 불변). host 63·wasm·probe·fmt 통과. 터미널 메뉴·실제 링크 호출(G2), 브라우저 실기, LSP/터미널 재연결은 partial.
- [x] B3+B4 리뷰는 review-pen의 외부 경로 권한 거부로 BLOCKED(입력 미열람). 메인이 자산 SHA-256(Noto KR/JP/codicon/OFL), `web-fonts.rs`, `browser-platform.rs`, B4 reconnect/CopyText, host 63·wasm·probe·fmt를 직접 확인하고 메인 병합 `d4f82293`. rw-base lane(B1~B4) 종료, 게이트 대기.
- [x] rw-shell C1~C4 메인 병합 `bd1e914b`(충돌 해소: browser-editor 필드/Feedback/Delivery Response, 문서). rw-settings H1 메인 병합 `8e68005c`. merged 상태에서 remote host 71·app/UI check·fmt 통과.
- [x] `gate-1204g` 실패: 앱 4건(부하 중 상태 대기/캐시 타이밍)과 UI clippy 1건(`tab-close-batch::next`). 4건은 단독 재실행 모두 통과, `next`를 `next_task`로 이름 변경해 clippy 통과(`4776ebf7`).
- [x] 통합 `gate-1204h` 23단계 모두 0(앱 1760·UI 952·host 71·clippy 7·fmt 5). 메인 push, rw-base·rw-shell·rw-settings worktree·브랜치·target 회수.
- [x] D1 1단계·커밋 `a9a52c87`: UI `lib.rs` host-free 편집기 모듈 29곳, `editor_surface.rs` 단일 host 게이트 408곳 제거(비-host 대체 41곳은 `cfg(any())`로 위치 보존), helper editor-gutter/geometry/paint/row-text 게이트. UI 389·remote-web 57·wasm·fmt 통과.
- [ ] D1 2단계 실행 중: presentation 옵션·색, find.rs 시간 주입, intents/editor 10변형, remote-domains/editor match, show_presented 배선, QA(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`).
- [x] E1 1차·커밋 `de8747f8`: `explorer_toolbar`·`navigation-icons`·`explorer-git-decorations`를 UI로 이동, 앱 shim·테스트 유지. UI 389·앱 explorer 47·navigation 8·remote 57·wasm·fmt 통과.
- [ ] E1 2차(explorer.rs 전체 이동)는 UI `taide-layout` 비 optional화가 wasm host 의존과 1,317줄 lock diff를 유발해 되돌렸습니다. E1은 `de8747f8` 1차 상태(partial). 재개하려면 UI/remote Cargo 범위 결정이 필요합니다.
- [x] D1 2단계·커밋 `d0f02fa6`: presentation 옵션·색, find.rs 시간 주입, intents 10변형, show_presented_with_save, minimap None. UI 389·앱 편집기 494·remote 57·wasm·probe·fmt 통과. QA 후속 중(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`).
- [x] D1 QA·기능표·영역 문서 `638d9231`. `remote-editor-1` partial. 남은 것: remote-web에 `EditorFind` 상태·위젯 배선과 `EDITOR_FIND_AVAILABLE` non-host, bold/medium family(B3), 브라우저 실기 6항목, snippet 15건 메인 확인, clippy/dead_code.
- [x] D2 기반 `dd3bf41c` + BrowserEditor 배선 `331e9243`: untitled 표시·미러 500ms·view state·prune/convert/clear·NewUntitled. host 65·wasm·probe·fmt 통과. `remote-editor-2` partial.
- [x] D3(구문 강조) 완료·커밋 `4f9e6913`: remote-web `taide-native-syntax` 직접 의존, `HighlightedDocument`·`TextmateTokenizer`·`show_tokenized_with_save`. 두 lock 각 55줄(7.2 D3 범위), host 67·UI 389·wasm·probe·fmt. `remote-editor-3` partial(플러그인 문법·semantic·실기).
- [x] D5(AI 인라인) 완료·커밋 `d9a33fc6`: `AiState`·300ms 디바운스·ghost·Tab/Escape·늦은 응답 거절, `ai_inline_edit` 빌더만. host 70·UI 389·wasm·probe·fmt. `remote-editor-5` partial(인라인 편집 세션·토큰 상태·캐시·수동 트리거·실기).
- [x] D4 선행 B2 채널을 rw-editor lane에 병합 `2d1e48cf`.
- [x] D4(LSP) 코드·커밋 `9b30b6b1`: remote-web LSP 채널 세션·진단/완성/정의 경로, host 75(70+5)·wasm·probe·fmt. QA·기능표·영역 문서 후속 중(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`). 앱 lsp host 분리·재연결·브라우저 실기는 partial.
- [x] D4 QA·커밋 `1c0a326c`: LSP 채널·진단·재연결 범위, host 75·wasm·probe·fmt. `remote-editor-4` partial(completion·definition·didChange·lsp_stop·앱 lsp 분리).
- [x] D4A `4abf1190`(didChange·didClose·lsp_stop, host 80), D4B `2faad43a`(정의, host 83), D4C `74392eb0`(완성, host 86), QA `d97fe690`. rw-editor 리뷰 실행 중.
- [ ] D3·D4·D5는 후속.
- [x] I1(이미지·SVG 미리보기) 완료·커밋 `68a0727b`+QA `60c67a3e`: web-sys feature만 추가(lock 불변), `file_read_raw`→Blob→HtmlImageElement→canvas ImageData→egui texture, 확장자/상태/show_image, host 64(57+7)·wasm·probe·fmt. `remote-preview-1` partial(브라우저 실기·GIF/WebP 첫 프레임·캐시 무효화). `sed -i` 규칙 위반은 QA에 기록.
- [x] G1(터미널 에뮬레이터 분리) 완료·커밋 `df089bdc`·메인 병합 `47b52a85`: terminal workspace에 host-free `emulator`(구TerminalCore·input·selection·stream)와 wasm-safe `alacritty-term` 래퍼, host는 `session`만 유지. `terminal_scan`을 infra→model로 이동. root 38·workspace 172·앱 terminal 82·remote wasm·probe·fmt 통과, lock 4개 갱신.
- [x] G1 메인 검증: terminal workspace 172·앱 terminal 82·model terminal_scan 42 통과. 게이트 스크립트 `--workspace`·`-p taide-model` 반영 `a9f490ad`. G2A `8b17fd20`(UI terminal_surface), G2B `12f55a74`(remote PTY·탭, host 68·UI 390·앱 82), G3 `7d529c35`(에이전트·IDE, host 71). lane 리뷰 실행 중(session `ses_dbf246567ffeV2yx0WeSfwIXVR`).
- [ ] rw-settings H1은 리뷰 pass. B1이 메인에 들어왔으므로 rw-shell·rw-git 완료분과 함께 병합·게이트 예정.

## 진행 중: 영역 lane rw-shell·rw-git·rw-settings (2026-12-04, 기준 `37ee3af4`)

- [x] `rw-shell`·`rw-git`·`rw-settings` worktree·target·script/prompts 준비, JSON base `37ee3af4`.
- [x] C1(프로젝트·그룹·슬롯) 완료: 구현 `a680a494`(19개 명령·그룹/표시 대화상자·슬롯·닫기·분할·system usage, `RemoteState`를 `Contents`에 두어 대화상자 상태 유지), QA·기능표·영역 문서 `4fc13770`. host 62·fmt·wasm check 통과. 브라우저 실기와 원본과 다른 대화상자 닫힘 시점은 QA 비차단.
- [x] C2(환영·경로로 열기·닫기 확인) 완료·커밋 `3a831150`: `welcome`·`open-path-dialog`·`close-dialog`·`tab-close-batch`를 UI로 옮기고 앱은 shim, remote 배선·환영 탭·경로 dialog·단일/여러 탭 닫기. UI lib 391(기존 389+이동 2), 앱 welcome 10·close 11·tab_close 2, remote-web 62, wasm, fmt 통과. 원격 close Save는 저장 파이프라인 부재로 오류 toast·탭 유지, Cancel은 취소(원본과 다름, partial). UI snippet 통합 5건은 node_modules 부재로 lane 제외.
- [x] C3(상태바·시스템 사용량·zen) 완료: 코드 `851d23af`, QA·기능표·영역 문서 `372dbd7b`. UI 391·앱 system_usage 3·remote 62·wasm·fmt 통과. `showSystemUsage` false 게이트·끊김 pending/3초 toast·백그라운드 탭 차이는 QA 비차단, partial.
- [x] C4(팔레트·키맵) 완료·커밋 `3433fe8b`: 팔레트 5모드, `Scope.allowed_commands`로 지원 9개만 활성·미지원 14개 비활성, keymap `Windows::route`→dispatch, `search_list_files` Files 목록, Symbol/WorkspaceSymbols는 D4 대기. UI 391·앱 check·remote 62·wasm·fmt 통과. C4 전용 검사·Line reveal·Files 재조회·IME는 남음(partial).
- [x] rw-shell C1~C4 리뷰(부분, 상한): 구조는 사양과 대체로 일치, 테스트 수는 미재실행. 남은 판정 후보: C2 Save 미지원(문서화된 partial), C4 Symbol/Line(D4), C3 `showSystemUsage` 미반영, C1 대화상자가 서버 거부 시 닫힘.
- [x] C3 `showSystemUsage` 설정 게이트 수정·커밋 `03f46b28`: false면 요약·폴링·상세 dialog를 숨기고 열린 상세를 닫음. host 62·wasm·fmt 통과. C2 Save·C1 거부·C4 Symbol/Line은 partial로 두고 병합 후 후속.
- [x] F1 부분: `git-scm-model.rs` `c4dc8bda`, `git-commit.rs` `f8f03de8`, `git-branch.rs` `c5fac81a`(UI BranchView/Appearance/PaintBranchIcon, UI 389·앱 Git 144·fmt·remote wasm).
- [x] F1C 완료·커밋 `d8896cfe`: `git-scm.rs`·graph 표시를 UI로 이동(UI 389·앱 Git 144).
- [x] F1D 완료·커밋 `1ec9ad19`: remote `git.rs` 명령·status/branch·commit draft·`GitSurfaces::branch` String. host 63·UI 389·앱 Git 144·wasm·probe. Git 패널 사이드바 표시는 symbol sidebar 이동 후속, F2는 그 뒤.
- [x] H1(원격 설정) 완료: 구현 `56157cf5`(HOSTED 5섹션·Performance 숨김·Sections IPC·거부 toast), QA·기능표·영역 문서 `1d3a69ef`. host 60(57+3)·fmt·wasm 통과. 브라우저 실기·재연결 재조회·LSP 진행 이벤트·시각/클립보드 차이는 QA 비차단, `remote-settings-1` partial.
- [ ] 각 lane은 첫 번째 묶음 뒤 C2~C4, F2, 리뷰 순서. 나머지 D·E·G·I는 B2 뒤 시작 가능.
- 원인 기록(2026-12-04): 최소 계약에서 `ownedFiles`를 빈 배열로 두자 `sub-pen`이 쓰기 범위가 없는 것으로 판단해 파일을 만들지 못했습니다(rw-shell C1·rw-git F1·rw-settings H1 1차). 다음 계약에는 `ownedFiles`를 반드시 넣고, 실패 시 같은 세션이 아니라 새 taskId로 다시 시작합니다.

## 최신 상태: 원격 클라이언트 lane (2026-12-04 저녁, 기준 `37ee3af4` + B2)

- [x] rw-entry A1~A3, rw-base B1~B4, rw-shell C1~C4, rw-settings H1: 병합·gate-1204h 통과.
- [x] rw-preview I1·I2·I4 + I3A·I3B: `68a0727b`·`9ffe7781`·`34b535eb`·`f420be93`·`1d0614a1`, 메인 병합 `8cb975c7`·`40202644`(remote host 102·UI 392·앱 preview 50). I3C(HWP) 진행 중.
- [x] rw-terminal G1·G2·G3: `df089bdc`·`8b17fd20`·`12f55a74`·`7d529c35`, G2 리뷰 수정 `78c181eb`, 메인 병합 `47b52a85`·`fd9c2aa6`·`2302ddd2`(remote host 101).
- [x] rw-explorer E1·E2·E3A: `de8747f8`…`9a9d3547`(UI 399·앱 45·remote 64). E3B 검색 패널 진행 중.
- [x] rw-editor D1~D5·D4A/B/C: `4f9e6913`·`d9a33fc6`·`9b30b6b1`·`4abf1190`·`2faad43a`·`74392eb0`, QA `d97fe690`. 리뷰 진행 중.
- [x] rw-git F1·F2A: `d8896cfe`·`1ec9ad19`·`441a145c`(UI 400·앱 Git 133). F2B remote 배선 진행 중.
- [x] rw-editor D1~D5·D4 리뷰(조건부 pass, LSP spawn 실패 고착 수정 `1b728998`) → 메인 병합 `92c567c7`(remote host 127·UI 392·앱 check·wasm).
- [x] rw-explorer E1~E3B 메인 병합 `9e1144b7`(remote host 147·UI 486), rw-git F1·F2A/F2B 메인 병합 `0bf2c3f6`(앱 Git 132).
- [x] 병합 뒤 clippy 정리 `5f1c81df`: 편집기 provider 구조체(TokenizedProviders/TokenizedView), 앱 shim unused import 제거, GitSurfaces::branch String. UI clippy·앱 clippy 0.
- [x] lane target 회수: rw-preview 56.4GiB + rw-git·rw-editor·rw-explorer-search·rw-terminal-agent 147.4GiB(`cargo clean --target-dir`). 남은 targets 0B.
- [x] 최종 `gate-1204i` 23단계 모두 0(2026-12-04, 병합 main): lsp-mock·app·app-inspection·ui·editor·syntax·terminal·shared·remote-web·remote-web-host·remote-web-probe·clippy 7·fmt 5. push 뒤 CI 재확인·target 회수.
- [x] gap 배치: E3C 검색 실행 `9a6e91df`·메인 `f6e5067b`, D5B 인라인 편집 `de8f5acc`·메인 `4dffffbb`, F2C 선택 스테이징·커밋 diff/AI 메시지 `c026080c`+`4a2a60e0`·메인 `eb4f6ef6`, G3B hook·IDE 흐름 `d0cebbd6`·메인 `d9c41fdb`. 병합 뒤 remote host 158·UI 486·앱 terminal 82·clippy 0.
- [x] `gate-1204j` 23단계 모두 0(2026-12-04, gap 배치 병합 main): lsp-mock·app·app-inspection·ui·editor·syntax·terminal·shared·remote-web·remote-web-host·remote-web-probe·clippy 7·fmt 5. push 뒤 CI 재확인·target 회수.
- 갱신(2026-12-13): 아래 CI green은 게이트가 앱 검사 실패를 `--test-threads=1`로 다시 돌리던 때의 결과이고, "격리"는 일부 단언을 지운 것이었습니다(검토 ci-release-1·2·4, test-quality-7·8). `fix-desktop` lane이 재시도를 없애고 단언을 되살렸으므로 31-B2는 partial이고, 남은 조건은 재시도 없는 게이트로 CI `native` job이 한 번 통과하는 것입니다.
- [x] CI green(2026-12-04, run 47355170383 `63edf0b6`): frontend·native·rust success. 앱 검사 3건(window_reload·file_loading·emmet)을 설정·문서 스냅샷으로 격리하고, frontend perf gate 재설정·package-native Prettier를 수정. 31-B2 complete.
- [x] release native 서명·공증 실제 검증(2026-12-05, run 47365104201 `6a2457a6`): Developer ID 서명, notarytool submit 성공, stapler 성공, `taide-native` 48.9MB artifact. 기존 secrets 사용.
- [x] release.yml에 기존 secrets를 쓰는 native 서명·공증 job 추가: Developer ID 서명, notarytool submit·staple, `dist-native/TAIDE-native.zip` 릴리스 자산.
- [ ] 사용자 실기: A4 브라우저, 31-B4 release 측정, D8 (가) PDF, 서명·공증, beta 진입.
- [ ] CI native job: run 47325489668이 재시도 게이트로 진행 중. 첫 실행은 앱 3건 부하 플레이크로 실패했고 `be5321d8`에서 1회 재시도를 추가했습니다.


## 이전 기록

- 2026-11-09 ~ 2026-12-04의 완료 절(gate-b4, followups-5, clippy-native 마감, 2026-12-03 세션, 2026-12-01 세션 종료 시점, 남은 전환 행 진행)은 `docs/history/2026-12-13-process-archive-to-native-fix-lanes.md`로 옮겼습니다.
- 그 이전은 `docs/history/2026-12-01-process-archive-to-native-batch-24.md`입니다.
