# rw-preview I3 시트·발표 미리보기 (I3A 스프레드시트, I3B 발표)

작성일 2026-12-04 · lane rw-preview(브랜치 `lane/rw-preview`) · 대상 ID `remote-web-I3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 I3 행·7.2절 I3 lock · 스프레드시트 구현 커밋 `f420be93` · 발표 변경은 메인이 커밋할 때 확정됩니다.

## 1. 범위

- I3A(스프레드시트): 앱의 순수 파서·모델을 `native/taide-native-ui/src/preview_spreadsheet*.rs`로 옮기고, remote-web이 `file_read_raw` 바이트를 UI 파서로 디코드해 첫 시트를 egui 그리드로 그립니다.
- I3B(발표): 앱의 순수 PPTX 파서·모델을 `native/taide-native-ui/src/preview_presentation.rs`로 옮기고, remote-web이 발표 파일을 디코드해 슬라이드 제목·텍스트와 이미지 자리(placeholder)를 최소 표시합니다.
- HWP(`preview_hwp*.rs`)는 이번 범위가 아니며 다음 실행으로 남깁니다. 셀 편집·시트 전환·슬라이드 애니메이션/편집·이미지 실제 렌더도 후속입니다.

## 2. 원본·결정 근거

- 스프레드시트 원본: `src/shared/lib/preview-kind.ts`가 xlsx·xls·csv를 `spreadsheet`로 분류하고, `src/widgets/preview-pane/preview-pane.tsx`가 `needsBuffer`로 `file_read_raw` 바이트를 `SpreadsheetPreview`에 넘깁니다. 원본은 시트 전환·스크롤·셀 표시 UI를 가집니다.
- 발표 원본: `preview-kind.ts`가 pptx를 `presentation`으로 분류하고 `PresentationPreview`가 슬라이드를 그립니다. native 앱은 `preview_presentation.rs`의 PPTX outline 파서와 `preview_presentation_surface.rs`의 표면을 이미 가집니다.
- 사양 7.2절 I3: UI crate에 미리보기 파서 의존(`calamine`·`zip`·`rhwp` 등)이 들어가면 UI·앱·remote-web·browser-probe lock이 바뀔 수 있고, `--locked` 없이 `--offline`으로 갱신한 뒤 diff 범위를 확인하고 `--locked`로 재검사합니다. 이번에는 `rhwp`/HWP를 넣지 않았습니다.
- remote-web의 `remote-domains/preview.rs`는 I1·I2·I4에서 만든 `PreviewKind`·`Entry`·overlay 흐름을 재사용합니다.

## 3. 구현

### 3.1 UI crate로 이동

- `native/taide-native-ui/src/preview.rs`를 새로 두고 `Failure { Read, Decode }`와 `invalid`를 옮겼습니다. 앱 `src/preview.rs`는 `pub use taide_native_ui::preview::{Failure, invalid};`로 재수출합니다.
- `native/taide-native-ui/src/preview_spreadsheet.rs`(모델·decode·XLSX)와 `preview_spreadsheet_csv.rs`·`_biff.rs`·`_xls.rs`·`_xlml.rs`·`_html.rs`를 UI로 옮겼습니다. 앱의 같은 이름 모듈은 `pub use taide_native_ui::preview_spreadsheet_*::*;` 재수출로 바꿨고, `AppServices`가 필요한 `read`와 `preview_spreadsheet_cache.rs`·`preview_spreadsheet_surface.rs`는 앱에 남겼습니다.
- `native/taide-native-ui/src/preview_presentation.rs`(Request·Slide·Outline·decode)를 옮겼습니다. 앱 `preview_presentation.rs`는 `read`만 남기고 UI 항목을 재수출하며, `preview_presentation_cache.rs`·`preview_presentation_surface.rs`는 앱에 남겼습니다.
- 앱의 `preview_hwp_preflight.rs`가 쓰는 `preview_spreadsheet_xls::preflight`는 UI에서 `pub`으로 노출하고 앱 재수출로 같은 경로를 유지합니다.
- 공개 타입·상수(`Workbook`, `Cell`, `Sheet`, `Outline`, `Slide`, `Request`, `MAX_*`)는 UI의 것을 앱이 재수출합니다. 데스크톱 미리보기 표면·캐시의 코드 경로는 바뀌지 않았습니다.

### 3.2 의존과 lock

- UI `Cargo.toml`에 앱에 이미 있던 버전 그대로 `calamine =0.36.1`(default-features=false), `zip =2.4.2`(default-features=false, deflate), `quick-xml =0.41.0`, `cfb =0.15.0`, `codepage =0.1.3`, `encoding_rs =0.8.42`, `chrono =0.4.45`, `ryu-js =1.0.3`, `num-bigint =0.4.8`, `num-traits =0.2.19`, `regex =1.13.1`을 추가했습니다. `rhwp`·HWP는 추가하지 않았습니다.
- 7.2절 절차로 UI·앱·remote-web·browser-probe lock을 `--locked` 없이 `--offline`으로 한 번 갱신한 뒤 `--locked`로 재검사했습니다.
- lock diff는 I3 범위의 path/버전 항목 추가입니다. UI lock에 `calamine`·`cfb`·`codepage`·`encoding_rs`·`quick-xml`·`ryu-js`·`num-bigint`·`regex` 계열과 `zip 8.6.0`(calamine의 transitive), remote-web/probe lock에 같은 그래프가 들어왔고, 앱 lock의 `taide-native-ui` 항목에 11줄이 추가됐습니다. 기존 `[[package]]`의 version·checksum 변경은 없습니다. 발표는 기존 `zip`만 쓰므로 추가 lock 변화가 없습니다.

### 3.3 remote-web 스프레드시트

- `PreviewKind::Spreadsheet`와 확장자 xlsx·xls·csv를 추가했습니다. `can_preview`에 포함되고 `begin`이 `file_read_raw`를 요청합니다.
- `State::response`가 `taide_native_ui::preview_spreadsheet::decode(bytes)`를 호출해 `Entry::Sheet(Workbook)`으로 저장합니다. 실패는 `Failure::Decode`로 남깁니다.
- `State::show`의 Spreadsheet 분기는 첫 시트를 `egui::ScrollArea::both`와 `egui::Grid`로 그립니다. 최소 표시 상한은 100행·30열이고, 파일 이름·시트 이름을 보여 줍니다. 시트 전환·셀 편집·정렬·수식 편집은 없습니다.
- host 검사는 CSV 바이트가 `Cell` 그리드로 디코드되는지, xlsx/xls/csv 분류와 raw 요청 경로를 확인합니다.

### 3.4 remote-web 발표

- `PreviewKind::Presentation`과 확장자 pptx·odp를 추가했습니다. `begin`이 `file_read_raw`를 요청하고 `State::response`가 `taide_native_ui::preview_presentation::decode(bytes)`로 `Entry::Presentation(Outline)`을 만듭니다.
- `State::show`의 Presentation 분기는 각 슬라이드를 세로 스크롤 카드로 그립니다. 슬라이드 번호, 이미지 자리(placeholder 사각형), 문단 텍스트를 표시합니다. 이미지 자리에는 실제 이미지를 넣지 않았고, 애니메이션·편집·슬라이드 선택 UI는 없습니다.
- 표시 상한은 200슬라이드입니다. 그 이상은 스크롤에 모두 그리지 않습니다.
- ODP는 발표로 분류하지만 현재 UI 디코더는 PPTX ZIP 구조만 읽습니다. ODP 파일은 디코드 실패로 파일명만 표시됩니다(테스트 부채).
- host 검사는 pptx/odp 분류와 raw 요청·디코드 실패 상태를 확인합니다.

## 4. 검사

이번 작업에서 실행한 결과입니다.

- `cargo test --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-preview/native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview --no-fail-fast` → **18개 test result 합계 75 통과**(I3A 기준 74 + 발표 신규 1), 실패 0.
  - 신규/변경: `발표_미리보기는_raw요청을_디코드한다`, 분류 목록에 pptx·odp 추가.
- `cargo test --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --lib --locked --offline --target-dir ...` → **389 통과**, 실패 0. UI lib 전체.
- `cargo test --manifest-path .../native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir ... -- preview --test-threads=2` → **50 통과**, 실패 0(1450 filtered out). 앱 미리보기 필터.
- `cargo check --quiet --manifest-path .../native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir ...` → exit 0.
- `cargo check --quiet --manifest-path .../native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir ...` → exit 0.
- `cargo fmt --manifest-path .../native/taide-remote-web/Cargo.toml -- --check` → exit 0. UI·앱 Cargo.toml도 rustfmt를 적용해 검사했습니다.
- `Cargo.lock` 4개(UI·앱·remote-web·browser-probe) diff는 I3 의존 추가 범위이고, `--locked` 검사가 모두 통과했습니다.

## 5. 브라우저 실기 항목 (사용자)

1. xlsx·xls·csv를 열어 첫 시트의 셀 텍스트가 그리드로 보이고, 100행·30열까지 스크롤되는지 확인합니다. 원본의 전체 시트·시트 탭·셀 편집과 다른 최소 표시입니다.
2. 큰 시트에서 UI가 멈추지 않는지, `file_read_raw` 바이트와 UI 파서가 wasm에서 동작하는지 확인합니다.
3. pptx를 열어 슬라이드 번호·문단 텍스트·이미지 자리 placeholder가 세로로 보이는지 확인합니다. 실제 이미지·애니메이션·편집은 없습니다.
4. odp를 열어 현재 디코드 실패(파일명만)로 표시되는지 확인합니다. ODP 지원은 후속 결정입니다.
5. 발표 파일이 200슬라이드를 넘을 때 표시 상한이 동작하는지 확인합니다.
6. HWP·hwpx는 이번 범위 밖이라 기존 미지원 경로로 남는지 확인합니다.

## 6. 테스트 부채

- remote-web의 시트·발표 표시는 host egui 하네스가 없어 자동 렌더 검사가 없습니다. 분류·raw 요청·디코드 상태만 host 검사합니다.
- 스프레드시트는 첫 시트만, 100행·30열만 그립니다. 시트 탭·전체 열·셀 편집·수식·정렬·복사는 후속입니다.
- 발표는 PPTX만 파싱합니다. ODP는 분류만 하고 디코드하지 못합니다. 이미지 관계(`ppt/media`)를 읽지 않아 실제 이미지가 아니라 placeholder만 그립니다.
- 발표 표시는 200슬라이드 상한이 있고, 애니메이션·전환·슬라이드 선택·편집이 없습니다.
- HWP·hwpx 파서 이동과 remote 표시는 다음 실행으로 남깁니다.
- 새 의존 그래프가 wasm에서 컴파일되는 것은 확인했지만, 큰 파일의 디코드 시간·메모리·UI 블로킹은 실기 확인이 필요합니다.

## 7. 원본과 다르게 둔 점

- 스프레드시트는 원본의 전체 시트 UI 대신 첫 시트 최소 그리드만 그립니다. 파서·모델은 원본 앱과 같은 UI 코드로 옮겼습니다.
- 발표는 원본 `PresentationPreview`의 슬라이드 렌더 대신 outline(문단)과 이미지 placeholder 카드만 그립니다.
- ODP는 원본 TS 분류에 없지만 요청에 따라 presentation으로 분류했습니다. 실제 디코드는 PPTX만 지원합니다.
- HWP는 이번 범위에서 제외했습니다.

## 8. 규칙 메모

- 코드·문서 수정은 Edit/Write만 사용했습니다. Git 상태 변경·메인 저장소 수정·네트워크·GUI 실행은 하지 않았습니다.
- `#[allow]`·`#[expect]`·`#[ignore]`·검사 기대값 조작은 쓰지 않았습니다.
- lock은 7.2절 절차대로 `--offline` 갱신 → diff 확인 → `--locked` 재검사 순서로 처리했습니다.
