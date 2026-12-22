# HANDOFF — 2026-12-17 새벽 스냅샷 (정지됐던 lane 4개와 새 단축키 11개 병합, CI 단축, lane 하나 정지·하나 미시작)

> 최종 갱신일: 2026-12-22 07:40 · 브랜치 `to_rust_native` · 마지막 게이트는 `gate-1222a`(`b18ad1af`, `fix-desktop-21` 병합 뒤 21단계 통과).
> 갱신(2026-12-22 07:40): 2026-12-21 저녁에 사용자 지시 "이제 이어서 쭉 해봐"로 새 세션이 시작됐습니다. 6절 1~3번은 답을 받았습니다(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 15절). `fix-desktop-21` 은 병합·게이트(`gate-1222a`)·푸시(`b18ad1af`)·회수까지 끝났습니다. 다음은 lane 두 개(`fix-desktop-20`, `fix-frontend-1`)의 실행이고 둘 다 준비돼 있으며, 실행은 사용자가 auto 모드를 벗어나야 합니다(3.2절). CI `frontend` 가 TS 검사 파일 사이의 간섭으로 push 마다 실패하는 중이고 `fix-frontend-1` 이 그 수정입니다(3.3절). 07:50 에 사용자가 인터넷이 곧 끊긴다고 알려 lane 을 띄우지 않고 멈췄습니다(실행 중인 작업 없음, 모두 푸시됨). 이어받는 순서는 8절이고 새 세션 프롬프트는 `docs/handoff/native-completion/90-new-session-prompt.md` 입니다. 아래 본문은 2026-12-17 새벽 스냅샷이고 이 세션에서 바뀐 곳에는 날짜를 적었습니다.
> 갱신(2026-12-22 15:00): TS·Tauri 앱 코드를 저장소에서 제거했습니다(병합 `1988093b`·`da1a7e30`, 게이트 `gate-1222d` 21단계 0, 루트 workspace 2211 통과). 이제 `src/`, `src-tauri/`, `e2e/`, `package.json` 은 없고 원본은 원격 브랜치 `old-taide` 와 worktree `/Users/woka/personal-repo/TAIDE-lanes/old-taide` 에서 봅니다. 아래 본문의 `bun run …`·`src-tauri`·CI `frontend` 설명은 옛 상태입니다. 포장은 `bash scripts/package-native.sh` 입니다. 실행 중인 lane 은 `docs/PROCESS.md` 의 `fix-desktop-22`·`23` 줄에 있습니다.
> 갱신(2026-12-22 13:15): `fix-frontend-1`(병합 `ec0f0336`)과 `fix-desktop-20`(병합 `4e1b6c59`, 게이트 `gate-1222c` 21단계 0)을 마쳤고 CI 는 `7d99643a` 에서 전체 통과했습니다. 기능표는 592 / 604(98.0%)입니다. 사용자 결정으로 beta 와 출시 전 실기 없이 바로 출시하고, 그 전에 TS·Tauri 코드를 모두 제거합니다(`docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, 기존 코드는 원격 브랜치 `old-taide`). 다음 한 걸음은 제거 lane 두 개(`remove-tauri-code`, `remove-tauri-build`)의 실행이고 worktree 와 script 가 준비돼 있습니다(`docs/PROCESS.md` 의 "TS·Tauri 제거 lane 두 개" 줄). 아래 본문 가운데 3.2절의 lane 두 개와 8절 4번은 끝난 일입니다.
> 갱신(2026-12-22 09:25, 기기 변경): 이 시점부터 작업 기기가 `/Users/woka/personal-repo/TAIDE` 입니다(lane 작업 공간 `/Users/woka/personal-repo/TAIDE-lanes/`). 문서에 적힌 `/Users/hyunseokbyun/development/TAIDE` 경로, 그 기기의 `logs/`·캡처·확인용 앱은 이전 기기의 것이고 새 기기에는 없습니다. 사용자 답 "A"(전부 설치하고 두 lane 모두 진행)에 따라 `bun install --frozen-lockfile`, Homebrew `rustup` 1.29.4 와 Rust stable 1.100.1(rustfmt·clippy), `cargo fetch --locked`(루트와 native crate 6개)를 실행했습니다. cargo 는 셸 PATH 에 없으므로 `docs/utils/2026-12-22-native-lane-machine-note.md` 의 `env PATH=…` 를 앞에 붙입니다. lane 실행 script 생성기는 지시문의 이전 기기 경로를 지금 저장소 위치로 바꾸고, `TAIDE_LANE_MACHINE_NOTE=<기기 메모 파일>` 을 주면 그 글을 lane 예외 규칙에 더합니다. 새 기기용 작업자 지시문 전문은 `target/<lane>.prompts.md`(git 이 무시)에 만들고, 저장소의 `prompts/` 는 이전 기기 경로 그대로 둡니다.
> 멈춘 이유: 사용자 지시(2026-12-16 23:45 "지금 1시간 30분 넘게도는 lane을 마지막으로 나머지 workflow는 끄고 멈춰"). 그때 돌던 `fix-desktop-19` 만 끝까지 두어 병합했고, `fix-desktop-21` 은 실행 15분 만에 정지했으며 `fix-desktop-20` 은 시작하지 않았습니다. 새 세션 프롬프트는 `docs/handoff/native-completion/90-new-session-prompt.md` 입니다.
> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"는 `docs/GUIDE.md`이고, 어떤 실행 환경과 모델로 이어받든 그 문서를 먼저 읽습니다.
> 이전 HANDOFF는 git에 있습니다: 2026-12-16 새벽 스냅샷(2026-12-14~15 의 완료 표와 결정 표 전문)은 `git show 77440f98:docs/HANDOFF.md`, 2026-12-13 스냅샷은 `git show bd7c1390:docs/HANDOFF.md`, 2026-12-04 스냅샷(배치 31 게이트, 메인 채택 결정 표, 시도했다가 버린 것 목록)은 `git show a6f3c010:docs/HANDOFF.md`.
> 유효한 상위 지시(2026-12-14 사용자): "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현". native 원격은 같은 날 삭제 결정. 원문은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md`, `docs/acknowledge/2026-12-14-native-remote-removal.md`입니다.

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`, 이 문서, `docs/PROCESS.md`의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절 가운데 "새 세션" 줄 아래(2026-12-16 저녁~17 새벽), `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 9~14절을 읽습니다.
2. 실제 상태를 확인합니다. 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`(깨끗해야 함), `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - 남아 있어야 하는 worktree는 정지된 `fix-desktop-21` 하나입니다(3.2절). 새 파일 두 개만 있고 코드 변경은 없습니다.
    - `bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote`(이 문서 기준: 630행, complete 588, partial 16, not-applicable 26)
    - `gh run list --branch to_rust_native --limit 3` 과 `gh run view <id> --json jobs`(CI 구조는 7절. `native` 는 묶음 4개의 job)
    - `pgrep -fl taide-native-app`: 확인용 앱이 떠 있으면 그대로 둡니다(7절).
3. 사용자에게 한 번에 모아 선택형으로 묻습니다(6절의 1~3번). 답을 기다리는 동안 답과 무관한 일은 진행합니다.
4. 8절의 TODO를 위에서부터 진행합니다.

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다. native 앱에는 원격 접속 기능이 없습니다(2026-12-14 사용자 결정으로 삭제).

## 2. 현재 목표

- 최종 목표는 그대로입니다: 원본 TS 화면·상태·상호작용을 재현한 native 앱으로 전환하고, 게이트와 beta를 거친 뒤 TS·Tauri·Monaco·xterm 코드를 제거합니다(`docs/handoff/native-completion/01-product-and-goal.md`, `20-gates-31-33.md`). 예외는 원격 접속 기능과, 사용자가 정한 "원본과 다름" 항목들입니다(4절).
- 가장 가까운 목표: 재시도 없는 게이트로 CI `native` 가 안정적으로 통과하는 것(31-B2)은 2026-12-22 에 채웠습니다(run 50915099723, 50934457532). 지금은 CI `frontend` 를 깨는 TS 검사 1건(`fix-frontend-1`)과 남은 원본 대조 항목(`fix-desktop-20`)이 다음 목표입니다.
- 지금까지 얻은 결론: 자동 검사가 모두 통과해도 화면 배치와 클릭, 느린 기기에서의 순서 경합은 잡히지 않습니다. 사용자가 띄워 둔 빌드를 직접 써 보며 알려 주는 방식이 화면 결함을 가장 잘 잡았습니다.

## 3. 완료 / 진행 중 / 미착수

### 3.1 완료 (2026-12-16 저녁 ~ 2026-12-17 새벽 세션)

2026-12-14~15 의 완료 항목은 이전 HANDOFF 3.1절(`git show 77440f98:docs/HANDOFF.md`)과 `docs/PROCESS.md`에 있습니다.

| 묶음 | 내용 | 커밋 | 근거 문서 |
| --- | --- | --- | --- |
| 계약 manifest | AI provider 로 바뀐 생성 바인딩의 해시를 IPC 계약 manifest 에 반영(CI `rust` 실패 원인) | `eb65d442` | `docs/bug/2026-12-16-ipc-contract-manifest-bindings-hash.md` |
| `fix-desktop-18` | CI `native` 실패 4건의 원인: 오류 화면 stack 글이 가로 가운데로 놓여 줄 머리가 잘리던 제품 결함, 버튼 훑기 측정이 잘린 글의 전체 rect 를 재던 검사 결함 | lane `c64f7560`, 병합 `51d3e685` | `2026-12-16-native-lane-fix-desktop-18-fallback-stack.md`, `docs/bug/2026-12-16-native-error-boundary-stack.md`, `-ui-test-build-dependent-measure.md` |
| `fix-desktop-17` | 버튼 훑기의 남은 화면, 원본이 사라진 초안의 안내 띠, 가운데 안내 화면(적재 중 spinner 제거, rail fallback 글의 줄바꿈과 한글 잘림), 기본 스크롤 막대의 남은 적용처. 남은 화면 훑기와 일부 측정은 partial | lane `5c37abe9`, 병합 `d9eb9a5d` | `2026-12-16-native-lane-fix-desktop-17-button-sweep.md`, `-centered-states.md`, `-scrollbars.md`, `docs/bug/2026-12-16-native-button-*.md`·`-centered-*.md`·`-default-scrollbar-rest.md` |
| `fix-desktop-16` | 우클릭 메뉴의 여닫는 동작(macOS 에서 누를 때 열림, 밖 누름에 닫힘, 다시 열기, 편집기 고정 줄 메뉴 포함), 분할선의 놓은 뒤 색(user-17)과 놓은 자리 유지·누름 초점, 헤더를 자기 slot 에 놓으면 무동작, 겹침 위젯 손잡이 커서, ⌃⌘I 수식 키, 보조 창 단축키 43행. 쓰이지 않는 메뉴 아이콘 SVG 17개 삭제(`aefe7b3d`) | lane `9d65b43c`, 병합 `df610f12` | `2026-12-16-native-lane-fix-desktop-16-menus.md`, `-slot-drag.md`, `-cursors-keys.md`, `docs/bug/2026-12-16-native-menu-*.md`, `-divider-release-color.md` |
| `fix-desktop-11` | 내장 TS 검사 흔들림의 주원인(검사마다 엔진을 띄워 엔진 여러 개가 CPU 를 나눔)을 차례 잠금으로 해소, F8 강조 지연 단언과 복원 순서 단언 보강, 재발하지 않은 5건에 진단 값. 제품 동작 변경 없음 | lane `45950a7f`, 병합 `f29a8538` | `2026-12-16-native-lane-fix-desktop-11-typescript.md`, `-remaining.md`, `docs/bug/2026-12-16-native-app-test-flake-*.md` |
| `fix-desktop-19` | 새 단축키 11개와 명령(원본에 없음, 사용자 지시): ⌥Z 줄 바꿈, ⇧⌘M 문제 보기, ⌘J 패널, ⌘N 새 파일, ⇧⌘S 다른 이름으로 저장, ⌥⌘S 모두 저장, ⇧⌘N 새 창, ⇧⌘W 창 닫기, ⌃⌘F 전체 화면, ⌘K ⇧Enter 탭 고정, ⌃-·⌃⇧- 뒤로·앞으로(위치 이력). 기능표 새 행 commands-ui-105~115 | lane `54d18847`, 병합 `1f8777ad` | `2026-12-16-native-lane-fix-desktop-19-registry-view.md`, `-files.md`, `-windows-tabs.md`, `-navigation.md`, `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md` |
| CI 단축 | 문서 전용 변경은 `rust`·`native` 건너뜀, `native` 를 묶음 4개 병렬 job 으로, registry 의존성 캐시. `native` 36~43분 → 16분. 캐시가 바뀐 저장소 안 crate 를 다시 빌드하지 않을 수 있던 결함을 같은 밤에 찾아 고침 | `1f7ed974`, `52886dab`, `273019b0`, `e281350b` | `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md`, `docs/bug/2026-12-16-ci-target-cache-stale-local-crates.md` |
| `fix-desktop-21`(2026-12-21~22) | 앱 검사의 대기 반복 174곳이 쉬지 않고 돌던 것을 공용 도우미(`tests/support/idle-step.rs`, 다시 그리기 요청·요청 지연·상한 10 ms 가운데 가장 이른 때 깨어남)로 교체. CPU 는 6.6~8.9% 줄고 실행 시간은 같음(대기 반복은 앱 lib CPU 의 약 7~9%뿐이라 이 변경만으로 CI 시간 초과가 없어진다고 보지 않음). CI 에서 두 번 실패한 탐색기 '터미널에서 열기' 검사는 한순간만 참인 대기 조건을 고침. 제품 코드 변경 없음 | lane `5cf6e5ff`, 병합 `b18ad1af`, 게이트 `gate-1222a` | `2026-12-17-native-lane-fix-desktop-21-idle-step.md`, `-apply-rest.md`, `docs/bug/2026-12-17-native-app-test-wait-busy-spin.md`, 메인 결정은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 16절 |

게이트: `gate-1217a`(`1f8777ad`, 실행 중인 lane 없음) 21단계 모두 0: 앱 1756·inspection 18·UI 1229·editor 492·syntax 187·terminal 172·retained 10·공용 515, 실패 0, clippy 7·fmt 5. 같은 커밋에서 루트 workspace `cargo fmt --all --check` 0·`clippy --workspace` 0·`cargo test --workspace` 2608 통과, TS `typecheck`·`lint`·`format:check` 통과·`bun run test` 2980 통과, CI 빌드 설정의 UI crate 전체 1229 통과. 이 세션의 게이트 수치: `gate-1216b`(18 병합) 앱 1687·UI 1187, `1216c`(17) 1700·1208, `1216d`(16) 1708·1219, `1216e`(11) 1709·1219, `1217a`(19) 1756·1229.

### 3.2 진행 중 (정지된 lane 1개, 시작하지 않은 lane 1개)

| lane | 상태 | 위치 | 다시 시작하는 방법 |
| --- | --- | --- | --- |
| `fix-frontend-1`(TS 검사 파일 사이의 간섭) | 2026-12-22 07:36 실행 준비 완료, 작업자는 아직 돌지 않음. 메인 진단: `status-bar-content.test.tsx` 와 `search-panel-container.test.tsx` 를 한 프로세스에서 돌리면 뒤 파일의 `Enter 실행의 실패는 토스트로 알린다` 가 실패(결정적 재현). 묶음 test-isolation 이 기전 확정, 수정, 설정 IPC 를 쓰는 검사 파일 7개의 조합 21개 점검, 섞은 순서 전체 실행을 함 | worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-frontend-1`(브랜치 `lane/fix-frontend-1`, 기준 `b18ad1af`, `node_modules` 는 메인 작업 트리를 가리키는 링크), 지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-frontend-1.json`, script `target/fix-frontend-1.js`(21,681자 안팎) | 사용자가 auto 모드를 벗어난 상태에서 `Workflow({scriptPath: "/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-13-native-fix-lanes/target/fix-frontend-1.js"})`. 병합할 때는 native 게이트 대신 TS 검사(`bun run typecheck`·`lint`·`format:check`·`test`)를 돌림(Rust 변경 없음) |
| `fix-desktop-20`(`fix-desktop-16`·`17` 이 남긴 원본 대조 항목) | 2026-12-22 04:27 실행 준비 완료, 작업자는 아직 돌지 않음. 지시문을 고침: 날짜 `2026-12-22`, 경계 절(같은 시간에 도는 lane 없음, `fix-desktop-19`·`21` 은 기준에 포함), 새 대기 반복은 `idle_step` 도우미로 쉼 | worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-20`(브랜치 `lane/fix-desktop-20`, 기준 `5cf6e5ff` = `047344cc` + `fix-desktop-21`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-20`, 지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-20.json`, script `target/fix-desktop-20.js`(25,514자) | 사용자가 auto 모드를 벗어난 상태에서 `Workflow({scriptPath: "/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-13-native-fix-lanes/target/fix-desktop-20.js"})`(아래 3번의 갱신). 다른 실행 환경에서는 `prompts/fix-desktop-20.md` 의 단계를 순서대로 |

`fix-desktop-21` 을 다시 시작하는 방법:

1. 기준이 `fix-desktop-19` 병합 전(`fb1c6450`)입니다. worktree 를 최신 메인으로 올립니다(새 파일 두 개뿐이라 충돌 없음): `git -C <worktree> merge --ff-only to_rust_native`. 지시문의 `base` 를 그 커밋으로 고칩니다.
2. 실행 script 를 다시 만듭니다(`target/` 은 git 이 무시): `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-21.json docs/utils/2026-12-13-native-fix-lanes/target/fix-desktop-21.js --prompts docs/utils/2026-12-13-native-fix-lanes/prompts/fix-desktop-21.md`
3. Claude Code 에서는 `Workflow({scriptPath: "/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-13-native-fix-lanes/target/fix-desktop-21.js"})` 로 새로 실행합니다(`resumeFromRunId` 는 같은 세션에서만 됨). 지시문의 "다시 시작할 때" 절에 따라 작업자가 초안을 읽고 이어서 합니다. 다른 실행 환경에서는 `prompts/fix-desktop-21.md` 의 단계를 순서대로 실행합니다. 갱신(2026-12-21): auto 모드에서는 `scriptPath` 로 파일의 workflow 를 실행하는 호출이 권한 규칙과 상관없이 거절됩니다(Allow 규칙을 넣어도 같음). 실행 script 전문을 `script` 인자에 적어 보내는 호출은 자동 승인 검사가 거절하고, 권한을 묻는 창은 script 가 길면(이 lane 은 22,835자) 전문을 보여 주지 못해 승인 선택지가 없습니다. 실제로 통한 방법: 사용자가 `.claude/settings.local.json` 의 `permissions.allow` 에 `Workflow` 를 넣고(Ask 가 아니라 Allow), auto 모드를 잠깐 벗어난 상태에서 메인이 `scriptPath` 호출을 보냄. 실행이 시작되면 auto 모드로 되돌립니다. lane 을 띄울 때마다 사용자가 모드를 바꿔 줘야 하므로, 준비(worktree, 지시문, script 재생성, 문서 기록과 푸시)를 먼저 끝내고 한 번에 요청합니다.

이 lane 이 다루는 것: 앱 crate 의 검사 대기 반복 175곳이 `yield_now` 로 쉬지 않고 프레임을 돌려, 기다리는 검사마다 코어 하나를 계속 씁니다. 3코어 CI runner 에서 4-thread 게이트의 검사들이 실제로 일하는 작업을 굶기는 원인 후보입니다. 쉬는 도우미(다시 그리기 요청·요청된 지연·10ms 이하 상한 가운데 이른 것에서 깸)를 한 곳에 두고 모든 대기 반복에 적용합니다. 대기 제한 시간·thread 수·단언은 그대로입니다. `fix-desktop-19` 가 새로 만든 검사 파일의 대기 반복도 대상입니다. 측정이 다른 lane 의 부하에 흔들리므로 되도록 혼자 돌리거나 lane 하나와만 함께 돌립니다.

### 3.3 미착수 (순서는 8절)

| 항목 | 내용 |
| --- | --- |
| CI 확인(31-B2) | 2026-12-22 complete. `fix-desktop-21` 병합 뒤 `native` 가 재시도 없이 연속 2회 통과(run 50915099723 `b18ad1af`, run 50934457532 `e611c7a4`). 근거와 되돌리는 조건은 `20-gates-31-33.md` 31-B2 절 끝 |
| CI `frontend` 의 TS 검사 1건 | 2026-12-22 해결. `fix-frontend-1` 병합 `ec0f0336`, run 50942152494 의 `frontend` success. 원인은 `docs/bug/2026-12-22-frontend-test-cross-file-mock-leak.md` |
| 흔들림 후보 | 터미널을 띄우는 `explorer_search_tests::실제_app_터미널에서_열기는_…` 가 CI 에서 두 번 연속 시간 초과(다음 실행에서는 통과), 16-thread 에서 `shortcut_audit_tests` 의 팔레트 입력칸 포커스 검사 1회 실패, 아웃라인 시작 검사의 hover 문서 단계(LSP mock 전송 끊김, 원인 미확정), 보조 창 theme preview 검사의 부하 시간 초과, 보조 창 전수 검사의 시스템 글꼴 읽기 NULL 1회. `fix-desktop-21` 뒤에도 남는 것을 다음 흔들림 lane 으로 다룹니다 |
| pane 분할선 끌기 검사 | CI에서 한 번 실패, 로컬 미재현. 실패 메시지에 진단 값이 들어 있습니다 |
| 데스크톱 화면 점검 | 주요 화면을 캡처해 원본과 비교. 사용자가 직접 써 보며 알려 주는 방식이 가장 잘 잡았습니다 |
| release 확인 | `release.yml` native job의 workflow_dispatch 실제 실행, 번들의 `LSMinimumSystemVersion` 11.0 확인. 2026-12-14에 원격·wasm 단계를 지운 뒤 실행해 보지 않았습니다. 실행은 사용자 확인 뒤에 합니다 |
| 그 밖의 예전 항목 | 31-B4 release 측정·판정, 31-B7 실제 앱 왕복, 배치 32·33. 내용은 2026-12-04 HANDOFF 3.3절 |

## 4. 결정

### 4.1 사용자 결정

이전 결정(2026-12-13~15: 검토와 모델, 원격 삭제, html 기본 열기, slot 헤더 끌기, 메뉴 아이콘 제거, AI provider 추가, ⌘O·⌘,)은 이전 HANDOFF 4.1절과 `docs/acknowledge/` 에 있고 그대로 유효합니다.

| 결정(2026-12-16~17) | 내용 |
| --- | --- |
| 동시 lane 수 | 정지된 lane 은 `fix-desktop-18` 하나를 먼저, 이어서 세 개를 함께. 메인은 이후에도 동시 실행을 셋 이하로 두었습니다. `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 9절 |
| 새 단축키 11개 | 새 명령이 필요한 후보를 모두 넣음(원본에 없음). `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md` |
| AI provider 선택 유지 | Anthropic 의 서버 쪽 거절 fallback 을 켜지 않고 Gemini 는 `generateContent` 유지 |
| CI 단축 | "A+B" 선택과 "github action의 cache도 이용" 지시. `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` |
| 정지 | 23:45 "지금 1시간 30분 넘게도는 lane을 마지막으로 나머지 workflow는 끄고 멈춰". `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 13절 |

### 4.2 메인 채택 결정 (2026-12-16~17)

| 결정 | 기록 |
| --- | --- |
| 계약 manifest 의 바인딩 해시 갱신은 병합 뒤 정리로 메인이 직접 함(lane 의 기준이 모두 그 병합 전이었음) | `docs/bug/2026-12-16-ipc-contract-manifest-bindings-hash.md` |
| 뒤에 병합될 lane 이 방금 병합된 파일과 겹치면 worktree 를 최신 메인으로 올린 뒤 실행(stash → ff → pop, patch 로 백업). `fix-desktop-17` 의 `button-audit.rs` 충돌을 메인이 합침 | `docs/PROCESS.md` "lane worktree 기준 올리기" 줄 |
| 분할선의 hover 색은 선 위와 끄는 중에만(원본과 같음, `fix-desktop-14` 의 8px 칠함을 되돌림). 편집기 고정 줄 메뉴도 공용 메뉴 경로로. rail fallback 글은 "단어 가운데에서 끊지 않음"으로 단언. 한쪽 방향 크기 조절 커서는 참조 peek 분할선에만 | `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 10절 |
| 내장 TS 엔진을 띄우는 검사의 차례 잠금은 게이트 thread 수 변경과 다른 부류로 보고 받아들임. 과부하에서 남는 초과의 근본 대책은 대기 방식 수정(`fix-desktop-21`) | 같은 문서 12절 |
| 단축키의 세부 동작(⇧⌘N 은 활성 탭을 새 보조 창으로, ⇧⌘S 는 고른 경로를 새 탭으로 열고 원래 탭 유지, ⌥⌘S 가 건너뛰는 탭, 위치 이력 50개·10줄 기준, 다른 OS 의 키 겹침은 그대로 둠) | `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md` |
| CI 캐시는 registry 의존성만(복원 뒤 추적 파일을 `touch` 해 저장소 안 crate 는 반드시 다시 빌드). 수정 시각을 되돌려 저장소 안 crate 까지 캐시하는 방법, 검사 thread 수 변경, 검사 나눠 돌리기는 하지 않음 | `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` |
| 31-B2 는 `fix-desktop-21` 병합 뒤 연속 2회 통과로 판정(처음에는 `fix-desktop-11` 병합 뒤로 정했다가, 그 뒤에도 다른 검사의 시간 초과가 이어져 기준을 옮김) | `docs/PROCESS.md`, `20-gates-31-33.md` 31-B2 절 |

## 5. 사용자 방향성 & 작업 규칙

`docs/GUIDE.md` 2~4절이 정본입니다. 이번 세션에서 확인한 것만 적습니다.

- 작업자 모델은 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다(실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 지정). Agent 도구(서브에이전트)는 쓰지 않습니다.
- 메인은 제품 코드를 직접 고치지 않습니다. 이번 세션에 메인이 직접 한 것: 병합, 충돌 해소(문서 1건, `button-audit.rs` 1건), `git rm`, 문서, CI 실패의 진단과 재현, 계약 manifest 해시, CI workflow 와 게이트 script(사용자 지시), 규칙에 맞지 않는 검사 도우미의 doc 주석 3줄 삭제.
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시하거나 선택형 질문에서 정지를 고를 때만 정지합니다. 소요 시간을 묻는 것은 정보 요청이므로 표로 답하고 계속 진행합니다. 사용자는 이번 세션에 시간을 세 번 물었고, 그 뒤 남길 lane 과 끌 것을 직접 가려 정지를 지시했습니다.
- 사용자는 같은 종류의 어긋남 전체가 맞기를 요구합니다(정렬, 커서, 메뉴 일관성, 분할선 색). 한 곳을 고칠 때 같은 종류를 전수 대조하는 검사로 지시합니다.
- 에이전트의 GUI: 격리 데이터로 앱을 띄우는 것과 그 창의 캡처는 허용, 창 조작은 하지 않습니다. `--data-dir` 없이 실행하지 않습니다.
- 게이트는 앱 검사를 다시 돌려 통과시키지 않습니다. 새 push 는 실행 중인 CI 를 취소하므로 표본이 필요할 때는 푸시를 미룹니다(문서 전용 push 도 실행 중인 실행을 취소합니다. 다만 다음 실행이 취소된 코드까지 검사합니다. 7절).
- 캐시나 빌드 설정을 바꿨을 때 소요 시간이 예상과 크게 다르면 의심합니다. 이번에 `ui` 묶음이 1분 38초에 끝난 것이 캐시 결함의 단서였습니다.

## 6. 미해결 질문 / 사용자 확인 필요 항목

새 세션을 시작할 때 1~3번을 한 번에 모아 묻습니다.

1. (2026-12-21 답 받음) 새 빌드에서 직접 확인한 결과: "분할선 색 정상, 우클릭 메뉴·커서 정상, 4번(한글 조합 중 단축키)은 체크 안 해봤지만 잘 되겠지". user-17 은 해결로 닫았습니다(체크시트 V-1·V-5 확인됨). 확인용 앱은 2026-12-21 20:56 에 `047344cc` 빌드(새 단축키 11개 포함)로 다시 띄웠습니다(pid 93929). 남은 미확인(실기):
    - 새 단축키 11개(체크시트 W절), 버튼·안내 화면·스크롤 막대(U절), V절의 나머지(V-2~4, V-6~8)
    - 한글 조합 중 ⌘P 같은 단축키가 먹는지(안 먹으면 winit vendor patch 가 필요해 Cargo 변경 허락을 구함)
    - AI provider: Anthropic·Gemini 키를 넣어 모델 목록, 자동 완성, 인라인 편집, 커밋 메시지가 되는지(실제 호출은 과금). 확인되면 settings-84·85 를 complete 로 올림
2. (2026-12-21 답 받음) 단축키에서 메인이 정한 동작은 "그대로 둠"입니다(메인 창의 ⇧⌘W 가 확인 없이 앱을 종료함, ⌃⌘F 의 메뉴 키, ⌥⌘S 가 건너뛰는 탭, ⌥Z, ⇧⌘N 이 "활성 탭을 새 보조 창으로"인 것).
3. (2026-12-21 답 받음) lane 은 "21 먼저 혼자, 이어서 20"입니다. release 확인(`release.yml` 의 workflow_dispatch)은 "lane 작업 뒤 실행"입니다.
4. 헤더 끌기 이동이 "닫은 뒤 놓기" 두 단계인 점과 오래된 요청의 영어 문구(2026-12-15 부터 열려 있음. 원자적으로 만들려면 Tauri 와 함께 쓰는 서버 명령이 필요).
5. user-1(탐색기 행 클릭)의 "아이콘 위에서도 클릭이 안 된다"는 부분은 수정 전 코드에서도 재현되지 않았습니다. 사용자가 확인해 주기로 했습니다(2026-12-13).
6. 글꼴 공유 버퍼의 상한 384MiB, egui 기본 글꼴 고지의 저작권자 줄, 우클릭 메뉴 문구 "다른 프로그램으로 열기…", 2026-12-04 HANDOFF 6절의 남은 질문(beta 기간과 대상, HTML 미리보기 두 행의 원본 동작, GPU 장치 손실 대응 범위, terminal-agent-19의 Option+E 등)은 그대로 열려 있습니다.

## 7. 환경 & 전제

- macOS 27.2(Apple Silicon), 저장소 `/Users/hyunseokbyun/development/TAIDE`, 브랜치 `to_rust_native`, cargo 1.100.0, bun.
- 빌드 디렉터리: `experiments/native-shell-spike/target`(게이트와 `start.sh`). lane 작업 공간: `/Users/hyunseokbyun/development/TAIDE-lanes/`(worktree, `targets/`, `logs/`).
- 명령:
    - 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`(21단계: 빌드·검사 9, clippy 7, fmt 5. 다음 로그 이름은 `gate-<월일><순번>`). 빌드 캐시가 있을 때 6~8분. 환경 변수 `TAIDE_NATIVE_GATE_GROUPS`(`app`, `app-extra`, `ui`, `crates` 가운데 공백으로 구분)로 묶음만 돌릴 수 있고, 주지 않으면 전부 돕니다. 병합 판단에는 전부를 씁니다.
    - lane 지시문은 손으로 씁니다(`fix-desktop-19.json`·`fix-desktop-21.json` 이 최근 예).
    - 실행 script와 지시문 전문: `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <out.js> --prompts <out.md>`
    - lane 결과: 실행 기록의 `journal.jsonl` 에 작업자별 결과가 한 줄씩 있습니다. 요약 도구 `bun docs/utils/2026-11-30-native-lane-summary.ts <task output>`, 기계 확인 `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`
    - 앱 검사 반복 실행: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <target-dir> <검사 이름 필터> <횟수> <test-threads>`
    - 흔들림 재현(저우선순위 전체): `taskpolicy -b cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> --no-fail-fast -- --test-threads=4`. 과부하는 `--test-threads=16`. 갱신(2026-12-22): `taskpolicy -b` 는 OS 타이머 여유를 약 46배로 키워 쉬는 검사에 불리하고 CI 조건과 다릅니다. 과부하 재현은 보통 우선순위의 `--test-threads=16` 을 먼저 쓰고 저우선순위 결과는 참고로만 봅니다(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 16절)
    - 그 밖의 명령(기능표 집계, TS 검사, 번들 조립)은 `docs/GUIDE.md` 4.5절과 9절
- 사용자 확인용 앱: 병합된 개발 빌드를 격리 데이터로 띄워 둡니다. 명령은 저장소 루트에서 `CLAUDE_CONFIG_DIR=/private/tmp/taide-live-1214/claude experiments/native-shell-spike/target/debug/taide-native-app --data-dir /private/tmp/taide-live-1214/data <표본 프로젝트 폴더>` 입니다. 실행 파일은 `cargo build --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir experiments/native-shell-spike/target` 로 만듭니다. 표본 프로젝트는 `/private/tmp/claude-501/s/906397457640/scratchpad/live-project` 에 있었고 재부팅이나 정리로 사라질 수 있으므로, 없으면 새로 만듭니다(Rust·TS·md·csv·svg·png·html·한글 이름 파일이 든 git 저장소). 창 ID 는 `swift docs/utils/2026-12-14-native-window-list.swift <pid>` 의 출력에서 화면에 보이는(다섯째 열 true) 1400×900 창을 골라 `screencapture -x -o -l <id> <파일>` 로 찍습니다(`pgrep -f` 는 셸 래퍼와 앱 두 pid 를 돌려주므로 앱의 pid 를 씁니다). 2026-12-16 22:08 에 띄운 것은 `aefe7b3d` 빌드(pid 4327)였고 2026-12-17 05:32 에도 떠 있었습니다. `fix-desktop-19` 병합 뒤에는 정지 지시 뒤이고 사용자가 쓰는 중일 수 있어 바꿔 띄우지 않았습니다. 단축키가 든 빌드를 보려면 위 `cargo build` 뒤 다시 띄웁니다.
- 루트 workspace 검사(공용 crate 나 `src-tauri/`, 생성 바인딩 `src/shared/api/bindings.ts` 를 고친 lane 을 병합할 때): `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast --locked --offline`(CI `rust` job 과 같은 범위, 2026-12-17 실측 2608 통과). 공용 문구 파일(`crates/taide-locale/resources/locales/`)이 바뀌면 `bun run test` 도 돌립니다. 생성 바인딩이 바뀌면 `src-tauri/tests/fixtures/rust-native/ipc-contract-manifest.json` 의 `generatedBindings.sha256` 을 `shasum -a 256` 값으로 갱신합니다.
- CI 빌드 설정 재현: `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-18-nodebug`. 로컬 게이트는 debug 정보가 있는 설정이라 이 차이로만 드러나는 실패를 잡지 못합니다. UI crate 를 고친 lane 을 병합할 때 한 번 돌립니다(`fix-desktop-19` 병합 뒤 2026-12-17 05:35 실행: 1229 통과, 실패 0).
- CI(2026-12-16 밤부터의 구조, `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md`): `to_rust_native` push마다 `ci.yml`이 돕니다. 새 push가 오면 앞 실행은 취소됩니다.
    - `changes` job 이 "이 브랜치에서 끝까지 돈 마지막 실행의 커밋"과 지금 커밋 사이에 바뀐 파일을 보고, 전부 `docs/**/*.md` 나 `docs/utils/**/*.json` 이면 `rust`·`native` 를 건너뜁니다(`frontend` 는 언제나 돎). 문서 push 가 코드 push 의 실행을 취소해도 다음 실행이 그 코드를 검사합니다.
    - `native` 는 게이트 script 를 묶음 4개(`app`, `app-extra`, `ui`, `crates`)의 병렬 job 으로 돌리고 네 job 이 모두 success 여야 통과입니다. 실측 16분(가장 긴 `app` 묶음. 바꾸기 전 36~43분).
    - 묶음마다 registry 의존성을 캐시하고, 복원 뒤 추적 파일을 `touch` 해 저장소 안 crate 는 매번 다시 빌드합니다. 이 `touch` 단계를 지우면 바뀐 코드가 다시 빌드되지 않을 수 있습니다(`docs/bug/2026-12-16-ci-target-cache-stale-local-crates.md`).
    - 실패하면 묶음마다 `native-gate-logs-<묶음>` artifact 를 남깁니다(실패 메시지는 artifact 의 로그에만 있음). 내려받은 것은 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-<id>/` 에 있습니다.
    - 확인: `gh run list --branch to_rust_native`, `gh run view <id> --json jobs`. 끝날 때까지 지켜보려면 `gh run watch <id> --interval 120`.
- 디스크: 2026-12-21 20:50 여유 440GiB. lane target 은 회수할 때 `cargo clean --target-dir <절대 경로>` 로 지웁니다. 남아 있는 것: `targets/fix-desktop-18-nodebug`(3GiB, CI 설정 재현용으로 계속 씀). `targets/fix-desktop-21` 은 2026-12-22 에 회수했습니다(23.5GiB).
- 사용 한도: 2026-12-16 저녁~17 새벽에 lane 5개를 끝내고 1개를 정지했습니다(끝난 5개의 작업자 토큰 합계 약 864만, lane 하나에 67만~307만). 동시 2~3개로 돌려 한도에 걸리지 않았습니다. 걸리면 `docs/GUIDE.md` 8.1절을 따릅니다.
- 기기가 잠들면 실행이 멈춥니다. 2026-12-17 00:51~05:21 사이에 메인의 명령 하나가 4시간 29분 걸린 것으로 기록됐습니다(그 사이 실행 중인 lane 은 없었음).

## 8. 다음 TODO (우선순위 순)

1. (완료, 2026-12-21) 상태 확인과 최근 CI: 문서와 같았고, 마지막 문서 push `047344cc` 의 CI(run 49902469775)는 `frontend` 까지 success 였습니다. `fix-desktop-19` 병합분(`683a4456`)의 `frontend` 실패(TS 단위 검사 1건, 3.3절)는 다음 실행에서 재발하지 않았습니다. 다시 나오면 그 TS 검사를 진단합니다(Enter 실행이 검색 이력을 설정에 저장하는 호출과 오류 toast 수집의 순서).
2. (완료, 2026-12-21) 사용자에게 6절 1~3번을 물어 답을 받았고 확인용 앱을 `fix-desktop-19` 가 든 빌드로 바꿔 띄웠습니다.
3. (완료, 2026-12-22) `fix-desktop-21` 병합 `b18ad1af`, 게이트 `gate-1222a`, 푸시, 회수. CI run 50915099723 에서 `native` 통과(31-B2 의 첫 표본). `native (app)` 묶음은 16분 18초로 병합 전과 같아 CI 시간은 줄지 않았습니다.
4. (완료, 2026-12-22) `fix-frontend-1`·`fix-desktop-20` 병합. 다음은 TS·Tauri 제거 lane 두 개(`remove-tauri-code`, `remove-tauri-build`)의 실행, 병합(build 먼저, 이어서 code), 게이트와 루트 workspace 검사, 두 lane 을 함께 푸시입니다.
5. 다음 흔들림 lane(`fix-desktop-22`) 지시문 작성(후보는 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 16절 끝). 그 밖의 남은 후보(lane 으로 넣을지 판단): 3.3절의 흔들림 후보, 보조 창에서 편집기 밖 포커스의 단축키 열과 `main_unfocused_step` 도우미, 공용 HTTP 클라이언트의 redirect 때 API key 헤더 처리(공용 crate), 위치 이력의 기록 경로별 실제 App 검사, 모두 저장이 복원 초안 탭도 저장할지, 다른 OS 의 키 겹침(OS 별 기본 키 형식).
6. release 확인(3.3절. 2026-12-21 사용자 답: lane 작업 뒤 실행), 데스크톱 화면 점검.
    - 사용자 실기의 시점(2026-12-22 사용자 답): native 정식 release 뒤에 한 번. 그 전에 실기를 요청하거나 확인용 앱을 넘기지 않음(`docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`)
7. 그 뒤는 2026-12-04 HANDOFF의 순서입니다: 31-B4 측정·판정, 31-B7 실제 앱 왕복, 배치 32(beta), 배치 33(TS 제거).
    - 갱신(2026-12-22 사용자 결정): beta 와 출시 전 직접 확인 없이 바로 출시합니다. `fix-desktop-20` → TS·Tauri 코드 제거(배치 33) → release 빌드 확인 → `fix-desktop-22` → 화면 점검 → native 정식 release → 사용자가 출시된 앱을 실사용하며 직접 확인 → 다음 버전에서 수정. Windows·Linux 단축키 겹침은 고치지 않습니다. 배치 33(기존 코드 제거)은 사용자가 허락했고 기존 코드는 원격 브랜치 `old-taide` 에 보존했습니다(`docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`)

lane이 남긴 테스트 부채와 후보는 각 QA 문서의 "테스트 부채"·"남은 후보" 절과 `docs/PROCESS.md`의 "남은 후보" 줄에 있습니다.

## 9. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드(역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법) |
| `docs/PROCESS.md` | 체크리스트와 진행 기록. "진행 중: 저가 모델 구간 전체 검토·테스트" 절의 "새 세션" 줄 아래가 2026-12-16 저녁~17 새벽 |
| `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` | 2026-12-14~17 의 사용자 문장과 답, 메인 채택 결정(9~14절이 이번 세션) |
| `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md` | 새 단축키 11개의 결정과 구현 결과 |
| `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` | CI 단축의 측정, 바꾼 것, 검토하고 하지 않은 기법, 실측 |
| `docs/utils/2026-12-13-native-fix-lanes/` | 수정 lane 지시문(`<lane>.json`), 공통 지시, 작업자 지시문 전문(`prompts/`) |
| `docs/quality-assurance/2026-12-16-native-lane-*.md` | 이번 세션 lane 의 QA(판정 표, 원본 근거, 실패 검사 → 통과 기록, 실기 항목, 테스트 부채) |
| `docs/bug/2026-12-16-*.md` | 이번 세션에 확정한 버그의 증상·원인·해결(제품, 검사, CI) |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | 사용자 실기 체크시트(U·V·W절과 R-6 이 이번 세션에 더한 것) |
| `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` | 자동 검사 게이트 기록(12절의 게이트 표) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/handoff/native-completion/00-README.md` 외 | 전환 인수인계 묶음(구조, 규칙, 영역별 남은 일, 배치 31~33). 최신 사실은 이 문서가 우선 |
