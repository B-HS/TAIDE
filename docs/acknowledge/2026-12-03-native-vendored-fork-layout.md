# vendored fork 위치와 native workspace 구성 (배치 31-A4·A5)

> 최종 갱신일: 2026-12-03 · 근거 지시: 2026-12-01 사용자 결정 5번("구조 정리에 한해 허용"), 2026-12-03 `/goal`(결정은 원본을 보고 메인이 정함)

## 배경

`docs/handoff/native-completion/20-gates-31-33.md` 31-A4는 fork 위치를 어떻게 할지, 31-A5는 native workspace를 합칠지를 "결정 필요"로 남겼습니다. 2026-12-03 기준 사실은 다음과 같았습니다.

- 제품 crate가 실험 폴더를 가리켰습니다: 앱·remote-web의 eframe fork(`experiments/native-shell-spike/vendor/eframe`), 앱·터미널의 vte fork(`experiments/terminal-core-spike/vendor/vte`), 앱 예제 `native-lsp-mock`의 소스(`experiments/lsp-coordinator-spike/src/bin/mock-server.rs`).
- UI crate와 remote-web이 앱 crate 안의 폴더(`native/taide-native-app/vendor/egui-input`)를 가리켰습니다.
- fork가 세 곳(`experiments/*/vendor`, 앱 `vendor`, 터미널 `vendor`)에 흩어져 있었습니다.

## 결정

1. fork 8개를 모두 `native/vendor/<폴더>`로 모읍니다(목록은 `native/vendor/README.md`). 제품 crate는 `experiments/`를 가리키지 않습니다.
2. LSP mock 소스는 앱 crate의 `examples/native-lsp-mock.rs`로 옮기고, spike crate(`experiments/lsp-coordinator-spike`)가 그 파일을 `[[bin]] mock-server`로 가리킵니다. 의존 방향이 제품 → 실험에서 실험 → 제품으로 바뀝니다.
3. 문서 자산만 두던 `native/taide-native-app/vendor/eframe`은 지웁니다. vendored egui 문서 예제의 상대 경로(`../eframe/data/icon.png`)가 이제 실제 fork의 같은 파일(바이트 동일)을 가리킵니다. 출처 기록은 `native/vendor/eframe/TAIDE-CHANGES.md`로 옮겼습니다.
4. 동결 `native/taide-remote-web`은 `Cargo.toml`과 `tests/browser-probe/Cargo.toml`의 path 값 3곳만 바꿉니다. 소스와 `Cargo.lock`은 그대로입니다.
5. native workspace는 지금처럼 crate별로 둡니다(31-A5의 A안). `native/Cargo.toml` 하나로 합치는 일은 배치 33에서 루트 workspace를 다시 짤 때 함께 정합니다.

## 이유

- path 의존은 `Cargo.lock`에 경로를 적지 않으므로 위치만 옮기면 lockfile이 바뀌지 않습니다. 실제로 앱·UI·터미널·editor·syntax·retained·remote-web·browser-probe의 `cargo metadata --locked --offline`이 모두 통과했습니다.
- 한 곳에 모으면 UI가 앱 폴더 안을 가리키는 역방향 경로가 없어지고, 배치 33에서 workspace를 합칠 때 `exclude = ["vendor"]` 한 줄로 끝납니다.
- workspace를 지금 합치면 lockfile 5개가 하나가 되어 의존 버전 선택이 바뀔 수 있습니다. 그 비교와 전체 게이트는 TS·Tauri 제거로 루트 workspace가 어차피 바뀌는 배치 33에서 한 번에 하는 편이 변경 횟수가 적습니다.

## 기각된 대안

- 실험 폴더의 fork 2개만 옮기고 앱·터미널 안의 fork는 그대로 두기: fork 위치가 두 규칙으로 남고 UI → 앱 폴더 경로가 그대로입니다.
- LSP mock 소스를 복사해 두 곳에 두기: 같은 파일이 둘이 됩니다.
- 지금 `native/Cargo.toml`로 통합(31-A5의 B안): 위 "이유" 3번.

## 구현하며 확인한 것

- fork를 쓰는 crate의 workspace 디렉터리 밖에 두면 Cargo가 그 manifest를 workspace 적재 단계에서 읽습니다. 그래서 파일이 없는 target 선언은 오류가 됩니다. `rhwp`의 가져오지 않은 예제 `pr599_png_gateway` 선언 하나가 여기에 걸려 manifest에서 지웠습니다(`native/vendor/rhwp/UPSTREAM.md` 국소 변경 1번).
- 같은 이유로 fork manifest의 Cargo lint 경고(예: eframe의 `package.homepage is redundant`)가 빌드 로그에 나옵니다. eframe은 옮기기 전에도 앱 디렉터리 밖이라 같은 경고가 있었습니다(2026-12-01 게이트 로그 `gate-1201g/app.log`).
- `experiments/terminal-core-spike`, `lsp-coordinator-spike`, `editor-core-spike`, `wezterm-core-spike`는 옮기기 전 기준 커밋에서도 `cargo metadata --locked --offline`이 실패합니다(lockfile이 낡음). 이번 이동과 무관하며 고치지 않았습니다.
- `native-terminal-queue-fixture`를 제품 `[[bin]]`에서 검사 전용으로 바꾸는 일과 fork별 상류 대조·unsafe 재확인은 하지 않았습니다. 31-B5·B6에서 다룹니다.

## 31-A5의 CI job (같은 날 추가)

- `.github/workflows/ci.yml`에 job `native`를 더했습니다. 로컬 병합 게이트 script(`docs/utils/2026-11-03-native-merge-gate.sh`)를 그대로 실행합니다. 검사 목록의 출처를 하나로 두기 위해서입니다.
- 그래서 게이트 script를 옮겨 쓸 수 있게 바꿨습니다: 저장소 루트를 script 위치에서 구하고, `TAIDE_NATIVE_TARGET_DIR`(target 위치)과 `TAIDE_NATIVE_GATE_ONLINE=1`(`--offline` 생략)을 받으며, `timeout` 명령이 없으면 제한 없이 실행하고, 한 단계라도 실패하면 종료 코드 1로 끝납니다. 인자 없이 쓰는 로컬 사용법과 출력 형식은 그대로입니다.
- 트리거는 기존 job과 같습니다(`dev`·`main` push와 pull request). `to_rust_native` push에는 걸지 않았습니다. macOS 러너 시간이 push마다 들고, 이 브랜치의 검증은 로컬 게이트가 이미 하기 때문입니다.
- target은 캐시하지 않습니다(`cache-targets: false`). native 테스트 대상 한 벌이 로컬에서 약 25GB라 저장소 캐시 한도(10GB)를 넘습니다. 러너 디스크를 아끼려고 `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`을 줍니다.
- 확인하지 못한 것: 실제 CI 실행. 러너의 디스크와 시간, GUI 없는 러너에서의 검사 결과는 `dev`로 가는 첫 pull request에서 처음 나옵니다. 그때 결과를 기록하고 필요하면 단계를 나눕니다(20 문서 31-A5 절차 4번).
- native clippy는 이번에 넣지 않았습니다. 지금까지 어떤 게이트에도 없었으므로 31-B2에서 처음 실행해 결과를 본 뒤 정합니다.
