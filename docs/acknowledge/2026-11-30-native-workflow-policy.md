# Rust-native 전환 workflow 정책 (2026-11-30 정리)

## 사용자 지시

2026-11-30 "재개, 모델이 살짝 바뀌어서 워크플로우 정책을 잘 정리하고 다시시작해 subagent는 여전히 쓰면 안되고"

## 바뀐 전제

- 세션(메인) 모델이 Fable 5.2로 바뀌었습니다. 이전 세션은 Opus 5.5였습니다.
- 전역 규칙이 `~/.claude/rules/llm-rules/core.md`로 교체됐습니다. 작업·재개마다 workflow 사용 여부를 묻던 절차는 없어졌고, 위임은 사용자가 다중 에이전트 진행을 지시했을 때만 합니다. 위 지시가 그 지시입니다.
- 목표는 그대로입니다: "모든 마이그레이션을 정확하게 진행하며 사용자 지시가 필요한 건 뒤로 미루고 최대한 자율 진행"(2026-11-09).

## 역할과 모델

| 역할 | 실행 주체 | 모델·effort | 하는 일 |
| --- | --- | --- | --- |
| 메인 | 세션 | Fable 5.2 (세션 설정 그대로) | 요구 해석, lane·묶음 분해와 지시문, 병합·충돌 해결, 게이트 실행과 판정, 기능표 집계, 문서, Git 전부 |
| 구현·수정 | Workflow 도구의 작업자 | `opus` · `xhigh` | 묶음 단위 구현, 리뷰 차단 항목 수정 |
| 리뷰 | Workflow 도구의 작업자 | `sonnet` · `xhigh` | lane 전체 diff 읽기 전용 리뷰 1회 |

- 작업자 모델은 script에 명시합니다. 명시하지 않으면 메인 모델(Fable)을 물려받으므로 생략하지 않습니다.
- workflow 작업자에 Fable과 Haiku는 쓰지 않습니다(2026-10-06 지시 유지). 테스트 전용 단계도 따로 두지 않고 구현 묶음 안에서 실패 검사부터 씁니다.
- Agent 도구(서브에이전트: Explore, general-purpose, 리뷰어 계열 전부)는 쓰지 않습니다. 병렬 분업은 Workflow 도구로만 합니다.
- 파일 읽기·검색·단일 검사 재실행·충돌 해결·문서 정정처럼 작은 일은 메인이 직접 합니다. workflow로 넘기지 않습니다.

## 실행 형태

- lane = 영역 하나의 남은 묶음. lane마다 worktree(`/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`, 브랜치 `lane/<lane>`)와 target(`/Users/hyunseokbyun/development/TAIDE-lanes/targets/<lane>`)을 따로 씁니다. 정본은 `docs/memory/2026-10-28-native-lane-operations.md`입니다.
- lane 안 순서: 묶음별 구현 직렬 → lane 리뷰 1회 → 차단·과대 판정이 있을 때 수정 1회. script는 `docs/utils/2026-11-09-native-lane-workflow.js`입니다.
- 동시 lane은 4개까지입니다. 2026-11-09에 5~7개를 동시에 돌려 주간 사용 한도에 두 번 걸렸고 수정 단계 하나가 실행되지 못했습니다.
- 같은 파일을 고치는 lane은 동시에 돌리지 않습니다. 앞 lane을 병합한 뒤 그 커밋에서 다음 lane을 시작합니다.
- 작업자 지시문에는 목표와 완료 조건, 확인된 근거(문서 절·파일), 소유 범위와 하지 않는 일, 검증 명령과 성공 기준, 보고 형식을 적습니다.

## 작업자 공통 금지

- git 상태 변경, 다른 에이전트 실행, GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·외부 앱 실행, 네트워크, `Cargo.toml`·`Cargo.lock` 변경, 동결 `native/taide-remote-web` 변경.
- 셸은 절대 경로 한 줄 명령만 씁니다. `bun`은 원본 대조 oracle과 자료 표 생성에만 씁니다.
- 허락 항목(`docs/handoff/native-completion/30-pending-permissions.md`)과 미결 결정은 구현하지 않고 보고에 적습니다.

## 실패와 중단

- 작업자가 API 오류(안전 장치 오탐, 사용 한도)로 끝나면 메인이 worktree diff를 직접 확인합니다. 변경이 쓸 만하면 메인이 검증해 이어 쓰고, 아니면 그 단계만 다시 실행합니다.
- 실행 중인 workflow는 사용자가 "멈춰"·"중단"이라고 명시할 때만 정지합니다. 소요 시간 질문은 정보 요청입니다.
- 게이트의 정지 검사는 제한 시간을 걸어 단독으로 판정합니다. 원인을 고치기 전에 검사를 건너뛰거나 지우지 않습니다.

## 통합

1. lane이 끝나면 메인이 결과와 diff를 확인하고 lane 브랜치에 커밋합니다.
2. 메인이 `to_rust_native`에 `--no-ff`로 병합하고 충돌을 해결합니다.
3. 병합 게이트(`docs/utils/2026-11-03-native-merge-gate.sh`)를 통과한 뒤 푸시합니다. 게이트 전에는 푸시하지 않습니다.
4. 기능표 집계와 `docs/PROCESS.md`를 갱신합니다.
