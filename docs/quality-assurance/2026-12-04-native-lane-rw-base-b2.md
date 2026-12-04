# rw-base B2 채널

작성일 2026-12-04 · lane rw-base(브랜치 `lane/rw-base`) · 대상 ID `remote-base-2` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 B2 행 · 기준 커밋 37ee3af4.

## 1. 원본 동작 근거

- Tauri의 `Channel`은 메시지마다 `index`를 0부터 증가시키며, `index == nextMessageIndex`일 때만 콜백을 부르고 앞선 index는 `pendingMessages`에 보관합니다. `end`가 현재 index와 같으면 콜백을 정리하고, 아니면 `messageEndIndex`에 기록해 두었다가 모든 메시지를 전달한 뒤 정리합니다(`node_modules/@tauri-apps/api/core.js` 74~114행).
- 원격 shim은 서버 frame의 `chan`·`chanBinary`·`chanEnd`를 `channelId`로 찾은 콜백에 `{message,index}` 또는 `{end:true,index}`로 전달합니다(`src/shared/lib/remote/tauri-internals-shim.ts` 42~56행). 전송 계층은 text frame의 `channelId`·`index`·`message`와 binary frame의 `channelId`·`index`·`buffer`를 그대로 넘깁니다(`src/shared/lib/remote/remote-ws-client.ts` 34~36·80~110행).
- 서버는 채널 인자를 `u32`로 파싱하고(`native/taide-native-app/src/remote-ws.rs` 123~150행 `channel_factory`), 채널 body마다 index를 0부터 증가시켜 보냅니다. 채널 sink가 drop되면 현재 index로 `ChannelEnd`를 보냅니다(같은 파일 108~121행 `ChannelEnd`). 따라서 클라이언트는 같은 id의 frame을 index 순서로 소비자에게 넘기고, End 뒤 구독을 정리해야 합니다.

## 2. 구현

- `native/taide-remote-web/src/channels.rs`(신규 구현 약 370줄, 검사 포함 372줄)
  - `ChannelId`(u32 newtype), `ChannelSubscription`(id와 `__CHANNEL__:<id>` 인자), `ChannelMessage::{Json,Binary}`, `ChannelEvent::{Message{index,message},End{index}}`.
  - `Channels`가 `next_id: Option<u32>`를 1부터 단조 증가시켜 id를 할당합니다. id는 재사용하지 않으며 `u32::MAX` 뒤에는 `open()`이 `None`을 돌려줍니다.
  - 구독별로 `next_index`·`pending: BTreeMap`·`end_index`·`events: VecDeque`·`ended`를 둡니다. `index == next`면 전달하고 연속된 pending을 drain하며, `index > next`면 pending에 보관합니다. 중복·과거 index는 버립니다.
  - `ChannelEnd`는 `next_index`가 end index에 도달할 때까지 기다렸다가 `End`를 큐에 넣고 구독을 종료합니다. 종료 뒤 frame은 받지 않습니다.
  - `disconnect()`는 모든 구독과 대기 frame을 지웁니다. `close()`는 한 구독만 지우고 다른 구독은 유지합니다.
  - `dispatch(Delivery)`는 `ChannelJson`·`ChannelBinary`·`ChannelEnd`만 라우팅하고 `Response`·`Event`에는 `false`를 돌려줍니다.
- `native/taide-remote-web/src/browser-shell.rs`
  - `BrowserShell`이 `Channels`를 소유합니다.
  - `BrowserShell::poll`이 `BrowserEvent::Frame` 가운데 `Delivery::ChannelJson`·`ChannelBinary`·`ChannelEnd`를 `Channels`로 넘기고, 상위 `BrowserEvent` 목록에는 다시 넣지 않습니다. 채널 소비자는 `take_channel`·`drain_channel`로 꺼냅니다.
  - `Disconnected`·`AuthenticationRequired`에서 `channels.disconnect()`를 불러 구독을 정리하고, `dispose()`에서도 정리합니다.
  - 공개 API: `open_channel`, `close_channel`, `is_channel_open`, `take_channel`, `drain_channel`.
- `native/taide-remote-web/src/browser-workbench.rs`
  - 영역 lane이 `BrowserShell`의 채널 API에 접근할 수 있도록 `shell_mut()` 한 줄을 더했습니다. B2 대상 3파일 밖의 최소 변경입니다.
- `native/taide-remote-web/src/browser.rs`는 바꾸지 않았습니다. `BrowserClient`는 이미 `Delivery::Channel*`을 `BrowserEvent::Frame`으로 넘기고, 라우팅은 `BrowserShell::poll`에서 합니다.
- `Cargo.toml`·`Cargo.lock`은 바꾸지 않았습니다.

## 3. 공개 API와 사용 순서

영역 lane(D4 LSP, E3 검색, G2 PTY)은 다음 순서로 씁니다.

1. `let subscription = shell.open_channel().ok_or(...)?;`
2. `invoke(command, json!({"onData": subscription.argument()}))`처럼 `__CHANNEL__:<id>`를 넘깁니다.
3. `shell.drain_channel(subscription.id())`로 `ChannelEvent`를 index 순서대로 소비합니다.
4. 명령을 중단할 때 `shell.close_channel(subscription.id())`를 부릅니다.
5. `shell.is_channel_open(id)`가 `false`면 연결 끊김·End·명시 해제 중 하나입니다. 재연결 뒤에는 새 id로 다시 구독해야 합니다(영역 lane 책임).

`ChannelEvent`는 `Message { index, message: ChannelMessage::{Json,Binary} }`와 `End { index }`입니다. `ChannelSubscription::argument()`가 `REMOTE_CHANNEL_PREFIX`(`crates/taide-remote-wire/src/lib.rs` 5행 `"__CHANNEL__:"`)를 붙여 만들므로 호출부가 접두사를 직접 쓰지 않습니다.

## 4. 검사

실행한 명령과 결과입니다. target-dir은 모두 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`입니다.

1. 실패 먼저: `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --lib channels`
   - exit 101. `error[E0432]: unresolved imports 'super::ChannelEvent', 'super::ChannelMessage', 'super::Channels'`로 컴파일 실패했습니다. 구현 전에 새 5건이 실제로 실패하는 것을 확인한 기록입니다.
2. 같은 명령 통과: exit 0, `5 passed; 0 failed; 4 filtered out`. 새 검사 이름:
   - `채널_id는_중복없이_할당되고_인자는_접두사와_id를_쓴다`
   - `채널_frame은_index_순서대로_전달되고_앞선_index는_기다린다`
   - `채널_end는_남은_frame을_모두_전달한_뒤_구독을_끝낸다`
   - `연결이_끊기면_모든_구독과_대기_frame을_정리하고_id를_재사용하지_않는다`
   - `구독_해제는_대기_frame을_버리고_다른_구독을_유지한다`
3. host 전체: `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`
   - exit 0. lib 9 + 통합 53 = **62 통과**, 실패 0. 기존 B1의 lib 4와 통합 53은 그대로이고, 새 5건이 더해졌습니다.
4. `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>`: exit 0.
5. `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>`: exit 0.
6. `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: **exit 1**. `src/browser-shell.rs` 8행의 import 순서 한 줄만 다릅니다.
   - 현재: `use crate::shell::{mutation_call, ShellState};`
   - 기대: `use crate::shell::{ShellState, mutation_call};`
   - 메인 지시로 코드를 더 수정하지 않아 남겨 두었습니다. 동작 차이는 없고, 한 줄 재정렬로 해소됩니다.

경고는 기존 외부 crate(vendored eframe `homepage`, egui `f32::EPSILON`)와 probe의 기존 remote-web 경고(`Feedback` 필드 4건, `show_keybindings`·`show_feedback` 미사용)뿐입니다.

## 5. 남은 범위와 테스트 부채

- 실제 채널 소비 명령 연결은 D4(LSP)·E3(검색)·G2(PTY)의 몫입니다. B2는 구독·인자·순서·종료·끊김 정리까지입니다.
- `BrowserShell::poll`의 frame 소비와 `disconnect` 호출은 wasm 전용이라 host 단위 검사가 없습니다. host 검사는 `channels::Channels`의 순서·End·끊김 로직을 직접 확인하고, wasm 쪽은 컴파일로만 확인했습니다.
- 브라우저 실기 미확인: 실제 `search_run`·`pty_spawn`/`pty_attach`·`lsp_spawn` 채널 frame이 index 순서로 UI에 반영되는지, 재연결 뒤 구독이 정리되고 영역 lane이 새 id로 다시 구독하는지.
- 중간 index가 유실된 채 `ChannelEnd`가 오면 구독은 그 index를 기다립니다(원본 Tauri `Channel`과 같은 동작). 프레임 유실 시 구독이 남을 수 있고, 연결 끊김 정리가 회수합니다. 전송 계층이 순서를 보존하므로 정상 경로에서는 발생하지 않습니다.
- `BrowserShell::poll`의 `next_reads` 루프에서 `is_open()`이 false가 되면 `channels.disconnect()`를 직접 부르지 않고 다음 poll의 `Disconnected` 이벤트에 의존합니다. `publish`가 wake를 부르므로 다음 poll은 보장되지만, 이 경계의 단위 검사는 없습니다.
- fmt `--check`의 한 줄(4절 6번). 메인 병합 전 재정렬이 필요합니다.

## 6. 원본과 다르게 둔 점

- 원본은 JS 콜백(`Channel.onmessage`)이고 여기서는 Rust pull queue(`take_channel`/`drain_channel`)입니다. index 순서·End 뒤 정리 규칙은 원본 `Channel`과 같습니다.
- 연결 끊김 때 원본 shim은 콜백 registry를 명시적으로 비우지 않지만, B2는 요구사항("연결이 끊기면 구독을 종료하고 자원을 정리한다")에 따라 `disconnect()`로 큐와 구독을 모두 버립니다.
- id는 1부터 단조 증가하고 재사용하지 않습니다. 서버가 `u32`로 파싱하므로 형식은 호환되고, 재사용하지 않아 이전 연결의 늦은 frame이 새 구독에 섞이지 않습니다.
- `browser-workbench.rs`의 `shell_mut()`은 대상 3파일 밖 변경이지만, 영역 lane이 공개 채널 API에 접근하는 데 필요해 최소로 더했습니다.
