# native crate의 clippy 기준

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정)

## 배경

native crate는 지금까지 clippy를 돌린 적이 없습니다(`docs/handoff/native-completion/20-gates-31-33.md` 31-A5 절차 5번). 2026-12-03 첫 실행에서 오류 등급(기본 deny) 11건과 경고 약 300건이 나왔습니다(`docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md` 7절). 루트 workspace(공용 crate와 Tauri 앱)는 설정 파일 없이 `cargo clippy --workspace --all-targets -- -D warnings`를 통과합니다.

## 결정

1. native crate도 루트 workspace와 같은 기준을 씁니다: 설정 파일 없이 `cargo clippy --all-targets --no-deps -- -D warnings` 통과.
2. `#[allow]`, `clippy.toml`, `[lints]`의 임계값 완화나 lint 끄기를 쓰지 않습니다. 구조 lint(`too_many_arguments` 등)는 구조를 고쳐 닫습니다.
3. vendored fork(`native/vendor`)는 대상이 아닙니다(`--no-deps`).
4. 오류 등급은 먼저 고쳤습니다(followups-3 lane, 2026-12-03). 경고는 전용 lane(clippy-native)에서 정리하고, 그 lane의 마지막 묶음이 병합 게이트 script와 CI `native` job에 clippy 단계를 더합니다.
5. clippy-native lane은 편집기 상태 이동(31-A1)과 다른 수정 lane을 모두 병합한 뒤 단독으로 실행합니다. 파일 전체를 넓게 건드려 다른 lane과 동시에 돌리면 충돌합니다.

## 이유

- 원본 쪽 코드가 지키는 기준을 native가 지키지 않을 이유가 없습니다.
- 첫 실행에서 실제 결함성 항목(읽은 양을 확인하지 않는 검사 서버, 생성된 표의 보이지 않는 문자)이 나왔습니다.

## 기각된 대안

- 경고 수만 기록하고 게이트에 넣지 않기: 다시 쌓입니다.
- `clippy.toml`로 인자 수 같은 임계값을 올리기: 저장소 규칙(검사기 우회 금지)과 맞지 않습니다.

## 실행 위치

- 지시문: `docs/utils/2026-12-03-native-lanes/clippy-native.json`, 작업자 지시문 전문 `docs/utils/2026-12-03-native-lanes/prompts/clippy-native.md`.
