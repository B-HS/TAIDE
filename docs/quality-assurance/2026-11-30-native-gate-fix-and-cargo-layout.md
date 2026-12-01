# 병합 게이트 정지·실패 검사 수정과 cargo 1.100 레이아웃 대응 (2026-11-30)

## 1. 대상

기능 행을 새로 닫는 작업이 아니라 병합 게이트(`docs/utils/2026-11-03-native-merge-gate.sh`)를 막던 앱 lib 검사를 고친 기록입니다.

| 검사 | 2026-11-10 관찰(기준 `517af518`) | 원인 | 수정 |
| --- | --- | --- | --- |
| `application::ide_selection_tests::추가_ide_대기와_전송거절은_수명과_동일문서_소유를_보존한다` | 단독 300초 제한에서도 끝나지 않음. 2026-11-04 게이트에서도 8시간 넘게 정지 | 시작 때의 파일 감시 복원과 재스캔 관찰이 끝나기 전에 검사가 본문 view를 읽고 조작을 시작함 | 검사 시작에 `settle_startup_observations` 대기 추가 |
| `application::view_state_tests::실제_lossy_readonly_본문은_새_live_view의_위치를_복원하고_선택만_이동한다` | 같은 정지 | 같음 | 같음 |
| `application::ide_selection_tests::실제_ide_선택은_초기_reveal을_제외하고_utf16과_readonly_본문_수명을_보존한다` | `application-ide-selection-tests.rs:238` panic(단독 재현) | 같음 | 같음 |
| `application::view_state_tests::실제_일괄_닫힘은_주_보조_영역의_독립_위치와_접기를_보존한다` | fixture 도우미에서 panic(단독 재현) | 검사가 보조 창 layout을 손으로 만들면서 `revision`을 올리지 않아 `apply_layouts`가 `present.revision >= layout.revision`으로 건너뜀 | 검사에서 `layout.revision += 1`(제품 코드 `taide-layout/service.rs`는 변경마다 revision을 올림) |
| `editor_fonts::tests::editor_fonts는_터미널이_적재한_정적_face를_공유하고_가변_face는_공유하지_않는다` | 이전부터 있던 실패(`02-stack-and-environment.md` 12.1절) | `ui_fonts::prepare`가 `FontFamily::Monospace`를 다시 쓴 뒤 `editor_fonts::prepare`가 그 값을 꼬리로 가져와 편집기 체인 꼬리가 터미널 체인과 달라짐 | 제품 수정: 편집기 꼬리를 egui 기본 Monospace로 고정(`editor-fonts.rs` `prepare`). 검사의 `font_data` 개수 단언은 세 체인의 face 이름 집합 크기 단언으로 바꿈(`ui_fonts`가 같은 `font_data`를 더 채우기 때문) |

구현 작업자(workflow `wf_afd8ba17-93d`)는 API 안전 장치 오탐으로 보고 없이 끝났습니다. 변경 4파일은 메인이 diff를 읽고 아래 검사로 직접 확인했습니다. 리뷰(sonnet)는 pass였습니다.

## 2. 편집기 글꼴 꼬리 변경의 판단

- 2026-10-06 batch4 설계의 편집기 체인은 `[사용자 글꼴, UI mono, FONT_FALLBACKS, 일반 monospace] + egui 기본 Monospace`입니다. `ui-fonts`의 Monospace 재구성(`b4a67346`, 2026-10-13)이 뒤에 들어오면서 `prepare`가 읽는 `definitions.families[Monospace]`가 바뀌어 꼬리에 UI mono face가 한 번 더 붙었습니다.
- 편집기는 `ui_monospace(database)`로 UI mono face를 이미 사용자 글꼴 바로 뒤에 넣습니다. 꼬리에서 빠지는 것은 같은 계열의 중복 참조이므로 글리프 fallback 범위는 줄지 않습니다.
- 터미널 체인은 `ui_fonts::prepare` 전에 꼬리를 잡으므로 원래부터 egui 기본 Monospace입니다. 수정 뒤 편집기 체인의 사용자 글꼴 다음 구간이 터미널 체인과 같아집니다(`regular[1..] == terminal[..]` 단언).
- 남은 확인: 실제 macOS 글꼴 목록에서 화면 차이가 없는지는 실기(P23)에서 봅니다.

## 3. cargo 1.100 빌드 레이아웃

- 2026-11-22에 rustup stable이 `cargo 1.100.0 (3acc79c0c 2026-11-05)`으로 갱신됐습니다. 저장소에는 `rust-toolchain` 고정 파일이 없고 CI도 stable을 씁니다.
- 테스트 실행 파일 위치가 `<target>/debug/deps/<이름>-<hash>`에서 `<target>/debug/build/<crate>/<hash>/out/<이름>-<hash>`로 바뀌었습니다. 예제 산출물은 그대로 `<target>/debug/examples/`입니다.
- `std::env::current_exe()`에서 부모를 두 번 올라가 `examples/native-lsp-mock`을 찾던 검사 22곳(17개 파일)이 `assert!(mock.is_file())`에서 실패했습니다.
- 수정(`61ce78a8`): `native/taide-native-app/tests/support/lsp-mock.rs`의 `path()`가 실행 파일의 조상 디렉터리를 올라가며 `examples/native-lsp-mock`을 찾습니다. 옛 레이아웃(`deps`의 부모)과 새 레이아웃(`debug`) 모두에서 `<target>/debug/examples`를 찾습니다. 앱 lib 검사는 `crate::lsp_mock::path()`, 통합 검사 `tests/lsp.rs`·`tests/lsp-recovery.rs`는 `lsp_mock::path()`를 씁니다.
- 실행 파일 위치에서 상대 경로로 산출물을 찾는 코드를 새로 만들지 않습니다.

## 4. 검증 (메인 트리 `61ce78a8` 직전 작업 트리, target `experiments/native-shell-spike/target`)

| 명령 | 결과 |
| --- | --- |
| `cargo build --example native-lsp-mock` | exit 0 |
| 위 표의 5개 검사를 `timeout 900 cargo test --lib -- --exact <이름> --test-threads=1`로 하나씩 | 5건 모두 1 passed |
| `timeout 1800 cargo test --lib -- application::ide_selection_tests application::view_state_tests editor_fonts --test-threads=4` | 23 passed |
| `timeout 1800 cargo test --test lsp --test lsp-recovery` | 4 passed, 1 passed |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | exit 0 |

## 5. 남은 위험 (테스트 부채)

- [ ] `settle_startup_observations`의 첫 대기는 실제 파일 감시 생성이 성공해야 통과합니다. FSEvents 등록이 실패하거나 늦는 환경에서는 10초 뒤 `startup watcher restore` 시간 초과로 실패합니다. 실행이 필요해지는 시점: 이 세 검사가 다른 환경(CI 등)에서 실패할 때.
- [ ] 세 번째 대기(`pending_file_observations`·`observing_files` 비어 있음)는 재스캔 사건이 다음 tick에 채워지기 전에 통과할 수 있는 틈이 있습니다. 부하에서 같은 정지가 다시 보이면 재스캔 효과가 관측될 때까지 기다리는 동기화 지점으로 바꿉니다.
- [ ] 보조 창 layout을 손으로 만들고 `revision`을 올리지 않는 같은 패턴이 `application-context-menu-tests.rs`, `application-file-loading-tests.rs`, `application-missing-draft-tests.rs`, `application-ide-selection-tests.rs`의 `add_auxiliary_file`에 남아 있습니다. 2026-11-10 게이트에서 부하 중 실패했다가 단독 통과한 `실제_추가_경계_보조창_메뉴는_클립보드와_터미널의_소유_pane을_보존한다`가 이 패턴입니다. 게이트에서 다시 실패하면 같은 한 줄을 적용합니다.
- [ ] 같은 fixture를 쓰지만 `settle_startup_observations`를 부르지 않는 검사가 남아 있습니다. 실패가 관측된 검사에만 적용했습니다.

## 6. 갱신 (2026-11-30 저녁, followups 병합 게이트)

- 5절 셋째 항목 실행: 게이트(`0ab6a698`, lane 3개가 동시에 빌드하던 부하)에서 `application::file_loading_tests::실제_거절_캐시는_보조_mirror의_수명_파일_변경과_프로젝트_종료를_따른다`가 157행 단언에서 실패했고 단독 3회는 통과했습니다. 적어 둔 대로 보조 창 layout을 손으로 바꾸는 검사 10곳(`application-file-loading-tests.rs` 2, `application-context-menu-tests.rs` 5, `application-missing-draft-tests.rs` 2, `application-ide-selection-tests.rs` 1)의 `finish_mutation` 앞에 `layout.revision += 1`을 넣었습니다. 제품의 layout 변경은 `taide-layout/service.rs`가 변경마다 revision을 올리며, 검사만 그 단계를 빠뜨리고 있었습니다. 검증: 네 모듈 필터 `--test-threads=4` 29건 통과.
- 2026-12-01 shell-15 병합 게이트(`86331e61` 병합본, lane 2개가 함께 빌드하던 부하): 앱 lib 2건 실패, 나머지 단계(inspection 18·UI 793·editor 488·syntax 187·terminal 39·공용 crate 480)는 통과.
    - `application::startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는_현재_pane과_reveal을_소비한다`(`application-startup-tests.rs` 4524행): 단독 3회 통과. 2026-11-30 boundary lane에서도 부하 중 1회 실패했던 검사입니다(그때는 4531행 `readonly_after.metadata.read_only`).
    - `application::ai_completion_tests::실제_ai_inline의_후보확장은_미리보기_설정과_독립적으로_표시하고_두번에_수락한다`(`application-ai-completion-tests.rs` 115행, 첫 Tab 뒤 본문이 `console`이 아니라 `console.extra`): 단독 실행에서도 통과와 실패가 섞입니다(메인 `86331e61` 병합본 13회 중 3회 통과, shell-15 lane 빌드 9회 중 2회 통과, shell-15·status-strings가 없는 widgets-3 lane 빌드 8회 중 5회 통과). shell-15 병합 전 빌드에서도 실패하므로 이번 병합이 만든 실패가 아니고, 2026-12-01 앞선 두 게이트에서는 통과했습니다. 대기 조건을 "완성 요청이 있음"에서 "후보 목록에 snippet `con`이 있음"으로 바꿔 본 실험에서는 12회 중 5회 실패했고, 실패가 두 갈래였습니다: 후보가 있는데도 첫 Tab이 AI 제안 전체를 수락함, 후보 목록이 제한 시간 안에 끝내 채워지지 않음. 검사 대기만의 문제가 아니라 수동 완성 요청과 AI 인라인 제안 사이의 경쟁일 수 있어 실험 수정은 되돌렸습니다. 원인 조사는 후속 lane(flake-fix)에서 합니다.
- 새 테스트 부채: `taide-infra`의 `pty::tests::부분_시작_오류는_child_회수_뒤에도_held_output_callback의_실제_join을_기다린다`가 같은 게이트에서 `partial-start cleanup did not reap its child: Elapsed(())`(`crates/taide-infra/src/pty.rs` 1005행)로 실패했고, 단독 3회 중 1회 실패·2회 통과였습니다. 이 검사는 이번 게이트 script 갱신으로 처음 게이트에 들어왔고 `taide-infra`의 PTY 코드는 이번 병합들이 바꾸지 않았습니다. 재현 조건: 다른 cargo 빌드가 모든 코어를 쓰는 부하. 생략 이유: 실제 child 회수 시간이 제한(3초)을 넘는 부하 의존 실패로 보이며 원인(회수 대기의 구조)은 확인하지 않았습니다. 남은 위험: 부하가 큰 환경에서 PTY 부분 시작 실패의 정리가 늦을 수 있습니다. 실행이 필요해지는 시점: 부하 없는 게이트에서도 실패하거나 터미널 시작 실패 뒤 정리 지연이 보고될 때.
- 2026-12-01 followups-2 lane(ai-completion-race): AI 후보확장 검사 흔들림의 원인을 확정해 고쳤습니다. 제품은 LSP 완성 공급자 집합이 바뀌면(LSP가 수동 완성 요청 뒤 준비됨) 열린 완성 세션을 닫았고, 원본 Monaco는 `_updateActiveSuggestSession`으로 이전 목록을 유지한 채 다시 요청합니다. `reconcile`·`accept`·`dispatch_completion`의 닫기를 재요청으로 바꾸고, 검사는 Tab 전에 포커스 후보(`con`)가 준비된 상태를 기다리며 늦은 LSP 경로를 별도 검사로 고정했습니다. 수정 전 단독 14회 중 8회 실패, 수정 뒤 단독 30회 실패 0. 상세: `docs/quality-assurance/2026-12-01-native-lane-followups-2-ai-completion-race.md`.
- 2026-12-01 followups-2 lane(startup-outline-flake): 아웃라인 시작 검사의 부하 실패는 검사가 쓰기 가능한 디스크 파일에 손으로 넣은 readonly metadata를 늦게 도착한 디스크 관찰(`observe_file`이 metadata를 디스크에서 다시 읽음)이 되돌린 검사 결함이었습니다. 디스크를 실제 손실 디코딩 파일로 만들고 관찰 뒤에도 readonly가 유지되는지 상태 기반으로 단언합니다(수정 전 부하 5회 중 3회 실패, 수정 뒤 부하 10회 실패 0). 6절 PTY 부채는 제품 결함으로 확정해 고쳤습니다: 부분 시작 정리가 child 회수 전에 writer를 놓아 살아 있는 child의 tty에 `"\n"`+EOF echo를 남기고, 잡힌 callback 때문에 reader가 이를 비우지 못해 child 회수가 막혔습니다. writer·master 해제를 child 회수 뒤로 옮기고 결정적 재현 검사로 바꿨습니다(수정 전 3회 모두 실패, 수정 뒤 단독 3회·`pty::` 부하 5회 실패 0). 5절 둘째·넷째 항목은 원인이 달라 열어 둡니다. 상세: `docs/quality-assurance/2026-12-01-native-lane-followups-2-startup-outline-flake.md`.
- 2026-12-01 followups-2 lane(cleanups): 작은 정리 4건, 기능 행 판정 변경 없음. 누락 원본 초안 버튼의 블록 안 `ui_button` import를 `domains/editor.rs` 위쪽으로 옮김, 상태 표시줄 글꼴 아이콘 Type·SquareTerminal을 Lucide 레지스트리로 그림(화면 검사 1건), `finish_explorer` 그리기 오류가 `native explorer view failed: <종류>`로 기록됨(변경 전 실패 확인한 실제 App 검사 1건), file-log 검사 임시 디렉터리를 Drop guard로 실패 때도 지움. 관련 필터 31건·`string_audit` 2건 통과, 앱 `check --all-targets`·fmt 통과. 상세: `docs/quality-assurance/2026-12-01-native-lane-followups-2-cleanups.md`.
- 2026-12-01 followups-2 lane 리뷰 반영: 완성 `retarget`이 대기 중인 단어 fallback worker를 취소만 하고 다시 공급하지 않던 결함과 snippet choice 세션을 LSP 공급자로 retarget하던 결함을 재현 검사(수정 전 2건 실패) 뒤 고쳤습니다(choice 공급자는 원본 `exclusive` 등록이라 공급자 변경에 따르지 않음). `completion` 108건·AI 앱 검사·부하 `application::ai_` 17건 통과. 쓰이지 않는 `Lucide`는 7종이 아니라 `Music` 1종으로 정정했고, PTY 부분 시작 정리의 SIGHUP 무시 child 위험은 코드 변경 없이 남은 위험과 종료 정책 결정으로 남깁니다. 상세: ai-completion-race 6절, cleanups 6절, startup-outline-flake 6.6절.
