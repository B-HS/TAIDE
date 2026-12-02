# 배치 31-B2: 자동 검사 전체

> 작성일: 2026-12-03 · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 · 이 문서는 B2 단계를 실행하는 대로 절을 채웁니다. 아직 실행하지 않은 단계는 5절에 있습니다.

## 1. native 병합 게이트 (절차 2번)

| 실행 | 커밋 | 결과 | 로그 |
| --- | --- | --- | --- |
| 2026-12-03 | `a14819f0`(fork 위치 정리) | 앱 1733·inspection 18·UI 838·editor 491(무시 1)·syntax 187(무시 3)·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203a` |
| 2026-12-03 | `082e0827`(게이트 script 변경 뒤 확인) | 같은 수, 종료 코드 0 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203b` |
| 2026-12-03 | 4절의 공용 crate 수정을 적용한 작업 트리(커밋 전) | 같은 수, 종료 코드 0 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203c` |

세 실행 모두 lane 4개가 빌드하는 중에 `nice -n 10`으로 돌렸습니다. wave 1~3 병합 뒤의 최종 구조에서 다시 실행한 결과를 이 표에 더합니다.

## 2. TS 앱 검사 (절차 5번)

메인 작업 트리, `nice -n 10 bun run <단계>`. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/b2-ts-1203`.

| 단계 | 첫 실행 | 수정 뒤 |
| --- | --- | --- |
| `typecheck` | 통과 | 통과 |
| `lint` | 실패: 360건(오류 349, 경고 11) | 통과: 오류 0, 경고 11 |
| `format:check` | 실패: 35개 파일 | 통과 |
| `test` | 통과: 2952개, 실패 0 | (다시 실행하지 않음. 수정이 import 한 줄의 `import type` 분리뿐이고 `typecheck`가 통과) |
| `typecheck:e2e` | 통과 | (다시 실행하지 않음. e2e 쪽 파일을 바꾸지 않음) |

### 2.1 lint 실패의 원인과 수정

- 오류 349건 가운데 348건은 TS 앱이 아닌 곳의 JS였습니다: `native/taide-native-editor/tests`(원본 대조 oracle 고정물, `no-undef` 331건의 대부분), `native/taide-native-ui/tests`, `native/taide-native-app/resources`, `native/vendor/wry-preview`, 빌드 산출물 `experiments/native-shell-spike/target`. ESLint 설정(`eslint.config.js`)의 무시 목록에 `native/`와 `experiments/`가 없었습니다.
- 수정: 무시 목록에 `native/**`, `experiments/**`를 더했습니다. 두 폴더는 Rust crate와 그 고정물·vendored 소스이고 형식 검사는 `cargo fmt`가 맡습니다.
- 남은 1건은 `tools/keybinding-catalog/export.ts` 4행의 `@typescript-eslint/consistent-type-imports`(타입으로만 쓰는 `keymapEntryToEvent`를 값 import)였습니다. `import type`으로 나눴습니다.
- 경고 11건은 `src/`의 기존 경고입니다(`react-hooks/exhaustive-deps` 5건, `react-hooks/incompatible-library` 6건). 바꾸지 않았습니다.

### 2.2 format:check 실패의 원인과 수정

- 35개 파일 모두 `native/`(vendored fork의 문서·JSON 20개, 검사 고정물과 자료 14개)와 `experiments/native-tooltip-reference`(1개)였습니다. `.prettierignore`에는 `native/taide-native-syntax`의 세 폴더만 있었습니다.
- 수정: 그 세 줄을 `native`, `experiments` 두 줄로 바꿨습니다. vendored 상류 파일과 바이트를 비교하는 고정물은 prettier가 다시 쓰면 안 됩니다.
- HANDOFF(2026-12-01 이전) 7절의 "`format:check`는 `native/` 아래 JSON 때문에 실패할 수 있다(실행 확인 없음)"가 이 실패입니다.

## 3. CI

- `.github/workflows/ci.yml`의 `frontend` job은 위 다섯 단계를 실행합니다. 위 수정 전에는 `lint`와 `format:check`에서 실패했을 구성입니다. 이 브랜치는 CI 트리거(`dev`·`main` push, pull request) 밖이라 실제 실행 기록은 없습니다.
- job `native`는 2026-12-03에 더했고 첫 실행은 `dev`로 가는 pull request 때입니다(`docs/acknowledge/2026-12-03-native-vendored-fork-layout.md` "31-A5의 CI job").

## 4. 루트 workspace (절차 4번)

메인 작업 트리, `--locked --offline`, `nice -n 15`, `-j 4`, target은 루트 `target/`. 로그는 2절과 같은 디렉터리의 `root-*.log`.

| 명령 | 첫 실행 | 수정 뒤 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 실패: 2개 파일 3곳 | 통과 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 실패: 5건(crate 3곳에서 차례로) | 통과: 오류 0, 경고 0 |
| `cargo test --workspace --no-fail-fast` | 196개 실행 파일, 2552 통과, 3 실패 | 실패한 세 대상(`rust_native_phase0_contract` 7, `sync_actions_runtime` 21, `taide_model_extraction` 6) 재실행 통과. 전체 재실행은 하지 않음(그 뒤 바뀐 것은 이 세 검사 파일뿐) |

### 4.1 fmt

`crates/taide-layout/src/service.rs`의 `pub use` 한 줄과 `crates/taide-model/src/lib.rs`의 `pub mod ids;` 한 줄이 rustfmt 순서와 달랐습니다. `cargo fmt -p taide-layout -p taide-model`로 맞췄습니다.

### 4.2 clippy 5건

| 위치 | lint | 수정 |
| --- | --- | --- |
| `crates/taide-theme/src/convert/state.rs:69` `!(alpha >= APP_SHADOW_MIN_ALPHA)` | `neg_cmp_op_on_partial_ord` | `alpha.is_nan() \|\| alpha < APP_SHADOW_MIN_ALPHA`. 원래 식은 알파가 NaN일 때 "옅음"이 되게 하려는 부정 비교였고(원본 `state-distinctness.ts` 117행의 `alpha >= APP_SHADOW_MIN_ALPHA`가 NaN에서 거짓), 새 식은 그 뜻을 그대로 적은 것입니다 |
| `crates/taide-theme/src/convert/tests.rs:478`, `:498` 상수끼리의 `assert!` | `assertions_on_constants` | `const { assert!(..) }`(컴파일 시점 단언) |
| `crates/taide-lsp/src/native/session.rs:1981` `&[expected.clone()]` | `cloned_ref_to_slice_refs` | `std::slice::from_ref(&expected)` |
| `crates/taide-lsp/src/native.rs:1046` 검사 이름의 `ID` | `non_snake_case` | `id`로 |

`#[allow]`는 쓰지 않았습니다. 이 lint들은 cargo 1.100의 clippy에서 걸리는 것이고 CI `rust` job과 같은 명령입니다.

### 4.3 테스트 실패 3건

셋 다 `src-tauri/tests`의 소스 대조 검사가, 커밋 `81e96198`(Tauri 전용 로직을 native와 공유하려고 crate로 옮김) 뒤에도 옛 위치를 읽고 있던 것입니다. 계약 자체는 어긋나지 않았습니다.

| 검사 | 실패 | 원인과 수정 |
| --- | --- | --- |
| `rust_native_phase0_contract.rs` `remote_허용_거부_테이블이_…` | `enum RemoteDenialPolicy {` 마커 없음 | 거부 정책 enum과 `REMOTE_DENIED_COMMANDS`·`REMOTE_ALLOWED_COMMANDS`가 `crates/taide-remote/src/command-policy.rs`로 옮겨짐. 그 파일을 읽는 `REMOTE_POLICY_SOURCE`를 더해 세 표를 거기서 읽게 함. 새 위치에서는 rustfmt가 거부 항목을 여러 줄 튜플로 쓰므로 항목 정규식이 공백과 끝 쉼표를 받게 함. 수정 뒤 고정물 `ipc-contract-manifest.json`의 정책 11종·허용·거부 표와 정확히 일치 |
| `sync_actions_runtime.rs` `sync_commands는_…` | `impl SyncGistPort for SyncGistHttpPort` 없음 | 구현이 `crates/taide-runtime/src/sync_gist_http.rs`로, 생성자가 `crates/taide-sync/src/github.rs`로 옮겨지고 `src-tauri/src/domain/sync/github.rs`는 재수출 한 줄이 됨. 세 파일을 각각 읽어 구현·재수출·API 프로필 생성자를 확인하게 함 |
| `taide_model_extraction.rs` `모델_crate는_tauri_의존을_가지지_않는다` | 허용 목록 밖 의존 `taide-remote-wire` | `taide-model`이 `taide-remote-wire`(의존이 `serde`·`serde_json`뿐인 wire 타입 crate)를 쓰게 됨. 허용 목록에 더함. 같은 검사의 "tauri가 들어간 의존 없음" 단언은 그대로 통과 |

## 5. 테스트 부채

1. 계약 고정물 `ipc-contract-manifest.json`의 `sources`에는 거부 정책 표의 새 위치(`crates/taide-remote/src/command-policy.rs`) 항목이 없습니다. 검사는 그 파일을 직접 읽으므로 동작에는 영향이 없습니다. 고정물 schema를 바꾸는 일이라 두었습니다. 시점: 배치 33에서 이 검사들을 native 쪽으로 옮길 때(20 문서 33-2 1번).

## 6. 아직 실행하지 않은 단계

1. 절차 3번: `taide-native-retained` 테스트, remote-web `--features inspection` 테스트, 앱 `cargo check --all-targets` 경고의 기존 목록 대조. remote-web Wasm `--features canvas` check는 2026-12-03 fork 이동 검증에서 통과했습니다(`2026-12-03-native-structure-a4-fork-layout.md` 2절).
2. native clippy 첫 실행.
3. 최종 구조(wave 1~3 병합 뒤)에서의 native 병합 게이트와 루트 workspace 테스트 재실행.
