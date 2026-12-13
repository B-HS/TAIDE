# fix-desktop / perf: 성능 계측(gate-b4)과 followups-5 잔여

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 12건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## followups-gateb4-1 (confirmed, high, unwired)

- 위치: `native/taide-native-app/src/application.rs:1403`
- 제목: scroll_frame이 위젯이 이미 소비한 smooth_scroll_delta를 프레임 끝에 읽어 편집기·탐색기·터미널 스크롤 표본이 거의 생기지 않음

### 근거

application.rs:1402-1403 `self.latency.finish_frame(context.input(|input| input.smooth_scroll_delta != egui::Vec2::ZERO));`는 frame_ui 맨 끝(1381)에서 불립니다. 그런데 편집기 휠 경로 editor-scroll.rs:151 `(input.take_scroll_delta_immediate(), precise)`는 vendored egui-input input_state/mod.rs:646 `std::mem::take(&mut self.smooth_scroll_delta) + std::mem::take(&mut self.wheel.unprocessed_wheel_delta)`로 값을 0으로 만들고, ScrollArea는 scroll_area.rs:1245-1250 `input.smooth_scroll_delta[d] = 0.0;`으로 지우며(같은 파일 input_state 548-549 문서: "at the end of the frame this will be zero if a scroll-area consumed the delta"), 터미널은 terminal_surface.rs:3934 `input.smooth_scroll_delta.y = 0.0;`입니다.

### 실패 시나리오

측정 절차(measurement 문서 4절)대로 TAIDE_PERF=1에서 text-50mb.txt를 처음→끝으로 스크롤 → 편집기가 매 프레임 delta를 take하므로 frame_ui 끝에서 delta는 항상 0 → is_scrolling=false → scroll_frame 표본 0개. 표본은 위젯이 소비하지 않은 프레임(목록 끝에 닿아 ScrollArea가 실제로 움직이지 않은 경우, 마우스 보고 모드 터미널, 빈 영역)에서만 생겨 실제 스크롤 프레임과 반대 집합을 잽니다. verdict는 실행마다 1,000개 미만으로 '표본 부족'을 냅니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

스크롤 여부를 위젯이 소비하기 전에 잡습니다. 예: logic 시작(begin_frame 옆)에서 `context.input(|i| i.smooth_scroll_delta != Vec2::ZERO || i.is_scrolling())` 또는 raw_input_hook에서 MouseWheel 이벤트 유무를 기록해 finish_frame에 넘깁니다.

### 확인 명령 제안

실제 App 검사 추가: 편집기 위에 egui::Event::MouseWheel을 여러 프레임 넣고 Recorder의 Metric::ScrollFrame count > 0을 단언. 실행: cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- perf_latency_tests

### 반증 검증 사유

application.rs:1381 finish_latency_frame이 frame_ui 맨 끝에서 context.input(smooth_scroll_delta != ZERO)를 읽습니다(1397-1404). 편집기는 editor_surface.rs:3266-3279에서 호버 중이면 editor-scroll.rs:151 take_scroll_delta_immediate로 delta를 take하고(vendor input_state/mod.rs:646 mem::take), 탐색기류 ScrollArea는 scroll_area.rs:1241-1250에서 실제로 스크롤될 때 delta를 0으로 지우며, 터미널은 terminal_surface.rs:3934에서 y를 0으로 만듭니다. 따라서 위젯이 소비한 프레임은 끝에서 항상 0이고, 소비되지 않은 프레임(끝에 닿음 등)에서만 표본이 생깁니다. perf_latency.rs:333-340은 is_scrolling=false이면 last_scroll_frame을 NONE으로 리셋하므로 표본이 거의 없습니다. 결과는 오탐 통과가 아니라 '표본 부족'이지만 scroll_frame 지표는 사실상 측정 불가입니다. 테스트(perf_latency.rs:625-629)는 is_scrolling을 인자로 직접 넣어 이 배선을 검증하지 못합니다.

## followups-gateb4-2 (confirmed, medium, spec-deviation)

- 위치: `native/taide-native-app/src/domains/explorer_search.rs:277`
- 제목: setup.deferred_restore 경계가 Tauri와 달라 부팅 중앙값 비교가 native에 불리하게 치우침

### 근거

native explorer_search.rs:276-285: spawn된 작업 안에서 `let _span = ...SetupDeferredRestore);` 뒤 `NativeProjects::new(pending_services).restore_watchers().await`(파일·git 워처 전체 구축)와 `repaint()`까지 잽니다. Tauri lib.rs:976-980은 `restore_auxiliary_windows`, `restore_project_watchers`, `refresh_password_configured_cache`를 감싸지만 project/commands.rs:690 `app.state::<TaskSupervisor>().spawn("project-watchers-restore", async move {...})`로 워처 구축은 비동기로 넘기고 바로 돌아옵니다. 결정 문서 8은 'Tauri 쪽 기록 지점과 같은 작업 경계'를 요구하는데, QA 8.1과 handoff는 'SetupDeferredRestore는 워처만'이라고 native가 부분집합인 것처럼 적었습니다.

### 실패 시나리오

fixture git 저장소·10,000행 트리 프로젝트로 7회 측정 → native setup.deferred_restore는 워처 구축 전체 시간(수십~수백 ms), Tauri는 spawn 시간(수 ms) → verdict '부팅(setup.* 합)' 행이 같은 일을 하더라도 native 중앙값 > Tauri × 1.05로 미달 판정.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

native span을 restore_watchers 작업의 spawn 지점(동기 부분)으로 옮기거나, 비교에서 setup.deferred_restore를 빼고 차이를 결정 문서에 기록합니다.

### 확인 명령 제안

정적 대조: src-tauri/src/domain/project/commands.rs 680-700과 native explorer_search.rs 270-292의 span 범위 비교. 실측 시 두 앱 snapshot의 setup.deferred_restore 값 비교.

### 반증 검증 사유

native explorer_search.rs:274-286은 spawn된 작업 안에서 span을 열고 restore_watchers 전체(projects.rs:67-90, attach마다 run_project_build로 파일·git 워처 구축)와 repaint까지 잽니다. Tauri lib.rs:976-980의 span은 restore_project_watchers 호출을 감싸는데, commands.rs:690은 TaskSupervisor.spawn으로 워처 구축을 비동기 task에 넘기고 바로 반환하므로 span은 spawn 시간(과거 기록 약 2ms: m7-restored-boot-perf.md:18)만 잽니다. native는 워처 구축 시간 전체라 같은 일을 해도 커집니다. 결정 문서 acknowledge/2026-12-03-native-perf-gate-criteria.md:26은 '같은 작업 경계'를 요구하고, QA instrumentation.md:113은 '워처 복원만'이라고만 적어 방향성 차이를 기록하지 않았습니다. 다만 부팅 행은 setup.* 합계(verdict.ts:432-433)라 main_window 구간이 희석합니다.

## followups-gateb4-3 (confirmed, low, overclaim)

- 위치: `native/taide-native-app/src/perf_latency.rs:274`
- 제목: 터미널 64KiB burst 중 입력 기준을 echo가 아닌 임의 출력으로 끝나는 통합 지표로 판정

### 근거

perf_latency.rs:274-278 `terminal_echo`는 대기 입력이 있으면 어떤 출력이든 echo로 표시하고, terminal_updated(421-435)는 모든 터미널 출력 콜백에서 이를 부릅니다. verdict.ts:355-361은 `terminal_input_to_paint` 하나에 `thresholdUs: 50_000`(원 기준 '터미널 64KiB burst 중 입력 p95 50ms')을 적용합니다. measurement 문서 4절·7절은 한 실행에 '일반 입력·64KiB burst 중 입력'을 섞어 같은 지표로 모으고, instrumentation QA 6절은 '64KiB burst 측정은 일반 입력으로 1,000 표본을 채우고'라고 적었습니다.

### 실패 시나리오

`head -c 65536 /dev/urandom | base64` 출력 중 키 입력 → 다음 burst 청크 콜백이 곧바로 echo로 처리되어 표본 = 입력 → 다음 프레임 끝(수 ms). 실제 echo가 burst 뒤에 밀려 수백 ms 늦게 보여도 지표에 드러나지 않고, 1,000개 넘는 일반 입력 표본에 묻혀 p95가 통과로 나옵니다. burst 조건 기준을 검증하지 않고 '통과'가 될 수 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

burst 중 입력을 별도 지표로 분리하고, echo 판정을 입력 바이트가 화면 그리드에 반영된 시점(예: 커서 위치·해당 셀 변경)으로 바꾸거나, 이 한계를 결정 문서에 기준 차이로 올려 verdict 행을 수동 판정으로 표시합니다.

### 확인 명령 제안

단위 검사: Recorder에 arrive(TerminalInputPaint) 뒤 무관한 출력으로 terminal_echo()를 부르면 표본이 생기는지 확인(현재 생김). 측정 문서·verdict 행 이름 대조.

### 반증 검증 사유

perf_latency.rs:274-278 terminal_echo는 대기 입력이 있으면 어떤 출력이든 echo로 표시하고, terminal_updated(421-435)가 모든 출력 콜백에서 호출합니다. verdict.ts:355-361은 burst 구분 없이 50ms를 적용합니다. 코드상 시나리오는 성립합니다. 다만 instrumentation.md:19는 echo를 '대기 중일 때 온 터미널 출력(updated 콜백)'으로 정의했고 :76-77은 '64KiB burst 측정은 일반 입력으로 1,000 표본을 채운다'고 한계를 적었으며 verdict 행 라벨도 'burst'를 주장하지 않아 과장(overclaim)이라기보다 문서화된 근사입니다. 결정 문서(acknowledge:18)의 'burst 중 입력' 기준을 충족하지 못한다는 점만 결정 문서에 반영되지 않았습니다.

## followups-gateb4-4 (confirmed, low, correctness)

- 위치: `docs/utils/2026-12-04-native-gate-b4-verdict.ts:597`
- 제목: RSS 증가 판정이 7개 로그 중 앞의 3개만 보고 나머지 회차의 상승을 무시

### 근거

verdict.ts:596-597 `const runs = logs.map((samples) => cycleValues(samples)).filter(...)`; `const selected = runs.slice(0, RSS_GROWTH_RUNS)`(=3). measurement 문서 7절 표는 'RSS 증가(20개 파일 열고 닫기 5회) | 두 앱 각 7 | # file-cycle 1..5 | logs/{native,tauri}/run-N.log'로 7회 로그 모두에 순환 표식을 넣게 안내합니다. 결정 5는 '3회 모두 0'입니다.

### 실패 시나리오

사용자가 문서대로 native 로그 7개 모두에 file-cycle 1..5를 기록하고 run-5에서 마지막 3회 RSS가 102→103→104MB로 계속 오름 → 파일명 순 앞 3개(run-1~3)만 평가되어 '통과'. 지속 증가를 놓친 거짓 통과입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

표식이 있는 로그 전부를 평가하거나(하나라도 상승이면 미달), 정확히 3개만 받도록 개수를 강제하고 문서 7절과 맞춥니다.

### 확인 명령 제안

bun test에 7개 로그 중 5번째만 상승하는 입력을 넣어 '미달'을 기대하는 검사 추가 후 실행: bun test docs/utils/2026-12-04-native-gate-b4-verdict.test.ts

### 반증 검증 사유

verdict.ts:596-597은 cycleValues가 유효한 로그만 모은 뒤 slice(0, RSS_GROWTH_RUNS=3)로 앞 3개만 평가합니다. measurement.md:109는 RSS 증가 행을 '두 앱 각 7'회 로그에 file-cycle 표식으로 안내해 7개 모두 표식이 있으면 4번째 이후 상승을 무시합니다. 결정 5(acknowledge:21)는 3회 모두 0이고 verdict 출력 note(620)도 '파일명 순 3회'라고 밝혀 의도한 truncation이지만 문서 7절과 어긋나 안내에 따르면 거짓 통과가 가능합니다. 심각도는 도구가 평가 범위를 note로 드러내므로 낮춥니다.

## followups-gateb4-5 (confirmed, low, correctness)

- 위치: `native/taide-native-app/src/perf_latency.rs:299`
- 제목: 5초 pending 정리가 finish_frame에서만 일어나 프레임이 없던 동안 묵은 터미널 입력이 claim되어 거대 표본이 됨

### 근거

perf_latency.rs:309-321 시간 초과 정리는 finish_frame 안에서만 합니다. begin_frame(289-297)은 `if self.terminal_echoed.swap(false, ...) { self.claim(Metric::TerminalInputPaint); }`로 나이를 보지 않고 pending을 claimed로 옮기고, finish_frame 327-331이 그대로 기록합니다. 또 terminal_echo(274-278)는 has_pending 확인과 store(true) 사이에 UI 스레드가 시간 초과로 pending을 지우면(320 `terminal_echoed.store(false)`) 늦게 true를 남겨, 다음 새 입력이 echo 없이 claim될 수 있습니다.

### 실패 시나리오

echo 없는 입력(비밀번호 프롬프트, 출력 없는 TUI 키) 뒤 앱이 idle(다시 그리기 요청 없음)로 60초 → 그 뒤 출력 도착 → 다음 프레임 begin_frame이 60초 전 도착을 claim → 60,000,000µs 표본이 overflow·max에 들어가 p99를 끌어올림. 경합 쪽은 다음 입력의 표본이 echo 없이 '입력→다음 프레임 끝'으로 작게 기록됨.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

claim 시 begin_frame에서도 나이를 확인하거나(시각 1회 읽기), finish_frame 기록 직전에 claimed 값의 나이가 TERMINAL_PENDING_TIMEOUT_US를 넘으면 버립니다. echoed 플래그는 pending 도착 시각과 묶어(예: echo된 도착 시각 저장) 경합을 없앱니다.

### 확인 명령 제안

단위 검사: Recorder::new(true)에서 arrive_at(TerminalInputPaint, 0) 뒤 시각을 6초 앞당긴 상태로 terminal_echo→begin_frame→finish_frame 시 표본이 생기지 않아야 함(현재 생김).

### 반증 검증 사유

perf_latency.rs:289-297 begin_frame은 terminal_echoed가 켜져 있으면 claim()으로 pending을 나이 확인 없이 claimed로 옮기고(299-302), 시간 초과 정리는 finish_frame 309-321에서만, 그것도 pending이 남아 있을 때만 하므로 claim 뒤에는 무효입니다. 327-331이 그대로 기록하므로 프레임이 없던 오랜 idle 뒤 출력이 오면 거대 표본이 생깁니다. 선행 조건은 repaint가 끊기는 상태입니다(terminal_surface.rs:5101-5110 커서 깜빡임은 blinking·focused일 때만 repaint 요청). terminal_echo의 has_pending 확인과 store 사이 경합도 코드상 성립하지만 확률이 낮습니다. instrumentation.md:77이 5초 초과 pending 유실을 일부 문서화했습니다.

## followups-gateb4-6 (confirmed, low, regression)

- 위치: `native/taide-native-app/src/terminal_surface.rs:3149`
- 제목: 게이트 off에서도 터미널 attach마다 latency_visibility 항목을 만들고 지우지 않아 계속 늘어남

### 근거

terminal_surface.rs:3149, 3268 `crate::perf_latency::visibility(&mut self.latency_visibility, tab)`는 게이트와 무관하게 attach·restart 때 HashMap 항목과 Arc<AtomicBool>을 만듭니다. 닫힌 탭 정리는 perf_latency::mark_visibility(450 `flags.retain(...)`)뿐인데 domains/terminal_agent.rs:605 `if self.latency.is_enabled()` 안에서만 불립니다. instrumentation QA 5절은 게이트 off 비용을 'global() 읽기와 분기 한 번'이라고 적었습니다.

### 실패 시나리오

TAIDE_PERF 없이 release로 오래 쓰며 터미널 탭을 수백 번 열고 닫음 → latency_visibility에 닫힌 TabId 항목이 계속 쌓임(항목당 수십 바이트, 해제 없음). QA의 '게이트 off 무비용' 주장과 다름.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

게이트가 꺼져 있으면 visibility()를 부르지 않고 항상 true인 공용 Arc를 넘기거나, retain을 게이트와 무관하게 Views::retain에서 함께 합니다.

### 확인 명령 제안

단위 검사: 게이트 off Views에서 attach→탭 닫기를 반복한 뒤 latency_visibility.len()이 0인지 단언.

### 반증 검증 사유

terminal_surface.rs:3149와 3268이 게이트와 무관하게 perf_latency::visibility(437-442)로 HashMap 항목과 Arc<AtomicBool>을 만들고, 정리(mark_visibility의 retain, perf_latency.rs:450)는 domains/terminal_agent.rs:605 `if self.latency.is_enabled()` 안에서만 불립니다. latency_visibility를 지우는 다른 경로는 grep에 없습니다. 닫힌 TabId 항목이 게이트 off에서도 누적되는 것은 사실입니다. 항목당 수십 바이트라 영향은 미미하고 QA의 '게이트 off 비용 분기 한 번' 서술과 어긋나는 정도입니다.

## followups-gateb4-7 (confirmed, low, spec-deviation)

- 위치: `native/taide-native-app/src/explorer.rs:54`
- 제목: 새 파일 만들기의 tree_reveal span이 layout_open_tab까지 포함

### 근거

explorer.rs:54 `let _span = ...SpanSlot::TreeReveal);`가 함수 끝까지 살아 55-62 tree_reveal 뒤 63-86 `layout_open_tab(...).await`(layout 기록)까지 잽니다(구간 끝 2143e41a에서는 같은 코드가 explorer.rs 2172 부근). Tauri tree/commands.rs:66은 tree_reveal 명령 범위만 잽니다.

### 실패 시나리오

측정 회차 안에서 탐색기로 새 파일을 하나 만들면 그 회차 tree_reveal 평균(totalMs/count)에 탭 열기·layout 저장 시간이 더해져 '트리 항목 찾기(tree_reveal)' 중앙값 비교가 native에 불리하게 나옴.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

span을 tree_reveal 호출만 감싸는 블록으로 좁힙니다.

### 확인 명령 제안

정적 확인: explorer.rs create_entry에서 span drop 위치. 실행: perf_local_tests에 create_entry 뒤 tree_reveal total이 tree_reveal 단독과 비슷한지 비교하는 검사.

### 반증 검증 사유

explorer.rs:54 `let _span = ...TreeReveal`이 함수 끝(87)까지 살아 있어 55-62 tree_reveal 뒤 63-86 layout_open_tab(...).await까지 포함됩니다. Tauri는 tree_reveal 명령 범위만 잽니다. 새 파일 생성 회차에서만 평균에 반영되는 한정된 편차입니다.

## followups-gateb4-9 (confirmed, low, weak-test)

- 위치: `docs/utils/2026-12-04-native-gate-b4-verdict.test.ts:249`
- 제목: 중앙값·Tauri 최악 비교 검사가 7회 모두 같은 값을 넣어 통계 선택을 검증하지 못함

### 근거

test.ts:249-257 `makeSnapshots(7, { slotMs: { project_open: 10 } })`와 `makeSnapshots(7, { slotMs: { project_open: 20 } })`는 7개가 모두 같은 값입니다. 300-314의 idle CPU·RSS 검사도 `Array.from({ length: 7 }, () => makeIdleLog(...))`로 모두 같은 로그입니다.

### 실패 시나리오

verdict.ts:523 `median(nativeNumbers)`를 Math.max나 평균으로, 569 `Math.max(...tauriNumbers)`를 median으로 잘못 바꿔도 값이 모두 같아 23개 검사가 그대로 통과합니다. 결정 3·4의 핵심 통계(중앙값, Tauri 7회 최악)를 지키는지 확인하지 못합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

회차마다 다른 값(예: native [5,30,6,7,8,9,10], Tauri [4,5,6,7,8,9,40])을 넣어 중앙값과 최악값이 다른 경우의 통과·미달을 단언합니다.

### 확인 명령 제안

bun test docs/utils/2026-12-04-native-gate-b4-verdict.test.ts (변이: median을 Math.max로 바꿔도 통과하는지 확인)

### 반증 검증 사유

test.ts:249-257은 makeSnapshots(7, {project_open:10})/(7, {project_open:20})로 7회 모두 같은 값이고, 300-314의 idle CPU·RSS도 Array.from({length:7}, () => makeIdleLog(...))로 전부 동일합니다. 이 상태에서는 verdict.ts:568 median을 max나 평균으로, 569 Math.max를 median으로 바꿔도 결과가 같아 통계 선택(결정 3·4)을 검증하지 못합니다.

## followups-gateb4-10 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/application-perf-local-tests.rs:333`
- 제목: 메인 창 게이트 off 검사는 시작 시각이 없어 게이트와 무관하게 항상 통과

### 근거

application-perf-local-tests.rs:333-339는 `record_main_window_created()` 뒤 SetupMainWindow count 0을 단언합니다. window-state.rs:143-144 `if let Some(started) = MAIN_WINDOW_STARTED.get()`이고 MAIN_WINDOW_STARTED는 154 main_window_hook 안에서만 set되는데 테스트는 hook을 부르지 않습니다. QA 8.2·handoff는 이 검사를 '메인 창 게이트 off 0'으로 셉니다.

### 실패 시나리오

record_main_window_created에서 게이트 확인을 빼거나 반대로 바꿔도 MAIN_WINDOW_STARTED가 None이라 검사는 통과합니다. setup.main_window 경로는 실제로 검증되지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

hook을 호출해 시작 시각을 만든 뒤 게이트 off에서 0, on에서 1을 단언하거나, 검사를 문서에서 '컴파일 확인'으로 낮춰 적습니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --lib -- perf_local_tests::게이트가_꺼진_메인_창 (변이: 게이트 확인 제거 후에도 통과하는지)

### 반증 검증 사유

window-state.rs:143-148 record_main_window_created는 자체 게이트 확인 없이 MAIN_WINDOW_STARTED.get()이 Some일 때만 record_span을 부르고, 이 OnceLock은 main_window_hook(154)에서만 set됩니다. application-perf-local-tests.rs:333-339는 hook을 부르지 않아 단독 실행(필터)에서는 get()이 None이라 게이트와 무관하게 통과합니다. 같은 바이너리의 window-state-tests.rs:375,383이 먼저 돌며 debug 기본 on 상태로 set해 두면 record_span 쪽 게이트가 검증될 수 있어 실행 순서에 의존합니다. 검증 신뢰도가 약한 테스트라는 지적은 맞습니다.

## followups-gateb4-11 (uncertain, low, spec-deviation)

- 위치: `native/taide-native-app/src/terminal_fonts.rs:260`
- 제목: 굵은기울임 face가 없을 때 굵은 face+합성 기울임을 쓰지만 canvas/CSS 글꼴 매칭은 기울임 face+합성 굵기를 고름

### 근거

terminal_fonts.rs:259-264 `let substitutes = if is_bold && is_italic { &bold } else { &regular };`로 굵은기울임 자리를 굵은 face로 채우고, cell_font(terminal_surface.rs:4926-4930)가 기울임을 합성합니다. QA terminal-fonts 3절은 '브라우저는 굵은기울임 face가 없으면 굵은 face에 기울임을 합성'이라 적었지만 2.2절에서 WebKit 소스를 보지 못했다고 밝혔습니다. xterm WebGL은 `italic bold Npx family` 글꼴 문자열로 canvas에 그리며(QA 2.1), CSS 글꼴 매칭은 font-style을 font-weight보다 먼저 좁힙니다.

### 실패 시나리오

Regular·Bold·Italic만 있고 BoldItalic이 없는 글꼴에서 ESC[1;3m 셀 → 원본은 Italic face(예: 한 층 'a' 같은 기울임 글꼴 모양)에 굵기 합성, native는 Bold face를 기울여 그려 글자 모양이 다름. 기능표 terminal-agent-79 비고에도 원본과 같은 것으로 적힘.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

원본 동작을 WebKit 소스나 실기로 확인한 뒤, 맞다면 기울임 face를 우선 쓰고 합성 굵기 미구현을 차이로 기록합니다.

### 확인 명령 제안

원본 Tauri 앱에서 Regular/Bold/Italic만 있는 글꼴로 `printf '\e[1;3ma\e[0m'` 화면 캡처와 native 비교(사용자 실기).

### 반증 검증 사유

terminal_fonts.rs:259-264는 굵은기울임 자리를 굵은 face로 채우고 terminal_surface cell_font가 기울임을 합성하는 것이 맞고, QA followups-5-terminal-fonts.md:35가 '브라우저는 굵은기울임 face가 없으면 굵은 face에 기울임을 합성'을 '메인 지시'로 적었으며 2.2절(23-24)에서 WebKit 소스를 보지 못했다고 밝혔습니다. CSS 글꼴 매칭은 font-style을 먼저 좁히므로 Regular/Bold/Italic만 있는 패밀리에서는 Italic face에 굵기 합성이 될 수 있으나, macOS WebKit·CoreText 실제 매칭은 코드로 확인할 수 없습니다. 확인 방법은 원본 Tauri 앱과 native에서 같은 글꼴로 printf '\e[1;3ma\e[0m'를 캡처해 비교하는 실기입니다.

## followups-gateb4-12 (uncertain, low, spec-deviation)

- 위치: `native/taide-native-app/src/perf_latency.rs:337`
- 제목: scroll_frame은 vsync 대기를 포함한 프레임 간격이라 60Hz에서는 이상적 페이싱도 p95 16.7ms를 넘기기 쉬움

### 근거

perf_latency.rs:337-339 `let previous = self.last_scroll_frame_us.swap(now, ...); ... self.record(Metric::ScrollFrame, now.saturating_sub(previous));`는 연속 frame_ui 끝 사이 간격입니다. 백분위는 Histogram::percentile_us(129-145)가 구간 상한(100µs 단위)으로 올려 보고하므로 16,700µs 이상 표본은 16,800으로 읽힙니다. verdict.ts:339-345 기준 16,700µs.

### 실패 시나리오

60Hz 화면에서 프레임 하나도 놓치지 않아도 간격은 16.67ms 주변에 frame_ui 시간 흔들림만큼 퍼짐 → 절반 가까이가 16.7ms 이상 구간(16.8ms로 보고) → p95 > 16.7ms로 '미달'. 120Hz 화면에서는 통과해 기기에 따라 판정이 갈림. 문서는 측정 화면 주사율을 정하지 않음.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

지표를 프레임 작업 시간(frame_ui 시작→끝) 또는 '놓친 vsync 수'로 정의하거나, 측정 문서에 주사율 조건과 이 해석을 결정 문서 승인으로 기록합니다.

### 확인 명령 제안

실기: 60Hz 외부 모니터와 내장 ProMotion에서 같은 스크롤로 scroll_frame p95 비교(1번 결함 수정 뒤).

### 반증 검증 사유

perf_latency.rs:337-340은 연속 scroll 프레임 frame_ui 끝 사이 간격을 기록하고 이 정의는 instrumentation.md:17에 문서화돼 있습니다. percentile_us(129-145)는 구간 상한으로 올려 읽습니다. 60Hz vsync에서 프레임 간격 p95가 16.7ms를 넘을지는 주사율과 egui 프레임 페이싱에 달려 코드만으로 판정할 수 없으며, 1번 결함 때문에 현재는 표본조차 없어 실측도 불가능합니다. 1번 수정 뒤 60Hz 화면에서 scroll_frame p95를 실측해야 합니다.

## test-quality-6 (confirmed, medium, rule-bypass)

- 위치: `native/taide-native-app/src/application-perf-local-tests.rs:185`
- 제목: 성능 span 검사가 7회 재시도로 중복 기록을 가리고 gate off 검사는 고정 250ms sleep 후 0 을 단언

### 근거

perf-local-tests.rs:26 MEASUREMENT_ATTEMPTS = 7. measure_alone(185-199)과 measure_painted(216-239)는 span 개수가 1 을 넘으면 reset 후 최대 7번 다시 측정하고, 끝까지 넘으면 마지막 개수를 돌려줍니다. 한 번이라도 1 이하가 나오면 통과해 '게이트 on 에서만 1 늘린다'는 이름이 약해집니다. 같은 스팬이 간헐적으로 두 번 기록되는 결함은 재시도로 가려집니다. measure_disabled(172-183)은 settled()(134-137)로 std::thread::sleep(250ms) 한 번 한 뒤 true 를 반환하고 0 을 단언하므로, 명령이 아직 워커에서 처리되기 전이어도 통과합니다. 04 규칙 1.3 '흔들리는 검사를 재시도·대기 시간으로 덮지 않는다'에 해당합니다.

### 실패 시나리오

TreeToggle span 이 간헐적으로 2번 기록되는 회귀가 생겨도 7번 중 1번만 1이 나오면 통과합니다. 게이트 off 일 때 span 이 늦게 기록되는 회귀는 250ms 안에 안 나오면 통과합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

재시도 루프를 지우고 단언을 count == 1 로 고정하며 원인(span 중복 기록 또는 이전 측정 잔재)을 고칩니다. gate off 는 완료 신호를 기다린 뒤 0 을 단언합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml perf_local_tests -- --test-threads=1 을 재시도 없이 반복 실행해 첫 시도에서 count == 1 이 안정적인지 확인합니다.

### 반증 검증 사유

application-perf-local-tests.rs:26 MEASUREMENT_ATTEMPTS=7 입니다. measure_alone(185-199)과 measure_painted(216-239)는 count 가 1 을 넘으면 reset 하고 다시 재며, 한 번이라도 1 이하면 그 값을 돌려줍니다. settled()(134-137)는 250ms sleep 한 뒤 true 를 반환하고, 357·378·396 행의 gate off 측정이 이를 ready 조건으로 씁니다. 그래서 워커가 끝나기 전에 0 을 단언할 수 있습니다. off 단계에서 늦게 끝난 작업이 다음 on 측정에 span 을 남겨 2 가 되는 경우도 재시도가 가립니다. 이 파일은 구간 커밋 61e9343d 에서 들어왔습니다.
