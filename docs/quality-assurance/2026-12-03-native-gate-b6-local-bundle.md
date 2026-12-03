# 배치 31-B6: native 번들 로컬 조립과 로컬 검증 (gate-b6 lane, 묶음 local-bundle)

> 작성일: 2026-12-03 · lane `gate-b6`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/gate-b6`, 기준 커밋 `37dd29ba`) · 절차 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B6 · 메인 채택 결정 9건(lane 지시, `docs/utils/2026-12-03-native-lanes/gate-b6.json`)
> 범위: release 빌드 → `TAIDE.app` 조립 → ad-hoc 서명 → 로컬 검증. Developer ID 서명, 공증, `release.yml` 변경, `/Applications` 설치는 범위 밖입니다(게이트 통과 뒤 메인). 기능 변화가 없으므로 기능표 행은 바꾸지 않았습니다.
> 상태: 20 문서 31-B6 절차 3(로컬 조립·검증)은 원격 자산을 뺀 채로 끝났습니다. 절차 2(원격 자산 생성)는 미완료(6절)라 31-B6 완료 기준의 "번들 안 원격 자산"은 충족되지 않았습니다.

## 1. 대상과 결과 요약

| 완료 조건 | 결과 |
| --- | --- |
| (1) 인자 없이 동작, 실패 단계를 종료 코드로 알림 | `bun scripts/package-native.ts` 한 번으로 빌드부터 검증까지 끝남. 단계마다 고유 종료 코드(2절 표) |
| (2) 번들 내용 | `Contents/MacOS/TAIDE`, `Contents/MacOS/taide-cli`, `Contents/Info.plist`, `Contents/Resources/icon.icns` 있음. 검사 fixture 실행 파일 없음. `remote-public/`은 만들 수 없어 남김(6절) |
| (3) 서명·링크 | `codesign --verify --deep --strict --verbose=2` 통과(`valid on disk`, `satisfies its Designated Requirement`), 두 실행 파일 `otool -L`에 `/opt/homebrew`·`/usr/local` 없음 |
| (4) GUI 없는 실행 확인 | 서명된 번들 실행 파일을 HTML 미리보기 helper 경로로 실제 실행해 응답 확인, `taide-cli`도 실행 확인(3.4절). 창을 띄우는 경로는 실행하지 않음 |
| (5) release 프로필의 장애 경계 | 일부. `panic = "unwind"` 고정(컴파일 검사와 abort 음성 확인, 4절). 앱 release profile로 빌드한 앱 lib 실제 App 경계 검사 16개는 직렬 실행에서 모두 통과, 2 스레드 실행에서는 1개가 경계 단언 뒤의 탐색기 삭제 단언에서 시간 의존으로 실패(9.2절). UI crate 기본 release에서는 `editor-boundary` 5개 중 2개가 dev 전용 stack 단언으로 실패(4절). 실제 release 실행 파일 안에서 panic을 일으키는 확인은 GUI가 필요해 남김 |
| (6) entitlements | hardened runtime 켬, entitlement는 `com.apple.security.cs.allow-jit` 하나(5절) |

## 2. 구현

### 2.1 변경 파일

| 파일 | 내용 |
| --- | --- |
| `scripts/package-native.ts`(새 파일) | 조립 script. `scripts/build-cli-sidecar.ts`와 같은 폴더·형식(bun, `Bun.spawnSync`, `node:fs/promises`) |
| `native/taide-native-app/Cargo.toml` | `[profile.release]` 추가: `lto = "thin"`, `codegen-units = 1`, `panic = "unwind"`, `strip = true`, `opt-level = 3` |
| `native/taide-native-app/src/main.rs` | `#[cfg(panic = "abort")] compile_error!(..)` 한 항목(4절) |
| `native/taide-native-app/resources/bundle/icon.icns`(새 파일) | `src-tauri/icons/icon.icns`의 바이트 동일 사본(`cmp` 출력 없음). 배치 33에서 `src-tauri`가 지워지기 전에 옮겨 둠 |
| `native/taide-native-app/resources/bundle/entitlements.plist`(새 파일) | `com.apple.security.cs.allow-jit` 하나 |

`Cargo.lock`(앱·루트)은 바뀌지 않았습니다(`git status`에 없음, 모든 cargo 실행이 `--locked`).

### 2.2 script 단계

| 단계 | 하는 일 | 실패 시 종료 코드 |
| --- | --- | --- |
| `arguments` | 인자 없음 또는 `--target-dir <절대 경로>`만 받음 | 2 |
| `preflight` | macOS 확인, `native/taide-native-app/Cargo.toml` `[package]` version 읽기(결정 4) | 10 |
| `build-app` | `cargo build --release --manifest-path native/taide-native-app/Cargo.toml --bin taide-native-app --locked --offline --target-dir <T>` | 11 |
| `build-cli` | `cargo build --release --manifest-path Cargo.toml -p taide-cli --locked --offline --target-dir <T>`(루트 workspace, `scripts/build-cli-sidecar.ts`와 같은 package) | 12 |
| `assemble` | `experiments/native-shell-spike/target/native-bundle/TAIDE.app`을 지우고 다시 만듦, 실행 파일 2개 복사(0755), 아이콘 복사, Info.plist 생성, `plutil -lint` | 13 |
| `sign` | `codesign --force --sign - --options runtime <taide-cli>` 뒤 `codesign --force --sign - --options runtime --entitlements <plist> <TAIDE.app>`(중첩 코드를 먼저 서명) | 14 |
| `verify-signature` | `codesign --verify --deep --strict --verbose=2 <앱>`, 두 실행 파일의 `codesign --display --verbose=2`에 `runtime` flag, 앱 entitlements에 `allow-jit` | 15 |
| `verify-linkage` | `Contents/MacOS`의 실행 권한 파일마다 `otool -L`, `/opt/homebrew`·`/usr/local` 있으면 실패(`.github/workflows/release.yml` 160~177행과 같은 기준) | 16 |
| `verify-contents` | `Contents/MacOS`가 정확히 `TAIDE`·`taide-cli`인지(fixture 제외 확인), `Contents/Resources/icon.icns` | 17 |
| `smoke-run` | 번들 실행 파일 helper 실행과 `taide-cli` 실행(3.4절) | 18 |

- cargo target 기본값은 `experiments/native-shell-spike/target`으로 `start.sh`(`TARGET_DIR`)와 같습니다. 그래서 `./start.sh --release`와 release 산출물을 나눠 씁니다. `--target-dir`는 lane·격리 빌드용 선택 인자이고 번들 출력 위치는 인자와 관계없이 결정 2의 경로입니다. 보호 번들(`TAIDE M8 Egui Spike.app` 등)과 다른 `native-bundle/` 아래라 그 이름을 건드리지 않습니다.
- `--offline`은 `start.sh`의 native 빌드와 같습니다. 빈 cargo 캐시의 CI에서 쓰려면 이 flag를 조정해야 하며 `release.yml` 변경 때 메인이 정합니다.
- `remote-public`은 만들 수 없어 단계 대신 경고 한 줄을 출력하고 계속합니다(6절).

### 2.3 결정 1~9의 반영과 근거

1. identifier·이름: Info.plist `CFBundleIdentifier` `net.gumyo.taide`, 번들 `TAIDE.app`, `CFBundleExecutable` `TAIDE`(`crates/taide-cli/src/main.rs` 16행 `MACOS_APP_BUNDLE_PATH` = `/Applications/TAIDE.app/Contents/MacOS/TAIDE`), sidecar `Contents/MacOS/taide-cli`(`crates/taide-agent/src/service.rs` 42행 `CLI_SIDECAR_BIN_NAME`, 195~200행 `resolve_cli_install_target`은 실행 파일 옆 `taide-cli`).
2. bun TS script, 출력 `experiments/native-shell-spike/target/native-bundle/TAIDE.app`(`experiments/native-shell-spike/.gitignore` 1행 `/target`으로 git 무시 확인).
3. release 프로필: 루트 `Cargo.toml` `[profile.release]`(lto thin, codegen-units 1, panic abort, strip true, opt-level 3)에서 panic만 unwind. 근거와 확인은 4절.
4. 버전: 앱 `Cargo.toml` `version = "0.1.0"`을 `CFBundleShortVersionString`·`CFBundleVersion`에 씀.
5. hardened runtime·entitlements: 5절.
6. ad-hoc 서명과 검증: 3절.
7. 원격 자산: 6절(만들지 못함, 결정 필요).
8. `native-terminal-queue-fixture`: 제품 `[[bin]]`을 바꾸지 않고 조립 script가 제외합니다. 근거: 검사가 `env!("CARGO_BIN_EXE_native-terminal-queue-fixture")`로 실행 파일을 찾습니다(`native/taide-native-app/tests/terminal-frames.rs` 282·426·533행, `tests/terminal-host.rs` 126행). Cargo는 이 변수를 같은 package의 binary target에만, 통합 검사·bench를 빌드할 때만 줍니다([Cargo 환경 변수](https://doc.rust-lang.org/cargo/reference/environment-variables.html) "`CARGO_BIN_EXE_<name>` — The absolute path to a binary target's executable"). example로 옮기면 이 변수가 없어지고, `required-features`로 숨기면 그 feature 없이 검사가 빌드되지 않아 게이트 명령을 바꿔야 합니다. 그래서 script는 `--bin taide-native-app`만 빌드하고 이름을 정한 두 실행 파일만 복사하며, `verify-contents`가 `Contents/MacOS`에 다른 파일이 없음을 확인합니다.
9. 아이콘: `native/taide-native-app/resources/bundle/icon.icns`(위 2.1). Info.plist `CFBundleIconFile` `icon.icns`.

### 2.4 Info.plist

원본 Tauri 번들러가 쓰는 키 집합을 따랐습니다. 키 목록은 `node_modules/@tauri-apps/cli-darwin-arm64/cli.darwin-arm64.node`의 문자열 표에서 확인했습니다(`CFBundleDevelopmentRegion`, `CFBundleDisplayName`, `CFBundleExecutable`, `CFBundleIdentifier`, `CFBundleInfoDictionaryVersion` `6.0`, `CFBundleName`, `CFBundlePackageType`, `CFBundleVersion`, `CSResourcesFileMapped`, `LSMinimumSystemVersion`, `NSHighResolutionCapable`, `CFBundleIconFile`, `LSRequiresCarbon`; `LSApplicationCategoryType`·`NSHumanReadableCopyright`·ATS 예외는 `tauri.conf.json`에 해당 설정이 없어 Tauri도 쓰지 않음). `CFBundleDevelopmentRegion` 값 `English`는 Tauri 번들러 기본값으로 알려진 값이며 문자열 표에서 값 자체는 따로 확인하지 못했습니다.

- 최소 macOS 버전: `LSMinimumSystemVersion` `10.13`. `src-tauri/tauri.conf.json`에 `bundle.macOS.minimumSystemVersion`이 없어 Tauri 기본값을 썼습니다(`tauri-utils-2.9.3/src/config.rs` 633·691~693행 "Defaults to `10.13`").
- 실제 실행 파일의 최소 버전: `vtool -show-build`의 `LC_BUILD_VERSION`은 `minos 11.0`(aarch64-apple-darwin 툴체인 하한)입니다. Tauri도 같은 arm64 빌드이므로 같은 관계이고, `MACOSX_DEPLOYMENT_TARGET`은 바꾸지 않았습니다(바꾸면 `start.sh --release`와 산출물을 나눠 쓰지 못하고 aarch64 하한 아래로는 내려가지 않음).

## 3. 검증

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b6`(빈 캐시에서 시작). GUI는 띄우지 않았습니다.

### 3.1 release 빌드

- `cargo build --quiet --release --manifest-path native/taide-native-app/Cargo.toml --bin taide-native-app …`: 종료 코드 0. 경고는 기존 것뿐입니다(vendored `wry-preview`·`egui-input`·`eframe`, 앱 `fetch_update` deprecated 5곳, `editor-code-actions.rs` 457행 `is_applying` 미사용). 이 묶음이 만든 경고는 없습니다.

### 3.2 script 실행

`bun /Users/hyunseokbyun/development/TAIDE-lanes/gate-b6/scripts/package-native.ts --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b6`: 종료 코드 0. 마지막 두 줄:

```
package-native: remote-public is not bundled: native/taide-remote-web has no product web entry and the wasm-bindgen CLI is not part of this repository (docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md)
package-native: /Users/hyunseokbyun/development/TAIDE-lanes/gate-b6/experiments/native-shell-spike/target/native-bundle/TAIDE.app (version 0.1.0, ad-hoc signed, verified)
```

앱은 3.1의 빌드를 재사용(`Finished … in 0.32s`), `taide-cli`는 새로 빌드(2.61초). 메인 저장소 구조에서 인자 없이 실행하는 것은 cargo target만 기본값(`experiments/native-shell-spike/target`)으로 바뀌는 같은 경로이며, 이 lane에서는 target 규칙 때문에 `--target-dir`를 줬습니다.

### 3.3 독립 확인(script 밖에서 직접 실행)

| 명령 | 결과 |
| --- | --- |
| `codesign --verify --deep --strict --verbose=2 <앱>` | `taide-cli` `--prepared`·`--validated`, 앱 `valid on disk`, `satisfies its Designated Requirement` |
| `codesign --display --verbose=2 --entitlements - --xml <앱>` | `Identifier=net.gumyo.taide`, `flags=0x10002(adhoc,runtime)`, `Info.plist entries=14`, `Sealed Resources version=2 … files=2`, entitlements `com.apple.security.cs.allow-jit` = true |
| `codesign --display --verbose=2 <앱>/Contents/MacOS/taide-cli` | `flags=0x10002(adhoc,runtime)` |
| `otool -L` 두 실행 파일 | `TAIDE`: `/System/Library/Frameworks/*` 18개와 `/usr/lib/libSystem.B.dylib`·`libiconv.2.dylib`·`libz.1.dylib`·`libobjc.A.dylib` 4개, 합계 22줄(9절에서 다시 셈). `taide-cli`: `libSystem.B.dylib`·`libiconv.2.dylib`. `/opt/homebrew`·`/usr/local` 0건 |
| `ls -laR <앱>` | `Contents/{Info.plist, MacOS/{TAIDE 65,820,400 bytes, taide-cli 391,984 bytes}, Resources/icon.icns 235,277 bytes, _CodeSignature/CodeResources}`. fixture 없음 |
| `plutil -p <앱>/Contents/Info.plist` | 2.4절의 14개 키, `CFBundleIdentifier` `net.gumyo.taide`, 버전 `0.1.0`, `LSMinimumSystemVersion` `10.13` |
| `vtool -show-build <앱>/Contents/MacOS/TAIDE` | `platform MACOS`, `minos 11.0`, `sdk 27.2` |

### 3.3.1 실패 종료 코드와 정적 검사

- `bun …/scripts/package-native.ts --target-dir relative/target`: 종료 코드 2, `package-native: arguments failed: usage: …`. 다른 단계도 같은 `fail` 경로로 2.2절의 고유 코드를 냅니다.
- `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check`: 출력 없음(통과).
- `cargo check --quiet --all-targets --manifest-path native/taide-native-app/Cargo.toml …`(dev 프로필): 종료 코드 0. 경고 28줄은 모두 기존 vendored crate·앱의 기존 경고이고 `main.rs`·이 묶음 파일의 경고·오류는 없습니다.
- 앱 lib 검사(실제 App)는 처음에는 실행하지 않았고, 리뷰 반영 때 경계 검사 16개만 release·debug로 실행했습니다(9.2절). 앱 코드의 변경은 `cfg(panic = "abort")`일 때만 생기는 항목 하나이고 dev·test·release(unwind) 빌드에서는 아무 코드도 만들지 않습니다. 필터 없는 앱 전체 검사는 메인이 병합 게이트에서 실행합니다.
- `git -C <worktree> status --short`: `Cargo.toml`·`main.rs` 수정, `resources/bundle/`·`scripts/package-native.ts` 추가뿐. 앱·루트 `Cargo.lock` 변경 없음.

### 3.4 GUI 없는 실행 확인

- 번들 실행 파일: `Contents/MacOS/TAIDE --html-preview-helper`에 helper 요청(`THP1`, 길이 2개, `taide-preview://localhost/package-smoke/index.html`, `<p>package smoke</p>`)을 stdin으로 보내 종료 코드 0, `THT1` 응답, 선언 길이와 본문 길이 일치, 본문이 `<!doctype html>`로 시작함을 확인했습니다. 경로는 실제 `main.rs`의 첫 분기(`preview_web_helper::FLAG`, `main.rs` 20~32행) → `preview_web_helper::serve`이고, 요청 형식은 기존 검사 `native/taide-native-app/tests/preview-web-helper.rs` 18~56행과 같습니다. 이 실행으로 ad-hoc + hardened runtime + entitlement 서명 상태에서 실행 파일이 시작되고 링크된 시스템 framework(JavaScriptCore·WebKit·AppKit·Metal 등)가 library validation 아래에서 load되는 것까지 확인됩니다. 데이터 경로·Keychain·창에는 닿지 않습니다(`Launch::parse` 전에 끝남).
- CLI sidecar: 인자 없이 실행해 종료 코드 1과 `usage: taide`를 확인했습니다(`crates/taide-cli/src/main.rs` 246~255행, 앱을 찾거나 실행하기 전에 끝남).
- 실행하지 않은 것: 창·GPU·WKWebView 미리보기·PTY·JavaScriptCore JIT·알림·관리자 권한 CLI 설치는 GUI 실행이 필요해 체크시트 (다)로 남겼습니다(7절).

## 4. release 프로필에서의 장애 경계 (결정 3, 완료 조건 5)

- 원인: 장애 경계는 `std::panic::catch_unwind`로 panic한 영역을 fallback으로 바꿉니다(`native/taide-native-ui/src/error-boundary.rs` 299~323행 `capture`, 151~157행 `uncaught`). `panic = "abort"`이면 panic이 곧 프로세스 종료라 잡히지 않습니다. 그래서 원본 루트 프로필의 `panic = "abort"`를 `unwind`로 바꿨습니다(Cargo 기본값도 `unwind`, [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html) "panic" 절).
- 검사로 증명할 수 없는 이유: Cargo 문서 같은 절 "Tests, benchmarks, build scripts, and proc macros ignore the `panic` setting. The `rustc` test harness currently requires `unwind` behavior." 검사는 프로필이 abort여도 unwind로 빌드되므로 프로필의 panic 전략을 확인하지 못합니다.
- 그래서 제품 bin에 컴파일 검사를 뒀습니다: `main.rs`의 `#[cfg(panic = "abort")] compile_error!(..)`. `cfg(panic)`은 rustc가 실제 `-C panic` 값으로 정하므로, 제품 실행 파일이 abort로 빌드되는 순간 빌드가 실패합니다.
    - 양성: 3.1의 release 빌드와 3.2의 script가 종료 코드 0(release 프로필의 제품 실행 파일이 unwind로 빌드됨).
    - 음성(실패 검사 먼저의 대응): `cargo check --quiet --release --manifest-path native/taide-native-app/Cargo.toml --bin taide-native-app … --config 'profile.release.panic="abort"'` → 종료 코드 101, 오류는 이 guard 하나(`src/main.rs:14:1`, "taide_native_ui::error_boundary recovers panicked regions with catch_unwind, so the native app must build with panic = \"unwind\"").
- 최적화(opt-level 3, `debug_assertions` 꺼짐)에서의 경계 동작: UI crate 경계 검사를 `--release`로 실행했습니다(검사 harness는 unwind로 고정이므로 panic 전략이 아니라 최적화·release 분기의 영향을 보는 확인입니다). 이 실행은 대리 검사입니다: `native/taide-native-ui/Cargo.toml`은 9행 `[workspace]` 루트이고 `[profile.release]`가 없어 Cargo 기본 release(`lto = false`, `codegen-units = 16`, strip 없음)로 빌드됐고, 앱의 새 `[profile.release]`는 쓰이지 않았습니다. 앱 profile로 한 확인은 9.2절입니다.
    - `cargo test --quiet --release --manifest-path native/taide-native-ui/Cargo.toml --lib … -- error_boundary --test-threads=2`: 3 통과, 실패 0.
    - `cargo test --quiet --release --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --test editor-boundary-popups … -- --test-threads=2`: 10 통과, 실패 0.
    - `… --test editor-boundary --test editor-boundary-popups …`: `editor-boundary` 5개 가운데 3 통과, 2 실패. 두 실패(`편집기_그리기_panic은_…_fallback을_보인다` 399행, `그리기_단계_중간의_실제_panic은_…` 514행)는 모두 마지막 단언 `"development builds show the stack"`에서 났고, 그 앞의 단언(panic한 pass 폐기, 입력 편집만 남음, fallback 표시 `assert_left_fallback`)은 순서대로 통과했습니다. release에서 stack을 보이지 않는 것은 원본과 같은 의도된 동작입니다(원본 `src/shared/ui/error-boundary.tsx` 75~76행 `import.meta.env.DEV && … error.stack`, native `error-boundary.rs` 300행 `cfg!(debug_assertions)`). 이 두 검사는 debug 빌드 전제로 쓰인 것이고 병합 게이트(debug)에서는 통과합니다(`2026-12-03-native-gate-b2-automated-checks.md` 1절 UI 838 통과). 검사 수정은 이 lane 범위 밖이라 하지 않았습니다.
    - 결론(9.2절 반영): release 최적화에서도 panic이 경계에서 잡혀 fallback으로 바뀌고, UI crate에서 본 release 전용 차이는 원본과 같은 stack 숨김뿐입니다. 앱 profile의 실제 App 경계 검사는 직렬 16 통과이고 병렬에서 경계 밖 단언 1건이 흔들립니다(9.2절). 실제 release 실행 파일 안에서 panic을 일으키는 확인은 GUI가 필요합니다. 사용자가 할 때는 체크시트 R절 명령에 `--release`를 더하면 됩니다(`./start.sh --release --fallback <영역>`: `start.sh`는 두 옵션을 함께 받아 release 프로필 + `inspection` feature로 빌드함, 그 실행에서 fallback에 stack이 없어야 정상). 이 lane은 GUI를 띄우지 않았습니다.
- `strip = true`는 기호만 지우고 unwind 표(`__unwind_info`·`__eh_frame`)는 남깁니다. release에서는 `cfg!(debug_assertions)`가 거짓이라 fallback의 stack 문자열을 모으는 hook이 설치되지 않는 것이 기존 설계입니다(같은 파일 300~310행).

## 5. hardened runtime과 entitlements (결정 5)

근거 문서: [Hardened Runtime](https://developer.apple.com/documentation/security/hardened-runtime), [Allow execution of JIT-compiled code](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-jit), [Apple Events](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.automation.apple-events). 내용은 각 문서의 JSON 원문(`developer.apple.com/tutorials/data/documentation/...json`)으로 읽었습니다.

- hardened runtime: 켭니다(두 실행 파일 `--options runtime`). Hardened Runtime 문서 "To upload a macOS app to be notarized, you must enable the Hardened Runtime capability." 원본 Tauri 번들러도 기본값이 켜짐입니다(`tauri-utils-2.9.3/src/config.rs` 654~656·682행 `hardened_runtime: true`, entitlements 기본 `None` 684행). ad-hoc 서명에도 같은 flag를 넣어, 사용자가 이 번들로 하는 실기가 출시 서명과 같은 런타임 제약 아래에서 이뤄지게 했습니다.
- `com.apple.security.cs.allow-jit`: 넣습니다. 앱은 시스템 `JavaScriptCore.framework`를 같은 프로세스에 링크해 TS/JS 내장 언어 서비스를 실행합니다(`native/taide-native-app/src/javascript-core.rs` 8행, `otool -L` 첫 줄). JIT 문서: MAP_JIT가 필요한 예로 "The fast-path of the JavaScriptCore framework"를 들고 "Without the Allow execution of JIT-compiled code entitlement, frameworks that rely on just-in-time (JIT) compilation may fall back to an interpreter." Hardened Runtime 문서: "Shared libraries, frameworks, and in-process plug-ins inherit the entitlements of their host executable." 원본은 같은 TS 서비스를 WKWebView의 웹 콘텐츠 프로세스(JIT 사용)에서 돌렸고, 엔진 채택 spike의 측정도 JIT가 켜진 서명 없는 실행이었습니다(`docs/research/2026-11-30-native-typescript-service-jsc-spike.md` 14·46행). JIT 관련 예외 가운데 가장 좁은 것이며(`allow-unsigned-executable-memory`, `disable-executable-page-protection`은 더 넓음) 다른 예외는 넣지 않았습니다.
- 넣지 않은 것과 근거:
    - Apple Events(`com.apple.security.automation.apple-events`): 문서 "whether the app may prompt the user for permission to send Apple events to other apps". 앱은 Apple event를 직접 보내지 않고 `/usr/bin/osascript`(Apple 서명 별도 프로세스)를 실행합니다. 스크립트는 대상 앱이 없는 Standard Additions 명령 `display notification`(`bootstrap.rs` 24~25·271~273행)과 `do shell script … with administrator privileges`(`crates/taide-agent/src/service.rs` 215~235행)뿐입니다. 원본 Tauri 앱도 같은 관리자 osascript를 hardened runtime·entitlement 없이 실행했습니다(`src-tauri/src/domain/agent/commands.rs` 129~139행). 실기 확인은 7절.
    - WKWebView 미리보기: 웹 콘텐츠는 WebKit의 별도 시스템 프로세스에서 실행되고, 원본 Tauri 앱은 화면 전체가 WKWebView인 상태로 entitlement 없이 출시됐습니다. 미리보기는 권한 요청을 모두 거절하므로(`wry` feature `native-preview-deny-permissions`, 앱 `Cargo.toml` 96행) 카메라·마이크 등 resource access entitlement가 필요 없습니다.
    - PTY: hardened runtime의 예외 목록(JIT, unsigned executable memory, DYLD 환경 변수, library validation, executable page protection, debugger)과 resource access 목록(오디오 입력, 카메라, 위치, 연락처, 캘린더, 사진, Apple Events)에 자식 프로세스 실행이 없습니다. 셸은 각자의 서명을 가진 별도 실행 파일입니다. Tauri 앱도 같은 `taide-terminal` PTY를 entitlement 없이 썼습니다.
    - library validation 끄기·DYLD 환경 변수: 번들 실행 파일은 시스템 library만 링크합니다(3.3절).
- 문서 원칙: Hardened Runtime 문서 "Make sure to use only the entitlements that are absolutely necessary", "Don't include an entitlement if the value is false."

## 6. 원격 브라우저 자산 (결정 7) — 만들지 못함

- 동결 `native/taide-remote-web`에는 제품 웹 진입점이 없습니다. `Cargo.toml`에 `crate-type`(cdylib)이 없어 `--target wasm32-unknown-unknown` 빌드가 `.wasm`이 아니라 rlib을 만들고, `#[wasm_bindgen(start)]`나 `index.html`도 없습니다(`rg "wasm_bindgen\(start\)|#\[wasm_bindgen\]|index.html" native/taide-remote-web` 결과는 검사용 `tests/browser-probe`뿐). browser-probe는 "제품 remote-public에 넣지 않은" 검사 자산입니다(`docs/quality-assurance/2026-10-04-m8-native-remote-assets.md` 5행).
- JS 접착 코드를 만드는 wasm-bindgen CLI(0.2.129, lock의 `wasm-bindgen = "=0.2.129"`와 같은 버전이어야 함)가 저장소와 툴체인에 없습니다(`which wasm-bindgen` 없음, cargo bin 목록에 없음). 예전 검사는 `/private/tmp` 임시 내려받기를 썼습니다(`docs/quality-assurance/2026-10-05-m8-rust-remote-browser-transport.md` 24행). `wasm32-unknown-unknown` std는 설치돼 있습니다.
- 그래서 지시대로 설치하지 않고 남겼습니다. 번들을 켜고 원격 접속을 켜면 `Catalog::packaged`가 `Contents/Resources/remote-public/bundle-manifest.json`을 찾지 못해 원격 서버 시작이 실패로 닫힙니다(`native/taide-native-app/src/remote-assets.rs` 71~99·252~269행, 기존 개발 빌드와 같은 동작). 체크시트 (다)-1의 `remote-public/` 항목은 이 결정 뒤에야 충족됩니다.
- 결정 필요(반환 `needsUserDecision`): (a) 제품 웹 진입점(동결 해제 또는 동결 밖 새 wrapper crate, `index.html`)을 누가 언제 만드는지, (b) wasm-bindgen CLI 0.2.129를 저장소 도구로 들이는 방식(내려받기는 네트워크·허락 항목). 둘이 정해지면 script의 `REMOTE_PUBLIC_PENDING` 경고 자리를 빌드·복사·manifest(`format: taide-rust-remote-v1`, `entryWasm`, `files`) 생성 단계로 바꿉니다.

## 7. 남은 범위

- 원격 자산(6절, 결정 필요).
- Developer ID 서명·공증·`spctl`(P24), `release.yml`의 native job, `/Applications` 설치(P25): 메인.
- 실기(체크시트 (다)에 덧붙일 조립·격리 실행 문구는 9.3절, 병합 때 메인이 반영): 서명된 번들에서 창·미리보기·PTY·알림(osascript)·관리자 권한 CLI 설치가 hardened runtime 아래에서 동작하는지, TS 내장 서비스 첫 요청 시간이 spike 측정(약 0.9초)과 비슷한지(JIT 확인). Finder로 번들을 열면 `--data-dir` 없이 실제 데이터·Keychain을 쓰므로 체크시트 (가)와 같은 조건입니다. ad-hoc 서명은 빌드마다 서명이 바뀌어 Keychain 항목 접근 때 허용 창이 다시 뜰 수 있습니다.
- 메인 저장소의 TS 검사: 새 `scripts/package-native.ts`는 `tsconfig.json` `include` 밖이라 `typecheck` 대상이 아니고, `lint`·`format:check` 대상입니다. worktree에 `node_modules`가 없어 두 검사를 실행하지 않았습니다. 파일을 쓴 뒤 편집기 hook이 prettier 형식으로 다시 썼고, ESLint 규칙(arrow function, `import type`, 미사용 변수, enum 없음)은 읽어서 맞췄습니다. 병합 게이트에서 `bun run lint`·`bun run format:check`로 확인이 필요합니다.

## 8. 원본과 다르게 둔 점(근거)

- panic 전략: 원본 루트 release 프로필의 `abort` 대신 `unwind`(4절, 결정 3).
- 실행 파일 이름: cargo bin `taide-native-app`을 번들 안에서 `TAIDE`로 복사(원본 Tauri의 `productName`·CLI 상수, 결정 1). `TERM_PROGRAM_VERSION` 등 앱 안 버전 문자열은 그대로 `CARGO_PKG_VERSION`(`terminal_environment.rs` 37행)이라 번들 버전과 같은 원천입니다.
- entitlement `allow-jit` 추가: 원본은 entitlements가 없었지만 원본의 TS 서비스는 WebKit 웹 콘텐츠 프로세스의 JIT로 돌았습니다(5절).

## 9. 수정(gate-b6 lane 리뷰 반영, 2026-12-03)

차단 항목은 없었습니다. 과대 판정 3건과 비차단 11건을 실제 코드·산출물로 다시 확인했습니다. 코드·script·Cargo 파일은 바꾸지 않았고, 문서만 고쳤습니다(9.3의 체크시트 되돌림 포함).

### 9.1 과대 판정

| 지적 | 확인 | 조치 |
| --- | --- | --- |
| 1절 (5)행 "release 최적화에서 경계 검사 통과"가 4절 본문(UI `editor-boundary` 5개 중 2개 실패)과 어긋나고, 실행한 검사가 앱 profile이 아님 | 맞습니다. `native/taide-native-ui/Cargo.toml`은 9행 `[workspace]` 루트이고 `[profile.release]`가 없습니다. 리뷰 괄호의 "LTO·codegen-units 1"은 Cargo 기본 release 값(`lto = false`, `codegen-units = 16`)과 다르지만 "앱 profile이 쓰이지 않았다"는 결론은 맞습니다 | 앱 profile로 앱 lib 실제 App 경계 검사를 실행(9.2). 1절 (5)행을 "일부"로 고치고 4절에 대리 검사라고 적음 |
| 3.3 `otool -L`의 "`/System/Library/Frameworks/*` 21개" | `otool -L <앱>/Contents/MacOS/TAIDE`를 다시 실행했습니다. framework 18개(JavaScriptCore, CoreFoundation, AppKit, WebKit, ImageIO, Security, IOKit, OpenDirectory, CoreServices, CoreText, ApplicationServices, CoreGraphics, CoreVideo, Carbon, Foundation, QuartzCore, Metal, ColorSync)와 `/usr/lib` 4개, 합계 22줄입니다. 비시스템 링크 0건이라는 결론은 그대로입니다 | 3.3 표 수정 |
| 20 문서 갱신 줄의 "절차 3(로컬 조립·검증)이 끝났습니다" | 맞습니다. 절차 2(원격 자산 생성)가 미완료라 31-B6 완료 기준의 "번들 안 원격 자산"은 충족되지 않습니다 | 20 문서 갱신 줄을 "원격 자산을 뺀 채로 끝남, 절차 2 미완료, 완료 기준 미충족"으로 고침. 이 문서 머리에 같은 상태 줄 추가 |

### 9.2 앱 release profile에서의 경계 실제 App 검사

`cargo test --quiet --release --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> -- error_boundary_tests:: editor_boundary_tests:: --test-threads=N`. `cargo test --release`는 앱 workspace의 `[profile.release]`(lto thin, codegen-units 1, opt-level 3, strip)로 빌드합니다. panic만 Cargo 규칙대로 unwind입니다(4절). 대상은 `application-error-boundary-tests.rs` 3개와 `application-editor-boundary-tests.rs` 13개, 합계 16개입니다. 두 파일에는 dev 전용 stack 단언이 없습니다(`rg "development builds|stack"` 결과 없음).

| 실행 | 결과 |
| --- | --- |
| release, `--test-threads=2`, 2회 | 2회 모두 15 통과, 1 실패(같은 검사) |
| release, 실패한 검사 단독 | 1 통과 |
| release, `--test-threads=1` | 16 통과 |
| debug(dev profile), `--test-threads=2` | 16 통과 |

- 실패한 검사: `실제_app은_사이드바_패널_panic을_그_패널만_fallback으로_바꾸고_그_pass_요청과_패널_상태를_버리며_재시도로_새로_mount한다`, `application-error-boundary-tests.rs` 333행. `pending_entry_delete`가 비어 있었습니다. 경계 단언은 두 번 모두 통과했습니다(293~325행: 사이드바 패널만 fallback, 그 pass의 Cmd+Backspace 삭제 요청 폐기, 선택과 clipboard owner 초기화, 재시도 뒤 새 mount에서 `a.txt`가 다시 보이고 alert 없음). 실패한 것은 재mount 뒤 행 클릭(327~331행) 다음 frame의 Cmd+Backspace가 탐색기 삭제 확인을 만들지 못한 단계입니다.
- 판정: 직렬 실행과 단독 실행, debug 병렬 실행에서는 통과합니다. 그래서 검사 순서에 따른 전역 상태 문제가 아니라, release 최적화와 병렬 CPU 경쟁이 겹칠 때 생기는 frame 단위 시간 의존(흔들림)으로 봅니다.
- 원인 가설(확인하지 않음): 행 클릭은 선택과 tree 초점 요청과 함께 `Action::Open`을 냅니다(`explorer.rs` 1514~1533행). 탐색기 키 처리는 tree 초점이 있을 때만 돕니다(`explorer.rs` 1221·1270~1280행). 같은 창의 비동기 작업(예: 첫 클릭이 연 문서의 적재)이 늦게 끝나 클릭과 키 사이 frame에서 초점을 옮기면 키가 탐색기에 닿지 않습니다.
- 범위: 이 검사는 탐색기·경계 영역의 기존 검사입니다. 이 lane의 앱 코드 변경은 `cfg(panic = "abort")` 항목 하나뿐이라 실패와 관계가 없고, 병합 게이트(debug)에서는 통과합니다. 원인을 확정하고 고치는 일은 탐색기 영역 작업이라 범위 밖으로 남깁니다.
- 결론: 앱 release profile에서도 경계 동작(panic, 그 영역 fallback, 그 pass 출력 폐기, 재시도 재mount)은 16개 검사 모두에서 성립합니다. 실제 release 실행 파일 안에서 panic을 일으키는 확인은 GUI가 필요해 남습니다(4절 끝).
- 갱신(2026-12-03): 위 흔들림은 followups-4 lane이 검사 결함(첫 클릭이 연 편집기의 비동기 초점 이동을 기다리지 않는 준비 순서)으로 추정해 검사 준비 순서를 고쳤습니다. 그 lane에서 이 실패를 재현하지 못해 상태는 "완화(미재현)"입니다(`2026-12-03-native-lane-followups-4-settings-release.md` 3.4·4.3·6.3절).
- 갱신(2026-12-03 밤, 병합 뒤 메인): followups-4 병합 커밋 `b71d11ef`에서 같은 명령(`--release`, `--test-threads=2`)을 23회 실행해 모두 16 통과였습니다. 이 절의 2회 실패는 다른 lane이 빌드하는 부하 중이었으므로, 루트 workspace 전체 테스트가 도는 부하 중에 10회를 더 실행했고 모두 16 통과였습니다(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203n/release-boundary-*.log`). 실패를 직접 재현한 것은 아니므로 확인된 범위는 "수정 뒤 재발 없음"입니다.

### 9.3 체크시트 줄 되돌림(병합 때 메인 반영)

`docs/quality-assurance/2026-12-01-native-manual-checksheet.md`에 더했던 두 줄은 lane 지시 범위(이 QA 문서와 20 문서 31-B6 절 끝 한 줄) 밖이고, 같은 위치를 고치는 다른 lane과 병합 충돌이 날 수 있어 되돌렸습니다(`git diff`에 이 파일 변경 없음). 병합 때 메인이 아래 두 줄을 넣으면 됩니다. 첫 줄에는 리뷰가 제안한 격리 실행 문장을 더했습니다.

- (다)-1 바로 앞에 넣을 줄: `- (다)-0 번들 조립(GUI 없음, 저장소 루트): bun scripts/package-native.ts → 마지막 줄 package-native: <저장소>/experiments/native-shell-spike/target/native-bundle/TAIDE.app (version …, ad-hoc signed, verified). 이 번들은 ad-hoc 서명이라 (다)-1의 spctl은 Developer ID 서명·공증 뒤에만 통과하고, remote-public/은 아직 들어 있지 않습니다. Finder로 열면 --data-dir 없이 실제 데이터·Keychain을 씁니다. 실제 데이터 없이 시험하려면 <앱>/Contents/MacOS/TAIDE --data-dir <절대 경로>로 실행합니다(첫 인자일 때만 받음, 격리 Keychain 서비스명, docs/acknowledge/2026-12-01-native-shell-15-data-path.md 2·3번). 근거 docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md.`
- 변경 이력 끝에 넣을 줄: `- (2026-12-03 gate-b6 lane) (다)-0: 서명 번들 준비의 첫 단계로 조립 명령과 그 번들의 한계(ad-hoc 서명, remote-public/ 없음, Finder 실행은 실제 데이터, 격리 실행 방법)를 덧붙였습니다(docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md).`

### 9.4 그 밖의 비차단 항목

| 지적 | 조치 |
| --- | --- |
| 기준 커밋 `56a54198` | `37dd29ba`로 고쳤습니다(`git -C <worktree> log` 첫 줄). 이 worktree의 `docs/utils/2026-12-03-native-lanes/gate-b6.json` 3행 `base`는 `BASE_COMMIT` 자리표시자입니다 |
| `otool -L` 설명 | 9.1 |
| release 경계 확인이 대리 검사 | 9.2 |
| 체크시트 두 줄이 범위 밖 | 9.3 |
| 20 문서 377행(31-B4 4번)의 "native 앱 `Cargo.toml`에는 `[profile.release]`가 없고"가 낡음 | lane 지시(31-B6 절 끝 한 줄)대로 고치지 않았습니다. 병합 때 메인이 갱신해야 합니다: 이제 앱 `Cargo.toml` 120~125행에 `[profile.release]`(lto thin, codegen-units 1, panic unwind, strip, opt-level 3)가 있습니다 |
| script가 `remote-public` 없이도 종료 코드 0과 "ad-hoc signed, verified"로 끝남 | 지금은 그대로 둡니다. 원격 자산 결정 전에 실패로 바꾸면 script가 항상 실패합니다. 원격 자산 단계를 구현할 때 `REMOTE_PUBLIC_PENDING` 경고(`scripts/package-native.ts` 45·187행)를 실패 단계로 바꾸고, `verify-contents`(208~210행)에 `Contents/Resources/remote-public/bundle-manifest.json` 존재 확인을 더해야 합니다 |
| `bun run lint`·`format:check` 미실행 | 그대로입니다(worktree에 `node_modules` 없음, 이 lane에서 bun은 oracle·자료 표 생성에만 허용). 병합 게이트에서 실행이 필요합니다 |
| `strip = true`라 native release는 프로파일링이 안 되고 루트의 `[profile.profiling]`(루트 `Cargo.toml` 17~20행, `inherits = "release"`, `strip = false`, `debug = 1`) 대응이 없음 | 범위 밖입니다. 31-B4 측정에서 기호가 필요하면 같은 형태의 native 프로필을 메인이 정합니다 |
| `LSMinimumSystemVersion` `10.13`과 실행 파일 `minos 11.0` 차이 | 2.4절 그대로입니다. Developer ID 서명 단계에서 실제 최소 버전으로 맞출지 메인이 정합니다 |
| 6절이 말한 `needsUserDecision`이 반환 필드에 없었음 | 이번 반환의 `needsUserDecision`에 (a) 제품 웹 진입점, (b) wasm-bindgen CLI 0.2.129 반입 방식을 넣었습니다 |
| (다)-0에 격리 실행 방법이 없음 | 9.3의 넣을 줄에 더했습니다 |
