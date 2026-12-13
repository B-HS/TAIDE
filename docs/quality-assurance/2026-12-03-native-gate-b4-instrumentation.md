# 31-B4 native 지연 기록기(gate-b4 1/3: latency-recorder)

> 최종 갱신일: 2026-12-04 · lane `gate-b4`(기준 커밋 `b70895cc`) · 31-B4는 partial입니다. 이 문서는 수치를 주장하지 않습니다(측정·판정은 사용자 release 실기와 gate-b4 2/3·3/3 몫).

## 1. 대상과 근거

- 대상 ID: 31-B4(대형 성능·soak) 가운데 절차 2의 프레임을 넘는 지연 계측. 기능 변화가 없어 기능표 행은 바꾸지 않았습니다.
- 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B4 절, `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 결정 8, lane 지시문 메인 채택 결정 1~4.
- 공용 `crates/taide-infra/src/perf.rs`의 `SpanSlot`·`CounterSlot`은 바꾸지 않았고 `crates/`, `Cargo.toml`, `Cargo.lock`도 바꾸지 않았습니다. 게이트는 `taide_infra::perf::global().is_enabled()`(= `TAIDE_PERF` 판정, `main.rs`의 `perf::init` 뒤 첫 `perf_latency::global()` 호출에서 읽음) 그대로입니다.
- 화면과 사용자 문구는 바꾸지 않았습니다.

## 2. 지표 정의(이름은 파일 형식의 계약)

| 이름 | 시작 시각 | 끝 시각 | 표본 단위 |
| --- | --- | --- | --- |
| `keypress_to_paint` | 키 입력(`Text`·`Paste`·눌림 `Key`·IME `Commit`)이 든 프레임의 `raw_input_hook` 진입 | 같은 프레임 `frame_ui` 끝(egui pass 끝). 그 프레임에서 열린 문서의 revision 합이 키 도착 때와 달라진 경우에만 표본 | 반영된 프레임 1개당 1개(그 프레임의 가장 이른 키 기준). 반영되지 않은 키는 그 프레임 끝에 버림 |
| `scroll_frame` | 스크롤 프레임의 `frame_ui` 맨 앞(두 스크롤 판정 직후 `begin_draw`) | 같은 프레임 `frame_ui` 끝 | 스크롤 프레임 1개당 1개(그 프레임의 작업 시간). 프레임 끝에서 다음 프레임까지의 vsync 대기는 들지 않음(2026-12-13 정의 변경, 아래 갱신 줄) |
| `lsp_response_to_paint` | LSP worker가 응답을 채널에 넣은 뒤 부르는 repaint 콜백(감싼 콜백) 시각 | 그 도착 뒤에 시작한 첫 프레임(`logic` 맨 앞 `begin_frame`이 가져간 프레임)의 `frame_ui` 끝 | 응답을 가져간 프레임 1개당 1개(가장 이른 응답 기준) |
| `terminal_input_to_paint` | 터미널 `submit_input`에 키·텍스트·붙여넣기 입력이 들어온 시각(Focus·Mouse 제외) | 그 입력이 대기 중일 때 온 터미널 출력(`updated` 콜백, echo) 뒤에 시작한 첫 프레임의 `frame_ui` 끝 | echo를 가져간 프레임 1개당 1개 |
| `hidden_pane_repaint_requests`(counter) | - | - | layout의 어느 pane에서도 활성 탭이 아닌 터미널 탭의 출력 콜백이 다시 그리기를 요청한 횟수 |

갱신(2026-12-13, fix-desktop perf): `scroll_frame`의 "스크롤 프레임" 판정을 위젯이 소비하기 전의 입력으로 옮겼습니다. 1차 구현은 `frame_ui` 끝에서 `smooth_scroll_delta`를 읽어, 편집기(`take_scroll_delta_immediate`)·ScrollArea·터미널이 delta를 소비한 실제 스크롤 프레임을 놓쳤습니다. 지금은 `raw_input_hook`(터미널 capture 전 원시 `MouseWheel`)과 `frame_ui` 맨 앞(`smooth_scroll_delta`가 0이 아님)에서 `Recorder::note_scroll`로 표시하고 `finish_frame`이 그 표시를 씁니다. 간격 정의(직전 스크롤 프레임 끝 → 이번 끝)는 그대로입니다. `terminal_input_to_paint`의 echo는 입력 도착 시각과 묶였고, 5초를 넘긴 입력은 뒤늦게 echo가 와도 표본으로 만들지 않습니다. QA `2026-12-13-native-lane-fix-desktop-perf.md`.

갱신(2026-12-13, fix-desktop-2 scroll): 사용자 결정(acknowledge `2026-12-03-native-perf-gate-criteria.md` 2번 갱신 줄)으로 `scroll_frame` 표본을 "직전 스크롤 프레임 끝 → 이번 끝" 간격에서 "스크롤 프레임의 작업 시간(`frame_ui` 그리기 시작 → 끝)"으로 바꿨습니다. 간격 정의는 vsync 대기를 포함해 60Hz 화면에서 프레임을 놓치지 않아도 p95가 16.7ms를 넘을 수 있었습니다. 스크롤 프레임 판정 두 지점은 그대로이고, `frame_ui` 맨 앞 판정 직후 `Recorder::begin_draw`가 스크롤 프레임일 때만 시각을 읽어 시작으로 적고 `finish_frame`이 끝 − 시작을 기록합니다. `logic`(`background_tick`)과 egui pass 뒤 tessellation·GPU 제출·present·vsync 대기는 빠집니다. 기준 p95 16.7ms는 그대로입니다. QA `2026-12-13-native-lane-fix-desktop-2-scroll.md`.

## 3. 파일 형식(`<데이터 디렉터리>/native-latency.json`)

`TAIDE_PERF`가 켜진 실행에서만, 종료(`eframe::App::on_exit`) 때 씁니다. Tauri와 공유하지 않는 native 전용 파일이고, 공용 복원이 읽지 않음은 B7 QA(`docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md`) 2.1절 표와 7절 검사 3번이 보입니다. 실행마다 덮어씁니다(acknowledge 결정 2의 3회 실행은 실행마다 파일을 따로 보관).

```json
{
  "format": "taide-native-latency",
  "version": 1,
  "bucket_width_us": 100,
  "bucket_count": 1000,
  "metrics": [
    { "name": "keypress_to_paint", "count": 1, "p50_us": 0, "p95_us": 0, "p99_us": 0, "max_us": 0, "overflow": 0,
      "buckets": [ { "lower_us": 0, "upper_us": 100, "count": 1 } ] }
  ],
  "counters": [ { "name": "hidden_pane_repaint_requests", "value": 0 } ]
}
```

- `metrics`는 2절 표의 네 지표가 `keypress_to_paint`, `scroll_frame`, `lsp_response_to_paint`, `terminal_input_to_paint` 순서로 모두 들어갑니다(표본이 없어도 `count` 0으로 들어감). `buckets`는 표본이 있는 구간만 적습니다.
- 히스토그램: 100µs 폭 구간 1,000개(0~100ms)와 overflow 하나, 최댓값. 16.7ms·33.3ms·50ms가 구간 경계라 기준 판정이 구간 안에서 갈리지 않습니다.
- 백분위: nearest-rank(순위 = ceil(count × q)), 그 순위가 든 구간의 상한을 최댓값으로 자른 값입니다. 실제 값보다 낮게 보고하지 않습니다. overflow에 든 순위는 최댓값입니다.

## 4. 기록 지점(파일과 함수, 2026-12-04 줄 번호)

| 파일 | 함수·위치 | 하는 일 |
| --- | --- | --- |
| `native/taide-native-app/src/perf_latency.rs` | `Recorder`, `Histogram`, `global` 391, `lsp_repaint` 406, `terminal_updated` 421, `visibility`, `mark_visibility` 445, `is_tab_shown` 457, `is_active_in` | 게이트·고정 히스토그램·counter·파일 쓰기(`write_to` 376) |
| `src/application.rs` | 생성자 405-410 | `global()`을 앱 필드 `latency`로 두고 LSP bridge repaint를 `lsp_repaint`로 감쌈 |
| `src/application.rs` | host 재연결 뒤 LSP bridge 재생성 1168-1175 | 같은 `lsp_repaint`로 감쌈(재연결 뒤에도 도착 기록) |
| `src/application.rs` | `raw_input_hook` 1274, `raw_input_hook_with_replay` 1284 맨 앞 | `arrive_latency_keys`: 키 입력이 있으면 키 도착과 그때의 revision 합 |
| `src/application.rs` | `logic` 1299 맨 앞 | `begin_frame`: 그때까지 도착한 LSP 응답과 echo 뒤 터미널 입력을 이 프레임 몫으로 가져감(시각을 읽지 않음) |
| `src/application.rs` | `frame_ui` 1381 맨 끝, `finish_latency_frame` 1397 | 키 반영 판정(대기 중 키가 있을 때만 revision 합 계산)과 `finish_frame`(시각 1회) |
| `src/application.rs` | `on_exit` 1313-1320 | 창 상태 저장 뒤 `write_to(data_dir)`, 그 뒤 기존 `exit_application` |
| `src/domains/terminal_agent.rs` | `tick_terminal_agent_views` 604-610 | 게이트가 켜졌을 때만 터미널 탭 표시 여부 갱신(`mark_visibility` + `is_tab_shown`) |
| `src/terminal_surface.rs` | `Views.latency_visibility`, attach 두 곳 3324·3443, `submit_input` 4178, `effect_ports` 4443 | 탭별 표시 flag를 출력 콜백에 넘김, 입력 도착, echo·숨김 요청 기록 |

기존 문장의 순서와 동작은 바꾸지 않았고 기록 문장만 더했습니다. 원래 `updated` 콜백의 `context.request_repaint()`도 그대로 부릅니다.

## 5. 왜곡 방지와 게이트 on 비용

- 게이트 off: `Recorder::new(false)`는 기준 시각(`Instant`)을 만들지 않고, 모든 메서드가 시각을 읽기 전에 돌아갑니다. revision 합 계산과 탭 표시 갱신도 하지 않습니다(`is_enabled` 확인 뒤에만 실행). LSP repaint는 감싸지 않은 원래 콜백 그대로입니다. 남는 비용은 터미널 출력 콜백과 `submit_input`의 `global()`(`OnceLock` 읽기)과 분기 한 번입니다. 파일을 쓰지 않습니다. 갱신(2026-12-13): 1차 구현은 게이트 off에서도 터미널 attach·restart마다 `latency_visibility`에 탭 항목을 넣고 지우지 않아 닫힌 탭 항목이 쌓였습니다. 지금 `perf_latency::visibility`는 게이트가 꺼진 기록기에서 map에 넣지 않은 flag만 돌려줍니다(attach마다 `Arc` 하나는 1차 구현과 같음).
- 게이트 on, 표본 기록: 고정 배열의 relaxed atomic 연산뿐이고 표본마다 할당하지 않으며 잠금이 없습니다. 파일 쓰기는 `on_exit`뿐이고 그때만 JSON 값을 만듭니다(할당은 종료 때 한 번).
- 게이트 on, 프레임마다 더하는 일:
    - `begin_frame`: atomic swap 2~3회, 시각 읽기 없음.
    - `finish_latency_frame`: 시각 1회, `context.input` 1회(egui Context의 내부 잠금. 같은 프레임 코드가 이미 수없이 잡는 같은 잠금이고 새 잠금이 아님). 갱신(2026-12-13): `context.input`은 지금 `frame_ui` 맨 앞의 스크롤 판정에서 1회이고, 스크롤 프레임에서만 그 직후 `begin_draw`가 시각을 1회 더 읽습니다(스크롤 프레임은 시각 2회, 나머지는 1회).
    - 문서 revision 합: 키가 대기 중인 프레임에서만, 도착 때 1번과 그 프레임 끝 1번 계산합니다. `EditorStore::documents().versions()`는 문서 map의 값을 그대로 도는 반복자라 할당이 없고, 열린 문서 수(최대 `MAX_DOCUMENTS` 256)에 비례합니다. 키가 없는 프레임(스크롤·idle·터미널 출력)에서는 계산하지 않습니다.
    - 터미널 탭 표시 갱신: `HashMap::retain`과 탭별 flag 저장, 표시 판정은 layout 트리를 재귀로 도는 `is_active_in`이라 할당이 없습니다(1차 구현의 `HashSet`·`Vec` 할당은 없앰). 비용은 터미널 탭 수 × pane 수입니다. 같은 함수의 `live_tabs` 집합은 기존 코드가 원래 만들던 것입니다.
- 남는 측정 영향: 위 일은 끝 시각(`frame_ui` 끝) 앞에서 실행되므로 측정값에 포함됩니다. 키 프레임의 revision 합 계산이 가장 큰 항목이고 문서 256개에서도 정수 덧셈 256회입니다. 값으로 주장하지 않으며, 의심되면 같은 fixture에서 게이트 on/off 프레임 시간을 비교합니다(31-B4 측정 몫).

## 6. 한계

- "그리기 끝"은 `frame_ui` 끝(egui pass 끝)입니다. vendored eframe의 `App` trait(`native/vendor/eframe/src/epi.rs`)에는 present 뒤에 불리는 메서드가 없어(`post_rendering`은 `native/vendor/eframe/src/native/epi_integration.rs` 407의 integration 내부 함수) tessellation·GPU 제출·present·compositor 시간은 빠집니다. vendored eframe을 바꾸지 않는다는 lane 범위 때문에 더 뒤 지점은 쓰지 않았습니다.
- 키 도착 시각은 `raw_input_hook` 진입입니다. OS 이벤트가 앞 프레임 동안 대기한 시간은 빠집니다.
- keypress는 문서 revision이 바뀐 키만 표본입니다. 커서 이동, 문서를 바꾸지 않는 IME 조합 중 입력, 다른 화면(팔레트·터미널)으로 간 키는 표본이 없고 그 프레임 끝에 버립니다. native 편집기는 키 입력을 같은 프레임에 반영하고 그립니다(31-A2 검사). 같은 프레임에 다른 원인으로 revision이 바뀌면 표본이 될 수 있습니다. 도착 시각은 revision 합 계산보다 먼저 읽습니다.
- `terminal_input_to_paint`는 outbox가 `InputResult::Write`를 처리하는 `accept_result`와 staged `Prepared` admission에서 도착을 기록합니다. PageUp/PageDown/SelectAll/거부된 입력은 표본이 없습니다. echo pending은 전역 하나이므로 한 번에 한 터미널을 측정하는 전제이며, 여러 터미널에 동시에 입력이 대기하면 출력이 다른 탭 표본에 섞일 수 있습니다. 측정 절차에서는 터미널을 하나만 조작해 이 한계를 피합니다.
- 터미널 입력 표본의 남은 한계: Pending 뒤 `retry_input`의 Write, scrollback 없는 터미널의 wheel→Key, 5초 넘은 pending이 남은 동안 들어온 새 입력, queue 뒤 arrive 전의 매우 빠른 echo는 표본이 없거나 1개 유실될 수 있습니다. 64KiB burst 측정은 일반 입력으로 1,000 표본을 채우고, 터미널 wheel 스크롤은 입력 지표 수집과 분리합니다. 실제 App 터미널 양성 검사는 아직 없습니다(테스트 부채). 갱신(2026-12-13): echo는 "입력 뒤 첫 터미널 출력"이라 burst 출력 중에는 다음 청크가 곧바로 echo로 잡혀 burst 중 입력의 실제 echo 지연을 재지 못합니다. 그래서 이 지표는 일반 입력 근사로만 판정하고, 결정 문서의 "64KiB burst 중 입력 p95 50ms"는 verdict의 별도 행에서 수동 판정으로 둡니다(측정 문서 4절). 프레임 없이 5초를 넘긴 입력은 그 뒤 echo가 와도 버립니다(거대 표본 방지).
- LSP 도착은 reply 전송 뒤 repaint 콜백 시각이고, 상태 알림(`publish_status`)의 repaint도 도착으로 셉니다. 전송과 콜백 사이에 시작한 프레임이 응답을 이미 처리했으면 그 표본은 한 프레임 늦게 잡힙니다(크게 잡히는 쪽).
- 터미널 입력 유실 수(보낸 바이트·PTY로 쓴 바이트)는 세지 않았습니다. `terminal_writer::Writer::try_submit_ordered`의 Pending 재시도가 같은 바이트를 다시 보내 "보낸 바이트"의 경계가 모호하기 때문입니다. echo는 입력 뒤 첫 출력 콜백이며 출력 내용이 그 입력의 echo인지는 확인하지 않습니다.
- 숨김 판정은 layout의 활성 탭입니다. 화면에 없는 project(slot에 없는 project)의 활성 탭은 보이는 것으로 봅니다. 붙는 중인 탭은 보이는 것으로 시작합니다. 이 counter는 숨김 터미널 출력만 세도록 범위를 터미널로 한정합니다. 편집기 쪽 숨김 요청과 LSP 숨김 문서의 repaint는 세지 않습니다(기준의 숨김 pane frame loop 전체를 보증하지 않는 한계).
- `scroll_frame`은 창 전체 입력 기준이라 편집기·탐색기·터미널을 나누지 않습니다. 스크롤바 끌기는 포함하지 않습니다.
- 실제 App 검사는 테스트가 만든 `Recorder`를 앱 필드 `latency`에 넣습니다. 터미널 콜백과 `submit_input`은 `global()`을 쓰므로 그 검사에서는 기록되지 않습니다(제품 실행에서는 앱 필드가 `global()`과 같은 인스턴스). 터미널 입력은 Outbox의 `InputResult::Write` 분기에서 기록하지만, 실제 App 터미널 입력 1회가 표본 1개를 만드는 양성 검사는 아직 없습니다(테스트 부채). LSP는 기록기 단위 검사가 맡습니다.

## 7. 검사

lane target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b4`, 모든 cargo 명령에 `--locked --offline --target-dir <lane target>`. 아래는 마지막 코드 상태에서 실행한 결과입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과(출력 없음) |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps ... -- -D warnings` | 종료 0. 경고는 vendored crate의 기존 경고뿐 |
| 같은 명령에 `--features inspection` | 종료 0 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... perf_latency -- --test-threads=2` | 10 통과, 0 실패, 1484 filtered out |
| `cargo test ... --lib ... editor -- --test-threads=2 --skip <휴지통 검사 3개>` | 494 통과, 0 실패, 1000 filtered out |
| `cargo test ... --lib ... terminal -- --test-threads=2 --skip <휴지통 검사 3개>` | 83 통과, 0 실패, 1417 filtered out |

- 새 검사 10개(`perf_latency::tests` 7, `application::perf_latency_tests` 3):
    - (a) `게이트가_꺼진_기록기는_아무것도_기록하지_않고_파일을_쓰지_않는다`(기준 시각 없음, 표본·counter 0, 파일 없음), `실제_app은_게이트가_꺼져_있으면_키_입력을_기록하지_않고_종료_때_파일을_쓰지_않는다`, `키_revision_합은_키가_대기_중일_때만_계산하고_바뀐_프레임만_반영으로_본다`(게이트 off·대기 키 없음에서 revision 합 계산 0회), `lsp_repaint_는_게이트_on_에서만_도착을_기록하고_원래_콜백을_부른다`(off는 같은 콜백 그대로).
    - (b) `히스토그램은_표본을_구간에_더하고_넘치는_표본은_overflow_로_센다`, `백분위는_nearest_rank_구간_상한이고_최댓값을_넘지_않는다`, `프레임_끝은_반영된_입력과_프레임_시작_전에_도착한_응답만_표본으로_만든다`, `숨김_표시는_pane_활성_탭만_보이는_것으로_두고_닫힌_탭을_지운다`.
    - (c) `실제_app의_키_입력_한_번은_keypress_to_paint_표본_하나를_만들고_숨김_pane_요청은_0이다`: 실제 App(`NativeApplication::new`, 격리 데이터)에 `raw_input_hook` → `logic` → `ui`로 글자 하나를 넣어 문서에 반영되고 keypress 표본 1, 숨김 counter 0, 터미널·스크롤 표본 0.
    - (d) `실제_app은_종료_때_격리_데이터_디렉터리에_native_지연_파일을_qa_형식으로_쓴다`: 프레임 동안 파일 없음, 실제 `on_exit` 뒤 격리 데이터 디렉터리에 `native-latency.json`, 3절 형식(필드·지표 순서·구간 폭·counter), 그 디렉터리를 공용 `restore_state`로 복원해 경고 0·파일 바이트 그대로.
- 기존 필터 수: 이 lane 전 lib 검사 수는 1484개(followups-5 editor-extract QA의 658 통과 + 826 filtered out와 같음)이고 지금은 새 검사 10개를 더한 1494개입니다. 새 검사 이름과 모듈 경로(`perf_latency`)에는 `editor`·`terminal`이 없으므로 기준 커밋의 같은 필터도 editor 494, terminal 83입니다(기준 커밋을 따로 빌드해 다시 돌리지는 않았습니다. lane 규칙상 git 상태를 바꾸지 않음).
- 실행하지 않은 것: `tests/explorer-delete.rs`(lane 규칙), 휴지통 검사 3개(`--skip`), 필터 없는 앱 전체 검사와 통합 검사 실행(통합 검사는 `clippy --all-targets`로 컴파일만 확인), UI crate·remote-web Wasm 검사(UI·`taide-model` 변경 없음). 메인 병합 게이트 몫입니다.

## 8. local-spans (2026-12-04)

### 8.1 대응표

| 슬롯 | Tauri 기록 지점 | native 로컬 경로 | 상태 |
| --- | --- | --- | --- |
| `setup.main_window` | 창 생성 hook → 앱 생성 | `window_state::main_window_hook` 시작 시각 → `window_state::record_main_window_created`(앱 `new`) | 기록. 실제 실행 검사 없음(컴파일·게이트 off만). 갱신(2026-12-13): `perf_local_tests::메인_창_기록은_hook이_남긴_시작_시각으로_게이트_on에서만_setup_main_window를_1_늘린다`가 실제 `main_window_hook`으로 시작 시각을 남긴 뒤 `record_main_window_created`의 off 0·on 1을 단언합니다. 실제 창을 띄우는 부팅 전체 실행은 여전히 검사하지 않습니다 |
| `setup.state_restore` | 부팅 상태 복원 | `bootstrap::restore`의 `run_blocking_result` | 기록. 데이터 디렉터리·상태 복원만 포함(서비스 조립 제외) |
| `setup.deferred_restore` | 지연 복원(워처) | `domains::explorer_search`의 `RestoreWatchers` 작업 | 기록. 워처 복원만. 갱신(2026-12-13): Tauri `lib.rs` 976-980의 span은 `restore_project_watchers`가 워처 구축을 `TaskSupervisor.spawn`(`project/commands.rs` 690)으로 넘기고 돌아오는 동기 구간만 잽니다. native도 span을 spawn된 작업 안에서 worker의 `spawn_transient` 호출 구간으로 옮겨 같은 경계로 맞췄습니다. Tauri 구간에 있는 보조 창 복원·비밀번호 캐시 갱신은 native에서 같은 지점에 없어 포함하지 않습니다 |
| `project_open` | 프로젝트 열기 IPC | `NativeProjects::open` | 기록 |
| `project_activate` | 프로젝트 활성화 | 공용 runtime 경로 | 이미 공용 runtime이 기록, 중복 없음 |
| `file_open` | 파일 열기 IPC | 공용 runtime 경로 | 이미 공용 runtime이 기록, 중복 없음 |
| `tree_toggle` | 트리 펼치기·접기 | `domains::explorer_search` `TreeToggle` | 기록 |
| `tree_reveal` | 트리 reveal | `domains::explorer_search`의 세 곳, `explorer::create_entry`·`rename_entry` | 기록. 갱신(2026-12-13): `create_entry`의 span이 함수 끝까지 살아 새 파일 탭 열기(`layout_open_tab`)까지 쟀던 것을 `tree_reveal` 호출 블록으로 좁혔습니다 |
| `git_status` | Git status IPC | 공용 runtime 경로 | 이미 공용 runtime이 기록, 중복 없음 |
| `search_run` | 검색 실행 IPC | `domains::explorer_search` `SearchRun` | 기록. 전용 검사 없음 |
| `search_list_files` | 파일 목록 | `domains::commands` `ListProjectFiles` | 기록 |
| 팔레트 열기 | Tauri frontend `palette.open` | 대응 계측 없음 | 수동 판정(자동 비교하지 않음, 체크시트 N에서 두 앱 release 중앙값 비교) |
| `pty.output_bytes`·`pty.output_chunks`·`pty.scan_events` | PTY 출력 | `terminal_host` 출력 콜백·프레임 전달 콜백 | 기록. `scan_events`는 다른 스캐너(alacritty 기반) 이벤트를 프레임 전달 시점에 셈 |
| `lsp_send` | LSP IPC 호출 | 대응 없음 | 미기록. native는 메시지를 `crates/taide-lsp` 안에서 만들어 보내 앱 쪽 1:1 지점이 없음 |
| `setup.locale_warm` | locale 예열 | 대응 없음 | 미기록. native는 부팅 때 카탈로그를 미리 읽지 않음 |
| `command.unlisted` | Tauri IPC 전용 | 대응 없음 | 미기록. Tauri IPC 전용 |

### 8.2 검사

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... perf_local_tests -- --test-threads=2` | 6 통과, 0 실패, 1494 filtered out |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps ... -- -D warnings` | 통과(경고는 vendored crate의 기존 경고뿐) |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets ...` | 통과 |

- 6 검사: 파일 열기, 프로젝트 열기, 트리 펼치기, Git status, 검색(`search_list_files`) 각각 게이트 off 0·on +1, 메인 창 게이트 off 0. TreeReveal·SearchRun·SetupStateRestore·SetupDeferredRestore·PTY counter는 전용 검사가 없어 이 6건의 범위가 아닙니다. 갱신(2026-12-13): 메인 창 검사는 off 0·on 1로 바뀌었고, TreeReveal(`create_entry` 경계)·SetupDeferredRestore 검사 2건을 더해 8건입니다. SearchRun·SetupStateRestore·PTY counter는 여전히 전용 검사가 없습니다.
- 게이트 on 검사는 전역 perf registry를 켜고 최대 7회 재측정해 정확히 1일 때만 통과합니다(다른 테스트와 병렬 간섭 회피). 트리·Git·검색 off 검사는 250ms 고정 대기 뒤 0을 확인합니다(프레임 진행·ready 조건을 쓰는 후속 보완이 필요한 테스트 부채).
- 갱신(2026-12-13): 위 재시도와 고정 대기를 없앴습니다. 각 검사는 자기 자신만 다시 실행하는 자식 테스트 프로세스에서 돌아 전역 registry에 다른 검사의 기록이 섞이지 않고, off·on 모두 앱 상태의 완료 신호(파일 적재, 프로젝트 등록과 그 뒤에 넣은 트리 펼치기 응답, 트리 펼침, Git 캐시 응답 시각, 파일 목록 revision)를 기다린 뒤 정확히 0과 1을 단언하고, 완료 신호 시점과 3프레임 뒤의 기록 수가 같은지도 단언합니다(프로젝트 등록만으로는 span이 끝나기 전이라 리뷰 반영에서 바꿈). 메인 창 검사는 hook으로 시작 시각을 남긴 뒤 off 0·on 1을 단언하고, `setup.deferred_restore`와 `create_entry`의 `tree_reveal` 경계 검사를 더했습니다(QA `2026-12-13-native-lane-fix-desktop-perf.md`).
- 실행하지 않은 것: 앱 전체 lib·통합 검사(메인 병합 게이트), `search_run` 전용 검사(명령 구성이 복잡해 기록만), `setup.main_window` 실제 실행 검사(컴파일만). 갱신(2026-12-13): `setup.main_window`는 hook과 기록 함수를 지나는 검사가 생겼고(8.1 표), 실제 창을 띄우는 부팅 전체 실행만 남았습니다.
- 31-B4는 partial입니다. 수치 측정·판정은 사용자 release 실기 몫입니다.

## 9. 수정 이력

- 첫 빌드: `terminal_surface.rs` 안 검사의 `effect_ports` 호출 하나가 새 인자를 빠뜨려 E0061(종료 101). 그 호출에 보이는 flag를 넘겨 고침.
- `프레임_끝은_…` 검사가 한 번 실패(종료 101, "프레임 시작 뒤에 도착한 응답은 다음 프레임 몫이다" left 1 right 0): 1차 구현이 LSP 도착 시각과 프레임 시작 시각(µs)을 `<=`로 비교해, 같은 µs 안의 도착을 그 프레임 몫으로 셌습니다. `begin_frame`이 그때까지의 도착을 가져가는(claim) 방식으로 바꿔 시각 비교를 없앴고, 프레임 시작의 시각 읽기와 echo 시각 읽기도 함께 없앴습니다. 고친 뒤 10개 통과.
- 1차 구현의 게이트 on 프레임 할당(`visible_tabs`의 `HashSet`·`Vec`)을 할당 없는 트리 판정으로 바꾸고, revision 합을 키가 대기 중일 때만 계산하도록 바꿈. host 재연결 뒤 LSP bridge repaint도 감쌈.
