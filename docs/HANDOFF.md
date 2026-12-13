# HANDOFF — 2026-12-04 스냅샷 (gate-b4 마감)

> 최종 갱신일: 2026-12-04 · 브랜치 `to_rust_native` · 마지막 게이트 통과 코드 커밋 `61e9343d`(병합 `2143e41a`, 게이트 로그 `gate-1204d`). 그 뒤 rw-entry A1(`d2a477de`, 병합 `3dde32b2`)과 병합 게이트 remote-web 검사 3개 추가가 있으며, 아직 다시 게이트를 돌리지 않았습니다.
> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"(역할, 모델 선택 기준, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법)는 `docs/GUIDE.md`이고, 어떤 실행 환경과 모델로 이어받든 그 문서를 먼저 읽습니다. 이전 HANDOFF(2026-12-01)는 Git 이력에 있습니다.
> 사용자 지시(2026-12-04 03:20경): "이번 lane까지만". clippy-native를 마감한 뒤 같은 날 followups-5와 gate-b4 lane까지 진행해 마감했습니다(3.2절). 이어서 원격 클라이언트 `rw-entry` A1과 `rw-base` B1을 진행 중입니다. clippy-native는 00:30경 주간 사용 한도에 걸려 멈췄다가 03:10경 재개했고, 이번 세션에서 게이트·푸시·회수까지 마쳤습니다.
> 마감 시점(2026-12-04): gate-b4는 최종 리뷰 pass(차단 0) 뒤 병합(`61e9343d`, 병합 `2143e41a`)했고, 게이트 `gate-1204d`가 21단계 모두 0으로 통과했습니다(앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 crate 481, clippy 7·fmt 5 포함). 푸시(`a6eafca2..2143e41a`)와 회수(worktree·브랜치·target 12.9GiB)를 마쳤습니다. 31-B4는 계측·도구·측정 절차까지 완료했지만 실제 release 측정·판정이 남아 partial입니다. 다음은 원격 클라이언트 A(`rw-entry`)와 B(`rw-base`)입니다.

> 갱신(2026-12-13): 2026-12-04 이후 저가 모델이 구현한 구간(`62694902..3b5fdeef`)을 독립 검토했습니다. 자동 검사는 모두 통과했지만(게이트 `gate-1213a` 23단계 0) finding 192건 중 confirmed 180(critical 11·high 22), uncertain 7이 나왔고, 원격 브라우저 클라이언트는 검색·LSP·새 터미널·탐색기·untitled·AI 인라인 편집이 진입점에서 동작하지 않습니다. 결과는 `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`, 사용자 지시와 답은 `docs/acknowledge/2026-12-13-native-review-session-instructions.md`입니다. 지금은 수정 lane 9개를 차수별로 진행 중이고 상태·순서·지시문 위치는 `docs/PROCESS.md`의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절이 정본입니다. 아래 본문에서 원격 클라이언트를 "병합·게이트 통과"로 적은 문장은 자동 검사 기준일 뿐 동작 확인이 아닙니다. 작업자 모델은 다시 구현 opus·xhigh, 리뷰 sonnet·xhigh입니다(7절의 DS4.1 고정은 2026-12-04 세션 한정).

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`(운영 가이드)를 읽고, 이 문서를 끝까지 읽고, `docs/PROCESS.md` 맨 위 절과 `docs/acknowledge/2026-12-03-native-session-instructions.md`(사용자 문장과 답 원문)를 읽습니다. lane 절차의 세부는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.
2. 실제 상태를 확인합니다. 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`, `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - `bun docs/utils/2026-11-30-native-matrix-count.ts` (이 문서 기준: complete 587 / 분모 591, 미완료 4행)
3. `git worktree list`에 lane worktree가 남아 있으면 3.2절의 표대로 그 lane부터 끝냅니다(미커밋 변경이 worktree에 있습니다). 표에 없는 worktree는 이 문서보다 뒤에 시작된 작업이므로 `docs/PROCESS.md` 맨 위 절을 먼저 봅니다.
4. 남아 있지 않으면 8절의 TODO를 위에서부터 진행합니다.
5. 코드를 고치기 전에 5절의 규칙을 지킵니다. 사용자가 "멈춰"·"중단"이라고 하면 실행 중인 작업을 멈추고 검증된 것만 커밋합니다.

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다.

## 2. 현재 목표

- 최종 목표: 원본 TS 화면·상태·상호작용을 그대로 재현한 native 앱으로 전환하고, 게이트(구조·실기·성능·보안·서명)와 beta를 거친 뒤 TS·Tauri·Monaco·xterm 코드를 제거합니다(`docs/handoff/native-completion/01-product-and-goal.md`, `20-gates-31-33.md`).
- 현재 마일스톤: 배치 31(구조 정리와 출시 전 게이트)의 자동 부분을 끝내는 것. 기능표(`docs/quality-assurance/2026-10-09-native-function-matrix.md`) 집계는 complete 587 / 분모 591(99.3%)입니다.
- 미완료 4행: terminal-agent-19·preview-14·preview-15(사용자 실기), terminal-agent-79(터미널 굵은·기울임 글꼴. 2026-12-03에 새로 등록한 행이고 굵은 face가 없는 글꼴의 굵기 합성, fallback 글자의 기울임 합성, 실기 확인이 남음).
- 사용자 지시(2026-12-03): 결정은 원본 TS를 보고 메인이 정해 자동 진행, 실기는 사용자가 직접, 실행 중이던 lane 4개까지만 하고 멈춤(2026-12-03 밤에 네 lane을 모두 병합), 문서는 다른 실행 환경에서도 이어갈 수 있게 유지. 그 뒤 23:10경 다음 lane 시작과 보안 확인용 네트워크 사용을 승인(`docs/acknowledge/2026-12-03-native-session-instructions.md` 2~4번).

## 3. 완료 / 진행 중 / 미착수

### 3.1 완료 (2026-12-03, 상세는 `docs/PROCESS.md`와 각 QA 문서)

| 묶음 | 내용 | 병합 커밋 | 근거 문서 |
| --- | --- | --- | --- |
| 장애 경계의 남은 지점 (shell-12, commands-ui-82) | lane 4개(boundary-popups·chrome·diff, boundary-4): 텍스트 편집기 peek·popup, 주변 chrome, Diff·ClaudeDiff·파일 이력 diff 본문, 충돌 비교 대화상자의 그리기를 경계 안으로. fallback은 탭 내용 전체. 두 행 complete | `3df25b1a`, `70048a0a` | `docs/quality-assurance/2026-12-03-native-lane-boundary-*.md`, `docs/acknowledge/2026-11-30-native-error-boundary-stages.md` |
| editor-95 (안내 말풍선) | diff side·peek 내장 편집기 연결, 코드 동작 말풍선 통합, 접근성 alert. complete | `70048a0a` | `…-boundary-4-message-bubble.md` |
| 31-A3 | 앱·UI가 서로의 소스를 `include!`·`#[path]`로 끌어오던 8곳 제거, 검사 이름·수 보존 | `036139e1` | `…-structure-a3-include-tests.md` |
| 31-A4 | vendored fork 8개를 `native/vendor/`로, LSP mock 소스를 앱 `examples/`로. lockfile 변경 없음 | `a14819f0` | `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md`, `…-structure-a4-fork-layout.md` |
| 31-A5 | CI에 job `native` 추가(로컬 게이트 script 실행), 게이트 script를 러너에서도 돌게 변경. workspace는 crate별 유지 | `082e0827` | 같은 결정 문서의 "31-A5의 CI job" 절 |
| 31-B1 | 기능표 complete 584행 재감사: ok 513, weak 54, note-mismatch 14, unwired 1, missing 2. 내린 57행 중 56행을 수정 lane 4개가 닫음 | `58bebd1f`(반영), `37dd29ba`·`8dd4cbd9`·`abb4daa9`·`8dac0b85`(수정 lane) | `…-native-gate-b1-matrix-audit.md`(+`.json`), `docs/acknowledge/2026-12-03-native-matrix-reaudit.md`, `…-native-lane-audit-*.md` |
| 31-B2 (대부분) | TS 검사 5종 통과, 루트 workspace fmt·clippy·test 통과(clippy 5건과 옛 위치를 읽던 검사 3건 수정), remote-web 검사 실패 1건과 native clippy 오류 등급 12건 수정 | `78348b3d`, `493ce084`, `660dbed4` | `…-native-gate-b2-automated-checks.md`, `…-native-lane-followups-3-b2-failures.md` |
| 31-B6 (로컬 조립) | `bun scripts/package-native.ts`: release 빌드 → `TAIDE.app` 조립 → ad-hoc 서명 → 검증. release 프로필(panic unwind), entitlement allow-jit | `ab4cb524` | `…-native-gate-b6-local-bundle.md`, `docs/acknowledge/2026-12-03-native-release-bundle.md` |
| 제품 결함 수정 | hot-exit mirror 목록·정리가 쓰는 중인 임시 파일을 읽어 실패하던 문제(공용 crate) | `554d7e26` | `docs/bug/2026-12-03-hot-exit-mirror-temp-sibling.md` |
| 31-A1 | 루트 `NativeApplication` 필드 110개 → 38개. 편집기 필드 72개를 `domains::editor::State`로 이동(동작 변화 없음, 이동 전후 editor·preview 필터 654 통과로 같음). 절차 7(tick·show 구간 추출)은 하지 않았고 대상 구간은 seams 문서 2.7절에 있음 | `42abab1b` | `…-native-lane-structure-a1-editor-state-move.md`, `docs/research/2026-10-28-native-lane-seams.md` 2.7절 |
| 31-B5 (자동 부분) | parity plan 10절 4~9번째 항목의 검사 근거 표, fork 7개 상류 대조(새 `unsafe` 0), 로그 비노출 검토, 저장 권한 비트 검사 1개. 판정 partial(취약점 DB 대조, rhwp 상류 대조, 권한 거절 실기가 남음) | `a2133ef5` | `…-native-gate-b5-security.md` |
| 31-B7 (자동 부분) | 데이터·rollback 호환 검사(공용 crate 5개, 앱 3개)와 fixture. 뷰 상태에 `firstPosition: null`을 써서 Tauri로 되돌아가면 예외가 나던 결함 수정. 판정 partial(실제 앱 왕복은 실기) | `2e493a71` | `…-native-gate-b7-data-compat.md`, `docs/acknowledge/2026-12-03-native-future-schema-policy.md` |
| 검사 결함 수정 | 설정 글꼴 picker 검사가 열림 확대가 끝나기 직전 프레임에서 드물게 실패하던 대기 조건 | `9e10a314` | `docs/bug/2026-12-03-font-picker-test-zoom-wait.md` |
| followups-4 | shell-57(탐색기 분리선: 끌어 접기·펼치기, 키보드 조작, 더블클릭 기본 폭)·shell-74(탭 배치 수치, 활성 표시선 2px) complete. 미리보기 탭 더블클릭 고정은 원본에 없어 제거. 터미널 굵은·기울임 글꼴 구현과 새 행 terminal-agent-79(partial). 설정 테마 재조회 중 이전 목록 유지, 새 테마 버튼. release에서만 실패하던 경계 검사의 대기 조건 수정 | `ade217d2`, 뒤따른 경로 수정 `b71d11ef` | `…-native-lane-followups-4-shell-terminal.md`, `…-native-lane-followups-4-settings-release.md` |
| remote-web-survey | 원격 브라우저 클라이언트를 완성하는 데 남은 일의 사양 문서. 허용 명령 177개 중 remote-web이 부르는 것은 43개, 남은 일은 lane 9개·묶음 30개, 결정 11개(D1~D11) | `df516fff` | `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`, `docs/acknowledge/2026-12-04-native-remote-web-decisions.md` |
| 31-B5 보안 확인과 lockfile 갱신 | 취약점 DB 대조(고유 advisory 31건), rhwp 상류 대조, TLS 쪽 advisory를 닫는 lockfile patch 갱신(31건 → 13건, 남은 것은 해당 없음 분류) | `e34df1ba` | `…-native-gate-b5-security.md` 13·14절 |
| clippy-native (31-B2) | native 여섯 crate의 clippy 경고 0(`-D warnings`, 설정 완화 없음), 게이트 script에 `clippy-<crate>` 7단계, CI `native` job에 clippy component. 앱 128건·UI 112건 등을 정리. 리뷰 pass, 병합 뒤 게이트 `gate-1204b` 통과 | `9a10c051`, 병합 `b22c58fc` | `docs/quality-assurance/2026-12-03-native-lane-clippy-native-syntax-editor.md`, `…-ui.md`, `…-app-gate.md` |
| followups-5 | 보조 창 탐색기 끌어 접기, 설정 언어 첫 적재 실패, 테마 복제 이름 이중 치환, terminal-agent-79 글꼴 기울임·로더 검사, 완성 목록 Tab, 31-A1 절차 7. 리뷰 pass, 게이트 `gate-1204c` 통과 | `bf881429`, 병합 `46301320` | `…-followups-5-shell-settings.md`, `…-terminal-fonts.md`, `…-completion-tab.md`, `…-editor-extract.md`, `…-review.md` |
| gate-b4 (31-B4 자동 부분) | 프레임 지연 기록기, 로컬 span·counter, fixture·판정 script, 측정 절차. 최종 리뷰 pass, 게이트 `gate-1204d` 통과. 31-B4는 실제 release 측정·판정(사용자 실기)이 남아 partial | `61e9343d`, 병합 `2143e41a` | `docs/quality-assurance/2026-12-03-native-gate-b4-instrumentation.md`, `…-measurement.md` |

마지막 게이트(`61e9343d`, 병합 `2143e41a`, 로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1204d`): 앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0, clippy 7단계와 fmt 5단계, remote-web Wasm check 통과. 기능표는 complete 587/591(partial 4: terminal-agent-19·terminal-agent-79·preview-14·preview-15)로 변동 없음. 루트 workspace `cargo fmt --all -- --check`와 `cargo clippy --workspace --all-targets -- -D warnings`는 `42abab1b`에서 통과했고 그 뒤 `crates/` 변경은 없습니다. `bun run lint`(오류 0)·`format:check` 통과. 앱 release profile의 경계 검사 16개(`error_boundary_tests::`·`editor_boundary_tests::`, `--test-threads=2`)는 같은 커밋에서 23회 실행해 모두 통과했습니다(gate-b6 lane에서는 2회 중 2회 실패했는데, 그때는 다른 lane이 빌드하는 부하 중이었고 이번에는 부하가 없었습니다). 이어서 루트 workspace 전체 테스트가 도는 부하 중에 10회를 더 실행했고 모두 통과했습니다.

### 3.2 진행 중 (rw-git·rw-editor·rw-explorer·rw-preview·rw-terminal 5개, rw-entry·rw-base·rw-shell·rw-settings 완료)

| lane | 내용 | 지시문 / 작업자 지시문 전문 | 실행 |
| --- | --- | --- | --- |
| rw-entry | 원격 클라이언트 A(진입점): A1 web-entry wasm·lock, A2 빌드 script, A3 CSP·번들, A4 서버 실기(사용자). worktree 회수 | `docs/utils/2026-12-03-native-lanes/rw-entry.json` / `prompts/rw-entry.md` | A1 `d2a477de`, A2 `a5a7986f`, A3 `ea908185`, A4 `71ebc9b5`. 리뷰 pass, 가드 `9f36842f`, 메인 병합 `eeb1d3fc`, `gate-1204e` 23단계 0(앱 1762·host 53·clippy 7·fmt 5), 푸시, 회수 14.5GiB. A4 사용자 실기·`remote-entry-4` missing |
| rw-base | 원격 클라이언트 B(공용 기반): B1 셸 프레임·surfaces 골격, B2 채널, B3 글꼴, B4 브라우저 경로. ~~worktree~~ 병합 완료 | `docs/utils/2026-12-03-native-lanes/rw-base.json` / `prompts/rw-base.md` | B1 `37ee3af4`+B2 `b23080c1`(gate-1204f 23단계 0), B3 `0934caee`+QA `d2ebcec6`, B4 `da9b342d`(host 63). B3+B4 리뷰 BLOCKED(외부 경로 권한), 메인 검증 뒤 병합 `d4f82293`, `gate-1204h` 23단계 0, 회수 |
| rw-shell | 원격 C(셸): C1 프로젝트·그룹·슬롯, C2 환영·경로·닫기, C3 상태바, C4 팔레트. ~~worktree~~ 병합 완료 | `docs/utils/2026-12-03-native-lanes/rw-shell.json` / `prompts/rw-shell.md` | C1 `a680a494`, C2 `3a831150`, C3 `851d23af`+설정 `03f46b28`, C4 `6978f8ee`+`3433fe8b`. 리뷰 partial(C2 Save·C4 Symbol/Line·C1 거부는 후속). 메인 병합 `bd1e914b`, `gate-1204h` 23단계 0, 회수 |
| rw-git | 원격 F(Git): F1 Git 패널, F2. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-git`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-git`, 기준 `37ee3af4` | `docs/utils/2026-12-03-native-lanes/rw-git.json` / `prompts/rw-git.md` | F1 `c4dc8bda`·`f8f03de8`·`c5fac81a`·`d8896cfe`·`1ec9ad19`, F2A `441a145c`(그래프·기록·diff UI, UI 400·앱 Git 133). F2B remote 배선 실행 중(session `ses_dbf7a6b00ffeJQdGwrCnB0Dvde`) |
| rw-explorer-search | 원격 E(탐색기·검색): E1 위젯 이동, E2 파일 조작, E3 검색 패널. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-explorer-search`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-explorer-search`, 기준 `37ee3af4` | `docs/utils/2026-12-03-native-lanes/rw-explorer-search.json` / `prompts/rw-explorer-search.md` | E1 1차 `de8747f8`(toolbar·navigation·git decorations, UI 389·앱 47/8·remote 57). 2차 explorer.rs 이동은 UI `taide-layout` 비 optional화가 wasm host 의존·lock 1,317줄을 유발해 되돌림. E1C `598f4ce9`, E1D `d4f7801a`, E1 테스트 `1d5821fd`(host 60), QA `6d83fef3`. E2 `b9ca759e`+`fb2e1c39`+QA `af217827`. E3A `9a9d3547`(UI sidebar/navigation/outline, remote view). E3B 검색 실행 중(session `ses_dbf7037ceffecKqxGqc3cIyfL7`) |
| rw-editor | 원격 D(편집기): D1~D5. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-editor`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-editor`, 기준 `37ee3af4` | `docs/utils/2026-12-03-native-lanes/rw-editor.json` / `prompts/rw-editor.md` | D1 `a9a52c87`+`d0f02fa6`, D2 `dd3bf41c`+`331e9243`, D3 `4f9e6913`, D5 `d9a33fc6`, D4 `9b30b6b1`+`4abf1190`+`2faad43a`+`74392eb0`, QA `d97fe690`, spawn 실패 수정 `1b728998`. 리뷰 조건부 pass, 메인 병합 `92c567c7`(remote host 127·UI 392) |
| rw-preview | 원격 I(미리보기): I1 이미지·SVG, I2 DOM, I3 파서, I4. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-preview`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview`, 기준 `37ee3af4` | `docs/utils/2026-12-03-native-lanes/rw-preview.json` / `prompts/rw-preview.md` | I1 `68a0727b`+QA `60c67a3e`(브라우저 디코드, host 64·wasm·probe·fmt, lock 불변, `remote-preview-1` partial). I2 `9ffe7781`+`ed82af93`, I4 `34b535eb`, I3A `f420be93`, I3B `1d0614a1`. I1~I4·I3A/B 메인 병합 `8cb975c7`·`40202644`(remote host 102·UI 392). I3C HWP 실행 중(session `ses_dbf703813ffe7woO6q4QdrN0LO`) |
| rw-terminal-agent | 원격 G(터미널·에이전트): G1 에뮬레이터 분리, G2 PTY·화면, G3. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-terminal-agent`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-terminal-agent`, 기준 `37ee3af4` | `docs/utils/2026-12-03-native-lanes/rw-terminal-agent.json` / `prompts/rw-terminal-agent.md` | G1 `df089bdc`+메인 병합 `47b52a85`. B2 `89913200`. G2A `8b17fd20`, G2B `12f55a74`, G3 `7d529c35`, 리뷰 수정 `78c181eb`. 메인 병합 `fd9c2aa6`·`2302ddd2`(remote host 101) |
| rw-settings | 원격 H(설정): H1 원격 설정 section과 Performance 숨김. ~~worktree~~ 병합 완료 | `docs/utils/2026-12-03-native-lanes/rw-settings.json` / `prompts/rw-settings.md` | H1 `56157cf5`+QA `1d3a69ef`(HOSTED 5섹션·Performance 숨김·거부 toast, host 60, `remote-settings-1` partial). 리뷰 pass, 병합 `8e68005c`, `gate-1204h` 23단계 0, 회수 |

- rw-entry는 A1 → A2 → A3 → A4 직렬이고 A1은 `d2a477de`로 커밋해 메인에 병합했습니다(`3dde32b2`). A2·A3와 A4 체크리스트도 lane에 커밋했습니다. rw-base는 A1 커밋에서 분기해 B1 `37ee3af4`·B2 `b23080c1`을 커밋했습니다. 영역 lane rw-shell·rw-git·rw-settings는 B1 커밋에서 분기해 실행 중입니다.
- 병합 게이트에 사양 7.1절 4번의 remote-web 검사 3개를 추가했습니다(web-entry Wasm, inspection host, browser-probe `--locked`). 메인에서 0/53/0을 확인했고 게이트 단계는 21→23입니다.
- DS4.1 작업자의 한 실행 단계 상한은 48입니다. A1·B1은 상한에 걸려 같은 세션 후속으로 완료했고, B2는 최종 JSON 없이 끝나 메인이 fmt 한 줄을 고친 뒤 QA 후속으로 마쳤습니다. 영역 lane 작업자가 파일을 만들지 못하면 같은 세션에 "한 파일/한 검사부터" 재지시합니다.
- A4는 사용자 브라우저 실기 항목이라 에이전트가 GUI·브라우저를 띄우지 않습니다. A4에서 남는 실기 항목은 QA와 체크시트에 적습니다.
- 완료 뒤 메인이 lane 커밋 → `--no-ff` 병합 → 앱·UI `cargo check --all-targets` → 병합 게이트(`gate-1204e`부터) → 푸시 → 회수.

gate-b4는 2026-12-04에 마감했습니다. lane `61e9343d`, 병합 `2143e41a`, 게이트 `gate-1204d` 21단계 0(앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481, clippy 7·fmt 5 포함), 최종 리뷰 pass(차단 0), 푸시, 회수 12.9GiB. 31-B4는 실제 release 측정·판정이 남아 partial이며, 측정 절차는 `docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md`입니다.

새 lane을 시작하는 방법은 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다. 요약:

1. 지시문 JSON을 `docs/utils/2026-12-03-native-lanes/<lane>.json`에 쓰고 `base`를 그때의 HEAD로 채웁니다(대기 중인 원격 클라이언트용 `rw-*.json` 9개가 이미 있고 작업자 지시문 전문도 `prompts/`에 있습니다).
2. `git worktree add /Users/hyunseokbyun/development/TAIDE-lanes/<lane> -b lane/<lane> <base>`로 worktree를 만듭니다. cargo target은 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`입니다.
3. `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> docs/utils/2026-12-03-native-lanes/target/<lane>.js --prompts docs/utils/2026-12-03-native-lanes/prompts/<lane>.md`로 실행 script와 작업자 지시문 전문을 만듭니다.
4. Claude Code에서는 `Workflow({scriptPath})`로, 다른 실행 환경에서는 `prompts/<lane>.md`의 단계를 순서대로(구현 → 리뷰 → 수정) 실행합니다.
5. 끝나면 lane 브랜치 커밋 → `--no-ff` 병합 → `cargo check --all-targets` → 병합 게이트(다음 로그 디렉터리 `gate-1204e` 식으로 날짜·순번을 붙임) → 푸시 → `git worktree remove`, `git branch -d`, `cargo clean --target-dir <절대 경로>`.

### 3.3 미착수

| 항목 | 다음 한 줄 |
| --- | --- |
| 31-B2 마무리 | native clippy 정리와 게이트·CI 편입은 clippy-native lane으로 끝났고 병합 게이트 `gate-1204b`·`gate-1204c`·`gate-1204d`도 통과했습니다. 남은 것은 CI `native` job 첫 실행 확인뿐입니다. `.github/workflows/ci.yml`은 `dev`·`main` push와 PR에서만 트리거되므로 `to_rust_native` push로는 실행되지 않고, 첫 실행은 dev/main 통합 또는 PR 시점입니다. 최종 구조에서의 재실행은 끝남(`gate-1203m`·`gate-1203n`·`gate-1204b`·`gate-1204c`·`gate-1204d`: 앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481, clippy 7·fmt 5 포함) |
| 31-B4 측정·판정(실기) | 계측·로컬 span·fixture·판정 script·측정 절차는 gate-b4 lane으로 완료(`61e9343d`, 병합 `2143e41a`, `gate-1204d`). 실제 release 측정과 판정은 사용자가 합니다. 팔레트는 수동 비교, 터미널 입력 유실은 수동 N-9입니다. 31-B4는 partial. 절차 `docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md` |
| 31-B5 남은 부분 | 취약점 DB 대조, rhwp 상류 대조, TLS 쪽 advisory를 닫는 lockfile patch 갱신까지 2026-12-03 밤에 끝남(보안 QA 13·14절). 남은 것: wry 권한 거절 실기, 실제 TLS 접속 실기(체크시트 J절), 출시 전 의존성 정리 때 zip·calamine 갱신 검토와 취약점 재대조 |
| 31-B7 남은 부분 | native → Tauri → native 실제 앱 왕복(체크시트 T-7) |
| 후속 테스트 부채 | followups-5 리뷰 비차단 항목: terminal-fonts italic 셀 매 프레임 font parse 캐시, 보조 창 ExplorerSplit slot 재사용 폭, completion-tab snippet·Shift+Tab·Open/Frozen 칸, editor-41 word fallback 미확인, drag 회귀 판별력, editor-completion 시각 상수화. 근거 `docs/quality-assurance/2026-12-04-native-lane-followups-5-review.md`. gate-b4 리뷰 항목: 실제 App 터미널 입력 양성 검사 없음, 입력 유실 수동 N-9, Pending retry/wheel→Key/5s pending/queue-arrive 경합의 표본 한계, 팔레트 수동 판정, local-spans off 검사 250ms 대기. 근거 `…-gate-b4-instrumentation.md` 6·8절 |
| 원격 브라우저 클라이언트 | 사양이 나왔습니다(`docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`). lane 9개(A 진입점·자산 → B 공용 기반 → C~I 영역), 묶음 30개. 설계 결정 7건은 메인이 채택했고 동결 해제·beta 순서·wasm-bindgen CLI·CJK 글꼴은 사용자가 정했습니다(`docs/acknowledge/2026-12-04-native-remote-web-decisions.md`). lane 지시문 9개(`rw-*.json`)와 작업자 지시문 전문을 써 두었습니다. 지금 시작 가능(기준 `2143e41a`) |
| 사용자 실기 | 체크시트 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(A~N·Q·O·R절, 2026-12-03에 S절·T절과 (다)-0 추가). 결과가 오면 실기 3행과 31-B3·B4 판정, 에이전트 명령 표의 남은 6건 |
| 서명·공증 | Developer ID 서명, 공증, `release.yml`의 native job. 배치 31 게이트와 실기 결과 뒤 |
| 배치 32, 33 | 진입 조건(배치 31 게이트, 실기 결과, beta 안정화)이 채워진 뒤. `docs/handoff/native-completion/20-gates-31-33.md` 2·3절 |

## 4. 의사결정 요약

### 4.1 사용자 결정

| 결정 | 내용 | 기록 |
| --- | --- | --- |
| 2026-11-30 workflow 정책 | 메인은 분해·병합·게이트·Git만, 작업자는 구현·수정 opus·xhigh와 리뷰 sonnet·xhigh, 서브에이전트(Agent 도구) 금지, 동시 lane 4개까지 | `docs/acknowledge/2026-11-30-native-workflow-policy.md` |
| 2026-12-01 결정 8건 | 실기는 사용자가 직접, P01~P15 실행 허용, shell-15는 Tauri와 같은 경로, 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계는 게이트 통과 뒤 위임, 휴지통 R1 종결 | `docs/acknowledge/2026-12-01-native-user-decisions.md` |
| 2026-12-03 자동 진행 | 결정은 원본 TS를 보고 메인이 정함(확장 여지가 있으면 확장, 없으면 원본 그대로), 실기는 사용자, 나머지는 전체 완성 | `docs/acknowledge/2026-12-03-native-session-instructions.md` |
| 2026-12-03 중단과 문서 | 실행 중이던 lane 4개까지만 하고 멈춤, 문서는 다른 실행 환경에서도 같은 작업물이 나오게 유지 | 같은 문서 |
| 2026-10-06 remote-web 동결 → 2026-12-04 해제 | 동결은 2026-12-04에 풀림. 원격 클라이언트 lane에서 소스·Cargo·lockfile 변경 허용, beta는 원격 없이 먼저, 글꼴 Noto Sans KR + JP | `docs/acknowledge/2026-10-06-native-transition-decisions.md`, `docs/acknowledge/2026-12-04-native-remote-web-decisions.md` |
| 2026-12-03~04 선택형 질문의 답 | 새 lane 시작, `cargo-audit` 설치와 rhwp 상류 받기, lockfile patch 갱신("patch로 닫히는 것 모두"), editor `serde_json` 검사용 의존과 UI `required-features` 허용 | `docs/acknowledge/2026-12-03-native-session-instructions.md` 4~7번 |

### 4.2 메인 채택 결정 (2026-12-03, 기각된 대안 포함)

| 결정 | 기각된 대안 | 기록 |
| --- | --- | --- |
| 경계의 남은 지점은 그리기를 조각으로 나눠 같은 경계 key에 합류시키고(`catch_outside`, `JoinedBoundary`), 효과는 모든 조각이 끝난 뒤 적용. 텍스트 편집기·diff의 fallback은 탭 내용 전체 | side 편집기만 경계에 넣기(diff chrome이 밖에 남음), 모든 경계를 `AssertUnwindSafe`로 감싸기, 체크포인트 복원 | `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, boundary lane QA |
| fork는 모두 `native/vendor/`, workspace는 crate별 유지, CI는 로컬 게이트 script를 실행 | 실험 폴더의 fork만 옮기기, 지금 `native/Cargo.toml`로 통합 | `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md` |
| 기능표가 정본, 자동 검사 근거가 없는 complete 행은 partial로 내리고 수정 lane이 닫음, 원본에 있는데 행이 없는 기능은 새 행으로 등록 | weak를 complete로 두고 부채로만 기록, JSON 스냅샷 되살리기 | `docs/acknowledge/2026-12-03-native-matrix-reaudit.md` |
| native clippy는 루트 workspace와 같은 기준(`-D warnings`, 설정 완화 없음), 전용 lane 뒤 게이트·CI에 편입 | 경고 수만 기록, `clippy.toml`로 임계값 완화 | `docs/acknowledge/2026-12-03-native-clippy-policy.md` |
| 번들: identifier `net.gumyo.taide`, 실행 파일 `TAIDE`, bun script 조립, release는 panic unwind, entitlement는 allow-jit 하나, 지금은 ad-hoc 서명까지 | 원본과 같은 panic abort(경계가 동작하지 않음), 번들 도구 도입 | `docs/acknowledge/2026-12-03-native-release-bundle.md` |
| 원격 브라우저 클라이언트는 배치 31 자동 부분 뒤 조사 → 구현, 배치 33의 선행 조건 | 지금 병행, native 범위에서 제외 | `docs/acknowledge/2026-12-03-native-remote-web-plan.md` |
| 테마에 없는 색은 원본처럼 `global.css` `:root` 기본값을 씀(동결 뒤 UI가 필수로 더한 21개 색) | 동결 remote-web의 검사 수정 | `…-native-lane-followups-3-b2-failures.md` |
| mirror 폴더의 임시 파일은 건너뛰고 지우지 않음 | 임시 파일 삭제(진행 중인 쓰기와 구별 불가) | `docs/bug/2026-12-03-hot-exit-mirror-temp-sibling.md` |
| 미래 version 데이터 파일의 읽기·저장 정책은 원본 v0.3.0과 같게 유지(공용 crate를 바꾸지 않음). 검사 5개가 정책을 고정 | 읽기 전용으로 열고 저장 거부(새 상태와 문구가 필요), native에서만 모르는 필드 보존 | `docs/acknowledge/2026-12-03-native-future-schema-policy.md` |
| 편집기 상태 이동(31-A1)에서 편집기 밖에서 더 많이 쓰는 필드 11개(`failure_log`, 상태 표시줄 모양, 편집기 색 등)는 루트에 남김 | 편집기 이름이 붙은 필드를 모두 이동(다른 영역이 편집기 상태에 의존하게 됨) | `…-native-lane-structure-a1-editor-state-move.md` 3.2·3.4절 |
| 터미널 굵은·기울임 글꼴은 새 행(terminal-agent-79)으로 추적하고 남은 합성 차이 때문에 partial. 탐색기 분리선은 원본 라이브러리 규칙대로 구현하되, 접힌 상태에서 더블클릭으로 펼쳐도 접힘 기록이 남는 원본 결함은 재현하지 않음 | 새 행 없이 기존 행 비고에만 적기 | `…-native-lane-followups-4-shell-terminal.md` 6절 |
| 성능 게이트(31-B4): 통과 기준은 그대로, 지연 지표는 실행당 표본 1,000개 이상으로 3회, 중앙값 비교는 두 앱 7회씩, Tauri 기준선은 다시 잼. 프레임을 넘는 지연은 native 앱 안의 기록기로 재고 공용 span 이름 계약은 늘리지 않음 | 2026-09-04 기준선(지표당 1건)을 그대로 쓰기, 공용 `SpanSlot`에 지표 추가, 설정 화면에 새 지표 표시 | `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` |
| 완성 목록에 focus된 항목이 없을 때의 Tab은 원본처럼 편집기 기본 Tab으로 | 차이로 기록만 하기 | `docs/acknowledge/2026-12-03-native-completion-tab-original.md` |
| 부하 중 실패한 글꼴 picker 검사는 대기 조건을 "단언할 상태 자체"로 바꿔 고침(제한 시간 그대로) | 다시 돌려 통과시키기, 제한 시간 늘리기 | `docs/bug/2026-12-03-font-picker-test-zoom-wait.md` |

2026-12-01 이전의 메인 채택 결정은 `docs/acknowledge/2026-11-30-native-*.md`, `2026-12-01-native-*.md`에 그대로 있습니다.

### 4.3 시도했다가 버린 것 (같은 시도를 반복하지 않습니다)

- 여러 lane에 "같은 코드를 글자 그대로 넣으라"고 지시해 병합 충돌을 피하려던 것: rustfmt 줄바꿈 때문에 한 lane만 다른 형태가 됐습니다. 지시문에 넣는 코드는 그 crate의 rustfmt를 통과한 형태여야 합니다.
- Workflow 도구에 작업 디렉터리 밖의 `scriptPath` 주기: 거절됩니다. 실행 script는 저장소 안 `docs/utils/2026-12-03-native-lanes/target/`에 만듭니다.
- 셸 한 줄 안에 긴 한국어 JSON을 넣어 지시문 만들기: 인용이 깨졌습니다. 지시문 JSON은 파일 쓰기 도구로 직접 씁니다.
- 병합 게이트가 도는 메인 작업 트리에서 다른 병합 하기: 게이트가 보는 파일이 바뀝니다. 여러 lane이 함께 끝나면 통합용 worktree에서 병합하고 메인에 가져옵니다.
- 부하 중 실패한 검사를 "흔들림"으로 넘기기: `gate-1203e`의 한 건은 단독으로는 통과했지만 원인이 제품 결함(mirror 임시 파일)이었습니다. 실패 메시지를 읽고 원인을 찾습니다.
- lane 지시문에 Cargo 파일 변경(UI 검사 대상의 `required-features`)을 넣은 것: 리뷰가 사용자 결정 5번의 범위 밖으로 판정해 되돌렸습니다. Cargo 파일을 고치는 일은 허락 근거를 먼저 확인하고, 없으면 6절처럼 질문으로 올립니다.
- 애니메이션 종료를 변형된 사각형의 크기로 판단하는 검사: f32 반올림으로 끝나기 직전 프레임에서 참이 됩니다. 대기 조건에 단언할 값(굵기, 색)을 넣습니다.
- (2026-12-01 이전) AI 인라인 검사의 대기 조건만 바꾸기, 대화상자 첫 focus의 sizing pass 조건만 지우기, 자동 진행 방침을 별도 정책 문서로 쓰기(사용자가 "만들지 않음" 선택), 셸 변수 경로 삭제: 이전 HANDOFF 4.3과 같습니다.

## 5. 사용자 방향성 & 작업 규칙

- 응답: 한국어 존댓말, 첫 줄에 답이나 다음 행동, 현재 상태 한 줄, 절차는 번호 목록, 그룹당 5개 이하, 이모지·아스키아트 금지, 마무리 인사 없음, 작업 중 만든 약어를 설명 없이 쓰지 않음.
- 소요 시간·남은 양 질문에는 관측 근거가 있는 단계별 표로 답합니다. 그런 질문은 중단 지시가 아닙니다.
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시할 때만 정지합니다.
- 역할: 메인 세션은 분해·병합·충돌 해결·게이트·Git·문서만 합니다. 구현·리뷰·수정은 작업자가 lane worktree에서 합니다(`docs/memory/2026-10-28-native-lane-operations.md` 8절). Claude Code에서는 Workflow 도구로 실행하고 Agent 도구(서브에이전트)는 쓰지 않습니다. 모델은 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh이며, 다른 실행 환경에서는 "구현은 가장 강한 코딩 모델을 최고 추론 강도로, 리뷰는 다른 모델로"를 지킵니다. 동시 작업자는 4개까지입니다.
- 결정: 설계·범위 결정은 원본 TAIDE(TS·Monaco·xterm) 코드를 확인해 추천안으로 자동 진행하고 `docs/acknowledge/`에 결정 1건당 파일 1개로 적습니다. 원본 기능을 없애거나 범위를 넓히는 결정, 되돌리기 어려운 작업은 질문과 선택지로 한 번에 모아 추천안을 먼저 두고 묻습니다.
- 실기는 사용자가 직접 합니다. 에이전트는 GUI를 띄우지 않고 합성 OS 입력을 보내지 않습니다.
- 전환의 기준은 원본 재현입니다. 새 기능·새 디자인을 만들지 않고, 원본 결함은 억지로 재현하지 않습니다.
- 코드: 주석을 새로 쓰지 않음(공개 API의 영어 doc 주석만 예외), 의미 있는 리터럴은 상수, `#[allow]`·`#[ignore]`·검사 기대값 조작·제한 시간 늘리기 같은 우회 금지, 근본 원인 수정, 사용자 문구는 `taide-locale` 카탈로그 키(원본과 같은 키).
- 검사: 실제 휴지통·Keychain·홈 디렉터리·네트워크에 닿지 않게 임시 디렉터리와 주입 포트를 씁니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- Git: Conventional Commits(type 영어, 설명 한국어), AI 트레일러 금지, force push 금지, 메인 작업 트리에서는 파일을 지정해 스테이징, 병합 게이트 통과 뒤 푸시. 문서만 바꾼 커밋은 게이트 없이 푸시합니다.
- 문서: 상태는 `docs/PROCESS.md`, 결정은 `docs/acknowledge/`, 검증과 테스트 부채는 `docs/quality-assurance/`, 버그는 `docs/bug/`. 외부 오픈소스를 참고해도 문서·코드에 이름과 경로를 남기지 않습니다.

절대 하지 말 것:

- `--data-dir` 없이 native 실행 파일을 켜지 않습니다. 실제 사용자 데이터와 실제 Keychain을 씁니다.
- `.env`·`secrets/`·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- `experiments/native-shell-spike/package-spike.sh`를 실행하지 않습니다. 보호 대상이던 `TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`은 2026-12-03 확인 때 디스크에 없었지만 규칙은 그대로입니다.
- `native/taide-remote-web`의 동결은 2026-12-04 사용자 결정으로 풀렸습니다. 다만 이 crate는 원격 클라이언트 lane(`rw-*`)에서만 고치고, 그 밖의 lane(clippy-native, followups-5, gate-b4)은 지금까지처럼 소스를 바꾸지 않습니다. Cargo 변경은 사양 7.2절 표와 2026-12-04에 허용된 두 가지(editor의 `serde_json` 검사용 의존, UI 검사 대상의 `required-features`)까지입니다.
- 흔들리는 검사를 건너뛰거나 제한 시간을 늘려서 덮지 않습니다.
- 모든 경계를 `AssertUnwindSafe`로 감싸는 방식, 체크포인트 복원 방식으로 장애 경계를 넓히지 않습니다.
- 원본이 U+2028·U+2029를 묻지 않고 지우는 동작을 재현하지 않습니다(editor-96은 대상 아님).
- 셸 변수로 만든 경로를 지우는 삭제 명령을 쓰지 않습니다. lane target 회수는 `cargo clean --target-dir <절대 경로>`만 씁니다.
- 배치 32(기본 앱 전환)와 배치 33(TS·Tauri 제거)은 진입 조건이 채워지기 전에 시작하지 않습니다.

## 6. 미해결 질문 / 사용자 확인 필요 항목

1. (정해짐, 2026-12-04) 원격 브라우저 클라이언트: 동결 해제와 Cargo 변경·wasm-bindgen CLI 설치 허용, beta는 원격 접속 없이 먼저 시작, 글꼴은 Noto Sans KR + JP(`docs/acknowledge/2026-12-04-native-remote-web-decisions.md`). 남은 것은 PDF 미리보기(브라우저 내장 보기 실기 뒤 결정)뿐입니다.
2. beta 기간 길이와 대상.
3. HTML 미리보기 두 행(preview-23·24)의 원본 동작: 원본 TS 앱에서 외부 https 이미지·CSS가 막히는지, 같은 폴더의 다른 HTML로 가는 상대 링크가 미리보기 안에서 이동하는지. 체크시트 S절에 넣었습니다. "원본은 허용·이동"이면 두 행을 partial로 내리고 native의 이동 허용 범위를 넓혀야 합니다.
4. GPU 장치 손실 대응 범위. 추천은 실기(체크시트 F절)로 현재 동작을 먼저 기록한 뒤 설계.
5. (메인 채택으로 정함, 2026-12-03) 성능 게이트(31-B4)의 측정 횟수와 통계 기준, Tauri 기준선 재측정: 지연 지표는 실행당 표본 1,000개 이상으로 3회, 중앙값 비교 지표는 두 앱에서 7회씩, Tauri 기준선은 같은 날 다시 잼(`docs/acknowledge/2026-12-03-native-perf-gate-criteria.md`). 측정에 드는 실기 시간이 부담되면 횟수를 줄일지 알려 주십시오.
6. terminal-agent-19: 실기 C-2에서 Option+E가 `é`로 조합되면 winit을 vendor해 고칠지(추천) 차이로 기록할지.
7. (메인 채택으로 정함, 2026-12-03) 완성 목록이 보이는데 focus된 항목이 없을 때 Tab이 AI 제안 수락으로 가는 차이: 원본과 같게 고칩니다(`docs/acknowledge/2026-12-03-native-completion-tab-original.md`, followups-5 lane의 `completion-tab` 묶음).
8. 2026-12-01에 에이전트가 보낸 시험 알림("TAIDE checksheet")이 실제로 보였는지와 발신자 이름(체크시트 I-3).
9. 시스템 임시 폴더의 `taide-native-file-log-<uuid>` 디렉터리 1개를 지울지.
10. 실험 crate 4개(`terminal-core-spike`, `lsp-coordinator-spike`, `editor-core-spike`, `wezterm-core-spike`)의 낡은 lockfile. 제품과 게이트가 쓰지 않아 두었습니다. 배치 33에서 `experiments/`를 어떻게 할지와 함께 정합니다.
11. (끝남, 2026-12-03 밤) 취약점 DB 대조에서 native 앱에 닿는 것으로 분류된 TLS 쪽 advisory 4건과 patch로 닫히는 나머지를 사용자 승인("patch로 닫히는 것 모두") 뒤 lockfile 4개에서 올렸습니다. 고유 advisory 31건 → 13건, 남은 것은 모두 "해당 없음" 분류(zip, calamine, pulldown-cmark, native에 고정된 url). 이들을 닫으려면 Cargo.toml 변경이나 major 갱신이 필요하므로 출시 전 의존성 정리 때 다시 묻습니다(`docs/quality-assurance/2026-12-03-native-gate-b5-security.md` 13.5절).
12. (끝남, 2026-12-03 밤) rhwp fork의 상류 대조: 같은 파일 478, 바뀐 파일 47, fork가 더한 `unsafe` 0. 상류 코드의 `static mut` 지연 초기화(`character_set.rs`)는 지금 경로에서 경쟁이 일어나지 않아 그대로 두었습니다(보안 QA 14절).
13. (정해짐, 2026-12-04 "둘 다 허용") UI crate의 검사 대상 2개(`workbench`, `settings-shell-profiles`)에 `required-features`를 넣습니다. clippy-native lane의 마지막 묶음 지시에 넣었습니다.
14. 미래 version 데이터 파일 정책은 원본과 같게 두기로 메인이 채택했습니다(4.2절). 전환 계약 3.1절의 "미래 버전을 조용히 downgrade하지 않음"을 엄격히 적용하길 원하면 알려 주십시오. 공용 crate를 바꾸게 되어 Tauri 앱 동작도 함께 바뀝니다.
15. (정해짐, 2026-12-04 "둘 다 허용") editor crate의 남은 clippy 2건은 `[dev-dependencies] serde_json = "=1.0.151"`을 더해 닫습니다. clippy-native lane의 마지막 묶음 지시에 넣었습니다.

## 7. 환경 & 전제

- macOS(Apple Silicon), 저장소 `/Users/hyunseokbyun/development/TAIDE`, 브랜치 `to_rust_native`.
- 툴체인: rustup stable(cargo 1.100.0), bun. 테스트 실행 파일이 `debug/build/<crate>/<hash>/out`에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다.
- 빌드 디렉터리: `experiments/native-shell-spike/target`(게이트와 `start.sh`). lane 작업 공간: `/Users/hyunseokbyun/development/TAIDE-lanes/`(lane worktree, `targets/`, `logs/`).
- 코드 위치: native crate는 `native/taide-native-{app,ui,editor,syntax,terminal,retained}`와 동결 `native/taide-remote-web`, fork는 `native/vendor/`(목록 `native/vendor/README.md`), 공용 crate는 `crates/`, 원본은 `src/`(TS)와 `src-tauri/`.
- 명령:
    - 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>` (실패 단계가 있으면 종료 코드 1)
    - 기능표 집계: `bun docs/utils/2026-11-30-native-matrix-count.ts [--areas] [--remote]`(`--remote`는 원격 클라이언트 절의 행을 따로 셈)
    - lane 실행 script와 지시문 전문: `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <out.js> [--prompts <out.md>]`
    - 기능표 병합 충돌 해결: `bun docs/utils/2026-12-03-native-matrix-merge.ts lane/<lane> <lane 기준 커밋>`
    - lane 결과 요약(Workflow 출력 파일): `bun docs/utils/2026-11-30-native-lane-summary.ts <task output>`
    - 번들 조립: `bun scripts/package-native.ts`
    - fork 상류 대조와 lockfile 직접 의존 목록: `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`, `bun docs/utils/2026-12-03-native-lockfile-direct-deps.mjs`, rhwp는 `bun docs/utils/2026-12-03-native-vendor-rhwp-upstream-diff.ts <상류를 푼 폴더>`
    - 취약점 DB 대조(네트워크 필요, `cargo-audit` 설치됨): `bash docs/utils/2026-12-03-native-cargo-audit.sh <출력 폴더>` → `bun docs/utils/2026-12-03-native-cargo-audit-summary.ts <출력 폴더>`
    - 루트 workspace: `cargo fmt --manifest-path Cargo.toml --all -- --check`, `cargo clippy --manifest-path Cargo.toml --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --manifest-path Cargo.toml --workspace --no-fail-fast --locked --offline`
    - TS: `bun run typecheck`, `bun run lint`, `bun run format:check`, `bun run test`, `bun run typecheck:e2e`
- 앱 실행(사용자): `./start.sh`(격리 데이터 `/private/tmp/taide-checksheet/data`), `--release`, `--no-build`, `--log <이름>`, `--real-data`, `--fallback <영역>`.
- `/usr/local/bin/taide`는 지금 설치된 Tauri 앱(`/Applications/TAIDE.app`)의 CLI를 가리키는 symlink입니다.
- 주간 한도(관측, 2026-12-04 00:30경): 작업자 실행이 "weekly limit, resets Dec 8 at 10am (Asia/Seoul)"로 거절됐습니다. 5시간 한도와 달리 workflow가 기다렸다 다시 돌지 않고 남은 단계를 실패로 끝냅니다. 재설정 뒤 `resumeFromRunId`로 다시 실행해야 합니다.
- 사용 한도(관측): lane 4개를 동시에 약 4시간 돌리면 5시간 한도에 닿았고, 풀릴 때까지 3~4시간 멈췄습니다. Workflow 도구로 실행한 lane은 한도가 풀리면 중단된 단계부터 스스로 다시 실행됐습니다(2026-12-03에 세 번).
- CI: `.github/workflows/ci.yml`에 `to_rust_native` push와 `workflow_dispatch`를 추가했습니다(`072a3010`). job `native`가 `workflow_dispatch` run 47314871119로 실행 중입니다(2026-12-04 10:19 UTC 시작). 게이트 스크립트는 G1에 맞춰 terminal `--workspace`·shared `-p taide-model`로 갱신했습니다(`a9f490ad`).
- 모델 가용성(2026-12-04): Anthropic 크레딧 소진으로 Opus/Sonnet 작업자 실행이 실패했습니다. 사용자 지시로 이후 모든 작업자 구현·수정·리뷰 모델은 `ollama-cloud/deepseek-v4.1-flash:1017#max`만 사용합니다. 리뷰는 같은 모델의 새 세션으로 하고, 다른 모델로 자동 전환하지 않습니다(`docs/acknowledge/2026-12-04-native-model-selection.md`).

## 8. 다음 세션 TODO (우선순위 순)

1. 원격 브라우저 클라이언트: 9개 lane과 gap 배치(E3C 검색 실행·D5B 인라인 편집·F2C Git 잔여·G3B hook/IDE)를 메인에 병합했고 `gate-1204j` 23단계가 모두 0으로 통과했습니다. push 뒤 CI native job 최종 실행을 확인합니다.
2. 사용자 실기: 통합 체크리스트 `docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md`의 U-1~U-H2를 확인하고, 실패 항목마다 수정 또는 차이를 각 lane QA에 기록합니다. D8 PDF (가)가 실패하면 (나)/(다)를 결정합니다.
3. 갱신(2026-12-13): 31-B2는 partial입니다. 아래의 CI green은 게이트가 앱 검사 실패를 다시 돌려 통과시키던 때의 결과였고, `fix-desktop` lane이 그 재시도를 없애고 CI 통과용으로 지웠던 단언을 되살렸습니다. 남은 조건은 재시도 없는 게이트로 CI `native` job이 한 번 통과하는 것입니다(`docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md`). 이전 기록: 31-B2는 complete입니다. 로컬 `gate-1204i`·`gate-1204j` 23단계 0과 CI run 47355170383(frontend·native·rust success)을 확보했습니다. 앱 검사 3건은 설정·문서 스냅샷 기반으로 격리했고, frontend perf gate 누수와 `package-native.ts` 포맷도 수정했습니다. 기록은 `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md` 8절입니다.
4. 서명·공증: `release.yml`의 기존 secrets를 쓰는 `native` job을 추가하고 workflow_dispatch(run 47365104201)로 실제 검증했습니다. `code signing: enabled (Developer ID Application: HYUNSEOK BYUN …)`, `notarization: enabled`, `notarytool submit` 성공, `stapler` 성공, `taide-native` 48.9MB artifact를 확인했습니다. 태그 release에서 같은 job이 `TAIDE-native.zip`을 릴리스 자산으로 올립니다. 사용자는 secrets와 태그 release만 확인하면 됩니다. `LSMinimumSystemVersion` 11.0은 `docs/acknowledge/2026-12-03-native-release-bundle.md`를 따릅니다.
5. 배치 32(기본 앱 전환과 beta. beta는 원격 접속 없이 시작, 2026-12-04 결정), 배치 33(TS·Tauri·Monaco·xterm 제거와 `src-tauri/tests`의 계약 검사 이전. 원격 클라이언트 lane 9개가 선행 조건).

gate-b4는 2026-12-04에 마감했습니다(lane `61e9343d`, 병합 `2143e41a`, 게이트 `gate-1204d`). 31-B4의 실제 release 측정·판정은 사용자 실기로 남아 partial입니다.

31-B4의 측정 절차는 `docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md`입니다. 사용자가 두 앱 release를 같은 날 같은 fixture로 재고, native-latency 3회·snapshot/log 7회씩을 모아 `bun docs/utils/2026-12-04-native-gate-b4-verdict.ts`로 판정합니다. 팔레트는 수동 비교, 터미널 입력 유실은 수동 N-9입니다.

남은 lane 수(2026-12-04): 원격 클라이언트 코드 lane 0(9개 모두 병합·gate-1204j 통과). 남은 것은 사용자 실기(U-1~U-H2), 31-B4 측정, D8 PDF 판정, 서명·공증, 배치 32(beta)·배치 33(TS 제거). lane target은 모두 회수했고 worktree·branch는 감사용으로 남겨 두었습니다.

남은 테스트 부채는 각 lane QA 문서의 "테스트 부채" 절에 있습니다. 눈에 띄는 것: `organizeImportsOnSave`·`fixAllOnSave` 설정값이 저장 동작으로 가는 App 검사, 보조 창 card 토큰 App 검사, 충돌 비교 대화상자 틀 조각의 panic App 검사, 말풍선의 ClaudeDiff·파일 이력·충돌 비교 호스트별 App 검사, 프로젝트 편집기 영역 전체 실패 때 pane 안 git 대화상자의 닫힘 전환(약 100ms). 2026-12-04 `gate-1204a`에서 앱 검사 2건(`search_panel_tests` 보조 창 검색, `startup_tests` F4 아웃라인)이 부하 시 10초 대기 시간 초과로 실패했고 재현되지 않았습니다(B2 QA 11절). followups-5 리뷰의 비차단 항목(italic 셀 font parse 캐시, ExplorerSplit slot 재사용, completion-tab snippet/Shift+Tab 칸, editor-41 word fallback, drag 회귀 판별력, 시각 상수화)은 `2026-12-04-native-lane-followups-5-review.md`에 있습니다. gate-b4 리뷰의 비차단 항목(실제 App 터미널 양성 검사 없음, 입력 유실 수동, Pending retry/wheel→Key/5초 pending/queue-arrive 경합, 팔레트 수동 판정, local-spans off 250ms)은 `2026-12-03-native-gate-b4-instrumentation.md` 6·8절에 있습니다.

## 9. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드. 어떤 실행 환경·모델에서도 같은 품질을 내기 위한 역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법, 체크리스트 |
| `docs/PROCESS.md` | 현재 상태 요약, 체크리스트, 2026-11-09 이후 진행 기록 |
| `docs/memory/2026-10-28-native-lane-operations.md` | lane 운영 정본. 8절이 실행 환경과 무관한 lane 절차, 6·7절이 운영에서 확인한 것 |
| `docs/utils/2026-12-03-native-lanes/` | lane 지시문 원본(`<lane>.json`, 공통 지시 `*-common-note.md`)과 작업자 지시문 전문(`prompts/<lane>.md`) |
| `docs/acknowledge/2026-12-03-native-*.md` | 2026-12-03의 사용자 지시와 메인 채택 결정(세션 지시, fork 위치, 재감사, clippy, 번들, 원격 클라이언트, 미래 version 파일 정책, 성능 게이트 판정 기준, 완성 목록의 Tab) |
| `docs/acknowledge/2026-11-30-native-*.md`, `2026-12-01-native-*.md` | 그 전의 결정(workflow 정책, 사용자 결정 8건, 장애 경계 단계, TS 서비스 엔진, 휴지통 포트, shell-15, 편집기 기본 기능) |
| `docs/handoff/native-completion/00-README.md` | 전환 인수인계 묶음의 입구. 1절 0번이 최신 사실이고 다른 문서보다 우선 |
| `docs/handoff/native-completion/03-architecture.md`, `04-rules-and-conventions.md` | native 코드 구조, 코드·검사 규칙 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 배치 31~33 절차와 진입 조건. 각 절 끝의 "갱신(2026-12-03)" 줄이 현재 상태 |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`(+`.json`) | 재감사 결과와 행별 근거 |
| `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` | 자동 검사 전체의 실행 결과와 남은 단계 |
| `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md` | 번들 조립과 검증, entitlements 근거 |
| `docs/quality-assurance/2026-12-03-native-gate-b5-security.md` | 보안 항목별 검사 근거 표, fork 상류 대조, 로그 검토, 남은 것 |
| `docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md` | 데이터·rollback 호환 검사, native 전용 파일·필드 표, 실기 왕복 절차(6절) |
| `docs/quality-assurance/2026-12-03-native-lane-*.md` | 2026-12-03 lane별 QA(원본 근거, 구현, 검증, 테스트 부채) |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | 사용자 실기 체크시트 |
| `docs/quality-assurance/2026-12-01-native-agent-run-permissions.md` | 에이전트가 GUI 없이 실행한 확인과 남은 확인 |
| `docs/bug/2026-12-03-hot-exit-mirror-temp-sibling.md` | mirror 임시 파일 결함의 증상·원인·해결 |
| `docs/bug/2026-12-03-font-picker-test-zoom-wait.md` | 부하 중 실패한 글꼴 picker 검사의 원인과 수정 |
| `docs/research/2026-10-28-native-lane-seams.md` | 영역별 상태·경계 지도. 2.7절에 31-A1 뒤 남은 편집기 구간 |
| `docs/architecture.md` | Tauri 앱 기준의 전체 구조(원본 쪽 정본) |
| `native/vendor/README.md` | vendored fork 목록과 규칙 |
