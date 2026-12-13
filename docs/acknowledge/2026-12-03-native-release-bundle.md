# native 번들의 이름·프로필·서명 범위 (배치 31-B6)

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정) · 구현과 검증: `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md`

## 배경

`docs/handoff/native-completion/20-gates-31-33.md` 31-B6은 번들 identifier, 번들 생성 방식, release 프로필, 버전, hardened runtime·entitlements를 "결정 필요"로 남겼습니다. native 앱에는 번들 설정이 없었습니다.

## 결정

1. identifier는 `net.gumyo.taide`, 번들 이름은 `TAIDE.app`, 실행 파일은 `Contents/MacOS/TAIDE`, CLI sidecar는 `Contents/MacOS/taide-cli`입니다. CLI(`crates/taide-cli`)와 CLI 설치 경로 계산(`crates/taide-agent`)이 기대하는 이름과 같고, 2026-12-01 결정(Tauri 앱과 같은 데이터 경로·Keychain 서비스명)과 맞습니다.
2. 번들은 `bun scripts/package-native.ts`로 조립합니다. 새 도구를 들이지 않습니다. 출력은 `experiments/native-shell-spike/target/native-bundle/TAIDE.app`입니다.
3. native release 프로필은 원본 루트 프로필(lto thin, codegen-units 1, opt-level 3, strip true)을 따르되 `panic`은 `unwind`입니다. 장애 경계가 panic을 잡아 fallback을 그리는 구조라, 원본의 `panic = "abort"`를 쓰면 경계가 동작하지 않습니다. `main.rs`에 `cfg(panic = "abort")`이면 컴파일 오류를 내는 guard를 두었습니다.
4. 번들 버전은 `native/taide-native-app/Cargo.toml`의 `version`에서 읽습니다(지금 0.1.0). 버전을 올리는 일은 배치 32에서 합니다(릴리스 태그에 숫자 4 금지: 0.3.x 다음은 0.5.0, `docs/acknowledge/2026-08-28-release-tag-no-digit-4.md`).
5. hardened runtime을 켜고 entitlement는 `com.apple.security.cs.allow-jit` 하나만 넣습니다(TS/JS 내장 서비스가 프로세스 안에서 시스템 JavaScriptCore를 씀). Apple Events, WKWebView, PTY용 entitlement는 넣지 않습니다. 근거는 QA 문서에 Apple 공식 문서 URL과 함께 있습니다.
6. 지금 단계의 서명은 ad-hoc까지입니다. Developer ID 서명, 공증, `release.yml`의 native job, `/Applications` 설치는 배치 31 게이트와 사용자 실기 결과가 나온 뒤에 합니다(2026-12-01 사용자 결정 6번 "게이트가 통과하면 … 묻지 않고 진행").
7. 검사 fixture 실행 파일(`native-terminal-queue-fixture`)은 번들에 넣지 않습니다. 검사가 `CARGO_BIN_EXE_`로 찾으므로 `[[bin]]`으로 두고 조립 script가 제외합니다.

## 남은 것

- 원격 브라우저 자산(`remote-public/`): `docs/acknowledge/2026-12-03-native-remote-web-plan.md`.
- `LSMinimumSystemVersion`이 Tauri 기본값 10.13인데 실행 파일의 실제 최소 버전은 11.0입니다. Developer ID 서명 단계에서 11.0으로 맞춥니다(실행되지 않는 버전을 지원한다고 적지 않기 위해).
    - 갱신(2026-12-13): `scripts/package-native.ts`의 `MINIMUM_SYSTEM_VERSION`을 `11.0`으로 고쳤습니다. 2026-12-04에 Developer ID 서명 job이 들어올 때 이 값이 바뀌지 않았던 것을 2026-12-13 검토(ci-release-13)가 찾았습니다. 번들을 다시 만들어 `plutil -p`로 확인하는 일은 실행하지 않았습니다(`docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md`).
- 갱신(2026-12-13), 결정 6의 순서: `release.yml`의 native job(Developer ID 서명·공증·`TAIDE-native.zip` 첨부)은 2026-12-04 `66c5c956`에서 사용자 실기(체크시트 "뒤 단계")가 끝나기 전에 추가됐습니다. 이 job은 `v*` 태그 push와 workflow_dispatch에서만 돌고 release는 draft로 만듭니다. 사용자 실기 전에 이 job을 태그 release에 포함해 둘지는 사용자가 2026-12-13에 "release 포함해서 돌아"라고 정했습니다(native job을 태그 release에 그대로 둠, `docs/acknowledge/2026-12-13-native-review-session-instructions.md`). 2026-12-13에 태그 release에서 서명·공증 secret이 없으면 job이 실패하게 했고, secret을 필요한 step의 `env`로만 주도록 고쳤습니다.
- release 빌드는 strip되어 프로파일링할 수 없습니다. 31-B4 측정에서 기호가 필요하면 루트의 `[profile.profiling]`과 같은 형태의 native 프로필을 더합니다.
- hardened runtime 아래의 실제 동작(창, 미리보기, PTY, 알림, 관리자 권한 CLI 설치, JIT)은 사용자 실기입니다(체크시트 "뒤 단계" (다)).

## 기각된 대안

- 원본과 같은 `panic = "abort"`: 위 3번.
- 번들 도구(cargo-bundle 등) 도입: 새 의존이고, 필요한 것은 파일 몇 개의 배치와 `codesign` 호출뿐입니다.
- entitlement 없이 hardened runtime만: JavaScriptCore가 JIT 없이 돌아 TS 서비스가 느려집니다.
