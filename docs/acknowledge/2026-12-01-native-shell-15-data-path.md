# shell-15: 기본 데이터 경로, Keychain, 파일 로그, Tauri 앱과의 공존

> 최종 갱신일: 2026-12-01 · 대응 커밋: `86331e61`(shell-15 lane)

## 배경

native 앱은 `--data-dir <격리 경로>`가 있어야만 실행됐고 격리 Keychain 서비스명을 썼습니다. 기본 앱으로 전환하려면 기존 사용자 데이터를 이어받아야 합니다(shell-15, P05·P06). 사용자가 2026-12-01에 "Tauri와 같은 경로로 구현만"을 골랐고, `docs/handoff/native-completion/20-gates-31-33.md` 32-1의 나머지 결정은 메인이 원본을 확인해 정했습니다.

## 결정

1. 기본 데이터 경로(사용자 결정): `--data-dir`가 없으면 Tauri와 같은 `~/Library/Application Support/net.gumyo.taide`를 씁니다.
2. Keychain 서비스명(사용자 결정): 기본 경로 실행은 Tauri와 같은 `net.gumyo.taide`, `--data-dir` 실행은 격리 서비스명 `net.gumyo.taide.native-isolated`를 유지합니다.
3. `--data-dir`는 검사·개발용 선택 인자로 남깁니다. 첫 인자일 때만 받고, `--data-dir=값` 같은 변형은 실제 경로로 넘어가지 않게 거부합니다.
4. 파일 로그: 원본 `tauri-plugin-log`와 같은 위치·파일명·회전·형식(`~/Library/Logs/net.gumyo.taide/TAIDE.log`, 40,000바이트, `[날짜][시각][대상][수준] 문구`)으로 씁니다. `--data-dir` 실행은 `<data-dir>/logs/`에 씁니다. 외부 crate는 추가하지 않습니다.
5. 동시 실행 방지(확장 설계): 원본 `tauri-plugin-single-instance`의 macOS 소켓(`/tmp/net_gumyo_taide_si.sock`)을 같은 프로토콜로 씁니다. 먼저 켜진 앱이 나중 실행의 인자를 넘겨받고 나중 실행은 창 없이 끝납니다. native끼리의 중계 소켓(데이터 경로 해시)은 그대로 둡니다.
6. 파일 로그 수준: 원본처럼 Trace이되, 키 입력을 남기는 `egui_winit`과 프레임·터미널 에뮬레이터의 낮은 수준 기록은 Warn으로 낮춥니다.

## 이유

- 같은 경로와 서비스명을 쓰면 기존 데이터와 토큰을 재입력 없이 이어받고 Tauri로 되돌릴 때도 그대로 읽힙니다(`v0.3.0`과 schema 상수가 같고, native 전용 `native-window-state.json`과 `write_id` 키는 Tauri가 무시).
- 원본 소켓 프로토콜을 공유하면 Tauri 쪽을 고치지 않고도 두 앱이 같은 데이터를 동시에 열지 않습니다.
- `egui_winit`은 모든 키 입력을 Trace로 기록하므로 그대로 두면 토큰 입력란에 친 문자가 로그에 남습니다(리뷰에서 발견).

## 기각된 대안

- native 전용 새 경로로 복사 이관하고 토큰 재입력: 두 앱의 데이터가 갈립니다(사용자가 고르지 않음).
- 데이터 디렉터리 안 잠금 파일: Tauri 앱이 이 파일을 모르므로 Tauri가 나중에 뜨는 경우를 막지 못합니다.
- debug 빌드만 `net.gumyo.taide.dev`를 쓰기(원본 `tauri dev`와 같음): debug 빌드로 실기할 때 실제 데이터가 보이지 않습니다. 개발·검사 격리는 `--data-dir`가 맡습니다.

## 주의와 남은 것

- 이제 `--data-dir` 없이 실행 파일을 켜면 실제 사용자 데이터와 실제 Keychain을 씁니다. 검사·개발 실행은 `--data-dir`를 붙이거나 `./start.sh`를 씁니다.
- 실제 데이터 왕복, Tauri 공존, 로그의 형식과 비밀 값 검색은 사용자 실기입니다(체크시트 O절). 근거와 되돌리는 절차는 `docs/quality-assurance/2026-12-01-native-lane-shell-15-log-coexistence.md` 6·7·10절.
- 남는 틈: 두 앱이 거의 동시에 시작하면 둘 다 실행될 수 있고, 다른 macOS 사용자가 같은 `/tmp` 소켓을 잡으면 소켓 없이 실행됩니다(원본 플러그인과 같은 한계).
