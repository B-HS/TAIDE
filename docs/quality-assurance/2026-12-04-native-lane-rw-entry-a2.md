# rw-entry lane, 묶음 A2: 원격 자산 build script

> 작성일: 2026-12-04 · lane `rw-entry`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`, 브랜치 `lane/rw-entry`, 기준 커밋 `d2a477de`, A1 포함) · 대상 ID `remote-web-A2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 5.2·5.3·6.1·7.2·7.4절 8번
> 범위: 신규 `scripts/build-remote-web.ts`, wasm-bindgen CLI 0.2.129 1회 설치, 성공·의도적 실패 실행, wasm·자산 크기 측정. 번들 편입·CSP(A3), 브라우저 실기(A4), wasm 크기 감축 결정(P22)은 범위 밖입니다.
> 상태: A2 자동 검사·실행 기록 완료. 서버 번들 실경로와 브라우저 실기는 A3·A4라 기능표 판정은 partial입니다.

## 1. 대상과 결과 요약

| 완료 조건 | 결과 |
| --- | --- |
| 사양 5.3절 1~8 동작 구현 | 충족. `--target-dir`/`--out`, lock 기반 CLI 버전 확인, release wasm 빌드, `wasm-bindgen --target web --no-typescript`, `web/` 정적 파일 복사, 정렬된 `bundle-manifest.json`, 서버와 같은 규칙의 자체 검증, wasm·자산 바이트 출력 |
| CLI 버전 불일치·빌드 실패·검증 실패의 서로 다른 종료 코드 | 충족. CLI 버전 불일치 12, 빌드 실패 13, 검증 실패 17(CLI 없음 11, 인자 2, lock 10, 접착 코드 14, 정적 파일 15, manifest 쓰기 16과 구분) |
| 성공 1회와 의도적 실패 2회(CLI 없음, manifest 규칙 위반) 실제 실행 | 충족. 성공 exit 0, CLI 없음 exit 11, manifest 위반 exit 17(4.2·4.3절) |
| wasm·자산 크기 기록과 64MiB 상한 확인 | 충족. wasm 13,472,779 bytes, 자산 합계 13,632,260 bytes, 4 files, 상한 67,108,864 bytes의 20.3% |
| 공통 검사(web-entry wasm check, host 53 이상, probe `--locked`, fmt) | 충족. 53 passed·실패 0, 나머지 exit 0(5절) |
| QA 문서·기능표·영역 문서 갱신 | 이 문서, 기능표 `remote-entry-2` 행, 03·20 문서 갱신 한 줄(6절) |

## 2. 원본·사양 근거

- 자산 생성 절차는 사양 5.3절 1~8번 그대로입니다. 인자 기본값은 `--target-dir experiments/native-shell-spike/target`, `--out <target-dir>/remote-public`입니다.
- CLI 버전 고정은 사양 5.2절 A안입니다. lock의 `wasm-bindgen = "=0.2.129"`와 CLI `--version`이 정확히 같아야 합니다. 설치 위치는 `<target-dir>/tools/wasm-bindgen-0.2.129`이고 `.gitignore`의 `target` 아래라 저장소에 들어가지 않습니다.
- 종료 코드 단계 구분은 기존 `scripts/package-native.ts` 50~61행 `STEP_EXIT_CODE` 방식입니다.
- 자체 검증 규칙은 `native/taide-native-app/src/remote-assets.rs`의 `validate_manifest`·`load_bundle`·`mime`을 따릅니다: `index.html` 필수, entry 포함, manifest 자신 제외, 중복 금지, `.wasm` entry, `\0asm\x01\0\0\0` 머리, 파일 수 1024 이하, 합계 64MiB 이하, html·js·json·wasm·글꼴 확장자. 글꼴 확장자는 `crates/taide-infra/src/range_file.rs` 50~53행 `extension_mime`과 같습니다.
- 64MiB 상한의 근거는 `remote-assets.rs` 19행 `PACKAGED_PAYLOAD_BYTES` 64MiB이고, 실기 크기·첫 로드 시간은 사양 7.4절 8번입니다.

## 3. 구현

### 3.1 wasm-bindgen CLI 설치(허용된 네트워크 1회)

| 항목 | 값 |
| --- | --- |
| 명령 | `cargo install wasm-bindgen-cli --version =0.2.129 --locked --root /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-dist/tools/wasm-bindgen-0.2.129` |
| 결과 | exit 0, 50.73초. `wasm-bindgen`·`wasm-bindgen-test-runner`·`wasm2es6js` 설치 |
| 버전 확인 | `wasm-bindgen 0.2.129` |
| 저장소 영향 | 없음. 설치물은 lane target 아래이고 Cargo.toml·Cargo.lock을 바꾸지 않았습니다. yanked 경고는 CLI 자신의 설치 의존에 대한 것이고 저장소 lock과 무관합니다 |

### 3.2 `scripts/build-remote-web.ts`(340줄)

| 단계 | 동작 | 실패 exit |
| --- | --- | --- |
| 인자 | `--target-dir`·`--out` 절대 경로, `--verify-dir` 진단 모드. `--out`이 저장소 루트·remote-web 디렉터리·`web/`을 포함하면 거부 | 2 |
| CLI 확인 | lock에서 `wasm-bindgen` 버전을 읽고 `<target-dir>/tools/wasm-bindgen-<version>/bin/wasm-bindgen --version`과 비교. 없으면 설치 명령을 출력 | lock 10, 없음 11, 불일치 12 |
| 빌드 | `cargo build --release --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <target-dir>` | 13 |
| 접착 코드 | `wasm-bindgen --target web --no-typescript --out-name taide_remote_web --out-dir <out> <wasm>` | 14 |
| 정적 파일 | `native/taide-remote-web/web/` 아래를 재귀 복사. B3가 글꼴을 `web/` 아래에 두면 script 변경 없이 포함되고, 검증이 허용 확장자를 확인 | 15 |
| manifest | 출력 디렉터리의 파일을 정렬해 `{"format":"taide-rust-remote-v1","entryWasm":"taide_remote_web_bg.wasm","files":[...]}`를 씀. manifest 자신은 목록에 넣지 않음 | 16 |
| 자체 검증 | manifest 형식·키, entry, `index.html`, manifest 제외, 이름·중복, 디렉터리와 목록 일치, 1024개·64MiB, 확장자, wasm 머리, manifest 64KiB 상한 | 17 |
| 크기 기록 | wasm 바이트와 manifest 파일 합계 바이트, 파일 수, 상한을 출력 | - |

`wasm`은 빌드 산출물(`<target-dir>/wasm32-unknown-unknown/release/taide_remote_web.wasm`)을 접착 코드의 입력으로만 쓰고, 최종 출력은 wasm-bindgen이 만든 `taide_remote_web_bg.wasm`입니다. 검증 단계는 출력 디렉터리만 다시 읽으므로 `--verify-dir` 진단 모드에서도 같은 규칙을 재사용합니다. 이 진단 모드는 사양 5.3절에 없는 추가 표면이지만, manifest 규칙 위반 실패를 저장소 밖 fixture로 재현하고 A3가 복사할 출력을 재검사하는 데 씁니다.

## 4. 실행 기록

### 4.1 성공

`bun scripts/build-remote-web.ts --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-dist` → exit 0. 출력:

```text
build-remote-web: wrote /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-dist/remote-public
build-remote-web: wasm 13472779 bytes, assets 13632260 bytes in 4 files, limit 67108864 bytes
```

| 파일 | bytes |
| --- | ---: |
| `index.html` | 3,606 |
| `main.js` | 96 |
| `taide_remote_web.js` | 155,779 |
| `taide_remote_web_bg.wasm` | 13,472,779 |
| 합계(manifest 제외) | 13,632,260 |
| `bundle-manifest.json` | 191 |

`bundle-manifest.json`의 `files`는 `index.html`, `main.js`, `taide_remote_web.js`, `taide_remote_web_bg.wasm` 순으로 정렬되어 있고 manifest 자신은 없습니다. A1이 만든 release wasm 15,199,561 bytes보다 줄어든 것은 wasm-bindgen이 불필요한 section을 정리한 결과입니다. 감축을 위한 `[profile.release]`·`wasm-opt` 도입은 하지 않았습니다(P22).

`--verify-dir <성공 출력>`도 exit 0으로 같은 크기를 보고했습니다.

### 4.2 의도적 실패 1: CLI 없음

`bun scripts/build-remote-web.ts --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-no-cli` → exit 11. 출력: `cli-missing failed: <...>/tools/wasm-bindgen-0.2.129/bin/wasm-bindgen is missing. install it with: cargo install ...`. 이 경로에는 tools 디렉터리를 만들지 않았고, 빌드 전에 멈춥니다.

### 4.3 의도적 실패 2: manifest 규칙 위반

저장소 밖 fixture `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-manifest-violation/bundle-manifest.json`에 `index.html`이 빠진 manifest(`files: ["taide_remote_web_bg.wasm"]`)를 두고 실행했습니다.

`bun scripts/build-remote-web.ts --verify-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a2-manifest-violation` → exit 17. 출력: `verify failed: manifest files must contain index.html`. 서버 `validate_manifest`가 요구하는 `index.html` 규칙과 같습니다.

### 4.4 종료 코드 구분

| 단계 | exit | 실행 여부 |
| --- | ---: | --- |
| 인자 | 2 | 미실행(코드 경로만) |
| lock 읽기 | 10 | 미실행 |
| CLI 없음 | 11 | 실행, 4.2 |
| CLI 버전 불일치 | 12 | 미실행(0.2.129 정확히 설치됨) |
| 빌드 실패 | 13 | 미실행(빌드 성공) |
| 접착 코드 실패 | 14 | 미실행 |
| 정적 파일 복사 실패 | 15 | 미실행 |
| manifest 쓰기 실패 | 16 | 미실행 |
| 검증 실패 | 17 | 실행, 4.3 |

CLI 버전 불일치·빌드 실패·검증 실패가 각각 12·13·17로 다르고, CLI 없음 11도 별도입니다. 버전 불일치와 빌드 실패는 성공·실패 조건을 인위적으로 만들려면 설치본 교체나 입력 변조가 필요해 실행하지 않았고, 코드 경로와 종료 코드만 확인했습니다.

## 5. 공통 검사

| 검사 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <lane target>` | exit 0. 기존 eframe homepage·egui 입력 deprecation 경고만 |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <lane target> --no-fail-fast` | 53 passed, 0 failed. 통합 1+1+1+3+12+3+5+4+3+2+1+8+5+1+1+2, lib 0 |
| `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <lane target>` | exit 0. 기존 browser-editor dead_code 경고만 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0, 출력 없음 |

이번 묶음은 Rust 소스·Cargo.toml·Cargo.lock을 바꾸지 않았습니다. `--locked` 검사가 통과했고 script만 추가했으므로 lock diff는 없습니다. `git status`·`git diff`는 이 실행 환경에서 권한으로 거부되어 실행하지 못했고, 최종 변경 범위 확인은 메인이 해야 합니다.

## 6. 기능표·영역 문서

- 기능표 `docs/quality-assurance/2026-10-09-native-function-matrix.md`의 `remote-entry` 표에 `remote-entry-2` 행을 추가했습니다(판정 partial, 묶음 A2). 남은 것: A3 번들 편입·CSP·서버 `Catalog::packaged` 실경로, A4 브라우저 실기, P22 크기 감축 결정.
- `docs/handoff/native-completion/03-architecture.md` 1.2절과 `docs/handoff/native-completion/20-gates-31-33.md` 31-B6 절에 갱신(2026-12-04, rw-entry A2) 한 줄을 덧붙였습니다.
- 상단 합계 표와 데스크톱 행은 건드리지 않았습니다.

## 7. 원본과 다르게 둔 점, 실기 미확인

- 원본은 Vite가 TypeScript 번들을 만들지만 native 원격 클라이언트는 Rust wasm이라 대응하는 원본 build script가 없습니다. 사양 5.3절을 그대로 구현했습니다.
- `--verify-dir`는 사양에 없는 진단 모드입니다. 본 경로의 동작을 바꾸지 않고 검증 단계만 재사용합니다.
- 정적 파일은 `web/` 전체를 재귀 복사합니다. B3가 글꼴을 둘 위치를 미리 고정하지 않았고, 검증이 허용 확장자를 확인합니다.
- CLI 설치 위치가 `<target-dir>/tools/...`이므로 A3의 `package-native.ts`가 자산을 만들 때 같은 `--target-dir`를 넘기거나 CLI를 그 위치에 설치해야 합니다. CI에 새 설치 단계가 필요합니다.
- 실기 미확인: 브라우저에서 CSP(`'wasm-unsafe-eval'`는 A3) 아래 wasm 컴파일·splash 제거·WebGL2/WebGPU·IME, 첫 로드 시간. 사양 7.4절 1·2·3·8번과 A4 체크시트 대상입니다.
- wasm 13.5MB는 64MiB 상한 안입니다. 줄일지는 실기 로드 시간과 함께 P22(릴리스 프로필·wasm-opt 도입)로 결정해야 합니다.
- 이 환경에는 worktree `node_modules`가 없어 Prettier 검사를 실행하지 못했습니다. script는 기존 script와 같은 4칸·작은따옴표·세미콜론 없음 형식을 따랐고, 메인 병합 게이트의 `format:check`에서 확인해야 합니다.
- Rust 빌드 경고(eframe homepage, egui `f32::EPSILON`, browser-editor dead_code)는 이번 변경 전부터 있던 것이며 새 경고를 만들지 않았습니다.
- 2026-12-04 리뷰 수정: `--out` 가드의 포함 방향이 반대여서 `--out <repo>/native/taide-remote-web/src`를 허용하고 `rm`으로 추적 소스를 지울 수 있던 결함을 고쳤습니다. `resolve`한 out이 `REPO_ROOT` 안이면서 `--target-dir` 밖이면 `rm` 전에 exit 2로 거부하고, `--out .../native/taide-remote-web/src`·`.../native/taide-remote-web` 실행 exit 2와 `src/lib.rs`·`web/index.html`·`web/main.js` 보존, 정상 `--target-dir .../a2-dist` 성공 exit 0을 재확인했습니다.
- 2026-12-04 재검증 보강: `isWithin`이 parent `/`에서 `//` 접두사를 만들어 `--out /`를 허용하던 결함과, out이 target-dir의 상위일 때 `rm`이 target-dir를 포함해 지울 수 있던 위험을 고쳤습니다. `isWithin`은 parent가 `/`여도 동작하고, `isWithin(out, targetDir)` 또는 out === targetDir이면 exit 2로 거부합니다. `--out /`·`--out /private/tmp/taide-a4`(target `/private/tmp/taide-a4/target`) 실행 exit 2와 `src/lib.rs`·`web/index.html`·`web/main.js`·target의 `sentinel.txt`·wasm-bindgen CLI 보존, 정상 성공 exit 0을 재확인했습니다.

## 8. 테스트 부채·남은 위험

- `build-remote-web.ts`의 자동 단위 검사는 없습니다. 성공·실패 실행 기록이 이번 검증이고, 다음 묶음에서도 script를 고치면 4절 실행을 다시 해야 합니다.
- CLI 버전 불일치(12)·빌드 실패(13)·접착 코드 실패(14)는 코드 경로만 확인했습니다. 실패 조건을 만들려면 도구 교체나 입력 변조가 필요해 이번 범위에서 실행하지 않았습니다.
- 서버가 이 출력을 실제로 읽는 경로는 A3의 번들 편입 뒤에 확인합니다. 지금은 `remote-assets.rs` 규칙을 script에서 다시 구현해 맞춘 상태입니다.
- `remote-public`은 lane target 아래에만 있고 저장소에 커밋하지 않습니다. 재현하려면 CLI 설치(네트워크)와 wasm release 빌드가 필요합니다.
- 기능표·영역 문서 갱신과 script 추가가 같은 worktree에 있으므로, 메인이 git diff로 변경 범위를 확인해야 합니다.
