# HANDOFF — 2026-12-13 스냅샷 (저가 모델 구간 검토와 수정 lane 2차까지)

> 최종 갱신일: 2026-12-14(원격 삭제 결정, lane 3개 실행, 3.2절) · 브랜치 `to_rust_native` · 마지막 게이트 통과 커밋 `5ed292ab`(게이트 `gate-1213d`, 3.1절 끝 줄)
> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"는 `docs/GUIDE.md`이고, 어떤 실행 환경과 모델로 이어받든 그 문서를 먼저 읽습니다.
> 이전 HANDOFF(2026-12-04 스냅샷: 배치 31 게이트, 원격 클라이언트 lane 9개의 상세, 2026-12-03 메인 채택 결정 표, 시도했다가 버린 것 목록)는 `git show a6f3c010:docs/HANDOFF.md`로 봅니다. 그 문서에서 원격 클라이언트를 "병합·게이트 통과"로 적은 문장은 자동 검사 기준일 뿐 동작 확인이 아니었습니다.
> 사용자 지시(2026-12-13 19:50경): "이번회차 돌아가는거만 끝나면 멈추고 clear후 다음세션용으로 쓸 프롬프트 적어놔". 그때 실행 중이던 lane 4개까지 끝내고 멈췄습니다. 새 세션 프롬프트는 `docs/handoff/native-completion/90-new-session-prompt.md`입니다.
> 사용자 지시(2026-12-14): "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현". 8절 TODO를 위에서부터 다시 진행합니다(`docs/acknowledge/2026-12-14-native-fix-session-instructions.md`). 지금 도는 lane은 3.2절입니다.
> 사용자 결정(2026-12-14): native 원격 전체 삭제("원격브라우저등 remote 관련은 폐기", 범위는 "native 원격 전체 삭제"). 브라우저 클라이언트 crate와 native 앱의 원격 서버를 모두 지웁니다. 이 문서에서 원격 클라이언트를 고치거나 실기하라고 적은 곳(3.3절, 6절 1~5번, 7절의 원격 자산, 8절 2~5번)은 이 결정으로 하지 않습니다. 결정 문서는 `docs/acknowledge/2026-12-14-native-remote-removal.md`입니다.

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`, 이 문서, `docs/PROCESS.md`의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절, `docs/acknowledge/2026-12-13-native-review-session-instructions.md`(사용자 문장과 답 원문)를 읽습니다.
2. 실제 상태를 확인합니다. 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`(깨끗해야 함), `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - 남아 있어야 하는 worktree는 2026-12-04의 감사용 5개(`rw-editor`, `rw-explorer-search`, `rw-git`, `rw-preview`, `rw-terminal-agent`)와 3.2절에 적힌 실행 중 lane의 것입니다. `lane/rw-preview`에는 병합되지 않은 커밋 1개(`0a16ae36` HWP 미리보기 요약과 분류)와 미커밋 변경 4개가 있고, 처리 방법은 정해지지 않았습니다(6절 7번).
    - `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 `findings 187 in 9 lanes`를 출력하는지(배정 검증)
    - `bun docs/utils/2026-11-30-native-matrix-count.ts --remote`(이 문서 기준: 데스크톱 complete 587 / 591, 원격 30행 중 complete 1·partial 28·missing 1)
3. 8절의 TODO를 위에서부터 진행합니다.

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다. 원격 접속용 브라우저 클라이언트(`native/taide-remote-web`, egui·Wasm)도 그 일부입니다.

## 2. 현재 목표

- 최종 목표는 그대로입니다: 원본 TS 화면·상태·상호작용을 재현한 native 앱으로 전환하고, 게이트와 beta를 거친 뒤 TS·Tauri·Monaco·xterm 코드를 제거합니다(`docs/handoff/native-completion/01-product-and-goal.md`, `20-gates-31-33.md`).
- 지금 하는 일: 2026-12-04 이후 저가 모델이 구현한 구간(`62694902..3b5fdeef`)을 2026-12-13에 독립 검토했고(finding 192건 중 confirmed 180, uncertain 7), 사용자 결정 "확인된 결함 모두 수정"에 따라 수정 lane을 차수별로 돌리고 있습니다. 사용자가 앱을 직접 써 보고 알려 준 화면 버그 4건도 같은 흐름에서 고쳤습니다.
- 2026-12-14 방향 전환: 사용자가 native 원격 전체 삭제를 결정했습니다. 원격 클라이언트의 남은 결함은 고치지 않고 crate와 앱의 원격 서버를 지웁니다(lane `rw-removal`). 함께 CI에서 흔들리는 앱 검사(lane `fix-desktop-flaky`)와 데스크톱 쪽 남은 항목(lane `fix-desktop-3`)을 고칩니다.
- 검토의 핵심 결론: 자동 검사는 모두 통과했지만 원격 브라우저 클라이언트는 검색·LSP·새 터미널·탐색기·untitled·AI 인라인 편집이 진입점에서 동작하지 않았습니다. 기존 검사는 서버와 다른 형태의 입력을 넣거나 상태 함수를 직접 불러서 이를 잡지 못했습니다. 그리고 2026-12-04 이전 구현에도 화면 버그가 남아 있었습니다(사용자 보고 4건은 모두 그 이전 코드). 겉모습과 클릭은 기존 자동 검사가 보지 않습니다.

## 3. 완료 / 진행 중 / 미착수

### 3.1 완료 (2026-12-13, 상세는 `docs/PROCESS.md`와 각 QA 문서)

| 묶음 | 내용 | 커밋 | 근거 문서 |
| --- | --- | --- | --- |
| 자동 검사 전체 | 병합 게이트 `gate-1213a` 23단계 0, 루트 workspace fmt·clippy·test(2561 통과), TS 5종(test 2975 통과) | `3b5fdeef`에서 실행 | `docs/PROCESS.md` |
| 검토 workflow | 영역 15개, 작업자 30개(탐색 fable·opus·sonnet, 반증 검증은 다른 모델). finding 192건: confirmed 180(critical 11·high 22·medium 66·low 81), uncertain 7, refuted 5 | `7a5dca1f` | `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(요약과 표), `.json`(근거 전문) |
| 수정 계획 | confirmed·uncertain 187건을 lane 9개·묶음 18개로 배정, 묶음별 finding 전문, 공통 지시, 생성·검증 script | `559ef651` | `docs/utils/2026-12-13-native-fix-lanes/plan.json`, `findings/`, `fix-common-note.md`, `docs/utils/2026-12-13-native-fix-lane-plan.ts` |
| 1차 `rw-fix-protocol` | 채널 계약(검색·LSP·터미널), 서버 오류 응답 공통 경로, 잘못된 명령 인자. 26건 fixed·5건 partial | lane `bc033b06`, 병합 `c60dc639` | `2026-12-13-native-lane-rw-fix-protocol-channels.md`, `-errors.md` |
| 1차 `fix-desktop` | 성능 계측 표본, 게이트의 앱 검사 재시도 제거와 retained 단계 추가, CI 통과용으로 지워졌던 단언 복원, release.yml native job 수정. 27건 fixed·1건 partial·1건 deferred | lane `79c8b0ca`, 병합 `0782e188` | `2026-12-13-native-lane-fix-desktop-perf.md`, `-ci.md`, `docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md` |
| 사용자 보고 `fix-desktop-ui` | user-1 탐색기 행 글자 클릭, user-2 UI 한글 네모, user-3 rail 경계선, user-4 설정 목차 정렬. 수정 뒤 창 캡처로 user-2·3·4 확인 | lane `c6bc2b6a`, 병합 `07da066e` | `2026-12-13-native-lane-fix-desktop-ui-click.md`, `-fonts.md`, `-layout.md`, `docs/bug/2026-12-13-native-*.md` 4개 |
| 2차 `rw-fix-explorer` | 원격 탐색기 트리·파일 조작, 검색 패널, 앱 고아 검사 파일 6개 삭제. 18건 fixed·3건 partial | lane `73cb919a` | `2026-12-13-native-lane-rw-fix-explorer-tree.md`, `-search.md` |
| 2차 `rw-fix-terminal` | 원격 터미널 입력(Ctrl·Escape·Tab·IME)·넓은 문자, 세션 수명, IDE 요청 처리. 13건 fixed·5건 partial | lane `cf94d7a5` | `2026-12-13-native-lane-rw-fix-terminal-input.md`, `-session.md`, `-agent.md` |
| 2차 `rw-fix-editor` | 원격 LSP, AI 인라인, 저장·untitled·dirty·view state·접기·토큰, `cfg(any())` 죽은 분기 44곳 제거. 37건 fixed·3건 partial·1건 refuted | lane `2c70f958`, 병합 `c424d3ec`(충돌 2곳 해소) | `2026-12-13-native-lane-rw-fix-editor-lsp.md`, `-ai.md`, `-core.md` |
| 후속 `fix-desktop-2` | 글꼴 파일당 버퍼 하나 공유(작업자 실측 추정: 정의와 epaint 복제 합계 339.7MB → 111.2MB), CJK 대체 글꼴을 CoreText가 언어별로 고르는 글꼴로 확장(일본어 Hiragino Kaku Gothic, 간체 Hiragino Sans GB), scroll frame 지표를 프레임 작업 시간으로 변경, 탭 닫기 버튼 16×16·제목줄과 상태바 선·`add_sized` 가운데 정렬·설정 목차 굵기와 hover 수정. 메인 실측(같은 세션 상태로 30초 띄운 뒤 `vmmap --summary`): 병합 직전 `c424d3ec`은 physical footprint 1.0G·malloc 할당 458MB, 병합 뒤 `5ed292ab`은 footprint 211.2M·malloc 할당 174MB·RSS 346MB. 시작 직후의 순간 최대는 두 빌드 모두 1.2~1.3G입니다. 8건 fixed, cap-2(사이드바 제목 가운데 정렬)는 `explorer.rs`가 다른 lane 소유라 deferred. 리뷰 needs-fix 차단 1건은 수정 단계에서 해결 | lane `c6ed43ee`, 병합 `5ed292ab` | `2026-12-13-native-lane-fix-desktop-2-fonts.md`, `-scroll.md`, `-visual.md` |

게이트: `gate-1213b`(1차 병합 뒤, 24단계 0, 앱 재시도 없음): 앱 1685·inspection 18·retained 10·UI 1047·editor 491·syntax 187·terminal 172·공용 512·remote host 187. `gate-1213c`(2차 lane 3개와 `fix-desktop-ui` 병합 뒤, 24단계 0): 앱 1679·UI 1063·editor 492·remote host 283, 나머지는 같음. 마지막 게이트 `gate-1213d`(`fix-desktop-2` 병합 `5ed292ab`, 24단계 0, 다른 lane 없이 실행): 앱 1691·inspection 18·retained 10·UI 1071·editor 492·syntax 187·terminal 172·공용 512·remote host 283, clippy 7·fmt 5. 같은 커밋에서 TS `typecheck`·`lint`·`format:check` 통과, `bun run test` 2980 통과, 판정 script 검사 28 통과. 앱 통과 수가 1685 → 1679로 줄었던 것은 앱의 심볼 검사 13건이 UI crate 사본으로 정리됐기 때문입니다. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1213a`~`gate-1213d`입니다. 마지막 게이트 통과 커밋은 `5ed292ab`이고 그 뒤 커밋은 문서뿐입니다.

### 3.2 진행 중

2026-12-14에 lane 3개를 동시에 시작했습니다. 기준 커밋은 모두 `ca93f3c2`, worktree는 `/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`(브랜치 `lane/<lane>`), cargo target은 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`, QA 문서 날짜는 `2026-12-14`, 지시문은 `docs/utils/2026-12-13-native-fix-lanes/<lane>.json`, 작업자 지시문 전문은 `prompts/<lane>.md`입니다. 모두 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다.

| lane | 묶음(직렬) → 리뷰 → 수정 | 내용 |
| --- | --- | --- |
| `fix-desktop-flaky` | shell(4건) → editor(3건) | CI와 로컬 저우선순위 실행에서 흔들린 앱 검사 7건의 원인 진단과 수정(8절 1번). 실패 지점과 메시지는 지시문에 있고 CI 로그 원문은 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/` |
| `rw-removal` | client → server → prune-docs | native 원격 전체 삭제(`docs/acknowledge/2026-12-14-native-remote-removal.md`). 작업자는 참조를 걷어 내고 지울 파일 목록을 `unresolved`의 `delete: <경로>` 줄과 QA의 "메인이 지울 파일" 절로 돌려줍니다. 메인이 검수 때 `git rm`으로 지웁니다. worktree의 `native/taide-native-app/tests/fixtures/fonts/`에 메인이 넣어 둔 미추적 글꼴 2개와 라이선스 2개는 lane 커밋에 포함합니다 |
| `fix-desktop-3` | logic(4건) → memory(1건) → visual(5건) | 데스크톱 쪽 남은 항목: `strip_code_fence` panic, 패널을 닫은 뒤의 바꾸기 알림, HTML 표 병합 탐색(preview-7), 파서 검사 범위(preview-4), 시작 직후 메모리 최대치, cap-2와 화면 후보 4건 |

- 실행: Claude Code에서는 `Workflow({scriptPath: "<저장소>/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js"})`입니다. `target/`은 git이 무시하므로 없으면 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/<lane>.json docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts docs/utils/2026-12-13-native-fix-lanes/prompts/<lane>.md`로 다시 만듭니다. 실행 ID는 `docs/PROCESS.md`의 2026-12-14 줄에 있습니다. 끊기면 `resumeFromRunId`로 이어 가고, 다른 실행 환경에서는 `prompts/<lane>.md`의 끊긴 단계부터 실행합니다(worktree에 앞 단계의 미커밋 변경이 남아 있습니다).
- 병합 순서: 세 lane을 모두 검수한 뒤 `rw-removal` → `fix-desktop-flaky` → `fix-desktop-3` 순서로 병합하고 게이트는 한 번 돌립니다. `rw-removal`을 병합할 때 지울 파일 목록을 `git rm`으로 지우고, 게이트 script는 그 lane이 고친 것(원격 단계 3개가 빠진 21단계)을 씁니다. 겹칠 수 있는 파일은 `settings-view.rs`(`rw-removal`의 원격 접속 항목과 `fix-desktop-3`의 언어 팝업·테마 행), `system_fonts.rs`·`ui-fonts.rs`(`rw-removal`의 검사 글꼴 경로와 `fix-desktop-3`의 적재 코드), 앱 lib의 실제 App 검사 파일(`rw-removal`의 원격 줄 삭제와 `fix-desktop-flaky`의 수정)입니다.
- 병합 뒤 메인이 할 확인: CI `native` job 통과(31-B2), 앱을 격리 데이터로 띄워 창 캡처로 화면 항목 확인, `vmmap --summary`로 시작 직후 메모리 최대치 확인, `bun run lint`·`format:check`·`typecheck`·`test`(scripts와 yml이 바뀌므로), 기능표 상단 합계와 `docs/GUIDE.md`의 원격 관련 줄 갱신.

### 3.3 미착수 (순서는 8절)

| 항목 | 내용 |
| --- | --- |
| 원격 lane 잔재 정리 | 2026-12-04의 worktree 5개(`rw-editor`, `rw-explorer-search`, `rw-git`, `rw-preview`, `rw-terminal-agent`)와 브랜치. `lane/rw-preview`에 미병합 커밋 `0a16ae36`(원격 HWP 미리보기)과 미커밋 문서 변경 4개가 있어 지우기 전에 사용자 확인이 필요합니다 |
| 데스크톱 화면 점검 | 앱을 띄워 주요 화면을 캡처하고 원본 스크린샷·원본 CSS와 비교(8절 6번) |
| release 확인 | `release.yml` native job의 workflow_dispatch 실제 실행, 번들 재생성 뒤 `LSMinimumSystemVersion` 11.0 확인(8절 7번). `rw-removal`이 release.yml의 원격 단계를 지운 뒤에 합니다 |
| 그 밖의 예전 항목 | 31-B4 release 측정·판정, 31-B7 실제 앱 왕복, 배치 32·33. 내용은 이전 HANDOFF 3.3절 |

취소한 것(2026-12-14 원격 삭제 결정): 3차 lane 3개(`rw-fix-shell`, `rw-fix-git`, `rw-fix-preview-entry`), 4차 `rw-fix-closing`, 브라우저 자동 실기, 2차 lane이 남긴 원격 쪽 partial.

## 4. 이번 세션의 결정

### 4.1 사용자 결정 (원문은 `docs/acknowledge/2026-12-13-native-review-session-instructions.md`)

| 결정 | 내용 |
| --- | --- |
| 검토와 모델 | workflow에 fable·opus·sonnet을 적절히 배분, 서브에이전트(Agent 도구) 금지 |
| 수정 범위 | 반증 검증까지 통과한 결함은 모두 수정 |
| 자동 실기 | 격리 데이터로 native 앱을 띄우고 Chrome 자동화로 원격 체크리스트 실행 허용 |
| 컴퓨터 사용 | 거절. 에이전트는 native 앱 창을 조작하지 않습니다 |
| 창 캡처 | 에이전트가 띄운 TAIDE 창만 `screencapture -x -o -l <CGWindowID>`로 캡처 허용(입력 조작 없음, 다른 창 금지) |
| 스크롤 지표 | scroll frame 지표를 프레임 작업 시간으로 바꾸고 기준 p95 16.7ms 유지 |
| release | `release.yml`의 native 서명·공증 job을 태그 release에 그대로 둠 |
| 중단 | 실행 중인 lane까지만 하고 멈춤, 다음 세션 프롬프트 작성 |
| 재개(2026-12-14) | "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현". 원문과 그날의 선택형 답은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` |
| CI 로그(2026-12-14) | 실패한 CI 3회의 `native-gate-logs` artifact 내려받기 허용 |
| 원격 삭제(2026-12-14) | native 원격 전체 삭제. 범위와 적용은 `docs/acknowledge/2026-12-14-native-remote-removal.md` |

### 4.2 메인 채택 결정

| 결정 | 기록 |
| --- | --- |
| 검토 범위는 모델 전환 뒤 구간(`62694902..3b5fdeef`)으로 한정. 다만 사용자 보고로 그 이전 구현에도 화면 버그가 있음이 드러남 | `docs/acknowledge/2026-12-13-native-review-session-instructions.md` 1절 |
| 터미널 굵은기울임 칸은 원본 CSS 매칭 순서대로 Italic face(2026-12-04 지시를 뒤집음) | `docs/acknowledge/2026-12-13-native-terminal-bold-italic-face.md` |
| 터미널 64KiB burst 중 입력은 수동 판정 유지(새 계측을 만들지 않음) | `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 2번 갱신 줄 |
| UI 글꼴 전용 예산 분리 유지, CJK 대체 글꼴은 OS가 고르는 순서를 따르도록 넓힘, 글꼴 파일 바이트는 파일당 버퍼 하나 공유 | `docs/PROCESS.md`, `fix-desktop-2.json`의 fonts 묶음 |
| 31-B2(자동 검사 게이트)는 complete에서 partial로 내림. 조건은 재시도 없는 게이트로 CI `native` job 통과 | `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md` |
| 검사 원칙: 서버가 실제로 만드는 형태의 입력, 서버 DTO로 역직렬화되는 인자, 진입 경로를 지나는 검사 | `docs/utils/2026-12-13-native-fix-lanes/fix-common-note.md` |

2026-12-04 이전의 결정은 `docs/acknowledge/`의 각 문서와 이전 HANDOFF 4절에 있습니다.

## 5. 사용자 방향성 & 작업 규칙

`docs/GUIDE.md` 2~4절이 정본입니다. 이번 세션에서 달라지거나 더해진 것만 적습니다.

- 작업자 모델은 다시 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다(Workflow 도구, 실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 지정). 2026-12-04의 "DS4.1만 사용"은 그 세션 한정이었습니다. 읽기 전용 검토에는 fable도 썼습니다. 동시 작업자 4개 상한은 그대로입니다.
- 수정 lane의 지시문은 `docs/utils/2026-12-13-native-fix-lanes/`에 있습니다. lane 이름이 `rw-`로 시작해야 기계 확인 script가 remote-web 변경을 허용합니다.
- 에이전트의 GUI: 격리 데이터로 앱을 띄우는 것과 그 창의 캡처는 허용, 창 조작(클릭·키 입력)은 하지 않습니다. `--data-dir` 없이 실행하지 않는 규칙은 그대로입니다.
- 게이트는 앱 검사를 다시 돌려 통과시키지 않습니다. 실패하면 `docs/GUIDE.md` 8.2절대로 원인을 찾습니다.
- 다른 lane이 여러 개 빌드 중일 때는 게이트를 돌리지 않습니다(부하로 앱 검사가 흔들림). 1개가 도는 동안의 게이트는 두 번 통과했습니다.
- 응답 형식과 Git 규칙(Conventional Commits, AI 트레일러 금지, force push 금지, 게이트 통과 뒤 푸시, 문서만 바꾼 커밋은 게이트 없이 푸시)은 그대로입니다.

## 6. 미해결 질문 / 사용자 확인 필요 항목

2026-12-14 갱신: 아래 1~5번은 원격 삭제 결정으로 해당 없습니다. 6번은 허용을 받아 내려받았습니다. 7번은 원격 미리보기 기능이라 재적용하지 않고, 남은 것은 2026-12-04의 원격 lane worktree 5개와 브랜치(미병합 커밋 `0a16ae36`과 미커밋 문서 변경 4개 포함)를 지워도 되는지의 확인입니다. 8~10번은 그대로 열려 있습니다.

1. 브라우저 터미널의 동기화 출력(DEC 2026): wasm32에서 vte가 `std::time::Instant::now()`로 panic할 수 있습니다(소스 판독, 실행 미확인). 추천은 에뮬레이터가 wasm32에서만 `web_time::Instant`를 쓰게 하는 것이고 Cargo·lock 변경 허락이 필요합니다. 대안은 wasm32에서 동기화 버퍼링을 끄는 것입니다(`2026-12-13-native-lane-rw-fix-terminal-session.md` 9절).
2. 브라우저 기본 동작(Ctrl+R·Ctrl+L·Ctrl+D)이 터미널 입력과 함께 일어납니다. 추천은 vendored eframe의 keydown에 앱 훅을 넣는 것이고 fork 수정 허락이 필요합니다(`-input.md` 9절).
3. 원격에서 에이전트 diff를 수락·거절할 화면(원본 claudeDiff 탭)을 구현할지와 어느 lane에서 할지(`-agent.md` 9절).
4. 원격 상태바의 IDE 표시를 위해 데스크톱 `status-ide.rs`를 UI crate로 옮길지(같은 절).
5. wasm 전용 접착 코드를 자동 검사로 실행하려면 wasm 검사 실행기(예: wasm-bindgen-test) 의존이 필요합니다. 지금은 브라우저 실기로 대신합니다(`2026-12-13-native-lane-rw-fix-protocol-errors.md`).
6. CI artifact `native-gate-logs`(run 49094642719, 181KB)를 내려받아도 되는지 물었고 답을 받지 못했습니다. 로컬 재현 방법이 생겨 꼭 필요하지는 않습니다.
7. `lane/rw-preview`의 미병합 커밋 `0a16ae36`(HWP 미리보기 요약과 분류)과 그 worktree의 미커밋 변경 4개를 병합할지 버릴지.
8. user-1의 "아이콘 위에서도 클릭이 안 된다"는 부분은 수정 전 코드에서도 재현되지 않았습니다. 사용자가 수정된 앱에서 직접 확인해 주기로 했습니다.
9. 글꼴 공유 버퍼는 앱이 끝날 때까지 메모리에 남고 상한은 384MiB입니다(넘으면 예전처럼 face마다 복사). 이 상한과, CoreText 호출(`system_fonts::os_fallbacks`)에 남는 자동 검사가 없는 점을 받아들일지 확인이 필요하면 `2026-12-13-native-lane-fix-desktop-2-fonts.md`를 봅니다. 메인은 그대로 두기로 했습니다.
10. 이전 HANDOFF 6절의 남은 질문(beta 기간과 대상, HTML 미리보기 두 행의 원본 동작, GPU 장치 손실 대응 범위, terminal-agent-19의 Option+E, 시험 알림 확인, 임시 폴더 정리, 실험 crate lockfile)은 그대로 열려 있습니다.

## 7. 환경 & 전제

- macOS 27.2(Apple Silicon), 저장소 `/Users/hyunseokbyun/development/TAIDE`, 브랜치 `to_rust_native`, cargo 1.100.0, bun.
- 빌드 디렉터리: `experiments/native-shell-spike/target`(게이트와 `start.sh`). lane 작업 공간: `/Users/hyunseokbyun/development/TAIDE-lanes/`(worktree, `targets/`, `logs/`).
- 명령:
    - 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`(24단계, 다음 로그 이름은 `gate-<월일><순번>`)
    - 수정 lane 지시문 생성: `bun docs/utils/2026-12-13-native-fix-lane-plan.ts --lane <lane> --base <커밋> --with <동시 lane,…> --date <QA 문서 날짜>`(`--date`를 빼면 `plan.json`의 날짜) → `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/<lane>.json docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts docs/utils/2026-12-13-native-fix-lanes/prompts/<lane>.md`
    - lane 결과: `bun docs/utils/2026-11-30-native-lane-summary.ts <task output>`, 기계 확인 `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`
    - 검토 표 재생성: `bun docs/utils/2026-12-13-native-review-summary.ts <workflow 출력> <json> <md>`
    - 그 밖의 명령(기능표 집계, 루트 workspace, TS 검사, 번들 조립)은 `docs/GUIDE.md` 4.5절과 이전 HANDOFF 7절
- 원격 자산과 앱 실행(자동 실기용):
    - `wasm-bindgen` CLI 0.2.129는 `experiments/native-shell-spike/target/tools/wasm-bindgen-0.2.129`에 설치돼 있습니다.
    - 자산 빌드: `bun scripts/build-remote-web.ts --out /Users/hyunseokbyun/development/TAIDE/experiments/native-shell-spike/target/debug/remote-public`(개발 빌드 실행 파일 옆). 2026-12-13 수정 전 실측은 wasm 27,661,735 bytes, 자산 47,972,239 bytes·7 files였고 수정 뒤에는 다시 빌드해야 합니다.
    - 앱 실행: `TAIDE_START_DIR=/private/tmp/taide-live-1213 ./start.sh --no-build --log <이름> <프로젝트 폴더>`(격리 데이터). 표본 프로젝트는 세션 임시 폴더에 있었으므로 새로 만들어야 합니다(Rust·TS·md·csv·svg·png·html·한글 이름 파일이 든 git 저장소).
    - 창 캡처: 프로세스의 창 ID를 `CGWindowListCopyWindowInfo`로 얻어 `screencapture -x -o -l <id> <파일>`. 수정 전후 캡처는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1213/`(저장소 밖)에 있습니다.
    - 원격 접속 켜기와 링크 발급은 앱 설정 화면에서만 됩니다(`remote_issue_link`, 비밀번호 없이 발급됨). 비밀번호를 설정하면 격리 실행이라도 Keychain에 `net.gumyo.taide.native-isolated` 항목이 생깁니다.
- CI: `to_rust_native` push마다 `ci.yml`이 돕니다(`frontend`, `rust`, `native`). `native` job은 로컬 게이트 script를 그대로 실행하고 실패하면 `native-gate-logs` artifact를 남깁니다. `gh run list --branch to_rust_native`로 확인합니다.
- 사용 한도: 이번 세션은 lane 4개 동시 실행으로 한도에 걸리지 않았습니다. 걸리면 `docs/GUIDE.md` 8.1절을 따릅니다.

## 8. 다음 세션 TODO (우선순위 순)

2026-12-14 갱신: 원격 삭제 결정으로 아래 2번(3차 lane), 4번, 5번과 3번 목록의 원격 항목은 하지 않습니다. 지금의 순서는 이렇습니다.

1. 3.2절의 lane 3개(`fix-desktop-flaky`, `rw-removal`, `fix-desktop-3`)를 끝내고 검수 → 병합 → 게이트 → 푸시 → 회수(3.2절의 병합 순서와 확인 목록).
2. CI `native` job 통과 확인(아래 1번의 남은 조건). 실패하면 실패한 검사를 같은 방법으로 진단하는 lane을 다시 돌립니다.
3. 원격 lane 잔재(worktree 5개와 브랜치)를 지울지 사용자에게 확인하고 정리합니다.
4. 아래 6번(데스크톱 화면 점검), 7번(release 확인), 9번(31-B4, 31-B7, 배치 32·33).

아래는 2026-12-13에 쓴 목록입니다(1번, 3번의 데스크톱 항목, 6~9번이 유효).

1. CI 실패 3건의 원인 진단과 수정(31-B2의 남은 조건).
    - 실패 검사: `git::editor_tests::실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다`, `shell::ipc_sync_tests::실제_app은_앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다`, `startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`
    - 로컬 재현: `taskpolicy -b cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir experiments/native-shell-spike/target --no-fail-fast -- --test-threads=4`. 2026-12-13에 1428 통과·2 실패(`application-startup-tests.rs:4412`에서 `(6, false)` 대 `(4, false)`, `editor-completion-consumer-tests.rs:431`에서 `.extra` 없음). 로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-repro-1213/slow-full-1.log`
    - 두 번째 CI(run 49108592271, `c424d3ec`)는 다른 검사 1건으로 실패했습니다: `editor_completion::consumer_tests::emmet_tests::native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다`. 실행마다 실패하는 검사가 달라지므로, 느린 기기에서 시점에 따라 결과가 갈리는 앱 검사가 지금까지 5건 드러난 셈입니다(CI 4건, 로컬 저우선순위 재현에서 1건 추가). `5ed292ab`의 CI(run 49112346666)는 다음 push로 취소됐습니다.
    - 세 번째 CI(run 49112956437, `bd7c1390`, 2026-12-13 22:03 시작)도 `native`의 `app 101`만 실패했습니다(나머지 23단계 0). 실패 검사 3건: `git::editor_tests::실제_app_충돌_파일은_…`(첫 CI와 같은 검사), `settings::settings_plugins_tests::실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다`, `shell::shell_layout_tests::실제_app_슬롯과_pane_분할선_끌기는_runtime_크기에_저장되고_다른_pane_누름은_그_pane으로_포커스를_옮긴다`. 지금까지 드러난 검사는 7건입니다(CI 6건, 로컬 저우선순위 재현에서만 나온 `native_ai_inline은_선택후보만_열려도_…` 1건). CI 로그에는 검사 이름만 있고 panic 메시지는 `native-gate-logs` artifact에 있습니다.
    - 2026-12-14부터 이 항목은 lane `fix-desktop-flaky`로 진행합니다(3.2절).
    - 재시도를 되살리지 않습니다. 원인을 제품 결함과 검사 결함으로 나눠 고치고 `docs/bug/`에 기록한 뒤 CI `native` job 통과를 확인합니다.
2. (2026-12-14 취소, 원격 삭제 결정) 3차 lane 3개를 동시에 실행합니다: `rw-fix-shell`, `rw-fix-git`, `rw-fix-preview-entry`. 기준 커밋은 그때의 HEAD입니다. `docs/GUIDE.md` 4절 절차 그대로(worktree → 지시문 생성 → 기록 커밋 → 실행 → 검수 → 병합 → 게이트 → 푸시 → 회수). `web-entry.rs`는 `rw-fix-git`과 `rw-fix-preview-entry`가 함께 고치므로 병합 때 충돌을 확인합니다.
3. 계획에 없는 나머지를 새 lane(예: `rw-fix-rest`, 지시문은 `fix-desktop-2.json`처럼 손으로 씀)으로 묶습니다. 근거는 각 QA 문서의 "남은 것"·"테스트 부채" 절입니다.
    - editor-core-5: 원격 view state 저장에 `firstPosition` 기준 위치가 없어 첫 표시 프레임이 데스크톱·Monaco의 스크롤 기준을 픽셀 값으로 바꿈(`-rw-fix-editor-core.md`)
    - editor-core-6: 접기 명령(`Intent::FoldDocument`)이 원격에서 동작하지 않음
    - 원격 LSP의 남은 차이: 완성·정의는 첫 서버에만 요청, 프로젝트 루트를 서버 루트로 사용, 파일 크기 제한 없음, `initialize`의 빈 `capabilities`(`-rw-fix-editor-lsp.md`)
    - 검색 패널을 닫은 뒤 도착한 바꾸기 결과의 알림을 데스크톱과 원격 모두 원본처럼 띄우기(`-rw-fix-explorer-search.md` 5절 9번, 추천안)
    - 죽은 persisted 터미널 세션을 원본처럼 처리(생존 확인 뒤 조용히 새 셸), spawn 응답 전 끊김으로 남는 고아 셸(`-rw-fix-terminal-session.md`)
    - 데스크톱 `editor-ai-edit.rs`의 `strip_code_fence`가 백틱만 있는 AI 응답에서 panic(원격은 고침, 데스크톱은 그대로. `-rw-fix-editor-ai.md`)
    - 원격 Outline·Git view가 아무것도 그리지 않음(Git은 `rw-fix-git`의 git-7과 함께 확인)
    - probe 목(`tools/m8-remote-rust-file-probe.ts`)이 `file_prune_mirrors`·`file_prune_untitled_mirrors`를 처리하지 않음
    - 시작 직후 메모리의 순간 최대가 1.2~1.3G입니다(2026-12-13 실측, `fix-desktop-2` 병합 전후 두 빌드 공통. 30초 뒤에는 211M로 내려감). 해제된 큰 블록(`Malloc Large (empty)`)이 수백 MB 잡혔다가 풀리는 형태라 시작 때 큰 임시 할당이 있습니다. 31-B4의 RSS 지표에 걸릴 수 있으니 원인(글꼴 DB 적재, 글꼴 파일 읽기, 세션 복원 중 미리보기)을 찾아 줄입니다. 측정 방법은 앱을 띄운 뒤 `vmmap --summary <pid>`
    - cap-2: 사이드바 제목(프로젝트 이름)이 가운데 정렬로 그려짐. `native/taide-native-ui/src/explorer.rs`의 header에서 `add_sized(…Label.truncate())`를 `crate::theme_editor::leading_label`로 바꾸고 제목 왼쪽 = 패널 왼쪽 + 8을 단언하는 검사를 더함(`2026-12-13-native-lane-fix-desktop-2-visual.md` 2.2절). 같은 행의 font-medium·tracking-wide 누락도 그 절에 있음
    - 화면 후보(원본 대조 뒤 판정): slot 헤더 닫기 버튼의 세로 위치 0.5px, 상태바 내용의 세로 가운데 0.5px, 언어 팝업의 폭·틀·선택 표시, 사용자 테마 행의 모서리·간격(같은 문서 6·7절)
4. 4차 `rw-fix-closing`을 실행합니다(원격 lane이 모두 병합된 뒤).
5. 브라우저 자동 실기: 자산과 앱을 다시 빌드하고(7절), 사용자에게 설정에서 원격 접속을 켜고 링크를 발급해 달라고 요청한 뒤, Chrome 자동화로 `docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md`의 U-1~U-H2와 각 수정 lane QA 문서의 실기 항목을 실행합니다. 결과를 체크리스트와 기능표 원격 30행에 반영합니다.
6. 데스크톱 화면 점검: 사용자 보고 4건이 모두 2026-12-04 이전 코드였습니다. 앱을 띄워 주요 화면을 캡처하고 원본 스크린샷(`docs/assets/screenshot.png`)·원본 CSS와 비교해 후보를 찾습니다. 사용자가 화면을 바꿔 주면 캡처할 수 있습니다.
7. 1차 후속 확인: `release.yml` native job의 workflow_dispatch 실제 실행, 번들 재생성 뒤 `LSMinimumSystemVersion` 11.0 확인.
8. 6절의 질문을 한 번에 모아 선택형으로 묻습니다(1~4번, 7번 우선).
9. 그 뒤는 이전 HANDOFF의 순서입니다: 31-B4 측정·판정, 31-B7 실제 앱 왕복, 배치 32(beta), 배치 33(TS 제거).

## 9. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드(역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법) |
| `docs/PROCESS.md` | 2026-12-13 세션의 체크리스트와 진행 기록(맨 위 "진행 중" 절), 그 아래는 2026-12-04 시점 기록 |
| `docs/acknowledge/2026-12-13-native-review-session-instructions.md` | 이번 세션의 사용자 문장과 답, 적용 |
| `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(+`.json`) | 검토 결과 요약과 행별 근거 |
| `docs/utils/2026-12-13-native-fix-lanes/` | 수정 lane 계획(`plan.json`), 공통 지시, 묶음별 finding 전문, lane 지시문과 작업자 지시문 전문(`prompts/`) |
| `docs/quality-assurance/2026-12-13-native-lane-*.md` | 수정 lane별 QA(판정 표, 원본 근거, 실패 검사 → 통과 기록, 실기 항목, 테스트 부채) |
| `docs/bug/2026-12-13-native-*.md` | 이번 세션에서 확정한 버그의 증상·원인·해결 |
| `docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md` | 원격 클라이언트 실기 체크리스트(U-1~U-H2, 전부 미실행) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/handoff/native-completion/00-README.md` 외 | 전환 인수인계 묶음(구조, 규칙, 영역별 남은 일, 배치 31~33). 2026-12-04 이전 기준이므로 최신 사실은 이 문서가 우선 |
| `docs/history/2026-12-13-process-archive-to-native-fix-lanes.md` | `docs/PROCESS.md`에서 옮긴 2026-11-09~12-04 완료 기록 |
