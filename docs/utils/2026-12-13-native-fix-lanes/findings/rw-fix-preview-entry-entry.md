# rw-fix-preview-entry / entry: 진입점 오류 표면, 자산 빌드 가드, 글꼴

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 8건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## entry-security-1 (confirmed, low, correctness)

- 위치: `scripts/build-remote-web.ts:93`
- 제목: --out 삭제 가드가 문자열 접두사 비교뿐이라 대소문자·symlink·target-dir 하위·저장소 밖 경로에서 rm -rf를 막지 못함

### 근거

scripts/build-remote-web.ts:93-97 `const isWithin = (parent, path) => { if (path === parent) return true; const prefix = parent.endsWith('/') ? parent : `${parent}/`; return path.startsWith(prefix) }` 는 realpath와 대소문자 정규화 없이 문자열만 비교합니다. :104 `if (isWithin(REPO_ROOT, resolvedOut) && !isWithin(resolvedTargetDir, resolvedOut))` 는 out이 target-dir 아래이기만 하면 통과시키고, target-dir 자체는 어디에도 검증이 없습니다(:79-80 `targetDir = resolve(value)`). 그 뒤 :313 `await rm(out, { recursive: true, force: true })` 가 무조건 실행됩니다. 저장소 밖 경로는 :98-103의 '저장소나 target-dir를 포함하는가'만 확인하고 기존 내용이 이전 번들인지(bundle-manifest.json 존재 등)는 보지 않습니다.

### 실패 시나리오

(1) 대소문자 무시 APFS에서 `--out /Users/<u>/development/taide/native/taide-remote-web/web`(소문자 taide) → 세 가드 모두 문자열 불일치로 통과 → wasm 빌드 성공 뒤 추적 소스 `web/`(index.html, 글꼴 20MB) 삭제, 이어서 copyStaticFiles가 원본이 없어 exit 15. (2) `/tmp/w -> <repo>` symlink에서 `--out /tmp/w/native` → native/ 전체 삭제. (3) `--target-dir <repo>/native --out <repo>/native/taide-native-app` → 가드 3이 'target-dir 아래'로 보고 통과 → 앱 crate 삭제. (4) `--out <T>/tools` 또는 `<T>/release`·`<T>/native-bundle` → wasm-bindgen CLI(네트워크 재설치 필요)나 방금 만든 release 산출물·TAIDE.app 삭제, tools의 경우 이어서 exit 14. (5) `--out /Users/<u>/Documents` 같은 저장소 밖 기존 디렉터리 → 확인 없이 전체 삭제.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

out과 target-dir, REPO_ROOT를 realpath(존재하는 가장 가까운 상위까지)로 정규화해 비교하고, target-dir가 저장소 추적 경로 안이면 거부합니다. out이 이미 있으면 비어 있거나 `bundle-manifest.json`(format taide-rust-remote-v1)을 가진 경우에만 지우고, target-dir 아래에서는 `tools`·`release`·`wasm32-unknown-unknown`·`native-bundle` 같은 예약 이름을 거부합니다.

### 확인 명령 제안

격리 디렉터리에서: `mkdir -p /private/tmp/g/T/tools && touch /private/tmp/g/T/tools/sentinel && bun scripts/build-remote-web.ts --target-dir /private/tmp/g/T --out /private/tmp/g/T/tools` 는 지금 exit 11(CLI 없음)로 먼저 끝나므로, CLI를 둔 target에서 `--out <T>/release` 실행 뒤 `<T>/release` 내용이 남아 있는지 확인합니다. 대소문자 경로는 실제 저장소가 아닌 복제본에서만 확인합니다.

### 반증 검증 사유

scripts/build-remote-web.ts:93-97의 isWithin은 realpath나 대소문자 정규화 없이 문자열 접두사만 비교합니다. :98-106의 세 가드는 out과 target-dir를 문자열로만 검사하고, target-dir 자체가 저장소 안 어디에 있는지는 확인하지 않습니다(:80 resolve만 함). :313 rm(out, recursive, force)는 :310 resolveWasmBindgen과 :311 buildWasm이 성공한 뒤 조건 없이 실행됩니다. 그래서 (1) 대소문자만 다른 저장소 경로, (2) symlink를 거친 경로, (3) --target-dir <repo>/native --out <repo>/native/<crate>(이 target에 CLI가 있어야 함), (4) --out <T>/tools(rm 뒤 :315 bindgen이 바이너리를 잃어 exit 14)·<T>/release, (5) 저장소 밖 기존 디렉터리가 모두 가드를 통과합니다. 다만 제품 경로 scripts/package-native.ts:235는 --target-dir만 넘기므로 out은 항상 <T>/remote-public이 됩니다. 파괴는 개발자가 --out에 잘못된 절대 경로를 직접 넣을 때만 일어나므로 심각도를 low로 낮춥니다.

## entry-security-2 (confirmed, low, panic)

- 위치: `native/taide-remote-web/src/web-fonts.rs:58`
- 제목: 글꼴 응답 바이트를 검증 없이 egui에 넣어, 글꼴이 아닌 200 응답이면 다음 frame에서 panic으로 앱 전체가 멈춤

### 근거

web-fonts.rs:58-63은 `ok`만 확인합니다(`let ok = Reflect::get(&response, &JsValue::from_str("ok"))?.as_bool().unwrap_or(false); if !ok { return Err(...) }`). :73-76 `definitions.font_data.insert(NOTO_KR_FAMILY.into(), Arc::new(FontData::from_owned(fonts.korean)))`, :107 `context.set_fonts(definitions)`. 서버는 없는 경로에 404가 아니라 index.html을 200으로 돌려줍니다: remote-serving.rs:36 `let asset = (context.ports.assets)(path).or_else(|| (context.ports.assets)(INDEX_DOCUMENT));`. 세션이 없고 password-only 로그인이면 remote-http.rs:343-344가 `/login`으로 redirect하고 fetch는 이를 따라가 200 HTML을 받습니다. epaint-0.36.2 src/text/fonts.rs:990 `.unwrap_or_else(|err| panic!("Error parsing {name:?} TTF/OTF font file: {err}"))` 가 다음 pass 시작(vendor/egui-input/src/context.rs:742)에서 실행됩니다. eframe은 panic 뒤 모든 이벤트 구독을 끊습니다(vendor/eframe/src/web/web_runner.rs:144-148).

### 실패 시나리오

`remote-public` manifest에 `fonts/NotoSansKR-Variable.ttf`가 없는 번들(손으로 조립한 개발 번들, 글꼴 이전 산출물과 새 wasm 혼합)이나, 첫 frame의 글꼴 fetch 시점에 세션이 만료된 password-only 구성 → fetch가 200 text/html을 받음 → `ok == true` → HTML 바이트가 FontData로 등록 → 다음 frame에서 panic → 캔버스가 멈추고 입력이 끊김. B3 QA 3절·6절 6번이 적은 '실패하면 console.error만 남기고 기본 글꼴로 계속'과 다르게, 파일 누락은 이 서버에서 404가 되지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

fetch 뒤 `Content-Type`이 `font/`로 시작하는지와 sfnt 머리(0x00010000, `OTTO`, `true`, `ttcf`)를 확인하고 아니면 Err로 돌려 기본 글꼴을 유지합니다. 서버 쪽은 확장자가 있는 경로(.ttf·.js·.wasm 등)에는 index.html fallback을 적용하지 않고 404를 돌려주는 편이 안전합니다.

### 확인 명령 제안

개발 빌드 실행 파일 옆 `remote-public`에서 manifest의 `fonts/NotoSansKR-Variable.ttf` 항목과 파일을 빼고 브라우저로 접속해 콘솔에 `Error parsing "Noto Sans KR" TTF/OTF font file`이 뜨는지 확인합니다(실기).

### 반증 검증 사유

메커니즘은 코드로 확인했습니다. web-fonts.rs:58-63은 response.ok만 보고, :73-84는 바이트를 그대로 FontData에 넣은 뒤 :107에서 set_fonts를 부릅니다. native/taide-native-app/src/remote-serving.rs:36은 없는 경로에 index.html을 200으로 돌려줍니다. remote-http.rs:343-344는 password-only 구성에서 세션이 없으면 /login으로 redirect합니다. vendor/egui-input/src/context.rs:742-785는 다음 pass에서 새 정의로 Fonts::new를 만들고, vendor/eframe/src/web/web_runner.rs:143-148은 panic 뒤 모든 이벤트 구독을 끊습니다. 단, epaint-0.36.2 소스는 로컬 레지스트리에 없어서 'Error parsing ... TTF/OTF font file' panic 줄은 직접 읽지 못했습니다(upstream epaint의 알려진 동작과는 일치함). 도달 조건이 드뭅니다. 정상 빌드는 build-remote-web.ts:317이 web/fonts를 항상 복사하고 :275-279의 verify가 manifest와 디스크 일치를 강제합니다. 세션 만료는 페이지 로드와 첫 frame 사이의 짧은 구간에만 해당합니다. 그래서 low로 낮춥니다. 확인 명령: remote-public에서 fonts/NotoSansKR-Variable.ttf를 manifest와 디스크 양쪽에서 빼고 접속해 콘솔에 panic이 뜨는지 봅니다.

## entry-security-3 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/web-entry.rs:39`
- 제목: panic·테마/로케일 조회 실패·shell_colors 오류를 알리는 표면이 진입점에 없어 splash가 영구히 남거나 화면이 말없이 멈춤

### 근거

web-entry.rs:41-46은 성공 값이 있을 때만 splash를 걷습니다(`if !self.theme_ready && presentation.theme().is_some()`, `if !self.locale_ready && presentation.locale().is_some()`). :70-72 `let Some(colors) = presentation.shell_colors().and_then(Result::ok) else { return None; };` 는 오류를 버리고 빈 화면을 둡니다. `PresentationState::failures()`(presentation.rs:107)·`retry()`(:171)와 `BrowserCanvas::has_panicked()`(canvas.rs:193)는 제품 코드에서 호출이 없습니다(grep: `has_panicked`는 canvas.rs 정의뿐, `.failures()`는 snippets·themes뿐). web/main.js:3-5는 `init().catch(console.error)`뿐입니다. 원본 src/main.tsx:37-41 `revealWindowOnRootCrash`는 루트 오류 때 `dataset.themeReady = ''`, `dataset.localeReady = ''`로 splash를 걷고 ErrorBoundary를 보입니다. 사양 5.1절은 'wasm 시작 뒤 패닉·루트 오류에서 splash를 걷는 처리는 원본 37~41행에 맞춰 B1에서 정합니다'라고 했는데 B1 QA 11행은 'splash 게이트는 그대로입니다'만 적었습니다.

### 실패 시나리오

(1) `theme_get_current` 또는 `locale_get_current`가 오류 응답 → `failures`에만 기록되고 재시도·표시가 없어 `TAIDE` splash가 새로고침 전까지 남음(A1 QA 6절에 'B1에서 정함'으로 적혔으나 이후 처리 없음). (2) splash가 걷힌 뒤 wasm panic → 마지막 frame이 그대로 얼어붙고 입력이 끊기는데 화면에는 아무 안내가 없음(원본은 오류 경계 표시). (3) 테마는 왔지만 `shell_colors`가 Err → splash는 걷히고 검은 캔버스만 남음. (2)·(3)은 어느 QA 문서에도 차이로 기록되지 않았습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`Contents`가 `presentation.failures()`를 보고 재시도 버튼이 있는 오류 화면을 그리며 그때 두 ready 속성을 붙입니다. main.js나 web-entry에서 주기적으로 또는 panic hook으로 `has_panicked`를 확인해 splash를 걷고 DOM 오류 문구를 보입니다.

### 확인 명령 제안

실기: 서버에서 `theme_get_current`를 일부러 실패시키거나 `Contents::show` 안에 임시 `panic!`을 넣은 빌드로 접속해 화면 상태를 확인합니다.

### 반증 검증 사유

web-entry.rs:39-47은 presentation.theme()와 locale()이 Some일 때만 ready 속성을 붙이고, :70-72는 shell_colors의 Err를 버리고 None을 돌려줍니다. presentation.rs:194-229는 실패를 failures 맵에만 넣습니다. failures()(:107)와 retry()(:171)를 거치는 browser-workbench.rs:492 retry_presentation은 제품 코드에서 부르는 곳이 없습니다(grep 결과 정의만 있음). canvas.rs:193 has_panicked도 호출이 없습니다. web/main.js:3은 init().catch로 console.error만 남깁니다. 원본 src/main.tsx:37-45는 ErrorBoundary의 onCaught에서 두 dataset 속성을 붙이고 오류 경계를 보입니다. 사양 238행은 'wasm 시작 뒤 패닉·루트 오류에서 splash를 걷는 처리는 B1에서 정합니다'라고 했지만, B1 QA(2026-12-04-native-lane-rw-base-b1.md:11)는 'splash 게이트는 그대로입니다'만 적었습니다. A1 QA:71도 실패 시 splash가 남는다고 적고 B1에 넘겼으나 이후 처리가 없습니다. 재연결 때 browser-workbench.rs:484의 refresh로 재조회되는 경로는 있지만, 첫 실패에는 표시도 재시도도 없습니다.

## entry-security-4 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/web-entry.rs:96`
- 제목: 닫기 drain(request_close → flush_mirrors → Ready)을 제품 진입점에서 시작하는 경로가 없음

### 근거

web-entry.rs:66-94의 `show`는 끝에서 항상 `None`을 돌려주고 :96-98 `fn show_close(&mut self, _: &mut Ui, _: &CloseState) -> Option<CanvasAction> { None }` 입니다. `CanvasAction::RequestClose`(canvas.rs:81)와 `BrowserCanvas::request_close`(canvas.rs:161)를 부르는 곳은 tests/browser-probe의 HTML 버튼뿐입니다(application.html:50, settings.html:49, canvas.html:40). `beforeunload`·`pagehide` 검색은 remote-web과 원본 src 모두 0건입니다. browser-application.rs:137-162의 Pending 처리(`editor.flush_mirrors()`, `drain_state`)는 `request_close` 없이는 도달하지 않습니다.

### 실패 시나리오

편집 직후 mirror 쓰기·설정 저장이 대기 중인 상태에서 탭을 닫음 → close 상태는 계속 Open이라 `flush_mirrors`와 drain이 한 번도 실행되지 않고 대기 중이던 쓰기가 버려짐. 사양 7.4절 10번('페이지 닫기 drain이 브라우저 닫기에서 끝나는지')은 시작 지점이 없어 실기로도 확인할 수 없는 항목인데, A1·A4·B1 QA에는 미배선으로 적혀 있지 않습니다. 원본 TS에도 unload 처리는 없어 원본 대비 손실이 늘지는 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

web-entry에서 `pagehide`/`visibilitychange` 리스너로 `CANVAS`의 `request_close`(또는 mirror 즉시 flush)를 부르거나, 닫기 drain을 제품 범위에서 뺀다면 그 사실을 QA 문서와 사양 7.4절 10번에 기록합니다.

### 확인 명령 제안

없음

### 반증 검증 사유

web-entry.rs:66-94의 show는 항상 None을 돌려주고, :96-98의 show_close도 None입니다. CanvasAction::RequestClose(canvas.rs:81)와 BrowserCanvas::request_close(canvas.rs:161)를 부르는 곳은 tests/browser-probe의 HTML 버튼(application.html:50, settings.html:49, canvas.html:40)과 probe Rust뿐입니다. remote-web 전체와 원본 src에 beforeunload·pagehide·visibilitychange는 0건입니다. 따라서 browser-application.rs:268 request_close와 그 뒤의 drain은 제품에서 도달하지 않습니다. 사양 403행 7.4절 10번 '페이지 닫기 drain'은 시작 지점이 없어 실기 확인이 불가능하고, A1·A4·B1 QA와 사용자 체크리스트에는 미배선이라는 기록이 없습니다. 원본에도 unload 처리가 없어 회귀는 아니므로 low가 맞습니다.

## entry-security-5 (confirmed, low, overclaim)

- 위치: `THIRD_PARTY_LICENSES.md:513`
- 제목: 글꼴 라이선스 표기가 배포 번들과 맞지 않고 egui 기본 글꼴 고지가 없음

### 근거

THIRD_PARTY_LICENSES.md의 Noto 절은 'The full text is reproduced below and also stored verbatim next to the bundled assets: native/taide-remote-web/font-licenses/OFL-NotoSansKR.txt'라고 적지만, 그 디렉터리는 `web/` 밖이라 build-remote-web.ts:317 `copyStaticFiles(STATIC_SOURCE_DIR, out)`에 포함되지 않고, package-native.ts에는 LICENSE·THIRD_PARTY·font-licenses를 번들에 넣는 코드가 없습니다(grep 0건; 복사 대상은 실행 파일 2개·icon·Info.plist·remote-public뿐, :143-154·:237). 또 remote-web Cargo.toml:39와 앱 Cargo.toml:55가 eframe `default_fonts`를 켜서 `epaint_default_fonts-0.36.2/fonts`의 Ubuntu-Light.ttf(UFL.txt), Hack-Regular.ttf, NotoEmoji-Regular.ttf(OFL.txt), emoji-icon-font.ttf가 wasm과 앱 바이너리에 들어가는데 THIRD_PARTY_LICENSES.md에는 Ubuntu·Hack·NotoEmoji 언급이 없습니다(grep 0건).

### 실패 시나리오

서명된 TAIDE.app과 브라우저로 내려가는 remote-public에는 Noto KR/JP·codicon·Ubuntu-Light 등이 들어가지만 OFL·UFL·CC BY 4.0 고지 파일은 함께 배포되지 않음. Noto는 name 테이블의 라이선스 메타데이터로 OFL 2항을 채울 여지가 있으나, 문서가 말하는 '번들 자산 옆 보관'은 저장소 안에서만 참이고, 원격 화면의 기본 라틴 글꼴인 Ubuntu-Light(Ubuntu Font Licence)는 고지 자체가 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

THIRD_PARTY_LICENSES.md에 egui 기본 글꼴 4종의 출처·라이선스를 더하고, package-native.ts가 THIRD_PARTY_LICENSES.md(와 font-licenses)를 `Contents/Resources`에 복사하도록 합니다. 문구는 '저장소에 보관'으로 고칩니다.

### 확인 명령 제안

없음

### 반증 검증 사유

인용 줄은 THIRD_PARTY_LICENSES.md:513(절 제목)이고, 문제 문구는 :528-531의 'also stored verbatim next to the bundled assets: native/taide-remote-web/font-licenses/...'입니다. font-licenses/는 web/ 밖에 있어서 build-remote-web.ts:317 copyStaticFiles(STATIC_SOURCE_DIR)에 들어가지 않습니다. scripts/package-native.ts에는 LICENSE·THIRD_PARTY·font-licenses 복사가 없습니다(grep 결과 copyFile은 :149·:153·:166뿐). 따라서 '번들 자산 옆'은 저장소 안에서만 참입니다. eframe default_fonts는 remote-web Cargo.toml:39와 app Cargo.toml:55에서 켜져 있는데, THIRD_PARTY_LICENSES.md에는 Ubuntu·Hack·NotoEmoji 언급이 없습니다. 다만 default_fonts는 git log -S 기준 40057316(2026-10-06)부터 있었던 것이라 egui 기본 글꼴 고지 누락은 이 구간 이전부터 있던 문제입니다. 이 구간에서 생긴 것은 Noto 문구의 과장뿐입니다.

## entry-security-6 (confirmed, low, correctness)

- 위치: `scripts/build-remote-web.ts:313`
- 제목: 일부 파일 시스템 실패가 단계별 exit code 밖(1)으로 끝나고, web/의 숨김 파일이 빌드를 17로 깨뜨림

### 근거

build-remote-web.ts:313-314 `await rm(out, { recursive: true, force: true })`·`await mkdir(out, { recursive: true })`, :218 `const files = (await listFiles(out)).toSorted()`, :275 `const onDisk = (await listFiles(root)).toSorted()` 는 try/catch가 없고, :59-60 `if (isMissingPath(error)) return false; throw error` 는 ENOENT가 아닌 stat 오류를 그대로 던집니다. 최상위 :340 `await main()`에도 catch가 없습니다. 정적 복사 :187-198은 이름 필터 없이 `readdir` 결과를 모두 복사하고, :237-242 `isValidPublicName`은 `.`으로 시작하는 이름을 거부합니다.

### 실패 시나리오

(1) `--target-dir /some/file`(ENOTDIR)이나 쓰기 권한 없는 `--out` → 처리되지 않은 예외로 exit 1과 stack trace. A2 QA 1절 '단계별 서로 다른 종료 코드'와 package-native의 단계 구분(어차피 19로 묶임) 밖입니다. (2) Finder가 `native/taide-remote-web/web/`이나 `web/fonts/`에 `.DS_Store`를 만든 상태 → 복사·manifest에 포함 → `verify failed: manifest contains an invalid public name: .DS_Store` exit 17로 package-native 전체가 exit 19. 실패는 닫힌 쪽이지만 rm 이후라 out에는 manifest까지 쓴 부분 산출물이 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

`main()`을 try/catch로 감싸 알 수 없는 오류에 전용 exit code를 주고, rm·mkdir·listFiles 실패를 `assets`/`manifest` 단계로 보고합니다. copyStaticFiles는 `.`으로 시작하는 항목을 건너뜁니다.

### 확인 명령 제안

`touch native/taide-remote-web/web/.DS_Store` 뒤 `bun scripts/build-remote-web.ts --target-dir <격리 T>` 의 exit code 확인(확인 뒤 파일 삭제).

### 반증 검증 사유

build-remote-web.ts:313-314의 rm·mkdir와 :218·:275의 listFiles에는 try/catch가 없습니다. :54-61 pathExists는 ENOENT가 아니면 오류를 다시 던지고, :340 await main()에도 catch가 없습니다. 그래서 ENOTDIR이나 권한 오류는 Bun의 처리되지 않은 예외(exit 1)로 끝나고 단계별 exit 표(:29-39) 밖으로 나갑니다. :185-198 copyStaticFiles는 이름 필터 없이 모든 항목을 복사합니다. :218은 그 결과를 manifest에 넣고, :271의 isValidPublicName(:237-242, 점으로 시작하는 이름 거부)이 .DS_Store를 만나 exit 17로 끝납니다. package-native.ts:235는 이를 remote-assets 단계로 묶습니다. 이 실패는 rm 이후에 일어나므로 부분 산출물이 남습니다. 닫힌 쪽 실패이므로 low가 맞습니다.

## entry-security-7 (confirmed, low, overclaim)

- 위치: `docs/quality-assurance/2026-12-04-native-lane-rw-entry-a4.md:33`
- 제목: 번들 크기·파일 수 기록이 글꼴과 후속 의존 추가 전 값에 머물러 있고 이후 재측정 기록이 없음

### 근거

A4 QA 33행 A4-5 기대값 'wasm 13,472,779 bytes, 자산 합계 13,632,260 bytes(4 files)', 기능표 remote-entry-2·3 행과 PROCESS.md 61-62행도 같은 수치입니다. docs 전체에서 `bytes in N files` 출력 기록은 A2·A3의 두 건뿐입니다(grep). 그 뒤 0934caee가 `web/fonts/`에 10,414,588 + 9,589,900 + 140,956 bytes를 더했고(build-remote-web.ts:317이 web/ 전체를 복사), Cargo.toml:34-35에 `taide-native-syntax`·`taide-native-terminal-emulator`가 비 optional 의존으로 들어왔습니다. B3 QA 2.3절은 합계를 20,145,444와 '메인 확인 20,214,444' 두 값으로 적어 서로 맞지 않습니다.

### 실패 시나리오

HEAD의 실제 번들은 최소 7개 파일·33.7MB 이상(글꼴 20.1MB + 당시 wasm 13.5MB, wasm은 문법·터미널 에뮬레이터로 더 커짐)인데, 사용자 체크리스트가 4 files·13.6MB를 통과 기준으로 적고 있어 실기 때 불일치로 보이고, 64MiB 상한 대비 여유(문서상 20.3%)도 실제와 다릅니다. 상한 초과 여부는 문서로 판정할 수 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

없음

### 확인 명령 제안

병합 게이트가 끝난 뒤 `bun scripts/build-remote-web.ts --target-dir <T>` 를 실행해 출력의 `wasm N bytes, assets M bytes in K files` 를 A4-5와 기능표에 반영합니다.

### 반증 검증 사유

HEAD 기준으로 A4 QA:33, 기능표 :771-773, docs/PROCESS.md:65-66, handoff 문서들이 모두 A2 시점 값(wasm 13,472,779, 자산 13,632,260, 4 files)에 머물러 있습니다. git grep으로 HEAD의 docs에 다른 재측정 값이 없음을 확인했습니다. B3 QA:43-44는 합계를 20,145,444와 20,214,444 두 값으로 적었는데, 10,414,588+9,589,900+140,956=20,145,444이므로 '메인 확인 20,214,444'가 틀렸습니다. 커밋되지 않은 작업 트리의 docs/PROCESS.md:55에는 이번 검증에서 다시 잰 값(wasm 27,661,735, 자산 47,972,239 bytes, 7 files, 64MiB의 71.5%)과 'A4 QA 값은 A2 시점'이라는 기록이 있습니다. 실제 크기가 문서의 약 3.5배이고 상한 여유도 20.3%가 아니라 71.5% 사용이라는 점이 finding을 뒷받침합니다. 문서 문제이므로 low가 맞습니다.

## test-quality-16 (confirmed, low, security)

- 위치: `scripts/build-remote-web.ts:313`
- 제목: --out 이 임의 절대경로면 확인 없이 rm -rf 로 통째 삭제함

### 근거

build-remote-web.ts:313 `await rm(out, { recursive: true, force: true })`. parseArguments 93-106 은 out 이 저장소·정적 소스·target dir 을 포함하지 않는지만 보고, out 이 이전 번들인지(bundle-manifest.json 존재)나 비어 있는지는 확인하지 않습니다. 홈 아래 무관한 디렉터리나 저장소 밖 경로가 그대로 통과합니다.

### 실패 시나리오

bun scripts/build-remote-web.ts --out /Users/<사용자>/Documents 처럼 저장소 밖 디렉터리를 주면 Documents 전체가 삭제됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

out 이 존재하면 bundle-manifest.json 이 있는 경우나 비어 있는 경우에만 삭제하도록 제한합니다.

### 확인 명령 제안

저장소 밖 임시 디렉터리에 무관한 파일을 두고 --out 으로 주면 거부되는지 확인합니다.

### 반증 검증 사유

scripts/build-remote-web.ts:93-106 은 out 이 저장소·정적 소스·target dir 을 포함하는지, 저장소 안이면 target 아래인지만 봅니다. 저장소 밖의 임의 경로(예: 홈 아래 디렉터리)는 통과하고, 313행 rm(out, {recursive:true, force:true}) 가 확인 없이 지웁니다. 사용자가 직접 넘기는 개발 스크립트 인자라 low 입니다.
