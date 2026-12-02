# HANDOFF — 2026-12-01 세션 스냅샷

> 최종 갱신일: 2026-12-01 · 대응 코드: 브랜치 `to_rust_native`, 마지막 코드 커밋 `8edd2039`(boundary-2 병합본, 최종 게이트 통과). 그 뒤 커밋은 문서와 `start.sh`뿐입니다.
> 이 문서는 새 세션의 단일 진입점입니다. 이전 HANDOFF(2026-10-09)는 Git 이력에 있습니다.
> 복기 신뢰도: 이 세션은 2026-11-09에 시작해 2026-11-30~12-01에 이어졌고 중간에 대화가 한 번 압축됐습니다. 2026-11-30 저녁 이전 구간(W5~W7)은 압축 요약과 `docs/PROCESS.md` 기록으로만 복기했습니다. 그 구간의 세부는 `docs/PROCESS.md` "기록" 절과 각 lane QA 문서가 정본입니다.

## 1. 프로젝트 한 줄 정의

TAIDE는 Tauri + React/TypeScript로 만든 데스크톱 IDE이고, 지금은 UI까지 Rust-native(egui/eframe 0.36.2, `native/` 아래 crate)로 옮기는 전환을 진행 중입니다.

## 2. 현재 목표

- 최종 목표: 원본 TS 화면·상태·상호작용을 그대로 재현한 native 앱으로 전환하고, 게이트(구조·실기·성능·보안·서명)와 beta를 거친 뒤 TS·Tauri·Monaco·xterm 코드를 제거합니다(`docs/handoff/native-completion/01-product-and-goal.md`, `20-gates-31-33.md`).
- 현재 마일스톤: 기능표(`docs/quality-assurance/2026-10-09-native-function-matrix.md`)의 미완료 행을 모두 닫는 것. 행 직접 집계 complete 584 / 분모 590 (99.0%).
- 직전 작업: 2026-12-01에 lane 7개(status-strings, checksheet, shell-15, widgets-3, editor-defaults, followups-2, boundary-2)를 병합했고, 사용자가 "지금 도는 workflow 3개까지만 하고 docs를 최신으로 맞춘 뒤 끝낸다, 이후 작업은 나중에"라고 지시해 멈췄습니다. 이어서 `/prepare-new`로 이 문서를 만들었습니다.

## 3. 완료 / 진행 중 / 미착수

### 3.1 완료 (2026-11-30~12-01, 상세는 `docs/PROCESS.md` "기록" 절)

| 묶음 | 내용 | 커밋 | 근거 문서 |
| --- | --- | --- | --- |
| W5 병합과 게이트 수정 | git-diff·editor·editor-langsvc·misc·commands-ui lane 병합, 정지 검사 2건과 `editor_fonts` 실패 수정, cargo 1.100 레이아웃 대응(`native/taide-native-app/tests/support/lsp-mock.rs`) | `2d705941`까지 | `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` |
| W6 (lane 4개) | 색 장식·색 선택기, 공용 버튼·스크롤·메뉴, 편집기 액션·구문 강조 복사·Paste As, 휴지통 주입 포트·Markdown 표 접근성·diff 원본 기능 3종 | `27d98d7a`까지 | `docs/quality-assurance/2026-11-30-native-lane-*.md` |
| W7 (lane 4개) | 색 선택기 명령 연결, 대화상자 닫힘 전환 입력 차단, TS/JS 내장 서비스(JavaScriptCore), 편집기 그리기의 세 단계 분리와 편집기 영역·루트 경계 | `cd3effa5`까지 | 같은 날짜의 lane QA, `docs/research/2026-11-30-native-typescript-service-jsc-spike.md` |
| status-strings | 상태 표시줄 내부 오류 문자열 105곳을 원본 표면·실패 기록(`FailureLog`)으로 이전, status 필드 제거. commands-ui-96 complete | `49b8e046` | `2026-12-01-native-lane-status-strings-*.md` |
| checksheet | 사용자 실기 체크시트 | `e923a69b` | `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` |
| shell-15 | 기본 데이터 경로·Keychain 서비스명 승계, 파일 로그, Tauri 앱과의 동시 실행 방지. shell-15 complete | `86331e61` | `2026-12-01-native-lane-shell-15-*.md` |
| widgets-3 | 남은 버튼·명령 목록·스크롤 화면의 공용 위젯 이전. commands-ui-68·71·77 complete | `48b037d5` | `2026-12-01-native-lane-widgets-3-*.md` |
| editor-defaults | 선택 텍스트 끌어 옮기기(editor-94 complete), 안내 말풍선(editor-95 partial), 관찰 실패 인라인 오류(settings-78 complete), editor-96 not-applicable | `25923a99` | `2026-12-01-native-lane-editor-defaults-*.md` |
| followups-2 | 게이트를 흔들던 검사 3건의 원인 수정(완성 세션 재요청 `cache::retarget`, 아웃라인 검사, `taide-infra` PTY 해제 순서), 작은 정리 4건 | `849414d6` | `2026-12-01-native-lane-followups-2-*.md` |
| boundary-2 | 장애 경계를 탭 내용·프로젝트 편집기 영역·탐색기·상태 표시줄·루트 밖 UI로 확대. shell-12·commands-ui-82는 partial 유지 | `4f0f113a`, `8edd2039` | `2026-12-01-native-lane-boundary-2-*.md` |
| 문서·도구 | PROCESS 옛 절 보관, 사용자 결정 기록, 에이전트 실행 확인 4건, `start.sh`, 집계 스크립트의 `--areas` | `c24062ea`까지 | `docs/history/2026-12-01-process-archive-to-native-batch-24.md`, `docs/quality-assurance/2026-12-01-native-agent-run-permissions.md` |

최종 병합 게이트(`8edd2039`, 실행 중인 lane 없음): 앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1201g`.

### 3.2 진행 중

없습니다. 실행 중인 workflow, lane worktree, lane 브랜치, 미커밋 변경이 없습니다.

### 3.3 미착수 (기능표 미완료 6행 포함)

| 항목 | 상태 | 다음 한 줄 |
| --- | --- | --- |
| shell-12, commands-ui-82 (장애 경계) | partial | Diff·ClaudeDiff 탭 내용과 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 주변 chrome을 `PaintStage` 형태로 나눠 pane 경계 안에 넣는 lane을 만듭니다. 근거 `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 7.1절, `…-tab-contents-b.md` 7절 |
| editor-95 (안내 말풍선) | partial | `native/taide-native-ui/src/editor-message.rs`의 `Messages`를 git diff 보기(`native/taide-native-app/src/domains/git.rs`, `native/taide-native-ui/src/diff-view.rs`)와 peek 미리보기 편집기(`native/taide-native-app/src/editor-locations.rs`)에 연결하고, 기존 코드 동작 말풍선(`native/taide-native-ui/src/editor-code-actions.rs`)을 이 위젯으로 통합합니다 |
| terminal-agent-19, preview-14, preview-15 | partial | 사용자 실기 결과(체크시트 C·D절)를 받아 판정합니다 |
| 사용자 실기 전체 | 미착수 | 사용자가 체크시트 A~N·Q·O·R절을 실행하고 실패·건너뜀 항목을 알려 줍니다 |
| 에이전트 실행 확인 6건 | 미착수 | 사용자의 해당 절 실기 전후에 실행합니다(`docs/quality-assurance/2026-12-01-native-agent-run-permissions.md` 2절) |
| 배치 31 | 미착수 | 31-A1 편집기 상태 이동부터(`native/taide-native-app/src/application.rs`의 루트 구조체 필드 110개 중 편집기 소유 필드를 `domains/editor.rs`의 `State`로). 절차는 `docs/handoff/native-completion/20-gates-31-33.md` 1절 |
| 배치 32, 33 | 미착수 | 각 진입 조건이 채워진 뒤(같은 문서 2·3절) |

## 4. 의사결정 요약

### 4.1 사용자 결정

| 결정 | 내용 | 기록 |
| --- | --- | --- |
| 2026-11-30 자동 진행 | 사용자가 정해야 하는 내용도 원본 TAIDE를 확인해 추천안으로 자동 진행하고, 고도화 여지가 있으면 확장 설계로 구현 | `docs/PROCESS.md` "기록" 절 |
| 2026-11-30 workflow 정책 | 메인은 분해·병합·게이트·Git만, 작업자는 Workflow 도구로만(구현·수정 opus·xhigh, 리뷰 sonnet·xhigh), Agent 도구 금지, 동시 lane 4개까지 | `docs/acknowledge/2026-11-30-native-workflow-policy.md` |
| 2026-12-01 결정 8건 | 실기는 사용자가 직접, P01~P15 실행 전부 허용, shell-15는 Tauri와 같은 경로로 구현, 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계는 게이트 통과 뒤 위임, 휴지통 R1 종결, PROCESS 옛 절 이동 | `docs/acknowledge/2026-12-01-native-user-decisions.md` |
| 2026-12-01 중단 | workflow 3개까지만 하고 문서를 최신으로 맞춘 뒤 종료, 이후 작업은 나중에 | 같은 문서 "같은 날 추가 지시" |

### 4.2 메인 채택 결정 (기각된 대안 포함)

| 결정 | 기각된 대안 | 기록 |
| --- | --- | --- |
| 장애 경계는 입력·그리기·적용 세 단계, 편집기 영역 경계는 프로젝트 단위와 pane 단위 두 겹, 판정은 다른 행과 같은 기준 | 모든 경계를 `AssertUnwindSafe`로 감싸기, 체크포인트 복원, 픽셀 실기 전까지 partial | `docs/acknowledge/2026-11-30-native-error-boundary-stages.md` |
| TS/JS 내장 서비스 엔진은 시스템 JavaScriptCore | 임베디드 JS 엔진 crate 추가, 순수 Rust 축소안 | `docs/acknowledge/2026-11-30-native-typescript-service-engine.md` |
| 휴지통 이동을 주입 포트로 분리 | 실제 휴지통에서 검사 실행, `--skip` 유지 | `docs/acknowledge/2026-11-30-native-trash-injection-port.md` |
| shell-15의 경로·Keychain·로그·Tauri 소켓 공유 | 새 경로 복사 이관, 잠금 파일, debug 빌드 전용 identifier | `docs/acknowledge/2026-12-01-native-shell-15-data-path.md` |
| editor-94~96 등록, editor-96은 원본 결함 비재현으로 not-applicable, 관찰 실패는 인라인 오류만 | 범위 밖으로 두기, 무확인 LS·PS 제거 재현, 삭제 초안 화면까지 구현 | `docs/acknowledge/2026-12-01-native-editor-original-defaults.md` |
| 기능표에 git-66~68, editor-92·93 등록, 전역 ⌘N 제거, 실행 경로 없는 명령은 키바인딩 편집기에서 비활성 행, 번들 테마 색 `#083080`, editor-72 표의 행 단위 Ui, shell-5 vendored egui 읽기 전용 조회, shell-3 vendored eframe dev 의존 제거, Paste As는 picker 없이 유지 | 각 항목의 대안은 lane QA 문서에 있음 | `docs/PROCESS.md` "기록" 절의 "메인 채택" 줄, `docs/quality-assurance/2026-11-30-native-lane-*.md` |
| 완성 목록은 공급자 집합이 바뀌어도 닫지 않고 재요청, 포인터 hover focus는 메뉴를 스크롤하지 않음, 대화상자 닫힘 전환 200ms 동안 아래 화면 입력 차단 | 세션 닫기, hover에도 보이도록 스크롤 | `2026-12-01-native-lane-followups-2-ai-completion-race.md`, `docs/PROCESS.md` 게이트 수정 줄 |
| Lucide `Music` 유지, SIGHUP을 무시하는 child의 강제 종료 승격은 하지 않음 | 삭제, SIGKILL 승격(공용 crate의 새 종료 정책) | `docs/PROCESS.md` followups-2 줄 |
| 게이트 판정: 부하 중 실패는 단독 재실행으로 가르고, 흔들리는 검사는 건너뛰지 않고 원인 조사 lane을 둠 | 검사 건너뛰기, 제한 시간 늘리기 | `docs/memory/2026-10-28-native-lane-operations.md` 6절 |

### 4.3 시도했다가 버린 것 (같은 시도를 반복하지 않습니다)

- AI 인라인 검사의 대기 조건만 "후보 목록에 `con` 있음"으로 바꾸는 수정: 12회 중 5회 실패했습니다. 원인은 검사 대기가 아니라 완성 세션이 닫히는 제품 결함이었습니다.
- 공용 대화상자의 첫 focus에서 sizing pass 조건만 지우는 수정: 설정 대화상자 검사 2건이 깨졌습니다. sizing pass에서도 요청하되 대기 표시는 그리기 단계까지 유지하는 것이 최종 수정입니다.
- 자동 진행 방침을 별도 정책 문서(acknowledge 폴더의 auto-decisions 파일)로 쓰는 일: 실행 환경의 권한 분류기가 쓰기를 거절했고 우회하지 않았습니다. 그 파일은 없습니다. 사용자가 2026-12-01에 "만들지 않음"을 골랐습니다.
- 셸 변수로 만든 경로를 지우는 삭제 명령: 안전 검사가 막습니다. lane target 회수는 `cargo clean --target-dir <절대 경로>`만 씁니다.

## 5. 사용자 방향성 & 작업 규칙

- 응답: 한국어 존댓말, 첫 줄에 답이나 다음 행동, 현재 상태 한 줄, 절차는 번호 목록, 그룹당 5개 이하, 이모지·아스키아트 금지, 마무리 인사 없음, 작업 중 만든 약어를 설명 없이 쓰지 않음(output style `llm-rules`).
- 소요 시간 질문에는 관측 근거가 있는 단계별 표로 답합니다. 시간 질문은 중단 지시가 아닙니다.
- 실행 중인 workflow는 사용자가 "멈춰"·"중단"이라고 명시할 때만 정지합니다.
- 서브에이전트(Agent 도구)를 쓰지 않습니다. 작업자는 Workflow 도구로만 실행하고 script에 모델을 명시합니다.
- 결정을 물어야 할 때는 질문과 선택지 형태로 한 번에 모으고 추천안을 먼저 둡니다. 설계·범위 결정은 원본을 확인해 추천안으로 자동 진행합니다.
- 실기는 사용자가 직접 합니다. 에이전트는 GUI를 띄우지 않고 합성 OS 입력을 보내지 않습니다.
- 전환의 기준은 원본 재현입니다. 새 기능·새 디자인을 만들지 않고, 원본 결함은 억지로 재현하지 않습니다.
- 코드: 주석을 새로 쓰지 않음(공개 API의 영어 doc 주석만 예외), 의미 있는 리터럴은 상수, `#[allow]`·`#[ignore]`·검사 기대값 조작 같은 우회 금지, 근본 원인 수정, 사용자 문구는 `taide-locale` 카탈로그 키.
- 검사: 실제 휴지통·Keychain·홈 디렉터리·네트워크에 닿지 않게 임시 디렉터리와 주입 포트를 씁니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- Git: Conventional Commits(type 영어, 설명 한국어), AI 트레일러 금지, force push 금지, 메인 트리에서는 파일을 지정해 스테이징, 게이트 통과 뒤 푸시. 이 저장소는 `git config llm-rules.auto-commit`·`auto-push`가 true입니다.
- 문서: 작업 상태는 `docs/PROCESS.md`, 결정은 `docs/acknowledge/`(결정 1건 = 파일 1개), 검증과 테스트 부채는 `docs/quality-assurance/`. 외부 오픈소스를 참고해도 문서·코드에 이름과 경로를 남기지 않습니다.
- 보호: `.env`·`secrets/`·키 파일은 읽지도 쓰지도 출력하지도 않습니다. `experiments/native-shell-spike/target/TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`을 지우거나 덮어쓰지 않습니다(2026-12-03 확인: 두 번들은 지금 디스크에 없습니다. 그 `target` 디렉터리의 생성 시각은 2026-11-30 08:02이고 지운 기록은 없습니다. `package-spike.sh`를 실행하지 않는 규칙은 그대로입니다). 동결 `native/taide-remote-web`의 소스는 바꾸지 않습니다.

## 6. 미해결 질문 / 사용자 확인 필요 항목

1. 세션 목표 hook: "원본 확인 뒤 추천안으로 자동 진행하며 각 단계를 계속 진행한다"는 목표가 Stop hook으로 걸려 있습니다. 2026-12-01의 중단 지시가 우선이라 멈췄습니다. 새 세션에서 계속할지는 사용자가 정합니다.
2. beta 기간 길이와 대상(배치 32-4).
3. GPU 장치 손실 대응 범위. 추천은 실기(체크시트 F절)로 현재 동작을 먼저 기록한 뒤 설계하는 것입니다.
4. 성능 게이트(31-B4)의 측정 횟수와 통계 기준, Tauri 기준선 재측정 여부, native release 프로필 추가 여부.
5. 번들 identifier와 번들 생성 방식, hardened runtime·entitlements(31-B6).
6. terminal-agent-19: 실기 C-2에서 Option+E가 `é`로 조합되면 winit을 vendor해 고칠지(추천) 차이로 기록할지.
7. 기존 코드 동작 말풍선을 `editor_message::Messages`로 통합할지. 추천은 통합이며 아직 실행하지 않았습니다.
8. 완성 목록이 보이는데 focus된 항목이 없을 때 Tab이 AI 제안 수락으로 가는 차이를 고칠지(`2026-12-01-native-lane-followups-2-ai-completion-race.md` 5절).
9. 2026-12-01 12시대에 에이전트가 보낸 시험 알림("TAIDE checksheet")이 실제로 보였는지와 발신자 이름(체크시트 I-3).
10. 시스템 임시 폴더의 `taide-native-file-log-<uuid>` 디렉터리 1개(검사 실패 실행의 잔여물)를 지울지.

## 7. 환경 & 전제

- macOS(Apple Silicon), 저장소 `/Users/hyunseokbyun/development/TAIDE`, 브랜치 `to_rust_native`.
- 툴체인: rustup stable(cargo 1.100.0, 2026-11-22 갱신), bun. 테스트 실행 파일이 `debug/build/<crate>/<hash>/out`에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다.
- 빌드 디렉터리: `experiments/native-shell-spike/target`. lane 작업 공간: `/Users/hyunseokbyun/development/TAIDE-lanes/`(지금은 `logs/`와 빈 `targets/`만 있음).
- 명령: 병합 게이트 `bash docs/utils/2026-11-03-native-merge-gate.sh <로그 디렉터리>`, 집계 `bun docs/utils/2026-11-30-native-matrix-count.ts [--areas]`, lane 결과 요약 `bun docs/utils/2026-11-30-native-lane-summary.ts <task output>`, lane script `docs/utils/2026-11-09-native-lane-workflow.js`.
- 앱 실행(사용자): `./start.sh`(격리 데이터 `/private/tmp/taide-checksheet/data`), `--release`, `--no-build`, `--log <이름>`, `--real-data`, `--fallback <영역>`.
- `--data-dir` 없이 native 실행 파일을 켜면 실제 사용자 데이터(`~/Library/Application Support/net.gumyo.taide`), 실제 Keychain(`net.gumyo.taide`), 실제 로그(`~/Library/Logs/net.gumyo.taide/TAIDE.log`)를 씁니다.
- `/usr/local/bin/taide`는 지금 설치된 Tauri 앱(`/Applications/TAIDE.app`)의 CLI를 가리키는 symlink입니다.
- 사용 한도: 2026-12-01에 주간 한도 1회와 5시간 한도 3회에 걸렸습니다. lane 3~4개를 약 1시간 반 돌리면 5시간 한도에 닿았습니다. 한도로 끝난 workflow는 같은 `scriptPath`, 같은 `args`, `resumeFromRunId`로 재개합니다.
- TS/JS 내장 서비스는 macOS 시스템 JavaScriptCore를 씁니다. 비 macOS는 릴리스 대상 밖입니다.

## 8. 다음 세션 TODO (우선순위 순)

1. 사용자 실기 결과 받기: `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`. 결과가 오면 기능표의 terminal-agent-19·preview-14·15와 31-B3·B4 판정을 갱신하고 에이전트 명령 표의 남은 6건을 실행합니다. 완료 조건: 실패 항목마다 수정 또는 차이 기록.
2. 장애 경계의 남은 3곳(shell-12, commands-ui-82): `native/taide-native-ui/src/diff-view.rs`와 `native/taide-native-app/src/domains/git.rs`, `native/taide-native-ui/src/editor_surface.rs`의 적용 단계 위젯, `native/taide-native-app/src/domains/editor.rs`의 `show_document` chrome. 완료 조건: 세 곳의 그리기가 pane 경계 안에 있고 탭 종류별 실제 App 검사가 통과하며 두 행이 complete.
3. editor-95의 남은 연결과 코드 동작 말풍선 통합. 2번과 같은 편집기 코드를 고치므로 같은 lane에서 직렬로 하거나 차례로 병합합니다.
4. 배치 31: 31-A1 → 31-A3 → 31-A4 → 31-A5, 그다음 31-B1·B2·B5, 실기 결과로 31-B3·B4, 31-B6·B7(`docs/handoff/native-completion/20-gates-31-33.md`).
5. 배치 32(기본 앱 전환과 beta), 배치 33(TS·Tauri·Monaco·xterm 제거).

남은 테스트 부채는 각 lane QA 문서의 "테스트 부채" 절과 `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 5·6절에 있습니다.

## 9. 문서 지도

| 문서 | 내용 |
| --- | --- |
| `docs/PROCESS.md` | 현재 상태 요약, 다음 작업 목록, 2026-11-09 이후 진행 기록 |
| `docs/history/2026-12-01-process-archive-to-native-batch-24.md` | 2026-10-16 이전의 PROCESS 기록 |
| `docs/handoff/native-completion/00-README.md` | 전환 인수인계 묶음의 입구(1절 0번이 최신 사실), 01~06은 목표·환경·구조·규칙·절차·결정, 10~16은 영역별 남은 행 |
| `docs/handoff/native-completion/03-architecture.md` | native 코드 구조와 기능을 끝까지 연결하는 예시 |
| `docs/handoff/native-completion/20-gates-31-33.md` | 배치 31~33 절차와 진입 조건 |
| `docs/handoff/native-completion/30-pending-permissions.md` | 허락 항목. 머리의 2026-12-01 갱신이 표보다 우선 |
| `docs/architecture.md` | Tauri 앱 기준의 전체 구조(원본 쪽 정본) |
| `docs/acknowledge/2026-11-30-native-workflow-policy.md` | workflow 운영 정책 |
| `docs/acknowledge/2026-12-01-native-user-decisions.md` | 2026-12-01 사용자 결정 8건과 추가 지시 |
| `docs/acknowledge/2026-11-30-native-*.md`, `2026-12-01-native-*.md` | 결정별 기록(배경, 결정, 이유, 기각된 대안) |
| `docs/memory/2026-10-28-native-lane-operations.md` | lane 운영 정본(6절이 2026-11-30~12-01 보강) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | 기능표(행 판정의 정본) |
| `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` | 사용자 실기 체크시트 |
| `docs/quality-assurance/2026-12-01-native-agent-run-permissions.md` | 에이전트가 GUI 없이 실행한 확인과 남은 확인 |
| `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` | 게이트 정지·흔들림의 원인과 수정, 테스트 부채 |
| `docs/quality-assurance/2026-11-30-native-lane-*.md`, `2026-12-01-native-lane-*.md` | lane별 QA(원본 근거, 구현, 검증, 테스트 부채) |
| `docs/research/2026-11-30-native-typescript-service-jsc-spike.md` | TS 서비스 엔진 측정 |
| `docs/utils/` | 게이트 script, lane script, 집계·요약 스크립트 |
