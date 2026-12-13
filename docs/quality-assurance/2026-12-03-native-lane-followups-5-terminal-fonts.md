# followups-5 lane 묶음 terminal-fonts (2026-12-03)

대상 ID: terminal-agent-79(partial 유지). 기준: `2026-12-03-native-lane-followups-4-shell-terminal.md` 2.4·3.3·5·6.3절의 남은 것 (1)~(3)과 바이트 중복 적재.

## 1. 결과 표

| 항목 | 결과 |
| --- | --- |
| (1) 굵은 face 없는 글꼴의 굵기 합성 | 미확인, 구현 안 함(2.2절) |
| (2) 글자별 기울임 합성 | 구현, 자동 검사 통과 |
| (3) 로더 → `set_fonts` → 터미널 paint 연쇄 검사 | 주입 포트 `FontSource` 분리, 자동 검사 통과 |
| (4) 스타일 face 바이트 공유 | 같은 face 는 공유, 같은 파일의 다른 face(TTC index)는 공유 불가로 기록 |

## 2. 원본 동작 근거

### 2.1 xterm WebGL 글자 atlas

- `node_modules/@xterm/addon-webgl` 0.19.0 `src/TextureAtlas.ts` 500-503: 글꼴은 `${italic ? 'italic' : ''} ${fontWeightBold 또는 fontWeight} ${fontSize * devicePixelRatio}px ${fontFamily}`이고 696행 `fillText` 한 번으로 그립니다. 굵기·기울임 합성은 xterm 이 아니라 canvas 2D(WebKit)가 합니다.
- 잘림 규칙: 임시 canvas 는 `deviceCellWidth * 4 + TMP_CANVAS_GLYPH_PADDING(2) * 2` 폭(94-97행, 450-452행에서 글자 수만큼 넓힘)이라 셀 밖으로 나간 기울임·굵기 픽셀도 atlas 에 남고 셀 위치에 그대로 그려집니다. native `paint`도 셀 단위로 자르지 않고 터미널 rect 로만 자르므로 같은 규칙입니다.

### 2.2 WebKit 합성 굵기·합성 oblique 수치 — 미확인

- 이 lane 규칙(네트워크 금지, 저장소·node_modules·cargo registry 밖 탐색 금지)으로 WebKit 공개 소스(합성 굵기 거리, 합성 oblique 각도)를 열람하지 못했습니다. 저장소·node_modules·cargo registry 에 WebKit 글꼴 합성 코드는 없습니다.
- 그래서 합성 굵기(같은 글자를 몇 px 옮겨 한 번 더 그리는지)는 '미확인'으로 두고 구현하지 않았습니다. 굵은 face 가 없는 글꼴의 BOLD 셀은 지금처럼 보통 굵기로 그립니다.
- egui 합성 기울기: `epaint-0.36.2/src/text/text_layout.rs` 1173-1176 은 글자 사각형 윗변을 `rect.height() * 0.25`만큼 오른쪽으로 옮깁니다(기울기 0.25, 약 14.04도, 글자 사각형 아랫변 기준). 브라우저 합성 oblique 의 기울기·기준선은 미확인이라 맞추지 않았습니다.

### 2.3 글자별 face 선택

- 메인 지시대로 브라우저는 글자마다 그 글자를 그리는 face 에 기울임 face 가 없으면 기울여 합성합니다. egui 는 패밀리 목록에서 글자를 가진 첫 face 로 그립니다(`epaint-0.36.2/src/text/font.rs` 476-498 `glyph_id_resolution`, 734-748 `resolve_face`).

## 3. 구현

- `native/taide-native-app/src/terminal_fonts.rs`
  - 포트: `FontSource = Arc<dyn Fn() -> Arc<Database> + Send + Sync>`, `Loader::with_source`. 제품 `Loader::new`는 `system_fonts::database`를 주입하고 worker 는 `prepare_requested(&source(), …)`를 부릅니다. editor-fonts.rs 는 `prepare(database, …)`가 DB 를 인자로 받을 뿐 로더 주입 방식이 없어 같은 방식이 없었습니다.
  - `styled_face`(fontdb 질의) / `styled_data`(적재·`wght` 700 instance) / `styled_chain` 분리. 스타일 패밀리는 첫 face 가 아니라 묶음의 어느 face 든 그 스타일 face 가 있으면 등록합니다(글자별 원칙: 뒤 face 의 글자도 자기 기울임 face 를 씀). 없는 face 자리는 굵은·기울임은 보통 face, 굵은기울임은 그 face 의 굵은 자리(브라우저는 굵은기울임 face 가 없으면 굵은 face 에 기울임을 합성)입니다.
  - 갱신(2026-12-13): 위 굵은기울임 규칙은 CSS 글꼴 매칭 순서(font-style 먼저, fontdb `lib.rs` 1209-1278이 구현한 CSS Fonts 3 §5.2)와 달라 고쳤습니다. 기울임 face 가 있으면 굵은기울임 자리는 그 기울임 face(합성 굵기 없음)이고, 기울임 face 가 없을 때만 굵은 face+합성 기울임입니다. QA `2026-12-13-native-lane-fix-desktop-perf.md` 2.5절. 이 변경은 위 메인 지시를 뒤집고 WebKit macOS 경로는 확인하지 못해, 유지 여부는 사용자 결정 대기입니다(같은 QA 8절 3번·10.5절).
  - `is_styled_glyph(definitions, family, glyph)`: 패밀리 목록에서 글자를 가진 첫 face(skrifa charmap, NOTDEF 제외)가 그 패밀리 자신의 스타일 face(`<패밀리>/N`)인지 판정합니다.
- `native/taide-native-app/src/terminal_surface.rs` `cell_font`: 기울임·굵은기울임 패밀리를 골라도 셀 글자(`cell.c`)를 그 패밀리의 스타일 face 가 그리지 않으면 egui 기울임 합성을 켭니다. 셀마다 따로 그리므로 같은 줄 안에서 face 별로 run 이 나뉩니다(조합 문자는 기준 글자의 face 를 따름). 커서 블록 글자도 같은 함수입니다.
- 바이트 공유: 스타일 face 가 이미 적재한 정적 face 와 같은 ID 면 같은 `Arc<FontData>`를 새 이름으로 넣고, 터미널이 적재한 정적 스타일 face 를 `editor_fonts::prepare`의 공유 목록에 넘겨 편집기 bold 가 같은 face 를 다시 읽지 않습니다(가변 instance 는 기존 규칙대로 공유 안 함). 같은 TTC·가변 파일의 다른 face(index 가 다름)는 egui `FontData.font`가 `Cow<'static, [u8]>`(`epaint-0.36.2/src/text/fonts.rs` 114)라 index 별 `FontData`가 바이트를 따로 가져야 하므로 `'static` 누수 없이 공유할 수 없어 기록만 합니다.
- 실제 앱 경로: `main.rs` → `NativeApplication` → `tick_terminal_agent_fonts`(`domains/terminal_agent.rs` 517-) → `Loader::update` → `set_fonts`, `presentation_refresh::Appearances::new`가 터미널 글꼴을 `terminal_fonts::family()`로 둠(244행) → `terminal_surface::paint` → `cell_font`.

## 4. 검증

### 4.1 실패 검사 → 구현

- 새 검사 `terminal_surface::tests::글꼴_로더가_주입한_face로_만든_정의를_set_fonts하면_셀_그리기가_글자를_그리는_face별로_굵은_기울임_face와_기울임_합성을_고른다`: 합성 DB(egui 내장 Hack·NotoEmoji 바이트에 fontdb 정보만 바꾼 face) 3종(첫 face 굵은+기울임 + 기울임 없는 fallback / 첫 face 보통만 + fallback 에만 기울임 / 보통만)을 `Loader::with_source`로 적재 → `update`가 `set_fonts` → `paint` → 글자별 (패밀리, 합성 기울임)을 단언합니다.
- 포트 전: 주입 seam 이 없어 작성 불가(3절 문제). 포트만 넣고 글자별 합성 전 실행 결과: `FAILED. 0 passed; 1 failed` — `left: […, (Name("taide-terminal-italic"), false), …] right: […, (Name("taide-terminal-italic"), true), …]`(기울임 face 없는 fallback 글자 U+1F600 이 똑바로 그려짐).
- 기존 검사 `셀_그리기는_xterm처럼_bold와_italic을_그_스타일_face로_그리고_기울임_face가_없을때만_기울임을_합성한다`: 스타일 패밀리를 내장 보통 face 목록 그대로 등록하던 fixture 가 실제 로더 모양(`<패밀리>/0` 스타일 face 가 앞에 옴)과 달라 구현 뒤 실패했습니다. 기대값은 그대로 두고 fixture 만 스타일 face 를 앞에 두게 고쳤습니다(결정 2: 기대값 조작 아님).
- 새 검사 `terminal_fonts::tests::terminal_fonts는_이미_적재한_정적_face를_스타일_패밀리와_편집기_bold에서_다시_읽지_않고_공유한다`: 공유 코드를 잠시 끈 상태(편집기에 보통 face 만 넘김, 스타일 재사용 조건 거짓)로 실행해 `FAILED. 0 passed; 1 failed` — `assertion failed: Arc::ptr_eq(&terminal_bold, &first(&definitions, &editor_bold))`(846행)를, 편집기 공유만 켠 상태에서 `assertion failed: Arc::ptr_eq(&regular, &first(&definitions, &styled_family(true, false)))`(853행)를 확인한 뒤 원래 코드로 되돌렸습니다.

### 4.2 실행한 명령과 결과

- `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir …/targets/followups-5 -- --test-threads=2 font terminal_surface 글꼴 셀_그리기는`: ok, 78 passed, 0 failed(첫 실행은 `native-lsp-mock` 예제가 없어 `실제_app_font_zoom은_…` 1건이 실패했고, 지시문대로 예제를 build 한 뒤 다시 실행해 통과).
- `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check`: exit 0(이번 두 파일만 `cargo fmt` 적용).
- `cargo clippy --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --no-deps --locked --offline --target-dir … -- -D warnings`: exit 0(vendor 경고만).
- `cargo check --quiet --manifest-path native/taide-native-app/Cargo.toml --all-targets --locked --offline --target-dir …`: exit 0.
- UI crate·taide-model 은 바꾸지 않아 remote-web Wasm 검사는 해당 없음. 사용자 문구 추가 없음(string_audit 해당 없음).

## 5. 원본과 다르게 둔 점·남은 범위

- 굵은 face 없는 글꼴의 합성 굵기: WebKit 수치 미확인으로 미구현(보통 굵기). WebKit 소스 열람(네트워크) 허락 또는 메인 확인이 필요합니다.
- 합성 기울임 기울기: egui 0.25(글자 사각형 아랫변 기준), 브라우저 수치 미확인.
- 같은 TTC·가변 파일의 다른 face(index 가 다름) 바이트는 공유하지 못합니다(3절).
- 실제 앱 전체(`NativeApplication`) 검사는 시작 경로가 `terminal_fonts::load`(시스템 DB)를 직접 불러 글꼴 원천을 주입하지 않습니다. 연쇄 검사는 제품이 쓰는 `Loader`·`prepare_requested`·`set_fonts`·`paint`를 그대로 쓰고, 터미널 패밀리가 `terminal_fonts::family()`인 것은 기존 `presentation_refresh` 검사가 확인합니다.
- 실제 macOS 글꼴 픽셀은 사용자 실기(T-4).
