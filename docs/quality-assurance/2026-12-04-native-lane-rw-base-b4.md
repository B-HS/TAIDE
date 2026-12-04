# rw-base B4 브라우저 경로

작성일 2026-12-04 · lane rw-base(브랜치 `lane/rw-base`) · 대상 ID `remote-base-4` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 B4 행.

## 1. 원본 동작 근거

- 외부 URL: 원본은 원격 mirror에서 `window.open()`으로 빈 탭을 연 뒤 `opener`를 제거하고 `location.href`로 이동합니다. `window.open(url, target, 'noopener')`는 성공해도 `null`을 돌려주므로 쓰지 않습니다(`src/shared/lib/external-url-opener.ts` 20~60행). 데스크톱은 `system_open_external_url`을 쓰지만 원격 dispatcher는 이 명령을 거부합니다.
- 클립보드 능력: 원본은 `navigator.clipboard.writeText`/`readText`의 존재로 `canCopy`/`canPaste`를 정합니다. LAN 평문 HTTP는 secure context가 아니어서 `navigator.clipboard`가 없고, 터미널 메뉴의 복사·붙여넣기를 비활성화합니다(`src/widgets/terminal-pane/terminal-clipboard-availability.ts` 18~28행).
- 복사 실패: 원본은 `navigator.clipboard.writeText`를 `try`/`catch`로 감싸 동기 예외와 Promise rejection을 모두 잡고, 실패하면 `common.copyFailed` 오류 toast를 띄웁니다. 경로 복사 메뉴는 숨기지 않습니다(`src/shared/lib/copy-text-to-clipboard.ts` 22~30행, 사양 1.5절 9번).
- 재연결: 원본은 재연결 뒤 쿼리를 다시 조회하고, 터미널 재부착·LSP 세션 재시작을 합니다(사양 1.5절 7번). remote-web의 기존 `Connected` 처리도 app_files·files·mirrors·settings·snippets를 다시 조회합니다.
- OS 알림과 성능 기록은 원격에서 하지 않습니다(사양 1.5절 2·3번). B4는 이 두 경로를 추가하지 않았습니다.

## 2. 구현

- `native/taide-remote-web/src/browser-platform.rs`
  - `open_external_url(url)`: http/https만 허용하고, `window.open()`으로 빈 탭을 연 뒤 `opener`를 `null`로 만들고 `location.set_href(url)`로 이동합니다. popup이 차단되어 `null`이 오면 `Err(())`입니다.
  - `clipboard_capability()`: `navigator.clipboard.writeText`와 `readText`의 존재를 `js_sys::Reflect`로 확인해 `ClipboardCapability { can_copy, can_paste }`를 돌려줍니다.
  - `copy_text(text, failed)`: `navigator.clipboard`가 없으면 `Err(())`. `writeText`를 `js_sys::Function::call1`로 호출해 동기 예외를 잡고, 반환된 Promise의 `catch`에 실패 콜백을 붙여 비동기 rejection도 처리합니다. 성공 시에는 아무 toast도 내지 않습니다(원본과 같음).
- `native/taide-remote-web/src/remote-surfaces.rs`
  - `ClipboardCapability`를 추가했습니다.
  - `RemoteActions`에 `toast_error`, `copy_text`, `clipboard_capability`, `open_external_url`을 추가했습니다. 기본 구현은 no-op/성공이라 host 테스트의 fake가 그대로 컴파일됩니다.
  - `ShellIntent::CopyText`는 `remote-domains/shell.rs`의 `State::copy_text`로 넘깁니다.
- `native/taide-remote-web/src/remote-domains/shell.rs`
  - `copy_text`가 `actions.copy_text(text)`를 호출하고, 실패하면 `actions.toast_error(strings.text("common.copyFailed"))`를 부릅니다. 메뉴를 숨기거나 비활성화하지 않습니다(복사 메뉴는 원본처럼 항상 보임).
- `native/taide-remote-web/src/browser-editor.rs`
  - `toast_error`는 기존 `Toasts::error` 경로로 표시합니다.
  - `copy_text`는 `browser_platform::copy_text`를 호출합니다. 동기 실패는 `Err(())`로 반환되어 `State::copy_text`가 `common.copyFailed`를 띄웁니다. 비동기 rejection은 `copy_failures` 카운터에 쌓이고, 다음 `poll`에서 `Feedback::CopyFailed`로 소비되어 `show_feedback`이 locale의 `common.copyFailed` 오류 toast를 그립니다.
  - `clipboard_capability`와 `open_external_url`은 browser-platform에 위임합니다.
  - `reconnect()`를 추가하고 `Connected` 이벤트에서 호출합니다. app_files·files·mirrors·settings 목록·snippets 재조회를 수행합니다. `BrowserWorkbench::reconnect()`도 presentation을 다시 조회합니다.
- `native/taide-remote-web/Cargo.toml`
  - web-sys feature에 `"Clipboard"`를 더했습니다. `Window`·`Location`·`Navigator`는 이미 있었습니다. 새 crate·버전은 넣지 않았고 `Cargo.lock`은 바뀌지 않았습니다(두 `--locked` 검사 통과).

## 3. `ICON_FAMILY`와 무관한 B4 변경

B4는 `editor_find_widget::ICON_FAMILY`를 쓰지 않습니다. B3에서 정리한 `CODICON_FAMILY`와의 차이는 그대로입니다. B4의 `ClipboardCapability`는 `remote-surfaces.rs`에 두어 host 테스트와 wasm 양쪽에서 쓸 수 있게 했습니다.

## 4. 검사

target-dir은 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`입니다.

1. 실패 먼저: `src/remote-surfaces-tests.rs`에 `copy_text_실패는_common_copy_failed_오류_toast를_보인다`와 `Recorder`의 `copy_text`/`toast_error`를 먼저 추가하고 `cargo test ... --lib copyText`를 실행했습니다.
   - exit 101. `error[E0407]: method 'toast_error' is not a member of trait 'RemoteActions'`, `error[E0407]: method 'copy_text' is not a member of trait 'RemoteActions'`로 실패했습니다.
2. 구현 뒤 같은 필터: exit 0, `1 passed; 9 filtered out`. 새 테스트가 `copy_text` 실패 → `common.copyFailed` toast를 확인합니다.
3. host 전체: `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`: exit 0. lib 10 + 통합 53 = **63 통과**, 실패 0. B3의 62에 새 CopyText 테스트 1건이 더해졌습니다.
4. `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>`: exit 0.
5. `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>`: exit 0.
6. `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: exit 0.
7. UI crate·앱 crate를 바꾸지 않아 UI 전체 검사와 앱 lib 필터는 실행하지 않았습니다.

경고는 기존 외부 crate(vendored eframe `homepage`, egui `f32::EPSILON`)와 probe의 기존 remote-web 경고(`Feedback` 필드, `show_keybindings`·`show_feedback` 미사용)뿐입니다.

## 5. 브라우저 실기 항목

현재 환경에서는 브라우저·GUI 실행이 금지되어 있어 아래는 **미확인(실기)**입니다.

1. 외부 URL: 실제 호출 경로가 아직 remote-web UI에 없습니다(터미널 링크는 G2). G2가 `open_external_url`을 연결한 뒤, `https://example.com` 링크를 눌렀을 때 새 탭이 열리고 `opener`가 `null`이며 현재 탭이 이동하지 않는지 확인합니다. popup 차단 시 호출부가 `common.openExternalLinkFailed`를 띄우는지도 확인합니다(현재 호출부 없음).
2. 클립보드 능력: LAN 평문 HTTP에서 `navigator.clipboard`가 없어 `can_copy`·`can_paste`가 false인지, localhost/HTTPS에서는 true인지 확인합니다. 터미널 메뉴는 G2에서 이 값을 소비해 복사·붙여넣기를 비활성화해야 합니다. 현재 remote-web에는 터미널 메뉴가 없어 화면 확인은 G2 몫입니다.
3. `ShellIntent::CopyText`: 프로젝트 레일의 경로 복사 메뉴에서 복사를 실행했을 때 클립보드에 경로가 들어가는지 확인합니다. LAN 평문 HTTP(클립보드 없음)와 권한 거절 상황에서 `common.copyFailed` 오류 toast가 뜨고 메뉴는 그대로 보이는지 확인합니다.
4. 재연결: 서버를 재시작하거나 연결을 끊었다가 다시 붙였을 때 shell·app_files·files·mirrors·settings·snippets가 다시 조회되는지 확인합니다. 터미널 재부착과 LSP 재시작은 G2·D4가 아직 없어 이번 범위 밖입니다.
5. OS 알림·성능 기록이 새로 발생하지 않는지 확인합니다(코드에 추가하지 않았습니다).

## 6. 테스트 부채와 남은 범위

- `browser-platform.rs`는 wasm32 전용이라 host 단위 검사가 없습니다. 공통 검사는 컴파일만 확인하고, 실제 `window.open`·clipboard·Promise rejection은 브라우저 실기로만 확인할 수 있습니다.
- host 테스트는 `RemoteActions::copy_text` 실패 → `common.copyFailed` toast 경로만 확인합니다. `BrowserEditor`의 비동기 rejection → `Feedback::CopyFailed` 경로는 자동 검사가 없습니다.
- 외부 URL 호출부가 아직 없습니다. G2 터미널 링크나 설정의 외부 링크가 `RemoteActions::open_external_url`을 호출해야 실제 동작이 완성됩니다.
- 터미널 메뉴가 아직 remote-web에 없습니다. `clipboard_capability`는 G2가 소비할 API로 남아 있습니다.
- `open_external_url`은 http/https만 허용하지만 same-origin 여부는 호출부가 판단해야 합니다. 원본 `shouldOpenAnchorExternally`의 same-origin 제외는 아직 옮기지 않았습니다.
- 재연결은 BrowserWorkbench/BrowserEditor의 기존 refresh만 호출합니다. 터미널 재부착·LSP 세션 재시작은 G2·D4의 후속입니다.
- `copy_text`는 성공 toast를 내지 않습니다(원본과 같음). 실패만 `common.copyFailed`로 알립니다.
- `writeText`를 `js_sys::Function::call1`로 호출해 동기 예외를 잡습니다. 이 때문에 `web_sys::Clipboard` 타입은 객체 확인에만 쓰고 메서드는 Reflect로 호출합니다. `web-sys` `Clipboard` feature는 capability/type 경로에 사용합니다.
- OS 알림·성능 기록은 구현하지 않았습니다.

## 7. 원본과 다르게 둔 점

- 외부 URL은 `window.open(url, "_blank")` 대신 원본처럼 빈 탭 → `opener` 제거 → `location.href` 순서를 씁니다. popup 차단은 `Err(())`로 돌려줍니다.
- 복사 실패는 동기 예외와 Promise rejection을 모두 잡습니다. 원본 `try`/`catch`와 같은 결과입니다.
- 터미널 메뉴의 실제 비활성화는 G2에서 이 API를 소비할 때 완성됩니다. B4는 능력 판정 API와 복사 경로까지입니다.
- 재연결의 터미널·LSP 부분은 해당 클라이언트가 없어 후속 lane으로 남겼습니다.
