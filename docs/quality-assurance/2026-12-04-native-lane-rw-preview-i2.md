# rw-preview I2 video·audio·HTML 미리보기

작성일 2026-12-04 · lane rw-preview(브랜치 `lane/rw-preview`) · 대상 ID `remote-web-I2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 I2 행 · 구현 커밋 `9ffe7781`(메인 커밋).

## 1. 범위

- 완료 조건은 "DOM 요소 또는 iframe을 canvas 위에 겹치고 `/__taide/file`을 씀"입니다. 원본 TS `preview-pane.tsx`처럼 video·audio는 `/__taide/file?path=` URL로, HTML은 `file_read_raw` 바이트를 문서로 만들어 sandbox iframe srcdoc으로 표시합니다.
- 바꾼 파일은 `native/taide-remote-web/src/remote-domains/preview.rs`(본체), `src/browser-editor.rs`(미리보기 탭 배선), `src/canvas.rs`(`finish_frame` 호출), `src/remote-preview-tests.rs`(host 검사), `Cargo.toml`(web-sys feature)입니다.
- 새 crate·새 외부 의존은 없습니다. web-sys feature `Node`·`DomRect`만 더했고 `Cargo.lock`(remote-web·browser-probe)은 불변입니다. `git show --stat 9ffe7781`의 변경 파일 5개에 lock이 없습니다.
- 데스크톱 앱·UI·model crate는 바꾸지 않았으므로 UI/앱 검사는 생략했습니다(사양 공통 검사의 "바꾼 crate" 조건).

## 2. 원본 근거

- `src/shared/lib/preview-kind.ts`의 `PREVIEW_KIND_BY_EXTENSION`: video는 mp4·webm·mov·m4v, audio는 mp3·wav·flac·m4a·ogg, html은 html·htm입니다. image는 png·jpg·jpeg·gif·webp·bmp·svg·avif입니다(I1 범위).
- `src/widgets/preview-pane/preview-pane.tsx` 51~68행: `needsRawBytes`는 image·pdf·spreadsheet·presentation·hwp·html이고, 61~62행 video·audio는 `convertFileSrc(path)`를 그대로 `<VideoPreview src>`·`<AudioPreview src>`에 넘깁니다. 68행 html은 `file_read_raw` 바이트를 읽어 `hierarchicalAssetUrl(convertFileSrc(path), window.location.href)`를 `sourceUrl`로 `htmlPreviewDocument`에 넘깁니다.
- `src/shared/lib/remote/tauri-internals-shim.ts` 95행: 원격의 `convertFileSrc`는 `/__taide/file?path=${encodeURIComponent(path)}`입니다.
- `src/shared/lib/html-preview-document.ts`: `DOMParser`로 HTML을 파싱하고, 기존 `<base>`를 모두 제거한 뒤 첫 `base[href]` 또는 `.`을 `sourceUrl` 기준으로 해석한 절대 URL로 `<base href>`를 만들고, `script-src 'none'; object-src 'none'; frame-src 'none'; form-action 'none'` CSP meta를 head 맨 앞에 넣어 `<!doctype html>` + 직렬화 결과를 돌려줍니다.
- `src/features/preview/html-preview.tsx`: `iframe srcDoc={document} title={fileName} sandbox='allow-same-origin'`이며 `bg-editor-background h-full w-full border-0`입니다.
- `src/features/preview/video-preview.tsx`: `bg-editor-background` 컨테이너, `h-full w-full`, 중앙 정렬 `p-4`, `<video controls className='max-h-full max-w-full'>`.
- `src/features/preview/audio-preview.tsx`: 중앙 정렬 세로 컬럼, 음악 아이콘(`size-10` = 40px, `text-app-sidebar-icon-default`), 파일명(`max-w-md truncate text-sm`), `<audio controls className='w-full max-w-md'>`.
- 데스크톱 대응 구현 `native/taide-native-app/src/preview_web_media.rs`의 `VIDEO_TEMPLATE`·`AUDIO_TEMPLATE`·`STYLES`가 같은 DOM 구조(여백 16px, 아이콘 40px, 파일명/오디오 최대 448px, 테마 배경·전경·muted)를 이미 씁니다. I2 overlay의 CSS는 이 값을 따랐습니다.

## 3. 구현

### 3.1 분류와 URL (`preview.rs`)

- `PreviewKind { Image, Video, Audio, Html }`와 `preview_kind(path)`를 더했습니다. `can_preview`는 이제 `preview_kind(path).is_some()`이며, 원본 `PREVIEW_KIND_BY_EXTENSION`과 같은 확장자만 허용합니다. 대소문자는 무시하고 `mime_type`은 image 전용 그대로입니다.
- `encode_uri_component`는 JS `encodeURIComponent`와 같은 허용 문자(`A-Za-z0-9-_.!~*'()`) 외 바이트를 `%XX`(대문자 hex)로 인코딩합니다.
- `file_url(path)`는 video·audio의 src로 쓰는 `/__taide/file?path=<encodeURIComponent(전체 경로)>`입니다. 전체 경로의 `/`도 `%2F`로 인코딩됩니다(원본 `convertFileSrc`).
- `hierarchical_file_url(path)`는 HTML 문서의 source URL이자 base 후보로 쓰는 `/__taide/file/<segment>/<...>`입니다. `path.split('/')`마다 `encodeURIComponent`하고 `/`로 다시 이어 붙이므로 절대 경로는 원본과 같이 `/__taide/file//Users/...`(이중 슬래시)가 됩니다. wasm에서는 `preview_source_url`이 `window.location.origin()`을 앞에 붙여 절대 URL로 만들고, host 검사에서는 같은 경로를 상대 URL로 씁니다.
- `html_preview_document(source, source_url)`는 (1) 선두 UTF-8 BOM(`\u{feff}`)을 제거하고, (2) 선두 `<!doctype ...>`를 제거하며, (3) `<base ...>` 요소를 모두 제거하면서 첫 `href` 값을 보관하고, (4) 그 href가 있으면 `resolve_url(existing, source_url)`로 해석해 유지하며, 없으면 `source_url`을 base로 씁니다. 해석은 wasm에서 `web_sys::Url::new_with_base`, host에서 같은 의미의 순수 `join_url`(절대 URL 그대로, root-relative/상대 경로 join, `.`/`..` 정규화)을 씁니다. (5) `<head>`가 있으면 그 여는 태그 뒤에, 없으면 `<html>` 뒤에 `<head>`를 만들어, 둘 다 없으면 문서 앞에 `<head>`를 만들어 CSP meta와 base를 넣고, (6) `<!doctype html>`을 붙입니다. base href는 `&`·`"`·`<`·`>`를 이스케이프합니다.
- HTML 응답은 `String::from_utf8_lossy`로 디코드합니다(원본 `TextDecoder`의 UTF-8 replacement와 같은 의도). 문서는 `Entry::Document(String)`으로 경로별 캐시합니다.

### 3.2 상태와 탭 배선

- `State::begin`은 image·html만 `file_read_raw` 요청을 만듭니다. video·audio는 `begin`이 `None`을 돌려 raw 바이트를 읽지 않습니다. 경로별 마지막으로 본 `cumulative_pass_nr`을 기록해, 실패(`Entry::Failed`)한 경로가 한 pass 이상 보이지 않다가 다시 나타나면(탭 닫기/재열기) 실패 항목을 지우고 다시 요청합니다. 같은 pass에서 두 pane이 같은 경로를 그리는 경우는 재요청하지 않습니다.
- `State::response`는 추적한 HTML seq의 `Binary`를 base가 든 문서로 바꿔 `Entry::Document`에 넣고 decode job을 만들지 않습니다. image는 I1 그대로 Blob→`HtmlImageElement`→canvas 2D→egui texture입니다.
- `BrowserEditor::show_tab`은 `pane/tab` id를 overlay key로 만들고, `PresentationState::shell_colors()`의 `editor_background`를 overlay 배경으로 넘깁니다. 배경을 못 읽으면 `ui.visuals().extreme_bg_color`를 씁니다. `begin` → `show` → 필요할 때만 `file_read_raw` invoke 순서는 I1과 같습니다.
- `State::show`는 image·video·audio·html을 나눠 그립니다. HTML은 로딩 동안 스피너(`common.loading`), 읽기 실패는 `preview.notSupported`+파일명, decode 실패는 파일명만, 문서가 준비되면 iframe overlay입니다.

### 3.3 DOM overlay (`media_overlay`, wasm32 전용)

- `thread_local`에 `Layer { root, entries }`를 둡니다. root는 `<div data-taide-preview-overlay="layer">`이고 `position:fixed; pointer-events:none; overflow:hidden; z-index:1`입니다. 매 프레임 `#root` canvas의 `getBoundingClientRect()` 값으로 root의 left/top/width/height를 맞춥니다.
- entry는 `pane/tab` key별로 하나입니다. key가 같고 path·kind가 바뀌면 기존 DOM을 제거하고 새로 만듭니다. 다른 탭으로 전환하거나 미리보기가 아닌 탭을 그리면 그 key는 이번 pass에 보이지 않으므로 `finish_frame`이 제거합니다.
- video: 컨테이너 div(여백 16px, 중앙 정렬, 배경 editor background, `pointer-events:none`) 안에 `<video controls preload="metadata" src="/__taide/file?path=...">`(`pointer-events:auto; max-width/height:100%`)를 둡니다.
- audio: 같은 컨테이너에 SVG 음악 아이콘(`create_element_ns`로 SVG namespace, 40px, muted 색), 파일명 `<span>`(14px/20px, 최대 448px, ellipsis), `<audio controls preload="metadata" src=...>`(최대 448px)를 세로로 둡니다. 폰트 스택과 user-select는 데스크톱 `STYLES`와 같습니다.
- html: 컨테이너 대신 `<iframe sandbox="allow-same-origin" title="<파일명>">`를 만들고, 문서가 처음 준비될 때 `srcdoc`을 설정합니다. iframe은 영역을 채우고 `pointer-events:auto`, 배경은 editor background입니다.
- 좌표: `overlay_rect(rect, zoom)`가 egui point를 CSS px로 바꿉니다(`min.x*zoom`, `min.y*zoom`, `width*zoom`, `height*zoom`). eframe web의 `canvas_size_in_points`가 `canvas.width/(zoom_factor*devicePixelRatio)`이므로 point*zoom이 CSS px와 같습니다. root가 canvas 좌상단에 고정되므로 entry는 root 기준 좌표만 씁니다.
- 생명주기: `CanvasApp::ui`가 `contents.show`/`show_close` 뒤에 `remote_preview::finish_frame(ui.ctx())`를 부릅니다. `BrowserApplication::update` 오류로 `CanvasApp::ui`가 early return하는 경로에서도 `finish_frame`을 먼저 호출합니다. `finish_frame`은 `Context::cumulative_pass_nr()`과 entry의 `seen`을 비교해 이번 pass에 그리지 않은 entry의 DOM을 제거합니다. 탭 전환·닫기·close dialog·연결 끊김 뒤 다음 pass에서 정리됩니다.
- overlay가 없거나 canvas를 못 찾으면 조용히 그리지 않습니다. DOM 생성 실패도 `Option`으로 끝나고 egui 상태는 바뀌지 않습니다.

### 3.4 Cargo

- `native/taide-remote-web/Cargo.toml`의 wasm32 `web-sys` feature에 `Node`(append/remove/text content)와 `DomRect`(`get_bounding_client_rect`)를 더했습니다. 기존 `Element`·`Document`로 div·video·audio·iframe·span을 만들고, SVG만 `create_element_ns`를 씁니다.
- feature는 lock에 기록되지 않습니다. `Cargo.lock` 두 개 모두 불변입니다.

## 4. 검사

메인이 `9ffe7781`에서 실행한 뒤 리뷰 수정본에서 다시 확인한 결과입니다.

- `cargo test --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/rw-preview/native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-preview --no-fail-fast` → **18개 test result 합계 73 통과**(기존 64 + 신규 9), 실패 0.
  - 신규: `미리보기_url은_원본_변환규칙대로_경로를_인코딩한다`, `html_미리보기_문서는_base와_csp를_head에_넣는다`, `html_미리보기_base는_기존_base를_source_url_기준으로_해석한다`, `html_미리보기_문서는_utf8_bom을_doctype_앞에서_제거한다`, `html_미리보기_문서는_head가_없으면_만들고_url을_이스케이프한다`, `html_미리보기_응답은_바이트를_base가_든_문서로_저장한다`, `영상과_오디오_미리보기는_raw요청없이_표시한다`, `미리보기_겹침_좌표는_zoom을_따른다`, `미리보기_실패는_탭이_닫혔다_다시_열리면_다시_요청한다`.
  - 기존 `미리보기_확장자는_원본_이미지_목록만_허용한다`는 I2 분류를 반영해 `미리보기_확장자는_원본_미리보기_목록만_허용한다`로 이름과 기대값을 넓혔습니다(이미지 8종 + video 4 + audio 5 + html 2 허용, pdf·시트·발표·hwp 거절).
- `cargo check --quiet --manifest-path .../native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir ...` → exit 0. overlay·iframe·media DOM 코드가 wasm에서 컴파일됩니다.
- `cargo check --quiet --manifest-path .../native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir ...` → exit 0.
- `cargo fmt --manifest-path .../native/taide-remote-web/Cargo.toml -- --check` → exit 0.
- `Cargo.lock`(remote-web·browser-probe) 불변. `git show --stat 9ffe7781`에 lock이 없습니다.
- UI·앱 crate를 바꾸지 않아 해당 검사는 생략했습니다.

이번 묶음은 도구 단계 제한으로 "실패 검사 → 구현" 순서를 실행하지 못했습니다. 새 host 검사는 구현과 함께 처음 통과했고, 실패 출력 기록이 없습니다. 자동 검사는 분류·URL·HTML 문서·상태·좌표 계산까지이며 DOM 생성·재생·iframe 로드는 브라우저에서만 실행되므로 아래 실기 항목으로 남깁니다.

## 5. 브라우저 실기 항목 (사용자)

1. mp4·webm·mov·m4v를 각각 열어 컨트롤로 재생·일시정지·seek되고, 큰 파일에서 Range 요청이 동작하며(서버 `file_range`), 로그인 cookie가 유지되는지 확인합니다. 근거: 원본 `video-preview.tsx`, `tauri-internals-shim.ts:95`, 서버 `/__taide/file` route.
2. mp3·wav·flac·m4a·ogg를 열어 아이콘·파일명·오디오 컨트롤이 세로 중앙에 448px 안으로 보이고 재생되는지 확인합니다. 브라우저별 codec 지원 차이는 원본과 같습니다.
3. html·htm을 열어 iframe이 영역을 채우고, 문서 안의 상대 이미지·CSS가 `/__taide/file/<경로>` base로 해석되는지 확인합니다. CSP meta가 script·object·frame·form을 막고, iframe sandbox가 script를 막는지 콘솔에서 확인합니다.
4. overlay 좌표: 창 resize, devicePixelRatio 2 이상, 브라우저 확대/축소, split pane 경계 이동, 탭 전환 뒤 video/audio/iframe이 미리보기 영역과 어긋나지 않는지 확인합니다. 근거: `overlay_rect`, canvas bounding rect.
5. 모달 가림: 키바인딩 편집기·명령 팔레트·context menu·toast가 미리보기 영역과 겹칠 때 DOM overlay가 egui 위에 남는지 확인합니다. 탭 닫기 확인 dialog는 `show_close` 경로에서 `finish_frame`이 overlay를 제거해야 합니다.
6. 재생 중 연결 끊김·재연결, 파일 삭제·권한 밖 경로(403)·없는 경로(404)에서 video/audio가 어떤 기본 오류 UI를 보이는지 확인합니다(현재 egui 오류 문구 없음, 6절 부채).
7. 부모 CSP `frame-src 'self' blob:` 아래에서 srcdoc iframe이 로드되는지 확인합니다(A3의 `'wasm-unsafe-eval'` 적용 전후 모두). 원본도 같은 srcdoc 방식을 씁니다.
8. `pointer-events`: video/audio 컨트롤은 클릭되고, 컨테이너 여백 클릭은 canvas로 가 pane focus가 되는지, iframe 내부 클릭은 iframe이 소비하는지 확인합니다.

## 6. 테스트 부채

- DOM overlay는 host 검사로 실행할 수 없습니다. `overlay_rect`·분류·URL·HTML 문서 문자열만 자동 검사하고, DOM 생성·`srcdoc` 로드·미디어 재생은 브라우저 실기입니다(D11).
- HTML 문서 조립은 `DOMParser`가 아니라 문자열 스캔입니다. `<base`·`<head`·`<html`·`<!doctype`가 script/comment 문자열 안에 있으면 잘못 건드릴 수 있고, DOMParser의 태그 정규화·암묵적 html/head/body 생성은 하지 않습니다.
- host의 `join_url`은 테스트한 절대 URL·root-relative·상대 경로·`.`/`..` 형태를 다루지만 전체 RFC 3986 해석기는 아닙니다. wasm은 `web_sys::Url::new_with_base`를 우선 쓰고 실패할 때만 `join_url`로 떨어집니다.
- HTML 문서 캐시는 경로별로 남고 파일 변경·탭 닫기로 무효화하지 않습니다. video/audio도 탭을 닫으면 DOM이 제거되지만, 같은 파일을 다시 열면 처음부터 로드합니다.
- video/audio 로딩·실패 상태를 egui로 표시하지 않습니다. 원본 `<video>`/`<audio>`도 브라우저 기본 UI만 쓰지만, 403/404에서 사용자 문구가 없습니다.
- HTML 읽기 실패는 `preview.notSupported`+파일명만 보이고 원본 `UnsupportedPreview`의 "Open in External App" 버튼이 없습니다. 그 버튼은 `system_open_path`(원격 거부)라 오류 toast가 나야 하므로 후속 상태 UI에서 다룹니다.
- 테마가 바뀌면 컨테이너 배경·전경은 매 프레임 갱신되지만 audio 아이콘 색은 생성 시 값으로 남습니다.
- overlay는 egui canvas 위 DOM이라 egui 모달·팝업·toast가 미리보기 영역과 겹치면 DOM 뒤에 가립니다. close dialog만 `finish_frame`으로 제거됩니다. 데스크톱 WKWebView처럼 모든 overlay·popup·drag 중에 숨기는 처리는 없습니다.
- `finish_frame`은 다음 egui pass가 있어야 제거합니다. 탭 닫기·전환은 repaint를 유발하지만, repaint 없는 외부 상태 변화가 있으면 DOM이 한 프레임 더 남을 수 있습니다.
- 같은 파일을 두 pane/tab에서 동시에 열면 각 key가 별도 `<video>`/`<audio>`를 만들어 독립 재생됩니다. 원본도 pane마다 별도 요소이므로 동작은 같지만 리소스는 중복됩니다.

## 7. 원본과 다르게 둔 점

- HTML 문서는 `DOMParser` 직렬화 대신 문자열 조립입니다. `<!doctype html>` 접두, head 선두 CSP→base 순서, 기존 base href 해석(wasm은 `web_sys::Url::new_with_base`로 절대 URL), BOM 제거, UTF-8 lossy 디코드는 원본과 같습니다.
- video/audio는 원본 React 컴포넌트 대신 같은 DOM 구조를 wasm에서 직접 만들고 canvas 위 fixed layer에 겹칩니다. 여백·아이콘 크기·최대 너비·색은 데스크톱 `preview_web_media.rs`의 template과 원본 className을 따랐습니다.
- HTML 로딩 중에는 원본의 빈 `bg-editor-background` 대신 기존 I1과 같은 스피너(`common.loading`)를 보여 줍니다.
- `can_preview`가 video·audio·html까지 포함하므로 ReopenWith의 편집기/미리보기 전환도 이 확장자에 적용됩니다(원본 preview kind와 같은 범위).

## 8. 규칙 위반과 메모

- 코드·문서 수정은 Edit/Write만 사용했습니다. Git 상태 변경·메인 저장소 수정·네트워크·GUI 실행은 하지 않았습니다.
- `#[allow]`·`#[expect]`·`#[ignore]`·검사 기대값 조작은 쓰지 않았습니다. `create_entry`/`Layer::sync` 인자는 `Placement` 구조체로 묶어 clippy 인자 수 제한을 피했습니다.
- 리뷰 지적 수정(2026-12-04): 기존 `<base href>`를 `new URL(existingBase, sourceUrl)` 의미로 해석(wasm `web_sys::Url::new_with_base`, host `join_url`), BOM 제거, `Entry::Failed` 탭 재열기 재요청, canvas 오류 early return의 `finish_frame` 호출을 반영했습니다. host 73, wasm web-entry check, probe `--locked`, fmt를 다시 통과했습니다.
- 도구 단계 제한으로 마지막 host 검사 재실행과 QA 초안 작성이 중단됐고, 메인이 `9ffe7781`로 커밋한 뒤 이 문서를 작성했습니다. 리뷰 수정본의 검사 수치는 이번 작업에서 다시 실행한 값입니다.
