# rw-fix-shell / settings: 원격 설정

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 5건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## settings-1 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/settings.rs:174`
- 제목: 끊김 때 조회가 Closed 오류로 확정되고, 재연결 뒤에도 section 데이터를 다시 읽지 않아 실패 상태가 남음

### 근거

settings.rs:174-179 `disconnected()`가 대기 중인 `Fetch`를 `failed(pending, Closed)`로 완료 -> `Request::failed`가 `Reply::LspServers{result:Err}` 등을 만듦. settings-sections-data.rs:512-518 `Slot::accept`는 generation이 맞으면 `self.value = Some((result, now))`로 직전의 정상값을 오류로 덮어씀. 같은 파일 493-499 `Some((Err(_), _)) => mounting`이라 오류는 탭을 새로 마운트할 때만 재조회. browser-editor.rs:2067-2075 `reconnect()`는 `invalidate_catalog()`/`refresh_resources()`/`reconnect_snippets()`만 부르고 `sections_data_mut()`에는 손대지 않음. 대조: settings-view.rs:441-451 catalog는 오류일 때 이전 값을 보존함.

### 실패 시나리오

Settings 탭을 연 채 LSP 설치 응답 뒤 `lsp_detect_servers` 재조회(또는 `plugin_list`, `sync_status`)가 진행 중일 때 WebSocket이 끊겼다가 `Connected`로 복구됨 -> 해당 slot이 `Err(remote Settings connection is closed)`로 덮이고, 탭을 떠났다 돌아오기 전까지 다시 조회되지 않음. Plugins는 `Status::Failed`를 settings-sections-view.rs:1749에서 빈 목록 안내(`settings.pluginsEmpty`)로 그려 설치된 플러그인이 없는 것처럼 보임. QA 4절 5번은 '무효화하지 않는다'만 적었고 정상값이 오류로 바뀌는 점은 적지 않음. (remote status만 5초 재조회로 스스로 회복)

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`Connected` 처리에서 `*self.settings_views.sections_data_mut() = Data::default()`처럼 section 데이터를 초기화하거나, UI crate에 slot 전체 무효화 API를 두고 `reconnect()`에서 호출. 끊김으로 완료되는 `Fetch` 응답은 기존 정상값을 덮지 않게 함.

### 확인 명령 제안

settings.rs 검사 모듈에 추가: `Data`에 `LspServers` Ok 응답을 넣은 뒤 `observe`로 재조회를 일으키고 `Sections::disconnected()` -> `Data::accept` -> 다시 `observe(mounting=false)`를 호출해 slot이 Ready로 남는지 또는 재요청이 나오는지 단언. 실행: `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- settings_tests`

### 반증 검증 사유

코드로 경로가 성립합니다. settings.rs:174-179 disconnected()가 대기 중인 Pending::Request(Fetch)를 failed(Closed)로 완료하고, browser-editor.rs:2135-2136에서 곧바로 accept_settings_sections()로 Data에 넣습니다. settings-sections-data.rs:1004-1007/1063-1066이 Slot::accept를 부르고, 512-518은 generation이 맞으면 self.value = Some((result, now))로 직전 Ok 값을 Err로 덮습니다. 493-500에서 Err는 mounting일 때만 stale이고, mounting은 settings-view.rs:856 host.mount()로 마운트 한 번만 true입니다. browser-editor.rs:2067-2075 reconnect()는 invalidate_catalog/refresh_resources/reconnect_snippets만 부르고 sections_data는 건드리지 않습니다. settings-view.rs:311-316 refresh_resources도 resource_cache만 다룹니다. settings-sections-view.rs:1749는 Failed를 Ready(빈 목록)와 같은 pluginsEmpty 안내로 그립니다. 다만 '재연결 뒤 다시 읽지 않음'은 QA h1.md:70(4절 5번)과 123행에 차이로 이미 적혀 있습니다. 새로 드러난 것은 정상값이 오류로 덮인다는 점뿐이고, 끊길 때 조회가 진행 중이어야 생기므로 심각도를 low로 낮춥니다.

## settings-2 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-domains/settings.rs:753`
- 제목: 다섯 section 조회 검사가 응답 디코드와 질의-응답 짝을 검증하지 않음

### 근거

settings.rs:777 모든 질의에 `Ok(Json(json!({})))`를 넣음. 이 값은 `Vec<LspServerDetection>`·`Vec<LoadedPlugin>` 같은 배열 디코드에 실패해 `Err(malformed)` Reply가 됨. 778-786은 `matches!(reply, LspServers|AiTokens|Plugins|SyncStatus|RemoteStatus)` or-패턴이라 Ok/Err를 구분하지 않고 질의와 변형의 짝도 확인하지 않음(예: AiTokens 질의가 Plugins Reply를 만들어도 통과). 질의 8종 중 `AiModels`·`CliStatus`·`HooksStatus`는 명령·인자(`{provider}`, `{projectId, agentName}`)가 전혀 검사되지 않음. `plan()`의 비밀 값 인자(`sync_connect` `{pat}`, `ai_set_token` `{provider,token}`, `remote_set_password` `{password}`), `plugin_uninstall` `{pluginId}`, `sync_download` `{force}`, `settings_update` `{patch}`, `Sections::disconnected()`도 검사가 없음.

### 실패 시나리오

`call()`의 `Query::AiTokens` arm이 `agent_cli_status`를 부르거나, `request_reply`가 `Plugins`를 `decode::<SyncStatus>`로 디코드하도록 잘못 바뀌어도, 인자 키 이름이 원본(`pluginId`, `pat`, `agentName`)과 달라져도 새 검사 3건이 모두 통과함. 서버가 인자 오류로 거부하면 원격 설정 화면이 실데이터 없이 동작함.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

질의마다 올바른 형태의 샘플 JSON(예: `[]`, `{"ollamaCloud":false,...}` 실제 모델 형식)을 주고 `Reply` 변형과 `result.is_ok()`를 질의별로 단언. Act 25여 개의 (명령, 인자) 표 검사와 `disconnected()` 검사를 추가.

### 확인 명령 제안

`cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- settings_tests` 후, `settings.rs` call()의 `AiTokens` 명령 문자열을 일부러 바꾸는 변이로 통과하는지 확인(통과하면 검사가 약함).

### 반증 검증 사유

settings.rs:777은 다섯 질의 모두에 json!({})를 넣고, 779-786은 or-패턴 matches!라서 Ok/Err 구분도 질의-Reply 짝 확인도 하지 않습니다. request_reply(383-541)의 decode 타입이나 Reply 변형을 바꿔도 이 검사는 통과합니다. AiModels/CliStatus/HooksStatus 조회, 비밀 값 Act, plugin_uninstall, sync_download, settings_update, disconnected()에도 검사가 없습니다(테스트 모듈 612-789 전체를 확인함). 하지만 failureScenario의 첫 예와 suggestedCheck는 틀렸습니다. 775행 assert_eq!(calls[0].0, command)가 다섯 질의의 명령 이름을 확인하므로, AiTokens arm을 agent_cli_status로 바꾸면 검사가 실패합니다. 인자 키(pluginId, pat, agentName, provider/token, password, force, patch, sourcePath)는 src/shared/api/bindings.ts 385/390/394/470/776/817/819/839/884/930과 대조해 모두 맞으므로 지금 실제 결함은 없습니다. 약한 검사일 뿐이라 low로 낮춥니다.

## settings-3 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-domains/settings.rs:729`
- 제목: 거부 toast 검사가 검사 안에서 만든 오류를 그대로 단언하고 실제 서버 오류 형태를 거치지 않음

### 근거

settings.rs:742 `AppError::Forbidden("remote command rejected")`를 직접 만들고 749에서 같은 문자열을 toast 제목으로 단언. `locale()`(658-665)은 messages가 비어 있음. 실제 서버 거부는 crates/taide-remote/src/command-policy.rs:66 `AppError::localized(Forbidden, "error.remote.denied...", fallback).with_arg("command", name)`이고 en.json/ko.json 183-193행의 `{{command}}` 치환 문구를 거쳐야 함. 경로도 `LspInstall` 하나뿐이며 `remote_issue_link`(`remote.startFailed`)·`remote_set_password`(`remote.passwordSaveFailed`)·`ai_set_token`·`sync_connect` toast는 remote-web 쪽 검사가 없음.

### 실패 시나리오

`show_notice`의 `Notice::Error` arm이 Localized 오류의 `{command}` 치환이나 fallback 선택을 잘못해도(예: 제목이 빈 문자열) 이 검사는 통과함. QA 1절 표의 '거부 동작은 원본처럼 오류 toast | host 검사 단언'은 이 한 경로만 근거임(7절에 일부 인정).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

서버와 같은 `AppError::localized(...).with_arg("command",...)`를 `serde_json::to_value`로 직렬화해 `Sections::response`에 넣고, `error.remote.denied*` 키가 든 locale로 toast 제목을 단언. `RemoteIssueLink`/`RemoteSetPassword` 키 toast도 추가.

### 확인 명령 제안

`cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline -- settings_tests`

### 반증 검증 사유

settings.rs:742에서 AppError::Forbidden("remote command rejected")를 직접 만들고, 749에서 같은 문자열을 단언합니다. 658-665의 locale()은 messages가 비어 있습니다. 실제 서버 거부는 crates/taide-remote/src/command-policy.rs:66의 AppError::localized(Forbidden, key, fallback).with_arg("command", name)입니다. 따라서 toast.rs:1606-1619 describe_error의 Localized 분기(키 조회, 인자 치환, fallback 선택)는 이 검사로 거치지 않고, Forbidden 분기(1623)만 거칩니다. remote_issue_link/remote_set_password toast 경로도 remote-web 검사에 없습니다. QA 7절 121행이 '한 경로만'이라고 일부 인정하지만, 서버 오류 형태를 거치지 않는다는 점은 적혀 있지 않습니다.

## settings-4 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/browser-application.rs:145`
- 제목: Sections 경로의 설정 쓰기가 페이지 닫기 drain과 실패 보고에 포함되지 않음

### 근거

browser-application.rs:145-150 닫기 drain은 `files().has_pending_operations() || has_pending_preferences() || has_pending_theme_mutations() || has_pending_snippet_mutations() || has_pending_app_files()`만 기다리고, 306-327 `observe_close_failure`도 preference·theme·snippet·app-file 실패만 모음. settings.rs:333-336 `UpdateSettings`(RemoteAccess·RemotePasswordOnly·RemoteAllowedHosts)는 `PreferenceWrites`가 아니라 `Sections.pending`으로 가며 `Sections`에는 `is_pending()`이나 닫기 실패 API가 없음. 같은 `settings_update`인데 `Change::Hosted` 계열(AiProvider 등)은 `change_preference`로 가서 drain 대상임.

### 실패 시나리오

원격 Settings에서 'Remote access' 스위치를 켜거나 끈 직후 브라우저 탭을 닫음 -> 닫기 상태기계는 이 쓰기를 기다리지 않고 Ready가 되어 응답과 실패(예: 연결 끊김 Closed)가 보고되지 않음. 쓰기 메시지가 소켓에서 비워지기 전에 닫히면 설정이 저장되지 않고 사용자는 알 수 없음.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`Sections`에 `has_pending_mutations()`/`take_close_failures()`를 두고 `BrowserEditor`가 drain 조건과 `observe_close_failure`에 합침. 또는 `UpdateSettings`를 `change_preference` 경로로 보냄.

### 확인 명령 제안

remote-web host 검사로 `Sections::submit(UpdateSettings)` 직후 `BrowserEditor::has_pending_preferences()`(또는 새 pending API)가 true인지 단언하는 검사를 추가 후 `cargo test ... --features inspection -- browser_application`

### 반증 검증 사유

browser-application.rs:145-150의 drain 조건은 files/preferences/theme/snippet/app_files만 보고, 306-332 observe_close_failure도 preference/app_file/snippet/theme 실패만 모읍니다. settings.rs:333-336 UpdateSettings는 Sections.pending(130)으로만 가고, Sections에는 pending 조회 API가 없습니다(149-184). UpdateSettings를 내는 곳은 settings-sections-view.rs:2888(RemoteAccess), 2953(RemotePasswordOnly), 3304/3312(RemoteAllowedHosts)입니다. 다만 crates/taide-remote/src/policy.rs:31-37 strip_remote_gated_settings_patch가 원격의 remote_password_only_login·remote_allowed_hosts 패치를 지우므로 그 둘은 어차피 무효입니다. 실제로 drain에서 빠져 잃을 수 있는 쓰기는 RemoteAccess 하나뿐이라 low가 맞습니다.

## settings-7 (confirmed, low, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-settings-h1.md:13`
- 제목: QA 판정이 '원격 데이터로 보임'을 host 검사 3건이 확인한 것처럼 적음

### 근거

h1.md:13 '5 section이 원격 데이터로 보임 | 구현, host 검사 3건', h1.md:83 '해당 Reply로 완료되는지 단언', 기능표 remote-settings-1 행의 '응답을 Reply로 디코드'. 실제 settings.rs:677-725 검사는 TOC trace의 존재만 보며 section 본문이 그려졌는지·데이터가 화면에 쓰였는지는 보지 않고, 753-788 검사는 `{}` 응답으로 디코드 실패 Reply만 만들어 variant 이름만 확인함(settings-2). 거부 toast도 한 경로(`lsp_install`)뿐임.

### 실패 시나리오

기능표의 'partial' 근거가 자동 검사로 실데이터 표시와 디코드까지 확인된 것으로 읽힘. 실제로는 TOC 제목 5개·명령 이름 5개·`lsp_install` toast 1개만 확인되어, 응답 모델 디코드 오류나 section 본문 미표시가 있어도 검사가 잡지 못함.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

QA 1절 표의 판정 문구를 '명령 이름과 TOC 구성만 host 검사, 데이터 표시와 디코드는 미검증'으로 바꾸거나 settings-2 검사를 보강한 뒤 유지.

### 확인 명령 제안

문서 대조: `rg -n "host 검사" docs/quality-assurance/2026-12-04-native-lane-rw-settings-h1.md` 와 settings.rs 검사 3건의 단언 목록 비교.

### 반증 검증 사유

QA h1.md:13은 '5 section이 원격 데이터로 보임 | 구현, host 검사 3건'이고, 83행은 '해당 Reply로 완료되는지 단언'이라고 적었습니다. 실제 settings.rs:676-726 검사는 TOC trace의 field 이름만 확인하고 데이터 표시는 보지 않습니다(Settings::default, 응답 주입 없음). 753-788 검사는 {} 응답으로 Vec 디코드 실패가 나는 Reply의 변형 이름만 or-패턴으로 확인합니다. 거부 toast도 lsp_install 한 경로입니다(729-750). 원격 데이터가 보이는지와 디코드는 자동 검사로 확인되지 않았으므로 판정 문구가 과장입니다. 6절 8번에서 실기 미확인이라고 적었지만, 1절 표는 host 검사로 덮인 것처럼 읽힙니다.
