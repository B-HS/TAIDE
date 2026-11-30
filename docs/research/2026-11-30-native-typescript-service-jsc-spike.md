# TS/JS 내장 언어 서비스 엔진 spike — 시스템 JavaScriptCore (2026-11-30)

## 1. 왜 했나

`editor-57`의 TS/JS 부분(`editor-16`·`32`·`49`의 남은 부분 포함)은 "임베디드 JS 엔진으로 원본 TS 서비스를 실행하고 어댑터만 Rust로 이식"이 추천안이고, 채택 전에 spike 1회(바이너리 크기·시작 시간·원본 결과 일치)가 조건이었습니다(`docs/handoff/native-completion/06-decisions.md` 9절 1번). 추천안이 예로 든 QuickJS 바인딩 crate는 로컬 cargo registry에 없어 새 외부 의존성과 네트워크 내려받기가 필요합니다. 그래서 새 의존성이 없는 후보인 macOS 시스템 `JavaScriptCore.framework`를 먼저 측정했습니다.

## 2. 측정 방법

- 대상: 원본 앱이 쓰는 Monaco 번들의 TypeScript 서비스 그대로. `node_modules/monaco-editor/esm/vs/languages/features/typescript/lib/typescriptServices.js`(9,075,748 bytes, TypeScript 5.9.3)와 `lib.js`(3,213,598 bytes, `libFileMap` 100개 항목).
- 두 파일은 마지막 `export { … }` 한 줄만 ES module 문법이고 나머지는 전역 `ts`·`libFileMap`을 만드는 일반 script입니다. 그 한 줄을 잘라 script로 평가했습니다.
- 엔진 연결: 외부 crate 없이 `#[link(name = "JavaScriptCore", kind = "framework")]`와 C API 8개(`JSGlobalContextCreate`, `JSEvaluateScript`, `JSStringCreateWithUTF8CString`, `JSValueToStringCopy`, `JSStringGetMaximumUTF8CStringSize`, `JSStringGetUTF8CString`, `JSStringRelease`, `JSGlobalContextRelease`).
- host: Monaco `tsWorker.js`와 같은 형태의 `LanguageServiceHost`(파일 표, `allowNonTsExtensions: true`, `target: ESNext`, lib 조회는 `libFileMap`).
- 재현: `rustc --edition 2024 -O -o jsc-spike docs/utils/2026-11-30-jsc-typescript-spike/main.rs` 뒤 `./jsc-spike node_modules/monaco-editor/esm/vs/languages/features/typescript/lib docs/utils/2026-11-30-jsc-typescript-spike/harness.js`.
- 환경: Apple M5 Max, macOS 27.2, rustc 1.100.0, 최적화 빌드, 서명 없는 명령줄 실행 파일. lane 4개가 동시에 빌드하던 중의 측정입니다.

## 3. 결과

| 단계 | 시간(4회 측정 범위) | 결과 |
| --- | --- | --- |
| context 생성 | 약 5ms | |
| `typescriptServices.js` 평가 | 55~78ms | `ts.version` = `5.9.3` |
| `lib.js` 평가 | 약 5ms | |
| 첫 완성 요청(프로그램 생성·lib 파싱 포함) | 873~891ms | `xs.ma` → `map` 포함 |
| 같은 위치 완성 재요청 | 약 0.6ms | 같음 |
| hover(`getQuickInfoAtPosition`) | 약 1.4ms | `const xs: number[]` |
| syntax 진단 | 약 0.07ms | 0건 |
| 본문 교체 뒤 완성 | 약 4.3ms | `new Counter().inc` → `increment` |
| 문서 심볼(`getNavigationTree`) | 약 0.9ms | `Counter`, `total`, `xs` |
| 문서 포맷 | 약 29ms | 편집 12건 |
| 처음부터 끝까지 | 0.97~1.01초 | |

- 바이너리 크기: 엔진은 시스템 framework라 늘지 않습니다. spike 실행 파일 전체가 513,880 bytes입니다.
- 원본 결과 일치: 원본과 같은 TypeScript 서비스 코드를 그대로 실행하므로 결과가 원본과 같습니다. 어댑터(요청·응답 변환)만 oracle 대조가 필요합니다.

## 4. 판단

- 시스템 JavaScriptCore를 채택합니다. 새 외부 의존성·lockfile 변경·네트워크 내려받기가 없고, 첫 요청 약 0.9초는 작업 스레드에서 한 번만 드는 비용이며 이후 요청은 수 ms입니다.
- 출시 대상은 macOS뿐입니다(editor-preview 결정 10 A). 비macOS에서는 이 내장 서비스가 없는 것으로 컴파일되게 `cfg(target_os = "macos")`로 둡니다.
- QuickJS 바인딩 등 새 crate는 들이지 않습니다. 순수 Rust 축소안(B′)도 필요 없습니다.

## 5. 구현 때 정할 것

- context는 한 스레드에서만 씁니다. LSP worker와 같은 형태의 전용 작업 스레드에 두고 요청·취소·오래된 응답 거절은 기존 내장 서비스(`APP/editor-json.rs`) 규칙을 따릅니다.
- 원본 정책 그대로: 대상 언어 ID는 `typescript`·`javascript`뿐, 진단은 syntax만, 외부 LSP 세션이 TS/JS 계열 언어를 소유하는 동안 내장 공급 전체 정지, Normal 크기 등급만.
- 서비스 script 두 파일(합계 약 12MB)의 배포 방식: 배치 33에서 `node_modules`가 없어지므로 저장소 안 자원으로 옮겨야 합니다. 앱 lockfile에 이미 있는 `flate2`로 압축해 넣을지, 원문으로 넣을지는 구현 lane에서 크기와 첫 평가 시간을 재서 정합니다. 라이선스는 Apache-2.0(TypeScript)이며 `THIRD_PARTY_LICENSES.md`에 적습니다.
- hardened runtime 서명 빌드에서 JIT가 꺼질 수 있습니다(`com.apple.security.cs.allow-jit` 없음). 그 경우의 속도는 서명된 번들로 다시 재야 하며 실기 항목(P23·P24)과 함께 확인합니다.
- 메모리 사용량은 재지 않았습니다. 구현 lane에서 프로그램 생성 뒤 RSS 증가를 한 번 잽니다.
