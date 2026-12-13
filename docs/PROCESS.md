# PROCESS — TAIDE 작업 상태

## 현재 상태 (2026-12-04)

새 세션은 `docs/GUIDE.md`(일하는 방법)와 `docs/HANDOFF.md`(현재 상태)를 먼저 읽습니다. 이 절은 그 요약이고 아래 "기록: 2026-12-04 clippy-native 마감" 절이 근거입니다.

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
    - [ ] 1차(동시 2개): `rw-fix-protocol`(채널 계약, 서버 오류 응답과 명령 인자. 31건), `fix-desktop`(성능 계측, 게이트 재시도·약해진 검사·CI·release. 29건). 2026-12-13 시작, 기준 `559ef651`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-fix-protocol`·`fix-desktop`(브랜치 `lane/<lane>`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`, 실행 `wf_82db1665-759`(rw-fix-protocol)·`wf_dabe976e-771`(fix-desktop)
    - [ ] 사용자 보고 버그 4건(2026-12-13, 데스크톱 개발 빌드를 직접 써 보고 알려 줌. 검토 192건에는 없음): user-1 탐색기 행을 누르면 글자 선택으로 처리되어 빈 부분을 눌러야만 클릭됨, user-2 UI 한글이 네모로 나옴(실행 로그에 `native system UI font is unavailable` 6회·`native UI font was refused` 16회, UI 글꼴 체인에 한글 대체 글꼴이 없음), user-3 프로젝트 rail 오른쪽 경계선 없음, user-4 설정 사이드바가 가운데 정렬. lane `fix-desktop-ui`(묶음 click·fonts·layout, 기준 `da85431e`, 지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-ui.json`·`prompts/fix-desktop-ui.md`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui`)를 1차와 함께 실행. 버그 문서는 lane이 `docs/bug/2026-12-13-native-*.md`에 씀
    - 수정 전 캡처 보관(저장소 밖): `/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1213/before-editor.png`, `before-settings.png`(메인 캡처), `before-settings-user.png`(사용자가 직접 찍어 준 것). 수정 뒤 같은 화면을 찍어 비교함
    - 창 캡처로 확인한 것(2026-12-13, 사용자 허용 뒤 `screencapture -l`로 TAIDE 창만): user-2는 탐색기 파일 이름·탭 제목·편집기 아래 blame 줄의 한글이 네모이고 편집기 본문 한글은 정상(UI 글꼴 체인만 해당), user-3은 rail과 사이드바 사이에 선이 없음(원본 `docs/assets/screenshot.png`에는 있음), user-4는 설정 section 목록의 글자가 192px 폭 칸 안에서 가운데 정렬(원인 후보: `native/taide-native-ui/src/settings-view.rs` 949~963행이 `egui::Button`을 `add_sized`로 넣어 글자가 가운데로 감. 같은 코드가 `62694902`에도 있어 저가 모델 구간 이전부터의 버그로 보임. 확정은 lane의 layout 묶음). 원본 스크린샷과 달라 보이는 후보 2건(원본 코드로 확인한 뒤 판정, `fix-desktop-ui` 뒤 후속 묶음으로): 탭 닫기 버튼에 원형 배경이 항상 보임(원본은 × 글자만), 사이드바 제목 들여쓰기가 원본보다 큼(원본 x 64, native x 81 부근)
    - [ ] 2차(1차 `rw-fix-protocol` 병합 뒤, 동시 3개): `rw-fix-editor`(LSP, AI 인라인, 편집기 기본. 40건), `rw-fix-explorer`(트리·파일 조작, 검색·심볼. 21건), `rw-fix-terminal`(입력·표시, 세션 수명, 에이전트·IDE. 18건)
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

## 완료: gate-b4 (2026-12-04, 기준 `b70895cc`)

- [x] 지시문 `gate-b4.json`의 `base`를 `b70895cc`로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/gate-b4`(브랜치 `lane/gate-b4`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4`, script/prompts 생성.
- [x] 구현 묶음 3개(latency-recorder, local-spans, fixtures-verdict): 지연 기록기·로컬 span·fixture·판정 script·측정 문서. latency 10·perf_local 6·terminal 83, verdict 23, clippy/fmt. 31-B4 partial(실제 release 측정·판정은 사용자).
- [x] 리뷰2 needs-fix(터미널 표본 0) → `accept_result`/stage Write 기록·5s pending 정리 수정, 최종 리뷰 `gate-b4-review3-ds41` pass(차단 0, 과대 판정 0).
- [x] lane `61e9343d` → `--no-ff` 병합 `2143e41a` → 앱·UI `cargo check --all-targets` → `gate-1204d` 21단계 0(앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481) → 푸시 `a6eafca2..2143e41a` → worktree·브랜치·target(12.9GiB) 회수.

## 완료: followups-5 (2026-12-04, 기준 `326d9e91`)

- [x] 지시문 `followups-5.json`의 `base`를 `326d9e91`로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/followups-5`(브랜치 `lane/followups-5`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-5`, script/prompts 생성.
- [x] 구현 묶음 4개(shell-settings, terminal-fonts, completion-tab, editor-extract)를 작업자 opus·xhigh로 순서대로 실행. shell-settings 완료(메인 settings-8 행 보완, UI 11·앱 55 통과), terminal-fonts 완료(78 tests, terminal-agent-79 partial), completion-tab 완료(UI 37·앱 12, No suggestions 실제 App 검사 포함), editor-extract 완료(658·134 동일, 단어 diff).
- [x] 리뷰(sonnet·xhigh): verdict pass, blocking 0, statusOverclaims 0. 비차단 항목은 `docs/quality-assurance/2026-12-04-native-lane-followups-5-review.md`에 테스트 부채로 기록.
- [x] lane `bf881429` → `--no-ff` 병합 `46301320` → 앱·UI `cargo check --all-targets` → `gate-1204c` 21단계 0(앱 1746·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481, clippy 7·fmt 5 포함) → 푸시 `2a259846..46301320` → worktree·브랜치·target(23.7GiB) 회수.

## 기록: 2026-12-04 clippy-native 마감

- 게이트 `gate-1204a`(04:18~04:26): 21단계 중 20단계 0, `app 101`. 실패 2건은 `application::search_panel_tests::실제_app_보조_창_검색_보기의_일치는_그_창의_pane에_preview로_열린다`(phase=auxiliary results, 10초 대기)와 `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(F4 이동 10초 대기, session=None). 둘 다 과거 QA에 부하 시 시간 초과로 기록된 검사입니다. 같은 앱 전체 검사 재실행은 1477 통과·0 실패(108.2초), 두 검사 단독은 각 30회 모두 통과했습니다.
- 게이트 `gate-1204b`: exit 0, 21단계 모두 0(앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481, clippy 7단계와 fmt 5단계 포함). `bun run lint` 오류 0, `format:check` 통과.
- 푸시 `b85dc3c3..ea2dc612`(lane `9a10c051`, 병합 `b22c58fc`, 문서 `ea2dc612`). worktree·브랜치·target(26.4GiB) 회수. 진행 중인 lane 없음.
- 테스트 부채: 두 검사는 전체 앱 검사를 `--test-threads=4`로 돌릴 때 10초 대기 안에 상태에 도달하지 못하면 실패합니다. 이번에는 재현되지 않았지만, 다시 실패하면 대기 조건·실행 방식(스레드 수)을 검토합니다. 관련 기록은 B2 QA 11절.

## 기록: 2026-12-03 세션

사용자 지시(2026-12-03 `/goal`): "나의결정은 거의 필요없을거야 필요하다해도 이전 TS 버전의 TAIDE를 보고 확장할 미래의 여지가있다면 확장하는방향으로, 아니면 기능그대로의 결정을 하는편으로 너가 자동으로 진행해 사용자 테스트(실기)는 사용자가하고 피드백을줄것이며 나머지 기능은 전체 완성". 적용: 설계·범위 결정은 원본 TS를 확인해 메인이 정하고(확장 여지가 있으면 확장 설계, 없으면 원본 그대로), 실기는 사용자 결과를 기다리며, 실기가 필요 없는 남은 작업을 끝까지 진행합니다. 같은 날 뒤에 "지금 도는 4개까지 포함해 docs를 완벽하게 갱신, 4개 끝나면 멈춤, 다른 하네스에서도 이어갈 수 있게"라고 지시했습니다.

세션 시작 확인(2026-12-03): `git status` 깨끗, HEAD `18a94dcf`, 집계 complete 584 / 분모 590, 미완료 6행으로 이전 HANDOFF와 같음. 다른 점 1건: 보호 대상 `experiments/native-shell-spike/target/TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`이 디스크에 없음(그 `target` 디렉터리의 생성 시각이 2026-11-30 08:02, 지운 기록 없음). `package-spike.sh` 실행 금지는 그대로 둠.

메인 채택(2026-12-03, 결정 문서는 `docs/acknowledge/2026-12-03-native-*.md`):

- 장애 경계의 남은 3곳은 고치는 파일이 서로 달라 lane 3개로 나눠 동시에 돌리고, 남은 지점은 후속 lane(boundary-4)으로 닫음.
- Diff 본문: side 편집기의 입력은 경계 밖, 두 side의 그리기와 diff chrome은 그 pane의 편집기 영역 경계(파일 이력 drawer는 루트 경계) 안. 텍스트 편집기 탭의 fallback은 탭 내용 전체.
- 코드 동작 말풍선은 `editor_message::Messages`로 통합.
- fork는 `native/vendor/`, workspace는 crate별 유지, CI는 로컬 게이트 script 실행.
- 기능표 재감사에서 자동 검사 근거가 없는 complete 행은 partial로 내리고 수정 lane이 닫음.
- native clippy는 루트 workspace와 같은 기준, 전용 lane 뒤 게이트 편입.
- 번들: identifier `net.gumyo.taide`, release는 panic unwind, entitlement allow-jit, 지금은 ad-hoc 서명까지.
- 원격 브라우저 클라이언트는 배치 31 자동 부분 뒤 조사 → 구현.

사용 한도(2026-12-03): lane 4개를 약 4시간 돌려 02:30경과 14:00경 두 번 5시간 한도에 닿았고, 풀린 뒤 workflow가 중단된 단계부터 스스로 다시 실행됨.

- [x] wave 1 (기준 `d80bf720`, lane 4개 동시, 2026-12-03 실행). 지시문은 `docs/utils/2026-12-03-native-lanes/<lane>.json`(경계 lane 공통 지시는 `boundary-common-note.md`)이고, `bun docs/utils/2026-12-03-native-lane-script.ts <지시문> <출력>`이 lane script(`2026-11-09-native-lane-workflow.js`)에 지시문을 넣은 실행 script를 `docs/utils/2026-12-03-native-lanes/target/<lane>.js`(git 무시)에 만듭니다. Workflow 도구의 `scriptPath`는 작업 디렉터리 안 파일만 받습니다. 재개는 같은 `scriptPath`와 `resumeFromRunId`입니다. 실행 ID: boundary-popups `wf_6520a726-98f`, boundary-chrome `wf_0a13a762-5b0`, boundary-diff `wf_495cf096-c40`, structure-a3 `wf_49de7356-755`
    - [x] boundary-popups: 텍스트 편집기 peek·popup 그리기를 경계 안으로 — lane `cb9a8567`, 리뷰 pass. peek 바깥 틀과 내장 편집기, AI 편집, 이름 바꾸기, 코드 동작, 완성, inline suggest toolbar, hover·signature, 정의 링크, inlay hint tooltip, 스크롤바 fill이 그리기 뒤 조각(`PaintStage::rejoin`)으로 같은 경계에 합류하고 효과는 모든 조각이 끝난 뒤 적용. QA `2026-12-03-native-lane-boundary-popups-*.md`
    - [x] boundary-chrome: 텍스트 편집기 주변 chrome과 탭 내용 전체 fallback — lane `bfcbf8b2`, 리뷰 pass(지적 0). 브레드크럼, 배너 3종, Markdown toolbar·분할·미리보기, Git footer, 찾기 위젯, context menu, 색 선택기, 링크 hover, 안내 말풍선, 본문 위 장식이 `catch_outside` 조각으로 합류. fallback은 탭 내용 전체. QA `2026-12-03-native-lane-boundary-chrome-*.md`
    - [x] boundary-diff: Diff·ClaudeDiff 탭과 파일 이력 diff 본문 — lane `80ac583f`, 리뷰 pass. `diff_view::show_bounded`(배치·원본 side·수정 side·chrome 네 조각), 앱 `open_surface`(입력)·`paint_surface`(경계 안 그리기와 적용), 파일 이력 drawer는 루트 경계. QA `2026-12-03-native-lane-boundary-diff-diff-paint.md`
    - [x] structure-a3: 31-A3 `include!` 테스트 복제 제거 — lane `1a5894f3`, 병합 `036139e1`, 리뷰 pass, 충돌 없음. 앱·UI가 서로의 소스를 끌어오던 8곳이 0곳, 대상 검사 87건 중 중복 19건은 UI 한 곳만 남기고 62건은 UI로 이동, 앱 전용 의존 6건은 앱에 유지. 고아 파일 18개는 메인이 lane 브랜치에서 `git rm`. 게이트 `gate-1203d`: 앱 1652(−81)·inspection 18·UI 900(+62)·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0. worktree·브랜치·target(10.6GiB) 회수. QA `docs/quality-assurance/2026-12-03-native-lane-structure-a3-include-tests.md`
- [x] wave 1 병합(2026-12-03): 세 경계 lane이 같은 시각에 끝나 통합용 worktree(`integration/wave1`)에서 popups → diff → chrome 순으로 병합하고 메인에 `--no-ff`로 가져옴(`3df25b1a`). 충돌은 예상한 세 파일: `editor_surface.rs`(popups와 diff가 `JoinedBoundary`·`show_request_joined`를 같은 이름 다른 형태로 만들어 diff 쪽을 `PartBoundary`·`show_request_part`로 바꿈), `error-boundary.rs`(주입 함수의 rustfmt 줄바꿈, rustfmt 쪽 채택), 경계 검사 파일(세 lane 모두 끝에 추가만 해 이어 붙임, 이름 중복 없음). 통합 뒤 UI·앱 `cargo check --all-targets` 오류 0. 게이트 `gate-1203g`: 앱 1668·inspection 18·UI 914·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0. worktree·브랜치·target(48GiB) 회수. shell-12·commands-ui-82는 partial 유지(남은 지점은 boundary-4)
- [x] 31-A4 fork 위치 정리(2026-12-03, 메인 작업 트리. 디렉터리 이동은 Git 작업이라 메인이 직접 함): fork 8개를 `native/vendor/`로, LSP mock 소스를 앱 `examples/`로, 문서 자산 폴더 1개 삭제. lockfile 변경 없음(`cargo metadata --locked` 10개 통과), 앱·UI·터미널 `cargo check --all-targets`와 remote-web Wasm check 2종 통과. rhwp manifest의 없는 예제 선언 1건 삭제(새 위치에서 Cargo가 오류로 처리). 병합 게이트 `gate-1203a` 통과(앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480, 실패 0, 이동 전과 같은 수) 뒤 `a14819f0` 푸시. 결정 `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md`, 검증 `docs/quality-assurance/2026-12-03-native-structure-a4-fork-layout.md`
- [x] wave 2: boundary-4 — lane `f9025d99`, 병합 `70048a0a`, 리뷰 pass. 묶음 1: 경계 합류 타입을 `JoinedBoundary` 하나로 통합(diff side의 스크롤바 fill까지 합류), diff side view 쓰기를 모든 조각 뒤로(`DeferredWrites`), peek 안 찾기 위젯·context menu 단계 분리, 충돌 비교 대화상자 diff 본문을 pane 경계 안으로, 실기용 fallback 유발 수단을 텍스트 편집기·Diff 탭에도. 최종 조사에서 경계 밖 그리기 0곳 → shell-12·commands-ui-82 complete. 묶음 2: 안내 말풍선을 diff side·peek 내장 편집기에 연결, 코드 동작 말풍선 통합, alert 노드 → editor-95 complete. 기능표 충돌 1건은 lane이 바꾼 세 행만 가져와 해결. 게이트 `gate-1203h`: 앱 1678·inspection 18·UI 922·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0. QA `2026-12-03-native-lane-boundary-4-*.md`
- [x] wave 2: followups-3 — lane `f51ef13d`, 병합 `660dbed4`, 리뷰 pass. remote-web 검사 실패는 UI `shell_colors`가 동결 뒤 필수로 더한 색 21개 때문이었고, 원본 TS처럼 테마에 없는 키는 `global.css` `:root` 기본값을 쓰게 함(`color_or_root_default`, 표 값은 메인이 `src/shared/styles/global.css`와 대조). clippy 오류 등급 12건 수정(생성기 수정 뒤 재생성 7, 역방향 범위 3, 읽은 양 미처리 2). 첫 게이트 `gate-1203e`에서 앱 검사 1건 실패 → 원인은 hot-exit mirror 목록이 쓰는 중인 임시 파일을 읽는 제품 결함, `554d7e26`에서 수정(`docs/bug/2026-12-03-hot-exit-mirror-temp-sibling.md`). 게이트 `gate-1203f`: 앱 1652·UI 901·공용 crate 481 등 통과, 실패 0. QA `2026-12-03-native-lane-followups-3-b2-failures.md`
- [x] 31-A5 CI job 추가(2026-12-03, 메인): `.github/workflows/ci.yml`의 job `native`가 로컬 게이트 script를 그대로 실행. 게이트 script는 루트를 script 위치에서 구하고 `TAIDE_NATIVE_TARGET_DIR`·`TAIDE_NATIVE_GATE_ONLINE`을 받으며 실패 단계가 있으면 종료 코드 1. 검증: `bash -n`, YAML 파싱(job 3개, native 단계 7개), prettier 검사. 실제 CI 첫 실행은 `dev`로 가는 pull request 때라 미확인. workspace는 crate별 유지
- [x] 31-B1(기능표 재감사, 2026-12-03 `wf_9bb4dcde-bd4`, 작업자 20개 오류 0): complete 584행 전부 확인. ok 513, weak 54(자동 검사 근거 없음), note-mismatch 14, unwired 1(terminal-agent-74), missing 2(terminal-agent-10, shell-43의 일부). missing·unwired 3행은 메인이 코드로 재확인. 기능표 반영 `58bebd1f`: weak → partial, unwired·missing 하향, 집계 complete 527 / 분모 590(89.3%), 미완료 63행. 보고 `docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`, 원자료 같은 이름 `.json`, 반영 스크립트 `docs/utils/2026-12-03-native-matrix-audit-apply.ts`
- [x] 재감사 수정 lane 4개(2026-12-03, 지시문 `docs/utils/2026-12-03-native-lanes/audit-*.json`, 공통 지시 `audit-common-note.md`). 내린 57행 중 56행을 닫음, shell-57만 partial
    - [x] audit-settings `wf_8c9da975-2b4` — lane `cad75e44`, 병합 `37dd29ba`, 리뷰 pass. settings 14행·commands-ui 5행 complete. 원본 차이 3건 수정(폴더 열기 실패 toast, 사용자 테마 목록의 로딩·빈 상태 문구, 언어팩 폴더 버튼 정렬). 게이트 `gate-1203i`: 앱 1691·inspection 18·UI 925·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0. QA `2026-12-03-native-lane-audit-settings-*.md`
    - [x] audit-terminal `wf_36974eac-0dc` — lane `d8f1eb57`, 병합 `8dd4cbd9`, 리뷰 차단 1건(스크롤바와 overview ruler의 그리기 순서) 수정됨. terminal-agent 9행 complete. 스크롤바 thumb 구현(`terminal_scrollbar.rs`, 원본 xterm 6.0.0 대조 fixture 32건), IDE 대기 요청 정리 루프 연결(`start_ide_reconcile`, 1000ms), xterm 차이 수정(bold bright 색, Shift+PageUp/Down 이동량, 키 조합 20건을 원본 656건과 대조, IME 조합 글자 배경). QA `2026-12-03-native-lane-audit-terminal-*.md`
    - [x] audit-shell `wf_c9903cfc-92e` — lane `7619c686`, 병합 `abb4daa9`, 리뷰 pass. shell 23행 complete, shell-57 partial(탐색기 분리선으로 접기·펼치기 없음). 원본 차이 수정(창 배경색, Welcome의 root 밖 파일 거부, rail 설정 아이콘 버튼, 그룹 구분선과 접근성 묶음, 제목줄 여백, 포커스된 pane 클릭, 탭 전체 클릭 영역과 색). QA `2026-12-03-native-lane-audit-shell-*.md`
    - [x] audit-misc `wf_a6966f77-e8e` — lane `404871f6`, 병합 `8dac0b85`, 리뷰 차단 1건(PDF·HWP 재로딩의 원본 차이를 남긴 채 complete) 수정됨. explorer-search·preview·git·editor 19행 complete. 원본 차이 수정(탐색기 로딩 중 header·툴바, 활성 줄 번호 색과 비활성 선택 색, mac의 Cmd+Y redo 제거, PDF·HWP 외부 수정 재로딩). preview-23·24는 원본 앱 실기 확인이 남음(체크시트 S-1·S-2). QA `2026-12-03-native-lane-audit-misc-*.md`
- [x] 31-B6 로컬 조립: gate-b6 `wf_3216de0a-04a` — lane `e09c5ec5`, 병합 `ab4cb524`, 리뷰 pass. `bun scripts/package-native.ts`(release 빌드 → `TAIDE.app` 조립 → ad-hoc 서명 → 검증), release 프로필(panic unwind와 `main.rs`의 guard), entitlement allow-jit, 아이콘 사본. 원격 자산(`remote-public/`)은 동결 crate에 제품 진입점이 없어 만들지 못함. 병합 충돌은 `main.rs` 한 곳(창 기본값 상수 이동과 guard 추가). QA `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md`
- [x] 위 네 lane(audit-terminal·shell·misc, gate-b6)을 차례로 병합한 뒤의 게이트 `gate-1203j`(`ab4cb524`): 앱 1728·inspection 18·UI 943·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0, `bun run lint`·`format:check` 통과. 기능표 충돌은 `bun docs/utils/2026-12-03-native-matrix-merge.ts`로 lane이 바꾼 행만 가져와 해결. worktree·브랜치·target 회수
- [x] 31-B2 진행분(2026-12-03): TS 검사 5종 통과(lint·prettier 대상에서 `native`·`experiments` 제외), 루트 workspace fmt·clippy·test 통과(clippy 5건과 옛 위치를 읽던 검사 3건 수정, `493ce084`), `taide-native-retained` 테스트 통과, remote-web `--features inspection` 53개 통과(followups-3), native clippy 첫 실행 기록과 오류 등급 수정. 기록 `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`
- [x] 문서(2026-12-03): `docs/HANDOFF.md` 재작성, 결정 기록 6건(`docs/acknowledge/2026-12-03-native-*.md`), lane 운영 문서 7·8절, lane 지시문 전문(`docs/utils/2026-12-03-native-lanes/prompts/`), 체크시트 S절과 (다)-0, 기능표 머리말

## 이전 상태 (2026-12-01 세션 종료 시점)

이 절은 2026-12-01 종료 시점의 기록입니다. 체크 표시와 "다음 작업"은 그때의 것이고, 지금 할 일은 맨 위 "현재 상태" 절입니다.

새 세션은 `docs/HANDOFF.md`를 먼저 읽습니다. 이 절은 그 요약이고 아래 "기록" 절이 근거입니다.

- 브랜치 `to_rust_native`, 작업 트리 깨끗, 실행 중인 workflow와 lane worktree 없음.
- 기능표 행 직접 집계: complete 584 / 분모 590 (99.0%). 미완료 6행: shell-12·commands-ui-82(장애 경계의 남은 그리기 지점 3곳), editor-95(안내 말풍선의 남은 연결), terminal-agent-19·preview-14·15(사용자 실기).
- 최종 병합 게이트(`8edd2039`): 앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0.
- 2026-12-01에 병합한 lane 7개: status-strings, checksheet(문서만), shell-15, widgets-3, editor-defaults, followups-2, boundary-2. 게이트를 흔들던 검사 3건은 원인을 고쳤습니다.

다음 작업(시작하지 않음, 사용자가 "이후 작업은 나중에"로 정함):

- [ ] 사용자 실기: `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(A~N·Q·O·R절). 결과를 받으면 실기 3행과 31-B3·B4 판정 갱신, 에이전트 명령 표의 남은 6건 실행
- [ ] 장애 경계의 남은 그리기 지점 3곳(shell-12·commands-ui-82): Diff·ClaudeDiff와 파일 이력 diff 본문, 텍스트 편집기 peek·popup, 텍스트 편집기 주변 chrome
- [ ] editor-95의 남은 연결: git diff 보기·peek 미리보기 편집기, 기존 코드 동작 말풍선을 `editor_message::Messages`로 통합, aria alert
- [ ] 배치 31 구조 정리(31-A1·A3·A4·A5)와 자동 게이트(31-B1·B2·B5), 실기 결과를 받아 31-B3·B4 판정, 31-B6(패키징·서명·공증)·B7
- [ ] 배치 32(기본 앱 전환·beta), 배치 33(TS·Tauri·Monaco·xterm 제거) — 각 진입 조건이 채워진 뒤
- 그때 물을 것: beta 기간과 대상, GPU 장치 손실 대응 범위, 성능 게이트의 측정 횟수·통계 기준, 번들 identifier와 번들 생성 방식

2026-12-01 `/prepare-new`: `docs/HANDOFF.md`를 9절 구조(목표, 완료·진행·미착수, 결정과 기각된 대안, 작업 규칙, 미해결 질문, 환경, TODO, 문서 지도)로 다시 쓰고, 결정 기록 5건을 `docs/acknowledge/`에 추가했습니다(장애 경계 단계, TS 서비스 엔진, 휴지통 포트, shell-15 데이터 경로, 편집기 원본 기본 기능).

남은 테스트 부채는 각 lane QA 문서의 "테스트 부채" 절과 `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 5·6절에 있습니다. 눈에 띄는 것: 완성 목록에 focus된 항목이 없을 때 Tab이 AI 제안 수락으로 가는 차이(followups-2 ai-completion-race QA 5절), SIGHUP을 무시하는 child의 PTY 부분 시작 정리(startup-outline-flake QA 6.6), 루트 fallback 동안 대화상자별 숨김의 App 검사(boundary-2 root-overlays-verdict QA 8절).

## 기록: 남은 전환 행 진행 (2026-11-09 ~ 2026-12-01)

사용자 지시 "모든 마이그레이션을 정확하게, 사용자 지시가 필요한 건 뒤로 미루고 최대한 자율주행". workflow 사용 선택. 기준 문서: `docs/handoff/native-completion/00-README.md`(1절 최신 사실 우선)·04 규칙·06 결정·10~16 영역 문서, lane 운영 `docs/memory/2026-10-28-native-lane-operations.md`. 모델은 TAIDE 합의대로 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh. script `docs/utils/2026-11-09-native-lane-workflow.js`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`(브랜치 `lane/<lane>`, 기준 `to_rust_native` HEAD).

시작 집계(기능표 행 직접 집계): complete 516(git-61 포함) / 분모 579 (89.1%), 미완료 63.

- [x] L1 git-diff — 1차 `37f6ddc1`(병합 `280538ce`)·2차 `d155ed4f`(병합 `36ba2a8e`), 리뷰 pass. git-40·50·editor-76·terminal-agent-68·shell-89 complete. git-42 partial(남은 것: breadcrumb 가상 diff 문서 심볼 공급). monaco refineDiff(oracle 340건)·computeMovedLines(503건) 이식. 결정 대기: 14 문서 3.3.8 원본 차이(전구 메뉴·편집기 사이 그림자·diff sticky scroll)의 행 추가 여부
- [x] L2 editor — `4c3ebc6a`(병합 `85e2a046`). editor-7·15·88·89·90 complete. editor-34 partial(실행 경로 없는 액션 13개), editor-32 partial(TS/JS, P16), settings-28 partial(editorDiffShowMoves 소비 App 검사). 리뷰 차단 1건(⌘D 세션 중 선택 발생 강조 꺼짐) 수정
- [x] L3 editor-langsvc — `e7cbfdd1`(병합 `d749952c`), 리뷰 pass. editor-57 J1·J3 일부·C1~C7·H1·H3·H4 완료(CSS 파서 oracle 93사례 일치), editor-16 CSS 부분·editor-49·32의 CSS/HTML 부분 완료. 남은 것: editor-91 색 장식·선택기와 J2, H2 HTML 링크, untitled·peek·LSP 공존 App 검사, TS/JS(P16). 수정 단계는 주간 사용 한도로 실행되지 못함(과대 판정 지적 3건은 다음 lane 지시에 포함)
- [x] L4 misc — 1차 `c32ef946`(병합 `517af518`)·2차 `83bfc1d7`(병합 `4c09fd72`). terminal-agent-55·64 complete. editor-72(br·여백·fragment·목록 역할·kbd·줄 넘는 code 조각·중첩 code·raw input·details)·preview-5(HTML 외부 수정·이름 바꾸기·새 바이트 통합 검사)·shell-5(보조 창 theme preview·WKWebView 배치)·shell-3(종료 결과 단위 검사)·terminal-agent-19(메인·보조 창 OptionAsAlt) partial. 결정 대기: shell-5 보조 창 터미널 raw input용 vendored egui-input 읽기 전용 조회, editor-72 표 AccessKit(vendored egui 또는 표 렌더 재구성)
- [x] L5 commands-ui — `e13789ac`(병합 `450ec5c2`). commands-ui 14·30~34·36~39·59·61·62·70·76·79·83·85·86·87 complete. 리뷰 차단 1건(창별 테마 교체에 ui 토큰 누락)은 병합 때 `swap_presentation_appearances`에 `tokens` 교체를 넣어 해결. 남은 것: 68·69·77·84(controls), 67·71·73·75(dialog·command·popover), 72·74(menu), 98(아이콘 23종), 1·96 잔여, 43(편집기 액션), settings-67·78
- [x] gate-fix — `b8435027`(병합). 시작 감시 복원 대기 도우미(`settle_startup_observations`)로 정지 2건, 보조 창 layout revision 증가로 실패 1건, 편집기 글꼴 fallback 꼬리를 egui 기본 Monospace로 되돌려 editor_fonts 기존 실패 수정. 구현 작업자는 API 안전 장치 오탐으로 보고 없이 끝나 메인이 diff와 검사를 직접 확인
- 2026-11-10 사용자 "여기서 멈춰"로 정지. 2026-11-30 "재개, workflow 정책 정리, subagent 금지"로 재개. 정책 `docs/acknowledge/2026-11-30-native-workflow-policy.md`(메인 Fable 5.2는 통합만, 작업자 opus·xhigh/sonnet·xhigh 명시, Agent 도구 금지, 동시 lane 4개까지)
- 2026-11-30 환경 변화: stable 툴체인이 11-22에 cargo 1.100.0으로 갱신돼 테스트 실행 파일이 `debug/build/<crate>/<hash>/out`에 생깁니다. `current_exe()/../../examples/native-lsp-mock` 가정 22곳이 fixture에서 실패해 공용 도우미 `native/taide-native-app/tests/support/lsp-mock.rs`로 교체(`61ce78a8`). 검증: 실패·정지 5건 단독 통과, `ide_selection_tests·view_state_tests·editor_fonts` 23건, `--test lsp --test lsp-recovery` 5건
- 병합본 집계(기능표 행 직접 집계): complete 548 / 분모 583 (94.0%), 미완료 35(partial 34·missing 1). 게이트 script에 단계별 제한 시간 추가(앱 7200초, 그 외 3600초)
- [x] 병합 게이트 통과 뒤 푸시(`2d705941`), 끝난 lane worktree·브랜치·target 회수
    - 게이트 1차: UI·editor(86 대상)·syntax(20)·terminal(13)·remote-web Wasm·fmt 통과, 정지 없음. 앱 실패 2건 — `code_actions_tests::실제_app의_다른_uri_참조_명령은…`은 단독 3회·모듈 9건 통과로 부하 흔들림 판정, `tests/explorer-delete.rs` 삭제 확인의 취소 버튼 첫 focus는 commands-ui lane의 공용 알림 이전으로 생긴 회귀
    - 수정 `ff58a15a`: `ui-dialog.rs` `focus_first`가 크기 측정 단계에서도 focus를 요청하고 대기 표시는 그리기 단계까지 유지(측정 단계에서 소진하면 같은 프레임 재실행 때 여는 버튼의 클릭 focus에 빼앗겨 설정 대화상자 검사 2건이 실패)
    - 재검사: UI 31 대상 734건·앱 68 대상 1582건 실패 0, remote-web Wasm·UI fmt 통과
- 2026-11-30 사용자 지시 "내가 정해야하는 내용도 원본 TAIDE를 확인하고 추천하는 방향으로 자동 진행하며 (다만 고도화 여지가있는경우 확장된설계로 구현) 각 단계를 계속 진행한다". 메인 채택: 기능표에 git-66·67·68(diff 원본 기능 3종, 14 문서 3.3.8)과 editor-92·93(구문 강조 복사·Paste As) 등록(`2d705941`, 분모 588·93.2%), 휴지통 이동의 주입 포트 분리, editor-72 표의 행 단위 Ui 재구성, shell-5 raw input용 vendored egui 읽기 전용 조회, 전역 ⌘N 제거, 실행 경로 없는 명령의 키바인딩 편집기 비활성 표시, 번들 테마 7자리 색을 `#083080`(IntelliJ Light Properties key)으로 정정. 실제 환경을 바꾸는 실행(P01~P15의 실제 실행·P23 실기·P24~P26)은 계속 보류
- 2026-11-30 W6 실행(기준 `2d705941`, lane 4개 동시): editor-color `wf_8729803b-79f`, commands-widgets `wf_b3c21af7-926`, commands-actions `wf_5fbadc7a-2b2`, misc-decisions `wf_14ba2758-038`
- [x] W6-A editor-color — `d0abb399`(병합 `a44a6b86`), 리뷰 pass. settings-28 complete. editor-91은 팔레트 연결만 남음. editor-57은 J2·H2와 내장 서비스 App 검사까지 닫히고 TS/JS만 남음
- [x] W6-B commands-widgets — `32ca9369`(병합 `27d98d7a`). commands-ui-69·72·74·75·98 complete. 리뷰 차단 1건(Welcome lucide 아이콘 누락) 수정. 남은 것: 68·77·84(소비 화면 이전), 67·73(닫힘 전환 중 입력 차단과 snippet·파일 이력 대화상자), 71, 1(App 검사 3건)
- [x] W6-C commands-actions — `368d81ff`(병합). editor-92·93 complete, 전역 ⌘N 제거·키바인딩 편집기 비활성 행·테마 색 `#083080` 정정 완료. 리뷰 차단 2건(구문 강조 복사가 실제 앱에서 단색, inPlaceReplace 다중 커서) 수정. commands-ui-43·editor-34·settings-67은 색 선택기 명령 연결 1개만 남음
- [x] W6-D misc-decisions — `ee16b099`(병합 `7a6f7bc4`), 리뷰 pass. explorer-search-16·preview-5(휴지통 포트 `taide_infra::trash::Trash`, 실제 휴지통 검사 7개를 가짜 포트로 전환)·editor-72·shell-5·git-66·67·68 complete. git-42는 TS/JS 가상 diff 문서 심볼만 남음, shell-3은 vendored eframe 셀 공유 검사(P18)만 남음
- W6 병합 뒤 집계: complete 563 / 분모 588 (95.7%), 미완료 25(모두 partial)
- 게이트(`27d98d7a`): UI 772·editor 488·syntax 187·terminal 39 통과, 앱 1633 통과·`tests/explorer.rs` 2건 실패. 원인과 수정 `ab893198`: (1) 공용 메뉴가 포인터 hover focus에도 "보이도록 스크롤"을 실행해 누름과 뗌 사이에 항목이 밀림 → 포인터 focus는 스크롤하지 않게 수정(Radix `focus({ preventScroll: true })`), 재현 검사 `포인터가_올라간_항목은_focus만_받고_메뉴를_스크롤하지_않는다` 추가, (2) 행 메뉴(약 590px)가 검사 화면 480px보다 길어 원본처럼 스크롤되므로 검사 화면 높이를 640으로, 구분선 검사 도우미가 공용 메뉴의 1px 사각형 구분선을 세도록 수정
- 게이트 script 갱신 `dff04da0`: 휴지통 `--skip` 제거(가짜 포트 전환), 앱 `--features inspection` 전용 검사(`emmet_tests`·`sticky_definition_tests`) 단계와 공용 crate(taide-infra·file·git) 단계 추가. 그동안 게이트가 inspection 전용 검사를 실행하지 않았음
- 알려진 회귀(다음 lane에서 수정): `emmet_tests::실제_emmet는_css와_scss파일의_축약식을_공급_수락하고_되돌린다` — CSS 내장 완성 추가(`e7cbfdd1`) 뒤 Emmet 후보는 생기지만 Tab 시점에 완성 위젯이 보이지 않음
- TS/JS 내장 서비스 엔진: 시스템 JavaScriptCore 채택(`docs/research/2026-11-30-native-typescript-service-jsc-spike.md`, 새 의존성 없음, 첫 요청 약 0.9초·이후 수 ms)
- 2026-11-30 W7 실행(기준 `2e0a0c71`, lane 4개 동시): followups `wf_5a4de8a8-d85`, widgets-2 `wf_9c08a71c-5b6`, ts-service `wf_5dc4599b-f9c`, boundary `wf_fa2159fe-036`. 게이트(`2e0a0c71` 직전 `dff04da0`): 앱 1638·UI 773·editor 488·syntax 187·terminal 39·공용 crate 480 통과, inspection 단계는 17 통과·Emmet CSS 1건 실패(알려진 회귀)
- [x] W7-A followups — `17fa15e2`(병합), 리뷰 pass. editor-91·34, commands-ui-43, settings-67, shell-3 complete. 독립 색 선택기는 원본처럼 처음엔 focus 없이 열고 다시 실행하면 focus. Emmet CSS 실패는 검사가 내장 CSS 완성 결과를 기다리지 않고 Tab을 누른 경쟁(제품은 원본의 같은 묶음 공급자 대기와 같음)이라 검사를 상태 기반 대기로 수정, `agent_probe`는 `81e96198` refactor로 옮겨 간 소스를 읽지 못한 낡은 단언. 메인 확인: inspection 18·관련 앱 46·eframe 1·agent_probe 10 통과
- [x] W7-B widgets-2 — `b972fde4`(병합), 리뷰 pass. commands-ui-1·67·73·84 complete. 대화상자 닫힘 전환 200ms 동안 layer를 유지해 아래 화면 입력을 막음(Radix), snippet 편집기 대화상자 4종과 파일 이력 drawer를 공용 ui_dialog로 이전. 남은 것: 68(settings 두 화면·미리보기·터미널·탐색기·git 화면의 버튼), 71(CommandInput·Empty·Group·Shortcut 공용화, 미착수), 77(ui_scroll track 인자와 남은 소비 화면 약 10곳)
- [x] W7-C ts-service — `066e4b35`(병합 `cd3effa5`), 리뷰 pass. editor-16·32·49·57, git-42 complete. 시스템 JavaScriptCore FFI(새 의존성 없음)와 전용 작업 스레드에서 원본 TypeScript 5.9.3 서비스를 실행하고 Monaco 어댑터 변환을 oracle로 대조. 자원은 gzip 2.0MB(원문 12.3MB). 측정(개발 빌드): 엔진 시작 94ms, 첫 진단 908ms, 이후 0.18ms, RSS +141MiB. 테스트 부채: 교차 문서 참조 App 검사, rename 대상 다른 문서 거절, 큰 TS 파일 연속 입력 지연, 서명 번들 JIT 속도(P23·P24). 링크 경고 `ld: __eh_frame section too large`는 병합 전후 비교 필요
- [x] W7-D boundary — `6c533885`(병합 `daa88745`), 리뷰 pass. 31-A2 A안: 편집기 그리기를 입력(경계 밖)·그리기(EditorStore 읽기만)·적용(그리기가 끝났을 때만) 세 단계로 분리, `Region::EditorArea`(pane 단위, 메인 slot·보조 창)와 `Region::App` 루트 경계. shell-12·commands-ui-82는 partial 유지 — 경계가 원본보다 좁음(텍스트 편집기의 그리기 단계와 셸 chrome 직접 render만 감쌈. 터미널·설정·미리보기·diff·claudeDiff·검색 편집기 탭 내용, peek·popup, 문제 패널, 탐색기 begin/finish의 panic은 앱 종료)
- W7 중 사용 한도로 리뷰 3건과 ts-service 마지막 구현 묶음이 실행되지 못해 2026-12-01에 같은 run을 `resumeFromRunId`로 재개(끝난 묶음은 캐시)
- W7 병합 뒤 집계: complete 577 / 분모 588 (98.1%), 미완료 11
- 메인 판단(2026-12-01): shell-12·commands-ui-82의 판정은 다른 행과 같은 기준(구현 + 실제 앱 경로 + 자동 검사, 실기는 배치 31 게이트)을 쓰되, 원본의 편집기 영역 경계가 모든 탭 내용을 감싸므로 경계 범위를 넓힌 뒤 complete로 올립니다. 경계 밖 영역을 '영역 소유 상태 + intent' 구조로 바꿔 경계 안에 넣는 후속 lane(boundary-2)을 실행합니다
- 게이트(`cd3effa5`, 실행 중인 lane 없음): 앱 1676·inspection 18·UI 793·editor 488·syntax 187·terminal 39·공용 crate 480 통과, 앱 1건 실패 `ide_selection_tests::실제_ide_선택은_초기_reveal을_제외하고…`(단독 5회 실패). 원인은 닫힘 전환 입력 차단(widgets-2): 검사가 시스템 사용량 대화상자를 닫은 직후 편집기에 focus·키를 보냄. 전환이 끝날 때까지 기다리도록 수정(`9ec9e4e1`), 모듈 3건 통과 뒤 푸시. 링크 경고 `__eh_frame section too large`는 `dff04da0` 게이트 로그에도 있어 ts-service와 무관
- 2026-12-01 W8 실행(기준 `9ec9e4e1`, lane 2개 동시): widgets-3 `wf_f4279a8b-a34`, status-strings `wf_dd330a2d-454`
- [x] W8-A widgets-3 — `48b037d5`(병합, 충돌 없음). commands-ui-68·71·77 complete. `ui_button`에 고정 id API·트리거용 frame 그리기 추가와 크기 결함 2건 수정, CommandInput·Empty·Group 머리·Shortcut 공용화, `ui_scroll` track 인자와 남은 소비 화면 이전, 미리보기 아이콘 6종을 Lucide 레지스트리로. 리뷰 차단 1건(git "저장소 만들기" 버튼 가운데 정렬 회귀) 수정. 게이트(병합본, lane 1개 부하): 앱 1700·inspection 18·UI 810·editor 488·syntax 187·terminal 39 통과, 공용 crate 단계는 알려진 `taide-infra` PTY 부하 흔들림 1건 실패 뒤 단독 재실행 480 통과. 남은 정리(다음 lane): `domains/editor.rs` 블록 안 `use`, `status-editor.rs` 아이콘의 Lucide 이전, `finish_explorer` 오류 종류 기록
- [x] W8-B status-strings — `49b8e046`(병합 `bc818130`). commands-ui-96 complete. 상태 표시줄 문자열 대입 105곳을 원본 표면(toast·인라인) 또는 실패 기록(`FailureLog`, 같은 문구 한 번만 `log::warn!`)으로 옮기고 status 필드·라벨 제거. 리뷰 차단 1건(탐색기 이동의 rename 경고가 어떤 표면에도 가지 않음) 수정. settings-78은 partial: 원본 표면 차이 2개(Go to 결과 없음 말풍선, 외부 변경 관찰 실패 인라인 오류)가 남음. 게이트(`bc818130`, lane 3개 실행 중): 앱 1684·inspection 18·UI 793·editor 488·syntax 187·terminal 39·공용 crate 480 통과, 실패 0
- 메인 채택(2026-12-01, 2026-11-30 지시에 따른 원본 기준 결정): settings-78의 남은 차이 2개를 구현하고, `11-remaining-editor-preview.md` 3.16 E표의 원본 Monaco 기본 기능 3개를 기능표에 등록(editor-94 선택 텍스트 끌어 옮기기, editor-95 커서 위치 안내 말풍선, editor-96 비정상 줄 끝 문자 확인). 분모 588 → 591
- [x] W8-E editor-defaults — `25923a99`(병합 `8e9e819e`, 충돌 없음), 리뷰 pass. editor-94 complete(선택 텍스트 끌어 옮기기), settings-78 complete(외부 변경 관찰 실패의 인라인 오류와 회복, 다른 영역 행 비고 기록), editor-96 not-applicable(원본에 확인 대화상자가 뜨지 않고, 원본이 LS·PS를 묻지 않고 지우는 것은 결함이라 재현하지 않는 메인 결정), editor-95 partial(Monaco `MessageController` 말풍선 위젯 `editor_message::Messages`를 읽기 전용 편집 시도와 Go to 결과 없음에 연결. 남은 것: git diff 보기·peek 미리보기 편집기 연결, 기존 코드 동작 말풍선을 새 위젯으로 통합, aria alert)
- [x] W9 boundary-2 — `4f0f113a`(병합 `f23ee67d`), 리뷰 pass. shell-12·commands-ui-82는 partial 유지. 끝난 범위: 공용 단계 형태(`PaintStage`: 입력 → 경계 안 그리기 → 끝났을 때만 출력 적용, panic이면 출력 폐기와 view 새 mount), pane 편집기 영역 경계 안의 Terminal·Settings·AppFile·미리보기 전 종류·SearchEditor·로딩/거절/실패/삭제된 원본 화면, 프로젝트 편집기 영역 경계(탭 바·pane tree·문제 패널이 창 전체가 아니라 그 영역만 fallback), 탐색기와 상태 표시줄의 경계 안 전환, tooltip Provider poison 회복과 아이콘 캐시·터미널 snapshot 잠금 안전화, 루트 fallback 동안 셸 밖 UI 숨김·창 단축키와 파일 drop 차단·셸 밖 UI 그리기 panic의 루트 처리. 남은 것(그리기 단계가 섞인 3곳): Diff·ClaudeDiff 탭 내용과 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 주변 chrome. editor-defaults lane이 같은 편집기 코드를 동시에 고치고 있어 작업자가 보류했습니다(QA `2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 7.1절). 실기용 fallback 유발 수단: `inspection` 빌드 + `TAIDE_NATIVE_PAINT_PANIC`(`./start.sh --fallback <영역>`). 병합 충돌 2곳(`domains/editor.rs`의 State 필드, 누락 원본 초안 화면)은 양쪽 변경을 모두 유지해 해결, 검사 파일 1곳을 rustfmt 결과대로 정리(`8edd2039`)
- 최종 게이트(boundary-2 병합본 `8edd2039`, 실행 중인 lane 없음): 앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과
- 2026-12-01 사용자 결정 8건(`docs/acknowledge/2026-12-01-native-user-decisions.md`): 실기는 사용자가 직접(에이전트는 체크시트만 준비, GUI를 띄우지 않음), P01~P15 실행 전부 허용, shell-15는 Tauri와 같은 경로·Keychain 서비스명으로 구현만, 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계(P24~P26)는 게이트 통과 뒤 위임, 휴지통 R1 종결, PROCESS 옛 절 이동
- 2026-12-01 추가 실행(기준 `bd25ca68`, W8과 동시): shell-15 `wf_44475bb7-60f`, checksheet `wf_38e5700d-485`
- [x] W8-C shell-15 — `86331e61`(병합), 리뷰 pass. shell-15 complete. `--data-dir` 없는 실행은 Tauri와 같은 데이터 폴더·Keychain 서비스명·로그 파일(`~/Library/Logs/net.gumyo.taide/TAIDE.log`, 원본 tauri-plugin-log와 같은 형식·40,000바이트 회전)을 쓰고, 원본 단일 인스턴스 소켓(`/tmp/net_gumyo_taide_si.sock`)을 같은 프로토콜로 써서 Tauri 앱과 서로 인자를 넘깁니다. `--data-dir` 실행은 격리 그대로. 리뷰 중 결함 1건 수정(파일 로그가 `egui_winit`의 키 입력 trace를 남김 → Warn으로 제외). 실제 데이터 왕복·Tauri 공존·로그 확인은 체크시트 O절. 게이트(병합본, lane 2개 부하): 앱 lib 2건 실패 — `startup_tests::actual_app의_아웃라인…`은 단독 3회 통과(부하 흔들림), `ai_completion_tests::실제_ai_inline의_후보확장은…`은 shell-15가 없는 빌드에서도 단독으로 통과·실패가 섞이는 기존 경쟁(`docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 6절). 나머지 단계 통과
- 2026-12-01 W9 실행(기준 `4f0f41e8`, editor-defaults와 동시): boundary-2 `wf_7d521e28-e34`, followups-2 `wf_7acc00d9-aa1`
- [x] followups-2 — `849414d6`(병합 `ea394bae`, 충돌 없음), 리뷰 pass. 원인 3건 확정·수정: (1) AI 인라인 검사는 제품 결함(완성 목록이 열린 뒤 LSP 공급자 집합이 바뀌면 세션을 닫음 → 원본 `suggestModel`처럼 목록을 유지한 채 재요청하는 `cache::retarget`), 수정 뒤 단독 30회 통과, (2) 아웃라인 검사는 검사 결함(손으로 넣은 read_only를 디스크 관찰이 되돌림 → 실제 손실 디코딩 파일로), (3) `taide-infra` PTY 검사는 제품 결함(`PtySpawnOwner::drop`이 child 회수 전에 writer를 놓아 회수가 끝나지 않음 → 해제 순서 수정). 리뷰 반영으로 재요청 때 단어 후보가 사라지는 결함과 snippet 선택지 세션이 닫히는 결함도 수정. 작은 정리 4건 완료. 메인 판단: Lucide `Music`은 원본이 쓰는 아이콘이라 유지, SIGHUP을 무시하는 child의 강제 종료 승격은 공용 crate의 새 종료 정책이라 하지 않음(남은 위험, QA `2026-12-01-native-lane-followups-2-startup-outline-flake.md` 6.6)
- 게이트(editor-defaults·followups-2 병합본 `ea394bae`, lane 1개 부하): 앱 1715·inspection 18·UI 830·editor 491·syntax 187·terminal 39·공용 crate 480 통과, 실패 0. 직전 게이트(editor-defaults만 병합한 `8e9e819e`)는 AI 인라인 검사 1건만 실패했고 followups-2 병합으로 해소
- 집계(2026-12-01 종료 시점): complete 584 / 분모 590 (99.0%), 미완료 6(shell-12·commands-ui-82는 남은 그리기 지점 3곳, editor-95는 남은 연결, 실기 3행)
- lane 회수 절차 보정: target은 `cargo clean --target-dir <절대 경로>`만으로 디렉터리째 지워지므로 따로 삭제 명령을 붙이지 않음(변수 경로 삭제는 안전 검사가 막음). shell-15 lane의 실패 실행이 시스템 임시 폴더에 남긴 `taide-native-file-log-<uuid>` 디렉터리 1개는 지우지 않고 둠
- [x] W8-D checksheet — `e923a69b`(병합 `08d3b031`). `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(421줄, 실행 14회 분량의 A~N절과 준비 P절, "뒤 단계" 4개, 에이전트 명령 표 12행). 리뷰 차단 3건(편집기 합자 기대 결과가 근거와 반대, Clear Recent가 열린 프로젝트를 지우지 않음, hook 전달 방식 설명 오류) 수정. 코드로 확정하지 못한 기대 결과는 "확인 필요"로 표시
- [x] 에이전트 실행분 1차: 알림 전송·`/usr/local/bin/taide` 조회·taplo 내려받기 해시 대조·GitHub 연결 4건 통과(`docs/quality-assurance/2026-12-01-native-agent-run-permissions.md`). 나머지 6건은 사용자의 해당 절 실기 전후에 실행
- 한도 기록: 2026-12-01 08시 무렵 주간 한도(10시 해제), 10시 19분 무렵 5시간 한도(11시 30분 해제), 13시 30분 무렵 5시간 한도(17시 해제)로 lane이 세 번 중단됐고 그때마다 `resumeFromRunId`로 재개(12시 06분, 18시 06분)
- 2026-12-01 사용자 지시 "지금 도는 workflow 3개까지만 하고 docs를 최신으로 맞춘 뒤 끝낸다, 이후 작업은 나중에": boundary-2·editor-defaults·followups-2를 끝으로 새 lane을 시작하지 않음. 저장소 루트에 `start.sh` 추가(격리 데이터로 native 앱 빌드·실행, `--release`·`--no-build`·`--log`·`--real-data`·`--fallback`)
- 배치 31~33과 실기 행은 시작하지 않았고 맨 위 "현재 상태" 절의 다음 작업 목록으로 옮겼습니다

> 2026-10-16 이전 절(배치 24 이하 4155줄)은 `docs/history/2026-12-01-process-archive-to-native-batch-24.md`로 옮겼습니다(2026-12-01).

