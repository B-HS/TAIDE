# 배포 (Deployment) — 정본

> 최종 갱신일: 2026-12-22. TAIDE 의 릴리스는 GitHub Actions `.github/workflows/release.yml` 하나로 끝납니다.
> 산출물은 macOS(Apple Silicon) 앱을 압축한 `TAIDE-native.zip` 과 `SHA256SUMS-native.txt` 이고, 서명과 공증도 CI 가 합니다.
> `v0.3.0` 까지의 Tauri dmg 파이프라인 설명은 원격 브랜치 `old-taide` 의 이 문서에 있습니다.
> 서명 secrets 의 등재 내역은 `docs/acknowledge/2026-08-19-phase8-signing-secrets.md` 가 정본입니다.

## 1. 트리거

| 방식 | 조건 | 결과 |
| --- | --- | --- |
| 태그 푸시 | `v*` 패턴 (예: `v0.5.0`) | 정식 릴리스 경로. draft GitHub Release 까지 만듭니다 |
| 수동 실행 | Actions 탭 workflow_dispatch | 빌드와 검증만 합니다. 태그 가드 3개와 secrets 필수 확인은 건너뛰고 Release 를 만들지 않습니다 |

브랜치 푸시는 릴리스를 시작하지 않습니다. 대신 검증 전용 `ci.yml` 이 돕니다(§4.1).

## 2. 절대 규칙 — 태그에 숫자 4 금지

- **릴리스 태그와 앱 버전에 숫자 `4` 를 넣지 않습니다.** 자리와 관계없이 전부 금지이고, 4 가 들어가는 버전은 통째로 건너뜁니다(`0.3.x` 다음은 `0.5.0`, patch 도 `x.y.3` 다음은 `x.y.5`).
- CI 의 "Verify tag contains no digit 4" 단계가 버전 일치 확인보다 먼저 돌아 위반 태그를 바로 실패시킵니다. 정본: `docs/acknowledge/2026-08-28-release-tag-no-digit-4.md` (재론 금지).

## 3. 릴리스 절차 (사람이 하는 일)

1. 버전을 정합니다. 숫자 4 가 없는지 확인합니다(§2).
2. `native/taide-native-app/Cargo.toml` 의 `[package]` `version` 을 올립니다. 앱 정보(Info.plist)의 버전도 이 값에서 나옵니다. 빌드가 `--locked` 라서 `native/taide-native-app/Cargo.lock` 의 `taide-native-app` 항목도 같은 값이어야 합니다.
3. **릴리스 노트 `docs/release-notes/v<version>.md` 를 씁니다.** 이 파일이 Release 본문이 되고, 없으면 릴리스가 실패합니다. 하이라이트, 수정 사항, 설치 안내로 구성합니다(`docs/release-notes/v0.3.0.md` 참고).
4. 로컬에서 포장까지 확인합니다: `bash scripts/package-native.sh` (§6). 브랜치 CI 가 성공했는지도 봅니다.
5. 태그를 만들어 푸시합니다: `git tag v<version>`, `git push origin v<version>`.
6. Actions 의 Release 런이 끝나는지 확인합니다(제한 시간: test-rust 30분, native 60분, release 15분). draft Release 를 검토한 뒤 사람이 공개합니다.

## 4. CI 파이프라인

workflow 는 3개입니다. **`ci.yml`(브랜치·PR 검증, §4.1)**, **`release.yml`(태그 릴리스, §4.2)**, `cache-warm.yml`(main 푸시에서 `cargo test --workspace --no-run` 으로 rust-cache `tests` 항목을 데움)입니다. GitHub 캐시는 태그 런이 main 에서 만든 캐시만 볼 수 있어서 마지막 것이 필요합니다.

### 4.1 브랜치·PR 검증 (`ci.yml`)

트리거는 `push`(dev·main·to_rust_native), `pull_request`, `workflow_dispatch` 입니다. 같은 ref 의 이전 런은 취소됩니다(`ci-${{ github.ref }}`).

| job | 러너 | 내용 |
| --- | --- | --- |
| `changes` | ubuntu-latest (5분) | 마지막으로 끝까지 돈 런과 비교해 `docs/**/*.md`, `docs/utils/**/*.json` 만 바뀌었으면 아래 두 job 을 건너뜁니다. 비교할 수 없으면 코드가 바뀐 것으로 봅니다 |
| `rust` | macos-latest (45분) | `cargo fmt --all --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo test --workspace` |
| `native` | macos-latest (90분) | 묶음 4개(`app`, `app-extra`, `ui`, `crates`)로 나눠 `bash docs/utils/2026-11-03-native-merge-gate.sh "$RUNNER_TEMP/native-gate"` 를 돌립니다. 실패하면 로그를 `native-gate-logs-<묶음>` artifact 로 올립니다 |

- `rust` 는 루트 workspace(`crates/`)를, `native` 는 그 밖의 native crate 를 검사합니다. 로컬 병합 게이트와 같은 script 를 쓰고, 묶음 4개를 합치면 게이트의 모든 단계입니다. 묶음은 `TAIDE_NATIVE_GATE_GROUPS` 로 고릅니다. 자동 재시도는 없습니다. 흔들리는 검사는 원인을 고칩니다.
- macOS 러너를 쓰는 이유는 앱이 macOS 전용이고 공용 crate 도 Keychain 과 휴지통 같은 macOS API 를 부르기 때문입니다.
- 캐시를 복원한 뒤 `git ls-files -z | xargs -0 touch` 로 소스의 수정 시각을 올립니다. 복원된 산출물이 checkout 한 소스보다 새것으로 보여 고친 코드가 다시 빌드되지 않던 일을 막습니다(`docs/bug/2026-12-16-ci-target-cache-stale-local-crates.md`).
- 캐시 key 는 `rust` job 이 `tests`(`cache-warm.yml`, 릴리스의 `test-rust` 와 공유), `native` job 이 `native-<묶음>` 입니다. PR 런은 복원만 합니다.
- job 을 나눈 이유와 측정값은 `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` 에 있습니다.

### 4.2 릴리스 파이프라인 (`release.yml`)

| job | 내용 |
| --- | --- |
| `test-rust` | `cargo test --workspace` (debug 프로필) |
| `native` | 아래 표의 단계 |
| `release` (needs: `native`, `test-rust`) | 태그 푸시일 때만 돕니다. `taide-native` artifact 를 `dist-release` 에 내려받고, 릴리스 노트가 있는지 다시 확인한 뒤 **draft** Release 를 만듭니다 |

`test-rust` 와 `native` 는 동시에 돌고, 하나라도 실패하면 draft 가 생기지 않습니다. `native` job 의 단계는 순서대로 다음과 같습니다.

| 단계 | 하는 일 |
| --- | --- |
| Require Developer ID signing and notarization on tag releases | 태그 릴리스에서 secrets 5개(§5)가 모두 있는지 확인합니다. 하나라도 없으면 실패합니다 |
| Verify tag contains no digit 4 | §2 |
| Verify tag matches app version | 태그가 `native/taide-native-app/Cargo.toml` 의 `[package]` version 앞에 `v` 를 붙인 값과 같은지 봅니다 |
| Verify release notes exist | `docs/release-notes/<태그>.md` 가 있는지 빌드 전에 봅니다 |
| Fetch native dependencies | 루트와 앱의 lockfile 기준으로 `cargo fetch --locked` |
| Package native app | `bash scripts/package-native.sh --target-dir "$TAIDE_NATIVE_TARGET_DIR"`. 릴리스 빌드, `TAIDE.app` 조립, ad-hoc 서명, 검증까지 합니다(§6) |
| Sign native app with Developer ID | .p12 를 임시 키체인에 넣고 hardened runtime 으로 다시 서명합니다. `taide-cli` 를 먼저, entitlements 를 붙인 앱을 나중에 서명합니다 |
| Remove signing keychain | 앞 단계가 실패해도 임시 키체인과 .p12 를 지웁니다 |
| Zip and notarize native app | `TAIDE-native.zip` 을 만들어 `notarytool submit --wait` 로 공증하고, `stapler staple` 한 앱으로 다시 압축한 뒤 `SHA256SUMS-native.txt` 를 씁니다 |

- 수동 실행에서는 인증서나 공증 secrets 가 없으면 그 단계를 건너뛰었다고 기록하고 계속합니다.
- secrets 는 필요한 단계의 `env` 로만 받고 `GITHUB_ENV` 에 쓰지 않습니다.
- 캐시 key 는 `native-release` 이고 의존 crate 내려받기만 담습니다(`cache-targets: false`). 태그 런은 캐시를 저장하지 않습니다.
- 내려받은 zip 은 두 파일을 같은 폴더에 두고 `shasum -a 256 -c SHA256SUMS-native.txt` 로 확인합니다.

## 5. Secrets (이름만 — 값은 어디에도 기록하지 않는다)

GitHub 레포 secrets 5개를 씁니다(2026-08-19 등재):
`MACOS_CERTIFICATE_P12` · `MACOS_CERTIFICATE_PASSWORD` · `APPLE_ID` · `APPLE_APP_SPECIFIC_PASSWORD` · `APPLE_TEAM_ID`(팀 `SN98P5V7J4`).

- `APPLE_SIGNING_IDENTITY` 는 선택입니다. 없으면 .p12 에서 이름을 읽습니다.
- 앱에 자동 업데이트 기능이 없어 업데이트 서명 키도 없습니다.

## 6. 로컬 빌드

```sh
bash scripts/package-native.sh
```

- 결과는 `experiments/native-shell-spike/target/native-bundle/TAIDE.app` 입니다. 빌드 폴더를 바꾸려면 `--target-dir <절대 경로>` 를 붙입니다. 번들 위치는 그대로입니다.
- cargo 를 `--locked --offline` 으로 부르므로, 의존 crate 를 처음 받는 기기에서는 먼저 `cargo fetch --manifest-path Cargo.toml --locked` 와 `cargo fetch --manifest-path native/taide-native-app/Cargo.toml --locked` 를 실행합니다.
- 기본은 ad-hoc 서명입니다. `APPLE_SIGNING_IDENTITY` 환경 변수를 주면 그 이름으로 서명합니다.
- 실패하면 단계 이름과 종료 코드로 원인을 알 수 있습니다.

| 종료 코드 | 단계 | 종료 코드 | 단계 |
| --- | --- | --- | --- |
| 2 | arguments | 14 | sign |
| 10 | preflight | 15 | verify-signature |
| 11 | build-app | 16 | verify-linkage |
| 12 | build-cli | 17 | verify-contents |
| 13 | assemble | 18 | smoke-run |

- 공증하지 않은 앱을 다른 기기에서 받았다면 처음 실행하기 전에 `xattr -cr "/Applications/TAIDE.app"` 로 격리를 풉니다. 같은 기기에서 빌드한 앱에는 필요하지 않습니다.
- 설치된 앱 위에 `cp` 로 덮어쓰다가 `Operation not permitted` 가 나오면 macOS 의 앱 관리 보호입니다. Finder 에서 끌어 놓고 "대치"를 고릅니다.

## 7. 이전 버전으로 되돌아가기

- 되돌아갈 버전은 `v0.3.0` dmg(Tauri 앱)입니다. 두 앱은 같은 데이터 폴더(`~/Library/Application Support/net.gumyo.taide`)와 Keychain 이름을 씁니다.
- 새 버전을 처음 열기 전에 데이터 폴더를 복사해 두면 그대로 되돌릴 수 있습니다: `ditto "$HOME/Library/Application Support/net.gumyo.taide" "$HOME/Desktop/taide-backup"`.

## 8. 트러블슈팅

- **서명 단계에서 `base64: error decoding base64 input stream`**: `MACOS_CERTIFICATE_P12` 등록값이 올바른 base64 가 아닙니다. 붙여 넣을 때 따옴표나 머리 줄이 섞였거나 잘렸을 수 있습니다. **`bash scripts/verify-signing-cert.sh <cert.p12 | base64.txt>`** 로 먼저 확인합니다. CI 와 같은 임시 키체인 가져오기를 해 보고, .p12 를 주면 등록용 한 줄 base64 를 클립보드에 넣어 줍니다(비밀번호는 `CERT_PASSWORD` 환경 변수나 프롬프트).
- **공증 자격 3종 확인**: `bash scripts/verify-notary-credentials.sh` 가 `xcrun notarytool history` 로 Apple 서버에 인증만 해 봅니다. 제출은 하지 않습니다.
- **`verify-linkage`(종료 코드 16)**: 실행 파일이 Homebrew 의 dylib 를 동적 링크했습니다. `v0.1.0` 때 `libssl`/`libcrypto`(git2)와 `liblzma`(xz2)가 걸려, git2 는 `vendored-openssl`, xz2 는 `static` 으로 바꿨습니다. **네이티브 라이브러리를 쓰는 의존을 더할 때는 vendored 나 static 기능이 있는지 먼저 확인합니다.** 직접 보려면 `otool -L <번들>/Contents/MacOS/TAIDE` 를 실행해 `/usr/lib/` 와 `/System/Library/` 밖의 줄이 없는지 봅니다.
- **실패한 태그 런 다시 돌리기**: 재실행은 태그 시점의 workflow 로 돕니다. workflow 를 고친 뒤에는 태그를 새 커밋으로 다시 만들어야 합니다. 공개하지 않은 draft 라면 태그를 지우고 다시 푸시할 수 있지만 사용자 승인이 필요합니다.
- workflow 문법은 `actionlint .github/workflows/release.yml` 로 확인할 수 있습니다(따로 설치).

## 9. 릴리스 이력

`v0.3.0` 까지는 Tauri 앱의 dmg 릴리스입니다. 비고에 나오는 job 이름과 절 번호는 그때의 것입니다.

| 태그 | 일자 | 비고 |
|------|------|------|
| `v0.5.0` | 2026-12-25 | **완주(Release run `51701675699`, 약 25분)** — 화면까지 Rust 로 다시 만든 첫 릴리스. 브랜치 `to_rust_native` 의 `dffb1825`. 브랜치 CI(run `51701667251`) 전체 통과, Developer ID 서명·Apple 공증·staple 확인(내려받은 파일로 `codesign --verify`, `stapler validate`, `spctl` accepted). `TAIDE-native.zip` 29,200,748B, SHA-256 `b221811f0719758412e28d2394e506d37302118cfb6de2ebe27c30fa01508a8b`, `SHA256SUMS-native.txt` 첨부. **공개됨**(2026-12-25 01:52:22Z, Latest, 사용자 승인). 창을 띄운 직접 확인은 출시 뒤 사용자가 함 |
| `v0.3.0` | 2026-09-29 | **완주(Release run `36550614766`)** — M1~M7 기능별 Rust crate·공유 runtime 분리, 기존 Tauri/TS UI와 저장·IPC 계약 유지. frontend·Rust 테스트, Developer ID 서명·Apple 공증 Accepted·app staple·자립성 검증 통과. DMG 16,026,226B, SHA-256 `1e6d612110a7eb3170275dbaf9912d2b4e7cb7eea45f925058c91e060b98c824`, `SHA256SUMS.txt` 첨부. **공개됨**(2026-09-29 10:13:15Z, Latest. 2026-12-23 `gh release view` 로 확인. 이 줄의 앞선 기록 "draft 유지"는 공개 전의 것). main CI #91의 PTY 3초 timeout은 별도 QA 부채이며 동일 커밋 Release Rust job은 성공. |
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
