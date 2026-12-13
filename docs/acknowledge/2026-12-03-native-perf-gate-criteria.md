# 성능 게이트(31-B4)의 측정 횟수·통계·계측 방식

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정). 통과 기준 자체는 바꾸지 않았습니다.

## 배경

`docs/handoff/native-completion/20-gates-31-33.md` 31-B4 절차 1은 "반복 측정 횟수와 통계, Tauri 기준선을 다시 잴지"를 결정 항목으로 남겼습니다. 통과 기준은 parity plan 9절 표에 이미 있습니다(keypress → paint p95 16.7ms·p99 33.3ms, scroll frame p95 16.7ms, LSP 응답 → paint p95 16.7ms, 터미널 64KiB burst 중 입력 p95 50ms·유실 0, 부팅·프로젝트/파일 열기·팔레트·트리·Git·검색은 현행 release 중앙값 대비 5% 이상 악화 금지, 터미널 처리량·idle CPU·RSS 비악화, 숨김 pane frame loop 0, 20개 파일 열고 닫은 뒤 RSS 지속 증가 0).

지금 상태:

- 기존 기준선(`docs/quality-assurance/2026-09-04-perf-baseline.md`)은 지표마다 관찰 한 건이라 중앙값·p95·p99를 말할 수 없습니다(parity plan 1절이 반복 측정을 요구).
- native에는 keypress → paint와 프레임 시간 계측이 없고, 공용 계측(`crates/taide-infra/src/perf.rs`)의 기록 지점은 원격 경로 5곳뿐입니다.
- 공용 `SpanSlot`·`CounterSlot`의 이름은 Tauri 앱과 공유하는 기준선 비교 계약입니다.

## 결정

1. 통과 기준은 parity plan 9절 그대로입니다. 느슨하게 바꾸지 않습니다.
2. 지연 지표(keypress → paint, scroll frame, LSP 응답 → paint, 터미널 burst 중 입력): 앱 안 계측이 사건마다 표본을 모읍니다. 한 실행에서 지표당 표본 1,000개 이상을 모으고(p99 위에 10개 이상이 남는 수), 3회 실행해 세 번 모두 기준 안이어야 통과입니다.
    - 갱신(2026-12-13, 사용자 결정 "추천방향으로"): scroll frame 지표는 스크롤 프레임의 작업 시간(프레임 그리기 시작부터 끝까지)으로 재고 기준 p95 16.7ms는 그대로 둡니다. 그전 정의(스크롤 프레임 끝 사이의 간격)는 vsync 대기를 포함해 60Hz 화면에서는 프레임을 놓치지 않아도 p95가 16.7ms를 넘을 수 있었습니다(검토 followups-gateb4-12, 근거 검사는 `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-perf.md`). 기각된 안: 측정 화면을 120Hz로 고정, 놓친 vsync 비율로 판정.
    - 갱신(2026-12-13, 메인 채택): 터미널 64KiB burst 중 입력은 지연 기록기로 잴 수 없어 지금처럼 체크시트 N절의 수동 판정으로 둡니다. 입력이 화면 그리드에 반영된 시점을 재는 계측은 새 범위라 만들지 않습니다.
3. 중앙값 비교 지표(부팅, 프로젝트·파일 열기, 팔레트, 트리, Git, 검색): 두 앱에서 각각 7회 측정해 중앙값을 비교합니다. native 중앙값이 Tauri 중앙값의 1.05배 이하면 통과입니다.
4. 비악화 지표(터미널 처리량, idle CPU, RSS): 두 앱에서 각각 7회 측정합니다. native 중앙값이 Tauri 7회의 가장 나쁜 값보다 나쁘지 않으면 통과입니다(측정 잡음 범위를 Tauri 자신의 흔들림으로 잡음).
5. 0이어야 하는 지표(입력 유실, 숨김 pane frame loop, 20개 파일 열고 닫은 뒤 RSS 지속 증가): 3회 모두 0이어야 합니다. RSS는 "20개 열고 닫기"를 5번 반복한 뒤 마지막 3번의 값이 계속 오르지 않으면 0으로 봅니다.
6. Tauri 기준선은 같은 날, 같은 기기, 같은 fixture, release 빌드로 다시 잽니다. 2026-09-04 기준선은 참고로만 씁니다.
7. native release 프로필은 2026-12-03에 정한 것을 씁니다(lto thin, codegen-units 1, opt-level 3, strip, panic unwind. `docs/acknowledge/2026-12-03-native-release-bundle.md`). panic 전략이 Tauri(abort)와 다른 것은 장애 경계 때문이며 비교 조건의 차이로 기록합니다.
8. 계측 방식:
    - 프레임을 넘는 지연(입력 시각 → 그 입력이 반영된 첫 paint)은 native 앱 안의 지연 기록기로 잽니다. 공용 `SpanSlot`에 새 변형을 넣지 않습니다.
    - 원본과 이름이 같은 구간(`setup.*`, `project_open`, `project_activate`, `file_open`, `tree_toggle`, `tree_reveal`, `git_status`, `search_run`, `search_list_files`)과 counter(`pty.output_bytes` 등)는 기존 슬롯을 native의 로컬 경로에서도 기록합니다. Tauri 쪽 기록 지점과 같은 작업 경계에 둡니다.
    - 게이트는 기존 `TAIDE_PERF`입니다. 꺼져 있으면 아무것도 기록하지 않는 계약을 유지합니다.
    - 화면은 바꾸지 않습니다. 지연 기록기의 결과는 `TAIDE_PERF`가 켜진 실행에서만 데이터 디렉터리 아래 파일로 남깁니다.
9. 측정은 사용자가 실기로 합니다(체크시트 N절). 계측 구현 lane이 끝나면 메인이 N절을 이 결정의 횟수대로 고칩니다.

## 이유

- 한 번 잰 값으로는 "5% 이상 악화" 같은 기준을 판정할 수 없습니다. 7회 중앙값은 한두 번의 튀는 값에 흔들리지 않는 가장 작은 홀수 표본으로 골랐습니다.
- p99를 말하려면 꼬리에 표본이 남아야 합니다. 1,000개면 p99 위에 10개가 남습니다.
- 공용 슬롯 이름은 Tauri 기준선과의 비교 계약이라, native만 쓰는 지표를 거기에 넣으면 원본 쪽 스냅샷 형식이 바뀝니다.

## 기각된 대안

- 2026-09-04 기준선을 그대로 비교 대상으로 쓰기: 지표당 한 건이고 그 뒤 원본 앱도 바뀌었습니다.
- 공용 `SpanSlot`에 keypress → paint를 추가: span은 한 scope의 길이만 재고, 이름 계약이 Tauri 앱과 공유됩니다.
- 설정의 "성능 진단" 화면에 새 지표 표시: 원본에 없는 화면 변화입니다.

## 다시 볼 시점

- 측정 결과에서 Tauri 자신의 7회 흔들림이 5%를 넘는 지표가 나오면, 그 지표의 횟수를 늘릴지 사용자와 정합니다.
- 기준 자체를 바꾸자는 요구가 나오면 parity plan 9절의 승인 절차를 따릅니다.
