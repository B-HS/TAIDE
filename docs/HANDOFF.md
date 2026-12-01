# HANDOFF — 2026-12-01 세션 종료 시점

> 최종 갱신일: 2026-12-01 · 브랜치 `to_rust_native`(`origin/to_rust_native`와 동일, 작업 트리 깨끗)
> 이 문서는 새 세션의 입구입니다. 여기서 현재 상태와 다음 작업을 확인하고, 세부는 가리키는 문서를 읽습니다. 이전 HANDOFF(2026-10-09 스냅샷)는 Git 이력에 있습니다.

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다. 목표는 원본 TS 화면·상태·상호작용을 그대로 재현한 native 앱으로 바꾼 뒤 TS·Tauri·Monaco·xterm 코드를 제거하는 것입니다.

## 2. 현재 상태

- 기능표(`docs/quality-assurance/2026-10-09-native-function-matrix.md`) 행 직접 집계: complete 584 / 분모 590 (99.0%). 세는 명령은 `bun docs/utils/2026-11-30-native-matrix-count.ts`(영역별 표는 `--areas`).
- 미완료 6행

| 행 | 상태 | 남은 것 |
| --- | --- | --- |
| shell-12, commands-ui-82 (같은 기능: 장애 경계) | partial | Diff·ClaudeDiff 탭 내용과 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 주변 chrome을 경계 안으로. 근거 `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 7.1절 |
| editor-95 (커서 위치 안내 말풍선) | partial | git diff 보기와 peek 미리보기 편집기 연결, 기존 코드 동작 말풍선을 새 위젯으로 통합, aria alert. 근거 `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-message-bubble.md` 4·7절 |
| terminal-agent-19, preview-14, preview-15 | partial | 사용자 실기 결과로 판정(체크시트 C·D절) |

- 마지막 병합 게이트 결과와 커밋은 `docs/PROCESS.md` 맨 위 절에 있습니다.
- 실행 중인 workflow와 lane worktree는 없습니다. `/Users/hyunseokbyun/development/TAIDE-lanes/`에는 게이트 로그(`logs/`)만 남아 있습니다.

## 3. 다음 작업 (이 순서)

사용자가 2026-12-01에 "지금 도는 workflow 3개까지만 하고 문서를 최신으로 맞춘 뒤 끝낸다, 이후 작업은 나중에"라고 정했습니다. 아래는 시작하지 않은 일입니다.

1. 사용자 실기: `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(A~N절, Q절, O절, R절). 사용자가 직접 앱을 켜서 확인하고 실패·건너뜀 항목만 알려 줍니다. 결과를 받으면 실기 3행과 31-B3·B4 판정을 갱신하고, 해당 절 전후에 실행할 확인 6건(`docs/quality-assurance/2026-12-01-native-agent-run-permissions.md` 2절)을 실행합니다.
2. 남은 기능 3행: 장애 경계의 남은 그리기 지점(boundary-3 lane 분량)과 editor-95의 남은 연결(lane 1개 분량). 두 작업은 같은 편집기 코드를 고치므로 한 lane에서 직렬로 하거나 차례로 병합합니다.
3. 배치 31(구조 정리와 출시 전 게이트, `docs/handoff/native-completion/20-gates-31-33.md` 1절): 31-A1 편집기 상태를 `domains/editor.rs`로 이동(루트 구조체에 필드 110개가 남아 있음), 31-A3 검사 복제 제거(`include!` 83곳), 31-A4 vendored fork 정리, 31-A5 native workspace 통합과 CI 편입, 31-B1·B2·B5 자동 게이트, 31-B3·B4 실기·성능 판정, 31-B6 패키징·서명·공증, 31-B7 데이터·rollback 호환.
4. 배치 32(기본 앱 전환과 beta), 배치 33(TS·Tauri·Monaco·xterm 제거). 각 진입 조건이 채워진 뒤에만 진행합니다.

## 4. 사용자 결정 (다시 묻지 않습니다)

- 2026-11-30: 설계·범위 결정은 원본 TAIDE를 확인해 추천안으로 자동 진행하고, 고도화 여지가 있으면 확장 설계로 구현합니다. 채택 내용은 `docs/PROCESS.md`의 "메인 채택" 줄과 각 lane QA 문서에 있습니다.
- 2026-12-01 결정 8건과 추가 지시: `docs/acknowledge/2026-12-01-native-user-decisions.md`. 요지는 실기는 사용자가 직접(에이전트는 GUI를 띄우지 않음), P01~P15 실행 전부 허용, shell-15는 Tauri와 같은 경로로 구현, 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계(P24~P26)는 게이트 통과 뒤 위임, 휴지통 R1 종결입니다.
- workflow 정책: `docs/acknowledge/2026-11-30-native-workflow-policy.md`. 메인 세션은 분해·병합·게이트·Git만 하고, 작업자는 Workflow 도구로만 실행하며(구현·수정 opus·xhigh, 리뷰 sonnet·xhigh), 서브에이전트(Agent 도구)는 쓰지 않고, 동시 lane은 4개까지입니다.
- 아직 정해지지 않은 것(해당 단계에 들어갈 때 묻습니다): beta 기간과 대상, GPU 장치 손실 대응 범위, 성능 게이트의 측정 횟수·통계 기준, 번들 identifier와 번들 생성 방식.

## 5. 운영 방법

- lane 운영 정본: `docs/memory/2026-10-28-native-lane-operations.md`(6절이 2026-11-30~12-01에 확인한 내용: 한도 재개, 게이트 판정, 회수 절차).
- lane script: `docs/utils/2026-11-09-native-lane-workflow.js`. args 형태는 `{base, date, lanes, lane:{key, root, target, docs, specs, note, bundles}}`이고 2026-12-01에 쓴 args는 `docs/PROCESS.md`의 run ID와 각 lane QA 문서로 확인할 수 있습니다.
- lane 준비: `git worktree add -b lane/<이름> /Users/hyunseokbyun/development/TAIDE-lanes/<이름> <기준 커밋>`, target은 메인 target(`experiments/native-shell-spike/target`)의 `debug`·`wasm32-unknown-unknown`·`CACHEDIR.TAG`를 `cp -c -R`로 복제.
- 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`. 통과 뒤에만 푸시합니다. 부하 중 실패는 단독으로 다시 실행해 판정합니다.
- lane 결과 요약: `bun docs/utils/2026-11-30-native-lane-summary.ts <task output 파일>`.
- 앱 실행(사용자): 저장소 루트의 `./start.sh`(격리 데이터로 빌드·실행, `--help` 참고).

## 6. 주의

- `--data-dir` 없이 native 실행 파일을 켜면 실제 사용자 데이터(`~/Library/Application Support/net.gumyo.taide`)와 실제 Keychain(`net.gumyo.taide`)을 씁니다(2026-12-01 shell-15). 검사·개발·캡처 실행은 `--data-dir <절대 격리 경로>`를 첫 인자로 줍니다.
- 에이전트는 GUI를 띄우지 않고 합성 OS 입력을 보내지 않습니다. `.env`·`secrets/`·키 파일은 읽지도 쓰지도 출력하지도 않습니다.
- 보호 대상: `experiments/native-shell-spike/target/TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`을 지우거나 덮어쓰지 않습니다(`package-spike.sh` 실행 금지, target 정리는 `cargo clean --profile dev`).
- 동결 `native/taide-remote-web`의 소스는 바꾸지 않습니다. UI crate나 `taide-model`을 바꾸면 Wasm check로 컴파일만 확인합니다.
- 툴체인은 rustup stable(cargo 1.100)입니다. 테스트 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다.
- Git: Conventional Commits(type 영어, 설명 한국어), AI 트레일러 금지, force push 금지, 메인 트리에서는 파일을 지정해 스테이징합니다.

## 7. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/PROCESS.md` | 현재 작업 상태와 2026-11-09 이후 진행 기록(그 전 기록은 `docs/history/2026-12-01-process-archive-to-native-batch-24.md`) |
| `docs/handoff/native-completion/00-README.md` | 전환 인수인계 묶음의 입구. 1절 0번이 최신 사실 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 배치 31~33 절차 |
| `docs/handoff/native-completion/30-pending-permissions.md` | 허락 항목. 머리의 2026-12-01 갱신이 표보다 우선 |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | 사용자 실기 체크시트 |
| `docs/quality-assurance/2026-12-01-native-lane-*.md` | 2026-12-01 lane별 QA(원본 근거, 구현, 검증, 테스트 부채) |
| `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` | 게이트를 흔들던 검사의 원인과 수정, 남은 테스트 부채 |
