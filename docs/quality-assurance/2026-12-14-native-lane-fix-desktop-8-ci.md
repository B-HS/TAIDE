# fix-desktop-8 lane 1/2 (ci): CI run 49299422210에서 처음 실패한 앱 검사 두 개

- 날짜: 2026-12-14
- worktree: `TAIDE-lanes/fix-desktop-8`(브랜치 `lane/fix-desktop-8`, 기준 fix-desktop-7 커밋 6f46f8c7), cargo target `TAIDE-lanes/targets/fix-desktop-8`
- 대상 ID: ci2-colors-readonly, ci2-aux-search
- 실패 기록 출처: CI run 49299422210(병합 커밋 6c281fe9) `app.log` 1502~1521행: `1359 passed; 2 failed`(223.15초)
- 출발점: `2026-12-14-native-lane-fix-desktop-flaky-shell.md`·`…-editor.md`, `docs/bug/2026-12-14-native-app-test-flake-*.md` 여섯 개. 두 검사의 원인은 앞 lane 원인 유형의 (마) 낡은 관찰이 뒤늦게 적용됨, (다) 비동기 결과가 오기 전에 입력에 해당했습니다.

## 1. 판정 표

| id | 판정 | 원인 분류 | 고친 파일 | 결정적 재현·검사 |
| --- | --- | --- | --- | --- |
| ci2-colors-readonly | fixed | 검사 결함(검사가 store에만 쓴 읽기 전용 표시를 늦게 온 시작 재검사 관찰이 디스크 판정으로 되돌림). 제품에는 판정 전 편집 창 없음(2.1절 표) | `native/taide-native-app/src/application-colors-tests.rs` | 늦은 `FsRescanRequired` 주입 임시 검사 1/1 실패(CI와 같은 값) → 고친 fixture에 같은 주입 통과, 고친 검사 단독 30회 0 실패 |
| ci2-aux-search | fixed | 검사 결함(보조 창 파일이 검색 입력 누름 뒤에 열려 편집기 첫 포커스가 입력을 가져감). 제품 동작은 원본과 같음 | `native/taide-native-app/src/application-search-panel-tests.rs` | 문서 열기를 mutation guard로 멈추는 임시 검사 1/1 실패(CI와 같은 `phase=auxiliary results`) → 고친 대기에 같은 주입 통과, 고친 검사 단독 30회 0 실패 |

원인 문서: `docs/bug/2026-12-14-native-app-test-flake-colors-readonly-late-observation.md`, `docs/bug/2026-12-14-native-app-test-flake-aux-search-editor-initial-focus.md`.

제품 코드, UI crate, taide-model, Cargo.toml·Cargo.lock은 바꾸지 않았습니다. 데스크톱 동작 변화가 없으므로 UI crate 전체 검사는 실행하지 않았습니다(remote-web wasm check는 crate 삭제로 해당 없음).

## 2. 원인과 수정

### 2.1 ci2-colors-readonly (검사 결함)

- 실패 지점: `application-colors-tests.rs:433`(기준 커밋 줄 번호 그대로) `assert_eq!(text(application, document), CSS)`. 색 선택기의 표현 클릭이 본문을 `hsl(0, 100%, 50%)`로 바꿨습니다.
- 검사가 한 일: 쓰기 가능한 `current.css`를 연 뒤 `store.retarget_file`로 metadata의 `read_only`만 `true`로 바꿈. 디스크는 그대로 쓰기 가능.
- 제품 경로: 시작 감시자 복원(`projects.rs` 67~90행)이 `FsRescanRequired`를 publish → `tick_explorer_search_trees`(`domains/explorer_search.rs` 1290~1314행)가 열린 문서 관찰을 줄 세움 → `ObserveFile` 응답 → `EditorStore::observe_file`(`taide-native-editor/src/store.rs` 1124~1138행)이 같은 내용이면 metadata를 디스크 판정(`read_only=false`)으로 다시 씀. 이 관찰이 검사의 표시 뒤에 적용되면 색 선택기 `apply`(`editor-colors.rs` 933~955행)가 `read_only=false`를 읽고 편집합니다.
- 두 가설의 구분(lane 지시): (1) 제품에서 읽기 전용 판정이 비동기로 늦게 와 그 전에 편집이 들어가는 경합인가 → 아님. 판정은 문서를 만드는 같은 commit에 `DocumentMetadata::from_opened`로 들어오고 그 전에는 편집기가 없습니다. (2) 검사가 읽기 전용이 적용되기 전에 색을 바꿨는가 → 정확히는 검사가 만든 읽기 전용 표시가 제품의 디스크 관찰로 정당하게 지워진 것입니다.
- 같은 창(판정 전)에 다른 편집 입력이 들어가는 경로 확인:

| 경로 | 판정이 들어오는 때 | 판정 전 편집 |
| --- | --- | --- |
| 파일 열기(`OpenDocument` → `commit_file` → `admit_file_document`, `store.rs` 604~626행) | 문서 생성과 같은 호출(`document.rs` 109~121행, 원천 `crates/taide-file/src/service.rs` 97·115행) | 없음(문서가 없으면 탭은 로딩 상태) |
| 키 입력·붙여넣기·IME, 찾기 바꾸기, 색 선택기, 서식·이름 바꾸기·코드 작업·AI 편집 | 적용 때 store의 현재 `metadata.read_only`(예: `editor-colors.rs` 939~943행, `domains/editor.rs` 7298·7455행) | 없음(같은 이유). 경로별 실행 검사는 이 묶음에서 새로 쓰지 않았습니다 |
| 열린 뒤 디스크 파일이 커지거나 손실 인코딩으로 바뀜 | 감시자 이벤트 → 관찰 응답 | 관찰 전까지 옛 판정으로 편집됨. 원본도 파일 쿼리 재조회 전까지 같음. 저장은 `save_snapshot`이 guard 아래 디스크를 다시 열어 `read_only`면 거절(`file_sync.rs` 129~134행)하므로 디스크 데이터는 보호됨 |

- 원본 근거: `src/widgets/editor-pane/editor-pane.tsx` 76행(파일 쿼리), 363행(`isPending`이면 빈 `div`), 421행(`readOnly={file.readOnly}`).
- 수정: fixture setup에서 손실 디코딩되는 바이트 `b"a { color: #ff0000; }\n/* \xff */\n"`를 써서 디스크 자체가 읽기 전용(`encoding_lossy`)인 파일을 엽니다(`read_only_css_fixture`, 리뷰 반영 뒤 공용 `fixture_with_lossy_css`, 10절). 검사는 읽기 전용으로 열렸는지, 본문이 디스크 내용과 같은지를 먼저 단언하고, 표현 클릭 뒤 본문이 그대로인지 단언합니다. 어떤 관찰이 와도 디스크 판정이 같아 시점과 무관합니다.
- 기대값 변경이 아닌 근거(`04-rules-and-conventions.md` 1.3): 단언하는 동작은 "읽기 전용 문서에서 색을 바꿔도 본문은 열린 내용 그대로"로 같고, 비교 문자열이 `CSS` 상수에서 fixture가 쓴 디스크 내용(`String::from_utf8_lossy(LOSSY_CSS)`)으로 바뀐 것은 읽기 전용을 디스크에서 만들기 위해 파일 내용이 바뀌었기 때문입니다. 읽기 전용으로 열렸다는 전제(`metadata.read_only`)와 클릭 전 본문을 새로 단언하므로 약해지지 않았습니다. 같은 파일의 다른 색 검사 열 개의 fixture와 단언은 그대로입니다.
- 앞 lane helper `settle_startup_observations`를 쓰지 않은 이유: `attach`가 guard를 놓은 뒤(`projects.rs` 177행)와 publish(81~83행) 사이 창이 남아 완전한 대기가 아닙니다(bug 문서 "해결").

### 2.2 ci2-aux-search (검사 결함)

- 실패 지점: `application-auxiliary-window-tests.rs:122`의 `step_until` 대기 초과, phase `auxiliary results`(검사 본문 `application-search-panel-tests.rs` 555행, 기준 커밋). 기준 커밋(fix-desktop-7)이 `application-auxiliary-window-tests.rs`에 더한 html 미리보기 선택 4줄은 2267행 부근(`실제_app_보조_창_html_미리보기는…`)이라 helper `step_until`(110~125행)의 줄은 그대로이고, `application-search-panel-tests.rs`와 `application-colors-tests.rs`는 CI 커밋 6c281fe9와 같습니다(`git diff --stat 6c281fe9 HEAD`).
- 확인한 지점: 검색 stream과 보조 창 표면의 구독(`search_stream::Streams` session = 창 label + `search-panel-{explorer slot}`, `SearchFinished` → `symbol_sidebars.get_mut(mount)` → `Panel::finish`), 주 창과 보조 창은 서로 다른 session이라 상태를 나누지 않음, 보조 창은 매 프레임 `show_auxiliary_windows`에서 immediate viewport로 그려짐(`domains/shell.rs` 1570~1658행). 이 셋은 원인이 아니었습니다.
- 원인: 보조 창의 포커스된 pane은 `a.txt` 파일 탭입니다. 편집기는 처음 그려지는 프레임에 포커스를 요청합니다(`domains/editor.rs` 6840~6844·7333·7660~7662행). 문서가 검색 입력 누름 뒤에 열리면 그 프레임에 편집기가 포커스를 가져가고, `needle`과 Enter가 편집기로 들어가 검색 입력의 `take_enter`(`taide-native-ui/src/search-panel.rs` 511~541행)가 Enter를 받지 못합니다.
- 원본 근거: `src/features/editor/code-editor.tsx` 360~374행(처음 붙을 때 `autoFocus && isPathChange`면 `editor.focus()`), `src/widgets/editor-area/pane-node-view.tsx` 179행(`autoFocus={node.id === focusedPaneId}`), `editor-pane.tsx` 363행(파일 도착 전 빈 `div`). 제품 동작은 원본과 같으므로 바꾸지 않았습니다.
- 수정: 검색 입력을 누르기 전에 `shell_state.auxiliary_windows.focused_editor(auxiliary).is_some()`(그 창 편집기의 첫 포커스가 끝남)을 프레임을 그리며 기다립니다.

## 3. 실패 검사 → 통과 기록

### 3.1 기준 수(고치기 전)

- CI run 49299422210: 앱 lib `1359 passed; 2 failed`(이 두 검사). 이 worktree(fix-desktop-7 기준)의 앱 lib 검사는 1364개입니다(필터 실행의 `1362 filtered out` + 2).
- 고치기 전 두 검사 단독(repeat script 5회, `--test-threads=4`): 5 ok, 0 failed(각 회 0.41초). 부하 없이는 재현되지 않습니다.

### 3.2 결정적 재현(고치기 전 검사 순서, 임시 검사, 모두 지움)

- colors: `settle_startup_observations` → `retarget_file`로 읽기 전용 표시 → `services.events.publish(FsRescanRequired)` → 관찰이 줄 섰다 끝날 때까지 프레임 → 원래 검사의 견본 클릭·표현 클릭. 임시 출력 `DIAG read_only after late rescan = false`, `panicked at src/domains/../application-colors-tests.rs:1010:5: assertion left == right failed, left: "a { color: hsl(0, 100%, 50%); }\n", right: "a { color: #ff0000; }\n"`(`0 passed; 1 failed`).
- aux-search: 첫 프레임 전 `begin_owned_mutation()` guard를 쥐고 Search 탭·안내 문구·입력 누름까지 진행 → guard를 놓아 `a.txt`가 열리게 함 → 원래 검사의 `needle`·Enter. 임시 출력 `DIAG before release: files=[] focused_editor=None`, `DIAG after load: … focused_editor=Some((PaneId(..), TabId(..)))`, `DIAG after enter: documents=["needle\nneedle one\nother\n"]`, `panicked at src/application-auxiliary-window-tests.rs:122:9: phase=auxiliary results`(10.42초).

### 3.3 수정 뒤

- 같은 주입을 고친 검사 순서에 적용한 임시 검사 두 개(모두 지움): `DIAG read_only after late rescan = true`, `DIAG gated: files=[] focused_editor=None` → 새 대기가 문서 도착과 편집기 첫 포커스를 기다림 → `DIAG after enter: documents=["needle one\nother\n"]` → `test result: ok. 2 passed; 0 failed`.
- repeat script 단독 30회(`--test-threads=4`, 필터 `보조_창_검색_보기의_일치는` + `읽기_전용_문서는_견본과_선택기를`): `summary: 30 ok, 0 failed`(각 회 `2 passed; 0 failed; 1362 filtered out`, 0.41~0.62초).
- 앱 lib 전체 저우선순위 두 번: 4절.
- clippy·fmt: 5절.

## 4. 앱 lib 전체 실행

명령: `taskpolicy -b cargo test --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir <lane target> --no-fail-fast -- --test-threads=4 --skip <휴지통 검사 3개>`(다른 lane이 동시에 빌드·검사 중). 임시 검사와 임시 출력을 모두 지운 최종 코드입니다. 휴지통 검사 세 이름은 lib에 더 없어 `0 filtered out`이고, `tests/explorer-delete.rs`는 실행하지 않았습니다.

- 실행 1: `test result: FAILED. 1357 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 497.60s`. 이 묶음 두 검사는 통과했습니다. 실패 7개(이 묶음 대상 아님):

| 검사 | 메시지 | 담당 |
| --- | --- | --- |
| `editor_boundary_tests::실제_app은_팔레트_그리기_panic을…` | `application-editor-boundary-tests.rs:934:5: assertion failed: !application.toasts.inspection().is_empty()` | fix-desktop-4 |
| `minimap_tests::실제_app_ts_파일의_mark와_region은…` | `application-minimap-tests.rs:60:5: left: ["X\";", "Bar"] right: ["Foo", "Bar"]` | fix-desktop-4 |
| `typescript_tests::실제_app_ts_large_등급_문서는…` | `application-inlay-hints-tests.rs:106:5: phase=built-in typescript service before the large tier; tasks=9; lsp=[None]` | fix-desktop-4 |
| `typescript_tests::실제_app_ts_본문_메뉴는…` | `…:106:5: phase=typescript menu selection format; tasks=9; lsp=[None]` | fix-desktop-4 |
| `typescript_tests::실제_app_ts_빠른수정은…` | `…:106:5: phase=typescript syntax markers; tasks=9; lsp=[None]` | fix-desktop-4 |
| `typescript_tests::실제_app_ts_섞인_줄바꿈_문서의…` | `…:106:5: phase=mixed line ending syntax marker; tasks=9; lsp=[None]` | fix-desktop-4 |
| `startup_tests::actual_app의_문서_선택_peek와_저장_포맷은_현재_편집_폭과_소유를_보존한다` | `application-startup-tests.rs:1651:5: left: (["formatted:2:false:formatted:4:true:input!!"], 17, true, false) right: (…, 17, true, true)`(마지막 값 `metadata.read_only`) | 다음 묶음(새로 보임). 검사가 디스크에 손실 바이트를 직접 쓰고(1592~1594행) `store.observe_file`로 읽기 전용을 표시하므로(1597~1600행), 앞 저장으로 시작된 관찰이 쓰기 전 디스크를 읽고 뒤늦게 적용되는 앞 lane 아웃라인 검사와 같은 모양(후보 마)으로 보입니다. 확인하지 않았습니다 |

- 실행 2: `test result: ok. 1364 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 293.79s`.
- 두 실행 모두 이 묶음 두 검사(`colors_tests::실제_app_읽기_전용_문서는…`, `search_panel_tests::실제_app_보조_창_검색_보기의_일치는…`)의 실패는 0입니다. 검사 수 1364는 고치기 전과 같습니다(임시 검사는 모두 지움, 새 검사 없음).
- 두 실행 모두 끝까지 종료했습니다(매달림으로 멈춘 실행 없음).

## 5. 정적 검사와 임시 코드 확인

- `cargo clippy --quiet --manifest-path <worktree>/native/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline --target-dir <lane target> -- -D warnings`: 종료 0(출력에 `native/taide-native-app/src` 진단과 `error` 줄 0건, 남은 경고는 vendor crate 빌드 경고). 기본 feature 기준이라 `--features inspection` 전용 파일은 포함하지 않습니다. inspection clippy는 10절.
- `cargo fmt --manifest-path <worktree>/native/taide-native-app/Cargo.toml -- --check`: 종료 0, 출력 없음.
- UI crate·taide-model·Cargo 파일 변경 없음이라 UI 전체 검사는 실행하지 않았습니다.
- 임시 검사·출력: `git diff -G "DIAG|eprintln!|diag_|begin_owned_mutation" --stat` 출력 없음. 바뀐 Rust 파일은 검사 파일 두 개뿐입니다(`git status --short`).
- 사용자 문구 추가 없음(string_audit 해당 없음).

## 6. 같은 패턴 검사(이 묶음에서 고치지 않음)

| 패턴 | 찾은 곳 | 판단 |
| --- | --- | --- |
| 쓰기 가능한 디스크 파일을 연 실제 App에서 store에만 `read_only=true`를 표시(`observe_file`·`retarget_file`) | `application-selection-ranges-tests.rs` 200행, `application-context-menu-tests.rs` 782·1237행, `application-json-tests.rs` 1160·2486행, `application-code-actions-tests.rs` 760·1012행, `application-startup-tests.rs` 554행, `application-editor-message-tests.rs` 89행, `application-tab-boundary-tests.rs` 3511행, `application-sticky-definition-tests.rs` 119행 | 시작 재검사 관찰이 표시 뒤에 오면 같은 방식으로 읽기 전용이 풀릴 수 있음. `application-ide-selection-tests.rs` 113행만 `settle_startup_observations`를 먼저 부름(남은 창은 2.1절). 다음 묶음(반복 실행 수집)에서 흔들림이 보이면 디스크 읽기 전용 파일로 바꿈 |
| 디스크에 손실 바이트를 직접 쓰고(mutation guard 밖) 같은 내용을 `store.observe_file`로 넣음 | `application-startup-tests.rs` 1592~1600행(4절 실행 1에서 실패) | 앞 저장의 관찰이 쓰기 전 디스크를 읽고 뒤늦게 적용되면 읽기 전용이 풀림(앞 lane 아웃라인 검사 2절과 같은 모양으로 보임, 미확인). 다음 묶음 대상 |
| 스냅샷 사본의 `metadata.read_only`만 바꿔 provider 판정을 봄 | `application-typescript-tests.rs` 819·1518행, `application-json-tests.rs` 2338행 | store를 바꾸지 않으므로 관찰과 무관, 해당 없음 |
| 파일 탭이 포커스된 창에서 문서가 열리기 전에 다른 입력에 타자 | `application-auxiliary-window-tests.rs` 1092~1143행(보조 창 `z.txt` 활성, 탐색기 이름 바꾸기 입력에 타자. 앞 단계 대기가 여럿 있지만 문서 열림은 기다리지 않음) | 같은 원인으로 흔들릴 수 있는 후보. 다음 묶음에서 확인 |
| 같은 모양 확인 | `application-auxiliary-window-tests.rs` 2600~2634행(문서 두 개와 편집기 keymap 대상 등록을 기다린 뒤 편집기에 타자), 주 창 검색 검사들(첫 타자 때 주 창 layout에 파일 탭이 없음. 첫 검사의 범위 Enter는 `b.txt` 편집기의 reveal 소비, 곧 첫 그리기를 기다린 뒤) | 해당 없음 |

## 7. 원본과 다르게 둔 점

- 없음(제품 코드 변경 없음).

## 8. 사용자 실기 항목

- 느린 기기(또는 무거운 작업 중)에서 파일 탭이 있는 보조 창을 연 직후, 파일이 열리기 전에 그 창의 검색 입력을 눌러 타자: 파일이 열리는 순간 키보드 포커스가 편집기로 넘어갑니다. 원본(`code-editor.tsx` 360~374행)과 같은 동작이며 이 lane은 바꾸지 않았습니다. 근거 2.2절.
- 손실 인코딩(예: Latin-1 바이트가 섞인) CSS 파일을 열어 색 견본을 누르고 표현을 바꿔도 본문이 바뀌지 않고 읽기 전용 안내가 보여야 합니다. 근거 2.1절.

## 9. 테스트 부채

- 6절의 읽기 전용 흉내 검사 11곳과 보조 창 이름 바꾸기 검사: 재현 조건은 시작 감시자 복원이나 문서 열기가 검사 진행보다 늦은 부하. 지금 고치지 않은 이유는 이 묶음 대상(CI 실패 두 건) 밖이고 아직 실패 기록이 없기 때문. 6절의 디스크 직접 쓰기 검사(`startup_tests::actual_app의_문서_선택_peek와_저장_포맷은…`)는 4절 실행 1에서 실패했으므로 다음 묶음에서 먼저 봅니다. 다음 묶음(반복 실행 수집)이나 CI에서 실패하면 2.1·2.2절 방식으로 고칩니다.
- `settle_startup_observations`의 남은 창(2.1절): helper를 쓰는 세 검사(`application-ide-selection-tests.rs` 113·283행, `application-view-state-tests.rs` 1678행)에 남은 위험. 결정적 재현은 하지 않았습니다.
- 6절 읽기 전용 흉내 검사 목록은 다음 묶음(sweep)과 그 리뷰 반영에서 16곳으로 넓혀 다시 적었습니다(`2026-12-14-native-lane-fix-desktop-8-sweep.md` 3절·10절·11.2절). 이 묶음의 6절 목록만으로 이 계열의 전부라고 읽지 않습니다.

## 10. 수정(리뷰 반영, 2026-12-15)

- 과대 판정(5절 clippy 범위): 5절의 clippy는 기본 feature 실행이라 병합 게이트 `app-inspection` 단계(`docs/utils/2026-11-03-native-merge-gate.sh` 54행, `--features inspection`)가 보는 파일은 거치지 않았습니다. 5절에 범위를 적고, 같은 인자의 inspection clippy를 이 lane 최종 코드에서 실행했습니다: `cargo clippy --quiet --manifest-path <앱 Cargo.toml> --all-targets --no-deps --features inspection --locked --offline --target-dir <lane target> -- -D warnings` 종료 0, 출력에 `taide-native-app/src` 진단과 `error` 줄 0건(남은 경고는 vendor crate). 기록은 sweep QA 11.4절에도 있습니다.
- 비차단(fixture 중복): 이 묶음이 만든 `application-colors-tests.rs`의 `read_only_css_fixture`는 sweep 묶음의 같은 함수와 함께 `application-inlay-hints-tests.rs`의 `fixture_with_lossy_css`로 모았습니다. 색 선택기 읽기 전용 검사의 fixture 내용·단언은 그대로이고, 반복 10회 `summary: 10 ok, 0 failed`입니다(sweep QA 11.3절).
