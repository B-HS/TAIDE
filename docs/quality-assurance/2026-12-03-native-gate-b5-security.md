# 배치 31-B5: 보안 검토

> 작성일: 2026-12-03 · lane `gate-b5`(묶음 `security-review`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/gate-b5`) · 대상 ID: 31-B5
> 근거: `docs/handoff/native-completion/20-gates-31-33.md` 31-B5 절(절차 1~5), `docs/quality-assurance/2026-09-23-rust-native-parity-plan.md` 10절·11절 "unsafe·FFI 경계와 parser attack surface 보안 검토", lane 지시의 메인 채택 결정 1~6.
> 기능 변화가 없는 출시 전 게이트라 기능표 행은 바꾸지 않았습니다.

## 1. 결론

- parity plan 10절 가운데 31-B5 몫인 4~9번째 항목(1~3번째는 31-B7 몫)마다 지금 있는 검사를 찾아 2절 표로 묶었습니다. 검사가 없는 항목은 없었고, "파일 권한"이 공용 함수 단위 검사뿐이라 native 저장 경로의 검사 1건을 더했습니다(2.1). 표의 검사 가운데 이 lane에서 실행한 것은 모두 통과했습니다(9절). 실행 열이 "B2"인 Tauri Phase 0 허용·거부 표, IDE·remote fixture 검사(`src-tauri/tests`)는 이 lane에서 다시 돌리지 않았으므로 이 lane의 통과 근거로 세지 않습니다.
- 31-B5 상태는 partial입니다. 20 문서 완료 기준("10절 모든 항목에 현재 검사 근거가 있고 통과")에 대해 이 lane이 채운 것은 4~9번째 항목과 7개 fork 대조까지입니다. 남은 것: 1~3번째 항목(31-B7), rhwp 상류 대조(네트워크), 취약점 DB 대조(P11).
- vendored fork 7개를 cargo registry 캐시의 같은 버전 `.crate`와 바이트로 다시 대조했습니다. TAIDE가 바꾸거나 더한 `.rs` 파일에 새 `unsafe`는 0건입니다. 출처 문서와 다른 점 4가지(egui 변경 2파일·문서 이미지, eframe의 붙여넣기 feature와 끝 줄바꿈 22파일, vte `params.rs`, wry `.cargo-ok`)를 각 출처 문서에 고쳐 적었고, `native/vendor/README.md` 표에 "상류 대조일" 열을 더했습니다. rhwp는 상류 소스가 로컬에 없어 대조하지 못했습니다(3절).
- `log::` 호출과 파일·stderr 로그를 검토했고 토큰·비밀번호·쿠키·경로 외 개인정보를 쓰는 곳을 찾지 못했습니다. 고친 코드는 없습니다(4절).
- Keychain 서비스명은 2026-12-01 shell-15 결정대로 구현돼 있습니다(5절).
- 실제 결함: 코드 결함은 찾지 못했습니다. rhwp 상류 코드의 `static mut` 지연 초기화 경쟁은 지금 앱 경로에서 일어나지 않아 고치지 않고 기록했습니다(3.3, 10절).

## 2. parity plan 10절 항목별 검사

게이트 열: "게이트 app"은 `docs/utils/2026-11-03-native-merge-gate.sh`의 앱 전체 단계(lib와 `tests/*.rs`), "게이트 shared"는 같은 script의 `-p taide-infra -p taide-file -p taide-git` 단계, "루트"는 31-B2 4절의 루트 workspace `cargo test --workspace`입니다. 실행 열의 "통과"는 9절의 이 lane 실행, "B2"는 이 lane에서 다시 돌리지 않고 `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`의 2026-12-03 통과 기록을 근거로 한 것입니다. 검사 이름은 모두 `rg -n "fn <이름>"`으로 지금 있는 것을 확인했습니다.

| 항목 | 검사(파일) | 게이트 | 실행 |
| --- | --- | --- | --- |
| 1~3. 데이터 디렉터리·future schema·hot-exit | 31-B7(gate-b7 lane) 범위 | - | - |
| 4. root guard | `루트_밖_경로는_거부된다`, `루트_밖_경로_거부는_forbidden_이지_invalid_argument_가_아니다`, `경로_탈출_시도는_안전_컴포넌트에서_거부된다`(`crates/taide-infra/src/root_guard.rs`) | 게이트 shared, 루트 | 통과 |
| 4. root guard(앱 경로) | `실제_app_welcome_파일_열기는_root_밖_선택을_원본_오류_toast로_거절하고_root_안_파일은_그_pane에_연다`(`src/application-project-rail-tests.rs`), `외부_열기_대상은_root_밖이면_활성_프로젝트_없으면_첫_프로젝트다`(`src/external-open-tests.rs`) | 게이트 app | 통과 |
| 4. symlink | `루트_밖을_가리키는_심링크는_루트_안에_있어도_거부된다`(`root_guard.rs`), `native_save는_retarget된_symlink에_이전_문서의_초안을_쓰지_않는다`(`tests/host.rs`), `web_anchor는_root_component_교체_symlink와_fifo를_거절한다`(`src/preview_web_file.rs`) | 게이트 shared·app | 통과 |
| 4. 외부 파일 인가 | `cli_로_연_루트_밖_경로는_프로젝트_없이_허용되고_나머지는_여전히_거부된다`(`root_guard.rs`), `실행_인자는_data_dir_뒤의_경로와_wait_marker를_외부_열기_요청으로_읽는다`(`src/external-open-tests.rs`) | 게이트 shared·app | 통과 |
| 4. 파일 권한 | `write_atomic_preserving_mode_은_기존_실행_비트를_유지한다`, `write_private_atomic_은_소유자_전용_권한으로_기록한다`(`crates/taide-infra/src/persist.rs`), 새 `실제_저장은_기존_파일의_실행_권한_비트를_그대로_둔다`(`tests/save.rs`), `유닉스에서_퍼미션이_0600_0700이다`(`crates/taide-ide/src/lockfile.rs`) | 게이트 shared·app, 루트 | 통과 |
| 5. keyring 서비스·계정 namespace | `data_dir가_없는_실행은_주입한_제품_경로와_tauri_keychain_서비스를_쓰고_cli_인자를_그대로_중계한다`, `data_dir_실행은_격리_경로와_격리_keychain_서비스를_유지하고_제품_경로를_묻지_않는다`(`src/bootstrap-launch-tests.rs`), `계정_열거값은_서로_다른_키_문자열로_매핑된다`, `계정별로_값이_독립적으로_저장된다`(`crates/taide-infra/src/secret.rs`) | 게이트 app·shared, 루트 | 통과 |
| 5. secret·token·PII 로그 비노출 | `crates/taide-infra/src/redact.rs` 검사 20개(발급자별 자격증명, URL 비밀번호, Bearer, `key=value`, 단어 중간 오탐 방지 등), `재시작상한_정지epoch_없는session과_stderr_masking은_원본정책을_유지한다`(`src/lsp-process-tests.rs`), `실패한_git_명령의_stderr는_message와_detail_양쪽에서_마스킹된다`(`crates/taide-git/src/service.rs`), `알림_제목과_본문의_자격증명은_마스킹된다`(`crates/taide-runtime/src/notification_actions.rs`), `파일_로그는_제품_실행이면_tauri_app_log_dir이고_data_dir_실행이면_그_디렉터리_아래이며_제품_경로를_묻지_않는다`(`bootstrap-launch-tests.rs`), `경고_이상만_기록하고_수준과_대상과_문구를_한_줄로_쓴다`(`src/stderr-log.rs`), `file_log::tests` | 게이트 app·shared, 루트 | 통과 |
| 6. remote Host·Origin·cookie | `native_remote_http는_실제_host_origin_단일링크_cookie_파일과_서버수명을_보존한다`(`src/remote-http-tests.rs`), `crates/taide-remote/src/service.rs`의 Origin·Host·DNS rebinding·와일드카드 검사 20여 개 | 게이트 app, 루트 | 통과 |
| 6. password·rate limit | `native_remote_http는_실제_password_nonce_검증_failclosed와_독립_lockout을_보존한다`(`remote-http-tests.rs`), `로그인_실패가_임계치를_넘으면_잠긴다`, `nonce_경로와_익명_경로의_잠금_카운터는_서로_독립적이다`(`crates/taide-remote/src/store.rs`), 비밀번호 길이·해시 검사(`service.rs`) | 게이트 app, 루트 | 통과 |
| 6. session TTL·revoke | `실제_7일_시계_경과는_http_401과_ws_4001을_보낸다`, `permit_대기_요청은_폐기_뒤_실행하며_옛_connection은_새_count를_변경하지_않는다`(`src/remote-ws-tests.rs`), `세션_만료_시각은_발급_시점부터_정확히_ttl이다`, `세션을_전체_해제하면_더_이상_유효하지_않다`, `세션_전체_해제는_세션_epoch를_증가시킨다`(`store.rs`), `링크_토큰은_한_번만_소모된다`, `실제_remote_상태_링크_복사_폐기와_토글은_loopback_서버와_가짜_클립보드와_토글로_원본대로_동작한다`(`src/application-settings-sync-remote-tests.rs`) | 게이트 app, 루트 | 통과 |
| 7. remote allow·deny parity | `단일_정책_목록은_거부_시_backend를_실행하지_않고_owner와_hook_scope를_지킨다`, `원격_patch와_전체_settings_쓰기의_보호값은_실제_파일과_이벤트에서도_유지된다`(`src/remote-gateway-tests.rs`), `catalog177과_전체_chain의_입력_routing_default_deny_모드를_검증한다`(`src/remote-dispatch-tests.rs`), Tauri 쪽 표와의 일치는 `src-tauri/tests/rust_native_phase0_contract.rs`의 허용·거부 표 검사 | 게이트 app, 루트 | app 통과, Tauri 표는 B2 |
| 7. raw/binary stream budget | `채널_wire_순서와_닫힌_수신자_포화_거부가_보존된다`(256프레임 큐, `remote-ws-tests.rs`), `실제_ws_인증과_json_raw_channel_event_왕복_후_정리된다`(raw 경로 거절 포함), `서버_wire는_동일한_json과_big_endian_binary를_브라우저에서_읽는다`(`crates/taide-remote-wire/src/tests.rs`), `remote_binary와_json_frame은_fixture와_같다`(`src-tauri/tests/rust_native_phase0_remote_fixture.rs`) | 게이트 app, 루트 | app·wire 통과, fixture는 B2 |
| 8. non-http 외부 URL 차단 | `crates/taide-infra/src/external_url.rs` 검사 9개(`file_스킴은_거부된다`, `호스트_앞_userinfo는_거부된다`, bidi 위장 문자 등), `파일_url_port은_실제경로를_보존하고_외부scheme_제한을_유지한다`(`tests/explorer-system.rs`, `javascript:`·userinfo·상대 `file://` 거절), `osc8은_같은_grid의_id와_uri를_우선하고_잘못된_scheme_출력수정_reset을_따른다`(`tests/terminal-links.rs`) | 게이트 shared·app, 루트 | 통과 |
| 8. HTML/SVG/preview 비신뢰 입력 격리 | `비신뢰_html과_명령_스크립트_상대경로_링크는_실행대상에_들어가지않는다`(`src/editor-markup-tests.rs`), `markdown의_html_제목_강조_상대_링크와_이미지는_구조로_표시하고_스크립트를_제외한다`(`src/editor-markdown-parse-tests.rs`), `svg_embedded는_승인된_인라인_raster와_크기_오류_외부entity를_구분한다`, `실제_host는_jpeg_gif_webp_bmp_svg와_exif_및_비신뢰_svg_경계를_읽는다`(`tests/preview-formats.rs`), `preview_web_view::tests`(같은 문서 fragment 밖 이동 거절), `preview_web_document::tests`(loopback capability만 허용), `range_response_csp는_스크립트와_스타일을_모두_차단하고_sandbox를_적용한다`(`crates/taide-infra/src/range_file.rs`) | 게이트 app·shared, 루트 | 통과 |
| 9. IDE/MCP wire | `ide_mcp_초기화_요청과_응답은_fixture와_같다` 외 2개(`src-tauri/tests/rust_native_phase0_ide_fixture.rs`, 공용 `taide_ide::protocol`을 native도 씀), `native_ide_server는_실제_인증_mcp_rpc_notify와_pending_종료_lockfile을_보존한다` 외 3개(`src/ide-server-tests.rs`), `crates/taide-ide` 검사 | 게이트 app, 루트 | app·`taide-ide` 통과, fixture는 B2 |
| 9. CLI wire | `crates/taide-cli/src/main.rs` 검사 18개(인자·wait marker·hook URL loopback 제한), `single_instance::tests` 7개(원본 single-instance 소켓 형식 중계, UTF-8·상한), `native_agent_hooks는_실제_loopback_인증_상태_이벤트와_stop_재시작을_보존한다`(`src/agent-hooks-tests.rs`) | 게이트 app, 루트 | 통과 |

### 2.1 더한 검사

- `native/taide-native-app/tests/save.rs` `실제_저장은_기존_파일의_실행_권한_비트를_그대로_둔다`: 임시 디렉터리 프로젝트의 `run.sh`를 `0o750`으로 만들고 `HostBridge` → `domains::editor::Command::SaveTracked`(앱 저장 경로, `taide_runtime::file_actions::save_file_within_open_projects` → `taide_infra::persist::write_atomic_preserving_mode`)로 저장한 뒤 내용과 권한 비트를 확인합니다. 저장은 임시 파일을 만든 뒤 rename하므로 권한을 옮기지 않으면 새 파일의 기본 권한(umask 적용)이 되어 실패합니다. 지금 동작이 맞으므로 처음부터 통과했고, 결함 재현이 아니라 빠진 앱 경로 근거를 채운 것입니다. 원본 Tauri 저장도 같은 공용 함수를 씁니다(`crates/taide-runtime/src/file_actions.rs` 22행).

## 3. vendored fork 상류 대조와 unsafe

방법: `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`가 script 위치에서 찾은 저장소 루트의 `native/vendor`와 `$CARGO_HOME/registry/cache/index.crates.io-1949cf8c6b5b557f/<crate>-<버전>.crate`(`CARGO_HOME`이 없으면 `/Users/hyunseokbyun/development/rust/cargo`)를 읽기만 해 파일마다 바이트를 비교하고, 바뀌었거나 추가된 `.rs` 파일에서 상류 같은 파일에 없는 `unsafe` 줄(앞뒤 공백을 뺀 줄 단위 다중집합 차이)을 셉니다. 인자로 `<폴더> <경로>`를 주면 그 파일의 줄 단위 차이를 보여 줍니다. registry `src`에 풀린 소스는 egui·wry·zip뿐이라 모두 `.crate`로 통일했습니다.

| fork | 상류 | 공통 / 같음 / 끝 줄바꿈만 다름 / 내용 다름 | 추가 | 상류에만 | 바뀐·추가 `.rs`의 `unsafe` 줄(상류 → fork) | 새 `unsafe` |
| --- | --- | --- | --- | --- | --- | --- |
| eframe | 0.36.2 | 32 / 1 / 22 / 9 | 4 | 3 | 14 → 14 | 0 |
| egui-input | 0.36.2 | 116 / 104 / 0 / 12 | 4 | 3 | 0 → 0 | 0 |
| vte | 0.15.0 | 10 / 5 / 1 / 4 | 1 | 7 | 5 → 5 | 0 |
| alacritty-terminal | 0.26.0 | 29 / 15 / 1 / 13 | 3 | 182 | 3 → 3 | 0 |
| wry-preview | 0.55.1 | 81 / 79 / 0 / 2 | 2 | 0 | 17 → 17 | 0 |
| cfb-retained | 0.14.0 | 27 / 16 / 0 / 11 | 1 | 19 | 0 → 0 | 0 |
| zip-retained | 8.6.0 | 36 / 27 / 0 / 9 | 1 | 11 | 12 → 12 | 0 |
| rhwp | v0.8.2 `9b16aa9e` | 대조 못 함 | - | - | 3.3 | 3.3 |

### 3.1 출처 문서와 달랐던 것(고침)

1. egui-input: `UPSTREAM.md`는 "공통 116 중 106 동일, 10 변경"이었지만 실제는 104/12입니다. 목록에 없던 `src/containers/popup.rs`(`Popup::fade_in`, `docs/quality-assurance/2026-10-06-m8-settings-popup-presence.md`)와 `src/input_state/mod.rs`(`take_scroll_delta_immediate`, `docs/quality-assurance/2026-10-09-native-batch9-display.md`), 그리고 추가 파일 `assets/ferris.png`·`assets/README.md`(커밋 `c7814d1b`)를 적었습니다.
2. eframe: `TAIDE-CHANGES.md`에 2026-10-02의 `preserve_empty_paste_shortcuts` feature(`src/native/paste_shortcuts.rs` 추가, `mod.rs`·`epi_integration.rs`·`glow_integration.rs`·`wgpu_integration.rs`·`Cargo.toml` 변경, 근거 `docs/quality-assurance/2026-10-02-m8-native-explorer-clipboard.md` 31행)가 없었고, 22파일이 파일 끝 줄바꿈만 다르다는 사실도 없었습니다. 둘 다 적었습니다.
3. vte: `TAIDE-CHANGES.md`에 `src/params.rs`의 feature 조건부 derive와 `Cargo.toml`의 `native-retained` feature가 없었습니다. 적었습니다.
4. wry-preview: 상류에 없는 `.cargo-ok`(7바이트 registry 압축 해제 표식)가 복사돼 있습니다. "그대로 복사" 설명에 이 사실을 더했습니다. 파일은 빌드에 쓰이지 않아 두었습니다(지우는 일은 작업자 규칙 밖).
5. alacritty·cfb·zip: 출처 문서 설명과 결과가 맞습니다. 바뀐 파일 목록을 각 문서에 더했습니다.

### 3.2 바뀐 부분의 unsafe 성격

- 새 `unsafe` 블록·`unsafe fn`·`unsafe impl`은 어느 fork에도 없습니다. wry의 권한 거절은 상류 취소 경로와 같은 `(*handler).call((null_mut(),))`를 이미 있던 `unsafe` 블록 안에서 먼저 부르는 것이고(`src/wkwebview/class/wry_web_view_ui_delegate.rs` 107~111행), 미디어 권한은 결정 값만 `Deny`로 바꿉니다.
- eframe의 `src/native/immediate.rs`(보조 창 `Arc<Window>`를 thread-local로 빌려 줌)와 `paste_shortcuts.rs`, alacritty의 `src/retained.rs`·`src/term/native_commands.rs`는 `unsafe`가 없습니다.

### 3.3 rhwp

Git commit 고정 fork이고 소스가 로컬 registry·git 캐시에 없어 네트워크 없이 대조하지 못했습니다. fork 전체의 `unsafe`는 `src/main.rs` 주석 1건(라이브러리 대상 아님), feature `subsecond-dev`(앱이 켜지 않음) 뒤 `src/subsecond_dev.rs` 1건, `src/wmf/parser/constants/enums/character_set.rs`의 `static mut` 지연 초기화 4건이고, `UPSTREAM.md` "국소 변경" 목록의 파일에는 없습니다. `character_set.rs`의 두 표는 완료 표식(`AtomicBool`)을 표를 채우기 전에 세우므로, 두 스레드가 처음 호출을 동시에 하면 빈 표를 읽거나 쓰기·읽기가 겹칠 수 있습니다(상류 코드). 앱의 HWP 렌더(WMF 그림 → SVG 포함)는 `preview_hwp::read` → `preview::read_approved`에서만 실행되고 그 함수는 `AppState::begin_owned_mutation` guard를 쥔 채 blocking 작업을 하므로(`native/taide-native-app/src/preview.rs` 167~173행, `rg "\.render\("`로 다른 제품 호출 없음 확인) 지금은 동시에 일어나지 않습니다. 고치지 않고 10절 위험으로 남겼습니다.

## 4. 로그 비노출 검토

- 수준: stderr 로거는 `Warn` 이상(`native/taide-native-app/src/stderr-log.rs` 3행, shell 사양 4.1 결정 3). 파일 로그는 원본 `tauri-plugin-log`처럼 기본 `Trace`이고 원본의 `tungstenite`·`tokio_tungstenite` 외에 egui·wgpu·winit·`alacritty_terminal`·`vte`를 `Warn`으로 묶습니다(`src/file-log.rs` 18~32행, 원본 `src-tauri/src/lib.rs` 834~837행).
- 앱 `log::` 호출 약 100곳(`rg -o -U "log::(error|warn|info|debug|trace)!\(..."`, vendor 제외)을 모두 봤습니다. 대부분 `error.kind()`만 쓰고, `{error}`·`{message}`를 쓰는 곳은 `AppError`의 io·경로 문구, 테마·로케일 로드 실패, TypeScript 서비스 예외 문자열, LSP rename 거절 사유, 프로젝트·세션 ID입니다. LSP stderr 꼬리는 `mask_known_secrets`를 거칩니다(`src/lsp-process.rs` 84~85·110~113행). IDE lockfile(인증 토큰 포함)·원격 비밀번호·쿠키·원격 링크 토큰·agent hook URL 토큰을 쓰는 로그는 없습니다.
- 공용 crate `log::` 호출(`crates/`)도 같은 기준으로 봤습니다. `taide-lsp/src/process.rs` 98행이 언어 서버 실행 인자와 cwd를 `info`로 남기는데, 인자는 내장·plugin manifest 값이고 원본 Tauri 앱도 같은 로그를 같은 수준으로 남깁니다. git 오류·알림·AI·gist 오류는 각각 `mask_known_secrets`·`mask_provider_error`를 거칩니다.
- 의존성 로그: 파일 로그가 `Trace`라 의존 crate의 debug·trace도 기록됩니다. 앱 lock의 `hyper 1.11.0` 소스에서 요청 URI·헤더 값을 찍는 로그가 없음을 확인했습니다(`rg "(trace|debug|warn|error)!\(.*(uri|path|subject|header)"`). 요청 기록 layer(`tower_http::trace`)는 쓰지 않습니다. alacritty·vte fork의 `warn`·`error`는 io 오류뿐이고 payload 로그는 출처 문서대로 가려져 있으며, 두 crate는 파일 로그에서도 `Warn`입니다.
- 결과: 고칠 곳 없음. 새 로그 문구도 더하지 않았습니다.

## 5. Keychain 서비스명

- `native/taide-native-app/src/bootstrap.rs` 17~18·43~52행: `--data-dir` 없는 제품 실행은 `PRODUCT_IDENTIFIER = "net.gumyo.taide"`, `--data-dir` 격리 실행은 `net.gumyo.taide.native-isolated`. 원본은 `SecretStoreState::new(app.config().identifier)`(`src-tauri/src/lib.rs` 929행)이고 identifier는 `net.gumyo.taide`(`src-tauri/tauri.conf.json` 5행)입니다. 계정 이름 5개는 공용 `crates/taide-infra/src/secret.rs` 10~27행을 그대로 씁니다.
- 결정 `docs/acknowledge/2026-12-01-native-shell-15-data-path.md`와 같습니다. 20 문서 31-B5 절차 4번("`native-isolated`를 배치 32 전에는 바꾸지 않음")은 낡았습니다.

## 6. unsafe·FFI 경계와 parser attack surface (TAIDE 작성 코드)

- `unsafe`가 있는 작성 코드(vendor 제외, `rg -c "\bunsafe\b"`): 앱 `javascript-core.rs` 10(JavaScriptCore C API: 문맥 생성·해제, `CStr` 스크립트, 결과 문자열은 `JSStringGetMaximumUTF8CStringSize` 크기 버퍼에 쓰고 쓴 길이로 자름), `preview_macos.rs` 17·`preview_pdf_macos.rs` 1(Quick Look·PDFKit·CoreGraphics), `ui-fonts.rs` 9(CoreText 글꼴 표·속성), `motion-preference.rs` 7(NSWorkspace 알림), `window-state.rs` 2(`msg_send` `window`·`isZoomed`), 공용 `taide-infra` `owned_child.rs` 5·`pty.rs` 1(`waitid`·`kill`·`proc_listpids`, pid 1 이하 거절). 검사 전용 코드에도 `unsafe`가 있습니다: 앱 `src/editor-typescript-tests.rs` 2(`unsafe extern "C"` 선언과 `proc_pid_rusage` 호출, 50·58행), `tests/preview-macos.rs` 1(`kCGColorSpaceLinearSRGB` 상수 읽기, 50행). 제품 경로가 아닙니다. 그 밖의 일치는 코드가 아닙니다: `remote-serving.rs`·`preview_web_document.rs`·`login_page.rs`·`src-tauri/src/domain/remote/serving.rs`는 CSP 문자열의 `'unsafe-inline'`, editor `web-data`는 CSS·HTML 설명 문구, `crates/taide-infra/src/archive.rs` 66행은 doc 주석 문장입니다. 이번 검토에서 경계 결함은 찾지 못했습니다.
- 외부 입력을 해석하는 곳과 상한·검사:
    - 터미널 VT: vte fork의 OSC 4096바이트 상한(`TAIDE-CHANGES.md`), `crates/taide-infra/src/terminal_scan.rs`의 OSC 이월 상한.
    - HWP·HWPX·HWP3: rhwp 국소 변경(표 span overflow, slice 범위, 본문 256MiB·깊이 32 상한)과 앱 admission 검사(`tests/preview-hwp3-boundary.rs`, `preview-hwp-table-budget.rs`, `preview-hwp-preflight.rs`).
    - 이미지·SVG: `tests/preview-formats.rs`(외부 entity·크기 상한·EXIF), 도움말 이미지 `editor-documentation-images-tests.rs`(data URI 형식 거절, root 격리).
    - HTML·Markdown: 스크립트 제외와 실행 대상 제한(2절 8번 행), web preview는 JavaScript 끔·같은 문서 밖 이동 거절·새 창 거절(`preview_web_view.rs` 180~196행)과 CSP(`preview_web_document.rs` 18행).
    - JSON schema 원격 참조: 바이트 상한·scheme·root 밖 거절(`editor-schema-transport-tests.rs`).
    - 원격 HTTP·WS: Host·Origin·cookie·form 본문(2절 6·7번 행), 256프레임 큐.
    - plugin·VSIX·언어팩·테마: 압축 해제 예산·권한 고정(`crates/taide-infra/src/archive.rs` `아카이브가_주장하는_실행_권한을_무시하고_고정_모드로_쓴다`), 확장 루트 탈출 거절(`crates/taide-vsix/src/service.rs`), 로케일 외부 링크 거절, 테마 삭제 경로 검사.
    - 정규식·문법: 찾기·검색의 백트래킹 폭주는 원본과 같은 조건으로 수용한 결정(`docs/acknowledge/2026-10-09-native-find-regex-decisions.md` 3번).
    - single-instance 소켓: UTF-8이 아니거나 상한을 넘는 내용은 열지 않음(`single_instance::tests`).

## 7. lockfile별 직접 의존 버전

`bun docs/utils/2026-12-03-native-lockfile-direct-deps.mjs`가 각 `Cargo.lock`에서 source가 없는(path) TAIDE crate(`taide*`)의 의존 항목을 따라 registry·git 패키지의 이름과 버전을 모읍니다(일반·dev·build 의존 포함, vendored fork의 의존은 제외). 실험·도구 lock(`experiments/*`, `tools/migration-metrics`, remote-web `tests/browser-probe`)과 상류 복사본 `native/vendor/wry-preview/Cargo.lock`은 제품 그래프가 아니라 뺐습니다. 취약점 DB 조회(`cargo audit`·`cargo deny`)는 새 도구 설치와 네트워크가 필요해 하지 않았습니다(메인 채택 결정 5, P11).

- 루트 `Cargo.lock`: 패키지 649, TAIDE path 31, 외부 직접 40(git 출처 `fix-path-env@0.0.0`): axum@0.8.9, fix-path-env@0.0.0, flate2@1.1.9, fontdb@0.24.0, futures-util@0.3.33, git2@0.21.0, ignore@0.4.33, keyring@3.6.3, libc@0.2.189, log@0.4.33, lsp-types@0.97.0, notify-debouncer-full@0.7.0, notify@8.2.0, parking_lot@0.12.5, portable-pty@0.9.0, regex@1.13.1, reqwest@0.12.28, serde_json@1.0.151, serde@1.0.229, sha2@0.10.9, specta-typescript@0.0.12, specta@2.0.0-rc.25, sysinfo@0.39.6, tar@0.4.46, tauri-build@2.6.3, tauri-plugin-dialog@2.7.2, tauri-plugin-log@2.9.0, tauri-plugin-notification@2.4.0, tauri-plugin-opener@2.5.4, tauri-plugin-single-instance@2.4.3, tauri-plugin-window-state@2.4.1, tauri-specta@2.0.0-rc.25, tauri@2.11.5, thiserror@2.0.19, tokio-tungstenite@0.30.0, tokio@1.53.1, trash@5.2.6, uuid@1.24.0, xz2@0.1.7, zip@2.4.2
- `native/taide-native-app/Cargo.lock`: 패키지 830, TAIDE path 36, vendored path 8(alacritty_terminal@0.26.0, cfb@0.14.0, eframe@0.36.2, egui@0.36.2, rhwp@0.8.2, vte@0.15.0, wry@0.55.1, zip@8.6.0), 외부 직접 81: arboard@3.6.1, axum@0.8.9, base64@0.23.1, block2@0.6.2, bytes@1.12.1, calamine@0.36.1, cfb@0.15.0, chrono@0.4.45, codepage@0.1.3, dom_query@0.27.0, encoding_rs@0.8.42, ferriki-textmate@0.12.0, ferroni@1.8.1, flate2@1.1.9, fontdb@0.24.0, futures-util@0.3.33, gif@0.14.2, git2@0.21.0, html5ever@0.38.0, http-body-util@0.1.4, http@1.5.0, hyper-util@0.1.20, hyper@1.11.0, iana-time-zone@0.1.65, icu_collator@2.3.1, icu_locale_core@2.3.0, icu_normalizer@2.3.0, ignore@0.4.33, image@0.25.10, keyring@3.6.3, libc@0.2.189, log@0.4.33, lsp-types@0.97.0, muda@0.21.0, notify-debouncer-full@0.7.0, notify@8.2.0, num-bigint@0.4.8, num-traits@0.2.19, objc2-app-kit@0.3.2, objc2-core-foundation@0.3.2, objc2-core-graphics@0.3.2, objc2-core-text@0.3.2, objc2-foundation@0.3.2, objc2-image-io@0.3.2, objc2@0.6.4, parking_lot@0.12.5, png@0.18.1, portable-pty@0.9.0, proc-macro2@1.0.107, pulldown-cmark@0.13.4, quick-xml@0.41.0, quote@1.0.47, ravif@0.13.0, regex@1.13.1, regress@0.12.0, reqwest@0.12.28, resvg@0.48.1, rfd@0.17.2, ropey@1.6.1, rustix@1.1.4, ryu-js@1.0.3, serde_json@1.0.151, serde@1.0.229, sha2@0.10.9, skrifa@0.44.0, specta@2.0.0-rc.25, syn@2.0.119, sys-locale@0.3.2, sysinfo@0.39.6, tar@0.4.46, thiserror@2.0.19, tokio-tungstenite@0.30.0, tokio@1.53.1, trash@5.2.6, unicode-segmentation@1.13.3, url@2.5.8, uuid@1.24.0, web-time@1.1.0, winit@0.30.13, xz2@0.1.7, zip@2.4.2
- `native/taide-native-ui/Cargo.lock`: 패키지 371, TAIDE path 29, vendored path 1(egui@0.36.2), 외부 직접 33: flate2@1.1.9, futures-util@0.3.33, git2@0.21.0, icu_collator@2.3.1, icu_locale_core@2.3.0, icu_normalizer@2.3.0, ignore@0.4.33, keyring@3.6.3, libc@0.2.189, log@0.4.33, lsp-types@0.97.0, notify-debouncer-full@0.7.0, notify@8.2.0, parking_lot@0.12.5, portable-pty@0.9.0, regex@1.13.1, reqwest@0.12.28, resvg@0.48.1, ropey@1.6.1, serde_json@1.0.151, serde@1.0.229, sha2@0.10.9, specta@2.0.0-rc.25, sysinfo@0.39.6, tar@0.4.46, thiserror@2.0.19, tokio@1.53.1, trash@5.2.6, unicode-segmentation@1.13.3, uuid@1.24.0, web-time@1.1.0, xz2@0.1.7, zip@2.4.2
- `native/taide-native-editor/Cargo.lock`: 패키지 48, TAIDE path 3, 외부 직접 8: lsp-types@0.97.0, ropey@1.6.1, serde_json@1.0.151, serde@1.0.229, specta@2.0.0-rc.25, thiserror@2.0.19, unicode-segmentation@1.13.3, uuid@1.24.0
- `native/taide-native-syntax/Cargo.lock`: 패키지 54, TAIDE path 4, 외부 직접 11: ferriki-textmate@0.12.0, ferroni@1.8.1, lsp-types@0.97.0, regress@0.12.0, ropey@1.6.1, serde_json@1.0.151, serde@1.0.229, specta@2.0.0-rc.25, thiserror@2.0.21, unicode-segmentation@1.13.3, uuid@1.26.1
- `native/taide-native-terminal/Cargo.lock`: 패키지 274, TAIDE path 6, vendored path 2(alacritty_terminal@0.26.0, vte@0.15.0), 외부 직접 25: flate2@1.1.10, futures-util@0.3.34, keyring@3.6.3, libc@0.2.189, log@0.4.34, notify-debouncer-full@0.7.0, notify@8.2.0, parking_lot@0.12.5, portable-pty@0.9.0, proc-macro2@1.0.107, quote@1.0.47, regex@1.13.1, reqwest@0.12.28, serde_json@1.0.151, serde@1.0.229, sha2@0.10.9, specta@2.0.0-rc.25, syn@2.0.119, sysinfo@0.39.6, tar@0.4.46, thiserror@2.0.21, tokio@1.53.1, uuid@1.26.1, xz2@0.1.7, zip@2.4.2
- `native/taide-native-retained/Cargo.lock`: 패키지 6, TAIDE path 2, 외부 직접 3: proc-macro2@1.0.107, quote@1.0.47, syn@2.0.119
- `native/taide-remote-web/Cargo.lock`(동결): 패키지 370, TAIDE path 5, vendored path 2(eframe@0.36.2, egui@0.36.2), 외부 직접 16: icu_collator@2.3.1, icu_locale_core@2.3.0, icu_normalizer@2.3.0, js-sys@0.3.106, lsp-types@0.97.0, resvg@0.48.1, ropey@1.6.1, serde_json@1.0.151, serde@1.0.229, specta@2.0.0-rc.25, thiserror@2.0.21, unicode-segmentation@1.13.3, uuid@1.26.1, wasm-bindgen@0.2.129, web-sys@0.3.106, web-time@1.1.0

관찰: 같은 crate가 lock마다 다른 버전으로 잡힌 것이 있습니다(`thiserror` 2.0.19/2.0.21, `uuid` 1.24.0/1.26.1, `flate2`·`futures-util`·`log`의 터미널 lock). 앱 lock 안에는 `cfb` 0.15.0(registry)과 0.14.0(fork), `zip` 2.4.2·8.6.0(registry)과 8.6.0(fork)이 함께 있습니다(zip fork `UPSTREAM.md`에 기록된 중복). 버전 정렬은 lockfile 변경(P22)이라 하지 않았습니다.

## 8. 이번 변경

| 파일 | 내용 |
| --- | --- |
| `native/taide-native-app/tests/save.rs` | 검사 1개와 그 상수, `PermissionsExt` import(2.1). 리뷰 반영으로 두 검사가 함께 쓰는 프로젝트·layout·bridge·store·view 준비를 `open_project_file` helper로 묶음(12절) |
| `native/vendor/README.md` | 표에 "상류 대조일" 열, 대조 방법과 재실행 방법 한 문단 |
| `native/vendor/{eframe/TAIDE-CHANGES.md, egui-input/UPSTREAM.md, vte/TAIDE-CHANGES.md, alacritty-terminal/UPSTREAM.md, wry-preview/UPSTREAM.md, cfb-retained/UPSTREAM.md, zip-retained/UPSTREAM.md, rhwp/UPSTREAM.md}` | 2026-12-03 상류 재대조 문단(3절) |
| `docs/utils/2026-12-03-native-vendor-upstream-diff.mjs` | fork ↔ `.crate` 대조 script |
| `docs/utils/2026-12-03-native-lockfile-direct-deps.mjs` | lockfile 직접 의존 목록 script |
| `docs/handoff/native-completion/20-gates-31-33.md` | 31-B5 절 끝 "갱신(2026-12-03)" 한 줄 |

vendored 소스(`.rs`·`Cargo.toml`)와 Cargo.lock은 바꾸지 않았습니다. 사용자에게 보이는 문구를 더하지 않아 `string_audit`은 실행하지 않았습니다.

## 9. 검증

모두 lane worktree, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b5`(첫 빌드라 캐시가 비어 있었음).

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs` | fork 7개 대조, 새 `unsafe` 0(3절 표) |
| `bun docs/utils/2026-12-03-native-lockfile-direct-deps.mjs` | lock 8개 목록(7절) |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --test save --test explorer-system --test preview-formats -- --test-threads=2` | 7 통과(save 2, 새 검사 포함; explorer-system 2; preview-formats 3), 실패 0 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib -- --test-threads=2 remote_http::tests remote_ws::tests remote_gateway::tests catalog177 ide_server::tests bootstrap::tests single_instance::tests external_open::tests file_log::tests stderr_log::tests preview_web_view::tests preview_web_file::tests preview_web_document::tests 비신뢰_html 스크립트를_제외한다 실제_app_welcome_파일_열기는_root_밖 stderr_masking 실제_remote_상태_링크_복사_폐기와_토글 native_agent_hooks는_실제_loopback` | 46 통과, 실패 0(1421 제외) |
| `cargo test --quiet --manifest-path Cargo.toml -p taide-remote -p taide-ide -p taide-cli -p taide-remote-wire` | 154 통과, 실패 0 |
| `cargo test --quiet --manifest-path Cargo.toml -p taide-infra --lib -- redact:: secret:: root_guard:: persist:: external_url:: range_file:: archive::` | 75 통과, 실패 0(225 제외) |
| `cargo test --quiet --manifest-path Cargo.toml -p taide-git -p taide-runtime --lib -- 마스킹된다` | 3 통과(taide-git 1, taide-runtime 2), 실패 0(110·185 제외). 이름 필터 `마스킹된다`가 휴지통 검사 4개를 이미 빼므로 처음 기록의 `--skip <휴지통 검사 4개>`(자리표시자)는 효과가 없어 지웠습니다(그 검사들도 지금은 `DirectoryTrash`를 씀, 00-README 1절). 12절에서 이 명령 그대로 다시 실행 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --test host --test terminal-links -- --test-threads=2 retarget된_symlink osc8은_같은_grid` | 2 통과, 실패 0 |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과, `tests/save.rs` 경고 없음 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |

실행하지 않은 것: `src-tauri/tests`의 Phase 0 검사(Tauri 앱 crate 전체 빌드가 필요, 31-B2 4절 2026-12-03 통과 기록을 근거로 씀), 앱 lib·통합 검사 전체와 UI·편집기 crate(바꾸지 않음, 병합 게이트 몫). UI crate·`taide-model`을 바꾸지 않아 remote-web Wasm check는 하지 않았습니다.

## 10. 남은 범위와 위험(테스트 부채)

1. wry fork의 파일 선택·카메라·마이크 거절은 WKWebView 실제 delegate 호출이 필요해 자동 검사가 없습니다(코드 검토만). 시점: 31-B3 실기에서 HTML 미리보기에 `<input type=file>`·`getUserMedia` 페이지를 열어 확인합니다. 지금은 JavaScript가 꺼져 있어(`preview_web_view.rs` 180행) `getUserMedia`는 호출될 수 없고, 파일 입력 클릭만 해당합니다.
2. rhwp `character_set.rs`의 `static mut` 지연 초기화(3.3): 앱이 HWP 렌더를 둘 이상 동시에 돌리도록 바뀌면 경쟁이 생깁니다. 재현 조건: WMF 그림에 SYMBOL charset 글자가 있는 HWP 두 개를 처음으로 동시에 렌더. 시점: rhwp 갱신 때 또는 HWP 렌더를 병렬로 바꿀 때 `OnceLock`으로 바꿉니다. 상류 소스를 받을 수 있게 되면(네트워크 허용) rhwp의 상류 대조도 그때 합니다.
3. 의존성 취약점 DB 대조: P11(네트워크)과 도구 도입 결정 뒤.
4. 파일 로그 `Trace`에서 의존 crate의 debug·trace 문구 전체를 열거해 보지는 않았습니다(hyper·tower_http만 확인). 원본 Tauri 파일 로그와 같은 수준이라 원본보다 노출이 늘지는 않습니다.
5. 31-B5 완료 기준의 "10절 모든 항목"에서 1~3번째 항목은 31-B7(gate-b7 lane) 결과로 채워집니다.
6. `native/vendor/wry-preview/.cargo-ok`(registry 압축 해제 표식 7바이트)는 빌드에 쓰이지 않지만 상류에 없는 파일입니다. 작업자 규칙상 지우지 않았고, 병합 뒤 메인이 지울지 정합니다. → 2026-12-03 병합 뒤 메인이 지웠습니다(`git rm`). 대조 script의 wry "추가" 파일 수는 1 줄어듭니다.
7. `docs/handoff/native-completion/06-decisions.md` 86행은 아직 "native는 격리 서비스명 `net.gumyo.taide.native-isolated` 사용"이라고 적혀 있어 2026-12-01 shell-15 결정(제품 실행은 `net.gumyo.taide`, 5절)보다 낡았습니다. 공용 문서라 이 lane은 고치지 않았고 메인이 정리합니다.

## 11. 원본과 다르게 둔 점

없습니다. 검사 1개를 더했고, 나머지는 문서·자료 script입니다.

## 12. 수정(리뷰 반영, 2026-12-03)

리뷰 차단 1건, 과대 판정 2건, 비차단 지적을 실제 파일로 확인해 반영했습니다.

1. 차단(맞음): 새 script 2개가 저장소 루트를 lane worktree 절대 경로로 박아 두어, worktree를 지운 뒤 메인 checkout에서 실행하면 `readdirSync`·`readFileSync`가 ENOENT로 죽고, worktree가 남아 있으면 낡은 사본을 대조하는 결함이었습니다. 두 script 모두 루트를 `join(import.meta.dirname, "..", "..")`로 계산하도록 고쳤습니다(같은 날짜의 `docs/utils/2026-12-03-unused-ui-primitive-check.mjs`와 같은 방식). 대조 script의 registry 캐시는 `process.env.CARGO_HOME ?? DEFAULT_CARGO_HOME`(기본값은 이전 값) 아래 `registry/cache/index.crates.io-1949cf8c6b5b557f`입니다. `native/vendor/README.md`와 3절 방법에 재실행 방법을 적었습니다.
    - 검증: 두 script를 다시 실행해 3절 표·7절 목록과 같은 출력(fork 7개 공통·같음·끝 줄바꿈·변경·추가·상류에만 수와 새 `unsafe` 0, lock 8개의 패키지·직접 의존 수와 목록)을 확인했고, `rg "TAIDE-lanes"`로 두 script에 worktree 경로가 남지 않았음을 확인했습니다. `CARGO_HOME`이 설정된 경우의 분기는 셸 변수 지정이 작업자 규칙 밖이라 실행해 보지 않았습니다.
2. 과대 판정(맞음): 31-B5를 complete로 보고한 것은 20 문서 완료 기준보다 넓었습니다. 1절에 상태를 partial로 적고 남은 것(1~3번째 항목, rhwp 상류 대조, 취약점 DB 대조)을 적었습니다. 20 문서 갱신 줄은 이미 남은 것을 적고 있어 그대로 둡니다.
3. 과대 판정(맞음): 실행 열이 "B2"인 Tauri 쪽 검사는 이 lane의 통과 근거가 아니라는 점을 1절에 명시했습니다.
4. 비차단: `tests/save.rs`의 두 검사가 같은 준비 약 80줄을 복사해 쓰던 것을 `open_project_file(directory, root, name, editor_config_enabled)` helper와 `OpenedFile`로 묶었습니다. 앞 검사의 동작(`.editorconfig` 사용 설정 켬, root는 canonicalize하지 않고 파일 경로만 canonicalize)은 그대로이고, 새 검사는 기본값과 같은 `editor_config_enabled = false`를 넘깁니다. 파일 이름은 상수 `EDITOR_FILE`·`SCRIPT_FILE`로 뺐습니다. 프로젝트 표시 이름은 두 검사 모두 "synthetic save"가 됐고 단언에 쓰이지 않습니다.
5. 비차단: 6절의 "나머지 일치는 CSP 문자열과 문서 문구"를 고쳐 검사 전용 `unsafe` 3곳(`src/editor-typescript-tests.rs` 2, `tests/preview-macos.rs` 1)과 `archive.rs` doc 주석, Tauri `serving.rs` CSP를 나눠 적었습니다.
6. 비차단: 9절 `taide-git`·`taide-runtime` 명령의 자리표시자 `--skip`을 지우고 그 명령 그대로 다시 실행했습니다.
7. 비차단(기록만): `.cargo-ok`와 06 문서 86행은 10절 6·7번에 남겼습니다. 로그 검토 보강, fork 대조 재확인, 병합 충돌 위험 지적은 고칠 것이 없습니다.

| 명령(lane worktree, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/gate-b5`) | 결과 |
| --- | --- |
| `bun docs/utils/2026-12-03-native-vendor-upstream-diff.mjs` | 3절 표와 같음, 새 `unsafe` 0 |
| `bun docs/utils/2026-12-03-native-lockfile-direct-deps.mjs` | 7절 목록과 같음 |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 통과 |
| `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --test save -- --test-threads=2` | 2 통과, 실패 0 |
| `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets` | 통과. `tests/save.rs` 경고 없음(출력의 경고는 vendor·`zen.rs`·`editor-code-actions.rs` 등 기존 코드) |
| `cargo test --quiet --manifest-path Cargo.toml -p taide-git -p taide-runtime --lib -- 마스킹된다` | 3 통과(1·2), 실패 0 |

## 13. 취약점 DB 대조 (2026-12-03 밤, 메인 실행)

사용자가 도구 설치와 네트워크 사용을 승인한 뒤(`docs/acknowledge/2026-12-03-native-session-instructions.md` 4번) 실행했습니다.

- 도구: `cargo-audit` 0.23.0(`cargo install cargo-audit --locked`), RustSec advisory DB 1,597건(마지막 갱신 2026-12-03).
- 실행: `bash docs/utils/2026-12-03-native-cargo-audit.sh <출력 폴더>`(lockfile 8개, 취약점이 있으면 종료 코드 1) → `bun docs/utils/2026-12-03-native-cargo-audit-summary.ts <출력 폴더>`. 이번 출력은 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/audit-1203`입니다.
- 코드와 Cargo 파일은 바꾸지 않았습니다.

### 13.1 lockfile별 결과

| lockfile | 의존 수 | 취약점 | 경고 |
| --- | --: | --: | --- |
| 루트(Tauri 앱과 공용 crate) | 649 | 24 | unmaintained 11, unsound 3, yanked 4 |
| `native/taide-native-app` | 830 | 36 | unmaintained 8, unsound 3, yanked 4 |
| `native/taide-native-ui` | 371 | 23 | unmaintained 1, unsound 2, yanked 3 |
| `native/taide-native-terminal` | 274 | 19 | unsound 2, yanked 1 |
| `native/taide-native-editor` | 48 | 0 | yanked 1 |
| `native/taide-native-syntax` | 54 | 0 | yanked 1 |
| `native/taide-native-retained` | 6 | 0 | 없음 |
| `native/taide-remote-web` | 370 | 0 | unsound 2, yanked 1 |

같은 advisory가 여러 lockfile에 겹칩니다. 고유 취약점 advisory는 31건, crate 11개입니다.

### 13.2 crate별 1차 분류

"해당"은 앱이 실제로 쓰는 경로에 그 결함이 닿는다는 뜻입니다. 분류는 advisory 본문의 영향 조건과 코드·의존 그래프를 대조한 1차 판단이며, 근거 명령을 함께 적었습니다.

| crate (lock의 버전) | advisory 수 | native 앱 | 근거 | 고쳐진 버전 |
| --- | --: | --- | --- | --- |
| rustls 0.23.43 | 4 | 2건 해당(RUSTSEC-2026-0285 handshake 메시지 경계, 0349 키 교환 downgrade), 2건 해당 없음 | reqwest 0.12.28의 TLS 클라이언트(`taide-ai`·`taide-infra`·`taide-sync`). 0346은 사용자 정의 `ClientSessionStore`가 없음(`rg ClientSessionStore` 0건), 0348은 `brotli` 기능이 꺼져 있음(켜진 기능 ring·std·tls12) | 0.23.46 이상 |
| rustls-webpki 0.103.13·0.103.15 | 1 | 해당(RUSTSEC-2026-0382: 신뢰가 철회된 emSign 중간 인증서 경로를 받아들일 수 있음) | 같은 TLS 클라이언트의 인증서 검증 | 0.103.16 이상 |
| webpki-roots 1.0.9 | 1 | 해당(RUSTSEC-2026-0381: 내장 루트 목록에 그 경로를 허용하는 루트가 있음) | reqwest의 `rustls-tls` 기능이 내장 루트를 씀 | 1.0.10 이상 |
| url 2.5.8 | 1 | 해당 없음. 원본 Tauri 앱은 해당 | RUSTSEC-2026-0592는 `Url::origin()`을 신뢰할 수 없는 URL에 부를 때 stack overflow. native 앱 소스, reqwest 0.12.28, git2 0.21.0, wry fork에 `Url::origin()` 호출이 없음. 원본은 `src-tauri/src/platform/navigation_guard.rs` 47행이 탐색 URL에 부름 | 2.5.9 이상 |
| libz-sys 1.1.29 | 2 | 해당 없음 | 0544는 gz 파일 API(`gzwrite`·`gzprintf`)의 결함인데 libgit2·libssh2 소스에 그 호출이 없음. 0418은 `cc` 1.6.0 이상으로 빌드할 때 빌드 환경 변수가 `target/`에 남는 문제인데 lock의 `cc`는 1.4.0 | 1.1.33 이상 |
| quinn-proto 0.11.16·0.11.17, quinn-udp 0.5.15 | 9 | 해당 없음 | 빌드 그래프에 없음(`cargo tree -i quinn-proto`가 비어 있음. lockfile에만 있음) | 0.11.19, 0.5.16 이상 |
| zip 2.4.2, fork 8.6.0 | 8 | 해당 없음 | 6건은 `ZipArchive::extract`·`ZipStreamReader`의 결함인데 호출이 없음. 0545는 `aes-crypto`, 0547은 `legacy-zip` 기능이 필요한데 두 버전 모두 `deflate`만 켬(`cargo tree -e features`) | 9.0.5 이상(major 변경) |
| calamine 0.36.1 | 2 | 해당 없음 | `.xls`·`.xlsb`·`.ods` reader와 VBA 추출의 결함. 앱은 `Xlsx::new`만 씀(`native/taide-native-app/src/preview_spreadsheet.rs`) | 0.39.0 이상 |
| pulldown-cmark 0.13.4 | 2 | 해당 없음 | `ENABLE_WIKILINKS` 옵션을 켤 때만. 저장소에 그 옵션 사용이 없음 | 0.13.6 이상 |
| cookie 0.18.1 | 1 | 해당 없음 | `PrivateJar`의 결함. `private` 기능이 꺼져 있고 wry fork가 쿠키 타입으로만 씀 | 0.18.3 이상 |

요약: native 앱에 닿는 것은 TLS 클라이언트 쪽 4건(rustls 2, rustls-webpki 1, webpki-roots 1)입니다. 앱이 HTTPS로 나가는 기능(AI provider 호출, 설정 동기화, LSP 서버 내려받기)을 쓸 때의 인증서 검증과 handshake에 관한 것입니다. 원본 Tauri 앱은 같은 4건에 url 1건이 더해집니다.

### 13.3 경고 등급

- unsound 3: tokio 1.53.1(`AsyncFd::new`), rustix 1.1.4·1.1.5(xattr 함수), glib 0.18.5(Linux 전용 의존). 앱 코드가 그 API를 직접 부르는지는 확인하지 않았습니다.
- unmaintained 13: chrono 0.4.45, rustybuzz 0.20.1, ttf-parser 0.25.1, paste, proc-macro-error, unic-* 5개, zbus_names, zvariant, zvariant_derive. 당장의 결함이 아니라 유지보수 중단 표시입니다.
- yanked 4: async-executor 1.14.0, chacha20 0.10.1, libssh2-sys 0.3.2, pin-project-lite 0.2.17. 다음 lockfile 갱신 때 새 버전으로 올라갑니다.

### 13.4 조치 계획(아직 하지 않음)

Cargo 파일 변경은 허락 범위(P22) 밖이라 이번에는 기록만 했습니다.

1. TLS 4건: `cargo update -p rustls -p rustls-webpki -p webpki-roots`로 lockfile만 바꾸면 닫힙니다(같은 semver 범위의 patch 갱신). 대상 lockfile은 루트, app, ui, terminal입니다. 새 버전을 받으려면 네트워크가 필요합니다.
2. 원본 Tauri 앱의 url 1건: 루트 lockfile은 `cargo update -p url`로 닫힙니다. native 앱은 `Cargo.toml`에 `url = "=2.5.8"`로 고정돼 있어 해당 없음 상태로 두거나 고정 버전을 함께 올립니다.
3. 해당 없음으로 분류한 것 가운데 patch 갱신으로 닫히는 것(libz-sys, quinn-proto, quinn-udp, cookie, pulldown-cmark)은 1번과 함께 올릴 수 있습니다. pulldown-cmark는 native `Cargo.toml`의 고정 버전을 바꿔야 합니다.
4. zip과 calamine은 major·minor 변경이라 코드 수정이 따를 수 있습니다. 지금 쓰는 API에는 결함이 닿지 않으므로 다음 의존성 정리 때 다룹니다. zip 8.6.0은 vendored fork(`native/vendor/zip-retained`)라 올리려면 fork를 다시 만들어야 합니다.
5. 갱신 뒤에는 이 절의 script를 다시 돌리고, 병합 게이트와 루트 workspace 검사를 실행합니다.
6. 출시 전(31-B6 서명 단계, 배치 32)에 이 대조를 한 번 더 합니다. 네트워크가 필요해 병합 게이트에는 넣지 않았습니다.

## 14. rhwp 상류 대조 (2026-12-03 밤, 메인 실행)

- 상류: `https://github.com/edwardkim/rhwp` commit `9b16aa9e23f476e2b335d7c029fc9f24a199d63c`(v0.8.2)의 압축 파일을 임시 폴더에 받아 fork가 가져온 경로(`src`, `Cargo.toml`, `LICENSE`, `THIRD_PARTY_LICENSES.md`, `saved/blank2010.hwp`)만 풀었습니다. 받은 것은 실행하지 않았습니다.
- 실행: `bun docs/utils/2026-12-03-native-vendor-rhwp-upstream-diff.ts <푼 폴더>`.
- 결과: 공통 525파일 가운데 478파일이 바이트까지 같고 47파일이 다릅니다(`Cargo.toml` 1, `.rs` 46). fork에만 있는 파일은 `src/parser/hwp3/limits.rs` 하나, 상류에만 있는 파일은 없습니다. 바뀌거나 더해진 `.rs` 47개의 `unsafe` 줄은 상류와 fork 모두 0이라 fork가 더한 `unsafe`는 0건입니다.
- `LICENSE`와 `saved/blank2010.hwp`의 SHA-256이 `native/vendor/rhwp/UPSTREAM.md`에 적힌 값과 같습니다.
- 바뀐 46개 `.rs`는 `UPSTREAM.md` "국소 변경" 1~10번이 가리키는 영역(문서 core의 환경 실험 블록 제거, 표 grid, ViewText 복호화, HWP3 parser와 limits, 검증 hook과 mini CFB, retained 크기 계산용 derive가 붙은 model·renderer·HML 파일, HWP5·HWPX lazy resolver)에 듭니다. 줄 단위로 각 변경의 의도를 다시 검토하지는 않았습니다.
- `src/wmf/parser/constants/enums/character_set.rs`의 `static mut` 지연 초기화는 상류와 같은 파일입니다(상류 코드). 지금 앱 경로에서는 HWP 렌더가 하나씩 실행돼 경쟁이 일어나지 않으므로 고치지 않았습니다(원본 그대로 유지). 렌더를 병렬로 바꾸거나 engine을 갱신할 때 `OnceLock`으로 바꿉니다.

이로써 3.3절과 10절 2번의 "rhwp 상류 대조 못 함"은 닫혔습니다. 31-B5에서 남은 것은 13.4절의 lockfile 갱신(허락 필요)과 wry 권한 거절 실기입니다.

### 13.5 lockfile patch 갱신 (2026-12-03 밤, 사용자 승인 뒤)

사용자가 "patch로 닫히는 것 모두"를 골라(`docs/acknowledge/2026-12-03-native-session-instructions.md` 5번) 13.4절 1~3번 가운데 `Cargo.lock`만 바뀌는 것을 실행했습니다. `Cargo.toml`은 바꾸지 않았습니다.

| lockfile | 바뀐 패키지 |
| --- | --- |
| 루트 | rustls 0.23.43 → 0.23.47, rustls-webpki 0.103.13 → 0.103.17, webpki-roots 1.0.9 → 1.0.12, url 2.5.8 → 2.5.9(form_urlencoded 1.2.2 → 1.2.3 동반), libz-sys 1.1.29 → 1.1.33, quinn-proto 0.11.16 → 0.11.19, quinn-udp 0.5.15 → 0.5.16, cookie 0.18.1 → 0.18.3 |
| `native/taide-native-app` | rustls, rustls-webpki, webpki-roots, libz-sys, quinn-proto, quinn-udp, cookie(위와 같은 버전). url은 `Cargo.toml`의 `=2.5.8` 고정이라 그대로 |
| `native/taide-native-ui` | rustls, rustls-webpki, webpki-roots, url(form_urlencoded 동반), libz-sys, quinn-proto, quinn-udp |
| `native/taide-native-terminal` | rustls, rustls-webpki 0.103.15 → 0.103.17, webpki-roots, quinn-proto 0.11.17 → 0.11.19, quinn-udp. url은 그대로(2.5.8) |

- 명령: lockfile마다 `cargo update --manifest-path <폴더>/Cargo.toml -p <crate>`를 대상 crate별로 실행하고, `cargo fetch --manifest-path <폴더>/Cargo.toml --locked`로 새 소스를 받아 두었습니다(게이트가 `--offline`으로 돌기 때문).
- 재대조(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/audit-1203b`): 고유 취약점 advisory가 31건에서 13건으로 줄었습니다. 13.2절에서 "해당"으로 분류한 TLS 쪽 4건과 원본 Tauri 앱의 url 1건은 닫혔습니다. 남은 13건은 zip 8(2.4.2와 fork 8.6.0), calamine 2, pulldown-cmark 2, url 1(native app·terminal lock의 2.5.8)이고 모두 13.2절에서 "해당 없음"으로 분류한 항목입니다.
- lockfile별 취약점 수: 루트 24 → 6, app 36 → 19, ui 23 → 6, terminal 19 → 7. yanked 경고에 clipboard-win 5.4.1이 새로 보이는데 이번에 올린 crate가 아니고 index를 새로 받으면서 드러난 것입니다.
- 검증(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203o`): 병합 게이트 통과(앱 1739·inspection 18·UI 947·editor 491·syntax 187·terminal 40·공용 crate 481, 실패 0, remote-web Wasm check와 fmt 5종 통과), 루트 workspace `cargo clippy --workspace --all-targets -- -D warnings` 통과, `cargo test --workspace --no-fail-fast` 실행 파일 197개 2561 통과·실패 0. clippy-native·remote-web-survey lane이 함께 도는 부하 중의 실행입니다.
- 실제 TLS 접속(AI provider, 동기화, 내려받기)은 자동 검사에 없으므로 실기 J절에서 확인합니다.

남은 것(13.4절 4번): zip 9.x와 calamine 0.39 이상으로의 갱신, native `Cargo.toml`이 `=`로 고정한 url·pulldown-cmark. 지금 쓰는 API에는 닿지 않으므로 출시 전 의존성 정리 때 다루고, 그때 Cargo.toml 변경 허락을 다시 받습니다.
