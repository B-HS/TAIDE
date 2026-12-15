# '열고 이동' 응답이 무관한 layout 변경과 겹치면 이동이 빠지던 제품 경쟁 창

- 날짜: 2026-12-14
- lane: fix-desktop-4 2/3 (navigation), 대상 ID `d4-open-and-go`
- 처음 본 곳: `docs/bug/2026-12-14-native-app-test-flake-outline-activation-and-stale-observation.md` "남은 위험", `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-editor.md` 2.3·5.3절
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md`

## 증상

탭을 누르자마자(활성화 변이가 끝나기 전) F12·F4를 누르거나, 다른 파일을 여는 이동(정의·참조 peek, 문서 링크, breadcrumb 파일, workspace 심볼, F8 다른 파일 문제)이 진행되는 동안 무관한 layout 변경(탭 활성화, view state 캡처, dirty 표시 등)이 끼면 다음 둘 중 하나가 일어났습니다.

- 그 변경이 host 열기보다 먼저 끝나면 열기가 `native location source pane changed`(또는 `native workspace symbol pane is closed or changed`)로 실패하고 오류 toast가 뜹니다.
- 열기 뒤·응답 적용 앞에 끼면 응답을 조용히 버립니다. 대상 탭은 이미 열리고 포커스됐는데 정의 위치 이동과 peek 이전만 빠진 반쪽 상태가 남습니다.

## 원인

- 요청 때: `symbol-location-host.rs`의 열기가 `layout.revision == request.revision`을, `workspace-symbol-host.rs`의 열기가 같은 비교를 요구했습니다. `request.revision`은 요청을 만든 순간의 값이고 `activate_tab`(`crates/taide-layout/src/service.rs` 772-784) 같은 모든 layout 변이가 revision을 올리므로, 원본 pane과 탭이 그대로여도 실패했습니다.
- 응답 때: `editor-problems.rs`의 `reply_is_current`·`document_reply_is_current`가 현재 프로젝트 layout 전체가 열기 결과 layout과 같아야 적용했습니다. 열기 뒤의 어떤 변이도 이 비교를 깨뜨렸습니다. 같은 판정을 `SymbolLocationOpened`(`domains/editor.rs`), 문서 링크·breadcrumb(`application.rs` `apply_current_file_link_reply`), workspace 심볼(`domains/explorer_search.rs`), F8 다른 파일 문제(`MarkerOpened`)가 함께 썼습니다.
- 원본(`src/entities/layout/layout.query.ts` 248-277 `useOpenFileTab`, `src/entities/editor/reveal-registry.ts` 57-67)은 전역 변화 감지 없이 열기가 돌려준 layout에서 연 탭을 찾아 그 탭에 reveal을 맡깁니다. Rust `layout_open_tab`(`crates/taide-runtime/src/layout_actions.rs` 261-300)도 revision을 비교하지 않습니다.

## 결정적 재현

실제 App(LSP mock `--native-locations-cross-file`·`--native-workspace-symbols-folding-highlights`)에서 순서를 주입했습니다. 새 검사 파일 `native/taide-native-app/src/application-open-and-go-tests.rs`.

- 열기 앞: 검사가 mutation 잠금을 쥔 채 F12(또는 팔레트 Enter)를 누르고, 열기가 잠금을 기다리는 동안 같은 잠금 아래에서 활성화 변이 본문(`run_layout_mutation`과 같은 `activate_tab` + `finish_mutation`)을 실행합니다.
- 열기 뒤·응답 앞: 열기를 보낸 뒤 프레임을 돌리지 않아 응답을 소비하지 않고, layout에 열기 결과가 보이면 잠금을 얻어 활성화 변이를 실행한 뒤 logic으로 응답을 소비합니다.

고치기 전 결과: F12(열기 앞), F12(열기 뒤), peek F4(열기 뒤), workspace 심볼(열기 앞·뒤), 문서 링크(열기 뒤), breadcrumb(열기 뒤) 모두 이동 대기 시간 초과로 실패했습니다.

## 해결

- 요청 때 revision 비교를 지우고 원본 pane·탭 확인만 남겼습니다(`symbol_location_host::Request.revision`, `workspace_symbol_host::Request.revision` 필드 삭제).
- 응답 판정을 `editor-problems.rs` `destination_is_current` 한 곳에 모았습니다: 열기가 돌려준 layout에서 연 탭이 포커스 pane의 활성 탭이고(원본 `openedFileTabIdOf`와 같은 확인), 그 탭이 지금 프로젝트 layout에 같은 문서로 남아 있으면 적용합니다. 연 탭이 닫혔거나 프로젝트가 닫혔으면 버립니다. 같은 원본의 더 새 요청(token)은 기존대로 버립니다.
- 응답 적용의 `controller.apply_layouts`는 이미 오래된 revision을 건너뛰므로(`native/taide-native-ui/src/controller.rs` 152-168, 원본 `applyFreshLayout`) 오래된 열기 결과가 새 layout을 덮지 않습니다.

## 남은 위험

- 요청 때 원본 pane에서 사용자가 실제로 다른 pane·탭으로 옮긴 경우는 그대로 실패(오류 toast)합니다. 원본은 다른 pane으로 옮기면 그 pane에 열고(`src/widgets/editor-area/editor-area.tsx` 348-351, 발행 순간의 `focusedPane`), 같은 pane의 탭을 바꾸면 key 없는 `CodeEditor`(`src/widgets/editor-pane/editor-pane.tsx` 417)에 다른 path가 들어가 Monaco가 결과를 버리는 것으로 읽힙니다(`goToCommands.js` 96-100의 모델 교체 취소, 실기 미확인). 메인 채택 결정 2(요청 때 요청한 pane과 탭이 그대로인지 확인)를 따랐고 QA 7절에 적었습니다.
- 같은 원본에서 더 새 요청이 열기 완료 뒤·응답 적용 앞에 오면(옆 열기처럼 원본이 계속 보이는 경우) 옛 열기가 연 탭은 남고 이동은 버립니다(메인 채택 결정 4).

## 재현 검사의 잠금 교착(2026-12-15 리뷰 반영, 검사 결함)

- 증상: 16-thread 과부하 실행에서 `실제_정의_이동은_열기_앞뒤에_…`가 `application-open-and-go-tests.rs:209:10: mutation lock after open: Elapsed(())`로 실패. 열기 앞 반복과 더 새 요청 검사는 같은 상황에서 시간 제한 없는 `block_on(begin_mutation())`으로 영구 대기할 수 있었습니다.
- 원인: 검사가 시작 감시자 복원의 rescan과 실제 감시자 이벤트를 정착시키지 않았습니다. 그 이벤트가 프레임을 멈추기 직전 paint에서 파일 관찰(`ObserveFile`)을 제출하면, 관찰 응답(`PreparedDocument`)이 logic의 소비 전까지 mutation 잠금을 쥡니다(`native/taide-native-ui/src/document_admission.rs` 11~17·162~170행). 제품 결함은 아닙니다(프레임이 도는 앱에서는 다음 logic이 응답을 소비).
- 해결: 검사가 fixture 직후 복원 관찰을 정착시키고 실제 감시자를 뗀 뒤 관찰이 빌 때까지 기다리며, 잠금은 프레임을 돌리며 얻고, 프레임을 멈출 때 관찰이 없음을 단언합니다. 결정적 재현과 결과는 QA 11절.
- 남은 위험: 복원이 잠금을 놓은 뒤 rescan을 publish하는 순간과의 이론상 경합(QA 11.5절). 일어나면 원인 메시지로 실패합니다.
