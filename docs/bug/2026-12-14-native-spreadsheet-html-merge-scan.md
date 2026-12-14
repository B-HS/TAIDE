# 시트 미리보기 HTML 표: 병합 탐색이 행 수의 세제곱 시간

> 작성일: 2026-12-14 · lane `fix-desktop-3` logic 묶음(d3-html-merge, 검토 finding preview-7) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-logic.md`

## 대상 파일

- `native/taide-native-ui/src/preview_spreadsheet_html.rs` `scan`, `Merges`
- 검사 `native/taide-native-ui/src/preview-spreadsheet-html-tests.rs`

## 증상

`<table>`과 `<tr><td rowspan=100000>x</td>`를 수천 행 반복한 `.csv`/`.xls`(내용이 `<`로 시작해 `preview_spreadsheet.rs` → `xlml.rs` `is_html` → `html::decode`로 감)를 미리보기로 열면 디코드가 끝나지 않습니다. 행 k의 첫 칸은 이전 행들의 병합 k개를 사슬로 건너뛰어야 하는데, 한 번 건너뛸 때마다 병합 목록 전체를 처음부터 다시 훑어 행당 O(k²), 표 전체 O(n³)이었고 `decode_in_timezone`이 `scan`을 두 번 부릅니다.

데스크톱에서는 이 디코드가 UI 스레드가 아니라 `preview::read_approved`(`native/taide-native-app/src/preview.rs` 145-190)의 `tasks.run_blocking_result`(tokio blocking pool)에서 돕니다. 그래서 창이 멈추지는 않지만, 같은 함수가 디코드 동안 `AppState::begin_owned_mutation()`(`crates/taide-runtime/src/state.rs` 144-146, 앱 전체 `mutation_guard`)을 쥐고 있어 그 guard를 기다리는 다른 상태 변경이 디코드가 끝날 때까지 밀립니다.

## 원인

`scan`의 `while changed { for merge in &merges { if merge.first_column == column && merge.first_row < row && row <= merge.last_row { column = merge.last_column + 1; changed = true; break; } } }`. 원본 SheetJS의 병합 재탐색(midx = -1)과 같은 알고리즘이라 결과는 원본과 같았습니다.

## 해결

`Merges`가 진행 중인 병합을 시작 열로 찾는 색인(`HashMap<u32, Merge>`)과 끝 행 순 만료 heap으로 들고, 사슬을 따라간 경로를 압축합니다.

- 한 행에서 이전 행들의 진행 중 병합은 시작 열이 서로 다릅니다(어떤 열에 진행 중 병합이 시작하면 그 열에는 새 셀이 놓이지 않음). 그래서 "시작 열 → 끝 열 + 1" 간선이 숲을 이루고, 셀이 놓일 열은 그 숲의 뿌리입니다. 같은 행에서 만든 병합은 그 행의 이후 셀보다 왼쪽에서 시작하고 간선은 항상 오른쪽으로만 가므로, 만들자마자 색인에 넣어도 그 행의 탐색에 닿지 않습니다(기존 `first_row < row` 조건과 같은 결과).
- 경로 압축: 착지한 뒤 지나온 각 시작 열에 "뿌리 열"과 "그 경로에 있는 병합의 가장 이른 끝 행"을 적습니다. 지름길은 그 끝 행까지 유효하고, 지난 지름길은 원래 간선으로 한 칸 간 뒤 다음 지름길을 씁니다.
- 병합 수 상한(`MAX_MERGES`)은 기존처럼 "행 시작에서 만료를 뺀 병합 + 그 행에서 만든 병합" 수로 셉니다(`Merge`는 기존과 같은 16바이트라 상한 값도 같음).

## 검사

- `html_병합_색인은_rowspan_사슬이_수천행_이어져도_행마다_두번_이하로_건너뛴다`: 4,000행 사슬에서 착지마다 지난 간선 수(`Merges::path`)가 2 이하. 압축 없이 색인만 둔 단계에서 먼저 실행해 `row 3 took 3 hops`로 실패하는 것을 확인했습니다(색인만으로는 행 k에서 k번, 기존 전체 재탐색은 행 k에서 약 k²/2번 비교).
- `html_병합_색인은_기존_전체_재탐색과_같은_열에_놓고_같은_수의_병합을_센다`: 기존 루프를 그대로 옮긴 기준 구현과 무작위 400표(24행, 행마다 0~6칸, colspan 1~3, rowspan 1~5)에서 모든 착지 열과 병합 수가 같음.
- `html_rowspan_사슬이_수천행_이어진_표는_행마다_한칸씩_밀린_열에_놓이고_끝까지_디코드된다`: 실제 `scan`과 `decode_in_timezone` 경로.
- 앱 `tests/preview-spreadsheet-html.rs` 3건(원본 SheetJS 기준 fixture 포함)과 `preview-spreadsheet-xlml.rs` 4건이 고치기 전후 모두 통과.
