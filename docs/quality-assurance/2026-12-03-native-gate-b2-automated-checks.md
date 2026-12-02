# 배치 31-B2: 자동 검사 전체

> 작성일: 2026-12-03 · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B2 · 이 문서는 B2 단계를 실행하는 대로 절을 채웁니다. 아직 실행하지 않은 단계는 5절에 있습니다.

## 1. native 병합 게이트 (절차 2번)

| 실행 | 커밋 | 결과 | 로그 |
| --- | --- | --- | --- |
| 2026-12-03 | `a14819f0`(fork 위치 정리) | 앱 1733·inspection 18·UI 838·editor 491(무시 1)·syntax 187(무시 3)·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203a` |
| 2026-12-03 | `082e0827`(게이트 script 변경 뒤 확인) | 같은 수, 종료 코드 0 | `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203b` |

두 실행 모두 lane 4개가 빌드하는 중에 `nice -n 10`으로 돌렸습니다. wave 1~3 병합 뒤의 최종 구조에서 다시 실행한 결과를 이 표에 더합니다.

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

## 4. 테스트 부채

- 없음(이 문서 범위에서 새로 생긴 것).

## 5. 아직 실행하지 않은 단계

1. 절차 3번: `taide-native-retained` 테스트, remote-web `--features inspection` 테스트, 앱 `cargo check --all-targets` 경고의 기존 목록 대조. remote-web Wasm `--features canvas` check는 2026-12-03 fork 이동 검증에서 통과했습니다(`2026-12-03-native-structure-a4-fork-layout.md` 2절).
2. 절차 4번: 루트 workspace `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
3. native clippy 첫 실행.
4. 최종 구조(wave 1~3 병합 뒤)에서의 native 병합 게이트 재실행.
