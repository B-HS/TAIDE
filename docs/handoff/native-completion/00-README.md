# TAIDE Rust-native 전환 인수인계 문서 (입구)

> 최종 갱신일: 2026-12-03 (브랜치 `to_rust_native`, 1절 0번만 갱신)
> 이 폴더는 남은 전환 작업을 처음 보는 AI 모델이 끝까지 구현할 수 있도록 만든 인수인계 묶음입니다. 이 파일을 먼저 읽고, 아래 "읽는 순서"를 따르십시오.

## 1. 이 문서들보다 우선하는 최신 사실

다른 문서는 2026-11-03~04에 영역별로 병렬 작성됐습니다. 작성 중에 아래 일이 끝났으므로, 다른 문서와 이 절이 다르면 **이 절이 맞습니다**.

- **2026-12-13 갱신(이 절의 모든 번호보다 우선)**: 2026-12-04 이후 저가 모델이 구현한 구간을 독립 검토한 결과 원격 브라우저 클라이언트(`native/taide-remote-web`)의 핵심 기능이 진입점에서 동작하지 않았고, 수정 lane을 차수별로 진행 중입니다. remote-web은 더 이상 동결이 아니며 수정 lane(`rw-fix-*`)이 고칩니다. 병합 게이트는 앱 검사를 다시 돌려 통과시키지 않고(24단계), 작업자 모델은 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다. 현재 상태와 다음 할 일은 `docs/HANDOFF.md`(2026-12-13 스냅샷), 검토 결과는 `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`, 수정 계획은 `docs/utils/2026-12-13-native-fix-lanes/plan.json`입니다.

0. **2026-12-04 갱신(아래 1~3번보다 우선)**: 일하는 방법은 `docs/GUIDE.md`, 현재 상태는 `docs/HANDOFF.md`와 `docs/PROCESS.md` 맨 위 절이 정본입니다. 요지는 다음과 같습니다.
    - 진척(2026-12-03): 기능표 행 직접 집계 complete 587 / 분모 591(99.3%), 미완료 4행(실기 3행 terminal-agent-19·preview-14·15, 2026-12-03에 새로 등록한 terminal-agent-79 터미널 굵은·기울임 글꼴). shell-57(탐색기 분리선으로 접기·펼치기)은 같은 날 complete가 됐습니다. 2026-12-03에 complete 584행 전부를 재감사해 근거가 부족한 57행을 내렸다가 56행을 검사 보강과 구현으로 닫았습니다(`docs/quality-assurance/2026-12-03-native-gate-b1-matrix-audit.md`). 세는 명령은 `bun docs/utils/2026-11-30-native-matrix-count.ts`(영역별 표는 `--areas`)입니다. 장애 경계(shell-12·commands-ui-82)와 안내 말풍선(editor-95)은 complete입니다.
    - 배치 31 상태(2026-12-03 밤): 31-A1(편집기 상태 이동, 절차 7 추출 제외)·A2(장애 경계)·A3·A4·A5 완료, 31-B1 완료, 31-B2는 native clippy 편입과 루트 workspace 전체 테스트 재실행이 남음, 31-B5는 자동 부분 완료(취약점 DB 대조와 rhwp 상류 대조가 사용자 답 대기), 31-B6은 로컬 조립까지 완료(원격 자산과 Developer ID 서명·공증이 남음), 31-B7은 자동 검사 완료(실제 앱 왕복은 실기), 31-B3·B4는 사용자 실기 대기. 실행 중인 lane은 없습니다. `20-gates-31-33.md` 각 절 끝의 "갱신(2026-12-03)" 줄이 그 절의 현재 상태입니다.
    - lane 실행 방법(2026-12-03): 실행 환경과 무관한 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절, 지시문 원본과 작업자 지시문 전문은 `docs/utils/2026-12-03-native-lanes/`에 있습니다. `05-process-and-gates.md`의 lane 절차 설명과 다르면 위 운영 문서 8절이 맞습니다.
    - 원격 브라우저 클라이언트(2026-12-03): 동결 `native/taide-remote-web`에 제품용 웹 진입점이 없어 native 번들에 원격 자산이 들어가지 않습니다. 배치 31 자동 부분 뒤 조사 lane → 구현 lane으로 동결을 풀고, 배치 33의 선행 조건입니다(`docs/acknowledge/2026-12-03-native-remote-web-plan.md`).
    - 자동 검사 범위(2026-12-03): 병합 게이트 밖의 검사도 통과 상태로 맞췄습니다(루트 workspace `cargo fmt`·`clippy`·`test`, TS `typecheck`·`lint`·`format:check`·`test`·`typecheck:e2e`, remote-web `--features inspection`). ESLint와 prettier는 `native/`·`experiments/`를 대상에서 뺐습니다. native clippy 경고 약 300건은 전용 lane 대기 중입니다(`docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`).
    - 실행 파일 주의: 2026-12-01 shell-15 병합 뒤 `--data-dir` 없이 native 실행 파일을 켜면 실제 사용자 데이터와 실제 Keychain을 씁니다. 검사·개발 실행은 `--data-dir <절대 격리 경로>`를 첫 인자로 주거나 저장소 루트의 `./start.sh`를 씁니다. 아래 문서들의 "`--data-dir`가 없으면 거부" 설명은 낡았습니다.
    - 사용자 실기: 사용자가 직접 앱을 켜서 합니다. 체크시트는 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(2026-12-03에 S절·T절 추가)이고 에이전트는 GUI를 띄우지 않습니다.
    - 툴체인: rustup stable이 cargo 1.100.0입니다. 테스트 실행 파일이 `debug/build/<crate>/<hash>/out`에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock은 `crate::lsp_mock::path()`(앱 lib 검사)와 `tests/support/lsp-mock.rs`(통합 검사)로 찾습니다.
    - 휴지통: 휴지통 이동이 주입 포트 `taide_infra::trash::Trash`로 분리됐고 검사는 `DirectoryTrash`(임시 디렉터리)를 씁니다. 아래 2번의 "실행 금지" 검사 7개는 이제 사용자 휴지통을 쓰지 않으며 게이트 script의 `--skip`도 없어졌습니다. 제품 진입점만 `SystemTrash`를 씁니다.
    - 게이트: `docs/utils/2026-11-03-native-merge-gate.sh`에 단계별 제한 시간, 앱 `--features inspection` 전용 검사(`emmet_tests`·`sticky_definition_tests`) 단계, 공용 crate(taide-infra·file·git) 단계가 추가됐습니다. 지난 게이트의 정지 2건과 `editor_fonts` 실패는 고쳐졌습니다(`docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md`). 2026-12-01에 게이트를 흔들던 검사 3건(AI 인라인 수락, 아웃라인, `taide-infra` PTY)의 원인도 고쳤습니다(같은 문서 6절, `2026-12-01-native-lane-followups-2-*.md`).
    - 결정: 2026-11-30 사용자 지시로 설계·범위 결정은 원본을 확인해 추천안으로 진행합니다. 채택 내용은 `docs/PROCESS.md`의 "메인 채택" 줄과 각 lane QA 문서에 있습니다. TS/JS 내장 언어 서비스 엔진은 시스템 JavaScriptCore입니다(`docs/research/2026-11-30-native-typescript-service-jsc-spike.md`). `06-decisions.md` 9절과 `30-pending-permissions.md`의 P16·P18·P20, 4절 표의 해당 행은 이 결정으로 해소됐습니다.
    - 2026-12-01 사용자 결정 8건(`docs/acknowledge/2026-12-01-native-user-decisions.md`): 실기는 사용자가 직접, P01~P15 실행 전부 허용(GUI가 필요한 것은 체크시트, 나머지는 에이전트), shell-15는 Tauri와 같은 데이터 경로·Keychain 서비스명으로 구현(완료), 장애 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계(서명·기본 앱 전환·TS/Tauri 제거)는 게이트 통과 뒤 위임, 휴지통 R1 종결. `30-pending-permissions.md` 머리의 2026-12-01 갱신이 그 문서의 표보다 우선합니다.
    - 보호 번들(2026-12-03 확인): `experiments/native-shell-spike/target/TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`은 지금 디스크에 없습니다(그 `target` 디렉터리 생성 시각 2026-11-30 08:02, 지운 기록 없음). 아래 문서들의 "같은 디렉터리에 있음" 설명은 낡았고, `package-spike.sh`를 실행하지 않는 규칙은 그대로입니다.
    - fork 위치(2026-12-03, 배치 31-A4): vendored fork 8개는 모두 `native/vendor/<폴더>`에 있고 목록은 `native/vendor/README.md`입니다. LSP mock 소스는 `native/taide-native-app/examples/native-lsp-mock.rs`입니다. 아래 문서들의 `experiments/*/vendor`, `native/taide-native-app/vendor`, `native/taide-native-terminal/vendor` 경로는 낡았습니다.
    - workflow 정책: `docs/acknowledge/2026-11-30-native-workflow-policy.md`. lane worktree는 병합 뒤 회수하므로 `/Users/hyunseokbyun/development/TAIDE-lanes/` 아래에 남아 있는 것은 실행 중인 lane뿐입니다.

1. **git lane 병합 완료**: `lane/git`은 충돌 해결 뒤 커밋 `f3a5b5d0`으로 `to_rust_native`에 병합·푸시됐습니다.
    - 문서 곳곳의 "`/Users/hyunseokbyun/development/TAIDE-lanes/git`을 읽으라", "병합 중", "병합 뒤 연결 필요" 표현은 낡았습니다. 모든 영역의 기준은 저장소 루트 `/Users/hyunseokbyun/development/TAIDE`입니다.
    - lane worktree(`/Users/hyunseokbyun/development/TAIDE-lanes/*`) 7개가 아직 남아 있고 모두 낡은 커밋(예: `lane/git` `12809797`)입니다. 읽거나 재사용하지 말고, 삭제는 사용자에게 보고한 뒤 사용자가 정합니다.
    - 병합에서 끝난 연결: git-38 → explorer-search-7(탐색기 Git 장식이 `git-cache` status를 받음), git-7(pull/push 결과를 shell `notify_event`로 알림), git-49(IDE diff 요청 수신을 `provider_events::Inbox`의 `Event::IdeDiff`로), 제목줄 branch가 `git-cache` status를 읽음(`title_branch` 모듈 삭제). 근거: `docs/quality-assurance/2026-11-03-native-git-lane-merge.md`.
2. **병합 게이트 휴지통 보호 수정**: `docs/utils/2026-11-03-native-merge-gate.sh`는 커밋 `34fb88d7`부터 실제 macOS 휴지통을 쓰는 검사 3개를 `--skip`합니다. 스크립트를 그대로 쓰면 됩니다. 이 3개 검사는 사용자 허락 없이 절대 실행하지 않습니다.
    - `remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다`
    - `실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다` (`native/taide-native-app/tests/explorer-delete.rs`)
    - `실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다` (`native/taide-native-app/tests/lsp-workspace-worker.rs`)

    루트 workspace 검사 4개도 실제 휴지통을 씁니다. `untracked_파일_discard는_휴지통으로_이동해_워킹트리에서_사라진다`, `tracked와_untracked를_함께_discard해도_각각_처리된다`, `미추적_디렉토리_행은_절대경로로_discard해도_워킹트리에서_사라진다`(`crates/taide-git/src/service.rs`), `링크_개명과_삭제는_원본을_보존한다`(`src-tauri/tests/user-bug-regressions.rs`). 병합 게이트 스크립트는 `native/taide-native-app`만 실행하므로 이 4개를 덮지 않습니다. `cargo test -p taide-git`나 루트 workspace 전체 `cargo test`에는 이 4개 이름을 `--skip`으로 붙입니다.
3. **현재 진척** (`docs/quality-assurance/2026-10-09-native-function-matrix.md` 행을 직접 센 값, 상단 합계 표는 낡았습니다):

| 상태 | 행 |
| --- | ---: |
| complete | 500 |
| partial | 62 |
| unwired | 12 |
| missing | 5 |
| not-applicable | 19 |
| frozen | 1 |
| 합계 | 599 |

기능 분모는 599 − 19 − 1 = 579행이고 완료율은 500/579 = 86.4%입니다. 미완료 79행입니다. 세는 방법은 `01-product-and-goal.md` 3.2절의 awk 명령이며, `git-61` 행은 셀 안의 `\|` 때문에 열이 밀리므로 상태를 따로 확인합니다. `git-61`은 complete이므로 awk 합계 complete 499에 1을 더해 500입니다. awk의 `\` 칸 1건이 이 행입니다.

영역별 미완료: shell 9, editor 9, preview 3, explorer-search 4, terminal-agent 5, git 4, settings 10, commands-ui 35.

## 2. 읽는 순서

| 순서 | 문서 | 언제 |
| --- | --- | --- |
| 1 | `01-product-and-goal.md` | 제품·목표·완료 정의·범위 지도 |
| 2 | `04-rules-and-conventions.md` | 코드·보호·Git 규칙. **구현 전에 반드시** |
| 3 | `02-stack-and-environment.md` | 버전, 빌드·테스트 명령, 알려진 실패 |
| 4 | `03-architecture.md` | 코드 구조와 새 기능을 끝까지 연결하는 실제 예시 |
| 5 | `05-process-and-gates.md` | 작업 절차, 병합, 게이트, 기능표·QA 갱신 |
| 6 | `06-decisions.md` | 이미 정해진 사용자 결정. 다시 묻지 않습니다 |
| 7 | `10`~`16` 중 맡은 영역 | 행별 원본 근거·구현 단계·검사·완료 기준 |
| 8 | `20-gates-31-33.md` | 기능 다음의 구조·실기·출시·제거 게이트 |
| 9 | `30-pending-permissions.md` | 사용자 허락 없이는 하지 않는 일 |

| 영역 문서 | 범위 |
| --- | --- |
| `10-remaining-shell.md` | 창·보조 창·셸 표시·장애 경계·실제 데이터 경로 |
| `11-remaining-editor-preview.md` | 편집기 표시·명령·내장 언어 서비스, 미리보기 |
| `12-remaining-explorer-search.md` | 탐색기·검색 |
| `13-remaining-terminal-agent.md` | 터미널·에이전트·CLI |
| `14-remaining-git.md` | Git |
| `15-remaining-settings.md` | 설정 |
| `16-remaining-commands-ui.md` | 명령·키·팔레트·공용 위젯 (다른 영역 다음에) |

## 3. 바로 시작하는 순서

1. `git -C /Users/hyunseokbyun/development/TAIDE status`가 깨끗한지, `git log --oneline -3`이 `7be1ad14` 이후인지 확인합니다.
2. `docs/PROCESS.md` 맨 위 절(처음 80줄)로 마지막 진행 상태를 확인합니다. 이 파일은 매우 크므로 전체를 읽지 않습니다.
3. 기능표에서 미완료 행을 다시 셉니다(1절 3번과 다르면 그 사이 진행이 있었던 것입니다).
4. 영역을 고르는 기준은 `05-process-and-gates.md`의 lane 절입니다. Workflow 도구가 없거나 단일 에이전트면 lane worktree를 만들지 않고 `/Users/hyunseokbyun/development/TAIDE`(`to_rust_native`)에서 한 영역씩 직렬로 작업합니다. 05의 1.3~3절은 건너뛰고 병합 게이트 절차만 따릅니다. 권장 순서는 explorer-search·git·terminal-agent·preview처럼 남은 행이 적은 영역을 먼저 닫고, settings·shell·editor를 거쳐, 다른 영역 기능에 기대는 commands-ui를 마지막에 합니다.
5. 영역 문서의 행별 절차대로 구현하고, 묶음이 끝날 때마다 병합 게이트를 돌린 뒤 커밋·푸시합니다.
6. 사용자 허락 항목(`30-pending-permissions.md`)을 만나면 구현하지 말고 대체 검사까지만 한 뒤 보류 목록에 남깁니다.

## 4. 이 묶음이 다루지 않는 것

- 기존 Tauri + React 앱의 기능 추가. 전환은 원본 동작을 재현할 뿐 새 기능·새 디자인을 만들지 않습니다.
- 이전 세션 대화 기록. 필요한 결정과 사실은 모두 `06-decisions.md`와 저장소 `docs/`에 있습니다.
