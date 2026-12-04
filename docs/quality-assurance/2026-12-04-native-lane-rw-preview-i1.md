# rw-preview I1 이미지·SVG 미리보기

작성일 2026-12-04 · lane rw-preview(브랜치 `lane/rw-preview`) · 대상 ID `remote-web-I1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 I1 행 · 구현 커밋 `68a0727b`(메인 커밋).

## 1. 범위

- 대상 파일은 `native/taide-remote-web/src/remote-domains/preview.rs`이고, 표시 경로를 위해 `native/taide-remote-web/src/browser-editor.rs`·`src/remote-surfaces.rs`·`src/lib.rs`와 테스트 `src/remote-preview-tests.rs`, `Cargo.toml`의 web-sys feature를 함께 고쳤습니다.
- 완료 조건은 `file_read_raw` 바이트 → 디코드 → egui 텍스처입니다. 로딩·읽기 실패·디코드 실패·미지원 상태를 표시합니다.
- 새 crate·새 외부 의존은 넣지 않았습니다. `Cargo.toml`은 web-sys feature만 바꿨고 `Cargo.lock`은 불변입니다(메인 확인).
- 데스크톱 앱·UI crate는 바꾸지 않았으므로 해당 crate 검사는 생략했습니다(지시 4).

## 2. 원본 근거

- `src/shared/lib/preview-kind.ts`의 `PREVIEW_KIND_BY_EXTENSION`이 png·jpg·jpeg·gif·webp·bmp·svg·avif를 `image`로 분류하고 `IMAGE_MIME_BY_EXTENSION`이 MIME을 정합니다. I1은 이 8개 확장자만 미리보기로 보냅니다.
- `src/widgets/preview-pane/preview-pane.tsx` 51~56·62·70~73행: `needsObjectUrl`인 image는 `fileRawQueryOptions`의 `file_read_raw` 바이트를 Blob URL로 만들어 `<ImagePreview src=objectUrl alt=fileName>`로 그립니다. 62행은 실패 때 `<UnsupportedPreview fileName onOpenExternal>`입니다.
- `src/entities/file/file.raw.ts` 22행: `invoke<ArrayBuffer>('file_read_raw', { path })`. native 서버도 같은 `{path}` 인자를 받고 `ResponsePayload::Binary`로 응답합니다.
- `src/features/preview/image-preview.tsx`: `ScrollContainer` 양방향 스크롤, `h-full w-full`, 중앙 정렬 `p-4`, `max-h-full max-w-full object-contain`입니다. native `show_image`는 이 배치를 옮겼습니다(여백 16px, 중앙 정렬, 최대 1배 축소, 양방향 스크롤).

## 3. 구현

### 3.1 Cargo와 의존

- `native/taide-remote-web/Cargo.toml`의 web-sys feature에 `HtmlImageElement`·`Blob`·`BlobPropertyBag`를 더했습니다. `Url`·`HtmlCanvasElement`·`CanvasRenderingContext2d`·`ImageData`·`Document`·`Event`는 기존 목록에 있었습니다.
- feature 변경은 lock에 기록되지 않습니다. `Cargo.lock`(remote-web·browser-probe) 불변을 메인이 확인했습니다. 새 crate·버전 변경은 없습니다.

### 3.2 미리보기 상태와 표시 (`src/remote-domains/preview.rs`)

- 확장자 판정: `mime_type`·`can_preview`가 원본과 같은 8개 확장자만 허용하고 확장자별 MIME을 돌려줍니다. 대소문자를 구분하지 않고 `foo.`·`.png`·경로 중간의 점은 무시합니다.
- 요청: `State::begin`이 미리보기 대상이고 캐시에 없는 경로만 `Loading`으로 넣고 `Pending { path, max_side, context }`를 돌려줍니다. `file_read_raw` 인자는 `read_args`의 `{ "path": path }` 하나입니다.
- 응답: `State::response`가 추적한 seq만 소비합니다. `Binary(bytes)`는 디코드 작업으로, `Err(AppError)`는 `Failure::Read`, 예상 밖 JSON은 `Failure::Decode`로 바꿉니다.
- 디코드 결과는 공유 큐(`Rc<RefCell<Vec<Reply>>>`)로 돌아오고, 다음 `show`의 `drain`에서 `accept_decoded`가 `ColorImage::from_rgba_unmultiplied` → `Context::load_texture(TextureOptions::LINEAR)`로 텍스처를 만듭니다. 디코드 실패·픽셀 길이 불일치·예산 초과는 `Failure::Decode`로 남깁니다.
- 예산: `MAX_RGBA_BYTES` 64 MiB, `MAX_TEXTURE_BYTES` 128 MiB, 렌더러 `max_texture_side`를 넘는 크기는 거절합니다. 데스크톱 `preview.rs`의 상수·검사와 같은 값입니다.
- 상태 표시: 로딩은 스피너와 `common.loading`, 읽기 실패·미지원은 `preview.notSupported`와 파일 이름, 디코드 실패는 데스크톱처럼 파일 이름만 그립니다. 모든 사용자 문구는 기존 로케일 키입니다.
- 연결 끊김은 `disconnected`가 추적 중인 요청과 `Loading` 항목만 지우고 완료된 텍스처는 유지합니다. 재연결 뒤 다음 `show`가 다시 요청합니다.
- 편집기 강제: `editor` 집합에 경로가 있으면 이미지 확장자라도 텍스트 편집기 경로를 씁니다. `PreviewSurfaces::can_reopen_with`는 이미지 경로에서 true이고, `Intent::ReopenWith { path, preview }`가 `preview_reopen_with`로 집합을 넣고 뺍니다(원본 `open_with`의 편집기/미리보기 전환과 같은 방향).

### 3.3 브라우저 디코드

- wasm32에서만 컴파일됩니다. `Uint8Array(bytes)` → `Blob`(확장자 MIME, 모르면 `application/octet-stream`) → `Url::create_object_url_with_blob` → `HtmlImageElement::set_src` 순서입니다.
- `onload`/`onerror`는 `Closure::once_into_js` 1회 클로저입니다. 성공하면 오프스크린 `<canvas>`의 2D 문맥에 `drawImage`하고 `getImageData`의 RGBA를 `Decoded { size, rgba }`로 복사합니다. 실패하면 `Failure::Decode("preview image could not be decoded")`입니다. 두 경로 모두 Blob URL을 해제하고 `egui::Context::request_repaint()`로 다음 프레임을 요청합니다.
- `getImageData` 길이가 `width * height * 4`와 다르면 디코드 실패입니다. `natural_width`·`natural_height`가 0이거나 `max_side`·64 MiB를 넘으면 캔버스를 만들기 전에 거절합니다.

### 3.4 연결

- `BrowserEditor`가 `remote_preview::State`를 소유합니다. `BrowserEditor::poll`의 `Delivery::Response`에서 다른 소비자보다 먼저 preview seq를 확인하고, 추적 중인 seq면 `remote_preview::decode`로 넘긴 뒤 `continue`합니다. 모르는 seq는 기존 경로로 흐릅니다.
- `BrowserEditor::show_tab`의 `TabKind::File`은 이미지 확장자이고 편집기 강제가 아니면 `begin` → `show` → `file_read_raw` invoke 순서로 미리보기를 그립니다. invoke 실패는 `Failure::Read`로 표시합니다. 그 밖의 파일은 기존 `bind_project_file` + `show_file` 텍스트 편집기 경로 그대로입니다.
- `RemoteActions`에 `preview_can_reopen_with`·`preview_reopen_with` 기본 메서드를 더했고 `PreviewSurfaces::can_reopen_with`가 이를 위임합니다. 기존 `remote-surfaces-tests`의 가짜 `RemoteActions`는 기본값으로 컴파일됩니다.

## 4. 검사

메인 확인 결과입니다. 이 문서 작성 단계에서는 코드·검사 명령을 다시 실행하지 않았습니다.

- 실패 검사(구현 중): `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview` → exit 101. `src/remote-domains/preview.rs:302`의 `match` arm 타입 불일치(`egui::Response` 대 `()`)였습니다. 메인이 `68a0727b`에서 arm을 블록으로 맞춰 해결했습니다.
- `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview --no-fail-fast` → **64 통과**(기존 57 + preview 7), 실패 0. 새 검사: `미리보기_확장자는_원본_이미지_목록만_허용한다`, `미리보기_요청은_경로_인자와_중복_방지를_지킨다`, `미리보기_응답은_디코드_뒤_텍스처로_저장된다`, `미리보기_읽기_실패와_디코드_실패는_상태를_구분한다`, `미리보기_픽셀_예산과_렌더러_한계를_거절한다`, `미리보기_편집기_강제는_왕복한다`, `미리보기_연결_끊김은_로딩만_버린다`.
- `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview` → exit 0.
- `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview` → exit 0.
- `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` → exit 0.
- `Cargo.lock`(remote-web·browser-probe) 불변. 메인 확인.
- UI·앱 crate를 바꾸지 않아 해당 검사는 생략했습니다.

자동 검사는 host에서 상태·요청·예산·표시 분기까지입니다. 실제 Blob/Image/canvas 디코드는 브라우저에서만 실행되므로 아래 실기 항목으로 남깁니다.

## 5. 브라우저 실기 항목 (사용자)

1. png·jpg·jpeg 각 1개를 열어 탭에 이미지가 원본 비율로 중앙 정렬되고, 창보다 크면 양방향 스크롤되며 1배를 넘겨 확대되지 않는지 확인합니다. 근거: 원본 `image-preview.tsx`, `show_image`.
2. gif를 열어 첫 프레임이 보이는지 확인합니다. 애니메이션 재생은 이 묶음 범위 밖입니다(6절 부채).
3. webp·bmp를 열어 표시되는지 확인합니다.
4. svg를 열어 고유 크기·viewBox가 반영되는지, 텍스트가 있는 SVG의 글꼴이 B3 글꼴 등록 뒤 데스크톱과 같은지 확인합니다. 외부 URL·`<image href>`가 있는 SVG는 canvas `getImageData`가 taint되어 실패할 수 있으므로 실패 표시(파일 이름만)와 원본 `<img>` 동작 차이를 기록합니다.
5. avif를 지원하는 브라우저에서 열어 표시되는지 확인합니다. 미지원 브라우저는 디코드 실패로 파일 이름만 보여야 합니다(원본도 브라우저 지원에 따름).
6. 현재 CSP(`img-src 'self' data: blob:`)가 Blob URL 이미지를 허용하는지, A3의 `script-src 'wasm-unsafe-eval'` 적용 뒤 wasm이 시작되는지 콘솔 위반 없이 확인합니다. I1 자체는 CSP를 바꾸지 않았습니다.
7. 없는 파일·권한 밖 경로·손상된 바이트로 `file_read_raw` 실패와 디코드 실패를 각각 만들어 `preview.notSupported`+파일 이름, 파일 이름만 표시가 나오는지 확인합니다.
8. 원본처럼 탭 메뉴의 "Reopen with"에서 편집기/미리보기를 오가고, 편집기로 연 뒤 다시 미리보기로 돌아오는지 확인합니다.

## 6. 테스트 부채

- GIF·WebP 애니메이션은 첫 프레임만 그립니다. 원본 `<img>`는 애니메이션을 재생하고 데스크톱 native는 `preview_animation`으로 프레임을 재생합니다. I1 범위를 정적 이미지로 두었고, 재생이 필요하면 `HtmlImageElement` 대신 `ImageDecoder`/`ImageBitmap` 경로나 프레임 디코더를 추가해야 합니다.
- 텍스처 캐시는 경로별로 남고 파일 변경·탭 닫기로 무효화하지 않습니다. 예산(128 MiB)을 넘으면 새 디코드를 실패로 표시할 뿐 오래된 항목을 축출하지 않습니다. 원본 react-query의 무효화·데스크톱 `reconcile_previews`에 해당하는 처리는 남은 작업입니다.
- 읽기 실패 화면에 원본 `UnsupportedPreview`의 "Open in External App" 버튼이 없습니다. 버튼은 `system_open_path`(원격 거부)라 원본처럼 오류 toast가 나야 하므로 I2 이후 상태 UI와 함께 넣는 것이 맞습니다.
- SVG 안의 텍스트·내장 래스터·외부 자원은 브라우저 canvas 결과에 의존합니다. 원본 `<img>`와 같은 브라우저 렌더러지만 canvas taint·폰트 준비 시점 차이가 있습니다.
- 자동 검사는 wasm 디코더를 실행하지 않습니다. 브라우저 probe(Rust headless) 도구가 없어(D11) 실기로만 확인합니다.
- 탭 전환 뒤 디코드가 끝나면 다음 `show`에서 반영됩니다. 숨은 탭의 로딩 표시 갱신은 다음 프레임에만 일어납니다.

## 7. 원본과 다르게 둔 점

- 이미지 표시는 브라우저 `<img>` 대신 Blob URL 이미지를 canvas로 읽어 egui 텍스처로 그립니다. 원격 클라이언트가 egui이므로 필요한 변환이고, 색·크기는 canvas RGBA를 그대로 씁니다.
- 디코드 실패 때 문구 없이 파일 이름만 그리는 것은 데스크톱 native `show_preview_tab`의 image 분기와 같습니다. 원본 웹은 `UnsupportedPreview` 문구+외부 열기 버튼입니다.
- I1은 이미지·SVG만 다룹니다. video·audio·HTML은 I2, 시트·발표·HWP는 I3, PDF는 I4/D8입니다.

## 8. 규칙 위반과 메모

- 구현 중 파일 일부를 `sed -i`로 수정해 lane의 "파일 수정은 Edit·Write로만" 규칙을 위반했습니다. 이후 문서 작성은 Edit/Write만 사용했습니다.
- Git 상태 변경·메인 저장소 수정·네트워크·GUI 실행은 하지 않았습니다.
- `#[allow]`·`#[expect]`·`#[ignore]`·검사 기대값 조작은 쓰지 않았습니다.
