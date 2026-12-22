# 실제 언어 서버와 셸로 눌러 본 기능 점검 (2026-12-23 새벽)

정식 출시 전에 메인이 창 없는 드라이버(`docs/utils/2026-12-22-native-screen-driver/`)로 실제 앱 코드(`edb2c057`)를 돌려 본 기록입니다. 가짜 서버와 단위 검사가 놓치는 것을 찾는 것이 목적입니다. 실제 `vtsls`, `rust-analyzer` 1.100.0, zsh, git, vim을 썼고, 표본 프로젝트의 개인 복사본에서만 고쳤습니다. 휴지통, 클립보드, 네트워크는 쓰지 않았습니다.

## 1. 찾은 결함

| 번호 | 증상 | 원인 | 출시를 막는가 | 맡은 lane |
| --- | --- | --- | --- | --- |
| S1 | TypeScript 화살표 함수(`export const f = () => …`)에서 정의로 이동(F12)하면 항상 "No definition found" | `native/taide-native-editor/src/symbol-locations.rs`의 `Target::is_valid`가 `targetSelectionRange`가 `targetRange` 안에 있어야 한다고 검사해 버림. vtsls는 이름(0:13~0:23)과 함수 본문(0:26~0:73)을 따로 보냄. Monaco에는 이 검사가 없음 | 예 | `fix-desktop-33` |
| S2 | 터미널에서 마우스로 끌어도 글자가 선택되지 않음(더블클릭과 전체 선택은 됨) | `terminal_surface.rs`의 `take_mouse`가 마우스 보고 모드가 아닐 때 매 프레임 `view.mouse = Mouse::default()`를 함. `Mode::default()`는 빈 값이 아니라 `SHOW_CURSOR \| LINE_WRAP \| …`라, 다음 프레임의 `register_mouse`가 모드가 바뀐 것으로 보고 `view.drag`를 지움 | 예 | `fix-desktop-31` |
| S3 | TypeScript 파일의 주석에서 띄어쓰기만 해도 문서 속 단어 목록이 뜨고, `Enter`를 누르면 줄바꿈 대신 첫 단어가 들어감(`// hello ` → `// hello alpha`) | 띄어쓰기는 vtsls의 trigger character이고 서버 응답은 0건인데, 단어 기반 제안으로 채워 띄움. Monaco는 trigger character로 시작한 요청에는 그 글자를 선언한 provider만 부름. 요청에 `context`(triggerKind, triggerCharacter)도 싣지 않음 | 예 | `fix-desktop-33` |
| S4 | 마우스를 움직이지 않고 글자를 입력하면 포인터 밑에 설명 창이 떠서 자동완성 목록과 서명 도움말을 가림. 키를 누르거나 누른 뒤에도 닫히지 않음 | Monaco는 마우스가 움직일 때만 hover를 시작하고, 키 입력과 마우스 누름에서 닫음(`contentHoverController.js`) | 예(타자마다 보임) | `fix-desktop-33` |
| S5 | 설명 창 아래에 빈 줄이 하나 더 있음 | vtsls의 내용은 `"\n\`\`\`typescript\n…\n\`\`\`\n"`. 코드 블록 뒤의 여백을 그대로 그림 | 아니요 | `fix-desktop-33` |
| S6 | CodeLens 글자가 보이지 않음 | 글자를 그린 뒤 편집기 배경을 칠함 | 예 | `fix-desktop-32` |
| S7 | Rust 타입 힌트가 나오지 않음 | 한 번만 요청하고 다시 묻지 않음 | 아니요 | `fix-desktop-33` |
| S8 | 참조 목록의 여러 줄 항목이 겹침 | 줄바꿈을 줄이지 않음 | 아니요 | `fix-desktop-33` |

S1과 S2는 기존 검사가 있었는데 놓쳤습니다. S1은 가짜 서버가 늘 규격에 맞는 범위를 보냈고, S2의 검사는 `select_pointer`만 직접 불러 앞뒤 프레임의 `register_mouse`와 `take_mouse`를 지나지 않았습니다.

## 2. 정상으로 확인한 것

| 영역 | 눌러 본 것 |
| --- | --- |
| 편집기 | `⌘D` 다중 커서와 입력, 줄 주석, `⌥↑↓` 줄 이동, 괄호·따옴표 자동 닫기, 들여쓰기, 찾기와 모두 바꾸기, 줄로 이동, 접기, 줄바꿈 토글, 끌기 선택, 실행 취소, 저장 |
| 언어 기능(vtsls) | 진단, hover 내용, 참조(하나면 바로 이동), F2 이름 바꾸기 적용, 빠른 수정 적용, 제안 거르기와 받아들이기, 서명 도움말 |
| 언어 기능(rust-analyzer) | 진단, 구현 목록 peek, semantic 색 |
| 탐색기와 탭 | 폴더째 새 파일 만들기(`made/nested.ts`), 탭 순서 바꾸기, 끌어서 분할, 닫기와 다시 열기, 빠른 열기 |
| 검색과 Git | 프로젝트 검색, 스테이지, 커밋, 변경 보기, 브랜치 목록, 스태시 적용 실패 안내 |
| 터미널 | 색·굵게·기울임·밑줄·반전, 한글과 일본어 폭, 더블클릭 선택, 전체 선택, 되돌려 보기, vim의 마우스 클릭과 한글 입력 |
| 설정과 복구 | 테마 변경과 저장, 실행 도중 강제 종료 뒤 분할·탭·저장하지 않은 편집 복원, 바깥에서 바뀐 파일의 안내 띠 |

## 3. 보지 못한 것

보조 창, 웹 뷰 미리보기(HTML·비디오), 네이티브 메뉴와 알림, 클립보드, 휴지통, 파일 끌어 놓기, 실제 한글 입력기의 조합 과정, 큰 파일의 체감 속도, AI 기능의 실제 응답은 이 방법으로 볼 수 없습니다.
