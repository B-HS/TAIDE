# 배치 31-B2: 자동 검사 전체

> 작성일: 2026-12-03 · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 · 이 문서는 B2 단계를 실행하는 대로 절을 채웁니다. 아직 실행하지 않은 단계는 8절, 그 뒤의 진행은 9절에 있습니다.

## 1. native 병합 게이트 (절차 2번)

| 실행 | 커밋 | 결과 | 로그 |
| --- | --- | --- | --- |
| 2026-12-03 | `a14819f0`(fork 위치 정리) | 앱 1733·inspection 18·UI 838·editor 491(무시 1)·syntax 187(무시 3)·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203a` |
| 2026-12-03 | `082e0827`(게이트 script 변경 뒤 확인) | 같은 수, 종료 코드 0 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203b` |
| 2026-12-03 | 4절의 공용 crate 수정을 적용한 작업 트리(커밋 전) | 같은 수, 종료 코드 0 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203c` |
| 2026-12-03 | `036139e1`(structure-a3 병합) | 앱 1652·inspection 18·UI 900·editor 491·syntax 187·terminal 40·공용 crate 480, 실패 0. 앱 −81·UI +62는 검사 이동과 중복 19건 제거 | `…/logs/gate-1203d` |
| 2026-12-03 | `660dbed4`(followups-3 병합) | 앱 1651 통과·1 실패, 나머지 통과. 실패는 hot-exit mirror 임시 파일 결함(`docs/bug/2026-12-03-hot-exit-mirror-temp-sibling.md`), 단독 재실행은 3회 통과 | `…/logs/gate-1203e` |
| 2026-12-03 | `554d7e26`(mirror 수정) | 앱 1652·inspection 18·UI 901·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0 | `…/logs/gate-1203f` |
| 2026-12-03 | `3df25b1a`(경계 lane 3개 통합 병합) | 앱 1668·inspection 18·UI 914·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0 | `…/logs/gate-1203g` |
| 2026-12-03 | `70048a0a`(boundary-4 병합) | 앱 1678·inspection 18·UI 922·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0 | `…/logs/gate-1203h` |
| 2026-12-03 | `37dd29ba`(audit-settings 병합) | 앱 1691·inspection 18·UI 925·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0 | `…/logs/gate-1203i` |
| 2026-12-03 | `ab4cb524`(audit-terminal·shell·misc, gate-b6 병합) | 앱 1728·inspection 18·UI 943·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0. 같은 실행에서 `bun run lint`(오류 0)와 `bun run format:check` 통과 | `…/logs/gate-1203j` |
| 2026-12-03 | `a2133ef5`(gate-b5 병합) | 앱 검사 1건 실패(1466 통과, 1 실패). 설정 글꼴 picker 검사의 대기 조건 결함으로 확정해 수정(`9e10a314`, `docs/bug/2026-12-03-font-picker-test-zoom-wait.md`). 그 밖의 단계는 통과 | `…/logs/gate-1203k` |
| 2026-12-03 | `42abab1b`(gate-b5·gate-b7·structure-a1 병합) | 앱 1732·inspection 18·UI 943·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0. 같은 커밋에서 루트 workspace `cargo fmt --all -- --check`와 `cargo clippy --workspace --all-targets -- -D warnings` 통과, `cargo test -p taide-runtime` 271 통과, `bun run lint`(오류 0)·`format:check` 통과 | `…/logs/gate-1203l` |
| 2026-12-03 | `b71d11ef`(followups-4 병합) | 앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0. `bun run format:check` 통과. 앱 release profile의 경계 검사 16개(`error_boundary_tests::`·`editor_boundary_tests::`, `--test-threads=2`)는 같은 커밋에서 23회 실행해 모두 통과했습니다(gate-b6 lane에서는 2회 중 2회 실패했는데, 그때는 다른 lane이 빌드하는 부하 중이었고 이번에는 부하가 없었습니다). | `…/logs/gate-1203m` |

처음 세 실행은 lane 4개가 빌드하는 중에 `nice -n 10`으로 돌렸습니다. 병합마다의 게이트 결과를 이 표에 이어서 적습니다.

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

## 6. 게이트 script에 없는 native 검사 (절차 3번)

메인 작업 트리(`493ce084`), `--locked --offline --target-dir experiments/native-shell-spike/target`, `nice -n 15`, `-j 4`. 로그는 2절과 같은 디렉터리.

| 명령 | 결과 |
| --- | --- |
| `cargo test --manifest-path native/taide-native-retained/Cargo.toml --no-fail-fast` | 통과: 10개, 실패 0 |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast` | 실패: 52 통과, 1 실패(6.1절) |
| remote-web Wasm `--lib --features canvas` check | 통과(2026-12-03 fork 이동 검증, `2026-12-03-native-structure-a4-fork-layout.md` 2절) |

### 6.1 remote-web 검사 실패 1건 (미해결)

- 검사: `native/taide-remote-web/tests/presentation.rs` `원격_presentation은_필수_시스템_인자와_같은_색상_편집기_번역을_사용한다`.
- 실패: 79행 `unwrap`에서 `Internal("native theme color is unavailable: tabBar.tabBorder")`.
- 판단: 병합 게이트는 remote-web을 Wasm `cargo check --lib`로만 확인하므로 이 검사는 게이트 밖이었고, 언제부터 실패했는지 기록이 없습니다. 오늘 바꾼 것(fork 위치, 루트 workspace 수정)은 테마 색 키를 건드리지 않았습니다. remote-web은 동결이라 검사와 소스를 고칠 수 없으므로, 동결 뒤에 공용 쪽(UI crate 또는 `taide-theme`)에서 `tabBar.tabBorder`를 요구하게 된 변경을 찾아 그쪽에서 고쳐야 합니다.
- 조치: 원인 조사와 수정을 다음 wave의 followups lane에 넣습니다.

## 7. native clippy 첫 실행 (기록)

native crate는 지금까지 clippy를 돌린 적이 없습니다(20 문서 31-A5 절차 5번). 명령은 `cargo clippy --manifest-path native/taide-native-<crate>/Cargo.toml --all-targets`(UI는 `--features native-host,inspection`)이고 `-D warnings`는 붙이지 않았습니다.

| crate | 종료 | 자기 crate 경고 | 오류 등급(기본 deny) |
| --- | --- | --- | --- |
| retained | 0 | 0 | 0 |
| terminal | 0 | 0 | 0 |
| syntax | 0 | 7(모두 `tests/`) | 0 |
| editor | 101 | 약 60 | 7: `src/web-data/html-data.rs`의 `invisible_characters`(생성된 HTML entity 표의 보이지 않는 문자 리터럴 7곳) |
| ui | 101 | 약 102(`src` 93, `tests` 9) | 2: `tests/snippet-session.rs` 620·624행의 `reversed_empty_ranges`(`1..0`) |
| app | 101 | 약 127(`src` 125, `tests` 1, `examples` 1) | 2: `src/editor-documentation-images-tests.rs` 318·333행의 `unused_io_amount` |

- 경고 수는 로그의 `-->` 위치를 crate별로 센 값입니다. vendored fork(`wry-preview` 17, `egui-input` 1, `eframe` 1)의 경고는 뺐습니다.
- 앱 경고의 큰 종류: `too_many_arguments` 17, 불필요한 소유 값 생성 16, 큰 배열 관련 14, deprecated `objc2_app_kit` 상수 11, `collapsible_if` 10, 슬라이스용 복제 9.
- 루트 workspace는 `clippy.toml`과 `[lints]` 설정 없이 기본값으로 `-D warnings`를 통과합니다(4절).

메인 채택(2026-12-03):

1. 오류 등급 11건과 6.1절의 실패는 다음 wave의 followups lane에서 고칩니다. 세 파일 모두 wave 1 lane이 고치는 파일이 아닙니다.
2. 경고 약 300건은 31-A1(편집기 상태 이동) 병합 뒤 전용 lane에서 정리하고, 그 뒤 게이트 script와 CI `native` job에 `cargo clippy --no-deps -- -D warnings` 단계를 더합니다. 지금 고치면 wave 1 lane과 31-A1이 고치는 파일과 겹칩니다. 기준은 루트 workspace와 같게 기본값이며 `#[allow]`와 임계값 완화 설정은 쓰지 않습니다.

## 8. 아직 실행하지 않은 단계

1. 앱 `cargo check --all-targets` 경고의 기존 목록 대조(seams 문서 5.8절 8번). 7절의 clippy 정리 lane에서 함께 봅니다.
2. 최종 구조(wave 1~3 병합 뒤)에서의 native 병합 게이트와 루트 workspace 테스트 재실행.

## 9. 2026-12-03 뒤의 진행

- 6.1절의 remote-web 검사 실패는 followups-3 lane이 닫았습니다. 원인은 UI `shell_colors`가 동결 뒤 필수로 더한 색 21개였고, 원본처럼 테마에 없는 키는 `global.css` `:root` 기본값을 쓰게 했습니다. remote-web `--features inspection` 53개가 통과합니다(`docs/quality-assurance/2026-12-03-native-lane-followups-3-b2-failures.md`).
- 7절의 clippy 오류 등급은 같은 lane이 닫았습니다(수정 뒤 드러난 1건을 포함해 12건). editor·ui·app의 `cargo clippy --all-targets`가 오류 0으로 끝납니다. 경고 약 300건은 clippy-native lane 대기 중입니다(`docs/acknowledge/2026-12-03-native-clippy-policy.md`).
- 1절 표에 병합마다의 게이트 결과를 더했습니다. `…/logs`는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs`입니다.
- 남은 것(8절): 실행 중이던 lane 4개(structure-a1, followups-4, gate-b5, gate-b7)와 clippy-native가 병합된 최종 구조에서 병합 게이트, 루트 workspace의 fmt·clippy·test, TS 검사 5종을 다시 실행하고 이 문서에 결과를 더합니다. 루트 workspace 전체 테스트는 2026-12-03에 한 번(2552 통과, 3 실패 → 세 대상 수정 뒤 재실행 통과) 돌렸고, 그 뒤 공용 crate 변경(`crates/taide-file`의 mirror 수정)은 병합 게이트의 공용 crate 단계로만 확인했습니다.

## 10. lane 4개 병합 뒤의 재실행 (2026-12-03 밤, 커밋 `b71d11ef`)

structure-a1(31-A1), followups-4, gate-b5, gate-b7이 모두 병합된 구조에서 다시 실행했습니다. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203m`(병합 게이트)과 `gate-1203n`(그 밖의 검사)입니다.

| 검사 | 명령 | 결과 |
| --- | --- | --- |
| native 병합 게이트 | `bash docs/utils/2026-11-03-native-merge-gate.sh …/logs/gate-1203m` | 앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과 |
| 루트 workspace 전체 테스트 | `cargo test --manifest-path Cargo.toml --workspace --no-fail-fast --locked --offline` | 실행 파일 197개, 2561 통과, 실패 0 |
| 루트 workspace fmt·clippy | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | `42abab1b`에서 통과. 그 뒤 `crates/`·`src-tauri/` 변경 없음 |
| remote-web inspection 테스트 | `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --no-fail-fast --locked --offline` | 53 통과, 실패 0 |
| `taide-native-retained` 테스트 | `cargo test --manifest-path native/taide-native-retained/Cargo.toml --no-fail-fast --locked --offline` | 10 통과, 실패 0 |
| 앱 release profile의 경계 검사 16개 | `cargo test --quiet --release --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline -- error_boundary_tests:: editor_boundary_tests:: --test-threads=2` | 부하 없이 23회 모두 통과. 루트 workspace 전체 테스트가 도는 부하 중에 10회 모두 통과 |
| TS `format:check` | `bun run format:check` | 통과. `lint`는 `42abab1b`에서 오류 0(그 뒤 TS·script 변경 없음) |

| lockfile patch 갱신 뒤 재실행(로그 `gate-1203o`) | 병합 게이트, 루트 workspace `cargo clippy`와 `cargo test --workspace --no-fail-fast` | 병합 게이트 통과(앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0), 루트 clippy 통과, 루트 전체 테스트 2561 통과·실패 0. 갱신 내용은 `2026-12-03-native-gate-b5-security.md` 13.5절 |

- gate-b6 lane에서 release 2 스레드 실행이 2회 중 2회 실패했던 검사는 followups-4가 대기 조건을 고친 뒤 부하가 있는 조건에서도 실패하지 않았습니다(33회). 원인을 직접 재현한 것은 아니므로 "수정 뒤 재발 없음"까지가 확인된 범위입니다.
- 이 실행으로 8절 2번(최종 구조에서의 재실행) 가운데 clippy-native lane과 무관한 부분이 닫혔습니다. clippy-native lane은 native crate, 게이트 script, CI 설정만 바꾸므로 루트 workspace 결과는 그 lane 뒤에도 유효합니다.
- 31-B2에서 남은 것: native crate의 clippy 경고 정리와 게이트·CI 편입(clippy-native lane), 그 lane 병합 뒤의 병합 게이트 한 번, 8절 1번(앱 `cargo check --all-targets` 경고 목록 대조, 같은 lane에서 닫힘), CI `native` job의 첫 실행 확인(`dev`·`main` push 때만 돎).

## 11. clippy-native lane 병합 뒤 (2026-12-04, 커밋 `9a10c051`)

clippy-native lane 병합(`b22c58fc`) 뒤 메인 게이트를 실행했습니다. 로그는 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1204a`, `gate-1204b`입니다.

- 첫 실행 `gate-1204a`는 21단계 중 20단계가 0이었고 `app 101`이었습니다. 앱 lib 1475 통과·2 실패입니다. 실패는 `application::search_panel_tests::실제_app_보조_창_검색_보기의_일치는_그_창의_pane에_preview로_열린다`(`phase=auxiliary results`, 10초 `step_until` 대기)와 `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(F4 이동 10초 대기, `session=None`)입니다. 둘 다 과거 QA에 부하 시 시간 초과로 기록된 검사입니다.
- 재현 확인: 같은 앱 전체 검사 명령(`--test-threads=4`) 재실행은 1477 통과·0 실패(108.2초). 두 검사를 `--exact --test-threads=1`로 각 30회 실행해 모두 통과했습니다. 결정적 회귀 증거는 없습니다.
- 새 게이트 `gate-1204b`: exit 0, 21단계 모두 0. 앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481 통과, clippy 7단계(`clippy-app`, `clippy-app-inspection`, `clippy-ui`, `clippy-editor`, `clippy-syntax`, `clippy-terminal`, `clippy-retained`)와 fmt 5단계 통과. `bun run lint` 오류 0, `format:check` 통과.
- 31-B2에서 남은 것은 CI `native` job 첫 실행 확인(`dev`·`main` push/PR 때)뿐입니다. 위 두 앱 검사는 테스트 부채로 남깁니다: 전체 앱 검사를 `--test-threads=4`로 돌릴 때 10초 대기 안에 상태에 도달하지 못하면 실패하며, 다시 실패하면 대기 조건·실행 방식(스레드 수)을 검토합니다.

## 12. 2026-12-13~14 의 게이트 (재시도 제거, 원격 삭제)

2026-12-13 에 게이트 script 의 앱 검사 자동 재시도를 없애고 retained 단계를 더했습니다(24단계). 2026-12-14 에 native 원격 삭제로 remote-web 단계 3개가 빠졌습니다(21단계). 통과 수는 로그의 `test result:` 줄을 더한 값입니다.

| 게이트 | 커밋 | 단계 | 앱 | inspection | UI | editor | syntax | terminal | retained | 공용 | remote host | 비고 |
| --- | --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --: | --- |
| `gate-1213b` | `0782e188` | 24 | 1685 | 18 | 1047 | 491 | 187 | 172 | 10 | 512 | 187 | 1차 수정 lane 병합 뒤 |
| `gate-1213c` | `c424d3ec` | 24 | 1679 | 18 | 1063 | 492 | 187 | 172 | 10 | 512 | 283 | 2차 lane 3개와 `fix-desktop-ui` 병합 뒤 |
| `gate-1213d` | `5ed292ab` | 24 | 1691 | 18 | 1071 | 492 | 187 | 172 | 10 | 512 | 283 | `fix-desktop-2` 병합 뒤 |
| `gate-1214a` | `6c281fe9` | 21 | 1623 | 18 | 1070 | 492 | 187 | 172 | 10 | 512 | 단계 없음 | `rw-removal`·`fix-desktop-flaky`·`fix-desktop-3` 병합 뒤. 실패 0, clippy 7·fmt 5 |
| `gate-1215a` | `d6f32254` | 21 | 1648 | 18 | 1094 | 492 | 187 | 172 | 10 | 512 | 단계 없음 | `fix-desktop-4`~`8` 병합 뒤(열고 이동 경합, 설정·화면, Welcome·커서, 기본 열기, 흔들리는 검사). 실패 0, clippy 7·fmt 5 |
| `gate-1215b` | `fix-desktop-9` 병합 커밋 | 21 | 1654 | 18 | 1110 | 492 | 187 | 172 | 10 | 512 | 단계 없음 | `fix-desktop-9`·`10` 병합과 앱의 `taide-font` 의존 삭제 뒤. 실패 0, clippy 7·fmt 5 |
| `gate-1215c` | `78796e6f` | 21 | 1677 | 18 | 1151 | 492 | 187 | 172 | 10 | 512 | 단계 없음 | `fix-desktop-14`·`13`·`15` 병합 뒤(분할선 커서와 slot 헤더 끌기, 버튼 정렬과 가운데 안내 화면, 단축키). 빌드 캐시를 비운 직후의 전체 빌드. 실패 0, clippy 7·fmt 5 |
| `gate-1215d` | `864ef33b` | 21 | 1680 | 18 | 1176 | 492 | 187 | 172 | 10 | 512 | 단계 없음 | `fix-desktop-12` 병합 뒤(우클릭 메뉴, 메뉴 아이콘 제거, 기본 스크롤 막대, 겹침 위젯 커서). 실패 0, clippy 7·fmt 5 |
| `gate-1216a` | `f24db059` | 21 | 1687 | 18 | 1182 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `ai-providers` 병합 뒤(AI provider Anthropic·Gemini). 같은 커밋에서 루트 workspace 검사(공용 crate 865 통과, Tauri 컴파일, clippy, fmt)와 TS 검사 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1216b` | `51d3e685` | 21 | 1687 | 18 | 1187 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-18` 병합 뒤(오류 화면 stack 상자의 왼쪽 정렬과 크기, 버튼 훑기 측정을 보이는 부분 기준으로). 같은 커밋에서 CI 빌드 설정(`CARGO_PROFILE_DEV_DEBUG=0`)의 UI `--test workbench` 100 통과, TS typecheck·lint·format:check 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1216c` | `d9eb9a5d` | 21 | 1700 | 18 | 1208 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-17` 병합 뒤(버튼 훑기의 남은 화면, 가운데 안내 화면, 기본 스크롤 막대의 남은 적용처). lane 2개(`fix-desktop-16`·`11`)가 도는 중에 실행. 같은 커밋에서 CI 빌드 설정의 UI crate 전체 1208 통과, TS typecheck·lint·format:check 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1216d` | `aefe7b3d` | 21 | 1708 | 18 | 1219 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-16` 병합과 쓰이지 않는 메뉴 아이콘 SVG 17개 삭제 뒤(우클릭 메뉴 여닫는 시점, 분할선의 놓은 뒤 색과 누름 초점, 겹침 위젯 커서, 단축키). lane 1개(`fix-desktop-11`)가 도는 중에 실행. TS typecheck·lint·format:check 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1216e` | `f29a8538` | 21 | 1709 | 18 | 1219 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-11` 병합 뒤(내장 TS 엔진 검사의 차례 잠금, 검사 단언 보강과 진단 값). 묶음 선택을 넣은 게이트 script 의 기본 경로(21단계 전부)로 실행. lane 1개(`fix-desktop-19`)가 도는 중에 실행. 실패 0, clippy 7·fmt 5 |
| `gate-1217a` | `1f8777ad` | 21 | 1756 | 18 | 1229 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-19` 병합 뒤(새 단축키 11개와 명령, 위치 이력). 실행 중인 lane 없음. 같은 커밋에서 루트 workspace `cargo fmt --all --check`·`clippy --workspace`·`cargo test --workspace`(2608 통과), TS typecheck·lint·format:check·`bun run test`(2980 통과), CI 빌드 설정의 UI crate 전체 1229 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1222a` | `b18ad1af` | 21 | 1812 | 18 | 1229 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-desktop-21` 병합 뒤(앱 검사의 대기 반복 174곳을 쉬는 도우미로, 탐색기 터미널 검사의 대기 조건 수정). 실행 중인 lane 없음. 앱이 1756 → 1812 로 는 것은 도우미 단위 검사 8개가 lib 과 통합 검사 실행 파일 6개에서 도는 분량(56). 앱 lib 은 `1497 passed`, 162.42초. TS 입력은 `gate-1217a` 뒤로 바뀌지 않아 다시 돌리지 않음. 실패 0, clippy 7·fmt 5 |
| `gate-1222b` | `e611c7a4` | 21 | 1812 | 18 | 1229 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | 새 기기(Apple M3 Pro 11코어, 메모리 18GiB, Rust 1.100.1)의 기준 게이트. 제품 코드는 `gate-1222a` 와 같음. 빌드 캐시 없이 시작했고 중간부터 lane 2개(`fix-frontend-1`·`fix-desktop-20`)가 함께 돎. 약 20분. 앱 lib 은 `1497 passed`, 305.60초. 실패 0, clippy 7·fmt 5 |
| `gate-1222c` | `4e1b6c59` | 21 | 1824 | 18 | 1275 | 492 | 187 | 172 | 10 | 515 | 단계 없음 | `fix-frontend-1`·`fix-desktop-20` 병합 뒤(Git 패널, 대화상자와 미리보기, 탭 줄과 rail, hover·peek·diff 분할선). 실행 중인 lane 없음, 약 13분 30초. 앱 lib 은 `1509 passed`, 269.46초. UI 는 `git-scm`·`sash`·대화상자 입력·탭 줄 검사가 늘어 1229 → 1275. 실패 0, clippy 7·fmt 5 |
| `gate-1222d` | `3f6b2323` | 21 | 1826 | 18 | 1275 | 492 | 187 | 172 | 10 | 579 | 단계 없음 | TS·Tauri 코드 제거(`remove-tauri-build`·`remove-tauri-code`) 병합 뒤. UI 의 Monaco 비교 검사 6건은 bun 없이 고정 fixture 와 비교. 공용이 515 → 579 로 는 것은 `src-tauri/tests` 에서 옮긴 검사. 후반에 lane 2개가 함께 돎. 같은 상태에서 루트 workspace `cargo fmt --all --check`·`clippy --workspace`·`cargo test --workspace` 모두 0(2211 통과. 제거 전 2608 과의 차이는 Tauri 어댑터·재수출 대조·원격·글꼴 검사. 장부는 `2026-12-22-native-lane-remove-tauri-code-shared-tests.md`). 실패 0, clippy 7·fmt 5 |
| `gate-1222e` | `fb30fb50` | 21 | 1778 | 18 | 1275 | 492 | 187 | 172 | 10 | 579 | 단계 없음 | `fix-desktop-23` 병합 뒤(쉬지 않던 대기 반복 11곳, minimap·peek 닫힘 검사의 흔들림). 원래 기기(18코어, 메모리 128GiB)에서 실행, 9분 25초. `fix-desktop-22` 가 리뷰 단계로 함께 돎(시작 때 부하 평균 2.81). 앱이 1826 → 1778 로 준 것은 도우미 단위 검사 8개가 통합 검사 실행 파일 6개에서 더는 돌지 않아서(48). 앱 lib 은 `1509 passed`, 172.36초. 실패 0, clippy 7·fmt 5 |
| `gate-1222f` | `66d8d968` | 21 | 1790 | 18 | 1275 | 492 | 187 | 172 | 10 | 579 | 단계 없음 | `fix-desktop-22` 병합 뒤(2초 주기 배치 저장, 저장 실패 재시도, 종료 저장이 첫 실패 뒤에도 남은 저장을 실행). 6분 48초. 뒤쪽 3분은 `fix-desktop-24` 와 화면 대조 workflow 가 함께 돎. 앱이 1778 → 1790 으로 는 것은 `layout_autosave` 7개와 `lifecycle_parity` 5개. 앱 lib 은 `1521 passed`, 173.38초. 같은 커밋에서 루트 workspace `cargo fmt --all --check`·`clippy --workspace`·`cargo test --workspace` 모두 0(2217 통과. 직전 2211 에서 `periodic_layout_flush_recovery` 6개). 실패 0, clippy 7·fmt 5 |
| `gate-1222g` | `4e557d6c` | 21 | 1796 | 18 | 1275 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-24` 병합 뒤(Finder·Dock 실행 때 login shell 의 PATH 반영). 다른 빌드 없이 7분 40초. 앱이 1790 → 1796 으로 는 것은 `tests/startup-login-path.rs` 4개와 `main-tests.rs` 2개, 공용이 579 → 596 으로 는 것은 `login_path::tests` 17개. 앱 lib 은 `1521 passed`, 170.31초. 같은 커밋에서 루트 workspace `cargo fmt --all --check`·`clippy --workspace`·`cargo test --workspace` 모두 0(2234 통과). 실패 0, clippy 7·fmt 5 |
| `gate-1222h` | `20423c6d` | 21 | 1803 | 18 | 1275 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-25` 병합 뒤(LSP 클라이언트 능력을 원본과 맞춤, 진단 폐기 규칙과 대기 상한 변경, 가짜 서버가 능력을 보고 진단을 보냄). `fix-desktop-26`·`29` 가 함께 돎, 7분 42초. 앱이 1796 → 1803 으로 는 것은 능력 대조와 실제 App 검사 7개. 앱 lib 은 `1528 passed`, 197.94초. 같은 커밋에서 루트 workspace `cargo fmt --all --check`·`clippy --workspace`·`cargo test --workspace` 모두 0(2239 통과). 실패 0, clippy 7·fmt 5 |
| `gate-1222i` | `9b9f80ac` | 21 | 1838 | 18 | 1275 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-29` 병합 뒤(이미지·SVG·HWP 를 표시할 물리 픽셀 크기로 해석, 움직이는 그림은 전용 thread 가 세 장만 앞서 풂). `fix-desktop-26` 이 함께 돎, 7분 30초. 앱이 1803 → 1838 로 는 것은 미리보기 검사 35개(단위·실제 App·메모리 측정). 앱 lib 은 `1560 passed`, 185.30초. 공용 crate 변경이 없어 루트 workspace 검사는 하지 않음. 실패 0, clippy 7·fmt 5 |
| `gate-1223a` | `407815cd` | 19 | 1845 | 18 | 1327 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-26` 병합 직후. 앱 2건·UI 2건 실패(4건 모두 낡은 검사: 메뉴의 150ms 여는 전환을 기다리지 않고 눌러 빗나감 2건, 비활성 버튼의 글자·테두리 색을 겹쳐 반투명하게 한 값으로 단언함 2건). lane 의 검사 필터 `--skip snippet_` 가 UI 2건을 가렸음. 나머지 단계 0 |
| `gate-1223b` | `edb2c057` | 21 | 1847 | 18 | 1329 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | 위 네 검사를 고친 뒤(글자 농도와 세로 위치, 버튼·대화상자·메뉴·상태바 부품을 원본과 맞춤). 다른 빌드 없이 5분 1초. 앱이 1838 → 1847, UI 가 1275 → 1329 로 는 것은 줄 상자·합성 색·메뉴 전환·두 창 검사 등. 앱 lib 은 `1569 passed`, 175.40초. CI 와 같은 설정(`CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`)의 UI 검사도 1329 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1223c` | `f1ae64fb` | 21 | 1848 | 18 | 1386 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-28` 병합(설정 화면과 키 바인딩·테마·스니펫 편집기). lane 네 개가 빌드하는 중에 8분 57초. 실패 0, clippy 7·fmt 5 |
| `gate-1223d` | `3c3c50fa` | 21 | 1882(실패 1) | 18 | 1431 | 492 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-27`·`31` 병합. 앱 검사 `크기가_바뀐_애니메이션은_보이던_프레임부터_…` 1건 실패, 나머지 20단계 0. 제품은 정상이고 검사가 크기 변경을 요청하기 전에 해석 thread 를 기다리지 않아, 느린 순간에 재개 위치가 정확히 0번 프레임이 된 것(낮은 우선순위 40개 동시 160회 중 1회 재현, `Position { play: 1, index: 0 }` → `{ play: 1, index: 8 }`). 요청 전까지 따라잡은 상태를 기다리게 고친 뒤 같은 조건 600회 통과(`8e72666d`) |
| `gate-1223e` | `d3a3d6e0` | 21 | 1890 | 19 | 1478 | 498 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-32` 병합(편집기 본문, 한글 조합, CodeLens, minimap)과 위 검사 수정 뒤. lane 네 개가 빌드하는 중에 10분 38초. CI 와 같은 설정의 UI 검사도 1478 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1223f` | `2108dc40` | 21 | 1900(실패 1) | 19 | 1525 | 498 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-30` 병합(사이드바, Git 패널, diff, 충돌 띠). 앱 검사 `실제_app_diff_탭은_파일_편집기_설정과_상관없이_…` 1건 실패, 나머지 20단계 0. 30 의 새 검사가 overview ruler 테두리를 원래 색으로 찾는데, 먼저 합친 32 가 원본대로 절반 농도의 선 두 개로 바꿔서 생긴 낡은 기대값. 편집기마다 두 선(합 4개)을 단언하게 고친 뒤 diff 검사 21건 통과 |
| `gate-1224a` | `b358a756` | 21 | 1948 | 23 | 1578 | 503 | 187 | 172 | 10 | 596 | 단계 없음 | `fix-desktop-33` 병합(정의 이동, 자동 완성, 설명 창, 찾기 창, LSP)과 위 검사 수정 뒤. lane 여러 개가 빌드하는 중에 9분 34초. 공용 crate(`taide-lsp`) 변경이 있어 루트 workspace 도 실행: fmt·clippy 0, 2239 통과. 실패 0, clippy 7·fmt 5 |
| `gate-1224b` | `92d71249` | 21 | 1976(실패 1) | 23 | 1578 | 503 | 187 | 199 | 11 | 623 | 단계 없음 | `fix-desktop-34`(터미널)·`35`(Git·프로젝트) 병합. 앱 검사 `실제_app은_worktree와_앱에서_만든_저장소에서도_…` 1건 실패, 나머지 20단계 0. 화면은 바깥 커밋을 반영했고, 먼저 합친 30 이 그래프 행을 원본처럼 바꿔 폭이 모자란 행에서 커밋 제목이 사라져 생긴 낡은 기대값(원본 캡처 08-git 에서도 같음). 작성자 이름으로 확인하게 고친 뒤 Git 검사 77건과 반복 40회 통과. 루트 workspace fmt·clippy 0, 2268 통과 |
| `gate-1224c` | `8e01710f` | 21 | 2043(실패 1) | 23 | 1611 | 517 | 187 | 199 | 11 | 623 | 단계 없음 | `fix-desktop-36`(문서 수명·초점)·`38`(공용 부품·화면)·`37`(편집기 키·위젯) 병합. 앱 검사 `실제_app은_설정_그리기_panic을_…` 1건 실패, 나머지 20단계 0. 38 이 좁은 칸의 테마 목록을 한 열로 바꿔 목록이 길어지면서, 검사가 누르는 스위치가 창 밖으로 밀림. 창 높이를 3600 으로 맞춘 뒤 해당 파일의 검사 35건 통과. 루트 workspace fmt·clippy 0, 2269 통과 |

`gate-1214a`의 앱 통과 수 감소는 원격 서버 검사 83개 삭제 때문이고 그 뒤 새 검사 15개가 더해졌습니다. UI 는 원격 전용 검사 10개가 빠지고 새 검사 9개가 들어왔습니다. 같은 커밋에서 TS `typecheck`·`lint`(오류 0)·`format:check` 통과, `bun run test` 2980 통과입니다. CI `native` job 의 결과는 `docs/PROCESS.md`에 적습니다(2026-12-13 의 세 번은 앱 검사 흔들림으로 실패, 원인 일곱 가지 가운데 여섯을 2026-12-14 `fix-desktop-flaky` lane 이 고침).
