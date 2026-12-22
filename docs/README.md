# docs — 문서 지도

> TAIDE 의 모든 작업은 `docs/` 를 베이스로 진행된다. 새 세션의 진입 순서:
> **① `HANDOFF.md`(세션 스냅샷) → ② `PROCESS.md`(작업 체크리스트) → ③ 필요한 정본 문서.**
> 2026-12-22 부터 저장소에는 Rust-native 앱(`native/`)과 공용 crate(`crates/`)만 있다. 이전 Tauri + React 앱의 코드는
> 원격 브랜치 `old-taide` 에, 그 구조를 설명하던 문서는 `history/2026-12-22-*.md` 에 있다.

## 1. 정본 (현행 유지 의무 — 코드와 어긋나면 즉시 갱신)

| 문서 | 내용 |
|------|------|
| `architecture.md` | 시스템 구조 — 공용 코어·화면 crate·호출과 이벤트·자원 회수 |
| `data-model.md` | 도메인 데이터 모델 |
| `theme-system.md` | 테마 색 이름·번들 카탈로그·대비 검사 |
| `tech-stack.md` | 쓰는 도구와 의존, 고른 이유 |
| `roadmap.md` | 이전 앱의 구현 순서(기록) |
| `roadmap-rust-native.md` | Rust-native 전환 순서·게이트 |
| `PRD.md` / `backlog.md` | 요구사항·백로그 |
| `deployment.md` | 릴리스 파이프라인·태그 규칙(숫자 4 금지)·secrets |
| `debugging.md` | 로그·실행과 검사 명령·상주 계측·진단 팁 |
| `agent-operations.md` | AI 세션 역할 5단·계약(d-##) 파이프라인·커밋 규칙 |
| `HANDOFF.md` | 세션 인수인계 스냅샷(단일 진입점) |
| `PROCESS.md` | 작업 상태·체크리스트(약 300줄 초과 시 `history/` 로 아카이브) |

## 2. 시점 기록 (보존 대상 — 소급 수정하지 않는다)

| 디렉토리 | 내용 | 규칙 |
|----------|------|------|
| `acknowledge/` | 사용자 결정·합의·**계약(d-##)** — 구현·검토·판정의 정본 | 계약 §3 은 작업 중 실시간 동기, 종결 후엔 불변 |
| `adr/` | 아키텍처 결정 기록 11건 | 교체 시 새 ADR 로 대체(기존 문서에 supersede 표기) |
| `bug/` | 버그 케이스 기록(증상·원인·해결) | - |
| `feedback/` | 교정 리포트 — 왜 틀렸나·어떻게 고치나·언제 적용하나 | 보편화되면 컨벤션/`memory/` 로 승격 |
| `history/` | PROCESS 아카이브와 더는 쓰지 않는 문서 | - |
| `research/` | 조사 자료(작성 시점 기준) | 낡아도 소급 수정 없이 새 문서로 |
| `quality-assurance/` | QA 체크리스트·감사·e2e 하네스/파일럿 | 체크리스트류는 진행 중 갱신 |
| `memory/` | 장기 재사용 지식 | - |
| `utils/` | 작업 보조 스크립트·소스 출처 기록 | - |
| `features/` | 기능별 동작 명세 | 준정본 — 해당 기능 변경 시 함께 갱신 |

## 3. 자주 쓰는 진입점

- 결함 처리 절차·역할 분담: `agent-operations.md`
- 릴리스 방법: `deployment.md` (태그 4 금지: `acknowledge/2026-08-28-release-tag-no-digit-4.md`)
- 진단·계측: `debugging.md`
- 기능별 구현 상태: `quality-assurance/2026-10-09-native-function-matrix.md`
- 앱 구조와 새 기능 연결 순서, 코드·검사 규칙: `handoff/native-completion/03-architecture.md` · `04-rules-and-conventions.md`
- 직접 확인 체크시트: `quality-assurance/2026-12-01-native-manual-checksheet.md`
- Rust-native 전환 계약: `acknowledge/2026-09-23-rust-native-transition-contract.md`
- 커밋 규칙 우선순위: `feedback/2026-08-27-commit-despite-no-commit-directive.md`
