# CI 의 빌드 캐시가 바뀐 저장소 안 crate 를 다시 빌드하지 않을 수 있음 (2026-12-16)

## 증상

- 2026-12-16 23:04 에 CI `native` job 에 묶음별 빌드 캐시(`Swatinem/rust-cache` 의 target 캐시)를 켰습니다(`docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` 의 C).
- 캐시가 채워진 뒤의 첫 실행(run 49820915145, 23:34)에서 `native (ui)` 가 1분 38초에 끝났습니다. 게이트 단계 안에서 UI 검사(`ui`)가 60초, `clippy-ui` 가 13초였습니다. 캐시가 없던 직전 실행은 8분 37초였습니다.
- UI 검사 실행만 약 52초가 걸리므로(run 49771122329 의 `finished in` 합), 60초는 UI crate 와 검사 실행 파일 38개를 하나도 다시 컴파일하지 않았다는 뜻입니다. 의도는 "registry 의존성만 캐시하고 저장소 안 crate 는 매번 다시 컴파일"이었습니다.

## 재현(로컬, 결정적)

임시 crate 하나로 cargo 1.100.0 의 최신 여부 판정을 확인했습니다(`/private/tmp/claude-501/s/125527500613/scratchpad/freshness-probe`).

| 조작 | `cargo build -v` 의 판정 |
| --- | --- |
| 내용은 그대로 두고 수정 시각만 새로 바꿈(`touch src/lib.rs`) | `Dirty … the file src/lib.rs has changed` → 다시 컴파일 |
| 내용을 바꾸고 수정 시각을 과거로 되돌림(`touch -t 202001010000`) | `Fresh` → 다시 컴파일하지 않음(옛 산출물 사용) |
| 위 상태에서 추적 파일 전부를 `touch` | `Dirty` → 다시 컴파일 |

## 원인

- cargo 는 저장소 안 crate(path 의존성과 workspace member)의 최신 여부를 내용이 아니라 수정 시각으로 판단합니다. 소스의 수정 시각이 지난 빌드의 기록보다 새로울 때만 다시 빌드합니다.
- CI 에서는 checkout 이 먼저 돌고 캐시 복원이 그 뒤에 돕니다. 복원된 산출물의 시각이 checkout 된 소스보다 새것으로 보이면, 소스 내용이 캐시를 만든 때와 달라도 cargo 는 `Fresh` 로 판정합니다. 실행 49820915145 의 `ui` 묶음이 아무것도 다시 컴파일하지 않은 것이 이 경우에 해당합니다(복원된 파일의 시각을 runner 에서 직접 읽어 확인하지는 못했습니다. 판정은 소요 시간과 로컬 재현에 근거합니다).
- 이 action 은 workspace 밖에 있는 path 의존성의 산출물을 캐시에 남깁니다. native crate 는 crate 마다 workspace 가 따로라, vendored fork 와 이웃 native crate, 공용 `crates/` 가 모두 "workspace 밖 path 의존성"으로 남습니다.
- 결과: 캐시를 만든 뒤에 바뀐 저장소 안 코드가 CI 에서 다시 빌드되지 않고, 옛 실행 파일로 검사가 돌아 틀린 통과(또는 틀린 실패)가 나올 수 있습니다.

## 영향 범위

- 캐시를 복원해 돈 실행은 49820915145 하나입니다(`ui`·`crates`·`app-extra` 묶음. `app` 묶음은 캐시가 없었음).
- 그 실행과 캐시를 만든 실행(49814905849) 사이에 바뀐 저장소 안 코드는 `fix-desktop-11` 의 앱 검사 파일과 앱 crate 세 줄입니다. UI·editor·syntax·terminal·retained·공용 crate 는 바뀌지 않아 `ui`·`crates` 묶음의 결과는 옛 산출물이어도 같은 코드입니다. `app-extra` 묶음(앱 inspection 검사 18건과 앱 clippy)은 옛 앱 산출물로 돌았을 수 있어 그 실행의 `app-extra` 결과는 믿지 않습니다.
- 그 실행은 `app` 묶음의 검사 실패로 전체가 failure 였고, 이 실행을 근거로 한 판정(31-B2 등)은 없습니다. 병합 판단은 로컬 게이트(`gate-1216e`, 캐시와 무관)로 했습니다.

## 해결

- `rust`·`native` job 에서 캐시 복원 바로 뒤에 추적 파일 전부의 수정 시각을 새로 고칩니다(`git ls-files -z | xargs -0 touch`). 저장소 안 소스가 복원된 어떤 산출물보다도 새로워지므로 저장소 안 crate 는 반드시 다시 빌드됩니다. registry 의존성은 수정 시각이 아니라 버전과 checksum 으로 판정되므로 캐시된 채로 남습니다.
- 처음 의도한 동작(registry 의존성만 캐시)과 같아집니다. 저장소 안 crate 까지 캐시하는 방법은 쓰지 않습니다(틀린 통과를 낼 수 있음).

## 검증

- 로컬 실험의 셋째 행: `Fresh` 로 잘못 판정된 상태에서 `git ls-files -z | xargs -0 touch` 뒤 `Dirty` → 다시 컴파일.
- workflow: `actionlint` 종료 코드 0, prettier 통과.
- CI: 이 수정을 담은 push 의 묶음별 소요 시간을 `docs/PROCESS.md` 에 적습니다. `ui` 묶음이 다시 분 단위(저장소 안 crate 컴파일 포함)로 돌아오면 의도대로입니다.

## 남은 위험

- 저장소 밖에서 만들어지는 빌드 입력(예: `bun install` 이 만든 `node_modules` 를 build script 가 읽는 경우)은 추적 파일이 아니라 이 조치의 대상이 아닙니다. 지금 native crate 의 build script 가 그런 입력을 읽는지는 확인하지 않았습니다.
- `rust` job 은 이 변경 전부터 target 캐시를 써 왔습니다. 루트 workspace 의 crate 는 모두 workspace member 라 action 이 산출물을 지우고 저장하므로 같은 위험은 없다고 보지만, 같은 단계를 넣어 action 의 내부 동작에 기대지 않게 했습니다.
