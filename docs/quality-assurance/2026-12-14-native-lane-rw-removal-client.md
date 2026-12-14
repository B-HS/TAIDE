# rw-removal lane 1/3 (client): 브라우저 클라이언트 crate·빌드·게이트·CI·글꼴 경로

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/rw-removal` (브랜치 `lane/rw-removal`), cargo target `TAIDE-lanes/targets/rw-removal`
- 대상 ID: `removal-client-crate`, `removal-build-gate-ci`, `removal-fonts`
- 근거: `docs/acknowledge/2026-12-14-native-remote-removal.md` 3절(지우는 것 1·4·5번, 지우지 않는 것). 원격 접속 기능은 사용자 결정으로 "원본 재현" 기준의 예외입니다. 이 세 ID는 기능표 행이 아니므로 기능표는 고치지 않았습니다(4절).

## 1. 시작 상태

- `git status`: 미커밋 변경 없음. 미추적 `native/taide-native-app/tests/fixtures/fonts/`(메인이 복사한 `NotoSansKR-Variable.ttf` 10,414,588 bytes, `NotoSansJP-Variable.ttf` 9,589,900 bytes, `OFL-NotoSansKR.txt`, `OFL-NotoSansJP.txt`)만 있음. 두 ttf 크기는 `native/taide-remote-web/web/fonts/`의 같은 이름 파일과 같습니다.
- 완료 조건 rg(`taide-remote-web|remote-public|build-remote-web|wasm-bindgen`, docs·crate 자신·vendor·Cargo.lock·THIRD_PARTY_LICENSES 제외)의 시작 결과(파일별 줄 수): `scripts/package-native.ts` 2, `scripts/build-remote-web.ts` 13, `tools/m8-remote-rust-file-probe.ts` 3, `tools/m8-remote-rust-shell-probe.ts` 1, `tools/m8-remote-rust-browser-probe.ts` 1, `tools/m8-remote-rust-presentation-probe.ts` 1, 앱 `system_fonts.rs` 2, `ui-fonts.rs` 2, `remote-assets.rs` 1, `remote-assets-tests.rs` 2, `application-startup-tests.rs` 2, `application-json-tests.rs` 1. 숨김 파일 포함 rg(`--hidden`)로 `.github/workflows/release.yml` 241·244행이 더 나옵니다.
- 살아 있는 docs/utils script: `2026-11-03-native-merge-gate.sh` 52~57행(원격 3단계), `2026-12-04-native-lane-acceptance.sh` 32~42행(remote-web 변경 절), `2026-12-03-native-cargo-audit.sh` 13행(lockfile 목록).
- `package.json`의 `scripts`에는 원격 항목이 없습니다(`rg -n "remote|wasm|m8-" package.json` 0건).

## 2. 구현

### 2.1 removal-client-crate

`native/taide-remote-web`을 가리키는 살아 있는 참조를 모두 없앴습니다. Cargo.toml·`#[path]`·`include_*!`에서 이 crate를 가리키는 곳은 원래 없었습니다(rg 0건). 다른 crate의 Cargo.toml·Cargo.lock은 바꾸지 않았습니다(이 묶음은 Cargo 변경 없음).

| 참조 | 처리 |
| --- | --- |
| 앱 `system_fonts.rs`·`ui-fonts.rs` 검사의 `../taide-remote-web/web/fonts/*.ttf` | 2.3절 |
| 게이트·기계 확인·cargo-audit script | 2.2절 |
| `ci.yml`·`release.yml` | 2.2절 |
| `scripts/package-native.ts`의 `build-remote-web.ts` 실행 | 2.2절 |
| `tools/m8-remote-rust-{browser,file,shell,presentation}-probe.ts` | 네 파일 모두 `native/taide-remote-web/tests/browser-probe/*.html`과 browser-probe wasm(`probe.js`·`probe_bg.wasm`, `/private/tmp/taide-m8-wasm-tools.*` fixture)만 띄우는 native 원격 전용 probe입니다(원본 TS·Tauri 원격 대상 아님). 다른 곳의 참조 없음(`rg "m8-remote-rust"` 0건, tsconfig include에도 없음). 메인이 지울 파일로 올림 |
| `scripts/build-remote-web.ts` | remote-web wasm·`remote-public` 자산 생성 script. `package-native.ts`가 유일한 호출처였고 그 호출을 지움. 메인이 지울 파일로 올림 |

### 2.2 removal-build-gate-ci

| 파일 | 바꾼 것 |
| --- | --- |
| `docs/utils/2026-11-03-native-merge-gate.sh` | `remote-web`(wasm `--features web-entry` check), `remote-web-host`(`--features inspection` test), `remote-web-probe`(browser-probe wasm check) 세 단계 6줄 삭제. 단계 24개 → 21개(빌드·테스트 9: lsp-mock·app·app-inspection·ui·editor·syntax·terminal·retained·shared, clippy 7, fmt 5). script 안에 단계 수·요약 표기는 없어 고칠 곳이 없습니다 |
| `docs/utils/2026-12-04-native-lane-acceptance.sh` | "native/taide-remote-web 변경" 절 11줄 삭제(뒤 빈 줄 포함 12줄). `LANE` 변수는 다른 절(lane worktree 경로 검사)이 계속 씀 |
| `docs/utils/2026-12-03-native-cargo-audit.sh` | `LOCK_DIRECTORIES`에서 `native/taide-remote-web` 1줄 삭제(8개 → 7개) |
| `.github/workflows/ci.yml` | `native` job `dtolnay/rust-toolchain`의 `targets: wasm32-unknown-unknown` 1줄 삭제(`components: rustfmt, clippy`는 유지) |
| `.github/workflows/release.yml` | `native` job: `dtolnay/rust-toolchain`의 `with: targets: wasm32-unknown-unknown` 2줄 삭제(다른 job의 `rust-toolchain@stable`과 같은 모양), step 이름 `Fetch native and remote dependencies` → `Fetch native dependencies`, `cargo fetch --manifest-path native/taide-remote-web/Cargo.toml --locked` 1줄 삭제, `Install wasm-bindgen CLI` step(2줄) 삭제 |
| `scripts/package-native.ts` | 상수 `REMOTE_PUBLIC_DIRECTORY`·`REMOTE_PUBLIC_PATH`·`BUNDLE_MANIFEST_NAME`·`BUNDLE_MANIFEST_PATH`·`REMOTE_ASSETS_SCRIPT`, 단계 `'remote-assets': 19`, 이 단계에서만 쓰던 `copyDirectory`·`verifyRemotePublic`, `main`의 자산 생성·복사와 `verifyRemotePublic()` 호출 삭제. 남은 import(`copyFile`·`mkdir`·`readdir`·`readFile`·`rm`·`stat`·`writeFile`·`chmod`)는 모두 다른 곳에서 쓰입니다 |

`package-native.ts`는 원격 자산 단계를 더한 `ea908185`(rw-entry A3) 이전 모양으로 돌아갔습니다. 다만 그 이전에 있던 `REMOTE_PUBLIC_PENDING` 경고(`console.warn`, "remote-public is not bundled")는 원격 자산이 더는 대상이 아니므로 되살리지 않았습니다.

`package-native.ts`를 단언하는 검사는 저장소에 없습니다(`rg -l "package-native|packageNative" -g "*.test.*" -g "*.spec.*"` 0건). 그래서 `bun test`는 실행할 대상이 없고, typecheck(`bun run typecheck`)는 worktree에 node_modules가 없어 실행하지 않았습니다(메인이 병합 뒤 실행).

### 2.3 removal-fonts

데스크톱 글꼴 검사의 fixture 경로를 `concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fonts/<이름>.ttf")`로 바꿨습니다. 제품 코드(글꼴 적재)는 건드리지 않았습니다(fix-desktop-3 lane 영역).

| 파일 | 상수 | 이전 | 이후 |
| --- | --- | --- | --- |
| `native/taide-native-app/src/system_fonts.rs` 검사 `system_fonts는_os가_고른_대체_face를_…` | `JAPANESE_FIXTURE`, `KOREAN_FIXTURE` | `/../taide-remote-web/web/fonts/NotoSans{JP,KR}-Variable.ttf` | `/tests/fixtures/fonts/NotoSans{JP,KR}-Variable.ttf` |
| `native/taide-native-app/src/ui-fonts.rs` `mod tests` | `CJK_FIXTURE`, `JAPANESE_FIXTURE` | `/../taide-remote-web/web/fonts/NotoSans{KR,JP}-Variable.ttf` | `/tests/fixtures/fonts/NotoSans{KR,JP}-Variable.ttf` |

두 검사는 `Database::load_font_source(Source::File(..))[0]`로 파일을 읽으므로 경로가 틀리면 index 0에서 panic합니다. 바꾼 경로로 통과했으므로 새 위치의 파일을 읽고 있습니다. 옛 경로의 파일은 아직 지워지지 않아 "지운 뒤 실패"를 이 worktree에서 재현할 수는 없습니다(작업자는 파일을 지울 수 없음). 메인이 `git rm` 뒤 게이트에서 같은 검사를 실행하면 확인됩니다.

## 3. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/rw-removal -- --list` (시작) | exit 0, 1429개(`: test` 줄 수, `--quiet`라 요약 줄이 출력되지 않아 `rg -c ": test$"`로 셈) |
| `cargo test --quiet … taide-native-ui/Cargo.toml --features native-host,inspection --lib … -- --list` (시작) | exit 0, 504개 |
| `cargo test --quiet … taide-native-app/Cargo.toml --lib … -- --test-threads=2 fonts::tests::` | exit 0, 22 passed, 1407 filtered out. 이 가운데 `system_fonts::tests::` 3개와 `ui_fonts::tests::` 8개가 fixture를 읽는 두 모듈 |
| `cargo check --quiet … taide-native-app/Cargo.toml --all-targets --locked --offline …` | exit 0, 앱 경고 0(출력 경고는 모두 `native/vendor`의 기존 경고) |
| `cargo check --quiet … taide-native-ui/Cargo.toml --all-targets --features native-host,inspection --locked --offline …` | exit 0, vendor 기존 경고 1건만 |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | exit 0 |
| `bash -n …/docs/utils/2026-11-03-native-merge-gate.sh` | exit 0 |
| `bash -n …/docs/utils/2026-12-04-native-lane-acceptance.sh` | exit 0 |
| `bash -n …/docs/utils/2026-12-03-native-cargo-audit.sh` | exit 0 |
| 앱 lib 전체(예외 1) | 5절 |

실행하지 않은 것: `ci.yml`·`release.yml`(workflow 실행 확인 없음, 바꾼 줄은 2.2절 표), `bun scripts/package-native.ts`(release 빌드·codesign, 이 lane 범위 밖), TS typecheck(node_modules 없음), UI·taide-model을 바꾸지 않아 remote-web wasm check는 대상이 아님.

## 4. 기능표·영역 문서

- 기능표 `2026-10-09-native-function-matrix.md`: 이번 ID는 기능표 행이 아니어서 고치지 않았습니다. 46행 `browser-frozen`(remote-web 링크)과 원격 30행은 이 lane의 문서 묶음 대상으로 남깁니다.
- 영역 문서에 "갱신(2026-12-14, rw-removal client)" 줄을 더했습니다: `03-architecture.md` 1.1절 끝(remote-web 행 삭제 예정)·1.2절 끝(remote-web 제약 해제, 게이트 24 → 21), `20-gates-31-33.md` 31-A5(ci.yml wasm target)·31-B2(게이트 3단계 삭제)·31-B5(cargo-audit lockfile 7개)·31-B6(package-native·release.yml 원격 자산 단계 삭제).

## 5. 앱 lib 전체 검사와 개수 대조

- LSP mock: `cargo build --quiet … --example native-lsp-mock --locked --offline --target-dir …/targets/rw-removal` exit 0.
- 앱 lib 전체(lane 예외 1): `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/rw-removal --no-fail-fast -- --test-threads=4 --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_… --skip 실제_workspace_delete는_…` → exit 0, `test result: ok. 1428 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 106.64s`. 흔들림 일곱 검사를 포함해 실패 없음(단독 재실행 불필요).

| crate | 시작 | 지운 검사 | 더한 검사 | 끝 | 일치 |
| --- | --- | --- | --- | --- | --- |
| 앱 lib | 1429 | 0 | 0 | 1429(1428 passed + 휴지통 `--skip` 1) | 예 |
| UI lib(`--features native-host,inspection`) | 504 | 0 | 0 | 504(UI crate는 이 묶음에서 바꾸지 않음) | 예 |

이 묶음은 검사를 지우거나 기대값을 바꾸지 않았습니다. 바꾼 것은 글꼴 검사 두 모듈의 fixture 경로 상수 4개뿐입니다. remote-web crate 자신의 host 검사(`--features inspection`)와 browser-probe는 crate와 함께 없어지므로 개수 대조 대상이 아닙니다.

## 6. 메인이 지울 파일

저장소 상대 경로입니다. 지운 뒤에도 2.1~2.3절의 변경으로 빌드·검사·script·workflow가 이 경로를 쓰지 않습니다. 끝 상태의 완료 조건 rg는 이 경로 안의 줄(`scripts/build-remote-web.ts` 13줄, probe 4개 6줄)과 7절 첫 두 행의 앱 원격 서버 줄(6줄)만 남기며, 앞의 것은 파일과 함께 없어집니다. 숨김 파일 포함 rg(`.github`)와 살아 있는 docs/utils script 3개의 rg(`taide-remote-web|remote-public|build-remote-web|wasm-bindgen|wasm32|remote-web`)는 0건입니다.

- `native/taide-remote-web`
- `scripts/build-remote-web.ts`
- `tools/m8-remote-rust-browser-probe.ts`
- `tools/m8-remote-rust-file-probe.ts`
- `tools/m8-remote-rust-presentation-probe.ts`
- `tools/m8-remote-rust-shell-probe.ts`

함께 추적에 넣을 파일: 메인이 복사해 둔 미추적 `native/taide-native-app/tests/fixtures/fonts/`(ttf 2개와 `OFL-*.txt` 2개). 2.3절의 검사가 이 파일을 읽으므로 병합 커밋에 들어가야 합니다.

## 7. 남긴 것

| 대상 | 이유 |
| --- | --- |
| 앱 `src/remote-assets.rs` 15행 `BUNDLE_DIRECTORY = "remote-public"`, `src/remote-assets-tests.rs` 58·65행 | 앱 원격 서버의 자산 Catalog와 그 검사. lane 지시 '지우는 것' 2번으로 다음 묶음(server)에서 지움. `Catalog::packaged`는 시작 때 경로만 검증하고 디렉터리 존재를 요구하지 않으므로(`remote-assets.rs` 71~99행) 번들에 `remote-public`이 없어도 데스크톱 시작은 그대로입니다 |
| 앱 `src/application-startup-tests.rs` 1706·2087행, `src/application-json-tests.rs` 823행의 `bin/remote-public` fixture | 실제 App 검사가 원격 서버 자산 Catalog용 임시 디렉터리를 만드는 줄. 원격 서버 배선과 함께 다음 묶음에서 그 줄만 고침(fix-desktop-flaky 경계 파일) |
| UI·editor crate의 `cfg(target_arch = "wasm32")` 분기(`taide-native-ui/src/font-preview.rs` 24·26·113·118행, `settings-view.rs` 300·305행, `taide-native-editor/src/find.rs` 178·259·341·589행, `find-replacement.rs` 235행) | lane 지시 '지우는 것' 6번(공용 코드)으로 다음 묶음 대상. 이 묶음은 crate 참조와 빌드 단계만 다룸 |
| `crates/taide-model/Cargo.toml` 16행 wasm32 target 절 | 공용 crate는 지우지 않음(lane 지시 '지우지 않는 것') |
| native 각 crate `Cargo.lock`의 `wasm-bindgen` | lockfile은 모든 target의 의존을 담으며 vendor fork·외부 crate의 wasm32 의존에서 옵니다. 완료 조건 rg에서도 제외. 이 묶음은 Cargo.toml을 바꾸지 않아 lock도 그대로 |
| `THIRD_PARTY_LICENSES.md` 508~535행(remote-web의 codicon·Noto 글꼴 고지) | 완료 조건 rg에서 제외된 파일. 고지 정리는 이 lane의 문서 묶음(또는 entry-security-5 egui 기본 글꼴 고지)에서 다룸 |
| `release.yml` native job의 `oven-sh/setup-bun`·`bun install --frozen-lockfile` | `bun scripts/package-native.ts` 실행에 bun이 필요. install이 원격 전용이라는 근거가 없어 남김(지나치게 지우지 않음) |
| `ci.yml` native job의 bun 설치 | UI snippet 검사가 node_modules의 원본을 읽음(같은 파일 93행 주석) |
| docs/utils의 날짜별 script(`2026-12-03-native-lockfile-direct-deps.mjs` 13행, `2026-12-13-native-fix-lane-plan.ts` 20~28행, `2026-12-04-native-remote-web-lanes.ts`, `2026-12-03-remote-web-command-areas.mjs`, lane workflow `.js` 3개) | 과거 기록이라 지우지도 고치지도 않음(lane 지시) |
| `docs/utils/2026-11-30-native-matrix-count.ts --remote` | 기능표 원격 행 집계. 기능표 원격 행 정리(문서 묶음)와 함께 다룸 |
| `docs/handoff/native-completion/04-rules-and-conventions.md` 3절("동결 remote-web 규칙") | 이번 묶음의 영역 문서가 아님. 현재 상태를 말하는 문서 정리(문서 묶음)에서 다룸 |

## 8. 범위 밖 변경

없음. 바꾼 파일은 2절 표와 영역 문서 2개, 이 QA 문서뿐입니다.
