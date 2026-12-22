# 기능 — 태스크 러너 · Run Selected Text

> 최종 갱신일: 2026-12-22. 계약: `docs/acknowledge/2026-08-15-wave-e-terminal-tasks-contract.md`.
> 구현: 감지 `crates/taide-task/src/service.rs`, 선택 창 `native/taide-native-app/src/domains/commands.rs`, 실행 `native/taide-native-app/src/domains/terminal_agent.rs`.

## 1. 태스크 감지

프로젝트 루트를 훑어 태스크 목록(`label`, `command`, `source`, `cwd`)을 돌려준다. 실행은 하지 않는다.

- **npm 계열** (`source: 'npm'`): `package.json` 의 `scripts` 키를 `serde_json` 으로 파싱.
  패키지 매니저는 락파일로 판별한다 — `bun.lockb`/`bun.lock` → bun, `pnpm-lock.yaml` → pnpm,
  `yarn.lock` → yarn, 그 외 기본 npm. `command` 는 `{pm} run {스크립트명}` (스크립트명은
  `posix_quote` 로 인용 — 셸 특수문자·백슬래시 대응).
- **Makefile** (`source: 'make'`): `GNUmakefile` → `makefile` → `Makefile` 순으로 첫 파일만 채택
  (make 본연의 탐색 순서). 타겟은 정규식 `^([a-zA-Z0-9_][^:=]*):` 로 스캔하는 best-effort 방식이며
  (정식 Makefile 파서 아님), `:=`·`::=`(GNU 즉시 대입·POSIX 2012 즉시 대입) 로 시작하는 변수
  대입 행은 타겟으로 오인하지 않도록 가드한다. `target::`(GNU 독립 이중 콜론 규칙)은 정상적으로
  타겟으로 감지된다. `command` 는 `make {타겟명}` (타겟명도 `posix_quote`).
- **Cargo** (`source: 'cargo'`): `Cargo.toml` 존재 시 고정 명령 5종
  (`cargo build`/`test`/`run`/`check`/`clippy`) 를 반환한다. `[[bin]]`·workspace members·alias 등
  `Cargo.toml` 정밀 파싱은 **의도적으로 안 함** — `toml` 크레이트를 새 의존성으로 들이지 않기로
  한 계약 결정(§1) 때문이며, 정밀 파싱은 backlog.

세 소스는 순서(npm→make→cargo)대로 이어붙여 반환한다. 각 태스크의 `cwd` 는 항상 프로젝트 루트.

## 2. 실행 — 팔레트 "Run Task"

- 명령 `task.runTask` 가 태스크 선택 창을 연다. 활성 프로젝트가 없으면 실행할 수 없다.
- 태스크는 이 창을 열 때만 감지한다. 프로젝트를 바꿀 때마다 파일시스템을 훑지 않기 위해서다.
- 라벨로 걸러 찾고, 출처(npm / Make / Cargo)를 함께 보여 준다.
- 고르면 §3 의 경로로 터미널에서 실행한다.
- 전용 태스크 패널과 problem matcher 는 두지 않는다(계약 §4).

## 3. 실행 전달

Run Task 와 Run Selected Text 가 같은 경로를 쓴다.

1. 포커스된 pane 에 터미널 탭이 있으면 그 탭을 활성화하고 재사용한다. **활성 탭이 터미널이면 그것을 먼저** 쓰고(d-67 #16),
   아니면 탭 줄의 첫 터미널을 쓴다. 위치만 보면 보고 있던 터미널이 아니라 맨 왼쪽 터미널의 전경 프로세스에 텍스트가 들어갈 수 있다.
2. 없으면 새 터미널 탭을 연다(`cwd` 전달).
3. 텍스트에 개행을 붙여 쓴다. 방금 연 탭은 셸이 준비될 때까지 입력을 모아 두었다가 순서대로 보낸다.

## 4. Run Selected Text in Terminal

- 명령 `terminal.runSelectedText`. 팔레트와 편집기 컨텍스트 메뉴에서 실행한다.
- 선택한 텍스트를 보내고, **선택이 없으면 현재 줄**을 보낸다(VS Code 와 같음). 포커스된 편집기가 없으면 아무 일도 하지 않는다.

## 5. 하지 않는 것 (계약 §4)

| 항목 | 처리 |
|------|------|
| Cargo.toml `[[bin]]`/workspace members/alias 정밀 파싱 | backlog |
| problem matcher(태스크 출력 → Problems 패널) | 보류 |
| 전용 태스크 패널 | 보류 — 선택 창으로 충분 |
