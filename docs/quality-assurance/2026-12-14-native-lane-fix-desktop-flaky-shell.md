# fix-desktop-flaky lane 1/2 (shell): 재시도 없는 게이트에서 흔들린 앱 검사 네 개

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/fix-desktop-flaky`(브랜치 `lane/fix-desktop-flaky`), cargo target `TAIDE-lanes/targets/fix-desktop-flaky`
- 대상 ID: flaky-git-conflict, flaky-ipc-sync, flaky-shell-layout, flaky-vsix
- 실패 기록 출처: CI run 49094642719(a6f3c010), 49108592271, 49112956437(bd7c1390)의 `app.log`, 로컬 `ci-repro-1213/slow-full-1.log`

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 결정적 재현·검사 |
| --- | --- | --- | --- | --- |
| flaky-git-conflict | fixed | 검사 결함 | `native/taide-native-app/src/application-git-editor-tests.rs` | 느린 프레임 주입(임시)으로 3/3 실패 → 수정 뒤 3/3 통과, 단독 30회 0 실패 |
| flaky-ipc-sync | fixed | 제품 결함 | `native/taide-native-app/src/domains/shell.rs`, `application-ipc-sync-tests.rs`(검사 추가) | 새 검사 `실제_app은_shell_스냅샷이_닫힘을_늦게_따라와도_닫힌_프로젝트의_문서와_탐색기를_되살리지_않는다` 고치기 전 5/5 실패 → 통과, 단독 30회 0 실패 |
| flaky-vsix | fixed | 제품 결함 | `native/taide-native-ui/src/settings-sections-view.rs`, `settings-sections-view-tests.rs`(검사 추가) | UI 검사 `plugins_버튼은_목록이_도착한_프레임의_누름도_받는다` 고치기 전 실패 → 통과, 앱 검사 단독 30회 0 실패 |
| flaky-shell-layout | deferred | 미확정 | 없음 | 재현하지 못함(4절) |

원인 문서: `docs/bug/2026-12-14-native-app-test-flake-dialog-exit-click.md`(git), `…-stale-shell-snapshot-close.md`(ipc-sync), `…-plugin-list-widget-id.md`(vsix).

공통 원인 확인: 네 검사가 함께 쓰는 helper(`project_rail_tests::{launch, step, pointer, isolated_state}`, git `until`, `Scene::step`)와 프로세스 전역 상태(`static`·`OnceLock`, `application.rs`·`domains/*`·UI crate 전체 grep)에서 검사 사이에 값을 나누는 것은 찾지 못했습니다. 검사마다 자기 tokio runtime과 egui `Context`를 만듭니다. 세 검사의 원인은 서로 달랐고, 공통점은 "느린 기기에서 비동기 응답이나 벽시계 타이머가 한 번뿐인 입력과 같은 프레임에 겹치는 것"이었습니다.

## 2. 원인과 수정

### 2.1 flaky-git-conflict (검사 결함)

- 기다린 것: 8행 lane 누름 뒤 해결 대화상자의 `Compare Changes` 버튼(`click_label` → `until`, 20초).
- 원인: 첫 해결 대화상자에서 `Accept Current Change`를 누른 직후 그 대화상자는 0.2초(egui 시간) 동안 퇴장하며, 그동안 `Presences::input_hook`(`taide-native-ui/src/ui-dialog.rs` 463~479행)이 포인터 누름을 버립니다. git 검사 프레임은 egui 시간을 프레임당 1/60초로 진행하므로 퇴장은 12프레임입니다. 그 사이 `reparsed` 대기는 벽시계 150ms(`REPARSE_DELAY`)를 기다리므로, 부하가 없으면 수십 프레임, 부하가 크면 2~4프레임만 지납니다.
- 증거: 16-thread 저우선순위 실행에서 실패한 순간의 임시 출력 `modal=Some(taide-git-resolve-conflict)`, `layer_id_at(누른 위치)=같은 대화상자`, `regions=[8]`, 줄 위치 변화 없음, `pending=None`. 느린 프레임 주입(대기 전 한 프레임 + `REPARSE_DELAY` 정지) 3회 모두 CI와 같은 `phase=Compare Changes`.
- 원본 근거: 원본 Radix 대화상자도 퇴장 애니메이션 동안 overlay가 아래 클릭을 막습니다. 제품 동작은 바꾸지 않았습니다.
- 수정: 두 번째 lane 누름 전에 `until_dialog_exited`. 같은 검사의 비교 대화상자 뒤 누름이 이미 쓰는 방식입니다.

### 2.2 flaky-ipc-sync (제품 결함)

- 단언: 닫힌 프로젝트의 문서가 풀린 프레임에 그 프로젝트의 탐색기 mount 상태가 없어야 함(244행).
- 원인: `ProjectClosed`는 paint sink가 publish 즉시 provider inbox에 기록하고, shell 스냅샷은 controller 작업 task가 나중에 다시 읽습니다. 스냅샷이 늦으면 닫힘을 처리한 프레임이 낡은 스냅샷(닫힌 프로젝트의 slot·layout)으로 그려 탐색기 상태를 다시 만들고, tree를 다시 요청하고, 닫힌 파일의 `OpenDocument`를 다시 보냅니다. 사용자도 느린 기기에서 앱 밖(IPC·CLI)이나 rail로 닫을 때 겪는 경합입니다(닫힌 프로젝트 문서가 소유 프로젝트 없이 다시 열림).
- 원본 근거: `src/app/providers/ipc-sync-provider.tsx` 313~331행의 `projectClosed` 처리(문서·쿼리 정리). 정리 시점을 스냅샷이 닫힘을 반영한 뒤로 미뤄도 정리 결과는 같습니다.
- 수정: `forget_closed_project`(`domains/shell.rs`)는 스냅샷이 아직 그 프로젝트를 보여 주면(`snapshot.project(id)` 또는 `snapshot.layouts`) `ProjectClosed`를 provider inbox에 다시 넣고 다음 tick에 정리합니다. rail 닫기 응답 경로도 같은 함수를 지나므로 함께 고쳐졌습니다.
- 결정적 재현: 새 검사는 `project_close`의 이벤트를 붙잡고 mutation guard를 잡아(스냅샷 재읽기가 guard를 기다림) 이벤트를 실제 `services.events`로 publish한 뒤 한 프레임을 그립니다. 그 프레임에서 닫힌 파일 재열기·tree 재요청·탐색기 재생성이 없어야 하고, guard를 놓은 뒤에는 모든 캐시가 비어야 합니다.

### 2.3 flaky-vsix (제품 결함)

- 단언: `Import from VSIX…` 누름 뒤 파일 선택 요청 1건(334행). CI에서 0건.
- 원인: Plugins section이 버튼 줄 앞에 목록 상태별로 다른 위젯(Pending: Label 1개, 빈 목록: Frame)을 그려 부모 `Ui`의 자동 id 카운터 소비가 1과 2로 달랐습니다. 목록 응답이 도착한 프레임에 네 버튼의 egui id가 모두 바뀌고, egui는 직전 프레임의 id로 hit한 누름을 버립니다. Settings section 요청은 한 작업자가 차례로 처리하므로 실제 PATH를 훑는 LSP 감지가 느리면 Plugins 응답도 늦어져 누름 프레임과 겹칩니다.
- 증거: 임시 검사에서 LSP 감지 port를 잠갔다 풀어 Plugins 응답을 누름 프레임에 맞추면 매번 실패. 임시 출력: 카드 카운터는 매 프레임 같고, `plugins()` 안 버튼 줄 직전 카운터만 +1, VSIX 버튼 egui id 변경. 수정 뒤 같은 임시 검사에서 id 유지·`picks=1`.
- 원본 근거: `src/widgets/plugin-manager/plugin-manager.tsx` 50~68행은 목록 상태를 `PluginListBody` 한 자식 안에서만 바꾸고 버튼 줄을 그 다음 형제로 둡니다.
- 수정: 상태별 블록을 `ui.scope`로 감싸 카운터 소비를 1로 고정했습니다(`PluginListBody` 한 자식과 같은 모양). 배치는 같습니다.

## 3. 실패 검사 → 통과 기록

### 3.1 기준 수(고치기 전)

- 앱 lib: CI run 49112956437(bd7c1390, 이 lane HEAD ca93f3c2와 코드 동일) `1426 passed; 3 failed`(검사 1429개).
- UI crate 전체(`--features native-host,inspection -- --skip snippet_`): lib 501 + 통합 536 = 1037 통과, 1 실패(`tests/snippet-parser.rs`의 `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`, worktree에 node_modules가 없어 bun oracle 실패. 이름에 `snippet_`이 없어 skip에 걸리지 않음).

### 3.2 재현(고치기 전)

- ipc-sync 새 검사, repeat script 5회: 5회 모두 `panicked at src/domains/../application-ipc-sync-tests.rs:305:5: 닫힌 프로젝트의 파일을 다시 열지 않습니다`.
- git 검사 + 느린 프레임 주입, repeat script 3회: 3회 모두 `panicked at src/domains/../application-git-base-tests.rs:149:9: phase=Compare Changes`(각 21초).
- UI 새 검사: `panicked at src/settings-sections-view-tests.rs:1064:9: plugins=0`.
- 부하 실행 1(저우선순위, `--test-threads=16`, 진단 출력 포함): `1408 passed; 21 failed`, git 충돌 검사 실패(2.1절 진단). 나머지 20개는 4절.

### 3.3 수정 뒤

- git 검사 + 느린 프레임 주입(임시) 3회: 3/3 통과. 주입은 지웠습니다.
- repeat script 단독 30회(`--test-threads=4`):
    - `충돌_파일은_영역_배경과_lane을` + `gutter_누름은_hunk_discard`: 30 ok, 0 failed(각 회 2 passed)
    - `앱_밖에서_닫힌_프로젝트의_문서와_탐색기_캐시를_비운다` + `닫힘을_늦게_따라와도` + `vsix_가져오기는`: 30 ok, 0 failed(각 회 3 passed)
- `ipc_sync_tests` 6 통과, `project_rail_tests`·`explorer_search_tests` 22 통과, UI `plugins_ vsix_ 설정_버튼은 설정_대화상자_5종` 10 통과.
- UI crate 전체: lib 502 + 통합 536 = 1038 통과, 같은 1 실패(snippet-parser monaco oracle, node_modules).
- 부하 실행 2(저우선순위, `--test-threads=4`, vsix·shell 진단 출력 포함, ipc-sync·git 수정 뒤·vsix 수정 전): `1429 passed; 0 failed`(250.41초).
- 최종 실행 1(저우선순위, `--test-threads=4`, 최종 코드): `1427 passed; 2 failed`(266.10초). 실패 2건은 다음 묶음 대상(`startup_tests::actual_app의_아웃라인_workspace_심볼과_구문_접기는…` `left: (6, false) right: (4, false)`, `emmet_tests::native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다` `left: "div.foo "`). 이 묶음 네 검사는 통과.
- 최종 실행 2: `1429 passed; 0 failed`(5.1절).
- 휴지통 검사: 세 이름을 `--skip`으로 넘겼고, lib에 있는 것은 1개(`1 filtered out`)입니다. `tests/explorer-delete.rs`는 실행하지 않았습니다.
- `cargo clippy --all-targets --no-deps -- -D warnings`: 앱 종료 0, UI(`--features native-host,inspection`) 종료 0. `cargo fmt -- --check`: 앱 0, UI 0.
- 임시 출력: `git diff`에 `DIAG`·`eprintln!`·`diag_` 없음(5.2절).

## 4. flaky-shell-layout (deferred)

- 실패: CI run 49112956437 `src/application-shell-layout-tests.rs:146` `phase=pane sizes saved`(10초). slot 분할선 끌기는 통과했고 pane 분할선 끌기의 크기가 runtime에 저장되지 않았습니다.
- 재현 시도: 저우선순위 16-thread 1회, 4-thread 3회, 진단 출력을 넣은 단독 1회 모두 통과. 정상 경로의 프레임 기록: hover에서 분할선 hover, press에서 `dragged_id=pane-split`, release에서 `pane_sizes=[60.64, 39.36]`, 오류 toast 없음, modal 없음.
- 배제한 가설(근거):
    - 대화상자 퇴장 입력 차단: 이 검사는 대화상자를 열지 않습니다.
    - 위젯 id 변경: 분할선 id는 `("pane-split", project, split).with(index)` 명시 id입니다(`taide-native-ui/src/shell.rs` `split_regions`).
    - layouts 덮어쓰기: `state.layouts`를 쓰는 앱 경로(`tabs.rs`, `terminal_tabs.rs`, `editor-view-state.rs`, `untitled.rs`, `missing_draft.rs` 등)는 모두 mutation guard 안에서 읽고 씁니다.
    - `flush_dirty` 실패로 그 프레임 intent 버림(`application.rs` 2198~2206행): 이 검사는 문서를 편집하지 않아 `pending_dirty`가 비어 있습니다.
- 남은 후보와 다음에 볼 곳: (1) 끌기 중 한 프레임이라도 `is_enabled`가 false면 `response.dragged()`가 꺼져 `live`가 넓어지지 않은 채 커밋됩니다(`application.rs` 1725~1734행의 조건 중 비동기로 바뀌는 것). (2) CI 러너의 "동작 줄이기"가 켜져 있으면 toast가 있는 프레임이 2 pass가 됩니다(`docs/bug/2026-12-13-native-ci-popup-and-paint-assertions.md`). (3) 문서 적재가 끌기 프레임과 겹칠 때 분할선 hit 영역(`RESIZE_HIT_SIZE`)과 편집기 위젯의 hit 순서. 다음 단계는 CI와 같은 3코어 VM에서 press·move·release 프레임마다 `dragged_id`, `is_enabled`, pass 수를 남기는 임시 출력입니다.
- 갱신(2026-12-14, fix-desktop-4 overload): 후보 주입 다섯 가운데 "이동 프레임 동안 `is_enabled` 거짓"만 같은 실패(`[50.0, 50.0]`)를 냈고, 2 pass 프레임(누름·이동·놓음)과 toast는 재현되지 않았습니다. 이 검사 경로에서 차단 조건이 켜질 곳은 찾지 못해 deferred로 두고, 실패 메시지에 프레임별 끌기 상태·차단 조건·pass 수를 넣었습니다. QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 5절.

## 5. 다른 검사의 실패(이 묶음 밖)

부하 실행 1(16-thread, E-core 한정)에서만 실패하고 4-thread 실행 세 번에서는 통과한 검사:

| 검사 | 메시지 | 판단 |
| --- | --- | --- |
| `typescript_tests` 12개 | `phase=… ; tasks=9; lsp=[None]`(inlay-hints helper 대기 초과) | 같은 필터를 부하 없이 다시 돌리면 15개 모두 통과. 내장 TS 작업자 응답이 극단 부하에서 deadline을 넘긴 것으로 보이나 "끝내 오지 않음"인지 확인하지 않음 |
| `minimap_tests::실제_app_ts_파일의_mark와_region은…` | `left: ["X\";", "Bar"] right: ["Foo", "Bar"]` | 미확인 |
| `editor_boundary_tests::실제_app은_팔레트_그리기_panic을…` | `assertion failed: !application.toasts.inspection().is_empty()` | 미확인 |
| `markdown_tests::실제_markdown_두_뷰는…` | `editor-markdown.rs:193 assertion failed: source.pending.is_some()` | 미확인 |
| `consumer_tests::native_ai_inline은_설정된_문맥과_ghost를…` | `fixture.painted … contains("완성")` | 미확인 |
| `claude_history_tests::실제_app_claude_diff_revert_block은…` | `phase=cursor hunk button` | 미확인 |

다음 묶음 대상 세 검사(`startup_tests` 아웃라인, `emmet_tests` 기존후보, `native_ai_inline은_선택후보만…`)도 부하 실행 1과 최종 실행 1에서 실패했습니다. 다음 묶음에서 다룹니다.

갱신(2026-12-14, fix-desktop-4 overload): 위 표의 minimap(TextMate 줄당 시간 제한, 원본과 같음, 결정 필요), 팔레트 panic(toast 수명, 고침), markdown(검사 도우미 대기, 고침), claude revert(같은 자리 두 번 누름, `phase=cursor hunk button`을 고침. exit 묶음의 `phase=reverted`는 다른 단계라 남음), `typescript_tests`(내장 TS 서비스가 과부하에서 약 20배 느림, 결정 필요)의 원인을 확인했습니다. QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md`.

### 5.1 최종 실행 2

저우선순위, `--test-threads=4`, 최종 코드: `1429 passed; 0 failed; 1 filtered out`(246.35초). 두 번의 최종 실행에서 이 묶음 네 검사의 실패는 0입니다(flaky-shell-layout은 통과했지만 원인을 찾지 못했으므로 fixed로 적지 않습니다).

### 5.2 임시 출력 확인

`git -C <worktree> diff`에서 `DIAG`, `eprintln!`, `diag_`, `std::thread::sleep(crate::git_conflict::REPARSE_DELAY)`가 없음을 확인했습니다.

## 6. 같은 패턴 검사

| 패턴 | 찾은 곳 | 조치 |
| --- | --- | --- |
| 대화상자 버튼 누름 뒤 퇴장을 기다리지 않고 그 아래를 누름 | `application-git-editor-tests.rs` 충돌 검사(두 번째 lane), hunk discard 취소 뒤 lane 누름(`settle` 두 번 = 정확히 12프레임, 퇴장 길이와 같음) | 두 곳에 `until_dialog_exited` |
| 같은 모양 확인 | `application-git-changes-tests.rs`(퇴장까지 `!has_text(title)` 대기, 확인 뒤 `hover`가 13프레임 이상), `application-git-commit-tests.rs`, `application-git-graph-tests.rs`(이미 `until_dialog_exited`) | 변경 없음 |
| 상태별 위젯 뒤의 버튼(자동 id 이동) | `settings-sections-view.rs` Plugins | `ui.scope` |
| 같은 모양 후보 | 같은 파일의 CLI(607행 부근), hooks(767행), AI 모델(1513~1579행), sync(2578행), remote(2871행) | 테스트 부채(9절) |
| 닫힘 정리와 스냅샷 경쟁 | `forget_closed_project` 호출부 두 곳(provider event, rail 응답) | 함수 안에서 함께 처리 |

## 7. 원본과 다르게 둔 점

- 닫힘 정리를 스냅샷이 따라올 때까지 미룹니다. 원본은 React 쿼리 무효화와 slot 재조회가 같은 렌더 주기에서 맞춰지므로 이 경쟁이 드러나지 않습니다. 정리 결과는 같습니다.

## 8. 사용자 실기 항목

- 느린 기기(또는 다른 무거운 작업 중)에서 CLI `taide`로 프로젝트를 닫은 직후: 탐색기와 탭이 사라지고 닫힌 파일이 다시 열리지 않으며 오류 toast가 없어야 합니다. 근거: 2.2절.
- Settings를 연 직후 Plugins 목록이 "Loading…"에서 바뀌는 순간 `Import from VSIX…`나 `Install`을 눌러도 파일 선택창이 떠야 합니다. 근거: 2.3절.

## 9. 테스트 부채

- flaky-shell-layout 원인 미확정(4절). 재현 조건: CI 3코어 VM 부하. 남은 위험: 재시도 없는 게이트에서 다시 실패할 수 있음. 다음 묶음이나 메인 CI 관찰 때 4절의 임시 출력으로 확인.
- 부하 실행 1에서만 실패한 검사 20개(5절). 16-thread·E-core 한정은 CI보다 훨씬 무거운 조건이라 이번 묶음에서 원인을 보지 않았습니다. CI에서 다시 보이면 각 검사를 이 lane 방식(진입 경로·한 번뿐인 소비·벽시계 타이머)으로 확인.
- Settings section의 다른 상태별 블록 뒤 버튼(6절 후보): 같은 순간 누름이 버려지는지 UI 검사로 확인하지 않았습니다. 그 section의 검사가 흔들리면 같은 `ui.scope` 처리로 고칩니다.
- 실제 App 검사가 OS의 "동작 줄이기" 설정을 읽는 환경 의존(2026-12-13 기록)은 그대로입니다.
- remote-web wasm check: UI crate를 바꿨지만 2026-12-14 결정으로 native 원격을 삭제하는 중이라 실행하지 않았습니다(lane 지시).
