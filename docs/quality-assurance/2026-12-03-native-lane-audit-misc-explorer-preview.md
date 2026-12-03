# audit-misc lane 묶음 1/2: explorer-preview 재감사 행 보강

> 작성일: 2026-12-03 · lane `audit-misc`(worktree `TAIDE-lanes/audit-misc`, 브랜치 `lane/audit-misc`, 기준 커밋 `70048a0a`) · 근거: 재감사 `2026-12-03-native-gate-b1-matrix-audit.md`·`.json`(행별 implementation·reach·tests·reason), 영역 문서 `docs/handoff/native-completion/11-remaining-editor-preview.md`·`12-remaining-explorer-search.md`, 규칙 `04-rules-and-conventions.md`

## 1. 대상 행과 결과

| 행 | 감사 판정 | 조치 | 근거 검사(파일) | 기능표 |
| --- | --- | --- | --- | --- |
| explorer-search-2 | weak | 검사 추가 | `탐색기_header는_프로젝트명을_대문자로_그리고_toolbar는_hover나_focus일_때만_보인다`(tests/explorer.rs), `실제_app_탐색기는_트리_로딩중에도_대문자_프로젝트명_header와_툴바를_그리고_폴더_행_클릭은_펼치고_접는다`(src/application-explorer-search-tests.rs) | complete |
| explorer-search-3 | weak | 구현 수정 + 검사 추가 | 위 실제 App 검사(로딩 프레임), `탐색기_가상_스크롤은_보이는_행만_그리고_스크롤한_위치의_행으로_바꿔_그린다`(tests/explorer.rs) | complete |
| explorer-search-9 | weak | 검사 추가 | `탐색기_폴더_행_클릭은_접힌_폴더를_펼치고_펼친_폴더를_접으며_수정키_클릭은_선택만_바꾼다`(tests/explorer.rs), 위 실제 App 검사(폴더 클릭 → `TreeToggle` 왕복) | complete |
| explorer-search-35 | note-mismatch | 비고 수정 | 기존 `실제_app_검색_이력_저장이_실패하면_설정_저장_실패_toast를_띄우고_대기_목록을_비운다`(src/application-search-panel-tests.rs) | complete 유지 |
| explorer-search-42 | weak | 검사 추가 | `problems_목록은_파일을_경로_collation으로_진단을_줄_열_순으로_정렬하고_진단이_없으면_empty_문구를_그린다`(src/problems-tests.rs) | complete |
| preview-2 | weak | 검사 추가 | `실제_app_탐색기_연결_프로그램은_고른_화면으로_고정_탭을_열고_다시_고르면_같은_탭의_화면을_바꾼다`(src/application-explorer-search-tests.rs) | complete |
| preview-12 | weak | 검사 추가 | `이미지_미리보기는_뷰포트보다_큰_이미지를_패딩_16_안에_비율대로_줄여_가운데에_두고_작은_이미지는_키우지_않는다`(tests/preview.rs) | complete |
| preview-20 | weak | 검사 추가 + 리뷰 뒤 구현 수정(6절) | `pdf_surface는_소스_전_빈화면_로딩_스피너와_loadfailed_외부열기를_원본_단계로_그린다`, `pdf_surface는_외부수정_재읽기중_이전쪽을_두고_새소스부터_로딩을_거쳐_첫쪽_초기배율로_간다`(tests/preview-pdf.rs, macOS), 실제 App `실제_app_pdf_미리보기는_외부_수정_뒤_새_쪽수로_다시_읽고_첫쪽_초기_배율로_돌아간다` | complete |
| preview-23 | note-mismatch | 비고 수정 | 기존 `web_servedは_実際の_host_helper_base_document_assetと_失効を接続する`(tests/preview-web-served.rs) | complete 유지, 원본 사용자 실기 확인 남음(5절 1번) |
| preview-24 | note-mismatch | 비고 수정 | 기존 `web_view_navigationは_同じ_documentの_fragment以外を拒否する`(src/preview_web_view.rs) | complete 유지, 원본 사용자 실기 확인 남음(5절 2번, 결과에 따라 partial) |
| preview-37 | weak | 검사 추가 + 리뷰 뒤 구현 수정(6절) | `hwp_surface는_소스_전_빈화면_로딩_스피너와_loadfailed_외부열기와_nopages를_원본_단계로_그린다`, `hwp_surface는_외부수정_재읽기중_이전쪽을_두고_새문서로_바꾸며_읽기실패_뒤만_로딩을_거친다`(tests/preview-hwp-host.rs) | complete |

## 2. 행별 원본 근거와 구현·검사

### explorer-search-2 헤더와 툴바

- 원본: `src/widgets/explorer/explorer-panel.tsx` 176행(`group/explorer`가 패널 전체), 202-209행(`project?.name ?? t('explorer.title')`, `uppercase`), `src/features/explorer/file-tree-toolbar.tsx` 20행(`opacity-0`, `group-hover/explorer:opacity-100`, `group-focus-within/explorer:opacity-100`, `transition-opacity` 150ms).
- native: `explorer.rs` `Explorer::header`(`caption.to_uppercase()`, `toolbar_opacity`를 `TOOLBAR_TRANSITION_SECONDS` 0.15로 애니메이션, 보임 조건은 탐색기 영역 hover·이름 입력·트리 focus·툴바 focus), `explorer_toolbar::button`(`multiply_opacity`).
- 새 검사(위젯 하네스): 이름이 없으면 `EXPLORER`, `alpha Straße` → `ALPHA STRASSE`(CSS `uppercase`와 같은 Unicode 대문자 변환), 포인터가 없으면 툴바 4버튼 영역에 그려진 shape 0개, 행 위 hover 12프레임 뒤 그려짐, `PointerGone` 뒤 다시 0개, 트리에 focus를 주면 포인터 없이도 그려짐.
- 새 검사(실제 App): 사이드바 header에 `ALPHA`(프로젝트 `alpha`)가 그려지고 툴바 4개의 AccessKit 노드가 같은 줄 오른쪽에 있음.

### explorer-search-3 가상 스크롤과 로딩 상태

- 원본: `file-tree.tsx` 122-128행(`useVirtualizer`, 행 높이 22, overscan 12), `explorer-container.tsx` 63·91행(`page?.rows ?? []`). 트리 쿼리를 받기 전에도 header·툴바와 빈 트리를 그리며 별도 로딩 표시는 없습니다.
- native 결함과 수정: `domains/explorer_search.rs` `AppSurfaces::explorer`가 트리 page를 받기 전 `ui.spinner()`만 그리고 header·툴바를 그리지 않았습니다(원본에 없는 표시). 로딩 중에는 빈 `TreeRowPage`로 평소 경로(`show_with_icons`)를 그리도록 바꿨습니다. 요청(`is_tree_requested`)·`tree_loading` 처리와 루트 누락 화면 분기는 그대로입니다. 로딩 중 자동 reveal 판단도 원본처럼 빈 행 목록으로 돕니다(`use-explorer-auto-reveal.ts`의 effect가 `rows`가 비어 있어도 실행).
- 실패 먼저 확인: 새 실제 App 검사는 수정 전 로딩 프레임에서 `ALPHA` header가 없어 실패했고(texts에 Welcome·상태바 문구만), 수정 뒤 통과했습니다.
- 가상 스크롤 검사: 200행·뷰포트 168px(헤더 32 제외)에서 그려진 행은 연속 구간이고 보이는 행 수 + 2(위아래 걸친 행과 egui `show_rows`의 아래 1행) 이하이며 모두 뷰포트 위아래 한 행 안, 목록 위 끝과 아래 끝 y를 덮는 행이 있음. 휠 2200px 뒤 첫 행이 99~100(egui 부드러운 스크롤 수렴 오차 1행 허용)이고 0행·199행은 그리지 않음.
- 원본과 다르게 둔 점: overscan 수(원본 12행, native는 egui `show_rows`의 1행)는 화면에 보이지 않는 내부 수치라 맞추지 않았습니다.

### explorer-search-9 폴더 확장·접기

- 원본: `file-tree.tsx` 141-161행(`hasSelectionModifier`면 선택만, 폴더는 `onToggleExpand`), 234-253행(←/→·부모 이동).
- 새 검사(위젯): 접힌 `src`·펼친 `lib` 클릭은 각각 `Action::Toggle`, shift·cmd·ctrl 클릭은 액션 없이 그 행만 선택(`list-selection.ts` `resolveListSelection`: 앵커 없음 shift와 빈 선택의 additive는 클릭 행 하나).
- 새 검사(실제 App): 실제 사이드바 `src` 행 클릭 → `TreeToggle` host 왕복 → 기능표 상태의 `expanded`와 자식 `inner.rs` 행 표시, 다시 클릭하면 접힘.
- 방향키·부모 이동은 기존 `탐색기_선택검색_방향키는_수정키_단일선택과_목록경계를_구분한다`.

### explorer-search-35 검색 이력(비고 수정)

- 지금 코드: `Command::RecordRecentSearches`(`domains/explorer_search.rs` 565-581행)는 `update_control_settings` 실패 응답을 먼저 보내 `settings.saveFailed` 오류 toast를 띄우고, 이어서 `RecentSearchesSaved`로 대기 목록을 비웁니다. 옛 비고의 "실패 무표시"는 틀렸고, "검색 편집기 Enter 기록은 explorer-search-36" 문장이 재감사 문장과 붙어 있던 것을 분리했습니다. 비고의 검사 이름은 실제 이름으로 바꿨습니다. 코드 변경 없음.

### explorer-search-42 Problems 목록

- 원본: `src/widgets/problems-panel/problems-panel-container.tsx` 20행(줄·열 비교, `toSorted`는 안정 정렬), 42-44행(경로 `localeCompare`), 52행(`hasAnyProblem = markers.length > 0`), `problems-panel.tsx` 75-79행(빈 상태 2종).
- native: `problems.rs` `Panel::refresh`(그룹은 ICU collator `compare`, 진단은 `(line, character)` 안정 정렬), 빈 상태 키는 `store.counts()` 합으로 고름.
- 새 검사: 진단 0개 저장소는 `problems.empty`만 그림. 경로 `c.rs`·`B.rs`·`a.rs` 순으로 게시하면 그룹이 `a.rs`·`B.rs`·`c.rs`(바이트 순이면 `B`가 앞), `B.rs`의 진단 5개를 뒤섞어 게시하면 (2,4)(2,4)(2,10)(6,1)(6,3) 순이고 같은 위치 두 개는 게시 순을 유지하며, 그려진 텍스트 y도 같은 순서.

### preview-2 탐색기 연결 프로그램

- 원본: `file-tree-context-menu.tsx` 91-125행(미리보기 종류가 있는 파일만 하위 메뉴), `explorer-container.tsx` 199-206행(`setOpenWithOverride` 뒤 `openRowFileTab(row, false)`로 고정 탭).
- 새 실제 App 검사: 사이드바 `pic.png` 행 우클릭 → `explorer.openWith` 위로 포인터 → 오른쪽에 뜬 `explorer.openWithEditor` 클릭 → `preview_state.open_with`가 Editor, 그 경로의 고정 탭 1개, 편집기 본문 텍스트 표시. 이어서 `explorer.openWithPreview` → Preview(Image), 같은 탭 id, 본문 텍스트가 사라짐(이미지 해석 실패 화면). 이 경로는 `finish_explorer`의 `Action::OpenWith` 처리(`open_with.set` + `OpenFileTab { preview: false }`)를 지납니다.

### preview-12 이미지 배치

- 원본: `image-preview.tsx` 9-12행(`p-4` 16px, `flex items-center justify-center`, `max-h-full max-w-full object-contain`, `ScrollContainer orientation='both'`).
- 새 검사: 100×80 뷰포트에서 136×34 → 68×17, 24×96 → 12×48(패딩 16 안쪽 상자 68×48에 비율 유지로 맞춤), 20×10 → 그대로(확대 없음), 모두 중앙이고 16px 안쪽. 스크롤 영역은 기존 App 검사가 `Orientation::Both`를 단언.

### preview-20 PDF 로딩·오류

- 원본: `preview-pane.tsx` 78행(바이트 수신 전 빈 배경), `pdf-preview.tsx` 55-58행(데이터 교체 시 loading), 124-137행(loading spinner + `common.loading`, error는 `preview.pdf.loadFailed` + `preview.openExternally`), `preview-pane.tsx` 64행(읽기 실패는 `UnsupportedPreview`).
- 새 검사: 소스 확보 전 상태 문구·spinner 없음, `source_ready` 뒤 spinner(egui `Spinner`의 3px 열린 path)와 `common.loading`, 쪽 수신 뒤 상태 없음, 해석 실패는 `preview.pdf.loadFailed`와 외부 열기, 읽기 실패는 `preview.notSupported`와 외부 열기.

### preview-37 HWP 로딩·오류·페이지 없음

- 원본: `hwp-preview.tsx` 109-126행.
- 새 검사(en·ko·ja): PDF와 같은 단계 + 0쪽이면 `preview.hwp.noPages`만(외부 열기 없음, spinner 없음), 해석 실패는 `preview.hwp.loadFailed`와 외부 열기.

### preview-23 외부 https 자원(비고 수정)

- 지금 코드: 문서 meta CSP `DOCUMENT_POLICY`는 원본 `html-preview-document.ts` 10행과 같은 문자열입니다. loopback 서버 응답 헤더 `RESOURCE_POLICY`(`preview_web_document.rs` 18행, `preview_web_http.rs` 361행)는 `default-src 'none'`에 img·style·font·media를 `'self'`(같은 미리보기 서버)와 일부 `data:`만 허용하므로 외부 http(s) 이미지·스타일·폰트는 막힙니다.
- 원본 쪽 판단: 기능표 '원본' 열의 "외부 자원은 허용"은 2026-10-06 감사가 문서 meta CSP만 읽은 기록입니다. 원본 HTML 미리보기는 `<iframe srcDoc>`이고(`html-preview.tsx`), srcdoc 문서는 부모 문서의 정책을 이어받습니다. 부모 앱 CSP(`src-tauri/tauri.conf.json` 29행)는 `img-src 'self' data: blob: asset: http://asset.localhost`, `style-src 'self' 'unsafe-inline' asset: http://asset.localhost`, `font-src 'self' data: asset: http://asset.localhost`로 https가 없습니다. 그래서 원본도 외부 https 자원을 막는다고 코드로 판단했고, native의 헤더 정책은 그 유효 정책을 옮긴 것으로 봅니다. 원본 앱을 실제로 띄워 확인하지는 않았습니다(GUI 금지).

### preview-24 HTML 링크 클릭(비고 수정)

- 지금 코드: `preview_web_view.rs` `allowed_navigation`(28-38행)은 scheme·host·port·path·query가 원래 문서와 같은 URL(같은 문서 fragment)만 허용하고, 새 창 요청은 `Deny`입니다. 문서 간 상대 링크·외부 링크 클릭은 무반응입니다. 보조 창 drop 차단도 이 거부에 기댑니다(`2026-11-09-native-lane-misc-aux-window.md` 45행).
- 원본 쪽 판단: 원본 Tauri navigation guard는 iframe 이동도 같은 함수로 검사하고 asset scheme·`asset.localhost`를 허용합니다(`docs/architecture.md` 616-626행). 따라서 base가 asset URL인 srcdoc iframe에서 상대 링크는 guard를 통과합니다. 그러나 부모 앱 CSP의 `frame-src 'self' blob:`이 iframe의 asset URL 이동을 막는지(WebKit이 iframe 안에서 시작한 이동에 부모 `frame-src`를 적용하는지)는 코드만으로 정할 수 없습니다. 기능표 '원본' 열의 "자원 URL로 이동"이 맞는지 원본 앱 실기 확인이 필요합니다.

## 3. 검증

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-misc`, 앱 crate `native/taide-native-app`.

| 명령 | 결과 |
| --- | --- |
| `cargo build --quiet ... --example native-lsp-mock` | 성공 |
| `cargo test --quiet ... --test explorer -- --test-threads=2 탐색기_header는 탐색기_가상_스크롤은 탐색기_폴더_행_클릭은` | 3 통과(가상 스크롤 검사는 처음 기대 범위를 egui overscan·스크롤 수렴에 맞게 두 번 고친 뒤 통과, 4절) |
| `cargo test --quiet ... --lib -- --test-threads=2 실제_app_탐색기는_트리_로딩중에도 실제_app_탐색기_연결_프로그램은` | 수정 전: 로딩 검사 실패(로딩 프레임에 header 없음), 연결 프로그램 검사 통과. 수정 뒤 둘 다 통과 |
| `cargo test --quiet ... --test preview --test preview-pdf --test preview-hwp-host -- --test-threads=2 이미지_미리보기는_뷰포트보다 pdf_surface는 hwp_surface는_소스_전` | 3 통과 |
| `cargo test --quiet ... --lib -- --test-threads=2 problems_목록은_파일을_경로` | 1 통과 |
| `cargo test --quiet ... --lib -- --test-threads=2 explorer search symbol_ navigation application::tab_menu_tests application::auxiliary_window_tests application::error_boundary_tests application::context_menu_tests breadcrumb problems preview --skip <휴지통 검사 3개>` | 312 통과, 0 실패 |
| `cargo test --quiet ... --test explorer --test preview --test preview-pdf --test preview-hwp-host -- --test-threads=2` | 25·2·3·4 통과(`tests/explorer-delete.rs`는 실행하지 않음) |
| `cargo fmt --manifest-path .../taide-native-app/Cargo.toml -- --check` | 처음엔 새 검사 코드만 차이 → `cargo fmt` 적용 뒤 `git status`로 내 7개 파일만 바뀐 것 확인 |
| `cargo check --quiet ... --all-targets` | 통과(기존 경고만: `zen.rs` unused mut, `is_applying`, `fixture_with_emmet_peek`, vendor) |
| fmt 뒤 새 lib 검사 3개, 새 통합 검사 6개 재실행 | 통과 |

- UI crate·taide-model은 바꾸지 않아 remote-web Wasm check는 하지 않았습니다. 사용자 문구를 새로 넣지 않아 `string_audit`도 돌리지 않았습니다.
- 구현을 잠시 어긋나게 해 새 검사가 실패하는지 보는 확인은 `04-rules-and-conventions.md` 1.3절(임시로 구현을 끄는 편집 금지)에 따라 하지 않았습니다. explorer-search-3 검사만 실제 수정 전 코드에서 실패를 확인했습니다. 나머지 새 검사는 원본 근거로 기대값을 정했고 구현 상수를 그대로 복사하지 않았습니다(예: 이미지 크기는 기대 결과 68×17·12×48을 직접 적음).

## 4. 남은 범위와 원본과 다른 점

1. preview-23 원본 실기 확인: 원본 앱에서 HTML 미리보기에 외부 https 이미지·CSS를 넣어 실제로 막히는지 확인해야 2절 판단이 확정됩니다. 막히지 않으면 native와 달라 partial로 내려야 합니다.
2. preview-24 원본 실기 확인: 원본 앱 HTML 미리보기에서 같은 폴더 다른 HTML로 가는 상대 링크를 클릭해 iframe 안에서 이동하는지 확인이 필요합니다. 이동하면 native의 fragment 전용 정책은 원본과 다르고 이 행은 partial입니다. 고치려면 `allowed_navigation`을 같은 미리보기 서버·같은 프로젝트 자원으로 넓히되 보조 창 drop 차단(같은 함수에 기댐)을 따로 지켜야 하므로 결정이 필요합니다.
3. preview-20 전이 프레임: 외부 수정으로 PDF를 다시 읽을 때 원본은 새 바이트가 올 때까지 이전 문서를 두고(TanStack Query가 이전 data 유지) 그 뒤 spinner로 가지만, native는 `Cache::invalidate`가 view를 새로 만들어 새 소스 확보 전까지 빈 배경입니다. 짧은 전이 프레임이라 이번 묶음에서는 고치지 않았습니다. HWP도 같은 구조입니다. (리뷰 뒤 고침, 6절.)
4. 가상 스크롤 검사의 기대 범위 조정: 처음 쓴 "모든 행이 뷰포트 안" 기대는 egui `show_rows`가 아래로 1행, 부분 픽셀 스크롤에서 위로 1행을 더 그리는 것과 맞지 않아 "뷰포트 위아래 한 행 안, 보이는 행 + 2 이하"로 고쳤습니다. 원본도 overscan으로 화면 밖 행을 그리므로 원본 동작 기준을 벗어나지 않습니다.
5. 사용자 실기로만 볼 수 있는 부분(실제 창의 툴바 페이드 시각, 픽셀)은 검사 대상이 아닙니다.

## 5. 사용자 실기 확인 항목(원본 TS 앱)

preview-23·24의 complete는 note-mismatch 지시(판정 유지)와 코드 추론에 근거합니다. 아래 두 확인이 끝나야 확정됩니다. 원본(Tauri TS) 앱에서 확인하며 native 앱 체크시트(`2026-12-01-native-manual-checksheet.md`)와는 별개입니다.

1. preview-23: 프로젝트에 `<img src="https://…">`와 `<link rel="stylesheet" href="https://…">`를 넣은 HTML을 만들고 원본 앱 HTML 미리보기로 엽니다. 기대: 이미지·스타일이 적용되지 않음(부모 CSP 상속으로 차단). 적용되면 native(외부 자원 차단)와 달라 preview-23은 partial입니다.
2. preview-24: 같은 폴더에 `a.html`(`<a href="b.html">`)과 `b.html`을 두고 원본 앱에서 `a.html` 미리보기의 링크를 클릭합니다. 기대가 정해지지 않았습니다. iframe 안에서 `b.html`로 이동하면 native(같은 문서 fragment만 허용)와 달라 preview-24는 partial이고, 이동하지 않으면 complete가 확정됩니다.

## 6. 리뷰 수정(2026-12-03, audit-misc lane 리뷰 반영)

리뷰 차단 항목: preview-20·37을 complete로 되돌렸지만 외부 수정 재읽기 구간의 원본 차이(원본은 이전 문서 유지, native는 빈 배경)를 고치지 않았고 검사도 없었습니다. 리뷰가 제시한 (a)안(고치고 검사 추가)으로 처리했습니다.

### 6.1 원본 근거

- 데이터 교체 경로: `preview-pane.tsx` 56행 `useQuery(fileRawQueryOptions(path))`는 외부 수정 무효화 뒤 다시 읽는 동안 이전 `data`를 그대로 주고(`isPending`은 처음 읽기 전만 참), 78-82행은 같은 자리에서 미리보기 컴포넌트에 새 `data`를 넘깁니다. 다시 읽기가 실패하면 64행 `isError`로 `UnsupportedPreview`를 그립니다.
- PDF: `pdf-preview.tsx` 55-58행은 `data`가 바뀌면 같은 렌더에서 `loading`으로 가고(spinner), 70-72행에서 첫 쪽·초기 배율로 돌아갑니다. 따라서 원본 순서는 "이전 쪽 유지 → 새 바이트 도착 시 spinner → 새 문서 1쪽 100%"입니다.
- HWP: `hwp-preview.tsx` 60-89행은 `data`가 바뀌어도 상태를 loading으로 되돌리지 않고, 새 문서를 해석하면 75-77행에서 쪽 수·첫 쪽·ready를 정합니다. 원본 순서는 "이전 쪽 유지 → 새 문서 첫 쪽(spinner 없음)" 또는 해석 실패면 `preview.hwp.loadFailed`입니다. 리뷰 문안은 HWP도 "새 소스를 받으면 loading"으로 적었지만 원본 HWP에는 그 단계가 없어 원본을 따랐습니다. 읽기 실패(`UnsupportedPreview`) 뒤의 재로딩은 `HwpPreview`가 새로 마운트되므로 spinner를 거칩니다.
- 재현하지 않은 원본 결함: HWP 렌더 effect(91-107행)의 의존성에 문서가 없어 새 문서의 쪽 수가 같고 이미 첫 쪽이었으면 이전 그림이 남습니다. PDF 쪽 주석(42-54행)이 같은 결함을 고친 이유를 적고 있어, native는 새 문서 그림으로 바꿉니다.

### 6.2 구현

- `native/taide-native-app/src/preview_pdf.rs`: `View`에 `is_outdated`를 두고 `invalidate`·`invalidate_root`·`invalidate_all`이 `View::new`로 바꾸던 것을 `View::invalidate`(snapshot·진행 중 요청만 버리고 `is_outdated` 표시)로 바꿨습니다. `begin`은 `is_outdated`면 실패·같은 쪽 준비 여부와 관계없이 첫 쪽·초기 배율(`Selection::default()`)로 다시 읽습니다. `source_ready`가 `is_outdated`인 보기를 받으면 `View::restart`(배율·쪽 표시·실패를 처음으로, 이전 쪽 texture 해제)로 spinner 단계에 들어가고, 소스 없이 끝난 읽기 실패는 `accept`에서 같은 처리를 한 뒤 실패를 답니다. 이전 texture 바이트는 `accept`의 기존 해제 계산(`released`)으로 정산됩니다.
- `native/taide-native-app/src/preview_hwp_cache.rs`: 같은 `is_outdated`와 `View::invalidate`. `begin`은 첫 쪽(0)으로 다시 읽고, `accept`가 그 응답을 받을 때 쪽을 0으로 맞춘 뒤 새 결과(새 문서·0쪽·실패)로 바로 바꿉니다. `source_ready`는 현재 실패가 읽기 실패일 때만 처음 상태로 돌려 spinner를 보입니다. 같은 패턴은 이미 `preview_presentation_cache.rs`(`needs_read`, `source_ready`의 읽기 실패 해제)에 있습니다.
- 앱 경로: `reconcile_previews`(`domains/preview.rs` 441-495행)가 파일 변경·프로젝트·전체 무효화마다 세 함수를 부르고, 다음 `load` 단계의 `begin`(같은 파일 768·778행)이 재요청을 냅니다. 바꾼 함수는 이 경로가 그대로 씁니다.

### 6.3 검사

- 새 검사 `pdf_surface는_외부수정_재읽기중_이전쪽을_두고_새소스부터_로딩을_거쳐_첫쪽_초기배율로_간다`(tests/preview-pdf.rs): 3쪽 문서를 2쪽·125%로 본 상태에서 경로 무효화와 전체 무효화 각각에 대해, 재요청이 1쪽·초기 배율·snapshot 없음이고, 새 소스 전에는 이전 texture가 그려지며(`surface`의 그림 확인) 쪽 표시 "2 / 3"·spinner 없음·선택 유지, `source_ready` 뒤에는 spinner와 `common.loading`·쪽 표시 없음·texture 없음, 쪽을 받으면 "1 / 1"·새 texture·초기 선택.
- 새 검사 `hwp_surface는_외부수정_재읽기중_이전쪽을_두고_새문서로_바꾸며_읽기실패_뒤만_로딩을_거친다`(tests/preview-hwp-host.rs): 3쪽 문서 2쪽을 본 상태에서 무효화 뒤 재요청은 0쪽·snapshot 없음, 새 소스 전과 뒤 모두 이전 texture·"2 / 3"·spinner 없음, 새 문서를 받으면 "1 / 2"·새 texture·0쪽. 재읽기 해석 실패는 `preview.hwp.loadFailed`와 외부 열기, 재읽기 읽기 실패는 `preview.notSupported`와 외부 열기, 그 뒤 재로딩은 새 소스 전까지 `preview.notSupported`를 두고 새 소스에서 spinner, 문서를 받으면 "1 / 2".
- 실제 App 검사 보강 `실제_app_pdf_미리보기는_외부_수정_뒤_새_쪽수로_다시_읽고_첫쪽_초기_배율로_돌아간다`(src/application-preview-tests.rs): 2쪽 PDF를 2쪽·125%로 옮겨 그 texture가 그려진 뒤 파일을 3쪽으로 덮어쓰고 변경을 기록하면, 다음 프레임에 snapshot 바이트(원래 파일 길이)만 풀리고 이전 2쪽 texture가 그려지며 쪽 수 2·선택 유지, 이어서 3쪽 문서의 1쪽·초기 배율.
- 기존 검사 기대값 변경(옛 동작을 단언하던 것, 원본 근거로 바꿈):
    - `실제_host_pdf의_page_zoom_crop_rotation_snapshot과_승인_stale_close를_검사한다`: 무효화 직후 "선택 초기화·쪽 수 없음·보유 바이트 0·늦은 응답 뒤 texture 없음"을 "사용자 선택(2쪽) 유지·쪽 수 3·두 탭의 이전 texture 유지·보유 바이트는 두 texture(2×4×2×4)뿐·늦은 응답은 무시되어 이전 texture 그대로"로, 재요청에 "1쪽·초기 배율", `source_ready` 뒤 "texture·쪽 수 없음, 초기 선택, 소스 있음"을 더했고, 마지막 보유 바이트에 아직 다시 읽지 않은 두 번째 탭의 이전 texture 32바이트를 더했습니다.
    - `pdf_control의_키보드_페이지_zoom_상한과_실패단계_및_cache_admission을_검사한다`: 끝의 "취소된 요청의 늦은 `source_ready` 뒤 `has_source` 거짓"은 무효화가 `has_source`를 지우던 옛 동작에 기댄 단언이라, "늦은 `source_ready`가 무효화된 보기를 재시작하지 않아 해석 실패 표시가 남고 다음 `begin`이 다시 읽는다"로 바꿨습니다.
    - `hwp의_실제_host_승인_snapshot_page_교체와_stale_close를_검사한다`: 무효화 직후 "보유 바이트 0·쪽 수 없음·늦은 응답 뒤 texture 없음"을 "보유 바이트는 두 탭 texture 크기 합·쪽 수 2·늦은 `source_ready`·응답 뒤에도 이전 texture"로, 재요청 0쪽과 새 소스 뒤에도 이전 texture 유지, 새 문서 뒤 쪽 수 1·다른 texture를 더했습니다.
    - `hwp_surface는_소스_전_빈화면_…`(이 lane 앞 단계에서 추가): 로케일 반복 시작의 `invalidate_all`로 빈 화면을 만들던 것을 로케일마다 새 탭으로 바꿨습니다(무효화가 이제 이전 실패 화면을 유지하므로).
    - `preview_tooltip은_pdf4_hwp2의_actual_button_owner와_disabled_unmount를_보존한다`(src/preview-tooltip-tests.rs): 무효화로 컨트롤을 즉시 내리던 단계를 원본의 실제 해제 시점으로 바꿨습니다. PDF는 무효화 → 재요청 → `source_ready`(spinner), HWP는 무효화 → 재요청 → 해석 실패(오류 화면)에서 tooltip이 사라지는지 봅니다.
- 실패 먼저 확인: 04 문서 1.3절에 따라 구현을 되돌려 돌리지 않았습니다. 바꾼 기존 단언("무효화 직후 texture 없음·쪽 수 없음")이 옛 구현에서 통과하던 것이므로, 같은 시점에 "이전 texture가 그려짐·쪽 수 유지"를 단언하는 새 검사는 옛 구현에서 실패합니다.

### 6.4 검증(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-misc`, 앱 crate)

| 명령 | 결과 |
| --- | --- |
| `cargo check --quiet ... --all-targets` | 통과(기존 경고만) |
| `cargo test --quiet ... --test preview-pdf --test preview-hwp-host -- --test-threads=2` | 4·5 통과 |
| `cargo test --quiet ... --lib -- --test-threads=2 preview_tooltip 실제_app_pdf_미리보기는_외부_수정_뒤` | 2 통과 |
| `cargo test --quiet ... --lib -- --test-threads=2 preview pdf hwp --skip <휴지통 검사 3개>` | 50 통과 |
| `cargo fmt ... -- --check` | 처음엔 긴 검사 이름의 줄바꿈과 새 대기 closure 모양만 차이 → 이름을 줄이고 모양을 맞춘 뒤 통과 |
| 이름·모양 수정 뒤 `cargo test --quiet ... --lib --test preview-pdf --test preview-hwp-host --test preview -- --test-threads=2 pdf hwp preview 이미지_미리보기는 --skip <휴지통 검사 3개>` | lib 50, preview 1, preview-hwp-host 4, preview-pdf 5 통과 |

- UI crate·taide-model·사용자 문구는 바꾸지 않아 remote-web Wasm check와 `string_audit`는 돌리지 않았습니다.

### 6.5 리뷰의 다른 항목

- preview-23·24 과대 판정: 비고에 "note-mismatch 지시로 complete 유지, 원본 사용자 실기 확인 항목이 남음, 결과에 따라 partial"을 분명히 적고 5절에 확인 절차를 두었습니다.
- explorer-search-3 비차단 지적(로딩 첫 프레임의 quiet reveal 선행, 로딩 프레임을 `tree_loading` 삽입으로 만든 점)은 리뷰가 회귀 없음으로 판단했고 2·3절에 이미 적혀 있어 코드 변경이 없습니다.
- 탐색기 header 검사의 12프레임 정착 여유(0.217초 대 0.15초)는 `run_ui`의 결정적 시간에서 통과하며, egui 시간 처리 변경 시 흔들릴 수 있는 위험으로 남깁니다.
- 같은 구조의 다른 미리보기: `preview_presentation_cache.rs`·`preview_spreadsheet_cache.rs`는 이미 이전 결과를 두고 다시 읽는 구조(`needs_read`)라 이번 차이가 없습니다.
