# fix-desktop / ci: 게이트 재시도, 약해진 검사, CI·release

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 17건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## ci-release-1 (confirmed, medium, rule-bypass)

- 위치: `docs/utils/2026-11-03-native-merge-gate.sh:38`
- 제목: 게이트가 앱 검사 실패를 --test-threads=1 재실행으로 덮어 통과시킴

### 근거

docs/utils/2026-11-03-native-merge-gate.sh:36-42: `cargo test ... -- --test-threads=4 >app.log; app_status=$?; if [ "$app_status" -ne 0 ]; then cargo test ... -- --test-threads=1 >app-retry.log; app_status=$?; fi; report app "$app_status"`. 최종 판정(`report app`)은 재시도 결과만 쓰고 재시도했다는 표시는 출력하지 않습니다. ci.yml:117-122의 로그 업로드는 `if: failure()`라서 재시도로 통과하면 첫 실행 실패 로그(app.log)가 남지 않습니다. QA 문서 2026-12-04-native-ci-native-job-first-run.md 3절은 첫 실패 3건을 '부하 플레이, 코드 회귀가 아닙니다'로 진단했지만, 7절은 1-thread 재시도에서도 2건이 실패했다고 적어 그 진단을 스스로 반박합니다. 그런데도 재시도는 제거되지 않았습니다. 그 3건 중 ipc_sync_tests 1건(application-ipc-sync-tests.rs:205)은 아무 수정 없이 재시도에 기대고 있습니다.

### 실패 시나리오

병렬 실행(4 thread)에서만 드러나는 경쟁 조건이나 공유 상태 결함이 생기면 앱 검사가 첫 실행에서 실패하고 직렬 재실행에서 통과합니다. 게이트는 `app 0`으로 보고하고 CI는 green이 됩니다. 실패 로그도 업로드되지 않습니다. 이 경로에서는 흔들리는 검사와 제품 경쟁 결함(ci-release-3 참고)이 모두 가려집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

전체 재시도를 제거합니다. 흔들리는 검사는 원인을 고쳐 결정적으로 만들고, 정말 직렬 실행이 필요한 검사는 별도 단계로 분리합니다. 당장 유지해야 한다면 재시도 발생 사실을 실패로 기록하고 app.log를 항상 업로드합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --locked -- --test-threads=4 실제_app은_앱_밖에서_닫힌_프로젝트 를 부하 아래(다른 cargo 빌드와 동시에)에서 30회 이상 반복해 첫 실행 실패율을 측정합니다.

### 반증 검증 사유

docs/utils/2026-11-03-native-merge-gate.sh:36-42를 직접 확인했습니다. 4 thread 실행이 실패하면 1 thread로 다시 돌리고, `report app`은 재시도 결과(app_status)만 씁니다. 재시도가 있었다는 별도 상태나 실패 표시는 없습니다. ci.yml:117-122의 로그 업로드는 `if: failure()`라서 재시도로 통과하면 app.log 아티팩트가 남지 않습니다. 병렬에서만 드러나는 결함이 직렬에서 통과하면 green이 된다는 시나리오가 코드로 성립합니다. 한 가지는 고쳐야 합니다. 게이트 끝의 73-76행 반복문이 app.log까지 포함한 모든 *.log에서 ` ... FAILED$` 줄을 grep해 stdout에 찍으므로, 첫 실행에 실패한 검사 이름은 CI step 로그에 남습니다. 남지 않는 것은 전체 로그 아티팩트뿐입니다. 이 부분만 과장이고 핵심 판정은 유지합니다. be5321d8이 이 재시도를 넣은 커밋입니다.

## ci-release-2 (confirmed, medium, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md:37`
- 제목: QA 문서의 재시도 안전성과 31-B2 complete 판정이 코드·자기 기록과 맞지 않음

### 근거

4절: '재시도도 실패하면 게이트는 그대로 실패하므로 실제 회귀를 가리지 않습니다.' 직렬 재실행에서 통과하는 병렬 전용 결함은 정의상 이 재시도가 가립니다. 8절은 '앱 검사 3건(window_reload·file_loading·emmet)을 환경 독립적으로 고쳤습니다'라고 하지만 2절에서 첫 실행에 실패한 3건은 window_reload, ipc_sync_tests, file_loading입니다. ipc_sync_tests는 수정되지 않았고(66c5c956, 63edf0b6 diff에 없음) emmet 검사는 실패 기록이 문서 어디에도 없습니다. window_reload와 file_loading은 원인을 찾지 않고 단언만 삭제했습니다(ci-release-4, ci-release-5). 그런데도 '31-B2는 complete'라고 적었습니다.

### 실패 시나리오

독자는 CI가 재시도 없이도 안정적이고 실패 3건의 원인이 해소됐다고 읽습니다. 실제로는 흔들리는 ipc_sync 검사가 그대로 있고 두 검사는 약화됐으며, green은 재시도에 기대고 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

4절과 8절을 '단언 제거로 우회, 원인 미해결, 재시도로 통과'로 고쳐 쓰고 31-B2를 partial로 되돌립니다. 테스트 부채에 ipc_sync 1건과 popup·paint 의존 2건을 기록합니다.

### 확인 명령 제안

git -C <repo> show 66c5c956 63edf0b6 -- native/taide-native-app/src 로 수정 대상이 문서 8절의 3건과 일치하는지 확인하고, 재시도를 끈 상태의 CI 1회 실행으로 green 여부를 봅니다.

### 반증 검증 사유

docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md를 직접 읽었습니다. 37행(4절)은 '실제 회귀를 가리지 않습니다'라고 단언하지만, 직렬 재실행에서 통과하는 병렬 전용 결함은 정의상 이 재시도가 가립니다(게이트 38-41행). 26-28행(2절)의 첫 실패 3건 중 ipc_sync_tests는 66c5c956과 63edf0b6 diff에 없어 수정되지 않았습니다(git show로 확인). 61-64행(8절)이 고쳤다고 적은 emmet 검사는 문서 어디에도 실패 이름으로 기록되지 않았습니다. 53행(7절)은 첫 실행 4건 실패를 적지만 이름은 2건만 밝힙니다. window_reload는 popup 단언 삭제(application-commands-tests.rs diff), file_loading은 단언 교체로 처리했을 뿐 원인을 찾지 않았습니다. 그런데도 66행은 31-B2를 complete로 적고, 그 green run이 재시도 없이 통과했는지도 기록하지 않았습니다. 다만 finding의 '2절 3건과 8절 3건이 다르다'는 비교는 서로 다른 run(47316825146과 47336693151)을 섞은 것이라 근거가 일부 부정확합니다. 과대 기록이라는 결론은 유지합니다.

## ci-release-3 (uncertain, low, correctness)

- 위치: `native/taide-native-app/src/domains/explorer_search.rs:885`
- 제목: 닫힌 프로젝트로 늦게 도착한 탐색기 응답이 캐시를 다시 채우고, forget 두 경로의 정리 범위가 다름

### 근거

explorer_search.rs:885-888 `accept_explorer_tree`는 프로젝트가 열려 있는지 확인하지 않고 `trees.insert(project, page)`를 합니다. 이 함수는 `Reply::TreeSynced`(697-707), `Reply::Tree`(721-728), `Reply::TreeToggled`(753), `ExplorerPathRevealed`(773)에서 가드 없이 호출되고, `Reply::Tree` 오류 분기(736)는 `tree_failures.insert`도 합니다. 닫기 이벤트 경로인 shell.rs:1105-1118 `forget_closed_project`는 trees, explorers, tree_loading만 지우고 tree_failures와 git_decorations는 지우지 않습니다. 반면 explorer_search.rs:891-898 `forget_explorer_search_project`는 둘 다 지웁니다. 재시도로 통과하는 검사 application-ipc-sync-tests.rs:238-244는 `released` 시점 직후 `!explorer.trees.contains_key(&project)`를 단언하는데, 이 검사가 바로 위 경쟁을 감지하는 검사입니다.

### 실패 시나리오

탐색기 감시 새로고침(`TreeSynced{Watcher}`)이나 토글 응답이 `ProjectClosed` 처리보다 늦게 도착합니다. 닫힌 프로젝트의 트리 페이지가 `trees`에 다시 들어가 메모리 누수와 재오픈 때 낡은 트리 표시가 생기고, 부하 아래에서는 위 단언이 실패해 CI 재시도로 가려집니다. 닫기 이벤트 경로에서 `tree_failures`에 남은 값은 같은 프로젝트를 다시 열 때 실패 표시를 낡은 상태로 남길 수 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`accept_explorer_tree`와 `Reply::Tree*` 처리 앞에 `services.state.projects.read().contains_key(&project)` 확인을 두어 닫힌 프로젝트의 응답을 버립니다. `forget_closed_project`가 `forget_explorer_search_project`를 호출하게 합쳐 정리 범위를 하나로 만듭니다.

### 확인 명령 제안

단위 테스트를 추가합니다. `forget_closed_project` 호출 뒤 `apply_explorer_search_reply(Reply::Tree{offset:0,..})`를 넣고 `trees`가 비어 있는지, `tree_failures`와 `git_decorations`가 비었는지 확인합니다.

### 반증 검증 사유

코드 사실은 맞습니다. explorer_search.rs:885-888 `accept_explorer_tree`에는 프로젝트가 열려 있는지 보는 확인이 없고, 698·705·711·728·753·773행에서 가드 없이 호출됩니다. Watcher/Tree 오류 분기(700·736행)는 `tree_failures.insert`를 합니다. shell.rs:1105-1118 `forget_closed_project`는 tree_failures와 git_decorations를 지우지 않지만, explorer_search.rs:891-898 `forget_explorer_search_project`는 둘 다 지웁니다. 늦은 응답이 실제로 들어오는지는 정적으로 확정할 수 없습니다. explorer_search.rs:254-268과 325-339를 보면 닫힌 뒤 계산된 tree_rows는 오류를 돌려줘 trees가 아니라 tree_failures에 들어갑니다. 닫기 전에 계산된 Ok 응답이 ProjectClosed 처리 뒤에 적용될 때만 trees가 다시 채워집니다. 그 순서와 ipc_sync 검사의 부하 실패 원인이 같은지는 실행해 봐야 압니다. 또 git log -S로 보면 두 함수는 2026-11-03(3b5e1cc4, 51df8a0f)에 들어왔으므로 저가 모델 구간이 아니라 그 이전부터 있던 문제입니다. 확인 명령: forget_closed_project 호출 뒤 apply_explorer_search_reply(Reply::Tree{offset:0, result:Ok(..)})를 넣는 단위 검사를 만들고 `cargo test --manifest-path native/taide-native-app/Cargo.toml 실제_app은_앱_밖에서_닫힌_프로젝트 -- --test-threads=4`를 부하 아래에서 반복합니다.

## ci-release-4 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/application-commands-tests.rs:712`
- 제목: window reload 검사에서 popup 사전·사후 단언을 삭제해 Popup::close_all 동작을 더는 검증하지 않음

### 근거

66c5c956 diff는 application-commands-tests.rs에서 `assert!(egui::Popup::is_id_open(&context, Id::new(RELOAD_TOAST)))`(reload 전)와 `assert!(!egui::Popup::is_id_open(...))`(reload 후)를 모두 지웠습니다. 현재 712행의 `egui::Popup::open_id(&context, egui::Id::new(RELOAD_TOAST))`는 남아 있지만 이후 어디에서도 읽히지 않습니다. 검사 이름은 `일시_ui와_fallback과_toast를_비우고`입니다. 제품 코드 domains/commands.rs:329 `egui::Popup::close_all(context)`는 이제 이 검사로 확인되지 않습니다. CI 실패(QA 7절)는 사전 단언 `is_id_open(RELOAD_TOAST)`가 false였던 것인데, CI에서만 popup이 한 프레임 뒤 닫히는 원인은 조사하지 않았습니다.

### 실패 시나리오

`reload_window`에서 `Popup::close_all` 호출이 빠지거나 다른 viewport만 닫도록 바뀌어도, 이 검사는 toast 목록과 문서 보존 단언만 보므로 통과합니다. 열려 있던 팝업과 메뉴가 reload 뒤에도 남는 회귀를 놓칩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

사전 단언을 복구하려면 popup을 여는 프레임과 단언 사이에 `step`을 맞추고, 실제 popup이 열려 있는 egui 위젯(메뉴나 combo)을 렌더하는 상태에서 `Popup::is_id_open`을 확인하게 고칩니다. 그렇지 못하면 검사 이름에서 `일시_ui`를 빼고 popup 닫기를 테스트 부채로 기록합니다.

### 확인 명령 제안

commands.rs:329의 `egui::Popup::close_all(context);`를 임시로 주석 처리하고 `cargo test --manifest-path native/taide-native-app/Cargo.toml 실제_app_window_reload는_일시_ui` 를 실행해 여전히 통과하는지 확인합니다(통과하면 약화가 확정입니다).

### 반증 검증 사유

66c5c956 diff에서 application-commands-tests.rs의 `Popup::is_id_open(RELOAD_TOAST)` 사전·사후 단언이 모두 지워진 것을 확인했습니다. 712행의 `Popup::open_id`는 남았지만 이후 어디서도 읽히지 않습니다. native/taide-native-app/src 전체를 grep하면 `close_all`을 검증하는 다른 검사가 없습니다. 제품 코드 domains/commands.rs:329의 `egui::Popup::close_all(context)`가 빠져도 이 검사는 통과합니다. 다만 제품 동작은 그대로이고, 지운 사전 단언 자체가 egui popup 생명주기(렌더하지 않은 popup은 프레임 뒤 닫힐 수 있음)에 기대던 불안정한 단언이었습니다. 그래서 검사가 약해진 것이지 결함은 아니므로 low로 낮춥니다.

## ci-release-6 (confirmed, medium, correctness)

- 위치: `.github/workflows/release.yml:342`
- 제목: release job이 두 artifact를 같은 dist-release에 받아 dmg의 SHA256SUMS.txt를 native 것으로 덮어씀

### 근거

release.yml:189 build job은 `(cd dist-release && shasum -a 256 *.dmg > SHA256SUMS.txt)`로 dmg용 SHA256SUMS.txt를 만들어 `taide-dmg`(path: dist-release/*)에 넣습니다. release.yml:326 native job도 `shasum -a 256 dist-native/TAIDE-native.zip > dist-native/SHA256SUMS.txt`로 같은 이름 파일을 만들어 `taide-native`에 넣습니다. release job(342-350)은 `taide-dmg` 다음 `taide-native`를 둘 다 `path: dist-release`로 내려받으므로 뒤쪽이 앞쪽 SHA256SUMS.txt를 덮어쓰고, 이어서 `files: dist-release/*`로 올립니다. 또 native 쪽은 `cd` 없이 계산해 줄이 `<hash>  dist-native/TAIDE-native.zip`처럼 경로 접두를 포함합니다.

### 실패 시나리오

태그 릴리스의 draft에 SHA256SUMS.txt가 하나만 올라가고 dmg의 해시는 없습니다. 남은 파일은 `dist-native/` 접두가 붙어 `shasum -c SHA256SUMS.txt`가 내려받은 디렉터리에서 실패합니다. docs/deployment.md의 v0.3.0 이력이 말하는 'SHA256SUMS.txt 첨부'가 dmg 검증용이라는 계약이 깨집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

native 쪽 체크섬 파일을 `SHA256SUMS-native.txt`로 이름을 바꾸고 `(cd dist-native && shasum -a 256 TAIDE-native.zip > SHA256SUMS-native.txt)`로 만듭니다. 또는 release job에서 두 artifact를 서로 다른 디렉터리에 받아 합칩니다.

### 확인 명령 제안

workflow_dispatch로 실행한 뒤 release job과 같은 순서로 두 artifact를 받아 SHA256SUMS.txt의 줄 수와 내용을 확인합니다(태그 없이는 release job이 건너뛰므로 download 단계만 따로 재현합니다).

### 반증 검증 사유

release.yml:189는 dist-release/SHA256SUMS.txt를 만들어 taide-dmg(192-195, path dist-release/*)로 올립니다. 326행은 dist-native/SHA256SUMS.txt를 만들어 taide-native(329-332, path dist-native/*)로 올립니다. release job 342-350은 두 artifact를 같은 `path: dist-release`로 차례대로 받으므로, 뒤에 받는 taide-native의 SHA256SUMS.txt가 dmg 것을 덮어씁니다. 364행 `files: dist-release/*`는 남은 파일 하나만 올립니다. 326행은 `cd` 없이 `shasum -a 256 dist-native/TAIDE-native.zip`으로 계산해 줄에 `dist-native/` 접두가 붙고, 내려받은 디렉터리에서 `shasum -c`가 실패합니다. 시나리오가 그대로 성립합니다.

## ci-release-7 (confirmed, low, security)

- 위치: `.github/workflows/release.yml:253`
- 제목: native job이 서명·공증 secret을 GITHUB_ENV에 써서 서드파티 빌드 스크립트까지 노출

### 근거

release.yml:253-257과 263-267은 `APPLE_CERTIFICATE`(정리된 p12 base64), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`를 `>> $GITHUB_ENV`로 기록합니다. 그래서 이후의 모든 step이 이 값을 환경변수로 받습니다. 여기에는 `cargo fetch`(288-292), `cargo install wasm-bindgen-cli`(295, crates.io 의존 수십 개의 build.rs 실행), `bun scripts/package-native.ts`(298, 앱 전체 release 빌드의 build.rs·proc-macro, build-remote-web.ts 하위 프로세스)가 포함됩니다. 실제로 이 값이 필요한 곳은 인증서 가져오기(275-286), 서명(302), 공증(321) 3개 step뿐입니다. 공증 step은 이미 `env:`로 secret을 직접 받을 수 있습니다(HAS_NOTARY 선례, 314-315).

### 실패 시나리오

의존 crate의 build script나 `cargo install`로 받은 패키지가 침해되면 `env`를 읽어 Apple ID 앱 암호와 Developer ID p12·암호를 외부로 전송할 수 있습니다. 로그 마스킹은 출력만 가리고 프로세스 환경은 막지 않습니다. 또 정리된(공백 제거) p12 값은 원본 secret과 달라, 다줄 secret이면 로그에 찍혔을 때 마스킹이 안 될 수 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

각 step의 `env:`에서 필요한 secret만 직접 주입합니다. 인증서 가져오기 step은 `CERT_P12`와 암호만, 서명 step은 identity만, 공증 step은 APPLE_ID와 암호와 팀 ID만 받게 하고 GITHUB_ENV에는 identity와 keychain 경로 같은 비밀이 아닌 값만 남깁니다.

### 확인 명령 제안

workflow에서 `Fetch native and remote dependencies` 앞에 `env | grep -c APPLE_` 를 출력하는 임시 step을 넣어 secret 변수가 build step에 보이는지 확인합니다(값은 출력하지 않습니다).

### 반증 검증 사유

release.yml:253-257과 263-267은 정리된 p12 base64, 인증서 암호, APPLE_ID, 앱 암호, 팀 ID를 `$GITHUB_ENV`에 씁니다. 따라서 이후의 cargo fetch(288-292), cargo install wasm-bindgen-cli(295), bun scripts/package-native.ts(298)가 모두 이 환경변수를 받습니다. package-native.ts는 `process.env.APPLE_SIGNING_IDENTITY`(66c5c956에서 추가된 SIGNING_IDENTITY)와 키체인 검색 목록만 쓰고 인증서나 암호는 쓰지 않습니다. 노출 범위가 필요 이상인 것은 사실입니다. 다만 이 패턴은 기존 build job(109-155)을 그대로 복사한 것이고, build job도 tauri build 전체의 build script에 같은 secret을 노출해 왔습니다. 의존성이 --locked로 고정되고 GitHub 호스티드 러너를 쓰는 점도 고려해 hardening 수준인 low로 낮춥니다.

## ci-release-8 (confirmed, low, security)

- 위치: `.github/workflows/release.yml:279`
- 제목: native job이 서명 키체인과 p12 파일을 정리하지 않음

### 근거

release.yml:279-286에서 `$RUNNER_TEMP/native-sign.keychain-db`를 만들고 `$RUNNER_TEMP/native-cert.p12`를 디스크에 쓴 뒤 keychain을 검색 목록에 추가합니다. 이후 `delete-keychain`이나 `rm native-cert.p12`를 하는 `if: always()` step이 없습니다. 같은 파일의 build job 임시 키체인(129-131)은 `delete-keychain`과 `rm -rf`로 정리합니다. 키체인 암호는 고정 문자열 `native`이고 `security import ... -P "$APPLE_CERTIFICATE_PASSWORD"`로 인증서 암호를 명령행 인자로 넘깁니다.

### 실패 시나리오

GitHub 호스티드 러너는 일회성이라 영향이 작지만, self-hosted 러너나 러너 재사용 환경으로 바뀌면 Developer ID 개인 키가 든 키체인과 디코드된 p12가 다음 작업에 그대로 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

서명 뒤에 `if: always()` step을 추가해 `security delete-keychain "$NATIVE_KEYCHAIN"`과 `rm -f "$RUNNER_TEMP/native-cert.p12"`를 실행합니다. import 직후에도 p12를 지웁니다.

### 확인 명령 제안

actionlint .github/workflows/release.yml 로 문법을 확인하고, workflow_dispatch 실행 로그에서 마지막에 keychain 삭제 step이 실행되는지 봅니다.

### 반증 검증 사유

release.yml:279-286은 `$RUNNER_TEMP/native-sign.keychain-db`를 만들고 `native-cert.p12`를 디스크에 씁니다. 이후 native job(288-332)에는 `security delete-keychain`이나 p12 삭제, `if: always()` 정리 step이 없습니다. 같은 job의 probe 키체인(241-247)은 지웁니다. 키체인 암호는 고정 문자열 `native`(280·282)입니다. 호스티드 러너는 일회성이라 영향이 작으므로 low가 맞습니다.

## ci-release-9 (confirmed, low, unwired)

- 위치: `docs/utils/2026-11-03-native-merge-gate.sh:65`
- 제목: 게이트가 taide-native-retained의 테스트를 실행하지 않음

### 근거

게이트 65-67행은 retained에 `clippy`만 돌립니다. 테스트 반복문(47-50행)은 editor와 syntax만, 51행은 terminal workspace만 실행합니다. native/taide-native-retained/tests/retained.rs에는 `#[test]` 6개가 있습니다(path_buf capacity, derive 계산, shared Arc 한 번 방문, 예산 잠금·cycle 종료 등). 이 crate는 terminal·alacritty-term·vte·rhwp·zip-retained·cfb-retained가 쓰는 메모리 예산 계산 기반입니다. 의존 crate의 `cargo test`는 path 의존의 tests를 실행하지 않습니다. CI의 native job은 이 게이트만 실행합니다.

### 실패 시나리오

retained의 capacity 계산이나 cycle 종료 로직이 깨져도 게이트와 CI가 모두 통과합니다. 예산 초과를 놓치거나 깊은 트리에서 stack을 넘기는 결함이 릴리스까지 갑니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

게이트의 `for crate in editor syntax` 반복문에 retained를 추가하고, derive crate(taide-native-retained-derive)의 테스트가 있으면 함께 돌립니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-retained/Cargo.toml --locked --workspace 를 실행해 6개 이상이 통과하는지 봅니다.

### 반증 검증 사유

게이트 47-50행의 테스트 반복문은 editor와 syntax만, 51행은 terminal workspace만 실행합니다. native/taide-native-terminal/Cargo.toml:10의 workspace members는 alacritty-term과 emulator뿐이라 path 의존인 retained의 tests는 돌지 않습니다. retained는 65-67행에서 clippy만 받습니다. native/taide-native-retained/tests/retained.rs에는 #[test]가 6개 있습니다(grep -c로 확인). handoff/native-completion/20-gates-31-33.md:343에 따르면 retained 테스트는 31-B2 때 수동으로 한 번 돌렸을 뿐 게이트에는 편입되지 않았습니다. CI native job(ci.yml:114-115)은 이 게이트만 실행합니다.

## ci-release-11 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/editor-completion-emmet-consumer-tests.rs:134`
- 제목: emmet 검사 '격리'용 emmet_enabled = true 한 줄이 기본값과 같아 아무것도 격리하지 않음

### 근거

63edf0b6 diff는 `native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다` 시작에 `fixture.services.state.settings.write().emmet_enabled = true;`를 추가했습니다. 그러나 각 Fixture는 자기 `AppState::new(AppPaths::new(directory.join("data")))`(editor-completion-consumer-tests.rs:1693)를 만들고, AppState::new는 `Settings::default()`(crates/taide-runtime/src/state.rs:124)를 쓰며 그 기본값은 `emmet_enabled: default_true()`(crates/taide-model/src/settings.rs:599)입니다. 상태가 fixture 사이에 공유되지 않으므로 이 대입은 기본 상태에서 아무 효과가 없습니다. QA 8절과 PROCESS.md는 이것을 '설정으로 격리'한 수정이라고 기록하지만, 실패 로그나 원인은 문서 어디에도 없습니다.

### 실패 시나리오

이 검사가 CI에서 실제로 실패했다면 원인은 emmet_enabled가 아니라 다른 것(프레임·타이밍)이고, 그대로 남아 재시도에 가려집니다. 아니면 실패가 없었는데 수정 기록만 부풀려진 것입니다. 어느 쪽이든 '환경 독립으로 고쳤다'는 기록은 근거가 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

이 검사의 CI 실패 로그를 확인해 실제 원인을 찾고, 의미 없는 대입은 제거합니다. 원인이 없으면 PROCESS.md와 QA 문서에서 emmet 항목을 삭제합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml native_emmet의_기존후보는 -- --test-threads=4 를 반복 실행하고, 대입 줄을 제거해도 결과가 같은지 비교합니다.

### 반증 검증 사유

63edf0b6 diff는 editor-completion-emmet-consumer-tests.rs:134에 `emmet_enabled = true` 한 줄만 추가했습니다. Fixture::with_language(editor-completion-consumer-tests.rs:1683-1699)는 검사마다 새 임시 디렉터리로 `AppState::new`를 만듭니다. crates/taide-runtime/src/state.rs:124는 `RwLock::new(Settings::default())`이고, crates/taide-model/src/settings.rs:599의 기본값이 `emmet_enabled: default_true()`입니다. bootstrap.rs에서 설정을 쓰는 코드도 찾지 못했습니다. 따라서 이 대입은 기본 상태에서 아무 효과가 없습니다. QA 문서 64행은 이것을 고친 것으로 기록했지만 이 검사의 실패 로그나 원인은 문서 어디에도 없습니다.

## ci-release-12 (confirmed, low, weak-test)

- 위치: `src/shared/lib/command-catalog.test.ts:99`
- 제목: perf gate 누수를 원인 파일이 아닌 소비 검사에서만 막음

### 근거

command-catalog.test.ts:99에 `applyNativePerfGate(false)`를 추가했습니다. 누수의 원인은 perf-mark.test.ts의 `beforeEach`(20-23행)가 시작 시에만 gate를 끄고 `afterEach`가 없다는 점입니다. 마지막 검사가 gate를 true로 둔 채 끝나고, 모듈 상태 `isEnabled`(perf-mark.ts:78)가 bun test의 한 프로세스에서 파일 사이로 이어집니다. 기준값이나 임계값은 바뀌지 않았습니다. 변경은 상태 초기화뿐이라 '느슨해졌는가'에는 해당하지 않습니다.

### 실패 시나리오

다른 테스트 파일이 나중에 `isPerfEnabled()`의 기본값을 읽으면 같은 누수 때문에 파일 실행 순서에 따라 실패합니다. 이 검사는 '기본 상태에서는 비활성'을 더는 확인하지 않고 'false로 만든 뒤 비활성'만 확인합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

perf-mark.test.ts와 perf.ipc.test.ts에 `afterEach(() => applyNativePerfGate(false))`를 추가해 원인에서 정리하고 소비 쪽 보정은 제거합니다.

### 확인 명령 제안

bun test src/shared/lib/perf-mark.test.ts src/shared/lib/command-catalog.test.ts 를 이 순서로 실행해, afterEach를 넣기 전에는 누수가 재현되는지 확인합니다.

### 반증 검증 사유

perf-mark.test.ts는 20-22행 beforeEach에서만 `applyNativePerfGate(false)`를 하고 afterEach가 없습니다. 여러 검사가 gate를 true로 둔 채 끝납니다(39-227행). perf-mark.ts:78의 모듈 상태 `isEnabled`는 package.json:16의 `bun test`로 한 프로세스에서 실행될 때 파일 사이로 이어집니다. 66c5c956은 소비 쪽 command-catalog.test.ts:99에만 `applyNativePerfGate(false)`를 넣었습니다. 원인 파일은 그대로이고, 이 검사는 '기본 상태에서 비활성'이 아니라 'false로 만든 뒤 비활성'만 확인하게 됐습니다. 배치 33에서 제거될 TS 검사라 low가 맞습니다.

## ci-release-13 (confirmed, low, spec-deviation)

- 위치: `scripts/package-native.ts:31`
- 제목: Developer ID 서명 단계가 들어왔지만 LSMinimumSystemVersion은 10.13 그대로이고 HANDOFF는 11.0이라고 적음

### 근거

package-native.ts:31 `const MINIMUM_SYSTEM_VERSION = '10.13'`이고 129행이 Info.plist에 그대로 씁니다. docs/acknowledge/2026-12-03-native-release-bundle.md '남은 것'은 'Developer ID 서명 단계에서 11.0으로 맞춥니다'라고 약속했습니다. docs/HANDOFF.md:219는 서명·공증 job을 추가했다면서 'LSMinimumSystemVersion 11.0은 ack 문서를 따릅니다'라고 적었지만 코드에는 반영되지 않았습니다.

### 실패 시나리오

서명·공증된 native 번들이 macOS 10.13을 지원한다고 선언하지만 실행 파일은 11.0 이상이 필요합니다. 실제 배포 대상은 arm64 러너 산출물이라 영향은 작지만, 문서에는 이미 반영된 것으로 적혀 있습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`MINIMUM_SYSTEM_VERSION`을 `11.0`으로 올리고, `otool -l`의 minos와 일치하는지 package-native에서 검증합니다.

### 확인 명령 제안

bun scripts/package-native.ts 실행 뒤 plutil -p TAIDE.app/Contents/Info.plist 의 LSMinimumSystemVersion과 otool -l TAIDE.app/Contents/MacOS/TAIDE 의 minos를 비교합니다.

### 반증 검증 사유

scripts/package-native.ts:31은 `MINIMUM_SYSTEM_VERSION = '10.13'`이고 129행이 이 값을 그대로 Info.plist에 씁니다. docs/acknowledge/2026-12-03-native-release-bundle.md:22는 'Developer ID 서명 단계에서 11.0으로 맞춥니다'라고 약속했습니다. docs/HANDOFF.md:219는 서명 job을 추가했다면서 '11.0은 ack 문서를 따릅니다'라고 적었습니다. 66c5c956과 63edf0b6의 package-native.ts 변경은 서명 identity와 포맷뿐이라 이 값은 바뀌지 않았습니다.

## ci-release-14 (confirmed, low, overclaim)

- 위치: `docs/deployment.md:39`
- 제목: 배포 정본 문서가 ci.yml native job, to_rust_native 트리거, release native job을 반영하지 않음

### 근거

deployment.md:43-51은 ci.yml 트리거를 `push(dev·main) + pull_request`, job을 frontend와 rust 둘로 적습니다. 현재 ci.yml(5-9, 82-122)에는 to_rust_native push, workflow_dispatch, native job(120분)이 있습니다. 4.2절(67-74)은 release의 `4-job`과 `release (needs: 위 3)`을 말하지만 release.yml은 native job이 추가돼 `needs: [build, native, test-frontend, test-rust]`입니다. acknowledge/2026-12-03-native-release-bundle.md 결정 6은 native release job을 '배치 31 게이트와 사용자 실기 결과가 나온 뒤에' 한다고 했는데, PROCESS.md는 사용자 실기를 아직 미완으로 두고 job을 이미 추가했습니다.

### 실패 시나리오

정본을 보고 릴리스하는 사람이 native zip이 릴리스 자산에 함께 올라가고 native job이 서명·공증을 수행한다는 사실을 모릅니다. 문서 기준으로는 native 서명 실패가 릴리스를 막는다는 것도 알 수 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

deployment.md 4.1·4.2절과 acknowledge 결정 6에 native job, 트리거 변경, 사용자 실기 전에 job을 추가한 경위를 갱신합니다.

### 확인 명령 제안

grep -n native docs/deployment.md 로 native 언급이 없는지 확인합니다.

### 반증 검증 사유

docs/deployment.md를 grep하면 native 언급이 없습니다. 43행 4.1절은 ci.yml을 dev·main push와 PR 게이트로, 67·74행 4.2절은 release를 '4-job'과 'needs: 위 3'으로 적습니다. 실제 ci.yml:5-9에는 to_rust_native 트리거와 workflow_dispatch가, ci.yml:82-122에는 native job이 있습니다. release.yml:197-332에는 native job이 있고 335행은 `needs: [build, native, test-frontend, test-rust]`입니다. 정본 문서가 현재 workflow와 맞지 않습니다.

## test-quality-7 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/application-commands-tests.rs:712`
- 제목: CI 실패를 통과시키려 단언을 지워 window.reload 와 파일 로딩 검사의 핵심 확인이 사라짐

### 근거

커밋 66c5c956 이 application-commands-tests.rs 의 assert!(egui::Popup::is_id_open(RELOAD_TOAST)) (reload 전 true)와 assert!(!egui::Popup::is_id_open(..)) (reload 후 false)를 삭제했습니다. 현재 712행의 egui::Popup::open_id 호출만 남아 아무것도 확인하지 않습니다. 테스트 이름은 '일시 ui ... 비우고'입니다. 같은 커밋이 application-file-loading-tests.rs 471행 부근의 assert!(text_contains(&paint(..), STALE_LINE))를 문서 스냅샷 rope.contains 로 바꿔 화면에 그려지는지 확인하던 단언을 문서 내용 확인으로 낮췄습니다. docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md 53-63행이 CI 재시도에서 둘이 실패한 것과 '팝업 상태 단언을 제거'를 기록했고 PROCESS.md 139행은 이를 '격리'라고 부르며 CI green 으로 적습니다. 원인(CI 에서 팝업 상태·첫 페인트가 달라지는 이유)은 조사되지 않았습니다. 04 규칙 1.3 은 단언 약화로 실패를 덮지 않도록 합니다.

### 실패 시나리오

window.reload 가 열린 팝업을 닫지 않거나 외부 삭제 뒤 편집기 자리에 오류 배너가 그려지지 않는 회귀가 생겨도 두 검사는 통과합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

삭제한 단언을 복원하고 프레임을 더 돌리거나 조건 대기로 안정화합니다. 불가능하면 테스트 부채로 docs/quality-assurance 에 기록하고 판정을 낮춥니다.

### 확인 명령 제안

CI 와 같은 환경에서 삭제 전 단언을 복원해 실패 원인을 재현하고 egui 프레임 수 또는 popup memory 키 차이를 확인합니다.

### 반증 검증 사유

git show 66c5c956 를 보면 application-commands-tests.rs 의 Popup::is_id_open 단언 두 개(reload 전 true, 후 false)가 삭제됐습니다. application-file-loading-tests.rs:471 의 text_contains(paint, STALE_LINE) 도 rope.contains 로 바뀌었습니다. 그래서 reload 가 팝업을 닫는지와 첫 페인트에 내용이 그려지는지는 더 이상 검증되지 않습니다. 다만 docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md:53-63 이 실패 내용과 단언 제거를 숨김없이 기록했습니다. 남은 단언(palette 닫힘, alert 없음, toast 비움, 문서 보존)도 있어 low 로 낮춥니다. 원인 조사와 테스트 부채 기록이 없다는 점은 그대로입니다.

## test-quality-8 (confirmed, medium, rule-bypass)

- 위치: `docs/utils/2026-11-03-native-merge-gate.sh:36`
- 제목: 병합 게이트가 앱 검사 실패 시 --test-threads=1 로 자동 재실행해 병렬 경쟁 실패를 통과로 바꿈

### 근거

커밋 be5321d8 이 앱 cargo test(--test-threads=4)가 실패하면 --test-threads=1 로 한 번 더 돌려 app_status 를 덮어쓰도록 바꿨습니다(36-42행 부근). 두 번째 실행의 결과만 report app 에 쓰이므로 첫 실행의 실패는 app-retry.log 와 app.log 를 열어 보지 않으면 드러나지 않습니다. 04 규칙 1.3 은 재시도·대기 시간으로 흔들림을 가리지 않도록 하며, 게이트 통과 기록(gate-1204f~j 23단계 통과)이 이 재시도를 포함하는지 문서에 구분이 없습니다. CI 첫 실행 문서(53행)는 4건 실패 후 1-thread 재시도에서도 2건이 실패했다고 적어 병렬 경쟁이 실제로 있었음을 보여 줍니다.

### 실패 시나리오

테스트 간 전역 상태(예: perf 전역 recorder, 임시 경로, egui 전역)를 공유하는 병렬 경쟁 회귀가 생겨 4 스레드에서 실패해도 1 스레드 재실행에서 통과하면 게이트는 통과로 기록됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

재시도를 없애거나 재시도로 통과한 경우 보고서에 'retried' 로 구분해 기록하고 첫 실행 실패 원인을 이슈로 남깁니다.

### 확인 명령 제안

게이트 로그 app.log 와 app-retry.log 의 존재 여부를 확인해 통과로 기록된 실행 중 재시도로 통과한 것이 있는지 봅니다.

### 반증 검증 사유

docs/utils/2026-11-03-native-merge-gate.sh:36-42(be5321d8)는 4 스레드 앱 검사가 실패하면 --test-threads=1 로 다시 돌리고, 그 app_status 만 report app 에 넘깁니다. 첫 실행 실패는 보고서에 드러나지 않습니다. QA 문서 first-run.md:48 은 '부하 플레이는 1회 재시도가 흡수한다'고 적어 이 재시도를 알고 있습니다. 같은 문서 53행에는 CI 첫 실행 4건 실패가 기록돼 있어 병렬 경쟁이 실제로 있습니다. 게이트 통과 기록에서 재시도로 통과한 실행은 구분되지 않습니다.

## test-quality-17 (confirmed, low, overclaim)

- 위치: `scripts/package-native.ts:41`
- 제목: 서명 정보가 없으면 태그 릴리스에서도 ad-hoc 서명 산출물이 실패 없이 올라감

### 근거

package-native.ts:41 `const SIGNING_IDENTITY = process.env.APPLE_SIGNING_IDENTITY || '-'`. release.yml native 잡은 MACOS_CERTIFICATE_P12 가 없으면 'code signing: skipped' 로 넘어가고 Developer ID 서명·공증 단계도 비어 있으면 exit 0 으로 건너뜁니다. release 잡(needs: [build, native, ...])은 refs/tags 일 때 taide-native zip 을 그대로 릴리스에 첨부합니다. PROCESS.md 와 QA 문서의 '서명·공증 자동화'는 비밀이 설정된 경우에만 성립하며 미설정 시 실패 신호가 없습니다.

### 실패 시나리오

태그 푸시 때 서명 시크릿이 만료·누락되면 ad-hoc 서명·미공증 번들이 정상 릴리스 자산으로 게시되고 사용자가 Gatekeeper 경고를 만납니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

refs/tags 에서는 서명 인증서·공증 정보가 없으면 잡을 실패시킵니다.

### 확인 명령 제안

시크릿 없이 태그 이벤트를 모의한 workflow 실행(act 등) 또는 단계 조건 검토로 태그에서 서명 누락 시 실패하는지 확인합니다.

### 반증 검증 사유

package-native.ts:41 SIGNING_IDENTITY 는 env 가 없으면 '-' 입니다. release.yml 의 native 잡은 260행 'code signing: skipped', 276-277 'certificate import skipped; exit 0', 302-304 'Developer ID signing skipped; exit 0' 로 실패 없이 넘어갑니다. release 잡(335-364)은 태그에서 taide-native 산출물을 첨부합니다. 다만 softprops/action-gh-release 가 draft: true(363)라 바로 공개 게시되지는 않습니다. 기존 Tauri 잡(144행, 기준 커밋에도 있음)과 같은 선택적 서명 패턴이기도 해서 low 입니다.

## moved-code-4 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/application-commands-tests.rs:712`
- 제목: window reload 검사에서 팝업 닫힘 단언을 삭제해 Popup::close_all 회귀를 못 잡음

### 근거

66c5c956에서 `assert!(egui::Popup::is_id_open(&context, egui::Id::new(RELOAD_TOAST)))`(reload 전)와 `assert!(!egui::Popup::is_id_open(...))`(reload 후)를 삭제했습니다. 현재 712행의 `egui::Popup::open_id(&context, egui::Id::new(RELOAD_TOAST));`는 설정만 남고 확인이 없습니다. 검사 이름은 `실제_app_window_reload는_일시_ui와_fallback과_toast를_비우고...`이고, 구현은 domains/commands.rs:329 `egui::Popup::close_all(context)`입니다. CI 문서(2026-12-04-native-ci-native-job-first-run.md:53-56,62)는 CI 1-thread 순서에서 `is_id_open(RELOAD_TOAST)`가 false로 재현됐다고 적고도 원인을 진단하지 않고 단언을 제거해 '환경 독립적으로 고쳤다'며 31-B2를 complete로 적었습니다(66행).

### 실패 시나리오

reload 구현에서 Popup::close_all 호출을 지워도 이 검사는 통과합니다. 열린 메뉴·팝업이 reload 뒤에도 남는 회귀를 자동으로 잡지 못합니다. CI에서만 재현된 사전 상태 불일치(reload 전 팝업이 열려 있지 않음)도 원인 확인 없이 가려졌습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

팝업 상태를 프레임 대기 뒤 확인하도록 단언을 복구하고, CI에서 재현되는 원인을 분리 진단합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked -- 실제_app_window_reload --test-threads=1 로 복구한 단언이 통과하는지 확인합니다. 변이 확인으로 commands.rs:329 `egui::Popup::close_all(context)`를 주석 처리했을 때 검사가 실패해야 합니다.

### 반증 검증 사유

git show 66c5c956에서 application-commands-tests.rs의 reload 전 `is_id_open` 단언과 reload 후 `!is_id_open` 단언이 삭제됐습니다. 현재 712행은 open_id만 하고 확인하지 않습니다(714-729행에는 toast·문서 단언만 있습니다). rg 결과 domains/commands.rs:329 `egui::Popup::close_all(context)` 를 지켜보는 다른 검사는 없어서, close_all이 회귀해도 잡히지 않습니다. CI 문서(native-ci-native-job-first-run.md:53,56,62,66)도 원인 진단 없이 단언을 제거하고 31-B2를 complete로 바꾼 것으로 확인됩니다. 다만 RELOAD_TOAST id로 실제 팝업을 그리는 코드가 없어서, egui가 그려지지 않은 팝업을 프레임 끝에 닫는다면 원래 단언 쌍도 신뢰할 만한 가드가 아니었습니다. CI 실패도 제품 버그보다 검사 설정의 산물로 보입니다. 놓치는 회귀가 reload 뒤 팝업 잔존이라는 작은 UI 문제여서 심각도를 low로 낮춥니다.

## moved-code-5 (confirmed, low, weak-test)

- 위치: `native/taide-native-app/src/application-file-loading-tests.rs:474`
- 제목: 외부 삭제 검사의 '이전에 그려짐' 기준이 문서 스냅샷 확인으로 바뀌어 이후 부정 단언이 공허해짐

### 근거

66c5c956가 `assert!(text_contains(&paint(application, context, Vec::new()), STALE_LINE));`를 474-475행의 `let snapshot = application.store.documents().snapshot(document).unwrap(); assert!(snapshot.rope.to_string().contains(STALE_LINE));`로 바꿨습니다. 같은 검사의 489행과 497행은 `assert!(!text_contains(&output, STALE_LINE));`로 삭제 뒤 본문이 화면에서 사라졌음을 요구합니다. STALE_LINE은 `"body"`(425행)입니다. CI 문서 §7(2026-12-04-native-ci-native-job-first-run.md:53)은 CI에서 `text_contains(paint, STALE_LINE)`가 false였다고 기록했고 §8(63행)은 이를 스냅샷 확인으로 대체했습니다.

### 실패 시나리오

본문이 화면에 처음부터 그려지지 않는 환경(CI에서 실제로 첫 페인트가 비어 있었음)에서는 489·497행의 `!text_contains(STALE_LINE)`가 삭제 처리와 무관하게 통과합니다. '삭제로 관찰이 실패하면 편집기 자리에 인라인 오류를 보이고 이전 본문은 지운다'는 핵심 동작의 대조군이 사라졌습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

첫 페인트가 본문을 포함할 때까지 wait로 대기한 뒤 positive 단언을 복구합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-native-app/Cargo.toml --lib --locked -- 실제_외부_삭제로 --test-threads=1. positive 단언을 wait 뒤 복구했을 때 CI와 같은 순서에서 통과하는지 확인합니다.

### 반증 검증 사유

git show 66c5c956와 application-file-loading-tests.rs:474-475 확인 결과, 첫 페인트의 `text_contains(paint, STALE_LINE)` 이 문서 스냅샷 확인으로 바뀌었습니다. 489행과 497행의 `!text_contains(&output, STALE_LINE)` 은 대조군 없이 남았습니다(STALE_LINE="body" 425행, TEXT="class\n  body\nend" 6행). CI 문서 53행에 따르면 그 환경에서는 첫 페인트에 본문이 없었으므로, 그런 환경에서는 부정 단언이 공허하게 통과합니다. 다만 같은 검사의 488행이 오류 메시지가 그려졌음을 확인하고, 529행이 회복 뒤 RESTORED_LINE이 그려졌음을 양성 단언합니다. 그래서 편집기 본문 페인트 경로 자체는 일부 검증되고, 공허해지는 범위는 삭제 직후 시점으로 좁습니다. 이 점을 반영해 심각도를 low로 낮춥니다.
