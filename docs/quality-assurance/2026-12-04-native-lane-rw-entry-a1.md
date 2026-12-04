# rw-entry lane, 묶음 A1: 제품 웹 진입점(web-entry)

> 작성일: 2026-12-04 · lane `rw-entry`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`, 브랜치 `lane/rw-entry`, 기준 커밋 `9714b8d9`) · 대상 ID `remote-web-A1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 5.1·6.1·7.2절
> 범위: `--features web-entry` 제품 진입점, 부트 HTML/JS, Cargo feature·optional 의존, lock 갱신 확인. 셸 화면(B1), wasm-bindgen 접착 코드 생성(A2), CSP·번들(A3), 브라우저 실기(A4)는 범위 밖입니다.
> 상태: A1 자동 검사 완료. 브라우저 실기와 제품 화면은 미완료라 기능표 판정은 partial입니다.

## 1. 대상과 결과 요약

| 완료 조건 | 결과 |
| --- | --- |
| `--features web-entry` release wasm 빌드가 cdylib `.wasm`을 만든다 | 충족. `targets/rw-entry/wasm32-unknown-unknown/release/taide_remote_web.wasm` 15,199,561 bytes(5절) |
| remote-web `Cargo.lock` diff가 `wasm-bindgen-futures` 한 줄, browser-probe lock 불변 | 충족(파일 내용 기준, 4절). remote-web lock 3,700→3,701줄, `taide-remote-web` 의존 목록에 `"wasm-bindgen-futures",` 한 줄. probe lock 3,715줄 그대로, `taide-remote-web` 항목 그대로. `--locked` probe check도 통과 |
| browser-probe `--locked` check, remote-web wasm check, host 검사 53, remote-web fmt 통과 | 충족. 53 passed(실패 0), 나머지 exit 0(5절) |
| QA 문서·기능표·영역 문서 갱신 | 이 문서, 기능표 `remote-entry` 행, 03·20 문서 갱신 한 줄(7절) |

## 2. 원본 근거

- 진입점 위치와 파일 내용: 사양 5.1절 A안. 원본 `index.html` 1~81행의 부트 splash(SVG·`TAIDE` 글자·검은 배경·`data-theme-ready`/`data-locale-ready`로 사라지는 CSS)를 그대로 옮겼습니다.
- 원본 `src/main.tsx` 11·15행은 같은 번들이 브라우저에서 실행되는 진입점이며, 원격 판별·전송은 기존 native remote-web이 담당합니다.
- splash 제거 시점: 원본은 테마 조회(`src/app/providers/theme-provider.tsx` 61~64행)와 로케일 조회(`src/app/providers/locale-provider.tsx` 20~23행)가 끝났을 때 `html`에 속성을 붙입니다. native에서는 `PresentationState`가 `theme_get_current`·`locale_get_current` 응답을 처음 적용한 상태를 `theme()`·`locale()`로 노출하므로 그 둘이 모두 `Some`이 된 뒤 같은 속성을 붙입니다.
- canvas 시작: `native/taide-remote-web/src/canvas.rs` 91행 `BrowserCanvas::start`가 `HtmlCanvasElement`와 `CanvasContents`를 받아 eframe `WebRunner`를 시작합니다.
- 편집기 한도: 데스크톱 진입점 `native/taide-native-app/src/application.rs` 39~41행의 `MAX_DOCUMENTS=256`, `MAX_VIEWS=512`, `MAX_UNDO_GROUPS=200`과 `REFUSED_FILE_BYTES`(428행)를 같은 값으로 씁니다.

## 3. 구현

### 3.1 변경 파일

| 파일 | 내용 |
| --- | --- |
| `native/taide-remote-web/Cargo.toml` | `[lib] crate-type = ["cdylib", "rlib"]`, feature `web-entry = ["canvas", "dep:wasm-bindgen-futures"]`, wasm32 의존 `wasm-bindgen-futures = { version = "=0.4.79", optional = true }` |
| `native/taide-remote-web/src/lib.rs` | `#[cfg(all(target_arch = "wasm32", feature = "web-entry"))] #[path = "web-entry.rs"] mod web_entry;` 등록 |
| `native/taide-remote-web/src/web-entry.rs`(신규) | `#[wasm_bindgen(start)] async fn start()`: `window`→`document`→`#root` canvas 조회, `BrowserCanvas::start`에 `Contents`·데스크톱과 같은 `EditorLimits` 전달, 성공한 `BrowserCanvas`를 thread-local에 보관(페이지 수명 유지, drop 시 abort 방지). `Contents`는 `PresentationState::theme()`·`locale()`이 각각 준비되면 `document_element`에 해당하는 `data-theme-ready`·`data-locale-ready`를 한 번만 설정(원본 provider별 시점과 같음). 실패 콜백은 `console.error`로 출력 |
| `native/taide-remote-web/web/index.html`(신규) | 원본 부트 splash와 CSS 이전, `#root` 자리에 `<canvas id="root">`, canvas CSS는 `tests/browser-probe/canvas.html` 6~23행 기준(100%·flex·min-height 0·block), 인라인 script 없음 |
| `native/taide-remote-web/web/main.js`(신규) | `import init from './taide_remote_web.js'` 뒤 `init()` 호출, 실패는 `console.error`만(원본에 번들 로드 실패 전용 화면이 없음) |
| `native/taide-remote-web/Cargo.lock` | `taide-remote-web` 의존 목록에 `"wasm-bindgen-futures",` 한 줄 추가(4절) |

`web-entry`는 `canvas`를 포함하므로 wasm32에서만 컴파일되고, host 검사·probe 기본 빌드에는 들어가지 않습니다. `wasm-bindgen-futures`는 `web-entry` 전용 optional이라 probe의 기본 feature 구성에 들어가지 않습니다.

### 3.2 제품 진입점의 현재 한계

A1의 `Contents`는 부트 splash를 걷는 게이트만 구현했고 화면은 비어 있습니다. 사양 6.1절 B1이 이 파일에 제품 `CanvasContents`(셸 프레임·영역 surface)를 채웁니다. 따라서 이 묶음만으로는 원격 화면이 보이지 않습니다. 실패 콜백은 `web-sys`의 `console` feature를 새로 켜지 않기 위해(허용된 Cargo 변경은 7.2절 A1 행뿐) `js_sys::Reflect`로 `console.error`를 호출합니다.

## 4. Cargo.lock 갱신과 확인

절차(사양 7.2절): Cargo.toml 변경 뒤 `--locked` 없이 `--offline`으로 remote-web과 browser-probe를 각 한 번 실행하고, 파일 내용을 확인한 뒤 `--locked`로 다시 검사했습니다. 이 환경은 git 명령이 권한으로 거부되어 `git diff`를 쓰지 못했고, 아래는 파일 내용·줄 수 대조 결과입니다(메인이 병합 때 `git diff`로 재확인 필요).

| lock | 전 | 후 | 확인 |
| --- | ---: | ---: | --- |
| `native/taide-remote-web/Cargo.lock` | 3,700줄 | 3,701줄 | `taide-remote-web` 항목(2497~2513행)에 `"wasm-bindgen-futures",`(2511행)만 추가. `wasm-bindgen-futures 0.4.79` `[[package]]`는 이전 2810행에서 2811행으로 이동(내용 동일, 새 package 없음) |
| `native/taide-remote-web/tests/browser-probe/Cargo.lock` | 3,715줄 | 3,715줄 | `taide-remote-web` 항목(2513~2527행)에 변화 없음, `wasm-bindgen-futures` 항목(2825행) 그대로. `--locked` check exit 0 |

## 5. 검증 기록

실패 기준선(구현 전, 같은 명령):
- `cargo check --quiet ... --features web-entry --locked --offline` → exit 101, `the package 'taide-remote-web' does not contain this feature: web-entry`.

구현 뒤:

| 검사 | 결과 |
| --- | --- |
| web-entry wasm check(`--target wasm32-unknown-unknown --lib --features web-entry --locked --offline`) | exit 0 |
| host 검사(`cargo test ... --features inspection --locked --offline --no-fail-fast`) | 53 passed, 0 failed(통합 1+1+1+3+12+3+5+4+3+2+1+8+5+1+1+2, lib 0) |
| browser-probe check(`--target wasm32-unknown-unknown --lib --locked --offline`) | exit 0, lock 불변 |
| release wasm 빌드(`cargo build --release ... --features web-entry --locked --offline`) | exit 0, `taide_remote_web.wasm` 15,199,561 bytes 생성 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |

`cargo fmt -- --check`는 구현 직후 import 순서 1건(`wasm_bindgen::JsCast`/`prelude`)이 어긋나 exit 1이었고, 손으로 순서를 고친 뒤 재실행해 exit 0을 확인했습니다. 자동 수정(`cargo fmt` 무인자)은 실행하지 않았습니다.

## 6. 원본과 다르게 둔 점, 실기 미확인

- 부트 splash를 걷는 속성 설정은 `CanvasContents::show`/`consume`에서 `PresentationState`가 테마·로케일을 각각 적용한 뒤 해당 속성을 한 번만 설정합니다(원본 provider별 시점). 화면이 비어 있는 A1에서는 서버 응답이 와도 캔버스가 검게 비어 보입니다(B1에서 셸 채움). 테마·로케일 조회가 실패하면 속성이 붙지 않아 splash가 남습니다(원본 React Query `isFetched`와 달리 실패를 완료로 보지 않음, B1의 오류·재시도 표면에서 정함).
- `wasm-bindgen --target web` 접착 코드(`taide_remote_web.js`/`taide_remote_web_bg.wasm`) 생성과 `bundle-manifest.json`은 A2 범위라 만들지 않았습니다. 따라서 `web/main.js`가 가리키는 `taide_remote_web.js`는 아직 저장소에 없습니다.
- 실기 미확인: 실제 브라우저에서 `data-theme-ready`·`data-locale-ready` 150ms 전환, CSP 아래 wasm 컴파일(`script-src 'wasm-unsafe-eval'`는 A3), WebGL2/WebGPU 백엔드, 한국어 IME, wasm 크기·첫 로드 시간(15.2MB는 64MiB 상한 안). 사양 7.4절 1·2·3·8번과 A4 체크시트 대상입니다.
- `git status`·`git diff`는 이 실행 환경에서 권한으로 거부되어 실행하지 못했습니다. 미커밋 상태 확인과 lock diff 최종 확인은 메인이 수행해야 합니다.

## 7. 기능표·영역 문서

- 기능표 `docs/quality-assurance/2026-10-09-native-function-matrix.md`의 `remote-entry` 표에 `remote-entry-1` 행을 추가했습니다(판정 partial, 묶음 A1, 남은 것: B1 제품 화면, A2 접착 코드, A3 CSP, A4 실기).
- `docs/handoff/native-completion/03-architecture.md` 1.1·1.2절에 갱신 한 줄: remote-web 동결 해제, `web-entry` feature·optional wasm-bindgen-futures 추가, lock은 사양 7.2절 절차로만 변경.
- `docs/handoff/native-completion/20-gates-31-33.md` 31-B6 절 원격 자산 항목에 갱신 한 줄: A1 진입점 구현 완료, A2·A3·A4 남음.

## 8. 테스트 부채·남은 위험

- 제품 화면이 없어 이 묶음의 자동 검사는 빌드·기존 회귀뿐입니다. splash 게이트의 DOM 속성 설정은 브라우저 실기 전에는 자동 검사가 없습니다(A4에서 확인).
- lock diff는 파일 내용 대조로 확인했습니다. git diff 기반 재확인은 메인 몫입니다.
- `#[wasm_bindgen(start)]`의 async 시작은 wasm-bindgen 0.2.129 codegen(spawn_local)에 의존합니다. 빌드는 통과했지만 실제 초기화 순서는 A2 접착 코드 생성 뒤 실기로 확인해야 합니다.
