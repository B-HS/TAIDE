# 에이전트가 GUI 없이 실행한 허락 항목 확인 (2026-12-01)

근거: 사용자 결정 2번 "전부 허용"(`docs/acknowledge/2026-12-01-native-user-decisions.md`), 실기 체크시트의 "에이전트 명령 표"(`docs/quality-assurance/2026-12-01-native-manual-checksheet.md`). GUI 조작이 필요한 확인은 사용자가 체크시트로 합니다.

## 1. 실행한 것 (2026-12-01 12시대, 메인 세션)

| 표 번호 | 허락 항목 | 명령 | 결과 | 남은 것 |
| --- | --- | --- | --- | --- |
| 1 | P01 | 앱과 같은 `osascript` 스크립트·인자로 알림 1건 전송(`TAIDE checksheet` / `synthetic notification`) | 종료 코드 0 | 알림 센터에 실제로 보였는지와 발신자 이름은 사용자 확인(체크시트 I-3) |
| 3 | P03·P06 | `ls -l /usr/local/bin/taide` | `/Applications/TAIDE.app/Contents/MacOS/taide-cli`를 가리키는 symlink(root 소유, 8월 29일) | 설치·해제 실기는 서명 번들 준비 뒤(체크시트 "뒤 단계" (다)) |
| 10 | P11 | taplo 0.10.0 `taplo-darwin-aarch64.gz` 내려받기 뒤 `shasum -a 256` | `713734314c3e71894b9e77513c5349835eefbd52908445a0d73b0c7dc469347d`, `crates/taide-lsp/resources/lsp-servers.json`의 값과 같음. 내려받은 파일은 지움 | 앱 안 설치 흐름은 체크시트 J-1 |
| 11 | P11 | `curl`로 `https://api.github.com/` 상태 코드 | 200(토큰 없이 연결만 확인) | gist 연결·업로드는 체크시트 J-10 이후 |

## 2. 사용자 실기와 함께 실행할 것

표 번호 4(홈 hook 파일 백업·diff, K-11 전후), 5(격리 서비스명 Keychain 속성 조회, J절·K-18 뒤), 7(합성 저장소 조회, L절 뒤), 8(IDE lockfile 이름 조회, K절 중·뒤), 9(loopback 서버 403·401, M-1 뒤 앱이 켜진 동안), 12(클립보드 조회, 선택)는 사용자의 해당 절 실기 전후에만 의미가 있습니다. 사용자가 그 절을 시작하거나 끝냈다고 알려 주면 실행합니다.

표 번호 2(시스템 설정 알림 패널 열기)는 화면 확인이 목적이라 사용자 I-7에 맡깁니다. 표 번호 6(실제 데이터의 `agentHooksEnabled` 조회와 백업)은 shell-15 병합 뒤 "뒤 단계" (가)에서 사용자 확인을 받고 실행합니다.

## 3. 하지 않은 것

- 휴지통 조회·정리(사용자 결정 7번으로 종결).
- GUI 실행과 합성 입력(사용자 결정 1번).
