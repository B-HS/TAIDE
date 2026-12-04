# rw-shell C3 상태바·시스템 사용량·zen

작성일 2026-12-04 · lane rw-shell(브랜치 `lane/rw-shell`, 커밋 `851d23af`) · 대상 ID `remote-web-C3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 C3 행.

## 1. 대상과 원본 근거

C3는 상태바의 시스템 사용량 표시·상세 dialog·zen 숨김을 remote-web에 연결하고, 앱 `system-usage-view.rs`의 host 없는 UI를 UI crate로 옮기는 묶음입니다.

| 원본 동작 | 근거 |
| --- | --- |
| 상태바 사용량 버튼 | `src/features/window/status-bar.tsx` 159~173 (Activity 아이콘, `window.systemUsage` CPU/RAM, `window.systemUsageHint` 위 tooltip, 누르면 상세) |
| 사용량 조회 게이트 | `src/widgets/window-chrome/status-bar-content.tsx` 55·150 (`showSystemUsage` 설정이 true일 때만 query·표시) |
| 3초 폴링 | `src/entities/system/system.query.ts` 6~23, `src/shared/constants/system-usage.ts` 1 (`SYSTEM_USAGE_POLL_INTERVAL_MS = 3_000`, `refetchIntervalInBackground: false`) |
| 상세 dialog | `src/widgets/system-usage-modal/system-usage-modal.tsx` 32~50 (App/Terminal/Lsp/Agent/Other 순서, 프로세스·CPU·메모리 열, 빈 목록 문구) |
| 명령 | `src/entities/system/system.ipc.ts` 5·7 (`system_usage_get`·`system_usage_breakdown`) |
| zen | `zen_hide_status_bar` 설정이 true이고 zen이면 상태바 전체를 숨김 |

## 2. 구현

### 2.1 UI crate로 이동

- `native/taide-native-app/src/system-usage-view.rs`의 순수 UI를 `native/taide-native-ui/src/system-usage-view.rs`로 옮겼습니다. `Appearance`·`Icon`·`summary_text`·`show_status`·`show_prepared_status`·`show_detail`·그룹/열 상수와 SVG 아이콘 로더가 UI 경로로 갔고, `include_bytes!("../../taide-native-app/resources/status/activity.svg")`로 기존 자산을 그대로 씁니다.
- 앱 `system-usage-view.rs`는 `Appearance`·`Icon`·`show_detail`·`show_prepared_status`를 re-export하는 shim입니다. 앱 테스트 `system-usage-view-tests.rs`는 수정하지 않고, shim의 `#[cfg(test)]` re-export(`egui`·`ResolvedLocale`·`SystemUsage`·`SystemUsageProcessKind`·`Tokens`·`ICON_SIZE`·`GROUPS`·`MAX_WIDTH`·`BORDER`·`HEIGHT_RATIO`·`summary_text`·`show_status`·`BYTES_PER_MEBIBYTE`)로 `use super::*`가 컴파일됩니다. UI 쪽은 테스트가 쓰는 `Appearance` 필드와 `Icon.texture`를 공개했습니다.
- `lib.rs`에 `system_usage_view`를 알파벳 위치(`surfaces` 뒤, `tab-drag` 앞)에 등록했습니다.

### 2.2 remote-web 연결

- `RemoteActions`에 `request_system_usage(breakdown)`, `system_usage()`, `system_usage_processes()` 기본 메서드를 더했습니다. `BrowserEditor`가 `system_usage_get`/`system_usage_breakdown`을 보내고, pending seq를 `BTreeMap<u32, bool>`로 추적해 응답 JSON을 `SystemUsage`/`Vec<SystemUsageProcess>`로 해석합니다. 서버 거부 응답은 오류 toast(`Feedback::Ipc`)가 되고, invoke 자체가 실패해도 같은 경로로 toast를 띄웁니다.
- `remote-domains/shell.rs`의 `State`가 3초 폴링을 소유합니다. `prepare_status_bar`가 `context.input.time`을 읽어 마지막 요청에서 3초가 지났을 때만 `system_usage_get`을 보내고, 아이콘 texture를 준비합니다. 상세 dialog가 열려 있으면 `system_usage_breakdown`을 요청합니다.
- `ShellSurfaces::status_bar`가 `show_prepared_status`로 Activity 아이콘·`window.systemUsage` 요약·`window.systemUsageHint` tooltip을 그리고 클릭 여부를 `StatusOutput = bool`로 돌려줍니다. `apply_status_bar`가 클릭을 받으면 상세 dialog를 열고 breakdown을 요청합니다. `show_dialogs`가 `show_detail`을 매 프레임 그려 닫힘을 반영합니다.
- zen 숨김은 `NativeShell`의 기존 `zen && snapshot.hide_status_in_zen` 게이트를 그대로 씁니다. remote의 snapshot은 `settings.zen_hide_status_bar`를 반영하므로 zen에서 `status_bar` 자체가 그려지지 않습니다.
- 상태바 배경·구분선·위치는 `NativeShell`이 그리고, C3는 그 안의 사용량 표시만 채웁니다.

## 3. 검사

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir ...` | exit 0 |
| 앱 `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --features inspection --locked --offline --target-dir ...` | exit 0 |
| UI `cargo test ... --features native-host,inspection --lib` | 391 통과, 실패 0 |
| 앱 `cargo test ... --features inspection --lib -- system_usage --test-threads=2` | 3 통과, 실패 0 (`system-usage-tests.rs` 2 + `system-usage-view-tests.rs` 1) |
| remote-web `cargo test ... --features inspection` | lib 9 + 통합 53 = 62 통과, 실패 0 |
| remote-web wasm `cargo check ... --target wasm32-unknown-unknown --lib --features web-entry` | exit 0 |
| UI·앱·remote-web `cargo fmt -- --check` | 세 crate 모두 exit 0 |

UI 전체 통합의 `snippet-parser` 5건은 worktree에 `node_modules`가 없어 실패하는 기존 제약이며 이번 변경과 무관합니다. 메인이 병합 때 `node_modules`가 있는 트리에서 실행합니다.

## 4. 브라우저 실기

- 실제 페이지 상태바에 Activity 아이콘과 `CPU n% · RAM nMB` 요약이 뜨고, 3초마다 갱신되는지.
- 요약을 누르면 상세 dialog가 열리고 App/Terminal/Lsp/Agent/Other 순서·프로세스/CPU/메모리 열·빈 목록 문구가 원본과 같은지, 닫기(X·Escape)가 되는지.
- zen 모드에서 `zen_hide_status_bar`가 true일 때 상태바 전체가 사라지는지.
- 서버가 `system_usage_get`/`breakdown`을 거부할 때 오류 toast가 뜨는지, 연결이 끊긴 동안 폴링이 오류 toast를 반복하지 않는지.
- 실제 CPU·메모리 수치와 아이콘 픽셀.

## 5. 원본과 다른 점과 테스트 부채

- 원본과 같이 `show_system_usage` 설정이 false이면 상태바 사용량 요약·3초 폴링·상세 dialog를 모두 숨깁니다. `BrowserEditor`가 설정을 읽어 `prepare_status_bar`에 넘기고, false이면 `detail_open`도 닫습니다.
- 원본 react-query는 탭이 백그라운드일 때 refetch하지 않습니다(`refetchIntervalInBackground: false`). remote는 `context.input.time` 기반 3초 폴링이라 브라우저 탭이 백그라운드일 때의 중단을 별도로 판정하지 않습니다(이번 범위 밖).
- 연결 끊김 시 `pending_system_usage`를 비우지 않습니다. 재연결 뒤 seq가 재사용되면 늦은 응답이 새 요청으로 오인될 수 있습니다(이번 범위 밖).
- 연결이 끊긴 동안 `prepare_status_bar`가 3초마다 invoke를 시도해 오류 toast가 반복될 수 있습니다. 원본 query는 한 번 실패하면 재시도 정책을 따릅니다(이번 범위 밖).
- 상태바에는 사용량만 있습니다. Problems·커서 위치·글꼴 크기 등 나머지 상태바 항목은 다른 묶음입니다.
- 상세 dialog의 프로세스 목록은 열려 있는 동안 3초마다 breakdown을 다시 요청합니다. 원본도 `enabled: open` query를 3초 간격으로 돌리므로 같습니다.
- `Appearance` 필드와 `Icon.texture`를 테스트 재사용을 위해 `pub`으로 넓혔습니다. 앱 shim은 테스트에서만 이 이름들을 re-export합니다.
- 브라우저 실기 항목은 자동 검사로 대신하지 않았습니다(D11).
