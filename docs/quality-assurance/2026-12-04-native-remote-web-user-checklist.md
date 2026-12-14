# 원격 브라우저 클라이언트 사용자 실기 통합 체크리스트

> 2026-12-14 사용자 결정으로 폐기(`docs/acknowledge/2026-12-14-native-remote-removal.md`). native 원격 접속 기능과 `native/taide-remote-web`을 지웠으므로 이 체크리스트는 실행하지 않습니다. 본문은 기록으로 둡니다.

- 날짜: 2026-12-04
- 범위: 에이전트가 GUI·브라우저를 띄우지 않아 사용자가 직접 확인해야 하는 항목의 입구입니다. 항목별 상세 근거와 자동 검사 결과는 각 lane QA 문서에 있습니다.
- 사용법: 번들·앱 실행은 `docs/quality-assurance/2026-12-04-native-lane-rw-entry-a4.md` 1절을 그대로 따릅니다. 아래 표의 결과 칸에 통과/실패/차이를 적고, 실패면 콘솔 오류·재현 순서를 남깁니다.

## 1. 진입·공통 셸

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-1 | 접속 링크를 열고 콘솔을 봄 | CSP 위반 없이 wasm이 시작되고 부트 splash가 걷힘 | A4, `2026-12-04-native-lane-rw-entry-a4.md` | 미실행 |
| U-2 | 한국어·일본어·codicon이 보이는지 확인 | UI 글자가 네모가 아니고 아이콘이 그려짐 | B3, `2026-12-04-native-lane-rw-base-b3.md` | 미실행 |
| U-3 | 세션을 끊고 다시 연결 | 일반 끊김은 화면이 복구되고 4001은 로그인으로 이동 | B4, `2026-12-04-native-lane-rw-base-b4.md` | 미실행 |
| U-4 | 경로 복사·외부 URL 열기 | 클립보드에 들어가고 실패 시 `common.copyFailed` toast | B4 | 미실행 |
| U-5 | 프로젝트 그룹·표시 대화상자, 경로로 열기, 환영·닫기 확인 | 대화상자가 원본과 같은 시점에 닫히고 서버 거부가 오류로 보임 | C1~C2, `2026-12-04-native-lane-rw-shell-c*.md` | 미실행 |
| U-6 | 상태바 시스템 사용량과 zen 모드 | 3초 폴링·breakdown 상세가 보이고 zen에서 숨김 | C3 | 미실행 |
| U-7 | 명령 팔레트·키바인딩 | 지원 9개 명령만 활성, 미지원 14개 비활성, 키맵 dispatch | C4 | 미실행 |

## 2. 탐색기·검색

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-E1 | 트리 펼침·접기·선택·새로고침·reveal | `tree_*` 명령이 동작하고 fs 변경이 반영됨 | E1, `2026-12-04-native-lane-rw-explorer-search-e1.md` | 미실행 |
| U-E2 | 새 파일·폴더, 이름 변경, 삭제 확인, 복사·붙여넣기 | 파일이 실제로 바뀌고 layout path change가 적용됨. 삭제는 확인 대화상자 | E2, `…-e2.md` | 미실행 |
| U-E3 | 검색 패널 열기, 검색·바꾸기·취소 | `search_run` 채널 결과·바꾸기·취소가 동작하고 검색 중 UI가 멈추지 않음 | E3, `…-e3.md` | 미실행 |
| U-E4 | 퀵 오픈(`search_list_files`)·보조 검색 | 파일 목록과 보조 창 검색이 동작 | E3 잔여 | 미실행 |
| U-E5 | Git 장식·심볼 아웃라인 | 파일 색·배지와 아웃라인이 실제 Git/심볼과 일치 | E1/E3 partial | 미실행 |

## 3. 편집기

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-D1 | 미니맵·sticky scroll·접기·괄호 표시, 찾기 | 원본과 같은 표시·찾기 시간 초과 없음 | D1, `2026-12-04-native-lane-rw-editor-d1.md` | 미실행 |
| U-D2 | untitled 생성·표시·미러 500ms·view state·prune | 탭 내용이 보이고 끊겨도 초안이 복원됨 | D2 | 미실행 |
| U-D3 | Rust/TS 파일 구문 강조 | 토큰 색이 데스크톱과 같고 플러그인 문법은 미지원 | D3 | 미실행 |
| U-D4 | LSP 진단·didChange·정의 이동·완성 | 편집 뒤 진단이 갱신되고 F12/⌘클릭·완성 후보가 동작 | D4, `…-d4.md` | 미실행 |
| U-D5 | AI ghost·Tab 수락·Escape 취소, Cmd/Ctrl+I 인라인 편집 | ghost·수락·취소가 동작하고 인라인 편집은 loading·preview·수락/취소가 됨. 늦은 응답은 무시 | D5, `…-d5.md` | 미실행 |
| U-D6 | IME 입력 | 한글·일본어 조합이 깨지지 않음 | D1/D5 | 미실행 |

## 4. Git

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-F1 | 변경 목록·스테이징(선택 줄 포함)·커밋·브랜치·stash·pull | 명령이 실제 Git에 반영되고 branch 표시가 갱신됨 | F1/F2C, `…-f1.md`·`…-f2.md` | 미실행 |
| U-F2 | 그래프·기록·diff·hunk stage·revert·tag·커밋 diff·AI 커밋 메시지 | 그래프·diff가 보이고 hunk stage/revert/tag·커밋 파일 diff·AI 메시지가 동작 | F2, `…-f2.md` | 미실행 |
| U-F3 | 충돌·blame·Claude diff·AI 커밋 메시지 | 원본과 같은 화면·동작. 일부는 F2 잔여 | F2 잔여 | 미실행 |

## 5. 미리보기

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-I1 | PNG/JPG/GIF/WebP/SVG | 이미지·SVG가 표시되고 큰 파일도 멈추지 않음 | I1, `2026-12-04-native-lane-rw-preview-i1.md` | 미실행 |
| U-I2 | mp4/webm/mov, mp3/wav/flac, HTML | 재생·seek·Range, HTML srcdoc CSP·상대 자원 | I2, `…-i2.md` | 미실행 |
| U-I3 | xlsx/xls/csv 첫 시트, pptx 슬라이드, hwp 텍스트 | 그리드·슬라이드·페이지 수/텍스트가 보임. ODP·HWP 렌더는 미지원 | I3, `…-i3.md` | 미실행 |
| U-I4 | PDF | 브라우저 내장 PDF 뷰어가 iframe에서 동작 | I4, `…-i4.md` | 미실행 |
| U-I5 | overlay 좌표·모달 가림 | DPR·zoom·split에서 좌표가 맞고 모달이 가려지지 않음 | I2 | 미실행 |

## 6. 터미널·에이전트

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-G1 | 터미널 탭 생성·입력·크기 변경·닫기 | 셸이 뜨고 입력·resize·종료가 동작 | G2, `2026-12-04-native-lane-rw-terminal-agent-g2.md` | 미실행 |
| U-G2 | 재연결·attach 실패·spawn 중 닫기 | 재부착되고 실패가 반복되지 않으며 고아 셸이 없음 | G2/G2 수정 | 미실행 |
| U-G3 | 에이전트 배지·hook 설치/해제·detect_tasks·IDE diff/save | 배지·작업 목록이 갱신되고 hook·IDE diff/save 요청이 동작 | G3, `…-g3.md` | 미실행 |
| U-G4 | 링크 해석·선택·스크롤 | 터미널 링크·선택·스크롤이 동작 | G2 잔여 | 미실행 |

## 7. 설정

| # | 조작 | 기대 결과 | 근거 | 결과 |
| --- | --- | --- | --- | --- |
| U-H1 | HOSTED 5섹션(LSP·AI·Plugins·Sync·Remote), Performance 숨김 | 원격 데이터가 보이고 거부는 오류 toast | H1, `2026-12-04-native-lane-rw-settings-h1.md` | 미실행 |
| U-H2 | 재연결 뒤 설정 재조회 | 값이 최신으로 갱신됨 | H1 잔여 | 미실행 |

## 8. 성능·서명·배포

- 31-B4 release 측정·판정: `docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md`의 절차로 native-latency 3회·snapshot/log 7회를 모아 `bun docs/utils/2026-12-04-native-gate-b4-verdict.ts`로 판정합니다.
- 서명·공증: `release.yml`의 `native` job이 기존 secrets로 Developer ID 서명·`notarytool` 공증·staple을 수행하고 `TAIDE-native.zip`을 올립니다. 사용자는 secrets와 태그 release만 확인합니다. `LSMinimumSystemVersion` 11.0은 `docs/acknowledge/2026-12-03-native-release-bundle.md`를 따릅니다.
- beta 진입: 원격 접속 없이 시작하기로 한 결정(`docs/acknowledge/2026-12-04-native-remote-web-decisions.md`)에 따라 beta 조건을 확인합니다.
- D8 PDF: (가) iframe이 실패하면 (나) PDF 렌더 crate와 (다) 미지원 표시 중 사용자가 고릅니다.
