# rw-entry lane, 묶음 A3: CSP와 번들 편입

> 작성일: 2026-12-04 · lane `rw-entry`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`, 브랜치 `lane/rw-entry`, 기준 커밋 `a5a7986f`, A1·A2 포함) · 대상 ID `remote-web-A3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 2.3·5.4·6.1·7.4절
> 범위: `BROWSER_CSP`의 `script-src`에 `'wasm-unsafe-eval'` 추가, 두 CSP 검사 강화, `scripts/package-native.ts`의 remote-assets 단계(19)와 `verify-contents` manifest 검사, 실제 release 번들 실행·서명 검증. 브라우저 실기(A4)와 wasm 크기 감축 결정(P22)은 범위 밖입니다.
> 상태: A3 자동 검사·번들 실행 기록 완료. 브라우저에서 CSP 아래 wasm이 실제로 시작하는지는 A4 실기라 기능표 판정은 partial입니다.

## 1. 대상과 결과 요약

| 완료 조건 | 결과 |
| --- | --- |
| `BROWSER_CSP`의 `script-src`가 `'self' 'wasm-unsafe-eval'` | 충족. `remote-serving.rs` 16행, `script-src 'self' 'wasm-unsafe-eval'` |
| 두 CSP 검사가 `'wasm-unsafe-eval'` 포함과 `'unsafe-eval'`·script `'unsafe-inline'` 없음을 단언하고, 상수 수정 전 실패 | 충족. 두 검사 모두 `'wasm-unsafe-eval'` 단언에서 exit 101로 실패한 뒤 상수 수정 후 4+4 통과(4.1·4.2절) |
| `package-native.ts`가 assemble 뒤 서명 전에 A2 script를 실행해 `Contents/Resources/remote-public` 생성, 실패는 `remote-assets`(19) | 충족. `plutil -lint` 뒤 `bun scripts/build-remote-web.ts --target-dir <T>` 실행 후 재귀 복사, 실패는 `fail('remote-assets', ...)`(3.2절) |
| `verify-contents`가 manifest와 manifest의 모든 파일 존재 확인 | 충족. `bundle-manifest.json`을 읽어 `files` 문자열 배열을 확인하고 각 항목을 `stat`(3.2절) |
| `bun scripts/package-native.ts --target-dir <T>` exit 0, 번들 안 manifest 확인 | 충족. exit 0, `Contents/Resources/remote-public/bundle-manifest.json`과 4개 파일, 서명 검증 exit 0(4.3절) |
| 앱 lib 필터 `remote_http`·`remote_assets`(`--test-threads=2`)와 공통 검사 통과 | 충족. 4+4 통과, `remote_` 85 통과(금지 휴지통 1건 `--skip`), web-entry wasm check·remote-web 53·probe·fmt exit 0(5절) |
| QA·기능표·영역 문서 갱신 | 이 문서, 기능표 `remote-entry-3` 행, 03·20 문서 갱신 한 줄(6절) |

## 2. 원본·사양 근거

- 사양 2.3절 1번: 지금 `script-src 'self'`는 WebAssembly 컴파일을 막는다는 것을 기본 가정으로 두고, `'unsafe-eval'`·인라인 script 없이 `'wasm-unsafe-eval'`만 더합니다. 실제 브라우저 확인은 A4 실기입니다.
- 사양 5.4절: `REMOTE_PUBLIC_PENDING` 경고를 지우고 `STEP_EXIT_CODE`에 `'remote-assets': 19`를 더하며, assemble 뒤 서명 전에 A2 script(사양 5.3절)를 실행해 결과를 `join(RESOURCES_DIR, 'remote-public')`에 복사합니다. `verify-contents`에는 manifest와 manifest의 모든 파일 존재 확인을 더합니다.
- 서버는 번들 안에서 `Catalog::packaged`가 `Contents/Resources/remote-public/`을 읽습니다(`native/taide-native-app/src/remote-assets.rs` 71~99행). 기존 검사 `remote_assets::tests::생산용_bundle은_경로_manifest_entry_상한을_검증하고_메타데이터를_제공하지_않는다`가 이 경로 계산을 확인합니다.
- CSP 원본은 Tauri `src-tauri/src/domain/remote/serving.rs` 14행과 같았고, 원본 TS 번들에는 wasm이 없어 원본 CSP가 이 경우를 다룬 적이 없습니다.

## 3. 구현

### 3.1 CSP와 단언

`native/taide-native-app/src/remote-serving.rs` 16행 `script-src 'self'`를 `script-src 'self' 'wasm-unsafe-eval'`로 바꿨습니다. 나머지 지시문(`style-src`의 `'unsafe-inline'`, worker·connect 등)은 원본 그대로입니다.

두 검사는 CSP 헤더 전체에서 `script-src` 지시문만 골라 단언합니다.

- `native/taide-native-app/src/remote-http-tests.rs` 286~299행: `script-src 'self'`로 시작, `'wasm-unsafe-eval'` 포함, `'unsafe-eval'` 없음, `'unsafe-inline'` 없음.
- `native/taide-native-app/src/remote-assets-tests.rs` 278~291행: 같은 네 단언.

`'wasm-unsafe-eval'`은 `unsafe-eval`이라는 부분 문자열을 포함하므로, 기대값을 문자열 전체에 대고 검사하면 새 토큰 자체가 `'unsafe-eval'` 단언과 충돌합니다. 그래서 두 검사 모두 `;`로 지시문을 나눠 `script-src` 지시문 안에서만 검사합니다. 이렇게 해야 style-src의 `'unsafe-inline'`을 script-src 위반으로 오인하지 않습니다.

### 3.2 `scripts/package-native.ts`

| 위치 | 변경 |
| --- | --- |
| 17~21행 | `REMOTE_PUBLIC_DIRECTORY`·`REMOTE_PUBLIC_PATH`·`BUNDLE_MANIFEST_NAME`·`BUNDLE_MANIFEST_PATH`, A2 script 경로 `REMOTE_ASSETS_SCRIPT`(script 위치 기준) 추가 |
| 45~46행 | `REMOTE_PUBLIC_PENDING` 상수 삭제 |
| 64행 | `STEP_EXIT_CODE`에 `'remote-assets': 19` 추가 |
| 156~168행 | `copyDirectory`: A2 출력 디렉터리를 `Contents/Resources/remote-public`으로 재귀 복사 |
| 170~197행 | `verifyRemotePublic`: manifest 읽기·JSON parse, `files`가 문자열 배열인지 확인, 각 파일 `stat`. 읽기·형식·누락 모두 `fail('verify-contents', ...)` |
| 233~239행 | assemble·`plutil -lint` 뒤, 서명 전에 `runInherited('remote-assets', ['bun', REMOTE_ASSETS_SCRIPT, '--target-dir', targetDir])` 실행 후 복사. A2 script의 비정상 종료는 `remote-assets` 단계 실패로 끝남 |
| 263행 | `verify-contents`에서 `verifyRemotePublic()` 호출 |

A2 script의 기본 출력(`<target-dir>/remote-public`)을 그대로 쓰고, 저장소 안 경로를 `--out`으로 넘기지 않습니다. A2 script가 저장소 루트·remote-web·`web/`을 출력 대상에서 거부하기 때문입니다. 복사는 기존 `assembleBundle`이 번들을 새로 만든 뒤라 대상이 비어 있습니다.

`verify-contents`의 manifest 검사는 사양 5.4절의 "존재 확인" 범위입니다. wasm 머리·확장자·64MiB 상한 같은 자산 규칙은 A2 script가 복사 전에 이미 검증합니다.

### 3.3 실제 앱 경로

`main.rs → NativeApplication → Catalog::packaged`가 `.app` 안에서 `Contents/Resources/remote-public`을 읽는 기존 경로를 그대로 씁니다. 이번 변경으로 번들의 그 위치에 `bundle-manifest.json`과 4개 자산이 실제로 생겼고, `remote_assets` 검사가 경로 계산과 manifest 검증을 통과합니다. 앱을 GUI로 띄워 서버가 이 자산을 서빙하는 것은 A4 실기입니다.

## 4. 실행 기록

### 4.1 실패 단언 확인(상수 수정 전)

| 명령 | 결과 |
| --- | --- |
| `cargo test --manifest-path native/taide-native-app/Cargo.toml --features inspection --lib --locked --offline --target-dir <lane target> -- remote_http --test-threads=2` | exit 101, 3 passed 1 failed. `remote-http-tests.rs:297: assertion failed: script_src.contains("'wasm-unsafe-eval'")` |
| 같은 명령의 `-- remote_assets` | exit 101, 3 passed 1 failed. `remote-assets-tests.rs:289: assertion failed: script_src.contains("'wasm-unsafe-eval'")` |

### 4.2 상수 수정 후

| 명령 | 결과 |
| --- | --- |
| `-- remote_http --test-threads=2` | exit 0, 4 passed 0 failed |
| `-- remote_assets --test-threads=2` | exit 0, 4 passed 0 failed |

### 4.3 번들 실행

A2가 설치한 wasm-bindgen CLI를 네트워크 없이 재사용했습니다. `cp -R <lane target>/a2-dist/tools/wasm-bindgen-0.2.129 <lane target>/a3-bundle/tools/` 후 `wasm-bindgen --version`은 `wasm-bindgen 0.2.129`입니다. 저장소 파일은 바뀌지 않았습니다.

`bun scripts/package-native.ts --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a3-bundle` → exit 0. 출력:

```text
build-remote-web: wrote /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry/a3-bundle/remote-public
build-remote-web: wasm 13472779 bytes, assets 13632260 bytes in 4 files, limit 67108864 bytes
package-native: /Users/hyunseokbyun/development/TAIDE-lanes/rw-entry/experiments/native-shell-spike/target/native-bundle/TAIDE.app (version 0.1.0, ad-hoc signed, verified)
```

번들 `Contents/Resources/remote-public` 내용:

| 파일 | bytes |
| --- | ---: |
| `bundle-manifest.json` | 191 |
| `index.html` | 3,606 |
| `main.js` | 96 |
| `taide_remote_web.js` | 155,779 |
| `taide_remote_web_bg.wasm` | 13,472,779 |

manifest는 `{"format":"taide-rust-remote-v1","entryWasm":"taide_remote_web_bg.wasm","files":["index.html","main.js","taide_remote_web.js","taide_remote_web_bg.wasm"]}`이고 manifest 자신은 `files`에 없습니다. 서명 확인 `codesign --verify --deep --strict --verbose=2 <번들>`은 exit 0으로 `valid on disk`·`satisfies its Designated Requirement`를 출력했습니다. 첫 실행에서 release wasm 빌드가 33.01초였고, 같은 입력의 두 번째 실행은 캐시로 즉시 끝났습니다.

## 5. 공통 검사

| 검사 | 결과 |
| --- | --- |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <lane target>` | exit 0. 기존 egui-input `f32::EPSILON` deprecation 경고만 |
| `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <lane target> --no-fail-fast` | exit 0. 18개 suite 합계 53 passed, 0 failed |
| `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <lane target>` | exit 0. 기존 browser-editor dead_code 경고만 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | exit 0, 출력 없음 |
| `cargo build --quiet --manifest-path native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir <lane target>` | exit 0. 앱 lib LSP 검사 준비(기존 vendor `wry-preview` unsafe 경고만) |
| 앱 lib `-- remote_http --test-threads=2` | exit 0, 4 passed(4.2절) |
| 앱 lib `-- remote_assets --test-threads=2` | exit 0, 4 passed(4.2절) |
| 앱 lib `-- remote_ --test-threads=2 --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다` | exit 0, 85 passed 0 failed. mock 없이 첫 실행은 82 passed 3 failed(`lsp-mock.rs:11` panic)였고, mock 빌드 뒤 재실행에서 통과 |

앱 lib에서 필터 `remote_` 전체를 돌리면 `remote_files::tests::실제_파일14명령과_raw는...`이 포함되어 lane 규칙이 금지한 실제 휴지통 검사가 실행됩니다. 그래서 그 검사 하나만 `--skip`으로 제외하고 85개를 돌렸습니다. 필터 없는 앱 전체 검사와 휴지통 통합 검사(`tests/explorer-delete.rs`, `tests/lsp-workspace-worker.rs`)는 메인이 병합 때 실행해야 합니다.

## 6. 기능표·영역 문서

- 기능표 `docs/quality-assurance/2026-10-09-native-function-matrix.md`의 `remote-entry` 표 끝에 `remote-entry-3` 행을 더했습니다(판정 partial, 묶음 A3). 남은 것: A4 브라우저 실기(CSP 위반 없이 wasm 시작·splash 제거), wasm 크기 감축 결정(P22).
- `docs/handoff/native-completion/20-gates-31-33.md` 31-B6 절과 `docs/handoff/native-completion/03-architecture.md` 1.2절에 갱신(2026-12-04, rw-entry A3) 한 줄을 덧붙였습니다.
- 상단 합계 표와 데스크톱 행은 건드리지 않았습니다.

## 7. 원본과 다르게 둔 점, 실기 미확인

- CSP는 script-src에만 `'wasm-unsafe-eval'`을 더했습니다. style-src의 `'unsafe-inline'`은 원본 그대로이고, script 인라인 허용은 더하지 않았습니다.
- `remote-assets` 단계는 A2 script를 별도 프로세스(`bun`)로 실행합니다. 사양 5.4절이 허용한 "또는 같은 함수" 대신 script 재사용을 택해 자산 생성 규칙을 한 곳에 두었습니다. CI에는 wasm-bindgen CLI를 `<target-dir>/tools/wasm-bindgen-0.2.129`에 두는 단계가 필요합니다.
- 번들 경로는 기존 동작대로 `experiments/native-shell-spike/target/native-bundle/TAIDE.app`입니다. `--target-dir`은 cargo 산출물과 A2 자산에만 쓰입니다.
- 실기 미확인: 브라우저에서 `'wasm-unsafe-eval'` 아래 wasm 컴파일, CSP 콘솔 위반, splash 제거, WebGL2/WebGPU, 첫 로드 시간. 사양 7.4절 1·2·3·8번과 A4 체크시트 대상입니다.
- `verify-contents`의 manifest 누락 실패 경로는 실행하지 않았습니다. 성공 실행에서 manifest 읽기·형식 확인·4개 파일 `stat`이 모두 지나갔고, 누락 시 exit 17 코드 경로는 코드 검토로만 확인했습니다.
- 이 환경에는 worktree `node_modules`가 없어 Prettier 검사를 실행하지 못했습니다. `package-native.ts`는 기존과 같은 4칸·작은따옴표·세미콜론 없음 형식을 따랐고, 메인 병합 게이트의 `format:check`에서 확인해야 합니다.

## 8. 테스트 부채·남은 위험

- `package-native.ts`의 remote-assets·manifest 검사는 자동 단위 검사가 없습니다. 이번 성공 실행이 검증 근거이고, script를 고치면 4.3절 실행을 다시 해야 합니다.
- `remote-assets` 단계 실패(exit 19)는 실행하지 않았습니다. 실패 조건을 만들려면 A3 target dir의 CLI를 치우거나 A2 script를 실패시켜야 해서, 성공 경로와 종료 코드 정의만 확인했습니다.
- 앱 lib `remote_` 필터는 금지된 실제 휴지통 검사 하나를 `--skip`으로 제외하고 85 passed였습니다. 필터 없는 앱 전체 검사와 휴지통 통합 검사는 메인 병합 게이트 대상입니다.
- 서버가 번들 자산을 실제로 서빙하는 경로는 A4 실기 전까지 미확인입니다. 자산 규칙·manifest 형식·경로 계산은 A2 script와 `remote_assets` 검사로 맞춰져 있습니다.
- wasm 13,472,779 bytes는 64MiB 상한 안이지만 첫 로드 시간은 미측정입니다. 감축은 P22(릴리스 프로필·wasm-opt) 결정과 A4 실기 결과를 함께 봐야 합니다.
