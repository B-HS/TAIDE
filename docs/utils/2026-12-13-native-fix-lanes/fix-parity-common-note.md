# 화면 원본 대조 수정 lane 의 공통 배경 (2026-12-22)

정식 출시 전에 native 앱의 화면을 원본 앱(v0.3.0)과 같게 맞춥니다. 사용자는 두 앱을 나란히 써 보며 작은 어긋남을 직접 짚어 왔고, 이번 출시본을 실사용하며 한 번에 확인합니다. 새 기능과 새 디자인은 만들지 않습니다.

- 요약과 방법: docs/quality-assurance/2026-12-22-native-screen-parity-audit.md
- 이 묶음이 고칠 차이의 전문: 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 처음에 끝까지 읽습니다. '검증자의 정정'이 있으면 수정 제안보다 그것을 따릅니다.
- 원본 코드: /Users/hyunseokbyun/development/TAIDE-lanes/old-taide (v0.3.0, 읽기 전용). 원본 라이브러리(Monaco, xterm, Radix 등) 소스: /Users/hyunseokbyun/development/TAIDE/node_modules (읽기 전용).

## 원본과 native 를 나란히 보는 도구

코드 대조만으로는 큰 차이를 놓쳤습니다(예: 프로세스 사용량 창의 이름이 가운데에 놓인 것, 찾기 창의 위치와 모양). 그래서 이 lane 은 캡처를 직접 보며 작업합니다. 아래 명령은 이 lane 에서 허용된 셸 명령입니다. 그 밖의 GUI 실행은 하지 않습니다.

- 원본 캡처: /Users/hyunseokbyun/development/TAIDE-lanes/parity/shots/old/<이름>.png (1400x900, 배율 1). Read 도구로 봅니다.
- native 캡처(이 lane 을 시작하기 전 상태): /Users/hyunseokbyun/development/TAIDE-lanes/parity/shots/native/<이름>.png. 옆의 <이름>.json 에 화면에 그려진 글자마다 text, rect(x, y, 폭, 높이), size, color 와 접근성 노드가 있습니다.
- native 다시 찍기: native 화면을 창 없이 그려 PNG 로 저장하는 실행 파일입니다. 사용자 데이터를 쓰지 않고 lane 전용 데이터 복사본을 매번 새로 만듭니다.
  1. 빌드: cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/parity/drivers/<lane>/Cargo.toml --offline --target-dir <이 lane 의 target>
  2. 시나리오 파일을 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/scenarios/ 에 Write 로 만듭니다. 이미 있는 화면은 docs/utils/2026-12-22-native-screen-driver/scenarios/ 의 파일을 베껴 필요한 단계만 남깁니다(파일마다 어느 캡처를 만드는지 그 폴더의 README.md 표에 있음).
  3. 실행: bash /Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-22-native-screen-driver/shot.sh /Users/hyunseokbyun/development/TAIDE-lanes/parity <lane> <이 lane 의 target> <시나리오 파일>
  4. 결과는 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/shots/<이름>.png 와 .json 입니다.
- 비교: python3 /Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-22-native-screen-driver/compare.py <원본 png> <native png> --box x0,y0,x1,y1 --spans --zoom 2 --out /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/compare/<이름>.png
  두 캡처의 같은 상자를 확대해 위아래(또는 좌우)로 붙인 그림을 만들고, 글자와 선이 있는 행·열의 좌표(rows, columns)와 잉크 양(ink)을 출력합니다. 그림은 Read 로 봅니다. 눈으로 볼 때는 화면 전체보다 200~600px 상자를 확대해서 봅니다.

읽을 때 주의할 것:
- 원본 캡처의 색은 모니터 색 프로필을 거쳐 조금 다릅니다(#1e1e2e 가 #1e1e2d, #89b4fa 가 더 연한 파랑). 색은 픽셀이 아니라 두 코드의 색 키로 비교합니다.
- 원본 캡처는 script 로 조종해 찍어서 CSS :hover 가 적용되지 않은 상태입니다. hover 모양의 차이는 캡처로 판단하지 않고 코드로 봅니다.
- 원본(배율 1)은 글자 폭을 정수로 반올림합니다(편집기 13px 글자가 8.0, native 는 7.83). 글자 폭 때문에 가로 위치가 조금씩 밀리는 것과 글자 가장자리 화소의 차이는 결함이 아닙니다.
- 열린 탭, 상태바 숫자, 스태시가 펼쳐진 것처럼 두 앱의 상태가 달라 생긴 차이는 결함이 아닙니다. 상태가 다른지 모양이 다른지 코드로 가립니다.
- 표본 프로젝트(/Users/hyunseokbyun/development/TAIDE-lanes/parity/sample)는 여러 lane 이 함께 읽습니다. 파일을 저장·이름 변경·삭제하거나 git 작업을 실행하는 단계를 시나리오에 넣지 않습니다(대화상자를 띄우고 취소하는 것까지만).
- 배율 2 의 선명도는 시나리오에 "scale": 2 를 넣어 봅니다(원본 캡처와의 자동 비교는 배율 1 에서만).

## 순서

1. finding 전문을 읽고, 묶음 지시가 준 캡처 이름마다 원본과 native 를 비교 도구로 봅니다. finding 에 없는 차이를 찾으면 목록에 더해 이 묶음에서 함께 고칩니다(id 는 "seen-1"부터). 이 묶음의 파일이 아니면 고치지 말고 unresolved 에 "다른 묶음: 화면, 좌표, 차이"로 적습니다.
2. 항목마다 원본 코드의 값(className, CSS, 라이브러리 기본값)을 확인하고 native 의 값을 고칩니다. 치수는 원본 코드에서 계산한 값과 캡처에서 잰 값이 모두 맞아야 합니다. 둘이 다르면 캡처가 실제입니다.
3. 자동 검사: 치수·색·상태마다 고치기 전 코드에서 실패하는 단언을 먼저 쓰고 실행해 실패를 확인한 뒤 고칩니다. 기존 하네스와 UI crate 의 button_audit 을 씁니다. 1px 이하의 순수 모양(아이콘 선 굵기, 모서리 반지름)은 상수나 도형 값을 단언하는 작은 검사로 충분합니다.
4. 묶음을 마칠 때 같은 화면을 다시 찍어 원본과 비교하고, 비교 도구가 출력한 rows·columns 값을 고치기 전후로 QA 문서에 적습니다. 남은 차이는 이유와 함께 적습니다.

idStatus 의 id 는 finding id 를 그대로 쓰고 status 는 fixed, refuted(결함 아님, 근거 필수), partial, deferred 중 하나입니다.

## 이미 정한 것(다시 판단하지 않음)

- 사용자 결정으로 원본과 다르게 둔 것은 그대로 둡니다: 메뉴 항목 아이콘 없음(docs/acknowledge/2026-12-15-native-menu-icons-removed.md), 그 밖에 docs/acknowledge/2026-12-13-*, 2026-12-14-*, 2026-12-15-*, 2026-12-16-*, 2026-12-22-* 의 결정과 docs/handoff/native-completion/06-decisions.md 의 결정.
- 원본이 분명히 틀린 동작(글자가 잘려 읽을 수 없음, 누를 수 없음)은 재현하지 않고 QA 에 적습니다. 취향의 차이는 원본을 따릅니다.
- 창이나 영역의 크기가 바뀔 때 사이드바 폭과 Git 그래프 높이는 원본처럼 비율을 지킵니다.
- 목록 행의 hover 색이 150ms 에 걸쳐 바뀌는 전환은 넣지 않습니다(지금처럼 바로 바뀜). 메뉴·팝오버·대화상자의 여닫는 전환은 원본처럼 넣습니다. 동작 줄이기 설정에서는 즉시 바꿉니다.
- diff 보기의 글꼴은 원본처럼 Menlo 12px, 줄 높이 18px 고정입니다.
- 배율 1 의 정수 글자 폭은 흉내 내지 않습니다.
- 벤더 fork(native/vendor)와 Cargo.toml·Cargo.lock 은 고치지 않습니다. 그것 없이는 안 되는 항목은 이유를 QA 와 unresolved 에 적습니다.

## 공통 부품(fix-desktop-26 이 만든 것, 이 lane 의 기준 커밋에 들어 있으면 반드시 씀)

글자를 CSS 줄 상자의 세로 가운데에 놓는 도우미, 비활성 버튼의 색, 키보드 초점 테두리, 입력란 안내 글의 색, 추가된 Lucide 아이콘은 fix-desktop-26 의 QA(docs/quality-assurance/2026-12-22-native-lane-fix-desktop-26-foundation.md)에 이름과 쓰는 법이 있습니다. 같은 일을 하는 함수를 새로 만들지 않습니다. egui 는 line_height 가 글꼴 높이보다 크면 남는 높이를 글자 아래에만 두므로, line_height 를 주는 글은 그 도우미로 그려야 원본(위아래 반씩)과 맞습니다.

## 규칙

- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다. 사용자 문구는 원본 카탈로그 키만 씁니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], 단언 삭제로 검사를 통과시키지 않습니다. 모양이 원본대로 바뀌어 기존 기대값이 틀리게 된 경우에만 기대값을 고치고, 원본 근거와 함께 QA 에 표로 적습니다.
- 앱 crate 에 새로 쓰는 대기 반복은 crate::idle_step::idle(&context)(tokio 검사는 idle_async)로 쉽니다. 기존 대기 도우미가 있으면 그것을 씁니다.
- 묶음 지시의 파일 밖은 꼭 필요한 최소 변경만 하고 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 상태를 과장하지 않습니다. 한 묶음에서 다 못 하면 두드러짐이 높은 것부터 끝내고, 컴파일과 기존 검사가 통과하는 상태로 마무리한 뒤 남은 id 를 unresolved 에 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: id 별 판정 표(고친 파일, 검사 이름), 캡처로 새로 찾은 차이, 고치기 전후의 측정값, 원본과 다르게 둔 점과 이유, 실패 → 통과 기록, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 근거가 바뀐 행만 고치고 상단 합계 표는 건드리지 않습니다.
