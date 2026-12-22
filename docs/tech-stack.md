# 기술 스택

> 최종 갱신일: 2026-12-22. 버전의 정본은 각 `Cargo.toml` 과 `Cargo.lock` 이고, 이 문서는 무엇을 왜 쓰는지 적습니다.
> v0.3.0 까지의 Tauri + React 스택(선정 이유와 기각 기록 포함)은 `docs/history/2026-12-22-tech-stack-tauri-react.md` 에 있습니다.
> 의존을 더하거나 올릴 때의 규칙은 `docs/handoff/native-completion/04-rules-and-conventions.md` 4절입니다.

## 1. 도구

| 항목 | 선택 | 비고 |
| --- | --- | --- |
| 언어 | Rust stable | 공용 crate 는 edition 2021 · MSRV 1.89, 앱과 UI crate 는 edition 2024 · MSRV 1.95 |
| 대상 | `aarch64-apple-darwin`, macOS 11.0 이상 | 다른 OS 는 배포하지 않습니다 |
| 실행 | `start.sh` | 격리 데이터로 개발 빌드를 실행합니다 |
| 포장 | `scripts/package-native.sh` | bash 와 macOS 기본 도구(`codesign`, `otool`, `plutil`)만 씁니다 |
| 검사 | `cargo test`, `cargo clippy`, `cargo fmt` | native 전체 검사는 `docs/utils/2026-11-03-native-merge-gate.sh` |

JavaScript 런타임과 `node_modules` 는 앱을 빌드하거나 검사하는 데 필요하지 않습니다. `docs/utils/` 에 남은 TS·JS script 는 원본 라이브러리에서 자료 표와 기준값을 뽑던 기록입니다.

## 2. 화면(`native/`)

| 의존 | 버전 | 용도 |
| --- | --- | --- |
| egui / eframe | 0.36.2 (고친 사본, wgpu 렌더러) | 화면, 창, 접근성 트리. 다중 창 입력과 종료 처리를 고쳤습니다 |
| winit | 0.30.13 | 창과 이벤트 루프 |
| ropey | 1.6.1 | 편집기 본문 rope |
| ferriki-textmate / ferroni | 0.12.0 / 1.8.1 | TextMate 구문 토큰화와 Oniguruma 정규식. 문법 37개는 Shiki 4.4.3 에서 추출 |
| regress | 0.12.0 | JS 정규식(찾기, 스니펫 변환, 언어 구성) |
| alacritty_terminal / vte | 0.26.0 / 0.15.0 (고친 사본) | 터미널 상태와 escape 해석 |
| lsp-types | 0.97.0 | LSP 자료형 |
| pulldown-cmark | 0.13.4 | LSP 문서와 Markdown 미리보기 해석 |
| wry | 0.55.1 (고친 사본) | HTML·비디오·오디오 미리보기의 WKWebView |
| rhwp | 0.8.2 (고친 사본) | HWP/HWPX 미리보기 |
| calamine / quick-xml / zip / cfb | 0.36.1 / 0.41.0 / 2.4.2 / 0.15.0 | 스프레드시트와 PPTX 미리보기 |
| resvg | 0.48.1 | SVG 미리보기 |
| arboard / rfd / muda | 3.6.1 / 0.17.2 / 0.21.0 | 클립보드, 파일 대화상자, 메뉴 막대 |
| objc2 계열 | 0.6.4 / 0.3.2 | CoreText·CoreGraphics(PDF)·AppKit 호출 |

- TypeScript·JavaScript 내장 언어 서비스는 시스템 JavaScriptCore 에서 원본 TypeScript 서비스를 실행합니다. 조사와 기각한 안은 `docs/research/2026-11-30-native-typescript-service-jsc-spike.md` 에 있습니다.
- 고친 사본은 `native/vendor/` 에 있고, 바뀐 내용은 폴더마다 있는 `TAIDE-CHANGES.md` 나 `UPSTREAM.md` 에 적습니다.
- 릴리스 프로필은 thin LTO, codegen-units 1, strip, `panic = "unwind"` 입니다. 장애 경계가 `catch_unwind` 를 쓰므로 `abort` 로 바꾸면 컴파일되지 않습니다.

## 3. 공용 코어(`crates/`)

| 의존 | 버전 | 용도와 이유 |
| --- | --- | --- |
| tokio | 1 | 비동기 runtime |
| portable-pty | 0.9 | PTY (`docs/adr/0005-terminal-xterm-portable-pty.md`) |
| git2 | 0.21 (`ssh`, `https`, `vendored-libgit2`, `vendored-openssl`) | Git. Homebrew 라이브러리에 묶이지 않게 정적으로 넣습니다 |
| notify / notify-debouncer-full | 8.2 / 0.7 | 파일 워처 |
| reqwest | 0.12 (`rustls-tls`) | AI provider, 언어 서버 내려받기, Gist |
| keyring | 3 | Keychain |
| sha2 / flate2 / tar / zip / xz2 | 0.10 / 1 / 0.4 / 2 / 0.1 (`static`) | 언어 서버 설치와 VSIX 해제 |
| ignore / regex | 0.4 / 1 | 검색과 `.gitignore` |
| fontdb / sysinfo / trash | 0.24 / 0.39 / 5 | 글꼴 목록, 시스템 사용량, 휴지통 |
| parking_lot / serde / thiserror | 0.12 / 1 / 2 | 잠금, 직렬화, 오류 |

## 4. 언어 서버

앱에 넣지 않습니다. 정의는 `crates/taide-lsp/resources/lsp-servers.json`(19개, 18개 언어)입니다.

| 준비 방법 | 서버 |
| --- | --- |
| 이미 설치된 것 찾기 | vtsls, rust-analyzer, basedpyright, ruff, marksman, Dart, sourcekit-lsp |
| 내려받기(SHA-256 확인) | jdtls, clangd, Expert, lua-language-server, Taplo, zls, terraform-ls, Kotlin LSP |
| 언어 도구로 설치 | gopls, Ruby LSP, Metals, Haskell Language Server |
