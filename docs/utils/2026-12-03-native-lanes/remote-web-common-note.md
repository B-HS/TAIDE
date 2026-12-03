# 원격 브라우저 클라이언트 lane 의 공통 배경 (2026-12-04, 아래 경로는 이 lane worktree 기준 상대 경로)

원격 접속의 브라우저 클라이언트(native/taide-remote-web, egui·Wasm)를 원본 TS 원격 화면과 같게 완성하는 작업입니다. 사양은 docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 이고, 이 lane 의 묶음은 그 문서 6.1절 표의 행입니다. 일을 시작하기 전에 사양의 0절(요약), 자기 묶음이 가리키는 절, 6.1절의 공통 검사, 6.2절(같은 파일을 고치는 묶음), 7.2절(Cargo.lock 변화와 갱신 절차), 7.3절(UI crate 공개 API 변경이 데스크톱에 주는 영향)을 읽습니다.

## 사용자 결정 (2026-12-04, docs/acknowledge/2026-12-04-native-remote-web-decisions.md)

- native/taide-remote-web 의 동결을 풉니다. 이 crate 의 소스, Cargo.toml, lockfile(remote-web lock 과 tests/browser-probe lock)을 바꿔도 됩니다. Cargo 변경은 사양 7.2절 표에 적힌 것만 하고, 그 밖의 새 외부 의존이 필요해지면 구현하지 말고 needsUserDecision 으로 올립니다.
- beta 는 원격 접속 없이 먼저 시작합니다. 이 작업은 TS 제거(배치 33)의 선행 조건입니다.
- 브라우저에 넣을 CJK 글꼴은 Noto Sans KR 과 Noto Sans JP(SIL OFL 1.1)입니다. 글꼴 파일은 공식 배포처에서 받고, 받은 URL·버전·SHA-256·라이선스 전문 파일을 저장소에 기록합니다(THIRD_PARTY_LICENSES.md 갱신 포함).
- wasm-bindgen CLI 0.2.129 설치(네트워크 1회)를 허용합니다. 설치 위치는 빌드 디렉터리 아래이고 저장소 lock 에 새 crate 를 넣지 않습니다(사양 5.2절 A).

## 메인 채택 결정

- D3: 제품 진입점은 crate 안의 feature web-entry 입니다.
- D4: 앱 crate 의 순수 UI 위젯을 taide-native-ui(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 같은 위젯을 씁니다. 원격 전용 화면을 따로 만들지 않습니다.
- D6: 구문 강조는 remote-web 이 taide-native-syntax 를 직접 의존합니다.
- D7: 터미널은 taide-native-terminal 을 에뮬레이터와 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다.
- D9: 원격 설정 화면은 원본처럼 Performance section 만 숨깁니다.
- D10: 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md) 끝의 "원격 브라우저 클라이언트" 절에 자기 영역 표가 있으면 묶음마다 행을 더합니다. 절이 아직 없으면 기능표를 고치지 말고 QA 문서에 행 초안을 적습니다(메인이 병합 때 옮김). 데스크톱 행의 판정과 상단 합계 표는 건드리지 않습니다.
- D11: 브라우저 실기가 필요한 확인은 자동 검사로 대신하지 않고 QA 문서에 사용자 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- CSP: 원격 페이지의 script-src 에 'wasm-unsafe-eval' 을 더하는 것을 기본 가정으로 합니다. 실제 브라우저 확인은 실기 항목입니다.

## 규칙

- 원본 TS 원격 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본이 원격에서 숨기거나 막는 것(사양 1.4·1.5절)은 native 원격에서도 숨기거나 막습니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 항목마다 원본 코드로 동작을 먼저 확인하고, 실패 검사 → 구현 → 검사 통과 순서로 합니다. 새 검사는 구현 전에 실패하는 것을 실제로 실행해 확인하고 그 출력을 QA 에 적습니다.
- 검사 기대값을 구현에 맞춰 조작하지 않습니다. #[allow]·#[expect]·#[ignore], 제한 시간 늘리기를 쓰지 않습니다. 병합 게이트에 clippy 단계가 있으면 새 코드가 cargo clippy --all-targets --no-deps -- -D warnings 를 깨지 않게 합니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 의 위젯을 옮기거나 host 게이트를 푼 뒤에는 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 고치기 전과 같은 수로 통과해야 합니다. 고치기 전 통과 수를 먼저 기록합니다.
- Cargo.toml 의 의존을 바꾼 묶음은 사양 7.2절의 절차(--locked 없이 --offline 으로 lock 갱신 → git diff 로 바뀐 줄 확인 → --locked 검사)를 따르고 lock diff 를 QA 에 적습니다. vendored fork(native/vendor)는 사양이 가리키는 경우가 아니면 바꾸지 않습니다.
- 네트워크는 쓰지 않습니다. 예외는 사용자 결정에 적힌 두 가지(wasm-bindgen CLI 설치, 글꼴 파일 받기)이고 해당 묶음에서만 씁니다.
- GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통, /Applications·/usr/local/bin 쓰기, experiments/native-shell-spike/package-spike.sh 실행을 하지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 보조 script 는 저장소 루트를 script 위치(import.meta.dirname) 기준으로 계산합니다. lane worktree 절대 경로를 넣지 않습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않고, 브라우저에서 확인하지 못한 것은 "미확인(실기)"으로 적습니다. 한 묶음에서 다 못 하면 남은 것을 unresolved 에 적고 다음 묶음을 깨진 상태로 시작하지 않습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다(원본 근거, 구현, 실패 검사 → 통과 기록, lock diff, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채).
