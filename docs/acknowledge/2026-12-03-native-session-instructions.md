# 2026-12-03 세션의 사용자 지시

사용자가 이 세션에서 직접 쓴 지시를 그대로 적습니다. 적용 내용은 메인이 정리한 것입니다.

| 번호 | 사용자 문장 | 적용 |
| --- | --- | --- |
| 1 | "나의결정은 거의 필요없을거야 필요하다해도 이전 TS 버전의 TAIDE를 보고 확장할 미래의 여지가있다면 확장하는방향으로, 아니면 기능그대로의 결정을 하는편으로 너가 자동으로 진행해 사용자 테스트(실기)는 사용자가하고 피드백을줄것이며 나머지 기능은 전체 완성" | 설계·범위 결정은 원본 TS를 확인해 메인이 정합니다. 확장 여지가 있으면 확장 설계, 없으면 원본 그대로입니다. 실기는 사용자가 하고 결과를 줍니다. 실기가 필요 없는 남은 작업은 묻지 않고 끝까지 진행합니다 |
| 2 | "그럼일단 지금 4개도는거까지 포함해서 docs/ 를 완벽하게 이제 업데이트해놔 4개끝나면 멈출거고 시간이 지나서할거라서 말이야 혹은 다른쪽 usage가 남으면 다른하네스에서 돌릴거니까 그 하네스에서도 완벽하게 일정한 작업물낼수있도록 완벽한 docs/ 업데이트가되어야해" | 그때 실행 중이던 lane 4개(structure-a1, followups-4, gate-b5, gate-b7)를 끝까지 진행해 병합하고 멈춥니다. 새 lane은 시작하지 않습니다. `docs/`는 다른 실행 환경(하네스)이 이 문서들만 읽고 같은 방식으로 이어갈 수 있게 갱신합니다 |
| 3 | "계속진행해봐" (2026-12-03 22:50경. lane 4개의 병합·게이트·푸시·회수가 끝나고 메인이 release 검사와 문서 마감을 하던 중) | 마감(release 프로필 경계 검사 23회 통과 확인, `docs/HANDOFF.md`·`docs/PROCESS.md` 마감, 푸시)을 끝까지 진행했습니다. 이 문장이 2번의 "4개 끝나면 멈춤"을 풀고 다음 lane까지 시작하라는 뜻인지는 확인되지 않았습니다. 메인이 그렇게 해석해 clippy-native·remote-web-survey lane을 시작하려 했으나 실행 환경의 자동 승인 검사가 거절해 시작하지 않았고, 만든 빈 worktree와 브랜치는 지웠습니다. 새 lane 시작은 사용자의 명시적인 답을 받은 뒤에 합니다 |
| 4 | 메인의 질문 두 개에 대한 답(2026-12-03 23:10경, 선택형 질문). "다음 작업인 clippy 경고 정리 lane과 원격 브라우저 클라이언트 조사 lane을 지금 시작할까요?" → "지금 시작". "`cargo install cargo-audit`와 HWP fork(rhwp)의 상류 소스 내려받기를 실행해도 될까요?" → "둘 다 실행" | 2번의 "4개 끝나면 멈춤"은 풀렸습니다. clippy-native와 remote-web-survey lane을 시작했고, 끝나면 준비해 둔 followups-5, gate-b4 lane을 순서대로 이어서 실행합니다(질문의 선택지 설명에 적은 범위). `cargo-audit` 설치와 취약점 DB 대조, rhwp 상류 소스 내려받기와 대조를 메인이 실행합니다. 코드와 Cargo 파일은 이 두 확인 때문에 바꾸지 않습니다 |
| 5 | 메인의 질문에 대한 답(2026-12-03 23:20경, 선택형 질문). "취약점 DB 대조 결과 native 앱에 닿는 것은 TLS 쪽 advisory 4건입니다. Cargo.lock만 바뀌는 patch 갱신으로 닫힙니다. 어디까지 갱신할까요?" → "patch로 닫히는 것 모두" | lockfile 4개(루트, app, ui, terminal)에서 rustls, rustls-webpki, webpki-roots, url, libz-sys, quinn-proto, quinn-udp, cookie를 `cargo update -p`로 올렸습니다. Cargo.toml은 바꾸지 않았습니다(native 앱이 `=`로 고정한 url·pulldown-cmark·zip·calamine은 그대로). 허락 범위는 이 patch 갱신까지이고, major·minor 변경이나 Cargo.toml 변경은 다시 묻습니다 |
| 6 | "계속진행해봐" (2026-12-04 00:20경, remote-web-survey lane이 끝나 병합하던 중) | 조사 lane 병합·푸시·회수를 끝냈습니다. 같은 시각 clippy-native lane의 작업자 실행이 주간 사용 한도(재설정 2026-12-08 10:00 KST)에 걸려 멈췄으므로, 메인이 할 수 있는 일(멈춘 lane의 상태 확인과 기록, 사양의 설계 결정 채택, 사용자 결정 정리)을 진행했습니다. 작업자 실행은 한도가 풀리거나 다른 실행 환경으로 옮긴 뒤 이어갑니다 |
| 7 | 메인의 질문 네 개에 대한 답(2026-12-04 00:50경, 선택형 질문). (1) "동결된 native/taide-remote-web의 소스·Cargo.toml·lockfile을 바꾸고 wasm-bindgen CLI 0.2.129를 한 번 설치해야 합니다. 동결을 풀고 진행해도 될까요?" → "해제하고 진행". (2) "beta를 원격 접속 없이 먼저 시작할까요?" → "원격 없이 먼저 시작". (3) "재배포할 수 있는 글꼴 중 어떤 것을 넣을까요?" → "Noto Sans KR + JP". (4) "editor crate의 검사용 의존성 serde_json 추가와 UI crate 검사 대상 2개의 required-features 추가를 허용할까요?" → "둘 다 허용" | remote-web 동결을 풀었습니다(2026-10-06 동결 결정과 "동결된 소스를 바꾸지 마" 지시가 이 답으로 바뀜). 범위는 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`의 lane A~I와 7.2절 표의 Cargo 변경, wasm-bindgen CLI 설치(네트워크 1회), 글꼴 파일 받기입니다. beta(배치 32-4)는 원격 접속 없이 시작합니다. Cargo 변경 두 가지는 clippy-native lane의 마지막 묶음 지시에 넣었습니다. 그 밖의 새 외부 의존이나 Cargo 변경은 다시 묻습니다 |
| 8 | "이번레인까지만해놔봐 그리고 그어떤 harness 와 model이와도 균일한 품질을낼수있도록 docs/ 와 가이드문서를 제대로 작성해놔" (2026-12-04 03:20경, clippy-native lane을 재개해 실행 중일 때) | 실행 중인 clippy-native lane만 끝내 병합하고 멈춥니다. 준비해 둔 followups-5, gate-b4, 원격 클라이언트 lane(`rw-*`)은 시작하지 않습니다(4번의 "이어서 실행" 범위가 이 지시로 줄어듦). 운영 가이드 `docs/GUIDE.md`를 새로 썼습니다: 역할과 모델 선택 기준, 바뀌지 않는 규칙과 허락 범위, lane 절차, 결과를 받아들이는 기준, 지시문 쓰는 법, 결정하는 법, 문서를 고치는 때, 막혔을 때, 체크리스트. lane 결과의 기계 확인 script(`docs/utils/2026-12-04-native-lane-acceptance.sh`)를 더했고, 원격 lane 지시문에서 공통 규칙과 어긋나던 문장(동결, Cargo, 네트워크)을 lane별 규칙으로 바꿨습니다 |

## 2번 지시를 문서에 반영한 방식

- 진입점은 `docs/HANDOFF.md` 하나입니다. 현재 상태, 진행 중인 것의 정확한 위치, 다음 작업 순서, 규칙을 그 문서에 둡니다.
- lane 실행은 특정 도구에 묶이지 않게 했습니다. lane마다 지시문 원본(`docs/utils/2026-12-03-native-lanes/<lane>.json`)과, 작업자에게 그대로 줄 수 있는 지시문 전문(`docs/utils/2026-12-03-native-lanes/prompts/<lane>.md`)을 함께 둡니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.
- 아직 시작하지 않은 다음 lane 두 개(clippy-native, remote-web-survey)도 지시문을 미리 써 두었습니다.

## 그대로 유지되는 것

- 2026-12-01 사용자 결정 8건(`docs/acknowledge/2026-12-01-native-user-decisions.md`)과 workflow 정책(`docs/acknowledge/2026-11-30-native-workflow-policy.md`).
- 에이전트는 GUI를 띄우지 않고 합성 OS 입력을 보내지 않습니다. `.env`·`secrets/`·키 파일을 읽지도 쓰지도 출력하지도 않습니다.
- 배치 32·33은 진입 조건(배치 31 게이트, 사용자 실기 결과, beta 안정화)이 채워진 뒤에만 시작합니다.
