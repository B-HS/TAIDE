# 2026-12-13 native lane fix-desktop-2 2/3: scroll (followups-gateb4-12)

lane `fix-desktop-2`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-2`(브랜치 `lane/fix-desktop-2`). 시작 때 미커밋 변경은 앞 묶음(1/3 fonts)의 글꼴 파일·문서뿐이었고 그대로 두고 이어서 작업했습니다. 이 묶음은 그 파일을 건드리지 않았습니다. 출발점은 `2026-12-13-native-lane-fix-desktop-perf.md`(이하 "앞 QA") 2.6절과 8절 1번입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| followups-gateb4-12 | fixed. 사용자 결정(2026-12-13 "추천방향으로")대로 `scroll_frame` 표본을 "스크롤 프레임 끝 사이 간격"에서 "스크롤 프레임의 작업 시간(`frame_ui` 그리기 시작 → 끝)"으로 바꿨습니다. 기준 p95 16.7ms는 그대로입니다. 스크롤 프레임 판정 두 지점(raw input hook의 원시 휠, `frame_ui` 맨 앞의 `smooth_scroll_delta`)은 그대로 씁니다. 실제 release 수치는 사용자 실기(6절) | `native/taide-native-app/src/perf_latency.rs`, `src/application.rs`, `src/application-perf-latency-tests.rs`, `docs/utils/2026-12-04-native-gate-b4-verdict.ts`, `…-verdict.test.ts`, `docs/quality-assurance/2026-12-03-native-gate-b4-measurement.md`, `…-instrumentation.md` | 앱 lib `perf_latency::tests::스크롤_프레임은_그리기_시작부터_끝까지의_작업_시간을_기록하고_프레임_사이_vsync_대기는_넣지_않는다`(새 검사), `perf_latency::tests::프레임_끝은_반영된_입력과_프레임_시작_전에_도착한_응답만_표본으로_만든다`(스크롤 단언을 새 정의로), `application::perf_latency_tests::실제_app의_스크롤_프레임_표본은_휠_프레임마다_하나이고_그_프레임을_그린_ui_pass_시간을_넘지_않는다`(새 검사), 기존 실제 App 스크롤 검사 3개(기대값을 새 정의로), `bun test` `scroll frame은 스크롤 프레임의 그리기 시작→끝 작업 시간으로 정의하고 16.7ms 기준을 그대로 쓴다`(새 검사) |

지운 검사: `perf_latency::tests::프레임을_놓치지_않은_60hz_간격도_흔들림만으로_scroll_frame_p95가_16_7ms_기준을_넘는다`. 간격 정의의 문제를 보이던 근거 검사였고(앞 QA 2.6절·9절), 새 정의에서는 의미가 없어 묶음 지시대로 지웠습니다. 같은 60Hz·±45µs 흔들림 조건은 새 검사가 프레임 시작 시각으로 그대로 씁니다.

## 2. 근거

- 사용자 결정: `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md` 2번의 갱신 줄 "scroll frame 지표는 스크롤 프레임의 작업 시간(프레임 그리기 시작부터 끝까지)으로 재고 기준 p95 16.7ms는 그대로 둡니다". 기각된 안은 120Hz 고정, 놓친 vsync 비율.
- 채택한 안의 구간: 앞 QA 8절 1번 (a) "지표를 프레임 작업 시간(스크롤 입력이 든 프레임의 `frame_ui` 시작→끝)으로 바꾸고 기준 16.7ms를 그대로 적용"과 검토 finding 수정 제안 "프레임 작업 시간(frame_ui 시작→끝)"(`docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-perf.md` 268-270행)을 그대로 따랐습니다. 사용자가 고른 "추천방향"이 이 (a)입니다.
- 원본(Tauri)에는 이 계측이 없습니다(verdict `tauri: "원본 계측 없음, 절대 기준만 적용"`). 그래서 Tauri 계측은 바꾸지 않았습니다.
- vsync 대기의 위치: vendored eframe `native/vendor/eframe/src/native/wgpu_integration.rs` 767행 `integration.update`(egui pass: `logic` → `ui` → `frame_ui`)가 끝난 뒤 813행 `tessellate`, 824행 `painter.paint_and_update_textures`가 vsync 대기 시간(`vsync_secs`)을 돌려줍니다. eframe도 865행에서 프레임 시간에서 `vsync_secs`를 뺍니다. 새 표본의 끝은 `frame_ui` 끝이므로 이 대기와 그 뒤 다음 프레임 입력까지의 시간이 모두 빠집니다. 이전 정의(끝 → 다음 끝)는 그 대기를 포함해 60Hz 화면에서 프레임을 놓치지 않아도 16,667µs 주변에 흔들렸습니다.

## 3. 구현

- `perf_latency.rs`
    - `Recorder.last_scroll_frame_us`(직전 스크롤 프레임 끝)를 없애고 `scroll_draw_started_us`(이번 스크롤 프레임의 그리기 시작)를 뒀습니다.
    - `Recorder::begin_draw()`(공개, 영어 doc 주석): 이번 프레임이 스크롤 프레임(`scroll_input` 표시)일 때만 시각을 1회 읽어 그리기 시작으로 적습니다. 스크롤 프레임이 아니거나 게이트가 꺼지면 시각을 읽지 않습니다(게이트 off에서는 `note_scroll`이 표시를 세우지 않고 `now_us`도 `None`).
    - `finish_frame()`은 시각을 읽어 `finish_frame_at(now)`에 넘깁니다(검사가 시각을 주입하려고 나눈 것, `arrive_at`과 같은 방식). 스크롤 부분은 `scroll_input`을 내리고, 그리기 시작이 적혀 있으면 `끝 − 시작`을 `ScrollFrame`에 기록합니다. 다른 지표의 처리 순서는 그대로입니다.
- `application.rs` `note_latency_scroll_frame`(1408행, `frame_ui` 1342행 맨 앞에서 호출): 게이트 확인 뒤 `smooth_scroll_delta` 판정을 하고 바로 `begin_draw()`를 부릅니다. 두 판정 지점(raw hook은 egui pass 전, 이 지점은 `frame_ui` 맨 앞)이 모두 끝난 뒤이므로 스크롤 프레임 여부가 확정된 시점입니다. 끝은 기존대로 `frame_ui` 끝의 `finish_latency_frame`(1385행)입니다.
- 실제 앱 경로: `main.rs` → `NativeApplication`(생성자에서 `latency = perf_latency::global()`) → eframe `App::ui` → `frame_ui` → `note_latency_scroll_frame`·`finish_latency_frame`. 최소화로 `update_logic_only`만 돈 프레임은 `frame_ui`가 없어 표본이 없고, raw hook이 세운 표시는 다음 `frame_ui`의 `begin_draw`까지 남습니다.
- `verdict.ts`: 행 이름 `scroll frame p95` → `scroll frame 작업 시간 p95`, 기준 설명에 "표본 = 스크롤 입력이 든 프레임의 그리기 시작→끝(frame_ui, vsync 대기 제외)"을 붙였습니다. 기준 값 16,700µs·실행 수·표본 수는 그대로입니다.

## 4. 실패 검사 → 통과 기록

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-2`, 앱 lib 검사는 `-- --test-threads=2`.

1. 고치기 전 기준(앞 묶음 변경 포함, 검사 수정 전): `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib … perf_latency -- --test-threads=2` → 17 passed, 0 failed, 1420 filtered out.
2. 새 검사·새 기대값을 쓰고 `begin_draw`·`finish_frame_at` 자리만 만든 상태(표본은 아직 이전 간격 정의, 앱 배선 없음): 같은 명령 → 12 passed, 6 failed.
    - `스크롤_프레임은_그리기_시작부터_끝까지의_…`: `left: 97, right: 99`(간격 정의는 첫 프레임과 끊긴 뒤 첫 프레임에 표본이 없음)
    - `프레임_끝은_반영된_입력과_…`: `left: 2, right: 4`
    - 실제 App 4개(편집기 휠, raw hook 휠, `frame_ui` 맨 앞 휠, 새 ui pass 검사): 모두 `left: 3, right: 4`
3. 표본을 작업 시간 정의로 바꾸고 앱 배선은 아직 안 한 상태: 같은 명령 → 14 passed, 4 failed. 실제 App 4개가 모두 `left: 0, right: 4`. 기록기 단위 검사만으로는 배선 결함을 못 잡고 실제 App 경로 검사가 잡음을 확인했습니다.
4. `note_latency_scroll_frame`에 `begin_draw()` 배선 뒤: 같은 명령 → 18 passed, 0 failed, 1420 filtered out(17 − 지운 1 + 새 2).
5. verdict: `bun test /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-2/docs/utils/2026-12-04-native-gate-b4-verdict.test.ts`(cwd 메인 저장소). 행 이름·기준 설명을 바꾸기 전 → 25 pass, 3 fail(`scroll frame 작업 시간 p95 row not found` 3건). 바꾼 뒤 → 28 pass, 0 fail. 앞 QA 마지막 기록은 27 통과였고 새 검사 1개가 더해졌습니다.

## 5. 검증

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path …/native/taide-native-app/Cargo.toml --lib … perf_latency -- --test-threads=2` | 18 passed, 0 failed, 1420 filtered out(고치기 전 17 passed) |
| `cargo check --quiet --manifest-path …/native/taide-native-app/Cargo.toml --all-targets …` | 종료 0, 경고는 vendored crate의 기존 경고뿐 |
| `cargo fmt --manifest-path …/native/taide-native-app/Cargo.toml -- --check` | 통과(출력 없음) |
| `bun test …/docs/utils/2026-12-04-native-gate-b4-verdict.test.ts` | 28 pass, 0 fail |

- UI crate·`taide-model`·`native/taide-remote-web`는 바꾸지 않아 UI crate 검사와 remote-web wasm check는 이 묶음에서 다시 돌리지 않았습니다.
- 사용자에게 보이는 문구를 더하지 않아 `string_audit`는 돌리지 않았습니다.
- 필터 없는 앱 전체 검사는 메인 병합 몫입니다(lane 규칙).
- `bun test`: lane 절대 규칙의 bun 허용은 "원본 대조 oracle·자료 표 생성용 .mjs"이지만, 묶음 지시가 판정 script의 검사를 고치라고 했고 앞 lane(fix-desktop perf)도 같은 명령으로 실행했습니다. 패키지 설치·네트워크·파일 쓰기 없이 검사만 돌렸습니다.

## 6. 정의의 범위와 한계(원본과 다르게 둔 점 포함)

- 원본에는 이 지표가 없으므로 원본과 다른 점은 없습니다. 아래는 새 정의가 재는 구간입니다.
- 시작은 `frame_ui` 맨 앞(두 스크롤 판정 직후)입니다. 같은 egui pass의 `logic`(`begin_frame`·`background_tick`)과 egui의 pass 시작 처리, raw input hook은 빠집니다. 채택 안 (a)가 "`frame_ui` 시작→끝"이기 때문입니다.
- 끝은 다른 지표와 같은 `frame_ui` 끝입니다. tessellation, GPU 제출, present, vsync 대기, compositor는 빠집니다(계측 QA 6절 첫 항목과 같은 한계). vendored eframe을 바꾸지 않는 범위 때문입니다.
- 스크롤 프레임 판정 범위(메인 창만, 스크롤바 끌기 제외, 편집기·탐색기·터미널 구분 없음)는 앞 QA와 같습니다.
- 게이트 on 비용: 스크롤 프레임에서만 시각 읽기 1회가 늘어 프레임당 최대 2회입니다. 스크롤 아닌 프레임은 이전과 같이 1회입니다.

## 7. 사용자 실기 항목

1. 60Hz 외부 화면과 ProMotion(120Hz) 내장 화면에서 같은 조작(`TAIDE_PERF=1` release, 측정 문서 4절의 `text-50mb.txt` 처음→끝 스크롤, 탐색기 10,000행, 터미널 scrollback)을 하고 종료 뒤 `native-latency.json`의 `scroll_frame`을 비교합니다. 기대: 실행당 `count` ≥ 1,000이고, 두 화면의 p95 차이가 화면 주기(16.7ms ↔ 8.3ms) 차이만큼 벌어지지 않습니다. 근거: 자동 검사는 headless 하네스라 실제 vsync·winit 관성 스크롤이 없고, 새 정의가 주사율과 무관하다는 것은 주입 시각 검사로만 확인했습니다.
2. 같은 실행에서 verdict 표의 `scroll frame 작업 시간 p95` 행 기준 설명에 "vsync 대기 제외"가 보이는지 확인합니다(자동 검사 `formatReport` 단언이 있음, 실제 측정 디렉터리로는 미실행).

## 8. 테스트 부채

- 실제 App 검사는 "표본 ≤ 그 프레임을 그린 ui pass(`paint`) 벽시계 시간 + 1µs(µs 절사)"라는 상한만 단언합니다. 시작 지점이 `frame_ui` 안에서 더 늦게(예: `finish_latency_frame` 바로 앞) 옮겨져 표본이 짧아지는 결함은 잡지 못합니다. 시작 지점이 `frame_ui` 앞(`logic`)으로 옮겨지면 `frame_ui` 맨 앞 휠 검사가 표본 0으로 실패합니다(그 검사는 raw hook을 거치지 않아 `logic` 때 스크롤 표시가 없음, 코드 경로상 판단이며 변이 실행은 하지 않음). 재현 조건: `begin_draw` 호출 위치 변경. 남은 위험: 측정값이 작게 나와 기준을 잘못 통과. 실행 시점: 31-B4 실측 전 계측을 다시 고칠 때.
- vsync 대기 제외는 주입 시각 단위 검사로 결정적으로 확인했고, 실제 App 경로에는 프레임 사이 대기를 넣는 검사가 없습니다(sleep으로 대기를 만들지 않는다는 lane 검사 원칙). 실제 vsync는 7절 1번 실기로 확인합니다.

## 9. 문서 갱신

- 계측 QA `2026-12-03-native-gate-b4-instrumentation.md`: 2절 표의 `scroll_frame` 행을 새 정의로 고치고 갱신 줄, 5절 프레임당 비용 줄.
- 측정 QA `2026-12-03-native-gate-b4-measurement.md`: 4절 갱신 줄, 7절 표의 행 이름.
- 영역 문서 `docs/handoff/native-completion/20-gates-31-33.md` 31-B4 절에 갱신 줄.
- 범위 밖 최소 변경: 앞 QA `2026-12-13-native-lane-fix-desktop-perf.md` 2.6절에 지운 근거 검사와 새 정의를 가리키는 갱신 한 줄. 그 문서가 지운 검사 이름을 근거로 들고 있어 찾는 사람이 헛걸음하지 않게 하려는 것입니다.
- 기능표 `2026-10-09-native-function-matrix.md`: 31-B4나 `scroll_frame`을 근거로 드는 행이 없어(`rg -n "scroll_frame"` 결과 없음, `31-B4`는 shell-12·commands-ui-82 행의 keypress→paint 실기와 shell-100 행의 RSS 비교 실기 언급뿐) 바꾸지 않았습니다. 31-B4 상태는 20 문서가 추적합니다.
- 31-B4는 여전히 partial입니다(남은 것: 사용자 release 실측과 판정, burst 중 입력 측정 방법 결정).
