# rw-entry lane, 묶음 A4: 브라우저 실기 확인

> 작성일: 2026-12-04 · lane `rw-entry`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`, 브랜치 `lane/rw-entry`, 기준 커밋 `9714b8d9`) · 대상 ID `remote-web-A4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1·7.4절
> 범위: A1~A3의 제품 웹 진입점과 번들을 실제 브라우저에서 확인합니다. 셸 화면(B1)과 글꼴(B3)은 각자의 lane 실기 항목입니다. 에이전트는 GUI·브라우저를 띄우지 않았고, 이 문서는 사용자가 실행할 체크리스트입니다.
> 상태: 미실행(실기 0/5). A1~A3의 lane 자동 검사는 통과했지만, A3 QA 7·8절의 미실행 항목(remote-assets exit 19, verify-contents 실패 경로, 앱 전체 검사)은 남아 있습니다. 이 문서의 항목을 사용자가 확인하면 A4와 `remote-entry-4` 행의 판정을 바꿉니다.

## 1. 준비

1. 격리 디렉터리를 만듭니다: `/private/tmp/taide-a4/target`, `/private/tmp/taide-a4/data`.
2. wasm-bindgen CLI 0.2.129를 빌드 디렉터리 아래에 설치합니다(네트워크 1회):
   `cargo install wasm-bindgen-cli --version =0.2.129 --locked --root /private/tmp/taide-a4/target/tools/wasm-bindgen-0.2.129`
3. 번들을 만듭니다(worktree 루트에서 실행):
   `bun /Users/hyunseokbyun/development/TAIDE-lanes/rw-entry/scripts/package-native.ts --target-dir /private/tmp/taide-a4/target`
   - 이 단계는 release 앱·CLI 빌드, `remote-public` 생성, ad-hoc 서명, `codesign --verify --deep --strict`, `remote-public/bundle-manifest.json`과 파일 존재 검사를 합니다.
   - `--target-dir`은 cargo 산출물과 A2 자산 위치만 바꿉니다. 번들 위치는 `package-native.ts`의 `BUNDLE_PATH` 상수로 고정되어 있습니다.
4. 앱을 실행합니다(`--data-dir`가 첫 인자):
   `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry/experiments/native-shell-spike/target/native-bundle/TAIDE.app/Contents/MacOS/TAIDE --data-dir /private/tmp/taide-a4/data`
   - main 저장소에서 `package-native.ts`를 실행했다면 같은 경로의 `experiments/native-shell-spike/target/native-bundle/TAIDE.app`을 씁니다.
   - 개발 빌드로 확인하려면 `cargo build` 뒤 실행 파일 옆에 `remote-public/`을 두고 같은 `--data-dir`로 실행합니다.

## 2. 브라우저 확인

1. 앱 설정에서 원격 접속을 켜고 접속 링크를 만듭니다. 링크를 같은 Mac의 브라우저에서 엽니다(loopback, 평문 HTTP).
2. 브라우저 개발자 도구 콘솔을 엽니다.
3. 아래 항목을 확인하고 결과를 적습니다.

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| A4-1 | 링크를 열고 콘솔을 봄 | CSP 위반이 없고 wasm이 컴파일·시작됨. `script-src 'self' 'wasm-unsafe-eval'` 아래에서 `wasm-unsafe-eval` 차단 오류가 없음 | 사양 2.3절 1번, 7.4절 1번, A3 QA | 미실행 |
| A4-2 | 부트 splash를 봄 | 검은 배경·SVG·`TAIDE`가 보이고, 테마·로케일 응답이 적용된 뒤 150ms 전환으로 splash가 걷힘. 그 뒤 A1 canvas(빈 화면)가 보임 | A1 QA, 원본 `index.html`·provider 시점 | 미실행 |
| A4-3 | 그래픽 백엔드를 확인 | 평문 HTTP에서 WebGL2로 동작하고, 콘솔에 WebGPU/secure context 오류가 없음. WebGPU가 없으면 WebGL2 대체가 실제로 그려짐 | 사양 7.4절 2번, `egui-wgpu` setup | 미실행 |
| A4-4 | 세션을 끊고 다시 연결(선택) | 4001 만료는 로그인 화면으로 이동하고, 일반 끊김은 재연결 뒤 화면이 복구됨 | 사양 7.4절 6번, `browser.rs` | 미실행(선택) |
| A4-5 | 첫 로드 시간과 크기를 기록 | wasm 13,472,779 bytes, 자산 합계 13,632,260 bytes(4 files)가 64MiB 상한 안. 첫 로드 시간을 초 단위로 기록 | 사양 7.4절 8번, A2 QA | 미실행 |

## 3. 결과 기록

- 통과/실패/차이를 위 표의 결과 칸에 적고, 실패면 콘솔 오류·스크린샷·재현 순서를 남깁니다.
- 실패가 코드 결함이면 해당 묶음(A1~A3)으로 돌아가 고친 뒤 이 문서를 갱신합니다.
- 브라우저·Safari·휴대폰 등 지원 범위는 사용자가 정합니다(사양 7.4절 1·7번).
- A4가 통과하면 기능표 `remote-entry-4` 행을 complete로 바꾸고, A1~A3 행의 남은 실기 항목을 정리합니다.

## 4. 테스트 부채

- 에이전트 환경에서는 GUI·브라우저를 띄우지 않으므로 A4-1~A4-3은 자동 검사로 대체하지 않았습니다.
- A3의 `remote-assets` exit 19와 `verify-contents` manifest 누락 실패 경로는 아직 실행하지 않았습니다(성공 경로와 코드 검토만). 앱 전체 테스트는 메인 병합 게이트가 실행합니다. A3 QA 7절의 Prettier 미실행은 메인이 `scripts/package-native.ts`를 Prettier로 확인했습니다.
- 번들 실행은 `wasm-bindgen` CLI 설치(네트워크 1회)와 release 빌드가 필요합니다. CI에 이 설치 단계를 넣을지는 배치 33에서 정합니다.
- 4001·재연결 실기(A4-4)는 2026-10-05 검사용 서버에서만 확인된 상태입니다.
