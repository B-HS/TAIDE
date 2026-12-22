# remove-tauri-build 2/2 (docs-notices): 문서와 라이선스 고지를 native 기준으로 정리

- 날짜: 2026-12-22
- worktree: `/Users/woka/personal-repo/TAIDE-lanes/remove-tauri-build` (브랜치 `lane/remove-tauri-build`, 기준 `4e1b6c59`, 앞 묶음 package-ci 의 미커밋 변경 위에서 작업)
- 근거: `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/handoff/native-completion/20-gates-31-33.md` 33-2 5·6번과 33-3 (e), lane 지시의 메인 채택 결정 6
- Rust 코드, `Cargo.toml`, `Cargo.lock`, workflow, script 는 이 묶음에서 바꾸지 않았습니다. 문서만 바꿔서 앱 검사는 실행하지 않았습니다.

## 1. 결과 요약

| ID | 결과 | 남은 것 |
| --- | --- | --- |
| rb-readme | `README.md` 를 native 앱 기준으로 다시 씀 | 첫 화면 그림이 이전 앱의 것(6절) |
| rb-architecture | 이전 1~8절을 이력으로 옮기고 `docs/architecture.md` 를 현행 구조로 다시 씀 | 없음 |
| rb-guides | 정본 문서 8개를 고침. 없어지는 문서 3개, 이전 판 3개, 데이터 모델의 일부 절을 이력으로 옮김. 기능 문서 17개 가운데 2개는 새로 쓰고 15개는 읽는 법과 구현 위치를 붙임 | 기능 문서 15개의 본문 서술(4.3절) |
| rb-licenses | npm·Tauri 고지를 지우고 native 고지를 남김 | 5.3절의 불확실한 항목 확인 |

## 2. rb-readme

- 명령은 실제 파일에서 확인한 것만 적었습니다: `start.sh`(도움말 실행으로 확인), `scripts/package-native.sh`(앞 묶음 QA 의 실행 결과), `ci.yml` 의 rust job 명령 3개, 병합 게이트 script, `cargo fetch` 두 줄(`--offline` 을 붙여 인자와 lockfile 만 확인).
- 사실을 코드와 맞췄습니다: 테마 47개(`crates/taide-theme/resources/themes` 파일 수, 이전 README 는 36), 언어 18개(`lsp-servers.json` 19개 서버), AI provider 5개(`AiProviderId`), 단축키(`keymap-defaults.json`), 최소 macOS 11.0(`package-native.sh`), 산출물 이름(`release.yml`).
- 원격 접속은 앱에 없어서 기능 목록에서 뺐습니다. 이전 dmg 와 `old-taide` 브랜치를 안내했습니다.

## 3. rb-architecture

- 이전 1~8절은 `docs/history/2026-12-22-architecture-tauri-react.md` 에 글자 그대로 옮겼습니다. 한 폴더 깊어져서 상대 링크 3개의 경로만 고쳤습니다.
- 이전 9절은 2026-10-09 판이라 보조 창, 데이터 경로, 시작 방법이 지금 코드와 달랐습니다. 그대로 올리지 않고 `main.rs`, `application.rs`, `projects.rs`, `host.rs`, `bootstrap.rs`, `crates/*/Cargo.toml` 을 읽어 다시 썼습니다.
- **절 번호**: 공용 crate 주석이 `docs/architecture.md` §2.3 을, 다른 문서가 §2.1·§2.2·§3·§6.3·§7 을 가리킵니다. crate 는 이 lane 에서 고칠 수 없어서, 새 문서에서도 같은 주제가 같은 번호에 오도록 짰습니다.
- 9.x 절을 가리키던 링크는 인수인계 문서 9개(`01`·`03`·`04`·`05`·`06`·`10`·`14`·`16`·`20`)에서 새 번호로 고쳤습니다. `docs/history`, `docs/quality-assurance`, `docs/acknowledge`, `docs/research` 의 옛 기록은 고치지 않았습니다. 기능표 469행 근거 칸의 "`docs/architecture.md` 616-626행"도 옛 판의 줄 번호이며, 검사 파일 경로가 아니라서 그대로 두었습니다(내용은 이력 문서 4.1절).

## 4. rb-guides

### 4.1 고친 문서

| 문서 | 한 일 |
| --- | --- |
| `docs/README.md` | 저장소 구성 안내, 없어진 문서 행 삭제, 자주 쓰는 진입점 교체 |
| `docs/PRD.md` | 요구사항은 그대로 두고 구현 기술을 적은 곳만 수정. 원격 접속은 비목표로, 플랫폼은 macOS 전용으로(2026-12-22 사용자 결정) |
| `docs/tech-stack.md` | 새로 씀. 버전은 각 `Cargo.toml` 에서 읽음 |
| `docs/deployment.md` | 새 `release.yml`·`ci.yml`·`cache-warm.yml`·`package-native.sh` 에 맞춰 새로 씀. §2·§3·§9 번호 유지(`release.yml` 이 §3 을 안내함). §9 릴리스 이력 표는 그대로 |
| `docs/debugging.md` | 새로 씀. 로그 위치, 실행 방법, `TAIDE_PERF`, `native-latency.json`. §4.1·§4.2 번호 유지(`crates/taide-model/src/app.rs` 와 루트 `Cargo.toml` 이 가리킴) |
| `docs/data-model.md` | 저장 형식은 유지하고 구현 위치와 전송 서술을 수정. 저장하지 않는 IPC 타입 목록(10절)과 배치 기록(14~17절)은 이력으로 옮기고 번호만 남김 |
| `docs/theme-system.md` | 색 이름, 번들 카탈로그, 변환 규칙, 재변환 예외, 색 검사 표는 유지. CSS 변수·Monaco·xterm 연결은 native 방식으로 다시 씀. 정본 파일을 `crates/taide-theme` 로 바꿈 |
| `docs/memory/tooltip-conventions.md` | 위치 규범은 유지하고 만드는 법을 `ShellSurfaces::tooltip` 기준으로 수정 |
| `docs/features/preview.md`, `tasks.md` | native 기준으로 새로 씀 |

지시 범위 밖이지만 옮긴 문서 때문에 링크가 끊기는 곳은 최소로 고쳤습니다: `docs/backlog.md`(4곳), `docs/roadmap.md`(머리말 한 줄과 링크 4곳), `docs/agent-operations.md`(없어진 `bun`·`tauri` 명령 3곳).

### 4.2 이력으로 옮긴 문서

| 옛 위치 | 새 위치 | 이유 |
| --- | --- | --- |
| `docs/ipc-contract.md` | `docs/history/2026-12-22-ipc-contract-tauri.md` | 화면과 코어가 한 프로세스라 IPC 계약이 없음. 호출과 이벤트는 `docs/architecture.md` 4절 |
| `docs/memory/test-conventions.md` | `docs/history/2026-12-22-test-conventions-frontend.md` | `bun test` DOM 하네스 전용 |
| `docs/features/remote-control.md` | `docs/history/2026-12-22-feature-remote-control.md` | 기능 자체가 없음 |
| `docs/tech-stack.md`(이전 판) | `docs/history/2026-12-22-tech-stack-tauri-react.md` | 선정과 기각 이유를 보존 |
| `docs/debugging.md`(이전 판) | `docs/history/2026-12-22-debugging-tauri-react.md` | WebView·HMR·e2e 진단 방법을 보존 |
| `docs/theme-system.md`(이전 판) | `docs/history/2026-12-22-theme-system-tauri-react.md` | 쌍 표의 유래와 TS 검사 설명을 보존 |
| `docs/data-model.md` 10·14~17절 | `docs/history/2026-12-22-data-model-ipc-types.md` | 저장 형식이 아님 |

앞의 세 파일은 옛 위치의 삭제가 필요합니다(6절).

### 4.3 기능 문서 15개의 상태

`docs/features` 의 나머지 15개(약 5,600줄)는 동작 명세로 여전히 쓰이고, 공용 crate 주석이 절 번호로 가리킵니다(예: `terminal.md` §12.2-C, `explorer-sidebar.md` §2.3, `editor.md` §16). 그래서 옮기지 않았습니다. 본문은 이전 앱의 TS 파일 이름과 구현 방법으로 동작을 설명합니다.

- 문서마다 맨 위에 읽는 법을 붙였습니다: 본문의 TS·Tauri 경로는 `old-taide` 브랜치의 것이라는 점, 지금의 구현 파일(모두 실제로 있는지 확인), 기능표의 해당 영역.
- 본문이 백틱으로 적은 파일 이름 379개(문서마다 중복 제거)를 `git ls-tree origin/old-taide` 와 대조했고 25개를 찾지 못했습니다. 대부분 데이터 파일이나 예시 이름(`layout.json`, `opencode.json`, `a.ts` 등)과 외부 라이브러리의 파일(`OscLinkProvider.ts`)이고, 이전 앱의 소스를 가리키는데 없는 이름은 `ai_inline_edit.ipc.ts`, `use-zen-mode.ts` 두 개입니다(이전부터 틀린 표기).
- **본문을 문장 단위로 native 구현에 맞춰 다시 쓰지는 않았습니다.** 동작 서술이 native 와 같은지도 문장마다 대조하지 않았고, 기능표의 판정에 맡겼습니다. `ai.md` 의 provider 수(3 → 5)만 코드와 달라 고쳤습니다.

## 5. rb-licenses

`cargo tree -e normal --target aarch64-apple-darwin` 으로 앱(477개)과 `taide-cli`(5개), 이전 Tauri 앱(380개)의 의존을 비교했습니다. 앱의 수에는 remove-tauri-code lane 이 없앨 `specta` 계열이 들어 있습니다.

### 5.1 지운 고지

| 고지 | 어디에서 없어지는가 |
| --- | --- |
| `emmet-monaco-es` 의 "번들 npm 의존" 항목 | `package.json`. 코드는 native 가 옮겨 써서 "Emmet" 절로 다시 적음(5.2) |
| `monaco-editor`, `@xterm/*`, `react`, `radix-ui`, `@tanstack/*`, `@dnd-kit/*`, `i18next`, `cmdk`, `lucide-react`, `@rhwp/core` 의 npm 목록 | `package.json`·`bun.lock` 과 함께. native 가 옮겨 쓴 것은 5.2 에 남음 |
| `pdfjs-dist`, `dompurify`, `class-variance-authority`, `xlsx` 의 보조 패키지(`ssf`, `codepage`, `crc-32`, `adler-32`, `frac`, `wmf`, `word`) | 같음. `native/` 와 `crates/` 에서 이 npm 패키지의 이름이나 이식 표시를 찾지 못함 |
| `@shikijs/core`, `@shikijs/engine-javascript` 를 앱이 쓴다는 설명 | 같음. 문법 파일의 출처인 `@shikijs/langs` 와 이식 코드의 고지는 남음 |
| `tauri` 와 플러그인 | `src-tauri/Cargo.toml`. 앱 의존 목록에 없음 |
| `Inflector` | `specta-macros` 만 쓰므로 Specta 제거와 함께 없어짐 |

### 5.2 남긴 고지

| 고지 | 근거 |
| --- | --- |
| 번들 테마 47개와 MIT 전문 | `crates/taide-theme/resources/themes` |
| TextMate 문법 37개, Haskell·HCL·Elixir 등 개별 고지 | `native/taide-native-syntax/grammars` 를 `include_str!` 로 포함 |
| Monaco·Shiki·VS Code 이식 코드, codicon, Lucide, Sonner, TypeScript 서비스, egui 기본 글꼴, Noto 검사 글꼴 | 각 항목이 적은 `native/` 파일이 모두 있음 |
| 새 표 "Notices kept next to the native code" | npm 목록에만 이름이 있던 `cmdk`, xterm.js, Radix, Floating UI 등을 옮겨 쓴 코드 옆의 라이선스 파일 10개로 안내 |
| `@dnd-kit/core`·`@dnd-kit/sortable` | `tab-drag.rs`·`project-drag.rs` 가 원본 함수 이름을 적고 규칙을 옮김. 옆에 라이선스 파일이 없어 본문에 저작권 줄을 적음 |
| MPL-2.0 crate 5개 | 앱 의존에 있음. `cssparser` 등 4개는 `dom_query`, `option-ext` 는 `dirs` 를 거침 |
| libgit2, OpenSSL, libssh2, liblzma, zlib | `git2`·`xz2` 를 앱도 씀 |
| 내려받는 언어 서버 | `crates/taide-lsp/resources/lsp-servers.json` 의 download 항목 |

### 5.3 확실하지 않아 남긴 것

| 항목 | 이유 |
| --- | --- |
| SheetJS(`xlsx` 0.18.5, Apache-2.0) | native 스프레드시트 미리보기의 검사가 SheetJS 출력을 기준값으로 씀. 코드를 옮겨 쓴 것인지 결과만 맞춘 것인지 파일에 적혀 있지 않아, 동작을 재현한다고 적고 고지를 남김 |

## 6. 검증

| 확인 | 결과 |
| --- | --- |
| `git diff --check` | 종료 코드 0 |
| `rg -n "bun run\|bunx\|bun install\|src-tauri\|(^\|[^a-z/.-])src/(app\|pages\|widgets\|features\|entities\|shared)/\|/e2e/\|npm "` 를 `README.md`, `THIRD_PARTY_LICENSES.md`, 4.1절의 정본 문서와 `preview.md`·`tasks.md`(13개)에 실행 | 없어지는 경로 0건. 남은 5줄은 npm 이라는 단어(태스크 출처, 이전 앱 설명, `npm install` 예) |
| 같은 13개 문서의 백틱·링크 경로를 추적 파일 목록에서 삭제 예정 경로를 뺀 목록과 대조 | `native/`·`crates/`·`docs/`·`scripts/` 로 시작하는 경로는 모두 있음. 나머지는 데이터 파일 이름, 상류 저장소의 경로, crate 안의 상대 경로 |
| 기능 문서 15개의 구현 위치 | 모두 있음 |
| `deployment.md` 와 workflow | `release.yml` 의 native 단계 이름 9개, 명령, 제한 시간, 캐시 key, artifact 이름과 `ci.yml` 의 job 명령·제한 시간을 문자열로 대조해 모두 같음 |
| `cargo test --quiet -p taide-theme --locked --offline` | 종료 코드 0, 63 passed(`theme-system.md` 가 안내하는 명령 확인. TS 원본이 아직 있는 이 worktree 에서 실행) |
| `bash start.sh --help`, `cargo fetch … --locked --offline` 2개 | 종료 코드 0 |

- 앱을 실행하지 않았습니다. 그래서 문서의 화면 서술은 코드로만 확인했습니다.
- `debugging.md` 4.2절의 `CARGO_PROFILE_RELEASE_STRIP`·`CARGO_PROFILE_RELEASE_DEBUG` 로 빌드하는 방법은 cargo 의 환경 변수 규칙을 따른 것이고 직접 빌드해 보지 않았습니다.

## 7. 다른 곳에서 해야 하는 일

| 항목 | 담당 |
| --- | --- |
| `docs/ipc-contract.md`, `docs/memory/test-conventions.md`, `docs/features/remote-control.md` 삭제 | 메인 |
| 공용 crate 주석의 옛 경로: `docs/ipc-contract.md` 4곳(`crates/taide-sync/src/service.rs` 265, `taide-search/src/service.rs` 639, `taide-system/src/service.rs` 79, `taide-model/src/system.rs` 38), 없어진 문구를 인용한 `taide-search/src/service.rs` 505 | remove-tauri-code lane 또는 메인 |
| `crates/taide-theme/src/service.rs` 의 `bun run themes:…` 안내와 TS 정본 언급 | remove-tauri-code lane 또는 메인 |
| `docs/GUIDE.md`(134·135·269행 등)와 `docs/HANDOFF.md`(144행)의 `src-tauri`·`bun` 명령 | 메인(지시로 제외) |
| `docs/memory/2026-10-07-native-transition-operations.md` 45행의 `src-tauri/tests/fixtures` 경로 | remove-tauri-code lane 이 fixture 를 옮긴 위치로 |
| `docs/assets/screenshot.png` | 이전 앱의 화면입니다. 창을 띄워야 새로 찍을 수 있어 그대로 두었습니다 |

## 8. 수정(2026-12-22, 리뷰 반영)

차단 항목은 없었습니다. 과대 판정 1건과 문서에서 고칠 수 있는 비차단 항목 4건을 원본과 대조했고, 5건 모두 지적이 맞아 고쳤습니다. 문서만 바꿨습니다.

| 지적 | 확인한 근거 | 고친 것 |
| --- | --- | --- |
| `20-gates-31-33.md` 33-2 갱신이 (e) 문서를 모두 native 기준으로 고쳤다고 적음 | 기능 문서 15개의 본문은 4.3절대로 이전 앱의 구현 서술 | 정본 문서와 `preview.md`·`tasks.md` 만 고쳤고 15개 본문은 제외라고 적음. (e) 는 33-3 의 1번이 아니라 3번이라 번호도 고침. **rb-guides 는 partial 유지** |
| `04-rules-and-conventions.md` 1.10절이 없어지는 경로를 원본 기준으로 안내 | `origin/old-taide` 는 `326d5a35` 이고 `src`·`src-tauri`·`e2e`·`package.json`·`bun.lock` 이 있음. `node_modules` 는 `.gitignore` 1행이라 없음 | 원본을 `old-taide` 에서 읽는 명령과 `node_modules` 가 없을 때의 처리를 적음. 같은 경로를 안내하던 04 문서 1.6절·2절, `02` 5절, `05` 2절도 1.10절로 연결 |
| `THIRD_PARTY_LICENSES.md` 의 `LICENSE-XTERM-LINKS` 설명이 "terminal links" 뿐 | `terminal_scrollbar.rs` 의 `State` 는 xterm 6.0.0 `src/vs/base/browser/ui/scrollbar/scrollbarState.ts` 의 계산을 옮긴 것이고, 그 파일의 저작권 줄은 Microsoft Corporation. 키 인코딩은 `src/common/input/Keyboard.ts` 를 따르고 원본 실행 결과(`xterm-keyboard-oracle.rs`)와 비교함 | 표의 설명을 링크·키 인코딩·스크롤바로 넓히고, 파일별 출처와 Microsoft 저작권 줄을 표 아래에 적음 |
| SheetJS 항목에 저작권자 줄이 없음 | `xlsx` 0.18.5 의 `LICENSE` 189행 | `Copyright (C) 2012-present SheetJS LLC` 추가 |
| "no longer bundles npm packages" 가 정확하지 않음 | `typescriptServices.js.gz`·`lib.js.gz`·`codicon.ttf` 는 `monaco-editor`, TextMate 문법은 `@shikijs/langs` 에서 가져온 파일 | npm 의존은 없고 일부 파일은 npm 패키지에서 가져왔다고 고침 |

원본 라이브러리 파일은 메인 저장소의 `node_modules` 를 읽기 전용으로 확인했습니다. SheetJS 코드를 옮겨 쓴 것인지는 여전히 알 수 없습니다(5.3절).

나머지 비차단 항목은 이 lane 에서 고칠 수 없어 메인에 넘깁니다: 옛 파일 삭제(7절과 package-ci QA 6절), 두 lane 을 함께 병합한 뒤 push, 병합 뒤 workflow_dispatch 실행. actionlint 는 이 기기에 없어 실행하지 못했습니다.
