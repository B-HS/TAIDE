# 정식 출시 전 화면 원본 대조 (2026-12-22)

원본(v0.3.0, `old-taide`)과 native의 주요 화면을 두 가지 방법으로 비교한 결과입니다. 고치는 일은 lane `fix-desktop-25`~`32`가 합니다.

- 1단계, 코드 대조: `docs/utils/2026-12-22-native-screen-parity-audit.js`(`wf_eb8ede27-b55`). opus·xhigh가 영역별로 양쪽 코드의 값을 대조하고 sonnet·xhigh가 하나씩 반증했습니다. 읽기 전용입니다.
- 2단계, 캡처 비교: 원본을 실행용 worktree에서 띄워 script로 조종해 찍고, native는 창 없이 그리는 드라이버로 같은 화면을 찍었습니다(1400x900, 배율 1, 양쪽 58장 안팎). 도구와 쓰는 법은 `docs/utils/2026-12-22-native-screen-driver/README.md`입니다.
- 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/2026-12-22-screen-parity.json`(값, 줄 번호, 판정 근거). lane별로 나눈 것은 같은 폴더의 `fix-desktop-<번호>-<묶음>.md`입니다.

## 1. 코드 대조 결과

| 영역 | 찾은 차이 | 확인 | 반박 | 미정 | 확인된 것의 두드러짐(높음 / 중간 / 낮음) |
| --- | --: | --: | --: | --: | --- |
| 셸 | 32 | 30 | 1 | 1 | 1 / 9 / 20 |
| 설정과 편집 화면 | 41 | 39 | 2 | 0 | 2 / 15 / 22 |
| 사이드바 패널 | 23 | 22 | 0 | 1 | 3 / 4 / 15 |
| Git | 18 | 17 | 1 | 0 | 1 / 6 / 10 |
| 터미널과 미리보기 | 27 | 24 | 0 | 3 | 4 / 8 / 12 |
| 편집기 | 실패 | | | | 읽은 양이 너무 많아 답을 내지 못함. 셋으로 나눠 다시 함(`docs/utils/2026-12-22-native-editor-parity-audit.js`) |

검증자가 새로 찾은 것이 7건입니다(편집기 4, Git 1, 셸 1, 미리보기 1). 반박된 4건은 `settings-16`, `settings-40`, `shell-21`(이미 일부러 다르게 둔 것), `git-14`(원본도 같음)입니다. 미정 5건은 캡처나 구현 단계에서 판정합니다.

## 2. 캡처 비교에서 메인이 찾은 것

코드 대조가 놓친 것입니다. 같은 크기의 캡처를 겹치거나 확대해 쟀습니다.

| 찾은 것 | 잰 값 | 원인과 맡은 lane |
| --- | --- | --- |
| TypeScript 문제가 하나도 나오지 않음 | 원본은 오류 1·힌트 1, native는 60초를 기다려도 0 | LSP initialize에 `textDocument.publishDiagnostics`가 없어 vtsls가 진단을 만들지 않음. `fix-desktop-25`. 출시를 막는 항목 |
| 어두운 테마의 모든 글자가 원본보다 굵고 밝음 | 같은 글자의 잉크 양이 원본의 1.27~1.33배(9곳, 평균 1.29) | egui 기본값 `FontColorTransferFunction::DARK_MODE_DEFAULT`. `Off`로 두면 0.97~1.05배(평균 1.02). hinting을 함께 끄면 편집기 글자가 더 멀어져 그대로 둠. `fix-desktop-26` |
| 버튼 글자가 상자 가운데보다 위 | 삭제 대화상자의 '취소'가 1.75px 위 | epaint가 줄 높이의 남는 부분을 글자 아래에만 둠(CSS는 위아래 반씩). `fix-desktop-26`이 공용 도우미를 만들고 다른 lane이 적용 |
| 비활성 버튼의 글자가 옅음(커밋 버튼) | | 원본은 버튼 전체를 합성한 뒤 반투명, native는 겹칠 때마다 반투명. `fix-desktop-26` |
| 마우스로 연 대화상자의 첫 단추에 초점 테두리 | 59, 64 캡처 | 원본은 `:focus-visible`. `fix-desktop-26` |
| 프로세스 사용량 창의 이름 열이 가운데 정렬 | 원본은 왼쪽 정렬 | `fix-desktop-26` |
| 프로젝트 표시 창의 라디오 모양, '미리보기' 이름의 세로 위치 | 이름 y 342 대 331 | `fix-desktop-26` |
| 편집기 찾기 창의 위치·모서리·입력 글자 정렬 | 약 120px 오른쪽, 8px 아래, 입력 글자가 위에 붙음 | `fix-desktop-32`(편집기 재대조에서 값을 확정) |
| 편집기 본문의 첫 줄 | y 109 대 107 | `fix-desktop-32` |
| 설정 화면이 아래로 갈수록 위로 밀림 | 첫 제목 6px, 다섯 번째 카드 15px | 줄 높이와 간격(settings-13 등). `fix-desktop-28` |
| Git 패널의 커밋 버튼과 그 아래 | 5px 위 | git-12. `fix-desktop-30` |

결함으로 보지 않는 것: 원본의 배율 1 글자 폭 반올림(편집기 13px 글자 8.0 대 7.83), 모니터 색 프로필 때문에 색이 1~2단계 다른 것, script로 조종해 원본에 hover가 적용되지 않은 것, 열린 탭과 숫자처럼 상태가 다른 것.

## 3. 나눈 lane

| lane | 묶음 | 맡은 것 | 순서 |
| --- | --- | --- | --- |
| `fix-desktop-25` | client-capabilities | LSP 능력 선언 | 1차 |
| `fix-desktop-26` | foundation, common | 글자 농도, 줄 상자, 버튼·대화상자·메뉴·toast·상태바 부품 | 1차(다른 화면 lane의 토대) |
| `fix-desktop-29` | image | 큰 이미지, 긴 움직이는 그림, 배율에 맞춘 SVG·HWP | 1차 |
| 편집기 재대조 | 본문, 표시와 스크롤, 떠 있는 위젯 | 읽기 전용 대조 | 1차 |
| `fix-desktop-27` | shell | 제목 줄, 탭 줄, rail, 사이드바 틀, 환영 화면 | 2차 |
| `fix-desktop-28` | settings, editors | 설정 화면, 단축키·테마·스니펫 편집기 | 2차 |
| `fix-desktop-30` | sidebar, git | 탐색기, 검색, outline, Problems, Git, diff | 2차 |
| `fix-desktop-31` | surfaces, terminal | 마크다운·시트·PDF 등 미리보기 화면, 터미널 본문 | 2차 |
| `fix-desktop-32` | editor | 편집기 재대조에서 나온 것 | 2차 |

2차 lane의 지시문은 1차가 병합된 뒤의 커밋을 기준으로 씁니다.

## 4. 메인이 정한 것

이유는 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 20절에 있습니다.

- 취향의 차이는 모두 원본을 따릅니다: diff 글꼴 고정(Menlo 12px), 창 크기를 바꿀 때 사이드바와 그래프의 비율 유지, 메뉴는 누르는 순간 열림, 메뉴와 팝오버의 여닫는 전환.
- 그대로 두는 것: 목록 행 hover 색의 150ms 전환 없음, rail 스크롤(원본은 넘치면 단추에 닿을 수 없음), 긴 경로의 줄임표(sidebarPanels-10), 메뉴 항목 아이콘 없음(사용자 결정).

## 5. 남은 한계

- 원본 캡처는 배율 1뿐입니다. 배율 2의 모양은 코드 값으로만 대조합니다.
- hover, 끌기, 여닫는 전환은 캡처로 비교하지 않았습니다.
- WKWebView로 그리는 HTML·비디오 미리보기, 신호등 단추, 네이티브 메뉴는 드라이버가 찍지 못합니다.
- 보지 못한 화면의 목록은 전문 JSON을 만든 workflow의 `notCovered`에 있었고, 주요한 것은 보조 창의 화면, toast의 쌓임 전환, 툴팁의 위치 계산, VoiceOver 순서입니다.
