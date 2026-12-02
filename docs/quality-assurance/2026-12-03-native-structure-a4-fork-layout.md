# 배치 31-A4: vendored fork 위치 정리 검증

> 작성일: 2026-12-03 · 작업 위치: 메인 작업 트리(`to_rust_native`, 기준 `8a7902a5`) · 결정: `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md` · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-A4

## 1. 바꾼 것

| 종류 | 내용 |
| --- | --- |
| 디렉터리 이동(`git mv`, 875파일) | fork 8개를 `native/vendor/`로: `eframe`·`vte`(실험 폴더에서), `egui-input`·`wry-preview`·`rhwp`·`cfb-retained`·`zip-retained`(앱 `vendor`에서), `alacritty-terminal`(터미널 `vendor`에서) |
| 파일 이동 | `experiments/lsp-coordinator-spike/src/bin/mock-server.rs` → `native/taide-native-app/examples/native-lsp-mock.rs` |
| 삭제(3파일) | 문서 자산 폴더 `native/taide-native-app/vendor/eframe`(`LICENSE-MIT`, `README.md`, `data/icon.png`). `LICENSE-MIT`와 `data/icon.png`는 `native/vendor/eframe`의 같은 파일과 바이트가 같음(`cmp`), README의 출처 기록은 `native/vendor/eframe/TAIDE-CHANGES.md`로 옮김. `git hash-object native/vendor/eframe/data/icon.png` = `4ce7cc588ecd1b3a0bf81a79dc04677c21e9bf98`(12,052 bytes)로 기록과 같음 |
| Cargo path 값 | 앱(`[[example]]` 경로, rhwp·eframe·wry·egui·vte, `[workspace] exclude` 줄 삭제), 터미널(alacritty·vte, `exclude` 줄 삭제), UI(egui), remote-web(eframe·egui), remote-web `tests/browser-probe`(egui) |
| fork 내부 path 값 | `cfb-retained`·`rhwp`·`zip-retained`·`alacritty-terminal`·`vte`의 `taide-native-retained` 경로를 `../../taide-native-retained`로 |
| fork manifest | `rhwp`의 가져오지 않은 예제 `pr599_png_gateway` 선언 삭제(3절) |
| 실험 crate | `native-shell-spike`(eframe 경로), `terminal-core-spike`(vte 경로, `members` 줄 삭제), `terminal-feature-gate`(alacritty·vte 경로), `lsp-coordinator-spike`(`[[bin]] mock-server` 추가) |
| Rust 경로 | 앱 `src/preview_hwp.rs`와 `tests/preview-hwp*.rs` 3개의 `include_bytes!` 고정물 경로, `tests/paste-shortcuts.rs`의 `#[path]` |
| 문서 | `native/vendor/README.md`(fork 목록) 신규, `THIRD_PARTY_LICENSES.md`의 자산 경로, `native/vendor/eframe/TAIDE-CHANGES.md`·`native/vendor/rhwp/UPSTREAM.md` 덧붙임 |

동결 `native/taide-remote-web`은 `Cargo.toml` 2줄과 `tests/browser-probe/Cargo.toml` 1줄의 path 값만 바뀌었고 소스와 `Cargo.lock`은 그대로입니다.

## 2. 검증

명령은 모두 `--locked --offline`, 컴파일 확인은 `--target-dir experiments/native-shell-spike/target`과 낮은 우선순위(`nice -n 10`, `-j 6`)로 실행했습니다(같은 시간에 lane 4개가 빌드 중).

| 명령 | 결과 |
| --- | --- |
| `cargo metadata --format-version 1` — 앱, UI, 터미널, editor, syntax, retained, remote-web, remote-web `tests/browser-probe`, `experiments/native-shell-spike`, `experiments/terminal-feature-gate` | 10개 모두 통과(lockfile 변경 없음) |
| 같은 명령 — `experiments/terminal-core-spike`, `lsp-coordinator-spike` | 실패("cannot update the lock file"). 옮기기 전 기준 커밋(`d80bf720`의 worktree)에서도 같은 실패이고 `editor-core-spike`, `wezterm-core-spike`도 같음. 이번 이동과 무관 |
| 앱 `cargo check --all-targets`(첫 실행) | 실패: `native/vendor/rhwp/Cargo.toml: can't find pr599_png_gateway example`(3절) |
| 앱 `cargo check --all-targets`(rhwp manifest 수정 뒤) | 통과. 경고 28줄은 기존 종류(deprecated `fetch_update`·`NS*KeyMask`·`NSFilenamesPboardType`, `unnecessary unsafe`, `is_applying`·`fixture_with_emmet_peek` 미사용, eframe manifest의 `package.homepage is redundant`) |
| UI `cargo check --all-targets --features native-host,inspection` | 통과 |
| 터미널 `cargo check --all-targets` | 통과 |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과 |
| 같은 명령 `--features canvas` | 통과 |

병합 게이트(커밋 `a14819f0`, `nice -n 10 bash docs/utils/2026-11-03-native-merge-gate.sh /Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203a`, lane 4개가 빌드하는 중에 실행): 모든 단계 종료 코드 0. 앱 1733·inspection 18·UI 838·editor 491(무시 1)·syntax 187(무시 3)·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과. 통과 수는 이동 전 마지막 게이트(`8edd2039`, `gate-1201g`)와 같습니다. 통과 뒤 푸시했습니다.

## 3. rhwp manifest의 예제 선언

- 증상: fork를 앱 디렉터리 밖으로 옮긴 뒤 앱의 `cargo check`가 `can't find pr599_png_gateway example at examples/pr599_png_gateway.rs`로 끝났습니다. `cargo metadata`는 통과했습니다.
- 원인: Cargo는 workspace 디렉터리 밖의 path 의존을 만나면 그 의존이 어느 workspace 소속인지 보려고 manifest를 workspace 적재 단계에서 읽고, 빌드 명령은 적재된 manifest의 치명 경고를 오류로 올립니다. 옛 위치는 앱 디렉터리 안이면서 `[workspace] exclude`에 들어 있어 이 적재가 일어나지 않았습니다. rhwp fork는 `src`만 가져오고 `examples/`는 가져오지 않았는데 manifest에는 예제 선언이 남아 있었습니다.
- 수정: manifest에서 그 `[[example]]` 선언(주석 포함 4줄)을 지웠습니다. 소스는 바꾸지 않았습니다.
- 확인: 수정 뒤 앱·터미널 workspace 적재 단계의 진단은 eframe manifest lint 경고 하나뿐입니다(`cargo check -p taide-native-retained`로 적재만 확인).

## 4. 완료 기준 대조 (20 문서 31-A4)

- `rg -n "experiments/" native --glob "Cargo.toml" --glob "*.rs" -g "!**/vendor/**"`: 0건(이동 전 6건).
- 모든 fork에 출처 문서가 있음: `native/vendor/README.md` 표의 "출처 문서" 열.
- 남긴 것: fork별 상류 대조와 unsafe 재확인(31-B5 3번), `native-terminal-queue-fixture`의 검사 전용화 또는 번들 제외(31-B6), fork 유지보수 주기 합의(parity plan 11절).

## 5. 테스트 부채

1. 실험 crate 4개의 낡은 lockfile: 재현은 `cargo metadata --locked --offline --manifest-path experiments/<이름>/Cargo.toml`. 제품과 게이트가 쓰지 않아 고치지 않았습니다. 위험: 그 spike를 다시 빌드하려면 lockfile 갱신이 필요함. 시점: 배치 33에서 `experiments/`를 정리할 때.
