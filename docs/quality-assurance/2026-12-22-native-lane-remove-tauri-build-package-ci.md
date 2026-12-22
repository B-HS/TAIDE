# remove-tauri-build 1/2 (package-ci): 포장 script 를 bash 로, CI·release 에서 bun·Tauri 제거

- 날짜: 2026-12-22
- worktree: `/Users/woka/personal-repo/TAIDE-lanes/remove-tauri-build` (브랜치 `lane/remove-tauri-build`, 기준 `4e1b6c59`), cargo target `/Users/woka/personal-repo/TAIDE-lanes/targets/remove-tauri-build`
- 근거: `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`(TS·Tauri 코드 제거), `docs/handoff/native-completion/20-gates-31-33.md` 31-A5·31-B6·33-1~33-4, lane 지시의 메인 채택 결정 1~5
- Rust 코드, `Cargo.toml`, `Cargo.lock`, 제품 동작은 바꾸지 않았습니다. 그래서 cargo check·fmt·test 는 실행하지 않았고, release 빌드는 포장 script 안에서 실행했습니다.

## 1. 결과 요약

| ID | 결과 | 남은 것 |
| --- | --- | --- |
| rb-package-script | `scripts/package-native.sh` 로 옮김. 같은 target 에서 옛 script 와 바이트까지 같은 번들을 만듦 | 옛 `scripts/package-native.ts` 삭제(메인) |
| rb-ci | `ci.yml` 의 `frontend` job 과 native job 의 bun 단계 제거 | GitHub 에서 실제 실행 |
| rb-release | `release.yml` 의 `test-frontend`·`build` 제거, 태그 가드 3개를 native job 앞쪽으로 이동 | GitHub 에서 실제 실행, 태그 전 버전 올리기(4.3절) |
| rb-cache-warm | `cache-warm.yml` 의 `warm-release` 제거, `warm-tests` 를 저장소 루트에서 실행 | GitHub 에서 실제 실행 |

## 2. rb-package-script

### 2.1 옮긴 단계

단계 이름, 종료 코드, 인자, 출력 위치는 `package-native.ts` 와 같습니다. 사용법 문구의 명령 이름만 `bash scripts/package-native.sh` 로 바뀌었습니다.

| 단계(종료 코드) | bash 구현 |
| --- | --- |
| arguments(2) | 인자 없음 또는 `--target-dir <절대 경로>` 만 받음 |
| preflight(10) | `uname -s` 가 `Darwin`, `native/taide-native-app/Cargo.toml` 의 `[package]` version 을 awk 로 읽음 |
| build-app(11), build-cli(12) | 옛 script 와 같은 `cargo build --release … --locked --offline --target-dir` 명령 |
| assemble(13) | 번들을 다시 만들고 실행 파일 2개(755), 아이콘, Info.plist 를 넣은 뒤 `plutil -lint` |
| sign(14) | `taide-cli` 다음 앱 순서로 `codesign --options runtime`, 앱에는 entitlements. `APPLE_SIGNING_IDENTITY` 가 비었거나 없으면 ad-hoc(`-`) |
| verify-signature(15) | `--verify --deep --strict`, 앱과 CLI 의 `flags=0x…(…runtime…)`, 앱 entitlements 의 `com.apple.security.cs.allow-jit` |
| verify-linkage(16) | `Contents/MacOS` 의 실행 파일마다(숨김 파일 포함) `otool -L` 에 `/opt/homebrew`·`/usr/local` 없음 |
| verify-contents(17) | `Contents/MacOS` 가 정확히 `TAIDE`·`taide-cli`, `Contents/Resources/icon.icns` 있음 |
| smoke-run(18) | `--html-preview-helper` 왕복과 인자 없는 `taide-cli`(종료 코드 1, stderr 에 `usage: taide`) |

- helper 요청과 응답은 `mktemp -d` 폴더의 파일로 다루고, 끝날 때 trap 이 지웁니다. 응답 검사는 기대하는 앞부분(`THT1`, 실제 본문 길이의 little-endian 4바이트, `<!doctype html>`)을 만들어 응답의 같은 길이와 `cmp` 로 비교합니다. 한 번의 비교로 머리 4바이트, 길이, 본문 앞부분을 모두 확인하고, 응답이 그보다 짧아도 실패합니다.
- hardened runtime 정규식은 JS 의 `\b` 를 POSIX ERE 로 풀어 썼습니다. `runtimeish`, `xruntime`, 괄호 밖의 `runtime` 은 옛 script 와 같이 거절합니다(2.3절).

### 2.2 실제 번들 비교

같은 target 으로 옛 script(`bun …/scripts/package-native.ts`, 빈 캐시에서 앱 빌드 9분 27초)를 먼저 실행해 결과를 기록하고, 새 script(`bash …/scripts/package-native.sh`)를 실행해 비교했습니다. 둘 다 종료 코드 0 이고 마지막 줄은 `package-native: …/native-bundle/TAIDE.app (version 0.1.0, signed with -, verified)` 입니다.

| 확인한 것 | 결과 |
| --- | --- |
| 파일 목록·권한·크기(`find … -exec stat`) | 같음. `Info.plist` 1,036, `MacOS/TAIDE` 64,413,120(755), `MacOS/taide-cli` 391,984(755), `Resources/icon.icns` 235,277, `_CodeSignature/CodeResources` 2,659 bytes |
| 파일 5개의 `shasum -a 256` | 모두 같음(예: `TAIDE` `885be936…`, `Info.plist` `aea517d3…`) |
| `plutil -p Info.plist` | 같음. 키 14개, `net.gumyo.taide`, 버전 `0.1.0`, `LSMinimumSystemVersion` `11.0` |
| `codesign --display --verbose=4` 앱 | 같음. `flags=0x10002(adhoc,runtime)`, CDHash `96104c24…` |
| `codesign --display --verbose=4` CLI | 같음. `flags=0x10002(adhoc,runtime)`, CDHash `674715cb…` |
| `codesign --display --entitlements - --xml` | 같음. 앱은 `com.apple.security.cs.allow-jit` 하나, CLI 는 없음 |
| `codesign --verify --deep --strict`, `otool -L`, `xattr -lr` | 같음 |

### 2.3 실패 경로

옛 script 와 새 script 를 가짜 도구 위에서 하나씩 실행해 종료 코드, 출력, 도구 호출 목록, helper 요청 바이트를 비교했습니다. 세션 임시 폴더에 저장소 모양의 폴더와 두 script 의 바이트 동일 사본을 두고, `PATH` 앞에 `cargo`·`codesign`·`otool`·`plutil` 대역을 놓았습니다. 대역과 사본은 저장소에 넣지 않았고, 임시 폴더의 옛 script 사본을 bun 으로 실행한 것은 lane 규칙의 명령 모양(worktree 아래 `.mjs`)과 다릅니다.

| 종료 코드 | 경우 |
| --- | --- |
| 0 (7) | 정상, `runtime` 이 flag 목록의 처음이거나 하나뿐, 256바이트를 넘는 helper 응답, 인자 없음, 서명 identity 지정, 빈 identity |
| 2 (6) | 상대 경로, 모르는 flag, 값 없음, 빈 값, 남는 인자, 값만 |
| 11, 12 (2) | 앱 빌드 실패, CLI 빌드 실패 |
| 13 (3) | 앱 산출물 없음, CLI 산출물 없음, `plutil -lint` 실패 |
| 14 (2) | CLI 서명 실패, 앱 서명 실패 |
| 15 (9) | 서명 확인 실패, `--display` 실패, 앱·CLI 의 runtime flag 없음, 비슷한 이름 2가지, 괄호 밖의 runtime, entitlement 없음, entitlement 조회 실패 |
| 16 (5) | `otool` 실패, `/opt/homebrew`, `/usr/local`, 둘 다, 숨김 실행 파일의 링크 |
| 17 (4) | 남는 일반 파일, 남는 실행 파일, CLI 없음, 아이콘 없음 |
| 18 (14) | helper 종료 코드, 머리, 길이, big-endian 길이, 짧은 응답, 빈 응답, 머리만, 본문 앞부분 2가지, 머리에 NUL, CLI 종료 코드 0·2, 사용법 문구 없음, 사용법을 stdout 에만 출력 |

- 52가지 모두 두 script 의 종료 코드가 같습니다. 48가지는 출력, 도구 호출 목록(순서는 정렬해 비교), helper 요청 바이트까지 같습니다.
- 다른 4가지는 문구나 순서만 다릅니다. 산출물이 없을 때의 오류 문구가 `ENOENT … copyfile` 에서 `cp: … No such file or directory` 로 바뀌었고(2가지), 실행 파일을 폴더 순서 대신 이름 순서로 검사해 `otool` 실패와 두 파일 모두 비시스템 링크인 경우에 먼저 나오는 파일이 다릅니다(2가지).
- preflight(10): manifest 없음, `[package]` version 없음, `version.workspace = true`, `[package]` 없음, 빈 version 의 5가지에서 두 script 가 모두 10 입니다. macOS 가 아닌 경우는 가짜 `uname` 으로 새 script 만 확인했습니다(10).
- 실제 저장소에서도 확인했습니다: `--target-dir relative/target` 2, `--output /x` 2, `--target-dir /dev/null/x` 11(실제 cargo 의 폴더 생성 실패).
- `/bin/bash -n` 통과. 이 기기의 bash 는 `/bin/bash` 3.2.57 하나라 모든 실행이 3.2 입니다. bash 5 에서는 실행하지 않았습니다. shellcheck 는 없습니다.

## 3. rb-ci, rb-cache-warm

- `ci.yml`: `frontend` job, native job 의 `setup-bun`·`bun install` 과 그 주석을 지웠습니다. `changes` job 의 판정 명령, rust·native job 의 단계와 순서, 복원 뒤 touch, 묶음 4개(`app`·`app-extra`·`ui`·`crates`)는 그대로입니다. "frontend 는 문서 형식을 보므로 항상 돈다"는 주석을 지웠고, rust job 이 macOS 에서 도는 이유의 주석에서 Tauri 를 빼고 공용 crate 가 쓰는 macOS API(Keychain, 휴지통)로 바꿨습니다.
- 문서만 바꾼 push 에서는 `changes` 만 돌고 rust·native 는 건너뜁니다. 판정식은 바꾸지 않았습니다. 달라진 점은 그 push 에서 함께 돌던 문서 형식 검사(`prettier --check .`)가 없어진 것입니다.
- `cache-warm.yml`: `warm-release` job, `src-tauri/**` 경로 조건, `working-directory: src-tauri` 를 지웠습니다. `tests` 캐시를 main 에서 데우는 나머지는 2026-08-29 결정대로 남습니다.

## 4. rb-release

### 4.1 바뀐 것

- 지운 것: `test-frontend` job, `build` job(Tauri 빌드, dmg, `SHA256SUMS.txt`, `taide-dmg` artifact, 인증서 값을 `GITHUB_ENV` 에 쓰던 단계), native job 의 bun 단계, release job 의 `taide-dmg` 내려받기, `test-rust` 의 `working-directory: src-tauri`.
- 옮긴 것: 숫자 4 금지, 태그와 앱 버전 일치, release 노트 존재 가드를 native job 의 checkout 바로 뒤(빌드 앞)로 옮겼습니다. 숫자 4 가드와 노트 가드의 명령은 그대로입니다. 버전 가드는 `native/taide-native-app/Cargo.toml` 의 `[package]` version 을 봅니다. 포장 script 가 Info.plist 에 쓰는 값과 같은 awk 식이라 태그와 번들 버전이 어긋나지 않습니다.
- 그대로인 것: 태그 release 의 서명·공증 secret 필수 확인(첫 단계), Developer ID 서명, 키체인 제거, zip·공증 단계, `TAIDE-native.zip`·`SHA256SUMS-native.txt`, draft release. `secrets.*` 는 세 단계의 `env` 에만 있고 `GITHUB_ENV` 쓰기는 0건입니다(`rg -n "secrets\.|GITHUB_ENV"`).

### 4.2 job 대조

`bun docs/utils/2026-12-22-workflow-job-table.mjs` 로 세 파일을 YAML 로 읽어 만든 표입니다. 이 script 는 `needs` 가 가리키는 job 이 있는지, 내려받는 artifact 를 `needs` 의 job 이 올리는지 확인하고 어긋나면 종료 코드 1 로 끝납니다. 결과는 종료 코드 0 입니다.

| workflow | job | needs | if | upload | download | steps |
| --- | --- | --- | --- | --- | --- | --- |
| ci.yml | changes |  |  |  |  | filter |
| ci.yml | rust | changes | needs.changes.outputs.code == 'true' |  |  | actions/checkout@v4 → dtolnay/rust-toolchain@stable → Swatinem/rust-cache@v2 → Mark local sources newer than restored artifacts → Rust format check → Clippy → Rust tests |
| ci.yml | native | changes | needs.changes.outputs.code == 'true' | native-gate-logs-${{ matrix.group }} |  | actions/checkout@v4 → dtolnay/rust-toolchain@stable → Swatinem/rust-cache@v2 → Mark local sources newer than restored artifacts → Native merge gate → Upload gate logs |
| release.yml | test-rust |  |  |  |  | actions/checkout@v4 → dtolnay/rust-toolchain@stable → Swatinem/rust-cache@v2 → Rust tests |
| release.yml | native |  |  | taide-native |  | Require Developer ID signing and notarization on tag releases → actions/checkout@v4 → Verify tag contains no digit 4 → Verify tag matches app version → Verify release notes exist → dtolnay/rust-toolchain@stable → Swatinem/rust-cache@v2 → Fetch native dependencies → Package native app → Sign native app with Developer ID → Remove signing keychain → Zip and notarize native app → actions/upload-artifact@v4 |
| release.yml | release | native, test-rust | startsWith(github.ref, 'refs/tags/') |  | taide-native | actions/checkout@v4 → actions/download-artifact@v4 → Verify release notes exist → softprops/action-gh-release@v2 |
| cache-warm.yml | warm-tests |  |  |  |  | actions/checkout@v4 → dtolnay/rust-toolchain@stable → Swatinem/rust-cache@v2 → Compile tests |

### 4.3 가드 실행

위 script 의 `--run <workflow> <job> <step>` 으로 실제 `run` 글을 꺼내 worktree 루트에서 `bash -e` 로 실행했습니다(GitHub 의 기본 shell 과 같은 방식). 앱 버전은 지금 `0.1.0` 입니다.

| `GITHUB_REF_NAME` | 숫자 4 가드 | 버전 가드 | 노트 가드 |
| --- | --- | --- | --- |
| `v0.1.0` | 0 | 0 | 1(노트 없음) |
| `v0.3.0` | 0 | 1 | 0 |
| `v0.4.0` | 1 | 1 | 1 |
| `v0.5.0` | 0 | 1 | 1 |
| `v1.0.14` | 1 | 1 | 1 |
| `v9.9.9` | 0 | 1 | 1 |

- `v` 가 없는 `0.1.0` 은 버전 가드에서 1 입니다.
- secret 확인 단계는 둘 다 `true` 일 때 0, 하나라도 `false` 면 1 입니다.
- `Package native app` 단계의 글도 그대로 실행해 종료 코드 0 과 2.2절과 같은 번들을 확인했습니다.
- 지금은 세 가드를 모두 지나는 태그가 없습니다. 출시할 때 앱 `Cargo.toml` 의 version 을 올리고, `--locked` 빌드가 통과하도록 앱 `Cargo.lock` 의 `taide-native-app` 항목도 같은 값으로 맞추고, `docs/release-notes/<태그>.md` 를 써야 합니다.

## 5. 완료 조건

- 포장 script 종료 코드 0(2.2절).
- `rg -n "bun |tauri|src-tauri|node_modules"`: `.github/workflows`, `scripts/package-native.sh`, `scripts/verify-*.sh` 0건. `scripts` 에는 삭제를 요청한 `package-native.ts`·`tauri.ts`·`build-cli-sidecar.ts`·`bench-frontend.ts` 에만 남아 있어, 지우면 0건이 됩니다.

## 6. 범위 밖으로 남긴 것

| 항목 | 이유와 처리 |
| --- | --- |
| 옛 script 4개 삭제 | 셸 삭제가 금지라 메인에 요청. `build-cli-sidecar.ts` 가 하던 CLI 빌드·복사는 `package-native.sh` 의 build-cli·assemble 단계가 맡습니다 |
| `scripts/convert-vscode-theme.ts`, `repair-theme-contrast.ts`, `repair-theme-state-distinctness.ts` | `src/shared/lib/theme-convert` 와 prettier 를 import 하므로 `src/` 가 지워지면 실행할 수 없습니다. 변환·보정 함수는 `crates/taide-theme/src/convert` 에 있지만 번들 테마 JSON 을 고치는 명령줄 도구는 없습니다. 지우는 안을 추천합니다. 지우면 `crates/taide-theme/src/service.rs` 3111·3220행의 `bun run themes:…` 안내도 고쳐야 합니다(remove-tauri-code lane 의 파일) |
| 문서의 옛 명령 | `docs/deployment.md` 는 다음 묶음(docs-notices), `docs/GUIDE.md` 269행과 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` 480행의 `bun scripts/package-native.ts` 는 메인이 고칩니다 |
| 병합 순서 | UI 검사 `tests/snippet-parser.rs`·`snippet-session.rs` 는 지금 bun 과 `node_modules` 로 Monaco 를 실행합니다. remove-tauri-code lane 의 고정 fixture(rp-snippet-oracle)보다 이 lane 이 먼저 올라가면 CI 의 `native (ui)` 가 실패합니다. 두 lane 을 함께 병합한 뒤 push 해야 합니다 |
| GitHub 실제 실행 | actionlint 가 없고 네트워크가 금지라 하지 않았습니다. 메인이 병합 뒤 workflow_dispatch 로 확인합니다. `cache-warm.yml` 은 main push 에서만 돕니다 |
| 기능표 | 판정이 바뀐 행이 없고 근거 칸의 검사 파일 경로도 바뀌지 않아 고치지 않았습니다. 원격 삭제 행(remote-entry-3)의 `package-native.ts` 언급은 삭제 전 기록이라 그대로 둡니다 |
