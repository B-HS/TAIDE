# rw-preview I4 PDF 미리보기 (D8 (가) 브라우저 내장 뷰어)

작성일 2026-12-04 · lane rw-preview(브랜치 `lane/rw-preview`) · 대상 ID `remote-web-I4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 I4 행·8절 D8 · 구현 커밋은 메인이 I4 변경을 커밋할 때 확정됩니다.

## 1. 범위

- D8 (가)안인 "브라우저 내장 PDF 보기를 iframe으로 먼저 시도"를 구현했습니다. (나) 새 PDF 렌더 crate 도입과 (다) 원격 미지원 표시는 사용자 실기에서 (가)가 실패한 뒤 결정할 항목으로 남깁니다.
- 바꾼 파일은 `native/taide-remote-web/src/remote-domains/preview.rs`와 host 검사 `src/remote-preview-tests.rs`입니다. Cargo 의존·web-sys feature·Cargo.lock은 바꾸지 않았습니다(iframe·`Element`·`Node` feature는 I2에서 이미 켰습니다).
- PDF는 `file_read_raw`를 요청하지 않습니다. `/__taide/file?path=<encodeURIComponent(전체 경로)>` URL을 iframe `src`로 쓰고, 기존 HTML overlay 경로의 DOM layer·좌표·`finish_frame` 생명주기를 재사용합니다.

## 2. 원본·결정 근거

- `src/shared/lib/preview-kind.ts`의 `PREVIEW_KIND_BY_EXTENSION`: `pdf: 'pdf'`입니다. `preview-pane.tsx`는 PDF를 `needsBuffer`로 분류해 `file_read_raw` 바이트를 `PdfPreview`(pdfjs-dist)에 넘깁니다. 원본은 pdf.js 화면입니다.
- 사양 8절 D8: 데스크톱은 macOS PDF 렌더러(`preview_pdf_macos.rs`)이고 브라우저에 쓸 Rust 렌더러가 저장소에 없습니다. (가) 브라우저 내장 PDF 보기를 iframe으로(원본 pdf.js 화면과 다름, `/__taide/file` 응답의 sandbox CSP에서 동작하는지 미확인), (나) 새 PDF 렌더 crate 도입(허락 항목), (다) 원격 PDF 미지원 표시. "실기로 (가)가 되는지 먼저 확인하고, 안 되면 (나)와 (다) 중에서 고릅니다"가 결정입니다.
- 원격의 `convertFileSrc`는 `/__taide/file?path=${encodeURIComponent(path)}`입니다(`src/shared/lib/remote/tauri-internals-shim.ts:95`). native 서버의 `/__taide/file` route가 query path와 Range 요청을 처리합니다(`native/taide-native-app/src/remote-http.rs:60`, `remote-serving.rs` `file_range`).

## 3. 구현

### 3.1 분류와 상태

- `PreviewKind { Image, Video, Audio, Html, Pdf }`에 `Pdf`를 더했습니다. `preview_kind`는 확장자 `pdf`(대소문자 무시)를 `Pdf`로 분류하고, `can_preview`가 이를 포함합니다.
- `State::begin`은 image·html만 `file_read_raw` 요청을 만듭니다. PDF는 `begin`이 `None`을 돌려 raw 바이트를 읽지 않습니다.
- `State::show`의 `Pdf` 분기는 entry를 보지 않고 바로 `show_media(..., document=None)`로 iframe overlay를 갱신합니다. HTML은 기존처럼 `Entry::Document`가 준비된 뒤 `show_media(..., Some(document))`를 부릅니다.
- `BrowserEditor::show_tab`은 I2와 같은 `pane/tab` key와 editor background를 넘깁니다. PDF도 preview kind이므로 ReopenWith의 편집기/미리보기 전환 대상입니다.

### 3.2 DOM overlay

- overlay는 I2의 wasm 전용 `media_overlay`를 그대로 재사용합니다. `#root` canvas bounding rect에 fixed layer를 두고, egui point*zoom_factor 좌표로 iframe을 배치하며, `CanvasApp::ui`의 `finish_frame`이 보이지 않는 entry를 제거합니다.
- iframe 생성: `Html | Pdf` 모두 `<iframe>`입니다. HTML은 `sandbox="allow-same-origin"`과 `title`을 설정하고 준비된 문서를 `srcdoc`에 넣습니다. PDF는 sandbox 속성을 설정하지 않고 `src="/__taide/file?path=..."`와 `title`만 설정합니다. 브라우저 내장 PDF 뷰어가 동작할 수 있도록 최소 속성만 둔 것입니다.
- `frame_style`은 HTML과 PDF에 같은 `position:absolute; pointer-events:auto; border:0; background-color:<editor background>`를 씁니다. PDF 문서가 로드되기 전에도 overlay 영역은 editor background로 덮입니다.
- PDF는 별도 egui 로딩·오류 문구가 없습니다. iframe 로드 실패는 브라우저 기본 오류 화면으로 보입니다.

### 3.3 URL과 인코딩

- `file_url(path)`는 `/__taide/file?path=<encodeURIComponent(전체 경로)>`입니다. 공백은 `%20`, `/`는 `%2F`로 인코딩됩니다. host 검사에서 `file_url("dir/a b.pdf") == "/__taide/file?path=dir%2Fa%20b.pdf"`를 확인합니다.
- HTML `hierarchical_file_url` 기반 base·srcdoc은 그대로이고 PDF는 이 경로를 쓰지 않습니다. PDF는 원본 `convertFileSrc`와 같은 query URL입니다.

## 4. 검사

리뷰 수정 뒤 이번 작업에서 실행한 결과입니다.

- `cargo test --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-preview/native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview --no-fail-fast` → **18개 test result 합계 74 통과**(기존 73 + 신규 1), 실패 0.
  - 기존 `미리보기_확장자는_원본_미리보기_목록만_허용한다`에 PDF 허용(`a.pdf`·`A.PDF` → `PreviewKind::Pdf`, `mime_type` 없음)을 더했습니다.
  - 신규 `pdf_미리보기는_raw요청없이_iframe_src_url을_쓴다`: PDF 분류, `begin`이 raw 요청을 만들지 않음, `file_url` 인코딩, 같은 state에서 HTML은 raw 요청을 만드는 분기 차이를 확인합니다.
- `cargo check --quiet --manifest-path .../native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir ...` → exit 0. iframe `src`·sandbox 없는 PDF 분기가 wasm에서 컴파일됩니다.
- `cargo check --quiet --manifest-path .../native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir ...` → exit 0.
- `cargo fmt --manifest-path .../native/taide-remote-web/Cargo.toml -- --check` → exit 0.
- `Cargo.lock`(remote-web·browser-probe) 불변. web-sys feature·의존 변경 없음.
- UI·앱 crate를 바꾸지 않아 해당 검사는 생략했습니다.

자동 검사는 분류·URL·상태 분기까지입니다. iframe이 `/__taide/file`의 PDF를 실제로 렌더하는지, 부모 CSP와 브라우저 PDF 뷰어가 허용하는지는 브라우저에서만 확인할 수 있어 아래 실기 항목으로 남깁니다.

## 5. 브라우저 실기 항목 (사용자)

1. Chrome·Edge·Firefox·Safari에서 pdf 파일을 열어 iframe 안에 브라우저 내장 PDF 뷰어가 뜨고 페이지 이동·확대·스크롤이 되는지 확인합니다. 브라우저별 내장 뷰어 지원 차이를 기록합니다.
2. 부모 CSP `default-src 'self'; frame-src 'self' blob:` 아래에서 `/__taide/file?path=...` iframe이 로드되는지, 콘솔에 CSP 위반이 없는지 확인합니다. `/__taide/file` 응답의 Content-Type이 `application/pdf`인지, 응답 헤더에 iframe을 막는 `X-Frame-Options`·CSP가 없는지 확인합니다.
3. 로그인 cookie가 iframe 요청에 실려 401/403 없이 로드되는지, 큰 PDF에서 Range 요청과 부분 로드가 동작하는지 확인합니다.
4. overlay 좌표: 창 resize, devicePixelRatio 2 이상, 브라우저 확대/축소, split pane 경계 이동, 탭 전환 뒤 iframe이 미리보기 영역과 어긋나지 않는지 확인합니다.
5. sandbox를 두지 않은 iframe이 PDF 뷰어를 막지 않는지 확인합니다. sandbox를 추가해야 하는 보안 요구가 생기면 PDF 뷰어 동작과의 충돌을 기록합니다.
6. PDF iframe이 egui 모달·팝업·toast와 겹칠 때 DOM이 위에 남는지 확인합니다. close dialog에서는 `finish_frame`이 iframe을 제거해야 합니다.
7. 휴대폰 브라우저에서 PDF 뷰어가 iframe 안에 뜨는지 확인합니다. 안 뜨면 D8 (가) 실패로 기록하고 (나)/(다) 결정을 사용자에게 올립니다.
8. PDF가 손상됐거나 404/403일 때 브라우저 기본 오류 화면이 보이는지 확인합니다(egui 오류 문구 없음).

## 6. 테스트 부채

- iframe PDF 로드는 host 검사로 확인할 수 없습니다. 브라우저 실기(D11)와 브라우저 probe 도구 부재가 남아 있습니다.
- 브라우저 내장 PDF 뷰어는 페이지 이동·확대 UI가 원본 pdf.js `PdfPreview`와 다릅니다. 원본의 페이지 번호·확대/축소·외부 열기 버튼은 제공하지 않습니다. D8 (가)를 택한 결과입니다.
- PDF iframe은 sandbox가 없습니다. 원본 pdf.js는 같은 출처 데이터를 canvas로 그리지만, 브라우저 내장 뷰어는 same-origin PDF 문서를 iframe에 직접 로드합니다. 보안 경계는 후속 검토 대상입니다.
- PDF 로딩·실패 상태를 egui로 표시하지 않습니다. 브라우저 기본 오류 화면만 보입니다.
- PDF 문서 캐시·탭 전환 시 iframe 재생성·재로드 정책은 overlay key와 `finish_frame`에만 의존합니다. 파일 변경 무효화는 없습니다.
- PDF가 (가)로 동작하지 않는 브라우저에서는 (나)/(다) 결정 전까지 사용자에게 미지원 표시가 없습니다. 실기 결과를 받은 뒤 (다)의 `preview.notSupported` UI를 검토합니다.
- overlay가 egui canvas 위 DOM이라 egui 모달·팝업·toast가 PDF 영역과 겹치면 가려질 수 있습니다(I2와 같은 한계).

## 7. 원본과 다르게 둔 점

- 원본 TS는 pdfjs-dist로 PDF를 canvas에 렌더하고 페이지·확대 UI를 제공합니다. I4 (가)는 브라우저 내장 PDF 뷰어를 iframe으로 띄우므로 화면과 조작 UI가 다릅니다. D8에서 사용자가 (가)를 먼저 시도하기로 한 결과입니다.
- PDF는 `file_read_raw` 대신 `/__taide/file?path=` URL을 씁니다. 원본 `PdfPreview`는 raw 바이트를 쓰지만, 원격 native 서버의 `/__taide/file` Range 처리와 브라우저 내장 뷰어를 활용하기 위한 차이입니다.
- iframe에 sandbox를 두지 않았습니다. 브라우저 PDF 뷰어가 동작하는 최소 구성으로 먼저 시도하는 것이 이번 범위입니다.
- HTML srcdoc 경로는 그대로이고 PDF만 `src` 경로를 씁니다. 두 분기 모두 같은 overlay layer·좌표·정리 로직을 공유합니다.

## 8. 검사·규칙 메모

- 코드·문서 수정은 Edit/Write만 사용했습니다. Git 상태 변경·메인 저장소 수정·네트워크·GUI 실행은 하지 않았습니다.
- `#[allow]`·`#[expect]`·`#[ignore]`·검사 기대값 조작은 쓰지 않았습니다.
- D8 (나)/(다)는 사용자 실기에서 (가)가 실패한 뒤 결정할 항목으로 남깁니다.
