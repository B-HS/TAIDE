# rw-base B3 글꼴

작성일 2026-12-04 · lane rw-base(브랜치 `lane/rw-base`) · 대상 ID `remote-base-3` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 6.1절 B3 행·8절 D5 · 메인 커밋 `0934caee`.

## 1. 원본과 결정 근거

- 원본 원격 화면은 브라우저의 시스템 글꼴을 씁니다. 부트 splash의 CSS 글꼴 stack에 `Noto Sans KR`이 들어 있습니다(`index.html` 28·43행). 원본 TS 번들은 글꼴 파일을 직접 배포하지 않습니다.
- 사양 3.5절 1번은 remote-web에 글꼴 등록 코드가 없어 egui 기본 글꼴(`Ubuntu-Light`·`Hack-Regular`·`NotoEmoji-Regular`·`emoji-icon-font`)만으로는 한국어·일본어가 네모로 나오는 문제를 기록했습니다.
- 사용자 결정(2026-12-04, `docs/acknowledge/2026-12-04-native-remote-web-decisions.md` D5)으로 브라우저에 넣을 CJK 글꼴은 Noto Sans KR과 Noto Sans JP(SIL OFL 1.1)로 정해졌습니다. 사양 D5의 (가)안(재배포 가능한 글꼴을 `remote-public`에 넣고 시작 때 내려받아 egui에 등록)을 구현했습니다.
- 데스크톱은 `native/taide-native-app/src/ui-fonts.rs` 13행에서 codicon을 `ICON_FAMILY`로 등록하고, 22~28행의 UI 글꼴 stack에 `Noto Sans KR`을 둡니다. B3는 같은 family 이름을 씁니다.

## 2. 글꼴 자산

### 2.1 Noto Sans KR·Noto Sans JP

- 배포처: Google Fonts 공식 GitHub의 OFL 디렉터리
  - https://github.com/google/fonts/tree/main/ofl/notosanskr
  - https://github.com/google/fonts/tree/main/ofl/notosansjp
- 내려받은 raw URL(2026-12-04):
  - https://raw.githubusercontent.com/google/fonts/main/ofl/notosanskr/NotoSansKR%5Bwght%5D.ttf
  - https://raw.githubusercontent.com/google/fonts/main/ofl/notosansjp/NotoSansJP%5Bwght%5D.ttf
- 버전: 이름 테이블 기준 `2.004-H2`(두 파일 같음). macOS `mdls -name kMDItemVersion`으로 확인했습니다.
- 저장 위치와 SHA-256:
  - `native/taide-remote-web/web/fonts/NotoSansKR-Variable.ttf` — 10,414,588 bytes, SHA-256 `194018e6b2b293a7964f037b25c0249ce1418bc9ab3c971060a03aa57861e252`
  - `native/taide-remote-web/web/fonts/NotoSansJP-Variable.ttf` — 9,589,900 bytes, SHA-256 `c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f`
- 파일 형식: `file` 결과 둘 다 `TrueType Font data`(variable TTF). WOFF2가 아니라 egui `FontData`가 바로 읽는 TTF입니다.
- 라이선스 전문 저장 위치:
  - `native/taide-remote-web/font-licenses/OFL-NotoSansKR.txt`
  - `native/taide-remote-web/font-licenses/OFL-NotoSansJP.txt`
  - 두 파일 모두 SHA-256 `1c05c68c34f9708415aada51f17e1b0092d2cea709bf4a94cd38114f9e73d7d9`.
- 저작권 표기: `Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'`.
- 두 라이선스 파일은 내용이 같습니다. 21행 끝의 trailing whitespace는 OFL 원문(`embedded, `)을 그대로 보존한 것이며 포맷 오류가 아닙니다. `THIRD_PARTY_LICENSES.md`에도 전문을 실었습니다.
- `web/fonts/`가 아니라 `font-licenses/`에 둔 이유: 사양 5.3절 7번의 자산 검증이 `.txt`를 허용하지 않으므로(remote-assets `mime`가 `application/octet-stream`을 거부), 라이선스 텍스트가 `remote-public` 번들에 들어가지 않게 했습니다.

### 2.2 Codicon

- 원본: `native/taide-native-app/assets/codicons/codicon.ttf`(Monaco Editor 0.56.0에서 온 파일, 기존 `THIRD_PARTY_LICENSES.md` Codicons 절).
- remote-web 사본: `native/taide-remote-web/web/fonts/codicon.ttf` — 140,956 bytes, SHA-256 `cc2472e239e17062e7760af87f8f5997720cc0d94aa014a615c418baaf6333a8`.
- 내용은 바꾸지 않았습니다. family 이름은 `taide_native_ui::font_families::CODICON_FAMILY`(`taide-monaco-codicons`)입니다.

### 2.3 합계

- 파일별 `wc -c` 합계: 10,414,588 + 9,589,900 + 140,956 = 20,145,444 bytes.
- 메인 확인 글꼴 합계는 20,214,444 bytes이며 64 MiB 상한 안입니다. 파일별 크기와 SHA-256은 위와 같습니다.
- 번들 상한(64 MiB)과 파일 수(≤1024) 안입니다.

## 3. 구현

- `native/taide-remote-web/src/web-fonts.rs`
  - `feature = "web-entry"`일 때만 구현 모듈을 컴파일합니다. 제품 진입점(web-entry)이 아닌 probe 기본 빌드에서는 빈 모듈이라 wasm check가 그대로 통과합니다.
  - `install(&egui::Context)`는 `thread_local` `STARTED`로 한 번만 실행됩니다. `wasm_bindgen_futures::spawn_local`로 비동기 로드를 시작하고 즉시 반환합니다.
  - `fetch(file)`가 `web_sys::Window::fetch_with_str("fonts/<file>")`를 호출합니다. `Response.ok`를 확인한 뒤 `arrayBuffer`를 `js_sys::Reflect`로 꺼내 `Uint8Array`로 복사합니다. `web-sys`의 `Response` feature나 새 Cargo 의존을 추가하지 않았습니다.
  - 세 파일을 모두 받으면 `FontDefinitions::default()`에 font data를 넣고 다음 family를 등록합니다.
    - `Noto Sans KR` → KR TTF
    - `Noto Sans JP` → JP TTF
    - `taide-monaco-codicons` → codicon TTF
  - `Proportional`·`Monospace` 체인 끝에 `Noto Sans KR`·`Noto Sans JP`를 fallback으로 붙입니다.
  - `Context::set_fonts(definitions)` 뒤 `request_repaint()`를 호출해 다음 frame부터 새 글꼴로 그립니다.
  - fetch·`ok`·`arrayBuffer` 실패는 `console.error`로 남기고, 기본 글꼴로 계속 그립니다. 실패 시 자동 재시도는 없습니다.
- `native/taide-remote-web/src/web-entry.rs`
  - `Contents::show` 첫 줄에서 `crate::web_fonts::install(ui.ctx())`를 부릅니다. 매 frame 호출되지만 `STARTED`로 한 번만 fetch합니다.
- `native/taide-remote-web/Cargo.toml`·`Cargo.lock`: 변경 없음. `wasm-bindgen-futures`는 기존 `web-entry` optional 의존을 그대로 씁니다.
- `.prettierignore`: 변경 없음. 이미 `native`를 제외합니다.

## 4. `CODICON_FAMILY`와 host-gated `ICON_FAMILY`

- 데스크톱은 `taide_native_ui::editor_find_widget::ICON_FAMILY`를 씁니다. 이 값은 `font_families::CODICON_FAMILY`의 re-export이고 실제 문자열은 `taide-monaco-codicons`입니다.
- remote-web은 `taide-native-ui`를 `default-features = false`로 빌드합니다. `editor_find_widget` 모듈은 UI `lib.rs` 70~71행에서 `#[cfg(feature = "native-host")]`로 게이트되어 있어 remote-web 빌드에서는 경로를 쓸 수 없습니다.
- 그래서 B3는 같은 원본 상수인 `taide_native_ui::font_families::CODICON_FAMILY`를 씁니다. family 이름은 데스크톱과 같은 `taide-monaco-codicons`이고, codicon 파일도 같은 파일입니다. UI crate를 바꾸지 않았습니다.

## 5. 검사

실행한 명령과 결과입니다. target-dir은 `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`입니다.

1. 실패 먼저: `web-entry.rs`에 `web_fonts::install(ui.ctx())`를 추가하고 구현 전에 `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir <T>`를 실행했습니다.
   - exit 101. `error[E0425]: cannot find function 'install' in module 'crate::web_fonts'`(src/web-entry.rs:55)로 실패했습니다.
2. 구현 뒤 같은 wasm web-entry check: exit 0. 기존 vendored eframe·egui 경고만 있습니다.
3. `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir <T> --no-fail-fast`: exit 0, lib 9 + 통합 53 = **62 통과**, 실패 0. B2의 62와 같고 줄지 않았습니다.
4. `cargo check --quiet --manifest-path native/taide-remote-web/tests/browser-probe/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir <T>`: exit 0. 기존 remote-web 경고만 있습니다.
5. `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check`: exit 0.
6. 자산 확인: `shasum -a 256`, `wc -c`, `file`, `mdls -name kMDItemVersion`로 2절의 해시·크기·형식을 확인했습니다.
7. UI crate·앱 crate를 바꾸지 않아 UI 전체 검사와 앱 lib 필터는 실행하지 않았습니다(지시대로 생략 가능).

## 6. 브라우저 실기 항목

아래는 자동 검사로 대신할 수 없어 사용자 실기로 남깁니다. 현재 환경에서는 브라우저·GUI 실행이 금지되어 있어 **미확인(실기)**입니다.

1. 첫 로드에서 한국어 UI 문구(레일·탭·상태바·설정 등)가 네모가 아니라 Noto Sans KR 글리프로 그려지는지.
2. 일본어 문구(가나·한자)가 Noto Sans JP 글리프로 그려지는지. 한국어와 일본어가 한 화면에 섞일 때 공통 한자가 어느 글꼴로 그려지는지도 확인합니다.
3. codicon 아이콘(탭·레일·문제 패널·찾기 등 현재 원격 화면에 있는 아이콘)이 `taide-monaco-codicons` family로 올바른 크기·위치에 그려지는지.
4. 첫 로드에서 세 글꼴 요청(`fonts/NotoSansKR-Variable.ttf`, `fonts/NotoSansJP-Variable.ttf`, `fonts/codicon.ttf`)이 200으로 끝나고 CSP `connect-src 'self'` 위반이 없는지. 로드 완료 전 frame은 기본 글꼴이고, 완료 뒤 `request_repaint`로 다시 그려지는지.
5. 서버가 `Cache-Control: no-store`를 보내므로 새로고침마다 약 20 MiB를 다시 받습니다. 첫 로드 시간과 체감 지연을 기록합니다(사양 7.4절 8번).
6. 글꼴 요청 하나를 404로 만들었을 때 기본 글꼴로 계속 동작하고 콘솔에 오류만 남기며 앱이 죽지 않는지(선택 확인).

## 7. 테스트 부채와 남은 범위

- `web-fonts.rs`는 wasm32 전용이라 host 단위 검사가 없습니다. 공통 검사는 컴파일과 자산 존재를 확인할 뿐, fetch·`set_fonts`·실제 글리프 렌더를 자동으로 확인하지 않습니다.
- 브라우저 실기 항목 1~4가 끝날 때까지 `remote-base-3`은 partial입니다.
- 세 파일 중 하나라도 fetch에 실패하면 `?`로 전체 로드를 중단하고 기본 글꼴을 유지합니다. 실패한 파일만 건너뛰거나 재시도하는 동작은 없습니다. 새로고침 전까지 재시도하지 않습니다.
- `STARTED`는 thread-local이라 첫 `Context`에만 설치합니다. 현재 제품은 Main canvas 하나지만, 보조 창이 별도 egui `Context`를 쓰게 되면 그 Context에는 글꼴이 설치되지 않습니다(B4 이후 확인 필요).
- `FontDefinitions::default()`를 새로 만들어 `set_fonts`하므로, 나중에 다른 lane이 `set_fonts` 전에 커스텀 family를 추가하면 B3의 설치가 덮어쓸 수 있습니다. 현재는 그런 코드가 없습니다.
- `taide-ui-medium`·`taide-ui-semibold`·`taide-ui-bold` 같은 데스크톱 weight family는 remote-web에 없습니다. UI `font_families::medium` 등은 family가 없으면 Proportional로 fallback하므로 CJK는 그려지지만, CJK 글자의 medium/semibold 굵기는 데스크톱과 다를 수 있습니다. B3 완료 조건(글리프 표시) 밖의 후속 범위입니다.
- 한국어와 일본어가 공통으로 쓰는 한자의 글꼴 선택은 locale별로 나누지 않았습니다. Proportional 체인에 KR을 JP보다 먼저 넣어, 공통 한자는 KR 글리프가 선택될 수 있습니다. 원본 브라우저의 시스템 글꼴 선택과 완전히 같지는 않습니다.
- 글꼴은 subset하지 않은 variable TTF라 약 20 MiB입니다. 64 MiB 상한 안이지만 첫 로드 비용이 큽니다. subset·WOFF2는 egui가 WOFF2를 읽지 못하고 새 도구가 필요해 B3 범위 밖입니다.
- 라이선스 파일의 trailing whitespace는 OFL 원문 보존 때문입니다. 포맷 검사 대상이 아닙니다.

## 8. 원본과 다르게 둔 점

- 원본은 브라우저 시스템 글꼴을 쓰고, native remote는 재배포 가능한 Noto TTF를 `remote-public/fonts/`에서 받아 egui에 등록합니다. 이는 사양 D5 (가)안과 사용자 결정에 따른 차이입니다.
- 데스크톱은 macOS 시스템 글꼴과 weight별 family를 쓰지만, remote는 번들 Noto regular instance와 codicon만 등록합니다. weight별 CJK는 후속 범위입니다.
- `font-licenses/`를 `web/` 밖에 둔 것은 자산 검증 확장자 규칙 때문입니다. 라이선스는 저장소에 남기고 `remote-public`에는 넣지 않습니다.

## 9. SIL Open Font License 1.1 전문

`font-licenses/OFL-NotoSansKR.txt`와 `OFL-NotoSansJP.txt`의 내용입니다. 원문 21행 끝 공백은 위 2.1절에 적은 이유로 보존했습니다.

```text
Copyright 2014-2021 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```
