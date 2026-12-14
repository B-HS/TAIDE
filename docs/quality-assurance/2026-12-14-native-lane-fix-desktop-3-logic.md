# fix-desktop-3 1/3 (logic): AI 인라인 편집 fence panic, 모두 바꾸기 toast, HTML 표 병합 탐색, 파서 검사 경로

> 작성일: 2026-12-14 · lane `fix-desktop-3`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3`, 브랜치 `lane/fix-desktop-3`) · 묶음키 `logic`
> 근거: `docs/quality-assurance/2026-12-13-native-lane-rw-fix-editor-ai.md`(editor-lsp-ai-9, 83행), `docs/quality-assurance/2026-12-13-native-lane-rw-fix-explorer-search.md` 5절 9번, `docs/utils/2026-12-13-native-fix-lanes/findings/rw-fix-preview-entry-preview.md` preview-4·preview-7, 사용자 결정 `docs/acknowledge/2026-12-13-native-review-session-instructions.md`("확인된 결함 모두 수정"), 원격 삭제 결정 `docs/acknowledge/2026-12-14-native-remote-removal.md`(데스크톱 부분만 다룸)

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| d3-code-fence | fixed | `native/taide-native-app/src/editor-ai-edit.rs`(`strip_code_fence`) | `editor_ai_edit::tests::ai_edit의_fence_제거는_백틱만_여는_fence만_언어표기만_있는_응답도_원본_결과를_낸다`, `application::ai_edit_tests::실제_ai_edit의_백틱만_있는_응답은_panic없이_빈응답_toast를_띄우고_세션을_닫는다` |
| d3-replace-toast | refuted | 없음(정정 문장만 `2026-12-13-native-lane-rw-fix-explorer-search.md` 5절 9번). 리뷰 반영으로 검사 1개 추가(`application-search-panel-tests.rs`) | 기존 `실제_app_바꾸기를_시작하지_않은_새_패널은_늦게_온_바꾸기_응답을_무시한다`(성공 응답), 리뷰 반영 `application::search_panel_tests::실제_app_검색_보기를_떠난_뒤_온_바꾸기_실패_응답은_원본처럼_오류_toast를_띄우지_않는다`(실패 응답, 9.1) |
| d3-html-merge | fixed | `native/taide-native-ui/src/preview_spreadsheet_html.rs`(`Merges`, `scan`), 새 `native/taide-native-ui/src/preview-spreadsheet-html-tests.rs` | `preview_spreadsheet_html::tests::html_병합_색인은_rowspan_사슬이_수천행_이어져도_행마다_두번_이하로_건너뛴다`, `…html_병합_색인은_기존_전체_재탐색과_같은_열에_놓고_같은_수의_병합을_센다`, `…html_rowspan_사슬이_수천행_이어진_표는_행마다_한칸씩_밀린_열에_놓이고_끝까지_디코드된다` |
| d3-parser-tests | refuted | 없음 | 앱 통합 `preview-spreadsheet{,-biff,-csv,-xls,-xlml,-html,-host}`·`preview-presentation{,-host}` 25건 고치기 전후 실행 |

버그 문서: `docs/bug/2026-12-14-native-ai-edit-code-fence-panic.md`, `docs/bug/2026-12-14-native-spreadsheet-html-merge-scan.md`.

## 2. 원본 근거

### 2.1 d3-code-fence

- `src/shared/lib/inline-edit-fence.ts` 15-27: `trimmed.indexOf('```')`, `lastIndexOf`, `closeStart <= openStart`면 trimmed 그대로, 여는 줄 끝이 닫는 fence 앞에 없으면 `contentStart = openStart + 3`, `trimmed.slice(contentStart, closeStart)`. JS `slice`는 시작이 끝보다 크면 `""`입니다.
- `src/features/editor/ai-inline-edit.ts` 258-266: 결과가 비면 `toast.error(t('ai.inlineEditEmptyResponse'))`와 `endSession()`.
- 기대값은 원본을 bun으로 직접 실행해 얻었습니다: `bun docs/utils/2026-12-14-inline-edit-fence-oracle.mjs`(저장소 루트 기준, 스크립트는 `../../src/shared/lib/inline-edit-fence.ts`를 상대 경로로 import, 9.4) →
  `[["````",""],["`````",""],["``````",""],["```","```"],["```ts","```ts"],["```ts\n","```ts"],["  ```ts  ","```ts"],["```\n```",""],["```ts\nconst a = 1\n```","const a = 1"],["```ts```","ts"],["``` ```"," "]]`.
  즉 백틱만 있는 응답은 빈 결과(빈 응답 toast), 여는 fence만 있거나 언어 표기만 있는 응답은 그 글자 그대로 미리보기, 정상 응답은 본문입니다. 데스크톱은 역전 범위에서만 panic 했고 나머지는 이미 같았습니다.

### 2.2 d3-replace-toast (원본도 toast를 띄우지 않음)

- toast는 `replaceAll(variables, { onSuccess, onError })`처럼 `mutate` 호출에 넘긴 콜백 안에 있습니다(`src/widgets/search-panel/search-panel-container.tsx` 128-160, `useReplaceSearch = () => useMutation({ mutationFn: replaceSearch })`는 `src/entities/search/search.query.ts` 11, 전역 `MutationCache` 처리기는 `src/app/query-client.ts`에 없음).
- 검색 패널은 `{view === 'search' && <SearchPanelContainer … />}`로만 마운트됩니다(`src/widgets/explorer/explorer-panel.tsx` 246-258). 다른 view로 바꾸면 컴포넌트가 해제됩니다.
- TanStack Query 5.101.4(메인 저장소 `node_modules/@tanstack/query-core/package.json`): `useMutation`은 `useSyncExternalStore`로 observer를 구독하고(`@tanstack/react-query/src/useMutation.ts` 42-45) 해제 때 구독을 끊습니다(`query-core/src/subscribable.ts` 13-16). `MutationObserver.onUnsubscribe`는 구독자가 없으면 mutation에서 자신을 떼고(`query-core/src/mutationObserver.ts` 96-100), `#notify`는 `this.#mutateOptions && this.hasListeners()`일 때만 `onSuccess`·`onError`를 부릅니다(같은 파일 164). 따라서 응답이 오기 전에 view를 바꾸면 원본은 성공 요약 toast·OS 알림·건너뛴 파일 경고·오류 toast를 모두 띄우지 않고, 파일만 바뀝니다.
- 데스크톱: 사이드바 view가 Search가 아니면 프레임마다 `sidebar.search.take()`로 패널을 버리고(`native/taide-native-app/src/domains/explorer_search.rs` 1755-1758), `apply_search_replaced`(같은 파일 817-833)는 `is_replacing()`인 패널이 없으면 아무 피드백 없이 돌아갑니다. 실패 응답도 같습니다: 오류 toast(`self.report(&error)`, 838행 → `application.rs` 802-804 `toasts.ipc_error`)는 패널 확인(826-833) 뒤의 `Err` 갈래에만 있어, 패널이 없으면 성공 요약·OS 알림·건너뜀 경고·오류 toast 모두 없습니다. 원본도 `onError`가 `mutate` 콜백이고 `replaceSearch`(`src/entities/search/search.ipc.ts` 32-33 → `unwrapResult`, `src/shared/api/unwrap-result.ts`)와 `src/app/query-client.ts`에 전역 오류 toast가 없어 실패를 조용히 버립니다. 성공·실패 모두 원본과 같으므로 메인 채택 결정대로 고치지 않았습니다(실패 쪽 근거 보강은 9.1).
- 앞 lane QA의 "원본은 컴포넌트가 사라져도 비동기 뒤쪽에서 toast를 띄웁니다" 문장에 정정을 붙였습니다(`2026-12-13-native-lane-rw-fix-explorer-search.md` 5절 9번).

### 2.3 d3-html-merge

- 앱에서 옮긴 코드이고 원본 SheetJS의 병합 재탐색과 같은 알고리즘이라 결과는 원본과 같았습니다(finding preview-7 근거). 이번 수정은 결과를 바꾸지 않고 탐색 비용만 줄입니다. 결과 동등성은 기존 루프를 그대로 옮긴 기준 구현(`reference_land`)과의 무작위 대조와, 원본 SheetJS로 만든 기존 fixture(`native/taide-native-app/tests/fixtures/spreadsheet-html-reference.json`, `html은_원본_sheetjs의_복수표_타입_텍스트_병합_빈범위와_503행을_보존한다`)로 확인했습니다.
- 데스크톱 디코드 스레드: `preview_spreadsheet::read`(`native/taide-native-app/src/preview_spreadsheet.rs` 8-28) → `preview::read_approved`(`native/taide-native-app/src/preview.rs` 145-190) → `services.tasks.run_blocking_result`(`crates/taide-runtime/src/task_supervisor.rs` 132-146, tokio blocking pool). UI 스레드에서 돌지 않습니다. 다만 `read_approved`가 디코드 동안 `services.state.begin_owned_mutation()`(`crates/taide-runtime/src/state.rs` 144-146, 앱 전체 `mutation_guard`)을 쥐므로, 고치기 전에는 악성 표 하나가 그 guard를 기다리는 다른 상태 변경을 오래 막을 수 있었습니다.

### 2.4 d3-parser-tests

- 앱 `src/preview_spreadsheet_biff.rs`·`_csv.rs`·`_html.rs`·`_xlml.rs`·`_xls.rs`는 각각 한 줄 `pub use taide_native_ui::preview_spreadsheet_<형식>::*;`이고, `src/preview_spreadsheet.rs` 1-4행과 `src/preview_presentation.rs` 1-3행도 UI crate의 모델·`decode`를 `pub use`로 재수출한 뒤 `read`(승인 경로 읽기)만 정의합니다. 사본이 아닙니다. 앱 `src/lib.rs` 236-246의 `pub mod preview_spreadsheet*`·`preview_presentation`은 이 재수출 모듈이고(`_cache`·`_surface`는 앱 고유 표면), 지울 죽은 사본이 없습니다.
- 통합 검사 9개 파일은 `taide_native_app::preview_spreadsheet*`·`preview_presentation` 경로로 import 하므로(`tests/preview-spreadsheet-html.rs` 4·31행 등) 실제로 UI crate의 파서를 실행합니다. 이번 묶음에서 UI 파서를 고친 뒤에도 같은 25건이 통과했습니다(4절).
- finding preview-4가 지적한 공백(파서 이동 뒤 통합 검사 실행 기록 없음)은 4절의 실행 기록으로 메웁니다. 원격 행 `remote-preview-3`의 "앱 미리보기 필터 50" 문장은 원격 삭제 결정과 rw-removal lane의 기능표 정리 범위라 건드리지 않았습니다.

## 3. 구현

- d3-code-fence: `strip_code_fence`가 `trimmed.get(start..close)`로 자르고, 없으면(시작 > 끝) 빈 문자열을 돌려줍니다. 빈 결과는 기존 `Poll::Empty` → `EditNotice::Empty` → `ai.inlineEditEmptyResponse` 오류 toast, 세션 닫기로 이어집니다(`editor-completion-provider.rs` 395-403, `domains/editor.rs` 6228-6231).
- d3-html-merge: `scan`의 `Vec<Merge>` + 셀마다 전체 재탐색 루프를 `Merges`로 바꿨습니다.
  - `starts: HashMap<u32, Merge>`(시작 열 → 끝 행·끝 열·지름길), `expiries: BinaryHeap<Reverse<(끝 행, 시작 열)>>`(행 시작에서 `끝 행 < 행`인 병합 제거, 기존 `retain`과 같은 시점), `path`(마지막 착지에서 지난 간선, 경로 압축에 재사용).
  - `land(column, row)`: 시작 열 색인을 따라 "끝 열 + 1"로 건너뛰고, 지름길이 `shortcut_last_row >= row`이면 지름길을 씁니다. 착지한 뒤 지난 각 시작 열의 지름길을 착지 열과 경로 최소 끝 행으로 고칩니다.
  - 같은 행에서 만든 병합을 바로 색인에 넣어도 결과가 같은 이유, 진행 중 병합의 시작 열이 겹치지 않는 이유는 `docs/bug/2026-12-14-native-spreadsheet-html-merge-scan.md` 해결 절에 적었습니다.
  - `MAX_MERGES`는 `size_of::<Merge>()`(16바이트, 기존과 같음)에서 계산하므로 상한 값이 같고, 비교 대상 수도 "행 시작에서 만료를 뺀 병합 + 그 행에서 만든 병합"으로 기존 `merges.len()`과 같습니다(무작위 대조 검사가 매 단계 개수를 비교).
  - 비용: 사슬 입력에서 착지마다 2홉 이하. 지름길이 짧게 사는 병합 때문에 자주 무효가 되는 입력에서도 한 행의 착지들은 열이 단조 증가하므로 한 행에서 지나는 간선은 열 상한(`MAX_EXCEL_COLUMNS` 16,384) + 셀 수 이하입니다. 기존은 행 k에서 약 k²/2번 비교였습니다.

## 4. 실패 검사 → 통과 기록

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`.

| 단계 | 명령 | 결과 |
| --- | --- | --- |
| 고치기 전 UI 전체 | `cargo test --quiet --no-fail-fast --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1037 통과, 0 실패(lib 501) |
| 고치기 전 앱 `ai_edit`(새 검사 2건 추가 뒤, 제품 코드 수정 전) | `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- ai_edit --test-threads=2` | 22 통과, 2 실패. 두 검사 모두 `panicked at src/editor-ai-edit.rs:517:26: byte range starts at 3 but ends at 1` |
| 고친 뒤 앱 `ai_edit` | 같은 명령 | 24 통과, 0 실패 |
| 고치기 전 앱 통합 파서 검사 | `cargo test --manifest-path native/taide-native-app/Cargo.toml --test preview-spreadsheet --test preview-spreadsheet-biff --test preview-spreadsheet-csv --test preview-spreadsheet-xls --test preview-spreadsheet-xlml --test preview-spreadsheet-html --test preview-spreadsheet-host --test preview-presentation --test preview-presentation-host -- --list` | 요약 줄: presentation `1 test`, presentation-host `2 tests`, spreadsheet `2 tests`, biff `5 tests`, csv `2 tests`, host `5 tests`, html `3 tests`, xlml `4 tests`, xls `1 test`(합 25) |
| 고치기 전 실행 | 같은 9개 `--quiet --no-fail-fast … -- --test-threads=2` | 25 통과(1·2·2·5·2·5·3·4·1) |
| HTML 병합 1단계(색인만, 경로 압축 전) | `cargo test --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --lib -- preview_spreadsheet_html` | 2 통과, 1 실패: `html_병합_색인은_rowspan_사슬이_수천행_…` `row 3 took 3 hops`(색인만으로는 행 k에서 k홉), 실행 2.36초(참고값이며 단언하지 않음) |
| HTML 병합 2단계(경로 압축) | 같은 명령 | 3 통과(0.17초) |
| 고친 뒤 UI 전체 | 고치기 전과 같은 명령 | 1040 통과, 0 실패(lib 504 = 501 + 새 3) |
| 고친 뒤 앱 통합 파서 검사 | 같은 `--list` | 요약 줄 고치기 전과 같음(합 25) |
| 고친 뒤 실행 | 같은 실행 명령 | 25 통과(1·2·2·5·2·5·3·4·1) |
| UI clippy | `cargo clippy --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets --no-deps -- -D warnings` | 통과(경고는 vendored `egui-input` `f32::EPSILON` deprecated 1건으로 이 crate 밖) |
| UI check | `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --all-targets` | 통과(같은 vendored 경고) |
| UI fmt | `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 처음 새 검사 파일 2곳 줄바꿈 차이 → `cargo fmt`로 그 파일만 바뀐 것을 `git status`로 확인 → 통과 |
| 앱 fmt | `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |
| 앱 clippy | `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps -- -D warnings` | 통과(종료 0, 앱 crate 경고·오류 없음) |
| 앱 check | `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과(종료 0) |
| 두 수정 뒤 앱 lib 필터 | `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- ai_edit preview --test-threads=2` | 72 통과, 0 실패(시간 초과·흔들림 없음) |

1단계는 실패를 보이려고 구현을 끈 편집이 아니라 색인을 먼저 넣고 경로 압축을 뒤에 더한 순서입니다. 기존 전체 재탐색 코드로는 4,000행 사슬 검사가 행마다 수백만 번 비교해 끝나지 않으므로, 기존 알고리즘의 비용은 실행 대신 기준 구현(`reference_land`)의 구조(행 k에서 사슬 k홉, 홉마다 목록 처음부터 재탐색)로 적습니다.

새로 쓴 사용자 문구가 없어 `string_audit`는 실행하지 않았습니다. 원격 삭제 결정에 따라 remote-web wasm check는 이 lane에 적용하지 않습니다(지시).

## 5. 실행하지 않은 검사

- 필터 없는 앱 전체 테스트: 지시대로 메인이 병합 게이트에서 실행합니다.
- UI `tests/snippet-parser.rs`·`snippet-session.rs`의 원본 대조 검사(`snippet_`, `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`): worktree에 `node_modules`가 없어 `Cannot find module '../../../../node_modules/monaco-editor/…'`로 실패하므로 고치기 전후 모두 `--skip` 했습니다. 이 묶음 변경과 무관하고 게이트 gate-1213d 기준 1071에는 이 검사들이 포함됩니다. 처음 실행에서 `--skip snippet_`만 주었을 때 `설치된_monaco…` 1건이 실패해 뒤 바이너리가 돌지 않았으므로, `--no-fail-fast`와 두 번째 `--skip`을 더해 다시 실행한 수를 기준으로 적었습니다.
- remote-web wasm check: 원격 삭제 결정으로 이 lane에 적용하지 않습니다.

## 6. 원본과 다르게 둔 점

- 없음. d3-code-fence는 원본 결과(빈 응답 toast)와 같아졌고, d3-html-merge는 결과를 바꾸지 않았습니다. d3-replace-toast는 원본과 같아 고치지 않았습니다.

## 7. 사용자 실기 항목(메인이 병합 뒤 확인)

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 격리 data dir로 앱을 띄우고, `<table>` 뒤에 `<tr><td rowspan=100000>x</td>`를 4,000번 반복한 `chain.csv`를 프로젝트에 두고 탐색기에서 미리보기로 연다 | 몇 초 안에 시트 미리보기가 뜨거나 표 크기 상한 오류 화면이 뜨고, 그동안 다른 탭 저장·탐색기 조작이 멈추지 않는다 | 2.3절, `docs/bug/2026-12-14-native-spreadsheet-html-merge-scan.md` |
| 검색 패널에서 많은 파일에 대해 "모두 바꾸기"를 확정하고 응답 전에 탐색기(Files) view로 바꾼다 | 파일은 바뀌고 성공 요약 toast·건너뜀 경고는 뜨지 않는다(원본과 같음) | 2.2절 |
| 모델이 백틱만 돌려주는 상황은 실제 모델로 재현하기 어렵습니다. 자동 검사(실제 App 경로)로 대신했다고 적지 않고, 실기에서 만나면 빈 응답 toast와 세션 닫힘을 확인합니다 | 앱이 멈추지 않고 `ai.inlineEditEmptyResponse` toast | 2.1절 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| HTML 병합 지름길이 자주 무효가 되는 적대적 입력의 비용 상한 | 긴 rowspan 사슬 중간에 rowspan 2 병합을 행마다 다시 만드는 표 | 구조상 한 행에서 지나는 간선은 열 상한 16,384 + 셀 수 이하(3절)라 기존 세제곱보다 훨씬 작고, 사슬 모양은 검사로 고정함 | 행마다 최대 약 16,385홉의 선형 비용(행 수 × 열 상한)은 남음 | 대용량 미리보기 성능 게이트에서 측정할 때 |
| HTML 병합 색인의 메모리 상한(리뷰 반영, 9.3) | 동시에 살아 있는 병합이 `MAX_MERGES`(64MiB / (16 × 2) = 2,097,152)에 가까운 표(약 2M개 병합 셀) | `MAX_MERGES`는 `size_of::<Merge>()` 16바이트로 계산하는데 이제 `Merges::starts.len()`을 묶습니다. 병합 하나의 실제 비용은 `HashMap<u32, Merge>` 항목(20바이트 + 제어 1바이트, 부하율 7/8과 2의 거듭제곱 버킷이라 2,097,152개에서 버킷 4,194,304개 × 21 ≈ 88MB)과 `BinaryHeap<Reverse<(u32, u32)>>` 항목(8바이트, `starts`와 1:1이라 2^21개 × 8 ≈ 17MB)이라 상한 근처에서 약 105MB로, 의도한 32MiB의 약 3배입니다. 충돌·무한 루프는 아니고 디코드 스레드(blocking pool)의 일시 메모리입니다. 상한 값을 바꾸면 거절되는 표의 범위가 바뀌어 이번 수정(결과 불변) 범위 밖이라 두었습니다. 검사 없음 | 악성 표 하나가 미리보기 디코드 동안 약 100MB를 더 잡을 수 있음 | 대용량 미리보기 메모리 게이트에서 상한을 실제 항목 비용으로 다시 계산할 때 |
| 백틱만 있는 응답의 실제 모델 실기 | 실제 AI 공급자가 fence만 돌려주는 경우 | 실제 공급자·네트워크 금지 | 없음(같은 poll 경로를 실제 App 검사가 지남) | 배치 31 실기 |
| 앱 lib `preview` 필터 전후 비교 | `cargo test --lib -- preview` | 고친 뒤 `ai_edit preview` 72 통과는 확인했지만, `preview` 필터만의 고치기 전 수는 기록하지 않았음(고치기 전 기준은 통합 검사 25건과 UI 전체 1037) | 낮음 | 메인 병합 게이트의 앱 전체 실행 |
| 모두 바꾸기 도중 view 전환의 실제 App 검사 | 바꾸기 확정 → 응답 전 Files view → 응답 도착 → toast 없음 | 원본과 같아 고치지 않았고(refuted), 실제 바꾸기 작업의 응답을 view 전환 뒤로 늦추려면 `AppState` mutation guard를 검사에서 잡아야 해 흔들림 위험이 있음. 리뷰 반영(9.1)으로 "Search view를 연 뒤 Files view로 바꿔 패널이 해제된 상태에 실패 응답 도착 → toast 없음"은 실제 App 검사가 지나고, 새 패널의 늦은 성공 응답은 기존 검사가 지남. 남은 것은 "확정해서 `is_replacing()`이 참이던 패널"이 해제되는 순서 자체 | 패널을 버리는 경로(`sidebar.search.take()`)가 바뀌어 해제된 패널이 응답을 받게 되면 바로 잡히지 않음 | 검색 패널 동작을 다시 고칠 때 |

## 9. 수정 (fix-desktop-3 lane 리뷰 반영, 2026-12-14)

리뷰의 차단 항목은 없었습니다. 이 문서에 해당하는 과대 판정 1건과 비차단 3건을 아래처럼 처리했습니다.

### 9.1 d3-replace-toast 실패 응답 (과대 판정, 비차단): 리뷰 반박과 근거 보강

- 지적: "view 전환 뒤에도 데스크톱은 공통 거부 표로 오류 toast를 띄우는데 원본은 띄우지 않으므로, '데스크톱 동작이 원본과 같다'는 실패 쪽에서 참이 아니다. 의도한 차이로 적어라."
- 확인 결과 데스크톱은 오류 toast를 띄우지 않습니다. "공통 거부 표"는 원격 브라우저 클라이언트(`native/taide-remote-web`, 2026-12-14 결정으로 삭제 중)의 것이고, 앞 lane QA 5절 9번의 "서버 거부는 공통 거부 표가 올리므로 이 경우에도 오류 toast는 뜹니다" 문장도 원격 클라이언트에 대한 것입니다. 데스크톱 `apply_search_replaced`(`domains/explorer_search.rs` 817-841)는 `is_replacing()`인 패널이 없으면 826-833에서 돌아가고, 오류 toast(`self.report(&error)`)는 그 뒤 `Err` 갈래(836-839)에만 있습니다. `taide_runtime::search_actions::search_replace`(`crates/taide-runtime/src/search_actions.rs` 105-)도 결과를 돌려줄 뿐 다른 경로로 알리지 않습니다. 원본도 실패를 조용히 버리므로(2.2) 성공·실패 모두 원본과 같고, 의도한 차이로 적을 것이 없습니다.
- 근거 보강 검사: `application::search_panel_tests::실제_app_검색_보기를_떠난_뒤_온_바꾸기_실패_응답은_원본처럼_오류_toast를_띄우지_않는다`(`native/taide-native-app/src/application-search-panel-tests.rs`). 실제 App(`NativeApplication::new`)에서 Search view 탭을 눌러 패널이 생긴 것을 확인하고, Files view 탭을 눌러 패널이 해제된 것(`panel_generation` = None)을 확인한 뒤, 데스크톱이 바꾸기 작업을 띄우지 못했을 때 실제로 만드는 응답 형태(`Reply::SearchReplaced { result: Err(crate::host::stopped()) }`, `explorer_search.rs` 512-517과 같음)를 `apply_explorer_search_reply`로 넣고 10프레임을 돌려 toast 수가 그대로인지 단언합니다. 이 검사 파일은 fix-desktop-flaky lane 담당 목록 밖입니다.
- 실패 → 통과 기록: refuted 항목이라 고친 제품 코드가 없고 처음 실행부터 통과입니다(공통 배경 5번 "아니면 그 검사를 남기고 refuted"). 데스크톱이 패널 확인 전에 `report`를 부르도록 바뀌면 toast가 1개 늘어 실패합니다.
- 정정 문장: `2026-12-13-native-lane-rw-fix-explorer-search.md` 5절 9번 정정에 실패 응답 근거를 더했습니다.

### 9.2 사용자 실기 항목 추가

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 검색 패널에서 "모두 바꾸기"를 확정하고 응답 전에 Files view로 바꿨는데 그 바꾸기 작업이 오류로 끝나는 경우(일부러 만들기 어려우므로 실기에서 만났을 때 확인) | 오류 toast도 뜨지 않음(원본과 같음) | 9.1 |

### 9.3 HTML 병합 색인의 메모리 상한 (비차단)

- 8절 테스트 부채에 행을 더했습니다(상한 근처 약 105MB, 의도 32MiB의 약 3배, 검사 없음). 상한 값을 바꾸면 거절되는 표의 범위가 바뀌어 이번 묶음(결과 불변)의 범위를 넘으므로 코드는 바꾸지 않았습니다.
- 정정(2026-12-14, fix-desktop-5 visual d5-merge-cap): 위 문장과 8절 해당 행의 "동시에 살아 있는 병합이 `MAX_MERGES`에 가까운 표"는 만들 수 없습니다. `Merges::starts`의 키는 병합의 시작 열이고, 새 병합은 `land`가 돌려준(= 진행 중 병합의 시작 열이 아닌) 열에만 들어가므로 진행 중 병합은 열마다 하나, 동시에 최대 `MAX_EXCEL_COLUMNS` 16,384개입니다(`expiries`도 `starts`와 1:1, `path`는 한 번의 착지에서 지난 시작 열 수 이하). 그 최대 상태(한 행에 `rowspan=2` 칸 16,384개)에서 색인 용량 기준 상한은 950,272바이트로 의도한 예산 33,554,432(= `MAX_MERGES` × 16) 안입니다. 다음 행의 칸은 병합 예산이 아니라 열 범위 오류로 거절됩니다. 검사 `preview_spreadsheet_html::tests::html_병합_색인은_시작_열마다_진행중_병합을_하나만_두어_가장_많이_쌓인_표에서도_의도한_예산을_넘지_않는다`. 8절 행의 남은 위험(약 100MB)은 없습니다. QA `2026-12-14-native-lane-fix-desktop-5-visual.md`.

### 9.4 원본 대조 스크립트 경로 (비차단)

- `docs/utils/2026-12-14-inline-edit-fence-oracle.mjs`가 worktree 절대 경로로 원본을 import 하던 것을 `../../src/shared/lib/inline-edit-fence.ts` 상대 경로로 바꿨습니다. worktree를 지운 뒤에도 메인 저장소에서 그대로 돕니다.
- 실행: `bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-3/docs/utils/2026-12-14-inline-edit-fence-oracle.mjs` → 2.1의 출력과 글자 하나까지 같음.

### 9.5 실행 기록

| 명령(공통 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-3`) | 결과 |
| --- | --- |
| 앱 `cargo test --quiet … --lib -- 바꾸기 --test-threads=2` | 9 passed, 0 failed, 1427 filtered out(새 검사 포함) |
| 앱 `cargo test --quiet … --lib -- search_panel_tests --test-threads=2` | 15 passed, 0 failed |
| 앱 `cargo clippy --quiet … --all-targets --no-deps -- -D warnings` | 종료 0(벤더 eframe·egui·wry 기존 경고만) |
| 앱 `cargo fmt -- --check` | 종료 0 |
