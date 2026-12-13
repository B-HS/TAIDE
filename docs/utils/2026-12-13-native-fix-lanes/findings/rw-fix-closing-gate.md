# rw-fix-closing / gate: remote-web clippy·fmt 를 게이트에 편입

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 1건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## ci-release-10 (confirmed, low, rule-bypass)

- 위치: `docs/utils/2026-11-03-native-merge-gate.sh:55`
- 제목: taide-remote-web과 browser-probe에는 clippy -D warnings와 fmt 검사가 없음

### 근거

게이트 62-72행의 clippy는 app, app-inspection, ui, editor, syntax, retained, terminal에만, fmt 반복문(69행)은 app ui editor syntax terminal에만 적용됩니다. taide-remote-web은 55-60행의 `cargo check`와 `cargo test`만 받습니다. 루트 workspace의 members에도 native 아래 crate가 없어(Cargo.toml:3), ci.yml `rust` job의 `cargo clippy --workspace`와 `cargo fmt --all --check`도 이 crate에는 닿지 않습니다. 이 구간에서 원격 클라이언트 lane 9개가 대부분의 코드를 이 crate에 넣었습니다.

### 실패 시나리오

remote-web의 clippy 경고나 포맷 어긋남이 어느 검사에서도 잡히지 않은 채 병합됩니다. 다른 native crate에는 적용되는 `-D warnings` 규칙이 이 crate에만 빠집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

게이트에 remote-web clippy(wasm32 target과 inspection 기능 양쪽)와 `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`를 추가합니다.

### 확인 명령 제안

cargo clippy --manifest-path native/taide-remote-web/Cargo.toml --all-targets --no-deps --features inspection -- -D warnings 와 cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check 를 실행합니다.

### 반증 검증 사유

게이트의 clippy(62-68행)는 app, app-inspection, ui, editor, syntax, retained, terminal에만, fmt(69-72행)는 app, ui, editor, syntax, terminal에만 적용됩니다. taide-remote-web과 browser-probe는 55-60행의 cargo check와 cargo test만 받습니다. 루트 Cargo.toml:3의 members에 native crate가 없어 ci.yml:70-74의 `cargo fmt --all`과 `clippy --workspace`도 이 crate에 닿지 않습니다. docs를 grep해도 이 제외를 의도한 차이로 기록한 문서는 찾지 못했습니다.
