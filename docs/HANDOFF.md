# HANDOFF — 2026-12-16 저녁 갱신 (새 세션이 `fix-desktop-18` 을 병합, 나머지 lane 3개와 단축키 lane 진행. 아래 본문은 새벽 스냅샷에 저녁의 사실을 덧붙인 상태)

> 최종 갱신일: 2026-12-16 23:35 · 브랜치 `to_rust_native` · 마지막 게이트는 `gate-1216e`(`f29a8538`, `fix-desktop-11` 병합 뒤 21단계 통과). 2026-12-16 새벽에 정지됐던 lane 4개(`18`·`17`·`16`·`11`)는 모두 병합됐습니다. CI `native` 는 `fix-desktop-18` 병합 뒤 재시도 없이 연속 2회 통과했습니다(run 49780275418, 49787002403). 31-B2 는 `fix-desktop-11` 병합 뒤 연속 2회 통과하면 올립니다
> 지금 실행 상태의 정본은 `docs/PROCESS.md` 의 "새 세션" 줄 아래 체크리스트입니다.
> 멈춘 이유: 사용자 지시("지금 도는거까지만 하고 멈춰 이제 자야한느데 쿨러소리가 매우 시끄럽네 / 멈추고 새세션용 프롬프트와 문서 다고도화해놓고 새세션에서 정확하게 이어갈수있도록 프롬프트 준비해놔"). 선택형 질문에 "지금 멈춤"을 골라 실행 중이던 lane 4개를 정지했습니다. 새 세션 프롬프트는 `docs/handoff/native-completion/90-new-session-prompt.md` 입니다.
> 이 문서는 "지금 어디까지 됐는가"의 단일 진입점입니다. "어떻게 일하는가"는 `docs/GUIDE.md`이고, 어떤 실행 환경과 모델로 이어받든 그 문서를 먼저 읽습니다.
> 이전 HANDOFF는 git에 있습니다: 2026-12-13 스냅샷(저가 모델 구간 검토와 수정 lane 2차까지)은 `git show bd7c1390:docs/HANDOFF.md`, 2026-12-04 스냅샷(배치 31 게이트, 메인 채택 결정 표, 시도했다가 버린 것 목록)은 `git show a6f3c010:docs/HANDOFF.md`.
> 사용자 지시(2026-12-14): "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현". 같은 날 사용자 결정: native 원격 전체 삭제("원격브라우저등 remote 관련은 폐기"). 원문은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md`, `docs/acknowledge/2026-12-14-native-remote-removal.md`입니다.

## 0. 새 세션이 가장 먼저 할 일

1. `docs/GUIDE.md`, 이 문서, `docs/PROCESS.md`의 "진행 중: 저가 모델 구간 전체 검토·테스트" 절 가운데 2026-12-15~16 줄들, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md`(특히 6~8절)를 읽습니다.
2. 실제 상태를 확인합니다. 문서와 다르면 실제 파일을 믿고 문서를 고칩니다.
    - `git status`(깨끗해야 함), `git log --oneline -8`, `git worktree list`, `git branch --list 'lane/*'`
    - 남아 있어야 하는 worktree는 3.2절의 정지된 lane 4개(`fix-desktop-11`, `16`, `17`, `18`)입니다. 각 worktree 에는 미커밋 변경이 있어야 합니다(3.2절 표의 파일 수와 대조). 변경이 사라졌으면 그 lane 은 지시문만으로 처음부터 다시 돌립니다.
    - `bun docs/utils/2026-11-30-native-matrix-count.ts --areas --remote`(이 문서 기준: 619행, complete 584, partial 9, not-applicable 26, 원격 30행은 모두 not-applicable)
    - `gh run list --branch to_rust_native --limit 3`(마지막 push의 CI 결과. `fix-desktop-18` 이 병합되기 전에는 `native` 가 UI workbench 4건으로 실패하는 것이 정상)
    - `pgrep -fl taide-native-app`: 확인용 앱이 떠 있으면 그대로 둡니다(7절).
3. 8절의 TODO를 위에서부터 진행합니다. 첫 일은 정지된 lane 4개를 다시 시작하는 것입니다(3.2절의 명령).

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다. native 앱에는 원격 접속 기능이 없습니다(2026-12-14 사용자 결정으로 브라우저 클라이언트 crate와 앱의 원격 서버를 삭제).

## 2. 현재 목표

- 최종 목표는 그대로입니다: 원본 TS 화면·상태·상호작용을 재현한 native 앱으로 전환하고, 게이트와 beta를 거친 뒤 TS·Tauri·Monaco·xterm 코드를 제거합니다(`docs/handoff/native-completion/01-product-and-goal.md`, `20-gates-31-33.md`). 예외는 원격 접속 기능 하나입니다.
- 지금 하는 일: 2026-12-13 검토에서 확인된 결함과 그 뒤 드러난 데스크톱 결함을 lane으로 고치고 있습니다. 원격 쪽 결함은 고치지 않고 코드를 지웠습니다. 재시도 없는 게이트로 CI `native` job을 통과시키는 것(31-B2)이 가장 가까운 목표입니다.
- 지금까지 얻은 결론: 자동 검사가 모두 통과해도 화면 배치와 클릭, 느린 기기에서의 순서 경합은 잡히지 않았습니다. 2026-12-14에 흔들린 검사 일곱 개를 진단하니 원인이 모두 달랐고 그 가운데 둘은 제품 결함이었습니다(닫힌 프로젝트 정리와 화면 상태의 경합, 목록이 도착한 프레임의 클릭 버림).

## 3. 완료 / 진행 중 / 미착수

### 3.1 완료

2026-12-13의 완료 항목(검토 workflow, 수정 계획, 1차·2차 수정 lane, `fix-desktop-ui`, `fix-desktop-2`)은 이전 HANDOFF 3.1절과 `docs/PROCESS.md`에 있습니다. 아래는 2026-12-14~15입니다.

| 묶음 | 내용 | 커밋 | 근거 문서 |
| --- | --- | --- | --- |
| `rw-removal` | native 원격 전체 삭제: `native/taide-remote-web`, 앱 `remote-*.rs` 39개, 설정의 Remote 항목, `scripts/build-remote-web.ts`, probe 도구 4개, 게이트·CI·release의 원격·wasm 단계. 저장된 설정의 원격 필드와 Keychain 항목은 보존(검사 2개). 195개 파일, 71,247줄 삭제 | lane `e02a088e`, 병합 `1c908251` | `2026-12-14-native-lane-rw-removal-client.md`, `-server.md`, `-prune-docs.md` |
| `rw-removal-2` | 원격 전용 터미널 경로 삭제, 원격 검사와 함께 지워졌던 데스크톱 단언 6개를 데스크톱 검사로 옮김, 기능표 근거 정리, egui 기본 글꼴 고지 보강 | lane `a7a0bf85`(같은 병합) | `2026-12-14-native-lane-rw-removal-2-followup.md` |
| `fix-desktop-flaky` | CI에서 흔들린 앱 검사 일곱 개 가운데 여섯 개를 결정적 재현 뒤 수정. 제품 결함 2건(닫힌 프로젝트 정리와 shell 스냅샷 경합, 설정 Plugins 목록의 egui id 이동), 검사 결함 5건. 분할선 끌기 검사 1건은 미해결 | lane `9e664027`, 병합 `e3424cd9` | `2026-12-14-native-lane-fix-desktop-flaky-shell.md`, `-editor.md`, `docs/bug/2026-12-14-native-app-test-flake-*.md` 6개 |
| `fix-desktop-3` | AI 편집 응답 panic, HTML 표 병합 탐색, 시작 때 시스템 글꼴 파일 전체 읽기(시작 직후 메모리), 사이드바 제목·slot 닫기 버튼·상태바·언어 팝업·사용자 테마 행 배치. 바꾸기 알림과 파서 검사 범위는 결함 아님으로 판정 | lane `e36e995f`, 병합 `6c281fe9` | `2026-12-14-native-lane-fix-desktop-3-logic.md`, `-memory.md`, `-visual.md`, `docs/bug/2026-12-14-native-*.md` 6개 |
| 문서 | 기능표 머리말과 합계 갱신, `docs/GUIDE.md`의 원격 관련 줄 갱신, 자동 검사 기록 12절에 게이트 표 추가 | `505ca224` | `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 12절 |
| `fix-desktop-7` | 사용자 결정: html·htm·svg·csv의 기본 열기를 코드 편집기로, 우클릭의 열기 방식 선택을 양쪽으로(user-6) | lane `6f46f8c7`, 병합 `04496ffc` | `2026-12-14-native-lane-fix-desktop-7-open-default.md`, `docs/acknowledge/2026-12-14-native-text-preview-default-editor.md` |
| `fix-desktop-6` | Welcome 화면의 세로 가운데 배치·간격·제목 글꼴(user-5), 편집기와 터미널의 영역별 마우스 커서(user-7, 겹침 위젯 안쪽은 남음) | lane `6077373e`, 병합 `47c6ddc9` | `2026-12-14-native-lane-fix-desktop-6-welcome.md`, `-cursor.md` |
| `fix-desktop-5` | 설정에서 비동기 상태가 도착한 프레임의 클릭이 버려지던 곳 세 군데, 설정 글꼴 목록의 글꼴 파일 전체 읽기, 사이드바 전환 줄 아래 3px 틈, 설정 스위치 행 간격, 테마 버튼 hover, 언어 팝업 잘림, slot 닫기 글리프 | lane `20232cbe`, 병합 `8bb06afd` | `2026-12-14-native-lane-fix-desktop-5-settings.md`, `-visual.md` |
| `fix-desktop-8` | CI에서 새로 실패한 두 검사와 저우선순위 반복 실행으로 모은 흔들리는 검사 여섯 개(모두 검사 결함, 제품 코드 변경 없음) | lane `200c3d6d`, 병합 `92c3a316` | `2026-12-14-native-lane-fix-desktop-8-ci.md`, `-sweep.md` |
| `fix-desktop-4` | "열고 이동" 응답이 무관한 layout 변경에 버려지던 제품 경합(F12·F4·peek·문서 링크·breadcrumb·workspace symbol·F8), 종료 대기 중 닫힘 정리 유실, 종료 매달림(검사 helper 결함으로 판명), 부하에서만 실패하던 검사 네 종 | lane `da4fe692`, 병합 `d6f32254` | `2026-12-14-native-lane-fix-desktop-4-exit.md`, `-navigation.md`, `-overload.md` |
| `fix-desktop-10` | 편집기 겹침 위젯·색 상자의 마우스 커서, markdown 미리보기 글자 선택을 원본대로 끔, 설정 입력 행·검색 묶음 배치, toast 닫기 아이콘, rail 최근 프로젝트 글꼴 | lane `bc469006` | `2026-12-15-native-lane-fix-desktop-10-cursor.md`, `-visual.md` |
| `fix-desktop-9` | 시작 감시자 복원이 재검사를 알린 뒤에 잠금을 놓도록 순서 수정(제품), 늦은 재검사에 노출된 검사 9개와 CI 에서 실패하던 "열고 이동" 검사의 원인 두 가지 수정 | lane `1f3d6b8d` | `2026-12-15-native-lane-fix-desktop-9-restore.md`, `-remaining.md` |
| 의존 정리 | 앱 `Cargo.toml`의 쓰지 않는 `taide-font` 의존 삭제(사용자 답 "쓰지않는 font삭제") | `3c1d6579` | `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 5절 |
| `fix-desktop-14` | 프로젝트·pane·Markdown 분할선의 크기 조절 커서와 hover 색·누름 우선(user-9), 손잡이 전수 대조(Problems·Git 그래프 분리선, diff sash), slot 헤더를 끌어 재배치하는 새 기능(user-10, 닫은 뒤 놓는 두 단계 이동) | lane `1d892990`, 병합 `b079365b` | `2026-12-15-native-lane-fix-desktop-14-dividers.md`, `-slot-drag.md` |
| `fix-desktop-13` | 공용 버튼 helper 의 내용 가운데 정렬(user-8), `currentColor` SVG 아이콘 색(user-14), 버튼 훑기 검사 16개 화면, 가운데 안내 화면 공용 `centered_stack`(user-11)과 같은 종류 전수 대조 | lane `0fda1d6e`, 병합 `47fbd6e4` | `2026-12-15-native-lane-fix-desktop-13-buttons.md`, `-empty-states.md` |
| `fix-desktop-15` | 앱 단축키 41개 × 포커스 조건 4개 전수 단언, 제품 결함 2건(재지정한 편집기 위젯 기본 키, egui 키보드 배율), ⌘O 폴더 열기와 ⌘, 설정 열기 추가(user-16) | lane `73e1930a`, 병합 `78b3e4b4` | `2026-12-15-native-lane-fix-desktop-15-audit.md`, `-additions.md` |
| `fix-desktop-12` | 제자리 우클릭에 메뉴가 닫히던 결함(user-12, 편집기와 터미널), 모든 메뉴의 항목 아이콘 제거(user-13), 원본 기본 스크롤 막대의 공용 규칙과 다섯 곳 적용, 편집기 겹침 위젯 커서·찾기 위젯 바꾸기 버튼·small 글자 줄 높이·toast 닫기 판정 | lane `6db669ed`, 병합 `864ef33b` | `2026-12-15-native-lane-fix-desktop-12-context-menu.md`, `-scrollbar.md`, `-cursor.md` |
| `fix-desktop-16` | 우클릭 메뉴의 여닫는 동작(macOS 에서 모든 메뉴가 누를 때 열림, 밖 누름에 닫힘, 다른 자리 우클릭에 다시 열림, 편집기 고정 줄 메뉴 포함), 분할선의 놓은 뒤 색(user-17: 강조색은 선 위와 끄는 중에만)과 놓은 자리 유지·누름 초점, 헤더를 자기 slot 에 놓으면 무동작, 완성 목록·hover 문서·참조 peek 손잡이 커서, ⌃⌘I 수식 키 판정, 보조 창 단축키 43행 전수. 쓰이지 않는 메뉴 아이콘 정리(Lucide variant 27종, SVG 17개 삭제 `aefe7b3d`) | lane `9d65b43c`, 병합 `df610f12` | `2026-12-16-native-lane-fix-desktop-16-menus.md`, `-slot-drag.md`, `-cursors-keys.md`, `docs/bug/2026-12-16-native-menu-*.md`, `-divider-release-color.md` |
| `fix-desktop-17` | 버튼 훑기의 남은 화면(설정 언어 트리거, VSIX 후보 행, Problems 머리, toast 동작 버튼 커서, 원본이 사라진 초안의 안내 띠), 가운데 안내 화면(적재 중 spinner 제거, rail fallback 글의 줄바꿈과 한글 잘림, 글꼴·줄 높이), 기본 스크롤 막대의 남은 적용처(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, 커밋 textarea, 스니펫 편집기). 남은 화면 훑기와 일부 측정은 partial | lane `5c37abe9`, 병합 `d9eb9a5d` | `2026-12-16-native-lane-fix-desktop-17-button-sweep.md`, `-centered-states.md`, `-scrollbars.md`, `docs/bug/2026-12-16-native-button-*.md`·`-centered-*.md`·`-default-scrollbar-rest.md` |
| `fix-desktop-18` | CI `native` 실패 4건의 원인: 오류 화면 stack 글이 가로 가운데로 놓여 줄 머리가 잘리던 제품 결함(원본처럼 왼쪽 정렬, 상자는 내용 크기·최대 128px), 버튼 훑기 측정이 잘린 글의 전체 rect 를 재던 검사 결함(보이는 부분만 잼). 새 검사 5건은 옛 코드에서 실패함을 메인이 확인 | lane `c64f7560`, 병합 `51d3e685` | `2026-12-16-native-lane-fix-desktop-18-fallback-stack.md`, `docs/bug/2026-12-16-native-error-boundary-stack.md`, `2026-12-16-native-ui-test-build-dependent-measure.md` |
| 계약 manifest | AI provider 로 바뀐 생성 바인딩의 해시를 IPC 계약 manifest 에 반영(CI `rust` 실패 원인) | `eb65d442` | `docs/bug/2026-12-16-ipc-contract-manifest-bindings-hash.md` |
| `ai-providers` | AI provider 에 Anthropic·Gemini 추가(user-15, 원본에 없는 기능): 공용 crate 의 provider 식별자·Keychain 계정·provider 구현, native 설정 화면의 토큰 행과 provider 선택, 자동 완성·인라인 편집·커밋 메시지 경로. 실제 API 호출은 사용자 실기로 남아 기능표 settings-84·85 는 partial | lane `7453f425`, 병합 `f24db059` | `2026-12-15-native-lane-ai-providers-core.md`, `-native-ui.md`, `docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md` |

게이트(최신): `gate-1216d`(`aefe7b3d`, `fix-desktop-16` 병합과 SVG 17개 삭제 뒤, lane 1개가 도는 중) 21단계 모두 0: 앱 1708·inspection 18·UI 1219·editor 492·syntax 187·terminal 172·retained 10·공용 515. TS 검사 통과. 그 앞 `gate-1216c`(`d9eb9a5d`, `fix-desktop-17` 병합 뒤)는 앱 1700·UI 1208. 그 앞 `gate-1216b`(`51d3e685`, `fix-desktop-18` 병합 뒤)는 앱 1687·UI 1187, `gate-1216a`(`f24db059`)는 UI 1182 였습니다.

게이트(이전): `gate-1215d`(`864ef33b`, 사용자 보고 lane `fix-desktop-12`~`15` 를 모두 병합한 뒤, `ai-providers` lane 하나가 도는 중에 실행) 21단계 모두 0: 앱 1680·inspection 18·UI 1176·editor 492·syntax 187·terminal 172·retained 10·공용 512, 실패 0, clippy 7·fmt 5. 그 앞 `gate-1215c`(`78796e6f`, lane 14·13·15 병합 뒤)는 앱 1677·UI 1151, `gate-1215b`(`fix-desktop-9`·`10` 병합과 앱의 `taide-font` 의존 삭제 뒤)는 앱 1654·UI 1110 이었습니다. 그 앞 `gate-1215a`(`d6f32254`)는 앱 1648·UI 1094 였습니다. 직전 `gate-1214a`(`6c281fe9`)는 앱 1623·UI 1070이었습니다. 같은 커밋에서 TS `typecheck`·`lint`·`format:check` 통과, `bun run test` 2980 통과. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1215a`입니다. CI `native` job은 `6c281fe9`의 코드로 세 번 돌아 두 번 실패(새 검사 2건, 1건)·한 번 통과했고(run 49309628024), 실패한 검사는 `fix-desktop-8`이 고쳤습니다. `d6f32254` 뒤의 CI 결과는 `docs/PROCESS.md`에 적습니다.

### 3.2 진행 중 (정지된 lane 4개)

2026-12-16 저녁 새 세션의 진행(이 문단이 아래 표보다 새 사실입니다):

- 사용자 답(19:00, `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 9절): `fix-desktop-18` 하나를 먼저 돌리고 병합·게이트·푸시 뒤 `16`·`17`·`11` 을 함께 돌립니다(동시 실행은 셋까지). 단축키 후보 11개는 모두 넣습니다(새 lane `fix-desktop-19`, `fix-desktop-16` 병합 뒤 실행). AI provider 의 두 선택은 그대로 둡니다.
- 새 사용자 보고 user-17: 분할선을 끌었다 놓으면 색이 기본으로 돌아오지 않습니다. `fix-desktop-16` 의 slot-drag 묶음에 `sd16-divider-release-color` 로 더합니다.
- CI `rust` job 이 `77440f98`(run 49577297328)에서 새로 실패했습니다. `ai-providers` 가 바꾼 생성 바인딩의 해시가 계약 manifest 에 반영되지 않은 것이고 메인이 해시를 갱신해 푸시했습니다(`eb65d442`, `docs/bug/2026-12-16-ipc-contract-manifest-bindings-hash.md`).
- 단축키 lane `fix-desktop-19` 의 지시문(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-19.json`)은 써 두었고 worktree 는 아직 없습니다. `fix-desktop-16` 을 병합한 뒤 `base` 를 그때의 HEAD 로 채워 실행합니다.
- `fix-desktop-18` 은 19:42 에 끝나 병합했습니다(`51d3e685`, `gate-1216b` 통과). 아래 표의 `fix-desktop-18` 행은 정지 시점의 기록입니다.
- 남은 lane 3개(`16`·`17`·`11`)는 메인이 worktree 를 최신 메인(`ca8c5f62`) 위로 올린 뒤(미커밋 변경을 다시 적용, 겹치는 곳은 `fix-desktop-17` 의 `button-audit.rs` 하나) 19:56 에 함께 실행했습니다.
- `fix-desktop-17` 은 21:31 에 끝나 병합했습니다(`d9eb9a5d`, `gate-1216c` 통과). 아래 표의 `fix-desktop-17` 행은 정지 시점의 기록입니다.
- `fix-desktop-16` 은 21:56 에 끝나 병합했습니다(`df610f12`, SVG 삭제 `aefe7b3d`, `gate-1216d` 통과). 아래 표의 `fix-desktop-16` 행도 정지 시점의 기록입니다. `fix-desktop-11` 은 23:19 에 끝나 병합했습니다(`f29a8538`, `gate-1216e` 통과). 아래 표의 네 행은 모두 정지 시점의 기록이고 지금은 네 lane 모두 병합·회수됐습니다.
- CI 의 `native` 는 2026-12-16 밤 두 번 연속 앱 검사의 시간 초과로 실패했습니다(내장 TS 2건, 이어서 peek 닫힘 단언과 폴더 터미널 대기). 원인 후보는 앱 검사의 대기 반복 175곳이 기다리는 동안 CPU 를 계속 쓰는 것이고, lane `fix-desktop-21` 이 고칩니다(`docs/PROCESS.md`). 31-B2 는 partial 입니다.
- 2026-12-16 23:45 사용자 정지 지시("지금 1시간 30분 넘게도는 lane을 마지막으로 나머지 workflow는 끄고 멈춰"): `fix-desktop-19`(새 단축키 11개)만 끝까지 두고 끝나면 병합까지 한 뒤 멈춥니다. `fix-desktop-21`(앱 검사 대기 방식)은 23:46 에 정지했고 worktree 가 남아 있습니다(코드 변경 없음, 지시문에 "다시 시작할 때" 절). `fix-desktop-20`(남은 원본 대조 항목)은 지시문만 있고 시작하지 않았습니다.
- lane 결과에서 메인이 정한 것(분할선 hover 색 범위 등)은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 10절입니다.
- 실행 상태는 `docs/PROCESS.md` 의 "새 세션" 줄 아래 체크리스트가 정본입니다.

2026-12-16 00:25 에 사용자 지시로 lane 4개를 실행 도중 정지했습니다. worktree(`/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`, 브랜치 `lane/<lane>`)와 cargo target(`/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`)은 그대로 두었고, 정지 전 작업자의 변경은 커밋하지 않은 채 worktree 에 있습니다. 지시문(`docs/utils/2026-12-13-native-fix-lanes/<lane>.json`)과 작업자 지시문 전문(`prompts/<lane>.md`)에는 정지 시점의 상태와 이어받는 방법을 "다시 시작할 때" 절로 넣어 다시 생성해 두었습니다. QA 문서 날짜는 `2026-12-16` 입니다.

| lane | 기준 | 묶음(직렬) → 리뷰 → 수정 | 정지 시점 | worktree 의 미커밋 변경 |
| --- | --- | --- | --- | --- |
| `fix-desktop-18` | `27328e5e` | fallback-stack | 하나뿐인 묶음 진행 중 | 4개 파일(UI `button-audit.rs`, `error-boundary.rs` 와 그 검사). QA 문서 없음 |
| `fix-desktop-16` | `13141dd0` | menus → slot-drag → cursors-keys | menus 끝남, slot-drag 진행 중 | 23개 파일. QA `2026-12-16-native-lane-fix-desktop-16-menus.md`, 버그 문서 3개 |
| `fix-desktop-17` | `13141dd0` | button-sweep → centered-states → scrollbars | button-sweep 끝남, centered-states 진행 중 | 31개 파일. QA `2026-12-16-native-lane-fix-desktop-17-button-sweep.md`, 버그 문서 5개 |
| `fix-desktop-11` | `13141dd0` | typescript → remaining | typescript 진행 중 | 10개 파일. QA 초안 `2026-12-16-native-lane-fix-desktop-11-typescript.md`, 버그 문서 초안 1개 |

각 lane 의 내용:

- `fix-desktop-18`: 2026-12-16 00:05 CI(run 49565374049, `13141dd0`)의 `native` 실패 4건(UI `--test workbench` 의 오류 경계 fallback 검사). 흔들림이 아니라 CI 빌드 설정(`CARGO_PROFILE_DEV_DEBUG=0`)에서만 드러나는 결정적 실패이고 메인이 같은 설정으로 재현했습니다. 원인은 검사 도구가 scroll area 에서 잘려 보이는 글의 전체 rect 를 재는 것과, stack 글이 가로 가운데로 놓여 왼쪽이 잘리는 제품 결함 후보입니다. 진단 전문은 `docs/PROCESS.md` 2026-12-16 줄과 지시문에 있습니다. 이 lane 이 병합되기 전에는 모든 push 의 CI `native` 가 이 4건으로 실패하므로 네 lane 가운데 가장 먼저 끝냅니다.
- `fix-desktop-16`: 우클릭 메뉴의 여닫는 동작(밖 누름에 닫기, 다른 자리 우클릭에 다시 열기, macOS 에서 누를 때 열기), 쓰이지 않는 메뉴 아이콘 자산 제거, 헤더를 자기 slot 에 놓으면 무동작, 분할선 누를 때 초점, 겹침 위젯 손잡이 커서, 자동완성 단축키 수식 키, 보조 창 단축키 순회. 끝난 menus 묶음의 판정: 네 항목 fixed, `m16-unused-icons` 는 SVG 17개 삭제만 메인 몫으로 남음(결과의 '메인이 지울 파일:' 목록, QA 에도 있음).
- `fix-desktop-17`: 버튼 훑기 검사가 닿지 않은 화면, 가운데 안내 화면의 남은 것, 기본 스크롤 막대의 남은 적용처. 끝난 button-sweep 묶음의 판정: toast 액션 커서와 누락 원본 초안 띠 fixed, 검색 머리 버튼은 refuted(원본과 같음), 남은 화면 훑기는 partial(git stash 목록·커밋 상세·파일 이력, 태그 만들기·새 스니펫 파일 대화상자, plugin manager, status-error-banner, 프레젠테이션·스프레드시트 미리보기 도구 줄, outline 행, rail 그룹 머리, git 행 hover 아이콘은 새 하네스가 필요). 후보로 남긴 것: problems 패널 분리선이 원본보다 2.5px 아래, 충돌 배너의 좁은 폭에서 글과 버튼 겹침.
- `fix-desktop-11`: 흔들리는 검사 4차(내장 TS 검사의 지연 실측과 직렬화, 원인 미확정 검사 7건).

다시 시작하는 방법:

1. worktree 가 남아 있고 미커밋 변경이 있는지 확인합니다(`git -C /Users/hyunseokbyun/development/TAIDE-lanes/<lane> status --short`).
2. 실행 script 를 다시 만듭니다(`target/` 은 git 이 무시): `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/<lane>.json docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js --prompts docs/utils/2026-12-13-native-fix-lanes/prompts/<lane>.md`
3. Claude Code 에서는 `Workflow({scriptPath: "/Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-13-native-fix-lanes/target/<lane>.js"})` 로 새로 실행합니다. 이전 실행 ID 로 이어 가는 `resumeFromRunId` 는 같은 세션에서만 되므로 쓰지 않습니다. 새 실행은 첫 묶음부터 돌지만, 지시문의 "다시 시작할 때" 절에 따라 작업자가 worktree 의 변경과 QA 를 읽고 이어서 합니다(끝난 묶음은 검증 명령만 다시 돌려 확인). 다른 실행 환경에서는 `prompts/<lane>.md` 의 단계를 순서대로 실행합니다.
4. 네 개를 한꺼번에 돌리면 팬 소음과 부하가 큽니다. 사용자가 곁에 있을 때는 몇 개를 동시에 돌릴지 먼저 물어봅니다(8절 1번).

- 메인이 정한 후속 결정(`fix-desktop-16`·`17` 의 근거)은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 7절입니다.
- 끝나면 `docs/GUIDE.md` 4.3·4.4절대로 검수 → lane 브랜치 커밋 → `--no-ff` 병합 → 앱·UI `cargo check --all-targets`(앱은 `--features inspection`도) → 게이트 → TS 검사 → 푸시 → 회수 순서입니다. 같은 파일의 다른 부분을 고치는 곳: UI `button-audit.rs`·`error-boundary.rs`·`tests/workbench.rs` 의 `assert_fallback`(17 과 18), `shell.rs`(16은 메뉴와 slot 끌기·분할선, 17은 버튼 훑기), `explorer.rs`·`git-*.rs`(16은 메뉴, 17은 도구 줄·머리 버튼), `terminal_surface.rs`(16), 앱 검사 파일(11이 기존 파일, 16·17은 새 파일), 기능표. 병합 때 충돌을 확인합니다. 기능표 행 충돌은 양쪽 갱신 문장을 모두 유지합니다(같은 칸을 앞뒤로 덧붙인 경우가 대부분).
- `fix-desktop-16` 을 병합한 뒤 '메인이 지울 파일:' 목록의 SVG 를 `git rm` 하고 `cargo check` 로 참조가 남지 않았는지 확인합니다.
- 사용자 확인용 앱은 7절에 있습니다.

사용자에게 답을 기다리는 것(진행을 막지 않음)은 6절 7~9번입니다.

### 3.3 미착수 (순서는 8절)

| 항목 | 내용 |
| --- | --- |
| CI 확인 | 재시도 없는 게이트로 CI `native` job이 안정적으로 통과하는지(31-B2). 통과 3회(`88a75c6e`, `d39ee28d` run 49544128064, `f315a640` run 49551587396. 뒤의 둘은 같은 코드로 연속 통과), 그 사이 실패 2회(`0773030d`, `c72660cb`: 열고 이동 검사와 내장 TS 검사 3건). 열고 이동은 `fix-desktop-9` 가 고쳤고 내장 TS 검사는 고치지 않은 채 `d39ee28d` 에서 통과했으므로 흔들림이 남아 있습니다(`fix-desktop-11` 대상). 2026-12-16 00:05 의 `13141dd0`(run 49565374049)은 앱 검사 1680건은 모두 통과했지만 UI `--test workbench` 4건(오류 경계 fallback)이 실패했습니다. 흔들림이 아니라 CI 의 빌드 설정(`CARGO_PROFILE_DEV_DEBUG=0`)에서만 드러나는 결정적 실패이고 로컬에서 같은 설정으로 재현했습니다(`docs/PROCESS.md` 2026-12-16 줄). `fix-desktop-18` 이 고칠 때까지 push 의 `native` 는 그 4건으로 실패합니다. 31-B2 는 partial 입니다 |
| pane 분할선 끌기 검사 | CI에서 한 번 실패, 로컬에서 재현되지 않음. 실패 메시지에 진단 값(끌기 상태, 차단 조건, pass 수)을 넣어 두었으므로 CI가 다시 실패하면 그 메시지로 진단합니다 |
| 데스크톱 화면 점검 | 주요 화면을 캡처해 원본 스크린샷·원본 CSS와 비교해 후보를 찾음. 사용자가 띄워 둔 빌드를 직접 써 보며 알려 주는 방식이 가장 잘 잡았습니다 |
| release 확인 | `release.yml` native job의 workflow_dispatch 실제 실행, 번들 재생성 뒤 `LSMinimumSystemVersion` 11.0 확인. 2026-12-14에 release.yml의 원격·wasm 단계를 지웠고 실행해 보지 않았습니다 |
| 그 밖의 예전 항목 | 31-B4 release 측정·판정(시작 직후 메모리 최대치는 개발 빌드 실측 485M, 2026-12-13에는 1.2~1.3G), 31-B7 실제 앱 왕복, 배치 32·33. 내용은 2026-12-04 HANDOFF 3.3절 |

취소한 것(2026-12-14 원격 삭제 결정): 3차 lane(`rw-fix-shell`, `rw-fix-git`, `rw-fix-preview-entry`), 4차 `rw-fix-closing`, 브라우저 자동 실기, 2차 lane이 남긴 원격 쪽 partial, 미병합 커밋 `0a16ae36`(원격 HWP 미리보기)의 재적용. 2026-12-04의 원격 lane worktree 5개와 브랜치는 사용자 확인을 받아 지웠습니다.

## 4. 결정

### 4.1 사용자 결정

2026-12-13의 결정(검토와 모델, 수정 범위, 컴퓨터 사용 거절, 창 캡처 허용, 스크롤 지표, release job 유지)은 `docs/acknowledge/2026-12-13-native-review-session-instructions.md`와 이전 HANDOFF 4.1절에 있고 그대로 유효합니다(자동 실기는 원격 삭제로 대상이 없어짐).

| 결정(2026-12-14) | 내용 |
| --- | --- |
| 재개와 역할 | 메인은 orchestrator, 작업자는 Workflow 도구로 opus·sonnet, Agent 도구(서브에이전트) 금지 |
| CI 로그 | 실패한 CI 3회의 `native-gate-logs` artifact 내려받기 허용(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/`) |
| 원격 삭제 | native 원격 전체 삭제. Tauri와 함께 쓰는 공용 crate, 원본 TS·Tauri 앱은 건드리지 않음 |
| 원격 lane 잔재 | 2026-12-04의 원격 lane worktree 5개와 브랜치 삭제("ㅇㅇ") |
| 기본 열기 | html·htm·svg·csv는 코드 편집기가 기본("텍스트 형식 모두"). 원본과 다른 동작. `docs/acknowledge/2026-12-14-native-text-preview-default-editor.md` |
| 헤더 끌기(2026-12-15) | 배치된 프로젝트의 이름 줄을 끌어 재배치하는 기능 추가(원본에 없음). `docs/acknowledge/2026-12-15-native-slot-header-drag.md` |
| 메뉴 아이콘(2026-12-15) | 모든 우클릭·드롭다운 메뉴에서 항목 아이콘 제거(원본과 다름). `docs/acknowledge/2026-12-15-native-menu-icons-removed.md` |
| AI provider(2026-12-15) | Anthropic 과 Gemini 를 더하라는 지시(원본에 없는 새 기능). 메인이 정한 것: Tauri 화면은 생성 바인딩만 갱신, API key 를 Keychain 에 저장, Anthropic 은 Messages API 직접 호출(서버 쪽 거절 fallback 은 켜지 않음), Gemini 는 `generateContent`(Interactions API 가 아님). `docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md` |
| 단축키(2026-12-15) | Cmd+O 와 단축키 전수 점검·고도화 지시. 메인 해석은 acknowledge 6절 |
| 동시 lane 수(2026-12-16) | 정지된 lane 은 `fix-desktop-18` 하나를 먼저, 이어서 세 개를 함께. 동시 실행은 셋까지. `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 9절 |
| 새 단축키 11개(2026-12-16) | 새 명령이 필요한 후보를 모두 넣음(원본에 없음). 메인이 정한 동작과 키는 `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md` |
| AI provider 선택 유지(2026-12-16) | 서버 쪽 거절 fallback 을 켜지 않고 Gemini 는 `generateContent` 유지 |
| 한도 뒤 재개(2026-12-15) | "시작은 오후 7시부터"의 뜻을 물었고 답은 "지금 계속 진행". `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 5절 |

### 4.2 메인 채택 결정 (2026-12-14)

| 결정 | 기록 |
| --- | --- |
| 원격 삭제에 따르는 Cargo 변경(의존 제거, dev-dependencies 이동, lockfile 축소)은 삭제 결정에 포함된 것으로 해석. 의존 추가와 버전 변경은 하지 않음 | `docs/acknowledge/2026-12-14-native-remote-removal.md` 4절 |
| 작업자는 파일을 지울 수 없으므로 삭제 목록을 돌려받아 메인이 `git rm` | 같은 문서 4절, `rw-removal.json` |
| 제품 호출처가 삭제된 원격뿐이던 코드는 지우고, 원격 경로로만 단언하던 데스크톱 동작의 검사는 데스크톱 경로로 옮김 | `rw-removal-2.json` |
| "열고 이동" 응답의 판정은 원본 기준으로 좁힘(원본은 layout revision 같은 전역 변화로 이동을 버리지 않는다고 보고, lane이 원본을 확인해 같게 맞춤) | `fix-desktop-4.json` navigation 묶음 |
| 설정 글꼴 목록의 메모리는 공용 crate(`crates/taide-font`)를 바꾸지 않고 앱 쪽에서 `system_fonts` DB를 다시 쓰는 안 | `fix-desktop-5.json` settings 묶음 |
| 표 병합 색인은 거절 범위(병합 수 상한)를 바꾸지 않고 자료구조 메모리를 줄임(결과: 결함 아님으로 판정, 진행 중 병합은 열마다 하나) | `fix-desktop-5.json` visual 묶음 |
| minimap의 TextMate 줄당 시간 제한은 원본 그대로 둠. 내장 TS 검사는 2026-12-15 CI에서 3건 실패해 "그대로 둠"을 철회했고, 엔진을 띄우는 검사끼리만 검사 전용 잠금으로 직렬화하는 안을 후속 lane에서 원인 실측과 함께 판정(대기 시간과 게이트 설정은 그대로) | `docs/PROCESS.md` 2026-12-15 줄, `2026-12-14-native-lane-fix-desktop-4-overload.md` 4절 |
| 시작 감시자 복원의 재검사 알림은 잠금을 놓기 전에 하도록 고침(남은 경합의 근원) | `fix-desktop-9.json` restore 묶음 |
| markdown 미리보기 글자는 원본대로 선택을 끔 | `fix-desktop-10.json` cursor 묶음 |

2026-12-13의 메인 채택 결정은 이전 HANDOFF 4.2절에 있습니다.

## 5. 사용자 방향성 & 작업 규칙

`docs/GUIDE.md` 2~4절이 정본입니다. 이번 세션에서 확인한 것만 적습니다.

- 작업자 모델은 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다(실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 지정). 2026-12-14 지시에는 fable이 없어 작업자에 fable을 쓰지 않았습니다. 동시 작업자 4개 상한은 그대로입니다.
- 메인은 제품 코드를 직접 고치지 않습니다. 게이트에서 드러난 결함의 원인 수정도 lane으로 돌렸습니다. 메인이 직접 한 것은 병합, 충돌 해소(문서), `git rm`, 문서입니다.
- 실행 중인 작업은 사용자가 "멈춰"·"중단"이라고 명시하거나 선택형 질문에서 정지를 고를 때만 정지합니다. 소요 시간을 묻는 것은 정보 요청이므로 표로 답하고 계속 진행합니다.
- 에이전트의 GUI: 격리 데이터로 앱을 띄우는 것과 그 창의 캡처는 허용, 창 조작(클릭·키 입력)은 하지 않습니다. `--data-dir` 없이 실행하지 않습니다.
- 게이트는 앱 검사를 다시 돌려 통과시키지 않습니다. 실패하면 `docs/GUIDE.md` 8.2절대로 원인을 찾습니다. 다른 lane이 여러 개 빌드 중일 때는 게이트를 돌리지 않습니다.
- 검사 원칙(`docs/utils/2026-12-13-native-fix-lanes/fix-common-note.md`)에 2026-12-14의 경험을 더합니다: 흔들림은 부하로 가끔 실패시키는 것만으로 원인을 확정하지 않고 순서·지연 주입으로 결정적으로 재현한 뒤 고칩니다. 대기 조건은 단언할 상태 자체로 둡니다.

## 6. 미해결 질문 / 사용자 확인 필요 항목

1. user-1(탐색기 행 클릭)의 "아이콘 위에서도 클릭이 안 된다"는 부분은 수정 전 코드에서도 재현되지 않았습니다. 사용자가 수정된 앱에서 확인해 주기로 했습니다(2026-12-13).
2. 글꼴 공유 버퍼의 상한 384MiB와, CoreText 호출에 남는 자동 검사가 없는 점(`2026-12-13-native-lane-fix-desktop-2-fonts.md`). 메인은 그대로 두기로 했습니다.
3. egui 기본 글꼴 고지에서 Ubuntu-Light·NotoEmoji의 저작권자 줄을 crate에서 찾지 못해 적지 않았습니다(`THIRD_PARTY_LICENSES.md`, 출시 고지 검토 때 원문 확인. 31-B6).
4. (닫힘, 2026-12-15) 앱 `Cargo.toml`의 쓰지 않는 `taide-font` 의존은 사용자 답 "쓰지않는 font삭제"로 지웠습니다.
5. 우클릭 메뉴 문구 "다른 프로그램으로 열기…"는 앱 안의 에디터·미리보기 선택인데 외부 프로그램처럼 읽힙니다. Tauri 앱과 함께 쓰는 번역 파일이라 그대로 두었습니다.
6. 2026-12-04 HANDOFF 6절의 남은 질문(beta 기간과 대상, HTML 미리보기 두 행의 원본 동작, GPU 장치 손실 대응 범위, terminal-agent-19의 Option+E, 시험 알림 확인, 임시 폴더 정리, 실험 crate lockfile)은 그대로 열려 있습니다.

7. (닫힘, 2026-12-16) 사용자 답: 세 묶음 모두 넣음(11개). 결정과 설계는 `docs/acknowledge/2026-12-16-native-shortcut-new-commands.md`, lane `fix-desktop-19`. 아래는 물었던 내용입니다. 단축키 후보 가운데 새 명령이 필요해 더하지 않은 것: ⌘N 새 파일(탐색기 ⌘N 과 겹침), ⇧⌘N 새 창, ⇧⌘S 다른 이름으로 저장, ⌥⌘S 모두 저장, 탭 고정, ⇧⌘W 창 닫기, ⌃⌘F 전체 화면, ⌥Z 줄 바꿈, ⇧⌘M 문제 보기, ⌘J 패널, ⌃-·⌃⇧- 뒤로·앞으로. 2026-12-15 응답에서 표로 보여 주었고 답은 아직 없습니다(`2026-12-15-native-lane-fix-desktop-15-additions.md` 4.2절).
8. (2026-12-15~16) 사용자 실기로만 확인되는 것. 2026-12-16 저녁의 답은 "다 테스트는안해봤지만 거의다 정상"과 새 보고 user-17(분할선을 끌었다 놓으면 색이 돌아오지 않음, `fix-desktop-16` 에 넣음)입니다. 항목별 확인이 아니므로 아래는 그대로 미확인(실기)이고, 한글 조합과 AI provider 는 답에 없었습니다.
    - 화면: Welcome 버튼 정렬, 분할선 커서, 헤더 끌기, 바이너리 파일 안내 가운데, 편집기 빈 부분 제자리 우클릭, 메뉴 아이콘 없음, Open Plugins Folder 아이콘 색, ⌘O·⌘,
    - 한글 조합 중 ⌘P 같은 단축키가 먹는지(안 먹으면 winit vendor patch 가 필요해 Cargo 변경 허락을 구함)
    - AI provider: 설정 AI 구역에 Anthropic·Gemini 키를 넣어 모델 목록이 뜨는지, 자동 완성·인라인 편집·커밋 메시지가 되는지, 잘못된 키의 오류 문구(실제 호출은 과금). 확인되면 settings-84·85 를 complete 로 올림
9. (닫힘, 2026-12-16) 사용자 답 "그대로 둠". Anthropic 의 서버 쪽 거절 fallback 을 켤지, Gemini 를 Interactions API 로 옮길지(`docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md`). 메인은 둘 다 하지 않기로 정했고 사용자가 바꾸길 원하면 lane 으로 넣습니다.

원격에 관한 이전 질문(터미널 동기화 출력, 브라우저 기본 키 동작, 원격 에이전트 diff 화면, 원격 상태바 IDE 표시, wasm 검사 실행기, `lane/rw-preview`의 HWP 커밋)은 원격 삭제로 닫혔습니다.

## 7. 환경 & 전제

- macOS 27.2(Apple Silicon), 저장소 `/Users/hyunseokbyun/development/TAIDE`, 브랜치 `to_rust_native`, cargo 1.100.0, bun.
- 빌드 디렉터리: `experiments/native-shell-spike/target`(게이트와 `start.sh`). lane 작업 공간: `/Users/hyunseokbyun/development/TAIDE-lanes/`(worktree, `targets/`, `logs/`).
- 명령:
    - 병합 게이트: `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`(21단계: 빌드·검사 9, clippy 7, fmt 5. 다음 로그 이름은 `gate-<월일><순번>`). 2026-12-14 실측으로 약 7분 걸렸습니다(22:27 시작, 22:34 끝, 빌드 캐시가 있는 상태).
    - lane 지시문은 손으로 씁니다(`fix-desktop-4.json`이 예). `plan.json`과 `2026-12-13-native-fix-lane-plan.ts`는 2026-12-13 검토 finding의 배정 기록이고, 남은 lane은 원격 삭제로 취소됐습니다.
    - 실행 script와 지시문 전문: `bun docs/utils/2026-12-03-native-lane-script.ts <지시문.json> <out.js> --prompts <out.md>`
    - lane 결과: `bun docs/utils/2026-11-30-native-lane-summary.ts <task output>`, 기계 확인 `bash docs/utils/2026-12-04-native-lane-acceptance.sh <lane> <base>`
    - 앱 검사 반복 실행: `bash docs/utils/2026-12-14-native-app-test-repeat.sh <앱 Cargo.toml> <target-dir> <검사 이름 필터> <횟수> <test-threads>`
    - 흔들림 재현(저우선순위 전체): `taskpolicy -b cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <target> --no-fail-fast -- --test-threads=4`. 과부하는 `--test-threads=16`
    - 그 밖의 명령(기능표 집계, 루트 workspace, TS 검사, 번들 조립)은 `docs/GUIDE.md` 4.5절과 9절
- 사용자 확인용 앱(2026-12-16 기준): 병합된 개발 빌드를 격리 데이터로 띄워 둡니다. 명령은 저장소 루트에서 `CLAUDE_CONFIG_DIR=/private/tmp/taide-live-1214/claude experiments/native-shell-spike/target/debug/taide-native-app --data-dir /private/tmp/taide-live-1214/data <표본 프로젝트 폴더>` 입니다. 실행 파일은 `cargo build --manifest-path native/taide-native-app/Cargo.toml --locked --offline --target-dir experiments/native-shell-spike/target` 로 만듭니다. 표본 프로젝트는 2026-12-14 세션의 임시 폴더(`/private/tmp/claude-501/s/906397457640/scratchpad/live-project`)에 있었고 재부팅이나 정리로 사라질 수 있으므로, 없으면 새로 만듭니다(Rust·TS·md·csv·svg·png·html·한글 이름 파일이 든 git 저장소). 창 ID 는 `swift docs/utils/2026-12-14-native-window-list.swift <pid>` 의 출력에서 화면에 보이는(다섯째 열 true) 1400×900 창을 골라 `screencapture -x -o -l <id> <파일>` 로 찍습니다. lane 을 병합할 때마다 다시 빌드해 창을 바꿔 띄웁니다(메인이 띄운 프로세스만 pid 로 종료). 2026-12-16 00:33 에 띄운 것은 `f24db059` 빌드(AI provider 포함)이고 pid 는 91704 였습니다. 사용자가 닫았거나 재부팅했으면 떠 있지 않습니다.
- 루트 workspace 검사(공용 crate 나 `src-tauri/`, 생성 바인딩 `src/shared/api/bindings.ts` 를 고친 lane 을 병합할 때): `cargo fmt --all --check`, `cargo clippy --locked --offline --workspace --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast --locked --offline`(CI `rust` job 과 같은 범위. 2026-12-16 실측 2608 통과, 빌드 캐시가 있을 때 몇 분). 2026-12-16 새벽 `ai-providers` 병합 때는 일부 package 만 돌려 계약 manifest 의 바인딩 해시 검사를 놓쳤고 CI `rust` 가 실패했습니다(`docs/bug/2026-12-16-ipc-contract-manifest-bindings-hash.md`). 생성 바인딩이 바뀌면 `src-tauri/tests/fixtures/rust-native/ipc-contract-manifest.json` 의 `generatedBindings.sha256` 을 `shasum -a 256` 값으로 갱신합니다.
- CI 빌드 설정 재현: `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir <별도 target> --test workbench`. 로컬 게이트는 debug 정보가 있는 설정이라 이 차이로만 드러나는 실패를 잡지 못합니다.
- 디스크: 메인 native 빌드 캐시(`experiments/native-shell-spike/target`)는 2026-12-15 에 203GiB 까지 쌓여 한 번 비웠습니다. 여유가 줄면 `cargo clean --target-dir` 로 다시 비웁니다(그 뒤 게이트는 전체 빌드를 한 번 하며 9분쯤 걸렸습니다). lane target 은 lane 을 회수할 때 지웁니다. `targets/ai-providers`(24G)는 회수 대상입니다.
- 앱 실행(창 캡처와 메모리 확인용): `TAIDE_START_DIR=/private/tmp/taide-live-1214 ./start.sh --no-build --log <이름> <프로젝트 폴더>`(격리 데이터). 표본 프로젝트는 세션 임시 폴더에 새로 만듭니다(Rust·TS·md·csv·svg·png·html·한글 이름 파일이 든 git 저장소). 창 ID는 `CGWindowListCopyWindowInfo`로 얻어 `screencapture -x -o -l <id> <파일>`로 찍습니다. 2026-12-13의 캡처는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1213/`에 있습니다.
- CI: `to_rust_native` push마다 `ci.yml`이 돕니다. 새 push가 오면 앞 실행은 취소됩니다. 2026-12-16 밤부터 구조가 바뀌었습니다(`docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md`): `changes` job 이 바뀐 파일을 보고, 전부 `docs/**/*.md` 나 `docs/utils/**/*.json` 이면 `rust`·`native` 를 건너뜁니다(`frontend` 는 언제나 돎). `native` 는 게이트 script 를 묶음 4개(`app`, `app-extra`, `ui`, `crates`)의 병렬 job 으로 나눠 돌리고(`TAIDE_NATIVE_GATE_GROUPS`), 네 job 이 모두 success 여야 통과입니다. 실패하면 묶음마다 `native-gate-logs-<묶음>` artifact 를 남깁니다(실패 메시지는 artifact 의 로그에만 있음). `gh run list --branch to_rust_native` 와 `gh run view <id> --json jobs` 로 확인합니다. 로컬 병합 게이트는 그대로 21단계 전부입니다.
- 사용 한도: 2026-12-14는 lane 3~4개 동시 실행으로 한도에 걸리지 않았습니다(lane 하나에 작업자 토큰 약 90만~170만). 걸리면 `docs/GUIDE.md` 8.1절을 따릅니다.

## 8. 다음 TODO (우선순위 순)

1. 정지된 lane 4개를 다시 시작합니다(3.2절의 방법). 사용자가 팬 소음 때문에 멈췄으므로, 시작 전에 동시에 몇 개를 돌릴지 선택형으로 한 번 묻습니다(추천: `fix-desktop-18` 을 먼저, 나머지는 사용자가 고른 수만큼). 답이 없으면 `fix-desktop-18` 하나만 먼저 돌립니다.
2. 끝나는 lane 마다 검수 → 병합 → 게이트 → TS 검사 → 푸시 → 회수. 순서는 `fix-desktop-18`(CI 를 되살림) → `16` → `17` → `11` 을 권합니다. 병합한 뒤 앱을 다시 빌드해 사용자 확인용 창을 바꿔 띄웁니다.
3. 같은 때에 사용자에게 6절 7~9번을 묻습니다(단축키 후보, 실기 결과, AI provider 실제 키 확인).
4. CI: `fix-desktop-18` 병합 뒤 push 의 `native` job 결과를 모읍니다. 새 push 는 앞 실행을 취소하므로 실행 중에는 푸시를 미룹니다. 실패하면 artifact 의 로그에서 실패 검사와 메시지를 뽑아 원인을 진단합니다(흔들림인지 빌드 설정 차이인지 먼저 가름. 7절의 CI 설정 재현 명령).
5. 31-B2 판정: CI `native` job이 재시도 없이 연속으로 통과하면 complete로 올립니다(`20-gates-31-33.md`). `d39ee28d`·`f315a640` 은 연속 통과였고 `13141dd0` 은 UI 4건으로 실패했습니다.
6. 남은 후보(lane 으로 넣을지 판단): `fix-desktop-17` 이 남긴 훑기 미실시 화면과 후보 2건, 참조 peek 손잡이의 끝 방향 커서, 공용 HTTP 클라이언트의 redirect 때 API key 헤더 처리, `targets/ai-providers` 회수.
7. 데스크톱 화면 점검(3.3절), release 확인(3.3절).
8. 그 뒤는 2026-12-04 HANDOFF의 순서입니다: 31-B4 측정·판정, 31-B7 실제 앱 왕복, 배치 32(beta), 배치 33(TS 제거).

lane이 남긴 테스트 부채와 후보는 각 QA 문서의 "테스트 부채"·"남은 후보" 절과 `docs/PROCESS.md`의 "남은 것" 줄에 있습니다.

## 9. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/GUIDE.md` | 운영 가이드(역할, 규칙, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법) |
| `docs/PROCESS.md` | 체크리스트와 진행 기록. 맨 위 "진행 중: 저가 모델 구간 전체 검토·테스트" 절에 2026-12-13~14 기록 |
| `docs/acknowledge/2026-12-14-native-fix-session-instructions.md`, `2026-12-14-native-remote-removal.md` | 2026-12-14의 사용자 문장과 답, 원격 삭제 결정과 적용 |
| `docs/acknowledge/2026-12-13-native-review-session-instructions.md` | 2026-12-13의 사용자 문장과 답 |
| `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(+`.json`) | 검토 결과 요약과 행별 근거 |
| `docs/utils/2026-12-13-native-fix-lanes/` | 수정 lane 지시문(`<lane>.json`), 공통 지시, finding 전문, 작업자 지시문 전문(`prompts/`) |
| `docs/quality-assurance/2026-12-13-native-lane-*.md`, `2026-12-14-native-lane-*.md` | lane별 QA(판정 표, 원본 근거, 실패 검사 → 통과 기록, 실기 항목, 테스트 부채) |
| `docs/bug/2026-12-13-native-*.md`, `2026-12-14-native-*.md` | 확정한 버그의 증상·원인·해결 |
| `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` | 자동 검사 게이트 기록(12절에 2026-12-13~14 게이트 표) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/handoff/native-completion/00-README.md` 외 | 전환 인수인계 묶음(구조, 규칙, 영역별 남은 일, 배치 31~33). 최신 사실은 이 문서가 우선 |
