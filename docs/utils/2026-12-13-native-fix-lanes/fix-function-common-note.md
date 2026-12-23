# 기능 점검에서 나온 결함을 고치는 lane 의 공통 배경 (2026-12-23)

정식 출시 전에 실제 앱을 창 없이 돌려 눌러 보고 찾은 결함을 고칩니다. 단위 검사는 모두 통과하던 상태에서 나온 결함이라, 검사가 왜 놓쳤는지(가짜 응답, 함수 직접 호출, 한 프레임만 본 것)까지 보고 실제 App 경로의 검사로 고정합니다. 새 기능과 새 디자인은 만들지 않습니다.

- 점검 결과: docs/quality-assurance/2026-12-23-native-function-audit.md
- 이 묶음의 전문: 묶음 지시에 적힌 findings 파일. 처음에 끝까지 읽습니다. 점검자의 원인과 고치는 방법은 참고이고, 코드를 직접 확인한 뒤 정합니다. 재현 확인자의 근거가 다르면 그쪽을 먼저 봅니다.
- 원본 코드: /Users/hyunseokbyun/development/TAIDE-lanes/old-taide (v0.3.0, 읽기 전용). 원본 라이브러리(Monaco, xterm, Radix 등) 소스: /Users/hyunseokbyun/development/TAIDE/node_modules (읽기 전용).

## 실제 앱을 창 없이 돌리는 도구

아래 명령은 이 lane 에서 허용된 셸 명령입니다. 그 밖의 GUI 실행은 하지 않습니다. 사용법 전체는 docs/utils/2026-12-22-native-screen-driver/README.md 에 있습니다.

1. 빌드: cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/parity/drivers/<lane>/Cargo.toml --offline --target-dir <이 lane 의 target>
2. 시나리오: finding 에 적힌 재현 시나리오(/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/audit-*/scenarios, 읽기 전용)를 Read 로 읽고, open 경로를 이 lane 의 표본으로 바꿔 /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/scenarios/ 에 Write 로 만듭니다.
3. 표본: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/play 는 이 lane 만 쓰는 복사본이라 고쳐도 됩니다. /Users/hyunseokbyun/development/TAIDE-lanes/parity/sample 과 다른 lane 의 폴더는 읽기만 합니다. 표본을 되돌리려면 새 이름의 폴더에 다시 만듭니다. rm -rf 는 사용자의 금지 규칙이라 쓰지 않습니다.
4. 실행: bash /Users/hyunseokbyun/development/TAIDE/docs/utils/2026-12-22-native-screen-driver/shot.sh /Users/hyunseokbyun/development/TAIDE-lanes/parity <lane> <이 lane 의 target> <시나리오 파일>
5. 결과: /Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/<lane>/shots/<이름>.png 와 .json. PNG 는 Read 로 직접 봅니다. 재시작을 볼 때는 shot.sh 가 만든 run.json 을 복사해 steps 만 바꾸고 실행 파일을 직접 부르면 데이터가 이어집니다.

터미널에서는 맨 먼저 " unset HISTFILE" 을 입력합니다. 휴지통, 시스템 클립보드, 네트워크, 실제 API key, 외부 앱 열기는 쓰지 않습니다.

## 순서

1. finding 을 읽고 고치기 전 상태를 드라이버로 재현합니다.
2. 원본 코드로 맞는 동작을 확정합니다. 원본도 틀린 항목은 묶음 지시의 메인 결정을 따릅니다.
3. 고치기 전 코드에서 실패하는 검사를 먼저 쓰고 실행해 실패를 확인한 뒤 고칩니다. 가능하면 실제 App 하네스로 여러 프레임을 돌립니다.
4. 같은 원인이 다른 자리에도 있는지 찾아 이 묶음의 파일이면 함께 고치고(id 는 "seen-1"부터), 아니면 unresolved 에 적습니다.
5. 드라이버로 다시 눌러 고쳐진 것을 확인하고 QA 에 시나리오 이름과 결과를 적습니다.

idStatus 의 id 는 finding id 를 그대로 쓰고 status 는 fixed, refuted(결함 아님, 근거 필수), partial, deferred 중 하나입니다.

## 이미 정한 것(다시 판단하지 않음)

- docs/acknowledge/2026-12-13-*, 2026-12-14-*, 2026-12-15-*, 2026-12-16-*, 2026-12-22-* 의 결정과 docs/handoff/native-completion/06-decisions.md 의 결정.
- 원본이 분명히 틀린 동작(데이터가 망가짐, 글을 읽을 수 없음, 누를 수 없음)은 재현하지 않고 고칩니다. 원본과 다르게 둔 점으로 QA 에 적습니다. 취향의 차이는 원본을 따릅니다.
- Cargo.toml·Cargo.lock 은 고치지 않습니다. 벤더 fork(native/vendor)도 묶음 지시가 파일을 짚어 허용한 것 외에는 고치지 않습니다. 그것 없이는 안 되는 항목은 partial 로 두고 이유를 적습니다.
- 저장 파일의 형식(settings.json, session.json 등)은 바꾸지 않습니다. v0.3.0 이 다시 읽을 수 있어야 합니다.

## 공통 부품

글자의 세로 가운데 맞춤, 비활성 버튼 색, 초점 테두리, 안내 글 색, Lucide 아이콘은 docs/quality-assurance/2026-12-22-native-lane-fix-desktop-26-foundation.md 에 있는 도우미를 씁니다. 같은 일을 하는 함수를 새로 만들지 않습니다.

## 규칙

- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다. 사용자 문구는 원본 카탈로그 키를 씁니다. 맞는 키가 없으면 새로 만들지 말고 unresolved 에 적습니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], 단언 삭제로 검사를 통과시키지 않습니다. 동작이 맞게 바뀌어 기존 기대값이 틀리게 된 경우에만 기대값을 고치고 근거와 함께 QA 에 표로 적습니다.
- 앱 crate 에 새로 쓰는 대기 반복은 crate::idle_step::idle(&context)(tokio 검사는 idle_async)로 쉽니다. 기존 대기 도우미가 있으면 그것을 씁니다.
- 묶음 지시의 파일 밖은 꼭 필요한 최소 변경만 하고 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 상태를 과장하지 않습니다. 다 못 하면 심각한 것부터 끝내고, 컴파일과 기존 검사가 통과하는 상태로 마무리한 뒤 남은 id 를 unresolved 에 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: id 별 판정 표(고친 파일, 검사 이름), 검사가 놓쳤던 이유, 원본과 다르게 둔 점과 이유, 실패 → 통과 기록, 드라이버 확인 결과, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 근거가 바뀐 행만 고치고 상단 합계 표는 건드리지 않습니다.
