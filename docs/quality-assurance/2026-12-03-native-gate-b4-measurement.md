# 31-B4 성능 측정 절차 (gate-b4)

> 작성일: 2026-12-04 · lane `gate-b4`(기준 `b70895cc`) · 상태: 도구와 절차만 완료. 실제 측정은 사용자가 release 빌드로 합니다. 이 문서는 수치를 주장하지 않으며 31-B4는 partial입니다.

## 1. 목적과 전제

- 31-B4의 통과 기준은 `docs/quality-assurance/2026-09-23-rust-native-parity-plan.md` 9절 표입니다. 이 문서는 그 기준을 바꾸지 않고, native 지연 기록기와 공용 perf snapshot을 어떤 횟수로 모아 `2026-12-04-native-gate-b4-verdict.ts`에 넘기는지만 정합니다.
- 판정 기준의 정본은 `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 결정 1~9입니다. 요약: 지연 지표는 실행당 표본 1,000개 이상으로 3회, 중앙값 비교는 두 앱 7회씩, 비악화 지표는 두 앱 7회씩, 0이어야 하는 지표는 3회 모두 0입니다.
- 두 앱을 같은 날, 같은 기기, 같은 fixture, release 빌드로 잽니다. 2026-09-04 기준선은 참고로만 씁니다.
- 사용자가 GUI를 직접 실행합니다. 에이전트는 GUI를 띄우지 않습니다. 실제 사용자 데이터 대신 격리 `--data-dir`를 씁니다.

## 2. 빌드와 fixture

1. native release 빌드(저장소 루트):

    ```sh
    cargo build --release --manifest-path native/taide-native-app/Cargo.toml --bin taide-native-app --locked --offline --target-dir experiments/native-shell-spike/target
    ```

    native `Cargo.toml`의 release 프로필은 panic unwind입니다(장애 경계). Tauri의 panic abort와 다른 점은 비교 조건 차이로 기록합니다.

2. Tauri 기준선: 설치된 TAIDE v0.3.0 또는 같은 커밋의 release 빌드를 씁니다. perf snapshot은 원본 앱의 성능 진단 화면에서 읽습니다(`docs/debugging.md`). 원본에 없는 지표는 "원본 계측 없음, 절대 기준만 적용"으로 적고, 판정 script가 표본 부족으로 표시하게 둡니다.

3. fixture 생성(빈 새 디렉터리, 절대 경로, 저장소 밖):

    ```sh
    bun docs/utils/2026-12-04-native-gate-b4-fixtures.ts /private/tmp/taide-perf-20261204/fixture
    ```

    - 대상 경로 인자는 필수이고 저장소 안 경로는 거부합니다. 대상이 없으면 script가 만들고, 이미 있으면 비어 있어야 합니다.
    - 만드는 것: `text-2mb.txt`·`text-20mb.txt`·`text-50mb.txt`, `lines-300k.txt`, `tree10k/` 10,000개, `tabs50/` 50개, git 저장소와 synthetic 커밋 하나. 체크시트 N-2의 `yes`/`seq`/`touch`/`git` 명령과 같은 결과입니다.
    - 이 환경에서의 실행 확인: 73MB, 1.0초에 생성됐습니다. 생성 경로는 측정마다 새 빈 디렉터리를 씁니다.

## 3. 측정 디렉터리 형식

판정 script는 아래 디렉터리와 파일 수를 정확히 확인합니다.

```text
<measurement>/
  latency/run-1.json run-2.json run-3.json          # native 3회, 지연 기록기
  snapshots/native/run-1.json ... run-7.json        # native perf snapshot 7회
  snapshots/tauri/run-1.json ... run-7.json         # Tauri perf snapshot 7회
  logs/native/run-1.log ... run-7.log               # native RSS·CPU 7회
  logs/tauri/run-1.log ... run-7.log                # Tauri RSS·CPU 7회
  verdict.txt                                       # 판정 출력 저장(선택)
```

- 파일 수가 모자라면 script는 "표본 부족"으로 표시하고 통과로 세지 않습니다. 정확히 3·7·7·7·7을 맞춥니다.
- `latency/*.json`은 native `native-latency.json`을 복사해 `run-1.json`부터 이름을 붙입니다. `format: "taide-native-latency"`, `version: 1`이어야 합니다.
- snapshot은 성능 진단 화면에서 복사한 텍스트를 그대로 `run-N.json`에 저장해도 됩니다. script가 주변 텍스트에서 `enabled`·`entries`·`counters` JSON 블록을 찾습니다.
- 로그는 아래 6절 형식입니다. Tauri RSS는 앱 프로세스와 WebKit helper의 합계로 기록합니다(script 비고와 같은 뜻).

## 4. native 지연 기록기 수집 (3회)

1. 격리 데이터 디렉터리와 `TAIDE_PERF=1`로 release 앱을 실행합니다.

    ```sh
    TAIDE_PERF=1 <native-release-binary> --data-dir /private/tmp/taide-perf-20261204/data /private/tmp/taide-perf-20261204/fixture
    ```

2. 아래 조작을 한 실행에서 모두 합니다. 실행이 끝나면 앱을 정상 종료(⌘Q)해 `native-latency.json`을 만듭니다.
    - `text-2mb.txt`·`text-20mb.txt`·`text-50mb.txt`·`lines-300k.txt`를 열고 처음→끝으로 스크롤한 뒤, 각 문서에서 일반 문자를 1,000회 이상 입력합니다. 지연 지표마다 실행당 표본 1,000개 이상이 필요합니다.
    - 편집기·탐색기·터미널을 각각 스크롤합니다. 갱신(2026-12-13): `scroll_frame` 표본은 스크롤 입력이 든 프레임의 작업 시간(`frame_ui` 그리기 시작 → 끝)이고 vsync 대기를 넣지 않으므로 화면 주사율(60Hz·120Hz)을 측정 조건으로 고정하지 않습니다. 기준 p95 16.7ms는 그대로입니다(acknowledge 2번 갱신 줄, QA `2026-12-13-native-lane-fix-desktop-2-scroll.md`).
    - `.ts`·`.toml` 문서에서 진단·완성을 일으키는 편집을 합니다.
    - 터미널에서 일반 입력을 합니다. 갱신(2026-12-13): `head -c 65536 /dev/urandom | base64` 실행 중 입력(64KiB burst 중 입력)은 이 지표로 판정하지 않습니다. 기록기는 입력 뒤 첫 터미널 출력을 echo로 보므로 burst 중에는 다음 burst 청크가 곧바로 echo로 잡혀 실제 echo 지연을 재지 못합니다. verdict는 burst 기준을 별도 행 "터미널 64KiB burst 중 입력 p95"에 표본 부족·수동 판정으로 표시하고, 판정 방법은 메인이 체크시트 N에서 정합니다(QA `2026-12-13-native-lane-fix-desktop-perf.md`).
    - 터미널 탭을 숨긴 상태(⌃`)와 다른 탭의 편집기를 둔 상태로 잠시 둡니다.
3. 종료 뒤 `<data-dir>/native-latency.json`을 `<measurement>/latency/run-N.json`으로 복사합니다. 같은 조작을 3회 반복합니다.
4. 기록기의 한계는 `2026-12-03-native-gate-b4-instrumentation.md` 6절에 있습니다. 그리기 끝은 egui pass 끝이라 tessellation·GPU 제출·present·compositor가 빠지고, 키 입력 표본은 문서 revision이 바뀐 키만입니다. 이 한계는 기준을 바꾸는 이유가 아니며, 판정에도 그대로 씁니다.

## 5. 성능 snapshot 수집 (두 앱 각 7회)

- native: 설정 > 성능 진단의 snapshot을 읽어 `snapshots/native/run-N.json`에 저장합니다. `project_open`·`file_open`·`tree_toggle`·`tree_reveal`·`git_status`·`search_run`·`search_list_files`·PTY counter가 bundle 2에서 추가된 로컬 경로입니다. 부팅 행은 native가 기록하는 `setup.main_window`·`setup.state_restore`·`setup.deferred_restore`만 합산하고, native가 기록하지 않는 `setup.locale_warm`은 제외합니다.
- Tauri: 원본 앱의 성능 진단 snapshot을 `snapshots/tauri/run-N.json`에 저장합니다. 원본에 계측이 없는 지표는 빈 값으로 두고, script가 "표본 부족"으로 표시하게 합니다.
- 두 앱 모두 같은 fixture와 같은 조작으로 7회씩 잽니다. 부팅·프로젝트 열기·파일 열기·팔레트·트리·Git·검색을 회차마다 같은 순서로 합니다.

## 6. RSS·CPU 로그 (두 앱 각 7회)

체크시트 N-4의 `ps` 기록에 아래 표식을 넣습니다. 표식은 script가 idle CPU와 20개 파일 열고 닫기(RSS 증가)를 구분하는 데 씁니다.

```text
# file-cycle 1
12:00:00
  100000  1.5
# idle
12:00:05
  100100  0.2
# /idle
# file-cycle 2
12:00:10
  100200  2.0
```

- `# file-cycle N`: 20개 파일을 열고 모두 닫는 5회 주기마다 N=1..5로 적습니다. 마지막 3회 값이 계속 오르지 않아야 합니다. 갱신(2026-12-13): verdict는 표식이 있는 로그를 모두 평가합니다(3개 이상 필요, 한 로그라도 마지막 3회가 계속 오르면 미달). 7회 로그 모두에 표식을 넣어도 4번째 이후 로그를 버리지 않습니다.
- `# idle` ~ `# /idle`: N-11의 idle 구간입니다. 이 구간의 `%CPU` 중앙값을 씁니다.
- `date +%T`와 `ps -o rss=,%cpu= -p <pid>` 출력 형식을 유지합니다.
- native 7회, Tauri 7회를 각각 만듭니다. Tauri는 앱과 WebKit helper의 RSS를 합칩니다.

## 7. 조작과 횟수 요약

| 지표 | 실행 수 | 회차당 조작 | 파일 |
| --- | --: | --- | --- |
| keypress → paint p95·p99 | 3 | 큰 문서에서 1,000회 이상 입력 | `latency/run-N.json` |
| scroll frame 작업 시간 p95(그리기 시작→끝, vsync 대기 제외, 2026-12-13) | 3 | 편집기·탐색기·터미널 스크롤 | `latency/run-N.json` |
| LSP 응답 → paint p95 | 3 | 진단·완성 편집 | `latency/run-N.json` |
| 터미널 입력 → paint p95(일반 입력) | 3 | 일반 입력 | `latency/run-N.json` |
| 터미널 64KiB burst 중 입력 p95 | 3 | burst 중 입력(수동 판정, 2026-12-13) | 체크시트 N |
| 숨김 pane frame loop | 3 | 숨긴 터미널·다른 탭 편집기 | `latency/run-N.json` |
| 중앙값 비교(부팅·프로젝트/파일 열기·팔레트·트리·Git·검색) | 두 앱 각 7 | 같은 순서 | `snapshots/{native,tauri}/run-N.json` |
| 비악화(터미널 처리량·idle CPU·aggregate RSS) | 두 앱 각 7 | `time seq 2000000`, idle, 파일 20개 열고 닫기 | `logs/{native,tauri}/run-N.log` |
| RSS 증가(20개 파일 열고 닫기 5회) | native 3 이상(표식 있는 로그 전부 평가) | `# file-cycle 1..5` | `logs/native/run-N.log` |

- 팔레트는 Tauri `palette.open`과 native 지연 기록기의 계측 경계가 달라 자동 판정하지 않고, 두 앱 release 중앙값을 체크시트 N에서 수동 비교합니다. verdict는 이 행을 표본 부족·수동 판정으로 표시합니다.

## 8. 판정

```sh
bun docs/utils/2026-12-04-native-gate-b4-verdict.ts /private/tmp/taide-perf-20261204
```

- 종료 코드: 0=전부 통과, 1=미달 있음, 2=미달 없음·표본 부족 있음, 3=입력/사용 오류.
- 출력 표를 `verdict.txt`에 저장합니다. "표본 부족"은 통과가 아닙니다. 부족한 파일을 채워 다시 실행합니다.
- 기준은 script에 고정되어 있고, 기준 문서와 다르면 `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md`가 정본입니다. 기준을 느슨하게 바꾸려면 별도 승인이 필요합니다.

## 9. 안전과 마무리

- 실제 사용자 데이터·Keychain·휴지통·네트워크를 쓰지 않습니다. `--data-dir` 격리와 fixture만 씁니다.
- 측정이 끝나면 결과 파일과 `verdict.txt`의 위치를 `docs/quality-assurance/2026-12-01-native-manual-checksheet.md` N절에 적고, 메인이 31-B4 판정과 체크시트 N절을 갱신합니다.
- 이 lane은 도구와 절차만 만들었습니다. 실제 수치·판정은 사용자 release 실기 뒤에 정해지며, 그때까지 31-B4는 partial입니다.

## 10. 도구 검증

- fixture script: 이 환경에서 73MB fixture를 1.0초에 생성하고 git 커밋까지 확인했습니다. 대상 디렉터리가 없는 경로에서도 생성됩니다.
- verdict test: `bun test docs/utils/2026-12-04-native-gate-b4-verdict.test.ts` 23 통과(누락 백분위·totalMs, RSS idle 제외, 입력 오류 종료 코드 3 검사 포함). lane worktree에는 `node_modules`가 없어 `@happy-dom/global-registrator` preload에서 실패하므로, 메인 저장소 루트에서 절대 경로로 실행했습니다.
- 갱신(2026-12-13): 회차마다 다른 값으로 중앙값·Tauri 7회 최악 선택을 검증하는 검사, 7개 로그 중 5번째만 상승하는 RSS 검사, burst 수동 판정 행 검사를 더해 27 통과입니다(QA `2026-12-13-native-lane-fix-desktop-perf.md`).
- script는 저장소 루트를 `import.meta.dirname` 기준으로 계산하고 lane worktree 절대 경로를 넣지 않습니다. `Cargo.toml`·`Cargo.lock`·`crates/`는 바꾸지 않았습니다.
