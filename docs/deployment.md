# 배포 (Deployment) — 정본

> TAIDE 의 릴리스는 GitHub Actions `.github/workflows/release.yml` 단일 파이프라인으로 완결된다.
> macOS(Apple Silicon) Tauri dmg 와 native 앱 zip(`TAIDE-native.zip`)이 산출물이며, 서명·공증까지 CI 가 수행한다.
> 서명 secrets 의 등재 내역·근거는 `docs/acknowledge/2026-08-19-phase8-signing-secrets.md` 정본.

## 1. 트리거

| 방식 | 조건 | 비고 |
|------|------|------|
| 태그 푸시 | `v*` 패턴 (예: `v0.1.0`) | 정식 릴리스 경로 — draft GitHub Release 생성까지 수행 |
| 수동 실행 | Actions 탭 workflow_dispatch | 빌드·검증만 필요할 때. 태그 가드 스텝은 스킵되고 Release 도 만들지 않음 |

- main/dev/to_rust_native 브랜치의 일반 푸시는 릴리스를 트리거하지 않는다 — 대신 검증 전용 `ci.yml` 이 돈다(§4.1).

## 2. 절대 규칙 — 태그에 숫자 4 금지

- **릴리스 태그와 앱 버전에 숫자 `4` 를 절대 포함하지 않는다.** 자리 무관 전면 금지이며,
  4 를 포함하는 버전은 통째로 건너뛴다(`0.3.x` 다음은 `0.5.0`, patch 도 `x.y.3` 다음 `x.y.5`).
- CI 가드 "Verify tag contains no digit 4" 가 버전 일치 검증보다 먼저 실행되어 위반 태그를
  즉시 실패시킨다. 정본: `docs/acknowledge/2026-08-28-release-tag-no-digit-4.md` (재론 금지).

## 3. 릴리스 절차 (사람이 하는 일)

1. 버전 결정 — 숫자 4 미포함 확인(§2).
2. **`src-tauri/tauri.conf.json` 과 `src-tauri/Cargo.toml` 의 `version` 을 동시 갱신**·커밋
   (CI 가드가 태그와 두 파일 모두의 일치를 강제 — 앱 자가 보고 버전 드리프트 방지) +
   `package.json` version 도 동기.
3. **릴리스 노트 작성 — `docs/release-notes/v<version>.md`** (CI release job 이 이 파일을
   Release 본문으로 사용하며, **없으면 릴리스가 실패**한다. 하이라이트·수정 사항·설치 안내 구성
   — v0.1.2 파일이 표본).
4. 검증 사다리 통과 확인 — `bun run verify` + `bunx vite build`.
5. 태그 생성·푸시: `git tag v<version> && git push origin v<version>`.
6. Actions 에서 Release 런 완주 확인(job 별 타임아웃: test-frontend 20분·test-rust 30분·build 40분·native 60분·release 15분)
   → draft Release 검토 후 수동 공개.

## 4. CI 파이프라인

워크플로는 3개다. **`ci.yml`(브랜치·PR 게이트, §4.1)** · **`release.yml`(태그 릴리스, §4.2)** ·
`cache-warm.yml`(main 푸시로 rust-cache `tests`/`release` 엔트리를 데워 태그 런이 복원할 수 있게 함 —
GitHub 캐시 스코핑상 태그 ref 는 main 에서 만들어진 캐시만 본다).

### 4.1 브랜치·PR 게이트 (ci.yml — 2026-09-04 신설)

트리거는 `push`(dev·main·to_rust_native) + `pull_request` + `workflow_dispatch`. 동시성 그룹 `ci-${{ github.ref }}` 로 같은 ref 의 이전 런은 취소된다.
권한은 `contents: read` 뿐이다.

| job | 러너 | 내용 |
|-----|------|------|
| `frontend` | ubuntu-latest (20분) | `bun install --frozen-lockfile` → `typecheck` → `lint` → `format:check` → `bun test` → `typecheck:e2e` |
| `rust` | macos-latest (45분) | `cargo fmt --all --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo test --workspace` |
| `native` | macos-latest (120분) | `bun install --frozen-lockfile`(UI snippet 검사가 node_modules 의 Monaco 원본을 읽음) → toolchain(rustfmt·clippy) → `bash docs/utils/2026-11-03-native-merge-gate.sh "$RUNNER_TEMP/native-gate"` → 실패하면 게이트 로그를 artifact `native-gate-logs` 로 올림 |

- 세 job 은 병렬이다. `frontend`·`rust` 는 `bun run verify` 사다리와 같은 명령을 그대로 쓴다(+ e2e 프로젝트 타입체크).
- `native` job 은 루트 workspace 밖의 native crate(crate 마다 workspace)를 로컬 병합 게이트 script 그대로 검사한다:
  LSP mock 빌드 → 앱 전체 테스트(`--test-threads=4`, 자동 재시도 없음 — 흔들리는 검사는 원인을 고친다) → 앱
  `--features inspection` 일부 → UI(`native-host,inspection`) → editor·syntax·terminal·retained 테스트 → 공용 crate 4개
  테스트 → clippy 7단계 → fmt 5단계(2026-12-14 native 원격 삭제로 remote-web 3단계를 뺌, 21단계). env 는
  `TAIDE_NATIVE_GATE_ONLINE=1`(cargo 를 온라인으로)·`TAIDE_NATIVE_TARGET_DIR=$GITHUB_WORKSPACE/target-native`·
  `CARGO_INCREMENTAL=0`·`CARGO_PROFILE_DEV_DEBUG=0`. rust-cache 는 `shared-key: native`·`cache-targets: false`
  (native test target 이 캐시 예산보다 크다).
  e2e(Playwright) 실행과 `tauri build` 는 CI 게이트에 포함하지 않는다 — 앱 번들·WKWebView 가 필요해
  릴리스 파이프라인(§4.2)과 로컬 검증의 몫이다. 커버리지 임계도 두지 않는다.
- **frontend job 이 ubuntu 인데도 macOS 전용 분기가 검증되는 이유**: `src/shared/testing/dom-preload.ts` 가
  happy-dom 을 macOS WKWebView user agent 로 등록해 `IS_MAC`(`shared/constants/platform.ts`)이 호스트와
  무관하게 참이 된다. 이 고정을 풀면 macOS 전용 커맨드 카탈로그 테스트가 ubuntu 에서만 깨진다.
- **rust·native job 은 macOS**: 앱이 macOS 전용(tauri·`mac-notification-sys` 등 플랫폼 의존)이라 리눅스에서는
  컴파일 자체가 성립하지 않는다.
- `dtolnay/rust-toolchain` 은 `--profile minimal` 로 설치하므로 `components: rustfmt, clippy` 를 명시한다.
- 캐시는 `Swatinem/rust-cache@v2` `shared-key: tests` — `cache-warm.yml`·release.yml `test-rust` 와 같은
  엔트리를 공유한다. `save-if: ${{ github.event_name == 'push' }}` 로 PR 런은 복원만 한다(PR 스코프 캐시는
  머지 후 버려지므로 저장이 낭비).
- 워크플로 문법 검증: `bunx actionlint .github/workflows/ci.yml`.

### 4.2 릴리스 파이프라인 (release.yml — 4-job 병렬 + release, 2026-08-28 재편, native job 2026-12-04 추가)

| job | 내용 | 비고 |
|-----|------|------|
| `test-frontend` (동시) | `bun install --frozen-lockfile` → `bun run test` | e2e 는 매처 밖이라 미포함 |
| `test-rust` (동시) | `cargo test --workspace` — **debug 프로필**(릴리스 프로필 검증은 build job 의 `tauri build` 컴파일 게이트가 담당. 최적화 민감 코드를 넣게 되면 `--release` job 복원 검토) | 자체 rust-cache(shared-key: tests) |
| `build` (동시) | 태그 가드 2종(숫자 4 금지 → `tauri.conf.json`+`Cargo.toml` 버전 일치) → 서명 구성(.p12 임시 키체인·아이덴티티 자동 추출) → 공증 구성(3종 secrets 전부 있으면 활성·아니면 명시 스킵) → `bun run tauri build` → 자립성 검증(`otool -L` — homebrew//usr/local 링크 발견 시 실패) → dmg 수집·공백→점 리네임·`SHA256SUMS.txt` → artifact(`taide-dmg`) 업로드 | rust-cache(shared-key: release) |
| `native` (동시) | 태그 푸시면 서명·공증 secrets 5종(`MACOS_CERTIFICATE_P12`·`MACOS_CERTIFICATE_PASSWORD`·`APPLE_ID`·`APPLE_APP_SPECIFIC_PASSWORD`·`APPLE_TEAM_ID`)이 모두 있는지 먼저 확인하고 하나라도 없으면 **실패** → `cargo fetch` → `bun scripts/package-native.ts --target-dir "$TAIDE_NATIVE_TARGET_DIR"`(release 빌드·`TAIDE.app` 조립·ad-hoc 서명·hardened runtime·entitlement·링크·내용·smoke 검증, `LSMinimumSystemVersion` 11.0) → Developer ID 서명(임시 키체인·임의 암호, .p12 는 import 직후 삭제, 아이덴티티는 override 또는 .p12 에서 추출) → 키체인 삭제(`if: always()`) → `TAIDE-native.zip` → 공증(3종 secrets 전부 있으면 `notarytool submit --wait` → `stapler staple` → 다시 zip, 아니면 명시 스킵) → `SHA256SUMS-native.txt` → artifact(`taide-native`) 업로드 | rust-cache(shared-key: native-release, `cache-targets: false`). secrets 는 필요한 step 의 `env` 로만 받고 `GITHUB_ENV` 에 쓰지 않는다 |
| `release` (needs: build·native·test-frontend·test-rust) | 태그 푸시일 때만 — 두 artifact 를 `dist-release` 에 다운로드(dmg·`SHA256SUMS.txt`·`TAIDE-native.zip`·`SHA256SUMS-native.txt`) → 릴리스 노트 확인 → **draft** GitHub Release 생성 | 테스트·native 실패 시 draft 미생성 |

- wall-clock ≈ max(build, native, 테스트) — 이전 단일 job 직렬 대비 테스트 시간만큼 단축.
- 체크섬 검증: 내려받은 디렉터리에서 `shasum -a 256 -c SHA256SUMS.txt`(dmg), `shasum -a 256 -c SHA256SUMS-native.txt`(native zip). 두 파일은 이름이 달라 서로 덮지 않고, 각 줄은 경로 접두 없이 파일 이름만 적는다.
- native job 은 `docs/acknowledge/2026-12-03-native-release-bundle.md` 결정 6의 순서(사용자 실기 뒤)보다 먼저 들어왔다. 태그 릴리스에 포함해 둘지는 같은 문서의 2026-12-13 갱신 항목에 남긴 사용자 결정이다.

## 5. Secrets (이름만 — 값은 어디에도 기록하지 않는다)

GitHub 레포 secrets 5건 등재 완료(2026-08-19, raw-viewer 선례 이식):
`MACOS_CERTIFICATE_P12` · `MACOS_CERTIFICATE_PASSWORD` · `APPLE_ID` ·
`APPLE_APP_SPECIFIC_PASSWORD` · `APPLE_TEAM_ID`(팀 `SN98P5V7J4`).

- `APPLE_SIGNING_IDENTITY` 는 secret 이 아니라 .p12 에서 자동 추출(선택적 override 만 지원).
- `build`·`native` job 이 같은 5건을 쓴다. `native` job 은 태그 릴리스에서 5건이 모두 있어야 진행한다(§4.2).
- tauri-plugin-updater 미사용이므로 updater 서명 키는 없다(도입 시 재론).

## 6. 로컬 빌드·미서명 배포

- 로컬 프로덕션 빌드: `bun run tauri build` → **루트** `target/release/bundle/{macos,dmg}/`
  (워크스페이스라 src-tauri 하위가 아님 — §8 "no .app bundle found" 참조).
- 로컬 빌드 .app 을 기존 설치본 위에 덮어쓸 때 `cp` 가 `Operation not permitted` 로 막히면
  macOS 앱 관리 보호(TCC)다 — dmg 를 열어 Finder 드래그("대치")가 정공.
- 미서명 빌드를 배포받은 경우 최초 실행 전 격리 해제: `xattr -cr "/Applications/TAIDE.app"`
  (로컬에서 직접 빌드한 .app 은 격리 속성이 없어 불필요).

## 7. 도메인 `taide.gumyo.net` — 원격 접속 공개 서빙 준비물 (2026-08-28 문답 정본)

앱 도메인이 `taide.gumyo.net` 으로 확정(identifier `net.gumyo.taide` 개명의 근거 —
`acknowledge/2026-08-29-bundle-identifier-rename.md`). 이 도메인으로 원격 접속을 서빙하려면:

> 2026-12-14: 이 절은 Tauri 앱(`src-tauri`)의 원격 접속 기준입니다. Rust-native 앱(`TAIDE-native`)에는 사용자 결정
> (`acknowledge/2026-12-14-native-remote-removal.md`)으로 원격 접속 기능과 설정 Remote 섹션이 없습니다.

1. 앱 설정 → Remote → **허용 호스트에 `taide.gumyo.net` 등재** — 미등재 Host 는 서버가 전
   요청 거부(DNS 리바인딩 방어, `remote/server.rs`). `*.` 접두 와일드카드 지원.
2. **HTTPS 종단 리버스 프록시**(Caddy/nginx/Cloudflare Tunnel 등) + `X-Forwarded-Proto: https`
   전달 + **WebSocket 업그레이드** 지원 — 허용 호스트라도 이 헤더가 없으면 평문 취급.
3. DNS 를 해당 머신(고정 IP/터널)으로, TLS 인증서는 프록시가 담당(앱 서버는 127.0.0.1 평문).

- GitHub 동기화(sync)는 **도메인과 무관** — Gist + `gist` 스코프 PAT 방식(OAuth 콜백 없음).
  할 일은 설정 Sync 섹션에 PAT 연결뿐.
- 기록: 원격 페이지 자체는 CSP 헤더 미부착(d-48 계약 §4 후속 후보 — 비밀번호 게이트 뒤라 기록만).

## 8. 트러블슈팅

- **"Configure Apple code signing" 에서 `base64: error decoding base64 input stream`**:
  `MACOS_CERTIFICATE_P12` 등록값이 유효한 base64 가 아닌 경우다 — 2026-08-28 v0.1.0 1차 런이
  이걸로 실패했다. 붙여넣기 중 base64 밖 문자(따옴표·헤더 줄)·잘림·개행 혼입이 후보다.
  **로컬 선검증: `bash scripts/verify-signing-cert.sh <cert.p12 | base64.txt>`** — CI 와 동일한
  임시 키체인 임포트까지 재현하고, .p12 원본을 주면 secret 용 한 줄 base64 를 클립보드에
  만들어 준다(비밀번호는 `CERT_PASSWORD` 환경변수 또는 프롬프트). 워크플로는 디코드 전
  공백·개행 제거 내성이 있다. 등록 절차 정본: `acknowledge/2026-08-19-phase8-signing-secrets.md`.
- **공증 자격 3종(APPLE_ID·APPLE_APP_SPECIFIC_PASSWORD·APPLE_TEAM_ID) 선검증**:
  `bash scripts/verify-notary-credentials.sh` — `xcrun notarytool history` 로 Apple 공증 서버에
  실제 인증(제출 없음)해 3종을 한 번에 판정한다. 값은 프롬프트 또는 동명 환경변수로 입력,
  실패 시 Apple 원문 오류(401 등)와 원인 후보를 출력한다.
- **`cargo test --release` 의 output filename collision / dead_code 경고**(v0.1.0 1차 런 관측):
  근본 = `[profile.release] panic="abort"` 와 테스트 하네스(unwind 필수)가 lib 를 한 그래프에서
  2회 컴파일하는데, 모바일용 `crate-type`(staticlib·cdylib)의 비해시 산출물이 충돌 —
  데스크톱에 불요한 crate-type 제거로 해소(모바일 빌드 재개 시 `[lib] crate-type` 복원 필요).
  `BINDINGS_PATH` dead_code 는 사용처와 동일한 `#[cfg(any(debug_assertions, test))]` 게이트로 해소.
- **"no .app bundle found" (자립성 검증 스텝)**: 루트 워크스페이스라 cargo 산출물은
  `<repo>/target/` 이다 — `src-tauri/target/...` 을 보던 초기 경로 결함으로 v0.1.0 2차 런이
  실패했다(2026-08-28 수정: 검증·수집 경로와 rust-cache workspaces 를 루트 기준으로 정정,
  구식 `src-tauri/Cargo.lock` 중복 락 제거). 이 런에서 **서명·공증 포함 빌드 자체는 통과** —
  시크릿·빌드 경로는 검증 완료 상태다.
- **"non-system dylib linkage" (자립성 검증 스텝)**: 바이너리가 Homebrew dylib 를 동적
  링크한 경우다 — v0.1.0 3차 런이 `libssl/libcrypto`(git2 ssh/https 의 libssh2 계열)와
  `liblzma`(xz2)로 실패했다. 수정: git2 `vendored-openssl`·xz2 `static`(2026-08-28, 로컬
  otool 로 외부 링크 0 확증). **새 네이티브 의존을 추가할 때는 vendored/static 여부를 반드시
  확인**하라 — 이 게이트가 최종 방어선이다.
  - **확인 절차**: 릴리스 빌드 후
    `otool -L <repo>/target/release/bundle/macos/TAIDE.app/Contents/MacOS/TAIDE` 를 돌려
    `/usr/lib/`·`/System/Library/` 밖의 링크가 0인지 본다.
  - [x] `tauri-plugin-notification`(사용성 배치 4, 2026-09-04) — 전이 의존
    `mac-notification-sys` 가 `build.rs` 로 ObjC 를 `cc` 정적 컴파일하고 `framework=AppKit` 만
    링크한다. debug 빌드에 이어 **v0.2.5 Release 런 `35695586141`의 자립성 검증도 통과**해
    릴리스 앱 번들의 비시스템 dylib 링크가 없음을 확정했다.
- 태그 재시도: 실패한 태그 런의 재실행(rerun)은 **태그 시점의 워크플로**로 돈다 — 워크플로
  수정을 반영하려면 태그를 새 커밋으로 다시 발행해야 한다(미발행 draft 상태라면 태그
  삭제·재푸시 가능 — 사용자 승인 필수).

## 9. 릴리스 이력

| 태그 | 일자 | 비고 |
|------|------|------|
| `v0.3.0` | 2026-09-29 | **완주(Release run `36550614766`)** — M1~M7 기능별 Rust crate·공유 runtime 분리, 기존 Tauri/TS UI와 저장·IPC 계약 유지. frontend·Rust 테스트, Developer ID 서명·Apple 공증 Accepted·app staple·자립성 검증 통과. DMG 16,026,226B, SHA-256 `1e6d612110a7eb3170275dbaf9912d2b4e7cb7eea45f925058c91e060b98c824`, `SHA256SUMS.txt` 첨부. **draft 유지, 공개하지 않음**. main CI #91의 PTY 3초 timeout은 별도 QA 부채이며 동일 커밋 Release Rust job은 성공. |
| `v0.2.6` | 2026-09-22 | **완주(런 `35708383779`)** — 사용자 기능 점검 14건 수정: 링크 원본 보호, LSP 파일 변경·편집 범위·자동 저장, 원격 명령 재전송 차단·터미널/LSP 복구, Git 링크·읽기 오류, 기존 Gist 검색·기본 글꼴 복원, Make 복수 대상, HTML 상대 리소스, 설정 이벤트 갱신. Bun 2,949개·Rust 1,775개·dev/main CI 성공. Developer ID 서명·Apple 공증, dmg 15,335,063B, SHA-256 `6867c471eeda71e55ec8a90a8b6a9053e441078a060b2dd3da3aecb0d618a045` 검증. **draft 유지, 공개하지 않음** |
| `v0.2.5` | 2026-09-22 | **완주(런 `35695586141`, wall 약 9m05s — build 8m27s, test-frontend 38s·test-rust 2m14s 병렬, release 16s)** — 파일·Git 트리 Shift 범위/Command 추가 선택, permanent 탭 열기와 현재 창 동일 file 탭 재사용(diff·명시적 split 분리), 포커스 복귀 appearance 중복 적용 차단, 알림 전달 안내의 불필요한 설정 CTA 제거. CI에서만 발생한 FE 12건은 Bun `mock.module` 파일 순서 누수로 확정해 IPC namespace 감시와 비수거 설정 캐시로 안정화. dev·main CI 성공, dmg 15,321,084B, SHA-256 `dc0823f95e8e2fff52dda912aa2335e9b031854ea2a8401f09391742943e08d8` 검증. draft 생성 후 GitHub 관찰값상 2026-09-22 06:45:50Z 공개 |
| `v0.2.3` | 2026-09-17 | **완주(런 `35201509238`, wall 약 8m05s — build 6m37s, test-frontend 46s·test-rust 2m30s 병렬, release 18s)** — 편집 표면 전수조사 릴리스(d-65~d-67): 닫기 후 dangling 포커스·pane 포커스 클릭 추종 + 1차 조사 확인 15건(preview 편집/고정 승격·핀 클램프·터미널 dedupe·슬롯 승계·보조 창 정합 6·탐색기 4·공유 모델/미러 보존·reveal 탭 키·untitled ⌘S) + 2차 조사 확인 24건(dirty 닫기 확인 다이얼로그·스코프 flush 핸드셰이크(보조 창·프로젝트 닫기)·LSP didChange 1회/WorkspaceEdit dirty/크래시 철거·창 간 미러 복원·원본 삭제 초안 복구·Clear Recent 초안 보존·root_missing 표시·심링크 폴더·scope 검색·collapse_all·터미널 재attach/재시작/스크롤백 예산 등). dmg 15,320,467B. draft 생성 — 사용자 공개 대기(실기 대상은 `bug/2026-09-17-editing-surface-audit-fixes.md` §7·`bug/2026-09-17-editing-surface-audit-wave2-fixes.md` §9·d-65 계약 §4) |
| `v0.2.2` | 2026-09-16 | **완주(런 `35071071392`, wall 약 9m12s — build 8m13s, test-frontend 24s·test-rust 2m24s 병렬, release 14s)** — d-64 유지보수: TS/JS 내장 ts worker 폴백을 구문 검사 전용으로(tsconfig·node_modules 를 모르는 semantic 오탐 밑줄 제거) + LSP 세션 중 내장 진단 정지·복원 + LSP 감지·spawn·종료 로그(stderr tail 마스킹) + 파일 트리 하드 제외 해제(node_modules·.next 등 전부 표시, 워처·검색 제외 유지). dmg 15,280,748B. draft 생성 — 사용자 공개 대기(실기 대상은 `acknowledge/2026-09-16-d64-ts-fallback-lsp-observability-tree-contract.md` §2, 특히 설정 LSP 행·상태바 LSP n/m·로그 `lsp detect`) |
| `v0.2.1` | 2026-09-16 | **완주(런 `35065374306`, wall 약 10m41s — build 9m22s, test-frontend 33s·test-rust 1m34s 병렬, release 17s)** — d-63 유지보수: git 뷰 첫 오픈·프로젝트 전환 크래시(그래프 pane 지연 마운트 → `usePanelCallbackRef`) + 같은 클래스 전수 조사 후속(AI 커밋 메시지 프로젝트 전환 격리·0px 터미널 pane PTY 2×1 차단·사이드바 접힘 영속 디바운스·클립보드 실패 토스트·팔레트 async reject·PDF 재렌더/거부 처리·에디터 autoFocus 게이팅·Panel id 인스턴스화·AppToaster provider·IPC void 위생) + 부팅 스플래시(로고+TAIDE). dmg 15,277,489B. draft 생성 — 사용자 공개 대기(실기 대상은 `acknowledge/2026-09-16-d63-timing-audit-fixes-contract.md` §2) |
| `v0.2.0` | 2026-09-16 | **완주(런 `35040329094`, wall 약 6m45s — build 6m17s, test-frontend 45s·test-rust 2m47s 병렬, release 13s)** — 사용성 배치 5 전량(d-58~d-62): 프로젝트 셸 슬롯 분할·그룹(사이드바 드래그 분할·그룹 CRUD/열기·보조 창 완성) + 단축키 확장(⌥⌘←→·⌘K chord·⌘1~9·탐색기 VS Code 키 세트·빈 공간 더블클릭) + 에이전트 다각화(opencode·codex 인밴드·pi·차단 사유·입력 대기 알림) + 테마 정비(상태색 구별성·대비 전수 린트·47종·UI 토큰 배선) + 알림 문구·File > Open Recent·실시간 검색·git 그래프 pane·퀵오픈 결함·Welcome 터미널·+ 메뉴·메뉴 정렬. dmg 15,277,093B. draft 생성 — 사용자 공개 대기(실기 대상은 각 계약 최종 기록) |
| `v0.1.9` | 2026-09-07 | **완주(런 `34052313011`, wall 약 5m56s — build 5m26s, 워밍 캐시)** — 에이전트 활동 감지 개편(세션 신호·인밴드 OSC 777 hooks·pty 스캐너, d-54) + 터미널 웨이브 1(링크 좌표 문법·빈 프롬프트 블록·퍼지 다중 토큰·리플레이 flow control 제외·스크롤백 축출 정렬·링크 존재 검증, d-55·56) + 인프라 하드닝(rescan 이벤트·시크릿 마스킹·가드, d-57). dmg 15,082,500B. draft 생성 — 사용자 공개 대기(배지 실기 확인은 이 설치본으로, `quality-assurance/2026-09-06-agent-activity-qa.md`) |
| `v0.1.8` | 2026-09-05 | **완주(런 `33951888564`, wall 약 8m50s — build 8m18s)** — Claude Code Ctrl+G 임시파일 열기 근본 수정(CLI 전달 경로 허용 목록·활성 프로젝트 고정 탭·루트 밖 탭 LSP/포맷/미러 차단) + MIT 라이선스 채택(`LICENSE`·서드파티 고지 요약) + README 신설. dmg 15,083,863B. ci.yml dev·main 성공(직전 docs 푸시 런 2건은 concurrency 로 cancelled). draft 생성 — 사용자 공개 대기(Ctrl+G 실기 확인은 이 설치본으로) |
| `v0.1.7` | 2026-09-05 | **완주(런 `33903401416`, wall 약 8m34s — build 8m03s, 웨이브 2 의 새 크레이트·MSRV 1.89 로 캐시 부분 콜드)** — 사용성 배치 3(퀵오픈 선검증·외부 URL 단일 오프너+WebView 가드·autoReveal) + 배치 4(OS 알림·Welcome·프로젝트 표시·git 섹션·터미널/탭 바 메뉴·성능 계측/최적화·하네스·CI). dmg 15,078,659B. ci.yml 첫 실전(dev 3m39s·main 4m33s 성공). draft 생성 — 사용자 공개 대기 |
| `v0.1.6` | 2026-08-30 | **완주(런 `33286185781`, wall 약 6m49s — 역대 최단, build 6m29s 워밍 캐시 효과)** — 에이전트 연동 릴리스(Claude Code Ctrl+G→TAIDE EDITOR/VISUAL 주입·팔레트 전체선택 해제·git 빈 폴더 비버그 확정+회귀 테스트). dmg 14,904,107B. draft 생성 — 사용자 공개 대기 |
| `v0.1.5` | 2026-08-29 | **완주(런 `33248319213`, wall 약 9m13s — 워밍 캐시 첫 적용, build 8m55s)** — 사용성 릴리스(파일트리 git 데코레이션·터미널 Shift+Enter LF·SCM 키보드 내비). dmg 14,891,912B. 숫자 4 금지로 0.1.4 건너뜀. draft 생성 — 사용자 공개 대기 |
| `v0.1.3` | 2026-08-29 | **완주(런 `33231960782`, wall 약 10m32s — 프로필 전환 직후 콜드)** — 전수조사 정비 릴리스(fix 41·성능·설정 10종·thin LTO+opt3). 워밍 캐시 효과는 다음 릴리스부터. draft 생성 — 사용자 공개 대기 |
| `v0.1.2` | 2026-08-29 | **완주(런 `33190360486`, wall-clock 9m35s)** — d-48 근본 수정(CSP style-src)·identifier `net.gumyo.taide` 개명·릴리스 노트 체계 첫 적용. 설치 실기 3건(d-47~49) 전부 종결된 첫 공개 후보. draft 생성 — 사용자 공개 대기 |
| `v0.1.1` | 2026-08-28 | ~~폐기~~(draft·태그 삭제 — d-48 잔존·identifier 개명 반영 위해). 4-job 병렬 CI 첫 실전(run `33166793025`, 약 10분 — 단일 job 16m54s 대비 단축). d-47 해소는 이 빌드에서 확인 |
| `v0.1.0` | 2026-08-28 | ~~폐기~~(draft·태그 삭제 — 설치 실기에서 d-47~49 발견). 4차 런에서 파이프라인 자체는 완주. 실패 이력: 1차 시크릿 base64 → 2차 번들 경로 → 3차 Homebrew dylib(§8 트러블슈팅 3건의 출처) |
