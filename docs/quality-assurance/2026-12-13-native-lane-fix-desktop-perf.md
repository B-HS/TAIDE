# fix-desktop lane 묶음 perf (2026-12-13)

> 작성일: 2026-12-13 · lane `fix-desktop` 1/2 · 기준: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-perf.md`(finding 12건 전문), 판정 기준 `docs/acknowledge/2026-12-03-native-perf-gate-criteria.md`(바꾸지 않음), 사용자 결정 `docs/acknowledge/2026-12-13-native-review-session-instructions.md`.
> 줄 번호는 이 묶음 작업 뒤의 worktree 기준입니다.

## 1. finding 판정 표

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| followups-gateb4-1 | fixed | `perf_latency.rs`, `application.rs`(raw hook·`frame_ui` 맨 앞·`finish_latency_frame`) | `application::perf_latency_tests::실제_app의_편집기_휠_스크롤은_편집기가_delta를_소비한_프레임도_scroll_frame_표본으로_센다`(두 지점 함께), `…::실제_app의_raw_input_hook이_받은_휠은_egui에_닿기_전에_빠져도_scroll_frame_표본으로_센다`(raw hook 단독), `…::실제_app의_frame_ui_맨_앞은_raw_hook을_거치지_않은_휠도_smooth_scroll_delta로_scroll_frame_표본으로_센다`(`frame_ui` 맨 앞 단독, 리뷰 반영 10절에서 추가), `perf_latency::tests::프레임_끝은_반영된_입력과_프레임_시작_전에_도착한_응답만_표본으로_만든다` |
| followups-gateb4-2 | fixed | `domains/explorer_search.rs`(`RestoreWatchers` span) | `application::perf_local_tests::실제_app_시작의_워처_복원_예약은_setup_deferred_restore를_게이트_on에서만_1_늘린다`(기록 횟수), 경계는 정적 대조(2.2절) |
| followups-gateb4-3 | fixed(overclaim 정정) | `docs/utils/2026-12-04-native-gate-b4-verdict.ts`, 측정·계측 QA 문서 | `bun test` `터미널 지표는 일반 입력 근사로 판정하고 64KiB burst 중 입력은 통과 값이 있어도 수동 판정으로 남긴다` |
| followups-gateb4-4 | fixed | `verdict.ts` `evaluateRssGrowth` | `bun test` `순환 표식이 있는 로그가 3개를 넘으면 모두 평가해 4번째 이후 회차의 상승도 미달로 본다` |
| followups-gateb4-5 | fixed | `perf_latency.rs`(`terminal_echo`·`begin_frame`·`finish_frame`) | `perf_latency::tests::프레임이_없던_동안_5초를_넘긴_터미널_입력은_뒤늦은_출력이_와도_표본으로_만들지_않는다`(수정 전 실패 기록 4.1절), `…::시간_초과로_지운_입력의_늦은_echo는_그_뒤_새_입력을_echo_없이_가져가지_않는다`(수정 전 실패 증거 없음: `terminal_echoed`에 u64를 `store`하므로 수정 전 타입으로는 컴파일되지 않아 4.1절 목록에 없음, 10.4절) |
| followups-gateb4-6 | fixed | `perf_latency.rs` `visibility`, `terminal_surface.rs` attach·restart 두 곳 | `perf_latency::tests::게이트가_꺼지면_터미널_attach가_표시_flag를_남기지_않아_닫힌_탭이_쌓이지_않는다` |
| followups-gateb4-7 | fixed | `explorer.rs` `create_entry`(범위 밖 최소 변경, 7절) | `application::perf_local_tests::탐색기_새_파일_만들기의_tree_reveal_구간은_탭_열기_layout_기록_전에_끝난다` |
| followups-gateb4-9 | fixed | `verdict.test.ts` | `bun test` `회차마다 값이 달라도 양 앱의 7회 중앙값만으로 판정하고 최댓값·최솟값·평균을 쓰지 않는다`, `회차마다 값이 달라도 native 7회 중앙값을 Tauri 7회 최악과 비교한다` |
| followups-gateb4-10 | fixed | `application-perf-local-tests.rs` | `application::perf_local_tests::메인_창_기록은_hook이_남긴_시작_시각으로_게이트_on에서만_setup_main_window를_1_늘린다` |
| followups-gateb4-11 | partial(uncertain → 결함 판정, 리뷰 반영 10.5절: WebKit macOS 실기 확인과 사용자 결정 남음, 8절 3번) | `terminal_fonts.rs` `styled_data`·`styled_chain`, `terminal_surface.rs` 기존 검사 기대값(원본 근거, 4.3절) | `terminal_fonts::tests::terminal_fonts는_굵은기울임_face가_없으면_css_글꼴_매칭처럼_굵은기울임_자리를_기울임_face로_채운다`, `terminal_surface::tests::글꼴_로더가_주입한_face로_만든_정의를_set_fonts하면_…` |
| followups-gateb4-12 | deferred(기준 자체 문제, 사용자 결정 필요) | 코드 변경 없음 | 근거 검사 `perf_latency::tests::프레임을_놓치지_않은_60hz_간격도_흔들림만으로_scroll_frame_p95가_16_7ms_기준을_넘는다` |
| test-quality-6 | fixed | `application-perf-local-tests.rs` 전면 재작성, 리뷰 반영 10.1절(프로젝트 열기 완료 신호를 span이 끝난 뒤의 순차 worker 응답으로 바꾸고 `measure`가 완료 신호 시점의 기록 수를 단언) | `application::perf_local_tests` 8건(재시도·고정 sleep 없음) |

## 2. 원본·흐름 근거

### 2.1 스크롤 판정 지점(followups-gateb4-1, 메인 채택 결정 2)

- eframe 흐름: `native/vendor/eframe/src/native/epi_integration.rs` 378-392 `prepare_raw_input`이 pass 전에 `raw_input_hook_with_replay`를 부르고, 302-329 `update`가 `run_ui` 안에서 `App::logic` → `App::ui` 순서로 부릅니다.
- egui 입력: `native/vendor/egui-input/src/input_state/mod.rs` 398-468 `begin_pass`가 원시 `MouseWheel`을 `wheel` 상태로 모아 `smooth_scroll_delta`를 만들고, 642-675 `take_scroll_delta_immediate`(편집기 `taide-native-ui/src/editor-scroll.rs` 151)가 그 값을 0으로 만듭니다. 239-241 문서대로 ScrollArea도 소비한 delta를 0으로 지웁니다.
- 터미널: `terminal_surface.rs` 2140-2181 `capture_raw_input`이 터미널 위 휠 이벤트를 `RawInput`에서 빼 egui에 닿지 않게 하고, 3934가 남은 `smooth_scroll_delta.y`를 0으로 만듭니다.
- 그래서 판정 지점은 두 곳입니다. (a) `raw_input_hook`의 첫 문장 근처(터미널 capture 전): 원시 `MouseWheel`(delta ≠ 0)이 있으면 스크롤 프레임. (b) `frame_ui` 맨 앞(어느 위젯보다 먼저): `smooth_scroll_delta ≠ 0`이면 스크롤 프레임(휠 smoothing이 이어지는 프레임 포함). `App::logic`은 제품에서 같은 pass 안이지만 검사 하네스(`project_rail_tests::step`)는 `logic`을 pass 밖에서 부르므로 `frame_ui` 맨 앞을 택했습니다. 두 지점 사이의 `logic`·플러그인 `on_begin_pass`는 스크롤 delta를 소비하지 않습니다.
- 지점별 검사(리뷰 반영 10.2절): (a) 단독은 `…raw_input_hook이_받은_휠은_egui에_닿기_전에_빠져도_…`(이벤트를 egui에 넘기지 않음), (b) 단독은 `…frame_ui_맨_앞은_raw_hook을_거치지_않은_휠도_…`(하네스 `step`이 raw hook 없이 `logic`과 `paint`만 부르므로 휠은 egui pass의 `smooth_scroll_delta`로만 보임), 두 지점 함께는 편집기 휠 검사입니다. 처음 제출 때는 (b) 단독 검사가 없었습니다. 두 App 검사 모두 프레임마다 raw hook에 원시 휠을 넣으므로, 코드 경로상 `note_latency_scroll_frame`이 빠져도 통과합니다(변이 실행은 하지 않음).

### 2.2 `setup.deferred_restore` 경계(followups-gateb4-2, 메인 채택 결정 3)

- Tauri: `src-tauri/src/lib.rs` 976-980에서 span이 `restore_auxiliary_windows`·`restore_project_watchers`·`refresh_password_configured_cache` 호출을 감싸고, `src-tauri/src/domain/project/commands.rs` 680-690 `restore_project_watchers`는 상태를 읽은 뒤 `TaskSupervisor::spawn("project-watchers-restore", …)`로 워처 구축을 넘기고 돌아옵니다. 즉 span은 동기 준비와 spawn 시간만 잽니다.
- native: `domains/explorer_search.rs` `Command::RestoreWatchers`의 span을 spawn된 작업 안(워처 구축 전체 + repaint)에서 worker의 `spawn_transient` 호출 구간으로 옮겼습니다. 같은 의미의 지점(워처 복원 예약)입니다.
- 남는 차이: native는 보조 창 복원과 원격 비밀번호 캐시 갱신을 이 지점에서 하지 않아 span에 들어가지 않습니다(native 보조 창은 layout으로 그릴 때 열림). 부팅 행은 `setup.*` 합이라 이 차이는 Tauri 쪽이 조금 큰 방향입니다.

### 2.3 터미널 burst(followups-gateb4-3)

- 결정 문서 18행의 지연 지표에 "터미널 burst 중 입력"이 있고 parity plan 9절 기준은 "터미널 64KiB burst 중 입력 p95 50ms"입니다. 기록기 `perf_latency::terminal_updated`는 모든 출력 콜백에서 `terminal_echo`를 부르므로 burst 중에는 다음 청크가 곧바로 echo로 잡힙니다. 출력 내용이 그 입력의 echo인지 판정하려면 화면 그리드 반영을 추적하는 새 계측이 필요합니다(이 묶음의 범위 밖, 8절 needsUserDecision).
- 그래서 verdict의 기존 행 이름을 `터미널 입력 → paint p95(일반 입력)`으로 바꾸고 기준 문구에 "echo = 입력 뒤 첫 터미널 출력(burst 구분 없음)"을 적었으며, `터미널 64KiB burst 중 입력 p95` 행을 따로 두어 항상 표본 부족·수동 판정으로 표시합니다(팔레트 행과 같은 방식). 일반 입력 행이 통과해도 burst 기준을 대신하지 않습니다.

### 2.4 RSS 증가 횟수(followups-gateb4-4, 메인 채택 결정 4)

- 결정 5는 "3회 모두 0"이고 측정 문서 7절은 7회 로그 모두에 표식을 안내했습니다. verdict는 이제 `# file-cycle 1..5` 표식이 있는 로그 전부를 평가합니다(3개 미만이면 표본 부족, 한 로그라도 마지막 3회가 계속 오르면 미달). 측정 문서 6·7절을 같은 규칙으로 고쳤습니다.

### 2.5 굵은기울임 face(followups-gateb4-11)

- 원본 그리기: `node_modules/@xterm/addon-webgl/src/TextureAtlas.ts` 500-503이 `${italic ? 'italic' : ''} ${fontWeightBold 또는 fontWeight} ${size}px ${fontFamily}` 글꼴 문자열로 canvas 2D에 한 번 그립니다. face 선택은 WebKit의 CSS 글꼴 매칭이 합니다.
- CSS 글꼴 매칭 순서: CSS Fonts 3 §5.2 4단계는 font-stretch → font-style → font-weight 순으로 후보를 좁힙니다. 저장소가 쓰는 fontdb가 그 절을 그대로 구현합니다(`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/fontdb-0.24.0/src/lib.rs` 1209-1278, 1209행 주석에 `REC-css-fonts-3-20180920/#font-style-matching`). Regular·Bold·Italic만 있는 패밀리에 `italic bold`를 요청하면 style 단계에서 Italic만 남고 weight 단계는 그 Italic을 고릅니다. 굵기는 그 뒤 합성됩니다.
- 판정: native는 같은 fontdb 질의로 Italic face를 찾고도 `wght` 축이 없으면 버리고 Bold face에 기울임을 합성했습니다(followups-5 QA 3절의 "메인 지시", 같은 QA 2.2절이 WebKit 소스를 보지 못했다고 적음). CSS 순서와 다르므로 결함으로 판정해 Italic face를 쓰게 고쳤습니다. WebKit의 실제 macOS 경로는 저장소 안에서 소스로 확인할 수 없어(네트워크 금지) 사용자 실기 항목(6절 3번)으로 남깁니다.

### 2.6 scroll frame 기준(followups-gateb4-12)

- 지표 정의는 gate-b4 lane 지시(`docs/utils/2026-12-03-native-lanes/prompts/gate-b4.md` 79행 "스크롤하는 동안의 프레임 간격")이고 기준은 parity plan 9절 "scroll frame p95 16.7ms 이하"입니다. 원본(Tauri)에는 이 계측이 없습니다(verdict `tauri: 원본 계측 없음`).
- 60Hz 화면에서 vsync에 맞춰 프레임을 하나도 놓치지 않아도 간격은 16,667µs 주변에 흔들리고, 히스토그램은 구간 상한(100µs 단위, 최댓값으로 자름)으로 보고하므로 16,700µs 이상 표본이 5%를 넘으면 미달입니다. 근거 검사는 ±45µs만 흔들린 100표본에서 p95가 16,712µs(> 16,700)로 보고됨을 단언합니다.
- 이것은 계측 결함이 아니라 기준과 지표 정의의 조합 문제이므로 메인 채택 결정 5대로 코드를 바꾸지 않고 needsUserDecision에 올립니다(8절).
- 갱신(2026-12-13, fix-desktop-2 scroll): 사용자가 8절 1번 (a)를 골라 지표를 스크롤 프레임 작업 시간(`frame_ui` 시작→끝)으로 바꿨고, 위 근거 검사는 지웠습니다. QA `2026-12-13-native-lane-fix-desktop-2-scroll.md`.

## 3. 구현

- `native/taide-native-app/src/perf_latency.rs`
    - `Recorder::note_scroll`(게이트 on에서만 이번 프레임을 스크롤 프레임으로 표시)과 `scroll_input` flag. `finish_frame()`은 인자 없이 그 flag를 꺼내 씁니다. 간격 정의는 그대로입니다.
    - `is_wheel_input`: delta가 0이 아닌 원시 `MouseWheel`.
    - `terminal_echoed`를 `AtomicU64`(echo가 본 입력의 도착 시각)로 바꿨습니다. `begin_frame`은 그 도착 시각과 같은 pending만 `compare_exchange`로 가져갑니다. 시간 초과로 지운 입력의 늦은 echo가 다음 새 입력을 echo 없이 가져가지 않습니다. `finish_frame`은 가져간 터미널 입력이 `TERMINAL_PENDING_TIMEOUT_US`(5초)를 넘었으면 기록하지 않습니다(프레임이 없던 idle 뒤 거대 표본 방지).
    - `visibility(recorder, flags, tab)`: 게이트가 꺼진 기록기에서는 map에 넣지 않은 flag를 돌려줍니다.
- `native/taide-native-app/src/application.rs`: `raw_input_hook`·`raw_input_hook_with_replay`에서 `arrive_latency_keys` 다음에 `note_latency_wheel`(터미널 capture 전), `frame_ui` 맨 앞에 `note_latency_scroll_frame`, `finish_latency_frame`은 `finish_frame()`만 부르고 `context` 인자를 없앴습니다. 기존 문장 순서는 그대로입니다.
- `native/taide-native-app/src/terminal_surface.rs`: attach·restart 두 곳이 `visibility(global(), …)`를 부릅니다. 기존 검사 하나의 기대값 2칸(4.3절).
- `native/taide-native-app/src/terminal_fonts.rs`: `styled_data`가 굵은기울임 자리에서 찾은 Italic face에 `wght` 축이 없으면 그 정적 face를 그대로 돌려주고(`(FontData, 가중치 instance 여부)`), `styled_chain`이 이미 적재한 정적 Italic face를 같은 `Arc`로 재사용합니다(`is_static_styled`). Italic face가 없는 패밀리의 굵은기울임은 이전처럼 Bold face + 합성 기울임입니다(CSS: style 단계에서 normal로 돌아가 weight로 Bold).
- `native/taide-native-app/src/domains/explorer_search.rs`: `RestoreWatchers` span 위치(2.2절).
- `native/taide-native-app/src/explorer.rs`: `create_entry`의 `TreeReveal` span을 `tree_reveal` 호출 블록으로 좁혔습니다.
- `native/taide-native-app/src/application-perf-local-tests.rs`(test-quality-6, 10, 2, 7):
    - 재시도(`MEASUREMENT_ATTEMPTS` 7)와 250ms `settled()`를 지웠습니다.
    - 원인: 전역 `taide_infra::perf` registry를 같은 테스트 프로세스의 다른 실제 App 검사(파일 열기·Git status 등)가 동시에 쓰고, off 단계가 완료를 기다리지 않았습니다. 각 검사는 `runs_in_child`로 자기 이름만 `--exact --test-threads=1`로 다시 실행하는 자식 테스트 프로세스에서 측정하고, 부모는 자식의 성공과 `1 passed`를 단언합니다. 자식 안에서는 그 검사만 registry를 씁니다.
    - off·on 모두 앱 상태의 완료 신호를 기다린 뒤 `SETTLE_FRAMES` 그리고 정확히 0·1을 단언합니다: 파일 열기(`files`에 경로), 프로젝트 열기(`projects`에 root, on은 새 프로젝트 gamma. 리뷰 반영 10.1절: 이 신호는 span이 끝나기 전에 참이 되어 `OpenProject` 뒤에 넣은 트리 펼치기 응답까지 기다리도록 바꿈), 트리 펼치기(`trees` 행 `expanded`, on은 다른 디렉터리), Git status(`git_state.cache`의 `fetched_at`이 앞 값보다 뒤, 앱의 `refetch`+`observe` 경로), 검색 파일 목록(`palette_files`의 `observe`→`ListProjectFiles`→`accept` revision 증가, 앱 tick과 같은 경로).
    - 메인 창: hook(`main_window_hook`)으로 시작 시각을 남긴 뒤 off 0·on 1.
    - `setup.deferred_restore`: off·on 각각 새 App을 띄우고, host worker가 명령을 순서대로 처리하므로(`host.rs` 261-271) 뒤에 넣은 트리 펼치기의 완료가 앞선 `RestoreWatchers` dispatch 완료를 보장합니다.
    - `create_entry`: 실제 `bootstrap::services`에 layout 변경 이벤트 때 `TreeReveal` 개수를 적는 sink를 넣고, 새 파일 탭이 layout에 기록되는 순간 이미 1이어야 합니다.
- `docs/utils/2026-12-04-native-gate-b4-verdict.ts`: 터미널 행 이름·기준 문구, burst 수동 판정 행, RSS 증가 전체 평가(`isRisingTail`).
- `docs/utils/2026-12-04-native-gate-b4-verdict.test.ts`: 회차별로 다른 값의 중앙값·Tauri 최악 검사 2건, RSS 7개 로그 검사 1건, burst 행 검사 1건. 기존 검사의 행 이름 한 곳을 새 이름으로 고쳤습니다(overclaim 정정, 기대 상태 `pass`는 그대로).

## 4. 실패 검사 → 통과 기록

### 4.1 Rust(앱 lib)

고치기 전 코드에 새 검사를 먼저 넣고 실행한 결과(`cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/fix-desktop -- --test-threads=2 perf_latency perf_local_tests terminal_fonts`): `FAILED. 20 passed; 6 failed; 1393 filtered out`.

| 검사 | 고치기 전 실패 출력 |
| --- | --- |
| `실제_app의_편집기_휠_스크롤은_…` | `left: 0, right: 3` "연속한 휠 프레임 사이 간격마다 표본 하나"(같은 프레임 끝 `smooth_scroll_delta == 0` 단언은 통과: 편집기가 소비) |
| `실제_app의_raw_input_hook이_받은_휠은_…` | `left: 0, right: 3` |
| `탐색기_새_파일_만들기의_tree_reveal_구간은_…` | 자식 프로세스 `left: [0], right: [1]`(탭 layout 기록 순간 TreeReveal 0) |
| `게이트가_꺼지면_터미널_attach가_…` | `assertion failed: flags.is_empty()`(이때는 옛 시그니처로 전역 기록기 off 전제) |
| `프레임이_없던_동안_5초를_넘긴_…` | `left: 1, right: 0` |
| `terminal_fonts는_굵은기울임_face가_없으면_…` | `no entry found for key`(굵은기울임 패밀리 미등록) |

위 표에 없는 `시간_초과로_지운_입력의_늦은_echo는_…`(followups-gateb4-5)는 `terminal_echoed`를 u64로 `store`하므로 수정 전 타입으로는 컴파일되지 않습니다. 그래서 고치기 전 실행 목록에 들어가지 않았고 수정 전 실패 증거가 없습니다(10.4절).

나머지 20건(재작성한 perf_local 6건 + 새 `setup.deferred_restore` 검사 포함)은 고치기 전에도 통과했습니다. `setup.deferred_restore` 검사는 경계 자체가 아니라 한 번 기록되는지를 보므로 고치기 전 코드에서도 경쟁이 유리하게 풀려 통과했고, 경계는 2.2절 정적 대조가 근거입니다.

고친 뒤 결과는 5절 표입니다.

### 4.2 TS(verdict)

- 고치기 전: `bun test …/verdict.test.ts` → `24 pass, 3 fail`(burst 행 없음 2건: 이름을 바꾼 행 `row not found`, RSS: `Expected: "fail" Received: "pass"`).
- 고친 뒤: `27 pass, 0 fail, 81 expect()`.
- followups-gateb4-9의 두 검사는 강화 검사라 고치기 전에도 통과합니다. 구현을 일부러 바꿔 보는 변이 실행은 하지 않았고(04 규칙 1.3), 대신 각 입력에서 다른 통계를 쓰면 결과가 달라짐을 계산으로 확인했습니다.
    - native `[10,100,10,10,100,10,10]` vs Tauri 10×7: 중앙값 10 → 통과. 최댓값 100·평균 35.7이면 미달.
    - native `[22,1,22,1,22,1,22]` vs Tauri 20×7: 중앙값 22 > 21 → 미달. 최솟값 1·평균 13.0이면 통과.
    - native 21×7 vs Tauri `[20,1,20,1,20,1,20]`: Tauri 중앙값 20 → 허용 21 → 통과. Tauri 최솟값·평균(11.9)이면 미달.
    - idle CPU: native 4×7 vs Tauri `[1,1,5,1,1,1,1]`: 최악 5 → 통과. Tauri 중앙값 1·평균 1.6이면 미달. RSS 110,000 vs Tauri 최악 120,000(중앙값 100,000)도 같음.
    - native CPU `[1,9,1,9,1,9,1]`·RSS `[90k,200k,…]` vs Tauri 2%·100,000: 중앙값 1%·90,000 → 통과. 최댓값·평균(4.4%, 137,143)이면 미달. 반전한 입력(중앙값 9%·210,000 vs 최악 5%·150,000)은 미달이고 최솟값이면 통과.

### 4.3 기존 검사 기대값을 바꾼 곳(원본 근거)

`terminal_surface::tests::글꼴_로더가_주입한_face로_만든_정의를_set_fonts하면_셀_그리기가_글자를_그리는_face별로_굵은_기울임_face와_기울임_합성을_고른다`의 `ESC[1;3m d` 칸 2곳:

- 첫 face에 Regular·Bold·Italic만 있는 경우: `(bold, 합성 기울임)` → `(bold-italic 패밀리 = Italic face, 합성 없음)`. 근거 2.5절(CSS 매칭은 style을 먼저 좁힘). 고친 뒤 첫 실행에서 이 단언이 실패했고(`left … (Name("taide-terminal-bold-italic"), false) … right … (Name("taide-terminal-bold"), true)`), 실패 원인이 바로 finding 11의 동작이라 기대값을 원본 근거로 고쳤습니다.
- fallback에만 Italic face가 있는 경우: `(italic 패밀리, 합성)` → `(bold-italic 패밀리, 합성)`. fallback의 굵은기울임 자리가 그 Italic face를 쓰게 되어 패밀리가 등록되고, 'd'는 첫 face(보통 face) 글자라 그대로 기울임 합성입니다. 그려지는 face와 기울임은 바뀌지 않았습니다.

## 5. 실행한 명령과 결과

lane target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop`, 모든 cargo 명령에 `--locked --offline --target-dir <lane target>`.

| 명령 | 결과 |
| --- | --- |
| 고치기 전 기준: `cargo test --quiet … --lib -- --test-threads=2 perf_latency perf_local_tests terminal --skip <휴지통 검사 3개>` | 98 통과, 0 실패, 1314 filtered out |
| 고친 뒤 같은 명령(첫 실행) | 105 통과, 1 실패: 로더 연쇄 검사의 굵은기울임 칸(4.3절, 원본 근거로 기대값 수정) |
| 기대값 수정 뒤 같은 명령 | 107 통과, 0 실패, 1314 filtered out(기준 98 + 새 검사 9) |
| `cargo fmt` 적용 뒤 같은 명령 | 107 통과, 0 실패(perf_local 8건 연속 두 번째 통과, 재시도 없음). 리뷰 반영 10.1절: 이 2회 통과는 프로젝트 열기 경쟁이 없음을 보이지 못했고, 리뷰 반영 작업의 첫 기준 실행에서 그 검사가 실패했습니다 |
| `cargo check --quiet … --all-targets` | 종료 0(vendor 기존 경고만) |
| `cargo clippy --quiet … --all-targets --no-deps … -- -D warnings` | 종료 0(vendor 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 출력 없음(이번에 고친 세 파일만 `cargo fmt`로 정리) |
| `bun test /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop/docs/utils/2026-12-04-native-gate-b4-verdict.test.ts`(cwd 메인 저장소, preload용 node_modules) | 고치기 전 23 통과 → 새 검사 추가 후 24/3 실패 → 고친 뒤 27 통과 |

## 6. 사용자 실기 항목

1. 스크롤 표본: `TAIDE_PERF=1` release로 `text-50mb.txt`를 처음→끝 스크롤, 탐색기 10,000행 스크롤, 터미널 scrollback 스크롤 → 종료 뒤 `native-latency.json`의 `scroll_frame.count`가 실행당 1,000 이상. 근거: 자동 검사는 headless egui 하네스이고 실제 winit 휠·트랙패드 이벤트(phase Start·관성)와 vsync 간격은 실기에서만 나옵니다.
2. 부팅 `setup.deferred_restore`: 두 앱 성능 진단 snapshot에서 값이 같은 자릿수(수 ms 이하)인지. 근거: 경계는 정적 대조만 했습니다.
3. 굵은기울임: Regular·Bold·Italic만 있는(BoldItalic 없는) 글꼴을 터미널 글꼴로 두고 두 앱에서 `printf '\e[1;3ma\e[0m'` → 원본은 기울임 face 글자 모양에 굵기 합성, native는 기울임 face 글자 모양(굵기 합성 없음, 기존 미구현 (1)). 근거: WebKit macOS 글꼴 선택은 저장소 안 소스로 확인할 수 없습니다.
4. 터미널 burst 중 입력: 판정 방법이 정해지면(8절) 체크시트 N에서 수동 기록.

## 7. 범위 밖 최소 변경과 원본과 다르게 둔 점

- `native/taide-native-app/src/explorer.rs`(lane 파일 목록 밖): finding 7의 위치가 이 파일이라 span 블록 한 곳만 바꿨습니다.
- `native/taide-native-app/src/application-perf-latency-tests.rs`(목록 밖): finding 1의 실제 App 검사를 기존 지연 검사 파일에 더했고, `open`을 본문 문자열·편집기 본문 Id를 돌려주는 `open_with`로 나눴습니다.
- `native/taide-native-app/src/terminal_surface.rs`: `latency_visibility` 구간 두 곳과 finding 11로 바뀐 기존 검사 기대값 2칸(4.3절).
- 굵은 face 합성(굵기 합성)은 이전과 같이 미구현입니다. 그래서 굵은기울임 셀은 원본의 "Italic face + 합성 굵기" 대신 "Italic face"로 그려집니다(followups-5 QA (1)과 같은 차이).
- `scroll_frame`은 메인 창(root viewport) 입력만 봅니다. 보조 창(immediate viewport) 스크롤은 1차 구현처럼 세지 않습니다. 근거(리뷰 반영 10.3절): `note_latency_wheel`은 `input.viewport_id`를 거르지 않지만, 앱의 보조 창은 `show_viewport_immediate`(`domains/shell.rs` 1598)로만 열리고 eframe의 immediate viewport 경로(`native/vendor/eframe/src/native/wgpu_integration.rs` 1139-1196 `render_immediate_viewport`)는 app의 raw hook을 부르지 않습니다. raw hook을 부르는 `EpiIntegration::update`의 자식 viewport 경로(`epi_integration.rs` 308·315-318)는 deferred viewport 몫이고, 앱 `src`에는 `show_viewport_deferred` 호출이 없습니다(UI crate 검사 파일에만 있음). `frame_ui` 맨 앞 판정은 root pass의 `context.input`만 읽습니다.
- 원시 휠 판정은 수정키를 보지 않아 ⌘+휠(확대) 프레임도 스크롤 프레임으로 셉니다. 측정 절차는 수정키 없이 스크롤합니다.

## 8. 사용자 결정이 필요한 것(needsUserDecision)

1. followups-gateb4-12, scroll frame 기준의 해석: 지금 정의(스크롤 프레임 끝 사이 간격)로는 60Hz 화면에서 프레임을 놓치지 않아도 p95가 16.7ms를 넘을 수 있습니다(2.6절). 선택지: (a, 추천) 지표를 프레임 작업 시간(스크롤 입력이 든 프레임의 `frame_ui` 시작→끝)으로 바꾸고 기준 16.7ms를 그대로 적용, 화면 주사율과 무관; (b) 간격 정의를 두고 측정 화면을 120Hz로 고정; (c) 간격 정의를 두고 판정을 "놓친 vsync 비율"(간격 > 주기 × 1.5)로 바꿈. 기준 문서(parity plan 9절) 승인 절차 대상입니다.
2. followups-gateb4-3의 후속, 터미널 64KiB burst 중 입력 p95 50ms의 측정 방법: (a, 추천) 체크시트 N의 수동 판정(화면 녹화 등)으로 두기; (b) echo를 입력 바이트가 화면 그리드에 반영된 시점으로 판정하는 계측을 새로 구현.
3. followups-gateb4-11(리뷰 반영 10.5절), 굵은기울임 face가 없는 글꼴의 굵은기울임 셀: 이 묶음의 변경은 followups-5 QA 3절의 메인 지시("굵은기울임 face가 없으면 굵은 face에 기울임 합성")를 뒤집습니다. 근거는 CSS Fonts 3 §5.2 순서와 fontdb 구현이고 WebKit macOS 경로는 저장소 안 소스로 확인하지 못했습니다. 합성 굵기가 미구현이라 Regular·Bold·Italic만 있는 글꼴에서 굵은기울임 셀은 굵기 없는 기울임 글자로 그려집니다. 선택지: (a, 추천) 지금 변경 유지(Italic face, 원본이 CSS 순서대로 Italic face에 합성 굵기를 얹는다면 글자 모양은 같고 굵기만 빠지며, 이 굵기 차이는 terminal-agent-79의 남은 것 (1)과 같은 미구현), 실기 6절 3번으로 확인; (b) 실기 확인 전까지 followups-5 메인 지시(Bold face + 합성 기울임)로 되돌림, 굵기는 맞고 글자 모양이 원본 Italic face와 다를 수 있음.

## 9. 테스트 부채

- 실제 App 터미널 위 휠(attach된 PTY 터미널의 `capture_raw_input` 경로)로 `scroll_frame`이 생기는 검사는 없습니다. raw hook 경로는 이벤트를 egui에 넘기지 않는 검사로 대신했습니다. 재현 조건: 실제 터미널 attach 뒤 wheel target 등록 프레임 다음에 `MouseWheel`. 남은 위험: 터미널 capture가 raw hook 앞으로 옮겨지면 놓침(지금은 `application.rs` raw hook에서 기록 문장이 terminal 호출보다 앞). 실행 시점: 31-B4 실측 전.
- `visibility` 게이트 off는 기록기 단위 검사이고 `Views` attach 경로 전체는 컴파일과 호출부 두 곳의 정적 확인입니다. 실제 attach는 PTY가 필요합니다.
- `setup.deferred_restore` 경계(spawn 구간만)는 정적 대조이고 자동 검사는 기록 횟수만 봅니다.
- `perf_local_tests`는 자식 테스트 프로세스를 띄우므로 테스트 실행 파일을 직접 실행할 수 있는 환경이 필요합니다.
- `perf_local_tests`의 안정성 근거는 리뷰 반영 뒤 이 lane의 연속 실행 3회(10.6절)입니다. 남은 위험: 부하가 큰 CI에서만 드러나는 다른 경쟁. 실행 시점: 메인 병합 게이트에서 `perf_local_tests` 필터를 반복 실행(예: 10회)해 보기를 권합니다.
- `perf_latency::tests::프레임을_놓치지_않은_60hz_간격도_흔들림만으로_scroll_frame_p95가_16_7ms_기준을_넘는다`는 히스토그램만 쓰고 verdict.ts의 기준 값을 `SCROLL_FRAME_THRESHOLD_US = 16_700`으로 복사한, followups-gateb4-12 근거 문서화용 검사입니다. 8절 1번이 정해지면 지우거나 새 지표 정의로 다시 써야 합니다.
- `note_latency_wheel`은 `input.viewport_id`를 거르지 않습니다. 지금은 보조 창이 immediate viewport라 raw hook에 닿지 않지만(7절), 앱이 deferred viewport를 쓰게 되면 그 창의 휠이 다음 root 프레임을 스크롤 프레임으로 표시합니다. 재현 조건: `show_viewport_deferred` 창에서 휠. 실행 시점: deferred viewport를 도입할 때.
- 실행하지 않은 것: 필터 없는 앱 전체 검사·통합 검사(메인 병합 게이트, `create_entry`를 부르는 `tests/explorer.rs` 포함. 통합 검사는 `clippy --all-targets`로 컴파일만 확인), `tests/explorer-delete.rs`, 휴지통 검사 3개, UI crate·remote-web Wasm 검사(UI crate·`taide-model` 변경 없음), `editor` 필터(편집기 코드는 바꾸지 않았고 새 `frame_ui` 기록 문장은 기록기 게이트가 꺼진 검사에서는 분기 하나).

## 10. 수정(리뷰 반영, 2026-12-13)

리뷰의 차단 1건, 과대 판정 4건, 비차단 6건을 실제 코드로 확인했습니다. 이 절에서 바꾼 코드는 검사 파일 두 개(`application-perf-local-tests.rs`, `application-perf-latency-tests.rs`)뿐이고 제품 코드는 바꾸지 않았습니다.

### 10.1 차단: 프로젝트 열기 완료 신호(test-quality-6)

- 리뷰 지적이 맞습니다. `NativeProjects::open`(`projects.rs` 50-65)은 56행에서 span을 연 채 `project_actions::project_open`을 부릅니다. 그 안에서 `*state.projects.write() = projects`(`crates/taide-runtime/src/project_actions.rs` 352)를 한 뒤 `attach_project_capabilities(...).await`(357, `projects.rs` 92-140의 spawn_blocking 워처 구축·lockfile 갱신·`begin_mutation`)와 `ProjectOpened` 발행(367)을 하고 돌아옵니다. span은 `open`이 돌아올 때 drop되고, `PerfRegistry::record_span`(`crates/taide-infra/src/perf.rs` 258-263)은 그때 게이트가 꺼져 있으면 기록하지 않습니다. 옛 완료 신호(`projects`에 root)는 span보다 먼저 참이 됩니다.
- 코드를 바꾸기 전 재현: 리뷰 반영 작업의 첫 기준 실행 `cargo test --quiet … --lib -- --test-threads=2 perf_latency perf_local_tests`가 `FAILED. 23 passed; 1 failed; 1398 filtered out`였습니다. 자식 프로세스 출력은 `src/application-perf-local-tests.rs:337:9` `assertion left == right failed: gate=true left: 0 right: 1`로 리뷰의 실패 시나리오와 같습니다(다른 lane 빌드로 CPU 부하가 큰 상태).
- 실패 검사 먼저: `Scene::measure`가 완료 신호 시점의 기록 수(`at_done`)를 읽고, `SETTLE_FRAMES` 뒤 수가 같은지 단언하게 했습니다(완료 신호 뒤에 구간이 기록되면 실패, 메시지 "완료 신호 뒤에 구간이 기록됨"). 옛 신호를 그대로 두고 `… -- --test-threads=2 perf_local_tests`를 실행한 결과는 `FAILED. 7 passed; 1 failed`였고, 자식 출력은 `src/application-perf-local-tests.rs:150:9` `gate=true: 완료 신호 뒤에 구간이 기록됨 left: 1 right: 0`입니다. 완료 신호 때는 0이었고 3프레임 뒤에 1이 됐습니다. 나머지 measure 기반 검사 4건(파일 열기·트리 펼치기·Git status·검색)은 같은 단언을 통과해, 그 완료 신호가 span 종료 뒤라는 리뷰 판단과 맞습니다.
- 수정: `OpenProject` 뒤에 같은 host worker로 alpha의 트리 펼치기(`TreeToggle`)를 넣고, 완료 신호를 "`projects`에 root가 있고 alpha의 그 트리 행이 펼쳐짐"으로 바꿨습니다(`open_project_then_toggle`, `is_opened_and_expanded`). host worker는 명령 하나를 `dispatch(...).await`로 끝낸 뒤 다음 명령을 받습니다(`host.rs` 261-271). 그래서 `TreeToggled` 응답이 앱에 반영됐다면 앞선 `OpenProject` dispatch(`domains/shell.rs` 214-227, span drop 포함)는 이미 끝났습니다. `setup.deferred_restore` 검사와 같은 방식입니다. off는 `src`, on은 `lib`를 펼칩니다. `accept_explorer_tree`는 열린 프로젝트만 받는데(`domains/explorer_search.rs` 881-897) alpha는 계속 열려 있습니다.
- 리뷰가 예로 든 "`count == 1`을 완료 조건으로" 안은 쓰지 않았습니다. 측정 값 자체를 완료 조건으로 삼으면 off 단계에는 쓸 수 없고, 기록 누락이 기대값 단언이 아니라 10초 시한 초과로만 드러납니다. 순차 worker 신호는 off·on 모두에 같은 뜻이고, 완료 시점 단언(`at_done`)은 늦은 기록과 중복 기록을 함께 잡습니다.
- 통과: `cargo test --quiet … --lib -- --test-threads=2 perf_latency perf_local_tests` → `ok. 25 passed; 0 failed; 1398 filtered out`(기준 24 + 10.2절 새 검사 1). 이어서 `… -- --test-threads=2 perf_local_tests`를 2회 더 실행했고 두 번 모두 `ok. 8 passed; 0 failed; 1415 filtered out`였습니다.

### 10.2 과대 판정: followups-gateb4-1의 `frame_ui` 맨 앞 단독 검사

- 리뷰 지적이 맞습니다. 처음 제출한 App 검사 둘은 모두 프레임마다 원시 `MouseWheel`을 raw hook에 넣으므로, 코드 경로상 `note_latency_scroll_frame`이 빠져도 통과합니다(변이 실행은 하지 않음).
- 새 검사 `application::perf_latency_tests::실제_app의_frame_ui_맨_앞은_raw_hook을_거치지_않은_휠도_smooth_scroll_delta로_scroll_frame_표본으로_센다`: 실제 App에 하네스 `step`으로 휠을 4프레임 넣습니다. `step`은 raw hook 없이 `logic` → `paint`만 부릅니다(`application-project-rail-tests.rs` 151-158, `application-inlay-hints-tests.rs` 32-47). 매 프레임 끝에 `smooth_scroll_delta ≠ 0`을 단언하고(hover한 위젯이 없어 소비되지 않음. 편집기 소비는 hover 조건 `taide-native-ui/src/editor_surface.rs` 3270-3279), 마지막에 `scroll_frame` 표본 3을 단언합니다. 이 프레임에서 스크롤 프레임을 표시할 수 있는 곳은 `frame_ui` 맨 앞의 `note_latency_scroll_frame` 하나뿐입니다.
- 수정 전 실패 증거는 없습니다. 구현을 끄는 변이 실행은 04 문서 1.3절에 따라 하지 않았습니다. 또 이 묶음 전의 코드도 소비되지 않은 delta는 셌으므로, 고치기 전 코드에서도 통과했을 검사입니다. 이 검사는 `frame_ui` 맨 앞 기록이 빠지는 회귀를 막는 보강입니다.

### 10.3 비차단: 보조 창 휠(7절 문장)

- 리뷰 반박: 7절 문장은 지금 앱에서 맞습니다. 근거는 7절에 적었습니다(immediate viewport는 app raw hook을 부르지 않고, 앱은 deferred viewport를 쓰지 않음). deferred viewport를 도입할 때의 위험은 9절 테스트 부채에 적었습니다.

### 10.4 과대 판정: followups-gateb4-5의 수정 전 실패 증거

- 1절 표와 4.1절을 고쳤습니다. 수정 전 실패 기록은 `프레임이_없던_동안_5초를_넘긴_…`에만 있습니다. 경쟁 쪽 검사 `시간_초과로_지운_입력의_늦은_echo는_…`(`perf_latency.rs` 561-584)는 568-570행에서 `terminal_echoed`에 u64를 `store`하므로 수정 전 타입으로는 컴파일되지 않아 실패 증거가 없습니다.

### 10.5 비차단: followups-gateb4-11을 partial로 낮춤

- 코드는 그대로 두고 판정을 partial로 낮췄으며, 8절 3번으로 사용자 결정에 올렸습니다. 남은 것: WebKit macOS 경로 실기 확인(6절 3번)과, followups-5 메인 지시를 뒤집는 것에 대한 결정. 기능표 terminal-agent-79 행에 같은 내용을 덧붙였습니다.

### 10.6 실행한 명령(리뷰 반영)

lane target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop`, 모든 cargo 명령에 `--locked --offline --target-dir <lane target>`.

| 명령 | 결과 |
| --- | --- |
| 고치기 전 기준: `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib … -- --test-threads=2 perf_latency perf_local_tests` | 23 통과, 1 실패(프로젝트 열기 `gate=true left: 0 right: 1`), 1398 filtered out |
| `measure` 완료 시점 단언만 더한 뒤 `… -- --test-threads=2 perf_local_tests` | 7 통과, 1 실패(`완료 신호 뒤에 구간이 기록됨 left: 1 right: 0`) |
| 완료 신호 수정과 새 검사 뒤 `… -- --test-threads=2 perf_latency perf_local_tests` | 25 통과, 0 실패, 1398 filtered out |
| `… -- --test-threads=2 perf_local_tests` 연속 2회 | 매번 8 통과, 0 실패, 1415 filtered out |
| `cargo check --quiet … --all-targets` | 종료 0(vendor 기존 경고만) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 출력 없음 |

- 실행하지 않은 것: `cargo clippy`(이 lane의 셸 허용 목록에 없음. 바꾼 것은 검사 파일 두 개), 필터 없는 앱 전체 lib·통합 검사, TS 검사 `src/shared/lib/command-catalog.test.ts`·`src/entities/app/perf.ipc.test.ts`(worktree에 node_modules 없음), release.yml native job 실제 실행, 번들 `plutil` 확인. 메인 병합 게이트 몫입니다. string_audit은 `-tests.rs` 파일을 보지 않으므로(`string-audit-tests.rs` 16행) 새 단언 문구와 무관합니다.

### 10.7 계측 QA 문서 정정

- `2026-12-03-native-gate-b4-instrumentation.md`의 8.1 표 `setup.main_window` 행, 8.2절의 "6 검사" 설명과 "실행하지 않은 것" 줄에 갱신(2026-12-13)을 붙여, 같은 문서 안에서 서로 어긋나던 문장을 지금 검사와 맞췄습니다.

### 10.8 메인 병합 몫

- `docs/HANDOFF.md` 220행과 `docs/PROCESS.md` 144행의 "31-B2 complete"는 이 lane이 읽지 않는 파일이라 고치지 않았습니다. ci QA 4·9절과 20-gates 31-B2의 partial 정정에 맞춰 메인이 병합 때 맞춰야 합니다.
