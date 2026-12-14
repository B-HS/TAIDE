# native vendored fork 목록

> 최종 갱신일: 2026-12-14 · 배치 31-A4에서 fork 위치를 이 디렉터리로 모았습니다. 2026-12-14에 `native/taide-remote-web`을 지워(`docs/acknowledge/2026-12-14-native-remote-removal.md`) "쓰는 곳"에서 remote-web을 뺐습니다.

native crate가 path 의존이나 `[patch.crates-io]`로 쓰는 fork는 모두 이 디렉터리에 있습니다. 각 fork의 변경 내용과 근거는 그 폴더의 출처 문서가 정본입니다.

| 폴더                 | 상류                                  | 출처 문서          | 쓰는 곳                                                                                                 | 이전 위치                                                | 상류 대조일                                                     |
| -------------------- | ------------------------------------- | ------------------ | ------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- | --------------------------------------------------------------- |
| `eframe`             | eframe 0.36.2 (crates.io)             | `TAIDE-CHANGES.md` | 앱 의존, 앱 `tests/paste-shortcuts.rs`, `experiments/native-shell-spike`                               | `experiments/native-shell-spike/vendor/eframe`           | 2026-12-03: 변경 9·추가 4·끝 줄바꿈만 다름 22, 새 `unsafe` 0     |
| `egui-input`         | egui 0.36.2, commit `49682f8b`        | `UPSTREAM.md`      | 앱·UI의 `[patch.crates-io]`                                                                             | `native/taide-native-app/vendor/egui-input`              | 2026-12-03: 공통 116 중 동일 104·변경 12, 추가 4, 새 `unsafe` 0 |
| `vte`                | vte 0.15.0 (crates.io)                | `TAIDE-CHANGES.md` | 앱·터미널의 `[patch.crates-io]`, `experiments/terminal-core-spike`, `experiments/terminal-feature-gate` | `experiments/terminal-core-spike/vendor/vte`             | 2026-12-03: 변경 4·추가 1, 새 `unsafe` 0                         |
| `alacritty-terminal` | alacritty_terminal 0.26.0 (crates.io) | `UPSTREAM.md`      | 터미널 의존, `experiments/terminal-feature-gate`                                                        | `native/taide-native-terminal/vendor/alacritty-terminal` | 2026-12-03: 변경 13·추가 3, 새 `unsafe` 0                        |
| `wry-preview`        | wry 0.55.1 (crates.io)                | `UPSTREAM.md`      | 앱 의존                                                                                                 | `native/taide-native-app/vendor/wry-preview`             | 2026-12-03: 변경 2·추가 2, 새 `unsafe` 0                         |
| `rhwp`               | rhwp v0.8.2, commit `9b16aa9e`        | `UPSTREAM.md`      | 앱 의존, 앱 검사의 `saved/blank2010.hwp` 고정물                                                         | `native/taide-native-app/vendor/rhwp`                    | 2026-12-03(상류 commit 압축 파일과 대조) |
| `cfb-retained`       | cfb 0.14.0 (crates.io)                | `UPSTREAM.md`      | `rhwp`의 path 의존                                                                                      | `native/taide-native-app/vendor/cfb-retained`            | 2026-12-03: 변경 11·추가 1, 새 `unsafe` 0                        |
| `zip-retained`       | zip 8.6.0 (crates.io)                 | `UPSTREAM.md`      | `rhwp`의 path 의존                                                                                      | `native/taide-native-app/vendor/zip-retained`            | 2026-12-03: 변경 9·추가 1, 새 `unsafe` 0                         |

상류 대조는 cargo registry 캐시의 같은 버전 `.crate`를 읽어 파일마다 바이트를 비교하고, 바뀌었거나 추가된 `.rs` 파일에서 상류에 없는 `unsafe` 줄을 셉니다(`docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`, 결과 `docs/quality-assurance/2026-12-03-native-gate-b5-security.md` 3절). 상류에만 있는 파일(`Cargo.toml.orig`, `Cargo.lock`, 검사 corpus 등)은 숫자에 넣지 않았습니다. 다시 대조하려면 저장소 어느 checkout에서든 `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`를 실행합니다. script는 자기 위치에서 저장소 루트를 찾고, registry 캐시는 `CARGO_HOME`(없으면 `/Users/hyunseokbyun/development/rust/cargo`) 아래 `registry/cache/index.crates.io-1949cf8c6b5b557f`에서 읽습니다.

## 규칙

- fork 폴더는 어느 Cargo workspace의 member도 아닙니다. 쓰는 crate가 `../vendor/<폴더>`로 가리킵니다.
- fork끼리는 형제 경로(`../cfb-retained`)로, 공용 helper는 `../../taide-native-retained`로 가리킵니다.
- `egui-input`의 문서 예제는 `../eframe/data/icon.png`를 상대 경로로 읽으므로 `eframe`과 `egui-input`은 같은 디렉터리에 있어야 합니다.
- fork를 고치면 그 폴더의 출처 문서에 날짜, 대상 파일, 이유, 검증 문서를 덧붙입니다.
- 결정 기록: `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md`.
